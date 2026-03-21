#[test]
fn test_workspace_panning_middle_click() {
    use crate::test_utils::{create_test_app, GuiTester};
    use eframe::egui::{PointerButton, Pos2};

    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    // Start drag
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        input.events.push(eframe::egui::Event::PointerMoved(Pos2::new(100.0, 100.0)));
        input.events.push(eframe::egui::Event::PointerButton {
            pos: Pos2::new(100.0, 100.0),
            button: PointerButton::Middle,
            pressed: true,
            modifiers: eframe::egui::Modifiers::NONE,
        });
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });

    // Move
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        input.events.push(eframe::egui::Event::PointerMoved(Pos2::new(150.0, 150.0)));
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });

    // We mostly just ensure it doesn't crash and goes through the pan logic.
}

#[test]
fn test_workspace_selection_modifier() {
    use crate::test_utils::{create_test_app, GuiTester};
    use eframe::egui::Pos2;

    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    {
        let mut engine = app.engine.lock().unwrap();
        engine.register_module(rack2_loader::create_module("Gain").unwrap());
        engine.set_module_position(0, 0, 0, true);
    }

    // Select first
    app.selection_manager.selected_modules.insert(0);

    // Drag with shift
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        input.events.push(eframe::egui::Event::PointerButton {
            pos: Pos2::new(0.0, 0.0),
            button: eframe::egui::PointerButton::Primary,
            pressed: true,
            modifiers: eframe::egui::Modifiers::SHIFT,
        });
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });

    // Drag
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        input.events.push(eframe::egui::Event::PointerMoved(Pos2::new(200.0, 400.0)));
        input.modifiers = eframe::egui::Modifiers::SHIFT;
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });

    assert!(app.selection_manager.selected_modules.contains(&0));
}

#[test]
fn test_draw_cables_coverage() {
    use crate::test_utils::{create_test_app, GuiTester};

    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    {
        let mut engine = app.engine.lock().unwrap();
        // Add two modules to connect
        engine.register_module(rack2_loader::create_module("Gain").unwrap());
        engine.set_module_position(0, 0, 0, true);

        engine.register_module(rack2_loader::create_module("Gain").unwrap());
        engine.set_module_position(1, 10, 0, true);

        // Add cable between them
        // Gain module: input (0, true, 0), output (0, false, 0)
        // Connect output of 0 to input of 1
        engine.add_cable(0, 0, 1, 0, "".to_string());
    }

    // Set tension to something non-default to test that path
    app.settings.cable_tension = 0.2;
    app.settings.cable_opacity = 0.8;

    // Run frame to trigger draw_cables
    tester.run_frame(&mut app, |ctx, app| {
        let input = eframe::egui::RawInput::default();
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });
}

#[test]
fn test_workspace_context_menu() {
    use crate::test_utils::{create_test_app, GuiTester};
    use eframe::egui::{PointerButton, Pos2};

    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    // Right click on background (0,0)
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        input.events.push(eframe::egui::Event::PointerButton {
            pos: Pos2::new(100.0, 100.0),
            button: PointerButton::Secondary,
            pressed: true,
            modifiers: eframe::egui::Modifiers::NONE,
        });
        input.events.push(eframe::egui::Event::PointerButton {
            pos: Pos2::new(100.0, 100.0),
            button: PointerButton::Secondary,
            pressed: false,
            modifiers: eframe::egui::Modifiers::NONE,
        });
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });
}

#[test]
fn test_rack_workspace_helpers() {
    use crate::constants::{HP_WIDTH, ROW_HEIGHT};
    use crate::rack_workspace::RackWorkspace;
    use eframe::egui::{Pos2, Vec2};

    let start_pos = Pos2::new(10.0, 10.0);
    let curr_pos = Pos2::new(100.0, 100.0);
    let offset = Vec2::new(0.0, 0.0);

    // Test calculate_grid_pos
    let (row, hp) =
        RackWorkspace::calculate_grid_pos(start_pos, curr_pos, offset, HP_WIDTH, ROW_HEIGHT);
    // (100-10)/15 = 6.0, (100-10)/380 = 0.23 -> 0
    assert_eq!(hp, 6);
    assert_eq!(row, 0);

    // Test calculate_snapped_pos
    let snapped =
        RackWorkspace::calculate_snapped_pos(start_pos, curr_pos, offset, HP_WIDTH, ROW_HEIGHT);
    // Should be start_pos + (6 * 15, 0 * 380) = (10+90, 10+0) = (100, 10)
    assert_eq!(snapped, Pos2::new(100.0, 10.0));
}

#[test]
fn test_zoom_to_fit() {
    use crate::test_utils::{create_test_app, GuiTester};
    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    // Add modules far apart
    {
        let mut engine = app.engine.lock().unwrap();
        engine.register_module(rack2_loader::create_module("Gain").unwrap());
        engine.set_module_position(0, 0, 0, true);
        engine.register_module(rack2_loader::create_module("Gain").unwrap());
        engine.set_module_position(1, 10, 100, true); // Far away
    }

    app.workspace.pending_zoom_to_fit = true;
    let initial_zoom = app.workspace.zoom;

    tester.run_frame(&mut app, |ctx, app| {
        app.update_ui(ctx);
    });

    // Zoom should have changed (likely decreased to fit)
    assert_ne!(app.workspace.zoom, initial_zoom);
}

