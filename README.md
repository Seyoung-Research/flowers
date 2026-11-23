# flowers - Flow Cytometry Analysis in Rust

[![Rust](https://img.shields.io/badge/rust-1.99+-orange.svg)](https://rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](https://img.shields.io/badge/license-MIT-blue.svg)

`flowers` is an open-source flow cytometry analysis tool written in Rust. It provides FCS file parsing, compensation, multi-gate gating (rectangular, elliptical, polygon, quadrant, bilinear, boolean, mask), population statistics, SVG plotting, and a desktop GUI.

## Features

| Feature | Description |
|---------|-------------|
| **FCS parsing** | FCS 2.0 / 3.0 / 3.1 listmode files (32-bit float and 64-bit double data, little/big-endian) |
| **Compensation** | Spillover-matrix compensation with a matrix editor; load CSV/spillover matrices, auto-apply FCS `$SPILLOVER`, and remove compensation to restore raw data |
| **Gating** | Rectangular, elliptical, polygonal, quadrant, bilinear (line), boolean (AND/OR/NOT), 1D range and time gates; mask gates and file-mask import (event indices or packed bitsets); statistic-tethered range gates (median/mean/percentile ± offset or factor); rectangle ↔ ellipse ↔ polygon conversion, uniform scaling, adjustable outline width and median-cross overlays; all positive/negative boolean gate combinations and identity/reference gates with cycle detection; spider (wedge/annulus) gates and curly quadrants with exponential dividers; density-based magnetic snapping while drawing (adjustable radius/strength); gate copy/paste, sibling duplication and same-name synchronization; Gating-ML 1.5/2.0 import/export with compensation extension; gate overlays with population name, count, parent/total percentages, ancestry and backgated ancestor outlines |
| **Drag-to-create gates** | Draw gates directly on the scatter plot; click to place quadrant/bilinear gates |
| **Line (bilinear) gate** | Draw a line; the events under it are gated, forming a full-height region the width of the line |
| **Gate manipulation** | Rotate, enlarge, shrink, or move a gate after drawing it — drag its body, use drag handles, or use the nudge buttons |
| **Automatic gating** | Convex-hull polygon autogates, histogram gate-on-peaks, Otsu/BifurGate low/high splits, and deterministic k-means cluster gates |
| **Statistics** | Count, %, mean, median, SD, CV, geometric MFI, min, max, mode, percentiles, robust SD/CV, and CDF per population |
| **Visualization** | SVG dot plots, 1D histograms, density gradients, and topographic contour views |
| **Axis control** | Per-axis linear/log scales, editable ranges (scientific-notation display, proportional drag speed, type `1e7`), zoom buttons, independent minimum/maximum steppers in detached windows, and one-click auto-fit |
| **Axis transforms** | Linear, log, arcsinh, biexponential, logicle, hyperlog, robust log, and Miltenyi transforms with forward/inverse round-trip checks and automatic biexponential width basis |
| **Expanded statistics** | Mode, percentiles (P5/P10/P50/P90/P95), robust SD/CV, and CDF statistics alongside mean/median/SD/CV/geoMFI/min/max |
| **Smart default axes** | New files open on FSC-H vs SSC-H (or the best FSC/SSC match) automatically |
| **Gate hierarchy** | Hierarchical population tree with counts and percentages |
| **Cross-sample gating** | Apply the same gate set to every loaded FCS file, with a per-file prompt |
| **Undo / Redo** | `Ctrl+Z` / `Ctrl+Shift+Z` across gating, view settings and the layout editor |
| **Workspaces** | Save / load a `.wsp` project (file list + gates + view + layout) from the File menu |
| **Unsaved-changes guard** | Closing the window prompts to save, quit without saving, or cancel |
| **Detached population window** | Pop a population into its own window with the full plotting/gating toolkit |
| **Themes** | Switch the whole application between a dark and light theme |
| **CSV reports** | Export per-population counts, percentages, and gate summaries |
| **Layout editor** | Drag, resize, reorder and preview plots on a free-form canvas, then export |
| **Axis label styling** | Rotate, resize, recolour, re-font, or rename each panel's axis labels |
| **Figure export** | Export single plots or composed layouts as SVG, PNG, JPEG, or TIFF |
| **Histogram view** | Smooth 1D histogram (counts view) of the X-axis channel with roughly one bar per pixel |
| **Per-gate apply control** | Toggle whether each gate applies to all samples or only its owner |
| **Desktop GUI** | egui-based application: load files, gate populations, export plots |
| **CLI** | Scriptable command-line interface for batch workflows |

## Documentation

See `docs/USER_GUIDE.md` for a complete guide to using the GUI and all of its features.

See [`COMPILING.md`](COMPILING.md) for a step-by-step guide to building the
macOS `.dmg` and Windows `.msi` installers, including prerequisites, icon
regeneration, signing notes, and troubleshooting.

## Known Issues:

- Bilinear Gate is does not work.
- Layout Editor's "Add current plot" button only selects the plots shown on the main window

## Installation

```bash
git clone https://github.com/Seyoung-Research/flowers.git
cd flowers
cargo build --release
```

### Binaries

| Binary | Purpose |
|--------|---------|
| `flowers` | Command-line interface (load, gate, stats, plot, hist, compensate) |
| `flowers-gui` | Desktop GUI application (egui) |

### Installers (.msi / .dmg)

Both installers wrap the native `flowers-gui` binary.

**Windows — `.msi`** (built with the free [WiX Toolset v5](https://wixtoolset.org/)):

```powershell
dotnet tool install --global wix --version 5.0.2
wix extension add -g WixToolset.UI.wixext/5.0.2

cargo build --release --bin flowers-gui
powershell -File packaging/windows/build-msi.ps1
# -> target\release\flowers_0.2.0_x64_en-US.msi
```

`packaging/windows/build-msi.ps1` reads the version from `Cargo.toml`, builds the
GUI, and runs `wix build` on `packaging/windows/flowers.wxs`. The installer copies
`flowers.exe` and `LICENSE.txt` to `%ProgramFiles%\flowers`, adds Start Menu and
Desktop shortcuts, shows the MIT licence in the wizard, and registers an entry in
*Apps & features*. WiX v6/v7 are avoided because they require accepting the
paid Open Source Maintenance Fee licence.

**macOS — `.dmg`** (built with [cargo-packager](https://github.com/crabnebula-dev/cargo-packager),
the bundler from the Tauri project):

```bash
cargo install cargo-packager --locked
cargo build --release --bin flowers-gui
cargo packager --release -f dmg
# -> target/release/flowers_0.2.0_<arch>.dmg
```

A `.dmg` can only be produced on macOS (`hdiutil`) and the `.msi` only on Windows,
so `.github/workflows/installers.yml` builds both on GitHub-hosted runners;
pushing a `v*` tag also attaches the installers to the release. The bundles are
unsigned, so on macOS open the app once via **right-click → Open** to get past
Gatekeeper. The complete local packaging guide, including WiX setup, version
bumps, icon regeneration, and code-signing notes, is in
[`COMPILING.md`](COMPILING.md).

App icons live in `icons/` and are generated from `logo.jpeg`:

```bash
cargo run --release --example generate_icons
```

## Quick Start

### GUI

```bash
cargo run --bin flowers-gui --release
```

1. Click **Load FCS File** (or use **File ▸ Load FCS** from the top menu). The axes
   default to **FSC-H vs SSC-H** when those channels exist.
2. Override the **X** and **Y** parameters from the dropdowns (human-readable names like "FITC-H", "PE-A").
3. **Drag on the scatter plot** to create a gate, or click **+ Add Gate**. Use the
   **New gate type** selector to draw rectangles, ellipses, polygons, quadrants, or bilinear gates.
   A **bilinear** gate is a line gate: it selects the events **under** the line you draw.
4. Open **Axis options** to set each axis to linear/log, edit the X/Y ranges, or hit
   **Auto** to fit the axis to the data.
5. Open **Point & view options** to change the dot colour, enable **density gradient**
   layering (on by default), or switch the view to **Dots**, **Contour**, or **Histogram**.
6. Gates appear in the **Gate tree** on the right, nested like a traditional flow cytometer gating hierarchy; select a gate to
   edit its geometry, name, colour, or parent. A selected gate shows **drag handles** on
   the plot (corner/edge handles enlarge or stretch, the diamond handle rotates, dragging the body
   moves it) plus **nudge / rotate / scale** buttons in the editor. Click **↗** to open a
   detached window showing only that population — it has its own axes, ranges, scales,
   colour, view and gating controls.
7. Use **File ▸ Export SVG** / **File ▸ Export Image…** for a single plot, and **File ▸ Export CSV** for
   population counts and percentages across every loaded sample. Switch between the
   **Dark** and **Light** themes from **Settings ▸ Theme**. When you load a new file while
   gates exist, a prompt asks whether to apply the current gating strategy to it; each
   sample also has a **gates** checkbox in the sample list.
8. Add panels in the **Layout editor** (from the top menu) and drag, resize and
   reorder plots on a live canvas. Select a panel to **rotate, resize, recolour,
   re-font, or rename its axis labels** before exporting the composed figure as
   **SVG** or a raster image (**PNG / JPEG / TIFF**).
9. **Undo** edits with `Ctrl+Z` and **redo** with `Ctrl+Shift+Z` (or the **Edit**
   menu). Save your analysis with **File ▸ Save Workspace…** and reopen it later
   with **File ▸ Load Workspace…**; the FCS files are re-read automatically.

### CLI

```bash
# Inspect an FCS file
cargo run -- load data/D1_WT.fcs

# Gate a population and report event counts (gate types: rect, ellipse, quadrant, bilinear)
cargo run -- gate data/D1_WT.fcs Live rect 0 1 0.0 1000000.0 0.0 1000000.0
cargo run -- gate data/D1_WT.fcs Wedge bilinear 0 1 0.0 1000000.0 0.0 1000000.0

# Compute statistics (mean, median, SD, CV, geo-MFI...)
cargo run -- stats data/D1_WT.fcs Live 0 1 0.0 1000000.0 0.0 1000000.0

# Export an SVG dot plot
cargo run -- plot data/D1_WT.fcs plot.svg 0 1

# Export an SVG histogram
cargo run -- hist data/D1_WT.fcs hist.svg 0

# Apply spillover compensation from a CSV matrix
cargo run -- compensate data/D1_WT.fcs matrix.csv
```

## Example Workflow (CLI)

```bash
# 1. Load and inspect
cargo run -- load data/D1_WT.fcs

# 2. Create a "Live" gate on FSC-H vs SSC-H (params 0 and 1)
cargo run -- gate data/D1_WT.fcs Live rect 0 1 0.0 1000000.0 0.0 1000000.0

# 3. Get full statistics for the gated population
cargo run -- stats data/D1_WT.fcs Live 0 1 0.0 1000000.0 0.0 1000000.0

# 4. Visualize
cargo run -- plot data/D1_WT.fcs live_plot.svg 0 1
```

## Project Structure

```
flowers/
├── Cargo.toml          # Manifest & dependencies
├── README.md           # This file
├── COMPILING.md        # macOS .dmg / Windows .msi build guide
├── LICENSE
├── src/
│   ├── lib.rs          # Library crate root (module exports)
│   ├── main.rs         # CLI binary (`flowers`)
│   ├── gui_main.rs     # GUI binary (`flowers-gui`)
│   ├── fcs.rs          # FCS 2.0/3.0/3.1 parser
│   ├── gating.rs       # Gates: rect, ellipse, polygon, quadrant, bilinear, boolean, range, time, mask
│   ├── gatingml.rs     # Gating-ML 1.5/2.0 import/export
│   ├── magnetic.rs     # Density-field magnetic snapping for gate drawing
│   ├── compensation.rs # Spillover-matrix compensation
│   ├── statistics.rs   # Population statistics (count, %, mean, SD, CV, geo-MFI)
│   ├── plot.rs         # SVG plots, density grids & contour extraction
│   ├── layout.rs       # Layout editor: compose plots into one figure
│   ├── raster.rs       # Rasterise SVG figures to PNG / JPEG / TIFF
│   ├── export.rs       # CSV reports of population counts and percentages
│   ├── project.rs      # Workspace (.wsp) file format (save / load analysis)
│   ├── workspace.rs    # Experiment workspace & population trees
│   └── gui.rs          # egui desktop GUI
├── data/               # Example FCS files
│   ├── D1_WT.fcs
│   └── D2_WT + Recom.fcs
├── examples/           # Example programs
│   ├── gen_fcs.rs      # Generate synthetic FCS files for testing
│   └── generate_icons.rs # Regenerate icons/ from logo.jpeg
├── icons/              # App icons for .msi / .dmg / window icon
├── packaging/windows/  # WiX source + script that builds the .msi
├── .github/workflows/  # CI: builds the .msi and .dmg installers
└── target/             # Build output (gitignored)
```

## Library Usage

`flowers` is also a library. Add to your `Cargo.toml`:

```toml
[dependencies]
flowers = { path = "../flowers" }
```

```rust
use flowers::fcs::FcsParser;
use flowers::gating::{RectangularGate, Gate};
use flowers::statistics::{compute_profile, print_profile};
use ndarray::array2;

// 1. Parse an FCS file
let fcs = FcsParser::parse_bytes(&fc_bytes)?;

// 2. Gate a population
let gate = RectangularGate::new(0, 1, 0.0, 1000000.0, 0.0, 1000000.0);
let indices = gate.filter(&fcs.data);

// 3. Compute statistics
let param_names: Vec<String> = fcs.parameters.iter().map(|p| p.name.clone()).collect();
let profile = compute_profile("Live", &fcs.data, &indices, &param_names, None, Some(fcs.event_count));
print_profile(&profile);
```

## Supported FCS Features

- Versions: FCS 2.0, 3.0, 3.1
- Data types: `$DATATYPE/F` (32-bit float), `$DATATYPE/D` (64-bit double)
- Byte order: `$BYTEORD/1,2,3,4` (little-endian), `$BYTEORD/4,3,2,1` (big-endian)
- Segment pointers: 0-indexed byte offsets (real-world FCS 3.1 compatible)

## Requirements

- Rust 1.99 or later
- No GPU required for the GUI (egui with software/GL backend)
- Raster image export (PNG / JPEG / TIFF) uses [`resvg`](https://github.com/RazrFalcon/resvg)
  and [`image`](https://github.com/image-rs/image); on Linux, installing `fontconfig`
  and a system font (e.g. DejaVu) lets plot labels render into raster exports.

## Contributing

Contributions are welcome! Please open an issue or pull request.

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/your-feature`)
3. Commit your changes (`git commit -m 'Add some feature'`)
4. Push to the branch (`git push origin feature/your-feature`)
5. Open a Pull Request

## License

This project is licensed under the MIT License — see the [LICENSE](LICENSE) file for details.

## Acknowledgments

Inspired by flow cytometers (e.g. BD FACS) and the open-source flow cytometry ecosystem. Built with [egui](https://github.com/emilk/egui), [ndarray](https://github.com/rust-ndarray/ndarray), [rfd](https://github.com/RustFileDialog/rfd), and [thiserror](https://github.com/dtolnay/thiserror).
