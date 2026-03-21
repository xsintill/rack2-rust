use crate::app::RackApp;
use crate::settings_manager::{AppSettings, KnobMode};
use eframe::egui::{self, Button, Color32, Key, KeyboardShortcut, Modifiers, RichText};
use rack2_core::patch::Patch;

#[cfg(test)]
#[path = "menu.test.rs"]
mod tests;

pub fn show_menu_bar(ctx: &egui::Context, app: &mut RackApp, monitor_refresh_rate: Option<f32>) {
    let refresh_rate = monitor_refresh_rate.unwrap_or(60.0);
    let fullscreen = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
    let mouse_pos = ctx.input(|i| i.pointer.hover_pos());

    let mut show_menu = true;
    if fullscreen {
        // Auto-hide logic: only show if mouse is near top (approx < 40px)
        // OR if a menu is currently open (to prevent it disappearing while navigating)
        let any_popup_open = ctx.memory(|m| m.any_popup_open());

        // Check if mouse is over any egui area (including popups) that is NOT the main background
        // This helps if any_popup_open is delayed or if hovering a specific layer.
        let is_over_popup = if let Some(pos) = mouse_pos {
            let layer = ctx.layer_id_at(pos);
            // If the layer is Foreground or Tooltip, we are likely over a menu.
            // Main UI is usually Middle or Background.
            layer
                .map(|l| {
                    l.order == eframe::egui::Order::Foreground
                        || l.order == eframe::egui::Order::Tooltip
                })
                .unwrap_or(false)
        } else {
            false
        };

        if let Some(pos) = mouse_pos {
            // Keep open if:
            // 1. Mouse is at top (< 40px)
            // 2. A popup is logically open
            // 3. The mouse is physically hovering a popup layer
            if pos.y > 40.0 && !any_popup_open && !is_over_popup {
                show_menu = false;
            }
        } else if !any_popup_open {
            show_menu = false;
        }
    }

    if show_menu {
        if fullscreen {
            egui::Area::new("fullscreen_menu_bar".into())
                .fixed_pos(egui::pos2(0.0, 0.0))
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    let panel_frame =
                        egui::Frame::menu(&ctx.style()).inner_margin(egui::Margin::same(2.0));
                    panel_frame.show(ui, |ui| {
                        ui.set_width(ui.ctx().screen_rect().width());
                        egui::menu::bar(ui, |ui| {
                            render_menu_items(ui, ctx, app, refresh_rate);
                        });
                    });
                });
        } else {
            egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
                egui::menu::bar(ui, |ui| {
                    render_menu_items(ui, ctx, app, refresh_rate);
                });
            });
        }
    }
}

