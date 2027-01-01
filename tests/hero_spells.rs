//! Hechizos de héroe corregidos contra las cartas actuales.

use rolegame::dice::{DiceFace, ScriptedDice};
use rolegame::entity::shared::spell;
use rolegame::entity::shared::weapon;
use rolegame::entity::{EntityId, EntityType, Position};
use rolegame::game::{Action, Board, Direction, Event, GameState};
use rolegame::map::Map;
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

fn hero_by_class(board: &Board, class: &str) -> EntityId {
    board
        .entities
        .iter()
        .find(|e| e.entity_type == EntityType::Hero && e.identity.class == class)
        .unwrap()
        .id
}

fn enemy_index(board: &Board, index: usize) -> EntityId {
    board
        .entities
        .iter()
        .filter(|e| e.entity_type == EntityType::Enemy)
        .nth(index)
        .unwrap()
        .id
}

fn give_spells(board: &mut Board, hero: EntityId, names: &[&str]) {
    let spells: Vec<_> = names
        .iter()
        .map(|n| spell::by_name(n).unwrap_or_else(|| panic!("falta {n}")))
        .collect();
    let entity = board.entity_mut(hero).unwrap();
    entity.spells = spells;
    entity.spell_used = vec![false; entity.spells.len()];
}

fn spell_index(board: &Board, hero: EntityId, name: &str) -> usize {
    board
        .entity(hero)
        .unwrap()
        .spells
        .iter()
        .position(|s| s.name == name)
        .unwrap_or_else(|| panic!("falta {name}"))
}

#[test]
fn frenar_deja_movimiento_1_y_penaliza_ataque_defensa_hasta_salir_de_los() {
    let map = Map::parse(
        "[TILES]\n\
         #########\n\
         #111#222#\n\
         #########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Elfo, dagger\n\
         Enemy, 3, 1, 1, Orc, Warrior, -\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_by_class(&board, "Elfo");
    let enemy = enemy_index(&board, 0);
    let atk0 = board.entity(enemy).unwrap().attack_dice();
    let def0 = board.entity(enemy).unwrap().defense_dice();
    give_spells(&mut board, hero, &["Frenar"]);
    let idx = spell_index(&board, hero, "Frenar");
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![]).with_fallback_d6(1);
    let events = board.cast_spell(hero, idx, Some(enemy), Some(&mut turn), &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::SpellCast { spell, .. } if spell == "Frenar"))
    );
    assert_eq!(board.entity(enemy).unwrap().movement_points(), 1);
    assert_eq!(board.entity(enemy).unwrap().attack_dice(), atk0 - 1);
    assert_eq!(board.entity(enemy).unwrap().defense_dice(), def0 - 1);

    // Al salir de la Línea de Visión del lanzador, Frenar termina.
    if let Some(hero_e) = board.entity_mut(hero) {
        hero_e.position = Position::new(6, 1);
    }
    board.expire_slows();
    let enemy_e = board.entity(enemy).unwrap();
    assert!(enemy_e.slowed_by.is_none());
    assert_eq!(enemy_e.movement_points(), enemy_e.fixed_movement);
    assert_eq!(enemy_e.attack_dice(), atk0);
    assert_eq!(enemy_e.defense_dice(), def0);
}

#[test]
fn fuego_hipnotico_afecta_a_todas_las_figuras_de_la_sala_segun_su_mente() {
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #1111#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Elfo, dagger\n\
         Enemy, 2, 1, 1, Goblin, Minion, -\n\
         Enemy, 3, 1, 1, Orc, Warrior, -\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_by_class(&board, "Elfo");
    let goblin = enemy_index(&board, 0);
    let orc = enemy_index(&board, 1);
    give_spells(&mut board, hero, &["Fuego Hipnótico"]);
    let idx = spell_index(&board, hero, "Fuego Hipnótico");
    let mut turn = turn_with(6);
    // Goblin Mente 1 con dado 2 -> paralizado; Orc Mente 2 con dado 1 -> no.
    let mut dice = ScriptedDice::new(vec![]).with_d6(vec![2, 1]);
    let events = board.cast_spell(hero, idx, Some(hero), Some(&mut turn), &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::SpellCast { spell, .. } if spell == "Fuego Hipnótico"))
    );
    assert_eq!(board.entity(goblin).unwrap().paralyzed_turns, 3);
    assert_eq!(board.entity(orc).unwrap().paralyzed_turns, 0);
    assert_eq!(board.entity(goblin).unwrap().defense_dice(), 0);
    assert_eq!(board.entity(hero).unwrap().paralyzed_turns, 0);
}

#[test]
fn regresion_no_gasta_la_accion_y_repite_el_turno_del_objetivo() {
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #1111#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Elfo, dagger\n\
         Hero, 2, 1, 1, Human, Barbarian, broad_sword\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let elf = hero_by_class(&board, "Elfo");
    let barbarian = hero_by_class(&board, "Barbarian");
    give_spells(&mut board, elf, &["Regresión"]);
    let idx = spell_index(&board, elf, "Regresión");
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![]);
    let events = board.cast_spell(elf, idx, Some(barbarian), Some(&mut turn), &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::SpellCast { spell, .. } if spell == "Regresión"))
    );
    assert!(board.entity(barbarian).unwrap().time_stop);
    assert!(!turn.action_taken, "Regresión no cuenta como acción");
    assert!(board.entity(elf).unwrap().spell_used[idx]);
}

