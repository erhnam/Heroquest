use crate::entity::hero::HERO_ARCHETYPES;
use crate::gfx::assets::Assets;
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

    /// Nombre corto para la paleta visual.
    pub fn label(self) -> &'static str {
        match self {
            Brush::Wall => "Muro",
            Brush::Floor => "Suelo",
            Brush::Door => "Puerta",
            Brush::SecretDoor => "P. secreta",
            Brush::Spear => "Lanza",
            Brush::Pit => "Foso",
            Brush::FallingBlock => "Bloque",
            Brush::Axe => "Hacha",
            Brush::Blade => "Cuchilla",
            Brush::Acid => "Ácido",
            Brush::Stairs => "Escalera",
            Brush::MovingBlock => "Movedizo",
            Brush::Entry => "Entrada",
            Brush::DoorEdgeE => "Puerta E",
            Brush::DoorEdgeS => "Puerta S",
            Brush::SecretEdgeE => "Secreta E",
            Brush::SecretEdgeS => "Secreta S",
            Brush::Teleport => "Teletransp.",
            Brush::MineGold => "Oro mina",
        }
    }

    /// Tecla rápida que selecciona esta brocha.
    pub fn shortcut(self) -> &'static str {
        match self {
            Brush::Wall => "1",
            Brush::Floor => "2",
            Brush::Door => "3",
            Brush::SecretDoor => "4",
            Brush::Spear => "5",
            Brush::Pit => "6",
            Brush::FallingBlock => "7",
            Brush::Axe => "8",
            Brush::Blade => "9",
            Brush::Acid => "0",
            Brush::Stairs => "-",
            Brush::MovingBlock => "=",
            Brush::Entry => "E",
            Brush::DoorEdgeE => "[",
            Brush::DoorEdgeS => "]",
            Brush::SecretEdgeE => ";",
            Brush::SecretEdgeS => "'",
            Brush::Teleport => ",",
            Brush::MineGold => ".",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Brush::Wall => "Muro: bloquea el paso y la visión. Úsalo para cerrar salas y pasillos.",
            Brush::Floor => "Suelo transitable. Las salas se separan con muros y puertas.",
            Brush::Door => "Puerta de casilla cerrada. Al cruzarla se abre.",
            Brush::SecretDoor => "Puerta secreta de casilla: se descubre al buscar.",
            Brush::Spear => "Trampa de lanzas: hiere al héroe que la pisa.",
            Brush::Pit => "Foso: obliga a saltar o buscar otra ruta.",
            Brush::FallingBlock => "Bloque que cae del techo al pisar la casilla.",
            Brush::Axe => "Trampa de hacha oscilante.",
            Brush::Blade => "Trampa de cuchilla oscilante.",
            Brush::Acid => "Charco de ácido: daña al cruzarlo.",
            Brush::Stairs => "Escalera hacia otra planta o nivel.",
            Brush::MovingBlock => "Bloque movedizo que se desplaza por la sala.",
            Brush::Entry => "Marca la entrada exterior de la misión (se guarda en [ENTRY]).",
            Brush::DoorEdgeE => "Puerta en el borde este de la casilla (se guarda en [DOORS]).",
            Brush::DoorEdgeS => "Puerta en el borde sur de la casilla (se guarda en [DOORS]).",
            Brush::SecretEdgeE => "Puerta secreta en el borde este (se guarda en [DOORS]).",
            Brush::SecretEdgeS => "Puerta secreta en el borde sur (se guarda en [DOORS]).",
            Brush::Teleport => "Casilla de teletransporte (se guarda en [TELEPORT]).",
            Brush::MineGold => "Marca la sala como mina de oro (se guarda en [MINE_GOLD]).",
        }
    }

    /// Ruta PNG que representa la brocha en la paleta lateral.
    pub fn icon(self) -> &'static str {
        use crate::gfx::assets::{TileIcon, tile_icon};
        match self {
            Brush::Wall => "images/Items/SingleBlockedSquare.png",
            Brush::Floor => "images/Tiles/Square_room.png",
            Brush::Door => tile_icon(TileIcon::DoorClosed),
            Brush::SecretDoor => tile_icon(TileIcon::SecretClosed),
            Brush::Spear => tile_icon(TileIcon::Trap(TrapType::Spear)),
            Brush::Pit => tile_icon(TileIcon::Pit),
            Brush::FallingBlock => tile_icon(TileIcon::Trap(TrapType::FallingBlock)),
            Brush::Axe => tile_icon(TileIcon::Trap(TrapType::SwingingAxe)),
            Brush::Blade => tile_icon(TileIcon::Trap(TrapType::SwingingBlade)),
            Brush::Acid => tile_icon(TileIcon::Trap(TrapType::Acid)),
            Brush::Stairs => tile_icon(TileIcon::Stairs),
            Brush::MovingBlock => tile_icon(TileIcon::Trap(TrapType::MovingBlock)),
            Brush::Entry => tile_icon(TileIcon::DoorOpen),
            Brush::DoorEdgeE | Brush::DoorEdgeS => tile_icon(TileIcon::DoorClosed),
            Brush::SecretEdgeE | Brush::SecretEdgeS => tile_icon(TileIcon::SecretClosed),
            Brush::Teleport => "images/Traps/Teletransporte_A.png",
            Brush::MineGold => "images/Items/Pickaxe.png",
        }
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

/// Categorías visuales de la paleta lateral del editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaletteCategory {
    Terrain,
    Doors,
    Traps,
    Special,
    RoomTiles,
    Heroes,
    Monsters,
    Furniture,
    Overlays,
    Eraser,
}

