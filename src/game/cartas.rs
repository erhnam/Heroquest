//! Catálogo de cartas cargado de `cartas.txt`.
//!
//! El fichero de texto es la fuente de verdad para el nombre y la descripción
//! completa de cada carta que se muestra en el juego. El formato está descrito
//! en la cabecera de `cartas.txt`.

use std::sync::OnceLock;

pub const CARTAS_TXT: &str = include_str!("../../cartas.txt");

/// Una carta con su texto completo. El nombre se usa como clave de búsqueda.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardText {
    /// Identificador único; si no se indica en el fichero se genera con
    /// `tipo:nombre` normalizados.
    pub id: String,
    pub nombre: String,
    pub tipo: String,
    pub expansion: String,
    pub grupo: Option<String>,
    pub precio: Option<u32>,
    /// Copias físicas idénticas (p. ej. 2 Gemas, 3 Pociones Curativas).
    pub copias: u32,
    pub texto: String,
}

impl CardText {
    /// Clave normalizada para comparar nombres sin depender de mayúsculas ni
    /// espacios externos.
    pub fn clave(&self) -> String {
        normalizar(&self.nombre)
    }
}

pub(crate) fn normalizar(nombre: &str) -> String {
    nombre
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' => 'a',
            'é' | 'è' | 'ë' => 'e',
            'í' | 'ì' | 'ï' => 'i',
            'ó' | 'ò' | 'ö' => 'o',
            'ú' | 'ù' | 'ü' => 'u',
            'ñ' => 'n',
            other => other,
        })
        .collect()
}

/// Algunos nombres del motor no coinciden literalmente con el título de la
/// carta (erratas históricas del mapa o del catálogo); se enlazan aquí.
fn alias_clave(clave: String) -> String {
    match clave.as_str() {
        "anillo del retorno" => "anillo de retorno".to_string(),
        "craneo de zafiros" => "el craneo de zafiros".to_string(),
        "pocion de curacion de la maldicion" => {
            "pocion de curacion de la maldicion del hombre lobo".to_string()
        }
        _ => clave,
    }
}

/// Parsea el contenido de `cartas.txt`. Es público para poder probar entradas
/// sintéticas sin tocar el fichero real.
pub fn parse(content: &str) -> Result<Vec<CardText>, String> {
    let mut cards: Vec<CardText> = Vec::new();
    let mut current: Option<CardText> = None;
    let mut last_field: Option<String> = None;
    let mut line_no = 0usize;

    let finish = |card: CardText| -> Result<CardText, String> {
        if card.texto.trim().is_empty() {
            return Err(format!("Carta '{}' sin texto", card.nombre));
        }
        Ok(card)
    };

    for raw in content.lines() {
        line_no += 1;
        let line = raw.trim();
        if line.is_empty() {
            last_field = None;
            continue;
        }
        if line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix("===").and_then(|s| s.strip_suffix("===")) {
            if let Some(card) = current.take() {
                cards.push(finish(card)?);
            }
            let nombre = rest.trim();
            if nombre.is_empty() {
                return Err(format!(
                    "Cabecera de carta sin nombre en la línea {line_no}"
                ));
            }
            current = Some(CardText {
                id: String::new(),
                nombre: nombre.to_string(),
                tipo: String::new(),
                expansion: String::new(),
                grupo: None,
                precio: None,
                copias: 1,
                texto: String::new(),
            });
            last_field = None;
            continue;
        }
        let Some(card) = current.as_mut() else {
            return Err(format!(
                "Contenido fuera de una carta en la línea {line_no}: '{line}'"
            ));
        };
        // Las líneas que no son `clave: valor` continúan el último campo de
        // texto (útil para descripciones de varias líneas).
        if let Some((key, value)) = line.split_once(':')
            && matches!(
                key.trim().to_ascii_lowercase().as_str(),
                "id" | "tipo" | "expansion" | "expansión" | "grupo" | "precio" | "copias" | "texto"
            )
        {
            let key = key.trim().to_ascii_lowercase();
            let value = value.trim();
            match key.as_str() {
                "id" => card.id = value.to_string(),
                "tipo" => card.tipo = value.to_string(),
                "expansion" | "expansión" => card.expansion = value.to_string(),
                "grupo" => {
                    card.grupo = if value.is_empty() {
                        None
                    } else {
                        Some(value.to_string())
                    }
                }
                "precio" => {
                    card.precio =
                        Some(value.parse().map_err(|_| {
                            format!("Precio inválido '{value}' en la línea {line_no}")
                        })?);
                }
                "copias" => {
                    card.copias = value
                        .parse()
                        .map_err(|_| format!("Copias inválidas '{value}' en la línea {line_no}"))?;
                    if card.copias == 0 {
                        return Err(format!("Copias debe ser >= 1 en la línea {line_no}"));
                    }
                }
                "texto" => card.texto = value.to_string(),
                _ => unreachable!(),
            }
            last_field = Some(key);
        } else if last_field.as_deref() == Some("texto") {
            if !card.texto.is_empty() {
                card.texto.push(' ');
            }
            card.texto.push_str(line);
        } else {
            return Err(format!(
                "Línea inválida en la carta '{}' (línea {line_no}): '{line}'",
                card.nombre
            ));
        }
    }

    if let Some(card) = current.take() {
        cards.push(finish(card)?);
    }
    if cards.is_empty() {
        return Err("cartas.txt no contiene ninguna carta".into());
    }
    // Identificadores: explícito o generado con tipo + nombre para permitir
    // nombres repetidos entre tipos (p. ej. Tempestad de Héroe y de Terror).
    for card in &mut cards {
        if card.id.trim().is_empty() {
            card.id = format!("{}:{}", normalizar(&card.tipo), normalizar(&card.nombre));
        } else {
            card.id = normalizar(&card.id);
        }
    }
    let mut seen = std::collections::HashSet::new();
    for card in &cards {
        if !seen.insert(card.id.clone()) {
            return Err(format!("Carta duplicada: id '{}'", card.id));
        }
    }
    Ok(cards)
}

