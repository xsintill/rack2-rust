use crate::settings_manager::AppSettings;
use rack2_engine::Engine;
use std::fs;
use std::path::PathBuf;

pub struct ProjectManager {
    pub current_path: Option<PathBuf>,
    pub is_dirty: bool,
    pub user_dir_override: Option<PathBuf>,
    pub last_autosave: f64,
}

impl Default for ProjectManager {
    fn default() -> Self {
        Self { current_path: None, is_dirty: false, user_dir_override: None, last_autosave: 0.0 }
    }
}

impl ProjectManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_user_dir(&self) -> Option<PathBuf> {
        AppSettings::get_user_dir(self.user_dir_override.as_ref())
    }

    #[allow(dead_code)]
    pub fn get_default_template_path() -> Option<PathBuf> {
        AppSettings::get_default_user_dir().map(|dir| dir.join("template.rack"))
    }

    pub fn get_template_path(&self) -> Option<PathBuf> {
        self.get_user_dir().map(|dir| dir.join("template.rack"))
    }

    #[allow(dead_code)]
    pub fn get_default_autosave_path() -> Option<PathBuf> {
        AppSettings::get_default_user_dir().map(|dir| dir.join("autosave.rack"))
    }

    pub fn get_autosave_path(&self) -> Option<PathBuf> {
        self.get_user_dir().map(|dir| dir.join("autosave.rack"))
    }

    pub fn load_patch(
        &mut self,
        path: PathBuf,
        engine: &mut Engine,
        settings: &mut AppSettings,
    ) -> Result<String, String> {
        engine.clear();

        match fs::read_to_string(&path) {
            Ok(content) => {
                if rack2_loader::load_from_json(&content, engine).is_ok() {
                    self.current_path = Some(path.clone());
                    self.is_dirty = false;
                    settings.add_recent_file(path, self.user_dir_override.as_ref());
                    Ok("Loaded patch".to_string())
                } else {
                    Err("Failed to parse patch".to_string())
                }
            }
            Err(_) => Err("Failed to read file".to_string()),
        }
    }

    pub fn import_selection(
        &mut self,
        path: PathBuf,
        engine: &mut Engine,
    ) -> Result<String, String> {
        match fs::read_to_string(&path) {
            Ok(content) => {
                // Find max row to place imported modules below existing ones
                let mut max_row = 0;
                let mut max_height_in_last_row = 0;

                for (r, _) in engine.module_positions.iter() {
                    if *r > max_row {
                        max_row = *r;
                        max_height_in_last_row = 1;
                    } else if *r == max_row {
                        max_height_in_last_row = 1;
                    }
                }

                let start_row = if engine.modules().is_empty() {
                    0
                } else {
                    max_row + max_height_in_last_row + 1
                };

                if rack2_loader::load_from_json_offset(&content, engine, start_row, 0).is_ok() {
                    self.is_dirty = true;
                    Ok("Imported selection".to_string())
                } else {
                    Err("Failed to parse selection".to_string())
                }
            }
            Err(_) => Err("Failed to read selection file".to_string()),
        }
    }

    pub fn save_autosave(&self, engine: &Engine) {
        if let Some(path) = self.get_autosave_path() {
            let patch = engine.to_patch();
            if let Ok(json) = serde_json::to_string_pretty(&patch) {
                let _ = fs::write(path, json);
            }
        }
    }

    #[allow(dead_code)]
    pub fn load_startup_state(&mut self, engine: &mut Engine, settings: &AppSettings) -> String {
        // Try to load autosave first
        if let Some(autosave_path) = Self::get_default_autosave_path() {
            if autosave_path.exists() {
                if let Ok(content) = fs::read_to_string(&autosave_path) {
                    if rack2_loader::load_from_json(&content, engine).is_ok() {
                        // Check if autosave matches the last recent file
                        if let Some(last_file) = settings.recent_files.first() {
                            self.current_path = Some(last_file.clone());
                            if let Ok(file_content) = fs::read_to_string(last_file) {
                                if content != file_content {
                                    self.is_dirty = true;
                                    return "Restored unsaved changes".to_string();
                                } else {
                                    self.is_dirty = false;
                                    return "Restored session".to_string();
                                }
                            } else {
                                self.is_dirty = true;
                                return "Restored session (file missing)".to_string();
                            }
                        } else {
                            self.current_path = None;
                            self.is_dirty = true;
                            return "Restored untitled session".to_string();
                        }
                    }
                }
            }
        }

        // Fallback: Try template
        if let Some(template_path) = Self::get_default_template_path() {
            if template_path.exists() {
                if let Ok(content) = fs::read_to_string(&template_path) {
                    if let Err(e) = rack2_loader::load_from_json(&content, engine) {
                        return format!("Failed to load template: {}", e);
                    } else {
                        return "Loaded template".to_string();
                    }
                }
            }
        }

        "New Patch".to_string()
    }
}

#[cfg(test)]
#[path = "project_manager.test.rs"]
mod tests;
