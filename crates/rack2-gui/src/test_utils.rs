use crate::app::RackApp;
use crate::menu::show_menu_bar;
use crate::midi_manager::MidiManager;
use crate::project_manager::ProjectManager;
use crate::rack_workspace::RackWorkspace;
use crate::selection_manager::SelectionManager;
use crate::undo::UndoManager;
use eframe::egui::{self, Pos2, Rect, Shape, Vec2, ViewportId, ViewportInfo};
use eframe::epaint::ClippedShape;
use rack2_core::{graph::Graph, patch::Patch};
use rack2_engine::Engine;
use std::sync::{Arc, Mutex};

pub fn create_test_app() -> RackApp {
    let graph = Graph::default();
    let patch = Patch::default();
    let engine = Arc::new(Mutex::new(Engine::new(graph, patch)));

    RackApp {
        engine,
        _backend: None,
        status_msg: "Ready".to_string(),
        project_manager: ProjectManager::default(),
        app_name: "Test App".to_string(),
        version: "0.0.0".to_string(),
        midi_manager: MidiManager::default(),
        workspace: RackWorkspace::new(),
        error_message: None,
        error_open: false,
        settings: crate::settings_manager::AppSettings {
            recent_files: vec![],
            ui_scale: 1.0,
            frame_rate_limit: 60.0,
            ui_theme: "dark".to_string(),
            show_tooltips: true,
            cable_opacity: 0.5,
            cable_tension: 0.5,
            rack_brightness: 1.0,
            halo_brightness: 0.25,
            cable_colors: vec![
                "#f3374b".to_string(),
                "#ffb437".to_string(),
                "#00b56e".to_string(),
                "#3695ef".to_string(),
                "#8b4ade".to_string(),
            ],
            cable_labels: vec![],
            cable_auto_rotate: true,
            lock_cursor_while_dragging: true,
            knob_mode: crate::settings_manager::KnobMode::Linear,
            knob_scroll: false,
            knob_scroll_sensitivity: 1.0,
            lock_modules: false,
            smart_rearrange: true,
            prefer_dark_panels: false,
            mouse_wheel_zoom: false,
            next_cable_color_index: 0,
        },
        help_open: false,
        help_title: "".to_string(),
        help_text: "".to_string(),
        undo_manager: UndoManager::default(),
        selection_manager: SelectionManager::default(),
        scroll_to_selection: false,
    }
}

pub struct GuiTester {
    pub ctx: egui::Context,
    pub last_mouse_pos: Pos2,
    pub fullscreen: bool,
}

impl GuiTester {
    pub fn new() -> Self {
        Self { ctx: egui::Context::default(), last_mouse_pos: Pos2::default(), fullscreen: false }
    }

    pub fn run_frame_with_input<F>(
        &mut self,
        app: &mut RackApp,
        mut input: egui::RawInput,
        mut closure: F,
    ) -> egui::FullOutput
    where
        F: FnMut(&egui::Context, &mut RackApp),
    {
        input.focused = true;
        if input.screen_rect.is_none() {
            input.screen_rect = Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1024.0, 768.0)));
        }
        input.events.push(egui::Event::PointerMoved(self.last_mouse_pos));

        let viewport = ViewportInfo { fullscreen: Some(self.fullscreen), ..Default::default() };
        input.viewports.insert(ViewportId::ROOT, viewport);

        self.ctx.run(input, |ctx| {
            closure(ctx, app);
        })
    }

    pub fn run_frame<F>(&mut self, app: &mut RackApp, mut closure: F) -> egui::FullOutput
    where
        F: FnMut(&egui::Context, &mut RackApp),
    {
        let mut input = egui::RawInput {
            focused: true,
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1024.0, 768.0))),
            ..Default::default()
        };
        input.events.push(egui::Event::PointerMoved(self.last_mouse_pos));

        let viewport = ViewportInfo { fullscreen: Some(self.fullscreen), ..Default::default() };
        input.viewports.insert(ViewportId::ROOT, viewport);

        self.ctx.run(input, |ctx| {
            closure(ctx, app);
        })
    }

    pub fn find_text_rect(&self, shapes: &[ClippedShape], text_to_find: &str) -> Option<Rect> {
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

    pub fn exists(&mut self, app: &mut RackApp, label: &str) -> bool {
        let output = self.run_frame(app, |ctx, app| {
            show_menu_bar(ctx, app, Some(60.0));
        });
        self.find_text_rect(&output.shapes, label).is_some()
    }

    pub fn click(&mut self, app: &mut RackApp, label: &str) -> bool {
        let output = self.run_frame(app, |ctx, app| {
            show_menu_bar(ctx, app, Some(60.0));
        });

        if let Some(rect) = self.find_text_rect(&output.shapes, label) {
            let center = rect.center();
            self.last_mouse_pos = center;

            let mut input = egui::RawInput::default();
            input.events.push(egui::Event::PointerMoved(center));
            let viewport = ViewportInfo { fullscreen: Some(self.fullscreen), ..Default::default() };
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
}
