use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Duration {
    /// Hasta el final del turno actual.
    Turn,
    /// Hasta el final de la ronda (turno de héroes + turno de Zargon).
    Round,
    /// Hasta el final de la misión.
    Mission,
    /// Mientras se lleve el objeto / para siempre.
    Permanent,
}

/// Efecto acumulable que altera el comportamiento de una entidad.
/// Las cartas, artefactos y habilidades de expansión se modelan con esto.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Modifier {
    pub label: String,
    pub extra_attacks: u8,
    pub attack_bonus: i8,
    pub defense_bonus: i8,
    pub movement_bonus: i8,
    pub duration: Duration,
}

impl Modifier {
    pub fn new(label: impl Into<String>, duration: Duration) -> Self {
        Self {
            label: label.into(),
            extra_attacks: 0,
            attack_bonus: 0,
            defense_bonus: 0,
            movement_bonus: 0,
            duration,
        }
    }

    pub fn extra_attacks(mut self, amount: u8) -> Self {
        self.extra_attacks = amount;
        self
    }

    pub fn attack_bonus(mut self, amount: i8) -> Self {
        self.attack_bonus = amount;
        self
    }

    pub fn defense_bonus(mut self, amount: i8) -> Self {
        self.defense_bonus = amount;
        self
    }

    pub fn movement_bonus(mut self, amount: i8) -> Self {
        self.movement_bonus = amount;
        self
    }
}
