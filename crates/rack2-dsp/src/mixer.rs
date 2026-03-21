use rack2_plugin_api::Module;
use std::ops::RangeInclusive;
use crate::util::SchmittTrigger;

const NUM_CHANNELS: usize = 8;

pub struct Mixer {
    // DSP state
    l_in: [Vec<f32>; NUM_CHANNELS],
    r_in: [Vec<f32>; NUM_CHANNELS],
    vol_cv: [Vec<f32>; NUM_CHANNELS],
    pan_cv: [Vec<f32>; NUM_CHANNELS],
    
    main_l: Vec<f32>,
    main_r: Vec<f32>,

    // Params
    faders: [f32; NUM_CHANNELS],
    pans: [f32; NUM_CHANNELS],
    mutes: [bool; NUM_CHANNELS],
    solos: [bool; NUM_CHANNELS],
    labels: [String; NUM_CHANNELS],
    
    // UI state
    mute_triggers: [SchmittTrigger; NUM_CHANNELS],
    solo_triggers: [SchmittTrigger; NUM_CHANNELS],
    
    l_meters: [f32; NUM_CHANNELS],
    r_meters: [f32; NUM_CHANNELS],
}

impl Default for Mixer {
    fn default() -> Self {
        Self::new()
    }
}

impl Mixer {
    pub fn new() -> Self {
        Self {
            l_in: std::array::from_fn(|_| vec![0.0; 256]),
            r_in: std::array::from_fn(|_| vec![0.0; 256]),
            vol_cv: std::array::from_fn(|_| vec![0.0; 256]),
            pan_cv: std::array::from_fn(|_| vec![0.0; 256]),
            main_l: vec![0.0; 256],
            main_r: vec![0.0; 256],
            
            faders: [0.8; NUM_CHANNELS], // Default to 0dB (let's say 0.8 is 0dB, 1.0 is +6dB)
            pans: [0.5; NUM_CHANNELS], // Center
            mutes: [false; NUM_CHANNELS],
            solos: [false; NUM_CHANNELS],
            labels: std::array::from_fn(|i| format!("CH {}", i + 1)),
            
            mute_triggers: std::array::from_fn(|_| SchmittTrigger::new()),
            solo_triggers: std::array::from_fn(|_| SchmittTrigger::new()),
            
            l_meters: [0.0; NUM_CHANNELS],
            r_meters: [0.0; NUM_CHANNELS],
        }
    }
}

impl Module for Mixer {
    fn name(&self) -> &str {
        "Mixer"
    }

    fn hp(&self) -> usize {
        // A single channel strip might be 3 or 4 HP. 8 channels + master could be around 30 HP.
        40
    }

    fn process_block(&mut self, block_size: usize, _sample_rate: f32) {
        // Check if any channel is soloed
        let any_solo = self.solos.iter().any(|&s| s);

        // Clear master outputs
        for i in 0..block_size {
            self.main_l[i] = 0.0;
            self.main_r[i] = 0.0;
        }

        for ch in 0..NUM_CHANNELS {
            // Update meter decay
            self.l_meters[ch] *= 0.95; // roughly decay over time
            self.r_meters[ch] *= 0.95;

            // Mute / Solo logic
            let is_muted = self.mutes[ch];
            let is_solo = self.solos[ch];
            
            let audible = if any_solo {
                is_solo && !is_muted
            } else {
                !is_muted
            };

            for i in 0..block_size {
                let l_val = self.l_in[ch][i];
                let r_val = self.r_in[ch][i];
                
                // If right input is empty (0.0 usually means not connected in modular context, but we don't have connection state here easily. We can assume if r_val is exactly 0.0 and l_val is not, it might be mono. But for simplicity, we just use l_val and r_val).
                // Actually, VCV rack usually normalizes R to L. Since we can't tell if it's connected, we just mix whatever is there.
                // Wait, in rack2-dsp we don't have "is connected" yet. Just values.
                // We'll treat L and R independently.
                
                let fader_val = self.faders[ch];
                let vol_cv_val = self.vol_cv[ch][i] / 10.0; // 0..10V maps to 0..1 multiplier
                let total_vol = (fader_val + vol_cv_val).clamp(0.0, 1.0);
                
                let pan_val = self.pans[ch];
                let pan_cv_val = self.pan_cv[ch][i] / 10.0; // -5V..5V maps to -0.5..0.5
                let total_pan = (pan_val + pan_cv_val).clamp(0.0, 1.0);
                
                // Equal power panning
                // angle = pan * PI / 2
                let angle = total_pan * std::f32::consts::PI / 2.0;
                let pan_l = angle.cos();
                let pan_r = angle.sin();
                
                let mut out_l = l_val * total_vol * pan_l;
                let mut out_r = r_val * total_vol * pan_r;
                
                if !audible {
                    out_l = 0.0;
                    out_r = 0.0;
                }
                
                self.main_l[i] += out_l;
                self.main_r[i] += out_r;
                
                // Update meters
                if out_l.abs() > self.l_meters[ch] {
                    self.l_meters[ch] = out_l.abs();
                }
                if out_r.abs() > self.r_meters[ch] {
                    self.r_meters[ch] = out_r.abs();
                }
            }
        }
    }

