use eframe::egui::{self, Pos2};
use rack2_core::graph::Cable;
use std::collections::HashMap;

pub struct DragState {
    pub from_module: usize,
    pub from_port: usize,
    pub from_is_input: bool,           // true if 'from' is an input port
    pub original_cable: Option<Cable>, // If we unplugged a cable, store it here
}

pub struct ModuleDragState {
    pub index: usize,
    pub offset: egui::Vec2,
}

pub enum CableAction {
    Remove(usize),
    Add(u32, u32, u32, u32),
}

pub struct RenderContext<'a> {
    pub module_drag: &'a mut Option<ModuleDragState>,
    pub drag_state: &'a mut Option<DragState>,
    pub cable_actions: &'a mut Vec<CableAction>,
    pub port_locations: &'a mut HashMap<(usize, bool, usize), Pos2>,
    pub port_interaction_active: &'a mut bool,
    pub hovered_port: &'a mut Option<(usize, bool, usize)>,
    pub selected_cable: &'a mut Option<usize>,
    pub drag_success: &'a mut bool,
    pub cables_snapshot: &'a [Cable],
    pub visual_positions: &'a [(usize, usize)],
    pub zoom: f32,
    pub is_dirty: &'a mut bool,
}
