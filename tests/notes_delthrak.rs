//! Comprobaciones de las NOTAS del Libro de Misiones de
//! *Las Junglas de Delthrak* (`maps/delthrak`).
//!
//! Cada test carga el mapa y verifica lo que la nota describe: tesoros,
//! objetos, trampas, estadísticas de jefes y reglas especiales. Las notas que
//! el formato no puede representar quedan documentadas en los propios mapas
//! (`maps/delthrak/misionNN.txt`) y no se comprueban aquí.

use rolegame::entity::Entity;
use rolegame::map::{Map, Tile, TrapType};

fn load(n: u32) -> Map {
    let path = format!("maps/delthrak/mision{n:02}.txt");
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

fn assert_exit(map: &Map, x: i32, y: i32) {
    assert_eq!(map.exit, Some((x, y)), "salida esperada en ({x},{y})");
    assert!(
        map.is_walkable(x, y),
        "la casilla de salida ({x},{y}) no es transitable"
    );
}

fn assert_room_note(map: &Map, room: u32, needle: &str) {
    assert!(
        map.room_notes
            .iter()
            .any(|(r, text)| *r == room && text.contains(needle)),
        "falta la nota pública de la sala {room} con «{needle}»"
    );
}

fn assert_no_links(map: &Map, n: u32) {
    assert!(
        map.trapdoors.is_empty(),
        "m{n:02}: no hay Trampillas enlazadas"
    );
    assert!(map.tunnels.is_empty(), "m{n:02}: no hay túneles de hielo");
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

/// Estructura común a las 16 misiones.
#[test]
fn estructura_de_las_16_misiones() {
    for n in 1..=16 {
        let map = load(n);
        assert_eq!((map.width, map.height), (28, 21), "m{n:02}: tablero 28x21");

        let heroes = map
            .entity_placements
            .iter()
            .filter(|p| p.entity.is_hero())
            .count();
        assert_eq!(heroes, 4, "m{n:02}: deben jugar 4 héroes");
        assert_eq!(map.hero_spawns.len(), 4, "m{n:02}: 4 puntos de inicio");

        // Todas las salas declaradas tienen al menos una puerta en su borde.
        let mut rooms: Vec<u32> = map
            .room_ids
            .iter()
            .flatten()
            .copied()
            .filter(|r| *r != 0)
            .collect();
        rooms.sort_unstable();
        rooms.dedup();
        assert!(!rooms.is_empty(), "m{n:02}: no hay salas");
        for room in rooms {
            let has_door = map.doors.iter().any(|d| {
                let (x2, y2) = match d.dir {
                    0 => (d.x + 1, d.y),
                    _ => (d.x, d.y + 1),
                };
                let here = map
                    .room_ids
                    .get(d.y as usize)
                    .and_then(|row| row.get(d.x as usize))
                    .copied()
                    == Some(room);
                let there = map
                    .room_ids
                    .get(y2 as usize)
                    .and_then(|row| row.get(x2 as usize))
                    .copied()
                    == Some(room);
                here || there
            });
            assert!(has_door, "m{n:02}: la sala {room} no tiene puerta");
        }

        // Los muebles no tapan escaleras ni los dos lados de una puerta.
        for f in &map.furniture {
            for y in f.y..f.y + f.height as i32 {
                for x in f.x..f.x + f.width as i32 {
                    if x < 0 || y < 0 || x >= map.width as i32 || y >= map.height as i32 {
                        panic!("m{n:02}: mueble {} fuera del mapa", f.name);
                    }
                    let idx = y as usize * map.width + x as usize;
                    assert!(
                        !matches!(map.tiles[idx], Tile::Stairs),
                        "m{n:02}: el mueble {} tapa la escalera ({x},{y})",
                        f.name
                    );
                }
            }
            for d in &map.doors {
                let cells = match d.dir {
                    0 => [(d.x, d.y), (d.x + 1, d.y)],
                    _ => [(d.x, d.y), (d.x, d.y + 1)],
                };
                for (x, y) in cells {
                    assert!(
                        !f.covers(x, y),
                        "m{n:02}: el mueble {} tapa la puerta ({x},{y})",
                        f.name
                    );
                }
            }
        }

        let errors = rolegame::map::validate_map(&map);
        assert!(
            errors.is_empty(),
            "m{n:02}: validación estructural:\n  - {}",
            errors.join("\n  - ")
        );

        let reach = rolegame::map::validate_reachability(&map);
        assert!(
            reach.is_empty(),
            "m{n:02}: accesibilidad:\n  - {}",
            reach.join("\n  - ")
        );

        // Cada tesoro especial pertenece a una sala existente.
        for t in &map.special_treasures {
            assert!(
                map.room_ids.iter().flatten().any(|r| *r == t.room),
                "m{n:02}: tesoro {} en sala inexistente {}",
                t.label,
                t.room
            );
        }
    }
}

// 1. A estatua (100 oro + 2 pociones), B 50 oro + poción + Báculo, C 300 +
// elixir + cota de malla + espada larga, D brazales de Tharn.
#[test]
fn m01_notas() {
    let map = load(1);
    assert_eq!(treasure(&map, 15, "Estatua agrietada").gold, 100);
    assert_eq!(
        treasure(&map, 15, "Estatua agrietada").potion.as_deref(),
        Some("Poción de curación")
    );
    assert_eq!(
        treasure(&map, 15, "Compartimento de la estatua")
            .potion
            .as_deref(),
        Some("Poción de curación")
    );
    assert_eq!(treasure(&map, 12, "Cofre de la sala B").gold, 50);
    assert_eq!(
        treasure(&map, 12, "Báculo del cofre").weapon.as_deref(),
        Some("Báculo Mágico")
    );
    assert_eq!(treasure(&map, 23, "Tesoro de la sala C").gold, 300);
    assert_eq!(
        treasure(&map, 23, "Cota de malla").armor.as_deref(),
        Some("mail")
    );
    assert_eq!(
        treasure(&map, 23, "Espada larga").weapon.as_deref(),
        Some("Espada larga")
    );
    assert_eq!(
        treasure(&map, 10, "Brazales de la Naturaleza")
            .armor
            .as_deref(),
        Some("wild_bracers")
    );
    let tharn = map
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .find(|e| e.name() == "Tharn")
        .expect("falta Tharn");
    assert!(tharn.is_npc(), "Tharn es un PNJ rescatado, no un enemigo");
    assert!(map.stairs().len() >= 4, "escalera de salida");
    assert_eq!(map.wandering, vec!["Engendro".to_string()]);
}

// 2. B escudo + Anillo de Fortaleza; C forja con Hacha de Batalla y Ballesta;
// D poción de curación y de sangre de serpiente.
#[test]
fn m02_notas() {
    let map = load(2);
    assert_eq!(
        treasure(&map, 13, "Escudo de la Enana").armor.as_deref(),
        Some("shield")
    );
    assert_eq!(
        treasure(&map, 13, "Anillo de Fortaleza")
            .artifact
            .as_deref(),
        Some("anillo_fortaleza")
    );
    assert_eq!(
        treasure(&map, 16, "Hacha de Batalla del herrero")
            .weapon
            .as_deref(),
        Some("Hacha de Batalla")
    );
    assert_eq!(
        treasure(&map, 16, "Ballesta del herrero").weapon.as_deref(),
        Some("Ballesta")
    );
    assert_eq!(
        treasure(&map, 13, "Poción de Curación").potion.as_deref(),
        Some("Poción de curación")
    );
    assert_eq!(
        treasure(&map, 13, "Poción de Sangre de Serpiente")
            .potion
            .as_deref(),
        Some("Poción de sangre de serpiente")
    );
    assert_eq!(furniture(&map, "Forja", 16).name, "Forja");
    assert_eq!(map.wandering, vec!["Engendro".to_string()]);
}

// 3. B Espada Larga de la Fortuna o 250 oro; C tres crisálidas; D Tejemuerte
// 6/5/4/4/4 con 300 oro, elixir y poción.
#[test]
fn m03_notas() {
    let map = load(3);
    assert_eq!(
        treasure(&map, 10, "Espada Larga de la Fortuna")
            .weapon
            .as_deref(),
        Some("Espada Larga de la Fortuna")
    );
    assert_eq!(treasure(&map, 10, "Alternativa de la tumba").gold, 250);
    let crisalidas = map
        .furniture
        .iter()
        .filter(|f| f.room_id == 5 && f.name.to_lowercase().contains("crisálida"))
        .count();
    assert_eq!(crisalidas, 3, "nota C: tres crisálidas");
    assert!(
        map.furniture
            .iter()
            .any(|f| f.room_id == 5 && f.spawnlings_on_destroy == 1)
    );
    assert!(
        map.furniture
            .iter()
            .any(|f| f.room_id == 5 && f.gold_on_destroy == 200)
    );
    assert!(
        map.furniture
            .iter()
            .any(|f| f.room_id == 5 && f.potion_on_destroy.is_some())
    );
    let reina = enemy(&map, "Tejemuerte la Araña Reina");
    assert_eq!(stats(reina), (6, 5, 4, 4, 4));
    assert_eq!(treasure(&map, 24, "Guarida de Tejemuerte").gold, 300);
    assert_eq!(map.wandering, vec!["Engendro".to_string()]);
}

// 4. A 500 oro; B 300 oro + 2 pociones; C Voldrung y sus tesoros; D 125 oro;
// E Tiara de la Gema.
#[test]
fn m04_notas() {
    let map = load(4);
    assert_eq!(treasure(&map, 3, "Cofre del área A").gold, 500);
    assert!(
        map.door_between(8, 10, 8, 11)
            .is_some_and(|i| map.doors[i].secret),
        "nota B: falta la puerta secreta fortificada del área B"
    );
    assert_eq!(treasure(&map, 15, "Cofre del área B").gold, 300);
    assert_eq!(
        treasure(&map, 15, "Cofre del área B").potion.as_deref(),
        Some("Poción de curación")
    );
    assert_eq!(
        treasure(&map, 15, "Segunda poción del cofre B")
            .potion
            .as_deref(),
        Some("Poción de curación")
    );
    assert_eq!(treasure(&map, 1, "Base de la estatua").gold, 125);
    assert_eq!(
        treasure(&map, 4, "Tiara de la Gema").armor.as_deref(),
        Some("tiara_gema")
    );
    let voldrung = enemy(&map, "Voldrung");
    assert_eq!(voldrung.identity.race, "TerrorWarrior");
    let spells: Vec<&str> = voldrung
        .terror_spells
        .iter()
        .map(|s| s.name.as_str())
        .collect();
    for spell in [
        "Agarre Trepador",
        "Rayo Mortífero",
        "Invocar Muertos Vivientes",
        "Miedo",
    ] {
        assert!(spells.contains(&spell), "falta {spell}");
    }
    assert_eq!(treasure(&map, 12, "Elixir de Voldrung").gold, 0);
    assert_eq!(
        map.wandering,
        vec!["Goblin".to_string(), "Goblin".to_string()]
    );
    assert_exit(&map, 21, 16);
    assert_room_note(&map, 4, "El núcleo de cristal vibra");
    assert_no_links(&map, 4);
}

// 5. A Alegraíz (aliado, no modelado); B armas oxidadas y gárgola; C Tharn.
#[test]
fn m05_notas() {
    let map = load(5);
    let gargola = enemy(&map, "Gárgola de las armas");
    assert_eq!(gargola.identity.race, "Gargoyle");
    assert!(gargola.dormant, "nota B: empieza como estatua");
    assert_eq!(treasure(&map, 12, "Armas oxidadas").gold, 0);
    let trap = furniture(&map, "Cofre", 12)
        .trap
        .as_ref()
        .expect("trampa de la gárgola");
    assert!(trap.name.to_lowercase().contains("gárgola"));
    let alegraiz = map
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .find(|e| e.name() == "Alegraíz")
        .expect("falta Alegraíz");
    assert!(alegraiz.is_ally(), "Alegraíz es un aliado, no un enemigo");
    assert_eq!(stats(alegraiz), (8, 0, 3, 2, 1));
    let tharn = map
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .find(|e| e.name() == "Tharn")
        .expect("falta Tharn");
    assert!(tharn.is_npc(), "Tharn es un PNJ");
    assert_eq!(map.wandering, vec!["Skullblight".to_string()]);
}

// 6. A Gólem 8/5/5/5/0 y Centinelas 6/3/2/2/0; B Armadura de Borin; C 100
// oro; D llave; E 2 pociones + 375 oro + Cinturón; F puerta de salida.
#[test]
fn m06_notas() {
    let map = load(6);
    let golem = enemy(&map, "Gólem Corazón de Forja");
    assert_eq!(stats(golem), (8, 5, 5, 5, 0));
    let centinela = enemy(&map, "Centinela de Piedra");
    assert_eq!(stats(centinela), (6, 3, 2, 2, 0));
    assert_eq!(
        treasure(&map, 17, "Armadura de Borin").armor.as_deref(),
        Some("borin")
    );
    assert!(
        map.furniture
            .iter()
            .any(|f| f.room_id == 10 && f.gold_on_destroy == 100)
    );
    assert!(
        map.furniture
            .iter()
            .any(|f| f.room_id == 10 && f.spawnlings_on_destroy == 1)
    );
    assert!(
        map.furniture
            .iter()
            .any(|f| f.room_id == 10 && f.monster_on_destroy.is_some())
    );
    assert_eq!(treasure(&map, 23, "Llave de las cámaras").gold, 0);
    assert_eq!(treasure(&map, 13, "Provisiones del área E").gold, 375);
    assert_eq!(
        treasure(&map, 13, "Cinturón del Poder").armor.as_deref(),
        Some("girdle")
    );
    assert_eq!(
        map.wandering,
        vec!["StoneSentry".to_string(), "StoneSentry".to_string()]
    );
    assert_exit(&map, 20, 18);
    assert_no_links(&map, 6);
    assert!(map.room_notes.is_empty(), "las notas son privadas");
}

// 7. A 50 oro + poción; B 150 + elixir + brazalete; C Simio Gigante;
// D Cadmila 8/4/3/6/3.
#[test]
fn m07_notas() {
    let map = load(7);
    assert_eq!(treasure(&map, 6, "Árbol hueco").gold, 50);
    assert_eq!(treasure(&map, 5, "Raptor liberado").gold, 150);
    assert_eq!(
        treasure(&map, 5, "Raptor liberado").potion.as_deref(),
        Some("Elixir de pasos de araña")
    );
    assert!(
        map.effects.iter().any(|e| e.id == "premio_raptor"
            && e.actions.iter().any(|a| matches!(
                a,
                rolegame::map::EffectAction::GiveArtifact(id) if id == "brazalete_raptor"
            ))),
        "el Brazalete Raptoguardián se entrega al liberar al Raptor"
    );
    let cadmila = enemy(&map, "Cadmila la Serpiente");
    assert_eq!(stats(cadmila), (8, 4, 3, 6, 3));
    assert!(
        map.effects.iter().any(|e| e.id == "simio_emboscada"),
        "el Simio Gigante aparece al final del turno en la zona C"
    );
    assert_eq!(
        map.wandering,
        vec!["Raptor".to_string(), "Raptor".to_string()]
    );
}

// 8. A cofre con gas (99 + poción); B Ídolo 400; C Groolub 6/3/4/4/5 y
// Cráneo de Zafiros; D cuchillas giratorias.
#[test]
fn m08_notas() {
    let map = load(8);
    let trap = furniture(&map, "Cofre", 26)
        .trap
        .as_ref()
        .expect("gas mortífero");
    assert_eq!(trap.name, "Gas venenoso");
    assert_eq!(trap.damage, 2);
    assert_eq!(treasure(&map, 26, "Cofre con gas").gold, 99);
    assert_eq!(treasure(&map, 17, "Ídolo Dorado").gold, 400);
    assert_eq!(
        treasure(&map, 12, "Cráneo de Zafiros").artifact.as_deref(),
        Some("craneo_zafiros")
    );
    let groolub = enemy(&map, "Gruulob");
    assert_eq!(groolub.identity.race, "Goblin");
    assert_eq!(stats(groolub), (6, 3, 4, 4, 5));
    assert!(
        map.furniture
            .iter()
            .any(|f| f.name.to_lowercase().contains("cuchillas")),
        "nota D: cuchillas giratorias"
    );
    assert_eq!(map.wandering, vec!["Momia".to_string()]);
    assert_exit(&map, 25, 1);
    assert_no_links(&map, 8);
    assert!(map.room_notes.is_empty(), "las notas son privadas");
}

// 9. A mummies arcanas; B Filo del Fantasma; C 250 + poción; D pergamino;
// E biblioteca 850 + 2 pociones; F libro.
#[test]
fn m09_notas() {
    let map = load(9);
    let momia = enemy(&map, "Momia Arcana");
    assert_eq!(stats(momia), (6, 4, 4, 4, 0));
    let spells: Vec<&str> = momia
        .terror_spells
        .iter()
        .map(|s| s.name.as_str())
        .collect();
    for spell in ["Canalizar el Terror", "Agarre Trepador", "Bola de Fuego"] {
        assert!(spells.contains(&spell), "falta {spell}");
    }
    assert_eq!(
        treasure(&map, 10, "Filo del Fantasma").weapon.as_deref(),
        Some("Filo del Fantasma")
    );
    assert_eq!(treasure(&map, 12, "Cofre de la necrópolis").gold, 250);
    assert_eq!(treasure(&map, 13, "Biblioteca derruida").gold, 850);
    assert_eq!(
        treasure(&map, 13, "Segunda poción de la biblioteca").gold,
        0
    );
    assert_eq!(map.wandering, vec!["ArcaneMummy".to_string()]);
    assert_room_note(&map, 13, "Las paredes se estremecen");
    assert_room_note(&map, 13, "Momias envueltas en pergaminos arcanos");
    assert_no_links(&map, 9);
    assert!(map.exit.is_none(), "el objetivo no es escapar");
}

// 10. A la Bruja Fática (PNJ no modelada) y su choza rodeada de trampas.
#[test]
fn m10_notas() {
    let map = load(10);
    assert!(map.room_ids.iter().flatten().any(|r| *r == 19));
    assert!(
        count_traps(&map, TrapType::Spear) >= 2,
        "la choza está rodeada de trampas"
    );
    assert_eq!(
        map.wandering,
        vec!["Abomination".to_string(), "Abomination".to_string()]
    );
}

// 11. A armas oxidadas; B placa y gárgola; C historia; D crisálida con
// Poción de Sabiduría; E guardianes 6/5/4/3/0 y bendición del estanque.
#[test]
fn m11_notas() {
    let map = load(11);
    assert_eq!(treasure(&map, 26, "Estante de armas oxidadas").gold, 0);
    assert!(enemy(&map, "Gárgola de la placa").dormant);
    let cocoons: Vec<_> = map
        .furniture
        .iter()
        .filter(|f| f.room_id == 16 && f.name.to_lowercase().contains("crisálida"))
        .collect();
    assert_eq!(cocoons.len(), 3);
    assert!(
        cocoons
            .iter()
            .any(|f| f.potion_on_destroy.as_deref() == Some("Poción de sabiduría ancestral"))
    );
    assert_eq!(
        cocoons
            .iter()
            .filter(|f| f.spawnlings_on_destroy == 1)
            .count(),
        2
    );
    let guardianes: Vec<&Entity> = map
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .filter(|e| e.identity.name == "Guardián del Estanque")
        .collect();
    assert_eq!(guardianes.len(), 3, "tres guardianes");
    assert!(guardianes.iter().all(|e| stats(e) == (6, 5, 4, 3, 0)));
    assert_eq!(
        map.wandering,
        vec!["Zombie".to_string(), "Zombie".to_string()]
    );
}

// 12. Gretzl 6/4/3/5/6 y su desgarro bloqueado; la Tiara lo sella.
#[test]
fn m12_notas() {
    let map = load(12);
    let gretzl = enemy(&map, "Gretzl la Oradora");
    assert_eq!(stats(gretzl), (6, 4, 3, 5, 6));
    assert!(gretzl.terror_spells.len() >= 2, "hechizos de Terror");
    let blocked = map
        .tiles
        .iter()
        .filter(|t| matches!(t, Tile::Blocked))
        .count();
    assert!(blocked >= 4, "la Fisura está bloqueada por fuego arcano");
    assert!(map.stairs().len() >= 4);
}

// 13. A 300 + 2 aguas + poción; B 300 + poción; C tres pozos de 250;
// D crisálidas + elixir; E cofre con vapor (125 + sabiduría).
#[test]
fn m13_notas() {
    let map = load(13);
    assert_eq!(treasure(&map, 5, "Tumba del área A").gold, 300);
    assert_eq!(
        treasure(&map, 5, "Agua Bendita 1").potion.as_deref(),
        Some("Poción de curación")
    );
    assert_eq!(treasure(&map, 13, "Libro de alquimia hueco").gold, 300);
    for pozo in ["Pozo 1", "Pozo 2", "Pozo 3"] {
        assert_eq!(treasure(&map, 6, pozo).gold, 250);
    }
    let cocoons: Vec<_> = map
        .furniture
        .iter()
        .filter(|f| f.room_id == 16 && f.name.to_lowercase().contains("crisálida"))
        .collect();
    assert!(cocoons.iter().any(|f| f.spawnlings_on_destroy == 4));
    assert!(
        cocoons
            .iter()
            .any(|f| f.potion_on_destroy.as_deref() == Some("Elixir de Vida"))
    );
    assert_eq!(treasure(&map, 19, "Cofre con vapor venenoso").gold, 125);
    let trap = furniture(&map, "Cofre", 19)
        .trap
        .as_ref()
        .expect("vapor venenoso");
    assert_eq!(trap.damage, 1);
    assert_eq!(map.wandering, vec!["Skullblight".to_string()]);
    assert_exit(&map, 11, 16);
    assert_no_links(&map, 13);
    assert!(map.room_notes.is_empty(), "las notas son privadas");
}

// 14. Vástago Putrefacto 0/5/5/12/0 inmune a dormir y Zarzillos 6/3/2/2/0.
#[test]
fn m14_notas() {
    let map = load(14);
    let vastago = enemy(&map, "Vástago Putrefacto");
    assert_eq!(stats(vastago), (0, 5, 5, 12, 0));
    let zarzillos = map
        .entity_placements
        .iter()
        .filter(|p| p.entity.identity.name == "Zarzillo")
        .count();
    assert_eq!(zarzillos, 4, "cuatro Zarzillos");
    for p in &map.entity_placements {
        if p.entity.identity.name == "Zarzillo" {
            assert_eq!(stats(&p.entity), (6, 3, 2, 2, 0));
        }
    }
    assert!(map.stairs().len() >= 4);
}

// 15. A cofre 200 + 2 pociones con ácido; B cofre de la gárgola; Bakabri
// 8/3/4/4/5 en el Puente.
#[test]
fn m15_notas() {
    let map = load(15);
    assert_eq!(treasure(&map, 16, "Cofre A").gold, 200);
    assert_eq!(
        treasure(&map, 16, "Segunda poción del Cofre A")
            .potion
            .as_deref(),
        Some("Poción de curación")
    );
    let acid = furniture(&map, "Cofre", 16).trap.as_ref().expect("ácido");
    assert_eq!(acid.name, "Ácido corrosivo");
    assert_eq!(acid.damage, 2);
    assert_eq!(treasure(&map, 23, "Cofre de la Gárgola").gold, 200);
    assert_eq!(
        treasure(&map, 23, "Cofre de la Gárgola").potion.as_deref(),
        Some("Elixir de pasos de araña")
    );
    let bakabri = enemy(&map, "Bakabri el Cruel");
    assert_eq!(stats(bakabri), (8, 3, 4, 4, 5));
    assert!(enemy(&map, "Gárgola del cofre").dormant);
    assert_eq!(map.wandering, vec!["Guerrero del Terror".to_string()]);
    assert_exit(&map, 13, 2);
    assert_no_links(&map, 15);
    assert!(map.room_notes.is_empty(), "las notas son privadas");
}

// 16. La Fisura de la Realidad bloqueada y la Tiara + Cráneo la sellan.
#[test]
fn m16_notas() {
    let map = load(16);
    let blocked = map
        .tiles
        .iter()
        .filter(|t| matches!(t, Tile::Blocked))
        .count();
    assert!(blocked >= 4, "Fisura de la Realidad");
    assert_eq!(
        map.entity_placements
            .iter()
            .filter(|p| p.entity.is_hero())
            .count(),
        4
    );
    assert!(map.stairs().len() >= 4);
    assert!(
        map.exit.is_none(),
        "el objetivo es sellar el desgarro, no escapar"
    );
    assert_no_links(&map, 16);
    assert!(map.room_notes.is_empty(), "las notas son privadas");
}

/// Resumen transversal de las secciones de enlace de la campaña.
#[test]
fn salidas_enlaces_y_notas_publicas() {
    let exits = [
        (4, 21, 16),
        (6, 20, 18),
        (8, 25, 1),
        (13, 11, 16),
        (15, 13, 2),
    ];
    for (n, x, y) in exits {
        assert_exit(&load(n), x, y);
    }
    for n in [1, 2, 3, 5, 7, 9, 10, 11, 12, 14, 16] {
        assert!(load(n).exit.is_none(), "m{n:02}: no debe tener [EXIT]");
    }

    // Delthrak no usa Trampillas enlazadas ni túneles de hielo.
    for n in 1..=16 {
        assert_no_links(&load(n), n);
    }

    let m4 = load(4);
    assert_eq!(m4.room_notes.len(), 1, "m04: una nota pública");
    let m9 = load(9);
    assert_eq!(m9.room_notes.len(), 1, "m09: una nota pública");
    for n in [1, 2, 3, 5, 6, 7, 8, 10, 11, 12, 13, 14, 15, 16] {
        assert!(
            load(n).room_notes.is_empty(),
            "m{n:02}: las notas son privadas"
        );
    }
}
