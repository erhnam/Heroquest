//! Iconos vectoriales de objetos: no dependen de PNGs externos.

use macroquad::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemIcon {
    Sword,
    Axe,
    Hammer,
    Staff,
    Bow,
    Dagger,
    Shield,
    Helmet,
    Armor,
    Potion,
    Scroll,
    Artifact,
    Tools,
    HolyWater,
    Gold,
}

pub fn weapon_icon(name: &str) -> ItemIcon {
    let n = name.to_ascii_lowercase();
    if n.contains("maza") || n.contains("martillo") || n.contains("hammer") {
        ItemIcon::Hammer
    } else if n.contains("hacha") || n.contains("axe") {
        ItemIcon::Axe
    } else if n.contains("bastón")
        || n.contains("baston")
        || n.contains("báculo")
        || n.contains("baculo")
        || n.contains("staff")
    {
        ItemIcon::Staff
    } else if n.contains("arco") || n.contains("bow") || n.contains("ballesta") {
        ItemIcon::Bow
    } else if n.contains("daga") || n.contains("dagger") {
        ItemIcon::Dagger
    } else {
        ItemIcon::Sword
    }
}

pub fn potion_color(name: &str) -> Color {
    let n = name.to_ascii_lowercase();
    if n.contains("curación")
        || n.contains("curacion")
        || n.contains("curativa")
        || n.contains("vida")
        || n.contains("rejuven")
    {
        Color::new(0.90, 0.18, 0.18, 1.0)
    } else if n.contains("magia") || n.contains("resistencia") {
        Color::new(0.25, 0.45, 0.95, 1.0)
    } else if n.contains("velocidad")
        || n.contains("destreza")
        || n.contains("araña")
        || n.contains("arana")
    {
        Color::new(0.25, 0.80, 0.35, 1.0)
    } else if n.contains("defensa") || n.contains("piel") || n.contains("calidez") {
        Color::new(0.95, 0.80, 0.15, 1.0)
    } else if n.contains("fuerza") || n.contains("furia") || n.contains("heroica") {
        Color::new(0.65, 0.25, 0.85, 1.0)
    } else if n.contains("sabiduría") || n.contains("sabiduria") {
        Color::new(0.95, 0.65, 0.20, 1.0)
    } else if n.contains("serpiente") {
        Color::new(0.40, 0.75, 0.25, 1.0)
    } else {
        Color::new(0.35, 0.75, 0.85, 1.0)
    }
}

