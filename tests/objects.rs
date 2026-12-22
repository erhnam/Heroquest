//! Objetos de mapa: muebles que bloquean y superposiciones que no.

use rolegame::dice::ScriptedDice;
use rolegame::entity::EntityType;
use rolegame::game::{Board, Direction, Event};
use rolegame::map::Map;
use rolegame::turn::HeroTurnState;

fn map_with_objects() -> Map {
    Map::parse(
        "[TILES]\n\
         ########\n\
         #111111#\n\
         #111111#\n\
         ########\n\
         [OBJECTS]\n\
         Furniture, 2, 1, 1, Mesa, 3, 2\n\
         Overlay, 6, 1, 1, Lava, 1, 1, bloquea=no\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, -",
    )
    .unwrap()
}

fn turn() -> HeroTurnState {
    HeroTurnState {
        movement_total: 6,
        movement_remaining: 6,
        moved: false,
        action_taken: false,
        primary_taken: false,
        search_taken: false,
        turn_over: false,
        must_leave: false,
        door_crossed: false,
        allow_split_move: false,
        pending_move: None,
    }
}

#[test]
fn objects_parse_blocking_and_overlay() {
    let map = map_with_objects();
    assert_eq!(map.furniture.len(), 2);
    let mesa = &map.furniture[0];
    assert_eq!(mesa.name, "Mesa");
    assert_eq!(mesa.symbol, 'M', "el símbolo se deriva del nombre");
    assert!(mesa.blocks_movement);
    let lava = &map.furniture[1];
    assert_eq!(lava.name, "Lava");
    assert_eq!(lava.symbol, 'L');
    assert!(!lava.blocks_movement);
}

#[test]
fn blocking_furniture_stops_movement_but_overlay_does_not() {
    let map = map_with_objects();
    let mut board = Board::new(map);
    let hero = board
        .entities
        .iter()
        .find(|e| e.entity_type == EntityType::Hero)
        .unwrap()
        .id;
    let mut dice = ScriptedDice::new(vec![]);

    // Mesa en (2,1): el paso desde (1,1) se bloquea.
    let events = board.move_step(hero, Direction::East, &mut turn(), &mut dice);
    assert!(events.iter().any(|e| matches!(e, Event::Blocked { .. })));

    // Superposición en (6,1): se puede pisar.
    if let Some(entity) = board.entity_mut(hero) {
        entity.position = rolegame::entity::Position::new(5, 1);
    }
    let events = board.move_step(hero, Direction::East, &mut turn(), &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Moved { to, .. } if to.x == 6 && to.y == 1)),
        "la lava no debe bloquear el paso"
    );
}

