//! Piezas compartidas de la bandeja de dados (tirada de movimiento y tiradas
//! de combate/hechizo): cinemática pura, ciclo determinista de caras y dibujo
//! con sombra/rotación/rebote. No consume RNG de reglas ni `gen_range`.

use macroquad::prelude::*;

use super::assets::Assets;
use super::state::DiceFaceView;
use super::theme;

/// Duración por defecto de la animación de tirada (configurable en `UiState`).
pub const ROLL_SECONDS: f64 = 0.9;
/// Cada cuánto cambia la cara visible mientras el dado rueda.
pub const FACE_TICK: f64 = 0.07;
/// Duración del destello/pop al caer.
pub const LANDING_FLASH: f64 = 0.22;

/// Cinemática de un dado en la bandeja (unidades en píxeles del propio dado).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DieMotion {
    pub x_off: f32,
    pub y_off: f32,
    pub rotation: f32,
    pub scale: f32,
    pub shadow_scale: f32,
    pub shadow_alpha: f32,
    /// Altura normalizada 0..1 (0 = apoyado, 1 = punto más alto del salto).
    pub lift: f32,
}

impl DieMotion {
    pub fn rest() -> Self {
        Self {
            x_off: 0.0,
            y_off: 0.0,
            rotation: 0.0,
            scale: 1.0,
            shadow_scale: 1.0,
            shadow_alpha: 0.34,
            lift: 0.0,
        }
    }
}

/// Hash entero pequeño y determinista (sin RNG global) para ciclar caras.
fn hash_u32(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^ (x >> 16)
}

/// Altura de rebote con gravedad: tres saltos decrecientes dentro de 0..1.
fn bounce_height(phase: f32) -> f32 {
    let p = phase.clamp(0.0, 1.0);
    if p < 0.55 {
        let u = p / 0.55;
        0.36 * 4.0 * u * (1.0 - u)
    } else if p < 0.82 {
        let u = (p - 0.55) / 0.27;
        0.14 * 4.0 * u * (1.0 - u)
    } else {
        let u = (p - 0.82) / 0.18;
        0.045 * 4.0 * u * (1.0 - u)
    }
}

/// Movimiento de un dado durante la tirada. Con `reduce_motion` solo hay
/// cambio final (sin rebote, rotación ni pop).
pub fn die_motion(
    reduce_motion: bool,
    rolling: bool,
    landed: bool,
    now: f64,
    land_at: f64,
    duration: f64,
    index: usize,
) -> DieMotion {
    if reduce_motion || !rolling {
        return DieMotion::rest();
    }
    if !landed {
        let start = land_at - duration.max(0.0);
        let elapsed = (now - start).max(0.0) as f32;
        let p = if duration <= 0.0 {
            1.0
        } else {
            (elapsed / duration as f32).clamp(0.0, 1.0)
        };
        // Pequeño desfase por dado para que no salten todos a la vez.
        let phase = (p + index as f32 * 0.025).min(1.0);
        let height = bounce_height(phase);
        let lift = (height / 0.36).clamp(0.0, 1.0);
        let dir = if index.is_multiple_of(2) { 1.0 } else { -1.0 };
        let spin = dir * (1.0 - phase) * (1.0 - phase) * std::f32::consts::TAU * 1.25;
        let x_off =
            (phase * std::f32::consts::PI * 3.0 + index as f32 * 1.3).sin() * (1.0 - phase) * 0.10;
        return DieMotion {
            x_off,
            y_off: -height,
            rotation: spin,
            scale: 1.0 - 0.04 * lift,
            shadow_scale: 1.0 - 0.35 * lift,
            shadow_alpha: 0.34 * (1.0 - 0.55 * lift),
            lift,
        };
    }
    // Pop breve al aterrizar (asentamiento elástico).
    let age = (now - land_at).max(0.0) as f32;
    if age < LANDING_FLASH as f32 {
        let k = 1.0 - age / LANDING_FLASH as f32;
        return DieMotion {
            scale: 1.0 + 0.14 * k * k,
            shadow_scale: 1.0 + 0.08 * k,
            ..DieMotion::rest()
        };
    }
    DieMotion::rest()
}

/// Destello del resultado tras caer (0..1, 0 = apagado).
pub fn flash_factor(reduce_motion: bool, now: f64, land_at: f64) -> f32 {
    if reduce_motion {
        return 0.0;
    }
    let age = (now - land_at) as f32;
    if (0.0..LANDING_FLASH as f32).contains(&age) {
        1.0 - age / LANDING_FLASH as f32
    } else {
        0.0
    }
}

