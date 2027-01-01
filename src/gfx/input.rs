use crate::game::GameState;
use crate::{Action, Direction, Phase};
use macroquad::prelude::*;
use macroquad::ui::root_ui;

use super::map::{BoardLayout, pixel_to_cell};
use super::state::{ControlScheme, InputMode, Modal, UiState};

fn dir_from_key(code: KeyCode, scheme: ControlScheme) -> Option<Direction> {
    let arrows = matches!(scheme, ControlScheme::Both | ControlScheme::Arrows);
    let numpad = matches!(scheme, ControlScheme::Both | ControlScheme::Numpad);
    match code {
        KeyCode::Up if arrows => Some(Direction::North),
        KeyCode::Down if arrows => Some(Direction::South),
        KeyCode::Right if arrows => Some(Direction::East),
        KeyCode::Left if arrows => Some(Direction::West),
        KeyCode::Kp8 if numpad => Some(Direction::North),
        KeyCode::Kp2 if numpad => Some(Direction::South),
        KeyCode::Kp6 if numpad => Some(Direction::East),
        KeyCode::Kp4 if numpad => Some(Direction::West),
        _ => None,
    }
}

fn pressed_direction(scheme: ControlScheme) -> Option<Direction> {
    [
        KeyCode::Up,
        KeyCode::Down,
        KeyCode::Left,
        KeyCode::Right,
        KeyCode::Kp8,
        KeyCode::Kp2,
        KeyCode::Kp4,
        KeyCode::Kp6,
    ]
    .into_iter()
    .find_map(|code| {
        if is_key_pressed(code) {
            dir_from_key(code, scheme)
        } else {
            None
        }
    })
}

