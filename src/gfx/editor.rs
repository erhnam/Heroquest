use crate::entity::hero::HERO_ARCHETYPES;
use crate::map::{EffectAction, EffectCondition, EffectTrigger, MissionEffect, Tile, TrapType};
use macroquad::prelude::*;

/// Brocha de pintado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Brush {
    Wall,
    Floor,
    Door,
    SecretDoor,
    Spear,
    Pit,
    FallingBlock,
    Axe,
    Blade,
    Acid,
    Stairs,
    MovingBlock,
    Entry,
    DoorEdgeE,
    DoorEdgeS,
    SecretEdgeE,
    SecretEdgeS,
    Teleport,
    MineGold,
}

impl Brush {
    pub const ALL: &'static [(Self, &'static str, KeyCode)] = &[
        (Brush::Wall, "1 Muro", KeyCode::Key1),
        (Brush::Floor, "2 Suelo", KeyCode::Key2),
        (Brush::Door, "3 Puerta", KeyCode::Key3),
        (Brush::SecretDoor, "4 P.Secreta", KeyCode::Key4),
        (Brush::Spear, "5 Lanza", KeyCode::Key5),
        (Brush::Pit, "6 Foso", KeyCode::Key6),
        (Brush::FallingBlock, "7 Bloque", KeyCode::Key7),
        (Brush::Axe, "8 Hacha", KeyCode::Key8),
        (Brush::Blade, "9 Cuchilla", KeyCode::Key9),
        (Brush::Acid, "0 Ácido", KeyCode::Key0),
        (Brush::Stairs, "- Escalera", KeyCode::Minus),
        (Brush::MovingBlock, "= Movedizo", KeyCode::Equal),
        (Brush::Entry, "E Entrada exterior", KeyCode::E),
        (Brush::DoorEdgeE, "[ Puerta E", KeyCode::LeftBracket),
        (Brush::DoorEdgeS, "] Puerta S", KeyCode::RightBracket),
        (Brush::SecretEdgeE, "; P.Secreta E", KeyCode::Semicolon),
        (Brush::SecretEdgeS, "' P.Secreta S", KeyCode::Apostrophe),
        (Brush::Teleport, ", Teletransporte", KeyCode::Comma),
        (Brush::MineGold, ". Oro de mina", KeyCode::Period),
    ];

    pub fn to_tile(self) -> Tile {
        match self {
            Brush::Wall => Tile::Wall,
            Brush::Floor => Tile::Floor,
            Brush::Door => Tile::Door { open: false },
            Brush::SecretDoor => Tile::SecretDoor {
                discovered: false,
                open: false,
            },
            Brush::Spear => Tile::Trap {
                kind: TrapType::Spear,
                discovered: false,
                active: true,
                identified: false,
            },
            Brush::Pit => Tile::Pit {
                discovered: false,
                active: true,
                identified: false,
            },
            Brush::FallingBlock => Tile::Trap {
                kind: TrapType::FallingBlock,
                discovered: false,
                active: true,
                identified: false,
            },
            Brush::Axe => Tile::Trap {
                kind: TrapType::SwingingAxe,
                discovered: false,
                active: true,
                identified: false,
            },
            Brush::Blade => Tile::Trap {
                kind: TrapType::SwingingBlade,
                discovered: false,
                active: true,
                identified: false,
            },
            Brush::Acid => Tile::Trap {
                kind: TrapType::Acid,
                discovered: false,
                active: true,
                identified: false,
            },
            Brush::Stairs => Tile::Stairs,
            Brush::Entry => Tile::Floor,
            Brush::MovingBlock => Tile::Trap {
                kind: TrapType::MovingBlock,
                discovered: true,
                active: true,
                identified: true,
            },
            // Las puertas de borde se gestionan aparte (no son tiles).
            Brush::DoorEdgeE
            | Brush::DoorEdgeS
            | Brush::SecretEdgeE
            | Brush::SecretEdgeS
            | Brush::Teleport
            | Brush::MineGold => Tile::Floor,
        }
    }

    pub fn edge_dir(self) -> Option<u8> {
        match self {
            Brush::DoorEdgeE | Brush::SecretEdgeE => Some(0),
            Brush::DoorEdgeS | Brush::SecretEdgeS => Some(1),
            _ => None,
        }
    }

    pub fn edge_secret(self) -> bool {
        matches!(self, Brush::SecretEdgeE | Brush::SecretEdgeS)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntTool {
    Hero(usize),
    Monster(usize),
    Furniture(usize),
    Overlay(usize),
    Eraser,
}

#[derive(Debug, Clone)]
pub struct EditorHero {
    pub x: i32,
    pub y: i32,
    pub class: String,
}

#[derive(Debug, Clone)]
pub struct EditorMonster {
    pub x: i32,
    pub y: i32,
    pub race: String,
}

#[derive(Debug, Clone)]
pub struct EditorFurniture {
    pub x: i32,
    pub y: i32,
    pub name: String,
    pub symbol: char,
    pub blocks_movement: bool,
    pub blocks_vision: bool,
}

pub const MONSTER_RACES: &[(&str, &str)] = &[
    ("Goblin", "Goblin"),
    ("Orco", "Orc"),
    ("Esqueleto", "Skeleton"),
    ("Zombi", "Zombie"),
    ("Momia", "Mummy"),
    ("Abominación", "Abomination"),
    ("Guerrero del Caos", "ChaosWarrior"),
    ("Guerrero del Terror", "TerrorWarrior"),
    ("Gárgola", "Gargoyle"),
    ("Hechicero del Caos", "ChaosSorcerer"),
    ("Fimir", "Fimir"),
    ("Guerrero Ogro", "OgreWarrior"),
    ("Campeón Ogro", "OgreChampion"),
    ("Comandante Ogro", "OgreCommander"),
    ("Señor Ogro", "OgreLord"),
    ("Ogro Mercenario", "OgreMercenary"),
    ("Oso Polar", "PolarWarBear"),
    ("Goblin Arquero", "GoblinArcher"),
    ("Orco Arquero", "OrcArcher"),
    ("Esqueleto Arquero", "SkeletonArcher"),
];

pub const FURNITURE_KINDS: &[(&str, char)] = &[
    ("Mesa", 'T'),
    ("Altar", 'A'),
    ("Cofre", 'C'),
    ("Tumba", 'U'),
    ("Trono", 'R'),
    ("Librería", 'L'),
    ("Escalera larga", 'E'),
    ("Escalera corta", 'e'),
];

/// Superposiciones que se dibujan sobre el suelo sin bloquear el paso.
pub const OVERLAY_KINDS: &[(&str, char, bool)] = &[
    ("Lava", 'L', false),
    ("Agua", 'W', false),
    ("Niebla", 'N', true),
    ("Telaraña", 'W', false),
    ("Huesos", 'H', false),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorStep {
    Size,
    Paint,
    Entities,
    Effects,
    Save,
}

#[derive(Clone)]
struct EditorHistory {
    tiles: Vec<Tile>,
    doors: Vec<crate::map::map::DoorEdge>,
    entries: Vec<(i32, i32)>,
    teleports: Vec<(u8, i32, i32)>,
    mine_gold: Option<(u32, u32)>,
    heroes: Vec<EditorHero>,
    monsters: Vec<EditorMonster>,
    furniture: Vec<EditorFurniture>,
    effects: Vec<MissionEffect>,
    room_tiles: Vec<crate::map::RoomTile>,
    no_shop: bool,
}

#[derive(Clone)]
struct EffectEdit {
    /// 0 = id, 1 = mensaje.
    field: u8,
    buffer: String,
}

pub struct EditorState {
    pub width: usize,
    pub height: usize,
    pub tiles: Vec<Tile>,
    pub doors: Vec<crate::map::map::DoorEdge>,
    pub teleports: Vec<(u8, i32, i32)>,
    pub mine_gold: Option<(u32, u32)>,
    undo: Vec<EditorHistory>,
    redo: Vec<EditorHistory>,
    pub heroes: Vec<EditorHero>,
    pub monsters: Vec<EditorMonster>,
    pub furniture: Vec<EditorFurniture>,
    pub entries: Vec<(i32, i32)>,
    /// Se cargó el tablero común y se guardará como [BASE] + máscara.
    pub use_base: bool,
    base_path: Option<String>,
    base_tiles: Option<Vec<Tile>>,
    base_rooms: Option<Vec<Vec<u32>>>,
    pub brush: Brush,
    pub tool: EntTool,
    pub step: EditorStep,
    pub name: String,
    pub no_shop: bool,
    pub effects: Vec<MissionEffect>,
    pub room_tiles: Vec<crate::map::RoomTile>,
    pub effect_index: usize,
    effect_edit: Option<EffectEdit>,
    pub status: String,
}

impl Default for EditorState {
    fn default() -> Self {
        Self::new()
    }
}

impl EditorState {
    pub fn new() -> Self {
        let (width, height) = (14, 12);
        Self {
            width,
            height,
            tiles: vec![Tile::Wall; width * height],
            doors: Vec::new(),
            teleports: Vec::new(),
            mine_gold: None,
            undo: Vec::new(),
            redo: Vec::new(),
            heroes: Vec::new(),
            monsters: Vec::new(),
            furniture: Vec::new(),
            entries: Vec::new(),
            use_base: false,
            base_path: None,
            base_tiles: None,
            base_rooms: None,
            brush: Brush::Floor,
            tool: EntTool::Hero(0),
            step: EditorStep::Size,
            name: "mision_custom".to_string(),
            no_shop: false,
            effects: Vec::new(),
            room_tiles: Vec::new(),
            effect_index: 0,
            effect_edit: None,
            status: "Flechas/IzqDer: tamaño. Enter: pintar.".to_string(),
        }
    }

    /// Carga el tablero común como punto de partida. El autor puede borrar
    /// las salas/pasillos que no use y guardar la misión.
    pub fn load_common_board(&mut self) -> Result<(), String> {
        self.load_template("maps/templates/board.txt")
    }

    /// Carga una plantilla de tablero (`maps/templates/*.txt`).
    pub fn load_template(&mut self, path: &str) -> Result<(), String> {
        let candidate = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
        let text = std::fs::read_to_string(&candidate)
            .or_else(|_| std::fs::read_to_string(path))
            .map_err(|e| e.to_string())?;
        let mut rows: Vec<String> = Vec::new();
        let mut inside = false;
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.eq_ignore_ascii_case("[TILES]") {
                inside = true;
                continue;
            }
            if inside {
                if trimmed.starts_with('[') {
                    break;
                }
                if !trimmed.is_empty() {
                    rows.push(trimmed.to_string());
                }
            }
        }
        let height = rows.len();
        let width = rows.first().map(String::len).unwrap_or(0);
        if height == 0 || width == 0 || rows.iter().any(|r| r.len() != width) {
            return Err("La plantilla común no tiene un [TILES] rectangular.".into());
        }
        let mut tiles = Vec::with_capacity(width * height);
        let mut rooms = vec![vec![0u32; width]; height];
        for (y, row) in rows.iter().enumerate() {
            for (x, c) in row.chars().enumerate() {
                tiles.push(match c {
                    '#' => Tile::Wall,
                    'X' => Tile::Blocked,
                    '<' => Tile::Stairs,
                    _ => Tile::Floor,
                });
                rooms[y][x] = room_id_from_char(c);
            }
        }
        self.base_tiles = Some(tiles.clone());
        self.base_rooms = Some(rooms);
        self.base_path = Some(path.to_string());
        self.use_base = true;
        self.width = width;
        self.height = height;
        self.tiles = tiles;
        self.doors.clear();
        self.teleports.clear();
        self.mine_gold = None;
        self.heroes.clear();
        self.monsters.clear();
        self.furniture.clear();
        self.entries.clear();
        self.no_shop = false;
        self.effects.clear();
        self.room_tiles.clear();
        self.effect_index = 0;
        self.effect_edit = None;
        self.undo.clear();
        self.redo.clear();
        self.status = "Tablero común cargado: borra las zonas que no uses.".to_string();
        Ok(())
    }

    pub fn idx(&self, x: i32, y: i32) -> Option<usize> {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return None;
        }
        Some(y as usize * self.width + x as usize)
    }

    pub fn tile_at(&self, x: i32, y: i32) -> Tile {
        self.idx(x, y).map(|i| self.tiles[i]).unwrap_or(Tile::Wall)
    }

    fn snapshot(&self) -> EditorHistory {
        EditorHistory {
            tiles: self.tiles.clone(),
            doors: self.doors.clone(),
            entries: self.entries.clone(),
            teleports: self.teleports.clone(),
            mine_gold: self.mine_gold,
            heroes: self.heroes.clone(),
            monsters: self.monsters.clone(),
            furniture: self.furniture.clone(),
            effects: self.effects.clone(),
            room_tiles: self.room_tiles.clone(),
            no_shop: self.no_shop,
        }
    }

    fn restore(&mut self, h: EditorHistory) {
        self.tiles = h.tiles;
        self.doors = h.doors;
        self.entries = h.entries;
        self.teleports = h.teleports;
        self.mine_gold = h.mine_gold;
        self.heroes = h.heroes;
        self.monsters = h.monsters;
        self.furniture = h.furniture;
        self.effects = h.effects;
        self.room_tiles = h.room_tiles;
        self.no_shop = h.no_shop;
        if self.effect_index >= self.effects.len() {
            self.effect_index = self.effects.len().saturating_sub(1);
        }
        self.effect_edit = None;
    }

    fn push_history(&mut self) {
        self.undo.push(self.snapshot());
        if self.undo.len() > 80 {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    fn undo(&mut self) {
        if let Some(h) = self.undo.pop() {
            self.redo.push(self.snapshot());
            self.restore(h);
            self.status = "Deshecho.".to_string();
        }
    }

    fn redo(&mut self) {
        if let Some(h) = self.redo.pop() {
            self.undo.push(self.snapshot());
            self.restore(h);
            self.status = "Rehecho.".to_string();
        }
    }

    /// Calcula salas por inundación (las puertas separan habitaciones).
    fn compute_rooms(&self) -> Vec<Vec<u32>> {
        let mut rooms = vec![vec![0u32; self.width]; self.height];
        let mut next_room = 1u32;
        let passable = |t: Tile| {
            matches!(
                t,
                Tile::Floor
                    | Tile::Trap { .. }
                    | Tile::Pit { .. }
                    | Tile::Stairs
                    | Tile::SecretDoor { .. }
            )
        };
        for y in 0..self.height {
            for x in 0..self.width {
                if rooms[y][x] != 0 || !passable(self.tiles[y * self.width + x]) {
                    continue;
                }
                // Nueva sala: inundar sin cruzar puertas/muros.
                let mut stack = vec![(x as i32, y as i32)];
                while let Some((cx, cy)) = stack.pop() {
                    if cx < 0 || cy < 0 || cx >= self.width as i32 || cy >= self.height as i32 {
                        continue;
                    }
                    let (ux, uy) = (cx as usize, cy as usize);
                    if rooms[uy][ux] != 0 {
                        continue;
                    }
                    let tile = self.tiles[uy * self.width + ux];
                    if !passable(tile) || matches!(tile, Tile::Door { .. }) {
                        continue;
                    }
                    rooms[uy][ux] = next_room;
                    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        stack.push((cx + dx, cy + dy));
                    }
                }
                next_room += 1;
            }
        }
        rooms
    }

    fn tile_char(tile: Tile, room: u32) -> char {
        match tile {
            Tile::Wall => '#',
            Tile::Blocked => 'X',
            Tile::Floor => room_char(room, '.'),
            // 'D' está reservado para la sala 13; las puertas de casilla
            // usan los símbolos nuevos '+' (cerrada) y '-' (abierta).
            Tile::Door { open: false } => '+',
            Tile::Door { open: true } => '-',
            Tile::SecretDoor { .. } => 'S',
            Tile::Trap { kind, .. } => match kind {
                TrapType::Spear => '^',
                TrapType::FallingBlock => '@',
                TrapType::SwingingAxe => '!',
                TrapType::SwingingBlade => '=',
                TrapType::Acid => '~',
                TrapType::Pit => 'P',
                TrapType::MovingBlock => '%',
                TrapType::Vine => 'v',
                TrapType::Stalactite => 't',
                TrapType::WanderingMonster => 'w',
            },
            Tile::Pit { .. } => 'P',
            Tile::Stairs => '<',
        }
    }

    /// Genera el contenido del .txt y lo valida.
    pub fn render_map(&self) -> Result<String, String> {
        if self.heroes.is_empty() {
            return Err("Coloca al menos un héroe (paso Entidades).".to_string());
        }
        let rooms = self.compute_rooms();
        let room_of = |x: i32, y: i32| {
            if self.entries.contains(&(x, y)) {
                0
            } else {
                rooms[y as usize][x as usize]
            }
        };
        for hero in &self.heroes {
            if !matches!(
                self.tile_at(hero.x, hero.y),
                Tile::Floor | Tile::Trap { .. } | Tile::Pit { .. } | Tile::Stairs
            ) {
                return Err(format!(
                    "El héroe {} está sobre un muro/puerta.",
                    hero.class
                ));
            }
        }
        let mut out = String::from("# Misión creada en el editor\n");
        if self.use_base && self.base_tiles.is_some() && self.base_rooms.is_some() {
            let base = self
                .base_path
                .as_deref()
                .unwrap_or("maps/templates/board.txt");
            out.push_str(&format!("\n[BASE]\n{base}\n"));
        }
        out.push_str("\n[TILES]\n");
        for y in 0..self.height {
            for x in 0..self.width {
                let tile = self.tiles[y * self.width + x];
                let room = room_of(x as i32, y as i32);
                let ch = if self.use_base {
                    if let (Some(bt), Some(br)) = (&self.base_tiles, &self.base_rooms) {
                        let bi = y * self.width + x;
                        let base_tile = bt.get(bi).copied().unwrap_or(Tile::Wall);
                        let base_room = br.get(y).and_then(|r| r.get(x)).copied().unwrap_or(0);
                        if matches!(tile, Tile::Floor)
                            && matches!(base_tile, Tile::Floor)
                            && base_room == room
                        {
                            ':'
                        } else {
                            Self::tile_char(tile, room)
                        }
                    } else {
                        Self::tile_char(tile, room)
                    }
                } else {
                    Self::tile_char(tile, room)
                };
                out.push(ch);
            }
            out.push('\n');
        }
        if !self.entries.is_empty() {
            out.push_str("\n[ENTRY]\n");
            for (x, y) in &self.entries {
                out.push_str(&format!("{x}, {y}\n"));
            }
        }
        out.push_str("\n[ENTITIES]\n");
        for hero in &self.heroes {
            let room = room_of(hero.x, hero.y);
            let race = match hero.class.as_str() {
                "Dwarf" => "Dwarf",
                "Elfo" | "Elf" => "Elf",
                _ => "Human",
            };
            out.push_str(&format!(
                "Hero, {}, {}, {}, {}, {}, -\n",
                hero.x, hero.y, room, race, hero.class
            ));
        }
        for monster in &self.monsters {
            if self.idx(monster.x, monster.y).is_none() {
                continue;
            }
            let room = room_of(monster.x, monster.y);
            out.push_str(&format!(
                "Enemy, {}, {}, {}, {}, Minion, -\n",
                monster.x, monster.y, room, monster.race
            ));
        }
        out.push_str("Wandering, Goblin\n");
        if !self.furniture.is_empty() {
            out.push_str("\n[OBJECTS]\n");
            for furniture in &self.furniture {
                if self.idx(furniture.x, furniture.y).is_none() {
                    continue;
                }
                let room = room_of(furniture.x, furniture.y);
                let (fw, fh) = crate::map::furniture_size(&furniture.name).unwrap_or((1, 1));
                if furniture.blocks_movement {
                    out.push_str(&format!(
                        "Furniture, {}, {}, {}, {}, {}, {}\n",
                        furniture.x, furniture.y, room, furniture.name, fw, fh
                    ));
                } else {
                    let vision = if furniture.blocks_vision {
                        ", vision=si"
                    } else {
                        ""
                    };
                    out.push_str(&format!(
                        "Overlay, {}, {}, {}, {}, {}, {}, bloquea=no{}\n",
                        furniture.x, furniture.y, room, furniture.name, fw, fh, vision
                    ));
                }
            }
        }
        if !self.room_tiles.is_empty() {
            out.push_str("\n[ROOM_TILES]\n");
            let room_bbox = |room: u32| -> Option<(i32, i32, u32, u32)> {
                let mut min_x = i32::MAX;
                let mut min_y = i32::MAX;
                let mut max_x = i32::MIN;
                let mut max_y = i32::MIN;
                for (y, row) in rooms.iter().enumerate() {
                    for (x, &r) in row.iter().enumerate() {
                        if r == room {
                            min_x = min_x.min(x as i32);
                            min_y = min_y.min(y as i32);
                            max_x = max_x.max(x as i32);
                            max_y = max_y.max(y as i32);
                        }
                    }
                }
                (max_x >= min_x).then_some((
                    min_x,
                    min_y,
                    (max_x - min_x + 1) as u32,
                    (max_y - min_y + 1) as u32,
                ))
            };
            for tile in &self.room_tiles {
                out.push_str(&format!("{}, {}", tile.room, tile.image));
                let (x, y, w, h) = if tile.w > 0 && tile.h > 0 {
                    (tile.x, tile.y, tile.w, tile.h)
                } else {
                    room_bbox(tile.room).unwrap_or((tile.x, tile.y, tile.w, tile.h))
                };
                if w > 0 && h > 0 {
                    out.push_str(&format!(", x={x}, y={y}, w={w}, h={h}"));
                }
                if tile.rotation != 0 {
                    out.push_str(&format!(", giro={}", tile.rotation));
                }
                if tile.kind == crate::map::RoomTileKind::Rotating {
                    out.push_str(", tipo=giratoria");
                }
                out.push('\n');
            }
        }
        if !self.effects.is_empty() {
            out.push_str("\n[EFFECT]\n");
            for effect in &self.effects {
                out.push_str(&format!("id = {}\n", effect.id));
                let trigger = match effect.trigger {
                    EffectTrigger::Start => "inicio",
                    EffectTrigger::EnterRoom => "entrar_sala",
                    EffectTrigger::SearchTreasure => "buscar_tesoro",
                    EffectTrigger::Kill => "matar",
                    EffectTrigger::SearchTraps => "buscar_trampas",
                    EffectTrigger::EndTurn => "fin_turno",
                    EffectTrigger::ZargonTurn => "turno_zargon",
                };
                out.push_str(&format!("trigger = {trigger}\n"));
                if let Some(room) = effect.room {
                    out.push_str(&format!("sala = {room}\n"));
                }
                for req in &effect.requires {
                    let text = match req {
                        EffectCondition::HasKey(v) => format!("llave:{v}"),
                        EffectCondition::HasFlag(v) => format!("flag:{v}"),
                        EffectCondition::NotFlag(v) => format!("no_flag:{v}"),
                        EffectCondition::Gold(n) => format!("oro:{n}"),
                        EffectCondition::NoEnemies => "sin_monstruos".to_string(),
                        EffectCondition::NoEnemy(v) => format!("sin_enemigo:{v}"),
                        EffectCondition::ObjectiveMet => "objetivo".to_string(),
                        EffectCondition::EnemyName(v) => format!("enemigo:{v}"),
                    };
                    out.push_str(&format!("requiere = {text}\n"));
                }
                for act in &effect.actions {
                    let text = match act {
                        EffectAction::Message(v) => format!("mensaje:{v}"),
                        EffectAction::SetFlag(v) => format!("flag:{v}"),
                        EffectAction::ClearFlag(v) => format!("quitar_flag:{v}"),
                        EffectAction::GiveKey(v) => format!("llave:{v}"),
                        EffectAction::GiveGold(n) => format!("oro:{n}"),
                        EffectAction::Heal(n) => format!("curar:{n}"),
                        EffectAction::OpenDoor { x, y, dir } => {
                            format!("abrir:{x},{y},{}", if *dir == 0 { "E" } else { "S" })
                        }
                        EffectAction::Spawn { race, x, y, room } => {
                            format!("spawn:{race},{x},{y},{room}")
                        }
                        EffectAction::MarkObjective => "objetivo".to_string(),
                        EffectAction::Teleport { x, y } => format!("teleport:{x},{y}"),
                        EffectAction::RevealRoom(room) => format!("revelar:{room}"),
                        EffectAction::WakeEnemy(name) => format!("despertar:{name}"),
                        EffectAction::GiveArtifact(id) => format!("artefacto:{id}"),
                    };
                    out.push_str(&format!("accion = {text}\n"));
                }
                if effect.repeat {
                    out.push_str("repetir = si\n");
                }
            }
        }
        if self.no_shop {
            out.push_str("\n[NO_SHOP]\n");
        }
        if !self.teleports.is_empty() {
            out.push_str("\n[TELEPORT]\n");
            for (n, x, y) in &self.teleports {
                out.push_str(&format!("{n}, {x}, {y}\n"));
            }
        }
        if let Some((room, amount)) = self.mine_gold {
            out.push_str("\n[MINE_GOLD]\n");
            out.push_str(&format!("{room}, {amount}\n"));
        }
        if !self.doors.is_empty() {
            out.push_str("\n[DOORS]\n");
            for door in &self.doors {
                let dir = if door.dir == 0 { "E" } else { "S" };
                let secret = if door.secret { ", secreta" } else { "" };
                out.push_str(&format!("{}, {}, {}{}\n", door.x, door.y, dir, secret));
            }
        }
        Ok(out)
    }

    pub fn save(&self) -> Result<String, String> {
        let slug: String = self
            .name
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() {
                    c.to_ascii_lowercase()
                } else {
                    '_'
                }
            })
            .collect();
        let slug = slug.trim_matches('_').to_string();
        if slug.is_empty() {
            return Err("Ponle un nombre a la misión.".to_string());
        }
        let content = self.render_map()?;
        // Valida que el motor lo acepta.
        let path = format!("maps/{slug}.txt");
        crate::map::Map::parse_with_base(&content, &path)
            .map_err(|e| format!("Mapa inválido: {e}"))?;
        std::fs::write(&path, content).map_err(|e| format!("No se pudo guardar: {e}"))?;
        Ok(path)
    }
}

