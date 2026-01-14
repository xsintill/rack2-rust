use super::*;
use rack2_core::graph::Graph;
use rack2_core::patch::Patch;
use rack2_engine::Engine;
use tempfile::TempDir;

fn create_engine() -> Engine {
    Engine::new(Graph::default(), Patch::default())
}

#[test]
fn test_project_manager_paths() {
    let mut pm = ProjectManager::new();
    let temp_dir = TempDir::new().unwrap();
    pm.user_dir_override = Some(temp_dir.path().to_path_buf());

    assert!(pm.get_user_dir().is_some());
    assert!(pm.get_template_path().is_some());
    assert!(pm.get_autosave_path().is_some());
}

#[test]
fn test_load_patch_success() {
    let mut pm = ProjectManager::new();
    let mut engine = create_engine();
    let mut settings = AppSettings::default();

    let temp_dir = TempDir::new().unwrap();
    pm.user_dir_override = Some(temp_dir.path().to_path_buf());

    let patch_path = temp_dir.path().join("test.rack");
    let patch = Patch::default();
    let json = serde_json::to_string(&patch).unwrap();
    fs::write(&patch_path, json).unwrap();

    let result = pm.load_patch(patch_path.clone(), &mut engine, &mut settings);
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), "Loaded patch");
    assert_eq!(pm.current_path, Some(patch_path));
    assert!(!pm.is_dirty);
}

#[test]
fn test_load_patch_fail() {
    let mut pm = ProjectManager::new();
    let mut engine = create_engine();
    let mut settings = AppSettings::default();

    let result = pm.load_patch(PathBuf::from("nonexistent.rack"), &mut engine, &mut settings);
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), "Failed to read file");
}

#[test]
fn test_save_autosave() {
    let mut pm = ProjectManager::new();
    let engine = create_engine();

    let temp_dir = TempDir::new().unwrap();
    pm.user_dir_override = Some(temp_dir.path().to_path_buf());

    pm.save_autosave(&engine);

    let autosave_path = temp_dir.path().join("autosave.rack");
    assert!(autosave_path.exists());
}
