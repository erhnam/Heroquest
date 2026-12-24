//! Reglas de los Espectros y monstruos etéreos (La Luna del Terror / La
//! Caída del Caballero): atraviesan muros, objetos y figuras sin terminar en
//! casilla ocupada ni entrar en zonas no descubiertas; los Héroes les aciertan
//! con Escudos Negros salvo con artefactos o hechizos; y conocen Canalizar el
//! Terror a voluntad.

use rolegame::dice::{DiceFace, ScriptedDice};
use rolegame::entity::shared::weapon;
use rolegame::entity::{EntityId, EntityType};
use rolegame::game::{Board, Event, TerrorEffect};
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

fn attack_resolved(events: &[Event]) -> (u8, u8, u8, bool) {
    events
        .iter()
        .find_map(|e| match e {
            Event::AttackResolved {
                attack_hits,
                defense_blocks,
                damage,
                killed,
                ..
            } => Some((*attack_hits, *defense_blocks, *damage, *killed)),
            _ => None,
        })
        .expect("debe haber un ataque resuelto")
}

#[test]
fn espectro_y_aparicion_son_etereos_y_canalizan_a_voluntad() {
    let map = Map::parse(
        "[TILES]\n\
         ########\n\
         #111122#\n\
         ########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 1, Specter, Warrior, -\n\
         Enemy, 5, 1, 2, TerrorApparition, Mage, -, -, nombre=Magrian\n",
    )
    .unwrap();
    let specter = map
        .entity_placements
        .iter()
        .find(|p| p.entity.identity.race == "Specter")
        .unwrap();
    let apparition = map
        .entity_placements
        .iter()
        .find(|p| p.entity.identity.name == "Magrian")
        .unwrap();
    assert!(specter.entity.abilities.ethereal, "el Espectro es etéreo");
    assert!(
        apparition.entity.abilities.ethereal,
        "la Aparición del Terror es etérea"
    );
    let spell = specter
        .entity
        .terror_spells
        .iter()
        .find(|s| s.effect == TerrorEffect::ChannelDread)
        .expect("el Espectro conoce Canalizar el Terror");
    assert!(spell.at_will, "Canalizar el Terror es a voluntad");
}

#[test]
fn espectro_canaliza_el_terror_sin_consumir_uso() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1111##\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 1, Specter, Warrior, -\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let specter = enemy_id(&board);
    let spell = board
        .entity(specter)
        .unwrap()
        .terror_spells
        .iter()
        .position(|s| s.effect == TerrorEffect::ChannelDread)
        .expect("Canalizar el Terror");
    let before = board.entity(hero).unwrap().vitality.body;
    let mut dice = ScriptedDice::new(vec![]).with_d6([4, 4]);
    let first = board.cast_terror(specter, spell, Some(hero), &mut dice);
    let second = board.cast_terror(specter, spell, Some(hero), &mut dice);
    assert!(first.iter().any(|e| matches!(e, Event::SpellCast { .. })));
    assert!(second.iter().any(|e| matches!(e, Event::SpellCast { .. })));
    assert_eq!(board.entity(hero).unwrap().vitality.body, before - 2);
    assert!(!board.entity(specter).unwrap().terror_used[spell]);
}

#[test]
fn espectro_atraviesa_muros_de_habitacion_y_ataca() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11222#\n\
         #11222#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 4, 1, 2, Human, Barbarian, broad_sword\n\
         Enemy, 1, 1, 1, Specter, Warrior, -\n\
         [DOORS]\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.map.reveal_room(1);
    board.map.reveal_room(2);
    let enemy = enemy_id(&board);
    board.entity_mut(enemy).unwrap().active = true;
    let mut dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull);
    let events = board.act_enemy(enemy, &mut dice);

    let moved: Vec<_> = events
        .iter()
        .filter_map(|e| match e {
            Event::MonsterMoved { from, to, .. } => Some((*from, *to)),
            _ => None,
        })
        .collect();
    assert!(
        moved
            .iter()
            .any(|(from, to)| (from.x, from.y) == (2, 1) && (to.x, to.y) == (3, 1)),
        "debe cruzar el muro entre salas: {moved:?}"
    );
    assert_eq!(
        board.position_of(enemy),
        Some(rolegame::entity::Position::new(3, 1))
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::AttackResolved { attacker, .. } if *attacker == enemy)),
        "tras atravesar la pared debe atacar al Héroe"
    );
}

