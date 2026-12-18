//! Selección de cartas activas para una partida.
//!
//! Cada carta de `cartas.txt` pertenece a una expansión y a una categoría
//! (tesoro, artefactos, hechizos de Terror, etc.). Las campañas oficiales usan
//! siempre Base + su expansión; las misiones personalizadas pueden elegir
//! exactamente qué cartas incluir en cada categoría.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::game::cartas::{self, CardText};

/// Categorías de cartas que se pueden configurar por separado.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CardCategory {
    Treasure,
    Artifacts,
    ChaosSpells,
    HeroSpells,
    Scrolls,
    Equipment,
    Potions,
    Monsters,
    Heroes,
    Abilities,
    Reagents,
    Mercenaries,
    Allies,
    Events,
    Other,
}

impl CardCategory {
    pub const ALL: [CardCategory; 15] = [
        CardCategory::Treasure,
        CardCategory::Artifacts,
        CardCategory::ChaosSpells,
        CardCategory::HeroSpells,
        CardCategory::Scrolls,
        CardCategory::Equipment,
        CardCategory::Potions,
        CardCategory::Monsters,
        CardCategory::Heroes,
        CardCategory::Abilities,
        CardCategory::Reagents,
        CardCategory::Mercenaries,
        CardCategory::Allies,
        CardCategory::Events,
        CardCategory::Other,
    ];

    pub fn label(self) -> &'static str {
        match self {
            CardCategory::Treasure => "Tesoro",
            CardCategory::Artifacts => "Artefactos",
            CardCategory::ChaosSpells => "Hechizos de Terror/Caos",
            CardCategory::HeroSpells => "Hechizos de Héroe",
            CardCategory::Scrolls => "Pergaminos",
            CardCategory::Equipment => "Equipo",
            CardCategory::Potions => "Pociones",
            CardCategory::Monsters => "Monstruos",
            CardCategory::Heroes => "Héroes",
            CardCategory::Abilities => "Habilidades",
            CardCategory::Reagents => "Reactivos",
            CardCategory::Mercenaries => "Mercenarios",
            CardCategory::Allies => "Aliados",
            CardCategory::Events => "Eventos",
            CardCategory::Other => "Otras",
        }
    }

    pub fn matches(self, card: &CardText) -> bool {
        let tipo = card.tipo.to_ascii_lowercase();
        match self {
            CardCategory::Treasure => tipo == "tesoro",
            CardCategory::Artifacts => tipo == "artefacto",
            CardCategory::ChaosSpells => tipo == "hechizo de terror",
            CardCategory::HeroSpells => tipo == "hechizo de héroe",
            CardCategory::Scrolls => tipo == "pergamino de hechizo",
            CardCategory::Equipment => tipo == "carta de equipo",
            CardCategory::Potions => tipo == "poción",
            CardCategory::Monsters => tipo == "carta de monstruo",
            CardCategory::Heroes => tipo == "carta de héroe",
            CardCategory::Abilities => tipo == "habilidad",
            CardCategory::Reagents => tipo == "reactivo",
            CardCategory::Mercenaries => tipo == "carta de mercenario",
            CardCategory::Allies => tipo == "aliado animal",
            CardCategory::Events => tipo == "evento",
            CardCategory::Other => !CardCategory::ALL
                .iter()
                .take(14)
                .any(|cat| cat.matches(card)),
        }
    }
}

/// Conjunto explícito de cartas activas en una partida.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct CardPool {
    #[serde(default)]
    pub ids: BTreeSet<String>,
}

impl CardPool {
    pub fn empty() -> Self {
        Self::default()
    }

    /// Cartas de héroe y sus habilidades/hechizos propios: siempre están
    /// disponibles en cualquier expansión y en la campaña base.
    pub fn always_included(card: &CardText) -> bool {
        matches!(
            card.tipo.to_ascii_lowercase().as_str(),
            "carta de héroe" | "habilidad" | "hechizo de héroe"
        ) || card.expansion == "Héroes HQ21 (Pícaro y Monje)"
    }

    pub fn is_locked(id: &str) -> bool {
        cartas::por_id(id).is_some_and(Self::always_included)
    }

    /// Garantiza que las cartas de héroe siempre estén presentes (también al
    /// cargar selecciones/guardados antiguos).
    pub fn ensure_always_included(&mut self) {
        for card in cartas::todas() {
            if Self::always_included(card) {
                self.ids.insert(card.id.clone());
            }
        }
    }

    pub fn all() -> Self {
        Self {
            ids: cartas::todas().iter().map(|c| c.id.clone()).collect(),
        }
    }

