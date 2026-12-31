use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui;
use fariseda_app::app::App;
use fariseda_app::theme;

fn load_icon() -> Option<Arc<egui::IconData>> {
    let bytes = include_bytes!("../assets/icon.png");
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (width, height) = img.dimensions();
    Some(Arc::new(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    }))
}

fn main() -> eframe::Result<()> {
    let initial = std::env::args()
        .skip(1)
        .find(|a| !a.starts_with('-'))
        .map(PathBuf::from);
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("FarisEDA")
        .with_app_id("FarisEDA")
        .with_inner_size([1440.0, 900.0])
        .with_min_inner_size([1100.0, 720.0]);
    if let Some(icon) = load_icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "FarisEDA",
        options,
        Box::new(|cc| {
            let app = App::new(initial);
            theme::install_fonts(&cc.egui_ctx, app.lang);
            Ok(Box::new(app))
        }),
    )
}