impl PaletteCategory {
    pub const PAINT: &'static [Self] = &[
        Self::Terrain,
        Self::Doors,
        Self::Traps,
        Self::Special,
        Self::RoomTiles,
    ];
    pub const ENTITIES: &'static [Self] = &[
        Self::Heroes,
        Self::Monsters,
        Self::Furniture,
        Self::Overlays,
        Self::Eraser,
    ];

    pub fn for_step(step: EditorStep) -> &'static [Self] {
        match step {
            EditorStep::Paint => Self::PAINT,
            EditorStep::Entities => Self::ENTITIES,
            _ => &[],
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Terrain => "Terreno",
            Self::Doors => "Puertas",
            Self::Traps => "Trampas",
            Self::Special => "Especial",
            Self::RoomTiles => "Fichas",
            Self::Heroes => "Héroes",
            Self::Monsters => "Monstruos",
            Self::Furniture => "Muebles",
            Self::Overlays => "Capas",
            Self::Eraser => "Borrar",
        }
    }

    pub fn icon(self) -> Option<&'static str> {
        use crate::gfx::assets::{TileIcon, tile_icon};
        Some(match self {
            Self::Terrain => "images/Tiles/Square_room.png",
            Self::Doors => tile_icon(TileIcon::DoorClosed),
            Self::Traps => tile_icon(TileIcon::Trap(TrapType::Spear)),
            Self::Special => tile_icon(TileIcon::Stairs),
            Self::RoomTiles => "images/Tiles/Throne_room.png",
            Self::Heroes => "images/Heroes/Barbarian.png",
            Self::Monsters => "images/Monsters/Goblin.png",
            Self::Furniture => "images/Furniture/Table.png",
            Self::Overlays => "images/Items/Lava.png",
            Self::Eraser => "images/Markers/Token_X.png",
        })
    }

    pub fn shortcut(self) -> Option<&'static str> {
        match self {
            Self::RoomTiles => Some("G"),
            Self::Heroes => Some("H"),
            Self::Monsters => Some("M"),
            Self::Furniture => Some("F"),
            Self::Overlays => Some("O"),
            Self::Eraser => Some("X"),
            _ => None,
        }
    }

    pub fn for_brush(brush: Brush) -> Self {
        match brush {
            Brush::Wall | Brush::Floor | Brush::Entry => Self::Terrain,
            Brush::Door
            | Brush::SecretDoor
            | Brush::DoorEdgeE
            | Brush::DoorEdgeS
            | Brush::SecretEdgeE
            | Brush::SecretEdgeS => Self::Doors,
            Brush::Spear
            | Brush::Pit
            | Brush::FallingBlock
            | Brush::Axe
            | Brush::Blade
            | Brush::Acid
            | Brush::MovingBlock => Self::Traps,
            Brush::Stairs | Brush::Teleport | Brush::MineGold => Self::Special,
        }
    }

    pub fn for_tool(tool: EntTool) -> Self {
        match tool {
            EntTool::Hero(_) => Self::Heroes,
            EntTool::Monster(_) => Self::Monsters,
            EntTool::Furniture(_) => Self::Furniture,
            EntTool::Overlay(_) => Self::Overlays,
            EntTool::Eraser => Self::Eraser,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaletteAction {
    Brush(Brush),
    Hero(usize),
    Monster(usize),
    Furniture(usize),
    Overlay(usize),
    RoomTile(usize),
    Eraser,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaletteEntry {
    pub action: PaletteAction,
    pub label: &'static str,
    pub image: Option<&'static str>,
    pub description: &'static str,
    pub shortcut: Option<&'static str>,
}

fn hero_palette_image(class: &str) -> Option<&'static str> {
    crate::gfx::assets::hero_icon(class)
        .or_else(|| crate::gfx::assets::token_icon(class.chars().next().unwrap_or('H')))
}

fn monster_palette_image(race: &str) -> Option<&'static str> {
    crate::gfx::assets::monster_icon(&race.to_ascii_lowercase())
        .or_else(|| crate::gfx::assets::token_icon('M'))
}

/// Construye las piezas visibles de una categoría de la paleta.
pub fn palette_entries(category: PaletteCategory) -> Vec<PaletteEntry> {
    use crate::gfx::assets::{furniture_icon, token_icon};
    match category {
        PaletteCategory::Terrain
        | PaletteCategory::Doors
        | PaletteCategory::Traps
        | PaletteCategory::Special => Brush::ALL
            .iter()
            .filter(|(brush, _, _)| PaletteCategory::for_brush(*brush) == category)
            .map(|(brush, _, _)| PaletteEntry {
                action: PaletteAction::Brush(*brush),
                label: brush.label(),
                image: Some(brush.icon()),
                description: brush.description(),
                shortcut: Some(brush.shortcut()),
            })
            .collect(),
        PaletteCategory::RoomTiles => crate::map::room_tile::ROOM_TILE_IMAGES
            .iter()
            .enumerate()
            .map(|(i, (name, path))| PaletteEntry {
                action: PaletteAction::RoomTile(i),
                label: name,
                image: Some(path),
                description: "Ficha de habitación. Pulsa G sobre una casilla de la sala para aplicarla; Ctrl+G la quita.",
                shortcut: Some("G"),
            })
            .collect(),
        PaletteCategory::Heroes => HERO_ARCHETYPES
            .iter()
            .enumerate()
            .map(|(i, arch)| PaletteEntry {
                action: PaletteAction::Hero(i),
                label: arch.display,
                image: hero_palette_image(arch.class),
                description: arch.special,
                shortcut: Some("H"),
            })
            .collect(),
        PaletteCategory::Monsters => MONSTER_RACES
            .iter()
            .enumerate()
            .map(|(i, (name, race))| PaletteEntry {
                action: PaletteAction::Monster(i),
                label: name,
                image: monster_palette_image(race),
                description: "Enemigo. Haz clic en una casilla para colocarlo; Tab cambia de raza.",
                shortcut: Some("M"),
            })
            .collect(),
        PaletteCategory::Furniture => FURNITURE_KINDS
            .iter()
            .enumerate()
            .map(|(i, (name, _))| PaletteEntry {
                action: PaletteAction::Furniture(i),
                label: name,
                image: furniture_icon(name),
                description: "Mueble sólido: ocupa su huella y bloquea el paso.",
                shortcut: Some("F"),
            })
            .collect(),
        PaletteCategory::Overlays => OVERLAY_KINDS
            .iter()
            .enumerate()
            .map(|(i, (name, _, vision))| PaletteEntry {
                action: PaletteAction::Overlay(i),
                label: name,
                image: furniture_icon(name),
                description: if *vision {
                    "Superposición sobre el suelo: bloquea la visión pero no el paso."
                } else {
                    "Superposición sobre el suelo: no bloquea el paso."
                },
                shortcut: Some("O"),
            })
            .collect(),
        PaletteCategory::Eraser => vec![PaletteEntry {
            action: PaletteAction::Eraser,
            label: "Borrar",
            image: token_icon('X'),
            description: "Borra héroes, monstruos, muebles y capas de la casilla. Clic derecho también borra.",
            shortcut: Some("X"),
        }],
    }
}

pub fn is_palette_action_active(ed: &EditorState, action: PaletteAction) -> bool {
    match action {
        PaletteAction::Brush(brush) => ed.brush == brush,
        PaletteAction::Hero(i) => ed.tool == EntTool::Hero(i),
        PaletteAction::Monster(i) => ed.tool == EntTool::Monster(i),
        PaletteAction::Furniture(i) => ed.tool == EntTool::Furniture(i),
        PaletteAction::Overlay(i) => ed.tool == EntTool::Overlay(i),
        PaletteAction::RoomTile(i) => ed.room_tile_choice == Some(i),
        PaletteAction::Eraser => ed.tool == EntTool::Eraser,
    }
}

/// Aplica la pieza elegida en la paleta como herramienta activa.
pub fn apply_palette_action(ed: &mut EditorState, action: PaletteAction) {
    match action {
        PaletteAction::Brush(brush) => {
            ed.brush = brush;
            ed.palette_category = PaletteCategory::for_brush(brush);
            ed.status = format!("Brocha: {}", brush.label());
        }
        PaletteAction::Hero(i) => {
            if let Some(arch) = HERO_ARCHETYPES.get(i) {
                ed.tool = EntTool::Hero(i);
                ed.palette_category = PaletteCategory::Heroes;
                ed.status = format!("Héroe: {}", arch.display);
            }
        }
        PaletteAction::Monster(i) => {
            if let Some((name, _)) = MONSTER_RACES.get(i) {
                ed.tool = EntTool::Monster(i);
                ed.palette_category = PaletteCategory::Monsters;
                ed.status = format!("Monstruo: {name}");
            }
        }
        PaletteAction::Furniture(i) => {
            if let Some((name, _)) = FURNITURE_KINDS.get(i) {
                ed.tool = EntTool::Furniture(i);
                ed.palette_category = PaletteCategory::Furniture;
                ed.status = format!("Mueble: {name}");
            }
        }
        PaletteAction::Overlay(i) => {
            if let Some((name, _, _)) = OVERLAY_KINDS.get(i) {
                ed.tool = EntTool::Overlay(i);
                ed.palette_category = PaletteCategory::Overlays;
                ed.status = format!("Capa: {name}");
            }
        }
        PaletteAction::RoomTile(i) => {
            if let Some((name, _)) = crate::map::room_tile::ROOM_TILE_IMAGES.get(i) {
                ed.room_tile_choice = Some(i);
                ed.palette_category = PaletteCategory::RoomTiles;
                ed.status = format!("Ficha {name}: pulsa G sobre una sala.");
            }
        }
        PaletteAction::Eraser => {
            ed.tool = EntTool::Eraser;
            ed.palette_category = PaletteCategory::Eraser;
            ed.status = "Borrador: clic en una casilla para quitar entidades.".to_string();
        }
    }
}

/// Texto e imagen de la pieza activa que se muestra en el panel de detalle.
pub struct PieceInfo {
    pub label: String,
    pub description: String,
    pub image: Option<&'static str>,
    pub hint: Option<String>,
}

pub fn selected_piece(ed: &EditorState, category: PaletteCategory) -> PieceInfo {
    use crate::gfx::assets::{furniture_icon, token_icon};
    if category == PaletteCategory::RoomTiles {
        if let Some((name, path)) = ed
            .room_tile_choice
            .and_then(|i| crate::map::room_tile::ROOM_TILE_IMAGES.get(i))
        {
            return PieceInfo {
                label: name.replace('_', " "),
                description: "Ficha de habitación. Pulsa G sobre una casilla de la sala para aplicarla; Ctrl+G la quita.".to_string(),
                image: Some(path),
                hint: Some("Tecla G".to_string()),
            };
        }
        return PieceInfo {
            label: "Fichas de habitación".to_string(),
            description:
                "Elige una ficha de la cuadrícula y pulsa G sobre una sala para aplicarla."
                    .to_string(),
            image: crate::map::room_tile::ROOM_TILE_IMAGES
                .first()
                .map(|(_, path)| *path),
            hint: Some(format!(
                "{} fichas disponibles",
                crate::map::room_tile::ROOM_TILE_IMAGES.len()
            )),
        };
    }
    if ed.step == EditorStep::Paint {
        return PieceInfo {
            label: ed.brush.label().to_string(),
            description: ed.brush.description().to_string(),
            image: Some(ed.brush.icon()),
            hint: Some(format!("Tecla {}", ed.brush.shortcut())),
        };
    }
    match ed.tool {
        EntTool::Hero(i) => {
            if let Some(arch) = HERO_ARCHETYPES.get(i) {
                PieceInfo {
                    label: arch.display.to_string(),
                    description: arch.special.to_string(),
                    image: hero_palette_image(arch.class),
                    hint: Some(format!(
                        "{} · Cuerpo {} · Mente {} · Defensa {}",
                        arch.class, arch.body, arch.mind, arch.defense
                    )),
                }
            } else {
                PieceInfo {
                    label: "Héroe".to_string(),
                    description: "Elige un héroe en la paleta.".to_string(),
                    image: None,
                    hint: None,
                }
            }
        }
        EntTool::Monster(i) => {
            if let Some((name, race)) = MONSTER_RACES.get(i) {
                PieceInfo {
                    label: (*name).to_string(),
                    description: format!(
                        "Enemigo ({race}). Haz clic en una casilla para colocarlo; Tab cambia de raza."
                    ),
                    image: monster_palette_image(race),
                    hint: Some("Tecla M".to_string()),
                }
            } else {
                PieceInfo {
                    label: "Monstruo".to_string(),
                    description: "Elige un monstruo en la paleta.".to_string(),
                    image: None,
                    hint: None,
                }
            }
        }
        EntTool::Furniture(i) => {
            if let Some((name, _)) = FURNITURE_KINDS.get(i) {
                let (fw, fh) = crate::map::furniture_size(name).unwrap_or((1, 1));
                PieceInfo {
                    label: (*name).to_string(),
                    description: "Mueble sólido: ocupa su huella y bloquea el paso.".to_string(),
                    image: furniture_icon(name),
                    hint: Some(format!("Huella {fw}x{fh} · Tecla F")),
                }
            } else {
                PieceInfo {
                    label: "Mueble".to_string(),
                    description: "Elige un mueble en la paleta.".to_string(),
                    image: None,
                    hint: None,
                }
            }
        }
        EntTool::Overlay(i) => {
            if let Some((name, _, vision)) = OVERLAY_KINDS.get(i) {
                PieceInfo {
                    label: (*name).to_string(),
                    description: if *vision {
                        "Superposición sobre el suelo: bloquea la visión pero no el paso."
                            .to_string()
                    } else {
                        "Superposición sobre el suelo: no bloquea el paso.".to_string()
                    },
                    image: furniture_icon(name),
                    hint: Some(format!(
                        "Bloquea visión: {} · Tecla O",
                        if *vision { "sí" } else { "no" }
                    )),
                }
            } else {
                PieceInfo {
                    label: "Capa".to_string(),
                    description: "Elige una capa en la paleta.".to_string(),
                    image: None,
                    hint: None,
                }
            }
        }
        EntTool::Eraser => PieceInfo {
            label: "Borrar".to_string(),
            description: "Borra héroes, monstruos, muebles y capas de la casilla. Clic derecho también borra.".to_string(),
            image: token_icon('X'),
            hint: Some("Tecla X".to_string()),
        },
    }
}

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
    /// Categoría visible en la paleta lateral.
    pub palette_category: PaletteCategory,
    /// Primera fila visible de la cuadrícula de la paleta.
    pub palette_scroll: usize,
    /// Ficha de habitación elegida en la paleta (si hay alguna).
    pub room_tile_choice: Option<usize>,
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
            palette_category: PaletteCategory::Terrain,
            palette_scroll: 0,
            room_tile_choice: None,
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
        self.room_tile_choice = None;
        self.effect_index = 0;
        self.effect_edit = None;
        self.palette_scroll = 0;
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

const PANEL_W: f32 = 380.0;
const PANEL_MARGIN: f32 = 10.0;
const INFO_H: f32 = 118.0;
const CARD_GAP: f32 = 8.0;
const CARD_H: f32 = 88.0;

fn point_in_rect(r: Rect, p: Vec2) -> bool {
    p.x >= r.x && p.x <= r.x + r.w && p.y >= r.y && p.y <= r.y + r.h
}

fn panel_rect() -> Rect {
    Rect::new(
        screen_width() - PANEL_W - PANEL_MARGIN,
        PANEL_MARGIN,
        PANEL_W,
        screen_height() - PANEL_MARGIN * 2.0,
    )
}

struct PanelLayout {
    panel: Rect,
    header: Rect,
    body: Rect,
    rail: Rect,
    grid: Rect,
    scrollbar: Rect,
    info: Option<Rect>,
    footer: Rect,
}

fn panel_layout(step: EditorStep) -> PanelLayout {
    let panel = panel_rect();
    let pad = 12.0;
    let header = Rect::new(panel.x + pad, panel.y + 10.0, panel.w - pad * 2.0, 58.0);
    let footer = Rect::new(
        panel.x + pad,
        panel.y + panel.h - 10.0 - 40.0,
        panel.w - pad * 2.0,
        40.0,
    );
    let has_palette = !PaletteCategory::for_step(step).is_empty();
    let info = has_palette.then(|| {
        Rect::new(
            panel.x + pad,
            footer.y - 8.0 - INFO_H,
            panel.w - pad * 2.0,
            INFO_H,
        )
    });
    let body_top = header.y + header.h + 8.0;
    let body_bottom = info.map(|r| r.y - 8.0).unwrap_or(footer.y - 8.0);
    let body = Rect::new(
        panel.x + pad,
        body_top,
        panel.w - pad * 2.0,
        (body_bottom - body_top).max(120.0),
    );
    let rail_w = 116.0;
    let rail = Rect::new(body.x, body.y, rail_w, body.h);
    let grid_x = rail.x + rail.w + 8.0;
    let grid_w = (body.x + body.w - grid_x).max(80.0);
    let grid = Rect::new(grid_x, body.y, grid_w, body.h);
    let scrollbar = Rect::new(grid.x + grid.w - 7.0, grid.y, 7.0, grid.h);
    PanelLayout {
        panel,
        header,
        body,
        rail,
        grid,
        scrollbar,
        info,
        footer,
    }
}

fn step_label(step: EditorStep) -> &'static str {
    match step {
        EditorStep::Size => "1 Tamaño",
        EditorStep::Paint => "2 Pintar",
        EditorStep::Entities => "3 Ent.",
        EditorStep::Effects => "4 Efectos",
        EditorStep::Save => "5 Guardar",
    }
}

