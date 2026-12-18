use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AttackType {
    Melee,
    Ranged,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Weapon {
    pub name: String,
    pub attack_dice: u8,
    /// Permite atacar en diagonal (solo cuerpo a cuerpo).
    pub allows_diagonal: bool,
    pub attack_type: AttackType,
    /// Alcance en casillas para armas a distancia.
    pub range: u32,
    /// Distancia mínima (la Ballesta no dispara a adyacente: 2).
    pub min_range: u32,
    /// Arma arrojadiza: se pierde tras un ataque a distancia.
    pub thrown_lost: bool,
    /// Arma contundente: impacta con escudos y puede aturdir.
    #[serde(default)]
    pub blunt: bool,
}

impl Weapon {
    pub fn new(
        name: impl Into<String>,
        attack_dice: u8,
        allows_diagonal: bool,
        attack_type: AttackType,
        range: u32,
    ) -> Self {
        Self {
            name: name.into(),
            attack_dice,
            allows_diagonal,
            attack_type,
            range,
            min_range: 1,
            thrown_lost: false,
            blunt: false,
        }
    }

    pub fn blunt(mut self) -> Self {
        self.blunt = true;
        self
    }

    pub fn no_adjacent(mut self) -> Self {
        self.min_range = 2;
        self
    }

    pub fn throwable(mut self) -> Self {
        self.attack_type = AttackType::Ranged;
        self.range = 6;
        self.thrown_lost = true;
        self
    }

    pub fn is_ranged(&self) -> bool {
        matches!(self.attack_type, AttackType::Ranged)
    }

    /// ¿Arma metálica? (para Oxidación; el Bastón es de madera).
    pub fn is_metal(&self) -> bool {
        !matches!(self.name.as_str(), "Bastón" | "Staff")
    }
}

pub fn dagger() -> Weapon {
    // La daga puede lanzarse a lo visible, pero se pierde.
    Weapon::new("Daga", 1, false, AttackType::Ranged, 6).throwable()
}

/// Daga Mágica Arrojadiza: al lanzarse causa siempre 1 de daño y el monstruo
/// no se defiende; se pierde al usarla.
pub fn magic_throwing_dagger() -> Weapon {
    Weapon::new("Daga Mágica Arrojadiza", 1, false, AttackType::Ranged, 6).throwable()
}

pub fn dwarven_axe() -> Weapon {
    // El Hacha Enana puede lanzarse a lo visible, pero se pierde.
    Weapon::new("Hacha Enana", 2, false, AttackType::Ranged, 6).throwable()
}

pub fn short_sword() -> Weapon {
    Weapon::new("Espada Corta", 2, false, AttackType::Melee, 1)
}

pub fn broad_sword() -> Weapon {
    Weapon::new("Espada Ancha", 3, false, AttackType::Melee, 1)
}

pub fn long_sword() -> Weapon {
    Weapon::new("Espada Larga", 3, true, AttackType::Melee, 1)
}

pub fn small_axe() -> Weapon {
    Weapon::new("Hacha Pequeña", 2, false, AttackType::Melee, 1)
}

pub fn battle_axe() -> Weapon {
    // 4 dados; no se puede combinar con Escudo; no Mago.
    Weapon::new("Hacha de Batalla", 4, false, AttackType::Melee, 1)
}

pub fn rapier() -> Weapon {
    // Estoque: 2 dados y diagonal; no Mago.
    Weapon::new("Estoque", 2, true, AttackType::Melee, 1)
}

pub fn wand() -> Weapon {
    // Varita: 3 dados a distancia; solo la Bruja.
    Weapon::new("Varita", 3, false, AttackType::Ranged, 99)
}

pub fn staff() -> Weapon {
    Weapon::new("Bastón", 1, true, AttackType::Melee, 1)
}

/// Martillo de Guerra: 3 dados de combate y contundente. No lo puede usar el Mago.
pub fn war_hammer() -> Weapon {
    Weapon::new("Martillo de Guerra", 3, false, AttackType::Melee, 1).blunt()
}

pub fn bow() -> Weapon {
    Weapon::new("Arco", 2, false, AttackType::Ranged, 6)
}

pub fn crossbow() -> Weapon {
    Weapon::new("Ballesta", 3, false, AttackType::Ranged, 6).no_adjacent()
}

/// Artefacto de la misión 11: espada corta que ataca dos veces a los orcos.
pub fn azote_de_orcos() -> Weapon {
    Weapon::new("Azote de Orcos", 2, false, AttackType::Melee, 1)
}

/// Báculo Mágico (misión 12): se aproxima al Bastón del catálogo.
pub fn baculo_magico() -> Weapon {
    Weapon::new("Báculo Mágico", 1, false, AttackType::Melee, 1)
}

/// Filo del Espíritu (misión 13): 3 dados; 4 contra muertos vivientes.
pub fn filo_del_espiritu() -> Weapon {
    Weapon::new("Filo del Espíritu", 3, false, AttackType::Melee, 1)
}

/// Busca un arma por nombre (acepta nombres del mapa en inglés o español).
pub fn by_name(name: &str) -> Option<Weapon> {
    match name.trim().to_ascii_lowercase().as_str() {
        "dagger" | "daga" => Some(dagger()),
        "short_sword" | "short sword" | "espada corta" => Some(short_sword()),
        "broad_sword" | "broad sword" | "espada ancha" => Some(broad_sword()),
        "long_sword" | "long sword" | "espada larga" => Some(long_sword()),
        "small_axe" | "small axe" | "hacha" => Some(small_axe()),
        "dwarven_axe" | "hacha enana" => Some(dwarven_axe()),
        "battle_axe" | "hacha de batalla" => Some(battle_axe()),
        "rapier" | "estoque" => Some(rapier()),
        "wand" | "varita" => Some(wand()),
        "staff" | "baston" | "bastón" => Some(staff()),
        "martillo" | "maza" | "hammer" | "mace" | "warhammer" | "war_hammer" => Some(war_hammer()),
        "bow" | "arco" => Some(bow()),
        "crossbow" | "ballesta" => Some(crossbow()),
        "azote" | "azote de orcos" | "orc's bane" | "orcs bane" => Some(azote_de_orcos()),
        "báculo mágico" | "baculo magico" | "báculo" | "baculo" => Some(baculo_magico()),
        "filo del espíritu" | "filo del espiritu" | "spirit blade" => Some(filo_del_espiritu()),
        // Armas de expansión aproximadas al catálogo base.
        "espada larga de la fortuna" => Some(long_sword()),
        "daga mágica arrojadiza" | "daga magica arrojadiza" => Some(magic_throwing_dagger()),
        "varita de celeridad" => Some(wand()),
        "hacha de batalla de hielo" => Some(battle_axe()),
        "lanza de dragón" | "lanza de dragon" => Some(long_sword()),
        "filo del fantasma" => Some(filo_del_espiritu()),
        "báculo ancestral" | "baculo ancestral" => Some(staff()),
        "arco élfico de la venganza" | "arco elfico de la venganza" => Some(bow()),
        "espada larga de hueso" => Some(long_sword()),
        _ => None,
    }
}
