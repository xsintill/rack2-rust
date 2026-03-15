use directories::UserDirs;
use eframe::egui::{self, Color32};
use std::fs;
use std::path::PathBuf;

#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct AppSettings {
    #[serde(default)]
    pub recent_files: Vec<PathBuf>,
    #[serde(default = "default_ui_scale")]
    pub ui_scale: f32,
    #[serde(default = "default_frame_rate")]
    pub frame_rate_limit: f32,
    #[serde(default = "default_ui_theme")]
    pub ui_theme: String,
    #[serde(default = "default_show_tooltips")]
    pub show_tooltips: bool,
    #[serde(default = "default_cable_opacity")]
    pub cable_opacity: f32,
    #[serde(default = "default_cable_tension")]
    pub cable_tension: f32,
    #[serde(default = "default_rack_brightness")]
    pub rack_brightness: f32,
    #[serde(default = "default_halo_brightness")]
    pub halo_brightness: f32,
}

fn default_cable_opacity() -> f32 {
    0.5
}

fn default_cable_tension() -> f32 {
    0.5
}

fn default_ui_scale() -> f32 {
    1.0
}

fn default_rack_brightness() -> f32 {
    1.0
}

fn default_halo_brightness() -> f32 {
    0.25
}

fn default_show_tooltips() -> bool {
    true
}

fn default_frame_rate() -> f32 {
    60.0
}

fn default_ui_theme() -> String {
    "dark".to_string()
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            recent_files: Vec::new(),
            ui_scale: 1.0,
            frame_rate_limit: 60.0,
            ui_theme: "dark".to_string(),
            show_tooltips: true,
            cable_opacity: 0.5,
            cable_tension: 0.5,
            rack_brightness: 1.0,
            halo_brightness: 0.25,
        }
    }
}

impl AppSettings {
    pub fn get_default_user_dir() -> Option<PathBuf> {
        UserDirs::new()
            .map(|dirs| dirs.document_dir().unwrap_or(dirs.home_dir()).join("rack2-rust"))
    }

    pub fn get_user_dir(override_path: Option<&PathBuf>) -> Option<PathBuf> {
        if let Some(dir) = override_path {
            return Some(dir.clone());
        }
        Self::get_default_user_dir()
    }

    pub fn get_default_settings_path() -> Option<PathBuf> {
        Self::get_default_user_dir().map(|dir| dir.join("settings.json"))
    }

    pub fn get_settings_path(override_path: Option<&PathBuf>) -> Option<PathBuf> {
        Self::get_user_dir(override_path).map(|dir| dir.join("settings.json"))
    }

    pub fn load() -> Self {
        if let Some(path) = Self::get_default_settings_path() {
            return Self::load_from_path(&path);
        }
        AppSettings::default()
    }

    pub fn load_from_path(path: &PathBuf) -> Self {
        match fs::read_to_string(path) {
            Ok(content) => match serde_json::from_str(&content) {
                Ok(settings) => {
                    println!("Settings loaded from {:?}", path);
                    return settings;
                }
                Err(e) => eprintln!("Failed to parse settings from {:?}: {}", path, e),
            },
            Err(e) => eprintln!("Failed to read settings from {:?}: {}", path, e),
        }
        AppSettings::default()
    }

    pub fn save(&self, user_dir_override: Option<&PathBuf>) {
        if let Some(path) = Self::get_settings_path(user_dir_override) {
            if let Some(parent) = path.parent() {
                if let Err(e) = fs::create_dir_all(parent) {
                    eprintln!("Failed to create settings directory: {}", e);
                    return;
                }
            }

            match serde_json::to_string_pretty(self) {
                Ok(json) => {
                    if let Err(e) = fs::write(&path, json) {
                        eprintln!("Failed to write settings to {:?}: {}", path, e);
                    } else {
                        println!("Settings saved to {:?}", path);
                    }
                }
                Err(e) => eprintln!("Failed to serialize settings: {}", e),
            }
        }
    }

    pub fn add_recent_file(&mut self, path: PathBuf, user_dir_override: Option<&PathBuf>) {
        // Deduplicate: Remove if exists
        self.recent_files.retain(|p| p != &path);
        // Insert at top
        self.recent_files.insert(0, path);
        // Limit to 10
        if self.recent_files.len() > 10 {
            self.recent_files.truncate(10);
        }
        self.save(user_dir_override);
    }

    pub fn apply_theme(ctx: &egui::Context, theme: &str) {
        let visuals = match theme {
            "light" => egui::Visuals::light(),
            "hcdark" => {
                let mut v = egui::Visuals::dark();
                v.widgets.noninteractive.bg_fill = Color32::BLACK;
                v.widgets.inactive.bg_fill = Color32::from_gray(20);
                v.widgets.hovered.bg_fill = Color32::from_gray(40);
                v.widgets.active.bg_fill = Color32::from_gray(60);
                v.selection.bg_fill = Color32::from_rgb(0, 100, 255);
                v
            }
            _ => egui::Visuals::dark(),
        };
        ctx.set_visuals(visuals);
    }
}

#[cfg(test)]
#[path = "settings_manager.test.rs"]
mod tests;