/// Cara visible mientras rueda, determinista por índice y tick (~70 ms).
/// No usa `gen_range`, así el resultado de reglas nunca cambia.
pub fn cycling_path(is_red: bool, index: usize, elapsed: f64) -> &'static str {
    let tick = (elapsed.max(0.0) / FACE_TICK).floor() as u32;
    let h = hash_u32((index as u32).wrapping_mul(31).wrapping_add(tick));
    if is_red {
        const RED: [&str; 6] = [
            "images/dice/red_1.png",
            "images/dice/red_2.png",
            "images/dice/red_3.png",
            "images/dice/red_4.png",
            "images/dice/red_5.png",
            "images/dice/red_6.png",
        ];
        RED[(h as usize) % RED.len()]
    } else {
        const COMBAT: [&str; 3] = [
            "images/dice/skull.png",
            "images/dice/white_shield.png",
            "images/dice/black_shield.png",
        ];
        COMBAT[(h as usize) % COMBAT.len()]
    }
}

/// Recuento de calaveras, escudos blancos y escudos negros de las caras
/// realmente tiradas (solo se enseña tras caer los dados).
pub fn combat_counts(faces: &[DiceFaceView], faces2: &[DiceFaceView]) -> (u8, u8, u8) {
    use crate::dice::DiceFace;
    let mut skulls = 0u8;
    let mut white = 0u8;
    let mut black = 0u8;
    for face in faces.iter().chain(faces2.iter()) {
        if let DiceFaceView::Combat(f) = face {
            match f {
                DiceFace::Skull => skulls += 1,
                DiceFace::WhiteShield => white += 1,
                DiceFace::BlackShield => black += 1,
            }
        }
    }
    (skulls, white, black)
}

/// Letrero compacto de recuento (vacío si no hay dados de combate tirados).
pub fn counts_label(faces: &[DiceFaceView], faces2: &[DiceFaceView]) -> Option<String> {
    let (skulls, white, black) = combat_counts(faces, faces2);
    if skulls + white + black == 0 {
        return None;
    }
    let mut parts = Vec::new();
    if skulls > 0 {
        parts.push(format!("Calaveras {skulls}"));
    }
    if white > 0 {
        parts.push(format!("Escudos blancos {white}"));
    }
    if black > 0 {
        parts.push(format!("Escudos negros {black}"));
    }
    Some(parts.join(" · "))
}

fn rotated_quad(cx: f32, cy: f32, hw: f32, hh: f32, rot: f32, color: Color) {
    let (s, c) = rot.sin_cos();
    let pt = |x: f32, y: f32| vec2(cx + x * c - y * s, cy + x * s + y * c);
    let a = pt(-hw, -hh);
    let b = pt(hw, -hh);
    let d = pt(hw, hh);
    let e = pt(-hw, hh);
    draw_triangle(a, b, d, color);
    draw_triangle(a, d, e, color);
}

