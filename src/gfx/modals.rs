use crate::entity::shared::SpellEffect;
use crate::game::{CastKind, GameState, Phase};
use macroquad::prelude::*;

use super::assets::Assets;
use super::state::{
    DiceFaceView, DuelInfo, DuelSide, InputMode, LightPickerState, Modal, RestorePickerState,
    UiState,
};

fn cast_effect(game: &GameState, kind: CastKind, index: usize) -> Option<SpellEffect> {
    let hero = game.board.entity(game.current_hero_id()?)?;
    match kind {
        CastKind::Spell => hero.spells.get(index).map(|s| s.effect),
        CastKind::Scroll => hero
            .scrolls
            .get(index)
            .and_then(|name| crate::entity::shared::spell::by_name(name))
            .map(|s| s.effect),
    }
}

/// Confirma la tirada de movimiento: adopta las caras y, si el camino se
/// arrastró antes de tirar, el héroe lo anda justo después.
fn commit_move_roll(ui: &mut UiState, faces: Vec<u8>) {
    ui.push(crate::Action::RollMove { faces });
    let drag = std::mem::take(&mut ui.pending_drag);
    for action in drag {
        ui.push(action);
    }
    ui.move_tray = None;
    ui.close_modal();
}

pub fn draw(game: &mut GameState, ui: &mut UiState, assets: &Assets) {
    match ui.modal {
        Modal::None => {}
        Modal::Dice => {
            draw_dice_tray(game, ui, assets);
        }
        Modal::SpellList => {
            let spells = game.available_casts();
            let names: Vec<String> = spells
                .iter()
                .map(|(_, _, name, desc)| format!("{name} — {desc}"))
                .collect();
            let mut picked: Option<usize> = None;
            modal_list(
                ui,
                "Hechizo o pergamino (luego elige objetivo)",
                &names,
                |_ui, i| {
                    picked = Some(i);
                },
            );
            // modal_list cierra al elegir; reabrimos como objetivo si hubo pick.
            if ui.modal == Modal::None
                && let Some(i) = picked
                && let Some((kind, spell, _, _)) = spells.get(i)
            {
                ui.modal = Modal::SpellTarget {
                    kind: *kind,
                    spell: *spell,
                };
                ui.mode = InputMode::Spell(*kind, *spell);
            }
        }
        Modal::SpellTarget { kind, spell } => {
            // El Hada (Druida) pide elegir entre curar 2 PC a un Héroe o Buscar.
            if kind == CastKind::Spell
                && matches!(
                    cast_effect(game, kind, spell),
                    Some(SpellEffect::FairyReveal)
                )
            {
                let mut options: Vec<(String, crate::game::event::FairyAction)> = vec![(
                    "Buscar (revelar trampas y puertas secretas visibles)".to_string(),
                    crate::game::event::FairyAction::Search,
                )];
                for id in game.board.living_heroes() {
                    if let Some(entity) = game.board.entity(id) {
                        options.push((
                            format!(
                                "Restaurar 2 PC a {} (Cuerpo {}/{})",
                                entity.name(),
                                entity.vitality.body,
                                entity.vitality.max_body
                            ),
                            crate::game::event::FairyAction::Heal(id),
                        ));
                    }
                }
                let names: Vec<String> = options.iter().map(|(name, _)| name.clone()).collect();
                let mut picked: Option<usize> = None;
                modal_list(ui, "Hada — elige una opción", &names, |_ui, i| {
                    picked = Some(i);
                });
                if ui.modal == Modal::None
                    && let Some(i) = picked
                    && let Some((_, action)) = options.get(i)
                {
                    ui.push(crate::Action::CastFairy {
                        spell,
                        action: *action,
                    });
                }
                return;
            }
            // Las plegarias que piden decisiones adicionales abren su propio
            // selector en lugar de la lista de un solo objetivo.
            if kind == CastKind::Spell {
                match cast_effect(game, kind, spell) {
                    Some(SpellEffect::PrayerLight) => {
                        let targets: Vec<(crate::entity::EntityId, String)> = game
                            .valid_cast_targets(kind, spell)
                            .into_iter()
                            .filter_map(|id| {
                                game.board.entity(id).map(|e| (id, e.name().to_string()))
                            })
                            .collect();
                        if targets.is_empty() {
                            ui.status =
                                "No hay enemigos visibles para Luz purificadora.".to_string();
                            ui.close_modal();
                            return;
                        }
                        let alloc = vec![0u8; targets.len()];
                        ui.light_picker = Some(LightPickerState {
                            spell,
                            targets,
                            alloc,
                            row: 0,
                        });
                        ui.modal = Modal::PrayerLight;
                        ui.modal_index = 0;
                        ui.modal_scroll = 0;
                        return;
                    }
                    Some(SpellEffect::PrayerRestore) => {
                        let Some(hero_id) = game.current_hero_id() else {
                            ui.close_modal();
                            return;
                        };
                        let mut heroes = Vec::new();
                        let mut mind = Vec::new();
                        for ally in game.board.prayer_restore_allies(hero_id) {
                            let Some(entity) = game.board.entity(ally) else {
                                continue;
                            };
                            let body_missing = entity.vitality.body < entity.vitality.max_body;
                            let mind_missing = entity.vitality.mind < entity.vitality.max_mind;
                            if !body_missing && !mind_missing {
                                continue;
                            }
                            heroes.push((ally, entity.name().to_string()));
                            mind.push(!body_missing && mind_missing);
                        }
                        if heroes.is_empty() {
                            ui.status = "Ningún héroe de tu habitación o pasillo tiene puntos que recuperar."
                                .to_string();
                            ui.close_modal();
                            return;
                        }
                        ui.restore_picker = Some(RestorePickerState {
                            spell,
                            heroes,
                            mind,
                            row: 0,
                        });
                        ui.modal = Modal::PrayerRestore;
                        ui.modal_index = 0;
                        ui.modal_scroll = 0;
                        return;
                    }
                    _ => {}
                }
            }
            let targets = game.valid_cast_targets(kind, spell);
            let mut names: Vec<String> = targets
                .iter()
                .filter_map(|id| game.board.entity(*id).map(|e| e.name().to_string()))
                .collect();
            let entity_count = names.len();
            let doors = game.genie_door_targets(kind, spell);
            for (_, _, _, label) in &doors {
                names.push(label.clone());
            }
            let title = match kind {
                CastKind::Spell => "Objetivo del hechizo (C)",
                CastKind::Scroll => "Objetivo del pergamino (C)",
            };
            modal_list(ui, title, &names, |ui, i| {
                if i < entity_count {
                    let target = targets[i];
                    match kind {
                        CastKind::Spell => ui.push(crate::Action::Cast {
                            spell,
                            target: Some(target),
                        }),
                        CastKind::Scroll => ui.push(crate::Action::CastScroll {
                            scroll: spell,
                            target: Some(target),
                        }),
                    }
                } else if let Some((x, y, dir, _)) = doors.get(i - entity_count) {
                    ui.push(crate::Action::CastGenieDoor {
                        x: *x,
                        y: *y,
                        dir: *dir,
                    });
                }
            });
        }
        Modal::PrayerLight => {
            draw_prayer_light(ui);
        }
        Modal::PrayerRestore => {
            draw_prayer_restore(game, ui);
        }
        Modal::AbilityList => {
            let abilities = game.available_abilities();
            if abilities.is_empty() {
                let lines = game.passive_ability_lines();
                if lines.is_empty() {
                    ui.status = "No tienes habilidades disponibles.".to_string();
                    ui.close_modal();
                } else {
                    let title = format!(
                        "Habilidades de {}",
                        game.current_hero()
                            .map(|h| h.name().to_string())
                            .unwrap_or_default()
                    );
                    if super::menu::message_modal(ui, &title, &lines, "Cerrar (Esc)") {
                        ui.close_modal();
                    }
                }
                return;
            }
            let names: Vec<String> = abilities
                .iter()
                .map(|(_, name, desc)| format!("{name} — {desc}"))
                .collect();
            let mut picked: Option<usize> = None;
            modal_list(ui, "Habilidad (luego elige objetivo)", &names, |_ui, i| {
                picked = Some(i);
            });
            if ui.modal == Modal::None
                && let Some(i) = picked
                && let Some((spell, _, _)) = abilities.get(i)
            {
                ui.modal = Modal::AbilityTarget { spell: *spell };
                ui.mode = InputMode::Spell(crate::game::CastKind::Spell, *spell);
            }
        }
        Modal::AbilityTarget { spell } => {
            let targets = game.valid_ability_targets(spell);
            let names: Vec<String> = targets
                .iter()
                .filter_map(|id| game.board.entity(*id).map(|e| e.name().to_string()))
                .collect();
            modal_list(ui, "Objetivo de la habilidad (H)", &names, |ui, i| {
                if game.valid_ability_targets(spell).get(i).copied().is_some() {
                    let target = game.valid_ability_targets(spell)[i];
                    ui.push(crate::Action::Cast {
                        spell,
                        target: Some(target),
                    });
                }
            });
        }
        Modal::Equipment { .. } => {
            draw_character_sheet(game, ui, assets);
        }
        Modal::Potion => {
            draw_potions(game, ui);
        }
        Modal::Alchemy => {
            draw_alchemy(game, ui);
        }
        Modal::ArtifactTarget { kind } => {
            draw_artifact_target(game, ui, kind);
        }
        Modal::HolyWater => {
            holy_water_modal(game, ui);
        }
        Modal::Search => {
            let mut options: Vec<(String, crate::Action)> = vec![
                ("Tesoro".to_string(), crate::Action::SearchTreasure),
                (
                    "Puertas secretas".to_string(),
                    crate::Action::SearchSecretDoors,
                ),
                ("Trampas".to_string(), crate::Action::SearchTraps),
            ];
            if let Some(hero) = game.current_hero() {
                let room = game.board.map.room_id_at(hero.position.x, hero.position.y);
                if game.board.room_has_pool(room) && hero.vitality.body < hero.vitality.max_body {
                    options.push((
                        "Estanque: recuperar 1 PC (en vez de tesoro)".to_string(),
                        crate::Action::SearchTreasurePool,
                    ));
                }
                if let Some(id) = game.current_hero_id()
                    && game.board.hero_adjacent_to_sacred_pool(id)
                {
                    options.push((
                        "Beber del Estanque Sagrado".to_string(),
                        crate::Action::DrinkPool,
                    ));
                }
            }
            let names: Vec<String> = options.iter().map(|(label, _)| label.clone()).collect();
            modal_list(ui, "Buscar (consume acción)", &names, |ui, i| {
                if let Some((_, action)) = options.get(i) {
                    ui.push(action.clone());
                }
            });
        }
        Modal::TrapChoice { dir } => {
            let Some(actions) = super::input::trap_actions(game, dir) else {
                ui.close_modal();
                return;
            };
            if actions.options.is_empty() {
                ui.close_modal();
                ui.status = actions.title;
                return;
            }
            let names: Vec<String> = actions
                .options
                .iter()
                .map(|(label, _)| label.clone())
                .collect();
            let title = actions.title;
            let options = actions.options;
            modal_list(ui, &title, &names, |ui, i| {
                if let Some((_, action)) = options.get(i) {
                    ui.push(action.clone());
                }
            });
        }
        Modal::Jump | Modal::Disarm | Modal::OpenDoor | Modal::CutVines | Modal::Familiar => {
            let title = match ui.modal {
                Modal::Jump => "Saltar: elige dirección (flechas)",
                Modal::Disarm => "Desactivar: elige dirección (flechas)",
                Modal::CutVines => "Cortar enredaderas: elige dirección (flechas)",
                Modal::Familiar => "Familiar de Mago: elige puerta cerrada (flechas)",
                _ => "Abrir puerta: elige dirección (flechas)",
            };
            super::menu::message_modal(ui, "Dirección", &[title.to_string()], "Cancelar (Esc)");
        }
        Modal::MoveChoice => {
            let title = game
                .current_hero()
                .map(|h| format!("Movimiento de {}", h.name()))
                .unwrap_or_else(|| "Movimiento".to_string());
            let now = get_time();
            let rolling = ui.move_tray.as_ref().is_some_and(|t| t.rolling);
            let landed = ui
                .move_tray
                .as_ref()
                .is_some_and(|t| t.rolling && now >= t.land_at);
            let land_at = ui.move_tray.as_ref().map(|t| t.land_at).unwrap_or(now);
            let faces = ui
                .move_tray
                .as_ref()
                .map(|t| t.faces.clone())
                .unwrap_or_default();
            let n = faces.len().max(1);
            let die = if n > 6 { 48.0 } else { 62.0 };
            let per_row = 4usize;
            let rows = n.div_ceil(per_row).max(1);
            let w = 560.0_f32.min(screen_width() - 40.0);
            const TOP_PAD: f32 = 16.0;
            const TRAY_PAD: f32 = 12.0;
            const DICE_GAP: f32 = 14.0;
            const OK_H: f32 = 46.0;
            const OK_GAP: f32 = 10.0;
            const HINT_H: f32 = 18.0;
            let grid_h = rows as f32 * (die + 10.0) - 10.0;
            let tray_h = TRAY_PAD * 2.0 + grid_h;
            let body_h = TOP_PAD + tray_h + DICE_GAP + OK_H + OK_GAP + HINT_H;
            let h = (body_h + 66.0).clamp(180.0, screen_height() - 60.0);
            let area = super::menu::modal_frame(&title, w, h);
            let mouse = mouse_position();
            let mp = vec2(mouse.0, mouse.1);
            let clicked = is_mouse_button_pressed(MouseButton::Left);
            let mut commit = false;

            let tray_rect = Rect::new(area.x + 8.0, area.y + TOP_PAD, area.w - 16.0, tray_h);
            draw_felt_tray(tray_rect);
            let per = n.min(per_row);
            let row_w = per as f32 * (die + 10.0) - 10.0;
            let sx = area.x + (area.w - row_w) / 2.0;
            let grid_y = tray_rect.y + TRAY_PAD;
            for (i, value) in faces.iter().enumerate() {
                let shown: u8 = if rolling && !landed {
                    macroquad::rand::gen_range(1, 7)
                } else {
                    *value
                };
                let path = format!("images/dice/red_{shown}.png");
                let col = i % per_row;
                let row = i / per_row;
                let dx = sx + col as f32 * (die + 10.0);
                let dy = grid_y + row as f32 * (die + 10.0);
                let (scale, bounce) =
                    tray_die_motion(ui.reduce_motion, rolling, landed, now, land_at, 0.9, i);

                draw_tray_die(assets, path.as_str(), dx, dy, die, scale, bounce);
            }
            let mut y = tray_rect.y + tray_h + DICE_GAP;

            let ok = Rect::new(area.x + area.w / 2.0 - 115.0, y, 230.0, OK_H);
            if tray_button(ok, "OK (Enter)", landed, mp, clicked) && landed {
                commit = true;
            }
            y += OK_H + OK_GAP;
            super::menu::text_centered(
                "Ajusta los dados en la barra superior · Enter: tirar / continuar",
                area.x + area.w / 2.0,
                y + 13.0,
                13.0,
                super::menu::MUTED,
            );
            if landed && (is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space)) {
                commit = true;
            }
            if is_key_pressed(KeyCode::Escape) {
                ui.status = "Hay que aceptar la tirada (Enter).".to_string();
            }
            if commit {
                commit_move_roll(ui, faces);
            }
        }
        Modal::Shop { .. } => {
            draw_shop(game, ui);
        }
        Modal::Group { .. } => {
            draw_group(game, ui);
        }
        Modal::ElfChoice => {
            draw_elf_choice(ui);
        }
        Modal::MageChoice => {
            draw_mage_choice(ui);
        }
        Modal::PrayerChoice => {
            draw_prayer_choice(game, ui);
        }
        Modal::Options => {
            draw_options(game, ui);
        }
        Modal::DiceHistory => {
            draw_dice_history(ui);
        }
        Modal::DropItem => {
            draw_drop_item(game, ui);
        }
        Modal::Journal => {
            draw_journal(game, ui);
        }
        Modal::MissionSummary => {
            draw_mission_summary_modal(game, ui);
        }
        Modal::Help => {
            let lines: Vec<String> = vec![
                format!("Objetivo: {}", game.objective_text()),
                "Flechas: mover al héroe · clic adyacente: mover".to_string(),
                "Arrastra al héroe para trazar el camino numerado".to_string(),
                "Clic en enemigo: ver su ficha (no gasta acción)".to_string(),
                "A y clic: atacar · C: hechizos y pergaminos".to_string(),
                "Pasa el ratón sobre un enemigo: Cuerpo, Ataque y Defensa".to_string(),
                "H: habilidades · M: dados de movimiento · E: personaje".to_string(),
                "+/-: ajustar dados · S: buscar · T: tesoro".to_string(),
                "U: puertas secretas · R: trampas · G: recoger".to_string(),
                "V: poción · B: agua bendita · P: grupo · D/J/O/X + flecha".to_string(),
                "F: Abrojos · N: bomba de humo · L: alquimia · E: personaje · P: grupo · F3: opciones · F4: diario · F7: dados · F6: misiones · F10: menú"
                    .to_string(),
                "Rueda del ratón: zoom del mapa · botón central: desplazar · 0: restablecer vista"
                    .to_string(),
                "El turno empieza sin tirar movimiento: anda el mínimo gratis o pulsa M.".to_string(),
                "Menú/Misiones y Salir piden confirmación para no abandonar por error."
                    .to_string(),
            ];
            if super::menu::message_modal(ui, "Ayuda", &lines, "Cerrar (Esc)") {
                ui.close_modal();
            }
        }
        Modal::Notice => {
            let text = ui
                .notices
                .front()
                .cloned()
                .unwrap_or_else(|| "...".to_string());
            let lines: Vec<String> = text.lines().map(|l| l.to_string()).collect();
            let guarded = get_time() < ui.modal_guard_until;
            if super::menu::message_modal_guarded(ui, "Aviso", &lines, "OK (Enter)", !guarded) {
                let closed = ui.notices.pop_front();
                let was_effect = closed
                    .as_deref()
                    .is_some_and(|t| ui.effect_notice_text.as_deref() == Some(t));
                if was_effect {
                    ui.effect_notice_text = None;
                    ui.pending.push_back(crate::Action::ResolveEffectMessage);
                }
                if ui.notices.is_empty() {
                    ui.close_modal();
                } else {
                    ui.modal_guard_until = get_time() + 0.16;
                    ui.modal_scroll = 0;
                }
            }
        }
        Modal::Card => {
            let Some((caster, card_title, card_text)) = game.pending_card_info() else {
                ui.close_modal();
                return;
            };
            let header = if game.board.pending_enemy_spell.is_some() {
                format!("{caster} lanza {card_title}")
            } else if game.pending_treasure.is_some() {
                format!("Carta de tesoro: {card_title}")
            } else {
                format!("{caster}: {card_title}")
            };
            let guarded = get_time() < ui.modal_guard_until;
            let card_w = (screen_width() - 40.0).min(620.0);
            let wrap_w = (card_w - 44.0).max(120.0);
            let lines = super::menu::wrap_all(&card_text, wrap_w, 18);
            let line_h = 26.0;
            let button_h = 44.0;
            let hint_h = 18.0;
            // La carta es un marco de pergamino con banda de título (34 px) y
            // 22 px de márgenes verticales interiores de `ui::card_frame`.
            let needed = 56.0 + 20.0 + lines.len() as f32 * line_h + 16.0 + button_h + 6.0 + hint_h;
            let card_h = needed.clamp(238.0, (screen_height() - 40.0).max(220.0));
            let (sw, sh) = (screen_width(), screen_height());
            let card_rect = Rect::new((sw - card_w) / 2.0, (sh - card_h) / 2.0, card_w, card_h);
            let icon = if game.pending_treasure.is_some() {
                Some("images/Items/Treasure.png")
            } else if game.board.pending_enemy_spell.is_some() {
                Some("images/Combat/espadas_cruzadas.png")
            } else {
                None
            };
            draw_rectangle(
                0.0,
                0.0,
                sw,
                sh,
                super::theme::with_alpha(super::theme::active().void, 0.66),
            );
            let content = draw_card_shell(card_rect, &header, assets, icon);
            draw_card_corners(content);

            let mouse = mouse_position();
            let mp = vec2(mouse.0, mouse.1);
            let clicked = is_mouse_button_pressed(MouseButton::Left);

            let button_y = content.y + content.h - 4.0 - hint_h - 4.0 - button_h;
            let divider_y = button_y - 12.0;
            let body_top = content.y + 16.0;
            let max_lines =
                (((divider_y - 10.0 - body_top).max(0.0) / line_h).floor() as usize + 1).max(1);
            let shown = lines.len().min(max_lines);
            for (i, line) in lines.iter().take(shown).enumerate() {
                let text = if i + 1 == shown && shown < lines.len() {
                    super::menu::ellipsis(&format!("{line}…"), wrap_w, 18)
                } else {
                    line.clone()
                };
                super::menu::text(
                    &text,
                    content.x + 10.0,
                    body_top + i as f32 * line_h,
                    18.0,
                    super::theme::active().ink,
                );
            }
            let dcx = content.x + content.w / 2.0;
            draw_line(
                content.x + 14.0,
                divider_y,
                dcx - 10.0,
                divider_y,
                1.0,
                super::theme::active().bronze,
            );
            draw_line(
                dcx + 10.0,
                divider_y,
                content.x + content.w - 14.0,
                divider_y,
                1.0,
                super::theme::active().bronze,
            );
            draw_diamond(dcx, divider_y, 4.0, super::theme::active().gold);

            let button = Rect::new(dcx - 115.0, button_y, 230.0, button_h);
            let ok_clicked = tray_button(button, "OK (Enter)", !guarded, mp, clicked);
            super::menu::text_centered(
                "Enter · Espacio · clic",
                dcx,
                content.y + content.h - 3.0,
                12.0,
                super::theme::with_alpha(super::theme::active().wood, 0.9),
            );
            if card_w >= 480.0 {
                draw_card_seal(
                    dcx + content.w / 2.0 - 26.0,
                    button_y + button_h / 2.0,
                    16.0,
                );
            }
            if !guarded
                && (ok_clicked || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space))
            {
                ui.close_modal();
                ui.push(crate::Action::ResolveCard);
            }
        }
        Modal::EventChoice => {
            let Some(card) = game.pending_event.as_ref().and_then(|p| p.current) else {
                ui.close_modal();
                return;
            };
            let options = game.event_card_options(card).unwrap_or_default();
            let needs_roll = card.needs_roll();
            let card_w = (screen_width() - 40.0).min(720.0);
            let wrap_w = (card_w - 44.0).max(120.0);
            let card_title = crate::game::cartas::titulo_o(card.name(), card.name());
            let card_text = crate::game::cartas::texto_o(card.name(), card.text());
            let lines = super::menu::wrap_all(card_text, wrap_w, 18);
            let rows = options.len();
            let options_h = if rows == 0 {
                46.0
            } else {
                rows as f32 * 44.0 - 6.0
            };
            let needed = 56.0 + 12.0 + lines.len() as f32 * 24.0 + 12.0 + options_h + 10.0;
            let card_h = needed.clamp(220.0, (screen_height() - 40.0).max(220.0));
            let (sw, sh) = (screen_width(), screen_height());
            let card_rect = Rect::new((sw - card_w) / 2.0, (sh - card_h) / 2.0, card_w, card_h);
            draw_rectangle(
                0.0,
                0.0,
                sw,
                sh,
                super::theme::with_alpha(super::theme::active().void, 0.66),
            );
            let title = format!("Evento de mazmorra: {card_title}");
            let icon = needs_roll.then_some("images/Combat/espadas_cruzadas.png");
            let content = draw_card_shell(card_rect, &title, assets, icon);
            draw_card_corners(content);
            let mouse = mouse_position();
            let mp = vec2(mouse.0, mouse.1);
            let clicked = is_mouse_button_pressed(MouseButton::Left);
            let inside = |r: Rect| point_in(r, mp);

            let content_bottom = content.y + content.h - 8.0;
            let options_top = content_bottom - options_h;
            let body_top = content.y + 12.0;
            let max_lines = (((options_top - 12.0 - body_top) / 24.0).floor() as usize).max(1);
            let shown = lines.len().min(max_lines);
            for (i, line) in lines.iter().take(shown).enumerate() {
                let text = if i + 1 == shown && shown < lines.len() {
                    super::menu::ellipsis(&format!("{line}…"), wrap_w, 18)
                } else {
                    line.clone()
                };
                super::menu::text(
                    &text,
                    content.x + 10.0,
                    body_top + 16.0 + i as f32 * 24.0,
                    18.0,
                    super::theme::active().ink,
                );
            }
            let mut y = options_top;
            let mut picked: Option<usize> = None;
            for (i, option) in options.iter().enumerate() {
                let r = Rect::new(content.x + 6.0, y, content.w - 12.0, 38.0);
                let hover = inside(r);
                let selected = i == ui.modal_index;
                let fill = if hover {
                    super::theme::active().gold_hi
                } else if selected {
                    super::theme::active().parchment_shade
                } else {
                    super::theme::mix(
                        super::theme::active().parchment_shade,
                        super::theme::active().bronze,
                        0.15,
                    )
                };
                let border = if selected || hover {
                    super::theme::active().gold
                } else {
                    super::theme::active().bronze
                };
                super::ui::beveled_panel(r, fill, border, selected);
                let label = super::menu::ellipsis(&format!("{}. {option}", i + 1), r.w - 24.0, 17);
                super::menu::text(
                    &label,
                    r.x + 14.0,
                    r.y + 25.0,
                    17.0,
                    super::theme::active().ink,
                );
                if hover && clicked {
                    picked = Some(i);
                }
                y += 44.0;
            }
            if options.is_empty() {
                let r = Rect::new(content.x + content.w / 2.0 - 130.0, y + 2.0, 260.0, 44.0);
                let label = if needs_roll {
                    "Tirar dados y resolver"
                } else {
                    "Continuar"
                };
                let btn_clicked = tray_button(r, label, true, mp, clicked);
                if btn_clicked || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                    picked = Some(0);
                }
            } else {
                if ui.modal_index >= options.len() {
                    ui.modal_index = 0;
                }
                if is_key_pressed(KeyCode::Up) && ui.modal_index > 0 {
                    ui.modal_index -= 1;
                }
                if is_key_pressed(KeyCode::Down) && ui.modal_index + 1 < options.len() {
                    ui.modal_index += 1;
                }
                for (i, code) in [
                    KeyCode::Key1,
                    KeyCode::Key2,
                    KeyCode::Key3,
                    KeyCode::Key4,
                    KeyCode::Key5,
                    KeyCode::Key6,
                    KeyCode::Key7,
                    KeyCode::Key8,
                    KeyCode::Key9,
                ]
                .into_iter()
                .enumerate()
                {
                    if i < options.len() && is_key_pressed(code) {
                        picked = Some(i);
                    }
                }
                if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                    picked = Some(ui.modal_index);
                }
            }
            if let Some(i) = picked {
                ui.close_modal();
                ui.push(crate::Action::ResolveEvent { choice: i });
            }
        }
        Modal::MissionChoice => {
            let options: Vec<String> = game
                .mission_choice
                .as_ref()
                .map(|c| c.options.iter().map(|o| o.label.clone()).collect())
                .unwrap_or_default();
            let width = (screen_width() - 40.0).min(720.0);
            let rows = options.len().max(1);
            let h = (rows as f32 * 50.0 + 160.0).clamp(200.0, screen_height() - 70.0);
            let area = super::menu::modal_frame("Elige el siguiente camino", width, h);
            let mouse = mouse_position();
            let mp = vec2(mouse.0, mouse.1);
            let clicked = is_mouse_button_pressed(MouseButton::Left);
            let inside =
                |r: Rect| mp.x >= r.x && mp.x <= r.x + r.w && mp.y >= r.y && mp.y <= r.y + r.h;
            let mut y = area.y + 18.0;
            let mut picked: Option<usize> = None;
            for (i, option) in options.iter().enumerate() {
                let r = Rect::new(area.x, y, area.w, 42.0);
                let hover = inside(r);
                let selected = i == ui.modal_index;
                draw_rectangle(
                    r.x,
                    r.y,
                    r.w,
                    r.h,
                    if hover {
                        super::menu::PANEL_HOVER
                    } else if selected {
                        super::theme::active().track
                    } else {
                        super::menu::PANEL
                    },
                );
                draw_rectangle_lines(
                    r.x,
                    r.y,
                    r.w,
                    r.h,
                    1.0,
                    if selected || hover {
                        super::theme::active().gold
                    } else {
                        super::theme::active().bronze
                    },
                );
                super::menu::text(
                    &format!("{}. {option}", i + 1),
                    r.x + 14.0,
                    r.y + 27.0,
                    18.0,
                    WHITE,
                );
                if hover && clicked {
                    picked = Some(i);
                }
                y += 50.0;
            }
            if ui.modal_index >= rows {
                ui.modal_index = 0;
            }
            if is_key_pressed(KeyCode::Up) && ui.modal_index > 0 {
                ui.modal_index -= 1;
            }
            if is_key_pressed(KeyCode::Down) && ui.modal_index + 1 < rows {
                ui.modal_index += 1;
            }
            for (i, code) in [
                KeyCode::Key1,
                KeyCode::Key2,
                KeyCode::Key3,
                KeyCode::Key4,
                KeyCode::Key5,
                KeyCode::Key6,
                KeyCode::Key7,
                KeyCode::Key8,
                KeyCode::Key9,
            ]
            .into_iter()
            .enumerate()
            {
                if i < rows && is_key_pressed(code) {
                    picked = Some(i);
                }
            }
            if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                picked = Some(ui.modal_index.min(rows - 1));
            }
            if let Some(i) = picked {
                ui.close_modal();
                ui.push(crate::Action::ResolveMissionChoice { choice: i });
            }
        }
        Modal::RewardPotion => {
            if let Some(hero_id) = game.pending_reward_potion_hero() {
                let hero_name = game
                    .board
                    .entity(hero_id)
                    .map(|e| e.name().to_string())
                    .unwrap_or_else(|| "Héroe".into());
                let choices = game.reward_potion_choices_for();
                let names: Vec<String> = choices
                    .iter()
                    .map(|p| {
                        let efecto = p.effect_text();
                        let titulo = crate::game::cartas::titulo_o(&p.name, &p.name);
                        let texto = crate::game::cartas::texto_o(&p.name, &efecto);
                        format!("{titulo} — {texto}")
                    })
                    .collect();
                modal_list(
                    ui,
                    &format!("Conclusión C: elige una poción para {hero_name}"),
                    &names,
                    |ui, i| {
                        if let Some(p) = choices.get(i) {
                            ui.push(crate::Action::ChooseRewardPotion {
                                potion: p.name.clone(),
                            });
                        }
                    },
                );
            } else {
                ui.modal = Modal::GameOver;
            }
        }
        Modal::GameOver => {
            draw_game_over(game, ui);
        }
        Modal::ConfirmExit { action } => {
            draw_confirm_exit(ui, action);
        }
        Modal::Tutorial { step } => {
            draw_tutorial(ui, step);
        }
    }
}

