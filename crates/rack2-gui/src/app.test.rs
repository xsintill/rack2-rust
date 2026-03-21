use crate::test_utils::{create_test_app, GuiTester};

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
        engine.set_module_position(0, 0, 0, true); // 0,0
        engine.set_module_position(1, 0, 20, true); // 0,20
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
        engine.set_module_position(0, 0, 0, true);
        engine.set_module_position(1, 0, 20, true);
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
        engine.set_module_position(0, 0, 0, true);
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

#[test]
fn test_rack_brightness_visuals() {
    use eframe::egui::Color32;
    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    // Default brightness 1.0
    app.settings.rack_brightness = 1.0;

    tester.run_frame(&mut app, |ctx, app| {
        app.update_ui(ctx);
        // Verify visuals panel_fill is standard dark theme (not black)
        let visuals = ctx.style().visuals.clone();
        assert_ne!(visuals.panel_fill, Color32::from_rgb(0, 0, 0));
    });

    // Set brightness 0.0 (Pitch black)
    app.settings.rack_brightness = 0.0;

    tester.run_frame(&mut app, |ctx, app| {
        app.update_ui(ctx);
        let visuals = ctx.style().visuals.clone();
        assert_eq!(visuals.panel_fill, Color32::from_rgb(0, 0, 0));
    });

    // Set brightness 0.5
    app.settings.rack_brightness = 0.5;

    tester.run_frame(&mut app, |ctx, app| {
        app.update_ui(ctx);
        let visuals = ctx.style().visuals.clone();
        // It should be something dark but not black
        assert_ne!(visuals.panel_fill, Color32::from_rgb(0, 0, 0));
    });
}

