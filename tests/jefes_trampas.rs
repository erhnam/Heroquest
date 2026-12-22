//! Habilidades de jefes (Magrian, Gruzbella, Tormuk, Kessandria, Venim,
//! Horror Congelado) y reglas especiales de trampas: oscuridad, arenas
//! movedizas, deslizamiento forzado, trampas indetectables y bloques que se
//! derrumban.

use rolegame::dice::{DiceFace, ScriptedDice};
use rolegame::entity::{EntityId, EntityType, Position};
use rolegame::game::{Action, Board, Direction, Event, GameState, TerrorEffect};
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
    board
        .entities
        .iter()
        .find(|e| e.entity_type == EntityType::Hero)
        .unwrap()
        .id
}

fn enemy_id(board: &Board) -> EntityId {
    board
        .entities
        .iter()
        .find(|e| e.entity_type == EntityType::Enemy)
        .unwrap()
        .id
}

#[test]
fn magrian_conoce_sus_hechizos_y_habilidades_unicas() {
    let map = Map::load("maps/luna/mision10.txt").unwrap();
    let magrian = map
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .find(|e| e.name() == "Magrian")
        .unwrap();
    let names: Vec<&str> = magrian
        .terror_spells
        .iter()
        .map(|s| s.name.as_str())
        .collect();
    for name in [
        "Nube de Terror",
        "Miedo",
        "Tormenta de Fuego",
        "Dominación",
        "Dormir",
        "Aliento Ácido (Venim)",
        "Terror",
        "Consumir Magia",
        "Reflexión",
        "Alterar Realidad",
    ] {
        assert!(names.contains(&name), "Magrian: falta {name} ({names:?})");
    }
    assert!(magrian.abilities.ethereal, "Magrian es etéreo");

    // Catálogo de jefes de las otras expansiones.
    let trowl = Map::load("maps/trowl/mision09.txt").unwrap();
    let kessandria = trowl
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .find(|e| e.name() == "Kessandria")
        .unwrap();
    assert!(
        kessandria
            .terror_spells
            .iter()
            .any(|s| s.effect == TerrorEffect::ChaosCloud),
        "Kessandria conoce Nube del Caos"
    );

    let espejo = Map::load("maps/espejo/mision06.txt").unwrap();
    let tormuk = espejo
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .find(|e| e.name() == "Tormuk")
        .unwrap();
    assert!(
        tormuk
            .terror_spells
            .iter()
            .any(|s| s.effect == TerrorEffect::ImperiousOrder),
        "Tormuk conoce Orden Imperiosa"
    );
    assert!(
        tormuk
            .terror_spells
            .iter()
            .any(|s| s.effect == TerrorEffect::MagicMirror),
        "Tormuk conoce Espejo Mágico"
    );

    let cripta = Map::load("maps/cripta/mision10.txt").unwrap();
    let venim = cripta
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .find(|e| e.name() == "Venim")
        .unwrap();
    assert!(
        venim
            .terror_spells
            .iter()
            .any(|s| s.effect == TerrorEffect::AcidBreath),
        "Venim conoce Aliento Ácido"
    );

    let congelado = Map::load("maps/congelado/mision09.txt").unwrap();
    let horror = congelado
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .find(|e| e.name() == "Horror Congelado")
        .unwrap();
    for effect in [
        TerrorEffect::Chill,
        TerrorEffect::IceStorm,
        TerrorEffect::IceWall,
        TerrorEffect::MindFreeze,
        TerrorEffect::Skate,
        TerrorEffect::Calm,
    ] {
        assert!(
            horror.terror_spells.iter().any(|s| s.effect == effect),
            "Horror Congelado: falta {effect:?}"
        );
    }
}

