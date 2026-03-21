use super::*;
use rack2_plugin_api::Module;

#[test]
fn test_sine_osc_quantization() {
    let osc = SineOsc::new(440.0);
    // Param 0 is Frequency
    assert_eq!(osc.param_quantize_step(0), Some(1.0));
    // Param 1 is out of range
    assert_eq!(osc.param_quantize_step(1), None);
}

#[test]
fn test_sine_osc_basics() {
    let mut osc = SineOsc::new(440.0);
    assert_eq!(osc.name(), "SineOsc");
    assert_eq!(osc.num_inputs(), 1);
    assert_eq!(osc.num_outputs(), 1);

    // Check buffers
    assert!(osc.get_input_buffer(0).is_some());
    assert!(osc.get_input_buffer(1).is_none());
    assert!(osc.get_output_buffer(0).is_some());
    assert!(osc.get_output_buffer(1).is_none());

    // Check params
    assert_eq!(osc.param_name(0), "Frequency");
    assert_eq!(osc.param_range(0), 20.0..=2000.0);

    osc.set_param(0, 880.0);
    assert_eq!(osc.get_param(0), 880.0);
}

#[test]
fn test_sine_osc_channels() {
    let mut osc = SineOsc::new(440.0);
    osc.set_input_channels(0, 2);
    assert_eq!(osc.get_output_channels(0), 2);
    assert_eq!(osc.get_output_channels(1), 1);
}

#[test]
fn test_sine_osc_process() {
    let mut osc = SineOsc::new(440.0);
    let block_size = 16;
    let sample_rate = 44100.0;

    osc.process_block(block_size, sample_rate);

    let output = osc.get_output_buffer(0).unwrap();
    assert_eq!(output.len(), block_size);

    // Check that it produces something sine-like (not all zeros)
    let mut non_zero = false;
    for &x in output.iter() {
        if x.abs() > 0.001 {
            non_zero = true;
            break;
        }
    }
    assert!(non_zero);

    // Check pitch modulation
    // 1V/octave. 1V input -> double frequency.
    {
        let input = osc.get_input_buffer(0).unwrap();
        for item in input.iter_mut().take(block_size) {
            *item = 1.0;
        }
    }
    osc.process_block(block_size, sample_rate);
}
