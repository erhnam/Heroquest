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
    if map.room_ids.len() != map.height || map.room_ids.iter().any(|row| row.len() != map.width) {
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
                if furniture.blocks_movement {
                    furniture_cells.insert((x, y));
                }
                if furniture.blocks_movement && talleres.contains(&(x, y)) {
                    errors.push(format!(
                        "El mueble '{}' tapa la escalera ({},{}).",
                        furniture.name, x, y
                    ));
                }
            }
        }
    }

    // Entradas fuera del tablero: en el borde exterior, junto a una puerta y
    // sin muebles que bloqueen el paso.
    for &(x, y) in &map.entries {
        if x < 0 || y < 0 || x >= w || y >= h {
            errors.push(format!("Entrada fuera del tablero en ({x},{y})."));
            continue;
        }
        let border = x == 0 || y == 0 || x == w - 1 || y == h - 1;
        if !border {
            errors.push(format!(
                "La entrada ({x},{y}) debería estar en el borde exterior."
            ));
        }
        let has_door = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| {
            let (nx, ny) = (x + dx, y + dy);
            map.door_between(x, y, nx, ny).is_some()
        });
        if !has_door {
            errors.push(format!(
                "La entrada ({x},{y}) no está junto a ninguna puerta."
            ));
        }
        if map.exit == Some((x, y)) {
            errors.push(format!(
                "La entrada ({x},{y}) no puede ser también la salida."
            ));
        }
        if map
            .furniture
            .iter()
            .any(|f| f.blocks_movement && f.covers(x, y))
        {
            errors.push(format!("La entrada ({x},{y}) está tapada por un mueble."));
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

fn walkable_for_connectivity(tile: Option<&Tile>) -> bool {
    passable_tile(tile)
}

fn furniture_set(map: &Map) -> HashSet<(i32, i32)> {
    let mut out = HashSet::new();
    for f in &map.furniture {
        if !f.blocks_movement {
            continue;
        }
        for y in f.y..f.y + f.height as i32 {
            for x in f.x..f.x + f.width as i32 {
                out.insert((x, y));
            }
        }
    }
    out
}

/// Casillas alcanzables desde la escalera (o los héroes), con puertas
/// cerradas tratadas como abribles y teletransportes conectados.
pub fn reachable_from_start(map: &Map) -> HashSet<(i32, i32)> {
    let mut furniture = furniture_set(map);
    let mut starts: Vec<(i32, i32)> = map.stairs();
    if starts.is_empty() {
        starts = map
            .entity_placements
            .iter()
            .filter(|p| p.entity.is_hero())
            .map(|p| (p.entity.position.x, p.entity.position.y))
            .collect();
    }
    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();
    for start in starts {
        if in_bounds(map, start.0, start.1) && !furniture.contains(&start) {
            visited.insert(start);
            queue.push_back(start);
        }
    }
    while let Some((x, y)) = queue.pop_front() {
        if map.teleport_cells.iter().any(|c| c.x == x && c.y == y) {
            for cell in &map.teleport_cells {
                let p = (cell.x, cell.y);
                if !visited.contains(&p)
                    && !furniture.contains(&p)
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
            if furniture.contains(&(nx, ny)) || !passable_tile(map.tile_at(nx, ny)) {
                continue;
            }
            if edge_blocks(map, x, y, nx, ny) {
                continue;
            }
            visited.insert((nx, ny));
            queue.push_back((nx, ny));
        }
    }
    furniture.clear();
    visited
}

/// Propone una puerta por cada componente de sala inaccesible, eligiendo
/// preferentemente un borde contra pasillo (sala 0).
pub fn suggest_connections(map: &Map) -> Vec<(i32, i32, u8)> {
    let furniture = furniture_set(map);
    let reachable = reachable_from_start(map);
    let w = map.width as i32;
    let h = map.height as i32;
    let mut components: Vec<Vec<(i32, i32)>> = Vec::new();
    let mut seen: HashSet<(i32, i32)> = HashSet::new();
    for y in 0..h {
        for x in 0..w {
            let p = (x, y);
            if seen.contains(&p)
                || reachable.contains(&p)
                || furniture.contains(&p)
                || !walkable_for_connectivity(map.tile_at(x, y))
            {
                continue;
            }
            let mut comp = Vec::new();
            let mut q = VecDeque::new();
            q.push_back(p);
            seen.insert(p);
            while let Some((cx, cy)) = q.pop_front() {
                comp.push((cx, cy));
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let np = (cx + dx, cy + dy);
                    if !in_bounds(map, np.0, np.1)
                        || seen.contains(&np)
                        || reachable.contains(&np)
                        || furniture.contains(&np)
                        || !walkable_for_connectivity(map.tile_at(np.0, np.1))
                    {
                        continue;
                    }
                    seen.insert(np);
                    q.push_back(np);
                }
            }
            components.push(comp);
        }
    }
    let mut out = Vec::new();
    for comp in components {
        let mut best: Option<(usize, i32, i32, u8)> = None;
        for (x, y) in &comp {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                if !reachable.contains(&(nx, ny)) {
                    continue;
                }
                if !walkable_for_connectivity(map.tile_at(nx, ny)) {
                    continue;
                }
                if map.door_between(*x, *y, nx, ny).is_some() {
                    continue;
                }
                if !edge_blocks(map, *x, *y, nx, ny) {
                    continue;
                }
                let dir = if *x != nx { 0u8 } else { 1u8 };
                let ex = (*x).min(nx);
                let ey = (*y).min(ny);
                let pref = if map.room_id_at(nx, ny) == 0 { 0 } else { 1 };
                let cand = (pref, ex, ey, dir);
                if best.as_ref().is_none_or(|b| cand < *b) {
                    best = Some(cand);
                }
            }
        }
        if let Some((_, x, y, dir)) = best {
            out.push((x, y, dir));
        }
    }
    out.sort();
    out.dedup();
    out
}

