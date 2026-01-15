use crate::constants::{HP_WIDTH, ROW_HEIGHT};
use crate::menu::show_menu_bar;
use crate::module_renderer::draw_module;
use crate::project_manager::ProjectManager;
use crate::selection_manager::SelectionManager;
use crate::settings_manager::AppSettings;
use crate::types::{CableAction, DragState, ModuleDragState, RenderContext};
use crate::undo::UndoManager;
use eframe::egui::{self, Color32, Key, Pos2};
use midir::{Ignore, MidiInput, MidiInputConnection};
use rack2_audio::{realtime::CpalBackend, AudioBackend};
use rack2_core::{graph::Graph, patch::Patch};
use rack2_dsp::midi::{MidiMessage, MIDI_BUS};
use rack2_engine::Engine;
use rand::Rng;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

pub struct RackApp {
    pub engine: Arc<Mutex<Engine>>,
    pub _backend: Option<CpalBackend>,
    pub status_msg: String,
    pub project_manager: ProjectManager,
    pub app_name: String,
    pub version: String,
    pub _midi_in: Option<MidiInputConnection<()>>,
    pub midi_port_name: String,
    pub drag_state: Option<DragState>,
    pub module_drag: Option<ModuleDragState>,
    pub zoom: f32,
    pub error_message: Option<String>,
    pub error_open: bool,
    pub drag_success: bool,
    pub hovered_port: Option<(usize, bool, usize)>,
    // pub selected_cable: Option<usize>, // Moved to selection_manager
    pub port_interaction_active: bool,
    pub cable_hovered: bool,
    pub settings: AppSettings,
    pub help_open: bool,
    pub help_title: String,
    pub help_text: String,
    pub undo_manager: UndoManager,
    pub selection_manager: SelectionManager,
    // pub selected_modules: std::collections::HashSet<usize>, // Moved to selection_manager
    #[allow(dead_code)]
    pub scroll_to_selection: bool,
    pub selection_drag_start: Option<Pos2>,
    pub grid_start_pos: Option<Pos2>,
    pub pending_zoom_to_fit: bool,
}

impl RackApp {
    pub fn get_user_dir(&self) -> Option<PathBuf> {
        self.project_manager.get_user_dir()
    }

    pub fn get_template_path(&self) -> Option<PathBuf> {
        self.project_manager.get_template_path()
    }

    pub fn get_autosave_path(&self) -> Option<PathBuf> {
        self.project_manager.get_autosave_path()
    }

    pub fn load_patch(&mut self, path: PathBuf) {
        let mut engine = self.engine.lock().unwrap();
        match self.project_manager.load_patch(path, &mut *engine, &mut self.settings) {
            Ok(msg) => self.status_msg = msg,
            Err(msg) => self.status_msg = msg,
        }
    }

    pub fn import_selection(&mut self, path: PathBuf) {
        let mut engine = self.engine.lock().unwrap();
        match self.project_manager.import_selection(path, &mut *engine) {
            Ok(msg) => self.status_msg = msg,
            Err(msg) => self.status_msg = msg,
        }
    }

    pub fn save_autosave(&self) {
        let engine = self.engine.lock().unwrap();
        self.project_manager.save_autosave(&engine);
    }

    pub fn calculate_snapped_pos(
        start_pos: Pos2,
        curr_pos: Pos2,
        offset: egui::Vec2,
        hp_width: f32,
        row_height: f32,
    ) -> Pos2 {
        let raw_pos = curr_pos + offset;
        let local_pos = raw_pos - start_pos;
        let snapped_hp = (local_pos.x / hp_width).round();
        let snapped_row = (local_pos.y / row_height).round();

        start_pos + egui::vec2(snapped_hp * hp_width, snapped_row * row_height)
    }

    pub fn calculate_grid_pos(
        start_pos: Pos2,
        curr_pos: Pos2,
        offset: egui::Vec2,
        hp_width: f32,
        row_height: f32,
    ) -> (usize, usize) {
        let raw_pos = curr_pos + offset;
        let local_pos = raw_pos - start_pos;
        let hp = (local_pos.x / hp_width).round().max(0.0) as usize;
        let row = (local_pos.y / row_height).round().max(0.0) as usize;
        (row, hp)
    }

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

