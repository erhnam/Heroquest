//! Hechizos y rasgos de Las Junglas de Delthrak.

use rolegame::dice::ScriptedDice;
use rolegame::entity::EntityId;
use rolegame::game::{Board, Direction, Event};
use rolegame::map::Map;
use rolegame::turn::HeroTurnState;

fn hero_id(board: &Board) -> EntityId {
    board.entities.iter().find(|e| e.is_hero()).unwrap().id
}

fn cast_dread() -> Board {
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #1111#\n\
         #1111#\n\
         #1111#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 2, 1, Abomination, Warrior, -, -, terror=Canalizar el Terror, nombre=Tejemuerte la Araña Reina\n\
         Enemy, 3, 3, 1, Abomination, Warrior, -, -, terror=Canalizar el Terror, nombre=Minion\n\
         Furniture, 2, 3, 1, Núcleo de cristal, C, 1, 1\n",
    )
    .unwrap();
    Board::new(map)
}

fn enemy_named(board: &Board, name: &str) -> EntityId {
    board.entities.iter().find(|e| e.name() == name).unwrap().id
}

#[test]
fn channel_dread_exact_damage_and_bonuses() {
    // Sin bonificaciones: 1-3 resiste, 4-5 1 PC, 6+ 2 PC.
    let small = |roll: u8| {
        let map = Map::parse(
            "[TILES]\n\
             #####\n\
             #111#\n\
             #111#\n\
             #111#\n\
             #####\n\
             [ENTITIES]\n\
             Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
             Enemy, 3, 3, 1, Abomination, Warrior, -, -, terror=Canalizar el Terror, nombre=Caster\n",
        )
        .unwrap();
        let mut board = Board::new(map);
        let hero = hero_id(&board);
        let caster = enemy_named(&board, "Caster");
        let before = board.entity(hero).unwrap().vitality.body;
        let mut dice = ScriptedDice::new(Vec::new()).with_d6([roll]);
        board.cast_terror(caster, 0, Some(hero), &mut dice);
        before - board.entity(hero).unwrap().vitality.body
    };
    assert_eq!(small(1), 0);
    assert_eq!(small(3), 0);
    assert_eq!(small(4), 1);
    assert_eq!(small(5), 1);
    assert_eq!(small(6), 2);
}

#[test]
fn channel_dread_bonus_from_adjacent_casters_and_crystal_core() {
    // Caster + aliado adyacente en (3,2) + Núcleo de Cristal en (2,3).
    let test = |roll: u8| {
        let map = Map::parse(
            "[TILES]\n\
             ######\n\
             #1111#\n\
             #1111#\n\
             #1111#\n\
             ######\n\
             [ENTITIES]\n\
             Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
             Enemy, 2, 2, 1, Abomination, Warrior, -, -, terror=Canalizar el Terror, nombre=Caster\n\
             Enemy, 3, 2, 1, Abomination, Warrior, -, -, terror=Canalizar el Terror, nombre=Helper\n\
             Furniture, 2, 3, 1, Núcleo de cristal, C, 1, 1\n",
        )
        .unwrap();
        let mut board = Board::new(map);
        let hero = hero_id(&board);
        let caster = enemy_named(&board, "Caster");
        let before = board.entity(hero).unwrap().vitality.body;
        let mut dice = ScriptedDice::new(Vec::new()).with_d6([roll]);
        board.cast_terror(caster, 0, Some(hero), &mut dice);
        before - board.entity(hero).unwrap().vitality.body
    };
    // +1 por Helper +1 por Núcleo = +2. Dado 2 -> 4 = 1 PC; dado 4 -> 6 = 2 PC.
    assert_eq!(test(2), 1);
    assert_eq!(test(4), 2);
    let _ = cast_dread;
}

#[test]
fn creeping_grasp_blocks_movement_until_freed() {
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #1111#\n\
         #1111#\n\
         #1111#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Hero, 1, 2, 1, Dwarf, Dwarf, short_sword\n\
         Enemy, 4, 3, 1, Abomination, Warrior, -, -, terror=Agarre Trepador, nombre=Sectario\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let caster = enemy_named(&board, "Sectario");
    let mut dice = ScriptedDice::new(Vec::new()).with_d6([1]);
    board.cast_terror(caster, 0, Some(hero), &mut dice);
    assert!(board.entity(hero).unwrap().tangled);

    let mut turn = HeroTurnState::awaiting_choice(2);
    turn.pending_move = None;
    turn.movement_total = 4;
    turn.movement_remaining = 4;
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(events.iter().any(|e| matches!(e, Event::Blocked { .. })));
    assert_eq!(board.entity(hero).unwrap().position.x, 1);

    // Otro héroe adyacente puede cortar las enredaderas con una acción.
    let other = board
        .entities
        .iter()
        .find(|e| e.is_hero() && e.id != hero)
        .unwrap()
        .id;
    let mut other_turn = HeroTurnState::awaiting_choice(2);
    other_turn.pending_move = None;
    other_turn.movement_total = 4;
    other_turn.movement_remaining = 4;
    let events = board.cut_vines(other, Direction::North, &mut other_turn, &mut dice);
    assert!(!board.entity(hero).unwrap().tangled, "{events:?}");
    assert!(other_turn.action_taken);

    // Y el propio héroe puede liberarse con BreakFree.
    board.entity_mut(hero).unwrap().tangled = true;
    let mut turn = HeroTurnState::awaiting_choice(2);
    turn.pending_move = None;
    turn.movement_total = 4;
    turn.movement_remaining = 4;
    board.break_free(hero, &mut turn);
    assert!(!board.entity(hero).unwrap().tangled);
}

