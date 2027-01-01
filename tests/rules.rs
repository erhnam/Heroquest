//! Tests de reglas. Cada test referencia la sección de REGLAS.md que cubre.

use rolegame::dice::{DiceFace, ScriptedDice};
use rolegame::entity::Position;
use rolegame::entity::hero::{HERO_ARCHETYPES, archetype, normalize_class};
use rolegame::entity::shared::SpellEffect;
use rolegame::entity::{EntityId, EntityType};
use rolegame::game::{Action, Board, Direction, DungeonCard, Event, GameState, Phase};
use rolegame::map::{Map, Tile, TrapType};
use rolegame::turn::HeroTurnState;

fn test_map() -> Map {
    Map::parse(
        "[TILES]\n\
         #####\n\
         #11<#\n\
         #1+2#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 3, 2, 2, Goblin, Minion, -",
    )
    .unwrap()
}

fn board_with_dice(faces: Vec<DiceFace>) -> (Board, ScriptedDice) {
    (Board::new(test_map()), ScriptedDice::new(faces))
}

fn hero_id(board: &Board) -> EntityId {
    board
        .entities
        .iter()
        .find(|e| e.entity_type == EntityType::Hero)
        .unwrap()
        .id
}

fn enemy_id(board: &Board) -> EntityId {
    board
        .entities
        .iter()
        .find(|e| e.entity_type == EntityType::Enemy)
        .unwrap()
        .id
}

fn turn_with(movement: u8) -> HeroTurnState {
    HeroTurnState {
        movement_total: movement,
        movement_remaining: movement,
        moved: false,
        action_taken: false,
        primary_taken: false,
        search_taken: false,
        turn_over: false,
        must_leave: false,
        door_crossed: false,
        allow_split_move: false,
        pending_move: None,
    }
}

// §2 Movimiento: chocar contra un muro no consume movimiento.
#[test]
fn blocked_wall_does_not_consume_movement() {
    let (mut board, mut dice) = board_with_dice(vec![]);
    let hero = hero_id(&board);
    let mut turn = turn_with(6);
    let events = board.move_step(hero, Direction::North, &mut turn, &mut dice);
    assert!(events.iter().any(|e| matches!(e, Event::Blocked { .. })));
    assert_eq!(turn.movement_remaining, 6);
}

// §2: abrir una puerta es gratis (no consume movimiento).
#[test]
fn opening_door_is_free() {
    let (mut board, mut dice) = board_with_dice(vec![]);
    let hero = hero_id(&board);
    // El héroe está en (1,1); la puerta está en (2,2)... colocamos al héroe junto a ella.
    if let Some(entity) = board.entity_mut(hero) {
        entity.position = rolegame::entity::Position::new(1, 2);
    }
    let mut turn = turn_with(6);
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(events.iter().any(|e| matches!(e, Event::DoorOpened { .. })));
    assert_eq!(turn.movement_remaining, 6);
}

// §5.1: el foso hace 1 de daño, termina el turno y permanece.
#[test]
fn pit_deals_damage_and_ends_turn() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #1P<#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let mut dice = ScriptedDice::new(vec![]);
    let mut turn = turn_with(6);
    let body_before = board.entity(hero).unwrap().vitality.body;
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::TrapTriggered { damage: 1, .. }))
    );
    assert!(turn.turn_over);
    assert_eq!(board.entity(hero).unwrap().vitality.body, body_before - 1);
    assert!(board.entity(hero).unwrap().in_pit);
}

// §5.2: la lanza con escudo esquiva, continúa el movimiento y desaparece.
#[test]
fn spear_trap_dodge_continues_and_disappears() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #1^<#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let mut dice = ScriptedDice::new(vec![DiceFace::WhiteShield]);
    let mut turn = turn_with(6);
    let body_before = board.entity(hero).unwrap().vitality.body;
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::TrapTriggered { dodged: true, .. }))
    );
    assert!(!turn.turn_over);
    assert_eq!(board.entity(hero).unwrap().vitality.body, body_before);
    // La trampa desaparece: la casilla es suelo transitable.
    assert!(board.map.is_walkable(2, 1));
}

// §5.2: la lanza con calavera hiere y termina el turno.
#[test]
fn spear_trap_hit_ends_turn() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #1^<#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull]);
    let mut turn = turn_with(6);
    let body_before = board.entity(hero).unwrap().vitality.body;
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(turn.turn_over);
    assert_eq!(board.entity(hero).unwrap().vitality.body, body_before - 1);
}

// §5.3: el bloque movedizo tira 3 dados, no se puede defender y bloquea la casilla.
#[test]
fn falling_block_blocks_tile() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #1@<#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    // 1 calavera de 3 dados.
    let mut dice = ScriptedDice::new(vec![
        DiceFace::Skull,
        DiceFace::WhiteShield,
        DiceFace::WhiteShield,
    ]);
    let mut turn = turn_with(6);
    let body_before = board.entity(hero).unwrap().vitality.body;
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    // El héroe queda sobre los escombros y debe salir: el turno no termina aún.
    assert!(!turn.turn_over);
    assert!(turn.must_leave);
    assert_eq!(board.entity(hero).unwrap().position, Position::new(2, 1));
    assert_eq!(board.entity(hero).unwrap().vitality.body, body_before - 1);
    assert!(!board.map.is_walkable(2, 1));
    // No puede actuar entre escombros, pero sí salir.
    let mut blocked_turn = turn_with(6);
    blocked_turn.must_leave = true;
    let events = board.search_traps(hero, &mut blocked_turn);
    assert!(events.iter().any(|e| matches!(e, Event::SearchResult(_))));
    let events = board.move_step(hero, Direction::West, &mut turn, &mut dice);
    assert!(!events.iter().any(|e| matches!(e, Event::Blocked { .. })));
    assert!(turn.turn_over);
    assert!(!turn.must_leave);
}

// §4.6: el Enano desactiva con cualquier cara menos escudo negro.
#[test]
fn dwarf_disarms_unless_black_shield() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #1^<#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Dwarf, Dwarf, short_sword",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    // Descubrir primero.
    let mut dice = ScriptedDice::new(vec![DiceFace::WhiteShield]);
    let mut turn = turn_with(6);
    board.search_traps(hero, &mut turn);
    let mut turn = turn_with(6);
    let events = board.disarm(hero, Direction::East, &mut turn, &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::TrapDisarmed { .. }))
    );
}

// §4.6: sin herramientas no se puede desactivar.
#[test]
fn disarm_without_tools_is_blocked() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #1^<#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let mut dice = ScriptedDice::new(vec![DiceFace::WhiteShield]);
    let mut turn = turn_with(6);
    board.search_traps(hero, &mut turn);
    let mut turn = turn_with(6);
    let events = board.disarm(hero, Direction::East, &mut turn, &mut dice);
    assert!(events.iter().any(|e| matches!(e, Event::Blocked { .. })));
}

// §4.5: buscar trampas exige que no haya monstruos visibles.
#[test]
fn search_traps_blocked_with_visible_monsters() {
    let map = Map::parse(
        "[TILES]\n\
         ####\n\
         #12#\n\
         ####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 2, Goblin, Minion, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let mut turn = turn_with(6);
    let events = board.search_traps(hero, &mut turn);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::SearchResult(text) if text.contains("monstruos")
    )));
}

// §4.5: buscar trampas y puertas secretas solo afecta a la MISMA habitación
// del Héroe, no a habitaciones contiguas aunque estén visibles.
#[test]
fn search_only_affects_heroes_current_room() {
    let make = |hero_x: i32, hero_room: u32| {
        Map::parse(&format!(
            "[TILES]\n\
             ##########\n\
             #11122^2.#\n\
             #1112222.#\n\
             ##########\n\
             [ENTITIES]\n\
             Hero, {hero_x}, 1, {hero_room}, Human, Barbarian, broad_sword\n\
             [DOORS]\n\
             7, 1, E, secreta"
        ))
        .unwrap()
    };
    // Héroe en la sala 1 con la sala 2 visible al otro lado.
    let mut board = Board::new(make(2, 1));
    board.activate_room(2);
    let hero = hero_id(&board);
    let events = board.search_secret_doors(hero, &mut turn_with(6));
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::SecretDoorDiscovered { .. })),
        "no debe descubrir la puerta secreta de la sala contigua: {events:?}"
    );
    assert!(board.map.doors[0].secret);
    let events = board.search_traps(hero, &mut turn_with(6));
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::TrapDiscovered { .. })),
        "no debe descubrir la trampa de la sala contigua: {events:?}"
    );

    // El mismo héroe dentro de la sala 2 sí encuentra lo que hay en ella.
    let mut board = Board::new(make(5, 2));
    board.activate_room(2);
    let hero = hero_id(&board);
    let events = board.search_secret_doors(hero, &mut turn_with(6));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::SecretDoorDiscovered { .. })),
        "en la sala correcta sí debe descubrir la puerta: {events:?}"
    );
    let events = board.search_traps(hero, &mut turn_with(6));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::TrapDiscovered { .. })),
        "en la sala correcta sí debe descubrir la trampa: {events:?}"
    );
}

// §7: el héroe mata con calaveras y el monstruo no se defiende sin escudos negros.
#[test]
fn hero_kills_goblin_with_skulls() {
    let map = Map::parse(
        "[TILES]\n\
         ####\n\
         #12#\n\
         ####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 2, Goblin, Minion, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    // 3 dados de Espada Ancha: 1 calavera; defensa goblin 1 dado: blanco (no bloquea).
    let mut dice = ScriptedDice::new(vec![
        DiceFace::Skull,
        DiceFace::WhiteShield,
        DiceFace::WhiteShield,
        DiceFace::WhiteShield,
    ])
    .with_fallback_face(DiceFace::WhiteShield);
    let mut turn = turn_with(6);
    assert!(board.can_attack(hero, enemy));
    board.attack_action(hero, enemy, Some(&mut turn), &mut dice);
    board.remove_dead(&mut dice);
    assert!(board.entity(enemy).is_none());
}

// §7: la defensa del héroe usa escudos blancos (2 dados base).
#[test]
fn hero_defends_with_white_shields() {
    let map = Map::parse(
        "[TILES]\n\
         ####\n\
         #12#\n\
         ####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 2, Orc, Warrior, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    // Orco ataca con 3 dados: 2 calaveras. Héroe defiende con 2 dados: 2 blancos.
    let mut dice = ScriptedDice::new(vec![
        DiceFace::Skull,
        DiceFace::Skull,
        DiceFace::BlackShield,
        DiceFace::WhiteShield,
        DiceFace::WhiteShield,
    ]);
    let body_before = board.entity(hero).unwrap().vitality.body;
    board.attack_action(enemy, hero, None, &mut dice);
    assert_eq!(board.entity(hero).unwrap().vitality.body, body_before);
}

// §8/Anexo D: el Oso Polar de Guerra ataca dos veces.
#[test]
fn polar_war_bear_attacks_twice() {
    let map = Map::parse(
        "[TILES]\n\
         ####\n\
         #12#\n\
         ####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 2, PolarWarBear, Minion, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    assert_eq!(board.entity(enemy).unwrap().attacks_per_turn(), 2);
    // 4 dados x2 con todo calaveras; defensa 2 blancos cada vez.
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull]).with_fallback_face(DiceFace::Skull);
    let body_before = board.entity(hero).unwrap().vitality.body;
    board.attack_action(enemy, hero, None, &mut dice);
    assert!(board.entity(hero).unwrap().vitality.body < body_before);
}

// §4.2/Anexo B: los hechizos son de un solo uso y curan con tope.
#[test]
fn spells_single_use_and_heal_caps() {
    let map = Map::parse(
        "[TILES]\n\
         ####\n\
         #11#\n\
         ####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Mage, dagger",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    if let Some(entity) = board.entity_mut(hero) {
        entity.spells = rolegame::entity::shared::spell::by_element(
            rolegame::entity::shared::spell::SpellElement::Water,
        );
        entity.spell_used = vec![false; entity.spells.len()];
    }
    let spell_index = board
        .entity(hero)
        .unwrap()
        .spells
        .iter()
        .position(|s| s.name == "Agua Milagrosa")
        .unwrap();
    if let Some(entity) = board.entity_mut(hero) {
        entity.take_damage(2);
    }
    let mut dice = ScriptedDice::new(vec![]);
    let mut turn = turn_with(6);
    board.cast_spell(hero, spell_index, Some(hero), Some(&mut turn), &mut dice);
    let entity = board.entity(hero).unwrap();
    assert_eq!(entity.vitality.body, entity.vitality.max_body);
    assert!(entity.spell_used[spell_index]);
    // Segundo lanzamiento: bloqueado por uso.
    let mut turn = turn_with(6);
    let events = board.cast_spell(hero, spell_index, Some(hero), Some(&mut turn), &mut dice);
    assert!(events.iter().any(|e| matches!(e, Event::Info(_))));
}

// Anexo A: el catálogo de héroes incluye las 12 clases de expansiones.
#[test]
fn hero_catalog_covers_expansions() {
    assert!(HERO_ARCHETYPES.len() >= 12);
    for class in [
        "Barbarian",
        "Dwarf",
        "Elfo",
        "Mage",
        "Knight",
        "Rogue",
        "Monk",
        "Bard",
        "Druid",
        "Warlock",
        "Berserker",
        "Explorer",
        "Ranger",
    ] {
        assert!(archetype(class).is_some(), "falta {class}");
        assert_eq!(normalize_class(class), class);
    }
}

// La furia del Berserker da +1 dado cuando está herido.
#[test]
fn berserker_rage_bonus() {
    let map = Map::parse(
        "[TILES]\n\
         ####\n\
         #11#\n\
         ####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Berserker, broad_sword",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    assert_eq!(board.entity(hero).unwrap().attack_dice(), 3);
    if let Some(entity) = board.entity_mut(hero) {
        entity.take_damage(1);
    }
    assert_eq!(board.entity(hero).unwrap().attack_dice(), 4);
}

// Los héroes pueden pasar por encima de otros héroes (pero no terminar ahí).
#[test]
fn hero_passes_through_other_heroes() {
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #1111#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Rogue, short_sword\n\
         Hero, 2, 1, 1, Human, Barbarian, broad_sword\n\
         Hero, 3, 1, 1, Dwarf, Dwarf, short_sword",
    )
    .unwrap();
    let mut board = Board::new(map);
    let rogue = board
        .entities
        .iter()
        .find(|e| e.identity.class == "Rogue")
        .unwrap()
        .id;
    let mut dice = ScriptedDice::new(vec![]);
    let mut turn = turn_with(6);
    // Paso a la casilla del Bárbaro: permitido (quedan 5 para salir).
    let events = board.move_step(rogue, Direction::East, &mut turn, &mut dice);
    assert!(!events.iter().any(|e| matches!(e, Event::Blocked { .. })));
    // Pero no puede actuar compartiendo casilla.
    let mut turn2 = turn_with(6);
    let events = board.search_traps(rogue, &mut turn2);
    assert!(events.iter().any(|e| matches!(e, Event::SearchResult(_))));
}

// La Exploradora resuelve trampas como con herramientas, sin llevarlas y
// sin desactivarlas: si acierta la tirada sale ilesa y la trampa queda
// descubierta y activa para el resto.
#[test]
fn explorer_resolves_traps_like_tools_without_disabling_them() {
    fn explorer_map(tile: char) -> Map {
        Map::parse(&format!(
            "[TILES]\n\
             #####\n\
             #1{tile}<#\n\
             #####\n\
             [ENTITIES]\n\
             Hero, 1, 1, 1, Human, Explorer, short_sword"
        ))
        .unwrap()
    }

    // Acierto (escudo blanco): esquiva el foso, no cae y el foso sigue activo
    // pero descubierto e identificado para los demás.
    let mut board = Board::new(explorer_map('P'));
    let hero = hero_id(&board);
    assert!(
        !board.entity(hero).unwrap().has_tools,
        "la Exploradora no lleva herramientas"
    );
    assert!(board.entity(hero).unwrap().identity.can_always_disarm);
    let mut dice = ScriptedDice::new(vec![DiceFace::WhiteShield]);
    let mut turn = turn_with(6);
    let body_before = board.entity(hero).unwrap().vitality.body;
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert_eq!(board.entity(hero).unwrap().vitality.body, body_before);
    assert!(!board.entity(hero).unwrap().in_pit);
    assert!(!turn.turn_over);
    assert_eq!(
        board.entity(hero).unwrap().position,
        Position::new(1, 1),
        "al esquivar se queda antes del foso, no dentro"
    );
    assert_eq!(
        turn.movement_remaining, 5,
        "solo gasta el paso intentado: puede seguir con el movimiento restante"
    );
    // Con el movimiento restante puede rodear el foso y seguir su camino.
    let mut turn = turn_with(5);
    let move_events = board.move_step(hero, Direction::South, &mut turn, &mut dice);
    assert!(
        !turn.turn_over,
        "el movimiento restante sigue disponible: {:?}",
        move_events.iter().map(Event::text).collect::<Vec<_>>()
    );
    assert!(matches!(
        board.map.tile_at(2, 1),
        Some(rolegame::map::Tile::Pit {
            discovered: true,
            active: true,
            identified: true,
        })
    ));
    assert!(
        events.iter().any(|e| matches!(
            e,
            Event::TrapTriggered {
                dodged: true,
                faces,
                ..
            } if faces.len() == 1
        )),
        "la tirada de la Exploradora debe verse como tirada de dado"
    );
    assert!(
        events.iter().any(|e| matches!(
            e,
            Event::Info(text) if text.contains("resuelve la trampa") && text.contains("sin desactivarla")
        )),
        "eventos: {:?}",
        events.iter().map(Event::text).collect::<Vec<_>>()
    );

    // Fallo (calavera): la trampa se activa normalmente.
    let mut board = Board::new(explorer_map('P'));
    let hero = hero_id(&board);
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull]);
    let mut turn = turn_with(6);
    let body_before = board.entity(hero).unwrap().vitality.body;
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert_eq!(board.entity(hero).unwrap().vitality.body, body_before - 1);
    assert!(board.entity(hero).unwrap().in_pit);
    assert!(turn.turn_over);

    // Trampa de lanza: si acierta tampoco desaparece ni se desactiva.
    let mut board = Board::new(explorer_map('^'));
    let hero = hero_id(&board);
    let mut dice = ScriptedDice::new(vec![DiceFace::BlackShield]);
    let mut turn = turn_with(6);
    let body_before = board.entity(hero).unwrap().vitality.body;
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert_eq!(board.entity(hero).unwrap().vitality.body, body_before);
    assert!(!turn.turn_over);
    assert!(matches!(
        board.map.tile_at(2, 1),
        Some(rolegame::map::Tile::Trap {
            discovered: true,
            active: true,
            ..
        })
    ));
}

