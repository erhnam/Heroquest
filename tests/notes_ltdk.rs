//! Comprobaciones de las NOTAS A, B, C… del Libro de Misiones de
//! *La Torre de Kellar* (`maps/ltdk`).
//!
//! Cada test carga el mapa y verifica lo que la nota describe: tesoros,
//! objetos, trampas, estadísticas de jefes y reglas especiales. Las notas que
//! el formato no puede representar quedan documentadas en los propios mapas
//! (`maps/ltdk/misionNN.txt`) y no se comprueban aquí.

use rolegame::entity::Entity;
use rolegame::map::{Map, Tile, TrapType};

fn load(n: u32) -> Map {
    let path = format!("maps/ltdk/mision{n:02}.txt");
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

// 1. La Gran Puerta: A cofre vacío; B tres puertas secretas mágicas; C gárgola
// inerte que despierta al buscar el tesoro y cofre de 200 oro.
#[test]
fn m01_notas() {
    let map = load(1);
    assert_eq!(treasure(&map, 3, "Cofre A").gold, 0);
    assert_eq!(
        map.doors.iter().filter(|d| d.secret).count(),
        3,
        "nota B: tres puertas secretas"
    );
    let gargoyle = enemy(&map, "Gárgola");
    assert_eq!(gargoyle.identity.race, "Gargoyle");
    assert!(gargoyle.dormant, "nota C: empieza como estatua inerte");
    let trap = furniture(&map, "Cofre", 6)
        .trap
        .as_ref()
        .expect("trampa de la gárgola");
    assert!(trap.name.to_lowercase().contains("gárgola"));
    assert_eq!(trap.damage, 0, "la gárgola ataca, no hace daño de trampa");
    assert_eq!(treasure(&map, 6, "Cofre C").gold, 200);
    assert_eq!(map.wandering, vec!["Orco".to_string()]);
    assert_exit(&map, 14, 1);
}

// 2. Los Salones de los Guerreros: A cuatro Armaduras Encantadas (Guerreros
// del Terror; nota privada como [LABEL]); B Armería secreta con dos Dagas
// Mágicas Arrojadizas.
#[test]
fn m02_notas() {
    let map = load(2);
    let armors: Vec<&Entity> = map
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .filter(|e| e.is_enemy() && e.identity.race == "TerrorWarrior")
        .collect();
    assert_eq!(armors.len(), 4, "nota A: cuatro armaduras");
    assert!(armors.iter().all(|e| stats(e) == (7, 4, 4, 3, 3)));

    let daggers = map
        .special_treasures
        .iter()
        .filter(|t| t.room == 17 && t.weapon.as_deref() == Some("Daga Mágica Arrojadiza"))
        .count();
    assert_eq!(daggers, 2, "nota B: dos Dagas Mágicas Arrojadizas");
    assert!(
        map.room_notes.is_empty(),
        "la nota A es privada y no debe mostrarse como nota de sala"
    );
    assert!(
        map.labels
            .iter()
            .any(|l| l.text == "A" && l.x == 11 && l.y == 8),
        "la nota A privada debe quedar como letra de mentor"
    );
    assert_eq!(map.wandering, vec!["Abominación".to_string()]);
    assert_exit(&map, 4, 19);
}

// 3. El Pasaje en Espiral: A Gran Bola de Piedra (`@` en el formato);
// B trampas ocultas del pasillo; C puerta de salida falsa (no modelada);
// D escalera de caracol como salida.
#[test]
fn m03_notas() {
    let map = load(3);
    // Letras de plano visibles (A/B/C/D).
    for letter in ["A", "B", "C", "D"] {
        assert!(
            map.labels.iter().any(|l| l.text == letter),
            "falta la letra {letter}"
        );
    }
    // Nota A (Gran Bola de Piedra) no modelada: se documenta en el mapa.
    assert!(
        count_traps(&map, TrapType::Spear) >= 5,
        "nota B: faltan trampas de pasillo"
    );
    assert!(
        map.stairs().len() >= 4,
        "nota D: falta la escalera de caracol"
    );
    assert_eq!(map.wandering, vec!["Orco".to_string()]);
    assert_exit(&map, 8, 11);
}

// 4. La Forja de los Enanos: A orco que abre la puerta al morir; B abominación
// con Oxidación y ópalo de 100; C Anillo de Fuego (sin id propio); D forja
// dañina; E cofre con dardo y parte del mapa; F 300 monedas.
#[test]
fn m04_notas() {
    let map = load(4);
    assert_eq!(enemy(&map, "Orco de la puerta").identity.race, "Orc");

    let abomination = map
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .find(|e| {
            e.is_enemy()
                && e.identity.race == "Abomination"
                && e.terror_spells.iter().any(|s| s.name == "Oxidación")
        })
        .expect("abominación con Oxidación");
    assert_eq!(stats(abomination), (6, 4, 3, 2, 3));
    assert_eq!(treasure(&map, 15, "Ópalo de fuego bajo la mesa").gold, 100);

    assert_eq!(treasure(&map, 19, "Cofre del Anillo").gold, 0);
    assert_eq!(furniture(&map, "Cofre", 19).name, "Cofre");

    let trap = furniture(&map, "Cofre", 4)
        .trap
        .as_ref()
        .expect("dardo envenenado del cofre E");
    assert_eq!(trap.name, "Dardo envenenado");
    assert_eq!(trap.damage, 2);
    assert_eq!(
        treasure(&map, 4, "Parte del Mapa de Piedra (cofre E)").gold,
        0
    );
    assert_eq!(treasure(&map, 4, "Cofre de las 300 monedas").gold, 300);
    assert_eq!(furniture(&map, "Forja", 4).name, "Forja");
    assert_eq!(map.wandering, vec!["Abominación".to_string()]);
    assert_exit(&map, 15, 18);
}

// 5. El Panteón de los Reyes Enanos: A refuerzos por la Puerta de Hierro (no
// modelados); B un Zombi y cuatro Esqueletos de los Antiguos Reyes 6/3/4/2/0;
// C segunda parte del Mapa de Piedra.
#[test]
fn m05_notas() {
    let map = load(5);
    let zombies = map
        .entity_placements
        .iter()
        .filter(|p| p.entity.is_enemy() && p.entity.identity.race == "Zombie")
        .count();
    assert_eq!(zombies, 1, "nota B: un Zombi");
    let kings: Vec<&Entity> = map
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .filter(|e| e.is_enemy() && e.identity.name == "Esqueleto del Antiguo Rey")
        .collect();
    assert_eq!(kings.len(), 4, "nota B: cuatro esqueletos");
    assert!(kings.iter().all(|e| stats(e) == (6, 3, 4, 2, 0)));
    assert_eq!(treasure(&map, 4, "Cofre C").gold, 0);
    assert_eq!(map.wandering, vec!["Abominación".to_string()]);
    assert_exit(&map, 25, 19);
}

// 6. La Gran Ciudadela: A puerta sellada (no modelada); B dos Pociones
// Curativas; C parte del mapa, Pergamino y Daga; D Ballesta en la tumba;
// E Gragor 7/4/4/3/3 con cinco Hechizos de Terror.
#[test]
fn m06_notas() {
    let map = load(6);

    let potions = map
        .special_treasures
        .iter()
        .filter(|t| t.room == 7 && t.potion.as_deref() == Some("Poción curativa"))
        .count();
    assert_eq!(potions, 2, "nota B: dos Pociones Curativas");

    assert_eq!(treasure(&map, 12, "Cámara del Mapa").gold, 0);
    assert_eq!(
        treasure(&map, 12, "Pergamino de Hechizo (al azar)")
            .scroll
            .as_deref(),
        Some("Bola de Fuego")
    );
    assert_eq!(
        treasure(&map, 12, "Daga Mágica Arrojadiza")
            .weapon
            .as_deref(),
        Some("Daga Mágica Arrojadiza")
    );

    assert_eq!(
        treasure(&map, 11, "Tumba del gran Héroe").weapon.as_deref(),
        Some("Ballesta")
    );
    assert_eq!(furniture(&map, "Tumba real", 11).name, "Tumba real");

    let gragor = enemy(&map, "Gragor");
    assert_eq!(stats(gragor), (7, 4, 4, 3, 3));
    let spells: Vec<&str> = gragor
        .terror_spells
        .iter()
        .map(|s| s.name.as_str())
        .collect();
    for spell in [
        "Invocar Orcos",
        "Miedo",
        "Oxidación",
        "Bola en Llamas",
        "Rayo Mortífero",
    ] {
        assert!(spells.contains(&spell), "falta el hechizo {spell}");
    }
    assert_eq!(map.wandering, vec!["Abominación".to_string()]);
    assert_exit(&map, 14, 19);
}

// 7. El Pasaje del Este: A Ograk 7/4/4/3/3 y puertas secretas (movilidad no
// modelada); B puerta falsa (no modelada); C Elixir de Vida; D gárgola-estatua
// inerte; E última parte del mapa; F salida a la Mina.
#[test]
fn m07_notas() {
    let map = load(7);
    let ograk = enemy(&map, "Ograk");
    assert_eq!(ograk.identity.race, "Orc");
    assert_eq!(stats(ograk), (7, 4, 4, 3, 3));

    assert_eq!(treasure(&map, 10, "Elixir de Vida").gold, 0);
    assert_eq!(treasure(&map, 6, "Última parte del Mapa").gold, 0);
    assert_eq!(furniture(&map, "Cofre", 6).name, "Cofre");

    let statue = enemy(&map, "Gárgola de piedra");
    assert_eq!(statue.identity.race, "Gargoyle");
    assert!(statue.dormant, "nota D: estatua inerte");
    assert_eq!(map.wandering, vec!["Guerrero del Terror".to_string()]);
    assert_exit(&map, 25, 19);
}

// 8. La Mina de Belorn: A gárgola viva y tres cofres con gas venenoso de 200;
// B monstruos buscando oro; C Trampillas unidas con [TRAPDOOR]; D puerta
// hacia la Puerta Oriental.
#[test]
fn m08_notas() {
    let map = load(8);
    let gargoyle = enemy(&map, "Gárgola de la mina");
    assert_eq!(gargoyle.identity.race, "Gargoyle");
    assert!(!gargoyle.dormant, "nota A: está viva desde el principio");

    let traps: Vec<_> = map
        .furniture
        .iter()
        .filter(|f| f.room_id == 11 && f.name == "Cofre")
        .filter_map(|f| f.trap.as_ref())
        .collect();
    assert_eq!(traps.len(), 3, "nota A: tres cofres con trampa");
    assert!(
        traps
            .iter()
            .all(|t| t.name == "Gas venenoso" && t.damage == 2)
    );

    let gold: Vec<u32> = map
        .special_treasures
        .iter()
        .filter(|t| t.room == 11 && t.label.starts_with("Cofre de gas"))
        .map(|t| t.gold)
        .collect();
    assert_eq!(gold, vec![200, 200, 200]);

    assert_eq!(
        count_pits(&map),
        0,
        "las Trampillas ya no se modelan como fosos"
    );
    assert_eq!(map.trapdoors.len(), 1, "nota C: una pareja de Trampillas");
    let trapdoor = &map.trapdoors[0];
    assert_eq!((trapdoor.ax, trapdoor.ay), (2, 2));
    assert_eq!((trapdoor.bx, trapdoor.by), (2, 4));
    assert!(map.is_walkable(trapdoor.ax, trapdoor.ay));
    assert!(map.is_walkable(trapdoor.bx, trapdoor.by));
    assert!(map.tunnels.is_empty(), "la conexión daña: no es [TUNNEL]");
    assert_eq!(map.wandering, vec!["Abominación".to_string()]);
    assert_exit(&map, 14, 19);
}

// 9. La Puerta Oriental: A Cambiaformas (Abominación, sin respawn); B Borokk
// 7/4/4/3/3 (ataque mental no modelado); C cofre vacío; D Puerta Oriental
// mágica (no modelada).
#[test]
fn m09_notas() {
    let map = load(9);
    assert_eq!(enemy(&map, "Cambiaformas").identity.race, "Abomination");
    let borokk = enemy(&map, "Borokk");
    assert_eq!(borokk.identity.race, "ChaosSorcerer");
    assert_eq!(stats(borokk), (7, 4, 4, 3, 3));
    assert_eq!(treasure(&map, 13, "Cofre del Tesoro vacío").gold, 0);
    assert_eq!(furniture(&map, "Cofre", 13).name, "Cofre");
    assert_eq!(map.wandering, vec!["Abominación".to_string()]);
    assert_exit(&map, 26, 10);
}

// 10. El Risco de Grin: A Nube del Terror (no modelada); B cofre de 250 con
// cerradura explosiva de 3; C Guardián 6/4/5/4/4 inmune al fuego (el libro
// dice a todos los hechizos); D puerta cerrada hasta matarlo.
#[test]
fn m10_notas() {
    let map = load(10);
    let trap = furniture(&map, "Cofre", 9)
        .trap
        .as_ref()
        .expect("cerradura explosiva");
    assert_eq!(trap.name, "Cerradura explosiva");
    assert_eq!(trap.damage, 3);
    assert_eq!(treasure(&map, 9, "Cofre B").gold, 250);

    let guardian = enemy(&map, "Guardián del Risco de Grin");
    assert_eq!(guardian.identity.race, "Gargoyle");
    assert_eq!(stats(guardian), (6, 4, 5, 4, 4));
    assert!(guardian.abilities.fire_immune);
    assert_eq!(map.wandering, vec!["Abominación".to_string()]);
    assert!(
        map.exit.is_none(),
        "la puerta está cerrada hasta matar al Guardián: sin [EXIT]"
    );
}

// Comprobación transversal de las secciones de enlace de la expansión.
#[test]
fn salidas_y_enlaces() {
    for n in 1..=10 {
        assert!(load(n).tunnels.is_empty(), "no hay túneles de hielo");
    }
    let m8 = load(8);
    assert_eq!(count_pits(&m8), 0);
    assert_eq!(m8.trapdoors.len(), 1);
}
