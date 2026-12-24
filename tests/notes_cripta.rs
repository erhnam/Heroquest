//! Comprobaciones de las NOTAS del Libro de Misiones de
//! *La Cripta de la Oscuridad Perpetua* (`maps/cripta`).
//!
//! Cada test carga el mapa y verifica lo que la nota describe: tesoros,
//! objetos, trampas, estadísticas de jefes y reglas especiales. Las notas que
//! el formato no puede representar quedan documentadas en los propios mapas
//! (`maps/cripta/misionNN.txt`) y no se comprueban aquí.

use rolegame::entity::Entity;
use rolegame::map::{Map, SpecialTreasure, Tile, TrapType};

fn load(n: u32) -> Map {
    let path = format!("maps/cripta/mision{n:02}.txt");
    Map::load(&path).unwrap_or_else(|e| panic!("no carga {path}: {e}"))
}

fn heroes(map: &Map) -> usize {
    map.entity_placements
        .iter()
        .filter(|p| p.entity.is_hero())
        .count()
}

fn enemy<'a>(map: &'a Map, name: &str) -> &'a Entity {
    map.entity_placements
        .iter()
        .map(|p| &p.entity)
        .find(|e| e.is_enemy() && e.identity.name == name)
        .unwrap_or_else(|| panic!("falta el enemigo {name}"))
}

fn treasure<'a>(map: &'a Map, room: u32, label: &str) -> &'a SpecialTreasure {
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

fn terror(entity: &Entity) -> Vec<&str> {
    entity
        .terror_spells
        .iter()
        .map(|s| s.name.as_str())
        .collect()
}

#[test]
fn parsea_todas_las_misiones() {
    for n in 1..=10 {
        let map = load(n);
        assert_eq!(map.width, 28, "mision{n:02}: ancho");
        assert_eq!(map.height, 21, "mision{n:02}: alto");
        assert_eq!(heroes(&map), 4, "mision{n:02}: cuatro héroes");
        assert!(map.intro.is_some(), "mision{n:02}: falta [MISSION]");
    }
}

// 1. La Taberna 'La Rata y la Vela': A mesa/escondite con escalera; B puerta
// secreta y Anillo de Retorno; C daga mágica de la herrera; D cofre con dardo
// venenoso (2 PC) y dos pociones de velocidad.
#[test]
fn m01_notas() {
    let map = load(1);
    assert_eq!(map.stairs().len(), 4, "nota A: escalera del escondite");
    assert_eq!(
        map.doors.iter().filter(|d| d.secret).count(),
        1,
        "nota B: puerta secreta del tabernero"
    );
    assert_eq!(
        treasure(&map, 7, "Anillo del Retorno").artifact.as_deref(),
        Some("retorno"),
        "nota B: Anillo de Retorno"
    );
    assert_eq!(
        treasure(&map, 17, "Herrería en ruinas").weapon.as_deref(),
        Some("Daga Mágica Arrojadiza"),
        "nota C: daga mágica arrojadiza"
    );
    let trap = furniture(&map, "Cofre", 24)
        .trap
        .as_ref()
        .expect("nota D: dardo envenenado");
    assert_eq!(trap.name, "Dardo envenenado");
    assert_eq!(trap.damage, 2);
    let pociones = map
        .special_treasures
        .iter()
        .filter(|t| t.room == 24 && t.potion.as_deref() == Some("Poción de velocidad"))
        .count();
    assert_eq!(pociones, 2, "nota D: dos pociones de velocidad");
    assert_eq!(map.wandering, vec!["Orco".to_string()]);
}

