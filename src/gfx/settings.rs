//! Opciones de sesión persistentes (velocidad, contraste, texto, tutorial).

use serde::{Deserialize, Serialize};
use std::path::Path;

use super::state::ControlScheme;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Settings {
    pub fast_zargon: bool,
    pub high_contrast: bool,
    #[serde(default)]
    pub tutorial_seen: bool,
    #[serde(default = "default_font_scale")]
    pub font_scale: f32,
    #[serde(default)]
    pub colorblind: bool,
    #[serde(default)]
    pub reduce_motion: bool,
    #[serde(default)]
    pub control_scheme: ControlScheme,
    #[serde(default = "default_volume")]
    pub volume: f32,
    #[serde(default)]
    pub muted: bool,
    #[serde(default = "default_true")]
    pub music: bool,
    /// Regla casera: muebles atravesables (como en la app oficial).
    #[serde(default)]
    pub intangible_furniture: bool,
}

fn default_true() -> bool {
    true
}

fn default_volume() -> f32 {
    0.6
}

fn default_font_scale() -> f32 {
    1.0
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            fast_zargon: false,
            high_contrast: false,
            tutorial_seen: false,
            font_scale: 1.0,
            colorblind: false,
            reduce_motion: false,
            control_scheme: ControlScheme::Both,
            volume: 0.6,
            muted: false,
            music: true,
            intangible_furniture: false,
        }
    }
}

const PATH: &str = "settings.json";

pub fn load() -> Settings {
    std::fs::read_to_string(PATH)
        .ok()
        .and_then(|s| serde_json::from_str::<Settings>(&s).ok())
        .unwrap_or_default()
}

pub fn save(settings: &Settings) {
    if let Ok(json) = serde_json::to_string_pretty(settings) {
        let _ = std::fs::write(PATH, json);
    }
}

pub fn exists() -> bool {
    Path::new(PATH).exists()
}
