//! Mecánicas generales de expansiones: puertas, efectos, refuerzos,
//! hechizos mentales y guardias que despiertan al ser atacados.

use rolegame::dice::{DiceFace, ScriptedDice};
use rolegame::entity::{EntityId, Position};
use rolegame::game::{Action, Board, Direction, Event, GameState};
use rolegame::map::{EffectTrigger, Map, Tile};
use rolegame::turn::HeroTurnState;

fn turn_with(movement: u8) -> HeroTurnState {
    HeroTurnState {
        movement_total: movement,
        movement_remaining: movement,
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

fn hero_id(board: &Board) -> EntityId {
    board.entities.iter().find(|e| e.is_hero()).unwrap().id
}

#[test]
fn doors_can_be_declared_open_and_special_locks_roll() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 2, 1, 1, Human, Barbarian, broad_sword\n\
         [DOORS]\n\
         3, 1, S, abierta\n\
         2, 1, S\n\
         [LOCK]\n\
         2, 1, S, fortificado\n",
    )
    .unwrap();
    assert!(map.doors[0].open);
    assert!(!map.doors[1].open);

    // Puerta fortificada: 1+1 = 2 < Cuerpo inicial 7 => se abre.
    let mut board = Board::new(map.clone());
    let hero = hero_id(&board);
    let mut dice = ScriptedDice::new(vec![]).with_d6([1, 1]);
    let mut turn = turn_with(4);
    let events = board.open_door_with_dice(hero, Direction::South, &mut dice, &mut turn);
    assert!(events.iter().any(|e| matches!(e, Event::DoorOpened { .. })));
    assert!(board.map.doors[1].open);

    // 6+6 = 12 no es menor que 7 => no cede.
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let mut dice = ScriptedDice::new(vec![]).with_d6([6, 6]);
    let mut turn = turn_with(4);
    let events = board.open_door_with_dice(hero, Direction::South, &mut dice, &mut turn);
    assert!(events.iter().any(|e| matches!(e, Event::Blocked { .. })));
    assert!(!board.map.doors[1].open);

    // Puerta Oriental: 2+2 = 4 <= Mente 4 pasa; 6+6 falla y termina el turno.
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 2, 1, 1, Human, Mage, dagger\n\
         [DOORS]\n\
         2, 1, S\n\
         [LOCK]\n\
         2, 1, S, puerta_oriental\n",
    )
    .unwrap();
    let mut board = Board::new(map.clone());
    let hero = hero_id(&board);
    let mut dice = ScriptedDice::new(vec![]).with_d6([2, 2]);
    let mut turn = turn_with(4);
    board.open_door_with_dice(hero, Direction::South, &mut dice, &mut turn);
    assert!(board.map.doors[0].open);

    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let mut dice = ScriptedDice::new(vec![]).with_d6([6, 6]);
    let mut turn = turn_with(4);
    let events = board.open_door_with_dice(hero, Direction::South, &mut dice, &mut turn);
    assert!(events.iter().any(|e| matches!(e, Event::Info(_))));
    assert!(turn.turn_over);
    assert!(!board.map.doors[0].open);
}

#[test]
fn search_traps_and_end_turn_effects_fire() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [EFFECT]\n\
         id = trampas\n\
         trigger = buscar_trampas\n\
         sala = 1\n\
         accion = flag:trampas_buscadas\n\
         id = fin\n\
         trigger = fin_turno\n\
         sala = 1\n\
         accion = flag:turno_terminado\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let mut turn = turn_with(4);
    board.search_traps(hero, &mut turn);
    assert!(board.has_effect_flag("trampas_buscadas"));

    let mut game = GameState::with_dice(
        Map::parse(
            "[TILES]\n\
             #######\n\
             #11111#\n\
             #11111#\n\
             #######\n\
             [ENTITIES]\n\
             Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
             Enemy, 5, 2, 1, Orc, Warrior, -\n\
             [EFFECT]\n\
             id = fin\n\
             trigger = fin_turno\n\
             sala = 1\n\
             accion = flag:turno_terminado\n",
        )
        .unwrap(),
        Box::new(ScriptedDice::new(vec![])),
    );
    let _ = game.apply(Action::EndTurn);
    assert!(game.board.has_effect_flag("turno_terminado"));
}

