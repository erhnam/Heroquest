//! Botín de artefactos que llevan los monstruos (`artefacto=...`).

use rolegame::dice::ScriptedDice;
use rolegame::entity::{EntityId, EntityType, Position};
use rolegame::game::{Board, Event};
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

#[test]
fn el_artefacto_del_monstruo_cae_y_se_recoge() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 1, Orc, Warrior, -, -, cuerpo=1, artefacto=capa_mago\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.update_visibility();
    let hero = hero_id(&board);
    let enemy = board.entities.iter().find(|e| e.is_enemy()).unwrap().id;
    assert_eq!(
        board.entity(enemy).unwrap().loot_artifacts,
        vec!["capa_mago".to_string()]
    );

    // El golpe mortal deja la Capa de Mago en una pila de botín.
    let mut dice = ScriptedDice::new(vec![]);
    board.entity_mut(enemy).unwrap().vitality.body = 0;
    board.remove_dead(&mut dice);
    let pile = board
        .loot_at(2, 1)
        .expect("debe quedar botín en la casilla del monstruo");
    assert_eq!(pile.artifacts, vec!["capa_mago".to_string()]);
    assert_eq!(pile.describe(), "Capa de Mago");

    // El Héroe se mueve a la casilla y lo recoge gratis.
    board.entity_mut(hero).unwrap().position = Position::new(2, 1);
    let mut turn = turn_with(4);
    let events = board.pick_up(hero, &mut turn);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::ArtifactFound { .. }))
    );
    assert!(
        board
            .entity(hero)
            .unwrap()
            .artifacts
            .iter()
            .any(|a| a == "capa_mago")
    );
    assert!(board.loot_at(2, 1).is_none());
}
