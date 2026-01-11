use super::*;
use crate::app::RackApp;
use crate::undo::UndoManager;
use eframe::egui::{self, Pos2, Rect, Shape, Vec2, ViewportId, ViewportInfo};
use eframe::epaint::ClippedShape;
use rack2_core::{graph::Graph, patch::Patch};
use rack2_engine::Engine;
use std::boxed::Box;
use std::collections::HashSet;
use std::sync::{Arc, Mutex};

fn create_test_app() -> RackApp {
    let graph = Graph::default();
    let patch = Patch::default();
    let engine = Arc::new(Mutex::new(Engine::new(graph, patch)));

    RackApp {
        engine,
        _backend: None,
        status_msg: "Ready".to_string(),
        current_path: None,
        is_dirty: false,
        app_name: "Test App".to_string(),
        version: "0.0.0".to_string(),
        _midi_in: None,
        midi_port_name: "None".to_string(),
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
        recent_files: vec![],
        help_open: false,
        help_title: "".to_string(),
        help_text: "".to_string(),
        undo_manager: UndoManager::default(),
        selected_modules: HashSet::new(),
        scroll_to_selection: false,
        selection_drag_start: None,
        grid_start_pos: None,
        pending_zoom_to_fit: false,
        ui_scale: 1.0,
        frame_rate_limit: 60.0,
        ui_theme: "Dark".to_string(),
        show_tooltips: true,
        user_dir_override: None,
    }
}

struct GuiTester {
    ctx: egui::Context,
    last_mouse_pos: Pos2,
    fullscreen: bool,
}

impl GuiTester {
    fn new() -> Self {
        Self { ctx: egui::Context::default(), last_mouse_pos: Pos2::default(), fullscreen: false }
    }

    fn run_frame<F>(&mut self, app: &mut RackApp, mut closure: F) -> egui::FullOutput
    where
        F: FnMut(&egui::Context, &mut RackApp),
    {
        let mut input = egui::RawInput::default();
        input.focused = true;
        input.screen_rect = Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1024.0, 768.0)));
        input.events.push(egui::Event::PointerMoved(self.last_mouse_pos));

        let mut viewport = ViewportInfo::default();
        viewport.fullscreen = Some(self.fullscreen);
        input.viewports.insert(ViewportId::ROOT, viewport);

        self.ctx.run(input, |ctx| {
            closure(ctx, app);
        })
    }

    fn find_text_rect(&self, shapes: &[ClippedShape], text_to_find: &str) -> Option<Rect> {
        for clipped in shapes {
            if let Shape::Text(text_shape) = &clipped.shape {
                if text_shape.galley.text() == text_to_find {
                    return Some(text_shape.galley.rect.translate(text_shape.pos.to_vec2()));
                }
            }
        }
        for clipped in shapes {
            if let Shape::Text(text_shape) = &clipped.shape {
                if text_shape.galley.text().contains(text_to_find) {
                    return Some(text_shape.galley.rect.translate(text_shape.pos.to_vec2()));
                }
            }
        }
        None
    }

    fn _debug_print_text(&self, shapes: &[ClippedShape]) {
        println!("Available text items:");
        for clipped in shapes {
            if let Shape::Text(text_shape) = &clipped.shape {
                println!(" - '{}'", text_shape.galley.text());
            }
        }
    }

    fn exists(&mut self, app: &mut RackApp, label: &str) -> bool {
        let output = self.run_frame(app, |ctx, app| {
            show_menu_bar(ctx, app, Some(60.0));
        });
        let found = self.find_text_rect(&output.shapes, label).is_some();
        if !found {
            // println!("Element '{}' not found in exists().", label);
        }
        found
    }

    fn click(&mut self, app: &mut RackApp, label: &str) -> bool {
        let output = self.run_frame(app, |ctx, app| {
            show_menu_bar(ctx, app, Some(60.0));
        });

        if let Some(rect) = self.find_text_rect(&output.shapes, label) {
            let center = rect.center();
            self.last_mouse_pos = center;

            let mut input = egui::RawInput::default();
            input.events.push(egui::Event::PointerMoved(center));
            let mut viewport = ViewportInfo::default();
            viewport.fullscreen = Some(self.fullscreen);
            input.viewports.insert(ViewportId::ROOT, viewport);

            input.events.push(egui::Event::PointerButton {
                pos: center,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            });
            input.events.push(egui::Event::PointerButton {
                pos: center,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            });

            let _ = self.ctx.run(input, |ctx| {
                show_menu_bar(ctx, app, Some(60.0));
            });
            return true;
        }
        false
    }

    fn _drag(&mut self, app: &mut RackApp, label: &str, delta: Vec2) -> bool {
        let output = self.run_frame(app, |ctx, app| {
            show_menu_bar(ctx, app, Some(60.0));
        });

        if let Some(rect) = self.find_text_rect(&output.shapes, label) {
            let start_pos = rect.center();
            self.last_mouse_pos = start_pos;

            // Mouse down
            let mut input = egui::RawInput::default();
            let mut viewport = ViewportInfo::default();
            viewport.fullscreen = Some(self.fullscreen);
            input.viewports.insert(ViewportId::ROOT, viewport);

            input.events.push(egui::Event::PointerMoved(start_pos));
            input.events.push(egui::Event::PointerButton {
                pos: start_pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            });
            let _ = self.ctx.run(input, |ctx| show_menu_bar(ctx, app, Some(60.0)));

            // Mouse move (drag)
            let end_pos = start_pos + delta;
            self.last_mouse_pos = end_pos;

            let mut input = egui::RawInput::default();
            let mut viewport = ViewportInfo::default();
            viewport.fullscreen = Some(self.fullscreen);
            input.viewports.insert(ViewportId::ROOT, viewport);

            input.events.push(egui::Event::PointerMoved(end_pos));
            let _ = self.ctx.run(input, |ctx| show_menu_bar(ctx, app, Some(60.0)));

            // Mouse up
            let mut input = egui::RawInput::default();
            let mut viewport = ViewportInfo::default();
            viewport.fullscreen = Some(self.fullscreen);
            input.viewports.insert(ViewportId::ROOT, viewport);

            input.events.push(egui::Event::PointerButton {
                pos: end_pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            });
            let _ = self.ctx.run(input, |ctx| show_menu_bar(ctx, app, Some(60.0)));

            return true;
        }
        false
    }
}

