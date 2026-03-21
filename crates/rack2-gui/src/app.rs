use crate::menu::show_menu_bar;
use crate::midi_manager::MidiManager;
use crate::project_manager::ProjectManager;
use crate::rack_workspace::RackWorkspace;
use crate::selection_manager::SelectionManager;
use crate::settings_manager::AppSettings;
use crate::shortcuts::handle_global_shortcuts;
use crate::undo::UndoManager;
use eframe::egui::{self, Color32};
use rack2_audio::{realtime::CpalBackend, AudioBackend};
use rack2_core::{graph::Graph, patch::Patch};
use rack2_engine::Engine;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

pub struct RackApp {
    pub engine: Arc<Mutex<Engine>>,
    pub _backend: Option<CpalBackend>,
    pub status_msg: String,
    pub project_manager: ProjectManager,
    pub app_name: String,
    pub version: String,
    pub midi_manager: MidiManager,
    pub workspace: RackWorkspace,
    pub error_message: Option<String>,
    pub error_open: bool,
    pub settings: AppSettings,
    pub help_open: bool,
    pub help_title: String,
    pub help_text: String,
    pub undo_manager: UndoManager,
    pub selection_manager: SelectionManager,
    #[allow(dead_code)]
    pub scroll_to_selection: bool,
}

impl RackApp {
    pub fn get_user_dir(&self) -> Option<PathBuf> {
        self.project_manager.get_user_dir()
    }

    pub fn get_template_path(&self) -> Option<PathBuf> {
        self.project_manager.get_template_path()
    }

    #[allow(dead_code)]
    pub fn get_autosave_path(&self) -> Option<PathBuf> {
        self.project_manager.get_autosave_path()
    }

    pub fn load_patch(&mut self, path: PathBuf) {
        let mut engine = self.engine.lock().unwrap();
        match self.project_manager.load_patch(path, &mut engine, &mut self.settings) {
            Ok(msg) => self.status_msg = msg,
            Err(msg) => self.status_msg = msg,
        }
    }

    pub fn import_selection(&mut self, path: PathBuf) {
        let mut engine = self.engine.lock().unwrap();
        match self.project_manager.import_selection(path, &mut engine) {
            Ok(msg) => self.status_msg = msg,
            Err(msg) => self.status_msg = msg,
        }
    }

    pub fn save_autosave(&self) {
        let engine = self.engine.lock().unwrap();
        self.project_manager.save_autosave(&engine);
    }

    #[allow(dead_code)]
    pub fn new(cc: &eframe::CreationContext) -> Self {
        // Initialize Engine
        let graph = Graph::default();
        let patch = Patch::default();
        let mut engine = Engine::new(graph, patch);

        // Load settings
        let settings = AppSettings::load();

        // Apply UI scale
        if settings.ui_scale > 0.0 {
            cc.egui_ctx.set_pixels_per_point(settings.ui_scale);
        }

        // Apply UI theme
        AppSettings::apply_theme(&cc.egui_ctx, &settings.ui_theme);

        let mut project_manager = ProjectManager::new();
        let status_msg = project_manager.load_startup_state(&mut engine, &settings);

        let engine = Arc::new(Mutex::new(engine));
        let mut backend = CpalBackend::new(engine.clone());

        match backend.start() {
            Ok(_) => println!("Audio started"),
            Err(e) => eprintln!("Audio error: {}", e),
        }

        Self {
            engine,
            _backend: Some(backend),
            status_msg,
            project_manager,
            app_name: "Rack2 Rust".to_string(),
            version: "0.1.0".to_string(),
            midi_manager: MidiManager::new(),
            workspace: RackWorkspace::new(),
            error_message: None,
            error_open: false,
            settings,
            help_open: false,
            help_title: String::new(),
            help_text: String::new(),
            undo_manager: UndoManager::default(),
            selection_manager: SelectionManager::default(),
            scroll_to_selection: false,
        }
    }

