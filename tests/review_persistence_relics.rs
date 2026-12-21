//! Regresiones de la revisión senior: persistencia de victoria/recompensas,
//! cargas del Anillo de Fuego, Cinturón del Poder en Conclusión C y pociones
//! contextuales de Delthrak.

use rolegame::entity::shared::potion::PotionEffect;
use rolegame::entity::shared::potion::{self, Potion};
use rolegame::entity::{EntityId, Position};
use rolegame::game::event::InventorySlot;
use rolegame::game::{Action, Board, Event, GameState, Phase, SaveData};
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
    board.entities.iter().find(|e| e.is_hero()).unwrap().id
}

fn delthrak_missions() -> Vec<String> {
    (1..=16)
        .map(|n| format!("maps/delthrak/mision{n:02}.txt"))
        .collect()
}

fn m16_state(classes: &[String]) -> GameState {
    GameState::from_missions(delthrak_missions(), 15, classes).unwrap()
}

fn trigger_sacrifice(state: &mut GameState, hero: EntityId) {
    state.board.entity_mut(hero).unwrap().position = Position::new(12, 9);
    state.active_hero = Some(hero);
    state.turn = turn_with(4);
    let _ = state.apply(Action::Step(rolegame::game::Direction::East));
}

fn to_json_without(game: &GameState, field: &str) -> SaveData {
    let mut value = serde_json::to_value(game.snapshot().unwrap()).unwrap();
    value.as_object_mut().unwrap().remove(field);
    serde_json::from_value(value).unwrap()
}

#[test]
fn save_load_during_conclusion_c_keeps_victory_and_pending_rewards() {
    let mut state = m16_state(&[]);
    let first = hero_id(&state.board);
    let first_class = state.board.entity(first).unwrap().identity.class.clone();
    trigger_sacrifice(&mut state, first);
    assert!(state.lost_heroes.contains(&first_class));
    assert_eq!(state.phase, Phase::Victory);
    assert_eq!(state.pending_reward_potions.len(), 3);
    let gold_before: u32 = state
        .board
        .living_heroes()
        .iter()
        .map(|id| state.board.entity(*id).unwrap().gold)
        .sum();
    assert_eq!(gold_before, 1400);

    // Recargar en plena Conclusión C conserva victoria, pendientes y oro.
    let loaded = GameState::from_save_data(state.snapshot().unwrap()).unwrap();
    assert_eq!(loaded.phase, Phase::Victory);
    assert_eq!(loaded.pending_reward_potions, state.pending_reward_potions);
    let gold_loaded: u32 = loaded
        .board
        .living_heroes()
        .iter()
        .map(|id| loaded.board.entity(*id).unwrap().gold)
        .sum();
    assert_eq!(gold_loaded, 1400);

    // Elegir una poción y volver a cargar no duplica oro ni recompensas.
    let mut state = loaded;
    let events = state.apply(Action::ChooseRewardPotion {
        potion: "Poción de curación".into(),
    });
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::PotionFound { .. }))
    );
    assert_eq!(state.pending_reward_potions.len(), 2);
    let mut mid = GameState::from_save_data(state.snapshot().unwrap()).unwrap();
    assert_eq!(mid.phase, Phase::Victory);
    assert_eq!(mid.pending_reward_potions.len(), 2);
    let gold_mid: u32 = mid
        .board
        .living_heroes()
        .iter()
        .map(|id| mid.board.entity(*id).unwrap().gold)
        .sum();
    assert_eq!(gold_mid, 1400);
    let girdles = mid
        .board
        .living_heroes()
        .iter()
        .filter(|id| {
            mid.board
                .entity(**id)
                .unwrap()
                .armor_items
                .iter()
                .any(|a| a == "girdle")
        })
        .count();
    assert_eq!(girdles, 1);

    // Un paso en fase de victoria no vuelve a ejecutar mission_victory.
    let _ = mid.apply(Action::EndTurn);
    let gold_after: u32 = mid
        .board
        .living_heroes()
        .iter()
        .map(|id| mid.board.entity(*id).unwrap().gold)
        .sum();
    assert_eq!(gold_after, 1400);
    assert_eq!(mid.phase, Phase::Victory);
}

