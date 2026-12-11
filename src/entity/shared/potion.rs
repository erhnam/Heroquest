use serde::{Deserialize, Serialize};

/// Efecto de una poción. Las de combate se aplican como modificadores o
/// banderas y se consumen al usarlas.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PotionEffect {
    /// Restaura N Puntos Corporales (sin superar el máximo).
    Restore(u8),
    /// Restaura 1d6 Puntos Corporales (Poción Curativa del tesoro).
    RestoreRedDie,
    /// Restauración completa.
    FullRestore,
    /// Dos ataques en lugar de uno (Poción Heroica).
    Heroic,
    /// +2 dados la próxima vez que te defiendas (Poción de Defensa).
    Defense,
    /// +2 dados la próxima vez que ataques (Poción de Fuerza).
    Strength,
    /// Doble de dados la próxima vez que te muevas (Poción de Velocidad).
    Speed,
    /// Recupera hasta 3 hechizos ya lanzados (Poción de Magia).
    Magic,
    /// Poción de Sabiduría: recupera todo lo usado (1 por misión).
    Wisdom,
    /// Pasos de Araña: ignora fosos, trampas, muebles y monstruos.
    SpiderSteps,
    /// Sangre de Serpiente: cura la parálisis del veneno.
    SnakeBlood,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Potion {
    pub name: String,
    pub description: String,
    pub price: u32,
    pub effect: PotionEffect,
}

impl Potion {
    pub fn new(
        name: impl Into<String>,
        description: impl Into<String>,
        price: u32,
        effect: PotionEffect,
    ) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
            price,
            effect,
        }
    }

    /// Texto corto del efecto para la UI.
    pub fn effect_text(&self) -> String {
        match &self.effect {
            PotionEffect::Restore(n) => format!("restaura {n}"),
            PotionEffect::RestoreRedDie => "restaura 1 dado rojo".into(),
            PotionEffect::FullRestore => "restauración completa".into(),
            PotionEffect::Heroic => "dos ataques".into(),
            PotionEffect::Defense => "+2 defensa próxima".into(),
            PotionEffect::Strength => "+2 ataque próximo".into(),
            PotionEffect::Speed => "doble movimiento".into(),
            PotionEffect::Magic => "recupera 3 hechizos".into(),
            PotionEffect::Wisdom => "recupera todo (1/misión)".into(),
            PotionEffect::SpiderSteps => "ignora peligros".into(),
            PotionEffect::SnakeBlood => "cura veneno".into(),
        }
    }

    /// ¿Puede salvar de la muerte a 0 Puntos Corporales?
    pub fn saves_from_death(&self) -> bool {
        matches!(
            self.effect,
            PotionEffect::Restore(_) | PotionEffect::RestoreRedDie | PotionEffect::FullRestore
        )
    }
}

/// Tesoro: restaura 1 dado rojo (texto oficial).
pub fn healing_potion() -> Potion {
    Potion::new(
        "Poción curativa",
        "Restaura tantos Puntos Corporales como un Dado Rojo. Beber no es una acción.",
        0,
        PotionEffect::RestoreRedDie,
    )
}

/// Tesoro raro: restauración completa.
pub fn greater_healing_potion() -> Potion {
    Potion::new(
        "Gran poción curativa",
        "Restaura todos los Puntos Corporales. Beber no es una acción.",
        0,
        PotionEffect::FullRestore,
    )
}

/// Tesoro: dos ataques en lugar de uno.
pub fn heroic_potion() -> Potion {
    Potion::new(
        "Poción heroica",
        "Si la bebes antes de atacar, haces dos ataques en lugar de uno.",
        0,
        PotionEffect::Heroic,
    )
}

/// Tesoro: +2 dados la próxima defensa.
pub fn defense_potion() -> Potion {
    Potion::new(
        "Poción de defensa",
        "+2 Dados de Combate la próxima vez que te defiendas.",
        0,
        PotionEffect::Defense,
    )
}

/// Tesoro: +2 dados el próximo ataque.
pub fn strength_potion() -> Potion {
    Potion::new(
        "Poción de fuerza",
        "+2 Dados de Combate la próxima vez que ataques.",
        0,
        PotionEffect::Strength,
    )
}

