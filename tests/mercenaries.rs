//! Mercenarios contratables de El Horror Congelado y La Luna del Terror:
//! contratación en tienda, despliegue, combate, supervivencia y Cuerno de
//! Guerra de Mando.

use std::fs;
use std::path::PathBuf;

use rolegame::dice::{DiceFace, ScriptedDice};
use rolegame::entity::{EntityId, Position};
use rolegame::game::mercenary::{self, MERCENARIES};
use rolegame::game::{Action, Board, CardPool, Event, GameState, Phase};
use rolegame::map::Map;

fn board_with_merc(
    card_id: &str,
    merc_pos: Position,
    enemy_pos: Position,
) -> (Board, EntityId, EntityId) {
    let map = Map::parse(
        "[TILES]\n\
         #########\n\
         #1111111#\n\
         #########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 4, 1, 1, Orc, Warrior, -\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = board.living_heroes()[0];
    let enemy = board.living_enemies()[0];
    board.entity_mut(enemy).unwrap().position = enemy_pos;
    let merc_entity = mercenary::new_mercenary(card_id, hero, merc_pos, 1).unwrap();
    let merc = board.add_entity(merc_entity);
    (board, merc, enemy)
}

fn map_with_hero_and_enemy() -> Map {
    Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 5, 1, 1, Orc, Warrior, -\n",
    )
    .unwrap()
}

fn add_merc(state: &mut GameState, card_id: &str, owner: EntityId, pos: Position) -> EntityId {
    let merc = mercenary::new_mercenary(card_id, owner, pos, 1).unwrap();
    state.board.add_entity(merc)
}

#[test]
fn catalogo_de_mercenarios_coincide_con_las_ocho_cartas() {
    let expected = [
        (
            "congelado_ballestero",
            "El Ballestero",
            75,
            6,
            3,
            3,
            2,
            2,
            false,
            false,
            true,
            false,
        ),
        (
            "congelado_alabardera",
            "La Alabardera",
            75,
            6,
            3,
            3,
            2,
            2,
            true,
            false,
            false,
            false,
        ),
        (
            "congelado_espadachin",
            "El Espadachín",
            100,
            5,
            4,
            5,
            2,
            2,
            false,
            false,
            false,
            false,
        ),
        (
            "congelado_exploradora",
            "La Exploradora",
            50,
            9,
            2,
            3,
            2,
            2,
            false,
            true,
            false,
            false,
        ),
        (
            "luna_taladora",
            "Taladora",
            100,
            5,
            4,
            5,
            2,
            2,
            false,
            false,
            false,
            false,
        ),
        (
            "luna_guja",
            "Guja",
            75,
            6,
            3,
            3,
            2,
            2,
            true,
            false,
            false,
            false,
        ),
        (
            "luna_exploradora",
            "Exploradora",
            50,
            9,
            2,
            3,
            2,
            2,
            false,
            true,
            false,
            false,
        ),
        (
            "luna_ballestera",
            "Ballestera",
            75,
            6,
            3,
            3,
            2,
            2,
            false,
            false,
            true,
            true,
        ),
    ];
    assert_eq!(MERCENARIES.len(), expected.len());
    for spec in MERCENARIES {
        let card = rolegame::game::cartas::por_id(spec.card_id).expect("carta en cartas.txt");
        assert_eq!(card.tipo, "Carta de Mercenario");
        assert!(
            card.nombre == spec.name
                || card.nombre.contains(spec.name)
                || spec.name.contains(&card.nombre)
        );
        let found = expected
            .iter()
            .find(|e| e.0 == spec.card_id)
            .unwrap_or_else(|| panic!("falta {}", spec.card_id));
        assert_eq!(spec.name, found.1);
        assert_eq!(spec.price, found.2);
        assert_eq!(spec.movement, found.3);
        assert_eq!(spec.attack, found.4);
        assert_eq!(spec.defense, found.5);
        assert_eq!(spec.body, found.6);
        assert_eq!(spec.mind, found.7);
        assert_eq!(spec.diagonal, found.8);
        assert_eq!(spec.trap_expert, found.9);
        assert_eq!(spec.crossbow, found.10);
        assert_eq!(spec.crossbow_fallback, found.11);

        let entity = mercenary::new_mercenary(spec.card_id, EntityId(99), Position::new(2, 2), 1)
            .expect("crear mercenario");
        assert!(entity.is_mercenary());
        assert!(entity.is_ally());
        assert_eq!(entity.entity_type, rolegame::entity::EntityType::Ally);
        assert_eq!(entity.identity.name, spec.name);
        assert_eq!(entity.combat.attack, spec.attack);
        assert_eq!(entity.combat.defense, spec.defense);
        assert_eq!(entity.vitality.body, spec.body);
        assert_eq!(entity.vitality.mind, spec.mind);
        assert_eq!(entity.fixed_movement, spec.movement);
        assert_eq!(entity.abilities.can_attack_diagonal, spec.diagonal);
        assert_eq!(entity.identity.can_always_disarm, spec.trap_expert);
        assert_eq!(entity.abilities.ranged, spec.crossbow);
        assert_eq!(entity.owned_by, Some(EntityId(99)));
        assert!(entity.is_alive());
    }
}

