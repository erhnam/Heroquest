//! Validación estructural de mapas: evita campañas que "parsean" pero no se
//! pueden jugar (entidades en muros, salas inaccesibles, muebles mal puestos…).

use std::collections::{HashSet, VecDeque};

use super::{EffectAction, Map, Tile};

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
        if let Some(dest) = map.portal_destination(x, y) {
            if !visited.contains(&dest)
                && !furniture.contains(&dest)
                && passable_tile(map.tile_at(dest.0, dest.1))
            {
                visited.insert(dest);
                queue.push_back(dest);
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

// ---------------------------------------------------------------------------
// Validación de progresión: llaves, cerraduras, salida y efectos
// ---------------------------------------------------------------------------

fn lower_trim(value: &str) -> String {
    value.trim().to_lowercase()
}

fn lock_needs_key(lock: &super::map::MapLock) -> bool {
    let item = lower_trim(&lock.item);
    !(item.starts_with("fortaleza")
        || item.starts_with("fortificado")
        || item.contains("oriental")
        || item.contains("magia_mental"))
}

struct ProgressionSources {
    keys: HashSet<String>,
    items: HashSet<String>,
    flags: HashSet<String>,
    key_names: Vec<String>,
    objective_actions: bool,
}

fn collect_progression_sources(map: &Map) -> ProgressionSources {
    let mut keys = HashSet::new();
    let mut items = HashSet::new();
    let mut flags = HashSet::new();
    let mut key_names = Vec::new();
    let mut objective_actions = false;
    let add_key = |key: &str,
                   keys: &mut HashSet<String>,
                   items: &mut HashSet<String>,
                   names: &mut Vec<String>| {
        let normalized = lower_trim(key);
        if normalized.is_empty() {
            return;
        }
        if keys.insert(normalized.clone()) {
            names.push(key.trim().to_string());
        }
        items.insert(normalized);
    };
    for treasure in &map.special_treasures {
        if treasure.label.to_lowercase().contains("llave") {
            add_key(&treasure.label, &mut keys, &mut items, &mut key_names);
        }
        if let Some(armor) = &treasure.armor {
            items.insert(lower_trim(armor));
        }
        if let Some(artifact) = &treasure.artifact {
            items.insert(lower_trim(artifact));
        }
    }
    for effect in &map.effects {
        for action in &effect.actions {
            match action {
                EffectAction::GiveKey(key) => {
                    add_key(key, &mut keys, &mut items, &mut key_names);
                }
                EffectAction::GiveArtifact(artifact) => {
                    items.insert(lower_trim(artifact));
                }
                EffectAction::SetFlag(flag) | EffectAction::ClearFlag(flag) => {
                    flags.insert(lower_trim(flag));
                }
                EffectAction::MarkObjective => objective_actions = true,
                _ => {}
            }
        }
    }
    // Las entidades rescatables también activan banderas al liberarlas.
    for placement in &map.entity_placements {
        if let Some(flag) = &placement.entity.rescue_flag {
            flags.insert(lower_trim(flag));
        }
    }
    ProgressionSources {
        keys,
        items,
        flags,
        key_names,
        objective_actions,
    }
}

/// BFS de progresión: como `reachable_from_start`, pero las cerraduras
/// `[LOCK]` bloquean el borde hasta que se tiene su llave.
fn reachable_with_keys(map: &Map, keys: &HashSet<String>) -> (HashSet<(i32, i32)>, HashSet<u32>) {
    let furniture = furniture_set(map);
    let w = map.width as i32;
    let h = map.height as i32;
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
    let mut rooms = HashSet::new();
    let mut queue = VecDeque::new();
    for start in starts {
        if in_bounds(map, start.0, start.1) && !furniture.contains(&start) && visited.insert(start)
        {
            queue.push_back(start);
        }
    }
    while let Some((x, y)) = queue.pop_front() {
        let room = map.room_id_at(x, y);
        rooms.insert(room);
        if map.teleport_cells.iter().any(|c| c.x == x && c.y == y) {
            for cell in &map.teleport_cells {
                let p = (cell.x, cell.y);
                if in_bounds(map, p.0, p.1)
                    && !visited.contains(&p)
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
            if let Some(lock) = map.lock_between(x, y, nx, ny)
                && lock_needs_key(lock)
                && !keys.contains(&lower_trim(&lock.item))
            {
                continue;
            }
            if edge_blocks(map, x, y, nx, ny) {
                continue;
            }
            visited.insert((nx, ny));
            queue.push_back((nx, ny));
        }
    }
    let _ = (w, h);
    (visited, rooms)
}

/// Valida la progresión jugable de una misión: cerraduras con llave
/// inalcanzable o inexistente, llaves que no se usan, salida inalcanzable o
/// con requisito imposible, efectos con condiciones imposibles y enemigos
/// encerrados en zonas inalcanzables. Devuelve avisos (no errores de parseo).
pub fn validate_progression(map: &Map) -> Vec<String> {
    let mut warnings = Vec::new();
    let sources = collect_progression_sources(map);

    let mut keys: HashSet<String> = HashSet::new();
    let mut items: HashSet<String> = HashSet::new();
    let mut flags: HashSet<String> = HashSet::new();
    let mut objective = false;
    let mut final_reach: HashSet<(i32, i32)> = HashSet::new();
    let mut final_rooms: HashSet<u32> = HashSet::new();

    for _ in 0..100 {
        let (reach, rooms) = reachable_with_keys(map, &keys);
        let mut changed = false;
        for treasure in &map.special_treasures {
            if !rooms.contains(&treasure.room) {
                continue;
            }
            if treasure.label.to_lowercase().contains("llave") {
                let key = lower_trim(&treasure.label);
                if !key.is_empty() {
                    if keys.insert(key.clone()) {
                        changed = true;
                    }
                    if items.insert(key) {
                        changed = true;
                    }
                }
            }
            if let Some(armor) = &treasure.armor
                && items.insert(lower_trim(armor))
            {
                changed = true;
            }
            if let Some(artifact) = &treasure.artifact
                && items.insert(lower_trim(artifact))
            {
                changed = true;
            }
        }
        for placement in &map.entity_placements {
            let pos = (placement.entity.position.x, placement.entity.position.y);
            if reach.contains(&pos)
                && let Some(flag) = &placement.entity.rescue_flag
                && flags.insert(lower_trim(flag))
            {
                changed = true;
            }
        }
        for effect in &map.effects {
            let room_ok = match effect.room {
                None => !reach.is_empty() || effect.trigger == super::EffectTrigger::Start,
                Some(room) => rooms.contains(&room),
            };
            if !room_ok {
                continue;
            }
            let conditions_ok = effect.requires.iter().all(|condition| match condition {
                super::EffectCondition::HasKey(key) => keys.contains(&lower_trim(key)),
                super::EffectCondition::HasFlag(flag) => flags.contains(&lower_trim(flag)),
                super::EffectCondition::NotFlag(flag) => !flags.contains(&lower_trim(flag)),
                super::EffectCondition::ObjectiveMet => objective,
                _ => true,
            });
            if !conditions_ok {
                continue;
            }
            for action in &effect.actions {
                match action {
                    super::EffectAction::GiveKey(key) => {
                        let key = lower_trim(key);
                        if !key.is_empty() {
                            if keys.insert(key.clone()) {
                                changed = true;
                            }
                            if items.insert(key) {
                                changed = true;
                            }
                        }
                    }
                    super::EffectAction::GiveArtifact(artifact) => {
                        if items.insert(lower_trim(artifact)) {
                            changed = true;
                        }
                    }
                    super::EffectAction::SetFlag(flag) => {
                        if flags.insert(lower_trim(flag)) {
                            changed = true;
                        }
                    }
                    super::EffectAction::ClearFlag(flag) => {
                        flags.remove(&lower_trim(flag));
                    }
                    super::EffectAction::MarkObjective if !objective => {
                        objective = true;
                        changed = true;
                    }
                    _ => {}
                }
            }
        }
        final_reach = reach;
        final_rooms = rooms;
        if !changed {
            break;
        }
    }
    let _ = final_rooms;

    // Cerraduras y puertas.
    for lock in &map.locks {
        let has_door = map
            .doors
            .iter()
            .any(|door| door.x == lock.x && door.y == lock.y && door.dir == lock.dir);
        if !has_door {
            warnings.push(format!(
                "La cerradura [LOCK] de ({}, {}) no coincide con ninguna puerta en ese borde.",
                lock.x, lock.y
            ));
        }
        if !lock_needs_key(lock) {
            continue;
        }
        let needed = lower_trim(&lock.item);
        if !keys.contains(&needed) {
            if sources.keys.contains(&needed) {
                warnings.push(format!(
                    "La cerradura de ({}, {}) necesita «{}», pero no se puede conseguir antes de cruzar esa puerta (¿está detrás de la misma cerradura o en una zona inalcanzable?).",
                    lock.x, lock.y, lock.item
                ));
            } else {
                warnings.push(format!(
                    "La cerradura de ({}, {}) necesita «{}», pero ninguna llave/objeto de la misión lo entrega.",
                    lock.x, lock.y, lock.item
                ));
            }
        }
    }

    // Salida: accesible y con requisito alcanzable.
    let base_reach = reachable_from_start(map);
    let unreachable_enemies: Vec<String> = map
        .entity_placements
        .iter()
        .filter(|p| p.entity.is_enemy())
        .filter(|p| {
            let pos = (p.entity.position.x, p.entity.position.y);
            base_reach.contains(&pos) && !final_reach.contains(&pos)
        })
        .map(|p| {
            format!(
                "{} en ({},{})",
                p.entity.name(),
                p.entity.position.x,
                p.entity.position.y
            )
        })
        .collect();
    if !unreachable_enemies.is_empty() {
        let sample = unreachable_enemies
            .iter()
            .take(3)
            .cloned()
            .collect::<Vec<_>>()
            .join(", ");
        warnings.push(format!(
            "Hay {} enemigo(s) en zonas inalcanzables: {}{}.",
            unreachable_enemies.len(),
            sample,
            if unreachable_enemies.len() > 3 {
                ", …"
            } else {
                ""
            }
        ));
    }
    if let Some((ex, ey)) = map.exit {
        if !in_bounds(map, ex, ey) {
            warnings.push(format!("La salida ({ex}, {ey}) está fuera del tablero."));
        } else {
            if matches!(
                map.tile_at(ex, ey),
                Some(Tile::Wall) | Some(Tile::Blocked) | None
            ) {
                warnings.push(format!(
                    "La salida ({ex}, {ey}) está sobre un muro o roca y no se puede pisar."
                ));
            }
            if !final_reach.contains(&(ex, ey)) {
                warnings.push(format!(
                    "La salida ({ex}, {ey}) no es alcanzable con las llaves disponibles."
                ));
            }
            match &map.exit_requires {
                super::ExitRequirement::Item(item) => {
                    let needed = lower_trim(item);
                    if !items.contains(&needed) {
                        if sources.items.contains(&needed) {
                            warnings.push(format!(
                                "La salida exige «{item}», pero no se puede conseguir antes de llegar a ella."
                            ));
                        } else {
                            warnings.push(format!(
                                "La salida exige «{item}», pero no hay ninguna llave, armadura o artefacto en la misión que lo entregue."
                            ));
                        }
                    }
                }
                super::ExitRequirement::Objective => {
                    if !objective && !sources.objective_actions && !unreachable_enemies.is_empty() {
                        warnings.push(
                            "La salida exige el objetivo, no hay ningún efecto que lo marque y quedan enemigos inalcanzables."
                                .to_string(),
                        );
                    }
                }
                super::ExitRequirement::KillAll => {
                    if !unreachable_enemies.is_empty() {
                        warnings.push(format!(
                            "La salida exige derrotar a todos los monstruos, pero {} está(n) en zonas inalcanzables.",
                            unreachable_enemies.len()
                        ));
                    }
                }
                super::ExitRequirement::Free => {}
            }
        }
    }

    // Condiciones de efectos que no se pueden cumplir.
    for effect in &map.effects {
        for condition in &effect.requires {
            match condition {
                super::EffectCondition::HasKey(key) => {
                    let needed = lower_trim(key);
                    if !sources.keys.contains(&needed) {
                        warnings.push(format!(
                            "El efecto '{}' exige la llave «{key}», pero ninguna llave/objeto de la misión lo entrega.",
                            effect.id
                        ));
                    } else if !keys.contains(&needed) {
                        warnings.push(format!(
                            "El efecto '{}' exige la llave «{key}», pero no se puede conseguir antes de que se dispare.",
                            effect.id
                        ));
                    }
                }
                super::EffectCondition::HasFlag(flag) => {
                    let needed = lower_trim(flag);
                    if !sources.flags.contains(&needed) {
                        warnings.push(format!(
                            "El efecto '{}' exige la bandera «{flag}», pero ningún efecto la activa.",
                            effect.id
                        ));
                    } else if !flags.contains(&needed) {
                        warnings.push(format!(
                            "El efecto '{}' exige la bandera «{flag}», pero no se activa en zonas alcanzables.",
                            effect.id
                        ));
                    }
                }
                _ => {}
            }
        }
    }

    // Llaves que no abren nada en esta misión.
    let mut referenced: HashSet<String> = HashSet::new();
    for lock in &map.locks {
        referenced.insert(lower_trim(&lock.item));
    }
    if let super::ExitRequirement::Item(item) = &map.exit_requires {
        referenced.insert(lower_trim(item));
    }
    for effect in &map.effects {
        for condition in &effect.requires {
            if let super::EffectCondition::HasKey(key) = condition {
                referenced.insert(lower_trim(key));
            }
        }
    }
    for placement in &map.entity_placements {
        if let Some(key) = &placement.entity.avoid_key {
            referenced.insert(lower_trim(key));
        }
    }
    let mut warned_unused = HashSet::new();
    for key in &sources.key_names {
        let normalized = lower_trim(key);
        let sounds_like_key = normalized.contains("llave")
            || normalized.contains("clave")
            || normalized.contains("key");
        if sounds_like_key && !referenced.contains(&normalized) && warned_unused.insert(normalized)
        {
            warnings.push(format!(
                "La llave «{key}» no se usa en cerraduras, salida ni condiciones de esta misión (puede ser narrativa o para otra misión)."
            ));
        }
    }

    warnings
}

#[cfg(test)]
mod progression_tests {
    use super::*;

    const BASE_A: &str = "[TILES]\n\
         #########\n\
         #1111222#\n\
         #1111222#\n\
         #########\n\
         [ENTITIES]\n\
         Hero, 1, 1, 1, Human, Barbarian, -\n\
         ";

    #[test]
    fn lock_with_obtainable_key_has_no_progression_warnings() {
        let map = Map::parse(&format!(
            "{BASE_A}\
             Treasure, 1, Llave de prueba, 0\n\
             [STAIRS]\n1, 1, 1\n\
             [DOORS]\n4, 1, E\n\
             [LOCK]\n4, 1, E, Llave de prueba\n\
             [EXIT]\n7, 1\n"
        ))
        .unwrap();
        let warnings = validate_progression(&map);
        assert!(warnings.is_empty(), "avisos inesperados: {warnings:?}");
    }

    #[test]
    fn lock_key_behind_same_lock_is_reported() {
        let map = Map::parse(&format!(
            "{BASE_A}\
             Treasure, 2, Llave de prueba, 0\n\
             Enemy, 6, 2, 2, Orc, Warrior, -\n\
             [STAIRS]\n1, 1, 1\n\
             [DOORS]\n4, 1, E\n\
             [LOCK]\n4, 1, E, Llave de prueba\n\
             [EXIT]\n7, 1\n"
        ))
        .unwrap();
        let warnings = validate_progression(&map);
        assert!(
            warnings
                .iter()
                .any(|w| w.contains("Llave de prueba") && w.contains("antes de cruzar")),
            "avisos: {warnings:?}"
        );
        assert!(
            warnings
                .iter()
                .any(|w| w.contains("salida") && w.contains("alcanzable")),
            "avisos: {warnings:?}"
        );
        assert!(
            warnings
                .iter()
                .any(|w| w.contains("enemigo") && w.contains("inalcanzable")),
            "avisos: {warnings:?}"
        );
    }

    #[test]
    fn missing_lock_key_and_missing_exit_item_are_reported() {
        let map = Map::parse(&format!(
            "{BASE_A}\
             [STAIRS]\n1, 1, 1\n\
             [DOORS]\n4, 1, E\n\
             [LOCK]\n4, 1, E, Llave inexistente\n\
             [EXIT]\n7, 1, requiere=objeto:amuleto_perdido\n"
        ))
        .unwrap();
        let warnings = validate_progression(&map);
        assert!(
            warnings
                .iter()
                .any(|w| w.contains("Llave inexistente") && w.contains("ninguna llave")),
            "avisos: {warnings:?}"
        );
        assert!(
            warnings
                .iter()
                .any(|w| w.contains("amuleto_perdido") && w.contains("no hay ninguna")),
            "avisos: {warnings:?}"
        );
    }

    #[test]
    fn unused_key_is_reported_but_referenced_key_is_not() {
        let map = Map::parse(&format!(
            "{BASE_A}\
             Treasure, 1, Llave perdida, 0\n\
             [STAIRS]\n1, 1, 1\n\
             [EXIT]\n7, 1\n"
        ))
        .unwrap();
        let warnings = validate_progression(&map);
        assert!(
            warnings
                .iter()
                .any(|w| w.contains("Llave perdida") && w.contains("no se usa")),
            "avisos: {warnings:?}"
        );
    }

    #[test]
    fn effect_with_impossible_flag_is_reported() {
        let map = Map::parse(&format!(
            "{BASE_A}\
             [STAIRS]\n1, 1, 1\n\
             [EXIT]\n7, 1\n\
             [EFFECT]\n\
             id = puerta_magica\n\
             trigger = buscar_tesoro\n\
             sala = 1\n\
             requiere = flag:bandera_que_no_existe\n\
             accion = llave:Llave mágica\n"
        ))
        .unwrap();
        let warnings = validate_progression(&map);
        assert!(
            warnings
                .iter()
                .any(|w| w.contains("puerta_magica") && w.contains("bandera_que_no_existe")),
            "avisos: {warnings:?}"
        );
    }
}