#[test]
fn imagen_doble_tira_dado_rojo_y_con_1_3_absorbe_el_ataque() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Elfo, dagger\n\
         Enemy, 2, 1, 1, Orc, Warrior, -\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_by_class(&board, "Elfo");
    let enemy = enemy_index(&board, 0);
    give_spells(&mut board, hero, &["Imagen Doble"]);
    let idx = spell_index(&board, hero, "Imagen Doble");
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![]).with_d6(vec![2, 5]);
    board.cast_spell(hero, idx, Some(hero), Some(&mut turn), &mut dice);
    assert!(board.entity(hero).unwrap().mirror_image);
    let body = board.entity(hero).unwrap().vitality.body;
    let mut dice = ScriptedDice::new(vec![])
        .with_fallback_face(DiceFace::Skull)
        .with_d6(vec![2, 5]);
    let events = board.attack_action(enemy, hero, None, &mut dice);
    assert_eq!(
        board.entity(hero).unwrap().vitality.body,
        body,
        "1-3: la imagen recibe el ataque"
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::DungeonRedRoll { .. }))
    );
    let events = board.attack_action(enemy, hero, None, &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::AttackResolved { damage, .. } if *damage > 0))
    );
    assert!(
        board.entity(hero).unwrap().vitality.body < body,
        "4-6: el ataque alcanza al Héroe"
    );
    assert!(
        board.entity(hero).unwrap().mirror_image,
        "la imagen no desaparece hasta no ver monstruos"
    );
}

#[test]
fn sueno_profundo_solo_1_a_3_mente_y_duerme_hasta_el_turno_de_zargon() {
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #1111#\n\
         #1111#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Elfo, dagger\n\
         Enemy, 1, 2, 1, Orc, Warrior, -\n\
         Enemy, 2, 1, 1, Gargoyle, Monster, -\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_by_class(&board, "Elfo");
    let orc = enemy_index(&board, 0);
    let gargoyle = enemy_index(&board, 1);
    give_spells(&mut board, hero, &["Sueño Profundo"]);
    let idx = spell_index(&board, hero, "Sueño Profundo");
    // Gárgola Mente 4: fuera del límite 1-3.
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![]);
    let garg_mind = board.entity(gargoyle).unwrap().vitality.mind;
    let events = board.cast_spell(hero, idx, Some(gargoyle), Some(&mut turn), &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Info(t) if t.contains("1 a 3"))),
        "mind={garg_mind} events={events:?}"
    );
    assert!(!board.entity(gargoyle).unwrap().sleeping);
    assert!(!board.entity(hero).unwrap().spell_used[idx]);

    let mut turn = turn_with(6);
    let events = board.cast_spell(hero, idx, Some(orc), Some(&mut turn), &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::SpellCast { spell, .. } if spell == "Sueño Profundo"))
    );
    assert!(board.entity(orc).unwrap().sleeping && board.entity(orc).unwrap().deep_sleep);
    if let Some(e) = board.entity_mut(orc) {
        e.vitality.body = 10;
        e.vitality.max_body = 10;
    }
    // No puede defender mientras duerme.
    let mut dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull);
    let mut turn = turn_with(6);
    let events = board.attack_action(hero, orc, Some(&mut turn), &mut dice);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::AttackResolved {
            defense_blocks: 0,
            defense_faces,
            ..
        } if defense_faces.is_empty()
    )));
    // Al comenzar el turno de Zargon despierta y puede actuar.
    let mut dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::BlackShield);
    board.enemy_turn(&mut dice);
    let orc_e = board.entity(orc).unwrap();
    assert!(!orc_e.sleeping && !orc_e.deep_sleep);
}

#[test]
fn desaparecer_bloquea_acciones_y_termina_con_9_o_mas_en_movimiento() {
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #1^11#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Elfo, dagger\n\
         Enemy, 4, 1, 1, Goblin, Minion, -\n",
    )
    .unwrap();
    let mut game =
        GameState::with_dice(map, Box::new(ScriptedDice::new(vec![]).with_d6(vec![6, 6])));
    let hero = game.current_hero_id().unwrap();
    {
        let e = game.board.entity_mut(hero).unwrap();
        e.spells = vec![spell::by_name("Desaparecer").unwrap()];
        e.spell_used = vec![false];
    }
    game.apply(Action::Cast {
        spell: 0,
        target: Some(hero),
    });
    game.apply(Action::ResolveCard);
    assert!(game.board.entity(hero).unwrap().vanish_active);
    // No puede atacar.
    let enemy = game.board.living_enemies()[0];
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![]);
    let events = game
        .board
        .attack_action(hero, enemy, Some(&mut turn), &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Blocked { reason, .. } if reason.contains("Desaparecer")))
    );
    // No activa la trampa al moverse.
    let mut dice = ScriptedDice::new(vec![]).with_d6(vec![5, 5]);
    let events = game
        .board
        .move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::TrapTriggered { .. }))
    );
    assert_eq!(
        game.board.entity(hero).unwrap().position,
        Position::new(2, 1)
    );
    // 9 o más en la tirada de movimiento rompe Desaparecer.
    game.apply(Action::RollMove { faces: vec![5, 5] });
    assert!(!game.board.entity(hero).unwrap().vanish_active);
}

#[test]
fn atraves_de_la_roca_puede_lanzarse_sobre_otro_heroe() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Elfo, dagger\n\
         Hero, 2, 1, 1, Human, Barbarian, broad_sword\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let elf = hero_by_class(&board, "Elfo");
    let barbarian = hero_by_class(&board, "Barbarian");
    give_spells(&mut board, elf, &["A Través de la Roca"]);
    let idx = spell_index(&board, elf, "A Través de la Roca");
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![]);
    board.cast_spell(elf, idx, Some(barbarian), Some(&mut turn), &mut dice);
    assert!(board.entity(barbarian).unwrap().phase_walls);
    assert!(!board.entity(elf).unwrap().phase_walls);
    assert!(turn.action_taken);
}

