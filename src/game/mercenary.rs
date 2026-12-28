//! Mercenarios contratables de El Horror Congelado y La Luna del Terror.
//!
//! Se contratan entre misiones (en la tienda) para un Héroe concreto y
//! actúan después del turno de su Héroe, igual que los aliados animales.

use serde::{Deserialize, Serialize};

use crate::entity::shared::weapon::crossbow;
use crate::entity::shared::{Combat, Identity, Vitality};
use crate::entity::{Entity, EntityId, EntityType, Position};

/// Datos de una carta de mercenario del catálogo oficial.
#[derive(Debug, Clone, Copy)]
pub struct MercenarySpec {
    pub card_id: &'static str,
    pub name: &'static str,
    /// Raza usada para elegir el token PNG de la miniatura.
    pub race: &'static str,
    pub price: u32,
    pub movement: u32,
    pub attack: u8,
    pub defense: u8,
    pub body: u8,
    pub mind: u8,
    /// Puede atacar en diagonal (Alabardera / Guja).
    pub diagonal: bool,
    /// Habilidad del Enano para detectar/desactivar trampas.
    pub trap_expert: bool,
    /// Empuña una Ballesta (no puede disparar a casillas adyacentes).
    pub crossbow: bool,
    /// La Ballestera usa una Espada Ancha si el enemigo está adyacente.
    pub crossbow_fallback: bool,
    pub description: &'static str,
}

pub const MERCENARIES: &[MercenarySpec] = &[
    MercenarySpec {
        card_id: "congelado_ballestero",
        name: "El Ballestero",
        race: "Crossbowman",
        price: 75,
        movement: 6,
        attack: 3,
        defense: 3,
        body: 2,
        mind: 2,
        diagonal: false,
        trap_expert: false,
        crossbow: true,
        crossbow_fallback: false,
        description: "Se contrata para una misión. Empuña una Ballesta (3 dados a distancia, no adyacente).",
    },
    MercenarySpec {
        card_id: "congelado_alabardera",
        name: "La Alabardera",
        race: "Halberdier",
        price: 75,
        movement: 6,
        attack: 3,
        defense: 3,
        body: 2,
        mind: 2,
        diagonal: true,
        trap_expert: false,
        crossbow: false,
        crossbow_fallback: false,
        description: "Se contrata para una misión. Puede atacar en diagonal.",
    },
    MercenarySpec {
        card_id: "congelado_espadachin",
        name: "El Espadachín",
        race: "SwordMan",
        price: 100,
        movement: 5,
        attack: 4,
        defense: 5,
        body: 2,
        mind: 2,
        diagonal: false,
        trap_expert: false,
        crossbow: false,
        crossbow_fallback: false,
        description: "Se contrata para una misión. Guerrero cuerpo a cuerpo (4 Ataque / 5 Defensa).",
    },
    MercenarySpec {
        card_id: "congelado_exploradora",
        name: "La Exploradora",
        race: "Scout",
        price: 50,
        movement: 9,
        attack: 2,
        defense: 3,
        body: 2,
        mind: 2,
        diagonal: false,
        trap_expert: true,
        crossbow: false,
        crossbow_fallback: false,
        description: "Se contrata para una misión. Habilidad similar al Enano para detectar y desactivar trampas.",
    },
    MercenarySpec {
        card_id: "luna_taladora",
        name: "Taladora",
        race: "SwordMan",
        price: 100,
        movement: 5,
        attack: 4,
        defense: 5,
        body: 2,
        mind: 2,
        diagonal: false,
        trap_expert: false,
        crossbow: false,
        crossbow_fallback: false,
        description: "Mercenaria élfica. Se contrata para una misión (4 Ataque / 5 Defensa).",
    },
    MercenarySpec {
        card_id: "luna_guja",
        name: "Guja",
        race: "Halberdier",
        price: 75,
        movement: 6,
        attack: 3,
        defense: 3,
        body: 2,
        mind: 2,
        diagonal: true,
        trap_expert: false,
        crossbow: false,
        crossbow_fallback: false,
        description: "Mercenaria élfica. Se contrata para una misión. Puede atacar en diagonal.",
    },
    MercenarySpec {
        card_id: "luna_exploradora",
        name: "Exploradora",
        race: "Scout",
        price: 50,
        movement: 9,
        attack: 2,
        defense: 3,
        body: 2,
        mind: 2,
        diagonal: false,
        trap_expert: true,
        crossbow: false,
        crossbow_fallback: false,
        description: "Mercenaria élfica. Se contrata para una misión. Habilidad del Enano para detectar y desactivar trampas.",
    },
    MercenarySpec {
        card_id: "luna_ballestera",
        name: "Ballestera",
        race: "Crossbowman",
        price: 75,
        movement: 6,
        attack: 3,
        defense: 3,
        body: 2,
        mind: 2,
        diagonal: false,
        trap_expert: false,
        crossbow: true,
        crossbow_fallback: true,
        description: "Mercenaria élfica. Usa una Ballesta; contra Monstruos adyacentes usa una Espada Ancha.",
    },
];

