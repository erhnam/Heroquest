use serde::{Deserialize, Serialize};

use crate::dice::Dice;
use crate::entity::shared::Potion;

/// Carta del mazo de Tesoro. Composición oficial (docs/fuentes/sistema-base.md
/// §3): 8 oros/joyas, 6 pociones, 4 peligros, 6 errantes y 1 nada (25 cartas).
/// Las de peligro y monstruo errante vuelven al final del mazo.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TreasureCard {
    Gold {
        amount: u32,
        label: String,
    },
    Potion(Potion),
    Hazard {
        name: String,
        description: String,
        damage: u8,
    },
    WanderingMonster,
    /// "A pesar de tu búsqueda minuciosa, no encuentras nada."
    Nothing,
}

impl TreasureCard {
    pub fn describe(&self) -> String {
        match self {
            TreasureCard::Gold { amount, label } => format!("{label}: {amount} monedas de oro."),
            TreasureCard::Potion(potion) => format!(
                "{}: {}.",
                potion.name,
                crate::game::cartas::texto_o(&potion.name, &potion.description)
            ),
            TreasureCard::Hazard {
                name, description, ..
            } => format!("¡{name}! {description}"),
            TreasureCard::WanderingMonster => {
                "¡Monstruo errante! Sale de su escondite y ataca.".into()
            }
            TreasureCard::Nothing => "A pesar de tu búsqueda minuciosa, no encuentras nada.".into(),
        }
    }

    /// Las cartas de peligro y monstruo errante vuelven al final del mazo.
    pub fn returns_to_deck(&self) -> bool {
        matches!(
            self,
            TreasureCard::Hazard { .. } | TreasureCard::WanderingMonster
        )
    }
}

/// Mazo oficial de 25 cartas.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreasureDeck {
    cards: Vec<TreasureCard>,
}

impl TreasureDeck {
    pub fn full() -> Self {
        use crate::entity::shared::potion;
        let mut cards = vec![
            TreasureCard::Gold {
                amount: 35,
                label: "Gema en una bota vieja".into(),
            },
            TreasureCard::Gold {
                amount: 35,
                label: "Gema en una bota vieja".into(),
            },
            TreasureCard::Gold {
                amount: 15,
                label: "Monedas entre trapos".into(),
            },
            TreasureCard::Gold {
                amount: 15,
                label: "Monedas entre trapos".into(),
            },
            TreasureCard::Gold {
                amount: 25,
                label: "Bolsa tras una piedra suelta".into(),
            },
            TreasureCard::Gold {
                amount: 25,
                label: "Bolsa tras una piedra suelta".into(),
            },
            TreasureCard::Gold {
                amount: 50,
                label: "Cofre con joyas".into(),
            },
            TreasureCard::Gold {
                amount: 50,
                label: "Cofre con joyas".into(),
            },
            TreasureCard::Potion(potion::heroic_potion()),
            TreasureCard::Potion(potion::defense_potion()),
            TreasureCard::Potion(potion::strength_potion()),
            TreasureCard::Potion(potion::healing_potion()),
            TreasureCard::Potion(potion::healing_potion()),
            TreasureCard::Potion(potion::healing_potion()),
            TreasureCard::Hazard {
                name: "Foso poco profundo".into(),
                description: "El suelo cede: pierdes 1 Punto y termina tu turno.".into(),
                damage: 1,
            },
            TreasureCard::Hazard {
                name: "Foso poco profundo".into(),
                description: "El suelo cede: pierdes 1 Punto y termina tu turno.".into(),
                damage: 1,
            },
            TreasureCard::Hazard {
                name: "Flecha oculta".into(),
                description: "Una flecha sale de la pared: pierdes 1 Punto.".into(),
                damage: 1,
            },
            TreasureCard::Hazard {
                name: "Flecha oculta".into(),
                description: "Una flecha sale de la pared: pierdes 1 Punto.".into(),
                damage: 1,
            },
        ];
        for _ in 0..6 {
            cards.push(TreasureCard::WanderingMonster);
        }
        cards.push(TreasureCard::Nothing);
        Self { cards }
    }

    /// Delthrak: añade las dos cartas de tesoro de la expansión (Antigua
    /// Reliquia Enana, 50 oro; Corazón Esmeralda de Delthrak, 75 oro).
    pub fn delthrak() -> Self {
        let mut deck = Self::full();
        deck.cards.push(TreasureCard::Gold {
            amount: 50,
            label: "Antigua Reliquia Enana".into(),
        });
        deck.cards.push(TreasureCard::Gold {
            amount: 75,
            label: "Corazón Esmeralda de Delthrak".into(),
        });
        deck
    }

    /// Mazo barajado con los dados inyectados (determinista en tests).
    pub fn shuffled(dice: &mut dyn Dice) -> Self {
        let mut deck = Self::full();
        deck.shuffle(dice);
        deck
    }

    pub fn with_cards(cards: Vec<TreasureCard>) -> Self {
        Self { cards }
    }

    pub fn shuffle(&mut self, dice: &mut dyn Dice) {
        for i in (1..self.cards.len()).rev() {
            let roll = dice.d6() as usize;
            let j = (roll + i) % (i + 1);
            self.cards.swap(i, j);
        }
    }

    pub fn remaining(&self) -> usize {
        self.cards.len()
    }

    pub fn draw(&mut self) -> Option<TreasureCard> {
        if self.cards.is_empty() {
            return None;
        }
        Some(self.cards.remove(0))
    }

    /// Devuelve una carta al final del mazo (peligros y errantes).
    pub fn return_to_deck(&mut self, card: TreasureCard, _dice: &mut dyn Dice) {
        self.cards.push(card);
    }
}

impl Default for TreasureDeck {
    fn default() -> Self {
        Self::full()
    }
}
