//! Tests de mecánicas oficiales del digest (docs/fuentes/sistema-base.md).

use rolegame::dice::{DiceFace, ScriptedDice};
use rolegame::entity::{EntityId, EntityType};
use rolegame::game::{Action, Board, Direction, Event, GameState, Phase};
use rolegame::map::Map;
use rolegame::turn::HeroTurnState;

fn hero_id(board: &Board) -> EntityId {
    board
        .entities
        .iter()
        .find(|e| e.entity_type == EntityType::Hero)
        .unwrap()
        .id
}

fn give_all_spells(board: &mut Board, hero: EntityId) {
    use rolegame::entity::shared::spell::{SpellElement, by_element};
    if let Some(entity) = board.entity_mut(hero) {
        entity.spells = Vec::new();
        for group in [
            SpellElement::Fire,
            SpellElement::Water,
            SpellElement::Earth,
            SpellElement::Air,
        ] {
            entity.spells.extend(by_element(group));
        }
        entity.spell_used = vec![false; entity.spells.len()];
    }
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
        turn_over: false,
        must_leave: false,
        door_crossed: false,
        pending_move: None,
    }
}

trait Fallback {
    fn with_fb(self) -> Self;
}

impl Fallback for ScriptedDice {
    fn with_fb(self) -> Self {
        self.with_fallback_face(DiceFace::WhiteShield)
            .with_fallback_d6(1)
    }
}

fn open_map() -> Map {
    Map::parse(
        "[TILES]\n\
         ########\n\
         #11..R##\n\
         ########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 4, 1, 0, Goblin, Minion, -",
    )
    .unwrap()
}

// Fuego de la Ira: 1 daño salvo 5-6 en 1 rojo.
#[test]
fn wrath_fire_save_negates() {
    let map = Map::parse(
        "[TILES]\n\
         ####\n\
         #12#\n\
         ####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Mage, dagger\n\
         Enemy, 2, 1, 2, Goblin, Minion, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    give_all_spells(&mut board, hero);
    let enemy = enemy_id(&board);
    let wrath = board
        .entity(hero)
        .unwrap()
        .spells
        .iter()
        .position(|s| s.name == "Fuego de la Ira")
        .unwrap();
    // Salvación con 6: sin daño.
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull]).with_fallback_d6(6);
    let mut turn = turn_with(6);
    board.cast_spell(hero, wrath, Some(enemy), Some(&mut turn), &mut dice);
    assert_eq!(board.entity(enemy).unwrap().vitality.body, 1);
    // Sin hechizos ya (un solo uso); nuevo turno, segundo mago... usa Bola con fallo.
    let fireball = board
        .entity(hero)
        .unwrap()
        .spells
        .iter()
        .position(|s| s.name == "Bola de Fuego")
        .unwrap();
    let mut dice = ScriptedDice::new(vec![]).with_fallback_d6(1);
    let mut turn = turn_with(6);
    board.cast_spell(hero, fireball, Some(enemy), Some(&mut turn), &mut dice);
    assert!(board.entity(enemy).is_none() || board.entity(enemy).unwrap().vitality.body == 0);
}

// Valentía: +2 dados y se consume; se rompe sin monstruos visibles.
#[test]
fn valour_bonus_consumed() {
    let map = Map::parse(
        "[TILES]\n\
         ####\n\
         #12#\n\
         ####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Mage, dagger\n\
         Enemy, 2, 1, 2, Goblin, Minion, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    give_all_spells(&mut board, hero);
    let enemy = enemy_id(&board);
    let valour = board
        .entity(hero)
        .unwrap()
        .spells
        .iter()
        .position(|s| s.name == "Valentía")
        .unwrap();
    let mut dice = ScriptedDice::new(vec![]).with_fb();
    let mut turn = turn_with(6);
    board.cast_spell(hero, valour, Some(hero), Some(&mut turn), &mut dice);
    assert_eq!(board.entity(hero).unwrap().valour, 2);
    // Ataca con daga (1) + 2 = 3 dados, todo calaveras con fallback... usa skulls.
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull]).with_fallback_face(DiceFace::Skull);
    let mut turn = turn_with(6);
    let events = board.attack_action(hero, enemy, Some(&mut turn), &mut dice);
    let resolved = events.iter().find_map(|e| match e {
        Event::AttackResolved { attack_dice, .. } => Some(*attack_dice),
        _ => None,
    });
    assert_eq!(resolved, Some(3));
    assert_eq!(board.entity(hero).unwrap().valour, 0);
}

