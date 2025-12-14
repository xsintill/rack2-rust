use crate::app::RackApp;
use eframe::egui::{self, Button, Color32, Key, KeyboardShortcut, Modifiers, RichText};

pub fn show_menu_bar(ctx: &egui::Context, app: &mut RackApp) {
    egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
        egui::menu::bar(ui, |ui| {
            ui.style_mut().spacing.button_padding = egui::vec2(8.0, 2.0); // Add some padding

            ui.menu_button("File", |ui| {
                ui.set_min_width(220.0);
                ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), |ui| {
                    // New
                    if ui
                        .add(Button::new("New").wrap(false).shortcut_text(
                            ctx.format_shortcut(&KeyboardShortcut::new(Modifiers::CTRL, Key::N)),
                        ))
                        .clicked()
                    {
                        let mut engine = app.engine.lock().unwrap();
                        engine.clear();
                        app.current_path = None;
                        app.is_dirty = false;
                        app.status_msg = "New patch".to_string();

                        // Try to load template
                        if let Some(template_path) = RackApp::get_template_path() {
                            if template_path.exists() {
                                if let Ok(content) = std::fs::read_to_string(&template_path) {
                                    if let Ok(_) =
                                        rack2_loader::load_from_json(&content, &mut *engine)
                                    {
                                        app.status_msg = "New patch (from template)".to_string();
                                    }
                                }
                            }
                        }
                        ui.close_menu();
                    }

                    // Open
                    if ui
                        .add(Button::new("Open").wrap(false).shortcut_text(
                            ctx.format_shortcut(&KeyboardShortcut::new(Modifiers::CTRL, Key::O)),
                        ))
                        .clicked()
                    {
                        ui.close_menu();
                        let user_dir = RackApp::get_user_dir();
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Rack 2 Patch", &["rack", "json"])
                            .set_directory(user_dir.unwrap_or(std::path::PathBuf::from(".")))
                            .pick_file()
                        {
                            app.load_patch(path);
                        }
                    }

                    // Open Recent Submenu
                    ui.menu_button("Open recent", |ui| {
                        ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), |ui| {
                            if app.recent_files.is_empty() {
                                ui.label(RichText::new("No recent files").color(Color32::RED));
                            } else {
                                let mut file_to_load = None;
                                for file in &app.recent_files {
                                    // Display without extension
                                    let label = file
                                        .file_stem()
                                        .and_then(|s| s.to_str())
                                        .unwrap_or("Unknown");

                                    if ui.add(Button::new(label).wrap(false)).clicked() {
                                        file_to_load = Some(file.clone());
                                        ui.close_menu();
                                    }
                                }

                                if let Some(path) = file_to_load {
                                    app.load_patch(path);
                                }
                            }
                        });
                    });

                    // Save
                    if ui
                        .add(Button::new("Save").wrap(false).shortcut_text(
                            ctx.format_shortcut(&KeyboardShortcut::new(Modifiers::CTRL, Key::S)),
                        ))
                        .clicked()
                    {
                        ui.close_menu();
                        let mut saved = false;
                        if let Some(path) = &app.current_path {
                            let engine = app.engine.lock().unwrap();
                            let patch = engine.to_patch();
                            if let Ok(json) = serde_json::to_string_pretty(&patch) {
                                if std::fs::write(path, json).is_ok() {
                                    app.is_dirty = false;
                                    app.status_msg = "Saved".to_string();
                                    saved = true;
                                }
                            }
                        }

                        if !saved && app.current_path.is_none() {
                            // Trigger Save As behavior
                            let user_dir = RackApp::get_user_dir();
                            if let Some(path) = rfd::FileDialog::new()
                                .add_filter("Rack 2 Patch", &["rack"])
                                .set_directory(user_dir.unwrap_or(std::path::PathBuf::from(".")))
                                .save_file()
                            {
                                let engine = app.engine.lock().unwrap();
                                let patch = engine.to_patch();
                                if let Ok(json) = serde_json::to_string_pretty(&patch) {
                                    if std::fs::write(&path, json).is_ok() {
                                        drop(engine); // Unlock before mutating app
                                        app.current_path = Some(path.clone());
                                        app.is_dirty = false;
                                        app.status_msg = "Saved".to_string();
                                        app.add_recent_file(path);
                                    }
                                }
                            }
                        }
                    }

                    // Save As
                    if ui
                        .add(Button::new("Save as").wrap(false).shortcut_text(ctx.format_shortcut(
                            &KeyboardShortcut::new(Modifiers::CTRL | Modifiers::SHIFT, Key::S),
                        )))
                        .clicked()
                    {
                        ui.close_menu();
                        let user_dir = RackApp::get_user_dir();
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Rack 2 Patch", &["rack"])
                            .set_directory(user_dir.unwrap_or(std::path::PathBuf::from(".")))
                            .save_file()
                        {
                            let engine = app.engine.lock().unwrap();
                            let patch = engine.to_patch();
                            if let Ok(json) = serde_json::to_string_pretty(&patch) {
                                if std::fs::write(&path, json).is_ok() {
                                    drop(engine); // Unlock before mutating app
                                    app.current_path = Some(path.clone());
                                    app.is_dirty = false;
                                    app.status_msg = "Saved".to_string();
                                    app.add_recent_file(path);
                                }
                            }
                        }
                    }

                    if ui.add(Button::new("Save a copy").wrap(false)).clicked() {
                        ui.close_menu();
                        let user_dir = RackApp::get_user_dir();
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Rack 2 Patch", &["rack"])
                            .set_directory(user_dir.unwrap_or(std::path::PathBuf::from(".")))
                            .save_file()
                        {
                            let engine = app.engine.lock().unwrap();
                            let patch = engine.to_patch();
                            if let Ok(json) = serde_json::to_string_pretty(&patch) {
                                if std::fs::write(&path, json).is_ok() {
                                    app.status_msg = "Saved copy".to_string();
                                    // NOTE: We do NOT update app.current_path or app.is_dirty
                                    // "Save a copy" saves the state but keeps you editing the ORIGINAL file.
                                } else {
                                    app.status_msg = "Failed to save copy".to_string();
                                }
                            }
                        }
                    }

                    // Revert
                    if ui
                        .add(Button::new("Revert").wrap(false).shortcut_text(ctx.format_shortcut(
                            &KeyboardShortcut::new(Modifiers::CTRL | Modifiers::SHIFT, Key::O),
                        )))
                        .clicked()
                    {
                        ui.close_menu();
                        if let Some(path) = &app.current_path {
                            app.load_patch(path.clone());
                            app.status_msg = "Reverted patch".to_string();
                        } else {
                            // If no file is associated, maybe just clear?
                            // VCV Rack usually disables Revert if not saved, but for now we can just warn
                            app.status_msg = "Cannot revert: No file saved".to_string();
                        }
                    }

                    if ui.add(Button::new("Overwrite template").wrap(false)).clicked() {
                        ui.close_menu();
                        if let Some(template_path) = RackApp::get_template_path() {
                            if let Some(parent) = template_path.parent() {
                                let _ = std::fs::create_dir_all(parent);
                            }
                            let engine = app.engine.lock().unwrap();
                            let patch = engine.to_patch();
                            if let Ok(json) = serde_json::to_string_pretty(&patch) {
                                if std::fs::write(&template_path, json).is_ok() {
                                    app.status_msg = "Template overwritten".to_string();
                                } else {
                                    app.status_msg = "Failed to overwrite template".to_string();
                                }
                            }
                        }
                    }

                    ui.separator();

                    if ui.add(Button::new("Import Selection").wrap(false)).clicked() {
                        ui.close_menu();
                        let user_dir = RackApp::get_user_dir();
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Rack 2 Patch", &["rack", "json"])
                            .set_directory(user_dir.unwrap_or(std::path::PathBuf::from(".")))
                            .pick_file()
                        {
                            app.import_selection(path);
                        }
                    }

                    ui.separator();

                    // Quit
                    if ui
                        .add(Button::new("Quit").wrap(false).shortcut_text(
                            ctx.format_shortcut(&KeyboardShortcut::new(Modifiers::CTRL, Key::Q)),
                        ))
                        .clicked()
                    {
                        // Save autosave before quit
                        app.save_autosave();
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
            });

            ui.menu_button("Edit", |ui| {
                ui.set_min_width(220.0); // Force a minimum width for the Edit menu
                ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), |ui| {
                    // Undo
                    if ui
                        .add(
                            Button::new(RichText::new("Undo").color(Color32::RED))
                                .wrap(false)
                                .shortcut_text(ctx.format_shortcut(&KeyboardShortcut::new(
                                    Modifiers::CTRL,
                                    Key::Z,
                                ))),
                        )
                        .clicked()
                    {
                        println!("Undo clicked");
                        ui.close_menu();
                    }

                    // Redo
                    if ui
                        .add(
                            Button::new(RichText::new("Redo").color(Color32::RED))
                                .wrap(false)
                                .shortcut_text(ctx.format_shortcut(&KeyboardShortcut::new(
                                    Modifiers::CTRL | Modifiers::SHIFT,
                                    Key::Z,
                                ))),
                        )
                        .clicked()
                    {
                        println!("Redo clicked");
                        ui.close_menu();
                    }

                    // Clear cables
                    if ui
                        .add(
                            Button::new(RichText::new("Clear cables").color(Color32::RED))
                                .wrap(false),
                        )
                        .clicked()
                    {
                        println!("Clear cables clicked");
                        ui.close_menu();
                    }

                    ui.separator();

                    // 0 selected modules (Label)
                    ui.label("0 selected modules");

                    // Select all
                    if ui
                        .add(
                            Button::new(RichText::new("Select all").color(Color32::RED))
                                .wrap(false)
                                .shortcut_text(ctx.format_shortcut(&KeyboardShortcut::new(
                                    Modifiers::CTRL,
                                    Key::A,
                                ))),
                        )
                        .clicked()
                    {
                        println!("Select all clicked");
                        ui.close_menu();
                    }

                    // Deselect
                    if ui
                        .add(
                            Button::new(RichText::new("Deselect").color(Color32::RED))
                                .wrap(false)
                                .shortcut_text(ctx.format_shortcut(&KeyboardShortcut::new(
                                    Modifiers::CTRL | Modifiers::SHIFT,
                                    Key::A,
                                ))),
                        )
                        .clicked()
                    {
                        println!("Deselect clicked");
                        ui.close_menu();
                    }

                    // Copy
                    if ui
                        .add(
                            Button::new(RichText::new("Copy").color(Color32::RED))
                                .wrap(false)
                                .shortcut_text(ctx.format_shortcut(&KeyboardShortcut::new(
                                    Modifiers::CTRL,
                                    Key::C,
                                ))),
                        )
                        .clicked()
                    {
                        println!("Copy clicked");
                        ui.close_menu();
                    }

                    // Paste
                    if ui
                        .add(
                            Button::new(RichText::new("Paste").color(Color32::RED))
                                .wrap(false)
                                .shortcut_text(ctx.format_shortcut(&KeyboardShortcut::new(
                                    Modifiers::CTRL,
                                    Key::V,
                                ))),
                        )
                        .clicked()
                    {
                        println!("Paste clicked");
                        ui.close_menu();
                    }

                    // Save selection as
                    if ui
                        .add(
                            Button::new(RichText::new("Save selection as").color(Color32::RED))
                                .wrap(false),
                        )
                        .clicked()
                    {
                        println!("Save selection as clicked");
                        ui.close_menu();
                    }

                    // Initialize
                    if ui
                        .add(
                            Button::new(RichText::new("Initialize").color(Color32::RED))
                                .wrap(false)
                                .shortcut_text(ctx.format_shortcut(&KeyboardShortcut::new(
                                    Modifiers::CTRL,
                                    Key::I,
                                ))),
                        )
                        .clicked()
                    {
                        println!("Initialize clicked");
                        ui.close_menu();
                    }

                    // Randomize
                    if ui
                        .add(
                            Button::new(RichText::new("Randomize").color(Color32::RED))
                                .wrap(false)
                                .shortcut_text(ctx.format_shortcut(&KeyboardShortcut::new(
                                    Modifiers::CTRL,
                                    Key::R,
                                ))),
                        )
                        .clicked()
                    {
                        println!("Randomize clicked");
                        ui.close_menu();
                    }

                    // Disconnect cables
                    if ui
                        .add(
                            Button::new(RichText::new("Disconnect cables").color(Color32::RED))
                                .wrap(false)
                                .shortcut_text(ctx.format_shortcut(&KeyboardShortcut::new(
                                    Modifiers::CTRL,
                                    Key::U,
                                ))),
                        )
                        .clicked()
                    {
                        println!("Disconnect cables clicked");
                        ui.close_menu();
                    }

                    // Bypass
                    if ui
                        .add(
                            Button::new(RichText::new("Bypass").color(Color32::RED))
                                .wrap(false)
                                .shortcut_text(ctx.format_shortcut(&KeyboardShortcut::new(
                                    Modifiers::CTRL,
                                    Key::E,
                                ))),
                        )
                        .clicked()
                    {
                        println!("Bypass clicked");
                        ui.close_menu();
                    }

                    // Duplicate
                    if ui
                        .add(
                            Button::new(RichText::new("Duplicate").color(Color32::RED))
                                .wrap(false)
                                .shortcut_text(ctx.format_shortcut(&KeyboardShortcut::new(
                                    Modifiers::CTRL,
                                    Key::D,
                                ))),
                        )
                        .clicked()
                    {
                        println!("Duplicate clicked");
                        ui.close_menu();
                    }

                    // with cables (Ctrl+Shift+D)
                    if ui
                        .add(
                            Button::new(RichText::new("   └ with cables").color(Color32::RED))
                                .wrap(false)
                                .shortcut_text(ctx.format_shortcut(&KeyboardShortcut::new(
                                    Modifiers::CTRL | Modifiers::SHIFT,
                                    Key::D,
                                ))),
                        )
                        .clicked()
                    {
                        println!("Duplicate with cables clicked");
                        ui.close_menu();
                    }

                    // Delete
                    if ui
                        .add(
                            Button::new(RichText::new("Delete").color(Color32::RED))
                                .wrap(false)
                                .shortcut_text("Backspace/Delete"),
                        )
                        .clicked()
                    {
                        println!("Delete clicked");
                        ui.close_menu();
                    }
                });
            });

            ui.menu_button("View", |ui| {
                ui.set_min_width(220.0);
                ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), |ui| {
                    ui.label("Window");

                    // Fullscreen
                    if ui
                        .add(
                            Button::new(RichText::new("Fullscreen").color(Color32::RED))
                                .wrap(false)
                                .shortcut_text(ctx.format_shortcut(&KeyboardShortcut::new(
                                    Modifiers::NONE,
                                    Key::F11,
                                ))),
                        )
                        .clicked()
                    {
                        println!("Fullscreen clicked");
                        ui.close_menu();
                    }

                    // Frame rate
                    ui.menu_button(RichText::new("Frame rate").color(Color32::RED), |ui| {
                        ui.label(RichText::new("60 Hz").color(Color32::RED));
                    });

                    // UI scale
                    ui.menu_button(RichText::new("UI scale").color(Color32::RED), |ui| {
                        ui.label(RichText::new("Auto").color(Color32::RED));
                    });

                    // Zoom bar (Placeholder for custom drawing)
                    let (rect, _resp) =
                        ui.allocate_at_least(egui::vec2(0.0, 20.0), egui::Sense::hover());
                    ui.painter().rect_filled(rect, 0.0, egui::Color32::from_gray(60));
                    ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "Zoom: 42%",
                        egui::FontId::proportional(14.0),
                        egui::Color32::RED,
                    );

                    // Zoom to fit modules
                    if ui
                        .add(
                            Button::new(RichText::new("Zoom to fit modules").color(Color32::RED))
                                .wrap(false)
                                .shortcut_text(ctx.format_shortcut(&KeyboardShortcut::new(
                                    Modifiers::NONE,
                                    Key::F4,
                                ))),
                        )
                        .clicked()
                    {
                        println!("Zoom to fit modules clicked");
                        ui.close_menu();
                    }

                    // Mouse wheel
                    ui.menu_button(RichText::new("Mouse wheel").color(Color32::RED), |ui| {
                        ui.label(RichText::new("Scroll (Ctrl to zoom)").color(Color32::RED));
                    });

                    ui.separator();
                    ui.label("Appearance");

                    // UI theme
                    ui.menu_button(RichText::new("UI theme").color(Color32::RED), |ui| {
                        ui.label(RichText::new("Dark").color(Color32::RED));
                    });

                    // Show tooltips
                    let mut show_tooltips = true;
                    if ui
                        .checkbox(
                            &mut show_tooltips,
                            RichText::new("Show tooltips").color(Color32::RED),
                        )
                        .clicked()
                    {
                        println!("Show tooltips clicked");
                    }

                    // Sliders (Visual placeholders using progress bars)
                    ui.add(
                        egui::ProgressBar::new(0.478)
                            .text(RichText::new("Cable opacity: 47.8%").color(Color32::RED))
                            .animate(false),
                    );
                    ui.add(
                        egui::ProgressBar::new(0.744)
                            .text(RichText::new("Cable tension: 74.4%").color(Color32::RED))
                            .animate(false),
                    );
                    ui.add(
                        egui::ProgressBar::new(1.0)
                            .text(RichText::new("Room brightness: 100%").color(Color32::RED))
                            .animate(false),
                    );
                    ui.add(
                        egui::ProgressBar::new(0.242)
                            .text(RichText::new("Light bloom: 24.2%").color(Color32::RED))
                            .animate(false),
                    );

                    // Cable colors
                    ui.menu_button(RichText::new("Cable colors").color(Color32::RED), |ui| {
                        ui.label(RichText::new("Colors...").color(Color32::RED));
                    });

                    ui.separator();
                    ui.label("Parameters");

                    // Lock cursor while dragging
                    let mut lock_cursor = true;
                    if ui
                        .checkbox(
                            &mut lock_cursor,
                            RichText::new("Lock cursor while dragging").color(Color32::RED),
                        )
                        .clicked()
                    {
                        println!("Lock cursor clicked");
                    }

                    // Knob mode
                    ui.menu_button(RichText::new("Knob mode").color(Color32::RED), |ui| {
                        ui.label(RichText::new("Linear").color(Color32::RED));
                    });

                    // Control knobs with mouse wheel
                    let mut knob_wheel = false;
                    if ui
                        .checkbox(
                            &mut knob_wheel,
                            RichText::new("Control knobs with mouse wheel").color(Color32::RED),
                        )
                        .clicked()
                    {
                        println!("Knob wheel clicked");
                    }

                    // Mouse wheel knob sensitivity
                    ui.add(
                        egui::ProgressBar::new(0.5)
                            .text(
                                RichText::new("Mouse wheel knob sensitivity: 1")
                                    .color(Color32::RED),
                            )
                            .animate(false),
                    );

                    ui.separator();
                    ui.label("Modules");

                    // Lock positions
                    let mut lock_pos = false;
                    if ui
                        .checkbox(
                            &mut lock_pos,
                            RichText::new("Lock positions").color(Color32::RED),
                        )
                        .clicked()
                    {
                        println!("Lock positions clicked");
                    }

                    // Smart rearrangement
                    let mut smart_rearrange = true;
                    if ui
                        .checkbox(
                            &mut smart_rearrange,
                            RichText::new("Smart rearrangement").color(Color32::RED),
                        )
                        .clicked()
                    {
                        println!("Smart rearrangement clicked");
                    }

                    // Use dark panels
                    let mut dark_panels = true;
                    if ui
                        .checkbox(
                            &mut dark_panels,
                            RichText::new("Use dark panels if available").color(Color32::RED),
                        )
                        .clicked()
                    {
                        println!("Dark panels clicked");
                    }
                });
            });

            ui.menu_button("Engine", |ui| {
                ui.set_min_width(220.0);
                ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), |ui| {
                    // Performance meters
                    if ui
                        .add(
                            Button::new(RichText::new("Performance meters").color(Color32::RED))
                                .wrap(false)
                                .shortcut_text(ctx.format_shortcut(&KeyboardShortcut::new(
                                    Modifiers::NONE,
                                    Key::F3,
                                ))),
                        )
                        .clicked()
                    {
                        println!("Performance meters clicked");
                        ui.close_menu();
                    }

                    // Sample rate
                    ui.menu_button(RichText::new("Sample rate").color(Color32::RED), |ui| {
                        ui.label(RichText::new("44.1 kHz").color(Color32::RED));
                        ui.label(RichText::new("48 kHz").color(Color32::RED));
                    });

                    // Threads
                    ui.menu_button(RichText::new("Threads").color(Color32::RED), |ui| {
                        ui.label(RichText::new("1").color(Color32::RED));
                        ui.label(RichText::new("2").color(Color32::RED));
                        ui.label(RichText::new("4").color(Color32::RED));
                    });
                });
            });

            ui.menu_button("Library", |ui| {
                ui.set_min_width(220.0);
                ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), |ui| {
                    if ui
                        .add(
                            Button::new(RichText::new("Browse VCV Library").color(Color32::RED))
                                .wrap(false),
                        )
                        .clicked()
                    {
                        println!("Browse VCV Library clicked");
                        ui.close_menu();
                    }
                });
            });

            ui.menu_button("Help", |ui| {
                ui.set_min_width(220.0);
                ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), |ui| {
                    // Language
                    ui.menu_button(RichText::new("Language").color(Color32::RED), |ui| {
                        if ui
                            .add(
                                Button::new(RichText::new("Deutsch").color(Color32::RED))
                                    .wrap(false),
                            )
                            .clicked()
                        {
                            println!("Deutsch selected");
                            ui.close_menu();
                        }
                        if ui
                            .add(
                                Button::new(RichText::new("English").color(Color32::RED))
                                    .wrap(false),
                            )
                            .clicked()
                        {
                            println!("English selected");
                            ui.close_menu();
                        }
                        if ui
                            .add(
                                Button::new(RichText::new("Español").color(Color32::RED))
                                    .wrap(false),
                            )
                            .clicked()
                        {
                            println!("Español selected");
                            ui.close_menu();
                        }
                        if ui
                            .add(
                                Button::new(RichText::new("Français").color(Color32::RED))
                                    .wrap(false),
                            )
                            .clicked()
                        {
                            println!("Français selected");
                            ui.close_menu();
                        }
                        if ui
                            .add(
                                Button::new(RichText::new("Italiano").color(Color32::RED))
                                    .wrap(false),
                            )
                            .clicked()
                        {
                            println!("Italiano selected");
                            ui.close_menu();
                        }
                        if ui
                            .add(
                                Button::new(RichText::new("日本語").color(Color32::RED))
                                    .wrap(false),
                            )
                            .clicked()
                        {
                            println!("Japanese selected");
                            ui.close_menu();
                        }
                        if ui
                            .add(
                                Button::new(RichText::new("简体中文").color(Color32::RED))
                                    .wrap(false),
                            )
                            .clicked()
                        {
                            println!("Chinese selected");
                            ui.close_menu();
                        }
                    });

                    // Tips
                    if ui
                        .add(Button::new(RichText::new("Tips").color(Color32::RED)).wrap(false))
                        .clicked()
                    {
                        println!("Tips clicked");
                        ui.close_menu();
                    }

                    // User manual
                    if ui
                        .add(
                            Button::new(RichText::new("User manual").color(Color32::RED))
                                .wrap(false)
                                .shortcut_text(ctx.format_shortcut(&KeyboardShortcut::new(
                                    Modifiers::NONE,
                                    Key::F1,
                                ))),
                        )
                        .clicked()
                    {
                        app.help_title = "User Manual - File Menu".to_string();
                        app.help_text = r#"File Menu Documentation

New (Ctrl+N)
Clears the current rack and loads the default template patch. If no template exists, it starts with an empty rack.

Open (Ctrl+O)
Opens a file dialog to load an existing patch (.rack or .json). This replaces the current rack content.

Open Recent
Displays a list of recently opened or saved files. Click a file name to load it immediately.

Save (Ctrl+S)
Saves the current patch to disk. If the patch has not been saved before (Untitled), it triggers "Save As".

Save As (Ctrl+Shift+S)
Saves the current patch to a new file location and switches the active session to that new file.

Save a copy
Saves a snapshot of the current patch to a new file, but keeps you working on the original file. Useful for creating backups without interrupting your workflow.

Revert (Ctrl+Shift+O)
Reloads the current patch from the last saved version on disk, discarding any unsaved changes made since the last save.

Overwrite Template
Saves the current rack state as the default template. This template will be loaded automatically whenever you click "New".

Import Selection
Loads another patch file and merges its modules and cables into your current rack. Imported modules are placed below existing ones to avoid overlap.

Quit (Ctrl+Q)
Saves the current session state (autosave) and closes the application. Your session will be restored exactly as you left it when you next open the app.
"#.to_string();
                        app.help_open = true;
                        ui.close_menu();
                    }

                    // Support
                    if ui
                        .add(Button::new(RichText::new("Support").color(Color32::RED)).wrap(false))
                        .clicked()
                    {
                        println!("Support clicked");
                        ui.close_menu();
                    }

                    // VCVRack.com
                    if ui
                        .add(
                            Button::new(RichText::new("VCVRack.com").color(Color32::RED))
                                .wrap(false),
                        )
                        .clicked()
                    {
                        println!("VCVRack.com clicked");
                        ui.close_menu();
                    }

                    ui.separator();

                    // Open user folder
                    if ui
                        .add(
                            Button::new(RichText::new("Open user folder").color(Color32::RED))
                                .wrap(false),
                        )
                        .clicked()
                    {
                        println!("Open user folder clicked");
                        ui.close_menu();
                    }

                    // Changelog
                    if ui
                        .add(
                            Button::new(RichText::new("Changelog").color(Color32::RED)).wrap(false),
                        )
                        .clicked()
                    {
                        println!("Changelog clicked");
                        ui.close_menu();
                    }
                });
            });
        });
    });
}