/// Dibuja un dado con sombra de salto, marco, rotación, pop y destello.
pub fn draw_die(
    assets: &Assets,
    path: &str,
    x: f32,
    y: f32,
    size: f32,
    motion: &DieMotion,
    flash: f32,
) {
    let pal = theme::active();
    let s = size * motion.scale;
    let cx = x + size / 2.0 + motion.x_off * size;
    let cy = y + size / 2.0 + motion.y_off * size;
    // Sombra proyectada en el plano de la bandeja (se encoge con el salto).
    draw_ellipse(
        x + size / 2.0 + motion.x_off * size * 0.5,
        y + size * 1.02,
        size * 0.36 * motion.shadow_scale,
        size * 0.12 * motion.shadow_scale,
        0.0,
        theme::with_alpha(pal.void, motion.shadow_alpha),
    );
    // Marco dorado + base oscura (rotan con el dado).
    rotated_quad(
        cx,
        cy,
        s / 2.0 + 2.0,
        s / 2.0 + 2.0,
        motion.rotation,
        theme::with_alpha(pal.gold, 0.72),
    );
    rotated_quad(
        cx,
        cy,
        s / 2.0 + 1.0,
        s / 2.0 + 1.0,
        motion.rotation,
        pal.wood_dark,
    );
    if let Some(tex) = assets.get(path) {
        draw_texture_ex(
            &tex,
            cx - s / 2.0,
            cy - s / 2.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(s, s)),
                rotation: motion.rotation,
                pivot: Some(vec2(cx, cy)),
                ..Default::default()
            },
        );
    } else {
        rotated_quad(cx, cy, s / 2.0, s / 2.0, motion.rotation, pal.parchment);
        rotated_quad(
            cx,
            cy,
            s / 2.0 - 1.0,
            s / 2.0 - 1.0,
            motion.rotation,
            pal.parchment_shade,
        );
    }
    if s > 1.0 {
        rotated_quad(
            cx,
            cy - s / 2.0 + 3.2,
            (s - 6.0) / 2.0,
            0.6,
            motion.rotation,
            theme::with_alpha(pal.text, 0.16),
        );
    }
    // Destello del resultado al caer.
    if flash > 0.01 {
        let grow = 3.0 + (1.0 - flash) * 5.0;
        let c = theme::with_alpha(pal.gold_hi, flash * 0.85);
        let (sn, cs) = motion.rotation.sin_cos();
        let hw = s / 2.0 + grow;
        let corners = [(-hw, -hw), (hw, -hw), (hw, hw), (-hw, hw)];
        for i in 0..4 {
            let (ax, ay) = corners[i];
            let (bx, by) = corners[(i + 1) % 4];
            let a = vec2(cx + ax * cs - ay * sn, cy + ax * sn + ay * cs);
            let b = vec2(cx + bx * cs - by * sn, cy + bx * sn + by * cs);
            draw_line(a.x, a.y, b.x, b.y, 2.0, c);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cinematic_motion_is_rest_with_reduce_motion() {
        let m = die_motion(true, true, false, 0.1, 0.9, 0.9, 0);
        assert_eq!(m, DieMotion::rest());
        let m = die_motion(true, true, true, 1.0, 0.9, 0.9, 0);
        assert_eq!(m, DieMotion::rest());
        assert_eq!(flash_factor(true, 0.95, 0.9), 0.0);
    }

    #[test]
    fn rolling_die_jumps_and_lands_with_pop() {
        // A mitad de tirada el dado está en el aire y su sombra se encoge.
        let mid = die_motion(false, true, false, 0.25, 0.9, 0.9, 0);
        assert!(mid.lift > 0.5);
        assert!(mid.y_off < 0.0);
        assert!(mid.shadow_scale < 1.0);
        assert!(mid.rotation.abs() > 0.1);
        // Justo al caer hace un pop y luego vuelve al reposo.
        let pop = die_motion(false, true, true, 0.91, 0.9, 0.9, 0);
        assert!(pop.scale > 1.0);
        let rest = die_motion(false, true, true, 1.5, 0.9, 0.9, 0);
        assert_eq!(rest, DieMotion::rest());
        // La fase final del salto vuelve al suelo.
        assert_eq!(bounce_height(1.0), 0.0);
    }

    #[test]
    fn face_cycle_is_deterministic_and_changes_over_ticks() {
        let a = cycling_path(true, 0, 0.0);
        let b = cycling_path(true, 0, 0.0);
        assert_eq!(a, b, "mismo índice y tiempo => misma cara");
        let mut seen = std::collections::HashSet::new();
        for k in 0..20 {
            seen.insert(cycling_path(true, 1, k as f64 * FACE_TICK));
        }
        assert!(seen.len() > 1, "la cara debe cambiar mientras rueda");
        // Todas las rutas cicladas son de dados conocidos.
        for k in 0..30 {
            let p = cycling_path(false, k, k as f64 * FACE_TICK);
            assert!(p.starts_with("images/dice/"));
        }
    }

    #[test]
    fn combat_counts_only_real_combat_faces() {
        use crate::dice::DiceFace;
        let faces = vec![
            DiceFaceView::Combat(DiceFace::Skull),
            DiceFaceView::Combat(DiceFace::Skull),
            DiceFaceView::Combat(DiceFace::WhiteShield),
        ];
        let faces2 = vec![DiceFaceView::Combat(DiceFace::BlackShield)];
        assert_eq!(combat_counts(&faces, &faces2), (2, 1, 1));
        assert_eq!(
            counts_label(&faces, &faces2).as_deref(),
            Some("Calaveras 2 · Escudos blancos 1 · Escudos negros 1")
        );
        let red = vec![DiceFaceView::Red(4)];
        assert_eq!(counts_label(&red, &[]), None);
    }

    #[test]
    fn flash_fades_after_landing() {
        assert_eq!(flash_factor(false, 0.9, 0.9), 1.0);
        let mid = flash_factor(false, 0.9 + LANDING_FLASH / 2.0, 0.9);
        assert!((mid - 0.5).abs() < 0.01);
        assert_eq!(flash_factor(false, 5.0, 0.9), 0.0);
    }
}
