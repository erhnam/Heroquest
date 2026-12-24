//! Tests del sistema declarativo de efectos de misión (sección [EFFECT]).

use rolegame::dice::{DiceFace, ScriptedDice};
use rolegame::entity::{EntityId, EntityType, Position};
use rolegame::game::{Action, Board, Direction, EffectContext, Event, GameState};
use rolegame::map::{EffectAction, EffectCondition, EffectTrigger, Map};

fn hero_id(board: &Board) -> EntityId {
    board
        .entities
        .iter()
        .find(|entity| entity.entity_type == EntityType::Hero)
        .unwrap()
        .id
}

fn enemy_id(board: &Board) -> EntityId {
    board
        .entities
        .iter()
        .find(|entity| entity.entity_type == EntityType::Enemy)
        .unwrap()
        .id
}

fn dice(faces: Vec<DiceFace>) -> ScriptedDice {
    ScriptedDice::new(faces)
        .with_fallback_face(DiceFace::Skull)
        .with_d6(vec![6, 6])
}

#[test]
fn parses_effect_section_with_triggers_conditions_and_actions() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11<22#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [DOORS]\n\
         3, 1, E\n\
         [EFFECT]\n\
         id = abrir_trono\n\
         trigger = buscar_tesoro\n\
         sala = 1\n\
         requiere = llave:Llave de Cobre\n\
         requiere = flag:trono_visible\n\
         accion = mensaje:El trono se abre con un chirrido.\n\
         accion = flag:trono_abierto\n\
         accion = llave:Llave de Cristal\n\
         accion = oro:25\n\
         accion = abrir:3,1,E\n\
         accion = spawn:Orc,5,1,2\n\
         accion = objetivo\n\
         id = recibir\n\
         trigger = entrar_sala\n\
         sala = 2\n\
         accion = mensaje:Habéis entrado en la sala 2.\n\
         accion = curar:2\n\
         repetir = si",
    )
    .unwrap();

    assert_eq!(map.effects.len(), 2);
    let first = &map.effects[0];
    assert_eq!(first.id, "abrir_trono");
    assert_eq!(first.trigger, EffectTrigger::SearchTreasure);
    assert_eq!(first.room, Some(1));
    assert_eq!(
        first.requires,
        vec![
            EffectCondition::HasKey("Llave de Cobre".into()),
            EffectCondition::HasFlag("trono_visible".into()),
        ]
    );
    assert!(matches!(first.actions[0], EffectAction::Message(_)));
    assert_eq!(
        first.actions[1],
        EffectAction::SetFlag("trono_abierto".into())
    );
    assert_eq!(
        first.actions[2],
        EffectAction::GiveKey("Llave de Cristal".into())
    );
    assert_eq!(first.actions[3], EffectAction::GiveGold(25));
    assert_eq!(
        first.actions[4],
        EffectAction::OpenDoor { x: 3, y: 1, dir: 0 }
    );
    assert!(matches!(first.actions[5], EffectAction::Spawn { .. }));
    assert_eq!(first.actions[6], EffectAction::MarkObjective);

    let second = &map.effects[1];
    assert_eq!(second.trigger, EffectTrigger::EnterRoom);
    assert!(second.repeat);
}

#[test]
fn rejects_unknown_effect_keys_and_actions() {
    let unknown_key = Map::parse(
        "[TILES]\n\
         ####\n\
         #11#\n\
         ####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [EFFECT]\n\
         id = malo\n\
         trigger = inicio\n\
         volar = si",
    )
    .err()
    .expect("debe fallar");
    assert!(
        unknown_key.contains("Clave de efecto desconocida"),
        "{unknown_key}"
    );

    let unknown_action = Map::parse(
        "[TILES]\n\
         ####\n\
         #11#\n\
         ####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [EFFECT]\n\
         id = malo\n\
         trigger = inicio\n\
         accion = teletransportar_lejos:2,2",
    )
    .err()
    .expect("debe fallar");
    assert!(
        unknown_action.contains("Acción de efecto desconocida"),
        "{unknown_action}"
    );

    let duplicate = Map::parse(
        "[TILES]\n\
         ####\n\
         #11#\n\
         ####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [EFFECT]\n\
         id = igual\n\
         trigger = inicio\n\
         accion = mensaje:Uno.\n\
         id = igual\n\
         trigger = inicio\n\
         accion = mensaje:Dos.",
    )
    .err()
    .expect("debe fallar");
    assert!(duplicate.contains("Efecto duplicado"), "{duplicate}");
}

