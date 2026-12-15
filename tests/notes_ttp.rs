//! Comprobaciones de las notas A, B, C… del libro de La Profecía de Telor.
//!
//! Cada test valida los elementos de mapa que implementan una nota (tesoros,
//! muebles con trampa, puertas secretas, jefes, escaleras) y, cuando el motor
//! no puede representar la regla, exige que quede documentada en el propio
//! mapa con una línea `# Nota X:`.

use rolegame::map::{Map, SpecialTreasure};

fn load(n: u32) -> Map {
    let path = format!("maps/ttp/mision{n:02}.txt");
    Map::load(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn source(n: u32) -> String {
    let path = format!("maps/ttp/mision{n:02}.txt");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn has_note(n: u32, letter: &str) -> bool {
    source(n).contains(&format!("# Nota {letter}:"))
}

fn treasure<'a>(map: &'a Map, room: u32, needle: &str) -> &'a SpecialTreasure {
    map.special_treasures
        .iter()
        .find(|t| t.room == room && t.label.contains(needle))
        .unwrap_or_else(|| panic!("falta tesoro '{needle}' en la sala {room}"))
}

fn has_door(map: &Map, x: i32, y: i32, dir: u8, secret: bool) -> bool {
    map.doors
        .iter()
        .any(|d| d.x == x && d.y == y && d.dir == dir && d.secret == secret)
}

/// La Profecía de Telor no usa trampillas enlazadas ni túneles de hielo.
fn assert_no_links(map: &Map) {
    assert!(
        map.trapdoors.is_empty(),
        "la Profecía de Telor no debe tener [TRAPDOOR]"
    );
    assert!(
        map.tunnels.is_empty(),
        "la Profecía de Telor no debe tener [TUNNEL]"
    );
}

fn assert_exit(map: &Map, x: i32, y: i32) {
    assert_eq!(map.exit, Some((x, y)), "salida esperada en ({x},{y})");
    assert!(
        map.is_walkable(x, y),
        "la casilla de salida ({x},{y}) debe ser transitable"
    );
    assert!(
        !map.is_stairs(x, y),
        "la salida ({x},{y}) no debe estar en la escalera"
    );
}

fn assert_room_note(map: &Map, room: u32, needle: &str) {
    assert!(
        map.room_notes
            .iter()
            .any(|(r, text)| *r == room && text.contains(needle)),
        "falta la nota pública de la sala {room} con «{needle}»"
    );
}

fn named_enemy<'a>(map: &'a Map, name: &str) -> &'a rolegame::entity::Entity {
    map.entity_placements
        .iter()
        .map(|p| &p.entity)
        .find(|e| e.is_enemy() && e.name() == name)
        .unwrap_or_else(|| panic!("falta el enemigo con nombre '{name}'"))
}

#[test]
fn m01_notas_a_b_c_d() {
    let map = load(1);
    for letter in ["A", "B", "C", "D"] {
        assert!(
            has_note(1, letter),
            "misión 1: falta documentar la nota {letter}"
        );
    }
    // A: puerta secreta ya abierta entre las dos habitaciones.
    assert!(
        has_door(&map, 5, 7, 0, false),
        "misión 1: falta la puerta A (5,7 E)"
    );
    // B y C: nota del escritorio y poción del armario.
    assert_eq!(treasure(&map, 5, "Nota descolorida").gold, 0);
    assert_eq!(
        treasure(&map, 13, "Armario").potion.as_deref(),
        Some("Poción curativa")
    );
    // D: diario protegido por una trampa de mobiliario en la sala 7.
    treasure(&map, 12, "Diario de Melar");
    let shelf = map
        .furniture
        .iter()
        .find(|f| f.room_id == 12 && f.name == "Estante")
        .expect("misión 1: falta el estante del diario en la sala 7");
    let trap = shelf
        .trap
        .as_ref()
        .expect("misión 1: el estante no tiene trampa");
    assert_eq!(trap.name, "Diario protegido");
    assert_eq!(trap.damage, 1);
}

#[test]
fn m02_notas_a_b_c_d_e() {
    let map = load(2);
    for letter in ["A", "B", "C", "D", "E"] {
        assert!(
            has_note(2, letter),
            "misión 2: falta documentar la nota {letter}"
        );
    }
    // C: entrada oeste.
    assert!(
        has_door(&map, 0, 10, 0, false),
        "misión 2: falta la puerta C"
    );
    // A: las dos puertas que se abren al pasar el primer héroe.
    assert!(
        has_door(&map, 7, 1, 1, false),
        "misión 2: falta la puerta A superior"
    );
    assert!(
        has_door(&map, 7, 18, 1, false),
        "misión 2: falta la puerta A inferior"
    );
    // D: gran escalera.
    let stairs = map.stairs();
    assert!(stairs.contains(&(12, 8)) && stairs.contains(&(12, 9)));
    // E: Vara de Telequinesis en la sala 6.
    treasure(&map, 12, "Vara de Telequinesis");
}

