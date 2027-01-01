//! Efectos visuales tipados derivados de eventos ya resueltos por el motor.
//! No tocan reglas ni RNG: son puramente presentacionales y con cola acotada.
//! Con `reduce_motion` se omiten partículas, sacudida y desplazamientos; solo
//! quedan texto flotante y tintes de color.

use macroquad::prelude::*;

use super::map::BoardLayout;
use super::state::{UiState, anim_progress};
use super::theme;
use crate::entity::EntityId;

/// Máximo de efectos simultáneos (se descartan los más antiguos).
pub const MAX_FX: usize = 40;

#[derive(Clone)]
pub enum FxKind {
    /// Texto flotante con contorno («-2 PC», «¡Aturdido!»...).
    FloatText { text: String },
    /// Ráfaga breve de impacto.
    Impact,
    /// Anillo que se expande desde la casilla.
    Ring,
    /// Muerte/fundido de una ficha.
    Death,
    /// Embestida del atacante hacia su objetivo.
    Lunge { attacker: EntityId, to: (i32, i32) },
    /// Sacudida muy leve de pantalla (opcional).
    Shake { strength: f32 },
}

#[derive(Clone)]
pub struct Fx {
    pub kind: FxKind,
    pub cell: (i32, i32),
    pub color: Color,
    pub t0: f64,
    pub dur: f32,
}

fn push(ui: &mut UiState, f: Fx) {
    if ui.fx.len() >= MAX_FX {
        let excess = ui.fx.len() + 1 - MAX_FX;
        ui.fx.drain(0..excess);
    }
    ui.fx.push(f);
}

/// Texto flotante breve; evita duplicados idénticos en la misma casilla.
pub fn push_float(
    ui: &mut UiState,
    cell: (i32, i32),
    text: impl Into<String>,
    color: Color,
    now: f64,
) {
    let text = text.into();
    if text.trim().is_empty() {
        return;
    }
    if ui.fx.iter().rev().take(4).any(|f| {
        f.cell == cell
            && now - f.t0 < 0.25
            && matches!(&f.kind, FxKind::FloatText { text: t } if t == &text)
    }) {
        return;
    }
    push(
        ui,
        Fx {
            kind: FxKind::FloatText { text },
            cell,
            color,
            t0: now,
            dur: 0.7,
        },
    );
}

pub fn push_impact(ui: &mut UiState, cell: (i32, i32), color: Color, now: f64) {
    push(
        ui,
        Fx {
            kind: FxKind::Impact,
            cell,
            color,
            t0: now,
            dur: 0.42,
        },
    );
}

pub fn push_ring(ui: &mut UiState, cell: (i32, i32), color: Color, now: f64) {
    push(
        ui,
        Fx {
            kind: FxKind::Ring,
            cell,
            color,
            t0: now,
            dur: 0.55,
        },
    );
}

pub fn push_death(ui: &mut UiState, cell: (i32, i32), color: Color, now: f64) {
    push(
        ui,
        Fx {
            kind: FxKind::Death,
            cell,
            color,
            t0: now,
            dur: 0.7,
        },
    );
}

pub fn push_lunge(
    ui: &mut UiState,
    attacker: EntityId,
    from: (i32, i32),
    to: (i32, i32),
    color: Color,
    now: f64,
) {
    if from == to {
        return;
    }
    push(
        ui,
        Fx {
            kind: FxKind::Lunge { attacker, to },
            cell: from,
            color,
            t0: now,
            dur: 0.38,
        },
    );
}

pub fn push_shake(ui: &mut UiState, strength: f32, now: f64) {
    push(
        ui,
        Fx {
            kind: FxKind::Shake { strength },
            cell: (0, 0),
            color: theme::active().text,
            t0: now,
            dur: 0.32,
        },
    );
}

/// Desplazamiento visual de un atacante durante su embestida (0 con
/// `reduce_motion`). Incluye un breve amago hacia atrás antes de avanzar.
pub fn lunge_offset(
    ui: &UiState,
    id: EntityId,
    from: (i32, i32),
    tile: f32,
    now: f64,
) -> (f32, f32) {
    if ui.reduce_motion {
        return (0.0, 0.0);
    }
    let mut off = (0.0f32, 0.0f32);
    for fx in &ui.fx {
        let FxKind::Lunge { attacker, to } = fx.kind else {
            continue;
        };
        if attacker != id {
            continue;
        }
        let k = anim_progress(now, fx.t0, fx.dur as f64);
        if k >= 1.0 {
            continue;
        }
        let dx = (to.0 - from.0) as f32;
        let dy = (to.1 - from.1) as f32;
        let len = (dx * dx + dy * dy).sqrt().max(1.0);
        let (ux, uy) = (dx / len, dy / len);
        let amount = if k < 0.25 {
            -0.08 * (k / 0.25)
        } else {
            let u = (k - 0.25) / 0.75;
            (std::f32::consts::PI * u).sin() * 0.34
        };
        off.0 += ux * amount * tile;
        off.1 += uy * amount * tile;
    }
    off
}

