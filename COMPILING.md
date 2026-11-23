# Compiling flowers

This document explains how to build the desktop GUI and produce the distributable
installers:

| Platform | Installer | Built with |
|----------|-----------|------------|
| macOS | `flowers_<version>_<arch>.dmg` | [`cargo-packager`](https://github.com/crabnebula-dev/cargo-packager) |
| Windows | `flowers_<version>_x64_en-US.msi` | [WiX Toolset v5](https://wixtoolset.org/) |

The `.dmg` can only be produced on macOS and the `.msi` only on Windows. The
[`installers` workflow](.github/workflows/installers.yml) builds both on GitHub
runners, so local builds are only needed when testing a package or preparing a
release without CI.

---

## 1. Prerequisites

### All platforms

- A current stable Rust toolchain installed with [rustup](https://rustup.rs/).
  The project uses the 2024 edition and let-chains, so Rust 1.88 or newer is
  required.
- Git and a checkout of this repository.
- The platform toolchain:
  - **macOS:** Xcode Command Line Tools (`xcode-select --install`). They provide
    `clang`, `codesign`, `hdiutil`, and the macOS SDK.
  - **Windows:** Visual Studio 2022 Build Tools with the **Desktop development
    with C++** workload, plus the MSVC Rust target.
- PowerShell 7 (`pwsh`) is recommended on Windows; Windows PowerShell 5.1 also
  works for the MSI script.

Check the setup:

```bash
rustc --version
cargo --version
```

### Build the application

```bash
cargo build --release --bin flowers-gui
```

The GUI binary is written to:

- macOS/Linux: `target/release/flowers-gui`
- Windows: `target\release\flowers-gui.exe`

The CLI is a separate binary:

```bash
cargo build --release --bin flowers
```

Only `flowers-gui` is shipped in the installers. `flowers` remains available via
`cargo install --path . --bin flowers`.

---

## 2. Bump the version

Both packaging scripts read the version from the `[package]` section of
`Cargo.toml`:

```toml
[package]
version = "0.2.0"
```

Change it before packaging so the installer filename and the version shown by
*Apps & features* match. If you publish a GitHub release, use a matching tag
such as `v0.2.0`.

---

## 3. Regenerate the icons (only when the logo changes)

The app icon, native window icon, and installer icons all come from
`logo.jpeg`. The source image is decoded and given anti-aliased rounded corners
by `flowers::gui::logo_rgba`, the same function used by the running application.

After changing `logo.jpeg`, regenerate the committed assets:

```bash
cargo run --release --example generate_icons
```

This writes:

- `icons/32x32.png`, `64x64.png`, `128x128.png`, `128x128@2x.png`,
  `512x512.png`, `1024x1024.png`, `icon.png`
- `icons/icon.ico` for Windows and WiX
- `icons/icon.icns` for macOS and `cargo-packager`

Commit the regenerated files. A packaged app embeds the logo bytes, so the
installer does not need `logo.jpeg` at runtime.

---

## 4. Build the macOS `.dmg`

### Install the packager

```bash
cargo install cargo-packager --locked
```

### Build and package

```bash
cargo build --release --bin flowers-gui
cargo packager --release -f dmg
```

The installer is written to `target/release/`, for example:

```text
target/release/flowers_0.2.0_aarch64.dmg
```

The architecture suffix follows the machine that built it
(`aarch64` for Apple Silicon, `x86_64` for Intel). Build on each architecture to
ship both, or build a universal binary before packaging.

### Packaging configuration

The bundle metadata lives in `Cargo.toml`:

```toml
[package.metadata.packager]
product-name = "flowers"
identifier = "com.seyoung.flowers"
icons = [ ... ]
binaries = [{ path = "flowers-gui", main = true }]

[package.metadata.packager.macos]
minimum-system-version = "11.0"
```

`binaries` is important: without it the packager selects the package's default
binary (`flowers`, the CLI) instead of the GUI.

### Signing and Gatekeeper

Local builds are unsigned. On macOS, an unsigned app downloaded from the
internet is blocked by Gatekeeper; open it once with **right-click → Open** (or
allow it in **System Settings → Privacy & Security**).

For public distribution, sign the `.app` bundle **before** creating the `.dmg`,
then notarize and staple the finished disk image. `cargo-packager` can sign as
part of its normal run; if you sign manually, build the app bundle first, sign
it, and create the disk image from the signed bundle:

```bash
# Build the .app bundle without creating a .dmg.
cargo packager --release -f app

codesign --force --options runtime --timestamp \
  --sign "Developer ID Application: Your Name (TEAMID)" \
  "target/release/flowers.app"

# Create the disk image from the already-signed bundle. Replace the version
# and architecture in the filename with your build.
hdiutil create -volname flowers -srcfolder "target/release/flowers.app" \
  -ov -format UDZO "target/release/flowers_0.2.0_aarch64.dmg"

xcrun notarytool submit "target/release/flowers_0.2.0_aarch64.dmg" \
  --apple-id "you@example.com" --team-id TEAMID --password "app-specific-password" \
  --wait
xcrun stapler staple "target/release/flowers_0.2.0_aarch64.dmg"
```

See the packager documentation for its signing configuration if you prefer to
keep the whole flow inside the packager command.

---

## 5. Build the Windows `.msi`

### Install the Windows toolchain and WiX

In an elevated PowerShell:

```powershell
rustup default stable-x86_64-pc-windows-msvc

dotnet tool install --global wix --version 5.0.2
wix extension add -g WixToolset.UI.wixext/5.0.2
```

If `wix` is not found afterwards, add the .NET tools directory to `PATH`:

```powershell
$env:PATH = "$env:USERPROFILE\.dotnet\tools;$env:PATH"
```

Pin WiX to **5.0.2**. WiX v6 and v7 require accepting the paid Open Source
Maintenance Fee licence before they run, which is why this project stays on the
last free major version.

### Build and package

```powershell
pwsh packaging/windows/build-msi.ps1
```

The script:

1. Reads the version from `Cargo.toml`.
2. Runs `cargo build --release --bin flowers-gui` (skip with `-SkipBuild`).
3. Converts `LICENSE` to the RTF shown by the installer's licence page.
4. Runs `wix build` on `packaging/windows/flowers.wxs`.

Output:

```text
target\release\flowers_0.2.0_x64_en-US.msi
```

To package a binary that was already built:

```powershell
pwsh packaging/windows/build-msi.ps1 -SkipBuild
```

### What the MSI installs

`packaging/windows/flowers.wxs` installs the GUI as
`%ProgramFiles%\flowers\flowers.exe`, copies `LICENSE.txt`, adds Start Menu and
Desktop shortcuts, and registers an entry in *Apps & features*. It is a
per-machine installer, so installation prompts for administrator approval.
Uninstall through *Apps & features*.

### Signing

The MSI is unsigned by default, so Windows SmartScreen may warn about it. To
sign it for distribution, use `signtool` with a code-signing certificate:

```powershell
signtool sign /fd SHA256 /td SHA256 /tr http://timestamp.digicert.com `
  /a target\release\flowers_0.2.0_x64_en-US.msi
```

Sign the `.exe` as well if your certificate policy requires it.

---

## 6. Build both installers with CI

The [`installers` workflow](.github/workflows/installers.yml) builds:

- macOS Apple Silicon (`macos-14`)
- macOS Intel (`macos-15-intel`)
- Windows x64 (`windows-latest`)

Run it from the **Actions** tab with **Run workflow**, or push a version tag to
also attach the installers to a GitHub release:

```bash
git tag v0.2.0
git push origin v0.2.0
```

Artifacts are uploaded as:

- `flowers-macos-arm64`
- `flowers-macos-x64`
- `flowers-windows-x64`

---

## 7. Verification checklist

Before packaging a release:

```bash
cargo fmt --all -- --check
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo check --all-targets
```

Then:

- Confirm `Cargo.toml` has the intended version.
- Regenerate `icons/` if the logo changed and commit the result.
- Build the installer on each platform you support.
- Install it on a clean machine or VM and launch it from the Start Menu /
  Applications folder.
- Confirm the app icon has rounded corners and that FCS loading, gating, and
  plot export still work from the installed copy.

---

## 8. Troubleshooting

### `cargo packager` is not found

```bash
cargo install cargo-packager --locked
```

Make sure `~/.cargo/bin` is on `PATH`.

### `.dmg` creation fails on macOS

`hdiutil` is part of macOS and may fail on a headless or permission-restricted
session. Run the command from a normal interactive login and verify with
`xcode-select -p` that the Command Line Tools are installed.

### The `.dmg` is the wrong architecture

The packager uses the host architecture by default. Check with `uname -m`
(`arm64` or `x86_64`) and build on the matching Mac, or produce a universal
binary before packaging.

### `wix` or `WixToolset.UI.wixext` is not found

Re-run both setup commands and check that the .NET tools directory is on
`PATH`:

```powershell
dotnet tool list --global
wix extension list --global
```

### WiX refuses to run and mentions the Open Source Maintenance Fee

You are running WiX v6 or newer. Remove it and install the pinned free version:

```powershell
dotnet tool uninstall --global wix
dotnet tool install --global wix --version 5.0.2
wix extension add -g WixToolset.UI.wixext/5.0.2
```

### The MSI cannot find `flowers-gui.exe`

Run the script without `-SkipBuild`, or build first:

```powershell
cargo build --release --bin flowers-gui
pwsh packaging/windows/build-msi.ps1 -SkipBuild
```

### The installer shows an old version

The scripts read `Cargo.toml`. Bump `[package] version` and rebuild; the old
MSI/DMG is not overwritten unless it has the same filename.

### The icon still looks square

Regenerate the assets from the current logo, then reinstall the app:

```bash
cargo run --release --example generate_icons
```

macOS and Windows cache icons aggressively; sign out/in, or clear the relevant
icon cache, if an installer still shows the old artwork.
