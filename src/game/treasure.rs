use serde::{Deserialize, Serialize};

use crate::dice::Dice;
use crate::entity::shared::{Potion, PotionEffect, potion};
use crate::game::card_pool::{CardCategory, CardPool};
use crate::game::cartas::{self, CardText};

/// Carta del mazo de Tesoro. Composición oficial (docs/fuentes/sistema-base.md
/// §3): 8 oros/joyas, 6 pociones, 4 peligros, 6 errantes y 1 nada (25 cartas).
/// Las de peligro y monstruo errante vuelven al final del mazo.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TreasureCard {
    Gold {
        amount: u32,
        label: String,
        #[serde(default)]
        card_id: Option<String>,
    },
    Potion(Potion),
    Hazard {
        name: String,
        description: String,
        damage: u8,
        #[serde(default)]
        card_id: Option<String>,
    },
    WanderingMonster,
    /// "A pesar de tu búsqueda minuciosa, no encuentras nada."
    Nothing,
    /// Carta de tesoro de una expansión: el texto sale de `cartas.txt` y su
    /// efecto concreto se resuelve por id en el tablero.
    Special {
        id: String,
    },
}

impl TreasureCard {
    fn carta(&self) -> Option<&'static CardText> {
        match self {
            TreasureCard::Gold { card_id, label, .. } => {
                if let Some(id) = card_id {
                    cartas::por_id(id)
                } else {
                    match label.as_str() {
                        "Gema en una bota vieja" => cartas::por_id("gema_35"),
                        "Monedas entre trapos" => cartas::por_id("oro_15"),
                        "Bolsa tras una piedra suelta" => cartas::por_id("oro_25"),
                        "Cofre con joyas" => cartas::por_id("joyas_50"),
                        "Antigua Reliquia Enana" => cartas::por_nombre_y_tipo(label, "Tesoro"),
                        "Corazón Esmeralda de Delthrak" => {
                            cartas::por_nombre_y_tipo(label, "Tesoro")
                        }
                        _ => cartas::por_nombre_y_tipo(label, "Tesoro"),
                    }
                }
            }
            TreasureCard::Potion(potion) => cartas::por_nombre_y_tipo(&potion.name, "Tesoro")
                .or_else(|| cartas::por_nombre_y_tipo(&potion.name, "Poción")),
            TreasureCard::Hazard { card_id, name, .. } => {
                if let Some(id) = card_id {
                    cartas::por_id(id)
                } else {
                    match name.as_str() {
                        "Foso poco profundo" => cartas::por_id("peligro_foso"),
                        "Flecha oculta" => cartas::por_id("peligro_flecha"),
                        _ => cartas::por_nombre_y_tipo(name, "Tesoro"),
                    }
                }
            }
            TreasureCard::WanderingMonster => {
                cartas::por_nombre_y_tipo("Monstruo Errante", "Tesoro")
            }
            TreasureCard::Nothing => cartas::por_nombre_y_tipo("Nada!", "Tesoro"),
            TreasureCard::Special { id } => cartas::por_id(id),
        }
    }

    /// Título real de la carta (catálogo) o el nombre de respaldo del motor.
    pub fn titulo(&self) -> String {
        if let Some(card) = self.carta() {
            return card.nombre.clone();
        }
        match self {
            TreasureCard::Gold { label, .. } => label.clone(),
            TreasureCard::Potion(potion) => {
                cartas::titulo_o(&potion.name, &potion.name).to_string()
            }
            TreasureCard::Hazard { name, .. } => name.clone(),
            TreasureCard::WanderingMonster => "Monstruo Errante".into(),
            TreasureCard::Nothing => "Nada!".into(),
            TreasureCard::Special { id } => id.clone(),
        }
    }

    /// Texto completo de la carta desde `cartas.txt`; si no existe en el
    /// catálogo, usa el texto de respaldo del motor.
    pub fn texto_carta(&self) -> String {
        if let Some(card) = self.carta() {
            return card.texto.clone();
        }
        match self {
            TreasureCard::Gold { amount, label, .. } => {
                format!("{label}: {amount} monedas de oro.")
            }
            TreasureCard::Potion(potion) => potion.description.clone(),
            TreasureCard::Hazard {
                name, description, ..
            } => {
                format!("¡{name}! {description}")
            }
            TreasureCard::WanderingMonster => {
                "¡Monstruo errante! Sale de su escondite y ataca.".into()
            }
            TreasureCard::Nothing => "A pesar de tu búsqueda minuciosa, no encuentras nada.".into(),
            TreasureCard::Special { id } => format!("Carta de tesoro '{id}'."),
        }
    }

    /// Aviso listo para mostrar: título + texto de carta.
    pub fn aviso(&self) -> String {
        if self.carta().is_some() {
            format!("{}\n\n{}", self.titulo(), self.texto_carta())
        } else {
            self.texto_carta()
        }
    }

    pub fn describe(&self) -> String {
        self.aviso()
    }

    /// Las cartas de peligro, veneno y monstruo errante vuelven al final del
    /// mazo; el resto se queda fuera al encontrarse.
    pub fn returns_to_deck(&self) -> bool {
        match self {
            TreasureCard::Hazard { .. } | TreasureCard::WanderingMonster => true,
            TreasureCard::Special { id } => {
                matches!(id.as_str(), "congelado_veneno" | "luna_veneno")
            }
            _ => false,
        }
    }
}

