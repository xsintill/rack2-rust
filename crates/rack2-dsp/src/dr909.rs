use rack2_plugin_api::Module;

const VOICES: usize = 9; // Kick, Snare, CH, OH, Clap, Cym, Tom1, Tom2, Tom3

pub struct Dr909 {
    // Params
    mix_level: f32,
    accent_sens: f32,
    kick_tone_hz: f32,
    kick_decay_s: f32,
    snare_decay_s: f32,
    hats_decay_s: f32,
    clap_decay_s: f32,
    cym_decay_s: f32,
    tom_decay_s: f32,
    hats_tone: f32,

    // Inputs
    trig_in: [Vec<f32>; VOICES],
    accent_in: Vec<f32>,

    // Outputs: 0 = mix, 1..9 voices
    mix_out: Vec<f32>,
    voice_out: [Vec<f32>; VOICES],

    // Voice state
    env_time: [f32; VOICES], // seconds since trigger
    env_active: [bool; VOICES],
    kick_phase: f32,
    snare_phase: f32,
    hats_noise_seed: u32,
    clap_phase: f32,
    cym_phases: [f32; 6],
    tom_phases: [f32; 3],
}

impl Default for Dr909 {
    fn default() -> Self {
        Self::new()
    }
}

impl Dr909 {
    pub fn new() -> Self {
        fn v64() -> Vec<f32> {
            vec![0.0; 64]
        }
        Self {
            mix_level: 0.8,
            accent_sens: 0.5,
            kick_tone_hz: 60.0,
            kick_decay_s: 0.5,
            snare_decay_s: 0.35,
            hats_decay_s: 0.25,
            clap_decay_s: 0.4,
            cym_decay_s: 1.0,
            tom_decay_s: 0.6,
            hats_tone: 8000.0,

            trig_in: [v64(), v64(), v64(), v64(), v64(), v64(), v64(), v64(), v64()],
            accent_in: v64(),

            mix_out: v64(),
            voice_out: [v64(), v64(), v64(), v64(), v64(), v64(), v64(), v64(), v64()],

            env_time: [0.0; VOICES],
            env_active: [false; VOICES],
            kick_phase: 0.0,
            snare_phase: 0.0,
            hats_noise_seed: 1,
            clap_phase: 0.0,
            cym_phases: [0.0; 6],
            tom_phases: [0.0; 3],
        }
    }

    fn env_ar(_dt: f32, t: f32, decay: f32) -> f32 {
        if t < 0.005 {
            t / 0.005
        } else {
            let t2 = t - 0.005;
            (-t2 / decay).exp()
        }
    }

    fn white_noise(&mut self) -> f32 {
        // Simple LCG
        self.hats_noise_seed = self.hats_noise_seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let v = (self.hats_noise_seed >> 9) as f32 * (1.0 / (1u32 << 23) as f32);
        2.0 * v - 1.0
    }
}

impl Module for Dr909 {
    fn name(&self) -> &str {
        "DR909"
    }