fn room_id_from_char(c: char) -> u32 {
    match c {
        '1'..='9' => c.to_digit(10).unwrap_or(0),
        'A'..='Z' => 10 + (c as u32 - 'A' as u32),
        'a'..='z' => 36 + (c as u32 - 'a' as u32),
        _ => 0,
    }
}

fn room_char(room: u32, fallback: char) -> char {
    if room == 0 {
        return fallback;
    }
    if room <= 9 {
        (b'0' + room as u8) as char
    } else if room <= 10 + 25 {
        (b'A' + (room - 10) as u8) as char
    } else if room <= 36 + 25 {
        (b'a' + (room - 36) as u8) as char
    } else {
        fallback
    }
}

/// Dibuja el editor: rejilla + panel lateral.
pub fn draw_editor(ed: &EditorState) {
    use crate::gfx::map::BoardLayout;
    let panel_w = 340.0;
    let layout = BoardLayout {
        ox: (macroquad::prelude::screen_width()
            - panel_w
            - ed.width as f32
                * ((macroquad::prelude::screen_width() - panel_w - 20.0) / ed.width as f32)
                    .min(macroquad::prelude::screen_height() / ed.height as f32)
                    .clamp(8.0, 48.0))
            / 2.0,
        oy: 10.0,
        tile: ((macroquad::prelude::screen_width() - panel_w - 20.0) / ed.width as f32)
            .min(macroquad::prelude::screen_height() / ed.height as f32)
            .clamp(8.0, 48.0),
    };
    let _ = layout;
    draw_grid(ed);
    draw_panel(ed);
}