/// Monstruo que está embistiendo ahora mismo (para resaltarlo como activo).
pub fn lunge_attacker(ui: &UiState, now: f64) -> Option<EntityId> {
    ui.fx.iter().find_map(|fx| match fx.kind {
        FxKind::Lunge { attacker, .. } if now - fx.t0 < fx.dur as f64 => Some(attacker),
        _ => None,
    })
}

/// Sacudida muy leve de cámara (máximo ~1.5 px); 0 con `reduce_motion`.
pub fn shake_offset(ui: &UiState, now: f64) -> (f32, f32) {
    if ui.reduce_motion {
        return (0.0, 0.0);
    }
    let mut amp = 0.0f32;
    for fx in &ui.fx {
        if let FxKind::Shake { strength } = fx.kind {
            let k = anim_progress(now, fx.t0, fx.dur as f64);
            if k < 1.0 {
                amp = amp.max(strength * (1.0 - k));
            }
        }
    }
    if amp <= 0.0 {
        return (0.0, 0.0);
    }
    let t = now as f32;
    (
        (t * 83.0).sin() * amp * 1.4,
        (t * 97.0 + 0.7).sin() * amp * 1.0,
    )
}

/// Extrae un texto de curación tipo «+2 PC» del texto de un evento.
pub fn restore_label(text: &str) -> Option<String> {
    for (needle, suffix) in [("Puntos Corporales", "PC"), ("Puntos Mentales", "PM")] {
        if let Some(pos) = text.find(needle) {
            let before = &text[..pos];
            let digits: String = before
                .chars()
                .rev()
                .skip_while(|c| !c.is_ascii_digit())
                .take_while(|c| c.is_ascii_digit())
                .collect::<String>()
                .chars()
                .rev()
                .collect();
            if !digits.is_empty() {
                return Some(format!("+{digits} {suffix}"));
            }
        }
    }
    None
}