    fn process_block(&mut self, block_size: usize, sample_rate: f32) {
        // Resize buffers if needed
        let ensure = |buf: &mut Vec<f32>| {
            if buf.len() != block_size {
                buf.resize(block_size, 0.0);
            }
        };
        for i in 0..VOICES {
            ensure(&mut self.trig_in[i]);
            ensure(&mut self.voice_out[i]);
        }
        ensure(&mut self.accent_in);
        ensure(&mut self.mix_out);

        // Clear outputs
        for i in 0..block_size {
            self.mix_out[i] = 0.0;
        }
        for v in 0..VOICES {
            for i in 0..block_size {
                self.voice_out[v][i] = 0.0;
            }
        }

        let dt = 1.0 / sample_rate;

        for i in 0..block_size {
            // Triggers: threshold at ~5V
            for v in 0..VOICES {
                if self.trig_in[v][i] > 4.0 {
                    self.env_time[v] = 0.0;
                    self.env_active[v] = true;
                    if v == 0 {
                        self.kick_phase = 0.0;
                    }
                    if v == 1 {
                        self.snare_phase = 0.0;
                    }
                    if v == 4 {
                        self.clap_phase = 0.0;
                    }
                    if (6..=8).contains(&v) {
                        self.tom_phases[v - 6] = 0.0;
                    }
                    for p in 0..self.cym_phases.len() {
                        self.cym_phases[p] = 0.0;
                    }
                }
            }

            let accent = (self.accent_in[i] * 0.1).clamp(0.0, 2.0);
            let accent_gain = 1.0 + self.accent_sens * accent;

            // Kick (v=0): sine with pitch sweep + click
            if self.env_active[0] {
                let e = Self::env_ar(dt, self.env_time[0], self.kick_decay_s);
                // Sweep from 120Hz to kick_tone_hz
                let f = (120.0 - (120.0 - self.kick_tone_hz).min(100.0) * e).max(30.0);
                self.kick_phase += f * dt;
                let s = (2.0 * std::f32::consts::PI * self.kick_phase).sin();
                let click = 0.1 * self.white_noise() * (self.env_time[0] < 0.02) as i32 as f32;
                let out = (s * e + click) * accent_gain;
                self.voice_out[0][i] = out;
                self.env_time[0] += dt;
                if e < 1e-3 && self.env_time[0] > 0.01 {
                    self.env_active[0] = false;
                }
            }

            // Snare (v=1): noise + short tone
            if self.env_active[1] {
                let e = Self::env_ar(dt, self.env_time[1], self.snare_decay_s);
                self.snare_phase += 180.0 * dt; // ~180Hz tone
                let tone = (2.0 * std::f32::consts::PI * self.snare_phase).sin() * 0.3;
                let noise = 0.7 * self.white_noise();
                let out = (noise + tone) * e * accent_gain;
                self.voice_out[1][i] = out;
                self.env_time[1] += dt;
                if e < 1e-3 && self.env_time[1] > 0.01 {
                    self.env_active[1] = false;
                }
            }

            // Hats (v=2 CH, v=3 OH): bright noise with different decay
            for hv in [2usize, 3usize] {
                if self.env_active[hv] {
                    let decay =
                        if hv == 2 { self.hats_decay_s * 0.6 } else { self.hats_decay_s }.max(0.01);
                    let e = Self::env_ar(dt, self.env_time[hv], decay);
                    // crude hipass-like by differencing
                    let n = self.white_noise();
                    let out = (n) * e * accent_gain;
                    self.voice_out[hv][i] = out;
                    self.env_time[hv] += dt;
                    if e < 1e-3 && self.env_time[hv] > 0.01 {
                        self.env_active[hv] = false;
                    }
                }
            }

            // Clap (v=4): short bursts of noise
            if self.env_active[4] {
                let e = Self::env_ar(dt, self.env_time[4], self.clap_decay_s);
                let burst = ((self.env_time[4] * 30.0).sin().abs() > 0.8) as i32 as f32; // pseudo bursts
                let out = 0.9 * self.white_noise() * burst * e * accent_gain;
                self.voice_out[4][i] = out;
                self.env_time[4] += dt;
                if e < 1e-3 && self.env_time[4] > 0.01 {
                    self.env_active[4] = false;
                }
            }

            // Cymbal (v=5): sum of metallic partials
            if self.env_active[5] {
                let e = Self::env_ar(dt, self.env_time[5], self.cym_decay_s);
                let mut sum = 0.0;
                let freqs = [400.0, 560.0, 800.0, 1200.0, 1600.0, 2200.0];
                for (k, f) in freqs.iter().enumerate() {
                    self.cym_phases[k] += *f * dt;
                    sum += (2.0 * std::f32::consts::PI * self.cym_phases[k]).sin();
                }
                let out = 0.15 * sum * e * accent_gain;
                self.voice_out[5][i] = out;
                self.env_time[5] += dt;
                if e < 1e-3 && self.env_time[5] > 0.01 {
                    self.env_active[5] = false;
                }
            }

            // Toms (v=6..8): tuned sine
            for tv in 0..3 {
                let v = 6 + tv;
                if self.env_active[v] {
                    let e = Self::env_ar(dt, self.env_time[v], self.tom_decay_s);
                    let f = [100.0, 140.0, 180.0][tv];
                    self.tom_phases[tv] += f * dt;
                    let out =
                        (2.0 * std::f32::consts::PI * self.tom_phases[tv]).sin() * e * accent_gain;
                    self.voice_out[v][i] = out;
                    self.env_time[v] += dt;
                    if e < 1e-3 && self.env_time[v] > 0.01 {
                        self.env_active[v] = false;
                    }
                }
            }

            // Mix all voices
            let mut mix = 0.0;
            for v in 0..VOICES {
                mix += self.voice_out[v][i];
            }
            self.mix_out[i] = mix * self.mix_level;
        }
    }

