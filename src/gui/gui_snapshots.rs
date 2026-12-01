//! Offscreen GUI snapshots.
//!
//! These tests render the real `FlowersApp` through egui and a headless wgpu
//! device, then write PNGs to `target/gui-snapshots/`. They are ignored by
//! default because they need a GPU adapter; run them with
//!
//! ```text
//! cargo test gui_snapshot -- --ignored --test-threads=1
//! ```
//!
//! The images are the evidence used while reworking the toolbar, detached
//! windows, layout editor and table editor.

use super::*;
use std::path::PathBuf;

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 800;

/// Render the app for one frame and return the pixels as RGBA.
struct SnapshotRenderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: egui_wgpu::Renderer,
    format: wgpu::TextureFormat,
}

impl SnapshotRenderer {
    fn new() -> Self {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            ..Default::default()
        });
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            compatible_surface: None,
            force_fallback_adapter: false,
        }))
        .expect("no GPU adapter available for GUI snapshots");
        let (device, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("flowers-gui-snapshot"),
                required_features: wgpu::Features::empty(),
                required_limits:
                    wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits()),
                memory_hints: wgpu::MemoryHints::default(),
            },
            None,
        ))
        .expect("could not create GUI snapshot device");
        let format = wgpu::TextureFormat::Rgba8UnormSrgb;
        let renderer = egui_wgpu::Renderer::new(&device, format, None, 1, false);
        Self {
            device,
            queue,
            renderer,
            format,
        }
    }

    fn render(&mut self, ctx: &egui::Context, output: egui::FullOutput) -> image::RgbaImage {
        let pixels_per_point = output.pixels_per_point;
        let primitives = ctx.tessellate(output.shapes, pixels_per_point);
        let descriptor = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [WIDTH, HEIGHT],
            pixels_per_point,
        };
        for (id, delta) in &output.textures_delta.set {
            self.renderer
                .update_texture(&self.device, &self.queue, *id, delta);
        }
        let target = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("snapshot-target"),
            size: wgpu::Extent3d {
                width: WIDTH,
                height: HEIGHT,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = target.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("snapshot-encoder"),
            });
        let user_cmd_bufs = self.renderer.update_buffers(
            &self.device,
            &self.queue,
            &mut encoder,
            &primitives,
            &descriptor,
        );
        {
            let mut pass = encoder
                .begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("snapshot-pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color {
                                r: 0.02,
                                g: 0.02,
                                b: 0.03,
                                a: 1.0,
                            }),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                })
                .forget_lifetime();
            self.renderer.render(&mut pass, &primitives, &descriptor);
        }
        // Copy the rendered texture into a mapped buffer, honouring wgpu's
        // 256-byte row alignment.
        let bytes_per_pixel = 4u32;
        let unpadded = WIDTH * bytes_per_pixel;
        let padding = (256 - (unpadded % 256)) % 256;
        let padded = unpadded + padding;
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("snapshot-readback"),
            size: (padded * HEIGHT) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        encoder.copy_texture_to_buffer(
            wgpu::ImageCopyTexture {
                texture: &target,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::ImageCopyBuffer {
                buffer: &buffer,
                layout: wgpu::ImageDataLayout {
                    offset: 0,
                    bytes_per_row: Some(padded),
                    rows_per_image: Some(HEIGHT),
                },
            },
            wgpu::Extent3d {
                width: WIDTH,
                height: HEIGHT,
                depth_or_array_layers: 1,
            },
        );
        self.queue.submit(
            user_cmd_bufs
                .into_iter()
                .chain(std::iter::once(encoder.finish())),
        );
        let slice = buffer.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        let _ = self.device.poll(wgpu::Maintain::Wait);
        let data = slice.get_mapped_range();
        let mut pixels = Vec::with_capacity((WIDTH * HEIGHT * 4) as usize);
        for row in 0..HEIGHT {
            let start = (row * padded) as usize;
            pixels.extend_from_slice(&data[start..start + unpadded as usize]);
        }
        drop(data);
        buffer.unmap();
        for id in &output.textures_delta.free {
            self.renderer.free_texture(id);
        }
        image::RgbaImage::from_raw(WIDTH, HEIGHT, pixels).expect("snapshot buffer size")
    }
}

fn snapshot_dir() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/gui-snapshots");
    std::fs::create_dir_all(&dir).expect("create snapshot dir");
    dir
}

fn sample_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data/D1_WT.fcs")
}

/// Build an app with a real sample loaded and a few gates.
///
/// The coordinates are in *data* units (FSC-H is roughly 0–6e6, SSC-H
/// 0–2.6e6), so the gates actually contain events. Gates near the origin used
/// to make every snapshot show empty populations.
fn demo_app() -> FlowersApp {
    let mut app = FlowersApp::default();
    app.load_file(&sample_path());
    app.show_grid = true;
    app.create_gate_from_drag([1_200_000.0, 400_000.0], [4_500_000.0, 1_600_000.0]);
    app.selected_gate = Some(0);
    app.create_gate_from_drag([1_800_000.0, 600_000.0], [3_500_000.0, 1_300_000.0]);
    app.selected_gate = Some(0);
    app
}

fn run_frames(
    app: &mut FlowersApp,
    renderer: &mut SnapshotRenderer,
    frames: usize,
) -> (egui::Context, image::RgbaImage) {
    let ctx = egui::Context::default();
    ctx.add_image_loader(std::sync::Arc::new(FlowersImageLoader));
    let raw_input = || egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::pos2(0.0, 0.0),
            egui::vec2(WIDTH as f32, HEIGHT as f32),
        )),
        ..Default::default()
    };
    let mut image = None;
    for _ in 0..frames {
        let output = ctx.run(raw_input(), |ctx| app.draw(ctx));
        image = Some(renderer.render(&ctx, output));
    }
    (ctx, image.expect("at least one frame"))
}