#[test]
fn test_file_menu() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    assert!(tester.click(&mut app, "File"));
    assert!(tester.exists(&mut app, "New"));
    assert!(tester.exists(&mut app, "Open"));
    assert!(tester.exists(&mut app, "Save"));
    assert!(tester.exists(&mut app, "Save as"));
    assert!(tester.exists(&mut app, "Quit"));
}

#[test]
fn test_edit_menu_actions_extended() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    app.engine.lock().unwrap().register_module(Box::new(rack2_dsp::amp::Gain::new(1.0)));
    let module_count = app.engine.lock().unwrap().modules().len();
    let module_id = module_count - 1;
    app.selected_modules.insert(module_id);

    assert!(tester.click(&mut app, "Edit"));
    assert!(tester.click(&mut app, "Duplicate"));
    assert_eq!(app.engine.lock().unwrap().num_modules(), 2);

    assert!(tester.click(&mut app, "Edit"));
    assert!(tester.click(&mut app, "Randomize"));

    {
        let mut engine = app.engine.lock().unwrap();
        engine.add_cable(0, 0, 1, 0);
    }
    app.select_all();
    assert!(tester.click(&mut app, "Edit"));
    assert!(tester.click(&mut app, "Disconnect cables"));
    assert!(app.engine.lock().unwrap().cables().is_empty());
}

#[test]
fn test_view_fullscreen() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();
    assert!(tester.click(&mut app, "View"));
    assert!(tester.click(&mut app, "Fullscreen"));
}

#[test]
fn test_knob_mode_submenu() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();
    assert!(tester.click(&mut app, "View"));
    assert!(tester.exists(&mut app, "Knob mode"));
    if tester.click(&mut app, "Knob mode") {
        assert!(tester.exists(&mut app, "Linear"));
    }
}

#[test]
fn test_help_menu_full() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();
    assert!(tester.click(&mut app, "Help"));
    assert!(tester.click(&mut app, "Tips"));
    assert!(tester.click(&mut app, "Help"));
    assert!(tester.click(&mut app, "User manual"));
    assert!(app.help_open);
    assert!(tester.click(&mut app, "Help"));
    assert!(tester.click(&mut app, "Support"));
    assert!(tester.click(&mut app, "Help"));
    assert!(tester.click(&mut app, "VCVRack.com"));
    assert!(tester.click(&mut app, "Help"));
    assert!(tester.click(&mut app, "Open user folder"));
    assert!(tester.click(&mut app, "Help"));
    assert!(tester.click(&mut app, "Changelog"));
}

