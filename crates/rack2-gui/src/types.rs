use eframe::egui;
use rack2_core::graph::Cable;
use crate::settings_manager::AppSettings;

#[derive(Debug, Clone)]
pub enum CableAction {
    Add(u32, u32, u32, u32, String), // from_mod, from_port, to_mod, to_port, color
    Remove(usize),           // cable_index
}

#[derive(Debug, Clone)]
pub struct DragState {
    pub from_module: usize,
    pub from_port: usize,
    pub from_is_input: bool,
    // pub original_cable: Option<Cable>, // Removed unused field
}

#[derive(Debug, Clone)]
pub struct ModuleDragState {
    pub index: usize,
    pub offset: egui::Vec2,
}

pub struct RenderContext<'a> {
    pub zoom: f32,
    pub module_drag: &'a mut Option<ModuleDragState>,
    pub port_locations: &'a mut std::collections::HashMap<(usize, bool, usize), egui::Pos2>, // (mod_idx, is_input, port_idx) -> pos
    pub hovered_port: &'a mut Option<(usize, bool, usize)>,
    pub port_interaction_active: &'a mut bool,
    pub cables_snapshot: &'a [Cable],
    pub cable_actions: &'a mut Vec<CableAction>,
    pub drag_state: &'a mut Option<DragState>,
    pub drag_success: &'a mut bool,
    pub selected_cable: &'a mut Option<usize>,
    pub selected_modules: &'a mut std::collections::HashSet<usize>,
    pub is_dirty: &'a mut bool,
    pub visual_positions: &'a [(usize, usize)], // (row, hp)
    pub undo_param_change: &'a mut Option<(usize, usize, f32)>, // (mod_idx, param_idx, old_val)
    pub show_tooltips: bool,
    pub rack_brightness: f32,
    pub halo_brightness: f32,
    pub settings: &'a mut AppSettings,
}