#[test]
fn valentia_se_rompe_sin_monstruos_en_linea_de_vision() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #111#2#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Mago, dagger\n\
         Enemy, 2, 1, 1, Goblin, Minion, -\n",
    )
    .unwrap();
    let mut game = GameState::with_dice(map, Box::new(ScriptedDice::new(vec![])));
    let hero = game.current_hero_id().unwrap();
    {
        let e = game.board.entity_mut(hero).unwrap();
        e.spells = vec![spell::by_name("Valentía").unwrap()];
        e.spell_used = vec![false];
    }
    game.apply(Action::Cast {
        spell: 0,
        target: Some(hero),
    });
    game.apply(Action::ResolveCard);
    assert_eq!(game.board.entity(hero).unwrap().valour, 2);
    // Oculta al monstruo (fuera de la línea de visión, en un muro) y termina turno.
    let enemy = game.board.living_enemies()[0];
    if let Some(e) = game.board.entity_mut(enemy) {
        e.position = Position::new(5, 1);
    }
    game.apply(Action::EndTurn);
    assert_eq!(game.board.entity(hero).unwrap().valour, 0);
}

#[test]
fn madera_torcida_inutiliza_armas_de_madera() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Elfo, dagger\n\
         Enemy, 2, 1, 1, Orc, Warrior, -\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_by_class(&board, "Elfo");
    let enemy = enemy_index(&board, 0);
    if let Some(e) = board.entity_mut(enemy) {
        e.weapon = Some(weapon::arco_elfico());
        e.combat.attack = 2;
    }
    give_spells(&mut board, hero, &["Madera Torcida"]);
    let idx = spell_index(&board, hero, "Madera Torcida");
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![]);
    board.cast_spell(hero, idx, Some(enemy), Some(&mut turn), &mut dice);
    let enemy_e = board.entity(enemy).unwrap();
    assert!(enemy_e.weapon.is_none());
    assert_eq!(enemy_e.combat.attack, 1);
}

#[test]
fn genio_puede_abrir_una_puerta_cerrada() {
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #1111#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Elfo, dagger\n\
         [DOORS]\n\
         3, 1, E\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_by_class(&board, "Elfo");
    give_spells(&mut board, hero, &["Genio"]);
    let idx = spell_index(&board, hero, "Genio");
    assert_eq!(board.entity(hero).unwrap().spells[idx].name, "Genio");
    let mut turn = turn_with(6);
    let events = board.cast_genie_door(hero, 3, 1, 0, &mut turn);
    assert!(events.iter().any(|e| matches!(e, Event::DoorOpened { .. })));
    assert!(board.map.doors[0].open);
    assert!(board.entity(hero).unwrap().spell_used[idx]);
    assert!(turn.action_taken);
}

#[test]
fn cuento_inspirador_se_recupera_con_2_escudos_blancos_de_otro_heroe() {
    let map = Map::parse(
        "[TILES]\n\
         #########\n\
         #1111111#\n\
         #########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Bard, rapier\n\
         Hero, 4, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 5, 1, 1, Orc, Warrior, -\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let bard = hero_by_class(&board, "Bard");
    let barbarian = hero_by_class(&board, "Barbarian");
    let orc = enemy_index(&board, 0);
    // Mover al bárbaro junto al orco para que sea atacado.
    if let Some(e) = board.entity_mut(barbarian) {
        e.position = Position::new(4, 1);
    }
    if let Some(e) = board.entity_mut(orc) {
        e.position = Position::new(5, 1);
    }
    give_spells(&mut board, bard, &["Cuento Inspirador"]);
    // Marcar Cuento como usado.
    if let Some(e) = board.entity_mut(bard) {
        e.spell_used[0] = true;
    }
    let mut dice = ScriptedDice::new(vec![
        DiceFace::Skull,
        DiceFace::Skull,
        DiceFace::Skull,
        DiceFace::WhiteShield,
        DiceFace::WhiteShield,
    ])
    .with_fallback_face(DiceFace::WhiteShield);
    let events = board.attack_action(orc, barbarian, None, &mut dice);
    assert!(board.entity(bard).is_some_and(|e| !e.spell_used[0]));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Info(t) if t.contains("Cuento Inspirador")))
    );
}

#[test]
fn forma_demoniaca_se_recupera_al_matar_a_un_monstruo() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Warlock, wand\n\
         Enemy, 2, 1, 1, Goblin, Minion, -\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_by_class(&board, "Warlock");
    let enemy = enemy_index(&board, 0);
    give_spells(&mut board, hero, &["Forma Demoníaca"]);
    if let Some(e) = board.entity_mut(hero) {
        e.spell_used[0] = true;
    }
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull, DiceFace::Skull, DiceFace::Skull])
        .with_fallback_face(DiceFace::Skull);
    let mut turn = turn_with(6);
    let events = board.attack_action(hero, enemy, Some(&mut turn), &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::AttackResolved { killed: true, .. }))
    );
    assert!(board.entity(hero).is_some_and(|e| !e.spell_used[0]));
}

