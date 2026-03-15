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
    
    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_settings_save_and_load() {
    use crate::settings_manager::AppSettings;
    
    let temp_dir = std::env::temp_dir().join("rack2_test_settings_save");
    let _ = std::fs::create_dir_all(&temp_dir);
    let settings_path = temp_dir.join("settings.json");
    
    let mut settings = AppSettings::default();
    settings.cable_tension = 0.8;
    settings.cable_opacity = 0.2;
    settings.show_tooltips = false;
    
    // Save
    settings.save(Some(&temp_dir));
    
    // Load
    let loaded = AppSettings::load_from_path(&settings_path);
    assert_eq!(loaded.cable_tension, 0.8);
    assert_eq!(loaded.cable_opacity, 0.2);
    assert!(!loaded.show_tooltips);
    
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
