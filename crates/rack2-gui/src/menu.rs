use crate::app::RackApp;
use eframe::egui::{self, Button, Key, KeyboardShortcut, Modifiers};

pub fn show_menu_bar(ctx: &egui::Context, app: &mut RackApp) {
    egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
        egui::menu::bar(ui, |ui| {
            ui.menu_button("File", |ui| {
                // New
                if ui
                    .add(
                        Button::new("New")
                            .shortcut_text(ctx.format_shortcut(&KeyboardShortcut::new(
                                Modifiers::CTRL,
                                Key::N,
                            ))),
                    )
                    .clicked()
                {
                    // Placeholder action
                    println!("New File clicked");
                    ui.close_menu();
                }

                // Open
                if ui
                    .add(
                        Button::new("Open")
                            .shortcut_text(ctx.format_shortcut(&KeyboardShortcut::new(
                                Modifiers::CTRL,
                                Key::O,
                            ))),
                    )
                    .clicked()
                {
                    println!("Open File clicked");
                    ui.close_menu();
                }

                // Open Recent Submenu
                ui.menu_button("Open recent", |ui| {
                    if app.recent_files.is_empty() {
                        ui.label("No recent files");
                    } else {
                        for file in &app.recent_files {
                            if ui.button(file).clicked() {
                                println!("Opening recent file: {}", file);
                                // Logic to load file would go here
                                ui.close_menu();
                            }
                        }
                    }
                });

                // Save
                if ui
                    .add(
                        Button::new("Save")
                            .shortcut_text(ctx.format_shortcut(&KeyboardShortcut::new(
                                Modifiers::CTRL,
                                Key::S,
                            ))),
                    )
                    .clicked()
                {
                    println!("Save clicked");
                    ui.close_menu();
                }

                // Save As
                if ui
                    .add(
                        Button::new("Save as")
                            .shortcut_text(ctx.format_shortcut(&KeyboardShortcut::new(
                                Modifiers::CTRL | Modifiers::SHIFT,
                                Key::S,
                            ))),
                    )
                    .clicked()
                {
                    println!("Save As clicked");
                    ui.close_menu();
                }

                if ui.button("Save a copy").clicked() {
                    ui.close_menu();
                }

                // Revert
                if ui
                    .add(
                        Button::new("Revert")
                            .shortcut_text(ctx.format_shortcut(&KeyboardShortcut::new(
                                Modifiers::CTRL | Modifiers::SHIFT,
                                Key::O,
                            ))),
                    )
                    .clicked()
                {
                    println!("Revert clicked");
                    ui.close_menu();
                }

                if ui.button("Overwrite template").clicked() {
                    ui.close_menu();
                }

                ui.separator();

                if ui.button("Import Selection").clicked() {
                    ui.close_menu();
                }

                ui.separator();

                // Quit
                if ui
                    .add(
                        Button::new("Quit")
                            .shortcut_text(ctx.format_shortcut(&KeyboardShortcut::new(
                                Modifiers::CTRL,
                                Key::Q,
                            ))),
                    )
                    .clicked()
                {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });

            ui.menu_button("Edit", |ui| {
                if ui.button("Undo").clicked() {
                    ui.close_menu();
                }
                if ui.button("Redo").clicked() {
                    ui.close_menu();
                }
            });

            ui.menu_button("View", |ui| {
                ui.label("Zoom");
            });

            ui.menu_button("Engine", |ui| {
                ui.label("Sample Rate");
            });

            ui.menu_button("Library", |ui| {
                ui.label("Manage Plugins");
            });

            ui.menu_button("Help", |ui| {
                ui.label("About");
            });
        });
    });
}
