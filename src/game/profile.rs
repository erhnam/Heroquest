//! Perfiles de grupo: partida completa + resumen para continuar donde iban.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::game::state::SAVE_VERSION;
use crate::game::{GameState, SaveData};

pub const PROFILE_VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
pub struct ProfileData {
    pub version: u32,
    pub name: String,
    /// Campaña: "base", "ltdk", "trowl", "ttp", "tsqt" o "short".
    pub campaign: String,
    pub save: SaveData,
    /// Ruta del archivo (no se guarda dentro del JSON).
    #[serde(skip)]
    pub path: String,
}

#[derive(Clone, Debug)]
pub struct ProfileSummary {
    pub path: String,
    pub name: String,
    pub campaign: String,
    pub mission_index: usize,
    pub mission_total: usize,
    /// (nombre, cuerpo, mente) de los héroes vivos.
    pub heroes: Vec<(String, u8, u8)>,
}

pub fn profiles_dir() -> PathBuf {
    PathBuf::from("profiles")
}

pub fn ensure_profiles_dir() -> Result<(), String> {
    std::fs::create_dir_all(profiles_dir()).map_err(|e| e.to_string())
}

pub fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.trim().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if c.is_whitespace() || c == '-' || c == '_' {
            out.push('-');
        }
    }
    let out = out.trim_matches('-').to_string();
    if out.is_empty() {
        "grupo".to_string()
    } else {
        out
    }
}

/// Clave de campaña derivada de la carpeta de la primera misión. Cualquier
/// expansión futura (`maps/<clave>/...`) obtiene su clave sin tocar el código.
pub fn campaign_key_from_path(first: &str) -> String {
    let normalized = first.replace('\\', "/");
    let parts: Vec<&str> = normalized.split('/').collect();
    if let Some(pos) = parts.iter().position(|p| *p == "maps")
        && let Some(folder) = parts.get(pos + 1)
    {
        if !folder.is_empty() && !folder.ends_with(".txt") {
            return (*folder).to_string();
        }
        // Campaña corta antigua: maps/level1.txt, maps/level2.txt...
        return "short".to_string();
    }
    if first == "short" {
        "short".to_string()
    } else {
        "base".to_string()
    }
}

pub fn campaign_key(game: &GameState) -> String {
    campaign_key_from_path(game.missions.first().map(String::as_str).unwrap_or(""))
}

/// ¿Es una misión personalizada (creada en el editor o en la TUI) fuera de
/// las carpetas de campañas oficiales? Las sueltas de `maps/level*.txt` son
/// la campaña corta integrada, no personalizadas.
pub fn is_custom_mission_path(path: &str) -> bool {
    let normalized = path.replace('\\', "/");
    let Some(rest) = normalized.strip_prefix("maps/") else {
        return false;
    };
    if rest.contains('/') {
        return false;
    }
    if rest.starts_with("level") {
        return false;
    }
    rest.ends_with(".txt")
}

pub fn campaign_label(key: &str) -> String {
    if let Some(meta) = crate::map::campaign::load_meta(key)
        && !meta.title.trim().is_empty()
    {
        return meta.title.trim().to_string();
    }
    match key {
        "nc" => "Nuevos Comienzos".to_string(),
        "rogar" => "La Cámara de Rogar".to_string(),
        "base" => "Campaña base".to_string(),
        "xorxel" => "Los Túneles Abandonados de Xor-Xel".to_string(),
        "ltdk" => "La Torre de Kellar".to_string(),
        "ttp" => "La Profecía de Telor".to_string(),
        "tsqt" => "El Tormento de la Reina de los Espíritus".to_string(),
        "trowl" => "El Retorno del Señor de los Brujos".to_string(),
        "toh" => "La Horda del Ogro".to_string(),
        "norte" => "En Las Tierras del Norte".to_string(),
        "congelado" => "El Horror Congelado".to_string(),
        "espejo" => "La Maga del Espejo".to_string(),
        "caida" => "La Caída del Caballero".to_string(),
        "luna" => "La Luna del Terror".to_string(),
        "delthrak" => "Las Junglas de Delthrak".to_string(),
        "cripta" => "La Cripta de la Oscuridad Perpetua".to_string(),
        "reinabruja" => "El Regreso de la Reina Bruja".to_string(),
        "custom" => "Misiones personalizadas".to_string(),
        "short" => "Campaña corta".to_string(),
        other => format!("Campaña «{other}»"),
    }
}

