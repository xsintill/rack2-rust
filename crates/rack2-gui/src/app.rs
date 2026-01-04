use crate::constants::{HP_WIDTH, ROW_HEIGHT};
use crate::menu::show_menu_bar;
use crate::module_renderer::draw_module;
use crate::types::{CableAction, DragState, ModuleDragState, RenderContext};
use directories::UserDirs;
use eframe::egui::{self, Color32, Key, Pos2};
use midir::{Ignore, MidiInput, MidiInputConnection};
use rack2_audio::{realtime::CpalBackend, AudioBackend};
use rack2_core::{graph::Graph, patch::Patch};
use rack2_dsp::midi::{MidiMessage, MIDI_BUS};
use rack2_engine::Engine;
use rand::Rng;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

#[derive(serde::Serialize, serde::Deserialize)]
struct AppSettings {
    recent_files: Vec<PathBuf>,
    #[serde(default)]
    ui_scale: f32,
    #[serde(default = "default_frame_rate")]
    frame_rate_limit: f32,
    #[serde(default = "default_ui_theme")]
    ui_theme: String,
    #[serde(default = "default_show_tooltips")]
    show_tooltips: bool,
}

fn default_show_tooltips() -> bool {
    true
}

fn default_frame_rate() -> f32 {
    60.0
}

fn default_ui_theme() -> String {
    "dark".to_string()
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            recent_files: Vec::new(),
            ui_scale: 0.0,
            frame_rate_limit: 60.0,
            ui_theme: "dark".to_string(),
            show_tooltips: true,
        }
    }
}

use std::collections::VecDeque;

pub struct HistoryState {
    pub json: String,
    pub action_name: String,
}

pub struct UndoManager {
    undo_stack: VecDeque<HistoryState>,
    redo_stack: VecDeque<HistoryState>,
    max_history: usize,
}

impl Default for UndoManager {
    fn default() -> Self {
        Self { undo_stack: VecDeque::new(), redo_stack: VecDeque::new(), max_history: 100 }
    }
}

impl UndoManager {
    pub fn push_state(&mut self, state: String, action_name: String) {
        // If the new state is identical to the last state, don't push
        if let Some(last) = self.undo_stack.back() {
            if last.json == state {
                return;
            }
        }

        self.undo_stack.push_back(HistoryState { json: state, action_name });
        if self.undo_stack.len() > self.max_history {
            self.undo_stack.pop_front();
        }
        self.redo_stack.clear();
    }

    pub fn undo(&mut self, current_state: String) -> Option<(String, String)> {
        if let Some(prev_state) = self.undo_stack.pop_back() {
            self.redo_stack.push_back(HistoryState {
                json: current_state,
                action_name: prev_state.action_name.clone(),
            });
            Some((prev_state.json, prev_state.action_name))
        } else {
            None
        }
    }

    pub fn redo(&mut self, current_state: String) -> Option<(String, String)> {
        if let Some(next_state) = self.redo_stack.pop_back() {
            self.undo_stack.push_back(HistoryState {
                json: current_state,
                action_name: next_state.action_name.clone(),
            });
            Some((next_state.json, next_state.action_name))
        } else {
            None
        }
    }

    pub fn get_undo_name(&self) -> Option<&str> {
        self.undo_stack.back().map(|s| s.action_name.as_str())
    }

    pub fn get_redo_name(&self) -> Option<&str> {
        self.redo_stack.back().map(|s| s.action_name.as_str())
    }
}

pub struct RackApp {
    pub engine: Arc<Mutex<Engine>>,
    pub _backend: Option<CpalBackend>,
    pub status_msg: String,
    pub current_path: Option<PathBuf>,
    pub is_dirty: bool,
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
    pub selected_cable: Option<usize>,
    pub port_interaction_active: bool,
    pub cable_hovered: bool,
    pub recent_files: Vec<PathBuf>,
    pub help_open: bool,
    pub help_title: String,
    pub help_text: String,
    pub undo_manager: UndoManager,
    pub selected_modules: std::collections::HashSet<usize>,
    pub scroll_to_selection: bool,
    pub selection_drag_start: Option<Pos2>,
    pub grid_start_pos: Option<Pos2>,
    pub pending_zoom_to_fit: bool,
    pub ui_scale: f32,
    pub frame_rate_limit: f32,
    pub ui_theme: String,
    pub show_tooltips: bool,
}

