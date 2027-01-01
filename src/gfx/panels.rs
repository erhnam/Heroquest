use crate::game::{Event, GameState, Phase};
use macroquad::prelude::*;
use macroquad::ui::{hash, root_ui, widgets::Window};

use super::state::UiState;
use super::theme;

/// Líneas cortas para el registro. Solo lo relevante: turnos, bloqueos,
/// puertas, ataques, descubrimientos y confirmaciones ya se ven en el mapa,
/// el panel, los flashes o los avisos con OK.
pub fn push_log(ui: &mut UiState, events: &[Event]) {
    for event in events {
        match event {
            Event::HeroDied { name, .. } => {
                ui.notices.push_back(format!("¡{name} HA MUERTO!"));
                ui.push_log(format!("¡{name} ha muerto!"));
            }
            Event::EnemyDied { name, .. } => {
                // Sin aviso modal: la bandeja de dados ya anunció la muerte.
                ui.push_log(format!("{name} eliminado."));
            }
            Event::TurnStarted { .. }
            | Event::TurnEnded { .. }
            | Event::Blocked { .. }
            | Event::DoorOpened { .. }
            | Event::RoomRevealed { .. }
            | Event::TrapDiscovered { .. }
            | Event::SecretDoorDiscovered { .. }
            | Event::FurnitureTrapDiscovered { .. }
            | Event::AttackResolved { .. }
            | Event::Moved { .. }
            | Event::MonsterMoved { .. }
            | Event::MonsterTurnEnded
            | Event::MonsterStunned { .. }
            | Event::MonsterAsleep { .. }
            | Event::PotionDrunk { .. }
            | Event::LootTaken { .. }
            | Event::ShopBought { .. } => {}
            _ => {
                if let Some(line) = short_line(event) {
                    ui.push_log(line);
                }
            }
        }
    }
}

