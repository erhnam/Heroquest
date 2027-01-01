//! Pantallas de inicio (menú principal, navegador de misiones y selección de
//! héroes), dibujadas a mano para tener un aspecto más de juego que de texto.

use crate::entity::hero::HERO_ARCHETYPES;
use macroquad::prelude::*;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};

use super::assets::{Assets, draw_fit, hero_icon};
use super::ui::{self, ButtonKind};

pub const BG: Color = super::theme::BG;
pub const PANEL: Color = super::theme::PANEL;
pub const PANEL_HOVER: Color = super::theme::PANEL_HOVER;
pub const GOLD: Color = super::theme::GOLD;
pub const MUTED: Color = super::theme::MUTED;
pub const EDGE: Color = super::theme::EDGE;

/// Escala global del texto de interfaz (1.0 = normal). Se guarda en las
/// opciones de accesibilidad y se aplica a los helpers de texto.
static FONT_SCALE: AtomicU32 = AtomicU32::new(0x3F80_0000); // f32 1.0
static DISPLAY_FONT: OnceLock<Font> = OnceLock::new();

/// Fuente de titulares (serif) cargada al arrancar; si falta se usa la de cuerpo.
pub fn set_display_font(font: Font) {
    let _ = DISPLAY_FONT.set(font);
}

fn display_centered(s: &str, cx: f32, y: f32, size: f32, color: Color) {
    let size = scaled(size);
    let font = DISPLAY_FONT.get();
    let px = size.round().max(1.0) as u16;
    let d = measure_text(s, font, px, 1.0);
    draw_text_ex(
        s,
        cx - d.width / 2.0,
        y,
        TextParams {
            font,
            font_size: px,
            font_scale: 1.0,
            color,
            ..Default::default()
        },
    );
}

pub fn set_font_scale(scale: f32) {
    FONT_SCALE.store(scale.clamp(0.8, 1.6).to_bits(), Ordering::Relaxed);
}

pub fn font_scale() -> f32 {
    f32::from_bits(FONT_SCALE.load(Ordering::Relaxed))
}

pub fn scaled(size: f32) -> f32 {
    (size * font_scale()).max(1.0)
}

pub fn text(s: &str, x: f32, y: f32, size: f32, color: Color) {
    draw_text(s, x, y, scaled(size), color);
}

pub fn text_centered(s: &str, cx: f32, y: f32, size: f32, color: Color) {
    let size = scaled(size);
    let d = measure_text(s, None, size as u16, 1.0);
    draw_text(s, cx - d.width / 2.0, y, size, color);
}