impl RackApp {
    pub fn get_user_dir() -> Option<PathBuf> {
        UserDirs::new()
            .map(|dirs| dirs.document_dir().unwrap_or(dirs.home_dir()).join("rack2-rust"))
    }

    pub fn get_template_path() -> Option<PathBuf> {
        Self::get_user_dir().map(|dir| dir.join("template.rack"))
    }

    pub fn get_autosave_path() -> Option<PathBuf> {
        Self::get_user_dir().map(|dir| dir.join("autosave.rack"))
    }

    fn get_settings_path() -> Option<PathBuf> {
        Self::get_user_dir().map(|dir| dir.join("settings.json"))
    }

    pub fn save_settings(&self) {
        if let Some(path) = Self::get_settings_path() {
            if let Some(parent) = path.parent() {
                if let Err(e) = fs::create_dir_all(parent) {
                    eprintln!("Failed to create settings directory: {}", e);
                    return;
                }
            }

            let settings = AppSettings {
                recent_files: self.recent_files.clone(),
                ui_scale: self.ui_scale,
                frame_rate_limit: self.frame_rate_limit,
                ui_theme: self.ui_theme.clone(),
                show_tooltips: self.show_tooltips,
            };
            match serde_json::to_string_pretty(&settings) {
                Ok(json) => {
                    if let Err(e) = fs::write(&path, json) {
                        eprintln!("Failed to write settings to {:?}: {}", path, e);
                    } else {
                        println!("Settings saved to {:?}", path);
                    }
                }
                Err(e) => eprintln!("Failed to serialize settings: {}", e),
            }
        }
    }

    fn load_settings() -> AppSettings {
        if let Some(path) = Self::get_settings_path() {
            match fs::read_to_string(&path) {
                Ok(content) => match serde_json::from_str(&content) {
                    Ok(settings) => {
                        println!("Settings loaded from {:?}", path);
                        return settings;
                    }
                    Err(e) => eprintln!("Failed to parse settings from {:?}: {}", path, e),
                },
                Err(e) => eprintln!("Failed to read settings from {:?}: {}", path, e),
            }
        }
        AppSettings::default()
    }

    pub fn add_recent_file(&mut self, path: PathBuf) {
        // Deduplicate: Remove if exists
        self.recent_files.retain(|p| p != &path);
        // Insert at top
        self.recent_files.insert(0, path);
        // Limit to 10
        if self.recent_files.len() > 10 {
            self.recent_files.truncate(10);
        }
        self.save_settings();
    }

    pub fn apply_theme(ctx: &egui::Context, theme: &str) {
        let visuals = match theme {
            "light" => egui::Visuals::light(),
            "hcdark" => {
                let mut v = egui::Visuals::dark();
                v.widgets.noninteractive.bg_fill = Color32::BLACK;
                v.widgets.inactive.bg_fill = Color32::from_gray(20);
                v.widgets.hovered.bg_fill = Color32::from_gray(40);
                v.widgets.active.bg_fill = Color32::from_gray(60);
                v.selection.bg_fill = Color32::from_rgb(0, 100, 255);
                v
            }
            _ => egui::Visuals::dark(),
        };
        ctx.set_visuals(visuals);
    }

    pub fn load_patch(&mut self, path: PathBuf) {
        let mut engine = self.engine.lock().unwrap();
        engine.clear();

        if let Ok(content) = fs::read_to_string(&path) {
            if rack2_loader::load_from_json(&content, &mut engine).is_ok() {
                // Unlock engine before modifying self to avoid potential (though unlikely here) deadlocks if callbacks existed
                drop(engine);

                self.current_path = Some(path.clone());
                self.is_dirty = false;
                self.status_msg = "Loaded patch".to_string();
                self.add_recent_file(path);
            } else {
                self.status_msg = "Failed to parse patch".to_string();
            }
        } else {
            self.status_msg = "Failed to read file".to_string();
        }
    }

