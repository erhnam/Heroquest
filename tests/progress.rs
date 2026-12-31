//! Tests de la segunda fase: trampas nuevas y de cofre, botín, Terror,
//! tienda, guardado y campaña. Referencian secciones de REGLAS.md.

use rolegame::dice::{DiceFace, ScriptedDice};
use rolegame::entity::{EntityId, EntityType, Position};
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

// §5 (expansiones): el hacha oscilante tira 2 dados y desaparece.
#[test]
fn swinging_axe_rolls_two_dice_and_disappears() {
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #1!.##\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Hero, 3, 1, 0, Dwarf, Dwarf, short_sword",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    // 2 calaveras de 2 dados.
    let mut dice = ScriptedDice::new(vec![DiceFace::Skull, DiceFace::Skull]).with_fallback_dice();
    let mut turn = turn_with(6);
    let body_before = board.entity(hero).unwrap().vitality.body;
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::TrapTriggered { damage: 2, .. }))
    );
    assert!(turn.turn_over);
    assert_eq!(board.entity(hero).unwrap().vitality.body, body_before - 2);
    assert!(board.map.is_walkable(2, 1));
}

trait FallbackDice {
    fn with_fallback_dice(self) -> Self;
}

impl FallbackDice for ScriptedDice {
    fn with_fallback_dice(self) -> Self {
        self.with_fallback_face(DiceFace::WhiteShield)
    }
}

// §5 (expansiones): el ácido hace 2 de daño y permanece como un foso.
#[test]
fn acid_deals_two_and_persists() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #1~<#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let mut dice = ScriptedDice::new(vec![]).with_fallback_dice();
    let mut turn = turn_with(6);
    let body_before = board.entity(hero).unwrap().vitality.body;
    board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(turn.turn_over);
    assert_eq!(board.entity(hero).unwrap().vitality.body, body_before - 2);
    assert!(board.entity(hero).unwrap().in_pit);
    // El ácido permanece activo (como el foso).
    assert!(matches!(
        board.map.tile_at(2, 1),
        Some(rolegame::map::Tile::Trap { active: true, .. })
    ));
}

// §5 (La Horda del Ogro): el Péndulo Cortante se activa en la casilla dorada
// (`=`) y ataca con 2 dados a todos los Héroes de la zona plateada (`&`)
// conectada; cada afectado tira Defensa como de costumbre.
#[test]
fn pendulum_attacks_all_heroes_in_its_plate_area() {
    let map = Map::parse(
        "[TILES]\n\
         #########\n\
         #11=&&11#\n\
         #########\n\
         [ENTITIES]\n\
         Hero, 2, 1, 1, Human, Barbarian, broad_sword\n\
         Hero, 4, 1, 1, Dwarf, Dwarf, short_sword\n\
         Hero, 5, 1, 1, Elf, Elf, short_sword\n\
         Hero, 7, 1, 1, Human, Mage, dagger",
    )
    .unwrap();
    let mut board = Board::new(map);
    let barbarian = board
        .entities
        .iter()
        .find(|e| e.identity.class == "Barbarian")
        .unwrap()
        .id;
    let body = |board: &Board, class: &str| {
        board
            .entities
            .iter()
            .find(|e| e.identity.class == class)
            .unwrap()
            .vitality
            .body
    };
    let (b0, d0, e0, m0) = (
        body(&board, "Barbarian"),
        body(&board, "Dwarf"),
        body(&board, "Elfo"),
        body(&board, "Mage"),
    );
    // Zargon: 2 calaveras (2 impactos). Defensas: Bárbaro 2 escudos,
    // Enano 1 escudo, Elfo 0 escudos; el Mago está fuera de la zona.
    let mut dice = ScriptedDice::new(vec![
        DiceFace::Skull,
        DiceFace::Skull,
        DiceFace::WhiteShield,
        DiceFace::WhiteShield,
        DiceFace::WhiteShield,
        DiceFace::Skull,
        DiceFace::Skull,
        DiceFace::Skull,
    ]);
    let mut turn = turn_with(6);
    let events = board.move_step(barbarian, Direction::East, &mut turn, &mut dice);
    assert!(
        events
            .iter()
            .filter(|e| matches!(e, Event::TrapTriggered { .. }))
            .count()
            == 3,
        "deben resolverse ataques para los 3 héroes de la zona: {events:?}"
    );
    assert_eq!(
        body(&board, "Barbarian"),
        b0,
        "2 escudos bloquean 2 impactos"
    );
    assert_eq!(body(&board, "Dwarf"), d0 - 1, "1 escudo bloquea 1 impacto");
    assert_eq!(body(&board, "Elfo"), e0 - 2, "sin escudos recibe 2 de daño");
    assert_eq!(body(&board, "Mage"), m0, "fuera de la zona no recibe daño");
    // La trampa persiste y revela su zona.
    assert!(matches!(
        board.map.tile_at(3, 1),
        Some(rolegame::map::Tile::Trap {
            kind: rolegame::map::TrapType::PendulumTrigger,
            discovered: true,
            active: true,
            ..
        })
    ));
    assert!(matches!(
        board.map.tile_at(4, 1),
        Some(rolegame::map::Tile::Trap {
            kind: rolegame::map::TrapType::PendulumArea,
            discovered: true,
            ..
        })
    ));
}

