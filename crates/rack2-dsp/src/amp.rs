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

        for (in_sample, out_sample) in self.input_buffer.iter().zip(self.output_buffer.iter_mut()) {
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

    fn hp(&self) -> usize {
        14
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

    fn param_name(&self, param: usize) -> String {
        match param {
            0 => "Level".to_string(),
            _ => format!("{}", param),
        }
    }
}

#[cfg(test)]
#[path = "amp.test.rs"]
mod tests;

pub struct VCA {
    level: f32,
    input_buffer: Vec<f32>,
    cv_buffer: Vec<f32>,
    output_buffer: Vec<f32>,
}

impl Default for VCA {
    fn default() -> Self {
        Self::new()
    }
}

impl VCA {
    pub fn new() -> Self {
        Self {
            level: 1.0,
            input_buffer: vec![0.0; 64],
            cv_buffer: vec![0.0; 64],
            output_buffer: vec![0.0; 64],
        }
    }
}

impl Module for VCA {
    fn name(&self) -> &str {
        "VCA"
    }

    fn process_block(&mut self, block_size: usize, _sample_rate: f32) {
        if self.input_buffer.len() != block_size {
            self.input_buffer.resize(block_size, 0.0);
        }
        if self.cv_buffer.len() != block_size {
            self.cv_buffer.resize(block_size, 0.0);
        }
        if self.output_buffer.len() != block_size {
            self.output_buffer.resize(block_size, 0.0);
        }

        for i in 0..block_size {
            // Gain = Level * (CV / 10.0)
            // If CV is 10V (from ADSR), gain is Level * 1.0.
            // We assume CV input is 0-10V.
            // We clamp CV to 0-10V? No, VCA can handle negative CV (inverted phase).
            // But usually VCA for envelope is 0-10V.
            let cv = self.cv_buffer[i] * 0.1; // Scale 10V to 1.0
            self.output_buffer[i] = self.input_buffer[i] * self.level * cv;
        }
    }

    fn num_inputs(&self) -> usize {
        2 // 0: Audio, 1: CV
    }

    fn num_outputs(&self) -> usize {
        1
    }

    fn get_input_buffer(&mut self, port: usize) -> Option<&mut [f32]> {
        match port {
            0 => Some(&mut self.input_buffer),
            1 => Some(&mut self.cv_buffer),
            _ => None,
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
        1 // Level
    }

    fn hp(&self) -> usize {
        14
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

    fn param_name(&self, param: usize) -> String {
        match param {
            0 => "Level".to_string(),
            _ => format!("{}", param),
        }
    }
}
