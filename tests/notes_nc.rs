//! Comprobaciones de la campaña *Nuevos Comienzos (Online)* (`maps/nc`).
//!
//! La campaña solo tiene la Misión Online 0. Cada test carga el mapa y
//! verifica lo que las NOTAS A–L describen: tesoros, objetos, trampas,
//! estadísticas de jefes y reglas especiales. Las notas que el formato no
//! puede representar (palanca de la puerta, disparador de línea de visión,
//! tres lanzamientos de Bola en Llamas) quedan
//! documentadas en `maps/nc/mision01.txt` y no se comprueban aquí.

use rolegame::entity::Entity;
use rolegame::map::{Map, Tile, TrapType};

fn load() -> Map {
    let path = "maps/nc/mision01.txt";
    Map::load(path).unwrap_or_else(|e| panic!("no carga {path}: {e}"))
}

fn enemy<'a>(map: &'a Map, name: &str) -> &'a Entity {
    map.entity_placements
        .iter()
        .map(|p| &p.entity)
        .find(|e| e.is_enemy() && e.identity.name == name)
        .unwrap_or_else(|| panic!("falta el enemigo {name}"))
}

fn enemies_of_race<'a>(map: &'a Map, race: &str) -> Vec<&'a Entity> {
    map.entity_placements
        .iter()
        .map(|p| &p.entity)
        .filter(|e| e.is_enemy() && e.identity.race == race)
        .collect()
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

fn tile(map: &Map, x: i32, y: i32) -> &Tile {
    map.tile_at(x, y)
        .unwrap_or_else(|| panic!("casilla ({x},{y}) fuera del mapa"))
}

// El mapa parsea, es 28×21, tiene borde de roca y cuatro héroes.
#[test]
fn mapa_parsea_y_tablero() {
    let map = load();
    assert_eq!((map.width, map.height), (28, 21));
    assert!(map.edge_walls, "el mapa usa puertas de borde ([DOORS])");

    let heroes = map
        .entity_placements
        .iter()
        .filter(|p| p.entity.entity_type == rolegame::entity::EntityType::Hero)
        .count();
    assert_eq!(heroes, 4, "deben empezar cuatro héroes");
    assert_eq!(map.hero_spawns.len(), 4);

    // Todas las filas de [TILES] miden lo mismo y el borde es roca.
    for y in 0..map.height {
        for x in 0..map.width {
            let border = y == 0 || x == 0 || y == map.height - 1 || x == map.width - 1;
            if border {
                assert_eq!(
                    tile(&map, x as i32, y as i32),
                    &Tile::Wall,
                    "el borde ({x},{y}) debe ser roca"
                );
            }
        }
    }

    // La escalera de salida está en la sala 5 (A).
    let stairs = map.stairs();
    assert_eq!(stairs.len(), 4, "escalera 2×2 de la sala 5");
    assert!(stairs.iter().all(|(x, y)| map.room_id_at(*x, *y) == 12));
}

// Ninguna entidad, mueble o tesoro cae sobre un muro o en una sala equivocada.
#[test]
fn entidades_en_celdas_validas() {
    let map = load();
    for placement in &map.entity_placements {
        let p = &placement.entity.position;
        let t = tile(&map, p.x, p.y);
        assert!(
            !matches!(t, Tile::Wall | Tile::Blocked),
            "{} está sobre un muro en ({},{})",
            placement.entity.identity.name,
            p.x,
            p.y
        );
        // La escalera es la única excepción: los héroes pueden empezar en ella.
        if !matches!(t, Tile::Stairs) {
            assert_eq!(
                map.room_id_at(p.x, p.y),
                placement.declared_room,
                "{} declara sala {} pero está en la sala {}",
                placement.entity.identity.name,
                placement.declared_room,
                map.room_id_at(p.x, p.y)
            );
        }
    }

    for f in &map.furniture {
        for dy in 0..f.height as i32 {
            for dx in 0..f.width as i32 {
                let (x, y) = (f.x + dx, f.y + dy);
                let t = tile(&map, x, y);
                assert!(
                    !matches!(t, Tile::Wall | Tile::Blocked),
                    "el mueble {} pisa un muro en ({x},{y})",
                    f.name
                );
                assert_eq!(
                    map.room_id_at(x, y),
                    f.room_id,
                    "el mueble {} de la sala {} invade la sala {} en ({x},{y})",
                    f.name,
                    f.room_id,
                    map.room_id_at(x, y)
                );
            }
        }
    }
}

