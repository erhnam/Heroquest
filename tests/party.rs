//! Perfiles de grupo, intercambio de objetos y oro unificado.

use rolegame::dice::ScriptedDice;
use rolegame::entity::Position;
use rolegame::entity::shared::potion::healing_potion;
use rolegame::game::event::InventorySlot;
use rolegame::game::{Action, Board, Event, GameState, Phase, TreasureDeck, profile};
use rolegame::map::Map;
use rolegame::turn::HeroTurnState;

fn shop_game() -> GameState {
    let mut game = GameState::single_mission_with_heroes("maps/base/mision01.txt", &[]).unwrap();
    game.phase = Phase::Shop;
    game
}

#[test]
fn no_shop_section_is_parsed() {
    let map = rolegame::map::Map::parse(
        "[TILES]\n\
         #####\n\
         #1..#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [NO_SHOP]",
    )
    .unwrap();
    assert!(map.no_shop);
}

#[test]
fn gold_is_unified_for_purchases() {
    let mut game = shop_game();
    let heroes = game.board.living_heroes();
    for id in &heroes {
        if let Some(e) = game.board.entity_mut(*id) {
            e.gold = 0;
        }
    }
    let buyer = heroes[0];
    let rich = heroes[1];
    game.board.entity_mut(rich).unwrap().gold = 500;
    let before = game.group_gold();
    let events = game.buy_for(buyer, "helmet");
    assert!(events.iter().any(|e| matches!(e, Event::ShopBought { .. })));
    assert_eq!(game.group_gold(), before - 125);
    assert!(
        game.board
            .entity(buyer)
            .unwrap()
            .armor_items
            .iter()
            .any(|a| a == "helmet")
    );
}

#[test]
fn heroes_can_exchange_gold_and_items() {
    let mut game = shop_game();
    let heroes = game.board.living_heroes();
    let a = heroes[0];
    let b = heroes[1];
    game.board.entity_mut(a).unwrap().gold = 100;
    game.board.entity_mut(b).unwrap().gold = 0;
    game.board
        .entity_mut(a)
        .unwrap()
        .potions
        .push(healing_potion());
    let events = game.apply(Action::TransferGold {
        from: a,
        to: b,
        amount: 40,
    });
    assert!(events.iter().any(|e| matches!(e, Event::Info(_))));
    assert_eq!(game.board.entity(a).unwrap().gold, 60);
    assert_eq!(game.board.entity(b).unwrap().gold, 40);
    let events = game.apply(Action::TransferItem {
        from: a,
        to: b,
        slot: InventorySlot::Potion(0),
    });
    assert!(events.iter().any(|e| matches!(e, Event::Info(_))));
    assert!(game.board.entity(a).unwrap().potions.is_empty());
    assert_eq!(game.board.entity(b).unwrap().potions.len(), 1);
}

#[test]
fn transfer_check_flags_class_restrictions_before_moving() {
    let mut game = shop_game();
    let heroes = game.board.living_heroes();
    let mage = heroes
        .iter()
        .copied()
        .find(|id| {
            game.board
                .entity(*id)
                .is_some_and(|e| e.identity.class == "Mage")
        })
        .expect("el grupo base incluye un Mago");
    let donor = heroes.iter().copied().find(|id| *id != mage).unwrap();
    let (weapon_index, armor_index) = {
        let entity = game.board.entity_mut(donor).unwrap();
        entity.gold = 10;
        entity.potions.push(healing_potion());
        entity
            .weapons
            .push(rolegame::entity::shared::weapon::short_sword());
        entity.armor_items.push("helmet".into());
        (entity.weapons.len() - 1, entity.armor_items.len() - 1)
    };
    assert!(game.board.transfer_gold_check(donor, mage).is_ok());
    assert!(
        game.board
            .transfer_check(donor, mage, InventorySlot::Potion(0))
            .is_ok()
    );
    assert!(
        game.board
            .transfer_check(donor, mage, InventorySlot::Weapon(weapon_index))
            .is_err()
    );
    assert!(
        game.board
            .transfer_check(donor, mage, InventorySlot::Armor(armor_index))
            .is_err()
    );
    assert!(
        game.board
            .transfer_check(donor, donor, InventorySlot::Potion(0))
            .is_err()
    );
    assert!(
        game.board
            .transfer_check(donor, mage, InventorySlot::Potion(9))
            .is_err()
    );
}