/// Pantalla de fin de partida con jerarquía clara y botones explícitos.
fn draw_game_over(game: &GameState, ui: &mut UiState) {
    let pal = super::theme::active();
    let (title, body, accent) = match game.phase {
        Phase::Victory => ("VICTORIA", "¡Misión completada, héroes!", pal.gold_hi),
        Phase::Defeat => ("DERROTA", "Todos los héroes han caído.", pal.danger),
        _ => ("FIN DE PARTIDA", "La aventura termina aquí.", pal.gold),
    };
    let width = (screen_width() - 48.0).min(680.0);
    let body_lines = summary_lines(game);
    let mut wrapped: Vec<String> = Vec::new();
    for line in &body_lines {
        wrapped.extend(super::menu::wrap_all(line, width - 76.0, 17));
    }
    let content_h = wrapped.len() as f32 * 24.0 + 150.0;
    let height = (content_h + 220.0).clamp(360.0, screen_height() - 50.0);
    let area = super::menu::modal_frame(title, width, height);
    let mouse = mouse_position();
    let mp = vec2(mouse.0, mouse.1);
    let clicked = is_mouse_button_pressed(MouseButton::Left);
    let guarded = get_time() < ui.modal_guard_until;
    super::menu::text_centered(body, area.x + area.w / 2.0, area.y + 26.0, 22.0, accent);
    let mut y = area.y + 58.0;
    for line in &wrapped {
        if y > area.y + area.h - 146.0 {
            break;
        }
        super::menu::text(line, area.x + 14.0, y, 17.0, pal.text);
        y += 24.0;
    }
    let btn_y = area.y + area.h - 108.0;
    let retry = Rect::new(area.x + 20.0, btn_y, (area.w - 56.0) / 2.0, 44.0);
    let menu_btn = Rect::new(retry.x + retry.w + 16.0, btn_y, retry.w, 44.0);
    let hover_retry = super::ui::point_in(retry, mp);
    let hover_menu = super::ui::point_in(menu_btn, mp);
    if super::ui::button(
        retry,
        "Reintentar (R)",
        super::ui::ButtonKind::Primary,
        hover_retry,
        false,
        !guarded,
        clicked,
    ) || (!guarded && is_key_pressed(KeyCode::R))
    {
        ui.pending_restart = true;
    }
    if super::ui::button(
        menu_btn,
        "Volver al menú (Q)",
        super::ui::ButtonKind::Secondary,
        hover_menu,
        false,
        !guarded,
        clicked,
    ) || (!guarded && is_key_pressed(KeyCode::Q))
    {
        ui.pending_exit = Some(super::state::PendingExit::Menu);
    }
    super::menu::text_centered(
        "R: reintentar · Q: menú principal",
        area.x + area.w / 2.0,
        area.y + area.h - 36.0,
        14.0,
        pal.text_muted,
    );
}

/// Confirmación para abandonar la partida o cerrar el juego.
fn draw_confirm_exit(ui: &mut UiState, action: super::state::PendingExit) {
    let pal = super::theme::active();
    let (title, question, confirm_label) = match action {
        super::state::PendingExit::Menu => (
            "Volver al menú",
            "¿Seguro que quieres dejar la partida y volver al menú principal?",
            "Sí, volver al menú (Enter)",
        ),
        super::state::PendingExit::Missions => (
            "Ir a misiones",
            "¿Seguro que quieres abandonar esta misión e ir al listado de misiones?",
            "Sí, ir a misiones (Enter)",
        ),
        super::state::PendingExit::Quit => (
            "Salir del juego",
            "¿Seguro que quieres cerrar HeroQuest? Se guardará el progreso actual.",
            "Sí, salir (Enter)",
        ),
    };
    let width = (screen_width() - 48.0).min(560.0);
    let height = 280.0_f32.min(screen_height() - 60.0);
    let area = super::menu::modal_frame(title, width, height);
    let mouse = mouse_position();
    let mp = vec2(mouse.0, mouse.1);
    let clicked = is_mouse_button_pressed(MouseButton::Left);
    let guarded = get_time() < ui.modal_guard_until;
    let lines = super::menu::wrap_all(question, area.w - 48.0, 18);
    let mut y = area.y + 30.0;
    for line in lines.iter().take(4) {
        super::menu::text(line, area.x + 14.0, y, 18.0, pal.text);
        y += 25.0;
    }
    let yes = Rect::new(area.x + 12.0, area.y + area.h - 104.0, area.w - 24.0, 44.0);
    let no = Rect::new(area.x + 12.0, area.y + area.h - 52.0, area.w - 24.0, 40.0);
    let yes_hover = super::ui::point_in(yes, mp);
    let no_hover = super::ui::point_in(no, mp);
    if super::ui::button(
        yes,
        confirm_label,
        super::ui::ButtonKind::Danger,
        yes_hover,
        false,
        !guarded,
        clicked,
    ) || (!guarded && (is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space)))
    {
        ui.pending_exit = Some(action);
        ui.close_modal();
    } else if super::ui::button(
        no,
        "Cancelar (Esc)",
        super::ui::ButtonKind::Secondary,
        no_hover,
        false,
        true,
        clicked,
    ) || (!guarded && is_key_pressed(KeyCode::Escape))
    {
        ui.close_modal();
    }
}

/// Tutorial breve e interactivo: cinco pasos claros en vez de un muro de teclas.
fn draw_tutorial(ui: &mut UiState, step: usize) {
    let pal = super::theme::active();
    const STEPS: [(&str, &str); 5] = [
        (
            "1 · Mover al héroe",
            "Haz clic en una casilla adyacente o usa las flechas. También puedes arrastrar desde el héroe para trazar un camino.\n\nCon enemigos a la vista pulsa M para tirar los dados de movimiento; sin enemigos puedes avanzar 8 casillas.",
        ),
        (
            "2 · Atacar",
            "Pulsa A (o el botón Atacar) y haz clic en un enemigo visible al alcance.\n\nPasa el ratón sobre un enemigo para ver su Cuerpo, Ataque y Defensa; haz clic en él para consultar su ficha sin gastar la acción.",
        ),
        (
            "3 · Hechizos y habilidades",
            "Pulsa C para lanzar hechizos o pergaminos y H para habilidades de tu héroe.\n\nSi el lanzamiento necesita objetivo, elige primero la opción y después la casilla o criatura.",
        ),
        (
            "4 · Buscar y objetos",
            "Pulsa S para buscar (tesoro, puertas secretas o trampas), G para recoger, V para pociones y E para abrir tu personaje y equipo.\n\nRecuerda: cada turno suele tener una acción principal además de moverte.",
        ),
        (
            "5 · Terminar el turno",
            "Cuando hayas actuado, pulsa Fin de turno o Espacio. Después Zargon moverá y atacará con los monstruos.\n\nF1 abre la ayuda completa; F3 opciones; F4 diario. ¡Buena suerte, héroe!",
        ),
    ];
    let width = (screen_width() - 48.0).min(600.0);
    let height = 340.0_f32.min(screen_height() - 60.0);
    let area = super::menu::modal_frame("Cómo jugar", width, height);
    let mouse = mouse_position();
    let mp = vec2(mouse.0, mouse.1);
    let clicked = is_mouse_button_pressed(MouseButton::Left);
    let guarded = get_time() < ui.modal_guard_until;
    let idx = step.min(STEPS.len() - 1);
    let (title, body) = STEPS[idx];
    super::menu::text(title, area.x + 10.0, area.y + 24.0, 22.0, pal.gold_hi);
    let lines = super::menu::wrap_all(body, area.w - 28.0, 17);
    let mut y = area.y + 58.0;
    for line in lines {
        if y > area.y + area.h - 94.0 {
            break;
        }
        super::menu::text(&line, area.x + 10.0, y, 17.0, pal.text);
        y += 25.0;
    }
    // Indicador de pasos.
    for i in 0..STEPS.len() {
        let dot = Rect::new(
            area.x + 12.0 + i as f32 * 18.0,
            area.y + area.h - 82.0,
            10.0,
            10.0,
        );
        draw_circle(
            dot.x + 5.0,
            dot.y + 5.0,
            4.0,
            if i == idx { pal.gold } else { pal.bronze },
        );
    }
    let row_y = area.y + area.h - 56.0;
    let skip = Rect::new(area.x + 10.0, row_y, 130.0, 40.0);
    let next = Rect::new(area.x + area.w - 220.0, row_y, 210.0, 40.0);
    let skip_hover = super::ui::point_in(skip, mp);
    let next_hover = super::ui::point_in(next, mp);
    if super::ui::button(
        skip,
        "Saltar (Esc)",
        super::ui::ButtonKind::Ghost,
        skip_hover,
        false,
        true,
        clicked,
    ) || (!guarded && is_key_pressed(KeyCode::Escape))
    {
        ui.close_modal();
        return;
    }
    let label = if idx + 1 >= STEPS.len() {
        "¡A jugar! (Enter)"
    } else {
        "Siguiente (Enter)"
    };
    if super::ui::button(
        next,
        label,
        super::ui::ButtonKind::Primary,
        next_hover,
        false,
        !guarded,
        clicked,
    ) || (!guarded && (is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space)))
    {
        if idx + 1 >= STEPS.len() {
            ui.close_modal();
        } else {
            ui.modal = Modal::Tutorial { step: idx + 1 };
            ui.modal_guard_until = get_time() + 0.12;
        }
    }
}

const DUEL_HEADER_H: f32 = 106.0;

fn draw_diamond(cx: f32, cy: f32, r: f32, color: Color) {
    draw_triangle(vec2(cx, cy - r), vec2(cx + r, cy), vec2(cx, cy + r), color);
    draw_triangle(vec2(cx, cy - r), vec2(cx - r, cy), vec2(cx, cy + r), color);
}

fn draw_card_medallion(center: Vec2, radius: f32, assets: &Assets, icon: Option<&str>) {
    draw_circle(
        center.x + 1.0,
        center.y + 1.5,
        radius + 1.0,
        super::theme::active().shadow,
    );
    draw_circle(
        center.x,
        center.y,
        radius,
        super::theme::mix(
            super::theme::active().gold,
            super::theme::active().bronze,
            0.35,
        ),
    );
    draw_circle(
        center.x,
        center.y,
        radius - 2.0,
        super::theme::active().wood_dark,
    );
    draw_circle_lines(
        center.x,
        center.y,
        radius,
        1.5,
        super::theme::active().gold_hi,
    );
    draw_circle_lines(
        center.x,
        center.y,
        radius - 2.8,
        0.8,
        super::theme::with_alpha(super::theme::active().bronze, 0.8),
    );
    let inner = radius - 4.5;
    let drawn = icon.is_some_and(|path| {
        crate::gfx::assets::draw_fit(
            assets,
            path,
            center.x - inner,
            center.y - inner,
            inner * 2.0,
            inner * 2.0,
        )
    });
    if !drawn {
        draw_diamond(
            center.x,
            center.y,
            radius * 0.42,
            super::theme::active().gold_hi,
        );
    }
}

/// Marco de carta HeroQuest: pergamino con relieve, banda de título con
/// medallón y devuelve el área interior para el cuerpo y los botones.
fn draw_card_shell(rect: Rect, title: &str, assets: &Assets, icon: Option<&str>) -> Rect {
    let content = super::ui::card_frame(rect, false, false);
    let title_h = 34.0_f32.min(rect.h * 0.28);
    let band = Rect::new(rect.x + 3.0, rect.y + 3.0, rect.w - 6.0, title_h);
    draw_rectangle(
        band.x + 2.0,
        band.y + 2.0,
        band.w - 4.0,
        1.5,
        super::theme::with_alpha(super::theme::active().parchment_shade, 0.28),
    );
    draw_rectangle(
        band.x + 2.0,
        band.y + band.h - 3.0,
        band.w - 4.0,
        1.5,
        super::theme::with_alpha(super::theme::active().void, 0.25),
    );
    let med = vec2(band.x + 23.0, band.y + band.h / 2.0);
    draw_card_medallion(med, 13.0, assets, icon);
    let title_x = band.x + 44.0;
    let title_w = (band.w - 56.0).max(40.0);
    let title = super::menu::ellipsis(title, title_w, 17);
    super::menu::text(
        &title,
        title_x,
        band.y + band.h / 2.0 + 6.0,
        17.0,
        super::theme::active().gold_hi,
    );
    content
}

fn draw_card_corners(body: Rect) {
    let inset = 3.0;
    let len = 11.0;
    let col = super::theme::with_alpha(super::theme::active().wood, 0.55);
    let x0 = body.x + inset;
    let y0 = body.y + inset;
    let x1 = body.x + body.w - inset;
    let y1 = body.y + body.h - inset;
    draw_line(x0, y0, x0 + len, y0, 1.0, col);
    draw_line(x0, y0, x0, y0 + len, 1.0, col);
    draw_line(x1, y0, x1 - len, y0, 1.0, col);
    draw_line(x1, y0, x1, y0 + len, 1.0, col);
    draw_line(x0, y1, x0 + len, y1, 1.0, col);
    draw_line(x0, y1, x0, y1 - len, 1.0, col);
    draw_line(x1, y1, x1 - len, y1, 1.0, col);
    draw_line(x1, y1, x1, y1 - len, 1.0, col);
}

fn draw_card_seal(cx: f32, cy: f32, r: f32) {
    draw_circle(
        cx + 1.5,
        cy + 2.0,
        r + 1.0,
        super::theme::active().shadow_soft,
    );
    draw_circle(
        cx,
        cy,
        r,
        super::theme::mix(
            super::theme::active().danger,
            super::theme::active().void,
            0.35,
        ),
    );
    draw_circle_lines(
        cx,
        cy,
        r - 1.2,
        1.4,
        super::theme::with_alpha(
            super::theme::lighten(super::theme::active().danger, 0.18, 0.16, 0.12),
            0.9,
        ),
    );
    draw_circle(
        cx,
        cy,
        r - 5.0,
        super::theme::mix(
            super::theme::active().danger,
            super::theme::active().void,
            0.55,
        ),
    );
    draw_diamond(
        cx,
        cy,
        r * 0.42,
        super::theme::with_alpha(super::theme::active().gold_hi, 0.95),
    );
}

/// Bandeja de fieltro con marco de madera/bronce y sombra interior.
fn draw_felt_tray(rect: Rect) {
    super::ui::beveled_panel(
        rect,
        super::theme::active().wood,
        super::theme::active().bronze,
        false,
    );
    let inner = Rect::new(rect.x + 6.0, rect.y + 6.0, rect.w - 12.0, rect.h - 12.0);
    let felt_dark = super::theme::active().felt;
    draw_rectangle(inner.x, inner.y, inner.w, inner.h, felt_dark);
    draw_rectangle(
        inner.x,
        inner.y,
        inner.w,
        inner.h * 0.45,
        super::theme::active().felt_hi,
    );
    let mut d = -inner.h;
    while d < inner.w {
        let x0 = inner.x + d.max(0.0);
        let y0 = inner.y + (-d).max(0.0);
        let len = (inner.x + inner.w - x0).min(inner.y + inner.h - y0);
        if len > 0.0 {
            draw_line(
                x0,
                y0,
                x0 + len,
                y0 + len,
                1.0,
                super::theme::with_alpha(super::theme::active().void, 0.06),
            );
        }
        d += 18.0;
    }
    draw_rectangle(
        inner.x,
        inner.y,
        inner.w,
        2.0,
        super::theme::with_alpha(super::theme::active().void, 0.35),
    );
    draw_rectangle(
        inner.x,
        inner.y,
        2.0,
        inner.h,
        super::theme::with_alpha(super::theme::active().void, 0.22),
    );
    draw_rectangle(
        inner.x,
        inner.y + inner.h - 1.5,
        inner.w,
        1.5,
        super::theme::with_alpha(super::theme::active().movement, 0.22),
    );
    draw_rectangle_lines(
        inner.x + 4.0,
        inner.y + 4.0,
        inner.w - 8.0,
        inner.h - 8.0,
        1.0,
        super::theme::with_alpha(super::theme::active().gold, 0.22),
    );
    draw_rectangle_lines(
        rect.x + 2.0,
        rect.y + 2.0,
        rect.w - 4.0,
        rect.h - 4.0,
        1.0,
        super::theme::with_alpha(super::theme::active().gold, 0.35),
    );
}

fn draw_tray_die(
    assets: &Assets,
    path: &str,
    x: f32,
    y: f32,
    size: f32,
    scale: f32,
    bounce_y: f32,
) {
    let s = size * scale;
    let px = x + (size - s) / 2.0;
    let py = y + (size - s) / 2.0 + bounce_y;
    draw_rectangle(
        px + 4.0,
        py + 6.0,
        s - 2.0,
        s - 2.0,
        super::theme::with_alpha(super::theme::active().void, 0.34),
    );
    draw_rectangle(
        px - 2.0,
        py - 2.0,
        s + 4.0,
        s + 4.0,
        super::theme::with_alpha(super::theme::active().gold, 0.72),
    );
    draw_rectangle(
        px - 1.0,
        py - 1.0,
        s + 2.0,
        s + 2.0,
        super::theme::active().wood_dark,
    );
    if let Some(tex) = assets.get(path) {
        draw_texture_ex(
            &tex,
            px,
            py,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(s, s)),
                ..Default::default()
            },
        );
    } else {
        draw_rectangle(px, py, s, s, super::theme::active().parchment);
        draw_rectangle_lines(px, py, s, s, 1.5, super::theme::active().bronze);
    }
    draw_rectangle(
        px + 2.0,
        py + 2.0,
        s - 4.0,
        1.2,
        super::theme::with_alpha(super::theme::active().text, 0.16),
    );
}

