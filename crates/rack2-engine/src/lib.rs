use rack2_core::{
    graph::{Cable, Graph},
    patch::Patch,
    time::SampleClock,
    types::{BlockSize, SampleRate},
};
use rack2_plugin_api::Module;
use std::collections::HashMap;

pub struct Engine {
    graph: Graph,
    _patch: Patch,
    clock: SampleClock,
    sample_rate: SampleRate,
    block_size: BlockSize,
    modules: Vec<Box<dyn Module + Send>>,
    pub module_positions: Vec<(usize, usize)>, // (row, hp)
    pub module_bypassed: Vec<bool>,
    output_buffer: Vec<f32>,
    audio_output_module: Option<usize>,
}

impl Engine {
    pub fn new(graph: Graph, patch: Patch) -> Self {
        let block_size = 64;
        Self {
            graph,
            _patch: patch,
            clock: SampleClock::default(),
            sample_rate: SampleRate(44100),
            block_size: BlockSize(block_size),
            modules: Vec::new(),
            module_positions: Vec::new(),
            module_bypassed: Vec::new(),
            output_buffer: vec![0.0; block_size * 2],
            audio_output_module: None,
        }
    }

    pub fn register_module(&mut self, m: Box<dyn Module + Send>) -> usize {
        // Auto-layout: Place at the end of row 0
        let mut next_hp = 0;
        for (i, (row, hp)) in self.module_positions.iter().enumerate() {
            if *row == 0 {
                let w = self.modules[i].hp();
                if hp + w > next_hp {
                    next_hp = hp + w;
                }
            }
        }

        let id = self.modules.len();
        self.modules.push(m);
        self.module_positions.push((0, next_hp));
        self.module_bypassed.push(false);
        id
    }

    pub fn set_module_position(
        &mut self,
        index: usize,
        row: usize,
        hp: usize,
        smart_rearrange: bool,
    ) {
        if index >= self.modules.len() {
            return;
        }

        let width = self.modules[index].hp();

        if smart_rearrange {
            self.unsqueeze_module_pos(index);
            self.squeeze_module_pos(index, row, hp);
        } else {
            let (new_row, new_hp) = self.find_nearest_free_pos(index, row, hp, width);
            self.module_positions[index] = (new_row, new_hp);
        }
    }

    fn unsqueeze_module_pos(&mut self, index: usize) {
        let (row, hp) = self.module_positions[index];
        let width = self.modules[index].hp();

        let mut left_modules = Vec::new();
        let mut right_modules = Vec::new();

        for i in 0..self.modules.len() {
            if i == index {
                continue;
            }
            if self.module_positions[i].0 != row {
                continue;
            }
            if self.module_positions[i].1 >= hp {
                right_modules.push(i);
            } else {
                left_modules.push(i);
            }
        }

        left_modules.sort_by_key(|&i| self.module_positions[i].1);
        right_modules.sort_by_key(|&i| self.module_positions[i].1);

        let left_module = left_modules.last().copied();
        let right_module = right_modules.first().copied();

        let l_edge = left_module.map(|i| self.module_positions[i].1 + self.modules[i].hp());
        let r_edge = right_module.map(|i| self.module_positions[i].1);

        if let (Some(l_val), Some(r_val)) = (l_edge, r_edge) {
            // Check if left and right were touching the removed module
            if l_val >= hp && r_val <= hp + width {
                let mut x_left = hp;
                let mut x_right = hp + width;

                for &r_idx in &right_modules {
                    let r_pos = self.module_positions[r_idx].1;
                    let r_width = self.modules[r_idx].hp();

                    if x_right < r_pos {
                        break;
                    }

                    self.module_positions[r_idx].1 = x_left;
                    x_left += r_width;
                    x_right = r_pos + r_width;
                }
            }
        }
    }