/// Corta un texto a un ancho con puntos suspensivos.
pub fn ellipsis(s: &str, max_w: f32, size: u16) -> String {
    let size = scaled(size as f32).round() as u16;
    if measure_text(s, None, size, 1.0).width <= max_w {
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

fn point_in(r: Rect, p: Vec2) -> bool {
    p.x >= r.x && p.x <= r.x + r.w && p.y >= r.y && p.y <= r.y + r.h
}

/// Desplaza una lista con rueda o arrastrando la barra vertical.
fn scroll_list(
    scroll: &mut usize,
    dragging: &mut bool,
    total: usize,
    visible: usize,
    track: Rect,
    mp: Vec2,
    clicked: bool,
) {
    if visible == 0 || total <= visible {
        *scroll = 0;
        *dragging = false;
        return;
    }
    let max_scroll = total - visible;
    let wheel = mouse_wheel().1;
    if wheel > 0.01 {
        *scroll = scroll.saturating_sub(1);
    } else if wheel < -0.01 {
        *scroll = (*scroll + 1).min(max_scroll);
    }
    if clicked && point_in(track, mp) {
        *dragging = true;
    }
    if !is_mouse_button_down(MouseButton::Left) {
        *dragging = false;
    }
    if *dragging {
        let t = ((mp.y - track.y) / track.h.max(1.0)).clamp(0.0, 1.0);
        *scroll = (t * max_scroll as f32).round() as usize;
    }
    *scroll = (*scroll).min(max_scroll);
}

/// Dibuja la barra vertical de una lista desplazable.
fn draw_scrollbar(scroll: usize, total: usize, visible: usize, track: Rect) {
    if total <= visible || visible == 0 {
        return;
    }
    draw_rectangle(
        track.x,
        track.y,
        track.w,
        track.h,
        super::theme::active().track,
    );
    draw_rectangle_lines(
        track.x,
        track.y,
        track.w,
        track.h,
        1.0,
        super::theme::active().bronze,
    );
    let max_scroll = total - visible;
    let thumb_h = (track.h * visible as f32 / total as f32)
        .max(28.0)
        .min(track.h);
    let thumb_y = if max_scroll == 0 {
        track.y
    } else {
        track.y + (scroll.min(max_scroll) as f32 / max_scroll as f32) * (track.h - thumb_h)
    };
    draw_rectangle(
        track.x + 1.0,
        thumb_y,
        track.w - 2.0,
        thumb_h,
        super::theme::active().gold,
    );
    draw_rectangle_lines(
        track.x + 1.0,
        thumb_y,
        track.w - 2.0,
        thumb_h,
        1.0,
        super::theme::active().gold_hi,
    );
}

/// Mantiene visible la fila seleccionada con teclado.
fn ensure_visible(index: usize, scroll: &mut usize, visible: usize) {
    if visible == 0 {
        return;
    }
    if index < *scroll {
        *scroll = index;
    } else if index >= *scroll + visible {
        *scroll = index + 1 - visible;
    }
}

/// Panel con hover/selección, reutilizable por otros modales.
pub fn panel_public(r: Rect, hovered: bool, selected: bool) {
    panel(r, hovered, selected);
}

fn panel(r: Rect, hovered: bool, selected: bool) {
    super::ui::panel_public(r, hovered, selected);
}

/// Fondo común de las pantallas de inicio: mesa oscura (si hay tablero
/// cargado), scrim y viñeta suave. Si falta la textura queda la mesa lisa.
fn backdrop(assets: &Assets, w: f32, h: f32) {
    let pal = super::theme::active();
    draw_rectangle(0.0, 0.0, w, h, pal.void);
    if let Some(tex) = assets.get("images/Tiles/Tablero.png") {
        let (tw, th) = (tex.width(), tex.height());
        if tw > 0.0 && th > 0.0 {
            let scale = (w / tw).max(h / th);
            let (dw, dh) = (tw * scale, th * scale);
            draw_texture_ex(
                &tex,
                (w - dw) / 2.0,
                (h - dh) / 2.0,
                super::theme::with_alpha(super::theme::active().wall, 1.0),
                DrawTextureParams {
                    dest_size: Some(vec2(dw, dh)),
                    ..Default::default()
                },
            );
        }
    }
    // Scrim cálido para que el texto y los paneles siempre destaquen.
    draw_rectangle(
        0.0,
        0.0,
        w,
        h,
        super::theme::with_alpha(super::theme::active().void, 0.66),
    );
    // Viñeta: anillos concéntricos oscuros hacia los bordes.
    let ring = 14.0;
    for i in 0..8 {
        let k = i as f32;
        let alpha = 0.055 * (1.0 - k / 8.0);
        let shade = super::theme::with_alpha(super::theme::active().void, alpha);
        draw_rectangle(k * ring, k * ring, w - 2.0 * k * ring, ring, shade);
        draw_rectangle(
            k * ring,
            h - (k + 1.0) * ring,
            w - 2.0 * k * ring,
            ring,
            shade,
        );
        draw_rectangle(k * ring, k * ring, ring, h - 2.0 * k * ring, shade);
        draw_rectangle(
            w - (k + 1.0) * ring,
            k * ring,
            ring,
            h - 2.0 * k * ring,
            shade,
        );
    }
}

/// Recorte proporcional `cover` para una imagen `tw×th` en una ventana
/// `w×h`, anclado arriba y centrado en horizontal para no cortar el logo.
/// Devuelve el rectángulo de origen en píxeles de textura.
fn cover_source_rect(tw: f32, th: f32, w: f32, h: f32) -> Rect {
    let src_aspect = tw / th;
    let dst_aspect = w / h;
    if dst_aspect >= src_aspect {
        // Ventana más apaisada: conservamos todo el ancho y recortamos abajo.
        let sh = (tw / dst_aspect).clamp(1.0, th);
        Rect::new(0.0, 0.0, tw, sh)
    } else {
        // Ventana más alta: conservamos todo el alto y recortamos a los lados.
        let sw = (th * dst_aspect).clamp(1.0, tw);
        Rect::new((tw - sw) / 2.0, 0.0, sw, th)
    }
}

/// Imagen de portada oficial como único fondo del menú principal: cubre
/// toda la ventana con recorte proporcional (sin deformar), alineada arriba
/// para no cortar el logo. Se usa la copia PNG de `images/portada.jpg`
/// porque Macroquad solo decodifica PNG/TGA.
fn cover_backdrop(assets: &Assets, w: f32, h: f32) -> bool {
    let Some(tex) = assets
        .get("images/portada.png")
        .or_else(|| assets.get("images/portada.jpg"))
    else {
        backdrop(assets, w, h);
        return false;
    };
    let (tw, th) = (tex.width(), tex.height());
    if tw <= 0.0 || th <= 0.0 || w <= 0.0 || h <= 0.0 {
        backdrop(assets, w, h);
        return false;
    }
    let source = cover_source_rect(tw, th, w, h);
    draw_texture_ex(
        &tex,
        0.0,
        0.0,
        Color::new(0.98, 0.95, 0.92, 1.0),
        DrawTextureParams {
            dest_size: Some(vec2(w, h)),
            source: Some(source),
            ..Default::default()
        },
    );
    // Scrim muy suave para mantener legibles los paneles del menú.
    draw_rectangle(
        0.0,
        0.0,
        w,
        h,
        super::theme::with_alpha(super::theme::CLASSIC.void, 0.10),
    );
    true
}

/// Banda inferior con la ayuda de teclado.
fn footer_bar(s: &str, w: f32, h: f32, size: f32) {
    let pal = super::theme::active();
    let band = 38.0;
    draw_rectangle(
        0.0,
        h - band,
        w,
        band,
        super::theme::with_alpha(pal.void, 0.82),
    );
    draw_rectangle(
        0.0,
        h - band,
        w,
        1.5,
        super::theme::with_alpha(pal.bronze, 0.85),
    );
    text_centered(s, w / 2.0, h - 12.0, size, pal.parchment_shade);
}

/// Placa numerada pequeña para las listas.
fn number_badge(r: Rect, n: usize, active: bool) {
    let pal = super::theme::active();
    let fill = if active {
        super::theme::mix(pal.wood, pal.bronze, 0.65)
    } else {
        super::theme::with_alpha(pal.panel, 0.92)
    };
    ui::beveled_panel(r, fill, if active { pal.gold } else { pal.bronze }, false);
    text_centered(
        &format!("{n}"),
        r.x + r.w / 2.0,
        r.y + r.h * 0.5 + scaled(8.0),
        22.0,
        if active { pal.gold_hi } else { pal.text_muted },
    );
}

/// Título grande con sombra y adornos laterales de bronce.
fn title(s: &str, cx: f32, y: f32, size: f32) {
    let pal = super::theme::active();
    let px = scaled(size);
    let d = measure_text(s, DISPLAY_FONT.get(), px.round() as u16, 1.0);
    let half = d.width / 2.0;
    let ornament = 72.0;
    if cx - half - ornament - 26.0 > 10.0 {
        let ly = y - px * 0.32;
        let left_end = cx - half - 18.0;
        let right_start = cx + half + 18.0;
        draw_line(left_end, ly, left_end - ornament, ly, 2.0, pal.bronze);
        draw_line(right_start, ly, right_start + ornament, ly, 2.0, pal.bronze);
        draw_line(
            left_end,
            ly + 3.0,
            left_end - ornament * 0.6,
            ly + 3.0,
            1.0,
            super::theme::with_alpha(pal.gold, 0.55),
        );
        draw_line(
            right_start,
            ly + 3.0,
            right_start + ornament * 0.6,
            ly + 3.0,
            1.0,
            super::theme::with_alpha(pal.gold, 0.55),
        );
        let dot = 5.0;
        draw_rectangle(
            left_end - ornament - dot / 2.0,
            ly - dot / 2.0,
            dot,
            dot,
            pal.gold,
        );
        draw_rectangle(
            right_start + ornament - dot / 2.0,
            ly - dot / 2.0,
            dot,
            dot,
            pal.gold,
        );
    }
    display_centered(
        s,
        cx + 3.0,
        y + 3.0,
        size,
        super::theme::with_alpha(super::theme::active().void, 0.7),
    );
    display_centered(s, cx, y, size, super::theme::active().gold_hi);
}

// ---------------------------------------------------------------------------
// Menú principal
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StartChoice {
    Profiles,
    Campaigns,
    Missions,
    Load,
    Editor,
    Quit,
}

pub struct StartMenu {
    pub index: usize,
    pub has_save: bool,
    pub has_profiles: bool,
    /// Estado de pantalla completa (se alterna con F11).
    pub fullscreen: bool,
}

struct MenuOption {
    label: &'static str,
    hint: &'static str,
    choice: StartChoice,
}

fn options(has_save: bool, has_profiles: bool) -> Vec<MenuOption> {
    let mut v = Vec::new();
    if has_profiles {
        v.push(MenuOption {
            label: "Grupos",
            hint: "Continúa un grupo guardado o gestiona tus perfiles",
            choice: StartChoice::Profiles,
        });
    }
    v.extend([
        MenuOption {
            label: "Nueva partida",
            hint: "Base y expansiones · crea un grupo nuevo",
            choice: StartChoice::Campaigns,
        },
        MenuOption {
            label: "Misiones",
            hint: "Elige una expansión y una misión concreta (sin perfil)",
            choice: StartChoice::Missions,
        },
    ]);
    if has_save {
        v.push(MenuOption {
            label: "Cargar partida",
            hint: "Solo si la guardaste tú (F5)",
            choice: StartChoice::Load,
        });
    }
    v.push(MenuOption {
        label: "Editor de Misiones",
        hint: "Crea una misión nueva o edita cualquiera guardada",
        choice: StartChoice::Editor,
    });
    v.push(MenuOption {
        label: "Salir",
        hint: "Cierra el juego",
        choice: StartChoice::Quit,
    });
    v
}

// ---------------------------------------------------------------------------
// Perfiles de grupo
// ---------------------------------------------------------------------------

pub struct ProfilePicker {
    pub index: usize,
    /// Perfil pendiente de confirmar borrado.
    pub confirm: Option<String>,
    /// (ruta, nombre en edición) mientras se renombra un grupo.
    pub rename: Option<(String, String)>,
}

pub enum ProfileChoice {
    Continue(String),
    Delete(String),
    NewGroup,
    Back,
}

pub fn draw_profiles(p: &mut ProfilePicker, assets: &Assets) -> Option<ProfileChoice> {
    let pal = super::theme::active();
    let (w, h) = (screen_width(), screen_height());
    backdrop(assets, w, h);
    title("GRUPOS", w / 2.0, h * 0.10, 48.0);
    text_centered(
        "Continúa por donde ibas o crea un grupo nuevo",
        w / 2.0,
        h * 0.10 + 28.0,
        18.0,
        pal.parchment_shade,
    );
    // Renombrado: campo de texto modal.
    if let Some((path, mut name)) = p.rename.clone() {
        let area = modal_frame("Renombrar grupo", 560.0, 220.0);
        text(
            "Nombre del grupo:",
            area.x + 8.0,
            area.y + 20.0,
            17.0,
            pal.text_muted,
        );
        let field = Rect::new(area.x, area.y + 34.0, area.w, 42.0);
        ui::beveled_panel(
            field,
            super::theme::with_alpha(pal.panel, 1.0),
            pal.gold,
            true,
        );
        text(
            &format!("{name}_"),
            field.x + 12.0,
            field.y + 28.0,
            24.0,
            pal.text,
        );
        if let Some(ch) = get_char_pressed()
            && !ch.is_control()
            && name.chars().count() < 28
        {
            name.push(ch);
        }
        if is_key_pressed(KeyCode::Backspace) {
            name.pop();
        }
        text_centered(
            "Enter guardar · Esc cancelar",
            area.x + area.w / 2.0,
            area.y + area.h - 10.0,
            14.0,
            pal.text_muted,
        );
        if is_key_pressed(KeyCode::Enter) && !name.trim().is_empty() {
            if let Err(err) = crate::game::profile::rename_profile(&path, name.trim()) {
                eprintln!("No se pudo renombrar: {err}");
            }
            p.rename = None;
            p.index = 0;
            return None;
        }
        if is_key_pressed(KeyCode::Escape) {
            p.rename = None;
        }
        p.rename = Some((path, name));
        return None;
    }
    let profiles = crate::game::profile::list_profiles();
    if p.index >= profiles.len() {
        p.index = profiles.len().saturating_sub(1);
    }
    let area_w = (w - 80.0).min(860.0);
    let x = (w - area_w) / 2.0;
    let row_h = 74.0;
    let y0 = (h * 0.10 + 70.0).max(120.0);
    let mouse = mouse_position();
    let mp = vec2(mouse.0, mouse.1);
    let clicked = is_mouse_button_pressed(MouseButton::Left);
    let mut chosen = None;
    if profiles.is_empty() {
        text_centered(
            "Todavía no hay grupos. Crea uno desde «Nueva partida».",
            w / 2.0,
            y0 + 40.0,
            20.0,
            pal.text_muted,
        );
    }
    for (i, prof) in profiles.iter().enumerate() {
        let r = Rect::new(x, y0 + i as f32 * (row_h + 10.0), area_w, row_h);
        let hover = point_in(r, mp);
        panel(r, hover, i == p.index);
        text(
            &ellipsis(&prof.name, area_w - 150.0, 26),
            r.x + 20.0,
            r.y + 30.0,
            26.0,
            if hover || i == p.index {
                pal.gold
            } else {
                WHITE
            },
        );
        let campaign = crate::game::profile::campaign_label(&prof.campaign);
        text(
            &ellipsis(
                &format!(
                    "{} · misión {}/{}",
                    campaign,
                    prof.mission_index + 1,
                    prof.mission_total.max(1)
                ),
                area_w - 150.0,
                16,
            ),
            r.x + 20.0,
            r.y + 54.0,
            16.0,
            pal.text_muted,
        );
        let heroes = prof
            .heroes
            .iter()
            .map(|(n, b, m)| format!("{n} {b}/{m}"))
            .collect::<Vec<_>>()
            .join(" · ");
        text(
            &ellipsis(&heroes, area_w - 320.0, 15),
            r.x + 300.0,
            r.y + 44.0,
            15.0,
            WHITE,
        );
        if hover && clicked {
            p.index = i;
            chosen = Some(ProfileChoice::Continue(prof.path.clone()));
        }
        let del = Rect::new(r.x + area_w - 110.0, r.y + 18.0, 92.0, 38.0);
        let del_hover = point_in(del, mp);
        let confirming = p.confirm.as_deref() == Some(prof.path.as_str());
        let del_label = if confirming {
            "¿Seguro?"
        } else {
            "Borrar (D)"
        };
        if ui::button(
            del,
            del_label,
            ButtonKind::Danger,
            del_hover,
            confirming,
            true,
            clicked,
        ) {
            if confirming {
                chosen = Some(ProfileChoice::Delete(prof.path.clone()));
            } else {
                p.confirm = Some(prof.path.clone());
            }
        }
    }
    if let Some(path) = profiles.get(p.index).map(|s| s.path.clone()) {
        if is_key_pressed(KeyCode::Up) && p.index > 0 {
            p.index -= 1;
        }
        if is_key_pressed(KeyCode::Down) && p.index + 1 < profiles.len() {
            p.index += 1;
        }
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
            chosen = Some(ProfileChoice::Continue(path.clone()));
        }
        if is_key_pressed(KeyCode::D) {
            if p.confirm.as_deref() == Some(path.as_str()) {
                chosen = Some(ProfileChoice::Delete(path));
            } else {
                p.confirm = Some(path);
            }
        }
        if is_key_pressed(KeyCode::R)
            && let Some(prof) = profiles.get(p.index)
        {
            p.rename = Some((prof.path.clone(), prof.name.clone()));
        }
    }
    if is_key_pressed(KeyCode::N) {
        chosen = Some(ProfileChoice::NewGroup);
    }
    if is_key_pressed(KeyCode::Escape) {
        chosen = Some(ProfileChoice::Back);
    }
    if let Some(icon) = hero_icon("Barbarian") {
        let frame = Rect::new(w - 204.0, h - 204.0, 178.0, 178.0);
        ui::beveled_panel(
            frame,
            super::theme::with_alpha(pal.panel, 0.9),
            pal.bronze,
            false,
        );
        draw_fit(assets, icon, w - 190.0, h - 190.0, 150.0, 150.0);
    }
    footer_bar(
        "↑ ↓ elegir · Enter continuar · R renombrar · D borrar · N grupo nuevo · Esc volver",
        w,
        h,
        15.0,
    );
    chosen
}

// ---------------------------------------------------------------------------
// Selector de campaña
// ---------------------------------------------------------------------------

pub struct CampaignPicker {
    pub index: usize,
    /// Primera fila visible de la lista (scroll).
    pub scroll: usize,
    /// Arrastrando la barra de scroll con el ratón.
    pub dragging_scroll: bool,
    /// `true` cuando se llega desde «Misiones» (elección de misión suelta);
    /// `false` desde «Nueva partida» (campaña con grupo nuevo).
    pub for_missions: bool,
}

pub enum CampaignChoice {
    Pick(String),
    Back,
}

struct CampaignInfo {
    key: String,
    title: String,
    hint: String,
}

/// Descubre campañas por carpetas: `maps/<clave>/mision*.txt`. Las
/// expansiones futuras aparecen solas, sin tocar el menú ni el motor.
fn discover_campaigns(include_custom: bool) -> Vec<CampaignInfo> {
    let mut dirs = vec![
        std::path::PathBuf::from("maps"),
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("maps"),
    ];
    dirs.dedup();
    let mut found: Vec<(String, usize)> = Vec::new();
    let mut has_short = false;
    let mut custom_names: std::collections::HashSet<String> = std::collections::HashSet::new();
    for dir in &dirs {
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if path.is_dir() {
                let count = std::fs::read_dir(&path)
                    .map(|sub| {
                        sub.flatten()
                            .filter(|e| {
                                e.file_name().to_str().is_some_and(|n| {
                                    n.to_ascii_lowercase().starts_with("mision")
                                        && n.ends_with(".txt")
                                })
                            })
                            .count()
                    })
                    .unwrap_or(0);
                if count > 0 && !found.iter().any(|(k, _)| k == name) {
                    found.push((name.to_string(), count));
                }
            } else if name.starts_with('_') {
                continue;
            } else if name.starts_with("level") && name.ends_with(".txt") {
                has_short = true;
            } else if name.ends_with(".txt")
                && crate::game::profile::is_custom_mission_path(&format!("maps/{name}"))
            {
                custom_names.insert(name.to_string());
            }
        }
    }
    found.sort_by(|a, b| {
        crate::game::profile::campaign_rank(&a.0)
            .cmp(&crate::game::profile::campaign_rank(&b.0))
            .then(a.0.cmp(&b.0))
    });
    let mut out: Vec<CampaignInfo> = found
        .into_iter()
        .map(|(key, count)| {
            let meta = crate::map::campaign::load_meta(&key);
            let title = crate::game::profile::campaign_label(&key);
            let hint = meta
                .as_ref()
                .map(|m| m.description.trim())
                .filter(|desc| !desc.is_empty())
                .map(|desc| {
                    let first = desc.lines().next().unwrap_or(desc).trim();
                    format!("{count} misiones · {}", ellipsis(first, 320.0, 14))
                })
                .unwrap_or_else(|| format!("{count} misiones · campaña"));
            CampaignInfo { title, hint, key }
        })
        .collect();
    if has_short {
        out.push(CampaignInfo {
            key: "short".to_string(),
            title: "Campaña corta".to_string(),
            hint: "3 misiones de ejemplo".to_string(),
        });
    }
    if include_custom && !custom_names.is_empty() {
        out.push(CampaignInfo {
            key: "custom".to_string(),
            title: "Misiones personalizadas".to_string(),
            hint: format!("{} misiones creadas", custom_names.len()),
        });
    }
    out
}