/// Rebote breve de los dados al rodar y asentamiento al caer. Con
/// `reduce_motion` los dados quedan quietos.
#[allow(clippy::too_many_arguments)]
fn tray_die_motion(
    reduce_motion: bool,
    rolling: bool,
    landed: bool,
    now: f64,
    land_at: f64,
    duration: f64,
    index: usize,
) -> (f32, f32) {
    if reduce_motion || !rolling {
        return (1.0, 0.0);
    }
    if !landed {
        let start = land_at - duration.max(0.0);
        let t = (now - start).max(0.0) as f32 + index as f32 * 0.045;
        let bounce = -((t * 13.0).sin().abs()) * 3.2;
        (1.0, bounce)
    } else if now < land_at + 0.18 {
        let k = (((now - land_at) / 0.18) as f32).clamp(0.0, 1.0);
        (1.0 + 0.10 * (1.0 - k), 0.0)
    } else {
        (1.0, 0.0)
    }
}

/// Botón principal de las bandejas y cartas: dorado cuando está habilitado,
/// apagado cuando espera, y siempre dibujado en el mismo rectángulo que su
/// zona de clic.
fn tray_button(rect: Rect, label: &str, enabled: bool, mp: Vec2, clicked: bool) -> bool {
    let hover = enabled
        && mp.x >= rect.x
        && mp.x <= rect.x + rect.w
        && mp.y >= rect.y
        && mp.y <= rect.y + rect.h;
    if enabled {
        let fill = if hover {
            super::theme::active().gold_hi
        } else {
            super::theme::active().gold
        };
        super::ui::beveled_panel(rect, fill, super::theme::active().bronze, hover);
        let label = super::menu::ellipsis(label, rect.w - 16.0, 20);
        super::menu::text_centered(
            &label,
            rect.x + rect.w / 2.0,
            rect.y + rect.h / 2.0 + 7.5,
            20.0,
            super::theme::active().ink,
        );
    } else {
        super::ui::beveled_panel(
            rect,
            super::theme::with_alpha(super::theme::active().panel_hi, 1.0),
            super::theme::with_alpha(super::theme::active().bronze, 0.9),
            false,
        );
        let label = super::menu::ellipsis(label, rect.w - 16.0, 20);
        super::menu::text_centered(
            &label,
            rect.x + rect.w / 2.0,
            rect.y + rect.h / 2.0 + 7.5,
            20.0,
            super::menu::MUTED,
        );
    }
    hover && clicked
}

fn outlined_text_centered(label: &str, cx: f32, y: f32, size: f32, color: Color) {
    let w = measure_text(label, None, size as u16, 1.0).width;
    for (dx, dy) in [(-1.5, 0.0), (1.5, 0.0), (0.0, -1.5), (0.0, 1.5), (1.5, 1.5)] {
        draw_text(
            label,
            cx - w / 2.0 + dx,
            y + dy,
            size,
            super::theme::with_alpha(super::theme::active().void, 0.85),
        );
    }
    draw_text(label, cx - w / 2.0, y, size, color);
}

#[allow(clippy::too_many_arguments)]
fn draw_duel_side(
    assets: &Assets,
    side: &DuelSide,
    icon_rect: Rect,
    text_x: f32,
    text_w: f32,
    role: &str,
    landed: bool,
    damage: u8,
    killed: bool,
) {
    let frame_fill = if side.is_hero {
        super::theme::mix(
            super::theme::active().panel,
            super::theme::active().heal,
            0.10,
        )
    } else {
        super::theme::mix(
            super::theme::active().panel,
            super::theme::active().danger,
            0.16,
        )
    };
    let frame_edge = if side.is_hero {
        super::theme::active().gold
    } else {
        super::theme::active().enemy
    };
    draw_rectangle(
        icon_rect.x + 3.0,
        icon_rect.y + 4.0,
        icon_rect.w,
        icon_rect.h,
        super::theme::active().shadow,
    );
    draw_rectangle(
        icon_rect.x,
        icon_rect.y,
        icon_rect.w,
        icon_rect.h,
        frame_fill,
    );
    draw_rectangle(
        icon_rect.x + 2.0,
        icon_rect.y + 2.0,
        icon_rect.w - 4.0,
        1.5,
        super::theme::with_alpha(super::theme::active().text, 0.15),
    );
    draw_rectangle(
        icon_rect.x + 2.0,
        icon_rect.y + 2.0,
        1.5,
        icon_rect.h - 4.0,
        super::theme::with_alpha(super::theme::active().text, 0.11),
    );
    draw_rectangle(
        icon_rect.x + 2.0,
        icon_rect.y + icon_rect.h - 3.5,
        icon_rect.w - 4.0,
        1.5,
        super::theme::active().shadow_soft,
    );
    draw_rectangle_lines(
        icon_rect.x,
        icon_rect.y,
        icon_rect.w,
        icon_rect.h,
        2.0,
        frame_edge,
    );
    draw_rectangle_lines(
        icon_rect.x + 3.0,
        icon_rect.y + 3.0,
        icon_rect.w - 6.0,
        icon_rect.h - 6.0,
        1.0,
        super::theme::with_alpha(super::theme::active().bronze, 0.55),
    );
    let drawn = side.icon.is_some_and(|path| {
        crate::gfx::assets::draw_fit(
            assets,
            path,
            icon_rect.x + 5.0,
            icon_rect.y + 5.0,
            icon_rect.w - 10.0,
            icon_rect.h - 10.0,
        )
    });
    if !drawn {
        let initial = side
            .name
            .chars()
            .next()
            .unwrap_or('?')
            .to_uppercase()
            .to_string();
        super::menu::text_centered(
            &initial,
            icon_rect.x + icon_rect.w / 2.0,
            icon_rect.y + icon_rect.h * 0.68,
            30.0,
            super::theme::active().gold_hi,
        );
    }
    let has_damage = landed && damage > 0;
    if landed && killed {
        crate::gfx::assets::draw_fit(
            assets,
            "images/Combat/marca_x.png",
            icon_rect.x - 2.0,
            icon_rect.y - 2.0,
            icon_rect.w + 4.0,
            icon_rect.h + 4.0,
        );
    }
    if has_damage {
        let splat = 38.0;
        let sx = icon_rect.x + icon_rect.w - splat + 2.0;
        let sy = icon_rect.y + icon_rect.h - splat + 2.0;
        crate::gfx::assets::draw_fit(
            assets,
            "images/Combat/mancha_sangre.png",
            sx,
            sy,
            splat,
            splat,
        );
        outlined_text_centered(
            &damage.to_string(),
            sx + splat / 2.0,
            sy + splat * 0.66,
            17.0,
            super::theme::active().text,
        );
    }

    let name = super::menu::ellipsis(&side.name, text_w, 17);
    super::menu::text(
        &name,
        text_x,
        icon_rect.y + 19.0,
        17.0,
        super::theme::active().gold_hi,
    );
    let dice_label = if side.dice > 0 {
        super::menu::ellipsis(
            &format!(
                "{role} · {} {}",
                side.dice,
                if side.dice == 1 { "dado" } else { "dados" }
            ),
            text_w,
            11,
        )
    } else {
        super::menu::ellipsis(role, text_w, 11)
    };
    super::menu::text(
        &dice_label,
        text_x,
        icon_rect.y + 37.0,
        11.5,
        super::menu::MUTED,
    );

    let shown_body = if landed {
        if killed {
            0
        } else {
            side.body.saturating_sub(damage)
        }
    } else {
        side.body
    };
    let ratio = if side.max_body > 0 {
        shown_body as f32 / side.max_body as f32
    } else {
        0.0
    };
    let bar = Rect::new(text_x, icon_rect.y + 48.0, text_w, 12.0);
    draw_rectangle(
        bar.x - 1.5,
        bar.y - 1.5,
        bar.w + 3.0,
        bar.h + 3.0,
        super::theme::with_alpha(super::theme::active().void, 0.95),
    );
    draw_rectangle(bar.x, bar.y, bar.w, bar.h, super::theme::active().track);
    let fill_color = if side.is_hero {
        super::theme::active().heal
    } else {
        super::theme::active().enemy
    };
    let fill_w = bar.w * ratio.clamp(0.0, 1.0);
    if fill_w > 0.0 {
        draw_rectangle(bar.x, bar.y, fill_w, bar.h, fill_color);
        draw_rectangle(
            bar.x,
            bar.y,
            fill_w,
            (bar.h / 3.0).max(1.0),
            super::theme::with_alpha(super::theme::active().text, 0.16),
        );
    }
    for tick in 1..4 {
        let tx = bar.x + bar.w * tick as f32 / 4.0;
        draw_line(
            tx,
            bar.y,
            tx,
            bar.y + bar.h,
            1.0,
            super::theme::with_alpha(super::theme::active().void, 0.22),
        );
    }
    draw_rectangle_lines(
        bar.x,
        bar.y,
        bar.w,
        bar.h,
        1.0,
        super::theme::with_alpha(super::theme::active().bronze, 0.95),
    );
    let hp_label = format!("Vida {shown_body}/{}", side.max_body);
    super::menu::text(
        &hp_label,
        text_x,
        icon_rect.y + 76.0,
        11.0,
        super::menu::MUTED,
    );
}

fn draw_duel_plate(r: Rect, hero: bool) {
    let fill = if hero {
        super::theme::mix(
            super::theme::active().panel,
            super::theme::active().heal,
            0.12,
        )
    } else {
        super::theme::mix(
            super::theme::active().panel,
            super::theme::active().enemy,
            0.12,
        )
    };
    let edge = if hero {
        super::theme::with_alpha(super::theme::active().movement, 0.85)
    } else {
        super::theme::with_alpha(super::theme::active().enemy, 0.85)
    };
    draw_rectangle(r.x, r.y, r.w, r.h, fill);
    draw_rectangle(
        r.x + 1.5,
        r.y + 1.5,
        r.w - 3.0,
        1.0,
        super::theme::with_alpha(super::theme::active().text, 0.07),
    );
    draw_rectangle(
        r.x + 1.5,
        r.y + r.h - 2.5,
        r.w - 3.0,
        1.0,
        super::theme::with_alpha(super::theme::active().void, 0.28),
    );
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.0, edge);
    for (px, py) in [
        (r.x + 4.0, r.y + 4.0),
        (r.x + r.w - 4.0, r.y + 4.0),
        (r.x + 4.0, r.y + r.h - 4.0),
        (r.x + r.w - 4.0, r.y + r.h - 4.0),
    ] {
        draw_circle(
            px,
            py,
            1.4,
            super::theme::with_alpha(super::theme::active().gold, 0.65),
        );
    }
}

fn draw_duel_header(assets: &Assets, x: f32, y: f32, w: f32, duel: &DuelInfo, landed: bool) {
    let header = Rect::new(x, y, w, DUEL_HEADER_H);
    super::ui::beveled_panel(
        header,
        super::theme::with_alpha(super::theme::active().panel, 1.0),
        super::theme::active().bronze,
        false,
    );
    let cx = x + w / 2.0;
    let plate_w = (w / 2.0 - 44.0).max(20.0);
    let left_plate = Rect::new(x + 6.0, y + 6.0, plate_w, DUEL_HEADER_H - 12.0);
    let right_plate = Rect::new(cx + 38.0, y + 6.0, plate_w, DUEL_HEADER_H - 12.0);
    draw_duel_plate(left_plate, duel.attacker.is_hero);
    draw_duel_plate(right_plate, duel.defender.is_hero);

    let icon_size = 72.0;
    let icon_y = y + (DUEL_HEADER_H - icon_size) / 2.0;
    let left_icon = Rect::new(x + 12.0, icon_y, icon_size, icon_size);
    let right_icon = Rect::new(x + w - 12.0 - icon_size, icon_y, icon_size, icon_size);
    let text_w = ((cx - 48.0) - (x + 96.0)).max(80.0);
    let left_text_x = x + 96.0;
    let right_text_x = cx + 48.0;

    draw_duel_side(
        assets,
        &duel.attacker,
        left_icon,
        left_text_x,
        text_w,
        duel.attacker_role,
        landed,
        0,
        false,
    );
    draw_duel_side(
        assets,
        &duel.defender,
        right_icon,
        right_text_x,
        text_w,
        duel.defender_role,
        landed,
        duel.damage,
        duel.killed,
    );

    let cy = y + DUEL_HEADER_H / 2.0;
    draw_circle(cx + 1.5, cy + 2.0, 35.0, super::theme::active().shadow_deep);
    draw_circle(cx, cy, 34.0, super::theme::active().wood);
    draw_circle(cx, cy, 30.5, super::theme::active().wood_dark);
    draw_circle_lines(cx, cy, 34.0, 2.0, super::theme::active().gold);
    draw_circle_lines(
        cx,
        cy,
        29.5,
        1.0,
        super::theme::with_alpha(super::theme::active().bronze, 0.9),
    );
    let sword_size = 58.0;
    crate::gfx::assets::draw_fit(
        assets,
        "images/Combat/espadas_cruzadas.png",
        cx - sword_size / 2.0,
        cy - sword_size / 2.0,
        sword_size,
        sword_size,
    );
    draw_diamond(cx, y + 8.0, 3.0, super::theme::active().gold);
    draw_diamond(
        cx,
        y + DUEL_HEADER_H - 8.0,
        3.0,
        super::theme::active().gold,
    );
}

/// Bandeja de dados: un único botón inferior empieza como «¡TIRAR!» y, tras
/// caer los dados, pasa a «OK». Ataque arriba y defensa debajo, cada fila
/// con su veredicto y el resultado al final.
fn draw_dice_tray(game: &mut GameState, ui: &mut UiState, assets: &Assets) {
    let Some(roll) = ui.dice_queue.front().cloned() else {
        ui.close_modal();
        return;
    };
    let now = get_time();
    let roll_duration: f64 = if ui.reduce_motion { 0.0 } else { 0.9 };
    let rolling = ui.dice_rolling;

    let defense_slots = roll.faces2.len().max(roll.faces2_slots);
    let has_defense_row = defense_slots > 0 || !roll.faces2.is_empty();
    let n: usize = roll.faces.len() + if has_defense_row { defense_slots } else { 0 };
    let needs_roll = n > 0;
    let rows_data: Vec<(&[DiceFaceView], usize)> = if n == 0 {
        Vec::new()
    } else if has_defense_row {
        vec![
            (roll.faces.as_slice(), roll.faces.len()),
            (roll.faces2.as_slice(), defense_slots),
        ]
    } else {
        vec![(roll.faces.as_slice(), roll.faces.len())]
    };
    let die = if n > 6 { 48.0 } else { 62.0 };
    let per_row = 4usize;
    let landed = if needs_roll {
        rolling && now >= ui.dice_land_at
    } else {
        true
    };

    // El alto se calcula con el flujo real de elementos para que el botón OK
    // y la ayuda inferior queden siempre dentro del marco principal.
    const TOP_PAD: f32 = 12.0;
    const DUEL_GAP: f32 = 10.0;
    const SECTION_GAP: f32 = 12.0;
    const ROW_LABEL_H: f32 = 24.0;
    const ROW_GAP: f32 = 10.0;
    const TRAY_PAD: f32 = 12.0;
    const RESULT_H: f32 = 30.0;
    const RESULT_GAP: f32 = 8.0;
    const OK_H: f32 = 46.0;
    const OK_GAP: f32 = 10.0;
    const HINT_H: f32 = 18.0;
    let row_heights: Vec<f32> = rows_data
        .iter()
        .map(|(_, len)| {
            let label = if rows_data.len() > 1 {
                ROW_LABEL_H
            } else {
                0.0
            };
            let row_lines = (*len).div_ceil(per_row).max(1) as f32;
            label + row_lines * (die + 10.0) - 10.0
        })
        .collect();
    let rows_total =
        row_heights.iter().sum::<f32>() + row_heights.len().saturating_sub(1) as f32 * ROW_GAP;
    let tray_h = if rows_data.is_empty() {
        0.0
    } else {
        TRAY_PAD * 2.0 + rows_total
    };
    let mut body_h = TOP_PAD;
    if roll.duel.is_some() {
        body_h += DUEL_HEADER_H + DUEL_GAP;
    }
    if tray_h > 0.0 {
        body_h += tray_h + SECTION_GAP;
    }
    body_h += RESULT_H + RESULT_GAP;
    body_h += OK_H + OK_GAP + HINT_H;

    let w = 620.0_f32.min(screen_width() - 40.0);
    let h = (body_h + 66.0).clamp(240.0, screen_height() - 60.0);
    let title = match &roll.duel {
        Some(_) if roll.title.starts_with("Enfrentamiento:") => "Enfrentamiento",
        _ => roll.title.as_str(),
    };
    let area = super::menu::modal_frame(title, w, h);

    let mouse = mouse_position();
    let mp = vec2(mouse.0, mouse.1);
    let clicked = is_mouse_button_pressed(MouseButton::Left);
    let mut do_roll = false;
    let mut do_next = false;

    let mut y = area.y + TOP_PAD;
    if let Some(duel) = &roll.duel {
        draw_duel_header(assets, area.x, y, area.w, duel, landed);
        y += DUEL_HEADER_H + DUEL_GAP;
    }
    if tray_h > 0.0 {
        let tray_rect = Rect::new(area.x + 8.0, y, area.w - 16.0, tray_h);
        draw_felt_tray(tray_rect);
        let mut ry = tray_rect.y + TRAY_PAD;
        for (ri, (faces, len)) in rows_data.iter().enumerate() {
            let len = *len;
            if rows_data.len() > 1 {
                let label = if ri == 0 { "ATAQUE" } else { "DEFENSA" };
                let cx = area.x + area.w / 2.0;
                super::menu::text_centered(
                    label,
                    cx,
                    ry + 16.0,
                    15.0,
                    super::theme::active().gold_hi,
                );
                let tw =
                    measure_text(label, None, super::menu::scaled(15.0).round() as u16, 1.0).width;
                let line_col = super::theme::with_alpha(super::theme::active().gold, 0.45);
                let ly = ry + 11.0;
                draw_line(
                    cx - tw / 2.0 - 10.0,
                    ly,
                    (cx - tw / 2.0 - 10.0 - 70.0).max(tray_rect.x + 14.0),
                    ly,
                    1.0,
                    line_col,
                );
                draw_line(
                    cx + tw / 2.0 + 10.0,
                    ly,
                    (cx + tw / 2.0 + 10.0 + 70.0).min(tray_rect.x + tray_rect.w - 14.0),
                    ly,
                    1.0,
                    line_col,
                );
                ry += ROW_LABEL_H;
            }
            let per = len.min(per_row).max(1);
            let row_w = per as f32 * (die + 10.0) - 10.0;
            let sx = area.x + (area.w - row_w) / 2.0;
            let rows_here = len.div_ceil(per_row).max(1);
            for i in 0..len {
                let shown: Option<&str> = if !rolling {
                    Some(crate::gfx::assets::blank_die())
                } else if !landed {
                    match faces.get(i) {
                        Some(DiceFaceView::Combat(_)) | None => Some(
                            [
                                "images/dice/skull.png",
                                "images/dice/white_shield.png",
                                "images/dice/black_shield.png",
                            ][macroquad::rand::gen_range(0, 3)],
                        ),
                        Some(DiceFaceView::Red(_)) => {
                            Some(match macroquad::rand::gen_range(1, 7) {
                                1 => "images/dice/red_1.png",
                                2 => "images/dice/red_2.png",
                                3 => "images/dice/red_3.png",
                                4 => "images/dice/red_4.png",
                                5 => "images/dice/red_5.png",
                                _ => "images/dice/red_6.png",
                            })
                        }
                    }
                } else if let Some(face) = faces.get(i) {
                    face.png()
                } else {
                    Some(crate::gfx::assets::blank_die())
                };
                let col = i % per_row;
                let row = i / per_row;
                let dx = sx + col as f32 * (die + 10.0);
                let dy = ry + row as f32 * (die + 10.0);
                if let Some(path) = shown {
                    let (scale, bounce) = tray_die_motion(
                        ui.reduce_motion,
                        rolling,
                        landed,
                        now,
                        ui.dice_land_at,
                        roll_duration,
                        i,
                    );
                    draw_tray_die(assets, path, dx, dy, die, scale, bounce);
                }
            }
            ry += rows_here as f32 * (die + 10.0) - 10.0;
            if ri + 1 < rows_data.len() {
                ry += ROW_GAP;
            }
        }
        y += tray_h + SECTION_GAP;
    }

    if landed {
        let result = super::menu::ellipsis(&roll.result, area.w - 52.0, 19);
        let rr = Rect::new(area.x + 8.0, y, area.w - 16.0, RESULT_H);
        draw_rectangle(
            rr.x + 1.5,
            rr.y + 2.0,
            rr.w,
            rr.h,
            super::theme::with_alpha(super::theme::active().void, 0.35),
        );
        draw_rectangle(
            rr.x,
            rr.y,
            rr.w,
            rr.h,
            super::theme::with_alpha(super::theme::active().panel, 0.94),
        );
        draw_rectangle(
            rr.x + 1.5,
            rr.y + 1.5,
            rr.w - 3.0,
            1.0,
            super::theme::with_alpha(super::theme::active().gold_hi, 0.12),
        );
        draw_rectangle_lines(
            rr.x,
            rr.y,
            rr.w,
            rr.h,
            1.0,
            super::theme::with_alpha(super::theme::active().bronze, 0.9),
        );
        super::menu::text_centered(
            &result,
            rr.x + rr.w / 2.0,
            rr.y + rr.h / 2.0 + 6.5,
            19.0,
            super::theme::active().gold_hi,
        );
    }
    y += RESULT_H + RESULT_GAP;

    // Un solo botón en la parte inferior: primero es «¡TIRAR!» (habilitado)
    // y, mientras ruedan los dados, queda deshabilitado; al caer cambia a
    // «OK» para confirmar. En tiradas sin dados (p. ej. hechizo sin tirada)
    // ya aparece directamente como «OK».
    let before_roll = needs_roll && !ui.dice_rolling;
    let can_confirm = !needs_roll || landed;
    let button_label = if needs_roll && !landed {
        "¡TIRAR!"
    } else {
        "OK"
    };
    let button_enabled = before_roll || can_confirm;
    let ok_rect = Rect::new(area.x + area.w / 2.0 - 120.0, y, 240.0, OK_H);
    if tray_button(ok_rect, button_label, button_enabled, mp, clicked) {
        if before_roll {
            do_roll = true;
        } else if can_confirm {
            do_next = true;
        }
    }
    y += OK_H + OK_GAP;
    super::menu::text_centered(
        "Enter: tirar / continuar",
        area.x + area.w / 2.0,
        y + 13.0,
        13.0,
        super::menu::MUTED,
    );

    if do_roll {
        ui.dice_rolling = true;
        ui.dice_land_at = now + roll_duration;
    }
    if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
        if !needs_roll {
            do_next = true;
        } else if !ui.dice_rolling {
            ui.dice_rolling = true;
            ui.dice_land_at = now + roll_duration;
        } else if now >= ui.dice_land_at {
            do_next = true;
        }
    }
    if is_key_pressed(KeyCode::Escape) {
        // La bandeja es obligatoria: Esc no la cierra.
        ui.status = "Hay que ver la tirada (Enter).".to_string();
    }
    if do_next {
        ui.dice_queue.pop_front();
        ui.dice_rolling = false;
        if ui.dice_queue.is_empty() {
            ui.close_modal();
            ui.dead_ghosts.clear();
            let silent = std::mem::take(&mut ui.pending_commit_silent);
            let pending = std::mem::take(&mut ui.pending_commit);
            for event in &pending {
                ui.status = super::panels::clean(&event.text());
            }
            super::panels::push_log(ui, &pending);
            if !silent {
                super::panels::push_notices(ui, game, &pending);
            }
            super::panels::push_events(ui, game, &pending);
            super::open_ready_modal(game, ui);
        }
    }
}

/// Lista genérica con el estilo de los menús (hover, teclado y scroll).
fn modal_list(
    ui: &mut UiState,
    title: &str,
    names: &[String],
    mut on_pick: impl FnMut(&mut UiState, usize),
) {
    match super::menu::list_modal(ui, title, names) {
        super::menu::ListResult::Pick(i) => {
            let modal_was = ui.modal;
            on_pick(ui, i);
            // Si la acción no abrió otro modal, cerrar.
            if ui.modal == modal_was {
                ui.close_modal();
            }
        }
        super::menu::ListResult::Cancel => ui.close_modal(),
        super::menu::ListResult::None => {}
    }
}

