//! Comprobaciones de las NOTAS A–J del Libro de Misiones de
//! *La Caída del Caballero* (`maps/caida`, Misión Online 003).
//!
//! Cada test carga el mapa y verifica lo que la nota describe: tesoros,
//! objetos, trampas, estadísticas de jefes y reglas especiales. Las notas que
//! el formato no puede representar quedan documentadas en el propio mapa
//! (`maps/caida/mision01.txt`) y no se comprueban aquí.

use rolegame::entity::Entity;
use rolegame::map::{Map, Tile};

fn load() -> Map {
    Map::load("maps/caida/mision01.txt")
        .unwrap_or_else(|e| panic!("no carga maps/caida/mision01.txt: {e}"))
}

fn enemy<'a>(map: &'a Map, name: &str, room: u32) -> &'a Entity {
    map.entity_placements
        .iter()
        .map(|p| &p.entity)
        .find(|e| e.is_enemy() && e.identity.name == name && e.room_id == room)
        .unwrap_or_else(|| panic!("falta el enemigo {name} en la sala {room}"))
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

// 0. Estructura: 28×21 con borde de roca, 4 héroes, entidades sobre suelo,
// puertas que conectan casillas transitables y escalera de entrada.
#[test]
fn m01_estructura() {
    let map = load();
    assert_eq!((map.width, map.height), (28, 21));

    for x in 0..map.width as i32 {
        assert!(
            matches!(map.tile_at(x, 0), Some(Tile::Wall)),
            "borde superior no es roca en x={x}"
        );
        assert!(
            matches!(map.tile_at(x, map.height as i32 - 1), Some(Tile::Wall)),
            "borde inferior no es roca en x={x}"
        );
    }
    for y in 0..map.height as i32 {
        assert!(
            matches!(map.tile_at(0, y), Some(Tile::Wall)),
            "borde izquierdo no es roca en y={y}"
        );
        assert!(
            matches!(map.tile_at(map.width as i32 - 1, y), Some(Tile::Wall)),
            "borde derecho no es roca en y={y}"
        );
    }

    let heroes: Vec<&Entity> = map
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .filter(|e| e.is_hero())
        .collect();
    assert_eq!(heroes.len(), 4, "la misión es para 4 héroes");
    assert!(
        heroes.iter().all(|h| h.room_id == 5),
        "los héroes empiezan en la escalera (sala 1)"
    );

    for placement in &map.entity_placements {
        let pos = placement.entity.position;
        assert!(
            map.is_walkable(pos.x, pos.y),
            "{} en ({},{}) está sobre una casilla no transitable",
            placement.entity.identity.name,
            pos.x,
            pos.y
        );
        assert_eq!(
            map.room_id_at(pos.x, pos.y),
            placement.entity.room_id,
            "{} declara una sala que no coincide con el tile",
            placement.entity.identity.name
        );
    }
    for f in &map.furniture {
        assert!(
            map.is_walkable(f.x, f.y),
            "el mueble {} está sobre una casilla no transitable",
            f.name
        );
        assert_eq!(map.room_id_at(f.x, f.y), f.room_id);
    }

    let stairs = map
        .tiles
        .iter()
        .filter(|t| matches!(t, Tile::Stairs))
        .count();
    assert_eq!(stairs, 4, "escalera 2×2 de entrada");

    assert!(
        map.intro
            .as_deref()
            .is_some_and(|t| t.contains("Skulmar") && t.contains("Mentor")),
        "falta el texto oficial de la misión"
    );

    for door in &map.doors {
        let (nx, ny) = Map::edge_neighbor(door.x, door.y, door.dir);
        assert!(
            map.is_walkable(door.x, door.y) && map.is_walkable(nx, ny),
            "la puerta ({},{}) dir {} no conecta dos casillas transitables",
            door.x,
            door.y,
            door.dir
        );
    }
    assert!(
        map.door_between(5, 11, 6, 11)
            .is_some_and(|i| map.doors[i].secret),
        "nota E: la armería secreta se abre con puerta secreta"
    );
    assert!(
        map.door_between(18, 15, 18, 16)
            .is_some_and(|i| map.doors[i].secret),
        "nota J: puerta secreta de entrada a la sala final"
    );
}

// 1. Nota B: cofre con aguja envenenada (1 PC), 60 oro y Poción de curación
// mayor (hasta 4 PC).
#[test]
fn m01_nota_b() {
    let map = load();
    let chest = furniture(&map, "Cofre", 4);
    let trap = chest.trap.as_ref().expect("trampa del cofre B");
    assert_eq!(trap.name, "Aguja envenenada");
    assert_eq!(trap.damage, 1);

    let loot = treasure(&map, 4, "Cofre B");
    assert_eq!(loot.gold, 60);
    assert_eq!(loot.potion.as_deref(), Some("Poción de curación mayor"));
}

