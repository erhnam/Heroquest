//! Reglas de turno del Héroe: dos acciones combinables (movimiento, acción
//! principal y búsqueda), poción gratuita en cualquier momento y pergamino
//! como acción.

use rolegame::dice::{DiceFace, ScriptedDice};
use rolegame::entity::shared::potion;
use rolegame::game::{Action, Board, Direction, Event, GameState, TreasureCard, TreasureDeck};
use rolegame::map::Map;
use rolegame::turn::HeroTurnState;

fn two_rooms_map() -> Map {
    Map::parse(
        "[TILES]\n\
         #########\n\
         #1111222#\n\
         #########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 3, 1, 1, Goblin, Minion, -\n\
         Enemy, 7, 1, 2, Orc, Warrior, -",
    )
    .unwrap()
}

fn base_turn() -> HeroTurnState {
    HeroTurnState {
        movement_total: 6,
        movement_remaining: 6,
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

#[test]
fn atacar_y_buscar_en_la_misma_habitacion_despejada() {
    let mut state = GameState::with_dice(
        two_rooms_map(),
        Box::new(ScriptedDice::new(vec![DiceFace::Skull]).with_fallback_face(DiceFace::Skull)),
    );
    state.set_defer_enemy_phase(true);
    state.deck = TreasureDeck::with_cards(vec![TreasureCard::Gold {
        amount: 25,
        label: "Bolsa".into(),
        card_id: None,
    }]);
    let hero = state.current_hero_id().unwrap();
    let goblin = state.board.living_enemies()[0];
    // Mover al héroe junto al goblin sin gastar la acción principal.
    state.board.entity_mut(hero).unwrap().position = rolegame::entity::Position::new(2, 1);

    let events = state.apply(Action::Attack(goblin));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::AttackResolved { killed: true, .. }))
    );
    assert!(state.turn.primary_taken);
    assert!(
        state.turn.can_take_search_action(),
        "tras atacar queda la búsqueda disponible"
    );

    let events = state.apply(Action::SearchTreasure);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::TreasureCardShown { .. }))
    );
    assert!(state.turn.search_taken);
    assert!(state.turn.turn_over, "las dos acciones están gastadas");
    assert!(state.pending_treasure.is_some());
    assert_eq!(
        state.phase,
        rolegame::game::Phase::HeroTurn,
        "la carta debe validarse antes de pasar a Zargon"
    );

    let events = state.apply(Action::ResolveCard);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::GoldFound { amount: 25, .. }))
    );
    assert!(
        state.has_pending_enemy_phase(),
        "al confirmar la carta termina el turno"
    );
}

#[test]
fn tras_mover_y_atacar_no_cabe_una_tercera_accion() {
    let mut state = GameState::with_dice(
        two_rooms_map(),
        Box::new(ScriptedDice::new(vec![DiceFace::Skull])),
    );
    state.set_defer_enemy_phase(true);
    let hero = state.current_hero_id().unwrap();
    state.apply(Action::Step(Direction::East));
    assert_eq!(
        state.board.entity(hero).unwrap().position,
        rolegame::entity::Position::new(2, 1)
    );

    let goblin = state.board.living_enemies()[0];
    state.apply(Action::Attack(goblin));
    assert!(state.turn.moved && state.turn.primary_taken);
    assert!(state.turn.turn_over);
    assert!(!state.turn.can_take_search_action());
    let events = state.apply(Action::SearchTreasure);
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::SearchResult(_) | Event::TreasureCardShown { .. })),
        "mover + atacar ya consume las dos acciones: {events:?}"
    );
}

#[test]
fn buscar_y_luego_mover_sigue_disponible() {
    let map = Map::parse(
        "[TILES]\n\
         ##########\n\
         #1111#222#\n\
         ##########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 8, 1, 2, Orc, Warrior, -",
    )
    .unwrap();
    let mut state = GameState::with_dice(
        map,
        Box::new(ScriptedDice::new(vec![DiceFace::Skull]).with_fallback_face(DiceFace::Skull)),
    );
    state.set_defer_enemy_phase(true);
    state.deck = TreasureDeck::with_cards(Vec::new());
    let hero = state.current_hero_id().unwrap();
    state.apply(Action::TakeEight);

    let events = state.apply(Action::SearchTreasure);
    assert!(events.iter().any(|e| matches!(e, Event::SearchResult(_))));
    assert!(state.turn.search_taken);
    assert!(!state.turn.turn_over);
    assert!(state.turn.can_move());

    state.apply(Action::Step(Direction::East));
    assert_eq!(
        state.board.entity(hero).unwrap().position,
        rolegame::entity::Position::new(2, 1),
        "buscar primero no impide moverse después"
    );
    assert!(!state.turn.turn_over, "aún le quedan pasos de movimiento");
}

