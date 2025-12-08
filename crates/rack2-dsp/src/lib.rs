pub mod signal {
    #[derive(Copy, Clone, Default, Debug)]
    pub struct Frame(pub f32, pub f32);
}

pub mod osc {
    use rack2_plugin_api::Module;

    pub struct SineOsc {
        phase: f32,
        freq_hz: f32,
        output_buffer: Vec<f32>,
    }

    impl SineOsc {
        pub fn new(freq_hz: f32) -> Self {
            Self {
                phase: 0.0,
                freq_hz,
                output_buffer: vec![0.0; 64], // Default block size
            }
        }
    }

    impl Module for SineOsc {
        fn name(&self) -> &str {
            "SineOsc"
        }

        fn process_block(&mut self, block_size: usize, sample_rate: f32) {
            if self.output_buffer.len() != block_size {
                self.output_buffer.resize(block_size, 0.0);
            }

            let dt = 1.0 / sample_rate;
            let incr = 2.0 * std::f32::consts::PI * self.freq_hz * dt;

            for sample in self.output_buffer.iter_mut() {
                self.phase += incr;
                if self.phase >= 2.0 * std::f32::consts::PI {
                    self.phase -= 2.0 * std::f32::consts::PI;
                }
                *sample = self.phase.sin();
            }
        }

        fn num_inputs(&self) -> usize {
            0
        }

        fn num_outputs(&self) -> usize {
            1
        }

        fn get_input_buffer(&mut self, _port: usize) -> Option<&mut [f32]> {
            None
        }

        fn get_output_buffer(&mut self, port: usize) -> Option<&mut [f32]> {
            if port == 0 {
                Some(&mut self.output_buffer)
            } else {
                None
            }
        }
    }
}
