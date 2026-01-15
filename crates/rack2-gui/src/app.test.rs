// use super::*;
use crate::app::RackApp;
use crate::rack_workspace::RackWorkspace;
use crate::settings_manager::AppSettings;
use crate::test_utils::{create_test_app, GuiTester};
use crate::types::DragState;
use eframe::egui::{Pos2, Vec2};
use rand::Rng;
use std::path::PathBuf;
use tempfile::TempDir;

#[test]
fn test_paths() {
    let mut app = create_test_app();
    // Default paths are None or default
    // We can't verify absolute paths easily across platforms, but we can verify they return Some

    // Override user dir
    let random_id: u32 = rand::rng().random();
    let temp_dir = std::env::temp_dir().join(format!("rack2_test_ov_{}", random_id));
    std::fs::create_dir_all(&temp_dir).unwrap();
    app.project_manager.user_dir_override = Some(temp_dir.clone());

    assert!(app.get_user_dir().is_some());
    let template_path = app.get_template_path();
    assert!(template_path.is_some());
    assert!(app.get_autosave_path().is_some());
    assert!(
        AppSettings::get_settings_path(app.project_manager.user_dir_override.as_ref()).is_some()
    );
}

#[test]
fn test_settings_save_load() {
    let mut app = create_test_app();
    let temp_dir = TempDir::new().unwrap();
    let path = temp_dir.path().to_path_buf();
    app.project_manager.user_dir_override = Some(path.clone());

    app.settings.ui_scale = 1.5;
    app.settings.frame_rate_limit = 30.0;
    app.settings.save(app.project_manager.user_dir_override.as_ref());

    // Verify file exists
    let settings_path = path.join("settings.json");
    assert!(settings_path.exists());

    // We can't easily test load_settings because it's static and uses default path logic
    // unless we refactor load_settings to take a path.
    // But we verified save works.
}

#[test]
fn test_recent_files() {
    let mut app = create_test_app();
    let temp_dir = TempDir::new().unwrap();
    app.project_manager.user_dir_override = Some(temp_dir.path().to_path_buf());

    let p1 = PathBuf::from("patch1.rack");
    let p2 = PathBuf::from("patch2.rack");

    app.settings.add_recent_file(p1.clone(), app.project_manager.user_dir_override.as_ref());
    assert_eq!(app.settings.recent_files.len(), 1);
    assert_eq!(app.settings.recent_files[0], p1);

    app.settings.add_recent_file(p2.clone(), app.project_manager.user_dir_override.as_ref());
    assert_eq!(app.settings.recent_files.len(), 2);
    assert_eq!(app.settings.recent_files[0], p2);

    // Deduplication
    app.settings.add_recent_file(p1.clone(), app.project_manager.user_dir_override.as_ref());
    assert_eq!(app.settings.recent_files.len(), 2);
    assert_eq!(app.settings.recent_files[0], p1);
}

#[test]
fn test_apply_theme() {
    let ctx = eframe::egui::Context::default();
    AppSettings::apply_theme(&ctx, "light");
    AppSettings::apply_theme(&ctx, "dark");
    AppSettings::apply_theme(&ctx, "hcdark");
}

#[test]
fn test_calculate_snapped_pos() {
    let start_pos = Pos2::new(100.0, 100.0);
    let curr_pos = Pos2::new(116.0, 105.0); // Slightly off
    let offset = Vec2::ZERO;
    let hp_width = 10.0;
    let row_height = 100.0;

    let snapped =
        RackWorkspace::calculate_snapped_pos(start_pos, curr_pos, offset, hp_width, row_height);
    // 16 diff -> 1.6 HP -> round to 2 HP -> +20
    // 5 diff -> 0.05 row -> round to 0 -> +0
    assert_eq!(snapped, Pos2::new(120.0, 100.0));
}