#[test]
fn m03_notas_a_b_c_d_e() {
    let map = load(3);
    for letter in ["A", "B", "C", "D", "E"] {
        assert!(
            has_note(3, letter),
            "misión 3: falta documentar la nota {letter}"
        );
    }
    // C: tres cofres con poción.
    let potions = map
        .special_treasures
        .iter()
        .filter(|t| t.room == 12 && t.label.contains("Cofre del tercer nivel"))
        .count();
    assert_eq!(potions, 3, "misión 3: faltan los tres cofres de la nota C");
    // D: tomo que recupera hechizos.
    assert_eq!(
        treasure(&map, 12, "Tomo de hechicería").potion.as_deref(),
        Some("Poción de sabiduría ancestral")
    );
    // E: Gor-Lethim Kar, movimiento 8 e inmune al fuego.
    let boss = named_enemy(&map, "Gor-Lethim Kar");
    assert_eq!(boss.fixed_movement, 8);
    assert!(boss.abilities.fire_immune);
    assert!(
        has_door(&map, 16, 10, 0, true),
        "misión 3: falta la puerta secreta final"
    );
}

#[test]
fn m04_notas_a_b_c_d_e_f_g() {
    let map = load(4);
    for letter in ["A", "B", "C", "D", "E", "F", "G"] {
        assert!(
            has_note(4, letter),
            "misión 4: falta documentar la nota {letter}"
        );
    }
    // A: puerta secreta de la sala 2.
    assert!(
        has_door(&map, 22, 1, 1, true),
        "misión 4: falta la puerta secreta A"
    );
    // C, F y G.
    assert_eq!(treasure(&map, 6, "Nota apresurada").gold, 0);
    assert_eq!(treasure(&map, 20, "Cofre F").gold, 200);
    assert_eq!(treasure(&map, 12, "Cofre G").gold, 150);
    assert!(
        !map.special_treasures.iter().any(|t| t.label == "Cofre E"),
        "misión 4: E no es un tesoro"
    );
}

#[test]
fn m05_notas_a_b_c_d() {
    let map = load(5);
    for letter in ["A", "B", "C", "D"] {
        assert!(
            has_note(5, letter),
            "misión 5: falta documentar la nota {letter}"
        );
    }
    // A: esqueletos de abominaciones con 3 PC.
    let skeletons = map
        .entity_placements
        .iter()
        .filter(|p| p.entity.is_enemy() && p.declared_room == 4 && p.entity.vitality.body == 3)
        .count();
    assert!(skeletons >= 3, "misión 5: faltan los esqueletos de 3 PC");
    // B: librería y cofre de 150.
    assert!(
        map.furniture
            .iter()
            .any(|f| f.room_id == 1 && f.name == "Librería")
    );
    assert_eq!(treasure(&map, 1, "Cofre B").gold, 150);
    // D: altar y tomo azul.
    assert!(
        map.furniture
            .iter()
            .any(|f| f.room_id == 13 && f.name == "Altar")
    );
    assert_eq!(
        treasure(&map, 13, "Tomo azul").potion.as_deref(),
        Some("Gran poción curativa")
    );
}

#[test]
fn m06_notas_a_b_c() {
    let map = load(6);
    for letter in ["A", "B", "C"] {
        assert!(
            has_note(6, letter),
            "misión 6: falta documentar la nota {letter}"
        );
    }
    // A: Puerta Bruja secreta en el norte.
    assert!(
        has_door(&map, 13, 0, 1, true),
        "misión 6: falta la Puerta Bruja"
    );
}

#[test]
fn m07_notas_a_b_c_d_e_f_x() {
    let map = load(7);
    for letter in ["A", "B", "C", "D", "E", "F", "X"] {
        assert!(
            has_note(7, letter),
            "misión 7: falta documentar la nota {letter}"
        );
    }
    // D: dos pociones en la sala 7.
    let potions = map
        .special_treasures
        .iter()
        .filter(|t| t.room == 20 && t.potion.as_deref() == Some("Poción curativa"))
        .count();
    assert_eq!(potions, 2);
    // E: cofre de carta de tesoro, sin oro fijo.
    assert_eq!(treasure(&map, 13, "Cofre E").gold, 0);
    // F: mapa de la Tumba.
    treasure(&map, 4, "Mapa de la Tumba de Telor");
    // X: hechicero del Terror con sus tres hechizos y movimiento 8.
    let sorcerer = named_enemy(&map, "Hechicero del Terror");
    assert_eq!(sorcerer.fixed_movement, 8);
}

