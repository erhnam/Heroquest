use crate::Action;
use crate::game::{GameState, Phase};
use macroquad::prelude::*;

use super::state::{Modal, UiState};

/// Altura de la barra de acciones.
pub const BAR_H: f32 = 58.0;
/// Altura de la barra de datos del héroe (debajo de la anterior).
pub const HERO_BAR_H: f32 = 40.0;
/// Reserva total superior para el tablero.
pub const TOP_H: f32 = BAR_H + HERO_BAR_H + 6.0;

fn bar_span(show_panel: bool) -> (f32, f32) {
    // El panel lateral solo existe con F2; sin él las barras usan todo el ancho.
    let reserved = if show_panel { 350.0 } else { 14.0 };
    (10.0, (screen_width() - reserved).max(200.0))
}

/// Tira los dados de movimiento pendientes (lo mismo que la tecla M).
pub fn request_move_roll(game: &GameState, ui: &mut UiState) {
    if let Some(pending) = game.turn.pending_move {
        let faces: Vec<u8> = (0..pending)
            .map(|_| macroquad::rand::gen_range(1, 7) as u8)
            .collect();
        ui.move_tray = Some(super::state::MoveTray {
            faces,
            rolling: true,
            land_at: get_time() + 0.9,
        });
        ui.modal = Modal::MoveChoice;
    } else {
        ui.status = "Ya tienes movimiento este turno.".to_string();
    }
}

fn open_spells(game: &GameState, ui: &mut UiState, only_scrolls: bool) {
    if game.phase != Phase::HeroTurn {
        return;
    }
    if let Some(reason) = game.cast_block_reason() {
        ui.status = reason;
        return;
    }
    if only_scrolls {
        let has = game.current_hero().is_some_and(|h| !h.scrolls.is_empty());
        if !has {
            ui.status = "Sin pergaminos (se lanzan con C).".to_string();
            return;
        }
    } else if game.available_casts().is_empty() {
        ui.status =
            "No te quedan hechizos ni pergaminos (C). Las habilidades van con H.".to_string();
        return;
    }
    ui.modal = Modal::SpellList;
}

struct Btn {
    id: &'static str,
    label: String,
    enabled: bool,
}

fn buttons(game: &GameState, ui: &UiState) -> Vec<Btn> {
    let hero_turn =
        game.phase == Phase::HeroTurn && ui.modal == Modal::None && ui.dice_queue.is_empty();
    let pending = game.turn.pending_move;
    let in_trapdoor = game.current_hero().is_some_and(|h| h.in_trapdoor);
    let move_label = if in_trapdoor {
        "Trepar: flechas".into()
    } else {
        match pending {
            Some(2) if !game.board.has_visible_enemies() => "Mover: 8".into(),
            Some(_) if game.turn.movement_remaining == 0 => "Tirar (M)".into(),
            Some(_) => format!(
                "Mover {}/{} · M tirar",
                game.turn.movement_remaining, game.turn.movement_total
            ),
            None => format!(
                "Mover {}/{}",
                game.turn.movement_remaining, game.turn.movement_total
            ),
        }
    };
    vec![
        Btn {
            id: "mover",
            label: move_label,
            enabled: hero_turn && (pending.is_some() || in_trapdoor),
        },
        Btn {
            id: "dec",
            label: "-".into(),
            enabled: hero_turn && pending.is_some_and(|n| n > 1),
        },
        Btn {
            id: "count",
            label: pending.map(|n| n.to_string()).unwrap_or_else(|| "-".into()),
            enabled: false,
        },
        Btn {
            id: "inc",
            label: "+".into(),
            enabled: hero_turn && pending.is_some_and(|n| n < 8),
        },
        Btn {
            id: "atacar",
            label: "Atacar".into(),
            enabled: hero_turn,
        },
        Btn {
            id: "magia",
            label: "Magia".into(),
            enabled: hero_turn,
        },
        Btn {
            id: "pergam",
            label: "Pergamino".into(),
            enabled: hero_turn,
        },
        Btn {
            id: "potion",
            label: "Poción".into(),
            enabled: hero_turn,
        },
        Btn {
            id: "equipo",
            label: "Equipo".into(),
            enabled: hero_turn,
        },
        Btn {
            id: "trampa",
            label: "Desactivar".into(),
            enabled: hero_turn,
        },
        Btn {
            id: "buscar",
            label: "Buscar".into(),
            enabled: hero_turn,
        },
        Btn {
            id: "fin",
            label: "Fin".into(),
            enabled: hero_turn,
        },
        Btn {
            id: "menu",
            label: "Menú".into(),
            enabled: true,
        },
        Btn {
            id: "misiones",
            label: "Misiones".into(),
            enabled: true,
        },
    ]
}