fn holy_water_modal(game: &GameState, ui: &mut UiState) {
    let Some(id) = game.current_hero_id() else {
        ui.close_modal();
        return;
    };
    let here = match game.board.entity(id) {
        Some(hero) => hero.position,
        None => {
            ui.close_modal();
            return;
        }
    };
    let targets: Vec<(crate::entity::EntityId, String)> = game
        .board
        .living_enemies()
        .into_iter()
        .filter_map(|enemy| {
            game.board.entity(enemy).and_then(|e| {
                let undead = matches!(
                    crate::entity::enemy::normalize_race(&e.identity.race).as_str(),
                    "skeleton" | "zombie" | "mummy"
                );
                if undead
                    && here.is_orthogonal_adjacent(&e.position)
                    && game.board.line_of_sight(here, e.position)
                {
                    Some((enemy, e.name().to_string()))
                } else {
                    None
                }
            })
        })
        .collect();
    let names: Vec<String> = targets.iter().map(|(_, name)| name.clone()).collect();
    modal_list(ui, "Agua Bendita (mata no-muertos)", &names, |ui, i| {
        let current: Vec<crate::entity::EntityId> = game
            .board
            .living_enemies()
            .into_iter()
            .filter(|enemy| {
                game.board.entity(*enemy).is_some_and(|e| {
                    matches!(
                        crate::entity::enemy::normalize_race(&e.identity.race).as_str(),
                        "skeleton" | "zombie" | "mummy"
                    ) && here.is_orthogonal_adjacent(&e.position)
                })
            })
            .collect();
        if let Some(target) = current.get(i).copied() {
            ui.push(crate::Action::UseHolyWater { target });
        }
    });
}

/// Reparto de los 3 puntos de daño de Luz purificadora entre enemigos visibles.
fn draw_prayer_light(ui: &mut UiState) {
    let pal = super::theme::active();
    let Some(mut picker) = ui.light_picker.take() else {
        ui.close_modal();
        return;
    };
    let rows = picker.targets.len();
    if rows == 0 {
        ui.close_modal();
        return;
    }
    let width = (screen_width() - 48.0).min(640.0);
    let row_h = 54.0;
    let height = (rows as f32 * row_h + 232.0).clamp(260.0, screen_height() - 60.0);
    let area = super::menu::modal_frame("Luz purificadora — reparte 3 puntos", width, height);
    let mouse = mouse_position();
    let mp = vec2(mouse.0, mouse.1);
    let clicked = is_mouse_button_pressed(MouseButton::Left);
    let moved = mouse_delta_position().length() > 0.1;
    let used: u8 = picker.alloc.iter().sum();
    let remaining = 3u8.saturating_sub(used);

    super::menu::text(
        &format!(
            "Reparte exactamente 3 puntos de daño entre enemigos visibles · quedan {remaining}"
        ),
        area.x + 4.0,
        area.y + 18.0,
        16.0,
        if remaining == 0 {
            pal.gold_hi
        } else {
            pal.text
        },
    );

    let list_top = area.y + 32.0;
    let list_h = (area.h - 40.0 - 72.0).max(row_h);
    let visible = ((list_h / row_h).floor() as usize).max(1);
    picker.row = picker.row.min(rows.saturating_sub(1));
    super::ui::wheel_scroll(&mut ui.modal_scroll, rows, visible);
    if picker.row < ui.modal_scroll {
        ui.modal_scroll = picker.row;
    } else if picker.row >= ui.modal_scroll + visible {
        ui.modal_scroll = picker.row + 1 - visible;
    }
    ui.modal_scroll = ui.modal_scroll.min(rows.saturating_sub(visible));

    if is_key_pressed(KeyCode::Up) && picker.row > 0 {
        picker.row -= 1;
    }
    if is_key_pressed(KeyCode::Down) && picker.row + 1 < rows {
        picker.row += 1;
    }
    if is_key_pressed(KeyCode::Left) && picker.alloc[picker.row] > 0 {
        picker.alloc[picker.row] -= 1;
    }
    if is_key_pressed(KeyCode::Right) && remaining > 0 {
        picker.alloc[picker.row] += 1;
    }
    let used: u8 = picker.alloc.iter().sum();
    let remaining = 3u8.saturating_sub(used);

    for slot in 0..visible {
        let i = ui.modal_scroll + slot;
        if i >= rows {
            break;
        }
        let r = Rect::new(area.x, list_top + slot as f32 * row_h, area.w, row_h - 6.0);
        let hover = super::ui::point_in(r, mp);
        if hover && moved {
            picker.row = i;
        }
        let selected = i == picker.row;
        super::ui::panel_public(r, hover, selected);
        if selected {
            draw_rectangle(r.x, r.y + 4.0, 3.0, r.h - 8.0, pal.gold);
        }
        let plus = Rect::new(r.x + r.w - 44.0, r.y + 8.0, 36.0, 32.0);
        let minus = Rect::new(plus.x - 48.0, r.y + 8.0, 36.0, 32.0);
        let name_w = (minus.x - r.x - 54.0).max(80.0);
        super::menu::text(
            &super::menu::ellipsis(&picker.targets[i].1, name_w, 18),
            r.x + 14.0,
            r.y + 29.0,
            18.0,
            if selected || hover {
                pal.gold_hi
            } else {
                pal.text
            },
        );
        super::menu::text_centered(
            &picker.alloc[i].to_string(),
            minus.x - 22.0,
            r.y + 30.0,
            20.0,
            if picker.alloc[i] > 0 {
                pal.gold_hi
            } else {
                pal.text_muted
            },
        );
        let plus_hover = super::ui::point_in(plus, mp);
        if super::ui::button(
            plus,
            "+",
            super::ui::ButtonKind::Secondary,
            plus_hover,
            false,
            remaining > 0,
            clicked,
        ) && remaining > 0
        {
            picker.alloc[i] += 1;
            picker.row = i;
        }
        let minus_hover = super::ui::point_in(minus, mp);
        if super::ui::button(
            minus,
            "−",
            super::ui::ButtonKind::Secondary,
            minus_hover,
            false,
            picker.alloc[i] > 0,
            clicked,
        ) && picker.alloc[i] > 0
        {
            picker.alloc[i] -= 1;
            picker.row = i;
        }
    }

    let btn_y = area.y + area.h - 52.0;
    let cancel = Rect::new(area.x + 8.0, btn_y, 170.0, 42.0);
    let confirm = Rect::new(area.x + area.w - 238.0, btn_y, 230.0, 42.0);
    let used: u8 = picker.alloc.iter().sum();
    let remaining = 3u8.saturating_sub(used);
    let cancel_hover = super::ui::point_in(cancel, mp);
    if super::ui::button(
        cancel,
        "Cancelar (Esc)",
        super::ui::ButtonKind::Secondary,
        cancel_hover,
        false,
        true,
        clicked,
    ) {
        ui.close_modal();
        return;
    }
    let confirm_hover = super::ui::point_in(confirm, mp);
    let label = if remaining == 0 {
        "Lanzar (Enter)".to_string()
    } else {
        format!("Faltan {remaining} punto(s)")
    };
    let confirm_pressed = super::ui::button(
        confirm,
        &label,
        super::ui::ButtonKind::Primary,
        confirm_hover,
        false,
        remaining == 0,
        clicked,
    );
    if remaining == 0
        && (confirm_pressed || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space))
    {
        let allocations: Vec<(crate::entity::EntityId, u8)> = picker
            .targets
            .iter()
            .zip(picker.alloc.iter())
            .filter(|(_, amount)| **amount > 0)
            .map(|((id, _), amount)| (*id, *amount))
            .collect();
        let spell = picker.spell;
        ui.light_picker = None;
        ui.close_modal();
        ui.push(crate::Action::CastLight { spell, allocations });
        return;
    }
    ui.light_picker = Some(picker);
}

/// Elección individual de Cuerpo o Mente para Restauración Divina.
fn draw_prayer_restore(game: &GameState, ui: &mut UiState) {
    let pal = super::theme::active();
    let Some(mut picker) = ui.restore_picker.take() else {
        ui.close_modal();
        return;
    };
    let rows = picker.heroes.len();
    if rows == 0 {
        ui.close_modal();
        return;
    }
    let width = (screen_width() - 48.0).min(640.0);
    let row_h = 58.0;
    let height = (rows as f32 * row_h + 210.0).clamp(240.0, screen_height() - 60.0);
    let area =
        super::menu::modal_frame("Restauración Divina — elige Cuerpo o Mente", width, height);
    let mouse = mouse_position();
    let mp = vec2(mouse.0, mouse.1);
    let clicked = is_mouse_button_pressed(MouseButton::Left);
    let moved = mouse_delta_position().length() > 0.1;

    super::menu::text(
        "Cada héroe afectado recupera 1 Cuerpo o 1 Mente (a tu elección).",
        area.x + 4.0,
        area.y + 18.0,
        16.0,
        pal.text,
    );

    let list_top = area.y + 32.0;
    let list_h = (area.h - 40.0 - 66.0).max(row_h);
    let visible = ((list_h / row_h).floor() as usize).max(1);
    picker.row = picker.row.min(rows.saturating_sub(1));
    super::ui::wheel_scroll(&mut ui.modal_scroll, rows, visible);
    if picker.row < ui.modal_scroll {
        ui.modal_scroll = picker.row;
    } else if picker.row >= ui.modal_scroll + visible {
        ui.modal_scroll = picker.row + 1 - visible;
    }
    ui.modal_scroll = ui.modal_scroll.min(rows.saturating_sub(visible));

    if is_key_pressed(KeyCode::Up) && picker.row > 0 {
        picker.row -= 1;
    }
    if is_key_pressed(KeyCode::Down) && picker.row + 1 < rows {
        picker.row += 1;
    }

    for slot in 0..visible {
        let i = ui.modal_scroll + slot;
        if i >= rows {
            break;
        }
        let (id, name) = &picker.heroes[i];
        let Some(entity) = game.board.entity(*id) else {
            continue;
        };
        let body_missing = entity.vitality.body < entity.vitality.max_body;
        let mind_missing = entity.vitality.mind < entity.vitality.max_mind;
        let r = Rect::new(area.x, list_top + slot as f32 * row_h, area.w, row_h - 6.0);
        let hover = super::ui::point_in(r, mp);
        if hover && moved {
            picker.row = i;
        }
        let selected = i == picker.row;
        super::ui::panel_public(r, hover, selected);
        if selected {
            draw_rectangle(r.x, r.y + 4.0, 3.0, r.h - 8.0, pal.gold);
        }
        let mind_btn = Rect::new(r.x + r.w - 126.0, r.y + 10.0, 114.0, 32.0);
        let body_btn = Rect::new(mind_btn.x - 120.0, r.y + 10.0, 114.0, 32.0);
        let text_w = (body_btn.x - r.x - 24.0).max(90.0);
        super::menu::text(
            &super::menu::ellipsis(name, text_w, 18),
            r.x + 14.0,
            r.y + 23.0,
            18.0,
            if selected || hover {
                pal.gold_hi
            } else {
                pal.text
            },
        );
        super::menu::text(
            &format!(
                "Cuerpo {}/{} · Mente {}/{}",
                entity.vitality.body,
                entity.vitality.max_body,
                entity.vitality.mind,
                entity.vitality.max_mind
            ),
            r.x + 14.0,
            r.y + 42.0,
            13.0,
            pal.text_muted,
        );
        let body_hover = super::ui::point_in(body_btn, mp);
        let body_selected = !picker.mind[i];
        if super::ui::button(
            body_btn,
            "Cuerpo",
            if body_selected {
                super::ui::ButtonKind::Primary
            } else {
                super::ui::ButtonKind::Secondary
            },
            body_hover,
            body_selected,
            body_missing,
            clicked,
        ) && body_missing
        {
            picker.mind[i] = false;
            picker.row = i;
        }
        let mind_hover = super::ui::point_in(mind_btn, mp);
        let mind_selected = picker.mind[i];
        if super::ui::button(
            mind_btn,
            "Mente",
            if mind_selected {
                super::ui::ButtonKind::Primary
            } else {
                super::ui::ButtonKind::Secondary
            },
            mind_hover,
            mind_selected,
            mind_missing,
            clicked,
        ) && mind_missing
        {
            picker.mind[i] = true;
            picker.row = i;
        }
    }

    // Flechas izquierda/derecha cambian la elección de la fila activa.
    let active = picker.row.min(rows - 1);
    if let Some((id, _)) = picker.heroes.get(active)
        && let Some(entity) = game.board.entity(*id)
    {
        if is_key_pressed(KeyCode::Left) && entity.vitality.body < entity.vitality.max_body {
            picker.mind[active] = false;
        }
        if is_key_pressed(KeyCode::Right) && entity.vitality.mind < entity.vitality.max_mind {
            picker.mind[active] = true;
        }
    }

    let btn_y = area.y + area.h - 50.0;
    let cancel = Rect::new(area.x + 8.0, btn_y, 170.0, 42.0);
    let confirm = Rect::new(area.x + area.w - 238.0, btn_y, 230.0, 42.0);
    let cancel_hover = super::ui::point_in(cancel, mp);
    if super::ui::button(
        cancel,
        "Cancelar (Esc)",
        super::ui::ButtonKind::Secondary,
        cancel_hover,
        false,
        true,
        clicked,
    ) {
        ui.close_modal();
        return;
    }
    let confirm_hover = super::ui::point_in(confirm, mp);
    let confirm_pressed = super::ui::button(
        confirm,
        "Conceder (Enter)",
        super::ui::ButtonKind::Primary,
        confirm_hover,
        false,
        true,
        clicked,
    );
    if confirm_pressed || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
        let choices: Vec<(crate::entity::EntityId, bool)> = picker
            .heroes
            .iter()
            .zip(picker.mind.iter())
            .map(|((id, _), mind)| (*id, *mind))
            .collect();
        let spell = picker.spell;
        ui.restore_picker = None;
        ui.close_modal();
        ui.push(crate::Action::CastRestore { spell, choices });
        return;
    }
    ui.restore_picker = Some(picker);
}

/// Elegir un Monstruo visible para un artefacto dirigido.
fn draw_artifact_target(
    game: &mut GameState,
    ui: &mut UiState,
    kind: super::state::ArtifactTargetKind,
) {
    let Some(hero) = game.current_hero() else {
        ui.close_modal();
        return;
    };
    let targets = game.board.visible_enemies(hero.id);
    if targets.is_empty() {
        ui.status = "No hay Monstruos visibles a los que apuntar.".to_string();
        ui.close_modal();
        return;
    }
    let names: Vec<String> = targets
        .iter()
        .filter_map(|id| game.board.entity(*id).map(|e| e.name().to_string()))
        .collect();
    let title = match kind {
        super::state::ArtifactTargetKind::Telekinesis => {
            "Vara de Telekinesis — elige un Monstruo visible"
        }
        super::state::ArtifactTargetKind::DedoAnillo => {
            "Dedo con Anillo (Fuego de la Ira) — elige un Monstruo visible"
        }
    };
    modal_list(ui, title, &names, |ui, i| {
        if let Some(target) = targets.get(i).copied() {
            match kind {
                super::state::ArtifactTargetKind::Telekinesis => {
                    ui.push(crate::Action::UseTelekinesis { target })
                }
                super::state::ArtifactTargetKind::DedoAnillo => {
                    ui.push(crate::Action::UseDedoAnillo { target })
                }
            }
        }
    });
}

/// Modal de Alquimia: consumir Reactivos o elaborar Pociones con el Estuche.
fn draw_alchemy(game: &mut GameState, ui: &mut UiState) {
    use crate::game::alchemy::{ReagentKind, craft_outcome_label};
    let Some(hero) = game.current_hero() else {
        ui.close_modal();
        return;
    };
    let mut options: Vec<(String, crate::Action)> = Vec::new();
    for (i, reagent) in hero.reagents.iter().enumerate() {
        let Some(kind) = ReagentKind::from_id(reagent) else {
            continue;
        };
        if let Some((body, mind)) = kind.consume_heal() {
            options.push((
                format!(
                    "Consumir {}: +{} PC{}",
                    kind.name(),
                    body,
                    if mind > 0 { ", +1 PM" } else { "" }
                ),
                crate::Action::UseReagent { reagent: i },
            ));
        }
        for (choice, outcome) in kind.craft_outcomes().iter().enumerate() {
            let suffix = if hero.reagent_case_uses == 0 {
                " (requiere Estuche de Reactivos)"
            } else {
                ""
            };
            options.push((
                format!(
                    "{} con {}{}",
                    craft_outcome_label(*outcome),
                    kind.name(),
                    suffix
                ),
                crate::Action::CraftPotion { reagent: i, choice },
            ));
        }
    }
    if hero.artifacts.iter().any(|a| a == "cenizas_fenix") {
        let suffix = if hero.reagent_case_uses == 0 {
            " (requiere Estuche de Reactivos)"
        } else {
            ""
        };
        options.push((
            format!("elaborar 5 Pociones de Curación con Cenizas de Fénix{suffix}"),
            crate::Action::CraftWithPhoenixAshes { choice: 0 },
        ));
        options.push((
            format!("elaborar 1 Elixir de Vida con Cenizas de Fénix{suffix}"),
            crate::Action::CraftWithPhoenixAshes { choice: 1 },
        ));
    }
    if options.is_empty() {
        ui.status = "No llevas Reactivos. Búscalos en la misión o empieza con ellos.".to_string();
        ui.close_modal();
        return;
    }
    let names: Vec<String> = options.iter().map(|(label, _)| label.clone()).collect();
    let title = format!(
        "Alquimia — Estuche de Reactivos: {} usos · junto al Banco de Alquimista",
        hero.reagent_case_uses
    );
    modal_list(ui, &title, &names, |ui, i| {
        if let Some((_, action)) = options.get(i) {
            ui.push(action.clone());
        }
    });
}

/// Modal de pociones en tarjetas con icono, cantidad y efecto.
fn draw_potions(game: &mut GameState, ui: &mut UiState) {
    use crate::gfx::item_icons::{draw_potion_bottle, potion_color};
    let Some(hero) = game.current_hero() else {
        ui.close_modal();
        return;
    };
    let hero_id = hero.id;
    let hero_name = hero.name().to_string();
    let admin_ally: Option<(crate::entity::EntityId, String)> = game
        .board
        .entities
        .iter()
        .find(|e| {
            e.is_animal_ally()
                && e.is_alive()
                && game
                    .board
                    .administration_block_reason(hero_id, e.id)
                    .is_none()
        })
        .map(|e| (e.id, e.name().to_string()));
    let mut rows: Vec<(String, String, usize, usize, Color)> = Vec::new();
    for (idx, potion) in hero.potions.iter().enumerate() {
        if let Some(row) = rows.iter_mut().find(|r| r.0 == potion.name) {
            row.3 += 1;
        } else {
            rows.push((
                potion.name.clone(),
                potion.effect_text(),
                idx,
                1,
                potion_color(&potion.name),
            ));
        }
    }
    if rows.is_empty() {
        ui.status = "No llevas pociones.".to_string();
        ui.close_modal();
        return;
    }
    let row_h = 58.0;
    let area = super::menu::modal_frame(
        &format!("Pociones — {hero_name}"),
        (screen_width() - 60.0).min(700.0),
        (rows.len() as f32 * row_h + 120.0).clamp(220.0, screen_height() - 70.0),
    );
    let mouse = mouse_position();
    let mp = vec2(mouse.0, mouse.1);
    let clicked = is_mouse_button_pressed(MouseButton::Left);
    if ui.modal_index >= rows.len() {
        ui.modal_index = rows.len() - 1;
    }
    let mut y = area.y + 14.0;
    for (i, (name, effect, _idx, count, color)) in rows.iter().enumerate() {
        let titulo = crate::game::cartas::titulo_o(name, name);
        let texto = crate::game::cartas::texto_o(name, effect);
        let r = Rect::new(area.x, y, area.w, row_h - 6.0);
        let hover = mp.x >= r.x && mp.x <= r.x + r.w && mp.y >= r.y && mp.y <= r.y + r.h;
        let selected = i == ui.modal_index || hover;
        draw_rectangle(
            r.x,
            r.y,
            r.w,
            r.h,
            if selected {
                super::menu::PANEL_HOVER
            } else {
                super::menu::PANEL
            },
        );
        draw_rectangle_lines(
            r.x,
            r.y,
            r.w,
            r.h,
            1.0,
            if i == ui.modal_index {
                super::theme::active().gold
            } else {
                super::theme::active().bronze
            },
        );
        draw_potion_bottle(Rect::new(r.x + 10.0, r.y + 6.0, 42.0, 42.0), *color);
        super::menu::text(
            &format!("{}. {}", i + 1, titulo),
            r.x + 64.0,
            r.y + 24.0,
            18.0,
            if selected {
                super::theme::active().gold
            } else {
                macroquad::prelude::WHITE
            },
        );
        super::menu::text(
            &super::menu::ellipsis(texto, r.w - 260.0, 13),
            r.x + 64.0,
            r.y + 43.0,
            13.0,
            super::menu::MUTED,
        );
        if *count > 1 {
            super::menu::text(
                &format!("x{count}"),
                r.x + r.w - 52.0,
                r.y + 34.0,
                18.0,
                super::theme::active().gold,
            );
        }
        if hover && clicked {
            ui.modal_index = i;
            if let Some((_, _, idx, _, _)) = rows.get(i) {
                ui.push(crate::Action::DrinkPotion { potion: *idx });
            }
            ui.close_modal();
            return;
        }
        y += row_h;
    }
    let footer = if let Some((_, ally_name)) = &admin_ally {
        format!("↑ ↓ elegir · Enter beber · A administrar a {ally_name} · Esc cerrar")
    } else {
        "↑ ↓ elegir · 1-9 beber · Enter beber · Esc cerrar".to_string()
    };
    super::menu::text_centered(
        &footer,
        area.x + area.w / 2.0,
        area.y + area.h - 12.0,
        14.0,
        super::menu::MUTED,
    );
    if is_key_pressed(KeyCode::Up) && ui.modal_index > 0 {
        ui.modal_index -= 1;
    }
    if is_key_pressed(KeyCode::Down) && ui.modal_index + 1 < rows.len() {
        ui.modal_index += 1;
    }
    let mut drink_index = None;
    for (i, code) in [
        KeyCode::Key1,
        KeyCode::Key2,
        KeyCode::Key3,
        KeyCode::Key4,
        KeyCode::Key5,
        KeyCode::Key6,
        KeyCode::Key7,
        KeyCode::Key8,
        KeyCode::Key9,
    ]
    .into_iter()
    .enumerate()
    {
        if i < rows.len() && is_key_pressed(code) {
            drink_index = Some(i);
        }
    }
    if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
        drink_index = Some(ui.modal_index);
    }
    if let Some(i) = drink_index {
        if let Some((_, _, idx, _, _)) = rows.get(i) {
            ui.push(crate::Action::DrinkPotion { potion: *idx });
            ui.close_modal();
        }
        return;
    }
    if is_key_pressed(KeyCode::A)
        && let Some((ally, _)) = admin_ally
        && let Some((_, _, idx, _, _)) = rows.get(ui.modal_index)
    {
        ui.push(crate::Action::AdministerPotion { ally, potion: *idx });
        ui.close_modal();
        return;
    }
    if is_key_pressed(KeyCode::Escape) {
        ui.close_modal();
    }
}

