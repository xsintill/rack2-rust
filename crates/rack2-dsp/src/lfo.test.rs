use super::*;
use rack2_plugin_api::Module;

#[test]
fn test_lfo_basics() {
    let lfo = LFO::new();
    assert_eq!(lfo.name(), "LFO");
    assert_eq!(lfo.num_inputs(), 2);
    assert_eq!(lfo.num_outputs(), 4);
    assert_eq!(lfo.num_params(), 1);
    assert_eq!(lfo.hp(), 20);

    assert_eq!(lfo.input_name(0), "FM");
    assert_eq!(lfo.input_name(1), "Reset");

    assert_eq!(lfo.output_name(0), "Sine ∿");
    assert_eq!(lfo.output_name(3), "Square ⊓");
}

#[test]
fn test_lfo_params() {
    let mut lfo = LFO::new();

    // Check param name
    assert_eq!(lfo.param_name(0), "Frequency");

    // Check defaults
    assert_eq!(lfo.get_param(0), 1.0);

    // Set params
    lfo.set_param(0, 5.0);
    assert_eq!(lfo.get_param(0), 5.0);

    // Ranges
    assert_eq!(lfo.param_range(0), 0.1..=20.0);
}

#[test]
fn test_lfo_buffers() {
    let mut lfo = LFO::new();

    // Inputs: 0=FM, 1=Reset
    assert!(lfo.get_input_buffer(0).is_some());
    assert!(lfo.get_input_buffer(1).is_some());
    assert!(lfo.get_input_buffer(2).is_none());

    // Outputs: 0=Sine, 1=Tri, 2=Saw, 3=Sqr
    for i in 0..4 {
        assert!(lfo.get_output_buffer(i).is_some());
    }
    assert!(lfo.get_output_buffer(4).is_none());
}

#[test]
fn test_lfo_process() {
    let mut lfo = LFO::new();
    let block_size = 128;
    let sample_rate = 44100.0;

    // Set Freq to 100 Hz for easier testing (period = 441 samples)
    lfo.set_param(0, 100.0);

    // Resize buffers
    lfo.process_block(block_size, sample_rate);

    // Check outputs
    // Access buffers sequentially to avoid multiple mutable borrows

    // Check Sine
    {
        let sine_out = lfo.get_output_buffer(0).unwrap();

        // Sine should start near 0 and go up
        // At 100Hz, 128 samples is about 1/4 cycle (90 deg)
        // 128/441 = 0.29 cycle.
        // 0.25 cycle is peak.

        // First sample (phase ~0)
        assert!(sine_out[0] > 0.0);
        assert!(sine_out[0] < 1.0); // 5.0 * sin(...)

        // Check peak around 110 samples (1/4 of 441)
        let peak_idx = 110;
        assert!(
            sine_out[peak_idx] > 4.5,
            "Sine should peak around 5.0, got {}",
            sine_out[peak_idx]
        );
    }

    // Check Square
    {
        let sqr_out = lfo.get_output_buffer(3).unwrap();
        // Should be 5.0 for first half cycle (0-220 samples)
        assert_eq!(sqr_out[0], 5.0);
        assert_eq!(sqr_out[100], 5.0);
    }

    // Check Saw
    {
        let saw_out = lfo.get_output_buffer(2).unwrap();
        // Should ramp up from -5 to +5.
        // phase 0 -> -5.
        // phase 0.25 -> 0.
        // At sample 0 (phase ~0), saw should be near -5.
        assert!(saw_out[0] < -4.9);
    }

    // Check Triangle
    {
        let tri_out = lfo.get_output_buffer(1).unwrap();
        // phase 0 -> 0.
        // phase 0.25 -> 5.
        // At sample 0, near 0 going up.
        assert!(tri_out[0] > 0.0);
        assert!(tri_out[0] < 1.0);
        // Peak at sample 110
        let peak_idx = 110;
        assert!(tri_out[peak_idx] > 4.5);
    }
}

#[test]
fn test_lfo_reset() {
    let mut lfo = LFO::new();
    let block_size = 128;
    let sample_rate = 44100.0;

    lfo.set_param(0, 100.0);
    lfo.process_block(block_size, sample_rate); // Advance phase

    // Trigger reset at sample 10
    {
        let reset_in = lfo.get_input_buffer(1).unwrap();
        // reset_in.resize(block_size, 0.0); // handled by process_block
        for i in 0..block_size {
            reset_in[i] = 0.0;
        }
        reset_in[10] = 10.0; // Trigger
    }

    lfo.process_block(block_size, sample_rate);

    {
        let sine_out = lfo.get_output_buffer(0).unwrap();
        assert!(sine_out[10].abs() < 0.5, "Sine should reset near 0, got {}", sine_out[10]);
    }

    {
        let saw_out = lfo.get_output_buffer(2).unwrap();
        assert!(saw_out[10] < -4.9, "Saw should reset near -5, got {}", saw_out[10]);
    }
}

#[test]
fn test_lfo_quantization() {
    let lfo = LFO::new();
    // Param 0 is Frequency
    assert_eq!(lfo.param_quantize_step(0), Some(0.1));
    // Param 1 is out of range (LFO has 1 param)
    assert_eq!(lfo.param_quantize_step(1), None);
}