    pub fn copy_selection(&self) -> Option<String> {
        let engine = self.engine.lock().unwrap();
        self.selection_manager.copy_selection(&engine)
    }

    pub fn paste_from_text(&mut self, text: String, target_pos: Option<(usize, usize)>) {
        let mut engine = self.engine.lock().unwrap();
        self.status_msg = self.selection_manager.paste_from_text(
            text,
            target_pos,
            &mut engine,
            &mut self.project_manager,
            &mut self.undo_manager,
        );
    }

    pub fn duplicate_selection(&mut self, with_cables: bool) {
        let mut engine = self.engine.lock().unwrap();
        self.status_msg = self.selection_manager.duplicate_selection(
            with_cables,
            &mut engine,
            &mut self.project_manager,
            &mut self.undo_manager,
        );
    }

    pub fn select_all(&mut self) {
        let engine = self.engine.lock().unwrap();
        self.selection_manager.select_all(&engine);
    }

    #[allow(dead_code)]
    pub fn push_undo_state(&mut self, action_name: &str) {
        let engine = self.engine.lock().unwrap();
        let patch = engine.to_patch();
        drop(engine);
        if let Ok(json) = serde_json::to_string(&patch) {
            self.undo_manager.push_state(json, action_name.to_string());
        }
    }

    pub fn undo(&mut self) {
        let engine_arc = self.engine.clone();
        let mut engine = engine_arc.lock().unwrap();
        let current_patch = engine.to_patch();
        if let Ok(current_json) = serde_json::to_string(&current_patch) {
            if let Some((prev_json, action)) = self.undo_manager.undo(current_json) {
                engine.clear();
                if rack2_loader::load_from_json(&prev_json, &mut engine).is_ok() {
                    self.status_msg = format!("Undo: {}", action);
                    self.project_manager.is_dirty = true;
                } else {
                    self.status_msg = "Undo failed to load state".to_string();
                }
            } else {
                self.status_msg = "Nothing to undo".to_string();
            }
        }
    }

    pub fn redo(&mut self) {
        let engine_arc = self.engine.clone();
        let mut engine = engine_arc.lock().unwrap();
        let current_patch = engine.to_patch();
        if let Ok(current_json) = serde_json::to_string(&current_patch) {
            if let Some((next_json, action)) = self.undo_manager.redo(current_json) {
                engine.clear();
                if rack2_loader::load_from_json(&next_json, &mut engine).is_ok() {
                    self.status_msg = format!("Redo: {}", action);
                    self.project_manager.is_dirty = true;
                } else {
                    self.status_msg = "Redo failed to load state".to_string();
                }
            } else {
                self.status_msg = "Nothing to redo".to_string();
            }
        }
    }

    pub fn delete_selection(&mut self) {
        let mut engine = self.engine.lock().unwrap();
        self.status_msg = self.selection_manager.delete_selection(
            &mut engine,
            &mut self.project_manager,
            &mut self.undo_manager,
            self.settings.smart_rearrange,
        );
    }

    pub fn initialize_selection(&mut self) {
        let mut engine = self.engine.lock().unwrap();
        self.status_msg = self.selection_manager.initialize_selection(
            &mut engine,
            &mut self.project_manager,
            &mut self.undo_manager,
        );
    }

    pub fn randomize_selection(&mut self) {
        let mut engine = self.engine.lock().unwrap();
        self.status_msg = self.selection_manager.randomize_selection(
            &mut engine,
            &mut self.project_manager,
            &mut self.undo_manager,
        );
    }

    pub fn clear_cables(&mut self) {
        let engine_arc = self.engine.clone();
        let mut engine = engine_arc.lock().unwrap();
        if engine.cables().is_empty() {
            return;
        }

        // Push undo state
        let patch = engine.to_patch();
        if let Ok(json) = serde_json::to_string(&patch) {
            self.undo_manager.push_state(json, "clear cables".to_string());
        }

        engine.clear_cables();
        self.project_manager.is_dirty = true;
        self.status_msg = "Cleared cables".to_string();
    }