/// Hallazgos de tesoro: se muestran en ventana (OK), no solo en el registro.
pub fn push_notices(ui: &mut UiState, game: &GameState, events: &[Event]) {
    for event in events {
        let line = match event {
            Event::GoldFound {
                name, amount, card, ..
            } => {
                if let Some(card) = card {
                    format!("{name} encuentra un tesoro:\n\n{card}\n\n+{amount} monedas de oro.")
                } else {
                    format!("{name} encuentra {amount} monedas de oro.")
                }
            }
            Event::HazardDrawn {
                name,
                damage,
                card: Some(card),
                ..
            } => {
                format!("{name} sufre una carta de peligro:\n\n{card}\n\nDaño: {damage}.")
            }
            Event::HazardDrawn {
                name,
                hazard,
                damage,
                ..
            } => {
                let title = if hazard.to_lowercase().contains("trampa") {
                    "¡Trampa activada!"
                } else {
                    "¡Peligro!"
                };
                format!("{title}\n\n{name}: {hazard}.\n\nDaño: {damage} Punto(s) Corporal(es).")
            }
            Event::PotionFound { potion, .. } => {
                let titulo = crate::game::cartas::titulo_o(potion, potion);
                let texto = crate::game::cartas::texto_o(potion, "");
                if texto.is_empty() {
                    format!("¡Poción encontrada: {titulo}!")
                } else {
                    format!("¡Poción encontrada: {titulo}!\n\n{texto}")
                }
            }
            Event::ScrollFound { scroll, .. } => {
                let titulo = crate::game::cartas::titulo_o(scroll, scroll);
                let texto = crate::game::cartas::texto_o_tipo(scroll, "Pergamino de Hechizo", "");
                if texto.is_empty() {
                    format!("¡Pergamino de {titulo}! (C para lanzarlo)")
                } else {
                    format!("¡Pergamino de {titulo}! (C para lanzarlo)\n\n{texto}")
                }
            }
            Event::WeaponFound { weapon, .. } => {
                let titulo = crate::game::cartas::titulo_o(weapon, weapon);
                let texto = crate::game::cartas::texto_o(weapon, "");
                if texto.is_empty() {
                    format!("¡Arma encontrada: {titulo}!")
                } else {
                    format!("¡Arma encontrada: {titulo}!\n\n{texto}")
                }
            }
            Event::ArmorFound { armor, .. } => {
                let titulo = crate::game::cartas::titulo_o(armor, armor);
                let texto = crate::game::cartas::texto_o(armor, "");
                if texto.is_empty() {
                    format!("¡Armadura encontrada: {titulo}!")
                } else {
                    format!("¡Armadura encontrada: {titulo}!\n\n{texto}")
                }
            }
            Event::ArtifactFound { artifact, .. } => {
                let titulo = crate::game::cartas::titulo_o(artifact, artifact);
                let texto = crate::game::cartas::texto_o(artifact, "");
                if texto.is_empty() {
                    format!("¡Artefacto encontrado: {titulo}! Pulsa Y para usarlo.")
                } else {
                    format!("¡Artefacto encontrado: {titulo}! Pulsa Y para usarlo.\n\n{texto}")
                }
            }
            Event::ArtifactUsed { artifact, .. } => {
                let titulo = crate::game::cartas::titulo_o(artifact, artifact);
                let texto = crate::game::cartas::texto_o(
                    artifact,
                    "todos los héroes visibles vuelven al inicio.",
                );
                format!("{titulo}: {texto}")
            }
            Event::PotionDrunk {
                name,
                potion,
                text,
                ..
            } => {
                let titulo = crate::game::cartas::titulo_o(potion, potion);
                let cuerpo = clean(text.trim());
                let cuerpo = if cuerpo.ends_with('.') {
                    cuerpo
                } else {
                    format!("{cuerpo}.")
                };
                format!("{name} bebe {titulo}.\n\n{cuerpo}")
            }
            Event::TrapDiscovered { .. } => {
                "¡Trampa descubierta!\n\nEn tu próximo turno, colócate junto a ella y haz clic sobre la trampa para elegir entre desactivarla (si tienes un Conjunto de Herramientas o eres el Enano), saltarla o activarla. También puedes usar Desactivar/J + dirección.".to_string()
            }
            Event::SecretDoorDiscovered { .. } => "¡Puerta secreta descubierta!".to_string(),
            Event::FurnitureTrapDiscovered { name, .. } => {
                format!(
                    "El {name} parece peligroso.\n\nEn tu próximo turno, colócate junto a él y haz clic sobre el mueble para desactivar su trampa (necesitas un Conjunto de Herramientas o ser el Enano) o activarla. También puedes usar Desactivar/J + dirección."
                )
            }
            Event::SearchResult(text) => clean(text),
            Event::EffectMessage(text) => clean(text),
            Event::Teleported { name, to, .. } => format!(
                "{name} se teletransporta a ({},{}).",
                to.x, to.y
            ),
            Event::MineGoldTaken { name, amount, .. } => format!(
                "¡{name} coge {amount} monedas de la mina!\n\nMientras las lleve NO puede atacar ni defenderse.\nPulsa G (Recoger) para soltarlas: desaparecerán."
            ),
            Event::MineGoldDropped { name, amount, .. } => {
                format!("{name} suelta {amount} monedas de la mina: se desvanecen.")
            }
            Event::ExitRoll {
                total, success, ..
            } => {
                if *success {
                    format!("La escalera mágica cede ({total}): ¡salís de la misión!")
                } else {
                    format!("La escalera no cede ({total}): hacen falta 2 o 12.")
                }
            }
            Event::RoomRevealed { room } => {
                let Some((_, text)) = game
                    .board
                    .map
                    .room_notes
                    .iter()
                    .find(|(r, _)| *r == *room)
                else {
                    continue;
                };
                text.clone()
            }
            Event::SpellCast {
                caster,
                caster_name,
                spell,
                target_name,
                text,
                ..
            } if game
                .board
                .entity(*caster)
                .is_some_and(|entity| entity.is_enemy()) =>
            {
                let target = target_name
                    .as_deref()
                    .map(|t| format!(" sobre {t}"))
                    .unwrap_or_default();
                format!("{caster_name} lanza {spell}{target}: {text}.")
            }
            Event::DungeonEventCard { card, outcome } => {
                // La carta ya se ha mostrado antes de resolverla: aquí solo
                // va el resultado, sin repetir su texto.
                let titulo = crate::game::cartas::titulo_o(card.name(), card.name());
                let mut text = format!("EVENTO: {titulo}");
                if !outcome.is_empty() {
                    text.push_str("\n\n");
                    text.push_str(outcome);
                }
                text
            }
            _ => continue,
        };
        if matches!(
            event,
            Event::RoomRevealed { .. } | Event::SearchResult(_) | Event::DungeonEventCard { .. }
        ) {
            ui.add_journal_note(line.clone());
        }
        if matches!(event, Event::EffectMessage(_)) {
            ui.notices.push_back(line.clone());
            ui.effect_notice_text = Some(line);
        } else if !ui.notices.contains(&line) {
            ui.notices.push_back(line);
        }
    }
}

