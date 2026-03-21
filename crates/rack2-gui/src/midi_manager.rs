use midir::{Ignore, MidiInput, MidiInputConnection};
use rack2_dsp::midi::{MidiMessage, MIDI_BUS};

pub struct MidiManager {
    _midi_in: Option<MidiInputConnection<()>>,
    pub port_name: String,
}

impl Default for MidiManager {
    fn default() -> Self {
        Self { _midi_in: None, port_name: "None".to_string() }
    }
}

impl MidiManager {
    #[allow(dead_code)]
    pub fn new() -> Self {
        let mut midi_in_conn = None;
        let mut midi_port_name;

        match MidiInput::new("Rack2Rust Midi Input") {
            Ok(mut midi_in) => {
                midi_in.ignore(Ignore::None);
                let ports = midi_in.ports();
                if let Some(port) = ports.first() {
                    midi_port_name = midi_in.port_name(port).unwrap_or("Unknown".to_string());
                    match midi_in.connect(
                        port,
                        "rack2-rust-input",
                        move |_stamp, message, _| {
                            if let Some(msg) = MidiMessage::from_bytes(message) {
                                let _ = MIDI_BUS.0.send(msg);
                            }
                        },
                        (),
                    ) {
                        Ok(conn) => {
                            println!("MIDI connected to {}", midi_port_name);
                            midi_in_conn = Some(conn);
                        }
                        Err(e) => {
                            eprintln!("MIDI connect error: {}", e);
                            midi_port_name = format!("Error: {}", e);
                        }
                    }
                } else {
                    midi_port_name = "No MIDI ports".to_string();
                }
            }
            Err(e) => {
                eprintln!("MIDI init error: {}", e);
                midi_port_name = format!("Error: {}", e);
            }
        }

        Self { _midi_in: midi_in_conn, port_name: midi_port_name }
    }
}
