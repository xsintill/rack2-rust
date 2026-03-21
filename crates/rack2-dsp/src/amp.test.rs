use super::*;
use rack2_plugin_api::Module;

// --- Builder for Gain ---
struct GainBuilder {
    gain: Gain,
}

impl GainBuilder {
    fn new(level: f32) -> Self {
        Self { gain: Gain::new(level) }
    }

    fn with_input(mut self, samples: &[f32]) -> Self {
        let input = self.gain.get_input_buffer(0).unwrap();
        // Resize if needed or just copy
        // In test context, we might want to ensure size matches existing buffer or test resizing
        // But here we just copy what we can fit or resize?
        // Let's assume we want to fill the first N samples
        for (i, &s) in samples.iter().enumerate() {
            if i < input.len() {
                input[i] = s;
            }
        }
        self
    }

    fn with_param(mut self, param: usize, value: f32) -> Self {
        self.gain.set_param(param, value);
        self
    }

    fn build(self) -> Gain {
        self.gain
    }
}

// --- Builder for VCA ---
struct VCABuilder {
    vca: VCA,
}

impl VCABuilder {
    fn new() -> Self {
        Self { vca: VCA::default() }
    }

    fn with_audio(mut self, samples: &[f32]) -> Self {
        let input = self.vca.get_input_buffer(0).unwrap();
        for (i, &s) in samples.iter().enumerate() {
            if i < input.len() {
                input[i] = s;
            }
        }
        self
    }

    fn with_cv(mut self, samples: &[f32]) -> Self {
        let cv = self.vca.get_input_buffer(1).unwrap();
        for (i, &s) in samples.iter().enumerate() {
            if i < cv.len() {
                cv[i] = s;
            }
        }
        self
    }

    fn with_level(mut self, level: f32) -> Self {
        self.vca.set_param(0, level);
        self
    }

    fn with_param(mut self, param: usize, value: f32) -> Self {
        self.vca.set_param(param, value);
        self
    }

    fn build(self) -> VCA {
        self.vca
    }
}

#[test]
fn test_gain_coverage_completion() {
    let mut gain = GainBuilder::new(0.5)
        .with_param(1, 100.0) // Invalid param index coverage
        .with_input(&[1.0, 0.5])
        .build();

    // Resize coverage: process with larger block size
    gain.process_block(128, 44100.0);
    assert_eq!(gain.get_input_buffer(0).unwrap().len(), 128);
    assert_eq!(gain.get_output_buffer(0).unwrap().len(), 128);

    // Param name default case
    assert_eq!(gain.param_name(99), "99");

    // Get param default case
    assert_eq!(gain.get_param(99), 0.0);

    // Get output buffer invalid port
    assert!(gain.get_output_buffer(99).is_none());
}

#[test]
fn test_vca_coverage_completion() {
    let mut vca = VCABuilder::new()
        .with_level(0.8)
        .with_param(1, 100.0) // Invalid param
        .with_audio(&[1.0; 64])
        .with_cv(&[5.0; 64])
        .build();

    // Resize coverage
    vca.process_block(128, 44100.0);
    assert_eq!(vca.get_input_buffer(0).unwrap().len(), 128);
    assert_eq!(vca.get_input_buffer(1).unwrap().len(), 128);
    assert_eq!(vca.get_output_buffer(0).unwrap().len(), 128);

    // Param name default
    assert_eq!(vca.param_name(99), "99");

    // Get param default
    assert_eq!(vca.get_param(99), 0.0);

    // Get input buffer invalid
    assert!(vca.get_input_buffer(99).is_none());

    // Get output buffer invalid
    assert!(vca.get_output_buffer(99).is_none());

    // Set param invalid
    vca.set_param(99, 1.0); // Should do nothing
}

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
        for item in input.iter_mut().take(block_size) {
            *item = 1.0;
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