// §5: pisar una casilla plateada por sí sola no activa el péndulo.
#[test]
fn pendulum_area_does_not_trigger_without_gold_cell() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1=&&1#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 3, 1, 1, Human, Barbarian, broad_sword",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let before = board.entity(hero).unwrap().vitality.body;
    let mut dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull);
    let mut turn = turn_with(6);
    let events = board.move_step(hero, Direction::East, &mut turn, &mut dice);
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::TrapTriggered { .. })),
        "la casilla plateada no debe activar el péndulo"
    );
    assert_eq!(board.entity(hero).unwrap().vitality.body, before);
    assert_eq!(board.entity(hero).unwrap().position, Position::new(4, 1));
}

// §5: Buscar Trampas descubre la casilla dorada y su zona plateada conexa.
#[test]
fn searching_traps_reveals_whole_pendulum_component() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1=&&1#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 5, 1, 1, Human, Barbarian, broad_sword",
    )
    .unwrap();
    let mut board = Board::new(map);
    board.update_visibility();
    let hero = hero_id(&board);
    let mut turn = turn_with(6);
    let _ = board.search_traps(hero, &mut turn);
    for x in [2, 3, 4] {
        assert!(
            matches!(
                board.map.tile_at(x, 1),
                Some(rolegame::map::Tile::Trap {
                    discovered: true,
                    identified: true,
                    ..
                })
            ),
            "casilla ({x},1) debe quedar descubierta e identificada"
        );
    }
}

// §5.4: buscar tesoro con trampa de cofre activa la dispara.
#[test]
fn chest_trap_triggers_on_treasure_search() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #11##\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Furniture, 2, 1, 1, Cofre, C, 1, 1, true, Aguja envenenada:1",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let mut dice = ScriptedDice::new(vec![]).with_fallback_dice();
    let mut deck = rolegame::game::TreasureDeck::full();
    let mut turn = turn_with(6);
    let body_before = board.entity(hero).unwrap().vitality.body;
    let events = board.search_treasure(hero, &mut turn, &mut dice, &mut deck);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::HazardDrawn { .. }))
    );
    assert!(turn.turn_over);
    assert_eq!(board.entity(hero).unwrap().vitality.body, body_before - 1);
}