/// Limpia los emoji de dados para la fuente del gfx (sin emoji): 💀→X,
/// ⬜→O, ⬛→#. En TUI se ven los emoji tal cual.
pub fn clean(s: &str) -> String {
    s.replace('💀', "X").replace('⬜', "O").replace('⬛', "#")
}

fn short_line(event: &Event) -> Option<String> {
    let line: Option<String> = match event {
        Event::TurnStarted { name, movement, .. } => Some(format!(">> {name} (mov {movement})")),
        Event::Blocked { name, reason, .. } => Some(format!("X {name}: {reason}")),
        Event::DoorOpened { secret, .. } => Some(if *secret {
            "Puerta secreta abierta.".to_string()
        } else {
            "Puerta abierta.".to_string()
        }),
        Event::TrapDiscovered { .. } => Some("Trampa descubierta.".to_string()),
        Event::SecretDoorDiscovered { .. } => Some("Puerta secreta descubierta.".to_string()),
        Event::FurnitureTrapDiscovered { name, .. } => Some(format!("El {name} parece peligroso.")),
        Event::TrapTriggered {
            name,
            damage,
            dodged,
            ..
        } => {
            if *dodged {
                Some(format!("{name} esquiva la trampa."))
            } else {
                Some(format!("{name} sufre trampa (-{damage})."))
            }
        }
        Event::TrapDisarmed { name, .. } => Some(format!("{name} desactiva la trampa.")),
        Event::TrapDisarmFailed { name, damage, .. } => Some(format!("{name} falla (-{damage}).")),
        Event::AttackResolved {
            attacker_name,
            defender_name,
            damage,
            killed,
            ..
        } => {
            let mut line = format!("{attacker_name} -> {defender_name} (-{damage})");
            if *killed {
                line.push_str(" ¡ELIMINADO!");
            }
            Some(line)
        }
        Event::SpellCast {
            caster_name,
            spell,
            target_name,
            text,
            ..
        } => {
            let target = target_name
                .as_deref()
                .map(|t| format!(" → {t}"))
                .unwrap_or_default();
            Some(format!("{caster_name}: {spell}{target} ({text})"))
        }
        Event::MonsterTurnStarted => Some("--- Turno de Zargon ---".to_string()),
        Event::MonsterStunned { name, .. } | Event::HeroStunned { name, .. } => {
            Some(format!("{name} pierde el turno."))
        }
        Event::HeroAsleep { name, .. } | Event::MonsterAsleep { name, .. } => {
            Some(format!("{name} sigue dormido."))
        }
        Event::HeroDied { name, .. } => Some(format!("¡{name} HA MUERTO!")),
        Event::EnemyDied { name, .. } => Some(format!("{name} derrotado.")),
        Event::SearchResult(text) | Event::Info(text) | Event::EffectMessage(text) => {
            Some(text.clone())
        }
        Event::DungeonEventCheck {
            roll, threshold, ..
        } => {
            if roll >= threshold {
                Some(format!("Dado de eventos: {roll}. ¡Carta!"))
            } else {
                Some(format!("Dado de eventos: {roll}. Nada."))
            }
        }
        Event::DungeonEventCard { card, outcome } => {
            let titulo = crate::game::cartas::titulo_o(card.name(), card.name());
            Some(if outcome.is_empty() {
                format!("Evento: {titulo}.")
            } else {
                format!("Evento: {titulo} — {outcome}")
            })
        }
        Event::DungeonEventChoice { card } => {
            let titulo = crate::game::cartas::titulo_o(card.name(), card.name());
            Some(format!("Evento: {titulo} (elige)."))
        }
        Event::DungeonRedRoll { title, result, .. }
        | Event::DungeonDiceRoll { title, result, .. } => Some(format!("{title}: {result}")),
        Event::SpellRoll { spell, result, .. } => Some(format!("{spell}: {result}")),
        Event::TeleportRoll {
            name, total, to, ..
        } => Some(match to {
            Some(pos) => format!("{name}: {total} → ({},{})", pos.x, pos.y),
            None => format!("{name}: {total} (sin casilla)"),
        }),
        Event::Teleported { name, to, .. } => {
            Some(format!("{name} aparece en ({},{})", to.x, to.y))
        }
        Event::MineGoldTaken { name, amount, .. } => Some(format!(
            "{name} coge {amount} oro de la mina (G para soltarlo)."
        )),
        Event::MineGoldDropped { name, .. } => Some(format!("{name} suelta el oro de la mina.")),
        Event::ExitRoll { total, success, .. } => Some(if *success {
            format!("Salida mágica: {total}. ¡Misión completada!")
        } else {
            format!("Salida mágica: {total}. Se necesita 2 o 12.")
        }),
        Event::GoldFound { amount, .. } => Some(format!("+{amount} oro.")),
        Event::PotionFound { potion, .. } => {
            let titulo = crate::game::cartas::titulo_o(potion, potion);
            Some(format!("Poción: {titulo}."))
        }
        Event::ScrollFound { scroll, .. } => {
            let titulo = crate::game::cartas::titulo_o(scroll, scroll);
            Some(format!("¡Pergamino de {titulo}! (C para lanzarlo)"))
        }
        Event::WeaponFound { weapon, .. } => {
            let titulo = crate::game::cartas::titulo_o(weapon, weapon);
            Some(format!("¡{titulo}!"))
        }
        Event::ArmorFound { armor, .. } => {
            let titulo = crate::game::cartas::titulo_o(armor, armor);
            Some(format!("¡{titulo}!"))
        }
        Event::ArtifactFound { artifact, .. } => {
            let titulo = crate::game::cartas::titulo_o(artifact, artifact);
            Some(format!("¡{titulo}! (Y)"))
        }
        Event::ArtifactUsed { artifact, .. } => {
            let titulo = crate::game::cartas::titulo_o(artifact, artifact);
            Some(format!("{titulo} usado."))
        }
        Event::HazardDrawn { hazard, damage, .. } => Some(format!("¡{hazard}! (-{damage})")),
        Event::WanderingMonster { name, .. } => Some(format!("¡Monstruo errante: {name}!")),
        Event::MonstersSummoned { name, count, .. } => Some(format!("¡{name} invoca {count}!")),
        Event::PotionDrunk {
            name, potion, roll, ..
        } => {
            let titulo = crate::game::cartas::titulo_o(potion, potion);
            if let Some(roll) = roll {
                Some(format!("{name} bebe {titulo} (dado rojo {roll})."))
            } else {
                Some(format!("{name} bebe {titulo}."))
            }
        }
        Event::LootTaken {
            name,
            gold,
            potions,
            keys,
            ..
        } => {
            let mut line = format!("{name} recoge");
            if *gold > 0 {
                line.push_str(&format!(" {gold} oro"));
            }
            if !potions.is_empty() {
                line.push_str(&format!(" +{} pociones", potions.len()));
            }
            if !keys.is_empty() {
                line.push_str(&format!(" +{} objetos de misión", keys.len()));
            }
            Some(line + ".")
        }
        Event::ShopBought {
            name, item, price, ..
        } => Some(format!("{name} compra {item} ({price}).")),
        Event::ObjectiveMet => Some("¡Objetivo! ¡A la Escalera!".to_string()),
        Event::Victory => Some("¡MISION COMPLETADA!".to_string()),
        Event::Defeat => Some("MISION FALLIDA.".to_string()),
        _ => None,
    };
    line
}

