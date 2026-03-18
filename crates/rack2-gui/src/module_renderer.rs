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
    // ui.painter().rect_stroke(rect, 0.0, Stroke::new(1.0, Color32::RED)); // Debug bounds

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
    ui.painter().rect_filled(rect, 3.0, scale_color(Color32::from_rgb(40, 40, 40)));
    ui.painter().rect_stroke(rect, 3.0, Stroke::new(1.0, scale_color(Color32::from_gray(80))));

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
                            draw_param_slider(ui, i, p, module, ctx);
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

                                        let is_connected = ctx.cables_snapshot.iter().any(|c| {
                                            c.to_module as usize == i && c.to_port as usize == p
                                        });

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
                                                        ui.label(format!("{}: {:.2} V", name, val));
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
                                                let brightness = (val.abs() / 10.0).clamp(0.0, 1.0);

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
                                                let halo_color = Color32::from_rgba_unmultiplied(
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

                                        let is_connected = ctx.cables_snapshot.iter().any(|c| {
                                            c.from_module as usize == i && c.from_port as usize == p
                                        });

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
                                                        ui.label(format!("{}: {:.2} V", name, val));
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
                                                let brightness = (val.abs() / 10.0).clamp(0.0, 1.0);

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
                                                let halo_color = Color32::from_rgba_unmultiplied(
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

fn draw_param_slider(
    ui: &mut egui::Ui,
    i: usize,
    p: usize,
    module: &mut dyn rack2_plugin_api::Module,
    ctx: &mut RenderContext,
) {
    let mut val = module.get_param(p);
    let range = module.param_range(p);
    let old_val = val;
    let name = module.param_name(p);

    // Unified Slider Logic
    // We use a custom implementation for both modes to ensure identical visuals.
    // The only difference is the interaction logic (Absolute vs Relative/Locked).

    let spacing = ui.spacing();
    let height = spacing.interact_size.y;
    let width = ui.available_width();

    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(width, height),
        egui::Sense::drag(),
    );

    // Visuals (Shared)
    let visuals = ui.visuals();
    let bg_fill = visuals.widgets.inactive.bg_fill;
    let rounding = visuals.widgets.inactive.rounding;
    
    // Draw Background
    ui.painter().rect_filled(rect, rounding, bg_fill);

    // Calculate handle position
    let range_len = range.end() - range.start();
    let t = if range_len > 0.0 {
        (val - range.start()) / range_len
    } else {
        0.0
    };
    let t = t.clamp(0.0, 1.0);

    // Draw Handle
    // We mimic a simple filled slider bar for now, or a handle. 
    // Let's use a distinct handle rect to look like a slider.
    let handle_width = height * 0.5; 
    // Center the handle at 't' across the available width (minus handle width to keep it inside)
    let usable_width = rect.width() - handle_width;
    let handle_center_x = rect.left() + handle_width / 2.0 + t * usable_width;
    
    let handle_rect = egui::Rect::from_center_size(
        egui::pos2(handle_center_x, rect.center().y),
        egui::vec2(handle_width, rect.height() * 0.8),
    );
    
    let handle_color = if response.dragged() || response.hovered() {
        visuals.widgets.active.bg_fill
    } else {
        visuals.widgets.inactive.fg_stroke.color
    };
    
    ui.painter().rect_filled(handle_rect, rounding, handle_color);

    // Draw Text
    let text_color = visuals.text_color();
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        format!("{}: {:.2}", name, val),
        egui::FontId::proportional(14.0),
        text_color,
    );

    // Interaction Logic
    let mut new_val = val;
    let mut changed = false;

    if response.drag_started() {
        *ctx.undo_param_change = Some((i, p, old_val));
        
        if ctx.settings.lock_cursor_while_dragging {
             // Lock cursor at start position
             if let Some(pos) = response.interact_pointer_pos() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::CursorPosition(pos));
            }
        }
    }

    if response.dragged() {
        if ctx.settings.lock_cursor_while_dragging {
            // RELATIVE / LOCKED MODE
            ui.ctx().output_mut(|o| o.cursor_icon = egui::CursorIcon::None);
            
            // Lock cursor
            if let Some(pos) = response.interact_pointer_pos() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::CursorPosition(pos));
            }
            
            let delta = ui.input(|i| i.pointer.delta());
            let sensitivity = if ui.input(|i| i.modifiers.shift) { 0.1 } else { 1.0 };
            
            // Scaling: 
            let range_span = range.end() - range.start();
            // Dragging 200px covers full range
            let change = delta.x * (range_span / 200.0) * sensitivity;
            
            new_val = (val + change).clamp(*range.start(), *range.end());
            changed = true;

        } else {
            // ABSOLUTE / UNLOCKED MODE (Standard Slider behavior)
            if let Some(ptr) = response.interact_pointer_pos() {
                // Calculate 't' from pointer position
                // t = (x - rect.left) / width
                // Account for handle width margin if we want to be precise, or just simple mapping
                // Simple mapping:
                let t = (ptr.x - rect.left()) / rect.width();
                let t = t.clamp(0.0, 1.0);
                
                let range_span = range.end() - range.start();
                new_val = *range.start() + t as f32 * range_span;
                changed = true;
            }
        }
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
        let tooltip_pos = response.rect.max;
         egui::show_tooltip_at(
            ui.ctx(),
            egui::Id::new("t_param").with(i).with(p),
            Some(tooltip_pos),
            |ui| {
                ui.label(format!("{}: {:.2}", name, val));
            },
        );
    }
}