#[test]
fn cambio_de_forma_solo_suma_ataque_contra_adyacente_y_se_recupera_al_maximo() {
    let map = Map::parse(
        "[TILES]\n\
         #########\n\
         #1111111#\n\
         #########\n\
         [ENTITIES]\n\
         Hero, 4, 1, 1, Human, Druid, bow\n\
         Enemy, 5, 1, 1, Goblin, Minion, -\n\
         Enemy, 1, 1, 1, Orc, Warrior, -\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let druid = hero_by_class(&board, "Druid");
    let adjacent = enemy_index(&board, 0);
    let distant = enemy_index(&board, 1);
    give_spells(&mut board, druid, &["Cambio de Forma"]);
    let idx = spell_index(&board, druid, "Cambio de Forma");
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![]);
    board.cast_spell(druid, idx, Some(druid), Some(&mut turn), &mut dice);
    assert!(board.entity(druid).unwrap().bear_form);
    assert_eq!(board.entity(druid).unwrap().defense_dice(), 3);
    assert_eq!(
        board.entity(druid).unwrap().attack_dice(),
        2,
        "sin arma: no lleva el +1 global"
    );
    let mut dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull);
    let mut attack_turn = turn_with(6);
    let events = board.attack_action(druid, adjacent, Some(&mut attack_turn), &mut dice);
    let adjacent_dice = events
        .iter()
        .find_map(|e| match e {
            Event::AttackResolved { attack_dice, .. } => Some(*attack_dice),
            _ => None,
        })
        .unwrap();
    assert_eq!(adjacent_dice, 3, "2 del arco + 1 por Monstruo adyacente");
    let mut dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull);
    let mut attack_turn = turn_with(6);
    let events = board.attack_action(druid, distant, Some(&mut attack_turn), &mut dice);
    let distant_dice = events
        .iter()
        .find_map(|e| match e {
            Event::AttackResolved { attack_dice, .. } => Some(*attack_dice),
            _ => None,
        })
        .unwrap();
    assert_eq!(
        distant_dice, 2,
        "a distancia no aplica el +1 de forma de oso"
    );

    // Al volver a PC máximos se recupera Cambio de Forma.
    if let Some(e) = board.entity_mut(druid) {
        e.vitality.body = e.vitality.max_body.saturating_sub(1);
        e.heal(1);
        assert!(!e.spell_used[idx]);
    }
}

#[test]
fn hada_puede_curar_2_pc_a_otro_heroe() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Druid, dagger\n\
         Hero, 2, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 5, 1, 1, Orc, Warrior, -\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let druid = hero_by_class(&board, "Druid");
    let barbarian = hero_by_class(&board, "Barbarian");
    if let Some(e) = board.entity_mut(barbarian) {
        e.vitality.body = 4;
    }
    give_spells(&mut board, druid, &["Hada"]);
    let idx = spell_index(&board, druid, "Hada");
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![]);
    let events = board.cast_spell(druid, idx, Some(barbarian), Some(&mut turn), &mut dice);
    assert_eq!(board.entity(barbarian).unwrap().vitality.body, 6);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::SpellCast { spell, .. } if spell == "Hada"))
    );
}

#[test]
fn alas_oscuras_anula_dano_y_teletransporta_automaticamente() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 2, 1, 1, Human, Warlock, wand\n\
         Enemy, 1, 1, 1, Orc, Warrior, -\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_by_class(&board, "Warlock");
    let orc = enemy_index(&board, 0);
    give_spells(&mut board, hero, &["Alas Oscuras"]);
    let before_body = board.entity(hero).unwrap().vitality.body;
    let before_pos = board.entity(hero).unwrap().position;
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull; 3]).with_fallback_face(DiceFace::Skull);
    let events = board.attack_action(orc, hero, None, &mut dice);
    let after = board.entity(hero).unwrap();
    assert_eq!(
        after.vitality.body, before_body,
        "Alas Oscuras anula el daño"
    );
    assert!(
        after.spell_used[0],
        "la reacción consume el uso de la misión"
    );
    assert_ne!(
        after.position, before_pos,
        "debe teletransportarse a una casilla visible"
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Info(t) if t.contains("Alas Oscuras")))
    );
}

#[test]
fn justicia_de_sigmar_caduca_al_no_ver_enemigos_o_salir_de_la_sala() {
    let map = Map::parse(
        "[TILES]\n\
         #########\n\
         #111#222#\n\
         #########\n\
         [ENTITIES]\n\
         Hero, 3, 1, 1, Human, WarriorPriest, war_hammer\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 1, Goblin, Minion, -\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let priest = hero_by_class(&board, "WarriorPriest");
    let barbarian = hero_by_class(&board, "Barbarian");
    let enemy = enemy_index(&board, 0);
    give_spells(&mut board, priest, &["Justicia de Sigmar"]);
    let idx = spell_index(&board, priest, "Justicia de Sigmar");
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![]);
    board.cast_spell(priest, idx, Some(priest), Some(&mut turn), &mut dice);
    assert!(board.entity(priest).unwrap().sigmar_attack);
    assert!(board.entity(barbarian).unwrap().sigmar_attack);
    board.refresh_sigmar_buffs();
    assert!(
        board.entity(barbarian).unwrap().sigmar_attack,
        "sigue viendo al enemigo"
    );
    // El bárbaro sale de la sala del sacerdote.
    if let Some(e) = board.entity_mut(barbarian) {
        e.position = Position::new(6, 1);
    }
    board.refresh_sigmar_buffs();
    assert!(!board.entity(barbarian).unwrap().sigmar_attack);
    assert!(board.entity(priest).unwrap().sigmar_attack);
    // Muere el único enemigo visible: caduca también para el sacerdote.
    if let Some(e) = board.entity_mut(enemy) {
        e.vitality.body = 0;
    }
    board.refresh_sigmar_buffs();
    assert!(!board.entity(priest).unwrap().sigmar_attack);
}

#[test]
fn caballero_ignora_la_ralentizacion_de_armadura_pesada() {
    use rolegame::entity::hero::new_hero;
    let pos = Position::new(1, 1);
    let mut knight = new_hero("Human", "Knight", None, pos, 1);
    knight.armor_items.push("plate".into());
    assert!(knight.has_plate());
    assert!(
        !knight.armor_slows_movement(),
        "el Caballero no se ralentiza"
    );
    let mut barbarian = new_hero("Human", "Barbarian", None, pos, 1);
    barbarian.armor_items.push("plate".into());
    assert!(
        barbarian.armor_slows_movement(),
        "otros héroes sí se ralentizan"
    );
}

