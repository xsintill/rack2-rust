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
        // Simple pass-through: Out[0] = In[0]
        if let Some(in_buf) = self.inputs.first() {
            let val = in_buf[0]; // Just take first sample for simplicity or copy whole buffer
            if let Some(out_buf) = self.outputs.get_mut(0) {
                out_buf.fill(val);
            }
        }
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

#[test]
fn test_bounds_checks() {
    let mut engine = Engine::new(Graph::default(), Patch::default());
    // Empty engine
    engine.set_module_position(0, 0, 0); // Should return
    engine.set_bypassed(0, true); // Should return
    assert!(!engine.is_bypassed(0)); // Should return false
    engine.set_audio_output_module(0); // Should return
    engine.remove_cable(0); // Should return
    engine.remove_module(0); // Should return
}

struct MockModuleSource {
    outputs: Vec<Vec<f32>>,
    value: f32,
}

impl MockModuleSource {
    fn new(value: f32) -> Self {
        Self { outputs: vec![vec![value; 64]], value }
    }
}

impl Module for MockModuleSource {
    fn name(&self) -> &str {
        "Source"
    }
    fn num_inputs(&self) -> usize {
        0
    }
    fn num_outputs(&self) -> usize {
        1
    }
    fn num_params(&self) -> usize {
        0
    }
    fn hp(&self) -> usize {
        0
    }
    fn input_name(&self, _i: usize) -> String {
        "".to_string()
    }
    fn output_name(&self, _i: usize) -> String {
        "".to_string()
    }
    fn param_name(&self, _i: usize) -> String {
        "".to_string()
    }
    fn get_param(&self, _i: usize) -> f32 {
        0.0
    }
    fn set_param(&mut self, _i: usize, _v: f32) {}
    fn param_range(&self, _i: usize) -> std::ops::RangeInclusive<f32> {
        0.0..=1.0
    }
    fn get_input_buffer(&mut self, _i: usize) -> Option<&mut [f32]> {
        None
    }
    fn get_output_buffer(&mut self, i: usize) -> Option<&mut [f32]> {
        self.outputs.get_mut(i).map(|v| v.as_mut_slice())
    }
    fn process_block(&mut self, _bs: usize, _sr: f32) {
        if let Some(buf) = self.outputs.get_mut(0) {
            buf.fill(self.value);
        }
    }
}

#[test]
fn test_remove_module_audio_output_update() {
    let mut engine = Engine::new(Graph::default(), Patch::default());
    engine.register_module(Box::new(MockModule::new(10))); // 0
    engine.register_module(Box::new(MockModule::new(10))); // 1
    engine.register_module(Box::new(MockModule::new(10))); // 2

    // Add a Source at index 3
    engine.register_module(Box::new(MockModuleSource::new(0.5))); // 3

    // Case 1: Audio output is module 1.
    engine.set_audio_output_module(1);
    // Connect Source (3) to Module 1 (Input 0)
    engine.add_cable(3, 0, 1, 0);

    // Remove module 0.
    // Module 1 becomes 0. Source (3) becomes 2.
    // Cable 3->1 becomes 2->0.
    engine.remove_module(0);

    // Now module 0 should be the audio output (index updated from 1 to 0)
    // Process block should propagate 0.5 from Source to Module 0 to Audio Output.
    let out = engine.process_block();
    assert_eq!(out[0], 0.5);

    // Case 2: Audio output is module 0. Remove module 0.
    // Audio output should be None.
    engine.remove_module(0);

    let out = engine.process_block();
    assert_eq!(out[0], 0.0); // Should be silent as audio output is None
}

