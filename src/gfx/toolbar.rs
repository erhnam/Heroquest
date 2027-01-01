use crate::Action;
use crate::game::{GameState, Phase};
use macroquad::prelude::*;

use super::state::{Modal, UiState};
use super::{menu, theme};

/// Altura de la barra de acciones.
pub const BAR_H: f32 = 58.0;
/// Altura de la barra de datos del héroe (debajo de la anterior).
pub const HERO_BAR_H: f32 = 40.0;
/// Reserva total superior para el tablero.
pub const TOP_H: f32 = BAR_H + HERO_BAR_H + 6.0;

const BAR_TOP: f32 = 4.0;
const BAR_INNER_H: f32 = 50.0;
const BTN_TOP: f32 = 9.0;
const BTN_H: f32 = 40.0;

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
        let dur = if ui.reduce_motion {
            0.0
        } else {
            ui.dice_roll_duration
        };
        ui.move_tray = Some(super::state::MoveTray {
            faces,
            rolling: true,
            land_at: get_time() + dur,
        });
        ui.modal = Modal::MoveChoice;
    } else {
        ui.status = "Ya tienes movimiento este turno.".to_string();
    }
}

fn open_spells(game: &GameState, ui: &mut UiState) {
    if game.phase != Phase::HeroTurn {
        return;
    }
    if let Some(reason) = game.cast_block_reason() {
        ui.status = reason;
        return;
    }
    if game.available_casts().is_empty() {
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
    let adjust_turn = hero_turn
        || (game.phase == Phase::HeroTurn
            && ui.modal == Modal::MoveChoice
            && ui.dice_queue.is_empty());
    let pending = game.turn.pending_move;
    let in_trapdoor = game.current_hero().is_some_and(|h| h.in_trapdoor);
    let can_act = game.turn.can_take_action();
    let can_search = game.turn.can_take_search_action();
    let has_targets = !game.valid_attack_targets().is_empty();
    let has_casts = game.cast_block_reason().is_none() && !game.available_casts().is_empty();
    let has_potion = game.current_hero().is_some_and(|h| !h.potions.is_empty());
    let can_disarm = game
        .current_hero()
        .is_some_and(|h| h.has_tools || h.identity.can_always_disarm);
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
            enabled: adjust_turn && pending.is_some_and(|n| n > 1),
        },
        Btn {
            id: "count",
            label: pending.map(|n| n.to_string()).unwrap_or_else(|| "-".into()),
            enabled: false,
        },
        Btn {
            id: "inc",
            label: "+".into(),
            enabled: adjust_turn && pending.is_some_and(|n| n < 8),
        },
        Btn {
            id: "atacar",
            label: "Atacar".into(),
            enabled: hero_turn && can_act && has_targets,
        },
        Btn {
            id: "magia",
            label: "Lanzar".into(),
            enabled: hero_turn && can_act && has_casts,
        },
        Btn {
            id: "potion",
            label: "Poción".into(),
            enabled: hero_turn && has_potion,
        },
        Btn {
            id: "equipo",
            label: "Equipo".into(),
            enabled: hero_turn,
        },
        Btn {
            id: "trampa",
            label: "Desactivar".into(),
            enabled: hero_turn && can_act && can_disarm,
        },
        Btn {
            id: "buscar",
            label: "Buscar".into(),
            enabled: hero_turn && can_search,
        },
        Btn {
            id: "fin",
            label: "Fin de turno".into(),
            enabled: hero_turn,
        },
        Btn {
            id: "menu",
            label: "Menú".into(),
            enabled: true,
        },
    ]
}

/// Motivo legible para el tooltip de un botón deshabilitado.
fn disabled_reason(game: &GameState, ui: &UiState, id: &str) -> String {
    let hero_turn =
        game.phase == Phase::HeroTurn && ui.modal == Modal::None && ui.dice_queue.is_empty();
    if !hero_turn
        && matches!(
            id,
            "atacar" | "magia" | "potion" | "equipo" | "trampa" | "buscar" | "fin" | "mover"
        )
    {
        return "Espera a que termine la animación o la tirada actual.".to_string();
    }
    match id {
        "mover" => {
            if game.current_hero().is_some_and(|h| h.in_trapdoor) {
                "Estás en una trampilla: usa una dirección para trepar.".to_string()
            } else {
                "Ya no te queda movimiento este turno.".to_string()
            }
        }
        "atacar" => {
            if !game.turn.can_take_action() {
                "Ya has gastado tu acción principal este turno.".to_string()
            } else {
                "No hay enemigos al alcance de este héroe.".to_string()
            }
        }
        "magia" => {
            if let Some(reason) = game.cast_block_reason() {
                reason
            } else if game.turn.actions_used() >= 2 {
                "Ya has realizado dos acciones este turno.".to_string()
            } else {
                "No te quedan hechizos ni pergaminos.".to_string()
            }
        }
        "potion" => "No llevas pociones.".to_string(),
        "trampa" => {
            if !game.turn.can_take_action() {
                "Ya has gastado tu acción principal este turno.".to_string()
            } else {
                "Necesitas herramientas de trampas para desactivar.".to_string()
            }
        }
        "buscar" => {
            if game.turn.search_taken {
                "Ya has buscado en este turno.".to_string()
            } else {
                "No te quedan acciones para buscar.".to_string()
            }
        }
        "dec" => "Mínimo 1 dado de movimiento.".to_string(),
        "inc" => "Máximo 8 dados de movimiento.".to_string(),
        _ => "No disponible ahora mismo.".to_string(),
    }
}

const GROUP_MOVE: &[&str] = &["mover", "dec", "count", "inc"];
const GROUP_ACTIONS: &[&str] = &["atacar", "magia", "potion", "equipo", "trampa", "buscar"];
const GROUP_SYSTEM: &[&str] = &["menu"];
const GROUPS: [&[&str]; 3] = [GROUP_MOVE, GROUP_ACTIONS, GROUP_SYSTEM];
const FIN_ID: &str = "fin";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BarMode {
    Full,
    Compact,
    Tight,
}

struct ToolbarLayout {
    rects: Vec<(&'static str, Rect)>,
    dividers: Vec<f32>,
    mode: BarMode,
    scale: f32,
}

fn find_btn<'a>(btns: &'a [Btn], id: &str) -> Option<&'a Btn> {
    btns.iter().find(|b| b.id == id)
}