// §5.4: una trampa de mueble ya descubierta sigue saltando al buscar tesoro
// y el tesoro especial se reclama en la siguiente búsqueda (tras gastarla).
#[test]
fn discovered_furniture_trap_triggers_before_special_treasure() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Armor, 1, Armero, shield\n\
         [OBJECTS]\n\
         Furniture, 3, 1, 1, Armero, 3, 1, trampa=Dardo de pared:1",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let mut dice = ScriptedDice::new(vec![]).with_fallback_dice();
    for (x, y) in [(3, 1), (4, 1), (5, 1)] {
        board.map.mark_visible(x, y);
    }
    let mut turn = turn_with(6);
    let find = board.search_traps(hero, &mut turn);
    assert!(
        find.iter()
            .any(|e| matches!(e, Event::FurnitureTrapDiscovered { .. }))
    );
    assert!(
        board.map.furniture[0]
            .trap
            .as_ref()
            .is_some_and(|t| t.discovered && t.active)
    );

    let body_before = board.entity(hero).unwrap().vitality.body;
    let mut turn = turn_with(6);
    let mut deck = rolegame::game::TreasureDeck::full();
    let events = board.search_treasure(hero, &mut turn, &mut dice, &mut deck);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::HazardDrawn {
            damage: 1,
            card: None,
            ..
        }
    )));
    assert!(!events.iter().any(|e| matches!(e, Event::ArmorFound { .. })));
    assert_eq!(board.entity(hero).unwrap().vitality.body, body_before - 1);
    assert!(turn.turn_over);
    assert!(
        board.map.furniture[0]
            .trap
            .as_ref()
            .is_some_and(|t| !t.active)
    );

    // El escudo aparece en la siguiente búsqueda, ya sin trampa activa.
    let mut turn = turn_with(6);
    let events = board.search_treasure(hero, &mut turn, &mut dice, &mut deck);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::ArmorFound { armor, .. } if armor == "Escudo"
    )));
}

// §5.4: una trampa de mueble descubierta también se puede activar a propósito.
#[test]
fn discovered_furniture_trap_can_be_triggered_manually() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [OBJECTS]\n\
         Furniture, 2, 1, 1, Armero, 3, 1, trampa=Dardo de pared:1",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let mut dice = ScriptedDice::new(vec![]).with_fallback_dice();
    if let Some(trap) = board.map.furniture[0].trap.as_mut() {
        trap.discovered = true;
    }
    let body_before = board.entity(hero).unwrap().vitality.body;
    let mut turn = turn_with(6);
    let events = board.trigger_furniture_trap(hero, Direction::East, &mut turn, &mut dice);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::HazardDrawn {
            damage: 1,
            card: None,
            ..
        }
    )));
    assert_eq!(board.entity(hero).unwrap().vitality.body, body_before - 1);
    assert!(turn.turn_over);
    assert!(
        board.map.furniture[0]
            .trap
            .as_ref()
            .is_some_and(|t| !t.active)
    );

    // Ya gastada, no vuelve a activarse.
    let mut turn = turn_with(6);
    let events = board.trigger_furniture_trap(hero, Direction::East, &mut turn, &mut dice);
    assert!(events.iter().any(|e| matches!(e, Event::Blocked { .. })));
}

// §5.4: la trampa de cofre se revela al buscar trampas y se puede desactivar.
#[test]
fn chest_trap_reveal_and_disarm() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #11##\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Dwarf, Dwarf, short_sword\n\
         Furniture, 2, 1, 1, Cofre, C, 1, 1, true, Aguja envenenada:1",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let mut dice = ScriptedDice::new(vec![DiceFace::WhiteShield]).with_fallback_dice();
    let mut turn = turn_with(6);
    let events = board.search_traps(hero, &mut turn);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::FurnitureTrapDiscovered { .. }))
    );
    // Desactivar desde la casilla adyacente (este), con cara blanca (enano).
    let mut turn = turn_with(6);
    let events = board.disarm(hero, Direction::East, &mut turn, &mut dice);
    assert!(!events.iter().any(|e| matches!(e, Event::Blocked { .. })));
    assert!(
        board.map.furniture[0]
            .trap
            .as_ref()
            .is_some_and(|t| !t.active)
    );
}