#[test]
fn equipped_weapon_transfer_reequips_donor() {
    let mut game = shop_game();
    let heroes = game.board.living_heroes();
    let a = heroes[0];
    let b = heroes[1];
    if let Some(e) = game.board.entity_mut(a)
        && e.weapons.is_empty()
        && let Some(w) = e.weapon.clone()
    {
        e.weapons.push(w);
    }
    let weapon_name = game
        .board
        .entity(a)
        .unwrap()
        .weapons
        .first()
        .expect("arma inicial")
        .name
        .clone();
    let events = game.apply(Action::TransferItem {
        from: a,
        to: b,
        slot: InventorySlot::Weapon(0),
    });
    assert!(events.iter().any(|e| matches!(e, Event::Info(_))));
    assert!(
        game.board
            .entity(b)
            .unwrap()
            .weapons
            .iter()
            .any(|w| w.name == weapon_name)
    );
    let donor_attack = game.board.entity(a).unwrap().combat.attack;
    let equipped_attack = game
        .board
        .entity(a)
        .unwrap()
        .weapon
        .as_ref()
        .map(|w| w.attack_dice)
        .unwrap_or(1);
    assert_eq!(donor_attack, equipped_attack);
}

#[test]
fn profiles_roundtrip_the_full_game() {
    let mut game = GameState::single_mission_with_heroes("maps/base/mision02.txt", &[]).unwrap();
    game.phase = Phase::Shop;
    let name = format!("prueba-perfil-{}", std::process::id());
    let path = profile::save_profile(&game, &name).expect("guardar perfil");
    let (data, loaded) = profile::load_profile(&path).expect("cargar perfil");
    assert_eq!(data.name, name);
    assert_eq!(loaded.mission_index, game.mission_index);
    assert_eq!(
        loaded.board.living_heroes().len(),
        game.board.living_heroes().len()
    );
    assert_eq!(loaded.phase, Phase::Shop);
    profile::rename_profile(&path, "Grupo renombrado").expect("renombrar");
    let (renamed, _) = profile::load_profile(&path).expect("recargar perfil");
    assert_eq!(renamed.name, "Grupo renombrado");
    profile::delete_profile(&path).expect("borrar perfil");
}

#[test]
fn any_campaign_can_start_from_its_mission_list() {
    let missions = vec![
        "maps/base/mision01.txt".to_string(),
        "maps/base/mision02.txt".to_string(),
        "maps/base/mision03.txt".to_string(),
    ];
    let game = GameState::from_missions(missions.clone(), 1, &[]).unwrap();
    assert_eq!(game.missions, missions);
    assert_eq!(game.mission_index, 1);
    assert!(game.mission_name().contains("2/3"));
}

#[test]
fn no_shop_mission_advances_without_shop() {
    let missions = vec![
        "maps/base/mision01.txt".to_string(),
        "maps/base/mision02.txt".to_string(),
    ];
    let mut game = GameState::from_missions(missions, 0, &[]).unwrap();
    game.board.map.no_shop = true;
    game.board.kill_all = true;
    game.board.return_to_stairs = false;
    game.board.entities.retain(|e| e.is_hero());
    let events = game.apply(Action::EndTurn);
    assert!(events.iter().any(|e| matches!(e, Event::Victory)));
    assert_eq!(game.mission_index, 1);
    assert_ne!(game.phase, Phase::Shop);
}

#[test]
fn campaign_folders_are_discovered_generically() {
    let base = rolegame::gfx::menu::campaign_missions("base");
    assert_eq!(base.len(), 14);
    assert!(base.iter().all(|p| std::path::Path::new(p).exists()));
    let kellar = rolegame::gfx::menu::campaign_missions("ltdk");
    assert_eq!(kellar.len(), 10);
    assert!(kellar.iter().all(|p| std::path::Path::new(p).exists()));
    // Expansión añadida después: se descubre sin tocar el menú.
    let ogro = rolegame::gfx::menu::campaign_missions("toh");
    assert_eq!(ogro.len(), 10);
    assert!(ogro.iter().all(|p| std::path::Path::new(p).exists()));
}

fn fresh_turn() -> HeroTurnState {
    HeroTurnState {
        movement_total: 6,
        movement_remaining: 6,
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

#[test]
fn blocked_search_is_reported_as_search_result() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1111##\n\
         #1111##\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 1, Goblin, Minion, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    for y in 0..board.map.height {
        for x in 0..board.map.width {
            board.map.visible[y][x] = true;
        }
    }
    let hero = board.entities.iter().find(|e| e.is_hero()).unwrap().id;
    let mut turn = fresh_turn();
    let events = board.search_traps(hero, &mut turn);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::SearchResult(text) if text.contains("monstruos")
    )));
}

