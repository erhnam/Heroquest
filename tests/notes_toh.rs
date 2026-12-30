//! Comprobaciones de las NOTAS A, B, C… del Libro de Misiones de
//! *La Horda del Ogro* (`maps/toh`).
//!
//! Cada test carga el mapa y verifica lo que la nota describe: tesoros,
//! objetos, trampas, estadísticas de jefes y reglas especiales. Las notas que
//! el formato no puede representar quedan documentadas en los propios mapas
//! (`maps/toh/misionNN.txt`) y no se comprueban aquí.

use rolegame::entity::{Entity, EntityType};
use rolegame::map::{Map, Tile, TrapType};

fn load(n: u32) -> Map {
    let path = format!("maps/toh/mision{n:02}.txt");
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
    assert_eq!(map.exit, Some((x, y)), "salida incorrecta");
    assert!(
        map.is_walkable(x, y),
        "la casilla de salida ({x}, {y}) no es transitable"
    );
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

// ---------------------------------------------------------------------------
// Comprobaciones comunes
// ---------------------------------------------------------------------------

#[test]
fn todas_las_misiones_parsean() {
    for n in 1..=10 {
        let map = load(n);
        let heroes = map
            .entity_placements
            .iter()
            .filter(|p| p.entity.entity_type == EntityType::Hero)
            .count();
        assert_eq!(heroes, 4, "la misión {n} debe tener 4 héroes");
        assert!(!map.intro.as_deref().unwrap_or("").is_empty());
    }
}

#[test]
fn entidades_en_celdas_validas() {
    for n in 1..=10 {
        let map = load(n);
        for placement in &map.entity_placements {
            let pos = placement.entity.position;
            let tile = map
                .tile_at(pos.x, pos.y)
                .unwrap_or_else(|| panic!("misión {n}: entidad fuera del tablero en {pos:?}"));
            assert!(
                !matches!(tile, Tile::Wall | Tile::Blocked),
                "misión {n}: entidad sobre muro/bloqueo en ({}, {})",
                pos.x,
                pos.y
            );
            assert_eq!(
                map.room_id_at(pos.x, pos.y),
                placement.declared_room,
                "misión {n}: sala declarada incorrecta en ({}, {})",
                pos.x,
                pos.y
            );
        }
    }
}

#[test]
fn muebles_no_tapan_puertas_escaleras_ni_monstruos() {
    for n in 1..=10 {
        let map = load(n);
        for f in &map.furniture {
            for other in &map.furniture {
                if std::ptr::eq(f, other) {
                    continue;
                }
                let overlap = f.x < other.x + other.width as i32
                    && other.x < f.x + f.width as i32
                    && f.y < other.y + other.height as i32
                    && other.y < f.y + f.height as i32;
                assert!(!overlap, "misión {n}: muebles solapados");
            }
            for d in &map.doors {
                let (ax, ay) = (d.x, d.y);
                let (bx, by) = Map::edge_neighbor(d.x, d.y, d.dir);
                for (x, y) in [(ax, ay), (bx, by)] {
                    assert!(
                        !f.covers(x, y),
                        "misión {n}: el mueble {} tapa la puerta ({}, {})",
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
                            "misión {n}: el mueble {} tapa la escalera ({x}, {y})",
                            f.name
                        );
                    }
                }
            }
            for p in &map.entity_placements {
                if p.entity.entity_type == EntityType::Enemy {
                    assert!(
                        !f.covers(p.entity.position.x, p.entity.position.y),
                        "misión {n}: el mueble {} tapa a un monstruo",
                        f.name
                    );
                }
            }
        }
    }
}

