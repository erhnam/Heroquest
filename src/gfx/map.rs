//! Render del tablero de juego.
//!
//! Arquitectura incremental (E6): la cámara (`layout_for_view`/`update_camera`)
//! se calcula aparte; `draw` orquesta una capa estática cacheada en
//! `RenderTarget` (fondo, suelo, niebla con memoria, muros, puertas y muebles)
//! y una capa dinámica (resaltados, luz, haces, entidades, aros, FX y cursor).
//! Los overlays de ficha viven en helpers por tipo (`draw_hero_overlays`,
//! `draw_ally_overlays`, `draw_enemy_overlays`). Las primitivas compartidas
//! con el editor y el resto de UI están en `assets` y `theme`.

use crate::entity::{Entity, EntityType};
use crate::game::{GameState, Phase};
use crate::map::{Tile, TrapType};
use macroquad::prelude::*;

use super::assets::{
    TileIcon, door_kind_icon, draw_door, draw_edge_door, draw_fit_outlined,
    draw_furniture_oriented, draw_furniture_oriented_outlined, draw_icon, furniture_icon,
    hero_icon, monster_icon, tile_icon, token_icon,
};
use super::state::UiState;
use super::theme::{self, Palette};

/// Geometría del tablero en píxeles (recalculada cada frame).
#[derive(Debug, Clone, Copy)]
pub struct BoardLayout {
    pub ox: f32,
    pub oy: f32,
    pub tile: f32,
}

pub fn layout_for(board_w: usize, board_h: usize, side_panel_w: f32) -> BoardLayout {
    layout_for_view(board_w, board_h, side_panel_w, 1.0, (0.0, 0.0))
}

/// Geometría del tablero aplicando zoom y paneo (mismo esquema que el editor).
pub fn layout_for_view(
    board_w: usize,
    board_h: usize,
    side_panel_w: f32,
    zoom: f32,
    pan: (f32, f32),
) -> BoardLayout {
    let top = super::toolbar::TOP_H;
    let avail_w = (screen_width() - side_panel_w - 20.0).max(200.0);
    let avail_h = (screen_height() - top - 34.0).max(200.0);
    let base = (avail_w / board_w as f32)
        .min(avail_h / board_h as f32)
        .clamp(8.0, 128.0);
    let tile = (base * zoom).clamp(4.0, 192.0);
    BoardLayout {
        ox: (screen_width() - side_panel_w - tile * board_w as f32) / 2.0 + pan.0,
        oy: top + (avail_h - tile * board_h as f32) / 2.0 + pan.1,
        tile,
    }
}

/// Zoom con rueda alrededor del cursor y paneo arrastrando con el botón
/// central, igual que en el editor de misiones. `0` restablece la vista.
pub fn update_camera(ui: &mut UiState, game: &GameState) {
    let side_panel = if ui.debug_revealed { 340.0 } else { 10.0 };
    let (mx, my) = mouse_position();
    let in_canvas = mx >= 8.0
        && mx <= screen_width() - side_panel - 8.0
        && my >= super::toolbar::TOP_H
        && my <= screen_height() - 30.0;
    if ui.modal != super::state::Modal::None {
        ui.map_pan_drag_last = None;
        return;
    }
    if is_mouse_button_pressed(MouseButton::Middle) {
        ui.map_pan_drag_last = Some((mx, my));
    }
    if is_mouse_button_down(MouseButton::Middle) {
        if let Some((lx, ly)) = ui.map_pan_drag_last {
            ui.map_pan.0 += mx - lx;
            ui.map_pan.1 += my - ly;
        }
        ui.map_pan_drag_last = Some((mx, my));
    } else {
        ui.map_pan_drag_last = None;
    }
    // Rueda: zoom alrededor del cursor, sin mover el punto bajo el ratón.
    let wheel = mouse_wheel().1;
    if in_canvas && wheel.abs() > 0.01 {
        let (w, h) = (game.board.map.width, game.board.map.height);
        let before = layout_for_view(w, h, side_panel, ui.map_zoom, ui.map_pan);
        let fx = (mx - before.ox) / before.tile;
        let fy = (my - before.oy) / before.tile;
        let factor = if wheel > 0.0 { 1.12 } else { 1.0 / 1.12 };
        ui.map_zoom = (ui.map_zoom * factor).clamp(0.4, 4.0);
        let after = layout_for_view(w, h, side_panel, ui.map_zoom, ui.map_pan);
        ui.map_pan.0 += mx - (after.ox + fx * after.tile);
        ui.map_pan.1 += my - (after.oy + fy * after.tile);
    }
    if is_key_pressed(KeyCode::Key0) {
        ui.map_zoom = 1.0;
        ui.map_pan = (0.0, 0.0);
        ui.map_pan_drag_last = None;
        ui.status = "Vista del mapa restablecida (zoom 100%).".to_string();
    }
}

pub fn pixel_to_cell(
    mx: f32,
    my: f32,
    layout: &BoardLayout,
    w: usize,
    h: usize,
) -> Option<(i32, i32)> {
    if mx < layout.ox || my < layout.oy {
        return None;
    }
    let cx = ((mx - layout.ox) / layout.tile) as i32;
    let cy = ((my - layout.oy) / layout.tile) as i32;
    if cx >= 0 && cy >= 0 && (cx as usize) < w && (cy as usize) < h {
        Some((cx, cy))
    } else {
        None
    }
}

fn tile_color(
    map: &crate::map::Map,
    x: i32,
    y: i32,
    ux: usize,
    uy: usize,
    palette: &Palette,
) -> Color {
    if !map.visible[uy][ux] {
        return palette.void;
    }
    match map.tile_at(x, y) {
        Some(Tile::Wall) => theme::lighten(palette.wall, 0.02, 0.02, 0.02),
        Some(Tile::Blocked) => theme::mix(palette.wall, palette.text_muted, 0.35),
        Some(Tile::Floor) => checker(x, y, palette),
        Some(Tile::Stairs) => palette.stairs,
        Some(Tile::Door { open: false }) => palette.door,
        Some(Tile::Door { open: true }) => theme::mix(palette.door, palette.wood_dark, 0.35),
        Some(Tile::SecretDoor { discovered, open }) => {
            if *discovered {
                if *open {
                    theme::mix(palette.secret, palette.arcane, 0.25)
                } else {
                    palette.secret
                }
            } else {
                theme::mix(palette.wall, palette.void, 0.25)
            }
        }
        Some(Tile::Trap {
            kind,
            discovered,
            active,
            ..
        }) => {
            if *active && *discovered {
                match kind {
                    TrapType::Acid => palette.arcane,
                    TrapType::Stalactite => palette.ice,
                    TrapType::WanderingMonster => palette.movement,
                    TrapType::Quicksand => palette.amber,
                    TrapType::Slide => theme::mix(palette.arcane, palette.text, 0.35),
                    _ => palette.trap_danger,
                }
            } else {
                checker(x, y, palette)
            }
        }
        Some(Tile::Pit {
            discovered, active, ..
        }) => {
            if *active && *discovered {
                theme::mix(palette.arcane, palette.void, 0.55)
            } else {
                checker(x, y, palette)
            }
        }
        None => palette.void,
    }
}

/// Color seguro de una casilla recordada: penumbra desaturada y sin
/// distinguir trampas/fosos/puertas secretas del suelo o muro genérico.
fn remembered_tile_color(
    map: &crate::map::Map,
    x: i32,
    y: i32,
    ux: usize,
    uy: usize,
    palette: &Palette,
) -> Color {
    if map.visible[uy][ux] {
        return tile_color(map, x, y, ux, uy, palette);
    }
    let base = match map.tile_at(x, y) {
        Some(Tile::Wall) | Some(Tile::Blocked) => palette.wall,
        Some(Tile::Door { .. }) | Some(Tile::SecretDoor { .. }) => palette.door,
        Some(Tile::Stairs)
        | Some(Tile::Floor)
        | Some(Tile::Trap { .. })
        | Some(Tile::Pit { .. }) => checker(x, y, palette),
        None => palette.void,
    };
    let grey = theme::desaturate(base, 0.75);
    theme::mix(grey, palette.void, 0.68)
}

/// ¿La casilla debe mostrar debajo el arte de la ficha de habitación?
/// Trampas, fosos y escaleras también son suelo de la sala: si se pintan
/// como suelo liso delatan su posición aunque no se hayan buscado.
pub fn tile_takes_room_art(tile: Tile) -> bool {
    matches!(
        tile,
        Tile::Floor | Tile::Trap { .. } | Tile::Pit { .. } | Tile::Stairs
    )
}

/// Pinta la porción visible de una celda del PNG de un tile de habitación.
fn draw_room_tile_cell(
    assets: &super::assets::Assets,
    room_tile: &crate::map::RoomTile,
    x: i32,
    y: i32,
    px: f32,
    py: f32,
    tile: f32,
) -> bool {
    let Some(path) = crate::map::room_tile::room_tile_path(&room_tile.image) else {
        return false;
    };
    let Some(tex) = assets.get(path) else {
        return false;
    };
    let Some((u0, v0, u1, v1)) = crate::map::room_tile::rotated_source_uv(
        room_tile.rotation,
        room_tile.w,
        room_tile.h,
        x - room_tile.x,
        y - room_tile.y,
    ) else {
        return false;
    };
    let tw = tex.width();
    let th = tex.height();
    draw_texture_ex(
        &tex,
        px,
        py,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(tile, tile)),
            source: Some(Rect::new(u0 * tw, v0 * th, (u1 - u0) * tw, (v1 - v0) * th)),
            // La UV elige la casilla de origen ya girada como bloque; el
            // contenido de la casilla también gira para rotar toda la ficha.
            rotation: (room_tile.rotation % 360) as f32 * std::f32::consts::PI / 180.0,
            pivot: Some(vec2(px + tile / 2.0, py + tile / 2.0)),
            ..Default::default()
        },
    );
    true
}

fn checker(x: i32, y: i32, palette: &Palette) -> Color {
    if (x + y) % 2 == 0 {
        palette.floor_a
    } else {
        palette.floor_b
    }
}

/// Resaltado de casilla con relleno suave y borde cálido/frío, con un leve
/// bisel interior para que se lea como ficha de mesa y no como un tinte plano.
fn draw_cell_highlight(px: f32, py: f32, tile: f32, fill: Color, border: Color) {
    let inset = (tile * 0.045).clamp(1.0, 2.5);
    let size = (tile - inset * 2.0).max(1.0);
    draw_rectangle(px + inset, py + inset, size, size, fill);
    let line = (tile * 0.024).clamp(1.0, 1.8);
    draw_rectangle_lines(px + inset, py + inset, size, size, line, border);
    let hi = theme::with_alpha(border, 0.45);
    draw_line(
        px + inset + line,
        py + inset + line,
        px + inset + size - line,
        py + inset + line,
        1.0,
        hi,
    );
    draw_line(
        px + inset + line,
        py + inset + line,
        px + inset + line,
        py + inset + size - line,
        1.0,
        hi,
    );
}

/// Aro limpio: una sola línea de color con base oscura para que destaque
/// sobre el arte pintado sin superponer dos aros finos.
fn draw_clear_ring(cx: f32, cy: f32, radius: f32, thickness: f32, color: Color) {
    let pal = theme::active();
    draw_circle_lines(
        cx,
        cy,
        radius,
        thickness + 2.0,
        theme::with_alpha(pal.void, 0.55),
    );
    draw_circle_lines(cx, cy, radius, thickness, color);
}

/// Aro de ficha: halo exterior ancho y translúcido + una sola línea nítida.
fn draw_token_ring(cx: f32, cy: f32, radius: f32, thickness: f32, color: Color) {
    draw_circle_lines(
        cx,
        cy,
        radius,
        thickness + 5.0,
        theme::with_alpha(color, 0.16),
    );
    draw_clear_ring(cx, cy, radius, thickness, color);
}

/// Marca en forma de rombo (enemigo/ataque/selección): complementa el color
/// para que el estado se distinga también sin percibir el tono.
fn draw_diamond_marker(cx: f32, cy: f32, r: f32, color: Color) {
    let top = vec2(cx, cy - r);
    let right = vec2(cx + r * 0.72, cy);
    let bottom = vec2(cx, cy + r);
    let left = vec2(cx - r * 0.72, cy);
    draw_triangle(top, right, bottom, color);
    draw_triangle(top, left, bottom, color);
}