#[test]
fn espectro_no_entra_en_zonas_no_descubiertas() {
    let map = Map::parse(
        "[TILES]\n\
         ########\n\
         #112233#\n\
         ########\n\
         [ENTITIES]\n\
         Hero, 6, 1, 3, Human, Barbarian, broad_sword\n\
         Enemy, 1, 1, 1, Specter, Warrior, -\n\
         [DOORS]\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.map.reveal_room(1);
    board.map.reveal_room(3);
    let enemy = enemy_id(&board);
    board.entity_mut(enemy).unwrap().active = true;
    let mut dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull);

    let events = board.act_enemy(enemy, &mut dice);
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::MonsterMoved { .. })),
        "no puede cruzar la sala 2 sin descubrir"
    );
    assert_eq!(
        board.position_of(enemy),
        Some(rolegame::entity::Position::new(1, 1))
    );

    // Al descubrir la sala intermedia, ya puede cruzar y atacar.
    board.map.reveal_room(2);
    let events = board.act_enemy(enemy, &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::MonsterMoved { .. })),
        "con la sala descubierta debe avanzar"
    );
    assert_eq!(
        board.position_of(enemy),
        Some(rolegame::entity::Position::new(5, 1))
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::AttackResolved { attacker, .. } if *attacker == enemy))
    );
}

#[test]
fn espectro_atraviesa_muebles_y_figuras_pero_termina_en_casilla_libre() {
    let map = Map::parse(
        "[TILES]\n\
         ########\n\
         #11111##\n\
         ########\n\
         [ENTITIES]\n\
         Hero, 5, 1, 1, Human, Mage, dagger\n\
         Enemy, 1, 1, 1, Specter, Warrior, -\n\
         Enemy, 3, 1, 1, Orc, Warrior, -\n\
         Furniture, 2, 1, 1, Cofre, C, 1, 1\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.debug_reveal_all();
    let specter = board
        .entities
        .iter()
        .find(|e| e.is_enemy() && e.identity.race == "Specter")
        .unwrap()
        .id;
    let orc = board
        .entities
        .iter()
        .find(|e| e.is_enemy() && e.identity.race == "Orc")
        .unwrap()
        .id;
    let _ = orc;
    let mut dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull);
    let events = board.act_enemy(specter, &mut dice);

    assert_eq!(
        board.position_of(specter),
        Some(rolegame::entity::Position::new(4, 1)),
        "debe acabar en la casilla libre junto al Héroe, no sobre el cofre ni el Orco"
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::AttackResolved { attacker, .. } if *attacker == specter)),
        "debe atacar al Héroe tras atravesar el cofre y el Orco"
    );
}

#[test]
fn espectro_con_poco_movimiento_no_se_queda_en_un_muro() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1#111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 5, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 1, 1, 1, Specter, Warrior, -, -, mov=1\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.debug_reveal_all();
    let enemy = enemy_id(&board);
    board.entity_mut(enemy).unwrap().active = true;
    let mut dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull);
    let events = board.act_enemy(enemy, &mut dice);

    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::MonsterMoved { .. })),
        "con 1 paso no puede parar sobre el muro"
    );
    assert_eq!(
        board.position_of(enemy),
        Some(rolegame::entity::Position::new(1, 1))
    );
    assert!(matches!(
        board.map.tile_at(2, 1),
        Some(rolegame::map::Tile::Wall)
    ));
}

fn combat_board() -> Board {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1111##\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 1, Specter, Warrior, -\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.update_visibility();
    board
}

#[test]
fn heroe_acierta_espectro_con_escudos_negros_no_con_calaveras() {
    // Tres calaveras: no son impactos contra un etéreo.
    let mut board = combat_board();
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull, DiceFace::Skull, DiceFace::Skull])
        .with_fallback_face(DiceFace::WhiteShield);
    let events = board.attack_action(hero, enemy, Some(&mut turn), &mut dice);
    let (hits, blocks, damage, killed) = attack_resolved(&events);
    assert_eq!((hits, blocks, damage, killed), (0, 0, 0, false));
    assert!(board.entity(enemy).unwrap().is_alive());

    // Escudo negro + calavera + escudo blanco: solo el escudo negro impacta.
    let mut board = combat_board();
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![
        DiceFace::BlackShield,
        DiceFace::Skull,
        DiceFace::WhiteShield,
        DiceFace::WhiteShield,
        DiceFace::WhiteShield,
        DiceFace::WhiteShield,
    ]);
    let events = board.attack_action(hero, enemy, Some(&mut turn), &mut dice);
    let (hits, blocks, damage, killed) = attack_resolved(&events);
    assert_eq!((hits, blocks, damage, killed), (1, 0, 1, true));
}