#[test]
fn pocion_tras_mover_y_atacar_y_cierra_el_turno() {
    let mut state = GameState::with_dice(
        two_rooms_map(),
        Box::new(ScriptedDice::new(vec![DiceFace::Skull]).with_fallback_d6(4)),
    );
    state.set_defer_enemy_phase(true);
    let hero = state.current_hero_id().unwrap();
    state
        .board
        .entity_mut(hero)
        .unwrap()
        .potions
        .push(potion::healing_potion());
    state.board.entity_mut(hero).unwrap().take_damage(2);
    let enemy = state.board.living_enemies()[0];

    state.apply(Action::Step(Direction::East));
    state.apply(Action::Attack(enemy));
    assert!(state.turn.turn_over);
    assert_eq!(
        state.current_hero_id(),
        Some(hero),
        "con poción disponible el turno se mantiene abierto para beberla"
    );

    let events = state.apply(Action::DrinkPotion { potion: 0 });
    let drunk = events
        .iter()
        .find_map(|e| match e {
            Event::PotionDrunk {
                name,
                potion,
                text,
                roll,
                ..
            } => Some((name, potion, text, roll)),
            _ => None,
        })
        .expect("debe registrarse la poción bebida");
    assert_eq!(*drunk.3, Some(4), "la Poción Curativa tira 1 Dado Rojo");
    assert!(drunk.2.contains("dado rojo: 4"), "{}", drunk.2);
    assert!(
        drunk.0.contains("Poción curativa") || drunk.1.contains("Poción curativa"),
        "nombre de poción: {} / {}",
        drunk.0,
        drunk.1
    );
    assert_eq!(state.board.entity(hero).unwrap().vitality.body, 8);
    assert!(
        state.has_pending_enemy_phase(),
        "al beber la última poción se cierra el turno"
    );
}

#[test]
fn pocion_gratis_aunque_el_turno_ya_este_cerrado_en_el_estado() {
    let mut board = Board::new(two_rooms_map());
    let hero = board.living_heroes()[0];
    board.entity_mut(hero).unwrap().take_damage(2);
    board
        .entity_mut(hero)
        .unwrap()
        .potions
        .push(potion::healing_potion());
    let mut turn = base_turn();
    turn.turn_over = true;
    turn.moved = true;
    turn.action_taken = true;
    turn.primary_taken = true;
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull]).with_fallback_d6(4);
    let events = board.drink_potion(hero, 0, &mut turn, &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::PotionDrunk { .. }))
    );
    assert_eq!(board.entity(hero).unwrap().vitality.body, 8);
}

#[test]
fn pergamino_cuenta_como_accion() {
    let map = Map::parse(
        "[TILES]\n\
         ##########\n\
         #1111#222#\n\
         ##########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 8, 1, 2, Orc, Warrior, -",
    )
    .unwrap();
    let mut state = GameState::with_dice(
        map,
        Box::new(ScriptedDice::new(vec![DiceFace::Skull]).with_fallback_face(DiceFace::Skull)),
    );
    state.set_defer_enemy_phase(true);
    let hero = state.current_hero_id().unwrap();
    state
        .board
        .entity_mut(hero)
        .unwrap()
        .scrolls
        .push("Agua Milagrosa".into());
    state.board.entity_mut(hero).unwrap().take_damage(2);

    state.apply(Action::CastScroll {
        scroll: 0,
        target: Some(hero),
    });
    state.apply(Action::ResolveCard);
    assert!(state.turn.primary_taken);
    assert!(state.turn.action_taken);
    assert!(
        !state.turn.can_take_action(),
        "el pergamino gasta la acción principal"
    );

    // Pergamino primero + movimiento agota las dos acciones y pasa a Zargon.
    state.turn.pending_move = None;
    state.turn.movement_total = 1;
    state.turn.movement_remaining = 1;
    state.apply(Action::Step(Direction::East));
    assert_eq!(
        state.board.entity(hero).unwrap().position,
        rolegame::entity::Position::new(2, 1)
    );
    assert!(state.turn.turn_over);
    assert!(state.has_pending_enemy_phase());
}

#[test]
fn mover_y_luego_pergamino_cierra_el_turno() {
    let map = Map::parse(
        "[TILES]\n\
         ##########\n\
         #1111#222#\n\
         ##########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 8, 1, 2, Orc, Warrior, -",
    )
    .unwrap();
    let mut state = GameState::with_dice(
        map,
        Box::new(ScriptedDice::new(vec![DiceFace::Skull]).with_fallback_face(DiceFace::Skull)),
    );
    state.set_defer_enemy_phase(true);
    let hero = state.current_hero_id().unwrap();
    state
        .board
        .entity_mut(hero)
        .unwrap()
        .scrolls
        .push("Agua Milagrosa".into());
    state.apply(Action::Step(Direction::East));
    state.apply(Action::CastScroll {
        scroll: 0,
        target: Some(hero),
    });
    state.apply(Action::ResolveCard);
    assert!(state.turn.turn_over);
    assert!(state.has_pending_enemy_phase());
}
