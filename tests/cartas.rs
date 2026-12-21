//! Catálogo de textos completos de cartas (`cartas.txt`).

use rolegame::game::cartas;

#[test]
fn cartas_txt_contiene_bloque_trowl_completo() {
    let cards = cartas::parse(cartas::CARTAS_TXT).expect("cartas.txt válido");
    let nombres: Vec<&str> = cards.iter().map(|c| c.nombre.as_str()).collect();
    for esperado in [
        "Fuego de la Ira",
        "Valentía",
        "A Través de la Roca",
        "Cura Corporal",
        "Bola de Fuego",
        "Botas de Conejo",
        "Aguja contra el Veneno",
        "Polvo de Desaparición",
        "Brazalete de Curación",
        "Daga Mágica Arrojadiza",
        "Poción de Restauración",
        "Poción de Batalla",
        "Poción de Destreza",
        "Antídoto contra Venenos",
    ] {
        assert!(nombres.contains(&esperado), "falta la carta {esperado}");
    }
    assert_eq!(
        cards
            .iter()
            .filter(|c| c.expansion == "El Retorno del Señor de los Brujos")
            .count(),
        14
    );
    assert_eq!(cards.len(), 458);
    for (expansion, esperado) in [
        ("Base", 82),
        ("Base (Extra FM)", 1),
        ("Base (Bruja Demoníaca y Druida Oso, FM)", 2),
        ("Mythic (FM)", 32),
        ("Jefes Finales (FM)", 11),
        ("El Retorno del Señor de los Brujos", 14),
        ("La Torre de Kellar", 9),
        ("La Torre de Kellar - Jefes Finales (FM)", 6),
        ("La Profecía de Telor", 10),
        ("El Tormento de la Reina de los Espíritus", 8),
        ("El Retorno del Señor de los Brujos - Jefes Finales (FM)", 7),
        ("Nuevos Comienzos - Jefes Finales (FM)", 7),
        ("El Horror Congelado", 36),
        ("El Horror Congelado - Extra (FM)", 5),
        ("El Horror Congelado - Jefes Finales (FM)", 4),
        ("La Maga del Espejo", 34),
        ("La Maga del Espejo - Jefes Finales (FM)", 3),
        ("La Luna del Terror", 56),
        ("Las Junglas de Delthrak", 35),
        ("La Cripta de la Oscuridad Perpetua", 18),
        ("La Horda del Ogro", 17),
        ("Mazo de Eventos (opcional)", 46),
        ("Héroes HQ21 (Pícaro y Monje)", 15),
    ] {
        assert_eq!(
            cards.iter().filter(|c| c.expansion == expansion).count(),
            esperado,
            "cartas de {expansion}"
        );
    }
    for card in &cards {
        assert!(!card.texto.trim().is_empty(), "{} sin texto", card.nombre);
    }
    let bola = cartas::por_nombre_y_tipo("Bola de Fuego", "Pergamino de Hechizo").unwrap();
    assert!(bola.texto.contains("Causará 2 Puntos de Daño Corporal"));
    assert!(
        bola.texto
            .contains("El Pergamino se desintegra después de utilizarse")
    );
    assert_eq!(
        cartas::texto("Pergamino de Hechizo: Fuego de la Ira"),
        cartas::texto_de("Fuego de la Ira", "Pergamino de Hechizo")
    );
    assert_eq!(
        cartas::por_nombre("Poción de Restauración").unwrap().precio,
        Some(500)
    );
    assert!(cartas::texto_o("Carta que no existe", "respaldo") == "respaldo");
}