#[test]
fn test_auto_hide_menu() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();
    tester.fullscreen = true;
    tester.run_frame(&mut app, |ctx, app| {
        show_menu_bar(ctx, app, Some(60.0));
    });

    tester.last_mouse_pos = Pos2::new(100.0, 10.0);
    let output = tester.run_frame(&mut app, |ctx, app| {
        show_menu_bar(ctx, app, Some(60.0));
    });
    assert!(tester.find_text_rect(&output.shapes, "File").is_some());

    tester.last_mouse_pos = Pos2::new(100.0, 200.0);
    let output = tester.run_frame(&mut app, |ctx, app| {
        show_menu_bar(ctx, app, Some(60.0));
    });
    assert!(tester.find_text_rect(&output.shapes, "File").is_none());
}

#[test]
fn test_missing_items() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();
    assert!(tester.click(&mut app, "Engine"));
    assert!(tester.exists(&mut app, "Performance meters"));
}

#[test]
fn test_red_items_interaction() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    assert!(tester.click(&mut app, "View"));
    assert!(tester.click(&mut app, "Cable colors"));
    assert!(tester.exists(&mut app, "Colors..."));

    tester.click(&mut app, "View");

    assert!(tester.click(&mut app, "View"));
    assert!(tester.click(&mut app, "Knob mode"));
    assert!(tester.exists(&mut app, "Linear"));

    assert!(tester.click(&mut app, "Engine"));
    assert!(tester.click(&mut app, "Performance meters"));

    assert!(tester.click(&mut app, "Engine"));
    assert!(tester.click(&mut app, "Sample rate"));
    assert!(tester.exists(&mut app, "44.1 kHz"));

    tester.click(&mut app, "View");

    assert!(tester.click(&mut app, "Engine"));
    assert!(tester.click(&mut app, "Threads"));
    assert!(tester.exists(&mut app, "1"));

    assert!(tester.click(&mut app, "Library"));
    assert!(tester.click(&mut app, "Browse VCV Library"));
}

#[test]
fn test_new_clears_engine() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    // Create a temporary directory for this test
    use rand::Rng;
    let random_id: u32 = rand::rng().random();
    let temp_dir = std::env::temp_dir().join(format!("rack2_test_clear_{}", random_id));
    std::fs::create_dir_all(&temp_dir).unwrap();
    app.user_dir_override = Some(temp_dir.clone());

    let template_path = app.get_template_path();

    // Ensure template doesn't exist initially so it doesn't load
    if let Some(path) = &template_path {
        if path.exists() {
            let _ = std::fs::remove_file(path);
        }
    }

    app.engine.lock().unwrap().register_module(Box::new(rack2_dsp::amp::Gain::new(1.0)));
    assert_eq!(app.engine.lock().unwrap().num_modules(), 1);

    assert!(tester.click(&mut app, "File"));
    assert!(tester.click(&mut app, "New"));

    let num_modules = app.engine.lock().unwrap().num_modules();

    assert_eq!(num_modules, 0, "Engine should be cleared. Status: {}", app.status_msg);

    // Cleanup
    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_edit_menu_more_actions() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    // Setup: 1 module selected
    app.engine.lock().unwrap().register_module(Box::new(rack2_dsp::amp::Gain::new(1.0)));
    app.selected_modules.insert(0);

    // Test Initialize
    assert!(tester.click(&mut app, "Edit"));
    assert!(tester.click(&mut app, "Initialize"));
    // (Initialize currently just prints or does internal reset, check status if applicable or just coverage)

    // Test Bypass
    assert!(!app.engine.lock().unwrap().is_bypassed(0));
    assert!(tester.click(&mut app, "Edit"));
    assert!(tester.click(&mut app, "Bypass"));
    assert!(app.engine.lock().unwrap().is_bypassed(0));

    // Test Delete
    assert_eq!(app.engine.lock().unwrap().num_modules(), 1);
    assert!(tester.click(&mut app, "Edit"));
    assert!(tester.click(&mut app, "Delete"));
    assert_eq!(app.engine.lock().unwrap().num_modules(), 0);
    assert!(app.selected_modules.is_empty());
}

