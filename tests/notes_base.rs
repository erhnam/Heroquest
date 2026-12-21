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

/// La campaña base no tiene trampillas enlazadas ni túneles de hielo.
fn assert_no_links(map: &Map) {
    assert!(
        map.trapdoors.is_empty(),
        "la campaña base no debe tener [TRAPDOOR]"
    );
    assert!(
        map.tunnels.is_empty(),
        "la campaña base no debe tener [TUNNEL]"
    );
}

fn assert_exit(map: &Map, x: i32, y: i32) {
    assert_eq!(map.exit, Some((x, y)), "salida esperada en ({x},{y})");
    assert!(
        map.is_walkable(x, y),
        "la casilla de salida ({x},{y}) debe ser transitable"
    );
}

// 1. La Prueba: A estante vacío, B cofre vacío, C momia con 4 de ataque,
// D 84 oro, E 120 oro. Sin trampas ni puertas secretas.
#[test]
fn m01_notas() {
    let map = load(1);
    assert_eq!(treasure(&map, 19, "Estante A").gold, 0);
    assert_eq!(treasure(&map, 20, "Cofre B").gold, 0);
    assert_eq!(treasure(&map, 3, "Cofre D").gold, 84);
    assert_eq!(treasure(&map, 12, "Cofre E").gold, 120);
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
    assert_no_links(&map);
    assert_eq!(map.exit, None, "el objetivo es destruir a Verag");
    assert!(map.room_notes.is_empty());
}

// 2. El Rescate de Sir Ragnar: A cofre con aguja envenenada (1 PC) y vacío;
// B 60 oro + Poción Curativa.
#[test]
fn m02_notas() {
    let map = load(2);
    let chest = furniture(&map, "Cofre", 26);
    let trap = chest.trap.as_ref().expect("trampa del cofre A");
    assert_eq!(trap.name, "Aguja envenenada");
    assert_eq!(trap.damage, 1);
    assert_eq!(treasure(&map, 26, "Cofre A").gold, 0);
    let b = treasure(&map, 6, "Cofre B");
    assert_eq!(b.gold, 60);
    assert_eq!(b.potion.as_deref(), Some("Poción Curativa"));
    assert_eq!(map.wandering, vec!["Orco".to_string()]);
    assert_no_links(&map);
    assert_exit(&map, 13, 8);
    assert!(
        !map.is_stairs(13, 8),
        "la salida no debe estar en la escalera"
    );
    let ragnar = map
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .find(|e| e.name() == "Sir Ragnar")
        .expect("falta Sir Ragnar");
    assert_eq!(
        ragnar.entity_type,
        rolegame::entity::EntityType::Ally,
        "Sir Ragnar es un aliado, no un enemigo"
    );
    assert_eq!(
        ragnar.identity.race, "ChaosSorcerer",
        "usa la figura del Hechicero del Terror"
    );
    assert_eq!(
        (
            ragnar.vitality.body,
            ragnar.vitality.max_body,
            ragnar.combat.defense,
            ragnar.combat.attack
        ),
        (2, 2, 2, 0),
        "2 PC, 2 dados de defensa y sin ataque"
    );
    assert!(map.room_notes.is_empty());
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
    let b = treasure(&map, 26, "Armario");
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
    assert_no_links(&map);
    assert_eq!(map.exit, None, "el objetivo es eliminar a Ulag");
    assert!(map.room_notes.is_empty());
}

// 4. El Oro del Príncipe Magnus: los tres Cofres están en la sala 6 y no
// hay tesoro reclamable (el oro es del Príncipe).
#[test]
fn m04_notas() {
    let map = load(4);
    let chests = map
        .furniture
        .iter()
        .filter(|f| f.room_id == 12 && f.name == "Cofre")
        .count();
    assert_eq!(chests, 3);
    assert!(map.special_treasures.is_empty());
    assert_eq!(map.wandering, vec!["Abominación".to_string()]);
    assert_no_links(&map);
    assert_exit(&map, 19, 15);
    assert!(
        !map.is_stairs(19, 15),
        "la salida no debe estar en la escalera"
    );
    assert!(map.room_notes.is_empty());
}