fn layout(show_panel: bool) -> Vec<(&'static str, Rect)> {
    // Se recalcula igual en draw y en poll.
    let (x0, x1) = bar_span(show_panel);
    // Necesitamos las anchuras: las replicamos del botón estándar.
    let widths: Vec<(&str, f32)> = vec![
        ("mover", 128.0),
        ("dec", 34.0),
        ("count", 36.0),
        ("inc", 34.0),
        ("atacar", 92.0),
        ("magia", 92.0),
        ("pergam", 108.0),
        ("potion", 92.0),
        ("equipo", 92.0),
        ("trampa", 104.0),
        ("buscar", 92.0),
        ("fin", 74.0),
        ("menu", 88.0),
        ("misiones", 104.0),
    ];
    let mut out = Vec::new();
    let mut x = x0 + 4.0;
    for (id, w) in widths {
        if x + w > x1 {
            break;
        }
        out.push((id, Rect::new(x, 10.0, w, 38.0)));
        x += w + 6.0;
    }
    out
}

/// Clicks de la barra. Llamar desde `input::poll` antes que el tablero.
/// Devuelve como mucho una `Action` (Fin de turno); lo demás muta `ui`.
pub fn poll(game: &GameState, ui: &mut UiState) -> Option<Action> {
    if game.phase != Phase::HeroTurn
        || ui.modal != Modal::None
        || !ui.dice_queue.is_empty()
        || ui.enemy_busy()
    {
        return None;
    }
    if macroquad::ui::root_ui().is_mouse_captured() {
        return None;
    }
    if !is_mouse_button_pressed(MouseButton::Left) {
        return None;
    }
    let (mx, my) = mouse_position();
    let rects = layout(ui.debug_revealed);
    let hit = rects.iter().find(|(_, r)| r.contains(vec2(mx, my)));
    let (id, _) = hit?;
    match *id {
        "mover" => {
            if game.current_hero().is_some_and(|h| h.in_trapdoor) {
                ui.status =
                    "Estás en una trampilla: usa una dirección (flechas o clic adyacente) para intentar trepar (1 Dado de Combate; Escudo Negro)."
                        .to_string();
            } else if matches!(game.turn.pending_move, Some(2)) && !game.board.has_visible_enemies()
            {
                // Sin enemigos mostrados y tirada estándar: Mover son los 8
                // directos; si hay que tirar, sale la bandeja.
                ui.push(Action::TakeEight);
            } else {
                request_move_roll(game, ui);
            }
            None
        }
        "dec" => {
            ui.push(Action::AdjustMove { delta: -1 });
            None
        }
        "inc" => {
            ui.push(Action::AdjustMove { delta: 1 });
            None
        }
        "atacar" => {
            ui.mode = super::state::InputMode::Attack;
            ui.modal = Modal::None;
            ui.status = "Atacar: haz clic en un enemigo o Hielo Mágico al alcance.".to_string();
            None
        }
        "magia" => {
            open_spells(game, ui, false);
            None
        }
        "pergam" => {
            open_spells(game, ui, true);
            None
        }
        "potion" => {
            ui.modal = Modal::Potion;
            None
        }
        "equipo" => {
            ui.modal = Modal::Equipment {
                filter: super::state::ItemFilter::All,
            };
            None
        }
        "trampa" => {
            ui.modal = Modal::Disarm;
            ui.status =
                "Desactivar: elige la dirección de la trampa descubierta (flechas).".to_string();
            None
        }
        "buscar" => {
            ui.modal = Modal::Search;
            None
        }
        "fin" => Some(Action::EndTurn),
        "menu" => {
            ui.want_menu = true;
            None
        }
        "misiones" => {
            ui.want_missions = true;
            None
        }
        _ => None,
    }
}

