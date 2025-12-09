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
    patch: Patch,
    clock: SampleClock,
    sample_rate: SampleRate,
    block_size: BlockSize,
    modules: Vec<Box<dyn Module + Send>>,
    output_buffer: Vec<f32>,
    audio_output_module: Option<usize>,
}

impl Engine {
    pub fn new(graph: Graph, patch: Patch) -> Self {
        let block_size = 64;
        Self {
            graph,
            patch,
            clock: SampleClock::default(),
            sample_rate: SampleRate(44100),
            block_size: BlockSize(block_size),
            modules: Vec::new(),
            output_buffer: vec![0.0; block_size],
            audio_output_module: None,
        }
    }

    pub fn register_module(&mut self, m: Box<dyn Module + Send>) -> usize {
        let id = self.modules.len();
        self.modules.push(m);
        id
    }

    pub fn get_module_mut(&mut self, index: usize) -> Option<&mut Box<dyn Module + Send>> {
        self.modules.get_mut(index)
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
        self.graph.cables.clear();
        self.audio_output_module = None;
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

    pub fn cables(&self) -> &[Cable] {
        &self.graph.cables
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
        for m in modules.iter_mut() {
            m.process_block(self.block_size.0, self.sample_rate.0 as f32);
        }

        // 6. Copy AudioOutput input to Master Output
        if let Some(out_idx) = self.audio_output_module {
            if let Some(module) = modules.get_mut(out_idx) {
                if let Some(in_buf) = module.get_input_buffer(0) {
                    // Take first channel (Mono)
                    if in_buf.len() >= block_size {
                        self.output_buffer.copy_from_slice(&in_buf[0..block_size]);
                    }
                }
            }
        }

        self.clock.advance(self.block_size.0 as u64);
        &self.output_buffer
    }
}
