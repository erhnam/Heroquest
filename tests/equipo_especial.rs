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
        primary_taken: false,
        search_taken: false,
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
fn abrojos_colocados_en_el_mapa_son_trampas_activas() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [OBJECTS]\n\
         Overlay, 3, 1, 1, Abrojos, 1, 1",
    )
    .unwrap();
    let mut board = Board::new(map);
    assert!(board.abrojos_at(Position::new(3, 1)));
    let hero = hero_id(&board);
    let mut dice = ScriptedDice::new(vec![DiceFace::BlackShield]);
    let mut turn = turn_with(4);
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(
        events.iter().any(|e| e.text().contains("Abrojos")),
        "{events:?}"
    );
    assert_eq!(board.position_of(hero), Some(Position::new(3, 1)));
    assert_eq!(turn.movement_remaining, 0);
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

// --- Alquimia: mazo, Reactivos, Estuche y Destino Imprevisible ---

use rolegame::game::TreasureDeck;
use rolegame::game::alchemy::{AlchemyDeck, ReagentKind};

#[test]
fn mazo_de_alquimia_tiene_las_20_pociones_de_luna() {
    let full = AlchemyDeck::full();
    assert_eq!(full.remaining(), 20);
    let luna = CardPool::for_campaign("luna");
    let from_pool = AlchemyDeck::from_pool(&luna);
    assert_eq!(from_pool.remaining(), 20);
    assert!(
        from_pool
            .ids()
            .iter()
            .any(|id| id == "luna_pocion_destino_imprevisible")
    );
    assert_eq!(
        AlchemyDeck::from_pool(&CardPool::base_only()).remaining(),
        0
    );

    let mut deck = AlchemyDeck::full();
    let mut dice = ScriptedDice::new(vec![]).with_fallback_d6(3);
    deck.shuffle(&mut dice);
    assert_eq!(deck.remaining(), 20);
    assert!(deck.draw().is_some());
    assert_eq!(deck.remaining(), 19);
}

#[test]
fn estuche_de_reactivos_en_tienda_y_compra() {
    let pool = CardPool::for_campaign("luna");
    let catalog = shop::catalog_for_pool(false, &pool);
    let item = catalog
        .iter()
        .find(|i| i.id == "luna_estuche_reactivos")
        .expect("Estuche de Reactivos debe estar en la tienda con el pool de Luna");
    assert_eq!(item.price, 400);
    assert!(matches!(item.effect, shop::ShopEffect::ReagentCase));
    let mut hero = new_hero("H", "Mage", None, Position::new(1, 1), 1);
    hero.gold = 400;
    assert!(shop::apply_purchase(&mut hero, item).is_ok());
    assert_eq!(hero.reagent_case_uses, 5);
    assert_eq!(hero.gold, 0);

    // No se puede comprar un segundo estuche mientras conserve usos.
    hero.gold = 400;
    assert!(shop::apply_purchase(&mut hero, item).is_err());
    assert_eq!(hero.gold, 400);
}

fn alchemy_board() -> Board {
    let map = Map::parse(
        "[TILES]\n\
         ########\n\
         #111111#\n\
         #111111#\n\
         #111111#\n\
         ########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Furniture, 2, 1, 1, Banco del alquimista, B, 3, 2",
    )
    .unwrap();
    Board::new(map)
}

#[test]
fn estuche_elabora_pociones_junto_al_banco_y_gasta_usos() {
    let mut board = alchemy_board();
    let hero = hero_id(&board);
    board.entity_mut(hero).unwrap().reagents = vec![
        ReagentKind::MysteriousFlower.id().to_string(),
        ReagentKind::SacredPlant.id().to_string(),
        ReagentKind::UnknownIngredient.id().to_string(),
    ];
    board.entity_mut(hero).unwrap().reagent_case_uses = 2;

    let mut dice = ScriptedDice::new(vec![]).with_fallback_d6(1);
    let mut turn = turn_with(4);
    let events = board.craft_potion(hero, 0, 0, &mut turn, &mut dice);
    assert!(
        events
            .iter()
            .any(|e| e.text().contains("Poción de Destreza"))
    );
    assert_eq!(board.entity(hero).unwrap().reagent_case_uses, 1);
    assert!(turn.action_taken);
    assert_eq!(board.entity(hero).unwrap().reagents.len(), 2);
    assert!(
        board
            .entity(hero)
            .unwrap()
            .potions
            .iter()
            .any(|p| p.name == "Poción de Destreza")
    );

    // Sin acción disponible no se puede volver a elaborar.
    let events = board.craft_potion(hero, 0, 0, &mut turn, &mut dice);
    assert!(events.iter().any(|e| e.text().contains("Ya has realizado")));
    assert_eq!(board.entity(hero).unwrap().reagent_case_uses, 1);

    // Nueva acción: Planta Sagrada -> Agua Bendita; gasta el último uso.
    let mut turn = turn_with(4);
    let events = board.craft_potion(hero, 0, 1, &mut turn, &mut dice);
    assert!(events.iter().any(|e| e.text().contains("Agua Bendita")));
    assert_eq!(board.entity(hero).unwrap().holy_water, 1);
    assert_eq!(board.entity(hero).unwrap().reagent_case_uses, 0);
    assert!(events.iter().any(|e| e.text().contains("se ha agotado")));
}

#[test]
fn ingrediente_desconocido_y_destino_imprevisible_roban_del_mazo() {
    let mut board = alchemy_board();
    let hero = hero_id(&board);
    board.entity_mut(hero).unwrap().reagents =
        vec![ReagentKind::UnknownIngredient.id().to_string()];
    board.entity_mut(hero).unwrap().reagent_case_uses = 5;
    board.alchemy_deck = AlchemyDeck::from_ids(vec!["luna_pocion_defensa".to_string()]);
    let mut dice = ScriptedDice::new(vec![]);
    let mut turn = turn_with(4);
    let events = board.craft_potion(hero, 0, 0, &mut turn, &mut dice);
    assert!(
        events
            .iter()
            .any(|e| e.text().contains("Poción de Defensa"))
    );
    assert!(board.alchemy_deck.is_empty());
    assert!(
        board
            .entity(hero)
            .unwrap()
            .potions
            .iter()
            .any(|p| p.name == "Poción de Defensa")
    );

    let mut board = alchemy_board();
    let hero = hero_id(&board);
    let unpredictable =
        rolegame::game::alchemy::potion_from_catalog("Poción de Destino Imprevisible").unwrap();
    board.entity_mut(hero).unwrap().potions.push(unpredictable);
    board.alchemy_deck = AlchemyDeck::from_ids(vec!["luna_pocion_destreza".to_string()]);
    let mut turn = turn_with(4);
    let events = board.drink_potion(hero, 0, &mut turn, &mut dice);
    assert!(
        events
            .iter()
            .any(|e| e.text().contains("Poción de Destreza"))
    );
    assert!(board.entity(hero).unwrap().dexterity_ready);
    assert!(board.entity(hero).unwrap().potions.is_empty());
    assert!(board.alchemy_deck.is_empty());
}

#[test]
fn consumir_reactivo_y_buscar_pocion_al_azar() {
    let mut board = alchemy_board();
    let hero = hero_id(&board);
    board.entity_mut(hero).unwrap().reagents = vec![
        ReagentKind::MysteriousFlower.id().to_string(),
        ReagentKind::SacredPlant.id().to_string(),
    ];
    board.entity_mut(hero).unwrap().vitality.body = 2;
    board.entity_mut(hero).unwrap().vitality.max_body = 5;
    board.entity_mut(hero).unwrap().vitality.mind = 1;
    board.entity_mut(hero).unwrap().vitality.max_mind = 3;
    let events = board.consume_reagent(hero, 0);
    assert!(events.iter().any(|e| e.text().contains("Flor Misteriosa")));
    assert_eq!(board.entity(hero).unwrap().vitality.body, 3);
    let events = board.consume_reagent(hero, 0);
    assert!(events.iter().any(|e| e.text().contains("Planta Sagrada")));
    assert_eq!(board.entity(hero).unwrap().vitality.mind, 2);

    // Tesoro "Poción al azar" y directiva Reagent.
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Treasure, 1, Poción al azar (primera), 0, Alquimia\n\
         Reagent, 1, Flor del alijo, flor_misteriosa",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    board.alchemy_deck = AlchemyDeck::from_ids(vec!["luna_pocion_heroica".to_string()]);
    let mut dice = ScriptedDice::new(vec![]);
    let mut deck = TreasureDeck::full();
    let mut turn = turn_with(4);
    let events = board.search_treasure(hero, &mut turn, &mut dice, &mut deck);
    assert!(events.iter().any(|e| e.text().contains("Alquimia")));
    assert!(
        board
            .entity(hero)
            .unwrap()
            .potions
            .iter()
            .any(|p| p.name == "Poción Heroica")
    );
    let mut turn = turn_with(4);
    board.search_treasure(hero, &mut turn, &mut dice, &mut deck);
    // Un segundo tesoro de la misma sala exige otro héroe/búsqueda: se
    // comprueba la directiva Reagent en un tablero aparte.
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Reagent, 1, Flor del alijo, flor_misteriosa",
    )
    .unwrap();
    assert_eq!(
        map.special_treasures[0].reagent.as_deref(),
        Some("flor_misteriosa")
    );
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let mut turn = turn_with(4);
    board.search_treasure(hero, &mut turn, &mut dice, &mut deck);
    assert_eq!(
        board.entity(hero).unwrap().reagents,
        vec!["flor_misteriosa".to_string()]
    );
}

