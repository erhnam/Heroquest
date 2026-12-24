#![allow(clippy::module_inception)]

pub mod classes;
pub mod enemy;

pub use enemy::{
    abilities_for, display_role, is_known_race, is_undead_race, new_enemy, normalize_race,
    stats_for,
};
