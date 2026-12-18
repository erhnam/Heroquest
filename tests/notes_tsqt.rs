//! Comprobaciones de las NOTAS A–F de El Tormento de la Reina de los
//! Espíritus (`maps/tsqt`). Cada test sigue las letras del libro de misiones
//! y comprueba los objetos, trampas, jefes y puertas que el motor sí puede
//! representar. Las reglas especiales no modeladas quedan documentadas en el
//! resumen de la tarea (no se inventan entidades para simularlas).

use rolegame::entity::Entity;
use rolegame::map::{
    EffectAction, EffectCondition, EffectTrigger, ExitRequirement, Map, SpecialTreasure, Tile,
};

fn mission(n: u32) -> Map {
    let path = format!("maps/tsqt/mision{n:02}.txt");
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

fn enemy_race<'a>(map: &'a Map, race: &str) -> Vec<&'a Entity> {
    map.entity_placements
        .iter()
        .map(|p| &p.entity)
        .filter(|e| e.identity.race.eq_ignore_ascii_case(race))
        .collect()
}

fn furniture_trap<'a>(map: &'a Map, room: u32, name: &str) -> &'a str {
    map.furniture
        .iter()
        .find(|f| f.room_id == room && f.name == name && f.trap.is_some())
        .and_then(|f| f.trap.as_ref())
        .map(|t| t.name.as_str())
        .unwrap_or_else(|| panic!("falta la trampa de {name} en la sala {room}"))
}

/// Puerta secreta que toca la sala indicada por cualquiera de sus dos lados.
fn has_secret_door_to(map: &Map, room: u32) -> bool {
    map.doors.iter().filter(|d| d.secret).any(|d| {
        let cells = if d.dir == 0 {
            [(d.x, d.y), (d.x + 1, d.y)]
        } else {
            [(d.x, d.y), (d.x, d.y + 1)]
        };
        cells.iter().any(|(x, y)| map.room_id_at(*x, *y) == room)
    })
}

#[test]
fn m01_notas_a_b_c_e() {
    let map = mission(1);

    // A: el estante de armas está roto (no entrega armas) y hay esqueletos.
    assert!(map.furniture.iter().any(|f| f.name == "Estante de armas"));
    let room2 = treasures(&map, 2);
    assert!(
        room2.iter().all(|t| t.weapon.is_none()),
        "el estante de A no debe dar armas"
    );
    assert!(!enemy_race(&map, "skeleton").is_empty());

    // B: cofre vacío con aguja envenenada.
    assert_eq!(furniture_trap(&map, 5, "Cofre"), "Aguja envenenada");
    let b = treasures(&map, 5);
    assert!(b.iter().any(|t| t.gold == 0));

    // C: cofre vacío con gas venenoso.
    assert_eq!(furniture_trap(&map, 12, "Cofre"), "Gas venenoso");
    assert!(treasures(&map, 12).iter().any(|t| t.gold == 0));

    // E: puerta secreta y cofre sin trampa con 220 oro + poción.
    assert!(has_secret_door_to(&map, 23), "falta la puerta secreta de E");
    assert!(
        map.furniture
            .iter()
            .filter(|f| f.room_id == 23 && f.name == "Cofre")
            .all(|f| f.trap.is_none())
    );
    let e = treasures(&map, 23);
    assert!(e.iter().any(|t| t.gold == 220 && t.potion.is_some()));
}

#[test]
fn m02_notas_a_b_c_d() {
    let map = mission(2);

    // A: la escalera que baja al siguiente nivel.
    assert!(!map.stairs().is_empty(), "falta la escalera de A");

    // B: 100 monedas escondidas en la estantería.
    assert!(treasures(&map, 9).iter().any(|t| t.gold == 100));

    // C: falso cuarto del tesoro con foso y cofre con trampa de Bola en Llamas.
    assert_eq!(furniture_trap(&map, 15, "Cofre"), "Bola en Llamas");
    assert!(
        matches!(map.tile_at(8, 14), Some(Tile::Pit { .. })),
        "falta el foso de la nota C"
    );
    assert_eq!(map.room_id_at(8, 13), 15, "el foso está junto a la sala C");

    // D: el escritorio del Guerrero del Terror guarda 250 monedas.
    assert!(treasures(&map, 20).iter().any(|t| t.gold == 250));
}

