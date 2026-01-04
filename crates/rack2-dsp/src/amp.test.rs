use super::*;
use rack2_plugin_api::Module;

#[test]
fn test_gain_module() {
    let mut gain = Gain::new(0.5);
    assert_eq!(gain.name(), "Gain");
    assert_eq!(gain.hp(), 14);
    assert_eq!(gain.num_inputs(), 1);
    assert_eq!(gain.num_outputs(), 1);
    assert_eq!(gain.num_params(), 1);

    // Test params
    assert_eq!(gain.param_name(0), "Level");
    assert_eq!(gain.param_name(1), "1");

    gain.set_param(0, 0.8);
    assert_eq!(gain.get_param(0), 0.8);
    assert_eq!(gain.get_param(1), 0.0);

    // Test buffers
    assert!(gain.get_input_buffer(0).is_some());
    assert!(gain.get_input_buffer(1).is_none());
    assert!(gain.get_output_buffer(0).is_some());
    assert!(gain.get_output_buffer(1).is_none());

    // Test processing
    let block_size = 4;
    let sample_rate = 44100.0;

    {
        let input = gain.get_input_buffer(0).unwrap();
        // Default size is 64, so we can just write to it
        input[0] = 1.0;
        input[1] = 0.5;
        input[2] = -0.5;
        input[3] = 0.0;
    }

    gain.process_block(block_size, sample_rate);

    let output = gain.get_output_buffer(0).unwrap();
    assert_eq!(output[0], 0.8); // 1.0 * 0.8
    assert_eq!(output[1], 0.4); // 0.5 * 0.8
    assert_eq!(output[2], -0.4); // -0.5 * 0.8
    assert_eq!(output[3], 0.0);
}

#[test]
fn test_vca_module() {
    let mut vca = VCA::default();
    assert_eq!(vca.name(), "VCA");
    assert_eq!(vca.hp(), 14);
    assert_eq!(vca.num_inputs(), 2);
    assert_eq!(vca.num_outputs(), 1);
    assert_eq!(vca.num_params(), 1);

    // Test params
    assert_eq!(vca.param_name(0), "Level");

    vca.set_param(0, 1.0);
    assert_eq!(vca.get_param(0), 1.0);

    // Test buffers
    assert!(vca.get_input_buffer(0).is_some());
    assert!(vca.get_input_buffer(1).is_some()); // CV
    assert!(vca.get_input_buffer(2).is_none());
    assert!(vca.get_output_buffer(0).is_some());
    assert!(vca.get_output_buffer(1).is_none());

    // Test processing
    let block_size = 4;
    let sample_rate = 44100.0;

    {
        let input = vca.get_input_buffer(0).unwrap();
        for i in 0..block_size {
            input[i] = 1.0;
        }
    }
    {
        let cv = vca.get_input_buffer(1).unwrap();
        cv[0] = 10.0; // 10V -> 1.0 gain
        cv[1] = 5.0; // 5V -> 0.5 gain
        cv[2] = 0.0; // 0V -> 0.0 gain
        cv[3] = -5.0; // -5V -> -0.5 gain (inverted)
    }

    vca.process_block(block_size, sample_rate);

    let output = vca.get_output_buffer(0).unwrap();
    assert_eq!(output[0], 1.0);
    assert_eq!(output[1], 0.5);
    assert_eq!(output[2], 0.0);
    assert_eq!(output[3], -0.5);
}
