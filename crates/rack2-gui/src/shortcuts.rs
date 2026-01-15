use crate::app::RackApp;
use crate::constants::{HP_WIDTH, ROW_HEIGHT};
use eframe::egui;

pub fn handle_global_shortcuts(ctx: &egui::Context, app: &mut RackApp) {
    // Undo (Ctrl+Z)
    if ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::Z)) {
        app.undo();
    }

    // Redo (Ctrl+Y or Ctrl+Shift+Z)
    if ctx.input_mut(|i| {
        i.consume_key(egui::Modifiers::CTRL, egui::Key::Y)
            || i.consume_key(egui::Modifiers::CTRL | egui::Modifiers::SHIFT, egui::Key::Z)
    }) {
        app.redo();
    }

    // Copy (Ctrl+C)
    let copy_shortcut = ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::C));
    let copy_event = ctx.input_mut(|i| i.events.iter().any(|e| matches!(e, egui::Event::Copy)));

    if copy_event {
        ctx.input_mut(|i| i.events.retain(|e| !matches!(e, egui::Event::Copy)));
    }

    if copy_shortcut || copy_event {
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

    // Paste (Ctrl+V)
    let paste_shortcut = ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::V));
    let paste_event =
        ctx.input_mut(|i| i.events.iter().any(|e| matches!(e, egui::Event::Paste(_))));

    let mut clipboard_text = None;

    if paste_event {
        ctx.input_mut(|i| {
            let events = i.events.clone();
            i.events.retain(|e| !matches!(e, egui::Event::Paste(_)));
            for event in events {
                if let egui::Event::Paste(text) = event {
                    clipboard_text = Some(text);
                    break;
                }
            }
        });
    }

    if paste_shortcut && clipboard_text.is_none() {
        if let Ok(mut clipboard) = arboard::Clipboard::new() {
            if let Ok(text) = clipboard.get_text() {
                clipboard_text = Some(text);
            }
        }
    }

    if let Some(text) = clipboard_text {
        let mut target_pos = None;
        if let Some(mouse_pos) = ctx.input(|i| i.pointer.hover_pos()) {
            if let Some(start_pos) = app.workspace.grid_start_pos {
                let rel_pos = mouse_pos - start_pos;
                if rel_pos.x >= 0.0 && rel_pos.y >= 0.0 {
                    let hp_width = HP_WIDTH * app.workspace.zoom;
                    let row_height = ROW_HEIGHT * app.workspace.zoom;
                    let hp = (rel_pos.x / hp_width).round().max(0.0) as usize;
                    let row = (rel_pos.y / row_height).round().max(0.0) as usize;
                    target_pos = Some((row, hp));
                }
            }
        }
        app.paste_from_text(text, target_pos);
    }

    // Duplicate with cables (Ctrl+Shift+D)
    if ctx
        .input_mut(|i| i.consume_key(egui::Modifiers::CTRL | egui::Modifiers::SHIFT, egui::Key::D))
    {
        app.duplicate_selection(true);
    }

    // Duplicate (Ctrl+D)
    if ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::D)) {
        app.duplicate_selection(false);
    }

    // Delete (Delete or Backspace)
    if ctx.input_mut(|i| {
        i.consume_key(egui::Modifiers::NONE, egui::Key::Delete)
            || i.consume_key(egui::Modifiers::NONE, egui::Key::Backspace)
    }) {
        app.delete_selection();
    }

    // Select All (Ctrl+A)
    if ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::A)) {
        app.select_all();
    }

    // Disconnect cables (Ctrl+U)
    if ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::U)) {
        app.disconnect_selection();
    }

    // Initialize (Ctrl+I)
    if ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::I)) {
        app.initialize_selection();
    }

    // Bypass (Ctrl+E)
    if ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::E)) {
        app.bypass_selection();
    }

    // Randomize (Ctrl+R)
    if ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::R)) {
        app.randomize_selection();
    }

    // Handle global shortcuts (F11)
    if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F11)) {
        let fullscreen = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!fullscreen));
    }
}