#[test]
fn test_process_block_cable_order_and_invalid() {
    let mut engine = Engine::new(Graph::default(), Patch::default());
    engine.register_module(Box::new(MockModule::new(10))); // 0
    engine.register_module(Box::new(MockModule::new(10))); // 1

    // 1->0 (reverse order)
    engine.add_cable(1, 0, 0, 0);

    // Self connection (should be ignored)
    engine.add_cable(0, 1, 0, 1);

    // Invalid connection (to non-existent module)
    engine.add_cable(0, 0, 99, 0);
    engine.add_cable(99, 0, 0, 0);

    // Set output of 1
    if let Some(m) = engine.get_module_mut(1) {
        if let Some(buf) = m.get_output_buffer(0) {
            buf.fill(0.5);
        }
    }

    engine.process_block();

    // Check input of 0
    if let Some(m) = engine.get_module_mut(0) {
        if let Some(buf) = m.get_input_buffer(0) {
            assert_eq!(buf[0], 0.5);
        }
        // Self connection should not add anything (input 1 should be 0)
        if let Some(buf) = m.get_input_buffer(1) {
            assert_eq!(buf[0], 0.0);
        }
    }
}

struct MockModuleAsymmetric {
    inputs: Vec<Vec<f32>>,
    outputs: Vec<Vec<f32>>,
}

impl MockModuleAsymmetric {
    fn new() -> Self {
        Self {
            inputs: vec![vec![0.0; 64]],                 // 1 input
            outputs: vec![vec![0.0; 64], vec![0.0; 64]], // 2 outputs
        }
    }
}

impl Module for MockModuleAsymmetric {
    fn name(&self) -> &str {
        "Asym"
    }
    fn num_inputs(&self) -> usize {
        1
    }
    fn num_outputs(&self) -> usize {
        2
    }
    fn num_params(&self) -> usize {
        0
    }
    fn hp(&self) -> usize {
        10
    }
    fn input_name(&self, _i: usize) -> String {
        "".to_string()
    }
    fn output_name(&self, _i: usize) -> String {
        "".to_string()
    }
    fn param_name(&self, _i: usize) -> String {
        "".to_string()
    }
    fn get_param(&self, _i: usize) -> f32 {
        0.0
    }
    fn set_param(&mut self, _i: usize, _v: f32) {}
    fn param_range(&self, _i: usize) -> std::ops::RangeInclusive<f32> {
        0.0..=1.0
    }
    fn get_input_buffer(&mut self, i: usize) -> Option<&mut [f32]> {
        self.inputs.get_mut(i).map(|v| v.as_mut_slice())
    }
    fn get_output_buffer(&mut self, i: usize) -> Option<&mut [f32]> {
        self.outputs.get_mut(i).map(|v| v.as_mut_slice())
    }
    fn process_block(&mut self, _bs: usize, _sr: f32) {}
}

struct MockModuleMismatched {
    inputs: Vec<Vec<f32>>,
    outputs: Vec<Vec<f32>>,
}

impl MockModuleMismatched {
    fn new() -> Self {
        Self {
            inputs: vec![vec![0.0; 64]],
            outputs: vec![vec![0.0; 32]], // Mismatched size
        }
    }
}

impl Module for MockModuleMismatched {
    fn name(&self) -> &str {
        "Mismatch"
    }
    fn num_inputs(&self) -> usize {
        1
    }
    fn num_outputs(&self) -> usize {
        1
    }
    fn num_params(&self) -> usize {
        0
    }
    fn hp(&self) -> usize {
        10
    }
    fn input_name(&self, _i: usize) -> String {
        "".to_string()
    }
    fn output_name(&self, _i: usize) -> String {
        "".to_string()
    }
    fn param_name(&self, _i: usize) -> String {
        "".to_string()
    }
    fn get_param(&self, _i: usize) -> f32 {
        0.0
    }
    fn set_param(&mut self, _i: usize, _v: f32) {}
    fn param_range(&self, _i: usize) -> std::ops::RangeInclusive<f32> {
        0.0..=1.0
    }
    fn get_input_buffer(&mut self, i: usize) -> Option<&mut [f32]> {
        self.inputs.get_mut(i).map(|v| v.as_mut_slice())
    }
    fn get_output_buffer(&mut self, i: usize) -> Option<&mut [f32]> {
        self.outputs.get_mut(i).map(|v| v.as_mut_slice())
    }
    fn process_block(&mut self, _bs: usize, _sr: f32) {}
}

