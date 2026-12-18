//! Resumen de misión, estadísticas y pistas de Mentor.

use rolegame::dice::ScriptedDice;
use rolegame::entity::EntityId;
use rolegame::game::{Event, GameState, MissionStats};
use rolegame::map::Map;

#[test]
fn mission_stats_record_key_events() {
    let mut stats = MissionStats::default();
    stats.record(&Event::EnemyDied {
        enemy: EntityId(1),
        name: "Goblin".into(),
    });
    stats.record(&Event::TrapTriggered {
        hero: EntityId(2),
        name: "Bárbaro".into(),
        pos: rolegame::entity::Position::new(2, 2),
        kind: rolegame::map::TrapType::Spear,
        damage: 1,
        dodged: false,
        faces: Vec::new(),
    });
    stats.record(&Event::TrapDisarmed {
        hero: EntityId(2),
        name: "Bárbaro".into(),
        pos: rolegame::entity::Position::new(2, 2),
        kind: rolegame::map::TrapType::Spear,
        face: rolegame::dice::DiceFace::Skull,
    });
    stats.record(&Event::SecretDoorDiscovered {
        pos: rolegame::entity::Position::new(3, 3),
    });
    stats.record(&Event::GoldFound {
        hero: EntityId(2),
        name: "Bárbaro".into(),
        amount: 100,
        card: None,
    });
    stats.record(&Event::ArmorFound {
        hero: EntityId(2),
        name: "Bárbaro".into(),
        armor: "Yelmo".into(),
    });
    stats.record(&Event::AttackResolved {
        attacker: EntityId(2),
        attacker_name: "Bárbaro".into(),
        defender: EntityId(1),
        defender_name: "Orco".into(),
        attack_dice: 3,
        attack_hits: 2,
        attack_faces: Vec::new(),
        defense_dice: 2,
        defense_blocks: 1,
        defense_faces: Vec::new(),
        defender_is_hero: false,
        damage: 1,
        killed: false,
        blunt: false,
        stunned: false,
    });
    assert_eq!(stats.monsters_killed, 1);
    assert_eq!(stats.traps_triggered, 1);
    assert_eq!(stats.traps_disarmed, 1);
    assert_eq!(stats.secret_doors_found, 1);
    assert_eq!(stats.gold_found, 100);
    assert_eq!(stats.objects_found, 1);
    assert_eq!(stats.damage_dealt, 1);
    assert_eq!(stats.damage_taken, 1);
}

#[test]
fn mission_summary_reflects_board_and_roundtrip() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1122.#\n\
         #1^22.#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 4, 1, 2, Goblin, Minion, -",
    )
    .unwrap();
    let mut game = GameState::with_dice(
        map,
        Box::new(ScriptedDice::new(vec![]).with_fallback_face(rolegame::dice::DiceFace::Skull)),
    );
    game.stats = MissionStats {
        steps: 7,
        monsters_killed: 2,
        gold_found: 40,
        ..MissionStats::default()
    };
    let summary = game.mission_summary();
    assert_eq!(summary.rounds, 1);
    assert_eq!(summary.steps, 7);
    assert_eq!(summary.monsters_killed, 2);
    assert_eq!(summary.monsters_remaining, 1);
    assert_eq!(summary.traps_remaining, 1);
    assert_eq!(summary.gold_found, 40);
    assert_eq!(summary.heroes_alive, 1);

    let snapshot = game.snapshot().unwrap();
    let restored = GameState::from_save_data(snapshot).unwrap();
    assert_eq!(restored.stats, game.stats);
}

#[test]
fn combat_damage_distribution_is_coherent() {
    let dist = rolegame::game::combat::damage_distribution(1, 0, false, false);
    assert!((dist.iter().sum::<f32>() - 1.0).abs() < 0.001);
    assert!((dist[0] - 0.5).abs() < 0.001);
    assert!((dist[1] - 0.5).abs() < 0.001);

    let dist = rolegame::game::combat::damage_distribution(2, 1, false, false);
    assert!((dist.iter().sum::<f32>() - 1.0).abs() < 0.001);
    assert!(dist[0] > dist[1] || dist[0] > 0.0);

    let blunt = rolegame::game::combat::damage_distribution(1, 0, false, true);
    assert!((blunt[1] - 1.0 / 3.0).abs() < 0.001);
}

#[test]
fn intangible_furniture_house_rule() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #11.#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Furniture, 2, 1, 1, Mesa, T, 1, 1",
    )
    .unwrap();
    let mut board = rolegame::game::Board::new(map);
    assert!(board.blocking_furniture_at(2, 1).is_some());
    board.intangible_furniture = true;
    assert!(board.blocking_furniture_at(2, 1).is_none());
}
