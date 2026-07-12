use super::*;
use rack2_plugin_api::Module;

#[test]
fn test_audio_output_basics() {
    let module = AudioOutput::new();
    assert_eq!(module.name(), "AudioOutput");
    assert_eq!(module.num_inputs(), 2);
    assert_eq!(module.num_outputs(), 0);
    assert_eq!(module.num_params(), 0);
    assert_eq!(module.hp(), 10);

    // Default
    let default_module = AudioOutput::default();
    assert_eq!(default_module.name(), "AudioOutput");
}

#[test]
fn test_audio_output_names() {
    let module = AudioOutput::new();
    assert_eq!(module.input_name(0), "Left Input");
    assert_eq!(module.input_name(1), "Right Input");
    assert_eq!(module.input_name(2), "Input 3");

    assert_eq!(module.short_input_name(0), "L");
    assert_eq!(module.short_input_name(1), "R");
    assert_eq!(module.short_input_name(2), "2");
}

#[test]
fn test_audio_output_buffers() {
    let mut module = AudioOutput::new();

    assert!(module.get_input_buffer(0).is_some());
    assert!(module.get_input_buffer(1).is_some());
    assert!(module.get_input_buffer(2).is_none());

    assert!(module.get_output_buffer(0).is_none());
}

#[test]
fn test_audio_output_params() {
    let mut module = AudioOutput::new();

    assert_eq!(module.get_param(0), 0.0);
    module.set_param(0, 1.0); // Should do nothing
    assert_eq!(module.get_param(0), 0.0);
}

#[test]
fn test_audio_output_process() {
    let mut module = AudioOutput::new();
    let block_size = 128;
    let sample_rate = 44100.0;

    module.process_block(block_size, sample_rate);

    let input_l = module.get_input_buffer(0).unwrap();
    assert_eq!(input_l.len(), block_size);

    // Check it's writable
    input_l[0] = 1.0;
    assert_eq!(input_l[0], 1.0);

    let input_r = module.get_input_buffer(1).unwrap();
    assert_eq!(input_r.len(), block_size);
    input_r[0] = 0.5;
    assert_eq!(input_r[0], 0.5);
}
