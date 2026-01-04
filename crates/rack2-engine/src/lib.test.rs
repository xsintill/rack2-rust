use super::*;
use rack2_plugin_api::Module;

struct MockModule {
    inputs: Vec<Vec<f32>>,
    outputs: Vec<Vec<f32>>,
    params: Vec<f32>,
    hp: usize,
}

impl MockModule {
    fn new(hp: usize) -> Self {
        Self {
            inputs: vec![vec![0.0; 64], vec![0.0; 64]],
            outputs: vec![vec![0.0; 64], vec![0.0; 64]],
            params: vec![0.0; 2],
            hp,
        }
    }
}

impl Module for MockModule {
    fn name(&self) -> &str {
        "Mock"
    }
    fn num_inputs(&self) -> usize {
        2
    }
    fn num_outputs(&self) -> usize {
        2
    }
    fn num_params(&self) -> usize {
        2
    }
    fn hp(&self) -> usize {
        self.hp
    }
    fn input_name(&self, _i: usize) -> String {
        "In".to_string()
    }
    fn output_name(&self, _i: usize) -> String {
        "Out".to_string()
    }
    fn param_name(&self, _i: usize) -> String {
        "Param".to_string()
    }
    fn get_param(&self, i: usize) -> f32 {
        self.params[i]
    }
    fn set_param(&mut self, i: usize, v: f32) {
        self.params[i] = v;
    }
    fn param_range(&self, _i: usize) -> std::ops::RangeInclusive<f32> {
        0.0..=1.0
    }
    fn get_input_buffer(&mut self, i: usize) -> Option<&mut [f32]> {
        self.inputs.get_mut(i).map(|v| v.as_mut_slice())
    }
    fn get_output_buffer(&mut self, i: usize) -> Option<&mut [f32]> {
        self.outputs.get_mut(i).map(|v| v.as_mut_slice())
    }
    fn process_block(&mut self, _block_size: usize, _sample_rate: f32) {
        // Pass through for testing: out[0] = in[0]
        // But Engine clears inputs before processing cables.
        // So inputs will contain summed cable data.
        // We can just leave it or do some processing.
    }
}

#[test]
fn test_engine_new() {
    let graph = Graph::default();
    let patch = Patch::default();
    let engine = Engine::new(graph, patch);
    assert_eq!(engine.num_modules(), 0);
    assert_eq!(engine.cables().len(), 0);
}

#[test]
fn test_register_module() {
    let mut engine = Engine::new(Graph::default(), Patch::default());
    let id = engine.register_module(Box::new(MockModule::new(10)));
    assert_eq!(id, 0);
    assert_eq!(engine.num_modules(), 1);
    assert_eq!(engine.module_positions[0], (0, 0));

    let id2 = engine.register_module(Box::new(MockModule::new(5)));
    assert_eq!(id2, 1);
    assert_eq!(engine.module_positions[1], (0, 10)); // Starts after previous (0+10)
}

#[test]
fn test_set_module_position_collision() {
    let mut engine = Engine::new(Graph::default(), Patch::default());
    // Module 0: HP 10, Pos 0
    engine.register_module(Box::new(MockModule::new(10)));
    // Module 1: HP 10, Pos 10
    engine.register_module(Box::new(MockModule::new(10)));
    // Module 2: HP 10, Pos 20
    engine.register_module(Box::new(MockModule::new(10)));

    // Move Module 0 to Pos 5. It ends at 15.
    // Module 1 starts at 10. Collision!
    // Module 1 should move to 15.
    // Module 2 starts at 20. 20 >= 10 (old pos of module 1).
    // shift = (5 + 10) - 10 = 5.
    // Module 1 pos becomes 10 + 5 = 15.
    // Module 2 pos becomes 20 + 5 = 25.

    engine.set_module_position(0, 0, 5);

    assert_eq!(engine.module_positions[0], (0, 5));
    assert_eq!(engine.module_positions[1], (0, 15));
    assert_eq!(engine.module_positions[2], (0, 25));
}

#[test]
fn test_remove_module() {
    let mut engine = Engine::new(Graph::default(), Patch::default());
    engine.register_module(Box::new(MockModule::new(10))); // 0
    engine.register_module(Box::new(MockModule::new(10))); // 1
    engine.register_module(Box::new(MockModule::new(10))); // 2

    engine.add_cable(0, 0, 2, 0);
    assert_eq!(engine.cables().len(), 1);

    engine.remove_module(1);

    assert_eq!(engine.num_modules(), 2);
    // Cable should update: from 0 to 1 (was 2)
    let c = &engine.cables()[0];
    assert_eq!(c.from_module, 0);
    assert_eq!(c.to_module, 1);

    engine.remove_module(0);
    assert_eq!(engine.cables().len(), 0);
}

