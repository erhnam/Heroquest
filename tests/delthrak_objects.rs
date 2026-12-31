//! Terrenos, objetos, trampas, artefactos y objetivos de Delthrak.

use rolegame::dice::{DiceFace, ScriptedDice};
use rolegame::entity::{EntityId, Position};
use rolegame::game::{Action, Board, Direction, Event, GameState};
use rolegame::map::{Furniture, Map, Tile};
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

fn enemy_named(board: &Board, name: &str) -> EntityId {
    board.entities.iter().find(|e| e.name() == name).unwrap().id
}

fn room_map(objects: &str, entities: &str) -> Map {
    Map::parse(&format!(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 2, 1, 1, Human, Barbarian, broad_sword\n\
         {entities}\n\
         [OBJECTS]\n\
         {objects}\n"
    ))
    .unwrap()
}

#[test]
fn hindering_terrain_costs_two_movement_and_agile_ignores() {
    let map = room_map("Overlay, 3, 1, 1, Arena, 1, 1", "");
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let mut dice = ScriptedDice::new(vec![]);
    let mut turn = turn_with(1);
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(events.iter().any(|e| matches!(e, Event::Blocked { .. })));
    assert_eq!(board.entity(hero).unwrap().position.x, 2);

    let mut turn = turn_with(3);
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert_eq!(board.entity(hero).unwrap().position.x, 3);
    assert_eq!(turn.movement_remaining, 1);

    // Ágil (o Brazales de la Naturaleza) no sufre el coste extra.
    let map = room_map("Overlay, 3, 1, 1, Jungla, 1, 1", "");
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    board.entity_mut(hero).unwrap().abilities.agile = true;
    let mut turn = turn_with(2);
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert_eq!(board.entity(hero).unwrap().position.x, 3);
    assert_eq!(turn.movement_remaining, 1);
}

#[test]
fn water_forbids_ending_turn_and_pool_search_heals_one() {
    let map = room_map("Overlay, 3, 1, 1, Estanque, 1, 1", "");
    let game_map = map.clone();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let mut dice = ScriptedDice::new(vec![]);

    // No se puede entrar si no queda movimiento para salir.
    let mut turn = turn_with(1);
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(events.iter().any(|e| matches!(e, Event::Blocked { .. })));
    let mut turn = turn_with(2);
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert_eq!(board.entity(hero).unwrap().position.x, 3);
    assert!(board.no_end_turn_at(hero));

    // No se puede terminar el turno sobre el agua.
    let mut game = GameState::with_dice(
        game_map,
        Box::new(ScriptedDice::new(vec![]).with_fallback_d6(1)),
    );
    let h = hero_id(&game.board);
    game.board.entity_mut(h).unwrap().position = Position::new(3, 1);
    let events = game.apply(Action::EndTurn);
    assert!(events.iter().any(|e| matches!(e, Event::Blocked { .. })));

    // Buscar tesoro en la sala del estanque permite curar 1 PC en vez de carta.
    let map = room_map("Overlay, 3, 1, 1, Estanque, 1, 1", "");
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    board.entity_mut(hero).unwrap().vitality.body = 5;
    let mut turn = turn_with(4);
    let events = board.search_treasure_pool(hero, &mut turn);
    assert!(events.iter().any(|e| matches!(e, Event::SearchResult(_))));
    assert_eq!(board.entity(hero).unwrap().vitality.body, 6);
    assert!(turn.action_taken);
}

#[test]
fn bonfire_damages_on_skull_and_cannot_end_turn_inside() {
    let map = room_map("Overlay, 3, 1, 1, Fogata, 1, 1", "");
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let before = board.entity(hero).unwrap().vitality.body;
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull]);
    let mut turn = turn_with(3);
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert_eq!(board.entity(hero).unwrap().vitality.body, before - 1);
    assert!(board.no_end_turn_at(hero));

    let map = room_map("Overlay, 3, 1, 1, Fogata, 1, 1", "");
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let before = board.entity(hero).unwrap().vitality.body;
    let mut dice = ScriptedDice::new(vec![DiceFace::WhiteShield]);
    let mut turn = turn_with(3);
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert_eq!(board.entity(hero).unwrap().vitality.body, before);
}

#[test]
fn sacred_pool_blessing_and_second_drink_penalty() {
    let map = || room_map("Overlay, 2, 2, 1, Estanque sagrado, 2, 1", "");
    let mut board = Board::new(map());
    let hero = hero_id(&board);
    board.entity_mut(hero).unwrap().vitality.body = 2;
    let mut dice = ScriptedDice::new(vec![]).with_d6([1]);
    let mut turn = turn_with(4);
    board.drink_pool(hero, &mut turn, &mut dice);
    assert_eq!(
        board.entity(hero).unwrap().vitality.body,
        board.entity(hero).unwrap().vitality.max_body
    );

    let mut board = Board::new(map());
    let hero = hero_id(&board);
    let max_mind = board.entity(hero).unwrap().vitality.max_mind;
    let mut dice = ScriptedDice::new(vec![]).with_d6([5, 6]);
    let mut turn = turn_with(4);
    board.drink_pool(hero, &mut turn, &mut dice);
    assert_eq!(board.entity(hero).unwrap().vitality.max_mind, max_mind + 1);
    let body_before = board.entity(hero).unwrap().vitality.body;
    let mut turn = turn_with(4);
    board.drink_pool(hero, &mut turn, &mut dice);
    assert_eq!(board.entity(hero).unwrap().vitality.max_mind, max_mind);
    assert_eq!(board.entity(hero).unwrap().vitality.body, body_before - 3);
}