#[test]
fn reinforcements_appear_on_configured_cells() {
    let map = Map::parse(
        "[TILES]\n\
         ########\n\
         #111111#\n\
         #111111#\n\
         ########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [REFUERZOS]\n\
         celdas = 4,1; 4,2\n\
         razas = Skeleton; Zombie\n\
         por_turno = 2\n\
         dado_rojo = no\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let mut dice = ScriptedDice::new(vec![]).with_d6([1, 2]);
    let events = board.apply_reinforcements(&mut dice);
    assert_eq!(
        events
            .iter()
            .filter(|e| matches!(e, Event::Info(t) if t.contains("Refuerzos")))
            .count(),
        2
    );
    assert!(board.entity_at(4, 1).is_some());
    assert!(board.entity_at(4, 2).is_some());
}

#[test]
fn mind_burst_damages_mind_points() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 4, 1, 1, ChaosSorcerer, Mage, -, -, mente=4, terror=Explosión Mental\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let caster = board.entities.iter().find(|e| e.is_enemy()).unwrap().id;
    board.entity_mut(caster).unwrap().active = true;
    let before = board.entity(hero).unwrap().vitality.mind;
    // Atacante 4 dados (3 calaveras), defensor 4 dados (1 calavera) => 2 PM.
    let mut dice = ScriptedDice::new(vec![
        DiceFace::Skull,
        DiceFace::Skull,
        DiceFace::Skull,
        DiceFace::WhiteShield,
        DiceFace::Skull,
        DiceFace::WhiteShield,
        DiceFace::WhiteShield,
        DiceFace::WhiteShield,
    ]);
    let events = board.cast_terror(caster, 0, Some(hero), &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Info(_) | Event::SpellCast { .. }))
    );
    assert_eq!(board.entity(hero).unwrap().vitality.mind, before - 2);
}

#[test]
fn borokk_mind_attack_and_wake_on_hit_guards() {
    // Borokk ataca la mente con 2 dados: cada calavera quita 1 PM.
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 3, 1, 1, ChaosSorcerer, Mage, -, -, nombre=Borokk, ataque_mental=1\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let caster = board.entities.iter().find(|e| e.is_enemy()).unwrap().id;
    board.entity_mut(caster).unwrap().active = true;
    let before = board.entity(hero).unwrap().vitality.mind;
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull, DiceFace::Skull]);
    board.act_enemy(caster, &mut dice);
    assert_eq!(board.entity(hero).unwrap().vitality.mind, before - 2);

    // Guardias que despiertan al ser atacados: no actúan hasta el ataque.
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 3, 1, 1, Skeleton, Warrior, -, -, nombre=Guardián, despierta_al_atacar=1\n\
         Enemy, 4, 1, 1, Skeleton, Warrior, -, -, nombre=Guardián, despierta_al_atacar=1\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let guards: Vec<EntityId> = board
        .entities
        .iter()
        .filter(|e| e.is_enemy())
        .map(|e| e.id)
        .collect();
    for g in &guards {
        board.entity_mut(*g).unwrap().active = true;
    }
    // Antes de ser atacados no se mueven.
    let mut dice = ScriptedDice::new(vec![DiceFace::WhiteShield]);
    board.act_enemy(guards[0], &mut dice);
    assert_eq!(
        board.entity(guards[0]).unwrap().position,
        Position::new(3, 1)
    );
    // Atacar a uno despierta a todos.
    let mut turn = turn_with(4);
    board.entity_mut(hero).unwrap().position = Position::new(2, 1);
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull]).with_fallback_d6(1);
    let events = board.attack_action(hero, guards[0], Some(&mut turn), &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Info(t) if t.contains("despiertan")))
    );
    assert!(!board.entity(guards[0]).unwrap().abilities.wake_on_hit);
    assert!(!board.entity(guards[1]).unwrap().abilities.wake_on_hit);
}

