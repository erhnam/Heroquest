//! Comprobaciones de las NOTAS A–D de El Retorno del Señor de los Brujos
//! (`maps/trowl`). Cada test sigue las letras del libro de misiones y comprueba
//! los objetos, trampas, jefes y puertas que el motor sí puede representar.
//!
//! Limitaciones documentadas (no se inventan entidades para simularlas):
//! - M1-A puertas falsas; M1-D Polvo de Desaparición.
//! - M2-A Sala Giratoria; M2-B Agua Bendita; M2-D niebla que pulveriza Borin/Azote.
//! - M3-A Niebla Mortal móvil; M3-B Dagas Mágicas Arrojadizas (se usa Daga).
//! - M4-A puertas que caen al matar a la Momia; inmunidad de las Momias a portadores.
//! - M5-B aliento/explosión de Bellthor y bloqueo de salida.
//! - M6-B/C maldición del Señor, oro/gemas confiscados y equipo exacto.
//! - M7-A/B Bloque de Hielo Mágico; huida de Skulmar; Botas de Conejo sin id.
//! - M8 refuerzos X; Agujas contra el Veneno; Espadas Largas destruidas por la trampa.
//! - M9-A Brazalete de Curación; M9-B Dagas Mágicas (se usa Daga); Poción de Velocidad de Kessandria.
//! - M10-A estatuas-orco rompearmas; el motor solo expresa `solo_filo`, no los hechizos de fuego.

use rolegame::entity::Entity;
use rolegame::game::Board;
use rolegame::map::{Map, SpecialTreasure, Tile};

fn mission(n: u32) -> Map {
    let path = format!("maps/trowl/mision{n:02}.txt");
    Map::load(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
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

fn furniture_trap<'a>(map: &'a Map, room: u32, name: &str) -> &'a rolegame::map::FurnitureTrap {
    map.furniture
        .iter()
        .find(|f| f.room_id == room && f.name == name && f.trap.is_some())
        .and_then(|f| f.trap.as_ref())
        .unwrap_or_else(|| panic!("falta la trampa de {name} en la sala {room}"))
}

/// Comprueba que se puede ir de `from` a `to` abriendo puertas normales o
/// secretas; los cambios de sala sin puerta siguen siendo muro.
fn reachable(map: &Map, from: (i32, i32), to: (i32, i32)) -> bool {
    use std::collections::HashSet;

    let mut seen = HashSet::new();
    let mut stack = vec![from];
    seen.insert(from);
    while let Some((x, y)) = stack.pop() {
        if (x, y) == to {
            return true;
        }
        for (nx, ny) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
            if !map.in_bounds(nx, ny) || !map.is_walkable_or_door(nx, ny) {
                continue;
            }
            let same_room = map.room_id_at(x, y) == map.room_id_at(nx, ny);
            let door = map.door_between(x, y, nx, ny).is_some();
            if !same_room && !door {
                continue;
            }
            if seen.insert((nx, ny)) {
                stack.push((nx, ny));
            }
        }
    }
    false
}

#[test]
fn m01_notas_b_d() {
    let map = mission(1);

    // B: el primer Héroe que busca en la Habitación encuentra 200 oro.
    let b = treasures(&map, 6);
    assert!(
        b.iter()
            .any(|t| t.gold == 200 && t.label.contains("Cofre B")),
        "M1-B: faltan los 200 monedas del Cofre B"
    );

    // D: dos bolsas de Polvo de Desaparición en la repisa de la chimenea.
    let d = treasures(&map, 7);
    assert!(
        d.iter()
            .any(|t| t.gold == 0 && t.label.contains("Polvos de Desaparición")),
        "M1-D: falta la repisa con los dos Polvos de Desaparición"
    );

    // C: la emboscada afecta a las cuatro Habitaciones (los monstruos ya están).
    let rooms: std::collections::HashSet<u32> = map
        .entity_placements
        .iter()
        .filter(|p| p.entity.is_enemy())
        .map(|p| p.entity.room_id)
        .filter(|r| *r > 0)
        .collect();
    assert!(
        rooms.len() >= 4,
        "M1-C: los monstruos de la emboscada deben ocupar al menos cuatro salas"
    );
}