fn tile_px(ed: &EditorState, panel_w: f32) -> (f32, f32, f32) {
    use macroquad::prelude::screen_height;
    use macroquad::prelude::screen_width;
    let tile = ((screen_width() - panel_w - 20.0) / ed.width as f32)
        .min((screen_height() - 20.0) / ed.height as f32)
        .clamp(8.0, 48.0);
    let ox = (screen_width() - panel_w - tile * ed.width as f32) / 2.0;
    let oy = (screen_height() - tile * ed.height as f32) / 2.0;
    (ox, oy, tile)
}

fn cell_color(tile: Tile, has_entity: bool) -> macroquad::prelude::Color {
    use macroquad::prelude::*;
    let base = match tile {
        Tile::Wall => Color::new(0.25, 0.24, 0.28, 1.0),
        Tile::Blocked => Color::new(0.35, 0.33, 0.36, 1.0),
        Tile::Floor => Color::new(0.80, 0.76, 0.66, 1.0),
        Tile::Stairs => Color::new(0.30, 0.55, 0.35, 1.0),
        Tile::Door { open: false } => Color::new(0.72, 0.55, 0.25, 1.0),
        Tile::Door { open: true } => Color::new(0.55, 0.45, 0.30, 1.0),
        Tile::SecretDoor { .. } => Color::new(0.45, 0.30, 0.55, 1.0),
        Tile::Trap { .. } => Color::new(0.70, 0.25, 0.22, 1.0),
        Tile::Pit { .. } => Color::new(0.15, 0.15, 0.35, 1.0),
    };
    if has_entity {
        Color::new(
            (base.r + 0.2).min(1.0),
            (base.g + 0.2).min(1.0),
            (base.b + 0.2).min(1.0),
            1.0,
        )
    } else {
        base
    }
}