/// Propone abrir un tile-puerta (`+`) en un muro que separe una componente
/// aislada de una zona alcanzable. Útil cuando no hay bordes pisables.
pub fn suggest_wall_breaks(map: &Map) -> Vec<(i32, i32)> {
    let furniture = furniture_set(map);
    let reachable = reachable_from_start(map);
    let w = map.width as i32;
    let h = map.height as i32;
    let mut components: Vec<Vec<(i32, i32)>> = Vec::new();
    let mut seen: HashSet<(i32, i32)> = HashSet::new();
    for y in 0..h {
        for x in 0..w {
            let p = (x, y);
            if seen.contains(&p)
                || reachable.contains(&p)
                || furniture.contains(&p)
                || !walkable_for_connectivity(map.tile_at(x, y))
            {
                continue;
            }
            let mut comp = Vec::new();
            let mut q = VecDeque::new();
            q.push_back(p);
            seen.insert(p);
            while let Some((cx, cy)) = q.pop_front() {
                comp.push((cx, cy));
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let np = (cx + dx, cy + dy);
                    if !in_bounds(map, np.0, np.1)
                        || seen.contains(&np)
                        || reachable.contains(&np)
                        || furniture.contains(&np)
                        || !walkable_for_connectivity(map.tile_at(np.0, np.1))
                    {
                        continue;
                    }
                    seen.insert(np);
                    q.push_back(np);
                }
            }
            components.push(comp);
        }
    }
    let mut out = Vec::new();
    for comp in components {
        let mut best: Option<(i32, i32)> = None;
        for (x, y) in &comp {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (wx, wy) = (x + dx, y + dy);
                if !in_bounds(map, wx, wy)
                    || wx == 0
                    || wy == 0
                    || wx == w - 1
                    || wy == h - 1
                    || furniture.contains(&(wx, wy))
                {
                    continue;
                }
                if !matches!(map.tile_at(wx, wy), Some(Tile::Wall) | Some(Tile::Blocked)) {
                    continue;
                }
                // El muro debe tener otra casilla alcanzable al otro lado.
                let other = (x + dx * 2, y + dy * 2);
                if !reachable.contains(&other)
                    || !walkable_for_connectivity(map.tile_at(other.0, other.1))
                {
                    continue;
                }
                if best.as_ref().is_none_or(|b| (wx, wy) < *b) {
                    best = Some((wx, wy));
                }
            }
        }
        if let Some(p) = best {
            out.push(p);
        }
    }
    out.sort();
    out.dedup();
    out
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
        if !furniture.blocks_movement {
            continue;
        }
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
