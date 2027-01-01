//! Tokens visuales de HeroQuest: paleta retro (mesa, pergamino, latón) y
//! variantes de accesibilidad. Las pantallas deben preferir estos colores
//! frente a `Color::new` sueltos.
//!
//! Los tokens semánticos (`ally`, `enemy`, `selection`, `attack`, `reach_*`,
//! `spell_*`...) se combinan siempre con forma/icono en el tablero para no
//! depender solo del color (daltonismo y alto contraste).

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
    // Superficies, sombras y materiales.
    pub shadow: Color,
    pub shadow_soft: Color,
    pub shadow_deep: Color,
    pub scrim: Color,
    pub wood: Color,
    pub wood_dark: Color,
    pub felt: Color,
    pub felt_hi: Color,
    pub slot: Color,
    pub track: Color,
    pub outline: Color,
    // Tokens semánticos de juego y accesibilidad.
    pub ally: Color,
    pub enemy: Color,
    pub hero: Color,
    pub selection: Color,
    pub attack: Color,
    pub hp_hero: Color,
    pub hp_ally: Color,
    pub hp_enemy: Color,
    pub heal: Color,
    pub reach_fill: Color,
    pub reach_edge: Color,
    pub spell_hero: Color,
    pub spell_enemy: Color,
    pub status_spell: Color,
    pub debug_gold: Color,
    pub ice: Color,
    pub ghost: Color,
    pub trap_danger: Color,
    pub secret: Color,
    pub stairs: Color,
    pub door: Color,
}

