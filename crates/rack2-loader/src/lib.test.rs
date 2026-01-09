use super::*;
use rack2_core::{graph::Graph, patch::Patch as CorePatch};
use std::fs::File;
use std::io::Write;
// Checking dependencies: serde_json is there. rack2-engine is there.
// We don't have tempfile crate in dependencies listed in Read output of Cargo.toml.
// So I will use std::env::temp_dir or just a local file and ensure cleanup.

struct PatchBuilder {
    modules: Vec<serde_json::Value>,
    cables: Vec<serde_json::Value>,
}

impl PatchBuilder {
    fn new() -> Self {
        Self { modules: vec![], cables: vec![] }
    }

    fn add_module(mut self, id: u32, kind: &str, row: usize, pos: usize) -> Self {
        self.modules.push(serde_json::json!({
            "id": id,
            "kind": kind,
            "row": row,
            "position": pos,
            "params": {},
            "bypassed": false
        }));
        self
    }

    fn with_param(mut self, name: &str, value: f32) -> Self {
        if let Some(last) = self.modules.last_mut() {
            if let Some(params) = last.get_mut("params") {
                if let Some(obj) = params.as_object_mut() {
                    obj.insert(name.to_string(), serde_json::json!(value));
                }
            }
        }
        self
    }

    fn with_bypass(mut self, bypassed: bool) -> Self {
        if let Some(last) = self.modules.last_mut() {
            *last.get_mut("bypassed").unwrap() = serde_json::json!(bypassed);
        }
        self
    }

    fn add_cable(mut self, from_mod: u32, from_port: usize, to_mod: u32, to_port: usize) -> Self {
        self.cables.push(serde_json::json!({
            "from_module": from_mod,
            "from_port": from_port,
            "to_module": to_mod,
            "to_port": to_port,
            "color": [0.8, 0.8, 0.8, 1.0]
        }));
        self
    }

    fn build(self) -> String {
        serde_json::json!({
            "modules": self.modules,
            "cables": self.cables
        })
        .to_string()
    }
}

#[test]
fn test_create_module() {
    let types = [
        "SineOsc",
        "Gain",
        "VCF",
        "ADSR",
        "VCA",
        "LFO",
        "Sequencer",
        "MidiInput",
        "AudioOutput",
        "Distortion",
        "DR909",
    ];

    for kind in &types {
        assert!(create_module(kind).is_some(), "Failed to create {}", kind);
    }

    assert!(create_module("UnknownType").is_none());
}

#[test]
fn test_load_from_json_offset_success() {
    let mut engine = Engine::new(Graph::default(), CorePatch::default());

    let json = PatchBuilder::new()
        .add_module(1, "SineOsc", 0, 10)
        .add_module(2, "Gain", 0, 30)
        .with_param("Level", 0.75)
        .with_bypass(true)
        .add_cable(1, 0, 2, 0)
        .build();

    let result = load_from_json_offset(&json, &mut engine, 1, 5);
    assert!(result.is_ok());

    assert_eq!(engine.modules().len(), 2);

    // Check positions with offset
    // Module 1: row 0+1=1, pos 10+5=15
    // Module 2: row 0+1=1, pos 30+5=35
    assert_eq!(engine.module_positions[0], (1, 15));
    assert_eq!(engine.module_positions[1], (1, 35));

    // Check bypass
    assert!(!engine.module_bypassed[0]);
    assert!(engine.module_bypassed[1]);

    // Check param
    assert_eq!(engine.modules()[1].get_param(0), 0.75);

    // Check cables
    let cables = engine.cables();
    assert_eq!(cables.len(), 1);
    assert_eq!(cables[0].from_module, 0);
    assert_eq!(cables[0].to_module, 1);
}