#[test]
fn delthrak_plaque_lever_and_fortified_door_maps() {
    // M11: buscar trampas descubre la placa; sin buscarla, la gárgola despierta.
    let map = Map::load("maps/delthrak/mision11.txt").unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let gargola = board
        .entities
        .iter()
        .find(|e| e.name().contains("Gárgola de la placa"))
        .unwrap()
        .id;
    assert_eq!(
        board.map.room_id_at(
            board.entity(gargola).unwrap().position.x,
            board.entity(gargola).unwrap().position.y
        ),
        3
    );
    board.fire_effects(
        EffectTrigger::EndTurn,
        rolegame::game::EffectContext {
            hero: Some(hero),
            room: Some(3),
            ..Default::default()
        },
    );
    assert!(board.has_pending_effect());
    assert!(board.entity(gargola).unwrap().dormant);
    board.resume_pending_effect();
    assert!(!board.entity(gargola).unwrap().dormant);

    // Con la placa buscada, el efecto de fin de turno no despierta otra gárgola.
    let mut board = Board::new(Map::load("maps/delthrak/mision11.txt").unwrap());
    board.fire_effects(
        EffectTrigger::SearchTraps,
        rolegame::game::EffectContext {
            hero: Some(hero),
            room: Some(3),
            ..Default::default()
        },
    );
    assert!(board.has_pending_effect());
    assert!(!board.has_effect_flag("placa_buscada"));
    board.resume_pending_effect();
    assert!(board.has_effect_flag("placa_buscada"));
    board.fire_effects(
        EffectTrigger::EndTurn,
        rolegame::game::EffectContext {
            hero: Some(hero),
            room: Some(3),
            ..Default::default()
        },
    );
    let gargola2 = board
        .entities
        .iter()
        .find(|e| e.name().contains("Gárgola de la placa"))
        .unwrap();
    assert!(gargola2.dormant);

    // M8: la palanca de la escalera desactiva las cuchillas.
    let mut board = Board::new(Map::load("maps/delthrak/mision08.txt").unwrap());
    let hero = hero_id(&board);
    assert!(board.rotating_blades_at(16, 6));
    board.fire_effects(
        EffectTrigger::EndTurn,
        rolegame::game::EffectContext {
            hero: Some(hero),
            room: Some(11),
            ..Default::default()
        },
    );
    assert!(board.has_pending_effect());
    board.resume_pending_effect();
    assert!(!board.rotating_blades_at(16, 6));

    // M4: la puerta secreta fortificada del área B exige tirada.
    let map = Map::load("maps/delthrak/mision04.txt").unwrap();
    assert!(
        map.locks
            .iter()
            .any(|l| l.item.eq_ignore_ascii_case("fortificado"))
    );
}

#[test]
fn shapeshifter_reborn_until_same_form_and_forge_hazard() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 4, 1, 1, Abomination, Warrior, -, -, nombre=Cambiaformas, cambiaformas=1\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let shifter = board
        .entities
        .iter()
        .find(|e| e.name() == "Cambiaformas")
        .unwrap()
        .id;
    assert!(board.entity(shifter).unwrap().stun_immune);
    board.entity_mut(shifter).unwrap().vitality.body = 0;
    // Dos dados 1, 2 -> índice 1 -> forma Orco (distinta de Abominación): renace.
    let mut dice = ScriptedDice::new(vec![]).with_d6([1, 2]);
    let events = board.remove_dead(&mut dice);
    let entity = board.entity(shifter).expect("el Cambiaformas sigue vivo");
    assert!(entity.is_alive());
    assert_eq!(entity.identity.race, "Orc");
    assert_eq!(entity.name(), "Cambiaformas");
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Info(t) if t.contains("Orco Guerrero"))),
        "el log debe mostrar la forma real: {:?}",
        events.iter().map(|e| e.text()).collect::<Vec<_>>()
    );
    // Conserva inmunidades al aturdir/dormir/fuego/hechizos al reemplazar la entidad.
    assert!(entity.stun_immune);
    assert!(entity.abilities.shapeshifter);
    board.entity_mut(shifter).unwrap().vitality.body = 0;
    // Mismos dados 1, 2 -> misma forma actual: desaparece definitivamente.
    let mut dice = ScriptedDice::new(vec![]).with_d6([1, 2]);
    board.remove_dead(&mut dice);
    assert!(board.entity(shifter).is_none());

    // Todas las formas son alcanzables con 2d6 (36 resultados módulo 8) y el
    // reparto es razonable (cada forma aparece 4 o 5 veces).
    let mut counts = std::collections::HashMap::new();
    for d1 in 1..=6u8 {
        for d2 in 1..=6u8 {
            let map = Map::parse(
                "[TILES]\n\
                 #######\n\
                 #11111#\n\
                 #11111#\n\
                 #######\n\
                 [ENTITIES]\n\
                 Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
                 Enemy, 4, 1, 1, Abomination, Warrior, -, -, nombre=Cambiaformas, cambiaformas=1\n",
            )
            .unwrap();
            let mut board = Board::new(map);
            let shifter = board
                .entities
                .iter()
                .find(|e| e.name() == "Cambiaformas")
                .unwrap()
                .id;
            board.entity_mut(shifter).unwrap().vitality.body = 0;
            let mut dice = ScriptedDice::new(vec![]).with_d6([d1, d2]);
            board.remove_dead(&mut dice);
            let race = board
                .entity(shifter)
                .map(|e| rolegame::entity::enemy::normalize_race(&e.identity.race))
                .unwrap_or_else(|| "abomination".to_string());
            *counts.entry(race).or_insert(0usize) += 1;
        }
    }
    for race in [
        "abomination",
        "orc",
        "goblin",
        "skeleton",
        "zombie",
        "mummy",
        "chaoswarrior",
        "gargoyle",
    ] {
        let count = counts.get(race).copied().unwrap_or(0);
        assert!(
            (4..=5).contains(&count),
            "forma {race} inalcanzable o desequilibrada: {count}"
        );
    }
    assert_eq!(counts.len(), 8);

    // Conserva además las inmunidades que tuviera la forma anterior.
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 4, 1, 1, Abomination, Warrior, -, -, nombre=Cambiaformas, cambiaformas=1\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let shifter = board
        .entities
        .iter()
        .find(|e| e.name() == "Cambiaformas")
        .unwrap()
        .id;
    {
        let entity = board.entity_mut(shifter).unwrap();
        entity.abilities.sleep_immune = true;
        entity.abilities.fire_immune = true;
        entity.abilities.magic_resistant = true;
        entity.vitality.body = 0;
    }
    let mut dice = ScriptedDice::new(vec![]).with_d6([1, 2]);
    board.remove_dead(&mut dice);
    let entity = board.entity(shifter).expect("el Cambiaformas sigue vivo");
    assert!(entity.stun_immune);
    assert!(entity.abilities.sleep_immune);
    assert!(entity.abilities.fire_immune);
    assert!(entity.abilities.magic_resistant);

    // Forja peligrosa: el no Enano pierde 1 PC con calavera; el Enano no.
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [FORJA]\n\
         1\n",
    )
    .unwrap();
    let mut board = Board::new(map.clone());
    let hero = hero_id(&board);
    let before = board.entity(hero).unwrap().vitality.body;
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull]);
    board.end_turn_hazards(hero, &mut dice);
    assert_eq!(board.entity(hero).unwrap().vitality.body, before - 1);

    let mut board = Board::new(map);
    let hero = hero_id(&board);
    board.entity_mut(hero).unwrap().identity.class = "Dwarf".into();
    let before = board.entity(hero).unwrap().vitality.body;
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull]);
    board.end_turn_hazards(hero, &mut dice);
    assert_eq!(board.entity(hero).unwrap().vitality.body, before);
}