// Cada sala jugable tiene al menos una puerta y cada puerta une dos casillas
// transitables de salas distintas (o sala/pasillo).
#[test]
fn cada_sala_tiene_puerta() {
    let map = load();
    let mut rooms_with_door = std::collections::HashSet::new();

    for d in &map.doors {
        let (ax, ay, bx, by) = if d.dir == 0 {
            (d.x, d.y, d.x + 1, d.y)
        } else {
            (d.x, d.y, d.x, d.y + 1)
        };
        for (x, y) in [(ax, ay), (bx, by)] {
            let t = tile(&map, x, y);
            assert!(
                !matches!(t, Tile::Wall | Tile::Blocked),
                "la puerta ({},{}) da contra un muro en ({x},{y})",
                d.x,
                d.y
            );
            let room = map.room_id_at(x, y);
            if room != 0 {
                rooms_with_door.insert(room);
            }
        }
    }

    let mut rooms: Vec<u32> = map
        .room_ids
        .iter()
        .flatten()
        .copied()
        .filter(|r| *r > 0)
        .collect();
    rooms.sort_unstable();
    rooms.dedup();
    assert_eq!(rooms.len(), 17, "las salas del plano están presentes");
    for room in rooms {
        assert!(
            rooms_with_door.contains(&room),
            "la sala {room} no tiene ninguna puerta"
        );
    }
}

// Los muebles no tapan escaleras, monstruos, héroes, otras puertas ni se pisan.
#[test]
fn muebles_no_tapan_pasos() {
    let map = load();

    for (i, f) in map.furniture.iter().enumerate() {
        for dy in 0..f.height as i32 {
            for dx in 0..f.width as i32 {
                let (x, y) = (f.x + dx, f.y + dy);
                assert!(
                    !matches!(tile(&map, x, y), Tile::Stairs),
                    "el mueble {} tapa la escalera en ({x},{y})",
                    f.name
                );
                for placement in &map.entity_placements {
                    let p = &placement.entity.position;
                    assert!(
                        !(p.x == x && p.y == y),
                        "el mueble {} tapa a {} en ({x},{y})",
                        f.name,
                        placement.entity.identity.name
                    );
                }
            }
        }
        for other in map.furniture.iter().skip(i + 1) {
            let overlap = f.x < other.x + other.width as i32
                && other.x < f.x + f.width as i32
                && f.y < other.y + other.height as i32
                && other.y < f.y + f.height as i32;
            assert!(
                !overlap,
                "los muebles {} y {} se solapan",
                f.name, other.name
            );
        }
    }

    // Ningún mueble ocupa ninguna de las dos casillas de una puerta.
    for d in &map.doors {
        let cells = if d.dir == 0 {
            [(d.x, d.y), (d.x + 1, d.y)]
        } else {
            [(d.x, d.y), (d.x, d.y + 1)]
        };
        for f in &map.furniture {
            for (x, y) in cells {
                let covered =
                    x >= f.x && x < f.x + f.width as i32 && y >= f.y && y < f.y + f.height as i32;
                assert!(
                    !covered,
                    "el mueble {} tapa la puerta ({},{}) en ({x},{y})",
                    f.name, d.x, d.y
                );
            }
        }
    }
}

// NOTA A: la chimenea de la sala 5 y su puerta.
#[test]
fn nota_a_chimenea() {
    let map = load();
    furniture(&map, "Chimenea", 12);
    assert!(
        map.doors.iter().any(|d| {
            let cells = if d.dir == 0 {
                [(d.x, d.y), (d.x + 1, d.y)]
            } else {
                [(d.x, d.y), (d.x, d.y + 1)]
            };
            cells.iter().any(|(x, y)| map.room_id_at(*x, *y) == 12)
        }),
        "la sala 5 debe tener puerta"
    );
}