#[test]
fn unstable_column_collapse_applies_falling_block() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 2, 1, 1, Human, Barbarian, broad_sword\n\
         [OBJECTS]\n\
         Furniture, 3, 2, 1, Columna inestable, 1, 1, bloquea=si, vision=si\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let before = board.entity(hero).unwrap().vitality.body;
    let mut dice = ScriptedDice::new(vec![
        DiceFace::Skull,
        DiceFace::Skull,
        DiceFace::WhiteShield,
    ])
    .with_d6([1]);
    let mut turn = turn_with(4);
    board.move_step(hero, Direction::South, &mut turn, &mut dice);
    assert_eq!(board.entity(hero).unwrap().vitality.body, before - 2);
    assert!(matches!(board.map.tile_at(2, 2), Some(Tile::Blocked)));
    assert!(turn.must_leave);
    assert!(
        !board
            .map
            .furniture
            .iter()
            .any(|f| f.name.to_lowercase().contains("columna"))
    );
}

#[test]
fn rotating_blades_use_red_die_per_mind_point() {
    let map = || room_map("Overlay, 3, 1, 1, Cuchillas giratorias, 1, 1", "");
    let mut board = Board::new(map());
    let hero = hero_id(&board);
    let before = board.entity(hero).unwrap().vitality.body;
    let mut dice = ScriptedDice::new(vec![]).with_d6([1, 2]);
    let mut turn = turn_with(4);
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert_eq!(board.entity(hero).unwrap().vitality.body, before - 1);
    assert!(turn.turn_over);

    let mut board = Board::new(map());
    let hero = hero_id(&board);
    let before = board.entity(hero).unwrap().vitality.body;
    let mut dice = ScriptedDice::new(vec![]).with_d6([6, 1]);
    let mut turn = turn_with(4);
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert_eq!(board.entity(hero).unwrap().vitality.body, before);
    assert!(!turn.turn_over);
}

#[test]
fn rope_bridge_slips_and_spider_steps_ignores_it() {
    let map = || room_map("Overlay, 3, 1, 1, Puente de cuerda, 1, 1", "");
    let mut board = Board::new(map());
    let hero = hero_id(&board);
    let mut dice = ScriptedDice::new(vec![]).with_d6([1]);
    let mut turn = turn_with(4);
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(board.entity(hero).unwrap().off_balance);
    assert_eq!(board.entity(hero).unwrap().defense_dice(), 0);
    assert!(turn.turn_over);
    board.entity_mut(hero).unwrap().start_turn_effects();
    assert!(!board.entity(hero).unwrap().off_balance);

    let mut board = Board::new(map());
    let hero = hero_id(&board);
    board.entity_mut(hero).unwrap().spider_steps = true;
    let mut dice = ScriptedDice::new(vec![]).with_d6([1]);
    let mut turn = turn_with(4);
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(!board.entity(hero).unwrap().off_balance);
    assert!(!turn.turn_over);
}

#[test]
fn cursed_statue_damages_on_end_turn() {
    let map = room_map(
        "Furniture, 4, 2, 1, Estatua maldita (peligro), 1, 1, bloquea=si, vision=si",
        "",
    );
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let before = board.entity(hero).unwrap().vitality.body;
    let mut dice = ScriptedDice::new(vec![]).with_d6([2]);
    let events = board.end_turn_hazards(hero, &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::HazardDrawn { .. }))
    );
    assert_eq!(board.entity(hero).unwrap().vitality.body, before - 1);

    // Con 4-6 no hay daño, pero la tirada del Dado Rojo se muestra igualmente.
    let mut board = Board::new(room_map(
        "Furniture, 4, 2, 1, Estatua maldita (peligro), 1, 1, bloquea=si, vision=si",
        "",
    ));
    let hero = hero_id(&board);
    let before = board.entity(hero).unwrap().vitality.body;
    let mut dice = ScriptedDice::new(vec![]).with_d6([5]);
    let events = board.end_turn_hazards(hero, &mut dice);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::DungeonRedRoll { faces, .. } if faces == &vec![5]
    )));
    assert_eq!(board.entity(hero).unwrap().vitality.body, before);

    // Estatua ofrenda y estatua maldita decorativa no activan peligro.
    for name in ["Estatua ofrenda", "estatua_ofrenda", "Estatua maldita"] {
        let map = room_map(
            &format!("Furniture, 4, 2, 1, {name}, 1, 1, bloquea=si, vision=si"),
            "",
        );
        let mut board = Board::new(map);
        let hero = hero_id(&board);
        let before = board.entity(hero).unwrap().vitality.body;
        let events = board.end_turn_hazards(hero, &mut dice);
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, Event::HazardDrawn { .. } | Event::DungeonRedRoll { .. })),
            "{name} no debe tener efecto"
        );
        assert_eq!(board.entity(hero).unwrap().vitality.body, before);
    }
}

#[test]
fn crystal_core_reanimates_fallen_goblins() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 3, 1, 1, Goblin, Minion, -\n\
         Enemy, 5, 2, 1, CrystalCore, Minion, -\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let goblin = board
        .entities
        .iter()
        .find(|e| e.is_enemy() && e.identity.race == "Goblin")
        .unwrap()
        .id;
    board.entity_mut(goblin).unwrap().vitality.body = 0;
    let mut dice = ScriptedDice::new(vec![]);
    let events = board.remove_dead(&mut dice);
    assert!(events.iter().any(|e| matches!(e, Event::Info(_))));
    let raised = board.entity(goblin).unwrap();
    assert!(raised.is_alive());
    assert_eq!(raised.name(), "Calavera de la Maldición");
    assert_eq!(raised.vitality.body, 2);
    assert!(raised.abilities.grasping_roots);
}