#[test]
fn effect_waits_for_conditions_and_fires_only_once() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #11<#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [EFFECT]\n\
         id = cofre\n\
         trigger = buscar_tesoro\n\
         sala = 1\n\
         requiere = llave:Llave de Cobre\n\
         accion = mensaje:La cerradura cede.\n\
         accion = oro:40\n\
         accion = flag:cofre_abierto",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);

    let before = board.fire_effects(
        EffectTrigger::SearchTreasure,
        EffectContext {
            hero: Some(hero),
            room: Some(1),
            ..Default::default()
        },
    );
    assert!(before.is_empty(), "sin llave no debe dispararse");
    assert_eq!(board.entity(hero).unwrap().gold, 0);

    board
        .entity_mut(hero)
        .unwrap()
        .keys
        .push("Llave de Cobre".into());
    let events = board.fire_effects(
        EffectTrigger::SearchTreasure,
        EffectContext {
            hero: Some(hero),
            room: Some(1),
            ..Default::default()
        },
    );
    assert!(
        events
            .iter()
            .any(|event| event.text().contains("La cerradura cede")),
        "debe avisar del efecto"
    );
    assert!(board.has_pending_effect());
    assert_eq!(
        board.entity(hero).unwrap().gold,
        0,
        "el resto del efecto espera a cerrar el mensaje"
    );
    assert!(!board.has_effect_flag("cofre_abierto"));
    board.resume_pending_effect();
    assert_eq!(board.entity(hero).unwrap().gold, 40);
    assert!(board.has_effect_flag("cofre_abierto"));

    let again = board.fire_effects(
        EffectTrigger::SearchTreasure,
        EffectContext {
            hero: Some(hero),
            room: Some(1),
            ..Default::default()
        },
    );
    assert!(
        again.is_empty(),
        "un efecto no repetible no vuelve a saltar"
    );
    assert_eq!(board.entity(hero).unwrap().gold, 40);
}

#[test]
fn start_effects_fire_when_the_mission_begins() {
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #11<2#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [EFFECT]\n\
         id = refuerzos\n\
         trigger = inicio\n\
         accion = mensaje:Llegan refuerzos.\n\
         accion = flag:refuerzos\n\
         accion = spawn:Orc,4,1,2",
    )
    .unwrap();
    let mut state = GameState::with_dice(map, Box::new(dice(vec![])));
    assert!(state.board.has_pending_effect());
    assert!(!state.board.has_effect_flag("refuerzos"));
    assert!(state.board.living_enemies().is_empty());
    assert!(
        state
            .events
            .iter()
            .any(|event| event.text().contains("Llegan refuerzos")),
        "el mensaje de inicio debe llegar al registro"
    );
    state.apply(Action::ResolveEffectMessage);
    assert!(state.board.has_effect_flag("refuerzos"));
    assert_eq!(state.board.living_enemies().len(), 1);
    let orc = state.board.living_enemies()[0];
    assert_eq!(
        state.board.entity(orc).unwrap().position,
        Position::new(4, 1)
    );
}

#[test]
fn entering_a_room_through_a_door_triggers_its_effect() {
    let map = Map::parse(
        "[TILES]\n\
         #########\n\
         #111222.#\n\
         #########\n\
         [ENTITIES]\n\
         Hero, 2, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 6, 1, 2, Goblin, Minion, -\n\
         [DOORS]\n\
         3, 1, E\n\
         [EFFECT]\n\
         id = entrada_sala_2\n\
         trigger = entrar_sala\n\
         sala = 2\n\
         accion = mensaje:Habéis entrado en la sala 2.\n\
         accion = flag:sala_2",
    )
    .unwrap();
    let mut state = GameState::with_dice(map, Box::new(dice(vec![])));
    state.apply(Action::TakeEight);
    state.apply(Action::Step(Direction::East));
    let events = state.apply(Action::Step(Direction::East));
    assert!(state.board.map.active_rooms[2]);
    assert!(state.board.has_pending_effect());
    assert!(!state.board.has_effect_flag("sala_2"));
    assert!(
        events
            .iter()
            .any(|event| event.text().contains("Habéis entrado en la sala 2")),
        "eventos: {:?}",
        events.iter().map(|event| event.text()).collect::<Vec<_>>()
    );
    state.apply(Action::ResolveEffectMessage);
    assert!(state.board.has_effect_flag("sala_2"));
}