#[test]
fn mission2_search_traps_finds_the_chest_needle() {
    let map = Map::load("maps/base/mision02.txt").unwrap();
    let mut board = Board::new(map);
    board.entities.retain(|e| e.is_hero());
    for y in 0..board.map.height {
        for x in 0..board.map.width {
            board.map.visible[y][x] = true;
        }
    }
    let hero = board.entities.iter().find(|e| e.is_hero()).unwrap().id;
    if let Some(entity) = board.entity_mut(hero) {
        entity.position = Position::new(3, 12);
    }
    let mut turn = fresh_turn();
    let events = board.search_traps(hero, &mut turn);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::FurnitureTrapDiscovered { name, .. } if name.contains("Aguja")
    )));
    assert!(events.iter().any(|e| matches!(
        e,
        Event::SearchResult(text) if text.contains("Encuentras 1")
    )));
}

#[test]
fn mission2_empty_chest_says_it_is_empty() {
    let map = Map::load("maps/base/mision02.txt").unwrap();
    let mut board = Board::new(map);
    board.entities.retain(|e| e.is_hero());
    for y in 0..board.map.height {
        for x in 0..board.map.width {
            board.map.visible[y][x] = true;
        }
    }
    // La aguja ya está gastada; el cofre A sigue vacío (nota oficial).
    for furniture in board.map.furniture.iter_mut() {
        if let Some(trap) = furniture.trap.as_mut() {
            trap.active = false;
        }
    }
    let hero = board.entities.iter().find(|e| e.is_hero()).unwrap().id;
    if let Some(entity) = board.entity_mut(hero) {
        entity.position = Position::new(3, 12);
    }
    let mut turn = fresh_turn();
    let mut dice = ScriptedDice::new(vec![]);
    let mut deck = TreasureDeck::full();
    let events = board.search_treasure(hero, &mut turn, &mut dice, &mut deck);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::SearchResult(text) if text.contains("Cofre A") && text.contains("nada de valor")
    )));
}

#[test]
fn secret_edge_door_is_discovered_when_searching_the_room() {
    let map = Map::load("maps/base/mision02.txt").unwrap();
    let mut board = Board::new(map);
    board.entities.retain(|e| e.is_hero());
    for y in 0..board.map.height {
        for x in 0..board.map.width {
            board.map.visible[y][x] = true;
        }
    }
    let hero = board.entities.iter().find(|e| e.is_hero()).unwrap().id;
    if let Some(entity) = board.entity_mut(hero) {
        entity.position = Position::new(9, 13);
    }
    let mut turn = fresh_turn();
    let events = board.search_secret_doors(hero, &mut turn);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::SecretDoorDiscovered { pos } if pos.x == 9 && pos.y == 13
    )));
    let door = board
        .map
        .doors
        .iter()
        .find(|d| d.x == 9 && d.y == 13 && d.dir == 1)
        .expect("puerta secreta sur de la misión 2");
    assert!(!door.secret, "la puerta deja de ser secreta al descubrirla");
    assert!(
        door.was_secret,
        "la puerta descubierta conserva la ficha de puerta secreta"
    );
    // Y ya se puede abrir como una puerta normal.
    let events = board.open_door(hero, rolegame::game::Direction::South);
    assert!(events.iter().any(|e| matches!(e, Event::DoorOpened { .. })));
}

#[test]
fn free_minimum_then_roll_subtracts_moved_steps() {
    let mut game =
        GameState::from_missions(vec!["maps/base/mision02.txt".to_string()], 0, &[]).unwrap();
    for y in 0..game.board.map.height {
        for x in 0..game.board.map.width {
            game.board.map.visible[y][x] = true;
        }
    }
    for entity in game.board.entities.iter_mut().filter(|e| e.is_enemy()) {
        entity.active = true;
    }
    let hero = game.board.living_heroes()[0];
    if let Some(entity) = game.board.entity_mut(hero) {
        entity.position = Position::new(3, 12);
    }
    game.turn = HeroTurnState::awaiting_choice(2);
    game.turn.movement_total = 2;
    game.turn.movement_remaining = 2;

    // Dos pasos gratis (mínimo de los dos dados).
    game.apply(Action::Step(rolegame::game::Direction::East));
    assert_eq!(game.turn.movement_total, 2);
    assert_eq!(game.turn.movement_remaining, 1);
    game.apply(Action::Step(rolegame::game::Direction::East));
    assert_eq!(game.turn.movement_remaining, 0);

    // Tirada de 5+3: total 8, menos los 2 ya andados = 6 restantes.
    game.apply(Action::RollMove { faces: vec![5, 3] });
    assert_eq!(game.turn.movement_total, 8);
    assert_eq!(game.turn.movement_remaining, 6);
    assert!(game.turn.pending_move.is_none());
}

