use crate::test_utils::{create_test_app, GuiTester};
use eframe::egui::Pos2;

#[test]
fn test_shift_click_selection() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    // Add 2 modules
    {
        let mut engine = app.engine.lock().unwrap();
        engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
        engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
        // Positions
        engine.set_module_position(0, 0, 0); // 0,0
        engine.set_module_position(1, 0, 20); // 0,20
    }

    // Warmup frame to get grid position
    tester.run_frame(&mut app, |ctx, app| {
        app.update_ui(ctx);
    });
    let grid_pos = app.workspace.grid_start_pos.expect("Grid start pos should be set");

    // 1. Click M0 (no shift)
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        let pos = grid_pos + eframe::egui::vec2(10.0, 10.0); // Inside M0 header
        input.events.push(eframe::egui::Event::PointerButton {
            pos,
            button: eframe::egui::PointerButton::Primary,
            pressed: true,
            modifiers: Default::default(),
        });
        input.events.push(eframe::egui::Event::PointerButton {
            pos,
            button: eframe::egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        });
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });
    assert!(app.selection_manager.selected_modules.contains(&0));
    assert_eq!(app.selection_manager.selected_modules.len(), 1);

    // 2. Shift+Click M1
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        // M1 is at 20 HP. HP_WIDTH is 15.0. So 300px offset.
        let pos = grid_pos + eframe::egui::vec2(310.0, 10.0); 
        input.modifiers.shift = true;
        input.events.push(eframe::egui::Event::PointerButton {
            pos,
            button: eframe::egui::PointerButton::Primary,
            pressed: true,
            modifiers: input.modifiers,
        });
        input.events.push(eframe::egui::Event::PointerButton {
            pos,
            button: eframe::egui::PointerButton::Primary,
            pressed: false,
            modifiers: input.modifiers,
        });
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });
    assert!(app.selection_manager.selected_modules.contains(&0));
    assert!(app.selection_manager.selected_modules.contains(&1));
    assert_eq!(app.selection_manager.selected_modules.len(), 2);

    // 3. Shift+Click M0 (Deselect)
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        let pos = grid_pos + eframe::egui::vec2(10.0, 10.0);
        input.modifiers.shift = true;
        input.events.push(eframe::egui::Event::PointerButton {
            pos,
            button: eframe::egui::PointerButton::Primary,
            pressed: true,
            modifiers: input.modifiers,
        });
        input.events.push(eframe::egui::Event::PointerButton {
            pos,
            button: eframe::egui::PointerButton::Primary,
            pressed: false,
            modifiers: input.modifiers,
        });
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });
    assert!(!app.selection_manager.selected_modules.contains(&0));
    assert!(app.selection_manager.selected_modules.contains(&1));

    // 4. Click M0 (Exclusive)
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        let pos = grid_pos + eframe::egui::vec2(10.0, 10.0);
        input.events.push(eframe::egui::Event::PointerButton {
            pos,
            button: eframe::egui::PointerButton::Primary,
            pressed: true,
            modifiers: Default::default(),
        });
        input.events.push(eframe::egui::Event::PointerButton {
            pos,
            button: eframe::egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        });
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });
    assert!(app.selection_manager.selected_modules.contains(&0));
    assert!(!app.selection_manager.selected_modules.contains(&1));
}

#[test]
fn test_box_selection_additive() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    // Add 2 modules
    {
        let mut engine = app.engine.lock().unwrap();
        engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
        engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
        engine.set_module_position(0, 0, 0);
        engine.set_module_position(1, 0, 20);
    }

    // Warmup
    tester.run_frame(&mut app, |ctx, app| {
        app.update_ui(ctx);
    });
    let grid_pos = app.workspace.grid_start_pos.expect("Grid start pos");

    // Select M0
    app.selection_manager.selected_modules.insert(0);

    // Shift+Drag over M1

    // Frame 1: Start Drag
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        input.modifiers.shift = true;
        input.modifiers.ctrl = true; // Disable scroll
        let start = grid_pos + eframe::egui::vec2(800.0, 600.0);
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

    // Frame 2: Move to cover M1
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        input.modifiers.shift = true;
        input.modifiers.ctrl = true;
        // M1 is at grid_pos + 300. We need to cover it.
        // grid_pos + 210 might not cover it if grid_pos is large?
        // Wait, M1 is at grid_pos + (300, 0).
        // If we drag from (800, 600) to (210, 10) relative to grid_pos.
        // Rect x: [grid+210, grid+800].
        // Module x: grid+300.
        // It is inside.
        let end = grid_pos + eframe::egui::vec2(210.0, 10.0);
        input.events.push(eframe::egui::Event::PointerMoved(end));
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });

    // Should be selected during drag
    assert!(app.selection_manager.selected_modules.contains(&0)); // From before
    assert!(app.selection_manager.selected_modules.contains(&1)); // New
}

#[test]
fn test_box_selection_touch() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    {
        let mut engine = app.engine.lock().unwrap();
        engine.register_module(rack2_loader::create_module("SineOsc").unwrap());
        engine.set_module_position(0, 0, 0);
    }

    // Warmup
    tester.run_frame(&mut app, |ctx, app| {
        app.update_ui(ctx);
    });
    let grid_pos = app.workspace.grid_start_pos.expect("Grid start pos");

    // Frame 1: Start Drag outside
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        input.modifiers.ctrl = true;
        let start = grid_pos - eframe::egui::vec2(10.0, 10.0);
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

    // Frame 2: Move to touch corner
    tester.run_frame(&mut app, |ctx, app| {
        let mut input = eframe::egui::RawInput::default();
        input.modifiers.ctrl = true;
        // Touch the module at (5,5) relative to grid start
        let end = grid_pos + eframe::egui::vec2(5.0, 5.0);
        input.events.push(eframe::egui::Event::PointerMoved(end));
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });

    assert!(app.selection_manager.selected_modules.contains(&0));
}
