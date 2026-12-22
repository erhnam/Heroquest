//! Metadatos de campaña (`maps/<clave>/campana.txt`).
//!
//! Una campaña es una carpeta con sus misiones `misionNN.txt` y, además, un
//! archivo opcional de ambientación con título, descripción, historia, reglas
//! nuevas, notas y cartas nuevas. El menú lo usa para mostrar el título y la
//! descripción de la campaña.

use std::path::{Path, PathBuf};

/// Nombre del archivo de metadatos dentro de `maps/<clave>/`.
pub const CAMPAIGN_META_FILE: &str = "campana.txt";

/// Textos de ambientación de una campaña.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CampaignMeta {
    pub title: String,
    pub description: String,
    pub story: String,
    pub rules: String,
    pub notes: String,
    pub new_cards: String,
}

impl CampaignMeta {
    /// Texto legible del archivo `campana.txt`.
    pub fn render(&self) -> String {
        let title = if self.title.trim().is_empty() {
            "Campaña sin título"
        } else {
            self.title.trim()
        };
        let mut out = format!("# Campaña - {title}\n");
        out.push_str("\n[CAMPAIGN]\ntitulo = ");
        out.push_str(self.title.trim());
        out.push('\n');
        for (header, value) in [
            ("[DESCRIPTION]", &self.description),
            ("[STORY]", &self.story),
            ("[RULES]", &self.rules),
            ("[NOTES]", &self.notes),
            ("[NEW_CARDS]", &self.new_cards),
        ] {
            out.push('\n');
            out.push_str(header);
            out.push('\n');
            let text = value.trim();
            if !text.is_empty() {
                out.push_str(text);
                out.push('\n');
            }
        }
        out
    }

    /// Parsea `campana.txt`. Acepta aliases en español e inglés y es tolerante
    /// con archivos escritos a mano (ignora comentarios y líneas vacías).
    pub fn parse(text: &str) -> Self {
        let mut meta = CampaignMeta::default();
        let mut section = String::new();
        let mut title_section = String::new();
        let mut description_section = String::new();
        let mut story_section = String::new();
        let mut rules_section = String::new();
        let mut notes_section = String::new();
        let mut cards_section = String::new();
        let mut header_title: Option<String> = None;

        let push_line = |buf: &mut String, line: &str| {
            if line.trim().is_empty() {
                if !buf.is_empty() && !buf.ends_with('\n') {
                    buf.push('\n');
                }
                if !buf.is_empty() && !buf.ends_with("\n\n") {
                    buf.push('\n');
                }
            } else {
                if !buf.is_empty() && !buf.ends_with('\n') {
                    buf.push('\n');
                }
                buf.push_str(line.trim_end());
                buf.push('\n');
            }
        };

        for raw in text.lines() {
            let line = raw.trim_end();
            let trimmed = line.trim();
            if section.is_empty()
                && let Some(rest) = trimmed.strip_prefix('#')
            {
                let rest = rest.trim();
                let low = rest.to_lowercase();
                if (low.starts_with("campaña") || low.starts_with("campana"))
                    && let Some((_, t)) = rest.split_once('-')
                {
                    let t = t.trim();
                    if !t.is_empty() {
                        header_title = Some(t.to_string());
                    }
                }
            }
            if let Some(name) = section_header(trimmed) {
                section = name.to_string();
                continue;
            }
            if section.is_empty() {
                continue;
            }
            match section.as_str() {
                "campaign" => {
                    if trimmed.is_empty() || trimmed.starts_with('#') {
                        continue;
                    }
                    if let Some((k, v)) = line.split_once('=').or_else(|| line.split_once(':')) {
                        let key = normalize_key(k).replace(' ', "_");
                        let value = v.trim().to_string();
                        match key.as_str() {
                            "titulo" | "title" | "nombre" => title_section = value,
                            "descripcion" | "description" | "resumen" => {
                                description_section = value
                            }
                            "historia" | "story" => story_section = value,
                            "reglas" | "rules" | "reglas_nuevas" => rules_section = value,
                            "notas" | "notes" => notes_section = value,
                            "cartas" | "cards" | "new_cards" | "cartas_nuevas" => {
                                cards_section = value
                            }
                            _ => {}
                        }
                    } else if title_section.is_empty() && !trimmed.is_empty() {
                        title_section = trimmed.to_string();
                    }
                }
                "description" | "descripcion" => push_line(&mut description_section, line),
                "story" | "historia" => push_line(&mut story_section, line),
                "rules" | "reglas" => push_line(&mut rules_section, line),
                "notes" | "notas" => push_line(&mut notes_section, line),
                "new_cards" | "cartas" | "cartas_nuevas" => push_line(&mut cards_section, line),
                _ => {}
            }
        }

        let clean = |s: String| s.trim().to_string();
        meta.title = clean(title_section);
        if meta.title.is_empty() {
            meta.title = header_title.unwrap_or_default();
        }
        meta.description = clean(description_section);
        meta.story = clean(story_section);
        meta.rules = clean(rules_section);
        meta.notes = clean(notes_section);
        meta.new_cards = clean(cards_section);
        meta
    }
}