#[test]
fn estuche_exige_banco_de_alquimista() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    board.entity_mut(hero).unwrap().reagents = vec![ReagentKind::MysteriousFlower.id().to_string()];
    board.entity_mut(hero).unwrap().reagent_case_uses = 5;
    let mut dice = ScriptedDice::new(vec![]);
    let mut turn = turn_with(4);
    let events = board.craft_potion(hero, 0, 0, &mut turn, &mut dice);
    assert!(
        events
            .iter()
            .any(|e| e.text().contains("Banco de Alquimista"))
    );
    assert_eq!(board.entity(hero).unwrap().reagent_case_uses, 5);
    assert_eq!(board.entity(hero).unwrap().reagents.len(), 1);
}

// --- Capa Élfica de Paso ---

fn elfo_cloak_board(hero_class: &str) -> (Board, EntityId) {
    let map = Map::parse(&format!(
        "[TILES]\n\
         #########\n\
         #111#222#\n\
         #########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, {hero_class}, short_sword"
    ))
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    board
        .entity_mut(hero)
        .unwrap()
        .artifacts
        .push("capa_elfica_paso".to_string());
    board.entity_mut(hero).unwrap().capa_elfica_uses = 3;
    (board, hero)
}

#[test]
fn capa_elfica_cruza_pared_gasta_usos_y_se_descarta_al_tercero() {
    let (mut board, hero) = elfo_cloak_board("Elfo");
    let mut dice = ScriptedDice::new(vec![]);
    let mut turn = turn_with(10);
    for _ in 0..3 {
        let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
        assert!(!events.iter().any(|e| matches!(e, Event::Blocked { .. })));
    }
    assert_eq!(board.position_of(hero), Some(Position::new(4, 1)));
    assert_eq!(board.entity(hero).unwrap().capa_elfica_uses, 2);
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(!events.iter().any(|e| matches!(e, Event::Blocked { .. })));
    assert_eq!(board.position_of(hero), Some(Position::new(5, 1)));

    // Dos cruces más (vuelta y nueva ida) agotan los tres usos.
    for _ in 0..2 {
        let events = board.move_step(hero, Direction::West, &mut turn, &mut dice);
        assert!(!events.iter().any(|e| matches!(e, Event::Blocked { .. })));
    }
    assert_eq!(board.entity(hero).unwrap().capa_elfica_uses, 1);
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(events.iter().any(|e| e.text().contains("último uso")));
    assert_eq!(board.entity(hero).unwrap().capa_elfica_uses, 0);
    assert!(
        !board
            .entity(hero)
            .unwrap()
            .artifacts
            .iter()
            .any(|a| a == "capa_elfica_paso")
    );
    // Sale del muro al suelo, pero ya no puede volver a cruzarlo.
    let events = board.move_step(hero, Direction::West, &mut turn, &mut dice);
    assert!(!events.iter().any(|e| matches!(e, Event::Blocked { .. })));
    assert_eq!(board.position_of(hero), Some(Position::new(3, 1)));
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(events.iter().any(|e| matches!(e, Event::Blocked { .. })));
}

#[test]
fn capa_elfica_solo_la_usa_una_elfa() {
    let (mut board, hero) = elfo_cloak_board("Barbarian");
    let mut dice = ScriptedDice::new(vec![]);
    let mut turn = turn_with(10);
    for _ in 0..3 {
        board.move_step(hero, Direction::East, &mut turn, &mut dice);
    }
    assert_eq!(board.position_of(hero), Some(Position::new(3, 1)));
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(events.iter().any(|e| matches!(e, Event::Blocked { .. })));
    assert_eq!(board.position_of(hero), Some(Position::new(3, 1)));
    assert_eq!(board.entity(hero).unwrap().capa_elfica_uses, 3);
}

#[test]
fn capa_elfica_queda_atrapado_si_termina_sobre_la_roca() {
    let (mut board, hero) = elfo_cloak_board("Elfo");
    board.entity_mut(hero).unwrap().capa_elfica_uses = 1;
    board.entity_mut(hero).unwrap().position = Position::new(3, 1);
    let mut dice = ScriptedDice::new(vec![]);
    let mut turn = turn_with(1);
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(
        events
            .iter()
            .any(|e| e.text().contains("atrapado para siempre"))
    );
    assert_eq!(board.entity(hero).unwrap().capa_elfica_uses, 0);
    assert!(board.entity(hero).unwrap().trapped_forever);
    let mut turn = turn_with(4);
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(events.iter().any(|e| e.text().contains("atrapado")));
}

// --- Paseo Aéreo ---

#[test]
fn paseo_aereo_cruza_el_foso_y_no_activa_trampas() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1P^11#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    board.entity_mut(hero).unwrap().air_walk = true;
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull]).with_fallback_face(DiceFace::Skull);
    let mut turn = turn_with(5);
    for _ in 0..4 {
        let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
        assert!(
            !events.iter().any(|e| matches!(e, Event::Blocked { .. })),
            "{:?}",
            events.iter().map(|e| e.text()).collect::<Vec<_>>()
        );
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, Event::TrapTriggered { .. }))
        );
    }
    assert_eq!(board.position_of(hero), Some(Position::new(5, 1)));
    assert!(!board.entity(hero).unwrap().in_pit);
    assert_eq!(
        board.entity(hero).unwrap().vitality.body,
        board.entity(hero).unwrap().vitality.max_body
    );
}

#[test]
fn paseo_aereo_exige_casilla_desocupada_al_otro_lado() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1P111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 3, 1, 1, Goblin, Minion, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    board.entity_mut(hero).unwrap().air_walk = true;
    let mut dice = ScriptedDice::new(vec![]);
    let mut turn = turn_with(4);
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(
        events
            .iter()
            .any(|e| e.text().contains("casilla desocupada al otro lado"))
    );
    assert_eq!(board.position_of(hero), Some(Position::new(1, 1)));
    assert!(!board.entity(hero).unwrap().in_pit);
}

#[test]
fn carta_paseo_aereo_activa_el_efecto_en_el_turno() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let mut dice = ScriptedDice::new(vec![]);
    let mut turn = turn_with(4);
    let mut deck = TreasureDeck::with_cards(vec![rolegame::game::TreasureCard::Special {
        id: "espejo_paseo_aereo".to_string(),
    }]);
    board.search_treasure(hero, &mut turn, &mut dice, &mut deck);
    assert!(board.entity(hero).unwrap().air_walk);
    assert!(!board.entity(hero).unwrap().spider_steps);
}

// --- Cenizas de Fénix ---

#[test]
fn cenizas_de_fenix_salvan_a_un_heroe_y_pueden_perderse() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Hero, 2, 1, 1, Human, Elf, short_sword",
    )
    .unwrap();
    let mut board = Board::new(map);
    let holders: Vec<EntityId> = board
        .entities
        .iter()
        .filter(|e| e.is_hero())
        .map(|e| e.id)
        .collect();
    let holder = holders[0];
    let ally = holders[1];
    board
        .entity_mut(holder)
        .unwrap()
        .artifacts
        .push("cenizas_fenix".to_string());
    board.entity_mut(ally).unwrap().vitality.body = 0;
    let mut dice = ScriptedDice::new(vec![]).with_fallback_d6(6);
    let events = board.remove_dead(&mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::ArtifactUsed { .. }))
    );
    assert_eq!(board.entity(ally).unwrap().vitality.body, 1);
    assert!(board.entity(holder).unwrap().phoenix_ashes_used);
    assert!(
        !board
            .entity(holder)
            .unwrap()
            .artifacts
            .iter()
            .any(|a| a == "cenizas_fenix"),
        "con 5-6 las Cenizas se pierden"
    );

    // Con 4 se conserva, pero no puede volver a usarse en la misma misión.
    let mut board = Board::new(
        Map::parse(
            "[TILES]\n\
         #####\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword",
        )
        .unwrap(),
    );
    let hero = hero_id(&board);
    board
        .entity_mut(hero)
        .unwrap()
        .artifacts
        .push("cenizas_fenix".to_string());
    board.entity_mut(hero).unwrap().vitality.body = 0;
    let mut dice = ScriptedDice::new(vec![]).with_fallback_d6(4);
    board.remove_dead(&mut dice);
    assert_eq!(board.entity(hero).unwrap().vitality.body, 1);
    assert!(
        board
            .entity(hero)
            .unwrap()
            .artifacts
            .iter()
            .any(|a| a == "cenizas_fenix")
    );
    board.entity_mut(hero).unwrap().vitality.body = 0;
    board.remove_dead(&mut dice);
    assert!(
        board.entity(hero).is_none_or(|e| !e.is_alive()),
        "las Cenizas ya usadas no pueden volver a salvar en la misma misión"
    );
}

