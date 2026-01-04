use super::*;
use rack2_plugin_api::Module;

#[test]
fn test_sequencer_basics() {
    let module = Sequencer::new();
    assert_eq!(module.name(), "Sequencer");
    assert_eq!(module.num_inputs(), 2);
    assert_eq!(module.num_outputs(), 2);
    assert_eq!(module.num_params(), 8);
    assert_eq!(module.hp(), 14);
    
    // Default
    let default_module = Sequencer::default();
    assert_eq!(default_module.name(), "Sequencer");
}

#[test]
fn test_sequencer_params() {
    let mut module = Sequencer::new();
    
    for i in 0..8 {
        assert_eq!(module.get_param(i), 0.0);
        module.set_param(i, i as f32 * 0.1);
        assert_eq!(module.get_param(i), i as f32 * 0.1);
        assert_eq!(module.param_name(i), format!("Step {}", i + 1));
    }
    
    // Out of bounds
    assert_eq!(module.get_param(8), 0.0);
    module.set_param(8, 1.0); // Should be safe
    
    assert_eq!(module.param_range(0), 0.0..=1.0);
}

#[test]
fn test_sequencer_buffers() {
    let mut module = Sequencer::new();
    
    // Inputs: 0=Clock, 1=Reset
    assert!(module.get_input_buffer(0).is_some());
    assert!(module.get_input_buffer(1).is_some());
    assert!(module.get_input_buffer(2).is_none());
    
    // Outputs: 0=CV, 1=Gate
    assert!(module.get_output_buffer(0).is_some());
    assert!(module.get_output_buffer(1).is_some());
    assert!(module.get_output_buffer(2).is_none());
}

#[test]
fn test_sequencer_process() {
    let mut module = Sequencer::new();
    let block_size = 128;
    let sample_rate = 44100.0;
    
    // Set steps
    for i in 0..8 {
        module.set_param(i, (i + 1) as f32); // 1.0, 2.0, ... 8.0
    }
    
    // Initial state: Step 0, CV = 1.0 (Wait, implementation starts at step 0)
    // Actually `step: 0` initialized.
    // Clock trigger advances step?
    // Code:
    // if self.clock_trigger.process(clock) {
    //     self.step = (self.step + 1) % self.num_steps;
    // }
    // self.cv_output[i] = self.steps[self.step];
    
    // So initially (before any clock), it outputs step 0?
    // Yes.
    
    module.process_block(block_size, sample_rate);
    {
        let cv_out = module.get_output_buffer(0).unwrap();
        assert_eq!(cv_out[0], 1.0);
    }
    
    // Send Clock
    {
        let clock_in = module.get_input_buffer(0).unwrap();
        // Trigger at sample 10
        clock_in[10] = 10.0;
    }
    
    module.process_block(block_size, sample_rate);
    
    // At sample 10, clock triggers -> step becomes 1 -> output 2.0
    {
        let cv_out = module.get_output_buffer(0).unwrap();
        // Before sample 10, should be 1.0 (step 0)
        assert_eq!(cv_out[0], 1.0);
        // At sample 10, step increments
        assert_eq!(cv_out[10], 2.0);
    }
    
    // Check Gate
    // Code:
    // if self.clock_trigger.process(clock) { ... gate_timer = 0.1 }
    // if self.gate_timer > 0.0 { gate_output = 10.0; gate_timer -= dt }
    {
        let gate_out = module.get_output_buffer(1).unwrap();
        assert_eq!(gate_out[0], 0.0);
        assert_eq!(gate_out[10], 10.0);
    }
    
    // Reset
    // Send reset at sample 20
    {
        let reset_in = module.get_input_buffer(1).unwrap();
        reset_in[20] = 10.0;
    }
    
    module.process_block(block_size, sample_rate);
    
    // Reset sets step to 0
    {
        let cv_out = module.get_output_buffer(0).unwrap();
        assert_eq!(cv_out[20], 1.0); // Back to step 0 value (1.0)
    }
}