// Amazona (clase interna Explorer): Lanza de Guerra, Danza de combate
// (mover antes y después de la acción) y Reflejos de Jaguar (1/misión).
#[test]
fn amazon_spear_split_move_and_jaguar_reflexes() {
    use rolegame::entity::hero::new_hero;

    let amazon = new_hero("Human", "Amazona", None, Position::new(1, 1), 1);
    assert_eq!(amazon.identity.class, "Explorer");
    assert_eq!(amazon.identity.name, "Amazona");
    assert_eq!(
        (
            amazon.vitality.max_body,
            amazon.vitality.max_mind,
            amazon.combat.defense
        ),
        (7, 3, 2)
    );
    assert_eq!(normalize_class("Amazon"), "Explorer");
    assert_eq!(normalize_class("Exploradora"), "Explorer");
    let spear = amazon.weapon.as_ref().expect("Lanza de Guerra");
    assert_eq!(spear.name, "Lanza de Guerra");
    assert_eq!(spear.attack_dice, 3);
    assert!(spear.allows_diagonal);
    assert!(!amazon.abilities.agile, "Danza de combate no es Ágil");

    // Danza de combate: moverse, atacar y volver a moverse si queda movimiento.
    let split_map = Map::parse(
        "[TILES]\n\
         #########\n\
         #1111111#\n\
         #########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Amazona, lanza_de_guerra\n\
         Enemy, 5, 1, 1, Goblin, Minion, -",
    )
    .unwrap();
    let dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull);
    let mut game = GameState::with_dice(split_map, Box::new(dice));
    let hero = game.current_hero_id().unwrap();
    game.apply(Action::RollMove { faces: vec![6, 6] });
    for _ in 0..3 {
        game.apply(Action::Step(Direction::East));
    }
    let enemy = game.board.living_enemies()[0];
    if let Some(e) = game.board.entity_mut(enemy) {
        e.vitality.body = 10;
        e.vitality.max_body = 10;
    }
    game.apply(Action::Attack(enemy));
    game.apply(Action::Step(Direction::West));
    assert_eq!(
        game.board.entity(hero).unwrap().position,
        Position::new(3, 1),
        "puede volver a moverse después de atacar"
    );

    fn melee_map() -> Map {
        Map::parse(
            "[TILES]\n\
             ####\n\
             #12#\n\
             ####\n\
             [ENTITIES]\n\
             Hero, 1, 1, 1, Human, Explorer, short_sword\n\
             Enemy, 2, 1, 2, Orc, Warrior, -",
        )
        .unwrap()
    }

    // Primer ataque cuerpo a cuerpo: se esquiva por completo y se marca usada.
    let mut board = Board::new(melee_map());
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    let body_before = board.entity(hero).unwrap().vitality.body;
    let mut dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull);
    let events = board.attack_action(enemy, hero, None, &mut dice);
    assert_eq!(
        board.entity(hero).unwrap().vitality.body,
        body_before,
        "el ataque cuerpo a cuerpo se esquiva entero"
    );
    assert!(board.entity(hero).unwrap().jaguar_reflex_used);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::Info(text) if text.contains("Reflejos de Jaguar")
    )));

    // Segundo ataque: ya no tiene la habilidad y recibe daño.
    let events = board.attack_action(enemy, hero, None, &mut dice);
    assert!(board.entity(hero).unwrap().vitality.body < body_before);
    assert!(!events.iter().any(|e| matches!(
        e,
        Event::Info(text) if text.contains("Reflejos de Jaguar")
    )));

    // Aturdida no puede usar Reflejos de Jaguar.
    let mut board = Board::new(melee_map());
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    let body_before = board.entity(hero).unwrap().vitality.body;
    board.entity_mut(hero).unwrap().stunned_turns = 1;
    board.attack_action(enemy, hero, None, &mut dice);
    assert!(board.entity(hero).unwrap().vitality.body < body_before);
    assert!(!board.entity(hero).unwrap().jaguar_reflex_used);

    // Un ataque a distancia no gasta Reflejos de Jaguar.
    let ranged = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Explorer, short_sword\n\
         Enemy, 5, 1, 1, SkeletonArcher, Minion, -",
    )
    .unwrap();
    let mut board = Board::new(ranged);
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    let body_before = board.entity(hero).unwrap().vitality.body;
    board.attack_action(enemy, hero, None, &mut dice);
    assert!(board.entity(hero).unwrap().vitality.body < body_before);
    assert!(
        !board.entity(hero).unwrap().jaguar_reflex_used,
        "Reflejos de Jaguar solo vale contra ataques cuerpo a cuerpo"
    );

    // La habilidad también aparece en el panel de habilidades (H).
    let game =
        GameState::single_mission_with_heroes("maps/base/mision01.txt", &["Explorer".to_string()])
            .unwrap();
    let lines = game.passive_ability_lines();
    assert!(lines.iter().any(|l| l.contains("Danza de combate")));
    assert!(lines.iter().any(|l| l.contains("Reflejos de Jaguar")));
}

// Atacar primero y gastar el movimiento mínimo gratuito no debe cerrar el
// turno: hay que poder tirar los dados de movimiento y seguir avanzando.
#[test]
fn attack_then_minimum_move_still_offers_movement_roll() {
    let map = Map::parse(
        "[TILES]\n\
         ###########\n\
         #111111111#\n\
         ###########\n\
         [ENTITIES]\n\
         Hero, 4, 1, 1, Human, Amazona, lanza_de_guerra\n\
         Enemy, 5, 1, 1, Orc, Warrior, -",
    )
    .unwrap();
    let dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull);
    let mut game = GameState::with_dice(map, Box::new(dice));
    let hero = game.current_hero_id().unwrap();
    let enemy = game.board.living_enemies()[0];
    if let Some(e) = game.board.entity_mut(enemy) {
        e.vitality.body = 10;
        e.vitality.max_body = 10;
    }
    // Con enemigos a la vista empieza con el mínimo gratis (2).
    assert_eq!(game.turn.pending_move, Some(2));
    assert_eq!(game.turn.movement_remaining, 2);
    game.apply(Action::Attack(enemy));
    game.apply(Action::Step(Direction::West));
    game.apply(Action::Step(Direction::West));
    assert_eq!(game.turn.movement_remaining, 0);
    assert!(!game.turn.turn_over, "aún puede tirar movimiento");
    assert_eq!(game.turn.pending_move, Some(2));

    // Tira los dados y sigue moviéndose.
    game.apply(Action::RollMove { faces: vec![6, 6] });
    assert_eq!(game.turn.movement_remaining, 10);
    game.apply(Action::Step(Direction::West));
    assert_eq!(
        game.board.entity(hero).unwrap().position,
        Position::new(1, 1)
    );
}

// Elfa Exploradora (Ranger): stats, Arco Élfico, Tiro Preciso, Golpe Letal,
// Ataque Múltiple y Máscara Sagrada.
#[test]
fn ranger_bow_abilities_and_sacred_mask() {
    use rolegame::entity::hero::new_hero;
    use rolegame::entity::shared::weapon::short_sword;

    let ranger = new_hero("Elf", "Elfa Exploradora", None, Position::new(1, 1), 1);
    assert_eq!(ranger.identity.class, "Ranger");
    assert_eq!(ranger.identity.name, "Elfa Exploradora");
    assert_eq!(
        (
            ranger.vitality.max_body,
            ranger.vitality.max_mind,
            ranger.combat.defense
        ),
        (6, 5, 2)
    );
    let bow = ranger.weapon.as_ref().expect("Arco Élfico");
    assert_eq!(bow.name, "Arco Élfico");
    assert_eq!(bow.attack_dice, 2);
    assert!(bow.is_ranged());
    assert!(ranger.artifacts.iter().any(|a| a == "mascara_sagrada"));
    assert!(ranger.spells.iter().any(|s| s.name == "Ataque Múltiple"));
    assert!(
        ranger
            .spells
            .iter()
            .any(|s| s.name == "Ataque Múltiple (3 objetivos)")
    );
    assert!(ranger.spells.iter().any(|s| s.name == "Golpe Letal"));
    assert_eq!(normalize_class("Ranger"), "Ranger");

    // Arco Élfico: puede disparar aunque un aliado esté en la línea de tiro.
    let los_map = || {
        Map::parse(
            "[TILES]\n\
             #########\n\
             #1111111#\n\
             #########\n\
             [ENTITIES]\n\
             Hero, 1, 1, 1, Elf, Ranger, arco_elfico\n\
             Hero, 2, 1, 1, Human, Barbarian, broad_sword\n\
             Enemy, 5, 1, 1, Goblin, Minion, -",
        )
        .unwrap()
    };
    let board = Board::new(los_map());
    let ranger_id = board.living_heroes()[0];
    let enemy = enemy_id(&board);
    let ranger_pos = board.entity(ranger_id).unwrap().position;
    let enemy_pos = board.entity(enemy).unwrap().position;
    assert!(
        !board.line_of_sight(ranger_pos, enemy_pos),
        "el aliado tapa la línea de visión normal"
    );
    assert!(
        board.can_attack(ranger_id, enemy),
        "el Arco Élfico dispara a través de un aliado"
    );

    // Tiro Preciso: repite 2 dados sin calavera tras un ataque a distancia.
    let mut board = Board::new(los_map());
    let ranger_id = board.living_heroes()[0];
    let enemy = enemy_id(&board);
    let mut dice = ScriptedDice::new(vec![
        DiceFace::WhiteShield,
        DiceFace::WhiteShield,
        DiceFace::Skull,
        DiceFace::Skull,
    ])
    .with_fallback_face(DiceFace::WhiteShield);
    let mut turn = turn_with(6);
    let events = board.attack_action(ranger_id, enemy, Some(&mut turn), &mut dice);
    assert!(board.entity(ranger_id).unwrap().precise_shot_used);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::Info(t) if t.contains("Tiro Preciso")
    )));
    assert_eq!(
        board.entity(enemy).unwrap().vitality.body,
        0,
        "las dos calaveras repetidas matan al Goblin"
    );

    // Golpe Letal: el siguiente ataque cuerpo a cuerpo hace 2 de Cuerpo sin
    // defensa ni parada.
    let melee = Map::parse(
        "[TILES]\n\
         ####\n\
         #12#\n\
         ####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Elf, Ranger, short_sword\n\
         Enemy, 2, 1, 2, Orc, Warrior, -",
    )
    .unwrap();
    let mut board = Board::new(melee);
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    if let Some(e) = board.entity_mut(enemy) {
        e.vitality.body = 10;
        e.vitality.max_body = 10;
    }
    let lethal_idx = board
        .entity(hero)
        .unwrap()
        .spells
        .iter()
        .position(|s| s.name == "Golpe Letal")
        .unwrap();
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull, DiceFace::Skull])
        .with_fallback_face(DiceFace::BlackShield);
    let events = board.cast_spell(hero, lethal_idx, Some(hero), Some(&mut turn), &mut dice);
    assert!(board.entity(hero).unwrap().lethal_strike_ready);
    assert!(!events.iter().any(|e| matches!(e, Event::Blocked { .. })));
    let mut turn2 = turn_with(6);
    let events = board.attack_action(hero, enemy, Some(&mut turn2), &mut dice);
    assert_eq!(
        board.entity(enemy).unwrap().vitality.body,
        8,
        "2 puntos de Cuerpo ignorando la defensa"
    );
    assert!(events.iter().any(|e| matches!(
        e,
        Event::Info(t) if t.contains("Golpe Letal")
    )));
    let _ = short_sword;

    // Ataque Múltiple: 3 ataques al mismo objetivo; solo el primero se defiende.
    let volley_map = Map::parse(
        "[TILES]\n\
         ########\n\
         #111111#\n\
         ########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Elf, Ranger, arco_elfico\n\
         Enemy, 4, 1, 1, Goblin, Minion, -",
    )
    .unwrap();
    let mut board = Board::new(volley_map);
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    if let Some(e) = board.entity_mut(enemy) {
        e.vitality.body = 20;
        e.vitality.max_body = 20;
    }
    let volley_idx = board
        .entity(hero)
        .unwrap()
        .spells
        .iter()
        .position(|s| s.name == "Ataque Múltiple")
        .unwrap();
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![
        DiceFace::Skull,
        DiceFace::Skull,
        DiceFace::BlackShield,
        DiceFace::Skull,
        DiceFace::Skull,
        DiceFace::Skull,
        DiceFace::Skull,
    ])
    .with_fallback_face(DiceFace::Skull);
    let events = board.cast_spell(hero, volley_idx, Some(enemy), Some(&mut turn), &mut dice);
    let resolved: Vec<u8> = events
        .iter()
        .filter_map(|e| match e {
            Event::AttackResolved { damage, .. } => Some(*damage),
            _ => None,
        })
        .collect();
    assert_eq!(resolved, vec![1, 2, 2], "daños de los 3 ataques");
    assert_eq!(board.entity(enemy).unwrap().vitality.body, 15);

    // Máscara Sagrada: buscar puertas secretas con enemigos delante.
    let mask_map = || {
        Map::parse(
            "[TILES]\n\
             ######\n\
             #1122#\n\
             ######\n\
             [ENTITIES]\n\
             Hero, 1, 1, 1, Elf, Ranger, arco_elfico\n\
             Enemy, 2, 1, 1, Goblin, Minion, -\n\
             [DOORS]\n\
             2, 1, E, secreta",
        )
        .unwrap()
    };
    let mut board = Board::new(mask_map());
    let hero = hero_id(&board);
    board.map.reveal_room(1);
    let mut turn = turn_with(6);
    let events = board.search_secret_doors(hero, &mut turn);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::SecretDoorDiscovered { .. })),
        "la Máscara Sagrada permite buscar puertas secretas con enemigos"
    );

    // La Máscara también deja atravesar enemigos una vez por misión (sin
    // terminar en su casilla) y permite desactivar/buscar con enemigos.
    let pass_map = Map::parse(
        "[TILES]\n\
         ######\n\
         #1111#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Elf, Ranger, arco_elfico\n\
         Enemy, 2, 1, 1, Goblin, Minion, -",
    )
    .unwrap();
    let mut board = Board::new(pass_map);
    let hero = hero_id(&board);
    let events = board.use_sacred_mask(hero);
    assert!(events.iter().any(|e| matches!(e, Event::Info(_))));
    assert!(board.entity(hero).unwrap().sacred_mask_active);
    let mut turn = turn_with(1);
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(
        events.iter().any(|e| matches!(e, Event::Blocked { .. })),
        "no puede terminar en la casilla del enemigo"
    );
    let mut turn = turn_with(3);
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert_eq!(
        board.entity(hero).unwrap().position,
        Position::new(3, 1),
        "atraviesa al enemigo y sigue camino"
    );
}

// El movimiento múltiple no se corta al esquivar una trampa que sí deja
// avanzar (lanza), pero sí al evadir un foso sin entrar (Exploradora/Amazona).
#[test]
fn move_steps_keeps_going_after_dodged_spear_and_stops_after_in_place_evasion() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1^111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![DiceFace::WhiteShield]);
    let events = board.move_steps(hero, Direction::East, 3, &mut turn, &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::TrapTriggered { dodged: true, .. }))
    );
    assert_eq!(
        board.entity(hero).unwrap().position,
        Position::new(4, 1),
        "tras esquivar la lanza sigue avanzando los pasos restantes"
    );

    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #1P11#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Explorer, short_sword",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![DiceFace::WhiteShield]);
    let events = board.move_steps(hero, Direction::East, 3, &mut turn, &mut dice);
    assert_eq!(
        events
            .iter()
            .filter(|e| matches!(e, Event::TrapTriggered { dodged: true, .. }))
            .count(),
        1,
        "no debe reintentar el foso con los pasos encolados"
    );
    assert_eq!(
        board.entity(hero).unwrap().position,
        Position::new(1, 1),
        "la evasión en el sitio detiene el movimiento múltiple"
    );
    assert_eq!(turn.movement_remaining, 5);
}