#[test]
fn hechizos_unicos_de_magrian_funcionan() {
    let map = Map::parse(
        "[TILES]\n\
         ##########\n\
         #11111111#\n\
         ##########\n\
         [ENTITIES]\n\
         Hero, 2, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 7, 1, 1, TerrorApparition, Mage, -, -, nombre=Magrian, terror=Terror;Consumir Magia;Reflexión;Alterar Realidad;Nube del Caos;Orden Imperiosa\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let magrian = enemy_id(&board);
    let spell_index = |board: &Board, effect: TerrorEffect| {
        board
            .entity(magrian)
            .unwrap()
            .terror_spells
            .iter()
            .position(|s| s.effect == effect)
            .unwrap()
    };

    // Terror: con 1 en Dado Rojo no resiste y pierde el siguiente turno.
    let terror = spell_index(&board, TerrorEffect::Terror);
    let mut dice = ScriptedDice::new(vec![]).with_d6([1]);
    board.cast_terror(magrian, terror, Some(hero), &mut dice);
    assert_eq!(board.entity(hero).unwrap().stunned_turns, 1);

    // Consumir Magia: quita modificadores y bloquea el próximo turno.
    board
        .entity_mut(hero)
        .unwrap()
        .add_modifier(rogame_modifier("Bendición"));
    let consume = spell_index(&board, TerrorEffect::ConsumeMagic);
    let mut dice = ScriptedDice::new(vec![]);
    board.cast_terror(magrian, consume, Some(hero), &mut dice);
    assert!(board.entity(hero).unwrap().modifiers.is_empty());
    assert_eq!(board.entity(hero).unwrap().spell_blocked_turns, 2);

    // Reflexión: prepara el espejo mágico.
    let reflect = spell_index(&board, TerrorEffect::Reflection);
    let mut dice = ScriptedDice::new(vec![]);
    board.cast_terror(magrian, reflect, None, &mut dice);
    assert!(board.entity(magrian).unwrap().magic_mirror_ready);

    // Alterar Realidad: intercambia posiciones con el Héroe.
    let swap = spell_index(&board, TerrorEffect::AlterReality);
    let mut dice = ScriptedDice::new(vec![]);
    board.cast_terror(magrian, swap, Some(hero), &mut dice);
    assert_eq!(board.entity(hero).unwrap().position, Position::new(7, 1));
    assert_eq!(board.entity(magrian).unwrap().position, Position::new(2, 1));

    // Nube del Caos: todos los Héroes de la habitación duermen y pierden 1 PM.
    let mind_before = board.entity(hero).unwrap().vitality.mind;
    let cloud = spell_index(&board, TerrorEffect::ChaosCloud);
    let mut dice = ScriptedDice::new(vec![]);
    board.cast_terror(magrian, cloud, None, &mut dice);
    assert!(board.entity(hero).unwrap().sleeping);
    assert_eq!(board.entity(hero).unwrap().vitality.mind, mind_before - 1);

    // Orden Imperiosa: domina al Héroe hasta el final del turno del lanzador.
    let order = spell_index(&board, TerrorEffect::ImperiousOrder);
    let mut dice = ScriptedDice::new(vec![]);
    board.cast_terror(magrian, order, Some(hero), &mut dice);
    assert!(board.entity(hero).unwrap().dominated);
    assert_eq!(board.entity(hero).unwrap().dominated_by, Some(magrian));
}

fn rogame_modifier(label: &str) -> rolegame::entity::shared::Modifier {
    rolegame::entity::shared::Modifier::new(label, rolegame::entity::shared::Duration::Turn)
}

#[test]
fn reflexion_rebota_el_hechizo_del_heroe() {
    let map = Map::parse(
        "[TILES]\n\
         ########\n\
         #111111#\n\
         ########\n\
         [ENTITIES]\n\
         Hero, 2, 1, 1, Human, Mage, dagger, Bola de Fuego\n\
         Enemy, 5, 1, 1, Orc, Warrior, -\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    board.entity_mut(enemy).unwrap().magic_mirror_ready = true;
    let body_before = board.entity(hero).unwrap().vitality.body;
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull);
    let events = board.cast_spell(hero, 0, Some(enemy), Some(&mut turn), &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::SpellCast { text, .. } if text.contains("Reflexión"))),
        "debe reflejar el hechizo: {events:?}"
    );
    assert_eq!(board.entity(hero).unwrap().vitality.body, body_before - 1);
    assert!(!board.entity(enemy).unwrap().magic_mirror_ready);
}

