//! Reglas de terreno de El Horror Congelado (páginas 5 y 6 del libro):
//! Hielo Resbaladizo, Bóveda de Hielo, Río Helado, Cornisa de Hielo,
//! Habitación de Niebla Viviente, Sala del Cetro y Abismo Insondable.

use rolegame::dice::{DiceFace, ScriptedDice};
use rolegame::entity::{EntityId, EntityType, Position};
use rolegame::game::{Board, Direction, Event};
use rolegame::map::Map;
use rolegame::turn::HeroTurnState;

fn turn_with(movement: u8) -> HeroTurnState {
    HeroTurnState {
        movement_total: movement,
        movement_remaining: movement,
        pending_move: None,
        moved: false,
        action_taken: false,
        primary_taken: false,
        search_taken: false,
        turn_over: false,
        must_leave: false,
        door_crossed: false,
        allow_split_move: false,
    }
}

fn hero_id(board: &Board) -> EntityId {
    board
        .entities
        .iter()
        .find(|e| e.entity_type == EntityType::Hero)
        .unwrap()
        .id
}

fn enemy_id(board: &Board) -> EntityId {
    board
        .entities
        .iter()
        .find(|e| e.entity_type == EntityType::Enemy)
        .unwrap()
        .id
}

fn ice_map(tile: &str) -> Map {
    Map::parse(&format!(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [ROOM_TILES]\n\
         1, {tile}, x=2, y=1, w=4, h=1"
    ))
    .unwrap()
}

#[test]
fn hielo_resbaladizo_escudo_blanco_derriba_y_termina_turno() {
    let map = ice_map("Ice_room_2x3");
    let mut board = Board::new(map);
    board.update_visibility();
    let hero = hero_id(&board);

    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![DiceFace::WhiteShield]);
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(
        events
            .iter()
            .any(|e| e.text().contains("Hielo Resbaladizo"))
    );
    assert!(board.entity(hero).unwrap().ice_fallen);
    assert_eq!(board.position_of(hero), Some(Position::new(2, 1)));
    assert!(turn.turn_over);
    assert_eq!(turn.movement_remaining, 0);
    // Caído: no puede defenderse hasta su siguiente turno.
    assert_eq!(board.entity(hero).unwrap().defense_dice(), 0);
    board.entity_mut(hero).unwrap().start_turn_effects();
    assert!(!board.entity(hero).unwrap().ice_fallen);
    assert!(board.entity(hero).unwrap().defense_dice() > 0);
}

#[test]
fn hielo_resbaladizo_otro_resultado_permite_seguir_y_raquetas_lo_anulan() {
    for face in [DiceFace::Skull, DiceFace::BlackShield] {
        let map = ice_map("Ice_room_2_2x3");
        let mut board = Board::new(map);
        board.update_visibility();
        let hero = hero_id(&board);
        let mut turn = turn_with(4);
        let mut dice = ScriptedDice::new(vec![face]);
        board.move_step(hero, Direction::East, &mut turn, &mut dice);
        assert!(!board.entity(hero).unwrap().ice_fallen);
        assert!(!turn.turn_over);
        assert_eq!(turn.movement_remaining, 3);
    }

    // Las Raquetas de Nieve anulan el Hielo Resbaladizo.
    let map = ice_map("Ice_room_1x2");
    let mut board = Board::new(map);
    board.update_visibility();
    let hero = hero_id(&board);
    board
        .entity_mut(hero)
        .unwrap()
        .artifacts
        .push("raquetas_nieve".to_string());
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![DiceFace::WhiteShield]);
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(
        !events
            .iter()
            .any(|e| e.text().contains("Hielo Resbaladizo"))
    );
    assert!(!board.entity(hero).unwrap().ice_fallen);
    assert_eq!(turn.movement_remaining, 3);
}

#[test]
fn rio_helado_cuesta_dos_casillas_y_escudo_blanco_hiela() {
    let map = ice_map("Flooded_corridor_1x5");
    let mut board = Board::new(map);
    board.update_visibility();
    let hero = hero_id(&board);
    let body_before = board.entity(hero).unwrap().vitality.body;

    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![DiceFace::WhiteShield]);
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(events.iter().any(|e| e.text().contains("Río Helado")));
    assert_eq!(
        turn.movement_remaining, 2,
        "la casilla cuesta 2 de movimiento"
    );
    assert_eq!(board.entity(hero).unwrap().vitality.body, body_before - 1);

    // Sin 2 casillas disponibles no se puede entrar.
    let mut turn = turn_with(1);
    let mut dice = ScriptedDice::new(vec![DiceFace::BlackShield]);
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(events.iter().any(|e| matches!(e, Event::Blocked { .. })));
    assert_eq!(board.position_of(hero), Some(Position::new(2, 1)));

    // El Anillo de Calidez evita el daño del frío.
    let map_ref = ice_map("Flooded_corridor_1x5");
    let mut board = Board::new(map_ref);
    board.update_visibility();
    let hero = hero_id(&board);
    board
        .entity_mut(hero)
        .unwrap()
        .artifacts
        .push("anillo_calidez".to_string());
    let body_before = board.entity(hero).unwrap().vitality.body;
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![DiceFace::WhiteShield]);
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert_eq!(board.entity(hero).unwrap().vitality.body, body_before);
}