#[test]
fn cenizas_de_fenix_como_reactivo_elabora_curaciones_o_elixir() {
    let mut board = alchemy_board();
    let hero = hero_id(&board);
    board
        .entity_mut(hero)
        .unwrap()
        .artifacts
        .push("cenizas_fenix".to_string());
    board.entity_mut(hero).unwrap().reagent_case_uses = 5;
    let mut dice = ScriptedDice::new(vec![]);
    let mut turn = turn_with(4);
    let events = board.craft_with_phoenix_ashes(hero, 0, &mut turn, &mut dice);
    assert!(events.iter().any(|e| e.text().contains("5 Pociones")));
    assert_eq!(board.entity(hero).unwrap().potions.len(), 5);
    assert_eq!(board.entity(hero).unwrap().reagent_case_uses, 4);
    assert!(
        !board
            .entity(hero)
            .unwrap()
            .artifacts
            .iter()
            .any(|a| a == "cenizas_fenix")
    );

    let mut board = alchemy_board();
    let hero = hero_id(&board);
    board
        .entity_mut(hero)
        .unwrap()
        .artifacts
        .push("cenizas_fenix".to_string());
    board.entity_mut(hero).unwrap().reagent_case_uses = 1;
    let mut turn = turn_with(4);
    let events = board.craft_with_phoenix_ashes(hero, 1, &mut turn, &mut dice);
    assert!(events.iter().any(|e| e.text().contains("Elixir de Vida")));
    let potions = &board.entity(hero).unwrap().potions;
    assert_eq!(potions.len(), 1);
    assert!(matches!(
        potions[0].effect,
        rolegame::entity::shared::PotionEffect::Revive
    ));
    assert_eq!(board.entity(hero).unwrap().reagent_case_uses, 0);
}

// --- Escamas de Elethorn ---

#[test]
fn escamas_de_elethorn_dan_defensa_y_dado_extra_contra_terror() {
    use rolegame::game::terror;

    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Elfo, short_sword\n\
         Enemy, 3, 1, 1, Orc, Warrior, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.update_visibility();
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    let before = board.entity(hero).unwrap().defense_dice();
    board
        .entity_mut(hero)
        .unwrap()
        .armor_items
        .push("elethorn".to_string());
    assert_eq!(board.entity(hero).unwrap().defense_dice(), before + 1);
    assert_eq!(board.entity(hero).unwrap().terror_resist_bonus(), 1);
    assert_eq!(
        rolegame::game::shop::armor_item("elethorn").unwrap().name,
        "Escamas de Elethorn"
    );

    // Congelación Mental: con 1 PM y sin Escamas, una calavera deja 0 PM.
    board.entity_mut(hero).unwrap().vitality.mind = 1;
    board.entity_mut(hero).unwrap().vitality.max_mind = 1;
    board.entity_mut(hero).unwrap().armor_items.clear();
    let spell = terror::by_name("Congelación Mental").unwrap();
    board.entity_mut(enemy).unwrap().terror_spells.push(spell);
    board.entity_mut(enemy).unwrap().terror_used.push(false);
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull]).with_fallback_face(DiceFace::Skull);
    board.cast_terror(enemy, 0, Some(hero), &mut dice);
    assert_eq!(board.entity(hero).unwrap().vitality.mind, 0);

    // Con Escamas tira un dado adicional y un Escudo Blanco conserva 1 PM.
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Elfo, short_sword\n\
         Enemy, 3, 1, 1, Orc, Warrior, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.update_visibility();
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    board.entity_mut(hero).unwrap().vitality.mind = 1;
    board.entity_mut(hero).unwrap().vitality.max_mind = 1;
    board
        .entity_mut(hero)
        .unwrap()
        .armor_items
        .push("elethorn".to_string());
    let spell = terror::by_name("Congelación Mental").unwrap();
    board.entity_mut(enemy).unwrap().terror_spells.push(spell);
    board.entity_mut(enemy).unwrap().terror_used.push(false);
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull, DiceFace::WhiteShield])
        .with_fallback_face(DiceFace::Skull);
    board.cast_terror(enemy, 0, Some(hero), &mut dice);
    assert_eq!(board.entity(hero).unwrap().vitality.mind, 1);
}

// --- Escudo del Alba ---

#[test]
fn escudo_del_alba_defensa_y_repite_ataque_una_vez_por_mision() {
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
    let before = board.entity(hero).unwrap().defense_dice();
    board
        .entity_mut(hero)
        .unwrap()
        .armor_items
        .push("escudo_alba".to_string());
    assert_eq!(board.entity(hero).unwrap().defense_dice(), before + 1);
    assert_eq!(
        rolegame::game::shop::armor_item("escudo_alba")
            .unwrap()
            .name,
        "Escudo del Alba"
    );
    // No se combina con el Bastón (ni con Hacha de Batalla).
    board.entity_mut(hero).unwrap().weapon = Some(rolegame::entity::shared::weapon::staff());
    assert_eq!(board.entity(hero).unwrap().defense_dice(), before);
    board.entity_mut(hero).unwrap().weapon = Some(rolegame::entity::shared::weapon::broad_sword());

    let mut dice = ScriptedDice::new(vec![
        DiceFace::Skull,
        DiceFace::Skull,
        DiceFace::Skull,
        DiceFace::WhiteShield,
        DiceFace::WhiteShield,
        DiceFace::WhiteShield,
    ])
    .with_fallback_face(DiceFace::WhiteShield);
    let events = board.attack_action(enemy, hero, None, &mut dice);
    assert!(
        events.iter().any(|e| e.text().contains("Escudo del Alba")),
        "{:?}",
        events.iter().map(|e| e.text()).collect::<Vec<_>>()
    );
    assert!(board.entity(hero).unwrap().alba_shield_used);
    let resolved = events
        .iter()
        .find_map(|e| match e {
            Event::AttackResolved {
                attack_hits,
                defense_faces,
                ..
            } => Some((*attack_hits, defense_faces.len())),
            _ => None,
        })
        .expect("falta AttackResolved");
    assert_eq!(resolved.0, 0, "la repetición deja el ataque sin impactos");
    assert_eq!(resolved.1, 0, "sin impactos no se tiran dados de Defensa");
    let body = board.entity(hero).unwrap().vitality.body;

    // Segundo ataque en la misma misión: ya no repite la tirada del monstruo.
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull]).with_fallback_face(DiceFace::Skull);
    let events = board.attack_action(enemy, hero, None, &mut dice);
    assert!(!events.iter().any(|e| e.text().contains("Escudo del Alba")));
    let hits = events
        .iter()
        .find_map(|e| match e {
            Event::AttackResolved { attack_hits, .. } => Some(*attack_hits),
            _ => None,
        })
        .unwrap();
    assert_eq!(hits, 3);
    assert!(board.entity(hero).is_none_or(|e| e.vitality.body < body));
}

// --- Garra de Cuervo ---

#[test]
fn garra_de_cuervo_da_dos_dados_con_daga_y_repite_escudo_negro() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, dagger\n\
         Enemy, 2, 1, 1, Orc, Warrior, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.update_visibility();
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    board
        .entity_mut(hero)
        .unwrap()
        .artifacts
        .push("garra_cuervo".to_string());
    assert_eq!(board.entity(hero).unwrap().attack_dice(), 2);
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![
        DiceFace::BlackShield,
        DiceFace::Skull,
        DiceFace::WhiteShield,
        DiceFace::WhiteShield,
    ])
    .with_fallback_face(DiceFace::WhiteShield);
    let events = board.attack_action(hero, enemy, Some(&mut turn), &mut dice);
    assert!(events.iter().any(|e| e.text().contains("Garra de Cuervo")));
    let (attack_dice, attack_faces, hits) = events
        .iter()
        .find_map(|e| match e {
            Event::AttackResolved {
                attack_dice,
                attack_faces,
                attack_hits,
                ..
            } => Some((*attack_dice, attack_faces.clone(), *attack_hits)),
            _ => None,
        })
        .expect("falta AttackResolved");
    assert_eq!(attack_dice, 2);
    assert_eq!(hits, 1);
    assert_eq!(attack_faces[0], DiceFace::WhiteShield);
    assert!(!attack_faces.iter().any(|f| f.is_black()));
}

// --- Manto de las Sombras ---