pub fn draw(game: &GameState, ui: &mut UiState) {
    // El panel completo (estado y registro) es solo una herramienta de
    // depuración: sin F2 no se dibuja y el tablero usa todo el ancho.
    if !ui.debug_revealed {
        return;
    }
    let panel_w = 330.0;
    let panel_x = screen_width() - panel_w - 10.0;
    if panel_x < 100.0 {
        return;
    }
    // Registro anclado abajo: siempre se ven las últimas líneas que caben
    // en el panel (las nuevas empujan a las viejas hacia arriba).
    let line_h = 20.0;
    let used_above = 380.0;
    let capacity = ((screen_height() - 20.0 - used_above) / line_h).clamp(4.0, 40.0) as usize;
    let debug_revealed = ui.debug_revealed;
    let log_lines: Vec<String> = ui
        .log_view
        .iter()
        .rev()
        .take(capacity)
        .cloned()
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    Window::new(
        hash!("side-panel"),
        vec2(panel_x, 10.0),
        vec2(panel_w, screen_height() - 20.0),
    )
    .label(&format!("{} — {}", "HeroQuest", game.mission_name()))
    .titlebar(true)
    .movable(false)
    .ui(&mut root_ui(), |ui| {
        ui.label(
            None,
            &format!("Ronda {} — {}", game.round, game.phase_text()),
        );
        if let Some(hero) = game.current_hero() {
            ui.label(
                None,
                &format!(
                    "{} (PV {}/{}, PM {}/{})",
                    hero.name(),
                    hero.vitality.body,
                    hero.vitality.max_body,
                    hero.vitality.mind,
                    hero.vitality.max_mind
                ),
            );
            // Avisos importantes: solo aparecen cuando son relevantes, así
            // que no ensucian el panel en un turno normal.
            if hero.in_pit {
                ui.label(None, "EN FOSO: -1 dado");
            }
            if hero.unconscious() {
                ui.label(
                    None,
                    "INCONSCIENTE (0 PM): 1 dado rojo, ataca 1, defiende 2",
                );
            }
            if hero.carrying_mine_gold {
                ui.label(
                    None,
                    "ORO DE LA MINA: no ataca ni defiende (G para soltarlo)",
                );
            }
            if hero.artifacts.iter().any(|a| a == "retorno") {
                ui.label(None, "ANILLO DEL RETORNO: Y para volver al inicio");
            }
            if game.turn.must_leave {
                ui.label(None, "¡ENTRE ESCOMBROS! Sal a casilla libre.");
            }
        } else {
            ui.label(None, "Sin héroe activo.");
        }
        ui.separator();
        ui.label(None, "Objetivo:");
        ui.label(None, game.objective_text());
        ui.separator();
        ui.label(None, "Controles:");
        ui.label(None, "M mover · A atacar · C magia");
        ui.label(None, "H habilidad · S buscar · G recoger · P grupo");
        ui.label(None, "Y anillo · F2 estado y registro");

        // Todo el detalle de estado y el registro completo quedan ocultos
        // hasta activar la depuración con F2.
        if debug_revealed {
            ui.separator();
            ui.label(None, "Estado (F2):");
            if let Some(hero) = game.current_hero() {
                let total = game.turn.movement_total.max(1);
                let left = game.turn.movement_remaining.min(total);
                let mut pips = String::new();
                for i in 0..total {
                    pips.push(if i < left { '#' } else { '.' });
                }
                ui.label(None, &format!("MOV {left}/{total} [{pips}]"));
                ui.label(
                    None,
                    &format!(
                        "Accion principal: {} · Busqueda: {}",
                        if game.turn.primary_taken {
                            "usada"
                        } else {
                            "disponible"
                        },
                        if game.turn.search_taken {
                            "usada"
                        } else {
                            "disponible"
                        }
                    ),
                );
                ui.label(
                    None,
                    &format!(
                        "Atq {}D  Def {}D  Oro {}",
                        hero.attack_dice(),
                        hero.defense_dice(),
                        hero.gold
                    ),
                );
                let arma = hero
                    .weapon
                    .as_ref()
                    .map(|w| w.name.as_str())
                    .unwrap_or("sin arma");
                ui.label(
                    None,
                    &format!("Arma: {arma}  Pociones: {}", hero.potions.len()),
                );
                if !hero.spells.is_empty() {
                    let spells_total = hero
                        .spells
                        .iter()
                        .filter(|s| !s.element.is_ability())
                        .count();
                    let spells_left = hero.available_spells().len();
                    if spells_total > 0 {
                        ui.label(None, &format!("Hechizos (C): {spells_left}/{spells_total}"));
                    }
                    let abilities_total = hero
                        .spells
                        .iter()
                        .filter(|s| s.element.is_ability())
                        .count();
                    let abilities_left = game.available_abilities().len();
                    if abilities_total > 0 {
                        ui.label(
                            None,
                            &format!("Habilidades (H): {abilities_left}/{abilities_total}"),
                        );
                    }
                    if !hero.scrolls.is_empty() {
                        ui.label(None, &format!("Pergaminos (C): {}", hero.scrolls.len()));
                    }
                }
                ui.label(
                    None,
                    &format!("Posición: ({}, {})", hero.position.x, hero.position.y),
                );
            }
            ui.separator();
            ui.label(None, "Grupo:");
            for id in game.board.living_heroes() {
                if let Some(hero) = game.board.entity(id) {
                    let marker = if Some(id) == game.current_hero_id() {
                        ">"
                    } else {
                        " "
                    };
                    ui.label(
                        None,
                        &format!(
                            "{marker} {} {}/{}",
                            hero.name(),
                            hero.vitality.body,
                            hero.vitality.max_body
                        ),
                    );
                }
            }
            if game.phase == Phase::Shop {
                ui.label(None, "Tienda abierta (modal). Pulsa N para seguir.");
            }
            ui.label(None, &format!("Mazo: {} cartas", game.deck.remaining()));
            ui.separator();
            ui.label(None, "Registro (F2):");
            for line in &log_lines {
                ui.label(None, line);
            }
        }
        let _ = ui;
    });
    let _ = ui;
}

