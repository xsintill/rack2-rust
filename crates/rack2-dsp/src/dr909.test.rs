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