// Ataque Múltiple (3 objetivos) ataca una vez a tres enemigos distintos,
// comparte el uso por misión con la variante de un solo objetivo y rechaza
// objetivos fuera de alcance sin gastar la habilidad.
#[test]
fn ranger_multi_target_volley_shared_use_and_range_validation() {
    let volley_map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Elf, Ranger, arco_elfico\n\
         Enemy, 5, 1, 1, Goblin, Minion, -\n\
         Enemy, 4, 3, 1, Goblin, Minion, -\n\
         Enemy, 2, 4, 1, Goblin, Minion, -",
    )
    .unwrap();
    let mut board = Board::new(volley_map);
    let hero = hero_id(&board);
    let enemies = board.living_enemies();
    let multi_idx = board
        .entity(hero)
        .unwrap()
        .spells
        .iter()
        .position(|s| s.name == "Ataque Múltiple (3 objetivos)")
        .unwrap();
    let single_idx = board
        .entity(hero)
        .unwrap()
        .spells
        .iter()
        .position(|s| s.name == "Ataque Múltiple")
        .unwrap();
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull);
    let events = board.cast_spell(
        hero,
        multi_idx,
        Some(enemies[0]),
        Some(&mut turn),
        &mut dice,
    );
    assert_eq!(
        events
            .iter()
            .filter(|e| matches!(e, Event::AttackResolved { .. }))
            .count(),
        3
    );
    for enemy in &enemies {
        assert_eq!(board.entity(*enemy).unwrap().vitality.body, 0);
    }
    assert!(board.entity(hero).unwrap().ranger_volley_used());
    assert!(
        board
            .entity(hero)
            .unwrap()
            .available_abilities()
            .iter()
            .all(|(_, s)| s.name != "Ataque Múltiple" && s.name != "Ataque Múltiple (3 objetivos)")
    );
    // La otra variante ya no se puede usar en la misma misión.
    let mut turn = turn_with(6);
    let events = board.cast_spell(
        hero,
        single_idx,
        Some(enemies[0]),
        Some(&mut turn),
        &mut dice,
    );
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::AttackResolved { .. }))
    );

    // Objetivo fuera del alcance de 6 casillas: no gasta la habilidad.
    let far_map = Map::parse(
        "[TILES]\n\
         ############\n\
         #1111111111#\n\
         ############\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Elf, Ranger, arco_elfico\n\
         Enemy, 9, 1, 1, Goblin, Minion, -",
    )
    .unwrap();
    let mut board = Board::new(far_map);
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    let volley_idx = board
        .entity(hero)
        .unwrap()
        .spells
        .iter()
        .position(|s| s.name == "Ataque Múltiple")
        .unwrap();
    let mut turn = turn_with(6);
    let events = board.cast_spell(hero, volley_idx, Some(enemy), Some(&mut turn), &mut dice);
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::AttackResolved { .. }))
    );
    assert!(!board.entity(hero).unwrap().spell_used[volley_idx]);
    assert!(turn.can_take_action());
}

// La Poción de Sabiduría Ancestral recupera también las habilidades nuevas
// que no se guardan en `spell_used`.
#[test]
fn wisdom_potion_restores_new_ability_flags() {
    use rolegame::entity::shared::potion::wisdom_potion;
    let map = Map::parse(
        "[TILES]\n\
         ####\n\
         #11#\n\
         ####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Elf, Ranger, arco_elfico",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    if let Some(entity) = board.entity_mut(hero) {
        entity.potions.push(wisdom_potion());
        entity.jaguar_reflex_used = true;
        entity.precise_shot_used = true;
        entity.sacred_mask_used = true;
    }
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![]);
    board.drink_potion(hero, 0, &mut turn, &mut dice);
    let entity = board.entity(hero).unwrap();
    assert!(!entity.jaguar_reflex_used);
    assert!(!entity.precise_shot_used);
    assert!(!entity.sacred_mask_used);
}

// Flujo de partida: el estado avanza de héroe en héroe y detecta victoria.
#[test]
fn game_state_advances_and_wins() {
    let map = Map::parse(
        "[TILES]\n\
         ####\n\
         #12#\n\
         ####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 2, Goblin, Minion, -",
    )
    .unwrap();
    // Dados: movimiento 6+6, ataque 3 calaveras, defensa sin escudos.
    let dice = ScriptedDice::new(vec![DiceFace::Skull])
        .with_fallback_face(DiceFace::Skull)
        .with_d6(vec![3, 3]);
    let mut state = GameState::with_dice(map, Box::new(dice));
    assert_eq!(state.phase, Phase::HeroTurn);
    let hero = state.current_hero_id().unwrap();
    let enemy = state.board.living_enemies()[0];
    assert!(state.board.can_attack(hero, enemy));
    state.apply(Action::Attack(enemy));
    // Sin escalera en este mapa de test, matar al último monstruo da victoria.
    assert_eq!(state.phase, Phase::Victory);
}

// Hechizos y habilidades van separados: el Caballero solo tiene habilidades,
// el Monje solo habilidades, y el Mago/Elfo solo hechizos.
#[test]
fn spells_and_abilities_are_split() {
    use rolegame::entity::Position;
    use rolegame::entity::hero::{HERO_ARCHETYPES, new_hero};
    assert!(HERO_ARCHETYPES.len() >= 12);
    let pos = Position::new(0, 0);
    let knight = new_hero("H", "Knight", None, pos, 0);
    assert!(knight.available_spells().is_empty());
    assert_eq!(knight.available_abilities().len(), 2);
    let monk = new_hero("H", "Monk", None, pos, 0);
    assert!(monk.available_spells().is_empty());
    // Estilos Elementales reales (HQ21): 8 técnicas; al inicio Fuego está
    // bloqueado y las 3 automáticas no se listan como acciones.
    assert_eq!(
        rolegame::entity::shared::spell::by_element(
            rolegame::entity::shared::spell::SpellElement::Style
        )
        .len(),
        8
    );
    assert_eq!(monk.available_abilities().len(), 3);
    let mage = new_hero("H", "Mage", None, pos, 0);
    // El Mago elige sus 3 grupos al empezar la misión.
    assert!(mage.spells.is_empty());
    assert!(mage.available_abilities().is_empty());
    let elf = new_hero("H", "Elfo", None, pos, 0);
    // El Elfo elige su grupo al empezar la misión.
    assert!(elf.spells.is_empty());
    assert!(elf.available_abilities().is_empty());
    assert_eq!(
        rolegame::entity::shared::spell::by_element(
            rolegame::entity::shared::spell::SpellElement::Elven
        )
        .len(),
        8
    );
}

// Restricciones de equipo oficiales en tienda.
#[test]
fn shop_class_restrictions() {
    use rolegame::entity::Position;
    use rolegame::entity::hero::new_hero;
    use rolegame::game::shop::{apply_purchase, find};
    let pos = Position::new(0, 0);
    let mut rogue = new_hero("P", "Rogue", None, pos, 0);
    rogue.gold = 1000;
    // Ya empieza con Daga: recomprarla no es mejora, pero sí puede la ballesta.
    assert!(apply_purchase(&mut rogue, &find("dagger").unwrap()).is_err());
    assert!(apply_purchase(&mut rogue, &find("crossbow").unwrap()).is_ok());
    let mut rogue2 = new_hero("P", "Rogue", None, pos, 0);
    rogue2.gold = 1000;
    assert!(apply_purchase(&mut rogue2, &find("broad_sword").unwrap()).is_err());
    assert!(apply_purchase(&mut rogue2, &find("shield").unwrap()).is_err());
    assert!(apply_purchase(&mut rogue2, &find("crossbow").unwrap()).is_ok());
    let mut monk = new_hero("M", "Monk", None, pos, 0);
    monk.gold = 1000;
    assert!(apply_purchase(&mut monk, &find("bracers").unwrap()).is_err());
    assert!(apply_purchase(&mut monk, &find("dagger").unwrap()).is_ok());
    let mut druid = new_hero("D", "Druid", None, pos, 0);
    druid.gold = 1000;
    assert!(apply_purchase(&mut druid, &find("plate").unwrap()).is_err());
    assert!(apply_purchase(&mut druid, &find("shield").unwrap()).is_ok());
    let mut warlock = new_hero("B", "Warlock", None, pos, 0);
    warlock.gold = 1000;
    assert!(apply_purchase(&mut warlock, &find("plate").unwrap()).is_err());
}

// §5.4 Trampas: al buscarlas se marcan sin identificar (?); al pisarlas se
// identifican. Al desactivarlas desaparecen del todo.
#[test]
fn traps_identified_only_when_triggered() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #1~<#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Rogue, dagger",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let mut turn = turn_with(6);
    // Buscar trampas: se descubre pero no se identifica.
    board.search_traps(hero, &mut turn);
    match board.map.tile_at(2, 1).unwrap() {
        rolegame::map::Tile::Trap {
            discovered,
            identified,
            active,
            ..
        } => {
            assert!(*discovered);
            assert!(!*identified);
            assert!(*active);
        }
        _ => panic!("debería haber trampa en (2,1)"),
    }
    // Moverse encima: el ácido persiste y queda identificado.
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull]);
    let mut turn = turn_with(6);
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    match board.map.tile_at(2, 1).unwrap() {
        rolegame::map::Tile::Trap { identified, .. } => assert!(*identified),
        _ => panic!("el ácido debería persistir en (2,1)"),
    }
}

// §5.4 (fosos): al buscarlos salen sin identificar; al caer, se identifican.
#[test]
fn pits_identified_only_when_triggered() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #1P<#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Rogue, dagger",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let mut turn = turn_with(6);
    board.search_traps(hero, &mut turn);
    match board.map.tile_at(2, 1).unwrap() {
        rolegame::map::Tile::Pit {
            discovered,
            identified,
            ..
        } => {
            assert!(*discovered);
            assert!(!*identified);
        }
        _ => panic!("debería haber foso en (2,1)"),
    }
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull]);
    let mut turn = turn_with(6);
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    match board.map.tile_at(2, 1).unwrap() {
        rolegame::map::Tile::Pit { identified, .. } => assert!(*identified),
        _ => panic!("el foso debería seguir en (2,1)"),
    }
    assert!(board.entity(hero).unwrap().in_pit);
}

// Pícara: Movilidad (atraviesa monstruos) + Oportunidad (+1 junto a héroe,
// 1/turno) + Ambidiestra (ataque extra con Daga, 1/turno).
#[test]
fn rogue_skills_from_hero_card() {
    use rolegame::entity::hero::new_hero;
    let pos = Position::new(0, 0);
    let rogue = new_hero("P", "Rogue", None, pos, 0);
    assert!(rogue.abilities.can_pass_through_monsters);
    // La Pícara lleva de serie la Bandolera: herramientas y Daga.
    assert!(rogue.bandolier);
    assert!(rogue.has_tools);
    // Bandolera: herramientas + Daga inagotable, solo Pícara.
    let mut rogue2 = new_hero("P", "Rogue", None, pos, 0);
    rogue2.gold = 1000;
    // Ya la lleva de serie: no se puede volver a comprar.
    assert!(
        rolegame::game::shop::apply_purchase(
            &mut rogue2,
            &rolegame::game::shop::find("bandolier").unwrap()
        )
        .is_err()
    );
    assert!(rogue2.has_tools && rogue2.bandolier);
    let mut mage = new_hero("M", "Mage", None, pos, 0);
    mage.gold = 1000;
    assert!(
        rolegame::game::shop::apply_purchase(
            &mut mage,
            &rolegame::game::shop::find("bandolier").unwrap()
        )
        .is_err()
    );
}

// Ataque de Oportunidad: +1 dado si el objetivo está junto a otro héroe.
#[test]
fn rogue_opportunity_flanking_bonus() {
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #1122#\n\
         #....#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Rogue, dagger\n\
         Hero, 2, 2, 0, Human, Barbarian, broad_sword\n\
         Enemy, 3, 1, 2, Goblin, Minion, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    let rogue = board
        .entities
        .iter()
        .find(|e| e.entity_type == EntityType::Hero && e.identity.class == "Rogue")
        .unwrap()
        .id;
    let enemy = enemy_id(&board);
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull]).with_fallback_face(DiceFace::Skull);
    let mut turn = turn_with(6);
    // La Pícara ataca a distancia (Daga) al Goblin, junto al Bárbaro.
    let events = board.attack_action(rogue, enemy, Some(&mut turn), &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::AttackResolved { .. })),
        "el ataque debería resolverse"
    );
    assert!(
        board
            .entity(rogue)
            .map(|e| e.opportunity_used)
            .unwrap_or(false),
        "la Oportunidad debería haberse usado"
    );
}

// Roca caída con 0 movimiento restante: aun así se sale a cualquier
// dirección libre adyacente (el paso no consume movimiento).
#[test]
fn falling_block_exit_without_movement() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #1@1#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    // 1 calavera (1 de daño) y resto escudos.
    let mut dice = ScriptedDice::new(vec![
        DiceFace::Skull,
        DiceFace::WhiteShield,
        DiceFace::WhiteShield,
    ]);
    // Solo 1 de movimiento: al pisar la trampa se agota.
    let mut turn = turn_with(1);
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(turn.must_leave);
    assert_eq!(turn.movement_remaining, 0);
    // Salir hacia el Este (tercera casilla) sin movimiento restante.
    let exit = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(
        !exit.iter().any(|e| matches!(e, Event::Blocked { .. })),
        "debe poder salir de los escombros sin movimiento"
    );
    assert_eq!(board.entity(hero).unwrap().position, Position::new(3, 1));
    assert!(turn.turn_over);
}

// No se puede terminar el turno compartiendo casilla: pasar sobre un héroe
// y atacar deja el avance bloqueado hasta apartarse (aunque sea sin movimiento).
#[test]
fn cannot_end_turn_sharing_tile() {
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #1122#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Hero, 2, 1, 1, Human, Dwarf, short_sword\n\
         Enemy, 3, 1, 2, Goblin, Minion, -",
    )
    .unwrap();
    let dice = ScriptedDice::new(vec![DiceFace::Skull])
        .with_fallback_face(DiceFace::Skull)
        .with_d6(vec![3, 3]);
    let mut state = GameState::with_dice(map, Box::new(dice));
    let first = state.current_hero_id().unwrap();
    // Sin sala revelada no hay monstruos a la vista: mover 8.
    state.apply(Action::TakeEight);
    // Paso sobre el compañero: el turno puede terminar ahí (p. ej. por
    // efectos); avanzar queda bloqueado hasta apartarse.
    state.apply(Action::Step(Direction::East));
    assert_eq!(
        state.board.entity(first).unwrap().position,
        Position::new(2, 1)
    );
    state.turn.turn_over = true;
    // Intentar avanzar: bloqueado, sigue el mismo héroe.
    let events = state.apply(Action::EndTurn);
    assert!(
        events.iter().any(|e| matches!(e, Event::Blocked { .. })),
        "terminar compartiendo debe bloquearse"
    );
    assert_eq!(state.current_hero_id().unwrap(), first);
    // Recuperación: paso atrás libre y el turno ya avanza al siguiente.
    state.apply(Action::Step(Direction::West));
    assert_eq!(
        state.board.entity(first).unwrap().position,
        Position::new(1, 1)
    );
    assert_ne!(state.current_hero_id().unwrap(), first);
}

// Recuperación con 0 movimiento: apartado a casilla libre aunque no quede.
#[test]
fn recovery_step_with_no_movement_left() {
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #1111#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Hero, 2, 1, 1, Human, Dwarf, short_sword",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![]);
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert_eq!(board.entity(hero).unwrap().position, Position::new(2, 1));
    turn.movement_remaining = 0;
    let events = board.move_step(hero, Direction::West, &mut turn, &mut dice);
    assert!(
        !events.iter().any(|e| matches!(e, Event::Blocked { .. })),
        "apartarse compartiendo vale sin movimiento"
    );
    assert_eq!(board.entity(hero).unwrap().position, Position::new(1, 1));
}

// Pergamino en el altar (directiva Scroll): se encuentra al registrar y lo
// puede lanzar cualquiera, un solo uso.
#[test]
fn altar_scroll_found_and_cast() {
    let map = Map::parse(
        "[TILES]\n\
         ########\n\
         #111222#\n\
         ########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 5, 1, 2, Goblin, Minion, -\n\
         Scroll, 1, Altar, Bola de Fuego",
    )
    .unwrap();
    let dice = ScriptedDice::new(vec![DiceFace::Skull])
        .with_fallback_face(DiceFace::Skull)
        .with_d6(vec![3, 3])
        .with_fallback_d6(4);
    let mut state = GameState::with_dice(map, Box::new(dice));
    let hero = state.current_hero_id().unwrap();
    // Sin monstruos a la vista en la sala 1: primero elegir movimiento.
    state.apply(Action::TakeEight);
    state.apply(Action::SearchTreasure);
    // Buscar gasta la acción: turno siguiente para lanzar.
    state.apply(Action::EndTurn);
    let scrolls = state.board.entity(hero).unwrap().scrolls.clone();
    assert_eq!(scrolls, vec!["Bola de Fuego".to_string()]);
    // El Bárbaro (no lanzador) lo lanza: 2d6 sin salvación (d6=1) = 2 daño.
    let enemy = state.board.living_enemies()[0];
    state.apply(Action::CastScroll {
        scroll: 0,
        target: Some(enemy),
    });
    let events = state.apply(Action::ResolveCard);
    assert!(
        events.iter().any(|e| matches!(
            e,
            Event::SpellCast { spell, .. } if spell == "Bola de Fuego"
        )),
        "el pergamino debería lanzarse"
    );
    assert!(
        state.board.entity(hero).unwrap().scrolls.is_empty(),
        "el pergamino es de un solo uso"
    );
    assert!(
        state
            .board
            .entity(enemy)
            .map(|e| !e.is_alive())
            .unwrap_or(true)
    );
}

// Arma escondida (directiva Weapon): se equipa al registrar.
#[test]
fn weapon_cache_equip_on_search() {
    let map = Map::parse(
        "[TILES]\n\
         ########\n\
         #111122#\n\
         ########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Dwarf, short_sword\n\
         Enemy, 5, 1, 2, Goblin, Minion, -\n\
         Weapon, 1, Armero, Espada larga",
    )
    .unwrap();
    let dice = ScriptedDice::new(vec![]).with_d6(vec![3, 3]);
    let mut state = GameState::with_dice(map, Box::new(dice));
    state.apply(Action::TakeEight);
    state.apply(Action::SearchTreasure);
    let hero = state.current_hero_id().unwrap();
    let weapon = state.board.entity(hero).unwrap().weapon.clone().unwrap();
    assert_eq!(weapon.name, "Espada Larga");
    // El Mago no puede llevarla: no se reclama.
    let map = Map::parse(
        "[TILES]\n\
         ########\n\
         #111122#\n\
         ########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Mage, dagger\n\
         Enemy, 5, 1, 2, Goblin, Minion, -\n\
         Weapon, 1, Armero, Espada larga",
    )
    .unwrap();
    let dice = ScriptedDice::new(vec![]).with_d6(vec![3, 3]);
    let mut state = GameState::with_dice(map, Box::new(dice));
    state.apply(Action::TakeEight);
    let events = state.apply(Action::SearchTreasure);
    assert!(
        events.iter().any(|e| matches!(e, Event::SearchResult(_))),
        "el Mago no puede llevarla"
    );
    let hero = state.current_hero_id().unwrap();
    assert_eq!(
        state
            .board
            .entity(hero)
            .unwrap()
            .weapon
            .as_ref()
            .unwrap()
            .name,
        "Daga"
    );
}

