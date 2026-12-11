use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Identity {
    pub name: String,
    pub race: String,
    pub class: String,
    /// El Enano puede desactivar trampas sin Conjunto de Herramientas.
    pub can_always_disarm: bool,
}

impl Identity {
    pub fn new(name: impl Into<String>, race: impl Into<String>, class: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            race: race.into(),
            class: class.into(),
            can_always_disarm: false,
        }
    }
}

impl Default for Identity {
    fn default() -> Self {
        Self::new("Generic Hero", "Generic Race", "Generic Class")
    }
}