// 5. El Laberinto de Melar: A poción en el banco; C gas tóxico (2) + 144;
// B gárgola; D Talismán no soportado; E puerta secreta del trono.
#[test]
fn m05_notas() {
    let map = load(5);
    let a = treasure(&map, 5, "Banco del alquimista");
    assert_eq!(a.gold, 0);
    assert_eq!(a.potion.as_deref(), Some("Poción Curativa"));
    let c = treasure(&map, 21, "Cofre C");
    assert_eq!(c.gold, 144);
    let trap = furniture(&map, "Cofre", 21)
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
    assert_eq!(treasure(&map, 4, "Llave de Melar").gold, 0);
    assert_eq!(treasure(&map, 12, "Talismán de la Sabiduría").gold, 0);
    assert!(map.locks.iter().any(|lock| {
        lock.x == 5 && lock.y == 8 && lock.dir == 0 && lock.item == "Llave de Melar"
    }));
    let effect = map
        .effects
        .iter()
        .find(|effect| effect.id == "talisman_melar")
        .expect("efecto del Talismán");
    assert_eq!(effect.trigger, rolegame::map::EffectTrigger::SearchTreasure);
    assert_eq!(effect.room, Some(12));
    assert!(
        effect
            .actions
            .iter()
            .any(|action| matches!(action, rolegame::map::EffectAction::MarkObjective))
    );
    assert_eq!(map.wandering, vec!["Zombi".to_string()]);
    assert_no_links(&map);
    assert_eq!(map.exit, None, "el objetivo es encontrar el Talismán");
    assert!(map.room_notes.is_empty());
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
            .all(|p| p.entity.room_id == 14)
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
    assert_eq!(grak.loot_artifacts, vec!["capa_mago".to_string()]);
    assert_eq!(map.wandering, vec!["Abominación".to_string()]);
    assert_no_links(&map);
    assert_exit(&map, 6, 14);
    assert!(map.is_stairs(6, 14), "la salida es la escalera B");
    assert!(map.room_notes.is_empty());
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
        treasure(&map, 24, "Armero B").armor.as_deref(),
        Some("borin")
    );
    let trap = furniture(&map, "Cofre", 13)
        .trap
        .as_ref()
        .expect("aguja envenenada");
    assert_eq!(trap.name, "Aguja envenenada");
    assert_eq!(trap.damage, 2);
    let wardoz = enemy(&map, "Wardoz");
    assert_eq!(wardoz.identity.race, "Zombie");
    assert_eq!(wardoz.loot_artifacts, vec!["capa_mago".to_string()]);
    assert_eq!(treasure(&map, 20, "Cofre D").gold, 144);
    assert_eq!(map.wandering, vec!["Momia".to_string()]);
    assert_no_links(&map);
    assert_exit(&map, 8, 7);
    assert!(
        !map.is_stairs(8, 7),
        "la salida no debe estar en la escalera"
    );
    assert!(map.room_notes.is_empty());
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
    let a = treasure(&map, 17, "Cofre A");
    assert_eq!(a.gold, 150);
    assert_eq!(map.wandering, vec!["Abominación".to_string()]);
    assert_no_links(&map);
    assert_eq!(map.exit, None, "el objetivo es destruir a Balur");
    assert!(map.room_notes.is_empty());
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
            .all(|p| p.entity.room_id == 23)
    );
    assert_eq!(treasure(&map, 14, "Cofre B izquierdo").gold, 100);
    assert_eq!(treasure(&map, 14, "Cofre B derecho").gold, 100);
    let trap = furniture(&map, "Cofre", 15)
        .trap
        .as_ref()
        .expect("gas tóxico");
    assert_eq!(trap.name, "Gas tóxico");
    assert_eq!(trap.damage, 3);
    assert_eq!(
        treasure(&map, 15, "Cofre C").potion.as_deref(),
        Some("Elixir de Vida")
    );
    assert_eq!(map.wandering, vec!["Abominación".to_string()]);
    assert_no_links(&map);
    assert_exit(&map, 8, 5);
    assert!(map.is_stairs(8, 5), "la salida es la escalera de la sala 8");
    assert!(map.room_notes.is_empty());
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
        treasure(&map, 17, "Anillo del Retorno").artifact.as_deref(),
        Some("retorno")
    );
    assert_eq!(map.wandering, vec!["Fantasma".to_string()]);
    assert_no_links(&map);
    // La misión 10 conserva su salida especial (todos en la escalera y 2/12).
    assert_eq!(map.exit, None);
    assert!(map.room_notes.is_empty());
}