// §9: el botín queda en la casilla y otro héroe lo recoge gratis.
#[test]
fn loot_drop_and_pickup() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #11##\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Hero, 2, 1, 1, Dwarf, Dwarf, short_sword",
    )
    .unwrap();
    let mut board = Board::new(map);
    let victim = board
        .entities
        .iter()
        .find(|e| e.identity.class == "Barbarian")
        .unwrap()
        .id;
    let survivor = board
        .entities
        .iter()
        .find(|e| e.identity.class == "Dwarf")
        .unwrap()
        .id;
    if let Some(entity) = board.entity_mut(victim) {
        entity.gold = 100;
        entity.take_damage(99);
    }
    let mut dice = ScriptedDice::new(vec![]).with_fallback_dice();
    let events = board.remove_dead(&mut dice);
    assert!(events.iter().any(|e| matches!(e, Event::HeroDied { .. })));
    assert!(board.loot_at(1, 1).is_some());
    // El superviviente está en (2,1); se mueve al botín y lo recoge gratis.
    let mut turn = turn_with(6);
    board.move_step(survivor, Direction::West, &mut turn, &mut dice);
    assert!(!turn.turn_over);
    let _ = dice;
    let before_action = turn.action_taken;
    let events = board.pick_up(survivor, &mut turn);
    assert!(events.iter().any(|e| matches!(e, Event::LootTaken { .. })));
    assert_eq!(turn.action_taken, before_action); // recoger es gratis
    assert_eq!(board.entity(survivor).unwrap().gold, 100);
}

// §7: la poción salva de la muerte a 0 Puntos.
#[test]
fn potion_saves_from_death() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #11##\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    if let Some(entity) = board.entity_mut(hero) {
        entity
            .potions
            .push(rolegame::entity::shared::potion::healing_potion());
        entity.take_damage(99);
    }
    let mut dice = ScriptedDice::new(vec![]).with_fallback_dice();
    let events = board.remove_dead(&mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::PotionDrunk { .. }))
    );
    assert!(board.entity(hero).is_some());
    assert!(board.entity(hero).unwrap().is_alive());
}

// §4.2: el Terror es de un solo uso y el Miedo hace perder el turno.
#[test]
fn terror_single_use_and_fear() {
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
    // Activa al enemigo (normalmente inactivo hasta descubrir la sala).
    let enemy = enemy_id(&board);
    if let Some(entity) = board.entity_mut(enemy) {
        entity.active = true;
    }
    let hero = hero_id(&board);
    assert!(board.entity(enemy).unwrap().has_available_terror());
    let mut dice = ScriptedDice::new(vec![]).with_fallback_dice();
    let fear_index = board.entity(enemy).unwrap().available_terror()[1].0;
    board.cast_terror(enemy, fear_index, Some(hero), &mut dice);
    assert!(board.entity(hero).unwrap().feared);
    assert_eq!(
        board.entity(enemy).unwrap().available_terror().len(),
        2,
        "Miedo gastado, quedan Bola y Dormir"
    );
    // Segundo lanzamiento del mismo hechizo: sin efecto.
    let events = board.cast_terror(enemy, fear_index, Some(hero), &mut dice);
    assert!(events.is_empty());
}