#[test]
fn killing_a_matching_enemy_triggers_the_effect() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 1, Goblin, Minion, -\n\
         [EFFECT]\n\
         id = goblin_muerto\n\
         trigger = matar\n\
         sala = 1\n\
         requiere = enemigo:Goblin\n\
         accion = mensaje:El goblin cae.\n\
         accion = flag:goblin_muerto\n\
         accion = oro:15",
    )
    .unwrap();
    let mut state = GameState::with_dice(map, Box::new(dice(vec![DiceFace::Skull])));
    let enemy = enemy_id(&state.board);
    let events = state.apply(Action::Attack(enemy));
    assert!(state.board.living_enemies().is_empty());
    assert!(state.board.has_pending_effect());
    assert!(!state.board.has_effect_flag("goblin_muerto"));
    assert!(
        events
            .iter()
            .any(|event| event.text().contains("El goblin cae")),
        "eventos: {:?}",
        events.iter().map(|event| event.text()).collect::<Vec<_>>()
    );
    let hero = hero_id(&state.board);
    assert_eq!(state.board.entity(hero).unwrap().gold, 0);
    state.apply(Action::ResolveEffectMessage);
    assert!(state.board.has_effect_flag("goblin_muerto"));
    assert_eq!(state.board.entity(hero).unwrap().gold, 15);
}

#[test]
fn two_kills_combine_halves_and_mark_the_objective() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11<22#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 4, 1, 2, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 1, Gargoyle, Minion, -, -, nombre=Gárgola de la Llave\n\
         Enemy, 5, 1, 2, Gargoyle, Minion, -, -, nombre=Gárgola de la Llave\n\
         [EFFECT]\n\
         id = mitad_uno\n\
         trigger = matar\n\
         sala = 1\n\
         requiere = enemigo:Gárgola de la Llave\n\
         accion = flag:mitad_uno\n\
         id = mitad_dos\n\
         trigger = matar\n\
         sala = 2\n\
         requiere = enemigo:Gárgola de la Llave\n\
         accion = flag:mitad_dos\n\
         id = union\n\
         trigger = matar\n\
         requiere = flag:mitad_uno\n\
         requiere = flag:mitad_dos\n\
         accion = llave:Llave de Ónix\n\
         accion = objetivo",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let enemies: Vec<EntityId> = board
        .entities
        .iter()
        .filter(|entity| entity.is_enemy())
        .map(|entity| entity.id)
        .collect();
    let mut dice = dice(vec![]);

    board.entity_mut(enemies[0]).unwrap().take_damage(99);
    board.remove_dead(&mut dice);
    assert!(board.has_effect_flag("mitad_uno"));
    assert!(!board.has_effect_flag("mitad_dos"));
    assert!(!board.objective_met, "aún falta la otra mitad");

    board.entity_mut(enemies[1]).unwrap().take_damage(99);
    board.remove_dead(&mut dice);
    assert!(board.has_effect_flag("mitad_dos"));
    assert!(board.objective_met, "las dos mitades marcan el objetivo");
    assert!(
        board
            .entity(hero)
            .unwrap()
            .keys
            .iter()
            .any(|key| key == "Llave de Ónix")
    );
}

#[test]
fn objective_effect_can_win_without_clearing_all_monsters() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #12<2.#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 4, 1, 2, Goblin, Minion, -\n\
         [EXIT]\n\
         2, 1, requiere=objetivo\n\
         [EFFECT]\n\
         id = rescate\n\
         trigger = inicio\n\
         accion = objetivo",
    )
    .unwrap();
    let mut state = GameState::with_dice(map, Box::new(dice(vec![])));
    assert!(state.board.objective_met);
    // Mover al héroe a la salida basta aunque el goblin siga vivo.
    state.apply(Action::TakeEight);
    let events = state.apply(Action::Step(Direction::East));
    assert!(
        events.iter().any(|event| matches!(event, Event::Victory)),
        "eventos: {:?}",
        events.iter().map(|event| event.text()).collect::<Vec<_>>()
    );
}