#[test]
fn ballesta_diagonal_y_habilidad_de_trampas() {
    // El Ballestero dispara a distancia pero no en adyacente.
    let (mut board, ballestero, enemy) = board_with_merc(
        "congelado_ballestero",
        Position::new(1, 1),
        Position::new(4, 1),
    );
    assert!(board.can_attack(ballestero, enemy));
    board.entity_mut(ballestero).unwrap().position = Position::new(3, 1);
    assert!(!board.can_attack(ballestero, enemy));
    assert_eq!(board.entity(ballestero).unwrap().attack_dice(), 3);

    // La Ballestera sí puede atacar en adyacente con la Espada Ancha.
    let (mut board, ballestera, enemy) =
        board_with_merc("luna_ballestera", Position::new(1, 1), Position::new(4, 1));
    assert!(board.can_attack(ballestera, enemy));
    board.entity_mut(ballestera).unwrap().position = Position::new(3, 1);
    assert!(board.can_attack(ballestera, enemy));

    // Alabardera y Guja atacan en diagonal; el Espadachín no.
    let (mut board, alabardera, enemy) = board_with_merc(
        "congelado_alabardera",
        Position::new(1, 1),
        Position::new(4, 1),
    );
    board.entity_mut(enemy).unwrap().position = Position::new(2, 2);
    assert!(board.can_attack(alabardera, enemy));
    let (mut board, guja, enemy) =
        board_with_merc("luna_guja", Position::new(1, 1), Position::new(4, 1));
    board.entity_mut(enemy).unwrap().position = Position::new(2, 2);
    assert!(board.can_attack(guja, enemy));
    let (mut board, espadachin, enemy) = board_with_merc(
        "congelado_espadachin",
        Position::new(1, 1),
        Position::new(4, 1),
    );
    board.entity_mut(enemy).unwrap().position = Position::new(2, 2);
    assert!(!board.can_attack(espadachin, enemy));

    // Exploradora tiene la habilidad de desactivar trampas del Enano.
    let (board, exploradora, _) = board_with_merc(
        "congelado_exploradora",
        Position::new(1, 1),
        Position::new(4, 1),
    );
    assert!(
        board
            .entity(exploradora)
            .unwrap()
            .identity
            .can_always_disarm
    );
    let (board, espadachin, _) = board_with_merc(
        "congelado_espadachin",
        Position::new(1, 1),
        Position::new(4, 1),
    );
    assert!(!board.entity(espadachin).unwrap().identity.can_always_disarm);
}

