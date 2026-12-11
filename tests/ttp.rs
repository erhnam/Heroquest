//! Validación de la expansión de La Profecía de Telor (`maps/ttp`).

use rolegame::map::{Map, Tile};

const TTP_MISSIONS: [&str; 13] = [
    "maps/ttp/mision01.txt",
    "maps/ttp/mision02.txt",
    "maps/ttp/mision03.txt",
    "maps/ttp/mision04.txt",
    "maps/ttp/mision05.txt",
    "maps/ttp/mision06.txt",
    "maps/ttp/mision07.txt",
    "maps/ttp/mision08.txt",
    "maps/ttp/mision09.txt",
    "maps/ttp/mision10.txt",
    "maps/ttp/mision11.txt",
    "maps/ttp/mision12.txt",
    "maps/ttp/mision13.txt",
];

fn ttp_maps() -> Vec<(&'static str, Map)> {
    TTP_MISSIONS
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
fn ttp_thirteen_missions_parse() {
    assert_eq!(TTP_MISSIONS.len(), 13);
    for (path, map) in ttp_maps() {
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
        assert!(!map.entity_placements.is_empty(), "{path}: sin entidades");
    }
}

#[test]
fn ttp_entities_on_walkable_tiles() {
    for (path, map) in ttp_maps() {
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
fn ttp_enemies_do_not_share_furniture_cells() {
    for (path, map) in ttp_maps() {
        for placement in &map.entity_placements {
            let p = placement.entity.position;
            for f in &map.furniture {
                assert!(
                    !f.covers(p.x, p.y),
                    "{path}: entidad sobre el mueble {} en ({}, {})",
                    f.name,
                    p.x,
                    p.y
                );
            }
        }
    }
}

#[test]
fn ttp_furniture_fits_and_avoids_doors_and_stairs() {
    for (path, map) in ttp_maps() {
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
fn ttp_doors_connect_walkable_cells() {
    for (path, map) in ttp_maps() {
        for d in &map.doors {
            let (ax, ay) = (d.x, d.y);
            let (bx, by) = if d.dir == 0 {
                (d.x + 1, d.y)
            } else {
                (d.x, d.y + 1)
            };
            let a_floor = map
                .tile_at(ax, ay)
                .is_some_and(|t| !matches!(t, Tile::Wall | Tile::Blocked));
            let b_floor = map
                .tile_at(bx, by)
                .is_some_and(|t| !matches!(t, Tile::Wall | Tile::Blocked));
            assert!(
                a_floor || b_floor,
                "{path}: puerta sin ninguna casilla transitable ({ax}, {ay})"
            );
            let border = ax == 0
                || ay == 0
                || bx == 0
                || by == 0
                || ax == map.width as i32 - 1
                || bx == map.width as i32 - 1
                || ay == map.height as i32 - 1
                || by == map.height as i32 - 1;
            assert!(
                border || (a_floor && b_floor),
                "{path}: puerta interior con un lado bloqueado ({ax}, {ay})"
            );
        }
    }
}

#[test]
fn ttp_stairs_are_walkable() {
    for (path, map) in ttp_maps() {
        for (x, y) in map.stairs() {
            match map.tile_at(x, y) {
                Some(Tile::Wall) | Some(Tile::Blocked) | None => {
                    panic!("{path}: escalera sobre celda bloqueada ({x}, {y})")
                }
                _ => {}
            }
        }
    }
}

#[test]
fn ttp_special_treasures_point_to_existing_rooms() {
    for (path, map) in ttp_maps() {
        let rooms: std::collections::HashSet<u32> = (0..map.height as i32)
            .flat_map(|y| (0..map.width as i32).map(move |x| (x, y)))
            .map(|(x, y)| map.room_id_at(x, y))
            .filter(|r| *r > 0)
            .collect();
        for t in &map.special_treasures {
            assert!(
                rooms.contains(&t.room),
                "{path}: tesoro en sala inexistente {}",
                t.room
            );
        }
    }
}

#[test]
fn ttp_all_rooms_reachable_from_spawn() {
    for (path, map) in ttp_maps() {
        let start = map.hero_spawns[0];
        let mut seen = std::collections::HashSet::new();
        let mut queue = std::collections::VecDeque::new();
        seen.insert(start);
        queue.push_back(start);
        while let Some((x, y)) = queue.pop_front() {
            for (nx, ny) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                if seen.contains(&(nx, ny)) || !map.is_walkable(nx, ny) {
                    continue;
                }
                // Las puertas cerradas se pueden abrir; no bloquean la conectividad
                // estructural de la misión (sí bloquean el paso hasta abrirlas).
                let has_door = map.door_between(x, y, nx, ny).is_some();
                if map.edge_blocked(x, y, nx, ny) && !has_door {
                    continue;
                }
                seen.insert((nx, ny));
                queue.push_back((nx, ny));
            }
        }
        let mut rooms = std::collections::HashSet::new();
        for y in 0..map.height as i32 {
            for x in 0..map.width as i32 {
                let r = map.room_id_at(x, y);
                if r > 0 {
                    rooms.insert(r);
                }
            }
        }
        let reached: std::collections::HashSet<u32> = seen
            .iter()
            .map(|&(x, y)| map.room_id_at(x, y))
            .filter(|r| *r > 0)
            .collect();
        for r in rooms {
            assert!(
                reached.contains(&r),
                "{path}: sala {r} inaccesible desde la escalera de inicio"
            );
        }
    }
}

#[test]
fn ttp_every_room_has_a_door() {
    for (path, map) in ttp_maps() {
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
