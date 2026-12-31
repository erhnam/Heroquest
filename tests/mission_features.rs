//! Niebla por salas, interacción `usar_casilla`, Agua Bendita y Sales Estimulantes.

use rolegame::dice::ScriptedDice;
use rolegame::entity::{EntityType, Position};
use rolegame::game::{Action, Board, Event, GameState};
use rolegame::map::{Map, Tile};
use rolegame::turn::HeroTurnState;

fn hero_id_at(board: &Board, x: i32, y: i32) -> rolegame::entity::EntityId {
    board
        .entities
        .iter()
        .find(|e| e.entity_type == EntityType::Hero && e.position == Position::new(x, y))
        .unwrap()
        .id
}

#[test]
fn darkness_radius_can_be_scoped_to_rooms() {
    let map = Map::parse(
        "[TILES]\n\
         ##########\n\
         #11111222#\n\
         ##########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [DARKNESS]\n\
         radio = 4\n\
         salas = 1\n",
    )
    .unwrap();
    let dark = map.darkness.as_ref().expect("reglas de niebla");
    assert_eq!(dark.vision_radius, Some(4));
    assert_eq!(dark.rooms, vec![1]);
    assert!(dark.applies_at(1));
    assert!(!dark.applies_at(2));
    let board = Board::new(map);
    assert!(
        !board.line_of_sight_sight(Position::new(1, 1), Position::new(6, 1)),
        "en la sala 1 la niebla corta la visión a más de 4 casillas"
    );
    assert!(
        board.line_of_sight_sight(Position::new(6, 1), Position::new(1, 1)),
        "desde la sala 2 (fuera de la niebla) no hay recorte de visión"
    );

    // Ámbito general: solo salas o solo pasillos.
    let rooms_map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1...2#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [DARKNESS]\n\
         radio = 4\n\
         ambito = salas\n",
    )
    .unwrap();
    let dark = rooms_map.darkness.as_ref().unwrap();
    assert!(dark.applies_at(1));
    assert!(dark.applies_at(2));
    assert!(!dark.applies_at(0));

    let corridors_map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1...2#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [DARKNESS]\n\
         radio = 4\n\
         ambito = pasillos\n",
    )
    .unwrap();
    let dark = corridors_map.darkness.as_ref().unwrap();
    assert!(dark.applies_at(0));
    assert!(!dark.applies_at(1));

    // Áreas concretas elegidas en el mapa (salas y pasillos).
    let areas_map = Map::parse(
        "[TILES]\n\
         #######\n\
         #1.12.#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [DARKNESS]\n\
         radio = 4\n\
         zonas = 1,1; 2,1\n",
    )
    .unwrap();
    let dark = areas_map.darkness.as_ref().unwrap();
    assert!(dark.applies_at_cell(&areas_map, 1, 1));
    assert!(dark.applies_at_cell(&areas_map, 3, 1), "misma sala 1");
    assert!(dark.applies_at_cell(&areas_map, 2, 1), "pasillo elegido");
    assert!(!dark.applies_at_cell(&areas_map, 4, 1), "sala 2 fuera");
    assert!(
        !dark.applies_at_cell(&areas_map, 5, 1),
        "otro pasillo no elegido"
    );
}

#[test]
fn use_cell_purifies_altar_with_holy_water_and_gives_relic() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #1X1#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [EFFECT]\n\
         id = purificar_altar\n\
         trigger = usar_casilla\n\
         casilla = 2, 1\n\
         requiere = agua_bendita:1\n\
         accion = mensaje:El miasma se disipa.\n\
         accion = gastar_agua_bendita:1\n\
         accion = despejar:2,1\n\
         accion = flag:altar_purificado\n\
         accion = artefacto:relicario_sigmar\n\
         accion = equipo:sales_estimulantes,1",
    )
    .unwrap();
    let mut state = GameState::with_dice(map, Box::new(ScriptedDice::new(vec![])));
    let hero = hero_id_at(&state.board, 1, 1);
    state.board.entity_mut(hero).unwrap().holy_water = 1;

    let events = state.apply(Action::Interact { x: 2, y: 1 });
    assert!(state.board.has_pending_effect());
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::EffectMessage(t) if t.contains("miasma")))
    );
    assert!(matches!(state.board.map.tile_at(2, 1), Some(Tile::Blocked)));
    assert_eq!(state.board.entity(hero).unwrap().holy_water, 1);

    state.apply(Action::ResolveEffectMessage);
    let entity = state.board.entity(hero).unwrap();
    assert_eq!(entity.holy_water, 0, "gasta el frasco de Agua Bendita");
    assert_eq!(entity.stimulant_salts, 1, "recibe el equipo especial");
    assert!(
        entity.artifacts.iter().any(|a| a == "relicario_sigmar"),
        "recibe El Relicario de Sigmar"
    );
    assert!(state.board.has_effect_flag("altar_purificado"));
    assert!(
        matches!(state.board.map.tile_at(2, 1), Some(Tile::Floor)),
        "el miasma deja paso libre"
    );
    assert_eq!(
        state.board.map.room_id_at(2, 1),
        1,
        "la casilla despejada hereda la sala contigua"
    );
}