// Regla de la mesa: sin monstruos a la vista se elige entre tirar o mover 8.
#[test]
fn move_choice_without_monsters() {
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #1111#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword",
    )
    .unwrap();
    let dice = ScriptedDice::new(vec![]).with_d6(vec![3, 4]);
    let mut state = GameState::with_dice(map, Box::new(dice));
    assert_eq!(state.turn.pending_move, Some(2));
    assert_eq!(state.turn.movement_total, 0);
    state.apply(Action::TakeEight);
    assert_eq!(state.turn.pending_move, None);
    assert_eq!(state.turn.movement_total, 8);
}

// Elegir tirar: salen las caras de los dados rojos.
#[test]
fn move_choice_roll_shows_faces() {
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #1111#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword",
    )
    .unwrap();
    let dice = ScriptedDice::new(vec![]).with_d6(vec![3, 4]);
    let mut state = GameState::with_dice(map, Box::new(dice));
    let events = state.apply(Action::RollMove { faces: Vec::new() });
    let started = events
        .iter()
        .find_map(|e| match e {
            Event::TurnStarted {
                movement,
                move_faces,
                ..
            } => Some((*movement, move_faces.clone())),
            _ => None,
        })
        .expect("debería empezar el turno al tirar");
    assert_eq!(started.0, 7);
    assert_eq!(started.1, vec![3, 4]);
}

// Ataque con caras: el evento trae cada dado.
#[test]
fn attack_event_carries_faces() {
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #1222#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 2, Goblin, Minion, -",
    )
    .unwrap();
    let dice = ScriptedDice::new(vec![
        DiceFace::Skull,
        DiceFace::Skull,
        DiceFace::WhiteShield,
    ])
    .with_fallback_face(DiceFace::BlackShield)
    .with_d6(vec![3, 3]);
    let mut state = GameState::with_dice(map, Box::new(dice));
    let enemy = state.board.living_enemies()[0];
    let events = state.apply(Action::Attack(enemy));
    let resolved = events
        .iter()
        .find_map(|e| match e {
            Event::AttackResolved {
                attack_dice,
                attack_hits,
                attack_faces,
                defense_faces,
                ..
            } => Some((
                *attack_dice,
                *attack_hits,
                attack_faces.clone(),
                defense_faces.clone(),
            )),
            _ => None,
        })
        .expect("debería resolverse el ataque");
    assert_eq!(resolved.0, 3);
    assert_eq!(resolved.1, 2);
    assert_eq!(resolved.2.len(), 3);
    // Defensa del Goblin (no héroe): bloquea con negros; cayó BlackShield.
    assert_eq!(resolved.3.len(), 1);
}

// Regla de la mesa: se puede ajustar el número de dados antes de tirar.
#[test]
fn move_choice_adjust_dice() {
    let map = Map::parse(
        "[TILES]\n\
         ########\n\
         #111#22#\n\
         #111#22#\n\
         ########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 5, 1, 2, Goblin, Minion, -",
    )
    .unwrap();
    let dice = ScriptedDice::new(vec![]).with_d6(vec![1, 2, 3, 4, 5, 6]);
    let mut state = GameState::with_dice(map, Box::new(dice));
    assert_eq!(state.turn.pending_move, Some(2));
    state.apply(Action::AdjustMove { delta: 1 });
    assert_eq!(state.turn.pending_move, Some(3));
    state.apply(Action::AdjustMove { delta: -10 });
    assert_eq!(state.turn.pending_move, Some(1));
    let events = state.apply(Action::RollMove { faces: Vec::new() });
    let started = events
        .iter()
        .find_map(|e| match e {
            Event::TurnStarted {
                movement,
                move_faces,
                ..
            } => Some((*movement, move_faces.clone())),
            _ => None,
        })
        .expect("debería empezar el turno al tirar");
    assert_eq!(started.0, 1);
    assert_eq!(started.1.len(), 1);
}

// Tirada hecha por el jugador: el motor adopta esas caras.
#[test]
fn move_choice_player_faces() {
    let map = Map::parse(
        "[TILES]\n\
         ########\n\
         #111#22#\n\
         #111#22#\n\
         ########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 5, 1, 2, Goblin, Minion, -",
    )
    .unwrap();
    let dice = ScriptedDice::new(vec![]).with_d6(vec![1]);
    let mut state = GameState::with_dice(map, Box::new(dice));
    assert_eq!(state.turn.pending_move, Some(2));
    let events = state.apply(Action::RollMove {
        faces: vec![6, 6, 6],
    });
    assert_eq!(state.turn.movement_total, 18);
    // Las caras ya se vieron en la bandeja: el evento no las repite.
    let started = events
        .iter()
        .find_map(|e| match e {
            Event::TurnStarted { move_faces, .. } => Some(move_faces.clone()),
            _ => None,
        })
        .expect("debería empezar el turno");
    assert!(started.is_empty());
}

// Al caer a 0 sin pociones, el héroe se lanza su mejor curación sin usar.
#[test]
fn dying_hero_casts_healing_spell() {
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #1111#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Druid, dagger\n\
         Enemy, 3, 1, 1, Goblin, Minion, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    board.entity_mut(hero).unwrap().take_damage(99);
    assert!(!board.entity(hero).unwrap().is_alive());
    let mut dice = ScriptedDice::new(vec![]);
    let events = board.remove_dead(&mut dice);
    let hero_after = board.entity(hero).unwrap();
    assert!(hero_after.is_alive(), "Fuerza Vital debería salvarlo");
    assert!(
        hero_after
            .spells
            .iter()
            .zip(hero_after.spell_used.iter())
            .any(|(s, used)| s.name == "Fuerza Vital" && *used)
    );
    assert!(events.iter().any(|e| matches!(
        e,
        Event::SpellCast { spell, .. } if spell == "Fuerza Vital"
    )));
}

// Sin hechizos, un pergamino de curación también salva.
#[test]
fn dying_hero_uses_healing_scroll() {
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #1111#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 3, 1, 1, Goblin, Minion, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    board.entity_mut(hero).unwrap().scrolls = vec!["Agua Milagrosa".into()];
    board.entity_mut(hero).unwrap().take_damage(99);
    let mut dice = ScriptedDice::new(vec![]);
    let events = board.remove_dead(&mut dice);
    assert!(board.entity(hero).unwrap().is_alive());
    assert!(board.entity(hero).unwrap().scrolls.is_empty());
    assert!(events.iter().any(|e| matches!(
        e,
        Event::SpellCast { spell, .. } if spell == "Agua Milagrosa"
    )));
}

// Atacar primero no recorta el movimiento: se puede gastar entero después.
#[test]
fn attack_first_then_full_move() {
    let map = Map::parse(
        "[TILES]\n\
         #########\n\
         #1111222#\n\
         #########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 1, Goblin, Minion, -\n\
         Enemy, 6, 1, 2, Orc, Warrior, -",
    )
    .unwrap();
    let dice = ScriptedDice::new(vec![DiceFace::Skull])
        .with_fallback_face(DiceFace::Skull)
        .with_d6(vec![6, 6]);
    let mut state = GameState::with_dice(map, Box::new(dice));
    let hero = state.current_hero_id().unwrap();
    // Sin monstruos a la vista no hay; el goblin adyacente sí se ve: hay tirada.
    let enemy = state.board.living_enemies()[0];
    state.apply(Action::Attack(enemy));
    // Con enemigos a la vista hay 2 pasos gratis; para seguir, se tira.
    state.apply(Action::RollMove { faces: vec![6, 6] });
    for _ in 0..3 {
        state.apply(Action::Step(Direction::East));
    }
    let pos = state.board.entity(hero).unwrap().position;
    assert_eq!(pos, Position::new(4, 1));
}

// Auto-8 solo sin enemigos descubiertos: al revelar una sala con monstruos,
// el siguiente héroe ya tiene que tirar dados.
#[test]
fn auto_eight_only_without_shown_foes() {
    let map = Map::parse(
        "[TILES]\n\
         ########\n\
         #11+22##\n\
         #11#22##\n\
         ########\n\
         [ENTITIES]\n\
         Hero, 2, 1, 1, Human, Barbarian, broad_sword\n\
         Hero, 1, 2, 1, Human, Dwarf, short_sword\n\
         Enemy, 5, 1, 2, Goblin, Minion, -",
    )
    .unwrap();
    let dice = ScriptedDice::new(vec![DiceFace::Skull])
        .with_fallback_face(DiceFace::Skull)
        .with_d6(vec![3, 3, 3, 3]);
    let mut state = GameState::with_dice(map, Box::new(dice));
    // Primer héroe: el goblin está tras la puerta cerrada, no descubierto.
    assert_eq!(state.turn.pending_move, Some(2));
    // Avanza hasta abrir la puerta y revelar la sala 2.
    state.apply(Action::Step(Direction::East));
    assert_eq!(state.turn.movement_total, 8);
    state.apply(Action::Step(Direction::East));
    state.apply(Action::Step(Direction::East));
    // Termina su turno; al segundo NO se le tira solo: decide él.
    state.apply(Action::EndTurn);
    assert!(state.board.living_enemies().iter().any(|_| true));
    assert_eq!(state.turn.pending_move, Some(2));
    // Mínimo gratis con dos dados, sin tirar todavía.
    assert_eq!(state.turn.movement_total, 2);
    assert_eq!(state.turn.movement_remaining, 2);
    // Puede actuar antes de tirar (buscar no está bloqueado).
    state.apply(Action::SearchTraps);
    assert!(state.turn.action_taken);
    assert_eq!(state.turn.pending_move, Some(2));
    // Y luego tirar cuando quiera.
    state.apply(Action::RollMove { faces: Vec::new() });
    assert_eq!(state.turn.pending_move, None);
    assert!(state.turn.movement_total > 0);
}

// §3 LOS del manual: en un pasillo solo se ve el tramo recto; la esquina
// tapa el siguiente tramo hasta llegar a ella.
#[test]
fn corridor_corner_hides_next_stretch() {
    let mk = |hx: i32, hy: i32| {
        Map::parse(&format!(
            "[TILES]\n\
             ########\n\
             #......#\n\
             ######.#\n\
             ######.#\n\
             ########\n\
             [ENTITIES]\n\
             Hero, {hx}, {hy}, 0, Human, Barbarian, broad_sword"
        ))
        .unwrap()
    };
    let l = Board::new(mk(1, 1));
    assert!(l.map.is_visible(5, 1), "tramo recto visible");
    assert!(
        !l.map.is_visible(6, 3),
        "tras la esquina no se ve sin llegar a ella"
    );
    let at_corner = Board::new(mk(6, 1));
    assert!(
        at_corner.map.is_visible(6, 2),
        "en la esquina se ve el siguiente tramo"
    );
    assert!(
        at_corner.map.is_visible(6, 3),
        "en la esquina se ve hasta el fondo"
    );
}

// §3: tocar esquina o borde de pared no bloquea; héroe/monstruo sí (salvo al
// colocar habitación, donde las miniaturas no bloquean).
#[test]
fn los_corner_touch_and_placing() {
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #....#\n\
         #....#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 0, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 0, Goblin, Minion, -",
    )
    .unwrap();
    let board = Board::new(map);
    let hero = hero_id(&board);
    // La diagonal roza la esquina del muro (2,0): visible igual.
    assert!(board.line_of_sight(Position::new(0, 0), Position::new(1, 1)));
    // El goblin en (2,1) tapa al (3,1)... pero no al colocar.
    assert!(!board.line_of_sight(Position::new(1, 1), Position::new(3, 1)));
    assert!(board.line_of_sight_placing(Position::new(1, 1), Position::new(3, 1)));
    let _ = hero;
}

// §2/§3: el monstruo de pasillo (sala 0) cuenta cuando se muestra en tablero:
// se activa al ser visto; oculto tras el muro ni se ve ni fuerza dados.
#[test]
fn corridor_enemy_counts_once_shown() {
    let mk = |extra: &str| {
        Map::parse(&format!(
            "[TILES]\n\
             ########\n\
             #<..#..#\n\
             ########\n\
             [ENTITIES]\n\
             Hero, 1, 1, 0, Human, Barbarian, broad_sword\n\
             Enemy, 2, 1, 0, Goblin, Minion, -{extra}"
        ))
        .unwrap()
    };
    let board = Board::new(mk(""));
    let shown = board.entity_at(2, 1).unwrap().id;
    assert!(board.entity(shown).unwrap().active);
    assert!(board.has_visible_enemies());
    // El de (6,1), tras el muro, ni se ve ni está activo ni fuerza dados.
    let hidden = Board::new(mk("\n             Enemy, 6, 1, 0, Orc, Warrior, -"));
    let lurker = hidden.entity_at(6, 1).unwrap().id;
    assert!(!hidden.entity(lurker).unwrap().active);
    assert!(!hidden.map.is_visible(6, 1));
}

// §3/contorno: del tramo visto se enseñan muros y puertas adyacentes; la
// secreta se muestra como muro (no descubierta) y exige buscar.
#[test]
fn explored_stretch_shows_doors_but_not_secrets() {
    let map = Map::parse(
        "[TILES]\n\
         ########\n\
         #......#\n\
         ###+#S##\n\
         #......#\n\
         ########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 0, Human, Barbarian, broad_sword",
    )
    .unwrap();
    let board = Board::new(map);
    assert!(
        board.map.is_visible(3, 2),
        "la puerta del tramo visto se enseña"
    );
    assert!(
        board.map.is_visible(5, 2),
        "el contorno incluye la secreta (como muro)"
    );
    assert!(
        matches!(
            board.map.tile_at(5, 2),
            Some(rolegame::map::Tile::SecretDoor {
                discovered: false,
                ..
            })
        ),
        "la secreta sigue sin descubrir: hay que buscarla"
    );
}

// Puerta secreta de borde oculta: no se delata al abrir/mover, no aparece en
// la previsualización de movimiento y, tras buscarla, se abre como una normal.
#[test]
fn hidden_edge_secret_door_blocks_and_does_not_leak_until_searched() {
    let map = Map::parse(
        "[TILES]\n\
         ########\n\
         #......#\n\
         ########\n\
         [ENTITIES]\n\
         Hero, 3, 1, 0, Human, Barbarian, broad_sword\n\
         [DOORS]\n\
         3, 1, E, secreta",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    assert!(board.map.doors[0].secret);
    assert!(
        !board.reachable_cells(hero, 4).contains(&(4, 1)),
        "la secreta oculta no debe previsualizarse como paso"
    );
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![]);
    let open_events = board.open_door(hero, Direction::East);
    assert!(open_events.iter().any(|e| matches!(
        e,
        Event::Blocked { reason, .. } if reason == "No hay una puerta cerrada en esa dirección."
    )));
    let move_events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(move_events.iter().any(|e| matches!(
        e,
        Event::Blocked { reason, .. } if reason == "Hay un muro."
    )));
    assert_eq!(board.entity(hero).unwrap().position, Position::new(3, 1));
    assert!(!board.map.doors[0].open);

    let mut turn = turn_with(6);
    let found = board.search_secret_doors(hero, &mut turn);
    assert!(
        found
            .iter()
            .any(|e| matches!(e, Event::SecretDoorDiscovered { .. }))
    );
    assert!(!board.map.doors[0].secret);
    assert!(
        board.map.doors[0].was_secret,
        "la puerta descubierta conserva su ficha visual de secreta"
    );

    let mut turn = turn_with(6);
    let moved = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(moved.iter().any(|e| matches!(e, Event::DoorOpened { .. })));
    assert!(board.map.doors[0].open);
    assert_eq!(board.entity(hero).unwrap().position, Position::new(4, 1));
}

// Puerta secreta de casilla oculta: tampoco se muestra al previsualizar y
// bloquea igual que un muro; al descubrirla se abre y se atraviesa.
#[test]
fn hidden_tile_secret_door_behaves_like_wall_until_searched() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1S111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    assert!(
        !board.reachable_cells(hero, 4).contains(&(2, 1)),
        "la casilla secreta oculta no debe previsualizarse"
    );
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![]);
    let open_events = board.open_door(hero, Direction::East);
    assert!(open_events.iter().any(|e| matches!(
        e,
        Event::Blocked { reason, .. } if reason == "No hay una puerta cerrada en esa dirección."
    )));
    let blocked = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(blocked.iter().any(|e| matches!(
        e,
        Event::Blocked { reason, .. } if reason == "Hay un muro o una casilla bloqueada."
    )));
    assert_eq!(board.entity(hero).unwrap().position, Position::new(1, 1));

    let mut turn = turn_with(6);
    let found = board.search_secret_doors(hero, &mut turn);
    assert!(
        found
            .iter()
            .any(|e| matches!(e, Event::SecretDoorDiscovered { .. }))
    );
    let open = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(open.iter().any(|e| matches!(e, Event::DoorOpened { .. })));
    assert_eq!(board.entity(hero).unwrap().position, Position::new(1, 1));
    let enter = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(enter.iter().any(|e| matches!(e, Event::Moved { .. })));
    assert_eq!(board.entity(hero).unwrap().position, Position::new(2, 1));
}

// El Hada y el truco de revelado F2 también descubren puertas secretas de
// borde, no solo las de casilla.
#[test]
fn fairy_and_debug_reveal_discover_edge_secret_doors() {
    let make_map = || {
        Map::parse(
            "[TILES]\n\
             ########\n\
             #......#\n\
             ########\n\
             [ENTITIES]\n\
             Hero, 2, 1, 0, Human, Druid, staff\n\
             [DOORS]\n\
             3, 1, E, secreta",
        )
        .unwrap()
    };
    let mut board = Board::new(make_map());
    let hero = hero_id(&board);
    let hada = rolegame::entity::shared::spell::by_name("Hada").unwrap();
    if let Some(entity) = board.entity_mut(hero) {
        entity.spells.clear();
        entity.spell_used.clear();
        entity.spells.push(hada);
        entity.spell_used.push(false);
    }
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![]);
    board.cast_spell(hero, 0, Some(hero), Some(&mut turn), &mut dice);
    assert!(
        !board.map.doors[0].secret,
        "el Hada revela la secreta visible"
    );

    let mut board = Board::new(make_map());
    board.debug_reveal_all();
    assert!(!board.map.doors[0].secret, "F2 revela todas las secretas");
    assert!(board.map.doors[0].was_secret);
}

