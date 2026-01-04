use rack2_plugin_api::Module;

pub struct SineOsc {
    phases: Vec<f32>,
    freq_hz: f32,
    pitch_input: Vec<f32>,
    output_buffer: Vec<f32>,
    input_channels: usize,
}

impl SineOsc {
    pub fn new(freq_hz: f32) -> Self {
        Self {
            phases: vec![0.0],
            freq_hz,
            pitch_input: vec![0.0; 64],
            output_buffer: vec![0.0; 64], // Default block size
            input_channels: 1,
        }
    }
}

impl Module for SineOsc {
    fn name(&self) -> &str {
        "SineOsc"
    }

    fn set_input_channels(&mut self, port: usize, channels: usize) {
        if port == 0 {
            self.input_channels = channels;
        }
    }

    fn get_output_channels(&self, port: usize) -> usize {
        if port == 0 {
            self.input_channels
        } else {
            1
        }
    }

    fn process_block(&mut self, block_size: usize, sample_rate: f32) {
        let channels = self.input_channels;
        let total_samples = channels * block_size;

        if self.output_buffer.len() != total_samples {
            self.output_buffer.resize(total_samples, 0.0);
            self.pitch_input.resize(total_samples, 0.0);
        }
        if self.phases.len() != channels {
            self.phases.resize(channels, 0.0);
        }

        let dt = 1.0 / sample_rate;

        for c in 0..channels {
            for i in 0..block_size {
                let idx = c * block_size + i;

                // 1V/octave
                // f = f0 * 2^cv
                let cv = self.pitch_input[idx];
                let f = self.freq_hz * 2.0_f32.powf(cv);

                let incr = 2.0 * std::f32::consts::PI * f * dt;

                self.phases[c] += incr;
                if self.phases[c] >= 2.0 * std::f32::consts::PI {
                    self.phases[c] -= 2.0 * std::f32::consts::PI;
                }
                self.output_buffer[idx] = 5.0 * self.phases[c].sin();
            }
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
            Some(&mut self.pitch_input)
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

    fn hp(&self) -> usize {
        20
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

    fn param_name(&self, param: usize) -> String {
        match param {
            0 => "Frequency".to_string(),
            _ => format!("{}", param),
        }
    }

    fn param_range(&self, _param: usize) -> std::ops::RangeInclusive<f32> {
        20.0..=2000.0
    }

    fn param_quantize_step(&self, param: usize) -> Option<f32> {
        if param == 0 {
            Some(1.0) // 1 Hz steps for audio oscillator
        } else {
            None
        }
    }
}

#[cfg(test)]
#[path = "osc.test.rs"]
mod tests;
