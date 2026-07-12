use rack2_plugin_api::Module;

pub struct AudioOutput {
    input_buffers: [Vec<f32>; 2],
}

impl Default for AudioOutput {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioOutput {
    pub fn new() -> Self {
        Self { input_buffers: [vec![0.0; 64], vec![0.0; 64]] }
    }
}

impl Module for AudioOutput {
    fn name(&self) -> &str {
        "AudioOutput"
    }

    fn process_block(&mut self, block_size: usize, _sample_rate: f32) {
        for buf in &mut self.input_buffers {
            if buf.len() != block_size {
                buf.resize(block_size, 0.0);
            }
        }
        // No processing needed, engine reads input buffer directly
    }

    fn num_inputs(&self) -> usize {
        2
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

    fn input_name(&self, port: usize) -> String {
        match port {
            0 => "Left Input".to_string(),
            1 => "Right Input".to_string(),
            _ => format!("Input {}", port + 1),
        }
    }

    fn short_input_name(&self, port: usize) -> String {
        match port {
            0 => "L".to_string(),
            1 => "R".to_string(),
            _ => format!("{}", port),
        }
    }

    fn get_input_buffer(&mut self, port: usize) -> Option<&mut [f32]> {
        if port < 2 {
            Some(&mut self.input_buffers[port])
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