#[test]
fn parada_con_escudo_del_caballero_se_dispara_al_sufrir_dano_un_aliado() {
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #1111#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Knight, short_sword\n\
         Hero, 2, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 3, 1, 1, Orc, Warrior, -\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let knight = hero_by_class(&board, "Knight");
    let barbarian = hero_by_class(&board, "Barbarian");
    let orc = enemy_index(&board, 0);
    // El caballero empieza con escudo y Parada con Escudo sin usar.
    assert!(
        board
            .entity(knight)
            .unwrap()
            .armor_items
            .iter()
            .any(|a| a == "shield")
    );
    let body = board.entity(barbarian).unwrap().vitality.body;
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull; 3]).with_fallback_face(DiceFace::Skull);
    let events = board.attack_action(orc, barbarian, None, &mut dice);
    assert_eq!(board.entity(barbarian).unwrap().vitality.body, body);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Info(t) if t.contains("Parada con Escudo")))
    );
    let used = board
        .entity(knight)
        .unwrap()
        .spells
        .iter()
        .position(|s| s.name == "Parada con Escudo")
        .map(|i| board.entity(knight).unwrap().spell_used[i])
        .unwrap();
    assert!(used, "la parada queda consumida");
}

#[test]
fn picara_puede_comprar_espada_corta_y_druida_no_hierro_frio() {
    use rolegame::entity::hero::new_hero;
    use rolegame::game::shop;
    let pos = Position::new(1, 1);
    let mut rogue = new_hero("Human", "Rogue", None, pos, 1);
    rogue.gold = 1000;
    let sword = shop::find("short_sword").unwrap();
    assert!(shop::apply_purchase(&mut rogue, &sword).is_ok());
    let mut druid = new_hero("Human", "Druid", None, pos, 1);
    druid.gold = 1000;
    let iron = shop::armor_item("hierro_frio").unwrap();
    assert!(shop::apply_purchase(&mut druid, &iron).is_err());
}

#[test]
fn bardo_ligero_no_suma_defensa_con_armadura_de_hierro_frio() {
    use rolegame::entity::hero::new_hero;
    let mut bard = new_hero("Human", "Bard", None, Position::new(1, 1), 1);
    let base = bard.defense_dice();
    bard.armor_items.push("hierro_frio".into());
    // +2 de Armadura de Hierro Frío, sin el +1 de Ligero.
    assert_eq!(bard.defense_dice(), base + 1);
}

#[test]
fn barbara_se_normaliza_a_barbarian() {
    use rolegame::entity::hero::new_hero;
    use rolegame::entity::hero::normalize_class;
    assert_eq!(normalize_class("Bárbara"), "Barbarian");
    let barbara = new_hero("Human", "Bárbara", None, Position::new(1, 1), 1);
    assert_eq!(barbara.identity.class, "Barbarian");
    assert_eq!(barbara.vitality.max_body, 8);
}

#[test]
fn restauracion_divina_deja_elegir_cuerpo_o_mente_a_cada_heroe_de_la_sala() {
    let map = Map::parse(
        "[TILES]\n\
         #########\n\
         #111#222#\n\
         #########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, WarriorPriest, war_hammer\n\
         Hero, 2, 1, 1, Human, Barbarian, broad_sword\n\
         Hero, 5, 1, 2, Human, Dwarf, short_sword\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let priest = hero_by_class(&board, "WarriorPriest");
    let ally = hero_by_class(&board, "Barbarian");
    let other = hero_by_class(&board, "Dwarf");
    let (priest_body_max, priest_mind_max, ally_body_max, ally_mind_max) = {
        let p = board.entity(priest).unwrap();
        let a = board.entity(ally).unwrap();
        (
            p.vitality.max_body,
            p.vitality.max_mind,
            a.vitality.max_body,
            a.vitality.max_mind,
        )
    };
    if let Some(e) = board.entity_mut(priest) {
        e.vitality.body = priest_body_max - 1;
        e.vitality.mind = priest_mind_max - 1;
    }
    if let Some(e) = board.entity_mut(ally) {
        e.vitality.body = ally_body_max - 1;
        e.vitality.mind = ally_mind_max;
    }
    let other_body_before = {
        let e = board.entity_mut(other).unwrap();
        e.vitality.body = e.vitality.max_body - 1;
        e.vitality.body
    };
    give_spells(&mut board, priest, &["Restauración Divina"]);
    let idx = spell_index(&board, priest, "Restauración Divina");
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![]);
    let choices = vec![(priest, true), (ally, false), (other, false)];
    let events = board.cast_spell_restore(priest, idx, &choices, Some(&mut turn), &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::SpellCast { spell, text, .. } if spell == "Restauración Divina" && text.contains("Mente") && text.contains("Cuerpo")))
    );
    let p = board.entity(priest).unwrap();
    assert_eq!(p.vitality.mind, priest_mind_max, "el sacerdote elige Mente");
    assert_eq!(p.vitality.body, priest_body_max - 1, "su Cuerpo no cambia");
    let a = board.entity(ally).unwrap();
    assert_eq!(a.vitality.body, ally_body_max, "el aliado elige Cuerpo");
    assert_eq!(a.vitality.mind, ally_mind_max);
    assert_eq!(
        board.entity(other).unwrap().vitality.body,
        other_body_before,
        "un héroe de otra habitación no se ve afectado"
    );
    assert!(turn.action_taken);
}