#[test]
fn test_calculate_grid_pos() {
    let start_pos = Pos2::new(0.0, 0.0);
    let curr_pos = Pos2::new(25.0, 150.0);
    let offset = Vec2::ZERO;
    let hp_width = 10.0;
    let row_height = 100.0;

    let (row, hp) =
        RackWorkspace::calculate_grid_pos(start_pos, curr_pos, offset, hp_width, row_height);
    assert_eq!(row, 2); // 150/100 = 1.5 -> round to 2
    assert_eq!(hp, 3); // 25/10 = 2.5 -> round to 3
}

#[test]
fn test_save_autosave() {
    let app = create_test_app();
    // Cannot mutate app here to set user_dir_override if create_test_app returns immutable
    // But create_test_app returns RackApp.
    let mut app = app;
    let temp_dir = TempDir::new().unwrap();
    app.project_manager.user_dir_override = Some(temp_dir.path().to_path_buf());

    app.save_autosave();
    let path = temp_dir.path().join("autosave.rack");
    assert!(path.exists());
}

#[test]
fn test_load_patch_fail_read() {
    let mut app = create_test_app();
    app.load_patch(PathBuf::from("non_existent.rack"));
    assert_eq!(app.status_msg, "Failed to read file");
}

#[test]
fn test_load_patch_fail_parse() {
    let mut app = create_test_app();
    let temp_dir = TempDir::new().unwrap();
    let path = temp_dir.path().join("bad.rack");
    std::fs::write(&path, "invalid json").unwrap();

    app.load_patch(path);
    assert_eq!(app.status_msg, "Failed to parse patch");
}

#[test]
fn test_load_patch_success() {
    let mut app = create_test_app();
    let temp_dir = TempDir::new().unwrap();
    let path = temp_dir.path().join("good.rack");

    // Create valid patch
    let patch = rack2_core::patch::Patch::default();
    let json = serde_json::to_string(&patch).unwrap();
    std::fs::write(&path, json).unwrap();

    app.load_patch(path.clone());
    assert_eq!(app.status_msg, "Loaded patch");
    assert_eq!(app.project_manager.current_path, Some(path));
    assert!(!app.project_manager.is_dirty);
}

#[test]
fn test_import_selection_fail() {
    let mut app = create_test_app();
    app.import_selection(PathBuf::from("missing.json"));
    assert_eq!(app.status_msg, "Failed to read selection file");
}

#[test]
fn test_import_selection() {
    let mut app = create_test_app();
    let temp_dir = TempDir::new().unwrap();
    let path = temp_dir.path().join("selection.json");

    let patch = rack2_core::patch::Patch::default();
    let json = serde_json::to_string(&patch).unwrap();
    std::fs::write(&path, json).unwrap();

    app.import_selection(path);
    assert_eq!(app.status_msg, "Imported selection");
}

#[test]
fn test_select_all_deselect_all() {
    let mut app = create_test_app();
    {
        let mut engine = app.engine.lock().unwrap();
        engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
        engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
    }

    app.select_all();
    assert_eq!(app.selection_manager.selected_modules.len(), 2);

    app.selection_manager.selected_cable = Some(0);
    app.deselect_all();
    assert!(app.selection_manager.selected_cable.is_none());
    assert!(app.selection_manager.selected_modules.is_empty());
}

#[test]
fn test_copy_selection_empty() {
    let app = create_test_app();
    assert!(app.copy_selection().is_none());
}

#[test]
fn test_copy_selection_with_cables() {
    let mut app = create_test_app();
    {
        let mut engine = app.engine.lock().unwrap();
        let m1 = engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
        let m2 = engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
        engine.add_cable(m1 as u32, 0, m2 as u32, 0);
    }

    app.select_all();
    let json = app.copy_selection().unwrap();

    // Deserialize to check cables
    let patch: rack2_core::patch::Patch = serde_json::from_str(&json).unwrap();
    assert_eq!(patch.modules.len(), 2);
    assert_eq!(patch.cables.len(), 1);
}

