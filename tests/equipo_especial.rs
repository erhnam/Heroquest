//! Equipo especial de La Luna del Terror: Abrojos.

use rolegame::dice::{DiceFace, ScriptedDice};
use rolegame::entity::hero::new_hero;
use rolegame::entity::{EntityId, EntityType, Position};
use rolegame::game::shop;
use rolegame::game::{Board, CardPool, Direction, Event};
use rolegame::map::Map;
use rolegame::turn::HeroTurnState;

fn turn_with(movement: u8) -> HeroTurnState {
    HeroTurnState {
        movement_total: movement,
        movement_remaining: movement,
        pending_move: None,
        moved: false,
        action_taken: false,
        turn_over: false,
        must_leave: false,
        door_crossed: false,
        allow_split_move: false,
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
fn abrojos_en_tienda_y_compra() {
    let pool = CardPool::for_campaign("luna");
    let catalog = shop::catalog_for_pool(false, &pool);
    let item = catalog
        .iter()
        .find(|i| i.id == "luna_abrojos")
        .expect("Abrojos deben estar en la tienda con el pool de Luna");
    assert_eq!(item.price, 100);
    assert!(matches!(item.effect, shop::ShopEffect::Abrojos));

    for class in ["Barbarian", "Mage", "Rogue", "Monk", "WarriorPriest"] {
        let mut hero = new_hero("H", class, None, Position::new(1, 1), 1);
        hero.gold = 100;
        let result = shop::apply_purchase(&mut hero, item);
        assert!(result.is_ok(), "falló {class}: {result:?}");
        assert_eq!(hero.abrojos, 1);
        assert_eq!(hero.gold, 0);
    }
}

#[test]
fn abrojos_solo_en_casilla_transitada_y_se_gastan() {
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #1111#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 4, 1, 1, Goblin, Minion, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let mut dice = ScriptedDice::new(vec![DiceFace::WhiteShield]);
    board.entity_mut(hero).unwrap().abrojos = 1;

    // Aún no ha pasado por (2,1): no se puede colocar allí.
    let events = board.use_abrojos(hero, Position::new(2, 1));
    assert!(
        events
            .iter()
            .any(|e| e.text().contains("por la que hayas pasado"))
    );
    assert_eq!(board.entity(hero).unwrap().abrojos, 1);

    // Se mueve a (2,1) y ya puede colocar Abrojos en (1,1) y (2,1).
    let mut turn = turn_with(4);
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert_eq!(board.position_of(hero), Some(Position::new(2, 1)));
    let events = board.use_abrojos(hero, Position::new(1, 1));
    assert!(events.iter().any(|e| e.text().contains("Ficha de Abrojos")));
    assert!(board.abrojos_at(Position::new(1, 1)));
    assert_eq!(board.entity(hero).unwrap().abrojos, 0);

    // Sin más Abrojos no se puede volver a usar.
    let events = board.use_abrojos(hero, Position::new(2, 1));
    assert!(events.iter().any(|e| e.text().contains("no lleva Abrojos")));
}

#[test]
fn abrojos_detienen_movimiento_salvo_escudo_blanco_y_se_retiran_al_terminar() {
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #1111#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 4, 1, 1, Goblin, Minion, -",
    )
    .unwrap();

    // Escudo Blanco: puede continuar su movimiento.
    let mut board = Board::new(map.clone());
    let hero = hero_id(&board);
    board.entity_mut(hero).unwrap().abrojos = 1;
    let events = board.use_abrojos(hero, Position::new(1, 1));
    assert!(events.iter().any(|e| e.text().contains("Ficha de Abrojos")));
    let mut dice = ScriptedDice::new(vec![DiceFace::WhiteShield]);
    let mut turn = turn_with(4);
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    let events = board.move_step(hero, Direction::West, &mut turn, &mut dice);
    assert!(events.iter().any(|e| e.text().contains("Escudo Blanco")));
    assert_eq!(board.position_of(hero), Some(Position::new(1, 1)));
    assert_eq!(turn.movement_remaining, 2);
    assert!(board.abrojos_at(Position::new(1, 1)));

    // Cualquier otro resultado termina su movimiento.
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    board.entity_mut(hero).unwrap().abrojos = 1;
    board.use_abrojos(hero, Position::new(1, 1));
    let mut dice = ScriptedDice::new(vec![DiceFace::BlackShield]);
    let mut turn = turn_with(4);
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    let events = board.move_step(hero, Direction::West, &mut turn, &mut dice);
    assert!(
        events
            .iter()
            .any(|e| e.text().contains("movimiento termina"))
    );
    assert_eq!(turn.movement_remaining, 0);
    assert_eq!(board.position_of(hero), Some(Position::new(1, 1)));

    // Si un ser termina su turno sobre la ficha, se retira.
    board.remove_abrojos_under(hero);
    assert!(!board.abrojos_at(Position::new(1, 1)));
}

#[test]
fn abrojos_detienen_tambien_a_un_monstruo() {
    let map = Map::parse(
        "[TILES]\n\
         ########\n\
         #111111#\n\
         ########\n\
         [ENTITIES]\n\
         Hero, 6, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 1, 1, 1, Orc, Warrior, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.update_visibility();
    let enemy = enemy_id(&board);
    board.entity_mut(enemy).unwrap().active = true;
    board.abrojos.push(Position::new(4, 1));
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull]).with_fallback_face(DiceFace::Skull);
    let events = board.act_enemy(enemy, &mut dice);
    assert!(events.iter().any(|e| e.text().contains("Abrojos")));
    assert_eq!(board.position_of(enemy), Some(Position::new(4, 1)));
    assert!(!events.iter().any(|e| matches!(
        e,
        Event::MonsterMoved { to, .. } if to.x > 4
    )));
    // Terminó su turno sobre la ficha: se retira.
    assert!(!board.abrojos_at(Position::new(4, 1)));
}