#[test]
fn m02_notas_c_d_e() {
    let map = mission(2);

    // C: cofre con 300 oro y trampa de aguja envenenada (3 PC).
    let c = treasures(&map, 17);
    assert!(
        c.iter().any(|t| t.gold == 300 && t.label == "Cofre C"),
        "M2-C: faltan los 300 monedas del Cofre C"
    );
    let trap = furniture_trap(&map, 17, "Cofre");
    assert_eq!(trap.damage, 3, "M2-C: la aguja debe causar 3 PC");
    assert!(trap.name.contains("Aguja"), "M2-C: trampa de aguja");

    // D: Tumba del Gran Guerrero, sin tesoro.
    assert!(
        treasures(&map, 20)
            .iter()
            .any(|t| t.gold == 0 && t.label.contains("Tumba del Gran Guerrero")),
        "M2-D: la tumba no debe dar tesoro"
    );
    assert!(
        map.furniture
            .iter()
            .any(|f| f.room_id == 20 && f.name == "Sarcofago"),
        "M2-D: falta el mueble de la tumba"
    );

    // E: los Esqueletos son Jinetes Espectrales (8/4/4/3/3).
    let riders = enemies(&map, "Jinete Espectral");
    assert!(
        riders.len() >= 4,
        "M2-E: los Esqueletos de las cuatro Habitaciones son Jinetes Espectrales"
    );
    for rider in riders {
        assert_eq!(rider.combat.attack, 4);
        assert_eq!(rider.combat.defense, 4);
        assert_eq!(rider.vitality.body, 3);
        assert_eq!(rider.vitality.mind, 3);
        assert_eq!(rider.fixed_movement, 8);
    }
}

#[test]
fn m03_notas_b_c_d() {
    let map = mission(3);

    // B: cofre con trampa de dardo (1 PC) y dos Dagas (mágicas en el libro).
    let trap = furniture_trap(&map, 12, "Cofre");
    assert_eq!(trap.damage, 1, "M3-B: el dardo causa 1 PC");
    let b_weapons = treasures(&map, 12)
        .iter()
        .filter(|t| t.weapon.as_deref() == Some("Daga Mágica Arrojadiza"))
        .count();
    assert_eq!(b_weapons, 2, "M3-B: faltan las dos Dagas del cofre");

    // C: 100 oro y Poción Curativa (restaura 4) en la misma búsqueda.
    let c = treasures(&map, 12);
    assert!(
        c.iter()
            .any(|t| t.label == "Cofre C" && t.gold == 100 && t.potion.is_some()),
        "M3-C: faltan los 100 oro + Poción Curativa del Cofre C"
    );

    // D: tumba con el Filo del Espíritu recuperable.
    assert!(
        map.furniture
            .iter()
            .any(|f| f.room_id == 7 && f.name == "Tumba real"),
        "M3-D: falta la tumba del Filo"
    );
    assert!(
        treasures(&map, 7)
            .iter()
            .any(|t| t.weapon.as_deref() == Some("Filo del Espíritu")),
        "M3-D: falta el Filo del Espíritu en la tumba"
    );
}

#[test]
fn m04_notas_a_b() {
    let map = mission(4);

    // A: una Momia guardiana por cada una de las cuatro Habitaciones mágicas.
    let mummies = map
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .filter(|e| e.identity.race == "Mummy")
        .count();
    assert!(
        mummies >= 4,
        "M4-A: faltan las cuatro Momias guardianas de las Habitaciones mágicas"
    );

    // B: Laboratorio Secreto: dos pergaminos y cuatro Llaves (800 oro).
    let b = treasures(&map, 12);
    assert!(
        b.iter()
            .any(|t| t.scroll.as_deref() == Some("Fuego de la Ira")),
        "M4-B: falta Fuego de la Ira"
    );
    assert!(
        b.iter()
            .any(|t| t.scroll.as_deref() == Some("Bola de Fuego")),
        "M4-B: falta Bola de Fuego"
    );
    assert!(
        b.iter()
            .any(|t| t.gold == 800 && t.label == "Llaves de Agrain"),
        "M4-B: faltan las cuatro Llaves de Agrain (4x200)"
    );
}

#[test]
fn m05_notas_a_b() {
    let map = mission(5);

    // A: 500 oro en cada uno de los dos cofres de la sala.
    let a = treasures(&map, 5);
    assert_eq!(
        a.iter().filter(|t| t.gold == 500).count(),
        2,
        "M5-A: faltan los dos cofres de 500 oro"
    );

    // B: Bellthor, Gárgola horrible 6/4/6/3/3.
    let bellthor = enemy(&map, "Bellthor");
    assert_eq!(bellthor.combat.attack, 4);
    assert_eq!(bellthor.combat.defense, 6);
    assert_eq!(bellthor.vitality.body, 3);
    assert_eq!(bellthor.vitality.mind, 3);
    assert_eq!(bellthor.fixed_movement, 6);
}

