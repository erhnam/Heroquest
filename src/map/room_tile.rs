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

/// Píxeles por casilla del arte de `images/Tiles/` (fuente: las imágenes
/// miden exactamente 72 px por casilla; p. ej. `Throne_room.png` es 358×430
/// ≈ 5×6 casillas y `Church_room.png` es 864×648 = 12×9).
pub const ROOM_TILE_PX_PER_CELL: f32 = 72.0;

/// Tamaño nominal en casillas (ancho × alto, sin girar) de cada ficha de
/// habitación. Se obtiene de las dimensiones reales de cada PNG divididas
/// entre [`ROOM_TILE_PX_PER_CELL`] y redondeadas; coincide con la tabla de
/// `docs/formato_mapas.md`.
pub fn room_tile_size(name: &str) -> Option<(u32, u32)> {
    let name = name.trim();
    let stem = name.rsplit_once('/').map(|(_, s)| s).unwrap_or(name);
    let stem = stem.strip_suffix(".png").unwrap_or(stem);
    let normalized = ROOM_TILE_SIZES
        .iter()
        .find(|(n, _, _)| n.eq_ignore_ascii_case(stem))?;
    Some((normalized.1, normalized.2))
}

/// Dimensiones `(w, h)` de la huella de una ficha tras girarla `rotation`
/// grados en sentido horario. A 90° y 270° se intercambian ancho y alto.
pub fn rotated_room_tile_footprint(w: u32, h: u32, rotation: u16) -> (u32, u32) {
    match rotation % 360 {
        90 | 270 => (h, w),
        _ => (w, h),
    }
}

/// Como [`room_tile_size`], aplicando ya la rotación horaria.
pub fn rotated_room_tile_size(name: &str, rotation: u16) -> Option<(u32, u32)> {
    let (w, h) = room_tile_size(name)?;
    Some(rotated_room_tile_footprint(w, h, rotation))
}

const ROOM_TILE_SIZES: &[(&str, u32, u32)] = &[
    ("Alchemy_room", 6, 5),
    ("Arena_room", 5, 4),
    ("Artificie_room", 6, 6),
    ("Battle_room", 4, 4),
    ("Bottomless_chasm_room", 4, 4),
    ("Carpet_room", 4, 4),
    ("Cell_room", 4, 4),
    ("Church_room", 12, 9),
    ("Circle_room", 4, 4),
    ("Cloak_room", 4, 4),
    ("Crater_room", 7, 8),
    ("Crypt_room", 6, 9),
    ("Dragon_room", 11, 8),
    ("Eye_room", 4, 4),
    ("Flooded_corridor_1x2", 1, 2),
    ("Flooded_corridor_1x3", 1, 3),
    ("Flooded_corridor_1x4", 1, 4),
    ("Flooded_corridor_1x5", 1, 5),
    ("Forest_room", 7, 8),
    ("Frozen_crypt_room", 5, 3),
    ("Ice_cave_room", 5, 6),
    ("Ice_ledge_room", 3, 5),
    ("Ice_room_1x2", 1, 2),
    ("Ice_room_2_2x3", 2, 3),
    ("Ice_room_2x3", 2, 3),
    ("Ice_vault", 3, 4),
    ("Jungle1", 4, 5),
    ("Jungle2", 4, 4),
    ("Jungle3", 7, 8),
    ("Jungle4", 2, 7),
    ("Jungle5", 4, 4),
    ("Jungle6", 7, 2),
    ("Jungle8", 7, 8),
    ("Lava_room", 6, 5),
    ("Living_fog_room", 4, 4),
    ("Mage_room", 5, 6),
    ("Moria_room", 8, 8),
    ("Pit_room", 4, 5),
    ("Rotating_room", 4, 4),
    ("Sand_room", 5, 6),
    ("Scepter_room", 4, 4),
    ("Shelter_room", 4, 5),
    ("Square_room", 6, 5),
    ("Tavern_room", 6, 9),
    ("Telor_room", 8, 8),
    ("The_seat_of_power_room", 6, 5),
    ("Throne_room", 5, 6),
    ("Tomb_room", 4, 8),
    ("Treasure_room", 3, 4),
    ("Water_room_2x3", 2, 3),
    ("Water_room_3x4", 3, 4),
    ("Water_room_3x5", 3, 5),
    ("Water_room_4x4", 4, 4),
    ("Water_room_4x5", 4, 5),
    ("Waterfall_room", 6, 7),
    ("Wicked_well_room", 4, 8),
    ("f104466152", 2, 2),
    ("f69246520", 4, 1),
];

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
