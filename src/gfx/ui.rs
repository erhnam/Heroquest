//! Widgets visuales inmediatos reutilizables por todas las pantallas de
//! `src/gfx`. Sin estado retenido en las pantallas: cada función dibuja y
//! devuelve el clic. Las transiciones breves (hover, modal, selección) viven
//! en una caché interna por rectángulo y nunca mueven las coordenadas de clic.

use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use macroquad::prelude::*;

use super::menu;
use super::state::anim_progress;
use super::theme;

static FRAME_NOW_BITS: AtomicU64 = AtomicU64::new(0);
static MODAL_OPENED_BITS: AtomicU64 = AtomicU64::new(0);
static REDUCE_MOTION: AtomicBool = AtomicBool::new(false);

/// Fija el reloj y el estado de movimiento reducido del frame actual.
pub fn begin_frame(now: f64, modal_opened_at: f64, reduce_motion: bool) {
    FRAME_NOW_BITS.store(now.to_bits(), Ordering::Relaxed);
    MODAL_OPENED_BITS.store(modal_opened_at.to_bits(), Ordering::Relaxed);
    REDUCE_MOTION.store(reduce_motion, Ordering::Relaxed);
}

pub fn motion_reduced() -> bool {
    REDUCE_MOTION.load(Ordering::Relaxed)
}

fn frame_now() -> f64 {
    let now = f64::from_bits(FRAME_NOW_BITS.load(Ordering::Relaxed));
    if now > 0.0 {
        now
    } else {
        macroquad::time::get_time()
    }
}

/// Progreso 0..1 del fade/escala de apertura del modal (120 ms).
pub fn modal_anim_k(now: f64) -> f32 {
    if motion_reduced() {
        return 1.0;
    }
    let opened = f64::from_bits(MODAL_OPENED_BITS.load(Ordering::Relaxed));
    if opened <= 0.0 {
        return 1.0;
    }
    anim_progress(now, opened, 0.12)
}

/// Interpolación exponencial acotada para transiciones de hover/selección.
pub fn approach_factor(current: f32, target: f32, dt: f32, duration: f32) -> f32 {
    if duration <= 0.0 {
        return target;
    }
    let k = (dt / duration).clamp(0.0, 1.0);
    let next = current + (target - current) * k;
    if (next - target).abs() < 0.002 {
        target
    } else {
        next
    }
}

#[derive(Clone, Copy)]
struct HoverState {
    value: f32,
    last: f64,
}

thread_local! {
    static HOVER: RefCell<HashMap<u64, HoverState>> = RefCell::new(HashMap::new());
}

fn state_key(rect: Rect, tag: &str) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    rect.x.to_bits().hash(&mut h);
    rect.y.to_bits().hash(&mut h);
    rect.w.to_bits().hash(&mut h);
    rect.h.to_bits().hash(&mut h);
    tag.hash(&mut h);
    h.finish()
}

/// Factor 0..1 animado para hover/selección de un widget. Con `reduce_motion`
/// salta directamente al valor final. No afecta a rects ni a clics.
fn widget_factor(rect: Rect, tag: &str, target: bool) -> f32 {
    let target = if target { 1.0 } else { 0.0 };
    if motion_reduced() {
        return target;
    }
    let now = frame_now();
    let key = state_key(rect, tag);
    HOVER.with(|cell| {
        let mut map = cell.borrow_mut();
        if map.len() > 512 {
            map.clear();
        }
        let dt = map
            .get(&key)
            .map(|s| (now - s.last).clamp(0.0, 0.05) as f32)
            .unwrap_or(0.016);
        let state = map.entry(key).or_insert(HoverState {
            value: target,
            last: now,
        });
        state.value = approach_factor(state.value, target, dt, 0.10);
        state.last = now;
        state.value
    })
}

fn blit_icon(assets_ok: bool, rect: Rect, color: Color) {
    if assets_ok {
        draw_rectangle(rect.x, rect.y, rect.w, rect.h, color);
    }
}