pub fn draw_item_icon(icon: ItemIcon, r: Rect) {
    let cx = r.x + r.w * 0.5;
    let cy = r.y + r.h * 0.5;
    let s = r.w.min(r.h);
    let steel = Color::new(0.78, 0.80, 0.84, 1.0);
    let dark = Color::new(0.18, 0.18, 0.22, 1.0);
    let wood = Color::new(0.45, 0.28, 0.12, 1.0);
    let gold = Color::new(0.95, 0.80, 0.35, 1.0);
    match icon {
        ItemIcon::Sword => {
            draw_line(cx, r.y + s * 0.10, cx, r.y + s * 0.72, s * 0.10, steel);
            draw_line(
                cx - s * 0.24,
                r.y + s * 0.55,
                cx + s * 0.24,
                r.y + s * 0.55,
                s * 0.08,
                gold,
            );
            draw_line(cx, r.y + s * 0.72, cx, r.y + s * 0.90, s * 0.06, wood);
        }
        ItemIcon::Axe => {
            draw_line(
                cx + s * 0.12,
                r.y + s * 0.12,
                cx - s * 0.10,
                r.y + s * 0.88,
                s * 0.07,
                wood,
            );
            draw_triangle(
                vec2(cx - s * 0.10, r.y + s * 0.18),
                vec2(cx - s * 0.40, r.y + s * 0.38),
                vec2(cx + s * 0.02, r.y + s * 0.48),
                steel,
            );
        }
        ItemIcon::Hammer => {
            draw_line(cx, r.y + s * 0.22, cx, r.y + s * 0.90, s * 0.09, wood);
            draw_rectangle(cx - s * 0.30, r.y + s * 0.12, s * 0.60, s * 0.24, steel);
            draw_rectangle_lines(cx - s * 0.30, r.y + s * 0.12, s * 0.60, s * 0.24, 1.0, dark);
        }
        ItemIcon::Staff => {
            draw_line(cx, r.y + s * 0.14, cx, r.y + s * 0.90, s * 0.07, wood);
            draw_circle(cx, r.y + s * 0.13, s * 0.13, gold);
            draw_circle_lines(cx, r.y + s * 0.13, s * 0.13, 1.0, dark);
        }
        ItemIcon::Bow => {
            draw_circle_lines(cx - s * 0.08, cy, s * 0.34, 2.0, wood);
            draw_line(
                cx - s * 0.08,
                r.y + s * 0.18,
                cx - s * 0.08,
                r.y + s * 0.82,
                1.0,
                steel,
            );
        }
        ItemIcon::Dagger => {
            draw_line(cx, r.y + s * 0.25, cx, r.y + s * 0.70, s * 0.09, steel);
            draw_line(
                cx - s * 0.18,
                r.y + s * 0.70,
                cx + s * 0.18,
                r.y + s * 0.70,
                s * 0.06,
                gold,
            );
            draw_line(cx, r.y + s * 0.70, cx, r.y + s * 0.88, s * 0.05, wood);
        }
        ItemIcon::Shield => {
            draw_triangle(
                vec2(cx, r.y + s * 0.12),
                vec2(cx - s * 0.32, r.y + s * 0.28),
                vec2(cx - s * 0.26, r.y + s * 0.72),
                steel,
            );
            draw_triangle(
                vec2(cx, r.y + s * 0.12),
                vec2(cx + s * 0.32, r.y + s * 0.28),
                vec2(cx + s * 0.26, r.y + s * 0.72),
                steel,
            );
            draw_triangle(
                vec2(cx - s * 0.26, r.y + s * 0.72),
                vec2(cx + s * 0.26, r.y + s * 0.72),
                vec2(cx, r.y + s * 0.90),
                steel,
            );
            draw_line(cx, r.y + s * 0.20, cx, r.y + s * 0.82, 2.0, gold);
        }
        ItemIcon::Helmet => {
            draw_circle_lines(cx, cy - s * 0.10, s * 0.30, s * 0.08, steel);
            draw_rectangle(cx - s * 0.30, cy - s * 0.10, s * 0.60, s * 0.22, steel);
            draw_line(cx, cy + s * 0.12, cx, cy + s * 0.34, 2.0, gold);
        }
        ItemIcon::Armor => {
            draw_rectangle(cx - s * 0.28, r.y + s * 0.22, s * 0.56, s * 0.52, steel);
            draw_rectangle(cx - s * 0.28, r.y + s * 0.22, s * 0.14, s * 0.30, dark);
            draw_rectangle(cx + s * 0.14, r.y + s * 0.22, s * 0.14, s * 0.30, dark);
            draw_line(cx, r.y + s * 0.28, cx, r.y + s * 0.74, 2.0, gold);
        }
        ItemIcon::Potion => draw_potion_bottle(r, Color::new(0.90, 0.18, 0.18, 1.0)),
        ItemIcon::Scroll => {
            draw_rectangle(
                cx - s * 0.26,
                r.y + s * 0.22,
                s * 0.52,
                s * 0.50,
                Color::new(0.88, 0.82, 0.62, 1.0),
            );
            draw_rectangle_lines(cx - s * 0.26, r.y + s * 0.22, s * 0.52, s * 0.50, 1.0, wood);
            for k in 0..3 {
                draw_line(
                    cx - s * 0.15,
                    r.y + s * (0.34 + k as f32 * 0.10),
                    cx + s * 0.15,
                    r.y + s * (0.34 + k as f32 * 0.10),
                    1.0,
                    dark,
                );
            }
        }
        ItemIcon::Artifact => {
            draw_circle_lines(cx, cy, s * 0.22, 3.0, gold);
            draw_circle(
                cx,
                cy - s * 0.22,
                s * 0.07,
                Color::new(0.35, 0.75, 1.0, 1.0),
            );
        }
        ItemIcon::Tools => {
            draw_line(
                cx - s * 0.22,
                cy + s * 0.22,
                cx + s * 0.22,
                cy - s * 0.22,
                3.0,
                steel,
            );
            draw_circle(cx + s * 0.22, cy - s * 0.22, s * 0.10, steel);
            draw_rectangle(cx - s * 0.28, cy + s * 0.18, s * 0.12, s * 0.12, gold);
        }
        ItemIcon::HolyWater => {
            draw_rectangle(
                cx - s * 0.16,
                r.y + s * 0.32,
                s * 0.32,
                s * 0.34,
                Color::new(0.75, 0.90, 1.0, 1.0),
            );
            draw_rectangle(
                cx - s * 0.10,
                r.y + s * 0.18,
                s * 0.20,
                s * 0.16,
                Color::new(0.70, 0.75, 0.80, 1.0),
            );
            draw_line(cx, r.y + s * 0.42, cx, r.y + s * 0.58, 1.0, gold);
            draw_line(
                cx - s * 0.08,
                r.y + s * 0.50,
                cx + s * 0.08,
                r.y + s * 0.50,
                1.0,
                gold,
            );
        }
        ItemIcon::Gold => {
            draw_circle(cx, cy, s * 0.24, gold);
            draw_circle_lines(cx, cy, s * 0.24, 1.0, wood);
        }
    }
}

/// Botella de poción con líquido del color indicado.
pub fn draw_potion_bottle(r: Rect, color: Color) {
    let cx = r.x + r.w * 0.5;
    let s = r.w.min(r.h);
    let glass = Color::new(0.78, 0.82, 0.86, 1.0);
    let dark = Color::new(0.18, 0.18, 0.22, 1.0);
    draw_rectangle(cx - s * 0.10, r.y + s * 0.10, s * 0.20, s * 0.18, glass);
    draw_rectangle(cx - s * 0.18, r.y + s * 0.36, s * 0.36, s * 0.30, glass);
    draw_rectangle(cx - s * 0.13, r.y + s * 0.47, s * 0.26, s * 0.17, color);
    draw_rectangle_lines(cx - s * 0.18, r.y + s * 0.36, s * 0.36, s * 0.30, 1.0, dark);
    draw_line(
        cx - s * 0.10,
        r.y + s * 0.10,
        cx + s * 0.10,
        r.y + s * 0.10,
        2.0,
        dark,
    );
}
