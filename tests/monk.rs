//! Reglas del Monje (HQ21): Estilos Elementales, técnicas y recuperación.

use rolegame::dice::{DiceFace, ScriptedDice};
use rolegame::entity::hero::{archetype, new_hero};
use rolegame::entity::shared::spell::{MonkStyle, SpellElement, by_element};
use rolegame::entity::{EntityId, Position};
use rolegame::game::{Action, Board, Direction, Event, GameState, Phase};
use rolegame::map::{Map, Tile, TrapType};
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
    board.living_heroes()[0]
}

fn spell_index(board: &Board, hero: EntityId, name: &str) -> usize {
    board
        .entity(hero)
        .unwrap()
        .spells
        .iter()
        .position(|spell| spell.name == name)
        .unwrap_or_else(|| panic!("falta el hechizo/habilidad {name}"))
}

fn monk_map(extra_entities: &str) -> Map {
    Map::parse(&format!(
        "[TILES]\n\
         ##########\n\
         #1111111##\n\
         #1111111##\n\
         ##########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Monk, -\n\
         {extra_entities}"
    ))
    .unwrap()
}

#[test]
fn monje_hq21_tiene_stats_y_ocho_tecnicas_reales() {
    let monk = archetype("Monk").unwrap();
    assert_eq!(monk.body, 6, "la carta del Monje da 6 Puntos Corporales");
    assert_eq!(monk.mind, 4);
    assert_eq!(monk.defense, 3);
    let styles = by_element(SpellElement::Style);
    assert_eq!(styles.len(), 8);
    for name in [
        "Ojo de la Tormenta",
        "Dragón Volador",
        "Hablar con la Piedra",
        "Fuerza de Montaña",
        "Torrente Giratorio",
        "Marejada",
        "Espíritu Ardiente",
        "Toque de Infierno Infinito",
    ] {
        assert!(styles.iter().any(|s| s.name == name), "falta {name}");
    }
    assert!(
        styles
            .iter()
            .filter(|s| s.monk_style() == Some(MonkStyle::Fire))
            .count()
            == 2
    );
    let entity = new_hero("H", "Monk", None, Position::new(1, 1), 1);
    assert_eq!(entity.vitality.body, 6);
    // Al inicio: 3 técnicas manuales disponibles (Fuego bloqueado; las
    // automáticas no se listan como acciones).
    let names: Vec<String> = entity
        .available_abilities()
        .into_iter()
        .map(|(_, s)| s.name.clone())
        .collect();
    assert_eq!(names.len(), 3, "{names:?}");
    assert!(names.contains(&"Ojo de la Tormenta".to_string()));
    assert!(names.contains(&"Hablar con la Piedra".to_string()));
    assert!(names.contains(&"Marejada".to_string()));
    assert!(!names.contains(&"Espíritu Ardiente".to_string()));
}

#[test]
fn estilos_agotan_y_fuego_exige_aire_tierra_agua() {
    let pos = Position::new(1, 1);
    let mut monk = new_hero("H", "Monk", None, pos, 1);
    assert!(monk.monk_style_available(MonkStyle::Air));
    assert!(!monk.monk_style_available(MonkStyle::Fire));

    assert!(monk.use_monk_style(MonkStyle::Air));
    assert!(!monk.monk_style_available(MonkStyle::Air), "Aire agotado");
    assert!(
        !monk.monk_style_available(MonkStyle::Earth),
        "una técnica por turno"
    );
    monk.start_turn_effects();
    assert!(monk.monk_style_available(MonkStyle::Earth));
    assert!(monk.use_monk_style(MonkStyle::Earth));
    monk.start_turn_effects();
    assert!(monk.monk_style_available(MonkStyle::Water));
    assert!(monk.use_monk_style(MonkStyle::Water));
    assert!(!monk.monk_style_available(MonkStyle::Fire), "usada técnica");
    monk.start_turn_effects();
    assert!(monk.monk_style_available(MonkStyle::Fire));
    assert!(monk.use_monk_style(MonkStyle::Fire));
    assert!(monk.monk_styles_exhausted.iter().all(|e| *e));
    monk.start_turn_effects();
    assert!(
        !monk.monk_style_available(MonkStyle::Air),
        "los estilos agotados no se recuperan solos al empezar el turno"
    );
}