#[test]
fn ataque_con_artefacto_acierta_espectro_con_calaveras() {
    let mut board = combat_board();
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    board.entity_mut(hero).unwrap().weapon = Some(weapon::azote_de_orcos());
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![
        DiceFace::Skull,
        DiceFace::Skull,
        DiceFace::WhiteShield,
        DiceFace::WhiteShield,
        DiceFace::WhiteShield,
    ]);
    let events = board.attack_action(hero, enemy, Some(&mut turn), &mut dice);
    let (hits, blocks, damage, killed) = attack_resolved(&events);
    assert_eq!((hits, blocks, damage, killed), (2, 0, 2, true));
}

#[test]
fn filo_del_espiritu_acierta_espectro_con_calaveras() {
    let mut board = combat_board();
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    board.entity_mut(hero).unwrap().weapon = Some(weapon::filo_del_espiritu());
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![
        DiceFace::Skull,
        DiceFace::Skull,
        DiceFace::WhiteShield,
        DiceFace::WhiteShield,
        DiceFace::WhiteShield,
        DiceFace::WhiteShield,
        DiceFace::WhiteShield,
        DiceFace::WhiteShield,
    ]);
    let events = board.attack_action(hero, enemy, Some(&mut turn), &mut dice);
    let (hits, blocks, damage, killed) = attack_resolved(&events);
    assert_eq!((hits, blocks, damage, killed), (2, 0, 2, true));
}

#[test]
fn daga_magica_arrojadiza_acierta_espectro() {
    let mut board = combat_board();
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    board.entity_mut(hero).unwrap().weapon = Some(weapon::magic_throwing_dagger());
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![DiceFace::WhiteShield; 4]);
    let events = board.attack_action(hero, enemy, Some(&mut turn), &mut dice);
    let (hits, blocks, damage, killed) = attack_resolved(&events);
    assert_eq!((hits, blocks, damage, killed), (1, 0, 1, true));
}

#[test]
fn espectro_no_se_queda_encima_de_otro_al_atacar() {
    // Dos espectros en fila; el segundo debe atravesar al primero, pero al
    // quedar adyacente al héroe no puede detenerse encima del otro espectro.
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 1, Specter, Warrior, -\n\
         Enemy, 3, 1, 1, Specter, Warrior, -\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.debug_reveal_all();
    let specters: Vec<EntityId> = board
        .entities
        .iter()
        .filter(|e| e.is_enemy() && e.identity.race == "Specter")
        .map(|e| e.id)
        .collect();
    let mover = specters[1];
    let blocker = specters[0];
    let mut dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::WhiteShield);
    let _ = board.act_enemy(mover, &mut dice);
    let mover_pos = board.position_of(mover).unwrap();
    let blocker_pos = board.position_of(blocker).unwrap();
    assert_ne!(
        mover_pos, blocker_pos,
        "un espectro no puede terminar en la casilla de otro"
    );
    assert_eq!(
        board
            .entities
            .iter()
            .filter(|e| e.is_alive() && e.position == mover_pos)
            .count(),
        1,
        "no debe haber dos criaturas en la misma casilla"
    );
}

#[test]
fn hechizo_que_ataca_acierta_espectro_con_calaveras() {
    let map = Map::parse(
        "[TILES]\n\
         ##########\n\
         #1111111##\n\
         #1111111##\n\
         ##########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Monk, -\n\
         Enemy, 2, 1, 1, Specter, Warrior, -\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    let spell_index = board
        .entity(hero)
        .unwrap()
        .spells
        .iter()
        .position(|spell| spell.name == "Ojo de la Tormenta")
        .expect("el Monje conoce Ojo de la Tormenta");
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![
        DiceFace::Skull,
        DiceFace::Skull,
        DiceFace::WhiteShield,
        DiceFace::WhiteShield,
        DiceFace::WhiteShield,
    ]);
    let events = board.cast_spell(hero, spell_index, Some(hero), Some(&mut turn), &mut dice);
    let (hits, _, _, killed) = attack_resolved(&events);
    assert_eq!(hits, 2, "el hechizo impacta con calaveras");
    assert!(killed);
    assert!(!board.entity(enemy).unwrap().is_alive());
}