/// Lista ordenada de misiones de una campaña (descubierta o corta).
pub fn campaign_missions(key: &str) -> Vec<String> {
    if key == "short" {
        return crate::game::CAMPAIGN
            .iter()
            .filter(|path| std::path::Path::new(path).is_file())
            .map(|s| s.to_string())
            .collect();
    }
    if key == "custom" {
        let mut dirs = vec![
            std::path::PathBuf::from("maps"),
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("maps"),
        ];
        dirs.dedup();
        let mut names: Vec<String> = Vec::new();
        for dir in dirs {
            let Ok(entries) = std::fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.is_file() {
                    continue;
                }
                let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                    continue;
                };
                if name.starts_with('_') || !name.ends_with(".txt") {
                    continue;
                }
                let rel = format!("maps/{name}");
                if crate::game::profile::is_custom_mission_path(&rel)
                    && !names.iter().any(|n| n == &rel)
                {
                    names.push(rel);
                }
            }
        }
        names.sort();
        return names;
    }
    let mut dirs = vec![
        std::path::PathBuf::from("maps").join(key),
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("maps")
            .join(key),
    ];
    dirs.dedup();
    for dir in dirs {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        let mut files: Vec<(usize, String)> = entries
            .flatten()
            .filter_map(|e| {
                let path = e.path();
                let name = path.file_name()?.to_str()?.to_string();
                if path.extension().and_then(|e| e.to_str()) != Some("txt") {
                    return None;
                }
                let n = crate::map::campaign::mission_number_from_name(&name);
                if n == 0 {
                    return None;
                }
                Some((n as usize, name))
            })
            .collect();
        if files.is_empty() {
            continue;
        }
        files.sort();
        return files
            .into_iter()
            .map(|(_, name)| format!("maps/{key}/{name}"))
            .collect();
    }
    Vec::new()
}

pub fn draw_campaigns(p: &mut CampaignPicker, assets: &Assets) -> Option<CampaignChoice> {
    let pal = super::theme::active();
    let (w, h) = (screen_width(), screen_height());
    backdrop(assets, w, h);
    if p.for_missions {
        title("CAMPAÑAS Y EXPANSIONES", w / 2.0, 70.0, 44.0);
        text_centered(
            "Elige una expansión y después la misión que quieres jugar",
            w / 2.0,
            102.0,
            17.0,
            pal.parchment_shade,
        );
    } else {
        title("CAMPAÑAS", w / 2.0, 70.0, 44.0);
        text_centered(
            "Elige una campaña y después la misión por la que empezar",
            w / 2.0,
            102.0,
            17.0,
            pal.parchment_shade,
        );
    }
    let campaigns = discover_campaigns(p.for_missions);
    if p.index >= campaigns.len() {
        p.index = 0;
    }
    let card_w = (w - 80.0).min(620.0);
    let card_h = 58.0;
    let gap = 10.0;
    let total = campaigns.len() as f32 * (card_h + gap) - gap;
    let top = 116.0;
    let bottom = (h - 48.0).max(top + card_h);
    let view_h = (bottom - top).max(card_h);
    let visible = (((view_h + gap) / (card_h + gap)).floor() as usize).max(1);
    let list_h = visible as f32 * (card_h + gap) - gap;
    let y0 = if campaigns.len() <= visible {
        ((h - total) * 0.5 + 20.0).clamp(top, (bottom - total).max(top))
    } else {
        top
    };
    let list_x = (w - card_w) / 2.0;
    let track = Rect::new(list_x + card_w + 8.0, y0, 10.0, list_h.min(view_h));
    let mouse = mouse_position();
    let mp = vec2(mouse.0, mouse.1);
    let clicked = is_mouse_button_pressed(MouseButton::Left);
    let over_scroll = point_in(track, mp);
    scroll_list(
        &mut p.scroll,
        &mut p.dragging_scroll,
        campaigns.len(),
        visible,
        track,
        mp,
        clicked,
    );
    let mut chosen = None;
    for slot in 0..visible {
        let i = p.scroll + slot;
        let Some(campaign) = campaigns.get(i) else {
            break;
        };
        let r = Rect::new(list_x, y0 + slot as f32 * (card_h + gap), card_w, card_h);
        let hovered = point_in(r, mp) && !over_scroll && !p.dragging_scroll;
        let selected = i == p.index;
        panel(r, hovered, selected);
        if selected {
            draw_rectangle(r.x, r.y + 6.0, 4.0, r.h - 12.0, pal.gold);
        }
        let badge = Rect::new(r.x + 12.0, r.y + (r.h - 34.0) / 2.0, 34.0, 34.0);
        number_badge(badge, i + 1, hovered || selected);
        let text_x = r.x + 58.0;
        let text_w = (r.w - 58.0 - 14.0).max(40.0);
        text(
            &ellipsis(&campaign.title, text_w, 24),
            text_x,
            r.y + 26.0,
            24.0,
            if selected || hovered {
                pal.gold_hi
            } else {
                pal.text
            },
        );
        text(
            &ellipsis(&campaign.hint, text_w, 14),
            text_x,
            r.y + 47.0,
            14.0,
            pal.text_muted,
        );
        if hovered && clicked {
            chosen = Some(CampaignChoice::Pick(campaign.key.clone()));
        }
    }
    draw_scrollbar(p.scroll, campaigns.len(), visible, track);
    footer_bar(
        "↑ ↓ elegir   ·   rueda/barra para desplazar   ·   1-6 directo   ·   Enter aceptar   ·   Esc volver",
        w,
        h,
        15.0,
    );
    let mut moved_index = false;
    if is_key_pressed(KeyCode::Up) && p.index > 0 {
        p.index -= 1;
        moved_index = true;
    }
    if is_key_pressed(KeyCode::Down) && p.index + 1 < campaigns.len() {
        p.index += 1;
        moved_index = true;
    }
    if is_key_pressed(KeyCode::PageUp) {
        p.index = p.index.saturating_sub(visible);
        moved_index = true;
    }
    if is_key_pressed(KeyCode::PageDown) {
        p.index = (p.index + visible).min(campaigns.len().saturating_sub(1));
        moved_index = true;
    }
    if is_key_pressed(KeyCode::Home) {
        p.index = 0;
        moved_index = true;
    }
    if is_key_pressed(KeyCode::End) {
        p.index = campaigns.len().saturating_sub(1);
        moved_index = true;
    }
    if moved_index {
        ensure_visible(p.index, &mut p.scroll, visible);
    }
    for (i, code) in [
        KeyCode::Key1,
        KeyCode::Key2,
        KeyCode::Key3,
        KeyCode::Key4,
        KeyCode::Key5,
        KeyCode::Key6,
    ]
    .into_iter()
    .enumerate()
    {
        if i < campaigns.len() && is_key_pressed(code) {
            chosen = Some(CampaignChoice::Pick(campaigns[i].key.clone()));
        }
    }
    if (is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space)) && !campaigns.is_empty() {
        chosen = Some(CampaignChoice::Pick(campaigns[p.index].key.clone()));
    }
    if is_key_pressed(KeyCode::Escape) {
        chosen = Some(CampaignChoice::Back);
    }
    chosen
}

