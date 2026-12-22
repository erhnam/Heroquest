//! Reglas de agua, apnea, respiración mágica y Orbe de Respiración Acuática.

use rolegame::dice::{DiceFace, ScriptedDice};
use rolegame::entity::{EntityId, EntityType};
use rolegame::game::GameState;
use rolegame::game::event::InventorySlot;
use rolegame::map::Map;

fn hero_id(board: &rolegame::game::Board) -> EntityId {
    board
        .entities
        .iter()
        .find(|e| e.entity_type == EntityType::Hero)
        .unwrap()
        .id
}

#[test]
fn agua_magica_da_movimiento_y_convierte_dano_en_mental() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Elf, short_sword\n\
         [WATER]\n\
         inmersion=total\n\
         respiracion=magica\n\
         movimiento=1\n\
         dano_mente=1\n",
    )
    .unwrap();
    let state = GameState::with_dice(map, Box::new(ScriptedDice::new(vec![])));
    let hero = state.board.living_heroes()[0];
    let entity = state.board.entity(hero).unwrap();
    assert!(entity.water_breathing);
    assert!(entity.water_damage_to_mind);
    assert!(entity.water_movement_bonus);
    // 2 dados normales + 1 dado de movimiento acuático.
    assert_eq!(state.turn.movement_total, 3);

    let (body, mind) = (entity.vitality.body, entity.vitality.mind);
    let mut board = state.board;
    board.entity_mut(hero).unwrap().take_damage(2);
    let entity = board.entity(hero).unwrap();
    assert_eq!(entity.vitality.body, body, "el daño va a Mente");
    assert_eq!(entity.vitality.mind, mind - 2);
}

#[test]
fn chimenea_azul_restaura_mente_una_vez_por_heroe() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [WATER]\n\
         inmersion=total\n\
         respiracion=magica\n\
         chimenea=1\n",
    )
    .unwrap();
    let mut board = rolegame::game::Board::new(map);
    let hero = hero_id(&board);
    let max_mind = board.entity(hero).unwrap().vitality.max_mind;
    board.entity_mut(hero).unwrap().vitality.mind = 1;
    let events = board.start_hero_water(hero);
    assert!(events.iter().any(|e| e.text().contains("chimenea")));
    assert_eq!(board.entity(hero).unwrap().vitality.mind, max_mind);
    // Solo una vez por Héroe.
    board.entity_mut(hero).unwrap().vitality.mind = 1;
    let events = board.start_hero_water(hero);
    assert!(events.is_empty());
    assert_eq!(board.entity(hero).unwrap().vitality.mind, 1);
}

#[test]
fn apnea_sin_orbe_mata_a_los_siete_turnos_y_el_orbe_protege() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [WATER]\n\
         inmersion=total\n\
         respiracion=orbes\n\
         apnea=2\n",
    )
    .unwrap();
    let mut board = rolegame::game::Board::new(map);
    let hero = hero_id(&board);
    assert_eq!(board.entity(hero).unwrap().water_air, 2);
    let mut dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::WhiteShield);
    board.end_turn_hazards(hero, &mut dice);
    assert!(board.entity(hero).unwrap().is_alive());
    assert_eq!(board.entity(hero).unwrap().water_air, 1);
    board.end_turn_hazards(hero, &mut dice);
    assert!(
        !board.entity(hero).unwrap().is_alive(),
        "muere al agotar el aire"
    );

    // Con Orbe el aire se recarga y no muere.
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [WATER]\n\
         inmersion=total\n\
         respiracion=orbes\n\
         apnea=2\n",
    )
    .unwrap();
    let mut board = rolegame::game::Board::new(map);
    let hero = hero_id(&board);
    board.entity_mut(hero).unwrap().water_orbs = 1;
    for _ in 0..5 {
        board.end_turn_hazards(hero, &mut dice);
    }
    assert!(board.entity(hero).unwrap().is_alive());
    assert_eq!(board.entity(hero).unwrap().water_air, 2);
}

#[test]
fn orbe_se_comparte_solo_con_heroe_adyacente_en_mision_acuatica() {
    let map = Map::parse(
        "[TILES]\n\
         #########\n\
         #1111111#\n\
         #########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Hero, 2, 1, 1, Human, Dwarf, short_sword\n\
         Hero, 5, 1, 1, Human, Mage, dagger\n\
         [WATER]\n\
         inmersion=total\n\
         respiracion=orbes\n\
         apnea=7\n",
    )
    .unwrap();
    let mut board = rolegame::game::Board::new(map);
    board.mission_started = true;
    let heroes = board.living_heroes();
    let (a, b, c) = (heroes[0], heroes[1], heroes[2]);
    board.entity_mut(a).unwrap().water_orbs = 2;
    assert!(board.transfer_check(a, b, InventorySlot::WaterOrb).is_ok());
    assert!(board.transfer_check(a, c, InventorySlot::WaterOrb).is_err());
    board.transfer_item(a, b, InventorySlot::WaterOrb);
    assert_eq!(board.entity(a).unwrap().water_orbs, 1);
    assert_eq!(board.entity(b).unwrap().water_orbs, 1);
    board.transfer_item(a, c, InventorySlot::WaterOrb);
    assert_eq!(
        board.entity(a).unwrap().water_orbs,
        1,
        "no se comparte a distancia"
    );
}

#[test]
fn tsqt_catacumbas_y_torre_del_agua_usan_sus_reglas() {
    let m8 = Map::load("maps/tsqt/mision08.txt").unwrap();
    let w8 = m8.water.as_ref().expect("M8 debe tener [WATER]");
    assert!(w8.magical_breathing);
    assert!(w8.damage_to_mind);
    assert!(w8.movement_die_bonus);
    assert_eq!(w8.blue_chimney_room, Some(21));

    let m11 = Map::load("maps/tsqt/mision11.txt").unwrap();
    let w11 = m11.water.as_ref().expect("M11 debe tener [WATER]");
    assert!(!w11.magical_breathing);
    assert_eq!(w11.apnea_turns, 7);
    assert!(!m11.special_treasures.iter().all(|t| t.equipment.is_none()));
}