fn step_tab_rects(header: Rect) -> [(EditorStep, Rect); 5] {
    let steps = [
        EditorStep::Size,
        EditorStep::Paint,
        EditorStep::Entities,
        EditorStep::Effects,
        EditorStep::Save,
    ];
    let gap = 4.0;
    let w = (header.w - gap * 4.0) / 5.0;
    let y = header.y + 28.0;
    let h = 26.0;
    let mut out = [(EditorStep::Size, Rect::new(0.0, 0.0, 0.0, 0.0)); 5];
    for (i, step) in steps.into_iter().enumerate() {
        out[i] = (step, Rect::new(header.x + i as f32 * (w + gap), y, w, h));
    }
    out
}

fn current_palette_category(ed: &EditorState) -> PaletteCategory {
    let cats = PaletteCategory::for_step(ed.step);
    if cats.contains(&ed.palette_category) {
        ed.palette_category
    } else {
        cats.first().copied().unwrap_or(PaletteCategory::Terrain)
    }
}

fn palette_cat_rect(rail: Rect, index: usize, count: usize) -> Rect {
    let gap = 5.0;
    let h =
        ((rail.h - gap * count.saturating_sub(1) as f32) / count.max(1) as f32).clamp(22.0, 36.0);
    Rect::new(rail.x, rail.y + index as f32 * (h + gap), rail.w, h)
}

