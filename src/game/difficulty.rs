//! Niveles de dificultad de Zargon. No cambian las estadísticas de las
//! criaturas: cambian sus tácticas (prioridad de objetivos, kiting y retirada).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Difficulty {
    /// Los monstruos van al héroe más cercano y no intentan mantener distancia.
    Easy,
    /// Prioridad por héroe frágil/lanzador y kiting básico a distancia.
    #[default]
    Normal,
    /// Añade prioridad a portadores de objetos de misión, evita quedar rodeado
    /// y prefiere retirarse a cobertura con línea de visión.
    Hard,
}

impl Difficulty {
    pub const ALL: [Difficulty; 3] = [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard];

    pub fn label(self) -> &'static str {
        match self {
            Difficulty::Easy => "Fácil",
            Difficulty::Normal => "Normal",
            Difficulty::Hard => "Difícil",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Difficulty::Easy => Difficulty::Normal,
            Difficulty::Normal => Difficulty::Hard,
            Difficulty::Hard => Difficulty::Easy,
        }
    }
}
