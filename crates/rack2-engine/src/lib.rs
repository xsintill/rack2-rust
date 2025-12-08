use rack2_core::{
    graph::Graph,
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

    pub fn process_block(&mut self) -> &[f32] {
        // Reset buffer
        self.output_buffer.fill(0.0);

        // Helper buffer for module output (to be summed)
        let mut module_buffer = vec![0.0; self.block_size.0];

        for m in &mut self.modules {
            module_buffer.fill(0.0);
            m.process_block(&mut module_buffer, self.sample_rate.0 as f32);

            // Sum to main mix
            for (out, inp) in self.output_buffer.iter_mut().zip(module_buffer.iter()) {
                *out += *inp;
            }
        }
        self.clock.advance(self.block_size.0 as u64);
        &self.output_buffer
    }
}