/// Tienda del Alquimista (precios Mythic): restaura 2.
pub fn shop_healing_potion() -> Potion {
    Potion::new(
        "Poción de curación",
        "Restaura hasta 2 Puntos Corporales perdidos.",
        200,
        PotionEffect::Restore(2),
    )
}

/// Tienda del Alquimista: restaura 4.
pub fn shop_greater_healing_potion() -> Potion {
    Potion::new(
        "Poción de curación mayor",
        "Restaura hasta 4 Puntos Corporales perdidos.",
        400,
        PotionEffect::Restore(4),
    )
}

/// Tienda del Alquimista: recupera hasta 3 hechizos lanzados.
pub fn magic_potion() -> Potion {
    Potion::new(
        "Poción de magia",
        "Un lanzador recupera hasta 3 hechizos ya lanzados.",
        400,
        PotionEffect::Magic,
    )
}

/// Poción de Sabiduría Ancestral: recupera todo lo usado (1 por misión).
pub fn wisdom_potion() -> Potion {
    Potion::new(
        "Poción de sabiduría ancestral",
        "Recupera hechizos y habilidades usados. Solo una por misión.",
        400,
        PotionEffect::Wisdom,
    )
}

/// Elixir de Pasos de Araña: ignora fosos, trampas, muebles y monstruos.
pub fn spider_potion() -> Potion {
    Potion::new(
        "Elixir de pasos de araña",
        "Muévete sin sufrir efectos de fosos, trampas, muebles y monstruos.",
        100,
        PotionEffect::SpiderSteps,
    )
}

/// Poción de Sangre de Serpiente: cura la parálisis del veneno.
pub fn snake_potion() -> Potion {
    Potion::new(
        "Poción de sangre de serpiente",
        "Cura la parálisis causada por criaturas venenosas.",
        50,
        PotionEffect::SnakeBlood,
    )
}

/// Poción de Curación de Delthrak (500): 1 dado rojo.
pub fn delthrak_healing_potion() -> Potion {
    Potion::new(
        "Poción de curación",
        "Restaura 1 Dado Rojo. No supera tu máximo.",
        500,
        PotionEffect::RestoreRedDie,
    )
}

/// Armería: doble de dados el próximo movimiento.
pub fn speed_potion() -> Potion {
    Potion::new(
        "Poción de velocidad",
        "Tira el doble de Dados la próxima vez que te muevas.",
        200,
        PotionEffect::Speed,
    )
}

pub fn by_name(name: &str) -> Option<Potion> {
    match name.trim().to_lowercase().as_str() {
        "pocion curativa" | "poción curativa" | "healing" | "healing potion" => {
            Some(healing_potion())
        }
        "gran pocion curativa"
        | "gran poción curativa"
        | "greater healing"
        | "pocion de curacion mayor"
        | "poción de curación mayor" => Some(shop_greater_healing_potion()),
        "pocion de curacion" | "poción de curación" => Some(shop_healing_potion()),
        "pocion heroica" | "poción heroica" | "heroic" => Some(heroic_potion()),
        "pocion de defensa" | "poción de defensa" => Some(defense_potion()),
        "pocion de fuerza" | "poción de fuerza" => Some(strength_potion()),
        "pocion de velocidad" | "poción de velocidad" => Some(speed_potion()),
        "pocion de magia" | "poción de magia" => Some(magic_potion()),
        "pocion de sabiduria ancestral"
        | "poción de sabiduría ancestral"
        | "sabiduria"
        | "sabiduría" => Some(wisdom_potion()),
        "elixir de pasos de arana"
        | "elixir de pasos de araña"
        | "pasos de arana"
        | "pasos de araña" => Some(spider_potion()),
        "pocion de sangre de serpiente"
        | "poción de sangre de serpiente"
        | "sangre de serpiente" => Some(snake_potion()),
        "pocion elfica curativa" | "poción élfica curativa" => Some(greater_healing_potion()),
        _ => None,
    }
}