fn save(name: &str, image: &image::RgbaImage) {
    let path = snapshot_dir().join(format!("{name}.png"));
    image.save(&path).expect("write snapshot");
    eprintln!("snapshot: {}", path.display());
}

#[test]
#[ignore = "needs a GPU adapter; run explicitly to produce GUI screenshots"]
fn gui_snapshot_main_window() {
    let mut renderer = SnapshotRenderer::new();
    let mut app = demo_app();
    let (_, image) = run_frames(&mut app, &mut renderer, 3);
    save("main-window", &image);
}

#[test]
#[ignore = "needs a GPU adapter; run explicitly to produce GUI screenshots"]
fn gui_snapshot_detached_window() {
    let mut renderer = SnapshotRenderer::new();
    let mut app = demo_app();
    app.open_popout(0);
    let (_, image) = run_frames(&mut app, &mut renderer, 3);
    save("detached-window", &image);
}

#[test]
#[ignore = "needs a GPU adapter; run explicitly to produce GUI screenshots"]
fn gui_snapshot_detached_gating() {
    let mut renderer = SnapshotRenderer::new();
    let mut app = demo_app();
    app.open_popout(0);
    if let Some(st) = app.popouts.first_mut() {
        st.tab = PopoutTab::Gating;
        st.selected_gate = Some(0);
    }
    let (_, image) = run_frames(&mut app, &mut renderer, 3);
    save("detached-gating", &image);
}

#[test]
#[ignore = "needs a GPU adapter; run explicitly to produce GUI screenshots"]
fn gui_snapshot_detached_axes() {
    let mut renderer = SnapshotRenderer::new();
    let mut app = demo_app();
    app.open_popout(0);
    if let Some(st) = app.popouts.first_mut() {
        st.tab = PopoutTab::Axes;
    }
    let (_, image) = run_frames(&mut app, &mut renderer, 3);
    save("detached-axes", &image);
}

#[test]
#[ignore = "needs a GPU adapter; run explicitly to produce GUI screenshots"]
fn gui_snapshot_detached_histogram_log_x() {
    let mut renderer = SnapshotRenderer::new();
    let mut app = demo_app();
    app.open_popout(0);
    if let Some(st) = app.popouts.first_mut() {
        st.tab = PopoutTab::Style;
        st.view = ViewMode::Histogram;
        st.x_scale = AxisScale::Log;
        st.y_scale = AxisScale::Log;
        st.x_range = (1.0e4, 1.0e7);
        st.selected_gate = None;
    }
    let (_, image) = run_frames(&mut app, &mut renderer, 3);
    save("detached-histogram-log-x", &image);
}

#[test]
#[ignore = "needs a GPU adapter; run explicitly to produce GUI screenshots"]
fn gui_snapshot_detached_histogram_log_y() {
    let mut renderer = SnapshotRenderer::new();
    let mut app = demo_app();
    app.open_popout(0);
    if let Some(st) = app.popouts.first_mut() {
        st.tab = PopoutTab::Style;
        st.view = ViewMode::Histogram;
        st.y_scale = AxisScale::Log;
    }
    let (_, image) = run_frames(&mut app, &mut renderer, 3);
    save("detached-histogram-log-y", &image);
}

#[test]
#[ignore = "needs a GPU adapter; run explicitly to produce GUI screenshots"]
fn gui_snapshot_main_histogram() {
    let mut renderer = SnapshotRenderer::new();
    let mut app = demo_app();
    app.view_mode = ViewMode::Histogram;
    let (_, image) = run_frames(&mut app, &mut renderer, 3);
    save("main-histogram", &image);
}

#[test]
#[ignore = "needs a GPU adapter; run explicitly to produce GUI screenshots"]
fn gui_snapshot_detached_histogram() {
    let mut renderer = SnapshotRenderer::new();
    let mut app = demo_app();
    app.open_popout(0);
    if let Some(st) = app.popouts.first_mut() {
        st.tab = PopoutTab::Style;
        st.view = ViewMode::Histogram;
    }
    let (_, image) = run_frames(&mut app, &mut renderer, 3);
    save("detached-histogram", &image);
}

#[test]
#[ignore = "needs a GPU adapter; run explicitly to produce GUI screenshots"]
fn gui_snapshot_detached_style() {
    let mut renderer = SnapshotRenderer::new();
    let mut app = demo_app();
    app.open_popout(0);
    if let Some(st) = app.popouts.first_mut() {
        st.tab = PopoutTab::Style;
    }
    let (_, image) = run_frames(&mut app, &mut renderer, 3);
    save("detached-style", &image);
}

#[test]
#[ignore = "needs a GPU adapter; run explicitly to produce GUI screenshots"]
fn gui_snapshot_layout_editor() {
    let mut renderer = SnapshotRenderer::new();
    let mut app = demo_app();
    app.add_layout_current();
    app.layout_open = true;
    app.layout_selected = Some(0);
    let (_, image) = run_frames(&mut app, &mut renderer, 3);
    save("layout-editor", &image);
}

#[test]
#[ignore = "needs a GPU adapter; run explicitly to produce GUI screenshots"]
fn gui_snapshot_table_editor() {
    let mut renderer = SnapshotRenderer::new();
    let mut app = demo_app();
    app.table_open = true;
    let (_, image) = run_frames(&mut app, &mut renderer, 3);
    save("table-editor", &image);
}
