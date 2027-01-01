use crate::entity::shared::Potion;
use crate::entity::shared::potion;
use crate::entity::shared::weapon::{
    AttackType, Weapon, battle_axe, bow, broad_sword, crossbow, dagger, dwarven_axe,
    lanza_de_dragon, lanza_reina_hielo, long_sword, rapier, short_sword, staff, varita_telor, wand,
    war_hammer,
};
use crate::game::card_pool::CardPool;
use crate::game::cartas::CardText;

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
    /// Abrojos (La Luna del Terror): ficha de terreno y objeto de un uso.
    Abrojos,
    /// Bomba de Humo (La Luna del Terror): nube sobre un monstruo adyacente.
    SmokeBomb,
    /// Estuche de Reactivos (La Luna del Terror): 5 usos de elaboración.
    ReagentCase,
    Potion(Potion),
}

#[derive(Debug, Clone)]
pub struct ShopItem {
    pub id: String,
    pub name: String,
    pub description: String,
    pub price: u32,
    /// El Mago no puede llevarlo.
    pub no_mage: bool,
    pub effect: ShopEffect,
}

fn item(
    id: &str,
    name: &str,
    description: &str,
    price: u32,
    no_mage: bool,
    effect: ShopEffect,
) -> ShopItem {
    ShopItem {
        id: id.to_string(),
        name: name.to_string(),
        description: description.to_string(),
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

fn effect_for_equipment_card(card: &CardText) -> Option<(ShopEffect, bool)> {
    let key = card.clave();
    let no_mage_text = crate::game::cartas::normalizar(&card.texto);
    let no_mage = no_mage_text.contains("no puede ser utilizada por el mago")
        || no_mage_text.contains("no puede ser utilizado por el mago")
        || no_mage_text.contains("no puede usarlo el mago")
        || no_mage_text.contains("no puede usarla el mago")
        || no_mage_text.contains("el mago no puede");
    let effect = match key.as_str() {
        "yelmo" => ShopEffect::Armor("helmet"),
        "escudo" => ShopEffect::Armor("shield"),
        "cota de malla" => ShopEffect::Armor("mail"),
        "brazaletes" | "brazales de la naturaleza" => ShopEffect::Armor("bracers"),
        "coraza" => ShopEffect::Armor("plate"),
        "guanteletes" => ShopEffect::Armor("gauntlets"),
        "hacha de batalla" => ShopEffect::Weapon(battle_axe()),
        "espada larga" | "espada larga de la fortuna" => ShopEffect::Weapon(long_sword()),
        "ballesta" => ShopEffect::Weapon(crossbow()),
        "espada ancha" => ShopEffect::Weapon(broad_sword()),
        "daga" => ShopEffect::Weapon(dagger()),
        "hacha enana" => ShopEffect::Weapon(dwarven_axe()),
        "agua bendita" => ShopEffect::HolyWater,
        "espada corta" => ShopEffect::Weapon(short_sword()),
        "baston" | "baculo ancestral" => ShopEffect::Weapon(staff()),
        "conjunto de herramientas" | "herramientas" | "juego de herramientas" => ShopEffect::Tools,
        "bandolera" => ShopEffect::Bandolier,
        "abrojos" => ShopEffect::Abrojos,
        "bomba de humo" => ShopEffect::SmokeBomb,
        "estuche de reactivos" => ShopEffect::ReagentCase,
        "estoque" => ShopEffect::Weapon(rapier()),
        "varita" => {
            let text = crate::game::cartas::normalizar(&card.texto);
            if text.contains("2 dados de combate") {
                ShopEffect::Weapon(varita_telor())
            } else {
                ShopEffect::Weapon(wand())
            }
        }
        "hacha de mano" => ShopEffect::Weapon(
            Weapon::new(card.nombre.clone(), 2, false, AttackType::Ranged, 6).throwable(),
        ),
        "armadura de hierro frio" => ShopEffect::Armor("hierro_frio"),
        "escudo con pinchos" => ShopEffect::Armor("escudo_pinchos"),
        "lanza de la reina de hielo" => ShopEffect::Weapon(lanza_reina_hielo()),
        "lanza de dragon" => ShopEffect::Weapon(lanza_de_dragon()),
        _ => return None,
    };
    Some((effect, no_mage))
}

/// Construye un artículo de tienda a partir de una carta con precio de
/// `cartas.txt` (pociones y equipo de cualquier expansión).
pub fn item_from_card(card: &CardText) -> Option<ShopItem> {
    let price = card.precio?;
    let tipo = card.tipo.to_ascii_lowercase();
    let effect = if tipo == "poción" || card.clave() == "pocion de velocidad" {
        ShopEffect::Potion(potion::from_card(card)?)
    } else if tipo == "carta de equipo" {
        let (effect, _) = effect_for_equipment_card(card)?;
        effect
    } else {
        return None;
    };
    let no_mage = if tipo == "carta de equipo" {
        effect_for_equipment_card(card).is_some_and(|(_, no_mage)| no_mage)
    } else {
        false
    };
    Some(ShopItem {
        id: card.id.clone(),
        name: card.nombre.clone(),
        description: card.texto.clone(),
        price,
        no_mage,
        effect,
    })
}

/// Equipo especial fuera de la Armería (Mercado Negro / alijos): id interno a
/// partir del nombre de carta o de su id de catálogo.
pub fn special_equipment_id(name: &str) -> Option<&'static str> {
    match crate::game::cartas::normalizar(name).as_str() {
        "abrojos" | "luna_abrojos" => Some("abrojos"),
        "bomba de humo" | "luna_bomba_humo" | "smoke_bomb" => Some("smoke_bomb"),
        "estuche de reactivos"
        | "luna_estuche_reactivos"
        | "reagent_case"
        | "estuche_reactivos" => Some("reagent_case"),
        "orbe de respiracion acuatica"
        | "orbe de respiración acuática"
        | "water_orb"
        | "orbe_respiracion" => Some("water_orb"),
        "conjunto de herramientas" | "juego de herramientas" | "herramientas" | "tools" => {
            Some("tools")
        }
        "bandolera" | "bandolier" => Some("bandolier"),
        "agua bendita"
        | "frasco de agua bendita"
        | "agua_bendita"
        | "holy_water"
        | "frasco_agua_bendita" => Some("holy_water"),
        "sales estimulantes"
        | "frasco de sales estimulantes"
        | "sales_estimulantes"
        | "sales"
        | "smelling_salts"
        | "stimulant_salts" => Some("sales_estimulantes"),
        _ => None,
    }
}

pub fn special_equipment_name(id: &str) -> String {
    match id {
        "abrojos" => "Abrojos".to_string(),
        "smoke_bomb" => "Bomba de Humo".to_string(),
        "reagent_case" => "Estuche de Reactivos".to_string(),
        "water_orb" => "Orbe de Respiración Acuática".to_string(),
        "tools" => "Conjunto de Herramientas".to_string(),
        "bandolier" => "Bandolera".to_string(),
        "holy_water" => "Frasco de Agua Bendita".to_string(),
        "sales_estimulantes" => "Frasco de Sales Estimulantes".to_string(),
        other => other.to_string(),
    }
}

/// Entrega `count` unidades de un equipo especial al héroe.
pub fn give_special_equipment(entity: &mut crate::entity::Entity, id: &str, count: u32) -> bool {
    match id {
        "abrojos" => {
            entity.abrojos = entity.abrojos.saturating_add(count.max(1));
            true
        }
        "smoke_bomb" => {
            entity.smoke_bombs = entity.smoke_bombs.saturating_add(count.max(1));
            true
        }
        "reagent_case" => {
            entity.reagent_case_uses = 5;
            true
        }
        "water_orb" => {
            entity.water_orbs = entity
                .water_orbs
                .saturating_add(count.clamp(1, u8::MAX as u32) as u8);
            true
        }
        "tools" => {
            entity.has_tools = true;
            true
        }
        "bandolier" => {
            entity.bandolier = true;
            true
        }
        "holy_water" => {
            entity.holy_water = entity.holy_water.saturating_add(count.max(1));
            true
        }
        "sales_estimulantes" => {
            entity.stimulant_salts = entity.stimulant_salts.saturating_add(count.max(1));
            true
        }
        _ => false,
    }
}

/// Catálogo contextual filtrado por el pool de cartas de la partida: incluye
/// solo el equipo/pociones de Base + expansión/selección y añade las cartas
/// comprables de esas expansiones.
pub fn catalog_for_pool(delthrak: bool, pool: &CardPool) -> Vec<ShopItem> {
    let mut out: Vec<ShopItem> = catalog_for(delthrak)
        .into_iter()
        .filter(|item| !CardPool::catalog_has_name(&item.name) || pool.contains_name(&item.name))
        .collect();
    for card in pool.cards() {
        if card.precio.is_none() {
            continue;
        }
        let Some(extra) = item_from_card(card) else {
            continue;
        };
        if delthrak
            && crate::game::cartas::normalizar(&extra.name) == "pocion de curacion"
            && extra.price != 500
        {
            continue;
        }
        // Evita duplicar la misma carta ya representada (mismo nombre,
        // precio y tipo de efecto); las variantes con otro precio sí quedan.
        let duplicate = out.iter().any(|existing| {
            crate::game::cartas::normalizar(&existing.name)
                == crate::game::cartas::normalizar(&extra.name)
                && existing.price == extra.price
        });
        if !duplicate {
            out.push(extra);
        }
    }
    out
}

/// Artículos propios del Mercado Negro que no estén ya en el catálogo.
pub fn black_market_items(existing: &[ShopItem]) -> Vec<ShopItem> {
    let extras = vec![
        item(
            "bm_abrojos",
            "Abrojos",
            "Coloca una ficha en una casilla transitada; frena a quien la pise salvo con Escudo Blanco. Uso gratuito, no es acción.",
            100,
            false,
            ShopEffect::Abrojos,
        ),
        item(
            "bm_smoke_bomb",
            "Bomba de Humo",
            "Envuelve a un Monstruo adyacente: los Héroes pueden atravesar su casilla hasta su próximo turno.",
            100,
            false,
            ShopEffect::SmokeBomb,
        ),
        item(
            "bm_reagent_case",
            "Estuche de Reactivos",
            "5 usos para elaborar Pociones junto a un Banco de Alquimista.",
            400,
            false,
            ShopEffect::ReagentCase,
        ),
    ];
    let mut out = Vec::new();
    for extra in extras {
        let exists = existing.iter().any(|item| {
            matches!(
                (&item.effect, &extra.effect),
                (ShopEffect::Abrojos, ShopEffect::Abrojos)
                    | (ShopEffect::SmokeBomb, ShopEffect::SmokeBomb)
                    | (ShopEffect::ReagentCase, ShopEffect::ReagentCase)
            )
        });
        if !exists {
            out.push(extra);
        }
    }
    out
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
        "escudo_alba" => (
            "escudo_alba",
            "Escudo del Alba",
            "+1 dado de defensa; 1/misión: obliga al Monstruo atacante a repetir su tirada de Ataque antes de que un Héroe tire Defensa. No combina con Hacha de Batalla ni Bastón. No Mago.",
            true,
        ),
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
        "gauntlets" => (
            "gauntlets",
            "Guanteletes",
            "+1 dado de defensa; se combina con Yelmo y/o Escudo.",
            false,
        ),
        "corona_sombras" => (
            "corona_sombras",
            "Corona de las Sombras",
            "+1 dado de defensa; permite ver normalmente en la oscuridad. No se combina con la Tiara de la Gema.",
            false,
        ),
        "hierro_frio" => (
            "hierro_frio",
            "Armadura de Hierro Frío",
            "+2 dados de defensa; ralentiza a 1 Dado Rojo; los Gremlins de Hielo no pueden robarla. No Mago.",
            true,
        ),
        "escudo_pinchos" => (
            "escudo_pinchos",
            "Escudo con Pinchos",
            "+1 dado de defensa; un Yeti no agarra a quien lo lleva. No combina con Hacha de Batalla ni Bastón. No Mago.",
            true,
        ),
        "elethorn" => (
            "elethorn",
            "Escamas de Elethorn",
            "+1 dado de defensa; +1 dado al resistir Hechizos del Terror. Combina con Yelmo, Escudo o Capa de Mago.",
            false,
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
    if armor_id == "escudo_alba" && entity.has_armor_piece("shield") {
        return Some(format!(
            "{} ya lleva un Escudo: no puede combinar con el Escudo del Alba.",
            entity.name()
        ));
    }
    if armor_id == "shield" && entity.has_armor_piece("escudo_alba") {
        return Some(format!(
            "{} ya lleva el Escudo del Alba: no puede combinar con otro Escudo.",
            entity.name()
        ));
    }
    if armor_id == "corona_sombras" && entity.has_armor_piece("tiara_gema") {
        return Some(format!(
            "{} lleva Tiara de la Gema: no puede combinar con la Corona de las Sombras.",
            entity.name()
        ));
    }
    if armor_id == "tiara_gema"
        && (entity.has_armor_piece("helmet") || entity.has_armor_piece("corona_sombras"))
    {
        return Some(format!(
            "{} lleva Casco: no puede combinar con la Tiara de la Gema.",
            entity.name()
        ));
    }
    if armor_id == "helmet" && entity.has_armor_piece("tiara_gema") {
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
    let item_name = crate::game::cartas::normalizar(&item.name);
    match class {
        "Rogue" => {
            let weapon_ok = match &item.effect {
                ShopEffect::Weapon(w) => {
                    crate::entity::shared::weapon::class_weapon_allowed(class, &w.name)
                }
                _ => false,
            };
            let non_metal_armor = matches!(
                &item.effect,
                ShopEffect::Armor(p)
                    if matches!(
                        *p,
                        "bracers" | "wild_bracers" | "gauntlets" | "tiara_gema" | "corona_sombras" | "elethorn"
                    )
            );
            let other_ok = matches!(
                item.effect,
                ShopEffect::Tools
                    | ShopEffect::Bandolier
                    | ShopEffect::HolyWater
                    | ShopEffect::Abrojos
                    | ShopEffect::SmokeBomb
                    | ShopEffect::ReagentCase
            ) || non_metal_armor
                || item_name.contains("poción")
                || item.name.to_lowercase().starts_with("poción");
            if weapon_ok || other_ok {
                None
            } else {
                Some(format!(
                    "{name} no puede usar armaduras metálicas ni escudos; además solo lleva dagas, ballesta, espada corta o equipo de cuero."
                ))
            }
        }
        "Monk" => {
            let weapon_ok = match &item.effect {
                ShopEffect::Weapon(w) => {
                    crate::entity::shared::weapon::class_weapon_allowed(class, &w.name)
                }
                _ => false,
            };
            let other_ok = matches!(
                item.effect,
                ShopEffect::Tools
                    | ShopEffect::HolyWater
                    | ShopEffect::Abrojos
                    | ShopEffect::SmokeBomb
                    | ShopEffect::ReagentCase
            ) || item.name.to_lowercase().starts_with("poción");
            if weapon_ok || other_ok {
                None
            } else {
                Some(format!(
                    "{name} solo puede usar dagas, ballestas, hachas de mano, espadas cortas y bastones, sin armaduras ni escudos."
                ))
            }
        }
        "WarriorPriest" => match &item.effect {
            ShopEffect::Weapon(w) => {
                if crate::entity::shared::weapon::class_weapon_allowed(class, &w.name) {
                    None
                } else {
                    Some(format!("{name} solo puede utilizar armas contundentes."))
                }
            }
            ShopEffect::Armor(piece) if *piece == "helmet" => {
                Some(format!("{name} no puede utilizar cascos."))
            }
            _ if matches!(
                item.effect,
                ShopEffect::Tools
                    | ShopEffect::HolyWater
                    | ShopEffect::Abrojos
                    | ShopEffect::SmokeBomb
                    | ShopEffect::ReagentCase
                    | ShopEffect::Potion(_)
            ) || matches!(item.effect, ShopEffect::Armor(_))
                || item.name.to_lowercase().starts_with("poción") =>
            {
                None
            }
            _ if item_name.contains("poción") => None,
            _ => Some(format!("{name} solo puede utilizar armas contundentes.")),
        },
        "Druid" => match &item.effect {
            ShopEffect::Armor(piece)
                if matches!(
                    *piece,
                    "helmet" | "mail" | "plate" | "borin" | "hierro_frio"
                ) =>
            {
                Some(format!("{name} no puede usar armaduras de metal."))
            }
            ShopEffect::Weapon(w)
                if matches!(
                    w.name.as_str(),
                    "Bastón del Mago" | "Báculo Mágico" | "Báculo Ancestral"
                ) =>
            {
                None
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
    if (item.id == "wand" || item.name.eq_ignore_ascii_case("Varita"))
        && entity.identity.class != "Warlock"
    {
        return Err("Solo la Bruja puede usar la Varita.".into());
    }
    if (item.id == "bandolier" || item.name.eq_ignore_ascii_case("Bandolera"))
        && entity.identity.class != "Rogue"
    {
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
            if entity.has_armor_piece(piece) {
                return Err(format!("{} ya lleva {}.", entity.name(), item.name));
            }
            if let Some(reason) = armor_conflict(entity, piece) {
                return Err(reason);
            }
            if matches!(*piece, "shield" | "escudo_alba" | "escudo_pinchos") {
                let weapon_name = entity
                    .weapon
                    .as_ref()
                    .map(|w| w.name.as_str())
                    .unwrap_or("");
                if matches!(
                    weapon_name,
                    "Bastón" | "Hacha de Batalla" | "Hacha de Batalla de Hielo"
                ) {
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
        ShopEffect::Abrojos => {
            entity.gold -= item.price;
            entity.abrojos += 1;
            Ok(format!(
                "{} compra {} ({} de oro).",
                entity.name(),
                item.name,
                item.price
            ))
        }
        ShopEffect::SmokeBomb => {
            entity.gold -= item.price;
            entity.smoke_bombs += 1;
            Ok(format!(
                "{} compra {} ({} de oro).",
                entity.name(),
                item.name,
                item.price
            ))
        }
        ShopEffect::ReagentCase => {
            if entity.reagent_case_uses > 0 {
                return Err(format!(
                    "{} ya tiene un Estuche de Reactivos.",
                    entity.name()
                ));
            }
            entity.gold -= item.price;
            entity.reagent_case_uses = 5;
            Ok(format!(
                "{} compra {} ({} de oro, 5 usos).",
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
