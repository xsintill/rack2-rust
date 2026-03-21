use crate::project_manager::ProjectManager;
use crate::undo::UndoManager;
use rack2_core::patch::Patch;
use rack2_engine::Engine;
use rand::Rng;
use std::collections::{HashMap, HashSet};

#[cfg(test)]
#[path = "selection_manager.test.rs"]
mod tests;

#[derive(Default)]
pub struct SelectionManager {
    pub selected_modules: HashSet<usize>,
    pub selected_cable: Option<usize>,
}

impl SelectionManager {
    #[allow(dead_code)]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn copy_selection(&self, engine: &Engine) -> Option<String> {
        if self.selected_modules.is_empty() {
            return None;
        }

        let full_patch = engine.to_patch();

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
                new_cable.from_module = new_src as u32;
                new_cable.to_module = new_dst as u32;
                cables.push(new_cable);
            }
        }

        let clipboard_patch = Patch {
            name: "Selection".to_string(),
            modules: new_modules,
            cables,
        };

        serde_json::to_string(&clipboard_patch).ok()
    }

    pub fn paste_from_text(
        &mut self,
        text: String,
        target_pos: Option<(usize, usize)>,
        engine: &mut Engine,
        project_manager: &mut ProjectManager,
        undo_manager: &mut UndoManager,
    ) -> String {
        // Push undo state before pasting
        {
            let patch = engine.to_patch();
            if let Ok(json) = serde_json::to_string(&patch) {
                undo_manager.push_state(json, "paste".to_string());
            }
        }

        // 1. Deserialize
        let mut patch: Patch = match serde_json::from_str(&text) {
            Ok(p) => p,
            Err(_) => {
                return "Clipboard does not contain valid patch data".to_string();
            }
        };

        if patch.modules.is_empty() {
            return "Clipboard patch is empty".to_string();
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

            let r = if engine.modules().is_empty() {
                0
            } else {
                max_row + max_height_in_last_row + 1
            };
            (r, 0)
        };

        // 4. Serialize back to string for loader
        if let Ok(json) = serde_json::to_string(&patch) {
            if rack2_loader::load_from_json_offset(&json, engine, start_row, start_hp).is_ok() {
                let num_modules_after = engine.num_modules();
                self.selected_modules.clear();
                for i in num_modules_before..num_modules_after {
                    self.selected_modules.insert(i);
                }
                project_manager.is_dirty = true;
                return "Pasted selection".to_string();
            } else {
                return "Failed to load pasted patch".to_string();
            }
        }
        
        "Failed to serialize patch".to_string()
    }

    pub fn duplicate_selection(
        &mut self,
        with_cables: bool,
        engine: &mut Engine,
        project_manager: &mut ProjectManager,
        undo_manager: &mut UndoManager,
    ) -> String {
        if self.selected_modules.is_empty() {
            return "No selection to duplicate".to_string();
        }

        // 1. Copy (get JSON)
        if let Some(json) = self.copy_selection(engine) {
            // 2. Deserialize to modify if needed
            let mut patch: Patch = match serde_json::from_str(&json) {
                Ok(p) => p,
                Err(_) => return "Failed to duplicate (parse error)".to_string(),
            };

            if !with_cables {
                patch.cables.clear();
            }

            // Re-serialize
            if let Ok(new_json) = serde_json::to_string(&patch) {
                // paste_from_text handles undo push
                let result = self.paste_from_text(new_json, None, engine, project_manager, undo_manager);
                if result == "Pasted selection" {
                    return "Duplicated selection".to_string();
                }
                return result;
            }
        }
        "Failed to duplicate".to_string()
    }

    pub fn delete_selection(
        &mut self,
        engine: &mut Engine,
        project_manager: &mut ProjectManager,
        undo_manager: &mut UndoManager,
        smart_rearrange: bool,
    ) -> String {
        if let Some(cable_idx) = self.selected_cable {
            // Push undo state
            {
                let patch = engine.to_patch();
                if let Ok(json) = serde_json::to_string(&patch) {
                    undo_manager.push_state(json, "delete cable".to_string());
                }
            }
            engine.remove_cable(cable_idx);
            self.selected_cable = None;
            project_manager.is_dirty = true;
            return "Deleted cable".to_string();
        }

        if self.selected_modules.is_empty() {
            return "No selection to delete".to_string();
        }

        // Push undo state
        {
            let patch = engine.to_patch();
            if let Ok(json) = serde_json::to_string(&patch) {
                undo_manager.push_state(json, "delete selection".to_string());
            }
        }

        let mut indices: Vec<usize> = self.selected_modules.iter().cloned().collect();
        indices.sort_unstable_by(|a, b| b.cmp(a)); // Sort descending to remove safely

        for idx in indices {
            engine.remove_module(idx, smart_rearrange);
        }

        self.selected_modules.clear();
        project_manager.is_dirty = true;
        "Deleted selection".to_string()
    }

    pub fn select_all(&mut self, engine: &Engine) {
        self.selected_modules.clear();
        for i in 0..engine.num_modules() {
            self.selected_modules.insert(i);
        }
    }

    pub fn deselect_all(&mut self) {
        self.selected_modules.clear();
        self.selected_cable = None;
    }

    pub fn initialize_selection(
        &mut self,
        engine: &mut Engine,
        project_manager: &mut ProjectManager,
        undo_manager: &mut UndoManager,
    ) -> String {
        if self.selected_modules.is_empty() {
            return "No selection".to_string();
        }

        // Push undo state
        {
            let patch = engine.to_patch();
            if let Ok(json) = serde_json::to_string(&patch) {
                undo_manager.push_state(json, "initialize selection".to_string());
            }
        }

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
            project_manager.is_dirty = true;
            "Initialized selection".to_string()
        } else {
            "Selection already initialized".to_string()
        }
    }

    pub fn randomize_selection(
        &mut self,
        engine: &mut Engine,
        project_manager: &mut ProjectManager,
        undo_manager: &mut UndoManager,
    ) -> String {
        if self.selected_modules.is_empty() {
            return "No selection".to_string();
        }

        // Push undo state
        {
            let patch = engine.to_patch();
            if let Ok(json) = serde_json::to_string(&patch) {
                undo_manager.push_state(json, "randomize selection".to_string());
            }
        }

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
            project_manager.is_dirty = true;
            "Randomized selection".to_string()
        } else {
            "Selection unchanged".to_string()
        }
    }

    pub fn disconnect_selection(
        &mut self,
        engine: &mut Engine,
        project_manager: &mut ProjectManager,
        undo_manager: &mut UndoManager,
    ) -> String {
        if self.selected_modules.is_empty() {
            return "No selection".to_string();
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
            return "No cables to disconnect".to_string();
        }

        // Push undo state
        {
            let patch = engine.to_patch();
            if let Ok(json) = serde_json::to_string(&patch) {
                undo_manager.push_state(json, "disconnect cables".to_string());
            }
        }

        // Remove in reverse order to preserve indices
        indices_to_remove.sort_by(|a, b| b.cmp(a));
        for idx in indices_to_remove {
            engine.remove_cable(idx);
        }

        project_manager.is_dirty = true;
        "Disconnected cables".to_string()
    }

    pub fn bypass_selection(
        &mut self,
        engine: &mut Engine,
        project_manager: &mut ProjectManager,
        undo_manager: &mut UndoManager,
    ) -> String {
        if self.selected_modules.is_empty() {
            return "No selection".to_string();
        }

        // Determine target state
        let mut any_active = false;
        for &idx in &self.selected_modules {
            if !engine.is_bypassed(idx) {
                any_active = true;
                break;
            }
        }

        let target_bypass = any_active; // If any is active (not bypassed), we want to bypass all.

        // Push undo state
        {
            let patch = engine.to_patch();
            if let Ok(json) = serde_json::to_string(&patch) {
                undo_manager.push_state(json, "bypass selection".to_string());
            }
        }

        for &idx in &self.selected_modules {
            engine.set_bypassed(idx, target_bypass);
        }

        project_manager.is_dirty = true;
        if target_bypass {
            "Bypassed selection".to_string()
        } else {
            "Unbypassed selection".to_string()
        }
    }
}