    fn squeeze_module_pos(&mut self, index: usize, row: usize, mut hp: usize) {
        let width = self.modules[index].hp();

        let mut left_modules = Vec::new();
        let mut right_modules = Vec::new();

        for i in 0..self.modules.len() {
            if i == index {
                continue;
            }
            if self.module_positions[i].0 != row {
                continue;
            }
            if self.module_positions[i].1 >= hp {
                right_modules.push(i);
            } else {
                left_modules.push(i);
            }
        }

        left_modules.sort_by_key(|&i| self.module_positions[i].1);
        right_modules.sort_by_key(|&i| self.module_positions[i].1);

        let left_module = left_modules.last().copied();
        let right_module = right_modules.first().copied();

        let l_edge = left_module.map(|i| self.module_positions[i].1 + self.modules[i].hp());
        let r_edge = right_module.map(|i| self.module_positions[i].1);

        if let (Some(l_val), Some(r_val)) = (l_edge, r_edge) {
            if l_val + width > r_val {
                hp = l_val;
                let mut x_right = hp + width;
                for &r_idx in &right_modules {
                    let r_pos = self.module_positions[r_idx].1;
                    let r_width = self.modules[r_idx].hp();

                    if r_pos >= x_right {
                        break;
                    }

                    self.module_positions[r_idx].1 = x_right;
                    x_right += r_width;
                }
            } else if l_val > hp {
                hp = l_val;
            } else if r_val < hp + width {
                hp = r_val.saturating_sub(width);
            }
        } else if let Some(l_val) = l_edge {
            if l_val > hp {
                hp = l_val;
            }
        } else if let Some(r_val) = r_edge {
            if r_val < hp + width {
                if r_val >= width {
                    hp = r_val - width;
                } else {
                    hp = 0;
                    let mut x_right = hp + width;
                    for &r_idx in &right_modules {
                        let r_pos = self.module_positions[r_idx].1;
                        let r_width = self.modules[r_idx].hp();

                        if r_pos >= x_right {
                            break;
                        }

                        self.module_positions[r_idx].1 = x_right;
                        x_right += r_width;
                    }
                }
            }
        }

        self.module_positions[index] = (row, hp);
    }

    fn find_nearest_free_pos(
        &self,
        index: usize,
        row: usize,
        start_hp: usize,
        width: usize,
    ) -> (usize, usize) {
        let check_pos = |test_hp: usize| -> bool {
            for i in 0..self.modules.len() {
                if i == index {
                    continue;
                }
                if self.module_positions[i].0 != row {
                    continue;
                }
                let p = self.module_positions[i].1;
                let w = self.modules[i].hp();
                if p < test_hp + width && test_hp < p + w {
                    return false;
                }
            }
            true
        };

        let mut offset = 0;
        loop {
            if start_hp >= offset && check_pos(start_hp - offset) {
                return (row, start_hp - offset);
            }
            if offset > 0 && check_pos(start_hp + offset) {
                return (row, start_hp + offset);
            }
            offset += 1;
        }
    }

    pub fn set_bypassed(&mut self, index: usize, bypassed: bool) {
        if index < self.module_bypassed.len() {
            self.module_bypassed[index] = bypassed;
        }
    }

    pub fn is_bypassed(&self, index: usize) -> bool {
        self.module_bypassed.get(index).copied().unwrap_or(false)
    }

    pub fn get_module_mut(&mut self, index: usize) -> Option<&mut Box<dyn Module + Send>> {
        self.modules.get_mut(index)
    }

    pub fn get_module(&self, index: usize) -> Option<&(dyn Module + Send)> {
        self.modules.get(index).map(|m| m.as_ref())
    }

    pub fn num_modules(&self) -> usize {
        self.modules.len()
    }

    pub fn modules(&self) -> &[Box<dyn Module + Send>] {
        &self.modules
    }

    pub fn modules_mut(&mut self) -> &mut Vec<Box<dyn Module + Send>> {
        &mut self.modules
    }

    pub fn clear(&mut self) {
        self.modules.clear();
        self.module_positions.clear();
        self.module_bypassed.clear();
        self.graph.cables.clear();
        self.audio_output_module = None;
    }

    pub fn clear_cables(&mut self) {
        self.graph.cables.clear();
    }

    pub fn set_audio_output_module(&mut self, module_idx: usize) {
        if module_idx < self.modules.len() {
            self.audio_output_module = Some(module_idx);
        }
    }