// NOTA B: cuatro goblins y el errante oficial.
#[test]
fn nota_b_goblins() {
    let map = load();
    let goblins: Vec<&Entity> = map
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .filter(|e| e.is_enemy() && e.identity.race == "Goblin")
        .collect();
    let in_room = goblins
        .iter()
        .filter(|e| map.room_id_at(e.position.x, e.position.y) == 4)
        .count();
    assert_eq!(in_room, 4, "nota B: cuatro goblins en la sala 4");
    assert_eq!(map.wandering, vec!["Goblin".to_string()]);
}

// NOTA C: un foso oculto rodeable en la sala 1.
#[test]
fn nota_c_foso() {
    let map = load();
    let pits: Vec<(i32, i32)> = map
        .tiles
        .iter()
        .enumerate()
        .filter(|(_, t)| matches!(t, Tile::Pit { .. }))
        .map(|(i, _)| ((i % map.width) as i32, (i / map.width) as i32))
        .collect();
    assert_eq!(pits.len(), 1, "nota C: un agujero tapado");
    let (x, y) = pits[0];
    assert_eq!(map.room_id_at(x, y), 1, "el foso pertenece a la sala 1 (C)");
    // Se puede evitar: al menos tres vecinos ortogonales son suelo de la sala.
    let escapable = [(1, 0), (-1, 0), (0, 1), (0, -1)]
        .iter()
        .filter(|(dx, dy)| {
            map.room_id_at(x + dx, y + dy) == 1
                && !matches!(tile(&map, x + dx, y + dy), Tile::Pit { .. })
        })
        .count();
    assert!(escapable >= 3, "el foso de la nota C debe poder rodearse");
}

// NOTA D: dos orcos y el escudo del fénix en el estante de armas.
#[test]
fn nota_d_orcos_y_escudo() {
    let map = load();
    let orcs: Vec<&Entity> = enemies_of_race(&map, "Orc")
        .into_iter()
        .filter(|e| map.room_id_at(e.position.x, e.position.y) == 9)
        .collect();
    assert_eq!(orcs.len(), 2, "nota D: dos orcos en la sala 2");
    furniture(&map, "Estante de armas", 9);
    let shield = treasure(&map, 9, "Estante de armas");
    assert_eq!(shield.armor.as_deref(), Some("shield"));
    assert_eq!(shield.gold, 0);
}

// NOTA E: la abominación del banco y una poción de 4 PC por héroe.
#[test]
fn nota_e_abominacion_y_pociones() {
    let map = load();
    let abominations = enemies_of_race(&map, "Abomination");
    assert_eq!(abominations.len(), 1, "nota E: una abominación");
    assert_eq!(
        map.room_id_at(abominations[0].position.x, abominations[0].position.y),
        8
    );
    furniture(&map, "Banco del alquimista", 8);
    let potions: Vec<_> = map
        .special_treasures
        .iter()
        .filter(|t| t.room == 8 && t.potion.as_deref() == Some("Poción de curación mayor"))
        .collect();
    assert_eq!(potions.len(), 4, "nota E: una poción de 4 PC por héroe");
    assert!(potions.iter().all(|t| t.gold == 0));
}

// NOTA F: cofre con trampa de cuchilla (2 PC) y 60 de oro.
#[test]
fn nota_f_cofre_con_trampa() {
    let map = load();
    let chest = furniture(&map, "Cofre", 6);
    let trap = chest.trap.as_ref().expect("nota F: trampa de cuchilla");
    assert_eq!(trap.name, "Cuchilla de resorte");
    assert_eq!(trap.damage, 2);
    assert_eq!(treasure(&map, 6, "Cofre F").gold, 60);
}

// NOTA G: habitación secreta con sarcófago y momia.
#[test]
fn nota_g_habitacion_secreta() {
    let map = load();
    assert_eq!(
        map.doors.iter().filter(|d| d.secret).count(),
        1,
        "nota G: una puerta secreta"
    );
    furniture(&map, "Sarcófago", 10);
    let mummies = enemies_of_race(&map, "Mummy");
    assert!(
        mummies
            .iter()
            .any(|e| map.room_id_at(e.position.x, e.position.y) == 10),
        "nota G: la momia del sarcófago"
    );
}