#[test]
fn rogue_passive_abilities_are_visible_in_the_ability_panel() {
    let game =
        GameState::single_mission_with_heroes("maps/base/mision01.txt", &["Rogue".to_string()])
            .unwrap();
    let lines = game.passive_ability_lines();
    assert!(lines.iter().any(|l| l.contains("Ambidiestra")));
    assert!(lines.iter().any(|l| l.contains("Ataque de Oportunidad")));
    assert!(lines.iter().any(|l| l.contains("Movilidad de Combate")));
    assert!(lines.iter().any(|l| l.contains("Bandolera")));
}

#[test]
fn warrior_priest_stats_weapon_and_prayers() {
    use rolegame::entity::hero::new_hero;
    let pos = Position::new(0, 0);
    let priest = new_hero("S", "Warrior Priest", None, pos, 0);
    assert_eq!(
        (
            priest.vitality.body,
            priest.vitality.mind,
            priest.combat.defense
        ),
        (6, 4, 2)
    );
    let weapon = priest.weapon.as_ref().expect("Martillo de Guerra");
    assert_eq!(weapon.name, "Martillo de Guerra");
    assert!(weapon.blunt);
    assert_eq!(weapon.attack_dice, 3);
    assert!(priest.spells.is_empty(), "elige plegarias al empezar");
    let catalog = rolegame::entity::shared::spell::by_element(
        rolegame::entity::shared::spell::SpellElement::Prayer,
    );
    assert_eq!(catalog.len(), 7);
}

#[test]
fn warrior_priest_chooses_exactly_three_prayers() {
    let mut game = GameState::single_mission_with_heroes(
        "maps/base/mision01.txt",
        &["WarriorPriest".to_string()],
    )
    .unwrap();
    let hero = game.board.living_heroes()[0];
    let events = game.choose_prayers(
        hero,
        &[
            "Imposición de manos".to_string(),
            "Furia de Sigmar".to_string(),
        ],
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Info(t) if t.contains("3 plegarias")))
    );
    let events = game.choose_prayers(
        hero,
        &[
            "Imposición de manos".to_string(),
            "Furia de Sigmar".to_string(),
            "Luz purificadora".to_string(),
        ],
    );
    assert!(events.iter().any(|e| matches!(e, Event::Info(_))));
    assert_eq!(game.board.entity(hero).unwrap().spells.len(), 3);
    assert!(
        game.board
            .entity(hero)
            .unwrap()
            .spell_used
            .iter()
            .all(|u| !u)
    );
}

#[test]
fn elf_choice_gives_mage_the_remaining_groups() {
    let mut game = GameState::single_mission_with_heroes(
        "maps/base/mision01.txt",
        &["Elf".to_string(), "Mage".to_string()],
    )
    .unwrap();
    let elf = game
        .board
        .living_heroes()
        .into_iter()
        .find(|id| game.board.entity(*id).unwrap().identity.class == "Elfo")
        .unwrap();
    let mage = game
        .board
        .living_heroes()
        .into_iter()
        .find(|id| game.board.entity(*id).unwrap().identity.class == "Mage")
        .unwrap();
    game.choose_elf_spells("earth");
    let elf_spells = &game.board.entity(elf).unwrap().spells;
    assert_eq!(elf_spells.len(), 3);
    assert!(
        elf_spells
            .iter()
            .all(|s| s.element == rolegame::entity::shared::spell::SpellElement::Earth)
    );
    let mage_spells = &game.board.entity(mage).unwrap().spells;
    assert_eq!(mage_spells.len(), 9);
    assert!(
        mage_spells
            .iter()
            .all(|s| s.element != rolegame::entity::shared::spell::SpellElement::Earth)
    );
}

#[test]
fn blunt_weapon_stuns_when_black_shields_get_through() {
    use rolegame::dice::DiceFace;
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1111##\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, WarriorPriest, war_hammer\n\
         Enemy, 2, 1, 1, Goblin, Minion, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = board.entities.iter().find(|e| e.is_hero()).unwrap().id;
    let enemy = board.entities.iter().find(|e| e.is_enemy()).unwrap().id;
    let mut turn = HeroTurnState::awaiting_choice(2);
    turn.pending_move = None;
    // Ataque: 1 escudo blanco + 1 negro. Defensa del monstruo: 1 negro
    // (bloquea primero el blanco; el negro pasa y aturde).
    let mut dice = ScriptedDice::new(vec![
        DiceFace::WhiteShield,
        DiceFace::BlackShield,
        DiceFace::Skull,
        DiceFace::BlackShield,
    ]);
    let events = board.attack_action(hero, enemy, Some(&mut turn), &mut dice);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::AttackResolved {
            blunt: true,
            stunned: true,
            damage: 0,
            ..
        }
    )));
    assert!(board.entity(enemy).unwrap().stunned_turns > 0);
}