/// Ficha completa del héroe: retrato, estadísticas, equipo, mochila y artefactos.
enum SheetRow {
    Header(&'static str),
    Weapon {
        idx: usize,
        name: String,
        details: String,
        equipped: bool,
    },
    Armor {
        idx: usize,
        name: String,
        worn: bool,
        icon: super::item_icons::ItemIcon,
    },
    Plain {
        icon: Option<super::item_icons::ItemIcon>,
        potion: Option<String>,
        text: String,
        color: Color,
    },
}

fn draw_character_sheet(game: &mut GameState, ui: &mut UiState, assets: &Assets) {
    let pal = super::theme::active();
    let Some(hero) = game.current_hero() else {
        ui.close_modal();
        return;
    };
    let mut filter = match ui.modal {
        Modal::Equipment { filter } => filter,
        _ => super::state::ItemFilter::All,
    };
    let hero_name = hero.name().to_string();
    let class = crate::entity::hero::display_name(&hero.identity.race, &hero.identity.class);
    let area = super::menu::modal_frame(
        &format!("Personaje — {hero_name}"),
        (screen_width() - 40.0).min(940.0),
        (screen_height() - 60.0).clamp(420.0, 720.0),
    );
    let mouse = mouse_position();
    let mp = vec2(mouse.0, mouse.1);
    let clicked = is_mouse_button_pressed(MouseButton::Left);

    // --- Columna izquierda: retrato y estadísticas ---
    let left_w = 258.0_f32.min(area.w * 0.32);
    let left = Rect::new(area.x + 8.0, area.y + 6.0, left_w, area.h - 62.0);
    draw_rectangle(left.x, left.y, left.w, left.h, pal.panel);
    draw_rectangle_lines(left.x, left.y, left.w, left.h, 1.0, pal.bronze);
    let portrait = (left.w - 32.0).min(190.0);
    let portrait_x = left.x + (left.w - portrait) / 2.0;
    let portrait_y = left.y + 10.0;
    if let Some(path) = super::assets::hero_icon(&hero.identity.class) {
        super::assets::draw_fit(assets, path, portrait_x, portrait_y, portrait, portrait);
    } else {
        draw_rectangle(
            portrait_x,
            portrait_y,
            portrait,
            portrait,
            super::theme::active().track,
        );
        super::menu::text_centered(
            &hero_name,
            portrait_x + portrait / 2.0,
            portrait_y + portrait / 2.0,
            24.0,
            pal.gold,
        );
    }
    let mut y = portrait_y + portrait + 18.0;
    super::menu::text_centered(&class, left.x + left.w / 2.0, y, 20.0, pal.gold);
    y += 22.0;
    let bar_w = left.w - 36.0;
    let bar_x = left.x + 18.0;
    for (label, value, max, color) in [
        (
            "Cuerpo",
            hero.vitality.body,
            hero.vitality.max_body,
            if ui.colorblind {
                super::theme::active().attack
            } else {
                pal.danger
            },
        ),
        (
            "Mente",
            hero.vitality.mind,
            hero.vitality.max_mind,
            pal.arcane,
        ),
    ] {
        super::menu::text(&format!("{label} {value}/{max}"), bar_x, y, 14.0, pal.text);
        y += 8.0;
        draw_rectangle(bar_x, y, bar_w, 9.0, super::theme::active().track);
        let ratio = if max > 0 {
            value as f32 / max as f32
        } else {
            0.0
        };
        draw_rectangle(bar_x, y, bar_w * ratio.clamp(0.0, 1.0), 9.0, color);
        y += 22.0;
    }
    super::menu::text(
        &format!(
            "Ataque {}D · Defensa {}D",
            hero.attack_dice(),
            hero.defense_dice()
        ),
        bar_x,
        y,
        14.0,
        pal.text,
    );
    y += 19.0;
    super::menu::text(&format!("Oro: {}", hero.gold), bar_x, y, 14.0, pal.gold_hi);
    y += 19.0;
    let weapon_line = hero
        .weapon
        .as_ref()
        .map(|w| {
            format!(
                "{} ({}D{})",
                w.name,
                w.attack_dice,
                if w.blunt { ", contundente" } else { "" }
            )
        })
        .unwrap_or_else(|| "Sin arma".to_string());
    for line in super::menu::wrap_all(&format!("Arma: {weapon_line}"), bar_w, 13) {
        if y > left.y + left.h - 10.0 {
            break;
        }
        super::menu::text(&line, bar_x, y, 13.0, pal.text_muted);
        y += 18.0;
    }

    // --- Columna derecha: filtro fijo + lista con scroll ---
    let right = Rect::new(
        area.x + left_w + 16.0,
        area.y + 6.0,
        area.w - left_w - 24.0,
        area.h - 62.0,
    );
    draw_rectangle(right.x, right.y, right.w, right.h, pal.panel);
    draw_rectangle_lines(right.x, right.y, right.w, right.h, 1.0, pal.bronze);
    let text_x = right.x + 12.0;
    let text_w = right.w - 24.0;
    if is_key_pressed(KeyCode::F) {
        let pos = super::state::ItemFilter::ALL
            .iter()
            .position(|candidate| *candidate == filter)
            .unwrap_or(0);
        filter = super::state::ItemFilter::ALL[(pos + 1) % super::state::ItemFilter::ALL.len()];
        ui.sheet_scroll = 0;
    }
    // Calcula posiciones de las pestañas de filtro (pueden ocupar varias filas).
    let filter_label = "Filtro (F):";
    let filter_label_w = measure_text(
        filter_label,
        None,
        super::menu::scaled(13.0).round() as u16,
        1.0,
    )
    .width
        + 8.0;
    let mut filter_rects: Vec<Rect> = Vec::new();
    let mut fx = text_x + filter_label_w;
    let mut fy = right.y + 10.0;
    for candidate in super::state::ItemFilter::ALL {
        let label = candidate.label();
        let bw = measure_text(label, None, 12, 1.0).width + 14.0;
        if fx + bw > text_x + text_w {
            fx = text_x;
            fy += 22.0;
        }
        filter_rects.push(Rect::new(fx, fy, bw, 20.0));
        fx += bw + 5.0;
    }
    let filter_label_y = filter_rects.first().map(|r| r.y).unwrap_or(right.y + 10.0) + 14.0;
    super::menu::text(filter_label, text_x, filter_label_y, 13.0, pal.gold);
    for (i, candidate) in super::state::ItemFilter::ALL.iter().enumerate() {
        let r = filter_rects[i];
        let hover = super::ui::point_in(r, mp);
        let selected = *candidate == filter;
        super::ui::beveled_panel(
            r,
            if selected || hover {
                pal.panel_hi
            } else {
                pal.panel
            },
            if selected { pal.gold } else { pal.bronze },
            selected,
        );
        super::menu::text_centered(
            candidate.label(),
            r.x + r.w / 2.0,
            r.y + 14.0,
            12.0,
            if selected { pal.gold_hi } else { pal.text },
        );
        if hover && clicked && !selected {
            filter = *candidate;
            ui.sheet_scroll = 0;
        }
    }
    let filter_bottom = fy + 26.0;
    let list_top = filter_bottom + 4.0;
    let list_bottom = right.y + right.h - 8.0;
    let list_h = (list_bottom - list_top).max(40.0);

    let show_all = filter == super::state::ItemFilter::All;
    let show = |category: super::state::ItemFilter| show_all || filter == category;
    let mut rows: Vec<SheetRow> = Vec::new();
    // Equipo / armas.
    if show(super::state::ItemFilter::Weapons) {
        rows.push(SheetRow::Header("EQUIPO (clic o 1-9 para empuñar)"));
        let equipped = hero.weapon.as_ref().map(|w| w.name.clone());
        if hero.weapons.is_empty() {
            rows.push(SheetRow::Plain {
                icon: None,
                potion: None,
                text: "  (sin armas en la mochila)".to_string(),
                color: pal.text_muted,
            });
        } else {
            for (i, weapon) in hero.weapons.iter().enumerate() {
                let is_equipped = Some(&weapon.name) == equipped.as_ref();
                let equipped_dice = hero
                    .weapon
                    .as_ref()
                    .map(|w| w.attack_dice as i32)
                    .unwrap_or(1);
                let delta = weapon.attack_dice as i32 - equipped_dice;
                let delta_text = if is_equipped || delta == 0 {
                    String::new()
                } else {
                    format!("  ({delta:+} dados)")
                };
                let weapon_title = crate::game::cartas::titulo_o(&weapon.name, &weapon.name);
                let details = format!(
                    "{}D{}{}{}",
                    weapon.attack_dice,
                    if weapon.allows_diagonal {
                        " · diagonal"
                    } else {
                        ""
                    },
                    if weapon.is_ranged() {
                        " · distancia"
                    } else {
                        ""
                    },
                    delta_text
                );
                rows.push(SheetRow::Weapon {
                    idx: i,
                    name: weapon_title.to_string(),
                    details,
                    equipped: is_equipped,
                });
            }
        }
    }
    if show(super::state::ItemFilter::Armor) {
        rows.push(SheetRow::Header("ARMADURA (clic o 1-9 para poner/guardar)"));
        let armor_total = hero.armor_item_count();
        if armor_total == 0 {
            rows.push(SheetRow::Plain {
                icon: None,
                potion: None,
                text: "  (sin armadura)".to_string(),
                color: pal.text_muted,
            });
        } else {
            for idx in 0..armor_total {
                let Some((piece, worn)) = hero.armor_item_at(idx) else {
                    break;
                };
                let name = crate::game::shop::armor_item(piece)
                    .map(|item| item.name)
                    .unwrap_or_else(|| piece.to_string());
                let icon = match piece {
                    "helmet" => super::item_icons::ItemIcon::Helmet,
                    "shield" => super::item_icons::ItemIcon::Shield,
                    _ => super::item_icons::ItemIcon::Armor,
                };
                rows.push(SheetRow::Armor {
                    idx,
                    name,
                    worn,
                    icon,
                });
            }
        }
    }
    let show_backpack = !matches!(
        filter,
        super::state::ItemFilter::Weapons | super::state::ItemFilter::Armor
    );
    if show_backpack {
        rows.push(SheetRow::Header("MOCHILA"));
        let start_len = rows.len();
        if show(super::state::ItemFilter::Potions) {
            for potion in &hero.potions {
                let potion_title = crate::game::cartas::titulo_o(&potion.name, &potion.name);
                rows.push(SheetRow::Plain {
                    icon: Some(super::item_icons::ItemIcon::Potion),
                    potion: Some(potion.name.clone()),
                    text: format!("Poción: {potion_title}"),
                    color: pal.text,
                });
            }
        }
        if show(super::state::ItemFilter::Scrolls) {
            for scroll in &hero.scrolls {
                let scroll_title = crate::game::cartas::titulo_o(scroll, scroll);
                rows.push(SheetRow::Plain {
                    icon: Some(super::item_icons::ItemIcon::Scroll),
                    potion: None,
                    text: format!("Pergamino: {scroll_title}"),
                    color: pal.text,
                });
            }
        }
        if show(super::state::ItemFilter::Artifacts) {
            for artifact in &hero.artifacts {
                let artifact_title = crate::game::cartas::titulo_o(artifact, artifact);
                rows.push(SheetRow::Plain {
                    icon: Some(super::item_icons::ItemIcon::Artifact),
                    potion: None,
                    text: format!("Artefacto: {artifact_title}"),
                    color: pal.text,
                });
            }
        }
        if show(super::state::ItemFilter::Tools) {
            if hero.has_tools {
                rows.push(SheetRow::Plain {
                    icon: Some(super::item_icons::ItemIcon::Tools),
                    potion: None,
                    text: "Herramientas de trampas".to_string(),
                    color: pal.text,
                });
            }
            if hero.holy_water > 0 {
                rows.push(SheetRow::Plain {
                    icon: Some(super::item_icons::ItemIcon::HolyWater),
                    potion: None,
                    text: format!("Agua Bendita: {}", hero.holy_water),
                    color: pal.text,
                });
            }
            if hero.stimulant_salts > 0 {
                rows.push(SheetRow::Plain {
                    icon: Some(super::item_icons::ItemIcon::Tools),
                    potion: None,
                    text: format!(
                        "Sales Estimulantes: {} (I inhalar o curar aliado adyacente)",
                        hero.stimulant_salts
                    ),
                    color: pal.text,
                });
            }
            if hero.water_orbs > 0 {
                rows.push(SheetRow::Plain {
                    icon: Some(super::item_icons::ItemIcon::Tools),
                    potion: None,
                    text: format!("Orbes de Respiración Acuática: {}", hero.water_orbs),
                    color: pal.text,
                });
            }
            if hero.abrojos > 0 {
                rows.push(SheetRow::Plain {
                    icon: Some(super::item_icons::ItemIcon::Tools),
                    potion: None,
                    text: format!("Abrojos: {} (F para colocar)", hero.abrojos),
                    color: pal.text,
                });
            }
            if hero.smoke_bombs > 0 {
                rows.push(SheetRow::Plain {
                    icon: Some(super::item_icons::ItemIcon::Tools),
                    potion: None,
                    text: format!("Bombas de Humo: {} (N para lanzar)", hero.smoke_bombs),
                    color: pal.text,
                });
            }
            if hero.reagent_case_uses > 0 {
                rows.push(SheetRow::Plain {
                    icon: Some(super::item_icons::ItemIcon::Tools),
                    potion: None,
                    text: format!(
                        "Estuche de Reactivos: {} usos (L alquimia)",
                        hero.reagent_case_uses
                    ),
                    color: pal.text,
                });
            }
            for reagent in &hero.reagents {
                let label = crate::game::alchemy::ReagentKind::from_id(reagent)
                    .map(|r| r.name().to_string())
                    .unwrap_or_else(|| reagent.clone());
                rows.push(SheetRow::Plain {
                    icon: Some(super::item_icons::ItemIcon::Tools),
                    potion: None,
                    text: format!("Reactivo: {label} (L alquimia)"),
                    color: pal.text,
                });
            }
        }
        if show(super::state::ItemFilter::Mission) && !hero.keys.is_empty() {
            rows.push(SheetRow::Plain {
                icon: Some(super::item_icons::ItemIcon::Artifact),
                potion: None,
                text: format!("Llaves: {}", hero.keys.join(", ")),
                color: pal.gold,
            });
        }
        if rows.len() == start_len {
            rows.push(SheetRow::Plain {
                icon: None,
                potion: None,
                text: "  (vacía)".to_string(),
                color: pal.text_muted,
            });
        }
    }

    let row_h = (super::menu::scaled(15.0) + 8.0).max(24.0);
    let total_h = rows.len() as f32 * row_h;
    let max_scroll = (total_h - list_h).max(0.0);
    let over_list =
        mp.x >= right.x && mp.x <= right.x + right.w && mp.y >= list_top && mp.y <= list_bottom;
    let wheel = mouse_wheel().1;
    if over_list && wheel.abs() > 0.01 {
        let delta = if wheel > 0.0 {
            -row_h * 2.0
        } else {
            row_h * 2.0
        };
        ui.sheet_scroll = ((ui.sheet_scroll as f32 + delta).clamp(0.0, max_scroll)) as usize;
    }
    ui.sheet_scroll = ui.sheet_scroll.min(max_scroll as usize);
    let mut click_action: Option<crate::Action> = None;
    let mut row_y = list_top - ui.sheet_scroll as f32;
    for row in &rows {
        let visible = row_y + row_h > list_top && row_y < list_bottom;
        if visible {
            match row {
                SheetRow::Header(title) => {
                    super::menu::text(title, text_x, row_y + row_h * 0.72, 14.0, pal.gold);
                    draw_rectangle(
                        text_x,
                        row_y + row_h - 3.0,
                        text_w - 12.0,
                        1.0,
                        super::theme::with_alpha(pal.bronze, 0.55),
                    );
                }
                SheetRow::Weapon {
                    idx,
                    name,
                    details,
                    equipped,
                } => {
                    let r = Rect::new(text_x - 4.0, row_y, text_w - 8.0, row_h - 2.0);
                    let hover = super::ui::point_in(r, mp);
                    if *equipped || hover {
                        draw_rectangle(r.x, r.y, r.w, r.h, pal.panel_hi);
                    }
                    super::item_icons::draw_item_icon(
                        super::item_icons::weapon_icon(name),
                        Rect::new(text_x, row_y + (row_h - 18.0) * 0.5, 18.0, 18.0),
                    );
                    super::menu::text(
                        &format!(
                            "{} {}. {}",
                            if *equipped { "●" } else { "○" },
                            idx + 1,
                            name
                        ),
                        text_x + 24.0,
                        row_y + row_h * 0.72,
                        15.0,
                        if *equipped { pal.gold_hi } else { pal.text },
                    );
                    super::menu::text(
                        &super::menu::ellipsis(details, (text_w - 250.0).max(40.0), 12),
                        text_x + (text_w - 130.0).max(120.0),
                        row_y + row_h * 0.72,
                        12.0,
                        pal.text_muted,
                    );
                    if hover && clicked {
                        click_action = Some(crate::Action::EquipWeapon { weapon: *idx });
                    }
                }
                SheetRow::Armor {
                    idx,
                    name,
                    worn,
                    icon,
                } => {
                    let r = Rect::new(text_x - 4.0, row_y, text_w - 8.0, row_h - 2.0);
                    let hover = super::ui::point_in(r, mp);
                    if *worn || hover {
                        draw_rectangle(r.x, r.y, r.w, r.h, pal.panel_hi);
                    }
                    super::item_icons::draw_item_icon(
                        *icon,
                        Rect::new(text_x, row_y + (row_h - 18.0) * 0.5, 18.0, 18.0),
                    );
                    let armor_title = crate::game::cartas::titulo_o(name, name);
                    let suffix = if *worn { "" } else { " (guardada)" };
                    super::menu::text(
                        &format!(
                            "{} {}. {}{}",
                            if *worn { "●" } else { "○" },
                            idx + 1,
                            armor_title,
                            suffix
                        ),
                        text_x + 24.0,
                        row_y + row_h * 0.72,
                        15.0,
                        if *worn { pal.gold_hi } else { pal.text },
                    );
                    if hover && clicked {
                        click_action = Some(crate::Action::ToggleArmor { armor: *idx });
                    }
                }
                SheetRow::Plain {
                    icon,
                    potion,
                    text,
                    color,
                } => {
                    if let Some(potion_name) = potion {
                        super::item_icons::draw_potion_bottle(
                            Rect::new(text_x, row_y + (row_h - 18.0) * 0.5, 18.0, 18.0),
                            super::item_icons::potion_color(potion_name),
                        );
                    } else if let Some(icon) = icon {
                        super::item_icons::draw_item_icon(
                            *icon,
                            Rect::new(text_x, row_y + (row_h - 18.0) * 0.5, 18.0, 18.0),
                        );
                    }
                    super::menu::text(
                        &super::menu::ellipsis(text, text_w - 30.0, 14),
                        if icon.is_some() || potion.is_some() {
                            text_x + 24.0
                        } else {
                            text_x
                        },
                        row_y + row_h * 0.72,
                        14.0,
                        *color,
                    );
                }
            }
        }
        row_y += row_h;
    }
    let track = Rect::new(right.x + right.w - 12.0, list_top, 8.0, list_h);
    if max_scroll > 0.0 {
        draw_rectangle(
            track.x,
            track.y,
            track.w,
            track.h,
            super::theme::with_alpha(super::theme::active().void, 0.9),
        );
        draw_rectangle_lines(track.x, track.y, track.w, track.h, 1.0, pal.bronze);
        let thumb_h = (track.h * (list_h / total_h).min(1.0)).max(26.0);
        let t = (ui.sheet_scroll as f32 / max_scroll).clamp(0.0, 1.0);
        draw_rectangle(
            track.x + 1.0,
            track.y + t * (track.h - thumb_h),
            track.w - 2.0,
            thumb_h,
            pal.gold,
        );
    }
    if let Some(action) = click_action {
        ui.modal = Modal::Equipment { filter };
        ui.push(action);
        return;
    }

    // --- Botones inferiores ---
    let footer_y = area.y + area.h - 48.0;
    super::menu::text(
        "Clic o 1-9 equipar · F filtro · X tirar · V poción · C magia · Esc cerrar",
        area.x + 10.0,
        footer_y + 20.0,
        13.0,
        pal.text_muted,
    );
    let mut buttons = vec![
        ("Tirar (X)", "drop"),
        ("Poción (V)", "potion"),
        ("Magia (C)", "spells"),
    ];
    if hero.artifacts.iter().any(|a| a == "retorno") {
        buttons.push(("Anillo (Y)", "ring"));
    }
    let mut bx = area.x + area.w - 8.0;
    for (label, action) in buttons.iter().rev() {
        let bw = measure_text(label, None, 13, 1.0).width + 18.0;
        let r = Rect::new(bx - bw, footer_y, bw, 30.0);
        let hover = super::ui::point_in(r, mp);
        super::ui::beveled_panel(
            r,
            if hover { pal.panel_hi } else { pal.panel },
            pal.bronze,
            false,
        );
        super::menu::text_centered(label, r.x + r.w / 2.0, r.y + 20.0, 13.0, pal.gold);
        if hover && clicked {
            match *action {
                "drop" => {
                    ui.modal = Modal::Equipment { filter };
                    ui.modal = Modal::DropItem;
                    return;
                }
                "potion" if hero.potions.is_empty() => {
                    ui.status = "No llevas pociones.".to_string();
                }
                "potion" => {
                    ui.modal = Modal::Potion;
                    return;
                }
                "spells" if game.available_casts().is_empty() => {
                    ui.status = "No tienes hechizos ni pergaminos.".to_string();
                }
                "spells" => {
                    ui.modal = Modal::SpellList;
                    return;
                }
                "ring" => {
                    ui.modal = Modal::Equipment { filter };
                    ui.push(crate::Action::UseRingOfReturn);
                    return;
                }
                _ => {}
            }
        }
        bx -= bw + 6.0;
    }
    for (i, code) in [
        KeyCode::Key1,
        KeyCode::Key2,
        KeyCode::Key3,
        KeyCode::Key4,
        KeyCode::Key5,
        KeyCode::Key6,
        KeyCode::Key7,
        KeyCode::Key8,
        KeyCode::Key9,
    ]
    .into_iter()
    .enumerate()
    {
        if !is_key_pressed(code) {
            continue;
        }
        if filter == super::state::ItemFilter::Armor {
            if i < hero.armor_item_count() {
                ui.modal = Modal::Equipment { filter };
                ui.push(crate::Action::ToggleArmor { armor: i });
                return;
            }
        } else if i < hero.weapons.len() {
            ui.modal = Modal::Equipment { filter };
            ui.push(crate::Action::EquipWeapon { weapon: i });
            return;
        }
    }
    if is_key_pressed(KeyCode::X) {
        ui.modal = Modal::Equipment { filter };
        ui.modal = Modal::DropItem;
        return;
    }
    if is_key_pressed(KeyCode::V) {
        if hero.potions.is_empty() {
            ui.status = "No llevas pociones.".to_string();
        } else {
            ui.modal = Modal::Potion;
            return;
        }
    }
    if is_key_pressed(KeyCode::C) {
        if game.available_casts().is_empty() {
            ui.status = "No tienes hechizos ni pergaminos.".to_string();
        } else {
            ui.modal = Modal::SpellList;
            return;
        }
    }
    if is_key_pressed(KeyCode::Y) && hero.artifacts.iter().any(|a| a == "retorno") {
        ui.modal = Modal::Equipment { filter };
        ui.push(crate::Action::UseRingOfReturn);
        return;
    }
    if is_key_pressed(KeyCode::Escape) {
        ui.close_modal();
    }
    if matches!(ui.modal, Modal::Equipment { .. }) {
        ui.modal = Modal::Equipment { filter };
    }
}

/// Elfo: elige uno de los 4 grupos elementales o los 3 hechizos élficos.
fn draw_elf_choice(ui: &mut UiState) {
    use crate::entity::shared::spell::{SpellElement, by_element};
    let group_line = |element: SpellElement| {
        by_element(element)
            .iter()
            .map(|s| s.name.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    };
    let options = vec![
        format!("Fuego (3): {}", group_line(SpellElement::Fire)),
        format!("Agua (3): {}", group_line(SpellElement::Water)),
        format!("Tierra (3): {}", group_line(SpellElement::Earth)),
        format!("Aire (3): {}", group_line(SpellElement::Air)),
        format!(
            "Élfico (3): {}",
            by_element(SpellElement::Elven)
                .iter()
                .take(3)
                .map(|s| s.name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ),
    ];
    modal_list(
        ui,
        "Hechizos del Elfo — elige un grupo para esta misión",
        &options,
        |ui, i| {
            let key = ["fire", "water", "earth", "air", "elven"][i];
            ui.push(crate::Action::ChooseElfSpells {
                element: key.to_string(),
            });
        },
    );
}

/// Mago: elige exactamente 3 de los 4 grupos elementales.
fn draw_mage_choice(ui: &mut UiState) {
    use crate::entity::shared::spell::{SpellElement, by_element};
    let groups = [
        SpellElement::Fire,
        SpellElement::Water,
        SpellElement::Earth,
        SpellElement::Air,
    ];
    let area = super::menu::modal_frame(
        "Hechizos del Mago — elige 3 grupos",
        (screen_width() - 60.0).min(720.0),
        470.0,
    );
    let mouse = mouse_position();
    let mp = vec2(mouse.0, mouse.1);
    let clicked = is_mouse_button_pressed(MouseButton::Left);
    let mut y = area.y + 14.0;
    super::menu::text(
        &format!(
            "Elegidos {}/3 · Espacio o clic para marcar · Enter confirmar",
            ui.mage_selection.len()
        ),
        area.x,
        y,
        16.0,
        super::theme::active().gold,
    );
    y += 14.0;
    let row_h = 58.0;
    for (i, group) in groups.iter().enumerate() {
        let r = Rect::new(area.x, y + i as f32 * row_h, area.w, row_h - 6.0);
        let hover = mp.x >= r.x && mp.x <= r.x + r.w && mp.y >= r.y && mp.y <= r.y + r.h;
        let checked = ui.mage_selection.contains(&i);
        draw_rectangle(
            r.x,
            r.y,
            r.w,
            r.h,
            if hover || i == ui.modal_index {
                super::menu::PANEL_HOVER
            } else {
                super::menu::PANEL
            },
        );
        draw_rectangle_lines(
            r.x,
            r.y,
            r.w,
            r.h,
            1.0,
            if i == ui.modal_index {
                super::theme::active().gold
            } else {
                super::theme::active().bronze
            },
        );
        let mark = if checked { "[X]" } else { "[ ]" };
        super::menu::text(
            mark,
            r.x + 12.0,
            r.y + 22.0,
            18.0,
            super::theme::active().gold,
        );
        super::menu::text(
            group.name(),
            r.x + 54.0,
            r.y + 22.0,
            19.0,
            macroquad::prelude::WHITE,
        );
        let names = by_element(*group)
            .iter()
            .map(|s| s.name.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        super::menu::text(
            &super::menu::ellipsis(&names, r.w - 70.0, 13),
            r.x + 54.0,
            r.y + 41.0,
            13.0,
            super::menu::MUTED,
        );
        if hover && clicked {
            ui.modal_index = i;
            toggle_mage_group(ui, i);
        }
    }
    let btn = Rect::new(
        area.x + area.w / 2.0 - 120.0,
        area.y + area.h - 52.0,
        240.0,
        40.0,
    );
    let hover = mp.x >= btn.x && mp.x <= btn.x + btn.w && mp.y >= btn.y && mp.y <= btn.y + btn.h;
    let ready = ui.mage_selection.len() == 3;
    draw_rectangle(
        btn.x,
        btn.y,
        btn.w,
        btn.h,
        if hover && ready {
            super::menu::PANEL_HOVER
        } else {
            super::menu::PANEL
        },
    );
    draw_rectangle_lines(
        btn.x,
        btn.y,
        btn.w,
        btn.h,
        2.0,
        if ready {
            super::theme::active().gold
        } else {
            super::theme::active().bronze
        },
    );
    super::menu::text_centered(
        "Confirmar (Enter)",
        btn.x + btn.w / 2.0,
        btn.y + 27.0,
        18.0,
        if ready {
            super::theme::active().gold
        } else {
            super::menu::MUTED
        },
    );
    let mut confirm = ready && hover && clicked;
    if is_key_pressed(KeyCode::Up) && ui.modal_index > 0 {
        ui.modal_index -= 1;
    }
    if is_key_pressed(KeyCode::Down) && ui.modal_index + 1 < groups.len() {
        ui.modal_index += 1;
    }
    if is_key_pressed(KeyCode::Space) {
        toggle_mage_group(ui, ui.modal_index);
    }
    for (i, code) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4]
        .into_iter()
        .enumerate()
    {
        if is_key_pressed(code) {
            ui.modal_index = i;
            toggle_mage_group(ui, i);
        }
    }
    if is_key_pressed(KeyCode::Enter) && ready {
        confirm = true;
    }
    if confirm {
        let keys = ["fire", "water", "earth", "air"];
        let groups_chosen: Vec<String> = ui
            .mage_selection
            .iter()
            .filter_map(|i| keys.get(*i).map(|k| k.to_string()))
            .collect();
        ui.push(crate::Action::ChooseMageSpells {
            groups: groups_chosen,
        });
        ui.close_modal();
    }
}

fn toggle_mage_group(ui: &mut UiState, i: usize) {
    if let Some(pos) = ui.mage_selection.iter().position(|x| *x == i) {
        ui.mage_selection.remove(pos);
    } else if ui.mage_selection.len() < 3 {
        ui.mage_selection.push(i);
    }
}

/// Sacerdote Guerrero: elige exactamente 3 de las 7 Plegarias.
fn draw_prayer_choice(game: &mut GameState, ui: &mut UiState) {
    use crate::entity::shared::spell::{SpellElement, by_element};
    let Some(hero) = ui.prayer_hero else {
        ui.close_modal();
        return;
    };
    let Some(hero_entity) = game.board.entity(hero) else {
        ui.close_modal();
        return;
    };
    let hero_name = hero_entity.name().to_string();
    let catalog = by_element(SpellElement::Prayer);
    if ui.modal_index >= catalog.len() {
        ui.modal_index = catalog.len().saturating_sub(1);
    }
    let area = super::menu::modal_frame(
        &format!("Plegarias de {hero_name} — elige 3"),
        (screen_width() - 60.0).min(760.0),
        (screen_height() - 80.0).clamp(420.0, 700.0),
    );
    let mouse = mouse_position();
    let mp = vec2(mouse.0, mouse.1);
    let clicked = is_mouse_button_pressed(MouseButton::Left);
    let mut y = area.y + 14.0;
    super::menu::text(
        &format!(
            "Elegidas {}/3 · Espacio o clic para marcar · Enter confirmar",
            ui.prayer_selection.len()
        ),
        area.x,
        y,
        16.0,
        super::theme::active().gold,
    );
    y += 12.0;
    let row_h = 46.0;
    let visible = (((area.y + area.h - y - 70.0) / row_h).floor() as usize).max(3);
    let first = if ui.modal_index < visible {
        0
    } else {
        ui.modal_index + 1 - visible
    };
    for (i, spell) in catalog.iter().enumerate().skip(first).take(visible) {
        let r = Rect::new(area.x, y + (i - first) as f32 * row_h, area.w, row_h - 4.0);
        let hover = mp.x >= r.x && mp.x <= r.x + r.w && mp.y >= r.y && mp.y <= r.y + r.h;
        let checked = ui.prayer_selection.contains(&i);
        draw_rectangle(
            r.x,
            r.y,
            r.w,
            r.h,
            if hover || i == ui.modal_index {
                super::menu::PANEL_HOVER
            } else {
                super::menu::PANEL
            },
        );
        draw_rectangle_lines(
            r.x,
            r.y,
            r.w,
            r.h,
            1.0,
            if i == ui.modal_index {
                super::theme::active().gold
            } else {
                super::theme::active().bronze
            },
        );
        let mark = if checked { "[X]" } else { "[ ]" };
        super::menu::text(
            mark,
            r.x + 12.0,
            r.y + 20.0,
            18.0,
            super::theme::active().gold,
        );
        super::menu::text(
            &spell.name,
            r.x + 54.0,
            r.y + 20.0,
            18.0,
            macroquad::prelude::WHITE,
        );
        let descripcion =
            crate::game::cartas::texto_o_tipo(&spell.name, "Hechizo de Héroe", &spell.description);
        super::menu::text(
            &super::menu::ellipsis(descripcion, r.w - 70.0, 13),
            r.x + 54.0,
            r.y + 37.0,
            13.0,
            super::menu::MUTED,
        );
        if hover && clicked {
            ui.modal_index = i;
            toggle_prayer(ui, i);
        }
    }
    // Botón confirmar.
    let btn = Rect::new(
        area.x + area.w / 2.0 - 120.0,
        area.y + area.h - 52.0,
        240.0,
        40.0,
    );
    let hover = mp.x >= btn.x && mp.x <= btn.x + btn.w && mp.y >= btn.y && mp.y <= btn.y + btn.h;
    let ready = ui.prayer_selection.len() == 3;
    draw_rectangle(
        btn.x,
        btn.y,
        btn.w,
        btn.h,
        if hover && ready {
            super::menu::PANEL_HOVER
        } else {
            super::menu::PANEL
        },
    );
    draw_rectangle_lines(
        btn.x,
        btn.y,
        btn.w,
        btn.h,
        2.0,
        if ready {
            super::theme::active().gold
        } else {
            super::theme::active().bronze
        },
    );
    super::menu::text_centered(
        "Confirmar (Enter)",
        btn.x + btn.w / 2.0,
        btn.y + 27.0,
        18.0,
        if ready {
            super::theme::active().gold
        } else {
            super::menu::MUTED
        },
    );
    let mut confirm = ready && hover && clicked;
    if is_key_pressed(KeyCode::Up) && ui.modal_index > 0 {
        ui.modal_index -= 1;
    }
    if is_key_pressed(KeyCode::Down) && ui.modal_index + 1 < catalog.len() {
        ui.modal_index += 1;
    }
    if is_key_pressed(KeyCode::Space) {
        toggle_prayer(ui, ui.modal_index);
    }
    for (i, code) in [
        KeyCode::Key1,
        KeyCode::Key2,
        KeyCode::Key3,
        KeyCode::Key4,
        KeyCode::Key5,
        KeyCode::Key6,
        KeyCode::Key7,
    ]
    .into_iter()
    .enumerate()
    {
        if i < catalog.len() && is_key_pressed(code) {
            ui.modal_index = i;
            toggle_prayer(ui, i);
        }
    }
    if is_key_pressed(KeyCode::Enter) && ready {
        confirm = true;
    }
    if confirm {
        let names: Vec<String> = ui
            .prayer_selection
            .iter()
            .filter_map(|i| catalog.get(*i).map(|s| s.name.clone()))
            .collect();
        ui.push(crate::Action::ChoosePrayers { hero, names });
        ui.close_modal();
    }
}

fn toggle_prayer(ui: &mut UiState, i: usize) {
    if let Some(pos) = ui.prayer_selection.iter().position(|x| *x == i) {
        ui.prayer_selection.remove(pos);
    } else if ui.prayer_selection.len() < 3 {
        ui.prayer_selection.push(i);
    }
}

/// Ventana de grupo: intercambio de oro, armas, armaduras, pociones,
/// pergaminos y artefactos entre los héroes. También se abre en la tienda.
fn draw_group(game: &mut GameState, ui: &mut UiState) {
    use crate::game::event::InventorySlot;
    let (mut hero, mut item, mut dest, mut gold_step, return_shop, mut drag) = match ui.modal {
        Modal::Group {
            hero,
            item,
            dest,
            gold_step,
            return_shop,
            drag,
        } => (hero, item, dest, gold_step, return_shop, drag),
        _ => return,
    };
    let heroes = game.board.living_heroes();
    if heroes.is_empty() {
        ui.close_modal();
        return;
    }
    hero = hero.min(heroes.len() - 1);
    if dest >= heroes.len() || dest == hero {
        dest = (hero + 1) % heroes.len();
    }
    for (i, code) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4]
        .into_iter()
        .enumerate()
    {
        if i < heroes.len() && is_key_pressed(code) {
            hero = i;
            if dest == hero {
                dest = (hero + 1) % heroes.len();
            }
            item = 0;
        }
    }
    if is_key_pressed(KeyCode::Left) {
        loop {
            dest = (dest + heroes.len() - 1) % heroes.len();
            if dest != hero {
                break;
            }
        }
    }
    if is_key_pressed(KeyCode::Right) {
        loop {
            dest = (dest + 1) % heroes.len();
            if dest != hero {
                break;
            }
        }
    }
    if is_key_pressed(KeyCode::Down) {
        item += 1;
    }
    if is_key_pressed(KeyCode::Up) {
        item = item.saturating_sub(1);
    }
    if is_key_pressed(KeyCode::Minus) {
        gold_step = match gold_step {
            10 => 10,
            50 => 10,
            100 => 50,
            500 => 100,
            _ => 500,
        };
    }
    if is_key_pressed(KeyCode::Equal) || is_key_pressed(KeyCode::KpAdd) {
        gold_step = match gold_step {
            10 => 50,
            50 => 100,
            100 => 500,
            500 => 1000,
            _ => 1000,
        };
    }

    // Filas del héroe de origen: (texto, hueco de inventario).
    let Some(source) = game.board.entity(heroes[hero]) else {
        ui.close_modal();
        return;
    };
    let mut rows: Vec<(String, Option<InventorySlot>)> = Vec::new();
    rows.push((format!("Oro: {} (pasa {})", source.gold, gold_step), None));
    for (i, p) in source.potions.iter().enumerate() {
        rows.push((
            format!("Poción: {}", p.name),
            Some(InventorySlot::Potion(i)),
        ));
    }
    for (i, s) in source.scrolls.iter().enumerate() {
        rows.push((format!("Pergamino: {}", s), Some(InventorySlot::Scroll(i))));
    }
    let equipped = source.weapon.as_ref().map(|w| w.name.clone());
    for (i, w) in source.weapons.iter().enumerate() {
        let mark = if Some(&w.name) == equipped.as_ref() {
            " (equipada)"
        } else {
            ""
        };
        rows.push((
            format!("Arma: {}{}", w.name, mark),
            Some(InventorySlot::Weapon(i)),
        ));
    }
    if let (Some(w), true) = (
        source.weapon.as_ref(),
        !source
            .weapons
            .iter()
            .any(|x| Some(&x.name) == equipped.as_ref()),
    ) {
        rows.push((
            format!("Arma: {} (equipada)", w.name),
            Some(InventorySlot::Weapon(source.weapons.len())),
        ));
    }
    for i in 0..source.armor_item_count() {
        let Some((piece, worn)) = source.armor_item_at(i) else {
            break;
        };
        let name = crate::game::shop::armor_item(piece)
            .map(|item| item.name)
            .unwrap_or_else(|| piece.to_string());
        rows.push((
            format!("Armadura: {name}{}", if worn { "" } else { " (guardada)" }),
            Some(InventorySlot::Armor(i)),
        ));
    }
    for (i, a) in source.artifacts.iter().enumerate() {
        rows.push((format!("Artefacto: {a}"), Some(InventorySlot::Artifact(i))));
    }
    for (i, key) in source.keys.iter().enumerate() {
        rows.push((
            format!("Llave/objeto de misión: {key}"),
            Some(InventorySlot::Key(i)),
        ));
    }
    if source.has_tools {
        rows.push((
            "Herramientas de desactivar trampas".to_string(),
            Some(InventorySlot::Tools),
        ));
    }
    if source.holy_water > 0 {
        rows.push((
            format!("Agua Bendita: {}", source.holy_water),
            Some(InventorySlot::HolyWater),
        ));
    }
    if source.water_orbs > 0 {
        rows.push((
            format!("Orbes de Respiración: {}", source.water_orbs),
            Some(InventorySlot::WaterOrb),
        ));
    }
    if source.abrojos > 0 {
        rows.push((
            format!("Abrojos: {}", source.abrojos),
            Some(InventorySlot::Abrojos),
        ));
    }
    if source.smoke_bombs > 0 {
        rows.push((
            format!("Bombas de Humo: {}", source.smoke_bombs),
            Some(InventorySlot::SmokeBomb),
        ));
    }
    if source.reagent_case_uses > 0 {
        rows.push((
            format!("Estuche de Reactivos: {} usos", source.reagent_case_uses),
            Some(InventorySlot::ReagentCase),
        ));
    }
    for (i, reagent) in source.reagents.iter().enumerate() {
        let label = crate::game::alchemy::ReagentKind::from_id(reagent)
            .map(|r| r.name().to_string())
            .unwrap_or_else(|| reagent.clone());
        rows.push((
            format!("Reactivo: {label}"),
            Some(InventorySlot::Reagent(i)),
        ));
    }
    item = item.min(rows.len().saturating_sub(1));

    let area = super::menu::modal_frame(
        "Grupo — intercambiar oro y objetos",
        760.0,
        (screen_height() - 90.0).clamp(380.0, 760.0),
    );
    let mouse = mouse_position();
    let mp = vec2(mouse.0, mouse.1);
    let clicked = is_mouse_button_pressed(MouseButton::Left);
    let released = is_mouse_button_released(MouseButton::Left);
    let mut drag_hint: Option<String> = None;
    let mut drop_handled = false;
    let mut y = area.y + 16.0;
    super::menu::text(
        "Arrastra un objeto a otro héroe (1-4 cambia el origen)",
        area.x,
        y,
        15.0,
        super::theme::active().gold,
    );
    y += 10.0;
    let mut hx = area.x;
    for (i, id) in heroes.iter().enumerate() {
        if let Some(h) = game.board.entity(*id) {
            let label = format!("{} {} · {} oro", i + 1, h.name(), h.gold);
            let bw = measure_text(&label, None, 15, 1.0).width + 24.0;
            let r = Rect::new(hx, y, bw, 30.0);
            let hover = mp.x >= r.x && mp.x <= r.x + r.w && mp.y >= r.y && mp.y <= r.y + r.h;
            let drop_check = drag.and_then(|drag| {
                let from = heroes.get(drag.from).copied()?;
                let to = heroes[i];
                if from == to {
                    Some(Err("No puedes entregarte a ti mismo.".to_string()))
                } else if let Some(slot) = drag.slot {
                    Some(game.board.transfer_check(from, to, slot))
                } else {
                    Some(game.board.transfer_gold_check(from, to))
                }
            });
            if hover && let Some(check) = &drop_check {
                drag_hint = Some(match check {
                    Ok(()) => format!("Suelta para entregar a {}.", h.name()),
                    Err(reason) => reason.clone(),
                });
            }
            let border = if drop_check.is_some() {
                match &drop_check {
                    Some(Ok(())) => {
                        if ui.colorblind {
                            super::theme::active().ally
                        } else {
                            super::theme::active().heal
                        }
                    }
                    Some(Err(_)) => {
                        if ui.colorblind {
                            super::theme::active().attack
                        } else {
                            super::theme::active().danger
                        }
                    }
                    None => super::theme::active().bronze,
                }
            } else if i == hero {
                super::theme::active().gold
            } else {
                super::theme::active().bronze
            };
            draw_rectangle(
                r.x,
                r.y,
                r.w,
                r.h,
                if i == hero || hover {
                    super::menu::PANEL_HOVER
                } else {
                    super::menu::PANEL
                },
            );
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.5, border);
            super::menu::text(
                &label,
                r.x + 10.0,
                r.y + 20.0,
                15.0,
                macroquad::prelude::WHITE,
            );
            if hover && clicked && drag.is_none() {
                hero = i;
                item = 0;
            }
            if hover
                && released
                && let Some(payload) = drag
            {
                drop_handled = true;
                if let Some(from) = heroes.get(payload.from).copied() {
                    if from == heroes[i] {
                        ui.status = "Elige otro héroe como destinatario.".to_string();
                    } else {
                        let action = match payload.slot {
                            Some(slot) => crate::Action::TransferItem {
                                from,
                                to: heroes[i],
                                slot,
                            },
                            None => crate::Action::TransferGold {
                                from,
                                to: heroes[i],
                                amount: gold_step,
                            },
                        };
                        ui.push(action);
                        dest = i;
                        ui.status = format!(
                            "{} entrega a {}.",
                            game.board
                                .entity(from)
                                .map(|e| e.name().to_string())
                                .unwrap_or_else(|| "El héroe".into()),
                            h.name()
                        );
                    }
                }
                drag = None;
            }
            hx += bw + 8.0;
        }
    }
    y += 42.0;
    if let Some(payload) = drag {
        let from_name = heroes
            .get(payload.from)
            .and_then(|id| game.board.entity(*id))
            .map(|e| e.name().to_string())
            .unwrap_or_else(|| "el héroe".into());
        super::menu::text(
            &drag_hint
                .clone()
                .unwrap_or_else(|| format!("Arrastrando de {from_name} · suelta sobre un héroe")),
            area.x,
            y,
            16.0,
            if drag_hint.is_some() {
                super::theme::active().gold
            } else {
                super::menu::MUTED
            },
        );
    } else {
        let dest_name = game
            .board
            .entity(heroes[dest])
            .map(|e| e.name().to_string())
            .unwrap_or_default();
        super::menu::text(
            &format!("Entregar a: {dest_name}   (← → cambiar · Pasar oro: {gold_step})"),
            area.x,
            y,
            16.0,
            super::theme::active().gold,
        );
    }
    y += 14.0;

    let row_h = 27.0;
    let visible = (((area.y + area.h - y - 84.0) / row_h).floor() as usize).max(3);
    let first = if item < visible {
        0
    } else {
        item + 1 - visible
    };
    for (i, (label, slot)) in rows.iter().enumerate().skip(first).take(visible) {
        let r = Rect::new(area.x, y + (i - first) as f32 * row_h, area.w, row_h);
        let hover = mp.x >= r.x && mp.x <= r.x + r.w && mp.y >= r.y && mp.y <= r.y + r.h;
        draw_rectangle(
            r.x,
            r.y,
            r.w,
            r.h,
            if i == item || hover {
                super::menu::PANEL_HOVER
            } else {
                super::menu::PANEL
            },
        );
        draw_rectangle_lines(
            r.x,
            r.y,
            r.w,
            r.h,
            1.0,
            if i == item {
                super::theme::active().gold
            } else {
                super::theme::active().bronze
            },
        );
        super::menu::text(
            label,
            r.x + 12.0,
            r.y + 19.0,
            16.0,
            macroquad::prelude::WHITE,
        );
        if hover && clicked {
            item = i;
            drag = Some(super::state::GroupDrag {
                from: hero,
                slot: *slot,
            });
        }
    }
    if released && drag.is_some() && !drop_handled {
        drag = None;
    }
    let footer = area.y + area.h - 64.0;
    super::menu::text_centered(
        "Arrastra un objeto a un héroe · ↑ ↓ objeto · ← → destinatario · Enter pasar · +/- cantidad · P tienda · Esc cerrar",
        area.x + area.w / 2.0,
        footer,
        13.0,
        super::menu::MUTED,
    );
    let mut transfer = false;
    if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
        transfer = true;
    }
    if transfer && let Some((_, slot)) = rows.get(item) {
        let from = heroes[hero];
        let to = heroes[dest];
        match slot {
            None => ui.push(crate::Action::TransferGold {
                from,
                to,
                amount: gold_step,
            }),
            Some(slot) => ui.push(crate::Action::TransferItem {
                from,
                to,
                slot: *slot,
            }),
        }
    }
    if is_key_pressed(KeyCode::Escape) {
        ui.close_modal();
        return;
    }
    if return_shop && is_key_pressed(KeyCode::T) {
        ui.modal = Modal::Shop {
            item: 0,
            hero_pos: 0,
            filter: super::state::ShopFilter::All,
            selling: false,
        };
        ui.shop_scroll = 0;
        return;
    }
    ui.modal = Modal::Group {
        hero,
        item,
        dest,
        gold_step,
        return_shop,
        drag,
    };
}