    pub fn import_selection(&mut self, path: PathBuf) {
        let engine_arc = self.engine.clone();
        let mut engine = engine_arc.lock().unwrap();

        if let Ok(content) = fs::read_to_string(&path) {
            // Find max row/hp currently in use to avoid overlap
            // A simple strategy: Place imported modules below the current lowest module
            // Or just at (0,0) and let user move them if empty, but we want to avoid overlap.
            // Better: find the bottom-most row occupied, and start inserting 2 rows below that.

            let mut max_row = 0;
            for (r, _) in engine.module_positions.iter() {
                if *r > max_row {
                    max_row = *r;
                }
            }

            // Add extra height from modules in that row
            let mut max_height_in_last_row = 0;
            for (r, _) in engine.module_positions.iter() {
                if *r == max_row {
                    // We need to look up module height, but currently we assume ~15 rows?
                    // Actually modules don't expose height yet, they are standard Eurorack 3U (128.5mm)
                    // In VCV/Rack2, height is usually fixed to ROW_HEIGHT (which is 380px or similar).
                    // So we can just jump one row height down.
                    // But our grid logic uses `row` index.
                    // Let's assume row is an index (0, 1, 2...), not pixels.
                    // If row is pixels, we need to know the height.
                    // Let's look at how draw_module uses row.
                    // It uses `module.row as f32 * ROW_HEIGHT`.
                    // So row is indeed a row index (0, 1, 2).
                    // Most modules are 1 row high.
                    // So we just add 1 to max_row.
                    max_height_in_last_row = 1;
                }
            }

            let start_row =
                if engine.modules().is_empty() { 0 } else { max_row + max_height_in_last_row + 1 }; // +1 for spacing

            if rack2_loader::load_from_json_offset(&content, &mut engine, start_row, 0).is_ok() {
                self.is_dirty = true;
                self.status_msg = "Imported selection".to_string();
            } else {
                self.status_msg = "Failed to parse selection".to_string();
            }
        } else {
            self.status_msg = "Failed to read selection file".to_string();
        }
    }

