//! Comprobaciones de la Misión Online 005, *El Regreso de la Reina Bruja*
//! (`maps/reinabruja`).
//!
//! El PDF trae una sola misión con notas A-G. Cada test carga el mapa y
//! verifica lo que la nota describe: tesoros, objetos, jefes y puertas. Las
//! reglas que el formato no puede representar (palancas de las estatuas,
//! teletransportes, puertas azules de un solo lado) quedan documentadas en el
//! propio mapa y no se comprueban aquí.

use rolegame::entity::{Entity, EntityType};
use rolegame::map::{Map, Tile};

fn load() -> Map {
    Map::load("maps/reinabruja/mision01.txt")
        .unwrap_or_else(|e| panic!("no carga maps/reinabruja/mision01.txt: {e}"))
}

fn enemy<'a>(map: &'a Map, name: &str) -> &'a Entity {
    map.entity_placements
        .iter()
        .map(|p| &p.entity)
        .find(|e| e.is_enemy() && e.identity.name == name)
        .unwrap_or_else(|| panic!("falta el enemigo {name}"))
}

fn treasure<'a>(map: &'a Map, room: u32, label: &str) -> &'a rolegame::map::SpecialTreasure {
    map.special_treasures
        .iter()
        .find(|t| t.room == room && t.label == label)
        .unwrap_or_else(|| panic!("falta el tesoro {label} de la sala {room}"))
}

fn has_door(map: &Map, x: i32, y: i32, dir: u8, secret: bool) -> bool {
    map.doors
        .iter()
        .any(|d| d.x == x && d.y == y && d.dir == dir && d.secret == secret)
}

fn stats(entity: &Entity) -> (u32, u8, u8, u8, u8) {
    (
        entity.fixed_movement,
        entity.combat.attack,
        entity.combat.defense,
        entity.vitality.body,
        entity.vitality.mind,
    )
}

#[test]
fn la_mision_parsea_con_cuatro_heroes() {
    let map = load();
    let heroes = map
        .entity_placements
        .iter()
        .filter(|p| p.entity.entity_type == EntityType::Hero)
        .count();
    assert_eq!(heroes, 4, "la misión debe tener 4 héroes");
    let intro = map.intro.as_deref().unwrap_or("");
    assert!(intro.contains("Sir Ragnar"));
    assert!(intro.contains("Kessandria"));
    assert_eq!(map.width, 28);
    assert_eq!(map.height, 21);
}

#[test]
fn entidades_en_celdas_validas() {
    let map = load();
    for placement in &map.entity_placements {
        let pos = placement.entity.position;
        let tile = map
            .tile_at(pos.x, pos.y)
            .unwrap_or_else(|| panic!("entidad fuera del tablero en {pos:?}"));
        assert!(
            !matches!(tile, Tile::Wall | Tile::Blocked),
            "entidad sobre muro/bloqueo en ({}, {})",
            pos.x,
            pos.y
        );
        assert_eq!(
            map.room_id_at(pos.x, pos.y),
            placement.declared_room,
            "sala declarada incorrecta en ({}, {})",
            pos.x,
            pos.y
        );
    }
}

#[test]
fn muebles_no_tapan_puertas_escaleras_ni_monstruos() {
    let map = load();
    for f in &map.furniture {
        for other in &map.furniture {
            if std::ptr::eq(f, other) {
                continue;
            }
            let overlap = f.x < other.x + other.width as i32
                && other.x < f.x + f.width as i32
                && f.y < other.y + other.height as i32
                && other.y < f.y + f.height as i32;
            assert!(!overlap, "muebles solapados: {} y {}", f.name, other.name);
        }
        for d in &map.doors {
            let (ax, ay) = (d.x, d.y);
            let (bx, by) = Map::edge_neighbor(d.x, d.y, d.dir);
            for (x, y) in [(ax, ay), (bx, by)] {
                assert!(
                    !f.covers(x, y),
                    "el mueble {} tapa la puerta ({}, {})",
                    f.name,
                    x,
                    y
                );
            }
        }
        for y in 0..map.height as i32 {
            for x in 0..map.width as i32 {
                if map.is_stairs(x, y) {
                    assert!(
                        !f.covers(x, y),
                        "el mueble {} tapa la escalera ({x}, {y})",
                        f.name
                    );
                }
            }
        }
        for p in &map.entity_placements {
            if p.entity.entity_type == EntityType::Enemy {
                assert!(
                    !f.covers(p.entity.position.x, p.entity.position.y),
                    "el mueble {} tapa a un monstruo",
                    f.name
                );
            }
        }
    }
}

#[test]
fn cada_sala_tiene_puerta() {
    let map = load();
    let mut rooms = std::collections::BTreeSet::new();
    for row in &map.room_ids {
        for &r in row {
            if r > 0 {
                rooms.insert(r);
            }
        }
    }
    assert!(!rooms.is_empty());
    for room in rooms {
        let conectada = map.doors.iter().any(|d| {
            let (bx, by) = Map::edge_neighbor(d.x, d.y, d.dir);
            map.room_id_at(d.x, d.y) == room || map.room_id_at(bx, by) == room
        });
        assert!(conectada, "la sala {room} no tiene ninguna puerta");
    }
}

// A. El punto A es el tramo verde del corredor (13,13)-(14,13), sin mecánica
// propia; el texto del espía queda en las notas del mapa.
// B. Primer registro de la sala 8: Bastón + Diadema de zafiros (50 oro).
#[test]
fn m01_nota_b() {
    let map = load();
    assert_eq!(
        treasure(&map, 20, "Estante de armas de B")
            .weapon
            .as_deref(),
        Some("Bastón")
    );
    assert_eq!(treasure(&map, 20, "Diadema con zafiros").gold, 50);
    assert_eq!(map.room_id_at(13, 13), 0, "A es corredor, no una sala");
    assert_eq!(map.room_id_at(14, 13), 0);
}