#[test]
fn base_incluye_hechizos_equipo_tesoro_artefactos_y_homonimos() {
    for nombre in [
        "Tempestad",
        "Fuego de la Ira",
        "Dormir",
        "Cura Corporal",
        "Poción Heroica",
        "Poción Curativa",
        "Yelmo",
        "Espada Ancha",
        "Armadura de Borin",
        "Elixir de Vida",
        "Monstruo Errante",
    ] {
        assert!(cartas::por_nombre(nombre).is_some(), "falta base: {nombre}");
    }
    let hero = cartas::por_nombre_y_tipo("Tempestad", "Hechizo de Héroe").unwrap();
    let terror = cartas::por_nombre_y_tipo("Tempestad", "Hechizo de Terror").unwrap();
    assert!(hero.texto.contains("Monstruo de tu elección"));
    assert!(terror.texto.contains("Héroe de tu elección"));
    assert_ne!(hero.id, terror.id);
    assert_eq!(cartas::por_id("oro_15").unwrap().copias, 2);
    assert_eq!(cartas::por_id("gema_35").unwrap().copias, 2);
    assert_eq!(cartas::por_id("peligro_foso").unwrap().copias, 2);
    assert_eq!(
        cartas::texto_de("Fuego de la Ira", "Hechizo de Héroe").unwrap(),
        "Este Hechizo puede lanzarse sobre cualquier Monstruo, envolviéndolo en llamas. Causará 1 Punto de Daño Corporal, a menos que el Monstruo inmediatamente saque un 5 o un 6 con un Dado Rojo."
    );
    assert!(
        cartas::texto_de("Fuego de la Ira", "Pergamino de Hechizo")
            .unwrap()
            .contains("se desintegra")
    );
}

#[test]
fn expansiones_verificadas_visualmente_tienen_sus_cartas() {
    // Kellar: los textos de sus pergaminos salen del PDF de cartas, no solo
    // de docs/fuentes (p. ej. Genio incluye "podrá" y "mostrando lo que hay más allá").
    let genio = cartas::por_id("kellar_genio").unwrap();
    assert!(genio.texto.contains("podrá hacer"));
    assert!(genio.texto.contains("mostrando lo que hay más allá"));
    assert!(
        genio
            .texto
            .ends_with("se desintegra después de utilizarse.")
    );

    // Espejo: los textos se cotejaron visualmente contra el PDF; docs/fuentes
    // tenía textos distintos en varios artefactos y hechizos.
    let espejo = cartas::por_id("espejo_espejo_magico").unwrap();
    assert!(
        espejo
            .texto
            .contains("devuelva a un Héroe cualquier Hechizo")
    );
    let arco = cartas::por_id("espejo_arco_elfico_venganza").unwrap();
    assert!(arco.texto.contains("Solo una elfa puede usar este Arco"));
    assert_eq!(
        cartas::por_id("espejo_fm_sinestra").unwrap().texto,
        "Movimiento / Ataque / Defensa / Cuerpo / Mente: 8 / 4 / 4 / 4 / 9."
    );

    // Trowl FM: la carta impresa da Mente 6 al Señor de los Brujos (el libro, 5).
    assert!(
        cartas::por_id("trowl_fm_senor_brujos")
            .unwrap()
            .texto
            .contains("10 / 5 / 6 / 4 / 6")
    );

    // Horror Congelado: pergamino y hechizo de Terror comparten nombre pero no tipo.
    assert!(
        cartas::por_id("congelado_perg_escalofrio")
            .unwrap()
            .texto
            .contains("cualquier Monstruo Adyacente")
    );
    assert!(
        cartas::por_id("congelado_terror_escalofrio")
            .unwrap()
            .texto
            .contains("cualquier Héroe o Monstruo Adyacente")
    );
    assert!(
        cartas::por_id("congelado_fm_vilor")
            .unwrap()
            .texto
            .contains("Mente: 8 / 2 / 5 / 3 / 7")
    );

    // Luna, Delthrak, Cripta, Horda y online.
    assert!(
        cartas::por_id("luna_celeridad")
            .unwrap()
            .texto
            .contains("Dulce como el arrope")
    );
    assert_eq!(
        cartas::por_id("delthrak_corazon_esmeralda").unwrap().precio,
        None
    );
    assert_eq!(
        cartas::por_id("delthrak_pocion_sabiduria_ancestral")
            .unwrap()
            .precio,
        Some(400)
    );
    assert_eq!(
        cartas::por_id("cripta_antidoto_veneno").unwrap().precio,
        Some(300)
    );
    assert!(
        cartas::por_id("toh_gruzbella_valerosa")
            .unwrap()
            .texto
            .contains("Desviar")
    );
    assert_eq!(
        cartas::por_id("nc_fm_guanteletes").unwrap().precio,
        Some(550)
    );
    for (id, nombre) in [
        ("hq21_picaro", "Pícaro"),
        ("hq21_picara", "Pícara"),
        ("hq21_monje", "Monje"),
    ] {
        let card = cartas::por_id(id).unwrap();
        assert_eq!(card.nombre, nombre);
        assert_eq!(card.tipo, "Carta de Héroe");
    }
    assert!(
        cartas::por_id("hq21_ojo_tormenta")
            .unwrap()
            .texto
            .contains("Ataque sin Arma")
    );
    assert!(
        cartas::por_id("hq21_marejada")
            .unwrap()
            .texto
            .contains("tirada total de Movimiento")
    );

    // Mazo de eventos opcional: las 46 cartas del motor están en cartas.txt.
    assert_eq!(
        cartas::todas()
            .iter()
            .filter(|c| c.expansion == "Mazo de Eventos (opcional)")
            .count(),
        46
    );
    assert!(
        cartas::por_nombre("Doble Problema")
            .unwrap()
            .texto
            .contains("dos cartas más")
    );
}

