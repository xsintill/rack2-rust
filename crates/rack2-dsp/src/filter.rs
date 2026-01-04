use rack2_plugin_api::Module;
use std::f32::consts::PI;

pub struct VCF {
    freq: f32,
    res: f32,
    low: f32,
    band: f32,
    input_buffer: Vec<f32>,
    freq_cv_buffer: Vec<f32>,
    res_cv_buffer: Vec<f32>,
    output_low: Vec<f32>,
    output_high: Vec<f32>,
    output_band: Vec<f32>,
    output_notch: Vec<f32>,
}

impl Default for VCF {
    fn default() -> Self {
        Self::new()
    }
}

impl VCF {
    pub fn new() -> Self {
        Self {
            freq: 440.0,
            res: 0.0,
            low: 0.0,
            band: 0.0,
            input_buffer: vec![0.0; 64],
            freq_cv_buffer: vec![0.0; 64],
            res_cv_buffer: vec![0.0; 64],
            output_low: vec![0.0; 64],
            output_high: vec![0.0; 64],
            output_band: vec![0.0; 64],
            output_notch: vec![0.0; 64],
        }
    }
}

impl Module for VCF {
    fn name(&self) -> &str {
        "VCF"
    }

    fn process_block(&mut self, block_size: usize, sample_rate: f32) {
        // Resize buffers if needed
        if self.input_buffer.len() != block_size {
            self.input_buffer.resize(block_size, 0.0);
            self.freq_cv_buffer.resize(block_size, 0.0);
            self.res_cv_buffer.resize(block_size, 0.0);
            self.output_low.resize(block_size, 0.0);
            self.output_high.resize(block_size, 0.0);
            self.output_band.resize(block_size, 0.0);
            self.output_notch.resize(block_size, 0.0);
        }

        let dt = 1.0 / sample_rate;

        for i in 0..block_size {
            let input = self.input_buffer[i];

            // Calculate frequency with CV (Linear FM for simplicity here, usually exponential)
            // Base freq * 2^CV
            let mut f_hz = self.freq * 2.0_f32.powf(self.freq_cv_buffer[i]);
            f_hz = f_hz.clamp(10.0, sample_rate / 2.0);

            // Calculate resonance with CV
            let r = (self.res + self.res_cv_buffer[i]).clamp(0.0, 0.99);

            // Simple SVF discretization
            // f = 2 * sin(pi * cutoff / fs)
            let f = 2.0 * (PI * f_hz * dt).sin();
            let q = 1.0 - r; // q relates to damping, 0 res -> q=1, high res -> q small

            // 2x oversampling or simple loop
            // low += f * band
            // high = input - low - q*band
            // band += f * high

            // We'll use a slightly more stable form for higher frequencies if needed, but this is standard
            self.low += f * self.band;
            let high = input - self.low - q * self.band;
            self.band += f * high;
            let notch = input - self.band;

            self.output_low[i] = self.low;
            self.output_high[i] = high;
            self.output_band[i] = self.band;
            self.output_notch[i] = notch;
        }
    }

    fn num_inputs(&self) -> usize {
        3
    }

    fn num_outputs(&self) -> usize {
        4
    }

    fn get_input_buffer(&mut self, port: usize) -> Option<&mut [f32]> {
        match port {
            0 => Some(&mut self.input_buffer),
            1 => Some(&mut self.freq_cv_buffer),
            2 => Some(&mut self.res_cv_buffer),
            _ => None,
        }
    }

    fn get_output_buffer(&mut self, port: usize) -> Option<&mut [f32]> {
        match port {
            0 => Some(&mut self.output_low),
            1 => Some(&mut self.output_high),
            2 => Some(&mut self.output_band),
            3 => Some(&mut self.output_notch),
            _ => None,
        }
    }

    fn num_params(&self) -> usize {
        2
    }

    fn hp(&self) -> usize {
        20
    }

    fn get_param(&self, param: usize) -> f32 {
        match param {
            0 => self.freq,
            1 => self.res,
            _ => 0.0,
        }
    }

    fn set_param(&mut self, param: usize, value: f32) {
        match param {
            0 => self.freq = value,
            1 => self.res = value,
            _ => {}
        }
    }

    fn param_name(&self, param: usize) -> String {
        match param {
            0 => "Frequency".to_string(),
            1 => "Resonance".to_string(),
            _ => format!("{}", param),
        }
    }

    fn param_range(&self, param: usize) -> std::ops::RangeInclusive<f32> {
        if param == 0 {
            20.0..=5000.0
        } else {
            0.0..=1.0
        }
    }

    fn param_quantize_step(&self, param: usize) -> Option<f32> {
        if param == 0 {
            Some(1.0) // 1 Hz steps for filter frequency
        } else {
            None
        }
    }
}

#[cfg(test)]
#[path = "filter.test.rs"]
mod tests;