fn palette_grid_metrics(layout: &PanelLayout) -> (f32, f32, usize) {
    let content_w = (layout.grid.w - 10.0).max(40.0);
    let card_w = ((content_w - CARD_GAP) / 2.0).floor().max(40.0);
    let rows_visible = (((layout.grid.h + CARD_GAP) / (CARD_H + CARD_GAP)).floor() as usize).max(1);
    (card_w, CARD_H, rows_visible)
}

fn palette_card_rect(grid: Rect, card_w: f32, card_h: f32, row: usize, col: usize) -> Rect {
    Rect::new(
        grid.x + col as f32 * (card_w + CARD_GAP),
        grid.y + row as f32 * (card_h + CARD_GAP),
        card_w,
        card_h,
    )
}

fn footer_help(step: EditorStep) -> &'static str {
    match step {
        EditorStep::Size => {
            "Flechas: tamaño · C tablero · F First Light · B [BASE] · Enter pintar · Esc menú"
        }
        EditorStep::Paint => {
            "Clic/arrastrar: pintar · Ctrl+Z/Y · N tienda · G ficha · Enter entidades · Esc atrás"
        }
        EditorStep::Entities => {
            "Clic: colocar · Clic der.: borrar · Tab: cambiar · Enter efectos · Esc pintar"
        }
        EditorStep::Effects => {
            "A añadir · Supr borrar · 1-6 editar · ↑↓ elegir · Enter guardar · Esc atrás"
        }
        EditorStep::Save => "Enter/F5 guardar y probar · Esc menú",
    }
}

/// Dibuja el editor: rejilla + paleta lateral con miniaturas reales.
pub fn draw_editor(ed: &EditorState, assets: &Assets) {
    draw_grid(ed, assets);
    draw_panel(ed, assets);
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

fn tile_editor_icon(tile: Tile) -> Option<&'static str> {
    use crate::gfx::assets::{TileIcon, tile_icon};
    match tile {
        Tile::Door { open: true } => Some(tile_icon(TileIcon::DoorOpen)),
        Tile::Door { open: false } => Some(tile_icon(TileIcon::DoorClosed)),
        Tile::SecretDoor { .. } => Some(tile_icon(TileIcon::SecretClosed)),
        Tile::Stairs => Some(tile_icon(TileIcon::Stairs)),
        Tile::Pit { .. } => Some(tile_icon(TileIcon::Pit)),
        Tile::Trap { kind, .. } => Some(tile_icon(TileIcon::Trap(kind))),
        Tile::Blocked => Some(tile_icon(TileIcon::Blocked)),
        Tile::Wall | Tile::Floor => None,
    }
}