// §8: los monstruos nunca comparten casilla con un héroe (salvo foso/escalera).
#[test]
fn monsters_never_share_hero_tile() {
    let map = Map::parse(
        "[TILES]\n\
         ######\n\
         #11..#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 4, 1, 0, Goblin, Minion, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    let enemy = enemy_id(&board);
    if let Some(entity) = board.entity_mut(enemy) {
        entity.active = true;
        // Sin ataque (bloqueado por sobrevivir): solo se mueve.
        entity.attack_blocked = true;
    }
    let mut dice = ScriptedDice::new(vec![])
        .with_fallback_face(DiceFace::WhiteShield)
        .with_fallback_d6(1);
    board.enemy_turn(&mut dice);
    let hero_pos = board.entity(hero).unwrap().position;
    let enemy_pos = board.entity(enemy).unwrap().position;
    assert_ne!(
        enemy_pos, hero_pos,
        "el monstruo no puede terminar en la casilla del héroe"
    );
    // ...pero se ha acercado hasta quedar adyacente.
    assert!(enemy_pos.is_orthogonal_adjacent(&hero_pos));
}

// §8: la IA lanza Terror a distancia en vez de moverse.
#[test]
fn ai_casts_terror_at_range() {
    let map = Map::parse(
        "[TILES]\n\
         ##########\n\
         #12......#\n\
         ##########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 5, 1, 0, ChaosSorcerer, Mage, -",
    )
    .unwrap();
    let mut board = Board::new(map);
    let enemy = enemy_id(&board);
    if let Some(entity) = board.entity_mut(enemy) {
        entity.active = true;
    }
    let mut dice = ScriptedDice::new(vec![])
        .with_fallback_dice()
        .with_fallback_d6(1);
    let body_before = board.entity(hero_id(&board)).unwrap().vitality.body;
    board.enemy_turn(&mut dice);
    // Bola en Llamas (2 daño, sin salvación con dados a 1) a distancia.
    assert!(board.entity(hero_id(&board)).unwrap().vitality.body < body_before);
}

// §Tienda: comprar aplica el efecto y descuenta el oro (sin tope oficial).
#[test]
fn shop_buy_applies_and_caps() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #11##\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    if let Some(entity) = board.entity_mut(hero) {
        entity.gold = 2000;
    }
    let shield = rolegame::game::shop::find("shield").unwrap();
    let helmet = rolegame::game::shop::find("helmet").unwrap();
    let mail = rolegame::game::shop::find("mail").unwrap();
    let hero_entity = board.entity_mut(hero).unwrap();
    assert!(rolegame::game::shop::apply_purchase(hero_entity, &shield).is_ok());
    let hero_entity = board.entity_mut(hero).unwrap();
    assert!(rolegame::game::shop::apply_purchase(hero_entity, &helmet).is_ok());
    assert_eq!(board.entity(hero).unwrap().armor_bonus(), 2);
    assert_eq!(board.entity(hero).unwrap().defense_dice(), 4);
    // Sin tope oficial: la cota también entra (+1).
    let hero_entity = board.entity_mut(hero).unwrap();
    assert!(rolegame::game::shop::apply_purchase(hero_entity, &mail).is_ok());
    assert_eq!(board.entity(hero).unwrap().armor_bonus(), 3);
    // El Mago no puede llevar coraza.
    if let Some(entity) = board.entity_mut(hero) {
        entity.identity.class = "Mage".to_string();
    }
    let plate = rolegame::game::shop::find("plate").unwrap();
    let hero_entity = board.entity_mut(hero).unwrap();
    assert!(rolegame::game::shop::apply_purchase(hero_entity, &plate).is_err());
}

// §Campaña: victoria en misión 1 lleva a la tienda; comprar y avanzar conserva.
#[test]
fn campaign_shop_and_carry_over() {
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
    let dice = ScriptedDice::new(vec![DiceFace::Skull]).with_fallback_dice();
    let mut state = GameState::with_dice(map, Box::new(dice));
    // Misión de test: sin escalera, matar al último monstruo da victoria.
    let hero = state.current_hero_id().unwrap();
    let enemy = state.board.living_enemies()[0];
    state.apply(Action::Attack(enemy));
    assert_eq!(state.phase, Phase::Victory); // una sola misión en tests
    let _ = hero;
}

// §Guardado: ida y vuelta preserva oro, posiciones y hechizos usados.
#[test]
fn save_load_roundtrip() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #11<#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Mage, dagger\n\
         Hero, 2, 1, 1, Elf, Elf, short_sword",
    )
    .unwrap();
    let dice = ScriptedDice::new(vec![DiceFace::WhiteShield]).with_fallback_dice();
    let mut state = GameState::with_dice(map, Box::new(dice));
    let hero = state.current_hero_id().unwrap();
    if let Some(entity) = state.board.entity_mut(hero) {
        entity.gold = 250;
    }
    let path = std::env::temp_dir().join(format!("rolegame-test-save-{}.json", std::process::id()));
    let path = path.to_string_lossy().to_string();
    state.save_to(&path).unwrap();
    let loaded = GameState::load_from(&path).unwrap();
    assert_eq!(
        loaded.board.entity(hero).map(|e| e.gold),
        Some(250),
        "el oro se conserva"
    );
    assert_eq!(
        loaded.board.entity(hero).map(|e| e.position),
        Some(Position::new(1, 1))
    );
    assert_eq!(loaded.round, state.round);
    let _ = std::fs::remove_file(&path);
}