#[test]
fn test_paste_from_text() {
    let mut app = create_test_app();

    // Create a patch string with one module
    let mut patch = rack2_core::patch::Patch::default();
    patch.modules.push(rack2_core::patch::ModuleDef {
        id: 0,
        row: 0,
        position: 0,
        kind: "SineOsc".to_string(),
        params: std::collections::HashMap::new(),
        bypassed: false,
    });
    let json = serde_json::to_string(&patch).unwrap();

    app.paste_from_text(json, None);
    assert_eq!(app.status_msg, "Pasted selection");
}

#[test]
fn test_duplicate_selection() {
    let mut app = create_test_app();
    {
        let mut engine = app.engine.lock().unwrap();
        engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
    }
    app.select_all();
    app.duplicate_selection(false);

    let engine = app.engine.lock().unwrap();
    assert_eq!(engine.num_modules(), 2);
}

#[test]
fn test_duplicate_selection_with_cables() {
    let mut app = create_test_app();
    {
        let mut engine = app.engine.lock().unwrap();
        let m1 = engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
        let m2 = engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
        engine.add_cable(m1 as u32, 0, m2 as u32, 0);
    }
    app.select_all();
    app.duplicate_selection(true);

    let engine = app.engine.lock().unwrap();
    assert_eq!(engine.num_modules(), 4);
    assert_eq!(engine.cables().len(), 2);
}

#[test]
fn test_delete_selection() {
    let mut app = create_test_app();
    {
        let mut engine = app.engine.lock().unwrap();
        engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
    }
    app.select_all();
    app.delete_selection();

    let engine = app.engine.lock().unwrap();
    assert_eq!(engine.num_modules(), 0);
}

#[test]
fn test_clear_cables() {
    let mut app = create_test_app();
    {
        let mut engine = app.engine.lock().unwrap();
        let m1 = engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
        let m2 = engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
        engine.add_cable(m1 as u32, 0, m2 as u32, 0);
    }

    app.clear_cables();

    let engine = app.engine.lock().unwrap();
    assert!(engine.cables().is_empty());
}

#[test]
fn test_clear_cables_undo() {
    let mut app = create_test_app();
    {
        let mut engine = app.engine.lock().unwrap();
        let m1 = engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
        let m2 = engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
        engine.add_cable(m1 as u32, 0, m2 as u32, 0);
    }

    app.clear_cables();
    app.undo();

    let engine = app.engine.lock().unwrap();
    assert_eq!(engine.cables().len(), 1);
}

#[test]
fn test_disconnect_selection() {
    let mut app = create_test_app();
    {
        let mut engine = app.engine.lock().unwrap();
        let m1 = engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
        let m2 = engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
        engine.add_cable(m1 as u32, 0, m2 as u32, 0);
    }

    // Select m1
    app.selection_manager.selected_modules.insert(0);
    app.disconnect_selection();

    let engine = app.engine.lock().unwrap();
    assert!(engine.cables().is_empty());
}

#[test]
fn test_disconnect_selection_partial() {
    let mut app = create_test_app();
    {
        let mut engine = app.engine.lock().unwrap();
        let m1 = engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
        let m2 = engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
        let m3 = engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
        // Cable 1: m1 <-> m2
        engine.add_cable(m1 as u32, 0, m2 as u32, 0);
        // Cable 2: m2 <-> m3
        engine.add_cable(m2 as u32, 1, m3 as u32, 0);
    }

    // Select m3 only. Should remove cable 2 but keep cable 1.
    app.selection_manager.selected_modules.insert(2);
    app.disconnect_selection();

    let engine = app.engine.lock().unwrap();
    assert_eq!(engine.cables().len(), 1);
    let c = &engine.cables()[0];
    assert_eq!(c.from_module, 0);
    assert_eq!(c.to_module, 1);
}