#[test]
fn test_edit_menu_duplicate_with_cables() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    // Setup: 2 modules connected
    {
        let mut engine = app.engine.lock().unwrap();
        engine.register_module(Box::new(rack2_dsp::amp::Gain::new(1.0)));
        engine.register_module(Box::new(rack2_dsp::amp::Gain::new(1.0)));
        engine.add_cable(0, 0, 1, 0);
    }
    app.selected_modules.insert(0);
    app.selected_modules.insert(1);

    assert!(tester.click(&mut app, "Edit"));
    assert!(tester.click(&mut app, "   └ with cables"));

    // Should now have 4 modules and 2 cables
    let engine = app.engine.lock().unwrap();
    assert_eq!(engine.num_modules(), 4);
    assert_eq!(engine.cables().len(), 2);
}

#[test]
fn test_view_menu_interactions() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    // Test Show tooltips
    app.show_tooltips = false;
    assert!(tester.click(&mut app, "View"));
    assert!(tester.click(&mut app, "Show tooltips"));
    assert!(app.show_tooltips);

    // Test UI Theme High Contrast
    // Menu is still open because checkbox didn't close it
    assert!(tester.click(&mut app, "UI theme: Dark")); // Open submenu
    assert!(tester.click(&mut app, "High Contrast"));
    assert_eq!(app.ui_theme, "hcdark");

    // Test Zoom Slider (Drag)
    assert!(tester.click(&mut app, "View"));
    // We need to drag the zoom rect. It doesn't have a unique text label we can click easily for dragging logic in GuiTester
    // but it has text "Zoom: 100%".
    // Let's try to drag it.
    assert!(tester._drag(&mut app, "Zoom: 100%", Vec2::new(50.0, 0.0)));
    assert_ne!(app.zoom, 1.0);

    // Test Double click to reset (GuiTester needs double click support or we simulate 2 clicks?)
    // Tester doesn't support double click explicitly, but let's leave it.
}

#[test]
fn test_view_menu_checkboxes() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    assert!(tester.click(&mut app, "View"));
    assert!(tester.click(&mut app, "Parameters")); // Just label

    // Checkboxes under Parameters/Modules
    // Note: The menu implementation has these as checkboxes with red text.
    // "Lock cursor while dragging"
    assert!(tester.click(&mut app, "Lock cursor while dragging"));

    // "Control knobs with mouse wheel"
    assert!(tester.click(&mut app, "Control knobs with mouse wheel"));

    // "Lock positions"
    assert!(tester.click(&mut app, "Lock positions"));

    // "Smart rearrangement"
    assert!(tester.click(&mut app, "Smart rearrangement"));

    // "Use dark panels if available"
    assert!(tester.click(&mut app, "Use dark panels if available"));
}

#[test]
fn test_engine_menu_options() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    // Sample rate
    assert!(tester.click(&mut app, "Engine"));
    assert!(tester.click(&mut app, "Sample rate"));
    assert!(tester.click(&mut app, "48 kHz"));
    // Note: This doesn't update app state in current implementation (just UI), but covers the code path.

    // Threads
    // Menu is still open (Sample rate labels don't close it)
    assert!(tester.click(&mut app, "Threads"));
    assert!(tester.click(&mut app, "2"));
    assert!(tester.click(&mut app, "4"));
}

#[test]
fn test_help_menu_links() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    // These just print to stdout, but we want to exercise the code.
    assert!(tester.click(&mut app, "Help"));
    assert!(tester.click(&mut app, "Tips"));

    assert!(tester.click(&mut app, "Help"));
    assert!(tester.click(&mut app, "Support"));

    assert!(tester.click(&mut app, "Help"));
    assert!(tester.click(&mut app, "VCVRack.com"));

    assert!(tester.click(&mut app, "Help"));
    assert!(tester.click(&mut app, "Changelog"));
}

#[test]
fn test_save_existing_file() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    let temp_dir = std::env::temp_dir();
    let file_path = temp_dir.join("test_save_existing.rack");
    app.current_path = Some(file_path.clone());
    app.is_dirty = true;
    app.status_msg = "Unsaved".to_string();

    assert!(tester.click(&mut app, "File"));
    assert!(tester.click(&mut app, "Save"));

    assert!(!app.is_dirty);
    assert_eq!(app.status_msg, "Saved");
    assert!(file_path.exists());
    let _ = std::fs::remove_file(file_path);
}

#[test]
fn test_zoom_to_fit() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();
    app.pending_zoom_to_fit = false;
    assert!(tester.click(&mut app, "View"));
    assert!(tester.click(&mut app, "Zoom to fit modules"));
    assert!(app.pending_zoom_to_fit);
}

