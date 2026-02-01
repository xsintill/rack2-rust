use super::*;
use eframe::egui::{Pos2, Vec2};

#[test]
fn test_calculate_snapped_pos() {
    let start_pos = Pos2::new(10.0, 10.0);
    let curr_pos = Pos2::new(100.0, 100.0);
    let offset = Vec2::ZERO;
    let hp_width = 10.0;
    let row_height = 100.0;

    // Relative pos: (90, 90).
    // Snapped HP: 90/10 = 9.
    // Snapped Row: 90/100 = 0.9 -> 1.
    // Result: start + (90, 100) = (100, 110).

    let res =
        RackWorkspace::calculate_snapped_pos(start_pos, curr_pos, offset, hp_width, row_height);
    assert_eq!(res, Pos2::new(100.0, 110.0));
}

#[test]
fn test_calculate_grid_pos() {
    let start_pos = Pos2::new(0.0, 0.0);
    let curr_pos = Pos2::new(25.0, 150.0);
    let offset = Vec2::ZERO;
    let hp_width = 10.0;
    let row_height = 100.0;

    // HP: 25/10 = 2.5 -> 3.
    // Row: 150/100 = 1.5 -> 2.

    let (row, hp) =
        RackWorkspace::calculate_grid_pos(start_pos, curr_pos, offset, hp_width, row_height);
    assert_eq!(hp, 3);
    assert_eq!(row, 2);
}

#[test]
fn test_zoom_to_fit() {
    use crate::test_utils::{create_test_app, GuiTester};
    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    // Add modules far apart
    {
        let mut engine = app.engine.lock().unwrap();
        engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
        engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
        engine.set_module_position(0, 0, 0);
        engine.set_module_position(1, 10, 100); // Far away
    }

    app.workspace.pending_zoom_to_fit = true;

    tester.run_frame(&mut app, |ctx, app| {
        app.update_ui(ctx);
    });

    // Zoom should be adjusted. Default is 1.0.
    // Content is huge, so zoom should decrease.
    // Min zoom is 0.25.
    assert!(app.workspace.zoom < 1.0);
}

#[test]
fn test_zoom_to_fit_empty() {
    use crate::test_utils::{create_test_app, GuiTester};
    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    app.workspace.pending_zoom_to_fit = true;

    tester.run_frame(&mut app, |ctx, app| {
        app.update_ui(ctx);
    });

    // Should not change if empty
    assert_eq!(app.workspace.zoom, 1.0);
}

#[test]
fn test_workspace_module_drop() {
    use crate::test_utils::{create_test_app, GuiTester};
    use crate::types::ModuleDragState;
    use eframe::egui::{Pos2, Vec2};

    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    {
        let mut engine = app.engine.lock().unwrap();
        engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
        engine.set_module_position(0, 0, 0);
    }

    // Simulate drag state
    app.workspace.module_drag = Some(ModuleDragState { index: 0, offset: Vec2::ZERO });
    app.workspace.grid_start_pos = Some(Pos2::ZERO);

    // Run frame with mouse release
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        // Drop at 100, 100
        input.events.push(eframe::egui::Event::PointerMoved(Pos2::new(100.0, 100.0)));
        input.events.push(eframe::egui::Event::PointerButton {
            pos: Pos2::new(100.0, 100.0),
            button: eframe::egui::PointerButton::Primary,
            pressed: false, // Release
            modifiers: Default::default(),
        });
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });

    // Check if position updated
    {
        let grid_pos = app.workspace.grid_start_pos.unwrap();
        let engine = app.engine.lock().unwrap();
        let (row, hp) = engine.module_positions[0];

        // Calculate expected based on grid_pos
        // drop pos 100, 100
        let rel_x = 100.0 - grid_pos.x;
        let expected_hp = (rel_x / 15.0).round().max(0.0) as usize;

        assert_eq!(hp, expected_hp);
    }
}

#[test]
fn test_workspace_esc_cancel_drag() {
    use crate::test_utils::{create_test_app, GuiTester};
    use crate::types::ModuleDragState;
    use eframe::egui::{Key, Pos2, Vec2};

    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    {
        let mut engine = app.engine.lock().unwrap();
        engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
        engine.set_module_position(0, 0, 0);
    }

    app.workspace.module_drag = Some(ModuleDragState { index: 0, offset: Vec2::ZERO });

    // Press ESC
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        input.events.push(eframe::egui::Event::Key {
            key: Key::Escape,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
            physical_key: None,
        });
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });

    assert!(app.workspace.module_drag.is_none());
}

#[test]
fn test_workspace_selection_cancel_on_drag() {
    use crate::test_utils::{create_test_app, GuiTester};
    use crate::types::ModuleDragState;
    use eframe::egui::{Pos2, Vec2};
    use std::collections::HashSet;

    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    app.workspace.selection_drag_start = Some(Pos2::ZERO);
    app.workspace.selection_start_modules = Some(HashSet::new());

    // Start dragging a module
    app.workspace.module_drag = Some(ModuleDragState { index: 0, offset: Vec2::ZERO });

    tester.run_frame(&mut app, |ctx, app| {
        app.update_ui(ctx);
    });

    // Selection drag should be cancelled
    assert!(app.workspace.selection_drag_start.is_none());
}

#[test]
fn test_calculate_grid_pos_negative() {
    let start_pos = Pos2::new(0.0, 0.0);
    let curr_pos = Pos2::new(-100.0, -100.0);
    let offset = Vec2::ZERO;
    let hp_width = 10.0;
    let row_height = 100.0;

    // Should clamp to 0
    let (row, hp) =
        RackWorkspace::calculate_grid_pos(start_pos, curr_pos, offset, hp_width, row_height);
    assert_eq!(hp, 0);
    assert_eq!(row, 0);
}

#[test]
fn test_workspace_selection_outside() {
    use crate::test_utils::{create_test_app, GuiTester};
    use eframe::egui::Pos2;

    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    // Start selection
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        input.events.push(eframe::egui::Event::PointerButton {
            pos: Pos2::ZERO,
            button: eframe::egui::PointerButton::Primary,
            pressed: true,
            modifiers: Default::default(),
        });
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });

    // Move mouse outside (PointerGone) and release
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        input.events.push(eframe::egui::Event::PointerGone);
        input.events.push(eframe::egui::Event::PointerButton {
            pos: Pos2::ZERO,
            button: eframe::egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        });
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });

    assert!(app.workspace.selection_drag_start.is_none());
}

#[test]
fn test_workspace_cable_rendering() {
    use crate::test_utils::{create_test_app, GuiTester};

    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    {
        let mut engine = app.engine.lock().unwrap();
        engine.register_module(rack2_loader::create_module("Gain").unwrap());
        engine.register_module(rack2_loader::create_module("Gain").unwrap());
        engine.set_module_position(0, 0, 0);
        engine.set_module_position(1, 0, 10);
        engine.add_cable(0, 0, 1, 0);
    }

    tester.run_frame(&mut app, |ctx, app| {
        app.update_ui(ctx);
    });

    assert!(!app.workspace.cable_hovered);
}