    pub fn add_cable(
        &mut self,
        from_module: u32,
        from_port: u32,
        to_module: u32,
        to_port: u32,
        color: String,
    ) {
        self.graph.cables.push(Cable { from_module, from_port, to_module, to_port, color });
    }

    pub fn remove_cable(&mut self, index: usize) {
        if index < self.graph.cables.len() {
            self.graph.cables.remove(index);
        }
    }

    pub fn remove_module(&mut self, index: usize, smart_rearrange: bool) {
        if index >= self.modules.len() {
            return;
        }

        if smart_rearrange {
            self.unsqueeze_module_pos(index);
        }

        // 1. Remove cables connected to this module
        self.graph
            .cables
            .retain(|c| c.from_module as usize != index && c.to_module as usize != index);

        // 2. Adjust cable indices for modules shifted down
        for cable in &mut self.graph.cables {
            if cable.from_module as usize > index {
                cable.from_module -= 1;
            }
            if cable.to_module as usize > index {
                cable.to_module -= 1;
            }
        }

        // 3. Remove module and position
        self.modules.remove(index);
        self.module_positions.remove(index);
        if index < self.module_bypassed.len() {
            self.module_bypassed.remove(index);
        }

        // 4. Update audio output index if necessary
        if let Some(audio_idx) = self.audio_output_module {
            if audio_idx == index {
                self.audio_output_module = None;
            } else if audio_idx > index {
                self.audio_output_module = Some(audio_idx - 1);
            }
        }
    }

    pub fn cables(&self) -> &[Cable] {
        &self.graph.cables
    }

    pub fn to_patch(&self) -> Patch {
        let mut modules = Vec::new();
        for (i, module) in self.modules.iter().enumerate() {
            let mut params = HashMap::new();
            for p in 0..module.num_params() {
                params.insert(module.param_name(p), module.get_param(p));
            }

            let (row, hp) =
                if i < self.module_positions.len() { self.module_positions[i] } else { (0, 0) };

            modules.push(rack2_core::patch::ModuleDef {
                id: i as u32,
                kind: module.name().to_string(),
                params,
                row,
                position: hp,
                bypassed: self.module_bypassed.get(i).copied().unwrap_or(false),
            });
        }

        Patch { name: "Patch".to_string(), modules, cables: self.graph.cables.clone() }
    }