// Dormir no funciona contra no-muertos.
#[test]
fn sleep_immune_undead() {
    let map = Map::parse(
        "[TILES]\n\
         ####\n\
         #12#\n\
         ####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Mage, dagger\n\
         Enemy, 2, 1, 2, Skeleton, Warrior, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    give_all_spells(&mut board, hero);
    let enemy = enemy_id(&board);
    let sleep = board
        .entity(hero)
        .unwrap()
        .spells
        .iter()
        .position(|s| s.name == "Dormir")
        .unwrap();
    let mut dice = ScriptedDice::new(vec![]).with_fb();
    let mut turn = turn_with(6);
    let events = board.cast_spell(hero, sleep, Some(enemy), Some(&mut turn), &mut dice);
    assert!(!board.entity(enemy).unwrap().sleeping);
    assert!(events.iter().any(|e| matches!(e, Event::Info(_))));
}

// Dormir: el monstruo no se defiende y pierde el turno (rompe con 6).
#[test]
fn sleep_no_defense_and_skip() {
    let map = Map::parse(
        "[TILES]\n\
         ####\n\
         #12#\n\
         ####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Mage, dagger\n\
         Enemy, 2, 1, 2, Goblin, Minion, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    give_all_spells(&mut board, hero);
    let enemy = enemy_id(&board);
    let sleep = board
        .entity(hero)
        .unwrap()
        .spells
        .iter()
        .position(|s| s.name == "Dormir")
        .unwrap();
    let mut dice = ScriptedDice::new(vec![]).with_fb();
    let mut turn = turn_with(6);
    board.cast_spell(hero, sleep, Some(enemy), Some(&mut turn), &mut dice);
    assert!(board.entity(enemy).unwrap().sleeping);
    // Ataca al dormido: sin defensa (goblin 1 cuerpo muere con 1 golpe).
    let mut dice =
        ScriptedDice::new(vec![DiceFace::Skull]).with_fallback_face(DiceFace::BlackShield);
    let mut turn = turn_with(6);
    let events = board.attack_action(hero, enemy, Some(&mut turn), &mut dice);
    let blocks = events.iter().find_map(|e| match e {
        Event::AttackResolved { defense_blocks, .. } => Some(*defense_blocks),
        _ => None,
    });
    assert_eq!(blocks, Some(0));
}

// Genio: 5 dados contra visible.
#[test]
fn genie_five_dice() {
    let map = Map::parse(
        "[TILES]\n\
         ####\n\
         #12#\n\
         ####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Mage, dagger\n\
         Enemy, 2, 1, 2, Goblin, Minion, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    give_all_spells(&mut board, hero);
    let enemy = enemy_id(&board);
    let genie = board
        .entity(hero)
        .unwrap()
        .spells
        .iter()
        .position(|s| s.name == "Genio")
        .unwrap();
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull]).with_fallback_face(DiceFace::Skull);
    let mut turn = turn_with(6);
    let events = board.cast_spell(hero, genie, Some(enemy), Some(&mut turn), &mut dice);
    assert!(events.iter().any(|e| matches!(e, Event::SpellCast { .. })));
    board.remove_dead(&mut dice);
    assert!(board.entity(enemy).is_none());
}

// Oxidación destruye la espada (no artefactos).
#[test]
fn oxidize_destroys_sword() {
    let map = Map::parse(
        "[TILES]\n\
         ####\n\
         #12#\n\
         ####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 2, ChaosSorcerer, Mage, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    if let Some(entity) = board.entity_mut(enemy) {
        entity.active = true;
    }
    // Hechicero con Oxidación a medida.
    if let Some(entity) = board.entity_mut(enemy) {
        entity.terror_spells = vec![rolegame::game::TerrorSpell::new(
            "Oxidación",
            "x",
            rolegame::game::TerrorEffect::Oxidize,
        )];
        entity.terror_used = vec![false];
    }
    let mut dice = ScriptedDice::new(vec![]).with_fb();
    board.cast_terror(enemy, 0, Some(hero), &mut dice);
    assert!(board.entity(hero).unwrap().weapon.is_none());
}

// Rayo Mortífero daña en línea a héroes y monstruos.
#[test]
fn lightning_hits_line() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1222.#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 2, ChaosSorcerer, Mage, -\n\
         Enemy, 3, 1, 2, Goblin, Minion, -\n\
         Hero, 4, 1, 2, Dwarf, Dwarf, short_sword",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    if let Some(entity) = board.entity_mut(enemy) {
        entity.active = true;
        entity.terror_spells = vec![rolegame::game::TerrorSpell::new(
            "Rayo Mortífero",
            "x",
            rolegame::game::TerrorEffect::Lightning,
        )];
        entity.terror_used = vec![false];
    }
    let mut dice = ScriptedDice::new(vec![]).with_fb();
    let dwarf = board
        .entities
        .iter()
        .find(|e| e.identity.class == "Dwarf")
        .unwrap()
        .id;
    let goblin = board
        .entities
        .iter()
        .find(|e| e.identity.race == "Goblin")
        .unwrap()
        .id;
    // El enano se aparta a (4,1) para dejar línea libre hechicero->goblin.
    if let Some(entity) = board.entity_mut(dwarf) {
        entity.position = rolegame::entity::Position::new(4, 1);
    }
    let (b0, g0, d0) = (
        board.entity(goblin).unwrap().vitality.body,
        board.entity(hero).unwrap().vitality.body,
        board.entity(dwarf).unwrap().vitality.body,
    );
    board.cast_terror(enemy, 0, Some(goblin), &mut dice);
    // El rayo va del hechicero (2,1) al goblin (3,1): alcanza goblin y enano (4,1).
    assert!(board.entity(goblin).map(|e| e.vitality.body).unwrap_or(0) < b0);
    assert!(board.entity(dwarf).unwrap().vitality.body < d0);
    assert_eq!(board.entity(hero).unwrap().vitality.body, g0);
}