// La sala vecina tras la esquina del muro no se filtra: con puerta cerrada
// el interior queda oculto hasta abrirla.
#[test]
fn closed_door_hides_room_corner_joint() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #1+##\n\
         ##2##\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword",
    )
    .unwrap();
    let board = Board::new(map);
    // A ve su tramo y la puerta D; la sala 2 no se coloca por una esquina:
    // su baldosa roza la vista pero la habitación sigue inactiva y oculta.
    assert!(board.map.is_visible(1, 1));
    assert!(board.map.is_visible(2, 1));
    assert!(!board.map.active_rooms[2]);
}

// §3: al abrir la puerta de una sala se coloca ENTERA (aunque no se vea por
// línea de visión) y al andar por un pasillo NO se colocan las salas.
#[test]
fn opening_door_places_whole_room_and_corridor_does_not() {
    use rolegame::game::{Action, Direction};
    let map = Map::parse(
        "[TILES]\n\
         ##########\n\
         #11....22#\n\
         #11....22#\n\
         #11....22#\n\
         ##########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [DOORS]\n\
         6, 2, E",
    )
    .unwrap();
    let mut game = GameState::with_dice(map, Box::new(ScriptedDice::new(vec![])));
    let hero = game.current_hero_id().unwrap();
    // En el pasillo, la sala 2 sigue oculta y sin colocar.
    if let Some(e) = game.board.entity_mut(hero) {
        e.position = Position::new(3, 2);
    }
    game.board.update_visibility();
    assert!(
        !game.board.map.active_rooms[2],
        "la sala no se coloca desde el pasillo"
    );
    assert!(
        !game.board.map.is_visible(7, 2),
        "el interior no se ve desde el pasillo"
    );
    // Abrir la puerta desde (6,2) coloca la sala 2 completa.
    if let Some(e) = game.board.entity_mut(hero) {
        e.position = Position::new(6, 2);
    }
    game.board.update_visibility();
    game.apply(Action::OpenDoor(Direction::East));
    assert!(
        game.board.map.active_rooms[2],
        "abrir la puerta coloca la sala"
    );
    for (x, y) in [(7, 1), (8, 1), (7, 2), (8, 2), (7, 3), (8, 3)] {
        assert!(
            game.board.map.is_visible(x, y),
            "({x},{y}) debe verse al colocar la sala"
        );
    }
    // La sala 1 no se ha colocado por mirar desde el pasillo.
    assert!(game.board.map.active_rooms[1]);
}

// §3: una puerta cerrada bloquea la línea de visión; abierta no.
#[test]
fn closed_border_door_blocks_line_of_sight() {
    use rolegame::entity::Position;
    let map = Map::parse(
        "[TILES]\n\
         ##########\n\
         #11....22#\n\
         #11....22#\n\
         #11....22#\n\
         ##########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [DOORS]\n\
         6, 2, E",
    )
    .unwrap();
    let board = Board::new(map);
    assert!(
        !board.line_of_sight(Position::new(3, 2), Position::new(7, 2)),
        "puerta cerrada bloquea la vista"
    );
    let mut map = Map::parse(
        "[TILES]\n\
         ##########\n\
         #11....22#\n\
         #11....22#\n\
         #11....22#\n\
         ##########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [DOORS]\n\
         6, 2, E",
    )
    .unwrap();
    map.doors[0].open = true;
    let board = Board::new(map);
    assert!(
        board.line_of_sight(Position::new(3, 2), Position::new(7, 2)),
        "puerta abierta deja ver"
    );
}

// Al andar contra una puerta de borde cerrada se abre y se atraviesa.
#[test]
fn walking_through_closed_border_door_opens_it() {
    use rolegame::game::{Action, Direction};
    let map = Map::parse(
        "[TILES]\n\
         ##########\n\
         #11....22#\n\
         #11....22#\n\
         #11....22#\n\
         ##########\n\
         [ENTITIES]\n\
         Hero, 1, 2, 1, Human, Barbarian, broad_sword\n\
         Enemy, 8, 1, 2, Goblin, Minion, -\n\
         [DOORS]\n\
         6, 2, E",
    )
    .unwrap();
    let dice = ScriptedDice::new(vec![]).with_d6(vec![6]);
    let mut game = GameState::with_dice(map, Box::new(dice));
    game.apply(Action::TakeEight);
    let hero = game.current_hero_id().unwrap();
    if let Some(e) = game.board.entity_mut(hero) {
        e.position = Position::new(6, 2);
    }
    game.board.update_visibility();
    let events = game.apply(Action::Step(Direction::East));
    assert!(
        events.iter().any(|e| matches!(e, Event::DoorOpened { .. })),
        "debe registrarse la apertura: {:?}",
        events.iter().map(|e| e.text()).collect::<Vec<_>>()
    );
    assert_eq!(
        game.board.entity(hero).unwrap().position,
        Position::new(7, 2)
    );
    assert!(game.board.map.active_rooms[2]);
}

// Los monstruos salen de su sala por puertas abiertas hacia un héroe
// descubierto, y el evento de movimiento lleva origen y destino distintos.
#[test]
fn monsters_leave_room_through_open_door() {
    let map = Map::parse(
        "[TILES]\n\
         ##########\n\
         #11....22#\n\
         #11....22#\n\
         #11....22#\n\
         ##########\n\
         [ENTITIES]\n\
         Hero, 8, 2, 2, Human, Barbarian, broad_sword\n\
         Enemy, 1, 2, 1, Orc, Warrior, -\n\
         [DOORS]\n\
         2, 2, E\n\
         6, 2, E",
    )
    .unwrap();
    let mut game = GameState::with_dice(map, Box::new(ScriptedDice::new(vec![])));
    for d in &mut game.board.map.doors {
        d.open = true;
    }
    let enemy = game.board.living_enemies()[0];
    if let Some(e) = game.board.entity_mut(enemy) {
        e.active = true;
    }
    game.board.update_visibility();
    let mut dice = ScriptedDice::new(vec![]);
    let events = game.board.act_enemy(enemy, &mut dice);
    let moved: Vec<_> = events
        .iter()
        .filter_map(|e| match e {
            Event::MonsterMoved { from, to, .. } => Some((*from, *to)),
            _ => None,
        })
        .collect();
    assert!(
        !moved.is_empty(),
        "el monstruo debe moverse: {:?}",
        events.iter().map(|e| e.text()).collect::<Vec<_>>()
    );
    assert!(
        moved.iter().all(|(f, t)| f != t),
        "origen y destino deben diferir"
    );
    assert_ne!(
        game.board.entity(enemy).unwrap().position,
        Position::new(1, 2),
        "debe haber salido de su casilla"
    );
}

// Cambiar de arma equipada desde la mochila (gratis) y aviso de dos manos.
#[test]
fn equip_weapon_from_inventory() {
    use rolegame::game::Action;
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #1111#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 4, 1, 1, Goblin, Minion, -",
    )
    .unwrap();
    let mut game = GameState::with_dice(map, Box::new(ScriptedDice::new(vec![])));
    let hero = game.current_hero_id().unwrap();
    let hacha = rolegame::entity::shared::weapon::by_name("Hacha de Batalla").unwrap();
    if let Some(e) = game.board.entity_mut(hero) {
        e.weapons.push(hacha);
        e.armor_items.push("shield".to_string());
    }
    let idx = game
        .board
        .entity(hero)
        .unwrap()
        .weapons
        .iter()
        .position(|w| w.name == "Hacha de Batalla")
        .unwrap();
    let events = game.apply(Action::EquipWeapon { weapon: idx });
    assert_eq!(
        game.board
            .entity(hero)
            .unwrap()
            .weapon
            .as_ref()
            .map(|w| w.name.as_str()),
        Some("Hacha de Batalla")
    );
    assert!(events.iter().any(|e| e.text().contains("dos manos")));
    // El arma anterior sigue en la mochila.
    assert!(
        game.board
            .entity(hero)
            .unwrap()
            .weapons
            .iter()
            .any(|w| w.name == "Espada Ancha")
    );
}

// 0 Puntos Mentales = inconsciente: 1 dado rojo para mover, ataca con 1,
// defiende con 2, sin contar arma/armadura (solo bonos temporales).
#[test]
fn zero_mind_is_unconscious_not_dead() {
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #1111#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 4, 1, 1, Goblin, Minion, -",
    )
    .unwrap();
    let mut game = GameState::with_dice(map, Box::new(ScriptedDice::new(vec![]).with_d6(vec![3])));
    let hero = game.current_hero_id().unwrap();
    if let Some(e) = game.board.entity_mut(hero) {
        e.vitality.mind = 0;
    }
    let e = game.board.entity(hero).unwrap();
    assert!(e.is_alive());
    assert!(e.unconscious());
    assert_eq!(e.attack_dice(), 1);
    assert_eq!(e.defense_dice(), 2);
    // Al empezar su siguiente turno con 0 PM: 1 dado rojo.
    game.apply(Action::EndTurn);
    assert_eq!(game.turn.pending_move, Some(1));
    let events = game.apply(Action::RollMove { faces: Vec::new() });
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::TurnStarted { movement: 3, .. }))
    );
    // Al recuperar Mente vuelve a la normalidad.
    if let Some(e) = game.board.entity_mut(hero) {
        e.vitality.mind = 1;
    }
    let e = game.board.entity(hero).unwrap();
    assert!(!e.unconscious());
    assert!(e.attack_dice() > 1);
}

// ---------------------------------------------------------------------------
// Mazo de eventos de mazmorra (regla opcional, docs/eventos.md)
// ---------------------------------------------------------------------------

fn event_map() -> Map {
    Map::parse(
        "[TILES]\n\
         #####\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 2, 1, 1, Human, Barbarian, broad_sword\n\
         [STAIRS]\n\
         1, 1, 1",
    )
    .unwrap()
}

#[test]
fn dungeon_event_resolves_card_when_board_is_clear() {
    let mut game = GameState::with_dice(
        event_map(),
        Box::new(ScriptedDice::new(vec![]).with_d6(vec![1])),
    );
    game.board.kill_all = false;
    game.dungeon.enabled = true;
    game.dungeon.threshold = 1;
    game.dungeon.draw = vec![DungeonCard::KindGhost];
    game.dungeon.discard.clear();
    let hero = game.current_hero_id().unwrap();
    if let Some(e) = game.board.entity_mut(hero) {
        e.vitality.body = 1;
        e.vitality.mind = 0;
    }
    let events = game.apply(Action::EndTurn);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::DungeonEventShow {
            card: DungeonCard::KindGhost
        }
    )));
    assert_eq!(game.phase, Phase::EventChoice);
    let events = game.apply(Action::ResolveEvent { choice: 0 });
    assert!(events.iter().any(|e| matches!(
        e,
        Event::DungeonEventCard {
            card: DungeonCard::KindGhost,
            ..
        }
    )));
    let e = game.board.entity(hero).unwrap();
    assert_eq!(e.vitality.body, 2);
    assert_eq!(e.vitality.mind, 1);
    assert_eq!(game.phase, Phase::HeroTurn);
}

#[test]
fn dungeon_event_choice_waits_and_applies_option() {
    let mut game = GameState::with_dice(
        event_map(),
        Box::new(ScriptedDice::new(vec![]).with_d6(vec![1, 1])),
    );
    game.board.kill_all = false;
    game.dungeon.enabled = true;
    game.dungeon.threshold = 1;
    game.dungeon.draw = vec![DungeonCard::KindFairy];
    game.dungeon.discard.clear();
    let hero = game.current_hero_id().unwrap();
    if let Some(e) = game.board.entity_mut(hero) {
        e.gold = 200;
        e.vitality.body = 1;
        e.vitality.mind = 1;
    }
    let events = game.apply(Action::EndTurn);
    assert_eq!(game.phase, Phase::EventChoice);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::DungeonEventChoice {
            card: DungeonCard::KindFairy
        }
    )));
    // Con la carta pendiente no se puede actuar en el tablero.
    game.apply(Action::Step(Direction::East));
    assert_eq!(game.phase, Phase::EventChoice);
    let events = game.apply(Action::ResolveEvent { choice: 0 });
    assert!(events.iter().any(|e| matches!(
        e,
        Event::DungeonEventCard {
            card: DungeonCard::KindFairy,
            ..
        }
    )));
    let e = game.board.entity(hero).unwrap();
    assert_eq!(e.gold, 100);
    assert_eq!(e.vitality.body, e.vitality.max_body);
    assert_eq!(e.vitality.mind, e.vitality.max_mind);
    assert_eq!(game.phase, Phase::HeroTurn);
}

#[test]
fn dungeon_events_do_not_trigger_with_monsters_in_sight() {
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #1111#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 4, 1, 1, Goblin, Minion, -",
    )
    .unwrap();
    let mut game = GameState::with_dice(map, Box::new(ScriptedDice::new(vec![]).with_d6(vec![1])));
    game.board.kill_all = false;
    game.dungeon.enabled = true;
    game.dungeon.threshold = 1;
    let events = game.apply(Action::EndTurn);
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::DungeonEventCheck { .. }))
    );
}

#[test]
fn dungeon_events_trigger_with_only_hidden_monsters() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1111##\n\
         #1111##\n\
         #######\n\
         #2222##\n\
         #2222##\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 2, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 5, 2, Goblin, Minion, -\n\
         [STAIRS]\n\
         1, 1, 1",
    )
    .unwrap();
    let mut game = GameState::with_dice(map, Box::new(ScriptedDice::new(vec![]).with_d6(vec![1])));
    game.board.kill_all = false;
    game.dungeon.enabled = true;
    game.dungeon.threshold = 1;
    game.dungeon.draw = vec![DungeonCard::KindGhost];
    game.dungeon.discard.clear();
    let events = game.apply(Action::EndTurn);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::DungeonEventCheck { .. }))
    );
    assert!(events.iter().any(|e| matches!(
        e,
        Event::DungeonEventShow {
            card: DungeonCard::KindGhost
        }
    )));
}

#[test]
fn every_dungeon_card_resolves_without_panic() {
    for card in DungeonCard::ALL {
        let mut game = GameState::with_dice(event_map(), Box::new(ScriptedDice::new(vec![])));
        game.board.kill_all = false;
        game.dungeon.enabled = true;
        game.dungeon.threshold = 1;
        game.dungeon.draw = vec![card];
        game.dungeon.discard = DungeonCard::ALL
            .iter()
            .copied()
            .filter(|c| *c != card)
            .collect();
        let hero = game.current_hero_id().unwrap();
        if let Some(e) = game.board.entity_mut(hero) {
            e.gold = 500;
        }
        game.apply(Action::EndTurn);
        // Todas las cartas se muestran y esperan confirmación. Las que
        // encadenan más cartas vuelven a pausar: resolvemos hasta terminar.
        let mut guard = 0;
        while game.phase == Phase::EventChoice && guard < 20 {
            guard += 1;
            game.apply(Action::ResolveEvent { choice: 0 });
        }
        assert!(
            !matches!(game.phase, Phase::EventChoice),
            "la carta {:?} se quedó esperando",
            card
        );
    }
}

// Misión 10: cruzar una puerta mágica teletransporta al número obtenido.
#[test]
fn magic_door_teleports_to_numbered_cell() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11122#\n\
         #11122#\n\
         #11122#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 3, 2, 1, Human, Barbarian, broad_sword\n\
         Enemy, 5, 2, 2, Goblin, Minion, -\n\
         [STAIRS]\n\
         1, 2, 1\n\
         [TELEPORT]\n\
         3, 2, 2\n\
         4, 5, 1\n\
         [DOORS]\n\
         3, 2, E",
    )
    .unwrap();
    let mut game =
        GameState::with_dice(map, Box::new(ScriptedDice::new(vec![]).with_d6(vec![1, 2])));
    let hero = game.current_hero_id().unwrap();
    let events = game.apply(Action::RollMove { faces: vec![6, 6] });
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::TurnStarted { .. }))
    );
    let events = game.apply(Action::Step(Direction::East));
    assert!(events.iter().any(|e| matches!(
        e,
        Event::Teleported { to, .. } if to.x == 2 && to.y == 2
    )));
    assert_eq!(
        game.board.position_of(hero).map(|p| (p.x, p.y)),
        Some((2, 2))
    );
}

// Si la casilla de destino está ocupada, el ocupante pierde 1 PC y vuelve a tirar.
#[test]
fn magic_door_chain_moves_occupant() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11122#\n\
         #11122#\n\
         #11122#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 3, 2, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 2, 1, Mummy, Warrior, -\n\
         [STAIRS]\n\
         1, 3, 1\n\
         [TELEPORT]\n\
         3, 2, 2\n\
         4, 5, 1\n\
         [DOORS]\n\
         3, 2, E",
    )
    .unwrap();
    let mut game = GameState::with_dice(
        map,
        Box::new(ScriptedDice::new(vec![]).with_d6(vec![1, 2, 2, 2])),
    );
    let hero = game.current_hero_id().unwrap();
    let monster = game.board.living_enemies()[0];
    game.apply(Action::RollMove { faces: vec![6, 6] });
    let events = game.apply(Action::Step(Direction::East));
    assert_eq!(
        game.board.position_of(hero).map(|p| (p.x, p.y)),
        Some((2, 2))
    );
    assert_eq!(
        game.board.position_of(monster).map(|p| (p.x, p.y)),
        Some((5, 1))
    );
    assert_eq!(game.board.entity(monster).map(|e| e.vitality.body), Some(1));
    assert_eq!(
        events
            .iter()
            .filter(|e| matches!(e, Event::Teleported { .. }))
            .count(),
        2
    );
}

