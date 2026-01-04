use crate::util::SchmittTrigger;
use rack2_plugin_api::Module;

enum EnvState {
    Idle,
    Attack,
    Decay,
    Sustain,
    Release,
}

pub struct ADSR {
    attack: f32,
    decay: f32,
    sustain: f32,
    release: f32,
    state: EnvState,
    value: f32,
    gate_trigger: SchmittTrigger,
    gate_input: Vec<f32>,
    output_buffer: Vec<f32>,
}

impl Default for ADSR {
    fn default() -> Self {
        Self::new()
    }
}

impl ADSR {
    pub fn new() -> Self {
        Self {
            attack: 0.1,
            decay: 0.1,
            sustain: 0.5,
            release: 0.5,
            state: EnvState::Idle,
            value: 0.0,
            gate_trigger: SchmittTrigger::new(),
            gate_input: vec![0.0; 64],
            output_buffer: vec![0.0; 64],
        }
    }
}

impl Module for ADSR {
    fn name(&self) -> &str {
        "ADSR"
    }

    fn process_block(&mut self, block_size: usize, sample_rate: f32) {
        if self.gate_input.len() != block_size {
            self.gate_input.resize(block_size, 0.0);
            self.output_buffer.resize(block_size, 0.0);
        }

        let dt = 1.0 / sample_rate;

        for i in 0..block_size {
            let gate = self.gate_input[i];

            // Trigger processing
            if self.gate_trigger.process(gate) {
                self.state = EnvState::Attack;
            }

            // Gate handling for Release
            // If gate goes low and we are not idle/release, go to release
            // Schmitt trigger is high means gate is ON.
            if !self.gate_trigger.is_high()
                && !matches!(self.state, EnvState::Idle | EnvState::Release)
            {
                self.state = EnvState::Release;
            }

            match self.state {
                EnvState::Idle => {
                    self.value = 0.0;
                }
                EnvState::Attack => {
                    // Linear attack for now
                    let rate = if self.attack > 0.0 { 1.0 / self.attack } else { sample_rate };
                    self.value += rate * dt;
                    if self.value >= 1.0 {
                        self.value = 1.0;
                        self.state = EnvState::Decay;
                    }
                }
                EnvState::Decay => {
                    // Exponential decay towards Sustain
                    // Simple linear for now to be safe
                    let rate = if self.decay > 0.0 { 1.0 / self.decay } else { sample_rate };
                    self.value -= rate * dt;
                    if self.value <= self.sustain {
                        self.value = self.sustain;
                        self.state = EnvState::Sustain;
                    }
                }
                EnvState::Sustain => {
                    self.value = self.sustain;
                }
                EnvState::Release => {
                    let rate = if self.release > 0.0 { 1.0 / self.release } else { sample_rate };
                    self.value -= rate * dt;
                    if self.value <= 0.0 {
                        self.value = 0.0;
                        self.state = EnvState::Idle;
                    }
                }
            }

            self.output_buffer[i] = self.value * 10.0;
        }
    }

    fn num_inputs(&self) -> usize {
        1
    }

    fn num_outputs(&self) -> usize {
        1
    }

    fn get_input_buffer(&mut self, port: usize) -> Option<&mut [f32]> {
        if port == 0 {
            Some(&mut self.gate_input)
        } else {
            None
        }
    }

    fn get_output_buffer(&mut self, port: usize) -> Option<&mut [f32]> {
        if port == 0 {
            Some(&mut self.output_buffer)
        } else {
            None
        }
    }

    fn num_params(&self) -> usize {
        4
    }

    fn hp(&self) -> usize {
        15
    }

    fn get_param(&self, param: usize) -> f32 {
        match param {
            0 => self.attack,
            1 => self.decay,
            2 => self.sustain,
            3 => self.release,
            _ => 0.0,
        }
    }

    fn set_param(&mut self, param: usize, value: f32) {
        match param {
            0 => self.attack = value,
            1 => self.decay = value,
            2 => self.sustain = value,
            3 => self.release = value,
            _ => {}
        }
    }

    fn param_name(&self, param: usize) -> String {
        match param {
            0 => "Attack".to_string(),
            1 => "Decay".to_string(),
            2 => "Sustain".to_string(),
            3 => "Release".to_string(),
            _ => format!("{}", param),
        }
    }

    fn param_range(&self, _param: usize) -> std::ops::RangeInclusive<f32> {
        0.0..=2.0
    }
}

#[cfg(test)]
#[path = "env.test.rs"]
mod tests;