/// Traduce el frame actual a como mucho una Action. Los modales bloquean
/// el tablero; Esc siempre cierra el modal y vuelve a modo Mover.
pub fn poll(state: &mut UiState, game: &GameState, layout: &BoardLayout) -> Option<Action> {
    // Hover siempre, salvo sobre la franja superior del HUD para que un clic
    // en placas/botones no se traduzca en una acción sobre el tablero.
    let (mx, my) = mouse_position();
    let in_top_hud = my <= super::toolbar::TOP_H + 34.0;
    state.hover = if in_top_hud {
        None
    } else {
        pixel_to_cell(mx, my, layout, game.board.map.width, game.board.map.height)
    };

    // Click sobre UI de macroquad: lo consume la ventana.
    let ui_captured = root_ui().is_mouse_captured();
    let clicked = is_mouse_button_pressed(MouseButton::Left) && !ui_captured;

    if state.modal != Modal::None {
        if state.modal == Modal::MoveChoice {
            // La barra superior sigue activa para ajustar los dados de movimiento.
            return super::toolbar::poll(game, state);
        }
        // Modales que gestionan su propio input (incluido el cierre) en draw.
        if matches!(
            state.modal,
            Modal::Dice
                | Modal::Notice
                | Modal::Card
                | Modal::ConfirmExit { .. }
                | Modal::Tutorial { .. }
                | Modal::EventChoice
                | Modal::Options
                | Modal::Shop { .. }
                | Modal::Equipment { .. }
                | Modal::Journal
                | Modal::Group { .. }
                | Modal::GameOver
        ) {
            return None;
        }
        if is_key_pressed(KeyCode::Escape) {
            state.close_modal();
        }
        // En modales de dirección, las flechas (o el teclado numérico según
        // el esquema) actúan directamente.
        match state.modal {
            Modal::Jump | Modal::Disarm | Modal::OpenDoor | Modal::CutVines | Modal::Familiar => {
                if let Some(dir) = pressed_direction(state.control_scheme) {
                    let action = match state.modal {
                        Modal::Jump => Action::Jump(dir),
                        Modal::Disarm => Action::Disarm(dir),
                        Modal::CutVines => Action::CutVines(dir),
                        Modal::Familiar => Action::UseFamiliar { dir },
                        _ => Action::OpenDoor(dir),
                    };
                    state.close_modal();
                    return Some(action);
                }
                // Click en casilla adyacente también vale como dirección.
                if clicked && let Some(action) = click_as_direction(state, game) {
                    state.close_modal();
                    return Some(action);
                }
            }
            _ => {}
        }
        return None;
    }

    if is_key_pressed(KeyCode::Escape) {
        state.mode = InputMode::Move;
        state.inspect = None;
        return None;
    }

    // Atajos globales.
    if is_key_pressed(KeyCode::F5) {
        match game.save_to("savegame.json") {
            Ok(()) => state.status = "Partida guardada.".to_string(),
            Err(err) => state.status = format!("No se pudo guardar: {err}"),
        }
        return None;
    }
    if is_key_pressed(KeyCode::Q) {
        state.modal = Modal::ConfirmExit {
            action: super::state::PendingExit::Quit,
        };
        state.modal_guard_until = get_time() + 0.20;
        return None;
    }
    if is_key_pressed(KeyCode::Z)
        && matches!(game.phase, Phase::HeroTurn)
        && state.modal == Modal::None
        && state.dice_queue.is_empty()
        && state.pending.is_empty()
        && !state.enemy_busy()
        && !state.hero_busy()
        && !game.has_pending_enemy_phase()
    {
        state.want_undo = true;
        return None;
    }
    if is_key_pressed(KeyCode::F10) {
        state.modal = Modal::ConfirmExit {
            action: super::state::PendingExit::Menu,
        };
        state.modal_guard_until = get_time() + 0.20;
        return None;
    }
    if is_key_pressed(KeyCode::F6) {
        state.modal = Modal::ConfirmExit {
            action: super::state::PendingExit::Missions,
        };
        state.modal_guard_until = get_time() + 0.20;
        return None;
    }
    if is_key_pressed(KeyCode::F1) {
        state.modal = Modal::Help;
        state.modal_scroll = 0;
        state.modal_guard_until = get_time() + 0.18;
        return None;
    }
    if is_key_pressed(KeyCode::F3) {
        state.modal = Modal::Options;
        state.options_index = 0;
        state.options_scroll = 0;
        state.modal_guard_until = get_time() + 0.18;
        return None;
    }
    if is_key_pressed(KeyCode::F4) {
        state.modal = Modal::Journal;
        state.journal_tab = 0;
        state.journal_scroll = 0;
        state.modal_guard_until = get_time() + 0.18;
        return None;
    }
    if is_key_pressed(KeyCode::F7) {
        state.modal = Modal::DiceHistory;
        state.modal_scroll = 0;
        state.modal_guard_until = get_time() + 0.18;
        return None;
    }
    if game.phase == Phase::Shop {
        if is_key_pressed(KeyCode::P) {
            state.modal = Modal::Group {
                hero: 0,
                item: 0,
                dest: 1,
                gold_step: 10,
                return_shop: true,
                drag: None,
            };
        } else {
            state.modal = Modal::Shop {
                item: 0,
                hero_pos: 0,
                filter: super::state::ShopFilter::All,
                selling: false,
            };
            state.shop_scroll = 0;
            state.modal_guard_until = get_time() + 0.18;
        }
        return None;
    }
    if game.phase != Phase::HeroTurn {
        return None;
    }
    if is_key_pressed(KeyCode::E) {
        state.modal = Modal::Equipment {
            filter: super::state::ItemFilter::All,
        };
        state.sheet_scroll = 0;
        state.modal_guard_until = get_time() + 0.18;
        return None;
    }
    if is_key_pressed(KeyCode::P) {
        state.modal = Modal::Group {
            hero: 0,
            item: 0,
            dest: 1,
            gold_step: 10,
            return_shop: false,
            drag: None,
        };
        return None;
    }

    // Barra superior de acciones (clicks).
    if let Some(action) = super::toolbar::poll(game, state) {
        return Some(action);
    }

    // Flechas o teclado numérico: mueven al héroe directamente (paso) y el
    // cursor le sigue. Click en adyacente también mueve; click lejano solo
    // inspecciona.
    let bw = game.board.map.width as i32;
    let bh = game.board.map.height as i32;
    if let Some(dir) = pressed_direction(state.control_scheme) {
        match dir {
            Direction::East => state.cursor.0 = (state.cursor.0 + 1).min(bw - 1),
            Direction::West => state.cursor.0 = (state.cursor.0 - 1).max(0),
            Direction::South => state.cursor.1 = (state.cursor.1 + 1).min(bh - 1),
            Direction::North => state.cursor.1 = (state.cursor.1 - 1).max(0),
        }
        return step_or_roll(state, game, dir);
    }

    // Acciones directas de héroe.
    if is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter) {
        return Some(Action::EndTurn);
    }
    if is_key_pressed(KeyCode::Backspace) && game.current_hero().is_some_and(|h| h.vanish_active) {
        state.status = "Desaparecer cancelado: vuelves a ser visible.".to_string();
        return Some(Action::CancelVanish);
    }
    if is_key_pressed(KeyCode::L) {
        let has_alchemy = game.current_hero().is_some_and(|h| {
            !h.reagents.is_empty()
                || h.reagent_case_uses > 0
                || h.artifacts.iter().any(|a| a == "cenizas_fenix")
        });
        if has_alchemy {
            state.modal = Modal::Alchemy;
        } else {
            state.status = "No llevas Reactivos ni Estuche de Reactivos.".to_string();
        }
        return None;
    }
    if is_key_pressed(KeyCode::N) {
        let has = game.current_hero().is_some_and(|h| h.smoke_bombs > 0);
        if has {
            state.mode = InputMode::SmokeBomb;
            state.modal = Modal::None;
            state.status = "Bomba de Humo: haz clic en un monstruo adyacente.".to_string();
        } else {
            state.status = "No llevas Bombas de Humo.".to_string();
        }
        return None;
    }
    if is_key_pressed(KeyCode::F) {
        let has = game.current_hero().is_some_and(|h| h.abrojos > 0);
        if has {
            state.mode = InputMode::Abrojos;
            state.modal = Modal::None;
            state.status = "Abrojos: haz clic en una casilla por la que hayas pasado.".to_string();
        } else {
            state.status = "No llevas Abrojos.".to_string();
        }
        return None;
    }
    if is_key_pressed(KeyCode::A) {
        // Atacar: se arma el modo y se pulsa sobre el monstruo. Un clic
        // normal en modo Mover solo consulta la ficha del enemigo.
        state.mode = InputMode::Attack;
        state.modal = Modal::None;
        state.status = "Atacar: haz clic en un enemigo o Hielo Mágico al alcance.".to_string();
        return None;
    }
    if is_key_pressed(KeyCode::C) {
        if let Some(reason) = game.cast_block_reason() {
            state.status = reason;
        } else if game.available_casts().is_empty() {
            state.status =
                "No te quedan hechizos ni pergaminos (C). Las habilidades van con H.".to_string();
        } else {
            state.modal = Modal::SpellList;
        }
        return None;
    }
    if is_key_pressed(KeyCode::H) {
        if let Some(reason) = game.cast_block_reason() {
            state.status = reason;
        } else if game.available_abilities().is_empty() {
            state.status = "Sin habilidades (H). Los hechizos van con C.".to_string();
        } else {
            state.modal = Modal::AbilityList;
        }
        return None;
    }
    // Mover: tira los dados directamente (ventana con la tirada).
    if is_key_pressed(KeyCode::M) {
        if hero_in_trapdoor(game) {
            state.status = "Estás en una trampilla: usa una dirección (flechas o clic adyacente) para intentar trepar (1 Dado de Combate; Escudo Negro).".to_string();
        } else {
            super::toolbar::request_move_roll(game, state);
        }
        return None;
    }
    if is_key_pressed(KeyCode::V) {
        state.modal = Modal::Potion;
        return None;
    }
    if is_key_pressed(KeyCode::B) {
        state.modal = Modal::HolyWater;
        return None;
    }
    if is_key_pressed(KeyCode::S) {
        state.modal = Modal::Search;
        return None;
    }
    if is_key_pressed(KeyCode::Y) {
        let retorno = game
            .current_hero()
            .is_some_and(|h| h.artifacts.iter().any(|a| a == "retorno"));
        if retorno {
            return Some(Action::UseRingOfReturn);
        }
        let raptor = game
            .current_hero()
            .is_some_and(|h| h.artifacts.iter().any(|a| a == "brazalete_raptor"));
        if raptor {
            return Some(Action::SummonRaptor);
        }
        if let Some(hero) = game.current_hero() {
            let tiene_monstruos = !game.board.visible_enemies(hero.id).is_empty();
            if tiene_monstruos
                && hero.artifacts.iter().any(|a| a == "vara_telekinesis")
                && !hero.telekinesis_used
            {
                state.modal = Modal::ArtifactTarget {
                    kind: super::state::ArtifactTargetKind::Telekinesis,
                };
                return None;
            }
            if tiene_monstruos
                && hero.artifacts.iter().any(|a| a == "dedo_con_anillo")
                && !hero.dedo_anillo_used
            {
                state.modal = Modal::ArtifactTarget {
                    kind: super::state::ArtifactTargetKind::DedoAnillo,
                };
                return None;
            }
        }
        if game
            .current_hero()
            .is_some_and(|h| h.artifacts.iter().any(|a| a == "familiar_mago"))
        {
            state.modal = Modal::Familiar;
            state.status =
                "Familiar de Mago: elige la dirección de una puerta cerrada.".to_string();
            return None;
        }
        let tomo = game.current_hero().is_some_and(|h| {
            h.artifacts.iter().any(|a| a == "tomo_hechicero")
                && !h.tome_used
                && !h.spells.is_empty()
                && h.spell_used.iter().any(|u| *u)
        });
        if tomo {
            return Some(Action::UseWizardTome);
        }
        if let Some(hero) = game.current_hero()
            && hero.artifacts.iter().any(|a| a == "polvo_desaparicion")
            && !hero.dust_next_turn
        {
            return Some(Action::UseDisappearanceDust { target: hero.id });
        }
        let brazalete = game.current_hero().is_some_and(|h| {
            h.artifacts.iter().any(|a| a == "brazalete_curacion")
                && !h.healing_bracelet_used
                && h.vitality.body < h.vitality.max_body
        });
        if brazalete {
            return Some(Action::UseHealingBracelet);
        }
        let mascara = game.current_hero().is_some_and(|h| {
            h.artifacts.iter().any(|a| a == "mascara_sagrada") && !h.sacred_mask_used
        });
        if mascara {
            return Some(Action::UseSacredMask);
        }
        let manto = game.current_hero().is_some_and(|h| {
            h.artifacts.iter().any(|a| a == "manto_sombras") && !h.shadow_cloak_used
        });
        if manto {
            return Some(Action::UseShadowCloak);
        }
        let cuerno = game
            .current_hero()
            .is_some_and(|h| h.artifacts.iter().any(|a| a == "cuerno_guerra") && !h.war_horn_used);
        if cuerno {
            return Some(Action::UseWarHorn);
        }
        state.status = "No llevas un artefacto activable (Y).".to_string();
        return None;
    }
    if is_key_pressed(KeyCode::G) {
        return Some(Action::PickUp);
    }
    if is_key_pressed(KeyCode::K) {
        return Some(Action::UseObjective);
    }
    if is_key_pressed(KeyCode::I) {
        let hero = game.current_hero()?;
        if hero.stimulant_salts == 0 {
            state.status = "No tienes Frasco de Sales Estimulantes.".to_string();
            return None;
        }
        let ally = game
            .board
            .entities
            .iter()
            .find(|e| {
                e.is_hero()
                    && e.id != hero.id
                    && e.is_alive()
                    && e.is_paralyzed_or_stunned()
                    && hero.position.is_orthogonal_adjacent(&e.position)
            })
            .map(|e| e.id);
        return Some(Action::UseSalts { target: ally });
    }
    if is_key_pressed(KeyCode::T) {
        return Some(Action::SearchTreasure);
    }
    if is_key_pressed(KeyCode::U) {
        return Some(Action::SearchSecretDoors);
    }
    if is_key_pressed(KeyCode::R) {
        return Some(Action::SearchTraps);
    }
    if is_key_pressed(KeyCode::D) {
        state.mode = InputMode::Disarm;
        state.modal = Modal::Disarm;
        return None;
    }
    if is_key_pressed(KeyCode::X) {
        let tangled = game.current_hero().is_some_and(|h| h.tangled);
        if tangled {
            return Some(Action::BreakFree);
        }
        state.mode = InputMode::CutVines;
        state.modal = Modal::CutVines;
        return None;
    }
    if is_key_pressed(KeyCode::J) {
        state.mode = InputMode::Jump;
        state.modal = Modal::Jump;
        return None;
    }
    if is_key_pressed(KeyCode::O) {
        state.mode = InputMode::OpenDoor;
        state.modal = Modal::OpenDoor;
        return None;
    }

    // Arrastre del héroe: primero (consume la pulsación si empieza en el
    // héroe); si no hay arrastre, clic normal.
    drag_poll(state, game, clicked);
    if clicked && state.drag_path.is_empty() {
        return click_action(state, game);
    }
    None
}