#[test]
fn cocoon_rewards_spawnlings_and_ends_turn() {
    let map = room_map(
        "Furniture, 3, 1, 1, Crisálida, 1, 1, bloquea=si, vision=si, engendros=1, fin_turno=si, oro=25, pocion=Poción de curación",
        "",
    );
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let mut dice = ScriptedDice::new(vec![]);
    let mut turn = turn_with(4);
    let events = board.cut_vines(hero, Direction::East, &mut turn, &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::GoldFound { amount: 25, .. }))
    );
    assert_eq!(board.entity(hero).unwrap().spawnlings, 1);
    assert_eq!(board.entity(hero).unwrap().gold, 25);
    assert_eq!(board.entity(hero).unwrap().potions.len(), 1);
    assert!(turn.turn_over);
    assert!(
        !board
            .map
            .furniture
            .iter()
            .any(|f: &Furniture| f.name.contains("Crisálida"))
    );
}

#[test]
fn tiara_wild_bracers_girdle_ring_and_sapphire_skull() {
    // Tiara de la Gema: +1 defensa, +1 PC máximo y no se combina con Casco.
    // Construimos un tablero con tesoro especial en sala 1.
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #111#\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Armor, 1, Tiara de la Gema, tiara_gema\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let before_max = board.entity(hero).unwrap().vitality.max_body;
    let before_def = board.entity(hero).unwrap().defense_dice();
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![]);
    let mut deck = rolegame::game::TreasureDeck::full();
    let events = board.search_treasure(hero, &mut turn, &mut dice, &mut deck);
    assert!(events.iter().any(|e| matches!(e, Event::ArmorFound { .. })));
    assert_eq!(
        board.entity(hero).unwrap().vitality.max_body,
        before_max + 1
    );
    assert_eq!(board.entity(hero).unwrap().defense_dice(), before_def + 1);

    // Conflicto Tiara/Casco.
    let t = rolegame::entity::Entity {
        armor_items: vec!["helmet".into()],
        ..board.entity(hero).unwrap().clone()
    };
    assert!(rolegame::game::shop::armor_conflict(&t, "tiara_gema").is_some());

    // Brazales de la Naturaleza: +1 defensa, +2 movimiento e ignoran terreno.
    let mut hero_entity = board.entity(hero).unwrap().clone();
    hero_entity.armor_items.push("wild_bracers".into());
    assert_eq!(hero_entity.movement_roll_bonus(), 2);
    assert!(hero_entity.ignores_wild_terrain());
    assert_eq!(hero_entity.armor_bonus(), 2);

    // Cinturón del Poder: +1 ataque con arma cuerpo a cuerpo (no a distancia).
    let mut belt = board.entity(hero).unwrap().clone();
    belt.weapon = Some(rolegame::entity::shared::weapon::short_sword());
    belt.combat.attack = 2;
    let without = belt.attack_dice();
    belt.armor_items.push("girdle".into());
    assert_eq!(belt.attack_dice(), without + 1);
    belt.weapon = Some(rolegame::entity::shared::weapon::bow());
    assert_eq!(belt.attack_dice(), 2);

    // Anillo de Fortaleza: +1 PC máximo.
    let mut ring = board.entity(hero).unwrap().clone();
    let max = ring.vitality.max_body;
    ring.artifacts.push("anillo_fortaleza".into());
    ring.apply_item_body_bonus("anillo_fortaleza", true);
    assert_eq!(ring.vitality.max_body, max + 1);

    // Cráneo de Zafiros: ataque a distancia de 2 dados.
    let map = Map::parse(
        "[TILES]\n\
         ########\n\
         #111111#\n\
         #111111#\n\
         ########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Mage, dagger\n\
         Enemy, 5, 1, 1, Goblin, Minion, -\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let enemy = enemy_named(&board, "Goblin");
    board
        .entity_mut(hero)
        .unwrap()
        .artifacts
        .push("craneo_zafiros".into());
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![
        DiceFace::Skull,
        DiceFace::Skull,
        DiceFace::BlackShield,
    ])
    .with_fallback_d6(1);
    let events = board.attack_action(hero, enemy, Some(&mut turn), &mut dice);
    let dice_count = events.iter().find_map(|e| match e {
        Event::AttackResolved { attack_dice, .. } => Some(*attack_dice),
        _ => None,
    });
    assert_eq!(dice_count, Some(2));
}

#[test]
fn wandering_spawnling_and_end_turn_damage() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #111#\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Wandering, Engendro\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let mut dice = ScriptedDice::new(vec![]);
    board.spawn_wandering_monster(hero, &mut dice);
    assert_eq!(board.entity(hero).unwrap().spawnlings, 1);
    let before = board.entity(hero).unwrap().vitality.body;
    let mut game = GameState::with_dice(
        Map::parse(
            "[TILES]\n\
             #####\n\
             #111#\n\
             #111#\n\
             #####\n\
             [ENTITIES]\n\
             Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
             Wandering, Engendro\n",
        )
        .unwrap(),
        Box::new(ScriptedDice::new(vec![])),
    );
    let h = hero_id(&game.board);
    game.board.entity_mut(h).unwrap().spawnlings = 1;
    game.board.entity_mut(h).unwrap().vitality.body = before;
    let mut turn = turn_with(4);
    turn.turn_over = true;
    game.turn = turn;
    let _ = game.apply(Action::EndTurn);
    // El daño de Engendros se aplica al terminar el turno (antes o después de avanzar).
    assert!(game.board.entity(h).unwrap().vitality.body < before);
}