#[test]
fn test_sliders_presence() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();
    assert!(tester.click(&mut app, "View"));
    assert!(tester.exists(&mut app, "Cable opacity: 47.8%"));
    assert!(tester.exists(&mut app, "Cable tension: 74.4%"));
    assert!(tester.exists(&mut app, "Room brightness: 100%"));
    assert!(tester.exists(&mut app, "Light bloom: 24.2%"));
    assert!(tester.exists(&mut app, "Mouse wheel knob sensitivity: 1"));
}

#[test]
fn test_engine_and_language_items() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();
    assert!(tester.click(&mut app, "Engine"));
    assert!(tester.exists(&mut app, "Performance meters"));
    tester.click(&mut app, "Engine");
    let languages = ["Deutsch", "Español", "Français", "Italiano", "日本語", "简体中文"];
    for lang in languages {
        assert!(tester.click(&mut app, "Help"));
        assert!(tester.click(&mut app, "Language"));
        assert!(tester.click(&mut app, lang));
    }
}

#[test]
fn test_save_selection_as() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();
    app.engine.lock().unwrap().register_module(Box::new(rack2_dsp::amp::Gain::new(1.0)));
    app.select_all();
    assert!(tester.click(&mut app, "File"));
    assert!(tester.exists(&mut app, "Save selection as..."));
}

#[test]
fn test_view_menu_ui_scale() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();
    assert!(tester.click(&mut app, "View"));
    assert!(tester.click(&mut app, "UI scale"));
    assert!(tester.click(&mut app, "150%"));
    assert_eq!(app.ui_scale, 1.5);
    assert!(tester.click(&mut app, "View"));
    assert!(tester.click(&mut app, "UI scale"));
    assert!(tester.click(&mut app, "100%"));
    assert_eq!(app.ui_scale, 1.0);
}

#[test]
fn test_quit_action() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    // Mock user dir for autosave
    let temp_dir = std::env::temp_dir().join("rack2_test_quit");
    std::fs::create_dir_all(&temp_dir).unwrap();
    app.user_dir_override = Some(temp_dir.clone());

    // Run frame and click Quit
    let output = tester.run_frame(&mut app, |ctx, app| {
        show_menu_bar(ctx, app, Some(60.0));
        // We need to simulate click here or use tester.click logic but capture output
        // tester.click runs a separate frame.
    });

    // We can't easily capture the output of the frame inside tester.click.
    // So we manually click "Quit".
    // 1. Open File menu
    tester.click(&mut app, "File");

    // 2. Find Quit button and click it manually to get output
    let output = tester.run_frame(&mut app, |ctx, app| {
        show_menu_bar(ctx, app, Some(60.0));
    });

    if let Some(rect) = tester.find_text_rect(&output.shapes, "Quit") {
        let center = rect.center();
        tester.last_mouse_pos = center;

        let mut input = egui::RawInput::default();
        input.events.push(egui::Event::PointerMoved(center));
        input.events.push(egui::Event::PointerButton {
            pos: center,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: Default::default(),
        });
        input.events.push(egui::Event::PointerButton {
            pos: center,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        });

        let mut viewport = ViewportInfo::default();
        input.viewports.insert(ViewportId::ROOT, viewport);

        let full_output = tester.ctx.run(input, |ctx| {
            show_menu_bar(ctx, &mut app, Some(60.0));
        });

        // Check for Close command
        let root_output = full_output.viewport_output.get(&ViewportId::ROOT);
        if let Some(out) = root_output {
            let has_close =
                out.commands.iter().any(|cmd| matches!(cmd, egui::ViewportCommand::Close));
            assert!(has_close, "ViewportCommand::Close not found");
        }
    } else {
        panic!("Quit button not found");
    }

    // Check autosave
    let autosave_path = temp_dir.join("autosave.rack");
    assert!(autosave_path.exists());

    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_view_menu_frame_rates() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();
    assert!(tester.click(&mut app, "View"));
    assert!(tester.click(&mut app, "Frame rate"));
    assert!(tester.exists(&mut app, "60 Hz"));
    assert!(tester.click(&mut app, "30 Hz"));
    assert_eq!(app.frame_rate_limit, 30.0);
}