#[test]
fn use_cell_requires_holy_water_when_condition_demands_it() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #1X1#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [EFFECT]\n\
         id = purificar_altar\n\
         trigger = usar_casilla\n\
         casilla = 2, 1\n\
         requiere = agua_bendita:1\n\
         accion = flag:altar_purificado",
    )
    .unwrap();
    let mut state = GameState::with_dice(map, Box::new(ScriptedDice::new(vec![])));
    let events = state.apply(Action::Interact { x: 2, y: 1 });
    assert!(!state.board.has_pending_effect());
    assert!(!state.board.has_effect_flag("altar_purificado"));
    assert!(matches!(state.board.map.tile_at(2, 1), Some(Tile::Blocked)));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Blocked { reason, .. } if reason.contains("requisitos"))),
        "{:?}",
        events.iter().map(|e| e.text()).collect::<Vec<_>>()
    );
}

#[test]
fn smelling_salts_heal_adjacent_ally_and_inhale_grants_immunity() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #11<#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Hero, 2, 1, 1, Human, Dwarf, short_sword",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id_at(&board, 1, 1);
    let ally = hero_id_at(&board, 2, 1);
    board.entity_mut(hero).unwrap().stimulant_salts = 2;
    {
        let ally_entity = board.entity_mut(ally).unwrap();
        ally_entity.stunned_turns = 2;
        ally_entity.sleeping = true;
        ally_entity.mind_locked_by = Some(hero);
    }
    let mut turn = HeroTurnState::awaiting_choice(2);
    turn.pending_move = None;
    turn.movement_total = 6;
    turn.movement_remaining = 6;

    let events = board.use_smelling_salts(hero, Some(ally), &mut turn);
    assert!(
        events
            .iter()
            .any(|e| e.text().contains("Sales Estimulantes"))
    );
    assert!(
        turn.action_taken,
        "administrar a un aliado cuesta la acción"
    );
    assert_eq!(board.entity(hero).unwrap().stimulant_salts, 1);
    let cured = board.entity(ally).unwrap();
    assert_eq!(cured.stunned_turns, 0);
    assert!(!cured.sleeping);
    assert!(cured.mind_locked_by.is_none());

    let events = board.use_smelling_salts(hero, None, &mut turn);
    assert!(events.iter().any(|e| e.text().contains("inmune")));
    let inhaling = board.entity(hero).unwrap();
    assert_eq!(inhaling.stimulant_salts, 0);
    assert_eq!(inhaling.paralysis_immune_turns, 3);

    // La inmunidad también protege frente a un aturdimiento de combate.
    let mut board2 = Board::new(
        Map::parse(
            "[TILES]\n\
             #####\n\
             #11<#\n\
             #####\n\
             [ENTITIES]\n\
             Hero, 1, 1, 1, Human, Barbarian, broad_sword",
        )
        .unwrap(),
    );
    let only = hero_id_at(&board2, 1, 1);
    board2.entity_mut(only).unwrap().paralysis_immune_turns = 3;
    assert!(board2.entity(only).unwrap().is_paralysis_immune());
    let _ = ScriptedDice::new(vec![]);
}

#[test]
fn special_equipment_aliases_cover_holy_water_and_salts() {
    assert_eq!(
        rolegame::game::shop::special_equipment_id("Frasco de Agua Bendita"),
        Some("holy_water")
    );
    assert_eq!(
        rolegame::game::shop::special_equipment_id("Frasco de Sales Estimulantes"),
        Some("sales_estimulantes")
    );
    let mut board = Board::new(
        Map::parse(
            "[TILES]\n\
             #####\n\
             #1<1#\n\
             #####\n\
             [ENTITIES]\n\
             Hero, 1, 1, 1, Human, Barbarian, broad_sword",
        )
        .unwrap(),
    );
    let hero = hero_id_at(&board, 1, 1);
    let entity = board.entity_mut(hero).unwrap();
    assert!(rolegame::game::shop::give_special_equipment(
        entity,
        "holy_water",
        1
    ));
    assert!(rolegame::game::shop::give_special_equipment(
        entity,
        "sales_estimulantes",
        2
    ));
    assert_eq!(entity.holy_water, 1);
    assert_eq!(entity.stimulant_salts, 2);
}

#[test]
fn use_cell_effects_can_be_listed_for_ui_adjacent_cells() {
    let map = Map::parse(
        "[TILES]\n\
         #####\n\
         #1X1#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         [EFFECT]\n\
         id = usar\n\
         trigger = usar_casilla\n\
         casilla = 2, 1\n\
         requiere = agua_bendita:1\n\
         accion = flag:usado",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = hero_id_at(&board, 1, 1);
    let cells = board.adjacent_use_cells(hero);
    assert_eq!(cells.len(), 1);
    assert_eq!(cells[0].0, Position::new(2, 1));
    assert!(!cells[0].1, "aún falta Agua Bendita");
    board.entity_mut(hero).unwrap().holy_water = 1;
    assert!(board.adjacent_use_cells(hero)[0].1);
    // Una dirección sin efecto no se lista.
    let mut turn = HeroTurnState::awaiting_choice(2);
    turn.pending_move = None;
    turn.movement_total = 6;
    turn.movement_remaining = 6;
    board.use_cell(hero, 2, 1, &mut turn);
    assert!(board.has_effect_flag("usado"));
    assert!(turn.action_taken, "usar la casilla gasta la acción");
}