pub fn draw_start(menu: &mut StartMenu, assets: &Assets) -> Option<StartChoice> {
    let pal = super::theme::active();
    let (w, h) = (screen_width(), screen_height());
    if !cover_backdrop(assets, w, h) {
        title("HEROQUEST", w / 2.0, h * 0.16, 64.0);
        text_centered(
            "La aventura te espera, héroe",
            w / 2.0,
            h * 0.16 + 34.0,
            20.0,
            pal.parchment_shade,
        );
    }

    let opts = options(menu.has_save, menu.has_profiles);
    if menu.index >= opts.len() {
        menu.index = 0;
    }
    let narrow = w < 1020.0;
    let card_w = if narrow {
        (w - 80.0).min(420.0)
    } else {
        (w * 0.34).min(400.0)
    };
    let info_w = if narrow { 0.0 } else { (w * 0.32).min(440.0) };
    let card_h = 62.0;
    let gap = 12.0;
    let col_gap = 40.0;
    let block_w = card_w + if narrow { 0.0 } else { col_gap + info_w };
    let x = (w - block_w) / 2.0;
    let total = opts.len() as f32 * (card_h + gap) - gap;
    let y0 = ((h - total) * 0.5 + 20.0).max(120.0);
    let mouse = mouse_position();
    let mp = vec2(mouse.0, mouse.1);
    let clicked = is_mouse_button_pressed(MouseButton::Left);
    let mouse_moved = mouse_delta_position().length() > 0.1;

    // Sombra/placa bajo la columna de opciones para separarla de la mesa.
    let list_plate = Rect::new(x - 12.0, y0 - 12.0, card_w + 24.0, total + 24.0);
    ui::beveled_panel(
        list_plate,
        super::theme::with_alpha(pal.panel, 0.72),
        super::theme::with_alpha(pal.bronze, 0.85),
        false,
    );

    let mut chosen = None;
    for (i, opt) in opts.iter().enumerate() {
        let r = Rect::new(x, y0 + i as f32 * (card_h + gap), card_w, card_h);
        let hovered = point_in(r, mp);
        if hovered && mouse_moved {
            menu.index = i;
        }
        let selected = i == menu.index;
        panel(r, hovered, selected);
        if selected {
            draw_rectangle(r.x, r.y + 6.0, 4.0, r.h - 12.0, pal.gold);
        }
        let badge = Rect::new(r.x + 12.0, r.y + (r.h - 38.0) / 2.0, 38.0, 38.0);
        number_badge(badge, i + 1, hovered || selected);
        let text_x = r.x + 64.0;
        let text_w = (r.w - 64.0 - 14.0).max(40.0);
        text(
            &ellipsis(opt.label, text_w, 26),
            text_x,
            r.y + 28.0,
            26.0,
            if selected || hovered {
                pal.gold_hi
            } else {
                pal.text
            },
        );
        text(
            &ellipsis(opt.hint, text_w, 15),
            text_x,
            r.y + 50.0,
            15.0,
            pal.text_muted,
        );
        if hovered && clicked {
            chosen = Some(opt.choice);
        }
    }

    // Panel de detalle / ambientación a la derecha (oculto si no cabe).
    if narrow {
        return finish_start(menu, &opts, chosen, w, h);
    }
    let info = Rect::new(
        x + card_w + col_gap,
        y0,
        info_w,
        (card_h + gap) * opts.len() as f32,
    );
    ui::beveled_panel(
        info,
        super::theme::with_alpha(pal.panel, 0.94),
        pal.bronze,
        false,
    );
    // Cabecera del panel con banda cálida y regla dorada.
    let head_h = 46.0;
    draw_rectangle(
        info.x + 2.0,
        info.y + 2.0,
        info.w - 4.0,
        head_h - 2.0,
        super::theme::mix(pal.panel_hi, pal.bronze, 0.15),
    );
    draw_rectangle(info.x + 2.0, info.y + head_h, info.w - 4.0, 2.0, pal.gold);
    draw_rectangle(
        info.x + 2.0,
        info.y + head_h - 1.0,
        info.w - 4.0,
        1.0,
        pal.bronze,
    );
    let sel = &opts[menu.index];
    text(
        &ellipsis(sel.label, info.w - 48.0, 28),
        info.x + 24.0,
        info.y + 31.0,
        28.0,
        pal.gold_hi,
    );
    let hint_lines = wrap_all(sel.hint, info.w - 48.0, 17);
    for (i, line) in hint_lines.iter().take(2).enumerate() {
        text(
            line,
            info.x + 24.0,
            info.y + 70.0 + i as f32 * 20.0,
            17.0,
            pal.text,
        );
    }
    // Detalle contextual de la opción resaltada.
    let mut detail_lines: Vec<String> = match sel.choice {
        StartChoice::Profiles => vec![
            if menu.has_profiles {
                "Hay grupos guardados disponibles.".to_string()
            } else {
                "Aún no hay grupos guardados.".to_string()
            },
            "Continúa una campaña, crea un grupo nuevo o gestiona perfiles.".to_string(),
        ],
        StartChoice::Campaigns => vec![
            "Campaña base, expansiones y misiones personalizadas.".to_string(),
            "Elige una campaña y después la misión de partida.".to_string(),
        ],
        StartChoice::Missions => vec![
            "Juega una misión suelta sin crear grupo permanente.".to_string(),
            "También puedes empezar por cualquier expansión.".to_string(),
        ],
        StartChoice::Load => vec![
            if menu.has_save {
                "Hay una partida guardada lista para continuar.".to_string()
            } else {
                "Todavía no hay ninguna partida guardada.".to_string()
            },
            "Se guarda automáticamente al terminar cada acción.".to_string(),
        ],
        StartChoice::Editor => vec![
            "Crea y edita tus propias misiones sobre el tablero.".to_string(),
            "Prueba el borrador sin salir del editor.".to_string(),
        ],
        StartChoice::Quit => vec!["Cierra el juego de forma segura.".to_string()],
    };
    let _ = &mut detail_lines;
    let mut dy = info.y + 126.0;
    for line in &detail_lines {
        for wrapped in wrap_all(line, info.w - 48.0, 16) {
            if dy > info.y + info.h - 166.0 {
                break;
            }
            text(
                &wrapped,
                info.x + 24.0,
                dy,
                16.0,
                super::theme::active().parchment_shade,
            );
            dy += 21.0;
        }
        dy += 4.0;
    }
    if let Some(p) = hero_icon("Barbarian") {
        let frame = Rect::new(
            info.x + info.w - 138.0,
            info.y + info.h - 156.0,
            124.0,
            124.0,
        );
        ui::beveled_panel(
            frame,
            super::theme::with_alpha(pal.panel, 0.9),
            pal.bronze,
            false,
        );
        draw_fit(
            assets,
            p,
            info.x + info.w - 130.0,
            info.y + info.h - 150.0,
            110.0,
            110.0,
        );
    }

    finish_start(menu, &opts, chosen, w, h)
}

fn finish_start(
    menu: &mut StartMenu,
    opts: &[MenuOption],
    mut chosen: Option<StartChoice>,
    w: f32,
    h: f32,
) -> Option<StartChoice> {
    footer_bar(
        "↑ ↓ elegir · Enter empezar · F11 pantalla completa · Esc salir · se guarda con F5",
        w,
        h,
        16.0,
    );

    if is_key_pressed(KeyCode::Up) && menu.index > 0 {
        menu.index -= 1;
    }
    if is_key_pressed(KeyCode::Down) && menu.index + 1 < opts.len() {
        menu.index += 1;
    }
    if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
        chosen = Some(opts[menu.index].choice);
    }
    for (i, _) in opts.iter().enumerate().take(9) {
        let code = match i {
            0 => KeyCode::Key1,
            1 => KeyCode::Key2,
            2 => KeyCode::Key3,
            3 => KeyCode::Key4,
            4 => KeyCode::Key5,
            5 => KeyCode::Key6,
            6 => KeyCode::Key7,
            7 => KeyCode::Key8,
            _ => KeyCode::Key9,
        };
        if is_key_pressed(code) {
            chosen = Some(opts[i].choice);
        }
    }
    if is_key_pressed(KeyCode::Q) || is_key_pressed(KeyCode::Escape) {
        chosen = Some(StartChoice::Quit);
    }
    chosen
}

// ---------------------------------------------------------------------------
// Navegador de misiones
// ---------------------------------------------------------------------------

pub struct MapEntry {
    pub path: String,
    pub title: String,
    pub group: String,
    /// Número de misión (01, 02...) para el listado; 0 si no se deduce.
    pub num: usize,
}

/// Número de misión a partir del nombre de fichero (mision07 / level2...).
fn mission_number(path: &str) -> usize {
    let name = path.rsplit('/').next().unwrap_or(path);
    let stem = name.rsplit_once('.').map(|(s, _)| s).unwrap_or(name);
    let digits: String = stem
        .chars()
        .rev()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    digits
        .chars()
        .rev()
        .collect::<String>()
        .parse()
        .unwrap_or(0)
}

/// Texto de introducción `[MISSION]` de un mapa, si lo tiene.
pub fn map_intro(path: &str) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    let mut inside = false;
    let mut lines: Vec<String> = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.eq_ignore_ascii_case("[MISSION]") {
            inside = true;
            continue;
        }
        if inside {
            if trimmed.starts_with('[') {
                break;
            }
            lines.push(trimmed.to_string());
        }
    }
    let joined = lines.join("\n").trim().to_string();
    if joined.is_empty() {
        None
    } else {
        Some(joined)
    }
}

/// Título legible de un mapa (primera línea de comentario del fichero).
pub fn map_title(path: &str) -> String {
    if let Ok(text) = std::fs::read_to_string(path) {
        for line in text.lines().take(3) {
            let line = line.trim_start_matches('#').trim();
            if line.is_empty() {
                continue;
            }
            let raw = if let Some((_, title)) = line.split_once(" - ") {
                title.trim()
            } else {
                line
            };
            return clean_map_title(raw);
        }
    }
    path.rsplit('/').next().unwrap_or(path).to_string()
}

/// Quita anotaciones editoriales finales del tipo «(del Libro de Misiones
/// oficial)», «(online 01.2, Libro de Misiones)», «(La Horda del Ogro)»…
/// pero conserva numeraciones como «(1)» o «(2)».
fn clean_map_title(raw: &str) -> String {
    let mut title = raw.trim().to_string();
    while let Some(open) = title.rfind(" (")
        && title.ends_with(')')
    {
        let inner = &title[open + 2..title.len() - 1];
        if inner.chars().any(|c| c.is_alphabetic()) {
            title.truncate(open);
            title = title.trim_end().to_string();
        } else {
            break;
        }
    }
    title
}