#[test]
fn manto_de_las_sombras_permite_atravesar_y_es_una_vez_por_mision() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11#11#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Elfo, short_sword\n\
         Enemy, 2, 1, 1, Orc, Warrior, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    board
        .entity_mut(hero)
        .unwrap()
        .artifacts
        .push("manto_sombras".to_string());
    let mut dice = ScriptedDice::new(vec![]);
    let mut turn = turn_with(6);
    let events = board.use_shadow_cloak(hero, &mut turn);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::ArtifactUsed { .. }))
    );
    assert!(board.entity(hero).unwrap().phase_walls);
    assert!(board.entity(hero).unwrap().fog);
    assert!(board.entity(hero).unwrap().shadow_cloak_used);
    assert!(turn.action_taken);

    // Atraviesa al monstruo (Niebla) y después la pared (A Través de la Roca).
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(!events.iter().any(|e| matches!(e, Event::Blocked { .. })));
    assert_eq!(board.position_of(hero), Some(Position::new(2, 1)));
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(!events.iter().any(|e| matches!(e, Event::Blocked { .. })));
    assert_eq!(board.position_of(hero), Some(Position::new(3, 1)));
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(!events.iter().any(|e| matches!(e, Event::Blocked { .. })));
    assert_eq!(board.position_of(hero), Some(Position::new(4, 1)));

    // No se puede usar una segunda vez en la misma misión.
    let mut turn2 = turn_with(4);
    let events = board.use_shadow_cloak(hero, &mut turn2);
    assert!(
        events
            .iter()
            .any(|e| e.text().contains("una vez por misión"))
    );
    assert!(!turn2.action_taken);
}

// --- Botas de Conejo ---

#[test]
fn botas_de_conejos_cambian_el_fallo_del_salto_y_son_una_vez_por_turno() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1o111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Elf, short_sword",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    board
        .entity_mut(hero)
        .unwrap()
        .artifacts
        .push("botas_conejos".to_string());
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull, DiceFace::Skull]);
    let mut turn = turn_with(8);
    let events = board.jump(hero, Direction::East, &mut turn, &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::JumpRoll { success: true, .. }))
    );
    assert!(events.iter().any(|e| e.text().contains("Botas de Conejo")));
    assert_eq!(board.position_of(hero), Some(Position::new(3, 1)));
    assert!(board.entity(hero).unwrap().rabbit_boots_used);

    // Segundo salto en el mismo turno: ya usa la regla normal (Calavera falla).
    let events = board.jump(hero, Direction::West, &mut turn, &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::JumpRoll { success: false, .. }))
    );
    assert_eq!(board.position_of(hero), Some(Position::new(2, 1)));
    assert!(board.entity(hero).unwrap().in_pit);
}

// --- Brazalete de Curación ---

#[test]
fn brazalete_de_curacion_cura_dos_y_salva_una_vez_por_mision() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    board
        .entity_mut(hero)
        .unwrap()
        .artifacts
        .push("brazalete_curacion".to_string());
    board.entity_mut(hero).unwrap().vitality.max_body = 5;
    board.entity_mut(hero).unwrap().vitality.body = 1;
    let events = board.use_healing_bracelet(hero);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::ArtifactUsed { .. }))
    );
    assert_eq!(board.entity(hero).unwrap().vitality.body, 3);
    assert!(board.entity(hero).unwrap().healing_bracelet_used);
    let events = board.use_healing_bracelet(hero);
    assert!(
        events
            .iter()
            .any(|e| e.text().contains("una vez por misión"))
    );
    assert_eq!(board.entity(hero).unwrap().vitality.body, 3);

    // A 0 PC se activa de inmediato y restaura 2 PC.
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    board
        .entity_mut(hero)
        .unwrap()
        .artifacts
        .push("brazalete_curacion".to_string());
    board.entity_mut(hero).unwrap().vitality.body = 0;
    let mut dice = ScriptedDice::new(vec![]).with_fallback_d6(2);
    let events = board.remove_dead(&mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::ArtifactUsed { .. }))
    );
    assert_eq!(board.entity(hero).unwrap().vitality.body, 2);
    assert!(board.entity(hero).unwrap().healing_bracelet_used);

    // Segunda vez en la misma misión ya no salva.
    board.entity_mut(hero).unwrap().vitality.body = 0;
    board.remove_dead(&mut dice);
    assert!(board.entity(hero).is_none_or(|e| !e.is_alive()));
}

// --- Aguja contra el Veneno / Pluma Anti Veneno ---

#[test]
fn aguja_contra_el_veneno_anula_la_paralisis_y_se_consume() {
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
    board
        .entity_mut(hero)
        .unwrap()
        .artifacts
        .push("aguja_veneno".to_string());
    board.entity_mut(enemy).unwrap().abilities.poisonous = true;
    let mut dice =
        ScriptedDice::new(vec![DiceFace::Skull, DiceFace::Skull, DiceFace::Skull]).with_d6(vec![1]);
    let events = board.attack_action(enemy, hero, None, &mut dice);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::ArtifactUsed { artifact, .. } if artifact == "Aguja contra el Veneno"
    )));
    assert!(!board.entity(hero).unwrap().poisoned);
    assert!(
        !board
            .entity(hero)
            .unwrap()
            .artifacts
            .iter()
            .any(|a| a == "aguja_veneno")
    );

    // La Pluma Anti Veneno funciona igual.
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
    board
        .entity_mut(hero)
        .unwrap()
        .artifacts
        .push("pluma_veneno".to_string());
    board.entity_mut(enemy).unwrap().abilities.poisonous = true;
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull])
        .with_fallback_face(DiceFace::Skull)
        .with_d6(vec![1]);
    let events = board.attack_action(enemy, hero, None, &mut dice);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::ArtifactUsed { artifact, .. } if artifact == "Pluma Anti Veneno"
    )));
    assert!(!board.entity(hero).unwrap().poisoned);
}

// --- Polvo de Desaparición ---

#[test]
fn polvo_de_desaparicion_se_lanza_sobre_un_heroe_y_actua_en_su_siguiente_turno() {
    let map = Map::parse(
        "[TILES]\n\
         #########\n\
         #111#222#\n\
         #########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Hero, 2, 1, 1, Human, Elf, short_sword\n\
         Enemy, 6, 1, 2, Orc, Warrior, -",
    )
    .unwrap();
    let mut board = Board::new(map.clone());
    let heroes: Vec<EntityId> = board
        .entities
        .iter()
        .filter(|e| e.is_hero())
        .map(|e| e.id)
        .collect();
    board
        .entity_mut(heroes[0])
        .unwrap()
        .artifacts
        .push("polvo_desaparicion".to_string());
    let events = board.use_disappearance_dust(heroes[0], heroes[1]);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::ArtifactUsed { .. }))
    );
    assert!(board.entity(heroes[1]).unwrap().dust_next_turn);
    assert!(
        !board
            .entity(heroes[0])
            .unwrap()
            .artifacts
            .iter()
            .any(|a| a == "polvo_desaparicion")
    );

    // Al empezar el siguiente turno del objetivo se activa Niebla (pasar monstruos).
    let mut game = rolegame::game::GameState::with_dice(map, Box::new(ScriptedDice::new(vec![])));
    let h1 = game.current_hero_id().unwrap();
    let h2 = game
        .board
        .entities
        .iter()
        .find(|e| e.is_hero() && e.id != h1)
        .map(|e| e.id)
        .unwrap();
    game.board
        .entity_mut(h1)
        .unwrap()
        .artifacts
        .push("polvo_desaparicion".to_string());
    game.apply(rolegame::game::Action::UseDisappearanceDust { target: h2 });
    assert!(game.board.entity(h2).unwrap().dust_next_turn);
    game.apply(rolegame::game::Action::EndTurn);
    assert_eq!(game.current_hero_id(), Some(h2));
    assert!(
        game.board.entity(h2).unwrap().fog,
        "Niebla debe activarse en el siguiente turno del Héroe objetivo"
    );
    assert!(!game.board.entity(h2).unwrap().dust_next_turn);
}

// --- Amuleto del Norte, Brazaletes Élficos y Talismán de la Sabiduría ---

