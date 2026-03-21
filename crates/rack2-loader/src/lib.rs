use rack2_core::patch::Patch;
use rack2_dsp::{
    amp::{Gain, VCA},
    distortion::Distortion,
    dr909::Dr909,
    env::ADSR,
    filter::VCF,
    lfo::LFO,
    midi::MidiInput,
    mixer::Mixer,
    osc::SineOsc,
    output::AudioOutput,
    seq::Sequencer,
};
use rack2_engine::Engine;
use rack2_plugin_api::Module;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

pub fn create_module(kind: &str) -> Option<Box<dyn Module + Send>> {
    match kind {
        "SineOsc" => Some(Box::new(SineOsc::new(440.0))),
        "Gain" => Some(Box::new(Gain::new(1.0))),
        "VCF" => Some(Box::new(VCF::new())),
        "ADSR" => Some(Box::new(ADSR::new())),
        "VCA" => Some(Box::new(VCA::new())),
        "LFO" => Some(Box::new(LFO::new())),
        "Sequencer" => Some(Box::new(Sequencer::new())),
        "MidiInput" => Some(Box::new(MidiInput::new())),
        "AudioOutput" => Some(Box::new(AudioOutput::new())),
        "Distortion" => Some(Box::new(Distortion::new())),
        "DR909" => Some(Box::new(Dr909::new())),
        "Mixer" => Some(Box::new(Mixer::new())),
        _ => None,
    }
}

pub fn load_from_json_offset(
    json: &str,
    engine: &mut Engine,
    row_offset: usize,
    hp_offset: usize,
) -> Result<(), String> {
    let patch: Patch = serde_json::from_str(json).map_err(|e| e.to_string())?;

    let mut id_map: HashMap<u32, usize> = HashMap::new();

    for mod_def in &patch.modules {
        let mut module = create_module(&mod_def.kind)
            .ok_or_else(|| format!("Unknown module type: {}", mod_def.kind))?;

        // Apply parameters
        for (name, val) in &mod_def.params {
            for i in 0..module.num_params() {
                if module.param_name(i) == *name {
                    module.set_param(i, *val);
                    break;
                }
            }
        }

        let engine_id = engine.register_module(module);
        id_map.insert(mod_def.id, engine_id);

        // Set position from patch with offset
        engine.set_module_position(
            engine_id,
            mod_def.row + row_offset,
            mod_def.position + hp_offset,
            false, // don't smart rearrange when loading a patch
        );

        if mod_def.bypassed {
            engine.set_bypassed(engine_id, true);
        }

        if mod_def.kind == "AudioOutput" {
            // Note: Importing audio output might override existing one if logic elsewhere enforces single output
            // For now we just set it, effectively "stealing" the output focus if one existed.
            // Or maybe we shouldn't? Usually you only want one main output.
            // But let's leave as is for flexibility.
            engine.set_audio_output_module(engine_id);
        }
    }

    for cable in &patch.cables {
        let src_idx = id_map.get(&cable.from_module).ok_or("Cable source module not found")?;
        let dst_idx = id_map.get(&cable.to_module).ok_or("Cable dest module not found")?;
        engine.add_cable(
            *src_idx as u32,
            cable.from_port,
            *dst_idx as u32,
            cable.to_port,
            cable.color.clone(),
        );
    }

    Ok(())
}

#[cfg(test)]
#[path = "lib.test.rs"]
mod tests;

pub fn load_from_json(json: &str, engine: &mut Engine) -> Result<(), String> {
    load_from_json_offset(json, engine, 0, 0)
}

pub fn load_from_file<P: AsRef<Path>>(path: P, engine: &mut Engine) -> Result<(), String> {
    let content = fs::read_to_string(path).map_err(|e| e.to_string())?;
    load_from_json(&content, engine)
}

pub fn load_default_patch(engine: &mut Engine) -> Result<(), String> {
    // 1. Create Sine Oscillator
    let osc = SineOsc::new(440.0);
    let osc_id = engine.register_module(Box::new(osc));

    // 2. Create Gain
    let gain = Gain::new(0.5);
    let gain_id = engine.register_module(Box::new(gain));

    // 3. Create AudioOutput
    let output = AudioOutput::new();
    let out_id = engine.register_module(Box::new(output));
    engine.set_audio_output_module(out_id);

    // 4. Connect Sine Output 0 -> Gain Input 0
    engine.add_cable(osc_id as u32, 0, gain_id as u32, 0, "#f3374b".to_string());

    // 5. Connect Gain Output 0 -> AudioOutput Input 0
    engine.add_cable(gain_id as u32, 0, out_id as u32, 0, "#f3374b".to_string());

    Ok(())
}
