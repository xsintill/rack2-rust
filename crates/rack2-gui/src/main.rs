mod app;
mod constants;
mod menu;
mod module_renderer;
mod settings;
mod types;
mod undo;

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default().with_inner_size([1280.0, 800.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Rack 2 Rust",
        native_options,
        Box::new(|cc| Box::new(app::RackApp::new(cc))),
    )
}
