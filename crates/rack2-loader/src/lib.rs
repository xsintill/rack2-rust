use rack2_dsp::osc::SineOsc;
use rack2_engine::Engine;
use rack2_plugin_api::Module;

pub fn load_patch_into_engine(engine: &mut Engine) -> Result<(), String> {
    // Placeholder: register a simple sine oscillator module
    let osc = SineOsc::new(440.0);
    engine.register_module(Box::new(osc) as Box<dyn Module>);
    Ok(())
}