    /// Expansiones de una campaña oficial (sin contar Base, que siempre va).
    pub fn campaign_expansions(key: &str) -> Vec<&'static str> {
        match key {
            "ltdk" => vec![
                "La Torre de Kellar",
                "La Torre de Kellar - Jefes Finales (FM)",
            ],
            "ttp" => vec!["La Profecía de Telor"],
            "tsqt" => vec!["El Tormento de la Reina de los Espíritus"],
            "trowl" => vec![
                "El Retorno del Señor de los Brujos",
                "El Retorno del Señor de los Brujos - Jefes Finales (FM)",
            ],
            "toh" => vec!["La Horda del Ogro"],
            "congelado" => vec![
                "El Horror Congelado",
                "El Horror Congelado - Extra (FM)",
                "El Horror Congelado - Jefes Finales (FM)",
            ],
            "espejo" => vec![
                "La Maga del Espejo",
                "La Maga del Espejo - Jefes Finales (FM)",
            ],
            "luna" => vec!["La Luna del Terror"],
            "delthrak" => vec!["Las Junglas de Delthrak"],
            "cripta" => vec!["La Cripta de la Oscuridad Perpetua"],
            "nc" | "rogar" | "xorxel" | "norte" | "caida" | "reinabruja" => {
                vec!["Nuevos Comienzos - Jefes Finales (FM)"]
            }
            _ => Vec::new(),
        }
    }

    /// Packs de la carpeta del juego base (oficial + extras/FM incluidos en
    /// la caja/PDFs base).
    pub const BASE_PACKS: [&'static str; 5] = [
        "Base",
        "Base (Extra FM)",
        "Base (Bruja Demoníaca y Druida Oso, FM)",
        "Mythic (FM)",
        "Jefes Finales (FM)",
    ];

    /// Base oficial + extras de la carpeta base (siempre presentes en
    /// campañas oficiales).
    pub fn base_only() -> Self {
        Self::for_expansions(&Self::BASE_PACKS)
    }

    /// Crea el pool con Base + las expansiones indicadas.
    pub fn for_expansions(expansions: &[&str]) -> Self {
        let ids = cartas::todas()
            .iter()
            .filter(|c| {
                expansions.iter().any(|exp| c.expansion == *exp) || Self::always_included(c)
            })
            .map(|c| c.id.clone())
            .collect();
        Self { ids }
    }

    /// Pool automático de una campaña/expansión oficial.
    pub fn for_campaign(key: &str) -> Self {
        let exp = Self::campaign_expansions(key);
        let mut names: Vec<&str> = Self::BASE_PACKS.to_vec();
        for name in exp {
            if !names.contains(&name) {
                names.push(name);
            }
        }
        Self::for_expansions(&names)
    }

    /// Pool por defecto para una misión suelta a partir de su ruta.
    pub fn for_mission_path(path: &str) -> Self {
        let key = crate::game::profile::campaign_key_from_path(path);
        match key.as_str() {
            "short" | "base" => Self::base_only(),
            _ => Self::for_campaign(&key),
        }
    }

    pub fn contains_id(&self, id: &str) -> bool {
        self.ids.contains(id)
    }

    /// ¿Incluye alguna carta con ese nombre (sin distinguir mayúsculas ni
    /// acentos)? Útil para filtrar catálogos que usan el nombre del motor.
    pub fn contains_name(&self, nombre: &str) -> bool {
        let clave = cartas::normalizar(nombre);
        self.ids
            .iter()
            .any(|id| cartas::por_id(id).is_some_and(|card| card.clave() == clave))
    }

    /// ¿El catálogo contiene una carta con ese nombre? Si no existe en
    /// `cartas.txt`, el filtro no debe eliminar la carta del motor.
    pub fn catalog_has_name(nombre: &str) -> bool {
        cartas::por_nombre(nombre).is_some()
    }

    pub fn cards(&self) -> Vec<&'static CardText> {
        cartas::todas()
            .iter()
            .filter(|c| self.ids.contains(&c.id))
            .collect()
    }

    pub fn cards_in_category(&self, category: CardCategory) -> Vec<&'static CardText> {
        self.cards()
            .into_iter()
            .filter(|c| category.matches(c))
            .collect()
    }

    pub fn count_in_category(&self, category: CardCategory) -> usize {
        self.cards()
            .into_iter()
            .filter(|c| category.matches(c))
            .count()
    }

    pub fn set(&mut self, id: &str, enabled: bool) {
        if enabled {
            if cartas::por_id(id).is_some() {
                self.ids.insert(id.to_string());
            }
        } else if !Self::is_locked(id) {
            self.ids.remove(id);
        }
    }

    pub fn toggle(&mut self, id: &str) {
        if Self::is_locked(id) {
            self.ids.insert(id.to_string());
        } else if self.ids.contains(id) {
            self.ids.remove(id);
        } else if cartas::por_id(id).is_some() {
            self.ids.insert(id.to_string());
        }
    }

    /// Expansiones presentes en el pool, en orden de catálogo.
    pub fn expansions(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for card in self.cards() {
            if !out.contains(&card.expansion) {
                out.push(card.expansion.clone());
            }
        }
        out
    }
}