#[test]
fn m03_notas_a_c_d_e_f() {
    let map = mission(3);

    // A: el Guerrero del Terror que da órdenes a los goblins.
    assert_eq!(enemy_race(&map, "terrorwarrior").len(), 1);

    // C: equipo de Sigill: escudo y espada larga en el estante.
    let c = treasures(&map, 13);
    assert!(c.iter().any(|t| t.armor.as_deref() == Some("shield")));
    assert!(
        c.iter()
            .any(|t| t.weapon.as_deref() == Some("Espada larga"))
    );

    // D: momia escondida tras la estantería.
    assert_eq!(enemy_race(&map, "mummy").len(), 1);

    // E: Kavra = Guerrero del Terror +1 Defensa, Rayo Mortífero y Bola en Llamas.
    let kavra = enemy(&map, "Kavra");
    assert_eq!(kavra.combat.attack, 4);
    assert_eq!(kavra.combat.defense, 5);
    assert_eq!(kavra.vitality.body, 3);
    assert_eq!(kavra.vitality.mind, 3);
    assert_eq!(kavra.fixed_movement, 7);
    let terror: Vec<&str> = kavra
        .terror_spells
        .iter()
        .map(|s| s.name.as_str())
        .collect();
    assert!(terror.contains(&"Rayo Mortífero"));
    assert!(terror.contains(&"Bola en Llamas"));

    // F: compartimento oculto con 300 monedas y el Talismán (poción aproximada).
    assert!(treasures(&map, 23).iter().any(|t| t.gold == 300));
}

#[test]
fn m04_notas_c_d() {
    let map = mission(4);

    // C: dos cofres con aguja envenenada y 80 monedas cada uno.
    assert_eq!(furniture_trap(&map, 3, "Cofre"), "Aguja envenenada");
    assert_eq!(furniture_trap(&map, 16, "Cofre"), "Aguja envenenada");
    assert!(treasures(&map, 3).iter().any(|t| t.gold == 80));
    assert!(treasures(&map, 16).iter().any(|t| t.gold == 80));

    // D: cofre con trampa mágica, dos puertas secretas y Valentía.
    assert_eq!(furniture_trap(&map, 23, "Cofre"), "Dormir");
    let secretas: Vec<_> = map
        .doors
        .iter()
        .filter(|d| d.secret)
        .filter(|d| {
            let cells = if d.dir == 0 {
                [(d.x, d.y), (d.x + 1, d.y)]
            } else {
                [(d.x, d.y), (d.x, d.y + 1)]
            };
            cells.iter().any(|(x, y)| map.room_id_at(*x, *y) == 23)
        })
        .collect();
    assert_eq!(secretas.len(), 2, "la nota D abre ambas puertas secretas");
    assert!(
        treasures(&map, 23)
            .iter()
            .any(|t| t.scroll.as_deref() == Some("Valentía"))
    );
}

#[test]
fn m05_notas_c_e() {
    let map = mission(5);

    // C: la abominación del potro; primera búsqueda: Hoja Fantasma y Ballesta.
    assert_eq!(enemy_race(&map, "abomination").len(), 1);
    let c = treasures(&map, 5);
    assert!(c.iter().any(|t| t.label == "Hoja Fantasma"));
    assert!(c.iter().any(|t| t.weapon.as_deref() == Some("Ballesta")));

    // E: puerta secreta a la Misión 6 y 200 monedas del escondite de Udren.
    assert!(has_secret_door_to(&map, 16));
    assert!(treasures(&map, 16).iter().any(|t| t.gold == 200));
}