#[test]
fn gruulob_transforms_and_vastago_spawns_tendrils() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 5, 3, 1, Goblin, Minion, -, -, cuerpo=1, nombre=Gruulob\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let gruulob = enemy_named(&board, "Gruulob");
    board.entity_mut(gruulob).unwrap().vitality.body = 0;
    let mut dice = ScriptedDice::new(vec![]);
    board.remove_dead(&mut dice);
    assert!(board.entity(gruulob).unwrap().is_alive());
    assert!(
        board
            .entity(gruulob)
            .unwrap()
            .name()
            .contains("Forma de Demonio")
    );
    assert_eq!(board.entity(gruulob).unwrap().vitality.body, 3);

    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 2, 2, 1, Human, Barbarian, broad_sword\n\
         Enemy, 4, 2, 1, Abomination, Minion, -, -, ataque=5, defensa=5, cuerpo=12, mente=0, mov=0, nombre=Vástago Putrefacto, terror=Canalizar el Terror*, barrido=1, inmune_sueno=1\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let vastago = enemy_named(&board, "Vástago Putrefacto");
    board.entity_mut(vastago).unwrap().active = true;
    let mut dice = ScriptedDice::new(vec![]).with_d6([6, 6]);
    board.act_enemy(vastago, &mut dice);
    assert!(board.entities.iter().any(|e| e.name() == "Zarzillo"));
}

#[test]
fn rift_and_heart_objectives_work() {
    // M12: derrotar a los enemigos, quitar el bloqueo y sellar con la Tiara.
    let mut map = Map::load("maps/delthrak/mision12.txt").unwrap();
    // Aseguramos que el inicio añade la Tiara como llave al primer héroe.
    let mut board = Board::new(map.clone());
    let hero = hero_id(&board);
    // Dar la reliquia por si el efecto de inicio no se ejecutó en Board::new.
    board
        .entity_mut(hero)
        .unwrap()
        .keys
        .push("Tiara de la Gema".into());
    for e in board.entities.iter_mut() {
        if e.is_enemy() {
            e.vitality.body = 0;
        }
    }
    let mut dice = ScriptedDice::new(vec![]);
    // Gretzl tiene tres formas: hay que derrotarlas todas.
    for _ in 0..4 {
        for e in board.entities.iter_mut() {
            if e.is_enemy() {
                e.vitality.body = 0;
            }
        }
        board.remove_dead(&mut dice);
        if board.living_enemies().is_empty() {
            break;
        }
    }
    assert!(matches!(board.map.tile_at(13, 9), Some(Tile::Floor)));
    board.entity_mut(hero).unwrap().position = Position::new(13, 9);
    let mut turn = turn_with(4);
    board.use_objective(hero, &mut turn);
    assert!(board.objective_met);

    // M14: tocar el corazón con el Lirio Abisal tras derrotar al Vástago.
    map = Map::load("maps/delthrak/mision14.txt").unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    board
        .entity_mut(hero)
        .unwrap()
        .keys
        .push("Lirio Abisal".into());
    for e in board.entities.iter_mut() {
        if e.is_enemy() {
            e.vitality.body = 0;
        }
    }
    let mut dice = ScriptedDice::new(vec![]);
    board.remove_dead(&mut dice);
    board.entity_mut(hero).unwrap().position = Position::new(14, 11);
    let mut turn = turn_with(4);
    board.use_objective(hero, &mut turn);
    assert!(board.objective_met);

    // M16: la fisura crea monstruos y se sella con Tiara + Cráneo.
    let map = Map::load("maps/delthrak/mision16.txt").unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let mut dice = ScriptedDice::new(vec![]).with_d6([1]);
    let events = board.rift_spawn(&mut dice);
    assert!(!events.is_empty());
    board
        .entity_mut(hero)
        .unwrap()
        .keys
        .push("Tiara de la Gema".into());
    board
        .entity_mut(hero)
        .unwrap()
        .keys
        .push("Cráneo de Zafiros".into());
    board.entity_mut(hero).unwrap().position = Position::new(13, 9);
    let mut turn = turn_with(4);
    board.use_objective(hero, &mut turn);
    assert!(board.objective_met);
    assert!(
        board
            .entities
            .iter()
            .filter(|e| e.is_enemy())
            .all(|e| !e.is_alive())
    );
}

#[test]
fn delthrak_campaign_offers_branches_and_no_restore_chain() {
    let missions: Vec<String> = (1..=16)
        .map(|n| format!("maps/delthrak/mision{n:02}.txt"))
        .collect();
    let classes = vec![];
    let mut state = GameState::from_missions(missions, 0, &classes).unwrap();
    // M1 -> M2 o M3
    assert!(state.next_mission().unwrap());
    assert_eq!(state.phase, rolegame::game::Phase::MissionChoice);
    let ev = state.apply(Action::ResolveMissionChoice { choice: 0 });
    assert!(
        ev.iter()
            .any(|e| matches!(e, Event::Info(t) if t.contains("Camino elegido")))
    );
    assert!(state.missions[state.mission_index].ends_with("mision02.txt"));

    // M10 tras M7: ofrece los tres caminos (A, B y C).
    let missions: Vec<String> = (1..=16)
        .map(|n| format!("maps/delthrak/mision{n:02}.txt"))
        .collect();
    let mut state = GameState::from_missions(missions, 9, &classes).unwrap();
    state
        .completed_missions
        .push("maps/delthrak/mision07.txt".into());
    let opts = state.next_mission_options();
    assert_eq!(opts.len(), 3);
    assert!(opts.iter().any(|o| o.path.ends_with("mision15.txt")));
    state.completed_missions.clear();
    assert_eq!(state.next_mission_options().len(), 2);

    // M11 -> M12 sin restauración ni tienda.
    let missions: Vec<String> = (1..=16)
        .map(|n| format!("maps/delthrak/mision{n:02}.txt"))
        .collect();
    let mut state = GameState::from_missions(missions, 10, &classes).unwrap();
    let h = hero_id(&state.board);
    state.board.entity_mut(h).unwrap().vitality.body = 2;
    for e in state.board.entities.iter_mut() {
        if e.is_enemy() {
            e.vitality.body = 0;
        }
    }
    state.board.objective_met = true;
    let stairs = state.board.map.stairs()[0];
    state.board.entity_mut(h).unwrap().position = Position::new(stairs.0, stairs.1);
    let _ = state.apply(Action::SearchTraps);
    assert!(state.missions[state.mission_index].ends_with("mision12.txt"));
    let new_hero = state
        .board
        .entities
        .iter()
        .find(|e| e.is_hero())
        .map(|e| e.id)
        .unwrap();
    let hero = state.board.entity(new_hero).unwrap();
    assert_eq!(hero.vitality.body, 2);
}

