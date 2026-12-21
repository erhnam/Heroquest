//! El turno de Zargon se resuelve monstruo a monstruo en la UI: movimiento y
//! ataque del primero antes de empezar con el siguiente.

use rolegame::dice::{DiceFace, ScriptedDice};
use rolegame::entity::{EntityId, EntityType};
use rolegame::game::{Action, Event, GameState};
use rolegame::map::Map;

fn hero_id(state: &GameState) -> EntityId {
    state
        .board
        .entities
        .iter()
        .find(|e| e.entity_type == EntityType::Hero)
        .unwrap()
        .id
}

fn attack_events(events: &[Event]) -> usize {
    events
        .iter()
        .filter(|e| matches!(e, Event::AttackResolved { .. }))
        .count()
}

#[test]
fn zargon_resuelve_un_enemigo_por_lote_con_defer() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 3, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 1, Orc, Warrior, -, -, ataque=1\n\
         Enemy, 4, 1, 1, Orc, Warrior, -, -, ataque=1\n\
         Enemy, 3, 2, 1, Orc, Warrior, -, -, ataque=1\n",
    )
    .unwrap();
    let dice = ScriptedDice::new(vec![])
        .with_fallback_face(DiceFace::Skull)
        .with_fallback_d6(3);
    let mut state = GameState::with_dice(map, Box::new(dice));
    state.set_defer_enemy_phase(true);
    let hero = hero_id(&state);
    let body_before = state.board.entity(hero).unwrap().vitality.body;
    state.apply(Action::EndTurn);
    assert!(state.has_pending_enemy_phase());

    // Primer lote: solo actúa un monstruo (un ataque).
    let first = state.run_pending_enemy_phase();
    assert_eq!(
        attack_events(&first),
        1,
        "solo debe atacar el primer monstruo"
    );
    assert!(state.has_pending_enemy_phase());
    let body_after_first = state.board.entity(hero).unwrap().vitality.body;
    assert!(body_after_first < body_before);

    // Segundo lote: el siguiente monstruo, no todos a la vez.
    let second = state.run_pending_enemy_phase();
    assert_eq!(
        attack_events(&second),
        1,
        "después ataca el segundo monstruo"
    );
    assert!(state.board.entity(hero).unwrap().vitality.body < body_after_first);

    // Tercer lote: el tercero.
    let third = state.run_pending_enemy_phase();
    assert_eq!(attack_events(&third), 1, "y luego el tercero");

    // Lote de cierre del turno de Zargon; después vuelve el turno del Héroe.
    let closing = state.run_pending_enemy_phase();
    assert_eq!(attack_events(&closing), 0);
    assert!(!state.has_pending_enemy_phase());
    assert_eq!(state.phase, rolegame::game::Phase::HeroTurn);
}