#[test]
fn rejects_invalid_effect_actions_and_zargon_room() {
    let map_with = |effect: &str| {
        format!(
            "[TILES]\n\
             #####\n\
             #111#\n\
             #####\n\
             [ENTITIES]\n\
             Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
             [EFFECT]\n\
             {effect}"
        )
    };

    let empty_wake = Map::parse(&map_with(
        "id = malo\ntrigger = inicio\naccion = despertar:",
    ))
    .err()
    .expect("despertar vacío");
    assert!(
        empty_wake.contains("despertar") && empty_wake.contains("sin nombre de monstruo"),
        "{empty_wake}"
    );

    let bad_artifact = Map::parse(&map_with(
        "id = malo\ntrigger = inicio\naccion = artefacto:espada_magica",
    ))
    .err()
    .expect("artefacto desconocido");
    assert!(
        bad_artifact.contains("artefacto desconocido") && bad_artifact.contains("espada_magica"),
        "{bad_artifact}"
    );

    let bad_spawn_race = Map::parse(&map_with(
        "id = malo\ntrigger = inicio\naccion = spawn:Unicornio,2,1,1",
    ))
    .err()
    .expect("raza inválida");
    assert!(
        bad_spawn_race.contains("raza desconocida") && bad_spawn_race.contains("Unicornio"),
        "{bad_spawn_race}"
    );

    let zargon_room = Map::parse(&map_with(
        "id = malo\ntrigger = turno_zargon\nsala = 1\naccion = mensaje:Hola.",
    ))
    .err()
    .expect("turno_zargon con sala");
    assert!(
        zargon_room.contains("turno de Zargon") && zargon_room.contains("sala"),
        "{zargon_room}"
    );

    // Las acciones válidas siguen parseando.
    let valid = Map::parse(&map_with(
        "id = bueno\ntrigger = fin_turno\nsala = 1\naccion = despertar:Gárgola\naccion = artefacto:brazalete_raptor",
    ))
    .expect("efecto válido");
    assert_eq!(valid.effects.len(), 1);
}

#[test]
fn spawn_relocates_to_free_adjacent_cell_and_avoids_furniture() {
    // Origen ocupado por el Héroe: el monstruo aparece en una adyacente libre.
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 2, 1, 1, Human, Barbarian, broad_sword\n\
         [EFFECT]\n\
         id = invocar\n\
         trigger = inicio\n\
         accion = spawn:Orc,2,1,1",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let hero_pos = board.entity(hero).unwrap().position;
    let events = board.fire_effects(EffectTrigger::Start, EffectContext::default());
    let orc = board
        .entities
        .iter()
        .find(|e| e.is_enemy() && e.identity.race == "Orc")
        .expect("el Orco debe aparecer");
    assert_ne!(
        orc.position, hero_pos,
        "no puede duplicar la casilla del Héroe"
    );
    assert!(hero_pos.is_orthogonal_adjacent(&orc.position));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Info(t) if t.contains("Orco")))
    );

    // Origen con mueble que bloquea: se desplaza a una adyacente libre.
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Furniture, 3, 1, 1, Roca, R, 1, 1\n\
         [EFFECT]\n\
         id = invocar\n\
         trigger = inicio\n\
         accion = spawn:Goblin,3,1,1",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.fire_effects(EffectTrigger::Start, EffectContext::default());
    let goblin = board
        .entities
        .iter()
        .find(|e| e.is_enemy() && e.identity.race == "Goblin")
        .expect("el Goblin debe aparecer");
    assert_ne!(goblin.position, Position::new(3, 1));
    assert!(
        board
            .blocking_furniture_at(goblin.position.x, goblin.position.y)
            .is_none()
    );
    assert_eq!(goblin.position.manhattan(&Position::new(3, 1)), 1);
}

#[test]
fn spawn_is_rejected_when_no_adjacent_cell_is_free() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 2, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 1, 1, 1, Goblin, Minion, -\n\
         Enemy, 3, 1, 1, Goblin, Minion, -\n\
         [EFFECT]\n\
         id = invocar\n\
         trigger = inicio\n\
         accion = spawn:Orc,2,1,1",
    )
    .unwrap();
    let mut board = Board::new(map);
    let events = board.fire_effects(EffectTrigger::Start, EffectContext::default());
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Info(t) if t.contains("No hay casilla libre")))
    );
    assert_eq!(
        board
            .entities
            .iter()
            .filter(|e| e.is_enemy() && e.identity.race == "Orc")
            .count(),
        0,
        "sin casilla libre no debe crearse el monstruo"
    );
    assert_eq!(board.entities.iter().filter(|e| e.is_enemy()).count(), 2);
}

#[test]
fn teleport_rejects_occupied_or_furnished_destination() {
    // Destino ocupado por otro ser vivo.
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 3, 1, 1, Goblin, Minion, -\n\
         [EFFECT]\n\
         id = salto\n\
         trigger = inicio\n\
         accion = teleport:3,1",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let events = board.fire_effects(
        EffectTrigger::Start,
        EffectContext {
            hero: Some(hero),
            ..Default::default()
        },
    );
    assert_eq!(board.entity(hero).unwrap().position, Position::new(1, 1));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Info(t) if t.contains("bloqueada u ocupada")))
    );

    // Destino con mueble que bloquea.
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Furniture, 3, 1, 1, Roca, R, 1, 1\n\
         [EFFECT]\n\
         id = salto\n\
         trigger = inicio\n\
         accion = teleport:3,1",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    board.fire_effects(
        EffectTrigger::Start,
        EffectContext {
            hero: Some(hero),
            ..Default::default()
        },
    );
    assert_eq!(board.entity(hero).unwrap().position, Position::new(1, 1));

    // Destino libre: el teletransporte sí se ejecuta.
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [EFFECT]\n\
         id = salto\n\
         trigger = inicio\n\
         accion = teleport:4,1",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    board.fire_effects(
        EffectTrigger::Start,
        EffectContext {
            hero: Some(hero),
            ..Default::default()
        },
    );
    assert_eq!(board.entity(hero).unwrap().position, Position::new(4, 1));
}

