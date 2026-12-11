//! Comprobaciones de las NOTAS A, B, C… del Libro de Misiones (campaña base).
//!
//! Cada test carga el mapa y verifica lo que la nota describe: tesoros,
//! objetos, trampas, estadísticas de jefes y reglas especiales. Las notas que
//! el formato no puede representar quedan documentadas en los propios mapas
//! (`maps/base/misionNN.txt`) y no se comprueban aquí.

use rolegame::entity::Entity;
use rolegame::map::{Map, Tile, TrapType};

fn load(n: u32) -> Map {
    let path = format!("maps/base/mision{n:02}.txt");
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

// 1. La Prueba: A estante vacío, B cofre vacío, C momia con 4 de ataque,
// D 84 oro, E 120 oro. Sin trampas ni puertas secretas.
#[test]
fn m01_notas() {
    let map = load(1);
    assert_eq!(treasure(&map, 10, "Estante A").gold, 0);
    assert_eq!(treasure(&map, 11, "Cofre B").gold, 0);
    assert_eq!(treasure(&map, 3, "Cofre D").gold, 84);
    assert_eq!(treasure(&map, 6, "Cofre E").gold, 120);
    let mummy = map
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .find(|e| e.is_enemy() && e.identity.race == "Mummy" && e.combat.attack == 4)
        .expect("momia guardiana con ataque 4");
    assert_eq!(mummy.vitality.body, 2);
    assert_eq!(map.wandering, vec!["Orco".to_string()]);
    assert_eq!(count_traps(&map, TrapType::Spear), 0);
    assert!(map.doors.iter().all(|d| !d.secret));
}

// 2. El Rescate de Sir Ragnar: A cofre con aguja envenenada (1 PC) y vacío;
// B 60 oro + Poción Curativa.
#[test]
fn m02_notas() {
    let map = load(2);
    let chest = furniture(&map, "Cofre", 1);
    let trap = chest.trap.as_ref().expect("trampa del cofre A");
    assert_eq!(trap.name, "Aguja envenenada");
    assert_eq!(trap.damage, 1);
    assert_eq!(treasure(&map, 1, "Cofre A").gold, 0);
    let b = treasure(&map, 6, "Cofre B");
    assert_eq!(b.gold, 60);
    assert_eq!(b.potion.as_deref(), Some("Poción Curativa"));
    assert_eq!(map.wandering, vec!["Orco".to_string()]);
}

// 3. La Guarida del Caudillo Orco: A Bastón en la armería; B 24 oro + poción;
// Ulag 10/4/5/2/3.
#[test]
fn m03_notas() {
    let map = load(3);
    assert_eq!(
        treasure(&map, 1, "Armería").weapon.as_deref(),
        Some("Bastón")
    );
    let b = treasure(&map, 3, "Armario");
    assert_eq!(b.gold, 24);
    assert_eq!(b.potion.as_deref(), Some("Poción Curativa"));
    let ulag = enemy(&map, "Ulag");
    assert_eq!(
        (
            ulag.fixed_movement,
            ulag.combat.attack,
            ulag.combat.defense,
            ulag.vitality.body,
            ulag.vitality.mind
        ),
        (10, 4, 5, 2, 3)
    );
    assert_eq!(map.wandering, vec!["Orco".to_string()]);
}

// 4. El Oro del Príncipe Magnus: los tres Cofres están en la sala 6 y no
// hay tesoro reclamable (el oro es del Príncipe).
#[test]
fn m04_notas() {
    let map = load(4);
    let chests = map
        .furniture
        .iter()
        .filter(|f| f.room_id == 6 && f.name == "Cofre")
        .count();
    assert_eq!(chests, 3);
    assert!(map.special_treasures.is_empty());
    assert_eq!(map.wandering, vec!["Abominación".to_string()]);
}

// 5. El Laberinto de Melar: A poción en el banco; C gas tóxico (2) + 144;
// B gárgola; D Talismán no soportado; E puerta secreta del trono.
#[test]
fn m05_notas() {
    let map = load(5);
    let a = treasure(&map, 1, "Banco del alquimista");
    assert_eq!(a.gold, 0);
    assert_eq!(a.potion.as_deref(), Some("Poción Curativa"));
    let c = treasure(&map, 3, "Cofre C");
    assert_eq!(c.gold, 144);
    let trap = furniture(&map, "Cofre", 3)
        .trap
        .as_ref()
        .expect("gas tóxico");
    assert_eq!(trap.name, "Gas tóxico");
    assert_eq!(trap.damage, 2);
    let gargoyle = map
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .find(|e| e.is_enemy() && e.identity.race == "Gargoyle")
        .expect("gárgola de la sala 2");
    assert!(
        !gargoyle.dormant,
        "sin disparador por puerta se deja activa"
    );
    assert!(
        map.doors
            .iter()
            .any(|d| d.secret && d.x == 5 && d.y == 8 && d.dir == 0)
    );
    assert_eq!(map.wandering, vec!["Zombi".to_string()]);
}

// 6. El Legado del Caudillo Orco: héroes en la Celda, Grak con sus stats,
// tres hechizos y el Bastón como botín; la escalera es la salida.
#[test]
fn m06_notas() {
    let map = load(6);
    assert!(
        map.entity_placements
            .iter()
            .filter(|p| p.entity.is_hero())
            .all(|p| p.entity.room_id == 7)
    );
    let grak = enemy(&map, "Grak");
    assert_eq!(
        (
            grak.fixed_movement,
            grak.combat.attack,
            grak.combat.defense,
            grak.vitality.body,
            grak.vitality.mind
        ),
        (8, 4, 4, 3, 3)
    );
    let spells: Vec<&str> = grak.terror_spells.iter().map(|s| s.name.as_str()).collect();
    assert!(spells.contains(&"Miedo"));
    assert!(spells.contains(&"Dormir"));
    assert!(spells.contains(&"Tempestad"));
    assert_eq!(
        grak.loot_weapon.as_ref().map(|w| w.name.as_str()),
        Some("Bastón")
    );
    assert_eq!(map.wandering, vec!["Abominación".to_string()]);
}

// 7. El Mago Perdido: A guerreros de piedra con defensa 5; B Armadura de
// Borin; C aguja envenenada (2); D Wardoz con 144 oro.
#[test]
fn m07_notas() {
    let map = load(7);
    let stone: Vec<&Entity> = map
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .filter(|e| e.is_enemy() && e.identity.race == "TerrorWarrior")
        .collect();
    assert_eq!(stone.len(), 4);
    assert!(stone.iter().all(|e| e.combat.defense == 5));
    assert_eq!(
        treasure(&map, 4, "Armero B").armor.as_deref(),
        Some("borin")
    );
    let trap = furniture(&map, "Cofre", 3)
        .trap
        .as_ref()
        .expect("aguja envenenada");
    assert_eq!(trap.name, "Aguja envenenada");
    assert_eq!(trap.damage, 2);
    let wardoz = enemy(&map, "Wardoz");
    assert_eq!(wardoz.identity.race, "Zombie");
    assert_eq!(treasure(&map, 5, "Cofre D").gold, 144);
    assert_eq!(map.wandering, vec!["Momia".to_string()]);
}

// 8. La Magia de Fuego: Balur inmune al fuego, 8/2/5/3/7, seis hechizos y
// huida a XX; A cofre con 150 oro (Varita de Celeridad no soportada).
#[test]
fn m08_notas() {
    let map = load(8);
    let balur = enemy(&map, "Balur");
    assert_eq!(
        (
            balur.fixed_movement,
            balur.combat.attack,
            balur.combat.defense,
            balur.vitality.body,
            balur.vitality.mind
        ),
        (8, 2, 5, 3, 7)
    );
    assert!(balur.abilities.fire_immune);
    assert_eq!(balur.terror_spells.len(), 6);
    assert_eq!(balur.escape_to.map(|p| (p.x, p.y)), Some((12, 9)));
    let a = treasure(&map, 7, "Cofre A");
    assert_eq!(a.gold, 150);
    assert_eq!(map.wandering, vec!["Abominación".to_string()]);
}

// 9. La Carrera Contra el Tiempo: A empieza en la sala de las tres puertas;
// B dos cofres de 100; C gas tóxico (3).
#[test]
fn m09_notas() {
    let map = load(9);
    assert!(
        map.entity_placements
            .iter()
            .filter(|p| p.entity.is_hero())
            .all(|p| p.entity.room_id == 11)
    );
    assert_eq!(treasure(&map, 9, "Cofre B izquierdo").gold, 100);
    assert_eq!(treasure(&map, 9, "Cofre B derecho").gold, 100);
    let trap = furniture(&map, "Cofre", 6)
        .trap
        .as_ref()
        .expect("gas tóxico");
    assert_eq!(trap.name, "Gas tóxico");
    assert_eq!(trap.damage, 3);
    assert_eq!(map.wandering, vec!["Abominación".to_string()]);
}

// 10. El Castillo Misterioso: puertas mágicas, mina de 5000 y Anillo del
// Retorno en la sala de los dos Guerreros del Terror.
#[test]
fn m10_notas() {
    let map = load(10);
    for number in 2..=12 {
        assert!(
            map.teleport_destination(number).is_some(),
            "falta el teletransporte {number}"
        );
    }
    let mine = map.mine_gold.as_ref().expect("oro de la mina");
    assert_eq!((mine.room, mine.amount), (8, 5000));
    assert_eq!(
        treasure(&map, 10, "Anillo del Retorno").artifact.as_deref(),
        Some("retorno")
    );
    assert_eq!(map.wandering, vec!["Fantasma".to_string()]);
}

// 11. El Bastión del Terror: A Escudo en la Armería; B gárgola inerte y
// cofre-trampa que la despierta; C Guerrero del Terror con el Azote.
#[test]
fn m11_notas() {
    let map = load(11);
    assert_eq!(
        treasure(&map, 5, "Armero A").armor.as_deref(),
        Some("shield")
    );
    let gargoyle = map
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .find(|e| e.is_enemy() && e.identity.race == "Gargoyle")
        .expect("gárgola inerte");
    assert!(gargoyle.dormant);
    let trap = furniture(&map, "Cofre", 9)
        .trap
        .as_ref()
        .expect("trampa de la gárgola");
    assert!(trap.name.to_lowercase().contains("gárgola"));
    assert!(map.entity_placements.iter().any(|p| {
        p.entity.is_enemy()
            && p.entity
                .loot_weapon
                .as_ref()
                .is_some_and(|w| w.name == "Azote de Orcos")
    }));
    assert_eq!(map.wandering, vec!["Abominación".to_string()]);
}

// 12. Barak Tor: A puertas falsas no modeladas; B Estrella en el Zombi;
// C bloque especial no modelado; D Señor de los Brujos con stats y solo Filo;
// E Báculo Mágico detrás de la librería.
#[test]
fn m12_notas() {
    let map = load(12);
    assert_eq!(
        treasure(&map, 3, "Estrella de Occidente")
            .artifact
            .as_deref(),
        Some("estrella")
    );
    assert!(
        map.entity_placements
            .iter()
            .any(|p| p.entity.identity.race == "Zombie" && p.entity.room_id == 3),
        "la Estrella está en la mano del Zombi de la sala 3"
    );
    assert_eq!(
        treasure(&map, 5, "Báculo Mágico").weapon.as_deref(),
        Some("Báculo Mágico")
    );
    let lord = enemy(&map, "El Señor de los Brujos");
    assert_eq!(
        (
            lord.fixed_movement,
            lord.combat.attack,
            lord.combat.defense,
            lord.vitality.body,
            lord.vitality.mind
        ),
        (1, 2, 6, 4, 6)
    );
    assert!(lord.only_spirit_blade);
    let spells: Vec<&str> = lord.terror_spells.iter().map(|s| s.name.as_str()).collect();
    assert!(spells.contains(&"Invocar Muertos Vivientes"));
    assert!(spells.contains(&"Miedo"));
    assert!(spells.contains(&"Dominación"));
    assert!(spells.contains(&"Bola en Llamas"));
    assert_eq!(count_traps(&map, TrapType::FallingBlock), 1);
    assert_eq!(map.wandering, vec!["Esqueleto".to_string()]);
}

// 13. En Busca del Filo del Espíritu: A Filo del Espíritu; B cofre de 200;
// reglas de bloque movedizo con `%`.
#[test]
fn m13_notas() {
    let map = load(13);
    assert_eq!(
        treasure(&map, 9, "Filo del Espíritu").weapon.as_deref(),
        Some("Filo del Espíritu")
    );
    assert_eq!(treasure(&map, 2, "Cofre B").gold, 200);
    assert_eq!(
        count_traps(&map, TrapType::MovingBlock),
        8,
        "casillas de bloque movedizo del plano"
    );
    assert_eq!(map.wandering, vec!["Guerrero del Terror".to_string()]);
}

// 14. Retorno a Barak Tor: A tumba vacía; Señor fortalecido 10/5/6/4/6 con
// cinco hechizos (Miedo dos veces) y solo Filo; Anillo de Hechizos.
#[test]
fn m14_notas() {
    let map = load(14);
    assert_eq!(furniture(&map, "Sarcofago", 10).name, "Sarcofago");
    assert!(
        !map.special_treasures.iter().any(|t| t.room == 10),
        "la tumba de la sala 10 está vacía"
    );
    let lord = enemy(&map, "El Señor de los Brujos");
    assert_eq!(
        (
            lord.fixed_movement,
            lord.combat.attack,
            lord.combat.defense,
            lord.vitality.body,
            lord.vitality.mind
        ),
        (10, 5, 6, 4, 6)
    );
    assert!(lord.only_spirit_blade);
    let spells: Vec<&str> = lord.terror_spells.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(spells.iter().filter(|s| **s == "Miedo").count(), 2);
    assert!(spells.contains(&"Invocar Muertos Vivientes"));
    assert!(spells.contains(&"Bola en Llamas"));
    assert!(spells.contains(&"Dominación"));
    assert!(spells.contains(&"Tempestad"));
    assert_eq!(
        treasure(&map, 5, "Anillo de Hechizos").artifact.as_deref(),
        Some("hechizos")
    );
    assert_eq!(map.wandering, vec!["Momia".to_string()]);
}