/// Superficie con relieve: sombra corta, bisel superior/izquierdo y borde.
pub fn beveled_panel(rect: Rect, fill: Color, border: Color, selected: bool) {
    let pal = theme::active();
    let alpha = fill.a.clamp(0.0, 1.0);
    // Sombra proyectada abajo-derecha (se desvanece con el panel).
    blit_icon(
        true,
        Rect::new(rect.x + 4.0, rect.y + 5.0, rect.w, rect.h),
        theme::with_alpha(pal.shadow, alpha),
    );
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);
    // Bisel claro arriba/izquierda.
    let hi = theme::with_alpha(theme::lighten(fill, 0.16, 0.14, 0.10), 0.55 * alpha);
    draw_rectangle(rect.x + 2.0, rect.y + 2.0, rect.w - 4.0, 1.5, hi);
    draw_rectangle(rect.x + 2.0, rect.y + 2.0, 1.5, rect.h - 4.0, hi);
    // Sombra interior abajo/derecha.
    let lo = theme::with_alpha(pal.void, 0.32 * alpha);
    draw_rectangle(rect.x + 2.0, rect.y + rect.h - 3.5, rect.w - 4.0, 1.5, lo);
    draw_rectangle(rect.x + rect.w - 3.5, rect.y + 2.0, 1.5, rect.h - 4.0, lo);
    let edge = if selected { pal.gold } else { border };
    draw_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        if selected { 2.0 } else { 1.0 },
        edge,
    );
    if selected {
        let glow = theme::with_alpha(pal.gold, 0.30 * alpha);
        draw_rectangle_lines(
            rect.x - 2.0,
            rect.y - 2.0,
            rect.w + 4.0,
            rect.h + 4.0,
            1.0,
            glow,
        );
    }
}

pub fn panel_public(rect: Rect, hovered: bool, selected: bool) {
    let pal = theme::active();
    let hover_k = widget_factor(rect, "panel-hover", hovered);
    let sel_k = widget_factor(rect, "panel-sel", selected);
    let selected_fill = theme::lighten(pal.panel, 0.045, 0.04, 0.045);
    let base = theme::mix(pal.panel, selected_fill, sel_k);
    let fill = theme::mix(base, pal.panel_hi, hover_k);
    beveled_panel(rect, fill, pal.bronze, selected);
}

