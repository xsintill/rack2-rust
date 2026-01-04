use super::*;
use rack2_plugin_api::Module;

#[test]
fn test_vcf_quantization() {
    let vcf = VCF::new();
    // Param 0 is Frequency
    assert_eq!(vcf.param_quantize_step(0), Some(1.0));
    // Param 1 is Resonance
    assert_eq!(vcf.param_quantize_step(1), None);
}