/// Marca triangular (aliados): distinta del rombo de enemigos/ataque.
fn draw_triangle_marker(cx: f32, cy: f32, r: f32, color: Color) {
    draw_triangle(
        vec2(cx, cy + r),
        vec2(cx - r * 0.85, cy - r * 0.65),
        vec2(cx + r * 0.85, cy - r * 0.65),
        color,
    );
}

/// Segmento de muro o dintel con sombra de base y bisel (luz arriba/izquierda).
fn draw_wall_segment(px: f32, py: f32, tile: f32, dir: u8, wall_w: f32, wall_col: Color) {
    let pal = theme::active();
    let (x, y, w, h) = if dir == 0 {
        (px + tile - wall_w / 2.0, py, wall_w, tile)
    } else {
        (px, py + tile - wall_w / 2.0, tile, wall_w)
    };
    draw_rectangle(
        x - 1.0,
        y - 1.0,
        w + 2.0,
        h + 2.0,
        theme::with_alpha(pal.void, 0.50),
    );
    draw_rectangle(x, y, w, h, wall_col);
    let hi = theme::with_alpha(theme::lighten(wall_col, 0.20, 0.17, 0.14), 0.85);
    let lo = theme::with_alpha(pal.void, 0.35);
    let bevel = (wall_w * 0.34).clamp(0.8, 2.2);
    let edge = (wall_w * 0.26).clamp(0.6, 1.2);
    if dir == 0 {
        draw_rectangle(x, y, bevel, h, hi);
        draw_rectangle(x + w - edge, y, edge, h, lo);
    } else {
        draw_rectangle(x, y, w, bevel, hi);
        draw_rectangle(x, y + h - edge, w, edge, lo);
    }
}

fn attack_ring_color(ui: &UiState) -> Color {
    theme::palette(ui.high_contrast, ui.colorblind).attack
}

fn glyph_for_tile(map: &crate::map::Map, x: i32, y: i32) -> Option<(&'static str, Color)> {
    match map.tile_at(x, y) {
        Some(Tile::Stairs) => Some(("<", WHITE)),
        Some(Tile::Door { open: false }) => Some(("D", BLACK)),
        Some(Tile::Door { open: true }) => Some(("d", BLACK)),
        Some(Tile::SecretDoor {
            discovered: true,
            open,
        }) => Some((if *open { "s" } else { "S" }, WHITE)),
        Some(Tile::Trap {
            kind,
            discovered: true,
            active: true,
            identified,
        }) => {
            if !identified {
                return Some(("?", WHITE));
            }
            let symbol = match kind {
                TrapType::Spear => "^",
                TrapType::FallingBlock => "B",
                TrapType::SwingingAxe => "x",
                TrapType::PendulumTrigger => "=",
                TrapType::PendulumArea => "&",
                TrapType::Acid => "~",
                TrapType::Pit => "O",
                TrapType::MovingBlock => "%",
                TrapType::Vine => "v",
                TrapType::Stalactite => "t",
                TrapType::WanderingMonster => "w",
                TrapType::Quicksand => "q",
                TrapType::Slide => "l",
            };
            Some((symbol, WHITE))
        }
        Some(Tile::Pit {
            discovered: true,
            active: true,
            identified,
        }) => Some(if *identified {
            ("O", WHITE)
        } else {
            ("?", WHITE)
        }),
        _ => None,
    }
}

/// PNG asociado a la casilla (trampas descubiertas, fosos, escalera,
/// bloqueo, puerta secreta) o `None` si sigue con color + letra.
/// Las puertas normales van aparte (`draw_door`) porque se rotan según
/// la orientación del paso.
fn icon_for_tile(map: &crate::map::Map, x: i32, y: i32) -> Option<&'static str> {
    match map.tile_at(x, y) {
        Some(Tile::SecretDoor {
            discovered: true, ..
        }) => Some(tile_icon(TileIcon::SecretClosed)),
        Some(Tile::Trap {
            kind,
            discovered: true,
            active: true,
            identified,
        }) => Some(if *identified {
            tile_icon(TileIcon::Trap(*kind))
        } else {
            // Marcada al buscar pero sin identificar: no se sabe cuál es
            // hasta que se activa.
            tile_icon(TileIcon::Undiscovered)
        }),
        Some(Tile::Pit {
            discovered: true,
            active: true,
            identified,
        }) => Some(if *identified {
            tile_icon(TileIcon::Pit)
        } else {
            // Foso marcado pero sin identificar (igual que las trampas).
            tile_icon(TileIcon::Undiscovered)
        }),
        Some(Tile::Stairs) => Some(tile_icon(TileIcon::Stairs)),
        Some(Tile::Blocked) => Some(tile_icon(TileIcon::Blocked)),
        _ => None,
    }
}

/// Orientación de la puerta: el arte ya es una barra horizontal (dintel).
/// Si el muro que atraviesa es vertical (hay muro al Norte o al Sur y no
/// al Este/Oeste), se gira 90° para cubrir el hueco. Se miran los muros
/// (no el paso) para que dos puertas contiguas roten igual que una sola.
/// Paredes, bloqueos, fuera del mapa y secretas cerradas = muro.
fn door_should_rotate(map: &crate::map::Map, x: i32, y: i32) -> bool {
    let wall = |x: i32, y: i32| {
        matches!(
            map.tile_at(x, y),
            Some(Tile::Wall)
                | Some(Tile::Blocked)
                | Some(Tile::SecretDoor { open: false, .. })
                | None
        )
    };
    (wall(x, y - 1) || wall(x, y + 1)) && !(wall(x - 1, y) || wall(x + 1, y))
}

/// Bloques rectangulares completos de casillas que cumplen `matches`.
/// Las casillas que no forman un rectángulo completo (p. ej. una L) se omiten.
fn connected_rect_blocks(
    tiles: &[Tile],
    width: usize,
    height: usize,
    matches: impl Fn(Tile) -> bool,
) -> Vec<(i32, i32, u32, u32)> {
    let tile_at = |x: i32, y: i32| -> Option<Tile> {
        if x < 0 || y < 0 || x >= width as i32 || y >= height as i32 {
            return None;
        }
        tiles.get(y as usize * width + x as usize).copied()
    };
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for y in 0..height as i32 {
        for x in 0..width as i32 {
            if !tile_at(x, y).is_some_and(&matches) || !seen.insert((x, y)) {
                continue;
            }
            let mut stack = vec![(x, y)];
            let (mut x0, mut y0, mut x1, mut y1) = (x, y, x, y);
            let mut n = 0;
            while let Some((cx, cy)) = stack.pop() {
                n += 1;
                x0 = x0.min(cx);
                y0 = y0.min(cy);
                x1 = x1.max(cx);
                y1 = y1.max(cy);
                for (nx, ny) in [(cx + 1, cy), (cx - 1, cy), (cx, cy + 1), (cx, cy - 1)] {
                    if tile_at(nx, ny).is_some_and(&matches) && seen.insert((nx, ny)) {
                        stack.push((nx, ny));
                    }
                }
            }
            let (w, h) = ((x1 - x0 + 1) as u32, (y1 - y0 + 1) as u32);
            if n as u32 == w * h {
                out.push((x0, y0, w, h));
            }
        }
    }
    out
}

/// Bloques de escalera conectados (para dibujar un solo PNG por bloque).
pub(crate) fn stairs_blocks_for_tiles(
    tiles: &[Tile],
    width: usize,
    height: usize,
) -> Vec<(i32, i32, u32, u32)> {
    connected_rect_blocks(tiles, width, height, |t| matches!(t, Tile::Stairs))
}

/// Bloques de foso de 2x1, 1x2 o 2x2 (para usar el icono combinado).
pub(crate) fn pit_blocks_for_tiles(
    tiles: &[Tile],
    width: usize,
    height: usize,
) -> Vec<(i32, i32, u32, u32)> {
    connected_rect_blocks(tiles, width, height, |t| matches!(t, Tile::Pit { .. }))
        .into_iter()
        .filter(|&(_, _, w, h)| matches!((w, h), (2, 1) | (1, 2) | (2, 2)))
        .collect()
}

/// Bloques de bloqueo doble de 2x1 o 1x2.
pub(crate) fn blocked_blocks_for_tiles(
    tiles: &[Tile],
    width: usize,
    height: usize,
) -> Vec<(i32, i32, u32, u32)> {
    connected_rect_blocks(tiles, width, height, |t| matches!(t, Tile::Blocked))
        .into_iter()
        .filter(|&(_, _, w, h)| matches!((w, h), (2, 1) | (1, 2)))
        .collect()
}

/// Cuartos de vuelta efectivos para un arte de 2x1 colocado en un bloque
/// horizontal o vertical (aunque el mapa no traiga `[TILE_ROT]`).
pub(crate) fn block_art_quarter_turns(w: u32, h: u32, rotation: u16) -> u8 {
    let q = ((rotation / 90) % 4) as u8;
    if w == h {
        return q;
    }
    let vertical = h > w;
    if vertical != q.is_multiple_of(2) {
        q
    } else {
        (q + 1) % 4
    }
}

/// Orientación de un mueble: `giro=90|180|270` manda; el potro va girado
/// 180º y los tronos apoyan el respaldo en la pared más cercana.
fn furniture_turns(map: &crate::map::Map, furniture: &crate::map::Furniture) -> u8 {
    if let Some(r) = furniture.rotation {
        return r;
    }
    let fname = furniture.name.to_lowercase();
    if fname.contains("potro") {
        2
    } else if fname.contains("trono") {
        let wall = |dx: i32, dy: i32| {
            let (nx, ny) = (furniture.x + dx, furniture.y + dy);
            matches!(
                map.tile_at(nx, ny),
                Some(Tile::Wall) | Some(Tile::Blocked) | None
            ) || map.edge_blocked(furniture.x, furniture.y, nx, ny)
        };
        if wall(0, -1) {
            0
        } else if wall(1, 0) {
            1
        } else if wall(0, 1) {
            2
        } else if wall(-1, 0) {
            3
        } else {
            0
        }
    } else {
        0
    }
}

fn stairs_blocks(map: &crate::map::Map) -> Vec<(i32, i32, u32, u32)> {
    stairs_blocks_for_tiles(&map.tiles, map.width, map.height)
}

/// PNG de escalera según la huella del bloque (2x2, 5x1, 3x1, 2x1...).
/// Lo de 1xN vertical se rota al dibujar.
pub(crate) fn stairs_art(w: u32, h: u32) -> Option<TileIcon> {
    match (w, h) {
        (2, 2) => Some(TileIcon::Stairs),
        (5, 1) | (1, 5) => Some(TileIcon::StairsLong),
        (3, 1) | (1, 3) => Some(TileIcon::StairsShort),
        (2, 1) | (1, 2) => Some(TileIcon::StairsWide),
        _ => None,
    }
}

/// Lados del borde de la región alcanzable que lindan con casillas fuera de
/// ella: [Este, Oeste, Sur, Norte].
fn reach_boundary_sides(
    cells: &std::collections::HashSet<(i32, i32)>,
    x: i32,
    y: i32,
) -> [bool; 4] {
    [
        !cells.contains(&(x + 1, y)),
        !cells.contains(&(x - 1, y)),
        !cells.contains(&(x, y + 1)),
        !cells.contains(&(x, y - 1)),
    ]
}

/// Resaltado de alcance como región: relleno suave por casilla y un único
/// borde en los lados que lindan con casillas no alcanzables. Evita el ruido
/// de marco+brillo en cada casilla y deja limpio el arte del tablero.
fn draw_reach_region(
    layout: &BoardLayout,
    cells: &std::collections::HashSet<(i32, i32)>,
    fill: Color,
    edge: Color,
) {
    let tile = layout.tile;
    for &(x, y) in cells {
        let px = layout.ox + x as f32 * tile;
        let py = layout.oy + y as f32 * tile;
        draw_rectangle(px, py, tile, tile, fill);
    }
    let line_w = (tile * 0.045).clamp(1.5, 3.0);
    let under = theme::with_alpha(theme::active().void, 0.42);
    for &(x, y) in cells {
        let px = layout.ox + x as f32 * tile;
        let py = layout.oy + y as f32 * tile;
        let [east, west, south, north] = reach_boundary_sides(cells, x, y);
        let seg = |x0: f32, y0: f32, x1: f32, y1: f32| {
            draw_line(x0, y0, x1, y1, line_w + 1.5, under);
            draw_line(x0, y0, x1, y1, line_w, edge);
        };
        if north {
            seg(px, py, px + tile, py);
        }
        if south {
            seg(px, py + tile, px + tile, py + tile);
        }
        if west {
            seg(px, py, px, py + tile);
        }
        if east {
            seg(px + tile, py, px + tile, py + tile);
        }
    }
}

