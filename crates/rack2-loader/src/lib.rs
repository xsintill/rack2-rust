use rack2_dsp::{amp::Gain, osc::SineOsc};
use rack2_engine::Engine;

pub fn load_patch_into_engine(engine: &mut Engine) -> Result<(), String> {
    // 1. Create Sine Oscillator (Module 0)
    let osc = SineOsc::new(440.0);
    engine.register_module(Box::new(osc));

    // 2. Create Gain (Module 1)
    let gain = Gain::new(0.5);
    engine.register_module(Box::new(gain));

    // 3. Connect Sine Output 0 -> Gain Input 0
    // Assuming Module IDs correspond to registration order (0, 1)
    engine.add_cable(0, 0, 1, 0);

    Ok(())
}