// Misión 10: oro maldito de la mina (no ataca/defiende; al soltarlo desaparece).
#[test]
fn mine_gold_is_cursed_and_vanishes_when_dropped() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #111#\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 2, 1, 1, Human, Barbarian, broad_sword\n\
         [STAIRS]\n\
         1, 1, 1\n\
         [MINE_GOLD]\n\
         1, 5000",
    )
    .unwrap();
    let mut game = GameState::with_dice(map, Box::new(ScriptedDice::new(vec![])));
    let hero = game.current_hero_id().unwrap();
    let events = game.apply(Action::RollMove { faces: vec![6, 6] });
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::TurnStarted { .. }))
    );
    let events = game.apply(Action::Step(Direction::South));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::MineGoldTaken { amount: 5000, .. }))
    );
    let e = game.board.entity(hero).unwrap();
    assert!(e.carrying_mine_gold);
    assert_eq!(e.gold, 5000);
    assert_eq!(e.attack_dice(), 0);
    assert_eq!(e.defense_dice(), 0);
    // G suelta el oro y desaparece.
    let events = game.apply(Action::PickUp);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::MineGoldDropped { amount: 5000, .. }))
    );
    let e = game.board.entity(hero).unwrap();
    assert!(!e.carrying_mine_gold);
    assert_eq!(e.gold, 0);
    // Ya no se puede volver a coger.
    game.apply(Action::Step(Direction::North));
    assert_eq!(game.board.entity(hero).unwrap().gold, 0);
}

#[test]
fn mine_gold_is_fake_at_mission_end() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #111#\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 2, 1, 1, Human, Barbarian, broad_sword\n\
         [STAIRS]\n\
         1, 1, 1\n\
         [MINE_GOLD]\n\
         1, 5000",
    )
    .unwrap();
    let mut game = GameState::with_dice(map, Box::new(ScriptedDice::new(vec![])));
    game.board.claim_mine_gold(game.current_hero_id().unwrap());
    let hero = game.current_hero_id().unwrap();
    assert_eq!(game.board.entity(hero).unwrap().gold, 5000);
    game.board.confiscate_mine_gold();
    assert_eq!(game.board.entity(hero).unwrap().gold, 0);
}

// Misión 10: salir con todos en la escalera exige 2 o 12.
#[test]
fn magic_stairs_exit_needs_two_or_twelve() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11122#\n\
         #11122#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 5, 1, 2, Goblin, Minion, -\n\
         [STAIRS]\n\
         1, 1, 1\n\
         [TELEPORT]\n\
         3, 2, 1\n\
         4, 5, 1\n\
         [DOORS]\n\
         3, 1, E",
    )
    .unwrap();
    let mut game =
        GameState::with_dice(map, Box::new(ScriptedDice::new(vec![]).with_d6(vec![3, 3])));
    game.board.mission_started = true;
    // La tirada falla: sigue el turno del héroe.
    game.apply(Action::EndTurn);
    assert_eq!(game.phase, Phase::HeroTurn);
    // Nueva partida con 1+1 = 2: sale de la misión.
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11122#\n\
         #11122#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 5, 1, 2, Goblin, Minion, -\n\
         [STAIRS]\n\
         1, 1, 1\n\
         [TELEPORT]\n\
         3, 2, 1\n\
         4, 5, 1\n\
         [DOORS]\n\
         3, 1, E",
    )
    .unwrap();
    let mut game =
        GameState::with_dice(map, Box::new(ScriptedDice::new(vec![]).with_d6(vec![1, 1])));
    game.board.mission_started = true;
    let events = game.apply(Action::EndTurn);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::ExitRoll {
            total: 2,
            success: true,
            ..
        }
    )));
    assert!(matches!(game.phase, Phase::Victory | Phase::Shop));
}

// Los monstruos que "aparecen en la entrada" deben salir junto a la
// escalera y quedar a la vista, aunque los héroes ocupen la escalera.
#[test]
fn entrance_summon_appears_near_stairs_and_visible() {
    let map = Map::parse(
        "[TILES]\n\
         #########\n\
         #1111##2#\n\
         #1111##2#\n\
         #########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 7, 1, 2, Goblin, Minion, -\n\
         [STAIRS]\n\
         1, 1, 1",
    )
    .unwrap();
    let mut game = GameState::with_dice(map, Box::new(ScriptedDice::new(vec![]).with_d6(vec![1])));
    game.dungeon.enabled = true;
    game.dungeon.threshold = 1;
    game.dungeon.draw = vec![DungeonCard::Assassins];
    game.dungeon.discard.clear();
    game.apply(Action::EndTurn);
    assert_eq!(game.phase, Phase::EventChoice);
    game.apply(Action::ResolveEvent { choice: 0 });
    let enemies: Vec<_> = game
        .board
        .entities
        .iter()
        .filter(|e| e.is_enemy() && e.is_alive() && e.room_id == 1)
        .collect();
    assert!(enemies.len() >= 4, "aparecieron {}", enemies.len());
    for enemy in enemies {
        let d = (enemy.position.x - 1).abs() + (enemy.position.y - 1).abs();
        assert!(d <= 3, "monstruo demasiado lejos: {enemy:?}");
        assert!(
            game.board
                .map
                .is_visible(enemy.position.x, enemy.position.y),
            "monstruo no visible en {:?}",
            enemy.position
        );
    }
}

// Fantasmagoría: sacrificar un hechizo es opcional; también se puede
// aceptar perder 1 PM.
#[test]
fn phantasmagoria_spell_sacrifice_is_optional() {
    let map = |_unused: ()| {
        Map::parse(
            "[TILES]\n\
             #####\n\
             #111#\n\
             #####\n\
             [ENTITIES]\n\
             Hero, 2, 1, 1, Human, Mage, dagger\n\
             [STAIRS]\n\
             1, 1, 1",
        )
        .unwrap()
    };
    // Sin sacrificio: pierde 1 PM.
    let mut game = GameState::with_dice(
        map(()),
        Box::new(ScriptedDice::new(vec![]).with_d6(vec![1])),
    );
    game.dungeon.enabled = true;
    game.dungeon.threshold = 1;
    game.dungeon.draw = vec![DungeonCard::Phantasmagoria];
    game.dungeon.discard.clear();
    let hero = game.current_hero_id().unwrap();
    if let Some(entity) = game.board.entity_mut(hero) {
        entity.spells = rolegame::entity::shared::spell::by_element(
            rolegame::entity::shared::spell::SpellElement::Fire,
        );
        entity.spell_used = vec![false; entity.spells.len()];
    }
    let mind = game.board.entity(hero).unwrap().vitality.mind;
    game.apply(Action::EndTurn);
    assert_eq!(game.phase, Phase::EventChoice);
    let options = game
        .event_card_options(DungeonCard::Phantasmagoria)
        .expect("opciones de sacrificio");
    assert_eq!(options[0], "No sacrificar (sufrir el efecto)");
    assert!(options.len() > 1);
    game.apply(Action::ResolveEvent { choice: 0 });
    assert_eq!(game.board.entity(hero).unwrap().vitality.mind, mind - 1);
    assert!(
        !game
            .board
            .entity(hero)
            .unwrap()
            .spell_used
            .iter()
            .any(|u| *u)
    );

    // Sacrificando el primer hechizo disponible: conserva la mente.
    let mut game = GameState::with_dice(
        map(()),
        Box::new(ScriptedDice::new(vec![]).with_d6(vec![1])),
    );
    game.dungeon.enabled = true;
    game.dungeon.threshold = 1;
    game.dungeon.draw = vec![DungeonCard::Phantasmagoria];
    game.dungeon.discard.clear();
    let hero = game.current_hero_id().unwrap();
    if let Some(entity) = game.board.entity_mut(hero) {
        entity.spells = rolegame::entity::shared::spell::by_element(
            rolegame::entity::shared::spell::SpellElement::Fire,
        );
        entity.spell_used = vec![false; entity.spells.len()];
    }
    let mind = game.board.entity(hero).unwrap().vitality.mind;
    game.apply(Action::EndTurn);
    game.apply(Action::ResolveEvent { choice: 1 });
    assert_eq!(game.board.entity(hero).unwrap().vitality.mind, mind);
    assert!(
        game.board
            .entity(hero)
            .unwrap()
            .spell_used
            .iter()
            .any(|u| *u)
    );
}

// El Rey Antiguo: la momia surge sin foso y sus 100 monedas las cobra
// directamente quien la mata.
#[test]
fn ancient_king_mummy_spawns_without_pit_and_direct_loot() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #111#\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 2, 1, 1, Human, Barbarian, broad_sword\n\
         [STAIRS]\n\
         1, 1, 1",
    )
    .unwrap();
    let mut game = GameState::with_dice(map, Box::new(ScriptedDice::new(vec![]).with_d6(vec![1])));
    game.dungeon.enabled = true;
    game.dungeon.threshold = 1;
    game.dungeon.draw = vec![DungeonCard::AncientKing];
    game.dungeon.discard.clear();
    game.apply(Action::EndTurn);
    game.apply(Action::ResolveEvent { choice: 0 });
    let mummy = game
        .board
        .entities
        .iter()
        .find(|e| e.is_enemy() && e.name().contains("Momia"))
        .expect("momia del Rey Antiguo");
    assert!(mummy.direct_loot);
    assert_eq!(mummy.loot_gold, 100);
    assert!(!matches!(
        game.board.map.tile_at(mummy.position.x, mummy.position.y),
        Some(rolegame::map::Tile::Pit { .. })
    ));
}

#[test]
fn direct_loot_goes_to_killer() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1111##\n\
         #1111##\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 1, Goblin, Minion, -\n\
         [STAIRS]\n\
         3, 2, 1",
    )
    .unwrap();
    let mut game = GameState::with_dice(
        map,
        Box::new(ScriptedDice::new(vec![DiceFace::Skull, DiceFace::Skull])),
    );
    let hero = game.current_hero_id().unwrap();
    let enemy = game.board.living_enemies()[0];
    if let Some(e) = game.board.entity_mut(enemy) {
        e.vitality.body = 1;
        e.vitality.max_body = 1;
        e.combat.defense = 0;
        e.direct_loot = true;
        e.loot_gold = 100;
    }
    game.apply(Action::RollMove { faces: vec![6, 6] });
    let events = game.apply(Action::Attack(enemy));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::GoldFound { amount: 100, .. })),
        "eventos: {events:?}, oro: {}",
        game.board.entity(hero).unwrap().gold
    );
    assert_eq!(game.board.entity(hero).unwrap().gold, 100);
}

// Las trampas de pasillo no pueden heredar la sala vecina: si lo hacen,
// el modelo de bordes corta la línea de visión y el paso del pasillo.
#[test]
fn corridor_trap_does_not_inherit_adjacent_room() {
    let map = Map::load("maps/base/mision04.txt").unwrap();
    assert_eq!(map.room_id_at(5, 19), 0);
    let board = Board::new(map);
    let from = Position::new(24, 19);
    assert!(board.line_of_sight_sight(from, Position::new(5, 19)));
    assert!(board.line_of_sight_sight(from, Position::new(3, 19)));
}

// Un monstruo que sobrevive a un ataque no contraataca en el acto: su ataque
// llega en el turno de Zargon (no pierde ese turno).
#[test]
fn monster_that_survived_attacks_on_zargon_turn() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1111##\n\
         #1111##\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 1, Orc, Warrior, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    if let Some(e) = board.entity_mut(enemy) {
        e.vitality.body = 5;
        e.vitality.max_body = 5;
    }
    let mut turn = turn_with(6);
    // El héroe falla el ataque (todo escudos negros): el orco sobrevive.
    let mut dice = ScriptedDice::new(vec![
        DiceFace::BlackShield,
        DiceFace::BlackShield,
        DiceFace::BlackShield,
    ]);
    let _ = board.attack_action(hero, enemy, Some(&mut turn), &mut dice);
    assert!(board.entity(enemy).is_some_and(|e| e.is_alive()));
    // En el turno de Zargon el orco sí ataca.
    let events = board.act_enemy(enemy, &mut dice);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::AttackResolved { attacker, .. } if *attacker == enemy
    )));
}

// Fuego de la Ira y Bola de Fuego muestran sus dados rojos y el daño/muerte.
#[test]
fn fire_spells_show_their_dice_and_damage() {
    let make = || {
        Map::parse(
            "[TILES]\n\
             #######\n\
             #1111##\n\
             #1111##\n\
             #######\n\
             [ENTITIES]\n\
             Hero, 1, 1, 1, Human, Mage, dagger\n\
             Enemy, 2, 1, 1, Orc, Warrior, -",
        )
        .unwrap()
    };
    // Fuego de la Ira: 1 rojo, 1 = no resiste y muere.
    let mut board = Board::new(make());
    let hero = hero_id(&board);
    if let Some(entity) = board.entity_mut(hero) {
        entity.spells = rolegame::entity::shared::spell::by_element(
            rolegame::entity::shared::spell::SpellElement::Fire,
        );
        entity.spell_used = vec![false; entity.spells.len()];
    }
    let enemy = enemy_id(&board);
    let index = board
        .entity(hero)
        .unwrap()
        .spells
        .iter()
        .position(|s| s.effect == SpellEffect::WrathFire)
        .expect("Fuego de la Ira");
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![]).with_d6(vec![1]);
    let events = board.cast_spell(hero, index, Some(enemy), Some(&mut turn), &mut dice);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::SpellRoll { faces, result, .. }
            if faces == &[1] && result.contains("Eliminado")
    )));

    // Bola de Fuego: dos rojos, 5+5 = 0 daño.
    let mut board = Board::new(make());
    let hero = hero_id(&board);
    if let Some(entity) = board.entity_mut(hero) {
        entity.spells = rolegame::entity::shared::spell::by_element(
            rolegame::entity::shared::spell::SpellElement::Fire,
        );
        entity.spell_used = vec![false; entity.spells.len()];
    }
    let enemy = enemy_id(&board);
    let index = board
        .entity(hero)
        .unwrap()
        .spells
        .iter()
        .position(|s| s.effect == SpellEffect::Fireball)
        .expect("Bola de Fuego");
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![]).with_d6(vec![5, 5]);
    let events = board.cast_spell(hero, index, Some(enemy), Some(&mut turn), &mut dice);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::SpellRoll { faces, result, .. }
            if faces == &[5, 5] && result.contains("0 de daño")
    )));
}

fn jump_map() -> Map {
    Map::parse(
        "[TILES]\n\
         #######\n\
         #1^11##\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword",
    )
    .unwrap()
}

// Saltar una trampa siempre muestra el dado; si sale escudo, salta.
#[test]
fn jump_roll_is_shown_on_success() {
    let mut board = Board::new(jump_map());
    let hero = hero_id(&board);
    if let Some(tile) = board.map.tile_at_mut(2, 1) {
        *tile = Tile::Trap {
            kind: TrapType::Spear,
            discovered: true,
            active: true,
            identified: true,
        };
    }
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![DiceFace::WhiteShield]);
    let events = board.jump(hero, Direction::East, &mut turn, &mut dice);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::JumpRoll { success: true, faces, .. } if faces == &[DiceFace::WhiteShield]
    )));
    assert_eq!(board.position_of(hero).map(|p| (p.x, p.y)), Some((3, 1)));
}

// Si falla, se queda en la trampa y esta se activa.
#[test]
fn jump_roll_failure_stays_on_trap_and_triggers_it() {
    let mut board = Board::new(jump_map());
    let hero = hero_id(&board);
    if let Some(tile) = board.map.tile_at_mut(2, 1) {
        *tile = Tile::Trap {
            kind: TrapType::Spear,
            discovered: true,
            active: true,
            identified: true,
        };
    }
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull]);
    let events = board.jump(hero, Direction::East, &mut turn, &mut dice);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::JumpRoll { success: false, faces, .. } if faces == &[DiceFace::Skull]
    )));
    assert!(events.iter().any(|e| matches!(
        e,
        Event::Moved { from, to, .. }
            if (from.x, from.y) == (1, 1) && (to.x, to.y) == (2, 1)
    )));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::TrapTriggered { dodged: false, .. }))
    );
    assert_eq!(board.position_of(hero).map(|p| (p.x, p.y)), Some((2, 1)));
    assert_eq!(board.entity(hero).unwrap().vitality.body, 7);
}

// Símbolos de foso en [TILES]: P oculto, 0 descubierto sin identificar,
// o abierto/identificado.
#[test]
fn pit_symbols_in_map() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #Po.#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 3, 1, 0, Human, Barbarian, broad_sword",
    )
    .unwrap();
    assert!(matches!(
        map.tile_at(1, 1),
        Some(Tile::Pit {
            discovered: false,
            ..
        })
    ));
    assert!(matches!(
        map.tile_at(2, 1),
        Some(Tile::Pit {
            discovered: true,
            identified: true,
            ..
        })
    ));
    assert!(matches!(map.tile_at(3, 1), Some(Tile::Floor)));
}

// El ejemplo de docs/formato_mapas.md debe parsear tal cual.
#[test]
fn map_format_guide_example_parses() {
    let map = Map::parse(
        "[MISSION]\n\
         Una sala con un cofre, un orco, una trampa de lanza y un foso.\n\
         [TILES]\n\
         #########\n\
         #1111####\n\
         #1111####\n\
         #1111####\n\
         #.^...P.#\n\
         #########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 2, 1, Orc, Warrior, -\n\
         Furniture, 3, 1, 1, Cofre, C, 1, 1, giro=0\n\
         Treasure, 1, Cofre, 50\n\
         Wandering, Orco\n\
         [STAIRS]\n\
         1, 3, 1\n\
         [DOORS]\n\
         4, 3, S",
    )
    .unwrap();
    assert_eq!((map.width, map.height), (9, 6));
    assert!(matches!(
        map.tile_at(2, 4),
        Some(Tile::Trap {
            kind: TrapType::Spear,
            ..
        })
    ));
    assert!(matches!(map.tile_at(6, 4), Some(Tile::Pit { .. })));
}

// Una trampa dentro de una sala hereda la sala de sus vecinas.
#[test]
fn trap_inside_room_inherits_room() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11^11#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword",
    )
    .unwrap();
    assert_eq!(map.room_id_at(3, 2), 1);
    assert!(matches!(
        map.tile_at(3, 2),
        Some(Tile::Trap {
            kind: TrapType::Spear,
            ..
        })
    ));
}

