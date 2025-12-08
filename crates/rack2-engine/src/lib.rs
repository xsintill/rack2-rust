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
    modules: Vec<Box<dyn Module>>,
}

impl Engine {
    pub fn new(graph: Graph, patch: Patch) -> Self {
        Self {
            graph,
            patch,
            clock: SampleClock::default(),
            sample_rate: SampleRate(44100),
            block_size: BlockSize(64),
            modules: Vec::new(),
        }
    }

    pub fn register_module(&mut self, m: Box<dyn Module>) {
        self.modules.push(m);
    }

    pub fn process_block(&mut self) {
        for m in &mut self.modules {
            m.process_block(self.block_size.0);
        }
        self.clock.advance(self.block_size.0 as u64);
    }
}
