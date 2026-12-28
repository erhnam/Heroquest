//! Reglas de aliados animales: reclutamiento gratuito antes de la misión,
//! un animal por Héroe, control tras el turno del Héroe, sin equipo y
//! continuación si el Héroe dueño cae.

use rolegame::dice::{DiceFace, ScriptedDice};
use rolegame::entity::shared::potion;
use rolegame::entity::{EntityId, EntityType};
use rolegame::game::event::InventorySlot;
use rolegame::game::{Board, GameState};
use rolegame::map::Map;
use rolegame::turn::HeroTurnState;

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

fn heroes_of(board: &Board) -> Vec<EntityId> {
    board.living_heroes()
}

fn animal_allies(board: &Board) -> Vec<&rolegame::entity::Entity> {
    board
        .entities
        .iter()
        .filter(|e| e.is_animal_ally() && e.is_alive())
        .collect()
}

#[test]
fn recluta_lobo_gratis_con_stats_oficiales_y_ataque_diagonal() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 3, 2, 1, Orc, Warrior, -\n",
    )
    .unwrap();
    let mut state = GameState::with_dice(map, Box::new(ScriptedDice::new(vec![])));
    let hero = heroes_of(&state.board)[0];
    let events = state.recruit_animal_ally(hero, "lobo", Some("Trotanieves"));
    assert!(events.iter().any(|e| e.text().contains("Trotanieves")));
    let allies = animal_allies(&state.board);
    assert_eq!(allies.len(), 1);
    let wolf = allies[0];
    assert_eq!(wolf.identity.name, "Trotanieves");
    assert_eq!(wolf.entity_type, EntityType::Ally);
    assert_eq!(wolf.owned_by, Some(hero));
    assert_eq!(wolf.fixed_movement, 10);
    assert_eq!(
        (
            wolf.combat.attack,
            wolf.combat.defense,
            wolf.vitality.body,
            wolf.vitality.mind
        ),
        (3, 2, 5, 1)
    );
    assert!(wolf.abilities.can_attack_diagonal);
    // Ataca en diagonal a un enemigo adyacente en diagonal.
    let enemy = state.board.living_enemies()[0];
    assert!(state.board.can_attack(wolf.id, enemy));

    // Solo un aliado animal por Héroe.
    let again = state.recruit_animal_ally(hero, "lobo", None);
    assert!(again.iter().any(|e| e.text().contains("ya controla")));
    assert_eq!(animal_allies(&state.board).len(), 1);
}

#[test]
fn cuatro_heroes_no_pueden_reclutar_aliado_animal() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Hero, 2, 1, 1, Human, Dwarf, short_sword\n\
         Hero, 3, 1, 1, Human, Elf, short_sword\n\
         Hero, 4, 1, 1, Human, Mage, dagger\n",
    )
    .unwrap();
    let mut state = GameState::with_dice(map, Box::new(ScriptedDice::new(vec![])));
    let hero = heroes_of(&state.board)[0];
    let events = state.recruit_animal_ally(hero, "lobo", None);
    assert!(events.iter().any(|e| e.text().contains("cuatro Héroes")));
    assert!(animal_allies(&state.board).is_empty());
}

#[test]
fn dos_heroes_pueden_reclutar_cada_uno_su_aliado() {
    let map = Map::parse(
        "[TILES]\n\
         ########\n\
         #111111#\n\
         #111111#\n\
         ########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Hero, 2, 1, 1, Human, Dwarf, short_sword\n",
    )
    .unwrap();
    let mut state = GameState::with_dice(map, Box::new(ScriptedDice::new(vec![])));
    let heroes = heroes_of(&state.board);
    let a = state.recruit_animal_ally(heroes[0], "lobo", None);
    assert!(!a.is_empty());
    let b = state.recruit_animal_ally(heroes[1], "alegraiz", None);
    assert!(!b.is_empty());
    let allies = animal_allies(&state.board);
    assert_eq!(allies.len(), 2);
    assert_eq!(
        allies
            .iter()
            .filter(|e| e.owned_by == Some(heroes[0]))
            .count(),
        1
    );
    assert_eq!(
        allies
            .iter()
            .filter(|e| e.owned_by == Some(heroes[1]))
            .count(),
        1
    );
    let alegraiz = allies
        .iter()
        .find(|e| e.name() == "Alegraíz")
        .expect("Alegraíz");
    assert_eq!(alegraiz.combat.attack, 0);
    assert_eq!(alegraiz.combat.defense, 3);
    assert_eq!(alegraiz.vitality.body, 2);
}

#[test]
fn aliado_no_recibe_equipo_y_continua_si_el_heroe_cae() {
    let map = Map::parse(
        "[TILES]\n\
         ########\n\
         #111111#\n\
         ########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Hero, 3, 1, 1, Human, Dwarf, short_sword\n\
         Enemy, 6, 1, 1, Orc, Warrior, -\n",
    )
    .unwrap();
    let mut state = GameState::with_dice(map, Box::new(ScriptedDice::new(vec![])));
    let heroes = heroes_of(&state.board);
    state.recruit_animal_ally(heroes[0], "lobo", None);
    let wolf = animal_allies(&state.board)[0].id;
    state
        .board
        .entity_mut(heroes[0])
        .unwrap()
        .potions
        .push(potion::healing_potion());
    // Un aliado no puede recibir objetos.
    assert!(
        state
            .board
            .transfer_check(heroes[0], wolf, InventorySlot::Potion(0))
            .is_err()
    );
    // Si cae el dueño, el lobo pasa a un Héroe vivo.
    state.board.entity_mut(heroes[0]).unwrap().vitality.body = 0;
    let events = state.board.adopt_orphan_animal_allies();
    assert!(!events.is_empty());
    assert_eq!(state.board.entity(wolf).unwrap().owned_by, Some(heroes[1]));
}