#[test]
fn fire_ring_absorbs_two_fire_spells() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    board
        .entity_mut(hero)
        .unwrap()
        .artifacts
        .push("anillo_fuego".into());
    board.entity_mut(hero).unwrap().fire_ring_uses = 2;
    assert!(board.consume_fire_ring(hero));
    assert!(board.consume_fire_ring(hero));
    assert!(!board.consume_fire_ring(hero));
    assert!(
        !board
            .entity(hero)
            .unwrap()
            .artifacts
            .iter()
            .any(|a| a == "anillo_fuego")
    );
}

#[test]
fn dormant_enemies_do_not_count_as_visible_or_activate_with_room() {
    // Mapa inline: gárgola inerte en la misma sala que el héroe.
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 3, 1, 1, Gargoyle, Minion, -, -, nombre=Gárgola dormida, inerte=1\n\
         [EFFECT]\n\
         id = despertar\n\
         trigger = fin_turno\n\
         sala = 1\n\
         accion = despertar:Gárgola dormida\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let gargola = board
        .entities
        .iter()
        .find(|e| e.name().contains("Gárgola dormida"))
        .unwrap()
        .id;
    assert!(board.entity(gargola).unwrap().dormant);
    assert!(
        !board.entity(gargola).unwrap().active,
        "activate_room no debe activar a un enemigo dormido"
    );
    assert!(!board.has_visible_enemies());
    assert!(board.visible_enemies(hero).is_empty());
    board.fire_effects(
        EffectTrigger::EndTurn,
        rolegame::game::EffectContext {
            hero: Some(hero),
            room: Some(1),
            ..Default::default()
        },
    );
    let gargola = board.entity(gargola).unwrap();
    assert!(!gargola.dormant);
    assert!(gargola.active);
    assert!(board.has_visible_enemies());
    assert_eq!(board.visible_enemies(hero).len(), 1);

    // M11 Delthrak: la gárgola de la placa sigue inerte tras activar su sala.
    let mut board = Board::new(Map::load("maps/delthrak/mision11.txt").unwrap());
    let gargola = board
        .entities
        .iter()
        .find(|e| e.name().contains("Gárgola de la placa"))
        .unwrap()
        .id;
    board.activate_room(3);
    assert!(board.entity(gargola).unwrap().dormant);
    assert!(!board.entity(gargola).unwrap().active);
    assert!(!board.has_visible_enemies());
    board.fire_effects(
        EffectTrigger::EndTurn,
        rolegame::game::EffectContext {
            hero: Some(hero_id(&board)),
            room: Some(3),
            ..Default::default()
        },
    );
    assert!(board.has_pending_effect());
    board.resume_pending_effect();
    assert!(!board.entity(gargola).unwrap().dormant);
    assert!(board.entity(gargola).unwrap().active);
    assert!(board.has_visible_enemies());
}

