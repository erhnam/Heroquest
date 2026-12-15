//! Comprobaciones de las NOTAS A, B, C… del Libro de Misiones de
//! *La Luna del Terror* (`maps/luna`).
//!
//! Cada test carga el mapa y verifica lo que la nota describe: tesoros,
//! objetos, trampas, estadísticas de jefes y reglas especiales. Las notas que
//! el formato no puede representar quedan documentadas en los propios mapas
//! (`maps/luna/misionNN.txt`) y no se comprueban aquí.

use rolegame::entity::{Entity, EntityType};
use rolegame::map::{Map, Tile, TrapType, validate_map};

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

fn assert_exit(map: &Map, x: i32, y: i32) {
    assert_eq!(map.exit, Some((x, y)), "salida esperada en ({x},{y})");
    assert!(
        map.is_walkable(x, y),
        "la casilla de salida ({x},{y}) no es transitable"
    );
}

fn assert_tunnel(map: &Map, ax: i32, ay: i32, bx: i32, by: i32) {
    assert!(
        map.tunnels
            .iter()
            .any(|t| t.ax == ax && t.ay == ay && t.bx == bx && t.by == by),
        "falta el túnel ({ax},{ay}) <-> ({bx},{by})"
    );
    assert!(map.is_walkable(ax, ay), "origen del túnel no transitable");
    assert!(map.is_walkable(bx, by), "destino del túnel no transitable");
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
        let errors = validate_map(&map);
        assert!(errors.is_empty(), "{path}: {errors:?}");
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
        treasure(&map, 23, "Hacha de Batalla dorada")
            .weapon
            .as_deref(),
        Some("Hacha de Batalla")
    );
    assert_eq!(
        treasure(&map, 8, "Pergamino de Hechizo de Ráfaga")
            .scroll
            .as_deref(),
        Some("Ráfaga")
    );
    let gargoyle = enemy(&map, "Gárgola de la estatua");
    assert_eq!(gargoyle.identity.race, "Gargoyle");
    assert_eq!(stats(gargoyle), (6, 4, 5, 3, 4));
    assert_eq!(treasure(&map, 12, "Cofre del canal").gold, 500);
    assert_eq!(
        treasure(&map, 12, "Brazaletes finos").armor.as_deref(),
        Some("bracers")
    );
    assert!(map.stairs().len() >= 4, "nota E: escalera de salida");
    assert!(
        map.doors.iter().any(|d| d.secret),
        "puerta secreta de la nota B"
    );
    assert!(count_traps(&map, TrapType::Spear) >= 1);
    assert_eq!(map.wandering, vec!["Abominación".to_string()]);
    assert_exit(&map, 23, 16);
    assert!(map.trapdoors.is_empty(), "no hay Trampillas enlazadas");
    assert!(map.tunnels.is_empty(), "no hay túneles de hielo");
    assert!(map.room_notes.is_empty(), "todas las letras son privadas");
}

// 2. La Guardia de los Contrabandistas: A inicio con disfraces; B Guerrero
// Élfico y alijo; C Goblin y bloque movedizo; D Guardia Mágico; E cofre con
// llave; F Escondite; G Mercado Negro; H salida.
#[test]
fn m02_notas() {
    let map = load(2);
    assert_eq!(treasure(&map, 1, "Cofre del contrabandista").gold, 200);
    assert_eq!(treasure(&map, 5, "Alijo del Guerrero Élfico").gold, 100);
    assert_eq!(
        treasure(&map, 5, "Yelmo del alijo").armor.as_deref(),
        Some("helmet")
    );
    assert_eq!(enemy(&map, "Guerrero Élfico").identity.race, "ElfWarrior");
    assert_eq!(enemy(&map, "Guardia Mágico").identity.race, "MagicGuard");
    assert_eq!(count_traps(&map, TrapType::FallingBlock), 1, "nota C");
    assert_eq!(map.stairs().len(), 4, "nota H");
    assert_eq!(map.wandering, vec!["Ladrón".to_string()]);
    assert_exit(&map, 15, 17);
    assert!(map.trapdoors.is_empty(), "no hay Trampillas enlazadas");
    assert!(map.tunnels.is_empty(), "no hay túneles de hielo");
    assert!(map.room_notes.is_empty(), "todas las letras son privadas");
}

