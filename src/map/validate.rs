//! Validación estructural de mapas: evita campañas que "parsean" pero no se
//! pueden jugar (entidades en muros, salas inaccesibles, muebles mal puestos…).

use std::collections::{HashSet, VecDeque};

use super::{Map, Tile};

/// Devuelve una lista de errores. Vacía = mapa válido.
pub fn validate_map(map: &Map) -> Vec<String> {
    let mut errors = Vec::new();
    let w = map.width as i32;
    let h = map.height as i32;
    if map.width == 0 || map.height == 0 {
        errors.push("El mapa no tiene dimensiones.".to_string());
        return errors;
    }
    if map.tiles.len() != map.width * map.height {
        errors.push(format!(
            "Número de tiles incorrecto: {} (esperado {}).",
            map.tiles.len(),
            map.width * map.height
        ));
        return errors;
    }
    if map.room_ids.len() != map.height
        || map.room_ids.iter().any(|row| row.len() != map.width)
    {
        errors.push("La matriz de salas no coincide con el tablero.".to_string());
    }

    // Muebles: dentro del tablero y sin tapar escaleras ni entidades.
    let mut furniture_cells = HashSet::new();
    let talleres: Vec<(i32, i32)> = map.stairs();
    for furniture in &map.furniture {
        let x0 = furniture.x;
        let y0 = furniture.y;
        let x1 = x0 + furniture.width as i32 - 1;
        let y1 = y0 + furniture.height as i32 - 1;
        if x0 < 0 || y0 < 0 || x1 >= w || y1 >= h {
            errors.push(format!(
                "Mueble '{}' fuera del tablero en ({},{}).",
                furniture.name, x0, y0
            ));
        }
        for y in y0..=y1 {
            for x in x0..=x1 {
                furniture_cells.insert((x, y));
                if talleres.contains(&(x, y)) {
                    errors.push(format!(
                        "El mueble '{}' tapa la escalera ({},{}).",
                        furniture.name, x, y
                    ));
                }
            }
        }
    }

    // Entidades: dentro del tablero, sobre una casilla jugable y sin mueble.
    for placement in &map.entity_placements {
        let entity = &placement.entity;
        let x = entity.position.x;
        let y = entity.position.y;
        if x < 0 || y < 0 || x >= w || y >= h {
            errors.push(format!(
                "Entidad '{}' fuera del tablero en ({},{}).",
                entity.name(),
                x,
                y
            ));
            continue;
        }
        match map.tile_at(x, y) {
            Some(Tile::Wall) | Some(Tile::Blocked) | None => {
                errors.push(format!(
                    "Entidad '{}' sobre muro/roca en ({},{}).",
                    entity.name(),
                    x,
                    y
                ));
            }
            _ => {}
        }
        if furniture_cells.contains(&(x, y)) {
            errors.push(format!(
                "Entidad '{}' dentro de un mueble en ({},{}).",
                entity.name(),
                x,
                y
            ));
        }
    }

    // Escaleras y teletransportes dentro del tablero.
    for (x, y) in &talleres {
        if *x < 0 || *y < 0 || *x >= w || *y >= h {
            errors.push(format!("Escalera fuera del tablero en ({x},{y})."));
        }
    }
    for cell in &map.teleport_cells {
        if cell.x < 0 || cell.y < 0 || cell.x >= w || cell.y >= h {
            errors.push(format!(
                "Teletransporte fuera del tablero en ({},{}).",
                cell.x, cell.y
            ));
        }
    }

    // Puertas de borde: válidas, con las dos casillas dentro y sin duplicados.
    let mut seen_doors = HashSet::new();
    for door in &map.doors {
        if door.x < 0 || door.y < 0 || door.x >= w || door.y >= h {
            errors.push(format!(
                "Puerta fuera del tablero en ({},{}).",
                door.x, door.y
            ));
            continue;
        }
        let (nx, ny) = Map::edge_neighbor(door.x, door.y, door.dir);
        if nx < 0 || ny < 0 || nx >= w || ny >= h {
            errors.push(format!(
                "Puerta en ({},{}) apunta fuera del tablero.",
                door.x, door.y
            ));
        }
        if !seen_doors.insert((door.x, door.y, door.dir)) {
            errors.push(format!(
                "Puerta duplicada en ({},{}) dir {}.",
                door.x, door.y, door.dir
            ));
        }
    }

    errors
}

