pub mod signal {
    #[derive(Copy, Clone, Default, Debug)]
    pub struct Frame(pub f32, pub f32);
}

pub mod osc {
    use rack2_plugin_api::Module;

    pub struct SineOsc {
        phase: f32,
        freq_hz: f32,
    }

    impl SineOsc {
        pub fn new(freq_hz: f32) -> Self {
            Self { phase: 0.0, freq_hz }
        }
    }

    impl Module for SineOsc {
        fn name(&self) -> &str {
            "SineOsc"
        }
        fn process_block(&mut self, block_size: usize) {
            // Placeholder: advance phase to simulate work
            let dt = 1.0 / 44100.0;
            let incr = 2.0 * std::f32::consts::PI * self.freq_hz * dt;
            self.phase = (self.phase + incr * block_size as f32) % (2.0 * std::f32::consts::PI);
        }
    }
}
