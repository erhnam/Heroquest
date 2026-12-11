//! Validación de la expansión El Tormento de la Reina de los Espíritus
//! (`maps/tsqt`). Las rutas se cargan directamente, sin constante de campaña.

use rolegame::map::{Map, Tile};

const TSQT_MISSIONS: usize = 14;

fn tsqt_paths() -> Vec<String> {
    let mut paths: Vec<String> = std::fs::read_dir("maps/tsqt")
        .expect("falta maps/tsqt")
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|ext| ext == "txt"))
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .collect();
    paths.sort();
    paths
}

fn tsqt_maps() -> Vec<(String, Map)> {
    tsqt_paths()
        .into_iter()
        .map(|path| {
            let map = Map::load(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
            (path, map)
        })
        .collect()
}

#[test]
fn tsqt_fourteen_missions_parse() {
    let paths = tsqt_paths();
    assert_eq!(paths.len(), TSQT_MISSIONS, "faltan misiones: {paths:?}");
    let maps = tsqt_maps();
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
        assert!(!map.wandering.is_empty(), "{path}: sin monstruo errante");
    }
}

#[test]
fn tsqt_entities_on_walkable_tiles() {
    for (path, map) in tsqt_maps() {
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
fn tsqt_furniture_fits_and_avoids_doors_and_stairs() {
    for (path, map) in tsqt_maps() {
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
            for placement in &map.entity_placements {
                let p = placement.entity.position;
                assert!(
                    !f.covers(p.x, p.y),
                    "{path}: entidad sobre mueble {} en ({}, {})",
                    f.name,
                    p.x,
                    p.y
                );
            }
        }
    }
}

#[test]
fn tsqt_every_room_has_a_door() {
    for (path, map) in tsqt_maps() {
        let mut rooms = std::collections::HashSet::new();
        for y in 0..map.height as i32 {
            for x in 0..map.width as i32 {
                let r = map.room_id_at(x, y);
                if r > 0 {
                    rooms.insert(r);
                }
            }
        }
        let mut door_rooms = std::collections::HashSet::new();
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