#[test]
fn heroe_administra_pocion_a_aliado_adyacente_lejos_de_monstruos() {
    let map = Map::parse(
        "[TILES]\n\
         #########\n\
         #1111111#\n\
         #########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 7, 1, 1, Orc, Warrior, -\n",
    )
    .unwrap();
    let mut state = GameState::with_dice(map, Box::new(ScriptedDice::new(vec![])));
    let hero = heroes_of(&state.board)[0];
    state.recruit_animal_ally(hero, "lobo", None);
    let wolf = animal_allies(&state.board)[0].id;
    state
        .board
        .entity_mut(hero)
        .unwrap()
        .potions
        .push(potion::healing_potion());
    state.board.entity_mut(wolf).unwrap().vitality.body = 2;
    let before = state.board.entity(wolf).unwrap().vitality.body;
    let mut turn = turn_with();
    let events = state.board.administer_potion_to_ally(
        hero,
        wolf,
        0,
        &mut turn,
        &mut ScriptedDice::new(vec![]),
    );
    assert!(
        events.iter().any(|e| e.text().contains("administra")),
        "{:?}",
        events.iter().map(|e| e.text()).collect::<Vec<_>>()
    );
    assert!(state.board.entity(hero).unwrap().potions.is_empty());
    assert!(state.board.entity(wolf).unwrap().vitality.body > before);
    assert!(turn.primary_taken);

    // No se puede administrar si alguno de los dos está junto a un Monstruo.
    let map = Map::parse(
        "[TILES]\n\
         #########\n\
         #1111111#\n\
         #########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 3, 1, 1, Orc, Warrior, -\n",
    )
    .unwrap();
    let mut state = GameState::with_dice(map, Box::new(ScriptedDice::new(vec![])));
    let hero = heroes_of(&state.board)[0];
    state.recruit_animal_ally(hero, "lobo", None);
    let wolf = animal_allies(&state.board)[0].id;
    state
        .board
        .entity_mut(hero)
        .unwrap()
        .potions
        .push(potion::healing_potion());
    let mut turn = turn_with();
    let events = state.board.administer_potion_to_ally(
        hero,
        wolf,
        0,
        &mut turn,
        &mut ScriptedDice::new(vec![]),
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, rolegame::game::Event::Blocked { .. })),
        "{:?}",
        events.iter().map(|e| e.text()).collect::<Vec<_>>()
    );
    assert_eq!(state.board.entity(hero).unwrap().potions.len(), 1);
    assert!(!turn.primary_taken);
}

#[test]
fn raptor_respeta_limite_de_un_aliado_animal_por_heroe() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = board.living_heroes()[0];
    board
        .entity_mut(hero)
        .unwrap()
        .artifacts
        .push("brazalete_raptor".into());
    let wolf = board.add_animal_ally(hero, "lobo", None).unwrap();
    assert!(!board.entities.is_empty());
    let mut turn = turn_with();
    let events = board.summon_raptor(hero, &mut turn);
    assert!(
        events
            .iter()
            .any(|e| e.matches_text("Solo puedes controlar un aliado animal")),
        "{:?}",
        events.iter().map(|e| e.text()).collect::<Vec<_>>()
    );
    assert!(board.entity(wolf).is_some());
    assert_eq!(
        board.entities.iter().filter(|e| e.is_animal_ally()).count(),
        1
    );
}

trait EventText {
    fn matches_text(&self, needle: &str) -> bool;
}

impl EventText for rolegame::game::Event {
    fn matches_text(&self, needle: &str) -> bool {
        self.text().contains(needle)
    }
}

#[test]
fn aliado_actua_tras_el_turno_del_heroe() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Ally, 2, 1, 1, Wolf, Ally, -, -, ataque=3, defensa=2, cuerpo=5, mente=1, mov=10, nombre=Lobo\n\
         Enemy, 4, 1, 1, Orc, Warrior, -\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = board.living_heroes()[0];
    let wolf = board
        .entities
        .iter()
        .find(|e| e.name() == "Lobo")
        .unwrap()
        .id;
    assert_eq!(board.entity(wolf).unwrap().owned_by, Some(hero));
    let before = board.position_of(wolf).unwrap();
    let mut dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull);
    let events = board.ally_followers_turn(hero, &mut dice);
    assert!(!events.is_empty());
    assert_ne!(board.position_of(wolf), Some(before));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, rolegame::game::Event::AttackResolved { .. })),
        "el lobo debe atacar tras moverse: {:?}",
        events.iter().map(|e| e.text()).collect::<Vec<_>>()
    );
}