/// Dibuja la barra superior con los botones de acción.
/// Barra inferior con los datos del héroe activo (cambia con el turno).
pub fn draw_hero_bar(game: &GameState, ui: &UiState) {
    let (x0, x1) = bar_span(ui.debug_revealed);
    let y = BAR_H + 2.0;
    draw_rectangle(
        x0,
        y,
        x1 - x0,
        HERO_BAR_H,
        Color::new(0.10, 0.09, 0.14, 1.0),
    );
    draw_rectangle_lines(
        x0,
        y,
        x1 - x0,
        HERO_BAR_H,
        1.0,
        Color::new(0.33, 0.30, 0.40, 1.0),
    );
    let cy = y + HERO_BAR_H * 0.5;
    let (mx, _my) = mouse_position();
    let mut x = x0 + 12.0;

    let text_at = |s: &str, x: f32, size: f32, color: Color| {
        let d = measure_text(s, None, size as u16, 1.0);
        draw_text(s, x, cy + d.height / 2.0 - 3.0, size, color);
        d.width
    };

    let Some(hero) = game.current_hero() else {
        let zargon = game.has_pending_enemy_phase() || game.phase == Phase::EnemyTurn;
        let (label, color) = if zargon {
            (
                "Turno de Zargon: los monstruos se mueven y atacan…",
                Color::new(0.82, 0.45, 0.95, 1.0),
            )
        } else {
            ("Sin héroe activo", GRAY)
        };
        text_at(label, x, 17.0, color);
        return;
    };
    let alive = game.phase == Phase::HeroTurn;
    let name_color = if alive { WHITE } else { GRAY };

    // Nombre.
    x += text_at(hero.name(), x, 18.0, name_color) + 16.0;

    // Puntos de Cuerpo (rojos) y de Mente (amarillos), con pips como MOV.
    let draw_pips = |x: f32, value: u8, max: u8, color: Color| {
        let total = max.clamp(1, 12) as usize;
        let filled = value.min(max).min(12) as usize;
        for i in 0..total {
            draw_rectangle(
                x + i as f32 * 8.0,
                cy - 11.0,
                6.0,
                11.0,
                if i < filled {
                    color
                } else {
                    Color::new(0.22, 0.21, 0.26, 1.0)
                },
            );
        }
        total as f32 * 8.0
    };

    x += text_at(
        &format!("PC {}/{}", hero.vitality.body, hero.vitality.max_body),
        x,
        17.0,
        Color::new(0.95, 0.45, 0.40, 1.0),
    ) + 5.0;
    x += draw_pips(
        x,
        hero.vitality.body,
        hero.vitality.max_body,
        Color::new(0.90, 0.25, 0.22, 1.0),
    ) + 12.0;

    x += text_at(
        &format!("PM {}/{}", hero.vitality.mind, hero.vitality.max_mind),
        x,
        17.0,
        Color::new(0.95, 0.85, 0.35, 1.0),
    ) + 5.0;
    x += draw_pips(
        x,
        hero.vitality.mind,
        hero.vitality.max_mind,
        Color::new(0.92, 0.80, 0.20, 1.0),
    ) + 14.0;

    // Movimiento: texto + pips.
    let total = game.turn.movement_total.max(1);
    let left = game.turn.movement_remaining.min(total);
    x += text_at(
        &format!("MOV {left}/{total}"),
        x,
        17.0,
        if alive { ICON } else { GRAY },
    ) + 6.0;
    for i in 0..total.min(12) {
        let filled = i < left;
        draw_rectangle(
            x + i as f32 * 9.0,
            cy - 12.0,
            7.0,
            12.0,
            if filled {
                Color::new(0.55, 0.75, 0.45, 1.0)
            } else {
                Color::new(0.22, 0.21, 0.26, 1.0)
            },
        );
    }
    x += total.min(12) as f32 * 9.0 + 18.0;

    // Ataque y Defensa con el número en color, y oro.
    x += text_at("Ataque", x, 17.0, name_color) + 5.0;
    x += text_at(
        &hero.attack_dice().to_string(),
        x,
        18.0,
        Color::new(0.95, 0.35, 0.30, 1.0),
    ) + 14.0;
    x += text_at("Defensa", x, 17.0, name_color) + 5.0;
    x += text_at(
        &hero.defense_dice().to_string(),
        x,
        18.0,
        Color::new(0.40, 0.75, 0.95, 1.0),
    ) + 14.0;
    x += text_at("Oro", x, 17.0, Color::new(0.95, 0.80, 0.35, 1.0)) + 5.0;
    x += text_at(
        &hero.gold.to_string(),
        x,
        18.0,
        Color::new(1.0, 0.85, 0.25, 1.0),
    ) + 12.0;

    if x < x1 - 120.0 {
        let pips = if game.turn.pending_move.is_some() {
            " · sin tirar movimiento (M)"
        } else {
            ""
        };
        if !pips.is_empty() {
            text_at(pips, x, 15.0, Color::new(0.95, 0.60, 0.25, 1.0));
        }
    }
    let _ = mx;
    let _ = ui;
}