#[test]
fn solo_sacrifice_victory_survives_save_load_and_legacy_saves() {
    let mut state = m16_state(&["Barbarian".to_string()]);
    let hero = hero_id(&state.board);
    trigger_sacrifice(&mut state, hero);
    assert!(state.board.living_heroes().is_empty());
    assert_eq!(state.phase, Phase::Victory);

    let loaded = GameState::from_save_data(state.snapshot().unwrap()).unwrap();
    assert_eq!(loaded.phase, Phase::Victory);

    // Guardado antiguo sin `phase`: no debe convertirse en Derrota.
    let legacy = to_json_without(&state, "phase");
    let legacy_loaded = GameState::from_save_data(legacy).unwrap();
    assert_eq!(legacy_loaded.phase, Phase::Victory);
}

#[test]
fn legacy_conclusion_c_save_recovers_victory_and_delthrak_potions_flag() {
    let mut state = m16_state(&[]);
    let first = hero_id(&state.board);
    trigger_sacrifice(&mut state, first);
    assert_eq!(state.pending_reward_potions.len(), 3);

    let mut value = serde_json::to_value(state.snapshot().unwrap()).unwrap();
    let obj = value.as_object_mut().unwrap();
    obj.remove("phase");
    obj.insert("version".into(), serde_json::json!(4));
    obj["board"]["map"]
        .as_object_mut()
        .unwrap()
        .remove("delthrak_potions");
    let data: SaveData = serde_json::from_value(value).unwrap();
    assert!(!data.board.map.delthrak_potions);
    let loaded = GameState::from_save_data(data).unwrap();
    assert_eq!(loaded.phase, Phase::Victory);
    assert_eq!(loaded.pending_reward_potions.len(), 3);
    assert!(loaded.board.map.delthrak_potions);
    assert!(loaded.uses_delthrak_potions());
    let gold: u32 = loaded
        .board
        .living_heroes()
        .iter()
        .map(|id| loaded.board.entity(*id).unwrap().gold)
        .sum();
    assert_eq!(gold, 1400);
}

#[test]
fn legacy_shop_save_without_phase_restores_shop() {
    let mut state = GameState::single_mission_with_heroes("maps/base/mision01.txt", &[]).unwrap();
    state.phase = Phase::Shop;
    let data = to_json_without(&state, "phase");
    let loaded = GameState::from_save_data(data).unwrap();
    assert_eq!(loaded.phase, Phase::Shop);
}

#[test]
fn choose_reward_potion_requires_victory() {
    let mut state = GameState::single_mission_with_heroes("maps/base/mision01.txt", &[]).unwrap();
    let hero = hero_id(&state.board);
    state.pending_reward_potions.push(hero);
    let potions_before = state.board.entity(hero).unwrap().potions.len();
    assert_ne!(state.phase, Phase::Victory);
    let events = state.apply(Action::ChooseRewardPotion {
        potion: "Poción de curación".into(),
    });
    assert!(events.iter().any(|e| matches!(e, Event::Info(_))));
    assert_eq!(state.pending_reward_potions.len(), 1);
    assert_eq!(
        state.board.entity(hero).unwrap().potions.len(),
        potions_before
    );
}

#[test]
fn fire_ring_uses_survive_mission_transition() {
    let missions = vec![
        "maps/base/mision01.txt".to_string(),
        "maps/base/mision02.txt".to_string(),
    ];
    let mut game = GameState::from_missions(missions, 0, &[]).unwrap();
    let hero = hero_id(&game.board);
    {
        let entity = game.board.entity_mut(hero).unwrap();
        entity.artifacts.push("anillo_fuego".into());
        entity.fire_ring_uses = 1;
    }
    game.board.map.no_shop = true;
    game.board.kill_all = true;
    game.board.return_to_stairs = false;
    game.board.entities.retain(|e| e.is_hero());
    let events = game.apply(Action::EndTurn);
    assert!(events.iter().any(|e| matches!(e, Event::Victory)));
    assert_eq!(game.mission_index, 1);
    let ring_hero = game
        .board
        .entities
        .iter()
        .find(|e| e.is_hero() && e.artifacts.iter().any(|a| a == "anillo_fuego"))
        .expect("el Anillo de Fuego se conserva al cambiar de misión");
    assert_eq!(ring_hero.fire_ring_uses, 1);
}