/// Orden oficial de los libros: 01.1, 01.2, 01.3, 02.1, 02.2, 03.1…
/// La Caída del Caballero (09.1) queda justo antes de La Luna del Terror (09.2).
pub fn campaign_rank(key: &str) -> usize {
    match key {
        "nc" => 0,
        "rogar" => 1,
        "base" => 2,
        "xorxel" => 3,
        "ltdk" => 4,
        "ttp" => 5,
        "tsqt" => 6,
        "trowl" => 7,
        "toh" => 8,
        "norte" => 9,
        "congelado" => 10,
        "espejo" => 11,
        "caida" => 12,
        "luna" => 13,
        "delthrak" => 14,
        "cripta" => 15,
        "reinabruja" => 16,
        "custom" => 17,
        "short" => 90,
        _ => 100,
    }
}

/// Guarda el perfil con un nombre único. Devuelve la ruta.
pub fn save_profile(game: &GameState, name: &str) -> Result<String, String> {
    ensure_profiles_dir()?;
    let base = slug(name);
    let mut path = profiles_dir().join(format!("{base}.json"));
    let mut n = 2;
    while path.exists() {
        path = profiles_dir().join(format!("{base}-{n}.json"));
        n += 1;
    }
    let path_str = path.to_string_lossy().to_string();
    write_profile_at(&path_str, name, game)?;
    Ok(path_str)
}

/// Escribe un perfil en una ruta concreta sin releer el archivo.
pub fn write_profile_at(path: &str, name: &str, game: &GameState) -> Result<(), String> {
    let data = ProfileData {
        version: PROFILE_VERSION,
        name: name.trim().to_string(),
        campaign: campaign_key(game),
        save: game.snapshot()?,
        path: path.to_string(),
    };
    let json = serde_json::to_string_pretty(&data).map_err(|e| e.to_string())?;
    std::fs::write(path, json).map_err(|e| e.to_string())
}

pub fn overwrite_profile(path: &str, game: &GameState) -> Result<(), String> {
    let content = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let data: ProfileData = serde_json::from_str(&content).map_err(|e| e.to_string())?;
    if data.save.version == 0 || data.save.version > SAVE_VERSION {
        return Err("Perfil con versión incompatible.".to_string());
    }
    write_profile_at(path, &data.name, game)
}

pub fn load_profile(path: &str) -> Result<(ProfileData, GameState), String> {
    let content = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut data: ProfileData = serde_json::from_str(&content).map_err(|e| e.to_string())?;
    if data.version == 0
        || data.version > PROFILE_VERSION
        || data.save.version == 0
        || data.save.version > SAVE_VERSION
    {
        return Err("Perfil con versión incompatible.".to_string());
    }
    data.path = path.to_string();
    let game = GameState::from_save_data(data.save.clone())?;
    Ok((data, game))
}

pub fn rename_profile(path: &str, new_name: &str) -> Result<(), String> {
    let content = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut data: ProfileData = serde_json::from_str(&content).map_err(|e| e.to_string())?;
    let name = new_name.trim();
    if name.is_empty() {
        return Err("El nombre no puede estar vacío.".to_string());
    }
    data.name = name.to_string();
    let json = serde_json::to_string_pretty(&data).map_err(|e| e.to_string())?;
    std::fs::write(path, json).map_err(|e| e.to_string())
}

pub fn delete_profile(path: &str) -> Result<(), String> {
    std::fs::remove_file(Path::new(path)).map_err(|e| e.to_string())
}

/// Siguiente nombre libre de grupo: Grupo 1, Grupo 2, ...
pub fn next_group_name() -> String {
    let existing: Vec<String> = list_profiles().into_iter().map(|p| p.name).collect();
    for n in 1.. {
        let candidate = format!("Grupo {n}");
        if !existing.iter().any(|name| name == &candidate) {
            return candidate;
        }
    }
    "Grupo".to_string()
}

pub fn list_profiles() -> Vec<ProfileSummary> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(profiles_dir()) else {
        return out;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let Ok(content) = std::fs::read_to_string(&path) else {
            continue;
        };
        let Ok(data) = serde_json::from_str::<ProfileData>(&content) else {
            continue;
        };
        let heroes = data
            .save
            .board
            .entities
            .iter()
            .filter(|e| e.is_hero() && e.is_alive())
            .map(|e| (e.name().to_string(), e.vitality.body, e.vitality.mind))
            .collect();
        out.push(ProfileSummary {
            path: path.to_string_lossy().to_string(),
            name: data.name,
            campaign: data.campaign,
            mission_index: data.save.mission_index,
            mission_total: data.save.missions.len(),
            heroes,
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}