// 2. La Fuga: A escalera del escondite; B ratón en el armario; C estante de
// armas vacío; D dos pociones curativas; E anillo con Fuego de la Ira;
// X cárcel con Vander y una ballesta.
#[test]
fn m02_notas() {
    let map = load(2);
    assert_eq!(map.stairs().len(), 4, "nota A: escalera de salida");
    assert_eq!(furniture(&map, "Armario", 9).name, "Armario");
    assert_eq!(furniture(&map, "Armero", 12).name, "Armero");
    let pociones = map
        .special_treasures
        .iter()
        .filter(|t| t.room == 13 && t.potion.as_deref() == Some("Poción curativa"))
        .count();
    assert_eq!(pociones, 2, "nota D: dos pociones curativas");
    assert_eq!(
        treasure(&map, 20, "Chimenea E").scroll.as_deref(),
        Some("Fuego de la Ira"),
        "nota E: anillo de Fuego de la Ira"
    );
    assert_eq!(
        treasure(&map, 13, "Celda de Vander").weapon.as_deref(),
        Some("Ballesta"),
        "nota X: ballesta de la cárcel"
    );
    let vander = map
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .find(|e| e.name() == "Vander")
        .expect("falta Vander en la celda");
    assert!(
        vander.is_ally(),
        "Vander es un aliado rescatable, no un enemigo"
    );
    assert_eq!(vander.identity.race, "ChaosSorcerer");
    assert_eq!(
        stats(vander),
        (1, 0, 2, 2, 0),
        "Vander: 2 defensa, 2 cuerpo, sin ataque"
    );
    assert_eq!(map.wandering, vec!["Orco".to_string()]);
    assert_eq!(
        map.exit,
        Some((9, 17)),
        "nota A: salida en la escalera del escondite"
    );
    assert!(map.is_stairs(9, 17), "la salida debe ser la escalera");
}

// 3. El Pantano de las Penas: A trampas de enredadera (aproximadas con
// lanzas); B puerta secreta ya descubierta y zombis; C bruja del pantano
// 4/2/3/2/3 con seis Hechizos de Terror; D poción de defensa en la estantería.
#[test]
fn m03_notas() {
    let map = load(3);
    assert!(
        count_traps(&map, TrapType::Spear) >= 4,
        "nota A: faltan trampas de enredadera"
    );
    let zombies = map
        .entity_placements
        .iter()
        .filter(|p| p.entity.is_enemy() && p.entity.identity.race == "Zombie")
        .count();
    assert!(zombies >= 3, "nota B: faltan zombis del pasaje");
    assert!(
        map.door_between(12, 7, 12, 8)
            .is_some_and(|i| !map.doors[i].secret),
        "nota B: la puerta secreta ya está descubierta y se modela como normal"
    );
    assert!(
        !map.doors.iter().any(|d| d.secret),
        "nota B: no debe quedar ninguna puerta secreta oculta"
    );

    let bruja = enemy(&map, "Bruja del pantano");
    assert_eq!(bruja.identity.race, "ChaosSorcerer");
    assert_eq!(stats(bruja), (4, 2, 3, 2, 3), "nota C: estadísticas");
    let spells = terror(bruja);
    for spell in [
        "Rayo Mortífero",
        "Dominación",
        "Dormir",
        "Tempestad",
        "Oxidación",
        "Huída Fugaz",
    ] {
        assert!(spells.contains(&spell), "nota C: falta {spell}");
    }

    assert_eq!(
        treasure(&map, 12, "Estante D").potion.as_deref(),
        Some("Poción de defensa"),
        "nota D: poción de defensa"
    );
    assert_eq!(map.wandering, vec!["Abominación".to_string()]);
    assert_eq!(map.exit, Some((26, 19)), "salida del plano");
    assert!(map.is_walkable(26, 19), "la salida debe ser transitable");
}

// 4. La Mina Perdida de Tyjit Shaleaxe: A foso A→B; B dos pergaminos; C tres
// cofres (aguja venenosa, 500 oro y esqueleto de minotauro 6/3/3/2/0 con hacha).
#[test]
fn m04_notas() {
    let map = load(4);
    assert_eq!(map.trapdoors.len(), 1, "nota A: trampilla enlazada");
    assert_eq!(count_pits(&map), 0, "nota A: ya no son fosos sueltos");

    let pergaminos = map
        .special_treasures
        .iter()
        .filter(|t| t.room == 1 && t.scroll.is_some())
        .count();
    assert_eq!(pergaminos, 2, "nota B: dos pergaminos");

    let cofres = map
        .furniture
        .iter()
        .filter(|f| f.room_id == 12 && f.name == "Cofre")
        .count();
    assert_eq!(cofres, 3, "nota C: tres cofres");
    let trap = furniture(&map, "Cofre", 12)
        .trap
        .as_ref()
        .expect("nota C: aguja venenosa del cofre superior");
    assert_eq!(trap.name, "Aguja envenenada");
    assert_eq!(trap.damage, 2);
    assert_eq!(treasure(&map, 12, "Cofre del medio").gold, 500);

    let minotauro = enemy(&map, "Esqueleto de minotauro");
    assert_eq!(minotauro.identity.race, "Skeleton");
    assert_eq!(stats(minotauro), (6, 3, 3, 2, 0), "nota C: minotauro");
    assert_eq!(
        treasure(&map, 12, "Hacha del minotauro").weapon.as_deref(),
        Some("Hacha de batalla")
    );
    assert_eq!(map.wandering, vec!["Zombie".to_string()]);
}