#[test]
fn titulos_y_alias_coinciden_con_el_motor() {
    assert_eq!(
        cartas::titulo_o("poción de curación", "respaldo"),
        "Poción de Curación"
    );
    assert_eq!(
        cartas::titulo_o("Carta inexistente", "respaldo"),
        "respaldo"
    );
    assert!(
        cartas::texto("Anillo del Retorno")
            .unwrap()
            .contains("punto de partida de la Misión")
    );
    assert!(
        cartas::texto("Cráneo de Zafiros")
            .unwrap()
            .contains("piedras preciosas de cobalto")
    );
    assert!(
        cartas::texto_de("Parada con Escudo", "Habilidad")
            .unwrap()
            .contains("cancelar ese daño")
    );
    assert!(
        cartas::texto_de("Fuego de la Ira", "Pergamino de Hechizo")
            .unwrap()
            .contains("se desintegra")
    );
}

#[test]
fn parser_de_cartas_rechaza_errores() {
    let dup = "=== A ===\ntexto: uno\n=== a ===\ntexto: dos\n";
    let err = cartas::parse(dup).unwrap_err();
    assert!(err.contains("duplicada"), "{err}");
    let sin_texto = "=== A ===\ntipo: Poción\n";
    let err = cartas::parse(sin_texto).unwrap_err();
    assert!(err.contains("sin texto"), "{err}");
    let fuera = "texto: uno\n";
    let err = cartas::parse(fuera).unwrap_err();
    assert!(err.contains("fuera de una carta"), "{err}");
    let precio = "=== A ===\nprecio: caro\ntexto: uno\n";
    let err = cartas::parse(precio).unwrap_err();
    assert!(err.contains("Precio inválido"), "{err}");
}

#[test]
fn nombres_de_cartas_de_terror_y_pergaminos_resuelven_en_el_motor() {
    // El nombre de carta «Aliento Ácido» sin el sufijo «(Venim)».
    let acido = rolegame::game::terror::by_name("Aliento Ácido").expect("Aliento Ácido");
    assert_eq!(acido.name, "Aliento Ácido (Venim)");
    // Los títulos completos de pergamino de La Cripta resuelven al hechizo base.
    for nombre in [
        "Pergamino de Hechizo — Rayo Mortífero",
        "Pergamino de Hechizo — Tempestad",
    ] {
        assert!(
            rolegame::entity::shared::spell::by_name(nombre).is_some(),
            "falta resolver {nombre}"
        );
    }
}