/// Camino arrastrado con el ratón desde la casilla del héroe.
fn drag_poll(state: &mut UiState, game: &GameState, clicked: bool) {
    if game.phase != Phase::HeroTurn || state.modal != Modal::None || !state.dice_queue.is_empty() {
        state.drag_path.clear();
        return;
    }
    let Some(hero) = game.current_hero() else {
        state.drag_path.clear();
        return;
    };
    let here = (hero.position.x, hero.position.y);
    if clicked && state.hover == Some(here) {
        state.drag_path = vec![here];
        state.inspect = None;
        return;
    }
    if state.drag_path.is_empty() {
        return;
    }
    if is_mouse_button_down(MouseButton::Left) {
        let Some(&last) = state.drag_path.last() else {
            return;
        };
        let Some(cell) = state.hover else {
            return;
        };
        if cell == last {
            return;
        }
        // Retroceder sobre el camino lo acorta.
        if state.drag_path.len() >= 2 && state.drag_path[state.drag_path.len() - 2] == cell {
            state.drag_path.pop();
            return;
        }
        let adjacent = (cell.0 - last.0).abs() + (cell.1 - last.1).abs() == 1;
        if !adjacent || state.drag_path.contains(&cell) {
            return;
        }
        let cap = if game.turn.pending_move.is_some() {
            13 // 12 pasos máx. sin tirar (el motor corta al agotarse)
        } else {
            game.turn.movement_remaining.max(1) as usize + 1
        };
        if state.drag_path.len() < cap {
            state.drag_path.push(cell);
        }
        return;
    }
    // Soltado: si hay que tirar primero, el camino espera a la bandeja
    // (al darle a OK el héroe lo anda); si son los 8, anda directo.
    let path = std::mem::take(&mut state.drag_path);
    if path.len() > 1 {
        let mut steps = Vec::new();
        for w in path.windows(2) {
            let dx = w[1].0 - w[0].0;
            let dy = w[1].1 - w[0].1;
            match (dx, dy) {
                (1, 0) => steps.push(Action::Step(Direction::East)),
                (-1, 0) => steps.push(Action::Step(Direction::West)),
                (0, 1) => steps.push(Action::Step(Direction::South)),
                (0, -1) => steps.push(Action::Step(Direction::North)),
                _ => continue,
            }
        }
        let available = game.movement_preview_steps() as usize;
        let auto_eight =
            matches!(game.turn.pending_move, Some(2)) && !game.board.has_visible_enemies();
        // Al gastar (o superar) el mínimo gratis hay que tirar; si el
        // jugador suelta justo en el límite también se le ofrece la tirada.
        let needs_more = game.turn.pending_move.is_some()
            && !auto_eight
            && available > 0
            && steps.len() >= available;
        if !game.turn.must_leave && !hero_in_trapdoor(game) && (needs_roll(game) || needs_more) {
            state.pending_drag = steps;
            super::toolbar::request_move_roll(game, state);
        } else {
            for a in steps {
                state.push(a);
            }
        }
    }
}