// 3. Terror bajo la Lluvia: A inicio en la escalera; B casa del amigo;
// C alijo de 200, Espada Larga, Ballesta y dos pociones; D disfraz.
#[test]
fn m03_notas() {
    let map = load(3);
    assert_eq!(treasure(&map, 12, "Alijo del ciudadano").gold, 200);
    assert_eq!(
        treasure(&map, 12, "Espada Larga pulida").weapon.as_deref(),
        Some("Espada Larga")
    );
    assert_eq!(
        treasure(&map, 12, "Ballesta del alijo").weapon.as_deref(),
        Some("Ballesta")
    );
    let potions = map
        .special_treasures
        .iter()
        .filter(|t| t.room == 12 && t.potion.as_deref() == Some("Poción curativa"))
        .count();
    assert_eq!(potions, 2, "nota C: dos pociones");
    assert!(count_pits(&map) >= 1, "pozos ocultos del plano");
    assert!(count_traps(&map, TrapType::Spear) >= 1);
    assert!(map.doors.iter().any(|d| d.secret));
    assert_eq!(map.stairs().len(), 4, "nota A");
    assert_eq!(map.wandering, vec!["Espectro".to_string()]);
    assert!(
        map.exit.is_none(),
        "la puerta correcta es aleatoria: no hay [EXIT] fijo"
    );
    assert!(map.trapdoors.is_empty());
    assert!(map.tunnels.is_empty());
    assert!(map.room_notes.is_empty());
}

// 4. Ten amigos hasta en la Cárcel: A CELDA; B palanca secreta; C manto con
// insignia; E 800 oro, pociones, Agua Bendita y Brazaletes; F amuleto.
#[test]
fn m04_notas() {
    let map = load(4);
    assert_eq!(treasure(&map, 12, "Despensa del carcelero").gold, 800);
    assert_eq!(
        treasure(&map, 12, "Brazaletes de la despensa")
            .armor
            .as_deref(),
        Some("bracers")
    );
    assert_eq!(treasure(&map, 26, "Manto viejo con insignia").gold, 0);
    assert_eq!(treasure(&map, 3, "Amuleto en forma de estrella").gold, 0);
    assert_eq!(furniture(&map, "Estante", 26).name, "Estante");
    assert!(
        map.doors.iter().filter(|d| d.secret).count() >= 2,
        "nota B: palanca y puertas secretas"
    );
    assert_eq!(map.wandering, vec!["Guardia Mágico".to_string()]);
    assert_exit(&map, 26, 9);
    assert!(map.trapdoors.is_empty(), "no hay Trampillas enlazadas");
    assert!(map.tunnels.is_empty(), "no hay túneles de hielo");
    assert!(map.room_notes.is_empty());
}

// 5. Caos en las Calles: A bloque de piedra; B prueba élfica; C mercader;
// D cofre con cerradura de estrella; F dos pociones; G dardo y 400 oro.
#[test]
fn m05_notas() {
    let map = load(5);
    assert_eq!(count_traps(&map, TrapType::FallingBlock), 1, "nota A");
    assert_eq!(
        treasure(&map, 12, "Cofre de la cerradura de estrella").gold,
        700
    );
    let trap = furniture(&map, "Cofre", 20)
        .trap
        .as_ref()
        .expect("nota G: dardo envenenado");
    assert_eq!(trap.name, "Dardo envenenado");
    assert_eq!(trap.damage, 3);
    assert_eq!(treasure(&map, 20, "Cofre del dardo").gold, 400);
    assert_eq!(
        furniture(&map, "Banco del alquimista", 10).name,
        "Banco del alquimista"
    );
    assert_eq!(map.wandering, vec!["Guardia Mágico".to_string()]);
    assert!(
        map.room_notes
            .iter()
            .any(|(room, text)| *room == 12 && text.contains("puesto de venta")),
        "nota C: texto público de la sala C"
    );
    assert!(map.exit.is_none(), "la misión no termina al salir");
    assert!(map.trapdoors.is_empty());
    assert!(map.tunnels.is_empty());
}

