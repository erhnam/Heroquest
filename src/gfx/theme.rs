//! Tokens visuales de HeroQuest: paleta retro (mesa, pergamino, latón) y
//! variantes de accesibilidad. Las pantallas deben preferir estos colores
//! frente a `Color::new` sueltos.

use macroquad::prelude::Color;
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub void: Color,
    pub bg: Color,
    pub panel: Color,
    pub panel_hi: Color,
    pub bronze: Color,
    pub gold: Color,
    pub gold_hi: Color,
    pub parchment: Color,
    pub parchment_shade: Color,
    pub ink: Color,
    pub text: Color,
    pub text_muted: Color,
    pub danger: Color,
    pub arcane: Color,
    pub movement: Color,
    pub amber: Color,
    pub wall: Color,
    pub floor_a: Color,
    pub floor_b: Color,
}

/// Mesa oscura, bronce y oro viejo: identidad retro de HeroQuest.
pub const CLASSIC: Palette = Palette {
    void: Color::new(0.051, 0.043, 0.071, 1.0),
    bg: Color::new(0.078, 0.067, 0.106, 1.0),
    panel: Color::new(0.133, 0.106, 0.173, 1.0),
    panel_hi: Color::new(0.200, 0.157, 0.247, 1.0),
    bronze: Color::new(0.420, 0.314, 0.196, 1.0),
    gold: Color::new(0.851, 0.706, 0.353, 1.0),
    gold_hi: Color::new(0.957, 0.871, 0.604, 1.0),
    parchment: Color::new(0.914, 0.847, 0.706, 1.0),
    parchment_shade: Color::new(0.780, 0.682, 0.510, 1.0),
    ink: Color::new(0.165, 0.114, 0.086, 1.0),
    text: Color::new(0.953, 0.910, 0.827, 1.0),
    text_muted: Color::new(0.706, 0.647, 0.553, 1.0),
    danger: Color::new(0.702, 0.227, 0.196, 1.0),
    arcane: Color::new(0.290, 0.561, 0.769, 1.0),
    movement: Color::new(0.498, 0.639, 0.337, 1.0),
    amber: Color::new(0.831, 0.573, 0.231, 1.0),
    wall: Color::new(0.290, 0.224, 0.267, 1.0),
    floor_a: Color::new(0.839, 0.784, 0.667, 1.0),
    floor_b: Color::new(0.769, 0.706, 0.580, 1.0),
};

/// Variante de alto contraste: bordes y textos más luminosos, fondos más
/// separados del texto.
pub const HIGH_CONTRAST: Palette = Palette {
    void: Color::new(0.0, 0.0, 0.0, 1.0),
    bg: Color::new(0.025, 0.025, 0.035, 1.0),
    panel: Color::new(0.07, 0.065, 0.10, 1.0),
    panel_hi: Color::new(0.16, 0.14, 0.21, 1.0),
    bronze: Color::new(0.72, 0.55, 0.30, 1.0),
    gold: Color::new(1.0, 0.86, 0.40, 1.0),
    gold_hi: Color::new(1.0, 0.96, 0.74, 1.0),
    parchment: Color::new(1.0, 0.95, 0.82, 1.0),
    parchment_shade: Color::new(0.88, 0.78, 0.58, 1.0),
    ink: Color::new(0.06, 0.04, 0.03, 1.0),
    text: Color::new(1.0, 1.0, 1.0, 1.0),
    text_muted: Color::new(0.86, 0.83, 0.77, 1.0),
    danger: Color::new(1.0, 0.32, 0.28, 1.0),
    arcane: Color::new(0.48, 0.78, 1.0, 1.0),
    movement: Color::new(0.60, 0.95, 0.48, 1.0),
    amber: Color::new(1.0, 0.70, 0.22, 1.0),
    wall: Color::new(0.48, 0.38, 0.45, 1.0),
    floor_a: Color::new(0.95, 0.88, 0.74, 1.0),
    floor_b: Color::new(0.85, 0.78, 0.63, 1.0),
};