// 5. La Ciudad Hundida de Buubhealxea: A paneles secretos; B pasaje de la
// chimenea; C ratón; D banco del alquimista que revela puerta secreta;
// E Reina goblin 8/3/3/3/2 con tres hechizos y cofre de 400; X puerta cerrada.
#[test]
fn m05_notas() {
    let map = load(5);
    assert!(
        map.doors.iter().filter(|d| d.secret).count() >= 3,
        "notas A/B/D: faltan puertas secretas"
    );
    assert_eq!(furniture(&map, "Armario", 12).name, "Armario");
    assert_eq!(
        furniture(&map, "Banco del alquimista", 3).name,
        "Banco del alquimista"
    );

    let reina = enemy(&map, "Buubhealxea");
    assert_eq!(reina.identity.race, "Goblin");
    assert_eq!(stats(reina), (8, 3, 3, 3, 2), "nota E: estadísticas");
    let spells = terror(reina);
    for spell in ["Dominación", "Miedo", "Huída Fugaz"] {
        assert!(spells.contains(&spell), "nota E: falta {spell}");
    }
    assert_eq!(treasure(&map, 17, "Cofre de la Reina").gold, 400);
    assert_eq!(furniture(&map, "Cofre", 17).name, "Cofre");
    assert_eq!(map.wandering, vec!["Abominación".to_string()]);
    assert_eq!(map.exit, Some((26, 1)), "salida de la ciudad hundida");
    assert!(map.is_walkable(26, 1), "la salida debe ser transitable");
}

// 6. La Tumba del Odio: A pergaminos de Tempestad y Rayo Mortífero (el
// segundo se aproxima con Bola de Fuego); B Rey Archaloneus 6/4/4/4/3;
// C 300 oro y poción curativa junto a las escaleras que descienden.
#[test]
fn m06_notas() {
    let map = load(6);
    let pergaminos: Vec<&str> = map
        .special_treasures
        .iter()
        .filter(|t| t.room == 4)
        .filter_map(|t| t.scroll.as_deref())
        .collect();
    assert!(pergaminos.contains(&"Tempestad"), "nota A: Tempestad");
    assert_eq!(pergaminos.len(), 2, "nota A: dos pergaminos");

    let rey = enemy(&map, "Rey Archaloneus");
    assert_eq!(rey.identity.race, "Mummy");
    assert_eq!(stats(rey), (6, 4, 4, 4, 3), "nota B: estadísticas");
    let spells = terror(rey);
    for spell in ["Dormir", "Oxidación", "Dominación"] {
        assert!(spells.contains(&spell), "nota B: falta {spell}");
    }

    let cofre = treasure(&map, 4, "Cofre C");
    assert_eq!(cofre.gold, 300, "nota C: 300 monedas");
    assert_eq!(cofre.potion.as_deref(), Some("Poción curativa"));
    assert!(!map.stairs().is_empty(), "nota C: escaleras que descienden");
    assert_eq!(
        map.exit,
        Some((1, 15)),
        "nota C: la salida son las escaleras que descienden"
    );
    assert!(map.is_stairs(1, 15), "la salida debe ser una escalera");
    assert_eq!(map.wandering, vec!["Momia".to_string()]);
}