    fn num_inputs(&self) -> usize {
        VOICES + 1
    }
    fn num_outputs(&self) -> usize {
        VOICES + 1
    }

    fn num_params(&self) -> usize {
        10
    }

    fn hp(&self) -> usize {
        48
    }

    fn get_input_buffer(&mut self, port: usize) -> Option<&mut [f32]> {
        if port < VOICES {
            Some(&mut self.trig_in[port])
        } else if port == VOICES {
            Some(&mut self.accent_in)
        } else {
            None
        }
    }

    fn get_output_buffer(&mut self, port: usize) -> Option<&mut [f32]> {
        if port == 0 {
            Some(&mut self.mix_out)
        } else if (1..=VOICES).contains(&port) {
            Some(&mut self.voice_out[port - 1])
        } else {
            None
        }
    }

    fn get_param(&self, p: usize) -> f32 {
        match p {
            0 => self.mix_level,
            1 => self.accent_sens,
            2 => self.kick_tone_hz,
            3 => self.kick_decay_s,
            4 => self.snare_decay_s,
            5 => self.hats_decay_s,
            6 => self.clap_decay_s,
            7 => self.cym_decay_s,
            8 => self.tom_decay_s,
            9 => self.hats_tone,
            _ => 0.0,
        }
    }

    fn set_param(&mut self, p: usize, v: f32) {
        match p {
            0 => self.mix_level = v,
            1 => self.accent_sens = v,
            2 => self.kick_tone_hz = v,
            3 => self.kick_decay_s = v,
            4 => self.snare_decay_s = v,
            5 => self.hats_decay_s = v,
            6 => self.clap_decay_s = v,
            7 => self.cym_decay_s = v,
            8 => self.tom_decay_s = v,
            9 => self.hats_tone = v,
            _ => {}
        }
    }

    fn param_name(&self, p: usize) -> String {
        match p {
            0 => "Mix Level".to_string(),
            1 => "Accent Sensitivity".to_string(),
            2 => "Kick Tone".to_string(),
            3 => "Kick Decay".to_string(),
            4 => "Snare Decay".to_string(),
            5 => "Hi-Hats Decay".to_string(),
            6 => "Clap Decay".to_string(),
            7 => "Cymbal Decay".to_string(),
            8 => "Tom Decay".to_string(),
            9 => "Hi-Hats Tone".to_string(),
            _ => format!("{}", p),
        }
    }

    fn param_range(&self, p: usize) -> std::ops::RangeInclusive<f32> {
        match p {
            0 => 0.0..=1.0,        // Mix Level
            1 => 0.0..=1.0,        // Accent Sens
            2 => 30.0..=120.0,     // Kick Tone
            3 => 0.02..=1.5,       // Kick Decay
            4 => 0.05..=1.2,       // Snare Decay
            5 => 0.01..=1.0,       // Hats Decay
            6 => 0.1..=1.2,        // Clap Decay
            7 => 0.2..=2.5,        // Cym Decay
            8 => 0.1..=1.5,        // Tom Decay
            9 => 5000.0..=12000.0, // Hats Tone
            _ => 0.0..=1.0,
        }
    }
}

#[cfg(test)]
#[path = "dr909.test.rs"]
mod tests;
