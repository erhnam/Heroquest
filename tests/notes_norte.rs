//! Comprobaciones de la Misión Online 2 «En las Tierras del Norte»
//! (`maps/norte/mision01.txt`).
//!
//! El libro es una misión en solitario con un aliado animal (Trotanieves).
//! El proyecto exige cuatro héroes, así que se despliegan los cuatro clásicos
//! y se documentan las limitaciones en las NOTAS del propio mapa:
//! - No existen razas Gremlin de Hielo, Yeti ni Lobo; se usan las más cercanas.
//! - Los túneles de hielo 1-2-3 se modelan con `[TUNNEL]` (traslado sin daño).
//! - La jaula/palanca, el robo de los Gremlins y el trono que se derrite no
//!   se pueden automatizar; se representan con muebles y puertas estáticas.

use rolegame::entity::Entity;
use rolegame::map::{Map, SpecialTreasure, Tile};

fn mission() -> Map {
    Map::load("maps/norte/mision01.txt").unwrap_or_else(|e| panic!("maps/norte/mision01.txt: {e}"))
}

fn treasures(map: &Map, room: u32) -> Vec<&SpecialTreasure> {
    map.special_treasures
        .iter()
        .filter(|t| t.room == room)
        .collect()
}

fn enemy<'a>(map: &'a Map, name: &str) -> &'a Entity {
    map.entity_placements
        .iter()
        .map(|p| &p.entity)
        .find(|e| e.identity.name == name)
        .unwrap_or_else(|| panic!("falta el enemigo {name}"))
}

fn enemies<'a>(map: &'a Map, name: &str) -> Vec<&'a Entity> {
    map.entity_placements
        .iter()
        .map(|p| &p.entity)
        .filter(|e| e.identity.name == name)
        .collect()
}

#[test]
fn m01_parsea_tablero_y_heroes() {
    let map = mission();

    assert_eq!(
        (map.width, map.height),
        (28, 21),
        "el tablero debe ser 28x21"
    );
    for row in map.tiles.chunks(map.width) {
        assert_eq!(row.len(), map.width, "fila de [TILES] con ancho incorrecto");
    }

    // Borde de roca de una casilla.
    for x in 0..map.width as i32 {
        for y in [0, map.height as i32 - 1] {
            assert!(
                matches!(map.tile_at(x, y), Some(Tile::Wall)),
                "borde superior/inferior no es roca en ({x},{y})"
            );
        }
    }
    for y in 0..map.height as i32 {
        for x in [0, map.width as i32 - 1] {
            assert!(
                matches!(map.tile_at(x, y), Some(Tile::Wall)),
                "borde izquierdo/derecho no es roca en ({x},{y})"
            );
        }
    }

    let heroes: Vec<&Entity> = map
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .filter(|e| e.is_hero())
        .collect();
    assert_eq!(heroes.len(), 4, "deben ser cuatro héroes");
    for hero in &heroes {
        assert_eq!(hero.room_id, 0, "los héroes empiezan en la cueva (sala 0)");
        assert!(
            map.is_stairs(hero.position.x, hero.position.y),
            "el héroe {} debe empezar sobre la escalera",
            hero.identity.name
        );
    }

    let stairs = map.stairs();
    assert_eq!(stairs.len(), 4, "la escalera de entrada debe ser 2x2");
    assert_eq!(map.doors.len(), 22, "número de puertas de borde");
}