#[test]
fn luz_purificadora_reparte_dano_entre_enemigos_visibles_y_no_muertos_sin_defensa() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 2, 2, 1, Human, WarriorPriest, war_hammer\n\
         Enemy, 1, 2, 1, Orc, Warrior, -\n\
         Enemy, 4, 2, 1, Zombie, Minion, -\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let priest = hero_by_class(&board, "WarriorPriest");
    let orc = enemy_index(&board, 0);
    let zombie = enemy_index(&board, 1);
    if let Some(e) = board.entity_mut(orc) {
        e.vitality.max_body = 5;
        e.vitality.body = 5;
    }
    if let Some(e) = board.entity_mut(zombie) {
        e.vitality.max_body = 5;
        e.vitality.body = 5;
    }
    give_spells(&mut board, priest, &["Luz purificadora"]);
    let idx = spell_index(&board, priest, "Luz purificadora");
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![DiceFace::BlackShield, DiceFace::BlackShield]);

    // Un reparto que no suma 3 no gasta la acción.
    let bad = board.cast_spell_light(
        priest,
        idx,
        &[(orc, 1), (zombie, 1)],
        Some(&mut turn),
        &mut dice,
    );
    assert!(
        bad.iter()
            .any(|e| matches!(e, Event::Info(t) if t.contains("exactamente 3")))
    );
    assert!(!turn.action_taken);

    // 2 al orco (se defiende con 2 dados negros y bloquea todo) y 1 al
    // zombi (no-muerto: no tira defensa, aunque hubiera escudos disponibles).
    let events = board.cast_spell_light(
        priest,
        idx,
        &[(orc, 2), (zombie, 1)],
        Some(&mut turn),
        &mut dice,
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::SpellCast { spell, .. } if spell == "Luz purificadora"))
    );
    assert_eq!(board.entity(orc).unwrap().vitality.body, 5);
    assert_eq!(
        board.entity(zombie).unwrap().vitality.body,
        4,
        "el no-muerto recibe el daño sin defenderse"
    );
    assert!(turn.action_taken);
}

#[test]
fn victory_modal_draws_body_below_header() {
    // Regresión de maquetación: el cuerpo del modal de victoria no debe
    // comenzar encima de la línea dorada de cabecera.
    let source = include_str!("../src/gfx/modals.rs");
    assert!(source.contains("area.y + 26.0"));
    assert!(source.contains("let mut y = area.y + 58.0;"));
}

#[test]
fn hada_permite_curar_al_propio_druida_o_buscar_de_forma_explicita() {
    let make_map = || {
        Map::parse(
            "[TILES]\n\
             #######\n\
             #11111#\n\
             #######\n\
             [ENTITIES]\n\
             Hero, 1, 1, 1, Human, Druid, dagger\n\
             [DOORS]\n\
             3, 1, E, secreta",
        )
        .unwrap()
    };
    // Curar 2 PC al propio Druida (antes solo se podía curar a otro Héroe).
    let mut board = Board::new(make_map());
    let druid = hero_by_class(&board, "Druid");
    give_spells(&mut board, druid, &["Hada"]);
    let idx = spell_index(&board, druid, "Hada");
    if let Some(e) = board.entity_mut(druid) {
        e.vitality.body = 4;
    }
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![]);
    let events = board.cast_spell_fairy(
        druid,
        idx,
        rolegame::game::event::FairyAction::Heal(druid),
        Some(&mut turn),
        &mut dice,
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::SpellCast { spell, .. } if spell == "Hada"))
    );
    assert_eq!(board.entity(druid).unwrap().vitality.body, 6);
    assert!(
        board.map.doors[0].secret,
        "curar no debe revelar la puerta secreta"
    );

    // Elegir Buscar revela las puertas secretas visibles y no cura.
    let mut board = Board::new(make_map());
    let druid = hero_by_class(&board, "Druid");
    give_spells(&mut board, druid, &["Hada"]);
    let idx = spell_index(&board, druid, "Hada");
    if let Some(e) = board.entity_mut(druid) {
        e.vitality.body = 4;
    }
    let mut turn = turn_with(6);
    let events = board.cast_spell_fairy(
        druid,
        idx,
        rolegame::game::event::FairyAction::Search,
        Some(&mut turn),
        &mut dice,
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::SpellCast { spell, .. } if spell == "Hada"))
    );
    assert!(!board.map.doors[0].secret);
    assert_eq!(board.entity(druid).unwrap().vitality.body, 4);
}

#[test]
fn regresion_deshace_el_turno_del_heroe_y_lo_repite() {
    let map = Map::parse(
        "[TILES]\n\
         #########\n\
         #1111#22#\n\
         #1111#22#\n\
         #########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Elfo, dagger\n\
         Enemy, 7, 1, 2, Goblin, Minion, -\n",
    )
    .unwrap();
    let mut game = GameState::with_dice(map, Box::new(ScriptedDice::new(vec![])));
    let elf = game.current_hero_id().unwrap();
    let max_body = game.board.entity(elf).unwrap().vitality.max_body;
    {
        let e = game.board.entity_mut(elf).unwrap();
        e.spells = vec![spell::by_name("Regresión").unwrap()];
        e.spell_used = vec![false];
    }
    // Fuerza un nuevo turno del Elfo para que la instantánea de Regresión
    // incluya ya el hechizo preparado.
    game.apply(Action::EndTurn);
    assert_eq!(game.current_hero_id(), Some(elf));
    game.apply(Action::Cast {
        spell: 0,
        target: Some(elf),
    });
    game.apply(Action::ResolveCard);
    assert!(game.board.entity(elf).unwrap().regression_pending);
    // Simula resultados del turno: se mueve y pierde PC.
    game.turn.pending_move = None;
    game.turn.movement_total = 8;
    game.turn.movement_remaining = 8;
    game.apply(Action::Step(Direction::East));
    assert_eq!(
        game.board.entity(elf).unwrap().position,
        Position::new(2, 1)
    );
    game.board.entity_mut(elf).unwrap().vitality.body = 1;
    let events = game.apply(Action::EndTurn);
    // Todos los resultados del primer turno se cancelan y repite turno.
    let after = game.board.entity(elf).unwrap();
    assert_eq!(after.position, Position::new(1, 1));
    assert_eq!(after.vitality.body, max_body);
    assert_eq!(game.current_hero_id(), Some(elf));
    assert!(after.spell_used[0], "Regresión sigue consumida");
    assert!(!after.regression_pending && !after.time_stop);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::TurnEnded { hero, .. } if *hero == elf))
    );
}

