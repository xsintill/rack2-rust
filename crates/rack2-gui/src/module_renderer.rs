use crate::settings_manager::KnobMode;
use crate::types::{CableAction, DragState, ModuleDragState, RenderContext};
// use crate::AppEvent; // Not used
use egui::{Color32, Stroke};
// use rack2_plugin_api::Module; // Trait methods used, so it must be in scope if not prelude, but usually available via method call if trait is imported.
// It seems `module` is passed as `&mut dyn Module`, so we need the trait in scope to call methods?
// Actually methods on trait objects are available.

use rack2_core::graph::Cable;

#[cfg(test)]
#[path = "module_renderer.test.rs"]
mod tests;

pub fn draw_module(
    ui: &mut egui::Ui,
    i: usize,
    module: &mut dyn rack2_plugin_api::Module,
    rect: egui::Rect,
    is_bypassed: bool,
    ctx: &mut RenderContext,
) {
    // Create a child UI at the specific rect
    let mut ui = ui.child_ui(rect, egui::Layout::top_down(egui::Align::Min));

    // Adjust text color based on theme
    let is_dark_panel = ctx.settings.prefer_dark_panels;
    if is_dark_panel {
        ui.style_mut().visuals.override_text_color = Some(Color32::WHITE);
    } else {
        ui.style_mut().visuals.override_text_color = Some(Color32::BLACK);
    }

    let is_dragged = ctx.module_drag.as_ref().is_some_and(|d| d.index == i);
    let is_selected = ctx.selected_modules.contains(&i);
    let b = ctx.rack_brightness;

    // Helper to scale color by brightness
    let scale_color = |c: Color32| -> Color32 {
        Color32::from_rgb(
            (c.r() as f32 * b) as u8,
            (c.g() as f32 * b) as u8,
            (c.b() as f32 * b) as u8,
        )
    };

    // Draw Module Background
    let (r, g, b) = if ctx.settings.prefer_dark_panels {
        module.dark_panel_color()
    } else {
        module.light_panel_color()
    };
    ui.painter().rect_filled(rect, 3.0, scale_color(Color32::from_rgb(r, g, b)));

    // Stroke
    let stroke_color = if ctx.settings.prefer_dark_panels {
        Color32::from_gray(80)
    } else {
        Color32::from_gray(180)
    };
    ui.painter().rect_stroke(rect, 3.0, Stroke::new(1.0, scale_color(stroke_color)));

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
            ui.painter().rect_filled(header_rect, 2.0, scale_color(Color32::from_rgb(60, 60, 60)));

            // Draw Header Text
            ui.painter().text(
                header_rect.center(),
                egui::Align2::CENTER_CENTER,
                format!("{} [{}]", module.name(), i),
                egui::FontId::proportional(16.0 * ctx.zoom),
                scale_color(Color32::WHITE),
            );

            if header_resp.clicked() {
                if ui.input(|i| i.modifiers.shift) {
                    if ctx.selected_modules.contains(&i) {
                        ctx.selected_modules.remove(&i);
                    } else {
                        ctx.selected_modules.insert(i);
                    }
                } else {
                    ctx.selected_modules.clear();
                    ctx.selected_modules.insert(i);
                }
            }

            if header_resp.drag_started() && !is_dragged && !ctx.settings.lock_modules {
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
                    if module.name() == "Mixer" {
                        draw_mixer(ui, i, module, ctx);
                    } else {
                        // Params
                        if module.num_params() > 0 {
                            ui.label("Parameters:");
                            if module.name() == "Sequencer" && module.num_params() == 8 {
                                ui.columns(4, |columns| {
                                    for (col, column_ui) in columns.iter_mut().enumerate().take(4) {
                                        column_ui.vertical(|ui| {
                                            draw_param_knob(ui, i, col, module, ctx);
                                            draw_param_knob(ui, i, col + 4, module, ctx);
                                        });
                                    }
                                });
                            } else {
                                for p in 0..module.num_params() {
                                    draw_param_knob(ui, i, p, module, ctx);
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

                                            let is_connected =
                                                ctx.cables_snapshot.iter().any(|c| {
                                                    c.to_module as usize == i
                                                        && c.to_port as usize == p
                                                });

                                            // Handle Cable Drag Start / Hover / Click select

                                            if resp.drag_started() {
                                                *ctx.port_interaction_active = true;
                                                *ctx.drag_success = false;
                                                // Find top-most cable to this input
                                                let mut last_idx: Option<usize> = None;
                                                let mut last_cable: Option<Cable> = None;
                                                for (idx, c) in
                                                    ctx.cables_snapshot.iter().enumerate()
                                                {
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
                                                        color: c.color.clone(),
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

                                            if ctx.show_tooltips && resp.hovered() {
                                                let name = module.input_name(p);
                                                let tooltip_pos = resp.rect.max;
                                                egui::show_tooltip_at(
                                                    ui.ctx(),
                                                    egui::Id::new("t_in").with(i).with(p),
                                                    Some(tooltip_pos),
                                                    |ui| {
                                                        if is_connected {
                                                            let val = module
                                                                .get_input_buffer(p)
                                                                .and_then(|b| b.first().copied())
                                                                .unwrap_or(0.0);
                                                            ui.label(format!(
                                                                "{}: {:.2} V",
                                                                name, val
                                                            ));
                                                        } else {
                                                            ui.label(name);
                                                        }
                                                    },
                                                );
                                            }

                                            if resp.clicked() {
                                                *ctx.port_interaction_active = true;
                                                // Select top-most cable connected into this input
                                                let mut sel = None;
                                                for (idx, c) in
                                                    ctx.cables_snapshot.iter().enumerate()
                                                {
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
                                                    && !drag.from_is_input
                                                {
                                                    let color = drag.color.clone();
                                                    ctx.cable_actions.push(CableAction::Add(
                                                        drag.from_module as u32,
                                                        drag.from_port as u32,
                                                        i as u32,
                                                        p as u32,
                                                        color,
                                                    ));
                                                    dropped = true;
                                                    *ctx.drag_success = true;
                                                }
                                            }
                                            if dropped {
                                                *ctx.drag_state = None;
                                            }

                                            // Draw the Jack
                                            // Metallic/silver ring
                                            ui.painter().circle_filled(
                                                rect.center(),
                                                8.0 * ctx.zoom,
                                                scale_color(Color32::from_gray(200)),
                                            );
                                            ui.painter().circle_stroke(
                                                rect.center(),
                                                8.0 * ctx.zoom,
                                                Stroke::new(
                                                    1.0 * ctx.zoom,
                                                    scale_color(Color32::from_gray(100)),
                                                ),
                                            );

                                            // Inner hole
                                            let color = if let Some(drag) = ctx.drag_state {
                                                if !drag.from_is_input && resp.hovered() {
                                                    Color32::WHITE
                                                } else if is_connected {
                                                    let val = module
                                                        .get_input_buffer(p)
                                                        .and_then(|b| b.first().copied())
                                                        .unwrap_or(0.0);

                                                    // Map voltage to brightness.
                                                    // 0V -> Dim Green (Active/Connected)
                                                    // High V -> Bright Green/White
                                                    let brightness =
                                                        (val.abs() / 10.0).clamp(0.0, 1.0);

                                                    // Dim Green: (0, 100, 0)
                                                    // Bright Green: (100, 255, 100)
                                                    let r = (0.0 + 100.0 * brightness) as u8;
                                                    let g = (100.0 + 155.0 * brightness) as u8;
                                                    let b = (0.0 + 100.0 * brightness) as u8;

                                                    Color32::from_rgb(r, g, b)
                                                } else {
                                                    scale_color(Color32::from_rgb(10, 10, 10))
                                                }
                                            } else if is_connected {
                                                let val = module
                                                    .get_input_buffer(p)
                                                    .and_then(|b| b.first().copied())
                                                    .unwrap_or(0.0);
                                                let brightness = (val.abs() / 10.0).clamp(0.0, 1.0);

                                                let r = (0.0 + 100.0 * brightness) as u8;
                                                let g = (100.0 + 155.0 * brightness) as u8;
                                                let b = (0.0 + 100.0 * brightness) as u8;

                                                Color32::from_rgb(r, g, b)
                                            } else {
                                                scale_color(Color32::from_rgb(10, 10, 10))
                                            };

                                            ui.painter().circle_stroke(
                                                rect.center(),
                                                5.0 * ctx.zoom,
                                                Stroke::new(
                                                    1.0 * ctx.zoom,
                                                    scale_color(Color32::from_rgb(30, 30, 30)),
                                                ),
                                            );

                                            // Draw Bloom/Halo
                                            if ctx.halo_brightness > 0.0 {
                                                let max_c = color.r().max(color.g()).max(color.b());
                                                if max_c > 40 {
                                                    let brightness_factor = (max_c as f32) / 255.0;
                                                    let halo_radius = (5.0 * ctx.zoom)
                                                        + (20.0
                                                            * ctx.zoom
                                                            * ctx.halo_brightness
                                                            * brightness_factor);
                                                    let alpha = (100.0
                                                        * ctx.halo_brightness
                                                        * brightness_factor)
                                                        as u8;
                                                    let halo_color =
                                                        Color32::from_rgba_unmultiplied(
                                                            color.r(),
                                                            color.g(),
                                                            color.b(),
                                                            alpha,
                                                        );
                                                    let transparent_color =
                                                        Color32::from_rgba_unmultiplied(
                                                            color.r(),
                                                            color.g(),
                                                            color.b(),
                                                            0,
                                                        );

                                                    let mut mesh = egui::Mesh::default();
                                                    let center = rect.center();

                                                    // Center vertex
                                                    mesh.vertices.push(egui::epaint::Vertex {
                                                        pos: center,
                                                        uv: egui::Pos2::ZERO,
                                                        color: halo_color,
                                                    });

                                                    let n_steps = 32;
                                                    for i in 0..n_steps {
                                                        let angle = (i as f32 / n_steps as f32)
                                                            * std::f32::consts::TAU;
                                                        let pos = center
                                                            + egui::vec2(angle.cos(), angle.sin())
                                                                * halo_radius;
                                                        mesh.vertices.push(egui::epaint::Vertex {
                                                            pos,
                                                            uv: egui::Pos2::ZERO,
                                                            color: transparent_color,
                                                        });
                                                    }

                                                    for i in 0..n_steps {
                                                        let next = (i + 1) % n_steps;
                                                        mesh.add_triangle(
                                                            0,
                                                            (i + 1) as u32,
                                                            (next + 1) as u32,
                                                        );
                                                    }

                                                    ui.painter().add(egui::Shape::mesh(mesh));
                                                }
                                            }

                                            ui.painter().circle_filled(
                                                rect.center(),
                                                5.0 * ctx.zoom,
                                                color,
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

                                            let is_connected =
                                                ctx.cables_snapshot.iter().any(|c| {
                                                    c.from_module as usize == i
                                                        && c.from_port as usize == p
                                                });

                                            if resp.drag_started() {
                                                *ctx.port_interaction_active = true;
                                                *ctx.drag_success = false;
                                                // Find top-most cable from this output
                                                let mut last_idx: Option<usize> = None;
                                                let mut last_cable: Option<Cable> = None;
                                                for (idx, c) in
                                                    ctx.cables_snapshot.iter().enumerate()
                                                {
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
                                                        color: c.color.clone(),
                                                    });
                                                } else {
                                                    // No existing cable: allow creating a new cable from output
                                                    *ctx.drag_state = Some(DragState {
                                                        from_module: i,
                                                        from_port: p,
                                                        from_is_input: false,
                                                        color: ctx.settings.get_next_cable_color(),
                                                    });
                                                }
                                            }

                                            if resp.hovered() {
                                                *ctx.port_interaction_active = true;
                                                *ctx.hovered_port = Some((i, false, p));
                                            }

                                            if ctx.show_tooltips && resp.hovered() {
                                                let name = module.output_name(p);
                                                let tooltip_pos = resp.rect.max;
                                                egui::show_tooltip_at(
                                                    ui.ctx(),
                                                    egui::Id::new("t_out").with(i).with(p),
                                                    Some(tooltip_pos),
                                                    |ui| {
                                                        if is_connected {
                                                            let val = module
                                                                .get_output_buffer(p)
                                                                .and_then(|b| b.first().copied())
                                                                .unwrap_or(0.0);
                                                            ui.label(format!(
                                                                "{}: {:.2} V",
                                                                name, val
                                                            ));
                                                        } else {
                                                            ui.label(name);
                                                        }
                                                    },
                                                );
                                            }

                                            if resp.clicked() {
                                                *ctx.port_interaction_active = true;
                                                // Select top-most cable coming from this output
                                                let mut sel = None;
                                                for (idx, c) in
                                                    ctx.cables_snapshot.iter().enumerate()
                                                {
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
                                                    && drag.from_is_input
                                                {
                                                    let color = drag.color.clone();
                                                    ctx.cable_actions.push(CableAction::Add(
                                                        i as u32,
                                                        p as u32,
                                                        drag.from_module as u32,
                                                        drag.from_port as u32,
                                                        color,
                                                    ));
                                                    dropped = true;
                                                    *ctx.drag_success = true;
                                                }
                                            }
                                            if dropped {
                                                *ctx.drag_state = None;
                                            }

                                            // Draw the Jack
                                            // Metallic/silver ring
                                            ui.painter().circle_filled(
                                                rect.center(),
                                                8.0 * ctx.zoom,
                                                scale_color(Color32::from_gray(200)),
                                            );
                                            ui.painter().circle_stroke(
                                                rect.center(),
                                                8.0 * ctx.zoom,
                                                Stroke::new(
                                                    1.0 * ctx.zoom,
                                                    scale_color(Color32::from_gray(100)),
                                                ),
                                            );

                                            let color = if let Some(drag) = ctx.drag_state {
                                                if drag.from_is_input && resp.hovered() {
                                                    Color32::WHITE
                                                } else if is_connected {
                                                    let val = module
                                                        .get_output_buffer(p)
                                                        .and_then(|b| b.first().copied())
                                                        .unwrap_or(0.0);
                                                    let brightness =
                                                        (val.abs() / 10.0).clamp(0.0, 1.0);

                                                    let r = (0.0 + 100.0 * brightness) as u8;
                                                    let g = (100.0 + 155.0 * brightness) as u8;
                                                    let b = (0.0 + 100.0 * brightness) as u8;
                                                    Color32::from_rgb(r, g, b)
                                                } else {
                                                    scale_color(Color32::from_rgb(10, 10, 10))
                                                }
                                            } else if is_connected {
                                                let val = module
                                                    .get_output_buffer(p)
                                                    .and_then(|b| b.first().copied())
                                                    .unwrap_or(0.0);
                                                let brightness = (val.abs() / 10.0).clamp(0.0, 1.0);

                                                let r = (0.0 + 100.0 * brightness) as u8;
                                                let g = (100.0 + 155.0 * brightness) as u8;
                                                let b = (0.0 + 100.0 * brightness) as u8;
                                                Color32::from_rgb(r, g, b)
                                            } else {
                                                scale_color(Color32::from_rgb(10, 10, 10))
                                            };

                                            ui.painter().circle_stroke(
                                                rect.center(),
                                                5.0 * ctx.zoom,
                                                Stroke::new(
                                                    1.0 * ctx.zoom,
                                                    scale_color(Color32::from_rgb(30, 30, 30)),
                                                ),
                                            );

                                            // Draw Bloom/Halo
                                            if ctx.halo_brightness > 0.0 {
                                                let max_c = color.r().max(color.g()).max(color.b());
                                                if max_c > 40 {
                                                    let brightness_factor = (max_c as f32) / 255.0;
                                                    let halo_radius = (5.0 * ctx.zoom)
                                                        + (20.0
                                                            * ctx.zoom
                                                            * ctx.halo_brightness
                                                            * brightness_factor);
                                                    let alpha = (100.0
                                                        * ctx.halo_brightness
                                                        * brightness_factor)
                                                        as u8;
                                                    let halo_color =
                                                        Color32::from_rgba_unmultiplied(
                                                            color.r(),
                                                            color.g(),
                                                            color.b(),
                                                            alpha,
                                                        );
                                                    let transparent_color =
                                                        Color32::from_rgba_unmultiplied(
                                                            color.r(),
                                                            color.g(),
                                                            color.b(),
                                                            0,
                                                        );

                                                    let mut mesh = egui::Mesh::default();
                                                    let center = rect.center();

                                                    // Center vertex
                                                    mesh.vertices.push(egui::epaint::Vertex {
                                                        pos: center,
                                                        uv: egui::Pos2::ZERO,
                                                        color: halo_color,
                                                    });

                                                    let n_steps = 32;
                                                    for i in 0..n_steps {
                                                        let angle = (i as f32 / n_steps as f32)
                                                            * std::f32::consts::TAU;
                                                        let pos = center
                                                            + egui::vec2(angle.cos(), angle.sin())
                                                                * halo_radius;
                                                        mesh.vertices.push(egui::epaint::Vertex {
                                                            pos,
                                                            uv: egui::Pos2::ZERO,
                                                            color: transparent_color,
                                                        });
                                                    }

                                                    for i in 0..n_steps {
                                                        let next = (i + 1) % n_steps;
                                                        mesh.add_triangle(
                                                            0,
                                                            (i + 1) as u32,
                                                            (next + 1) as u32,
                                                        );
                                                    }

                                                    ui.painter().add(egui::Shape::mesh(mesh));
                                                }
                                            }

                                            ui.painter().circle_filled(
                                                rect.center(),
                                                5.0 * ctx.zoom,
                                                color,
                                            );
                                            ctx.port_locations.insert((i, false, p), rect.center());
                                        });
                                    }
                                });
                            }
                        });
                    }
                });
            });
            ui.add_space(4.0);
        });
    });

    if is_bypassed {
        ui.painter().rect_filled(rect, 3.0, Color32::from_rgba_premultiplied(0, 0, 0, 150));
    }

    if is_selected {
        ui.painter().rect_filled(rect, 3.0, Color32::from_rgba_premultiplied(255, 0, 0, 80));
        ui.painter().rect_stroke(
            rect,
            3.0,
            Stroke::new(2.0, Color32::from_rgba_premultiplied(255, 0, 0, 255)),
        );
    }
}