#[test]
fn m06_notas_a_b() {
    let map = mission(6);

    // A: dos gárgolas, cada una con media llave de ónix.
    let gargolas: Vec<_> = map
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .filter(|e| e.identity.name == "Gárgola de la Llave")
        .collect();
    assert_eq!(gargolas.len(), 2);

    // B: tres cofres con trampa de Bola en Llamas; dos pergaminos de Valentía.
    assert_eq!(furniture_trap(&map, 4, "Cofre"), "Bola en Llamas");
    assert_eq!(furniture_trap(&map, 12, "Cofre"), "Bola en Llamas");
    assert_eq!(furniture_trap(&map, 16, "Cofre"), "Bola en Llamas");
    let valentia = [4, 12, 16]
        .into_iter()
        .flat_map(|r| treasures(&map, r))
        .filter(|t| t.scroll.as_deref() == Some("Valentía"))
        .count();
    assert_eq!(valentia, 2);

    // Salida oeste: exige unir las dos mitades (objetivo con [EFFECT]).
    assert_eq!(map.exit_requires, ExitRequirement::Objective);
    let halves: Vec<_> = map
        .effects
        .iter()
        .filter(|effect| effect.trigger == EffectTrigger::Kill)
        .collect();
    assert_eq!(halves.len(), 3, "dos mitades y la unión");
    for flag in ["mitad_pasillo", "mitad_sala"] {
        assert!(halves.iter().any(|effect| {
            effect
                .actions
                .iter()
                .any(|action| action == &EffectAction::SetFlag(flag.to_string()))
        }));
    }
    let union = halves
        .iter()
        .find(|effect| effect.id == "llave_onix")
        .expect("efecto de unión");
    assert_eq!(
        union.requires,
        vec![
            EffectCondition::HasFlag("mitad_pasillo".into()),
            EffectCondition::HasFlag("mitad_sala".into()),
        ]
    );
    assert!(
        union
            .actions
            .iter()
            .any(|action| matches!(action, EffectAction::MarkObjective))
    );
    assert!(
        union.actions.iter().any(|action| {
            matches!(action, EffectAction::GiveKey(key) if key == "Llave de Ónix")
        })
    );
}

#[test]
fn m07_notas_a_b_c_d() {
    let map = mission(7);

    // A: Guerreros del Terror no muertos con 1 dado menos de Defensa.
    let terrores = enemy_race(&map, "terrorwarrior");
    assert_eq!(terrores.len(), 1);
    assert_eq!(terrores[0].combat.defense, 3);

    // B: una momia en cada una de las dos salas B (4 y 13 tras alinear con el
    // tablero común: la sala B superior ocupa las salas 4 y 5 del tablero).
    let mummies: Vec<_> = enemy_race(&map, "mummy");
    assert!(
        mummies
            .iter()
            .any(|e| map.room_id_at(e.position.x, e.position.y) == 4)
    );
    assert!(
        mummies
            .iter()
            .any(|e| map.room_id_at(e.position.x, e.position.y) == 26)
    );

    // C: pergaminos de Tempestad y Fuego de la Ira en el escritorio.
    let c = treasures(&map, 13);
    assert!(c.iter().any(|t| t.scroll.as_deref() == Some("Tempestad")));
    assert!(
        c.iter()
            .any(|t| t.scroll.as_deref() == Some("Fuego de la Ira"))
    );

    // D: tres cofres de gemas (200 oro) y el Azote de Orcos del espíritu.
    assert!(treasures(&map, 12).iter().any(|t| t.gold == 200));
    assert!(
        treasures(&map, 12)
            .iter()
            .any(|t| t.weapon.as_deref() == Some("Azote de Orcos"))
    );
}

#[test]
fn m08_notas_a_b_c_d() {
    let map = mission(8);

    // A: el Bastón del Mago en el estante podrido.
    assert!(
        treasures(&map, 16)
            .iter()
            .any(|t| t.weapon.as_deref() == Some("Bastón del Mago"))
    );

    // B: la chimenea de llamas azules.
    assert!(
        map.furniture
            .iter()
            .any(|f| f.room_id == 21 && f.name == "Chimenea")
    );

    // C: dos pociones de restablecimiento.
    let pociones = treasures(&map, 26)
        .iter()
        .filter(|t| t.potion.is_some())
        .count();
    assert_eq!(pociones, 2);

    // D: 100 monedas y el mapa mágico del sabio.
    assert!(treasures(&map, 7).iter().any(|t| t.gold == 100));
}

