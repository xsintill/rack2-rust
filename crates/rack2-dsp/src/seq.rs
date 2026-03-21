use crate::util::SchmittTrigger;
use rack2_plugin_api::Module;

pub struct Sequencer {
    step: usize,
    num_steps: usize,
    steps: [f32; 8],
    clock_trigger: SchmittTrigger,
    reset_trigger: SchmittTrigger,
    clock_input: Vec<f32>,
    reset_input: Vec<f32>,
    cv_output: Vec<f32>,
    gate_output: Vec<f32>,
    gate_timer: f32, // For gate duration
    lights: [f32; 8],
}

impl Default for Sequencer {
    fn default() -> Self {
        Self::new()
    }
}

impl Sequencer {
    pub fn new() -> Self {
        Self {
            step: 0,
            num_steps: 8,
            steps: [0.0; 8], // Default 0V
            clock_trigger: SchmittTrigger::new(),
            reset_trigger: SchmittTrigger::new(),
            clock_input: vec![0.0; 64],
            reset_input: vec![0.0; 64],
            cv_output: vec![0.0; 64],
            gate_output: vec![0.0; 64],
            gate_timer: 0.0,
            lights: [0.0; 8],
        }
    }
}

impl Module for Sequencer {
    fn name(&self) -> &str {
        "Sequencer"
    }

    fn process_block(&mut self, block_size: usize, sample_rate: f32) {
        if self.clock_input.len() != block_size {
            self.clock_input.resize(block_size, 0.0);
            self.reset_input.resize(block_size, 0.0);
            self.cv_output.resize(block_size, 0.0);
            self.gate_output.resize(block_size, 0.0);
        }

        let dt = 1.0 / sample_rate;

        for i in 0..block_size {
            let clock = self.clock_input[i];
            let reset = self.reset_input[i];

            if self.reset_trigger.process(reset) {
                self.step = 0;
                self.gate_timer = 0.0; // Reset gate?
            }

            if self.clock_trigger.process(clock) {
                self.step = (self.step + 1) % self.num_steps;
                self.gate_timer = 0.1; // 100ms trigger pulse
            }

            // Output CV
            self.cv_output[i] = self.steps[self.step];

            // Output Gate (Pulse)
            if self.gate_timer > 0.0 {
                self.gate_output[i] = 10.0; // 10V gate
                self.gate_timer -= dt;
            } else {
                self.gate_output[i] = 0.0;
            }

            // Update lights (Instant response for current step)
            for j in 0..8 {
                if j == self.step {
                    self.lights[j] = 1.0;
                } else {
                    // Fast exponential decay to handle GUI aliasing
                    self.lights[j] -= self.lights[j] * 5.0 * dt;
                    if self.lights[j] < 0.01 {
                        self.lights[j] = 0.0;
                    }
                }
            }
        }
    }

    fn num_inputs(&self) -> usize {
        2
    }

    fn num_outputs(&self) -> usize {
        2
    }

    fn get_input_buffer(&mut self, port: usize) -> Option<&mut [f32]> {
        match port {
            0 => Some(&mut self.clock_input),
            1 => Some(&mut self.reset_input),
            _ => None,
        }
    }

    fn get_output_buffer(&mut self, port: usize) -> Option<&mut [f32]> {
        match port {
            0 => Some(&mut self.cv_output),
            1 => Some(&mut self.gate_output),
            _ => None,
        }
    }

    fn num_params(&self) -> usize {
        8
    }

    fn hp(&self) -> usize {
        14
    }

    fn get_param(&self, param: usize) -> f32 {
        if param < 8 {
            self.steps[param]
        } else {
            0.0
        }
    }

    fn set_param(&mut self, param: usize, value: f32) {
        if param < 8 {
            self.steps[param] = value;
        }
    }

    fn param_name(&self, param: usize) -> String {
        format!("Step {}", param + 1)
    }

    fn param_range(&self, _param: usize) -> std::ops::RangeInclusive<f32> {
        0.0..=1.0
    }

    fn num_lights(&self) -> usize {
        self.num_steps
    }

    fn get_light(&self, light: usize) -> f32 {
        if light < 8 {
            self.lights[light]
        } else {
            0.0
        }
    }
}

#[cfg(test)]
#[path = "seq.test.rs"]
mod tests;