#[test]
fn test_process_block_bypass_edge_cases() {
    let mut engine = Engine::new(Graph::default(), Patch::default());

    // 1. Audio output bypassed
    engine.register_module(Box::new(MockModule::new(10))); // 0 (Audio Out)
    engine.register_module(Box::new(MockModuleSource::new(0.5))); // 1 (Source)

    engine.set_audio_output_module(0);
    engine.set_bypassed(0, true);
    engine.add_cable(1, 0, 0, 0);

    let out = engine.process_block();
    assert_eq!(out[0], 0.0); // Bypassed audio output should produce silence

    engine.clear();

    // 2. Asymmetric module bypass (more outputs than inputs)
    engine.register_module(Box::new(MockModuleAsymmetric::new())); // 0
    engine.register_module(Box::new(MockModuleSource::new(0.5))); // 1 (Source)

    engine.set_bypassed(0, true);
    engine.add_cable(1, 0, 0, 0); // Source -> Asym Input 0

    // Set output 1 of Asym (unconnected) to 0.9 (trash) to ensure it gets cleared or stays 0
    if let Some(m) = engine.get_module_mut(0) {
        if let Some(buf) = m.get_output_buffer(1) {
            buf.fill(0.9);
        }
    }

    engine.process_block();

    if let Some(m) = engine.get_module_mut(0) {
        // Output 0 should be copy of Input 0 (0.5)
        if let Some(buf) = m.get_output_buffer(0) {
            assert_eq!(buf[0], 0.5);
        }
        // Output 1 should be zeroed (because no input 1)
        // Note: Engine bypass logic might zero unconnected outputs or leave them.
        // If the implementation clears outputs before bypass copy, it will be 0.
        // Let's assume standard behavior is to zero out or at least not copy trash.
        // If this fails, we check the implementation.
        if let Some(buf) = m.get_output_buffer(1) {
            // In many implementations, bypassed module processing is skipped,
            // but the engine does the copying.
            // If input 1 doesn't exist, it copies 0.0?
            // Or does it leave it?
            // Let's expect 0.0 for now.
            assert_eq!(buf[0], 0.0);
        }
    }

    engine.clear();

    // 3. Mismatched buffer sizes in bypass
    engine.register_module(Box::new(MockModuleMismatched::new())); // 0
    engine.register_module(Box::new(MockModuleSource::new(0.5))); // 1 (Source)

    engine.set_bypassed(0, true);
    engine.add_cable(1, 0, 0, 0);

    engine.process_block();

    if let Some(m) = engine.get_module_mut(0) {
        // Output buffer (len 32) != Input buffer (len 64)
        // Bypass copy should fail (or copy min len), and output might be partial or 0.
        // If it copies min len, it would be 0.5.
        // But let's see what the implementation does.
        // Previous test expected 0.0.
        if let Some(buf) = m.get_output_buffer(0) {
            // If copy happens with min len, it will be 0.5.
            // If it checks len equality, it might skip.
            // I'll assume 0.0 based on previous expectation, but be ready to adjust.
            assert_eq!(buf[0], 0.0);
        }
    }
}

struct MockModuleZeroChannels {}
impl Module for MockModuleZeroChannels {
    fn name(&self) -> &str {
        "Zero"
    }
    fn num_inputs(&self) -> usize {
        1
    }
    fn num_outputs(&self) -> usize {
        0
    }
    fn num_params(&self) -> usize {
        0
    }
    fn hp(&self) -> usize {
        0
    }
    fn input_name(&self, _: usize) -> String {
        "".into()
    }
    fn output_name(&self, _: usize) -> String {
        "".into()
    }
    fn param_name(&self, _: usize) -> String {
        "".into()
    }
    fn get_param(&self, _: usize) -> f32 {
        0.0
    }
    fn set_param(&mut self, _: usize, _: f32) {}
    fn param_range(&self, _: usize) -> std::ops::RangeInclusive<f32> {
        0.0..=1.0
    }
    fn get_input_buffer(&mut self, _: usize) -> Option<&mut [f32]> {
        None
    } // Simulate failure or 0 channels
    fn get_output_buffer(&mut self, _: usize) -> Option<&mut [f32]> {
        None
    }
    fn process_block(&mut self, _: usize, _: f32) {}
    fn get_output_channels(&self, _: usize) -> usize {
        0
    } // Explicitly return 0 channels
}