fn draw_grid(ed: &EditorState, assets: &Assets) {
    use crate::gfx::assets::draw_icon;
    use macroquad::prelude::*;
    let (ox, oy, tile) = tile_px(ed, PANEL_W);
    for y in 0..ed.height as i32 {
        for x in 0..ed.width as i32 {
            let px = ox + x as f32 * tile;
            let py = oy + y as f32 * tile;
            let has_entity = ed.heroes.iter().any(|e| e.x == x && e.y == y)
                || ed.monsters.iter().any(|e| e.x == x && e.y == y)
                || ed.furniture.iter().any(|e| e.x == x && e.y == y);
            let kind = ed.tile_at(x, y);
            draw_rectangle(px, py, tile, tile, cell_color(kind, has_entity));
            if tile >= 14.0
                && let Some(path) = tile_editor_icon(kind)
            {
                draw_icon(assets, path, px + 1.0, py + 1.0, tile - 2.0);
            }
            draw_rectangle_lines(px, py, tile, tile, 1.0, BLACK);
        }
    }
    for &(ex, ey) in &ed.entries {
        let (px, py) = (ox + ex as f32 * tile, oy + ey as f32 * tile);
        draw_rectangle_lines(px + 2.0, py + 2.0, tile - 4.0, tile - 4.0, 1.5, GOLD);
    }
    for hero in &ed.heroes {
        let (px, py) = (ox + hero.x as f32 * tile, oy + hero.y as f32 * tile);
        let drawn = hero_palette_image(&hero.class).is_some_and(|path| {
            draw_icon(
                assets,
                path,
                px + tile * 0.06,
                py + tile * 0.06,
                tile * 0.88,
            )
        });
        if !drawn {
            draw_circle(px + tile / 2.0, py + tile / 2.0, tile * 0.35, BLUE);
            draw_text("H", px + tile * 0.32, py + tile * 0.68, tile * 0.4, WHITE);
        }
    }
    for monster in &ed.monsters {
        let (px, py) = (ox + monster.x as f32 * tile, oy + monster.y as f32 * tile);
        let drawn = monster_palette_image(&monster.race).is_some_and(|path| {
            draw_icon(
                assets,
                path,
                px + tile * 0.06,
                py + tile * 0.06,
                tile * 0.88,
            )
        });
        if !drawn {
            draw_circle(px + tile / 2.0, py + tile / 2.0, tile * 0.35, RED);
            draw_text("M", px + tile * 0.32, py + tile * 0.68, tile * 0.4, WHITE);
        }
    }
    for furniture in &ed.furniture {
        let (px, py) = (
            ox + furniture.x as f32 * tile,
            oy + furniture.y as f32 * tile,
        );
        let drawn = crate::gfx::assets::furniture_icon(&furniture.name).is_some_and(|path| {
            draw_icon(
                assets,
                path,
                px + tile * 0.08,
                py + tile * 0.08,
                tile * 0.84,
            )
        });
        if !drawn {
            draw_rectangle(
                px + tile * 0.15,
                py + tile * 0.15,
                tile * 0.7,
                tile * 0.7,
                YELLOW,
            );
        }
    }
    // Hover (solo sobre la rejilla, nunca sobre el panel lateral).
    let (mx, my) = mouse_position();
    let mp = vec2(mx, my);
    if !point_in_rect(panel_rect(), mp)
        && let Some((cx, cy)) = pixel_to_cell_editor(ed, mx, my, PANEL_W)
    {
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

fn draw_panel(ed: &EditorState, assets: &Assets) {
    use macroquad::prelude::*;
    let layout = panel_layout(ed.step);
    let mp = vec2(mouse_position().0, mouse_position().1);
    draw_rectangle(
        layout.panel.x,
        layout.panel.y,
        layout.panel.w,
        layout.panel.h,
        crate::gfx::menu::PANEL,
    );
    draw_rectangle_lines(
        layout.panel.x,
        layout.panel.y,
        layout.panel.w,
        layout.panel.h,
        1.0,
        crate::gfx::menu::EDGE,
    );
    crate::gfx::menu::text(
        "CREAR MISIÓN",
        layout.header.x,
        layout.header.y + 20.0,
        20.0,
        crate::gfx::menu::GOLD,
    );
    for (step, rect) in step_tab_rects(layout.header) {
        let selected = ed.step == step;
        let hovered = point_in_rect(rect, mp);
        let fill = if selected {
            Color::new(0.23, 0.19, 0.14, 1.0)
        } else if hovered {
            crate::gfx::menu::PANEL_HOVER
        } else {
            Color::new(0.09, 0.08, 0.13, 1.0)
        };
        draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);
        draw_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if selected { 1.5 } else { 1.0 },
            if selected {
                crate::gfx::menu::GOLD
            } else {
                crate::gfx::menu::EDGE
            },
        );
        let label = crate::gfx::menu::ellipsis(step_label(step), rect.w - 4.0, 11);
        crate::gfx::menu::text_centered(
            &label,
            rect.x + rect.w / 2.0,
            rect.y + 17.0,
            11.0,
            if selected {
                crate::gfx::menu::GOLD
            } else if hovered {
                WHITE
            } else {
                crate::gfx::menu::MUTED
            },
        );
    }
    match ed.step {
        EditorStep::Size => draw_size_body(ed, layout.body),
        EditorStep::Paint | EditorStep::Entities => {
            draw_palette_body(ed, assets, &layout);
        }
        EditorStep::Effects => draw_effects_body(ed, layout.body),
        EditorStep::Save => draw_save_body(ed, layout.body),
    }
    if let Some(info) = layout.info {
        draw_piece_info(ed, assets, info, current_palette_category(ed));
    }
    let status = crate::gfx::menu::ellipsis(&ed.status, layout.footer.w, 12);
    crate::gfx::menu::text(
        &status,
        layout.footer.x,
        layout.footer.y + 13.0,
        12.0,
        crate::gfx::menu::GOLD,
    );
    let help = crate::gfx::menu::ellipsis(footer_help(ed.step), layout.footer.w, 11);
    crate::gfx::menu::text(
        &help,
        layout.footer.x,
        layout.footer.y + 31.0,
        11.0,
        crate::gfx::menu::MUTED,
    );
}

fn draw_palette_body(ed: &EditorState, assets: &Assets, layout: &PanelLayout) {
    use macroquad::prelude::*;
    let cats = PaletteCategory::for_step(ed.step);
    if cats.is_empty() {
        return;
    }
    let category = current_palette_category(ed);
    let mp = vec2(mouse_position().0, mouse_position().1);
    for (i, cat) in cats.iter().enumerate() {
        let rect = palette_cat_rect(layout.rail, i, cats.len());
        let selected = *cat == category;
        let hovered = point_in_rect(rect, mp);
        let fill = if selected {
            Color::new(0.23, 0.19, 0.14, 1.0)
        } else if hovered {
            crate::gfx::menu::PANEL_HOVER
        } else {
            Color::new(0.10, 0.09, 0.14, 1.0)
        };
        draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);
        draw_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if selected { 1.5 } else { 1.0 },
            if selected {
                crate::gfx::menu::GOLD
            } else {
                crate::gfx::menu::EDGE
            },
        );
        let icon_size = (rect.h - 8.0).clamp(16.0, 22.0);
        let drawn = cat.icon().is_some_and(|path| {
            crate::gfx::assets::draw_fit(
                assets,
                path,
                rect.x + 4.0,
                rect.y + (rect.h - icon_size) / 2.0,
                icon_size,
                icon_size,
            )
        });
        if !drawn {
            draw_rectangle(
                rect.x + 6.0,
                rect.y + (rect.h - icon_size) / 2.0,
                icon_size,
                icon_size,
                crate::gfx::menu::EDGE,
            );
        }
        let max_label_w = rect.w - 30.0 - if cat.shortcut().is_some() { 14.0 } else { 4.0 };
        let label = crate::gfx::menu::ellipsis(cat.label(), max_label_w, 11);
        crate::gfx::menu::text(
            &label,
            rect.x + 28.0,
            rect.y + rect.h * 0.64,
            11.0,
            if selected {
                crate::gfx::menu::GOLD
            } else {
                WHITE
            },
        );
        if let Some(shortcut) = cat.shortcut() {
            crate::gfx::menu::text(
                shortcut,
                rect.x + rect.w - 15.0,
                rect.y + rect.h * 0.64,
                10.0,
                crate::gfx::menu::MUTED,
            );
        }
    }

    let entries = palette_entries(category);
    let (card_w, card_h, rows_visible) = palette_grid_metrics(layout);
    let total_rows = entries.len().div_ceil(2);
    let max_scroll = total_rows.saturating_sub(rows_visible);
    let scroll = ed.palette_scroll.min(max_scroll);
    for row in 0..rows_visible {
        for col in 0..2 {
            let idx = (scroll + row) * 2 + col;
            let Some(entry) = entries.get(idx) else {
                break;
            };
            let rect = palette_card_rect(layout.grid, card_w, card_h, row, col);
            let selected = is_palette_action_active(ed, entry.action);
            let hovered = point_in_rect(rect, mp);
            let fill = if selected {
                Color::new(0.23, 0.19, 0.14, 1.0)
            } else if hovered {
                crate::gfx::menu::PANEL_HOVER
            } else {
                Color::new(0.11, 0.10, 0.15, 1.0)
            };
            draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);
            draw_rectangle_lines(
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                if selected { 2.0 } else { 1.0 },
                if selected {
                    crate::gfx::menu::GOLD
                } else if hovered {
                    Color::new(0.55, 0.50, 0.45, 1.0)
                } else {
                    crate::gfx::menu::EDGE
                },
            );
            let thumb = Rect::new(rect.x + 5.0, rect.y + 5.0, rect.w - 10.0, rect.h - 27.0);
            draw_rectangle(
                thumb.x,
                thumb.y,
                thumb.w,
                thumb.h,
                Color::new(0.06, 0.05, 0.09, 0.75),
            );
            let drawn = entry.image.is_some_and(|path| {
                crate::gfx::assets::draw_fit(
                    assets,
                    path,
                    thumb.x + 3.0,
                    thumb.y + 2.0,
                    thumb.w - 6.0,
                    thumb.h - 4.0,
                )
            });
            if !drawn {
                let ch = entry.label.chars().next().unwrap_or('?').to_string();
                crate::gfx::menu::text_centered(
                    &ch,
                    thumb.x + thumb.w / 2.0,
                    thumb.y + thumb.h * 0.68,
                    20.0,
                    crate::gfx::menu::MUTED,
                );
            }
            let label = crate::gfx::menu::ellipsis(entry.label, rect.w - 8.0, 12);
            crate::gfx::menu::text_centered(
                &label,
                rect.x + rect.w / 2.0,
                rect.y + rect.h - 7.0,
                12.0,
                if selected {
                    crate::gfx::menu::GOLD
                } else {
                    WHITE
                },
            );
            if let Some(shortcut) = entry.shortcut {
                let badge = Rect::new(rect.x + 4.0, rect.y + 4.0, 20.0, 16.0);
                draw_rectangle(
                    badge.x,
                    badge.y,
                    badge.w,
                    badge.h,
                    Color::new(0.0, 0.0, 0.0, 0.70),
                );
                crate::gfx::menu::text_centered(
                    shortcut,
                    badge.x + badge.w / 2.0,
                    badge.y + 12.0,
                    10.0,
                    crate::gfx::menu::GOLD,
                );
            }
        }
    }
    draw_palette_scrollbar(scroll, total_rows, rows_visible, layout.scrollbar);
}

