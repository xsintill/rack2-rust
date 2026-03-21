use directories::UserDirs;
use eframe::egui::{self, Color32};
use std::fs;
use std::path::PathBuf;

#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Debug)]
pub enum KnobMode {
    Linear,
    RotaryAbsolute,
    RotaryRelative,
}

fn default_knob_mode() -> KnobMode {
    KnobMode::Linear
}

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
    #[serde(default = "default_cable_colors")]
    pub cable_colors: Vec<String>,
    #[serde(default)]
    pub cable_labels: Vec<String>,
    #[serde(default = "default_cable_auto_rotate")]
    pub cable_auto_rotate: bool,
    #[serde(default = "default_lock_cursor_while_dragging")]
    pub lock_cursor_while_dragging: bool,
    #[serde(default = "default_knob_mode")]
    pub knob_mode: KnobMode,
    #[serde(default = "default_knob_scroll")]
    pub knob_scroll: bool,
    #[serde(default = "default_knob_scroll_sensitivity")]
    pub knob_scroll_sensitivity: f32,
    #[serde(default = "default_lock_modules")]
    pub lock_modules: bool,
    #[serde(default = "default_smart_rearrange")]
    pub smart_rearrange: bool,
    #[serde(default = "default_prefer_dark_panels")]
    pub prefer_dark_panels: bool,
    #[serde(default = "default_mouse_wheel_zoom")]
    pub mouse_wheel_zoom: bool,
    #[serde(skip)]
    pub next_cable_color_index: usize,
}

fn default_mouse_wheel_zoom() -> bool {
    false
}

fn default_prefer_dark_panels() -> bool {
    false
}

fn default_smart_rearrange() -> bool {
    true
}

fn default_lock_modules() -> bool {
    false
}

fn default_knob_scroll() -> bool {
    false
}

fn default_knob_scroll_sensitivity() -> f32 {
    1.0
}

fn default_lock_cursor_while_dragging() -> bool {
    true
}

fn default_cable_colors() -> Vec<String> {
    vec![
        "#f3374b".to_string(), // red
        "#ffb437".to_string(), // yellow
        "#00b56e".to_string(), // green
        "#3695ef".to_string(), // blue
        "#8b4ade".to_string(), // purple
    ]
}

fn default_cable_auto_rotate() -> bool {
    true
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
            cable_colors: default_cable_colors(),
            cable_labels: Vec::new(),
            cable_auto_rotate: default_cable_auto_rotate(),
            lock_cursor_while_dragging: default_lock_cursor_while_dragging(),
            knob_mode: default_knob_mode(),
            knob_scroll: default_knob_scroll(),
            knob_scroll_sensitivity: default_knob_scroll_sensitivity(),
            lock_modules: default_lock_modules(),
            smart_rearrange: default_smart_rearrange(),
            prefer_dark_panels: default_prefer_dark_panels(),
            mouse_wheel_zoom: default_mouse_wheel_zoom(),
            next_cable_color_index: 0,
        }
    }
}

impl AppSettings {
    pub fn get_next_cable_color(&mut self) -> String {
        if self.cable_colors.is_empty() {
            return "#f3374b".to_string(); // fallback red
        }

        if self.cable_auto_rotate {
            let color = self.cable_colors[self.next_cable_color_index % self.cable_colors.len()].clone();
            self.next_cable_color_index = (self.next_cable_color_index + 1) % self.cable_colors.len();
            color
        } else {
            // When not auto-rotating, use the top color
            self.cable_colors[0].clone()
        }
    }



    pub fn hex_to_color(hex: &str) -> Option<Color32> {
        if hex.len() != 7 || !hex.starts_with('#') {
            return None;
        }
        let r = u8::from_str_radix(&hex[1..3], 16).ok()?;
        let g = u8::from_str_radix(&hex[3..5], 16).ok()?;
        let b = u8::from_str_radix(&hex[5..7], 16).ok()?;
        Some(Color32::from_rgb(r, g, b))
    }

    pub fn color_to_hex(color: Color32) -> String {
        format!("#{:02x}{:02x}{:02x}", color.r(), color.g(), color.b())
    }

    pub fn reset_cables(&mut self) {
        self.cable_colors = default_cable_colors();
        self.cable_labels = Vec::new();
        self.cable_auto_rotate = default_cable_auto_rotate();
    }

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