#[test]
fn ojo_de_la_tormenta_ataca_adyacentes_con_mano_vacia() {
    let mut board = Board::new(monk_map(
        "Enemy, 2, 1, 1, Goblin, Minion, -\nEnemy, 1, 2, 1, Goblin, Minion, -",
    ));
    let hero = hero_id(&board);
    let idx = spell_index(&board, hero, "Ojo de la Tormenta");
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull; 6]);
    let events = board.cast_spell(hero, idx, Some(hero), Some(&mut turn), &mut dice);
    // Dos ataques sin arma (2 dados cada uno): 2 enemigos alcanzados.
    let attacked: Vec<(u8, bool)> = events
        .iter()
        .filter_map(|event| match event {
            Event::AttackResolved {
                attack_dice,
                killed,
                ..
            } => Some((*attack_dice, *killed)),
            _ => None,
        })
        .collect();
    assert_eq!(attacked.len(), 2, "debe atacar a los dos adyacentes");
    assert!(attacked.iter().all(|(dice, _)| *dice == 2));
    assert!(turn.action_taken);
    let monk = board.entity(hero).unwrap();
    assert!(monk.monk_styles_exhausted[MonkStyle::Air.index()]);
    assert!(monk.monk_technique_used);
    assert!(monk.available_abilities().is_empty());
}

#[test]
fn torrente_giratorio_cancela_dano_y_agota_agua() {
    let pos = Position::new(1, 1);
    let mut monk = new_hero("H", "Monk", None, pos, 1);
    assert_eq!(monk.vitality.body, 6);
    monk.take_damage(3);
    assert_eq!(monk.vitality.body, 6, "el daño se cancela");
    assert!(monk.monk_styles_exhausted[MonkStyle::Water.index()]);
    assert!(monk.monk_technique_used);
    monk.take_damage(2);
    assert_eq!(monk.vitality.body, 4, "ya no puede cancelar otro daño");
}

#[test]
fn fuerza_de_montana_suma_dos_dados_en_ataque_sin_arma() {
    let mut board = Board::new(monk_map("Enemy, 2, 1, 1, Goblin, Minion, -"));
    let hero = hero_id(&board);
    let enemy = board.living_enemies()[0];
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull; 8]);
    let events = board.attack_action(hero, enemy, Some(&mut turn), &mut dice);
    let attack_dice = events
        .iter()
        .find_map(|event| match event {
            Event::AttackResolved { attack_dice, .. } => Some(*attack_dice),
            _ => None,
        })
        .expect("ataque resuelto");
    assert_eq!(attack_dice, 4, "2 sin arma + 2 de Fuerza de Montaña");
    let monk = board.entity(hero).unwrap();
    assert!(monk.monk_styles_exhausted[MonkStyle::Earth.index()]);
    assert!(monk.monk_technique_used);
}

#[test]
fn dragon_volador_da_exito_automatico_al_saltar() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1^11##\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Monk, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    if let Some(tile) = board.map.tile_at_mut(2, 1) {
        *tile = Tile::Trap {
            kind: TrapType::Spear,
            discovered: true,
            active: true,
            identified: true,
        };
    }
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull]);
    let events = board.jump(hero, Direction::East, &mut turn, &mut dice);
    assert!(events.iter().any(|event| matches!(
        event,
        Event::JumpRoll { success: true, faces, .. } if faces == &[DiceFace::WhiteShield]
    )));
    assert_eq!(board.position_of(hero).map(|p| (p.x, p.y)), Some((3, 1)));
    let monk = board.entity(hero).unwrap();
    assert!(monk.monk_styles_exhausted[MonkStyle::Air.index()]);
    assert!(monk.monk_technique_used);
}

#[test]
fn marejada_permite_mover_antes_y_despues_de_la_accion() {
    let mut board = Board::new(monk_map(""));
    let hero = hero_id(&board);
    let idx = spell_index(&board, hero, "Marejada");
    let mut turn = turn_with(8);
    let mut dice = ScriptedDice::new(vec![]);
    let events = board.cast_spell(hero, idx, Some(hero), Some(&mut turn), &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::SpellCast { spell, .. } if spell == "Marejada"))
    );
    assert!(turn.allow_split_move);
    assert!(!turn.action_taken, "Marejada no consume la acción");
    assert!(board.entity(hero).unwrap().monk_styles_exhausted[MonkStyle::Water.index()]);
    // Mover + actuar ya no cierra el turno.
    turn.moved = true;
    turn.take_action();
    assert!(!turn.turn_over);
    assert_eq!(turn.movement_remaining, 8);
}

#[test]
fn hablar_con_la_piedra_junta_ambas_busquedas_en_una_accion() {
    let mut board = Board::new(monk_map(""));
    let hero = hero_id(&board);
    let idx = spell_index(&board, hero, "Hablar con la Piedra");
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![]);
    let events = board.cast_spell(hero, idx, Some(hero), Some(&mut turn), &mut dice);
    assert!(
        events.iter().any(
            |e| matches!(e, Event::SpellCast { spell, .. } if spell == "Hablar con la Piedra")
        )
    );
    assert!(turn.action_taken);
    assert!(board.entity(hero).unwrap().monk_styles_exhausted[MonkStyle::Earth.index()]);
    assert!(
        events
            .iter()
            .filter(|e| matches!(e, Event::SearchResult(_)))
            .count()
            >= 2,
        "debe resolver búsqueda de trampas y de puertas secretas"
    );
}