/// Paleta amigable para daltonismo (rojo/verde separados por luminosidad y
/// azul/naranja).
pub const COLORBLIND: Palette = Palette {
    void: Color::new(0.04, 0.04, 0.06, 1.0),
    bg: Color::new(0.07, 0.065, 0.10, 1.0),
    panel: Color::new(0.12, 0.105, 0.17, 1.0),
    panel_hi: Color::new(0.19, 0.165, 0.26, 1.0),
    bronze: Color::new(0.44, 0.34, 0.22, 1.0),
    gold: Color::new(0.86, 0.73, 0.40, 1.0),
    gold_hi: Color::new(0.98, 0.90, 0.68, 1.0),
    parchment: Color::new(0.92, 0.86, 0.72, 1.0),
    parchment_shade: Color::new(0.78, 0.70, 0.54, 1.0),
    ink: Color::new(0.15, 0.11, 0.09, 1.0),
    text: Color::new(0.96, 0.93, 0.86, 1.0),
    text_muted: Color::new(0.74, 0.69, 0.60, 1.0),
    danger: Color::new(0.93, 0.50, 0.12, 1.0),
    arcane: Color::new(0.31, 0.68, 0.95, 1.0),
    movement: Color::new(0.48, 0.68, 0.92, 1.0),
    amber: Color::new(0.95, 0.72, 0.25, 1.0),
    wall: Color::new(0.31, 0.25, 0.30, 1.0),
    floor_a: Color::new(0.86, 0.81, 0.69, 1.0),
    floor_b: Color::new(0.78, 0.72, 0.60, 1.0),
};

static ACTIVE: AtomicU8 = AtomicU8::new(0);

/// Fija la paleta activa del frame (0 clásica, 1 alto contraste, 2 daltonismo).
pub fn set_active(high_contrast: bool, colorblind: bool) {
    let id = if high_contrast {
        1
    } else if colorblind {
        2
    } else {
        0
    };
    ACTIVE.store(id, Ordering::Relaxed);
}

/// Paleta activa del frame para widgets y pantallas.
pub fn active() -> Palette {
    match ACTIVE.load(Ordering::Relaxed) {
        1 => HIGH_CONTRAST,
        2 => COLORBLIND,
        _ => CLASSIC,
    }
}

pub fn palette(high_contrast: bool, colorblind: bool) -> Palette {
    if high_contrast {
        HIGH_CONTRAST
    } else if colorblind {
        COLORBLIND
    } else {
        CLASSIC
    }
}

// Alias de compatibilidad con la paleta histórica de `menu.rs`.
pub const VOID: Color = CLASSIC.void;
pub const BG: Color = CLASSIC.bg;
pub const PANEL: Color = CLASSIC.panel;
pub const PANEL_HI: Color = CLASSIC.panel_hi;
pub const PANEL_HOVER: Color = CLASSIC.panel_hi;
pub const BRONZE: Color = CLASSIC.bronze;
pub const GOLD: Color = CLASSIC.gold;
pub const GOLD_HI: Color = CLASSIC.gold_hi;
pub const PARCHMENT: Color = CLASSIC.parchment;
pub const PARCHMENT_SHADE: Color = CLASSIC.parchment_shade;
pub const INK: Color = CLASSIC.ink;
pub const TEXT: Color = CLASSIC.text;
pub const MUTED: Color = CLASSIC.text_muted;
pub const TEXT_MUTED: Color = CLASSIC.text_muted;
pub const DANGER: Color = CLASSIC.danger;
pub const ARCANE: Color = CLASSIC.arcane;
pub const MOVEMENT: Color = CLASSIC.movement;
pub const AMBER: Color = CLASSIC.amber;
pub const WALL: Color = CLASSIC.wall;
pub const FLOOR_A: Color = CLASSIC.floor_a;
pub const FLOOR_B: Color = CLASSIC.floor_b;
pub const EDGE: Color = CLASSIC.bronze;

pub const SPACE: [f32; 6] = [4.0, 8.0, 12.0, 16.0, 24.0, 32.0];