/// Capa de resaltados de suelo: va después del suelo/arte de sala y antes de
/// muros, muebles y fichas para no teñir el arte ni las entidades.
fn draw_floor_highlights(
    game: &GameState,
    ui: &UiState,
    layout: &BoardLayout,
    map: &crate::map::Map,
    palette: &Palette,
) {
    let tile = layout.tile;
    if game.phase != Phase::HeroTurn {
        // Los flashes de eventos sí se muestran también en otras fases.
        draw_floor_flashes(ui, layout);
        return;
    }
    let Some(hero) = game.current_hero() else {
        draw_floor_flashes(ui, layout);
        return;
    };
    if ui.mode == super::state::InputMode::Abrojos {
        for pos in &hero.passed_squares {
            if !map.is_visible(pos.x, pos.y) || game.board.abrojos_at(*pos) {
                continue;
            }
            let px = layout.ox + pos.x as f32 * tile;
            let py = layout.oy + pos.y as f32 * tile;
            draw_cell_highlight(
                px,
                py,
                tile,
                theme::with_alpha(palette.amber, 0.28),
                theme::with_alpha(palette.amber, 0.72),
            );
        }
    }
    if ui.mode == super::state::InputMode::SmokeBomb {
        for entity in game.board.entities.iter().filter(|e| {
            e.is_enemy()
                && e.is_alive()
                && !e.smoked
                && hero.position.is_orthogonal_adjacent(&e.position)
        }) {
            let cx = layout.ox + (entity.position.x as f32 + 0.5) * tile;
            let cy = layout.oy + (entity.position.y as f32 + 0.5) * tile;
            draw_clear_ring(
                cx,
                cy,
                tile * 0.45,
                2.0,
                theme::with_alpha(palette.text, 0.9),
            );
        }
    }
    let steps = game.movement_preview_steps();
    if steps > 0 {
        let mut cells = std::collections::HashSet::new();
        for (x, y) in game.board.reachable_cells(hero.id, steps) {
            if map.is_visible(x, y) {
                cells.insert((x, y));
            }
        }
        if !cells.is_empty() {
            draw_reach_region(layout, &cells, palette.reach_fill, palette.reach_edge);
        }
    }
    // Objetivos atacables: tinte suave en el suelo; el aro con rombos va
    // encima de la ficha para que se lea siempre.
    for id in game.valid_attack_targets() {
        if let Some(enemy) = game.board.entity(id) {
            if !map.is_visible(enemy.position.x, enemy.position.y) {
                continue;
            }
            let px = layout.ox + enemy.position.x as f32 * tile;
            let py = layout.oy + enemy.position.y as f32 * tile;
            draw_rectangle(
                px + 1.0,
                py + 1.0,
                tile - 2.0,
                tile - 2.0,
                theme::with_alpha(palette.attack, 0.12),
            );
        }
    }
    // Camino arrastrado: números de paso sobre el suelo, antes de las fichas.
    if ui.drag_path.len() > 1 {
        for (i, (x, y)) in ui.drag_path.iter().enumerate().skip(1) {
            if *x < 0 || *y < 0 || (*x as usize) >= map.width || (*y as usize) >= map.height {
                continue;
            }
            if !map.is_visible(*x, *y) {
                continue;
            }
            let px = layout.ox + *x as f32 * tile;
            let py = layout.oy + *y as f32 * tile;
            draw_rectangle(
                px + 1.0,
                py + 1.0,
                tile - 2.0,
                tile - 2.0,
                theme::with_alpha(palette.text, 0.35),
            );
            draw_rectangle_lines(
                px + 1.0,
                py + 1.0,
                tile - 2.0,
                tile - 2.0,
                1.0,
                theme::with_alpha(palette.text, 0.60),
            );
            let n = i.to_string();
            let dims = measure_text(&n, None, (tile * 0.5) as u16, 1.0);
            draw_text(
                &n,
                px + (tile - dims.width) / 2.0,
                py + tile * 0.72,
                tile * 0.5,
                palette.void,
            );
        }
    }
    draw_floor_flashes(ui, layout);
}

/// Destellos de casilla (paso/evento): tinte suave a nivel de suelo para no
/// colorear muebles ni fichas.
fn draw_floor_flashes(ui: &UiState, layout: &BoardLayout) {
    let tile = layout.tile;
    for anim in &ui.anims {
        let alpha = (anim.ttl / 0.8).clamp(0.0, 1.0) * 0.45;
        let (px, py) = (
            layout.ox + anim.cell.0 as f32 * tile,
            layout.oy + anim.cell.1 as f32 * tile,
        );
        draw_rectangle(
            px,
            py,
            tile,
            tile,
            theme::with_alpha(anim.color, alpha / anim.color.a.max(0.001)),
        );
    }
}