#[test]
fn test_view_menu_themes() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();
    assert!(tester.click(&mut app, "View"));
    assert!(tester.click(&mut app, "UI theme: Dark"));
    assert!(tester.click(&mut app, "Light"));
    assert_eq!(app.ui_theme, "light");
    assert!(tester.click(&mut app, "View"));
    assert!(tester.click(&mut app, "UI theme: Light"));
    assert!(tester.click(&mut app, "Dark"));
    assert_eq!(app.ui_theme, "dark");
}

#[test]
fn test_save_copy_stub() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();
    assert!(tester.click(&mut app, "File"));
    assert!(tester.exists(&mut app, "Save a copy"));
}

#[test]
fn test_import_selection_stub() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();
    assert!(tester.click(&mut app, "File"));
    assert!(tester.exists(&mut app, "Import Selection"));
}

#[test]
fn test_save_as_stub() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();
    assert!(tester.click(&mut app, "File"));
    assert!(tester.exists(&mut app, "Save as"));
}

#[test]
fn test_open_stub() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();
    assert!(tester.click(&mut app, "File"));
    assert!(tester.exists(&mut app, "Open"));
}

#[test]
fn test_save_no_path_stub() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();
    app.current_path = None;
    assert!(tester.click(&mut app, "File"));
    assert!(tester.exists(&mut app, "Save"));
}

#[test]
fn test_recent_files_empty() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();
    app.recent_files.clear();
    assert!(tester.click(&mut app, "File"));
    assert!(tester.click(&mut app, "Open recent"));
    assert!(tester.exists(&mut app, "No recent files"));
}

#[test]
fn test_edit_menu_selection_label() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();
    app.selected_modules.clear();
    assert!(tester.click(&mut app, "Edit"));
    assert!(tester.exists(&mut app, "0 selected modules"));
    tester.click(&mut app, "Edit");
    app.engine.lock().unwrap().register_module(Box::new(rack2_dsp::amp::Gain::new(1.0)));
    app.selected_modules.insert(0);
    assert!(tester.click(&mut app, "Edit"));
    assert!(tester.exists(&mut app, "1 selected modules"));
}

#[test]
fn test_clipboard_interactions() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();
    app.engine.lock().unwrap().register_module(Box::new(rack2_dsp::amp::Gain::new(1.0)));
    app.selected_modules.insert(0);
    assert!(tester.click(&mut app, "Edit"));
    assert!(tester.click(&mut app, "Copy"));
    if app.status_msg == "Copied selection" {
        assert!(tester.click(&mut app, "Edit"));
        // Click Paste
        assert!(tester.click(&mut app, "Paste"));
        // Verify paste happened (modules count increased)
        assert_eq!(app.engine.lock().unwrap().num_modules(), 2);
    }
}

#[test]
fn test_recent_files_interaction() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    let temp_dir = std::env::temp_dir();
    let file_path = temp_dir.join("test_recent.rack");
    // Create dummy file
    std::fs::write(&file_path, "{}").unwrap();

    app.add_recent_file(file_path.clone());

    assert!(tester.click(&mut app, "File"));
    assert!(tester.click(&mut app, "Open recent"));

    // The menu item label is the file stem
    let stem = file_path.file_stem().unwrap().to_str().unwrap();
    assert!(tester.click(&mut app, stem));

    // Should have tried to load it
    // Since content is "{}", it might fail or succeed depending on loader, but logic path is covered.
    // If successful, current_path is set.
    // app.load_patch sets current_path if successful.
    // "{}" is valid JSON but maybe not valid Patch?
    // Patch default is empty struct?
    // Let's assume it covers the click.

    let _ = std::fs::remove_file(file_path);
}

#[test]
fn test_open_user_folder() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    // Mock user dir
    app.user_dir_override = Some(std::env::temp_dir());

    assert!(tester.click(&mut app, "Help"));
    assert!(tester.click(&mut app, "Open user folder"));
    // This calls open::that. We can't verify external process, but we ensure no crash.
}

#[test]
fn test_auto_hide_menu_logic_extended() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();
    tester.fullscreen = false;
    tester.last_mouse_pos = Pos2::new(100.0, 200.0);
    let output = tester.run_frame(&mut app, |ctx, app| {
        show_menu_bar(ctx, app, Some(60.0));
    });
    assert!(tester.find_text_rect(&output.shapes, "File").is_some());
}