#[test]
fn legacy_tile_doors_use_dice_and_turn_for_special_locks() {
    let fortified_map = || {
        Map::parse(
            "[TILES]\n\
             #######\n\
             #1+2###\n\
             #######\n\
             [ENTITIES]\n\
             Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
             [LOCK]\n\
             1, 1, E, fortificado\n",
        )
        .unwrap()
    };

    // 1+1 = 2 < Cuerpo inicial 7: la puerta de tile cede y no gasta movimiento.
    let mut board = Board::new(fortified_map());
    let hero = hero_id(&board);
    let mut dice = ScriptedDice::new(vec![]).with_d6([1, 1]);
    let mut turn = turn_with(4);
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(events.iter().any(|e| matches!(e, Event::DoorOpened { .. })));
    assert!(matches!(
        board.map.tile_at(2, 1),
        Some(Tile::Door { open: true })
    ));
    assert_eq!(turn.movement_remaining, 4);
    assert!(!turn.turn_over);

    // 6+6 = 12 no es menor que 7: bloqueada y sin mensaje de puerta abierta.
    let mut board = Board::new(fortified_map());
    let hero = hero_id(&board);
    let mut dice = ScriptedDice::new(vec![]).with_d6([6, 6]);
    let mut turn = turn_with(4);
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(events.iter().any(|e| matches!(e, Event::Blocked { .. })));
    assert!(!events.iter().any(|e| matches!(e, Event::DoorOpened { .. })));
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::Info(t) if t.contains("La puerta está abierta")))
    );
    assert!(matches!(
        board.map.tile_at(2, 1),
        Some(Tile::Door { open: false })
    ));

    let oriental_map = || {
        Map::parse(
            "[TILES]\n\
             #######\n\
             #1+2###\n\
             #######\n\
             [ENTITIES]\n\
             Hero, 1, 1, 1, Human, Mage, dagger\n\
             [LOCK]\n\
             1, 1, E, puerta_oriental\n",
        )
        .unwrap()
    };

    // Puerta Oriental: 6+6 falla contra Mente 4, bloquea y termina el turno.
    let mut board = Board::new(oriental_map());
    let hero = hero_id(&board);
    let mut dice = ScriptedDice::new(vec![]).with_d6([6, 6]);
    let mut turn = turn_with(4);
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(events.iter().any(|e| matches!(e, Event::Info(_))));
    assert!(!events.iter().any(|e| matches!(e, Event::DoorOpened { .. })));
    assert!(turn.turn_over);
    assert!(matches!(
        board.map.tile_at(2, 1),
        Some(Tile::Door { open: false })
    ));

    // 2+2 = 4 <= Mente 4 pasa.
    let mut board = Board::new(oriental_map());
    let hero = hero_id(&board);
    let mut dice = ScriptedDice::new(vec![]).with_d6([2, 2]);
    let mut turn = turn_with(4);
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(events.iter().any(|e| matches!(e, Event::DoorOpened { .. })));
    assert!(!turn.turn_over);
    assert!(matches!(
        board.map.tile_at(2, 1),
        Some(Tile::Door { open: true })
    ));
}

#[test]
fn end_turn_effects_reveal_rooms_and_resolve_objective_immediately() {
    let map = Map::parse(
        "[TILES]\n\
         #########\n\
         #111#222#\n\
         #111#222#\n\
         #########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 5, 1, 2, Orc, Warrior, -\n\
         [OBJETIVO_FINAL]\n\
         [EFFECT]\n\
         id = fin\n\
         trigger = fin_turno\n\
         sala = 1\n\
         accion = flag:fin_visto\n\
         accion = revelar:2\n\
         accion = objetivo\n\
         [EFFECT]\n\
         id = entrada\n\
         trigger = entrar_sala\n\
         sala = 2\n\
         accion = flag:sala2_entrada\n",
    )
    .unwrap();
    let mut game = GameState::with_dice(map, Box::new(ScriptedDice::new(vec![])));
    let events = game.apply(Action::EndTurn);
    assert!(game.board.has_effect_flag("fin_visto"));
    assert!(
        game.board.has_effect_flag("sala2_entrada"),
        "RevealRoom en fin_turno debe disparar entrar_sala"
    );
    assert!(game.board.objective_met);
    assert_eq!(
        game.phase,
        rolegame::game::Phase::Victory,
        "el objetivo marcado por fin_turno debe resolverse en el mismo fin de turno"
    );
    assert!(events.iter().any(|e| matches!(e, Event::Victory)));
}

