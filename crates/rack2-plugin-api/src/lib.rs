pub trait Module {
    fn name(&self) -> &str;
    // Audio
    fn process(&mut self, _inputs: &[&[f32]], _outputs: &mut [&mut [f32]]) {}
    fn process_block(&mut self, _block_size: usize, _sample_rate: f32) {}

    // Metadata
    fn num_inputs(&self) -> usize;
    fn num_outputs(&self) -> usize;
    fn num_params(&self) -> usize;

    // Port access
    // Returns the buffer for the given input port index
    fn get_input_buffer(&mut self, port: usize) -> Option<&mut [f32]>;
    // Returns the buffer for the given output port index
    fn get_output_buffer(&mut self, port: usize) -> Option<&mut [f32]>;

    // IO Setup
    fn set_input_channels(&mut self, _port: usize, _channels: usize) {}
    fn get_output_channels(&self, _port: usize) -> usize {
        1
    }

    // Parameter access
    fn get_param(&self, param: usize) -> f32;
    fn set_param(&mut self, param: usize, value: f32);
    fn param_name(&self, param: usize) -> String {
        format!("{}", param)
    }
    fn input_name(&self, port: usize) -> String {
        format!("Input {}", port + 1)
    }
    fn short_input_name(&self, port: usize) -> String {
        format!("{}", port)
    }
    fn output_name(&self, port: usize) -> String {
        format!("Output {}", port + 1)
    }
    fn short_output_name(&self, port: usize) -> String {
        format!("{}", port)
    }
    fn param_range(&self, _param: usize) -> std::ops::RangeInclusive<f32> {
        0.0..=1.0
    }

    fn param_quantize_step(&self, _param: usize) -> Option<f32> {
        None
    }

    fn get_string_param(&self, _param: usize) -> String {
        String::new()
    }
    fn set_string_param(&mut self, _param: usize, _value: String) {}

    // Layout
    fn hp(&self) -> usize {
        10
    } // Width in HP units (default 10)

    // Theming
    fn light_panel_color(&self) -> (u8, u8, u8) {
        (235, 235, 235)
    }
    fn dark_panel_color(&self) -> (u8, u8, u8) {
        (42, 42, 42)
    }

    // Lights
    fn num_lights(&self) -> usize {
        0
    }
    fn get_light(&self, _light: usize) -> f32 {
        0.0
    }
}

#[cfg(test)]
#[path = "lib.test.rs"]
mod tests;
