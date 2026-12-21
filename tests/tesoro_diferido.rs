//! La carta de tesoro se muestra antes de aplicar su efecto; la UI confirma
//! con `ResolveCard` (Vale).

use rolegame::dice::{DiceFace, ScriptedDice};
use rolegame::entity::{EntityId, EntityType};
use rolegame::game::{Action, Event, GameState, TreasureCard, TreasureDeck};
use rolegame::map::Map;

fn map_with(wandering: Option<&str>) -> Map {
    let wander = wandering
        .map(|r| format!("Wandering, {r}\n"))
        .unwrap_or_default();
    Map::parse(&format!(
        "[TILES]\n\
         #######\n\
         #11222#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 4, 1, 2, Goblin, Minion, -\n\
         {wander}"
    ))
    .unwrap()
}

fn hero_id(state: &GameState) -> EntityId {
    state
        .board
        .entities
        .iter()
        .find(|e| e.entity_type == EntityType::Hero)
        .unwrap()
        .id
}

fn state_with(card: TreasureCard, wandering: Option<&str>) -> GameState {
    let dice = ScriptedDice::new(vec![DiceFace::Skull]).with_fallback_face(DiceFace::Skull);
    let mut state = GameState::with_dice(map_with(wandering), Box::new(dice));
    state.deck = TreasureDeck::with_cards(vec![card]);
    state.apply(Action::TakeEight);
    state
}

#[test]
fn oro_se_suma_solo_al_confirmar_la_carta() {
    let mut state = state_with(
        TreasureCard::Gold {
            amount: 25,
            label: "Bolsa".into(),
            card_id: None,
        },
        None,
    );
    let hero = hero_id(&state);
    let events = state.apply(Action::SearchTreasure);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::TreasureCardShown { .. }))
    );
    assert!(state.pending_treasure.is_some());
    assert_eq!(
        state.board.entity(hero).unwrap().gold,
        0,
        "aún no se aplica"
    );
    assert!(state.turn.action_taken);

    // Otra acción queda bloqueada mientras la carta espera confirmación.
    let blocked = state.apply(Action::EndTurn);
    assert!(blocked.iter().any(|e| e.text().contains("Pulsa Vale")));
    assert!(state.pending_treasure.is_some());

    let events = state.apply(Action::ResolveCard);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::GoldFound { amount: 25, .. }))
    );
    assert_eq!(state.board.entity(hero).unwrap().gold, 25);
    assert!(state.pending_treasure.is_none());
}

#[test]
fn peligro_hace_dano_solo_al_confirmar_y_vuelve_al_mazo() {
    let mut state = state_with(
        TreasureCard::Hazard {
            name: "Flecha oculta".into(),
            description: "1 PC".into(),
            damage: 1,
            card_id: None,
        },
        None,
    );
    let hero = hero_id(&state);
    let body = state.board.entity(hero).unwrap().vitality.body;
    let events = state.apply(Action::SearchTreasure);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::TreasureCardShown { .. }))
    );
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::HazardDrawn { .. }))
    );
    assert_eq!(state.board.entity(hero).unwrap().vitality.body, body);

    let events = state.apply(Action::ResolveCard);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::HazardDrawn { damage: 1, .. }))
    );
    // El peligro termina el turno: la fase de Zargon puede seguir atacando.
    assert!(state.board.entity(hero).unwrap().vitality.body < body);
    assert_eq!(state.deck.remaining(), 1);
}

#[test]
fn monstruo_errante_aparece_y_ataca_solo_al_confirmar() {
    let mut state = state_with(TreasureCard::WanderingMonster, Some("Orc"));
    let hero = hero_id(&state);
    let body = state.board.entity(hero).unwrap().vitality.body;
    let enemies_before = state.board.living_enemies().len();
    let events = state.apply(Action::SearchTreasure);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::TreasureCardShown { .. }))
    );
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::WanderingMonster { .. }))
    );
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::AttackResolved { .. }))
    );
    assert_eq!(state.board.living_enemies().len(), enemies_before);
    assert_eq!(state.board.entity(hero).unwrap().vitality.body, body);

    let events = state.apply(Action::ResolveCard);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::WanderingMonster { .. }))
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::AttackResolved { .. }))
    );
    assert_eq!(state.board.living_enemies().len(), enemies_before + 1);
    assert!(state.board.entity(hero).unwrap().vitality.body < body);
    assert_eq!(state.deck.remaining(), 1, "el errante vuelve al mazo");
}

#[test]
fn carta_pendiente_se_conserva_en_guardado() {
    let mut state = state_with(
        TreasureCard::Potion(rolegame::entity::shared::potion::healing_potion()),
        None,
    );
    state.apply(Action::SearchTreasure);
    assert!(state.pending_treasure.is_some());
    let data = state.snapshot().unwrap();
    let restored = GameState::from_save_data(data).unwrap();
    assert!(restored.pending_treasure.is_some());
    assert!(
        restored
            .board
            .entities
            .iter()
            .filter(|e| e.is_hero())
            .all(|e| e.potions.is_empty())
    );
}

#[test]
fn tesoro_tras_moverse_no_cierra_el_turno_antes_de_confirmar() {
    use rolegame::game::Direction;
    let mut state = state_with(
        TreasureCard::Gold {
            amount: 25,
            label: "Joyas".into(),
            card_id: None,
        },
        None,
    );
    state.set_defer_enemy_phase(true);
    let hero = hero_id(&state);
    let start = state.board.entity(hero).unwrap().position;
    state.apply(Action::Step(Direction::East));
    let moved = state.board.entity(hero).unwrap().position;
    assert_ne!(
        (moved.x, moved.y),
        (start.x, start.y),
        "el Héroe se mueve antes de buscar"
    );
    let events = state.apply(Action::SearchTreasure);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::TreasureCardShown { .. }))
    );
    assert!(state.pending_treasure.is_some());
    assert_eq!(state.phase, rolegame::game::Phase::HeroTurn);
    assert!(
        !state.has_pending_enemy_phase(),
        "no debe abrirse la fase de Zargon con la carta sin confirmar"
    );
    let events = state.apply(Action::ResolveCard);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::GoldFound { amount: 25, .. }))
    );
    assert!(state.pending_treasure.is_none());
    assert_eq!(state.board.entity(hero).unwrap().gold, 25);
    // Ahora sí termina su turno y pasa a Zargon (aplazado en la UI).
    assert!(
        state.has_pending_enemy_phase(),
        "tras confirmar se cierra el turno"
    );
}