#[test]
fn bomba_de_humo_en_tienda_y_compra() {
    let pool = CardPool::for_campaign("luna");
    let catalog = shop::catalog_for_pool(false, &pool);
    let item = catalog
        .iter()
        .find(|i| i.id == "luna_bomba_humo")
        .expect("Bomba de Humo debe estar en la tienda con el pool de Luna");
    assert_eq!(item.price, 100);
    assert!(matches!(item.effect, shop::ShopEffect::SmokeBomb));
    let mut hero = new_hero("H", "Mage", None, Position::new(1, 1), 1);
    hero.gold = 100;
    assert!(shop::apply_purchase(&mut hero, item).is_ok());
    assert_eq!(hero.smoke_bombs, 1);
    assert_eq!(hero.gold, 0);
}

#[test]
fn bomba_de_humo_permite_atravesar_al_monstruo_y_se_disipa() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 1, Orc, Warrior, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.update_visibility();
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    board.entity_mut(enemy).unwrap().active = true;
    board.entity_mut(hero).unwrap().smoke_bombs = 1;

    // Sin humo, el monstruo bloquea el paso.
    let mut dice = ScriptedDice::new(vec![DiceFace::WhiteShield]);
    let mut turn = turn_with(4);
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(events.iter().any(|e| matches!(e, Event::Blocked { .. })));
    assert_eq!(board.position_of(hero), Some(Position::new(1, 1)));

    // Con humo, se puede atravesar su casilla.
    let events = board.use_smoke_bomb(hero, enemy);
    assert!(events.iter().any(|e| e.text().contains("Bomba de Humo")));
    assert!(board.entity(enemy).unwrap().smoked);
    assert_eq!(board.entity(hero).unwrap().smoke_bombs, 0);
    let mut turn = turn_with(4);
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(!events.iter().any(|e| matches!(e, Event::Blocked { .. })));
    assert_eq!(board.position_of(hero), Some(Position::new(2, 1)));
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(!events.iter().any(|e| matches!(e, Event::Blocked { .. })));
    assert_eq!(board.position_of(hero), Some(Position::new(3, 1)));

    // Al llegar su próximo turno, la nube se disipa.
    let events = board.act_enemy(enemy, &mut dice);
    assert!(events.iter().any(|e| e.text().contains("se disipa")));
    assert!(!board.entity(enemy).unwrap().smoked);
}

#[test]
fn bomba_de_humo_exige_monstruo_adyacente() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 3, 1, 1, Orc, Warrior, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    board.entity_mut(hero).unwrap().smoke_bombs = 1;
    let events = board.use_smoke_bomb(hero, enemy);
    assert!(events.iter().any(|e| e.text().contains("adyacente")));
    assert_eq!(board.entity(hero).unwrap().smoke_bombs, 1);
    assert!(!board.entity(enemy).unwrap().smoked);
}

#[test]
fn mapa_de_luna_entrega_abrojos_en_el_cofre() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Equipment, 1, Abrojos del cofre, abrojos",
    )
    .unwrap();
    let special = &map.special_treasures[0];
    assert_eq!(special.equipment.as_deref(), Some("abrojos"));
    assert_eq!(special.equipment_count, 1);
}