#[test]
fn m06_notas_a_b_c() {
    let map = mission(6);

    // A/B: Mago y Enano en la celda (sala 21); Bárbaro y Elfa en el Salón (sala 10).
    let heroes_in = |room: u32| {
        map.entity_placements
            .iter()
            .filter(|p| p.entity.is_hero() && p.entity.room_id == room)
            .count()
    };
    assert_eq!(heroes_in(21), 2, "M6-A: faltan Mago y Enano en la celda");
    assert_eq!(heroes_in(10), 2, "M6-B: faltan Bárbaro y Elfa en el Salón");

    // C: el Cofre del equipo entrega las armas de Bárbaro y Elfa, sin oro.
    assert!(
        treasures(&map, 10).iter().any(|t| t.gold == 0),
        "M6-C: el cofre del equipo no debe contener oro"
    );
    let weapons: Vec<&str> = treasures(&map, 10)
        .iter()
        .filter_map(|t| t.weapon.as_deref())
        .collect();
    assert!(
        weapons.contains(&"Espada ancha"),
        "M6-C: falta la Espada ancha"
    );
    assert!(
        weapons.contains(&"Espada corta"),
        "M6-C: falta la Espada corta"
    );
}

#[test]
fn m07_notas_c() {
    let map = mission(7);

    // C: Skulmar (Hechicero del Caos) 8/5/6/3/4.
    let skulmar = enemy(&map, "Skulmar");
    assert_eq!(skulmar.combat.attack, 5);
    assert_eq!(skulmar.combat.defense, 6);
    assert_eq!(skulmar.vitality.body, 3);
    assert_eq!(skulmar.vitality.mind, 4);
    assert_eq!(skulmar.fixed_movement, 8);

    // Botín de Skulmar: Botas de Conejo + pergamino A Través de la Roca.
    assert!(
        treasures(&map, 11)
            .iter()
            .any(|t| t.label.contains("Botas de Conejo")),
        "M7-C: faltan las Botas de Conejo"
    );
    assert!(
        treasures(&map, 11)
            .iter()
            .any(|t| t.scroll.as_deref() == Some("A Través de la Roca")),
        "M7-C: falta el pergamino A Través de la Roca"
    );
}

#[test]
fn m08_notas_a_b_c_d() {
    let map = mission(8);

    // A: 360 oro y dos Agujas contra el Veneno.
    assert!(
        treasures(&map, 13)
            .iter()
            .any(|t| t.gold == 360 && t.label.contains("Agujas contra el Veneno")),
        "M8-A: faltan los 360 oro + Agujas del Cofre A"
    );

    // B: cofre vacío.
    assert!(
        treasures(&map, 13).iter().any(|t| t.gold == 0),
        "M8-B: el Cofre B debe estar vacío"
    );

    // C: Cura Corporal y Valentía en la mesa del Hechicero.
    let c = treasures(&map, 12);
    assert!(
        c.iter()
            .any(|t| t.scroll.as_deref() == Some("Cura Corporal")),
        "M8-C: falta Cura Corporal"
    );
    assert!(
        c.iter().any(|t| t.scroll.as_deref() == Some("Valentía")),
        "M8-C: falta Valentía"
    );

    // D: cofre con aguja envenenada (3 PC), 2 Espadas Cortas + 2 Largas.
    let trap = furniture_trap(&map, 5, "Cofre");
    assert_eq!(trap.damage, 3, "M8-D: la aguja causa 3 PC");
    let weapons: Vec<&str> = treasures(&map, 5)
        .iter()
        .filter_map(|t| t.weapon.as_deref())
        .collect();
    assert_eq!(
        weapons.iter().filter(|w| **w == "Espada corta").count(),
        2,
        "M8-D: faltan dos Espadas Cortas"
    );
    assert_eq!(
        weapons.iter().filter(|w| **w == "Espada larga").count(),
        2,
        "M8-D: faltan dos Espadas Largas"
    );
}