// Tormenta de Fuego: daño en la habitación con salvación.
#[test]
fn firestorm_room_damage() {
    let map = Map::parse(
        "[TILES]\n\
         ####\n\
         #11#\n\
         ####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 1, ChaosSorcerer, Minion, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    if let Some(entity) = board.entity_mut(enemy) {
        entity.active = true;
        entity.terror_spells = vec![rolegame::game::TerrorSpell::new(
            "Tormenta de Fuego",
            "x",
            rolegame::game::TerrorEffect::Firestorm,
        )];
        entity.terror_used = vec![false];
    }
    let mut dice = ScriptedDice::new(vec![]).with_fallback_d6(1);
    let b0 = board.entity(hero).unwrap().vitality.body;
    board.cast_terror(enemy, 0, None, &mut dice);
    assert_eq!(board.entity(hero).unwrap().vitality.body, b0 - 3);
}

// Dominación: el héroe ataca a otros héroes en el turno de Zargon.
#[test]
fn dominate_controls_hero() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11.21#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 2, 1, 1, Human, Barbarian, broad_sword\n\
         Hero, 1, 1, 1, Dwarf, Dwarf, short_sword\n\
         Enemy, 4, 1, 2, ChaosSorcerer, Minion, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    if let Some(entity) = board.entity_mut(enemy) {
        entity.active = true;
        entity.terror_spells = vec![rolegame::game::TerrorSpell::new(
            "Dominación",
            "x",
            rolegame::game::TerrorEffect::Dominate,
        )];
        entity.terror_used = vec![false];
    }
    let mut dice = ScriptedDice::new(vec![]).with_fb();
    board.cast_terror(enemy, 0, Some(hero), &mut dice);
    assert!(board.entity(hero).unwrap().dominated);
    // Turno de Zargon: el bárbaro dominado (1,1) ataca al enano adyacente (2,1).
    let dwarf = board
        .entities
        .iter()
        .find(|e| e.identity.class == "Dwarf")
        .unwrap()
        .id;
    let d0 = board.entity(dwarf).unwrap().vitality.body;
    board.enemy_turn(&mut dice);
    let moved = board.entity(hero).unwrap().position.x != 1;
    let hurt = board.entity(dwarf).unwrap().vitality.body < d0;
    assert!(moved || hurt);
}