fn draw_static_world(
    game: &GameState,
    ui: &UiState,
    layout: &BoardLayout,
    map: &crate::map::Map,
    palette: &Palette,
    assets: &super::assets::Assets,
) {
    let tile = layout.tile;
    let board_w = map.width as f32 * tile;
    let board_h = map.height as f32 * tile;
    // Límites visibles para no dibujar celdas fuera de pantalla (culling).
    let view_top = super::toolbar::TOP_H;
    let min_cx = ((0.0 - layout.ox) / tile).floor() as i32 - 1;
    let max_cx = ((screen_width() - layout.ox) / tile).ceil() as i32 + 1;
    let min_cy = ((view_top - layout.oy) / tile).floor() as i32 - 1;
    let max_cy = ((screen_height() - layout.oy) / tile).ceil() as i32 + 1;
    let x_lo = min_cx.max(0);
    let x_hi = max_cx.min(map.width as i32);
    let y_lo = min_cy.max(0);
    let y_hi = max_cy.min(map.height as i32);
    // Mesa oscura alrededor del tablero y marco con sombra proyectada.
    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), palette.void);
    draw_rectangle(
        0.0,
        super::toolbar::TOP_H,
        screen_width(),
        (screen_height() - super::toolbar::TOP_H).max(0.0),
        palette.bg,
    );
    let frame_pad = (tile * 0.20).clamp(4.0, 14.0);
    let fx = layout.ox - frame_pad;
    let fy = layout.oy - frame_pad;
    let fw = board_w + frame_pad * 2.0;
    let fh = board_h + frame_pad * 2.0;
    draw_rectangle(fx + 6.0, fy + 7.0, fw, fh, palette.shadow_deep);
    draw_rectangle(fx, fy, fw, fh, palette.panel);
    let frame_hi = theme::with_alpha(theme::lighten(palette.panel, 0.16, 0.13, 0.10), 0.75);
    draw_rectangle(fx + 2.0, fy + 2.0, fw - 4.0, 1.5, frame_hi);
    draw_rectangle(fx + 2.0, fy + 2.0, 1.5, fh - 4.0, frame_hi);
    draw_rectangle(
        fx + 2.0,
        fy + fh - 3.5,
        fw - 4.0,
        1.5,
        theme::with_alpha(palette.void, 0.38),
    );
    draw_rectangle(
        fx + fw - 3.5,
        fy + 2.0,
        1.5,
        fh - 4.0,
        theme::with_alpha(palette.void, 0.38),
    );
    draw_rectangle_lines(fx, fy, fw, fh, 2.0, palette.bronze);
    draw_rectangle_lines(
        layout.ox,
        layout.oy,
        board_w,
        board_h,
        2.0,
        theme::with_alpha(palette.void, 0.4),
    );
    // Escaleras, fosos y bloqueos multipieza: un solo PNG por bloque
    // rectangular visible (2x2, 5x1, foso 2x1/2x2, bloqueo doble...).
    let blocks = stairs_blocks(map);
    let mut covered: std::collections::HashSet<(i32, i32)> = std::collections::HashSet::new();
    let mut spanning: Vec<(i32, i32, u32, u32, TileIcon)> = Vec::new();
    let mut push_spanning = |bx: i32, by: i32, w: u32, h: u32, art: TileIcon| {
        for y in by..by + h as i32 {
            for x in bx..bx + w as i32 {
                if !map.is_visible(x, y) {
                    return;
                }
            }
        }
        for y in by..by + h as i32 {
            for x in bx..bx + w as i32 {
                covered.insert((x, y));
            }
        }
        spanning.push((bx, by, w, h, art));
    };
    for (bx, by, w, h) in blocks {
        if let Some(art) = stairs_art(w, h) {
            push_spanning(bx, by, w, h, art);
        }
    }
    for (bx, by, w, h) in pit_blocks_for_tiles(&map.tiles, map.width, map.height) {
        let all_identified = (by..by + h as i32).all(|y| {
            (bx..bx + w as i32).all(|x| {
                matches!(
                    map.tile_at(x, y),
                    Some(Tile::Pit {
                        discovered: true,
                        active: true,
                        identified: true,
                    })
                )
            })
        });
        if all_identified {
            let art = if w == 2 && h == 2 {
                TileIcon::PitSquare
            } else {
                TileIcon::PitDouble
            };
            push_spanning(bx, by, w, h, art);
        }
    }
    for (bx, by, w, h) in blocked_blocks_for_tiles(&map.tiles, map.width, map.height) {
        let all_blocked = (by..by + h as i32)
            .all(|y| (bx..bx + w as i32).all(|x| matches!(map.tile_at(x, y), Some(Tile::Blocked))));
        if all_blocked {
            push_spanning(bx, by, w, h, TileIcon::BlockedDouble);
        }
    }
    for y in y_lo..y_hi {
        for x in x_lo..x_hi {
            let px = layout.ox + x as f32 * tile;
            let py = layout.oy + y as f32 * tile;
            let ux = x as usize;
            let uy = y as usize;
            let visible = map.is_visible(x, y);
            let remembered = !visible
                && ui
                    .seen
                    .get(uy)
                    .and_then(|row| row.get(ux))
                    .copied()
                    .unwrap_or(false);
            let base_color = if visible {
                tile_color(map, x, y, ux, uy, palette)
            } else if remembered {
                remembered_tile_color(map, x, y, ux, uy, palette)
            } else {
                palette.void
            };
            draw_rectangle(px, py, tile, tile, base_color);
            if (visible || remembered)
                && map.tile_at(x, y).is_some_and(|t| tile_takes_room_art(*t))
                && let Some(rt) = map.room_tile_at_cell(x, y)
            {
                draw_room_tile_cell(assets, rt, x, y, px, py, tile);
            }
            // Una puerta se ve cuando el héroe ve su casilla. Las secretas
            // descubiertas siguen visibles aunque el resto de la niebla no.
            let discovered_secret = matches!(
                map.tile_at(x, y),
                Some(Tile::SecretDoor {
                    discovered: true,
                    ..
                })
            );
            if map.is_visible(x, y) || discovered_secret {
                let mut icon_done = false;
                // Escalera multipieza: el PNG cubre todo el bloque (una vez).
                if covered.contains(&(x, y)) {
                    icon_done = true;
                }
                // Puertas normales: PNG rotado según la orientación del paso.
                if let Some(open) = match map.tile_at(x, y) {
                    Some(Tile::Door { open }) => Some(*open),
                    _ => None,
                } {
                    let path = tile_icon(if open {
                        TileIcon::DoorOpen
                    } else {
                        TileIcon::DoorClosed
                    });
                    icon_done =
                        draw_door(assets, path, px, py, tile, door_should_rotate(map, x, y));
                }
                if !icon_done && map.tunnel_at(x, y).is_some() {
                    icon_done = draw_icon(assets, tile_icon(TileIcon::IceTunnel), px, py, tile);
                }
                if !icon_done && map.trapdoor_at(x, y).is_some() {
                    icon_done = draw_icon(assets, tile_icon(TileIcon::Trapdoor), px, py, tile);
                }
                if !icon_done && let Some(side) = map.portal_side_at(x, y) {
                    let art = match side {
                        crate::map::PortalSide::A => TileIcon::TeleportA,
                        crate::map::PortalSide::B => TileIcon::TeleportB,
                    };
                    icon_done = draw_icon(assets, tile_icon(art), px, py, tile);
                }
                if !icon_done && let Some(path) = icon_for_tile(map, x, y) {
                    let rot = map.tile_rotation_at(x, y);
                    icon_done = draw_furniture_oriented(
                        assets,
                        path,
                        px,
                        py,
                        tile,
                        tile,
                        (rot / 90) as u8,
                        WHITE,
                    );
                }
                if !icon_done && let Some((glyph, color)) = glyph_for_tile(map, x, y) {
                    draw_text(glyph, px + tile * 0.30, py + tile * 0.70, tile * 0.5, color);
                }
                // Letras de plano (A, B, C…): solo para el mentor con F2.
                if let Some(label) = map.label_at(x, y).filter(|_| ui.debug_revealed) {
                    let lw = tile * 0.34;
                    draw_rectangle(px + 2.0, py + 2.0, lw, lw, palette.wood_dark);
                    draw_rectangle_lines(px + 2.0, py + 2.0, lw, lw, 1.0, palette.debug_gold);
                    draw_text(
                        label,
                        px + 4.0,
                        py + 2.0 + lw * 0.82,
                        lw * 0.82,
                        palette.debug_gold,
                    );
                }
                if game.board.loot_at(x, y).is_some()
                    && !draw_icon(assets, tile_icon(TileIcon::Loot), px, py, tile)
                {
                    draw_text(
                        "$",
                        px + tile * 0.32,
                        py + tile * 0.68,
                        tile * 0.45,
                        palette.gold,
                    );
                }
                if game.board.abrojos_at(crate::entity::Position::new(x, y)) {
                    let drawn = super::assets::furniture_icon("abrojos")
                        .is_some_and(|path| draw_icon(assets, path, px, py, tile));
                    if !drawn {
                        draw_circle_lines(
                            px + tile / 2.0,
                            py + tile / 2.0,
                            tile * 0.30,
                            2.0,
                            palette.debug_gold,
                        );
                    }
                }
                if let Some(ice) = game.board.ice_cell_at(x, y) {
                    let fill = match ice.kind {
                        crate::game::board::IceKind::Solid => palette.ice,
                        crate::game::board::IceKind::Bridge => theme::with_alpha(palette.ice, 0.78),
                    };
                    draw_rectangle(px + 1.0, py + 1.0, tile - 2.0, tile - 2.0, fill);
                    draw_rectangle_lines(
                        px + 1.0,
                        py + 1.0,
                        tile - 2.0,
                        tile - 2.0,
                        2.0,
                        theme::lighten(palette.ice, 0.10, 0.06, 0.0),
                    );
                    if ice.skulls > 0 {
                        let label = format!("{}/5", ice.skulls);
                        draw_text(
                            &label,
                            px + tile * 0.14,
                            py + tile * 0.62,
                            tile * 0.30,
                            theme::mix(palette.void, palette.arcane, 0.25),
                        );
                    }
                }
            }
            // Celdas recordadas: penumbra desaturada, sin iconos ni detalles
            // que delaten trampas, puertas secretas o entes no activos.
            if remembered {
                let shade = theme::with_alpha(theme::mix(palette.void, palette.wall, 0.35), 0.72);
                draw_rectangle(px, py, tile, tile, shade);
            }
            // Cuadrícula tenue: solo cuando la casilla es suficientemente
            // grande; a tamaños pequeños el ruido tapa el dibujo.
            if tile >= 18.0 {
                let grid_dark = theme::with_alpha(palette.void, 0.30);
                let grid_hi = theme::with_alpha(palette.text, 0.09);
                draw_line(
                    px,
                    py + tile - 0.5,
                    px + tile,
                    py + tile - 0.5,
                    1.0,
                    grid_dark,
                );
                draw_line(
                    px + tile - 0.5,
                    py,
                    px + tile - 0.5,
                    py + tile,
                    1.0,
                    grid_dark,
                );
                if map.is_visible(x, y) && matches!(map.tile_at(x, y), Some(Tile::Floor)) {
                    draw_line(px + 0.5, py + 0.5, px + tile - 0.5, py + 0.5, 1.0, grid_hi);
                    draw_line(px + 0.5, py + 0.5, px + 0.5, py + tile - 0.5, 1.0, grid_hi);
                }
            }
        }
    }

    // Muros y puertas de borde (modelo del tablero): se dibujan entre
    // casillas, así las salas conservan el tamaño exacto del plano.
    let wall_w = (tile * 0.11).max(2.0);
    let wall_col = theme::lighten(palette.wall, 0.08, 0.07, 0.06);
    for y in y_lo..y_hi {
        for x in x_lo..x_hi {
            let here_visible = map.is_visible(x, y);
            let px = layout.ox + x as f32 * tile;
            let py = layout.oy + y as f32 * tile;
            for dir in 0..2u8 {
                let (nx, ny) = crate::map::Map::edge_neighbor(x, y, dir);
                if map.tile_at(nx, ny).is_none() {
                    continue;
                }
                let nb_visible = map.is_visible(nx, ny);
                // El borde se dibuja si se ve cualquiera de las dos casillas:
                // así la puerta aparece al asomarse al pasillo, al abrir una
                // sala o al revelarse la habitación, pero no flota en la niebla.
                if !here_visible && !nb_visible {
                    let here_seen = ui
                        .seen
                        .get(y as usize)
                        .and_then(|r| r.get(x as usize))
                        .copied()
                        .unwrap_or(false);
                    let nb_seen = ny >= 0
                        && nx >= 0
                        && ui
                            .seen
                            .get(ny as usize)
                            .and_then(|r| r.get(nx as usize))
                            .copied()
                            .unwrap_or(false);
                    if !(here_seen || nb_seen) {
                        continue;
                    }
                    // Muro recordado en penumbra: sin revelar puertas ni
                    // secretas ni el estado abierto/cerrado.
                    if map.door_between(x, y, nx, ny).is_some() || map.edge_blocked(x, y, nx, ny) {
                        let dark = theme::mix(wall_col, palette.void, 0.62);
                        draw_wall_segment(px, py, tile, dir, wall_w, dark);
                    }
                    continue;
                }
                if let Some(i) = map.door_between(x, y, nx, ny) {
                    let d = &map.doors[i];
                    // Una puerta secreta sin descubrir debe verse exactamente
                    // como un muro normal: ni más ancha ni con contorno.
                    if d.secret && !d.open {
                        draw_wall_segment(px, py, tile, dir, wall_w, wall_col);
                        continue;
                    }
                    // Puerta secreta revelada (o abierta): se dibuja igual que
                    // en el editor, con su ficha de casilla completa.
                    if d.secret || d.was_secret {
                        // La puerta secreta conserva siempre su ficha original,
                        // también al abrirse (no cambia a la variante verde).
                        if draw_icon(
                            assets,
                            tile_icon(TileIcon::SecretClosed),
                            px + 1.0,
                            py + 1.0,
                            tile - 2.0,
                        ) {
                            continue;
                        }
                    }
                    // Las puertas dobles ocupan dos bordes contiguos: se
                    // dibujan una sola vez desde la casilla ancla (menor x/y).
                    if d.double {
                        let prev = if d.dir == 0 {
                            (d.x, d.y - 1)
                        } else {
                            (d.x - 1, d.y)
                        };
                        if map
                            .doors
                            .iter()
                            .any(|o| o.double && o.dir == d.dir && o.x == prev.0 && o.y == prev.1)
                        {
                            continue;
                        }
                    }
                    let path = if d.double {
                        "images/Doors/Door_Double.png"
                    } else {
                        door_kind_icon(d.kind, d.open)
                    };
                    let tint = if d.open {
                        theme::with_alpha(palette.text, 0.72)
                    } else {
                        WHITE
                    };
                    if draw_edge_door(assets, path, px, py, tile, dir, d.double, tint) {
                        continue;
                    }
                    let (dx, dy, bw, bh) = if dir == 0 {
                        (px + tile - wall_w, py + 2.0, wall_w * 2.0, tile - 4.0)
                    } else {
                        (px + 2.0, py + tile - wall_w, tile - 4.0, wall_w * 2.0)
                    };
                    let color = if d.open {
                        theme::mix(palette.door, palette.wood_dark, 0.35)
                    } else {
                        palette.door
                    };
                    draw_rectangle(dx + 1.0, dy + 1.0, bw, bh, palette.shadow_soft);
                    draw_rectangle(dx, dy, bw, bh, color);
                    if !d.open {
                        draw_rectangle(
                            dx + 1.0,
                            dy + 1.0,
                            (bw - 2.0).max(0.0),
                            1.0,
                            theme::with_alpha(palette.gold_hi, 0.35),
                        );
                        draw_rectangle_lines(dx, dy, bw, bh, 1.0, palette.wood_dark);
                    }
                    continue;
                }
                if !map.edge_blocked(x, y, nx, ny) {
                    continue;
                }
                // En los mapas de bordes, la roca no está visible: hay que
                // dibujar igualmente el filo para cerrar la sala.
                if !map.edge_walls
                    && (matches!(map.tile_at(x, y), Some(Tile::Wall) | Some(Tile::Blocked))
                        || matches!(map.tile_at(nx, ny), Some(Tile::Wall) | Some(Tile::Blocked)))
                {
                    continue;
                }
                draw_wall_segment(px, py, tile, dir, wall_w, wall_col);
            }
        }
    }

    // Entrada fuera del tablero: umbral dorado con etiqueta.
    for &(ex, ey) in &map.entries {
        if !map.is_visible(ex, ey) {
            continue;
        }
        let px = layout.ox + ex as f32 * tile;
        let py = layout.oy + ey as f32 * tile;
        let gold = palette.debug_gold;
        draw_rectangle_lines(px + 2.0, py + 2.0, tile - 4.0, tile - 4.0, 2.0, gold);
        let size = (tile * 0.16).clamp(8.0, 13.0);
        let label = "ENTRADA";
        let w = measure_text(label, None, size as u16, 1.0).width;
        draw_text(label, px + (tile - w) / 2.0, py + tile - 3.0, size, gold);
    }

    // Escaleras multipieza (un PNG por bloque, tras el fondo).
    for (bx, by, w, h, art) in &spanning {
        let px = layout.ox + *bx as f32 * tile;
        let py = layout.oy + *by as f32 * tile;
        let rot = map.tile_rotation_at(*bx, *by);
        draw_furniture_oriented(
            assets,
            tile_icon(*art),
            px,
            py,
            *w as f32 * tile,
            *h as f32 * tile,
            block_art_quarter_turns(*w, *h, rot),
            WHITE,
        );
    }

    // Muebles: sombras primero y luego el arte, para que la sombra de un
    // mueble no se pinte encima del mueble vecino.
    let visible_furniture: Vec<usize> = map
        .furniture
        .iter()
        .enumerate()
        .filter(|(_, f)| {
            if f.name.to_ascii_lowercase().contains("abrojo") {
                return false;
            }
            let mut visible = false;
            let mut active = f.room_id == 0;
            for fy in f.y..f.y + f.height as i32 {
                for fx in f.x..f.x + f.width as i32 {
                    if map.is_visible(fx, fy) {
                        visible = true;
                    }
                    let room = map.room_id_at(fx, fy);
                    if room == 0
                        || map
                            .active_rooms
                            .get(room as usize)
                            .copied()
                            .unwrap_or(false)
                    {
                        active = true;
                    }
                }
            }
            visible && active
        })
        .map(|(i, _)| i)
        .collect();
    // Capa de sombras de muebles.
    for &fi in &visible_furniture {
        let furniture = &map.furniture[fi];
        let px = layout.ox + furniture.x as f32 * tile;
        let py = layout.oy + furniture.y as f32 * tile;
        let fw = furniture.width.max(1) as f32 * tile;
        let fh = furniture.height.max(1) as f32 * tile;
        let shadow_off = (tile * 0.055).clamp(1.0, 3.5);
        draw_rectangle(
            px + shadow_off,
            py + shadow_off * 1.15,
            fw,
            fh,
            theme::with_alpha(palette.void, 0.10),
        );
        draw_rectangle(
            px + shadow_off * 0.5,
            py + shadow_off * 0.6,
            fw,
            fh,
            theme::with_alpha(palette.void, 0.09),
        );
    }
    // Capa de muebles.
    for &fi in &visible_furniture {
        let furniture = &map.furniture[fi];
        let px = layout.ox + furniture.x as f32 * tile;
        let py = layout.oy + furniture.y as f32 * tile;
        let fw = furniture.width.max(1) as f32 * tile;
        let fh = furniture.height.max(1) as f32 * tile;
        let small = furniture.width <= 1 && furniture.height <= 1;
        // PNG propio a su tamaño; si no hay, bloque de madera neutro sobre
        // toda la huella (sin letras: los símbolos son códigos de misión,
        // no deben pintarse en el tablero).
        let mut furniture_done = false;
        if let Some(path) = furniture_icon(&furniture.name) {
            let turns = furniture_turns(map, furniture);
            furniture_done = if small {
                draw_furniture_oriented_outlined(assets, path, px, py, fw, fh, turns, WHITE)
            } else {
                draw_furniture_oriented(assets, path, px, py, fw, fh, turns, WHITE)
            };
            if furniture_done
                && furniture
                    .trap
                    .as_ref()
                    .is_some_and(|t| t.active && t.discovered)
            {
                draw_rectangle_lines(px, py, fw, fh, 2.0, palette.enemy);
            }
        }
        if !furniture_done {
            let trapped = furniture
                .trap
                .as_ref()
                .is_some_and(|t| t.active && t.discovered);
            let color = if trapped {
                palette.enemy
            } else {
                theme::mix(palette.wood_dark, palette.bronze, 0.25)
            };
            draw_rectangle(px + 1.0, py + 1.0, fw - 2.0, fh - 2.0, color);
            if trapped {
                draw_rectangle_lines(px, py, fw, fh, 2.0, palette.enemy);
            }
        }
    }
}