// 7. Salas de la Perdición: A y C cofres con aguja de veneno (2 PC), vacíos;
// B cieno fosforescente (3 de daño) y Agua Bendita; D ladrillo suelto con 75
// oro y Poción de Restablecimiento.
#[test]
fn m07_notas() {
    let map = load(7);
    let agujas: Vec<_> = map
        .furniture
        .iter()
        .filter(|f| f.name == "Cofre")
        .filter_map(|f| f.trap.as_ref())
        .collect();
    assert_eq!(agujas.len(), 2, "notas A/C: dos cofres con aguja");
    assert!(
        agujas
            .iter()
            .all(|t| t.name == "Aguja envenenada" && t.damage == 2)
    );

    let cieno = furniture(&map, "Estante", 3)
        .trap
        .as_ref()
        .expect("nota B: cieno fosforescente");
    assert_eq!(cieno.name, "Cieno fosforescente");
    assert_eq!(cieno.damage, 3);
    assert_eq!(treasure(&map, 3, "Estante B").gold, 0);

    let ladrillo = treasure(&map, 3, "Ladrillo suelto D");
    assert_eq!(ladrillo.gold, 75, "nota D: 75 monedas");
    assert_eq!(
        ladrillo.potion.as_deref(),
        Some("Poción de Restablecimiento")
    );
    assert_eq!(map.wandering, vec!["Guerrero del Terror".to_string()]);
    assert_eq!(map.exit, Some((26, 6)), "salida de los Salones");
    assert!(map.is_walkable(26, 6), "la salida debe ser transitable");
}

// 8. La Forja del Rey de la Montaña: A puertas A; B cofres con dardo (1 PC)
// vacíos; C momia ex-enano 5/4/5/4/0; D libro en el altar; E sarcófago con la
// Lanza de Dragón (aproximada con Espada larga); F silla con pasaje secreto.
#[test]
fn m08_notas() {
    let map = load(8);
    let cofres: Vec<_> = map.furniture.iter().filter(|f| f.name == "Cofre").collect();
    assert_eq!(cofres.len(), 3, "nota B: tres cofres");
    assert!(cofres.iter().all(|f| {
        f.trap
            .as_ref()
            .is_some_and(|t| t.name == "Dardo" && t.damage == 1)
    }));

    let momia = enemy(&map, "Momia ex-enano");
    assert_eq!(momia.identity.race, "Mummy");
    assert_eq!(stats(momia), (5, 4, 5, 4, 0), "nota C: estadísticas");

    assert_eq!(furniture(&map, "Altar", 20).name, "Altar");
    assert_eq!(furniture(&map, "Sarcófago", 20).name, "Sarcófago");
    assert_eq!(
        treasure(&map, 20, "Sarcófago E").weapon.as_deref(),
        Some("Lanza de Dragón"),
        "nota E: Lanza de Dragón"
    );
    assert_eq!(furniture(&map, "Trono", 17).name, "Trono");
    assert!(
        map.doors.iter().any(|d| d.secret),
        "nota F: pasaje secreto de la silla"
    );
    assert_eq!(map.wandering, vec!["Momia".to_string()]);
    assert_eq!(map.exit, Some((26, 11)), "salida de la forja");
    assert!(map.is_walkable(26, 11), "la salida debe ser transitable");
}

// 9. El Trono del Caballero de la Muerte: A Calaveras del Terror; B cofre con
// 500 oro y poción de destreza; C Kedrick Gilbane 7/5/5/4/4 con cuatro
// hechizos, Corona de las Sombras y pasaje secreto tras el trono.
#[test]
fn m09_notas() {
    let map = load(9);
    assert!(
        !map.stairs().is_empty(),
        "los héroes empiezan en la escalera"
    );
    let calaveras = map
        .entity_placements
        .iter()
        .filter(|p| p.entity.is_enemy() && p.entity.identity.name == "Calavera del Terror")
        .count();
    assert_eq!(calaveras, 2, "nota A: Calaveras del Terror");

    let cofre = treasure(&map, 2, "Cofre B");
    assert_eq!(cofre.gold, 500, "nota B: 500 monedas");
    assert_eq!(cofre.potion.as_deref(), Some("Poción de velocidad"));

    let kedrick = enemy(&map, "Kedrick Gilbane");
    assert_eq!(kedrick.identity.race, "ChaosSorcerer");
    assert_eq!(stats(kedrick), (7, 5, 5, 4, 4), "nota C: estadísticas");
    let spells = terror(kedrick);
    for spell in ["Nube de Terror", "Miedo", "Tormenta de Fuego", "Dominación"] {
        assert!(spells.contains(&spell), "nota C: falta {spell}");
    }
    assert_eq!(
        treasure(&map, 16, "Corona de las Sombras").armor.as_deref(),
        Some("corona_sombras"),
        "nota C: Corona de las Sombras"
    );
    assert!(
        map.doors.iter().any(|d| d.secret),
        "nota C: pasaje secreto tras el trono"
    );
    assert_eq!(map.wandering, vec!["Guerrero del Terror".to_string()]);
}

