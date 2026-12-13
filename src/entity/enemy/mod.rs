#![allow(clippy::module_inception)]

pub mod classes;
pub mod enemy;

pub use enemy::{abilities_for, display_role, new_enemy, normalize_race, stats_for};