#[test]
fn test_process_block_cables() {
    let mut engine = Engine::new(Graph::default(), Patch::default());
    engine.register_module(Box::new(MockModule::new(10))); // 0 (Source)
    engine.register_module(Box::new(MockModule::new(10))); // 1 (Dest)

    // Set output of Module 0 directly
    if let Some(m) = engine.get_module_mut(0) {
        if let Some(buf) = m.get_output_buffer(0) {
            for x in buf.iter_mut() {
                *x = 1.0;
            }
        }
    }

    engine.add_cable(0, 0, 1, 0);

    engine.process_block();

    // Check input of Module 1
    if let Some(m) = engine.get_module_mut(1) {
        if let Some(buf) = m.get_input_buffer(0) {
            assert_eq!(buf[0], 1.0);
        }
    }
}

#[test]
fn test_bypass() {
    let mut engine = Engine::new(Graph::default(), Patch::default());
    engine.register_module(Box::new(MockModule::new(10))); // 0 (Target)
    engine.register_module(Box::new(MockModule::new(10))); // 1 (Source)

    engine.set_bypassed(0, true);
    assert!(engine.is_bypassed(0));

    // Connect Source Output 0 to Target Input 0
    engine.add_cable(1, 0, 0, 0);

    // Set Source Output
    if let Some(m) = engine.get_module_mut(1) {
        if let Some(buf) = m.get_output_buffer(0) {
            for x in buf.iter_mut() {
                *x = 0.5;
            }
        }
    }

    engine.process_block();

    // Target Output 0 should be copy of Target Input 0 (which is 0.5)
    if let Some(m) = engine.get_module_mut(0) {
        if let Some(buf) = m.get_output_buffer(0) {
            assert_eq!(buf[0], 0.5);
        }
    }
}

#[test]
fn test_audio_output() {
    let mut engine = Engine::new(Graph::default(), Patch::default());
    engine.register_module(Box::new(MockModule::new(10))); // 0 (Audio Out)
    engine.register_module(Box::new(MockModule::new(10))); // 1 (Source)

    engine.set_audio_output_module(0);

    // Connect Source Output 0 to Audio Out Input 0
    engine.add_cable(1, 0, 0, 0);

    // Set Source Output
    if let Some(m) = engine.get_module_mut(1) {
        if let Some(buf) = m.get_output_buffer(0) {
            for x in buf.iter_mut() {
                *x = 0.8;
            }
        }
    }

    let output = engine.process_block();
    assert_eq!(output[0], 0.8);
}

#[test]
fn test_clear() {
    let mut engine = Engine::new(Graph::default(), Patch::default());
    engine.register_module(Box::new(MockModule::new(10)));
    engine.add_cable(0, 0, 0, 1);

    engine.clear();

    assert_eq!(engine.num_modules(), 0);
    assert_eq!(engine.cables().len(), 0);
}

#[test]
fn test_to_patch() {
    let mut engine = Engine::new(Graph::default(), Patch::default());
    engine.register_module(Box::new(MockModule::new(10)));

    let patch = engine.to_patch();
    assert_eq!(patch.modules.len(), 1);
    assert_eq!(patch.modules[0].kind, "Mock");
}

#[test]
fn test_modules_access() {
    let mut engine = Engine::new(Graph::default(), Patch::default());
    engine.register_module(Box::new(MockModule::new(10)));

    assert_eq!(engine.modules().len(), 1);
    assert_eq!(engine.modules_mut().len(), 1);
    assert!(engine.get_module(0).is_some());
}

#[test]
fn test_remove_cable() {
    let mut engine = Engine::new(Graph::default(), Patch::default());
    engine.register_module(Box::new(MockModule::new(10)));
    engine.add_cable(0, 0, 0, 1);
    assert_eq!(engine.cables().len(), 1);

    engine.remove_cable(0);
    assert_eq!(engine.cables().len(), 0);
}

#[test]
fn test_clear_cables() {
    let mut engine = Engine::new(Graph::default(), Patch::default());
    engine.register_module(Box::new(MockModule::new(10)));
    engine.add_cable(0, 0, 0, 1);

    engine.clear_cables();
    assert_eq!(engine.cables().len(), 0);
}