/// ¿El héroe activo está sobre una trampilla y debe intentar trepar?
fn hero_in_trapdoor(game: &GameState) -> bool {
    game.current_hero().is_some_and(|h| h.in_trapdoor)
}

/// Hay que tirar para seguir: ya se gastó el mínimo gratis y aún queda
/// tirada pendiente. El caso de 8 sin enemigos no pide dados.
fn needs_roll(game: &GameState) -> bool {
    match game.turn.pending_move {
        Some(2) if !game.board.has_visible_enemies() => false,
        Some(_) => game.turn.movement_remaining == 0,
        None => false,
    }
}

/// Paso con flechas: anda el mínimo gratis; al agotarlo, abre la bandeja
/// para tirar y seguir moviendo.
fn step_or_roll(state: &mut UiState, game: &GameState, dir: Direction) -> Option<Action> {
    if !game.turn.must_leave && !hero_in_trapdoor(game) && needs_roll(game) {
        if let Some(hero) = game.current_hero() {
            state.cursor = (
                hero.position.x + dir.delta().0,
                hero.position.y + dir.delta().1,
            );
        }
        super::toolbar::request_move_roll(game, state);
        return None;
    }
    step_hero(state, game, dir)
}

/// Paso directo del héroe con las flechas; el cursor le sigue.
/// (El motor valida; si está bloqueado llega como Event::Blocked.)
fn step_hero(state: &mut UiState, game: &GameState, dir: Direction) -> Option<Action> {
    if game.phase != Phase::HeroTurn || game.current_hero().is_none() {
        return None;
    }
    if let Some(hero) = game.current_hero() {
        state.cursor = (
            hero.position.x + dir.delta().0,
            hero.position.y + dir.delta().1,
        );
    }
    Some(Action::Step(dir))
}

