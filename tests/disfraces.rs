//! Disfraces y Fichas de Reputación de La Luna del Terror.

use rolegame::dice::ScriptedDice;
use rolegame::game::event::Action;
use rolegame::game::{Board, EffectContext, GameState};
use rolegame::map::Map;

fn map_with_flag() -> Map {
    Map::parse(
        "[TILES]\n\
         #########\n\
         #1111111#\n\
         #########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 5, 1, 1, Orc, Warrior, -\n\
         Wandering, Espectro\n\
         WanderingSinDisfraz, Guardia Mágico\n\
         [DISGUISE]\n\
         [REPUTATION]\n\
         1\n",
    )
    .unwrap()
}

#[test]
fn disfraz_y_reputacion_inicial_se_cargan_del_mapa() {
    let map = map_with_flag();
    assert!(map.disguise);
    assert_eq!(map.reputation, 1);
    assert_eq!(map.wandering, vec!["Espectro".to_string()]);
    assert_eq!(
        map.wandering_undisguised,
        Some(vec!["Guardia Mágico".to_string()])
    );
    let board = Board::new(map);
    assert!(board.disguised);
    assert_eq!(board.reputation, 1);
}

#[test]
fn alternar_disfraz_y_gastar_reputacion() {
    let map = map_with_flag();
    let mut board = Board::new(map);
    let events = board.toggle_disguise();
    assert!(events.iter().any(|e| e.text().contains("quita")));
    assert!(!board.disguised);
    let events = board.toggle_disguise();
    assert!(events.iter().any(|e| e.text().contains("pone")));
    assert!(board.disguised);
    assert!(board.spend_reputation(1));
    assert_eq!(board.reputation, 0);
    assert!(!board.spend_reputation(1));
}

#[test]
fn accion_toggle_disguise_y_efectos_de_reputacion() {
    let map = map_with_flag();
    let mut state = GameState::with_dice(map, Box::new(ScriptedDice::new(vec![])));
    assert!(state.board.disguised);
    let flat = state.apply(Action::ToggleDisguise);
    assert!(flat.iter().any(|e| e.text().contains("quita")));
    assert!(!state.board.disguised);

    let mut board = Board::new(
        Map::parse(
            "[TILES]\n\
             #######\n\
             #11111#\n\
             #######\n\
             [ENTITIES]\n\
             Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
             [EFFECT]\n\
             id = reputacion_prueba\n\
             trigger = inicio\n\
             accion = reputacion:1\n\
             accion = gastar_oro:200\n\
             accion = gastar_reputacion:1\n",
        )
        .unwrap(),
    );
    let hero = board.living_heroes()[0];
    board.entity_mut(hero).unwrap().gold = 250;
    let events = board.fire_effects(
        rolegame::map::EffectTrigger::Start,
        EffectContext {
            hero: Some(hero),
            ..Default::default()
        },
    );
    assert_eq!(board.reputation, 0);
    assert_eq!(board.entity(hero).unwrap().gold, 50);
    assert!(!events.is_empty());
}
