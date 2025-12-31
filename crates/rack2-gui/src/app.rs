use crate::constants::{HP_WIDTH, ROW_HEIGHT};
use crate::menu::show_menu_bar;
use crate::module_renderer::draw_module;
use crate::types::{CableAction, DragState, ModuleDragState, RenderContext};
use directories::UserDirs;
use eframe::egui::{self, Color32, Key, Pos2, Stroke};
use midir::{Ignore, MidiInput, MidiInputConnection};
use rack2_audio::{realtime::CpalBackend, AudioBackend};
use rack2_core::{graph::Graph, patch::Patch};
use rack2_dsp::midi::{MidiMessage, MIDI_BUS};
use rack2_engine::Engine;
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
}

fn default_frame_rate() -> f32 {
    60.0
}

impl Default for AppSettings {
    fn default() -> Self {
        Self { recent_files: Vec::new(), ui_scale: 0.0, frame_rate_limit: 60.0 }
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

    pub fn load_patch(&mut self, path: PathBuf) {
        let mut engine = self.engine.lock().unwrap();
        engine.clear();

        if let Ok(content) = fs::read_to_string(&path) {
            if let Ok(_) = rack2_loader::load_from_json(&content, &mut *engine) {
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
            for (_, (r, _)) in engine.module_positions.iter().enumerate() {
                if *r > max_row {
                    max_row = *r;
                }
            }

            // Add extra height from modules in that row
            let mut max_height_in_last_row = 0;
            for (_i, (r, _)) in engine.module_positions.iter().enumerate() {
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

            if let Ok(_) = rack2_loader::load_from_json_offset(&content, &mut *engine, start_row, 0)
            {
                self.is_dirty = true;
                self.status_msg = "Imported selection".to_string();
            } else {
                self.status_msg = "Failed to parse selection".to_string();
            }
        } else {
            self.status_msg = "Failed to read selection file".to_string();
        }
    }

    fn _copy_selection_old(&self) -> Option<String> {
        let engine = self.engine.lock().unwrap();
        let full_patch = engine.to_patch();
        drop(engine); // Unlock early

        if self.selected_modules.is_empty() {
            return None;
        }

        let mut modules = Vec::new();
        let mut cables = Vec::new();

        // 1. Collect selected modules
        for module_def in full_patch.modules {
            if self.selected_modules.contains(&(module_def.id as usize)) {
                modules.push(module_def);
            }
        }

        // 2. Collect cables where BOTH ends are selected
        for cable in full_patch.cables {
            let src_selected = self.selected_modules.contains(&(cable.from_module as usize));
            let dst_selected = self.selected_modules.contains(&(cable.to_module as usize));

            if src_selected && dst_selected {
                cables.push(cable);
            }
        }

        let selection_patch = Patch { name: "Selection".to_string(), modules, cables };

        serde_json::to_string_pretty(&selection_patch).ok()
    }

    fn _paste_from_text_old(&mut self, text: String) {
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

        // Avoid underflow if empty (checked above)
        for m in &mut patch.modules {
            m.row = m.row.saturating_sub(min_row);
            m.position = m.position.saturating_sub(min_hp);
        }

        // 3. Calculate target position
        let engine_arc = self.engine.clone();
        let mut engine = engine_arc.lock().unwrap();
        let num_modules_before = engine.num_modules();

        let mut max_row = 0;
        let mut max_height_in_last_row = 0;

        // Find bottom-most module
        for (_, (r, _)) in engine.module_positions.iter().enumerate() {
            if *r > max_row {
                max_row = *r;
                max_height_in_last_row = 1; // Default height
            } else if *r == max_row {
                max_height_in_last_row = 1;
            }
        }

        let start_row =
            if engine.modules().is_empty() { 0 } else { max_row + max_height_in_last_row + 1 };

        // 4. Serialize back to string for loader
        if let Ok(json) = serde_json::to_string(&patch) {
            if let Ok(_) = rack2_loader::load_from_json_offset(&json, &mut *engine, start_row, 0) {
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

    pub fn save_autosave(&self) {
        if let Some(path) = Self::get_autosave_path() {
            let engine = self.engine.lock().unwrap();
            let patch = engine.to_patch();
            if let Ok(json) = serde_json::to_string_pretty(&patch) {
                let _ = fs::write(path, json);
            }
        }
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

        // Apply UI scale
        if ui_scale > 0.0 {
            cc.egui_ctx.set_pixels_per_point(ui_scale);
        }

        // Try to load autosave first
        let mut current_path = None;
        let mut status_msg = "Running".to_string();
        let mut loaded = false;
        let mut is_dirty = false;

        if let Some(autosave_path) = Self::get_autosave_path() {
            if autosave_path.exists() {
                if let Ok(content) = fs::read_to_string(&autosave_path) {
                    if let Ok(_) = rack2_loader::load_from_json(&content, &mut engine) {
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
                    let name = midi_in.port_name(port).unwrap_or("Unknown".to_string());
                    midi_port_name = format!("Connected: {}", name);

                    let conn = midi_in.connect(
                        port,
                        "rack2-rust-in",
                        move |_stamp, message, _| {
                            if message.len() >= 3 {
                                let status = message[0] & 0xF0;
                                let data1 = message[1];
                                let data2 = message[2];

                                let msg = match status {
                                    0x90 => {
                                        Some(MidiMessage::NoteOn { note: data1, velocity: data2 })
                                    }
                                    0x80 => Some(MidiMessage::NoteOff { note: data1 }),
                                    0xB0 => Some(MidiMessage::Cc { cc: data1, value: data2 }),
                                    _ => None,
                                };

                                if let Some(m) = msg {
                                    let _ = MIDI_BUS.0.send(m);
                                }
                            }
                        },
                        (),
                    );

                    if let Ok(c) = conn {
                        midi_in_conn = Some(c);
                    } else {
                        midi_port_name = format!("Failed to connect to {}", name);
                    }
                } else {
                    midi_port_name = "No MIDI ports found".to_string();
                }
            }
            Err(e) => {
                midi_port_name = format!("MIDI Init Error: {}", e);
            }
        }

        Self {
            engine,
            _backend: Some(backend),
            status_msg,
            current_path,
            is_dirty,
            app_name: "Rack 2 Rust".to_string(),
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
        }
    }

    #[allow(dead_code)]
    pub fn push_undo_state(&mut self, action_name: &str) {
        let engine = self.engine.lock().unwrap();
        let patch = engine.to_patch();
        if let Ok(json) = serde_json::to_string(&patch) {
            self.undo_manager.push_state(json, action_name.to_string());
        }
    }

    #[allow(dead_code)]
    pub fn push_undo_state_from_patch(
        &mut self,
        patch: &rack2_core::patch::Patch,
        action_name: &str,
    ) {
        if let Ok(json) = serde_json::to_string(patch) {
            self.undo_manager.push_state(json, action_name.to_string());
        }
    }

    pub fn undo(&mut self) {
        let mut engine = self.engine.lock().unwrap();
        let current_patch = engine.to_patch();

        if let Ok(current_json) = serde_json::to_string(&current_patch) {
            if let Some((prev_json, action_name)) = self.undo_manager.undo(current_json) {
                // Restore state
                engine.clear();
                if let Ok(_) = rack2_loader::load_from_json(&prev_json, &mut *engine) {
                    self.status_msg = format!("Undone {}", action_name);
                    self.is_dirty = true;
                } else {
                    self.status_msg = "Undo failed".to_string();
                }
            } else {
                self.status_msg = "Nothing to undo".to_string();
            }
        }
    }

    pub fn redo(&mut self) {
        let mut engine = self.engine.lock().unwrap();
        let current_patch = engine.to_patch();

        if let Ok(current_json) = serde_json::to_string(&current_patch) {
            if let Some((next_json, action_name)) = self.undo_manager.redo(current_json) {
                engine.clear();
                if let Ok(_) = rack2_loader::load_from_json(&next_json, &mut *engine) {
                    self.status_msg = format!("Redone {}", action_name);
                    self.is_dirty = true;
                } else {
                    self.status_msg = "Redo failed".to_string();
                }
            } else {
                self.status_msg = "Nothing to redo".to_string();
            }
        }
    }

    pub fn select_all(&mut self) {
        let engine = self.engine.lock().unwrap();
        let num_modules = engine.num_modules();
        drop(engine);

        self.selected_modules.clear();
        for i in 0..num_modules {
            self.selected_modules.insert(i);
        }
    }

    pub fn deselect_all(&mut self) {
        self.selected_modules.clear();
    }

    pub fn delete_selection(&mut self) {
        if self.selected_modules.is_empty() {
            return;
        }

        // 1. Save state for undo
        let mut engine = self.engine.lock().unwrap();
        let patch = engine.to_patch();
        if let Ok(json) = serde_json::to_string(&patch) {
            self.undo_manager.push_state(json, "delete selection".to_string());
        }

        // 2. Sort selected indices in descending order to avoid index shift issues
        let mut indices: Vec<usize> = self.selected_modules.iter().cloned().collect();
        indices.sort_by(|a, b| b.cmp(a));

        // 3. Remove modules
        for index in indices {
            engine.remove_module(index);
        }

        // 4. Clear selection and update status
        self.selected_modules.clear();
        self.status_msg = "Deleted selection".to_string();
        self.is_dirty = true;
    }

    pub fn initialize_selection(&mut self) {
        if self.selected_modules.is_empty() {
            return;
        }

        let mut engine = self.engine.lock().unwrap();

        // Save state for undo
        let patch = engine.to_patch();
        if let Ok(json) = serde_json::to_string(&patch) {
            self.undo_manager.push_state(json, "initialize selection".to_string());
        }

        for &mod_idx in &self.selected_modules {
            if let Some(module) = engine.get_module_mut(mod_idx) {
                let name = module.name();
                if let Some(default_module) = rack2_loader::create_module(name) {
                    for i in 0..module.num_params() {
                        let val = default_module.get_param(i);
                        module.set_param(i, val);
                    }
                }
            }
        }
        self.status_msg = "Initialized selected modules".to_string();
        self.is_dirty = true;
    }

    pub fn randomize_selection(&mut self) {
        if self.selected_modules.is_empty() {
            return;
        }

        let mut engine = self.engine.lock().unwrap();

        // Save state for undo
        let patch = engine.to_patch();
        if let Ok(json) = serde_json::to_string(&patch) {
            self.undo_manager.push_state(json, "randomize selection".to_string());
        }

        use rand::Rng;
        let mut rng = rand::rng();

        for &mod_idx in &self.selected_modules {
            if let Some(module) = engine.get_module_mut(mod_idx) {
                for i in 0..module.num_params() {
                    // Use param_range from Module trait
                    let range = module.param_range(i);
                    let val = rng.random_range(range);
                    module.set_param(i, val);
                }
            }
        }
        self.status_msg = "Randomized selected modules".to_string();
        self.is_dirty = true;
    }

    pub fn copy_selection(&self) -> Option<String> {
        let engine = self.engine.lock().unwrap();
        let full_patch = engine.to_patch();
        drop(engine); // Unlock early

        if self.selected_modules.is_empty() {
            return None;
        }

        let mut modules = Vec::new();
        let mut cables = Vec::new();

        // 1. Collect selected modules
        for module_def in full_patch.modules {
            if self.selected_modules.contains(&(module_def.id as usize)) {
                modules.push(module_def);
            }
        }

        // 2. Collect cables where BOTH ends are selected
        for cable in full_patch.cables {
            let src_selected = self.selected_modules.contains(&(cable.from_module as usize));
            let dst_selected = self.selected_modules.contains(&(cable.to_module as usize));

            if src_selected && dst_selected {
                cables.push(cable);
            }
        }

        let selection_patch = Patch { name: "Selection".to_string(), modules, cables };

        serde_json::to_string_pretty(&selection_patch).ok()
    }

    pub fn duplicate_selection(&mut self, with_cables: bool) {
        let engine_arc = self.engine.clone();
        let mut engine = engine_arc.lock().unwrap();
        let full_patch = engine.to_patch();
        // Keep engine locked for paste_with_engine

        if self.selected_modules.is_empty() {
            self.status_msg = "No modules selected".to_string();
            return;
        }

        let mut modules = Vec::new();
        let mut cables = Vec::new();

        // 1. Collect selected modules
        for module_def in full_patch.modules {
            if self.selected_modules.contains(&(module_def.id as usize)) {
                modules.push(module_def);
            }
        }

        // 2. Collect cables if requested
        if with_cables {
            for cable in full_patch.cables {
                let src_selected = self.selected_modules.contains(&(cable.from_module as usize));
                let dst_selected = self.selected_modules.contains(&(cable.to_module as usize));

                if src_selected && dst_selected {
                    cables.push(cable);
                }
            }
        }

        let selection_patch = Patch { name: "Selection".to_string(), modules, cables };

        if let Ok(json) = serde_json::to_string(&selection_patch) {
            self.paste_with_engine(&mut engine, json, None);
            if with_cables {
                self.status_msg = "Duplicated with cables".to_string();
            } else {
                self.status_msg = "Duplicated".to_string();
            }
        }
    }

    pub fn paste_from_text(&mut self, text: String, target_pos: Option<(usize, usize)>) {
        let engine_arc = self.engine.clone();
        let mut engine = engine_arc.lock().unwrap();
        self.paste_with_engine(&mut engine, text, target_pos);
    }

    pub fn paste_with_engine(
        &mut self,
        engine: &mut Engine,
        text: String,
        target_pos: Option<(usize, usize)>,
    ) {
        // 1. Deserialize to check validity
        if let Ok(patch) = serde_json::from_str::<Patch>(&text) {
            if patch.modules.is_empty() {
                self.status_msg = "Clipboard patch is empty".to_string();
                return;
            }
        } else {
            self.status_msg = "Clipboard does not contain valid patch data".to_string();
            return;
        }

        let num_modules_before = engine.num_modules();

        // 3. Load modules at a temporary, far-away location (Row 10000)
        // This allows us to instantiate them, get their widths, and determine layout
        // without disturbing the existing modules or triggering collision shifts prematurely.
        if let Ok(_) = rack2_loader::load_from_json_offset(&text, engine, 10000, 0) {
            let num_modules_after = engine.num_modules();

            // 4. Collect info about new modules
            // We need to know their "original" intended positions (subtracting the 10000 offset)
            struct NewModuleInfo {
                index: usize,
                original_row: usize,
                original_hp: usize,
                width: usize,
            }

            let mut new_modules = Vec::new();
            let mut min_row = usize::MAX;
            let mut min_hp = usize::MAX;

            for i in num_modules_before..num_modules_after {
                let (r, hp) = engine.module_positions[i];
                let width = engine.modules()[i].hp();
                // Recover original row
                let original_row = r.saturating_sub(10000);

                if original_row < min_row {
                    min_row = original_row;
                }
                if hp < min_hp {
                    min_hp = hp;
                }

                new_modules.push(NewModuleInfo { index: i, original_row, original_hp: hp, width });
            }

            // 5. Find valid placement
            if let Some((target_row, target_hp)) = target_pos {
                // MOUSE PASTE: Shift to target position
                for new_mod in &new_modules {
                    let rel_row = new_mod.original_row.saturating_sub(min_row);
                    let rel_hp = new_mod.original_hp.saturating_sub(min_hp);

                    let final_row = target_row + rel_row;
                    let final_hp = target_hp + rel_hp;

                    engine.set_module_position(new_mod.index, final_row, final_hp);
                }
            } else {
                // DUPLICATE / AUTO PASTE
                let mut hp_shift = 0;
                let mut valid = false;

                // Safety limit
                while !valid && hp_shift < 10000 {
                    valid = true;
                    let mut max_collision_end = 0;

                    for new_mod in &new_modules {
                        let target_row = new_mod.original_row;
                        let target_hp = new_mod.original_hp + hp_shift;
                        let target_width = new_mod.width;

                        // Check against OLD modules
                        for old_idx in 0..num_modules_before {
                            let (old_row, old_hp) = engine.module_positions[old_idx];

                            if old_row == target_row {
                                let old_width = engine.modules()[old_idx].hp();

                                // Interval intersection: [start1, end1) vs [start2, end2)
                                let start1 = target_hp;
                                let end1 = target_hp + target_width;
                                let start2 = old_hp;
                                let end2 = old_hp + old_width;

                                if start1 < end2 && start2 < end1 {
                                    // Collision
                                    valid = false;
                                    // We need to shift so that start1 >= end2
                                    // original_hp + new_shift >= end2
                                    // new_shift >= end2 - original_hp
                                    let needed_shift = end2.saturating_sub(new_mod.original_hp);
                                    if needed_shift > max_collision_end {
                                        max_collision_end = needed_shift;
                                    }
                                }
                            }
                        }
                        if !valid {
                            break;
                        }
                    }

                    if !valid {
                        if max_collision_end > hp_shift {
                            hp_shift = max_collision_end;
                        } else {
                            hp_shift += 1;
                        }
                    }
                }

                // Move modules to final positions
                for new_mod in &new_modules {
                    engine.set_module_position(
                        new_mod.index,
                        new_mod.original_row,
                        new_mod.original_hp + hp_shift,
                    );
                }
            }

            // 7. Update Selection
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
                    let mut visual_positions = engine.module_positions.clone();

                    let mut cable_actions = Vec::new();

                    // Handle ESC to cancel module drag
                    if self.module_drag.is_some() && ui.input(|i| i.key_pressed(Key::Escape)) {
                        self.module_drag = None;
                    }

                    // Check for delete key
                    if let Some(drag) = &self.module_drag {
                        if ui.input(|i| {
                            i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace)
                        }) {
                            // Save state before deleting
                            let patch = engine.to_patch();
                            // Push undo state using a helper that doesn't lock engine again
                            // But `push_undo_state_from_patch` is on `self`, and we have borrowed `self` in `drag`?
                            // Wait, `self.module_drag` is a field. We are in `update` method on `&mut self`.
                            // `engine` is a local variable (MutexGuard).
                            // We can't call `self.push_undo_state_from_patch` because `self` is borrowed?
                            // Actually `self.engine.lock()` borrows `self.engine`.
                            // We need to release `self` borrow if we want to call method on `self`.
                            // But we are inside a big closure? No, we are in `update`.

                            // The error was: `let mut engine = self.engine.lock().unwrap();`
                            // Then `self.push_undo_state()` tries to lock `self.engine` again -> DEADLOCK or Error.
                            // `push_undo_state_from_patch` just uses `self.undo_manager`.
                            // So we need to call `self.undo_manager.push_state(json)`.
                            // But `self.undo_manager` is on `self`.
                            // We can access `self.undo_manager` if we don't have a mutable borrow on `self` conflicting with `engine` lock?
                            // `engine` is `self.engine`. `undo_manager` is `self.undo_manager`. Distinct fields.
                            // But Rust borrow checker might see `self` borrow.
                            // Let's see: `let mut engine = self.engine.lock().unwrap();` borrows `self.engine` (or `self`?).
                            // If we use `self.undo_manager`, it should be fine due to splitting borrows,
                            // UNLESS we are calling a method on `self`.

                            if let Ok(json) = serde_json::to_string(&patch) {
                                self.undo_manager.push_state(json, "delete module".to_string());
                            }

                            engine.remove_module(drag.index);
                            self.module_drag = None;
                            self.is_dirty = true;
                        }
                    }

                    // Logic to resolve drag collisions and calculate valid drop spot
                    let mut drop_spot = None; // (row, hp)

                    if let Some(d_idx) = self.module_drag.as_ref().map(|d| d.index) {
                        if let Some(drag) = &self.module_drag {
                            let mouse_pos =
                                ui.input(|i| i.pointer.hover_pos()).unwrap_or(start_pos);
                            let new_pos = mouse_pos + drag.offset;
                            let rel_pos = new_pos - start_pos;
                            let snap_hp = (rel_pos.x / hp_width).round().max(0.0) as usize;
                            let snap_row = (rel_pos.y / row_height).round().max(0.0) as usize;

                            let drag_w = engine.modules()[d_idx].hp();

                            // 1. Collect modules in the target row (excluding dragged)
                            let mut row_modules: Vec<(usize, usize, usize)> = visual_positions
                                .iter()
                                .enumerate()
                                .filter(|(i, (r, _))| *i != d_idx && *r == snap_row)
                                .map(|(i, (_, p))| (i, *p, engine.modules()[i].hp()))
                                .collect();

                            // Sort by HP position
                            row_modules.sort_by_key(|k| k.1);

                            // 2. Determine Insertion Point (Push Start) based on Midpoint
                            let mut push_start_idx = row_modules.len();
                            for (idx, (_mod_idx, hp, w)) in row_modules.iter().enumerate() {
                                let center_hp = *hp as f32 + *w as f32 / 2.0;
                                if (snap_hp as f32) < center_hp {
                                    push_start_idx = idx;
                                    break;
                                }
                            }

                            // 3. Constrain Drop HP (Prevent overlap with left neighbor)
                            let mut valid_hp = snap_hp;
                            if push_start_idx > 0 {
                                let (_, prev_hp, prev_w) = row_modules[push_start_idx - 1];
                                if valid_hp < prev_hp + prev_w {
                                    valid_hp = prev_hp + prev_w;
                                }
                            }

                            drop_spot = Some((snap_row, valid_hp));

                            // 4. Apply Push to visual_positions
                            let mut current_frontier = valid_hp + drag_w;
                            for i in push_start_idx..row_modules.len() {
                                let (mod_idx, hp, w) = row_modules[i];
                                if hp < current_frontier {
                                    visual_positions[mod_idx] = (snap_row, current_frontier);
                                    current_frontier += w;
                                } else {
                                    // No more collisions, but we must update current_frontier for checking next
                                    current_frontier = hp + w;
                                }
                            }
                        }
                    }

                    // Calculate content size based on VISUAL positions
                    let mut max_hp = 0;
                    let mut max_row = 0;
                    for (i, (row, hp)) in visual_positions.iter().enumerate() {
                        if i < engine.modules().len() {
                            let w = engine.modules()[i].hp();
                            if *row > max_row {
                                max_row = *row;
                            }
                            if hp + w > max_hp {
                                max_hp = hp + w;
                            }
                        }
                    }
                    // Ensure drop spot is covered
                    if let Some((r, h)) = drop_spot {
                        if let Some(d_idx) = self.module_drag.as_ref().map(|d| d.index) {
                            let w = engine.modules()[d_idx].hp();
                            if r > max_row {
                                max_row = r;
                            }
                            if h + w > max_hp {
                                max_hp = h + w;
                            }
                        }
                    }

                    let content_width = (max_hp as f32 * hp_width).max(800.0) + 100.0;
                    let content_height = ((max_row + 1) as f32 * row_height).max(600.0) + 200.0;

                    let bg_response = ui.allocate_rect(
                        egui::Rect::from_min_size(
                            start_pos,
                            egui::vec2(content_width, content_height),
                        ),
                        egui::Sense::click_and_drag(),
                    );

                    // Background Click - Clear Selection
                    if bg_response.clicked() {
                        self.selected_modules.clear();
                    }

                    // Background Drag - Selection Rectangle
                    if bg_response.drag_started() {
                        if let Some(pos) = bg_response.interact_pointer_pos() {
                            self.selection_drag_start = Some(pos);
                        }
                    }

                    let dragged_idx = self.module_drag.as_ref().map(|d| d.index);
                    let mut undo_param_change = None;
                    let bypass_states = engine.module_bypassed.clone();

                    // Pass 1: Render Non-Dragged Modules using VISUAL POSITIONS
                    for (i, module) in engine.modules_mut().iter_mut().enumerate() {
                        if Some(i) == dragged_idx {
                            continue;
                        }

                        if let Some(&(row, hp)) = visual_positions.get(i) {
                            let pos = start_pos
                                + egui::vec2(hp as f32 * hp_width, row as f32 * row_height);
                            let width = module.hp() as f32 * hp_width;
                            let rect = egui::Rect::from_min_size(
                                pos,
                                egui::vec2(width, row_height - 10.0),
                            );

                            let mut render_ctx = RenderContext {
                                module_drag: &mut self.module_drag,
                                drag_state: &mut self.drag_state,
                                cable_actions: &mut cable_actions,
                                port_locations: &mut port_locations,
                                port_interaction_active: &mut self.port_interaction_active,
                                hovered_port: &mut self.hovered_port,
                                selected_cable: &mut self.selected_cable,
                                drag_success: &mut self.drag_success,
                                cables_snapshot: &cables_snapshot,
                                visual_positions: &visual_positions,
                                zoom,
                                is_dirty: &mut self.is_dirty,
                                undo_param_change: &mut undo_param_change,
                            };

                            let is_bypassed = bypass_states.get(i).copied().unwrap_or(false);
                            draw_module(
                                ui,
                                i,
                                module.as_mut(),
                                rect,
                                false,
                                is_bypassed,
                                &mut render_ctx,
                            );

                            // Draw selection outline if selected
                            if self.selected_modules.contains(&i) {
                                ui.painter().rect_stroke(
                                    rect,
                                    5.0,
                                    egui::Stroke::new(2.0, Color32::from_rgb(0, 255, 255)), // Cyan selection color
                                );
                            }

                            // Handle click to select
                            if ui.input(|inp| inp.pointer.any_click()) {
                                // Check if mouse is within rect
                                if let Some(pos) = ui.input(|inp| inp.pointer.hover_pos()) {
                                    // Check if obscured by another layer (e.g. menu)
                                    let top_layer = ui.ctx().layer_id_at(pos);
                                    let obscured = top_layer != Some(ui.layer_id());

                                    if !obscured && rect.contains(pos) {
                                        let modifiers = ui.input(|inp| inp.modifiers);
                                        if modifiers.shift || modifiers.ctrl {
                                            // Toggle selection
                                            if self.selected_modules.contains(&i) {
                                                self.selected_modules.remove(&i);
                                            } else {
                                                self.selected_modules.insert(i);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // Pass 2: Render Dragged Module
                    if let Some(d_idx) = dragged_idx {
                        if let Some(drag) = &self.module_drag {
                            // Calculate Position
                            let mouse_pos =
                                ui.input(|i| i.pointer.hover_pos()).unwrap_or(start_pos);
                            let new_pos = mouse_pos + drag.offset;

                            // Use Drop Spot from logic above for Highlight
                            let (snap_row, snap_hp) = drop_spot.unwrap_or((0, 0));

                            // Draw Highlight at Snap Position
                            let module = &mut engine.modules_mut()[d_idx];
                            let width = module.hp() as f32 * hp_width;
                            let snap_rect = egui::Rect::from_min_size(
                                start_pos
                                    + egui::vec2(
                                        snap_hp as f32 * hp_width,
                                        snap_row as f32 * row_height,
                                    ),
                                egui::vec2(width, row_height - 10.0),
                            );

                            ui.painter().rect_filled(
                                snap_rect,
                                5.0,
                                Color32::from_rgba_premultiplied(255, 255, 255, 50),
                            );

                            // Draw Module at dragged position
                            let drag_rect = egui::Rect::from_min_size(
                                new_pos,
                                egui::vec2(width, row_height - 10.0),
                            );

                            let mut render_ctx = RenderContext {
                                module_drag: &mut self.module_drag,
                                drag_state: &mut self.drag_state,
                                cable_actions: &mut cable_actions,
                                port_locations: &mut port_locations,
                                port_interaction_active: &mut self.port_interaction_active,
                                hovered_port: &mut self.hovered_port,
                                selected_cable: &mut self.selected_cable,
                                drag_success: &mut self.drag_success,
                                cables_snapshot: &cables_snapshot,
                                visual_positions: &visual_positions,
                                zoom,
                                is_dirty: &mut self.is_dirty,
                                undo_param_change: &mut undo_param_change,
                            };

                            let is_bypassed = bypass_states.get(d_idx).copied().unwrap_or(false);
                            draw_module(
                                ui,
                                d_idx,
                                module.as_mut(),
                                drag_rect,
                                true,
                                is_bypassed,
                                &mut render_ctx,
                            );

                            // Handle Release
                            if ui.input(|i| i.pointer.any_released()) {
                                // Save state before moving module
                                let patch = engine.to_patch();
                                if let Ok(json) = serde_json::to_string(&patch) {
                                    self.undo_manager.push_state(json, "move module".to_string());
                                }

                                // Apply Move
                                engine.set_module_position(d_idx, snap_row, snap_hp);
                                self.module_drag = None;

                                // Mark as dirty instead of auto-saving
                                self.is_dirty = true;
                                self.status_msg = "Unsaved changes".to_string();
                            }
                        }
                    }

                    // Handle requested undo from module renderer (for knob turns)
                    if let Some((mod_idx, param_idx, old_val)) = undo_param_change {
                        let param_name = engine.modules()[mod_idx].param_name(param_idx);

                        let mut patch = engine.to_patch();
                        if let Some(module) = patch.modules.get_mut(mod_idx) {
                            module.params.insert(param_name, old_val);
                        }
                        if let Ok(json) = serde_json::to_string(&patch) {
                            self.undo_manager.push_state(json, "move knob".to_string());
                        }
                    }

                    // Pass 3: Draw Cables
                    self.cable_hovered = false;
                    let mut closest_cable_idx = None;
                    let mut min_dist = 20.0; // Hit threshold
                    let pointer_pos = ui.input(|i| i.pointer.hover_pos());

                    // First pass: Find closest cable to mouse
                    if let Some(mouse_pos) = pointer_pos {
                        if self.drag_state.is_none()
                            && self.module_drag.is_none()
                            && !self.port_interaction_active
                            && !ui.ctx().is_using_pointer()
                        {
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

                                if let (Some(start), Some(end)) = (from_pos, to_pos) {
                                    let c1 = *start + egui::vec2(0.0, 50.0 * zoom);
                                    let c2 = *end + egui::vec2(0.0, -50.0 * zoom);

                                    // Create bezier for hit testing
                                    let bezier = egui::epaint::CubicBezierShape::from_points_stroke(
                                        [*start, c1, c2, *end],
                                        false,
                                        Color32::TRANSPARENT,
                                        Stroke::default(),
                                    );

                                    // Precise hit test using flattened points
                                    for p in bezier.flatten(Some(1.0)) {
                                        let d = p.distance(mouse_pos);
                                        if d < min_dist {
                                            min_dist = d;
                                            closest_cable_idx = Some(i);
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // Second pass: Draw cables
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

                        if let (Some(start), Some(end)) = (from_pos, to_pos) {
                            let is_selected = self.selected_cable == Some(i);
                            let is_hovered = closest_cable_idx == Some(i);

                            if is_hovered {
                                self.cable_hovered = true;
                            }

                            let color = if is_selected || is_hovered {
                                Color32::YELLOW
                            } else {
                                Color32::from_rgb(100, 200, 100) // Greenish
                            };

                            let width =
                                if is_selected || is_hovered { 4.0 * zoom } else { 2.0 * zoom };

                            let c1 = *start + egui::vec2(0.0, 50.0 * zoom);
                            let c2 = *end + egui::vec2(0.0, -50.0 * zoom);

                            let bezier = egui::epaint::CubicBezierShape::from_points_stroke(
                                [*start, c1, c2, *end],
                                false,
                                Color32::TRANSPARENT,
                                Stroke::new(width, color),
                            );
                            ui.painter().add(bezier);

                            // Handle interactions if hovered
                            if is_hovered && ui.input(|inp| inp.pointer.primary_clicked()) {
                                self.selected_cable = Some(i);
                            }

                            // Handle dragging selected/hovered cable (disconnecting)
                            if is_hovered
                                && ui.input(|inp| inp.pointer.primary_down())
                                && !self.port_interaction_active
                                && !ui.ctx().is_using_pointer()
                            {
                                // Check if we started a drag (delta movement)
                                if ui.input(|inp| inp.pointer.delta().length() > 0.0) {
                                    if let Some(ptr) = pointer_pos {
                                        let dist_to_start = start.distance(ptr);
                                        let dist_to_end = end.distance(ptr);

                                        if dist_to_end < dist_to_start {
                                            // Closer to input (end): Disconnect Input
                                            // Save state before disconnect
                                            let patch = engine.to_patch();
                                            if let Ok(json) = serde_json::to_string(&patch) {
                                                self.undo_manager.push_state(
                                                    json,
                                                    "disconnect cable".to_string(),
                                                );
                                            }

                                            cable_actions.push(CableAction::Remove(i));
                                            self.drag_state = Some(DragState {
                                                from_module: cable.from_module as usize,
                                                from_port: cable.from_port as usize,
                                                from_is_input: false,
                                                original_cable: Some(cable.clone()),
                                            });
                                        } else {
                                            // Closer to output (start): Disconnect Output
                                            // Save state before disconnect
                                            let patch = engine.to_patch();
                                            if let Ok(json) = serde_json::to_string(&patch) {
                                                self.undo_manager.push_state(
                                                    json,
                                                    "disconnect cable".to_string(),
                                                );
                                            }

                                            cable_actions.push(CableAction::Remove(i));
                                            self.drag_state = Some(DragState {
                                                from_module: cable.to_module as usize,
                                                from_port: cable.to_port as usize,
                                                from_is_input: true,
                                                original_cable: Some(cable.clone()),
                                            });
                                        }
                                        self.selected_cable = None; // Deselect after picking up
                                                                    // Mark that we successfully picked up a cable to prevent other interactions this frame
                                        self.port_interaction_active = true;
                                    }
                                }
                            }
                        }
                    }

                    // Draw Dragging Cable
                    if let Some(drag) = &self.drag_state {
                        if let Some(mouse_pos) = ui.input(|i| i.pointer.hover_pos()) {
                            let start = if drag.from_is_input {
                                port_locations.get(&(drag.from_module, true, drag.from_port))
                            } else {
                                port_locations.get(&(drag.from_module, false, drag.from_port))
                            };

                            if let Some(start_pos) = start {
                                let color = Color32::WHITE;
                                let (c1, c2) = if drag.from_is_input {
                                    (
                                        *start_pos + egui::vec2(0.0, -50.0 * zoom),
                                        mouse_pos + egui::vec2(0.0, 50.0 * zoom),
                                    )
                                } else {
                                    (
                                        *start_pos + egui::vec2(0.0, 50.0 * zoom),
                                        mouse_pos + egui::vec2(0.0, -50.0 * zoom),
                                    )
                                };

                                let bezier = egui::epaint::CubicBezierShape::from_points_stroke(
                                    [*start_pos, c1, c2, mouse_pos],
                                    false,
                                    Color32::TRANSPARENT,
                                    Stroke::new(3.0 * zoom, color),
                                );
                                ui.painter().add(bezier);
                            }
                        }

                        if ui.input(|i| i.key_pressed(Key::Escape)) {
                            if let Some(orig) = &drag.original_cable {
                                engine.add_cable(
                                    orig.from_module,
                                    orig.from_port,
                                    orig.to_module,
                                    orig.to_port,
                                );
                            }
                            self.drag_state = None;
                        } else if ui.input(|i| i.pointer.any_released()) {
                            self.drag_state = None;
                            self.drag_success = false;
                        }
                    }

                    // Apply deferred cable actions (MOVED to end of frame to ensure actions from Pass 3 are caught)
                    let mut removals: Vec<usize> = cable_actions
                        .iter()
                        .filter_map(|a| match a {
                            CableAction::Remove(idx) => Some(*idx),
                            _ => None,
                        })
                        .collect();
                    removals.sort_by(|a, b| b.cmp(a));
                    removals.dedup();
                    if !cable_actions.is_empty() {
                        self.is_dirty = true;
                        self.status_msg = "Unsaved changes".to_string();
                    }

                    for idx in removals {
                        engine.remove_cable(idx);
                    }
                    for action in &cable_actions {
                        if let CableAction::Add(fm, fp, tm, tp) = action {
                            let patch = engine.to_patch();
                            if let Ok(json) = serde_json::to_string(&patch) {
                                self.undo_manager.push_state(json, "connect cable".to_string());
                            }
                            engine.add_cable(*fm, *fp, *tm, *tp);
                        }
                    }

                    // Handle Selection Rect
                    if let Some(start) = self.selection_drag_start {
                        let current = ui.input(|i| i.pointer.hover_pos()).unwrap_or(start);
                        let selection_rect = egui::Rect::from_two_pos(start, current);

                        // Draw selection rect
                        ui.painter().rect_stroke(
                            selection_rect,
                            0.0,
                            egui::Stroke::new(
                                1.0,
                                Color32::from_rgba_unmultiplied(0, 255, 255, 100),
                            ),
                        );
                        ui.painter().rect_filled(
                            selection_rect,
                            0.0,
                            Color32::from_rgba_unmultiplied(0, 255, 255, 20),
                        );

                        // Commit selection on release
                        if ui.input(|i| i.pointer.any_released()) {
                            self.selection_drag_start = None;

                            // Find modules in rect
                            let mut new_selection = std::collections::HashSet::new();

                            for (i, (row, hp)) in visual_positions.iter().enumerate() {
                                if i < engine.modules().len() {
                                    let module = &engine.modules()[i];
                                    let width = module.hp() as f32 * hp_width;
                                    let height = row_height - 10.0;
                                    let mod_pos = start_pos
                                        + egui::vec2(
                                            *hp as f32 * hp_width,
                                            *row as f32 * row_height,
                                        );
                                    let mod_rect = egui::Rect::from_min_size(
                                        mod_pos,
                                        egui::vec2(width, height),
                                    );

                                    if selection_rect.intersects(mod_rect) {
                                        new_selection.insert(i);
                                    }
                                }
                            }

                            // Modifiers behavior
                            let modifiers = ui.input(|i| i.modifiers);
                            if modifiers.shift {
                                // Add to selection
                                self.selected_modules.extend(new_selection);
                            } else {
                                // Replace selection
                                self.selected_modules = new_selection;
                            }
                        }
                    }

                    // Handle Scroll to Selection
                    if self.scroll_to_selection {
                        let mut min_pos = egui::Pos2::new(f32::MAX, f32::MAX);
                        let mut max_pos = egui::Pos2::new(f32::MIN, f32::MIN);
                        let mut found = false;

                        // Find bounds of selected modules
                        for (i, (row, hp)) in engine.module_positions.iter().enumerate() {
                            if self.selected_modules.contains(&i) {
                                let module_rect = egui::Rect::from_min_size(
                                    egui::pos2(*hp as f32 * HP_WIDTH, *row as f32 * ROW_HEIGHT),
                                    egui::vec2(HP_WIDTH * 10.0, ROW_HEIGHT), // Approx size
                                );
                                min_pos = min_pos.min(module_rect.min);
                                max_pos = max_pos.max(module_rect.max);
                                found = true;
                            }
                        }

                        if found {
                            let rect = egui::Rect::from_min_max(min_pos, max_pos);
                            ui.scroll_to_rect(rect, None);
                        }
                        self.scroll_to_selection = false;
                    }
                });
        });

        // Request repaint to keep UI responsive, respecting frame rate limit
        let interval = 1.0 / self.frame_rate_limit.max(1.0); // Avoid division by zero
        ctx.request_repaint_after(std::time::Duration::from_secs_f32(interval));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rack2_core::patch::Patch;
    use rack2_dsp::amp::Gain;

    #[test]
    fn test_copy_paste_logic() {
        // Setup engine
        let graph = Graph::default();
        let patch = Patch::default();
        let engine = Arc::new(Mutex::new(Engine::new(graph, patch)));

        // Add a module (manually or via loader helpers)
        {
            let mut engine = engine.lock().unwrap();
            rack2_loader::load_default_patch(&mut engine).unwrap();
            // Default patch has 3 modules: Osc(0), Gain(1), Out(2)
            // And cables: 0:0->1:0, 1:0->2:0
        }

        let mut app = RackApp {
            engine: engine.clone(),
            selected_modules: std::collections::HashSet::new(),
            // Init other required fields with defaults or dummies
            status_msg: String::new(),
            current_path: None,
            is_dirty: false,
            app_name: "Test".to_string(),
            version: "0.0.0".to_string(),
            _backend: None,
            _midi_in: None,
            midi_port_name: String::new(),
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
            recent_files: Vec::new(),
            help_open: false,
            help_title: String::new(),
            help_text: String::new(),
            undo_manager: UndoManager::default(),
            scroll_to_selection: false,
            selection_drag_start: None,
            grid_start_pos: None,
            pending_zoom_to_fit: false,
            ui_scale: 0.0,
            frame_rate_limit: 60.0,
        };

        // Select Oscillator (0) and Gain (1)
        app.selected_modules.insert(0);
        app.selected_modules.insert(1);

        // Copy
        let json = app.copy_selection().expect("Should return JSON");
        println!("Copied JSON: {}", json);

        // Check JSON contains 2 modules and 1 cable (between 0 and 1)
        let patch: Patch = serde_json::from_str(&json).unwrap();
        assert_eq!(patch.modules.len(), 2);
        assert_eq!(patch.cables.len(), 1); // Cable 0->1 should be there. Cable 1->2 should NOT (2 not selected)

        // Paste
        app.paste_from_text(json, None);

        // Check engine has 3 + 2 = 5 modules
        let engine = engine.lock().unwrap();
        assert_eq!(engine.num_modules(), 5);

        // Check new cable exists
        // Original cables: 2. New cables: 1. Total: 3.
        let full_patch = engine.to_patch();
        assert_eq!(full_patch.cables.len(), 3);

        // Check selection updated (should be new modules 3 and 4)
        assert_eq!(app.selected_modules.len(), 2);
        assert!(app.selected_modules.contains(&3));
        assert!(app.selected_modules.contains(&4));
    }

    #[test]
    fn test_duplicate_selection() {
        // Setup engine
        let graph = Graph::default();
        let patch = Patch::default();
        let engine = Arc::new(Mutex::new(Engine::new(graph, patch)));

        // Add 3 modules: Osc(0), Gain(1), Out(2)
        {
            let mut engine = engine.lock().unwrap();
            rack2_loader::load_default_patch(&mut engine).unwrap();
        }

        let mut app = RackApp {
            engine: engine.clone(),
            selected_modules: std::collections::HashSet::new(),
            status_msg: String::new(),
            current_path: None,
            is_dirty: false,
            app_name: "Test".to_string(),
            version: "0.0.0".to_string(),
            _backend: None,
            _midi_in: None,
            midi_port_name: String::new(),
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
            recent_files: Vec::new(),
            help_open: false,
            help_title: String::new(),
            help_text: String::new(),
            undo_manager: UndoManager::default(),
            scroll_to_selection: false,
            selection_drag_start: None,
            grid_start_pos: None,
            pending_zoom_to_fit: false,
            ui_scale: 0.0,
            frame_rate_limit: 60.0,
        };

        // Select Oscillator (0) and Gain (1)
        app.selected_modules.insert(0);
        app.selected_modules.insert(1);

        // Duplicate WITHOUT cables
        app.duplicate_selection(false);

        let engine_guard = engine.lock().unwrap();
        // Should have 3 original + 2 duplicated = 5 modules
        assert_eq!(engine_guard.num_modules(), 5);

        let full_patch = engine_guard.to_patch();
        // Original cables: 2 (0->1, 1->2)
        // Duplicated cables: 0 (since with_cables=false)
        assert_eq!(full_patch.cables.len(), 2);

        // New modules should be 3 and 4
        // 3 should be Osc, 4 should be Gain
        assert_eq!(full_patch.modules[3].kind, "SineOsc");
        assert_eq!(full_patch.modules[4].kind, "Gain");

        drop(engine_guard);

        // Test WITH cables
        // Select original modules again (0 and 1) - duplicate_selection selects the NEW ones, so we reset selection
        app.selected_modules.clear();
        app.selected_modules.insert(0);
        app.selected_modules.insert(1);

        app.duplicate_selection(true);

        let engine_guard = engine.lock().unwrap();
        // Should have 5 + 2 = 7 modules
        assert_eq!(engine_guard.num_modules(), 7);

        let full_patch = engine_guard.to_patch();
        // Previous cables: 2.
        // New duplicate (0->1) should be copied.
        // So total 3 cables.
        assert_eq!(full_patch.cables.len(), 3);
    }

    #[test]
    fn test_duplicate_positioning() {
        // Setup engine
        let graph = Graph::default();
        let patch = Patch::default();
        let engine = Arc::new(Mutex::new(Engine::new(graph, patch)));

        // 1. Add Module A (SineOsc) at HP 0, Width approx 10 (SineOsc is usually 10HP?)
        // Let's check SineOsc width. It is usually 10 or similar.
        // We can check it after loading.
        {
            let mut engine = engine.lock().unwrap();
            let osc = rack2_dsp::osc::SineOsc::new(440.0);
            // Register at 0, 0
            engine.register_module(Box::new(osc));
            // Ensure position is 0, 0
            engine.set_module_position(0, 0, 0);
        }

        let mut app = RackApp {
            engine: engine.clone(),
            selected_modules: std::collections::HashSet::new(),
            status_msg: String::new(),
            current_path: None,
            is_dirty: false,
            app_name: "Test".to_string(),
            version: "0.0.0".to_string(),
            _backend: None,
            _midi_in: None,
            midi_port_name: String::new(),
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
            recent_files: Vec::new(),
            help_open: false,
            help_title: String::new(),
            help_text: String::new(),
            undo_manager: UndoManager::default(),
            scroll_to_selection: false,
            selection_drag_start: None,
            grid_start_pos: None,
            pending_zoom_to_fit: false,
            ui_scale: 0.0,
            frame_rate_limit: 60.0,
        };

        // Select Module A
        app.selected_modules.insert(0);

        // Duplicate A -> B
        app.duplicate_selection(false);

        {
            let engine = engine.lock().unwrap();
            assert_eq!(engine.num_modules(), 2);
            let width_a = engine.modules()[0].hp();
            let (row_b, hp_b) = engine.module_positions[1];

            // Should be on same row
            assert_eq!(row_b, 0);
            // Should be exactly after A
            assert_eq!(hp_b, width_a);
        }

        // Now we have A (0..W) and B (W..2W).
        // Let's move B to create a gap of 5 HP.
        // A is at 0. Width e.g. 10.
        // Move B to 25.
        // Gap is [10, 25). Size 15.
        // If we duplicate A (size 10), it should fit at 10.

        {
            let mut engine = engine.lock().unwrap();
            let width = engine.modules()[0].hp();
            // Move B
            engine.set_module_position(1, 0, width + 15);
        }

        // Select A again (0)
        app.selected_modules.clear();
        app.selected_modules.insert(0);

        // Duplicate A -> C
        app.duplicate_selection(false);

        {
            let engine = engine.lock().unwrap();
            assert_eq!(engine.num_modules(), 3);
            let width = engine.modules()[0].hp();

            // C is index 2.
            let (row_c, hp_c) = engine.module_positions[2];

            assert_eq!(row_c, 0);
            // Should fit in the gap at `width`
            assert_eq!(hp_c, width);
        }

        // Now we have A(0), C(10), Gap(5), B(25). (Assuming width 10)
        // A: 0..10. C: 10..20. B: 25..35.
        // Gap is 20..25 (5 HP).
        // Duplicate A (width 10). Should NOT fit in gap.
        // Should go after B (at 35).

        app.selected_modules.clear();
        app.selected_modules.insert(0);
        app.duplicate_selection(false);

        {
            let engine = engine.lock().unwrap();
            assert_eq!(engine.num_modules(), 4);
            let width = engine.modules()[0].hp();

            // D is index 3
            let (_, hp_d) = engine.module_positions[3];

            // Expected: After B.
            // B starts at width + 15. Ends at width + 15 + width.
            assert_eq!(hp_d, width * 2 + 15);
        }
    }

    #[test]
    fn test_delete_selection() {
        // Setup engine
        let graph = Graph::default();
        let patch = Patch::default();
        let engine = Arc::new(Mutex::new(Engine::new(graph, patch)));

        // Add 3 modules
        {
            let mut engine = engine.lock().unwrap();
            rack2_loader::load_default_patch(&mut engine).unwrap();
            // Default patch: Osc(0), Gain(1), Out(2)
        }

        let mut app = RackApp {
            engine: engine.clone(),
            selected_modules: std::collections::HashSet::new(),
            status_msg: String::new(),
            current_path: None,
            is_dirty: false,
            app_name: "Test".to_string(),
            version: "0.0.0".to_string(),
            _backend: None,
            _midi_in: None,
            midi_port_name: String::new(),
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
            recent_files: Vec::new(),
            help_open: false,
            help_title: String::new(),
            help_text: String::new(),
            undo_manager: UndoManager::default(),
            scroll_to_selection: false,
            selection_drag_start: None,
            grid_start_pos: None,
            pending_zoom_to_fit: false,
            ui_scale: 0.0,
            frame_rate_limit: 60.0,
        };

        // Select Middle Module (Gain at index 1)
        app.selected_modules.insert(1);

        // Delete
        app.delete_selection();

        let engine = engine.lock().unwrap();
        // Should have 2 modules left: Osc (was 0) and Out (was 2, now 1)
        assert_eq!(engine.num_modules(), 2);

        let patch = engine.to_patch();
        assert_eq!(patch.modules[0].kind, "SineOsc");
        assert_eq!(patch.modules[1].kind, "AudioOutput");

        // Cables connected to module 1 should be gone
        // Original cables: 0->1, 1->2. Both connected to 1. So both should be gone.
        assert_eq!(patch.cables.len(), 0);

        // Selection should be empty
        assert!(app.selected_modules.is_empty());
    }

    #[test]
    fn test_initialize_selection() {
        // Setup engine
        let graph = Graph::default();
        let patch = Patch::default();
        let engine = Arc::new(Mutex::new(Engine::new(graph, patch)));

        // Add SineOsc with non-default param
        {
            let mut engine = engine.lock().unwrap();
            let osc = rack2_dsp::osc::SineOsc::new(880.0);
            engine.register_module(Box::new(osc));
        }

        let mut app = RackApp {
            engine: engine.clone(),
            selected_modules: std::collections::HashSet::new(),
            status_msg: String::new(),
            current_path: None,
            is_dirty: false,
            app_name: "Test".to_string(),
            version: "0.0.0".to_string(),
            _backend: None,
            _midi_in: None,
            midi_port_name: String::new(),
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
            recent_files: Vec::new(),
            help_open: false,
            help_title: String::new(),
            help_text: String::new(),
            undo_manager: UndoManager::default(),
            scroll_to_selection: false,
            selection_drag_start: None,
            grid_start_pos: None,
            pending_zoom_to_fit: false,
            ui_scale: 0.0,
            frame_rate_limit: 60.0,
        };

        // Select the module
        app.selected_modules.insert(0);

        // Verify initial state
        {
            let mut engine = engine.lock().unwrap();
            let module = engine.get_module_mut(0).unwrap();
            assert_eq!(module.get_param(0), 880.0);
        }

        // Initialize
        app.initialize_selection();

        // Verify result
        {
            let mut engine = engine.lock().unwrap();
            let module = engine.get_module_mut(0).unwrap();
            // Default SineOsc freq is 440.0
            assert_eq!(module.get_param(0), 440.0);
        }
    }

    #[test]
    fn test_randomize_selection() {
        // Setup engine
        let graph = Graph::default();
        let patch = Patch::default();
        let engine = Arc::new(Mutex::new(Engine::new(graph, patch)));

        // Add SineOsc
        {
            let mut engine = engine.lock().unwrap();
            let osc = rack2_dsp::osc::SineOsc::new(440.0);
            engine.register_module(Box::new(osc));
        }

        let mut app = RackApp {
            engine: engine.clone(),
            selected_modules: std::collections::HashSet::new(),
            status_msg: String::new(),
            current_path: None,
            is_dirty: false,
            app_name: "Test".to_string(),
            version: "0.0.0".to_string(),
            _backend: None,
            _midi_in: None,
            midi_port_name: String::new(),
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
            recent_files: Vec::new(),
            help_open: false,
            help_title: String::new(),
            help_text: String::new(),
            undo_manager: UndoManager::default(),
            scroll_to_selection: false,
            selection_drag_start: None,
            grid_start_pos: None,
            pending_zoom_to_fit: false,
            ui_scale: 0.0,
            frame_rate_limit: 60.0,
        };

        // Select the module
        app.selected_modules.insert(0);

        // Randomize
        app.randomize_selection();

        // Verify result
        {
            let mut engine = engine.lock().unwrap();
            let module = engine.get_module_mut(0).unwrap();
            let val = module.get_param(0);
            // Range for SineOsc is 20.0..=2000.0
            assert!(val >= 20.0 && val <= 2000.0);
            // It is theoretically possible to hit 440.0, but extremely unlikely with f32
            // We can check if it changed or just check range.
            // If it stays 440.0, it might mean randomize failed.
            if (val - 440.0).abs() < f32::EPSILON {
                // Retry once just in case we got super unlucky
                app.randomize_selection();
                let val2 = engine.get_module_mut(0).unwrap().get_param(0);
                assert!(val2 >= 20.0 && val2 <= 2000.0);
                assert!((val2 - 440.0).abs() > f32::EPSILON, "Randomize didn't change value");
            }
        }
    }

    #[test]
    fn test_disconnect_selection() {
        // Setup engine
        let graph = Graph::default();
        let patch = Patch::default();
        let engine = Arc::new(Mutex::new(Engine::new(graph, patch)));

        // Add 3 modules
        {
            let mut engine = engine.lock().unwrap();
            rack2_loader::load_default_patch(&mut engine).unwrap();
            // Default patch: Osc(0), Gain(1), Out(2)
            // Cables: 0->1, 1->2

            // Add extra cable from 0 to 2 (should NOT be removed)
            engine.add_cable(0, 1, 2, 1);
        }

        let mut app = RackApp {
            engine: engine.clone(),
            selected_modules: std::collections::HashSet::new(),
            status_msg: String::new(),
            current_path: None,
            is_dirty: false,
            app_name: "Test".to_string(),
            version: "0.0.0".to_string(),
            _backend: None,
            _midi_in: None,
            midi_port_name: String::new(),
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
            recent_files: Vec::new(),
            help_open: false,
            help_title: String::new(),
            help_text: String::new(),
            undo_manager: UndoManager::default(),
            scroll_to_selection: false,
            selection_drag_start: None,
            grid_start_pos: None,
            pending_zoom_to_fit: false,
            ui_scale: 0.0,
            frame_rate_limit: 60.0,
        };

        // Select Middle Module (Gain at index 1)
        app.selected_modules.insert(1);

        // Disconnect
        app.disconnect_selection();

        let engine = engine.lock().unwrap();
        // Should still have 3 modules
        assert_eq!(engine.num_modules(), 3);

        let patch = engine.to_patch();

        // Cables connected to module 1 should be gone (0->1 and 1->2)
        // Cable 0->2 should remain.
        assert_eq!(patch.cables.len(), 1);
        assert_eq!(patch.cables[0].from_module, 0);
        assert_eq!(patch.cables[0].to_module, 2);

        // Selection should remain
        assert!(!app.selected_modules.is_empty());
    }

    #[test]
    fn test_paste_at_target_position() {
        // Setup engine
        let graph = Graph::default();
        let patch = Patch::default();
        let engine = Arc::new(Mutex::new(Engine::new(graph, patch)));

        // Add 2 modules: A(0,0) and B(0,50) to avoid collision shifts
        {
            let mut engine = engine.lock().unwrap();
            let osc = rack2_dsp::osc::SineOsc::new(440.0);
            engine.register_module(Box::new(osc));
            engine.set_module_position(0, 0, 0);

            let gain = Gain::new(1.0);
            engine.register_module(Box::new(gain));
            engine.set_module_position(1, 0, 50);
        }

        let mut app = RackApp {
            engine: engine.clone(),
            selected_modules: std::collections::HashSet::new(),
            status_msg: String::new(),
            current_path: None,
            is_dirty: false,
            app_name: "Test".to_string(),
            version: "0.0.0".to_string(),
            _backend: None,
            _midi_in: None,
            midi_port_name: String::new(),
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
            recent_files: Vec::new(),
            help_open: false,
            help_title: String::new(),
            help_text: String::new(),
            undo_manager: UndoManager::default(),
            scroll_to_selection: false,
            selection_drag_start: None,
            grid_start_pos: None,
            pending_zoom_to_fit: false,
            ui_scale: 0.0,
            frame_rate_limit: 60.0,
        };

        // Select both
        app.selected_modules.insert(0);
        app.selected_modules.insert(1);

        // Copy
        let json = app.copy_selection().expect("Should return JSON");

        // Paste at Target (5, 50)
        // Original: A(0,0), B(0,50)
        // Min Row: 0. Min HP: 0.
        // Rel A: (0,0). Rel B: (0,50).
        // Target: (5, 50).
        // New A: (5, 50). New B: (5, 100).
        app.paste_from_text(json, Some((5, 50)));

        let engine = engine.lock().unwrap();
        assert_eq!(engine.num_modules(), 4);

        // Check positions of new modules (indices 2 and 3)
        let full_patch = engine.to_patch();
        let mut found_a = false;
        let mut found_b = false;

        println!("Modules after paste:");
        for i in 0..4 {
            let (row, hp) = engine.module_positions[i];
            let kind = &full_patch.modules[i].kind;
            println!("Module {}: {} at ({}, {})", i, kind, row, hp);
        }

        for i in 2..4 {
            let (row, hp) = engine.module_positions[i];
            let kind = &full_patch.modules[i].kind;

            if row == 5 && hp == 50 && kind == "SineOsc" {
                found_a = true;
            }
            if row == 5 && hp == 100 && kind == "Gain" {
                found_b = true;
            }
        }

        assert!(found_a, "Did not find pasted SineOsc at (5, 50)");
        assert!(found_b, "Did not find pasted Gain at (5, 100)");
    }
}
