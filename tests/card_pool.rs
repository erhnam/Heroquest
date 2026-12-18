//! Selección de cartas Base + expansión y misiones personalizadas.

use rolegame::game::cartas;
use rolegame::game::{CardCategory, CardPool, GameState, TreasureDeck};

#[test]
fn campanas_oficiales_incluyen_base_mas_su_expansion() {
    let base = CardPool::for_campaign("base");
    assert!(base.contains_id("gema_35"));
    assert!(base.contains_name("Fuego de la Ira"));
    assert!(!base.contains_id("espejo_espejo_magico"));
    assert!(!base.contains_id("congelado_perg_escalofrio"));

    // Las cartas de héroe (y sus habilidades/hechizos) están siempre
    // disponibles en Base y en cualquier expansión.
    for id in [
        "hq21_picaro",
        "hq21_picara",
        "hq21_monje",
        "hq21_bandolera",
        "hq21_ojo_tormenta",
        "hq21_marejada",
    ] {
        assert!(base.contains_id(id), "falta héroe {id} en Base");
    }
    assert!(base.contains_name("Bardo"));
    assert!(base.contains_name("Bruja"));
    assert!(base.contains_name("Druida"));
    assert!(base.contains_name("Cuento Inspirador"));
    assert!(base.contains_name("Cambio de Forma"));

    let espejo = CardPool::for_campaign("espejo");
    assert!(espejo.contains_id("gema_35"), "siempre incluye Base");
    assert!(espejo.contains_id("hq21_picara"));
    assert!(espejo.contains_id("hq21_monje"));
    assert!(espejo.contains_id("espejo_espejo_magico"));
    assert!(
        espejo
            .cards()
            .iter()
            .any(|c| c.expansion == "La Maga del Espejo")
    );
    assert!(!espejo.contains_id("luna_celeridad"));
    assert!(!espejo.contains_id("congelado_perg_escalofrio"));

    let luna = CardPool::for_campaign("luna");
    assert!(luna.contains_id("luna_celeridad"));
    assert!(luna.contains_id("gema_35"));
    assert!(!luna.contains_id("espejo_espejo_magico"));

    let ltdk = CardPool::for_campaign("ltdk");
    assert!(ltdk.contains_id("kellar_genio"));
    assert!(ltdk.cards().iter().any(|c| c.expansion.contains("Kellar")));

    // Las categorías se derivan del catálogo real.
    assert!(
        espejo
            .cards_in_category(CardCategory::ChaosSpells)
            .iter()
            .any(|c| c.nombre == "Espejo Mágico")
    );
    assert!(
        espejo
            .cards_in_category(CardCategory::Treasure)
            .iter()
            .any(|c| c.nombre == "Paseo Aéreo")
    );
    assert!(
        luna.cards_in_category(CardCategory::Potions)
            .iter()
            .any(|c| c.nombre == "Celeridad")
    );
}

#[test]
fn deck_de_tesoro_se_construye_desde_el_pool() {
    let base = TreasureDeck::from_pool(&CardPool::base_only());
    assert_eq!(base.remaining(), 25);

    let delthrak = TreasureDeck::from_pool(&CardPool::for_campaign("delthrak"));
    assert_eq!(delthrak.remaining(), 27);

    let espejo_pool = CardPool::for_campaign("espejo");
    let mut espejo = TreasureDeck::from_pool(&espejo_pool);
    assert_eq!(espejo.remaining(), 29);
    let mut titles = Vec::new();
    while let Some(card) = espejo.draw() {
        titles.push(card.titulo());
    }
    for esperado in ["Paseo Aéreo", "Capa Élfica de Paso", "¡Tesoro Escondido!"] {
        assert!(
            titles.iter().any(|t| t == esperado),
            "falta {esperado} en el mazo de Espejo"
        );
    }

    // Una selección personalizada solo lleva las cartas marcadas.
    let mut custom = CardPool::base_only();
    custom.set("espejo_paseo_aereo", true);
    custom.set("luna_celeridad", true); // no es Tesoro: no afecta al mazo
    // Las cartas de héroe no se pueden desmarcar.
    custom.set("hq21_picara", false);
    custom.toggle("hq21_monje");
    assert!(custom.contains_id("hq21_picara"));
    assert!(custom.contains_id("hq21_monje"));
    let deck = TreasureDeck::from_pool(&custom);
    assert_eq!(deck.remaining(), 26);
}

#[test]
fn las_cartas_del_mazo_muestran_titulo_y_texto_reales() {
    let mut deck = TreasureDeck::full();
    let card = deck.draw().unwrap();
    assert_eq!(card.titulo(), "Gema!");
    assert!(card.texto_carta().contains("vieja bota"));
    assert!(card.aviso().contains("35 Monedas de Oro"));

    // Una carta de expansión en el mazo conserva su texto literal.
    let mut espejo = TreasureDeck::from_pool(&CardPool::for_campaign("espejo"));
    let mut found = None;
    while let Some(card) = espejo.draw() {
        if card.titulo() == "Paseo Aéreo" {
            found = Some(card);
            break;
        }
    }
    let card = found.expect("Paseo Aéreo debe estar en el mazo de Espejo");
    assert!(card.texto_carta().contains("barrera de aire"));
}

