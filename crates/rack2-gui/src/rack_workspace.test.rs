#[test]
fn test_workspace_selection_modifier() {
    use crate::test_utils::{create_test_app, GuiTester};
    use eframe::egui::Pos2;
    use std::collections::HashSet;

    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    {
        let mut engine = app.engine.lock().unwrap();
        engine.register_module(rack2_loader::create_module("Gain").unwrap());
        engine.set_module_position(0, 0, 0);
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
        engine.set_module_position(0, 0, 0);

        engine.register_module(rack2_loader::create_module("Gain").unwrap());
        engine.set_module_position(1, 10, 0);

        // Add cable between them
        // Gain module: input (0, true, 0), output (0, false, 0)
        // Connect output of 0 to input of 1
        engine.add_cable(0, 0, 1, 0);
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