    pub fn process_block(&mut self) -> &[f32] {
        let block_size = self.block_size.0;

        // 1. Determine Input Channels for all modules
        // Map (module_idx, input_port_idx) -> max_channels
        let mut input_channels: HashMap<(usize, usize), usize> = HashMap::new();

        for cable in &self.graph.cables {
            let src_idx = cable.from_module as usize;
            let dst_idx = cable.to_module as usize;
            if src_idx < self.modules.len() && dst_idx < self.modules.len() {
                // Get output channels from source
                let src_ch = self.modules[src_idx].get_output_channels(cable.from_port as usize);
                let entry = input_channels.entry((dst_idx, cable.to_port as usize)).or_insert(0);
                *entry = (*entry).max(src_ch);
            }
        }

        // Apply input channels (resizing buffers in modules)
        for ((mod_idx, port_idx), channels) in input_channels {
            if let Some(m) = self.modules.get_mut(mod_idx) {
                // Ensure at least 1 channel
                let ch = if channels == 0 { 1 } else { channels };
                m.set_input_channels(port_idx, ch);
            }
        }

        // 2. Clear Master Output
        self.output_buffer.fill(0.0);

        // 3. Clear all module inputs
        for m in &mut self.modules {
            for i in 0..m.num_inputs() {
                if let Some(buf) = m.get_input_buffer(i) {
                    buf.fill(0.0);
                }
            }
        }

        // 4. Process Cables (Polyphonic Summing)
        let graph = &self.graph;
        let modules = &mut self.modules;

        for cable in &graph.cables {
            let src_idx = cable.from_module as usize;
            let dst_idx = cable.to_module as usize;

            if src_idx < modules.len() && dst_idx < modules.len() && src_idx != dst_idx {
                let (src_mod, dst_mod) = if src_idx < dst_idx {
                    let (left, right) = modules.split_at_mut(dst_idx);
                    (&mut left[src_idx], &mut right[0])
                } else {
                    let (left, right) = modules.split_at_mut(src_idx);
                    (&mut right[0], &mut left[dst_idx])
                };

                let src_port = cable.from_port as usize;
                let dst_port = cable.to_port as usize;

                let src_channels = src_mod.get_output_channels(src_port);

                if let Some(out_buf) = src_mod.get_output_buffer(src_port) {
                    // Temp copy
                    let temp_out = out_buf.to_vec();

                    if let Some(in_buf) = dst_mod.get_input_buffer(dst_port) {
                        // Calculate dst channels from buffer size
                        let dst_channels = in_buf.len() / block_size;
                        let channels_to_copy = std::cmp::min(src_channels, dst_channels);

                        for c in 0..channels_to_copy {
                            let start = c * block_size;
                            let end = start + block_size;

                            if end <= temp_out.len() && end <= in_buf.len() {
                                let src_slice = &temp_out[start..end];
                                let dst_slice = &mut in_buf[start..end];
                                for (s, d) in src_slice.iter().zip(dst_slice.iter_mut()) {
                                    *d += *s;
                                }
                            }
                        }
                    }
                }
            }
        }

        // 5. Process Modules
        let bypassed_list = &self.module_bypassed;
        let block_size_val = self.block_size.0;
        let sample_rate_val = self.sample_rate.0 as f32;

        for (i, m) in modules.iter_mut().enumerate() {
            let is_bypassed = bypassed_list.get(i).copied().unwrap_or(false);
            if is_bypassed {
                let num_ins = m.num_inputs();
                let num_outs = m.num_outputs();

                for p in 0..num_outs {
                    let mut routed = false;
                    if p < num_ins {
                        // Attempt to copy input to output
                        // We need to copy via a temporary buffer because we can't get two mutable borrows from `m` at once
                        if let Some(in_buf) = m.get_input_buffer(p) {
                            let temp = in_buf.to_vec();
                            if let Some(out_buf) = m.get_output_buffer(p) {
                                if out_buf.len() == temp.len() {
                                    out_buf.copy_from_slice(&temp);
                                    routed = true;
                                }
                            }
                        }
                    }

                    if !routed {
                        if let Some(out_buf) = m.get_output_buffer(p) {
                            out_buf.fill(0.0);
                        }
                    }
                }
            } else {
                m.process_block(block_size_val, sample_rate_val);
            }
        }

        // 6. Copy AudioOutput input to Master Output
        if let Some(out_idx) = self.audio_output_module {
            // Check if audio output module is bypassed
            let is_bypassed = bypassed_list.get(out_idx).copied().unwrap_or(false);

            if !is_bypassed {
                if let Some(module) = modules.get_mut(out_idx) {
                    let mut has_l = false;
                    let mut has_r = false;

                    // Extract Left channel to output buffer (even indices)
                    if let Some(in_buf_l) = module.get_input_buffer(0) {
                        if in_buf_l.len() >= block_size {
                            for (i, &sample) in in_buf_l.iter().enumerate().take(block_size) {
                                self.output_buffer[i * 2] = sample;
                            }
                            has_l = true;
                        }
                    }

                    // Extract Right channel to output buffer (odd indices)
                    if let Some(in_buf_r) = module.get_input_buffer(1) {
                        if in_buf_r.len() >= block_size {
                            for (i, &sample) in in_buf_r.iter().enumerate().take(block_size) {
                                self.output_buffer[i * 2 + 1] = sample;
                            }
                            has_r = true;
                        }
                    }

                    // If mono (L only), duplicate L to R
                    if has_l && !has_r {
                        for i in 0..block_size {
                            self.output_buffer[i * 2 + 1] = self.output_buffer[i * 2];
                        }
                    } else if has_r && !has_l {
                        // If only R, duplicate R to L
                        for i in 0..block_size {
                            self.output_buffer[i * 2] = self.output_buffer[i * 2 + 1];
                        }
                    }
                }
            }
        }

        self.clock.advance(self.block_size.0 as u64);
        &self.output_buffer
    }
}

#[cfg(test)]
#[path = "lib.test.rs"]
mod tests;