    pub fn save_autosave(&self) {
        if let Some(path) = Self::get_autosave_path() {
            let engine = self.engine.lock().unwrap();
            let patch = engine.to_patch();
            if let Ok(json) = serde_json::to_string_pretty(&patch) {
                let _ = fs::write(path, json);
            }
        }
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

        // Load settings to get recent files
        let settings = Self::load_settings();
        let recent_files = settings.recent_files;
        let ui_scale = settings.ui_scale;
        let frame_rate_limit = settings.frame_rate_limit;
        let ui_theme = settings.ui_theme;
        let show_tooltips = settings.show_tooltips;

        // Apply UI scale
        if ui_scale > 0.0 {
            cc.egui_ctx.set_pixels_per_point(ui_scale);
        }

        // Apply UI theme
        Self::apply_theme(&cc.egui_ctx, &ui_theme);

        // Try to load autosave first
        let mut current_path = None;
        let mut status_msg = "Running".to_string();
        let mut loaded = false;
        let mut is_dirty = false;

        if let Some(autosave_path) = Self::get_autosave_path() {
            if autosave_path.exists() {
                if let Ok(content) = fs::read_to_string(&autosave_path) {
                    if rack2_loader::load_from_json(&content, &mut engine).is_ok() {
                        // We loaded autosave. Now we need to determine if it corresponds to a file
                        // or if it was an unsaved "Untitled" patch.
                        // VCV Rack logic: If we load autosave, we are "dirty" unless we can verify it matches the file on disk exactly.
                        // But simpler: Just mark as dirty (unsaved state restored).
                        // Wait, if we closed cleanly, maybe we aren't dirty?
                        // User requirement: "'saves' it in an unsaved state and opens it as unsaved"
                        // So we should set is_dirty = true.
                        // But what is current_path?
                        // If we want to restore the *previous session's file association*, we need to store that in settings or the autosave itself.
                        // Currently our patch format doesn't store "original file path".
                        // VCV Rack stores `patchPath` in `settings.json`.
                        // Let's check if we have a file in recent_files (the last one used).
                        // If we assume the autosave corresponds to the last opened file...
                        // Let's check if the autosave content is identical to the last opened file.
                        // If it is, then clean state. If different, dirty state.

                        // For now, let's implement the "load autosave" part.
                        // And we need to know what file we *were* working on.
                        // Let's look at recent_files[0].

                        if let Some(last_file) = recent_files.first() {
                            current_path = Some(last_file.clone());
                            // Check if autosave matches file on disk
                            if let Ok(file_content) = fs::read_to_string(last_file) {
                                if content != file_content {
                                    is_dirty = true;
                                    status_msg = "Restored unsaved changes".to_string();
                                } else {
                                    is_dirty = false;
                                    status_msg = "Restored session".to_string();
                                }
                            } else {
                                // File might be gone, so treat as unsaved work
                                is_dirty = true;
                                status_msg = "Restored session (file missing)".to_string();
                            }
                        } else {
                            // No recent file, so it was an Untitled patch
                            current_path = None;
                            is_dirty = true; // It's an unsaved Untitled patch
                            status_msg = "Restored untitled session".to_string();
                        }
                        loaded = true;
                    }
                }
            }
        }

        // Fallback: If no autosave (first run or deleted), try template
        if !loaded {
            if let Some(template_path) = Self::get_template_path() {
                if template_path.exists() {
                    if let Ok(content) = fs::read_to_string(&template_path) {
                        if let Err(e) = rack2_loader::load_from_json(&content, &mut engine) {
                            eprintln!("Failed to load template: {}", e);
                            status_msg = format!("Failed to load template: {}", e);
                        } else {
                            status_msg = "Loaded template".to_string();
                        }
                    }
                } else {
                    status_msg = "New Patch".to_string();
                }
            }
        }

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
            current_path,
            is_dirty,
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
            selected_cable: None,
            port_interaction_active: false,
            cable_hovered: false,
            recent_files,
            help_open: false,
            help_title: String::new(),
            help_text: String::new(),
            undo_manager: UndoManager::default(),
            selected_modules: std::collections::HashSet::new(),
            scroll_to_selection: false,
            selection_drag_start: None,
            grid_start_pos: None,
            pending_zoom_to_fit: false,
            ui_scale,
            frame_rate_limit,
            ui_theme,
            show_tooltips,
        }
    }

    pub fn copy_selection(&self) -> Option<String> {
        let engine = self.engine.lock().unwrap();
        let full_patch = engine.to_patch();
        drop(engine);

        if self.selected_modules.is_empty() {
            return None;
        }

        let mut cables = Vec::new();

        // 1. Collect selected modules (and build ID map for remapping)
        // We need to re-index modules from 0..N for the clipboard patch.
        let mut old_id_to_new_id = HashMap::new();
        let mut new_modules = Vec::new();

        for (i, module_def) in full_patch.modules.iter().enumerate() {
            if self.selected_modules.contains(&i) {
                let new_id = new_modules.len();
                old_id_to_new_id.insert(i, new_id);
                new_modules.push(module_def.clone());
            }
        }

        // 2. Collect cables where BOTH ends are selected, and REMAP IDs
        for cable in full_patch.cables {
            let src_idx = cable.from_module as usize;
            let dst_idx = cable.to_module as usize;

            if let (Some(&new_src), Some(&new_dst)) =
                (old_id_to_new_id.get(&src_idx), old_id_to_new_id.get(&dst_idx))
            {
                let mut new_cable = cable.clone();
                new_cable.from_module = new_src as u32; // Patch uses u64 for IDs? struct says u64
                new_cable.to_module = new_dst as u32;
                cables.push(new_cable);
            }
        }

        let selection_patch = Patch { name: "Selection".to_string(), modules: new_modules, cables };

        serde_json::to_string_pretty(&selection_patch).ok()
    }

    pub fn paste_from_text(&mut self, text: String, target_pos: Option<(usize, usize)>) {
        // 1. Deserialize
        let mut patch: Patch = match serde_json::from_str(&text) {
            Ok(p) => p,
            Err(_) => {
                self.status_msg = "Clipboard does not contain valid patch data".to_string();
                return;
            }
        };

        if patch.modules.is_empty() {
            self.status_msg = "Clipboard patch is empty".to_string();
            return;
        }

        // 2. Normalize positions (find min row/hp)
        let mut min_row = usize::MAX;
        let mut min_hp = usize::MAX;

        for m in &patch.modules {
            if m.row < min_row {
                min_row = m.row;
            }
            if m.position < min_hp {
                min_hp = m.position;
            }
        }

        // Normalize to (0,0) relative
        for m in &mut patch.modules {
            m.row = m.row.saturating_sub(min_row);
            m.position = m.position.saturating_sub(min_hp);
        }

        // 3. Calculate target position
        let engine_arc = self.engine.clone();
        let mut engine = engine_arc.lock().unwrap();
        let num_modules_before = engine.num_modules();

        let (start_row, start_hp) = if let Some((t_row, t_hp)) = target_pos {
            (t_row, t_hp)
        } else {
            // Default placement (below existing)
            let mut max_row = 0;
            let mut max_height_in_last_row = 0;

            for (r, _) in engine.module_positions.iter() {
                if *r > max_row {
                    max_row = *r;
                    max_height_in_last_row = 1;
                } else if *r == max_row {
                    max_height_in_last_row = 1;
                }
            }

            let r =
                if engine.modules().is_empty() { 0 } else { max_row + max_height_in_last_row + 1 };
            (r, 0)
        };

        // 4. Serialize back to string for loader
        if let Ok(json) = serde_json::to_string(&patch) {
            if rack2_loader::load_from_json_offset(&json, &mut engine, start_row, start_hp).is_ok()
            {
                let num_modules_after = engine.num_modules();
                self.selected_modules.clear();
                for i in num_modules_before..num_modules_after {
                    self.selected_modules.insert(i);
                }
                self.status_msg = "Pasted selection".to_string();
                self.is_dirty = true;
            } else {
                self.status_msg = "Failed to load pasted patch".to_string();
            }
        }
    }

    pub fn duplicate_selection(&mut self, with_cables: bool) {
        if self.selected_modules.is_empty() {
            return;
        }

        // 1. Copy (get JSON)
        if let Some(json) = self.copy_selection() {
            // 2. Deserialize to modify if needed (e.g. strip cables if !with_cables)
            // But copy_selection already copies cables between selected modules.
            // If with_cables is false, we should remove cables from the JSON/Patch.

            let mut patch: Patch = serde_json::from_str(&json).unwrap();

            if !with_cables {
                patch.cables.clear();
            }

            // 3. Paste (using logic to place efficiently)
            // For duplication, VCV Rack usually places them shifted slightly or below.
            // If we use `paste_from_text` with None, it places below.
            // Let's use that for now.
            // Or if we want "smart duplicate" (shift right if space, else down), that's more complex.
            // Standard "Paste" logic puts it at the bottom.
            // Let's stick to standard paste logic for now.

            // Re-serialize
            let new_json = serde_json::to_string(&patch).unwrap();
            self.paste_from_text(new_json, None);
            self.status_msg = "Duplicated selection".to_string();
        }
    }

    pub fn select_all(&mut self) {
        let engine = self.engine.lock().unwrap();
        let count = engine.num_modules();
        drop(engine);

        self.selected_modules.clear();
        for i in 0..count {
            self.selected_modules.insert(i);
        }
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
                    self.is_dirty = true;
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
                    self.is_dirty = true;
                } else {
                    self.status_msg = "Redo failed to load state".to_string();
                }
            } else {
                self.status_msg = "Nothing to redo".to_string();
            }
        }
    }

    pub fn delete_selection(&mut self) {
        let engine_arc = self.engine.clone();
        let mut engine = engine_arc.lock().unwrap();
        if self.selected_modules.is_empty() {
            return;
        }

        // Push undo
        let patch = engine.to_patch();
        if let Ok(json) = serde_json::to_string(&patch) {
            self.undo_manager.push_state(json, "delete selection".to_string());
        }

        // Convert set to sorted vec (descending) to avoid index shift issues
        let mut indices: Vec<usize> = self.selected_modules.iter().cloned().collect();
        indices.sort_by(|a, b| b.cmp(a));

        for idx in indices {
            engine.remove_module(idx);
        }

        self.selected_modules.clear();
        self.is_dirty = true;
        self.status_msg = "Deleted selection".to_string();
    }

    pub fn initialize_selection(&mut self) {
        if self.selected_modules.is_empty() {
            return;
        }

        // Push undo state
        {
            let engine = self.engine.lock().unwrap();
            let patch = engine.to_patch();
            if let Ok(json) = serde_json::to_string(&patch) {
                self.undo_manager.push_state(json, "initialize selection".to_string());
            }
        }

        let mut engine = self.engine.lock().unwrap();
        let mut changed = false;

        for &idx in &self.selected_modules {
            if let Some(module) = engine.modules_mut().get_mut(idx) {
                let kind = module.name().to_string();
                if let Some(default_module) = rack2_loader::create_module(&kind) {
                    for i in 0..module.num_params() {
                        let default_val = default_module.get_param(i);
                        if (module.get_param(i) - default_val).abs() > 0.0001 {
                            module.set_param(i, default_val);
                            changed = true;
                        }
                    }
                }
            }
        }

        if changed {
            self.is_dirty = true;
            self.status_msg = "Initialized selection".to_string();
        }
    }

    pub fn randomize_selection(&mut self) {
        if self.selected_modules.is_empty() {
            return;
        }

        // Push undo state
        {
            let engine = self.engine.lock().unwrap();
            let patch = engine.to_patch();
            if let Ok(json) = serde_json::to_string(&patch) {
                self.undo_manager.push_state(json, "randomize selection".to_string());
            }
        }

        let mut engine = self.engine.lock().unwrap();
        let mut rng = rand::rng();
        let mut changed = false;

        for &idx in &self.selected_modules {
            if let Some(module) = engine.modules_mut().get_mut(idx) {
                for i in 0..module.num_params() {
                    let range = module.param_range(i);
                    let min = *range.start();
                    let max = *range.end();
                    let val = rng.random_range(min..=max);
                    module.set_param(i, val);
                    changed = true;
                }
            }
        }

        if changed {
            self.is_dirty = true;
            self.status_msg = "Randomized selection".to_string();
        }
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
        self.is_dirty = true;
        self.status_msg = "Cleared cables".to_string();
    }

    pub fn disconnect_selection(&mut self) {
        let engine_arc = self.engine.clone();
        let mut engine = engine_arc.lock().unwrap();
        if self.selected_modules.is_empty() {
            return;
        }

        let cables = engine.cables().to_vec();
        let mut indices_to_remove = Vec::new();

        for (i, cable) in cables.iter().enumerate() {
            let from_mod = cable.from_module as usize;
            let to_mod = cable.to_module as usize;

            if self.selected_modules.contains(&from_mod) || self.selected_modules.contains(&to_mod)
            {
                indices_to_remove.push(i);
            }
        }

        if indices_to_remove.is_empty() {
            return;
        }

        // Push undo state
        let patch = engine.to_patch();
        if let Ok(json) = serde_json::to_string(&patch) {
            self.undo_manager.push_state(json, "disconnect cables".to_string());
        }

        // Remove in reverse order to preserve indices
        indices_to_remove.sort_by(|a, b| b.cmp(a));
        for idx in indices_to_remove {
            engine.remove_cable(idx);
        }

        self.is_dirty = true;
        self.status_msg = "Disconnected cables".to_string();
    }

    pub fn bypass_selection(&mut self) {
        if self.selected_modules.is_empty() {
            return;
        }

        let mut engine = self.engine.lock().unwrap();

        // Determine target state
        let mut any_active = false;
        for &idx in &self.selected_modules {
            if !engine.is_bypassed(idx) {
                any_active = true;
                break;
            }
        }

        let target_bypass = any_active; // If any is active (not bypassed), we want to bypass all.

        for &idx in &self.selected_modules {
            engine.set_bypassed(idx, target_bypass);
        }

        drop(engine);
        self.push_undo_state("bypass selection");
        self.is_dirty = true;
        self.status_msg = if target_bypass {
            "Bypassed selection".to_string()
        } else {
            "Unbypassed selection".to_string()
        };
    }

    pub fn deselect_all(&mut self) {
        self.selected_modules.clear();
        self.selected_cable = None;
    }
}

