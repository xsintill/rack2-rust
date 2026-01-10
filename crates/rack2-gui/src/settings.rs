use std::path::PathBuf;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct AppSettings {
    pub recent_files: Vec<PathBuf>,
    #[serde(default)]
    pub ui_scale: f32,
    #[serde(default = "default_frame_rate")]
    pub frame_rate_limit: f32,
    #[serde(default = "default_ui_theme")]
    pub ui_theme: String,
    #[serde(default = "default_show_tooltips")]
    pub show_tooltips: bool,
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
            ui_scale: 0.0,
            frame_rate_limit: 60.0,
            ui_theme: "dark".to_string(),
            show_tooltips: true,
        }
    }
}

#[cfg(test)]
#[path = "settings.test.rs"]
mod tests;