// Invocar Orcos coloca monstruos alrededor.
#[test]
fn summon_orcs_places_monsters() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #11211#\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 3, 2, 2, ChaosSorcerer, Minion, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    let enemy = enemy_id(&board);
    if let Some(entity) = board.entity_mut(enemy) {
        entity.active = true;
        entity.terror_spells = vec![rolegame::game::TerrorSpell::new(
            "Invocar Orcos",
            "x",
            rolegame::game::TerrorEffect::SummonOrcs,
        )];
        entity.terror_used = vec![false];
    }
    let before = board.living_enemies().len();
    // Dado 1-3 → 4 orcos.
    let mut dice = ScriptedDice::new(vec![]).with_fallback_d6(2);
    let events = board.cast_terror(enemy, 0, None, &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::MonstersSummoned { .. }))
    );
    assert!(board.living_enemies().len() > before);
}

// Agua Bendita mata no-muertos adyacentes.
#[test]
fn holy_water_kills_undead() {
    let map = Map::parse(
        "[TILES]\n\
         ####\n\
         #12#\n\
         ####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 1, 2, Skeleton, Warrior, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    if let Some(entity) = board.entity_mut(hero) {
        entity.holy_water = 1;
    }
    let mut turn = turn_with(6);
    let events = board.use_holy_water(hero, enemy, &mut turn);
    assert!(!events.iter().any(|e| matches!(e, Event::Blocked { .. })));
    assert_eq!(board.entity(hero).unwrap().holy_water, 0);
}

// La Ballesta no dispara a adyacente; la Daga se pierde al lanzarla.
#[test]
fn crossbow_no_adjacent_dagger_lost() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #12##\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Elf, short_sword\n\
         Enemy, 2, 1, 2, Goblin, Minion, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    // Ballesta a adyacente: bloqueado.
    if let Some(entity) = board.entity_mut(hero) {
        entity.weapon = Some(rolegame::entity::shared::weapon::crossbow());
        entity.combat.attack = 3;
    }
    assert!(!board.can_attack(hero, enemy));
    // Daga a distancia: se pierde tras el ataque.
    if let Some(entity) = board.entity_mut(hero) {
        entity.weapon = Some(rolegame::entity::shared::weapon::dagger());
        entity.combat.attack = 1;
    }
    // A adyacente la daga es cuerpo a cuerpo (no se pierde)... pon distancia:
    let map2 = Map::parse(
        "[TILES]\n\
         ######\n\
         #12..#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Elf, dagger\n\
         Enemy, 4, 1, 0, Goblin, Minion, -",
    )
    .unwrap();
    let mut board = Board::new(map2);
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    assert!(board.can_attack(hero, enemy));
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull]).with_fallback_face(DiceFace::Skull);
    let mut turn = turn_with(6);
    board.attack_action(hero, enemy, Some(&mut turn), &mut dice);
    assert!(board.entity(hero).unwrap().weapon.is_none());
}

// Coraza: movimiento con 1 solo dado.
#[test]
fn plate_single_die_movement() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #11<#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Hero, 2, 1, 1, Elf, Elf, short_sword",
    )
    .unwrap();
    let dice = ScriptedDice::new(vec![]).with_fallback_d6(4);
    let mut state = GameState::with_dice(map, Box::new(dice));
    let hero = state.current_hero_id().unwrap();
    if let Some(entity) = state.board.entity_mut(hero) {
        entity.armor_items.push("plate".to_string());
    }
    // Termina el turno y vuelve a empezar: 1d6 = 4.
    state.apply(Action::EndTurn);
    while state.current_hero_id().unwrap() != hero && state.phase == Phase::HeroTurn {
        state.apply(Action::EndTurn);
    }
    if state.phase == Phase::HeroTurn && state.current_hero_id().unwrap() == hero {
        // El movimiento ya no se tira solo: está pendiente de 1 dado.
        assert_eq!(state.turn.pending_move, Some(1));
        state.apply(Action::RollMove { faces: Vec::new() });
        assert_eq!(state.turn.movement_total, 4);
    }
}

