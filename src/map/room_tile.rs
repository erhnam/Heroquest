//! Tiles de habitación de expansiones (`images/Tiles/*.png`).
//! Los mapas los asignan a salas con la sección `[ROOM_TILES]`.

/// (nombre sin extensión, ruta PNG).
pub const ROOM_TILE_IMAGES: &[(&str, &str)] = &[
    ("Alchemy_room", "images/Tiles/Alchemy_room.png"),
    ("Arena_room", "images/Tiles/Arena_room.png"),
    ("Artificie_room", "images/Tiles/Artificie_room.png"),
    ("Battle_room", "images/Tiles/Battle_room.png"),
    (
        "Bottomless_chasm_room",
        "images/Tiles/Bottomless_chasm_room.png",
    ),
    ("Carpet_room", "images/Tiles/Carpet_room.png"),
    ("Cell_room", "images/Tiles/Cell_room.png"),
    ("Church_room", "images/Tiles/Church_room.png"),
    ("Circle_room", "images/Tiles/Circle_room.png"),
    ("Cloak_room", "images/Tiles/Cloak_room.png"),
    ("Crater_room", "images/Tiles/Crater_room.png"),
    ("Crypt_room", "images/Tiles/Crypt_room.png"),
    ("Dragon_room", "images/Tiles/Dragon_room.png"),
    ("Eye_room", "images/Tiles/Eye_room.png"),
    (
        "Flooded_corridor_1x2",
        "images/Tiles/Flooded_corridor_1x2.png",
    ),
    (
        "Flooded_corridor_1x3",
        "images/Tiles/Flooded_corridor_1x3.png",
    ),
    (
        "Flooded_corridor_1x4",
        "images/Tiles/Flooded_corridor_1x4.png",
    ),
    (
        "Flooded_corridor_1x5",
        "images/Tiles/Flooded_corridor_1x5.png",
    ),
    ("Forest_room", "images/Tiles/Forest_room.png"),
    ("Frozen_crypt_room", "images/Tiles/Frozen_crypt_room.png"),
    ("Ice_cave_room", "images/Tiles/Ice_cave_room.png"),
    ("Ice_ledge_room", "images/Tiles/Ice_ledge_room.png"),
    ("Ice_room_1x2", "images/Tiles/Ice_room_1x2.png"),
    ("Ice_room_2_2x3", "images/Tiles/Ice_room_2_2x3.png"),
    ("Ice_room_2x3", "images/Tiles/Ice_room_2x3.png"),
    ("Ice_vault", "images/Tiles/Ice_vault.png"),
    ("Jungle1", "images/Tiles/Jungle1.png"),
    ("Jungle2", "images/Tiles/Jungle2.png"),
    ("Jungle3", "images/Tiles/Jungle3.png"),
    ("Jungle4", "images/Tiles/Jungle4.png"),
    ("Jungle5", "images/Tiles/Jungle5.png"),
    ("Jungle6", "images/Tiles/Jungle6.png"),
    ("Jungle8", "images/Tiles/Jungle8.png"),
    ("Lava_room", "images/Tiles/Lava_room.png"),
    ("Living_fog_room", "images/Tiles/Living_fog_room.png"),
    ("Mage_room", "images/Tiles/Mage_room.png"),
    ("Moria_room", "images/Tiles/Moria_room.png"),
    ("Pit_room", "images/Tiles/Pit_room.png"),
    ("Rotating_room", "images/Tiles/Rotating_room.png"),
    ("Sand_room", "images/Tiles/Sand_room.png"),
    ("Scepter_room", "images/Tiles/Scepter_room.png"),
    ("Shelter_room", "images/Tiles/Shelter_room.png"),
    ("Square_room", "images/Tiles/Square_room.png"),
    ("Tavern_room", "images/Tiles/Tavern_room.png"),
    ("Telor_room", "images/Tiles/Telor_room.png"),
    (
        "The_seat_of_power_room",
        "images/Tiles/The_seat_of_power_room.png",
    ),
    ("Throne_room", "images/Tiles/Throne_room.png"),
    ("Tomb_room", "images/Tiles/Tomb_room.png"),
    ("Treasure_room", "images/Tiles/Treasure_room.png"),
    ("Water_room_2x3", "images/Tiles/Water_room_2x3.png"),
    ("Water_room_3x4", "images/Tiles/Water_room_3x4.png"),
    ("Water_room_3x5", "images/Tiles/Water_room_3x5.png"),
    ("Water_room_4x4", "images/Tiles/Water_room_4x4.png"),
    ("Water_room_4x5", "images/Tiles/Water_room_4x5.png"),
    ("Waterfall_room", "images/Tiles/Waterfall_room.png"),
    ("Wicked_well_room", "images/Tiles/Wicked_well_room.png"),
    ("f104466152", "images/Tiles/f104466152.png"),
    ("f69246520", "images/Tiles/f69246520.png"),
];

/// Devuelve la ruta PNG de un tile de habitación por su nombre.
pub fn room_tile_path(name: &str) -> Option<&'static str> {
    let name = name.trim();
    let stem = name.rsplit_once('/').map(|(_, s)| s).unwrap_or(name);
    let stem = stem.strip_suffix(".png").unwrap_or(stem);
    ROOM_TILE_IMAGES
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case(stem))
        .map(|(_, p)| *p)
}

/// Devuelve la sub-recta UV `(x0, y0, x1, y1)` de la imagen original que se
/// muestra en una celda local `(lx, ly)` de un rectángulo de `w × h` casillas,
/// aplicando una rotación horaria de `rotation` grados (0, 90, 180 o 270).
///
/// Las coordenadas UV están normalizadas a `[0, 1]`. La rotación solo afecta
/// al arte: no cambia la geometría de la ficha ni las puertas.
pub fn rotated_source_uv(
    rotation: u16,
    w: u32,
    h: u32,
    lx: i32,
    ly: i32,
) -> Option<(f32, f32, f32, f32)> {
    if w == 0 || h == 0 || lx < 0 || ly < 0 || lx >= w as i32 || ly >= h as i32 {
        return None;
    }
    let u0 = lx as f32 / w as f32;
    let u1 = (lx + 1) as f32 / w as f32;
    let v0 = ly as f32 / h as f32;
    let v1 = (ly + 1) as f32 / h as f32;
    Some(match rotation {
        0 => (u0, v0, u1, v1),
        // Horaria 90°: (u,v) dest = (1 - sy, sx) -> (sx,sy) = (v, 1 - u).
        90 => (v0, 1.0 - u1, v1, 1.0 - u0),
        180 => (1.0 - u1, 1.0 - v1, 1.0 - u0, 1.0 - v0),
        // Horaria 270°: (u,v) dest = (sy, 1 - sx) -> (sx,sy) = (1 - v, u).
        270 => (1.0 - v1, u0, 1.0 - v0, u1),
        _ => return None,
    })
}