#[test]
fn artefactos_de_bonus_permanente_de_cuerpo_y_mente() {
    use rolegame::entity::hero::new_hero;

    // Talismán de la Sabiduría: +1 Mente.
    let mut barbarian = new_hero("H", "Barbarian", None, Position::new(1, 1), 1);
    let body = barbarian.vitality.max_body;
    let mind = barbarian.vitality.max_mind;
    barbarian.apply_item_body_bonus("talisman_sabiduria", true);
    assert_eq!(barbarian.vitality.max_mind, mind + 1);
    assert_eq!(barbarian.vitality.max_body, body);
    barbarian.apply_item_body_bonus("talisman_sabiduria", false);
    assert_eq!(barbarian.vitality.max_mind, mind);

    // Amuleto del Norte: solo Bárbaro, +2 PC y +1 PM.
    let mage = new_hero("M", "Mage", None, Position::new(1, 1), 1);
    assert!(Board::artifact_deny_reason(&mage, "amuleto_norte").is_some());
    assert!(Board::artifact_deny_reason(&barbarian, "amuleto_norte").is_none());
    barbarian.apply_item_body_bonus("amuleto_norte", true);
    assert_eq!(barbarian.vitality.max_body, body + 2);
    assert_eq!(barbarian.vitality.max_mind, mind + 1);
    barbarian.apply_item_body_bonus("amuleto_norte", false);
    assert_eq!(barbarian.vitality.max_body, body);
    assert_eq!(barbarian.vitality.max_mind, mind);

    // Brazaletes Élficos: solo Elfa, +2 PC y +1 PM.
    let elf = new_hero("E", "Elfo", None, Position::new(1, 1), 1);
    assert!(Board::artifact_deny_reason(&elf, "brazaletes_elficos").is_none());
    assert!(Board::artifact_deny_reason(&barbarian, "brazaletes_elficos").is_some());
    let elf_body = elf.vitality.max_body;
    let elf_mind = elf.vitality.max_mind;
    let mut elf = elf;
    elf.apply_item_body_bonus("brazaletes_elficos", true);
    assert_eq!(elf.vitality.max_body, elf_body + 2);
    assert_eq!(elf.vitality.max_mind, elf_mind + 1);
}

// --- Botas Élficas ---

#[test]
fn botas_elficas_dan_tercer_dado_y_se_inutilizan_con_tres_iguales() {
    let mut map = Map::parse(
        "[TILES]\n\
         #####\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Elf, short_sword",
    )
    .unwrap();
    assert!(
        Board::artifact_deny_reason(&map.entity_placements[0].entity, "botas_elficas").is_none()
    );
    map.entity_placements[0]
        .entity
        .artifacts
        .push("botas_elficas".to_string());
    let mut game = rolegame::game::GameState::with_dice(map, Box::new(ScriptedDice::new(vec![])));
    assert_eq!(
        game.turn.pending_move,
        Some(3),
        "las Botas dan 3 dados rojos"
    );
    let hero = game.current_hero_id().unwrap();
    let events = game.apply(rolegame::game::Action::RollMove {
        faces: vec![2, 2, 2],
    });
    assert!(events.iter().any(|e| e.text().contains("Botas Élficas")));
    assert!(
        !game
            .board
            .entity(hero)
            .unwrap()
            .artifacts
            .iter()
            .any(|a| a == "botas_elficas")
    );
    assert_eq!(game.turn.movement_total, 6);

    // Tres dados distintos no las inutilizan.
    let mut map = Map::parse(
        "[TILES]\n\
         #####\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Elf, short_sword",
    )
    .unwrap();
    map.entity_placements[0]
        .entity
        .artifacts
        .push("botas_elficas".to_string());
    let mut game = rolegame::game::GameState::with_dice(map, Box::new(ScriptedDice::new(vec![])));
    let hero = game.current_hero_id().unwrap();
    game.apply(rolegame::game::Action::RollMove {
        faces: vec![1, 2, 3],
    });
    assert!(
        game.board
            .entity(hero)
            .unwrap()
            .artifacts
            .iter()
            .any(|a| a == "botas_elficas")
    );
}

// --- Capa de Mago y Corona de las Sombras ---

#[test]
fn capa_de_mago_y_corona_de_sombras() {
    use rolegame::entity::hero::new_hero;
    let mage = new_hero("M", "Mage", None, Position::new(1, 1), 1);
    assert!(Board::artifact_deny_reason(&mage, "capa_mago").is_none());
    let barbarian = new_hero("B", "Barbarian", None, Position::new(1, 1), 1);
    assert!(Board::artifact_deny_reason(&barbarian, "capa_mago").is_some());

    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Mage, dagger",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let before = board.entity(hero).unwrap().defense_dice();
    board
        .entity_mut(hero)
        .unwrap()
        .artifacts
        .push("capa_mago".to_string());
    assert_eq!(board.entity(hero).unwrap().defense_dice(), before + 1);

    // Corona de las Sombras: +1 defensa (como yelmo) y conflicto con Tiara.
    assert_eq!(
        rolegame::game::shop::armor_item("corona_sombras")
            .unwrap()
            .name,
        "Corona de las Sombras"
    );
    let mut entity = board.entity(hero).unwrap().clone();
    entity.armor_items.clear();
    entity.armor_items.push("corona_sombras".to_string());
    assert_eq!(entity.defense_dice(), 4, "Mago 2 + Corona 1 + Capa 1");
    entity.armor_items.push("tiara_gema".to_string());
    assert!(
        rolegame::game::shop::armor_conflict(&entity, "corona_sombras").is_some()
            || rolegame::game::shop::armor_conflict(
                &{
                    let mut e = entity.clone();
                    e.armor_items.retain(|i| i != "corona_sombras");
                    e
                },
                "corona_sombras"
            )
            .is_some()
    );
}

// --- Anillo de Calidez y Brazalete de Hielo ---

#[test]
fn anillo_de_calidez_y_brazalete_de_hielo_protegen_del_frio() {
    use rolegame::game::terror;

    // Anillo de Calidez: inmune a Escalofrío.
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
    let spell = terror::by_name("Escalofrío").unwrap();
    board.entity_mut(enemy).unwrap().terror_spells.push(spell);
    board.entity_mut(enemy).unwrap().terror_used.push(false);
    board
        .entity_mut(hero)
        .unwrap()
        .artifacts
        .push("anillo_calidez".to_string());
    let body = board.entity(hero).unwrap().vitality.body;
    let mut dice = ScriptedDice::new(vec![]);
    board.cast_terror(enemy, 0, Some(hero), &mut dice);
    assert_eq!(board.entity(hero).unwrap().vitality.body, body);

    // Brazalete de Hielo: inmune a Congelación Mental y reduce Tormenta de Hielo.
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 5, 1, 1, Orc, Warrior, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.update_visibility();
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    board
        .entity_mut(hero)
        .unwrap()
        .artifacts
        .push("brazalete_hielo".to_string());
    board.entity_mut(hero).unwrap().vitality.mind = 3;
    board.entity_mut(hero).unwrap().vitality.max_mind = 3;
    board.entity_mut(hero).unwrap().vitality.body = 5;
    board.entity_mut(hero).unwrap().vitality.max_body = 5;
    let freeze = terror::by_name("Congelación Mental").unwrap();
    board.entity_mut(enemy).unwrap().terror_spells.push(freeze);
    board.entity_mut(enemy).unwrap().terror_used.push(false);
    let mut dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull);
    board.cast_terror(enemy, 0, Some(hero), &mut dice);
    assert_eq!(board.entity(hero).unwrap().vitality.mind, 3);

    let storm = terror::by_name("Tormenta de Hielo").unwrap();
    board.entity_mut(enemy).unwrap().terror_spells.push(storm);
    board.entity_mut(enemy).unwrap().terror_used.push(false);
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull, DiceFace::Skull, DiceFace::Skull]);
    board.cast_terror(enemy, 1, Some(hero), &mut dice);
    assert_eq!(
        board.entity(hero).unwrap().vitality.body,
        3,
        "3 impactos -1 por el Brazalete de Hielo = 2 de daño"
    );
}

// --- Tomo de Hechicero ---

#[test]
fn tomo_de_hechicero_recupera_todos_los_hechizos_una_vez() {
    use rolegame::entity::shared::spell;
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Mage, dagger",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    board
        .entity_mut(hero)
        .unwrap()
        .artifacts
        .push("tomo_hechicero".to_string());
    let no_caster =
        rolegame::entity::hero::new_hero("B", "Barbarian", None, Position::new(1, 1), 1);
    assert!(Board::artifact_deny_reason(&no_caster, "tomo_hechicero").is_some());
    let spell = spell::by_name("Bola de Fuego").unwrap();
    let entity = board.entity_mut(hero).unwrap();
    entity.spells.push(spell.clone());
    entity.spell_used.push(true);
    entity.spells.push(spell);
    entity.spell_used.push(true);
    assert!(Board::artifact_deny_reason(board.entity(hero).unwrap(), "tomo_hechicero").is_none());
    let events = board.use_wizard_tome(hero);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::ArtifactUsed { .. }))
    );
    assert!(board.entity(hero).unwrap().spell_used.iter().all(|u| !*u));
    assert!(board.entity(hero).unwrap().tome_used);
    let events = board.use_wizard_tome(hero);
    assert!(
        events
            .iter()
            .any(|e| e.text().contains("una vez por misión"))
    );
}

// --- Armas artefacto ---

