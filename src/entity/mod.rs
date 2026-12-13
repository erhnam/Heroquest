#![allow(clippy::module_inception)]

pub mod enemy;
pub mod entity;
pub mod hero;
pub mod shared;

pub use entity::{Entity, EntityId, EntityType};
pub use shared::weapon::AttackType;
pub use shared::{Position, Spell, SpellEffect, SpellElement, Weapon};
