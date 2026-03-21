use crate::constants::{HP_WIDTH, ROW_HEIGHT};
use crate::module_renderer::draw_module;
use crate::project_manager::ProjectManager;
use crate::selection_manager::SelectionManager;
use crate::settings_manager::AppSettings;
use crate::types::{CableAction, DragState, ModuleDragState, RenderContext};
use eframe::egui::{self, Key, Pos2};
use rack2_engine::Engine;
use std::collections::{HashMap, HashSet};

#[cfg(test)]
#[path = "rack_workspace.test.rs"]
mod tests;

fn draw_plug(
    painter: &egui::Painter,
    pos: egui::Pos2,
    angle: f32,
    color: egui::Color32,
    zoom: f32,
) {
    let r = 8.0 * zoom;
    let l = 20.0 * zoom;
    let inner_r = 3.0 * zoom; // Hole radius

    // 1. Draw Handle (Triangle/Polygon)
    // Tangent points logic
    let beta = (r / l).acos();
    // T1 angle: angle + beta
    // T2 angle: angle - beta
    let t1 = pos + egui::vec2((angle + beta).cos(), (angle + beta).sin()) * r;
    let t2 = pos + egui::vec2((angle - beta).cos(), (angle - beta).sin()) * r;
    let tip = pos + egui::vec2(angle.cos(), angle.sin()) * l;

    // Calculate a safe "mid" point that is further out than the chord, to avoid covering the hole.
    // Inner hole radius is 3.0. Chord is at 3.2. This is too close.
    // We push the base of the polygon out to radius 4.0.
    // This creates a "V" shape base for the handle, ensuring the center is clear.
    let safe_radius = 4.0 * zoom;
    let mid = pos + egui::vec2(angle.cos(), angle.sin()) * safe_radius;

    // Draw two triangles to form the handle polygon [tip, t1, mid, t2]
    // Triangle 1: tip, t1, mid
    painter.add(egui::Shape::convex_polygon(vec![tip, t1, mid], color, egui::Stroke::NONE));
    // Triangle 2: tip, mid, t2
    painter.add(egui::Shape::convex_polygon(vec![tip, mid, t2], color, egui::Stroke::NONE));

    // 2. Draw Plug Body (Ring)
    // Ring from inner_r (3.0) to r (8.0).
    // Thickness = r - inner_r = 5.0.
    // Radius = inner_r + thickness/2 = 3.0 + 2.5 = 5.5.
    painter.circle_stroke(pos, 5.5 * zoom, egui::Stroke::new(5.0 * zoom, color));

    // 3. Draw Borders (Silver/Grey)
    // Inner Border:
    painter.circle_stroke(
        pos,
        inner_r, // 3.0
        egui::Stroke::new(1.0 * zoom, egui::Color32::from_gray(100)),
    );

    // Outer Border (Complex Shape):
    let mut border_points = Vec::new();
    border_points.push(tip);

    // Arc from angle+beta to angle-beta (via back)
    let start_a = angle + beta;
    let end_a = angle + std::f32::consts::TAU - beta;

    let steps = 20;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let a = start_a + (end_a - start_a) * t;
        border_points.push(pos + egui::vec2(a.cos(), a.sin()) * r);
    }
    // Close back to tip
    border_points.push(tip);

    painter.add(egui::Shape::line(
        border_points,
        egui::Stroke::new(1.0 * zoom, egui::Color32::from_gray(200)), // Outer border color
    ));
}

pub struct RackWorkspace {
    pub zoom: f32,
    pub drag_state: Option<DragState>,
    pub module_drag: Option<ModuleDragState>,
    pub drag_success: bool,
    pub hovered_port: Option<(usize, bool, usize)>,
    pub port_interaction_active: bool,
    pub cable_hovered: bool,
    pub selection_drag_start: Option<Pos2>,
    pub selection_start_modules: Option<HashSet<usize>>,
    pub grid_start_pos: Option<Pos2>,
    pub pending_zoom_to_fit: bool,
    pub manual_scroll_delta: egui::Vec2,
}

impl Default for RackWorkspace {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            drag_state: None,
            module_drag: None,
            drag_success: false,
            hovered_port: None,
            port_interaction_active: false,
            cable_hovered: false,
            selection_drag_start: None,
            selection_start_modules: None,
            grid_start_pos: None,
            pending_zoom_to_fit: false,
            manual_scroll_delta: egui::Vec2::ZERO,
        }
    }
}

