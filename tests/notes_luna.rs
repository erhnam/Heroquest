//! Comprobaciones de las NOTAS A, B, C… del Libro de Misiones de
//! *La Luna del Terror* (`maps/luna`).
//!
//! Cada test carga el mapa y verifica lo que la nota describe: tesoros,
//! objetos, trampas, estadísticas de jefes y reglas especiales. Las notas que
//! el formato no puede representar quedan documentadas en los propios mapas
//! (`maps/luna/misionNN.txt`) y no se comprueban aquí.

use rolegame::entity::Entity;
use rolegame::map::{Map, Tile, TrapType};

fn load(n: u32) -> Map {
    let path = format!("maps/luna/mision{n:02}.txt");
    Map::load(&path).unwrap_or_else(|e| panic!("no carga {path}: {e}"))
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
fn luna_maps_parse() {
    for n in 1..=10 {
        let path = format!("maps/luna/mision{n:02}.txt");
        if !std::path::Path::new(&path).exists() {
            continue;
        }
        let map = load(n);
        assert_eq!((map.width, map.height), (28, 21), "{path}: tablero 28x21");
        assert_eq!(map.hero_spawns.len(), 4, "{path}: cuatro héroes");
        assert!(!map.doors.is_empty(), "{path}: sin puertas");
        assert!(map.intro.as_deref().is_some_and(|s| !s.trim().is_empty()));
    }
}

// 1. Los Antiguos Canales Subterráneos: A Hacha de Batalla entre escombros;
// B cofre con poción imprevisible y Pergamino de Ráfaga; C estatua que
// despierta como Gárgola; D 500 oro, Bombas de Humo y Brazaletes; E salida.
#[test]
fn m01_notas() {
    let map = load(1);
    assert_eq!(map.width, 28, "tablero canónico");
    assert_eq!(map.hero_spawns.len(), 4);
    assert!(map.intro.as_deref().is_some_and(|s| !s.trim().is_empty()));

    assert_eq!(
        treasure(&map, 7, "Hacha de Batalla dorada")
            .weapon
            .as_deref(),
        Some("Hacha de Batalla")
    );
    assert_eq!(
        treasure(&map, 2, "Pergamino de Hechizo de Ráfaga")
            .scroll
            .as_deref(),
        Some("Ráfaga")
    );
    let gargoyle = enemy(&map, "Gárgola de la estatua");
    assert_eq!(gargoyle.identity.race, "Gargoyle");
    assert_eq!(stats(gargoyle), (6, 4, 5, 3, 4));
    assert_eq!(treasure(&map, 6, "Cofre del canal").gold, 500);
    assert_eq!(
        treasure(&map, 6, "Brazaletes finos").armor.as_deref(),
        Some("bracers")
    );
    assert!(map.stairs().len() >= 4, "nota E: escalera de salida");
    assert!(
        map.doors.iter().any(|d| d.secret),
        "puerta secreta de la nota B"
    );
    assert!(count_traps(&map, TrapType::Spear) >= 1);
    assert_eq!(map.wandering, vec!["Abominación".to_string()]);
}
