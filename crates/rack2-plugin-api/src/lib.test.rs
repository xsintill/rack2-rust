use super::*;

struct MockModule;

impl Module for MockModule {
    fn name(&self) -> &str {
        "Mock"
    }
    fn num_inputs(&self) -> usize {
        0
    }
    fn num_outputs(&self) -> usize {
        0
    }
    fn num_params(&self) -> usize {
        0
    }
    fn get_input_buffer(&mut self, _port: usize) -> Option<&mut [f32]> {
        None
    }
    fn get_output_buffer(&mut self, _port: usize) -> Option<&mut [f32]> {
        None
    }
    fn get_param(&self, _param: usize) -> f32 {
        0.0
    }
    fn set_param(&mut self, _param: usize, _value: f32) {}
}

#[test]
fn test_default_methods() {
    let mut module = MockModule;

    // Audio
    module.process(&[], &mut []);
    module.process_block(64, 44100.0);

    // IO Setup
    module.set_input_channels(0, 1);
    assert_eq!(module.get_output_channels(0), 1);

    // Parameter access
    assert_eq!(module.param_name(0), "0");
    assert_eq!(module.input_name(0), "Input 1");
    assert_eq!(module.output_name(0), "Output 1");
    assert_eq!(module.param_range(0), 0.0..=1.0);
    assert_eq!(module.param_quantize_step(0), None);

    // Layout
    assert_eq!(module.hp(), 10);
}
