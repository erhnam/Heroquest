//! Validación de la campaña de La Torre de Kellar (`maps/ltdk`).

use rolegame::game::LTDK_CAMPAIGN;
use rolegame::map::{Map, Tile, furniture_size};

fn ltdk_maps() -> Vec<(&'static str, Map)> {
    LTDK_CAMPAIGN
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
fn ltdk_ten_missions_parse() {
    assert_eq!(LTDK_CAMPAIGN.len(), 10);
    let maps = ltdk_maps();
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
fn ltdk_entities_on_walkable_tiles() {
    for (path, map) in ltdk_maps() {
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
fn ltdk_furniture_fits_and_avoids_doors_and_stairs() {
    for (path, map) in ltdk_maps() {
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
                // Un mueble no debe ocupar ninguna de las dos casillas de la puerta.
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
fn ltdk_every_room_has_a_door() {
    for (path, map) in ltdk_maps() {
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

#[test]
fn ltdk_menu_group_lists_all_missions() {
    let entries = rolegame::gfx::menu::collect_entries();
    let ltdk: Vec<_> = entries
        .iter()
        .filter(|e| e.group == "La Torre de Kellar")
        .collect();
    assert_eq!(ltdk.len(), 10);
    assert!(ltdk.iter().all(|e| e.path.starts_with("maps/ltdk/")));
    assert_eq!(ltdk[0].num, 1);
    assert!(ltdk[0].title.contains("Gran Puerta"));
}

#[test]
fn new_furniture_sizes() {
    for (name, size) in [
        ("forja", (3, 1)),
        ("roca", (1, 1)),
        ("piedra", (1, 1)),
        ("escombros", (1, 1)),
        ("borde", (8, 1)),
        ("escalera corta", (3, 1)),
        ("escalera larga", (5, 1)),
        ("tumba real", (1, 3)),
    ] {
        assert_eq!(furniture_size(name), Some(size), "{name}");
    }
}

#[test]
fn new_furniture_icons() {
    use rolegame::gfx::assets::{TileIcon, furniture_icon, tile_icon};
    assert_eq!(furniture_icon("forja"), Some("images/Items/forge.png"));
    assert_eq!(furniture_icon("roca"), Some("images/Items/stone.png"));
    assert_eq!(
        furniture_icon("escombros"),
        Some("images/Items/rubble_1x1.png")
    );
    assert_eq!(furniture_icon("borde"), Some("images/Items/cliff_edge.png"));
    assert_eq!(
        furniture_icon("escalera corta"),
        Some("images/Items/stairway_short.png")
    );
    assert_eq!(
        furniture_icon("escalera larga"),
        Some("images/Items/stairway_long.png")
    );
    assert_eq!(
        tile_icon(TileIcon::CliffEdge),
        "images/Items/cliff_edge.png"
    );
}