#[test]
fn desaparecer_evita_ataques_enemigos_y_se_puede_cancelar() {
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #1111#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 2, 1, 1, Human, Elfo, dagger\n\
         Enemy, 3, 1, 1, Orc, Warrior, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_by_class(&board, "Elfo");
    let enemy = enemy_index(&board, 0);
    give_spells(&mut board, hero, &["Desaparecer"]);
    let idx = spell_index(&board, hero, "Desaparecer");
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![]);
    board.cast_spell(hero, idx, Some(hero), Some(&mut turn), &mut dice);
    assert!(board.entity(hero).unwrap().vanish_active);
    assert!(
        !board.can_attack(enemy, hero),
        "un Monstruo no puede atacar a un Héroe desaparecido"
    );
    let body = board.entity(hero).unwrap().vitality.body;
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull; 4]).with_fallback_face(DiceFace::Skull);
    let events = board.attack_action(enemy, hero, None, &mut dice);
    assert_eq!(board.entity(hero).unwrap().vitality.body, body);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Info(t) if t.contains("Desaparecer")))
    );
    // Cancelación voluntaria por parte del Héroe.
    let events = board.cancel_vanish(hero);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Info(t) if t.contains("cancela Desaparecer")))
    );
    assert!(!board.entity(hero).unwrap().vanish_active);
    assert!(board.can_attack(enemy, hero));
}

#[test]
fn dormir_puede_romperse_de_inmediato_con_un_seis() {
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #1111#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Elfo, dagger\n\
         Enemy, 3, 1, 1, Orc, Warrior, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_by_class(&board, "Elfo");
    let enemy = enemy_index(&board, 0);
    give_spells(&mut board, hero, &["Dormir"]);
    let idx = spell_index(&board, hero, "Dormir");
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![]).with_fallback_d6(6);
    let events = board.cast_spell(hero, idx, Some(enemy), Some(&mut turn), &mut dice);
    assert!(!board.entity(enemy).unwrap().sleeping);
    assert!(
        events.iter().any(
            |e| matches!(e, Event::SpellCast { text, .. } if text.contains("resiste el sueño"))
        )
    );
    assert!(board.entity(hero).unwrap().spell_used[idx]);
}

#[test]
fn atraves_de_la_roca_y_niebla_siguen_activos_al_empezar_el_turno_del_objetivo() {
    let make_map = || {
        Map::parse(
            "[TILES]\n\
             #########\n\
             #1111#22#\n\
             #1111#22#\n\
             #########\n\
             [ENTITIES]\n\
             Hero, 1, 1, 1, Human, Elfo, dagger\n\
             Hero, 2, 2, 1, Human, Barbarian, broad_sword\n\
             Enemy, 7, 1, 2, Goblin, Minion, -",
        )
        .unwrap()
    };
    // A Través de la Roca sobre otro Héroe.
    let mut game = GameState::with_dice(make_map(), Box::new(ScriptedDice::new(vec![])));
    let elf = game.current_hero_id().unwrap();
    let barbarian = hero_by_class(&game.board, "Barbarian");
    {
        let e = game.board.entity_mut(elf).unwrap();
        e.spells = vec![spell::by_name("A Través de la Roca").unwrap()];
        e.spell_used = vec![false];
    }
    game.apply(Action::Cast {
        spell: 0,
        target: Some(barbarian),
    });
    game.apply(Action::ResolveCard);
    assert!(game.board.entity(barbarian).unwrap().phase_walls);
    game.apply(Action::EndTurn);
    assert_eq!(game.current_hero_id(), Some(barbarian));
    assert!(
        game.board.entity(barbarian).unwrap().phase_walls,
        "A Través de la Roca debe durar hasta su siguiente movimiento"
    );

    // Niebla sobre otro Héroe.
    let mut game = GameState::with_dice(make_map(), Box::new(ScriptedDice::new(vec![])));
    let elf = game.current_hero_id().unwrap();
    let barbarian = hero_by_class(&game.board, "Barbarian");
    {
        let e = game.board.entity_mut(elf).unwrap();
        e.spells = vec![spell::by_name("Niebla").unwrap()];
        e.spell_used = vec![false];
    }
    game.apply(Action::Cast {
        spell: 0,
        target: Some(barbarian),
    });
    game.apply(Action::ResolveCard);
    game.apply(Action::EndTurn);
    assert_eq!(game.current_hero_id(), Some(barbarian));
    assert!(
        game.board.entity(barbarian).unwrap().fog,
        "Niebla debe seguir activa en el turno del objetivo"
    );
}

