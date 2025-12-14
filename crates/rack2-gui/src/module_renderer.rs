use crate::types::{CableAction, DragState, ModuleDragState, RenderContext};
use eframe::egui::{self, Color32, Stroke};
use rack2_core::graph::Cable;

pub fn draw_module(
    ui: &mut egui::Ui,
    i: usize,
    module: &mut dyn rack2_plugin_api::Module,
    rect: egui::Rect,
    is_dragged: bool,
    ctx: &mut RenderContext,
) {
    // Create a child UI at the specific rect
    let mut ui = ui.child_ui(rect, egui::Layout::top_down(egui::Align::Min));
    // ui.painter().rect_stroke(rect, 0.0, Stroke::new(1.0, Color32::RED)); // Debug bounds

    // Draw Module Background
    ui.painter()
        .rect_filled(rect, 3.0, Color32::from_rgb(40, 40, 40));
    ui.painter()
        .rect_stroke(rect, 3.0, Stroke::new(1.0, Color32::from_gray(80)));

    ui.push_id(i, |ui| {
        ui.vertical(|ui| {
            ui.add_space(4.0 * ctx.zoom);
            // Header with Drag Interaction
            let header_height = 30.0 * ctx.zoom;
            let (header_rect, header_resp) = ui.allocate_exact_size(
                egui::vec2(ui.available_width(), header_height),
                egui::Sense::click_and_drag(),
            );

            // Draw Header Background (optional, for visual feedback)
            ui.painter()
                .rect_filled(header_rect, 2.0, Color32::from_rgb(60, 60, 60));

            // Draw Header Text
            ui.painter().text(
                header_rect.center(),
                egui::Align2::CENTER_CENTER,
                format!("{} [{}]", module.name(), i),
                egui::FontId::proportional(16.0 * ctx.zoom),
                Color32::WHITE,
            );

            if header_resp.drag_started() && !is_dragged {
                if let Some(ptr) = ui.input(|i| i.pointer.hover_pos()) {
                    // Start Drag
                    if ctx.visual_positions.get(i).is_some() {
                        let offset = rect.min - ptr;
                        *ctx.module_drag = Some(ModuleDragState { index: i, offset });
                    }
                }
            }

            if is_dragged {
                ui.label(egui::RichText::new("DRAGGING").color(Color32::YELLOW));
            }

            // Padding for content
            ui.add_space(10.0 * ctx.zoom);
            ui.horizontal(|ui| {
                ui.add_space(10.0 * ctx.zoom);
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

                            let old_val = val;
                            let response = ui.add(egui::Slider::new(&mut val, range).text(module.param_name(p)));
                            
                            if response.drag_started() {
                                *ctx.undo_param_change = Some((i, p, old_val));
                            }
                            
                            if response.changed() {
                                module.set_param(p, val);
                                *ctx.is_dirty = true;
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
                                            egui::vec2(16.0 * ctx.zoom, 16.0 * ctx.zoom),
                                            egui::Sense::click_and_drag(),
                                        );

                                        // Handle Cable Drag Start / Hover / Click select
                                        if resp.drag_started() {
                                            *ctx.port_interaction_active = true;
                                            *ctx.drag_success = false;
                                            // Find top-most cable to this input
                                            let mut last_idx: Option<usize> = None;
                                            let mut last_cable: Option<Cable> = None;
                                            for (idx, c) in ctx.cables_snapshot.iter().enumerate() {
                                                if c.to_module as usize == i
                                                    && c.to_port as usize == p
                                                {
                                                    last_idx = Some(idx);
                                                    last_cable = Some(c.clone());
                                                }
                                            }

                                            if let (Some(cable_index), Some(c)) =
                                                (last_idx, last_cable)
                                            {
                                                ctx.cable_actions
                                                    .push(CableAction::Remove(cable_index));
                                                *ctx.drag_state = Some(DragState {
                                                    from_module: c.from_module as usize,
                                                    from_port: c.from_port as usize,
                                                    from_is_input: false,
                                                    original_cable: Some(c),
                                                });
                                            } else {
                                                // No existing cable: do not start a new cable here on simple drag
                                                // Prevent accidental cable creation from inputs
                                            }
                                        }

                                        if resp.hovered() {
                                            *ctx.port_interaction_active = true;
                                            *ctx.hovered_port = Some((i, true, p));
                                        }
                                        if resp.clicked() {
                                            *ctx.port_interaction_active = true;
                                            // Select top-most cable connected into this input
                                            let mut sel = None;
                                            for (idx, c) in ctx.cables_snapshot.iter().enumerate() {
                                                if c.to_module as usize == i
                                                    && c.to_port as usize == p
                                                {
                                                    sel = Some(idx);
                                                }
                                            }
                                            *ctx.selected_cable = sel;
                                        }

                                        // Handle Cable Drop
                                        let mut dropped = false;
                                        if let Some(drag) = ctx.drag_state {
                                            if ui.input(|i| i.pointer.any_released())
                                                && resp.hovered()
                                            {
                                                if !drag.from_is_input {
                                                    ctx.cable_actions.push(CableAction::Add(
                                                        drag.from_module as u32,
                                                        drag.from_port as u32,
                                                        i as u32,
                                                        p as u32,
                                                    ));
                                                    dropped = true;
                                                    *ctx.drag_success = true;
                                                }
                                            }
                                        }
                                        if dropped {
                                            *ctx.drag_state = None;
                                        }

                                        let color = if let Some(drag) = ctx.drag_state {
                                            if !drag.from_is_input && resp.hovered() {
                                                Color32::WHITE
                                            } else {
                                                Color32::from_rgb(40, 40, 40)
                                            }
                                        } else {
                                            Color32::from_rgb(40, 40, 40)
                                        };

                                        ui.painter().circle_filled(
                                            rect.center(),
                                            6.0 * ctx.zoom,
                                            color,
                                        );
                                        ui.painter().circle_stroke(
                                            rect.center(),
                                            6.0 * ctx.zoom,
                                            Stroke::new(1.0 * ctx.zoom, Color32::GRAY),
                                        );
                                        ctx.port_locations.insert((i, true, p), rect.center());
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
                                            egui::vec2(16.0 * ctx.zoom, 16.0 * ctx.zoom),
                                            egui::Sense::click_and_drag(),
                                        );

                                        if resp.drag_started() {
                                            *ctx.port_interaction_active = true;
                                            *ctx.drag_success = false;
                                            // Find top-most cable from this output
                                            let mut last_idx: Option<usize> = None;
                                            let mut last_cable: Option<Cable> = None;
                                            for (idx, c) in ctx.cables_snapshot.iter().enumerate() {
                                                if c.from_module as usize == i
                                                    && c.from_port as usize == p
                                                {
                                                    last_idx = Some(idx);
                                                    last_cable = Some(c.clone());
                                                }
                                            }

                                            if let (Some(cable_index), Some(c)) =
                                                (last_idx, last_cable)
                                            {
                                                ctx.cable_actions
                                                    .push(CableAction::Remove(cable_index));
                                                *ctx.drag_state = Some(DragState {
                                                    from_module: c.to_module as usize,
                                                    from_port: c.to_port as usize,
                                                    from_is_input: true,
                                                    original_cable: Some(c),
                                                });
                                            } else {
                                                // No existing cable: allow creating a new cable from output
                                                *ctx.drag_state = Some(DragState {
                                                    from_module: i,
                                                    from_port: p,
                                                    from_is_input: false,
                                                    original_cable: None,
                                                });
                                            }
                                        }

                                        if resp.hovered() {
                                            *ctx.port_interaction_active = true;
                                            *ctx.hovered_port = Some((i, false, p));
                                        }
                                        if resp.clicked() {
                                            *ctx.port_interaction_active = true;
                                            // Select top-most cable coming from this output
                                            let mut sel = None;
                                            for (idx, c) in ctx.cables_snapshot.iter().enumerate() {
                                                if c.from_module as usize == i
                                                    && c.from_port as usize == p
                                                {
                                                    sel = Some(idx);
                                                }
                                            }
                                            *ctx.selected_cable = sel;
                                        }

                                        // Handle Drop
                                        let mut dropped = false;
                                        if let Some(drag) = ctx.drag_state {
                                            if ui.input(|i| i.pointer.any_released())
                                                && resp.hovered()
                                            {
                                                if drag.from_is_input {
                                                    ctx.cable_actions.push(CableAction::Add(
                                                        i as u32,
                                                        p as u32,
                                                        drag.from_module as u32,
                                                        drag.from_port as u32,
                                                    ));
                                                    dropped = true;
                                                    *ctx.drag_success = true;
                                                }
                                            }
                                        }
                                        if dropped {
                                            *ctx.drag_state = None;
                                        }

                                        let color = if let Some(drag) = ctx.drag_state {
                                            if drag.from_is_input && resp.hovered() {
                                                Color32::WHITE
                                            } else {
                                                Color32::from_rgb(40, 40, 40)
                                            }
                                        } else {
                                            Color32::from_rgb(40, 40, 40)
                                        };

                                        ui.painter().circle_filled(
                                            rect.center(),
                                            6.0 * ctx.zoom,
                                            color,
                                        );
                                        ui.painter().circle_stroke(
                                            rect.center(),
                                            6.0 * ctx.zoom,
                                            Stroke::new(1.0 * ctx.zoom, Color32::GRAY),
                                        );
                                        ctx.port_locations.insert((i, false, p), rect.center());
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
}
