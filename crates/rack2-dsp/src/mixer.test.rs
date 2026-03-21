use super::*;

#[test]
fn test_mixer_default() {
    let mixer = Mixer::default();
    assert_eq!(mixer.name(), "Mixer");
    assert_eq!(mixer.hp(), 40);
    assert_eq!(mixer.num_inputs(), 32);
    assert_eq!(mixer.num_outputs(), 2);
    assert_eq!(mixer.num_params(), 32);
    assert_eq!(mixer.num_lights(), 32);
}

#[test]
fn test_mixer_basic_routing() {
    let mut mixer = Mixer::new();
    
    // Send 1.0 to L and 2.0 to R of channel 0
    if let Some(buf) = mixer.get_input_buffer(0) {
        buf.fill(1.0);
    }
    if let Some(buf) = mixer.get_input_buffer(8) {
        buf.fill(2.0);
    }
    
    mixer.process_block(64, 44100.0);
    
    let l_out = mixer.get_output_buffer(0).unwrap();
    assert!(l_out[0] > 0.0);
    let l_val = l_out[0];
    
    let r_out = mixer.get_output_buffer(1).unwrap();
    assert!(r_out[0] > 0.0);
    let r_val = r_out[0];
    
    // R val should be greater than L val because input was higher
    assert!(r_val > l_val);
}

#[test]
fn test_mixer_mute() {
    let mut mixer = Mixer::new();
    
    if let Some(buf) = mixer.get_input_buffer(0) {
        buf.fill(1.0);
    }
    
    // Mute channel 0
    mixer.set_param(16, 1.0); // Mute button press
    assert_eq!(mixer.get_param(16), 1.0);
    
    mixer.process_block(64, 44100.0);
    
    let l_out = mixer.get_output_buffer(0).unwrap();
    assert_eq!(l_out[0], 0.0);
}

#[test]
fn test_mixer_solo() {
    let mut mixer = Mixer::new();
    
    if let Some(buf) = mixer.get_input_buffer(0) {
        buf.fill(1.0);
    }
    if let Some(buf) = mixer.get_input_buffer(1) {
        buf.fill(1.0);
    }
    
    // Solo channel 0
    mixer.set_param(24, 1.0); // Solo button press
    assert_eq!(mixer.get_param(24), 1.0);
    
    mixer.process_block(64, 44100.0);
    
    // Since channel 0 is soloed, channel 1 should be muted. But wait, we didn't add signal to channel 0 to test channel 1 being muted.
    // Channel 0 has signal, so output should be > 0.
    let l_out = mixer.get_output_buffer(0).unwrap();
    assert!(l_out[0] > 0.0);
    
    // Now check channel 1 only
    if let Some(buf) = mixer.get_input_buffer(0) {
        buf.fill(0.0);
    }
    mixer.process_block(64, 44100.0);
    let l_out2 = mixer.get_output_buffer(0).unwrap();
    assert_eq!(l_out2[0], 0.0); // Channel 1 signal shouldn't make it through
}

#[test]
fn test_mixer_cv_pan_vol() {
    let mut mixer = Mixer::new();
    
    if let Some(buf) = mixer.get_input_buffer(0) {
        buf.fill(1.0);
    }
    if let Some(buf) = mixer.get_input_buffer(8) {
        buf.fill(1.0);
    }
    
    // Hard pan right via param
    mixer.set_param(8, 1.0); // Pan to 1.0
    mixer.process_block(64, 44100.0);
    let l_out = mixer.get_output_buffer(0).unwrap()[0];
    let r_out = mixer.get_output_buffer(1).unwrap()[0];
    assert!(l_out < 0.001); // almost zero
    assert!(r_out > 0.0);
    
    // Hard pan left via CV
    mixer.set_param(8, 0.5); // Reset pan to center
    if let Some(buf) = mixer.get_input_buffer(24) { // Pan CV channel 0
        buf.fill(-5.0); // -5V means -0.5 to total pan, so total pan = 0.0 (Hard left)
    }
    mixer.process_block(64, 44100.0);
    let l_out2 = mixer.get_output_buffer(0).unwrap()[0];
    let r_out2 = mixer.get_output_buffer(1).unwrap()[0];
    assert!(l_out2 > 0.0);
    assert!(r_out2 < 0.001); // almost zero
}

#[test]
fn test_mixer_labels() {
    let mut mixer = Mixer::new();
    assert_eq!(mixer.get_string_param(0), "CH 1");
    mixer.set_string_param(0, "Kick".to_string());
    assert_eq!(mixer.get_string_param(0), "Kick");
    assert_eq!(mixer.get_string_param(99), "");
}

#[test]
fn test_mixer_lights() {
    let mut mixer = Mixer::new();
    
    if let Some(buf) = mixer.get_input_buffer(0) {
        buf.fill(1.0);
    }
    if let Some(buf) = mixer.get_input_buffer(8) {
        buf.fill(1.0);
    }
    mixer.process_block(64, 44100.0);
    
    assert!(mixer.get_light(0) > 0.0); // L meter
    assert!(mixer.get_light(8) > 0.0); // R meter
    
    mixer.set_param(16, 1.0); // Mute
    assert_eq!(mixer.get_light(16), 1.0); // Mute light
    
    mixer.set_param(24, 1.0); // Solo
    assert_eq!(mixer.get_light(24), 1.0); // Solo light
    
    assert_eq!(mixer.get_light(99), 0.0);
}

#[test]
fn test_mixer_param_range() {
    let mixer = Mixer::new();
    assert_eq!(mixer.param_range(0), 0.0..=1.0);
    assert_eq!(mixer.param_range(8), 0.0..=1.0);
    assert_eq!(mixer.param_range(16), 0.0..=1.0);
}

#[test]
fn test_mixer_invalid_ports() {
    let mut mixer = Mixer::new();
    assert!(mixer.get_input_buffer(99).is_none());
    assert!(mixer.get_output_buffer(99).is_none());
}
