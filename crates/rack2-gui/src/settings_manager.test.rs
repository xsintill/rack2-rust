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