fn draw_param_knob(
    ui: &mut egui::Ui,
    i: usize,
    p: usize,
    module: &mut dyn rack2_plugin_api::Module,
    ctx: &mut RenderContext,
) {
    let val = module.get_param(p);
    let range = module.param_range(p);
    let old_val = val;
    let name = module.param_name(p);

    let knob_diameter = 30.0 * ctx.zoom;
    let label_height = 12.0 * ctx.zoom;
    let led_height = if module.num_lights() > p { 14.0 * ctx.zoom } else { 0.0 };
    let total_height = knob_diameter + label_height + led_height + 4.0 * ctx.zoom;

    let (rect, response) =
        ui.allocate_at_least(egui::vec2(ui.available_width(), total_height), egui::Sense::drag());

    // Interaction Logic
    let mut new_val = val;
    let mut changed = false;

    // Common setup for Rotary modes
    let center_x = rect.center().x;
    let knob_diameter = 30.0 * ctx.zoom;
    let led_center_y = rect.min.y + led_height / 2.0;
    let center_y = rect.min.y + led_height + knob_diameter / 2.0 + 2.0 * ctx.zoom;
    let center = egui::pos2(center_x, center_y);
    let min_angle_deg: f32 = -135.0;
    let max_angle_deg: f32 = 135.0;
    let min_angle = min_angle_deg.to_radians();
    let max_angle = max_angle_deg.to_radians();

    match ctx.settings.knob_mode {
        KnobMode::Linear => {
            if response.drag_started() {
                *ctx.undo_param_change = Some((i, p, old_val));

                if ctx.settings.lock_cursor_while_dragging {
                    if let Some(pos) = response.interact_pointer_pos() {
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::CursorPosition(pos));
                    }
                }
            }

            if response.dragged() {
                if ctx.settings.lock_cursor_while_dragging {
                    ui.ctx().output_mut(|o| o.cursor_icon = egui::CursorIcon::None);
                    if let Some(pos) = response.interact_pointer_pos() {
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::CursorPosition(pos));
                    }
                }

                let delta = ui.input(|i| i.pointer.delta());
                let sensitivity = if ui.input(|i| i.modifiers.shift) { 0.1 } else { 1.0 };
                let range_span = range.end() - range.start();
                // Dragging 200px covers full range
                let change = -delta.y * (range_span / 200.0) * sensitivity;
                new_val = (val + change).clamp(*range.start(), *range.end());
                changed = true;
            }
        }
        KnobMode::RotaryAbsolute => {
            if response.drag_started() {
                *ctx.undo_param_change = Some((i, p, old_val));
            }
            if response.is_pointer_button_down_on() {
                if let Some(ptr_pos) = ui.input(|i| i.pointer.hover_pos()) {
                    let vec = ptr_pos - center;

                    // Normalize angle to be within reasonable range relative to -135 to 135
                    // -135 deg = -2.35 rad
                    // 135 deg = 2.35 rad
                    // atan2 returns -PI to PI.
                    // rotated by PI/2: -PI -> -PI/2 (top) -> 0 (right) ...

                    // Let's use VCV Rack logic approximation:
                    // Map angle directly to value.
                    // We need to handle the "dead zone" at the bottom.

                    // Simple projection:
                    // 0 is up (12 o'clock).
                    // -135 is bottom left (-2.35 rad)
                    // 135 is bottom right (2.35 rad)

                    // atan2(y, x) where y is down.
                    // x=0, y=-1 (up) -> atan2(-1, 0) = -PI/2
                    // x=-1, y=1 (bottom left) -> atan2(1, -1) = 3PI/4 = 2.35 (Wait, Y is down in screen coords)

                    // Screen coords: +Y is down.
                    // Center: (0,0)
                    // Up: (0, -1) -> atan2(-1, 0) = -PI/2 (-1.57)
                    // Left: (-1, 0) -> atan2(0, -1) = PI (3.14) or -PI
                    // Right: (1, 0) -> atan2(0, 1) = 0
                    // Down: (0, 1) -> atan2(1, 0) = PI/2 (1.57)

                    // We want 0 at -PI/2.
                    // Let's shift by +PI/2.
                    // Up: 0
                    // Right: PI/2
                    // Down: PI
                    // Left: -PI/2

                    let mut angle_shifted = vec.y.atan2(vec.x) + std::f32::consts::FRAC_PI_2;
                    if angle_shifted > std::f32::consts::PI {
                        angle_shifted -= 2.0 * std::f32::consts::PI;
                    }

                    // Now:
                    // Up (12 o'clock) = 0
                    // Right (3 o'clock) = PI/2 (1.57)
                    // Bottom Right (5 o'clock) ~= 2.35 (135 deg)
                    // Left (9 o'clock) = -PI/2 (-1.57)
                    // Bottom Left (7 o'clock) ~= -2.35 (-135 deg)

                    // Clamp to min/max angle
                    let clamped_angle = angle_shifted.clamp(min_angle, max_angle);

                    // Map back to value
                    let t = (clamped_angle - min_angle) / (max_angle - min_angle);
                    let range_span = range.end() - range.start();
                    new_val = range.start() + t * range_span;
                    changed = true;
                }
            }
        }
        KnobMode::RotaryRelative => {
            if response.drag_started() {
                *ctx.undo_param_change = Some((i, p, old_val));
                // We don't lock cursor for rotary, usually.
            }

            if response.dragged() {
                let delta = ui.input(|i| i.pointer.delta());
                // We can approximate rotary relative by using the perpendicular movement relative to the radius,
                // or just use the change in angle.

                if let Some(ptr_pos) = ui.input(|i| i.pointer.hover_pos()) {
                    let prev_pos = ptr_pos - delta;
                    let vec_curr = ptr_pos - center;
                    let vec_prev = prev_pos - center;

                    let angle_curr = vec_curr.y.atan2(vec_curr.x);
                    let angle_prev = vec_prev.y.atan2(vec_prev.x);

                    let mut angle_delta = angle_curr - angle_prev;

                    // Handle wrapping (jumping from PI to -PI or vice versa)
                    if angle_delta > std::f32::consts::PI {
                        angle_delta -= 2.0 * std::f32::consts::PI;
                    } else if angle_delta < -std::f32::consts::PI {
                        angle_delta += 2.0 * std::f32::consts::PI;
                    }

                    let sensitivity = if ui.input(|i| i.modifiers.shift) { 0.1 } else { 1.0 };

                    // Map angle delta to value change
                    // Total angle span is (max_angle - min_angle)
                    let angle_span = max_angle - min_angle;
                    let range_span = range.end() - range.start();

                    // Calculate value change based on angle fraction
                    let change = (angle_delta / angle_span) * range_span * sensitivity;

                    new_val = (val + change).clamp(*range.start(), *range.end());
                    changed = true;
                }
            }
        }
    }

    // Mouse Wheel Logic
    if ctx.settings.knob_scroll && response.hovered() {
        let scroll_delta = ui.input(|i| i.raw_scroll_delta);
        if scroll_delta.y.abs() > 0.0 {
            // If this is the first scroll event (conceptually), we might want to store old_val for undo.
            // However, without persistent state per-knob for "is_scrolling", it's hard to group them.
            // For now, we'll just update the value. Individual scroll ticks might flood undo if we aren't careful,
            // but since we only push undo on drag start in the other modes, maybe we can just set the value here.

            let range_span = range.end() - range.start();
            let base_sensitivity = 0.002; // Base factor to normalize scroll ticks
            let user_sensitivity = ctx.settings.knob_scroll_sensitivity;

            let mod_speed = if ui.input(|i| i.modifiers.ctrl) && ui.input(|i| i.modifiers.shift) {
                0.01
            } else if ui.input(|i| i.modifiers.ctrl) {
                0.1
            } else if ui.input(|i| i.modifiers.shift) {
                4.0
            } else {
                1.0
            };

            let change =
                scroll_delta.y * base_sensitivity * user_sensitivity * mod_speed * range_span;
            new_val = (val + change).clamp(*range.start(), *range.end());
            changed = true;
        }
    }

    // Calculate angle for visualization
    let range_span = range.end() - range.start();
    let t = if range_span > 0.0 { (new_val - range.start()) / range_span } else { 0.0 };
    let current_angle = min_angle + t * (max_angle - min_angle);
    let radius = knob_diameter / 2.0 - 4.0 * ctx.zoom;

    // Draw Range Arc (White bent line around knob)
    let arc_radius = radius + 3.0 * ctx.zoom;
    let n_points = 32;
    let mut points: Vec<egui::Pos2> = Vec::with_capacity(n_points + 1);
    for i in 0..=n_points {
        let t = i as f32 / n_points as f32;
        let mapped_angle = min_angle + t * (max_angle - min_angle);
        let math_angle = mapped_angle - std::f32::consts::FRAC_PI_2;
        points.push(center + egui::vec2(math_angle.cos(), math_angle.sin()) * arc_radius);
    }
    ui.painter().add(egui::Shape::line(points, Stroke::new(1.5 * ctx.zoom, Color32::WHITE)));

    // Draw Knob Body
    ui.painter().circle_filled(center, radius, Color32::from_gray(50));
    ui.painter().circle_stroke(
        center,
        radius,
        Stroke::new(1.0 * ctx.zoom, Color32::from_gray(100)),
    );

    // Draw Marker Line
    let math_angle = current_angle - std::f32::consts::FRAC_PI_2;
    let marker_end = center + egui::vec2(math_angle.cos(), math_angle.sin()) * (radius * 0.8);
    ui.painter().line_segment([center, marker_end], Stroke::new(2.0 * ctx.zoom, Color32::WHITE));

    // Draw Label
    ui.painter().text(
        egui::pos2(center_x, rect.max.y - label_height / 2.0),
        egui::Align2::CENTER_CENTER,
        &name,
        egui::FontId::proportional(10.0 * ctx.zoom),
        Color32::from_gray(200),
    );

    // Draw LED if applicable
    if module.num_lights() > p {
        let light_val = module.get_light(p);

        let color = if light_val > 0.0 {
            // Bright green
            let brightness = light_val.clamp(0.0, 1.0);
            let r = (0.0 + 50.0 * brightness) as u8;
            let g = (100.0 + 155.0 * brightness) as u8;
            let b = (0.0 + 50.0 * brightness) as u8;
            Color32::from_rgb(r, g, b)
        } else {
            // Dark green/off
            Color32::from_rgb(10, 30, 10)
        };

        let led_radius = 4.0 * ctx.zoom;
        let led_center = egui::pos2(center_x, led_center_y);

        // Halo effect
        if light_val > 0.5 {
            let halo_color = Color32::from_rgba_unmultiplied(
                color.r(),
                color.g(),
                color.b(),
                100, // Alpha
            );
            ui.painter().circle_filled(led_center, led_radius * 2.0, halo_color);
        }

        ui.painter().circle_filled(led_center, led_radius, color);
        ui.painter().circle_stroke(
            led_center,
            led_radius,
            Stroke::new(1.0, Color32::from_gray(50)),
        );
    }

    if changed {
        if ui.input(|i| i.modifiers.shift) {
            if let Some(step) = module.param_quantize_step(p) {
                new_val = (new_val / step).round() * step;
            }
        }

        if new_val != val {
            module.set_param(p, new_val);
            *ctx.is_dirty = true;
        }
    }

    if ctx.show_tooltips && response.hovered() {
        egui::show_tooltip_at(
            ui.ctx(),
            egui::Id::new("t_param").with(i).with(p),
            Some(response.rect.max),
            |ui| {
                ui.label(format!("{}: {:.2}", name, val));
            },
        );
    }
}
pub fn draw_port_jack(
    ui: &mut egui::Ui,
    i: usize,
    p: usize,
    is_input: bool,
    module: &mut dyn rack2_plugin_api::Module,
    ctx: &mut RenderContext,
) {
    let b = ctx.rack_brightness;
    let scale_color = |c: egui::Color32| -> egui::Color32 {
        egui::Color32::from_rgb(
            (c.r() as f32 * b) as u8,
            (c.g() as f32 * b) as u8,
            (c.b() as f32 * b) as u8,
        )
    };

    let (rect, resp) = ui.allocate_exact_size(
        egui::vec2(16.0 * ctx.zoom, 16.0 * ctx.zoom),
        egui::Sense::click_and_drag(),
    );

    let is_connected = ctx.cables_snapshot.iter().any(|c| {
        if is_input {
            c.to_module as usize == i && c.to_port as usize == p
        } else {
            c.from_module as usize == i && c.from_port as usize == p
        }
    });

    if resp.drag_started() {
        *ctx.port_interaction_active = true;
        *ctx.drag_success = false;

        let mut last_idx: Option<usize> = None;
        let mut last_cable: Option<rack2_core::graph::Cable> = None;
        for (idx, c) in ctx.cables_snapshot.iter().enumerate() {
            let match_cond = if is_input {
                c.to_module as usize == i && c.to_port as usize == p
            } else {
                c.from_module as usize == i && c.from_port as usize == p
            };
            if match_cond {
                last_idx = Some(idx);
                last_cable = Some(c.clone());
            }
        }

        if let (Some(cable_index), Some(c)) = (last_idx, last_cable) {
            ctx.cable_actions.push(CableAction::Remove(cable_index));
            *ctx.drag_state = Some(DragState {
                from_module: if is_input { c.from_module as usize } else { c.to_module as usize },
                from_port: if is_input { c.from_port as usize } else { c.to_port as usize },
                from_is_input: is_input,
                color: c.color.clone(),
            });
        } else if !is_input {
            *ctx.drag_state = Some(DragState {
                from_module: i,
                from_port: p,
                from_is_input: false,
                color: ctx.settings.get_next_cable_color(),
            });
        }
    }

    if resp.hovered() {
        *ctx.port_interaction_active = true;
        *ctx.hovered_port = Some((i, is_input, p));
    }

    if ctx.show_tooltips && resp.hovered() {
        let name = if is_input { module.input_name(p) } else { module.output_name(p) };
        let tooltip_pos = resp.rect.max;
        egui::show_tooltip_at(
            ui.ctx(),
            egui::Id::new(if is_input { "t_in" } else { "t_out" }).with(i).with(p),
            Some(tooltip_pos),
            |ui| {
                if is_connected {
                    let val = if is_input {
                        module.get_input_buffer(p)
                    } else {
                        module.get_output_buffer(p)
                    }
                    .and_then(|b| b.first().copied())
                    .unwrap_or(0.0);
                    ui.label(format!("{}: {:.2} V", name, val));
                } else {
                    ui.label(name);
                }
            },
        );
    }

    if resp.clicked() {
        *ctx.port_interaction_active = true;
        let mut sel = None;
        for (idx, c) in ctx.cables_snapshot.iter().enumerate() {
            let match_cond = if is_input {
                c.to_module as usize == i && c.to_port as usize == p
            } else {
                c.from_module as usize == i && c.from_port as usize == p
            };
            if match_cond {
                sel = Some(idx);
            }
        }
        *ctx.selected_cable = sel;
    }

    let mut dropped = false;
    if let Some(drag) = ctx.drag_state {
        if ui.input(|i| i.pointer.any_released()) && resp.hovered() {
            if is_input && !drag.from_is_input {
                let color = drag.color.clone();
                ctx.cable_actions.push(CableAction::Add(
                    drag.from_module as u32,
                    drag.from_port as u32,
                    i as u32,
                    p as u32,
                    color,
                ));
                dropped = true;
                *ctx.drag_success = true;
            } else if !is_input && drag.from_is_input {
                let color = drag.color.clone();
                ctx.cable_actions.push(CableAction::Add(
                    i as u32,
                    p as u32,
                    drag.from_module as u32,
                    drag.from_port as u32,
                    color,
                ));
                dropped = true;
                *ctx.drag_success = true;
            }
        }
    }
    if dropped {
        *ctx.drag_state = None;
    }

    ui.painter().circle_filled(
        rect.center(),
        8.0 * ctx.zoom,
        scale_color(egui::Color32::from_gray(200)),
    );
    ui.painter().circle_stroke(
        rect.center(),
        8.0 * ctx.zoom,
        egui::Stroke::new(1.0 * ctx.zoom, scale_color(egui::Color32::from_gray(100))),
    );

    let val = if is_connected {
        if is_input { module.get_input_buffer(p) } else { module.get_output_buffer(p) }
            .and_then(|b| b.first().copied())
            .unwrap_or(0.0)
    } else {
        0.0
    };

    let color = if let Some(drag) = ctx.drag_state {
        if (is_input && !drag.from_is_input || !is_input && drag.from_is_input) && resp.hovered() {
            egui::Color32::WHITE
        } else if is_connected {
            let brightness = (val.abs() / 10.0).clamp(0.0, 1.0);
            let r = (0.0 + 100.0 * brightness) as u8;
            let g = (100.0 + 155.0 * brightness) as u8;
            let b = (0.0 + 100.0 * brightness) as u8;
            egui::Color32::from_rgb(r, g, b)
        } else {
            scale_color(egui::Color32::from_rgb(10, 10, 10))
        }
    } else if is_connected {
        let brightness = (val.abs() / 10.0).clamp(0.0, 1.0);
        let r = (0.0 + 100.0 * brightness) as u8;
        let g = (100.0 + 155.0 * brightness) as u8;
        let b = (0.0 + 100.0 * brightness) as u8;
        egui::Color32::from_rgb(r, g, b)
    } else {
        scale_color(egui::Color32::from_rgb(10, 10, 10))
    };

    ui.painter().circle_stroke(
        rect.center(),
        5.0 * ctx.zoom,
        egui::Stroke::new(1.0 * ctx.zoom, scale_color(egui::Color32::from_rgb(30, 30, 30))),
    );

    if ctx.halo_brightness > 0.0 {
        let max_c = color.r().max(color.g()).max(color.b());
        if max_c > 40 {
            let brightness_factor = (max_c as f32) / 255.0;
            let halo_radius =
                (5.0 * ctx.zoom) + (20.0 * ctx.zoom * ctx.halo_brightness * brightness_factor);
            let alpha = (100.0 * ctx.halo_brightness * brightness_factor) as u8;
            let halo_color =
                egui::Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha);
            let transparent_color =
                egui::Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 0);

            let mut mesh = egui::Mesh::default();
            let center = rect.center();

            mesh.vertices.push(egui::epaint::Vertex {
                pos: center,
                uv: egui::Pos2::ZERO,
                color: halo_color,
            });

            let n_steps = 32;
            for i in 0..n_steps {
                let angle = (i as f32 / n_steps as f32) * std::f32::consts::TAU;
                let pos = center + egui::vec2(angle.cos(), angle.sin()) * halo_radius;
                mesh.vertices.push(egui::epaint::Vertex {
                    pos,
                    uv: egui::Pos2::ZERO,
                    color: transparent_color,
                });
            }

            for i in 0..n_steps {
                let next = (i + 1) % n_steps;
                mesh.add_triangle(0, (i + 1) as u32, (next + 1) as u32);
            }

            ui.painter().add(egui::Shape::mesh(mesh));
        }
    }

    ui.painter().circle_filled(rect.center(), 5.0 * ctx.zoom, color);
    ctx.port_locations.insert((i, is_input, p), rect.center());
}
fn draw_mixer(
    ui: &mut egui::Ui,
    i: usize,
    module: &mut dyn rack2_plugin_api::Module,
    ctx: &mut RenderContext,
) {
    let num_channels = 8;
    ui.horizontal(|ui| {
        for ch in 0..num_channels {
            ui.vertical(|ui| {
                ui.set_width(30.0 * ctx.zoom);

                // Label
                let mut label = module.get_string_param(ch);
                if ui
                    .add(egui::TextEdit::singleline(&mut label).desired_width(30.0 * ctx.zoom))
                    .changed()
                {
                    module.set_string_param(ch, label);
                }

                ui.add_space(5.0 * ctx.zoom);

                // Ports: L In, R In, Vol CV, Pan CV
                ui.label("L");
                draw_port_jack(ui, i, ch, true, module, ctx);
                ui.label("R");
                draw_port_jack(ui, i, ch + num_channels, true, module, ctx);
                ui.label("V");
                draw_port_jack(ui, i, ch + num_channels * 2, true, module, ctx);
                ui.label("P");
                draw_port_jack(ui, i, ch + num_channels * 3, true, module, ctx);

                ui.add_space(5.0 * ctx.zoom);

                // Pan Knob
                ui.label("Pan");
                draw_param_knob(ui, i, ch + num_channels, module, ctx);

                ui.add_space(5.0 * ctx.zoom);

                // Fader & Meter
                ui.horizontal(|ui| {
                    // Fader (Vertical Slider)
                    let mut val = module.get_param(ch);
                    if ui
                        .add(
                            egui::Slider::new(&mut val, 0.0..=1.0)
                                .vertical()
                                .show_value(false)
                                .clamp_to_range(true),
                        )
                        .changed()
                    {
                        module.set_param(ch, val);
                    }

                    // Meter L
                    let meter_l = module.get_light(ch);
                    let (rect, _) = ui.allocate_exact_size(
                        egui::vec2(5.0 * ctx.zoom, 100.0),
                        egui::Sense::hover(),
                    );
                    ui.painter().rect_filled(rect, 0.0, egui::Color32::from_gray(30));
                    let h_l = rect.height() * meter_l.clamp(0.0, 1.0);
                    let fill_rect_l = egui::Rect::from_min_max(
                        egui::pos2(rect.min.x, rect.max.y - h_l),
                        rect.max,
                    );
                    ui.painter().rect_filled(fill_rect_l, 0.0, egui::Color32::GREEN);

                    // Meter R
                    let meter_r = module.get_light(ch + num_channels);
                    let (rect_r, _) = ui.allocate_exact_size(
                        egui::vec2(5.0 * ctx.zoom, 100.0),
                        egui::Sense::hover(),
                    );
                    ui.painter().rect_filled(rect_r, 0.0, egui::Color32::from_gray(30));
                    let h_r = rect_r.height() * meter_r.clamp(0.0, 1.0);
                    let fill_rect_r = egui::Rect::from_min_max(
                        egui::pos2(rect_r.min.x, rect_r.max.y - h_r),
                        rect_r.max,
                    );
                    ui.painter().rect_filled(fill_rect_r, 0.0, egui::Color32::GREEN);
                });

                ui.add_space(5.0 * ctx.zoom);

                // Mute button
                let mute_val = module.get_param(ch + num_channels * 2);
                let mute_color =
                    if mute_val > 0.5 { egui::Color32::RED } else { egui::Color32::from_gray(100) };
                if ui.add(egui::Button::new(egui::RichText::new("M").color(mute_color))).clicked() {
                    module.set_param(ch + num_channels * 2, 1.0);
                    module.set_param(ch + num_channels * 2, 0.0);
                }

                // Solo button
                let solo_val = module.get_param(ch + num_channels * 3);
                let solo_color = if solo_val > 0.5 {
                    egui::Color32::GREEN
                } else {
                    egui::Color32::from_gray(100)
                };
                if ui.add(egui::Button::new(egui::RichText::new("S").color(solo_color))).clicked() {
                    module.set_param(ch + num_channels * 3, 1.0);
                    module.set_param(ch + num_channels * 3, 0.0);
                }
            });
            ui.separator();
        }

        // Master Section
        ui.vertical(|ui| {
            ui.set_width(40.0 * ctx.zoom);
            ui.label("MASTER");
            ui.add_space(10.0 * ctx.zoom);

            ui.label("L Out");
            draw_port_jack(ui, i, 0, false, module, ctx);
            ui.add_space(10.0 * ctx.zoom);

            ui.label("R Out");
            draw_port_jack(ui, i, 1, false, module, ctx);
        });
    });
}
