pub trait Module {
    fn name(&self) -> &str;
    fn process_block(&mut self, block_size: usize);
}
