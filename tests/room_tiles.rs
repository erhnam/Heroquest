//! Tiles de habitación de expansiones (`images/Tiles`).

use rolegame::dice::ScriptedDice;
use rolegame::entity::{EntityId, EntityType, Position};
use rolegame::game::{Board, Direction, Event};
use rolegame::map::{Map, RoomTileKind};
use rolegame::turn::HeroTurnState;

fn rotating_map() -> Map {
    Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #11111#\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 4, 2, 1, Human, Barbarian, broad_sword\n\
         [ROOM_TILES]\n\
         1, Rotating_room, x=1, y=1, w=4, h=4, tipo=giratoria, puertas=5:1;5:2;5:3;5:4\n",
    )
    .unwrap()
}

fn hero_id(board: &Board) -> EntityId {
    board
        .entities
        .iter()
        .find(|entity| entity.entity_type == EntityType::Hero)
        .unwrap()
        .id
}

fn turn_with_movement(movement: u8) -> HeroTurnState {
    let mut turn = HeroTurnState::awaiting_choice(2);
    turn.movement_total = movement;
    turn.movement_remaining = movement;
    turn
}

#[test]
fn room_tile_section_parses_and_computes_bbox() {
    let map = Map::parse(
        "[TILES]\n\
         ########\n\
         #1111#.#\n\
         #1111#.#\n\
         #1111#.#\n\
         #1111#.#\n\
         ########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [ROOM_TILES]\n\
         1, Rotating_room, tipo=giratoria, puertas=6:1;6:2;6:3;6:4\n",
    )
    .unwrap();
    let tile = map.room_tile_for(1).expect("tile de sala 1");
    assert_eq!(tile.image, "Rotating_room");
    assert_eq!(tile.kind, RoomTileKind::Rotating);
    assert_eq!((tile.x, tile.y, tile.w, tile.h), (1, 1, 4, 4));
    assert_eq!(tile.doors, vec![(6, 1), (6, 2), (6, 3), (6, 4)]);
    assert!(map.room_tile_at_cell(2, 1).is_some());
    assert!(map.room_tile_at_cell(0, 0).is_none());
}

#[test]
fn room_tile_supports_explicit_rectangle() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [ROOM_TILES]\n\
         1, Throne_room, x=1, y=1, w=4, h=3\n",
    )
    .unwrap();
    let tile = map.room_tile_for(1).unwrap();
    assert_eq!((tile.x, tile.y, tile.w, tile.h), (1, 1, 4, 3));
    assert!(map.room_tile_at_cell(4, 3).is_some());
    assert!(map.room_tile_at_cell(4, 4).is_none());
}

#[test]
fn room_tile_rejects_invalid_definitions() {
    let base = "[TILES]\n\
                #####\n\
                #111#\n\
                #####\n\
                [ENTITIES]\n\
                Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
                [ROOM_TILES]\n";
    let cases = [
        ("1, No_existe\n", "desconocida"),
        ("9, Rotating_room, puertas=1:1;1:2;1:3;1:4\n", "inexistente"),
        ("1, Rotating_room, tipo=rara\n", "desconocido"),
        ("1, Rotating_room\n1, Throne_room\n", "duplicado"),
        ("1, Rotating_room, tipo=giratoria\n", "4 puertas"),
        (
            "1, Rotating_room, tipo=giratoria, puertas=1:1;1:2;1:3\n",
            "4 puertas",
        ),
        (
            "1, Rotating_room, tipo=giratoria, puertas=1:1;1:2;1:3;1:4\n",
            "fuera del tile",
        ),
        ("1, Throne_room, x=1, y=1, w=2\n", "x, y, w y h"),
        ("1, Throne_room, opcion=1\n", "desconocida"),
        ("1, Throne_room, giro=45\n", "Rotación"),
        (
            "1, Throne_room, puertas=1:2;2:2;2:3;3:3\n",
            "Solo la Sala Giratoria",
        ),
    ];
    for (line, expected) in cases {
        let error = Map::parse(&format!("{base}{line}"))
            .err()
            .unwrap_or_else(|| panic!("debió fallar: {line}"));
        assert!(
            error.contains(expected),
            "para '{line}' se esperaba '{expected}', llegó: {error}"
        );
    }
}