/// Luz cálida muy suave en el suelo alrededor de los héroes visibles
/// (viñeta sutil, sin glow moderno).
fn draw_hero_lighting(
    game: &GameState,
    ui: &UiState,
    layout: &BoardLayout,
    map: &crate::map::Map,
    palette: &Palette,
) {
    let tile = layout.tile;
    let _ = ui;
    for entity in &game.board.entities {
        if !entity.is_hero() || !entity.is_alive() {
            continue;
        }
        let (x, y) = (entity.position.x, entity.position.y);
        if !map.is_visible(x, y) {
            continue;
        }
        let cx = layout.ox + (x as f32 + 0.5) * tile;
        let cy = layout.oy + (y as f32 + 0.5) * tile;
        for i in 0..4 {
            let r = tile * (0.55 + i as f32 * 0.42);
            let alpha = 0.028 * (1.0 - i as f32 / 4.5);
            draw_circle(cx, cy, r, theme::with_alpha(palette.amber, alpha));
        }
    }
}

/// Fade breve al revelar casillas nuevas (reduce_motion lo omite).
fn draw_reveal_fades(ui: &UiState, layout: &BoardLayout, map: &crate::map::Map) {
    if ui.reduce_motion {
        return;
    }
    let now = get_time();
    let tile = layout.tile;
    let fade_dur = 0.35;
    for (y, row) in ui.revealed_at.iter().enumerate() {
        for (x, &at) in row.iter().enumerate() {
            if at <= 0.0 {
                continue;
            }
            let age = now - at;
            if !(0.0..fade_dur).contains(&age) {
                continue;
            }
            if !map.is_visible(x as i32, y as i32) {
                continue;
            }
            let k = (1.0 - (age / fade_dur) as f32).clamp(0.0, 1.0);
            let px = layout.ox + x as f32 * tile;
            let py = layout.oy + y as f32 * tile;
            draw_rectangle(
                px,
                py,
                tile,
                tile,
                theme::with_alpha(theme::active().void, 0.62 * k),
            );
        }
    }
}

fn draw_dynamic_world(
    game: &GameState,
    ui: &UiState,
    layout: &BoardLayout,
    map: &crate::map::Map,
    palette: &Palette,
    assets: &super::assets::Assets,
) {
    let view_top = super::toolbar::TOP_H;
    let tile = layout.tile;
    let now = get_time();
    // Capa dinámica: resaltados de suelo, luz cálida, revelado, haces,
    // entidades, estados/aros, FX y cursor. Nunca se cachea.
    // Orden de capas: fondo/mesa → suelo y arte de sala → resaltados de
    // suelo → muros/puertas → escaleras/muebles → fichas → aros/estados → FX
    // → cursor/hover. Los resaltados y flashes van antes del arte sólido.
    draw_floor_highlights(game, ui, layout, map, palette);
    draw_hero_lighting(game, ui, layout, map, palette);
    draw_reveal_fades(ui, layout, map);
    // Haces de hechizo: azul si lanza un héroe, morado si lanza Zargon.
    // El haz recorre la línea desde el lanzador hasta el objetivo.
    for fx in &ui.spell_fx {
        let age = (now - fx.t0) as f32;
        if age > fx.dur {
            continue;
        }
        let k = (age / fx.dur).clamp(0.0, 1.0);
        let fade = (1.0 - k).clamp(0.0, 1.0);
        let from = vec2(
            layout.ox + (fx.from.0 as f32 + 0.5) * tile,
            layout.oy + (fx.from.1 as f32 + 0.5) * tile,
        );
        let to = vec2(
            layout.ox + (fx.to.0 as f32 + 0.5) * tile,
            layout.oy + (fx.to.1 as f32 + 0.5) * tile,
        );
        let color = theme::with_alpha(fx.color, 0.95 * fade / fx.color.a.max(0.001));
        let glow = theme::with_alpha(fx.color, 0.28 * fade / fx.color.a.max(0.001));
        if fx.from == fx.to {
            // Hechizo sobre uno mismo o sobre la casilla: aura que se expande.
            let radius = tile * (0.18 + 0.55 * k);
            draw_circle_lines(from.x, from.y, radius, 3.0, color);
            draw_circle(from.x, from.y, tile * 0.16, color);
        } else {
            // Rayo del lanzador al objetivo, con cabeza luminosa.
            let head = from + (to - from) * k;
            draw_line(from.x, from.y, head.x, head.y, 7.0, glow);
            draw_line(from.x, from.y, head.x, head.y, 3.0, color);
            draw_circle(head.x, head.y, tile * 0.16, color);
            draw_circle(head.x, head.y, tile * 0.30, glow);
            if k > 0.55 {
                let impact = (k - 0.55) / 0.45;
                draw_circle_lines(to.x, to.y, tile * (0.18 + 0.42 * impact), 3.0, color);
            }
        }
    }

    // Entidades. Un monstruo derrotado sigue en el tablero hasta que se ve
    // la tirada que lo mata (el registro/flash se difiere a la bandeja).
    let pending_kill = |id: crate::entity::EntityId| {
        ui.pending_commit.iter().any(|e| {
            matches!(
                e,
                crate::game::Event::AttackResolved {
                    defender,
                    killed: true,
                    ..
                } if *defender == id
            )
        })
    };
    for entity in &game.board.entities {
        if !entity.is_alive() && !pending_kill(entity.id) {
            continue;
        }
        let (x, y) = (entity.position.x, entity.position.y);
        if x < 0 || y < 0 || (x as usize) >= map.width || (y as usize) >= map.height {
            continue;
        }
        let e_cx = layout.ox + (x as f32 + 0.5) * tile;
        let e_cy = layout.oy + (y as f32 + 0.5) * tile;
        if e_cx < -tile
            || e_cx > screen_width() + tile
            || e_cy < view_top - tile
            || e_cy > screen_height() + tile
        {
            continue;
        }
        if !map.is_visible(x, y) {
            continue;
        }
        if entity.entity_type == EntityType::Enemy && !entity.active {
            continue;
        }
        draw_entity(entity, layout, game, ui, assets);
        let cx = layout.ox + (entity.position.x as f32 + 0.5) * tile;
        let cy = layout.oy + (entity.position.y as f32 + 0.5) * tile;
        draw_spell_aura(entity, cx, cy, tile, ui.reduce_motion);
        if entity.smoked && entity.is_alive() {
            draw_circle(cx, cy, tile * 0.48, theme::with_alpha(palette.ghost, 0.45));
        }
    }

    // Monstruo activo del turno de Zargon: aro ámbar pulsante + rombos para
    // que se vea quién actúa sin depender solo del color.
    if let Some(id) = ui.active_enemy_id(now)
        && let Some(enemy) = game.board.entity(id)
        && enemy.is_enemy()
        && enemy.active
        && enemy.is_alive()
        && map.is_visible(enemy.position.x, enemy.position.y)
    {
        let cx = layout.ox + (enemy.position.x as f32 + 0.5) * tile;
        let cy = layout.oy + (enemy.position.y as f32 + 0.5) * tile;
        let pulse = if ui.reduce_motion {
            0.0
        } else {
            (now as f32 * 4.0).sin() * 0.5 + 0.5
        };
        let color = palette.amber;
        draw_token_ring(
            cx,
            cy,
            tile * (0.47 + 0.015 * pulse),
            2.6 + 0.5 * pulse,
            color,
        );
        for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
            draw_diamond_marker(
                cx + dx * tile * 0.48,
                cy + dy * tile * 0.48,
                (tile * 0.062).max(2.0),
                color,
            );
        }
    }

    // Aros de objetivo de ataque por encima de las fichas, para que el
    // objetivo válido se lea claro sin quedar tapado por el arte.
    if game.phase == Phase::HeroTurn {
        let attack_color = attack_ring_color(ui);
        for id in game.valid_attack_targets() {
            if let Some(enemy) = game.board.entity(id)
                && map.is_visible(enemy.position.x, enemy.position.y)
            {
                let cx = layout.ox + (enemy.position.x as f32 + 0.5) * tile;
                let cy = layout.oy + (enemy.position.y as f32 + 0.5) * tile;
                draw_token_ring(cx, cy, tile * 0.46, 2.4, attack_color);
                // Cuatro marcas en rombo: objetivo de ataque reconocible sin
                // depender solo del color (alta visibilidad y daltonismo).
                for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                    draw_diamond_marker(
                        cx + dx * tile * 0.46,
                        cy + dy * tile * 0.46,
                        (tile * 0.075).max(2.5),
                        attack_color,
                    );
                }
            }
        }
    }

    // Marco dorado de la ficha fijada (clic en un enemigo/aliado/PNJ).
    if let Some(id) = ui.inspect
        && let Some(entity) = game.board.entity(id)
        && entity.is_alive()
        && map.is_visible(entity.position.x, entity.position.y)
        && (!entity.is_enemy() || entity.active)
    {
        let px = layout.ox + entity.position.x as f32 * tile;
        let py = layout.oy + entity.position.y as f32 * tile;
        draw_rectangle_lines(
            px + 1.0,
            py + 1.0,
            tile - 2.0,
            tile - 2.0,
            5.0,
            theme::with_alpha(palette.void, 0.35),
        );
        draw_rectangle_lines(
            px + 1.0,
            py + 1.0,
            tile - 2.0,
            tile - 2.0,
            3.0,
            palette.gold,
        );
    }

    // Marca de salida de misión: solo para el mentor (F2). A los jugadores
    // les basta la escalera o la casilla de salida; no se les revela.
    if ui.debug_coords
        && let Some((ex, ey)) = map.exit
        && map.is_visible(ex, ey)
    {
        let cx = layout.ox + (ex as f32 + 0.5) * tile;
        let cy = layout.oy + (ey as f32 + 0.5) * tile;
        draw_circle_lines(cx, cy, tile * 0.40, 2.0, palette.debug_gold);
        draw_text(
            "SALIDA",
            cx - tile * 0.32,
            cy + tile * 0.08,
            tile * 0.22,
            palette.debug_gold,
        );
    }

    // Efectos tipados (textos flotantes, impactos, anillos, muertes) por
    // encima de fichas y aros, por debajo de cursor y tooltips.
    super::fx::draw(ui, layout, now);

    // Indicador de zoom/desplazamiento del mapa.
    draw_map_view_pill(ui);

    // Ficha de combate al pasar el ratón por un monstruo.
    draw_combat_tooltip(game, ui, layout);

    // Enemigos derrotados cuya tirada aún no se ha visto: se dibujan
    // atenuados hasta confirmar la bandeja.
    for (id, gx, gy, race, _class) in &ui.dead_ghosts {
        let _ = id;
        if *gx < 0 || *gy < 0 || (*gx as usize) >= map.width || (*gy as usize) >= map.height {
            continue;
        }
        let px = layout.ox + *gx as f32 * tile;
        let py = layout.oy + *gy as f32 * tile;
        let key = crate::entity::enemy::normalize_race(race);
        if let Some(path) = monster_icon(&key)
            && let Some(tex) = assets.get(path)
        {
            let s = ((tile / tex.width()).min(tile / tex.height())).max(1.0);
            draw_texture_ex(
                &tex,
                px + (tile - tex.width() * s) / 2.0,
                py + (tile - tex.height() * s) / 2.0,
                palette.ghost,
                DrawTextureParams {
                    dest_size: Some(vec2(tex.width() * s, tex.height() * s)),
                    ..Default::default()
                },
            );
            draw_rectangle_lines(
                px + 2.0,
                py + 2.0,
                tile - 4.0,
                tile - 4.0,
                2.0,
                palette.enemy,
            );
        }
    }

    // Coordenadas de depuración (F2).
    if ui.debug_coords {
        for y in 0..map.height as i32 {
            for x in 0..map.width as i32 {
                if !map.is_visible(x, y) {
                    continue;
                }
                let px = layout.ox + x as f32 * tile;
                let py = layout.oy + y as f32 * tile;
                let label = format!("{x},{y}");
                let size = (tile * 0.34).max(13.0);
                // Sombra para que se lea sobre cualquier fondo.
                draw_text(
                    &label,
                    px + tile * 0.05 + 1.0,
                    py + tile * 0.40 + 1.0,
                    size,
                    theme::with_alpha(palette.void, 0.9),
                );
                draw_text(
                    &label,
                    px + tile * 0.05,
                    py + tile * 0.40,
                    size,
                    palette.selection,
                );
            }
        }
    }

    // Cursor y hover.
    if let Some((hx, hy)) = ui.hover
        && hx >= 0
        && hy >= 0
        && (hx as usize) < map.width
        && (hy as usize) < map.height
    {
        let px = layout.ox + hx as f32 * tile;
        let py = layout.oy + hy as f32 * tile;
        draw_cell_highlight(
            px,
            py,
            tile,
            theme::with_alpha(palette.text, 0.08),
            theme::with_alpha(palette.text, 0.62),
        );
    }
    let (cx, cy) = ui.cursor;
    if cx >= 0 && cy >= 0 && (cx as usize) < map.width && (cy as usize) < map.height {
        let px = layout.ox + cx as f32 * tile;
        let py = layout.oy + cy as f32 * tile;
        draw_rectangle(
            px + 1.0,
            py + 1.0,
            tile - 2.0,
            tile - 2.0,
            theme::with_alpha(palette.selection, 0.10),
        );
        draw_rectangle_lines(
            px,
            py,
            tile,
            tile,
            5.0,
            theme::with_alpha(palette.void, 0.35),
        );
        draw_rectangle_lines(px, py, tile, tile, 3.0, palette.selection);
    }
}