/// Convierte una carta del catálogo (tipo Tesoro) a la carta del mazo.
fn treasure_from_card(card: &CardText) -> Option<TreasureCard> {
    let id = card.id.as_str();
    let gold = match id {
        "gema_35" => Some(35),
        "oro_15" => Some(15),
        "oro_25" => Some(25),
        "joyas_50" => Some(50),
        "espejo_tesoro_escondido" => Some(300),
        "delthrak_antigua_reliquia_enana" => Some(50),
        "delthrak_corazon_esmeralda" => Some(75),
        _ => match card.clave().as_str() {
            "joyas!" => Some(50),
            "gema!" => Some(35),
            _ => None,
        },
    };
    if let Some(amount) = gold {
        return Some(TreasureCard::Gold {
            amount,
            label: card.nombre.clone(),
            card_id: Some(card.id.clone()),
        });
    }
    match card.clave().as_str() {
        "poción heroica"
        | "pocion heroica"
        | "poción de defensa"
        | "pocion de defensa"
        | "poción de fuerza"
        | "pocion de fuerza"
        | "poción curativa"
        | "pocion curativa"
        | "poción de curación de la maldición del hombre lobo"
        | "pocion de curacion de la maldicion del hombre lobo" => {
            let potion = match card.clave().as_str() {
                "poción heroica" | "pocion heroica" => potion::heroic_potion(),
                "poción de defensa" | "pocion de defensa" => potion::defense_potion(),
                "poción de fuerza" | "pocion de fuerza" => potion::strength_potion(),
                "poción curativa" | "pocion curativa" => potion::healing_potion(),
                _ => Potion::new(
                    card.nombre.clone(),
                    card.texto.clone(),
                    0,
                    PotionEffect::FullRestore,
                ),
            };
            return Some(TreasureCard::Potion(potion));
        }
        _ => {}
    }
    if id == "peligro_foso" || card.clave() == "peligro!" && card.texto.contains("suelo") {
        return Some(TreasureCard::Hazard {
            name: "Foso poco profundo".into(),
            description: card.texto.clone(),
            damage: 1,
            card_id: Some(card.id.clone()),
        });
    }
    if id == "peligro_flecha" {
        return Some(TreasureCard::Hazard {
            name: "Flecha oculta".into(),
            description: card.texto.clone(),
            damage: 1,
            card_id: Some(card.id.clone()),
        });
    }
    match card.clave().as_str() {
        "monstruo errante" => return Some(TreasureCard::WanderingMonster),
        "nada!" => return Some(TreasureCard::Nothing),
        _ => {}
    }
    // Cualquier otra carta de tipo Tesoro (expansiones) se conserva como
    // carta especial; su texto siempre sale del catálogo.
    Some(TreasureCard::Special {
        id: card.id.clone(),
    })
}

/// Mazo oficial de 25 cartas.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreasureDeck {
    cards: Vec<TreasureCard>,
}

impl TreasureDeck {
    /// Construye el mazo de Tesoro con las cartas de tipo Tesoro incluidas en
    /// la selección (Base + expansión elegida o selección personalizada).
    pub fn from_pool(pool: &CardPool) -> Self {
        let mut cards = Vec::new();
        for card in pool.cards_in_category(CardCategory::Treasure) {
            let Some(entry) = treasure_from_card(card) else {
                continue;
            };
            for _ in 0..card.copias.max(1) {
                cards.push(entry.clone());
            }
        }
        Self { cards }
    }

    pub fn full() -> Self {
        use crate::entity::shared::potion;
        let mut cards = vec![
            TreasureCard::Gold {
                amount: 35,
                label: "Gema en una bota vieja".into(),
                card_id: None,
            },
            TreasureCard::Gold {
                amount: 35,
                label: "Gema en una bota vieja".into(),
                card_id: None,
            },
            TreasureCard::Gold {
                amount: 15,
                label: "Monedas entre trapos".into(),
                card_id: None,
            },
            TreasureCard::Gold {
                amount: 15,
                label: "Monedas entre trapos".into(),
                card_id: None,
            },
            TreasureCard::Gold {
                amount: 25,
                label: "Bolsa tras una piedra suelta".into(),
                card_id: None,
            },
            TreasureCard::Gold {
                amount: 25,
                label: "Bolsa tras una piedra suelta".into(),
                card_id: None,
            },
            TreasureCard::Gold {
                amount: 50,
                label: "Cofre con joyas".into(),
                card_id: None,
            },
            TreasureCard::Gold {
                amount: 50,
                label: "Cofre con joyas".into(),
                card_id: None,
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
                card_id: None,
            },
            TreasureCard::Hazard {
                name: "Foso poco profundo".into(),
                description: "El suelo cede: pierdes 1 Punto y termina tu turno.".into(),
                damage: 1,
                card_id: None,
            },
            TreasureCard::Hazard {
                name: "Flecha oculta".into(),
                description: "Una flecha sale de la pared: pierdes 1 Punto.".into(),
                damage: 1,
                card_id: None,
            },
            TreasureCard::Hazard {
                name: "Flecha oculta".into(),
                description: "Una flecha sale de la pared: pierdes 1 Punto.".into(),
                damage: 1,
                card_id: None,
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
            card_id: Some("delthrak_antigua_reliquia_enana".into()),
        });
        deck.cards.push(TreasureCard::Gold {
            amount: 75,
            label: "Corazón Esmeralda de Delthrak".into(),
            card_id: Some("delthrak_corazon_esmeralda".into()),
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
