//! Widgets visuales inmediatos reutilizables por todas las pantallas de
//! `src/gfx`. Sin estado retenido: cada función dibuja y devuelve el clic.

use macroquad::prelude::*;

use super::menu;
use super::theme;

/// Superficie con relieve: sombra corta, bisel superior/izquierdo y borde.
pub fn beveled_panel(rect: Rect, fill: Color, border: Color, selected: bool) {
    // Sombra proyectada abajo-derecha.
    draw_rectangle(
        rect.x + 4.0,
        rect.y + 5.0,
        rect.w,
        rect.h,
        Color::new(0.0, 0.0, 0.0, 0.38),
    );
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);
    // Bisel claro arriba/izquierda.
    let hi = Color::new(
        (fill.r + 0.16).min(1.0),
        (fill.g + 0.14).min(1.0),
        (fill.b + 0.10).min(1.0),
        0.55,
    );
    draw_rectangle(rect.x + 2.0, rect.y + 2.0, rect.w - 4.0, 1.5, hi);
    draw_rectangle(rect.x + 2.0, rect.y + 2.0, 1.5, rect.h - 4.0, hi);
    // Sombra interior abajo/derecha.
    let lo = Color::new(0.0, 0.0, 0.0, 0.32);
    draw_rectangle(rect.x + 2.0, rect.y + rect.h - 3.5, rect.w - 4.0, 1.5, lo);
    draw_rectangle(rect.x + rect.w - 3.5, rect.y + 2.0, 1.5, rect.h - 4.0, lo);
    draw_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        if selected { 2.0 } else { 1.0 },
        if selected {
            theme::active().gold
        } else {
            border
        },
    );
    if selected {
        let gold = theme::active().gold;
        let glow = Color::new(gold.r, gold.g, gold.b, 0.30);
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
    let fill = if hovered {
        pal.panel_hi
    } else if selected {
        Color::new(
            (pal.panel.r + 0.045).min(1.0),
            (pal.panel.g + 0.04).min(1.0),
            (pal.panel.b + 0.045).min(1.0),
            1.0,
        )
    } else {
        pal.panel
    };
    beveled_panel(rect, fill, pal.bronze, selected);
}

/// Marco de modal con fondo atenuado, doble borde y cabecera tipo placa.
pub fn modal_frame(title: &str, w: f32, h: f32) -> Rect {
    let pal = theme::active();
    let (sw, sh) = (screen_width(), screen_height());
    let w = w.min(sw - 40.0);
    let h = h.min(sh - 60.0);
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.02, 0.015, 0.03, 0.72));
    let r = Rect::new((sw - w) / 2.0, (sh - h) / 2.0, w, h);
    // Sombra amplia de modal y superficie con elevación.
    draw_rectangle(
        r.x + 10.0,
        r.y + 14.0,
        r.w,
        r.h,
        Color::new(0.0, 0.0, 0.0, 0.45),
    );
    beveled_panel(r, pal.panel, pal.bronze, true);
    // Cabecera con banda cálida y regla dorada.
    draw_rectangle(r.x + 2.0, r.y + 2.0, r.w - 4.0, 46.0, pal.panel_hi);
    draw_rectangle(r.x + 2.0, r.y + 47.0, r.w - 4.0, 2.0, pal.gold);
    draw_rectangle(r.x + 2.0, r.y + 46.0, r.w - 4.0, 1.0, pal.bronze);
    menu::text(
        &menu::ellipsis(title, r.w - 32.0, 22),
        r.x + 16.0,
        r.y + 32.0,
        22.0,
        pal.gold_hi,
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
/// centrada. Devuelve `true` si se ha pulsado.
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
    let (fill, border, text_color) = match kind {
        ButtonKind::Primary => (
            if hovered { pal.gold_hi } else { pal.gold },
            pal.bronze,
            pal.ink,
        ),
        ButtonKind::Secondary => (
            if hovered || selected {
                pal.panel_hi
            } else {
                pal.panel
            },
            if selected { pal.gold } else { pal.bronze },
            if enabled { pal.text } else { pal.text_muted },
        ),
        ButtonKind::Ghost => (
            if hovered {
                Color::new(pal.panel_hi.r, pal.panel_hi.g, pal.panel_hi.b, 0.55)
            } else {
                Color::new(0.0, 0.0, 0.0, 0.0)
            },
            if hovered {
                pal.bronze
            } else {
                Color::new(0.0, 0.0, 0.0, 0.0)
            },
            if enabled { pal.text } else { pal.text_muted },
        ),
        ButtonKind::Danger => (
            if hovered {
                Color::new(
                    (pal.danger.r + 0.10).min(1.0),
                    (pal.danger.g + 0.06).min(1.0),
                    (pal.danger.b + 0.05).min(1.0),
                    1.0,
                )
            } else {
                pal.danger
            },
            Color::new(0.45, 0.14, 0.12, 1.0),
            pal.text,
        ),
    };
    let offset = if hovered && enabled { -1.0 } else { 0.0 };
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
    let fill = if hovered {
        pal.parchment
    } else {
        Color::new(
            pal.parchment.r * 0.96,
            pal.parchment.g * 0.96,
            pal.parchment.b * 0.96,
            1.0,
        )
    };
    let border = if selected { pal.gold } else { pal.bronze };
    beveled_panel(rect, fill, border, selected);
    // Banda de título.
    let title_h = 34.0_f32.min(rect.h * 0.28);
    draw_rectangle(
        rect.x + 3.0,
        rect.y + 3.0,
        rect.w - 6.0,
        title_h,
        Color::new(0.36, 0.25, 0.17, 0.95),
    );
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
    draw_rectangle(
        track.x,
        track.y,
        track.w,
        track.h,
        Color::new(0.04, 0.035, 0.06, 0.9),
    );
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