#[test]
fn m01_salas_y_puertas_coherentes() {
    let map = mission();

    // Diez salas: C, 3, 6, D, 9, G, A, 16, B y E.
    let rooms: std::collections::HashSet<u32> = map
        .room_ids
        .iter()
        .flatten()
        .copied()
        .filter(|r| *r > 0)
        .collect();
    assert_eq!(rooms.len(), 10, "faltan o sobran salas: {rooms:?}");

    assert_eq!(map.room_id_at(8, 3), 9, "C debe ser la sala 1");
    assert_eq!(
        map.room_id_at(11, 3),
        3,
        "la sala del deslizadero debe ser 2"
    );
    assert_eq!(
        map.room_id_at(16, 3),
        8,
        "la sala superior central debe ser 3"
    );
    assert_eq!(map.room_id_at(20, 3), 7, "D debe ser la sala 4");
    assert_eq!(map.room_id_at(20, 7), 6, "la sala del fuego debe ser 5");
    assert_eq!(map.room_id_at(13, 10), 12, "G debe ser la sala 6");
    assert_eq!(map.room_id_at(8, 12), 15, "A debe ser la sala 7");
    assert_eq!(
        map.room_id_at(11, 16),
        19,
        "la sala inferior izquierda debe ser 8"
    );
    assert_eq!(map.room_id_at(16, 16), 20, "B debe ser la sala 9");
    assert_eq!(map.room_id_at(20, 16), 23, "E debe ser la sala 10");

    // Cada puerta une dos casillas transitables (nunca roca).
    for door in &map.doors {
        let (nx, ny) = Map::edge_neighbor(door.x, door.y, door.dir);
        for (x, y) in [(door.x, door.y), (nx, ny)] {
            assert!(
                !matches!(map.tile_at(x, y), Some(Tile::Wall) | Some(Tile::Blocked)),
                "puerta sobre roca en ({x},{y})"
            );
        }
    }

    // Puertas clave de las NOTAS y de las entradas de cada sala.
    let mut doors: Vec<(i32, i32, u8)> = map.doors.iter().map(|d| (d.x, d.y, d.dir)).collect();
    doors.sort_unstable();
    for expected in [
        (6, 10, 0),  // cueva -> corredor
        (9, 3, 0),   // C -> sala 2
        (12, 3, 0),  // sala 2 -> corredor
        (12, 5, 0),  // sala 2 -> corredor
        (10, 6, 1),  // sala 2 -> corredor sur
        (14, 3, 0),  // corredor -> sala 3
        (17, 3, 0),  // sala 3 -> D
        (16, 6, 1),  // sala 3 -> corredor sur
        (20, 5, 1),  // D -> sala 5
        (17, 7, 0),  // corredor -> sala 5
        (18, 9, 1),  // sala 5 -> corredor
        (13, 7, 1),  // corredor -> G
        (10, 10, 0), // túnel de hielo -> G
        (16, 10, 0), // G -> corredor F
        (14, 12, 1), // G -> corredor sur
        (9, 10, 1),  // corredor -> A
        (10, 13, 1), // corredor -> sala 8
        (12, 14, 0), // sala 8 -> corredor
        (16, 13, 1), // corredor -> B
        (14, 15, 0), // corredor -> B
        (18, 16, 0), // B -> E
        (20, 14, 1), // corredor -> E
    ] {
        assert!(doors.contains(&expected), "falta la puerta {expected:?}");
    }

    // Todas las salas tienen al menos una puerta.
    for room in rooms {
        let connected = map.doors.iter().any(|d| {
            let (nx, ny) = Map::edge_neighbor(d.x, d.y, d.dir);
            map.room_id_at(d.x, d.y) == room || map.room_id_at(nx, ny) == room
        });
        assert!(connected, "la sala {room} no tiene puerta");
    }
}

