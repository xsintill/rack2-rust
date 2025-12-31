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
            output_buffer: vec![0.0; block_size],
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

    pub fn set_module_position(&mut self, index: usize, row: usize, hp: usize) {
        if index >= self.modules.len() {
            return;
        }

        // 1. Snapshot current layout
        let width = self.modules[index].hp();

        // 2. Identify collisions in target row
        // Forbidden range: [hp, hp + width)
        // We look for any module (excluding self) that overlaps this range.

        let mut colliding_indices = Vec::new();
        for (i, (r, p)) in self.module_positions.iter().enumerate() {
            if i == index {
                continue;
            }
            if *r == row {
                let w = self.modules[i].hp();
                // Overlap: Start < End_new && Start_new < End
                if *p < hp + width && hp < p + w {
                    colliding_indices.push(i);
                }
            }
        }

        // 3. Resolve collisions
        if !colliding_indices.is_empty() {
            // Find leftmost colliding module
            // We need to compare positions.
            // We can't sort colliding_indices directly by position without looking up positions.
            colliding_indices.sort_by_key(|&i| self.module_positions[i].1);

            let first_idx = colliding_indices[0];
            let first_pos = self.module_positions[first_idx].1;

            // Calculate shift required to move first_idx to hp + width
            // We want first_pos_new = hp + width
            // shift = (hp + width) - first_pos
            // Since it overlaps, hp + width > first_pos, so shift > 0.

            let shift = (hp + width).saturating_sub(first_pos);

            if shift > 0 {
                // Apply shift to first_idx and ALL modules to its right in the same row
                // "To its right" means start_pos >= first_pos
                for (i, (r, p)) in self.module_positions.iter_mut().enumerate() {
                    if i == index {
                        continue;
                    }
                    if *r == row && *p >= first_pos {
                        *p += shift;
                    }
                }
            }
        }

        // 4. Update self
        self.module_positions[index] = (row, hp);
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

    pub fn get_module(&self, index: usize) -> Option<&Box<dyn Module + Send>> {
        self.modules.get(index)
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

    pub fn add_cable(&mut self, from_module: u32, from_port: u32, to_module: u32, to_port: u32) {
        self.graph.cables.push(Cable { from_module, from_port, to_module, to_port });
    }

    pub fn remove_cable(&mut self, index: usize) {
        if index < self.graph.cables.len() {
            self.graph.cables.remove(index);
        }
    }

    pub fn remove_module(&mut self, index: usize) {
        if index >= self.modules.len() {
            return;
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

            if src_idx < modules.len() && dst_idx < modules.len() {
                if src_idx != dst_idx {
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
                    if let Some(in_buf) = module.get_input_buffer(0) {
                        // Take first channel (Mono)
                        if in_buf.len() >= block_size {
                            self.output_buffer.copy_from_slice(&in_buf[0..block_size]);
                        }
                    }
                }
            }
        }

        self.clock.advance(self.block_size.0 as u64);
        &self.output_buffer
    }
}
