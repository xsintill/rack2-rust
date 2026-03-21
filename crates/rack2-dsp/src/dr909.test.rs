use super::*;

#[test]
fn test_dr909_basics() {
    let dr = Dr909::new();
    assert_eq!(dr.name(), "DR909");
    assert_eq!(dr.hp(), 48);
    assert_eq!(dr.num_inputs(), 10); // 9 voices + 1 accent
    assert_eq!(dr.num_outputs(), 10); // 1 mix + 9 voices
    assert_eq!(dr.num_params(), 10);
}

#[test]
fn test_dr909_params() {
    let mut dr = Dr909::default();

    // Check param names
    assert_eq!(dr.param_name(0), "Mix Level");
    assert_eq!(dr.param_name(2), "Kick Tone");
    assert_eq!(dr.param_name(9), "Hi-Hats Tone");
    assert_eq!(dr.param_name(10), "10");

    // Check defaults
    assert_eq!(dr.get_param(0), 0.8);
    assert_eq!(dr.get_param(2), 60.0);

    // Set params
    dr.set_param(0, 0.5);
    assert_eq!(dr.get_param(0), 0.5);
    dr.set_param(2, 80.0);
    assert_eq!(dr.get_param(2), 80.0);
}

#[test]
fn test_dr909_buffers() {
    let mut dr = Dr909::new();

    // Inputs: 0-8 voices, 9 accent
    for i in 0..9 {
        assert!(dr.get_input_buffer(i).is_some(), "Input {} should exist", i);
    }
    assert!(dr.get_input_buffer(9).is_some(), "Accent input should exist");
    assert!(dr.get_input_buffer(10).is_none());

    // Outputs: 0 mix, 1-9 voices
    assert!(dr.get_output_buffer(0).is_some(), "Mix output should exist");
    for i in 1..10 {
        assert!(dr.get_output_buffer(i).is_some(), "Voice output {} should exist", i);
    }
    assert!(dr.get_output_buffer(10).is_none());
}

#[test]
fn test_dr909_process() {
    let mut dr = Dr909::new();
    let block_size = 16;
    let sample_rate = 44100.0;

    // Trigger Kick (Input 0)
    {
        let input = dr.get_input_buffer(0).unwrap();
        // input.resize(block_size, 0.0); // Cannot resize slice, default is 64 which is enough
        input[0] = 10.0; // Trigger pulse
    }

    dr.process_block(block_size, sample_rate);

    // Check Kick Output (Output 1)
    let kick_out = dr.get_output_buffer(1).unwrap();
    assert_eq!(kick_out.len(), block_size);

    // Should have some signal
    let mut signal_present = false;
    for &x in kick_out.iter() {
        if x.abs() > 0.001 {
            signal_present = true;
            break;
        }
    }
    assert!(signal_present, "Kick should produce sound after trigger");

    // Check Mix Output (Output 0)
    let mix_out = dr.get_output_buffer(0).unwrap();
    // Mix should contain kick
    let mut mix_present = false;
    for &x in mix_out.iter() {
        if x.abs() > 0.001 {
            mix_present = true;
            break;
        }
    }
    assert!(mix_present, "Mix should contain kick signal");
}

#[test]
fn test_dr909_process_all_voices() {
    let mut dr = Dr909::new();
    let block_size = 2048; // Need enough samples for Clap burst to start
    let sample_rate = 44100.0;

    // Trigger all voices
    for i in 0..9 {
        let input = dr.get_input_buffer(i).unwrap();
        // input.resize(block_size, 0.0);
        input[0] = 10.0;
    }

    dr.process_block(block_size, sample_rate);

    // Check all voice outputs
    let mut failures = Vec::new();
    for i in 1..10 {
        // if i == 2 { continue; } // Check all now
        let out = dr.get_output_buffer(i).unwrap();
        let mut max_val = 0.0f32;
        let mut signal_present = false;
        for &x in out.iter() {
            if x.abs() > max_val {
                max_val = x.abs();
            }
            if x.abs() > 1e-9 {
                signal_present = true;
                break;
            }
        }
        if !signal_present {
            failures.push(format!("Voice {} silent (max {})", i, max_val));
        }
    }

    if !failures.is_empty() {
        panic!("Voice failures: {:?}", failures);
    }
}

