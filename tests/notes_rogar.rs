//! Comprobaciones de la misión de entrenamiento *La Cámara de Rógar*
//! (online 01.2) en `maps/rogar/mision01.txt`.
//!
//! Verifica el parseo, los cuatro héroes, las entidades y muebles, que cada
//! sala tenga al menos una puerta, y las NOTAS A–G del Libro de Misiones.
//! Las mecánicas que el formato no puede representar (Mentor como PNJ, veneno
//! de Natchga, mazo aleatorio de artefactos, terror aleatorio, recompensa de
//! 150 oro y restauración final) quedan documentadas en el propio mapa.

use rolegame::entity::Entity;
use rolegame::map::{Map, Tile};

fn load() -> Map {
    Map::load("maps/rogar/mision01.txt")
        .unwrap_or_else(|e| panic!("no carga maps/rogar/mision01.txt: {e}"))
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

fn furniture<'a>(map: &'a Map, name: &str, room: u32) -> &'a rolegame::map::Furniture {
    map.furniture
        .iter()
        .find(|f| f.room_id == room && f.name.eq_ignore_ascii_case(name))
        .unwrap_or_else(|| panic!("falta el mueble {name} de la sala {room}"))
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

fn has_door(map: &Map, x: i32, y: i32, dir: u8) -> bool {
    map.doors
        .iter()
        .any(|d| d.x == x && d.y == y && d.dir == dir)
}

/// Salas tocadas por una puerta (las dos casillas del borde).
fn door_rooms(map: &Map, x: i32, y: i32, dir: u8) -> Vec<u32> {
    let (nx, ny) = if dir == 0 { (x + 1, y) } else { (x, y + 1) };
    let mut rooms = vec![map.room_id_at(x, y), map.room_id_at(nx, ny)];
    rooms.retain(|r| *r != 0);
    rooms
}

#[test]
fn m01_parseo_y_tablero() {
    let map = load();
    assert_eq!((map.width, map.height), (28, 21), "tablero 28x21");
    assert_eq!(map.tiles.len(), 28 * 21);

    // Borde de roca de una casilla.
    for x in 0..28 {
        assert_eq!(map.tiles[x], Tile::Wall, "borde superior ({x},0)");
        assert_eq!(
            map.tiles[20 * 28 + x],
            Tile::Wall,
            "borde inferior ({x},20)"
        );
    }
    for y in 0..21 {
        assert_eq!(map.tiles[y * 28], Tile::Wall, "borde oeste (0,{y})");
        assert_eq!(map.tiles[y * 28 + 27], Tile::Wall, "borde este (27,{y})");
    }

    // Todas las salas 1–8 existen en el tablero.
    for room in [4, 3, 8, 6, 12, 20, 17, 24] {
        assert!(
            map.room_ids.iter().flatten().any(|r| *r == room),
            "no hay casillas de la sala {room}"
        );
    }
}

#[test]
fn m01_cuatro_heroes_en_las_x() {
    let map = load();
    let heroes: Vec<&Entity> = map
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .filter(|e| e.entity_type == rolegame::entity::EntityType::Hero)
        .collect();
    assert_eq!(heroes.len(), 4, "nota A: cuatro héroes en las X");

    let mut positions: Vec<(i32, i32)> = heroes
        .iter()
        .map(|h| (h.position.x, h.position.y))
        .collect();
    positions.sort();
    assert_eq!(positions, vec![(12, 13), (13, 13), (14, 13), (15, 13)]);

    for hero in &heroes {
        assert_eq!(map.room_id_at(hero.position.x, hero.position.y), 12);
        assert!(!matches!(
            map.tile_at(hero.position.x, hero.position.y),
            Some(Tile::Wall | Tile::Blocked)
        ));
    }

    let classes: Vec<&str> = heroes.iter().map(|h| h.identity.class.as_str()).collect();
    for class in ["Barbarian", "Dwarf", "Elfo", "Mage"] {
        assert!(classes.contains(&class), "falta la clase {class}");
    }
}