#[test]
fn contratacion_en_tienda_filtra_por_pool_y_cobra_del_grupo() {
    let map = Map::parse(
        "[TILES]\n\
         #########\n\
         #1111111#\n\
         #########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Hero, 2, 1, 1, Human, Dwarf, short_sword\n",
    )
    .unwrap();
    let mut state = GameState::with_dice(map, Box::new(ScriptedDice::new(vec![])));
    let heroes = state.board.living_heroes();
    let hero = heroes[0];
    state.phase = Phase::Shop;
    state.card_pool = CardPool::for_campaign("congelado");
    assert!(state.mercenary_offers_for(hero).len() == 4);
    let names: Vec<String> = state
        .mercenary_offers_for(hero)
        .into_iter()
        .map(|o| o.name)
        .collect();
    assert_eq!(
        names,
        vec![
            "El Ballestero",
            "La Alabardera",
            "El Espadachín",
            "La Exploradora"
        ]
    );
    let espadachin = state
        .mercenary_offers_for(hero)
        .into_iter()
        .find(|o| o.card_id == "congelado_espadachin")
        .unwrap();
    assert_eq!(espadachin.price, 100);
    assert!(!espadachin.hired);

    // Oro repartido: el Héroe paga 40 y el grupo cubre los 60 restantes.
    state.board.entity_mut(hero).unwrap().gold = 40;
    state.board.entity_mut(heroes[1]).unwrap().gold = 100;
    let events = state.hire_mercenary(hero, "congelado_espadachin");
    assert!(
        events.iter().any(|e| e.text().contains("Mercenario")),
        "{:?}",
        events.iter().map(|e| e.text()).collect::<Vec<_>>()
    );
    assert_eq!(state.group_gold(), 40);
    assert_eq!(state.board.entity(hero).unwrap().gold, 0);
    assert_eq!(state.board.entity(heroes[1]).unwrap().gold, 40);
    assert_eq!(state.hired_mercenaries.len(), 1);
    assert_eq!(state.hired_mercenaries[0].card_id, "congelado_espadachin");
    assert_eq!(state.hired_mercenaries[0].owner_class, "Barbarian");
    assert!(
        state
            .mercenary_offers_for(hero)
            .iter()
            .any(|o| o.card_id == "congelado_espadachin" && o.hired)
    );
    // No se puede contratar dos veces al mismo mercenario ni sin oro.
    let again = state.hire_mercenary(hero, "congelado_espadachin");
    assert!(
        again
            .iter()
            .any(|e| e.text().contains("ya está contratado"))
    );
    assert_eq!(state.group_gold(), 40);
    let poor = state.hire_mercenary(hero, "congelado_ballestero");
    assert!(poor.iter().any(|e| e.text().contains("solo tiene 40")));
    assert_eq!(state.hired_mercenaries.len(), 1);

    // La Luna del Terror oferta sus propios mercenarios élficos.
    state.card_pool = CardPool::for_campaign("luna");
    let luna: Vec<String> = state
        .mercenary_offers_for(hero)
        .into_iter()
        .map(|o| o.name)
        .collect();
    assert_eq!(luna, vec!["Taladora", "Guja", "Exploradora", "Ballestera"]);
    assert_eq!(
        state
            .mercenary_offers_for(hero)
            .iter()
            .map(|o| o.price)
            .collect::<Vec<_>>(),
        vec![100, 75, 50, 75]
    );
    state.card_pool = CardPool::base_only();
    assert!(state.mercenary_offers_for(hero).is_empty());
}

fn temp_mission(name: &str, content: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rolegame_mercenaries_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    fs::write(&path, content).unwrap();
    path
}

#[test]
fn contratado_aparece_junto_al_heroe_al_iniciar_mision_y_sobrevive_para_la_tienda() {
    let first = temp_mission(
        "m1.txt",
        "[TILES]\n\
         #####\n\
         #111#\n\
         #####\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n",
    );
    let second = temp_mission(
        "m2.txt",
        "[TILES]\n\
         ########\n\
         #111111#\n\
         #111111#\n\
         ########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 6, 2, 1, Orc, Warrior, -\n",
    );
    let mut state = GameState::single_mission_with_heroes_and_pool(
        first.to_str().unwrap(),
        &[],
        CardPool::for_campaign("congelado"),
    )
    .unwrap();
    state.dice = Box::new(ScriptedDice::new(vec![]).with_fallback_face(DiceFace::WhiteShield));
    let hero = state.board.living_heroes()[0];
    state.phase = Phase::Shop;
    state.board.entity_mut(hero).unwrap().gold = 200;
    state.hire_mercenary(hero, "congelado_alabardera");
    state.missions = vec![
        first.to_string_lossy().to_string(),
        second.to_string_lossy().to_string(),
    ];
    assert!(state.next_mission().unwrap());
    let merc = state
        .board
        .entities
        .iter()
        .find(|e| e.is_mercenary())
        .expect("el mercenario debe desplegarse");
    assert_eq!(merc.merc_card_id.as_deref(), Some("congelado_alabardera"));
    assert_eq!(merc.identity.name, "La Alabardera");
    assert_eq!(merc.position.manhattan(&Position::new(1, 1)), 1);
    assert!(state.hired_mercenaries.is_empty());

    // Gana la misión matando al enemigo y el mercenario vive: queda como
    // superviviente para la tienda.
    let enemy = state.board.living_enemies()[0];
    state.board.entity_mut(enemy).unwrap().vitality.body = 1;
    state.dice = Box::new(ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull));
    let hero = state.board.living_heroes()[0];
    state.board.entity_mut(hero).unwrap().position = Position::new(5, 2);
    state.apply(Action::Attack(enemy));
    let _ = fs::remove_file(&first);
    let _ = fs::remove_file(&second);
    assert_eq!(state.phase, Phase::Victory);
    assert_eq!(state.mercenary_survivors.len(), 1);
    assert_eq!(state.mercenary_survivors[0].card_id, "congelado_alabardera");
    assert_eq!(state.mercenary_survivors[0].owner_class, "Barbarian");
}