// 2. Nota E: primer héroe encuentra Bastón; el segundo, Ballesta. Sin más
// tesoros en la armería.
#[test]
fn m01_nota_e() {
    let map = load();
    let weapons: Vec<&str> = map
        .special_treasures
        .iter()
        .filter(|t| t.room == 26)
        .filter_map(|t| t.weapon.as_deref())
        .collect();
    assert_eq!(weapons, vec!["Bastón", "Ballesta"]);
    assert_eq!(
        map.special_treasures
            .iter()
            .filter(|t| t.room == 26)
            .count(),
        2,
        "no hay otros tesoros en la armería"
    );
}

// 3. Nota F: llave plateada, dos pociones (hasta 2 PC) y estatua que se vuelve
// una gárgola; la gárgola está inerte hasta registrar la sala.
#[test]
fn m01_nota_f() {
    let map = load();
    let key = treasure(&map, 12, "Llave plateada");
    assert_eq!(key.gold, 0);

    let potions = map
        .special_treasures
        .iter()
        .filter(|t| t.room == 12 && t.potion.as_deref() == Some("Poción de curación"))
        .count();
    assert_eq!(potions, 2, "dos frascos de Poción de curación");

    let gargoyle = enemy(&map, "Gárgola", 12);
    assert_eq!(gargoyle.identity.race, "Gargoyle");
    assert!(gargoyle.dormant, "la estatua empieza inerte");

    let statue = furniture(&map, "Estatua", 12);
    let trap = statue.trap.as_ref().expect("trampa de la estatua");
    assert!(trap.name.to_lowercase().contains("gárgola"));
}

// 4. Nota G: la Abominación herida conserva sus estadísticas pero solo 1 PC.
#[test]
fn m01_nota_g() {
    let map = load();
    let wounded = enemy(&map, "Abominación herida", 8);
    assert_eq!(wounded.identity.race, "Abomination");
    assert_eq!(wounded.vitality.body, 1);
    assert_eq!(wounded.combat.attack, 3);
    assert_eq!(wounded.combat.defense, 3);
}

// 5. Nota H: Guerrero del Terror; 100 oro y pergamino de Valentía.
#[test]
fn m01_nota_h() {
    let map = load();
    let warrior = enemy(&map, "Guerrero del Terror", 7);
    assert_eq!(warrior.identity.race, "TerrorWarrior");
    assert_eq!(stats(warrior), (7, 4, 4, 3, 3));

    assert_eq!(treasure(&map, 7, "Cofre H").gold, 100);
    let scroll = map
        .special_treasures
        .iter()
        .find(|t| t.room == 7 && t.scroll.as_deref() == Some("Valentía"))
        .expect("pergamino de Valentía");
    assert_eq!(scroll.label, "Pergamino de Valentía");
}

// 6. Nota I: tres Espectros del Terror 8/3/3/1/0 en la prisión arcana.
#[test]
fn m01_nota_i() {
    let map = load();
    let specters: Vec<&Entity> = map
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .filter(|e| e.is_enemy() && e.room_id == 16 && e.identity.race == "Specter")
        .collect();
    assert_eq!(specters.len(), 3);
    assert!(
        specters.iter().all(|e| stats(e) == (8, 3, 3, 1, 0)),
        "los Espectros usan 8/3/3/1/0"
    );
}

// 7. Nota J: tres esqueletos guardianes y el Guerrero del Terror final; la
// puerta secreta está documentada en la estructura.
#[test]
fn m01_nota_j() {
    let map = load();
    let skeletons = map
        .entity_placements
        .iter()
        .filter(|p| {
            p.entity.is_enemy() && p.entity.room_id == 20 && p.entity.identity.race == "Skeleton"
        })
        .count();
    assert_eq!(skeletons, 3);
    let warrior = enemy(&map, "Guerrero del Terror", 20);
    assert_eq!(stats(warrior), (7, 4, 4, 3, 3));
}

// 8. Monstruo errante de la misión: 1 Goblin.
#[test]
fn m01_errante() {
    let map = load();
    assert_eq!(map.wandering, vec!["Goblin".to_string()]);
}

// Notas públicas que se leen al revelar las salas D, E, F, H, I y J.
#[test]
fn m01_notas_publicas_de_sala() {
    let map = load();
    let rooms: Vec<u32> = map.room_notes.iter().map(|(r, _)| *r).collect();
    assert_eq!(
        rooms,
        vec![14, 26, 12, 7, 16, 20],
        "faltan notas públicas de sala"
    );
    let text = |room: u32| {
        map.room_notes
            .iter()
            .find(|(r, _)| *r == room)
            .map(|(_, t)| t.as_str())
            .unwrap_or_else(|| panic!("falta la nota de la sala {room}"))
    };
    assert!(text(14).contains("escapado de sus celdas"));
    assert!(text(26).contains("armería de los Guardias"));
    assert!(text(12).contains("oficina del alcaide"));
    assert!(text(7).contains("Guerrero del Terror"));
    assert!(text(16).contains("prisión arcana"));
    assert!(text(20).contains("antiguos guardias"));
}
