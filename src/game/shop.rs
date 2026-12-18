use crate::entity::shared::Potion;
use crate::entity::shared::potion;
use crate::entity::shared::weapon::{
    Weapon, battle_axe, bow, broad_sword, crossbow, dagger, dwarven_axe, long_sword, rapier,
    short_sword, staff, wand, war_hammer,
};

/// Efecto de un artículo de la Armería / Tienda del Alquimista.
#[derive(Debug, Clone)]
pub enum ShopEffect {
    Weapon(Weapon),
    /// Pieza de armadura permanente (id: helmet, shield, mail, bracers, plate, borin).
    Armor(&'static str),
    Tools,
    /// Bandolera de la Pícara (300): herramientas + siempre armada con Daga.
    Bandolier,
    HolyWater,
    Potion(Potion),
}

#[derive(Debug, Clone)]
pub struct ShopItem {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub price: u32,
    /// El Mago no puede llevarlo.
    pub no_mage: bool,
    pub effect: ShopEffect,
}

fn item(
    id: &'static str,
    name: &'static str,
    description: &'static str,
    price: u32,
    no_mage: bool,
    effect: ShopEffect,
) -> ShopItem {
    ShopItem {
        id,
        name,
        description,
        price,
        no_mage,
        effect,
    }
}

/// Catálogo oficial de la Armería (textos en docs/fuentes/sistema-base.md §2)
/// más pociones de la Tienda del Alquimista (precios Mythic).
///
/// Sin contexto de campaña se usa el catálogo fuera de Delthrak.
pub fn catalog() -> Vec<ShopItem> {
    catalog_for(false)
}

/// Catálogo contextual: en Delthrak la "Poción de curación" es la de 1 Dado
/// Rojo (500); en el resto de campañas es la de 2 PC (200) y no aparece la
/// variante de Delthrak.
pub fn catalog_for(delthrak: bool) -> Vec<ShopItem> {
    vec![
        item(
            "helmet",
            "Yelmo",
            "+1 defensa. No puede usarlo el Mago.",
            125,
            true,
            ShopEffect::Armor("helmet"),
        ),
        item(
            "shield",
            "Escudo",
            "+1 defensa. No combina con Hacha de Batalla ni Bastón. No Mago.",
            150,
            true,
            ShopEffect::Armor("shield"),
        ),
        item(
            "short_sword",
            "Espada corta",
            "2 dados de ataque. No puede usarla el Mago.",
            150,
            true,
            ShopEffect::Weapon(short_sword()),
        ),
        item(
            "dwarven_axe",
            "Hacha Enana",
            "2 dados; arrojadiza (se pierde).",
            200,
            false,
            ShopEffect::Weapon(dwarven_axe()),
        ),
        item(
            "tools",
            "Conjunto de herramientas",
            "Desactiva trampas descubiertas. 50% real con la carta.",
            250,
            false,
            ShopEffect::Tools,
        ),
        item(
            "bandolier",
            "Bandolera",
            "Herramientas de Pícara y Daga inagotable. Solo la Pícara.",
            300,
            false,
            ShopEffect::Bandolier,
        ),
        item(
            "broad_sword",
            "Espada ancha",
            "3 dados de ataque. No puede usarla el Mago.",
            250,
            true,
            ShopEffect::Weapon(broad_sword()),
        ),
        item(
            "rapier",
            "Estoque",
            "2 dados, ataca en diagonal. No puede usarlo el Mago.",
            250,
            true,
            ShopEffect::Weapon(rapier()),
        ),
        item(
            "wand",
            "Varita",
            "3 dados a distancia contra quien veas. Solo la Bruja.",
            125,
            false,
            ShopEffect::Weapon(wand()),
        ),
        item(
            "long_sword",
            "Espada larga",
            "3 dados, ataca en diagonal. No puede usarla el Mago.",
            350,
            true,
            ShopEffect::Weapon(long_sword()),
        ),
        item(
            "crossbow",
            "Ballesta",
            "3 dados a distancia (no adyacente). Flechas ilimitadas. No Mago.",
            350,
            true,
            ShopEffect::Weapon(crossbow()),
        ),
        item(
            "bow",
            "Arco",
            "2 dados a distancia. [D] Sin restricción de adyacencia impresa.",
            350,
            false,
            ShopEffect::Weapon(bow()),
        ),
        item(
            "holy_water",
            "Agua Bendita",
            "En lugar de atacar: mata a un Muerto Viviente adyacente.",
            400,
            false,
            ShopEffect::HolyWater,
        ),
        item(
            "battle_axe",
            "Hacha de Batalla",
            "4 dados. No combina con Escudo. No puede usarla el Mago.",
            450,
            true,
            ShopEffect::Weapon(battle_axe()),
        ),
        item(
            "warhammer",
            "Martillo de Guerra",
            "3 dados. Contundente: impacta con escudos y puede aturdir. No Mago.",
            275,
            true,
            ShopEffect::Weapon(war_hammer()),
        ),
        item(
            "mail",
            "Cota de Malla",
            "+1 defensa, combina con Yelmo/Escudo. No Mago.",
            500,
            true,
            ShopEffect::Armor("mail"),
        ),
        item(
            "bracers",
            "Brazaletes",
            "+1 defensa, combina con Yelmo/Escudo.",
            550,
            false,
            ShopEffect::Armor("bracers"),
        ),
        item(
            "plate",
            "Coraza",
            "+2 defensa pero solo 1 Dado Rojo al moverse. Combina. No Mago.",
            850,
            true,
            ShopEffect::Armor("plate"),
        ),
        item(
            "dagger",
            "Daga",
            "1 dado; arrojadiza (se pierde).",
            25,
            false,
            ShopEffect::Weapon(dagger()),
        ),
        item(
            "staff",
            "Bastón",
            "1 dado, ataca en diagonal. No combina con Escudo.",
            100,
            false,
            ShopEffect::Weapon(staff()),
        ),
        item(
            "potion_speed",
            "Poción de velocidad",
            "Tira el doble de Dados la próxima vez que te muevas.",
            200,
            false,
            ShopEffect::Potion(potion::speed_potion()),
        ),
        if delthrak {
            item(
                "potion_heal",
                "Poción de curación",
                "Tira 1 Dado Rojo y recupera ese número de PC (hasta el máximo).",
                500,
                false,
                ShopEffect::Potion(potion::delthrak_campaign_healing_potion()),
            )
        } else {
            item(
                "potion_heal",
                "Poción de curación",
                "Restaura hasta 2 Puntos Corporales.",
                200,
                false,
                ShopEffect::Potion(potion::shop_healing_potion()),
            )
        },
        item(
            "potion_great_heal",
            "Poción de curación mayor",
            "Restaura hasta 4 Puntos Corporales.",
            400,
            false,
            ShopEffect::Potion(potion::shop_greater_healing_potion()),
        ),
        item(
            "potion_magic",
            "Poción de magia",
            "Un lanzador recupera hasta 3 hechizos ya lanzados.",
            400,
            false,
            ShopEffect::Potion(potion::magic_potion()),
        ),
        item(
            "potion_wisdom",
            "Poción de la Sabiduría Ancestral",
            "Recupera cualquier hechizo o habilidad usado. Solo una por misión.",
            400,
            false,
            ShopEffect::Potion(potion::wisdom_potion()),
        ),
        item(
            "elixir_spider",
            "Elixir de Pasos de Araña",
            "Ignora fosos, Terrenos Peligrosos, muebles y monstruos hasta sufrir daño.",
            100,
            false,
            ShopEffect::Potion(potion::spider_potion()),
        ),
        item(
            "potion_snake",
            "Poción de Sangre de Serpiente",
            "Cura la parálisis causada por criaturas venenosas.",
            50,
            false,
            ShopEffect::Potion(potion::snake_potion()),
        ),
    ]
}

pub fn find(id: &str) -> Option<ShopItem> {
    find_for(id, false)
}

/// Busca un artículo en el catálogo contextual de la campaña. En Delthrak se
/// acepta también el id heredado `potion_heal_delthrak` como alias de la
/// "Poción de curación" contextual.
pub fn find_for(id: &str, delthrak: bool) -> Option<ShopItem> {
    let id = id.trim();
    let id = if delthrak && id == "potion_heal_delthrak" {
        "potion_heal"
    } else {
        id
    };
    catalog_for(delthrak).into_iter().find(|item| item.id == id)
}

/// Pieza de armadura que se puede encontrar como botín de misión (no se
/// compra en la tienda). Devuelve id, nombre, descripción y restricción de Mago.
pub fn armor_item(id: &str) -> Option<ShopItem> {
    let (id, name, description, no_mage) = match id.trim().to_ascii_lowercase().as_str() {
        "helmet" => ("helmet", "Yelmo", "+1 dado de defensa.", true),
        "shield" => ("shield", "Escudo", "+1 dado de defensa.", true),
        "mail" => ("mail", "Cota de malla", "+1 dado de defensa.", true),
        "bracers" => ("bracers", "Brazaletes", "+1 dado de defensa.", false),
        "plate" => ("plate", "Coraza", "+2 dados de defensa; ralentiza.", true),
        "borin" => (
            "borin",
            "Armadura de Borin",
            "+2 dados de defensa; no ralentiza. No puede usarla el Mago.",
            true,
        ),
        "wild_bracers" => (
            "wild_bracers",
            "Brazales de la Naturaleza",
            "+1 defensa; ignora muebles y Terrenos Peligrosos; +2 casillas de movimiento.",
            false,
        ),
        "tiara_gema" => (
            "tiara_gema",
            "Tiara de la Gema",
            "+1 defensa y +1 PC máximo. No se combina con el Casco.",
            false,
        ),
        "girdle" => (
            "girdle",
            "Cinturón del Poder",
            "+1 dado de ataque con armas de corta distancia. No puede usarlo el Mago.",
            true,
        ),
        _ => return None,
    };
    Some(item(
        id,
        name,
        description,
        0,
        no_mage,
        ShopEffect::Armor(id),
    ))
}

/// Artículo de la tienda cuyo efecto es dar el arma indicada (para aplicar
/// las mismas restricciones de equipo al botín encontrado).
pub fn find_weapon_item(weapon_name: &str) -> Option<ShopItem> {
    catalog().into_iter().find(|item| match &item.effect {
        ShopEffect::Weapon(w) => {
            w.name.eq_ignore_ascii_case(weapon_name.trim())
                || w.name
                    .replace(' ', "_")
                    .eq_ignore_ascii_case(&weapon_name.trim().replace(' ', "_"))
        }
        _ => false,
    })
}

/// Los héroes conservan el arma comprada si es igual o mejor que la inicial.
pub fn is_upgrade(current: &Option<Weapon>, candidate: &Weapon) -> bool {
    match current {
        None => true,
        Some(owned) => {
            candidate.attack_dice > owned.attack_dice
                || (candidate.attack_dice == owned.attack_dice
                    && (candidate.allows_diagonal || candidate.is_ranged())
                    && !(owned.allows_diagonal || owned.is_ranged()))
        }
    }
}

pub(crate) fn is_mage(entity: &crate::entity::Entity) -> bool {
    // La Bruja cuenta como Mago a efectos de equipo (reverso oficial).
    matches!(entity.identity.class.as_str(), "Mage" | "Warlock")
}

/// Incompatibilidades entre piezas de armadura/objetos (p. ej. Tiara de la
/// Gema y Casco en Delthrak).
pub fn armor_conflict(entity: &crate::entity::Entity, armor_id: &str) -> Option<String> {
    if armor_id == "tiara_gema" && entity.armor_items.iter().any(|i| i == "helmet") {
        return Some(format!(
            "{} lleva Casco: no puede combinar con la Tiara de la Gema.",
            entity.name()
        ));
    }
    if armor_id == "helmet" && entity.armor_items.iter().any(|i| i == "tiara_gema") {
        return Some(format!(
            "{} lleva Tiara de la Gema: no puede combinar con el Casco.",
            entity.name()
        ));
    }
    None
}

/// Restricciones para recibir una armadura/objeto (misma lógica que tienda
/// y botín): conflicto entre piezas, restricción de Mago/Bruja y de clase.
pub(crate) fn armor_deny_reason(entity: &crate::entity::Entity, armor_id: &str) -> Option<String> {
    if let Some(reason) = armor_conflict(entity, armor_id) {
        return Some(reason);
    }
    let item = armor_item(armor_id)?;
    if item.no_mage && is_mage(entity) {
        return Some(format!("{} no puede llevar {}.", entity.name(), item.name));
    }
    class_deny_reason(entity, &item)
}

/// Restricciones de equipo por clase (textos en docs/fuentes):
/// Pícara (solo dagas, honda y ballesta; cuero, sin escudos/cascos/metal),
/// Monje (dagas, ballestas, hachas de mano, espadas cortas y bastones; sin
/// armaduras/escudos/cascos) y Druida (sin metal).
pub(crate) fn class_deny_reason(entity: &crate::entity::Entity, item: &ShopItem) -> Option<String> {
    let class = entity.identity.class.as_str();
    let name = entity.name().to_string();
    match class {
        "Rogue" => match item.id {
            "dagger" | "crossbow" | "tools" | "bandolier" | "bracers" | "holy_water" => None,
            _ if item.id.starts_with("potion") => None,
            _ => Some(format!(
                "{name} solo puede llevar dagas, honda, ballesta y cuero."
            )),
        },
        "Monk" => match item.id {
            "dagger" | "crossbow" | "short_sword" | "staff" | "hand_axe" | "tools"
            | "holy_water" => None,
            _ if item.id.starts_with("potion") => None,
            _ => Some(format!(
                "{name} solo puede usar dagas, ballestas, hachas de mano, espadas cortas y bastones, sin armaduras ni escudos."
            )),
        },
        "WarriorPriest" => match item.id {
            // Solo armas contundentes y nada de cascos.
            "staff" | "warhammer" | "hammer" | "tools" | "holy_water" | "shield" | "mail"
            | "bracers" | "plate" | "borin" => None,
            _ if item.id.starts_with("potion") => None,
            "helmet" => Some(format!("{name} no puede utilizar cascos.")),
            _ => Some(format!("{name} solo puede utilizar armas contundentes.")),
        },
        "Druid" => match item.id {
            "helmet" | "mail" | "plate" | "borin" => {
                Some(format!("{name} no puede usar armaduras de metal."))
            }
            _ => None,
        },
        _ => None,
    }
}

/// Aplica la compra a una entidad. Devuelve el texto para el registro.
pub fn apply_purchase(
    entity: &mut crate::entity::Entity,
    item: &ShopItem,
) -> Result<String, String> {
    if item.no_mage && is_mage(entity) {
        return Err(format!("{} no puede llevar {}.", entity.name(), item.name));
    }
    if let Some(reason) = class_deny_reason(entity, item) {
        return Err(reason);
    }
    if item.id == "wand" && entity.identity.class != "Warlock" {
        return Err("Solo la Bruja puede usar la Varita.".into());
    }
    if item.id == "bandolier" && entity.identity.class != "Rogue" {
        return Err("Solo la Pícara puede usar la Bandolera.".into());
    }
    if entity.gold < item.price {
        return Err(format!(
            "{} solo tiene {} de oro; {} cuesta {}.",
            entity.name(),
            entity.gold,
            item.name,
            item.price
        ));
    }
    match &item.effect {
        ShopEffect::Weapon(weapon) => {
            if !is_upgrade(&entity.weapon, weapon) {
                return Err(format!("{} ya tiene un arma igual o mejor.", entity.name()));
            }
            entity.gold -= item.price;
            let attack = weapon.attack_dice;
            if !entity.weapons.iter().any(|w| w.name == weapon.name) {
                entity.weapons.push(weapon.clone());
            }
            entity.weapon = Some(weapon.clone());
            entity.combat.attack = attack;
            Ok(format!(
                "{} compra {} ({} de oro).",
                entity.name(),
                item.name,
                item.price
            ))
        }
        ShopEffect::Armor(piece) => {
            if entity.armor_items.iter().any(|p| p == piece) {
                return Err(format!("{} ya lleva {}.", entity.name(), item.name));
            }
            if let Some(reason) = armor_conflict(entity, piece) {
                return Err(reason);
            }
            if *piece == "shield" {
                let weapon_name = entity
                    .weapon
                    .as_ref()
                    .map(|w| w.name.as_str())
                    .unwrap_or("");
                if matches!(weapon_name, "Bastón" | "Hacha de Batalla") {
                    return Err("El Escudo no se combina con esa arma.".into());
                }
            }
            entity.gold -= item.price;
            entity.armor_items.push(piece.to_string());
            entity.apply_item_body_bonus(piece, true);
            Ok(format!(
                "{} compra {} ({} de oro, defensa +{}).",
                entity.name(),
                item.name,
                item.price,
                entity.armor_bonus()
            ))
        }
        ShopEffect::Tools => {
            if entity.has_tools {
                return Err(format!("{} ya tiene herramientas.", entity.name()));
            }
            entity.gold -= item.price;
            entity.has_tools = true;
            Ok(format!(
                "{} compra {} ({} de oro).",
                entity.name(),
                item.name,
                item.price
            ))
        }
        ShopEffect::Bandolier => {
            if entity.bandolier {
                return Err(format!("{} ya lleva Bandolera.", entity.name()));
            }
            entity.gold -= item.price;
            entity.has_tools = true;
            entity.bandolier = true;
            // Siempre armada con una Daga.
            if entity.weapon.is_none() {
                let dagger = crate::entity::shared::weapon::dagger();
                entity.combat.attack = dagger.attack_dice;
                entity.weapon = Some(dagger);
            }
            Ok(format!(
                "{} compra {} ({} de oro).",
                entity.name(),
                item.name,
                item.price
            ))
        }
        ShopEffect::HolyWater => {
            entity.gold -= item.price;
            entity.holy_water += 1;
            Ok(format!(
                "{} compra {} ({} de oro).",
                entity.name(),
                item.name,
                item.price
            ))
        }
        ShopEffect::Potion(potion) => {
            entity.gold -= item.price;
            entity.potions.push(potion.clone());
            Ok(format!(
                "{} compra {} ({} de oro).",
                entity.name(),
                item.name,
                item.price
            ))
        }
    }
}

/// Bonus de ataque temporal de pociones de batalla (si se añaden en el futuro).
pub fn battle_modifier() -> crate::entity::shared::Modifier {
    crate::entity::shared::Modifier::new("Poción de batalla", crate::entity::shared::Duration::Turn)
        .attack_bonus(1)
}