/// Marco de modal con fondo atenuado, doble borde y cabecera tipo placa.
/// El scrim y el marco hacen un fade/escala suave de 120 ms sin mover el rect
/// devuelto (las zonas de clic quedan estables desde el primer frame).
pub fn modal_frame(title: &str, w: f32, h: f32) -> Rect {
    let pal = theme::active();
    let (sw, sh) = (screen_width(), screen_height());
    let w = w.min(sw - 40.0);
    let h = h.min(sh - 60.0);
    let now = frame_now();
    let k = modal_anim_k(now);
    draw_rectangle(0.0, 0.0, sw, sh, theme::with_alpha(pal.scrim, k));
    let r = Rect::new((sw - w) / 2.0, (sh - h) / 2.0, w, h);
    // Sombra amplia de modal y superficie con elevación.
    let lift = 1.0 - k;
    draw_rectangle(
        r.x + 10.0 - lift * 4.0,
        r.y + 14.0 - lift * 4.0,
        r.w + lift * 8.0,
        r.h + lift * 8.0,
        theme::with_alpha(pal.shadow_deep, 0.45 * k + 0.1),
    );
    // Escala visual del marco: un contorno exterior que se contrae hasta el
    // borde final; el contenido se dibuja siempre en `r`.
    if lift > 0.001 {
        let grow = lift * 10.0;
        draw_rectangle_lines(
            r.x - grow,
            r.y - grow,
            r.w + grow * 2.0,
            r.h + grow * 2.0,
            2.0,
            theme::with_alpha(pal.gold, 0.35 * lift),
        );
    }
    let panel_fill = theme::mix(pal.bg, pal.panel, k);
    beveled_panel(r, panel_fill, pal.bronze, true);
    // Cabecera con banda cálida y regla dorada.
    let header = theme::mix(pal.panel, pal.panel_hi, k);
    draw_rectangle(r.x + 2.0, r.y + 2.0, r.w - 4.0, 46.0, header);
    draw_rectangle(
        r.x + 2.0,
        r.y + 47.0,
        r.w - 4.0,
        2.0,
        theme::with_alpha(pal.gold, k),
    );
    draw_rectangle(r.x + 2.0, r.y + 46.0, r.w - 4.0, 1.0, pal.bronze);
    menu::text(
        &menu::ellipsis(title, r.w - 32.0, 22),
        r.x + 16.0,
        r.y + 32.0,
        22.0,
        theme::with_alpha(pal.gold_hi, k),
    );
    Rect::new(r.x + 16.0, r.y + 58.0, r.w - 32.0, r.h - 72.0)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

/// Botón con relieve, estados hover/seleccionado/deshabilitado y etiqueta
/// centrada. Devuelve `true` si se ha pulsado. El hover se interpola sin
/// alterar el rectángulo de clic.
#[allow(clippy::too_many_arguments)]
pub fn button(
    rect: Rect,
    label: &str,
    kind: ButtonKind,
    hovered: bool,
    selected: bool,
    enabled: bool,
    clicked: bool,
) -> bool {
    let pal = theme::active();
    let hover_k = widget_factor(rect, "btn-hover", hovered && enabled);
    let sel_k = widget_factor(rect, "btn-sel", selected);
    let (fill, border, text_color) = match kind {
        ButtonKind::Primary => (
            theme::mix(pal.gold, pal.gold_hi, hover_k),
            pal.bronze,
            pal.ink,
        ),
        ButtonKind::Secondary => (
            theme::mix(
                theme::mix(pal.panel, pal.panel_hi, sel_k),
                pal.panel_hi,
                hover_k,
            ),
            if selected { pal.gold } else { pal.bronze },
            if enabled { pal.text } else { pal.text_muted },
        ),
        ButtonKind::Ghost => (
            theme::with_alpha(pal.panel_hi, 0.55 * hover_k),
            theme::with_alpha(pal.bronze, hover_k),
            if enabled { pal.text } else { pal.text_muted },
        ),
        ButtonKind::Danger => (
            theme::mix(
                pal.danger,
                theme::lighten(pal.danger, 0.10, 0.06, 0.05),
                hover_k,
            ),
            theme::mix(pal.bronze, pal.trap_danger, 0.45),
            pal.text,
        ),
    };
    let offset = if enabled { -hover_k } else { 0.0 };
    let r = Rect::new(rect.x, rect.y + offset, rect.w, rect.h);
    if kind != ButtonKind::Ghost || hovered || selected {
        beveled_panel(r, fill, border, selected);
    }
    let label = menu::ellipsis(label, rect.w - 10.0, 14);
    let cy = rect.y + rect.h * 0.5 + menu::scaled(5.0);
    let color = if enabled { text_color } else { pal.text_muted };
    menu::text_centered(&label, rect.x + rect.w / 2.0, cy, 14.0, color);
    enabled && hovered && clicked
}

/// Marco de carta: pergamino, doble borde, cabecera y sombra.
pub fn card_frame(rect: Rect, selected: bool, hovered: bool) -> Rect {
    let pal = theme::active();
    let hover_k = widget_factor(rect, "card-hover", hovered);
    let sel_k = widget_factor(rect, "card-sel", selected);
    let fill = theme::mix(
        theme::lighten(pal.parchment, -0.036, -0.036, -0.036),
        pal.parchment,
        hover_k,
    );
    let border = theme::mix(pal.bronze, pal.gold, sel_k);
    beveled_panel(rect, fill, border, selected);
    // Banda de título.
    let title_h = 34.0_f32.min(rect.h * 0.28);
    draw_rectangle(rect.x + 3.0, rect.y + 3.0, rect.w - 6.0, title_h, pal.wood);
    draw_rectangle_lines(
        rect.x + 3.0,
        rect.y + 3.0,
        rect.w - 6.0,
        title_h,
        1.0,
        pal.parchment_shade,
    );
    Rect::new(
        rect.x + 12.0,
        rect.y + title_h + 10.0,
        rect.w - 24.0,
        (rect.h - title_h - 22.0).max(8.0),
    )
}

/// Desplaza una lista con la rueda del ratón. Devuelve true si cambió.
pub fn wheel_scroll(scroll: &mut usize, total: usize, visible: usize) -> bool {
    if visible == 0 || total <= visible {
        *scroll = 0;
        return false;
    }
    let max_scroll = total - visible;
    let before = *scroll;
    let wheel = mouse_wheel().1;
    if wheel > 0.01 {
        *scroll = scroll.saturating_sub(1);
    } else if wheel < -0.01 {
        *scroll = (*scroll + 1).min(max_scroll);
    }
    *scroll = (*scroll).min(max_scroll);
    *scroll != before
}

/// Barra de desplazamiento vertical de una lista.
pub fn draw_scrollbar(scroll: usize, total: usize, visible: usize, track: Rect) {
    if total <= visible || visible == 0 {
        return;
    }
    let pal = theme::active();
    draw_rectangle(track.x, track.y, track.w, track.h, pal.track);
    draw_rectangle_lines(track.x, track.y, track.w, track.h, 1.0, pal.bronze);
    let max_scroll = total - visible;
    let thumb_h = (track.h * visible as f32 / total as f32)
        .max(26.0)
        .min(track.h);
    let thumb_y = if max_scroll == 0 {
        track.y
    } else {
        track.y + (scroll.min(max_scroll) as f32 / max_scroll as f32) * (track.h - thumb_h)
    };
    draw_rectangle(track.x + 2.0, thumb_y, track.w - 4.0, thumb_h, pal.gold);
    draw_rectangle_lines(
        track.x + 2.0,
        thumb_y,
        track.w - 4.0,
        thumb_h,
        1.0,
        pal.gold_hi,
    );
}

/// Asegura que una fila seleccionada quede dentro de la ventana visible.
pub fn ensure_visible(index: usize, scroll: &mut usize, visible: usize) {
    if visible == 0 {
        return;
    }
    if index < *scroll {
        *scroll = index;
    } else if index >= *scroll + visible {
        *scroll = index + 1 - visible;
    }
}

/// Cabecera de sección para modales de gestión.
pub fn section_label(text: &str, x: f32, y: f32, w: f32) {
    let pal = theme::active();
    menu::text(text, x, y, 15.0, pal.gold);
    draw_rectangle(x, y + 5.0, w, 1.0, pal.bronze);
}

pub fn point_in(rect: Rect, p: Vec2) -> bool {
    p.x >= rect.x && p.x <= rect.x + rect.w && p.y >= rect.y && p.y <= rect.y + rect.h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn approach_factor_is_bounded_and_reaches_target() {
        let a = approach_factor(0.0, 1.0, 0.05, 0.10);
        assert!((a - 0.5).abs() < 1e-6);
        assert_eq!(approach_factor(0.0, 1.0, 0.5, 0.10), 1.0);
        assert_eq!(approach_factor(1.0, 0.0, 0.5, 0.0), 0.0);
    }

    #[test]
    fn modal_anim_k_respects_reduce_motion() {
        begin_frame(1.06, 1.0, true);
        assert_eq!(modal_anim_k(1.06), 1.0);
        begin_frame(1.06, 1.0, false);
        let k = modal_anim_k(1.06);
        assert!((k - 0.5).abs() < 1e-4);
        begin_frame(1.20, 1.0, false);
        assert_eq!(modal_anim_k(1.20), 1.0);
        // Restaurar estado por defecto para no afectar a otros tests.
        begin_frame(0.0, 0.0, false);
    }
}
