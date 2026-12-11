pub mod map;
pub mod validate;

pub use validate::{validate_map, validate_reachability};
pub use map::{
    EntityPlacement, Furniture, FurnitureTrap, Map, SpecialTreasure, Tile, TrapType, from_parts,
    furniture_size,
};
