#[test]
fn test_settings_load_invalid() {
    use crate::settings_manager::AppSettings;
    use std::io::Write;
    
    let temp_dir = std::env::temp_dir().join("rack2_test_settings_invalid");
    let _ = std::fs::create_dir_all(&temp_dir);
    let settings_path = temp_dir.join("settings.json");
    
    {
        let mut file = std::fs::File::create(&settings_path).unwrap();
        writeln!(file, "invalid json").unwrap();
    }
    
    let settings = AppSettings::load_from_path(&settings_path);
    // Should be default
    assert_eq!(settings.cable_opacity, 0.5);
    assert_eq!(settings.rack_brightness, 1.0);
    
    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_settings_knob_mode() {
    use crate::settings_manager::{AppSettings, KnobMode};
    
    // Test default
    let default_settings = AppSettings::default();
    assert_eq!(default_settings.knob_mode, KnobMode::Linear);
    
    // Test serialization
    let temp_dir = std::env::temp_dir().join("rack2_test_settings_knob");
    let _ = std::fs::create_dir_all(&temp_dir);
    let settings_path = temp_dir.join("settings.json");
    
    let settings = AppSettings {
        knob_mode: KnobMode::RotaryRelative,
        ..Default::default()
    };
    settings.save(Some(&temp_dir));
    
    let loaded = AppSettings::load_from_path(&settings_path);
    assert_eq!(loaded.knob_mode, KnobMode::RotaryRelative);
    
    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_settings_save_and_load() {
    use crate::settings_manager::AppSettings;
    
    let temp_dir = std::env::temp_dir().join("rack2_test_settings_save");
    let _ = std::fs::create_dir_all(&temp_dir);
    let settings_path = temp_dir.join("settings.json");
    
    let settings = AppSettings {
        cable_tension: 0.8,
        cable_opacity: 0.2,
        show_tooltips: false,
        rack_brightness: 0.7,
        ..Default::default()
    };
    
    // Save
    settings.save(Some(&temp_dir));
    
    // Load
    let loaded = AppSettings::load_from_path(&settings_path);
    assert_eq!(loaded.cable_tension, 0.8);
    assert_eq!(loaded.cable_opacity, 0.2);
    assert!(!loaded.show_tooltips);
    assert_eq!(loaded.rack_brightness, 0.7);
    
    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_settings_recent_files() {
    use crate::settings_manager::AppSettings;
    use std::path::PathBuf;
    
    let temp_dir = std::env::temp_dir().join("rack2_test_settings_recent");
    let _ = std::fs::create_dir_all(&temp_dir);
    
    let mut settings = AppSettings::default();
    
    // Add 15 files
    for i in 0..15 {
        settings.add_recent_file(PathBuf::from(format!("file_{}.vcv", i)), Some(&temp_dir));
    }
    
    // Should cap at 10
    assert_eq!(settings.recent_files.len(), 10);
    // Latest should be at 0 (file_14)
    assert_eq!(settings.recent_files[0], PathBuf::from("file_14.vcv"));
    
    // Add duplicate
    settings.add_recent_file(PathBuf::from("file_14.vcv"), Some(&temp_dir));
    assert_eq!(settings.recent_files.len(), 10);
    assert_eq!(settings.recent_files[0], PathBuf::from("file_14.vcv"));
    
    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_settings_apply_theme() {
    use crate::settings_manager::AppSettings;
    use eframe::egui;
    
    let ctx = egui::Context::default();
    
    AppSettings::apply_theme(&ctx, "light");
    // Can't easily verify visuals content without deep inspection, but it executes the code
    
    AppSettings::apply_theme(&ctx, "hcdark");
    
    AppSettings::apply_theme(&ctx, "unknown");
}

#[test]
fn test_settings_paths() {
    use crate::settings_manager::AppSettings;
    use std::path::PathBuf;
    
    // Test get_user_dir with override
    let override_path = PathBuf::from("/tmp/override");
    assert_eq!(AppSettings::get_user_dir(Some(&override_path)), Some(override_path.clone()));
    
    // Test get_settings_path with override
    assert_eq!(AppSettings::get_settings_path(Some(&override_path)), Some(override_path.join("settings.json")));
    
    // Test default user dir (might be None in some envs, but usually Some)
    // Just verify it doesn't panic
    let _ = AppSettings::get_default_user_dir();
    let _ = AppSettings::get_default_settings_path();
}

#[test]
fn test_settings_load_default() {
    use crate::settings_manager::AppSettings;
    // Just execute load() to cover it
    let _ = AppSettings::load();
}

#[test]
fn test_settings_partial_load() {
    use crate::settings_manager::AppSettings;
    use std::io::Write;
    
    let temp_dir = std::env::temp_dir().join("rack2_test_settings_partial");
    let _ = std::fs::create_dir_all(&temp_dir);
    let settings_path = temp_dir.join("settings.json");
    
    {
        let mut file = std::fs::File::create(&settings_path).unwrap();
        // Only provide ui_scale, others should use defaults
        writeln!(file, r#"{{"ui_scale": 2.0}}"#).unwrap();
    }
    
    let settings = AppSettings::load_from_path(&settings_path);
    assert_eq!(settings.ui_scale, 2.0);
    // Defaults
    assert_eq!(settings.cable_opacity, 0.5);
    assert_eq!(settings.cable_tension, 0.5);
    assert_eq!(settings.rack_brightness, 1.0);
    assert!(settings.show_tooltips);
    
    let _ = std::fs::remove_dir_all(&temp_dir);
}
#[test]
fn test_prefer_dark_panels_persistence() {
    use crate::settings_manager::AppSettings;
    let settings = AppSettings { prefer_dark_panels: true, ..Default::default() };
    let json = serde_json::to_string(&settings).unwrap();
    println!("JSON: {}", json);
    let loaded: AppSettings = serde_json::from_str(&json).unwrap();
    assert!(loaded.prefer_dark_panels);
}