pub fn collect_entries() -> Vec<MapEntry> {
    let mut out: Vec<MapEntry> = Vec::new();
    let mut dirs = vec![
        std::path::PathBuf::from("maps"),
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("maps"),
    ];
    dirs.dedup();
    for dir in dirs {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                let Some(folder) = path.file_name().and_then(|n| n.to_str()) else {
                    continue;
                };
                let rel_group = crate::game::profile::campaign_label(folder);
                let Ok(sub) = std::fs::read_dir(&path) else {
                    continue;
                };
                let mut files: Vec<_> = sub
                    .flatten()
                    .map(|e| e.path())
                    .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("txt"))
                    .collect();
                files.sort();
                for file in files {
                    let Some(name) = file.file_name().and_then(|n| n.to_str()) else {
                        continue;
                    };
                    if crate::map::campaign::mission_number_from_name(name) == 0 {
                        continue;
                    }
                    let rel = format!("maps/{folder}/{name}");
                    if out.iter().any(|e| e.path == rel) {
                        continue;
                    }
                    out.push(MapEntry {
                        title: map_title(&rel),
                        path: rel,
                        group: rel_group.clone(),
                        num: mission_number(name),
                    });
                }
            } else {
                let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                    continue;
                };
                if !name.ends_with(".txt") || name.starts_with('_') {
                    continue;
                }
                let rel = format!("maps/{name}");
                if out.iter().any(|e| e.path == rel) {
                    continue;
                }
                let group = if crate::game::CAMPAIGN.contains(&rel.as_str()) {
                    "Campaña corta".to_string()
                } else if crate::game::profile::is_custom_mission_path(&rel) {
                    "Misiones personalizadas".to_string()
                } else {
                    "Otras misiones".to_string()
                };
                out.push(MapEntry {
                    title: map_title(&rel),
                    path: rel,
                    group,
                    num: mission_number(name),
                });
            }
        }
    }
    let order = |g: &str| match g {
        "Nuevos Comienzos" => 0,
        "La Cámara de Rógar" => 1,
        "La Cámara de Rogar" => 1,
        "Campaña base" => 2,
        "Los Túneles Abandonados de Xor-Xel" => 3,
        "La Torre de Kellar" => 4,
        "La Profecía de Telor" => 5,
        "El Tormento de la Reina de los Espíritus" => 6,
        "El Retorno del Señor de los Brujos" => 7,
        "La Horda del Ogro" => 8,
        "En Las Tierras del Norte" => 9,
        "El Horror Congelado" => 10,
        "La Maga del Espejo" => 11,
        "La Caída del Caballero" => 12,
        "La Luna del Terror" => 13,
        "Las Junglas de Delthrak" => 14,
        "La Cripta de la Oscuridad Perpetua" => 15,
        "El Regreso de la Reina Bruja" => 16,
        _ if g.starts_with("Campaña «") => 50,
        "Campaña corta" => 90,
        _ => 100,
    };
    out.sort_by(|a, b| {
        order(&a.group)
            .cmp(&order(&b.group))
            .then(a.group.cmp(&b.group))
            .then(a.num.cmp(&b.num))
            .then(a.path.cmp(&b.path))
    });
    out
}

/// Desde dónde se abrió el navegador de misiones.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MissionOrigin {
    /// «Nueva partida»: empieza una campaña con grupo nuevo.
    NewGame,
    /// «Misiones»: juega una misión concreta sin perfil.
    Standalone,
    /// F6 durante una partida.
    InGame,
}

pub struct MissionBrowser {
    pub index: usize,
    /// Primera fila visible de la lista (scroll).
    pub scroll: usize,
    /// Arrastrando la barra de scroll con el ratón.
    pub dragging_scroll: bool,
    pub entries: Vec<MapEntry>,
    /// Clave de la campaña a mostrar; vacío = todas.
    pub campaign: Option<String>,
    pub origin: MissionOrigin,
}

pub enum MissionChoice {
    Pick(String),
    /// Abrir el selector avanzado de cartas para la misión elegida.
    Cards(String),
    Back,
}

pub fn draw_missions(b: &mut MissionBrowser, assets: &Assets) -> Option<MissionChoice> {
    let pal = super::theme::active();
    let (w, h) = (screen_width(), screen_height());
    backdrop(assets, w, h);
    let (head, sub, group) = match &b.campaign {
        Some(key) => (
            crate::game::profile::campaign_label(key).to_uppercase(),
            match b.origin {
                MissionOrigin::Standalone => {
                    "Elige la misión que quieres jugar (sin perfil)".to_string()
                }
                _ => "Elige la misión por la que empezar".to_string(),
            },
            crate::game::profile::campaign_label(key),
        ),
        None => (
            "MISIONES".to_string(),
            "Elige una misión para jugarla sola".to_string(),
            String::new(),
        ),
    };
    title(&head, w / 2.0, 70.0, 44.0);
    text_centered(&sub, w / 2.0, 102.0, 17.0, pal.parchment_shade);
    if b.entries.is_empty() {
        b.entries = collect_entries();
        if let Some(key) = &b.campaign {
            if key == "short" {
                b.entries
                    .retain(|e| e.group == group || e.group == "Campaña corta");
            } else if key == "custom" {
                b.entries
                    .retain(|e| crate::game::profile::is_custom_mission_path(&e.path));
            } else {
                let prefix = format!("maps/{key}/");
                b.entries.retain(|e| e.path.starts_with(&prefix));
            }
        }
    }
    if b.entries.is_empty() {
        text_centered(
            "No hay misiones disponibles en esta campaña.",
            w / 2.0,
            h * 0.5,
            20.0,
            pal.text_muted,
        );
        footer_bar(
            "Esc volver · las misiones se crean desde el editor (F9 en el editor)",
            w,
            h,
            15.0,
        );
        return if is_key_pressed(KeyCode::Escape) {
            Some(MissionChoice::Back)
        } else {
            None
        };
    }
    if b.index >= b.entries.len() {
        b.index = b.entries.len().saturating_sub(1);
    }

    // Filas con cabeceras de campaña como filas propias (sin solaparse).
    enum MissionRow {
        Header(String),
        Entry(usize),
    }
    let mut rows: Vec<MissionRow> = Vec::new();
    let mut last_group = String::new();
    for (i, entry) in b.entries.iter().enumerate() {
        if entry.group != last_group {
            rows.push(MissionRow::Header(entry.group.clone()));
            last_group = entry.group.clone();
        }
        rows.push(MissionRow::Entry(i));
    }
    let header_h = 28.0_f32;
    let entry_h = 46.0_f32;
    let mut offsets: Vec<f32> = Vec::with_capacity(rows.len());
    let mut total_h = 0.0_f32;
    for row in &rows {
        offsets.push(total_h);
        total_h += match row {
            MissionRow::Header(_) => header_h,
            MissionRow::Entry(_) => entry_h,
        };
    }

    let narrow = w < 1040.0;
    let margin = if w < 720.0 { 20.0 } else { 40.0 };
    let content_w = (w - margin * 2.0).min(1360.0);
    let content_x = (w - content_w) / 2.0;
    let gap = 22.0_f32;
    let (list_w, info_w) = if narrow {
        (content_w, 0.0)
    } else {
        let lw = (content_w * 0.56).clamp(480.0, 740.0);
        (lw, (content_w - lw - gap).max(300.0))
    };
    let list_x = content_x;
    let top = 128.0_f32;
    let bottom = (h - 62.0).max(top + 180.0);
    let view_h = (bottom - top).max(120.0);
    let max_scroll = (total_h - view_h).max(0.0) as usize;
    b.scroll = b.scroll.min(max_scroll);

    let track = Rect::new(list_x + list_w + 8.0, top, 9.0, view_h);
    let mouse = mouse_position();
    let mp = vec2(mouse.0, mouse.1);
    let clicked = is_mouse_button_pressed(MouseButton::Left);
    let over_list = point_in(Rect::new(list_x, top, list_w, view_h), mp) || point_in(track, mp);
    let wheel = mouse_wheel().1;
    if over_list && wheel.abs() > 0.01 {
        let delta = if wheel > 0.0 { -72.0 } else { 72.0 };
        b.scroll = ((b.scroll as f32 + delta).clamp(0.0, max_scroll as f32)) as usize;
    }
    if clicked && point_in(track, mp) && max_scroll > 0 {
        b.dragging_scroll = true;
    }
    if !is_mouse_button_down(MouseButton::Left) {
        b.dragging_scroll = false;
    }
    if b.dragging_scroll && max_scroll > 0 {
        let t = ((mp.y - track.y) / track.h.max(1.0)).clamp(0.0, 1.0);
        b.scroll = (t * max_scroll as f32).round() as usize;
    }
    let over_scroll = point_in(track, mp);

    let mut chosen = None;
    let list_rect = Rect::new(list_x, top, list_w, view_h);
    for (ri, row) in rows.iter().enumerate() {
        let rh = match row {
            MissionRow::Header(_) => header_h,
            MissionRow::Entry(_) => entry_h,
        };
        let y = top + offsets[ri] - b.scroll as f32;
        // Se dibujan solo filas completas para no invadir cabecera ni pie.
        if y < top - 0.01 || y + rh > bottom + 0.01 {
            continue;
        }
        match row {
            MissionRow::Header(name) => {
                draw_rectangle(list_x, y + 4.0, 4.0, rh - 10.0, pal.gold);
                text(
                    &ellipsis(name, list_w - 14.0, 14),
                    list_x + 12.0,
                    y + rh - 8.0,
                    14.0,
                    pal.gold_hi,
                );
            }
            MissionRow::Entry(i) => {
                let entry = &b.entries[*i];
                let r = Rect::new(list_x, y + 3.0, list_w, rh - 6.0);
                let hovered = point_in(r, mp) && !over_scroll && !b.dragging_scroll;
                let selected = *i == b.index;
                panel(r, hovered, selected);
                if selected {
                    draw_rectangle(r.x, r.y + 5.0, 4.0, r.h - 10.0, pal.gold);
                }
                let label = if entry.num > 0 {
                    format!("{:02} · {}", entry.num, entry.title)
                } else {
                    entry.title.clone()
                };
                let file_name = entry.path.rsplit('/').next().unwrap_or_default();
                let file_w = 118.0_f32.min(list_w * 0.24).max(70.0);
                let text_w = (list_w - 28.0 - file_w).max(80.0);
                text(
                    &ellipsis(&label, text_w, 18),
                    r.x + 16.0,
                    r.y + r.h * 0.5 + 6.0,
                    18.0,
                    if selected || hovered {
                        pal.gold_hi
                    } else {
                        pal.text
                    },
                );
                text(
                    &ellipsis(file_name, file_w, 12),
                    r.x + r.w - file_w - 12.0,
                    r.y + r.h * 0.5 + 4.5,
                    12.0,
                    pal.text_muted,
                );
                if hovered && clicked {
                    chosen = Some(MissionChoice::Pick(entry.path.clone()));
                }
            }
        }
    }

    // Scrollbar vertical con scroll en píxeles.
    if max_scroll > 0 {
        draw_rectangle(
            track.x,
            track.y,
            track.w,
            track.h,
            super::theme::with_alpha(pal.void, 0.85),
        );
        draw_rectangle_lines(track.x, track.y, track.w, track.h, 1.0, pal.bronze);
        let thumb_h = (track.h * (view_h / total_h).min(1.0)).max(30.0);
        let t = (b.scroll as f32 / max_scroll as f32).clamp(0.0, 1.0);
        draw_rectangle(
            track.x + 1.0,
            track.y + t * (track.h - thumb_h),
            track.w - 2.0,
            thumb_h,
            pal.gold,
        );
    }
    let _ = list_rect;

    // Ficha de la misión seleccionada (columna derecha centrada con la lista).
    if !narrow && let Some(entry) = b.entries.get(b.index) {
        let info = Rect::new(list_x + list_w + gap, top, info_w, view_h);
        ui::beveled_panel(info, pal.panel, pal.bronze, false);
        draw_rectangle(
            info.x + 2.0,
            info.y + 2.0,
            info.w - 4.0,
            4.0,
            super::theme::with_alpha(pal.gold, 0.8),
        );
        let title_text = if entry.num > 0 {
            format!("{:02} · {}", entry.num, entry.title)
        } else {
            entry.title.clone()
        };
        let mut y = info.y + 34.0;
        let title_lines = wrap_all(&title_text, info.w - 36.0, 21);
        for (i, line) in title_lines.iter().take(2).enumerate() {
            let shown = if i + 1 == 2 && title_lines.len() > 2 {
                ellipsis(&format!("{line}…"), info.w - 36.0, 21)
            } else {
                line.clone()
            };
            text(&shown, info.x + 18.0, y, 21.0, pal.gold_hi);
            y += 25.0;
        }
        text(
            &ellipsis(&entry.group, info.w - 36.0, 14),
            info.x + 18.0,
            y,
            14.0,
            pal.text_muted,
        );
        y += 10.0;
        draw_rectangle(
            info.x + 18.0,
            y,
            info.w - 36.0,
            1.5,
            super::theme::with_alpha(pal.bronze, 0.85),
        );
        y += 20.0;
        if let Some(intro) = map_intro(&entry.path) {
            let lines = wrap_all(&intro, info.w - 36.0, 15);
            let avail = ((info.y + info.h - 16.0 - y) / 20.0).floor().max(0.0) as usize;
            for (i, line) in lines.iter().take(avail).enumerate() {
                let shown = if i + 1 == avail && lines.len() > avail {
                    ellipsis(&format!("{line}…"), info.w - 36.0, 15)
                } else {
                    line.clone()
                };
                text(&shown, info.x + 18.0, y, 15.0, pal.text);
                y += 20.0;
            }
        } else {
            text("(sin introducción)", info.x + 18.0, y, 14.0, pal.text_muted);
        }
    }

    footer_bar(
        "↑ ↓ elegir · rueda desplazar · Enter jugar con el mazo por defecto · C personalizar cartas · Esc volver",
        w,
        h,
        15.0,
    );
    let mut moved_index = false;
    if is_key_pressed(KeyCode::Up) && b.index > 0 {
        b.index -= 1;
        moved_index = true;
    }
    if is_key_pressed(KeyCode::Down) && b.index + 1 < b.entries.len() {
        b.index += 1;
        moved_index = true;
    }
    if is_key_pressed(KeyCode::PageUp) {
        b.index = b.index.saturating_sub(8);
        moved_index = true;
    }
    if is_key_pressed(KeyCode::PageDown) {
        b.index = (b.index + 8).min(b.entries.len().saturating_sub(1));
        moved_index = true;
    }
    if is_key_pressed(KeyCode::Home) {
        b.index = 0;
        moved_index = true;
    }
    if is_key_pressed(KeyCode::End) {
        b.index = b.entries.len().saturating_sub(1);
        moved_index = true;
    }
    if moved_index
        && let Some(pos) = rows
            .iter()
            .position(|row| matches!(row, MissionRow::Entry(i) if *i == b.index))
    {
        let y0 = offsets[pos];
        let y1 = y0 + entry_h;
        let scroll = b.scroll as f32;
        if y0 < scroll {
            b.scroll = y0 as usize;
        } else if y1 > scroll + view_h {
            b.scroll = (y1 - view_h).max(0.0) as usize;
        }
    }
    b.scroll = b.scroll.min(max_scroll);
    if (is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space))
        && let Some(e) = b.entries.get(b.index)
    {
        chosen = Some(MissionChoice::Pick(e.path.clone()));
    }
    if is_key_pressed(KeyCode::C)
        && let Some(e) = b.entries.get(b.index)
    {
        chosen = Some(MissionChoice::Cards(e.path.clone()));
    }
    if is_key_pressed(KeyCode::Escape) {
        chosen = Some(MissionChoice::Back);
    }
    chosen
}

