//! Sanctasanctórum (La Maga del Espejo): solo entra un Héroe con la Esfera
//! Celestial y los Monstruos no pueden entrar.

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

fn map() -> Map {
    Map::parse(
        "[TILES]\n\
         ########\n\
         #11..22#\n\
         ########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Elf, short_sword\n\
         Enemy, 6, 1, 2, Goblin, Minion, -\n\
         [ROOM_TILES]\n\
         2, Mage_room, tipo=sanctasanctorum",
    )
    .unwrap()
}

#[test]
fn sanctum_exige_esfera_celestial_y_bloquea_monstruos() {
    let mut board = Board::new(map());
    board.update_visibility();
    let hero = hero_id(&board);
    // El héroe pasa por el pasillo (casillas 3,4) pero no puede entrar en la sala 2.
    let mut turn = turn_with(10);
    let mut dice = ScriptedDice::new(vec![]);
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert_eq!(board.position_of(hero), Some(Position::new(4, 1)));
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(events.iter().any(|e| matches!(e, Event::Blocked { .. })));
    assert_eq!(board.position_of(hero), Some(Position::new(4, 1)));

    // Con la Esfera Celestial sí puede entrar.
    board
        .entity_mut(hero)
        .unwrap()
        .artifacts
        .push("esfera_celestial".to_string());
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert_eq!(board.position_of(hero), Some(Position::new(5, 1)));

    // Un Monstruo desde el pasillo no puede cruzar al Sanctasanctórum.
    let enemy = enemy_id(&board);
    board.entity_mut(enemy).unwrap().position = Position::new(1, 1);
    board.entity_mut(enemy).unwrap().active = true;
    board.entity_mut(enemy).unwrap().fixed_movement = 8;
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull]).with_fallback_face(DiceFace::Skull);
    let _events = board.act_enemy(enemy, &mut dice);
    let pos = board.position_of(enemy).unwrap();
    assert_eq!(
        pos,
        Position::new(4, 1),
        "el monstruo se detiene ante el Sanctum"
    );
}

#[test]
fn tipo_sanctum_se_parsea_y_desconocido_falla() {
    let m = map();
    assert_eq!(m.room_tiles[0].kind, rolegame::map::RoomTileKind::Sanctum);
    let bad = Map::parse(
        "[TILES]\n\
         ####\n\
         #11#\n\
         [ROOM_TILES]\n\
         1, Mage_room, tipo=inventado",
    );
    assert!(bad.is_err());
}