#[test]
fn rotating_room_picks_door_one_to_four_with_red_die() {
    let cases = [(1, 1), (2, 1), (3, 2), (4, 3), (5, 3), (6, 4)];
    for (roll, door) in cases {
        let mut board = Board::new(rotating_map());
        let hero = hero_id(&board);
        let mut turn = turn_with_movement(6);
        let mut dice = ScriptedDice::new(vec![]).with_d6(vec![roll]);
        let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
        let dest = events.iter().find_map(|event| match event {
            Event::Moved { to, .. } => Some(*to),
            _ => None,
        });
        assert_eq!(
            dest,
            Some(Position::new(5, door)),
            "dado rojo {roll} debe salir por la Puerta {door}; eventos: {events:?}"
        );
        assert!(
            events.iter().any(|event| matches!(
                event,
                Event::Info(text) if text.contains(&format!("Puerta {door}"))
            )),
            "dado rojo {roll}: falta el aviso de puerta"
        );
        assert_eq!(board.entity(hero).unwrap().position, Position::new(5, door));
        assert_eq!(turn.movement_remaining, 5);
    }
}

#[test]
fn rotating_room_does_not_roll_until_leaving_or_enter() {
    // Moverse dentro del tile no tira el dado rojo: el héroe va de (4,2) a (3,2).
    let mut board = Board::new(rotating_map());
    let hero = hero_id(&board);
    let mut turn = turn_with_movement(6);
    let mut dice = ScriptedDice::new(vec![]).with_d6(vec![6]);
    let events = board.move_step(hero, Direction::West, &mut turn, &mut dice);
    assert!(events.iter().any(|event| matches!(
        event,
        Event::Moved { to, .. } if *to == Position::new(3, 2)
    )));
    assert!(!events.iter().any(|event| matches!(
        event,
        Event::Info(text) if text.contains("Sala Giratoria")
    )));

    // Entrar al tile desde fuera tampoco tira.
    if let Some(entity) = board.entity_mut(hero) {
        entity.position = Position::new(5, 2);
    }
    let mut turn = turn_with_movement(6);
    let events = board.move_step(hero, Direction::West, &mut turn, &mut dice);
    assert!(events.iter().any(|event| matches!(
        event,
        Event::Moved { to, .. } if *to == Position::new(4, 2)
    )));
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, Event::Info(text) if text.contains("Sala Giratoria")))
    );
}

#[test]
fn rotating_room_blocks_if_chosen_door_is_occupied() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #11111#\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 4, 2, 1, Human, Barbarian, broad_sword\n\
         Hero, 2, 5, 1, Elf, Elf, short_sword\n\
         [ROOM_TILES]\n\
         1, Rotating_room, x=1, y=1, w=4, h=4, tipo=giratoria, puertas=5:1;5:2;5:3;5:4\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let mut turn = turn_with_movement(6);
    // Un 6 manda a la Puerta 4, ocupada por el Elfo en (2,5)? No: (5,4) libre;
    // colocamos al Elfo en (5,4) para comprobar el bloqueo.
    if let Some(other) = board.entities.iter_mut().find(|entity| entity.id != hero) {
        other.position = Position::new(5, 4);
    }
    let mut dice = ScriptedDice::new(vec![]).with_d6(vec![6]);
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(events.iter().any(|event| matches!(
        event,
        Event::Blocked { reason, .. } if reason.contains("Puerta 4")
    )));
    // Ni se mueve ni gasta movimiento.
    assert_eq!(board.entity(hero).unwrap().position, Position::new(4, 2));
    assert_eq!(turn.movement_remaining, 6);
}

