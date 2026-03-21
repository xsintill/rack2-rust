use super::*;

#[test]
fn test_distortion_basics() {
    let dist = Distortion::new();
    assert_eq!(dist.name(), "Distortion");
    assert_eq!(dist.hp(), 14);
    assert_eq!(dist.num_inputs(), 1);
    assert_eq!(dist.num_outputs(), 1);
    assert_eq!(dist.num_params(), 3);
}

#[test]
fn test_distortion_params() {
    let mut dist = Distortion::default();

    // Check param names
    assert_eq!(dist.param_name(0), "Drive");
    assert_eq!(dist.param_name(1), "Mix");
    assert_eq!(dist.param_name(2), "Level");
    assert_eq!(dist.param_name(3), "3");

    // Check default values
    assert_eq!(dist.get_param(0), 1.0); // Drive
    assert_eq!(dist.get_param(1), 1.0); // Mix
    assert_eq!(dist.get_param(2), 1.0); // Level
    assert_eq!(dist.get_param(3), 0.0);

    // Set params
    dist.set_param(0, 5.0);
    assert_eq!(dist.get_param(0), 5.0);
    dist.set_param(1, 0.5);
    assert_eq!(dist.get_param(1), 0.5);
    dist.set_param(2, 0.8);
    assert_eq!(dist.get_param(2), 0.8);
    dist.set_param(3, 100.0); // Should do nothing
}

#[test]
fn test_distortion_buffers() {
    let mut dist = Distortion::new();
    assert!(dist.get_input_buffer(0).is_some());
    assert!(dist.get_input_buffer(1).is_none());
    assert!(dist.get_output_buffer(0).is_some());
    assert!(dist.get_output_buffer(1).is_none());
}

#[test]
fn test_distortion_process() {
    let mut dist = Distortion::new();
    let block_size = 4;
    let sample_rate = 44100.0;

    // Set params: Drive=1, Mix=1 (fully wet), Level=1
    dist.set_param(0, 1.0);
    dist.set_param(1, 1.0);
    dist.set_param(2, 1.0);

    {
        let input = dist.get_input_buffer(0).unwrap();
        // Use loop to avoid resize() error if any
        for item in input.iter_mut().take(block_size) {
            *item = 0.5;
        }
    }

    dist.process_block(block_size, sample_rate);

    let output = dist.get_output_buffer(0).unwrap();
    // tanh(0.5 * 1.0) approx 0.462
    let expected = (0.5f32).tanh();
    assert!((output[0] - expected).abs() < 1e-4);

    // Test Mix = 0 (Dry)
    dist.set_param(1, 0.0);
    dist.process_block(block_size, sample_rate);
    let output = dist.get_output_buffer(0).unwrap();
    assert_eq!(output[0], 0.5);

    // Test Level = 0.5
    dist.set_param(1, 0.0); // Dry
    dist.set_param(2, 0.5); // Level
    dist.process_block(block_size, sample_rate);
    let output = dist.get_output_buffer(0).unwrap();
    assert_eq!(output[0], 0.25);
}

#[test]
fn test_distortion_coverage_completion() {
    let mut dist = Distortion::default(); // Covers Default impl

    // 1. Param Ranges
    assert_eq!(dist.param_range(0), 0.0..=20.0);
    assert_eq!(dist.param_range(1), 0.0..=1.0);
    assert_eq!(dist.param_range(2), 0.0..=2.0);
    assert_eq!(dist.param_range(99), 0.0..=1.0); // Default case

    // 2. Param Name default case
    assert_eq!(dist.param_name(99), "99");

    // 3. Get/Set Param default cases
    dist.set_param(99, 123.0); // Should be ignored
    assert_eq!(dist.get_param(99), 0.0); // Should return 0.0

    // 4. Buffer resizing (Process block with different size)
    // Initial size is 64 (from new()). Process with 128.
    dist.process_block(128, 44100.0);
    assert_eq!(dist.get_input_buffer(0).unwrap().len(), 128);
    assert_eq!(dist.get_output_buffer(0).unwrap().len(), 128);
}