#[test]
fn m01_notas_a_e_tesoros_y_muebles() {
    let map = mission();

    // A (sala 7): mochila con Juego de Herramientas y dos Pociones de Curación.
    let a = treasures(&map, 15);
    assert!(
        a.iter()
            .any(|t| t.label.contains("Juego de Herramientas") && t.gold == 0),
        "A: falta el Juego de Herramientas"
    );
    assert_eq!(
        a.iter()
            .filter(|t| t.potion.as_deref() == Some("Poción de curación mayor"))
            .count(),
        2,
        "A: faltan las dos Pociones de Curación (4 PC)"
    );

    // C (sala 1): Espada Larga al buscar tesoro.
    assert!(
        treasures(&map, 9)
            .iter()
            .any(|t| t.weapon.as_deref() == Some("Espada Larga")),
        "C: falta la Espada Larga"
    );
    assert!(
        map.furniture
            .iter()
            .any(|f| f.room_id == 9 && f.name.contains("Prisión")),
        "C: falta la jaula del oso polar"
    );

    // D (sala 4): 200 oro, Brazalete de Hielo y Poción de Curación.
    let d = treasures(&map, 7);
    assert!(d.iter().any(|t| t.gold == 200), "D: faltan los 200 oro");
    assert!(
        d.iter()
            .any(|t| t.artifact.as_deref() == Some("brazalete_hielo")
                && t.label.contains("Brazalete de Hielo")),
        "D: falta el Brazalete de Hielo"
    );
    assert!(
        d.iter()
            .any(|t| t.potion.as_deref() == Some("Poción de curación mayor")),
        "D: falta la Poción de Curación"
    );
    assert!(
        map.furniture
            .iter()
            .any(|f| f.room_id == 7 && f.name == "Sarcófago"),
        "D: falta la tumba"
    );

    // E (sala 10): Yelmo, Poción de Curación y 50 oro.
    let e = treasures(&map, 23);
    assert!(
        e.iter()
            .any(|t| t.armor.as_deref() == Some("helmet") && t.label == "Yelmo"),
        "E: falta el Yelmo"
    );
    assert!(e.iter().any(|t| t.gold == 50), "E: faltan los 50 oro");
    assert!(
        e.iter()
            .any(|t| t.potion.as_deref() == Some("Poción de curación mayor")),
        "E: falta la Poción de Curación"
    );

    // G (sala 6): trono congelado (el motor no puede derretirlo).
    assert!(
        map.furniture
            .iter()
            .any(|f| f.room_id == 12 && f.name == "Trono grande"),
        "G: falta el trono congelado"
    );

    // Ningún mueble tapa las dos casillas de una puerta.
    for door in &map.doors {
        let (nx, ny) = Map::edge_neighbor(door.x, door.y, door.dir);
        for (x, y) in [(door.x, door.y), (nx, ny)] {
            assert!(
                !map.furniture.iter().any(|f| f.covers(x, y)),
                "un mueble tapa la puerta en ({x},{y})"
            );
        }
    }
}

#[test]
fn m01_jefes_y_monstruos() {
    let map = mission();

    // G: Jracksfot 8/3/3/4/4 + Tempestad.
    let boss = enemy(&map, "Jracksfot Aliento de Escarcha");
    assert_eq!(boss.combat.attack, 3, "Jracksfot: ataque");
    assert_eq!(boss.combat.defense, 3, "Jracksfot: defensa");
    assert_eq!(boss.vitality.body, 4, "Jracksfot: cuerpo");
    assert_eq!(boss.vitality.mind, 4, "Jracksfot: mente");
    assert_eq!(boss.fixed_movement, 8, "Jracksfot: movimiento");
    assert!(
        boss.terror_spells.iter().any(|s| s.name == "Tempestad"),
        "Jracksfot debe conocer Tempestad"
    );
    assert_eq!(boss.room_id, 12, "Jracksfot debe estar en G");

    // Yetis 8/3/3/5/2 (no hay raza Yeti en el catálogo).
    let yetis = enemies(&map, "Yeti");
    assert!(yetis.len() >= 2, "faltan los Yetis del plano");
    for yeti in yetis {
        assert_eq!(yeti.combat.attack, 3, "Yeti: ataque");
        assert_eq!(yeti.combat.defense, 3, "Yeti: defensa");
        assert_eq!(yeti.vitality.body, 5, "Yeti: cuerpo");
        assert_eq!(yeti.vitality.mind, 2, "Yeti: mente");
        assert_eq!(yeti.fixed_movement, 8, "Yeti: movimiento");
    }

    // Oso polar de guerra 6/4+4/3/6/2 (dos ataques por la raza polarwarbear).
    let bear = enemy(&map, "Oso Polar de Guerra");
    assert_eq!(bear.combat.attack, 4, "Oso: ataque");
    assert_eq!(bear.combat.defense, 3, "Oso: defensa");
    assert_eq!(bear.vitality.body, 6, "Oso: cuerpo");
    assert_eq!(bear.vitality.mind, 2, "Oso: mente");
    assert_eq!(bear.fixed_movement, 6, "Oso: movimiento");
    assert!(
        bear.abilities.extra_attacks >= 1,
        "el Oso Polar de Guerra debe tener dos ataques"
    );
    assert_eq!(bear.room_id, 9, "el Oso debe estar en C");

    // Gremlins de Hielo 10/2/3/3/3 (Goblin con overrides).
    let gremlins = enemies(&map, "Gremlin de Hielo");
    assert!(gremlins.len() >= 8, "faltan Gremlins de Hielo en el plano");
    for gremlin in gremlins {
        assert_eq!(gremlin.combat.attack, 2, "Gremlin: ataque");
        assert_eq!(gremlin.combat.defense, 3, "Gremlin: defensa");
        assert_eq!(gremlin.vitality.body, 3, "Gremlin: cuerpo");
        assert_eq!(gremlin.vitality.mind, 3, "Gremlin: mente");
        assert_eq!(gremlin.fixed_movement, 10, "Gremlin: movimiento");
    }

    // B: lobo momificado (raza genérica, sin estadísticas inventadas).
    assert_eq!(
        enemy(&map, "Lobo Momificado").room_id,
        20,
        "el Lobo Momificado debe estar en B"
    );

    assert!(
        map.wandering.iter().any(|w| w == "Goblin"),
        "el errante debe ser el Gremlin de Hielo (Goblin)"
    );
}