#[test]
fn test_bypass_selection() {
    let mut app = create_test_app();
    {
        let mut engine = app.engine.lock().unwrap();
        engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
    }
    app.selection_manager.selected_modules.insert(0);
    app.bypass_selection();

    {
        let engine = app.engine.lock().unwrap();
        assert!(engine.is_bypassed(0));
    }

    app.bypass_selection();
    {
        let engine = app.engine.lock().unwrap();
        assert!(!engine.is_bypassed(0));
    }
}

#[test]
fn test_bypass_selection_mixed() {
    let mut app = create_test_app();
    {
        let mut engine = app.engine.lock().unwrap();
        engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
        engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
    }
    app.selection_manager.selected_modules.insert(0);
    app.selection_manager.selected_modules.insert(1);

    // Set m1 bypassed
    {
        let mut engine = app.engine.lock().unwrap();
        engine.set_bypassed(0, true);
    }

    // One is bypassed, one is not.
    // Logic: if ANY active (not bypassed), bypass all.
    // m1 is bypassed. m2 is active. So should bypass both.
    app.bypass_selection();

    let engine = app.engine.lock().unwrap();
    assert!(engine.is_bypassed(0));
    assert!(engine.is_bypassed(1));
}

#[test]
fn test_initialize_selection_dirty() {
    let mut app = create_test_app();
    {
        let mut engine = app.engine.lock().unwrap();
        let m = engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
        engine.modules_mut()[m].set_param(0, 0.5); // Change param
    }
    app.selection_manager.selected_modules.insert(0);
    app.project_manager.is_dirty = false;

    app.initialize_selection();

    assert!(app.project_manager.is_dirty);
    // Param should be default (assuming default is not 0.5)
}

#[test]
fn test_randomize_selection_range() {
    let mut app = create_test_app();
    {
        let mut engine = app.engine.lock().unwrap();
        engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
    }
    app.selection_manager.selected_modules.insert(0);
    app.randomize_selection();
    assert_eq!(app.status_msg, "Randomized selection");
}

#[test]
fn test_undo_redo() {
    let mut app = create_test_app();

    // Push state BEFORE action (captures empty state)
    app.push_undo_state("add module");

    // Action 1: Add module
    {
        let mut engine = app.engine.lock().unwrap();
        engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
    }

    // Undo
    app.undo();
    assert_eq!(app.status_msg, "Undo: add module");
    {
        let engine = app.engine.lock().unwrap();
        assert_eq!(engine.num_modules(), 0);
    }

    // Redo
    app.redo();
    assert_eq!(app.status_msg, "Redo: add module");
    {
        let engine = app.engine.lock().unwrap();
        assert_eq!(engine.num_modules(), 1);
    }
}

#[test]
fn test_update_ui_smoke() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();
    tester.run_frame(&mut app, |ctx, app| {
        app.update_ui(ctx);
    });
}

#[test]
fn test_help_window_rendering() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();
    app.help_open = true;
    tester.run_frame(&mut app, |ctx, app| {
        app.update_ui(ctx);
    });
}

#[test]
fn test_error_dialog_rendering() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();
    app.error_open = true;
    app.error_message = Some("Test error".to_string());
    tester.run_frame(&mut app, |ctx, app| {
        app.update_ui(ctx);
    });
}

#[test]
fn test_module_drag_drop() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    {
        let mut engine = app.engine.lock().unwrap();
        engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
        // Position at 0,0
        engine.set_module_position(0, 0, 0);
    }

    // 1. Start drag
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        let pos = Pos2::new(10.0, 10.0);
        input.events.push(eframe::egui::Event::PointerButton {
            pos,
            button: eframe::egui::PointerButton::Primary,
            pressed: true,
            modifiers: Default::default(),
        });
        input.events.push(eframe::egui::Event::PointerMoved(pos));
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });

    // 2. Move drag
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        let pos = Pos2::new(100.0, 100.0);
        input.events.push(eframe::egui::Event::PointerMoved(pos));
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });

    // 3. Drop
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        let pos = Pos2::new(100.0, 100.0);
        input.events.push(eframe::egui::Event::PointerButton {
            pos,
            button: eframe::egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        });
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });
}

