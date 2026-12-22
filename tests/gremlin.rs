//! Reglas del Gremlin de Hielo: robo al atacar o al buscar tesoros, huida con
//! el botín y rendición del Gremlin enjaulado ofreciendo la Ballesta.

use rolegame::dice::{DiceFace, ScriptedDice};
use rolegame::entity::{EntityId, Position};
use rolegame::game::{Board, Event, TreasureDeck};
use rolegame::turn::HeroTurnState;

fn hero_id(board: &Board) -> EntityId {
    board.living_heroes()[0]
}

fn enemy_id(board: &Board) -> EntityId {
    board.living_enemies()[0]
}

fn turn_with() -> HeroTurnState {
    HeroTurnState {
        movement_total: 4,
        movement_remaining: 4,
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
fn gremlin_roba_un_objeto_al_atacar_aunque_no_cause_dano_y_huye() {
    let map = rolegame::map::Map::parse(
        "[TILES]\n\
         #######\n\
         #1111##\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 1, Goblin, Minion, -, -, ataque=2, defensa=3, cuerpo=3, mente=3, mov=10, nombre=Gremlin de Hielo\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let gremlin = enemy_id(&board);
    board
        .entity_mut(hero)
        .unwrap()
        .potions
        .push(rolegame::entity::shared::potion::healing_potion());
    // Ataque sin impactos; luego el Héroe saca Calavera al proteger la mochila
    // y el Gremlin roba la primera opción (la poción).
    let mut dice = ScriptedDice::new(vec![
        DiceFace::WhiteShield,
        DiceFace::WhiteShield,
        DiceFace::Skull,
    ])
    .with_d6([1]);
    let events = board.attack_action(gremlin, hero, None, &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::AttackResolved { attack_hits: 0, .. })),
        "{:?}",
        events.iter().map(Event::text).collect::<Vec<_>>()
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Info(t) if t.contains("roba") && t.contains("huye"))),
        "{:?}",
        events.iter().map(Event::text).collect::<Vec<_>>()
    );
    assert!(
        board.entity(gremlin).is_none(),
        "el Gremlin huye del tablero"
    );
    assert!(board.entity(hero).unwrap().potions.is_empty());
    assert!(board.entity(hero).unwrap().is_alive());
}

#[test]
fn gremlin_enjaulado_se_rinde_y_entrega_ballesta() {
    let map = rolegame::map::Map::parse(
        "[TILES]\n\
         #######\n\
         #1111##\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 1, Gremlin, Minion, -, -, inerte=1\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let gremlin = enemy_id(&board);
    let mut turn = turn_with();
    let mut dice = ScriptedDice::new(vec![]);
    let events = board.attack_action(hero, gremlin, Some(&mut turn), &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Info(t) if t.contains("Ballesta") && t.contains("rinde"))),
        "{:?}",
        events.iter().map(Event::text).collect::<Vec<_>>()
    );
    assert!(board.entity(gremlin).is_none());
    assert!(
        board
            .entity(hero)
            .unwrap()
            .weapons
            .iter()
            .any(|w| w.name == "Ballesta"),
        "el Héroe recibe la Ballesta"
    );
    assert!(!turn.can_take_action(), "el ataque libera la acción");
}

#[test]
fn gremlin_roba_al_buscar_tesoros_en_su_sala() {
    let map = rolegame::map::Map::parse(
        "[TILES]\n\
         #######\n\
         #1111##\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 3, 1, 1, Gremlin, Minion, -\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let gremlin = enemy_id(&board);
    board
        .entity_mut(hero)
        .unwrap()
        .potions
        .push(rolegame::entity::shared::potion::healing_potion());
    let mut turn = turn_with();
    let mut dice = ScriptedDice::new(vec![]).with_d6([1, 1]);
    let mut deck = TreasureDeck::full();
    let events = board.search_treasure(hero, &mut turn, &mut dice, &mut deck);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Info(t) if t.contains("roba") && t.contains("huye"))),
        "{:?}",
        events.iter().map(Event::text).collect::<Vec<_>>()
    );
    assert!(board.entity(gremlin).is_none());
    assert!(board.entity(hero).unwrap().potions.is_empty());
    assert_eq!(board.entity(hero).unwrap().position, Position::new(1, 1));
}
