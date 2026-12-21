//! Hechizos de Héroe y de Terror: la carta se muestra antes de aplicar el
//! efecto o tirar dados; se resuelve al pulsar Vale (`ResolveCard`).

use rolegame::dice::{DiceFace, ScriptedDice};
use rolegame::entity::shared::spell;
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

fn enemy_id(state: &GameState) -> EntityId {
    state
        .board
        .entities
        .iter()
        .find(|e| e.entity_type == EntityType::Enemy)
        .unwrap()
        .id
}

#[test]
fn hechizo_de_heroe_muestra_la_carta_antes_de_tirar_dados() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11222#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 2, 1, 1, Human, Mage, dagger\n\
         Enemy, 4, 1, 2, Orc, Warrior, -, -, cuerpo=5, mente=2\n",
    )
    .unwrap();
    let dice = ScriptedDice::new(vec![])
        .with_fallback_face(DiceFace::WhiteShield)
        .with_fallback_d6(1);
    let mut state = GameState::with_dice(map, Box::new(dice));
    let hero = hero_id(&state);
    let enemy = enemy_id(&state);
    let spell_idx = {
        let entity = state.board.entity_mut(hero).unwrap();
        let sp = spell::by_name("Fuego de la Ira").unwrap();
        entity.spells = vec![sp];
        entity.spell_used = vec![false];
        0
    };
    let body_before = state.board.entity(enemy).unwrap().vitality.body;
    let events = state.apply(Action::Cast {
        spell: spell_idx,
        target: Some(enemy),
    });
    assert!(events.iter().any(|e| matches!(e, Event::CardShown { .. })));
    assert!(!events.iter().any(|e| matches!(e, Event::SpellCast { .. })));
    assert_eq!(
        state.board.entity(enemy).unwrap().vitality.body,
        body_before,
        "no se aplica el daño antes de validar la carta"
    );
    assert!(!state.board.entity(hero).unwrap().spell_used[spell_idx]);
    assert!(state.pending_card_info().is_some());

    let events = state.apply(Action::ResolveCard);
    assert!(events.iter().any(|e| matches!(e, Event::SpellCast { .. })));
    assert!(state.board.entity(enemy).unwrap().vitality.body < body_before);
    assert!(state.board.entity(hero).unwrap().spell_used[spell_idx]);
}

#[test]
fn hechizo_de_terror_del_monstruo_muestra_la_carta_antes_de_aplicarlo() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11222#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 2, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 4, 1, 2, ChaosSorcerer, Mage, -, -, terror=Bola en Llamas\n",
    )
    .unwrap();
    let dice = ScriptedDice::new(vec![])
        .with_fallback_face(DiceFace::Skull)
        .with_fallback_d6(1);
    let mut state = GameState::with_dice(map, Box::new(dice));
    state.set_defer_enemy_phase(true);
    let hero = hero_id(&state);
    let body_before = state.board.entity(hero).unwrap().vitality.body;
    state.apply(Action::EndTurn);
    assert!(state.has_pending_enemy_phase());
    let events = state.run_pending_enemy_phase();
    assert!(events.iter().any(|e| matches!(e, Event::CardShown { .. })));
    assert_eq!(
        state.board.entity(hero).unwrap().vitality.body,
        body_before,
        "el hechizo del monstruo no se aplica antes de validar la carta"
    );
    assert!(state.board.pending_enemy_spell.is_some());
    assert!(state.pending_card_info().is_some());

    let events = state.apply(Action::ResolveCard);
    assert!(events.iter().any(|e| matches!(e, Event::SpellCast { .. })));
    assert!(state.board.pending_enemy_spell.is_none());
    assert!(state.board.entity(hero).unwrap().vitality.body < body_before);
}
