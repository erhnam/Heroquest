//! Opciones de sesión persistentes (velocidad, contraste, tutorial).

use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Settings {
    pub fast_zargon: bool,
    pub high_contrast: bool,
    #[serde(default)]
    pub tutorial_seen: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            fast_zargon: false,
            high_contrast: false,
            tutorial_seen: false,
        }
    }
}

const PATH: &str = "settings.json";

pub fn load() -> Settings {
    std::fs::read_to_string(PATH)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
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