#[test]
fn test_dr909_coverage_completion() {
    let mut dr = Dr909::default();

    // 1. Param Ranges
    assert_eq!(dr.param_range(0), 0.0..=1.0); // Mix Level
    assert_eq!(dr.param_range(9), 5000.0..=12000.0); // Hats Tone
    assert_eq!(dr.param_range(99), 0.0..=1.0); // Default

    // 2. Param Names
    assert_eq!(dr.param_name(1), "Accent Sensitivity");
    assert_eq!(dr.param_name(3), "Kick Decay");
    assert_eq!(dr.param_name(4), "Snare Decay");
    assert_eq!(dr.param_name(5), "Hi-Hats Decay");
    assert_eq!(dr.param_name(6), "Clap Decay");
    assert_eq!(dr.param_name(7), "Cymbal Decay");
    assert_eq!(dr.param_name(8), "Tom Decay");
    assert_eq!(dr.param_name(99), "99");

    // 3. Get/Set Param Edge Cases
    dr.set_param(99, 123.0); // Should be ignored
    assert_eq!(dr.get_param(99), 0.0); // Should return 0.0

    // 4. Buffer Resizing
    // Initial size 64. Process with 128.
    dr.process_block(128, 44100.0);
    assert_eq!(dr.get_input_buffer(0).unwrap().len(), 128);
    assert_eq!(dr.get_output_buffer(0).unwrap().len(), 128);
    assert_eq!(dr.get_output_buffer(1).unwrap().len(), 128);

    // 5. Accent Logic
    // Trigger Kick with Accent
    // Reset
    let mut dr = Dr909::new();
    let block_size = 64;
    {
        let trig = dr.get_input_buffer(0).unwrap();
        trig[0] = 10.0;
        let accent = dr.get_input_buffer(9).unwrap();
        // Fill accent buffer to ensure it covers the attack
        for x in accent.iter_mut() {
            *x = 10.0;
        }
    }
    dr.set_param(1, 1.0); // Max sensitivity
    dr.process_block(block_size, 44100.0);

    // Capture output
    let out_accent = dr.get_output_buffer(1).unwrap().to_vec();
    let max_accent = out_accent.iter().map(|x| x.abs()).fold(0.0f32, f32::max);

    // Trigger Kick without Accent
    let mut dr_no_acc = Dr909::new();
    {
        let trig = dr_no_acc.get_input_buffer(0).unwrap();
        trig[0] = 10.0;
        let accent = dr_no_acc.get_input_buffer(9).unwrap();
        accent[0] = 0.0; // No accent
    }
    dr_no_acc.set_param(1, 1.0);
    dr_no_acc.process_block(block_size, 44100.0);

    let out_no_acc = dr_no_acc.get_output_buffer(1).unwrap().to_vec();
    let max_no_acc = out_no_acc.iter().map(|x| x.abs()).fold(0.0f32, f32::max);

    assert!(
        max_accent > max_no_acc * 1.1,
        "Accent should increase volume. Acc: {}, NoAcc: {}",
        max_accent,
        max_no_acc
    );

    // 7. Full Param Coverage
    for p in 0..=12 {
        let _ = dr.param_name(p);
        let range = dr.param_range(p);
        let _val = dr.get_param(p);
        dr.set_param(p, *range.end());
        dr.set_param(p, *range.start());
        // Restore original value if needed, but for coverage it doesn't matter much
        // except for decays which we handle below.
    }

    // 6. Envelope Finishing (Long run with short decays)
    let mut dr_long = Dr909::new();
    // Set all decays to very small values (bypassing range checks if any)
    dr_long.set_param(3, 0.001); // Kick
    dr_long.set_param(4, 0.001); // Snare
    dr_long.set_param(5, 0.001); // Hats
    dr_long.set_param(6, 0.001); // Clap
    dr_long.set_param(7, 0.001); // Cymbal
    dr_long.set_param(8, 0.001); // Tom

    for i in 0..9 {
        dr_long.get_input_buffer(i).unwrap()[0] = 10.0;
    }
    // Run with very low sample rate to advance time quickly
    // Sample rate 1.0 Hz -> dt = 1.0s
    dr_long.process_block(64, 1.0);
}