#[test]
fn m09_notas_a_b_c_d() {
    let map = mission(9);

    // A: poción de restablecimiento junto al potro.
    assert!(treasures(&map, 13).iter().any(|t| t.potion.is_some()));

    // B: arsenal orco: hacha de mano y Espada Larga de la Fortuna.
    let b = treasures(&map, 5);
    assert!(b.iter().any(|t| t.weapon.as_deref() == Some("Hacha")));
    assert!(b.iter().any(|t| t.label == "Espada Larga de la Fortuna"));

    // C: el espectro orco que entrega la llave de cobre.
    assert!(
        map.entity_placements.iter().any(|p| p
            .entity
            .identity
            .race
            .eq_ignore_ascii_case("specter"))
    );

    // D: la escalera que sale del Templo Ahogado.
    assert!(
        map.stairs()
            .iter()
            .any(|(x, y)| map.room_id_at(*x, *y) == 6)
    );
}

#[test]
fn m10_notas_a_c() {
    let map = mission(10);

    // A: la gárgola de la Tierra conoce Nube de Terror una vez.
    let gargola = enemy(&map, "Gárgola de la Tierra");
    assert_eq!(gargola.combat.defense, 5);
    assert!(
        gargola
            .terror_spells
            .iter()
            .any(|s| s.name == "Nube de Terror")
    );

    // No hay puertas secretas en esta misión; no debe quedar ninguna entre muros.
    assert!(
        !map.doors.iter().any(|d| d.secret),
        "la Torre de la Tierra no tiene puertas secretas"
    );

    // C: 100 monedas y la Armadura de Borin en el cofre grande.
    let c = treasures(&map, 7);
    assert!(c.iter().any(|t| t.gold == 100));
    assert!(
        c.iter().any(|t| t.armor.as_deref() == Some("borin")),
        "falta la Armadura de Borin de la nota C"
    );
}

#[test]
fn m11_notas_a_d_e() {
    let map = mission(11);

    // A: el cofre de los cuatro orbes azules.
    assert!(
        treasures(&map, 4)
            .iter()
            .any(|t| t.label == "Cofre de orbes")
    );

    // D: la escalera de salida.
    assert!(!map.stairs().is_empty());

    // E: 200 monedas y el Elixir de Vida.
    let e = treasures(&map, 7);
    assert!(e.iter().any(|t| t.gold == 200));
    assert!(e.iter().any(|t| t.label == "Cofre del Elixir"));
}

#[test]
fn m12_notas_a_c() {
    let map = mission(12);

    // A: el Guerrero del Terror hechicero conoce Miedo y Bola en Llamas.
    let hechicero = enemy(&map, "Hechicero del Terror");
    let terror: Vec<&str> = hechicero
        .terror_spells
        .iter()
        .map(|s| s.name.as_str())
        .collect();
    assert!(terror.contains(&"Miedo"));
    assert!(terror.contains(&"Bola en Llamas"));

    // C: 240 monedas y la Capa de Mago.
    let c = treasures(&map, 13);
    assert!(c.iter().any(|t| t.gold == 240));
    assert!(c.iter().any(|t| t.label == "Cofre de la Capa"));
}

#[test]
fn m13_notas_a_b_c() {
    let map = mission(13);

    // A: cuatro hornos desarmables como trampa.
    let hornos = map
        .furniture
        .iter()
        .filter(|f| f.name == "Forja")
        .filter(|f| f.trap.as_ref().is_some_and(|t| t.name == "Horno"))
        .count();
    assert_eq!(hornos, 4);

    // B: el cofre de los ungüentos protectores.
    assert!(
        treasures(&map, 4)
            .iter()
            .any(|t| t.label == "Cofre de ungüentos")
    );

    // C: 300 monedas y el Anillo de Hechizos (con Bola en Llamas).
    let c = treasures(&map, 10);
    assert!(c.iter().any(|t| t.gold == 300));
    assert!(
        c.iter().any(|t| t.artifact.as_deref() == Some("hechizos")),
        "falta el Anillo de Hechizos de la nota C"
    );
}