fn draw_grid(ed: &EditorState) {
    use macroquad::prelude::*;
    let panel_w = 340.0;
    let (ox, oy, tile) = tile_px(ed, panel_w);
    for y in 0..ed.height as i32 {
        for x in 0..ed.width as i32 {
            let px = ox + x as f32 * tile;
            let py = oy + y as f32 * tile;
            let has_entity = ed.heroes.iter().any(|e| e.x == x && e.y == y)
                || ed.monsters.iter().any(|e| e.x == x && e.y == y)
                || ed.furniture.iter().any(|e| e.x == x && e.y == y);
            draw_rectangle(px, py, tile, tile, cell_color(ed.tile_at(x, y), has_entity));
            draw_rectangle_lines(px, py, tile, tile, 1.0, BLACK);
        }
    }
    // Entidades como letras.
    for hero in &ed.heroes {
        let (px, py) = (ox + hero.x as f32 * tile, oy + hero.y as f32 * tile);
        draw_circle(px + tile / 2.0, py + tile / 2.0, tile * 0.35, BLUE);
        draw_text("H", px + tile * 0.32, py + tile * 0.68, tile * 0.4, WHITE);
    }
    for monster in &ed.monsters {
        let (px, py) = (ox + monster.x as f32 * tile, oy + monster.y as f32 * tile);
        draw_circle(px + tile / 2.0, py + tile / 2.0, tile * 0.35, RED);
        draw_text("M", px + tile * 0.32, py + tile * 0.68, tile * 0.4, WHITE);
    }
    for furniture in &ed.furniture {
        let (px, py) = (
            ox + furniture.x as f32 * tile,
            oy + furniture.y as f32 * tile,
        );
        draw_rectangle(
            px + tile * 0.15,
            py + tile * 0.15,
            tile * 0.7,
            tile * 0.7,
            YELLOW,
        );
    }
    // Hover.
    let (mx, my) = mouse_position();
    if let Some((cx, cy)) = pixel_to_cell_editor(ed, mx, my, panel_w) {
        draw_rectangle_lines(
            ox + cx as f32 * tile,
            oy + cy as f32 * tile,
            tile,
            tile,
            2.0,
            YELLOW,
        );
    }
}

