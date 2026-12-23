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

#[test]
fn imposicion_de_manos_cura_al_sacerdote_tras_validar_la_carta() {
    let mut state = GameState::single_mission_with_heroes(
        "maps/base/mision01.txt",
        &["WarriorPriest".to_string()],
    )
    .unwrap();
    let hero = hero_id(&state);
    state.choose_prayers(
        hero,
        &[
            "Imposición de manos".to_string(),
            "Furia de Sigmar".to_string(),
            "Luz purificadora".to_string(),
        ],
    );
    state.board.entity_mut(hero).unwrap().vitality.body = 1;

    let events = state.apply(Action::Cast {
        spell: 0,
        target: Some(hero),
    });
    assert!(events.iter().any(|e| matches!(e, Event::CardShown { .. })));
    assert_eq!(
        state.board.entity(hero).unwrap().vitality.body,
        1,
        "la curación se aplica al validar la carta"
    );
    let events = state.apply(Action::ResolveCard);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::SpellCast { text, .. } if text.contains("4 Puntos")))
    );
    assert_eq!(state.board.entity(hero).unwrap().vitality.body, 5);
}

#[test]
fn plegaria_bloqueada_por_accion_gastada_no_muestra_carta() {
    let mut state = GameState::single_mission_with_heroes(
        "maps/base/mision01.txt",
        &["WarriorPriest".to_string()],
    )
    .unwrap();
    let hero = hero_id(&state);
    state.choose_prayers(
        hero,
        &[
            "Imposición de manos".to_string(),
            "Furia de Sigmar".to_string(),
            "Luz purificadora".to_string(),
        ],
    );
    state.board.entity_mut(hero).unwrap().vitality.body = 1;
    state.turn.primary_taken = true;
    state.turn.action_taken = true;

    let events = state.apply(Action::Cast {
        spell: 0,
        target: Some(hero),
    });
    assert!(events.iter().any(
        |e| matches!(e, Event::Blocked { reason, .. } if reason.contains("Ya has realizado"))
    ));
    assert!(!events.iter().any(|e| matches!(e, Event::CardShown { .. })));
    assert!(state.pending_cast.is_none());
    assert!(!state.board.entity(hero).unwrap().spell_used[0]);
    assert_eq!(state.board.entity(hero).unwrap().vitality.body, 1);
}

#[test]
fn varita_magica_sigue_permitiendo_el_segundo_hechizo() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Mage, dagger\n\
         Enemy, 4, 1, 1, Orc, Warrior, -, -, cuerpo=6\n",
    )
    .unwrap();
    let dice = ScriptedDice::new(vec![])
        .with_fallback_face(DiceFace::WhiteShield)
        .with_fallback_d6(1);
    let mut state = GameState::with_dice(map, Box::new(dice));
    let hero = hero_id(&state);
    let enemy = enemy_id(&state);
    {
        let entity = state.board.entity_mut(hero).unwrap();
        entity.artifacts.push("varita_magica".to_string());
        entity.spells.push(spell::by_name("Bola de Fuego").unwrap());
        entity.spell_used.push(false);
        entity.spells.push(spell::by_name("Dormir").unwrap());
        entity.spell_used.push(false);
    }
    let events = state.apply(Action::Cast {
        spell: 0,
        target: Some(enemy),
    });
    assert!(events.iter().any(|e| matches!(e, Event::CardShown { .. })));
    state.apply(Action::ResolveCard);
    assert!(state.turn.action_taken);
    assert!(
        state.cast_block_reason().is_none(),
        "la Varita Mágica permite un segundo hechizo distinto"
    );
    let events = state.apply(Action::Cast {
        spell: 1,
        target: Some(enemy),
    });
    assert!(events.iter().any(|e| matches!(e, Event::CardShown { .. })));
}