fn draw_drop_item(game: &mut GameState, ui: &mut UiState) {
    use crate::game::event::InventorySlot;
    let Some(hero) = game.current_hero() else {
        ui.close_modal();
        return;
    };
    let mut names: Vec<String> = Vec::new();
    let mut slots: Vec<InventorySlot> = Vec::new();
    let equipped = hero.weapon.as_ref().map(|w| w.name.clone());
    for (i, w) in hero.weapons.iter().enumerate() {
        let mark = if Some(&w.name) == equipped.as_ref() {
            " (equipada)"
        } else {
            ""
        };
        names.push(format!("Arma: {}{mark}", w.name));
        slots.push(InventorySlot::Weapon(i));
    }
    for (i, p) in hero.potions.iter().enumerate() {
        names.push(format!("Poción: {}", p.name));
        slots.push(InventorySlot::Potion(i));
    }
    for (i, s) in hero.scrolls.iter().enumerate() {
        names.push(format!("Pergamino: {s}"));
        slots.push(InventorySlot::Scroll(i));
    }
    for (i, a) in hero.artifacts.iter().enumerate() {
        names.push(format!("Artefacto: {a}"));
        slots.push(InventorySlot::Artifact(i));
    }
    for i in 0..hero.armor_item_count() {
        let Some((piece, worn)) = hero.armor_item_at(i) else {
            break;
        };
        let name = crate::game::shop::armor_item(piece)
            .map(|item| item.name)
            .unwrap_or_else(|| piece.to_string());
        names.push(format!(
            "Armadura: {name}{}",
            if worn { "" } else { " (guardada)" }
        ));
        slots.push(InventorySlot::Armor(i));
    }
    for (i, key) in hero.keys.iter().enumerate() {
        names.push(format!("Llave/objeto de misión: {key}"));
        slots.push(InventorySlot::Key(i));
    }
    if hero.has_tools {
        names.push("Herramientas de trampas".to_string());
        slots.push(InventorySlot::Tools);
    }
    if hero.holy_water > 0 {
        names.push(format!("Agua Bendita: {}", hero.holy_water));
        slots.push(InventorySlot::HolyWater);
    }
    if hero.water_orbs > 0 {
        names.push(format!(
            "Orbes de Respiración Acuática: {}",
            hero.water_orbs
        ));
        slots.push(InventorySlot::WaterOrb);
    }
    if hero.abrojos > 0 {
        names.push(format!("Abrojos: {}", hero.abrojos));
        slots.push(InventorySlot::Abrojos);
    }
    if hero.smoke_bombs > 0 {
        names.push(format!("Bombas de Humo: {}", hero.smoke_bombs));
        slots.push(InventorySlot::SmokeBomb);
    }
    if hero.reagent_case_uses > 0 {
        names.push(format!(
            "Estuche de Reactivos: {} usos",
            hero.reagent_case_uses
        ));
        slots.push(InventorySlot::ReagentCase);
    }
    for (i, reagent) in hero.reagents.iter().enumerate() {
        let label = crate::game::alchemy::ReagentKind::from_id(reagent)
            .map(|r| r.name().to_string())
            .unwrap_or_else(|| reagent.clone());
        names.push(format!("Reactivo: {label}"));
        slots.push(InventorySlot::Reagent(i));
    }
    if names.is_empty() {
        ui.status = "No llevas nada que tirar.".to_string();
        ui.modal = Modal::Equipment {
            filter: super::state::ItemFilter::All,
        };
        return;
    }
    let title = format!("Tirar objeto — {}", hero.name());
    modal_list(ui, &title, &names, |ui, i| {
        if let Some(slot) = slots.get(i).copied() {
            ui.push(crate::Action::DropItem {
                hero: hero.id,
                slot,
            });
        }
    });
}