impl eframe::App for RackApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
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
        static mut LAST_AUTOSAVE: f64 = 0.0;
        unsafe {
            if now - LAST_AUTOSAVE > 15.0 {
                self.save_autosave();
                LAST_AUTOSAVE = now;
            }
        }

        // Handle global shortcuts
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F11)) {
            let fullscreen = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!fullscreen));
        }

        // Update Title
        let filename = self
            .current_path
            .as_ref()
            .and_then(|p| p.file_stem())
            .and_then(|s| s.to_str())
            .unwrap_or("Untitled");

        let dirty_marker = if self.is_dirty { " *" } else { "" };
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
                        selected_cable: &mut self.selected_cable,
                        is_dirty: &mut self.is_dirty,
                        visual_positions: &visual_positions,
                        undo_param_change: &mut undo_param_change,
                        show_tooltips: self.show_tooltips,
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
                            self.is_dirty = true;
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
                                        self.selected_cable = Some(i);
                                        if !ui.input(|i| i.modifiers.shift) {
                                            self.selected_modules.clear();
                                        }
                                    }
                                }
                            }

                            let is_selected = self.selected_cable == Some(i);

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
                            self.selected_modules.clear();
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
                                        self.selected_modules.insert(i);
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

    fn save(&mut self, _storage: &mut dyn eframe::Storage) {
        self.save_settings();
    }
}

#[cfg(test)]
#[path = "app.test.rs"]
mod tests;
