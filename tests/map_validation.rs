//! Validador estructural de mapas y round-trip de tiles del editor.

use rolegame::gfx::editor::{Brush, EditorHero, EditorState};
use rolegame::map::{
    Map, Tile, TrapType, suggest_connections, suggest_wall_breaks, validate_map,
    validate_reachability,
};

fn campaign_maps(key: &str) -> Vec<String> {
    let dir = std::path::Path::new("maps").join(key);
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut out: Vec<String> = entries
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with("mision") && name.ends_with(".txt") {
                Some(format!("maps/{key}/{name}"))
            } else {
                None
            }
        })
        .collect();
    out.sort();
    out
}

#[test]
fn all_finished_campaigns_pass_the_validator() {
    let campaigns = [
        "base",
        "ltdk",
        "trowl",
        "ttp",
        "tsqt",
        "toh",
        "nc",
        "rogar",
        "xorxel",
        "norte",
        "caida",
        "cripta",
        "reinabruja",
        "congelado",
        "espejo",
        "luna",
        "delthrak",
    ];
    let mut failures = Vec::new();
    for key in campaigns {
        let maps = campaign_maps(key);
        assert!(!maps.is_empty(), "campaña sin misiones: {key}");
        for path in maps {
            let map = Map::load(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
            let errors = validate_map(&map);
            if !errors.is_empty() {
                failures.push(format!("{path}:\n  - {}", errors.join("\n  - ")));
            }
        }
    }
    for path in ["maps/level1.txt", "maps/level2.txt", "maps/level3.txt"] {
        if let Ok(map) = Map::load(path) {
            let errors = validate_map(&map);
            if !errors.is_empty() {
                failures.push(format!("{path}:\n  - {}", errors.join("\n  - ")));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Diagnóstico manual de accesibilidad. Hoy hay mapas antiguos con salas
/// selladas; se arreglarán en la fase de contenido. Ejecutar con:
/// `cargo test --test map_validation reachability_report -- --ignored --nocapture`
#[test]
#[ignore]
fn reachability_report() {
    let campaigns = [
        "base",
        "ltdk",
        "trowl",
        "ttp",
        "tsqt",
        "toh",
        "nc",
        "rogar",
        "xorxel",
        "norte",
        "caida",
        "cripta",
        "reinabruja",
        "congelado",
        "espejo",
        "luna",
        "delthrak",
    ];
    let mut failures = Vec::new();
    for key in campaigns {
        for path in campaign_maps(key) {
            let map = Map::load(&path).unwrap();
            let errors = validate_reachability(&map);
            if !errors.is_empty() {
                failures.push(format!("{path}:\n  - {}", errors.join("\n  - ")));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn editor_exports_doors_and_new_tiles_without_corrupting_rooms() {
    let mut ed = EditorState::new();
    ed.width = 7;
    ed.height = 5;
    ed.tiles = vec![Tile::Wall; 35];
    for y in 1..=3 {
        for x in 1..=5 {
            ed.tiles[y * 7 + x] = Tile::Floor;
        }
    }
    ed.tiles[2 * 7 + 2] = Brush::Door.to_tile();
    ed.tiles[2 * 7 + 3] = Tile::Door { open: true };
    ed.tiles[2 * 7 + 4] = Brush::SecretDoor.to_tile();
    ed.tiles[3 * 7 + 2] = Brush::MovingBlock.to_tile();
    ed.tiles[3 * 7 + 3] = Brush::Stairs.to_tile();
    ed.tiles[3 * 7 + 4] = Brush::Pit.to_tile();
    ed.heroes = vec![EditorHero {
        x: 1,
        y: 1,
        class: "Barbarian".to_string(),
    }];
    ed.doors.push(rolegame::map::map::DoorEdge {
        x: 5,
        y: 2,
        dir: 1,
        open: false,
        secret: false,
    });
    let text = ed.render_map().expect("render");
    let map = Map::parse(&text).expect("parse");
    assert!(matches!(
        map.tile_at(2, 2),
        Some(Tile::Door { open: false })
    ));
    assert!(matches!(map.tile_at(3, 2), Some(Tile::Door { open: true })));
    assert!(matches!(
        map.tile_at(4, 2),
        Some(Tile::SecretDoor {
            discovered: false,
            open: false
        })
    ));
    assert!(matches!(
        map.tile_at(2, 3),
        Some(Tile::Trap {
            kind: TrapType::MovingBlock,
            ..
        })
    ));
    assert!(matches!(map.tile_at(3, 3), Some(Tile::Stairs)));
    assert!(matches!(map.tile_at(4, 3), Some(Tile::Pit { .. })));
    assert!(map.doors.iter().any(|d| d.x == 5 && d.y == 2 && d.dir == 1));
}

#[test]
fn base_missions_define_their_objective() {
    for n in 1..=14 {
        let path = format!("maps/base/mision{n:02}.txt");
        let map = Map::load(&path).unwrap();
        assert!(
            map.objective.as_deref().is_some_and(|o| !o.is_empty()),
            "{path} sin [OBJECTIVE]"
        );
    }
}

#[test]
#[ignore]
fn suggest_connections_report() {
    let campaigns = [
        "trowl",
        "ttp",
        "tsqt",
        "rogar",
        "caida",
        "cripta",
        "reinabruja",
        "congelado",
        "espejo",
        "luna",
        "delthrak",
    ];
    for key in campaigns {
        for path in campaign_maps(key) {
            let map = Map::load(&path).unwrap();
            let suggestions = suggest_connections(&map);
            if !suggestions.is_empty() {
                println!("{path}: {suggestions:?}");
            }
        }
    }
}

#[test]
#[ignore]
fn suggest_wall_breaks_report() {
    let campaigns = [
        "trowl",
        "ttp",
        "tsqt",
        "rogar",
        "caida",
        "cripta",
        "reinabruja",
        "espejo",
    ];
    for key in campaigns {
        for path in campaign_maps(key) {
            let map = Map::load(&path).unwrap();
            let breaks = suggest_wall_breaks(&map);
            if !breaks.is_empty() {
                println!("{path}: {breaks:?}");
            }
        }
    }
}