fn draw_palette_scrollbar(scroll: usize, total: usize, visible: usize, track: Rect) {
    use macroquad::prelude::*;
    if total <= visible || visible == 0 {
        return;
    }
    draw_rectangle(
        track.x,
        track.y,
        track.w,
        track.h,
        Color::new(0.06, 0.05, 0.09, 0.85),
    );
    draw_rectangle_lines(
        track.x,
        track.y,
        track.w,
        track.h,
        1.0,
        crate::gfx::menu::EDGE,
    );
    let max_scroll = total - visible;
    let thumb_h = (track.h * visible as f32 / total as f32)
        .max(24.0)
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
        crate::gfx::menu::GOLD,
    );
}

fn draw_piece_info(ed: &EditorState, assets: &Assets, info_rect: Rect, category: PaletteCategory) {
    use macroquad::prelude::*;
    let info = selected_piece(ed, category);
    draw_rectangle(
        info_rect.x,
        info_rect.y,
        info_rect.w,
        info_rect.h,
        Color::new(0.09, 0.08, 0.13, 0.96),
    );
    draw_rectangle_lines(
        info_rect.x,
        info_rect.y,
        info_rect.w,
        info_rect.h,
        1.0,
        crate::gfx::menu::EDGE,
    );
    let img_size = 64.0;
    let img_rect = Rect::new(info_rect.x + 8.0, info_rect.y + 8.0, img_size, img_size);
    draw_rectangle(
        img_rect.x,
        img_rect.y,
        img_rect.w,
        img_rect.h,
        Color::new(0.05, 0.04, 0.08, 0.85),
    );
    let drawn = info.image.is_some_and(|path| {
        crate::gfx::assets::draw_fit(
            assets,
            path,
            img_rect.x + 3.0,
            img_rect.y + 3.0,
            img_rect.w - 6.0,
            img_rect.h - 6.0,
        )
    });
    if !drawn {
        let ch = info.label.chars().next().unwrap_or('?').to_string();
        crate::gfx::menu::text_centered(
            &ch,
            img_rect.x + img_rect.w / 2.0,
            img_rect.y + img_rect.h * 0.66,
            24.0,
            crate::gfx::menu::MUTED,
        );
    }
    let tx = info_rect.x + 8.0 + img_size + 10.0;
    let tw = (info_rect.x + info_rect.w - 8.0 - tx).max(80.0);
    let label = crate::gfx::menu::ellipsis(&info.label, tw, 15);
    crate::gfx::menu::text(&label, tx, info_rect.y + 22.0, 15.0, crate::gfx::menu::GOLD);
    if let Some(hint) = &info.hint {
        let hint = crate::gfx::menu::ellipsis(hint, tw, 10);
        crate::gfx::menu::text(&hint, tx, info_rect.y + 38.0, 10.0, crate::gfx::menu::MUTED);
    }
    let mut y = info_rect.y + 56.0;
    for line in crate::gfx::menu::wrap_all(&info.description, tw, 12) {
        if y > info_rect.y + info_rect.h - 7.0 {
            break;
        }
        crate::gfx::menu::text(&line, tx, y, 12.0, WHITE);
        y += 15.0;
    }
}

fn draw_size_body(ed: &EditorState, body: Rect) {
    crate::gfx::menu::text(
        "TAMAÑO Y PLANTILLA",
        body.x,
        body.y + 18.0,
        16.0,
        crate::gfx::menu::GOLD,
    );
    crate::gfx::menu::text(
        &format!("{} × {} casillas", ed.width, ed.height),
        body.x,
        body.y + 52.0,
        26.0,
        WHITE,
    );
    let mut y = body.y + 78.0;
    for text_line in [
        "Flechas izquierda/derecha: ancho (8-28). Arriba/abajo: alto (8-21).",
        "C: cargar tablero común · F: cargar plantilla First Light.",
        "B: guardar con [BASE] + máscara o con [TILES] completo.",
        "Enter: pasar a pintar. Esc: volver al menú principal.",
    ] {
        for line in crate::gfx::menu::wrap_all(text_line, body.w, 13) {
            crate::gfx::menu::text(&line, body.x, y, 13.0, WHITE);
            y += 18.0;
        }
        y += 6.0;
    }
    let base = match (&ed.base_path, ed.use_base) {
        (Some(path), true) => format!("Plantilla activa: {path} ([BASE] activado)."),
        (Some(path), false) => {
            format!("Plantilla cargada: {path} (se guardará [TILES] completo).")
        }
        _ => "Sin plantilla: mapa nuevo desde cero.".to_string(),
    };
    for line in crate::gfx::menu::wrap_all(&base, body.w, 12) {
        crate::gfx::menu::text(&line, body.x, y, 12.0, crate::gfx::menu::MUTED);
        y += 16.0;
    }
}

fn effect_trigger_label(trigger: EffectTrigger) -> &'static str {
    match trigger {
        EffectTrigger::Start => "inicio",
        EffectTrigger::EnterRoom => "entrar_sala",
        EffectTrigger::SearchTreasure => "buscar_tesoro",
        EffectTrigger::Kill => "matar",
        EffectTrigger::SearchTraps => "buscar_trampas",
        EffectTrigger::EndTurn => "fin_turno",
        EffectTrigger::ZargonTurn => "turno_zargon",
    }
}

fn draw_effects_body(ed: &EditorState, body: Rect) {
    use macroquad::prelude::*;
    crate::gfx::menu::text(
        "EFECTOS DE MISIÓN",
        body.x,
        body.y + 18.0,
        16.0,
        crate::gfx::menu::GOLD,
    );
    let mut y = body.y + 40.0;
    for line in crate::gfx::menu::wrap_all(
        "A: añadir · Supr/X: borrar · ↑↓: elegir · 1: trigger · 2: sala · 3: id · 4: mensaje · 5: objetivo · 6: repetir · Enter: guardar.",
        body.w,
        12,
    ) {
        crate::gfx::menu::text(&line, body.x, y, 12.0, crate::gfx::menu::MUTED);
        y += 16.0;
    }
    y += 8.0;
    if ed.effects.is_empty() {
        crate::gfx::menu::text("(sin efectos)", body.x, y, 13.0, crate::gfx::menu::MUTED);
        return;
    }
    let row_h = 26.0;
    for (i, effect) in ed.effects.iter().enumerate() {
        if y + row_h > body.y + body.h {
            break;
        }
        let selected = i == ed.effect_index;
        let rect = Rect::new(body.x, y - 18.0, body.w, row_h - 4.0);
        if selected {
            draw_rectangle(
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                Color::new(0.23, 0.19, 0.14, 1.0),
            );
            draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1.0, crate::gfx::menu::GOLD);
        }
        let room = effect
            .room
            .map(|r| format!(" · sala {r}"))
            .unwrap_or_default();
        let label = format!(
            "{} {}{} [{}]",
            if selected { ">" } else { " " },
            effect.id,
            room,
            effect_trigger_label(effect.trigger)
        );
        let shown = crate::gfx::menu::ellipsis(&label, rect.w - 8.0, 13);
        crate::gfx::menu::text(
            &shown,
            rect.x + 6.0,
            y,
            13.0,
            if selected {
                crate::gfx::menu::GOLD
            } else {
                WHITE
            },
        );
        y += row_h;
    }
}

