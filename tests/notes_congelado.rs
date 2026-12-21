//! Comprobaciones de las NOTAS del Libro de Misiones de
//! *El Horror Congelado* (`maps/congelado`).
//!
//! Cada test carga el mapa y verifica lo que la nota describe: tesoros,
//! objetos, trampas, estadísticas de jefes y reglas especiales. Las notas que
//! el formato no puede representar quedan documentadas en los propios mapas
//! (`maps/congelado/misionNN.txt`) y no se comprueban aquí.

use std::collections::HashSet;

use rolegame::entity::Entity;
use rolegame::game::Board;
use rolegame::map::{Furniture, Map, Tile, TrapType};

fn load(n: u32) -> Map {
    let path = format!("maps/congelado/mision{n:02}.txt");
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

fn treasure_with(
    map: &Map,
    room: u32,
    f: impl Fn(&rolegame::map::SpecialTreasure) -> bool,
) -> &rolegame::map::SpecialTreasure {
    map.special_treasures
        .iter()
        .find(|t| t.room == room && f(t))
        .unwrap_or_else(|| panic!("falta el tesoro especial de la sala {room}"))
}

fn furniture<'a>(map: &'a Map, name: &str, room: u32) -> &'a Furniture {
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

fn tile(map: &Map, x: i32, y: i32) -> Tile {
    map.tiles[y as usize * map.width + x as usize]
}

fn weapon_name(entity: &Entity) -> Option<&str> {
    entity.loot_weapon.as_ref().map(|w| w.name.as_str())
}

/// Cada sala con casillas propias debe tener al menos una puerta de borde que
/// la conecte con otra región.
fn assert_every_room_has_door(map: &Map, n: u32) {
    let mut served = HashSet::new();
    for d in &map.doors {
        let (ax, ay) = (d.x, d.y);
        let (bx, by) = Map::edge_neighbor(ax, ay, d.dir);
        if bx < 0 || by < 0 || bx >= map.width as i32 || by >= map.height as i32 {
            continue;
        }
        let ra = map.room_ids[ay as usize][ax as usize];
        let rb = map.room_ids[by as usize][bx as usize];
        if ra != rb {
            if ra != 0 {
                served.insert(ra);
            }
            if rb != 0 {
                served.insert(rb);
            }
        }
    }
    let mut rooms = HashSet::new();
    for row in &map.room_ids {
        for &r in row {
            if r != 0 {
                rooms.insert(r);
            }
        }
    }
    for room in rooms {
        assert!(
            served.contains(&room),
            "misión {n}: la sala {room} no tiene puerta de borde"
        );
    }
}