fn measure_px(s: &str, px: f32) -> f32 {
    let size = px.round().max(1.0) as u16;
    measure_text(s, None, size, 1.0).width
}

fn scaled_px(base: f32, scale: f32) -> f32 {
    (base * scale).round().max(1.0)
}

fn full_icon_size(scale: f32) -> f32 {
    (20.0 * scale).clamp(16.0, 24.0).round()
}

fn compact_icon_size(scale: f32) -> f32 {
    (19.0 * scale).clamp(15.0, 23.0).round()
}

fn full_pad(scale: f32) -> f32 {
    (6.0 * scale).clamp(5.0, 10.0)
}

fn bar_gaps(mode: BarMode, scale: f32) -> (f32, f32, f32) {
    // (hueco dentro del bloque, hueco entre bloques, margen exterior)
    match mode {
        BarMode::Full => (
            (5.0 * scale).clamp(4.0, 8.0),
            (12.0 * scale).clamp(8.0, 16.0),
            (6.0 * scale).clamp(5.0, 10.0),
        ),
        BarMode::Compact => (
            (4.0 * scale).clamp(3.0, 6.0),
            (8.0 * scale).clamp(6.0, 12.0),
            (5.0 * scale).clamp(4.0, 8.0),
        ),
        BarMode::Tight => (2.0, 5.0, 4.0),
    }
}

fn button_width(
    id: &str,
    btn: Option<&Btn>,
    mode: BarMode,
    scale: f32,
    measure: &dyn Fn(&str, f32) -> f32,
) -> f32 {
    if mode == BarMode::Tight {
        return 0.0;
    }
    if mode == BarMode::Compact {
        if matches!(id, "dec" | "inc" | "count") {
            return (30.0 * scale).clamp(28.0, 42.0).round();
        }
        if id == FIN_ID {
            let label = btn.map(|b| b.label.as_str()).unwrap_or("Fin");
            let pad = (8.0 * scale).clamp(6.0, 12.0);
            let icon = compact_icon_size(scale);
            let gap = (5.0 * scale).clamp(4.0, 8.0);
            let px = scaled_px(13.0, scale);
            return (pad * 2.0 + icon + gap + measure(label, px))
                .max((54.0 * scale).clamp(48.0, 68.0))
                .round();
        }
        return (38.0 * scale).clamp(34.0, 46.0).round();
    }
    // Full: etiqueta + icono (salvo dec/inc y el contador).
    if matches!(id, "dec" | "inc") {
        return (28.0 * scale).clamp(26.0, 40.0).round();
    }
    if id == "count" {
        return (34.0 * scale).clamp(30.0, 44.0).round();
    }
    let label = btn.map(|b| b.label.as_str()).unwrap_or(id);
    let pad = full_pad(scale);
    let icon = full_icon_size(scale);
    let gap = (5.0 * scale).clamp(4.0, 8.0);
    let px = scaled_px(13.0, scale);
    // Margen extra para que `fit_text` no recorte la etiqueta por redondeos
    // de subpíxel entre medida y dibujo.
    let text_w = measure(label, px).min(190.0 * scale) + 4.0;
    (pad * 2.0 + icon + gap + text_w)
        .max((42.0 * scale).clamp(36.0, 56.0))
        .round()
}

fn required_width(
    btns: &[Btn],
    mode: BarMode,
    scale: f32,
    measure: &dyn Fn(&str, f32) -> f32,
) -> f32 {
    let (inside, group, _) = bar_gaps(mode, scale);
    let mut total = 0.0;
    for (gi, group_ids) in GROUPS.iter().enumerate() {
        if gi > 0 {
            total += group;
        }
        for (bi, id) in group_ids.iter().enumerate() {
            if bi > 0 {
                total += inside;
            }
            total += button_width(id, find_btn(btns, id), mode, scale, measure);
        }
    }
    total += group; // separación antes de Fin, anclado a la derecha
    total += button_width(FIN_ID, find_btn(btns, FIN_ID), mode, scale, measure);
    total
}

fn place_layout(
    x0: f32,
    x1: f32,
    scale: f32,
    btns: &[Btn],
    mode: BarMode,
    measure: &dyn Fn(&str, f32) -> f32,
) -> ToolbarLayout {
    let (inside, group, edge) = bar_gaps(mode, scale);
    let (tight_normal, tight_fin) = if mode == BarMode::Tight {
        // 13 botones normales + Fin algo más ancho, repartiendo el ancho útil.
        let total_gaps = 8.0 * inside + 3.0 * group;
        let usable = (x1 - x0 - 2.0 * edge - total_gaps).max(11.0 * 6.0);
        let normal = usable / (11.0 + 1.15);
        (normal, normal * 1.15)
    } else {
        (0.0, 0.0)
    };
    let width_for = |id: &str| -> f32 {
        if mode == BarMode::Tight {
            if id == FIN_ID {
                tight_fin
            } else {
                tight_normal
            }
        } else {
            button_width(id, find_btn(btns, id), mode, scale, measure)
        }
    };
    let mut rects = Vec::with_capacity(12);
    let mut dividers = Vec::with_capacity(3);
    let mut x = x0 + edge;
    for (gi, group_ids) in GROUPS.iter().enumerate() {
        if gi > 0 {
            dividers.push(x + group * 0.5);
            x += group;
        }
        for (bi, id) in group_ids.iter().enumerate() {
            if bi > 0 {
                x += inside;
            }
            let w = width_for(id);
            rects.push((*id, Rect::new(x, BTN_TOP, w, BTN_H)));
            x += w;
        }
    }
    let fin_w = width_for(FIN_ID);
    let fin_x = (x1 - edge - fin_w).max(x + group);
    rects.push((FIN_ID, Rect::new(fin_x, BTN_TOP, fin_w, BTN_H)));
    ToolbarLayout {
        rects,
        dividers,
        mode,
        scale,
    }
}

fn compute_layout_with(
    x0: f32,
    x1: f32,
    scale: f32,
    btns: &[Btn],
    measure: &dyn Fn(&str, f32) -> f32,
) -> ToolbarLayout {
    for mode in [BarMode::Full, BarMode::Compact] {
        let (_, _, edge) = bar_gaps(mode, scale);
        let available = (x1 - x0 - 2.0 * edge).max(1.0);
        if required_width(btns, mode, scale, measure) <= available {
            return place_layout(x0, x1, scale, btns, mode, measure);
        }
    }
    place_layout(x0, x1, scale, btns, BarMode::Tight, measure)
}