#[test]
fn boveda_de_hielo_tira_al_entrar_y_al_empezar_turno() {
    let map = ice_map("Ice_vault");
    let mut board = Board::new(map);
    board.update_visibility();
    let hero = hero_id(&board);
    let body_before = board.entity(hero).unwrap().vitality.body;

    // Al entrar: calavera = 1 PC.
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull]);
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(events.iter().any(|e| e.text().contains("Bóveda de Hielo")));
    assert_eq!(board.entity(hero).unwrap().vitality.body, body_before - 1);
    assert_eq!(turn.movement_remaining, 3);

    // Al empezar turno dentro de la Bóveda: otra tirada.
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull]);
    let (events, ends) = board.start_hero_terrain(hero, &mut dice);
    assert!(events.iter().any(|e| e.text().contains("Bóveda de Hielo")));
    assert!(!ends);
    assert_eq!(board.entity(hero).unwrap().vitality.body, body_before - 2);

    // Con el Anillo de Calidez no sufre frío.
    let map_no = ice_map("Ice_vault");
    let mut board = Board::new(map_no);
    board.update_visibility();
    let hero = hero_id(&board);
    board
        .entity_mut(hero)
        .unwrap()
        .artifacts
        .push("anillo_calidez".to_string());
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull]);
    let (events, _) = board.start_hero_terrain(hero, &mut dice);
    assert!(events.is_empty());
}

#[test]
fn cornisa_de_hielo_dos_escudos_negros_desaparece_y_uno_devuelve() {
    // Dos escudos negros: cae al vacío y desaparece.
    let map = ice_map("Ice_ledge_room");
    let mut board = Board::new(map);
    board.update_visibility();
    let hero = hero_id(&board);
    let body_before = board.entity(hero).unwrap().vitality.body;
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![DiceFace::BlackShield, DiceFace::BlackShield]);
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(
        events
            .iter()
            .any(|e| e.text().contains("desaparece para siempre"))
    );
    assert_eq!(board.entity(hero).unwrap().vitality.body, 0);
    assert!(board.entity(hero).unwrap().trapped_forever);
    assert_eq!(turn.movement_remaining, 0);
    assert!(board.entity(hero).unwrap().vitality.body < body_before);

    // Un escudo negro y luego otro resultado: vuelve a la casilla anterior.
    let map = ice_map("Ice_ledge_room");
    let mut board = Board::new(map);
    board.update_visibility();
    let hero = hero_id(&board);
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![DiceFace::BlackShield, DiceFace::Skull]);
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert_eq!(board.position_of(hero), Some(Position::new(1, 1)));
    assert!(turn.turn_over);
    assert!(board.entity(hero).unwrap().is_alive());

    // Calavera o escudo blanco: sigue con normalidad.
    for face in [DiceFace::Skull, DiceFace::WhiteShield] {
        let map = ice_map("Ice_ledge_room");
        let mut board = Board::new(map);
        board.update_visibility();
        let hero = hero_id(&board);
        let mut turn = turn_with(4);
        let mut dice = ScriptedDice::new(vec![face]);
        board.move_step(hero, Direction::East, &mut turn, &mut dice);
        assert_eq!(board.position_of(hero), Some(Position::new(2, 1)));
        assert_eq!(turn.movement_remaining, 3);
    }
}

#[test]
fn niebla_viviente_escudo_negro_o_calavera_pierde_el_ataque() {
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #1111#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 1, Orc, Warrior, -\n\
         [ROOM_TILES]\n\
         1, Living_fog_room, x=1, y=1, w=4, h=1",
    )
    .unwrap();
    for face in [DiceFace::BlackShield, DiceFace::Skull] {
        let mut board = Board::new(map.clone());
        board.update_visibility();
        let hero = hero_id(&board);
        let enemy = enemy_id(&board);
        let body = board.entity(enemy).unwrap().vitality.body;
        let mut turn = turn_with(4);
        let mut dice = ScriptedDice::new(vec![face]);
        let events = board.attack_action(hero, enemy, Some(&mut turn), &mut dice);
        assert!(events.iter().any(|e| e.text().contains("Niebla Viviente")));
        assert_eq!(board.entity(enemy).unwrap().vitality.body, body);
        assert!(turn.action_taken);
    }

    // Escudo blanco: ataca al Monstruo real con normalidad.
    let mut board = Board::new(map);
    board.update_visibility();
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    let body = board.entity(enemy).unwrap().vitality.body;
    let mut turn = turn_with(4);
    let mut dice =
        ScriptedDice::new(vec![DiceFace::WhiteShield]).with_fallback_face(DiceFace::Skull);
    let events = board.attack_action(hero, enemy, Some(&mut turn), &mut dice);
    assert!(!events.iter().any(|e| e.text().contains("Niebla Viviente")));
    assert!(
        board.entity(enemy).unwrap().vitality.body < body
            || !board.entity(enemy).unwrap().is_alive()
    );
}