/// Crea el haz de un hechizo en cuanto se lanza, sin esperar a la bandeja
/// de dados. Así el efecto se ve antes de que el objetivo desaparezca o de
/// que los monstruos empiecen a actuar.
pub fn push_spell_fx(ui: &mut UiState, game: &GameState, events: &[Event]) {
    for event in events {
        let Event::SpellCast {
            caster,
            target_name,
            target_pos,
            ..
        } = event
        else {
            continue;
        };
        let Some(caster_entity) = game.board.entity(*caster) else {
            continue;
        };
        let from = (caster_entity.position.x, caster_entity.position.y);
        // Preferimos la posición capturada al lanzar: el objetivo puede
        // haber muerto y desaparecido del tablero.
        let to = target_pos
            .map(|p| (p.x, p.y))
            .or_else(|| {
                target_name.as_ref().and_then(|name| {
                    game.board
                        .entities
                        .iter()
                        .find(|e| e.name() == name)
                        .map(|e| (e.position.x, e.position.y))
                })
            })
            .unwrap_or(from);
        let pal = theme::palette(ui.high_contrast, ui.colorblind);
        let color = if caster_entity.is_hero() {
            pal.spell_hero
        } else {
            pal.spell_enemy
        };
        let now = macroquad::time::get_time();
        ui.spell_fx.push(super::state::SpellFx {
            from,
            to,
            color,
            t0: now,
            dur: 0.85,
        });
        // El haz recorre la línea antes de que aparezca la tirada.
        ui.dice_gate_until = ui.dice_gate_until.max(now + 0.55);
    }
}

