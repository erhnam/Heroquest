//! Alquimia de La Luna del Terror: mazo de Alquimia, Reactivos y Estuche.

use serde::{Deserialize, Serialize};

use crate::dice::Dice;
use crate::entity::shared::{Potion, potion};
use crate::game::card_pool::CardPool;
use crate::game::cartas;

const LUNA: &str = "La Luna del Terror";

/// Mazo de Alquimia: las 20 cartas de Poción de La Luna del Terror.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlchemyDeck {
    cards: Vec<String>,
}

impl AlchemyDeck {
    pub fn full() -> Self {
        let cards = cartas::todas()
            .iter()
            .filter(|c| c.expansion == LUNA && c.tipo.eq_ignore_ascii_case("Poción"))
            .map(|c| c.id.clone())
            .collect();
        Self { cards }
    }

    /// Cartas de Poción de La Luna del Terror incluidas en el pool actual.
    pub fn from_pool(pool: &CardPool) -> Self {
        let cards = pool
            .cards()
            .into_iter()
            .filter(|c| c.expansion == LUNA && c.tipo.eq_ignore_ascii_case("Poción"))
            .map(|c| c.id.clone())
            .collect();
        Self { cards }
    }

    pub fn from_ids(ids: Vec<String>) -> Self {
        Self { cards: ids }
    }

    pub fn ids(&self) -> &[String] {
        &self.cards
    }

    pub fn remaining(&self) -> usize {
        self.cards.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cards.is_empty()
    }

    pub fn shuffle(&mut self, dice: &mut dyn Dice) {
        for i in (1..self.cards.len()).rev() {
            let roll = dice.d6() as usize;
            let j = (roll + i) % (i + 1);
            self.cards.swap(i, j);
        }
    }

    /// Roba la carta superior y la convierte en su Poción.
    pub fn draw(&mut self) -> Option<Potion> {
        let id = self.cards.pop()?;
        let card = cartas::por_id(&id)?;
        potion::from_card(card)
    }

    /// Devuelve una carta al fondo (por id de catálogo).
    pub fn return_to_bottom(&mut self, id: impl Into<String>) {
        self.cards.insert(0, id.into());
    }
}

/// Reactivos de La Luna del Terror.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ReagentKind {
    /// Flor Misteriosa: consumir +1 PC; elaborar Destreza o Defensa.
    MysteriousFlower,
    /// Planta Sagrada: consumir +1 PM; elaborar Restablecimiento o Agua Bendita.
    SacredPlant,
    /// Ingrediente Desconocido: elaborar una Poción al azar del mazo.
    UnknownIngredient,
}

/// Resultado de una opción de elaboración con Estuche.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CraftOutcome {
    Potion(&'static str),
    HolyWater,
    RandomPotion,
}

impl ReagentKind {
    pub fn from_id(name: &str) -> Option<Self> {
        match cartas::normalizar(name).as_str() {
            "flor misteriosa" | "flor_misteriosa" | "luna_flor_misteriosa" => {
                Some(ReagentKind::MysteriousFlower)
            }
            "planta sagrada" | "planta_sagrada" | "luna_planta_sagrada" => {
                Some(ReagentKind::SacredPlant)
            }
            "ingrediente desconocido"
            | "ingrediente_desconocido"
            | "luna_ingrediente_desconocido" => Some(ReagentKind::UnknownIngredient),
            _ => None,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            ReagentKind::MysteriousFlower => "flor_misteriosa",
            ReagentKind::SacredPlant => "planta_sagrada",
            ReagentKind::UnknownIngredient => "ingrediente_desconocido",
        }
    }

    pub fn card_id(self) -> &'static str {
        match self {
            ReagentKind::MysteriousFlower => "luna_flor_misteriosa",
            ReagentKind::SacredPlant => "luna_planta_sagrada",
            ReagentKind::UnknownIngredient => "luna_ingrediente_desconocido",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            ReagentKind::MysteriousFlower => "Flor Misteriosa",
            ReagentKind::SacredPlant => "Planta Sagrada",
            ReagentKind::UnknownIngredient => "Ingrediente Desconocido",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            ReagentKind::MysteriousFlower => {
                "Consumir: +1 PC. Reactivo: Poción de Destreza o Poción de Defensa."
            }
            ReagentKind::SacredPlant => {
                "Consumir: +1 PM. Reactivo: Poción de Restablecimiento o Agua Bendita."
            }
            ReagentKind::UnknownIngredient => "Reactivo: 1 Poción al azar del mazo de Alquimia.",
        }
    }

    /// Consumir el reactivo directamente (si tiene efecto de curación).
    pub fn consume_heal(self) -> Option<(u8, u8)> {
        match self {
            ReagentKind::MysteriousFlower => Some((1, 0)),
            ReagentKind::SacredPlant => Some((0, 1)),
            ReagentKind::UnknownIngredient => None,
        }
    }

    pub fn craft_outcomes(self) -> &'static [CraftOutcome] {
        match self {
            ReagentKind::MysteriousFlower => &[
                CraftOutcome::Potion("Poción de Destreza"),
                CraftOutcome::Potion("Poción de Defensa"),
            ],
            ReagentKind::SacredPlant => &[
                CraftOutcome::Potion("Poción de Restablecimiento"),
                CraftOutcome::HolyWater,
            ],
            ReagentKind::UnknownIngredient => &[CraftOutcome::RandomPotion],
        }
    }
}

/// Etiqueta legible de una opción de elaboración.
pub fn craft_outcome_label(outcome: CraftOutcome) -> String {
    match outcome {
        CraftOutcome::Potion(name) => format!("elaborar {name}"),
        CraftOutcome::HolyWater => "elaborar Agua Bendita".to_string(),
        CraftOutcome::RandomPotion => "elaborar Poción al azar del mazo de Alquimia".to_string(),
    }
}

/// Poción exacta del catálogo por nombre (tipo Poción).
pub fn potion_from_catalog(name: &str) -> Option<Potion> {
    let card = cartas::por_nombre_y_tipo(name, "Poción")?;
    potion::from_card(card)
}