#[test]
fn end_turn_effects_do_not_use_a_dead_hero_as_context() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Hero, 2, 1, 1, Dwarf, Dwarf, short_sword\n\
         Enemy, 5, 2, 1, Orc, Warrior, -\n\
         [EFFECT]\n\
         id = fin\n\
         trigger = fin_turno\n\
         accion = oro:10\n",
    )
    .unwrap();
    let mut game = GameState::with_dice(map, Box::new(ScriptedDice::new(vec![])));
    let hero = game.current_hero_id().expect("héroe activo");
    game.board.entity_mut(hero).unwrap().spawnlings = 100;
    let events = game.apply(Action::EndTurn);
    assert!(game.board.entity(hero).is_none(), "el portador muere");
    assert!(
        !events.iter().any(|e| matches!(e, Event::GoldFound { .. })),
        "no debe entregarse oro a un Héroe muerto"
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Info(t) if t.contains("Se encuentran 10 monedas de oro")))
    );
}

fn borokk_board() -> (Board, EntityId, EntityId) {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 3, 1, 1, ChaosSorcerer, Mage, -, -, nombre=Borokk, ataque_mental=1\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let borokk = board
        .entities
        .iter()
        .find(|e| e.name() == "Borokk")
        .unwrap()
        .id;
    board.entity_mut(borokk).unwrap().active = true;
    (board, hero, borokk)
}

#[test]
fn borokk_mind_attack_respects_all_control_states() {
    // Hipnotizado: consume el estado y no ataca la mente.
    let (mut board, hero, borokk) = borokk_board();
    board.entity_mut(borokk).unwrap().hypnotized = true;
    let before = board.entity(hero).unwrap().vitality.mind;
    let mut dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull);
    let events = board.act_enemy(borokk, &mut dice);
    assert_eq!(board.entity(hero).unwrap().vitality.mind, before);
    assert!(!board.entity(borokk).unwrap().hypnotized);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::MonsterStunned { .. }))
    );

    // Aturdido: consume un turno y no ataca la mente.
    let (mut board, hero, borokk) = borokk_board();
    board.entity_mut(borokk).unwrap().stunned_turns = 1;
    let before = board.entity(hero).unwrap().vitality.mind;
    let mut dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull);
    let events = board.act_enemy(borokk, &mut dice);
    assert_eq!(board.entity(hero).unwrap().vitality.mind, before);
    assert_eq!(board.entity(borokk).unwrap().stunned_turns, 0);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::MonsterStunned { .. }))
    );

    // Dormido y acobardado: si no rompe con 6 por mente, no ataca la mente.
    for state in ["sleeping", "cowering"] {
        let (mut board, hero, borokk) = borokk_board();
        {
            let entity = board.entity_mut(borokk).unwrap();
            if state == "sleeping" {
                entity.sleeping = true;
            } else {
                entity.cowering = true;
            }
        }
        let before = board.entity(hero).unwrap().vitality.mind;
        let mut dice = ScriptedDice::new(vec![])
            .with_fallback_face(DiceFace::Skull)
            .with_fallback_d6(1);
        let events = board.act_enemy(borokk, &mut dice);
        assert_eq!(board.entity(hero).unwrap().vitality.mind, before);
        let entity = board.entity(borokk).unwrap();
        assert!(if state == "sleeping" {
            entity.sleeping
        } else {
            entity.cowering
        });
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::MonsterAsleep { .. }))
        );
    }

    // Dormido/inactivo (dormant) y guardia que despierta al ser atacado: no actúa.
    for guarded in [false, true] {
        let (mut board, hero, borokk) = borokk_board();
        if guarded {
            board.entity_mut(borokk).unwrap().abilities.wake_on_hit = true;
        } else {
            board.entity_mut(borokk).unwrap().dormant = true;
        }
        let before = board.entity(hero).unwrap().vitality.mind;
        let mut dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull);
        let events = board.act_enemy(borokk, &mut dice);
        assert_eq!(board.entity(hero).unwrap().vitality.mind, before);
        assert!(events.is_empty(), "{events:?}");
    }
}

