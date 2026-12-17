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
    assert_eq!(cards.len(), 142);
    assert_eq!(cards.iter().filter(|c| c.expansion == "Base").count(), 82);
    assert_eq!(
        cards
            .iter()
            .filter(|c| c.expansion == "Base (Extra FM)")
            .count(),
        1
    );
    assert_eq!(
        cards
            .iter()
            .filter(|c| c.expansion == "Mythic (FM)")
            .count(),
        32
    );
    assert_eq!(
        cards
            .iter()
            .filter(|c| c.expansion == "Jefes Finales (FM)")
            .count(),
        11
    );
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