#[test]
fn rafaga_dobla_la_tirada_pendiente_si_se_lanza_antes_de_mover() {
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #1111#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Elfo, dagger\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_by_class(&board, "Elfo");
    give_spells(&mut board, hero, &["Ráfaga"]);
    let idx = spell_index(&board, hero, "Ráfaga");
    let mut turn = turn_with(6);
    turn.pending_move = Some(2);
    let mut dice = ScriptedDice::new(vec![]);
    board.cast_spell(hero, idx, Some(hero), Some(&mut turn), &mut dice);
    assert_eq!(turn.pending_move, Some(4));
    assert!(!board.entity(hero).unwrap().double_move);
}

#[test]
fn alas_oscuras_no_se_dispara_con_dano_de_trampa() {
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #1^11#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Warlock, wand\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_by_class(&board, "Warlock");
    give_spells(&mut board, hero, &["Alas Oscuras"]);
    let body = board.entity(hero).unwrap().vitality.body;
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull]).with_fallback_face(DiceFace::Skull);
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    let after = board.entity(hero).unwrap();
    assert_eq!(after.vitality.body, body - 1);
    assert!(!after.spell_used[0]);
    assert!(!after.dark_wings_teleport_pending);
}

#[test]
fn restricciones_de_armas_y_armaduras_por_clase() {
    use rolegame::entity::hero::new_hero;
    use rolegame::entity::shared::weapon::deny_reason;
    use rolegame::game::shop;
    let pos = Position::new(1, 1);
    let rogue = new_hero("Human", "Rogue", None, pos, 1);
    assert!(deny_reason(&rogue, "Arco").is_some());
    assert!(deny_reason(&rogue, "Espada Ancha").is_some());
    assert!(deny_reason(&rogue, "Daga").is_none());
    assert!(deny_reason(&rogue, "Espada Corta").is_none());
    let monk = new_hero("Human", "Monk", None, pos, 1);
    assert!(deny_reason(&monk, "Espada Ancha").is_some());
    assert!(deny_reason(&monk, "Hacha de Mano").is_none());
    assert!(deny_reason(&monk, "Bastón").is_none());
    let priest = new_hero("Human", "WarriorPriest", None, pos, 1);
    assert!(deny_reason(&priest, "Daga").is_some());
    assert!(deny_reason(&priest, "Martillo de Guerra").is_none());
    assert!(deny_reason(&priest, "Bastón").is_none());

    // Armaduras no metálicas permitidas; metálicas/escudos no.
    let mut rogue = new_hero("Human", "Rogue", None, pos, 1);
    rogue.gold = 1000;
    assert!(shop::apply_purchase(&mut rogue, &shop::armor_item("gauntlets").unwrap()).is_ok());
    assert!(shop::apply_purchase(&mut rogue, &shop::armor_item("helmet").unwrap()).is_err());
    assert!(shop::apply_purchase(&mut rogue, &shop::armor_item("shield").unwrap()).is_err());
    let mut druid = new_hero("Human", "Druid", None, pos, 1);
    druid.gold = 1000;
    assert!(shop::apply_purchase(&mut druid, &shop::armor_item("gauntlets").unwrap()).is_ok());
    assert!(shop::apply_purchase(&mut druid, &shop::armor_item("helmet").unwrap()).is_err());
    assert!(shop::apply_purchase(&mut druid, &shop::armor_item("plate").unwrap()).is_err());
}

#[test]
fn equipar_arma_prohibida_se_rechaza() {
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #1111#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Monk, -\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_by_class(&board, "Monk");
    if let Some(e) = board.entity_mut(hero) {
        e.weapons.push(weapon::broad_sword());
        e.weapons.push(weapon::dagger());
    }
    let events = board.equip_weapon(hero, 0);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Info(t) if t.contains("solo puede empuñar")))
    );
    assert!(board.entity(hero).unwrap().weapon.is_none());
    board.equip_weapon(hero, 1);
    assert_eq!(
        board.entity(hero).unwrap().weapon.as_ref().unwrap().name,
        "Daga"
    );
}

#[test]
fn picara_ambidiestra_ataca_con_daga_una_vez_por_turno() {
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #1111#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Rogue, dagger\n\
         Enemy, 2, 1, 1, Orc, Warrior, -\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let rogue = hero_by_class(&board, "Rogue");
    let enemy = enemy_index(&board, 0);
    if let Some(e) = board.entity_mut(enemy) {
        e.vitality.body = 30;
        e.vitality.max_body = 30;
    }
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull; 20]).with_fallback_face(DiceFace::Skull);
    let mut turn = turn_with(6);
    let events = board.attack_action(rogue, enemy, Some(&mut turn), &mut dice);
    let attacks: Vec<&Event> = events
        .iter()
        .filter(|e| matches!(e, Event::AttackResolved { .. }))
        .collect();
    assert_eq!(attacks.len(), 2, "ataque principal + Ambidiestra");
    assert!(attacks.iter().any(|e| matches!(
        e,
        Event::AttackResolved { attacker_name, .. } if attacker_name.contains("Ambidiestra")
    )));
    assert!(board.entity(rogue).unwrap().offhand_used);

    // En el mismo turno no vuelve a dispararse.
    let mut turn2 = turn_with(6);
    let events = board.attack_action(rogue, enemy, Some(&mut turn2), &mut dice);
    assert_eq!(
        events
            .iter()
            .filter(|e| matches!(e, Event::AttackResolved { .. }))
            .count(),
        1
    );
    // Al comenzar un nuevo turno vuelve a estar disponible.
    board.entity_mut(rogue).unwrap().start_turn_effects();
    let mut turn3 = turn_with(6);
    let events = board.attack_action(rogue, enemy, Some(&mut turn3), &mut dice);
    assert_eq!(
        events
            .iter()
            .filter(|e| matches!(e, Event::AttackResolved { .. }))
            .count(),
        2
    );
}