#[test]
fn test_cable_interaction_coverage() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    // Add two modules and a cable
    {
        let mut engine = app.engine.lock().unwrap();
        let m1 = engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
        let m2 = engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
        engine.set_module_position(m1, 0, 0);
        engine.set_module_position(m2, 0, 20);
        engine.add_cable(m1 as u32, 0, m2 as u32, 0);
    }

    // 1. Hover over cable
    // Simulate `selected_cable` state directly to test rendering of selected cable.
    app.selection_manager.selected_cable = Some(0);

    tester.run_frame(&mut app, |ctx, app| {
        app.update_ui(ctx);
    });

    // 2. Simulate cable hover state
    app.workspace.cable_hovered = true;
    tester.run_frame(&mut app, |ctx, app| {
        app.update_ui(ctx);
    });

    // 3. Simulate dragging a new cable (from port)
    app.workspace.drag_state =
        Some(DragState { from_module: 0, from_port: 0, from_is_input: false });

    tester.run_frame(&mut app, |ctx, app| {
        // Simulate mouse move
        let mut input = eframe::egui::RawInput::default();
        input.events.push(eframe::egui::Event::PointerMoved(Pos2::new(100.0, 100.0)));
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });
}

#[test]
fn test_scroll_conditions() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    // Condition 1: Ctrl pressed
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        input.modifiers.ctrl = true;
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });

    // Condition 2: Drag state active
    app.workspace.drag_state =
        Some(DragState { from_module: 0, from_port: 0, from_is_input: false });
    tester.run_frame(&mut app, |ctx, app| {
        app.update_ui(ctx);
    });

    // Condition 3: Cable hovered
    app.workspace.cable_hovered = true;
    tester.run_frame(&mut app, |ctx, app| {
        app.update_ui(ctx);
    });
}

#[test]
fn test_load_settings_smoke() {
    // Just verify it runs and returns default (since file likely missing or invalid path)
    let settings = AppSettings::load();
    assert!(settings.ui_scale >= 0.0);
}

#[test]
fn test_zoom_limits() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    // Zoom way out
    app.workspace.zoom = 0.25;
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        input.events.push(eframe::egui::Event::Zoom(0.1));
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });
    assert_eq!(app.workspace.zoom, 0.25); // Should be clamped

    // Zoom way in
    app.workspace.zoom = 4.0;
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        input.events.push(eframe::egui::Event::Zoom(10.0));
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });
    assert_eq!(app.workspace.zoom, 4.0); // Should be clamped
}

#[test]
fn test_box_selection() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    // Add a module at 0,0
    {
        let mut engine = app.engine.lock().unwrap();
        engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
        engine.set_module_position(0, 0, 0);
    }

    // 1. Start drag at 800,600 (far outside module)
    // We hold Ctrl to disable ScrollArea handling the drag (enable_scrolling is !ctrl)
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        let start = Pos2::new(800.0, 600.0);
        input.modifiers.ctrl = true;
        input.events.push(eframe::egui::Event::PointerButton {
            pos: start,
            button: eframe::egui::PointerButton::Primary,
            pressed: true,
            modifiers: input.modifiers,
        });
        input.events.push(eframe::egui::Event::PointerMoved(start));
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });

    // Check selection_drag_start
    assert!(app.workspace.selection_drag_start.is_some());

    // 2. Move to 50,50 (inside module rect)
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        let current = Pos2::new(50.0, 50.0);
        input.modifiers.ctrl = true;
        input.events.push(eframe::egui::Event::PointerMoved(current));
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });

    // 3. Release
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        let end = Pos2::new(50.0, 50.0);
        input.modifiers.ctrl = true;
        input.events.push(eframe::egui::Event::PointerButton {
            pos: end,
            button: eframe::egui::PointerButton::Primary,
            pressed: false,
            modifiers: input.modifiers,
        });
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });

    // Module 0 should be selected
    assert!(app.selection_manager.selected_modules.contains(&0));
}

