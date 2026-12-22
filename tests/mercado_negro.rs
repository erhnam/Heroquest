//! Mercado Negro: catálogo especial, venta de objetos a mitad de precio y
//! disponibilidad marcada por [BLACK_MARKET].

use rolegame::dice::ScriptedDice;
use rolegame::game::event::InventorySlot;
use rolegame::game::{GameState, Phase};
use rolegame::map::Map;

fn shop_state(with_market: bool) -> (GameState, rolegame::entity::EntityId) {
    let section = if with_market {
        "\n[BLACK_MARKET]\n"
    } else {
        ""
    };
    let map = Map::parse(&format!(
        "[TILES]\n\
         ##########\n\
         #11111111#\n\
         ##########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         {section}"
    ))
    .unwrap();
    let mut state = GameState::with_dice(map, Box::new(ScriptedDice::new(vec![])));
    let hero = state.board.living_heroes()[0];
    state.phase = Phase::Shop;
    state.board.entity_mut(hero).unwrap().gold = 1000;
    state
        .board
        .entity_mut(hero)
        .unwrap()
        .potions
        .push(rolegame::entity::shared::potion::shop_healing_potion());
    (state, hero)
}

#[test]
fn mercado_negro_habilita_catalogo_especial_y_venta() {
    let (mut state, hero) = shop_state(true);
    assert!(state.black_market_open());
    let catalog = state.shop_catalog();
    assert!(
        catalog.iter().any(|item| item.id == "bm_abrojos")
            || catalog
                .iter()
                .any(|item| matches!(item.effect, rolegame::game::ShopEffect::Abrojos))
    );
    assert!(catalog.iter().any(|item| item.name == "Bomba de Humo"));
    assert!(
        catalog
            .iter()
            .any(|item| item.name == "Estuche de Reactivos")
    );

    let offers = state.sell_offers(hero);
    let potion = offers
        .iter()
        .find(|(label, _, _)| label.starts_with("Poción:"))
        .cloned()
        .expect("la poción debe poder venderse");
    assert_eq!(potion.2, 100, "Poción de curación 200 -> mitad");
    let before = state.board.entity(hero).unwrap().gold;
    let events = state.sell_item(hero, InventorySlot::Potion(0));
    assert!(
        events
            .iter()
            .any(|e| e.text().contains("Mercado Negro") && e.text().contains("100")),
        "{:?}",
        events.iter().map(|e| e.text()).collect::<Vec<_>>()
    );
    assert!(state.board.entity(hero).unwrap().potions.is_empty());
    assert_eq!(state.board.entity(hero).unwrap().gold, before + 100);
}

#[test]
fn sin_marcador_no_hay_mercado_negro_ni_venta() {
    let (mut state, hero) = shop_state(false);
    assert!(!state.black_market_open());
    assert!(state.sell_offers(hero).is_empty());
    let before = state.board.entity(hero).unwrap().gold;
    let events = state.sell_item(hero, InventorySlot::Potion(0));
    assert!(events[0].text().contains("no está disponible"));
    assert_eq!(state.board.entity(hero).unwrap().gold, before);
    assert!(state.board.entity(hero).unwrap().potions.len() == 1);
}

#[test]
fn no_shop_anula_tambien_el_mercado_negro() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [BLACK_MARKET]\n\
         [NO_SHOP]\n",
    )
    .unwrap();
    assert!(map.black_market);
    assert!(map.no_shop);
    let state = GameState::with_dice(map, Box::new(ScriptedDice::new(vec![])));
    assert!(!state.black_market_open());
}
