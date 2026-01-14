use super::*;

#[test]
fn test_default_impl() {
    let settings = AppSettings::default();
    assert!(settings.recent_files.is_empty());
    assert_eq!(settings.ui_scale, 0.0);
    assert_eq!(settings.frame_rate_limit, 60.0);
    assert_eq!(settings.ui_theme, "dark");
    assert_eq!(settings.show_tooltips, true);
}

#[test]
fn test_default_helpers() {
    assert_eq!(default_show_tooltips(), true);
    assert_eq!(default_frame_rate(), 60.0);
    assert_eq!(default_ui_theme(), "dark");
}

#[test]
fn test_recent_files_logic() {
    let mut settings = AppSettings::default();
    let path1 = PathBuf::from("test1.rack");
    let path2 = PathBuf::from("test2.rack");
    let _path3 = PathBuf::from("test3.rack");

    // We pass None for user_dir_override, which will try to save to disk.
    // In unit tests, we might want to avoid writing to real user dirs.
    // However, the function `add_recent_file` calls `save`.
    // We can't easily mock `save` without traits or more complex structure.
    // For now, we accept it might try to write, or we can check if we can mock the path.
    // If we pass a temp dir as override, it will write there.
    
    // Let's just test the vector logic by manually modifying and checking, 
    // but `add_recent_file` is the logic we want to test.
    // To avoid side effects, we can rely on `get_user_dir` using `dirs.document_dir()`.
    // A better approach for the test is to ignore the save side effect or use a temp dir.
    
    // Let's use a temp dir for override to be safe.
    let temp_dir = std::env::temp_dir().join("rack2_test_settings");
    let _ = std::fs::create_dir_all(&temp_dir);
    let override_path = Some(&temp_dir);

    settings.add_recent_file(path1.clone(), override_path);
    assert_eq!(settings.recent_files.len(), 1);
    assert_eq!(settings.recent_files[0], path1);

    settings.add_recent_file(path2.clone(), override_path);
    assert_eq!(settings.recent_files.len(), 2);
    assert_eq!(settings.recent_files[0], path2);
    assert_eq!(settings.recent_files[1], path1);

    // Test deduplication
    settings.add_recent_file(path1.clone(), override_path);
    assert_eq!(settings.recent_files.len(), 2);
    assert_eq!(settings.recent_files[0], path1);
    assert_eq!(settings.recent_files[1], path2);

    // Cleanup
    let _ = std::fs::remove_dir_all(&temp_dir);
}