// La Armadura de Borin se puede poner como botín de mapa y da +2 defensa.
#[test]
fn armor_of_borin_can_be_map_loot() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1111##\n\
         #1111##\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Armor, 1, Armero B, borin\n\
         [STAIRS]\n\
         3, 2, 1",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let before = board.entity(hero).unwrap().defense_dice();
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![]);
    let mut deck = rolegame::game::TreasureDeck::full();
    let events = board.search_treasure(hero, &mut turn, &mut dice, &mut deck);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::ArmorFound { armor, .. } if armor == "Armadura de Borin"
    )));
    let entity = board.entity(hero).unwrap();
    assert!(entity.armor_items.iter().any(|item| item == "borin"));
    assert_eq!(entity.defense_dice(), before + 2);
}

// Misión 7 real: buscar tesoros en la sala 4 (Armero) da la Armadura de Borin.
#[test]
fn mission07_armory_contains_borin_armor() {
    let map = Map::load("maps/base/mision07.txt").unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    // Mover al héroe a una casilla libre de la sala 4 (la del Armero).
    if let Some(entity) = board.entity_mut(hero) {
        entity.position = Position::new(24, 16);
    }
    // La sala debe estar limpia para poder buscar tesoros.
    let room_enemies: Vec<_> = board
        .entities
        .iter()
        .filter(|e| e.is_enemy() && board.map.room_id_at(e.position.x, e.position.y) == 24)
        .map(|e| e.id)
        .collect();
    for id in room_enemies {
        if let Some(entity) = board.entity_mut(id) {
            entity.vitality.body = 0;
        }
    }
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![]);
    let mut deck = rolegame::game::TreasureDeck::full();
    let events = board.search_treasure(hero, &mut turn, &mut dice, &mut deck);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::ArmorFound { armor, .. } if armor == "Armadura de Borin"
    )));
    assert!(
        board
            .entity(hero)
            .unwrap()
            .armor_items
            .iter()
            .any(|item| item == "borin")
    );
}

// Misión 10: el Anillo del Retorno aparece en la sala A tras limpiarla y
// devuelve al portador (y a los héroes que ve) al inicio, una sola vez.
#[test]
fn mission10_ring_of_return_is_loot_and_works() {
    let map = Map::load("maps/base/mision10.txt").unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    if let Some(entity) = board.entity_mut(hero) {
        entity.position = Position::new(24, 12);
    }
    // Limpiar la sala 10 (los dos Guerreros del Terror).
    let enemies: Vec<_> = board
        .entities
        .iter()
        .filter(|e| e.is_enemy() && board.map.room_id_at(e.position.x, e.position.y) == 17)
        .map(|e| e.id)
        .collect();
    assert_eq!(enemies.len(), 2);
    for id in enemies {
        if let Some(entity) = board.entity_mut(id) {
            entity.vitality.body = 0;
        }
    }
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![]);
    let mut deck = rolegame::game::TreasureDeck::full();
    let events = board.search_treasure(hero, &mut turn, &mut dice, &mut deck);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::ArtifactFound { artifact, .. } if artifact == "Anillo del Retorno"
    )));
    assert!(
        board
            .entity(hero)
            .unwrap()
            .artifacts
            .iter()
            .any(|a| a == "retorno")
    );

    let mut turn = turn_with(6);
    let events = board.use_ring_of_return(hero, &mut turn);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::ArtifactUsed { .. }))
    );
    assert_eq!(board.position_of(hero).map(|p| (p.x, p.y)), Some((2, 17)));
    assert!(board.entity(hero).unwrap().artifacts.is_empty());
}

// Misión 11 A: buscar en la Armería (sala 5) da un Escudo.
#[test]
fn mission11_armory_gives_shield() {
    let map = Map::load("maps/base/mision11.txt").unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    if let Some(entity) = board.entity_mut(hero) {
        entity.position = Position::new(21, 15);
    }
    let enemies: Vec<_> = board
        .entities
        .iter()
        .filter(|e| e.is_enemy() && board.map.room_id_at(e.position.x, e.position.y) == 23)
        .map(|e| e.id)
        .collect();
    for id in enemies {
        if let Some(entity) = board.entity_mut(id) {
            entity.vitality.body = 0;
        }
    }
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![]);
    let mut deck = rolegame::game::TreasureDeck::full();
    let events = board.search_treasure(hero, &mut turn, &mut dice, &mut deck);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::ArmorFound { armor, .. } if armor == "Escudo"
    )));
}

// Misión 11 B: la gárgola-estatua duerme hasta que se busca el cofre trampa.
#[test]
fn mission11_gargoyle_statue_wakes_on_chest_trap() {
    let map = Map::load("maps/base/mision11.txt").unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    if let Some(entity) = board.entity_mut(hero) {
        entity.position = Position::new(7, 12);
    }
    let gargoyle = board
        .entities
        .iter()
        .find(|e| e.is_enemy() && e.dormant)
        .map(|e| e.id)
        .expect("gárgola inerte");
    assert!(board.entity(gargoyle).unwrap().dormant);
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![]);
    let mut deck = rolegame::game::TreasureDeck::full();
    let events = board.search_treasure(hero, &mut turn, &mut dice, &mut deck);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::SearchResult(text) if text.contains("cobra vida")
    )));
    assert!(!board.entity(gargoyle).unwrap().dormant);
}

// Misión 11 C: el Guerrero del Terror con botín suelta el Azote de Orcos.
#[test]
fn mission11_terrorwarrior_drops_azote_de_orcos() {
    let map = Map::load("maps/base/mision11.txt").unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let enemy = board
        .entities
        .iter()
        .find(|e| e.is_enemy() && e.loot_weapon.is_some())
        .map(|e| e.id)
        .expect("guerrero con Azote");
    let (ex, ey) = board.position_of(enemy).map(|p| (p.x, p.y)).unwrap();
    if let Some(entity) = board.entity_mut(hero) {
        entity.position = Position::new(ex - 1, ey);
    }
    if let Some(entity) = board.entity_mut(enemy) {
        entity.vitality.body = 1;
        entity.vitality.max_body = 1;
        entity.combat.defense = 0;
    }
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull, DiceFace::Skull]);
    let events = board.attack_action(hero, enemy, Some(&mut turn), &mut dice);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::WeaponFound { weapon, .. } if weapon == "Azote de Orcos"
    )));
    assert!(
        board
            .entity(hero)
            .unwrap()
            .weapons
            .iter()
            .any(|w| w.name == "Azote de Orcos")
    );
}

// Azote de Orcos: contra un orco se ataca dos veces.
#[test]
fn azote_de_orcos_attacks_twice_against_orcs() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1111##\n\
         #1111##\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 1, Orc, Warrior, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    if let Some(e) = board.entity_mut(hero) {
        e.weapon = Some(rolegame::entity::shared::weapon::azote_de_orcos());
    }
    if let Some(e) = board.entity_mut(enemy) {
        e.vitality.body = 6;
        e.vitality.max_body = 6;
        e.combat.defense = 0;
    }
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull; 8]);
    let events = board.attack_action(hero, enemy, Some(&mut turn), &mut dice);
    let attacks = events
        .iter()
        .filter(|e| matches!(e, Event::AttackResolved { .. }))
        .count();
    assert_eq!(attacks, 2);
}

// Misión 12: Estrella de Occidente y Báculo Mágico, y stats del Señor.
#[test]
fn mission12_notes_b_d_e_are_present() {
    let map = Map::load("maps/base/mision12.txt").unwrap();
    assert!(
        map.special_treasures
            .iter()
            .any(|s| { s.room == 12 && s.artifact.as_deref() == Some("estrella") })
    );
    assert!(
        map.special_treasures
            .iter()
            .any(|s| { s.room == 26 && s.weapon.as_deref() == Some("Báculo Mágico") })
    );
    let lord = map
        .entity_placements
        .iter()
        .find(|p| p.entity.identity.name == "El Señor de los Brujos")
        .expect("Señor de los Brujos");
    assert_eq!(lord.entity.combat.attack, 2);
    assert_eq!(lord.entity.fixed_movement, 1);
    assert_eq!(lord.entity.vitality.body, 4);
    assert_eq!(lord.entity.vitality.mind, 6);
    assert!(lord.entity.terror_spells.len() >= 4);
}

// Misión 13: Filo del Espíritu y Cofre B de 200.
#[test]
fn mission13_notes_a_b_are_present() {
    let map = Map::load("maps/base/mision13.txt").unwrap();
    assert!(
        map.special_treasures
            .iter()
            .any(|s| { s.room == 24 && s.weapon.as_deref() == Some("Filo del Espíritu") })
    );
    assert!(
        map.special_treasures
            .iter()
            .any(|s| { s.room == 14 && s.gold == 200 })
    );
    assert!(map.tiles.iter().any(|t| matches!(
        t,
        Tile::Trap {
            kind: TrapType::MovingBlock,
            ..
        }
    )));
}

// Casilla de bloque movedizo: tirada roja, daño y no bloquea.
#[test]
fn moving_block_special_does_not_block() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1%11##\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![]).with_d6(vec![4]);
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::DungeonRedRoll { faces, .. } if faces == &[4]
    )));
    assert_eq!(board.position_of(hero).map(|p| (p.x, p.y)), Some((2, 1)));
    assert_eq!(board.entity(hero).unwrap().vitality.body, 7);
    assert!(matches!(
        board.map.tile_at(2, 1),
        Some(Tile::Trap {
            kind: TrapType::MovingBlock,
            ..
        })
    ));
}

// Filo del Espíritu: 4 dados contra no muertos, 3 contra el resto.
#[test]
fn spirit_blade_gets_extra_die_vs_undead() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1111##\n\
         #1111##\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 1, Skeleton, Warrior, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    if let Some(e) = board.entity_mut(hero) {
        e.weapon = Some(rolegame::entity::shared::weapon::filo_del_espiritu());
    }
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![DiceFace::BlackShield; 6]);
    let events = board.attack_action(hero, enemy, Some(&mut turn), &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::AttackResolved { attack_dice: 4, .. }))
    );
}

// Misión 14: Señor fortalecido, solo el Filo le daña y Anillo de Hechizos.
#[test]
fn mission14_witch_lord_notes() {
    let map = Map::load("maps/base/mision14.txt").unwrap();
    assert!(
        map.special_treasures
            .iter()
            .any(|s| { s.room == 11 && s.artifact.as_deref() == Some("hechizos") })
    );
    let lord = map
        .entity_placements
        .iter()
        .find(|p| p.entity.identity.name == "El Señor de los Brujos")
        .expect("Señor de los Brujos");
    let e = &lord.entity;
    assert_eq!(
        (
            e.fixed_movement,
            e.combat.attack,
            e.combat.defense,
            e.vitality.body,
            e.vitality.mind
        ),
        (10, 5, 6, 4, 6)
    );
    assert!(e.only_spirit_blade);
    assert_eq!(e.terror_spells.len(), 6);
}

#[test]
fn witch_lord_is_only_hurt_by_spirit_blade() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1111##\n\
         #1111##\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 1, ChaosSorcerer, Mage, -, -, solo_filo=1",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull; 6]);
    let events = board.attack_action(hero, enemy, Some(&mut turn), &mut dice);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::Blocked { reason, .. } if reason.contains("Filo del Espíritu")
    )));
    // Con el Filo, el ataque se resuelve.
    let mut board = Board::new(
        Map::parse(
            "[TILES]\n\
         #######\n\
         #1111##\n\
         #1111##\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 1, ChaosSorcerer, Mage, -, -, solo_filo=1",
        )
        .unwrap(),
    );
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    if let Some(e) = board.entity_mut(hero) {
        e.weapon = Some(rolegame::entity::shared::weapon::filo_del_espiritu());
    }
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull; 6]);
    let events = board.attack_action(hero, enemy, Some(&mut turn), &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::AttackResolved { .. }))
    );
}

#[test]
fn witch_lord_m10_allows_fire_and_magic_dagger() {
    let map_text = "[TILES]\n\
         #######\n\
         #1111##\n\
         #1111##\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 1, ChaosSorcerer, Mage, -, -, solo_filo=1, permite_fuego=1, permite_daga=1";
    let map = Map::parse(map_text).unwrap();
    let boss_map = map
        .entity_placements
        .iter()
        .find(|p| p.entity.is_enemy())
        .unwrap();
    assert!(boss_map.entity.vulnerable_fire);
    assert!(boss_map.entity.vulnerable_dagger);
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    let body_before = board.entity(enemy).unwrap().vitality.body;
    if let Some(e) = board.entity_mut(hero) {
        e.weapon = Some(rolegame::entity::shared::weapon::magic_throwing_dagger());
    }
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull; 6]);
    let events = board.attack_action(hero, enemy, Some(&mut turn), &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::AttackResolved { damage: 1, .. })),
        "la Daga Mágica Arrojadiza debe causar 1 daño sin defensa: {events:?}"
    );
    assert_eq!(board.entity(enemy).unwrap().vitality.body, body_before - 1);
    assert!(
        board.entity(hero).unwrap().weapon.is_none(),
        "la daga se pierde"
    );

    // Sin permite_daga, la misma daga es rechazada.
    let map = Map::parse(&map_text.replace(", permite_daga=1", "")).unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    if let Some(e) = board.entity_mut(hero) {
        e.weapon = Some(rolegame::entity::shared::weapon::magic_throwing_dagger());
    }
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull; 6]);
    let events = board.attack_action(hero, enemy, Some(&mut turn), &mut dice);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::Blocked { reason, .. } if reason.contains("Filo del Espíritu")
    )));
}

// §8: la UI puede aplazar la fase de Zargon para que el jugador termine de
// ver su ataque antes de que los monstruos se muevan o contraataquen.
#[test]
fn deferred_enemy_phase_waits_for_player_acknowledgement() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 5, 1, 1, Goblin, Minion, -",
    )
    .unwrap();
    let dice = ScriptedDice::new(vec![DiceFace::Skull])
        .with_fallback_face(DiceFace::Skull)
        .with_d6(vec![3, 3, 3, 3]);
    let mut state = GameState::with_dice(map, Box::new(dice));
    let enemy = state
        .board
        .entities
        .iter()
        .find(|e| e.is_enemy())
        .map(|e| (e.id, e.position.x, e.position.y))
        .unwrap();
    state.set_defer_enemy_phase(true);
    state.apply(Action::EndTurn);
    assert!(state.has_pending_enemy_phase());
    // El monstruo aún no se ha movido ni atacado.
    let now = state.board.entity(enemy.0).unwrap().position;
    assert_eq!((now.x, now.y), (enemy.1, enemy.2));
    let events = state.run_pending_enemy_phase();
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::MonsterTurnStarted))
    );
    assert!(!state.has_pending_enemy_phase());
}

// §2: el mínimo gratis se consume paso a paso; la vista previa no engaña
// mostrando casillas extra después de gastar parte del mínimo.
#[test]
fn free_move_preview_shrinks_as_steps_are_used() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 5, 1, 1, Goblin, Minion, -",
    )
    .unwrap();
    let dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::BlackShield);
    let mut state = GameState::with_dice(map, Box::new(dice));
    assert_eq!(state.turn.pending_move, Some(2));
    assert_eq!(state.movement_preview_steps(), 2);
    state.apply(Action::Step(Direction::East));
    assert_eq!(state.turn.movement_remaining, 1);
    assert_eq!(state.movement_preview_steps(), 1);
}

// §9: la salida puede exigir limpiar la misión antes de dar la victoria.
#[test]
fn exit_can_require_kill_all() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1...2#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 5, 1, 2, Goblin, Minion, -\n\
         [EXIT]\n\
         1, 1, requiere=kill_all",
    )
    .unwrap();
    let mut board = Board::new(map);
    assert!(
        board.check_objective().is_none(),
        "con un monstruo vivo la salida no debe ganar"
    );
    let enemy = board
        .entities
        .iter()
        .find(|e| e.is_enemy())
        .map(|e| e.id)
        .unwrap();
    if let Some(e) = board.entity_mut(enemy) {
        e.vitality.body = 0;
    }
    assert!(
        matches!(board.check_objective(), Some(Event::Victory)),
        "sin monstruos vivos la salida debe ganar"
    );
}

#[test]
fn exit_without_requirement_still_wins() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1...2#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 5, 1, 2, Goblin, Minion, -\n\
         [EXIT]\n\
         1, 1",
    )
    .unwrap();
    let mut board = Board::new(map);
    assert!(matches!(board.check_objective(), Some(Event::Victory)));
}

// §8: Zargon prioriza héroes frágiles y lanzadores si están en alcance.
#[test]
fn enemy_prefers_caster_target_when_adjacent_to_both() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 2, 1, 1, Human, Barbarian, broad_sword\n\
         Hero, 1, 2, 1, Human, Mage, dagger\n\
         Enemy, 1, 1, 1, Orc, Warrior, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.update_visibility();
    let enemy = board
        .entities
        .iter()
        .find(|e| e.is_enemy())
        .map(|e| e.id)
        .unwrap();
    if let Some(e) = board.entity_mut(enemy) {
        e.active = true;
    }
    let mage = board
        .entities
        .iter()
        .find(|e| e.identity.class == "Mage")
        .map(|e| e.id)
        .unwrap();
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull]).with_fallback_face(DiceFace::Skull);
    let events = board.act_enemy(enemy, &mut dice);
    assert!(
        events.iter().any(|e| matches!(
            e,
            Event::AttackResolved { defender, .. } if *defender == mage
        )),
        "el orco debe atacar al Mago: {:?}",
        events.iter().map(|e| e.text()).collect::<Vec<_>>()
    );
}