/// Click en casilla adyacente al héroe → dirección (para modales J/D/O).
fn click_as_direction(state: &UiState, game: &GameState) -> Option<Action> {
    let hero = game.current_hero()?;
    let (mx, my) = mouse_position();
    let _ = (mx, my);
    let (cx, cy) = state.hover?;
    let dir = match (cx - hero.position.x, cy - hero.position.y) {
        (1, 0) => Direction::East,
        (-1, 0) => Direction::West,
        (0, 1) => Direction::South,
        (0, -1) => Direction::North,
        _ => return None,
    };
    Some(match state.modal {
        Modal::Jump => Action::Jump(dir),
        Modal::Disarm => Action::Disarm(dir),
        Modal::CutVines => Action::CutVines(dir),
        Modal::Familiar => Action::UseFamiliar { dir },
        _ => Action::OpenDoor(dir),
    })
}

/// Acciones disponibles al pulsar una trampa descubierta adyacente.
pub(super) struct TrapActions {
    pub title: String,
    pub options: Vec<(String, crate::Action)>,
}

/// Describe las opciones (desactivar y/o saltar) de la trampa adyacente en
/// `dir`. Devuelve `None` si en esa casilla no hay una trampa descubierta.
pub(super) fn trap_actions(game: &GameState, dir: Direction) -> Option<TrapActions> {
    let hero = game.current_hero()?;
    let (dx, dy) = dir.delta();
    let x = hero.position.x + dx;
    let y = hero.position.y + dy;
    let can_disarm = hero.identity.can_always_disarm || hero.has_tools;

    // Trampa de mueble descubierta: solo se desactiva desde la casilla
    // adyacente (no se puede saltar dentro del mueble).
    if let Some((index, trap)) = game.board.furniture_trap_at(x, y)
        && trap.discovered
    {
        let furniture_name = game
            .board
            .map
            .furniture
            .get(index)
            .map(|f| f.name.clone())
            .unwrap_or_else(|| "mueble".to_string());
        let mut options = Vec::new();
        if can_disarm {
            options.push((
                format!("Desactivar la trampa del {furniture_name} (tirar dado)"),
                crate::Action::Disarm(dir),
            ));
        }
        options.push((
            format!("Activar la trampa del {furniture_name} (provocar el mecanismo)"),
            crate::Action::TriggerTrap(dir),
        ));
        let hint = if can_disarm {
            ""
        } else {
            " · sin herramientas: solo activar"
        };
        return Some(TrapActions {
            title: format!("Trampa en {furniture_name}: {}{hint}", trap.name),
            options,
        });
    }

    let kind = match game.board.map.tile_at(x, y) {
        Some(crate::map::Tile::Trap {
            kind,
            discovered: true,
            active: true,
            ..
        }) => Some(*kind),
        Some(crate::map::Tile::Pit {
            discovered: true,
            active: true,
            ..
        }) => Some(crate::map::TrapType::Pit),
        _ => None,
    }?;

    let mut options = Vec::new();
    if can_disarm && kind != crate::map::TrapType::MovingBlock {
        options.push((
            "Desactivar la trampa (gastar acción y movimiento)".to_string(),
            crate::Action::Disarm(dir),
        ));
    }
    options.push((
        "Saltar la trampa (2 casillas de movimiento)".to_string(),
        crate::Action::Jump(dir),
    ));
    options.push((
        "Activar la trampa (entrar en la casilla)".to_string(),
        crate::Action::Step(dir),
    ));
    let hint = if can_disarm {
        "desactivar, saltar o activar"
    } else {
        "sin herramientas: saltar o activar"
    };
    Some(TrapActions {
        title: format!(
            "Trampa descubierta: {} · {hint}",
            crate::game::event::trap_name(kind)
        ),
        options,
    })
}

