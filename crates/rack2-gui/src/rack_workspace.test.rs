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