// 6. Los Túneles de la Cuadrilla Secreta: A sectarios; B cofre con flecha y
// Pergamino de Ráfaga; C estatua y salida secreta; D Manto de las Sombras;
// E 500 oro y A Través de la Roca; F dos pociones; G seis esqueletos.
#[test]
fn m06_notas() {
    let map = load(6);
    let trap = furniture(&map, "Cofre", 8)
        .trap
        .as_ref()
        .expect("nota B: flecha");
    assert_eq!(trap.name, "Flecha");
    assert_eq!(trap.damage, 3);
    assert_eq!(treasure(&map, 8, "Cofre de la flecha").gold, 500);
    assert_eq!(
        treasure(&map, 8, "Pergamino de Hechizo de Ráfaga")
            .scroll
            .as_deref(),
        Some("Ráfaga")
    );
    assert_eq!(
        treasure(&map, 13, "Pergamino de Hechizo A Través de la Roca")
            .scroll
            .as_deref(),
        Some("A Través de la Roca")
    );
    assert_eq!(treasure(&map, 4, "Manto de las Sombras").gold, 0);
    let skeletons = map
        .entity_placements
        .iter()
        .filter(|p| {
            p.entity.is_enemy() && p.entity.identity.race == "Skeleton" && p.entity.position.y > 10
        })
        .count();
    assert_eq!(skeletons, 6, "nota G");
    assert!(map.doors.iter().any(|d| d.secret), "nota C");
    assert_eq!(map.wandering, vec!["Espectro".to_string()]);
    assert_exit(&map, 19, 9);
    assert_eq!(map.trapdoors.len(), 1, "nota C: una pareja de Trampillas");
    let trapdoor = &map.trapdoors[0];
    assert_eq!((trapdoor.ax, trapdoor.ay), (7, 10));
    assert_eq!((trapdoor.bx, trapdoor.by), (18, 2));
    assert!(map.is_walkable(trapdoor.ax, trapdoor.ay));
    assert!(map.is_walkable(trapdoor.bx, trapdoor.by));
    assert!(map.tunnels.is_empty(), "la Trampilla daña: no es [TUNNEL]");
    assert!(map.room_notes.is_empty());
}

// 7. El Templo Élfico de la Luna: A/E Amuletos; B altar; C Escamas de
// Eletthom con trampa; F grieta; G Biblioteca; H Cenizas de Fénix.
#[test]
fn m07_notas() {
    let map = load(7);
    let trap = furniture(&map, "Cofre", 4)
        .trap
        .as_ref()
        .expect("nota C: Escamas de Eletthom");
    assert_eq!(trap.name, "Escamas de Eletthom");
    assert_eq!(trap.damage, 2);
    let amulets = map
        .special_treasures
        .iter()
        .filter(|t| t.label.contains("Amuleto Lunar"))
        .count();
    assert!(amulets >= 4, "faltan Amuletos Lunares");
    assert_eq!(treasure(&map, 20, "Cenizas de Fénix").gold, 0);
    assert_eq!(map.wandering, vec!["Asesina".to_string()]);
    assert_exit(&map, 10, 10);
    assert_eq!(map.tunnels.len(), 1, "nota G/H: Portal Espejo");
    assert_tunnel(&map, 16, 10, 14, 16);
    assert!(map.trapdoors.is_empty(), "los Portales no dañan");
    assert!(map.room_notes.is_empty());
}

// 8. Voces del Otro Lado: A Forastero; B soldado Leal; C Escudo del Alba;
// D grieta con tres Espectros; E Zerse; F puerta rota.
#[test]
fn m08_notas() {
    let map = load(8);
    assert_eq!(
        treasure(&map, 10, "Escudo del Alba").armor.as_deref(),
        Some("shield")
    );
    let forastero = map
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .find(|e| e.name() == "Forastero encapuchado")
        .expect("falta el PNJ Forastero encapuchado");
    assert_eq!(forastero.entity_type, EntityType::Npc);
    assert!(!forastero.is_enemy());
    let zerse = map
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .find(|e| e.name() == "Mercader Zerse")
        .expect("falta el PNJ Mercader Zerse");
    assert_eq!(zerse.entity_type, EntityType::Npc);
    let soldado = map
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .find(|e| e.name() == "Soldado Leal de Elethorn")
        .expect("falta el Soldado Leal de Elethorn");
    assert_eq!(
        soldado.entity_type,
        EntityType::Ally,
        "el Soldado Leal es un mercenario aliado, no un enemigo"
    );
    assert_eq!(stats(soldado), (6, 4, 3, 3, 2));
    let specters = map
        .entity_placements
        .iter()
        .filter(|p| {
            p.entity.is_enemy() && p.entity.identity.name == "Espectro" && p.entity.position.x <= 11
        })
        .count();
    assert!(specters >= 3, "nota D: grieta con tres Espectros");
    assert!(count_pits(&map) >= 1, "grieta del Reino del Reflejo");
    assert_eq!(map.stairs().len(), 4);
    assert_eq!(map.wandering, vec!["Guerrero del Terror".to_string()]);
    assert_exit(&map, 26, 18);
    assert!(map.trapdoors.is_empty());
    assert!(map.tunnels.is_empty());
    assert!(map.room_notes.is_empty());
}