        // Initialize MIDI
        let mut midi_in_conn = None;
        let mut midi_port_name;

        match MidiInput::new("Rack2Rust Midi Input") {
            Ok(mut midi_in) => {
                midi_in.ignore(Ignore::None);
                let ports = midi_in.ports();
                if let Some(port) = ports.first() {
                    midi_port_name = midi_in.port_name(port).unwrap_or("Unknown".to_string());
                    match midi_in.connect(
                        port,
                        "rack2-rust-input",
                        move |_stamp, message, _| {
                            // Send MIDI message to DSP engine
                            // We need a way to send it to the engine.
                            // The engine is in a Mutex<Arc>.
                            // We can use a channel or a global bus.
                            // For now, let's use the MIDI_BUS global.
                            if let Some(msg) = MidiMessage::from_bytes(message) {
                                let _ = MIDI_BUS.0.send(msg);
                            }
                        },
                        (),
                    ) {
                        Ok(conn) => {
                            println!("MIDI connected to {}", midi_port_name);
                            midi_in_conn = Some(conn);
                        }
                        Err(e) => {
                            eprintln!("MIDI connect error: {}", e);
                            midi_port_name = format!("Error: {}", e);
                        }
                    }
                } else {
                    midi_port_name = "No MIDI ports".to_string();
                }
            }
            Err(e) => {
                eprintln!("MIDI init error: {}", e);
                midi_port_name = format!("Error: {}", e);
            }
        }

        Self {
            engine,
            _backend: Some(backend),
            status_msg,
            project_manager,
            app_name: "Rack2 Rust".to_string(),
            version: "0.1.0".to_string(),
            _midi_in: midi_in_conn,
            midi_port_name,
            drag_state: None,
            module_drag: None,
            zoom: 1.0,
            error_message: None,
            error_open: false,
            drag_success: false,
            hovered_port: None,
            // selected_cable: None,
            port_interaction_active: false,
            cable_hovered: false,
            settings,
            help_open: false,
            help_title: String::new(),
            help_text: String::new(),
            undo_manager: UndoManager::default(),
            selection_manager: SelectionManager::default(),
            // selected_modules: std::collections::HashSet::new(),
            scroll_to_selection: false,
            selection_drag_start: None,
            grid_start_pos: None,
            pending_zoom_to_fit: false,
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
}

impl RackApp {
    pub fn update_ui(&mut self, ctx: &egui::Context) {
        // Handle global shortcuts
        // Undo
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::Z)) {
            self.undo();
        }
        // Redo (Ctrl+Shift+Z or Ctrl+Y)
        if ctx.input_mut(|i| {
            i.consume_key(egui::Modifiers::CTRL | egui::Modifiers::SHIFT, egui::Key::Z)
                || i.consume_key(egui::Modifiers::CTRL, egui::Key::Y)
        }) {
            self.redo();
        }

