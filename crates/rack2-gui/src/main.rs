use eframe::egui::{self, Color32, Pos2, Stroke};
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

struct RackApp {
    engine: Arc<Mutex<Engine>>,
    backend: Option<CpalBackend>,
    status_msg: String,
    json_path: String,
    midi_in: Option<MidiInputConnection<()>>,
    midi_port_name: String,
    drag_state: Option<DragState>,
}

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
            backend: Some(backend),
            status_msg: "Running".to_string(),
            json_path,
            midi_in: midi_in_conn,
            midi_port_name,
            drag_state: None,
        }
    }
}

impl eframe::App for RackApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Rack 2 Rust");
            ui.label(format!("Status: {}", self.status_msg));
            ui.label(format!("MIDI: {}", self.midi_port_name));

            ui.separator();

            // Lock engine to read state/modules
            // Note: This locks the audio thread briefly.
            let mut engine = self.engine.lock().unwrap();

            ui.horizontal(|ui| {
                if ui.button("Reload Patch").clicked() {
                    // Lock engine to modify
                    // Note: We already have the lock here.
                    // We need to clear and reload.
                    engine.clear();

                    if let Ok(content) = fs::read_to_string(&self.json_path) {
                        if let Err(e) = rack2_loader::load_from_json(&content, &mut *engine) {
                            self.status_msg = format!("Failed to reload: {}", e);
                        } else {
                            self.status_msg = "Reloaded successfully".to_string();
                        }
                    } else {
                        self.status_msg = "Failed to read patch file".to_string();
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
                    },
                );
            });

            ui.separator();

            egui::ScrollArea::vertical().show(ui, |ui| {
                // List Modules
                ui.label("Modules:");

                let mut port_locations: HashMap<(usize, bool, usize), Pos2> = HashMap::new();

                // Snapshot cables to avoid borrowing engine inside the loop
                let cables_snapshot = engine.cables().to_vec();

                enum CableAction {
                    Remove(usize),
                    Add(u32, u32, u32, u32),
                }
                let mut cable_actions = Vec::new();

                for (i, module) in engine.modules_mut().iter_mut().enumerate() {
                    ui.push_id(i, |ui| {
                        ui.group(|ui| {
                            ui.heading(format!("{} [{}]", module.name(), i));

                            // Params
                            if module.num_params() > 0 {
                                ui.label("Parameters:");
                                for p in 0..module.num_params() {
                                    let mut val = module.get_param(p);
                                    let range = if module.name() == "SineOsc" {
                                        20.0..=2000.0 // Freq
                                    } else if module.name() == "LFO" && p == 0 {
                                        0.1..=20.0 // LFO Freq
                                    } else if module.name() == "ADSR" {
                                        0.0..=2.0 // Envelope times
                                    } else if module.name() == "VCF" {
                                        if p == 0 {
                                            20.0..=5000.0
                                        } else {
                                            0.0..=1.0
                                        }
                                    } else if module.name() == "Sequencer" {
                                        0.0..=1.0 // Step CV
                                    } else {
                                        0.0..=1.0 // Default
                                    };

                                    if ui
                                        .add(
                                            egui::Slider::new(&mut val, range)
                                                .text(format!("P{}", p)),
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
                                                let (rect, resp) = ui.allocate_exact_size(
                                                    egui::vec2(16.0, 16.0),
                                                    egui::Sense::click_and_drag(),
                                                );

                                                // Handle Interaction
                                                if resp.drag_started() {
                                                    // Check if there is an existing cable connected to this Input
                                                    // Input cables: to_module == i, to_port == p
                                                    // Since we sum inputs, there could be multiple.
                                                    // Logic: Pick the last one added (rendered on top).
                                                    let mut cable_to_remove = None;
                                                    let mut cable_index = 0;

                                                    for (idx, c) in
                                                        cables_snapshot.iter().enumerate()
                                                    {
                                                        if c.to_module as usize == i
                                                            && c.to_port as usize == p
                                                        {
                                                            cable_to_remove = Some(c.clone());
                                                            cable_index = idx;
                                                        }
                                                    }

                                                    if let Some(c) = cable_to_remove {
                                                        // Unplugging existing cable
                                                        cable_actions
                                                            .push(CableAction::Remove(cable_index));
                                                        self.drag_state = Some(DragState {
                                                            from_module: c.from_module as usize,
                                                            from_port: c.from_port as usize,
                                                            from_is_input: false, // Disconnected from Input, so other end is Output
                                                            original_cable: Some(c),
                                                        });
                                                    } else {
                                                        // New cable from Input
                                                        self.drag_state = Some(DragState {
                                                            from_module: i,
                                                            from_port: p,
                                                            from_is_input: true,
                                                            original_cable: None,
                                                        });
                                                    }
                                                }

                                                // Handle Drop
                                                let mut dropped = false;
                                                if let Some(drag) = &self.drag_state {
                                                    if ui.input(|i| i.pointer.any_released())
                                                        && resp.hovered()
                                                    {
                                                        // Released over this input port
                                                        // If dragging from Output -> Input
                                                        if !drag.from_is_input {
                                                            // Create cable: Output (drag.from) -> Input (this)
                                                            cable_actions.push(CableAction::Add(
                                                                drag.from_module as u32,
                                                                drag.from_port as u32,
                                                                i as u32,
                                                                p as u32,
                                                            ));
                                                            dropped = true;
                                                        }
                                                    }
                                                }
                                                if dropped {
                                                    self.drag_state = None;
                                                }

                                                let color = if let Some(drag) = &self.drag_state {
                                                    if !drag.from_is_input && resp.hovered() {
                                                        Color32::WHITE // Highlight valid target
                                                    } else {
                                                        Color32::from_rgb(40, 40, 40)
                                                    }
                                                } else {
                                                    Color32::from_rgb(40, 40, 40)
                                                };

                                                ui.painter().circle_filled(
                                                    rect.center(),
                                                    6.0,
                                                    color,
                                                );
                                                ui.painter().circle_stroke(
                                                    rect.center(),
                                                    6.0,
                                                    Stroke::new(1.0, Color32::GRAY),
                                                );
                                                port_locations.insert((i, true, p), rect.center());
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
                                                let (rect, resp) = ui.allocate_exact_size(
                                                    egui::vec2(16.0, 16.0),
                                                    egui::Sense::click_and_drag(),
                                                );

                                                // Handle Interaction
                                                if resp.drag_started() {
                                                    // Check if there is an existing cable connected to this Output
                                                    // Output cables: from_module == i, from_port == p
                                                    // Output can have multiple cables. If we drag, do we create a new one (stack) or move existing?
                                                    // Standard Rack behavior: Dragging from output creates a NEW stackable cable.
                                                    // UNLESS we hold Ctrl or something.
                                                    // User said: "left click on the in or output which has a cable ... move the cable jack"
                                                    // If output has multiple cables, moving "the" cable is ambiguous.
                                                    // Let's assume Output -> Always create NEW cable for stacking.
                                                    // UNLESS it's a specific request to move.
                                                    // "move the cable jack" -> implies moving existing connection.
                                                    // But if I move an output jack, I am disconnecting from the input?
                                                    // No, physically, the cable has two ends.
                                                    // If I grab the Output end, I am disconnecting from Output, and holding a plug that goes to an Input.
                                                    // So I need to find a cable that starts here.
                                                    // If multiple, pick last?

                                                    // Let's implement: Drag from output -> Create NEW cable (Stacking).
                                                    // This is safer and standard behavior.
                                                    // But wait, the prompt says: "if the jack is not over an in or output and is released the jack goes back to it's original in/output"
                                                    // This implies moving an existing one.
                                                    // Let's try to find ONE cable.

                                                    let mut cable_to_remove = None;
                                                    let mut cable_index = 0;

                                                    // We prioritize removing if there is only 1 cable?
                                                    // Or just always remove the last one added?
                                                    for (idx, c) in
                                                        cables_snapshot.iter().enumerate()
                                                    {
                                                        if c.from_module as usize == i
                                                            && c.from_port as usize == p
                                                        {
                                                            cable_to_remove = Some(c.clone());
                                                            cable_index = idx;
                                                        }
                                                    }

                                                    if let Some(c) = cable_to_remove {
                                                        cable_actions
                                                            .push(CableAction::Remove(cable_index));
                                                        self.drag_state = Some(DragState {
                                                            from_module: c.to_module as usize,
                                                            from_port: c.to_port as usize,
                                                            from_is_input: true, // Disconnected from Output, so other end is Input
                                                            original_cable: Some(c),
                                                        });
                                                    } else {
                                                        // No cable, start new
                                                        self.drag_state = Some(DragState {
                                                            from_module: i,
                                                            from_port: p,
                                                            from_is_input: false,
                                                            original_cable: None,
                                                        });
                                                    }
                                                }

                                                // Handle Drop
                                                let mut dropped = false;
                                                if let Some(drag) = &self.drag_state {
                                                    if ui.input(|i| i.pointer.any_released())
                                                        && resp.hovered()
                                                    {
                                                        // Released over this output port
                                                        // If dragging from Input -> Output
                                                        if drag.from_is_input {
                                                            // Create cable: Output (this) -> Input (drag.from)
                                                            cable_actions.push(CableAction::Add(
                                                                i as u32,
                                                                p as u32,
                                                                drag.from_module as u32,
                                                                drag.from_port as u32,
                                                            ));
                                                            dropped = true;
                                                        }
                                                    }
                                                }
                                                if dropped {
                                                    self.drag_state = None;
                                                }

                                                let color = if let Some(drag) = &self.drag_state {
                                                    if drag.from_is_input && resp.hovered() {
                                                        Color32::WHITE // Highlight valid target
                                                    } else {
                                                        Color32::BLACK
                                                    }
                                                } else {
                                                    Color32::BLACK
                                                };

                                                ui.painter().circle_filled(
                                                    rect.center(),
                                                    6.0,
                                                    color,
                                                );
                                                ui.painter().circle_stroke(
                                                    rect.center(),
                                                    6.0,
                                                    Stroke::new(1.0, Color32::GRAY),
                                                );
                                                port_locations.insert((i, false, p), rect.center());
                                            });
                                        }
                                    });
                                }
                            });
                        });
                    });
                }

                // Apply deferred cable actions
                // Sort removals descending to preserve indices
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

                for action in cable_actions {
                    if let CableAction::Add(fm, fp, tm, tp) = action {
                        engine.add_cable(fm, fp, tm, tp);
                    }
                }

                // Draw Cables
                // Use the ScrollArea's painter so cables scroll and clip correctly
                // Drawing at the end ensures they are on top of modules
                let painter = ui.painter();

                for cable in engine.cables() {
                    let from_pos = port_locations.get(&(
                        cable.from_module as usize,
                        false, // output
                        cable.from_port as usize,
                    ));
                    let to_pos = port_locations.get(&(
                        cable.to_module as usize,
                        true, // input
                        cable.to_port as usize,
                    ));

                    if let (Some(&start), Some(&end)) = (from_pos, to_pos) {
                        // Draw bezier curve
                        let color = Color32::from_rgb(200, 200, 100); // Yellowish cable
                        let stroke = Stroke::new(3.0, color);

                        // Control points for bezier
                        // Curvature depends on distance?
                        let control_scale = (end - start).length() * 0.5;
                        let p1 = start + egui::vec2(0.0, control_scale.min(50.0)); // Down from output
                        let p2 = end - egui::vec2(0.0, control_scale.min(50.0)); // Up to input

                        let bezier = egui::epaint::CubicBezierShape::from_points_stroke(
                            [start, p1, p2, end],
                            false,
                            Color32::TRANSPARENT, // fill
                            stroke,
                        );
                        painter.add(bezier);
                    }
                }

                // Draw Dragged Cable
                if let Some(drag) = &self.drag_state {
                    if let Some(pointer_pos) = ui.ctx().pointer_hover_pos() {
                        let from_pos = port_locations.get(&(
                            drag.from_module,
                            drag.from_is_input, // The fixed end
                            drag.from_port,
                        ));

                        if let Some(&start) = from_pos {
                            // Draw bezier
                            let color = Color32::from_rgb(200, 200, 100);
                            let stroke = Stroke::new(3.0, color);
                            let end = pointer_pos;

                            let control_scale = (end - start).length() * 0.5;
                            // If fixed end is Input, curve goes LEFT (-x). If Output, curve goes RIGHT (+x)?
                            // No, Inputs are on Left, Outputs on Right usually?
                            // In my layout: Inputs block, then space, then Outputs block.
                            // But usually Inputs accept cable from Left?
                            // Let's stick to vertical offset for now as before.
                            // Before: p1 = start + (0, 50). p2 = end - (0, 50).
                            // If dragging from Input (Fixed end is Output), start is Output.
                            // If dragging from Output (Fixed end is Input), start is Input.

                            // To make it look natural:
                            // Output (fixed) -> Input (mouse): Start Down, End Up.
                            // Input (fixed) -> Output (mouse): Start Up, End Down.

                            let (p1_dy, p2_dy) = if !drag.from_is_input {
                                // Fixed is Output (Start Down), Mouse is Input (End Up)
                                (control_scale.min(50.0), -control_scale.min(50.0))
                            } else {
                                // Fixed is Input (Start Up?), Mouse is Output (End Down?)
                                // Actually Inputs usually come from above or below?
                                // Let's just use the same logic as connected cables:
                                // Output -> Input.
                                // If I am holding the input plug, I am "the input".
                                // So from Output (start) down, to Mouse (end) up.
                                // If I am holding the output plug, I am "the output".
                                // So from Input (start) up, to Mouse (end) down.
                                (-control_scale.min(50.0), control_scale.min(50.0))
                            };

                            let p1 = start + egui::vec2(0.0, p1_dy);
                            let p2 = end + egui::vec2(0.0, p2_dy);

                            let bezier = egui::epaint::CubicBezierShape::from_points_stroke(
                                [start, p1, p2, end],
                                false,
                                Color32::TRANSPARENT,
                                stroke,
                            );
                            painter.add(bezier);
                        }
                    }

                    // Handle Cancel (Release over nothing)
                    if ui.input(|i| i.pointer.any_released()) {
                        // If we are here, it means no port handled the drop
                        // Restore original
                        if let Some(c) = &drag.original_cable {
                            engine.add_cable(c.from_module, c.from_port, c.to_module, c.to_port);
                        }
                        self.drag_state = None;
                    }
                }
            });
        });

        // Request repaint to keep UI responsive
        ctx.request_repaint();
    }
}

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions::default();
    eframe::run_native("Rack 2 Rust", native_options, Box::new(|cc| Box::new(RackApp::new(cc))))
}