// 10. La Cripta de la Oscuridad Perpetua: pozos de ácido; A trampa de
// deslizamiento (indetectable, A→X); B puerta bloqueada; C puerta secreta hacia la
// guarida; Venim 9/6/6/5/4 con cinco hechizos; D 1.200 oro en tres cofres;
// E puerta de salida.
#[test]
fn m10_notas() {
    let map = load(10);
    assert!(
        count_traps(&map, TrapType::Acid) >= 8,
        "faltan los pozos de ácido"
    );
    assert_eq!(
        count_traps(&map, TrapType::Slide),
        1,
        "nota A: trampa de deslizamiento"
    );
    assert!(
        map.undetectable_traps.contains(&(23, 10)),
        "nota A: la trampa resbalón es indetectable"
    );
    assert!(
        map.slide_tiles
            .iter()
            .any(|s| (s.from_x, s.from_y, s.to_x, s.to_y) == (23, 10, 18, 10)),
        "nota A: A desliza hasta X"
    );
    let dark = map.darkness.as_ref().expect("oscuridad mágica de Venim");
    assert_eq!(dark.attack_penalty, vec![2, 1], "nota C: -2/-1 dados");
    assert!(
        map.doors.iter().any(|d| d.secret),
        "nota C: puerta secreta de la guarida"
    );

    let venim = enemy(&map, "Venim");
    assert_eq!(venim.identity.race, "Gargoyle");
    assert_eq!(stats(venim), (9, 6, 6, 5, 4), "Venim: estadísticas");
    let spells = terror(venim);
    for spell in [
        "Nube de Terror",
        "Miedo",
        "Dominación",
        "Dormir",
        "Aliento Ácido (Venim)",
    ] {
        assert!(spells.contains(&spell), "Venim: falta {spell}");
    }

    let oro: u32 = map
        .special_treasures
        .iter()
        .filter(|t| t.room == 12 && t.label.starts_with("Cofre D"))
        .map(|t| t.gold)
        .sum();
    assert_eq!(oro, 1200, "nota D: tesoro del dragón");
    assert_eq!(map.wandering, vec!["Guerrero del Terror".to_string()]);
}

// Misión 4: la nota A describe dos trampillas de foso enlazadas (A -> B) y el
// objetivo es salir por la puerta de madera.
#[test]
fn m04_trampilla_y_salida() {
    let map = load(4);
    assert_eq!(map.trapdoors.len(), 1, "nota A: una trampilla enlazada");
    let link = &map.trapdoors[0];
    assert_eq!(
        (link.ax, link.ay, link.bx, link.by),
        (6, 15, 6, 17),
        "nota A: las dos casillas de foso enlazadas"
    );
    assert!(
        map.is_walkable(6, 15) && map.room_id_at(6, 15) == 13,
        "el origen de la trampilla debe ser suelo de la sala 3"
    );
    assert!(
        map.is_walkable(6, 17) && map.room_id_at(6, 17) == 13,
        "el destino de la trampilla debe ser suelo de la sala 3"
    );
    assert_eq!(map.exit, Some((26, 7)), "la puerta de madera de salida");
    assert!(map.is_walkable(26, 7), "la salida debe ser transitable");
}

// Misión 10: la nota E marca la puerta de salida de la guarida.
#[test]
fn m10_salida() {
    let map = load(10);
    assert_eq!(map.exit, Some((11, 19)), "nota E: casilla de salida");
    assert!(
        map.is_walkable(11, 19),
        "la salida debe estar sobre una casilla transitable"
    );
    assert!(
        map.door_between(11, 18, 11, 19).is_some(),
        "la salida debe quedar tras la puerta (11,18)-(11,19)"
    );
}