#[test]
fn m01_m13_salidas_por_puerta_o_escalera() {
    let exits = [
        (1, (2, 13)),
        (2, (10, 12)),
        (3, (2, 17)),
        (4, (8, 17)),
        (5, (19, 14)),
        (6, (1, 18)),
        (7, (13, 12)),
        (8, (26, 2)),
        (9, (21, 7)),
        (10, (1, 5)),
        (11, (12, 11)),
        (12, (1, 10)),
        (13, (13, 1)),
    ];
    for (n, (x, y)) in exits {
        let map = mission(n);
        assert_eq!(map.exit, Some((x, y)), "misión {n}: salida incorrecta");
        assert!(
            matches!(map.tile_at(x, y), Some(Tile::Floor) | Some(Tile::Stairs)),
            "misión {n}: salida sobre una casilla no transitable ({x}, {y})"
        );
    }

    // Las misiones que terminan bajando o subiendo por una escalera marcan
    // como salida una de sus casillas de escalera.
    for n in [1, 2, 4, 7, 9, 11] {
        let map = mission(n);
        let (x, y) = map.exit.expect("salida de escalera");
        assert!(
            map.is_stairs(x, y),
            "misión {n}: la salida debe ser una escalera ({x}, {y})"
        );
    }

    // La Aguja de los Espíritus se gana derrotando o persuadiendo a la Reina.
    assert!(
        mission(14).exit.is_none(),
        "la misión 14 no debe tener casilla de salida"
    );
}

#[test]
fn tsqt_tuneles_y_notas_publicas() {
    for n in 1..=14 {
        assert!(
            mission(n).trapdoors.is_empty(),
            "misión {n}: no hay trampillas enlazadas en esta expansión"
        );
    }

    // Los torbellinos del área B de la Torre del Aire son un enlace
    // instantáneo sin daño entre las dos habitaciones marcadas con B.
    let torre_aire = mission(12);
    assert_eq!(torre_aire.tunnel_at(2, 3), Some((25, 15)));
    assert_eq!(torre_aire.tunnel_at(25, 15), Some((2, 3)));

    let notes = [
        (1, 12, "Solo un resistente cofre de hierro"),
        (3, 13, "soy Sigill"),
        (3, 23, "cadáver retirado"),
        (7, 12, "ataúd ornamentado"),
        (9, 12, "Azote de Orcos"),
    ];
    for (n, room, needle) in notes {
        let map = mission(n);
        assert!(
            map.room_notes
                .iter()
                .any(|(r, text)| *r == room && text.contains(needle)),
            "misión {n}: falta la nota pública de la sala {room} ({needle})"
        );
    }
    assert!(
        mission(14).room_notes.is_empty(),
        "la Aguja no tiene notas públicas de sala"
    );
}

#[test]
fn m14_notas_a_b_c() {
    let map = mission(14);

    // A: el diario de Nelath.
    assert!(treasures(&map, 5).iter().any(|t| t.label == "Diario"));

    // B: las instrucciones de Zargon en el cofre.
    assert!(
        treasures(&map, 16)
            .iter()
            .any(|t| t.label == "Cofre de Zargon")
    );

    // C: la Reina de los Espíritus (Guerrero del Terror con 6 Cuerpo).
    let reina = enemy(&map, "Reina de los Espíritus");
    assert_eq!(reina.combat.attack, 4);
    assert_eq!(reina.combat.defense, 4);
    assert_eq!(reina.vitality.body, 6);
    assert_eq!(reina.vitality.mind, 3);
    assert_eq!(reina.fixed_movement, 7);
    let terror: Vec<&str> = reina
        .terror_spells
        .iter()
        .map(|s| s.name.as_str())
        .collect();
    for spell in ["Dominación", "Miedo", "Rayo Mortífero", "Tormenta de Fuego"] {
        assert!(terror.contains(&spell), "falta el Terror {spell}");
    }
}