    pub fn disconnect_selection(&mut self) {
        let mut engine = self.engine.lock().unwrap();
        self.status_msg = self.selection_manager.disconnect_selection(
            &mut engine,
            &mut self.project_manager,
            &mut self.undo_manager,
        );
    }

    pub fn bypass_selection(&mut self) {
        let mut engine = self.engine.lock().unwrap();
        self.status_msg = self.selection_manager.bypass_selection(
            &mut engine,
            &mut self.project_manager,
            &mut self.undo_manager,
        );
    }

    pub fn deselect_all(&mut self) {
        self.selection_manager.deselect_all();
    }
}

impl eframe::App for RackApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.update_ui(ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.settings.save(self.project_manager.user_dir_override.as_ref());
    }
}

impl RackApp {
    pub fn update_ui(&mut self, ctx: &egui::Context) {
        // Handle global shortcuts
        // Undo
        handle_global_shortcuts(ctx, self);

        // Deselect (Esc) - Handled below in ScrollArea logic but useful global fallback?
        // Actually Esc is used for cancelling drag. Let's keep it local.

        // Autosave every 15 seconds (approx, using frame count or timer would be better but for now let's do it on dirty actions or periodic check)
        // Since we don't have a timer easily in update loop without storage, let's just save on close.
        // But better: use ctx.input().time to check periodic save.

        let now = ctx.input(|i| i.time);
        if now - self.project_manager.last_autosave > 15.0 {
            self.save_autosave();
            self.project_manager.last_autosave = now;
        }

        // Update Title
        let filename = self
            .project_manager
            .current_path
            .as_ref()
            .and_then(|p| p.file_stem())
            .and_then(|s| s.to_str())
            .unwrap_or("Untitled");

        let dirty_marker = if self.project_manager.is_dirty { " *" } else { "" };
        let title = format!("{} {} - {}{}", self.app_name, self.version, filename, dirty_marker);
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(title));

        // Handle Zoom
        let mut actual_zoom_delta = 1.0;
        let mut manual_scroll_delta = egui::Vec2::ZERO;

        ctx.input_mut(|i| {
            if self.settings.mouse_wheel_zoom {
                // Mouse wheel zooms, Ctrl pans
                if i.raw_scroll_delta.y != 0.0 {
                    let z = (i.raw_scroll_delta.y * 0.005).exp();
                    actual_zoom_delta *= z;
                    i.smooth_scroll_delta = egui::Vec2::ZERO;
                    i.raw_scroll_delta = egui::Vec2::ZERO;
                }

                let z_delta = i.zoom_delta();
                if z_delta != 1.0 {
                    let scroll_y = z_delta.ln() / 0.005;
                    manual_scroll_delta.y += scroll_y;
                    i.events.retain(|e| !matches!(e, egui::Event::Zoom(_)));
                }
            } else {
                actual_zoom_delta = i.zoom_delta();
            }
        });

        if actual_zoom_delta != 1.0 {
            self.workspace.zoom = (self.workspace.zoom * actual_zoom_delta).clamp(0.25, 4.0);
        }
        self.workspace.manual_scroll_delta = manual_scroll_delta;

        // Apply Zoom locally to Rack, not globally
        let _zoom = self.workspace.zoom;

        // 1. Render Menu Bar
        let monitor_refresh_rate = Some(60.0); // Default to 60Hz as we can't easily get monitor rate in eframe without winit
        show_menu_bar(ctx, self, monitor_refresh_rate);