#[test]
fn named_creatures_are_immune_to_stun() {
    use rolegame::dice::DiceFace;
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1111##\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, WarriorPriest, war_hammer\n\
         Enemy, 2, 1, 1, Goblin, Minion, -, -, nombre=Jefe Goblin",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = board.entities.iter().find(|e| e.is_hero()).unwrap().id;
    let enemy = board.entities.iter().find(|e| e.is_enemy()).unwrap().id;
    let mut turn = HeroTurnState::awaiting_choice(2);
    turn.pending_move = None;
    let mut dice = ScriptedDice::new(vec![
        DiceFace::WhiteShield,
        DiceFace::BlackShield,
        DiceFace::Skull,
        DiceFace::BlackShield,
    ]);
    let events = board.attack_action(hero, enemy, Some(&mut turn), &mut dice);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::AttackResolved {
            blunt: true,
            stunned: false,
            ..
        }
    )));
    assert_eq!(board.entity(enemy).unwrap().stunned_turns, 0);
}

#[test]
fn prayer_fury_allows_attacking_same_turn() {
    let mut game = GameState::single_mission_with_heroes(
        "maps/base/mision01.txt",
        &["WarriorPriest".to_string()],
    )
    .unwrap();
    let hero = game.board.living_heroes()[0];
    game.choose_prayers(
        hero,
        &[
            "Furia de Sigmar".to_string(),
            "Imposición de manos".to_string(),
            "Luz purificadora".to_string(),
        ],
    );
    // La primera plegaria es Furia de Sigmar.
    game.apply(Action::Cast {
        spell: 0,
        target: Some(hero),
    });
    game.apply(Action::ResolveCard);
    let entity = game.board.entity(hero).unwrap();
    assert!(entity.furia_sigmar);
    assert!(
        !game.turn.action_taken,
        "Furia permite atacar este mismo turno"
    );
}

#[test]
fn campaigns_follow_the_official_book_order() {
    use rolegame::game::profile::campaign_rank;
    assert_eq!(campaign_rank("luna"), campaign_rank("caida") + 1);
    assert!(campaign_rank("caida") < campaign_rank("delthrak"));
    assert!(campaign_rank("norte") < campaign_rank("congelado"));
    assert!(campaign_rank("congelado") < campaign_rank("espejo"));
    assert!(campaign_rank("cripta") > campaign_rank("delthrak"));
}

#[test]
fn mage_without_elf_chooses_three_groups() {
    let mut game =
        GameState::single_mission_with_heroes("maps/base/mision01.txt", &["Mage".to_string()])
            .unwrap();
    assert!(game.needs_mage_choice().is_some());
    let events = game.choose_mage_spells(&["fire".into(), "water".into()]);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Info(t) if t.contains("3 grupos")))
    );
    game.choose_mage_spells(&["fire".into(), "water".into(), "air".into()]);
    let mage = game.board.living_heroes()[0];
    assert_eq!(game.board.entity(mage).unwrap().spells.len(), 9);
    assert!(game.needs_mage_choice().is_none());
}

#[test]
fn elven_elf_leaves_mage_three_group_choice() {
    let mut game = GameState::single_mission_with_heroes(
        "maps/base/mision01.txt",
        &["Elfo".to_string(), "Mage".to_string()],
    )
    .unwrap();
    game.choose_elf_spells("elven");
    let mage = game
        .board
        .living_heroes()
        .into_iter()
        .find(|id| game.board.entity(*id).unwrap().identity.class == "Mage")
        .unwrap();
    assert!(game.board.entity(mage).unwrap().spells.is_empty());
    assert!(game.needs_mage_choice().is_some());
    game.choose_mage_spells(&["earth".into(), "water".into(), "air".into()]);
    assert_eq!(game.board.entity(mage).unwrap().spells.len(), 9);
}

#[test]
fn reachable_preview_respects_walls_and_range() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1111.#\n\
         #1111.#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword",
    )
    .unwrap();
    let board = Board::new(map);
    let hero = board.entities.iter().find(|e| e.is_hero()).unwrap().id;
    let cells = board.reachable_cells(hero, 1);
    // Vecinos ortogonales libres desde (1,1): (2,1) y (1,2).
    assert!(cells.contains(&(2, 1)));
    assert!(cells.contains(&(1, 2)));
    assert!(!cells.contains(&(3, 1)));
    assert!(!cells.contains(&(0, 1)));
}

