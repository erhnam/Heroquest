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