/// Convierte eventos ya resueltos en efectos tipados sobre el tablero
/// (texto flotante, impactos, anillos, muertes y embestidas). Es solo
/// presentacional: no altera el estado de reglas ni el RNG.
pub fn push_events(ui: &mut UiState, game: &GameState, events: &[Event]) {
    use super::fx;
    let pal = theme::palette(ui.high_contrast, ui.colorblind);
    let now = macroquad::time::get_time();
    let pos_of =
        |id: crate::entity::EntityId| game.board.entity(id).map(|e| (e.position.x, e.position.y));
    for event in events {
        match event {
            Event::AttackResolved {
                attacker,
                defender,
                damage,
                killed,
                stunned,
                defender_is_hero,
                ..
            } => {
                let Some(tpos) = pos_of(*defender) else {
                    continue;
                };
                let apos = pos_of(*attacker).unwrap_or(tpos);
                fx::push_lunge(ui, *attacker, apos, tpos, pal.attack, now);
                if *damage > 0 {
                    fx::push_float(ui, tpos, format!("-{damage} PC"), pal.danger, now);
                    fx::push_impact(ui, tpos, pal.enemy, now);
                }
                if *stunned {
                    fx::push_float(ui, tpos, "¡Aturdido!", pal.amber, now);
                }
                if *killed {
                    let grave = if *defender_is_hero {
                        "¡Ha caído!"
                    } else {
                        "¡Derrotado!"
                    };
                    fx::push_death(ui, tpos, pal.enemy, now);
                    fx::push_float(ui, tpos, grave, pal.danger, now);
                    fx::push_shake(ui, 0.8, now);
                }
            }
            Event::TrapTriggered {
                pos,
                damage,
                dodged,
                ..
            } => {
                let cell = (pos.x, pos.y);
                fx::push_float(
                    ui,
                    cell,
                    if *dodged { "¡Esquivada!" } else { "¡Trampa!" },
                    pal.trap_danger,
                    now,
                );
                if *damage > 0 {
                    fx::push_float(ui, cell, format!("-{damage} PC"), pal.danger, now);
                    fx::push_impact(ui, cell, pal.trap_danger, now);
                }
                if !*dodged {
                    fx::push_shake(ui, 0.6, now);
                }
            }
            Event::TrapDisarmed { pos, .. } => {
                let cell = (pos.x, pos.y);
                fx::push_float(ui, cell, "¡Desarmada!", pal.gold_hi, now);
                fx::push_ring(ui, cell, pal.gold, now);
            }
            Event::TrapDisarmFailed { pos, damage, .. } => {
                let cell = (pos.x, pos.y);
                if *damage > 0 {
                    fx::push_float(ui, cell, format!("-{damage} PC"), pal.danger, now);
                }
                fx::push_float(ui, cell, "¡Fallo!", pal.trap_danger, now);
                fx::push_impact(ui, cell, pal.trap_danger, now);
            }
            Event::DoorOpened { pos, .. } => {
                fx::push_ring(ui, (pos.x, pos.y), pal.gold, now);
            }
            Event::SecretDoorDiscovered { pos } => {
                let cell = (pos.x, pos.y);
                fx::push_float(ui, cell, "¡Puerta secreta!", pal.secret, now);
                fx::push_ring(ui, cell, pal.secret, now);
            }
            Event::SpellCast {
                caster,
                spell,
                target_pos,
                text,
                ..
            } => {
                let is_hero = game.board.entity(*caster).is_some_and(|e| e.is_hero());
                let color = if is_hero {
                    pal.spell_hero
                } else {
                    pal.spell_enemy
                };
                let to = target_pos
                    .map(|p| (p.x, p.y))
                    .or_else(|| pos_of(*caster))
                    .unwrap_or((0, 0));
                fx::push_ring(ui, to, color, now);
                if let Some(label) = fx::restore_label(text) {
                    fx::push_float(ui, to, label, pal.heal, now);
                } else if spell.chars().count() <= 16 {
                    fx::push_float(ui, to, format!("¡{spell}!"), color, now);
                }
            }
            Event::HeroStunned { hero, .. } => {
                if let Some(cell) = pos_of(*hero) {
                    fx::push_float(ui, cell, "¡Aturdido!", pal.amber, now);
                }
            }
            Event::MonsterStunned { enemy, .. } => {
                if let Some(cell) = pos_of(*enemy) {
                    fx::push_float(ui, cell, "¡Aturdido!", pal.amber, now);
                }
            }
            Event::HeroAsleep { hero, .. } => {
                if let Some(cell) = pos_of(*hero) {
                    fx::push_float(ui, cell, "¡Dormido!", pal.arcane, now);
                }
            }
            Event::MonsterAsleep { enemy, .. } => {
                if let Some(cell) = pos_of(*enemy) {
                    fx::push_float(ui, cell, "¡Dormido!", pal.arcane, now);
                }
            }
            Event::HeroDied { hero, .. } => {
                if let Some(cell) = pos_of(*hero) {
                    fx::push_death(ui, cell, pal.danger, now);
                    fx::push_float(ui, cell, "¡Ha caído!", pal.danger, now);
                    fx::push_shake(ui, 0.9, now);
                }
            }
            Event::EnemyDied { enemy, .. } => {
                if let Some(cell) = pos_of(*enemy) {
                    fx::push_death(ui, cell, pal.enemy, now);
                    fx::push_float(ui, cell, "¡Derrotado!", pal.enemy, now);
                    fx::push_shake(ui, 0.7, now);
                }
            }
            Event::MonstersSummoned { caster, count, .. } => {
                if let Some(cell) = pos_of(*caster) {
                    fx::push_ring(ui, cell, pal.secret, now);
                    fx::push_float(ui, cell, format!("¡{count} invocados!"), pal.secret, now);
                }
            }
            Event::WanderingMonster { pos, .. } => {
                fx::push_ring(ui, (pos.x, pos.y), pal.amber, now);
            }
            Event::Teleported { to, .. } => {
                fx::push_ring(ui, (to.x, to.y), pal.arcane, now);
            }
            Event::GoldFound { hero, amount, .. } => {
                if let Some(cell) = pos_of(*hero)
                    && *amount > 0
                {
                    fx::push_float(ui, cell, format!("+{amount} oro"), pal.gold, now);
                }
            }
            Event::LootTaken {
                hero,
                gold,
                potions,
                keys,
                weapon,
                ..
            } => {
                if let Some(cell) = pos_of(*hero) {
                    if *gold > 0 {
                        fx::push_float(ui, cell, format!("+{gold} oro"), pal.gold, now);
                    } else if weapon.is_some() {
                        fx::push_float(ui, cell, "¡Arma!", pal.gold_hi, now);
                    } else if !potions.is_empty() {
                        fx::push_float(ui, cell, "¡Poción!", pal.heal, now);
                    } else if !keys.is_empty() {
                        fx::push_float(ui, cell, "¡Llave!", pal.gold_hi, now);
                    }
                }
            }
            Event::HazardDrawn {
                hero, damage, card, ..
            } => {
                if let Some(cell) = pos_of(*hero)
                    && card.is_none()
                {
                    if *damage > 0 {
                        fx::push_float(ui, cell, format!("-{damage} PC"), pal.danger, now);
                        fx::push_impact(ui, cell, pal.trap_danger, now);
                    } else {
                        fx::push_float(ui, cell, "¡Peligro!", pal.amber, now);
                    }
                }
            }
            Event::PotionDrunk { hero, text, .. } => {
                if let Some(cell) = pos_of(*hero) {
                    let label = fx::restore_label(text).unwrap_or_else(|| "¡Poción!".to_string());
                    fx::push_float(ui, cell, label, pal.heal, now);
                }
            }
            _ => {}
        }
    }
}
