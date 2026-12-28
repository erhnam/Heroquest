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
        if selected { theme::GOLD } else { border },
    );
    if selected {
        let glow = Color::new(theme::GOLD.r, theme::GOLD.g, theme::GOLD.b, 0.30);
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
    let fill = if hovered {
        theme::PANEL_HOVER
    } else if selected {
        Color::new(0.18, 0.145, 0.225, 1.0)
    } else {
        theme::PANEL
    };
    beveled_panel(rect, fill, theme::EDGE, selected);
}

/// Marco de modal con fondo atenuado, doble borde y cabecera tipo placa.
pub fn modal_frame(title: &str, w: f32, h: f32) -> Rect {
    let (sw, sh) = (screen_width(), screen_height());
    let w = w.min(sw - 40.0);
    let h = h.min(sh - 60.0);
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.02, 0.015, 0.03, 0.66));
    let r = Rect::new((sw - w) / 2.0, (sh - h) / 2.0, w, h);
    beveled_panel(r, theme::PANEL, theme::EDGE, true);
    // Cabecera con banda cálida y regla dorada.
    draw_rectangle(
        r.x + 2.0,
        r.y + 2.0,
        r.w - 4.0,
        46.0,
        Color::new(0.16, 0.12, 0.19, 1.0),
    );
    draw_rectangle(r.x + 2.0, r.y + 47.0, r.w - 4.0, 2.0, theme::GOLD);
    draw_rectangle(r.x + 2.0, r.y + 46.0, r.w - 4.0, 1.0, theme::BRONZE);
    menu::text(
        &menu::ellipsis(title, r.w - 32.0, 22),
        r.x + 16.0,
        r.y + 32.0,
        22.0,
        theme::GOLD_HI,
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
    let (fill, border, text_color) = match kind {
        ButtonKind::Primary => (
            if hovered { theme::GOLD_HI } else { theme::GOLD },
            theme::BRONZE,
            theme::INK,
        ),
        ButtonKind::Secondary => (
            if hovered || selected {
                theme::PANEL_HOVER
            } else {
                theme::PANEL
            },
            if selected { theme::GOLD } else { theme::EDGE },
            if enabled {
                theme::TEXT
            } else {
                theme::TEXT_MUTED
            },
        ),
        ButtonKind::Ghost => (
            if hovered {
                Color::new(0.20, 0.17, 0.26, 0.55)
            } else {
                Color::new(0.0, 0.0, 0.0, 0.0)
            },
            if hovered {
                theme::EDGE
            } else {
                Color::new(0.0, 0.0, 0.0, 0.0)
            },
            if enabled {
                theme::TEXT
            } else {
                theme::TEXT_MUTED
            },
        ),
        ButtonKind::Danger => (
            if hovered {
                Color::new(0.78, 0.28, 0.23, 1.0)
            } else {
                theme::DANGER
            },
            Color::new(0.45, 0.14, 0.12, 1.0),
            theme::TEXT,
        ),
    };
    let offset = if hovered && enabled { -1.0 } else { 0.0 };
    let r = Rect::new(rect.x, rect.y + offset, rect.w, rect.h);
    if kind != ButtonKind::Ghost || hovered || selected {
        beveled_panel(r, fill, border, selected);
    }
    let label = menu::ellipsis(label, rect.w - 10.0, 14);
    let cy = rect.y + rect.h * 0.5 + menu::scaled(5.0);
    let color = if enabled {
        text_color
    } else {
        theme::TEXT_MUTED
    };
    menu::text_centered(&label, rect.x + rect.w / 2.0, cy, 14.0, color);
    enabled && hovered && clicked
}

/// Marco de carta: pergamino, doble borde, cabecera y sombra.
pub fn card_frame(rect: Rect, selected: bool, hovered: bool) -> Rect {
    let fill = if hovered {
        theme::PARCHMENT
    } else {
        Color::new(0.89, 0.82, 0.68, 1.0)
    };
    let border = if selected { theme::GOLD } else { theme::BRONZE };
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
        theme::PARCHMENT_SHADE,
    );
    Rect::new(
        rect.x + 12.0,
        rect.y + title_h + 10.0,
        rect.w - 24.0,
        (rect.h - title_h - 22.0).max(8.0),
    )
}

pub fn point_in(rect: Rect, p: Vec2) -> bool {
    p.x >= rect.x && p.x <= rect.x + rect.w && p.y >= rect.y && p.y <= rect.y + rect.h
}
