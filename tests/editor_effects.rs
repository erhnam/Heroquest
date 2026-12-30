//! Edición de [EFFECT] en el editor y round-trip al parser.

use rolegame::gfx::editor::{EditorHero, EditorState};
use rolegame::map::{EffectAction, EffectTrigger, Map, MissionEffect, Tile};

#[test]
fn editor_renders_effects_and_parser_reads_them() {
    let mut ed = EditorState::new();
    ed.width = 6;
    ed.height = 6;
    ed.tiles = vec![Tile::Floor; 36];
    for t in ed.tiles.iter_mut().take(6) {
        *t = Tile::Wall;
    }
    ed.heroes.push(EditorHero {
        x: 1,
        y: 2,
        class: "Barbarian".to_string(),
    });
    ed.effects.push(MissionEffect {
        id: "abrir_test".to_string(),
        trigger: EffectTrigger::SearchTreasure,
        room: Some(1),
        requires: Vec::new(),
        actions: vec![
            EffectAction::Message("¡Encontrado!".to_string()),
            EffectAction::MarkObjective,
        ],
        repeat: false,
        trigger_cell: None,
        trigger_radius: 0,
    });
    let text = ed.render_map().unwrap();
    assert!(text.contains("[EFFECT]"));
    assert!(text.contains("id = abrir_test"));
    assert!(text.contains("trigger = buscar_tesoro"));
    assert!(text.contains("accion = objetivo"));
    let map = Map::parse(&text).unwrap();
    assert_eq!(map.effects.len(), 1);
    assert_eq!(map.effects[0].id, "abrir_test");
    assert_eq!(map.effects[0].trigger, EffectTrigger::SearchTreasure);
    assert_eq!(map.effects[0].room, Some(1));
    assert_eq!(map.effects[0].actions.len(), 2);
}

#[test]
fn editor_renders_cell_and_near_cell_effect_triggers_roundtrip() {
    let mut ed = EditorState::new();
    ed.width = 6;
    ed.height = 6;
    ed.tiles = vec![Tile::Floor; 36];
    for t in ed.tiles.iter_mut().take(6) {
        *t = Tile::Wall;
    }
    ed.heroes.push(EditorHero {
        x: 1,
        y: 2,
        class: "Barbarian".to_string(),
    });
    ed.effects.push(MissionEffect {
        id: "pisar".to_string(),
        trigger: EffectTrigger::StepCell,
        room: None,
        requires: Vec::new(),
        actions: vec![EffectAction::SetFlag("pisada".to_string())],
        repeat: false,
        trigger_cell: Some((2, 2)),
        trigger_radius: 0,
    });
    ed.effects.push(MissionEffect {
        id: "cerca".to_string(),
        trigger: EffectTrigger::NearCell,
        room: None,
        requires: Vec::new(),
        actions: vec![EffectAction::Message("Cerca.".to_string())],
        repeat: true,
        trigger_cell: Some((4, 3)),
        trigger_radius: 2,
    });
    let text = ed.render_map().unwrap();
    assert!(text.contains("trigger = pisar_casilla"), "{text}");
    assert!(text.contains("casilla = 2, 2"), "{text}");
    assert!(text.contains("trigger = cerca_casilla"), "{text}");
    assert!(text.contains("casilla = 4, 3"), "{text}");
    assert!(text.contains("radio = 2"), "{text}");
    let map = Map::parse(&text).unwrap();
    assert_eq!(map.effects.len(), 2);
    assert_eq!(map.effects[0].trigger, EffectTrigger::StepCell);
    assert_eq!(map.effects[0].trigger_cell, Some((2, 2)));
    assert_eq!(map.effects[0].trigger_radius, 0);
    assert_eq!(map.effects[1].trigger, EffectTrigger::NearCell);
    assert_eq!(map.effects[1].trigger_cell, Some((4, 3)));
    assert_eq!(map.effects[1].trigger_radius, 2);
    assert!(map.effects[1].repeat);
}

#[test]
fn editor_renders_room_tiles_roundtrip() {
    let mut ed = EditorState::new();
    ed.width = 6;
    ed.height = 6;
    ed.tiles = vec![Tile::Floor; 36];
    for t in ed.tiles.iter_mut().take(6) {
        *t = Tile::Wall;
    }
    ed.heroes.push(EditorHero {
        x: 1,
        y: 2,
        class: "Barbarian".to_string(),
    });
    // La sala inundada es la 1; colocamos una ficha de habitación.
    ed.room_tiles.push(rolegame::map::RoomTile {
        room: 1,
        image: "Throne_room".to_string(),
        kind: rolegame::map::RoomTileKind::Normal,
        x: 0,
        y: 0,
        w: 0,
        h: 0,
        rotation: 0,
        doors: Vec::new(),
    });
    let text = ed.render_map().unwrap();
    assert!(text.contains("[ROOM_TILES]"), "{text}");
    assert!(text.contains("1, Throne_room"), "{text}");
    let map = Map::parse(&text).unwrap();
    assert_eq!(map.room_tiles.len(), 1);
    assert_eq!(map.room_tiles[0].image, "Throne_room");
    assert_eq!(map.room_tiles[0].room, 1);
}