#[test]
fn tharn_rescue_and_necroplis_book_end_mission() {
    use rolegame::game::EffectContext;
    use rolegame::map::EffectTrigger;

    // M1: Tharn es un PNJ rescatable por proximidad; revelar la sala no basta.
    let map = Map::load("maps/delthrak/mision01.txt").unwrap();
    assert!(map.objective_ends);
    let tharn_place = map
        .entity_placements
        .iter()
        .find(|p| p.entity.name() == "Tharn")
        .expect("falta Tharn");
    assert_eq!(
        tharn_place.entity.rescue_flag.as_deref(),
        Some("tharn_rescatado")
    );
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let tharn = board
        .entities
        .iter()
        .find(|e| e.name() == "Tharn")
        .expect("falta Tharn en el tablero")
        .id;
    let tharn_pos = board.entity(tharn).unwrap().position;
    let reveal_events = board.fire_effects(
        EffectTrigger::EnterRoom,
        EffectContext {
            hero: Some(hero),
            room: Some(10),
            ..Default::default()
        },
    );
    assert!(
        !reveal_events
            .iter()
            .any(|e| matches!(e, Event::Info(t) if t.contains("Tharn"))),
        "revelar la sala no rescata a Tharn"
    );
    assert!(!board.has_effect_flag("tharn_rescatado"));
    assert!(!board.objective_met);
    assert!(!matches!(board.check_objective(), Some(Event::Victory)));

    // Al acercarse un Héroe, check_npc_rescues lo libera y marca el objetivo.
    let adjacent = [(1, 0), (-1, 0), (0, 1), (0, -1)]
        .into_iter()
        .map(|(dx, dy)| Position::new(tharn_pos.x + dx, tharn_pos.y + dy))
        .find(|p| board.map.is_walkable(p.x, p.y) && board.entity_at(p.x, p.y).is_none())
        .expect("sin casilla libre junto a Tharn");
    board.entity_mut(hero).unwrap().position = adjacent;
    let mut rescue_events = Vec::new();
    board.check_npc_rescues(hero, &mut rescue_events);
    assert!(board.has_effect_flag("tharn_rescatado"));
    assert!(
        board.entity(tharn).is_none(),
        "Tharn se marcha al rescatarlo"
    );
    assert!(
        rescue_events
            .iter()
            .any(|e| matches!(e, Event::Info(t) if t.contains("Tharn")))
    );
    assert!(board.has_pending_effect());
    assert!(!board.objective_met);
    board.resume_pending_effect();
    assert!(board.objective_met);
    assert!(matches!(board.check_objective(), Some(Event::Victory)));

    // M9: hallar el libro no cierra la misión mientras queden Momias Arcanas.
    let load_m9 = || {
        let map = Map::load("maps/delthrak/mision09.txt").unwrap();
        assert!(map.objective_ends);
        let board = Board::new(map);
        let hero = hero_id(&board);
        (board, hero)
    };
    let (mut board, hero) = load_m9();
    let events = board.fire_effects(
        EffectTrigger::SearchTreasure,
        EffectContext {
            hero: Some(hero),
            room: Some(3),
            ..Default::default()
        },
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::EffectMessage(t) if t.contains("libro")))
    );
    assert!(board.has_pending_effect());
    // El libro y la bandera se aplican al confirmar el mensaje.
    board.resume_pending_effect();
    assert!(
        board
            .entity(hero)
            .unwrap()
            .keys
            .iter()
            .any(|k| k == "Libro de la Necrópolis")
    );
    assert!(board.has_effect_flag("libro_encontrado"));
    assert!(
        !board.objective_met,
        "las Momias Arcanas siguen vivas: el libro no debe cerrar la misión"
    );
    assert!(!matches!(board.check_objective(), Some(Event::Victory)));

    // Al derrotar a las Momias Arcanas, el libro ya hallado marca el objetivo.
    let mummies: Vec<EntityId> = board
        .entities
        .iter()
        .filter(|e| {
            e.is_enemy()
                && rolegame::entity::enemy::normalize_race(&e.identity.race) == "arcanemummy"
        })
        .map(|e| e.id)
        .collect();
    assert!(!mummies.is_empty());
    for id in &mummies {
        board.entity_mut(*id).unwrap().vitality.body = 0;
    }
    let mut dice = ScriptedDice::new(vec![]);
    board.remove_dead(&mut dice);
    if board.has_pending_effect() {
        board.resume_pending_effect();
    }
    assert!(board.objective_met);
    assert!(matches!(board.check_objective(), Some(Event::Victory)));

    // Orden inverso: si primero caen las Momias, buscar el libro cierra la misión.
    let (mut board, hero) = load_m9();
    let mummies: Vec<EntityId> = board
        .entities
        .iter()
        .filter(|e| {
            e.is_enemy()
                && rolegame::entity::enemy::normalize_race(&e.identity.race) == "arcanemummy"
        })
        .map(|e| e.id)
        .collect();
    for id in &mummies {
        board.entity_mut(*id).unwrap().vitality.body = 0;
    }
    let mut dice = ScriptedDice::new(vec![]);
    board.remove_dead(&mut dice);
    assert!(!board.objective_met, "aún falta hallar el libro");
    let events = board.fire_effects(
        EffectTrigger::SearchTreasure,
        EffectContext {
            hero: Some(hero),
            room: Some(3),
            ..Default::default()
        },
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::EffectMessage(t) if t.contains("libro")))
    );
    assert!(board.has_pending_effect());
    board.resume_pending_effect();
    // Tras el libro, el efecto de objetivo muestra su propio mensaje.
    assert!(board.has_pending_effect());
    assert!(!board.objective_met);
    board.resume_pending_effect();
    assert!(board.objective_met);
    assert!(matches!(board.check_objective(), Some(Event::Victory)));
}