#[test]
fn fuego_bloqueado_hasta_agotar_los_otros_tres_estilos() {
    let mut board = Board::new(monk_map("Enemy, 2, 1, 1, Goblin, Minion, -"));
    let hero = hero_id(&board);
    let idx = spell_index(&board, hero, "Espíritu Ardiente");
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![]);
    let events = board.cast_spell(
        hero,
        idx,
        Some(board.living_enemies()[0]),
        Some(&mut turn),
        &mut dice,
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Info(t) if t.contains("Fuego")))
    );
    assert!(!turn.action_taken);
    assert!(!board.entity(hero).unwrap().monk_styles_exhausted[MonkStyle::Fire.index()]);
}

#[test]
fn espiritu_ardiente_atraviesa_en_linea_y_toque_difiere_dano() {
    // Tres enemigos en línea; Espíritu Ardiente golpea a todos hasta la pared.
    let mut board = Board::new(monk_map(
        "Enemy, 2, 1, 1, Abominación, Minion, -\nEnemy, 3, 1, 1, Abominación, Minion, -\nEnemy, 4, 1, 1, Abominación, Minion, -",
    ));
    let hero = hero_id(&board);
    // Preparar los tres estilos previos agotados sin gastar la técnica.
    if let Some(monk) = board.entity_mut(hero) {
        monk.monk_styles_exhausted = [true, true, true, false];
        monk.monk_technique_used = false;
    }
    let idx = spell_index(&board, hero, "Espíritu Ardiente");
    let target = board.living_enemies()[0];
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![]);
    let events = board.cast_spell(hero, idx, Some(target), Some(&mut turn), &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::SpellCast { spell, .. } if spell == "Espíritu Ardiente"))
    );
    let bodies: Vec<u8> = board
        .entities
        .iter()
        .filter(|e| e.is_enemy())
        .map(|e| e.vitality.body)
        .collect();
    assert_eq!(bodies, vec![0, 0, 0], "los tres reciben 2 de daño");
    assert!(board.entity(hero).unwrap().monk_styles_exhausted[MonkStyle::Fire.index()]);

    // Toque de Infierno Infinito: 1 ahora, 2 al final del siguiente turno.
    let mut board = Board::new(monk_map("Enemy, 2, 1, 1, Goblin, Minion, -, cuerpo=6"));
    let hero = hero_id(&board);
    if let Some(monk) = board.entity_mut(hero) {
        monk.monk_styles_exhausted = [true, true, true, false];
        monk.monk_technique_used = false;
    }
    let idx = spell_index(&board, hero, "Toque de Infierno Infinito");
    let target = board.living_enemies()[0];
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![]);
    board.cast_spell(hero, idx, Some(target), Some(&mut turn), &mut dice);
    assert_eq!(board.entity(target).unwrap().vitality.body, 5);
    assert_eq!(board.entity(target).unwrap().monk_delayed_damage, 2);
    board.enemy_turn(&mut dice);
    assert_eq!(board.entity(target).unwrap().monk_delayed_damage, 0);
    assert_eq!(board.entity(target).unwrap().vitality.body, 3);
}

#[test]
fn recupera_estilos_al_inicio_del_turno_sin_monstruos_a_la_vista() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11#22#\n\
         #11#22#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Monk, -\n\
         Enemy, 5, 2, 2, Goblin, Minion, -",
    )
    .unwrap();
    let mut game = GameState::with_dice(map, Box::new(ScriptedDice::new(vec![])));
    let hero = game.current_hero_id().unwrap();
    {
        let monk = game.board.entity_mut(hero).unwrap();
        monk.monk_styles_exhausted = [true; 4];
        monk.monk_technique_used = true;
    }
    game.apply(Action::EndTurn);
    assert_eq!(game.phase, Phase::HeroTurn);
    let monk = game.board.entity(hero).unwrap();
    assert_eq!(monk.monk_styles_exhausted, [false; 4]);
    assert!(!monk.monk_technique_used);

    // Con un monstruo en la línea de visión no se recuperan.
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Monk, -\n\
         Enemy, 3, 1, 1, Goblin, Minion, -",
    )
    .unwrap();
    let mut game = GameState::with_dice(map, Box::new(ScriptedDice::new(vec![])));
    let hero = game.current_hero_id().unwrap();
    {
        let monk = game.board.entity_mut(hero).unwrap();
        monk.monk_styles_exhausted = [true; 4];
        monk.monk_technique_used = true;
    }
    game.apply(Action::EndTurn);
    let monk = game.board.entity(hero).unwrap();
    assert_eq!(monk.monk_styles_exhausted, [true; 4]);
    assert!(!monk.monk_technique_used);
}
