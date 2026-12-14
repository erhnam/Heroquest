#![allow(clippy::module_inception)]

pub mod map;
pub mod validate;

pub use map::{
    EffectAction, EffectCondition, EffectTrigger, EntityPlacement, ExitRequirement, Furniture,
    FurnitureTrap, Map, MissionEffect, SpecialTreasure, Tile, TrapType, from_parts, furniture_size,
};
pub use validate::{
    reachable_from_start, suggest_connections, suggest_wall_breaks, validate_map,
    validate_reachability,
};