/// Clave de invalidación de la capa estática: tamaño de ventana, zoom/paneo,
/// tema, visibilidad, salas/puertas/trampas, muebles, `pending_map`, tablero,
/// memoria `seen` y modo depuración.
fn static_cache_key(
    game: &GameState,
    ui: &UiState,
    layout: &BoardLayout,
    map: &crate::map::Map,
    palette: &Palette,
    assets: &super::assets::Assets,
) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    screen_width().to_bits().hash(&mut h);
    screen_height().to_bits().hash(&mut h);
    layout.ox.to_bits().hash(&mut h);
    layout.oy.to_bits().hash(&mut h);
    layout.tile.to_bits().hash(&mut h);
    ui.high_contrast.hash(&mut h);
    ui.colorblind.hash(&mut h);
    ui.debug_revealed.hash(&mut h);
    ui.pending_map.is_some().hash(&mut h);
    assets.generation().hash(&mut h);
    let _ = palette;
    map.width.hash(&mut h);
    map.height.hash(&mut h);
    for row in &map.visible {
        row.hash(&mut h);
    }
    for row in &ui.seen {
        row.hash(&mut h);
    }
    for tile in &map.tiles {
        hash_tile(tile, &mut h);
    }
    map.active_rooms.hash(&mut h);
    for door in &map.doors {
        door.x.hash(&mut h);
        door.y.hash(&mut h);
        door.dir.hash(&mut h);
        door.open.hash(&mut h);
        door.secret.hash(&mut h);
        door.was_secret.hash(&mut h);
        door.double.hash(&mut h);
    }
    for f in &map.furniture {
        f.name.hash(&mut h);
        f.x.hash(&mut h);
        f.y.hash(&mut h);
        f.width.hash(&mut h);
        f.height.hash(&mut h);
        f.rotation.hash(&mut h);
        if let Some(t) = &f.trap {
            t.active.hash(&mut h);
            t.discovered.hash(&mut h);
        }
    }
    for rt in &map.room_tiles {
        rt.room.hash(&mut h);
        rt.image.hash(&mut h);
        rt.x.hash(&mut h);
        rt.y.hash(&mut h);
        rt.w.hash(&mut h);
        rt.h.hash(&mut h);
        rt.rotation.hash(&mut h);
    }
    for e in &map.entries {
        e.hash(&mut h);
    }
    for l in &game.board.loot {
        l.pos.x.hash(&mut h);
        l.pos.y.hash(&mut h);
        l.gold.hash(&mut h);
    }
    for p in &game.board.abrojos {
        p.x.hash(&mut h);
        p.y.hash(&mut h);
    }
    for ice in &game.board.ice_cells {
        ice.x.hash(&mut h);
        ice.y.hash(&mut h);
        ice.skulls.hash(&mut h);
    }
    h.finish()
}

fn hash_tile<H: std::hash::Hasher>(tile: &Tile, h: &mut H) {
    use std::hash::Hash;
    std::mem::discriminant(tile).hash(h);
    match tile {
        Tile::Door { open } => open.hash(h),
        Tile::SecretDoor { discovered, open } => {
            discovered.hash(h);
            open.hash(h);
        }
        Tile::Trap {
            kind,
            discovered,
            active,
            identified,
        } => {
            (*kind as u8).hash(h);
            discovered.hash(h);
            active.hash(h);
            identified.hash(h);
        }
        Tile::Pit {
            discovered,
            active,
            identified,
        } => {
            discovered.hash(h);
            active.hash(h);
            identified.hash(h);
        }
        Tile::Floor | Tile::Wall | Tile::Blocked | Tile::Stairs => {}
    }
}

struct BoardStaticCache {
    key: u64,
    w: u32,
    h: u32,
    target: RenderTarget,
}

thread_local! {
    static BOARD_STATIC_CACHE: std::cell::RefCell<Option<BoardStaticCache>> =
        const { std::cell::RefCell::new(None) };
}

/// Dibuja la capa estática en un `RenderTarget` cacheado (fallback: dibujo
/// directo si no hay target disponible). Se evita rehacer el tablero grande
/// cuando solo cambian fichas, FX o el cursor.
fn static_cache_frame(
    game: &GameState,
    ui: &UiState,
    layout: &BoardLayout,
    map: &crate::map::Map,
    palette: &Palette,
    assets: &super::assets::Assets,
) -> Option<Texture2D> {
    let sw = screen_width().max(1.0);
    let sh = screen_height().max(1.0);
    // Render target a resolución física (DPI) para no perder nitidez; la
    // cámara sigue trabajando en coordenadas lógicas de pantalla.
    let dpi = screen_dpi_scale().max(1.0);
    let w = (sw * dpi).round() as u32;
    let h = (sh * dpi).round() as u32;
    if w == 0 || h == 0 {
        return None;
    }
    let key = static_cache_key(game, ui, layout, map, palette, assets);
    let (target, needs_render) = BOARD_STATIC_CACHE.with(|cell| {
        let mut opt = cell.borrow_mut();
        let same_size = opt.as_ref().is_some_and(|c| c.w == w && c.h == h);
        let needs_render = !same_size || opt.as_ref().is_none_or(|c| c.key != key);
        if needs_render {
            if same_size {
                if let Some(c) = opt.as_mut() {
                    c.key = key;
                }
            } else {
                let rt = render_target(w, h);
                rt.texture.set_filter(FilterMode::Linear);
                *opt = Some(BoardStaticCache {
                    key,
                    w,
                    h,
                    target: rt,
                });
            }
        }
        (opt.as_ref().map(|c| c.target.clone()), needs_render)
    });
    let target = target?;
    if needs_render {
        let camera = Camera2D {
            zoom: vec2(2.0 / sw, 2.0 / sh),
            target: vec2(sw / 2.0, sh / 2.0),
            render_target: Some(target.clone()),
            ..Default::default()
        };
        set_camera(&camera);
        clear_background(palette.void);
        draw_static_world(game, ui, layout, map, palette, assets);
        set_default_camera();
    }
    Some(target.texture)
}

pub fn draw(game: &GameState, ui: &UiState, layout: &BoardLayout, assets: &super::assets::Assets) {
    let map = ui.pending_map.as_ref().unwrap_or(&game.board.map);
    // Sacudida muy leve (hash/impactos), solo visual; nunca con reduce_motion.
    let now = get_time();
    let (shx, shy) = super::fx::shake_offset(ui, now);
    let layout = &BoardLayout {
        ox: layout.ox + shx,
        oy: layout.oy + shy,
        tile: layout.tile,
    };
    let palette = theme::palette(ui.high_contrast, ui.colorblind);
    // E6: capa estática separada de la dinámica y cacheada por clave.
    if let Some(tex) = static_cache_frame(game, ui, layout, map, &palette, assets) {
        draw_texture_ex(
            &tex,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(screen_width(), screen_height())),
                flip_y: true,
                ..Default::default()
            },
        );
    } else {
        draw_static_world(game, ui, layout, map, &palette, assets);
    }
    draw_dynamic_world(game, ui, layout, map, &palette, assets);
}

/// Puntero de espada (modo ataque): sustituye al puntero del sistema y se
/// dibuja encima de todo, con la punta exactamente sobre el punto del ratón.
pub fn draw_attack_pointer(ui: &UiState, assets: &super::assets::Assets) {
    if ui.mode != super::state::InputMode::Attack {
        return;
    }
    let (mx, my) = mouse_position();
    let palette = theme::active();
    let size = 52.0;
    if let Some(tex) = assets.get("images/Combat/espada.png") {
        let tw = tex.width().max(1.0);
        let th = tex.height().max(1.0);
        let scale = (size / tw).min(size / th);
        let (dw, dh) = (tw * scale, th * scale);
        // La punta de la espada está en (8,8) dentro del PNG 128x128.
        let tip_x = 8.0 / 128.0 * dw;
        let tip_y = 8.0 / 128.0 * dh;
        draw_texture_ex(
            &tex,
            mx - tip_x + 2.0,
            my - tip_y + 2.0,
            theme::with_alpha(palette.void, 0.45),
            DrawTextureParams {
                dest_size: Some(vec2(dw, dh)),
                ..Default::default()
            },
        );
        draw_texture_ex(
            &tex,
            mx - tip_x,
            my - tip_y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(dw, dh)),
                ..Default::default()
            },
        );
    } else {
        // Respaldo vectorial: espada diagonal con la punta en el ratón.
        let dir = vec2(
            std::f32::consts::FRAC_1_SQRT_2,
            std::f32::consts::FRAC_1_SQRT_2,
        );
        let end = vec2(mx, my) + dir * 44.0;
        draw_line(mx, my, end.x, end.y, 3.0, palette.text);
        let guard = vec2(mx, my) + dir * 34.0;
        let normal = vec2(-dir.y, dir.x);
        draw_line(
            guard.x - normal.x * 9.0,
            guard.y - normal.y * 9.0,
            guard.x + normal.x * 9.0,
            guard.y + normal.y * 9.0,
            3.0,
            palette.gold,
        );
        draw_circle(end.x, end.y, 3.0, palette.gold);
    }
}

/// Efectos de hechizo/estado mental activos sobre una entidad.
fn spell_status_labels(entity: &Entity) -> Vec<&'static str> {
    let mut parts = Vec::new();
    if entity.feared {
        parts.push("Miedo");
    }
    if entity.cowering {
        parts.push("Acobardado");
    }
    if entity.sleeping {
        parts.push(if entity.deep_sleep {
            "Sueño profundo"
        } else {
            "Dormido"
        });
    }
    if entity.hypnotized {
        parts.push("Hipnotizado");
    }
    if entity.dominated {
        parts.push("Dominado");
    }
    if entity.tangled {
        parts.push("Enredado");
    }
    if entity.poisoned {
        parts.push("Envenenado");
    }
    if entity.dread_lights {
        parts.push("Luces del Terror");
    }
    if entity.mind_locked_by.is_some() {
        parts.push("Parálisis Mental");
    }
    if entity.stunned_turns > 0 {
        parts.push("Aturdido");
    }
    if entity.werewolf {
        parts.push("Hombre Lobo");
    }
    parts
}