/// Comprobaciones comunes a las diez misiones.
#[test]
fn mapas_coherentes() {
    for n in 1..=10 {
        let map = load(n);
        let heroes = map
            .entity_placements
            .iter()
            .filter(|p| p.entity.is_hero())
            .count();
        assert_eq!(heroes, 4, "la misión {n} debe tener 4 héroes");
        assert_eq!(map.width, 28, "la misión {n} debe medir 28 de ancho");
        assert_eq!(map.height, 21, "la misión {n} debe medir 21 de alto");
        assert!(map.intro.as_deref().is_some_and(|s| !s.is_empty()));
        let stairs = map
            .tiles
            .iter()
            .filter(|t| matches!(t, Tile::Stairs))
            .count();
        assert!(
            stairs == 0 || stairs == 4,
            "la misión {n} debe tener una escalera de salida 2×2 (o ninguna si entra por puerta)"
        );
        assert_every_room_has_door(&map, n);

        // Los muebles no pueden tapar muros, escaleras, trampas, fosos ni
        // las casillas de acceso a una puerta.
        for f in &map.furniture {
            for y in f.y..f.y + f.height as i32 {
                for x in f.x..f.x + f.width as i32 {
                    let t = tile(&map, x, y);
                    assert!(
                        !matches!(t, Tile::Wall | Tile::Blocked),
                        "misión {n}: el mueble {} tapa un muro en ({x},{y})",
                        f.name
                    );
                    assert!(
                        !matches!(t, Tile::Stairs),
                        "misión {n}: el mueble {} tapa la escalera en ({x},{y})",
                        f.name
                    );
                    assert!(
                        !matches!(t, Tile::Trap { .. } | Tile::Pit { .. }),
                        "misión {n}: el mueble {} tapa una trampa/foso en ({x},{y})",
                        f.name
                    );
                    for d in &map.doors {
                        let (ex, ey) = Map::edge_neighbor(d.x, d.y, d.dir);
                        assert!(
                            !(f.covers(d.x, d.y) || f.covers(ex, ey)),
                            "misión {n}: el mueble {} tapa la puerta ({},{})",
                            f.name,
                            d.x,
                            d.y
                        );
                    }
                }
            }
        }

        // Todas las puertas conectan dos casillas transitables.
        for d in &map.doors {
            let (ax, ay) = (d.x, d.y);
            let (bx, by) = Map::edge_neighbor(ax, ay, d.dir);
            assert!(
                !matches!(tile(&map, ax, ay), Tile::Wall | Tile::Blocked),
                "misión {n}: puerta sobre muro en ({ax},{ay})"
            );
            assert!(
                !matches!(tile(&map, bx, by), Tile::Wall | Tile::Blocked),
                "misión {n}: puerta sobre muro en ({bx},{by})"
            );
        }

        // La salida y los enlaces deben estar sobre casillas transitables y ser
        // recíprocos.
        if let Some((x, y)) = map.exit {
            assert!(
                map.is_walkable(x, y),
                "misión {n}: la salida ({x},{y}) no es transitable"
            );
        }
        for t in &map.tunnels {
            assert!(
                map.is_walkable(t.ax, t.ay) && map.is_walkable(t.bx, t.by),
                "misión {n}: túnel sobre casilla no transitable"
            );
            assert_eq!(
                map.tunnel_at(t.ax, t.ay),
                Some((t.bx, t.by)),
                "misión {n}: túnel no recíproco"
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

        // Los héroes empiezan en una casilla transitable y ninguna entidad
        // queda dentro de la huella de un mueble.
        for p in &map.entity_placements {
            let (x, y) = (p.entity.position.x, p.entity.position.y);
            if p.entity.is_hero() {
                assert!(
                    !matches!(
                        tile(&map, x, y),
                        Tile::Wall | Tile::Blocked | Tile::Pit { .. }
                    ),
                    "misión {n}: héroe sobre casilla no transitable"
                );
            }
            for f in &map.furniture {
                assert!(
                    !f.covers(x, y),
                    "misión {n}: entidad sobre el mueble {} en ({x},{y})",
                    f.name
                );
            }
        }
    }
}

// 1. El Paso de Xanon: A cofre de 75; B Ballestero inmóvil que rinde la
// Ballesta; C Escudo en la Tumba; D Espada Larga en el Estante. Errantes:
// 2 Esqueletos. Los tres primeros mapas son en solitario en el libro, pero el
// motor exige los cuatro héroes del grupo.
#[test]
fn m01_notas() {
    let map = load(1);
    assert_eq!(treasure(&map, 9, "Cofre A").gold, 75, "nota A");
    let ballestero = enemy(&map, "Ballestero");
    assert_eq!(stats(ballestero), (6, 3, 3, 2, 2), "nota B");
    assert_eq!(weapon_name(ballestero), Some("Ballesta"), "nota B");
    assert_eq!(
        treasure(&map, 20, "Tumba C").armor.as_deref(),
        Some("shield"),
        "nota C"
    );
    assert_eq!(
        treasure(&map, 17, "Estante D").weapon.as_deref(),
        Some("Espada larga"),
        "nota D"
    );
    assert_eq!(count_traps(&map, TrapType::SwingingAxe), 6, "hachas");
    assert_eq!(count_traps(&map, TrapType::Stalactite), 3, "estalactitas");
    assert_eq!(
        count_traps(&map, TrapType::WanderingMonster),
        3,
        "monstruos errantes"
    );
    assert_eq!(count_pits(&map), 1, "foso");
    assert_eq!(
        map.doors.iter().filter(|d| d.secret).count(),
        2,
        "puertas secretas del plano"
    );
    assert_eq!(map.exit, Some((26, 19)), "salida por la puerta de madera");
    assert!(
        map.tunnels.is_empty(),
        "la misión 1 no tiene túneles de hielo"
    );
    assert!(map.trapdoors.is_empty(), "la misión 1 no tiene trampillas");
    assert_eq!(
        map.wandering,
        vec!["Esqueleto".to_string(), "Esqueleto".to_string()]
    );
}

// 2. La Prueba de Hielo: A dos Túneles de Hielo conectados; B cofre vacío;
// C Poción de Calidez en la mesa; D 120 monedas; E Krag 7/5/5/4/3.
#[test]
fn m02_notas() {
    let map = load(2);
    assert_eq!(
        map.tunnels.len(),
        1,
        "nota A: dos túneles de hielo enlazados"
    );
    assert_eq!(treasure(&map, 3, "Cofre B").gold, 0, "nota B");
    assert!(
        treasure_with(&map, 1, |t| t.potion.is_some())
            .potion
            .is_some(),
        "nota C: Poción de Calidez (modelada como Poción curativa)"
    );
    assert_eq!(treasure(&map, 4, "Cofre D").gold, 120, "nota D");
    let krag = enemy(&map, "Krag");
    assert_eq!(stats(krag), (7, 5, 5, 4, 3), "nota E");
    assert_eq!(krag.identity.name, "Krag");
    assert_eq!(map.exit, None, "matar a Krag es el objetivo: no hay salida");
    assert_eq!(map.wandering, vec!["Goblin".to_string()]);
}

// 3. El Rescate: A Hacha en el Estante; B 70 monedas; C Yelmo; D cofre con
// Aguja Envenenada y 150 monedas; E Gothar atado al potro por dos Guerreros
// del Terror. Gothar 6/1/2/2/4.
#[test]
fn m03_notas() {
    let map = load(3);
    assert_eq!(
        treasure(&map, 5, "Estante A").weapon.as_deref(),
        Some("Hacha de Batalla"),
        "nota A"
    );
    assert_eq!(treasure(&map, 9, "Cofre B").gold, 70, "nota B");
    assert_eq!(
        treasure(&map, 19, "Cofre C").armor.as_deref(),
        Some("helmet"),
        "nota C"
    );
    let cofre = furniture(&map, "Cofre", 13);
    let trap = cofre.trap.as_ref().expect("nota D: trampa de aguja");
    assert!(trap.name.to_lowercase().contains("aguja"));
    assert_eq!(trap.damage, 1);
    assert_eq!(treasure(&map, 13, "Cofre D").gold, 150, "nota D");
    let gothar = map
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .find(|e| e.name() == "Gothar")
        .expect("falta Gothar");
    assert!(
        gothar.is_ally(),
        "Gothar es un aliado controlado, no un enemigo"
    );
    assert_eq!(stats(gothar), (6, 1, 2, 2, 4), "nota E");
    assert!(
        !gothar.dormant,
        "Gothar ya no se modela como estatua/enemigo inerte"
    );
    let terrors = map
        .entity_placements
        .iter()
        .filter(|p| p.entity.is_enemy() && p.entity.identity.race == "TerrorWarrior")
        .count();
    assert_eq!(terrors, 2, "nota E: dos Guerreros del Terror");
    assert_eq!(
        map.exit, None,
        "sin [EXIT]: la salida junto al inicio permitiría ganar sin rescatar a Gothar"
    );
    assert!(map.trapdoors.is_empty(), "la misión 3 no tiene trampillas");
    assert_eq!(map.wandering, vec!["Orco".to_string()]);
}

// 4. La Puerta Glacial: A Raquetas sobre la Tumba; B Gremlin enjaulado;
// C Pergamino en la Estantería; D cofre explosivo con 600; E cornisa de hielo.
#[test]
fn m04_notas() {
    let map = load(4);
    assert_eq!(
        treasure(&map, 4, "Tumba A").artifact.as_deref(),
        Some("raquetas_nieve"),
        "nota A: Raquetas de Nieve de Velocidad"
    );
    let gremlin = map
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .find(|e| e.is_enemy() && e.identity.name == "Gremlin de Hielo" && e.dormant)
        .expect("nota B: el Gremlin enjaulado");
    assert!(gremlin.dormant, "nota B: el Gremlin está enjaulado");
    assert!(
        treasure_with(&map, 13, |t| t.scroll.is_some())
            .scroll
            .is_some(),
        "nota C: Pergamino"
    );
    let cofre = furniture(&map, "Cofre", 15);
    let trap = cofre.trap.as_ref().expect("nota D: trampa explosiva");
    assert!(trap.name.to_lowercase().contains("explosiva"));
    assert_eq!(trap.damage, 2);
    assert_eq!(treasure(&map, 15, "Cofre D").gold, 600, "nota D");
    assert!(count_pits(&map) >= 4, "nota E: cornisa de hielo");
    assert_eq!(map.exit, Some((26, 1)), "salida por la puerta de madera");
    assert_eq!(
        map.room_notes.len(),
        1,
        "nota B: la jaula se describe al revelar la sala"
    );
    assert_eq!(map.room_notes[0].0, 21, "nota B: sala de la jaula");
    assert_eq!(map.wandering, vec!["Abominación".to_string()]);
}

// 5. Las Letales Profundidades: A Túneles de Hielo; B dos puertas que se
// cierran (no modelado); C puerta que aparece (no modelado); D 400 monedas y
// Pergamino; E Anillo de Calidez; F 2 Pociones; G Vilo 8/4/3/4/5.
#[test]
fn m05_notas() {
    let map = load(5);
    assert_eq!(map.tunnels.len(), 1, "nota A: dos túneles de hielo");
    assert_eq!(map.tunnels[0].ax, 21, "nota A: túnel de la Habitación A");
    assert_eq!(count_pits(&map), 0, "nota A: los túneles no son fosos");
    assert_eq!(map.exit, Some((26, 19)), "salida por la puerta de madera");
    assert_eq!(treasure(&map, 4, "Cofre D").gold, 400, "nota D");
    assert!(
        treasure_with(&map, 4, |t| t.scroll.is_some())
            .scroll
            .is_some(),
        "nota D: Pergamino"
    );
    assert_eq!(
        treasure(&map, 21, "Tumba E").artifact.as_deref(),
        Some("anillo_calidez"),
        "nota E: Anillo de Calidez"
    );
    let potions = map
        .special_treasures
        .iter()
        .filter(|t| t.room == 13 && t.potion.is_some())
        .count();
    assert_eq!(potions, 2, "nota F: dos Pociones Curativas");
    let vilo = enemy(&map, "Vilor");
    assert_eq!(stats(vilo), (8, 4, 3, 4, 5), "nota G");
    assert!(
        vilo.terror_spells
            .iter()
            .any(|s| s.name == "Rayo Mortífero"),
        "nota G: hechizos de Terror"
    );
    assert_eq!(map.wandering, vec!["Momia".to_string()]);
}

// 6. El Camino Congelado: A 120 + Espada Larga + Pergamino; B Coraza en el
// Estante; C 250 + Poción; D Ballesta + Gema de 300; E 2 Pergaminos;
// F cofre con gas tóxico; G cornisa de hielo.
#[test]
fn m06_notas() {
    let map = load(6);
    assert!(
        map.special_treasures
            .iter()
            .any(|t| t.room == 19 && t.gold == 120),
        "nota A: oro"
    );
    assert!(
        map.special_treasures
            .iter()
            .any(|t| t.room == 19 && t.weapon.as_deref() == Some("Espada larga")),
        "nota A: Espada Larga"
    );
    assert!(
        map.special_treasures
            .iter()
            .any(|t| t.room == 19 && t.scroll.is_some()),
        "nota A: Pergamino"
    );
    assert_eq!(
        treasure(&map, 26, "Estante B").armor.as_deref(),
        Some("plate"),
        "nota B"
    );
    let c = treasure(&map, 4, "Cofre C");
    assert_eq!(c.gold, 250, "nota C");
    assert!(c.potion.is_some(), "nota C: Poción");
    assert_eq!(
        treasure(&map, 7, "Estante D").weapon.as_deref(),
        Some("Ballesta"),
        "nota D"
    );
    assert_eq!(treasure(&map, 7, "Gema D").gold, 300, "nota D");
    let scrolls = map
        .special_treasures
        .iter()
        .filter(|t| t.room == 3 && t.scroll.is_some())
        .count();
    assert_eq!(scrolls, 2, "nota E");
    let cofre = furniture(&map, "Cofre", 19);
    let trap = cofre.trap.as_ref().expect("nota F: gas tóxico");
    assert!(trap.name.to_lowercase().contains("gas"));
    assert!(count_pits(&map) >= 4, "nota G: cornisa de hielo");
    assert_eq!(map.exit, Some((26, 19)), "salida por la puerta de madera");
    assert_eq!(map.wandering, vec!["Guerrero del Terror".to_string()]);
}

// 7. Los Salones de Kelvinos: A 500 en la Bóveda; B 2 Pociones; C Kelvinos
// 5/4/4/4/0; D Niebla Viviente (no modelada como combate).
#[test]
fn m07_notas() {
    let map = load(7);
    assert_eq!(treasure(&map, 26, "Cofre A").gold, 500, "nota A");
    let potions = map
        .special_treasures
        .iter()
        .filter(|t| t.room == 19 && t.potion.is_some())
        .count();
    assert_eq!(potions, 2, "nota B");
    let kelvinos = enemy(&map, "Kelvinos");
    assert_eq!(stats(kelvinos), (5, 4, 4, 4, 0), "nota C");
    assert_eq!(kelvinos.identity.name, "Kelvinos");
    assert!(furniture(&map, "Tumba", 8).room_id == 8, "nota D");
    assert_eq!(map.exit, Some((26, 19)), "salida por la puerta de madera");
    assert_eq!(
        map.room_notes.len(),
        1,
        "nota D: nota de la Niebla Viviente"
    );
    assert_eq!(map.room_notes[0].0, 8, "nota D: sala de la niebla");
    assert_eq!(map.wandering, vec!["Yeti".to_string()]);
}

// 8. La Búsqueda del Cetro: A/D/E túneles de hielo; B Pergamino; C cofre con
// Aguja Envenenada, 200 y 2 Pociones; F cornisa; G Cetro en la esquina.
#[test]
fn m08_notas() {
    let map = load(8);
    assert!(count_pits(&map) >= 4, "nota F: cornisa de hielo");
    assert_eq!(map.tunnels.len(), 3, "notas A/D/E: tres túneles de hielo");
    assert_eq!(map.exit, Some((26, 19)), "salida por la puerta de madera");
    assert!(
        treasure_with(&map, 24, |t| t.scroll.is_some())
            .scroll
            .is_some(),
        "nota B"
    );
    let cofre = furniture(&map, "Cofre", 26);
    let trap = cofre.trap.as_ref().expect("nota C: aguja envenenada");
    assert!(trap.name.to_lowercase().contains("aguja"));
    assert_eq!(trap.damage, 2);
    let c = treasure(&map, 26, "Cofre C");
    assert_eq!(c.gold, 200);
    assert_eq!(
        map.special_treasures
            .iter()
            .filter(|t| t.room == 26 && t.potion.is_some())
            .count(),
        2,
        "nota C: 2 Pociones"
    );
    assert_eq!(
        treasure(&map, 11, "Cetro G").artifact.as_deref(),
        Some("estrella"),
        "nota G: Cetro (objeto de misión)"
    );
    assert_eq!(map.wandering, vec!["Goblin".to_string()]);
}

// 9. El Corazón de Hielo: A Escalera de Caracol; B Niebla Viviente; C túneles;
// D cofre con 400 y 2 Pociones; E Pergamino y Poción; F Sede del Poder y
// Horror Congelado 8/5/4/6/4.
#[test]
fn m09_notas() {
    let map = load(9);
    let stairs = map
        .tiles
        .iter()
        .filter(|t| matches!(t, Tile::Stairs))
        .count();
    assert_eq!(stairs, 4, "nota A: escalera de caracol");
    assert_eq!(map.tunnels.len(), 1, "nota C: túneles de hielo");
    assert_eq!(count_pits(&map), 0, "nota C: los túneles no son fosos");
    assert_eq!(map.exit, None, "el objetivo es el Horror: no hay salida");
    let cofre = furniture(&map, "Cofre", 23);
    let trap = cofre.trap.as_ref().expect("nota D: cerradura explosiva");
    assert_eq!(trap.damage, 1);
    assert_eq!(treasure(&map, 23, "Cofre D").gold, 400, "nota D");
    assert_eq!(
        map.special_treasures
            .iter()
            .filter(|t| t.room == 23 && t.potion.is_some())
            .count(),
        2,
        "nota D: 2 Pociones"
    );
    assert!(
        treasure_with(&map, 8, |t| t.scroll.is_some())
            .scroll
            .is_some(),
        "nota E: Pergamino"
    );
    assert!(
        map.special_treasures
            .iter()
            .any(|t| t.room == 8 && t.potion.is_some()),
        "nota E: Poción"
    );
    let horror = enemy(&map, "Horror Congelado");
    assert_eq!(stats(horror), (8, 5, 4, 6, 4), "nota F");
    assert!(
        horror
            .terror_spells
            .iter()
            .any(|s| s.name == "Tormenta de Fuego")
    );
}

// 10. El Horror Congelado: G escalera de vuelta; H/I/L túneles; J Pergamino y
// 2 Pociones; K Llave de Cristal si fue robada; M cofre con Llave y Poción.
#[test]
fn m10_notas() {
    let map = load(10);
    let stairs = map
        .tiles
        .iter()
        .filter(|t| matches!(t, Tile::Stairs))
        .count();
    assert_eq!(stairs, 4, "nota G: escalera de vuelta a la misión 9");
    assert_eq!(map.tunnels.len(), 3, "notas H/I/L: túneles de hielo");
    assert_eq!(
        count_pits(&map),
        1,
        "Abismo Insondable: grieta en la sala 6; los túneles no son fosos"
    );
    assert!(matches!(
        map.tile_at(19, 8),
        Some(rolegame::map::Tile::Pit { .. })
    ));
    assert_eq!(
        map.exit, None,
        "matar al Horror es el objetivo: no hay salida"
    );
    assert!(
        treasure_with(&map, 3, |t| t.scroll.is_some())
            .scroll
            .is_some(),
        "nota J: Pergamino"
    );
    assert_eq!(
        map.special_treasures
            .iter()
            .filter(|t| t.room == 3 && t.potion.is_some())
            .count(),
        2,
        "nota J: 2 Pociones"
    );
    assert_eq!(
        treasure(&map, 26, "Tumba K").artifact.as_deref(),
        Some("estrella"),
        "nota K: Llave de Cristal"
    );
    let cofre = furniture(&map, "Cofre", 24);
    let trap = cofre.trap.as_ref().expect("nota M: aguja envenenada");
    assert!(trap.name.to_lowercase().contains("aguja"));
    assert_eq!(trap.damage, 2);
    assert_eq!(
        treasure(&map, 24, "Cofre M").artifact.as_deref(),
        Some("estrella"),
        "nota M: Llave de Cristal"
    );
    assert!(
        map.special_treasures
            .iter()
            .any(|t| t.room == 24 && t.potion.is_some()),
        "nota M: Poción"
    );
    let horror = enemy(&map, "Horror Congelado");
    assert_eq!(stats(horror), (8, 5, 4, 6, 4));
    assert_eq!(map.wandering, vec!["PolarWarbear".to_string()]);
}

#[test]
fn m03_sin_salida_no_se_gana_al_inicio() {
    // La salida de la escalera está a un paso del despliegue. Sin [EXIT], la
    // victoria exige limpiar la misión y volver a la escalera.
    let map = load(3);
    assert!(
        map.exit.is_none(),
        "M3 no debe tener [EXIT] junto al inicio"
    );
    let board = Board::new(map);
    assert!(
        board.kill_all,
        "M3 debe exigir derrotar a los monstruos antes de ganar"
    );
    assert!(
        board.return_to_stairs,
        "M3 debe exigir volver a la escalera"
    );
}