#[test]
fn path_relics_are_granted_at_mission_start() {
    use rolegame::game::EffectContext;
    use rolegame::map::EffectTrigger;

    let cases: &[(u32, &[&str])] = &[
        (11, &["Mapa gastado"]),
        (12, &["Tiara de la Gema"]),
        (13, &["Lirio Abisal"]),
        (14, &["Lirio Abisal"]),
        (15, &["Mapa gastado", "Lirio Abisal"]),
        (16, &["Tiara de la Gema", "Cráneo de Zafiros"]),
    ];
    for (n, expected) in cases {
        let map = Map::load(&format!("maps/delthrak/mision{n:02}.txt")).unwrap();
        let mut board = Board::new(map);
        let hero = hero_id(&board);
        board.fire_effects(
            EffectTrigger::Start,
            EffectContext {
                hero: Some(hero),
                ..Default::default()
            },
        );
        for item in *expected {
            assert!(
                board.entity(hero).unwrap().keys.iter().any(|k| k == item),
                "M{n}: falta {item}"
            );
        }
    }
}

#[test]
fn spawn_ability_creates_or_moves_all_spawnlings() {
    let map = Map::parse(
        "[TILES]\n\
         ##########\n\
         #11111111#\n\
         #11111111#\n\
         ##########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 8, 1, 1, Blightcrawler, Minion, -\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let spawner = enemy_named(&board, "Araña de la Maldición");
    board.entity_mut(spawner).unwrap().active = true;
    let events = board.spawn_engendros();
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::MonstersSummoned { .. }))
    );
    assert!(
        board
            .entities
            .iter()
            .any(|e| e.is_enemy() && e.identity.race == "Engendro")
    );

    // Con un Engendro a 3 casillas del Héroe, elige mover a todos y se adhiere.
    let map = Map::parse(
        "[TILES]\n\
         ##########\n\
         #11111111#\n\
         #11111111#\n\
         ##########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 8, 1, 1, Blightcrawler, Minion, -\n\
         Enemy, 4, 1, 1, Engendro, Minion, -\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let spawner = enemy_named(&board, "Araña de la Maldición");
    board.entity_mut(spawner).unwrap().active = true;
    board.spawn_engendros();
    let hero = hero_id(&board);
    assert_eq!(board.entity(hero).unwrap().spawnlings, 1);
    assert!(
        !board
            .entities
            .iter()
            .any(|e| e.is_enemy() && e.identity.race == "Engendro")
    );
}

#[test]
fn m16_sacrifice_seals_rift_and_grants_conclusion_c() {
    use rolegame::game::Phase;
    let missions: Vec<String> = (1..=16)
        .map(|n| format!("maps/delthrak/mision{n:02}.txt"))
        .collect();
    let classes = vec![];
    let mut state = GameState::from_missions(missions, 15, &classes).unwrap();
    let hero = hero_id(&state.board);
    let hero_class = state.board.entity(hero).unwrap().identity.class.clone();
    state.board.entity_mut(hero).unwrap().position = Position::new(12, 9);
    state.turn = turn_with(4);
    // Las llaves de la Tiara y el Cráneo las da el efecto de inicio.
    let events = state.apply(Action::Step(Direction::East));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Info(t) if t.contains("se pierde para siempre")))
    );
    assert!(state.lost_heroes.contains(&hero_class));
    assert!(state.board.objective_met);
    assert_eq!(state.phase, Phase::Victory);
    assert_eq!(state.pending_reward_potions.len(), 3);
    let living: Vec<_> = state.board.living_heroes();
    assert!(
        living
            .iter()
            .any(|id| state.board.entity(*id).unwrap().gold == 1400)
    );
    assert!(living.iter().any(|id| {
        state
            .board
            .entity(*id)
            .unwrap()
            .armor_items
            .iter()
            .any(|a| a == "girdle")
    }));
    // Cada héroe vivo elige una poción distinta de la tienda del alquimista.
    let choices = GameState::reward_potion_choices();
    assert!(
        choices
            .iter()
            .any(|p| p.name == "Poción de curación (Delthrak)")
    );
    for _ in 0..3 {
        let ev = state.apply(Action::ChooseRewardPotion {
            potion: "Poción de curación (Delthrak)".into(),
        });
        assert!(ev.iter().any(|e| matches!(e, Event::PotionFound { .. })));
    }
    assert!(state.pending_reward_potions.is_empty());
    let total_potions: usize = state
        .board
        .living_heroes()
        .iter()
        .map(|id| state.board.entity(*id).unwrap().potions.len())
        .sum();
    assert_eq!(total_potions, 3);
}

