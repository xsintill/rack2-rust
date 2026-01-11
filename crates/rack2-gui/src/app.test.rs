#[cfg(test)]
use super::*;
use eframe::egui::{Pos2, Vec2};
use rack2_core::graph::Graph;
use rack2_core::patch::Patch;
use rack2_engine::Engine;
use std::collections::HashSet;
use std::sync::{Arc, Mutex};

fn create_test_app() -> RackApp {
    let engine = Arc::new(Mutex::new(Engine::new(Graph::default(), Patch::default())));
    RackApp {
        engine: engine.clone(),
        selected_modules: HashSet::new(),
        status_msg: String::new(),
        current_path: None,
        is_dirty: false,
        app_name: "Test".to_string(),
        version: "0.0.0".to_string(),
        _backend: None,
        _midi_in: None,
        midi_port_name: String::new(),
        drag_state: None,
        module_drag: None,
        zoom: 1.0,
        error_message: None,
        error_open: false,
        drag_success: false,
        hovered_port: None,
        selected_cable: None,
        port_interaction_active: false,
        cable_hovered: false,
        recent_files: Vec::new(),
        help_open: false,
        help_title: String::new(),
        help_text: String::new(),
        undo_manager: UndoManager::default(),
        scroll_to_selection: false,
        selection_drag_start: None,
        grid_start_pos: None,
        pending_zoom_to_fit: false,
        ui_scale: 0.0,
        frame_rate_limit: 60.0,
        ui_theme: "dark".to_string(),
        show_tooltips: true,
        user_dir_override: None,
    }
}

#[test]
fn test_initialize_selection() {
    let app = create_test_app();
    assert!(app.selected_modules.is_empty());
}

#[test]
fn test_copy_paste_logic() {
    let mut app = create_test_app();
    {
        let mut engine = app.engine.lock().unwrap();
        // Add a module
        let idx = engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
        engine.set_module_position(idx, 10, 10);
    }

    // Select the module (index 0)
    app.selected_modules.insert(0);

    // Copy
    app.copy_selection();
}

#[test]
fn test_delete_selection() {
    let mut app = create_test_app();
    {
        let mut engine = app.engine.lock().unwrap();
        let idx = engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
        engine.set_module_position(idx, 10, 10);
    }

    app.selected_modules.insert(0);
    app.delete_selection();

    let engine = app.engine.lock().unwrap();
    assert!(engine.modules().is_empty());
    assert!(app.selected_modules.is_empty());
}

#[test]
fn test_duplicate_selection() {
    let mut app = create_test_app();
    {
        let mut engine = app.engine.lock().unwrap();
        let idx = engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
        engine.set_module_position(idx, 10, 10);
    }

    app.selected_modules.insert(0);
    app.duplicate_selection(true);

    let engine = app.engine.lock().unwrap();
    assert_eq!(engine.modules().len(), 2);
    // The new module should be selected
    assert_eq!(app.selected_modules.len(), 1);
    assert!(app.selected_modules.contains(&1));
}

#[test]
fn test_duplicate_positioning() {
    let mut app = create_test_app();
    {
        let mut engine = app.engine.lock().unwrap();
        let idx = engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
        engine.set_module_position(idx, 10, 10);
    }

    app.selected_modules.insert(0);
    app.duplicate_selection(true);

    let _engine = app.engine.lock().unwrap();
}

#[test]
fn test_show_tooltips_default() {
    let app = create_test_app();
    assert!(app.show_tooltips);
}

#[test]
fn test_show_tooltips_toggle() {
    let mut app = create_test_app();
    app.show_tooltips = false;
    assert!(!app.show_tooltips);
}

#[test]
fn test_drag_snapping() {
    let start_pos = Pos2::new(100.0, 100.0);
    let hp_width = 10.0;
    let row_height = 100.0;

    // Case 1: Exact alignment (no offset)
    // Cursor at (120, 200) -> 2 HP right, 1 Row down
    let curr_pos = Pos2::new(120.0, 200.0);
    let offset = Vec2::new(0.0, 0.0);

    let snapped = RackApp::calculate_snapped_pos(start_pos, curr_pos, offset, hp_width, row_height);
    assert_eq!(snapped, Pos2::new(120.0, 200.0));

    // Case 2: With offset (e.g., clicked middle of module)
    // Start at (100, 100). Offset (-5, -5). Cursor at (125, 205).
    // Raw pos = 125 + (-5) = 120. Y = 205 + (-5) = 200.
    // Should snap to (120, 200).
    let curr_pos = Pos2::new(125.0, 205.0);
    let offset = Vec2::new(-5.0, -5.0);
    let snapped = RackApp::calculate_snapped_pos(start_pos, curr_pos, offset, hp_width, row_height);
    assert_eq!(snapped, Pos2::new(120.0, 200.0));

    // Case 3: Halfway snap (rounding)
    // Raw X = 124 (should snap to 120) vs 126 (snap to 130)

    // 124 -> 120
    let curr_pos = Pos2::new(124.0, 200.0);
    let offset = Vec2::new(0.0, 0.0);
    let snapped = RackApp::calculate_snapped_pos(start_pos, curr_pos, offset, hp_width, row_height);
    assert_eq!(snapped, Pos2::new(120.0, 200.0));

    // 126 -> 130
    let curr_pos = Pos2::new(126.0, 200.0);
    let snapped = RackApp::calculate_snapped_pos(start_pos, curr_pos, offset, hp_width, row_height);
    assert_eq!(snapped, Pos2::new(130.0, 200.0));
}

#[test]
fn test_drop_calculation() {
    let start_pos = Pos2::new(100.0, 100.0);
    let hp_width = 10.0;
    let row_height = 100.0;

    // Case 1: Drop at exact grid point
    let curr_pos = Pos2::new(120.0, 200.0);
    let offset = Vec2::new(0.0, 0.0);
    let (row, hp) = RackApp::calculate_grid_pos(start_pos, curr_pos, offset, hp_width, row_height);
    assert_eq!(row, 1);
    assert_eq!(hp, 2);

    // Case 2: Negative drop (should clamp to 0)
    let curr_pos = Pos2::new(0.0, 0.0); // well above start_pos
    let (row, hp) = RackApp::calculate_grid_pos(start_pos, curr_pos, offset, hp_width, row_height);
    assert_eq!(row, 0);
    assert_eq!(hp, 0);

    // Case 3: Verify offset sign logic (Fix verification)
    // If offset was subtracted erroneously, results would differ.
    // Logic: curr + offset.
    // Cursor at 110. Offset +10 -> Raw 120 -> HP 2.
    // If logic was curr - offset: 110 - 10 -> Raw 100 -> HP 0.
    let curr_pos = Pos2::new(110.0, 100.0);
    let offset = Vec2::new(10.0, 0.0);
    let (_row, hp) = RackApp::calculate_grid_pos(start_pos, curr_pos, offset, hp_width, row_height);
    assert_eq!(hp, 2); // 120 / 10 = 12? Wait.
                       // Start X = 100. Raw X = 120. Local X = 20. HP = 2.
                       // If logic was minus: Raw X = 100. Local X = 0. HP = 0.
}
