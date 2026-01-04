use crate::util::SchmittTrigger;
use rack2_plugin_api::Module;
use std::f32::consts::PI;

pub struct LFO {
    phase: f32,
    freq: f32, // Parameter
    fm_input: Vec<f32>,
    reset_input: Vec<f32>,
    sine_output: Vec<f32>,
    tri_output: Vec<f32>,
    saw_output: Vec<f32>,
    sqr_output: Vec<f32>,
    reset_trigger: SchmittTrigger,
}

impl Default for LFO {
    fn default() -> Self {
        Self::new()
    }
}

impl LFO {
    pub fn new() -> Self {
        Self {
            phase: 0.0,
            freq: 1.0, // Default 1 Hz
            fm_input: vec![0.0; 64],
            reset_input: vec![0.0; 64],
            sine_output: vec![0.0; 64],
            tri_output: vec![0.0; 64],
            saw_output: vec![0.0; 64],
            sqr_output: vec![0.0; 64],
            reset_trigger: SchmittTrigger::new(),
        }
    }
}

impl Module for LFO {
    fn name(&self) -> &str {
        "LFO"
    }

    fn process_block(&mut self, block_size: usize, sample_rate: f32) {
        // Resize buffers if needed
        if self.fm_input.len() != block_size {
            self.fm_input.resize(block_size, 0.0);
        }
        if self.reset_input.len() != block_size {
            self.reset_input.resize(block_size, 0.0);
        }
        if self.sine_output.len() != block_size {
            self.sine_output.resize(block_size, 0.0);
        }
        if self.tri_output.len() != block_size {
            self.tri_output.resize(block_size, 0.0);
        }
        if self.saw_output.len() != block_size {
            self.saw_output.resize(block_size, 0.0);
        }
        if self.sqr_output.len() != block_size {
            self.sqr_output.resize(block_size, 0.0);
        }

        let dt = 1.0 / sample_rate;

        for i in 0..block_size {
            // Reset
            if self.reset_trigger.process(self.reset_input[i]) {
                self.phase = 0.0;
            }

            // Frequency with FM (1V/oct)
            // Base frequency is self.freq (Hz).
            // FM input adds octaves.
            let fm = self.fm_input[i];
            let f = self.freq * 2.0_f32.powf(fm);

            // Phase accumulation
            self.phase += f * dt;
            if self.phase >= 1.0 {
                self.phase -= 1.0;
            }

            // Outputs (+/- 5V)
            // Sine
            self.sine_output[i] = 5.0 * (2.0 * PI * self.phase).sin();

            // Saw (Ramp Up)
            // -5V to +5V
            // phase 0 -> -5, phase 1 -> 5
            self.saw_output[i] = 5.0 * (2.0 * self.phase - 1.0);

            // Triangle
            // phase 0 -> 0, 0.25 -> 5, 0.5 -> 0, 0.75 -> -5, 1.0 -> 0
            // Or simpler: 2 * abs(2 * phase - 1) - 1 ...
            // Let's align it with Sine? Sine starts at 0 going up.
            // Tri starts at 0 going up?
            // Standard:
            // 0.0-0.25: 0 to 5
            // 0.25-0.75: 5 to -5
            // 0.75-1.0: -5 to 0
            let tri = if self.phase < 0.25 {
                self.phase * 4.0
            } else if self.phase < 0.75 {
                1.0 - (self.phase - 0.25) * 4.0
            } else {
                -1.0 + (self.phase - 0.75) * 4.0
            };
            self.tri_output[i] = 5.0 * tri;

            // Square
            // phase 0-0.5 -> 5V, 0.5-1.0 -> -5V
            self.sqr_output[i] = if self.phase < 0.5 { 5.0 } else { -5.0 };
        }
    }

    fn num_inputs(&self) -> usize {
        2 // 0: FM, 1: Reset
    }

    fn num_outputs(&self) -> usize {
        4 // 0: Sine, 1: Tri, 2: Saw, 3: Sqr
    }

    fn get_input_buffer(&mut self, port: usize) -> Option<&mut [f32]> {
        match port {
            0 => Some(&mut self.fm_input),
            1 => Some(&mut self.reset_input),
            _ => None,
        }
    }

    fn get_output_buffer(&mut self, port: usize) -> Option<&mut [f32]> {
        match port {
            0 => Some(&mut self.sine_output),
            1 => Some(&mut self.tri_output),
            2 => Some(&mut self.saw_output),
            3 => Some(&mut self.sqr_output),
            _ => None,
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
            self.freq
        } else {
            0.0
        }
    }

    fn set_param(&mut self, param: usize, value: f32) {
        if param == 0 {
            self.freq = value;
        }
    }

    fn param_name(&self, param: usize) -> String {
        match param {
            0 => "Frequency".to_string(),
            _ => format!("{}", param),
        }
    }

    fn input_name(&self, port: usize) -> String {
        match port {
            0 => "FM".to_string(),
            1 => "Reset".to_string(),
            _ => format!("Input {}", port + 1),
        }
    }

    fn output_name(&self, port: usize) -> String {
        match port {
            0 => "Sine ∿".to_string(),
            1 => "Triangle ▴".to_string(),
            2 => "Saw ⊿".to_string(),
            3 => "Square ⊓".to_string(),
            _ => format!("Output {}", port + 1),
        }
    }

    fn param_range(&self, param: usize) -> std::ops::RangeInclusive<f32> {
        if param == 0 {
            0.1..=20.0
        } else {
            0.0..=1.0
        }
    }

    fn param_quantize_step(&self, param: usize) -> Option<f32> {
        if param == 0 {
            Some(0.1)
        } else {
            None
        }
    }
}

#[cfg(test)]
#[path = "lfo.test.rs"]
mod tests;
