use rack2_plugin_api::Module;

pub struct AudioOutput {
    input_buffer: Vec<f32>,
}

impl Default for AudioOutput {
    fn default() -> Self {
        Self::new()
    }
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

    fn hp(&self) -> usize {
        10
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

#[cfg(test)]
#[path = "output.test.rs"]
mod tests;