#[test]
fn espada_larga_de_la_fortuna_repite_un_dado_una_vez() {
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
    board.entity_mut(hero).unwrap().weapon =
        Some(rolegame::entity::shared::weapon::espada_larga_fortuna());
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![
        DiceFace::Skull,
        DiceFace::WhiteShield,
        DiceFace::Skull,
        DiceFace::Skull,
        DiceFace::WhiteShield,
        DiceFace::WhiteShield,
    ])
    .with_fallback_face(DiceFace::WhiteShield);
    let events = board.attack_action(hero, enemy, Some(&mut turn), &mut dice);
    assert!(
        events
            .iter()
            .any(|e| e.text().contains("Espada Larga de la Fortuna"))
    );
    let (faces, hits) = events
        .iter()
        .find_map(|e| match e {
            Event::AttackResolved {
                attack_faces,
                attack_hits,
                ..
            } => Some((attack_faces.clone(), *attack_hits)),
            _ => None,
        })
        .unwrap();
    assert_eq!(faces, vec![DiceFace::Skull; 3]);
    assert_eq!(hits, 3);
    assert!(board.entity(hero).unwrap().fortuna_reroll_used);
}

#[test]
fn filo_del_fantasma_ignora_la_defensa_una_vez() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 1, Orc, Warrior, -, -, cuerpo=3",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.update_visibility();
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    board.entity_mut(hero).unwrap().weapon =
        Some(rolegame::entity::shared::weapon::filo_del_fantasma());
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull, DiceFace::WhiteShield])
        .with_fallback_face(DiceFace::WhiteShield);
    let events = board.attack_action(hero, enemy, Some(&mut turn), &mut dice);
    assert!(
        events
            .iter()
            .any(|e| e.text().contains("no puede defenderse"))
    );
    let (defense_faces, damage) = events
        .iter()
        .find_map(|e| match e {
            Event::AttackResolved {
                defense_faces,
                damage,
                ..
            } => Some((defense_faces.len(), *damage)),
            _ => None,
        })
        .unwrap();
    assert_eq!(defense_faces, 0);
    assert_eq!(damage, 1);
    assert!(board.entity(hero).unwrap().ghost_blade_used);
}

#[test]
fn lanza_de_dragon_da_cinco_dados_contra_dragon_y_tres_contra_orcos() {
    for (race, name, esperado) in [("Orc", "Orco", 3), ("Gargoyle", "Venim dragón", 5)] {
        let map = Map::parse(&format!(
            "[TILES]\n\
             #######\n\
             #11111#\n\
             #######\n\
             [ENTITIES]\n\
             Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
             Enemy, 2, 1, 1, {race}, Warrior, -, -, nombre={name}, cuerpo=5"
        ))
        .unwrap();
        let mut board = Board::new(map);
        board.update_visibility();
        let hero = hero_id(&board);
        let enemy = enemy_id(&board);
        board.entity_mut(hero).unwrap().weapon =
            Some(rolegame::entity::shared::weapon::lanza_de_dragon());
        let mut turn = turn_with(4);
        let mut dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::WhiteShield);
        let events = board.attack_action(hero, enemy, Some(&mut turn), &mut dice);
        let attack_dice = events
            .iter()
            .find_map(|e| match e {
                Event::AttackResolved { attack_dice, .. } => Some(*attack_dice),
                _ => None,
            })
            .unwrap();
        assert_eq!(attack_dice, esperado, "{name}");
    }
}

#[test]
fn baston_del_mago_y_restricciones_de_armas() {
    use rolegame::entity::hero::new_hero;
    let mage = new_hero("M", "Mage", None, Position::new(1, 1), 1);
    let barbarian = new_hero("B", "Barbarian", None, Position::new(1, 1), 1);
    let elf = new_hero("E", "Elfo", None, Position::new(1, 1), 1);
    let baston = rolegame::entity::shared::weapon::baston_del_mago();
    assert_eq!(baston.attack_dice, 2);
    assert!(baston.allows_diagonal);
    assert!(rolegame::entity::shared::weapon::deny_reason(&mage, "Bastón del Mago").is_none());
    assert!(rolegame::entity::shared::weapon::deny_reason(&barbarian, "Bastón del Mago").is_some());
    assert!(
        rolegame::entity::shared::weapon::deny_reason(&elf, "Arco Élfico de la Venganza").is_none()
    );
    assert!(
        rolegame::entity::shared::weapon::deny_reason(&barbarian, "Arco Élfico de la Venganza")
            .is_some()
    );
    assert!(rolegame::entity::shared::weapon::deny_reason(&mage, "Lanza de Dragón").is_some());
}

#[test]
fn arco_elfico_de_la_venganza_mata_salvo_escudo_negro_y_tiene_cuatro_flechas() {
    let map = Map::parse(
        "[TILES]\n\
         #########\n\
         #1111111#\n\
         #########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Elf, short_sword\n\
         Enemy, 7, 1, 1, Orc, Warrior, -, -, cuerpo=5",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.update_visibility();
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    board.entity_mut(hero).unwrap().weapon =
        Some(rolegame::entity::shared::weapon::arco_elfico_venganza());
    board.entity_mut(hero).unwrap().weapons =
        vec![rolegame::entity::shared::weapon::arco_elfico_venganza()];

    // Escudo Negro: el monstruo sobrevive y gasta 1 flecha.
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![DiceFace::BlackShield]);
    let events = board.attack_action(hero, enemy, Some(&mut turn), &mut dice);
    assert!(events.iter().any(|e| e.text().contains("Escudo Negro")));
    assert!(board.entity(enemy).unwrap().is_alive());
    assert_eq!(
        board.entity(hero).unwrap().weapon.as_ref().unwrap().shots,
        3
    );

    // Cualquier otra cara: muere al instante.
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull]);
    let events = board.attack_action(hero, enemy, Some(&mut turn), &mut dice);
    assert!(events.iter().any(|e| e.text().contains("impacto mortal")));
    assert!(!board.entity(enemy).unwrap().is_alive());
    assert_eq!(
        board.entity(hero).unwrap().weapon.as_ref().unwrap().shots,
        2
    );

    // Gastar las flechas restantes inutiliza el Arco.
    let map = Map::parse(
        "[TILES]\n\
         #########\n\
         #1111111#\n\
         #########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Elf, short_sword\n\
         Enemy, 7, 1, 1, Orc, Warrior, -, -, cuerpo=5",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.update_visibility();
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    board.entity_mut(hero).unwrap().weapon =
        Some(rolegame::entity::shared::weapon::arco_elfico_venganza());
    for _ in 0..4 {
        let mut turn = turn_with(4);
        let mut dice = ScriptedDice::new(vec![DiceFace::BlackShield]);
        board.attack_action(hero, enemy, Some(&mut turn), &mut dice);
    }
    assert!(board.entity(hero).unwrap().weapon.is_none());
    assert!(
        !board
            .entity(hero)
            .unwrap()
            .weapons
            .iter()
            .any(|w| w.name == "Arco Élfico de la Venganza")
    );
}

// --- Anillo de Hechizos y Varita Mágica ---

#[test]
fn anillo_de_hechizos_permite_lanzar_el_hechizo_alojado_dos_veces() {
    use rolegame::entity::shared::spell;
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Mage, dagger\n\
         Enemy, 4, 1, 1, Orc, Warrior, -, -, cuerpo=6",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.update_visibility();
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    let spell = spell::by_name("Bola de Fuego").unwrap();
    {
        let entity = board.entity_mut(hero).unwrap();
        entity.artifacts.push("hechizos".to_string());
        entity.spells.push(spell);
        entity.spell_used.push(false);
    }
    let mut dice = ScriptedDice::new(vec![]).with_fallback_d6(1);
    let mut turn = turn_with(4);
    let events = board.cast_spell(hero, 0, Some(enemy), Some(&mut turn), &mut dice);
    assert!(events.iter().any(|e| matches!(e, Event::SpellCast { .. })));
    assert_eq!(board.entity(hero).unwrap().ring_spell, Some(0));
    let mut turn2 = turn_with(4);
    let events = board.cast_spell(hero, 0, Some(enemy), Some(&mut turn2), &mut dice);
    assert!(events.iter().any(|e| matches!(e, Event::SpellCast { .. })));
    assert!(board.entity(hero).unwrap().ring_spell_extra_used);
    let mut turn3 = turn_with(4);
    let events = board.cast_spell(hero, 0, Some(enemy), Some(&mut turn3), &mut dice);
    assert!(
        events
            .iter()
            .any(|e| e.text().contains("ya ha sido lanzado"))
    );
    assert!(!turn3.action_taken);
}

