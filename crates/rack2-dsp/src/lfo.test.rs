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
        for item in reset_in.iter_mut().take(block_size) {
            *item = 0.0;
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
fn test_lfo_coverage_completion() {
    // 1. Default implementation
    let mut lfo = LFO::default();
    assert_eq!(lfo.name(), "LFO");

    // 2. Invalid Params/Ports coverage
    // set_param invalid index (branch coverage for if param == 0)
    lfo.set_param(1, 10.0); // Should do nothing
                            // get_param invalid index
    assert_eq!(lfo.get_param(1), 0.0);
    // param_name invalid index
    assert_eq!(lfo.param_name(1), "1");
    // input_name invalid index
    assert_eq!(lfo.input_name(2), "Input 3");
    // output_name invalid index
    assert_eq!(lfo.output_name(4), "Output 5");
    // output_name specific indices
    assert_eq!(lfo.output_name(1), "Triangle ▴");
    assert_eq!(lfo.output_name(2), "Saw ⊿");

    // param_range invalid index
    assert_eq!(lfo.param_range(1), 0.0..=1.0);
    // param_quantize_step invalid index
    assert_eq!(lfo.param_quantize_step(1), None);
    // param_quantize_step valid index
    assert_eq!(lfo.param_quantize_step(0), Some(0.1));

    // 3. Full Waveform & Phase Wrapping Coverage
    // We need to ensure phase goes through [0, 0.25), [0.25, 0.75), [0.75, 1.0) and wraps.
    // Existing test_lfo_process only goes up to ~0.29 phase.
    // Let's use a high frequency to cycle multiple times in one block.
    // Sample rate = 100.0, Freq = 10.0 => Period = 10 samples.
    // Block size = 30 => 3 full cycles.
    let sample_rate = 100.0;
    let block_size = 30;
    lfo.set_param(0, 10.0); // 10 Hz
    lfo.process_block(block_size, sample_rate);

    // Verify we have samples in all triangle regions
    let tri_out = lfo.get_output_buffer(1).unwrap();

    // We can't see phase directly, but we can infer from output values?
    // Tri:
    // 0.00-0.25 -> 0 to 5
    // 0.25-0.75 -> 5 to -5
    // 0.75-1.00 -> -5 to 0
    //
    // Just running the code is enough for coverage, but let's assert we generated valid signals
    // to ensure the logic actually ran.
    let mut max_val = -10.0;
    let mut min_val = 10.0;
    for &x in tri_out.iter() {
        if x > max_val {
            max_val = x;
        }
        if x < min_val {
            min_val = x;
        }
    }
    assert!(max_val > 4.0, "Triangle should reach near 5.0");
    assert!(min_val < -4.0, "Triangle should reach near -5.0");

    // 4. FM Input Coverage
    // Default FM input is 0. We need non-zero to cover 2.0_f32.powf(fm) where fm != 0.
    // Reset LFO for clean slate
    let mut lfo_fm = LFO::new();
    let block_size_fm = 1;
    let sample_rate_fm = 100.0;
    lfo_fm.set_param(0, 1.0); // Base 1 Hz

    // Set FM input to 1.0 (1 octave up => 2 Hz)
    // We need to access the input buffer.
    // process_block resizes buffers first.
    // So we call process_block once to init buffers, then write to FM, then process again.
    lfo_fm.process_block(block_size_fm, sample_rate_fm);

    {
        let fm_in = lfo_fm.get_input_buffer(0).unwrap();
        fm_in[0] = 1.0;
    }

    // Process 1 sample.
    // Base freq = 1.0. FM = 1.0. Effective freq = 1.0 * 2^1 = 2.0 Hz.
    // dt = 0.01s.
    // dPhase = 2.0 * 0.01 = 0.02.
    // Initial phase (after first process_block) would be 1.0 * 0.01 = 0.01.
    // New phase should be 0.01 + 0.02 = 0.03.
    // Let's just check that it runs without error and produces output.
    lfo_fm.process_block(block_size_fm, sample_rate_fm);
    let sine_out = lfo_fm.get_output_buffer(0).unwrap();
    assert!(sine_out[0] > 0.0);
}