// C. Las dos habitaciones C son iguales y tienen una estatua con palanca.
#[test]
fn m01_nota_c() {
    let map = load();
    let estatuas: Vec<&rolegame::map::Furniture> = map
        .furniture
        .iter()
        .filter(|f| f.name == "Estatua")
        .collect();
    assert_eq!(estatuas.len(), 2, "nota C: una estatua en cada sala C");
    for room in [13, 24] {
        assert!(
            estatuas.iter().any(|f| f.room_id == room),
            "falta la estatua de la sala C {room}"
        );
    }
}

// D. Trono, Chimenea y Puerta; además una casilla bloqueada.
#[test]
fn m01_nota_d() {
    let map = load();
    for name in ["Trono", "Chimenea", "Puerta"] {
        assert!(
            map.furniture
                .iter()
                .any(|f| f.room_id == 17 && f.name == name),
            "nota D: falta el mueble {name} en la sala D"
        );
    }
    assert!(
        matches!(map.tile_at(22, 12), Some(Tile::Blocked)),
        "nota D: falta la casilla bloqueada"
    );
}

// E/F. Las dos puertas azules se modelan como puertas normales.
#[test]
fn m01_notas_e_f() {
    let map = load();
    assert!(has_door(&map, 7, 9, 1, false), "puerta azul de F");
    assert!(has_door(&map, 4, 13, 1, false), "puerta azul de E");
    assert_eq!(
        treasure(&map, 5, "Componentes rituales y notas del ritual").gold,
        40,
        "nota F: componentes rituales por 40 oro"
    );
}

// G. Sarcófago de Kessandria 0/3/3/4/3 con tres Hechizos del Terror.
#[test]
fn m01_nota_g() {
    let map = load();
    let boss = enemy(&map, "Sarcófago de Kessandria");
    assert_eq!(stats(boss), (0, 3, 3, 4, 3));
    assert_eq!(boss.terror_spells.len(), 3);
    let nombres: Vec<&str> = boss.terror_spells.iter().map(|t| t.name.as_str()).collect();
    for esperado in ["Bola en Llamas", "Rayo Mortífero", "Dormir"] {
        assert!(
            nombres.contains(&esperado),
            "falta el hechizo de Terror {esperado}"
        );
    }
    assert_eq!(
        treasure(&map, 12, "Restos del amuleto de Kessandria").gold,
        100
    );
}

#[test]
fn puertas_secretas_y_errante() {
    let map = load();
    let secretas = map.doors.iter().filter(|d| d.secret).count();
    assert_eq!(secretas, 2, "dos marcas secretas junto a A y B");
    assert!(has_door(&map, 12, 13, 1, true), "puerta secreta verde de A");
    assert!(has_door(&map, 17, 13, 1, true), "puerta secreta junto a B");
    assert_eq!(map.wandering, vec!["Goblin".to_string()]);
}

#[test]
fn monstruos_y_escalera_de_inicio() {
    let map = load();
    let goblins = map
        .entity_placements
        .iter()
        .filter(|p| p.entity.is_enemy() && p.entity.identity.race == "Goblin")
        .count();
    let esqueletos = map
        .entity_placements
        .iter()
        .filter(|p| p.entity.is_enemy() && p.entity.identity.race == "Skeleton")
        .count();
    assert_eq!(goblins, 12, "la fortaleza está llena de góblins");
    assert_eq!(esqueletos, 4);

    let stairs = map.stairs();
    assert_eq!(stairs.len(), 4, "escalera 2x2 de INICIO");
    let heroes: Vec<&Entity> = map
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .filter(|e| e.entity_type == EntityType::Hero)
        .collect();
    assert!(
        heroes
            .iter()
            .all(|h| map.is_stairs(h.position.x, h.position.y)),
        "los héroes empiezan en la escalera de INICIO"
    );
}

#[test]
fn notas_documentadas_en_el_mapa() {
    let text = std::fs::read_to_string("maps/reinabruja/mision01.txt")
        .expect("leer maps/reinabruja/mision01.txt");
    for etiqueta in ["NOTAS", "A.", "B.", "C.", "D.", "E/F.", "G."] {
        assert!(
            text.contains(etiqueta),
            "las NOTAS del mapa no documentan {etiqueta}"
        );
    }
    for clave in [
        "Sarcófago de Kessandria",
        "Bola en Llamas",
        "Rayo Mortífero",
        "Restos del amuleto",
        "Errante de esta misión: Goblin",
    ] {
        assert!(text.contains(clave), "falta en las NOTAS: {clave}");
    }
}

// Notas públicas de las salas C, D y G.
#[test]
fn m01_notas_publicas_de_sala() {
    let map = load();
    let rooms: Vec<u32> = map.room_notes.iter().map(|(r, _)| *r).collect();
    assert_eq!(rooms, vec![12, 17, 13, 24], "faltan notas públicas de sala");
    let text = |room: u32| {
        map.room_notes
            .iter()
            .find(|(r, _)| *r == room)
            .map(|(_, t)| t.as_str())
            .unwrap_or_else(|| panic!("falta la nota de la sala {room}"))
    };
    assert!(
        text(12).contains("sarcófago") && text(12).contains("Kessandria"),
        "nota G: falta la descripción del sarcófago"
    );
    assert!(
        text(17).contains("portal") && text(17).contains("punto muerto"),
        "nota D: falta la nota del espía"
    );
    for room in [13, 24] {
        assert!(
            text(room).contains("estatua") && text(room).contains("palanca secreta"),
            "nota C: falta la estatua de la sala {room}"
        );
    }
}