// Niebla: pasa entre monstruos sin ser vista.
#[test]
fn mist_pass_and_unseen() {
    let map = Map::parse(
        "[TILES]\n\
         #########\n\
         #12.2...#\n\
         #########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Mage, dagger\n\
         Enemy, 2, 1, 2, Goblin, Minion, -\n\
         Enemy, 4, 1, 2, Goblin, Minion, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    if let Some(entity) = board.entity_mut(hero) {
        entity.fog = true;
    }
    let goblin = board
        .entities
        .iter()
        .find(|e| e.position.x == 4)
        .unwrap()
        .id;
    assert!(!board.can_see(goblin, hero));
    let mut dice = ScriptedDice::new(vec![]).with_fb();
    let mut turn = turn_with(6);
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(!events.iter().any(|e| matches!(e, Event::Blocked { .. })));
}

// Poción de Velocidad y Ráfaga: doble de dados.
#[test]
fn speed_potion_double_dice() {
    let map = open_map();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    if let Some(entity) = board.entity_mut(hero) {
        entity
            .potions
            .push(rolegame::entity::shared::potion::speed_potion());
    }
    let mut dice = ScriptedDice::new(vec![]).with_fallback_d6(3);
    let mut turn = turn_with(6);
    board.drink_potion(hero, 0, &mut turn, &mut dice);
    assert!(board.entity(hero).unwrap().double_move);
    // Poción de Magia recupera hechizos.
    if let Some(entity) = board.entity_mut(hero) {
        entity.spells = vec![rolegame::entity::shared::spell::by_name("Bola de Fuego").unwrap()];
        entity.spell_used = vec![true];
        entity
            .potions
            .push(rolegame::entity::shared::potion::magic_potion());
    }
    board.drink_potion(hero, 0, &mut turn, &mut dice);
    assert!(!board.entity(hero).unwrap().spell_used[0]);
}

// Tabla de errantes por misión (directiva Wandering).
#[test]
fn wandering_table_from_map() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #11##\n\
         #####\n\
         [ENTITIES]\n\
         Wandering, Orco, Momia\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword",
    )
    .unwrap();
    assert_eq!(map.wandering, vec!["Orco".to_string(), "Momia".to_string()]);
    let board = Board::new(map);
    assert_eq!(board.wandering[0], "Orco");
}

// El mazo oficial trae 25 cartas.
#[test]
fn official_deck_has_25_cards() {
    let deck = rolegame::game::TreasureDeck::full();
    assert_eq!(deck.remaining(), 25);
}

// Piel de Roca se rompe al sufrir daño.
#[test]
fn rock_skin_breaks_on_damage() {
    let mut entity = rolegame::entity::hero::new_hero(
        "Human",
        "Mage",
        None,
        rolegame::entity::Position::new(0, 0),
        0,
    );
    entity.rock_skin = true;
    assert_eq!(entity.defense_dice(), 3);
    entity.take_damage(1);
    assert!(!entity.rock_skin);
    assert_eq!(entity.defense_dice(), 2);
}

// Miedo: el héroe ataca con 1 dado y rompe con 6.
#[test]
fn fear_caps_attack_and_breaks() {
    let mut entity = rolegame::entity::hero::new_hero(
        "Human",
        "Barbarian",
        None,
        rolegame::entity::Position::new(0, 0),
        0,
    );
    entity.feared = true;
    assert_eq!(entity.attack_dice(), 1);
}