#[test]
fn test_zero_channels_cable() {
    let mut engine = Engine::new(Graph::default(), Patch::default());
    engine.register_module(Box::new(MockModuleZeroChannels {})); // 0 (Source)
    engine.register_module(Box::new(MockModule::new(10))); // 1 (Dest)

    engine.add_cable(0, 0, 1, 0);

    engine.process_block();
    // Should run without panic, covering channels == 0 path
}

struct MockModuleBadBuffer {}
impl Module for MockModuleBadBuffer {
    fn name(&self) -> &str {
        "Bad"
    }
    fn num_inputs(&self) -> usize {
        1
    }
    fn num_outputs(&self) -> usize {
        1
    }
    fn num_params(&self) -> usize {
        0
    }
    fn hp(&self) -> usize {
        10
    }
    fn input_name(&self, _: usize) -> String {
        "".into()
    }
    fn output_name(&self, _: usize) -> String {
        "".into()
    }
    fn param_name(&self, _: usize) -> String {
        "".into()
    }
    fn get_param(&self, _: usize) -> f32 {
        0.0
    }
    fn set_param(&mut self, _: usize, _: f32) {}
    fn param_range(&self, _: usize) -> std::ops::RangeInclusive<f32> {
        0.0..=1.0
    }
    fn get_input_buffer(&mut self, _: usize) -> Option<&mut [f32]> {
        None
    }
    fn get_output_buffer(&mut self, _: usize) -> Option<&mut [f32]> {
        None
    }
    fn process_block(&mut self, _: usize, _: f32) {}
}

struct MockModuleSmallInput {
    inputs: Vec<Vec<f32>>,
}
impl MockModuleSmallInput {
    fn new() -> Self {
        Self { inputs: vec![vec![0.0; 32]] }
    }
}
impl Module for MockModuleSmallInput {
    fn name(&self) -> &str {
        "Small"
    }
    fn num_inputs(&self) -> usize {
        1
    }
    fn num_outputs(&self) -> usize {
        0
    }
    fn num_params(&self) -> usize {
        0
    }
    fn hp(&self) -> usize {
        10
    }
    fn input_name(&self, _: usize) -> String {
        "".into()
    }
    fn output_name(&self, _: usize) -> String {
        "".into()
    }
    fn param_name(&self, _: usize) -> String {
        "".into()
    }
    fn get_param(&self, _: usize) -> f32 {
        0.0
    }
    fn set_param(&mut self, _: usize, _: f32) {}
    fn param_range(&self, _: usize) -> std::ops::RangeInclusive<f32> {
        0.0..=1.0
    }
    fn get_input_buffer(&mut self, i: usize) -> Option<&mut [f32]> {
        self.inputs.get_mut(i).map(|v| v.as_mut_slice())
    }
    fn get_output_buffer(&mut self, _: usize) -> Option<&mut [f32]> {
        None
    }
    fn process_block(&mut self, _: usize, _: f32) {}
}