/// Click según InputMode.
fn click_action(state: &mut UiState, game: &GameState) -> Option<Action> {
    let hero = game.current_hero()?;
    let (cx, cy) = state.hover?;
    let here = hero.position;
    let adjacent = (cx - here.x, cy - here.y);
    let dir = match adjacent {
        (1, 0) => Some(Direction::East),
        (-1, 0) => Some(Direction::West),
        (0, 1) => Some(Direction::South),
        (0, -1) => Some(Direction::North),
        _ => None,
    };
    match state.mode {
        InputMode::Move => {
            // Clic en un enemigo/aliado/PNJ visible = fijar su ficha. No es
            // un ataque: para atacar hay que pulsar A y hacer clic en el
            // objetivo (así se puede consultar sin gastar la acción).
            if let Some(entity) = game.board.entity_at(cx, cy)
                && game.board.map.is_visible(cx, cy)
                && (entity.is_ally() || entity.is_npc() || (entity.is_enemy() && entity.active))
            {
                if state.inspect == Some(entity.id) {
                    state.inspect = None;
                    state.status = "Ficha cerrada.".to_string();
                } else {
                    state.inspect = Some(entity.id);
                    let can_attack = game.valid_attack_targets().contains(&entity.id);
                    state.status = if can_attack {
                        format!(
                            "Ficha de {}. Pulsa A y haz clic para atacar.",
                            entity.name()
                        )
                    } else {
                        format!("Ficha de {}.", entity.name())
                    };
                }
                return None;
            }
            state.inspect = None;
            // Si hay una trampa descubierta adyacente, preguntar qué hacer
            // (desactivarla si hay herramientas o saltarla) en vez de pisarla.
            if let Some(dir) = dir
                && let Some(actions) = trap_actions(game, dir)
            {
                state.cursor = (cx, cy);
                if actions.options.is_empty() {
                    state.status = actions.title;
                    return None;
                }
                state.modal = Modal::TrapChoice { dir };
                state.modal_index = 0;
                state.modal_scroll = 0;
                return None;
            }
            // Click en adyacente = paso; en otra parte = mover cursor.
            if let Some(dir) = dir {
                state.cursor = (cx, cy);
                if !game.turn.must_leave && !hero_in_trapdoor(game) && needs_roll(game) {
                    super::toolbar::request_move_roll(game, state);
                    return None;
                }
                Some(Action::Step(dir))
            } else {
                state.cursor = (cx, cy);
                None
            }
        }
        InputMode::Attack => {
            if let Some(entity) = game.board.entity_at(cx, cy)
                && game.valid_attack_targets().contains(&entity.id)
            {
                state.close_modal();
                return Some(Action::Attack(entity.id));
            }
            if game.board.can_attack_ice(hero.id, cx, cy) {
                state.close_modal();
                return Some(Action::AttackIce { x: cx, y: cy });
            }
            state.status = "Objetivo no válido.".to_string();
            None
        }
        InputMode::Spell(kind, spell) => {
            if let Some(entity) = game.board.entity_at(cx, cy)
                && game.valid_cast_targets(kind, spell).contains(&entity.id)
            {
                state.close_modal();
                return match kind {
                    crate::game::CastKind::Spell => Some(Action::Cast {
                        spell,
                        target: Some(entity.id),
                    }),
                    crate::game::CastKind::Scroll => Some(Action::CastScroll {
                        scroll: spell,
                        target: Some(entity.id),
                    }),
                };
            }
            // Click en uno mismo (casilla del héroe) para autocuración.
            if (cx, cy) == (here.x, here.y) {
                state.close_modal();
                return match kind {
                    crate::game::CastKind::Spell => Some(Action::Cast {
                        spell,
                        target: Some(hero.id),
                    }),
                    crate::game::CastKind::Scroll => Some(Action::CastScroll {
                        scroll: spell,
                        target: Some(hero.id),
                    }),
                };
            }
            state.status = "Objetivo no válido.".to_string();
            None
        }
        InputMode::SmokeBomb => {
            if hero.smoke_bombs == 0 {
                state.mode = InputMode::Move;
                state.status = "No llevas Bombas de Humo.".to_string();
                return None;
            }
            let target_pos = crate::entity::Position::new(cx, cy);
            let valid = game.board.entity_at(cx, cy).is_some_and(|e| {
                e.is_enemy()
                    && e.is_alive()
                    && hero.position.is_orthogonal_adjacent(&target_pos)
                    && !e.smoked
            });
            if valid && let Some(target) = game.board.entity_at(cx, cy) {
                state.mode = InputMode::Move;
                state.status = "Bomba de Humo lanzada.".to_string();
                return Some(Action::UseSmokeBomb { target: target.id });
            }
            state.status =
                "Elige un monstruo adyacente que no esté ya envuelto en humo.".to_string();
            None
        }
        InputMode::Abrojos => {
            if hero.abrojos == 0 {
                state.mode = InputMode::Move;
                state.status = "No llevas Abrojos.".to_string();
                return None;
            }
            let target = crate::entity::Position::new(cx, cy);
            if (hero.passed_squares.contains(&target) || hero.position == target)
                && !game.board.abrojos_at(target)
            {
                state.mode = InputMode::Move;
                state.status = "Abrojos colocados.".to_string();
                return Some(Action::UseAbrojos { target });
            }
            state.status = "Elige una casilla por la que hayas pasado y sin Abrojos.".to_string();
            None
        }
        InputMode::Disarm | InputMode::OpenDoor | InputMode::Jump | InputMode::CutVines => {
            // Estos modos usan modal + flechas; el click solo mueve el cursor.
            state.cursor = (cx, cy);
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dice::ScriptedDice;
    use crate::game::GameState;
    use crate::map::{Map, Tile};

    fn game_with(map: Map) -> GameState {
        GameState::with_dice(map, Box::new(ScriptedDice::new(vec![])))
    }

    #[test]
    fn click_on_adjacent_discovered_trap_offers_disarm_and_jump() {
        let map = Map::parse(
            "[TILES]\n\
             #######\n\
             #1^111#\n\
             #######\n\
             [ENTITIES]\n\
             Hero, 1, 1, 1, Human, Barbarian, broad_sword",
        )
        .unwrap();
        let mut game = game_with(map);
        if let Some(Tile::Trap { discovered, .. }) = game.board.map.tile_at_mut(2, 1) {
            *discovered = true;
        }
        assert!(
            game.turn.can_take_action(),
            "el turno del héroe está activo"
        );

        // Sin herramientas: saltar o activarla voluntariamente (pisarla).
        let actions = trap_actions(&game, Direction::East).expect("trampa adyacente");
        assert!(
            actions
                .options
                .iter()
                .any(|(_, a)| matches!(a, Action::Jump(Direction::East)))
        );
        assert!(
            actions
                .options
                .iter()
                .any(|(_, a)| matches!(a, Action::Step(Direction::East)))
        );
        assert!(
            !actions
                .options
                .iter()
                .any(|(_, a)| matches!(a, Action::Disarm(_)))
        );
        assert!(
            actions.title.contains("saltar o activar"),
            "{}",
            actions.title
        );

        // Con herramientas: desactivar y saltar.
        let hero = game.current_hero_id().expect("héroe activo");
        game.board.entity_mut(hero).unwrap().has_tools = true;
        let actions = trap_actions(&game, Direction::East).expect("trampa adyacente");
        assert!(
            actions
                .options
                .iter()
                .any(|(_, a)| matches!(a, Action::Disarm(Direction::East)))
        );
        assert!(
            actions
                .options
                .iter()
                .any(|(_, a)| matches!(a, Action::Jump(Direction::East)))
        );
        assert!(
            actions
                .options
                .iter()
                .any(|(_, a)| matches!(a, Action::Step(Direction::East)))
        );

        // En otra dirección o si la trampa no está descubierta, no hay menú.
        assert!(trap_actions(&game, Direction::West).is_none());
        if let Some(Tile::Trap { discovered, .. }) = game.board.map.tile_at_mut(2, 1) {
            *discovered = false;
        }
        assert!(trap_actions(&game, Direction::East).is_none());
    }

    #[test]
    fn click_on_adjacent_furniture_trap_requires_tools_to_disarm() {
        let map = Map::parse(
            "[TILES]\n\
             #######\n\
             #11111#\n\
             #######\n\
             [ENTITIES]\n\
             Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
             Furniture, 2, 1, 1, Armero, A, 3, 1, false, Dardo de pared:1",
        )
        .unwrap();
        let mut game = game_with(map);
        if let Some(trap) = game.board.map.furniture[0].trap.as_mut() {
            trap.discovered = true;
        }

        // Sin herramientas solo se puede activar voluntariamente.
        let actions = trap_actions(&game, Direction::East).expect("trampa de mueble");
        assert_eq!(actions.options.len(), 1);
        assert!(matches!(
            actions.options[0].1,
            Action::TriggerTrap(Direction::East)
        ));
        assert!(actions.title.contains("solo activar"), "{}", actions.title);

        // Con herramientas se desactiva o se activa (no se salta).
        let hero = game.current_hero_id().unwrap();
        game.board.entity_mut(hero).unwrap().has_tools = true;
        let actions = trap_actions(&game, Direction::East).expect("trampa de mueble");
        assert_eq!(actions.options.len(), 2);
        assert!(
            actions
                .options
                .iter()
                .any(|(_, a)| matches!(a, Action::Disarm(Direction::East)))
        );
        assert!(
            actions
                .options
                .iter()
                .any(|(_, a)| matches!(a, Action::TriggerTrap(Direction::East)))
        );
        assert!(actions.title.contains("Armero"), "{}", actions.title);
    }
}