const ICON: Color = Color::new(0.93, 0.86, 0.62, 1.0);
const ICON_OFF: Color = Color::new(0.45, 0.44, 0.48, 1.0);

/// Iconos vectoriales de la barra (sin depender de fuentes ni emojis).
fn icon(id: &str, cx: f32, cy: f32, s: f32, color: Color) {
    let h = s / 2.0;
    match id {
        // Dado con pips.
        "mover" => {
            draw_rectangle(cx - h, cy - h, s, s, color);
            draw_rectangle_lines(cx - h, cy - h, s, s, 2.0, Color::new(0.12, 0.10, 0.14, 1.0));
            for (dx, dy) in [(-0.24, -0.24), (0.24, 0.24), (0.0, 0.0)] {
                draw_circle(
                    cx + dx * s,
                    cy + dy * s,
                    s * 0.09,
                    Color::new(0.12, 0.10, 0.14, 1.0),
                );
            }
        }
        // Varita con chispa.
        "magia" => {
            draw_line(
                cx - h * 0.7,
                cy + h * 0.7,
                cx + h * 0.2,
                cy - h * 0.2,
                2.5,
                color,
            );
            draw_circle(cx + h * 0.42, cy - h * 0.42, s * 0.16, color);
            for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                draw_line(
                    cx + h * 0.42,
                    cy - h * 0.42,
                    cx + h * 0.42 + dx * h * 0.55,
                    cy - h * 0.42 + dy * h * 0.55,
                    1.5,
                    color,
                );
            }
        }
        // Pergamino con rollos.
        "pergam" => {
            draw_rectangle(cx - h * 0.6, cy - h * 0.8, s * 0.6, s * 0.8, color);
            draw_line(
                cx - h * 0.85,
                cy - h * 0.8,
                cx + h * 0.1,
                cy - h * 0.8,
                3.0,
                color,
            );
            draw_line(cx - h * 0.85, cy, cx + h * 0.1, cy, 3.0, color);
            for i in 0..3 {
                draw_line(
                    cx - h * 0.45,
                    cy - h * 0.58 + i as f32 * s * 0.18,
                    cx - h * 0.1,
                    cy - h * 0.58 + i as f32 * s * 0.18,
                    1.5,
                    Color::new(0.15, 0.13, 0.18, 1.0),
                );
            }
        }
        // Frasco de poción.
        "potion" => {
            // Corcho, cuello y cuerpo, todo dentro de [-0.7h, +0.7h].
            draw_rectangle(cx - h * 0.24, cy - h * 0.70, s * 0.48, s * 0.14, color);
            draw_rectangle(cx - h * 0.16, cy - h * 0.56, s * 0.32, s * 0.20, color);
            draw_triangle(
                vec2(cx - h * 0.50, cy + h * 0.68),
                vec2(cx + h * 0.50, cy + h * 0.68),
                vec2(cx, cy - h * 0.36),
                color,
            );
        }
        // Mochila / equipo (centrada en la caja del icono).
        "equipo" => {
            let (bw, bh) = (s * 0.62, s * 0.78);
            let (bx, by) = (cx - bw / 2.0, cy - bh / 2.0);
            draw_rectangle(bx, by, bw, bh, color);
            draw_rectangle_lines(bx, by, bw, bh, 1.5, Color::new(0.15, 0.13, 0.18, 1.0));
            // Solapa.
            draw_line(
                bx + bw * 0.15,
                by + bh * 0.35,
                bx + bw * 0.85,
                by + bh * 0.35,
                2.0,
                Color::new(0.15, 0.13, 0.18, 1.0),
            );
            // Asa superior.
            draw_line(cx - h * 0.22, by, cx - h * 0.22, by - h * 0.16, 2.0, color);
            draw_line(cx + h * 0.22, by, cx + h * 0.22, by - h * 0.16, 2.0, color);
            draw_line(
                cx - h * 0.22,
                by - h * 0.16,
                cx + h * 0.22,
                by - h * 0.16,
                2.0,
                color,
            );
        }
        // Lupa.
        "buscar" => {
            draw_circle_lines(cx - h * 0.15, cy - h * 0.15, s * 0.34, 2.5, color);
            draw_line(
                cx + h * 0.1,
                cy + h * 0.1,
                cx + h * 0.6,
                cy + h * 0.6,
                2.5,
                color,
            );
        }
        // Salida (chevrones).
        "fin" => {
            for i in 0..2 {
                let off = i as f32 * s * 0.26;
                draw_line(
                    cx - h * 0.3 + off,
                    cy - h * 0.55,
                    cx + h * 0.2 + off,
                    cy,
                    3.0,
                    color,
                );
                draw_line(
                    cx + h * 0.2 + off,
                    cy,
                    cx - h * 0.3 + off,
                    cy + h * 0.55,
                    3.0,
                    color,
                );
            }
        }
        "menu" => {
            // Casita: tejado y cuerpo.
            draw_triangle(
                vec2(cx - h * 0.7, cy - h * 0.05),
                vec2(cx + h * 0.7, cy - h * 0.05),
                vec2(cx, cy - h * 0.75),
                color,
            );
            draw_rectangle(cx - h * 0.5, cy - h * 0.05, s * 0.5, s * 0.6, color);
        }
        // Espada individual (respaldo vectorial si falta el PNG).
        "atacar" => {
            draw_line(
                cx - h * 0.65,
                cy - h * 0.65,
                cx + h * 0.55,
                cy + h * 0.55,
                2.4,
                color,
            );
            draw_line(
                cx + h * 0.15,
                cy + h * 0.15,
                cx + h * 0.65,
                cy - h * 0.15,
                2.2,
                color,
            );
        }
        "dec" => {
            draw_line(cx - h * 0.5, cy, cx + h * 0.5, cy, 3.0, color);
        }
        "inc" => {
            draw_line(cx - h * 0.5, cy, cx + h * 0.5, cy, 3.0, color);
            draw_line(cx, cy - h * 0.5, cx, cy + h * 0.5, 3.0, color);
        }
        _ => {}
    }
}