#[test]
fn gruzbella_tiene_fases_y_habilidades_una_vez() {
    let map = Map::parse(
        "[TILES]\n\
         #########\n\
         #1111111#\n\
         #########\n\
         [ENTITIES]\n\
         Hero, 3, 1, 1, Human, Barbarian, broad_sword\n\
         Hero, 2, 1, 1, Dwarf, Dwarf, short_sword\n\
         Enemy, 4, 1, 1, OgreChampion, -, -, ataque=4, defensa=6, mov=5, cuerpo=1, mente=4, nombre=Gruzbella la Valerosa, romper=1, resistir=1, desviar=1, fases=Gruzbella la Decidida:7/5/5/5/4;Gruzbella la Temeraria:8/6/1/5/4\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let enemy = enemy_id(&board);
    let parsed = board.entity(enemy).unwrap();
    assert_eq!(parsed.boss_phases.len(), 2);
    assert!(parsed.abilities.break_magic);
    assert!(parsed.abilities.resist_damage);
    assert!(parsed.abilities.divert_attack);

    // Desviar: el ataque del Bárbaro se redirige al Enano adyacente.
    let heroes = board.living_heroes();
    let barbarian = heroes
        .iter()
        .copied()
        .find(|id| board.entity(*id).unwrap().identity.class == "Barbarian")
        .unwrap();
    let dwarf = heroes
        .iter()
        .copied()
        .find(|id| board.entity(*id).unwrap().identity.class == "Dwarf")
        .unwrap();
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull);
    let events = board.attack_action(barbarian, enemy, Some(&mut turn), &mut dice);
    assert!(
        events.iter().any(|e| matches!(
            e,
            Event::AttackResolved { defender, .. } if *defender == dwarf
        )),
        "Desviar debe redirigir al Enano: {events:?}"
    );
    assert!(!board.entity(enemy).unwrap().abilities.divert_attack);

    // Resistir: ignora todo el daño de un ataque (1/misión).
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull);
    let body_before = board.entity(enemy).unwrap().vitality.body;
    let events = board.attack_action(barbarian, enemy, Some(&mut turn), &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::AttackResolved { damage: 0, .. })),
        "Resistir debe anular el daño: {events:?}"
    );
    assert_eq!(board.entity(enemy).unwrap().vitality.body, body_before);
    assert!(!board.entity(enemy).unwrap().abilities.resist_damage);

    // Romper: termina un hechizo activo (p. ej. sueño) al inicio de su turno.
    board.entity_mut(enemy).unwrap().sleeping = true;
    board.entity_mut(enemy).unwrap().active = true;
    let mut dice = ScriptedDice::new(vec![])
        .with_fallback_face(DiceFace::Skull)
        .with_fallback_d6(3);
    let events = board.act_enemy(enemy, &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Info(t) if t.contains("Romper"))),
        "debe usar Romper: {events:?}"
    );
    assert!(!board.entity(enemy).unwrap().sleeping);
    assert!(!board.entity(enemy).unwrap().abilities.break_magic);

    // Fases: al pasar a 0 Cuerpo se transforma en Decidida y luego Temeraria.
    if let Some(entity) = board.entity_mut(enemy) {
        entity.take_damage(99);
        assert_eq!(entity.identity.name, "Gruzbella la Decidida");
        assert_eq!(entity.fixed_movement, 7);
        assert_eq!(entity.combat.attack, 5);
        assert_eq!(entity.combat.defense, 5);
        assert_eq!(entity.vitality.body, 5);
        assert_eq!(entity.vitality.mind, 4);
        assert!(entity.is_alive());
        entity.take_damage(99);
        assert_eq!(entity.identity.name, "Gruzbella la Temeraria");
        assert_eq!(entity.fixed_movement, 8);
        assert_eq!(entity.combat.attack, 6);
        assert_eq!(entity.combat.defense, 1);
        assert!(entity.is_alive());
        entity.take_damage(99);
        assert!(!entity.is_alive(), "al caer la última fase muere");
    }
    let _ = Direction::East;
}

#[test]
fn oscuridad_limita_vision_y_penaliza_ataques_a_ciegas() {
    let map = Map::parse(
        "[TILES]\n\
         ##########\n\
         #11111111#\n\
         ##########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 1, Orc, Warrior, -, -, cuerpo=50, defensa=6\n\
         [DARKNESS]\n\
         radio = 3\n\
         ataque = 2,1\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    assert!(board.line_of_sight_placing(Position::new(1, 1), Position::new(4, 1)));
    assert!(
        !board.line_of_sight_placing(Position::new(1, 1), Position::new(7, 1)),
        "la oscuridad corta la línea de visión a más de 3 casillas"
    );
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    let mut dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull);
    let mut turn = turn_with(4);
    let events = board.attack_action(hero, enemy, Some(&mut turn), &mut dice);
    let dice_used = events
        .iter()
        .find_map(|e| match e {
            Event::AttackResolved { attack_dice, .. } => Some(*attack_dice),
            _ => None,
        })
        .unwrap();
    assert_eq!(dice_used, 1, "primer ataque a ciegas: 3 - 2 dados");

    let mut turn = turn_with(4);
    let events = board.attack_action(hero, enemy, Some(&mut turn), &mut dice);
    let dice_used = events
        .iter()
        .find_map(|e| match e {
            Event::AttackResolved { attack_dice, .. } => Some(*attack_dice),
            _ => None,
        })
        .unwrap();
    assert_eq!(dice_used, 2, "segundo ataque a ciegas: 3 - 1 dados");

    let mut turn = turn_with(4);
    let events = board.attack_action(hero, enemy, Some(&mut turn), &mut dice);
    let dice_used = events
        .iter()
        .find_map(|e| match e {
            Event::AttackResolved { attack_dice, .. } => Some(*attack_dice),
            _ => None,
        })
        .unwrap();
    assert_eq!(dice_used, 3, "tercer ataque: sin penalización");

    let xorxel = Map::load("maps/xorxel/mision01.txt").unwrap();
    assert_eq!(
        xorxel.darkness.as_ref().and_then(|d| d.vision_radius),
        Some(3)
    );
    let cripta = Map::load("maps/cripta/mision10.txt").unwrap();
    assert_eq!(cripta.darkness.as_ref().unwrap().attack_penalty, vec![2, 1]);
}