fn draw_dice_history(ui: &mut UiState) {
    let lines: Vec<String> = if ui.dice_history.is_empty() {
        vec!["Aún no has tirado dados.".to_string()]
    } else {
        ui.dice_history
            .iter()
            .rev()
            .take(18)
            .map(|r| format!("{} — {}", r.title, r.result))
            .collect()
    };
    if super::menu::message_modal(ui, "Historial de dados (F7)", &lines, "Cerrar (Esc)") {
        ui.close_modal();
    }
}

fn draw_options(game: &mut GameState, ui: &mut UiState) {
    let pal = super::theme::active();
    let area = super::menu::modal_frame(
        "Opciones",
        680.0,
        (screen_height() - 80.0).clamp(360.0, 620.0),
    );
    if ui.options_index > 11 {
        ui.options_index = 11;
    }
    let labels = [
        format!(
            "Mazo de eventos: {}",
            if game.dungeon.enabled {
                "Activado"
            } else {
                "Desactivado"
            }
        ),
        format!(
            "Velocidad de Zargon: {}",
            if ui.enemy_anim_dur < 0.2 {
                "Rápida"
            } else {
                "Normal"
            }
        ),
        format!("Dificultad de Zargon: {}", game.board.difficulty.label()),
        format!(
            "Tamaño del texto: {}",
            match ui.font_scale {
                s if s >= 1.25 => "Muy grande",
                s if s >= 1.1 => "Grande",
                _ => "Normal",
            }
        ),
        format!(
            "Paleta para daltonismo: {}",
            if ui.colorblind { "Sí" } else { "No" }
        ),
        format!(
            "Reducir animaciones: {}",
            if ui.reduce_motion { "Sí" } else { "No" }
        ),
        format!(
            "Alto contraste: {}",
            if ui.high_contrast { "Sí" } else { "No" }
        ),
        format!("Movimiento: {}", ui.control_scheme.label()),
        format!("Volumen: {}%", (ui.volume * 100.0).round() as u32),
        format!("Silencio: {}", if ui.muted { "Sí" } else { "No" }),
        format!("Música de fondo: {}", if ui.music { "Sí" } else { "No" }),
        format!(
            "Muebles atravesables: {}",
            if ui.intangible_furniture { "Sí" } else { "No" }
        ),
    ];
    let descs = [
        "Activa o desactiva las cartas de evento de mazmorra en las misiones.",
        "Elige si los monstruos se mueven con calma o van directos al grano.",
        "Ajusta cuántos dados y recursos usan los monstruos de Zargon.",
        "Escala toda la letra de la interfaz (0.8× a 1.6×).",
        "Separa rojo/verde y azul/naranja con una paleta segura.",
        "Acorta o elimina rebotes, pulsos y animaciones de dados.",
        "Refuerza bordes y textos con la paleta de alto contraste.",
        "Teclado para mover: flechas, teclado numérico o ambos.",
        "Volumen general de efectos y música (0–100 %).",
        "Silencia todo el audio sin cambiar el volumen guardado.",
        "Activa o desactiva la música de fondo.",
        "Regla casera: permite caminar a través de muebles.",
    ];
    let sections: [(&str, &[usize]); 4] = [
        ("JUEGO", &[0, 1, 2, 11]),
        ("TEXTO Y PANTALLA", &[3, 6, 4, 5]),
        ("AUDIO", &[8, 9, 10]),
        ("CONTROLES", &[7]),
    ];
    let mut rows: Vec<(bool, usize)> = Vec::new();
    for (_, opts) in sections {
        rows.push((true, 0));
        for idx in opts {
            rows.push((false, *idx));
        }
    }
    let title_px = super::menu::scaled(17.0);
    let desc_px = super::menu::scaled(13.0);
    let opt_h = (title_px + desc_px + 20.0).max(50.0);
    let section_h = (super::menu::scaled(15.0) + 14.0).max(26.0);
    let mut row_ys: Vec<f32> = Vec::new();
    let mut y = area.y + 8.0;
    for (is_section, _) in &rows {
        row_ys.push(y);
        y += if *is_section { section_h } else { opt_h };
    }
    let total_h = y - (area.y + 8.0);
    let view_top = area.y + 8.0;
    let view_bottom = area.y + area.h - 42.0;
    let view_h = (view_bottom - view_top).max(40.0);
    let max_scroll = (total_h - view_h).max(0.0) as usize;
    ui.options_scroll = ui.options_scroll.min(max_scroll);
    let mouse = mouse_position();
    let mp = vec2(mouse.0, mouse.1);
    let clicked = is_mouse_button_pressed(MouseButton::Left);
    let guarded = get_time() < ui.modal_guard_until;

    // Rueda y teclado: seleccionar y mantener visible.
    let wheel = mouse_wheel().1;
    if wheel > 0.01 {
        ui.options_scroll = ui.options_scroll.saturating_sub(34);
    } else if wheel < -0.01 {
        ui.options_scroll = (ui.options_scroll + 34).min(max_scroll);
    }
    if is_key_pressed(KeyCode::Up) && ui.options_index > 0 {
        ui.options_index -= 1;
    }
    if is_key_pressed(KeyCode::Down) && ui.options_index < 11 {
        ui.options_index += 1;
    }
    let sel_row = rows
        .iter()
        .position(|(is_section, idx)| !*is_section && *idx == ui.options_index)
        .unwrap_or(0);
    if let Some(sel_y) = row_ys.get(sel_row).copied() {
        let top = area.y + 8.0;
        let bottom = area.y + area.h - 42.0;
        if sel_y < top + ui.options_scroll as f32 {
            ui.options_scroll = (sel_y - top).max(0.0) as usize;
        } else if sel_y + opt_h > bottom + ui.options_scroll as f32 {
            ui.options_scroll = (sel_y + opt_h - bottom).max(0.0) as usize;
        }
    }
    ui.options_scroll = ui.options_scroll.min(max_scroll);

    let mut redraw_after = None;
    for (ri, (is_section, idx)) in rows.iter().enumerate() {
        let ry = row_ys[ri] - ui.options_scroll as f32;
        if *is_section {
            if ry >= view_top && ry + 22.0 <= view_bottom {
                // La sección que empieza en la siguiente fila de opción.
                let next_idx = rows.get(ri + 1).map(|(_, n)| *n).unwrap_or(0);
                let sec_name = sections
                    .iter()
                    .find(|(_, opts)| opts.contains(&next_idx))
                    .map(|(l, _)| *l)
                    .unwrap_or("");
                super::ui::section_label(sec_name, area.x + 4.0, ry + 16.0, area.w - 8.0);
            }
            continue;
        }
        let rh = opt_h;
        if ry + rh < view_top || ry > view_bottom {
            continue;
        }
        let r = Rect::new(area.x, ry, area.w, rh - 4.0);
        let hover = super::ui::point_in(r, mp);
        let selected = *idx == ui.options_index;
        super::menu::panel_public(r, hover, selected);
        if selected {
            draw_rectangle(r.x + 1.0, r.y + 5.0, 3.0, r.h - 10.0, pal.gold);
        }
        super::menu::text(
            &super::menu::ellipsis(&labels[*idx], r.w - 32.0, 17),
            r.x + 16.0,
            r.y + title_px + 2.0,
            17.0,
            if selected { pal.gold_hi } else { pal.text },
        );
        super::menu::text(
            &super::menu::ellipsis(descs[*idx], r.w - 32.0, 13),
            r.x + 16.0,
            r.y + title_px + desc_px + 9.0,
            13.0,
            pal.text_muted,
        );
        if hover && clicked && !guarded {
            ui.options_index = *idx;
            redraw_after = Some(*idx);
        }
    }
    let track = Rect::new(area.x + area.w - 8.0, view_top, 8.0, view_h);
    if total_h > view_h {
        let thumb_h = (view_h * view_h / total_h).max(30.0).min(view_h);
        let t = if max_scroll == 0 {
            0.0
        } else {
            (ui.options_scroll as f32 / max_scroll as f32).clamp(0.0, 1.0)
        };
        draw_rectangle(
            track.x,
            track.y,
            track.w,
            track.h,
            super::theme::with_alpha(super::theme::active().void, 0.9),
        );
        draw_rectangle_lines(track.x, track.y, track.w, track.h, 1.0, pal.bronze);
        draw_rectangle(
            track.x + 1.0,
            track.y + t * (view_h - thumb_h),
            track.w - 2.0,
            thumb_h,
            pal.gold,
        );
    }
    super::menu::text_centered(
        "Rueda / ↑ ↓ mover · Enter o clic cambiar · Esc cerrar",
        area.x + area.w / 2.0,
        area.y + area.h - 16.0,
        14.0,
        pal.text_muted,
    );
    if let Some(idx) = redraw_after {
        toggle_option(game, ui, idx);
    } else if !guarded
        && (is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space))
        && !is_key_pressed(KeyCode::F3)
    {
        toggle_option(game, ui, ui.options_index);
    }
    if is_key_pressed(KeyCode::Escape) {
        ui.close_modal();
    }
}

fn toggle_option(game: &mut GameState, ui: &mut UiState, index: usize) {
    match index {
        0 => game.dungeon.enabled = !game.dungeon.enabled,
        1 => {
            ui.enemy_anim_dur = if ui.enemy_anim_dur < 0.2 { 0.28 } else { 0.10 };
        }
        2 => game.board.difficulty = game.board.difficulty.next(),
        3 => {
            ui.font_scale = match ui.font_scale {
                s if s >= 1.25 => 1.0,
                s if s >= 1.1 => 1.3,
                _ => 1.15,
            };
            super::menu::set_font_scale(ui.font_scale);
        }
        4 => ui.colorblind = !ui.colorblind,
        5 => ui.reduce_motion = !ui.reduce_motion,
        6 => ui.high_contrast = !ui.high_contrast,
        7 => ui.control_scheme = ui.control_scheme.next(),
        8 => {
            ui.volume = match (ui.volume * 100.0).round() as u32 {
                0 => 0.25,
                25 => 0.50,
                50 => 0.75,
                75 => 1.0,
                _ => 0.0,
            };
            super::audio::set_volume(ui.volume);
        }
        9 => {
            ui.muted = !ui.muted;
            super::audio::set_muted(ui.muted);
        }
        10 => {
            ui.music = !ui.music;
            super::audio::set_music_enabled(ui.music);
        }
        11 => {
            ui.intangible_furniture = !ui.intangible_furniture;
            game.board.intangible_furniture = ui.intangible_furniture;
        }
        _ => {}
    }
    super::theme::set_active(ui.high_contrast, ui.colorblind);
    let previous = super::settings::load();
    super::settings::save(&super::settings::Settings {
        fast_zargon: ui.enemy_anim_dur < 0.2,
        high_contrast: ui.high_contrast,
        tutorial_seen: previous.tutorial_seen,
        font_scale: ui.font_scale,
        colorblind: ui.colorblind,
        reduce_motion: ui.reduce_motion,
        control_scheme: ui.control_scheme,
        volume: ui.volume,
        muted: ui.muted,
        music: ui.music,
        intangible_furniture: ui.intangible_furniture,
    });
}

fn shop_item_icon(item: &crate::game::shop::ShopItem) -> super::item_icons::ItemIcon {
    use crate::game::shop::ShopEffect;
    match &item.effect {
        ShopEffect::Weapon(w) => super::item_icons::weapon_icon(&w.name),
        ShopEffect::Armor("helmet") => super::item_icons::ItemIcon::Helmet,
        ShopEffect::Armor("shield") => super::item_icons::ItemIcon::Shield,
        ShopEffect::Armor(_) => super::item_icons::ItemIcon::Armor,
        ShopEffect::Tools
        | ShopEffect::Bandolier
        | ShopEffect::Abrojos
        | ShopEffect::SmokeBomb
        | ShopEffect::ReagentCase => super::item_icons::ItemIcon::Tools,
        ShopEffect::HolyWater => super::item_icons::ItemIcon::HolyWater,
        ShopEffect::Potion(_) => super::item_icons::ItemIcon::Potion,
    }
}

enum ShopEntryAction {
    Buy(usize),
    Hire(String),
    Sell(crate::game::event::InventorySlot),
}

struct ShopEntry {
    icon: super::item_icons::ItemIcon,
    title: String,
    desc: String,
    price: u32,
    extra: String,
    action: ShopEntryAction,
    disabled: Option<String>,
}