pub fn draw(game: &GameState, ui: &UiState, assets: &super::assets::Assets) {
    let (x0, x1) = bar_span(ui.debug_revealed);
    draw_rectangle(x0, 4.0, x1 - x0, 50.0, Color::new(0.13, 0.12, 0.17, 1.0));
    draw_rectangle_lines(
        x0,
        4.0,
        x1 - x0,
        50.0,
        1.0,
        Color::new(0.4, 0.38, 0.45, 1.0),
    );
    let (mx, my) = mouse_position();
    let btns = buttons(game, ui);
    let rects = layout(ui.debug_revealed);
    for (id, rect) in &rects {
        let Some(btn) = btns.iter().find(|b| b.id == *id) else {
            continue;
        };
        let active = *id == "atacar" && ui.mode == super::state::InputMode::Attack;
        let hover = rect.contains(vec2(mx, my)) && btn.enabled;
        let bg = if !btn.enabled {
            Color::new(0.18, 0.18, 0.22, 1.0)
        } else if active {
            Color::new(0.36, 0.28, 0.16, 1.0)
        } else if hover {
            Color::new(0.32, 0.30, 0.42, 1.0)
        } else {
            Color::new(0.22, 0.21, 0.28, 1.0)
        };
        draw_rectangle(rect.x, rect.y, rect.w, rect.h, bg);
        draw_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if active { 2.0 } else { 1.0 },
            if active {
                Color::new(0.95, 0.80, 0.35, 1.0)
            } else {
                Color::new(0.55, 0.52, 0.6, 1.0)
            },
        );
        let fg = if btn.enabled { WHITE } else { GRAY };
        let icon_color = if btn.enabled { ICON } else { ICON_OFF };
        let has_icon = matches!(
            *id,
            "mover"
                | "atacar"
                | "magia"
                | "pergam"
                | "potion"
                | "equipo"
                | "buscar"
                | "fin"
                | "dec"
                | "inc"
                | "menu"
        );
        if *id == "count" {
            let size = 22.0;
            let dims = measure_text(&btn.label, None, size as u16, 1.0);
            draw_text(
                &btn.label,
                rect.x + (rect.w - dims.width) / 2.0,
                rect.y + rect.h / 2.0 + dims.height / 2.0,
                size,
                fg,
            );
        } else if has_icon {
            let size = if btn.label.len() > 9 { 12.0 } else { 13.0 };
            let dims = measure_text(&btn.label, None, size as u16, 1.0);
            let icon_s = if rect.w < 50.0 { 14.0 } else { 21.0 };
            let show_label = *id != "dec" && *id != "inc";
            let total_w = if show_label {
                icon_s + 6.0 + dims.width
            } else {
                icon_s
            };
            let start = rect.x + (rect.w - total_w) / 2.0;
            let cy = rect.y + rect.h / 2.0;
            let drawn_png = *id == "atacar"
                && btn.enabled
                && crate::gfx::assets::draw_fit(
                    assets,
                    "images/Combat/espada.png",
                    start,
                    cy - icon_s / 2.0,
                    icon_s,
                    icon_s,
                );
            if !drawn_png {
                icon(id, start + icon_s / 2.0, cy, icon_s, icon_color);
            }
            if show_label {
                draw_text(
                    &btn.label,
                    start + icon_s + 6.0,
                    cy + dims.height / 2.0,
                    size,
                    fg,
                );
            }
        } else {
            let size = if btn.label.len() > 9 { 15.0 } else { 17.0 };
            let dims = measure_text(&btn.label, None, size as u16, 1.0);
            draw_text(
                &btn.label,
                rect.x + (rect.w - dims.width) / 2.0,
                rect.y + rect.h / 2.0 + dims.height / 2.0,
                size,
                fg,
            );
        }
    }
    // El botón "count" es solo indicador (no clicable): se pinta igual.
    let _ = ui;
}