#[test]
fn m08_notas_a_b_c_d_e_f_g() {
    let map = load(8);
    for letter in ["A", "B", "C", "D", "E", "F", "G"] {
        assert!(
            has_note(8, letter),
            "misión 8: falta documentar la nota {letter}"
        );
    }
    // B, C, E, F y G.
    assert_eq!(
        treasure(&map, 26, "Elixir de Vida").potion.as_deref(),
        Some("Poción curativa")
    );
    assert_eq!(treasure(&map, 26, "250 monedas").gold, 250);
    assert_eq!(treasure(&map, 1, "300 monedas").gold, 300);
    assert!(treasure(&map, 26, "Piel de Roca").scroll.is_some());
    treasure(&map, 26, "Tumba de Telor");
    assert!(
        map.furniture
            .iter()
            .any(|f| f.room_id == 26 && f.name == "Tumba"),
        "misión 8: la tumba de Telor debe estar en la sala 26"
    );
    // Entrada de la escalera secreta.
    assert!(map.stairs().contains(&(25, 10)));
}

#[test]
fn m09_notas_a_b_c_d_e() {
    let map = load(9);
    for letter in ["A", "B", "C", "D", "E"] {
        assert!(
            has_note(9, letter),
            "misión 9: falta documentar la nota {letter}"
        );
    }
    // D: esqueletos de 2 PC.
    let skeletons = map
        .entity_placements
        .iter()
        .filter(|p| {
            p.entity.is_enemy()
                && p.entity.vitality.body == 2
                && p.entity.name() != "Hechicero del Terror"
        })
        .count();
    assert!(skeletons >= 4, "misión 9: faltan los esqueletos de 2 PC");
    // E: hechicero en la casilla X (11,18).
    let boss = named_enemy(&map, "Hechicero del Terror");
    assert_eq!((boss.position.x, boss.position.y), (11, 18));
    assert_eq!(boss.room_id, 19);
    assert_eq!(boss.fixed_movement, 8);
}

#[test]
fn m10_notas_a_b_c_d_e_f_g() {
    let map = load(10);
    for letter in ["A", "B", "C", "D", "E", "F", "G"] {
        assert!(
            has_note(10, letter),
            "misión 10: falta documentar la nota {letter}"
        );
    }
    // A: esqueletos de los grandes magos con 2 PC.
    let skeletons = map
        .entity_placements
        .iter()
        .filter(|p| {
            p.entity.is_enemy() && p.entity.vitality.body == 2 && p.entity.name() != "Melar"
        })
        .count();
    assert!(skeletons >= 4, "misión 10: faltan los esqueletos de 2 PC");
    // C: dos cofres con poción mayor en la sala 7.
    let potions = map
        .special_treasures
        .iter()
        .filter(|t| t.room == 20 && t.potion.as_deref() == Some("Poción de curación mayor"))
        .count();
    assert_eq!(potions, 2);
    // E: páginas del Ritual, sin hechizo.
    let ritual = treasure(&map, 5, "Ritual del Juicio");
    assert_eq!(ritual.gold, 0);
    assert!(ritual.scroll.is_none());
    // G: Melar en la abominación de la arena.
    let melar = named_enemy(&map, "Melar");
    assert_eq!((melar.position.x, melar.position.y), (18, 3));
    assert_eq!(melar.room_id, 7);
}

#[test]
fn m11_notas_a_b_c_d_e_f_g() {
    let map = load(11);
    for letter in ["A", "B", "C", "D", "E", "F", "G"] {
        assert!(
            has_note(11, letter),
            "misión 11: falta documentar la nota {letter}"
        );
    }
    // A: la sala de la escalera es la sala 3; la puerta secreta no se coloca.
    assert!(map.stairs().contains(&(3, 17)));
    assert!(map.stairs().contains(&(4, 17)));
    // B: jefe orco de 3 PC en la sala de guardia (sala 4).
    let boss = named_enemy(&map, "Jefe Orco");
    assert_eq!(boss.vitality.body, 3);
    assert_eq!(boss.room_id, 13);
    // C: chimenea en la sala 5.
    assert!(
        map.furniture
            .iter()
            .any(|f| f.room_id == 20 && f.name == "Chimenea")
    );
    // D, F y G.
    assert_eq!(treasure(&map, 7, "300 monedas").gold, 300);
    assert!(treasure(&map, 7, "Cura Corporal").scroll.is_some());
    treasure(&map, 12, "Caja con aro");
    assert_eq!(
        treasure(&map, 13, "Rayo Mortífero").scroll.as_deref(),
        Some("Bola de Fuego")
    );
    // E: Melar en la casilla X (16,8).
    let melar = named_enemy(&map, "Melar");
    assert_eq!((melar.position.x, melar.position.y), (16, 8));
    assert_eq!(melar.room_id, 12);
}

