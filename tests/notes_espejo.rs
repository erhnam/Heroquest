//! Comprobaciones de las NOTAS A-K del Libro de Misiones de
//! *La Maga del Espejo* (`maps/espejo`).
//!
//! Cada test carga el mapa y verifica lo que la nota describe: tesoros,
//! objetos, trampas, estadísticas de jefes y reglas especiales. Las notas que
//! el formato no puede representar quedan documentadas en los propios mapas
//! (`maps/espejo/misionNN.txt`) y no se comprueban aquí.

use rolegame::entity::{Entity, EntityType};
use rolegame::game::Board;
use rolegame::map::{Map, Tile};

fn load(n: u32) -> Map {
    let path = format!("maps/espejo/mision{n:02}.txt");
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
fn enlaces_y_salidas_transitables() {
    for n in 1..=10 {
        let map = load(n);
        if let Some((x, y)) = map.exit {
            assert!(
                map.is_walkable(x, y),
                "misión {n}: la salida ({x}, {y}) no es transitable"
            );
        }
        for t in &map.trapdoors {
            assert!(
                map.is_walkable(t.ax, t.ay) && map.is_walkable(t.bx, t.by),
                "misión {n}: trampilla sobre casilla no transitable"
            );
            assert_eq!(
                map.trapdoor_at(t.ax, t.ay),
                Some((t.bx, t.by)),
                "misión {n}: trampilla no recíproca"
            );
        }
        for t in &map.tunnels {
            assert!(
                map.is_walkable(t.ax, t.ay) && map.is_walkable(t.bx, t.by),
                "misión {n}: túnel sobre casilla no transitable"
            );
        }
    }
}

#[test]
fn muebles_no_tapan_puertas_escaleras_ni_entidades() {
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
                let (bx, by) = Map::edge_neighbor(d.x, d.y, d.dir);
                for (x, y) in [(d.x, d.y), (bx, by)] {
                    assert!(
                        !f.covers(x, y),
                        "misión {n}: el mueble {} tapa la puerta ({x}, {y})",
                        f.name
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
                assert!(
                    !f.covers(p.entity.position.x, p.entity.position.y),
                    "misión {n}: el mueble {} tapa a una entidad",
                    f.name
                );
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

#[test]
fn puertas_en_bordes_validos() {
    for n in 1..=10 {
        let map = load(n);
        for d in &map.doors {
            let (bx, by) = Map::edge_neighbor(d.x, d.y, d.dir);
            let a = map
                .tile_at(d.x, d.y)
                .unwrap_or_else(|| panic!("misión {n}: puerta fuera del tablero"));
            let b = map
                .tile_at(bx, by)
                .unwrap_or_else(|| panic!("misión {n}: puerta fuera del tablero"));
            assert!(
                !matches!(a, Tile::Wall) || !matches!(b, Tile::Wall),
                "misión {n}: puerta entre muros en ({}, {})",
                d.x,
                d.y
            );
        }
    }
}

#[test]
fn escaleras_en_suelo() {
    for n in 1..=10 {
        let map = load(n);
        let mut stairs = 0;
        for y in 0..map.height as i32 {
            for x in 0..map.width as i32 {
                if map.is_stairs(x, y) {
                    stairs += 1;
                    assert!(
                        !matches!(map.tile_at(x, y), Some(Tile::Wall) | Some(Tile::Blocked)),
                        "misión {n}: escalera sobre muro en ({x}, {y})"
                    );
                }
            }
        }
        let _ = stairs;
    }
}

// ---------------------------------------------------------------------------
// Misiones 1-3: pruebas en solitario de la elfa
// ---------------------------------------------------------------------------

// 1. A trampillas conectadas; B Elixir de Vida en Bibliotecas; C monstruos
// inertes; D cofre con trampa + Espada Soberana en la Tumba; E Brazaletes.
#[test]
fn m01_notas() {
    let map = load(1);
    assert_eq!(map.wandering, vec!["Mummy".to_string()]);
    assert!(count_pits(&map) >= 2, "nota A: dos trampillas/fosos");
    assert_eq!(map.trapdoors.len(), 1, "nota A: trampillas enlazadas");
    assert_eq!(
        (map.trapdoors[0].ax, map.trapdoors[0].ay),
        (9, 11),
        "nota A: primera trampilla"
    );
    assert_eq!(
        map.exit, None,
        "sin [EXIT]: la Puerta de Hierro junto al inicio permitiría escapar sin la espada"
    );
    assert_eq!(
        treasure(&map, 12, "Cofre B").potion.as_deref(),
        Some("Elixir de Vida"),
        "nota B: Elixir de Vida"
    );
    assert_eq!(
        treasure(&map, 23, "Tumba D").weapon.as_deref(),
        Some("Espada larga"),
        "nota D: Espada Soberana modelada como espada larga"
    );
    assert_eq!(
        treasure(&map, 20, "Cofre E2").artifact.as_deref(),
        Some("brazaletes_elficos"),
        "nota E: Brazaletes Élficos"
    );
}

// 2. A 300 oro; B Yelmo Protector; C Poción Curativa; D 200 oro y los
// palaciegos. Errantes: 2 Orcos.
#[test]
fn m02_notas() {
    let map = load(2);
    assert_eq!(treasure(&map, 9, "Cofre A").gold, 300);
    assert_eq!(
        treasure(&map, 8, "Cofre B").armor.as_deref(),
        Some("helmet")
    );
    assert_eq!(
        treasure(&map, 8, "Biblioteca C").potion.as_deref(),
        Some("Poción curativa")
    );
    assert_eq!(treasure(&map, 9, "Cofre D").gold, 200);
    assert_eq!(
        map.exit, None,
        "sin [EXIT]: la escalera junto al inicio permitiría volver sin los palaciegos"
    );
    let palaciegos = map
        .entity_placements
        .iter()
        .filter(|p| p.entity.is_npc() && p.declared_room == 9)
        .count();
    assert_eq!(palaciegos, 2, "nota D: dos palaciegos PNJ");
    assert_eq!(map.wandering.len(), 2, "nota final: 2 Orcos errantes");
}

// 3. A nota de la mesa; B trampillas; C 200 oro con aguja; D poción en la
// Biblioteca; E libro de oro + arma del Estante; F 300 oro con trampa.
#[test]
fn m03_notas() {
    let map = load(3);
    // El motor usa Goblin por defecto si el mapa no trae tabla de errantes;
    // la misión 3 no tiene errantes, así que solo se documenta en el mapa.
    assert_eq!(treasure(&map, 3, "Cofre C").gold, 200);
    assert_eq!(
        treasure(&map, 3, "Biblioteca D").potion.as_deref(),
        Some("Poción curativa")
    );
    assert_eq!(
        treasure(&map, 3, "Estante de armas E").weapon.as_deref(),
        Some("Espada larga")
    );
    assert_eq!(treasure(&map, 3, "Cofre F").gold, 300);
    assert!(furniture(&map, "Cofre", 3).trap.is_some(), "nota C: trampa");
    assert!(count_pits(&map) >= 2, "nota B: dos trampillas");
    assert_eq!(map.trapdoors.len(), 1, "nota B: trampillas enlazadas");
    assert_eq!(
        (map.trapdoors[0].ax, map.trapdoors[0].ay),
        (24, 10),
        "nota B: primera trampilla"
    );
    assert_eq!(
        map.exit, None,
        "sin [EXIT]: la Puerta de Hierro junto al inicio permitiría escapar sin el libro"
    );
    assert_eq!(
        map.doors.iter().filter(|d| d.secret).count(),
        1,
        "nota E: puerta secreta tras la Biblioteca"
    );
}

// ---------------------------------------------------------------------------
// Misiones 4-10: campaña grupal
// ---------------------------------------------------------------------------

// 4. A puerta con trampa y Rastrillo; B Prospector tras el Rastrillo;
// C 800 oro + Pergamino Hechizado; D armas oxidadas.
#[test]
fn m04_notas() {
    let map = load(4);
    assert_eq!(treasure(&map, 6, "Cofre C").gold, 800);
    assert_eq!(
        treasure(&map, 6, "Pergamino Hechizado").artifact.as_deref(),
        Some("pergamino_hechizado")
    );
    assert_eq!(map.wandering.len(), 2, "2 Guerreros del Terror errantes");
    assert!(map.doors.iter().any(|d| d.x == 26 && d.y == 9));
    assert_eq!(map.exit, Some((26, 9)), "salida por la puerta de madera");
}

// 5. Gran Alquimista 8/3/3/4/4 con Terror; B Llave de Cobre + Botas;
// C 2 pociones + 750; D Prospector tras Rastrillo. Errantes: 3 Zombis.
#[test]
fn m05_notas() {
    let map = load(5);
    let alq = enemy(&map, "Gran Alquimista");
    assert_eq!(stats(alq), (8, 3, 3, 4, 4));
    assert!(!alq.terror_spells.is_empty());
    assert_eq!(
        treasure(&map, 12, "Cofre B").artifact.as_deref(),
        Some("botas_elficas")
    );
    assert_eq!(treasure(&map, 12, "Cofre C").gold, 750);
    assert_eq!(
        treasure(&map, 12, "Poción curativa").potion.as_deref(),
        Some("Poción curativa")
    );
    let prospector = map
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .find(|e| e.name() == "Prospector")
        .expect("falta el Prospector");
    assert!(prospector.is_npc(), "el Prospector es un PNJ rescatable");
    assert_eq!(map.wandering, vec!["Zombie"; 3]);
    assert!(furniture(&map, "Cofre", 12).trap.is_some(), "nota B: dardo");
    assert_eq!(map.exit, Some((12, 1)), "salida por la puerta de madera");
}

// 6. A 2 pociones; B cofres con trampa, 1000 oro y Báculo Ancestral;
// C Tormuk 8/4/4/6/6; D Arqueros Elfos aliados (no automatizable).
#[test]
fn m06_notas() {
    let map = load(6);
    assert_eq!(enemy(&map, "Tormuk").identity.race, "ChaosSorcerer");
    assert_eq!(stats(enemy(&map, "Tormuk")), (8, 4, 4, 6, 6));
    assert!(!enemy(&map, "Tormuk").terror_spells.is_empty());
    assert_eq!(treasure(&map, 10, "Cofre B").gold, 1000);
    assert_eq!(
        treasure(&map, 10, "Báculo Ancestral").artifact.as_deref(),
        Some("baculo_ancestral")
    );
    assert_eq!(map.wandering, vec!["Abomination".to_string()]);
    assert!(
        furniture(&map, "Cofre", 10).trap.is_some(),
        "nota B: trampa"
    );
    assert_eq!(map.exit, Some((26, 5)), "salida por la puerta de madera");
}

// 7. A empiezan en la Escalera; B 6550 oro con gas; C herramientas + llave;
// D Rastrillo; E pociones; F trampilla; G Esfera Celestial; H 500 oro.
#[test]
fn m07_notas() {
    let map = load(7);
    assert_eq!(treasure(&map, 19, "Cofre B").gold, 6550);
    assert_eq!(
        treasure(&map, 20, "Esfera Celestial").artifact.as_deref(),
        Some("esfera_celestial")
    );
    assert_eq!(treasure(&map, 7, "Cofre H").gold, 500);
    assert_eq!(
        treasure(&map, 20, "Estante de armas C")
            .equipment
            .as_deref(),
        Some("tools"),
        "nota C: Juego de Herramientas"
    );
    assert_eq!(
        treasure(&map, 20, "Llave de Cobre C").gold,
        0,
        "nota C: Llave de Cobre"
    );
    assert_eq!(map.wandering, vec!["Abomination".to_string()]);
    assert!(furniture(&map, "Cofre", 19).trap.is_some(), "nota B: gas");
    assert_eq!(map.exit, Some((12, 18)), "salida por la segunda escalera");
    assert_eq!(map.trapdoors.len(), 1, "nota F: trampilla enlazada");
    assert_eq!(
        (
            map.trapdoors[0].ax,
            map.trapdoors[0].ay,
            map.trapdoors[0].bx,
            map.trapdoors[0].by
        ),
        (17, 2, 13, 13),
        "nota F: las dos trampillas del plano"
    );
}

// 8. A empiezan en la Escalera; B 500 oro + Varita de Hueso; C Gárgola con
// Terror y Arenas Movedizas; D 900 oro + Poción Heroica; E siguiente nivel.
#[test]
fn m08_notas() {
    let map = load(8);
    assert_eq!(treasure(&map, 13, "Cofre B").gold, 500);
    assert_eq!(
        treasure(&map, 13, "Varita de Hueso").artifact.as_deref(),
        Some("varita_hueso")
    );
    assert_eq!(enemy(&map, "Gárgola").identity.race, "Gargoyle");
    assert!(!enemy(&map, "Gárgola").terror_spells.is_empty());
    assert_eq!(treasure(&map, 20, "Cofre D").gold, 900);
    assert_eq!(
        treasure(&map, 17, "Cofre D bis").potion.as_deref(),
        Some("Poción heroica")
    );
    assert_eq!(map.wandering, vec!["TerrorWarrior".to_string()]);
    assert!(count_pits(&map) >= 1, "nota C: Arenas Movedizas como foso");
    assert_eq!(map.exit, Some((3, 10)), "salida por la segunda escalera");
}

// 9. A Llave de Cobre; B espejo ESP; C Poción de Velocidad; D Poción de
// Visión; E trampilla a K; F Sanctasanctórum (Misión 10).
#[test]
fn m09_notas() {
    let map = load(9);
    assert_eq!(
        treasure(&map, 14, "Banco del alquimista C")
            .potion
            .as_deref(),
        Some("Poción de velocidad")
    );
    assert_eq!(
        treasure(&map, 14, "Biblioteca D").potion.as_deref(),
        Some("Poción de Visión")
    );
    assert_eq!(map.wandering.len(), 2, "2 Guerreros del Terror errantes");
    assert!(treasure(&map, 4, "Llave de Cobre").gold == 0);
    assert!(count_pits(&map) >= 1, "nota E: trampilla como foso");
    assert_eq!(map.exit, None, "la misión doble continúa: no hay salida");
    assert_eq!(map.room_notes.len(), 1, "nota B: el espejo se describe");
    assert_eq!(map.room_notes[0].0, 4, "nota B: sala del espejo");
}

// 10. G Princesa + Rastrillo; H Gran Rubí 800; I aguja + Poción de
// Velocidad; J Arco Élfico de la Venganza; K trampilla a E.
#[test]
fn m10_notas() {
    let map = load(10);
    let sinestra = enemy(&map, "Sinestra");
    assert_eq!(sinestra.identity.race, "ChaosSorcerer");
    assert_eq!(stats(sinestra), (8, 4, 4, 4, 9));
    assert!(!sinestra.terror_spells.is_empty());
    assert_eq!(treasure(&map, 23, "Cofre H").gold, 800);
    assert_eq!(
        treasure(&map, 16, "Espejo J").potion.as_deref(),
        Some("Poción de velocidad")
    );
    assert_eq!(
        treasure(&map, 16, "Arco Élfico de la Venganza")
            .weapon
            .as_deref(),
        Some("Arco Élfico de la Venganza")
    );
    assert_eq!(map.wandering.len(), 2, "2 Guerreros del Terror errantes");
    assert!(count_pits(&map) >= 1, "nota K: trampilla como foso");
    assert_eq!(map.exit, None, "derrotar a Sinestra es el objetivo");
    assert_eq!(map.room_notes.len(), 1, "nota G: la celda de la Princesa");
    let princesa = map
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .find(|e| e.name() == "Princesa Millandriell")
        .expect("falta la Princesa Millandriell");
    assert!(
        princesa.is_npc(),
        "la Princesa es un PNJ rescatable, no un enemigo"
    );
    assert_eq!(map.room_notes[0].0, 4, "nota G: sala del Rastrillo");
}

#[test]
fn m01_m03_sin_salida_no_se_ganan_al_inicio() {
    // Las puertas de hierro y la escalera de estas misiones están junto al
    // despliegue: sin [EXIT], el motor exige limpiar la misión.
    for n in [1, 2, 3] {
        let map = load(n);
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