fn layout_for(btns: &[Btn], show_panel: bool) -> ToolbarLayout {
    let (x0, x1) = bar_span(show_panel);
    let scale = menu::font_scale().clamp(0.8, 1.6);
    compute_layout_with(x0, x1, scale, btns, &|s, px| measure_px(s, px))
}

/// Ajusta los dados de movimiento pendientes. Si la bandeja está abierta,
/// regenera las caras y reinicia la animación para que coincida con la barra.
fn adjust_move_dice(game: &GameState, ui: &mut UiState, delta: i8) {
    let current = game
        .turn
        .pending_move
        .or_else(|| ui.move_tray.as_ref().map(|t| t.faces.len() as u8))
        .unwrap_or(1)
        .clamp(1, 8);
    let next = (current as i16 + delta as i16).clamp(1, 8) as u8;
    if next == current {
        return;
    }
    ui.push(Action::AdjustMove {
        delta: next as i8 - current as i8,
    });
    if ui.modal == Modal::MoveChoice {
        let faces = (0..next)
            .map(|_| macroquad::rand::gen_range(1, 7) as u8)
            .collect();
        let dur = if ui.reduce_motion {
            0.0
        } else {
            ui.dice_roll_duration
        };
        ui.move_tray = Some(super::state::MoveTray {
            faces,
            rolling: true,
            land_at: get_time() + dur,
        });
    }
}

/// Clicks de la barra. Llamar desde `input::poll` antes que el tablero.
/// Devuelve como mucho una `Action` (Fin de turno); lo demás muta `ui`.
pub fn poll(game: &GameState, ui: &mut UiState) -> Option<Action> {
    if game.phase != Phase::HeroTurn
        || !matches!(ui.modal, Modal::None | Modal::MoveChoice)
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
    let btns = buttons(game, ui);
    let layout = layout_for(&btns, ui.debug_revealed);
    let hit = layout.rects.iter().find(|(_, r)| r.contains(vec2(mx, my)));
    let (id, _) = hit?;
    if ui.modal == Modal::MoveChoice {
        match *id {
            "dec" => adjust_move_dice(game, ui, -1),
            "inc" => adjust_move_dice(game, ui, 1),
            _ => {}
        }
        return None;
    }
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
            adjust_move_dice(game, ui, -1);
            None
        }
        "inc" => {
            adjust_move_dice(game, ui, 1);
            None
        }
        "atacar" => {
            ui.mode = super::state::InputMode::Attack;
            ui.modal = Modal::None;
            ui.status = "Atacar: haz clic en un enemigo o Hielo Mágico al alcance.".to_string();
            None
        }
        "magia" => {
            open_spells(game, ui);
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
            ui.modal = Modal::ConfirmExit {
                action: super::state::PendingExit::Menu,
            };
            ui.modal_guard_until = macroquad::time::get_time() + 0.20;
            None
        }
        _ => None,
    }
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    theme::mix(a, b, t)
}

fn darken(c: Color, f: f32) -> Color {
    Color::new(c.r * f, c.g * f, c.b * f, c.a)
}

fn fit_text(s: &str, max_w: f32, px: f32) -> String {
    let size = px.round().max(1.0) as u16;
    if measure_text(s, None, size, 1.0).width <= max_w + 0.75 {
        return s.to_string();
    }
    let mut out = String::new();
    for ch in s.chars() {
        let next = format!("{out}{ch}...");
        if measure_text(&next, None, size, 1.0).width > max_w {
            break;
        }
        out.push(ch);
    }
    out.push_str("...");
    out
}

fn draw_action_icon(
    assets: &super::assets::Assets,
    id: &str,
    cx: f32,
    cy: f32,
    size: f32,
    color: Color,
    enabled: bool,
) {
    if id == "atacar"
        && enabled
        && super::assets::draw_fit(
            assets,
            "images/Combat/espada.png",
            cx - size / 2.0,
            cy - size / 2.0,
            size,
            size,
        )
    {
        return;
    }
    icon(id, cx, cy, size, color);
}

#[allow(clippy::too_many_arguments)]
fn draw_button_content(
    assets: &super::assets::Assets,
    id: &str,
    label: &str,
    rect: Rect,
    mode: BarMode,
    scale: f32,
    text_color: Color,
    icon_color: Color,
    enabled: bool,
) {
    let cy = rect.y + rect.h * 0.5;
    if id == "count" {
        let px = scaled_px(18.0, scale);
        let fitted = fit_text(label, rect.w - 6.0, px);
        let d = measure_text(&fitted, None, px.round() as u16, 1.0);
        draw_text(
            &fitted,
            rect.x + (rect.w - d.width) / 2.0,
            cy + d.height * 0.5 - px * 0.16,
            px,
            text_color,
        );
        return;
    }

    let show_label = mode == BarMode::Full && !matches!(id, "dec" | "inc")
        || mode == BarMode::Compact && id == FIN_ID;
    if mode == BarMode::Full {
        let icon_s = full_icon_size(scale);
        let pad = full_pad(scale);
        let gap = (5.0 * scale).clamp(4.0, 8.0);
        let px = scaled_px(13.0, scale);
        if show_label {
            let max_label = (rect.w - pad * 2.0 - icon_s - gap).max(0.0);
            let fitted = fit_text(label, max_label, px);
            let d = measure_text(&fitted, None, px.round() as u16, 1.0);
            let total = icon_s + gap + d.width;
            let start = rect.x + (rect.w - total) / 2.0;
            draw_action_icon(
                assets,
                id,
                start + icon_s / 2.0,
                cy,
                icon_s,
                icon_color,
                enabled,
            );
            draw_text(
                &fitted,
                start + icon_s + gap,
                cy + d.height * 0.5 - px * 0.16,
                px,
                text_color,
            );
        } else {
            draw_action_icon(
                assets,
                id,
                rect.x + rect.w / 2.0,
                cy,
                icon_s,
                icon_color,
                enabled,
            );
        }
        return;
    }

    // Modos compactos: icono centrado (Fin conserva etiqueta en Compact).
    let icon_s = if mode == BarMode::Tight {
        (rect.w * 0.5).clamp(11.0, 20.0).round()
    } else {
        compact_icon_size(scale).min(rect.w - 8.0).max(10.0)
    };
    if show_label {
        let pad = (8.0 * scale).clamp(6.0, 12.0);
        let gap = (5.0 * scale).clamp(4.0, 8.0);
        let px = scaled_px(13.0, scale);
        let fitted = fit_text(label, (rect.w - pad * 2.0 - icon_s - gap).max(0.0), px);
        let d = measure_text(&fitted, None, px.round() as u16, 1.0);
        let total = icon_s + gap + d.width;
        let start = rect.x + (rect.w - total) / 2.0;
        draw_action_icon(
            assets,
            id,
            start + icon_s / 2.0,
            cy,
            icon_s,
            icon_color,
            enabled,
        );
        draw_text(
            &fitted,
            start + icon_s + gap,
            cy + d.height * 0.5 - px * 0.16,
            px,
            text_color,
        );
    } else {
        draw_action_icon(
            assets,
            id,
            rect.x + rect.w / 2.0,
            cy,
            icon_s,
            icon_color,
            enabled,
        );
    }
}