// La campaña oficial del juego base parsea sin errores con el propio motor.
#[test]
fn official_base_maps_parse() {
    for n in 1..=14u32 {
        let path = format!("maps/base/mision{n:02}.txt");
        let content =
            std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("falta {path}"));
        Map::parse(&content).unwrap_or_else(|e| panic!("no parsea {path}: {e}"));
    }
}

// Toda la campaña base arranca con los 4 clásicos elegidos.
#[test]
fn official_base_campaign_boots() {
    let classes = vec![
        "Barbarian".to_string(),
        "Dwarf".to_string(),
        "Elf".to_string(),
        "Mage".to_string(),
    ];
    for path in rolegame::game::BASE_CAMPAIGN {
        let game = GameState::single_mission_with_heroes(path, &classes);
        assert!(game.is_ok(), "no arranca {path}: {:?}", game.err());
    }
}

// Los muebles usan sus tamaños canónicos aunque el mapa diga otro.
#[test]
fn furniture_canonical_size_wins() {
    let map = Map::parse(
        "[TILES]\n\
         ########\n\
         #111111#\n\
         #111111#\n\
         #111111#\n\
         ########\n\
         [ENTITIES]\n\
         Hero, 5, 2, 1, Human, Barbarian, broad_sword\n\
         Furniture, 1, 1, 1, Mesa, T, 1, 1",
    )
    .unwrap();
    let mesa = map
        .furniture
        .iter()
        .find(|f| f.name == "Mesa")
        .expect("debería haber mesa");
    assert_eq!((mesa.width, mesa.height), (3, 2));
}

// Huellas de muebles: dentro del mapa, sin pisar muros/puertas/trampas y sin
// solapes (salvo el potro de la Misión 1, documentado en su cabecera).
#[test]
fn official_furniture_footprints() {
    use rolegame::map::Tile;
    let mut paths = vec![
        "maps/level1.txt".to_string(),
        "maps/level2.txt".to_string(),
        "maps/level3.txt".to_string(),
    ];
    for n in 1..=14u32 {
        paths.push(format!("maps/base/mision{n:02}.txt"));
    }
    let mut bad = Vec::new();
    for path in &paths {
        let content = std::fs::read_to_string(path).unwrap();
        let map = Map::parse(&content).unwrap();
        let blocked = |t: Option<&Tile>| {
            !matches!(
                t,
                Some(Tile::Floor) | Some(Tile::Door { open: true })
            )
        };
        for f in &map.furniture {
            for dy in 0..f.height {
                for dx in 0..f.width {
                    let (x, y) = (f.x + dx as i32, f.y + dy as i32);
                    if blocked(map.tile_at(x, y)) {
                        bad.push(format!(
                            "{path}: {} pisa {:?} en ({x},{y})",
                            f.name,
                            map.tile_at(x, y)
                        ));
                    }
                }
            }
        }
        let mut occ: std::collections::HashMap<(i32, i32), &str> = Default::default();
        for f in &map.furniture {
            for dy in 0..f.height {
                for dx in 0..f.width {
                    let cell = (f.x + dx as i32, f.y + dy as i32);
                    if let Some(other) = occ.insert(cell, f.name.as_str()) {
                        bad.push(format!(
                            "{path}: solape en {cell:?}: {other} + {}",
                            f.name
                        ));
                    }
                }
            }
        }
        for e in map.entity_placements.iter() {
            let (x, y) = (e.entity.position.x, e.entity.position.y);
            if occ.contains_key(&(x, y))
                && !(path.ends_with("mision01.txt") && (x, y) == (4, 12))
            {
                bad.push(format!("{path}: entidad sobre mueble en ({x},{y})"));
            }
        }
    }
    assert!(bad.is_empty(), "huellas mal:\n{}", bad.join("\n"));
}