/// ¿El estado activo obliga a tirar para romperse al empezar el turno?
fn spell_status_rolls_at_start(entity: &Entity) -> bool {
    entity.feared || entity.sleeping || entity.dominated || entity.mind_locked_by.is_some()
}

/// Aura morada sobre la ficha mientras dure un hechizo/estado activo.
fn draw_spell_aura(entity: &Entity, cx: f32, cy: f32, tile: f32, reduce_motion: bool) {
    if spell_status_labels(entity).is_empty() {
        return;
    }
    let now = get_time() as f32;
    let pulse = if reduce_motion {
        0.5
    } else {
        0.5 + 0.5 * (now * 3.2).sin()
    };
    let pal = theme::active();
    let purple = theme::with_alpha(pal.status_spell, 0.55 + 0.35 * pulse);
    let glow = theme::with_alpha(pal.secret, 0.10 + 0.07 * pulse);
    draw_circle(cx, cy, tile * 0.49, glow);
    // Un halo ancho translúcido y una sola línea nítida (sin doble aro).
    draw_circle_lines(
        cx,
        cy,
        tile * 0.48,
        (tile * 0.065).clamp(2.5, 5.0),
        theme::with_alpha(pal.secret, 0.18 + 0.10 * pulse),
    );
    draw_circle_lines(cx, cy, tile * 0.455, 2.4, purple);
    if spell_status_rolls_at_start(entity) {
        // Insignia de dado: el hechizo pide tirada al comenzar el turno.
        let bx = cx + tile * 0.30;
        let by = cy - tile * 0.30;
        let r = (tile * 0.13).max(4.0);
        draw_circle(bx, by, r, theme::mix(pal.secret, pal.void, 0.55));
        draw_circle_lines(
            bx,
            by,
            r,
            1.5,
            theme::lighten(pal.parchment, 0.04, 0.0, 0.28),
        );
        let size = (r * 1.35).max(8.0);
        let label = "?";
        let w = measure_text(label, None, size as u16, 1.0).width;
        draw_text(label, bx - w / 2.0, by + size * 0.35, size, pal.text);
    }
}

/// Estados visibles de una entidad para la ficha flotante.
fn entity_status_text(entity: &Entity) -> String {
    let mut parts = spell_status_labels(entity);
    if entity.in_pit {
        parts.push("En el foso");
    }
    parts.join(" · ")
}

/// Pequeña ficha flotante con vida, ataque, defensa y alcance.
/// Si hay una ficha fijada con clic, se mantiene aunque el ratón se aparte.
fn draw_map_view_pill(ui: &UiState) {
    let side_panel = if ui.debug_revealed { 340.0 } else { 10.0 };
    let w = 248.0;
    let x = screen_width() - side_panel - w - 8.0;
    let y = super::toolbar::TOP_H + 4.0;
    if x < 120.0 {
        return;
    }
    let label = if (ui.map_zoom - 1.0).abs() < 0.005 && ui.map_pan == (0.0, 0.0) {
        "Zoom 100% · rueda/central · 0 reset".to_string()
    } else {
        format!("Zoom {:.0}% · 0 restablece", ui.map_zoom * 100.0)
    };
    let palette = theme::palette(ui.high_contrast, ui.colorblind);
    super::ui::beveled_panel(
        Rect::new(x, y, w, 24.0),
        theme::with_alpha(palette.panel, 0.92),
        palette.bronze,
        false,
    );
    let dims = measure_text(&label, None, 11, 1.0);
    draw_text(
        &label,
        x + (w - dims.width) / 2.0,
        y + 16.0,
        11.0,
        palette.gold_hi,
    );
}

fn draw_combat_tooltip(game: &GameState, ui: &UiState, layout: &BoardLayout) {
    let eligible = |entity: &Entity, x: i32, y: i32| {
        let is_enemy = entity.is_enemy() && entity.active;
        let is_ally = entity.is_ally();
        let is_npc = entity.is_npc();
        entity.is_alive() && (is_enemy || is_ally || is_npc) && game.board.map.is_visible(x, y)
    };
    let hovered = ui.hover.and_then(|(x, y)| {
        let entity = game.board.entity_at(x, y)?;
        eligible(entity, x, y).then_some((entity, x, y, false))
    });
    let pinned = ui.inspect.and_then(|id| {
        let entity = game.board.entity(id)?;
        let (x, y) = (entity.position.x, entity.position.y);
        eligible(entity, x, y).then_some((entity, x, y, true))
    });
    let Some((enemy, hx, hy, pinned)) = hovered.or(pinned) else {
        return;
    };
    let is_enemy = enemy.is_enemy() && enemy.active;
    let is_ally = enemy.is_ally();
    let is_npc = enemy.is_npc();
    if !is_enemy && !is_ally && !is_npc {
        return;
    }
    let lines = if is_npc {
        vec![enemy.name().to_string(), "PNJ · no combatiente".to_string()]
    } else if is_ally {
        let mut lines = vec![
            enemy.name().to_string(),
            format!(
                "Cuerpo {}/{} · Mente {}/{}",
                enemy.vitality.body,
                enemy.vitality.max_body,
                enemy.vitality.mind,
                enemy.vitality.max_mind
            ),
            format!(
                "Ataque {}D · Defensa {}D",
                enemy.attack_dice(),
                enemy.defense_dice()
            ),
        ];
        let status = entity_status_text(enemy);
        if !status.is_empty() {
            lines.push(status);
        }
        lines
    } else {
        let mut lines = vec![
            enemy.name().to_string(),
            format!(
                "Cuerpo {}/{} · Mente {}/{}",
                enemy.vitality.body,
                enemy.vitality.max_body,
                enemy.vitality.mind,
                enemy.vitality.max_mind
            ),
            format!(
                "Ataque {}D · Defensa {}D",
                enemy.attack_dice(),
                enemy.defense_dice()
            ),
        ];
        let status = entity_status_text(enemy);
        if !status.is_empty() {
            lines.push(status);
        }
        if let Some(hero) = game.current_hero() {
            let attack = hero.attack_dice();
            let defense = enemy.defense_dice();
            let reachable = game.valid_attack_targets().contains(&enemy.id);
            let blunt = hero.weapon.as_ref().is_some_and(|w| w.blunt);
            if reachable {
                let effective_defense = if enemy.sleeping || enemy.hypnotized {
                    0
                } else {
                    defense
                };
                let dist = crate::game::combat::damage_distribution(
                    attack,
                    effective_defense,
                    enemy.is_hero() || enemy.is_ally(),
                    blunt,
                );
                let hit_chance: f32 = dist.iter().skip(1).sum();
                let mean: f32 = dist
                    .iter()
                    .enumerate()
                    .map(|(damage, p)| damage as f32 * p)
                    .sum();
                let body = enemy.vitality.body as usize;
                let kill_chance: f32 = if body <= 1 {
                    hit_chance
                } else {
                    dist.iter().skip(body).sum()
                };
                lines.push(format!(
                    "Tu héroe: Ataque {attack}D vs Defensa {effective_defense}D"
                ));
                lines.push(format!(
                    "Herir {:.0}% · Daño medio {:.1} · Matar {:.0}%",
                    hit_chance * 100.0,
                    mean,
                    kill_chance * 100.0
                ));
            } else {
                lines.push(format!("Tu héroe: Ataque {attack}D · Fuera de alcance"));
            }
            if blunt {
                lines.push("Contundente: escudos; puede aturdir".to_string());
                if enemy.stun_immune {
                    lines.push("Inmune al aturdimiento".to_string());
                }
            }
        }
        lines
    };
    let tile = layout.tile;
    let px = layout.ox + hx as f32 * tile;
    let py = layout.oy + hy as f32 * tile;
    let bw = 320.0_f32.min(screen_width() - 20.0);
    let bh = 14.0 + lines.len() as f32 * 18.0;
    let mut bx = px + tile + 8.0;
    if bx + bw > screen_width() - 8.0 {
        bx = (px - bw - 8.0).max(8.0);
    }
    let mut by = py;
    if by + bh > screen_height() - 8.0 {
        by = (screen_height() - bh - 8.0).max(8.0);
    }
    let palette = theme::palette(ui.high_contrast, ui.colorblind);
    super::ui::beveled_panel(
        Rect::new(bx, by, bw, bh),
        theme::with_alpha(palette.panel, 0.97),
        palette.gold,
        pinned,
    );
    draw_rectangle(
        bx + 10.0,
        by + 25.0,
        bw - 20.0,
        1.0,
        theme::with_alpha(palette.gold, 0.32),
    );
    let mut ty = by + 18.0;
    for (i, line) in lines.iter().enumerate() {
        let color = if i == 0 {
            palette.gold_hi
        } else {
            palette.text
        };
        let shown = if i == 0 && pinned {
            format!("{line} · fijado")
        } else {
            line.clone()
        };
        draw_text(&shown, bx + 10.0, ty, 15.0, color);
        ty += 18.0;
    }
}