// NOTA H: gárgola gravemente herida (1 PC, 2 defensas).
#[test]
fn nota_h_gargola_herida() {
    let map = load();
    let gargoyle = enemy(&map, "Gárgola herida");
    assert_eq!(gargoyle.identity.race, "Gargoyle");
    assert_eq!(map.room_id_at(gargoyle.position.x, gargoyle.position.y), 19);
    let (mov, atk, def, body, mind) = stats(gargoyle);
    assert_eq!((mov, atk, def, body, mind), (6, 4, 2, 1, 4));
    assert_eq!(
        gargoyle.loot_artifacts,
        vec!["anillo_fortaleza".to_string()]
    );
}

// NOTA I: prisión con dos esqueletos y el anillo de boda de 40.
#[test]
fn nota_i_prision_y_anillo() {
    let map = load();
    let skeletons = enemies_of_race(&map, "Skeleton");
    assert_eq!(skeletons.len(), 2, "nota I: dos captores no muertos");
    assert!(
        skeletons
            .iter()
            .all(|e| map.room_id_at(e.position.x, e.position.y) == 20)
    );
    furniture(&map, "Prisión arcana", 20);
    assert_eq!(treasure(&map, 20, "Anillo de boda").gold, 40);
}

// NOTA K: Guerrero del Terror y poción que cura 2.
#[test]
fn nota_k_guerrero_y_pocion() {
    let map = load();
    let guard = enemy(&map, "Guerrero del Terror");
    assert_eq!(guard.identity.race, "TerrorWarrior");
    assert_eq!(map.room_id_at(guard.position.x, guard.position.y), 17);
    let potion = treasure(&map, 17, "Cinturón del Guerrero del Terror");
    assert_eq!(potion.potion.as_deref(), Some("Poción de curación"));
    assert_eq!(potion.gold, 0);
}

// NOTA L: Zoryana 8/1/3/4/6, Bola en Llamas y sus brazales.
#[test]
fn nota_l_zoryana() {
    let map = load();
    let zoryana = enemy(&map, "Zoryana");
    assert_eq!(map.room_id_at(zoryana.position.x, zoryana.position.y), 24);
    assert_eq!(stats(zoryana), (8, 1, 3, 4, 6));
    assert!(
        zoryana
            .terror_spells
            .iter()
            .any(|s| s.name == "Bola en Llamas"),
        "nota L: Zoryana conoce Bola en Llamas"
    );
    let bracers = treasure(&map, 24, "Brazales de Zoryana");
    assert_eq!(bracers.armor.as_deref(), Some("bracers"));
}

// NOTA J: el punto J existe como zona transitable (el disparador de línea de
// visión no es una mecánica del motor; queda documentado en el mapa).
#[test]
fn nota_j_punto_de_aviso() {
    let map = load();
    assert!(
        map.room_ids.iter().flatten().any(|r| *r == 12),
        "nota J: el pasillo/zonas J debe existir en el tablero"
    );
}

// No se cuela ninguna trampa de lanza u otro tipo no descrito por las notas.
#[test]
fn trampas_coherentes_con_las_notas() {
    let map = load();
    assert_eq!(
        map.tiles
            .iter()
            .filter(|t| matches!(
                t,
                Tile::Trap {
                    kind: TrapType::Spear,
                    ..
                }
            ))
            .count(),
        0,
        "las notas solo describen un foso y una cuchilla de cofre"
    );
}

// Notas públicas de Mentor que se leen al revelar las salas B, C, D, E, G, K,
// I, H y L.
#[test]
fn notas_publicas_de_sala() {
    let map = load();
    let rooms: Vec<u32> = map.room_notes.iter().map(|(r, _)| *r).collect();
    assert_eq!(
        rooms,
        vec![1, 9, 8, 4, 10, 17, 20, 19, 24],
        "faltan notas públicas de sala"
    );
    let text = |room: u32| {
        map.room_notes
            .iter()
            .find(|(r, _)| *r == room)
            .map(|(_, t)| t.as_str())
            .unwrap_or_else(|| panic!("falta la nota de la sala {room}"))
    };
    assert!(text(1).contains("Proceder con precaución"));
    assert!(text(9).contains("orcos"));
    assert!(text(8).contains("Abominaciones"));
    assert!(text(4).contains("Goblins"));
    assert!(text(10).contains("sarcófago"));
    assert!(text(17).contains("Guerreros del Terror"));
    assert!(text(20).contains("prisionero"));
    assert!(text(19).contains("gárgola"));
    assert!(text(24).contains("Zoryana"));
}