#[test]
fn test_app_methods_coverage() {
    let mut app = create_test_app();

    // Test get_user_dir
    let _ = app.get_user_dir();

    // Test get_template_path
    let _ = app.get_template_path();

    // Test get_autosave_path
    let _ = app.get_autosave_path();

    // Test select_all / deselect_all
    app.engine.lock().unwrap().register_module(rack2_loader::create_module("SineOsc").unwrap());
    app.select_all();
    assert_eq!(app.selection_manager.selected_modules.len(), 1);
    app.deselect_all();
    assert!(app.selection_manager.selected_modules.is_empty());

    // Test copy_selection (empty)
    assert!(app.copy_selection().is_none());

    // Test copy_selection (with selection)
    app.select_all();
    let json = app.copy_selection();
    assert!(json.is_some());

    // Test paste_from_text
    if let Some(text) = json {
        app.paste_from_text(text, None);
        // Should have 2 modules now
        assert_eq!(app.engine.lock().unwrap().num_modules(), 2);
    }

    // Test duplicate_selection
    app.deselect_all();
    app.selection_manager.selected_modules.insert(0);
    app.duplicate_selection(false);
    // Should have 3 modules
    assert_eq!(app.engine.lock().unwrap().num_modules(), 3);

    // Test delete_selection
    app.deselect_all();
    app.selection_manager.selected_modules.insert(0);
    app.delete_selection();
    assert_eq!(app.engine.lock().unwrap().num_modules(), 2);

    // Test initialize_selection
    app.selection_manager.selected_modules.insert(0);
    app.initialize_selection();
    // (No visible change on generic module easily, but covers code)

    // Test randomize_selection
    app.randomize_selection();

    // Test disconnect_selection
    // Need cable
    {
        let mut engine = app.engine.lock().unwrap();
        // connect module 0 output to module 1 input
        // M0 output 0 -> M1 input 0
        // Need to ensure modules have ports. SineOsc has output.
        // Let's use Gain for input/output.
        engine.clear();
        engine.register_module(rack2_loader::create_module("Gain").unwrap());
        engine.register_module(rack2_loader::create_module("Gain").unwrap());
        engine.add_cable(0, 0, 1, 0, "".to_string());
    }
    app.select_all();
    app.disconnect_selection();
    assert!(app.engine.lock().unwrap().cables().is_empty());

    // Test bypass_selection
    app.select_all();
    app.bypass_selection();
    assert!(app.engine.lock().unwrap().is_bypassed(0));

    // Test clear_cables
    {
        let mut engine = app.engine.lock().unwrap();
        engine.add_cable(0, 0, 1, 0, "".to_string());
    }
    app.clear_cables();
    assert!(app.engine.lock().unwrap().cables().is_empty());

    // Test undo/redo via app methods
    app.push_undo_state("test");
    app.undo();
    app.redo();

    // Test load_patch (mock path)
    // This will likely fail to load but cover the delegation
    use std::path::PathBuf;
    app.load_patch(PathBuf::from("non_existent.vcv"));
    assert!(app.status_msg.contains("Failed"));

    // Test import_selection (mock path)
    app.import_selection(PathBuf::from("non_existent.vcv"));
    assert!(app.status_msg.contains("Failed"));

    // Test save_autosave
    // This requires project_manager to have valid paths or it might just return/log
    // Mock user dir
    let temp_dir = std::env::temp_dir().join("rack2_test_app_methods");
    std::fs::create_dir_all(&temp_dir).unwrap();
    app.project_manager.user_dir_override = Some(temp_dir.clone());
    app.save_autosave();
    assert!(temp_dir.join("autosave.rack").exists());

    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_app_load_success() {
    let mut app = create_test_app();

    // Create a dummy patch file
    let temp_dir = std::env::temp_dir().join("rack2_test_app_load");
    std::fs::create_dir_all(&temp_dir).unwrap();
    let patch_path = temp_dir.join("patch.vcv");

    // Simple patch content
    let content = r#"{
        "version": "2.0.0",
        "modules": [],
        "cables": []
    }"#;
    std::fs::write(&patch_path, content).unwrap();

    // Test load_patch
    app.load_patch(patch_path);
    assert!(!app.status_msg.contains("Failed"));

    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_ui_error_modal() {
    use crate::test_utils::{create_test_app, GuiTester};

    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    // Trigger error
    app.error_message = Some("Test Error Modal".to_string());
    app.error_open = true;

    // Run frame to render modal
    tester.run_frame(&mut app, |ctx, app| {
        app.update_ui(ctx);
    });

    // Close error manually (simulate button click effect)
    app.error_open = false;

    // Run frame again
    tester.run_frame(&mut app, |ctx, app| {
        app.update_ui(ctx);
    });
}

#[test]
fn test_help_window() {
    use crate::test_utils::{create_test_app, GuiTester};

    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    // Trigger help
    app.help_title = "Test Help".to_string();
    app.help_text = "Help content".to_string();
    app.help_open = true;

    // Run frame to render help
    tester.run_frame(&mut app, |ctx, app| {
        app.update_ui(ctx);
    });

    // Close help
    app.help_open = false;
    tester.run_frame(&mut app, |ctx, app| {
        app.update_ui(ctx);
    });
}

#[test]
fn test_autosave_timer() {
    use crate::test_utils::{create_test_app, GuiTester};

    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    // Set initial time
    app.project_manager.last_autosave = 0.0;

    // Run frame with time = 10.0 (no save)
    tester.run_frame(&mut app, |ctx, app| {
        let input = eframe::egui::RawInput { time: Some(10.0), ..Default::default() };
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });

    // Check not saved
    assert_eq!(app.project_manager.last_autosave, 0.0);

    // Run frame with time = 20.0 (save triggered)
    let temp_dir = std::env::temp_dir().join("rack2_test_autosave_timer");
    std::fs::create_dir_all(&temp_dir).unwrap();
    app.project_manager.user_dir_override = Some(temp_dir.clone());

    tester.run_frame(&mut app, |ctx, app| {
        let input = eframe::egui::RawInput { time: Some(20.0), ..Default::default() };
        ctx.begin_frame(input);
        app.update_ui(ctx);
    });

    // Check saved
    assert_eq!(app.project_manager.last_autosave, 20.0);
    assert!(temp_dir.join("autosave.rack").exists());

    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_zoom_interaction() {
    use crate::test_utils::{create_test_app, GuiTester};

    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    // Initial zoom
    assert_eq!(app.workspace.zoom, 1.0);

    // Simulate zoom in
    let mut input_in = eframe::egui::RawInput::default();
    input_in.events.push(eframe::egui::Event::Zoom(1.2));
    tester.run_frame_with_input(&mut app, input_in, |ctx, app| {
        app.update_ui(ctx);
    });

    // Should be zoomed in
    assert!(app.workspace.zoom > 1.0);
    let zoomed_val = app.workspace.zoom;

    // Simulate zoom out
    let mut input_out = eframe::egui::RawInput::default();
    input_out.events.push(eframe::egui::Event::Zoom(0.5));
    tester.run_frame_with_input(&mut app, input_out, |ctx, app| {
        app.update_ui(ctx);
    });

    assert!(app.workspace.zoom < zoomed_val);
}

#[test]
fn test_mouse_wheel_zoom_interaction() {
    use crate::test_utils::{create_test_app, GuiTester};

    let mut app = create_test_app();
    app.settings.mouse_wheel_zoom = true;
    let mut tester = GuiTester::new();

    // Initial zoom
    assert_eq!(app.workspace.zoom, 1.0);

    // Simulate regular scroll - should act as zoom
    tester.run_frame(&mut app, |ctx, app| {
        app.update_ui(ctx);
    }); // let egui process initial state

    tester.run_frame(&mut app, |ctx, app| {
        ctx.input_mut(|i| i.raw_scroll_delta.y = 100.0);
        app.update_ui(ctx);
    });

    // Zoom should have increased
    assert!(app.workspace.zoom > 1.0);
    let zoomed_val = app.workspace.zoom;

    // Simulate Ctrl+Scroll - Egui translates this to a Zoom event
    // When mouse_wheel_zoom is true, Zoom event should NOT zoom, but pan
    tester.run_frame(&mut app, |ctx, app| {
        ctx.input_mut(|i| i.events.push(eframe::egui::Event::Zoom(1.5)));
        app.update_ui(ctx);
    });

    // Zoom should remain unchanged
    assert_eq!(app.workspace.zoom, zoomed_val);
}

#[test]
fn test_prefer_dark_panels_persistence() {
    let settings =
        crate::settings_manager::AppSettings { prefer_dark_panels: true, ..Default::default() };
    let json = serde_json::to_string(&settings).unwrap();
    let loaded: crate::settings_manager::AppSettings = serde_json::from_str(&json).unwrap();
    assert!(loaded.prefer_dark_panels);
}