fn draw_shop(game: &mut GameState, ui: &mut UiState) {
    let pal = super::theme::active();
    let (mut item, mut hero_pos, mut filter, mut selling) = match ui.modal {
        Modal::Shop {
            item,
            hero_pos,
            filter,
            selling,
        } => (item, hero_pos, filter, selling),
        _ => (0, 0, super::state::ShopFilter::All, false),
    };
    let heroes = game.board.living_heroes();
    let heroes_n = heroes.len().max(1);
    hero_pos = hero_pos.min(heroes_n - 1);
    let catalog = game.shop_catalog();
    let no_shop = game.board.map.no_shop;
    let black_market = game.black_market_open();
    if selling && !black_market {
        selling = false;
    }
    let guarded = get_time() < ui.modal_guard_until;

    if is_key_pressed(KeyCode::P) {
        ui.modal = Modal::Group {
            hero: 0,
            item: 0,
            dest: 1,
            gold_step: 10,
            return_shop: true,
            drag: None,
        };
        return;
    }
    if is_key_pressed(KeyCode::V) && black_market {
        selling = !selling;
        item = 0;
        ui.shop_scroll = 0;
    }
    if is_key_pressed(KeyCode::F) && !selling {
        let pos = super::state::ShopFilter::ALL
            .iter()
            .position(|candidate| *candidate == filter)
            .unwrap_or(0);
        filter = super::state::ShopFilter::ALL[(pos + 1) % super::state::ShopFilter::ALL.len()];
        item = 0;
        ui.shop_scroll = 0;
    }
    if is_key_pressed(KeyCode::M) && !selling {
        filter = super::state::ShopFilter::Mercenaries;
        item = 0;
        ui.shop_scroll = 0;
    }
    if is_key_pressed(KeyCode::Left) {
        hero_pos = hero_pos.saturating_sub(1);
        item = 0;
        ui.shop_scroll = 0;
    }
    if is_key_pressed(KeyCode::Right) && hero_pos + 1 < heroes_n {
        hero_pos += 1;
        item = 0;
        ui.shop_scroll = 0;
    }
    for (i, code) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4]
        .into_iter()
        .enumerate()
    {
        if is_key_pressed(code) && i < heroes_n {
            hero_pos = i;
            item = 0;
            ui.shop_scroll = 0;
        }
    }
    let selected_hero = heroes.get(hero_pos).copied();
    let merc_mode = !selling && filter == super::state::ShopFilter::Mercenaries;
    let merc_offers = if merc_mode {
        selected_hero
            .map(|hero| game.mercenary_offers_for(hero))
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    let visible = if merc_mode {
        (0..merc_offers.len()).collect::<Vec<_>>()
    } else {
        shop_visible_indices(filter, &catalog)
    };
    let offers = if selling && black_market {
        selected_hero
            .map(|hero| game.sell_offers(hero))
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    let row_count = if selling {
        offers.len()
    } else if merc_mode {
        merc_offers.len()
    } else {
        visible.len()
    };
    if selling || merc_mode {
        item = item.min(row_count.saturating_sub(1));
    } else if !visible.contains(&item) {
        item = visible.first().copied().unwrap_or(0);
    }
    if is_key_pressed(KeyCode::Up) {
        item = item.saturating_sub(1);
    }
    if is_key_pressed(KeyCode::Down) && item + 1 < row_count {
        item += 1;
    }

    let area = super::menu::modal_frame(
        &format!("Tienda — {}", game.mission_name()),
        (screen_width() - 40.0).min(1040.0),
        (screen_height() - 50.0).clamp(420.0, 760.0),
    );
    let mouse = mouse_position();
    let mp = vec2(mouse.0, mouse.1);
    let clicked = is_mouse_button_pressed(MouseButton::Left);

    // Cabecera: héroe comprador/vendedor y oro del grupo.
    let mut y = area.y - 4.0;
    super::menu::text(
        &format!(
            "{} · oro del grupo: {}",
            if selling {
                "Mercado Negro"
            } else {
                "Armería y Alquimista"
            },
            game.group_gold()
        ),
        area.x,
        y + 16.0,
        15.0,
        pal.gold,
    );
    y += 22.0;
    let mut hx = area.x;
    for (i, id) in heroes.iter().enumerate() {
        if let Some(hero) = game.board.entity(*id) {
            let label = format!("{} {} · {} oro", i + 1, hero.name(), hero.gold);
            let bw = measure_text(&label, None, 14, 1.0).width + 22.0;
            let r = Rect::new(hx, y, bw, 28.0);
            let hover = super::ui::point_in(r, mp);
            super::ui::beveled_panel(
                r,
                if i == hero_pos || hover {
                    pal.panel_hi
                } else {
                    pal.panel
                },
                if i == hero_pos { pal.gold } else { pal.bronze },
                i == hero_pos,
            );
            super::menu::text_centered(
                &label,
                r.x + r.w / 2.0,
                r.y + 19.0,
                14.0,
                if i == hero_pos { pal.gold_hi } else { pal.text },
            );
            if hover && clicked && i != hero_pos {
                hero_pos = i;
                item = 0;
                ui.shop_scroll = 0;
            }
            hx += bw + 6.0;
        }
    }
    y += 34.0;

    // Pestañas de filtro (compra) o aviso de venta.
    if selling {
        super::menu::text(
            "MERCADO NEGRO · selecciona un objeto y pulsa Vender (precio = mitad)",
            area.x,
            y + 15.0,
            14.0,
            pal.gold,
        );
        y += 26.0;
    } else {
        let filter_label = "Filtro (F):";
        let filter_label_px = super::menu::scaled(14.0).round().max(1.0) as u16;
        super::menu::text(filter_label, area.x, y + 16.0, 14.0, pal.gold);
        let label_w = measure_text(filter_label, None, filter_label_px, 1.0).width + 8.0;
        let mut fx = area.x + label_w;
        let mut row_y = y;
        for candidate in super::state::ShopFilter::ALL {
            let label = candidate.label();
            let bw = measure_text(
                label,
                None,
                super::menu::scaled(13.0).round().max(1.0) as u16,
                1.0,
            )
            .width
                + 20.0;
            if fx + bw > area.x + area.w - 8.0 && fx > area.x + label_w {
                fx = area.x;
                row_y += 28.0;
            }
            let r = Rect::new(fx, row_y, bw, 24.0);
            let hover = super::ui::point_in(r, mp);
            let selected = candidate == filter;
            super::ui::beveled_panel(
                r,
                if selected || hover {
                    pal.panel_hi
                } else {
                    pal.panel
                },
                if selected { pal.gold } else { pal.bronze },
                selected,
            );
            super::menu::text_centered(
                label,
                r.x + r.w / 2.0,
                r.y + 17.0,
                13.0,
                if selected { pal.gold_hi } else { pal.text },
            );
            if hover && clicked && !selected {
                filter = candidate;
                item = 0;
                ui.shop_scroll = 0;
            }
            fx += bw + 5.0;
        }
        y = row_y + 30.0;
    }

    // Construye las filas de la lista según el modo activo.
    let group_gold = game.group_gold();
    let selected_hero_entity = selected_hero.and_then(|id| game.board.entity(id));
    let mut entries: Vec<ShopEntry> = Vec::new();
    if selling && black_market {
        for (label, slot, price) in &offers {
            entries.push(ShopEntry {
                icon: super::item_icons::ItemIcon::Artifact,
                title: label.clone(),
                desc: "Se vende al Mercado Negro".to_string(),
                price: *price,
                extra: String::new(),
                action: ShopEntryAction::Sell(*slot),
                disabled: None,
            });
        }
    } else if merc_mode {
        for offer in &merc_offers {
            let weapon = if offer.card_id.contains("ballester") {
                "Ballesta"
            } else {
                "Espada Ancha"
            };
            let extra = if offer.hired {
                " · CONTRATADO".to_string()
            } else if offer.discount {
                " · renovación con Cuerno".to_string()
            } else if offer.survivor {
                format!(" · superviviente ({} con Cuerno)", offer.base_price / 2)
            } else {
                String::new()
            };
            let disabled = if offer.hired {
                Some("Ya está contratado para la próxima misión.".to_string())
            } else if group_gold < offer.price {
                Some(format!("Faltan {} de oro.", offer.price - group_gold))
            } else {
                None
            };
            entries.push(ShopEntry {
                icon: super::item_icons::weapon_icon(weapon),
                title: format!("{} — {} oro", offer.name, offer.price),
                desc: offer.description.clone(),
                price: offer.price,
                extra,
                action: ShopEntryAction::Hire(offer.card_id.clone()),
                disabled,
            });
        }
    } else {
        for &i in &visible {
            let shop_item = &catalog[i];
            let shop_title = crate::game::cartas::titulo_o(&shop_item.name, &shop_item.name);
            let shop_desc = if shop_item.id == "potion_heal" {
                shop_item.description.to_string()
            } else {
                crate::game::cartas::texto_o(&shop_item.name, &shop_item.description).to_string()
            };
            let delta = if let crate::game::shop::ShopEffect::Weapon(w) = &shop_item.effect {
                selected_hero_entity
                    .and_then(|h| h.weapon.as_ref())
                    .map(|cur| w.attack_dice as i32 - cur.attack_dice as i32)
                    .unwrap_or(0)
            } else {
                0
            };
            let extra = if delta > 0 {
                format!("Ataque +{delta} respecto a tu arma actual")
            } else if delta < 0 {
                format!("Ataque {delta} respecto a tu arma actual")
            } else {
                String::new()
            };
            let mut disabled = None;
            if no_shop {
                disabled = Some("Esta misión no permite comprar.".to_string());
            } else if let Some(hero) = selected_hero_entity
                && let Some(reason) = crate::game::shop::class_deny_reason(hero, shop_item)
            {
                disabled = Some(reason);
            } else if group_gold < shop_item.price {
                disabled = Some(format!("Faltan {} de oro.", shop_item.price - group_gold));
            }
            let title = if extra.is_empty() {
                format!("{shop_title} — {} oro", shop_item.price)
            } else {
                format!("{shop_title} — {} oro · {extra}", shop_item.price)
            };
            entries.push(ShopEntry {
                icon: shop_item_icon(shop_item),
                title,
                desc: shop_desc,
                price: shop_item.price,
                extra,
                action: ShopEntryAction::Buy(i),
                disabled,
            });
        }
    }

    // Lista con scroll a la izquierda; detalle y botón de acción a la derecha.
    let footer_h = 58.0;
    let detail_w = (area.w * 0.38).clamp(220.0, 370.0);
    let list_w = (area.w - detail_w - 22.0).max(220.0);
    let list_rect = Rect::new(
        area.x,
        y,
        list_w,
        (area.y + area.h - footer_h - y).max(80.0),
    );
    let detail = Rect::new(area.x + list_w + 14.0, y, detail_w, list_rect.h);
    super::ui::beveled_panel(list_rect, pal.panel, pal.bronze, false);
    super::ui::beveled_panel(detail, pal.panel, pal.bronze, false);

    let row_h = (super::menu::scaled(15.0) + super::menu::scaled(12.0) + 15.0).max(42.0);
    let visible_rows = (list_rect.h / row_h).floor().max(1.0) as usize;
    let max_scroll = row_count.saturating_sub(visible_rows);
    let over_list = super::ui::point_in(list_rect, mp);
    let wheel = mouse_wheel().1;
    if over_list && wheel.abs() > 0.01 {
        if wheel > 0.0 {
            ui.shop_scroll = ui.shop_scroll.saturating_sub(1);
        } else {
            ui.shop_scroll = (ui.shop_scroll + 1).min(max_scroll);
        }
    }
    if let Some(pos) = if selling || merc_mode {
        Some(item)
    } else {
        visible.iter().position(|idx| *idx == item)
    } {
        if pos < ui.shop_scroll {
            ui.shop_scroll = pos;
        } else if pos >= ui.shop_scroll + visible_rows {
            ui.shop_scroll = pos + 1 - visible_rows;
        }
    }
    ui.shop_scroll = ui.shop_scroll.min(max_scroll);
    if row_count == 0 {
        super::menu::text(
            if selling {
                "  (No hay objetos vendibles en la mochila de este Héroe.)"
            } else if merc_mode {
                "  (No hay mercenarios disponibles en esta campaña.)"
            } else if no_shop {
                "  (Esta misión no permite comprar antes de la siguiente.)"
            } else {
                "  (No hay artículos en este filtro.)"
            },
            list_rect.x + 14.0,
            list_rect.y + 28.0,
            15.0,
            pal.text_muted,
        );
    }
    for slot in 0..visible_rows {
        let pos = ui.shop_scroll + slot;
        let Some(entry) = entries.get(pos) else {
            break;
        };
        let r = Rect::new(
            list_rect.x + 4.0,
            list_rect.y + 4.0 + slot as f32 * row_h,
            list_w - 20.0,
            row_h - 4.0,
        );
        let hover = super::ui::point_in(r, mp);
        let selected = if selling || merc_mode {
            pos == item
        } else {
            matches!(entry.action, ShopEntryAction::Buy(idx) if idx == item)
        };
        super::ui::beveled_panel(
            r,
            if selected {
                pal.panel_hi
            } else if hover {
                super::theme::lighten(pal.panel, 0.03, 0.025, 0.04)
            } else {
                pal.panel
            },
            if selected { pal.gold } else { pal.bronze },
            selected,
        );
        let icon_s = (r.h - 10.0).clamp(22.0, 30.0);
        super::item_icons::draw_item_icon(
            entry.icon,
            Rect::new(r.x + 10.0, r.y + (r.h - icon_s) * 0.5, icon_s, icon_s),
        );
        let title_y = r.y + super::menu::scaled(15.0) + 4.0;
        super::menu::text(
            &super::menu::ellipsis(&entry.title, r.w - 62.0, 15),
            r.x + 46.0,
            title_y,
            15.0,
            if entry.disabled.is_some() {
                pal.text_muted
            } else if selected {
                pal.gold_hi
            } else {
                pal.text
            },
        );
        super::menu::text(
            &super::menu::ellipsis(&entry.desc, r.w - 62.0, 12),
            r.x + 46.0,
            title_y + super::menu::scaled(12.0) + 2.0,
            12.0,
            pal.text_muted,
        );
        if hover && clicked && !guarded {
            match entry.action {
                ShopEntryAction::Buy(idx) => item = idx,
                _ => item = pos,
            }
        }
    }
    let track = Rect::new(
        list_rect.x + list_rect.w - 11.0,
        list_rect.y + 4.0,
        8.0,
        list_rect.h - 8.0,
    );
    if max_scroll > 0 {
        draw_rectangle(
            track.x,
            track.y,
            track.w,
            track.h,
            super::theme::with_alpha(super::theme::active().void, 0.9),
        );
        draw_rectangle_lines(track.x, track.y, track.w, track.h, 1.0, pal.bronze);
        let thumb_h = (track.h * visible_rows as f32 / row_count as f32)
            .max(26.0)
            .min(track.h);
        let t = ui.shop_scroll as f32 / max_scroll as f32;
        draw_rectangle(
            track.x + 1.0,
            track.y + t * (track.h - thumb_h),
            track.w - 2.0,
            thumb_h,
            pal.gold,
        );
    }

    // Panel de detalle del elemento seleccionado.
    let selected_entry = if selling || merc_mode {
        entries.get(item)
    } else {
        entries
            .iter()
            .find(|e| matches!(e.action, ShopEntryAction::Buy(idx) if idx == item))
    };
    let mut do_action = false;
    let action_label = if selling {
        "Vender"
    } else if merc_mode {
        "Contratar"
    } else {
        "Comprar"
    };
    {
        let dx = detail.x + 12.0;
        let dw = detail.w - 24.0;
        let mut dy = detail.y + 20.0;
        if let Some(hero) = selected_hero_entity {
            super::menu::text(
                &format!("{} · {} oro", hero.name(), hero.gold),
                dx,
                dy,
                15.0,
                pal.gold,
            );
            dy += 20.0;
            let weapon = hero
                .weapon
                .as_ref()
                .map(|w| format!("{} ({}D)", w.name, w.attack_dice))
                .unwrap_or_else(|| "Sin arma".to_string());
            super::menu::text(
                &super::menu::ellipsis(&format!("Arma actual: {weapon}"), dw, 13),
                dx,
                dy,
                13.0,
                pal.text_muted,
            );
            dy += 20.0;
        }
        super::ui::section_label("Detalle", dx, dy, dw);
        dy += 22.0;
        if let Some(entry) = selected_entry {
            let icon_r = Rect::new(dx, dy, 44.0, 44.0);
            super::ui::beveled_panel(icon_r, pal.panel_hi, pal.bronze, false);
            super::item_icons::draw_item_icon(
                entry.icon,
                Rect::new(icon_r.x + 8.0, icon_r.y + 8.0, 28.0, 28.0),
            );
            let title_lines = super::menu::wrap_all(&entry.title, dw - 58.0, 15);
            let mut ty = dy + 16.0;
            for line in title_lines.iter().take(3) {
                super::menu::text(line, dx + 56.0, ty, 15.0, pal.gold_hi);
                ty += 19.0;
            }
            dy += 52.0;
            let desc_lines = super::menu::wrap_all(&entry.desc, dw, 14);
            for line in desc_lines.iter().take(8) {
                if dy > detail.y + detail.h - 94.0 {
                    break;
                }
                super::menu::text(line, dx, dy, 14.0, pal.text);
                dy += 19.0;
            }
            if !entry.extra.is_empty() {
                for line in super::menu::wrap_all(&entry.extra, dw, 13) {
                    if dy > detail.y + detail.h - 94.0 {
                        break;
                    }
                    super::menu::text(&line, dx, dy, 13.0, pal.gold);
                    dy += 18.0;
                }
            }
        } else {
            super::menu::text(
                "Selecciona un artículo de la lista.",
                dx,
                dy,
                14.0,
                pal.text_muted,
            );
        }
        if let Some(entry) = selected_entry {
            let btn_h = 40.0;
            let btn_y = detail.y + detail.h - btn_h - 12.0;
            let btn = Rect::new(detail.x + 12.0, btn_y, detail.w - 24.0, btn_h);
            let hover = super::ui::point_in(btn, mp);
            let can = entry.disabled.is_none() && !guarded && !(selling && offers.is_empty());
            let label = if entry.disabled.is_some() {
                "No disponible".to_string()
            } else {
                format!("{action_label} · {} oro (Enter)", entry.price)
            };
            if super::ui::button(
                btn,
                &label,
                super::ui::ButtonKind::Primary,
                hover,
                false,
                can,
                clicked,
            ) {
                do_action = true;
            }
            if let Some(reason) = &entry.disabled {
                super::menu::text_centered(
                    &super::menu::ellipsis(reason, detail.w - 24.0, 12),
                    detail.x + detail.w / 2.0,
                    btn_y - 8.0,
                    12.0,
                    pal.danger,
                );
            } else if selling {
                // Confirmación explícita para que vender no sea un salto de fe.
                super::menu::text_centered(
                    "Pulsa Vender (o Enter) para confirmar",
                    detail.x + detail.w / 2.0,
                    btn_y - 8.0,
                    12.0,
                    pal.text_muted,
                );
            }
        }
    }

    // Pie: siguiente misión y ayuda.
    let btn = Rect::new(area.x, area.y + area.h - 46.0, 220.0, 36.0);
    let hover = super::ui::point_in(btn, mp);
    let next_clicked = super::ui::button(
        btn,
        "Siguiente misión (N)",
        super::ui::ButtonKind::Secondary,
        hover,
        false,
        true,
        clicked,
    );
    if next_clicked || is_key_pressed(KeyCode::N) {
        match game.next_mission() {
            Ok(true) => {
                ui.status = "Comienza la siguiente misión.".to_string();
                ui.close_modal();
                return;
            }
            _ => {
                ui.status = "No hay más misiones.".to_string();
            }
        }
    }
    let footer = format!(
        "↑ ↓ elegir · rueda lista · 1-4 héroe · Enter {} · {} · P grupo · N siguiente · Esc cerrar",
        if selling {
            "vender"
        } else if merc_mode {
            "contratar"
        } else {
            "comprar"
        },
        if selling {
            "V comprar".to_string()
        } else if black_market {
            "V vender · F filtro".to_string()
        } else {
            "F filtro".to_string()
        }
    );
    super::menu::text_centered(
        &super::menu::ellipsis(&footer, area.w - 16.0, 13),
        area.x + area.w / 2.0,
        area.y + area.h - 9.0,
        13.0,
        pal.text_muted,
    );

    if is_key_pressed(KeyCode::Escape) {
        ui.close_modal();
        return;
    }
    if !guarded && (is_key_pressed(KeyCode::Enter) || do_action) {
        // Enter/clic ejecuta la acción del elemento seleccionado si es válida.
        if let Some(entry) = selected_entry
            && entry.disabled.is_none()
        {
            match &entry.action {
                ShopEntryAction::Sell(slot) => {
                    if let Some(hero) = selected_hero {
                        let events = game.sell_item(hero, *slot);
                        if let Some(event) = events.last() {
                            ui.status = super::panels::clean(&event.text());
                            ui.toast(ui.status.clone(), false);
                        }
                        ui.shop_scroll = 0;
                    }
                }
                ShopEntryAction::Hire(card_id) => {
                    if let Some(hero) = selected_hero {
                        let card_id = card_id.clone();
                        let events = game.hire_mercenary(hero, &card_id);
                        if let Some(event) = events.last() {
                            ui.status = super::panels::clean(&event.text());
                            ui.toast(ui.status.clone(), false);
                        }
                    }
                }
                ShopEntryAction::Buy(idx) => {
                    if let (Some(hero), Some(shop_item)) =
                        (heroes.get(hero_pos).copied(), catalog.get(*idx))
                    {
                        let events = game.buy_for(hero, &shop_item.id);
                        if let Some(event) = events.last() {
                            ui.status = super::panels::clean(&event.text());
                            let danger = ui.status.to_lowercase().contains("no ");
                            ui.toast(ui.status.clone(), danger);
                        }
                    }
                }
            }
        }
    }
    if merc_mode {
        item = item.min(merc_offers.len().saturating_sub(1));
    } else if !selling
        && !catalog
            .get(item)
            .is_some_and(|shop_item| shop_matches(filter, shop_item))
    {
        item = catalog
            .iter()
            .position(|shop_item| shop_matches(filter, shop_item))
            .unwrap_or(0);
    }
    ui.modal = Modal::Shop {
        item,
        hero_pos,
        filter,
        selling,
    };
}

fn shop_matches(filter: super::state::ShopFilter, item: &crate::game::shop::ShopItem) -> bool {
    use super::state::ShopFilter;
    use crate::game::shop::ShopEffect;
    match filter {
        ShopFilter::All => true,
        ShopFilter::Weapons => matches!(&item.effect, ShopEffect::Weapon(_)),
        ShopFilter::Armor => matches!(&item.effect, ShopEffect::Armor(_)),
        ShopFilter::Potions => matches!(&item.effect, ShopEffect::Potion(_)),
        ShopFilter::Tools => matches!(
            &item.effect,
            ShopEffect::Tools
                | ShopEffect::Bandolier
                | ShopEffect::HolyWater
                | ShopEffect::Abrojos
                | ShopEffect::SmokeBomb
                | ShopEffect::ReagentCase
        ),
        ShopFilter::Mercenaries => false,
    }
}

fn shop_visible_indices(
    filter: super::state::ShopFilter,
    catalog: &[crate::game::shop::ShopItem],
) -> Vec<usize> {
    catalog
        .iter()
        .enumerate()
        .filter(|(_, item)| shop_matches(filter, item))
        .map(|(index, _)| index)
        .collect()
}

/// Líneas del resumen de misión (compartidas por victoria intermedia y final).
fn summary_lines(game: &GameState) -> Vec<String> {
    let s = game.mission_summary();
    let title = game
        .missions
        .get(game.mission_index)
        .map(|path| super::menu::map_title(path))
        .unwrap_or_else(|| game.mission_name());
    vec![
        format!("Misión: {title}"),
        format!(
            "Rondas: {} · Explorado: {}% · Pasos: {}",
            s.rounds, s.explored_percent, s.steps
        ),
        format!(
            "Monstruos: {} derrotados · {} restantes",
            s.monsters_killed, s.monsters_remaining
        ),
        format!(
            "Trampas: {} activadas · {} desactivadas · {} restantes",
            s.traps_triggered, s.traps_disarmed, s.traps_remaining
        ),
        format!("Puertas secretas encontradas: {}", s.secret_doors_found),
        format!(
            "Daño infligido: {} · Daño recibido: {}",
            s.damage_dealt, s.damage_taken
        ),
        format!(
            "Oro encontrado: {} · Objetos: {}",
            s.gold_found, s.objects_found
        ),
        format!(
            "Héroes en pie: {} · Héroes caídos: {}",
            s.heroes_alive, s.heroes_lost
        ),
    ]
}

fn draw_mission_summary_modal(game: &GameState, ui: &mut UiState) {
    let mut lines = vec!["¡Misión completada!".to_string(), String::new()];
    lines.extend(summary_lines(game));
    lines.push(String::new());
    lines.push("La Armería y el Alquimista os esperan.".to_string());
    if super::menu::message_modal(ui, "Resumen de misión", &lines, "Ir a la tienda (Enter)") {
        ui.modal = Modal::Shop {
            item: 0,
            hero_pos: 0,
            filter: crate::gfx::state::ShopFilter::All,
            selling: false,
        };
    }
}

/// Diario de misión (F4): objetivo, pistas de Mentor, notas y registro.
fn draw_journal(game: &GameState, ui: &mut UiState) {
    let pal = super::theme::active();
    let width = (screen_width() - 60.0).min(820.0);
    let height = (screen_height() - 80.0).clamp(340.0, 680.0);
    let area = super::menu::modal_frame("Diario de misión (F4)", width, height);
    let tabs = ["1 Objetivo", "2 Pistas", "3 Notas", "4 Registro"];
    ui.journal_tab = ui.journal_tab.min(tabs.len() - 1);
    let tab_w = area.w / tabs.len() as f32;
    let mouse = mouse_position();
    let mp = vec2(mouse.0, mouse.1);
    let clicked = is_mouse_button_pressed(MouseButton::Left);
    for (i, label) in tabs.iter().enumerate() {
        let r = Rect::new(area.x + i as f32 * tab_w, area.y - 4.0, tab_w - 4.0, 32.0);
        let hover = super::ui::point_in(r, mp);
        let selected = i == ui.journal_tab;
        super::ui::beveled_panel(
            r,
            if selected { pal.panel_hi } else { pal.panel },
            if selected { pal.gold } else { pal.bronze },
            selected,
        );
        super::menu::text_centered(
            label,
            r.x + r.w / 2.0,
            r.y + 22.0,
            16.0,
            if selected { pal.gold_hi } else { pal.text },
        );
        if ((hover && clicked)
            || is_key_pressed(match i {
                0 => KeyCode::Key1,
                1 => KeyCode::Key2,
                2 => KeyCode::Key3,
                _ => KeyCode::Key4,
            }))
            && ui.journal_tab != i
        {
            ui.journal_tab = i;
            ui.journal_scroll = 0;
        }
    }
    if (is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::Q)) && ui.journal_tab > 0 {
        ui.journal_tab -= 1;
        ui.journal_scroll = 0;
    }
    if (is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::E))
        && ui.journal_tab + 1 < tabs.len()
    {
        ui.journal_tab += 1;
        ui.journal_scroll = 0;
    }
    if is_key_pressed(KeyCode::Tab) {
        ui.journal_tab = (ui.journal_tab + 1) % tabs.len();
        ui.journal_scroll = 0;
    }

    let content = Rect::new(area.x, area.y + 38.0, area.w - 4.0, area.h - 84.0);
    let max_text_w = content.w - 34.0;
    // Construye las líneas visuales de la pestaña activa.
    let mut lines: Vec<(String, Color, f32)> = Vec::new();
    let push_wrapped =
        |text: &str, color: Color, size: f32, lines: &mut Vec<(String, Color, f32)>| {
            for line in super::menu::wrap_all(text, max_text_w, size as u16) {
                lines.push((line, color, size));
            }
        };
    match ui.journal_tab {
        0 => {
            let title = game
                .missions
                .get(game.mission_index)
                .map(|path| super::menu::map_title(path))
                .unwrap_or_else(|| game.mission_name());
            push_wrapped(&format!("Misión: {title}"), pal.gold, 20.0, &mut lines);
            push_wrapped(
                &format!("Ronda {} · {}", game.round, game.phase_text()),
                pal.text_muted,
                15.0,
                &mut lines,
            );
            lines.push((String::new(), pal.text, 12.0));
            push_wrapped("Objetivo", pal.gold, 18.0, &mut lines);
            push_wrapped(game.objective_text(), pal.text, 17.0, &mut lines);
            lines.push((String::new(), pal.text, 12.0));
            if let Some(intro) = game.board.map.intro.as_deref() {
                push_wrapped("Introducción", pal.gold, 18.0, &mut lines);
                push_wrapped(intro, pal.text, 15.0, &mut lines);
            }
        }
        1 => {
            let hints = game.mentor_hints();
            if hints.is_empty() {
                push_wrapped(
                    "No hay pistas disponibles ahora mismo.",
                    pal.text_muted,
                    17.0,
                    &mut lines,
                );
            } else {
                let revealed = ui.hints_revealed.max(1).min(hints.len());
                for (i, hint) in hints.iter().take(revealed).enumerate() {
                    push_wrapped(&format!("{}. {hint}", i + 1), pal.text, 17.0, &mut lines);
                    lines.push((String::new(), pal.text, 8.0));
                }
            }
        }
        2 => {
            let mut notes = ui.journal_notes.clone();
            for (room, text) in &game.board.map.room_notes {
                if game
                    .board
                    .map
                    .active_rooms
                    .get(*room as usize)
                    .copied()
                    .unwrap_or(false)
                    && !notes.contains(text)
                {
                    notes.push(text.clone());
                }
            }
            if let Some(mission_notes) = game.board.map.notes.as_deref() {
                let trimmed = mission_notes.trim();
                if !trimmed.is_empty() && !notes.iter().any(|n| n == trimmed) {
                    notes.push(trimmed.to_string());
                }
            }
            if notes.is_empty() {
                push_wrapped(
                    "Aún no has descubierto notas ni pistas escritas.",
                    pal.text_muted,
                    17.0,
                    &mut lines,
                );
            } else {
                for note in &notes {
                    push_wrapped(&format!("• {note}"), pal.text, 16.0, &mut lines);
                    lines.push((String::new(), pal.text, 7.0));
                }
            }
        }
        _ => {
            if ui.log_view.is_empty() {
                push_wrapped("El registro está vacío.", pal.text_muted, 17.0, &mut lines);
            } else {
                for line in &ui.log_view {
                    push_wrapped(line, pal.text, 15.0, &mut lines);
                    lines.push((String::new(), pal.text, 4.0));
                }
            }
        }
    }
    // Alturas por línea y scroll en píxeles.
    let heights: Vec<f32> = lines
        .iter()
        .map(|(text, _, size)| {
            if text.is_empty() {
                super::menu::scaled(*size)
            } else {
                super::menu::scaled(*size) + 6.0
            }
        })
        .collect();
    let total_h: f32 = heights.iter().sum();
    let view_h = content.h;
    let max_scroll = (total_h - view_h).max(0.0);
    let over = super::ui::point_in(Rect::new(area.x, area.y, area.w, area.h), mp);
    let wheel = mouse_wheel().1;
    if over && wheel.abs() > 0.01 {
        let delta = if wheel > 0.0 { -54.0 } else { 54.0 };
        ui.journal_scroll = ((ui.journal_scroll as f32 + delta).clamp(0.0, max_scroll)) as usize;
    }
    ui.journal_scroll = ui.journal_scroll.min(max_scroll as usize);
    let mut y = content.y + super::menu::scaled(16.0) - ui.journal_scroll as f32;
    for (i, (text, color, size)) in lines.iter().enumerate() {
        let h = heights[i];
        if !text.is_empty() {
            let top = y - super::menu::scaled(*size);
            if top >= content.y - 2.0 && y <= content.y + view_h + 2.0 {
                super::menu::text(text, content.x + 8.0, y, *size, *color);
            }
        }
        y += h;
    }
    let track = Rect::new(content.x + content.w - 12.0, content.y, 10.0, content.h);
    if max_scroll > 0.0 {
        draw_rectangle(
            track.x,
            track.y,
            track.w,
            track.h,
            super::theme::with_alpha(super::theme::active().void, 0.9),
        );
        draw_rectangle_lines(track.x, track.y, track.w, track.h, 1.0, pal.bronze);
        let thumb_h = (track.h * (view_h / total_h).min(1.0)).max(28.0);
        let t = (ui.journal_scroll as f32 / max_scroll).clamp(0.0, 1.0);
        draw_rectangle(
            track.x + 1.0,
            track.y + t * (track.h - thumb_h),
            track.w - 2.0,
            thumb_h,
            pal.gold,
        );
    }
    // Botón contextual de pistas fijo en el pie.
    if ui.journal_tab == 1 {
        let hints = game.mentor_hints();
        let revealed = ui.hints_revealed.max(1).min(hints.len().max(1));
        let all = hints.is_empty() || revealed >= hints.len();
        let btn = Rect::new(area.x + area.w - 238.0, area.y + area.h - 40.0, 230.0, 32.0);
        let hover = super::ui::point_in(btn, mp);
        if super::ui::button(
            btn,
            if all {
                "Todas las pistas reveladas"
            } else {
                "Pedir pista a Mentor (P)"
            },
            super::ui::ButtonKind::Secondary,
            hover,
            false,
            !all,
            clicked,
        ) || (!all && is_key_pressed(KeyCode::P))
        {
            ui.hints_revealed = revealed + 1;
        }
    }
    super::menu::text_centered(
        "← → / 1-4 pestaña · rueda desplazar · Esc cerrar",
        area.x + area.w / 2.0,
        area.y + area.h - 8.0,
        13.0,
        pal.text_muted,
    );
    if is_key_pressed(KeyCode::Escape) {
        ui.close_modal();
    }
}

fn point_in(r: Rect, p: Vec2) -> bool {
    p.x >= r.x && p.x <= r.x + r.w && p.y >= r.y && p.y <= r.y + r.h
}