#[test]
fn cada_sala_tiene_puerta() {
    for n in 1..=10 {
        let map = load(n);
        let mut rooms = std::collections::BTreeSet::new();
        for row in &map.room_ids {
            for &r in row {
                if r > 0 {
                    rooms.insert(r);
                }
            }
        }
        for room in rooms {
            let conectada = map.doors.iter().any(|d| {
                let (bx, by) = Map::edge_neighbor(d.x, d.y, d.dir);
                map.room_id_at(d.x, d.y) == room || map.room_id_at(bx, by) == room
            });
            assert!(
                conectada,
                "misión {n}: la sala {room} no tiene ninguna puerta"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Misiones 1-3: arena del Fin del Mundo
// ---------------------------------------------------------------------------

// 1. El Guantelete: tres oleadas; Horror del Foso 4/3/6/4/3 y, enfurecido,
// 5/1/10/6/1. El formato solo permite un set de características.
#[test]
fn m01_notas() {
    let map = load(1);
    assert_eq!(enemy(&map, "Demoledor").identity.race, "OgreWarrior");
    assert_eq!(
        enemy(&map, "Elegido de la Muerte").identity.race,
        "OgreWarrior"
    );
    let horror = enemy(&map, "Horror del Foso");
    assert_eq!(horror.identity.race, "OgreLord");
    assert_eq!(stats(horror), (6, 4, 3, 4, 3));
    assert_eq!(map.wandering, vec!["OgreWarrior".to_string()]);
}

// 2. Probados Dignos: Doral 6/5/6/7/3 y los Lobos del Fin del Mundo.
#[test]
fn m02_notas() {
    let map = load(2);
    let doral = enemy(&map, "Doral");
    assert_eq!(doral.identity.race, "OgreChampion");
    assert_eq!(stats(doral), (6, 6, 5, 7, 3));
    let lobos = map
        .entity_placements
        .iter()
        .filter(|p| p.entity.identity.name == "Lobo del Fin del Mundo")
        .count();
    assert_eq!(lobos, 4, "los Lobos del Fin del Mundo escoltan a Doral");
}

// 3. Gloria y Oro: Gruzbella la Valerosa 4/6/5/5/4, fases posteriores y
// recompensa de 1000 monedas (anotada como tesoro).
#[test]
fn m03_notas() {
    let map = load(3);
    let gruz = enemy(&map, "Gruzbella la Valerosa");
    assert_eq!(gruz.identity.race, "OgreChampion");
    assert_eq!(stats(gruz), (5, 4, 6, 5, 4));
    assert_eq!(treasure(&map, 12, "Recompensa del Torneo").gold, 1000);
}

// ---------------------------------------------------------------------------
// Misiones 4-10
// ---------------------------------------------------------------------------

// 4. Infiltración: A ballesta + 2 pociones + 200; B cofre con péndulo y 50;
// C espada larga de hueso + 60; D efigie 3/5/0/2/0 inmóvil.
#[test]
fn m04_notas() {
    let map = load(4);
    assert_eq!(
        treasure(&map, 12, "Ballesta de la sala A")
            .weapon
            .as_deref(),
        Some("Ballesta")
    );
    assert_eq!(treasure(&map, 12, "Pociones y oro de la sala A").gold, 200);
    let pociones = map
        .special_treasures
        .iter()
        .filter(|t| t.room == 12 && t.potion.as_deref() == Some("Poción curativa"))
        .count();
    assert_eq!(pociones, 2, "nota A: dos Pociones Curativas");

    let trampa = furniture(&map, "Cofre", 21)
        .trap
        .as_ref()
        .expect("nota B: trampa del cofre");
    assert!(trampa.name.to_lowercase().contains("péndulo"));
    assert_eq!(treasure(&map, 21, "Cofre de la sala B").gold, 50);

    assert_eq!(
        treasure(&map, 5, "Espada Larga de Hueso").weapon.as_deref(),
        Some("Espada Larga de Hueso")
    );
    assert_eq!(treasure(&map, 5, "Tesoro de la sala C").gold, 60);

    let ef = enemy(&map, "Efigie Guardián");
    assert_eq!(stats(ef), (0, 3, 5, 2, 0));
    assert!(ef.abilities.fire_immune);
    assert_eq!(map.wandering.len(), 4);
    assert_exit(&map, 2, 18);
}

// 5. Más Allá: A esmeraldas 300; B 300; C dos cofres de 300 y poción;
// D puerta secreta.
#[test]
fn m05_notas() {
    let map = load(5);
    assert_eq!(treasure(&map, 24, "Esmeraldas del cofre A").gold, 300);
    assert_eq!(treasure(&map, 4, "Cofre B").gold, 300);
    assert_eq!(treasure(&map, 12, "Cofre C1").gold, 300);
    assert_eq!(treasure(&map, 12, "Cofre C2").gold, 300);
    assert_eq!(
        treasure(&map, 12, "Poción de la cámara C")
            .potion
            .as_deref(),
        Some("Poción curativa")
    );
    assert_eq!(
        map.doors.iter().filter(|d| d.secret).count(),
        1,
        "nota D: puerta secreta"
    );
    assert_eq!(map.wandering, vec!["TerrorWarrior".to_string()]);
    assert_exit(&map, 13, 18);
}

// 6. Guardia: A 200; B pasillos de alarma (no modelada); C Tograk;
// D Nexrael 3/4/8/1/4 con Explosión Mental y 2 pociones + 150;
// E 900 oro en cofres, uno con trampa de lanza.
#[test]
fn m06_notas() {
    let map = load(6);
    assert_eq!(treasure(&map, 12, "Cofre A").gold, 200);

    assert_eq!(enemy(&map, "Tograk").identity.race, "OgreCommander");

    let nexrael = enemy(&map, "Nexrael");
    assert_eq!(stats(nexrael), (8, 3, 4, 1, 5));
    assert!(!nexrael.terror_spells.is_empty());
    assert_eq!(treasure(&map, 20, "Cofre de Nexrael").gold, 150);
    let pociones = map
        .special_treasures
        .iter()
        .filter(|t| t.room == 20 && t.potion.as_deref() == Some("Poción curativa"))
        .count();
    assert_eq!(pociones, 2);

    let oro: u32 = map
        .special_treasures
        .iter()
        .filter(|t| t.room == 12 && t.label.starts_with("Cofre E"))
        .map(|t| t.gold)
        .sum();
    assert_eq!(oro, 900, "nota E: los cofres suman 900");
    let trampa = map
        .furniture
        .iter()
        .filter(|f| f.room_id == 12 && f.name == "Cofre")
        .filter_map(|f| f.trap.as_ref())
        .find(|t| t.name.to_lowercase().contains("lanza"))
        .expect("nota E: trampa de lanza");
    assert_eq!(trampa.damage, 1);
    assert_exit(&map, 10, 2);
}

// 7. Pasillos: A péndulo no desactivable; B 200; C cota de malla + 2 pociones;
// D cinco diamantes (500).
#[test]
fn m07_notas() {
    let map = load(7);
    assert!(
        count_traps(&map, TrapType::PendulumTrigger) >= 1,
        "nota A: péndulo cortante"
    );
    assert_eq!(treasure(&map, 17, "Cofre B").gold, 200);
    assert_eq!(
        treasure(&map, 13, "Cota de malla roja sangre")
            .armor
            .as_deref(),
        Some("mail")
    );
    let pociones = map
        .special_treasures
        .iter()
        .filter(|t| t.room == 13 && t.potion.is_some())
        .count();
    assert_eq!(pociones, 2);
    assert_eq!(treasure(&map, 24, "Diamantes de la chimenea").gold, 500);
    assert_exit(&map, 18, 10);
}

// 8. Foso del Terror: A foso central y Festral; B Anillo + 10 diamantes (750);
// C abismo con puente.
#[test]
fn m08_notas() {
    let map = load(8);
    assert!(count_pits(&map) >= 4, "nota A: el Foso del Terror");
    let festral = enemy(&map, "Festral");
    assert_eq!(festral.identity.race, "TerrorWarrior");
    assert_eq!(stats(festral), (6, 4, 5, 3, 8));
    assert_eq!(festral.terror_spells.len(), 3);

    assert_eq!(
        treasure(&map, 10, "Anillo de Poder de Festral")
            .artifact
            .as_deref(),
        Some("estrella")
    );
    assert_eq!(treasure(&map, 10, "Diez diamantes de Festral").gold, 750);

    let abismo = map
        .tiles
        .iter()
        .filter(|t| matches!(t, Tile::Pit { .. }))
        .count();
    assert!(abismo >= 3, "nota C: abismo de la sala C");
    assert!(
        map.exit.is_none(),
        "no se puede salir hasta destruir el Foso: sin [EXIT]"
    );
}

// 9. Fortaleza: A gato 200; B Xenloth 2/4/6/1/4; C tesoro 2100 y gas tóxico;
// D Ekur y corona 450.
#[test]
fn m09_notas() {
    let map = load(9);
    assert_eq!(treasure(&map, 5, "Figura de gato enjoyada").gold, 200);

    let xenloth = enemy(&map, "Xenloth");
    assert_eq!(stats(xenloth), (6, 2, 4, 1, 4));
    assert_eq!(xenloth.terror_spells.len(), 2);

    let oro: u32 = map
        .special_treasures
        .iter()
        .filter(|t| t.room == 16 && t.label.starts_with("Cofre C"))
        .map(|t| t.gold)
        .sum();
    assert_eq!(oro, 2100);
    let gas = map
        .furniture
        .iter()
        .filter(|f| f.room_id == 16 && f.name == "Cofre")
        .filter_map(|f| f.trap.as_ref())
        .find(|t| t.name.to_lowercase().contains("gas"))
        .expect("nota C: gas tóxico");
    assert_eq!(gas.damage, 2);

    assert_eq!(enemy(&map, "Ekur").identity.race, "OgreLord");
    assert_eq!(treasure(&map, 12, "Corona enjoyada de Ekur").gold, 450);
    assert!(
        map.exit.is_none(),
        "la misión exige derrotar a Ekur antes de usar la escalera: sin [EXIT]"
    );
}

// 10. Huida: A orcos en la escalera de caracol; B bloque movedizo en X y cofre
// vacío; C salida a la superficie.
#[test]
fn m10_notas() {
    let map = load(10);
    let orcos_escalera = map
        .entity_placements
        .iter()
        .filter(|p| p.entity.identity.race == "Orc" && p.declared_room == 21)
        .count();
    assert_eq!(orcos_escalera, 3, "nota A: hasta tres orcos en la escalera");
    assert_eq!(
        count_traps(&map, TrapType::FallingBlock),
        1,
        "nota B: bloque movedizo"
    );
    assert_eq!(treasure(&map, 21, "Cofre vacío de la sala B").gold, 0);
    assert!(
        map.stairs().len() >= 4,
        "nota C: escalera de caracol y salida a la superficie"
    );
    assert_exit(&map, 21, 15);
}

// Comprobación transversal de las secciones de enlace de la expansión.
#[test]
fn salidas_y_enlaces() {
    // Las tres primeras misiones son de torneo y terminan derrotando al rival.
    for n in 1..=3 {
        assert!(load(n).exit.is_none(), "misión de torneo sin [EXIT]");
    }
    for n in 1..=10 {
        let map = load(n);
        assert!(map.tunnels.is_empty(), "no hay túneles de hielo");
        assert!(map.trapdoors.is_empty(), "no hay Trampillas oficiales");
        assert!(map.room_notes.is_empty(), "no hay notas públicas de sala");
    }
    assert!(load(8).exit.is_none());
    assert!(load(9).exit.is_none());
}
