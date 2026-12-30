#![allow(clippy::module_inception)]

pub mod campaign;
pub mod map;
pub mod room_tile;
pub mod validate;

pub use map::{
    DarknessScope, DoorKind, EffectAction, EffectCondition, EffectTrigger, EntityPlacement,
    ExitRequirement, Furniture, FurnitureTrap, Map, MissionEffect, PortalLink, PortalSide,
    RoomTile, RoomTileKind, SpecialTreasure, Tile, TrapType, from_parts, furniture_size,
};
pub use validate::{
    reachable_from_start, suggest_connections, suggest_wall_breaks, validate_map,
    validate_progression, validate_reachability,
};