/// Todas las cartas cargadas una sola vez al primer uso.
pub fn todas() -> &'static [CardText] {
    static CARTAS: OnceLock<Vec<CardText>> = OnceLock::new();
    CARTAS.get_or_init(|| parse(CARTAS_TXT).expect("cartas.txt inválido"))
}

fn nombre_busqueda(nombre: &str) -> String {
    separar_prefijo(nombre).1
}

/// Separa un prefijo de tipo del nombre (`"Pergamino de Hechizo: X"`), si lo
/// hay, devolviendo el tipo explícito y el nombre restante normalizado.
fn separar_prefijo(nombre: &str) -> (Option<&'static str>, String) {
    let n = normalizar(nombre);
    for (prefijo, tipo) in [
        ("pergamino de hechizo: ", "Pergamino de Hechizo"),
        ("poción: ", "Poción"),
        ("pocion: ", "Poción"),
        ("artefacto: ", "Artefacto"),
        ("arma: ", "Carta de Equipo"),
        ("armadura: ", "Carta de Equipo"),
    ] {
        if let Some(rest) = n.strip_prefix(prefijo) {
            return (Some(tipo), rest.trim().to_string());
        }
    }
    (None, n)
}

/// Busca una carta por nombre (sin distinguir mayúsculas/minúsculas).
/// Si el nombre lleva un prefijo de tipo (`"Pergamino de Hechizo: X"`), se
/// respeta el tipo para no chocar con cartas homónimas del sistema base.
pub fn por_nombre(nombre: &str) -> Option<&'static CardText> {
    let (tipo, clave) = separar_prefijo(nombre);
    if let Some(tipo) = tipo {
        return por_nombre_y_tipo(&clave, tipo);
    }
    let clave = alias_clave(clave);
    todas().iter().find(|c| c.clave() == clave)
}

/// Busca una carta por nombre y tipo exacto (sin distinguir mayúsculas).
/// Necesario para cartas homónimas, como `Tempestad` de Héroe y de Terror.
pub fn por_nombre_y_tipo(nombre: &str, tipo: &str) -> Option<&'static CardText> {
    let clave = alias_clave(nombre_busqueda(nombre));
    let tipo = normalizar(tipo);
    todas()
        .iter()
        .find(|c| c.clave() == clave && normalizar(&c.tipo) == tipo)
}

/// Busca una carta por su id.
pub fn por_id(id: &str) -> Option<&'static CardText> {
    let id = normalizar(id);
    todas().iter().find(|c| c.id == id)
}

/// Título exacto de la carta del catálogo (si existe).
pub fn titulo(nombre: &str) -> Option<&'static str> {
    por_nombre(nombre).map(|c| c.nombre.as_str())
}

/// Título de la carta con respaldo del nombre que ya usaba el motor.
pub fn titulo_o<'a>(nombre: &str, fallback: &'a str) -> &'a str {
    titulo(nombre).unwrap_or(fallback)
}

/// Texto completo de una carta por nombre.
pub fn texto(nombre: &str) -> Option<&'static str> {
    por_nombre(nombre).map(|c| c.texto.as_str())
}

/// Texto completo de una carta por nombre y tipo.
pub fn texto_de(nombre: &str, tipo: &str) -> Option<&'static str> {
    por_nombre_y_tipo(nombre, tipo).map(|c| c.texto.as_str())
}

/// Texto de una carta por nombre y tipo con respaldo del motor.
pub fn texto_o_tipo<'a>(nombre: &str, tipo: &str, fallback: &'a str) -> &'a str {
    por_nombre_y_tipo(nombre, tipo)
        .map(|c| c.texto.as_str())
        .unwrap_or(fallback)
}

/// Texto completo de `cartas.txt` si existe; si no, el texto que ya tuviera el
/// objeto del motor (útil para mapas o guardados antiguos).
pub fn texto_o<'a>(nombre: &str, fallback: &'a str) -> &'a str {
    por_nombre(nombre)
        .map(|c| c.texto.as_str())
        .unwrap_or(fallback)
}
