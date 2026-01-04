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
