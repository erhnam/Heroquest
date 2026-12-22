//! Fichas de habitación grandes divididas en varias salas lógicas (IDs).
//! La misma imagen puede cubrir dos habitaciones distintas; la visión, los
//! muros de borde y la activación de monstruos deben respetar cada ID.

use rolegame::entity::Position;
use rolegame::game::Board;
use rolegame::map::Map;

#[test]
fn ficha_grande_dividida_no_revela_ni_activa_la_otra_habitacion() {
    let map = Map::parse(
        "[TILES]\n\
         ########\n\
         #111111#\n\
         #111111#\n\
         #222222#\n\
         #222222#\n\
         ########\n\
         [ENTITIES]\n\
         Hero, 3, 4, 2, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 1, Orc, Warrior, -\n\
         [ROOM_TILES]\n\
         1, Church_room, x=1, y=1, w=6, h=4\n\
         [DOORS]\n\
         3, 2, S\n",
    )
    .unwrap();
    assert_eq!(map.room_id_at(2, 1), 1);
    assert_eq!(map.room_id_at(2, 4), 2);
    assert_eq!(
        map.room_tile_at_cell(2, 1).map(|t| t.image.as_str()),
        Some("Church_room")
    );
    assert_eq!(
        map.room_tile_at_cell(2, 4).map(|t| t.image.as_str()),
        Some("Church_room"),
        "la misma ficha visual cubre las dos habitaciones"
    );
    assert!(map.edge_blocked(2, 2, 2, 3), "la línea entre IDs es muro");
    assert!(!map.doors[0].open, "la puerta de la iglesia está cerrada");

    let mut board = Board::new(map);
    let hero = board.living_heroes()[0];
    let enemy = board.living_enemies()[0];
    assert_eq!(board.entity(hero).unwrap().position, Position::new(3, 4));
    assert_eq!(board.entity(enemy).unwrap().room_id, 1);

    // El Héroe está en la habitación 2 (cementerio/entrada). Solo se revela y
    // activa esa habitación; la iglesia 1 sigue oculta tras su puerta.
    board.activate_room(2);
    assert!(board.map.is_visible(3, 4));
    assert!(!board.room_should_activate(1));
    assert!(!board.map.is_visible(2, 1), "la iglesia no debe verse");
    assert!(
        !board.entity(enemy).unwrap().active,
        "el monstruo no se activa"
    );
    assert!(
        !board.line_of_sight_sight(Position::new(3, 4), Position::new(2, 1)),
        "la línea de visión cruza el muro entre salas"
    );

    // Al abrir la puerta divisoria, la sala 1 sí se activa y revela.
    board.map.doors[0].open = true;
    assert!(board.room_should_activate(1));
    board.activate_room(1);
    assert!(board.map.is_visible(2, 1));
    assert!(board.entity(enemy).unwrap().active);
}

#[test]
fn puerta_cerrada_entre_subhabitaciones_bloquea_paso_y_vision() {
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #1111#\n\
         #1111#\n\
         #2222#\n\
         #2222#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 1, 4, 2, Orc, Warrior, -\n\
         [ROOM_TILES]\n\
         1, Church_room, x=1, y=1, w=4, h=4\n\
         [DOORS]\n\
         2, 2, S\n",
    )
    .unwrap();
    let board = Board::new(map);
    assert!(board.map.edge_blocked(2, 2, 2, 3));
    assert!(
        !board.room_should_activate(2),
        "la puerta cerrada no activa la habitación inferior"
    );
    let map2 = Map::parse(
        "[TILES]\n\
         ######\n\
         #1111#\n\
         #1111#\n\
         #2222#\n\
         #2222#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 1, 4, 2, Orc, Warrior, -\n\
         [ROOM_TILES]\n\
         1, Church_room, x=1, y=1, w=4, h=4\n\
         [DOORS]\n\
         2, 2, S, abierta\n",
    )
    .unwrap();
    assert!(map2.doors[0].open);
    let board2 = Board::new(map2);
    assert!(board2.room_should_activate(2));
}

#[test]
fn entrar_por_puerta_inferior_no_revela_la_iglesia_superior_separada_por_tira() {
    // Reproduce el caso del mapa con Dun_CHURCH: room 1 ocupa la iglesia
    // superior y la franja inferior de entrada, con una tira de room 3 en
    // medio que las deja desconectadas. La puerta del cementerio (room 2)
    // solo debe revelar el componente inferior.
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #33333#\n\
         #11111#\n\
         #11111#\n\
         #22222#\n\
         #22222#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 2, 6, 2, Human, Barbarian, bold_sword\n\
         Enemy, 2, 2, 1, ChaosSorcerer, Minion, -\n\
         [ROOM_TILES]\n\
         1, Dun_CHURCH, x=1, y=1, w=5, h=5\n\
         [DOORS]\n\
         2, 5, S\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = board.living_heroes()[0];
    let enemy = board.living_enemies()[0];
    assert_eq!(board.map.room_id_at(2, 2), 1);
    assert_eq!(board.map.room_id_at(2, 4), 1);
    assert_eq!(board.map.room_id_at(2, 3), 3);

    board.open_door(hero, rolegame::game::Direction::North);
    assert!(board.map.is_visible(2, 4), "la entrada inferior se revela");
    assert!(
        !board.map.is_visible(2, 2),
        "la iglesia superior no debe verse"
    );
    assert!(!board.map.is_visible(2, 3), "la tira intermedia tampoco");
    assert!(!board.entity(enemy).unwrap().active, "el mago no se activa");
    assert!(
        !board.line_of_sight_sight(Position::new(2, 4), Position::new(2, 2)),
        "la tira de otro ID corta la línea de visión"
    );
}
