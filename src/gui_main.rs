use eframe::egui;
use flowers::gui::FlowersApp;
use std::path::PathBuf;

/// Build the native window icon from the same rounded logo used by the header
/// and the packaging assets.
fn logo_icon() -> Option<egui::IconData> {
    flowers::gui::logo_icon_data()
}

fn main() -> eframe::Result {
    env_logger::init();

    // Any paths given on the command line are loaded at startup.
    let paths: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();

    let mut viewport = egui::ViewportBuilder::default()
        // Fits a 1280×720 logical desktop (e.g. a 1920×1080 laptop at 150 %
        // scaling). The old 1400×900 default was larger than the usable area,
        // so the side panels and the plot footer were clipped on laptops.
        .with_inner_size([1180.0, 720.0])
        .with_min_inner_size([860.0, 560.0])
        .with_app_id("flowers")
        .with_title("flowers — flow cytometry analysis");
    if let Some(icon) = logo_icon() {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "flowers-gui",
        options,
        Box::new(move |cc| {
            // Register an egui image loader that can decode `bytes://` images so
            // the window icon / header logo actually render.
            cc.egui_ctx
                .add_image_loader(std::sync::Arc::new(flowers::gui::FlowersImageLoader));
            let mut app = FlowersApp::default();
            app.open_paths(&paths);
            Ok(Box::new(app))
        }),
    )
}
