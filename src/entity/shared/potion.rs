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
    /// Elixir de Vida: revive a un Héroe caído con todos sus PC y PM.
    Revive,
    /// Restaura Cuerpo y Mente (Poción de Restablecimiento / Restauración).
    RestoreBodyMind(u8, u8),
    /// Recupera N hechizos ya lanzados (Poción de Magia / del Recuerdo).
    RestoreSpells(u8),
    /// Poción de Batalla/Combate: permite repetir una tirada de ataque floja.
    Battle,
    /// Celeridad: hasta 12 casillas y dos ataques; termina al recibir daño.
    Celerity,
    /// Grog Ogro: tira 1 dado de combate; calavera = pierde 1 Punto Mental.
    Grog,
    /// Poción de Visión: revela trampas y puertas secretas en línea de visión.
    Vision,
    /// Poción de Destreza: +5 a la próxima tirada de movimiento o salto de
    /// foso automático.
    Dexterity,
    /// Poción de Fuerza Gélida: doble daño en el próximo ataque con arma.
    FrostStrength,
    /// Poción de Furia de Batalla/Combate: dos ataques mientras haya monstruos
    /// en la línea de visión.
    BattleFury,
    /// Poción de Piel Congelada: +2 dados de defensa mientras haya monstruos
    /// en la línea de visión.
    FrozenSkin,
    /// Poción de Resistencia Mágica: anula el siguiente hechizo hostil.
    MagicResistance,
    /// Poción de Calidez: restaura 2 PC si el último daño fue de frío; si no, 1.
    Warmth,
    /// Poción de Restauración Superior: restaura todos los PC y PM.
    SupremeRestore,
    /// Poción de Curación de la Maldición del Hombre Lobo.
    CureLycanthropy,
    /// Poción de Destino Imprevisible: efecto aleatorio del mazo de Alquimia.
    UnpredictableFate,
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
            PotionEffect::Revive => "revive a un Héroe caído".into(),
            PotionEffect::RestoreBodyMind(b, m) => {
                format!("restaura {b} Cuerpo y {m} Mente")
            }
            PotionEffect::RestoreSpells(n) => format!("recupera {n} hechizo(s)"),
            PotionEffect::Battle => "repite una tirada de ataque".into(),
            PotionEffect::Celerity => "movimiento 12 y dos ataques".into(),
            PotionEffect::Grog => "prueba de veneno (1 PM si calavera)".into(),
            PotionEffect::Vision => "revela trampas y puertas secretas".into(),
            PotionEffect::Dexterity => "+5 movimiento o salto de foso".into(),
            PotionEffect::FrostStrength => "doble daño en el próximo ataque".into(),
            PotionEffect::BattleFury => "dos ataques con monstruos a la vista".into(),
            PotionEffect::FrozenSkin => "+2 defensa con monstruos a la vista".into(),
            PotionEffect::MagicResistance => "anula el siguiente hechizo hostil".into(),
            PotionEffect::Warmth => "restaura daño de frío (o 1 PC)".into(),
            PotionEffect::SupremeRestore => "restaura todos los PC y PM".into(),
            PotionEffect::CureLycanthropy => "cura la licantropía".into(),
            PotionEffect::UnpredictableFate => "efecto aleatorio de Alquimia".into(),
        }
    }

    /// ¿Puede salvar de la muerte a 0 Puntos Corporales?
    pub fn saves_from_death(&self) -> bool {
        matches!(
            self.effect,
            PotionEffect::Restore(_)
                | PotionEffect::RestoreRedDie
                | PotionEffect::FullRestore
                | PotionEffect::RestoreBodyMind(_, _)
                | PotionEffect::SupremeRestore
                | PotionEffect::Warmth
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

/// Poción de Curación de Delthrak (500): 1 dado rojo. Nombre heredado con
/// sufijo, conservado para guardados y catálogos antiguos.
pub fn delthrak_healing_potion() -> Potion {
    Potion::new(
        "Poción de curación (Delthrak)",
        "Restaura 1 Dado Rojo. No supera tu máximo.",
        500,
        PotionEffect::RestoreRedDie,
    )
}

/// Poción de curación contextual en la campaña de Delthrak: allí se llama
/// simplemente "Poción de curación", cuesta 500 y restaura 1 Dado Rojo.
pub fn delthrak_campaign_healing_potion() -> Potion {
    Potion::new(
        "Poción de curación",
        "Restaura 1 Dado Rojo. No supera tu máximo.",
        500,
        PotionEffect::RestoreRedDie,
    )
}

/// Resuelve un nombre de poción teniendo en cuenta que en Delthrak la
/// "Poción de curación" es la de 1 Dado Rojo (500), mientras que en el
/// resto de campañas es la de 2 PC (200).
pub fn by_name_for(name: &str, delthrak: bool) -> Option<Potion> {
    let lower = name.trim().to_lowercase();
    if matches!(
        lower.as_str(),
        "pocion de curacion (delthrak)" | "poción de curación (delthrak)"
    ) {
        return delthrak.then(delthrak_campaign_healing_potion);
    }
    if matches!(lower.as_str(), "pocion de curacion" | "poción de curación") {
        return Some(if delthrak {
            delthrak_campaign_healing_potion()
        } else {
            shop_healing_potion()
        });
    }
    by_name(name)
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
        "pocion de restablecimiento" | "poción de restablecimiento" => Some(Potion::new(
            "Poción de Restablecimiento",
            "Restaura Cuerpo y Mente (aproximada a restauración completa).",
            0,
            PotionEffect::FullRestore,
        )),
        "pocion de restauracion" | "poción de restauración" => Some(Potion::new(
            "Poción de Restauración",
            "Restaura Cuerpo y Mente (aproximada a restauración completa).",
            0,
            PotionEffect::FullRestore,
        )),
        "elixir de vida" => Some(Potion::new(
            "Elixir de Vida",
            "Devuelve la vida a un Héroe caído con todos sus Puntos Corporales y Mentales.",
            0,
            PotionEffect::Revive,
        )),
        "pocion de calidez" | "poción de calidez" => Some(Potion::new(
            "Poción de Calidez",
            "Restaura 2 PC (1 PC fuera de daño de frío).",
            0,
            PotionEffect::Restore(2),
        )),
        "pocion de resistencia magica" | "poción de resistencia mágica" => Some(Potion::new(
            "Poción de Resistencia Mágica",
            "Aproximada a +2 defensa contra el siguiente ataque.",
            0,
            PotionEffect::Defense,
        )),
        "pocion de furia de batalla" | "poción de furia de batalla" => Some(Potion::new(
            "Poción de Furia de Batalla",
            "Aproximada a dos ataques (solo Bárbaro).",
            0,
            PotionEffect::Heroic,
        )),
        "pocion de fuerza gelida" | "poción de fuerza gélida" => Some(Potion::new(
            "Poción de Fuerza Gélida",
            "Aproximada a +2 dados al siguiente ataque (solo Bárbaro).",
            0,
            PotionEffect::Strength,
        )),
        "pocion de rejuvenecimiento" | "poción de rejuvenecimiento" => Some(Potion::new(
            "Poción de Rejuvenecimiento",
            "Restaura 1 dado rojo de PC (hasta 6).",
            0,
            PotionEffect::RestoreRedDie,
        )),
        "pocion de piel congelada" | "poción de piel congelada" => Some(Potion::new(
            "Poción de Piel Congelada",
            "Aproximada a +2 defensa (solo Bárbaro).",
            0,
            PotionEffect::Defense,
        )),
        "pocion de curacion de la maldicion del hombre lobo"
        | "poción de curación de la maldición del hombre lobo" => Some(Potion::new(
            "Poción de Curación de la Maldición",
            "Cura la licantropía (aproximada a restauración completa).",
            0,
            PotionEffect::FullRestore,
        )),
        "pocion de destreza" | "poción de destreza" => Some(Potion::new(
            "Poción de Destreza",
            "Aproximada a doble movimiento.",
            0,
            PotionEffect::Speed,
        )),
        "pocion de vision" | "poción de visión" => Some(Potion::new(
            "Poción de Visión",
            "Aproximada a recuperar 3 hechizos.",
            0,
            PotionEffect::Magic,
        )),
        "pocion de sabiduria" | "poción de sabiduría" => Some(wisdom_potion()),
        _ => None,
    }
}

/// Construye la poción exacta de una carta del catálogo (`cartas.txt`),
/// conservando su nombre/descripción/precio literales.
pub fn from_card(card: &crate::game::cartas::CardText) -> Option<Potion> {
    let key = card.clave();
    let price = card.precio.unwrap_or(0);
    let effect = match key.as_str() {
        "pocion curativa" | "pocion de rejuvenecimiento" => PotionEffect::RestoreRedDie,
        "pocion heroica" => PotionEffect::Heroic,
        "pocion de defensa" => PotionEffect::Defense,
        "pocion de fuerza" => PotionEffect::Strength,
        "pocion de velocidad" => {
            if price >= 500 {
                PotionEffect::Celerity
            } else {
                PotionEffect::Speed
            }
        }
        "pocion de magia" => PotionEffect::RestoreSpells(3),
        "pocion del recuerdo" => PotionEffect::RestoreSpells(1),
        "pocion de curacion mayor" => PotionEffect::Restore(4),
        "pocion de curacion menor" => PotionEffect::Restore(2),
        "pocion de curacion" => {
            if price >= 500 {
                PotionEffect::RestoreRedDie
            } else {
                PotionEffect::Restore(2)
            }
        }
        "pocion de restablecimiento" => PotionEffect::RestoreBodyMind(1, 1),
        "pocion de restauracion" => {
            if price >= 800 {
                PotionEffect::SupremeRestore
            } else {
                PotionEffect::RestoreBodyMind(1, 1)
            }
        }
        "pocion de restauracion superior" => PotionEffect::SupremeRestore,
        "pocion de curacion de la maldicion del hombre lobo" => PotionEffect::CureLycanthropy,
        "antidoto contra venenos" | "antidoto de veneno" | "pocion de sangre de serpiente" => {
            PotionEffect::SnakeBlood
        }
        "pocion de batalla" | "pocion de combate" => PotionEffect::Battle,
        "pocion furia de batalla" | "pocion de furia de combate" => PotionEffect::BattleFury,
        "pocion de fuerza gelida" => PotionEffect::FrostStrength,
        "pocion de piel congelada" => PotionEffect::FrozenSkin,
        "pocion de resistencia magica" => PotionEffect::MagicResistance,
        "pocion de calidez" => PotionEffect::Warmth,
        "pocion de destreza" => PotionEffect::Dexterity,
        "pocion de vision" | "pocion de la vision" => PotionEffect::Vision,
        "pocion de la sabiduria ancestral" => PotionEffect::Wisdom,
        "elixir de pasos de arana" => PotionEffect::SpiderSteps,
        "pocion elfica curativa" => PotionEffect::SupremeRestore,
        "celeridad" => PotionEffect::Celerity,
        "grog ogro" => PotionEffect::Grog,
        "elixir de vida" => PotionEffect::Revive,
        "pocion de destino imprevisible" => PotionEffect::UnpredictableFate,
        _ => return None,
    };
    Some(Potion::new(
        card.nombre.clone(),
        card.texto.clone(),
        price,
        effect,
    ))
}