pub fn pixel_to_cell_editor(
    ed: &EditorState,
    mx: f32,
    my: f32,
    panel_w: f32,
) -> Option<(i32, i32)> {
    let (ox, oy, tile) = tile_px(ed, panel_w);
    if mx < ox || my < oy {
        return None;
    }
    let cx = ((mx - ox) / tile) as i32;
    let cy = ((my - oy) / tile) as i32;
    if cx >= 0 && cy >= 0 && (cx as usize) < ed.width && (cy as usize) < ed.height {
        Some((cx, cy))
    } else {
        None
    }
}

fn draw_panel(ed: &EditorState) {
    use macroquad::prelude::*;
    use macroquad::ui::{hash, root_ui, widgets::Window};
    let panel_w = 340.0;
    let panel_x = screen_width() - panel_w - 10.0;
    if panel_x < 100.0 {
        return;
    }
    Window::new(
        hash!("editor-panel"),
        vec2(panel_x, 10.0),
        vec2(panel_w, screen_height() - 20.0),
    )
    .label("Crear misión")
    .titlebar(true)
    .movable(false)
    .ui(&mut root_ui(), |ui| {
        ui.label(
            None,
            &format!(
                "Paso: {} (1 Tamaño, 2 Pintar, 3 Entidades, 4 Efectos, 5 Guardar)",
                match ed.step {
                    EditorStep::Size => "1 Tamaño",
                    EditorStep::Paint => "2 Pintar",
                    EditorStep::Entities => "3 Entidades",
                    EditorStep::Effects => "4 Efectos",
                    EditorStep::Save => "5 Guardar",
                }
            ),
        );
        ui.separator();
        match ed.step {
            EditorStep::Size => {
                ui.label(None, &format!("Ancho: {}  Alto: {}", ed.width, ed.height));
                ui.label(None, "Flechas/IzqDer: ancho, Arriba/Abajo: alto");
                ui.label(None, "C: tablero común | F: First Light | B: usar [BASE]");
                ui.label(None, "Enter: siguiente | Esc: menú");
                ui.label(None, &ed.status);
            }
            EditorStep::Paint => {
                ui.label(None, "Brocha (teclas indicadas o click):");
                for (brush, name, _) in Brush::ALL {
                    let marker = if *brush == ed.brush { ">" } else { " " };
                    ui.label(None, &format!("{marker} {name}"));
                }
                ui.separator();
                ui.label(
                    None,
                    "Click (o arrastrar): pintar. Ctrl+Z/Ctrl+Y: deshacer/rehacer.",
                );
                ui.label(
                    None,
                    &format!(
                        "N: tienda {} · puertas [ ] ; ' · , teletransporte · . oro de mina",
                        if ed.no_shop {
                            "desactivada"
                        } else {
                            "activada"
                        }
                    ),
                );
                ui.label(
                    None,
                    &format!(
                        "G: ficha de habitación ({} asignadas) · Ctrl+G: borrar",
                        ed.room_tiles.len()
                    ),
                );
            }
            EditorStep::Entities => {
                ui.label(
                    None,
                    "H: héroe | M: monstruo | F: mueble | O: overlay | X: borrar",
                );
                ui.label(None, "Tab: cambiar clase/raza. Click: colocar.");
                ui.label(
                    None,
                    &format!(
                        "Héroes: {}  Monstruos: {}  Muebles/overlays: {}",
                        ed.heroes.len(),
                        ed.monsters.len(),
                        ed.furniture.len()
                    ),
                );
                ui.separator();
                ui.label(None, "E: editor de efectos [EFFECT].");
                ui.label(None, "Esc: atrás. Enter: efectos.");
            }
            EditorStep::Effects => {
                ui.label(None, "A: añadir · Supr: borrar · ↑↓: elegir");
                ui.label(None, "1: trigger · 2: sala · 3: id · 4: mensaje");
                ui.label(None, "5: objetivo · 6: repetir · Enter: guardar");
                ui.separator();
                if ed.effects.is_empty() {
                    ui.label(None, "(sin efectos)");
                } else {
                    for (i, effect) in ed.effects.iter().enumerate() {
                        let mark = if i == ed.effect_index { ">" } else { " " };
                        let trigger = match effect.trigger {
                            EffectTrigger::Start => "inicio",
                            EffectTrigger::EnterRoom => "entrar_sala",
                            EffectTrigger::SearchTreasure => "buscar_tesoro",
                            EffectTrigger::Kill => "matar",
                            EffectTrigger::SearchTraps => "buscar_trampas",
                            EffectTrigger::EndTurn => "fin_turno",
                            EffectTrigger::ZargonTurn => "turno_zargon",
                        };
                        let room = effect
                            .room
                            .map(|r| format!(" sala {r}"))
                            .unwrap_or_default();
                        ui.label(None, &format!("{mark} {} [{}{}]", effect.id, trigger, room));
                    }
                }
                ui.separator();
                ui.label(None, &ed.status);
                ui.label(None, "F5: guardar y probar · Esc: atrás.");
            }
            EditorStep::Save => {
                ui.label(None, &format!("Nombre: {}_", ed.name));
                ui.label(None, "Escribe el nombre (Enter: guardar).");
                ui.separator();
                ui.label(None, &ed.status);
                ui.label(None, "Enter/F5: guardar y probar | Esc: menú.");
            }
        }
    });
}