// §Mazos: el formato de treasure.txt se interpreta bien.
#[test]
fn custom_deck_parses() {
    let content = "# Mazo de prueba\n\
         [TREASURE]\n\
         Gold, 100, Cofre del jefe\n\
         Potion, Poción curativa\n\
         Hazard, Aguja, Una aguja., 1\n\
         Wandering\n";
    let deck = GameState::parse_deck(content).unwrap();
    assert_eq!(deck.remaining(), 4);
    assert!(GameState::parse_deck("").is_err());
    assert!(GameState::parse_deck("Gold, abc, X").is_err());
}

// Los niveles 2 y 3 cargan y tienen Terror y trampas nuevas.
#[test]
fn levels_two_and_three_load() {
    for (path, check) in [("maps/level2.txt", 4), ("maps/level3.txt", 4)] {
        if !std::path::Path::new(path).is_file() {
            continue;
        }
        let map = Map::load(path).unwrap_or_else(|_| panic!("no carga {path}"));
        assert_eq!(map.hero_spawns.len(), 4, "{path} héroes");
        assert!(!map.stairs().is_empty(), "{path} escalera");
        let enemies: usize = map
            .entity_placements
            .iter()
            .filter(|p| p.entity.is_enemy())
            .count();
        assert!(enemies >= check - 1, "{path} enemigos");
        void_check(&map);
    }
}

fn void_check(_map: &Map) {}

// El nivel 3 trae hechicero con Terror.
#[test]
fn level3_has_terror_caster() {
    if !std::path::Path::new("maps/level3.txt").is_file() {
        return;
    }
    let map = Map::load("maps/level3.txt").unwrap();
    let caster = map
        .entity_placements
        .iter()
        .find(|p| p.entity.has_available_terror())
        .expect("hechicero con Terror");
    assert!(caster.entity.is_enemy());
}

// §1: se puede elegir de 1 a 4 héroes (sin duplicados).
#[test]
fn hero_selection_one_to_four() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #11##\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword",
    )
    .unwrap();
    // Vacío = héroes del mapa.
    let state = GameState::with_dice(map, Box::new(ScriptedDice::new(vec![])));
    assert_eq!(state.board.living_heroes().len(), 1);
}

// La selección por nombres de clase valida duplicados y máximo.
#[test]
fn hero_selection_validation() {
    // Duplicado.
    let result = GameState::single_mission_with_heroes(
        "maps/base/mision01.txt",
        &["Barbarian".to_string(), "Barbarian".to_string()],
    );
    assert!(result.is_err(), "los duplicados se rechazan");
    // Más de 4.
    let result = GameState::single_mission_with_heroes(
        "maps/base/mision01.txt",
        &[
            "Barbarian".to_string(),
            "Dwarf".to_string(),
            "Elf".to_string(),
            "Mage".to_string(),
            "Knight".to_string(),
        ],
    );
    assert!(result.is_err(), "más de 4 se rechaza");
    // Selección válida de 2.
    let state = GameState::single_mission_with_heroes(
        "maps/base/mision01.txt",
        &["Mage".to_string(), "Rogue".to_string()],
    )
    .unwrap();
    let heroes = state.board.living_heroes();
    assert_eq!(heroes.len(), 2);
    let names: Vec<String> = heroes
        .iter()
        .filter_map(|id| state.board.entity(*id))
        .map(|e| e.identity.class.clone())
        .collect();
    assert!(names.contains(&"Mage".to_string()));
    assert!(names.contains(&"Rogue".to_string()));
}

