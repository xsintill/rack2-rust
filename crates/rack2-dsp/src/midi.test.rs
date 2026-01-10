use super::*;
use rack2_plugin_api::Module;

#[test]
fn test_midi_message_from_bytes() {
    // NoteOn: 0x90, note, vel
    let msg = MidiMessage::from_bytes(&[0x90, 60, 100]).unwrap();
    if let MidiMessage::NoteOn { note, velocity } = msg {
        assert_eq!(note, 60);
        assert_eq!(velocity, 100);
    } else {
        panic!("Expected NoteOn");
    }

    // NoteOn short
    assert!(MidiMessage::from_bytes(&[0x90, 60]).is_none());

    // NoteOff: 0x80, note, vel (vel ignored in struct but present in bytes)
    let msg = MidiMessage::from_bytes(&[0x80, 60, 0]).unwrap();
    if let MidiMessage::NoteOff { note } = msg {
        assert_eq!(note, 60);
    } else {
        panic!("Expected NoteOff");
    }

    // CC: 0xB0, cc, val
    let msg = MidiMessage::from_bytes(&[0xB0, 7, 127]).unwrap();
    if let MidiMessage::Cc { cc, value } = msg {
        assert_eq!(cc, 7);
        assert_eq!(value, 127);
    } else {
        panic!("Expected Cc");
    }

    // PitchBend: 0xE0, lsb, msb
    // value = (msb << 7) | lsb
    let msg = MidiMessage::from_bytes(&[0xE0, 0x00, 0x40]).unwrap(); // Center: 0x4000 = 8192
    if let MidiMessage::PitchBend { value } = msg {
        assert_eq!(value, 8192);
    } else {
        panic!("Expected PitchBend");
    }

    // Empty
    assert!(MidiMessage::from_bytes(&[]).is_none());

    // Unknown status
    assert!(MidiMessage::from_bytes(&[0xF0]).is_none());

    // Malformed messages (short)
    assert!(MidiMessage::from_bytes(&[0x90, 60]).is_none()); // NoteOn short
    assert!(MidiMessage::from_bytes(&[0x80, 60]).is_none()); // NoteOff short
    assert!(MidiMessage::from_bytes(&[0xB0, 7]).is_none()); // Cc short
    assert!(MidiMessage::from_bytes(&[0xE0, 0]).is_none()); // PitchBend short
}

#[test]
fn test_midi_input_edge_cases() {
    let mut module = MidiInput::new();
    let block_size = 64;
    let sample_rate = 44100.0;

    // NoteOff for non-playing note
    MIDI_BUS.0.send(MidiMessage::NoteOff { note: 70 }).unwrap();
    module.process_block(block_size, sample_rate);

    // NoteOn vel 0 for non-playing note
    MIDI_BUS.0.send(MidiMessage::NoteOn { note: 70, velocity: 0 }).unwrap();
    module.process_block(block_size, sample_rate);

    // CC message (should be ignored by current implementation logic but processed in loop)
    MIDI_BUS.0.send(MidiMessage::Cc { cc: 1, value: 127 }).unwrap();
    module.process_block(block_size, sample_rate);

    // PitchBend (ignored)
    MIDI_BUS.0.send(MidiMessage::PitchBend { value: 8192 }).unwrap();
    module.process_block(block_size, sample_rate);
}

#[test]
fn test_midi_input_basics() {
    let mut module = MidiInput::new();
    assert_eq!(module.name(), "MidiInput");
    assert_eq!(module.num_inputs(), 0);
    assert_eq!(module.num_outputs(), 3);
    assert_eq!(module.num_params(), 0);

    assert!(module.get_output_buffer(0).is_some()); // CV
    assert!(module.get_output_buffer(1).is_some()); // Gate
    assert!(module.get_output_buffer(2).is_some()); // Vel
    assert!(module.get_output_buffer(3).is_none());
}

#[test]
fn test_midi_input_process() {
    let mut module = MidiInput::new();
    let block_size = 64;
    let sample_rate = 44100.0;

    // Send NoteOn
    // We need to send to the global bus sender
    // MIDI_BUS is (Sender, Receiver)
    MIDI_BUS.0.send(MidiMessage::NoteOn { note: 60, velocity: 127 }).unwrap();

    module.process_block(block_size, sample_rate);

    // Note 60 is C4 -> 0V?
    // (60 - 60) / 12 = 0.0
    {
        let cv_out = module.get_output_buffer(0).unwrap();
        assert_eq!(cv_out[0], 0.0);
    }

    // Gate should be high (10V)
    {
        let gate_out = module.get_output_buffer(1).unwrap();
        assert_eq!(gate_out[0], 10.0);
    }

    // Velocity 127 -> 10V
    {
        let vel_out = module.get_output_buffer(2).unwrap();
        assert_eq!(vel_out[0], 10.0);
    }

    // Send NoteOff
    MIDI_BUS.0.send(MidiMessage::NoteOff { note: 60 }).unwrap();

    module.process_block(block_size, sample_rate);

    let gate_out = module.get_output_buffer(1).unwrap();

    // Gate should be low
    assert_eq!(gate_out[0], 0.0);

    // NoteOn velocity 0 treated as NoteOff
    MIDI_BUS.0.send(MidiMessage::NoteOn { note: 60, velocity: 0 }).unwrap();
    // But first we need a NoteOn to make it active?
    // Wait, if velocity is 0, it clears current_note if matches.

    // Set note on first
    MIDI_BUS.0.send(MidiMessage::NoteOn { note: 60, velocity: 64 }).unwrap();
    module.process_block(block_size, sample_rate);
    let gate_out = module.get_output_buffer(1).unwrap();
    assert_eq!(gate_out[0], 10.0);

    // Now NoteOn vel 0
    MIDI_BUS.0.send(MidiMessage::NoteOn { note: 60, velocity: 0 }).unwrap();
    module.process_block(block_size, sample_rate);
    let gate_out = module.get_output_buffer(1).unwrap();
    assert_eq!(gate_out[0], 0.0);
}

#[test]
fn test_midi_coverage_completion() {
    // 1. Default implementation
    let mut module = MidiInput::default();
    assert_eq!(module.name(), "MidiInput");

    // 2. Input buffer (always None)
    assert!(module.get_input_buffer(0).is_none());

    // 3. Params (no params)
    assert_eq!(module.get_param(0), 0.0);
    module.set_param(0, 1.0); // Should do nothing

    // 4. Resize buffers
    // Default size in new() is 64. Use 128 to trigger resize.
    let block_size = 128;
    let sample_rate = 44100.0;
    module.process_block(block_size, sample_rate);

    // Verify resize happened
    assert_eq!(module.get_output_buffer(0).unwrap().len(), 128);
    assert_eq!(module.get_output_buffer(1).unwrap().len(), 128);
    assert_eq!(module.get_output_buffer(2).unwrap().len(), 128);

    // 5. MidiMessage traits (Clone, Copy, Debug)
    let msg = MidiMessage::NoteOn { note: 60, velocity: 100 };
    let _msg_clone = msg.clone();
    let _msg_copy = msg; // Copy
    let debug_str = format!("{:?}", msg);
    assert!(debug_str.contains("NoteOn"));
}