#[test]
fn old_save_versions_are_migrated_by_defaults() {
    let game = GameState::single_mission_with_heroes("maps/base/mision01.txt", &[]).unwrap();
    let mut data = game.snapshot().unwrap();
    data.version = 1;
    let loaded = GameState::from_save_data(data).expect("guardado antiguo aceptado");
    assert_eq!(loaded.mission_index, game.mission_index);
}

#[test]
fn hero_can_drop_items() {
    let mut game = GameState::single_mission_with_heroes("maps/base/mision01.txt", &[]).unwrap();
    let hero = game.board.living_heroes()[0];
    let gold_before = game.board.entity(hero).unwrap().gold;
    game.board
        .entity_mut(hero)
        .unwrap()
        .potions
        .push(healing_potion());
    game.apply(Action::DropItem {
        hero,
        slot: rolegame::game::event::InventorySlot::Potion(0),
    });
    assert!(game.board.entity(hero).unwrap().potions.is_empty());
    assert_eq!(game.board.entity(hero).unwrap().gold, gold_before);
}

#[test]
fn seeded_dice_are_deterministic() {
    use rolegame::dice::{Dice, RandomDice};
    let mut a = RandomDice::seeded(42);
    let mut b = RandomDice::seeded(42);
    for _ in 0..20 {
        assert_eq!(a.d6(), b.d6());
    }
}

#[test]
fn linked_trapdoors_fall_dodge_and_climb() {
    use rolegame::dice::DiceFace;
    let map = || {
        Map::parse(
            "[TILES]\n\
             #######\n\
             #1..1.#\n\
             #######\n\
             [ENTITIES]\n\
             Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
             [TRAPDOOR]\n\
             2, 1, 4, 1",
        )
        .unwrap()
    };
    // Caída: escudo no negro -> al otro extremo, 1 PC y turno terminado.
    let mut board = Board::new(map());
    let hero = board.entities.iter().find(|e| e.is_hero()).unwrap().id;
    let max_body = board.entity(hero).unwrap().vitality.max_body;
    let mut turn = fresh_turn();
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull]);
    board.move_step(hero, rolegame::game::Direction::East, &mut turn, &mut dice);
    let entity = board.entity(hero).unwrap();
    assert_eq!((entity.position.x, entity.position.y), (4, 1));
    assert_eq!(entity.vitality.body, max_body - 1);
    assert!(entity.in_trapdoor);
    assert!(turn.turn_over);

    // Esquiva con escudo negro.
    let mut board = Board::new(map());
    let hero = board.entities.iter().find(|e| e.is_hero()).unwrap().id;
    let mut turn = fresh_turn();
    let mut dice = ScriptedDice::new(vec![DiceFace::BlackShield]);
    board.move_step(hero, rolegame::game::Direction::East, &mut turn, &mut dice);
    let entity = board.entity(hero).unwrap();
    assert_eq!((entity.position.x, entity.position.y), (2, 1));
    assert!(!entity.in_trapdoor);
    assert_eq!(entity.vitality.body, max_body);

    // Trepar: falla y no se mueve.
    let mut board = Board::new(map());
    let hero = board.entities.iter().find(|e| e.is_hero()).unwrap().id;
    if let Some(entity) = board.entity_mut(hero) {
        entity.position = Position::new(4, 1);
        entity.in_trapdoor = true;
    }
    let mut turn = fresh_turn();
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull]);
    board.move_step(hero, rolegame::game::Direction::East, &mut turn, &mut dice);
    assert_eq!(board.entity(hero).unwrap().position, Position::new(4, 1));
    assert!(turn.turn_over);

    // Trepar con escudo negro: sale y se mueve.
    let mut board = Board::new(map());
    let hero = board.entities.iter().find(|e| e.is_hero()).unwrap().id;
    if let Some(entity) = board.entity_mut(hero) {
        entity.position = Position::new(4, 1);
        entity.in_trapdoor = true;
    }
    let mut turn = fresh_turn();
    let mut dice = ScriptedDice::new(vec![DiceFace::BlackShield]);
    board.move_step(hero, rolegame::game::Direction::East, &mut turn, &mut dice);
    assert_eq!(board.entity(hero).unwrap().position, Position::new(5, 1));
    assert!(!board.entity(hero).unwrap().in_trapdoor);
}