// 11. El Bastión del Terror: A Escudo en la Armería; B gárgola inerte y
// cofre-trampa que la despierta; C Guerrero del Terror con el Azote.
#[test]
fn m11_notas() {
    let map = load(11);
    assert_eq!(
        treasure(&map, 23, "Armero A").armor.as_deref(),
        Some("shield")
    );
    let gargoyle = map
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .find(|e| e.is_enemy() && e.identity.race == "Gargoyle")
        .expect("gárgola inerte");
    assert!(gargoyle.dormant);
    let trap = furniture(&map, "Cofre", 14)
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
    assert_no_links(&map);
    assert_eq!(map.exit, None, "el objetivo es matar a todos los monstruos");
    assert!(map.room_notes.is_empty());
}

// 12. Barak Tor: A puertas falsas no modeladas; B Estrella en el Zombi;
// C bloque especial no modelado; D Señor de los Brujos con stats y solo Filo;
// E Báculo Mágico detrás de la librería.
#[test]
fn m12_notas() {
    let map = load(12);
    assert_eq!(
        treasure(&map, 12, "Estrella de Occidente")
            .artifact
            .as_deref(),
        Some("estrella")
    );
    assert!(
        map.entity_placements
            .iter()
            .any(|p| p.entity.identity.race == "Zombie" && p.entity.room_id == 12),
        "la Estrella está en la mano del Zombi de la sala 3"
    );
    assert_eq!(
        treasure(&map, 26, "Báculo Mágico").weapon.as_deref(),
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
    assert_no_links(&map);
    assert_exit(&map, 4, 15);
    assert!(
        !map.is_stairs(4, 15),
        "la salida no debe estar en la escalera"
    );
    assert_eq!(map.room_notes.len(), 1);
    let (room, text) = &map.room_notes[0];
    assert_eq!(*room, 26, "la nota pública es de la tumba (sala 26)");
    assert!(text.contains("Habéis quebrado el sello mágico"));
    assert!(text.contains("Solo el Filo del Espíritu puede dañarlo"));
}

// 13. En Busca del Filo del Espíritu: A Filo del Espíritu; B cofre de 200;
// reglas de bloque movedizo con `%`.
#[test]
fn m13_notas() {
    let map = load(13);
    assert_eq!(
        treasure(&map, 24, "Filo del Espíritu").weapon.as_deref(),
        Some("Filo del Espíritu")
    );
    assert_eq!(treasure(&map, 14, "Cofre B").gold, 200);
    assert_eq!(
        count_traps(&map, TrapType::MovingBlock),
        8,
        "casillas de bloque movedizo del plano"
    );
    assert_eq!(map.wandering, vec!["Guerrero del Terror".to_string()]);
    assert_no_links(&map);
    assert_eq!(
        map.exit, None,
        "el objetivo es encontrar el Filo del Espíritu"
    );
    assert!(map.room_notes.is_empty());
}

// 14. Retorno a Barak Tor: A tumba vacía; Señor fortalecido 10/5/6/4/6 con
// cinco hechizos (Miedo dos veces) y solo Filo; Anillo de Hechizos.
#[test]
fn m14_notas() {
    let map = load(14);
    assert_eq!(furniture(&map, "Sarcofago", 26).name, "Sarcofago");
    assert!(
        !map.special_treasures.iter().any(|t| t.room == 26),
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
        treasure(&map, 11, "Anillo de Hechizos").artifact.as_deref(),
        Some("hechizos")
    );
    assert_eq!(map.wandering, vec!["Momia".to_string()]);
    assert_no_links(&map);
    assert_eq!(
        map.exit, None,
        "el objetivo es derrotar al Señor de los Brujos"
    );
    assert!(map.room_notes.is_empty());
}