#[test]
fn sala_del_cetro_y_abismo_insondable() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1111P#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [ROOM_TILES]\n\
         1, Bottomless_chasm_room, x=2, y=1, w=4, h=1",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.update_visibility();
    let hero = hero_id(&board);
    let mut turn = turn_with(4);
    // El foso del Abismo Insondable no se puede saltar desde aquí; al caer,
    // el Héroe se pierde para siempre.
    board.entity_mut(hero).unwrap().position = Position::new(4, 1);
    let mut dice = ScriptedDice::new(vec![]);
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert_eq!(board.entity(hero).unwrap().vitality.body, 0);
    assert!(board.entity(hero).unwrap().trapped_forever);

    // Sala del Cetro: solo el Escudo Negro permite continuar.
    let map = ice_map("Scepter_room");
    let mut board = Board::new(map);
    board.update_visibility();
    let hero = hero_id(&board);
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![DiceFace::BlackShield]);
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert_eq!(board.position_of(hero), Some(Position::new(2, 1)));
    assert_eq!(turn.movement_remaining, 3);

    let map = ice_map("Scepter_room");
    let mut board = Board::new(map);
    board.update_visibility();
    let hero = hero_id(&board);
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull]);
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert_eq!(board.position_of(hero), Some(Position::new(2, 1)));
    assert_eq!(turn.movement_remaining, 0);
    assert!(turn.turn_over);
}

#[test]
fn puente_de_hielo_crea_fichas_permanentes_sobre_fosos_atacables() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1P11P#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Mage, dagger",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.update_visibility();
    let hero = hero_id(&board);
    board
        .entity_mut(hero)
        .unwrap()
        .scrolls
        .push("Puente de Hielo".to_string());
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![]);
    let events = board.cast_scroll(hero, 0, Some(hero), Some(&mut turn), &mut dice);
    assert!(
        events
            .iter()
            .any(|e| e.text().contains("Hielo Mágico") && e.text().contains("2 casilla")),
        "eventos: {:?}",
        events.iter().map(|e| e.text()).collect::<Vec<_>>()
    );
    assert!(board.is_ice_bridge(2, 1));
    assert!(board.is_ice_bridge(5, 1));
    // El foso sigue debajo hasta que se destruya la ficha de Hielo Mágico.
    assert!(matches!(
        board.map.tile_at(2, 1),
        Some(rolegame::map::Tile::Pit { .. })
    ));

    // Se puede cruzar el puente sin caer al foso.
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![]);
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert_eq!(board.position_of(hero), Some(Position::new(2, 1)));
    assert!(!board.entity(hero).unwrap().in_pit);
    // Se aparta a la casilla contigua para atacar la ficha de Hielo Mágico.
    board.move_step(hero, Direction::West, &mut turn, &mut dice);
    assert_eq!(board.position_of(hero), Some(Position::new(1, 1)));

    // Ataque al Hielo Mágico: 3 dados por ataque, se destruye con 5
    // Calaveras acumuladas (3 + 2).
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull, DiceFace::Skull, DiceFace::Skull]);
    board.attack_ice(hero, 2, 1, Some(&mut turn), &mut dice);
    assert_eq!(board.ice_cell_at(2, 1).unwrap().skulls, 3);
    assert!(turn.action_taken);
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![
        DiceFace::Skull,
        DiceFace::Skull,
        DiceFace::WhiteShield,
    ]);
    let events = board.attack_ice(hero, 2, 1, Some(&mut turn), &mut dice);
    assert!(events.iter().any(|e| e.text().contains("destruye")));
    assert!(board.ice_cell_at(2, 1).is_none());

    // Sin puente, el mismo paso cae al foso.
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(board.entity(hero).unwrap().in_pit);
}

