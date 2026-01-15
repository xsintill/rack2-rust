mod app;
mod constants;
mod menu;
mod midi_manager;
mod module_renderer;
mod project_manager;
mod rack_workspace;
mod selection_manager;
mod settings_manager;
mod shortcuts;
mod types;
mod undo;

#[cfg(test)]
mod test_utils;

#[cfg(test)]
#[path = "main.test.rs"]
mod tests;

fn main() -> eframe::Result<()> {
    let native_options = options();
    run(native_options)
}

fn options() -> eframe::NativeOptions {
    eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default().with_inner_size([1280.0, 800.0]),
        ..Default::default()
    }
}

#[cfg(not(test))]
fn run(options: eframe::NativeOptions) -> eframe::Result<()> {
    eframe::run_native("Rack 2 Rust", options, Box::new(|cc| Box::new(app::RackApp::new(cc))))
}

#[cfg(test)]
fn run(_options: eframe::NativeOptions) -> eframe::Result<()> {
    Ok(())
}