        // 2. Render Status Bar (Bottom)
        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(format!("Status: {}", self.status_msg));
                ui.separator();
                ui.label(format!("MIDI: {}", self.midi_manager.port_name));
            });
        });

        // 4. Render Help Window
        if self.help_open {
            let mut open = self.help_open;
            egui::Window::new(&self.help_title)
                .open(&mut open)
                .resizable(true)
                .default_size([600.0, 400.0])
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.label(&self.help_text);
                    });
                });
            self.help_open = open;
        }

        // 3. Render Development Toolbar (Below Menu) - REMOVED per user request for clean UI
        if self.error_open {
            // Only keep error dialog
            let mut open = self.error_open;
            egui::Window::new("Error")
                .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 10.0))
                .open(&mut open)
                .show(ctx, |ui| {
                    if let Some(msg) = &self.error_message {
                        ui.label(egui::RichText::new(msg).color(Color32::RED));
                    }
                    if ui.button("OK").clicked() {
                        self.error_open = false;
                        self.error_message = None;
                    }
                });
            self.error_open = open;
        }

        // Apply Rack Brightness
        // We re-apply the theme first to get the base colors, then apply the brightness modifier.
        AppSettings::apply_theme(ctx, &self.settings.ui_theme);
        let mut visuals = ctx.style().visuals.clone();
        let brightness = self.settings.rack_brightness;

        let apply_brightness = |c: Color32| -> Color32 {
            Color32::from_rgb(
                (c.r() as f32 * brightness) as u8,
                (c.g() as f32 * brightness) as u8,
                (c.b() as f32 * brightness) as u8,
            )
        };

        visuals.panel_fill = apply_brightness(visuals.panel_fill);
        visuals.window_fill = apply_brightness(visuals.window_fill);

        // Darken widgets (sliders, buttons)
        visuals.widgets.noninteractive.bg_fill =
            apply_brightness(visuals.widgets.noninteractive.bg_fill);
        visuals.widgets.noninteractive.bg_stroke.color =
            apply_brightness(visuals.widgets.noninteractive.bg_stroke.color);
        visuals.widgets.noninteractive.fg_stroke.color =
            apply_brightness(visuals.widgets.noninteractive.fg_stroke.color);

        visuals.widgets.inactive.bg_fill = apply_brightness(visuals.widgets.inactive.bg_fill);
        visuals.widgets.inactive.bg_stroke.color =
            apply_brightness(visuals.widgets.inactive.bg_stroke.color);
        visuals.widgets.inactive.fg_stroke.color =
            apply_brightness(visuals.widgets.inactive.fg_stroke.color);

        visuals.widgets.hovered.bg_fill = apply_brightness(visuals.widgets.hovered.bg_fill);
        visuals.widgets.hovered.bg_stroke.color =
            apply_brightness(visuals.widgets.hovered.bg_stroke.color);
        visuals.widgets.hovered.fg_stroke.color =
            apply_brightness(visuals.widgets.hovered.fg_stroke.color);

        visuals.widgets.active.bg_fill = apply_brightness(visuals.widgets.active.bg_fill);
        visuals.widgets.active.bg_stroke.color =
            apply_brightness(visuals.widgets.active.bg_stroke.color);
        visuals.widgets.active.fg_stroke.color =
            apply_brightness(visuals.widgets.active.fg_stroke.color);

        visuals.widgets.open.bg_fill = apply_brightness(visuals.widgets.open.bg_fill);
        visuals.widgets.open.bg_stroke.color =
            apply_brightness(visuals.widgets.open.bg_stroke.color);
        visuals.widgets.open.fg_stroke.color =
            apply_brightness(visuals.widgets.open.fg_stroke.color);

        ctx.set_visuals(visuals);

        egui::CentralPanel::default().show(ctx, |ui| {
            let mut engine = self.engine.lock().unwrap(); // Lock again for CentralPanel
            self.workspace.show(
                ui,
                &mut engine,
                &mut self.selection_manager,
                &mut self.project_manager,
                &mut self.settings,
            );
        });
    }
}

#[cfg(test)]
#[path = "app.test.rs"]
mod tests;