// §2: gastar los 8 pasos sin tirar y descubrir un monstruo a mitad de camino
// no termina el turno: el héroe conserva su acción (poción, habilidad, ataque).
#[test]
fn hero_keeps_action_after_auto_eight_reveals_enemy() {
    let map = Map::parse(
        "[TILES]\n\
         #############\n\
         #11112222222#\n\
         #############\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 11, 1, 2, Goblin, Minion, -\n\
         [DOORS]\n\
         4, 1, E",
    )
    .unwrap();
    let dice = ScriptedDice::new(vec![DiceFace::Skull]).with_fallback_face(DiceFace::Skull);
    let mut state = GameState::with_dice(map, Box::new(dice));
    state.apply(Action::TakeEight);
    for _ in 0..8 {
        state.apply(Action::Step(Direction::East));
    }
    assert!(
        state.board.has_visible_enemies(),
        "el goblin ya está a la vista"
    );
    assert!(!state.turn.turn_over, "el turno sigue abierto");
    assert!(
        state.turn.can_take_action(),
        "el héroe aún puede realizar su acción"
    );
    let hero = state.current_hero_id().unwrap();
    state
        .board
        .entity_mut(hero)
        .unwrap()
        .potions
        .push(rolegame::entity::shared::potion::healing_potion());
    let events = state.apply(Action::DrinkPotion { potion: 0 });
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::PotionDrunk { .. }))
    );
    assert_eq!(state.phase, Phase::HeroTurn);
    assert_eq!(state.current_hero_id(), Some(hero));
}

// §3: un ataque cuerpo a cuerpo no atraviesa muros de borde ni puertas
// cerradas, aunque las dos casillas sean ortogonalmente adyacentes.
#[test]
fn melee_cannot_attack_through_wall_or_closed_door() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1122.#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 2, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 3, 1, 2, Goblin, Minion, -\n\
         [DOORS]\n\
         2, 1, E",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.update_visibility();
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    if let Some(entity) = board.entity_mut(enemy) {
        entity.active = true;
    }
    assert!(
        !board.can_attack(hero, enemy),
        "el héroe no puede atacar a través de la puerta cerrada"
    );
    assert!(
        !board.can_attack(enemy, hero),
        "el monstruo no puede atacar a través de la puerta cerrada"
    );
    let mut dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull);
    let events = board.act_enemy(enemy, &mut dice);
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, Event::AttackResolved { .. })),
        "el monstruo no debe atacar desde detrás de la puerta"
    );

    board.map.doors[0].open = true;
    assert!(
        board.can_attack(hero, enemy),
        "con la puerta abierta sí pueden atacarse"
    );
}

// §8: si el monstruo ya estaba junto al héroe y ataca sin moverse antes,
// puede apartarse después aprovechando su movimiento libre.
#[test]
fn melee_enemy_that_attacked_without_moving_can_disengage() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 1, Orc, Warrior, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.update_visibility();
    let enemy = enemy_id(&board);
    if let Some(e) = board.entity_mut(enemy) {
        e.active = true;
    }
    let mut dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull);
    let events = board.act_enemy(enemy, &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::AttackResolved { .. }))
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::MonsterMoved { .. })),
        "si no se movió antes de atacar, puede apartarse después"
    );
    let pos = board.position_of(enemy).unwrap();
    assert!(!pos.is_orthogonal_adjacent(&Position::new(1, 1)));
}

// §8: un monstruo cuerpo a cuerpo que ataca desde su casilla se aparta
// después si otro monstruo puede ocupar su lugar junto al héroe.
#[test]
fn melee_enemy_disengages_after_attack_to_let_ally_engage() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 1, Orc, Warrior, -\n\
         Enemy, 3, 1, 1, Orc, Warrior, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.update_visibility();
    for entity in board.entities.iter_mut().filter(|e| e.is_enemy()) {
        entity.active = true;
    }
    let hero = hero_id(&board);
    let enemies: Vec<EntityId> = board
        .entities
        .iter()
        .filter(|e| e.is_enemy())
        .map(|e| e.id)
        .collect();
    let mut dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull);
    let events = board.enemy_turn(&mut dice);
    let attacks = events
        .iter()
        .filter(|e| matches!(e, Event::AttackResolved { defender, .. } if *defender == hero))
        .count();
    assert_eq!(attacks, 2, "los dos orcos deben atacar al héroe");
    let a_pos = board.position_of(enemies[0]).unwrap();
    let b_pos = board.position_of(enemies[1]).unwrap();
    assert_ne!(a_pos, Position::new(2, 1), "el primer orco debe apartarse");
    assert!(
        !a_pos.is_orthogonal_adjacent(&Position::new(1, 1)),
        "debe dejar libre la casilla adyacente al héroe"
    );
    assert_eq!(b_pos, Position::new(2, 1), "el segundo orco ocupa su lugar");
}

// §8: sin movimientos libres, el monstruo no puede apartarse tras atacar.
#[test]
fn melee_enemy_without_movement_points_does_not_disengage() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 1, Orc, Warrior, -\n\
         Enemy, 3, 1, 1, Orc, Warrior, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.update_visibility();
    let enemies: Vec<EntityId> = board
        .entities
        .iter()
        .filter(|e| e.is_enemy())
        .map(|e| e.id)
        .collect();
    for entity in board.entities.iter_mut().filter(|e| e.is_enemy()) {
        entity.active = true;
    }
    board.entity_mut(enemies[0]).unwrap().fixed_movement = 0;
    let mut dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull);
    let events = board.act_enemy(enemies[0], &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::AttackResolved { .. }))
    );
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::MonsterMoved { .. }))
    );
    assert_eq!(board.position_of(enemies[0]), Some(Position::new(2, 1)));
}

// §8: un monstruo cuerpo a cuerpo se aparta también para dejar línea de
// tiro a un aliado que ataca a distancia.
#[test]
fn melee_enemy_disengages_to_clear_line_for_ranged_ally() {
    let map = Map::parse(
        "[TILES]\n\
         #########\n\
         #1111111#\n\
         #1111111#\n\
         #########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 1, Orc, Warrior, -\n\
         Enemy, 4, 1, 1, OrcArcher, Archer, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.update_visibility();
    let enemies: Vec<EntityId> = board
        .entities
        .iter()
        .filter(|e| e.is_enemy())
        .map(|e| e.id)
        .collect();
    for entity in board.entities.iter_mut().filter(|e| e.is_enemy()) {
        entity.active = true;
    }
    let mut dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull);
    let events = board.act_enemy(enemies[0], &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::AttackResolved { .. }))
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::MonsterMoved { .. })),
        "el orco debe apartarse para abrir la línea de tiro: {:?}",
        events.iter().map(|e| e.text()).collect::<Vec<_>>()
    );
    let pos = board.position_of(enemies[0]).unwrap();
    assert!(!pos.is_orthogonal_adjacent(&Position::new(1, 1)));
    let events = board.act_enemy(enemies[1], &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::AttackResolved { .. })),
        "el arquero debe poder disparar tras el relevo"
    );
}

// §8: si el monstruo se movió antes de atacar, no puede volver a moverse
// después (no se parte el movimiento alrededor de la acción).
#[test]
fn melee_enemy_that_moved_before_attacking_does_not_move_after() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 3, 1, 1, Orc, Warrior, -\n\
         Enemy, 4, 2, 1, Orc, Warrior, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.update_visibility();
    let enemies: Vec<EntityId> = board
        .entities
        .iter()
        .filter(|e| e.is_enemy())
        .map(|e| e.id)
        .collect();
    for entity in board.entities.iter_mut().filter(|e| e.is_enemy()) {
        entity.active = true;
    }
    let mut dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull);
    let events = board.act_enemy(enemies[0], &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::AttackResolved { .. }))
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::MonsterMoved { .. }))
    );
    assert_eq!(
        board.position_of(enemies[0]),
        Some(Position::new(2, 1)),
        "tras moverse y atacar debe quedarse en la casilla adyacente"
    );
}

// §8: en Fácil Zargon va al más cercano, sin priorizar lanzadores.
#[test]
fn easy_difficulty_targets_nearest_hero_instead_of_caster() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 2, 1, 1, Human, Barbarian, broad_sword\n\
         Hero, 1, 2, 1, Human, Mage, dagger\n\
         Enemy, 1, 1, 1, Orc, Warrior, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.difficulty = rolegame::game::Difficulty::Easy;
    board.update_visibility();
    let enemy = board
        .entities
        .iter()
        .find(|e| e.is_enemy())
        .map(|e| e.id)
        .unwrap();
    if let Some(e) = board.entity_mut(enemy) {
        e.active = true;
    }
    let barbarian = board
        .entities
        .iter()
        .find(|e| e.identity.class == "Barbarian")
        .map(|e| e.id)
        .unwrap();
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull]).with_fallback_face(DiceFace::Skull);
    let events = board.act_enemy(enemy, &mut dice);
    assert!(
        events.iter().any(|e| matches!(
            e,
            Event::AttackResolved { defender, .. } if *defender == barbarian
        )),
        "en Fácil debe atacar al Bárbaro cercano: {:?}",
        events.iter().map(|e| e.text()).collect::<Vec<_>>()
    );
}

// §8: un arquero mantiene la distancia (kiting) y retrocede si el héroe se le pega.
#[test]
fn ranged_enemy_retreats_then_shoots_on_normal() {
    let map = Map::parse(
        "[TILES]\n\
         #########\n\
         #1111111#\n\
         #########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 1, OrcArcher, Archer, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.update_visibility();
    let enemy = board
        .entities
        .iter()
        .find(|e| e.is_enemy())
        .map(|e| e.id)
        .unwrap();
    if let Some(e) = board.entity_mut(enemy) {
        e.active = true;
    }
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull]).with_fallback_face(DiceFace::Skull);
    let events = board.act_enemy(enemy, &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::MonsterMoved { .. })),
        "el arquero debe retroceder: {:?}",
        events.iter().map(|e| e.text()).collect::<Vec<_>>()
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::AttackResolved { .. })),
        "tras retroceder debe disparar: {:?}",
        events.iter().map(|e| e.text()).collect::<Vec<_>>()
    );
    let hero = hero_id(&board);
    let distance = board
        .position_of(enemy)
        .unwrap()
        .manhattan(&board.position_of(hero).unwrap());
    assert!(
        distance > 1,
        "debe mantener la distancia, quedó a {distance}"
    );
}

// §8: en Fácil el arquero no hace kiting y dispara desde donde está.
#[test]
fn ranged_enemy_does_not_kite_on_easy() {
    let map = Map::parse(
        "[TILES]\n\
         #########\n\
         #1111111#\n\
         #########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 1, OrcArcher, Archer, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.difficulty = rolegame::game::Difficulty::Easy;
    board.update_visibility();
    let enemy = board
        .entities
        .iter()
        .find(|e| e.is_enemy())
        .map(|e| e.id)
        .unwrap();
    if let Some(e) = board.entity_mut(enemy) {
        e.active = true;
    }
    let start = board.position_of(enemy).unwrap();
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull]).with_fallback_face(DiceFace::Skull);
    let events = board.act_enemy(enemy, &mut dice);
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::MonsterMoved { .. })),
        "en Fácil no debe retroceder"
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::AttackResolved { .. }))
    );
    assert_eq!(board.position_of(enemy), Some(start));
}

// §5: puerta cerrada con llave; el objeto se obtiene al buscar tesoro.
#[test]
fn locked_door_needs_key() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1122##\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 2, 1, 1, Human, Barbarian, broad_sword\n\
         [DOORS]\n\
         2, 1, E\n\
         [LOCK]\n\
         2, 1, E, Llave de Cobre",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let events = board.open_door(hero, Direction::East);
    assert!(
        events.iter().any(
            |e| matches!(e, Event::Blocked { reason, .. } if reason.contains("Llave de Cobre"))
        ),
        "la puerta debe pedir la llave"
    );
    if let Some(e) = board.entity_mut(hero) {
        e.keys.push("Llave de Cobre".to_string());
    }
    let events = board.open_door(hero, Direction::East);
    assert!(
        events.iter().any(|e| matches!(e, Event::DoorOpened { .. })),
        "con la llave la puerta debe abrirse"
    );
}

#[test]
fn searching_treasure_grants_key_item() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Treasure, 1, Llave de Cobre, 0\n\
         [DOORS]\n\
         1, 1, E\n\
         [LOCK]\n\
         5, 1, E, Llave de Cobre",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let mut turn = turn_with(6);
    let mut dice = ScriptedDice::new(vec![]);
    let mut deck = rolegame::game::TreasureDeck::full();
    let _ = board.search_treasure(hero, &mut turn, &mut dice, &mut deck);
    assert!(
        board
            .entity(hero)
            .is_some_and(|e| e.keys.iter().any(|k| k == "Llave de Cobre")),
        "la búsqueda debe entregar la llave"
    );
}

// Clasificación de entidades no enemigas: los PNJ son informantes/neutrales
// y los aliados combatientes o rescatables no cuentan como monstruos.
#[test]
fn ncps_and_allies_are_not_enemy_targets() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11222#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 1, Goblin, Minion, -\n\
         Ally, 4, 1, 2, ElfWarrior, Warrior, -, -, ataque=4, defensa=3, cuerpo=3, mente=2, mov=6, nombre=Mercenario\n\
         Npc, 5, 1, 2, Human, Npc, -, -, nombre=Informante\n\
         [DOORS]\n\
         2, 1, E",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.update_visibility();
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    let ally = board
        .entities
        .iter()
        .find(|e| e.is_ally())
        .expect("falta el aliado")
        .id;
    let npc = board
        .entities
        .iter()
        .find(|e| e.is_npc())
        .expect("falta el PNJ")
        .id;
    assert!(!board.entity(ally).unwrap().is_enemy());
    assert!(!board.entity(npc).unwrap().is_enemy());
    assert!(!board.living_enemies().contains(&ally));
    assert!(!board.living_enemies().contains(&npc));
    assert_eq!(board.entity(ally).unwrap().attack_dice(), 4);
    assert_eq!(board.entity(npc).unwrap().attack_dice(), 0);
    assert_eq!(board.entity(npc).unwrap().defense_dice(), 0);
    // El PNJ no puede ser atacado por nadie y el héroe tampoco ataca aliados.
    assert!(!board.can_attack(hero, npc));
    assert!(!board.can_attack(enemy, npc));
    assert!(!board.can_attack(hero, ally));
    // Los aliados no actúan en el turno de Zargon.
    let mut dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull);
    let before = board.position_of(ally);
    let _ = board.enemy_turn(&mut dice);
    assert_eq!(board.position_of(ally), before);
}

// Las armaduras se pueden poner o guardar: guardadas no dan bonus.
#[test]
fn toggle_armor_switches_between_worn_and_stored() {
    use rolegame::game::Action;
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #1111#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 4, 1, 1, Goblin, Minion, -",
    )
    .unwrap();
    let mut game = GameState::with_dice(map, Box::new(ScriptedDice::new(vec![])));
    let hero = game.current_hero_id().unwrap();
    if let Some(e) = game.board.entity_mut(hero) {
        e.armor_items.push("shield".to_string());
        e.armor_items.push("tiara_gema".to_string());
        e.apply_item_body_bonus("tiara_gema", true);
    }
    let defense_with = game.board.entity(hero).unwrap().defense_dice();
    let max_body_with = game.board.entity(hero).unwrap().vitality.max_body;

    // Guardar el escudo lo quita de la defensa sin perderlo.
    let events = game.apply(Action::ToggleArmor { armor: 0 });
    let e = game.board.entity(hero).unwrap();
    assert_eq!(e.armor_items, vec!["tiara_gema".to_string()]);
    assert_eq!(e.stored_armor, vec!["shield".to_string()]);
    assert_eq!(e.defense_dice(), defense_with - 1);
    assert!(events.iter().any(|ev| ev.text().contains("guardada")));

    // Volver a ponérselo lo aplica de nuevo.
    let events = game.apply(Action::ToggleArmor { armor: 1 });
    let e = game.board.entity(hero).unwrap();
    assert!(e.armor_items.iter().any(|p| p == "shield"));
    assert!(e.stored_armor.is_empty());
    assert_eq!(e.defense_dice(), defense_with);
    assert!(events.iter().any(|ev| ev.text().contains("se pone")));

    // Guardar una pieza con bonus de Cuerpo revierte el máximo y lo restaura.
    let events = game.apply(Action::ToggleArmor { armor: 0 });
    assert!(events.iter().any(|ev| ev.text().contains("se quita")));
    let e = game.board.entity(hero).unwrap();
    assert!(e.stored_armor.iter().any(|p| p == "tiara_gema"));
    assert_eq!(e.vitality.max_body, max_body_with - 1);
    game.apply(Action::ToggleArmor { armor: 1 });
    assert_eq!(
        game.board.entity(hero).unwrap().vitality.max_body,
        max_body_with
    );
}

#[test]
fn stored_armor_can_be_dropped_and_transferred() {
    use rolegame::game::event::InventorySlot;
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Hero, 2, 1, 1, Dwarf, Dwarf, short_sword",
    )
    .unwrap();
    let mut game = GameState::with_dice(map, Box::new(ScriptedDice::new(vec![])));
    let heroes = game.board.living_heroes();
    let (from, to) = (heroes[0], heroes[1]);
    if let Some(e) = game.board.entity_mut(from) {
        e.stored_armor.push("mail".to_string());
    }
    assert!(
        game.board
            .transfer_check(from, to, InventorySlot::Armor(0))
            .is_ok()
    );
    game.board.transfer_item(from, to, InventorySlot::Armor(0));
    let source = game.board.entity(from).unwrap();
    let target = game.board.entity(to).unwrap();
    assert!(source.stored_armor.is_empty());
    assert!(target.armor_items.iter().any(|p| p == "mail"));

    // Al tirar una armadura guardada se elimina sin tocar el cuerpo.
    game.board.toggle_armor(to, 0);
    let target = game.board.entity(to).unwrap();
    assert!(target.stored_armor.iter().any(|p| p == "mail"));
    let body = target.vitality.body;
    let events = game.board.drop_item(to, InventorySlot::Armor(0));
    assert!(events.iter().any(|ev| ev.text().contains("Cota de malla")));
    let target = game.board.entity(to).unwrap();
    assert!(target.stored_armor.is_empty());
    assert_eq!(target.vitality.body, body);
}