#[test]
fn fire_ring_transfer_preserves_remaining_charges() {
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #11..#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Hero, 2, 1, 1, Dwarf, Dwarf, short_sword",
    )
    .unwrap();
    let mut game = GameState::with_dice(map, Box::new(rolegame::dice::ScriptedDice::new(vec![])));
    let heroes = game.board.living_heroes();
    let (from, to) = (heroes[0], heroes[1]);
    {
        let entity = game.board.entity_mut(from).unwrap();
        entity.artifacts.push("anillo_fuego".into());
        entity.fire_ring_uses = 1;
    }
    let events = game.apply(Action::TransferItem {
        from,
        to,
        slot: InventorySlot::Artifact(0),
    });
    assert!(events.iter().any(|e| matches!(e, Event::Info(_))));
    let source = game.board.entity(from).unwrap();
    assert!(!source.artifacts.iter().any(|a| a == "anillo_fuego"));
    assert_eq!(source.fire_ring_uses, 0);
    let target = game.board.entity(to).unwrap();
    assert!(target.artifacts.iter().any(|a| a == "anillo_fuego"));
    assert_eq!(target.fire_ring_uses, 1);

    // Soltarlo también limpia sus cargas.
    let events = game.apply(Action::DropItem {
        hero: to,
        slot: InventorySlot::Artifact(0),
    });
    assert!(events.iter().any(|e| matches!(e, Event::Info(_))));
    assert_eq!(game.board.entity(to).unwrap().fire_ring_uses, 0);
}

#[test]
fn conclusion_c_girdle_skips_mage_and_warlock() {
    let classes = vec![
        "Dwarf".to_string(),
        "Mage".to_string(),
        "Warlock".to_string(),
        "Barbarian".to_string(),
    ];
    let mut state = m16_state(&classes);
    let sacrifice = hero_id(&state.board);
    assert_eq!(
        state.board.entity(sacrifice).unwrap().identity.class,
        "Dwarf"
    );
    trigger_sacrifice(&mut state, sacrifice);
    assert_eq!(state.phase, Phase::Victory);
    assert_eq!(state.board.living_heroes().len(), 3);
    for id in state.board.living_heroes() {
        let entity = state.board.entity(id).unwrap();
        let has_girdle = entity.armor_items.iter().any(|a| a == "girdle");
        if matches!(entity.identity.class.as_str(), "Mage" | "Warlock") {
            assert!(!has_girdle, "{} no puede llevar el Cinturón", entity.name());
        }
    }
    let barbarian = state
        .board
        .living_heroes()
        .into_iter()
        .find(|id| state.board.entity(*id).unwrap().identity.class == "Barbarian")
        .unwrap();
    assert!(
        state
            .board
            .entity(barbarian)
            .unwrap()
            .armor_items
            .iter()
            .any(|a| a == "girdle")
    );
}