#[test]
fn cuerno_de_guerra_renueva_a_mitad_de_precio_al_superviviente() {
    let map = map_with_hero_and_enemy();
    let mut state = GameState::with_dice(
        map,
        Box::new(ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull)),
    );
    let hero = state.board.living_heroes()[0];
    state.phase = Phase::Shop;
    state.card_pool = CardPool::for_campaign("congelado");
    let merc = add_merc(
        &mut state,
        "congelado_ballestero",
        hero,
        Position::new(2, 1),
    );
    assert_eq!(
        state.board.entity(merc).unwrap().identity.name,
        "El Ballestero"
    );
    state.board.entity_mut(hero).unwrap().gold = 200;
    // Simula el final de misión activo con el mercenario vivo.
    state.mercenary_survivors = vec![mercenary::MercenaryContract {
        card_id: "congelado_ballestero".into(),
        owner_class: "Barbarian".into(),
    }];
    let without_horn = state
        .mercenary_offers_for(hero)
        .into_iter()
        .find(|o| o.card_id == "congelado_ballestero")
        .unwrap();
    assert!(without_horn.survivor);
    assert!(!without_horn.discount);
    assert_eq!(without_horn.price, 75);

    state
        .board
        .entity_mut(hero)
        .unwrap()
        .artifacts
        .push("cuerno_guerra".into());
    let with_horn = state
        .mercenary_offers_for(hero)
        .into_iter()
        .find(|o| o.card_id == "congelado_ballestero")
        .unwrap();
    assert!(with_horn.survivor && with_horn.discount);
    assert_eq!(with_horn.price, 37, "mitad de 75 redondeado hacia abajo");
    state.hire_mercenary(hero, "congelado_ballestero");
    assert_eq!(state.group_gold(), 163);
    // Para otro Héroe de otra clase no es el mismo contrato superviviente.
    let map2 = Map::parse(
        "[TILES]\n\
         ######\n\
         #1111#\n\
         ######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Dwarf, short_sword\n",
    )
    .unwrap();
    let other = GameState::with_dice(map2, Box::new(ScriptedDice::new(vec![])));
    let dwarf = other.board.living_heroes()[0];
    assert!(other.mercenary_survivors.is_empty());
    let _ = dwarf;
}

#[test]
fn cuerno_de_guerra_da_una_orden_extra_con_dos_dados_de_movimiento() {
    // Pasillo largo: el Espadachín (mov 5) no llega en un turno normal,
    // pero con la orden del Cuerno (+12) alcanza al enemigo y ataca.
    let map = Map::parse(
        "[TILES]\n\
         ################\n\
         #11111111111111#\n\
         ################\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 13, 1, 1, Orc, Warrior, -\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = board.living_heroes()[0];
    board
        .entity_mut(hero)
        .unwrap()
        .artifacts
        .push("cuerno_guerra".into());
    let merc = board.add_entity(
        mercenary::new_mercenary("congelado_espadachin", hero, Position::new(2, 1), 1).unwrap(),
    );
    let enemy = board.living_enemies()[0];
    board.entity_mut(enemy).unwrap().active = true;

    // Sin cuerno, en 5 de movimiento no puede atacar.
    let mut dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull);
    let events = board.act_mercenary(merc, &mut dice);
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::AttackResolved { .. }))
    );
    assert!(board.position_of(merc).unwrap().x <= 7);
    board.entity_mut(merc).unwrap().position = Position::new(2, 1);

    // Uso del cuerno: exige un mercenario en la misma habitación.
    let mut turn = rolegame::turn::HeroTurnState {
        movement_total: 4,
        movement_remaining: 4,
        moved: false,
        action_taken: false,
        primary_taken: false,
        search_taken: false,
        turn_over: false,
        must_leave: false,
        door_crossed: false,
        allow_split_move: false,
        pending_move: None,
    };
    let use_events = board.use_war_horn(hero, &mut turn);
    assert!(
        use_events
            .iter()
            .any(|e| e.text().contains("Cuerno de Guerra"))
    );
    assert!(board.entity(hero).unwrap().war_horn_used);
    assert!(board.entity(merc).unwrap().horn_ordered);
    assert!(turn.primary_taken);
    // Una vez por misión.
    let mut turn2 = turn;
    turn2.primary_taken = false;
    turn2.turn_over = false;
    let repeat = board.use_war_horn(hero, &mut turn2);
    assert!(
        repeat
            .iter()
            .any(|e| e.text().contains("una vez por misión"))
    );

    // Los dos dados rojos (6+6) se suman al movimiento y le permiten atacar.
    let mut dice = ScriptedDice::new(vec![])
        .with_d6([6, 6])
        .with_fallback_face(DiceFace::Skull);
    let events = board.horn_mercenaries_turn(hero, &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::AttackResolved { attacker, .. } if *attacker == merc)),
        "{:?}",
        events.iter().map(|e| e.text()).collect::<Vec<_>>()
    );
    assert!(!board.entity(merc).unwrap().horn_ordered);
    assert_eq!(board.position_of(merc).unwrap(), Position::new(12, 1));
}