#[test]
fn dominate_and_subjugate_expire_at_end_of_caster_turn() {
    use rolegame::game::{TerrorEffect, TerrorSpell};
    for effect in [TerrorEffect::Dominate, TerrorEffect::Subjugate] {
        let map = Map::parse(
            "[TILES]\n\
             #######\n\
             #11111#\n\
             #######\n\
             [ENTITIES]\n\
             Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
             Enemy, 4, 1, 1, ChaosSorcerer, Mage, -\n",
        )
        .unwrap();
        let mut board = Board::new(map);
        let hero = hero_id(&board);
        let caster = board.entities.iter().find(|e| e.is_enemy()).unwrap().id;
        if let Some(entity) = board.entity_mut(caster) {
            entity.vitality.mind = 3;
            entity.vitality.max_mind = 3;
            entity.terror_spells = vec![TerrorSpell::new("Hechizo", "x", effect)];
            entity.terror_used = vec![false];
        }
        let mut dice = ScriptedDice::new(vec![])
            .with_fallback_face(DiceFace::Skull)
            .with_fallback_d6(1);
        board.cast_terror(caster, 0, Some(hero), &mut dice);
        assert!(board.entity(hero).unwrap().dominated, "{effect:?}");
        assert_eq!(
            board.entity(hero).unwrap().dominated_by,
            Some(caster),
            "{effect:?}"
        );
        // La fase de Zargon termina tras actuar los héroes dominados.
        let events = board.enemy_turn(&mut dice);
        assert!(!board.entity(hero).unwrap().dominated, "{effect:?}");
        assert_eq!(board.entity(hero).unwrap().dominated_by, None);
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::Info(t) if t.contains("se libera del control")))
        );
    }
}

#[test]
fn dominated_hero_can_attack_other_heroes_in_zargon_turn() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11.21#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 2, 1, 1, Human, Barbarian, broad_sword\n\
         Hero, 1, 1, 1, Dwarf, Dwarf, short_sword\n\
         Enemy, 4, 1, 2, ChaosSorcerer, Minion, -\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let dwarf = board
        .entities
        .iter()
        .find(|e| e.identity.class == "Dwarf")
        .unwrap()
        .id;
    let caster = board.entities.iter().find(|e| e.is_enemy()).unwrap().id;
    board.entity_mut(hero).unwrap().dominated = true;
    board.entity_mut(hero).unwrap().dominated_by = Some(caster);
    let before = board.entity(dwarf).unwrap().vitality.body;
    let mut dice = ScriptedDice::new(vec![])
        .with_fallback_face(DiceFace::Skull)
        .with_fallback_d6(1);
    let events = board.enemy_turn(&mut dice);
    assert!(
        events.iter().any(|e| matches!(
            e,
            Event::AttackResolved { attacker, defender, .. }
                if *attacker == hero && *defender == dwarf
        )),
        "{events:?}"
    );
    assert!(board.entity(dwarf).unwrap().vitality.body < before);
    // El control temporal se ha terminado al acabar la fase de Zargon.
    assert!(!board.entity(hero).unwrap().dominated);
}

