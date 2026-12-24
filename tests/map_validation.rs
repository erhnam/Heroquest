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
        was_secret: false,
        double: false,
        kind: Default::default(),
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

#[test]
fn validator_rejects_entry_without_border_or_door() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #111#\n\
         #####\n\
         [ENTRY]\n\
         2, 1\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, -",
    )
    .unwrap();
    let errors = validate_map(&map);
    assert!(
        errors.iter().any(|e| e.contains("borde exterior")),
        "debe avisar de que la entrada no está en el borde: {errors:?}"
    );
    assert!(
        errors.iter().any(|e| e.contains("puerta")),
        "debe avisar de que la entrada no tiene puerta: {errors:?}"
    );
}

#[test]
fn editor_can_load_the_common_board() {
    let mut ed = EditorState::new();
    ed.load_common_board().expect("cargar tablero común");
    assert_eq!(ed.width, 28);
    assert_eq!(ed.height, 21);
    assert_eq!(ed.tile_at(1, 1), Tile::Floor);
    assert_eq!(ed.tile_at(0, 0), Tile::Wall);
}

#[test]
fn editor_writes_overlays_as_objects() {
    let mut ed = EditorState::new();
    ed.tiles[2 * ed.width + 2] = Tile::Floor;
    ed.tiles[2 * ed.width + 3] = Tile::Floor;
    ed.heroes.push(EditorHero {
        x: 2,
        y: 2,
        class: "Barbarian".to_string(),
    });
    ed.furniture.push(rolegame::gfx::editor::EditorFurniture {
        x: 3,
        y: 2,
        name: "Lava".to_string(),
        symbol: 'L',
        blocks_movement: false,
        blocks_vision: false,
    });
    let text = ed.render_map().expect("render");
    assert!(text.contains("[OBJECTS]"));
    assert!(text.contains("Overlay, 3, 2"));
    let map = Map::parse(&text).expect("parse");
    let lava = map
        .furniture
        .iter()
        .find(|f| f.name == "Lava")
        .expect("lava");
    assert!(!lava.blocks_movement);
}

#[test]
fn editor_writes_entry_cells() {
    let mut ed = EditorState::new();
    ed.tiles[ed.width] = Tile::Floor;
    ed.entries.push((0, 1));
    ed.heroes.push(EditorHero {
        x: 0,
        y: 1,
        class: "Barbarian".to_string(),
    });
    let text = ed.render_map().expect("render");
    assert!(text.contains("[ENTRY]"));
    let map = Map::parse(&text).expect("parse");
    assert_eq!(map.entries, vec![(0, 1)]);
    assert_eq!(map.room_id_at(0, 1), 0);
}

#[test]
fn editor_can_save_common_board_as_base_mask() {
    let mut ed = EditorState::new();
    ed.load_common_board().expect("tablero común");
    ed.heroes.push(EditorHero {
        x: 1,
        y: 1,
        class: "Barbarian".to_string(),
    });
    let text = ed.render_map().expect("render");
    assert!(text.contains("[BASE]"));
    assert!(text.contains("maps/templates/board.txt"));
    let map = Map::parse_with_base(&text, "maps/test.txt").expect("parse");
    assert_eq!(map.width, 28);
    assert_eq!(map.height, 21);
    assert_eq!(map.tile_at(1, 1), Some(&Tile::Floor));
}

#[test]
fn editor_can_load_first_light_template() {
    let mut ed = EditorState::new();
    ed.load_template("maps/templates/first_light.txt")
        .expect("plantilla First Light");
    assert_eq!(ed.width, 28);
    assert_eq!(ed.height, 19);
    assert_eq!(ed.tile_at(2, 2), Tile::Floor);
    ed.heroes.push(EditorHero {
        x: 2,
        y: 2,
        class: "Barbarian".to_string(),
    });
    let text = ed.render_map().expect("render");
    assert!(text.contains("first_light.txt"));
    let map = Map::parse_with_base(&text, "maps/test.txt").expect("parse");
    assert_eq!(map.width, 28);
    assert_eq!(map.height, 19);
}

/// Diagnóstico de IDs de sala contra la plantilla común. No falla: comprueba
/// que todas las misiones usan IDs de sala canónicos. La geometría exacta
/// puede diferir en casillas de borde que cada plano necesita conservar.
#[test]
#[ignore]
fn room_alignment_report() {
    let template = std::fs::read_to_string("maps/templates/board.txt").expect("plantilla");
    let template = format!("{template}\n[ENTITIES]\nHero, 2, 2, 1, Human, Barbarian, -\n");
    let base = Map::parse(&template).expect("plantilla común");
    let canonical: std::collections::HashSet<u32> = base
        .room_ids
        .iter()
        .flatten()
        .copied()
        .filter(|r| *r > 0)
        .collect();
    for key in [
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
    ] {
        for path in campaign_maps(key) {
            let Ok(map) = Map::load(&path) else { continue };
            if map.width != base.width || map.height != base.height {
                println!("{path}: dimensiones distintas de la plantilla");
                continue;
            }
            let mut unknown = std::collections::BTreeSet::new();
            for y in 0..map.height as i32 {
                for x in 0..map.width as i32 {
                    let room = map.room_id_at(x, y);
                    if room > 0 && !canonical.contains(&room) {
                        unknown.insert(room);
                    }
                }
            }
            if !unknown.is_empty() {
                println!("{path}: salas fuera del catálogo canónico: {unknown:?}");
            }
        }
    }
}