/// Diagnóstico de accesibilidad: comprueba que todas las salas se alcanzan
/// desde la escalera (o desde los héroes) atravesando puertas, escaleras y
/// teletransportes. Se mantiene aparte porque algunas misiones usan rutas
/// especiales que conviene revisar a mano.
pub fn validate_reachability(map: &Map) -> Vec<String> {
    let mut errors = Vec::new();
    let w = map.width as i32;
    let h = map.height as i32;
    let talleres: Vec<(i32, i32)> = map.stairs();
    let mut furniture_cells: HashSet<(i32, i32)> = HashSet::new();
    for furniture in &map.furniture {
        for y in furniture.y..furniture.y + furniture.height as i32 {
            for x in furniture.x..furniture.x + furniture.width as i32 {
                furniture_cells.insert((x, y));
            }
        }
    }
    let mut starts: Vec<(i32, i32)> = talleres.clone();
    if starts.is_empty() {
        starts = map
            .entity_placements
            .iter()
            .filter(|p| p.entity.is_hero())
            .map(|p| (p.entity.position.x, p.entity.position.y))
            .collect();
    }
    if starts.is_empty() {
        errors.push("No hay escalera ni héroes para comprobar la accesibilidad.".to_string());
    } else {
        let mut visited: HashSet<(i32, i32)> = HashSet::new();
        let mut queue: VecDeque<(i32, i32)> = VecDeque::new();
        for start in starts {
            if in_bounds(map, start.0, start.1) && !furniture_cells.contains(&start) {
                visited.insert(start);
                queue.push_back(start);
            }
        }
        while let Some((x, y)) = queue.pop_front() {
            // Las puertas mágicas conectan entre sí sus casillas numeradas.
            if map.teleport_cells.iter().any(|c| c.x == x && c.y == y) {
                for cell in &map.teleport_cells {
                    let p = (cell.x, cell.y);
                    if !visited.contains(&p)
                        && !furniture_cells.contains(&p)
                        && passable_tile(map.tile_at(p.0, p.1))
                    {
                        visited.insert(p);
                        queue.push_back(p);
                    }
                }
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                if !in_bounds(map, nx, ny) || visited.contains(&(nx, ny)) {
                    continue;
                }
                if furniture_cells.contains(&(nx, ny)) || !passable_tile(map.tile_at(nx, ny)) {
                    continue;
                }
                if edge_blocks(map, x, y, nx, ny) {
                    continue;
                }
                visited.insert((nx, ny));
                queue.push_back((nx, ny));
            }
        }
        let mut bad_rooms = HashSet::new();
        for y in 0..h {
            for x in 0..w {
                let room = map.room_id_at(x, y);
                if room > 0
                    && !visited.contains(&(x, y))
                    && passable_tile(map.tile_at(x, y))
                    && !furniture_cells.contains(&(x, y))
                {
                    bad_rooms.insert((room, x, y));
                }
            }
        }
        let mut reported = HashSet::new();
        for (room, x, y) in bad_rooms {
            if reported.insert(room) {
                errors.push(format!(
                    "La sala {room} no es accesible desde la escalera (ej. {x},{y})."
                ));
            }
        }
    }

    errors
}

fn in_bounds(map: &Map, x: i32, y: i32) -> bool {
    x >= 0 && y >= 0 && x < map.width as i32 && y < map.height as i32
}

fn passable_tile(tile: Option<&Tile>) -> bool {
    matches!(
        tile,
        Some(Tile::Floor)
            | Some(Tile::Trap { .. })
            | Some(Tile::Pit { .. })
            | Some(Tile::Stairs)
            | Some(Tile::Door { .. })
            | Some(Tile::SecretDoor { .. })
    )
}

/// Para validar, las puertas cerradas también comunican (se abren al andar).
fn edge_blocks(map: &Map, ax: i32, ay: i32, bx: i32, by: i32) -> bool {
    if map.door_between(ax, ay, bx, by).is_some() {
        return false;
    }
    map.edge_blocked(ax, ay, bx, by)
}