#[test]
fn delthrak_treasure_deck_has_two_extra_cards() {
    use rolegame::game::TreasureDeck;
    assert_eq!(TreasureDeck::full().remaining(), 25);
    assert_eq!(TreasureDeck::delthrak().remaining(), 27);
    let state = GameState::single_mission_with_heroes("maps/delthrak/mision01.txt", &[]).unwrap();
    assert_eq!(state.deck.remaining(), 27);
}

#[test]
fn m07_raptor_rescue_and_artifact_reward() {
    use rolegame::game::EffectContext;
    use rolegame::map::EffectTrigger;

    let mut board = Board::new(Map::load("maps/delthrak/mision07.txt").unwrap());
    let hero = hero_id(&board);
    let raptor = board
        .entities
        .iter()
        .find(|e| e.name() == "Raptor atrapado")
        .expect("falta el Raptor atrapado")
        .id;
    let rpos = board.entity(raptor).unwrap().position;
    // Colocamos al Héroe en una casilla ortogonalmente adyacente al Raptor.
    let adjacent = [(1, 0), (-1, 0), (0, 1), (0, -1)]
        .into_iter()
        .map(|(dx, dy)| Position::new(rpos.x + dx, rpos.y + dy))
        .find(|p| board.map.is_walkable(p.x, p.y) && board.entity_at(p.x, p.y).is_none())
        .unwrap();
    board.entity_mut(hero).unwrap().position = adjacent;
    let mut events = Vec::new();
    board.check_npc_rescues(hero, &mut events);
    assert!(board.has_effect_flag("raptor_liberado"));
    assert!(!events.is_empty());
    assert!(!board.entities.iter().any(|e| e.name() == "Raptor atrapado"));
    // Al caer Cadmila, el Raptor liberado entrega el Brazalete.
    let events = board.fire_effects(
        EffectTrigger::Kill,
        EffectContext {
            hero: Some(hero),
            dead_enemy_name: Some("Cadmila"),
            ..Default::default()
        },
    );
    assert!(events.iter().any(|e| matches!(e, Event::EffectMessage(_))));
    assert!(board.has_pending_effect());
    let resumed = board.resume_pending_effect();
    assert!(
        resumed
            .iter()
            .any(|e| matches!(e, Event::ArtifactFound { .. }))
    );
    assert!(
        board
            .entity(hero)
            .unwrap()
            .artifacts
            .iter()
            .any(|a| a == "brazalete_raptor")
    );
}

#[test]
fn m07_ranged_kill_rewards_raptor_bracelet_to_killer() {
    let make_board = || {
        let map = Map::parse(
            "[TILES]\n\
             #########\n\
             #1111222#\n\
             #1111222#\n\
             #########\n\
             [ENTITIES]\n\
             Hero, 1, 1, 1, Human, Mage, dagger, Bola de Fuego\n\
             Enemy, 5, 1, 2, Serpent, Minion, -, -, nombre=Cadmila la Serpiente\n\
             [EFFECT]\n\
             id = premio_raptor\n\
             trigger = matar\n\
             requiere = enemigo:Cadmila\n\
             requiere = flag:raptor_liberado\n\
             accion = artefacto:brazalete_raptor\n",
        )
        .unwrap();
        let board = Board::new(map);
        let hero = hero_id(&board);
        (board, hero)
    };

    // Muerte a distancia con hechizo: el asesino está en otra sala que Cadmila.
    let (mut board, hero) = make_board();
    board.effect_flags.insert("raptor_liberado".into());
    let cadmila = board
        .entities
        .iter()
        .find(|e| e.name().contains("Cadmila"))
        .unwrap()
        .id;
    assert_ne!(
        board.map.room_id_at(
            board.entity(hero).unwrap().position.x,
            board.entity(hero).unwrap().position.y
        ),
        board.map.room_id_at(
            board.entity(cadmila).unwrap().position.x,
            board.entity(cadmila).unwrap().position.y
        )
    );
    board.entity_mut(cadmila).unwrap().vitality.body = 1;
    let spell = board
        .entity(hero)
        .unwrap()
        .spells
        .iter()
        .position(|s| s.name == "Bola de Fuego")
        .expect("falta Bola de Fuego");
    let mut turn = turn_with(0);
    let mut dice = ScriptedDice::new(vec![]).with_d6([1, 1]);
    board.cast_spell(hero, spell, Some(cadmila), Some(&mut turn), &mut dice);
    board.remove_dead(&mut dice);
    assert!(
        board
            .entity(hero)
            .unwrap()
            .artifacts
            .iter()
            .any(|a| a == "brazalete_raptor"),
        "el Brazalete debe entregarse al Héroe que mata a Cadmila aunque esté en otra sala"
    );

    // Respaldo: si cadmila muere sin asesino registrado, un Héroe vivo recibe el premio.
    let (mut board, hero) = make_board();
    board.effect_flags.insert("raptor_liberado".into());
    let cadmila = board
        .entities
        .iter()
        .find(|e| e.name().contains("Cadmila"))
        .unwrap()
        .id;
    board.entity_mut(cadmila).unwrap().vitality.body = 0;
    let mut dice = ScriptedDice::new(vec![]);
    board.remove_dead(&mut dice);
    assert!(
        board
            .entity(hero)
            .unwrap()
            .artifacts
            .iter()
            .any(|a| a == "brazalete_raptor")
    );
}