#[test]
fn m09_notas_a_b_c() {
    let map = mission(9);

    // A: tres Guerreros del Terror de la Guardia del Mal en la sala A.
    let guards = enemies(&map, "Guardia del Mal");
    assert_eq!(guards.len(), 4, "M9: deben ser 3 en A + 1 en B");
    assert_eq!(
        guards.iter().filter(|g| g.room_id == 4).count(),
        3,
        "M9-A: faltan los tres Guerreros de la sala A"
    );
    assert_eq!(
        guards.iter().filter(|g| g.room_id == 16).count(),
        1,
        "M9-B: falta el Guerrero de la sala B"
    );
    for guard in &guards {
        assert_eq!(guard.combat.attack, 4);
        assert_eq!(guard.combat.defense, 6);
        assert_eq!(guard.vitality.body, 3);
        assert_eq!(guard.vitality.mind, 3);
        assert_eq!(guard.fixed_movement, 8);
    }

    // A: 240 oro en el Cofre A.
    assert!(
        treasures(&map, 4).iter().any(|t| t.gold == 240),
        "M9-A: faltan los 240 oro del Cofre A"
    );

    // B: dos Dagas (mágicas arrojadizas en el libro) en el Estante de Armas.
    let daggers = treasures(&map, 16)
        .iter()
        .filter(|t| t.weapon.as_deref() == Some("Daga Mágica Arrojadiza"))
        .count();
    assert_eq!(daggers, 2, "M9-B: faltan las dos Dagas del Estante");

    // C: Kessandria 6/4/6/3/4, hechizos de Terror y huida a la escalera.
    let kessandria = enemy(&map, "Kessandria");
    assert_eq!(kessandria.combat.attack, 4);
    assert_eq!(kessandria.combat.defense, 6);
    assert_eq!(kessandria.vitality.body, 3);
    assert_eq!(kessandria.vitality.mind, 4);
    assert_eq!(kessandria.fixed_movement, 6);
    let terror: Vec<&str> = kessandria
        .terror_spells
        .iter()
        .map(|s| s.name.as_str())
        .collect();
    assert!(terror.contains(&"Rayo Mortífero"));
    assert!(terror.contains(&"Tempestad"));
    assert!(terror.contains(&"Miedo"));
    assert!(terror.contains(&"Dormir"));
    assert!(
        terror.contains(&"Nube del Caos"),
        "M9-C: falta 'Nube del Caos'"
    );
    assert!(kessandria.escape_to.is_some(), "M9-C: falta la huida");

    // C: puerta secreta que Kessandria puede abrir.
    assert!(
        map.doors.iter().any(|d| d.secret),
        "M9-C: falta la puerta secreta de Kessandria"
    );
}

#[test]
fn m10_notas_a_b_c() {
    let map = mission(10);

    // A: cuatro Orcos-Estatua como casillas bloqueadas (esquinas del plano).
    for (x, y) in [(1, 1), (26, 1), (1, 19), (26, 19)] {
        assert!(
            matches!(map.tile_at(x, y), Some(Tile::Blocked)),
            "M10-A: falta el Orco-Estatua en ({x}, {y})"
        );
    }
    // Además de las estatuas, el plano tiene 6 casillas de escombro (muro
    // caído) que también son casillas bloqueadas.
    let blocked = (0..map.height as i32)
        .flat_map(|y| (0..map.width as i32).map(move |x| (x, y)))
        .filter(|(x, y)| matches!(map.tile_at(*x, *y), Some(Tile::Blocked)))
        .count();
    assert_eq!(blocked, 2 + 2 + 6, "M10-A: casillas bloqueadas del plano");

    // B: dos Pociones Curativas en el Cofre de la sala G (habitación 16).
    let potions = treasures(&map, 16)
        .iter()
        .filter(|t| t.potion.as_deref() == Some("Poción de curación mayor"))
        .count();
    assert_eq!(potions, 2, "M10-B: faltan las dos Pociones Curativas");

    // C: Señor de los Brujos 10/5/6/4/5 y 500 oro bajo el Trono.
    let boss = enemy(&map, "El Señor de los Brujos");
    assert_eq!(boss.combat.attack, 5, "M10-C: ataque");
    assert_eq!(boss.combat.defense, 6, "M10-C: defensa");
    assert_eq!(boss.vitality.body, 4, "M10-C: cuerpo");
    assert_eq!(boss.vitality.mind, 5, "M10-C: mente");
    assert_eq!(boss.fixed_movement, 10, "M10-C: movimiento");
    assert!(
        boss.only_spirit_blade,
        "M10-C: el Señor solo debe dañarse con el Filo del Espíritu"
    );
    assert_eq!(
        boss.terror_spells.len(),
        6,
        "M10-C: faltan Hechizos de Terror"
    );
    assert!(
        treasures(&map, 12).iter().any(|t| t.gold == 500),
        "M10-C: faltan los 500 oro del Trono"
    );
    // El plano p07a también marca 6 trampas de lanza (^) y 7 de foso (P).
    let spear_traps = (0..map.height as i32)
        .flat_map(|y| (0..map.width as i32).map(move |x| (x, y)))
        .filter(|(x, y)| {
            matches!(
                map.tile_at(*x, *y),
                Some(Tile::Trap {
                    kind: rolegame::map::TrapType::Spear,
                    ..
                })
            )
        })
        .count();
    let pits = (0..map.height as i32)
        .flat_map(|y| (0..map.width as i32).map(move |x| (x, y)))
        .filter(|(x, y)| matches!(map.tile_at(*x, *y), Some(Tile::Pit { .. })))
        .count();
    assert_eq!(spear_traps, 6, "M10: trampas de lanza del plano");
    assert_eq!(pits, 7, "M10: trampas de foso del plano");
}