/// Resultado del editor tras procesar input.
pub enum EditorOutcome {
    /// Seguir editando.
    Continue,
    /// Volver al menú.
    Exit,
    /// Jugar la misión recién guardada.
    Play(String),
}

/// Teclas y ratón del editor. Devuelve el resultado del frame.
pub fn handle_editor(ed: &mut EditorState) -> EditorOutcome {
    use macroquad::prelude::*;
    let panel_w = 340.0;
    // Hover para pintar/colocar.
    let (mx, my) = mouse_position();
    let cell = pixel_to_cell_editor(ed, mx, my, panel_w);
    let ctrl = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
    if ctrl && is_key_pressed(KeyCode::Z) {
        ed.undo();
        return EditorOutcome::Continue;
    }
    if ctrl && is_key_pressed(KeyCode::Y) {
        ed.redo();
        return EditorOutcome::Continue;
    }
    if is_key_pressed(KeyCode::F5) {
        match ed.save() {
            Ok(path) => return EditorOutcome::Play(path),
            Err(err) => ed.status = err,
        }
        return EditorOutcome::Continue;
    }

    match ed.step {
        EditorStep::Size => {
            if is_key_pressed(KeyCode::Left) && ed.width > 8 {
                ed.width -= 1;
                ed.tiles = vec![crate::map::Tile::Wall; ed.width * ed.height];
                ed.base_path = None;
                ed.base_tiles = None;
                ed.base_rooms = None;
                ed.use_base = false;
                ed.heroes.clear();
                ed.monsters.clear();
                ed.furniture.clear();
            }
            if is_key_pressed(KeyCode::Right) && ed.width < 28 {
                ed.width += 1;
                ed.tiles = vec![crate::map::Tile::Wall; ed.width * ed.height];
                ed.base_path = None;
                ed.base_tiles = None;
                ed.base_rooms = None;
                ed.use_base = false;
                ed.heroes.clear();
                ed.monsters.clear();
                ed.furniture.clear();
            }
            if is_key_pressed(KeyCode::Up) && ed.height > 8 {
                ed.height -= 1;
                ed.tiles = vec![crate::map::Tile::Wall; ed.width * ed.height];
                ed.base_path = None;
                ed.base_tiles = None;
                ed.base_rooms = None;
                ed.use_base = false;
                ed.heroes.clear();
                ed.monsters.clear();
                ed.furniture.clear();
            }
            if is_key_pressed(KeyCode::Down) && ed.height < 21 {
                ed.height += 1;
                ed.tiles = vec![crate::map::Tile::Wall; ed.width * ed.height];
                ed.base_path = None;
                ed.base_tiles = None;
                ed.base_rooms = None;
                ed.use_base = false;
                ed.heroes.clear();
                ed.monsters.clear();
                ed.furniture.clear();
            }
            if is_key_pressed(KeyCode::C)
                && let Err(err) = ed.load_common_board()
            {
                ed.status = err;
            }
            if is_key_pressed(KeyCode::F)
                && let Err(err) = ed.load_template("maps/templates/first_light.txt")
            {
                ed.status = err;
            }
            if is_key_pressed(KeyCode::B) && ed.base_tiles.is_some() {
                ed.use_base = !ed.use_base;
                ed.status = if ed.use_base {
                    "Guardar con [BASE] + máscara.".to_string()
                } else {
                    "Guardar con [TILES] completo.".to_string()
                };
            }
            if is_key_pressed(KeyCode::Enter) {
                ed.step = EditorStep::Paint;
            }
            if is_key_pressed(KeyCode::Escape) {
                return EditorOutcome::Exit;
            }
        }
        EditorStep::Paint => {
            if is_key_pressed(KeyCode::G)
                && let Some((cx, cy)) = cell
            {
                let rooms = ed.compute_rooms();
                if let Some(&room) = rooms.get(cy as usize).and_then(|row| row.get(cx as usize))
                    && room > 0
                {
                    if ctrl {
                        ed.push_history();
                        ed.room_tiles.retain(|t| t.room != room);
                        ed.status = format!("Ficha de sala {room} eliminada.");
                    } else {
                        let images: Vec<&str> = crate::map::room_tile::ROOM_TILE_IMAGES
                            .iter()
                            .map(|(n, _)| *n)
                            .collect();
                        if let Some(pos) = ed.room_tiles.iter().position(|t| t.room == room) {
                            ed.push_history();
                            let current = ed.room_tiles[pos].image.clone();
                            let next = images
                                .iter()
                                .position(|n| *n == current)
                                .map(|p| images[(p + 1) % images.len()])
                                .unwrap_or(images[0]);
                            ed.room_tiles[pos].image = next.to_string();
                            ed.status = format!("Sala {room}: ficha {next}");
                        } else if !images.is_empty() {
                            ed.push_history();
                            ed.room_tiles.push(crate::map::RoomTile {
                                room,
                                image: images[0].to_string(),
                                kind: crate::map::RoomTileKind::Normal,
                                x: 0,
                                y: 0,
                                w: 0,
                                h: 0,
                                rotation: 0,
                                doors: Vec::new(),
                            });
                            ed.status = format!("Sala {room}: ficha {}", images[0]);
                        }
                    }
                }
            }
            for (brush, _, code) in Brush::ALL {
                if is_key_pressed(*code) {
                    ed.brush = *brush;
                }
            }
            if is_mouse_button_down(MouseButton::Left)
                && let Some((x, y)) = cell
            {
                if let Some(dir) = ed.brush.edge_dir() {
                    ed.push_history();
                    if let Some(pos) = ed
                        .doors
                        .iter()
                        .position(|d| d.x == x && d.y == y && d.dir == dir)
                    {
                        ed.doors.remove(pos);
                    } else {
                        ed.doors.push(crate::map::map::DoorEdge {
                            x,
                            y,
                            dir,
                            open: false,
                            secret: ed.brush.edge_secret(),
                        });
                    }
                } else if ed.brush == Brush::Teleport {
                    ed.push_history();
                    if let Some(pos) = ed.teleports.iter().position(|t| t.1 == x && t.2 == y) {
                        ed.teleports.remove(pos);
                    } else {
                        let n = 2 + (ed.teleports.len() as u8 % 11);
                        ed.teleports.push((n, x, y));
                    }
                } else if ed.brush == Brush::MineGold {
                    ed.push_history();
                    let rooms = ed.compute_rooms();
                    let room = rooms[y as usize][x as usize];
                    ed.mine_gold = Some((room, 5000));
                } else if ed.brush == Brush::Entry {
                    ed.push_history();
                    if let Some(pos) = ed.entries.iter().position(|&(ex, ey)| ex == x && ey == y) {
                        ed.entries.remove(pos);
                    } else {
                        ed.entries.push((x, y));
                        if let Some(i) = ed.idx(x, y) {
                            ed.tiles[i] = Tile::Floor;
                        }
                    }
                } else if let Some(i) = ed.idx(x, y)
                    && ed.tiles[i] != ed.brush.to_tile()
                {
                    ed.push_history();
                    ed.tiles[i] = ed.brush.to_tile();
                }
            }
            if is_key_pressed(KeyCode::N) {
                ed.push_history();
                ed.no_shop = !ed.no_shop;
                ed.status = if ed.no_shop {
                    "Misión sin tienda al terminar.".to_string()
                } else {
                    "Misión con tienda al terminar.".to_string()
                };
            }
            if is_key_pressed(KeyCode::Enter) {
                ed.step = EditorStep::Entities;
            }
            if is_key_pressed(KeyCode::Escape) {
                ed.step = EditorStep::Size;
            }
        }
        EditorStep::Entities => {
            if is_key_pressed(KeyCode::H) {
                ed.tool = EntTool::Hero(0);
            }
            if is_key_pressed(KeyCode::M) {
                ed.tool = EntTool::Monster(0);
            }
            if is_key_pressed(KeyCode::F) {
                ed.tool = EntTool::Furniture(0);
            }
            if is_key_pressed(KeyCode::O) {
                ed.tool = EntTool::Overlay(0);
            }
            if is_key_pressed(KeyCode::X) {
                ed.tool = EntTool::Eraser;
            }
            if is_key_pressed(KeyCode::E) {
                ed.step = EditorStep::Effects;
                ed.effect_edit = None;
            }
            if is_key_pressed(KeyCode::Tab) {
                cycle_tool(ed);
            }
            if is_mouse_button_pressed(MouseButton::Left)
                && let Some((x, y)) = cell
            {
                ed.push_history();
                place_at(ed, x, y);
            }
            if is_mouse_button_pressed(MouseButton::Right)
                && let Some((x, y)) = cell
            {
                ed.push_history();
                erase_at(ed, x, y);
            }
            if is_key_pressed(KeyCode::Enter) {
                ed.step = EditorStep::Effects;
                ed.effect_edit = None;
                ed.status = "Efectos de misión: A añadir, 1-6 editar.".to_string();
            }
            if is_key_pressed(KeyCode::Escape) {
                ed.step = EditorStep::Paint;
            }
        }
        EditorStep::Effects => {
            if !ed.effects.is_empty() {
                if is_key_pressed(KeyCode::Up) {
                    ed.effect_index = ed.effect_index.saturating_sub(1);
                    ed.effect_edit = None;
                }
                if is_key_pressed(KeyCode::Down) && ed.effect_index + 1 < ed.effects.len() {
                    ed.effect_index += 1;
                    ed.effect_edit = None;
                }
            }
            if let Some(mut edit) = ed.effect_edit.clone() {
                if let Some(ch) = get_char_pressed()
                    && !ch.is_control()
                    && edit.buffer.chars().count() < 48
                {
                    edit.buffer.push(ch);
                }
                if is_key_pressed(KeyCode::Backspace) {
                    edit.buffer.pop();
                }
                if is_key_pressed(KeyCode::Escape) {
                    ed.effect_edit = None;
                } else if is_key_pressed(KeyCode::Enter) {
                    let text = edit.buffer.trim().to_string();
                    let idx = ed.effect_index;
                    if edit.field == 0 && !text.is_empty() {
                        let duplicate = ed
                            .effects
                            .iter()
                            .enumerate()
                            .any(|(i, e)| i != idx && e.id == text);
                        if duplicate {
                            ed.status = "Id de efecto duplicado.".to_string();
                        } else if let Some(effect) = ed.effects.get_mut(idx) {
                            effect.id = text;
                            ed.effect_edit = None;
                            ed.status = "Efecto actualizado.".to_string();
                        }
                    } else if edit.field == 1
                        && let Some(effect) = ed.effects.get_mut(idx)
                    {
                        let mut updated = false;
                        for action in effect.actions.iter_mut() {
                            if let EffectAction::Message(value) = action {
                                *value = text.clone();
                                updated = true;
                                break;
                            }
                        }
                        if !updated {
                            effect.actions.push(EffectAction::Message(text));
                        }
                        ed.effect_edit = None;
                        ed.status = "Mensaje actualizado.".to_string();
                    }
                } else {
                    ed.effect_edit = Some(edit);
                }
                return EditorOutcome::Continue;
            }
            if is_key_pressed(KeyCode::A) {
                ed.push_history();
                let mut n = ed.effects.len() + 1;
                let id = loop {
                    let candidate = format!("efecto_{n}");
                    if !ed.effects.iter().any(|e| e.id == candidate) {
                        break candidate;
                    }
                    n += 1;
                };
                ed.effects.push(MissionEffect {
                    id,
                    trigger: EffectTrigger::SearchTreasure,
                    room: None,
                    requires: Vec::new(),
                    actions: vec![EffectAction::Message("Nuevo efecto de misión.".to_string())],
                    repeat: false,
                });
                ed.effect_index = ed.effects.len() - 1;
                ed.status = "Efecto añadido.".to_string();
            }
            if (is_key_pressed(KeyCode::Delete) || is_key_pressed(KeyCode::X))
                && !ed.effects.is_empty()
            {
                ed.push_history();
                ed.effects.remove(ed.effect_index);
                ed.effect_index = ed.effect_index.min(ed.effects.len().saturating_sub(1));
                ed.status = "Efecto borrado.".to_string();
            }
            let idx = ed.effect_index;
            if is_key_pressed(KeyCode::Key1) && ed.effects.get(idx).is_some() {
                ed.push_history();
                if let Some(effect) = ed.effects.get_mut(idx) {
                    effect.trigger = match effect.trigger {
                        EffectTrigger::Start => EffectTrigger::EnterRoom,
                        EffectTrigger::EnterRoom => EffectTrigger::SearchTreasure,
                        EffectTrigger::SearchTreasure => EffectTrigger::SearchTraps,
                        EffectTrigger::SearchTraps => EffectTrigger::Kill,
                        EffectTrigger::Kill => EffectTrigger::EndTurn,
                        EffectTrigger::EndTurn => EffectTrigger::ZargonTurn,
                        EffectTrigger::ZargonTurn => EffectTrigger::Start,
                    };
                }
            }
            if is_key_pressed(KeyCode::Key2) && ed.effects.get(idx).is_some() {
                ed.push_history();
                if let Some(effect) = ed.effects.get_mut(idx) {
                    effect.room = match effect.room {
                        None => Some(1),
                        Some(r) if r < 26 => Some(r + 1),
                        Some(_) => None,
                    };
                    if effect.trigger == EffectTrigger::Start {
                        effect.room = None;
                    }
                }
            }
            if is_key_pressed(KeyCode::Key3)
                && let Some(effect) = ed.effects.get(idx)
            {
                ed.effect_edit = Some(EffectEdit {
                    field: 0,
                    buffer: effect.id.clone(),
                });
            }
            if is_key_pressed(KeyCode::Key4)
                && let Some(effect) = ed.effects.get(idx)
            {
                let current = effect
                    .actions
                    .iter()
                    .find_map(|a| match a {
                        EffectAction::Message(m) => Some(m.clone()),
                        _ => None,
                    })
                    .unwrap_or_default();
                ed.effect_edit = Some(EffectEdit {
                    field: 1,
                    buffer: current,
                });
            }
            if is_key_pressed(KeyCode::Key5) && ed.effects.get(idx).is_some() {
                ed.push_history();
                if let Some(effect) = ed.effects.get_mut(idx) {
                    if let Some(pos) = effect
                        .actions
                        .iter()
                        .position(|a| matches!(a, EffectAction::MarkObjective))
                    {
                        effect.actions.remove(pos);
                    } else {
                        effect.actions.push(EffectAction::MarkObjective);
                    }
                }
            }
            if is_key_pressed(KeyCode::Key6) && ed.effects.get(idx).is_some() {
                ed.push_history();
                if let Some(effect) = ed.effects.get_mut(idx) {
                    effect.repeat = !effect.repeat;
                }
            }
            if is_key_pressed(KeyCode::Enter) {
                ed.step = EditorStep::Save;
                ed.status = "Escribe el nombre y pulsa Enter para guardar.".to_string();
            }
            if is_key_pressed(KeyCode::Escape) {
                ed.step = EditorStep::Entities;
            }
        }
        EditorStep::Save => {
            if let Some(ch) = get_char_pressed()
                && (ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')
                && ed.name.len() < 24
            {
                ed.name.push(ch.to_ascii_lowercase());
            }
            if is_key_pressed(KeyCode::Backspace) {
                ed.name.pop();
            }
            if is_key_pressed(KeyCode::Enter) {
                match ed.save() {
                    Ok(path) => return EditorOutcome::Play(path),
                    Err(err) => ed.status = err,
                }
            }
            if is_key_pressed(KeyCode::Escape) {
                return EditorOutcome::Exit;
            }
        }
    }
    EditorOutcome::Continue
}

fn cycle_tool(ed: &mut EditorState) {
    match ed.tool {
        EntTool::Hero(i) => {
            ed.tool = EntTool::Hero((i + 1) % HERO_ARCHETYPES.len().max(1));
        }
        EntTool::Monster(i) => {
            ed.tool = EntTool::Monster((i + 1) % MONSTER_RACES.len().max(1));
        }
        EntTool::Furniture(i) => {
            ed.tool = EntTool::Furniture((i + 1) % FURNITURE_KINDS.len().max(1));
        }
        EntTool::Overlay(i) => {
            ed.tool = EntTool::Overlay((i + 1) % OVERLAY_KINDS.len().max(1));
        }
        EntTool::Eraser => {
            ed.tool = EntTool::Hero(0);
        }
    }
}

fn place_at(ed: &mut EditorState, x: i32, y: i32) {
    erase_at(ed, x, y);
    match ed.tool {
        EntTool::Hero(i) => {
            if let Some(arch) = HERO_ARCHETYPES.get(i % HERO_ARCHETYPES.len().max(1)) {
                ed.heroes.push(EditorHero {
                    x,
                    y,
                    class: arch.class.to_string(),
                });
            }
        }
        EntTool::Monster(i) => {
            if let Some((_, race)) = MONSTER_RACES.get(i % MONSTER_RACES.len().max(1)) {
                ed.monsters.push(EditorMonster {
                    x,
                    y,
                    race: race.to_string(),
                });
            }
        }
        EntTool::Furniture(i) => {
            if let Some((name, symbol)) = FURNITURE_KINDS.get(i % FURNITURE_KINDS.len().max(1)) {
                ed.furniture.push(EditorFurniture {
                    x,
                    y,
                    name: name.to_string(),
                    symbol: *symbol,
                    blocks_movement: true,
                    blocks_vision: false,
                });
            }
        }
        EntTool::Overlay(i) => {
            if let Some((name, symbol, vision)) = OVERLAY_KINDS.get(i % OVERLAY_KINDS.len().max(1))
            {
                ed.furniture.push(EditorFurniture {
                    x,
                    y,
                    name: name.to_string(),
                    symbol: *symbol,
                    blocks_movement: false,
                    blocks_vision: *vision,
                });
            }
        }
        EntTool::Eraser => {}
    }
}

fn erase_at(ed: &mut EditorState, x: i32, y: i32) {
    ed.entries.retain(|&(ex, ey)| !(ex == x && ey == y));
    ed.heroes.retain(|e| !(e.x == x && e.y == y));
    ed.monsters.retain(|e| !(e.x == x && e.y == y));
    ed.furniture.retain(|e| !(e.x == x && e.y == y));
}