#[test]
fn room_tile_supports_rotation_degrees_and_uv_mapping() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [ROOM_TILES]\n\
         1, Throne_room, giro=270\n",
    )
    .unwrap();
    assert_eq!(map.room_tile_for(1).unwrap().rotation, 270);

    use rolegame::map::room_tile::rotated_source_uv;
    let close = |a: (f32, f32, f32, f32), b: (f32, f32, f32, f32)| {
        (a.0 - b.0).abs() < 1e-6
            && (a.1 - b.1).abs() < 1e-6
            && (a.2 - b.2).abs() < 1e-6
            && (a.3 - b.3).abs() < 1e-6
    };
    assert!(close(
        rotated_source_uv(0, 4, 4, 0, 0).unwrap(),
        (0.0, 0.0, 0.25, 0.25)
    ));
    assert!(close(
        rotated_source_uv(90, 4, 4, 0, 0).unwrap(),
        (0.0, 0.75, 0.25, 1.0)
    ));
    assert!(close(
        rotated_source_uv(180, 4, 4, 0, 0).unwrap(),
        (0.75, 0.75, 1.0, 1.0)
    ));
    assert!(close(
        rotated_source_uv(270, 4, 4, 0, 0).unwrap(),
        (0.75, 0.0, 1.0, 0.25)
    ));
    // Rectángulo no cuadrado: la rotación no altera el rectángulo destino.
    assert!(close(
        rotated_source_uv(90, 2, 4, 0, 0).unwrap(),
        (0.0, 0.5, 0.25, 1.0)
    ));
    assert!(rotated_source_uv(45, 4, 4, 0, 0).is_none());
    assert!(rotated_source_uv(0, 4, 4, 4, 0).is_none());
}

#[test]
fn catalog_paths_and_expansion_maps_are_wired() {
    for (name, path) in rolegame::map::room_tile::ROOM_TILE_IMAGES {
        assert_eq!(rolegame::map::room_tile::room_tile_path(name), Some(*path));
        assert!(
            std::path::Path::new(path).exists(),
            "falta la imagen {path}"
        );
    }

    let mut used = std::collections::HashSet::new();
    for entry in std::fs::read_dir("maps").unwrap() {
        let dir = entry.unwrap().path();
        if !dir.is_dir() || dir.file_name().unwrap() == "templates" {
            continue;
        }
        for file in std::fs::read_dir(dir).unwrap() {
            let path = file.unwrap().path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("txt") {
                continue;
            }
            let map = Map::load(path.to_str().unwrap())
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            used.extend(map.room_tiles.iter().map(|tile| tile.image.clone()));
        }
    }
    for (name, _) in rolegame::map::room_tile::ROOM_TILE_IMAGES {
        assert!(
            used.contains(*name),
            "la imagen de tile {name} no está asignada a ninguna sala"
        );
    }
}

#[test]
fn key_expansion_tiles_are_declared() {
    let check = |path: &str, room: u32, image: &str| {
        let map = Map::load(path).unwrap();
        let tile = map
            .room_tile_for(room)
            .unwrap_or_else(|| panic!("{path}: falta tile en sala {room}"));
        assert_eq!(tile.image, image, "{path} sala {room}");
    };
    let map = Map::load("maps/trowl/mision02.txt").unwrap();
    let rotating = map.room_tile_for(9).expect("Sala Giratoria");
    assert_eq!(rotating.image, "Rotating_room");
    assert_eq!(rotating.kind, RoomTileKind::Rotating);
    assert_eq!(rotating.doors.len(), 4);
    check("maps/trowl/mision06.txt", 10, "Throne_room");
    check("maps/trowl/mision10.txt", 17, "Throne_room");
    check("maps/congelado/mision08.txt", 11, "Scepter_room");
    check("maps/congelado/mision07.txt", 8, "Living_fog_room");
    check("maps/congelado/mision09.txt", 12, "The_seat_of_power_room");
    check("maps/congelado/mision10.txt", 26, "Treasure_room");
    check("maps/espejo/mision04.txt", 12, "Artificie_room");
    check("maps/espejo/mision05.txt", 5, "Alchemy_room");
    check("maps/delthrak/mision02.txt", 13, "Jungle3");
    check("maps/luna/mision01.txt", 3, "Water_room_4x5");
    check("maps/toh/mision08.txt", 12, "Crater_room");
}
