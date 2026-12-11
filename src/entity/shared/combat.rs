use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Combat {
    /// Dados de ataque (para héroes, los del arma; para monstruos, los naturales).
    pub attack: u8,
    /// Dados de defensa base.
    pub defense: u8,
}

impl Default for Combat {
    fn default() -> Self {
        Self {
            attack: 1,
            defense: 1,
        }
    }
}