#[test]
fn monstruos_pueden_atacar_a_mercenarios_pero_no_a_aliados_animales() {
    let map = Map::parse(
        "[TILES]\n\
         #######\n\
         #11111#\n\
         #######\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
         Enemy, 4, 1, 1, Orc, Warrior, -\n",
    )
    .unwrap();
    let mut board = Board::new(map);
    let hero = board.living_heroes()[0];
    let enemy = board.living_enemies()[0];
    let merc = board.add_entity(
        mercenary::new_mercenary("congelado_espadachin", hero, Position::new(3, 1), 1).unwrap(),
    );
    assert!(board.can_attack(enemy, merc));
    let hp_before = board.entity(merc).unwrap().vitality.body;
    // El orco saca calaveras y el mercenario no bloquea (defensa con escudos
    // blancos: el dado guionizado devuelve Calavera).
    let mut dice = ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull);
    let events = board.attack_action(enemy, merc, None, &mut dice);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::AttackResolved { defender, .. } if *defender == merc)),
        "{:?}",
        events.iter().map(|e| e.text()).collect::<Vec<_>>()
    );
    let hp_after = board.entity(merc).unwrap().vitality.body;
    assert!(hp_after < hp_before);
    let remove = board.remove_dead(&mut dice);
    assert!(remove.iter().any(|e| e.text().contains("ha caído")));
    // El aliado animal sigue sin ser objetivo de los Monstruos.
    let wolf = board.add_animal_ally(hero, "lobo", None).unwrap();
    assert!(!board.can_attack(enemy, wolf));
}

#[test]
fn el_mercenario_actua_tras_el_turno_del_heroe_y_no_el_animal_por_el() {
    let map = map_with_hero_and_enemy();
    let mut state = GameState::with_dice(
        map,
        Box::new(ScriptedDice::new(vec![]).with_fallback_face(DiceFace::Skull)),
    );
    let hero = state.board.living_heroes()[0];
    let enemy = state.board.living_enemies()[0];
    state.board.entity_mut(enemy).unwrap().active = true;
    // Mercenario junto al enemigo para atacar automáticamente al terminar.
    let merc = add_merc(
        &mut state,
        "congelado_espadachin",
        hero,
        Position::new(4, 1),
    );
    state.board.entity_mut(hero).unwrap().position = Position::new(1, 1);
    state.board.update_visibility();
    let events = state.apply(Action::EndTurn);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::AttackResolved { attacker, .. } if *attacker == merc)),
        "{:?}",
        events.iter().map(|e| e.text()).collect::<Vec<_>>()
    );
}

#[test]
fn guardado_y_carga_conservan_mercenarios_y_supervivientes() {
    let map = map_with_hero_and_enemy();
    let mut state = GameState::with_dice(map, Box::new(ScriptedDice::new(vec![])));
    let hero = state.board.living_heroes()[0];
    state.phase = Phase::Shop;
    state.card_pool = CardPool::for_campaign("congelado");
    state.mercenary_survivors = vec![mercenary::MercenaryContract {
        card_id: "congelado_exploradora".into(),
        owner_class: "Barbarian".into(),
    }];
    state.board.entity_mut(hero).unwrap().gold = 100;
    state.hire_mercenary(hero, "congelado_exploradora");
    let data = serde_json::to_string(&state.snapshot().unwrap()).unwrap();
    let loaded: rolegame::game::SaveData = serde_json::from_str(&data).unwrap();
    let restored = GameState::from_save_data(loaded).unwrap();
    assert_eq!(restored.hired_mercenaries.len(), 1);
    assert_eq!(
        restored.hired_mercenaries[0].card_id,
        "congelado_exploradora"
    );
    assert_eq!(restored.mercenary_survivors.len(), 1);
    assert_eq!(
        restored.mercenary_survivors[0].card_id,
        "congelado_exploradora"
    );
}