fn tooltip_label(id: &str, label: &str) -> String {
    match id {
        "dec" => "Menos movimiento".to_string(),
        "inc" => "Más movimiento".to_string(),
        "atacar" => "Atacar (A)".to_string(),
        "magia" => "Lanzar hechizos o pergaminos (C)".to_string(),
        "potion" => "Pociones (V)".to_string(),
        "equipo" => "Personaje y equipo (E)".to_string(),
        "trampa" => "Desactivar trampa (D)".to_string(),
        "buscar" => "Buscar (S)".to_string(),
        "fin" => "Fin de turno (Espacio/Enter)".to_string(),
        "menu" => "Menú (F10)".to_string(),
        _ => label.to_string(),
    }
}

fn draw_tooltip(rect: Rect, label: &str, scale: f32, pal: &theme::Palette) {
    let px = scaled_px(12.0, scale);
    let max_w = (screen_width() - 16.0).max(80.0);
    let text = fit_text(label, max_w - 20.0, px);
    let d = measure_text(&text, None, px.round() as u16, 1.0);
    let w = (d.width + 20.0).min(max_w);
    let h = (d.height + 12.0).max(26.0);
    let x = (rect.x + rect.w * 0.5 - w * 0.5).clamp(8.0, (screen_width() - w - 8.0).max(8.0));
    let y = TOP_H + 42.0;
    let tooltip = Rect::new(x, y, w, h);
    super::ui::beveled_panel(tooltip, pal.panel_hi, pal.gold, false);
    draw_text(
        &text,
        x + (w - d.width) / 2.0,
        y + h * 0.5 + d.height * 0.5 - px * 0.16,
        px,
        pal.text,
    );
}

pub fn draw(game: &GameState, ui: &UiState, assets: &super::assets::Assets) {
    let (x0, x1) = bar_span(ui.debug_revealed);
    let pal = theme::palette(ui.high_contrast, ui.colorblind);
    let bar = Rect::new(x0, BAR_TOP, x1 - x0, BAR_INNER_H);
    super::ui::beveled_panel(bar, pal.panel, pal.bronze, false);

    let btns = buttons(game, ui);
    let layout = layout_for(&btns, ui.debug_revealed);
    for dx in &layout.dividers {
        draw_rectangle(
            *dx - 0.5,
            BAR_TOP + 11.0,
            1.0,
            BAR_INNER_H - 22.0,
            theme::with_alpha(pal.bronze, 0.65),
        );
    }

    let (mx, my) = mouse_position();
    let mouse = vec2(mx, my);
    for (id, rect) in &layout.rects {
        let id = *id;
        let Some(btn) = find_btn(&btns, id) else {
            continue;
        };
        let active = id == "atacar" && ui.mode == super::state::InputMode::Attack;
        let hovered = rect.contains(mouse) && btn.enabled;
        let is_count = id == "count";
        let primary = id == FIN_ID;
        let (fill, border, text_color, icon_color) = if is_count {
            (
                mix(pal.void, pal.panel, 0.55),
                darken(pal.bronze, 0.85),
                pal.gold_hi,
                pal.gold,
            )
        } else if primary {
            if !btn.enabled {
                (
                    darken(pal.bronze, 0.55),
                    darken(pal.bronze, 0.45),
                    darken(pal.text_muted, 0.85),
                    darken(pal.text_muted, 0.8),
                )
            } else {
                let fill = if hovered { pal.gold_hi } else { pal.gold };
                (fill, pal.bronze, pal.ink, pal.ink)
            }
        } else if !btn.enabled {
            (
                mix(pal.void, pal.panel, 0.55),
                darken(pal.bronze, 0.55),
                darken(pal.text_muted, 0.78),
                darken(pal.text_muted, 0.72),
            )
        } else if id == "menu" {
            let (fill, border, text, icon_col) = if hovered {
                (pal.panel_hi, pal.gold_hi, pal.text, pal.gold_hi)
            } else {
                (
                    mix(pal.void, pal.panel, 0.65),
                    mix(pal.bronze, pal.void, 0.25),
                    pal.text_muted,
                    pal.bronze,
                )
            };
            (fill, border, text, icon_col)
        } else if active {
            (
                mix(pal.bronze, pal.panel, 0.28),
                pal.gold,
                pal.gold_hi,
                pal.gold_hi,
            )
        } else if hovered {
            (
                mix(pal.panel_hi, pal.gold, 0.08),
                pal.gold_hi,
                pal.text,
                pal.gold_hi,
            )
        } else {
            (
                mix(pal.panel, pal.panel_hi, 0.72),
                pal.bronze,
                pal.text,
                pal.gold,
            )
        };

        let offset = if hovered && btn.enabled && !is_count {
            -1.0
        } else {
            0.0
        };
        let r = Rect::new(rect.x, rect.y + offset, rect.w, rect.h);
        super::ui::beveled_panel(r, fill, border, active || (primary && btn.enabled));
        draw_button_content(
            assets,
            id,
            &btn.label,
            r,
            layout.mode,
            layout.scale,
            text_color,
            icon_color,
            btn.enabled,
        );
    }

    if ui.modal == Modal::None
        && let Some((id, rect)) = layout
            .rects
            .iter()
            .find(|(id, r)| *id != "count" && r.contains(mouse))
        && let Some(btn) = find_btn(&btns, id)
    {
        if !btn.enabled {
            draw_tooltip(*rect, &disabled_reason(game, ui, id), layout.scale, &pal);
        } else if layout.mode != BarMode::Full {
            draw_tooltip(*rect, &tooltip_label(id, &btn.label), layout.scale, &pal);
        }
    }
}