#[test]
fn gruulob_summon_orcs_summons_goblins() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #11111#\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 5, 5, 1, Human, Barbarian, broad_sword\n\
         Enemy, 3, 3, 1, Goblin, Mage, -, -, nombre=Gruulob, terror=Invocar Orcos, invoca_goblins=1\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let caster = enemy_named(&board, "Gruulob");
    let mut dice = ScriptedDice::new(Vec::new()).with_d6([1]);
    let events = board.cast_terror(caster, 0, None, &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::MonstersSummoned { count: 4, .. }))
    );
    let goblins = board
        .entities
        .iter()
        .filter(|e| e.name() == "Goblin")
        .count();
    assert_eq!(goblins, 4);
}

#[test]
fn at_will_dread_spell_does_not_consume_use() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #111#\n\
         #111#\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 3, 3, 1, Abomination, Warrior, -, -, terror=Canalizar el Terror*, nombre=Engendro\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let caster = enemy_named(&board, "Engendro");
    let mut dice = ScriptedDice::new(Vec::new()).with_d6([6, 4]);
    board.cast_terror(caster, 0, Some(hero), &mut dice);
    assert!(!board.entity(caster).unwrap().terror_used[0]);
    board.entity_mut(hero).unwrap().vitality.body = 6;
    let events = board.cast_terror(caster, 0, Some(hero), &mut dice);
    assert!(events.iter().any(|e| matches!(e, Event::SpellCast { .. })));
    assert_eq!(board.entity(hero).unwrap().vitality.body, 5); // dado 4 = 1 PC
}

#[test]
fn tejemuerte_silencing_snare_casts_at_end_of_hero_turn() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #111#\n\
         #111#\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 3, 3, 1, Abomination, Warrior, -, -, terror=Canalizar el Terror*, trampa_silencio=1, nombre=Tejemuerte\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let caster = enemy_named(&board, "Tejemuerte");
    let before = board.entity(hero).unwrap().vitality.body;
    let mut dice = ScriptedDice::new(Vec::new()).with_d6([6]);
    let events = board.silencing_snare(hero, &mut dice);
    assert!(
        events.iter().any(|e| matches!(e, Event::SpellCast { .. })),
        "{events:?}"
    );
    assert_eq!(board.entity(hero).unwrap().vitality.body, before - 2);

    // Si no puede actuar (aturdida), no lanza.
    board.entity_mut(caster).unwrap().stunned_turns = 1;
    board.entity_mut(hero).unwrap().vitality.body = 4;
    let events = board.silencing_snare(hero, &mut dice);
    assert!(events.is_empty(), "{events:?}");
}

#[test]
fn bola_de_fuego_alias_uses_fireball_effect() {
    let spell = rolegame::game::terror::by_name("Bola de Fuego").unwrap();
    assert_eq!(spell.name, "Bola de Fuego");
    assert_eq!(spell.effect, rolegame::game::TerrorEffect::Fireball);
}

#[test]
fn ranged_enemy_uses_one_die_against_adjacent_hero() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #111#\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 1, GoblinArcher, Archer, -, -, ataque=3\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let archer = board.entities.iter().find(|e| e.is_enemy()).unwrap().id;
    let mut dice = ScriptedDice::new(vec![
        rolegame::dice::DiceFace::Skull,
        rolegame::dice::DiceFace::Skull,
        rolegame::dice::DiceFace::Skull,
        rolegame::dice::DiceFace::WhiteShield,
    ])
    .with_fallback_face(rogame_face());
    let events = board.attack_action(archer, hero, None, &mut dice);
    let dice_used = events.iter().find_map(|e| match e {
        Event::AttackResolved { attack_dice, .. } => Some(*attack_dice),
        _ => None,
    });
    assert_eq!(dice_used, Some(1));
}

fn rogame_face() -> rolegame::dice::DiceFace {
    rolegame::dice::DiceFace::WhiteShield
}