#[test]
fn m16_sacrifice_is_not_revived_by_potions_or_elixir() {
    use rolegame::entity::shared::potion::{Potion, healing_potion};
    let map = Map::parse(
        "[TILES]\n\
         ########\n\
         #111111#\n\
         #111111#\n\
         ########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [RIFT]\n\
         spawn=1\n\
         clear=0\n",
    )
    .unwrap();
    // El mapa de prueba no tiene celdas Blocked: usamos el flujo real de M16.
    let mut state = GameState::from_missions(
        (1..=16)
            .map(|n| format!("maps/delthrak/mision{n:02}.txt"))
            .collect(),
        15,
        &[],
    )
    .unwrap();
    let hero = hero_id(&state.board);
    state.board.entity_mut(hero).unwrap().position = Position::new(12, 9);
    state
        .board
        .entity_mut(hero)
        .unwrap()
        .potions
        .push(healing_potion());
    state.board.entity_mut(hero).unwrap().potions.push(Potion {
        name: "Elixir de Vida".into(),
        description: String::new(),
        price: 0,
        effect: rolegame::entity::shared::PotionEffect::Revive,
    });
    state.turn = turn_with(4);
    let _ = state.apply(Action::Step(Direction::East));
    assert!(
        !state.board.living_heroes().contains(&hero),
        "el Héroe sacrificado no debe revivir con pociones"
    );
    let _ = map;
}

#[test]
fn path_relics_move_to_a_living_hero_when_the_carrier_dies() {
    use rolegame::game::EffectContext;
    use rolegame::map::EffectTrigger;

    let cases: &[(u32, &[&str])] = &[
        (11, &["Mapa gastado"]),
        (12, &["Tiara de la Gema"]),
        (13, &["Lirio Abisal"]),
        (14, &["Lirio Abisal"]),
        (15, &["Mapa gastado", "Lirio Abisal"]),
        (16, &["Tiara de la Gema", "Cráneo de Zafiros"]),
    ];
    for (n, expected) in cases {
        let map = Map::load(&format!("maps/delthrak/mision{n:02}.txt")).unwrap();
        let mut board = Board::new(map);
        let heroes: Vec<EntityId> = board
            .entities
            .iter()
            .filter(|e| e.is_hero())
            .map(|e| e.id)
            .collect();
        assert!(heroes.len() >= 2);
        let carrier = heroes[0];
        let other = heroes[1];
        board.fire_effects(
            EffectTrigger::Start,
            EffectContext {
                hero: Some(carrier),
                ..Default::default()
            },
        );
        for item in *expected {
            assert!(
                board
                    .entity(carrier)
                    .unwrap()
                    .keys
                    .iter()
                    .any(|k| k == item),
                "M{n}: el portador debe recibir {item}"
            );
        }

        board.entity_mut(carrier).unwrap().vitality.body = 0;
        let mut dice = ScriptedDice::new(vec![]);
        board.remove_dead(&mut dice);
        assert!(board.entity(carrier).is_none());
        for item in *expected {
            assert!(
                board.entity(other).unwrap().keys.iter().any(|k| k == item),
                "M{n}: {item} debe pasar a otro Héroe vivo"
            );
        }
    }
}

#[test]
fn m16_relic_carrier_death_allows_another_hero_to_complete_objective() {
    use rolegame::game::EffectContext;
    use rolegame::map::EffectTrigger;

    let map = Map::load("maps/delthrak/mision16.txt").unwrap();
    let mut board = Board::new(map);
    let heroes: Vec<EntityId> = board
        .entities
        .iter()
        .filter(|e| e.is_hero())
        .map(|e| e.id)
        .collect();
    let carrier = heroes[0];
    let other = heroes[1];
    board.fire_effects(
        EffectTrigger::Start,
        EffectContext {
            hero: Some(carrier),
            ..Default::default()
        },
    );
    board.entity_mut(carrier).unwrap().vitality.body = 0;
    let mut dice = ScriptedDice::new(vec![]);
    board.remove_dead(&mut dice);
    assert!(board.entity(carrier).is_none());

    board.entity_mut(other).unwrap().position = Position::new(13, 9);
    let mut turn = turn_with(4);
    board.use_objective(other, &mut turn);
    assert!(
        board.objective_met,
        "otro Héroe debe poder sellar la fisura tras morir el portador"
    );
    assert!(
        board
            .entities
            .iter()
            .filter(|e| e.is_enemy())
            .all(|e| !e.is_alive())
    );
}

#[test]
fn no_restore_transitions_reset_new_mission_stats() {
    use rolegame::game::MissionStats;

    let missions: Vec<String> = (1..=16)
        .map(|n| format!("maps/delthrak/mision{n:02}.txt"))
        .collect();
    let classes = vec!["Barbarian".to_string()];
    for (start, next) in [(10usize, 12u32), (12, 14), (14, 16)] {
        let mut state = GameState::from_missions(missions.clone(), start, &classes).unwrap();
        let hero = hero_id(&state.board);
        for e in state.board.entities.iter_mut() {
            if e.is_enemy() {
                e.vitality.body = 0;
            }
        }
        state.board.objective_met = true;
        let stairs = state.board.map.stairs();
        let (from, to) = (stairs[1], stairs[0]);
        state.board.entity_mut(hero).unwrap().position = Position::new(from.0, from.1);
        state.turn = turn_with(4);
        let dir = match (to.0 - from.0, to.1 - from.1) {
            (-1, 0) => Direction::West,
            (1, 0) => Direction::East,
            (0, -1) => Direction::North,
            (0, 1) => Direction::South,
            other => panic!("escaleras no adyacentes: {other:?}"),
        };
        let _ = state.apply(Action::Step(dir));
        assert!(
            state.missions[state.mission_index].ends_with(&format!("mision{next:02}.txt")),
            "debe avanzar a M{next}"
        );
        assert_eq!(
            state.stats,
            MissionStats::default(),
            "M{} no debe contaminar las estadísticas de M{next}",
            start + 1
        );
    }
}