fn render_menu_items(ui: &mut egui::Ui, ctx: &egui::Context, app: &mut RackApp, refresh_rate: f32) {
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
                app.project_manager.current_path = None;
                app.project_manager.is_dirty = false;
                app.status_msg = "New patch".to_string();

                // Try to load template
                if let Some(template_path) = app.get_template_path() {
                    if template_path.exists() {
                        if let Ok(content) = std::fs::read_to_string(&template_path) {
                            match rack2_loader::load_from_json(&content, &mut engine) {
                                Ok(_) => app.status_msg = "New patch (from template)".to_string(),
                                Err(e) => app.status_msg = format!("Template error: {}", e),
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
                let user_dir = app.get_user_dir();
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
                    if app.settings.recent_files.is_empty() {
                        ui.label(RichText::new("No recent files").color(Color32::RED));
                    } else {
                        let mut file_to_load = None;
                        for file in &app.settings.recent_files {
                            // Display without extension
                            let label =
                                file.file_stem().and_then(|s| s.to_str()).unwrap_or("Unknown");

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
                if let Some(path) = &app.project_manager.current_path {
                    let engine = app.engine.lock().unwrap();
                    let patch = engine.to_patch();
                    if let Ok(json) = serde_json::to_string_pretty(&patch) {
                        if std::fs::write(path, json).is_ok() {
                            app.project_manager.is_dirty = false;
                            app.status_msg = "Saved".to_string();
                            saved = true;
                        }
                    }
                }

                if !saved && app.project_manager.current_path.is_none() {
                    // Trigger Save As behavior
                    let user_dir = app.get_user_dir();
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
                                app.project_manager.current_path = Some(path.clone());
                                app.project_manager.is_dirty = false;
                                app.status_msg = "Saved".to_string();
                                app.settings.add_recent_file(
                                    path,
                                    app.project_manager.user_dir_override.as_ref(),
                                );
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
                let user_dir = app.get_user_dir();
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
                            app.project_manager.current_path = Some(path.clone());
                            app.project_manager.is_dirty = false;
                            app.status_msg = "Saved".to_string();
                            app.settings.add_recent_file(
                                path,
                                app.project_manager.user_dir_override.as_ref(),
                            );
                        }
                    }
                }
            }

            if ui.add(Button::new("Save a copy").wrap(false)).clicked() {
                ui.close_menu();
                let user_dir = app.get_user_dir();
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
                if let Some(path) = &app.project_manager.current_path {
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
                if let Some(template_path) = app.get_template_path() {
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
                let user_dir = app.get_user_dir();
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Rack 2 Patch", &["rack", "json"])
                    .set_directory(user_dir.unwrap_or(std::path::PathBuf::from(".")))
                    .pick_file()
                {
                    app.import_selection(path);
                }
            }
            // Save selection as...
            let has_selection = !app.selection_manager.selected_modules.is_empty();
            if ui
                .add_enabled(has_selection, Button::new("Save selection as...").wrap(false))
                .clicked()
            {
                ui.close_menu();
                println!("Save selection as clicked");

                // Reuse copy logic to get the selection JSON
                if let Some(selection_json) = app.copy_selection() {
                    println!("Selection JSON generated, opening dialog...");
                    let user_dir = app.get_user_dir();
                    let dialog = rfd::FileDialog::new()
                        .add_filter("Rack 2 Patch", &["rack", "json"])
                        .set_file_name("untitled.rack")
                        .set_directory(user_dir.unwrap_or(std::path::PathBuf::from(".")));

                    if let Some(path) = dialog.save_file() {
                        println!("Path selected: {:?}", path);
                        if std::fs::write(&path, selection_json).is_ok() {
                            app.status_msg = "Saved selection".to_string();
                        } else {
                            app.status_msg = "Failed to save selection".to_string();
                            eprintln!("Failed to write to file");
                        }
                    } else {
                        println!("Dialog cancelled or failed to open");
                    }
                } else {
                    app.status_msg = "Failed to generate selection data".to_string();
                    eprintln!("copy_selection returned None despite having selected modules");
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
            let undo_name = app.undo_manager.get_undo_name().unwrap_or("");
            let undo_label = if undo_name.is_empty() {
                "Undo".to_string()
            } else {
                format!("Undo {}", undo_name)
            };

            if ui
                .add(Button::new(undo_label).wrap(false).shortcut_text(
                    ctx.format_shortcut(&KeyboardShortcut::new(Modifiers::CTRL, Key::Z)),
                ))
                .clicked()
            {
                ui.close_menu();
                app.undo();
            }

            // Redo
            let redo_name = app.undo_manager.get_redo_name().unwrap_or("");
            let redo_label = if redo_name.is_empty() {
                "Redo".to_string()
            } else {
                format!("Redo {}", redo_name)
            };

            if ui
                .add(Button::new(redo_label).wrap(false).shortcut_text(
                    ctx.format_shortcut(&KeyboardShortcut::new(Modifiers::CTRL, Key::Y)),
                ))
                .clicked()
            {
                ui.close_menu();
                app.redo();
            }

            // Clear cables
            if ui.add(Button::new("Clear cables").wrap(false)).clicked() {
                ui.close_menu();
                app.clear_cables();
            }

            ui.separator();

            // 0 selected modules (Label)
            let num_selected = app.selection_manager.selected_modules.len();
            ui.label(format!("{} selected modules", num_selected));

            // Select all
            if ui
                .add(Button::new("Select all").wrap(false).shortcut_text(
                    ctx.format_shortcut(&KeyboardShortcut::new(Modifiers::CTRL, Key::A)),
                ))
                .clicked()
            {
                ui.close_menu();
                app.select_all();
            }

            // Deselect
            if ui
                .add_enabled(
                    num_selected > 0,
                    Button::new("Deselect").wrap(false).shortcut_text(ctx.format_shortcut(
                        &KeyboardShortcut::new(Modifiers::CTRL | Modifiers::SHIFT, Key::A),
                    )),
                )
                .clicked()
            {
                ui.close_menu();
                app.deselect_all();
            }

            // Copy
            let has_selection = !app.selection_manager.selected_modules.is_empty();
            if ui
                .add_enabled(
                    has_selection,
                    Button::new("Copy").wrap(false).shortcut_text(
                        ctx.format_shortcut(&KeyboardShortcut::new(Modifiers::CTRL, Key::C)),
                    ),
                )
                .clicked()
            {
                ui.close_menu();
                if let Some(text) = app.copy_selection() {
                    if let Ok(mut clipboard) = arboard::Clipboard::new() {
                        if let Err(e) = clipboard.set_text(text) {
                            app.status_msg = format!("Failed to set clipboard: {}", e);
                        } else {
                            app.status_msg = "Copied selection".to_string();
                        }
                    } else {
                        app.status_msg = "Failed to access clipboard".to_string();
                    }
                } else {
                    app.status_msg = "No modules selected".to_string();
                }
            }

            // Paste
            let mut can_paste = false;
            if let Ok(mut clipboard) = arboard::Clipboard::new() {
                if let Ok(text) = clipboard.get_text() {
                    // Verify the content of the text in the clipboard are valid modules
                    if serde_json::from_str::<Patch>(&text).is_ok() {
                        can_paste = true;
                    }
                }
            }

            if ui
                .add_enabled(
                    can_paste,
                    Button::new("Paste").wrap(false).shortcut_text(
                        ctx.format_shortcut(&KeyboardShortcut::new(Modifiers::CTRL, Key::V)),
                    ),
                )
                .clicked()
            {
                ui.close_menu();
                if let Ok(mut clipboard) = arboard::Clipboard::new() {
                    if let Ok(text) = clipboard.get_text() {
                        app.paste_from_text(text, None);
                    } else {
                        app.status_msg = "Clipboard empty or not text".to_string();
                    }
                } else {
                    app.status_msg = "Failed to access clipboard".to_string();
                }
            }

            // Initialize
            let enabled = !app.selection_manager.selected_modules.is_empty();
            if ui
                .add_enabled(
                    enabled,
                    Button::new("Initialize").wrap(false).shortcut_text(
                        ctx.format_shortcut(&KeyboardShortcut::new(Modifiers::CTRL, Key::I)),
                    ),
                )
                .clicked()
            {
                ui.close_menu();
                app.initialize_selection();
            }

            // Randomize
            if ui
                .add_enabled(
                    enabled,
                    Button::new("Randomize").wrap(false).shortcut_text(
                        ctx.format_shortcut(&KeyboardShortcut::new(Modifiers::CTRL, Key::R)),
                    ),
                )
                .clicked()
            {
                ui.close_menu();
                app.randomize_selection();
            }

            // Disconnect cables
            if ui
                .add_enabled(
                    enabled,
                    Button::new("Disconnect cables").wrap(false).shortcut_text(
                        ctx.format_shortcut(&KeyboardShortcut::new(Modifiers::CTRL, Key::U)),
                    ),
                )
                .clicked()
            {
                ui.close_menu();
                app.disconnect_selection();
            }

            // Bypass
            if ui
                .add_enabled(
                    enabled,
                    Button::new("Bypass").wrap(false).shortcut_text(
                        ctx.format_shortcut(&KeyboardShortcut::new(Modifiers::CTRL, Key::E)),
                    ),
                )
                .clicked()
            {
                ui.close_menu();
                app.bypass_selection();
            }

            // Duplicate
            if ui
                .add_enabled(
                    enabled,
                    Button::new("Duplicate").wrap(false).shortcut_text(
                        ctx.format_shortcut(&KeyboardShortcut::new(Modifiers::CTRL, Key::D)),
                    ),
                )
                .clicked()
            {
                ui.close_menu();
                app.duplicate_selection(false);
            }

            // with cables (Ctrl+Shift+D)
            if ui
                .add_enabled(
                    enabled,
                    Button::new("   └ with cables").wrap(false).shortcut_text(ctx.format_shortcut(
                        &KeyboardShortcut::new(Modifiers::CTRL | Modifiers::SHIFT, Key::D),
                    )),
                )
                .clicked()
            {
                ui.close_menu();
                app.duplicate_selection(true);
            }

            // Delete
            if ui
                .add_enabled(
                    enabled || app.selection_manager.selected_cable.is_some(),
                    Button::new("Delete").wrap(false).shortcut_text("Backspace/Delete"),
                )
                .clicked()
            {
                ui.close_menu();
                app.delete_selection();
            }
        });
    });

    ui.menu_button("View", |ui| {
        ui.set_min_width(220.0);
        ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), |ui| {
            ui.label("Window");

            // Fullscreen
            if ui.add(Button::new("Fullscreen").wrap(false).shortcut_text("F11")).clicked() {
                ui.close_menu();
                let fullscreen = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!fullscreen));
            }

            // Frame rate
            let current_limit = app.settings.frame_rate_limit;

            ui.menu_button(format!("Frame rate ({:.0} Hz)", current_limit), |ui| {
                ui.label(format!("Monitor: {:.0} Hz", refresh_rate));
                ui.separator();

                for i in 1..=6 {
                    let rate = refresh_rate / i as f32;
                    let label = format!("{:.0} Hz", rate);
                    if ui.radio_value(&mut app.settings.frame_rate_limit, rate, label).clicked() {
                        app.settings.save(app.project_manager.user_dir_override.as_ref());
                        ui.close_menu();
                    }
                }
            });

            // UI scale
            ui.menu_button("UI scale", |ui| {
                let scales = [0.0, 1.0, 1.5, 2.0, 2.5, 3.0];
                for &scale in &scales {
                    let label = if scale == 0.0 {
                        "Auto".to_string()
                    } else {
                        format!("{:.0}%", scale * 100.0)
                    };

                    if ui.radio_value(&mut app.settings.ui_scale, scale, label).clicked() {
                        if scale == 0.0 {
                            let native = ctx.native_pixels_per_point().unwrap_or(1.0);
                            ctx.set_pixels_per_point(native);
                        } else {
                            ctx.set_pixels_per_point(scale);
                        }
                        app.settings.save(app.project_manager.user_dir_override.as_ref());
                        ui.close_menu();
                    }
                }
            });

            // Zoom
            let zoom_range_log = 2.0f32; // log2(4.0)
            let min_zoom_log = -2.0f32; // log2(0.25)
            let total_range = zoom_range_log - min_zoom_log;

            let current_log = app.workspace.zoom.log2();
            let t = (current_log - min_zoom_log) / total_range;

            let (rect, response) = ui.allocate_at_least(
                egui::vec2(ui.available_width(), 20.0),
                egui::Sense::click_and_drag(),
            );

            if response.double_clicked() {
                app.workspace.zoom = 1.0;
            } else if response.dragged() {
                let delta = response.drag_delta().x / rect.width();
                let new_t = (t + delta).clamp(0.0, 1.0);
                let new_log = min_zoom_log + new_t * total_range;
                app.workspace.zoom = 2.0f32.powf(new_log);
            }

            // Draw
            ui.painter().rect(
                rect,
                egui::Rounding::same(3.0),
                egui::Color32::from_gray(40),
                egui::Stroke::NONE,
            );

            let fill_rect = egui::Rect::from_min_size(
                rect.min,
                egui::vec2(rect.width() * t.clamp(0.0, 1.0), rect.height()),
            );
            ui.painter().rect(
                fill_rect,
                egui::Rounding::same(3.0),
                egui::Color32::from_rgb(0, 100, 200), // Slightly blueish fill
                egui::Stroke::NONE,
            );

            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                format!("Zoom: {:.0}%", app.workspace.zoom * 100.0),
                egui::FontId::proportional(14.0),
                egui::Color32::WHITE,
            );

            // Zoom to fit modules
            if ui
                .add(Button::new("Zoom to fit modules").wrap(false).shortcut_text(
                    ctx.format_shortcut(&KeyboardShortcut::new(Modifiers::NONE, Key::F4)),
                ))
                .clicked()
            {
                app.workspace.pending_zoom_to_fit = true;
                ui.close_menu();
            }

            // Mouse wheel
            let os_ctrl_name = if cfg!(target_os = "macos") { "Cmd" } else { "Ctrl" };
            ui.menu_button("Mouse wheel", |ui| {
                if ui
                    .radio_value(
                        &mut app.settings.mouse_wheel_zoom,
                        false,
                        format!("Scroll ({} to zoom)", os_ctrl_name),
                    )
                    .clicked()
                {
                    app.settings.save(app.project_manager.user_dir_override.as_ref());
                    ui.close_menu();
                }
                if ui
                    .radio_value(
                        &mut app.settings.mouse_wheel_zoom,
                        true,
                        format!("Zoom ({} to scroll)", os_ctrl_name),
                    )
                    .clicked()
                {
                    app.settings.save(app.project_manager.user_dir_override.as_ref());
                    ui.close_menu();
                }
            });

            ui.separator();
            ui.label("Appearance");

            // UI theme
            let current_theme = if app.settings.ui_theme == "light" {
                "Light"
            } else if app.settings.ui_theme == "hcdark" {
                "High Contrast"
            } else {
                "Dark"
            };

            ui.menu_button(format!("UI theme: {}", current_theme), |ui| {
                if ui.radio_value(&mut app.settings.ui_theme, "dark".to_string(), "Dark").clicked()
                {
                    app.settings.save(app.project_manager.user_dir_override.as_ref());
                    AppSettings::apply_theme(ctx, "dark");
                    ui.close_menu();
                }
                if ui
                    .radio_value(&mut app.settings.ui_theme, "light".to_string(), "Light")
                    .clicked()
                {
                    app.settings.save(app.project_manager.user_dir_override.as_ref());
                    AppSettings::apply_theme(ctx, "light");
                    ui.close_menu();
                }
                if ui
                    .radio_value(&mut app.settings.ui_theme, "hcdark".to_string(), "High Contrast")
                    .clicked()
                {
                    app.settings.save(app.project_manager.user_dir_override.as_ref());
                    AppSettings::apply_theme(ctx, "hcdark");
                    ui.close_menu();
                }
            });

            // Show tooltips
            if ui.checkbox(&mut app.settings.show_tooltips, "Show tooltips").clicked() {
                app.settings.save(app.project_manager.user_dir_override.as_ref());
            }

            // Cable opacity
            let opacity = app.settings.cable_opacity;
            let (rect, response) = ui.allocate_at_least(
                egui::vec2(ui.available_width(), 20.0),
                egui::Sense::click_and_drag(),
            );

            if response.double_clicked() {
                app.settings.cable_opacity = 0.5;
                app.settings.save(app.project_manager.user_dir_override.as_ref());
            } else if response.dragged() {
                let delta = response.drag_delta().x / rect.width();
                let new_opacity = (opacity + delta).clamp(0.0, 1.0);
                if (new_opacity - opacity).abs() > f32::EPSILON {
                    app.settings.cable_opacity = new_opacity;
                    app.settings.save(app.project_manager.user_dir_override.as_ref());
                }
            }

            // Draw Background
            ui.painter().rect(
                rect,
                egui::Rounding::same(3.0),
                egui::Color32::from_gray(40),
                egui::Stroke::NONE,
            );

            // Draw Fill
            let fill_rect = egui::Rect::from_min_size(
                rect.min,
                egui::vec2(rect.width() * app.settings.cable_opacity, rect.height()),
            );
            ui.painter().rect(
                fill_rect,
                egui::Rounding::same(3.0),
                egui::Color32::from_rgb(0, 100, 200),
                egui::Stroke::NONE,
            );

            // Draw Text
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                format!("Cable opacity: {:.0}%", app.settings.cable_opacity * 100.0),
                egui::FontId::proportional(14.0),
                egui::Color32::WHITE,
            );
            // Cable tension
            let tension = app.settings.cable_tension;
            let (rect, response) = ui.allocate_at_least(
                egui::vec2(ui.available_width(), 20.0),
                egui::Sense::click_and_drag(),
            );

            if response.double_clicked() {
                app.settings.cable_tension = 0.5;
                app.settings.save(app.project_manager.user_dir_override.as_ref());
            } else if response.dragged() {
                let delta = response.drag_delta().x / rect.width();
                let new_tension = (tension + delta).clamp(0.0, 1.0);
                if (new_tension - tension).abs() > f32::EPSILON {
                    app.settings.cable_tension = new_tension;
                    app.settings.save(app.project_manager.user_dir_override.as_ref());
                }
            }

            // Draw Background
            ui.painter().rect(
                rect,
                egui::Rounding::same(3.0),
                egui::Color32::from_gray(40),
                egui::Stroke::NONE,
            );

            // Draw Fill
            let fill_rect = egui::Rect::from_min_size(
                rect.min,
                egui::vec2(rect.width() * app.settings.cable_tension, rect.height()),
            );
            ui.painter().rect(
                fill_rect,
                egui::Rounding::same(3.0),
                egui::Color32::from_rgb(0, 100, 200),
                egui::Stroke::NONE,
            );

            // Draw Text
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                format!("Cable tension: {:.0}%", app.settings.cable_tension * 100.0),
                egui::FontId::proportional(14.0),
                egui::Color32::WHITE,
            );
            // Room brightness
            let brightness = app.settings.rack_brightness;
            let (rect, response) = ui.allocate_at_least(
                egui::vec2(ui.available_width(), 20.0),
                egui::Sense::click_and_drag(),
            );

            if response.double_clicked() {
                app.settings.rack_brightness = 1.0;
                app.settings.save(app.project_manager.user_dir_override.as_ref());
            } else if response.dragged() {
                let delta = response.drag_delta().x / rect.width();
                let new_brightness = (brightness + delta).clamp(0.0, 1.0);
                if (new_brightness - brightness).abs() > f32::EPSILON {
                    app.settings.rack_brightness = new_brightness;
                    app.settings.save(app.project_manager.user_dir_override.as_ref());
                }
            }

            // Draw Background
            ui.painter().rect(
                rect,
                egui::Rounding::same(3.0),
                egui::Color32::from_gray(40),
                egui::Stroke::NONE,
            );

            // Draw Fill
            let fill_rect = egui::Rect::from_min_size(
                rect.min,
                egui::vec2(rect.width() * app.settings.rack_brightness, rect.height()),
            );
            ui.painter().rect(
                fill_rect,
                egui::Rounding::same(3.0),
                egui::Color32::from_rgb(0, 100, 200),
                egui::Stroke::NONE,
            );

            // Draw Text
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                format!("Room brightness: {:.0}%", app.settings.rack_brightness * 100.0),
                egui::FontId::proportional(14.0),
                egui::Color32::WHITE,
            );
            // Light bloom
            let bloom = app.settings.halo_brightness;
            let (rect, response) = ui.allocate_at_least(
                egui::vec2(ui.available_width(), 20.0),
                egui::Sense::click_and_drag(),
            );

            if response.double_clicked() {
                app.settings.halo_brightness = 0.25;
                app.settings.save(app.project_manager.user_dir_override.as_ref());
            } else if response.dragged() {
                let delta = response.drag_delta().x / rect.width();
                let new_bloom = (bloom + delta).clamp(0.0, 1.0);
                if (new_bloom - bloom).abs() > f32::EPSILON {
                    app.settings.halo_brightness = new_bloom;
                    app.settings.save(app.project_manager.user_dir_override.as_ref());
                }
            }

            // Draw Background
            ui.painter().rect(
                rect,
                egui::Rounding::same(3.0),
                egui::Color32::from_gray(40),
                egui::Stroke::NONE,
            );

            // Draw Fill
            let fill_rect = egui::Rect::from_min_size(
                rect.min,
                egui::vec2(rect.width() * app.settings.halo_brightness, rect.height()),
            );
            ui.painter().rect(
                fill_rect,
                egui::Rounding::same(3.0),
                egui::Color32::from_rgb(0, 100, 200),
                egui::Stroke::NONE,
            );

            // Draw Text
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                format!("Light bloom: {:.0}%", app.settings.halo_brightness * 100.0),
                egui::FontId::proportional(14.0),
                egui::Color32::WHITE,
            );

            // Cable colors
            ui.menu_button("Cable colors", |ui| {
                enum Action {
                    MoveUp(usize),
                    MoveDown(usize),
                    Delete(usize),
                    NewAbove(usize, String),
                    NewBelow(usize, String),
                    Reset,
                }
                let mut action = None;

                let count = app.settings.cable_colors.len();
                for i in 0..count {
                    // Ensure label exists in vector
                    if i >= app.settings.cable_labels.len() {
                        app.settings.cable_labels.resize(i + 1, String::new());
                    }

                    let color_hex = &app.settings.cable_colors[i];
                    let mut color = AppSettings::hex_to_color(color_hex).unwrap_or(Color32::WHITE);

                    let label = &app.settings.cable_labels[i];
                    let display_label =
                        if label.is_empty() { format!("Color #{}", i + 1) } else { label.clone() };

                    ui.horizontal(|ui| {
                        let (rect, _resp) =
                            ui.allocate_exact_size(egui::vec2(12.0, 12.0), egui::Sense::hover());
                        ui.painter().circle_filled(rect.center(), 5.0, color);

                        ui.menu_button(display_label, |ui| {
                            ui.label("Set label:");
                            if ui.text_edit_singleline(&mut app.settings.cable_labels[i]).changed()
                            {
                                app.settings.save(app.project_manager.user_dir_override.as_ref());
                            }

                            ui.horizontal(|ui| {
                                ui.label("Set color:");
                                if ui.color_edit_button_srgba(&mut color).changed() {
                                    app.settings.cable_colors[i] = AppSettings::color_to_hex(color);
                                    app.settings
                                        .save(app.project_manager.user_dir_override.as_ref());
                                }
                            });

                            let current_hex = app.settings.cable_colors[i].clone();

                            if ui.button("New color above").clicked() {
                                action = Some(Action::NewAbove(i, current_hex.clone()));
                                ui.close_menu();
                            }
                            if ui.button("New color below").clicked() {
                                action = Some(Action::NewBelow(i, current_hex.clone()));
                                ui.close_menu();
                            }
                            if ui.add_enabled(i > 0, Button::new("Move up")).clicked() {
                                action = Some(Action::MoveUp(i));
                                ui.close_menu();
                            }
                            if ui.add_enabled(i + 1 < count, Button::new("Move down")).clicked() {
                                action = Some(Action::MoveDown(i));
                                ui.close_menu();
                            }
                            if ui.add_enabled(count > 1, Button::new("Delete")).clicked() {
                                action = Some(Action::Delete(i));
                                ui.close_menu();
                            }
                        });
                    });
                }

                ui.separator();
                if ui.checkbox(&mut app.settings.cable_auto_rotate, "Auto-rotate colors").clicked()
                {
                    app.settings.save(app.project_manager.user_dir_override.as_ref());
                }

                if ui.button("Restore factory colors").clicked() {
                    action = Some(Action::Reset);
                    ui.close_menu();
                }

                if let Some(act) = action {
                    match act {
                        Action::MoveUp(i) => {
                            app.settings.cable_colors.swap(i, i - 1);
                            app.settings.cable_labels.swap(i, i - 1);
                        }
                        Action::MoveDown(i) => {
                            app.settings.cable_colors.swap(i, i + 1);
                            app.settings.cable_labels.swap(i, i + 1);
                        }
                        Action::Delete(i) => {
                            app.settings.cable_colors.remove(i);
                            if i < app.settings.cable_labels.len() {
                                app.settings.cable_labels.remove(i);
                            }
                        }
                        Action::NewAbove(i, color) => {
                            app.settings.cable_colors.insert(i, color);
                            app.settings.cable_labels.insert(i, String::new());
                        }
                        Action::NewBelow(i, color) => {
                            app.settings.cable_colors.insert(i + 1, color);
                            app.settings.cable_labels.insert(i + 1, String::new());
                        }
                        Action::Reset => {
                            app.settings.reset_cables();
                        }
                    }
                    app.settings.save(app.project_manager.user_dir_override.as_ref());
                }
            });

            ui.separator();
            ui.label("Parameters");

            // Lock cursor while dragging
            if ui
                .checkbox(
                    &mut app.settings.lock_cursor_while_dragging,
                    RichText::new("Lock cursor while dragging"),
                )
                .clicked()
            {
                app.settings.save(app.project_manager.user_dir_override.as_ref());
            }

            // Knob mode
            ui.menu_button("Knob mode", |ui| {
                if ui.radio_value(&mut app.settings.knob_mode, KnobMode::Linear, "Linear").clicked()
                {
                    app.settings.save(app.project_manager.user_dir_override.as_ref());
                    ui.close_menu();
                }
                if ui
                    .radio_value(
                        &mut app.settings.knob_mode,
                        KnobMode::RotaryAbsolute,
                        "Rotary (Absolute)",
                    )
                    .clicked()
                {
                    app.settings.save(app.project_manager.user_dir_override.as_ref());
                    ui.close_menu();
                }
                if ui
                    .radio_value(
                        &mut app.settings.knob_mode,
                        KnobMode::RotaryRelative,
                        "Rotary (Relative)",
                    )
                    .clicked()
                {
                    app.settings.save(app.project_manager.user_dir_override.as_ref());
                    ui.close_menu();
                }
            });

            // Control knobs with mouse wheel
            if ui
                .checkbox(&mut app.settings.knob_scroll, "Control knobs with mouse wheel")
                .clicked()
            {
                app.settings.save(app.project_manager.user_dir_override.as_ref());
            }

            // Mouse wheel knob sensitivity
            let sensitivity = app.settings.knob_scroll_sensitivity;
            let (rect, response) = ui.allocate_at_least(
                egui::vec2(ui.available_width(), 20.0),
                egui::Sense::click_and_drag(),
            );

            if response.double_clicked() {
                app.settings.knob_scroll_sensitivity = 1.0;
                app.settings.save(app.project_manager.user_dir_override.as_ref());
            } else if response.dragged() {
                let delta = response.drag_delta().x / rect.width() * 4.0; // Scale drag
                let new_sensitivity = (sensitivity + delta).clamp(0.1, 10.0);
                if (new_sensitivity - sensitivity).abs() > f32::EPSILON {
                    app.settings.knob_scroll_sensitivity = new_sensitivity;
                    app.settings.save(app.project_manager.user_dir_override.as_ref());
                }
            }

            // Draw Background
            ui.painter().rect(
                rect,
                egui::Rounding::same(3.0),
                egui::Color32::from_gray(40),
                egui::Stroke::NONE,
            );

            // Draw Fill (logarithmic or linear visualization?)
            // Let's do linear for now, max 10.0
            let t = (app.settings.knob_scroll_sensitivity / 10.0).clamp(0.0, 1.0);
            let fill_rect =
                egui::Rect::from_min_size(rect.min, egui::vec2(rect.width() * t, rect.height()));
            ui.painter().rect(
                fill_rect,
                egui::Rounding::same(3.0),
                egui::Color32::from_rgb(0, 100, 200),
                egui::Stroke::NONE,
            );

            // Draw Text
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                format!(
                    "Mouse wheel knob sensitivity: {:.2}",
                    app.settings.knob_scroll_sensitivity
                ),
                egui::FontId::proportional(14.0),
                egui::Color32::WHITE,
            );

            ui.separator();
            ui.label("Modules");

            // Lock positions
            if ui.checkbox(&mut app.settings.lock_modules, "Lock positions").clicked() {
                app.settings.save(app.project_manager.user_dir_override.as_ref());
            }

            // Smart rearrangement
            if ui.checkbox(&mut app.settings.smart_rearrange, "Smart rearrangement").clicked() {
                app.settings.save(app.project_manager.user_dir_override.as_ref());
            }

            // Use dark panels
            let mut dark_panels = app.settings.prefer_dark_panels;
            if ui.checkbox(&mut dark_panels, "Use dark panels if available").clicked() {
                app.settings.prefer_dark_panels = dark_panels;
                app.settings.save(app.project_manager.user_dir_override.as_ref());
                println!("Dark panels toggled: {}", dark_panels);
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
                        .shortcut_text(
                            ctx.format_shortcut(&KeyboardShortcut::new(Modifiers::NONE, Key::F3)),
                        ),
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

    ui.menu_button(RichText::new("Help").color(Color32::WHITE), |ui| {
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

            if ui
                .add(
                    Button::new("User manual")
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

            if ui
                .add(
                    Button::new("Open user folder")
                        .wrap(false),
                )
                .clicked()
            {
                ui.close_menu();
                if let Some(user_dir) = app.get_user_dir() {
                    if let Err(e) = open::that(user_dir) {
                        eprintln!("Failed to open user folder: {}", e);
                    }
                }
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
}
