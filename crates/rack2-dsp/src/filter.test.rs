use super::*;
use rack2_plugin_api::Module;

#[test]
fn test_vcf_basics() {
    let vcf = VCF::new();
    assert_eq!(vcf.name(), "VCF");
    assert_eq!(vcf.num_inputs(), 3);
    assert_eq!(vcf.num_outputs(), 4);
    assert_eq!(vcf.num_params(), 2);
    assert_eq!(vcf.hp(), 20);
}

#[test]
fn test_vcf_params() {
    let mut vcf = VCF::new();

    // Check param names
    assert_eq!(vcf.param_name(0), "Frequency");
    assert_eq!(vcf.param_name(1), "Resonance");

    // Check defaults
    assert_eq!(vcf.get_param(0), 440.0);
    assert_eq!(vcf.get_param(1), 0.0);

    // Set params
    vcf.set_param(0, 1000.0);
    assert_eq!(vcf.get_param(0), 1000.0);
    vcf.set_param(1, 0.5);
    assert_eq!(vcf.get_param(1), 0.5);

    // Ranges
    assert_eq!(vcf.param_range(0), 20.0..=5000.0);
    assert_eq!(vcf.param_range(1), 0.0..=1.0);
}

#[test]
fn test_vcf_buffers() {
    let mut vcf = VCF::new();

    // Inputs: 0=In, 1=FreqCV, 2=ResCV
    for i in 0..3 {
        assert!(vcf.get_input_buffer(i).is_some());
    }
    assert!(vcf.get_input_buffer(3).is_none());

    // Outputs: 0=Low, 1=High, 2=Band, 3=Notch
    for i in 0..4 {
        assert!(vcf.get_output_buffer(i).is_some());
    }
    assert!(vcf.get_output_buffer(4).is_none());
}

#[test]
fn test_vcf_process_lowpass() {
    let mut vcf = VCF::new();
    let block_size = 1024;
    let sample_rate = 44100.0;

    // Set Cutoff low (e.g., 100Hz)
    vcf.set_param(0, 100.0);
    vcf.set_param(1, 0.0); // No res

    // Run once to resize buffers
    vcf.process_block(block_size, sample_rate);

    // Input: DC signal (1.0)
    let input = vcf.get_input_buffer(0).unwrap();
    // input.resize(block_size, 0.0); // Cannot resize slice
    for item in input.iter_mut().take(block_size) {
        *item = 1.0;
    }

    vcf.process_block(block_size, sample_rate);

    // Lowpass output should settle to 1.0 (DC pass)
    let low_out = vcf.get_output_buffer(0).unwrap();
    let last_sample = low_out[block_size - 1];
    assert!((last_sample - 1.0).abs() < 0.1, "Lowpass should pass DC, got {}", last_sample);

    // Highpass output should be 0.0 (DC block)
    let high_out = vcf.get_output_buffer(1).unwrap();
    let last_high = high_out[block_size - 1];
    assert!(last_high.abs() < 0.1, "Highpass should block DC, got {}", last_high);
}

#[test]
fn test_vcf_quantization() {
    let vcf = VCF::new();
    // Param 0 is Frequency
    assert_eq!(vcf.param_quantize_step(0), Some(1.0));
    // Param 1 is Resonance
    assert_eq!(vcf.param_quantize_step(1), None);
}

#[test]
fn test_vcf_coverage_completion() {
    let mut vcf = VCF::default(); // Covers Default impl

    // 1. Invalid Param Access
    vcf.set_param(99, 1.0); // Should be ignored
    assert_eq!(vcf.get_param(99), 0.0); // Should return default 0.0

    // 2. Invalid Param Name
    assert_eq!(vcf.param_name(99), "99");

    // 3. Param Range & Quantize Step for other params
    assert_eq!(vcf.param_range(99), 0.0..=1.0);
    assert_eq!(vcf.param_quantize_step(99), None);

    // 4. Buffer Resizing Logic - Verify all buffers are resized
    vcf.process_block(128, 44100.0);
    assert_eq!(vcf.get_input_buffer(0).unwrap().len(), 128); // Input
    assert_eq!(vcf.get_input_buffer(1).unwrap().len(), 128); // Freq CV
    assert_eq!(vcf.get_input_buffer(2).unwrap().len(), 128); // Res CV

    assert_eq!(vcf.get_output_buffer(0).unwrap().len(), 128); // Low
    assert_eq!(vcf.get_output_buffer(1).unwrap().len(), 128); // High
    assert_eq!(vcf.get_output_buffer(2).unwrap().len(), 128); // Band
    assert_eq!(vcf.get_output_buffer(3).unwrap().len(), 128); // Notch
}
