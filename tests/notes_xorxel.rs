//! Comprobaciones de la misión online 01, *Los Túneles Abandonados de Xor-Xel*
//! (`maps/xorxel/mision01.txt`).
//!
//! Verifica el parseo, el tablero de 28×21, los cuatro héroes, las entidades,
//! las puertas de las salas A–D, las trampas, los tesoros y las NOTAS A–E del
//! Libro de Misiones. Las notas que el formato no puede representar (oscuridad
//! de 3 casillas, búsqueda de una sola trampa, disparador «pasar la X») se
//! comprueban como texto documentado en el propio mapa.

use rolegame::entity::Entity;
use rolegame::map::{Map, Tile, TrapType};

const PATH: &str = "maps/xorxel/mision01.txt";

fn load() -> Map {
    Map::load(PATH).unwrap_or_else(|e| panic!("no carga {PATH}: {e}"))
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

fn stats(entity: &Entity) -> (u32, u8, u8, u8, u8) {
    (
        entity.fixed_movement,
        entity.combat.attack,
        entity.combat.defense,
        entity.vitality.body,
        entity.vitality.mind,
    )
}

fn count_traps(map: &Map, kind: TrapType) -> usize {
    map.tiles
        .iter()
        .filter(|t| matches!(t, Tile::Trap { kind: k, .. } if *k == kind))
        .count()
}

fn count_pits(map: &Map) -> usize {
    map.tiles
        .iter()
        .filter(|t| matches!(t, Tile::Pit { .. }))
        .count()
}

fn door_between(map: &Map, ax: i32, ay: i32, bx: i32, by: i32) -> bool {
    map.door_between(ax, ay, bx, by).is_some()
}

#[test]
fn tablero_28x21_y_cuatro_heroes() {
    let map = load();
    assert_eq!(map.width, 28, "ancho del tablero");
    assert_eq!(map.height, 21, "alto del tablero");
    // Borde de roca de una casilla en todo el perímetro.
    for x in 0..28 {
        assert!(matches!(map.tile_at(x, 0), Some(Tile::Wall)), "borde norte");
        assert!(matches!(map.tile_at(x, 20), Some(Tile::Wall)), "borde sur");
    }
    for y in 0..21 {
        assert!(matches!(map.tile_at(0, y), Some(Tile::Wall)), "borde oeste");
        assert!(matches!(map.tile_at(27, y), Some(Tile::Wall)), "borde este");
    }

    let heroes: Vec<&Entity> = map
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .filter(|e| e.is_hero())
        .collect();
    assert_eq!(heroes.len(), 4, "deben ser cuatro héroes");
    for hero in &heroes {
        let pos = hero.position;
        assert!(
            map.is_walkable(pos.x, pos.y),
            "héroe sobre casilla no transitable en ({},{})",
            pos.x,
            pos.y
        );
    }
}

#[test]
fn entidades_validas_y_salas() {
    let map = load();
    for placement in &map.entity_placements {
        let e = &placement.entity;
        let pos = e.position;
        assert!(
            map.in_bounds(pos.x, pos.y),
            "{} fuera del tablero",
            e.identity.name
        );
        assert!(
            map.is_walkable(pos.x, pos.y),
            "{} sobre casilla no transitable en ({},{})",
            e.identity.name,
            pos.x,
            pos.y
        );
        assert_eq!(
            map.room_id_at(pos.x, pos.y),
            placement.declared_room,
            "sala declarada de {} en ({},{})",
            e.identity.name,
            pos.x,
            pos.y
        );
    }

    // Recuento oficial de criaturas del plano (16 esqueletos, 8 zombis,
    // Xor-Xel y La Criatura del Inframundo).
    let skeletons = map
        .entity_placements
        .iter()
        .filter(|p| p.entity.is_enemy() && p.entity.identity.race == "Skeleton")
        .count();
    let zombies = map
        .entity_placements
        .iter()
        .filter(|p| p.entity.is_enemy() && p.entity.identity.race == "Zombie")
        .count();
    assert_eq!(skeletons, 16, "esqueletos del plano");
    assert_eq!(zombies, 8, "zombis del plano");

    // Nota C: Xor-Xel es el hechicero esquelético y conoce Invocar Muertos.
    let xorxel = enemy(&map, "Xor-Xel");
    assert_eq!(xorxel.identity.race, "ChaosSorcerer");
    assert!(
        xorxel
            .terror_spells
            .iter()
            .any(|s| s.name == "Invocar Muertos Vivientes"),
        "nota C: Xor-Xel conoce Invocar Muertos Vivientes"
    );

    // Nota E: La Criatura del Inframundo 8/5/5/4/1.
    let criatura = enemy(&map, "La Criatura del Inframundo");
    assert_eq!(criatura.identity.race, "Abomination");
    assert_eq!(stats(criatura), (8, 5, 5, 4, 1), "nota E: estadísticas");
    assert!(
        map.tile_at(16, 19)
            .is_some_and(|t| !matches!(t, Tile::Blocked | Tile::Wall)),
        "nota E: la X (16,19) es un marcador, no un muro"
    );
}

#[test]
fn puertas_de_cada_sala() {
    let map = load();

    // Sala B (1): puerta este al pasillo y puerta sur hacia A.
    assert_eq!(map.room_id_at(2, 11), 13, "sala B");
    assert_eq!(map.room_id_at(5, 14), 13, "sala B");
    assert!(
        door_between(&map, 5, 12, 6, 12),
        "sala B: puerta este (5,12)-(6,12)"
    );
    assert!(
        door_between(&map, 3, 14, 3, 15),
        "sala B: puerta sur (3,14)-(3,15)"
    );

    // Sala A (2): puerta norte desde B y puerta sur al pasillo de entrada.
    assert_eq!(map.room_id_at(2, 15), 21, "sala A");
    assert_eq!(map.room_id_at(5, 18), 21, "sala A");
    assert!(door_between(&map, 3, 14, 3, 15), "sala A: puerta norte");
    assert!(
        door_between(&map, 3, 18, 3, 19),
        "sala A: puerta sur de la entrada"
    );

    // Sala C (3): puerta norte desde el pasillo y puerta oeste desde D.
    assert_eq!(map.room_id_at(22, 15), 24, "sala C");
    assert_eq!(map.room_id_at(25, 18), 24, "sala C");
    assert!(door_between(&map, 24, 14, 24, 15), "sala C: puerta norte");
    assert!(
        door_between(&map, 21, 16, 22, 16),
        "sala C: puerta oeste (desde D)"
    );

    // Sala D (4): única puerta, desde C.
    assert_eq!(map.room_id_at(16, 16), 20, "sala D");
    assert_eq!(map.room_id_at(21, 17), 23, "sala D");
    assert!(door_between(&map, 21, 16, 22, 16), "sala D: puerta este");

    // Todas las puertas declaradas deben caer en el tablero y sobre suelo.
    for d in &map.doors {
        assert!(d.x >= 0 && d.y >= 0 && d.x < 28 && d.y < 21, "puerta fuera");
        let (nx, ny) = Map::edge_neighbor(d.x, d.y, d.dir);
        assert!(
            map.in_bounds(nx, ny),
            "puerta sin vecino en ({},{})",
            d.x,
            d.y
        );
    }
    assert_eq!(map.doors.len(), 14, "puertas de borde del plano");
}

#[test]
fn notas_tesoros_trampas_y_errante() {
    let map = load();

    // Notas C y D: 50 y 250 monedas en sus cofres.
    assert_eq!(treasure(&map, 24, "Cofre de Xor-Xel").gold, 50);
    assert_eq!(treasure(&map, 20, "Cofre de la antecámara").gold, 250);
    assert_eq!(map.special_treasures.len(), 2, "solo los dos cofres");

    // Trampas del plano: 10 lanzas y 10 fosos ocultos.
    assert_eq!(count_traps(&map, TrapType::Spear), 10, "trampas de lanza");
    assert_eq!(count_pits(&map), 10, "fosos ocultos");
    // Muestras concretas (coordenadas del mapa 28×21).
    assert!(matches!(
        map.tile_at(9, 5),
        Some(Tile::Trap {
            kind: TrapType::Spear,
            ..
        })
    ));
    assert!(matches!(map.tile_at(15, 15), Some(Tile::Pit { .. })));
    assert!(matches!(map.tile_at(11, 5), Some(Tile::Pit { .. })));

    // Escalera de SALIDA.
    assert!(
        map.stairs().contains(&(6, 19)),
        "falta la escalera de salida en (6,19)"
    );

    // Monstruo errante oficial: 2 Esqueletos (el motor declara la raza).
    assert_eq!(map.wandering, vec!["Esqueleto".to_string()]);

    // NOTAS documentadas en el propio mapa: oscuridad, trampas, letras A–E.
    let text = std::fs::read_to_string(PATH).expect("leer el mapa");
    let lower = text.to_lowercase();
    for needle in [
        "3 cuadros",
        "solo una",
        "invocar muertos vivientes",
        "50 monedas",
        "250 monedas",
        "criatura del inframundo",
        "pasa la x",
        "2 esqueletos",
    ] {
        assert!(lower.contains(needle), "falta la nota oficial: {needle}");
    }
}

#[test]
fn muebles_sin_tapar_pasos() {
    let map = load();

    // Muebles principales del plano.
    let has = |name: &str, room: u32| {
        map.furniture
            .iter()
            .any(|f| f.name == name && f.room_id == room)
    };
    assert!(has("Banco del alquimista", 21), "nota A: mesa de trabajo");
    assert!(has("Sarcófago", 13), "sarcófago de la antesala central");
    assert!(has("Trono grande", 24), "nota C: trono/lectern");
    assert!(has("Cofre", 24), "nota C: cofre de 50");
    assert!(has("Cofre", 20), "nota D: cofre de 250");

    // Ningún mueble puede ocupar la escalera ni las dos casillas de una puerta.
    let stairs = map.stairs();
    for f in &map.furniture {
        for y in f.y..f.y + f.height as i32 {
            for x in f.x..f.x + f.width as i32 {
                assert!(
                    !stairs.contains(&(x, y)),
                    "el mueble {} tapa la escalera en ({x},{y})",
                    f.name
                );
                for d in &map.doors {
                    let (nx, ny) = Map::edge_neighbor(d.x, d.y, d.dir);
                    assert!(
                        !((x == d.x && y == d.y) || (x == nx && y == ny)),
                        "el mueble {} tapa la puerta ({},{})",
                        f.name,
                        d.x,
                        d.y
                    );
                }
            }
        }
    }
}

// SALIDA: la escalera del borde sur, y las notas públicas de las salas A y B.
#[test]
fn salida_y_notas_de_sala() {
    let map = load();
    assert_eq!(map.exit, Some((6, 19)), "SALIDA: escalera sur");
    assert!(
        map.is_stairs(6, 19),
        "la salida debe coincidir con la escalera de SALIDA"
    );

    assert_eq!(map.room_notes.len(), 2, "notas públicas A y B");
    let note = |room: u32| {
        map.room_notes
            .iter()
            .find(|(r, _)| *r == room)
            .map(|(_, text)| text.as_str())
            .unwrap_or_else(|| panic!("falta la nota de la sala {room}"))
    };
    assert!(
        note(21).contains("antorcha") && note(21).contains("mesa"),
        "nota A: falta la descripción de la cámara de trabajo"
    );
    assert!(
        note(13).contains("orcos y goblins") && note(13).contains("carne de seres vivos"),
        "nota B: falta el aviso de los no muertos"
    );
}
