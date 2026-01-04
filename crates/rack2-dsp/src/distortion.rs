use rack2_plugin_api::Module;

pub struct Distortion {
    drive: f32, // pre-gain before waveshaper
    mix: f32,   // dry/wet mix [0..1]
    level: f32, // post level/output gain
    input_buffer: Vec<f32>,
    output_buffer: Vec<f32>,
}

impl Default for Distortion {
    fn default() -> Self {
        Self::new()
    }
}

impl Distortion {
    pub fn new() -> Self {
        Self {
            drive: 1.0,
            mix: 1.0,
            level: 1.0,
            input_buffer: vec![0.0; 64],
            output_buffer: vec![0.0; 64],
        }
    }
}

impl Module for Distortion {
    fn name(&self) -> &str {
        "Distortion"
    }

    fn process_block(&mut self, block_size: usize, _sample_rate: f32) {
        if self.input_buffer.len() != block_size {
            self.input_buffer.resize(block_size, 0.0);
        }
        if self.output_buffer.len() != block_size {
            self.output_buffer.resize(block_size, 0.0);
        }

        let drive = self.drive.max(0.0);
        let mix = self.mix.clamp(0.0, 1.0);
        let level = self.level.max(0.0);

        for i in 0..block_size {
            let x = self.input_buffer[i];
            let y = (drive * x).tanh();
            let out = mix * y + (1.0 - mix) * x;
            self.output_buffer[i] = out * level;
        }
    }

    fn num_inputs(&self) -> usize {
        1
    }

    fn num_outputs(&self) -> usize {
        1
    }

    fn num_params(&self) -> usize {
        3
    }

    fn hp(&self) -> usize {
        14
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

    fn get_param(&self, param: usize) -> f32 {
        match param {
            0 => self.drive,
            1 => self.mix,
            2 => self.level,
            _ => 0.0,
        }
    }

    fn set_param(&mut self, param: usize, value: f32) {
        match param {
            0 => self.drive = value,
            1 => self.mix = value,
            2 => self.level = value,
            _ => {}
        }
    }

    fn param_name(&self, param: usize) -> String {
        match param {
            0 => "Drive".to_string(),
            1 => "Mix".to_string(),
            2 => "Level".to_string(),
            _ => format!("{}", param),
        }
    }

    fn param_range(&self, param: usize) -> std::ops::RangeInclusive<f32> {
        match param {
            0 => 0.0..=20.0, // Drive
            1 => 0.0..=1.0,  // Mix
            2 => 0.0..=2.0,  // Level
            _ => 0.0..=1.0,
        }
    }
}

#[cfg(test)]
#[path = "distortion.test.rs"]
mod tests;
