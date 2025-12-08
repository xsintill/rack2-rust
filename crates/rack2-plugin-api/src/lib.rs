pub trait Module {
    fn name(&self) -> &str;
    fn process_block(&mut self, block_size: usize, sample_rate: f32);

    // Port access
    // Returns the buffer for the given input port index
    fn get_input_buffer(&mut self, port: usize) -> Option<&mut [f32]>;
    // Returns the buffer for the given output port index
    fn get_output_buffer(&mut self, port: usize) -> Option<&mut [f32]>;
}