#[test]
fn m12_notas_a_b_c_d_e_f() {
    let map = load(12);
    for letter in ["A", "B", "C", "D", "E", "F"] {
        assert!(
            has_note(12, letter),
            "misión 12: falta documentar la nota {letter}"
        );
    }
    // C: poción élfica (restauración completa).
    assert_eq!(
        treasure(&map, 12, "Poción élfica").potion.as_deref(),
        Some("Gran poción curativa")
    );
    // E: cofre de carta de tesoro; F no es un tesoro.
    assert_eq!(treasure(&map, 20, "Cofre E").gold, 0);
    assert!(
        !map.special_treasures.iter().any(|t| t.label == "Cofre F"),
        "misión 12: F es Fellmarak, no un cofre"
    );
    // F: Fellmarak en la casilla X (19,18).
    let boss = named_enemy(&map, "Fellmarak");
    assert_eq!((boss.position.x, boss.position.y), (19, 18));
    assert_eq!(boss.room_id, 23);
    // A/B: Gawr usa estadísticas de gárgola.
    let gawr = named_enemy(&map, "Gawr");
    assert_eq!((gawr.position.x, gawr.position.y), (15, 16));
}

#[test]
fn m13_notas_a_b_c_d_e() {
    let map = load(13);
    for letter in ["A", "B", "C", "D", "E"] {
        assert!(
            has_note(13, letter),
            "misión 13: falta documentar la nota {letter}"
        );
    }
    // C: poción en cada una de las dos salas C representadas.
    assert_eq!(
        treasure(&map, 13, "Poción de curación").potion.as_deref(),
        Some("Poción curativa")
    );
    assert_eq!(
        treasure(&map, 4, "Poción de curación").potion.as_deref(),
        Some("Poción curativa")
    );
    // D: pergamino de poción curativa en la sala 1.
    assert_eq!(
        treasure(&map, 4, "Pergamino de Poción Curativa")
            .scroll
            .as_deref(),
        Some("Cura Corporal")
    );
    // E: Fellmarak en la casilla X (15,10), con Cuerpo 0.
    let boss = named_enemy(&map, "Fellmarak");
    assert_eq!((boss.position.x, boss.position.y), (15, 10));
    assert_eq!(boss.room_id, 12);
    assert_eq!(boss.vitality.body, 0);
}

#[test]
fn ttp_salidas_de_mision() {
    // Misiones que se completan saliendo por una puerta o escalera concreta.
    let exits = [
        (2, 13, 8),  // gran escalera de la nota D
        (3, 17, 10), // umbral de la puerta secreta a Turekk Tor
        (5, 6, 14),  // escaleras de salida de la nota D
        (6, 1, 10),  // puerta principal oeste de la nota A
        (7, 26, 10), // puerta este de los archivos
        (8, 24, 10), // escalera secreta hacia los Salones
        (9, 14, 12), // escalera de la Sala del Altar
    ];
    for (n, x, y) in exits {
        assert_exit(&load(n), x, y);
    }

    // Misiones de búsqueda o de enfrentamiento final: no son una huida.
    for n in [1, 4, 10, 11, 12, 13] {
        assert_eq!(
            load(n).exit,
            None,
            "misión {n}: no debe tener [EXIT] si el objetivo no es salir"
        );
    }
}

#[test]
fn ttp_sin_trampillas_ni_tuneles() {
    for n in 1..=13 {
        assert_no_links(&load(n));
    }
}

#[test]
fn ttp_notas_publicas_de_sala() {
    let m8 = load(8);
    assert_eq!(m8.room_notes.len(), 1, "misión 8: una nota pública");
    assert_room_note(&m8, 26, "Te doy la bienvenida");
    assert_room_note(&m8, 26, "Salones de los Grandes Magos");

    let m11 = load(11);
    assert_eq!(m11.room_notes.len(), 1, "misión 11: una nota pública");
    assert_room_note(&m11, 12, "Melar invoca abominaciones");

    let m12 = load(12);
    assert_eq!(m12.room_notes.len(), 1, "misión 12: una nota pública");
    assert_room_note(&m12, 20, "Os he estado esperando");

    // Las letras privadas de Zargon no se convierten en notas de sala.
    for n in [1, 2, 3, 4, 5, 6, 7, 9, 10, 13] {
        assert!(
            load(n).room_notes.is_empty(),
            "misión {n}: no debe tener [ROOM_NOTE]"
        );
    }
}