#[test]
fn m01_notas_f_g_y_salida() {
    let map = mission();

    // F: la puerta fría está entre G y el corredor, junto a la letra F.
    assert!(
        map.door_between(16, 10, 17, 10).is_some(),
        "F: falta la puerta fría (16,10)-(17,10)"
    );
    assert_eq!(map.room_id_at(16, 10), 12);
    assert_eq!(map.room_id_at(17, 10), 0);

    // G: el trono congelado está en la sala del jefe.
    assert!(
        map.furniture
            .iter()
            .any(|f| f.room_id == 12 && f.name == "Trono grande"),
        "G: falta el trono"
    );

    // Los túneles de hielo no se convierten en puertas mágicas aleatorias.
    assert!(
        !map.has_teleport(),
        "los túneles 1-2-3 no deben usar [TELEPORT]"
    );

    // La salida es la escalera de la cueva de entrada.
    assert_eq!(map.stairs().len(), 4);
}

// Los tres túneles de hielo del plano enlazan sus parejas sin daño.
#[test]
fn m01_tuneles_de_hielo() {
    let map = mission();
    assert_eq!(map.tunnels.len(), 3, "el plano trae tres túneles de hielo");
    let mut pairs: Vec<((i32, i32), (i32, i32))> = map
        .tunnels
        .iter()
        .map(|t| {
            let a = (t.ax, t.ay);
            let b = (t.bx, t.by);
            if a <= b { (a, b) } else { (b, a) }
        })
        .collect();
    pairs.sort();
    assert_eq!(
        pairs,
        vec![
            ((9, 12), (12, 7)),
            ((17, 8), (21, 11)),
            ((17, 14), (20, 13)),
        ],
        "las tres parejas de túneles del plano"
    );
    for ((ax, ay), (bx, by)) in &pairs {
        assert!(map.is_walkable(*ax, *ay), "origen de túnel sobre roca");
        assert!(map.is_walkable(*bx, *by), "destino de túnel sobre roca");
    }
    assert!(
        !map.has_teleport(),
        "los túneles de hielo no son puertas mágicas con [TELEPORT]"
    );

    let text = std::fs::read_to_string("maps/norte/mision01.txt").expect("leer el mapa");
    assert!(
        text.contains("[TUNNEL]") && text.contains("Túneles de hielo 1-2-3"),
        "las NOTAS deben documentar las tres parejas"
    );
}