fn draw_entity(
    entity: &Entity,
    layout: &BoardLayout,
    game: &GameState,
    ui: &UiState,
    assets: &super::assets::Assets,
) {
    let tile = layout.tile;
    let pal = theme::palette(ui.high_contrast, ui.colorblind);
    // Si hay pasos en cola para esta entidad, se dibuja en el origen del
    // primero hasta que le toque animarse (evita el salto al destino final y
    // el posterior retroceso al empezar su deslizamiento).
    let pending_from = if entity.is_hero() {
        ui.hero_queue
            .iter()
            .find(|s| s.id == entity.id)
            .map(|s| s.from)
    } else {
        ui.enemy_queue
            .iter()
            .find(|s| s.id == entity.id)
            .map(|s| s.from)
    };
    let base = pending_from.unwrap_or((entity.position.x, entity.position.y));
    let mut px = layout.ox + base.0 as f32 * tile;
    let mut py = layout.oy + base.1 as f32 * tile;
    // Deslizamiento de héroe o monstruo entre dos casillas mientras dura.
    let slide = if entity.is_hero() {
        ui.hero_anim
    } else {
        ui.enemy_anim
    };
    let mut air = 0.0f32;
    if let Some(anim) = slide
        && anim.id == entity.id
    {
        let raw = if anim.dur <= 0.0 {
            1.0
        } else {
            ((get_time() - anim.t0) as f32 / anim.dur).clamp(0.0, 1.0)
        };
        let k = super::state::ease_in_out(raw);
        let fx = layout.ox + anim.from.0 as f32 * tile;
        let fy = layout.oy + anim.from.1 as f32 * tile;
        let tx = layout.ox + anim.to.0 as f32 * tile;
        let ty = layout.oy + anim.to.1 as f32 * tile;
        px = fx + (tx - fx) * k;
        py = fy + (ty - fy) * k;
        // Pequeño arco durante el paso para que el movimiento se lea mejor.
        air = (std::f32::consts::PI * raw).sin();
        py -= air * tile * 0.05;
    }
    // Embestida breve del atacante hacia su objetivo (FX de ataque).
    let (lunge_x, lunge_y) = super::fx::lunge_offset(
        ui,
        entity.id,
        (entity.position.x, entity.position.y),
        tile,
        get_time(),
    );
    px += lunge_x;
    py += lunge_y;
    let cx = px + tile / 2.0;
    let cy = py + tile / 2.0;
    let flip_x = ui.facing_left.contains(&entity.id);
    // Squash breve al aterrizar un paso (sin squash con reduce_motion).
    let squash = if ui.reduce_motion {
        0.0
    } else {
        ui.step_landed_at
            .get(&entity.id)
            .map(|t| {
                let age = (get_time() - *t) as f32;
                if (0.0..0.16).contains(&age) {
                    let k = 1.0 - age / 0.16;
                    k * k * 0.14
                } else {
                    0.0
                }
            })
            .unwrap_or(0.0)
    };
    let (vw, vh) = (tile * (1.0 + squash * 0.65), tile * (1.0 - squash));
    let (vx, vy) = (px + (tile - vw) / 2.0, py + tile - vh);
    // Sombra de contacto: se encoge y aclara ligeramente mientras la ficha
    // está en el aire durante el paso.
    draw_ellipse(
        cx,
        py + tile * 0.87,
        tile * (0.27 - air * 0.04),
        tile * (0.085 - air * 0.015),
        0.0,
        theme::with_alpha(pal.shadow_soft, 1.0 - air * 0.35),
    );
    // Monstruos: PNG de images/Monsters si existe; si no, Token de su
    // letra; si tampoco, círculo + letra como antes.
    let ally = entity.is_ally();
    let npc = entity.is_npc();
    if entity.is_enemy() || ally || npc {
        let key = crate::entity::enemy::normalize_race(&entity.identity.race);
        if let Some(path) = monster_icon(&key)
            && draw_fit_outlined(assets, path, vx, vy, vw, vh, flip_x, WHITE)
        {
            if npc {
                draw_npc_overlays(cx, cy, tile);
            } else if ally {
                draw_ally_overlays(entity, cx, cy, tile, ui);
            } else {
                draw_enemy_overlays(entity, px, py, tile, ui);
            }
            return;
        }
        let initial = if npc || ally {
            entity.name().chars().next().unwrap_or('?').to_string()
        } else {
            enemy_letter(entity)
        };
        if let Some(token) = initial.chars().next().and_then(token_icon)
            && draw_icon(assets, token, px, py, tile)
        {
            if npc {
                draw_npc_overlays(cx, cy, tile);
            } else if ally {
                draw_ally_overlays(entity, cx, cy, tile, ui);
            } else {
                draw_enemy_overlays(entity, px, py, tile, ui);
            }
            return;
        }
        draw_circle(
            cx,
            cy,
            tile * 0.35,
            if npc {
                pal.gold
            } else if ally {
                pal.ally
            } else {
                pal.enemy
            },
        );
        if entity.in_pit {
            draw_clear_ring(cx, cy, tile * 0.30, 1.8, pal.ally);
        }
        if entity.sleeping {
            draw_text(
                "z",
                px + tile * 0.62,
                py + tile * 0.38,
                tile * 0.35,
                pal.text,
            );
        }
        if entity.stunned_turns > 0 {
            draw_stun_icon(px, py, tile);
        }
        draw_text(
            &initial,
            px + tile * 0.32,
            py + tile * 0.68,
            tile * 0.38,
            pal.text,
        );
        if !npc {
            draw_hp_bar(
                entity,
                px,
                py,
                tile,
                if ally { pal.hp_ally } else { pal.hp_enemy },
                ui.hp_ghost.get(&entity.id).copied(),
                &pal,
            );
        }
        if npc {
            draw_npc_overlays(cx, cy, tile);
        } else if ally {
            draw_ally_overlays(entity, cx, cy, tile, ui);
        }
        return;
    }
    // Héroes: PNG de images/Heroes por clase; si no hay (Berserker),
    // Token de la inicial; si tampoco, círculo + letra como antes.
    if let Some(path) = hero_icon(&entity.identity.class)
        && draw_fit_outlined(assets, path, vx, vy, vw, vh, flip_x, WHITE)
    {
        draw_hero_overlays(entity, layout, game, px, py, cx, cy, tile, ui);
        return;
    }
    let initial: String = entity.name().chars().next().unwrap_or('?').to_string();
    if let Some(token) = initial.chars().next().and_then(token_icon)
        && draw_icon(assets, token, px, py, tile)
    {
        draw_hero_overlays(entity, layout, game, px, py, cx, cy, tile, ui);
        return;
    }
    let active = game.current_hero_id() == Some(entity.id);
    let fill = if active { pal.hero } else { pal.arcane };
    draw_circle(cx, cy, tile * 0.35, fill);
    draw_text(
        &initial,
        px + tile * 0.32,
        py + tile * 0.68,
        tile * 0.38,
        pal.text,
    );
    draw_hero_overlays(entity, layout, game, px, py, cx, cy, tile, ui);
}

/// Anillo de turno, foso, sueño y barra de vida del héroe (sobre PNG o no).
#[allow(clippy::too_many_arguments)]
fn draw_hero_overlays(
    entity: &Entity,
    _layout: &BoardLayout,
    game: &GameState,
    px: f32,
    py: f32,
    cx: f32,
    cy: f32,
    tile: f32,
    ui: &UiState,
) {
    let pal = theme::palette(ui.high_contrast, ui.colorblind);
    if game.current_hero_id() == Some(entity.id) {
        // Pulso lento del aro del héroe activo (estático con reduce_motion) y
        // rombo superior para no depender solo del color.
        let pulse = if ui.reduce_motion {
            0.0
        } else {
            (get_time() as f32 * 3.2).sin() * 0.5 + 0.5
        };
        let radius = tile * (0.45 + 0.012 * pulse);
        draw_token_ring(cx, cy, radius, 2.2 + 0.4 * pulse, pal.selection);
        draw_diamond_marker(
            cx,
            cy - radius - tile * 0.055,
            (tile * 0.065).max(2.5),
            pal.selection,
        );
    }
    if entity.in_pit {
        draw_clear_ring(cx, cy, tile * 0.30, 1.8, pal.ally);
    }
    if entity.sleeping {
        draw_text(
            "z",
            px + tile * 0.62,
            py + tile * 0.38,
            tile * 0.35,
            pal.text,
        );
    }
    if entity.stunned_turns > 0 {
        draw_stun_icon(px, py, tile);
    }
    // Barra de vida mínima con fantasma al recibir daño.
    draw_hp_bar(
        entity,
        px,
        py,
        tile,
        pal.hp_hero,
        ui.hp_ghost.get(&entity.id).copied(),
        &pal,
    );
}

/// PNJ no combatientes: anillo dorado y sin barra de vida.
fn draw_npc_overlays(cx: f32, cy: f32, tile: f32) {
    let pal = theme::active();
    draw_token_ring(cx, cy, tile * 0.45, 2.0, pal.gold);
}

/// Aliados: anillo azul + triángulo y barra verde para distinguirlos de los
/// enemigos sin depender solo del color.
fn draw_ally_overlays(entity: &Entity, cx: f32, cy: f32, tile: f32, ui: &UiState) {
    let pal = theme::palette(ui.high_contrast, ui.colorblind);
    if entity.in_pit {
        draw_clear_ring(cx, cy, tile * 0.30, 1.8, pal.ally);
    }
    if entity.sleeping {
        draw_text(
            "z",
            cx + tile * 0.12,
            cy - tile * 0.12,
            tile * 0.35,
            pal.text,
        );
    }
    if entity.stunned_turns > 0 {
        draw_stun_icon(cx - tile * 0.5, cy - tile * 0.5, tile);
    }
    draw_hp_bar(
        entity,
        cx - tile / 2.0,
        cy - tile / 2.0,
        tile,
        pal.hp_ally,
        ui.hp_ghost.get(&entity.id).copied(),
        &pal,
    );
    draw_token_ring(cx, cy, tile * 0.45, 2.0, pal.ally);
    draw_triangle_marker(cx, cy + tile * 0.45, (tile * 0.06).max(2.2), pal.ally);
}

/// Anillos de foso/sueño + barra de vida sobre el PNG del monstruo.
fn draw_enemy_overlays(entity: &Entity, px: f32, py: f32, tile: f32, ui: &UiState) {
    let pal = theme::palette(ui.high_contrast, ui.colorblind);
    if entity.in_pit {
        draw_clear_ring(px + tile / 2.0, py + tile / 2.0, tile * 0.42, 1.8, pal.ally);
    }
    if entity.sleeping {
        draw_text(
            "z",
            px + tile * 0.62,
            py + tile * 0.38,
            tile * 0.35,
            pal.text,
        );
    }
    if entity.stunned_turns > 0 {
        draw_stun_icon(px, py, tile);
    }
    draw_hp_bar(
        entity,
        px,
        py,
        tile,
        pal.hp_enemy,
        ui.hp_ghost.get(&entity.id).copied(),
        &pal,
    );
}

/// Icono de aturdimiento: tres estrellitas amarillas girando junto a la cabeza.
fn draw_stun_icon(px: f32, py: f32, tile: f32) {
    let pal = theme::active();
    let cx = px + tile * 0.74;
    let cy = py + tile * 0.24;
    let r = (tile * 0.075).max(1.5);
    for (dx, dy) in [(-1.0, 0.0), (0.7, -0.7), (0.7, 0.9)] {
        draw_circle(cx + dx * r * 1.7, cy + dy * r * 1.7, r, pal.selection);
    }
}

/// Barra de vida con «fantasma» que se vacía suavemente tras el daño.
#[allow(clippy::too_many_arguments)]
fn draw_hp_bar(
    entity: &Entity,
    px: f32,
    py: f32,
    tile: f32,
    color: Color,
    ghost: Option<f32>,
    pal: &Palette,
) {
    let ratio = if entity.vitality.max_body > 0 {
        entity.vitality.body as f32 / entity.vitality.max_body as f32
    } else {
        0.0
    };
    let bw = (tile * 0.72).max(2.0);
    let bh = (tile * 0.085).clamp(3.5, 8.0);
    let x = px + (tile - bw) / 2.0;
    let y = py + (tile * 0.065).max(1.5);
    let pad = (bh * 0.28).clamp(0.6, 1.4);
    // Sombra y placa de la barra.
    draw_rectangle(
        x - pad + 0.5,
        y - pad + 1.0,
        bw + pad * 2.0,
        bh + pad * 2.0,
        pal.shadow,
    );
    draw_rectangle(x - pad, y - pad, bw + pad * 2.0, bh + pad * 2.0, pal.slot);
    draw_rectangle_lines(
        x - pad,
        y - pad,
        bw + pad * 2.0,
        bh + pad * 2.0,
        1.0,
        theme::with_alpha(pal.bronze, 0.9),
    );
    draw_rectangle(x, y, bw, bh, pal.track);
    // Fantasma de vida perdida (detrás del relleno actual).
    let ratio = ratio.clamp(0.0, 1.0);
    if let Some(g) = ghost {
        let g = g.clamp(ratio, 1.0);
        if g > ratio + 0.001 {
            draw_rectangle(x, y, bw * g, bh, theme::with_alpha(pal.parchment, 0.78));
        }
    }
    let fill_w = bw * ratio;
    if fill_w > 0.0 {
        draw_rectangle(x, y, fill_w, bh, color);
        draw_rectangle(
            x,
            y,
            fill_w,
            (bh * 0.32).max(1.0),
            theme::with_alpha(pal.text, 0.20),
        );
    }
}

fn enemy_letter(enemy: &Entity) -> String {
    let key = crate::entity::enemy::normalize_race(&enemy.identity.race);
    let ch = match key.as_str() {
        "goblin" | "goblinarcher" => 'g',
        "orc" | "orcarcher" => 'o',
        "skeleton" | "skeletonarcher" => 's',
        "zombie" => 'z',
        "mummy" => 'm',
        "chaoswarrior" | "terrorwarrior" => 'c',
        "chaossorcerer" => 'C',
        "gargoyle" => 'G',
        "polarwarbear" => 'B',
        "abomination" => 'A',
        "fimir" => 'F',
        _ if key.starts_with("ogre") => 'O',
        _ => '?',
    };
    ch.to_string()
}

#[cfg(test)]
mod spell_aura_tests {
    use super::*;

    fn hero() -> Entity {
        crate::entity::hero::new_hero(
            "Human",
            "Barbarian",
            None,
            crate::entity::Position::new(1, 1),
            1,
        )
    }

    #[test]
    fn room_art_also_covers_traps_pits_and_stairs() {
        use crate::map::TrapType;
        assert!(tile_takes_room_art(Tile::Floor));
        assert!(tile_takes_room_art(Tile::Stairs));
        assert!(tile_takes_room_art(Tile::Pit {
            discovered: false,
            active: true,
            identified: false,
        }));
        assert!(tile_takes_room_art(Tile::Trap {
            kind: TrapType::Spear,
            discovered: false,
            active: true,
            identified: false,
        }));
        assert!(!tile_takes_room_art(Tile::Wall));
        assert!(!tile_takes_room_art(Tile::Blocked));
    }

    #[test]
    fn spell_status_lists_active_effects_and_start_rolls() {
        let mut h = hero();
        assert!(spell_status_labels(&h).is_empty());
        assert!(!spell_status_rolls_at_start(&h));
        h.feared = true;
        assert!(spell_status_labels(&h).contains(&"Miedo"));
        assert!(spell_status_rolls_at_start(&h));
        h.dominated = true;
        h.tangled = true;
        let labels = spell_status_labels(&h);
        assert!(labels.contains(&"Miedo"));
        assert!(labels.contains(&"Dominado"));
        assert!(labels.contains(&"Enredado"));
    }
}