#[test]
fn delthrak_healing_potion_is_contextual_in_shop_and_rewards() {
    // Fuera de Delthrak: curación normal (200, 2 PC) y sin variante Delthrak.
    let mut base = GameState::single_mission_with_heroes("maps/base/mision01.txt", &[]).unwrap();
    let catalog = base.shop_catalog();
    assert!(!catalog.iter().any(|i| i.name.contains("Delthrak")));
    assert!(!catalog.iter().any(|i| i.id == "potion_heal_delthrak"));
    let heal = catalog.iter().find(|i| i.id == "potion_heal").unwrap();
    assert_eq!(heal.price, 200);
    let choices = base.reward_potion_choices_for();
    assert!(!choices.iter().any(|p| p.name.contains("Delthrak")));
    assert!(
        choices
            .iter()
            .any(|p| p.name == "Poción de curación" && p.price == 200)
    );

    base.phase = Phase::Shop;
    let hero = hero_id(&base.board);
    base.board.entity_mut(hero).unwrap().gold = 1000;
    let before_gold = base.board.entity(hero).unwrap().gold;
    let events = base.buy_for(hero, "potion_heal_delthrak");
    assert!(events.iter().any(|e| matches!(e, Event::Info(_))));
    assert_eq!(base.board.entity(hero).unwrap().gold, before_gold);
    let events = base.buy_for(hero, "potion_heal");
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::ShopBought { price: 200, .. }))
    );
    let bought = base
        .board
        .entity(hero)
        .unwrap()
        .potions
        .last()
        .unwrap()
        .clone();
    assert_eq!(bought.price, 200);
    assert!(matches!(bought.effect, PotionEffect::Restore(2)));

    // En Delthrak: "Poción de curación" es la de 500 y 1 Dado Rojo.
    let mut delthrak =
        GameState::single_mission_with_heroes("maps/delthrak/mision01.txt", &[]).unwrap();
    assert!(delthrak.uses_delthrak_potions());
    let catalog = delthrak.shop_catalog();
    assert!(!catalog.iter().any(|i| i.name.contains("Delthrak")));
    let heal_items: Vec<_> = catalog
        .iter()
        .filter(|i| i.name == "Poción de curación")
        .collect();
    assert_eq!(heal_items.len(), 1);
    assert_eq!(heal_items[0].price, 500);
    let choices = delthrak.reward_potion_choices_for();
    assert!(choices.iter().any(|p| p.name == "Poción de curación"
        && p.price == 500
        && matches!(p.effect, PotionEffect::RestoreRedDie)));

    delthrak.phase = Phase::Shop;
    let hero = hero_id(&delthrak.board);
    delthrak.board.entity_mut(hero).unwrap().gold = 1000;
    let events = delthrak.buy_for(hero, "potion_heal");
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::ShopBought { price: 500, .. }))
    );
    // El id heredado sigue funcionando como alias en Delthrak.
    let events = delthrak.buy_for(hero, "potion_heal_delthrak");
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::ShopBought { price: 500, .. }))
    );
    assert_eq!(delthrak.board.entity(hero).unwrap().gold, 0);
    for potion in &delthrak.board.entity(hero).unwrap().potions {
        assert_eq!(potion.name, "Poción de curación");
        assert_eq!(potion.price, 500);
        assert!(matches!(potion.effect, PotionEffect::RestoreRedDie));
    }

    // by_name_for también distingue el contexto.
    let d = potion::by_name_for("Poción de curación", true).unwrap();
    assert_eq!(d.name, "Poción de curación");
    assert_eq!(d.price, 500);
    assert!(matches!(d.effect, PotionEffect::RestoreRedDie));
    let n = potion::by_name_for("Poción de curación", false).unwrap();
    assert_eq!(n.price, 200);
    assert!(matches!(n.effect, PotionEffect::Restore(2)));
    assert!(potion::by_name_for("Poción de curación (Delthrak)", false).is_none());
}

#[test]
fn reward_potion_choice_rejects_delthrak_variant_outside_delthrak_and_accepts_legacy_alias_inside()
{
    let mut base = GameState::single_mission_with_heroes("maps/base/mision01.txt", &[]).unwrap();
    let hero = hero_id(&base.board);
    base.phase = Phase::Victory;
    base.pending_reward_potions = vec![hero];
    let events = base.apply(Action::ChooseRewardPotion {
        potion: "Poción de curación (Delthrak)".into(),
    });
    assert!(events.iter().any(|e| matches!(e, Event::Info(_))));
    assert_eq!(base.pending_reward_potions, vec![hero]);
    let events = base.apply(Action::ChooseRewardPotion {
        potion: "Poción de curación".into(),
    });
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::PotionFound { .. }))
    );
    let potion = base
        .board
        .entity(hero)
        .unwrap()
        .potions
        .last()
        .unwrap()
        .clone();
    assert_eq!(potion.price, 200);
    assert!(matches!(potion.effect, PotionEffect::Restore(2)));

    let mut delthrak =
        GameState::single_mission_with_heroes("maps/delthrak/mision01.txt", &[]).unwrap();
    let hero = hero_id(&delthrak.board);
    delthrak.phase = Phase::Victory;
    delthrak.pending_reward_potions = vec![hero];
    // Compatibilidad con el nombre histórico usado por guardados/tests.
    let events = delthrak.apply(Action::ChooseRewardPotion {
        potion: "Poción de curación (Delthrak)".into(),
    });
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::PotionFound { .. }))
    );
    let potion: Potion = delthrak
        .board
        .entity(hero)
        .unwrap()
        .potions
        .last()
        .unwrap()
        .clone();
    assert_eq!(potion.name, "Poción de curación");
    assert_eq!(potion.price, 500);
    assert!(matches!(potion.effect, PotionEffect::RestoreRedDie));
}