fn draw_save_body(ed: &EditorState, body: Rect) {
    use macroquad::prelude::*;
    crate::gfx::menu::text(
        "GUARDAR MISIÓN",
        body.x,
        body.y + 18.0,
        16.0,
        crate::gfx::menu::GOLD,
    );
    crate::gfx::menu::text(
        "Nombre del archivo:",
        body.x,
        body.y + 46.0,
        12.0,
        crate::gfx::menu::MUTED,
    );
    let field = Rect::new(body.x, body.y + 54.0, body.w, 38.0);
    draw_rectangle(
        field.x,
        field.y,
        field.w,
        field.h,
        Color::new(0.06, 0.05, 0.09, 1.0),
    );
    draw_rectangle_lines(
        field.x,
        field.y,
        field.w,
        field.h,
        2.0,
        crate::gfx::menu::GOLD,
    );
    crate::gfx::menu::text(
        &format!("maps/{}_.txt", ed.name),
        field.x + 10.0,
        field.y + 26.0,
        16.0,
        WHITE,
    );
    let mut y = field.y + field.h + 20.0;
    for line in crate::gfx::menu::wrap_all(
        "Escribe el nombre (letras, números, _ o -). Enter o F5 guarda y prueba la misión. Esc vuelve al menú.",
        body.w,
        13,
    ) {
        crate::gfx::menu::text(&line, body.x, y, 13.0, crate::gfx::menu::MUTED);
        y += 18.0;
    }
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

fn set_editor_step(ed: &mut EditorState, step: EditorStep) {
    if ed.step == step {
        return;
    }
    ed.step = step;
    ed.effect_edit = None;
    ed.palette_scroll = 0;
    match step {
        EditorStep::Paint => {
            ed.palette_category = PaletteCategory::for_brush(ed.brush);
        }
        EditorStep::Entities => {
            ed.palette_category = PaletteCategory::for_tool(ed.tool);
        }
        _ => {}
    }
}

fn ensure_palette_selection_visible(ed: &mut EditorState) {
    let layout = panel_layout(ed.step);
    if PaletteCategory::for_step(ed.step).is_empty() {
        return;
    }
    let category = current_palette_category(ed);
    let entries = palette_entries(category);
    let Some(index) = entries
        .iter()
        .position(|entry| is_palette_action_active(ed, entry.action))
    else {
        return;
    };
    let (_, _, rows_visible) = palette_grid_metrics(&layout);
    let row = index / 2;
    let total_rows = entries.len().div_ceil(2);
    let max_scroll = total_rows.saturating_sub(rows_visible);
    if row < ed.palette_scroll {
        ed.palette_scroll = row;
    } else if row >= ed.palette_scroll + rows_visible {
        ed.palette_scroll = row + 1 - rows_visible;
    }
    ed.palette_scroll = ed.palette_scroll.min(max_scroll);
}

fn sync_palette_to_brush(ed: &mut EditorState) {
    ed.palette_category = PaletteCategory::for_brush(ed.brush);
    ensure_palette_selection_visible(ed);
}

fn sync_palette_to_tool(ed: &mut EditorState) {
    ed.palette_category = PaletteCategory::for_tool(ed.tool);
    ensure_palette_selection_visible(ed);
}

/// Gestiona clics/rueda sobre la pestaña de pasos y la paleta lateral.
fn handle_panel_input(ed: &mut EditorState, mp: Vec2, left_click: bool, wheel: f32) {
    let layout = panel_layout(ed.step);
    if left_click {
        for (step, rect) in step_tab_rects(layout.header) {
            if point_in_rect(rect, mp) {
                set_editor_step(ed, step);
                return;
            }
        }
    }
    let cats = PaletteCategory::for_step(ed.step);
    if cats.is_empty() {
        return;
    }
    if left_click {
        for (i, cat) in cats.iter().enumerate() {
            let rect = palette_cat_rect(layout.rail, i, cats.len());
            if point_in_rect(rect, mp) {
                if ed.palette_category != *cat {
                    ed.palette_category = *cat;
                    ed.palette_scroll = 0;
                }
                return;
            }
        }
    }
    let category = current_palette_category(ed);
    if ed.palette_category != category {
        ed.palette_category = category;
        ed.palette_scroll = 0;
    }
    let entries = palette_entries(category);
    let (card_w, card_h, rows_visible) = palette_grid_metrics(&layout);
    let total_rows = entries.len().div_ceil(2);
    let max_scroll = total_rows.saturating_sub(rows_visible);
    if point_in_rect(layout.grid, mp) && wheel.abs() > 0.01 {
        if wheel > 0.0 {
            ed.palette_scroll = ed.palette_scroll.saturating_sub(1);
        } else {
            ed.palette_scroll = (ed.palette_scroll + 1).min(max_scroll);
        }
    }
    ed.palette_scroll = ed.palette_scroll.min(max_scroll);
    if left_click && point_in_rect(layout.scrollbar, mp) && total_rows > rows_visible {
        let t = ((mp.y - layout.scrollbar.y) / layout.scrollbar.h.max(1.0)).clamp(0.0, 1.0);
        ed.palette_scroll = (t * max_scroll as f32).round() as usize;
        return;
    }
    if left_click && point_in_rect(layout.grid, mp) {
        for row in 0..rows_visible {
            for col in 0..2 {
                let idx = (ed.palette_scroll + row) * 2 + col;
                let Some(entry) = entries.get(idx) else {
                    continue;
                };
                let rect = palette_card_rect(layout.grid, card_w, card_h, row, col);
                if point_in_rect(rect, mp) {
                    apply_palette_action(ed, entry.action);
                    return;
                }
            }
        }
    }
}

/// Teclas y ratón del editor. Devuelve el resultado del frame.
pub fn handle_editor(ed: &mut EditorState) -> EditorOutcome {
    use macroquad::prelude::*;
    // Hover para pintar/colocar; el panel lateral nunca pinta en el mapa.
    let (mx, my) = mouse_position();
    let mp = vec2(mx, my);
    let over_panel = point_in_rect(panel_rect(), mp);
    let cell = if over_panel {
        None
    } else {
        pixel_to_cell_editor(ed, mx, my, PANEL_W)
    };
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
    handle_panel_input(
        ed,
        mp,
        is_mouse_button_pressed(MouseButton::Left),
        mouse_wheel().1,
    );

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
                set_editor_step(ed, EditorStep::Paint);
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
                        let images = crate::map::room_tile::ROOM_TILE_IMAGES;
                        let chosen = ed
                            .room_tile_choice
                            .and_then(|i| images.get(i))
                            .map(|(name, _)| *name);
                        if let Some(pos) = ed.room_tiles.iter().position(|t| t.room == room) {
                            ed.push_history();
                            let current = ed.room_tiles[pos].image.clone();
                            let next = if let Some(chosen) = chosen {
                                chosen
                            } else {
                                images
                                    .iter()
                                    .position(|(n, _)| *n == current)
                                    .map(|p| images[(p + 1) % images.len()].0)
                                    .unwrap_or(images[0].0)
                            };
                            ed.room_tiles[pos].image = next.to_string();
                            ed.status = format!("Sala {room}: ficha {next}");
                        } else if let Some(chosen) =
                            chosen.or_else(|| images.first().map(|(name, _)| *name))
                        {
                            ed.push_history();
                            ed.room_tiles.push(crate::map::RoomTile {
                                room,
                                image: chosen.to_string(),
                                kind: crate::map::RoomTileKind::Normal,
                                x: 0,
                                y: 0,
                                w: 0,
                                h: 0,
                                rotation: 0,
                                doors: Vec::new(),
                            });
                            ed.status = format!("Sala {room}: ficha {chosen}");
                        }
                    }
                }
            }
            for (brush, _, code) in Brush::ALL {
                if is_key_pressed(*code) {
                    ed.brush = *brush;
                    ed.status = format!("Brocha: {}", brush.label());
                    sync_palette_to_brush(ed);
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
                set_editor_step(ed, EditorStep::Entities);
            }
            if is_key_pressed(KeyCode::Escape) {
                set_editor_step(ed, EditorStep::Size);
            }
        }
        EditorStep::Entities => {
            if is_key_pressed(KeyCode::H) {
                ed.tool = EntTool::Hero(0);
                sync_palette_to_tool(ed);
            }
            if is_key_pressed(KeyCode::M) {
                ed.tool = EntTool::Monster(0);
                sync_palette_to_tool(ed);
            }
            if is_key_pressed(KeyCode::F) {
                ed.tool = EntTool::Furniture(0);
                sync_palette_to_tool(ed);
            }
            if is_key_pressed(KeyCode::O) {
                ed.tool = EntTool::Overlay(0);
                sync_palette_to_tool(ed);
            }
            if is_key_pressed(KeyCode::X) {
                ed.tool = EntTool::Eraser;
                sync_palette_to_tool(ed);
            }
            if is_key_pressed(KeyCode::E) {
                set_editor_step(ed, EditorStep::Effects);
            }
            if is_key_pressed(KeyCode::Tab) {
                cycle_tool(ed);
                sync_palette_to_tool(ed);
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
                set_editor_step(ed, EditorStep::Effects);
                ed.status = "Efectos de misión: A añadir, 1-6 editar.".to_string();
            }
            if is_key_pressed(KeyCode::Escape) {
                set_editor_step(ed, EditorStep::Paint);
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
                set_editor_step(ed, EditorStep::Save);
                ed.status = "Escribe el nombre y pulsa Enter para guardar.".to_string();
            }
            if is_key_pressed(KeyCode::Escape) {
                set_editor_step(ed, EditorStep::Entities);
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn all_categories() -> Vec<PaletteCategory> {
        let mut cats = PaletteCategory::PAINT.to_vec();
        cats.extend_from_slice(PaletteCategory::ENTITIES);
        cats
    }

    #[test]
    fn palette_categories_cover_all_brushes_and_assets_exist() {
        for (brush, _, _) in Brush::ALL {
            let category = PaletteCategory::for_brush(*brush);
            assert!(PaletteCategory::PAINT.contains(&category));
            let entries = palette_entries(category);
            assert!(
                entries
                    .iter()
                    .any(|entry| entry.action == PaletteAction::Brush(*brush)),
                "falta la brocha {brush:?} en su categoría"
            );
        }
        for category in all_categories() {
            let entries = palette_entries(category);
            assert!(!entries.is_empty(), "categoría {category:?} vacía");
            for entry in entries {
                let image = entry.image.unwrap_or_else(|| {
                    panic!("sin miniatura para {} en {category:?}", entry.label)
                });
                let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(image);
                assert!(
                    path.exists(),
                    "no existe la imagen {image} para {} en {category:?}",
                    entry.label
                );
                assert!(!entry.label.is_empty());
                assert!(!entry.description.is_empty());
            }
        }
    }

    #[test]
    fn palette_entity_counts_match_catalogs() {
        assert_eq!(
            palette_entries(PaletteCategory::Heroes).len(),
            HERO_ARCHETYPES.len()
        );
        assert_eq!(
            palette_entries(PaletteCategory::Monsters).len(),
            MONSTER_RACES.len()
        );
        assert_eq!(
            palette_entries(PaletteCategory::Furniture).len(),
            FURNITURE_KINDS.len()
        );
        assert_eq!(
            palette_entries(PaletteCategory::Overlays).len(),
            OVERLAY_KINDS.len()
        );
        assert_eq!(
            palette_entries(PaletteCategory::RoomTiles).len(),
            crate::map::room_tile::ROOM_TILE_IMAGES.len()
        );
        assert_eq!(palette_entries(PaletteCategory::Eraser).len(), 1);
    }

    #[test]
    fn palette_actions_select_tools_and_sync_category() {
        let mut ed = EditorState::new();
        ed.step = EditorStep::Paint;
        apply_palette_action(&mut ed, PaletteAction::Brush(Brush::Door));
        assert_eq!(ed.brush, Brush::Door);
        assert_eq!(ed.palette_category, PaletteCategory::Doors);
        assert!(is_palette_action_active(
            &ed,
            PaletteAction::Brush(Brush::Door)
        ));

        ed.step = EditorStep::Entities;
        apply_palette_action(&mut ed, PaletteAction::Hero(3));
        assert_eq!(ed.tool, EntTool::Hero(3));
        assert_eq!(ed.palette_category, PaletteCategory::Heroes);
        apply_palette_action(&mut ed, PaletteAction::Monster(2));
        assert_eq!(ed.tool, EntTool::Monster(2));
        assert_eq!(ed.palette_category, PaletteCategory::Monsters);
        apply_palette_action(&mut ed, PaletteAction::Furniture(1));
        assert_eq!(ed.tool, EntTool::Furniture(1));
        apply_palette_action(&mut ed, PaletteAction::Overlay(4));
        assert_eq!(ed.tool, EntTool::Overlay(4));
        apply_palette_action(&mut ed, PaletteAction::Eraser);
        assert_eq!(ed.tool, EntTool::Eraser);
        assert_eq!(ed.palette_category, PaletteCategory::Eraser);

        ed.step = EditorStep::Paint;
        apply_palette_action(&mut ed, PaletteAction::RoomTile(2));
        assert_eq!(ed.room_tile_choice, Some(2));
        assert_eq!(ed.palette_category, PaletteCategory::RoomTiles);
        assert!(is_palette_action_active(&ed, PaletteAction::RoomTile(2)));
    }

    #[test]
    fn selected_piece_describes_active_brush_and_tool() {
        let mut ed = EditorState::new();
        ed.step = EditorStep::Paint;
        ed.brush = Brush::Spear;
        let piece = selected_piece(&ed, PaletteCategory::Traps);
        assert_eq!(piece.label, "Lanza");
        assert!(piece.description.contains("Trampas") || piece.description.contains("Trampa"));
        assert_eq!(piece.image, Some(Brush::Spear.icon()));

        ed.step = EditorStep::Entities;
        ed.tool = EntTool::Monster(0);
        let piece = selected_piece(&ed, PaletteCategory::Monsters);
        assert_eq!(piece.label, "Goblin");
        assert!(piece.image.is_some());
    }
}
