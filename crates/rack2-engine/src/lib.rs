use rack2_core::{
    graph::{Cable, Graph},
    patch::Patch,
    time::SampleClock,
    types::{BlockSize, SampleRate},
};
use rack2_plugin_api::Module;

pub struct Engine {
    graph: Graph,
    patch: Patch,
    clock: SampleClock,
    sample_rate: SampleRate,
    block_size: BlockSize,
    modules: Vec<Box<dyn Module + Send>>,
    output_buffer: Vec<f32>,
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
        }
    }

    pub fn register_module(&mut self, m: Box<dyn Module + Send>) {
        self.modules.push(m);
    }

    pub fn add_cable(&mut self, from_module: u32, from_port: u32, to_module: u32, to_port: u32) {
        self.graph.cables.push(Cable { from_module, from_port, to_module, to_port });
    }

    pub fn process_block(&mut self) -> &[f32] {
        // 1. Clear Master Output
        self.output_buffer.fill(0.0);

        // 2. Clear all module inputs
        for m in &mut self.modules {
            for i in 0..m.num_inputs() {
                if let Some(buf) = m.get_input_buffer(i) {
                    buf.fill(0.0);
                }
            }
        }

        // 3. Process Cables
        let graph = &self.graph;
        let modules = &mut self.modules;

        for cable in &graph.cables {
            let src_idx = cable.from_module as usize;
            let dst_idx = cable.to_module as usize;

            if src_idx < modules.len() && dst_idx < modules.len() {
                // Handle self-patching gracefully (skip for now or handle copy)
                if src_idx != dst_idx {
                    let (src_mod, dst_mod) = if src_idx < dst_idx {
                        let (left, right) = modules.split_at_mut(dst_idx);
                        (&mut left[src_idx], &mut right[0])
                    } else {
                        let (left, right) = modules.split_at_mut(src_idx);
                        (&mut right[0], &mut left[dst_idx])
                    };

                    // Copy/Sum audio
                    // We take a snapshot of output to avoid borrow checker issues if we needed to,
                    // but here we have disjoint mutable borrows, so it's fine.
                    if let Some(out_buf) = src_mod.get_output_buffer(cable.from_port as usize) {
                        // Create a temporary copy to avoid holding the borrow?
                        // Actually, we can just iterate.
                        // But we need to access `dst_mod` while holding `out_buf`.
                        // `out_buf` borrows from `src_mod`.
                        // `dst_mod` is disjoint.

                        // However, to be safe and simple:
                        let temp_out: Vec<f32> = out_buf.to_vec();

                        if let Some(in_buf) = dst_mod.get_input_buffer(cable.to_port as usize) {
                            for (s, d) in temp_out.iter().zip(in_buf.iter_mut()) {
                                *d += *s;
                            }
                        }
                    }
                }
            }
        }

        // 4. Process Modules and Sum to Master
        for m in modules {
            m.process_block(self.block_size.0, self.sample_rate.0 as f32);

            // Sum output 0 to master mix (Temporary hack)
            if let Some(out_buf) = m.get_output_buffer(0) {
                for (out, mix) in out_buf.iter().zip(self.output_buffer.iter_mut()) {
                    *mix += *out;
                }
            }
        }

        self.clock.advance(self.block_size.0 as u64);
        &self.output_buffer
    }
}