/// Mesa oscura, bronce y oro viejo: identidad retro de HeroQuest.
/// Los valores clásicos son los históricos de la interfaz: no cambiarlos.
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
    shadow: Color::new(0.0, 0.0, 0.0, 0.38),
    shadow_soft: Color::new(0.0, 0.0, 0.0, 0.22),
    shadow_deep: Color::new(0.0, 0.0, 0.0, 0.45),
    scrim: Color::new(0.02, 0.015, 0.03, 0.72),
    wood: Color::new(0.36, 0.25, 0.17, 0.95),
    wood_dark: Color::new(0.17, 0.12, 0.08, 0.90),
    felt: Color::new(0.065, 0.135, 0.098, 1.0),
    felt_hi: Color::new(0.10, 0.20, 0.145, 0.42),
    slot: Color::new(0.06, 0.05, 0.07, 0.92),
    track: Color::new(0.16, 0.13, 0.14, 1.0),
    outline: Color::new(0.09, 0.06, 0.04, 0.85),
    ally: Color::new(0.40, 0.75, 1.00, 1.0),
    enemy: Color::new(0.90, 0.16, 0.22, 1.0),
    hero: Color::new(0.00, 0.62, 0.18, 1.0),
    selection: Color::new(0.99, 0.98, 0.00, 1.0),
    attack: Color::new(0.90, 0.16, 0.22, 1.0),
    hp_hero: Color::new(0.00, 0.62, 0.18, 1.0),
    hp_ally: Color::new(0.00, 0.62, 0.18, 1.0),
    hp_enemy: Color::new(1.00, 0.63, 0.00, 1.0),
    heal: Color::new(0.45, 0.82, 0.36, 1.0),
    reach_fill: Color::new(0.35, 0.65, 1.0, 0.16),
    reach_edge: Color::new(0.55, 0.80, 1.0, 0.58),
    spell_hero: Color::new(0.30, 0.65, 1.0, 1.0),
    spell_enemy: Color::new(0.80, 0.30, 1.0, 1.0),
    status_spell: Color::new(0.72, 0.36, 1.0, 1.0),
    debug_gold: Color::new(0.95, 0.80, 0.35, 1.0),
    ice: Color::new(0.75, 0.92, 1.0, 0.62),
    ghost: Color::new(1.0, 1.0, 1.0, 0.55),
    trap_danger: Color::new(0.70, 0.25, 0.22, 1.0),
    secret: Color::new(0.45, 0.30, 0.55, 1.0),
    stairs: Color::new(0.30, 0.55, 0.35, 1.0),
    door: Color::new(0.72, 0.55, 0.25, 1.0),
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
    shadow: Color::new(0.0, 0.0, 0.0, 0.52),
    shadow_soft: Color::new(0.0, 0.0, 0.0, 0.32),
    shadow_deep: Color::new(0.0, 0.0, 0.0, 0.62),
    scrim: Color::new(0.0, 0.0, 0.0, 0.82),
    wood: Color::new(0.42, 0.30, 0.20, 0.97),
    wood_dark: Color::new(0.10, 0.07, 0.05, 0.96),
    felt: Color::new(0.02, 0.08, 0.05, 1.0),
    felt_hi: Color::new(0.06, 0.15, 0.10, 0.50),
    slot: Color::new(0.02, 0.02, 0.03, 0.96),
    track: Color::new(0.10, 0.09, 0.12, 1.0),
    outline: Color::new(0.0, 0.0, 0.0, 0.96),
    ally: Color::new(0.45, 0.88, 1.0, 1.0),
    enemy: Color::new(1.0, 0.30, 0.25, 1.0),
    hero: Color::new(0.45, 1.0, 0.35, 1.0),
    selection: Color::new(1.0, 1.0, 0.35, 1.0),
    attack: Color::new(0.10, 1.0, 1.0, 1.0),
    hp_hero: Color::new(0.45, 1.0, 0.35, 1.0),
    hp_ally: Color::new(0.45, 1.0, 0.35, 1.0),
    hp_enemy: Color::new(1.0, 0.70, 0.22, 1.0),
    heal: Color::new(0.55, 1.0, 0.45, 1.0),
    reach_fill: Color::new(1.0, 0.75, 0.10, 0.24),
    reach_edge: Color::new(1.0, 0.88, 0.25, 0.85),
    spell_hero: Color::new(0.40, 0.80, 1.0, 1.0),
    spell_enemy: Color::new(1.0, 0.45, 1.0, 1.0),
    status_spell: Color::new(0.88, 0.55, 1.0, 1.0),
    debug_gold: Color::new(1.0, 0.92, 0.45, 1.0),
    ice: Color::new(0.80, 0.96, 1.0, 0.72),
    ghost: Color::new(1.0, 1.0, 1.0, 0.70),
    trap_danger: Color::new(1.0, 0.30, 0.25, 1.0),
    secret: Color::new(0.78, 0.50, 1.0, 1.0),
    stairs: Color::new(0.45, 0.85, 0.55, 1.0),
    door: Color::new(1.0, 0.78, 0.35, 1.0),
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
    shadow: Color::new(0.0, 0.0, 0.0, 0.42),
    shadow_soft: Color::new(0.0, 0.0, 0.0, 0.26),
    shadow_deep: Color::new(0.0, 0.0, 0.0, 0.50),
    scrim: Color::new(0.02, 0.015, 0.03, 0.74),
    wood: Color::new(0.38, 0.27, 0.18, 0.96),
    wood_dark: Color::new(0.18, 0.13, 0.09, 0.92),
    felt: Color::new(0.05, 0.13, 0.12, 1.0),
    felt_hi: Color::new(0.08, 0.19, 0.18, 0.44),
    slot: Color::new(0.06, 0.05, 0.08, 0.94),
    track: Color::new(0.16, 0.14, 0.17, 1.0),
    outline: Color::new(0.06, 0.04, 0.03, 0.90),
    ally: Color::new(0.25, 0.78, 0.95, 1.0),
    enemy: Color::new(0.93, 0.50, 0.12, 1.0),
    hero: Color::new(0.40, 0.72, 0.95, 1.0),
    selection: Color::new(0.98, 0.86, 0.25, 1.0),
    attack: Color::new(1.0, 0.55, 0.10, 1.0),
    hp_hero: Color::new(0.48, 0.68, 0.92, 1.0),
    hp_ally: Color::new(0.48, 0.68, 0.92, 1.0),
    hp_enemy: Color::new(0.95, 0.72, 0.25, 1.0),
    heal: Color::new(0.42, 0.78, 0.88, 1.0),
    reach_fill: Color::new(0.25, 0.68, 1.0, 0.18),
    reach_edge: Color::new(0.50, 0.85, 1.0, 0.72),
    spell_hero: Color::new(0.35, 0.78, 1.0, 1.0),
    spell_enemy: Color::new(1.0, 0.55, 0.25, 1.0),
    status_spell: Color::new(0.85, 0.58, 1.0, 1.0),
    debug_gold: Color::new(0.98, 0.86, 0.42, 1.0),
    ice: Color::new(0.78, 0.93, 1.0, 0.66),
    ghost: Color::new(1.0, 1.0, 1.0, 0.58),
    trap_danger: Color::new(0.93, 0.50, 0.12, 1.0),
    secret: Color::new(0.75, 0.45, 0.95, 1.0),
    stairs: Color::new(0.30, 0.75, 0.78, 1.0),
    door: Color::new(0.95, 0.75, 0.30, 1.0),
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