    fn num_inputs(&self) -> usize {
        NUM_CHANNELS * 4
    }

    fn num_outputs(&self) -> usize {
        2 // Main L, Main R
    }

    fn num_params(&self) -> usize {
        NUM_CHANNELS * 4 // Vol, Pan, Mute, Solo
    }

    fn num_lights(&self) -> usize {
        NUM_CHANNELS * 4 // L Meter, R Meter, Mute Light, Solo Light
    }

    fn get_input_buffer(&mut self, port: usize) -> Option<&mut [f32]> {
        if port < NUM_CHANNELS {
            Some(&mut self.l_in[port])
        } else if port < NUM_CHANNELS * 2 {
            Some(&mut self.r_in[port - NUM_CHANNELS])
        } else if port < NUM_CHANNELS * 3 {
            Some(&mut self.vol_cv[port - NUM_CHANNELS * 2])
        } else if port < NUM_CHANNELS * 4 {
            Some(&mut self.pan_cv[port - NUM_CHANNELS * 3])
        } else {
            None
        }
    }

    fn get_output_buffer(&mut self, port: usize) -> Option<&mut [f32]> {
        match port {
            0 => Some(&mut self.main_l),
            1 => Some(&mut self.main_r),
            _ => None,
        }
    }

    fn get_param(&self, param: usize) -> f32 {
        if param < NUM_CHANNELS {
            self.faders[param]
        } else if param < NUM_CHANNELS * 2 {
            self.pans[param - NUM_CHANNELS]
        } else if param < NUM_CHANNELS * 3 {
            if self.mutes[param - NUM_CHANNELS * 2] { 1.0 } else { 0.0 }
        } else if param < NUM_CHANNELS * 4 {
            if self.solos[param - NUM_CHANNELS * 3] { 1.0 } else { 0.0 }
        } else {
            0.0
        }
    }

    fn set_param(&mut self, param: usize, value: f32) {
        if param < NUM_CHANNELS {
            self.faders[param] = value;
        } else if param < NUM_CHANNELS * 2 {
            self.pans[param - NUM_CHANNELS] = value;
        } else if param < NUM_CHANNELS * 3 {
            let ch = param - NUM_CHANNELS * 2;
            if self.mute_triggers[ch].process(value) {
                self.mutes[ch] = !self.mutes[ch];
            }
        } else if param < NUM_CHANNELS * 4 {
            let ch = param - NUM_CHANNELS * 3;
            if self.solo_triggers[ch].process(value) {
                self.solos[ch] = !self.solos[ch];
            }
        }
    }

    fn param_range(&self, _param: usize) -> RangeInclusive<f32> {
        0.0..=1.0
    }

    fn get_string_param(&self, param: usize) -> String {
        if param < NUM_CHANNELS {
            self.labels[param].clone()
        } else {
            String::new()
        }
    }

    fn set_string_param(&mut self, param: usize, value: String) {
        if param < NUM_CHANNELS {
            self.labels[param] = value;
        }
    }

    fn get_light(&self, light: usize) -> f32 {
        if light < NUM_CHANNELS {
            self.l_meters[light]
        } else if light < NUM_CHANNELS * 2 {
            self.r_meters[light - NUM_CHANNELS]
        } else if light < NUM_CHANNELS * 3 {
            if self.mutes[light - NUM_CHANNELS * 2] { 1.0 } else { 0.0 }
        } else if light < NUM_CHANNELS * 4 {
            if self.solos[light - NUM_CHANNELS * 3] { 1.0 } else { 0.0 }
        } else {
            0.0
        }
    }
}

#[cfg(test)]
#[path = "mixer.test.rs"]
mod tests;