// ---------------------------------------------------------------------------
// Selección de héroes
// ---------------------------------------------------------------------------

pub struct HeroPicker {
    pub selected: Vec<usize>,
    pub cursor: usize,
    /// Mazo de eventos de mazmorra (regla opcional).
    pub events_enabled: bool,
}

pub enum HeroChoice {
    Start(Vec<String>),
    Back,
}

pub fn draw_heroes(p: &mut HeroPicker, campaign: &str, assets: &Assets) -> Option<HeroChoice> {
    let pal = super::theme::active();
    let (w, h) = (screen_width(), screen_height());
    backdrop(assets, w, h);
    title("ELIGE TUS HEROES", w / 2.0, 64.0, 40.0);
    text_centered(campaign, w / 2.0, 94.0, 17.0, pal.parchment_shade);
    let n = HERO_ARCHETYPES.len();
    // Columnas según el ancho disponible: tarjetas amplias para que el texto
    // no se salga.
    let cols = if w >= 1180.0 {
        4
    } else if w >= 860.0 {
        3
    } else {
        2
    };
    let gap = 14.0;
    let cw = ((w - 40.0 - (cols as f32 - 1.0) * gap) / cols as f32).min(320.0);
    let grid_w = cols as f32 * (cw + gap) - gap;
    let x0 = (w - grid_w) / 2.0;
    let y0 = if h < 700.0 { 104.0 } else { 116.0 };
    // Alto de tarjeta según el espacio: que la rejilla quepa con el pie.
    let rows = n.div_ceil(cols) as f32;
    let available = (h - y0 - 150.0).max(120.0);
    let ch = ((available - (rows - 1.0) * gap) / rows).clamp(78.0, 152.0);
    let mouse = mouse_position();
    let mp = vec2(mouse.0, mouse.1);
    let clicked = is_mouse_button_pressed(MouseButton::Left);
    let mut toggled = None;
    for (i, a) in HERO_ARCHETYPES.iter().take(n).enumerate() {
        let (cx, cy) = (i % cols, i / cols);
        let r = Rect::new(
            x0 + cx as f32 * (cw + gap),
            y0 + cy as f32 * (ch + gap),
            cw,
            ch,
        );
        let hovered = point_in(r, mp);
        let on = p.selected.contains(&i);
        panel(r, hovered, on);
        if i == p.cursor {
            draw_rectangle_lines(
                r.x - 3.0,
                r.y - 3.0,
                r.w + 6.0,
                r.h + 6.0,
                1.5,
                super::theme::with_alpha(pal.gold_hi, 0.55),
            );
        }
        let portrait = (ch - 20.0).clamp(52.0, 96.0);
        let pframe = Rect::new(r.x + 8.0, r.y + (ch - portrait) / 2.0, portrait, portrait);
        ui::beveled_panel(
            pframe,
            super::theme::with_alpha(pal.panel, 0.9),
            if on { pal.gold } else { pal.bronze },
            false,
        );
        if let Some(path) = hero_icon(a.class) {
            draw_fit(
                assets,
                path,
                pframe.x + 4.0,
                pframe.y + 4.0,
                portrait - 8.0,
                portrait - 8.0,
            );
        }
        let tx = r.x + portrait + 18.0;
        let tw = r.x + cw - tx - 14.0;
        let name_size = if ch < 110.0 { 16.0 } else { 20.0 };
        text(
            &ellipsis(a.display, tw, name_size as u16),
            tx,
            r.y + name_size + 10.0,
            name_size,
            if on { pal.gold_hi } else { pal.text },
        );
        let stats_y = r.y + name_size + 26.0;
        text(
            &ellipsis(&format!("Cuerpo {} · Mente {}", a.body, a.mind), tw, 12),
            tx,
            stats_y,
            13.0,
            pal.text_muted,
        );
        text(
            &format!("Defensa {}", a.defense),
            tx,
            stats_y + 16.0,
            13.0,
            if on { pal.parchment } else { pal.text_muted },
        );
        let mut sy = stats_y + 34.0;
        let lines = wrap(a.special, tw, 13);
        let last = lines.len().saturating_sub(1);
        for (li, l) in lines.iter().enumerate() {
            let shown = if li == last {
                ellipsis(l, tw, 13)
            } else {
                l.clone()
            };
            text(&shown, tx, sy, 13.0, pal.text_muted);
            sy += 15.0;
            if sy > r.y + ch - 12.0 {
                break;
            }
        }
        if on {
            let (bx, by) = (r.x + r.w - 18.0, r.y + 18.0);
            draw_circle(bx, by, 11.0, pal.gold);
            draw_line(bx - 5.0, by, bx - 1.0, by + 4.0, 2.5, pal.bg);
            draw_line(bx - 1.0, by + 4.0, bx + 5.0, by - 4.0, 2.5, pal.bg);
        }
        if hovered && clicked {
            toggled = Some(i);
        }
    }
    if let Some(i) = toggled {
        if let Some(pos) = p.selected.iter().position(|s| *s == i) {
            p.selected.remove(pos);
        } else if p.selected.len() < 4 {
            p.selected.push(i);
            p.selected.sort_unstable();
        }
    }

    let count = p.selected.len();
    let ok = (1..=4).contains(&count);
    // Interruptor del mazo de eventos opcional.
    let etgl = Rect::new(w / 2.0 - 190.0, h - 132.0, 380.0, 32.0);
    let ehover = point_in(etgl, mp);
    let etlabel = if p.events_enabled {
        "MAZO DE EVENTOS: ACTIVADO"
    } else {
        "MAZO DE EVENTOS: DESACTIVADO"
    };
    let etoggled = ui::button(
        etgl,
        etlabel,
        ButtonKind::Secondary,
        ehover,
        p.events_enabled,
        true,
        clicked,
    );
    if etoggled || is_key_pressed(KeyCode::E) {
        p.events_enabled = !p.events_enabled;
    }
    text_centered(
        &format!("{count} de 4 héroes elegidos"),
        w / 2.0,
        h - 84.0,
        20.0,
        if ok { pal.parchment } else { pal.text_muted },
    );
    let btn = Rect::new(w / 2.0 - 180.0, h - 70.0, 360.0, 42.0);
    let hover = point_in(btn, mp) && ok;
    let fill = if !ok {
        pal.panel
    } else if hover {
        pal.gold_hi
    } else {
        pal.gold
    };
    ui::beveled_panel(btn, fill, pal.bronze, false);
    text_centered(
        "¡EMPEZAR!",
        w / 2.0,
        btn.y + 29.0,
        26.0,
        if ok { pal.ink } else { pal.text_muted },
    );
    text_centered(
        "Clic o Espacio: elegir/quitar   ·   Enter: empezar   ·   E: eventos   ·   Esc: volver",
        w / 2.0,
        h - 16.0,
        15.0,
        pal.text_muted,
    );

    if is_key_pressed(KeyCode::Left) && p.cursor > 0 {
        p.cursor -= 1;
    }
    if is_key_pressed(KeyCode::Right) && p.cursor + 1 < n {
        p.cursor += 1;
    }
    if is_key_pressed(KeyCode::Up) && p.cursor >= cols {
        p.cursor -= cols;
    }
    if is_key_pressed(KeyCode::Down) && p.cursor + cols < n {
        p.cursor += cols;
    }
    if is_key_pressed(KeyCode::Space) {
        let i = p.cursor;
        if let Some(pos) = p.selected.iter().position(|s| *s == i) {
            p.selected.remove(pos);
        } else if p.selected.len() < 4 {
            p.selected.push(i);
            p.selected.sort_unstable();
        }
    }
    if is_key_pressed(KeyCode::Escape) {
        return Some(HeroChoice::Back);
    }
    let start = (is_key_pressed(KeyCode::Enter) && ok) || (hover && clicked);
    if start {
        let classes = p
            .selected
            .iter()
            .filter_map(|i| HERO_ARCHETYPES.get(*i))
            .map(|a| a.class.to_string())
            .collect();
        return Some(HeroChoice::Start(classes));
    }
    None
}

