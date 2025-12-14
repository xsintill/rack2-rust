use eframe::egui::{self, Color32, Key, Pos2, Stroke};
use midir::{Ignore, MidiInput, MidiInputConnection};
use rack2_audio::{realtime::CpalBackend, AudioBackend};
use rack2_core::{graph::Cable, graph::Graph, patch::Patch};
use rack2_dsp::midi::{MidiMessage, MIDI_BUS};
use rack2_engine::Engine;
use std::collections::HashMap;
use std::fs;
use std::sync::{Arc, Mutex};

struct DragState {
    from_module: usize,
    from_port: usize,
    from_is_input: bool,           // true if 'from' is an input port
    original_cable: Option<Cable>, // If we unplugged a cable, store it here
}

struct ModuleDragState {
    index: usize,
    offset: egui::Vec2,
}

struct RackApp {
    engine: Arc<Mutex<Engine>>,
    _backend: Option<CpalBackend>,
    status_msg: String,
    json_path: String,
    _midi_in: Option<MidiInputConnection<()>>,
    midi_port_name: String,
    drag_state: Option<DragState>,
    module_drag: Option<ModuleDragState>,
    zoom: f32,
    error_message: Option<String>,
    error_open: bool,
    drag_success: bool,
    hovered_port: Option<(usize, bool, usize)>,
    selected_cable: Option<usize>,
    port_interaction_active: bool,
}

const HP_WIDTH: f32 = 15.0;
const ROW_HEIGHT: f32 = 380.0;

impl RackApp {
    fn new(_cc: &eframe::CreationContext) -> Self {
        // Initialize Engine
        let graph = Graph::default();
        let patch = Patch::default();
        let mut engine = Engine::new(graph, patch);

        // Try to load default patch or from arg
        let json_path = "test_patch_vca_lfo.json".to_string();
        if let Ok(content) = fs::read_to_string(&json_path) {
            if let Err(e) = rack2_loader::load_from_json(&content, &mut engine) {
                eprintln!("Failed to load default patch: {}", e);
            }
        } else {
            // Fallback
            let _ = rack2_loader::load_default_patch(&mut engine);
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
            status_msg: "Running".to_string(),
            json_path,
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
        }
    }
}