pub fn spec_by_card_id(card_id: &str) -> Option<&'static MercenarySpec> {
    MERCENARIES
        .iter()
        .find(|spec| spec.card_id.eq_ignore_ascii_case(card_id.trim()))
}

pub fn spec_by_name(name: &str) -> Option<&'static MercenarySpec> {
    let key = crate::game::cartas::normalizar(name);
    MERCENARIES
        .iter()
        .find(|spec| crate::game::cartas::normalizar(spec.name) == key)
}

/// ¿Este mercenario puede atacar cuerpo a cuerpo si el enemigo está pegado
/// (Ballestera con Espada Ancha)? El resto de ballesteros no.
pub fn has_melee_fallback(card_id: Option<&str>) -> bool {
    card_id.is_some_and(|id| spec_by_card_id(id).is_some_and(|spec| spec.crossbow_fallback))
}

/// Crea la ficha de un mercenario contratado y ya desplegado junto a su dueño.
pub fn new_mercenary(
    card_id: &str,
    owner: EntityId,
    position: Position,
    room_id: u32,
) -> Option<Entity> {
    let spec = spec_by_card_id(card_id)?;
    let mut entity = crate::entity::enemy::new_enemy(spec.race, "Ally", None, position, room_id);
    entity.entity_type = EntityType::Ally;
    entity.identity = Identity::new(spec.name, spec.race, "Mercenary");
    entity.identity.can_always_disarm = spec.trap_expert;
    entity.combat = Combat {
        attack: spec.attack,
        defense: spec.defense,
    };
    entity.vitality = Vitality::new(spec.body, spec.mind);
    entity.fixed_movement = spec.movement;
    entity.abilities.can_open_doors = true;
    entity.abilities.triggers_traps = true;
    entity.abilities.can_cross_pits = false;
    entity.abilities.can_attack_diagonal = spec.diagonal;
    entity.abilities.ranged = spec.crossbow;
    entity.abilities.range = 6;
    if spec.crossbow {
        let weapon = crossbow();
        entity.weapon = Some(weapon.clone());
        entity.weapons = vec![weapon];
    }
    entity.owned_by = Some(owner);
    entity.active = true;
    entity.has_tools = false;
    entity.merc_card_id = Some(spec.card_id.to_string());
    Some(entity)
}

/// Oferta de contratación visible en la tienda para un Héroe concreto.
#[derive(Debug, Clone)]
pub struct MercenaryOffer {
    pub card_id: String,
    pub name: String,
    pub description: String,
    pub base_price: u32,
    pub price: u32,
    pub hired: bool,
    pub discount: bool,
    pub survivor: bool,
}

/// Contrato de un mercenario para la próxima misión o superviviente del
/// último encuentro (para calcular la renovación con el Cuerno de Guerra).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MercenaryContract {
    pub card_id: String,
    /// Clase del Héroe que lo controla (los héroes se recrean por clase).
    pub owner_class: String,
}
