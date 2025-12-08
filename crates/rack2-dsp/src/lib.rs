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

        fn num_params(&self) -> usize {
            1
        }

        fn get_param(&self, param: usize) -> f32 {
            if param == 0 {
                self.freq_hz
            } else {
                0.0
            }
        }

        fn set_param(&mut self, param: usize, value: f32) {
            if param == 0 {
                self.freq_hz = value;
            }
        }
    }
}

pub mod amp {
    use rack2_plugin_api::Module;

    pub struct Gain {
        level: f32,
        input_buffer: Vec<f32>,
        output_buffer: Vec<f32>,
    }

    impl Gain {
        pub fn new(level: f32) -> Self {
            Self { level, input_buffer: vec![0.0; 64], output_buffer: vec![0.0; 64] }
        }
    }

    impl Module for Gain {
        fn name(&self) -> &str {
            "Gain"
        }

        fn process_block(&mut self, block_size: usize, _sample_rate: f32) {
            if self.input_buffer.len() != block_size {
                self.input_buffer.resize(block_size, 0.0);
            }
            if self.output_buffer.len() != block_size {
                self.output_buffer.resize(block_size, 0.0);
            }

            for (in_sample, out_sample) in
                self.input_buffer.iter().zip(self.output_buffer.iter_mut())
            {
                *out_sample = *in_sample * self.level;
            }
        }

        fn num_inputs(&self) -> usize {
            1
        }

        fn num_outputs(&self) -> usize {
            1
        }

        fn get_input_buffer(&mut self, port: usize) -> Option<&mut [f32]> {
            if port == 0 {
                Some(&mut self.input_buffer)
            } else {
                None
            }
        }

        fn get_output_buffer(&mut self, port: usize) -> Option<&mut [f32]> {
            if port == 0 {
                Some(&mut self.output_buffer)
            } else {
                None
            }
        }

        fn num_params(&self) -> usize {
            1
        }

        fn get_param(&self, param: usize) -> f32 {
            if param == 0 {
                self.level
            } else {
                0.0
            }
        }

        fn set_param(&mut self, param: usize, value: f32) {
            if param == 0 {
                self.level = value;
            }
        }
    }
}

pub mod output {
    use rack2_plugin_api::Module;

    pub struct AudioOutput {
        input_buffer: Vec<f32>,
    }

    impl AudioOutput {
        pub fn new() -> Self {
            Self { input_buffer: vec![0.0; 64] }
        }
    }

    impl Module for AudioOutput {
        fn name(&self) -> &str {
            "AudioOutput"
        }

        fn process_block(&mut self, block_size: usize, _sample_rate: f32) {
            if self.input_buffer.len() != block_size {
                self.input_buffer.resize(block_size, 0.0);
            }
            // No processing needed, engine reads input buffer directly
        }

        fn num_inputs(&self) -> usize {
            1
        }

        fn num_outputs(&self) -> usize {
            0
        }

        fn num_params(&self) -> usize {
            0
        }

        fn get_input_buffer(&mut self, port: usize) -> Option<&mut [f32]> {
            if port == 0 {
                Some(&mut self.input_buffer)
            } else {
                None
            }
        }

        fn get_output_buffer(&mut self, _port: usize) -> Option<&mut [f32]> {
            None
        }

        fn get_param(&self, _param: usize) -> f32 {
            0.0
        }

        fn set_param(&mut self, _param: usize, _value: f32) {}
    }
}