        // Copy (Ctrl+C) - Check for both Key and Event::Copy
        let copy_shortcut = ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::C));
        let copy_event = ctx.input_mut(|i| i.events.iter().any(|e| matches!(e, egui::Event::Copy)));

        if copy_event {
            ctx.input_mut(|i| i.events.retain(|e| !matches!(e, egui::Event::Copy)));
        }

        if copy_shortcut || copy_event {
            if let Some(text) = self.copy_selection() {
                if let Ok(mut clipboard) = arboard::Clipboard::new() {
                    if let Err(e) = clipboard.set_text(text) {
                        self.status_msg = format!("Failed to set clipboard: {}", e);
                    } else {
                        self.status_msg = "Copied selection".to_string();
                    }
                } else {
                    self.status_msg = "Failed to access clipboard".to_string();
                }
            } else {
                self.status_msg = "No modules selected".to_string();
            }
        }

        // Paste (Ctrl+V)
        let paste_shortcut = ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::V));
        let paste_event =
            ctx.input_mut(|i| i.events.iter().any(|e| matches!(e, egui::Event::Paste(_))));

        let mut clipboard_text = None;

        if paste_event {
            ctx.input_mut(|i| {
                let events = i.events.clone();
                i.events.retain(|e| !matches!(e, egui::Event::Paste(_)));
                for event in events {
                    if let egui::Event::Paste(text) = event {
                        clipboard_text = Some(text);
                        break;
                    }
                }
            });
        }

        if paste_shortcut && clipboard_text.is_none() {
            if let Ok(mut clipboard) = arboard::Clipboard::new() {
                if let Ok(text) = clipboard.get_text() {
                    clipboard_text = Some(text);
                }
            }
        }

        if let Some(text) = clipboard_text {
            let mut target_pos = None;
            if let Some(mouse_pos) = ctx.input(|i| i.pointer.hover_pos()) {
                if let Some(start_pos) = self.grid_start_pos {
                    let rel_pos = mouse_pos - start_pos;
                    // Only paste at mouse if within reasonable bounds (e.g. not negative)
                    // Although rel_pos can be negative if scrolled, but we usually want to paste IN the rack.
                    // But start_pos is top-left of CONTENT.
                    // If we are scrolled down, start_pos is effectively moved up.
                    // Wait, start_pos = ui.cursor().min inside ScrollArea.
                    // If I scroll down, content moves UP relative to viewport.
                    // ui.cursor().min should be consistent relative to content?
                    // No, ui.cursor().min is screen coordinate of where content starts.
                    // If I scroll down, the top of content is off-screen (negative relative to viewport?).
                    // No, egui handles scrolling by clip rect. The painter coordinates are shifted?
                    // Let's verify start_pos behavior.
                    // In `draw_module`, `pos = start_pos + vec2(hp*w, row*h)`.
                    // And `ui.painter().rect_filled` uses this `pos`.
                    // So `start_pos` is the screen coordinate of (0,0) of the rack.
                    // So `mouse_pos - start_pos` IS the vector from (0,0) of rack to mouse.
                    // So `rel_pos.x` and `rel_pos.y` should be correct.

                    // We accept negative if the rack extends to negative? No, rack starts at 0,0.
                    if rel_pos.x >= 0.0 && rel_pos.y >= 0.0 {
                        let hp_width = HP_WIDTH * self.zoom;
                        let row_height = ROW_HEIGHT * self.zoom;
                        let hp = (rel_pos.x / hp_width).round().max(0.0) as usize;
                        let row = (rel_pos.y / row_height).round().max(0.0) as usize;
                        target_pos = Some((row, hp));
                    }
                }
            }
            self.paste_from_text(text, target_pos);
        }

        // Duplicate with cables (Ctrl+Shift+D) - Check this BEFORE Ctrl+D
        if ctx.input_mut(|i| {
            i.consume_key(egui::Modifiers::CTRL | egui::Modifiers::SHIFT, egui::Key::D)
        }) {
            self.duplicate_selection(true);
        }

        // Duplicate (Ctrl+D)
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::D)) {
            self.duplicate_selection(false);
        }

        // Delete (Delete or Backspace)
        if ctx.input_mut(|i| {
            i.consume_key(egui::Modifiers::NONE, egui::Key::Delete)
                || i.consume_key(egui::Modifiers::NONE, egui::Key::Backspace)
        }) {
            self.delete_selection();
        }

        // Select All (Ctrl+A)
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::A)) {
            self.select_all();
        }

        // Disconnect cables (Ctrl+U)
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::U)) {
            self.disconnect_selection();
        }

        // Initialize (Ctrl+I)
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::I)) {
            self.initialize_selection();
        }

        // Bypass (Ctrl+E)
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::E)) {
            self.bypass_selection();
        }

        // Randomize (Ctrl+R)
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::R)) {
            self.randomize_selection();
        }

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

        // Handle global shortcuts
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F11)) {
            let fullscreen = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!fullscreen));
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
        let zoom_delta = ctx.input(|i| i.zoom_delta());
        if zoom_delta != 1.0 {
            self.zoom = (self.zoom * zoom_delta).clamp(0.25, 4.0);
        }

        // Apply Zoom locally to Rack, not globally
        let zoom = self.zoom;

        // 1. Render Menu Bar
        let monitor_refresh_rate = Some(60.0); // Default to 60Hz as we can't easily get monitor rate in eframe without winit
        show_menu_bar(ctx, self, monitor_refresh_rate);

        // 2. Render Status Bar (Bottom)
        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(format!("Status: {}", self.status_msg));
                ui.separator();
                ui.label(format!("MIDI: {}", self.midi_port_name));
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

        egui::CentralPanel::default().show(ctx, |ui| {
            let mut engine = self.engine.lock().unwrap(); // Lock again for CentralPanel
            self.hovered_port = None;
            self.port_interaction_active = false;

            // Zoom to fit logic
            let mut fit_bounds = None;
            if self.pending_zoom_to_fit {
                self.pending_zoom_to_fit = false;
                if !engine.modules().is_empty() {
                    let mut min_hp = usize::MAX;
                    let mut max_hp_end = 0;
                    let mut min_row = usize::MAX;
                    let mut max_row_end = 0;

                    for (i, (row, hp)) in engine.module_positions.iter().enumerate() {
                        if i < engine.modules().len() {
                            let w = engine.modules()[i].hp();
                            if *hp < min_hp {
                                min_hp = *hp;
                            }
                            if hp + w > max_hp_end {
                                max_hp_end = hp + w;
                            }
                            if *row < min_row {
                                min_row = *row;
                            }
                            if row + 1 > max_row_end {
                                max_row_end = row + 1;
                            }
                        }
                    }

                    if min_hp != usize::MAX {
                        fit_bounds = Some((min_hp, min_row, max_hp_end, max_row_end));

                        // Calculate zoom
                        let content_w = (max_hp_end - min_hp) as f32 * HP_WIDTH;
                        let content_h = (max_row_end - min_row) as f32 * ROW_HEIGHT;
                        let pad_w = 100.0;
                        let pad_h = 100.0;
                        let avail = ui.available_size();
                        if avail.x > 100.0 && avail.y > 100.0 {
                            let zx = avail.x / (content_w + pad_w);
                            let zy = avail.y / (content_h + pad_h);
                            self.zoom = zx.min(zy).clamp(0.25, 2.0);
                        }
                    }
                }
            }

            egui::ScrollArea::both()
                .enable_scrolling(
                    !ui.input(|i| i.modifiers.ctrl)
                        && self.drag_state.is_none()
                        && !self.cable_hovered,
                )
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                .show(ui, |ui| {
                    // Recalculate unit sizes in case zoom changed
                    let hp_width = HP_WIDTH * self.zoom;
                    let row_height = ROW_HEIGHT * self.zoom;

                    // Apply zoom to style for this scope
                    ui.style_mut().spacing.item_spacing *= zoom;
                    ui.style_mut().spacing.button_padding *= zoom;
                    ui.style_mut().spacing.indent *= zoom;
                    ui.style_mut().spacing.interact_size *= zoom;
                    ui.style_mut().spacing.slider_width *= zoom;

                    // Scale all text styles
                    for (_style, font_id) in ui.style_mut().text_styles.iter_mut() {
                        font_id.size *= zoom;
                    }

                    let start_pos = ui.cursor().min;
                    self.grid_start_pos = Some(start_pos);

                    if let Some((min_hp, min_row, max_hp_end, max_row_end)) = fit_bounds {
                        let rect_min = start_pos
                            + egui::vec2(min_hp as f32 * hp_width, min_row as f32 * row_height);
                        let rect_max = start_pos
                            + egui::vec2(
                                max_hp_end as f32 * hp_width,
                                max_row_end as f32 * row_height,
                            );
                        ui.scroll_to_rect(
                            egui::Rect::from_min_max(rect_min, rect_max),
                            Some(egui::Align::Center),
                        );
                    }

                    let mut port_locations: HashMap<(usize, bool, usize), Pos2> = HashMap::new();

                    // Snapshot cables to avoid borrowing engine inside the loop
                    let cables_snapshot = engine.cables().to_vec();
                    let visual_positions = engine.module_positions.clone();

                    let mut cable_actions = Vec::new();

                    // Handle ESC to cancel module drag
                    if self.module_drag.is_some() && ui.input(|i| i.key_pressed(Key::Escape)) {
                        self.module_drag = None;
                    }

                    let mut undo_param_change = None;

                    let mut ctx = RenderContext {
                        zoom: self.zoom,
                        module_drag: &mut self.module_drag,
                        port_locations: &mut port_locations,
                        hovered_port: &mut self.hovered_port,
                        port_interaction_active: &mut self.port_interaction_active,
                        cables_snapshot: &cables_snapshot,
                        cable_actions: &mut cable_actions,
                        drag_state: &mut self.drag_state,
                        drag_success: &mut self.drag_success,
                        selected_cable: &mut self.selection_manager.selected_cable,
                        is_dirty: &mut self.project_manager.is_dirty,
                        visual_positions: &visual_positions,
                        undo_param_change: &mut undo_param_change,
                        show_tooltips: self.settings.show_tooltips,
                    };

                    let mut any_module_hovered = false;

                    for (i, module) in engine.modules_mut().iter_mut().enumerate() {
                        if let Some(&(row, hp)) = visual_positions.get(i) {
                            let pos = if let Some(drag) = ctx.module_drag.as_ref() {
                                if drag.index == i {
                                    RackApp::calculate_snapped_pos(
                                        start_pos,
                                        ui.input(|i| i.pointer.hover_pos().unwrap_or(start_pos)),
                                        drag.offset,
                                        hp_width,
                                        row_height,
                                    )
                                } else {
                                    start_pos
                                        + egui::vec2(hp as f32 * hp_width, row as f32 * row_height)
                                }
                            } else {
                                start_pos
                                    + egui::vec2(hp as f32 * hp_width, row as f32 * row_height)
                            };

                            let rect = egui::Rect::from_min_size(
                                pos,
                                egui::vec2(module.hp() as f32 * hp_width, row_height),
                            );

                            if let Some(pointer_pos) = ui.input(|i| i.pointer.hover_pos()) {
                                if rect.contains(pointer_pos) {
                                    any_module_hovered = true;
                                }
                            }

                            let is_dragged = ctx.module_drag.as_ref().is_some_and(|d| d.index == i);

                            draw_module(ui, i, module.as_mut(), rect, is_dragged, false, &mut ctx);
                        }
                    }

                    // Handle actions
                    for action in cable_actions {
                        match action {
                            CableAction::Add(fm, fp, tm, tp) => {
                                engine.add_cable(fm, fp, tm, tp);
                            }
                            CableAction::Remove(idx) => {
                                engine.remove_cable(idx);
                            }
                        }
                    }

                    // Handle Module Drop
                    let mut drop_action = None;
                    if let Some(drag) = self.module_drag.as_ref() {
                        if ui.input(|i| i.pointer.primary_released()) {
                            drop_action = Some(drag.clone());
                        }
                    }

                    if let Some(drag) = drop_action {
                        if let (Some(curr_pos), Some(start_pos)) =
                            (ui.input(|i| i.pointer.hover_pos()), self.grid_start_pos)
                        {
                            let (row, hp) = RackApp::calculate_grid_pos(
                                start_pos,
                                curr_pos,
                                drag.offset,
                                hp_width,
                                row_height,
                            );

                            engine.set_module_position(drag.index, row, hp);
                            self.project_manager.is_dirty = true;
                        }
                        self.module_drag = None;
                    }

                    // Draw Cables
                    let mut any_cable_hovered = false;
                    for (i, cable) in cables_snapshot.iter().enumerate() {
                        let from_pos = port_locations.get(&(
                            cable.from_module as usize,
                            false,
                            cable.from_port as usize,
                        ));
                        let to_pos = port_locations.get(&(
                            cable.to_module as usize,
                            true,
                            cable.to_port as usize,
                        ));

                        if let (Some(&p1), Some(&p2)) = (from_pos, to_pos) {
                            let mut color = egui::Color32::from_rgb(200, 200, 200);
                            let mut width = 2.0 * self.zoom;

                            // Check hover
                            let mut is_hovered = false;
                            if let Some(pointer) = ui.input(|i| i.pointer.hover_pos()) {
                                // Simple distance check to bezier approximation
                                let p1_control = p1 + egui::vec2(0.0, 50.0 * self.zoom);
                                let p2_control = p2 + egui::vec2(0.0, 50.0 * self.zoom);

                                // Sample a few points
                                let mut min_dist = f32::MAX;
                                for t in 0..=10 {
                                    let t = t as f32 / 10.0;
                                    let one_minus_t = 1.0 - t;
                                    // Cubic Bezier formula
                                    let p = (one_minus_t.powi(3) * p1.to_vec2())
                                        + (3.0 * one_minus_t.powi(2) * t * p1_control.to_vec2())
                                        + (3.0 * one_minus_t * t.powi(2) * p2_control.to_vec2())
                                        + (t.powi(3) * p2.to_vec2());
                                    let dist = pointer.distance(p.to_pos2());
                                    if dist < min_dist {
                                        min_dist = dist;
                                    }
                                }

                                if min_dist < 10.0 * self.zoom {
                                    is_hovered = true;
                                    any_cable_hovered = true;

                                    if ui.input(|i| i.pointer.primary_clicked()) {
                                        self.selection_manager.selected_cable = Some(i);
                                        if !ui.input(|i| i.modifiers.shift) {
                                            self.selection_manager.selected_modules.clear();
                                        }
                                    }
                                }
                            }

                            let is_selected = self.selection_manager.selected_cable == Some(i);

                            if is_selected {
                                color = egui::Color32::YELLOW;
                                width = 4.0 * self.zoom;
                            } else if is_hovered {
                                color = egui::Color32::WHITE;
                                width = 3.0 * self.zoom;
                            }

                            let p1_control = p1 + egui::vec2(0.0, 50.0 * self.zoom);
                            let p2_control = p2 + egui::vec2(0.0, 50.0 * self.zoom);

                            let cubic_bezier = egui::epaint::CubicBezierShape::from_points_stroke(
                                [p1, p1_control, p2_control, p2],
                                false,
                                egui::Color32::TRANSPARENT,
                                egui::Stroke::new(width, color),
                            );
                            ui.painter().add(cubic_bezier);
                        }
                    }
                    self.cable_hovered = any_cable_hovered;

                    // Selection Rect Logic
                    if ui.input(|i| i.pointer.primary_pressed())
                        && self.module_drag.is_none()
                        && self.drag_state.is_none()
                        && !self.cable_hovered
                        && self.hovered_port.is_none()
                        && !any_module_hovered
                    {
                        self.selection_drag_start = ui.input(|i| i.pointer.hover_pos());
                        if !ui.input(|i| i.modifiers.shift) {
                            self.selection_manager.selected_modules.clear();
                        }
                    }

                    // Cancel selection if module drag started
                    if self.module_drag.is_some() {
                        self.selection_drag_start = None;
                    }

                    if let Some(start) = self.selection_drag_start {
                        if let Some(current) = ui.input(|i| i.pointer.hover_pos()) {
                            let rect = egui::Rect::from_two_pos(start, current);
                            ui.painter().rect_stroke(
                                rect,
                                0.0,
                                egui::Stroke::new(1.0, egui::Color32::WHITE),
                            );
                            ui.painter().rect_filled(
                                rect,
                                0.0,
                                egui::Color32::from_rgba_premultiplied(255, 255, 255, 20),
                            );

                            if ui.input(|i| i.pointer.primary_released()) {
                                // Commit selection
                                self.selection_drag_start = None;

                                // Find modules in rect
                                for (i, (row, hp)) in visual_positions.iter().enumerate() {
                                    if i >= engine.modules().len() {
                                        break;
                                    }
                                    let w = engine.modules()[i].hp();
                                    let pos = start_pos
                                        + egui::vec2(
                                            *hp as f32 * hp_width,
                                            *row as f32 * row_height,
                                        );
                                    let mod_rect = egui::Rect::from_min_size(
                                        pos,
                                        egui::vec2(w as f32 * hp_width, row_height),
                                    );

                                    if rect.intersects(mod_rect) {
                                        self.selection_manager.selected_modules.insert(i);
                                    }
                                }
                            }
                        } else {
                            // Pointer left window? Cancel?
                            if ui.input(|i| i.pointer.primary_released()) {
                                self.selection_drag_start = None;
                            }
                        }
                    }
                });
        });
    }
}

#[cfg(test)]
#[path = "app.test.rs"]
mod tests;