#[test]
fn varita_magica_permite_dos_hechizos_distintos_en_el_turno() {
    use rolegame::entity::shared::spell;
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Mage, dagger\n\
         Enemy, 4, 1, 1, Orc, Warrior, -, -, cuerpo=6",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.update_visibility();
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    {
        let entity = board.entity_mut(hero).unwrap();
        entity.artifacts.push("varita_magica".to_string());
        entity.spells.push(spell::by_name("Bola de Fuego").unwrap());
        entity.spell_used.push(false);
        entity.spells.push(spell::by_name("Dormir").unwrap());
        entity.spell_used.push(false);
    }
    let mut dice = ScriptedDice::new(vec![]).with_fallback_d6(1);
    let mut turn = turn_with(4);
    let events = board.cast_spell(hero, 0, Some(enemy), Some(&mut turn), &mut dice);
    assert!(events.iter().any(|e| matches!(e, Event::SpellCast { .. })));
    assert!(turn.action_taken);
    let events = board.cast_spell(hero, 1, Some(enemy), Some(&mut turn), &mut dice);
    assert!(events.iter().any(|e| matches!(e, Event::SpellCast { .. })));
    assert_eq!(board.entity(hero).unwrap().spells_cast_this_turn, 2);
    // Un tercer hechizo en el mismo turno queda bloqueado.
    {
        let entity = board.entity_mut(hero).unwrap();
        entity.spells.push(spell::by_name("Miedo").unwrap());
        entity.spell_used.push(false);
    }
    let events = board.cast_spell(hero, 2, Some(enemy), Some(&mut turn), &mut dice);
    assert!(events.iter().any(|e| matches!(e, Event::Blocked { .. })));
    // Sin la Varita, un segundo hechizo no está permitido.
    let mut board2 = Board::new(
        Map::parse(
            "[TILES]\n\
             #######\n\
             #11111#\n\
             #######\n\
             [ENTITIES]\n\
             Hero, 1, 1, 1, Human, Mage, dagger\n\
             Enemy, 4, 1, 1, Orc, Warrior, -, -, cuerpo=6",
        )
        .unwrap(),
    );
    board2.update_visibility();
    let h2 = hero_id(&board2);
    let e2 = enemy_id(&board2);
    {
        let entity = board2.entity_mut(h2).unwrap();
        entity.spells.push(spell::by_name("Bola de Fuego").unwrap());
        entity.spell_used.push(false);
        entity.spells.push(spell::by_name("Dormir").unwrap());
        entity.spell_used.push(false);
    }
    let mut turn2 = turn_with(4);
    board2.cast_spell(h2, 0, Some(e2), Some(&mut turn2), &mut dice);
    let events = board2.cast_spell(h2, 1, Some(e2), Some(&mut turn2), &mut dice);
    assert!(events.iter().any(|e| matches!(e, Event::Blocked { .. })));
}

// --- Vara de Telekinesis y Dedo con Anillo ---

#[test]
fn vara_de_telekinesis_atrapa_salvo_resistencia_con_seis() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 4, 1, 1, Orc, Warrior, -, -, mente=3, cuerpo=4",
    )
    .unwrap();
    let mut board = Board::new(map.clone());
    board.update_visibility();
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    board
        .entity_mut(hero)
        .unwrap()
        .artifacts
        .push("vara_telekinesis".to_string());
    let mut dice = ScriptedDice::new(vec![]).with_d6(vec![1, 2, 3]);
    let events = board.use_telekinesis(hero, enemy, &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::ArtifactUsed { .. }))
    );
    assert_eq!(board.entity(enemy).unwrap().stunned_turns, 1);
    assert!(board.entity(hero).unwrap().telekinesis_used);
    let mut dice = ScriptedDice::new(vec![]);
    let events = board.use_telekinesis(hero, enemy, &mut dice);
    assert!(
        events
            .iter()
            .any(|e| e.text().contains("una vez por misión"))
    );

    let mut board = Board::new(map);
    board.update_visibility();
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    board
        .entity_mut(hero)
        .unwrap()
        .artifacts
        .push("vara_telekinesis".to_string());
    let mut dice = ScriptedDice::new(vec![]).with_d6(vec![1, 2, 6]);
    let events = board.use_telekinesis(hero, enemy, &mut dice);
    assert!(events.iter().any(|e| e.text().contains("resiste")));
    assert_eq!(board.entity(enemy).unwrap().stunned_turns, 0);
}

#[test]
fn dedo_con_anillo_lanza_fuego_de_la_ira_una_vez() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 4, 1, 1, Orc, Warrior, -, -, cuerpo=3",
    )
    .unwrap();
    let mut board = Board::new(map.clone());
    board.update_visibility();
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    board
        .entity_mut(hero)
        .unwrap()
        .artifacts
        .push("dedo_con_anillo".to_string());
    let mut dice = ScriptedDice::new(vec![]).with_d6(vec![1]);
    let events = board.use_dedo_anillo(hero, enemy, &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::ArtifactUsed { .. }))
    );
    assert_eq!(board.entity(enemy).unwrap().vitality.body, 2);
    assert!(board.entity(hero).unwrap().dedo_anillo_used);
    let mut dice = ScriptedDice::new(vec![]);
    let events = board.use_dedo_anillo(hero, enemy, &mut dice);
    assert!(events.iter().any(|e| e.text().contains("gastado")));

    // 5-6: el Monstruo resiste.
    let mut board = Board::new(map);
    board.update_visibility();
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    board
        .entity_mut(hero)
        .unwrap()
        .artifacts
        .push("dedo_con_anillo".to_string());
    let mut dice = ScriptedDice::new(vec![]).with_d6(vec![5]);
    let events = board.use_dedo_anillo(hero, enemy, &mut dice);
    assert!(events.iter().any(|e| e.text().contains("resiste")));
    assert_eq!(board.entity(enemy).unwrap().vitality.body, 3);
}

// --- Familiar de Mago ---

#[test]
fn familiar_de_mago_revela_lo_que_hay_tras_una_puerta_cerrada() {
    let map = Map::parse(
        "[TILES]\n\
         #########\n\
         #1112222#\n\
         #########\n\
         [ENTITIES]\n\
         Hero, 3, 1, 1, Human, Elf, short_sword\n\
         Enemy, 5, 1, 2, Orc, Warrior, -\n\
         Furniture, 6, 1, 2, Cofre, C, 1, 1\n\
         [DOORS]\n\
         3, 1, E",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    board
        .entity_mut(hero)
        .unwrap()
        .artifacts
        .push("familiar_mago".to_string());
    let events = board.use_familiar(hero, Direction::East);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::ArtifactUsed { .. }))
    );
    let text: String = events
        .iter()
        .map(|e| e.text())
        .collect::<Vec<_>>()
        .join(" ");
    assert!(text.contains("Orco"), "{text}");
    assert!(text.contains("Cofre"), "{text}");
    assert!(
        !board
            .entity(hero)
            .unwrap()
            .artifacts
            .iter()
            .any(|a| a == "familiar_mago")
    );
    let events = board.use_familiar(hero, Direction::East);
    assert!(events.iter().any(|e| e.text().contains("No llevas")));
}

// --- Esfera Celestial ---

#[test]
fn esfera_celestial_absorbe_cuatro_puntos_de_dano_mental() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    {
        let entity = board.entity_mut(hero).unwrap();
        entity.artifacts.push("esfera_celestial".to_string());
        entity.esfera_celestial_uses = 4;
        entity.vitality.max_mind = 3;
        entity.vitality.mind = 3;
    }
    let lost = board.entity_mut(hero).unwrap().take_mind_damage(1);
    assert_eq!(lost, 0);
    assert_eq!(board.entity(hero).unwrap().vitality.mind, 3);
    assert_eq!(board.entity(hero).unwrap().esfera_celestial_uses, 3);
    assert!(
        board
            .entity(hero)
            .unwrap()
            .artifacts
            .iter()
            .any(|a| a == "esfera_celestial")
    );

    // Absorbe los 3 usos restantes y el 5.º punto sí llega a la Mente.
    let lost = board.entity_mut(hero).unwrap().take_mind_damage(5);
    assert_eq!(lost, 2);
    assert_eq!(board.entity(hero).unwrap().vitality.mind, 1);
    assert_eq!(board.entity(hero).unwrap().esfera_celestial_uses, 0);
    assert!(
        !board
            .entity(hero)
            .unwrap()
            .artifacts
            .iter()
            .any(|a| a == "esfera_celestial")
    );
}

// --- Pergamino Hechizado ---

#[test]
fn pergamino_hechizado_ignora_peligros_y_abre_cofres_con_trampa() {
    use rolegame::game::TreasureCard;
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    board
        .entity_mut(hero)
        .unwrap()
        .artifacts
        .push("pergamino_hechizado".to_string());
    let mut deck = TreasureDeck::with_cards(vec![
        TreasureCard::Hazard {
            name: "Flecha oculta".into(),
            description: "1 PC".into(),
            damage: 1,
            card_id: None,
        },
        TreasureCard::Gold {
            amount: 25,
            label: "Bolsa".into(),
            card_id: None,
        },
    ]);
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![]);
    let events = board.search_treasure(hero, &mut turn, &mut dice, &mut deck);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::ArtifactUsed { .. }))
    );
    assert_eq!(board.entity(hero).unwrap().gold, 25);
    assert!(
        !board
            .entity(hero)
            .unwrap()
            .artifacts
            .iter()
            .any(|a| a == "pergamino_hechizado")
    );
    assert_eq!(deck.remaining(), 1, "el peligro ignorado vuelve al mazo");

    // Abrir un cofre con trampa sin sufrir daño.
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Furniture, 2, 1, 1, Cofre, C, 1, 1, false, Aguja envenenada:2",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    board
        .entity_mut(hero)
        .unwrap()
        .artifacts
        .push("pergamino_hechizado".to_string());
    let body = board.entity(hero).unwrap().vitality.body;
    let mut deck = TreasureDeck::full();
    let mut turn = turn_with(4);
    let _ = board.search_treasure(hero, &mut turn, &mut dice, &mut deck);
    assert_eq!(board.entity(hero).unwrap().vitality.body, body);
    assert!(
        board.map.furniture[0]
            .trap
            .as_ref()
            .is_some_and(|t| !t.active)
    );
}