impl eframe::App for RackApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Handle Zoom
        let zoom_delta = ctx.input(|i| i.zoom_delta());
        if zoom_delta != 1.0 {
            self.zoom = (self.zoom * zoom_delta).clamp(0.25, 4.0);
        }

        // Apply Zoom locally to Rack, not globally
        let zoom = self.zoom;
        let hp_width = HP_WIDTH * zoom;
        let row_height = ROW_HEIGHT * zoom;

        egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
            if self.error_open {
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
            ui.heading("Rack 2 Rust");
            ui.label(format!("Status: {}", self.status_msg));
            ui.label(format!("MIDI: {}", self.midi_port_name));

            ui.separator();

            // Lock engine to read state/modules
            // Note: This locks the audio thread briefly.
            let mut engine = self.engine.lock().unwrap();

            ui.horizontal(|ui| {
                let old_json_path = self.json_path.clone();
                if ui.button("Reload Patch").clicked() {
                    engine.clear();
                    if let Ok(content) = fs::read_to_string(&self.json_path) {
                        if let Err(e) = rack2_loader::load_from_json(&content, &mut *engine) {
                            self.status_msg = format!("Failed to reload: {}", e);
                            self.error_message = Some(format!("Failed to reload: {}", e));
                            self.error_open = true;
                        } else {
                            self.status_msg = "Reloaded successfully".to_string();
                        }
                    } else {
                        self.status_msg = "Failed to read patch file".to_string();
                        self.error_message = Some("Failed to read patch file".to_string());
                        self.error_open = true;
                    }
                }

                egui::ComboBox::from_label("Select Patch").selected_text(&self.json_path).show_ui(
                    ui,
                    |ui| {
                        ui.selectable_value(
                            &mut self.json_path,
                            "test_patch_vca_lfo.json".to_string(),
                            "VCA LFO (Sequencer)",
                        );
                        ui.selectable_value(
                            &mut self.json_path,
                            "test_patch_vcf_adsr.json".to_string(),
                            "VCF ADSR",
                        );
                        ui.selectable_value(
                            &mut self.json_path,
                            "test_patch_midi.json".to_string(),
                            "MIDI Input",
                        );
                        ui.selectable_value(
                            &mut self.json_path,
                            "test_patch_distortion.json".to_string(),
                            "Distortion",
                        );
                        ui.selectable_value(
                            &mut self.json_path,
                            "test_patch_dr909.json".to_string(),
                            "DR909",
                        );
                    },
                );

                if self.json_path != old_json_path {
                    engine.clear();
                    if let Ok(content) = fs::read_to_string(&self.json_path) {
                        if let Err(e) = rack2_loader::load_from_json(&content, &mut *engine) {
                            self.status_msg = format!("Failed to load: {}", e);
                            self.error_message = Some(format!("Failed to load: {}", e));
                            self.error_open = true;
                        } else {
                            self.status_msg = format!("Loaded {}", self.json_path);
                        }
                    } else {
                        self.status_msg = format!("Failed to read {}", self.json_path);
                        self.error_message = Some(format!("Failed to read {}", self.json_path));
                        self.error_open = true;
                    }
                }
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            let mut engine = self.engine.lock().unwrap(); // Lock again for CentralPanel
            self.hovered_port = None;
            self.port_interaction_active = false;

            egui::ScrollArea::both().enable_scrolling(!ui.input(|i| i.modifiers.ctrl)).show(
                ui,
                |ui| {
                    // Apply zoom to style for this scope
                    ui.style_mut().spacing.item_spacing *= zoom;
                    ui.style_mut().spacing.button_padding *= zoom;
                    ui.style_mut().spacing.indent *= zoom;
                    ui.style_mut().spacing.interact_size *= zoom;
                    ui.style_mut().spacing.slider_width *= zoom;
                    // ui.style_mut().override_text_style = Some(egui::TextStyle::Body); // Use proportional font everywhere?

                    // Scale all text styles
                    for (_style, font_id) in ui.style_mut().text_styles.iter_mut() {
                        font_id.size *= zoom;
                    }

                    let start_pos = ui.cursor().min;
                    let mut port_locations: HashMap<(usize, bool, usize), Pos2> = HashMap::new();

                    // Snapshot cables to avoid borrowing engine inside the loop
                    let cables_snapshot = engine.cables().to_vec();
                    let mut visual_positions = engine.module_positions.clone();

                    enum CableAction {
                        Remove(usize),
                        Add(u32, u32, u32, u32),
                    }
                    let mut cable_actions = Vec::new();

                    // Handle ESC to cancel module drag
                    if self.module_drag.is_some() && ui.input(|i| i.key_pressed(Key::Escape)) {
                        self.module_drag = None;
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

                        // Cancel module drag handled elsewhere; cable drag cancel is below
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

                    ui.allocate_rect(
                        egui::Rect::from_min_size(
                            start_pos,
                            egui::vec2(content_width, content_height),
                        ),
                        egui::Sense::hover(),
                    );

                    let dragged_idx = self.module_drag.as_ref().map(|d| d.index);

                    // Helper closure to draw a module
                    let mut draw_module = |ui: &mut egui::Ui,
                                           i: usize,
                                           module: &mut dyn rack2_plugin_api::Module,
                                           rect: egui::Rect,
                                           is_dragged: bool,
                                           module_drag: &mut Option<ModuleDragState>,
                                           drag_state: &mut Option<DragState>,
                                           cable_actions: &mut Vec<CableAction>,
                                           port_locations: &mut HashMap<
                        (usize, bool, usize),
                        Pos2,
                    >,
                                           zoom: f32| {
                        // Create a child UI at the specific rect
                        let mut ui = ui.child_ui(rect, egui::Layout::top_down(egui::Align::Min));
                        // ui.painter().rect_stroke(rect, 0.0, Stroke::new(1.0, Color32::RED)); // Debug bounds

                        // Draw Module Background
                        ui.painter().rect_filled(rect, 3.0, Color32::from_rgb(40, 40, 40));
                        ui.painter().rect_stroke(
                            rect,
                            3.0,
                            Stroke::new(1.0, Color32::from_gray(80)),
                        );

                        ui.push_id(i, |ui| {
                            ui.vertical(|ui| {
                                ui.add_space(4.0 * zoom);
                                // Header with Drag Interaction
                                let header_height = 30.0 * zoom;
                                let (header_rect, header_resp) = ui.allocate_exact_size(
                                    egui::vec2(ui.available_width(), header_height),
                                    egui::Sense::click_and_drag(),
                                );

                                // Draw Header Background (optional, for visual feedback)
                                ui.painter().rect_filled(
                                    header_rect,
                                    2.0,
                                    Color32::from_rgb(60, 60, 60),
                                );

                                // Draw Header Text
                                ui.painter().text(
                                    header_rect.center(),
                                    egui::Align2::CENTER_CENTER,
                                    format!("{} [{}]", module.name(), i),
                                    egui::FontId::proportional(16.0 * zoom),
                                    Color32::WHITE,
                                );

                                if header_resp.drag_started() && !is_dragged {
                                    if let Some(ptr) = ui.input(|i| i.pointer.hover_pos()) {
                                        // Start Drag
                                        if visual_positions.get(i).is_some() {
                                            let offset = rect.min - ptr;
                                            *module_drag =
                                                Some(ModuleDragState { index: i, offset });
                                        }
                                    }
                                }

                                if is_dragged {
                                    ui.label(
                                        egui::RichText::new("DRAGGING").color(Color32::YELLOW),
                                    );
                                }

                                // Padding for content
                                ui.add_space(10.0 * zoom);
                                ui.horizontal(|ui| {
                                    ui.add_space(10.0 * zoom);
                                    ui.vertical(|ui| {
                                        // Params
                                        if module.num_params() > 0 {
                                            ui.label("Parameters:");
                                            for p in 0..module.num_params() {
                                                let mut val = module.get_param(p);
                                                let range = if module.name() == "SineOsc" {
                                                    20.0..=2000.0
                                                } else if module.name() == "LFO" && p == 0 {
                                                    0.1..=20.0
                                                } else if module.name() == "ADSR" {
                                                    0.0..=2.0
                                                } else if module.name() == "VCF" {
                                                    if p == 0 {
                                                        20.0..=5000.0
                                                    } else {
                                                        0.0..=1.0
                                                    }
                                                } else if module.name() == "Sequencer" {
                                                    0.0..=1.0
                                                } else if module.name() == "Distortion" {
                                                    if p == 0 {
                                                        0.0..=20.0 // Drive
                                                    } else if p == 1 {
                                                        0.0..=1.0 // Mix
                                                    } else {
                                                        0.0..=2.0 // Level
                                                    }
                                                } else if module.name() == "DR909" {
                                                    match module.param_name(p).as_str() {
                                                        "Mix Level" => 0.0..=1.0,
                                                        "Accent Sens" => 0.0..=1.0,
                                                        "Kick Tone" => 30.0..=120.0,
                                                        "Kick Decay" => 0.02..=1.5,
                                                        "Snare Decay" => 0.05..=1.2,
                                                        "Hats Decay" => 0.01..=1.0,
                                                        "Clap Decay" => 0.1..=1.2,
                                                        "Cym Decay" => 0.2..=2.5,
                                                        "Tom Decay" => 0.1..=1.5,
                                                        "Hats Tone" => 5000.0..=12000.0,
                                                        _ => 0.0..=1.0,
                                                    }
                                                } else {
                                                    0.0..=1.0
                                                };

                                                if ui
                                                    .add(
                                                        egui::Slider::new(&mut val, range)
                                                            .text(module.param_name(p)),
                                                    )
                                                    .changed()
                                                {
                                                    module.set_param(p, val);
                                                }
                                            }
                                            ui.separator();
                                        }

                                        // Visual Ports
                                        ui.horizontal(|ui| {
                                            // Inputs
                                            if module.num_inputs() > 0 {
                                                ui.vertical(|ui| {
                                                    ui.label("In");
                                                    for p in 0..module.num_inputs() {
                                                        ui.horizontal(|ui| {
                                                            let (rect, resp) = ui
                                                                .allocate_exact_size(
                                                                    egui::vec2(
                                                                        16.0 * zoom,
                                                                        16.0 * zoom,
                                                                    ),
                                                                    egui::Sense::click_and_drag(),
                                                                );

                                                            // Handle Cable Drag Start / Hover / Click select
                                                            if resp.drag_started() {
                                                                self.port_interaction_active = true;
                                                                self.drag_success = false;
                                                                // Find top-most cable to this input
                                                                let mut last_idx: Option<usize> =
                                                                    None;
                                                                let mut last_cable: Option<Cable> =
                                                                    None;
                                                                for (idx, c) in cables_snapshot
                                                                    .iter()
                                                                    .enumerate()
                                                                {
                                                                    if c.to_module as usize == i
                                                                        && c.to_port as usize == p
                                                                    {
                                                                        last_idx = Some(idx);
                                                                        last_cable =
                                                                            Some(c.clone());
                                                                    }
                                                                }

                                                                if let (
                                                                    Some(cable_index),
                                                                    Some(c),
                                                                ) = (last_idx, last_cable)
                                                                {
                                                                    cable_actions.push(
                                                                        CableAction::Remove(
                                                                            cable_index,
                                                                        ),
                                                                    );
                                                                    *drag_state = Some(DragState {
                                                                        from_module: c.from_module
                                                                            as usize,
                                                                        from_port: c.from_port
                                                                            as usize,
                                                                        from_is_input: false,
                                                                        original_cable: Some(c),
                                                                    });
                                                                } else {
                                                                    // No existing cable: do not start a new cable here on simple drag
                                                                    // Prevent accidental cable creation from inputs
                                                                }
                                                            }

                                                            if resp.hovered() {
                                                                self.port_interaction_active = true;
                                                                self.hovered_port =
                                                                    Some((i, true, p));
                                                            }
                                                            if resp.clicked() {
                                                                self.port_interaction_active = true;
                                                                // Select top-most cable connected into this input
                                                                let mut sel = None;
                                                                for (idx, c) in cables_snapshot
                                                                    .iter()
                                                                    .enumerate()
                                                                {
                                                                    if c.to_module as usize == i
                                                                        && c.to_port as usize == p
                                                                    {
                                                                        sel = Some(idx);
                                                                    }
                                                                }
                                                                self.selected_cable = sel;
                                                            }

                                                            // Handle Cable Drop
                                                            let mut dropped = false;
                                                            if let Some(drag) = drag_state {
                                                                if ui.input(|i| {
                                                                    i.pointer.any_released()
                                                                }) && resp.hovered()
                                                                {
                                                                    if !drag.from_is_input {
                                                                        cable_actions.push(
                                                                            CableAction::Add(
                                                                                drag.from_module
                                                                                    as u32,
                                                                                drag.from_port
                                                                                    as u32,
                                                                                i as u32,
                                                                                p as u32,
                                                                            ),
                                                                        );
                                                                        dropped = true;
                                                                        self.drag_success = true;
                                                                    }
                                                                }
                                                            }
                                                            if dropped {
                                                                *drag_state = None;
                                                            }

                                                            let color = if let Some(drag) =
                                                                drag_state
                                                            {
                                                                if !drag.from_is_input
                                                                    && resp.hovered()
                                                                {
                                                                    Color32::WHITE
                                                                } else {
                                                                    Color32::from_rgb(40, 40, 40)
                                                                }
                                                            } else {
                                                                Color32::from_rgb(40, 40, 40)
                                                            };

                                                            ui.painter().circle_filled(
                                                                rect.center(),
                                                                6.0 * zoom,
                                                                color,
                                                            );
                                                            ui.painter().circle_stroke(
                                                                rect.center(),
                                                                6.0 * zoom,
                                                                Stroke::new(
                                                                    1.0 * zoom,
                                                                    Color32::GRAY,
                                                                ),
                                                            );
                                                            port_locations.insert(
                                                                (i, true, p),
                                                                rect.center(),
                                                            );
                                                            ui.label(format!("{}", p));
                                                        });
                                                    }
                                                });
                                            }

                                            if module.num_inputs() > 0 && module.num_outputs() > 0 {
                                                ui.add_space(20.0);
                                            }

                                            // Outputs
                                            if module.num_outputs() > 0 {
                                                ui.vertical(|ui| {
                                                    ui.label("Out");
                                                    for p in 0..module.num_outputs() {
                                                        ui.horizontal(|ui| {
                                                            ui.label(format!("{}", p));
                                                            let (rect, resp) = ui
                                                                .allocate_exact_size(
                                                                    egui::vec2(
                                                                        16.0 * zoom,
                                                                        16.0 * zoom,
                                                                    ),
                                                                    egui::Sense::click_and_drag(),
                                                                );

                                                            if resp.drag_started() {
                                                                self.port_interaction_active = true;
                                                                self.drag_success = false;
                                                                // Find top-most cable from this output
                                                                let mut last_idx: Option<usize> =
                                                                    None;
                                                                let mut last_cable: Option<Cable> =
                                                                    None;
                                                                for (idx, c) in cables_snapshot
                                                                    .iter()
                                                                    .enumerate()
                                                                {
                                                                    if c.from_module as usize == i
                                                                        && c.from_port as usize == p
                                                                    {
                                                                        last_idx = Some(idx);
                                                                        last_cable =
                                                                            Some(c.clone());
                                                                    }
                                                                }

                                                                if let (
                                                                    Some(cable_index),
                                                                    Some(c),
                                                                ) = (last_idx, last_cable)
                                                                {
                                                                    cable_actions.push(
                                                                        CableAction::Remove(
                                                                            cable_index,
                                                                        ),
                                                                    );
                                                                    *drag_state = Some(DragState {
                                                                        from_module: c.to_module
                                                                            as usize,
                                                                        from_port: c.to_port
                                                                            as usize,
                                                                        from_is_input: true,
                                                                        original_cable: Some(c),
                                                                    });
                                                                } else {
                                                                    // No existing cable: allow creating a new cable from output
                                                                    *drag_state = Some(DragState {
                                                                        from_module: i,
                                                                        from_port: p,
                                                                        from_is_input: false,
                                                                        original_cable: None,
                                                                    });
                                                                }
                                                            }

                                                            if resp.hovered() {
                                                                self.port_interaction_active = true;
                                                                self.hovered_port =
                                                                    Some((i, false, p));
                                                            }
                                                            if resp.clicked() {
                                                                self.port_interaction_active = true;
                                                                // Select top-most cable coming from this output
                                                                let mut sel = None;
                                                                for (idx, c) in cables_snapshot
                                                                    .iter()
                                                                    .enumerate()
                                                                {
                                                                    if c.from_module as usize == i
                                                                        && c.from_port as usize == p
                                                                    {
                                                                        sel = Some(idx);
                                                                    }
                                                                }
                                                                self.selected_cable = sel;
                                                            }

                                                            // Handle Drop
                                                            let mut dropped = false;
                                                            if let Some(drag) = drag_state {
                                                                if ui.input(|i| {
                                                                    i.pointer.any_released()
                                                                }) && resp.hovered()
                                                                {
                                                                    if drag.from_is_input {
                                                                        cable_actions.push(
                                                                            CableAction::Add(
                                                                                i as u32,
                                                                                p as u32,
                                                                                drag.from_module
                                                                                    as u32,
                                                                                drag.from_port
                                                                                    as u32,
                                                                            ),
                                                                        );
                                                                        dropped = true;
                                                                        self.drag_success = true;
                                                                    }
                                                                }
                                                            }
                                                            if dropped {
                                                                *drag_state = None;
                                                            }

                                                            let color = if let Some(drag) =
                                                                drag_state
                                                            {
                                                                if drag.from_is_input
                                                                    && resp.hovered()
                                                                {
                                                                    Color32::WHITE
                                                                } else {
                                                                    Color32::from_rgb(40, 40, 40)
                                                                }
                                                            } else {
                                                                Color32::from_rgb(40, 40, 40)
                                                            };

                                                            ui.painter().circle_filled(
                                                                rect.center(),
                                                                6.0 * zoom,
                                                                color,
                                                            );
                                                            ui.painter().circle_stroke(
                                                                rect.center(),
                                                                6.0 * zoom,
                                                                Stroke::new(
                                                                    1.0 * zoom,
                                                                    Color32::GRAY,
                                                                ),
                                                            );
                                                            port_locations.insert(
                                                                (i, false, p),
                                                                rect.center(),
                                                            );
                                                        });
                                                    }
                                                });
                                            }
                                        });
                                    });
                                });
                                ui.add_space(4.0);
                            });
                        });
                    };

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

                            draw_module(
                                ui,
                                i,
                                module.as_mut(),
                                rect,
                                false,
                                &mut self.module_drag,
                                &mut self.drag_state,
                                &mut cable_actions,
                                &mut port_locations,
                                zoom,
                            );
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
                            draw_module(
                                ui,
                                d_idx,
                                module.as_mut(),
                                drag_rect,
                                true,
                                &mut self.module_drag,
                                &mut self.drag_state,
                                &mut cable_actions,
                                &mut port_locations,
                                zoom,
                            );

                            // Handle Release
                            if ui.input(|i| i.pointer.any_released()) {
                                // Apply Move
                                engine.set_module_position(d_idx, snap_row, snap_hp);
                                self.module_drag = None;

                                // Save Patch
                                let patch = engine.to_patch();
                                if let Ok(json) = serde_json::to_string_pretty(&patch) {
                                    if let Err(e) = fs::write(&self.json_path, json) {
                                        eprintln!("Failed to save patch: {}", e);
                                    } else {
                                        println!("Patch saved to {}", self.json_path);
                                    }
                                }
                            }
                        }
                    }

                    // Apply deferred cable actions
                    let mut removals: Vec<usize> = cable_actions
                        .iter()
                        .filter_map(|a| match a {
                            CableAction::Remove(idx) => Some(*idx),
                            _ => None,
                        })
                        .collect();
                    removals.sort_by(|a, b| b.cmp(a));
                    removals.dedup();
                    for idx in removals {
                        engine.remove_cable(idx);
                    }
                    for action in &cable_actions {
                        if let CableAction::Add(fm, fp, tm, tp) = action {
                            engine.add_cable(*fm, *fp, *tm, *tp);
                        }
                    }

                    // Determine hover highlight target (top-most)
                    let mut hover_highlight_idx: Option<usize> = None;
                    if let Some((midx, is_input, port)) = self.hovered_port {
                        for (idx, c) in cables_snapshot.iter().enumerate() {
                            let matches = if is_input {
                                c.to_module as usize == midx && c.to_port as usize == port
                            } else {
                                c.from_module as usize == midx && c.from_port as usize == port
                            };
                            if matches {
                                hover_highlight_idx = Some(idx);
                            }
                        }
                    }

                    // Pass 3: Draw Cables and enable drag by clicking path
                    let mut skip_orig: Option<Cable> = None;
                    if let Some(drag) = &self.drag_state {
                        if let Some(orig) = &drag.original_cable {
                            skip_orig = Some(orig.clone());
                        }
                    }

                    // Calculate cable drag interactions manually to avoid bounding box overlap issues
                    let mut closest_cable_idx: Option<usize> = None;
                    let mut min_dist = 20.0 * zoom; // Interaction threshold

                    // Only check for interaction if not already dragging and not interacting with a port
                    if self.drag_state.is_none() && !self.port_interaction_active {
                        if let Some(ptr) = ui.input(|i| i.pointer.hover_pos()) {
                            for (idx, c) in cables_snapshot.iter().enumerate() {
                                if let Some(orig) = &skip_orig {
                                    if orig.from_module == c.from_module
                                        && orig.from_port == c.from_port
                                        && orig.to_module == c.to_module
                                        && orig.to_port == c.to_port
                                    {
                                        continue;
                                    }
                                }

                                let from_pos = port_locations.get(&(
                                    c.from_module as usize,
                                    false,
                                    c.from_port as usize,
                                ));
                                let to_pos = port_locations.get(&(
                                    c.to_module as usize,
                                    true,
                                    c.to_port as usize,
                                ));

                                if let (Some(from), Some(to)) = (from_pos, to_pos) {
                                    let control1 = *from + egui::vec2(0.0, 50.0 * zoom);
                                    let control2 = *to + egui::vec2(0.0, -50.0 * zoom);
                                    let bezier = egui::epaint::CubicBezierShape::from_points_stroke(
                                        [*from, control1, control2, *to],
                                        false,
                                        Color32::TRANSPARENT,
                                        Stroke::default(),
                                    );

                                    // Flatten and check distance
                                    let points: Vec<Pos2> = bezier.flatten(Some(1.0));
                                    for p in points {
                                        let d = p.distance(ptr);
                                        if d < min_dist {
                                            min_dist = d;
                                            closest_cable_idx = Some(idx);
                                        }
                                    }
                                }
                            }
                        }
                    }

                    if let Some(idx) = closest_cable_idx {
                        hover_highlight_idx = Some(idx);

                        // Handle Click to Drag
                        if ui.input(|i| i.pointer.primary_pressed()) {
                            let c = &cables_snapshot[idx];
                            cable_actions.push(CableAction::Remove(idx));

                            let from_pos = port_locations
                                .get(&(c.from_module as usize, false, c.from_port as usize))
                                .unwrap();
                            let to_pos = port_locations
                                .get(&(c.to_module as usize, true, c.to_port as usize))
                                .unwrap();

                            if let Some(ptr) = ui.input(|i| i.pointer.hover_pos()) {
                                let midx = (from_pos.x + to_pos.x) * 0.5;
                                let from_side = ptr.x <= midx;

                                if from_side {
                                    self.drag_state = Some(DragState {
                                        from_module: c.to_module as usize,
                                        from_port: c.to_port as usize,
                                        from_is_input: true,
                                        original_cable: Some(c.clone()),
                                    });
                                } else {
                                    self.drag_state = Some(DragState {
                                        from_module: c.from_module as usize,
                                        from_port: c.from_port as usize,
                                        from_is_input: false,
                                        original_cable: Some(c.clone()),
                                    });
                                }
                            }
                        }
                    }

                    for (idx, c) in cables_snapshot.iter().enumerate() {
                        let from_pos = port_locations.get(&(
                            c.from_module as usize,
                            false,
                            c.from_port as usize,
                        ));
                        let to_pos =
                            port_locations.get(&(c.to_module as usize, true, c.to_port as usize));

                        if let (Some(from), Some(to)) = (from_pos, to_pos) {
                            if let Some(orig) = &skip_orig {
                                if orig.from_module == c.from_module
                                    && orig.from_port == c.from_port
                                    && orig.to_module == c.to_module
                                    && orig.to_port == c.to_port
                                {
                                    // Skip drawing original cable while dragging it
                                    continue;
                                }
                            }

                            let mut color = Color32::from_rgb(200, 200, 255);
                            let mut width = 3.0 * zoom;
                            if Some(idx) == hover_highlight_idx || Some(idx) == self.selected_cable
                            {
                                color = Color32::YELLOW;
                                width = 5.0 * zoom;
                            }
                            let control1 = *from + egui::vec2(0.0, 50.0 * zoom);
                            let control2 = *to + egui::vec2(0.0, -50.0 * zoom);
                            let bezier = egui::epaint::CubicBezierShape::from_points_stroke(
                                [*from, control1, control2, *to],
                                false,
                                Color32::TRANSPARENT,
                                Stroke::new(width, color),
                            );
                            ui.painter().add(bezier);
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
                },
            );
        });

        // Request repaint to keep UI responsive
        ctx.request_repaint();
    }
}

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default().with_inner_size([1280.0, 800.0]),
        ..Default::default()
    };
    eframe::run_native("Rack 2 Rust", native_options, Box::new(|cc| Box::new(RackApp::new(cc))))
}