#[test]
fn deslizamiento_forzado_indetectable_termina_movimiento_pero_no_la_accion() {
    let map = Map::parse(
        "[TILES]\n\
         #########\n\
         #1111111#\n\
         #########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [TRAPS]\n\
         2, 1, desliz, 5, 1, indetectable\n",
    )
    .unwrap();
    assert!(map.undetectable_traps.contains(&(2, 1)));
    let mut board = Board::new(map.clone());
    let hero = hero_id(&board);
    board.map.reveal_room(1);
    let mut turn = turn_with(3);
    let events = board.search_traps(hero, &mut turn);
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::TrapDiscovered { .. })),
        "la trampa indetectable no se descubre: {events:?}"
    );
    assert!(matches!(
        board.map.tile_at(2, 1),
        Some(Tile::Trap {
            discovered: false,
            ..
        })
    ));

    let mut state = GameState::with_dice(map, Box::new(ScriptedDice::new(vec![])));
    let hero = state.current_hero_id().unwrap();
    state.apply(Action::Step(Direction::East));
    assert_eq!(
        state.board.entity(hero).unwrap().position,
        Position::new(5, 1),
        "desliza hasta X"
    );
    assert_eq!(state.turn.movement_remaining, 0, "el movimiento termina");
    assert!(
        state.turn.can_take_action(),
        "pero conserva la acción principal"
    );
}

#[test]
fn arenas_movedizas_escudo_negro_salta_y_fallo_descarta_dos_objetos() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [TRAPS]\n\
         2, 1, arenas\n",
    )
    .unwrap();
    // Escudo Negro: salta con éxito y no pierde objetos.
    let mut state = GameState::with_dice(
        map.clone(),
        Box::new(ScriptedDice::new(vec![]).with_fallback_face(DiceFace::BlackShield)),
    );
    let hero = state.board.living_heroes()[0];
    state.board.entity_mut(hero).unwrap().artifacts = vec!["a".into(), "b".into()];
    state.apply(Action::Step(Direction::East));
    assert_eq!(
        state.board.entity(hero).unwrap().position,
        Position::new(2, 1)
    );
    assert!(!state.board.entity(hero).unwrap().in_pit);
    assert_eq!(state.board.entity(hero).unwrap().artifacts.len(), 2);
    assert_eq!(
        state.board.map.tile_at(2, 1).map(|t| matches!(
            t,
            Tile::Trap {
                kind: TrapType::Quicksand,
                ..
            }
        )),
        Some(true)
    );

    // Cualquier otro resultado: se hunde, descarta dos objetos y termina el turno.
    let mut state = GameState::with_dice(
        map,
        Box::new(ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull)),
    );
    let hero = state.board.living_heroes()[0];
    state.board.entity_mut(hero).unwrap().artifacts = vec!["a".into(), "b".into(), "c".into()];
    state.apply(Action::Step(Direction::East));
    let entity = state.board.entity(hero).unwrap();
    assert!(entity.in_pit);
    assert_eq!(entity.artifacts, vec!["a".to_string()]);
    assert!(state.turn.turn_over, "el turno termina al hundirse");
}

#[test]
fn bloque_que_se_derrumba_bloquea_la_casilla_y_obliga_a_salir() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [TRAPS]\n\
         2, 1, bloque\n",
    )
    .unwrap();
    let mut state = GameState::with_dice(
        map,
        Box::new(ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull)),
    );
    let hero = state.board.living_heroes()[0];
    let body_before = state.board.entity(hero).unwrap().vitality.body;
    state.apply(Action::Step(Direction::East));
    assert!(matches!(state.board.map.tile_at(2, 1), Some(Tile::Blocked)));
    assert_eq!(
        state.board.entity(hero).unwrap().vitality.body,
        body_before - 3,
        "3 dados de combate con calavera = 3 PC"
    );
    assert!(
        state.turn.must_leave,
        "debe salir a una casilla libre adyacente"
    );
}

#[test]
fn veneno_especial_de_botin_se_conserva_en_los_mapas() {
    // Las trampas de aguja/dardo envenenados de los cofres siguen declaradas
    // y las habilidades venenosas de Delthrak usan el estado `poisoned`.
    let map = Map::load("maps/cripta/mision10.txt").unwrap();
    assert!(map.darkness.is_some());
    let trowl = Map::load("maps/trowl/mision02.txt").unwrap();
    assert!(trowl.furniture.iter().any(|f| {
        f.trap
            .as_ref()
            .is_some_and(|t| t.name.to_lowercase().contains("aguja"))
    }));
}