// ---------------------------------------------------------------------------
// Selección de cartas para misiones personalizadas
// ---------------------------------------------------------------------------

pub struct CardPoolPicker {
    pub mission_title: String,
    pub pool: crate::game::CardPool,
    pub category: usize,
    pub index: usize,
    pub scroll: usize,
}

impl CardPoolPicker {
    pub fn new(path: &str) -> Self {
        Self {
            mission_title: map_title(path),
            // Por defecto Base; el jugador añade las cartas/expansiones que quiera.
            pool: crate::game::CardPool::base_only(),
            category: 0,
            index: 0,
            scroll: 0,
        }
    }
}

pub enum CardPoolChoice {
    Start(crate::game::CardPool),
    Back,
}

fn category_cards(
    category: crate::game::CardCategory,
) -> Vec<&'static crate::game::cartas::CardText> {
    crate::game::cartas::todas()
        .iter()
        .filter(|card| category.matches(card))
        .collect()
}

pub fn draw_card_pool(p: &mut CardPoolPicker, assets: &Assets) -> Option<CardPoolChoice> {
    let pal = super::theme::active();
    use crate::game::{CardCategory, cartas};

    let (w, h) = (screen_width(), screen_height());
    backdrop(assets, w, h);
    title("CARTAS DE LA MISIÓN", w / 2.0, 56.0, 40.0);
    text_centered(
        &format!(
            "{} — elige por categorías las cartas que quieres incluir",
            p.mission_title
        ),
        w / 2.0,
        84.0,
        16.0,
        pal.parchment_shade,
    );

    let cats = CardCategory::ALL;
    if p.category >= cats.len() {
        p.category = 0;
    }
    let top = 104.0;
    let bottom = h - 76.0;
    let left_x = 32.0;
    let left_w = 250.0;
    let mid_x = left_x + left_w + 16.0;
    let right_w = 340.0_f32.min((w * 0.28).max(240.0));
    let mid_w = (w - mid_x - right_w - 32.0).max(280.0);
    let right_x = mid_x + mid_w + 16.0;
    let mouse = mouse_position();
    let mp = vec2(mouse.0, mouse.1);
    let clicked = is_mouse_button_pressed(MouseButton::Left);
    let mut result = None;

    // --- Categorías (izquierda) ---
    let cat_h = ((bottom - top) / cats.len() as f32).clamp(26.0, 36.0);
    text("CATEGORÍAS", left_x, top - 8.0, 15.0, pal.gold);
    for (i, cat) in cats.iter().enumerate() {
        let r = Rect::new(left_x, top + 6.0 + i as f32 * cat_h, left_w, cat_h - 4.0);
        let hover = point_in(r, mp);
        let selected = i == p.category;
        panel(r, hover, selected);
        let total = category_cards(*cat).len();
        let count = p.pool.count_in_category(*cat);
        text(
            cat.label(),
            r.x + 10.0,
            r.y + cat_h * 0.68,
            14.0,
            if selected { pal.gold_hi } else { pal.text },
        );
        text(
            &format!("{count}/{total}"),
            r.x + left_w - 58.0,
            r.y + cat_h * 0.68,
            13.0,
            if selected { pal.gold } else { pal.text_muted },
        );
        if hover && clicked {
            p.category = i;
            p.index = 0;
            p.scroll = 0;
        }
    }

    // --- Lista de cartas de la categoría ---
    let cat = cats[p.category];
    let all = category_cards(cat);
    let total = all.len();
    if total == 0 {
        p.index = 0;
        p.scroll = 0;
    } else if p.index >= total {
        p.index = total - 1;
    }
    let row_h = 28.0;
    let visible = (((bottom - top - 8.0) / row_h).floor() as usize).max(1);
    let list_top = top + 8.0;
    let list_h = visible as f32 * row_h;
    let track = Rect::new(mid_x + mid_w + 4.0, list_top, 10.0, list_h);
    let mut scroll = p.scroll;
    scroll_list(&mut scroll, &mut false, total, visible, track, mp, clicked);
    p.scroll = scroll;
    text(
        &format!(
            "{} — {} cartas ({}/{} marcadas)",
            cat.label(),
            total,
            p.pool.count_in_category(cat),
            total
        ),
        mid_x,
        top - 8.0,
        15.0,
        pal.gold,
    );
    ensure_visible(p.index.min(total.saturating_sub(1)), &mut p.scroll, visible);
    if total == 0 {
        text(
            "(Esta categoría no tiene cartas en el catálogo)",
            mid_x,
            list_top + 24.0,
            16.0,
            pal.text_muted,
        );
    }
    for slot in 0..visible {
        let i = p.scroll + slot;
        let Some(card) = all.get(i) else {
            break;
        };
        let r = Rect::new(mid_x, list_top + slot as f32 * row_h, mid_w, row_h - 3.0);
        let hover = point_in(r, mp);
        let selected_row = i == p.index;
        let locked = crate::game::CardPool::is_locked(&card.id);
        let included = locked || p.pool.contains_id(&card.id);
        panel(r, hover, selected_row);
        let mark = if included { "[X]" } else { "[ ]" };
        let mark_color = if included { pal.gold } else { pal.text_muted };
        text(mark, r.x + 8.0, r.y + 19.0, 14.0, mark_color);
        let name_w = (mid_w * 0.48).max(120.0);
        text(
            &ellipsis(&card.nombre, name_w, 14),
            r.x + 42.0,
            r.y + 19.0,
            14.0,
            if included {
                if selected_row || hover {
                    pal.gold_hi
                } else {
                    pal.text
                }
            } else {
                pal.text_muted
            },
        );
        let exp_x = r.x + 42.0 + name_w;
        text(
            &ellipsis(
                &format!("{} · {}", card.expansion, card.tipo),
                r.x + mid_w - exp_x - 8.0,
                12,
            ),
            exp_x,
            r.y + 18.0,
            12.0,
            pal.text_muted,
        );
        if hover && clicked {
            p.index = i;
            p.pool.toggle(&card.id);
        }
    }
    draw_scrollbar(p.scroll, total, visible, track);

    // --- Detalle de la carta seleccionada (derecha), en marco de carta ---
    let detail = Rect::new(right_x, top - 24.0, w - right_x - 32.0, bottom - top + 24.0);
    if let Some(card) = all
        .get(p.index.min(total.saturating_sub(1)))
        .or_else(|| all.first())
    {
        let locked = crate::game::CardPool::is_locked(&card.id);
        let included = locked || p.pool.contains_id(&card.id);
        let inner = ui::card_frame(detail, included, false);
        text(
            &ellipsis(
                &format!("{} {}", if included { "[X]" } else { "[ ]" }, card.nombre),
                detail.w - 24.0,
                16,
            ),
            detail.x + 12.0,
            detail.y + 23.0,
            16.0,
            pal.parchment,
        );
        text(
            &ellipsis(
                &format!(
                    "{} · {}{}",
                    card.expansion,
                    card.tipo,
                    if locked { " · siempre incluida" } else { "" }
                ),
                inner.w,
                13,
            ),
            inner.x,
            inner.y + 4.0,
            13.0,
            pal.ink,
        );
        let lines = wrap_all(&card.texto, inner.w, 14);
        let mut y = inner.y + 30.0;
        for line in lines {
            if y > inner.y + inner.h {
                break;
            }
            text(&line, inner.x, y, 14.0, pal.ink);
            y += 19.0;
        }
    } else {
        ui::beveled_panel(
            detail,
            super::theme::with_alpha(pal.panel, 0.94),
            pal.bronze,
            false,
        );
        text(
            "Sin cartas en esta categoría.",
            detail.x + 12.0,
            detail.y + 30.0,
            14.0,
            pal.text_muted,
        );
    }

    // --- Botones / teclado ---
    let start_btn = Rect::new(w - 250.0, h - 62.0, 210.0, 40.0);
    let hover_start = point_in(start_btn, mp);
    if ui::button(
        start_btn,
        "Comenzar (Enter)",
        ButtonKind::Primary,
        hover_start,
        false,
        true,
        clicked,
    ) {
        result = Some(CardPoolChoice::Start(p.pool.clone()));
    }
    if let Some(card) = all.get(p.index.min(total.saturating_sub(1)))
        && is_key_pressed(KeyCode::Space)
    {
        p.pool.toggle(&card.id);
    }
    if is_key_pressed(KeyCode::Up) && p.index > 0 {
        p.index -= 1;
    }
    if is_key_pressed(KeyCode::Down) && p.index + 1 < total {
        p.index += 1;
    }
    if is_key_pressed(KeyCode::Left) && p.category > 0 {
        p.category -= 1;
        p.index = 0;
        p.scroll = 0;
    }
    if is_key_pressed(KeyCode::Right) && p.category + 1 < cats.len() {
        p.category += 1;
        p.index = 0;
        p.scroll = 0;
    }
    if is_key_pressed(KeyCode::A) {
        for card in &all {
            p.pool.set(&card.id, true);
        }
    }
    if is_key_pressed(KeyCode::N) {
        for card in &all {
            p.pool.set(&card.id, false);
        }
    }
    if is_key_pressed(KeyCode::T) {
        p.pool = crate::game::CardPool::all();
    }
    if is_key_pressed(KeyCode::B) {
        p.pool = crate::game::CardPool::base_only();
    }
    if is_key_pressed(KeyCode::Enter) {
        result = Some(CardPoolChoice::Start(p.pool.clone()));
    }
    if is_key_pressed(KeyCode::Escape) {
        result = Some(CardPoolChoice::Back);
    }
    let _ = cartas::todas();
    text_centered(
        "↑↓ carta · ←→ categoría · Espacio marcar · A toda · N ninguna · T todo · B solo Base · Enter comenzar · Esc volver",
        w / 2.0,
        h - 12.0,
        13.0,
        pal.text_muted,
    );
    result
}