#[test]
fn test_copy_paste_shortcuts() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    // Add module and select it
    {
        let mut engine = app.engine.lock().unwrap();
        engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
    }
    app.selection_manager.selected_modules.insert(0);

    // 1. Ctrl+C (Copy)
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        // Set both ctrl and command to cover platforms
        input.modifiers.ctrl = true;
        input.modifiers.command = true;
        input.events.push(eframe::egui::Event::Key {
            key: eframe::egui::Key::C,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: input.modifiers,
        });
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });

    // Check status
    assert_eq!(app.status_msg, "Copied selection");

    // 2. Ctrl+V (Paste)
    let _paste_text = app.copy_selection().unwrap(); // Get valid JSON, avoid unused warning

    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        input.modifiers.ctrl = true;
        input.modifiers.command = true;
        input.events.push(eframe::egui::Event::Key {
            key: eframe::egui::Key::V,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: input.modifiers,
        });
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });
}

#[test]
fn test_update_ui_zoom() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    app.workspace.zoom = 1.0;

    // Simulate zoom in
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        input.events.push(eframe::egui::Event::Zoom(1.1));
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });

    // Zoom should have changed
    assert!(app.workspace.zoom > 1.0);
}

#[test]
fn test_update_loop_shortcuts() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    // Select all (Ctrl+A)
    {
        let mut engine = app.engine.lock().unwrap();
        engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
    }

    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        input.modifiers.ctrl = true;
        input.events.push(eframe::egui::Event::Key {
            key: eframe::egui::Key::A,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: input.modifiers,
        });
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });
    assert!(!app.selection_manager.selected_modules.is_empty());

    // Delete
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        input.events.push(eframe::egui::Event::Key {
            key: eframe::egui::Key::Delete,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        });
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });
    assert!(app.selection_manager.selected_modules.is_empty());
}

#[test]
fn test_zoom_logic_explicit() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    app.workspace.zoom = 1.0;

    // Simulate zoom in
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        input.events.push(eframe::egui::Event::Zoom(1.1));
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });

    // Zoom should have changed
    assert!(app.workspace.zoom > 1.0);
}

#[test]
fn test_shortcuts_extended() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    // Add module
    {
        let mut engine = app.engine.lock().unwrap();
        engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
    }
    app.selection_manager.selected_modules.insert(0);

    // Ctrl+D (Duplicate)
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        input.modifiers.ctrl = true;
        input.events.push(eframe::egui::Event::Key {
            key: eframe::egui::Key::D,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: input.modifiers,
        });
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });
    assert_eq!(app.status_msg, "Duplicated selection");

    // Ctrl+I (Initialize)
    app.selection_manager.selected_modules.insert(0); // Ensure selected
                                                      // Change param to make it dirty
    {
        let mut engine = app.engine.lock().unwrap();
        engine.modules_mut()[0].set_param(0, 0.5);
    }

    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        input.modifiers.ctrl = true;
        input.events.push(eframe::egui::Event::Key {
            key: eframe::egui::Key::I,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: input.modifiers,
        });
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });
    assert_eq!(app.status_msg, "Initialized selection");

    // Ctrl+E (Bypass)
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        input.modifiers.ctrl = true;
        input.events.push(eframe::egui::Event::Key {
            key: eframe::egui::Key::E,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: input.modifiers,
        });
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });
    assert!(app.status_msg.contains("Bypassed"));

    // Ctrl+R (Randomize)
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        input.modifiers.ctrl = true;
        input.events.push(eframe::egui::Event::Key {
            key: eframe::egui::Key::R,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: input.modifiers,
        });
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });
    assert_eq!(app.status_msg, "Randomized selection");
}