/// Diagnóstico de geometría de salas contra la plantilla. No falla: muestra
/// cuántas casillas de suelo tienen una sala distinta a la del tablero común.
#[test]
#[ignore]
fn room_geometry_report() {
    let template = std::fs::read_to_string("maps/templates/board.txt").expect("plantilla");
    let template = format!("{template}\n[ENTITIES]\nHero, 2, 2, 1, Human, Barbarian, -\n");
    let base = Map::parse(&template).expect("plantilla común");
    for key in [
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
    ] {
        for path in campaign_maps(key) {
            let Ok(map) = Map::load(&path) else { continue };
            if map.width != base.width || map.height != base.height {
                continue;
            }
            let mut diffs = 0;
            for y in 0..map.height as i32 {
                for x in 0..map.width as i32 {
                    let floor =
                        |t: Option<&Tile>| matches!(t, Some(Tile::Floor) | Some(Tile::Stairs));
                    if floor(map.tile_at(x, y))
                        && floor(base.tile_at(x, y))
                        && map.room_id_at(x, y) != base.room_id_at(x, y)
                    {
                        diffs += 1;
                    }
                }
            }
            if diffs > 0 {
                println!("{path}: {diffs} casillas con sala distinta al tablero común");
            }
        }
    }
}

#[test]
fn forge_room_must_exist_in_the_map() {
    let base = |forge: &str| {
        format!(
            "[TILES]\n\
             #####\n\
             #111#\n\
             #####\n\
             [ENTITIES]\n\
             Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
             [FORJA]\n\
             {forge}"
        )
    };
    assert!(Map::parse(&base("1")).is_ok());
    let missing = Map::parse(&base("9")).err().expect("debe fallar");
    assert!(
        missing.contains("Sala de forja inválida")
            && missing.contains("sala 9")
            && missing.contains("no existe"),
        "{missing}"
    );
    let zero = Map::parse(&base("0")).err().expect("debe fallar");
    assert!(
        zero.contains("Sala de forja inválida") && zero.contains("sala 0"),
        "{zero}"
    );
}

#[test]
fn reinforcements_validate_races_and_fields() {
    let base = |extra: &str| {
        format!(
            "[TILES]\n\
             #####\n\
             #111#\n\
             #####\n\
             [ENTITIES]\n\
             Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
             [REFUERZOS]\n\
             {extra}"
        )
    };
    let valid = base("celdas = 2,1\nrazas = Orco; Skeleton\npor_turno = 1\ndado_rojo = no");
    let map = Map::parse(&valid).expect("refuerzos válidos");
    assert_eq!(map.reinforcements.len(), 1);
    assert_eq!(map.reinforcements[0].cells, vec![(2, 1)]);

    let bad_race = Map::parse(&base("celdas = 2,1\nrazas = Unicornio\npor_turno = 1"))
        .err()
        .expect("raza desconocida");
    assert!(
        bad_race.contains("Raza de refuerzo desconocida: 'Unicornio'"),
        "{bad_race}"
    );

    let zero_per_turn = Map::parse(&base("celdas = 2,1\nrazas = Orco\npor_turno = 0"))
        .err()
        .expect("por_turno 0");
    assert!(
        zero_per_turn.contains("por_turno inválido") && zero_per_turn.contains("al menos 1"),
        "{zero_per_turn}"
    );

    let no_races = Map::parse(&base("celdas = 2,1\npor_turno = 1"))
        .err()
        .expect("sin razas");
    assert!(no_races.contains("sin razas"), "{no_races}");

    let no_cells = Map::parse(&base("razas = Orco\npor_turno = 1"))
        .err()
        .expect("sin casillas");
    assert!(no_cells.contains("sin casillas"), "{no_cells}");

    let bad_bool = Map::parse(&base(
        "celdas = 2,1\nrazas = Orco\npor_turno = 1\ndado_rojo = quizá",
    ))
    .err()
    .expect("booleano inválido");
    assert!(bad_bool.contains("Valor booleano inválido"), "{bad_bool}");
}

#[test]
fn traps_section_keeps_room_id_and_parses_types() {
    let content = "[TILES]\n\
                   #####\n\
                   #111#\n\
                   #####\n\
                   [ENTITIES]\n\
                   Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
                   [TRAPS]\n\
                   2, 1, foso\n\
                   3, 1, lanza, descubierta\n";
    let map = Map::parse(content).expect("mapa con [TRAPS]");
    assert_eq!(map.room_id_at(2, 1), 1, "el foso conserva la sala");
    assert!(matches!(
        map.tile_at(2, 1),
        Some(rolegame::map::Tile::Pit {
            discovered: false,
            active: true,
            ..
        })
    ));
    assert!(matches!(
        map.tile_at(3, 1),
        Some(rolegame::map::Tile::Trap {
            kind: rolegame::map::TrapType::Spear,
            discovered: true,
            active: true,
            ..
        })
    ));
    assert_eq!(map.room_id_at(3, 1), 1, "la lanza conserva la sala");
}

#[test]
fn explicit_object_size_overrides_canonical_size() {
    let content = "[TILES]\n\
                   #####\n\
                   #111#\n\
                   #####\n\
                   [ENTITIES]\n\
                   Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
                   [OBJECTS]\n\
                   Furniture, 3, 1, 1, Estante de armas, 1, 1, tamano=1x1\n";
    let map = Map::parse(content).expect("mueble con tamaño explícito");
    let shelf = map
        .furniture
        .iter()
        .find(|f| f.name == "Estante de armas")
        .expect("estante");
    assert_eq!((shelf.width, shelf.height), (1, 1));
}