fn normalize_key(text: &str) -> String {
    text.trim()
        .to_lowercase()
        .chars()
        .map(|ch| match ch {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            other => other,
        })
        .collect()
}

fn section_header(line: &str) -> Option<&'static str> {
    let inner = line.strip_prefix('[')?.strip_suffix(']')?.trim();
    let key = normalize_key(inner).replace(' ', "_");
    Some(match key.as_str() {
        "campaign" | "campana" | "campaign_meta" => "campaign",
        "description" | "descripcion" | "resumen" => "description",
        "story" | "historia" => "story",
        "rules" | "reglas" | "reglas_nuevas" | "new_rules" => "rules",
        "notes" | "notas" => "notes",
        "new_cards" | "cartas" | "cartas_nuevas" | "cards" => "new_cards",
        _ => return None,
    })
}

fn maps_roots() -> Vec<PathBuf> {
    let mut dirs = vec![
        PathBuf::from("maps"),
        Path::new(env!("CARGO_MANIFEST_DIR")).join("maps"),
    ];
    dirs.dedup();
    dirs
}

/// Carpeta de escritura de una campaña dentro del proyecto.
pub fn campaign_write_dir(slug: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("maps")
        .join(slug)
}

/// Ruta legible de la carpeta de una campaña (`maps/<slug>/`).
pub fn campaign_relative_dir(slug: &str) -> String {
    format!("maps/{slug}/")
}

/// Carga `campana.txt` de un directorio concreto de campaña.
pub fn load_meta_from_dir(dir: &Path) -> Option<CampaignMeta> {
    let text = std::fs::read_to_string(dir.join(CAMPAIGN_META_FILE)).ok()?;
    Some(CampaignMeta::parse(&text))
}

/// Carga `campana.txt` de una campaña si existe.
pub fn load_meta(slug: &str) -> Option<CampaignMeta> {
    for root in maps_roots() {
        if let Some(meta) = load_meta_from_dir(&root.join(slug)) {
            return Some(meta);
        }
    }
    None
}

/// ¿La campaña ya tiene archivo de metadatos?
pub fn has_meta(slug: &str) -> bool {
    maps_roots()
        .iter()
        .any(|root| root.join(slug).join(CAMPAIGN_META_FILE).is_file())
}

/// Escribe `campana.txt` en un directorio de campaña concreto.
pub fn save_meta_in_dir(dir: &Path, meta: &CampaignMeta) -> Result<(), String> {
    std::fs::create_dir_all(dir)
        .map_err(|e| format!("No se pudo crear la carpeta de la campaña: {e}"))?;
    std::fs::write(dir.join(CAMPAIGN_META_FILE), meta.render())
        .map_err(|e| format!("No se pudo guardar el archivo de campaña: {e}"))
}

/// Escribe `maps/<slug>/campana.txt` creando la carpeta si hace falta.
pub fn save_meta(slug: &str, meta: &CampaignMeta) -> Result<String, String> {
    let dir = campaign_write_dir(slug);
    save_meta_in_dir(&dir, meta)?;
    Ok(format!("maps/{slug}/{CAMPAIGN_META_FILE}"))
}

/// Número de misión a partir de `mision07.txt` (0 si no sigue el patrón).
pub fn mission_number_from_name(name: &str) -> u32 {
    let lower = name.to_ascii_lowercase();
    let Some(rest) = lower.strip_prefix("mision") else {
        return 0;
    };
    let Some(stem) = rest.strip_suffix(".txt") else {
        return 0;
    };
    if stem.is_empty() || !stem.chars().all(|c| c.is_ascii_digit()) {
        return 0;
    }
    stem.parse().unwrap_or(0)
}