#[test]
fn mind_lock_uses_attacker_skulls_and_zero_skulls_has_no_effect() {
    use rolegame::game::{TerrorEffect, TerrorSpell};
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 4, 1, 1, ChaosSorcerer, Mage, -\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let caster = board.entities.iter().find(|e| e.is_enemy()).unwrap().id;
    if let Some(entity) = board.entity_mut(caster) {
        entity.vitality.mind = 4;
        entity.vitality.max_mind = 4;
        entity.terror_spells = vec![TerrorSpell::new(
            "Parálisis Mental",
            "x",
            TerrorEffect::MindLock,
        )];
        entity.terror_used = vec![false];
    }
    if let Some(entity) = board.entity_mut(hero) {
        entity.vitality.mind = 3;
        entity.vitality.max_mind = 3;
        entity.combat.defense = 5;
    }
    // Atacante: 3 calaveras. Defensor: 3 calaveras. La carta congela 3 turnos
    // (no resta las calaveras del defensor).
    let mut dice = ScriptedDice::new(vec![
        DiceFace::Skull,
        DiceFace::Skull,
        DiceFace::Skull,
        DiceFace::WhiteShield,
        DiceFace::Skull,
        DiceFace::Skull,
        DiceFace::Skull,
    ]);
    board.cast_terror(caster, 0, Some(hero), &mut dice);
    assert_eq!(board.entity(hero).unwrap().stunned_turns, 3);
    assert_eq!(board.entity(hero).unwrap().mind_locked_by, Some(caster));
    assert_eq!(board.entity(hero).unwrap().defense_dice(), 1);

    // 0 calaveras del atacante: sin efecto aunque el defensor saque calaveras.
    if let Some(entity) = board.entity_mut(hero) {
        entity.stunned_turns = 0;
        entity.mind_locked_by = None;
        entity.mind_lock_break_pending = false;
    }
    if let Some(entity) = board.entity_mut(caster) {
        entity.vitality.mind = 2;
        entity.vitality.max_mind = 2;
        entity.terror_used = vec![false];
    }
    let mut dice = ScriptedDice::new(vec![
        DiceFace::WhiteShield,
        DiceFace::WhiteShield,
        DiceFace::Skull,
        DiceFace::Skull,
        DiceFace::Skull,
    ]);
    let events = board.cast_terror(caster, 0, Some(hero), &mut dice);
    assert_eq!(board.entity(hero).unwrap().stunned_turns, 0);
    assert_eq!(board.entity(hero).unwrap().mind_locked_by, None);
    assert!(
        events.iter().any(|e| matches!(
            e,
            Event::SpellCast { text, .. } if text.contains("no tiene efecto")
        )),
        "{events:?}"
    );
    // La descripción del catálogo refleja la regla de la carta.
    let desc = rolegame::game::terror::by_name("Parálisis Mental")
        .unwrap()
        .description;
    assert!(desc.contains("calavera del atacante"));
    assert!(desc.contains("0 calaveras"));
    assert!(!desc.contains("ventaja"));
}

#[test]
fn mind_lock_one_defense_die_and_breaks_with_three_skulls_at_turn_end() {
    use rolegame::game::{TerrorEffect, TerrorSpell};
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 4, 1, 1, ChaosSorcerer, Mage, -\n",
    )
    .unwrap();
    let mut game = GameState::with_dice(
        map,
        Box::new(
            ScriptedDice::new(vec![DiceFace::Skull, DiceFace::Skull, DiceFace::Skull])
                .with_fallback_face(DiceFace::WhiteShield)
                .with_fallback_d6(1),
        ),
    );
    let hero = game.board.living_heroes()[0];
    let caster = game
        .board
        .entities
        .iter()
        .find(|e| e.is_enemy())
        .unwrap()
        .id;
    if let Some(entity) = game.board.entity_mut(caster) {
        entity.active = false;
        entity.vitality.mind = 2;
        entity.vitality.max_mind = 2;
        entity.terror_spells = vec![TerrorSpell::new(
            "Parálisis Mental",
            "x",
            TerrorEffect::MindLock,
        )];
        entity.terror_used = vec![false];
    }
    if let Some(entity) = game.board.entity_mut(hero) {
        entity.vitality.mind = 3;
        entity.vitality.max_mind = 3;
        entity.combat.defense = 5;
    }
    let mut dice = ScriptedDice::new(vec![
        DiceFace::Skull,
        DiceFace::Skull,
        DiceFace::WhiteShield,
        DiceFace::WhiteShield,
        DiceFace::WhiteShield,
    ]);
    game.board.cast_terror(caster, 0, Some(hero), &mut dice);
    assert_eq!(game.board.entity(hero).unwrap().stunned_turns, 2);
    assert_eq!(game.board.entity(hero).unwrap().defense_dice(), 1);
    // Ruptura directa: 2 calaveras no basta, 3 sí.
    let mut dice = ScriptedDice::new(vec![
        DiceFace::Skull,
        DiceFace::Skull,
        DiceFace::WhiteShield,
    ]);
    assert!(!game.board.mind_lock_break(hero, &mut dice));
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull, DiceFace::Skull, DiceFace::Skull]);
    assert!(game.board.mind_lock_break(hero, &mut dice));

    // Fin de turno: el primer turno congelado consume una carta y el segundo
    // turno congelado (tras terminar) rompe con 3 calaveras.
    game.apply(Action::EndTurn);
    assert_eq!(game.board.entity(hero).unwrap().stunned_turns, 1);
    assert!(game.turn.turn_over);
    let events = game.apply(Action::EndTurn);
    assert_eq!(game.board.entity(hero).unwrap().stunned_turns, 0);
    assert_eq!(game.board.entity(hero).unwrap().mind_locked_by, None);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Info(t) if t.contains("rompe la Parálisis Mental"))),
        "{events:?}"
    );
}