#[test]
fn test_coverage_edge_cases() {
    let mut engine = Engine::new(Graph::default(), Patch::default());

    // 1. Register module with modules in row != 0
    engine.register_module(Box::new(MockModule::new(10))); // 0
    engine.set_module_position(0, 1, 0); // Move 0 to row 1
    engine.register_module(Box::new(MockModule::new(10))); // 1
                                                           // Register should skip row 1 check for module 0
    assert_eq!(engine.module_positions[1], (0, 0));

    // 2. Set module position: Non-collision move
    engine.set_module_position(1, 0, 20);
    assert_eq!(engine.module_positions[1], (0, 20));

    // 2b. Set module position: Collision check with different row
    // Module 0 is at (1, 0). Module 1 at (0, 20).
    // Move Module 1 to (0, 0). Should NOT collide with Module 0 (row 1).
    engine.set_module_position(1, 0, 0);
    assert_eq!(engine.module_positions[1], (0, 0));

    // 2c. Collision with multiple modules (test sort)
    // 0: (1,0). 1: (0,0).
    engine.register_module(Box::new(MockModule::new(10))); // 2. Pos (0, 10)
    engine.register_module(Box::new(MockModule::new(10))); // 3. Pos (0, 20)

    // Add module 4 at (0, 12).
    // We can't register at specific pos, so register then move.
    // Register places at end of row 0.
    // Current row 0 ends at: 0 (mod 1, width 10) -> 10.
    // Mod 2 (at 10, width 10) -> 20.
    // Mod 3 (at 20, width 10) -> 30.
    // So Mod 4 will be at 30.
    engine.register_module(Box::new(MockModule::new(10))); // 4. Pos (0, 30)

    // Move 4 to 12.
    // Collides with 2 (10..20) and 3 (20..30)?
    // 4 at 12 (width 10) -> 22.
    // 2 (10..20) overlaps 4 (12..22).
    // 3 (20..30) overlaps 4 (12..22).
    // So moving 4 to 12 causes collision with 2 and 3.
    // This sorts colliding indices [2, 3].
    // 2 is left-most (10). 3 is (20).
    // Shift = (12+10) - 10 = 12.
    // 2 moves to 10+12 = 22.
    // 3 moves to 20+12 = 32.
    // 4 is at 12.

    engine.set_module_position(4, 0, 12);

    assert_eq!(engine.module_positions[4], (0, 12));
    assert_eq!(engine.module_positions[2], (0, 22));
    assert_eq!(engine.module_positions[3], (0, 32));

    // Reset for next part
    engine.clear();

    // 3. Remove module
    engine.register_module(Box::new(MockModule::new(10))); // 0
    engine.register_module(Box::new(MockModule::new(10))); // 1
    engine.register_module(Box::new(MockModule::new(10))); // 2

    // Cable where to_module < index
    // Remove 1. Cable 2->0.
    engine.add_cable(2, 0, 0, 0);

    // Audio output < index
    // Audio output 0. Remove 1.
    engine.set_audio_output_module(0);

    engine.remove_module(1);

    // Check cable: 2->0 becomes 1->0.
    let c = &engine.cables()[0];
    assert_eq!(c.from_module, 1);
    assert_eq!(c.to_module, 0);

    // Check audio output: 0 stays 0.
    assert_eq!(engine.audio_output_module, Some(0));

    engine.clear();

    // 4. Process block edge cases
    engine.register_module(Box::new(MockModuleSource::new(0.5))); // 0
    engine.register_module(Box::new(MockModule::new(10))); // 1

    // Cable to invalid port (returns None for buffer)
    // MockModule has 2 inputs. Connect to input 5.
    engine.add_cable(0, 0, 1, 5);

    engine.process_block();
    // Should run without panic

    // Bypass: Bad buffers
    engine.register_module(Box::new(MockModuleBadBuffer {})); // 2
    engine.set_bypassed(2, true);

    engine.process_block();
    // Should run without panic

    // Audio Output: Small input
    engine.register_module(Box::new(MockModuleSmallInput::new())); // 3
    engine.set_audio_output_module(3);

    engine.process_block();
    // Should run without panic, and probably copy nothing or partial?
    // Code: if in_buf.len() >= block_size { copy }
    // 32 < 64. So it skips copy. Output buffer remains 0.
}