#[test]
fn m01_entidades_y_muebles_validos() {
    let map = load();

    for p in &map.entity_placements {
        let (x, y) = (p.entity.position.x, p.entity.position.y);
        assert_eq!(
            map.room_id_at(x, y),
            p.declared_room,
            "{} en ({x},{y}) declara sala {}",
            p.entity.identity.name,
            p.declared_room
        );
        assert!(
            !matches!(map.tile_at(x, y), Some(Tile::Wall | Tile::Blocked)),
            "{} está sobre un muro",
            p.entity.identity.name
        );
    }

    for f in &map.furniture {
        for y in f.y..f.y + f.height as i32 {
            for x in f.x..f.x + f.width as i32 {
                assert_eq!(
                    map.room_id_at(x, y),
                    f.room_id,
                    "el mueble {} pisa la casilla ({x},{y}) que no es de la sala {}",
                    f.name,
                    f.room_id
                );
                assert!(
                    !matches!(map.tile_at(x, y), Some(Tile::Wall | Tile::Blocked)),
                    "el mueble {} pisa un muro en ({x},{y})",
                    f.name
                );
            }
        }
    }

    // Los muebles no se solapan entre sí.
    let mut covered = std::collections::HashSet::new();
    for f in &map.furniture {
        for y in f.y..f.y + f.height as i32 {
            for x in f.x..f.x + f.width as i32 {
                assert!(
                    covered.insert((x, y)),
                    "el mueble {} se solapa en ({x},{y})",
                    f.name
                );
            }
        }
    }
}

#[test]
fn m01_puertas_de_cada_sala() {
    let map = load();
    assert_eq!(map.doors.len(), 19, "19 puertas de borde");

    for room in [4, 3, 8, 6, 12, 20, 17, 24] {
        let n = map
            .doors
            .iter()
            .filter(|d| door_rooms(&map, d.x, d.y, d.dir).contains(&room))
            .count();
        assert!(n >= 1, "la sala {room} no tiene ninguna puerta");
    }

    // Puertas concretas del plano (todas las salas quedan conectadas).
    for (x, y, dir, room) in [
        (9, 5, 0, 5),
        (9, 5, 0, 3),
        (5, 7, 0, 4),
        (3, 10, 1, 26),
        (6, 10, 1, 14),
        (10, 1, 1, 3),
        (16, 1, 1, 8),
        (17, 6, 0, 8),
        (17, 6, 0, 6),
        (22, 10, 1, 17),
        (15, 11, 1, 12),
        (16, 12, 0, 12),
        (15, 14, 1, 20),
        (16, 17, 0, 20),
        (17, 12, 0, 16),
        (21, 11, 1, 16),
        (21, 15, 1, 23),
        (22, 14, 1, 17),
        (22, 14, 1, 24),
        (22, 9, 1, 10),
    ] {
        assert!(has_door(&map, x, y, dir), "falta la puerta {x},{y},{dir}");
        assert!(
            door_rooms(&map, x, y, dir).contains(&room),
            "la puerta {x},{y},{dir} no toca la sala {room}"
        );
    }

    // Nota G: una única puerta secreta, en el pasillo junto a la G.
    let secretas: Vec<_> = map.doors.iter().filter(|d| d.secret).collect();
    assert_eq!(secretas.len(), 1, "nota G: una puerta secreta");
    assert!(has_door(&map, 17, 10, 0));
    assert!(secretas[0].secret);
}

#[test]
fn m01_notas_a_d() {
    let map = load();

    // A: las escaleras de vuelta y los cuatro Orcos de la nota B.
    assert_eq!(map.stairs().len(), 4, "nota A: escalera central");
    let orcos: Vec<&Entity> = map
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .filter(|e| {
            e.is_enemy() && e.identity.race == "Orc" && map.is_stairs(e.position.x, e.position.y)
        })
        .collect();
    assert_eq!(orcos.len(), 4, "nota B: cuatro Orcos en la escalera");
    for orco in &orcos {
        assert!(
            map.is_stairs(orco.position.x, orco.position.y),
            "nota B: los Orcos deben estar en la escalera"
        );
    }

    // C: Goblins de Natchga en las dos salas C y en la sala del fondo.
    let natchga = map
        .entity_placements
        .iter()
        .filter(|p| p.entity.is_enemy() && p.entity.identity.name == "Goblin de Natchga")
        .count();
    assert_eq!(natchga, 11, "nota C: Goblins de Natchga");
    for room in [3, 8, 24] {
        assert!(
            map.entity_placements.iter().any(|p| p.entity.is_enemy()
                && p.entity.identity.name == "Goblin de Natchga"
                && p.declared_room == room),
            "nota C: faltan Natchga en la sala {room}"
        );
    }

    // D: tres cofres, cada uno con un artefacto de un solo uso.
    assert_eq!(furniture(&map, "Cofre", 4).name, "Cofre");
    assert_eq!(furniture(&map, "Cofre", 10).name, "Cofre");
    assert_eq!(furniture(&map, "Cofre", 17).name, "Cofre");
    assert_eq!(
        treasure(&map, 4, "Cofre D").artifact.as_deref(),
        Some("retorno")
    );
    assert_eq!(
        treasure(&map, 10, "Cofre D").artifact.as_deref(),
        Some("hechizos")
    );
    assert_eq!(
        treasure(&map, 17, "Cofre D").artifact.as_deref(),
        Some("estrella")
    );
    assert_eq!(map.special_treasures.len(), 3);
}

