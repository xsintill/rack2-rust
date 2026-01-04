use super::*;
use rack2_plugin_api::Module;

#[test]
fn test_lfo_quantization() {
    let lfo = LFO::new();
    // Param 0 is Frequency
    assert_eq!(lfo.param_quantize_step(0), Some(0.1));
    // Param 1 is out of range (LFO has 1 param)
    assert_eq!(lfo.param_quantize_step(1), None);
}
