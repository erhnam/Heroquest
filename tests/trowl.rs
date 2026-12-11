//! Validación de la campaña de El Retorno del Señor de los Brujos (`maps/trowl`).

use rolegame::map::{Map, Tile};
use std::collections::HashSet;

const MISSIONS: [&str; 10] = [
    "maps/trowl/mision01.txt",
    "maps/trowl/mision02.txt",
    "maps/trowl/mision03.txt",
    "maps/trowl/mision04.txt",
    "maps/trowl/mision05.txt",
    "maps/trowl/mision06.txt",
    "maps/trowl/mision07.txt",
    "maps/trowl/mision08.txt",
    "maps/trowl/mision09.txt",
    "maps/trowl/mision10.txt",
];

fn existing_maps() -> Vec<(&'static str, Map)> {
    MISSIONS
        .iter()
        .filter(|path| std::path::Path::new(path).exists())
        .map(|path| {
            (
                *path,
                Map::load(path).unwrap_or_else(|e| panic!("{path}: {e}")),
            )
        })
        .collect()
}

fn all_maps() -> Vec<(&'static str, Map)> {
    MISSIONS
        .iter()
        .map(|path| {
            (
                *path,
                Map::load(path).unwrap_or_else(|e| panic!("{path}: {e}")),
            )
        })
        .collect()
}

#[test]
fn trowl_existing_missions_parse() {
    let maps = existing_maps();
    assert!(!maps.is_empty());
    for (path, map) in maps {
        assert_eq!(
            (map.width, map.height),
            (28, 21),
            "{path}: tablero 26x19 + borde"
        );
        assert_eq!(map.hero_spawns.len(), 4, "{path}: 4 héroes");
        assert!(
            map.intro.as_deref().is_some_and(|s| !s.trim().is_empty()),
            "{path}: texto de misión"
        );
        assert!(!map.doors.is_empty(), "{path}: sin puertas");
    }
}

#[test]
fn trowl_ten_missions_parse() {
    assert_eq!(MISSIONS.len(), 10);
    let maps = all_maps();
    assert_eq!(maps.len(), 10);
    for (path, map) in maps {
        assert_eq!(
            (map.width, map.height),
            (28, 21),
            "{path}: tablero 26x19 + borde"
        );
        assert_eq!(map.hero_spawns.len(), 4, "{path}: 4 héroes");
        assert!(
            map.intro.as_deref().is_some_and(|s| !s.trim().is_empty()),
            "{path}: texto de misión"
        );
        assert!(!map.doors.is_empty(), "{path}: sin puertas");
    }
}

#[test]
fn trowl_entities_on_walkable_tiles() {
    for (path, map) in existing_maps() {
        for placement in &map.entity_placements {
            let p = placement.entity.position;
            match map.tile_at(p.x, p.y) {
                Some(Tile::Wall) | Some(Tile::Blocked) | None => {
                    panic!("{path}: entidad en celda bloqueada ({}, {})", p.x, p.y)
                }
                _ => {}
            }
        }
    }
}

#[test]
fn trowl_furniture_fits_and_avoids_doors_and_stairs() {
    for (path, map) in existing_maps() {
        let stairs = map.stairs();
        for f in &map.furniture {
            for y in f.y..f.y + f.height as i32 {
                for x in f.x..f.x + f.width as i32 {
                    match map.tile_at(x, y) {
                        Some(Tile::Wall) | Some(Tile::Blocked) | None => {
                            panic!("{path}: mueble {} sobre celda bloqueada ({x}, {y})", f.name)
                        }
                        _ => {}
                    }
                }
            }
            for (sx, sy) in &stairs {
                assert!(
                    !f.covers(*sx, *sy),
                    "{path}: mueble {} sobre escalera ({sx}, {sy})",
                    f.name
                );
            }
            for d in &map.doors {
                let (dx, dy) = if d.dir == 0 {
                    (d.x + 1, d.y)
                } else {
                    (d.x, d.y + 1)
                };
                assert!(
                    !f.covers(d.x, d.y) && !f.covers(dx, dy),
                    "{path}: mueble {} sobre puerta ({}, {})",
                    f.name,
                    d.x,
                    d.y
                );
            }
        }
    }
}

#[test]
fn trowl_every_room_has_a_door() {
    for (path, map) in existing_maps() {
        let mut rooms = HashSet::new();
        for y in 0..map.height as i32 {
            for x in 0..map.width as i32 {
                let r = map.room_id_at(x, y);
                if r > 0 {
                    rooms.insert(r);
                }
            }
        }
        let mut door_rooms = HashSet::new();
        for d in &map.doors {
            let cells = if d.dir == 0 {
                [(d.x, d.y), (d.x + 1, d.y)]
            } else {
                [(d.x, d.y), (d.x, d.y + 1)]
            };
            for (x, y) in cells {
                let r = map.room_id_at(x, y);
                if r > 0 {
                    door_rooms.insert(r);
                }
            }
        }
        for r in rooms {
            assert!(door_rooms.contains(&r), "{path}: sala {r} sin puerta");
        }
    }
}

#[test]
fn trowl_no_entity_overlaps_furniture() {
    for (path, map) in existing_maps() {
        for placement in &map.entity_placements {
            let p = placement.entity.position;
            for f in &map.furniture {
                assert!(
                    !f.covers(p.x, p.y),
                    "{path}: entidad en ({}, {}) tapada por mueble {}",
                    p.x,
                    p.y,
                    f.name
                );
            }
        }
    }
}