#[test]
fn m01_notas_e_g_y_ambiente() {
    let map = load();

    // E: Gor-Garak 6/4/5/3/4 con el Amuleto de la Estrella del Terror.
    let gor = enemy(&map, "Gor-Garak");
    assert_eq!(gor.identity.race, "Gargoyle");
    assert_eq!(stats(gor), (6, 4, 5, 3, 4));
    assert!(!gor.dormant, "Gor-Garak no es una estatua");
    assert_eq!(
        gor.terror_spells.len(),
        12,
        "nota E: todos los Hechizos de Terror"
    );
    for spell in ["Miedo", "Dormir", "Tempestad", "Bola en Llamas"] {
        assert!(
            gor.terror_spells.iter().any(|s| s.name == spell),
            "nota E: falta el terror {spell}"
        );
    }
    assert_eq!(map.room_id_at(gor.position.x, gor.position.y), 24);

    // F: la sala de Gor-Garak es la que activa la despedida de Mentor.
    assert!(
        map.entity_placements
            .iter()
            .any(|p| p.declared_room == 24 && p.entity.identity.name == "Gor-Garak")
    );

    // Fosos naranjas del plano (trampas detectables) y escombros.
    let pits: Vec<(i32, i32)> = map
        .tiles
        .iter()
        .enumerate()
        .filter(|(_, t)| matches!(t, Tile::Pit { .. }))
        .map(|(i, _)| ((i % 28) as i32, (i / 28) as i32))
        .collect();
    assert_eq!(pits.len(), 3, "tres losas naranjas = fosos detectables");
    for p in [(1, 15), (17, 12), (26, 19)] {
        assert!(pits.contains(&p), "falta el foso {p:?}");
    }

    // Ambiente: cuatro esqueletos en la cripta y el errante Natchga.
    let skeletons = map
        .entity_placements
        .iter()
        .filter(|p| {
            p.entity.is_enemy() && p.entity.identity.race == "Skeleton" && p.declared_room == 20
        })
        .count();
    assert_eq!(skeletons, 4, "cripta de la sala 6");
    assert_eq!(map.wandering, vec!["Goblin".to_string()]);

    // El mobiliario singular del plano está presente.
    assert_eq!(
        furniture(&map, "Banco del alquimista", 17).name,
        "Banco del alquimista"
    );
    assert_eq!(furniture(&map, "Sarcófago", 24).name, "Sarcófago");
    assert_eq!(furniture(&map, "Trono grande", 17).name, "Trono grande");
    assert_eq!(
        furniture(&map, "Estante de armas", 3).name,
        "Estante de armas"
    );
}

// Nota A: la misión se gana al volver todos los héroes vivos a la escalera.
// Nota F: al entrar en la sala de Gor-Garak se lee el mensaje de despedida.
#[test]
fn m01_salida_y_nota_de_sala_f() {
    let map = load();
    assert_eq!(map.exit, Some((15, 9)), "nota A: salida en la escalera");
    assert!(
        map.is_stairs(15, 9),
        "nota A: la casilla de salida debe ser la escalera"
    );
    assert_eq!(map.room_notes.len(), 1, "solo la nota pública F");
    let (room, text) = &map.room_notes[0];
    assert_eq!(*room, 17, "nota F: sala de Gor-Garak");
    assert!(
        text.contains("Lo has hecho bien") && text.contains("últimos pasos"),
        "nota F: falta el mensaje de Mentor"
    );
}