#[test]
fn muro_de_hielo_bloquea_sin_tapar_vision_y_es_atacable() {
    use rolegame::game::terror;
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 3, 1, 1, ChaosSorcerer, Mage, -, -, terror=Muro de Hielo\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.update_visibility();
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    let _ = terror::by_name("Muro de Hielo").unwrap();
    let caster = board.entity(enemy).unwrap().id;
    let mut dice = ScriptedDice::new(vec![]);
    board.cast_terror(caster, 0, Some(hero), &mut dice);
    assert!(
        board.is_solid_ice(2, 1),
        "el Muro de Hielo ocupa la casilla adyacente"
    );
    // No impide la Línea de Visión.
    assert!(board.line_of_sight(Position::new(1, 1), Position::new(3, 1)));

    // Bloquea el movimiento del Héroe.
    let mut turn = turn_with(4);
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(events.iter().any(|e| matches!(e, Event::Blocked { .. })));
    assert_eq!(board.position_of(hero), Some(Position::new(1, 1)));

    // El Héroe puede atacarlo y destruirlo con 5 Calaveras acumuladas.
    let mut turn = turn_with(4);
    let mut attack_dice =
        ScriptedDice::new(vec![DiceFace::Skull, DiceFace::Skull, DiceFace::Skull]);
    board.attack_ice(hero, 2, 1, Some(&mut turn), &mut attack_dice);
    assert_eq!(board.ice_cell_at(2, 1).unwrap().skulls, 3);
    let mut turn = turn_with(4);
    let mut attack_dice =
        ScriptedDice::new(vec![DiceFace::Skull, DiceFace::Skull, DiceFace::Skull]);
    board.attack_ice(hero, 2, 1, Some(&mut turn), &mut attack_dice);
    assert!(board.ice_cell_at(2, 1).is_none());

    // Al morir el lanzador, un Muro de Hielo restante desaparece.
    let mut board = Board::new(
        Map::parse(
            "[TILES]\n\
             #####\n\
             #111#\n\
             #####\n\
             [ENTITIES]\n\
             Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
             Enemy, 3, 1, 1, ChaosSorcerer, Mage, -, -, terror=Muro de Hielo\n",
        )
        .unwrap(),
    );
    board.update_visibility();
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    let mut dice = ScriptedDice::new(vec![]);
    board.cast_terror(enemy, 0, Some(hero), &mut dice);
    assert!(board.is_solid_ice(2, 1));
    board.entity_mut(enemy).unwrap().vitality.body = 0;
    board.remove_dead(&mut dice);
    assert!(board.ice_cell_at(2, 1).is_none());
}

#[test]
fn tobogan_de_hielo_desliza_hasta_el_final_y_termina_el_turno() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [ROOM_TILES]\n\
         1, Ice_room_1x2, tipo=tobogan, giro=0, x=2, y=1, w=3, h=1",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.update_visibility();
    let hero = hero_id(&board);
    let body = board.entity(hero).unwrap().vitality.body;
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![DiceFace::WhiteShield]);
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert_eq!(board.position_of(hero), Some(Position::new(4, 1)));
    assert!(events.iter().any(|e| e.text().contains("Tobogán de Hielo")));
    assert!(turn.turn_over);
    assert_eq!(turn.movement_remaining, 0);
    assert_eq!(board.entity(hero).unwrap().vitality.body, body - 1);

    // No se puede entrar en dirección opuesta a la flecha (Oeste desde el este).
    board.entity_mut(hero).unwrap().position = Position::new(5, 1);
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![DiceFace::BlackShield]);
    let events = board.move_step(hero, Direction::West, &mut turn, &mut dice);
    assert!(events.iter().any(|e| matches!(e, Event::Blocked { .. })));
    assert_eq!(board.position_of(hero), Some(Position::new(5, 1)));

    // Un Monstruo no puede entrar en el Tobogán.
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 1, Orc, Warrior, -\n\
         [ROOM_TILES]\n\
         1, Ice_room_1x2, tipo=tobogan, giro=0, x=2, y=1, w=3, h=1",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.update_visibility();
    let enemy = enemy_id(&board);
    // El monstruo intenta acercarse al héroe (oeste) pero está en el tobogán;
    // al no poder entrar en ninguna casilla del tile, permanece en su sitio.
    board.entity_mut(enemy).unwrap().position = Position::new(3, 1);
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull]).with_fallback_face(DiceFace::Skull);
    board.act_enemy(enemy, &mut dice);
    assert!(board.position_of(enemy).is_some_and(|p| p.x >= 2));
}

#[test]
fn tipo_tobogan_se_parsea() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [ROOM_TILES]\n\
         1, Ice_room_1x2, tipo=tobogan, giro=90, x=2, y=1, w=2, h=1",
    )
    .unwrap();
    assert_eq!(
        map.room_tiles[0].kind,
        rolegame::map::RoomTileKind::IceSlide
    );
    assert_eq!(map.room_tiles[0].rotation, 90);
}