/// Ajuste de texto completo (sin truncar).
pub fn wrap_all(s: &str, max_w: f32, size: u16) -> Vec<String> {
    let mut lines = Vec::new();
    let px_size = scaled(size as f32).round() as u16;
    for paragraph in s.split('\n') {
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            let next = if line.is_empty() {
                word.to_string()
            } else {
                format!("{line} {word}")
            };
            if measure_text(&next, None, px_size, 1.0).width > max_w && !line.is_empty() {
                lines.push(line);
                line = word.to_string();
            } else {
                line = next;
            }
        }
        lines.push(line);
    }
    lines
}

fn wrap(s: &str, max_w: f32, size: u16) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    let px_size = scaled(size as f32).round() as u16;
    for word in s.split_whitespace() {
        let next = if line.is_empty() {
            word.to_string()
        } else {
            format!("{line} {word}")
        };
        if measure_text(&next, None, px_size, 1.0).width > max_w && !line.is_empty() {
            lines.push(line);
            line = word.to_string();
        } else {
            line = next;
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines.truncate(3);
    lines
}

// ---------------------------------------------------------------------------
// Modales con estilo de juego
// ---------------------------------------------------------------------------

/// Dibuja el marco de un modal centrado y devuelve el área de contenido.
pub fn modal_frame(title: &str, w: f32, h: f32) -> Rect {
    super::ui::modal_frame(title, w, h)
}

pub enum ListResult {
    None,
    Pick(usize),
    Cancel,
}

/// Lista de opciones con hover, teclado (↑↓/1-9), scroll y botón Cancelar.
pub fn list_modal(ui: &mut super::state::UiState, title: &str, names: &[String]) -> ListResult {
    let pal = super::theme::active();
    let row_h = (scaled(19.0) + 18.0).max(40.0);
    let content_h = (names.len() as f32 * row_h).max(row_h);
    let h = (content_h + 170.0).clamp(240.0, screen_height() - 70.0);
    let area = modal_frame(title, 600.0, h);
    let mouse = mouse_position();
    let mp = vec2(mouse.0, mouse.1);
    let clicked = is_mouse_button_pressed(MouseButton::Left);
    let mouse_moved = mouse_delta_position().length() > 0.1;
    let mut result = ListResult::None;

    if ui.modal_index >= names.len() {
        ui.modal_index = 0;
    }
    let footer_reserve = 76.0;
    let visible = (((area.h - footer_reserve).max(row_h)) / row_h).floor() as usize;
    ui::wheel_scroll(&mut ui.modal_scroll, names.len(), visible);
    if ui.modal_index < ui.modal_scroll {
        ui.modal_scroll = ui.modal_index;
    } else if visible > 0 && ui.modal_index >= ui.modal_scroll + visible {
        ui.modal_scroll = ui.modal_index + 1 - visible;
    }

    for slot in 0..visible {
        let i = ui.modal_scroll + slot;
        let Some(name) = names.get(i) else { break };
        let r = Rect::new(area.x, area.y + slot as f32 * row_h, area.w, row_h - 5.0);
        let hover = point_in(r, mp);
        if hover && mouse_moved {
            ui.modal_index = i;
        }
        let sel = i == ui.modal_index;
        panel(r, hover, sel);
        if sel {
            draw_rectangle(r.x, r.y + 4.0, 3.0, r.h - 8.0, pal.gold);
        }
        text(
            &format!("{}", i + 1),
            r.x + 16.0,
            r.y + row_h * 0.66,
            18.0,
            if sel { pal.gold } else { pal.text_muted },
        );
        text(
            &ellipsis(name, r.w - 60.0, 19),
            r.x + 44.0,
            r.y + row_h * 0.68,
            19.0,
            if sel || hover { pal.gold_hi } else { pal.text },
        );
        if hover && clicked {
            result = ListResult::Pick(i);
        }
    }
    let track = Rect::new(
        area.x + area.w - 10.0,
        area.y + 2.0,
        7.0,
        (area.h - footer_reserve - 2.0).max(20.0),
    );
    draw_scrollbar(ui.modal_scroll, names.len(), visible, track);
    if names.is_empty() {
        text(
            "(sin opciones)",
            area.x + 8.0,
            area.y + 26.0,
            18.0,
            pal.text_muted,
        );
    }

    // Indicador de scroll.
    if names.len() > visible && visible > 0 {
        text(
            &format!("{}/{}", ui.modal_index + 1, names.len()),
            area.x + area.w - 60.0,
            area.y + area.h - 4.0,
            14.0,
            pal.text_muted,
        );
    }

    let btn_w = 220.0_f32.min(area.w - 24.0);
    let btn = Rect::new(
        area.x + (area.w - btn_w) / 2.0,
        area.y + area.h - 62.0,
        btn_w,
        40.0,
    );
    let hover = point_in(btn, mp);
    if ui::button(
        btn,
        "Cancelar (Esc)",
        ButtonKind::Secondary,
        hover,
        false,
        true,
        clicked,
    ) {
        result = ListResult::Cancel;
    }
    text_centered(
        "↑ ↓ elegir   ·   1-9 directo   ·   Enter aceptar   ·   Esc cancelar",
        area.x + area.w / 2.0,
        area.y + area.h - 8.0,
        13.0,
        pal.text_muted,
    );

    if is_key_pressed(KeyCode::Up) && ui.modal_index > 0 {
        ui.modal_index -= 1;
    }
    if is_key_pressed(KeyCode::Down) && ui.modal_index + 1 < names.len() {
        ui.modal_index += 1;
    }
    for (i, code) in [
        KeyCode::Key1,
        KeyCode::Key2,
        KeyCode::Key3,
        KeyCode::Key4,
        KeyCode::Key5,
        KeyCode::Key6,
        KeyCode::Key7,
        KeyCode::Key8,
        KeyCode::Key9,
    ]
    .into_iter()
    .enumerate()
    {
        if i < names.len() && is_key_pressed(code) {
            result = ListResult::Pick(i);
        }
    }
    if (is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space)) && !names.is_empty() {
        result = ListResult::Pick(ui.modal_index);
    }
    if is_key_pressed(KeyCode::Escape) {
        result = ListResult::Cancel;
    }
    result
}

/// Modal de texto (avisos, equipo, ayuda) con desplazamiento si no cabe.
/// Devuelve true si se cierra.
pub fn message_modal(
    ui: &mut super::state::UiState,
    title: &str,
    lines: &[String],
    close_hint: &str,
) -> bool {
    message_modal_guarded(ui, title, lines, close_hint, true)
}

/// Como `message_modal`, pero `accept_input = false` solo lo dibuja (evita
/// cerrar en el mismo frame en que se abrió por la tecla/clic que lo disparó).
pub fn message_modal_guarded(
    ui: &mut super::state::UiState,
    title: &str,
    lines: &[String],
    close_hint: &str,
    accept_input: bool,
) -> bool {
    let pal = super::theme::active();
    let width = (screen_width() - 40.0).min(720.0);
    let wrap_w = width - 60.0;
    let line_h = scaled(18.0) * 1.32;
    let wrapped: Vec<String> = lines.iter().flat_map(|l| wrap_all(l, wrap_w, 18)).collect();
    let h =
        (wrapped.len() as f32 * line_h + 150.0).clamp(200.0, (screen_height() - 70.0).max(180.0));
    let area = modal_frame(title, width, h);
    let view_top = area.y + 10.0;
    let view_bottom = area.y + area.h - 68.0;
    let view_h = (view_bottom - view_top).max(30.0);
    let total_h = wrapped.len() as f32 * line_h;
    let max_scroll = (total_h - view_h).max(0.0);
    let mouse = mouse_position();
    let mp = vec2(mouse.0, mouse.1);
    let clicked = is_mouse_button_pressed(MouseButton::Left);
    let over = point_in(Rect::new(area.x, area.y, area.w, area.h), mp);
    if over {
        let wheel = mouse_wheel().1;
        if wheel > 0.01 {
            ui.modal_scroll = ui.modal_scroll.saturating_sub(54);
        } else if wheel < -0.01 {
            ui.modal_scroll = (ui.modal_scroll + 54).min(max_scroll as usize);
        }
    }
    ui.modal_scroll = ui.modal_scroll.min(max_scroll as usize);
    let content_rect = Rect::new(area.x, view_top, area.w - 4.0, view_h);
    let mut y = view_top + scaled(18.0) - ui.modal_scroll as f32;
    for line in &wrapped {
        if y >= view_top - line_h * 0.5 && y <= view_bottom + 2.0 {
            text(line, area.x + 4.0, y, 18.0, pal.text);
        }
        y += line_h;
    }
    if max_scroll > 0.0 {
        let track = Rect::new(content_rect.x + content_rect.w - 8.0, view_top, 8.0, view_h);
        draw_rectangle(
            track.x,
            track.y,
            track.w,
            track.h,
            super::theme::with_alpha(pal.void, 0.9),
        );
        draw_rectangle_lines(track.x, track.y, track.w, track.h, 1.0, pal.bronze);
        let thumb_h = (track.h * (view_h / total_h).min(1.0)).max(26.0);
        let t = (ui.modal_scroll as f32 / max_scroll).clamp(0.0, 1.0);
        draw_rectangle(
            track.x + 1.0,
            track.y + t * (track.h - thumb_h),
            track.w - 2.0,
            thumb_h,
            pal.gold,
        );
    }
    let btn = Rect::new(
        area.x + area.w / 2.0 - 110.0,
        area.y + area.h - 54.0,
        220.0,
        40.0,
    );
    let hover = point_in(btn, mp);
    let fill = if hover { pal.gold_hi } else { pal.gold };
    ui::beveled_panel(btn, fill, pal.bronze, false);
    text_centered(close_hint, btn.x + btn.w / 2.0, btn.y + 27.0, 18.0, pal.ink);
    accept_input
        && ((hover && clicked)
            || is_key_pressed(KeyCode::Enter)
            || is_key_pressed(KeyCode::Space)
            || is_key_pressed(KeyCode::Escape))
}

#[cfg(test)]
mod cover_tests {
    use super::*;

    #[test]
    fn cover_source_keeps_aspect_and_anchors_top() {
        // 16:9 con portada 646x430: se recorta por abajo, sin deformar.
        let r = cover_source_rect(646.0, 430.0, 1920.0, 1080.0);
        assert_eq!(r.x, 0.0);
        assert_eq!(r.y, 0.0);
        assert!((r.w - 646.0).abs() < 0.01);
        assert!((r.w / r.h - 16.0 / 9.0).abs() < 0.01);
        assert!(r.h < 430.0);
        // 4:3: se recorta por los lados y se centra horizontalmente.
        let r = cover_source_rect(646.0, 430.0, 1024.0, 768.0);
        assert_eq!(r.h, 430.0);
        assert!((r.w / r.h - 4.0 / 3.0).abs() < 0.01);
        assert!((r.x + r.w / 2.0 - 646.0 / 2.0).abs() < 0.01);
        // Misma proporción: usa toda la textura.
        let r = cover_source_rect(646.0, 430.0, 646.0, 430.0);
        assert_eq!((r.x, r.y, r.w, r.h), (0.0, 0.0, 646.0, 430.0));
    }
}