/// Dibuja todos los FX activos sobre el tablero (después de fichas/aros).
pub fn draw(ui: &UiState, layout: &BoardLayout, now: f64) {
    let tile = layout.tile;
    let pal = theme::palette(ui.high_contrast, ui.colorblind);
    for fx in &ui.fx {
        let k = anim_progress(now, fx.t0, fx.dur as f64);
        if k >= 1.0 {
            continue;
        }
        let cx = layout.ox + (fx.cell.0 as f32 + 0.5) * tile;
        let cy = layout.oy + (fx.cell.1 as f32 + 0.5) * tile;
        let fade = 1.0 - k;
        match &fx.kind {
            FxKind::FloatText { text } => {
                let size = (tile * 0.30).clamp(13.0, 16.0);
                let rise = if ui.reduce_motion {
                    0.0
                } else {
                    super::state::ease_in_out(k) * tile * 0.42
                };
                let alpha = if k < 0.65 {
                    1.0
                } else {
                    ((1.0 - k) / 0.35).clamp(0.0, 1.0)
                };
                let w = measure_text(text, None, size.round() as u16, 1.0).width;
                let x = cx - w / 2.0;
                let y = cy - tile * 0.18 - rise;
                let outline = theme::with_alpha(pal.void, alpha * 0.9);
                for (dx, dy) in [
                    (-1.5, 0.0),
                    (1.5, 0.0),
                    (0.0, -1.5),
                    (0.0, 1.5),
                    (1.2, 1.2),
                    (-1.2, 1.2),
                ] {
                    draw_text(text, x + dx, y + dy, size, outline);
                }
                draw_text(text, x, y, size, theme::with_alpha(fx.color, alpha));
            }
            FxKind::Impact => {
                if ui.reduce_motion {
                    // Solo color: tinte cuadrado suave sin partículas.
                    draw_rectangle(
                        cx - tile * 0.42,
                        cy - tile * 0.42,
                        tile * 0.84,
                        tile * 0.84,
                        theme::with_alpha(fx.color, fade * 0.45),
                    );
                    continue;
                }
                let r0 = tile * 0.12;
                let r1 = tile * (0.22 + 0.34 * k);
                for i in 0..6 {
                    let a = i as f32 * std::f32::consts::TAU / 6.0 + 0.35;
                    let (s, c) = a.sin_cos();
                    draw_line(
                        cx + c * r0,
                        cy + s * r0,
                        cx + c * r1,
                        cy + s * r1,
                        (tile * 0.045).clamp(1.5, 3.0) * fade,
                        theme::with_alpha(fx.color, fade * 0.9),
                    );
                }
                draw_circle(
                    cx,
                    cy,
                    tile * (0.10 + 0.12 * k),
                    theme::with_alpha(fx.color, fade * 0.35),
                );
            }
            FxKind::Ring => {
                let r = tile * (0.20 + 0.35 * k);
                if ui.reduce_motion {
                    draw_circle_lines(cx, cy, tile * 0.36, 2.0, theme::with_alpha(fx.color, fade));
                } else {
                    draw_circle_lines(cx, cy, r, 3.0, theme::with_alpha(fx.color, fade * 0.95));
                    draw_circle_lines(
                        cx,
                        cy,
                        r * 0.72,
                        1.5,
                        theme::with_alpha(fx.color, fade * 0.45),
                    );
                }
            }
            FxKind::Death => {
                if ui.reduce_motion {
                    draw_circle(
                        cx,
                        cy,
                        tile * 0.34,
                        theme::with_alpha(fx.color, fade * 0.55),
                    );
                    draw_circle_lines(
                        cx,
                        cy,
                        tile * 0.40,
                        2.0,
                        theme::with_alpha(pal.void, fade * 0.8),
                    );
                    continue;
                }
                // Anillo que se contrae + motas que suben (sin allocations).
                let r = tile * (0.42 - 0.20 * k);
                draw_circle_lines(
                    cx,
                    cy,
                    r,
                    (tile * 0.05).clamp(2.0, 4.0),
                    theme::with_alpha(fx.color, fade * 0.85),
                );
                for i in 0..5 {
                    let a = i as f32 * std::f32::consts::TAU / 5.0 + 0.4;
                    let (s, c) = a.sin_cos();
                    let dist = tile * (0.10 + 0.32 * k);
                    draw_circle(
                        cx + c * dist,
                        cy + s * dist - tile * 0.18 * k,
                        (tile * 0.04).clamp(1.2, 2.5),
                        theme::with_alpha(fx.color, fade * 0.75),
                    );
                }
            }
            FxKind::Lunge { to, .. } => {
                if ui.reduce_motion {
                    continue;
                }
                let tx = layout.ox + (to.0 as f32 + 0.5) * tile;
                let ty = layout.oy + (to.1 as f32 + 0.5) * tile;
                let mid = vec2((cx + tx) / 2.0, (cy + ty) / 2.0);
                draw_line(
                    cx,
                    cy,
                    mid.x + (tx - cx) * 0.35 * k,
                    mid.y + (ty - cy) * 0.35 * k,
                    2.5,
                    theme::with_alpha(fx.color, fade * 0.55),
                );
            }
            FxKind::Shake { .. } => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restore_label_extracts_body_and_mind_points() {
        assert_eq!(
            restore_label("restaura 4 Puntos Corporales (dado rojo: 4)").as_deref(),
            Some("+4 PC")
        );
        assert_eq!(
            restore_label("recupera 1 Puntos Mentales").as_deref(),
            Some("+1 PM")
        );
        assert_eq!(restore_label("sin números aquí"), None);
    }

    #[test]
    fn effect_queue_is_bounded_and_deduplicates_floats() {
        let mut ui = UiState::default();
        for i in 0..(MAX_FX + 10) {
            push_impact(&mut ui, (1, 1), theme::CLASSIC.danger, i as f64);
        }
        assert_eq!(ui.fx.len(), MAX_FX);
        ui.fx.clear();
        push_float(&mut ui, (2, 2), "-2 PC", theme::CLASSIC.danger, 10.0);
        push_float(&mut ui, (2, 2), "-2 PC", theme::CLASSIC.danger, 10.1);
        assert_eq!(ui.fx.len(), 1);
    }

    #[test]
    fn reduce_motion_keeps_lunge_and_shake_static() {
        let mut ui = UiState::default();
        push_lunge(
            &mut ui,
            EntityId(1),
            (1, 1),
            (2, 1),
            theme::CLASSIC.danger,
            1.0,
        );
        push_shake(&mut ui, 1.0, 1.0);
        assert_ne!(
            lunge_offset(&ui, EntityId(1), (1, 1), 64.0, 1.15),
            (0.0, 0.0)
        );
        assert_ne!(shake_offset(&ui, 1.1), (0.0, 0.0));
        ui.reduce_motion = true;
        assert_eq!(
            lunge_offset(&ui, EntityId(1), (1, 1), 64.0, 1.15),
            (0.0, 0.0)
        );
        assert_eq!(shake_offset(&ui, 1.1), (0.0, 0.0));
    }
}