#[test]
fn effect_message_action_emits_modal_message_event() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [EFFECT]\n\
         id = aviso\n\
         trigger = inicio\n\
         accion = mensaje:El suelo tiembla bajo vuestros pies.",
    )
    .unwrap();
    let mut board = Board::new(map);
    let events = board.fire_effects(EffectTrigger::Start, EffectContext::default());
    assert!(events.iter().any(|event| matches!(
        event,
        Event::EffectMessage(text) if text == "El suelo tiembla bajo vuestros pies."
    )));
    assert!(!events.iter().any(|event| matches!(
        event,
        Event::Info(text) if text == "El suelo tiembla bajo vuestros pies."
    )));
    assert!(board.has_pending_effect());
    board.resume_pending_effect();
    assert!(!board.has_pending_effect());
}

#[test]
fn consecutive_effect_messages_wait_for_each_ok_before_rest() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [EFFECT]\n\
         id = secuencia\n\
         trigger = inicio\n\
         accion = mensaje:Primero.\n\
         accion = flag:paso_uno\n\
         accion = mensaje:Segundo.\n\
         accion = oro:10\n\
         accion = flag:paso_dos",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let ctx = || EffectContext {
        hero: Some(hero),
        ..Default::default()
    };
    let events = board.fire_effects(EffectTrigger::Start, ctx());
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::EffectMessage(t) if t == "Primero."))
    );
    assert!(!board.has_effect_flag("paso_uno"));
    assert!(!board.has_effect_flag("paso_dos"));
    assert_eq!(board.entity(hero).unwrap().gold, 0);

    let events = board.resume_pending_effect();
    assert!(board.has_effect_flag("paso_uno"));
    assert!(!board.has_effect_flag("paso_dos"));
    assert_eq!(board.entity(hero).unwrap().gold, 0);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::EffectMessage(t) if t == "Segundo."))
    );
    assert!(board.has_pending_effect());

    let events = board.resume_pending_effect();
    assert!(board.has_effect_flag("paso_dos"));
    assert_eq!(board.entity(hero).unwrap().gold, 10);
    assert!(!board.has_pending_effect());
    assert!(!events.iter().any(|e| matches!(e, Event::EffectMessage(_))));
}

#[test]
fn end_turn_effect_spawns_before_enemy_phase_after_ok() {
    let map = Map::parse(
        "[TILES]\n\
         ########\n\
         #111111#\n\
         #111111#\n\
         ########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [EXIT]\n\
         6, 2\n\
         [EFFECT]\n\
         id = emboscada\n\
         trigger = fin_turno\n\
         accion = mensaje:¡Esqueletos en la sala!\n\
         accion = spawn:Skeleton,6,1,1",
    )
    .unwrap();
    let mut state = GameState::with_dice(map, Box::new(dice(vec![])));
    let events = state.apply(Action::EndTurn);
    assert!(state.board.has_pending_effect());
    assert_eq!(state.board.living_enemies().len(), 0, "aún no se invoca");
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::EffectMessage(t) if t.contains("Esqueletos")))
    );

    // Al confirmar el mensaje se invoca al Esqueleto y le toca actuar a Zargon.
    let events = state.apply(Action::ResolveEffectMessage);
    assert_eq!(state.board.living_enemies().len(), 1);
    let skeleton = state.board.living_enemies()[0];
    assert_ne!(
        state.board.entity(skeleton).unwrap().position,
        Position::new(6, 1),
        "el Esqueleto debe moverse en el turno de Zargon tras aparecer"
    );
    assert!(
        events.iter().any(|e| matches!(
            e,
            Event::MonsterMoved { name, .. } if name.contains("Esqueleto")
        )),
        "eventos: {:?}",
        events.iter().map(|e| e.text()).collect::<Vec<_>>()
    );
    assert!(
        state.active_hero.is_some(),
        "tras el turno de Zargon vuelve a empezar el turno de los héroes"
    );
}
