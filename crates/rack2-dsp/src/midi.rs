use crossbeam_channel::{unbounded, Receiver, Sender};
use once_cell::sync::Lazy;
use rack2_plugin_api::Module;

// Global MIDI Bus
pub static MIDI_BUS: Lazy<(Sender<MidiMessage>, Receiver<MidiMessage>)> = Lazy::new(unbounded);

#[derive(Clone, Copy, Debug)]
pub enum MidiMessage {
    NoteOn { note: u8, velocity: u8 },
    NoteOff { note: u8 },
    Cc { cc: u8, value: u8 },
    PitchBend { value: u16 },
}

impl MidiMessage {
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.is_empty() {
            return None;
        }
        let status = bytes[0] & 0xF0;
        
        match status {
            0x90 => {
                if bytes.len() >= 3 {
                    Some(MidiMessage::NoteOn { note: bytes[1], velocity: bytes[2] })
                } else {
                    None
                }
            }
            0x80 => {
                if bytes.len() >= 3 {
                    Some(MidiMessage::NoteOff { note: bytes[1] })
                } else {
                    None
                }
            }
            0xB0 => {
                if bytes.len() >= 3 {
                    Some(MidiMessage::Cc { cc: bytes[1], value: bytes[2] })
                } else {
                    None
                }
            }
            0xE0 => {
                 if bytes.len() >= 3 {
                    let lsb = bytes[1] as u16;
                    let msb = bytes[2] as u16;
                    Some(MidiMessage::PitchBend { value: (msb << 7) | lsb })
                } else {
                    None
                }
            }
            _ => None
        }
    }
}

pub struct MidiInput {
    // Outputs
    cv_output: Vec<f32>,   // 1V/Oct
    gate_output: Vec<f32>, // 0-10V
    vel_output: Vec<f32>,  // 0-10V

    // State
    current_note: Option<u8>,
    velocity: f32,
    last_cv: f32,

    // We clone the receiver for each module instance?
    // No, MPMC is supported by crossbeam but Receiver is single consumer.
    // We need a bus where all modules receive all messages?
    // Or just one MIDI input module consumes?
    // For now, let's assume ONE MidiInput module consumes.
    // If we have multiple, they will steal messages.
    // To support multiple, we'd need a broadcast channel (bus).
    // crossbeam-channel is MPMC but "Single message is consumed by one receiver".
    // We want "Single message is consumed by ALL receivers" -> Broadcast.
    // Since we don't have `bus` crate, let's just stick to single MidiInput module for now.
    receiver: Receiver<MidiMessage>,
}

impl Default for MidiInput {
    fn default() -> Self {
        Self::new()
    }
}

impl MidiInput {
    pub fn new() -> Self {
        Self {
            cv_output: vec![0.0; 64],
            gate_output: vec![0.0; 64],
            vel_output: vec![0.0; 64],
            current_note: None,
            velocity: 0.0,
            last_cv: 0.0,
            receiver: MIDI_BUS.1.clone(),
        }
    }
}

impl Module for MidiInput {
    fn name(&self) -> &str {
        "MidiInput"
    }

    fn process_block(&mut self, block_size: usize, _sample_rate: f32) {
        if self.cv_output.len() != block_size {
            self.cv_output.resize(block_size, 0.0);
            self.gate_output.resize(block_size, 0.0);
            self.vel_output.resize(block_size, 0.0);
        }

        // Process all pending MIDI events
        while let Ok(msg) = self.receiver.try_recv() {
            match msg {
                MidiMessage::NoteOn { note, velocity } => {
                    if velocity > 0 {
                        self.current_note = Some(note);
                        // Velocity 0-127 -> 0-10V
                        self.velocity = (velocity as f32 / 127.0) * 10.0;

                        // Update last_cv immediately
                        let note_f = note as f32;
                        self.last_cv = (note_f - 60.0) / 12.0;
                    } else {
                        // Note off (vel 0)
                        if self.current_note == Some(note) {
                            self.current_note = None;
                        }
                    }
                }
                MidiMessage::NoteOff { note } => {
                    if self.current_note == Some(note) {
                        self.current_note = None;
                    }
                }
                _ => {}
            }
        }

        // Fill buffers based on state
        let gate = if self.current_note.is_some() { 10.0 } else { 0.0 };
        // Use last_cv (which holds the current note's CV or the released note's CV)
        let cv = self.last_cv;

        for i in 0..block_size {
            self.gate_output[i] = gate;
            self.vel_output[i] = self.velocity;
            self.cv_output[i] = cv;
        }
    }

    fn num_inputs(&self) -> usize {
        0
    }

    fn get_input_buffer(&mut self, _port: usize) -> Option<&mut [f32]> {
        None
    }

    fn num_outputs(&self) -> usize {
        3 // CV, Gate, Velocity
    }

    fn get_output_buffer(&mut self, port: usize) -> Option<&mut [f32]> {
        match port {
            0 => Some(&mut self.cv_output),
            1 => Some(&mut self.gate_output),
            2 => Some(&mut self.vel_output),
            _ => None,
        }
    }

    // ... params ...
    fn num_params(&self) -> usize {
        0
    }
    fn get_param(&self, _param: usize) -> f32 {
        0.0
    }
    fn set_param(&mut self, _param: usize, _value: f32) {}
}

#[cfg(test)]
#[path = "midi.test.rs"]
mod tests;