#[test]
fn game_state_linked_trapdoor_climb_after_revealing_foes() {
    use rolegame::dice::DiceFace;
    use rolegame::game::Direction;
    // Trampilla A (2,1) -> B (3,1), junto a la puerta de la sala 2 con un
    // monstruo. Al caer, el siguiente turno empieza sin enemigos a la vista
    // (movimiento pendiente sin tirar); al abrir la puerta aparece el monstruo.
    let map = || {
        Map::parse(
            "[TILES]\n\
             ########\n\
             #111+22#\n\
             #111+22#\n\
             ########\n\
             [ENTITIES]\n\
             Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
             Enemy, 5, 1, 2, Goblin, Minion, -\n\
             [TRAPDOOR]\n\
             2, 1, 3, 1\n\
             [EXIT]\n\
             6, 2",
        )
        .unwrap()
    };
    let dice = ScriptedDice::new(vec![DiceFace::Skull, DiceFace::Skull])
        .with_fallback_face(DiceFace::BlackShield)
        .with_fallback_d6(1);
    let mut game = GameState::with_dice(map(), Box::new(dice));
    let hero = game.board.living_heroes()[0];
    let max_body = game.board.entity(hero).unwrap().vitality.max_body;
    assert!(!game.board.has_visible_enemies());

    // Cae por la trampilla A al otro extremo B.
    game.apply(Action::Step(Direction::East));
    let entity = game.board.entity(hero).unwrap();
    assert_eq!(entity.position, Position::new(3, 1));
    assert_eq!(entity.vitality.body, max_body - 1);
    assert!(entity.in_trapdoor);
    assert_eq!(game.active_hero, Some(hero));
    assert_eq!(game.turn.pending_move, Some(2));
    assert_eq!(game.turn.movement_remaining, 0);

    // Abre la puerta: aparece el monstruo, pero aún no se ha tirado el
    // movimiento (pending_move = Some(2), 0 casillas gastadas).
    let opened = game.apply(Action::OpenDoor(Direction::East));
    assert!(opened.iter().any(|e| matches!(e, Event::DoorOpened { .. })));
    assert!(game.board.has_visible_enemies());
    assert_eq!(game.turn.pending_move, Some(2));
    // El mínimo gratis (1 casilla por dado) queda disponible aunque la
    // visibilidad haya cambiado a mitad de turno.
    assert_eq!(game.turn.movement_remaining, 2);

    // Primer intento de trepar: dado no negro -> permanece y termina turno.
    let failed = game.apply(Action::Step(Direction::South));
    assert!(
        failed
            .iter()
            .any(|e| matches!(e, Event::Info(t) if t.contains("no logra trepar")))
    );
    assert_eq!(
        game.board.entity(hero).unwrap().position,
        Position::new(3, 1)
    );
    assert!(game.board.entity(hero).unwrap().in_trapdoor);

    // Turno siguiente: de nuevo en la trampilla, con el monstruo a la vista;
    // ahora saca Escudo Negro, sale y puede seguir moviéndose.
    assert_eq!(game.active_hero, Some(hero));
    assert!(game.board.entity(hero).unwrap().in_trapdoor);
    let climbed = game.apply(Action::Step(Direction::South));
    assert!(
        climbed
            .iter()
            .any(|e| matches!(e, Event::Info(t) if t.contains("trepa y sale de la trampilla")))
    );
    let entity = game.board.entity(hero).unwrap();
    assert_eq!(entity.position, Position::new(3, 2));
    assert!(!entity.in_trapdoor);
    assert_eq!(entity.vitality.body, max_body - 1);
    assert!(!game.turn.turn_over);
    assert!(game.turn.movement_remaining > 0);
}

#[test]
fn trapdoor_climb_allowed_with_pending_move_and_visible_foes() {
    use rolegame::dice::DiceFace;
    use rolegame::game::Direction;
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1....#\n\
         #.....#\n\
         #.....#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 1, 3, 0, Goblin, Minion, -\n\
         [TRAPDOOR]\n\
         2, 1, 4, 1\n\
         [EXIT]\n\
         5, 3",
    )
    .unwrap();
    let dice = ScriptedDice::new(vec![DiceFace::BlackShield])
        .with_fallback_face(DiceFace::BlackShield)
        .with_fallback_d6(1);
    let mut game = GameState::with_dice(map, Box::new(dice));
    let hero = game.board.living_heroes()[0];
    if let Some(entity) = game.board.entity_mut(hero) {
        entity.position = Position::new(4, 1);
        entity.in_trapdoor = true;
    }
    game.board.update_visibility();
    assert!(game.board.has_visible_enemies());
    // Movimiento pendiente de tirar (sin casillas inicializadas): no debe
    // impedir el intento de trepar.
    game.turn = HeroTurnState::awaiting_choice(2);
    let events = game.apply(Action::Step(Direction::South));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Info(t) if t.contains("trepa y sale")))
    );
    let entity = game.board.entity(hero).unwrap();
    assert_eq!(entity.position, Position::new(4, 2));
    assert!(!entity.in_trapdoor);
}