/// Lista ordenada `(número, archivo)` de las misiones `misionNN.txt` de un
/// directorio de campaña concreto.
pub fn missions_in_dir(dir: &Path) -> Vec<(u32, String)> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut found: Vec<(u32, String)> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if !path.is_file() {
                return None;
            }
            let name = path.file_name()?.to_str()?.to_string();
            let n = mission_number_from_name(&name);
            (n > 0).then_some((n, name))
        })
        .collect();
    found.sort();
    found
}

/// Lista ordenada `(número, archivo)` de las misiones `misionNN.txt` de la
/// carpeta de una campaña.
pub fn missions_in_folder(slug: &str) -> Vec<(u32, String)> {
    for root in maps_roots() {
        let found = missions_in_dir(&root.join(slug));
        if !found.is_empty() {
            return found;
        }
    }
    Vec::new()
}

/// Siguiente número de misión libre en un directorio de campaña.
pub fn next_mission_slot_in_dir(dir: &Path) -> u32 {
    let used: Vec<u32> = missions_in_dir(dir).into_iter().map(|(n, _)| n).collect();
    (1..=99).find(|n| !used.contains(n)).unwrap_or(99)
}

/// Siguiente número de misión libre dentro de la carpeta de la campaña.
pub fn next_mission_slot(slug: &str) -> u32 {
    let used: Vec<u32> = missions_in_folder(slug)
        .into_iter()
        .map(|(n, _)| n)
        .collect();
    (1..=99).find(|n| !used.contains(n)).unwrap_or(99)
}

/// Convierte un título en una clave de carpeta breve y válida (minúsculas,
/// letras sin tildes, números y `_`), con un máximo de 24 caracteres.
pub fn slug_from_title(title: &str) -> String {
    let mut out = String::new();
    for ch in title.trim().to_lowercase().chars() {
        let mapped = match ch {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            other => other,
        };
        if mapped.is_ascii_alphanumeric() {
            out.push(mapped);
        } else if !out.is_empty() && !out.ends_with('_') {
            out.push('_');
        }
    }
    let out = out.trim_matches('_').to_string();
    out.chars()
        .take(24)
        .collect::<String>()
        .trim_matches('_')
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn campaign_meta_roundtrips_all_fields() {
        let meta = CampaignMeta {
            title: "La Sombra de Zargon".to_string(),
            description: "Una campaña de prueba.".to_string(),
            story: "Línea 1 de historia.\n\nLínea 2 de historia.".to_string(),
            rules: "Nueva regla: los pinos bloquean la visión.".to_string(),
            notes: "Notas para el narrador.".to_string(),
            new_cards: "Carta nueva: Bendición del bosque.".to_string(),
        };
        let text = meta.render();
        assert!(text.contains("# Campaña - La Sombra de Zargon"));
        assert!(text.contains("[NEW_CARDS]"));
        let parsed = CampaignMeta::parse(&text);
        assert_eq!(parsed, meta);
    }

    #[test]
    fn campaign_meta_accepts_handwritten_aliases() {
        let text = "# Campaña - Otra\n\n[CAMPAÑA]\ntitulo = Otra\n\n[DESCRIPCIÓN]\nDesc.\n\n[HISTORIA]\nHistoria\n\n[REGLAS NUEVAS]\nRegla\n\n[NOTAS]\nNota\n\n[CARTAS NUEVAS]\nCarta\n";
        let meta = CampaignMeta::parse(text);
        assert_eq!(meta.title, "Otra");
        assert_eq!(meta.description, "Desc.");
        assert_eq!(meta.story, "Historia");
        assert_eq!(meta.rules, "Regla");
        assert_eq!(meta.notes, "Nota");
        assert_eq!(meta.new_cards, "Carta");
    }

    #[test]
    fn mission_names_and_slugs_are_normalized() {
        assert_eq!(mission_number_from_name("mision01.txt"), 1);
        assert_eq!(mission_number_from_name("mision12.txt"), 12);
        assert_eq!(mission_number_from_name("campana.txt"), 0);
        assert_eq!(
            slug_from_title("La Sombra de Zargón"),
            "la_sombra_de_zargon"
        );
        assert_eq!(slug_from_title("  ¡Aventura!  "), "aventura");
        assert_eq!(slug_from_title(""), "");
    }
}