#[test]
fn mision_personalizada_guarda_su_pool_y_lo_usa_al_cargar() {
    let mut pool = CardPool::base_only();
    pool.set("espejo_paseo_aereo", true);
    pool.set("gema_35", false);
    let game =
        GameState::single_mission_with_heroes_and_pool("maps/base/mision01.txt", &[], pool.clone())
            .unwrap();
    assert_eq!(game.card_pool, pool);
    // 25 base - 2 Gemas (copias) + 1 Paseo Aéreo = 24.
    assert_eq!(game.deck.remaining(), 24);

    let data = game.snapshot().unwrap();
    assert_eq!(data.card_pool.as_ref(), Some(&pool));
    let loaded = GameState::from_save_data(data).unwrap();
    assert_eq!(loaded.card_pool, pool);
    assert_eq!(loaded.deck.remaining(), 24);
}

#[test]
fn alias_de_nombres_y_categorias_cubren_el_catalogo() {
    // Todas las cartas del catálogo caen en alguna categoría visible.
    for card in cartas::todas() {
        assert!(
            CardCategory::ALL.iter().any(|cat| cat.matches(card)),
            "carta sin categoría: {} ({})",
            card.nombre,
            card.tipo
        );
    }
    let pool = CardPool::for_campaign("cripta");
    assert!(pool.contains_name("Bola de Fuego"));
    assert!(pool.contains_name("Venim, dragón"));
}

#[test]
fn tienda_filtra_por_pool_y_anade_cartas_de_la_expansion() {
    let base = GameState::single_mission_with_heroes("maps/base/mision01.txt", &[]).unwrap();
    let base_cat = base.shop_catalog();
    assert!(
        base_cat
            .iter()
            .any(|i| i.id == "potion_heal" && i.price == 200)
    );
    assert!(
        !base_cat
            .iter()
            .any(|i| i.name == "Poción de Restauración Superior")
    );

    let espejo = GameState::single_mission_with_heroes("maps/espejo/mision01.txt", &[]).unwrap();
    let cat = espejo.shop_catalog();
    assert!(
        cat.iter()
            .any(|i| i.name == "Poción de Restauración Superior" && i.price == 800),
        "falta la poción de Espejo en la tienda"
    );
    assert!(
        cat.iter()
            .any(|i| i.name == "Poción de Visión" && i.price == 500)
    );
    assert!(cat.iter().any(|i| i.name == "Estoque"));
}

#[test]
fn pociones_de_expansion_conservan_texto_y_efecto() {
    use rolegame::entity::shared::PotionEffect;
    use rolegame::entity::shared::potion;
    let rest = cartas::por_nombre_y_tipo("Poción de Restauración", "Poción").unwrap();
    let pot = potion::from_card(rest).unwrap();
    assert_eq!(pot.name, "Poción de Restauración");
    assert_eq!(pot.price, 500);
    assert!(matches!(pot.effect, PotionEffect::RestoreBodyMind(1, 1)));
    assert!(
        pot.description
            .contains("1 Punto Corporal y 1 Punto Mental")
    );

    let batalla = cartas::por_nombre_y_tipo("Poción de Batalla", "Poción").unwrap();
    let pot = potion::from_card(batalla).unwrap();
    assert!(matches!(pot.effect, PotionEffect::Battle));

    let recuerdo = cartas::por_nombre_y_tipo("Poción del Recuerdo", "Poción").unwrap();
    let pot = potion::from_card(recuerdo).unwrap();
    assert!(matches!(pot.effect, PotionEffect::RestoreSpells(1)));
}

#[test]
fn pociones_de_expansion_completas() {
    use rolegame::entity::shared::PotionEffect;
    use rolegame::entity::shared::potion;
    let effects = [
        ("Poción de Destreza", PotionEffect::Dexterity),
        ("Poción de Fuerza Gélida", PotionEffect::FrostStrength),
        ("Poción Furia de Batalla", PotionEffect::BattleFury),
        ("Poción de Piel Congelada", PotionEffect::FrozenSkin),
        (
            "Poción de Resistencia Mágica",
            PotionEffect::MagicResistance,
        ),
        ("Poción de Calidez", PotionEffect::Warmth),
        (
            "Poción de Destino Imprevisible",
            PotionEffect::UnpredictableFate,
        ),
    ];
    for (name, expected) in effects {
        let card = cartas::por_nombre(name).unwrap_or_else(|| panic!("falta la carta {name}"));
        let pot = potion::from_card(card).unwrap_or_else(|| panic!("sin efecto {name}"));
        let same = std::mem::discriminant(&pot.effect) == std::mem::discriminant(&expected);
        assert!(same, "{name}: efecto inesperado {:?}", pot.effect);
    }
    let superior = cartas::por_nombre("Poción de Restauración Superior").unwrap();
    assert!(matches!(
        potion::from_card(superior).unwrap().effect,
        PotionEffect::SupremeRestore
    ));
    let maldicion =
        cartas::por_nombre("Poción de Curación de la Maldición del Hombre Lobo").unwrap();
    assert!(matches!(
        potion::from_card(maldicion).unwrap().effect,
        PotionEffect::CureLycanthropy
    ));
}
