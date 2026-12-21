//! Armas de expansión con nombre propio o variante de dados.

use rolegame::entity::shared::weapon;
use rolegame::game::{cartas, shop};

#[test]
fn lanza_de_dragon_y_varita_de_telor_respetan_su_carta() {
    let lanza = rolegame::entity::shared::weapon::by_name("Lanza de Dragón").unwrap();
    assert_eq!(lanza.name, "Lanza de Dragón");
    assert_eq!(lanza.attack_dice, 3);
    assert!(lanza.allows_diagonal);
    let _ = cartas::por_id("cripta_lanza_dragon").expect("carta de Lanza de dragón");

    let varita = cartas::por_id("ttp_varita").expect("carta de Varita de Telor");
    let Some(shop::ShopEffect::Weapon(weapon)) = shop::item_from_card(varita).map(|i| i.effect)
    else {
        panic!("la Varita de Telor debe venderse como arma");
    };
    assert_eq!(weapon.name, "Varita");
    assert_eq!(weapon.attack_dice, 2);

    let base = cartas::por_nombre("Varita").expect("Varita Mythic");
    let Some(shop::ShopEffect::Weapon(weapon)) = shop::item_from_card(base).map(|i| i.effect)
    else {
        panic!("la Varita Mythic debe venderse como arma");
    };
    assert_eq!(weapon.attack_dice, 3);

    assert_eq!(
        weapon::by_name("Espada Larga de Hueso").unwrap().name,
        "Espada Larga de Hueso"
    );
    let hacha = weapon::by_name("Hacha de Batalla de Hielo").unwrap();
    assert_eq!(hacha.name, "Hacha de Batalla de Hielo");
    assert_eq!(hacha.attack_dice, 4);
}