/// Iconos vectoriales de la barra (sin depender de fuentes ni emojis).
fn icon(id: &str, cx: f32, cy: f32, s: f32, color: Color) {
    let h = s / 2.0;
    let pal = theme::active();
    let inkish = theme::mix(pal.void, pal.panel, 0.45);
    match id {
        // Dado con pips.
        "mover" => {
            draw_rectangle(cx - h, cy - h, s, s, color);
            draw_rectangle_lines(cx - h, cy - h, s, s, 2.0, inkish);
            for (dx, dy) in [(-0.24, -0.24), (0.24, 0.24), (0.0, 0.0)] {
                draw_circle(cx + dx * s, cy + dy * s, s * 0.09, inkish);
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
                    inkish,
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
            draw_rectangle_lines(bx, by, bw, bh, 1.5, inkish);
            // Solapa.
            draw_line(
                bx + bw * 0.15,
                by + bh * 0.35,
                bx + bw * 0.85,
                by + bh * 0.35,
                2.0,
                inkish,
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
        // Estandarte de misiones.
        "misiones" => {
            draw_line(
                cx - h * 0.45,
                cy - h * 0.75,
                cx - h * 0.45,
                cy + h * 0.8,
                2.4,
                color,
            );
            draw_triangle(
                vec2(cx - h * 0.45, cy - h * 0.72),
                vec2(cx + h * 0.62, cy - h * 0.43),
                vec2(cx - h * 0.45, cy - h * 0.10),
                color,
            );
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
        // Escudo (defensa).
        "defensa" => {
            let hw = h * 0.62;
            draw_rectangle(cx - hw, cy - h * 0.75, hw * 2.0, h * 0.85, color);
            draw_triangle(
                vec2(cx - hw, cy + h * 0.10),
                vec2(cx + hw, cy + h * 0.10),
                vec2(cx, cy + h * 0.88),
                color,
            );
            let dark = theme::with_alpha(pal.void, 0.35);
            draw_line(cx, cy - h * 0.55, cx, cy + h * 0.55, 1.5, dark);
            draw_line(
                cx - h * 0.38,
                cy - h * 0.15,
                cx + h * 0.38,
                cy - h * 0.15,
                1.5,
                dark,
            );
        }
        // Calavera (golpe).
        "golpe" => {
            draw_circle(cx, cy - h * 0.08, s * 0.33, color);
            draw_rectangle(cx - s * 0.17, cy + h * 0.15, s * 0.34, s * 0.26, color);
            let dark = theme::with_alpha(pal.void, 0.85);
            draw_circle(cx - s * 0.13, cy - h * 0.10, s * 0.075, dark);
            draw_circle(cx + s * 0.13, cy - h * 0.10, s * 0.075, dark);
            draw_line(
                cx - s * 0.08,
                cy + h * 0.38,
                cx - s * 0.08,
                cy + h * 0.22,
                1.2,
                dark,
            );
            draw_line(
                cx + s * 0.08,
                cy + h * 0.38,
                cx + s * 0.08,
                cy + h * 0.22,
                1.2,
                dark,
            );
        }
        // Moneda de oro.
        "oro" => {
            draw_circle(cx, cy, s * 0.38, color);
            let rim = theme::with_alpha(theme::mix(pal.gold, pal.wood_dark, 0.45), 0.85);
            draw_circle_lines(cx, cy, s * 0.38, 1.5, rim);
            draw_circle_lines(
                cx,
                cy,
                s * 0.25,
                1.2,
                theme::with_alpha(theme::mix(pal.gold, pal.wood_dark, 0.45), 0.65),
            );
            draw_line(cx - s * 0.08, cy, cx + s * 0.08, cy, 2.0, rim);
        }
        // Pinchos de trampa.
        "trampa" => {
            let base_y = cy + h * 0.6;
            draw_line(cx - h * 0.75, base_y, cx + h * 0.75, base_y, 2.5, color);
            for i in 0..3 {
                let px = cx + (i as f32 - 1.0) * s * 0.36;
                draw_triangle(
                    vec2(px - s * 0.14, base_y),
                    vec2(px + s * 0.14, base_y),
                    vec2(px, base_y - s * 0.72),
                    color,
                );
            }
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HeroMode {
    Full,
    Compact,
    Numeric,
}

struct HeroInfo {
    name: String,
    body: u8,
    max_body: u8,
    mind: u8,
    max_mind: u8,
    move_left: u8,
    move_total: u8,
    attack: u8,
    defense: u8,
    blow: u8,
    gold: u32,
    actions_left: u8,
    actions_total: u8,
}

struct HeroStyle {
    label_px: f32,
    name_px: f32,
    icon_s: f32,
    pad: f32,
    gap: f32,
    item_gap: f32,
    pip_w: f32,
    pip_gap: f32,
    pip_h: f32,
    portrait: f32,
    max_name_w: f32,
}

fn hero_style(mode: HeroMode, scale: f32) -> HeroStyle {
    let (
        name_base,
        label_base,
        icon_base,
        pad_base,
        gap_base,
        item_base,
        pip_w,
        pip_gap,
        pip_h,
        max_name,
    ) = match mode {
        HeroMode::Full => (15.0, 12.0, 14.0, 6.0, 4.0, 7.0, 5.0, 2.0, 11.0, 170.0),
        HeroMode::Compact => (14.0, 11.0, 13.0, 5.0, 3.0, 5.0, 4.0, 1.0, 10.0, 120.0),
        HeroMode::Numeric => (13.0, 11.0, 12.0, 4.0, 2.0, 4.0, 0.0, 0.0, 0.0, 100.0),
    };
    HeroStyle {
        label_px: scaled_px(label_base, scale),
        name_px: scaled_px(name_base, scale),
        icon_s: (icon_base * scale).clamp(10.0, 20.0).round(),
        pad: (pad_base * scale).clamp(3.0, 9.0),
        gap: (gap_base * scale).clamp(2.0, 7.0),
        item_gap: (item_base * scale).clamp(3.0, 12.0),
        pip_w: if pip_w > 0.0 {
            (pip_w * scale).clamp(3.0, 7.0).round()
        } else {
            0.0
        },
        pip_gap: if pip_gap > 0.0 {
            (pip_gap * scale).clamp(1.0, 3.0).round()
        } else {
            0.0
        },
        pip_h: if pip_h > 0.0 {
            (pip_h * scale).clamp(7.0, 14.0).round()
        } else {
            0.0
        },
        portrait: 30.0,
        max_name_w: max_name * scale,
    }
}

struct HeroLabels {
    labels: [String; 8],
    icons: [bool; 8],
    pips: [usize; 8],
    filled: [usize; 8],
}

fn hero_labels(mode: HeroMode, info: &HeroInfo) -> HeroLabels {
    let (atk, def, gol) = if mode == HeroMode::Full {
        ("Ataque", "Defensa", "Golpe")
    } else {
        ("ATQ", "DEF", "GOL")
    };
    let body_total = info.max_body.clamp(1, 12) as usize;
    let mind_total = info.max_mind.clamp(1, 12) as usize;
    let move_total = info.move_total.clamp(1, 12) as usize;
    let show_pips = mode != HeroMode::Numeric;
    let pips = if show_pips {
        [body_total, mind_total, move_total, 0, 0, 0, 0, 0]
    } else {
        [0; 8]
    };
    let filled = [
        info.body.min(info.max_body).min(12) as usize,
        info.mind.min(info.max_mind).min(12) as usize,
        info.move_left.min(12) as usize,
        0,
        0,
        0,
        0,
        0,
    ];
    HeroLabels {
        labels: [
            format!("PC {}/{}", info.body, info.max_body),
            format!("PM {}/{}", info.mind, info.max_mind),
            format!("MOV {}/{}", info.move_left, info.move_total.max(1)),
            format!("{atk} {}", info.attack),
            format!("{def} {}", info.defense),
            format!("{gol} {}", info.blow),
            format!("Oro {}", info.gold),
            format!("Acciones {}/{}", info.actions_left, info.actions_total),
        ],
        icons: [false, false, false, true, true, true, true, false],
        pips,
        filled,
    }
}

fn hero_plaque_width(
    label: &str,
    icon: bool,
    pips: usize,
    st: &HeroStyle,
    measure: &dyn Fn(&str, f32) -> f32,
) -> f32 {
    let mut w = measure(label, st.label_px) + st.pad * 2.0;
    if icon {
        w += st.icon_s + st.gap;
    }
    if pips > 0 {
        w += st.gap + pips as f32 * st.pip_w + (pips - 1) as f32 * st.pip_gap;
    }
    w
}

fn hero_required_width(
    info: &HeroInfo,
    content: &HeroLabels,
    st: &HeroStyle,
    measure: &dyn Fn(&str, f32) -> f32,
) -> f32 {
    let portrait = st.portrait;
    let name_w = measure(&info.name, st.name_px).min(st.max_name_w);
    let mut total = portrait + st.item_gap + name_w;
    for i in 0..8 {
        total += st.item_gap;
        total += hero_plaque_width(
            &content.labels[i],
            content.icons[i],
            content.pips[i],
            st,
            measure,
        );
    }
    total
}

#[allow(clippy::too_many_arguments)]
fn draw_hero_plaque(
    rect: Rect,
    label: &str,
    icon_id: Option<&str>,
    pips: usize,
    filled: usize,
    accent: Color,
    pal: &theme::Palette,
    st: &HeroStyle,
) {
    let fill = mix(pal.panel_hi, accent, 0.10);
    let border = mix(pal.bronze, accent, 0.25);
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);
    draw_rectangle(rect.x, rect.y, 2.0, rect.h, accent);
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1.0, border);
    draw_rectangle(
        rect.x + 3.0,
        rect.y + 1.0,
        (rect.w - 4.0).max(0.0),
        1.0,
        theme::with_alpha(pal.gold_hi, 0.22),
    );
    let cy = rect.y + rect.h * 0.5;
    let mut x = rect.x + st.pad;
    if let Some(id) = icon_id {
        let icon_size = st.icon_s.min(rect.h - 4.0);
        icon(id, x + icon_size / 2.0, cy, icon_size, accent);
        x += icon_size + st.gap;
    }
    let d = measure_text(label, None, st.label_px.round() as u16, 1.0);
    draw_text(
        label,
        x,
        cy + d.height * 0.5 - st.label_px * 0.16,
        st.label_px,
        pal.text,
    );
    if pips > 0 {
        x += d.width + st.gap;
        let pip_y = cy - st.pip_h * 0.5;
        let empty = mix(pal.void, pal.panel, 0.55);
        for i in 0..pips {
            let px = x + i as f32 * (st.pip_w + st.pip_gap);
            let color = if i < filled { accent } else { empty };
            draw_rectangle(px, pip_y, st.pip_w, st.pip_h, color);
            draw_rectangle_lines(
                px,
                pip_y,
                st.pip_w,
                st.pip_h,
                1.0,
                theme::with_alpha(pal.bronze, 0.55),
            );
        }
    }
}

/// Barra inferior con los datos del héroe activo (cambia con el turno).
pub fn draw_hero_bar(game: &GameState, ui: &UiState, assets: &super::assets::Assets) {
    let (x0, x1) = bar_span(ui.debug_revealed);
    let y = BAR_H + 2.0;
    let h = HERO_BAR_H - 2.0;
    let pal = theme::palette(ui.high_contrast, ui.colorblind);
    let bar = Rect::new(x0, y, x1 - x0, h);
    super::ui::beveled_panel(bar, pal.panel, pal.bronze, false);
    let cy = y + h * 0.5;
    let left = x0 + 10.0;
    let right_full = x1 - 10.0;
    let zargon = game.has_pending_enemy_phase()
        || game.phase == Phase::EnemyTurn
        || ui.enemy_anim.is_some()
        || !ui.enemy_queue.is_empty();

    let Some(hero) = game.current_hero() else {
        let avail = (right_full - left).max(1.0);
        let (label, color) = if zargon {
            (
                "Turno de Zargon: los monstruos se mueven y atacan…",
                pal.arcane,
            )
        } else {
            ("Sin héroe activo", pal.text_muted)
        };
        let px = scaled_px(15.0, menu::font_scale().clamp(0.8, 1.6));
        let fitted = fit_text(label, avail - 4.0, px);
        let d = measure_text(&fitted, None, px.round() as u16, 1.0);
        draw_text(
            &fitted,
            left + 4.0,
            cy + d.height * 0.5 - px * 0.16,
            px,
            color,
        );
        return;
    };
    // Reserva una placa clara de fase de Zargon cuando está activa, sin
    // solaparse con las estadísticas del héroe.
    let badge_w = if zargon {
        176.0_f32.min(((right_full - left) * 0.34).max(0.0))
    } else {
        0.0
    };
    let right = right_full - if zargon { badge_w + 8.0 } else { 0.0 };
    let avail = (right - left).max(1.0);

    let total = game.turn.movement_total.max(1);
    let left_move = game.turn.movement_remaining.min(total);
    let info = HeroInfo {
        name: hero.name().to_string(),
        body: hero.vitality.body,
        max_body: hero.vitality.max_body,
        mind: hero.vitality.mind,
        max_mind: hero.vitality.max_mind,
        move_left: left_move,
        move_total: total,
        attack: hero.attack_dice(),
        defense: hero.defense_dice(),
        blow: hero
            .weapon
            .as_ref()
            .map(|w| w.attack_dice)
            .unwrap_or(hero.combat.attack),
        gold: hero.gold,
        actions_left: 2u8.saturating_sub(game.turn.actions_used()),
        actions_total: 2,
    };

    let base_scale = menu::font_scale().clamp(0.8, 1.6);
    let measure = |s: &str, px: f32| measure_px(s, px);
    let mut chosen: Option<(HeroMode, HeroStyle, HeroLabels)> = None;
    for mode in [HeroMode::Full, HeroMode::Compact, HeroMode::Numeric] {
        let st = hero_style(mode, base_scale);
        let content = hero_labels(mode, &info);
        if hero_required_width(&info, &content, &st, &measure) <= avail {
            chosen = Some((mode, st, content));
            break;
        }
    }
    let (st, content) = match chosen {
        Some((_, st, content)) => (st, content),
        None => {
            // Caso extremo (panel de depuración + texto grande): se reduce la
            // escala lo justo para que la barra siga siendo legible sin desbordar.
            let mut scale = base_scale;
            let mut st = hero_style(HeroMode::Numeric, scale);
            let content = hero_labels(HeroMode::Numeric, &info);
            let required = hero_required_width(&info, &content, &st, &measure);
            if required > avail && required > 0.0 {
                scale = (base_scale * (avail / required) * 0.98).clamp(0.5, base_scale);
                st = hero_style(HeroMode::Numeric, scale);
            }
            (st, content)
        }
    };

    let alive = game.phase == Phase::HeroTurn;
    let name_color = if alive { pal.text } else { pal.text_muted };
    let mut x = left;

    // Retrato con marco en relieve.
    let portrait = Rect::new(x, cy - st.portrait * 0.5, st.portrait, st.portrait);
    super::ui::beveled_panel(portrait, pal.void, pal.bronze, false);
    let icon_rect = Rect::new(
        portrait.x + 3.0,
        portrait.y + 3.0,
        portrait.w - 6.0,
        portrait.h - 6.0,
    );
    let drawn_portrait = super::assets::hero_icon(&hero.identity.class).is_some_and(|path| {
        super::assets::draw_fit(
            assets,
            path,
            icon_rect.x,
            icon_rect.y,
            icon_rect.w,
            icon_rect.h,
        )
    });
    if !drawn_portrait {
        let initial: String = hero
            .name()
            .chars()
            .next()
            .map(|c| c.to_uppercase().collect())
            .unwrap_or_default();
        let px = scaled_px(14.0, base_scale);
        let d = measure_text(&initial, None, px.round() as u16, 1.0);
        draw_text(
            &initial,
            portrait.x + (portrait.w - d.width) / 2.0,
            portrait.y + portrait.h * 0.5 + d.height * 0.5 - px * 0.16,
            px,
            pal.gold_hi,
        );
    }
    x += st.portrait + st.item_gap;

    // Nombre.
    let name = fit_text(&info.name, st.max_name_w, st.name_px);
    let nd = measure_text(&name, None, st.name_px.round() as u16, 1.0);
    draw_text(
        &name,
        x,
        cy + nd.height * 0.5 - st.name_px * 0.16,
        st.name_px,
        name_color,
    );
    x += nd.width + st.item_gap;

    // Placas de estadísticas.
    let accents = [
        pal.danger,
        pal.amber,
        pal.movement,
        pal.danger,
        pal.arcane,
        pal.amber,
        pal.gold,
        pal.movement,
    ];
    let icon_ids = [
        None,
        None,
        None,
        Some("atacar"),
        Some("defensa"),
        Some("golpe"),
        Some("oro"),
        None,
    ];
    let plate_h = (st.label_px + st.pad * 2.0)
        .min(h - 4.0)
        .max(st.label_px + 2.0);
    for i in 0..8 {
        let w = hero_plaque_width(
            &content.labels[i],
            content.icons[i],
            content.pips[i],
            &st,
            &measure,
        );
        let plate = Rect::new(x, cy - plate_h * 0.5, w, plate_h);
        let icon_id = if content.icons[i] { icon_ids[i] } else { None };
        draw_hero_plaque(
            plate,
            &content.labels[i],
            icon_id,
            content.pips[i],
            content.filled[i],
            accents[i],
            &pal,
            &st,
        );
        x += w + st.item_gap;
    }

    // Aviso de movimiento pendiente si aún queda hueco.
    if game.turn.pending_move.is_some() {
        let note = " · sin tirar movimiento (M)";
        let px = scaled_px(13.0, base_scale);
        let remaining = right - x;
        if remaining > 70.0 {
            let fitted = fit_text(note, remaining, px);
            let d = measure_text(&fitted, None, px.round() as u16, 1.0);
            draw_text(&fitted, x, cy + d.height * 0.5 - px * 0.16, px, pal.amber);
        }
    }

    // Placa de fase «TURNO DE ZARGON» con el monstruo activo (si se conoce).
    if zargon && badge_w > 40.0 {
        let badge = Rect::new(right_full - badge_w, y + 4.0, badge_w, h - 8.0);
        super::ui::beveled_panel(badge, pal.panel_hi, pal.amber, true);
        draw_rectangle(badge.x + 2.0, badge.y + 2.0, 3.0, badge.h - 4.0, pal.amber);
        let pulse = if ui.reduce_motion {
            0.0
        } else {
            (get_time() as f32 * 3.5).sin() * 0.5 + 0.5
        };
        let dot_x = badge.x + 14.0;
        let dot_y = badge.y + badge.h * 0.5;
        draw_circle(
            dot_x,
            dot_y,
            (badge.h * 0.16).clamp(2.5, 4.5),
            theme::with_alpha(pal.amber, 0.55 + 0.45 * pulse),
        );
        let px = scaled_px(12.0, menu::font_scale().clamp(0.8, 1.6));
        let active_name = ui
            .enemy_anim
            .map(|a| a.id)
            .or_else(|| ui.enemy_queue.front().map(|s| s.id))
            .and_then(|id| game.board.entity(id))
            .map(|e| e.name().to_string());
        let tx = dot_x + 10.0;
        let max_w = (badge.x + badge.w - tx - 4.0).max(10.0);
        if let Some(name) = active_name {
            let title = fit_text("TURNO DE ZARGON", max_w, px);
            draw_text(&title, tx, badge.y + badge.h * 0.42, px, pal.gold_hi);
            let small = scaled_px(10.0, menu::font_scale().clamp(0.8, 1.6));
            let sub = fit_text(&name, max_w, small);
            draw_text(&sub, tx, badge.y + badge.h * 0.78, small, pal.text);
        } else {
            let title = fit_text("TURNO DE ZARGON", max_w, px);
            let d = measure_text(&title, None, px.round() as u16, 1.0);
            draw_text(
                &title,
                tx,
                badge.y + badge.h * 0.5 + d.height * 0.5 - px * 0.16,
                px,
                pal.gold_hi,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_btns() -> Vec<Btn> {
        [
            ("mover", "Mover 8/8 · M tirar"),
            ("dec", "-"),
            ("count", "4"),
            ("inc", "+"),
            ("atacar", "Atacar"),
            ("magia", "Lanzar"),
            ("potion", "Poción"),
            ("equipo", "Equipo"),
            ("trampa", "Desactivar"),
            ("buscar", "Buscar"),
            ("fin", "Fin"),
            ("menu", "Menú"),
        ]
        .into_iter()
        .map(|(id, label)| Btn {
            id,
            label: label.to_string(),
            enabled: true,
        })
        .collect()
    }

    fn assert_layout_ok(layout: &ToolbarLayout, x0: f32, x1: f32, context: &str) {
        assert_eq!(layout.rects.len(), 12, "{context}: faltan acciones");
        let mut seen: Vec<&str> = layout.rects.iter().map(|(id, _)| *id).collect();
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen.len(), 12, "{context}: acciones duplicadas");
        for (id, rect) in &layout.rects {
            assert!(
                rect.x >= x0 - 0.01 && rect.x + rect.w <= x1 + 0.01,
                "{context}: {id} se sale del ancho ({:?})",
                rect
            );
            assert!(
                rect.w >= 8.0 && rect.y >= BAR_TOP && rect.y + rect.h <= BAR_TOP + BAR_INNER_H,
                "{context}: {id} tiene geometría inválida ({:?})",
                rect
            );
        }
        let mut sorted: Vec<(&str, Rect)> = layout.rects.clone();
        sorted.sort_by(|a, b| a.1.x.total_cmp(&b.1.x));
        for pair in sorted.windows(2) {
            assert!(
                pair[0].1.x + pair[0].1.w <= pair[1].1.x + 0.01,
                "{context}: {} y {} se solapan",
                pair[0].0,
                pair[1].0
            );
        }
        let (max_id, max_rect) = sorted.last().map(|(id, r)| (*id, *r)).expect("hay botones");
        assert_eq!(max_id, FIN_ID, "{context}: Fin debe quedar a la derecha");
        let right_gap = x1 - (max_rect.x + max_rect.w);
        assert!(
            (0.0..=12.0).contains(&right_gap),
            "{context}: Fin debe estar anclado al borde derecho (hueco {right_gap})"
        );
    }

    #[test]
    fn toolbar_keeps_all_actions_clickable_across_widths_and_scales() {
        let btns = test_btns();
        let measure = |s: &str, px: f32| s.chars().count() as f32 * px * 0.55;
        for (w, debug) in [
            (1024.0_f32, false),
            (1024.0_f32, true),
            (800.0_f32, false),
            (800.0_f32, true),
        ] {
            let reserved = if debug { 350.0 } else { 14.0 };
            let x0 = 10.0;
            let x1 = (w - reserved).max(200.0);
            for scale in [0.8, 1.0, 1.3, 1.6] {
                let layout = compute_layout_with(x0, x1, scale, &btns, &measure);
                assert_layout_ok(
                    &layout,
                    x0,
                    x1,
                    &format!("{w}px debug={debug} escala={scale}"),
                );
                let again = compute_layout_with(x0, x1, scale, &btns, &measure);
                assert_eq!(layout.mode, again.mode);
                assert_eq!(layout.rects.len(), again.rects.len());
                for ((id, a), (id2, b)) in layout.rects.iter().zip(again.rects.iter()) {
                    assert_eq!(id, id2);
                    assert_eq!(a, b, "los hitboxes deben coincidir entre draw y poll");
                }
            }
        }
    }

    #[test]
    fn full_toolbar_labels_fit_without_ellipsis() {
        let btns = test_btns();
        let measure = |s: &str, px: f32| s.chars().count() as f32 * px * 0.55;
        let layout = compute_layout_with(10.0, 1250.0, 1.0, &btns, &measure);
        assert_eq!(layout.mode, BarMode::Full);
        for (id, rect) in &layout.rects {
            if matches!(*id, "dec" | "inc" | "count") {
                continue;
            }
            let btn = btns.iter().find(|b| b.id == *id).unwrap();
            let pad = full_pad(layout.scale);
            let icon = full_icon_size(layout.scale);
            let gap = (5.0 * layout.scale).clamp(4.0, 8.0);
            let px = scaled_px(13.0, layout.scale);
            let max_label = (rect.w - pad * 2.0 - icon - gap).max(0.0);
            assert!(
                measure(&btn.label, px) <= max_label + 0.75,
                "{id}: '{}' no cabe sin recortar",
                btn.label
            );
        }
    }

    #[test]
    fn narrow_toolbar_switches_to_compact_modes() {
        let btns = test_btns();
        let measure = |s: &str, px: f32| s.chars().count() as f32 * px * 0.55;
        let full = compute_layout_with(10.0, 1250.0, 1.0, &btns, &measure);
        assert_eq!(full.mode, BarMode::Full);
        let compact = compute_layout_with(10.0, 786.0, 1.0, &btns, &measure);
        assert!(matches!(compact.mode, BarMode::Compact | BarMode::Tight));
        let tight = compute_layout_with(10.0, 450.0, 1.0, &btns, &measure);
        assert_eq!(tight.mode, BarMode::Tight);
    }
}
