use super::*;

#[test]
fn test_adsr_basics() {
    let adsr = ADSR::new();
    assert_eq!(adsr.name(), "ADSR");
    assert_eq!(adsr.hp(), 15);
    assert_eq!(adsr.num_inputs(), 1); // Gate
    assert_eq!(adsr.num_outputs(), 1);
    assert_eq!(adsr.num_params(), 4);
}

#[test]
fn test_adsr_params() {
    let mut adsr = ADSR::default();

    assert_eq!(adsr.param_name(0), "Attack");
    assert_eq!(adsr.param_name(1), "Decay");
    assert_eq!(adsr.param_name(2), "Sustain");
    assert_eq!(adsr.param_name(3), "Release");

    adsr.set_param(0, 0.5);
    assert_eq!(adsr.get_param(0), 0.5);
    adsr.set_param(1, 0.2);
    assert_eq!(adsr.get_param(1), 0.2);
    adsr.set_param(2, 0.8);
    assert_eq!(adsr.get_param(2), 0.8);
    adsr.set_param(3, 1.0);
    assert_eq!(adsr.get_param(3), 1.0);
}

#[test]
fn test_adsr_process() {
    let mut adsr = ADSR::new();
    let block_size = 1; // Process sample by sample for precise checking
    let sample_rate = 1000.0; // 1ms per sample for easy calc

    // Set params
    // Attack: 10ms
    // Decay: 10ms
    // Sustain: 0.5
    // Release: 10ms
    adsr.set_param(0, 0.01);
    adsr.set_param(1, 0.01);
    adsr.set_param(2, 0.5);
    adsr.set_param(3, 0.01);

    // Initial state: Idle, value 0
    adsr.process_block(block_size, sample_rate);
    assert_eq!(adsr.get_output_buffer(0).unwrap()[0], 0.0);

    // Trigger Gate
    {
        let input = adsr.get_input_buffer(0).unwrap();
        input[0] = 10.0;
    }

    // Process 10ms (10 samples) - Attack phase
    // Should reach 1.0 * 10.0 = 10.0
    for _ in 0..10 {
        adsr.process_block(block_size, sample_rate);
    }

    let val = adsr.get_output_buffer(0).unwrap()[0];
    assert!((val - 10.0).abs() < 0.1, "Expected 10.0, got {}", val);

    // Process 10ms (10 samples) - Decay phase
    // Should drop to Sustain (0.5 * 10.0 = 5.0)
    for _ in 0..10 {
        adsr.process_block(block_size, sample_rate);
    }
    let val = adsr.get_output_buffer(0).unwrap()[0];
    assert!((val - 5.0).abs() < 0.1, "Expected 5.0, got {}", val);

    // Sustain phase
    adsr.process_block(block_size, sample_rate);
    let val = adsr.get_output_buffer(0).unwrap()[0];
    assert!((val - 5.0).abs() < 0.1, "Expected 5.0, got {}", val);

    // Release Gate
    {
        let input = adsr.get_input_buffer(0).unwrap();
        input[0] = 0.0;
    }

    // Process 10ms (10 samples) - Release phase
    // Should drop to 0.0
    for _ in 0..10 {
        adsr.process_block(block_size, sample_rate);
    }
    let val = adsr.get_output_buffer(0).unwrap()[0];
    assert!((val - 0.0).abs() < 0.01, "Expected 0.0, got {}", val);
}