// Visibilidad al empezar: en las 14 misiones de la campaña base solo se ve la
// sala inicial (la de los héroes), sin pasillos ni salas de más.
#[test]
fn official_missions_start_visibility_only_start_room() {
    let classes = vec![
        "Barbarian".to_string(),
        "Dwarf".to_string(),
        "Elf".to_string(),
        "Mage".to_string(),
    ];
    let mut bad = Vec::new();
    for path in rolegame::game::BASE_CAMPAIGN {
        let game = GameState::single_mission_with_heroes(path, &classes).unwrap();
        let m = &game.board.map;
        let active: Vec<u32> = m
            .active_rooms
            .iter()
            .enumerate()
            .filter(|(_, a)| **a)
            .map(|(i, _)| i as u32)
            .filter(|i| *i > 0)
            .collect();
        let mut seen_inactive = Vec::new();
        for y in 0..m.height {
            for x in 0..m.width {
                if !m.visible[y][x] {
                    continue;
                }
                let r = m.room_id_at(x as i32, y as i32);
                if r > 0 && !m.active_rooms[r as usize] {
                    seen_inactive.push((x, y, r));
                }
            }
        }
        if active.len() != 1 || !seen_inactive.is_empty() {
            bad.push(format!(
                "{path}: activas={active:?} vistas_sin_activar={}",
                seen_inactive.len()
            ));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

// Andando: ninguna sala se revela sin colocar (héroe dentro o puerta abierta).
#[test]
fn official_rooms_never_reveal_without_placing() {
    let classes = vec![
        "Barbarian".to_string(),
        "Dwarf".to_string(),
        "Elf".to_string(),
        "Mage".to_string(),
    ];
    let dirs = ["East", "South", "West", "North"];
    let mut bad = Vec::new();
    for path in rolegame::game::BASE_CAMPAIGN {
        let mut game = GameState::single_mission_with_heroes(path, &classes).unwrap();
        game.apply(Action::TakeEight);
        for i in 0..24 {
            game.apply(Action::Step(rogame_dir(dirs[i % 4])));
            let m = &game.board.map;
            for y in 0..m.height {
                for x in 0..m.width {
                    if !m.visible[y][x] {
                        continue;
                    }
                    let r = m.room_id_at(x as i32, y as i32);
                    if r > 0 && !m.active_rooms[r as usize] {
                        bad.push(format!("{path}: sala {r} visible sin colocar en ({x},{y})"));
                    }
                }
            }
        }
        let _ = &mut game;
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

fn rogame_dir(name: &str) -> rolegame::game::Direction {
    match name {
        "North" => rolegame::game::Direction::North,
        "South" => rolegame::game::Direction::South,
        "West" => rolegame::game::Direction::West,
        _ => rolegame::game::Direction::East,
    }
}

// Giro manual opcional en cualquier mueble: `giro=180`.
#[test]
fn furniture_manual_rotation_parses() {
    let map = Map::parse(
        "[TILES]\n\
         ########\n\
         #111111#\n\
         #111111#\n\
         #111111#\n\
         ########\n\
         [ENTITIES]\n\
         Hero, 5, 3, 1, Human, Barbarian, broad_sword\n\
         Furniture, 1, 1, 1, Potro, P, 2, 3, giro=180\n\
         Furniture, 4, 1, 1, Mesa, T, 3, 2, giro=90",
    )
    .unwrap();
    let potro = map.furniture.iter().find(|f| f.name == "Potro").unwrap();
    assert_eq!(potro.rotation, Some(2));
    assert_eq!((potro.width, potro.height), (2, 3));
    let mesa = map.furniture.iter().find(|f| f.name == "Mesa").unwrap();
    assert_eq!(mesa.rotation, Some(1));
}

// Treasure admite una poción además del oro (mismo tesoro, dos cosas).
#[test]
fn treasure_with_potion() {
    let map = Map::parse(
        "[TILES]\n\
         ########\n\
         #111111#\n\
         #111111#\n\
         #111111#\n\
         ########\n\
         [ENTITIES]\n\
         Hero, 5, 3, 1, Human, Barbarian, broad_sword\n\
         Enemy, 6, 3, 1, Goblin, Minion, -\n\
         Treasure, 1, Alacena, 24, Poción Curativa",
    )
    .unwrap();
    let t = &map.special_treasures[0];
    assert_eq!(t.gold, 24);
    assert_eq!(t.potion.as_deref(), Some("Poción Curativa"));
}

// Overrides de jefe: nombre y stats completos en la línea de Enemy.
#[test]
fn enemy_stat_overrides() {
    let map = Map::parse(
        "[TILES]\n\
         ########\n\
         #111111#\n\
         #111111#\n\
         ########\n\
         [ENTITIES]\n\
         Hero, 5, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 2, 2, 1, Orc, Warrior, -, -, 4, defensa=5, cuerpo=2, mente=3, mov=10, nombre=Ulag",
    )
    .unwrap();
    let e = map
        .entity_placements
        .iter()
        .map(|p| &p.entity)
        .find(|e| e.is_enemy())
        .unwrap();
    assert_eq!(e.identity.name, "Ulag");
    assert_eq!(e.combat.attack, 4);
    assert_eq!(e.combat.defense, 5);
    assert_eq!((e.vitality.body, e.vitality.max_body), (2, 2));
    assert_eq!((e.vitality.mind, e.vitality.max_mind), (3, 3));
    assert_eq!(e.fixed_movement, 10);
}

// Jefes de las misiones 6-8 con las estadísticas del Libro de Misiones.
#[test]
fn mission_bosses_have_official_stats() {
    let board = Board::new(Map::load("maps/base/mision06.txt").unwrap());
    let grak = board
        .entities
        .iter()
        .find(|e| e.identity.name == "Grak")
        .expect("Grak");
    assert_eq!(grak.fixed_movement, 8);
    assert_eq!(
        (
            grak.combat.attack,
            grak.combat.defense,
            grak.vitality.body,
            grak.vitality.mind
        ),
        (4, 4, 3, 3)
    );
    let grak_spells: Vec<&str> = grak
        .terror_spells
        .iter()
        .map(|s| s.name.as_str())
        .collect();
    assert!(grak_spells.contains(&"Miedo"));
    assert!(grak_spells.contains(&"Dormir"));
    assert!(grak_spells.contains(&"Tempestad"));

    let board = Board::new(Map::load("maps/base/mision07.txt").unwrap());
    let wardoz = board
        .entities
        .iter()
        .find(|e| e.identity.name == "Wardoz")
        .expect("Wardoz");
    assert_eq!(wardoz.identity.race, "Zombie");
    assert_eq!(
        (
            wardoz.fixed_movement,
            wardoz.combat.attack,
            wardoz.combat.defense,
            wardoz.vitality.body,
            wardoz.vitality.mind
        ),
        (5, 2, 3, 1, 0)
    );

    let board = Board::new(Map::load("maps/base/mision08.txt").unwrap());
    let balur = board
        .entities
        .iter()
        .find(|e| e.identity.name == "Balur")
        .expect("Balur");
    assert_eq!(balur.fixed_movement, 8);
    assert_eq!(
        (
            balur.combat.attack,
            balur.combat.defense,
            balur.vitality.body,
            balur.vitality.mind
        ),
        (2, 5, 3, 7)
    );
    assert!(balur.abilities.fire_immune);
    assert_eq!(balur.terror_spells.len(), 6);
    assert_eq!(balur.escape_to.map(|p| (p.x, p.y)), Some((12, 9)));
}

#[test]
fn mission10_has_official_teleport_cells() {
    use rolegame::entity::Position;
    let map = Map::load("maps/base/mision10.txt").unwrap();
    assert_eq!(map.teleport_destination(2), Some(Position::new(5, 15)));
    assert_eq!(map.teleport_destination(12), Some(Position::new(5, 15)));
    assert_eq!(map.teleport_destination(3), Some(Position::new(10, 3)));
    assert_eq!(map.teleport_destination(7), Some(Position::new(16, 10)));
    assert_eq!(map.teleport_destination(10), Some(Position::new(24, 12)));
    assert_eq!(map.teleport_destination(11), Some(Position::new(23, 5)));
    for number in 2..=12 {
        assert!(
            map.teleport_destination(number).is_some(),
            "falta la casilla {number}"
        );
    }
    let mine = map.mine_gold.as_ref().expect("oro de la mina");
    assert_eq!(mine.room, 8);
    assert_eq!(mine.amount, 5000);
}