// 9. El Palacio Real os espera: A Asesina en el cofre; B Sir Ragnar
// 5/5/5/4/4; C Banco del Alquimista y Moneda Lunar; D estatua Gárgola;
// E Amuleto Lunar.
#[test]
fn m09_notas() {
    let map = load(9);
    let ragnar = enemy(&map, "Sir Ragnar");
    assert_eq!(ragnar.identity.race, "SirRagnar");
    assert_eq!(stats(ragnar), (5, 5, 5, 4, 4));
    assert_eq!(treasure(&map, 21, "Cofre de la Asesina").gold, 250);
    let dagas = map
        .special_treasures
        .iter()
        .filter(|t| t.room == 21 && t.weapon.as_deref() == Some("Daga"))
        .count();
    assert_eq!(dagas, 2, "nota A: dos Dagas");
    assert_eq!(
        furniture(&map, "Banco del alquimista", 17).name,
        "Banco del alquimista"
    );
    assert_eq!(treasure(&map, 17, "Moneda Lunar").gold, 0);
    assert_eq!(treasure(&map, 6, "Amuleto Lunar del Palacio").gold, 0);
    assert_eq!(map.wandering, vec!["Asesina".to_string()]);
    assert_exit(&map, 17, 12);
    assert_eq!(map.tunnels.len(), 1, "los Portales Espejo son enlaces");
    assert_tunnel(&map, 10, 12, 17, 12);
    assert!(map.trapdoors.is_empty());
    assert!(map.room_notes.is_empty());
}

// 10. Bajo La Luna del Terror: A Mentor; B pociones; C Reina en la Prisión
// Arcana; D 1989 oro; Magrian 9/6/4/5/5 con Hechizos de Terror.
#[test]
fn m10_notas() {
    let map = load(10);
    let proyeccion = map
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .find(|e| e.name() == "Proyección de Mentor")
        .expect("falta la proyección de Mentor");
    assert_eq!(proyeccion.entity_type, EntityType::Npc);
    let reina = map
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .find(|e| e.name() == "Reina Terrellia")
        .expect("falta la Reina Terrellia");
    assert_eq!(reina.entity_type, EntityType::Npc);
    assert_eq!(treasure(&map, 23, "Tesoro del Palacio").gold, 1989);
    let potions = map
        .special_treasures
        .iter()
        .filter(|t| t.room == 23 && t.potion.as_deref() == Some("Poción curativa"))
        .count();
    assert_eq!(potions, 3, "nota D: tres pociones");
    assert_eq!(furniture(&map, "Prisión arcana", 20).name, "Prisión arcana");
    let magrian = enemy(&map, "Magrian");
    assert_eq!(magrian.identity.race, "TerrorApparition");
    assert_eq!(stats(magrian), (9, 6, 4, 5, 5));
    assert!(magrian.terror_spells.iter().any(|s| s.name == "Miedo"));
    assert!(!magrian.terror_spells.is_empty());
    assert!(map.stairs().is_empty(), "sin escalera: se sale al vencer");
    assert_eq!(map.wandering, vec!["Espectro".to_string()]);
    assert!(
        map.exit.is_none(),
        "el objetivo es derrotar a Magrian, no escapar"
    );
    assert!(map.trapdoors.is_empty());
    assert!(map.tunnels.is_empty());
    assert!(map.room_notes.is_empty());
}

/// Resumen transversal de las secciones de enlace de la expansión.
#[test]
fn salidas_trampillas_tuneles_y_notas() {
    let exits = [
        (1, 23, 16),
        (2, 15, 17),
        (4, 26, 9),
        (6, 19, 9),
        (7, 10, 10),
        (8, 26, 18),
        (9, 17, 12),
    ];
    for (n, x, y) in exits {
        assert_exit(&load(n), x, y);
    }
    for n in [3, 5, 10] {
        assert!(load(n).exit.is_none(), "m{n:02}: no debe tener [EXIT]");
    }

    let m6 = load(6);
    assert_eq!(m6.trapdoors.len(), 1);
    for n in [1, 2, 3, 4, 5, 7, 8, 9, 10] {
        assert!(
            load(n).trapdoors.is_empty(),
            "m{n:02}: no hay Trampillas enlazadas"
        );
    }

    let m7 = load(7);
    let m9 = load(9);
    assert_eq!(m7.tunnels.len(), 1);
    assert_eq!(m9.tunnels.len(), 1);
    for n in [1, 2, 3, 4, 5, 6, 8, 10] {
        assert!(load(n).tunnels.is_empty(), "m{n:02}: no hay [TUNNEL]");
    }

    let m5 = load(5);
    assert_eq!(m5.room_notes.len(), 1);
    assert_eq!(m5.room_notes[0].0, 12);
    for n in [1, 2, 3, 4, 6, 7, 8, 9, 10] {
        assert!(
            load(n).room_notes.is_empty(),
            "m{n:02}: las notas son privadas"
        );
    }
}