#[test]
fn test_load_from_json_audio_output() {
    let mut engine = Engine::new(Graph::default(), CorePatch::default());

    // Verify processing produces silence initially (no modules, no output set)
    let out = engine.process_block();
    assert!(out.iter().all(|&x| x == 0.0));

    // Create a patch: SineOsc -> AudioOutput
    // SineOsc (id 1) -> Output (id 2)
    let json = PatchBuilder::new()
        .add_module(1, "SineOsc", 0, 0)
        .add_module(2, "AudioOutput", 0, 10)
        .add_cable(1, 0, 2, 0)
        .build();

    load_from_json(&json, &mut engine).unwrap();

    // Now process. SineOsc generates sine wave.
    // If AudioOutput is set correctly, we should see non-zero output.
    // We need to run enough blocks or check first block.
    // SineOsc starts at phase 0, sin(0)=0. Next sample will be non-zero.
    // process_block processes 64 samples.

    // Run a few blocks to ensure propagation (Cables -> Modules -> Output)
    engine.process_block(); // Block 1: Gen -> Output (0)
    let out = engine.process_block(); // Block 2: Cable transfers -> Gen -> Output (Signal)

    // Check if we have any non-zero value.
    // Note: SineOsc might start with 0, but 64 samples should have variation.
    let has_signal = out.iter().any(|&x| x.abs() > 0.0001);
    assert!(has_signal, "Audio output should produce signal");
}

#[test]
fn test_load_errors() {
    let mut engine = Engine::new(Graph::default(), CorePatch::default());

    // Invalid JSON
    assert!(load_from_json("{ invalid json }", &mut engine).is_err());

    // Unknown module type
    let json_unknown = PatchBuilder::new().add_module(1, "FluxCapacitor", 0, 0).build();
    let err = load_from_json(&json_unknown, &mut engine);
    assert!(err.is_err());
    assert!(err.unwrap_err().contains("Unknown module type"));

    // Cable source missing
    let json_missing_src =
        PatchBuilder::new().add_module(2, "Gain", 0, 0).add_cable(1, 0, 2, 0).build();
    let err = load_from_json(&json_missing_src, &mut engine);
    assert!(err.is_err());
    assert_eq!(err.unwrap_err(), "Cable source module not found");

    // Cable dest missing
    let json_missing_dst =
        PatchBuilder::new().add_module(1, "SineOsc", 0, 0).add_cable(1, 0, 2, 0).build();
    let err = load_from_json(&json_missing_dst, &mut engine);
    assert!(err.is_err());
    assert_eq!(err.unwrap_err(), "Cable dest module not found");
}

#[test]
fn test_load_from_file() {
    let mut engine = Engine::new(Graph::default(), CorePatch::default());
    let json = PatchBuilder::new().add_module(1, "Gain", 0, 0).build();

    let file_path = "test_patch.json";

    // Write file
    {
        let mut file = File::create(file_path).unwrap();
        file.write_all(json.as_bytes()).unwrap();
    }

    let result = load_from_file(file_path, &mut engine);

    // Cleanup first
    std::fs::remove_file(file_path).unwrap();

    assert!(result.is_ok());
    assert_eq!(engine.modules().len(), 1);

    // Test non-existent file
    assert!(load_from_file("non_existent_patch.json", &mut engine).is_err());
}

#[test]
fn test_load_default_patch() {
    let mut engine = Engine::new(Graph::default(), CorePatch::default());

    let result = load_default_patch(&mut engine);
    assert!(result.is_ok());

    // Default patch has: Sine, Gain, AudioOutput (3 modules)
    assert_eq!(engine.modules().len(), 3);
    assert_eq!(engine.modules()[0].name(), "SineOsc");
    assert_eq!(engine.modules()[1].name(), "Gain");
    assert_eq!(engine.modules()[2].name(), "AudioOutput");

    // 2 cables: Sine->Gain, Gain->Output
    assert_eq!(engine.cables().len(), 2);

    // Check audio output set via signal
    engine.process_block();
    engine.process_block();
    let out = engine.process_block();
    let has_signal = out.iter().any(|&x| x.abs() > 0.0001);
    assert!(has_signal, "Default patch should produce signal");
}

#[test]
fn test_param_matching() {
    // Coverage for: if module.param_name(i) == *name
    let mut engine = Engine::new(Graph::default(), CorePatch::default());

    // "Gain" module has param "Gain" at index 0.
    // Try setting a param that doesn't exist to ensure loop completes without crashing or doing anything.

    let json =
        PatchBuilder::new().add_module(1, "Gain", 0, 0).with_param("NonExistentParam", 0.5).build();

    let result = load_from_json(&json, &mut engine);
    assert!(result.is_ok());

    // Verify default param value (0.5 for Gain module default? Or 1.0 from create_module?)
    // create_module("Gain") -> Gain::new(1.0).
    assert_eq!(engine.modules()[0].get_param(0), 1.0);
}
