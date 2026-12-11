use serde::{Deserialize, Serialize};

/// Habilidades base de una criatura. Las expansiones y las cartas pueden
/// añadir modificadores temporales o permanentes por encima de estos valores.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Abilities {
    /// Ataques extra por turno (un oso polar de guerra, un objeto mágico...).
    pub extra_attacks: u8,
    /// Bonus plano a los dados de ataque.
    pub attack_bonus: i8,
    /// Bonus plano a los dados de defensa.
    pub defense_bonus: i8,
    /// Bonus de movimiento (solo monstruos; los héroes usan dados).
    pub movement_bonus: i8,
    /// Puede abrir puertas (los héroes sí; los monstruos no por defecto).
    pub can_open_doors: bool,
    /// Puede atacar en diagonal sin importar el arma.
    pub can_attack_diagonal: bool,
    /// Activa trampas al pisarlas (héroes sí; monstruos no por defecto).
    pub triggers_traps: bool,
    /// Puede atravesar fosos sin caer (los monstruos siempre saltan).
    pub can_cross_pits: bool,
    /// Puede atravesar casillas ocupadas por monstruos (Pícaro).
    pub can_pass_through_monsters: bool,
    /// Ataque a distancia natural (arqueros, criaturas con proyectiles).
    pub ranged: bool,
    pub range: u32,
    /// Inmune a hechizos de daño.
    pub magic_resistant: bool,
    /// Inmune solo a los hechizos de fuego (Balur).
    #[serde(default)]
    pub fire_immune: bool,
}

impl Abilities {
    pub fn hero() -> Self {
        Self {
            extra_attacks: 0,
            attack_bonus: 0,
            defense_bonus: 0,
            movement_bonus: 0,
            can_open_doors: true,
            can_attack_diagonal: false,
            triggers_traps: true,
            can_cross_pits: false,
            can_pass_through_monsters: false,
            ranged: false,
            range: 1,
            magic_resistant: false,
            fire_immune: false,
        }
    }

    pub fn monster() -> Self {
        Self {
            extra_attacks: 0,
            attack_bonus: 0,
            defense_bonus: 0,
            movement_bonus: 0,
            can_open_doors: false,
            can_attack_diagonal: false,
            triggers_traps: false,
            can_cross_pits: true,
            can_pass_through_monsters: false,
            ranged: false,
            range: 1,
            magic_resistant: false,
            fire_immune: false,
        }
    }
}

impl Default for Abilities {
    fn default() -> Self {
        Self::monster()
    }
}