// --- Varita de Hueso ---

#[test]
fn varita_de_hueso_controla_esqueletos_contra_otros_monstruos() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 1, 2, 1, Skeleton, Warrior, -\n\
         Enemy, 2, 2, 1, Orc, Warrior, -\n\
         Enemy, 5, 2, 1, Skeleton, Warrior, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let skeletons: Vec<EntityId> = board
        .entities
        .iter()
        .filter(|e| e.identity.race == "Skeleton")
        .map(|e| e.id)
        .collect();
    let orc = board
        .entities
        .iter()
        .find(|e| e.identity.race == "Orc")
        .map(|e| e.id)
        .unwrap();
    for e in board.entities.iter_mut().filter(|e| e.is_enemy()) {
        e.active = true;
    }
    board
        .entity_mut(hero)
        .unwrap()
        .artifacts
        .push("varita_hueso".to_string());
    let events = board.use_varita_hueso(hero);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::ArtifactUsed { .. }))
    );
    assert!(board.entity(hero).unwrap().varita_hueso_used);
    assert!(
        skeletons
            .iter()
            .all(|id| board.entity(*id).unwrap().skeleton_controlled)
    );
    let events = board.use_varita_hueso(hero);
    assert!(
        events
            .iter()
            .any(|e| e.text().contains("una vez por misión"))
    );

    // El esqueleto controlado ataca al Orco, no al Héroe.
    let mut dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull);
    let hero_body = board.entity(hero).unwrap().vitality.body;
    let events = board.act_enemy(skeletons[0], &mut dice);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::AttackResolved { defender, .. } if *defender == orc
    )));
    assert_eq!(board.entity(hero).unwrap().vitality.body, hero_body);
    assert!(!board.entity(skeletons[0]).unwrap().skeleton_controlled);
}

// --- Báculo Ancestral ---

#[test]
fn baculo_ancestral_refleja_el_terror_sobre_los_monstruos_de_la_sala() {
    use rolegame::game::terror;
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Elf, short_sword\n\
         Enemy, 4, 1, 1, Orc, Warrior, -\n\
         Enemy, 5, 1, 1, Orc, Warrior, -",
    )
    .unwrap();
    let mut board = Board::new(map.clone());
    board.update_visibility();
    let hero = hero_id(&board);
    let casters: Vec<EntityId> = board
        .entities
        .iter()
        .filter(|e| e.is_enemy())
        .map(|e| e.id)
        .collect();
    board
        .entity_mut(hero)
        .unwrap()
        .artifacts
        .push("baculo_ancestral".to_string());
    board.entity_mut(hero).unwrap().baculo_ancestral_uses = 5;
    let fear = terror::by_name("Miedo").unwrap();
    board
        .entity_mut(casters[0])
        .unwrap()
        .terror_spells
        .push(fear);
    board
        .entity_mut(casters[0])
        .unwrap()
        .terror_used
        .push(false);
    let mut dice = ScriptedDice::new(vec![]);
    let events = board.cast_terror(casters[0], 0, Some(hero), &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::ArtifactUsed { .. }))
    );
    assert!(!board.entity(hero).unwrap().feared, "la elfa es inmune");
    assert!(
        board.entity(casters[0]).unwrap().feared,
        "el lanzador sufre Miedo"
    );
    assert!(
        board.entity(casters[1]).unwrap().feared,
        "el otro Monstruo sufre Miedo"
    );
    assert_eq!(board.entity(hero).unwrap().baculo_ancestral_uses, 4);
    assert!(
        board
            .entity(hero)
            .unwrap()
            .artifacts
            .iter()
            .any(|a| a == "baculo_ancestral")
    );

    // Al quinto uso el Báculo queda inutilizado.
    let mut board = Board::new(map);
    board.update_visibility();
    let hero = hero_id(&board);
    let caster = enemy_id(&board);
    board
        .entity_mut(hero)
        .unwrap()
        .artifacts
        .push("baculo_ancestral".to_string());
    board.entity_mut(hero).unwrap().baculo_ancestral_uses = 1;
    let fear = terror::by_name("Miedo").unwrap();
    board.entity_mut(caster).unwrap().terror_spells.push(fear);
    board.entity_mut(caster).unwrap().terror_used.push(false);
    let events = board.cast_terror(caster, 0, Some(hero), &mut dice);
    assert!(events.iter().any(|e| e.text().contains("quinto uso")));
    assert_eq!(board.entity(hero).unwrap().baculo_ancestral_uses, 0);
    assert!(
        !board
            .entity(hero)
            .unwrap()
            .artifacts
            .iter()
            .any(|a| a == "baculo_ancestral")
    );
}

// --- Equipo de expansión (Raquetas, Hierro Frío, Pinchos, Lanza Reina, Vial, Aceite, Orbe) ---

#[test]
fn equipo_de_expansion_efectos() {
    use rolegame::entity::hero::new_hero;
    let mage = new_hero("M", "Mage", None, Position::new(1, 1), 1);
    let mut hero = new_hero("B", "Barbarian", None, Position::new(1, 1), 1);

    // Raquetas: +2 movimiento y anulan Hielo Resbaladizo.
    let base = hero.movement_roll_bonus();
    hero.artifacts.push("raquetas_nieve".to_string());
    assert_eq!(hero.movement_roll_bonus(), base + 2);
    assert!(hero.ignores_slippery_ice());

    // Armaduras de expansión.
    hero.artifacts.clear();
    let hierro = rolegame::game::shop::armor_item("hierro_frio").unwrap();
    assert_eq!(hierro.name, "Armadura de Hierro Frío");
    hero.armor_items.push("hierro_frio".to_string());
    assert_eq!(hero.armor_bonus(), 2);
    assert!(hero.has_plate());
    assert!(
        rolegame::game::shop::apply_purchase(
            &mut new_hero("M", "Mage", None, Position::new(1, 1), 1),
            &hierro
        )
        .is_err()
    );
    let pinchos = rolegame::game::shop::armor_item("escudo_pinchos").unwrap();
    assert_eq!(pinchos.name, "Escudo con Pinchos");
    assert!(rolegame::game::shop::armor_item("escudo_pinchos").is_some());
    hero.armor_items = vec!["escudo_pinchos".to_string()];
    assert_eq!(hero.armor_bonus(), 1);
    hero.weapon = Some(rolegame::entity::shared::weapon::staff());
    assert_eq!(
        hero.armor_bonus(),
        0,
        "el Bastón anula el Escudo con Pinchos"
    );

    // Lanza de la Reina de Hielo: 2 dados, diagonal, 3 contra Oso Polar.
    let lanza = rolegame::entity::shared::weapon::lanza_reina_hielo();
    assert_eq!(lanza.attack_dice, 2);
    assert!(lanza.allows_diagonal);
    assert!(
        rolegame::entity::shared::weapon::deny_reason(&mage, "Lanza de la Reina de Hielo")
            .is_some()
    );
    let mut board = Board::new(
        Map::parse(
            "[TILES]\n\
             #######\n\
             #11111#\n\
             #######\n\
             [ENTITIES]\n\
             Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
             Enemy, 2, 1, 1, PolarWarbear, Warrior, -",
        )
        .unwrap(),
    );
    board.update_visibility();
    let hid = hero_id(&board);
    let eid = enemy_id(&board);
    board.entity_mut(hid).unwrap().weapon = Some(lanza);
    let mut turn = turn_with(4);
    let mut dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::WhiteShield);
    let events = board.attack_action(hid, eid, Some(&mut turn), &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::AttackResolved { attack_dice: 3, .. }))
    );

    // Vial y Aceite.
    let mut hero = new_hero("B", "Barbarian", None, Position::new(1, 1), 1);
    hero.artifacts.push("vial_unguento".to_string());
    hero.vial_unguento_charges = 2;
    assert_eq!(hero.absorb_heat_damage(1), 0);
    assert_eq!(hero.vial_unguento_charges, 1);
    assert_eq!(hero.absorb_heat_damage(2), 1);
    assert_eq!(hero.vial_unguento_charges, 0);
    hero.artifacts.push("aceite_inmunidad".to_string());
    assert!(hero.immune_to_acid());

    // Orbe de Respiración Acuática como equipo especial.
    let mut hero = new_hero("B", "Barbarian", None, Position::new(1, 1), 1);
    assert!(rolegame::game::shop::give_special_equipment(
        &mut hero,
        "water_orb",
        4
    ));
    assert_eq!(hero.water_orbs, 4);
}
