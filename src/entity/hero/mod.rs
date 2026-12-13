#![allow(clippy::module_inception)]

pub mod classes;
pub mod hero;

pub use hero::{
    HERO_ARCHETYPES, HeroArchetype, archetype, can_disarm_without_tools, default_weapon,
    display_name, extra_spells, new_hero, normalize_class, starting_abilities, starting_spells,
    weapon_from_name,
};