/// Copia `color` con el alfa multiplicado y acotado a `[0, 1]`.
pub fn with_alpha(color: Color, a: f32) -> Color {
    Color::new(color.r, color.g, color.b, (color.a * a).clamp(0.0, 1.0))
}

/// Aclara un color sumando `d` a rojo, verde y azul (conserva alfa).
pub fn lighten(color: Color, dr: f32, dg: f32, db: f32) -> Color {
    Color::new(
        (color.r + dr).clamp(0.0, 1.0),
        (color.g + dg).clamp(0.0, 1.0),
        (color.b + db).clamp(0.0, 1.0),
        color.a,
    )
}

/// Desatura un color hacia su luminancia (0 = sin cambio, 1 = gris).
pub fn desaturate(color: Color, amount: f32) -> Color {
    let lum = color.r * 0.299 + color.g * 0.587 + color.b * 0.114;
    let k = amount.clamp(0.0, 1.0);
    Color::new(
        color.r + (lum - color.r) * k,
        color.g + (lum - color.g) * k,
        color.b + (lum - color.b) * k,
        color.a,
    )
}

/// Mezcla lineal entre dos colores (incluido el alfa).
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_palette_keeps_historical_colors() {
        assert_eq!(CLASSIC.void, Color::new(0.051, 0.043, 0.071, 1.0));
        assert_eq!(CLASSIC.gold, Color::new(0.851, 0.706, 0.353, 1.0));
        assert_eq!(CLASSIC.floor_a, Color::new(0.839, 0.784, 0.667, 1.0));
        assert_eq!(CLASSIC.bronze, EDGE);
    }

    #[test]
    fn semantic_tokens_are_usable_in_all_palettes() {
        for pal in [CLASSIC, HIGH_CONTRAST, COLORBLIND] {
            for color in [
                pal.ally,
                pal.enemy,
                pal.hero,
                pal.selection,
                pal.attack,
                pal.reach_fill,
                pal.reach_edge,
                pal.hp_hero,
                pal.hp_enemy,
                pal.outline,
            ] {
                assert!(color.r.is_finite() && color.g.is_finite() && color.b.is_finite());
                assert!((0.0..=1.0).contains(&color.a));
            }
            assert_ne!(pal.ally, pal.enemy);
        }
    }

    #[test]
    fn alpha_and_mix_helpers_clamp() {
        let c = with_alpha(CLASSIC.gold, 0.5);
        assert!((c.a - 0.5).abs() < 1e-6);
        let m = mix(
            Color::new(0.0, 0.0, 0.0, 1.0),
            Color::new(1.0, 1.0, 1.0, 1.0),
            2.0,
        );
        assert_eq!(m, Color::new(1.0, 1.0, 1.0, 1.0));
    }
}