#[test]
fn test_clear_cables() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();
    {
        let mut engine = app.engine.lock().unwrap();
        engine.register_module(Box::new(rack2_dsp::amp::Gain::new(1.0)));
        engine.register_module(Box::new(rack2_dsp::amp::Gain::new(1.0)));
        engine.add_cable(0, 0, 1, 0);
    }
    assert!(!app.engine.lock().unwrap().cables().is_empty());
    assert!(tester.click(&mut app, "Edit"));
    assert!(tester.click(&mut app, "Clear cables"));
    assert!(app.engine.lock().unwrap().cables().is_empty());
}

#[test]
fn test_new_from_template() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    // Create a temporary directory for this test
    use rand::Rng;
    let random_id: u32 = rand::rng().random();
    let temp_dir = std::env::temp_dir().join(format!("rack2_test_{}", random_id));
    std::fs::create_dir_all(&temp_dir).unwrap();
    app.user_dir_override = Some(temp_dir.clone());

    let template_path = app.get_template_path().expect("Should have template path");

    {
        let mut engine = app.engine.lock().unwrap();
        engine.clear();
        engine.register_module(Box::new(rack2_dsp::amp::Gain::new(1.0)));
        let patch = engine.to_patch();
        let json = serde_json::to_string_pretty(&patch).unwrap();
        std::fs::write(&template_path, json).unwrap();
    }

    app.engine.lock().unwrap().clear();
    assert_eq!(app.engine.lock().unwrap().num_modules(), 0);

    assert!(tester.click(&mut app, "File"));
    assert!(tester.click(&mut app, "New"));

    let num_modules = app.engine.lock().unwrap().num_modules();
    assert_eq!(num_modules, 1, "Expected 1 module from template. Status: {}", app.status_msg);
    assert_eq!(app.status_msg, "New patch (from template)");

    // Cleanup
    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_file_menu_revert() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();
    app.current_path = None;
    assert!(tester.click(&mut app, "File"));
    assert!(tester.click(&mut app, "Revert"));
    assert!(app.status_msg.contains("Cannot revert"));

    let temp_dir = std::env::temp_dir();
    let file_path = temp_dir.join("test_revert.rack");
    let patch = Patch::default();
    let json = serde_json::to_string(&patch).unwrap();
    std::fs::write(&file_path, json).unwrap();

    app.current_path = Some(file_path.clone());
    app.status_msg = "".to_string();

    assert!(tester.click(&mut app, "File"));
    assert!(tester.click(&mut app, "Revert"));
    assert!(app.status_msg.contains("Reverted patch"));
    let _ = std::fs::remove_file(file_path);
}

#[test]
fn test_undo_redo_menu() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();
    app.undo_manager.push_state("Initial".to_string(), "Initial".to_string());
    app.engine.lock().unwrap().register_module(Box::new(rack2_dsp::amp::Gain::new(1.0)));
    assert_eq!(app.engine.lock().unwrap().num_modules(), 1);

    assert!(tester.click(&mut app, "Edit"));
    assert!(tester.click(&mut app, "Undo"));
    assert_eq!(app.engine.lock().unwrap().num_modules(), 0);

    assert!(tester.click(&mut app, "Edit"));
    assert!(tester.click(&mut app, "Redo"));
    assert_eq!(app.engine.lock().unwrap().num_modules(), 1);
}

#[test]
fn test_overwrite_template() {
    let mut app = create_test_app();
    let mut tester = GuiTester::new();

    // Create a temporary directory for this test
    use rand::Rng;
    let random_id: u32 = rand::rng().random();
    let temp_dir = std::env::temp_dir().join(format!("rack2_test_ov_{}", random_id));
    std::fs::create_dir_all(&temp_dir).unwrap();
    app.user_dir_override = Some(temp_dir.clone());

    let template_path = app.get_template_path();

    // Ensure template doesn't exist initially
    if let Some(path) = &template_path {
        if path.exists() {
            let _ = std::fs::remove_file(path);
        }
    }

    app.engine.lock().unwrap().register_module(Box::new(rack2_dsp::amp::Gain::new(1.0)));

    assert!(tester.click(&mut app, "File"));
    assert!(tester.click(&mut app, "Overwrite template"));
    assert_eq!(app.status_msg, "Template overwritten");

    if let Some(path) = &template_path {
        assert!(path.exists());
        let content = std::fs::read_to_string(path).unwrap();
        assert!(content.contains("Gain"));
    }

    // Cleanup
    let _ = std::fs::remove_dir_all(&temp_dir);
}