#[test]
fn base_template_merges_mask() {
    use std::fs;
    let dir = std::env::temp_dir().join(format!("hq_base_test_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let base = dir.join("base.txt");
    let mission = dir.join("mission.txt");
    fs::write(&base, "[TILES]\n####\n#11#\n#11#\n####\n").unwrap();
    fs::write(
        &mission,
        "[BASE]\nbase.txt\n[TILES]\n####\n#:##\n#:P#\n####\n[ENTITIES]\nHero, 1, 1, 1, Human, Barbarian, -\n",
    )
    .unwrap();
    let map = Map::from_file(mission.to_str().unwrap()).unwrap();
    assert_eq!(map.tile_at(1, 1), Some(&rolegame::map::Tile::Floor));
    assert_eq!(map.room_id_at(1, 1), 1);
    assert!(matches!(
        map.tile_at(2, 2),
        Some(rolegame::map::Tile::Pit { .. })
    ));
    // La máscara `#` tapa una casilla que en la plantilla era suelo.
    assert_eq!(map.tile_at(2, 1), Some(&rolegame::map::Tile::Wall));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn entry_cell_is_floor_and_allows_stacking() {
    let map = Map::parse(
        "[TILES]\n\
         ####\n\
         #11#\n\
         ####\n\
         [ENTRY]\n\
         0, 1\n\
         [ENTITIES]\n\
         Hero, 0, 1, 0, Human, Barbarian, -\n\
         Hero, 0, 1, 0, Human, Mage, -",
    )
    .unwrap();
    assert_eq!(map.entries, vec![(0, 1)]);
    assert_eq!(map.tile_at(0, 1), Some(&rolegame::map::Tile::Floor));
    assert_eq!(map.room_id_at(0, 1), 0);
    let board = Board::new(map);
    assert!(board.tile_allows_sharing(0, 1));
    let heroes: Vec<_> = board
        .entities
        .iter()
        .filter(|e| e.entity_type == EntityType::Hero)
        .map(|e| e.id)
        .collect();
    assert_eq!(heroes.len(), 2);
    assert!(!board.sharing_violation(heroes[0]));
}

#[test]
fn tall_objects_block_line_of_sight_by_default() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [OBJECTS]\n\
         Furniture, 3, 1, 1, Estatua, 1, 1\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, -\n\
         Enemy, 5, 1, 1, Goblin, Minion, -",
    )
    .unwrap();
    let statue = map
        .furniture
        .iter()
        .find(|f| f.name == "Estatua")
        .expect("estatua");
    assert!(statue.blocks_vision);
    let board = Board::new(map);
    let hero = board
        .entities
        .iter()
        .find(|e| e.entity_type == EntityType::Hero)
        .unwrap();
    let enemy = board
        .entities
        .iter()
        .find(|e| e.entity_type == EntityType::Enemy)
        .unwrap();
    assert!(!board.line_of_sight(hero.position, enemy.position));
}

#[test]
fn trees_statues_and_columns_are_solid_obstacles() {
    let map = Map::parse(
        "[TILES]\n\
         #########\n\
         #1111111#\n\
         #1111111#\n\
         #1111111#\n\
         #1111111#\n\
         #########\n\
         [OBJECTS]\n\
         Furniture, 1, 1, 1, Pino, 1, 1\n\
         Furniture, 2, 1, 1, Pino grande, 2, 2\n\
         Furniture, 4, 1, 1, Pino nórdico, 1, 1\n\
         Furniture, 5, 1, 1, Pino nórdico grande, 2, 2\n\
         Furniture, 1, 3, 1, Estatua, 1, 1\n\
         Furniture, 2, 3, 1, Estatua maldita, 1, 1\n\
         Furniture, 3, 3, 1, Columna, 1, 1\n\
         Furniture, 4, 3, 1, Columna inestable, 1, 1\n\
         [ENTITIES]\n\
         Hero, 7, 1, 1, Human, Barbarian, -",
    )
    .unwrap();
    let expected = [
        ("Pino", (1, 1)),
        ("Pino grande", (2, 2)),
        ("Pino nórdico", (1, 1)),
        ("Pino nórdico grande", (2, 2)),
        ("Estatua", (1, 1)),
        ("Estatua maldita", (1, 1)),
        ("Columna", (1, 1)),
        ("Columna inestable", (1, 1)),
    ];
    assert_eq!(map.furniture.len(), expected.len());
    for (name, size) in expected {
        let f = map
            .furniture
            .iter()
            .find(|f| f.name == name)
            .unwrap_or_else(|| panic!("falta {name}"));
        assert_eq!((f.width, f.height), size, "{name}");
        assert!(f.blocks_movement, "{name} debe ser sólido");
        assert!(f.blocks_vision, "{name} debe bloquear visión");
    }
    let mut board = Board::new(map);
    // Todas las casillas de la huella de cada obstáculo están ocupadas.
    let pino_grande = board
        .map
        .furniture
        .iter()
        .find(|f| f.name == "Pino grande")
        .unwrap();
    for dy in 0..pino_grande.height as i32 {
        for dx in 0..pino_grande.width as i32 {
            assert!(board.is_tile_occupied(pino_grande.x + dx, pino_grande.y + dy, None));
        }
    }
    let hero = board
        .entities
        .iter()
        .find(|e| e.entity_type == EntityType::Hero)
        .unwrap()
        .id;
    let mut dice = ScriptedDice::new(vec![]);
    let events = board.move_step(hero, Direction::West, &mut turn(), &mut dice);
    assert!(
        events.iter().any(|e| matches!(e, Event::Blocked { .. })),
        "el árbol de 2x2 debe bloquear el paso: {events:?}"
    );
}