#[test]
fn trapdoor_failed_climb_cannot_retry_same_turn() {
    use rolegame::dice::DiceFace;
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1....#\n\
         #.....#\n\
         #.....#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [TRAPDOOR]\n\
         2, 1, 4, 1",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = board.entities.iter().find(|e| e.is_hero()).unwrap().id;
    if let Some(entity) = board.entity_mut(hero) {
        entity.position = Position::new(4, 1);
        entity.in_trapdoor = true;
    }
    let mut turn = fresh_turn();
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull, DiceFace::BlackShield]);
    board.move_step(hero, rolegame::game::Direction::East, &mut turn, &mut dice);
    assert!(turn.turn_over);
    assert!(board.entity(hero).unwrap().in_trapdoor);
    // Segundo intento en el mismo turno: no se tira ni se sale de la trampilla.
    board.move_step(hero, rolegame::game::Direction::East, &mut turn, &mut dice);
    assert_eq!(board.entity(hero).unwrap().position, Position::new(4, 1));
    assert!(board.entity(hero).unwrap().in_trapdoor);
}

#[test]
fn ice_tunnels_link_without_damage() {
    let map = || {
        Map::parse(
            "[TILES]\n\
             #######\n\
             #1..1.#\n\
             #######\n\
             [ENTITIES]\n\
             Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
             [TUNNEL]\n\
             2, 1, 4, 1",
        )
        .unwrap()
    };
    let mut board = Board::new(map());
    let hero = board.entities.iter().find(|e| e.is_hero()).unwrap().id;
    let body = board.entity(hero).unwrap().vitality.body;
    let mut turn = fresh_turn();
    let mut dice = ScriptedDice::new(vec![]);
    board.move_step(hero, rolegame::game::Direction::East, &mut turn, &mut dice);
    let entity = board.entity(hero).unwrap();
    assert_eq!((entity.position.x, entity.position.y), (4, 1));
    assert_eq!(entity.vitality.body, body);
    assert!(!turn.turn_over);
}

#[test]
fn exit_cell_wins_when_all_heroes_reach_it() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1..1.#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [EXIT]\n\
         3, 1",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = board.entities.iter().find(|e| e.is_hero()).unwrap().id;
    let mut turn = fresh_turn();
    let mut dice = ScriptedDice::new(vec![]);
    board.move_step(hero, rolegame::game::Direction::East, &mut turn, &mut dice);
    board.move_step(hero, rolegame::game::Direction::East, &mut turn, &mut dice);
    assert_eq!(board.entity(hero).unwrap().position, Position::new(3, 1));
    assert!(matches!(board.check_objective(), Some(Event::Victory)));
}

#[test]
fn mission_keys_can_be_transferred_dropped_and_picked_up() {
    let mut game = shop_game();
    let heroes = game.board.living_heroes();
    let a = heroes[0];
    let b = heroes[1];
    game.board
        .entity_mut(a)
        .unwrap()
        .keys
        .push("Tiara de la Gema".to_string());
    let events = game.apply(Action::TransferItem {
        from: a,
        to: b,
        slot: InventorySlot::Key(0),
    });
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Info(t) if t.contains("Tiara de la Gema")))
    );
    assert!(
        !game
            .board
            .entity(a)
            .unwrap()
            .keys
            .contains(&"Tiara de la Gema".to_string())
    );
    assert!(
        game.board
            .entity(b)
            .unwrap()
            .keys
            .contains(&"Tiara de la Gema".to_string())
    );

    let pos = game.board.entity(b).unwrap().position;
    let events = game.apply(Action::DropItem {
        hero: b,
        slot: InventorySlot::Key(0),
    });
    assert!(events.iter().any(|e| matches!(e, Event::Info(_))));
    assert!(game.board.entity(b).unwrap().keys.is_empty());
    assert!(
        game.board
            .loot_at(pos.x, pos.y)
            .is_some_and(|pile| pile.keys.iter().any(|k| k == "Tiara de la Gema"))
    );
    game.board.pick_up(b, &mut fresh_turn());
    assert!(
        game.board
            .entity(b)
            .unwrap()
            .keys
            .contains(&"Tiara de la Gema".to_string())
    );
}