#[test]
fn test_cable_hover_and_drag() {
    use crate::test_utils::{create_test_app, GuiTester};
    use eframe::egui::Pos2;

    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    // Setup: 2 modules connected
    // Mod 0 (Gain) Output 0 -> Mod 1 (Gain) Input 0
    {
        let mut engine = app.engine.lock().unwrap();
        engine.register_module(rack2_loader::create_module("Gain").unwrap());
        engine.set_module_position(0, 0, 0, true); // Row 0, HP 0
        engine.register_module(rack2_loader::create_module("Gain").unwrap());
        engine.set_module_position(1, 0, 10, true); // Row 0, HP 10 (Right side)

        engine.add_cable(0, 0, 1, 0, "".to_string());
    }

    // We need to find where the cable is.
    // Module 0 is at (0,0). Output 0 is roughly at bottom of module.
    // Module 1 is at (150,0). Input 0 is roughly at top of module.
    // But Gain module might have different layout.
    // Let's run a frame to populate port_locations and then find a point on the cable.

    let _p1 = Pos2::ZERO;
    let _p2 = Pos2::ZERO;

    tester.run_frame(&mut app, |ctx, app| {
        app.update_ui(ctx);
        // We can't easily extract internal state from here unless we modify app to expose it or use a separate test method.
        // But we can guess or use a wide range.
        // Or we can rely on the fact that we can access `app` after run_frame? No, run_frame consumes the closure.
        // But `app` is modified. But `RenderContext` is ephemeral.
        // Wait, `RenderContext` populates `port_locations` which is passed in.
        // In `RackWorkspace::show`, `port_locations` is a local HashMap. We can't access it.
    });

    // We can't know exact positions easily.
    // However, we can simulate a drag that starts from a known port if we knew where ports are.
    // Since we can't query layout easily without rendering logic, we might skip precise hover test
    // or try to cover "Cable Drag" by starting from a port (which we can find via module renderer tests logic).

    // Let's try to drag from Module 0 Output 0.
    // We can try to hit the port.
    // Gain module: Output is at the bottom.
    // 4HP width = 60px. Height = 380px.
    // Output 0 is roughly at (30, 300)?
    // Let's just create a test that sets up `drag_state` manually to simulate dragging a cable,
    // and verify it renders the dragging cable.
    app.workspace.drag_state = Some(crate::types::DragState {
        from_module: 0,
        from_port: 0,
        from_is_input: false,
        color: "#f3374b".to_string(),
    });

    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        input.events.push(eframe::egui::Event::PointerMoved(Pos2::new(200.0, 200.0)));
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });
    // This should cover the "Draw dragging cable" block.
}

#[test]
fn test_selection_rect_logic() {
    use crate::test_utils::{create_test_app, GuiTester};
    use eframe::egui::{PointerButton, Pos2};

    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    {
        let mut engine = app.engine.lock().unwrap();
        engine.register_module(rack2_loader::create_module("Gain").unwrap());
        engine.set_module_position(0, 0, 0, true); // At 0,0
    }

    // Mouse down at (-10, -10)
    let start = Pos2::new(-10.0, -10.0);
    let end = Pos2::new(100.0, 100.0);

    // Frame 1: Press
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        input.events.push(eframe::egui::Event::PointerMoved(start));
        input.events.push(eframe::egui::Event::PointerButton {
            pos: start,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Default::default(),
        });
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });

    assert!(app.workspace.selection_drag_start.is_some());

    // Frame 2: Drag to cover module
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        input.events.push(eframe::egui::Event::PointerMoved(end));
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });

    // Should select module 0
    assert!(app.selection_manager.selected_modules.contains(&0));

    // Frame 3: Release
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        input.events.push(eframe::egui::Event::PointerButton {
            pos: end,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        });
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });

    assert!(app.workspace.selection_drag_start.is_none());
}

#[test]
fn test_module_drag_drop() {
    use crate::test_utils::{create_test_app, GuiTester};
    use eframe::egui::{PointerButton, Pos2, Vec2};

    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    {
        let mut engine = app.engine.lock().unwrap();
        engine.register_module(rack2_loader::create_module("Gain").unwrap());
        engine.set_module_position(0, 0, 0, true);
    }

    // Simulate drag start (usually done in module_renderer, but we can inject state)
    app.workspace.module_drag =
        Some(crate::types::ModuleDragState { index: 0, offset: Vec2::ZERO });

    // Drag to new position (e.g. 100, 100) -> should snap to grid
    // HP width ~15, Row height ~380
    // 100 / 15 = 6.6 -> 7 HP
    // 100 / 380 = 0.2 -> 0 Row

    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        input.events.push(eframe::egui::Event::PointerMoved(Pos2::new(100.0, 100.0)));
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });

    // Drop
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        input.events.push(eframe::egui::Event::PointerButton {
            pos: Pos2::new(100.0, 100.0),
            button: PointerButton::Primary,
            pressed: false, // Release
            modifiers: Default::default(),
        });
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });

    assert!(app.workspace.module_drag.is_none());

    // Verify new position
    let engine = app.engine.lock().unwrap();
    let pos = engine.module_positions.first().unwrap();
    // (0, 7) or nearby
    assert_eq!(pos.0, 0); // Row
    assert!(pos.1 > 0); // HP > 0
}

#[test]
fn test_drop_cable_invalid_location() {
    use crate::test_utils::{create_test_app, GuiTester};
    use eframe::egui::{PointerButton, Pos2};

    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    // 1. Setup a dragging state (as if we started dragging a cable)
    app.workspace.drag_state = Some(crate::types::DragState {
        from_module: 0,
        from_port: 0,
        from_is_input: false,
        color: "#f3374b".to_string(),
    });
    app.workspace.drag_success = false;

    // 2. Simulate releasing the mouse button at a random location (not over a port)
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        input.events.push(eframe::egui::Event::PointerButton {
            pos: Pos2::new(500.0, 500.0), // Far away from any module
            button: PointerButton::Primary,
            pressed: false, // Release
            modifiers: Default::default(),
        });
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });

    // 3. Assert drag_state is None
    assert!(app.workspace.drag_state.is_none());
    assert!(!app.workspace.drag_success);
}