#[test]
fn m01_m10_salidas_de_mision() {
    // Salidas impresas en los planos del libro: puertas de madera del borde o
    // Escaleras de caracol. Todas las casillas son transitables.
    let exits = [
        (1, (3, 13)),
        (2, (14, 12)),
        (3, (7, 5)),
        (4, (26, 2)),
        (8, (26, 14)),
        (9, (3, 19)),
    ];
    for (n, (x, y)) in exits {
        let map = mission(n);
        assert_eq!(map.exit, Some((x, y)), "misión {n}: salida incorrecta");
        assert!(
            matches!(map.tile_at(x, y), Some(Tile::Floor) | Some(Tile::Stairs)),
            "misión {n}: la salida ({x}, {y}) no es transitable"
        );
        let start = map
            .entity_placements
            .iter()
            .find(|p| p.entity.is_hero())
            .map(|p| (p.entity.position.x, p.entity.position.y))
            .unwrap_or_else(|| panic!("misión {n}: sin héroes"));
        assert!(
            reachable(&map, start, (x, y)),
            "misión {n}: la salida ({x}, {y}) no es accesible desde {start:?}"
        );
    }

    // Las misiones que terminan en una Escalera de caracol marcan como salida
    // una de sus casillas de escalera.
    for n in [1, 2, 3, 9] {
        let map = mission(n);
        let (x, y) = map.exit.expect("salida de escalera");
        assert!(
            map.is_stairs(x, y),
            "misión {n}: la salida debe ser una escalera ({x}, {y})"
        );
    }

    // M5 termina con la captura; M6/M7 tienen la salida a pocos pasos de uno
    // de los grupos (ganarían sin rescatar ni combatir); M10 al derrotar al
    // Señor de los Brujos. En todas se usa el objetivo kill_all del motor.
    for n in [5, 6, 7, 10] {
        assert!(
            mission(n).exit.is_none(),
            "la misión {n} no debe tener casilla de salida"
        );
    }
}

#[test]
fn trowl_sin_trampillas_tuneles_ni_notas_publicas() {
    // El libro no presenta trampillas enlazadas, túneles de hielo ni notas
    // públicas que se lean al revelar una sala: todas las NOTAS A-D son para
    // Zargon y siguen documentadas en los comentarios de cada mapa.
    for n in 1..=10 {
        let map = mission(n);
        assert!(
            map.trapdoors.is_empty(),
            "misión {n}: no hay trampillas enlazadas en esta expansión"
        );
        assert!(
            map.tunnels.is_empty(),
            "misión {n}: no hay túneles de hielo en esta expansión"
        );
        assert!(
            map.room_notes.is_empty(),
            "misión {n}: las notas del libro son privadas, no notas de sala"
        );
    }
}

#[test]
fn m06_m07_sin_salida_no_se_ganan_al_inicio() {
    // La escalera/puerta de salida está a pocos pasos de uno de los grupos:
    // sin [EXIT], la victoria exige derrotar a los monstruos.
    for n in [6, 7] {
        let map = mission(n);
        assert!(
            map.exit.is_none(),
            "M{n}: no debe tener [EXIT] junto al inicio"
        );
        let board = Board::new(map);
        assert!(
            board.kill_all,
            "M{n}: debe exigir derrotar a los monstruos antes de ganar"
        );
    }
}