impl RackWorkspace {
    pub fn new() -> Self {
        Self::default()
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

    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        engine: &mut Engine,
        selection_manager: &mut SelectionManager,
        project_manager: &mut ProjectManager,
        settings: &mut AppSettings,
    ) {
        let engine_guard = engine;

        self.hovered_port = None;
        self.port_interaction_active = false;

        // Zoom to fit logic
        let mut fit_bounds = None;
        if self.pending_zoom_to_fit {
            self.pending_zoom_to_fit = false;
            if !engine_guard.modules().is_empty() {
                let mut min_hp = usize::MAX;
                let mut max_hp_end = 0;
                let mut min_row = usize::MAX;
                let mut max_row_end = 0;

                for (i, (row, hp)) in engine_guard.module_positions.iter().enumerate() {
                    if i < engine_guard.modules().len() {
                        let w = engine_guard.modules()[i].hp();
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

        let zoom = self.zoom; // Copy for closure

        let allow_scroll = if settings.mouse_wheel_zoom {
            true
        } else {
            !ui.input(|i| i.modifiers.ctrl || i.modifiers.mac_cmd)
        };

        let mut pan_delta = egui::Vec2::ZERO;
        if ui.input(|i| i.pointer.button_down(egui::PointerButton::Middle))
            || (ui
                .input(|i| i.pointer.button_down(egui::PointerButton::Primary) && i.modifiers.alt))
        {
            pan_delta = ui.input(|i| i.pointer.delta());
        }

        egui::ScrollArea::both()
            .enable_scrolling(allow_scroll && self.drag_state.is_none() && !self.cable_hovered)
            .drag_to_scroll(false)
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .show(ui, |ui| {
                if self.manual_scroll_delta != egui::Vec2::ZERO {
                    ui.scroll_with_delta(self.manual_scroll_delta);
                }
                if pan_delta != egui::Vec2::ZERO {
                    ui.scroll_with_delta(pan_delta);
                }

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
                        + egui::vec2(max_hp_end as f32 * hp_width, max_row_end as f32 * row_height);
                    ui.scroll_to_rect(
                        egui::Rect::from_min_max(rect_min, rect_max),
                        Some(egui::Align::Center),
                    );
                }

                let mut port_locations: HashMap<(usize, bool, usize), Pos2> = HashMap::new();

                // Snapshot cables to avoid borrowing engine inside the loop
                let cables_snapshot = engine_guard.cables().to_vec();
                let visual_positions = engine_guard.module_positions.clone();

                let mut cable_actions = Vec::new();

                // Handle ESC to cancel module drag
                if self.module_drag.is_some() && ui.input(|i| i.key_pressed(Key::Escape)) {
                    self.module_drag = None;
                }

                let mut undo_param_change = None;

                let mut content_rect = egui::Rect::NOTHING;

                let mut any_module_hovered = false;
                {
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
                        selected_cable: &mut selection_manager.selected_cable,
                        selected_modules: &mut selection_manager.selected_modules,
                        is_dirty: &mut project_manager.is_dirty,
                        visual_positions: &visual_positions,
                        undo_param_change: &mut undo_param_change,
                        show_tooltips: settings.show_tooltips,
                        rack_brightness: settings.rack_brightness,
                        halo_brightness: settings.halo_brightness,
                        settings,
                    };

                    for (i, module) in engine_guard.modules_mut().iter_mut().enumerate() {
                        if let Some(&(row, hp)) = visual_positions.get(i) {
                            let pos = if let Some(drag) = ctx.module_drag.as_ref() {
                                if drag.index == i {
                                    Self::calculate_snapped_pos(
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

                            content_rect = content_rect.union(rect);

                            if let Some(pointer_pos) = ui.input(|i| i.pointer.hover_pos()) {
                                if rect.contains(pointer_pos) {
                                    any_module_hovered = true;
                                }
                            }

                            draw_module(ui, i, module.as_mut(), rect, false, &mut ctx);
                        }
                    }
                }

                // Handle actions
                for action in cable_actions {
                    match action {
                        CableAction::Add(fm, fp, tm, tp, color) => {
                            engine_guard.add_cable(fm, fp, tm, tp, color);
                        }
                        CableAction::Remove(idx) => {
                            engine_guard.remove_cable(idx);
                        }
                    }
                }

                // Handle Global Cable Drop (Release outside of port)
                if self.drag_state.is_some()
                    && ui.input(|i| i.pointer.any_released())
                    && !self.drag_success
                {
                    // Dropped outside a valid port -> Remove the cable (stop dragging)
                    self.drag_state = None;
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
                        let (row, hp) = Self::calculate_grid_pos(
                            start_pos,
                            curr_pos,
                            drag.offset,
                            hp_width,
                            row_height,
                        );

                        engine_guard.set_module_position(
                            drag.index,
                            row,
                            hp,
                            settings.smart_rearrange,
                        );
                        project_manager.is_dirty = true;
                    }
                    self.module_drag = None;
                }

                // Helper to darken colors
                let apply_brightness = |c: egui::Color32| -> egui::Color32 {
                    let b = settings.rack_brightness;
                    egui::Color32::from_rgba_unmultiplied(
                        (c.r() as f32 * b) as u8,
                        (c.g() as f32 * b) as u8,
                        (c.b() as f32 * b) as u8,
                        c.a(),
                    )
                };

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
                        // Calculate base colors with opacity for cable, opaque for plugs
                        let base_color = AppSettings::hex_to_color(&cable.color)
                            .unwrap_or(egui::Color32::from_rgb(220, 60, 60));
                        let mut plug_color = base_color;
                        let opacity = settings.cable_opacity.powf(1.5);
                        let alpha = (opacity * 255.0).round() as u8;
                        let mut cable_color = egui::Color32::from_rgba_unmultiplied(
                            base_color.r(),
                            base_color.g(),
                            base_color.b(),
                            alpha,
                        );

                        let mut width = 4.0 * self.zoom; // Thicker cable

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
                                    selection_manager.selected_cable = Some(i);
                                    if !ui.input(|i| i.modifiers.shift) {
                                        selection_manager.selected_modules.clear();
                                    }
                                }
                            }
                        }

                        let is_selected = selection_manager.selected_cable == Some(i);

                        if is_selected {
                            let c = egui::Color32::YELLOW;
                            plug_color = c;
                            cable_color = c;
                            width = 4.0 * self.zoom;
                        } else if is_hovered {
                            let c = egui::Color32::WHITE;
                            plug_color = c;
                            cable_color = c;
                            width = 3.0 * self.zoom;
                        }

                        // Apply brightness to cable and plug colors (even if selected/hovered)
                        plug_color = apply_brightness(plug_color);
                        cable_color = apply_brightness(cable_color);

                        // Draw Plugs
                        let dist = p1.distance(p2);
                        let slump_sag =
                            (1.0 - settings.cable_tension) * (150.0 * self.zoom + 0.5 * dist);
                        let slump =
                            (p1.to_vec2() + p2.to_vec2()) / 2.0 + egui::vec2(0.0, slump_sag);

                        let angle1 = (slump - p1.to_vec2()).angle();
                        let angle2 = (slump - p2.to_vec2()).angle();

                        // Cable starts from slightly inside the TIP of the plug to ensure connection visual.
                        // Plug length is 20.0 * zoom.
                        // If we start exactly at 20.0, any smoothing might show a gap.
                        // Let's start at 16.0 * zoom.
                        let plug_len = 16.0 * self.zoom;
                        let cable_start = p1 + egui::vec2(angle1.cos(), angle1.sin()) * plug_len;
                        let cable_end = p2 + egui::vec2(angle2.cos(), angle2.sin()) * plug_len;

                        // Improve control points for smoother flow from the plug direction
                        // Instead of just vertical offset, extend in the direction of the plug angle first
                        let cp_len = 50.0 * self.zoom;
                        let p1_control =
                            cable_start + egui::vec2(angle1.cos(), angle1.sin()) * cp_len;
                        let p2_control =
                            cable_end + egui::vec2(angle2.cos(), angle2.sin()) * cp_len;

                        // Then apply some gravity/sag effect to the control points
                        // This mixes the directional flow with the natural cable sag
                        let sag_amount =
                            (1.0 - settings.cable_tension) * (50.0 * self.zoom + 0.2 * dist);
                        let sag = egui::vec2(0.0, sag_amount);
                        let p1_control = p1_control + sag;
                        let p2_control = p2_control + sag;

                        let cubic_bezier = egui::epaint::CubicBezierShape::from_points_stroke(
                            [cable_start, p1_control, p2_control, cable_end],
                            false,
                            egui::Color32::TRANSPARENT,
                            egui::Stroke::new(width, cable_color),
                        );
                        ui.painter().add(cubic_bezier);

                        // Draw Plug Body First (under the handle, to fill the teardrop shape)
                        // Actually the handle is drawn on top.
                        // Draw filled red teardrop base (to remove faint line artifacts)
                        // Re-use the handle points logic
                        {
                            let r = 8.0 * self.zoom;
                            let l = 20.0 * self.zoom;
                            let beta = (r / l).acos();
                            let t1 =
                                p1 + egui::vec2((angle1 + beta).cos(), (angle1 + beta).sin()) * r;
                            let t2 =
                                p1 + egui::vec2((angle1 - beta).cos(), (angle1 - beta).sin()) * r;
                            let tip = p1 + egui::vec2(angle1.cos(), angle1.sin()) * l;

                            // Draw full filled convex polygon for the handle to avoid internal lines
                            ui.painter().add(egui::Shape::convex_polygon(
                                vec![t1, t2, tip],
                                plug_color,
                                egui::Stroke::NONE,
                            ));
                        }

                        {
                            let r = 8.0 * self.zoom;
                            let l = 20.0 * self.zoom;
                            let beta = (r / l).acos();
                            let t1 =
                                p2 + egui::vec2((angle2 + beta).cos(), (angle2 + beta).sin()) * r;
                            let t2 =
                                p2 + egui::vec2((angle2 - beta).cos(), (angle2 - beta).sin()) * r;
                            let tip = p2 + egui::vec2(angle2.cos(), angle2.sin()) * l;

                            ui.painter().add(egui::Shape::convex_polygon(
                                vec![t1, t2, tip],
                                plug_color,
                                egui::Stroke::NONE,
                            ));
                        }

                        draw_plug(ui.painter(), p1, angle1, plug_color, self.zoom);
                        draw_plug(ui.painter(), p2, angle2, plug_color, self.zoom);
                    }
                }
                self.cable_hovered = any_cable_hovered;

                // Draw dragging cable
                if let Some(drag) = &self.drag_state {
                    if let Some(pointer_pos) = ui.input(|i| i.pointer.hover_pos()) {
                        let from_pos = port_locations.get(&(
                            drag.from_module,
                            drag.from_is_input,
                            drag.from_port,
                        ));

                        if let Some(&p1) = from_pos {
                            let p2 = pointer_pos;
                            let dist = p1.distance(p2);
                            let slump_sag =
                                (1.0 - settings.cable_tension) * (150.0 * self.zoom + 0.5 * dist);
                            let slump =
                                (p1.to_vec2() + p2.to_vec2()) / 2.0 + egui::vec2(0.0, slump_sag);

                            let angle1 = (slump - p1.to_vec2()).angle();
                            let angle2 = (slump - p2.to_vec2()).angle();

                            // Cable starts from the TIP of the plug
                            let plug_len = 16.0 * self.zoom;
                            let cable_start =
                                p1 + egui::vec2(angle1.cos(), angle1.sin()) * plug_len;
                            // The dragged end also has a plug!
                            let cable_end = p2 + egui::vec2(angle2.cos(), angle2.sin()) * plug_len;

                            let cp_len = 50.0 * self.zoom;
                            let p1_control =
                                cable_start + egui::vec2(angle1.cos(), angle1.sin()) * cp_len;
                            let p2_control =
                                cable_end + egui::vec2(angle2.cos(), angle2.sin()) * cp_len;

                            let sag_amount =
                                (1.0 - settings.cable_tension) * (50.0 * self.zoom + 0.2 * dist);
                            let sag = egui::vec2(0.0, sag_amount);
                            let p1_control = p1_control + sag;
                            let p2_control = p2_control + sag;

                            let mut color = AppSettings::hex_to_color(&drag.color)
                                .unwrap_or(egui::Color32::from_rgb(220, 60, 60));
                            color = apply_brightness(color);

                            let cubic_bezier = egui::epaint::CubicBezierShape::from_points_stroke(
                                [cable_start, p1_control, p2_control, cable_end],
                                false,
                                egui::Color32::TRANSPARENT,
                                egui::Stroke::new(4.0 * self.zoom, color),
                            );
                            ui.painter().add(cubic_bezier);

                            // Draw filled plug base for dragging cable too
                            {
                                let r = 8.0 * self.zoom;
                                let l = 20.0 * self.zoom;
                                let beta = (r / l).acos();
                                let t1 = p1
                                    + egui::vec2((angle1 + beta).cos(), (angle1 + beta).sin()) * r;
                                let t2 = p1
                                    + egui::vec2((angle1 - beta).cos(), (angle1 - beta).sin()) * r;
                                let tip = p1 + egui::vec2(angle1.cos(), angle1.sin()) * l;
                                ui.painter().add(egui::Shape::convex_polygon(
                                    vec![t1, t2, tip],
                                    color,
                                    egui::Stroke::NONE,
                                ));
                            }
                            {
                                let r = 8.0 * self.zoom;
                                let l = 20.0 * self.zoom;
                                let beta = (r / l).acos();
                                let t1 = p2
                                    + egui::vec2((angle2 + beta).cos(), (angle2 + beta).sin()) * r;
                                let t2 = p2
                                    + egui::vec2((angle2 - beta).cos(), (angle2 - beta).sin()) * r;
                                let tip = p2 + egui::vec2(angle2.cos(), angle2.sin()) * l;
                                ui.painter().add(egui::Shape::convex_polygon(
                                    vec![t1, t2, tip],
                                    color,
                                    egui::Stroke::NONE,
                                ));
                            }

                            draw_plug(ui.painter(), p1, angle1, color, self.zoom);
                            draw_plug(ui.painter(), p2, angle2, color, self.zoom);
                        }
                    }
                }

                // Selection Rect Logic
                if ui.input(|i| i.pointer.primary_pressed() && !i.modifiers.alt)
                    && self.module_drag.is_none()
                    && self.drag_state.is_none()
                    && !self.cable_hovered
                    && self.hovered_port.is_none()
                    && !any_module_hovered
                {
                    self.selection_drag_start = ui.input(|i| i.pointer.hover_pos());
                    if ui.input(|i| i.modifiers.shift) {
                        self.selection_start_modules =
                            Some(selection_manager.selected_modules.clone());
                    } else {
                        selection_manager.selected_modules.clear();
                        self.selection_start_modules = Some(HashSet::new());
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
                            egui::Stroke::new(
                                2.0,
                                egui::Color32::from_rgba_premultiplied(255, 0, 0, 255),
                            ),
                        );
                        ui.painter().rect_filled(
                            rect,
                            0.0,
                            egui::Color32::from_rgba_premultiplied(255, 0, 0, 48),
                        );

                        // Live Selection Update
                        let mut new_selection = if let Some(initial) = &self.selection_start_modules
                        {
                            initial.clone()
                        } else {
                            HashSet::new()
                        };

                        // Find modules in rect
                        for (i, (row, hp)) in visual_positions.iter().enumerate() {
                            if i >= engine_guard.modules().len() {
                                break;
                            }
                            let w = engine_guard.modules()[i].hp();
                            let pos = start_pos
                                + egui::vec2(*hp as f32 * hp_width, *row as f32 * row_height);
                            let mod_rect = egui::Rect::from_min_size(
                                pos,
                                egui::vec2(w as f32 * hp_width, row_height),
                            );

                            if rect.intersects(mod_rect) {
                                new_selection.insert(i);
                            }
                        }
                        selection_manager.selected_modules = new_selection;

                        if ui.input(|i| i.pointer.primary_released()) {
                            // Commit selection (already done live)
                            self.selection_drag_start = None;
                            self.selection_start_modules = None;
                        }
                    } else {
                        // Pointer left window? Cancel?
                        if ui.input(|i| i.pointer.primary_released()) {
                            self.selection_drag_start = None;
                            self.selection_start_modules = None;
                        }
                    }
                }

                // Make sure the ScrollArea knows how big the content is, and allow scrolling far beyond it
                let bg_rect = if content_rect.is_positive() {
                    let expanded_rect = content_rect.expand(2000.0 * self.zoom);
                    ui.allocate_rect(expanded_rect, egui::Sense::hover());
                    expanded_rect
                } else {
                    // Empty workspace, just allocate a huge area so we can still pan
                    let center = start_pos;
                    let huge_rect = egui::Rect::from_center_size(
                        center,
                        egui::vec2(4000.0, 4000.0) * self.zoom,
                    );
                    ui.allocate_rect(huge_rect, egui::Sense::hover());
                    huge_rect
                };

                // Add context menu using a dedicated invisible interact area to avoid stealing clicks from modules
                if !any_module_hovered && !self.cable_hovered {
                    if let Some(pos) = ui.input(|i| i.pointer.hover_pos()) {
                        if bg_rect.contains(pos) {
                            let dummy = ui.allocate_rect(
                                egui::Rect::from_min_size(pos, egui::vec2(1.0, 1.0)),
                                egui::Sense::click(),
                            );
                            dummy.context_menu(|ui| {
                                ui.menu_button("Add Module", |ui| {
                                    let modules = [
                                        "SineOsc",
                                        "Gain",
                                        "VCF",
                                        "ADSR",
                                        "VCA",
                                        "LFO",
                                        "Sequencer",
                                        "MidiInput",
                                        "AudioOutput",
                                        "Distortion",
                                        "DR909",
                                        "Mixer",
                                    ];
                                    for m in modules {
                                        if ui.button(m).clicked() {
                                            if let Some(module) = rack2_loader::create_module(m) {
                                                engine_guard.register_module(module);
                                            }
                                            ui.close_menu();
                                        }
                                    }
                                });
                            });
                        }
                    }
                }
            });
    }
}
