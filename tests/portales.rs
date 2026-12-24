//! Portales A → B de un solo sentido: al pisar A se sale por B y pisar B no
//! devuelve a A salvo que exista otro enlace con B como origen.

use rolegame::dice::ScriptedDice;
use rolegame::entity::{EntityId, EntityType, Position};
use rolegame::game::{Board, Direction, Event};
use rolegame::map::Map;
use rolegame::turn::HeroTurnState;

fn turn_with(movement: u8) -> HeroTurnState {
    HeroTurnState {
        movement_total: movement,
        movement_remaining: movement,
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

fn hero_id(board: &Board) -> EntityId {
    board
        .entities
        .iter()
        .find(|e| e.entity_type == EntityType::Hero)
        .unwrap()
        .id
}

fn portal_map(ax: i32, ay: i32, bx: i32, by: i32) -> Map {
    Map::parse(&format!(
        "[TILES]\n\
         #########\n\
         #1111111#\n\
         #1111111#\n\
         #########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [PORTAL]\n\
         {ax}, {ay}, {bx}, {by}"
    ))
    .unwrap()
}

#[test]
fn portal_a_lleva_a_b_en_un_solo_sentido() {
    let map = portal_map(2, 1, 4, 1);
    assert_eq!(map.portal_destination(2, 1), Some((4, 1)));
    assert_eq!(map.portal_destination(4, 1), None);
    let mut board = Board::new(map);
    board.debug_reveal_all();
    let hero = hero_id(&board);
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![]);
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert_eq!(board.position_of(hero), Some(Position::new(4, 1)));
    assert!(events.iter().any(|e| matches!(
        e,
        Event::Teleported {
            from,
            to,
            ..
        } if *from == Position::new(2, 1) && *to == Position::new(4, 1)
    )));

    // Desde B se puede seguir moviendo sin volver a A.
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert_eq!(board.position_of(hero), Some(Position::new(5, 1)));
    assert!(!events.iter().any(|e| matches!(e, Event::Teleported { .. })));
}

#[test]
fn pisar_b_no_teletransporta() {
    // B está en (3,1): al entrar en B desde (2,1) no ocurre nada.
    let map = portal_map(1, 2, 3, 1);
    let mut board = Board::new(map);
    board.debug_reveal_all();
    let hero = hero_id(&board);
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![]);
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert_eq!(board.position_of(hero), Some(Position::new(2, 1)));
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert_eq!(board.position_of(hero), Some(Position::new(3, 1)));
    assert!(!events.iter().any(|e| matches!(e, Event::Teleported { .. })));
}