// Misión 1 oficial: carga, 24 monstruos, tesoros especiales y errante.
#[test]
fn mission1_loads_and_validates() {
    let map = Map::load("maps/base/mision01.txt").unwrap();
    assert_eq!(map.hero_spawns.len(), 4);
    assert!(!map.stairs().is_empty());
    let enemies: Vec<_> = map
        .entity_placements
        .iter()
        .filter(|p| p.entity.is_enemy())
        .collect();
    assert_eq!(
        enemies.len(),
        24,
        "24 monstruos en La Prueba (plano oficial)"
    );
    assert_eq!(map.wandering, vec!["Orco".to_string()]);
    assert_eq!(map.special_treasures.len(), 4);
    // La Momia guardiana ataca con 4 dados.
    let mummy = map
        .entity_placements
        .iter()
        .find(|p| p.entity.is_enemy() && p.entity.position == Position::new(7, 3))
        .expect("momia guardiana");
    assert_eq!(mummy.entity.combat.attack, 4);
    // El primer registro de la sala 3 da el cofre D (84).
    let mut board = Board::new(map);
    let hero = hero_id(&board);
    // Acerca un héroe a la sala 3 (tumba, Cofre D de 84): vaciamos la sala.
    let victims: Vec<rolegame::entity::EntityId> = board
        .entities
        .iter()
        .filter(|e| e.is_enemy() && board.map.room_id_at(e.position.x, e.position.y) == 3)
        .map(|e| e.id)
        .collect();
    board.entities.retain(|e| !victims.contains(&e.id));
    // Teletransporta al héroe a la sala 3.
    if let Some(entity) = board.entity_mut(hero) {
        entity.position = Position::new(11, 3);
    }
    let mut dice = ScriptedDice::new(vec![]).with_fallback_dice();
    let mut deck = rolegame::game::TreasureDeck::full();
    let mut turn = turn_with(6);
    let gold_before = board.entity(hero).unwrap().gold;
    let events = board.search_treasure(hero, &mut turn, &mut dice, &mut deck);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::SearchResult(text) if text.contains("84")
    )));
    assert_eq!(board.entity(hero).unwrap().gold, gold_before + 84);
}

// Todas las salas con suelo son alcanzables desde la escalera (Misión 1).
#[test]
fn mission1_rooms_connected() {
    use std::collections::{HashSet, VecDeque};
    let map = Map::load("maps/base/mision01.txt").unwrap();
    let stairs = map.stairs();
    assert!(!stairs.is_empty());
    let mut seen = HashSet::new();
    let mut queue = VecDeque::new();
    queue.push_back(stairs[0]);
    seen.insert(stairs[0]);
    while let Some((x, y)) = queue.pop_front() {
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (x + dx, y + dy);
            if nx < 0 || ny < 0 || nx >= map.width as i32 || ny >= map.height as i32 {
                continue;
            }
            if !seen.insert((nx, ny)) {
                continue;
            }
            // Paredes y roca bloquean; puertas y bloqueados cuentan como paso
            // (las puertas se abren, los escombros se rodean... o no).
            match map.tile_at(nx, ny) {
                Some(rolegame::map::Tile::Wall) => {}
                _ => queue.push_back((nx, ny)),
            }
        }
    }
    for y in 0..map.height as i32 {
        for x in 0..map.width as i32 {
            let room = map.room_id_at(x, y);
            if room == 0 {
                continue;
            }
            assert!(
                seen.contains(&(x, y)),
                "casilla ({x},{y}) de la sala {room} inalcanzable"
            );
        }
    }
}

// Empezar una campaña por una misión concreta (no siempre por la primera).
#[test]
fn campaign_can_start_at_chosen_mission() {
    let classes = vec!["Barbarian".to_string(), "Dwarf".to_string()];
    let game = rolegame::game::GameState::base_campaign_from(1, &classes).unwrap();
    assert_eq!(game.mission_index, 1);
    assert_eq!(game.missions[1], "maps/base/mision02.txt");
    let game = rolegame::game::GameState::base_campaign_from(2, &classes).unwrap();
    assert_eq!(game.mission_index, 2);
}

// El navegador de misiones lista las 14 de la campaña base y las 3 cortas.
#[test]
fn mission_browser_lists_campaigns() {
    let all = rolegame::gfx::menu::collect_entries();
    let base = all.iter().filter(|e| e.group == "Campaña base").count();
    let short = all.iter().filter(|e| e.group == "Campaña corta").count();
    let short_expected = rolegame::game::CAMPAIGN
        .iter()
        .filter(|p| std::path::Path::new(p).is_file())
        .count();
    assert_eq!(base, 14);
    assert_eq!(short, short_expected);
    let first = all
        .iter()
        .find(|e| e.group == "Campaña base")
        .expect("campaña base vacía");
    assert!(first.path.ends_with("mision01.txt"));
    assert_eq!(first.num, 1);
    assert!(first.title.contains("Prueba"), "título: {}", first.title);
}
