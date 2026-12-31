use crate::entity::hero::HERO_ARCHETYPES;
use crate::gfx::assets::Assets;
use crate::map::{
    EffectAction, EffectCondition, EffectTrigger, MissionEffect, SpecialTreasure, Tile, TrapType,
};
use macroquad::prelude::*;
use std::collections::{HashMap, HashSet};

/// Brocha de pintado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Brush {
    Wall,
    Floor,
    Blocked,
    DoubleBlock,
    Door,
    SecretDoor,
    DoubleDoor,
    DoorEntrance,
    DoorExit,
    DoorStone,
    DoorLarge,
    DoorGrilled,
    IceTunnel,
    Trapdoor,
    Spear,
    Pit,
    Pit2x1,
    Pit2x2,
    FallingBlock,
    Axe,
    PendulumTrigger,
    PendulumArea,
    Acid,
    Vine,
    Stalactite,
    WanderingMonster,
    Stairs,
    MovingBlock,
    Entry,
    Exit,
    Teleport,
    TeleportB,
    MagicTeleport,
    MineGold,
}

impl Brush {
    pub const ALL: &'static [(Self, &'static str, KeyCode)] = &[
        (Brush::Wall, "1 Muro", KeyCode::Key1),
        (Brush::Floor, "2 Suelo", KeyCode::Key2),
        (Brush::Blocked, "B Bloqueo", KeyCode::B),
        (Brush::Door, "3 Puerta", KeyCode::Key3),
        (Brush::SecretDoor, "4 P.Secreta", KeyCode::Key4),
        (Brush::Spear, "5 Lanza", KeyCode::Key5),
        (Brush::Pit, "6 Foso", KeyCode::Key6),
        (Brush::FallingBlock, "7 Roca", KeyCode::Key7),
        (Brush::PendulumTrigger, "8 Péndulo oro", KeyCode::Key8),
        (Brush::PendulumArea, "9 Péndulo plata", KeyCode::Key9),
        (Brush::Acid, "0 Ácido", KeyCode::Key0),
        (Brush::Vine, "V Enredadera", KeyCode::V),
        (Brush::Stalactite, "T Estalactita", KeyCode::T),
        (Brush::WanderingMonster, "W Errante", KeyCode::W),
        (Brush::Stairs, "- Escalera", KeyCode::Minus),
        (Brush::MovingBlock, "= Movedizo", KeyCode::Equal),
        (Brush::Entry, "E Entrada exterior", KeyCode::E),
        (Brush::Exit, "S Salida / fin", KeyCode::S),
        (Brush::Teleport, ", Teletransp. A", KeyCode::Comma),
        (Brush::MineGold, ". Oro de mina", KeyCode::Period),
    ];

    pub fn to_tile(self) -> Tile {
        match self {
            Brush::Wall => Tile::Wall,
            Brush::Floor => Tile::Floor,
            Brush::Blocked | Brush::DoubleBlock => Tile::Blocked,
            Brush::Door
            | Brush::DoubleDoor
            | Brush::DoorEntrance
            | Brush::DoorExit
            | Brush::DoorStone
            | Brush::DoorLarge
            | Brush::DoorGrilled => Tile::Door { open: false },
            Brush::SecretDoor => Tile::SecretDoor {
                discovered: false,
                open: false,
            },
            Brush::IceTunnel | Brush::Trapdoor => Tile::Floor,
            Brush::Spear => Tile::Trap {
                kind: TrapType::Spear,
                discovered: false,
                active: true,
                identified: false,
            },
            Brush::Pit | Brush::Pit2x1 | Brush::Pit2x2 => Tile::Pit {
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
            Brush::PendulumTrigger => Tile::Trap {
                kind: TrapType::PendulumTrigger,
                discovered: false,
                active: true,
                identified: false,
            },
            Brush::PendulumArea => Tile::Trap {
                kind: TrapType::PendulumArea,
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
            Brush::Vine => Tile::Trap {
                kind: TrapType::Vine,
                discovered: false,
                active: true,
                identified: false,
            },
            Brush::Stalactite => Tile::Trap {
                kind: TrapType::Stalactite,
                discovered: false,
                active: true,
                identified: false,
            },
            Brush::WanderingMonster => Tile::Trap {
                kind: TrapType::WanderingMonster,
                discovered: false,
                active: true,
                identified: false,
            },
            Brush::Stairs => Tile::Stairs,
            Brush::Entry | Brush::Exit => Tile::Floor,
            Brush::MovingBlock => Tile::Trap {
                kind: TrapType::MovingBlock,
                discovered: true,
                active: true,
                identified: true,
            },
            // Puertas de borde, teletransportes y mina se gestionan aparte.
            Brush::Teleport | Brush::TeleportB | Brush::MagicTeleport | Brush::MineGold => {
                Tile::Floor
            }
        }
    }

    /// Las puertas del editor son de borde y se colocan hacia el Este por
    /// defecto; R las gira 90º (E → S → O → N).
    pub fn edge_dir(self) -> Option<u8> {
        match self {
            Brush::Door
            | Brush::SecretDoor
            | Brush::DoubleDoor
            | Brush::DoorEntrance
            | Brush::DoorExit
            | Brush::DoorStone
            | Brush::DoorLarge
            | Brush::DoorGrilled => Some(0),
            _ => None,
        }
    }

    pub fn edge_secret(self) -> bool {
        matches!(self, Brush::SecretDoor)
    }

    pub fn edge_double(self) -> bool {
        matches!(self, Brush::DoubleDoor)
    }

    /// Estilo de puerta de borde que coloca esta brocha.
    pub fn edge_kind(self) -> crate::map::DoorKind {
        match self {
            Brush::DoorEntrance => crate::map::DoorKind::Entrance,
            Brush::DoorExit => crate::map::DoorKind::Exit,
            Brush::DoorStone => crate::map::DoorKind::Stone,
            Brush::DoorLarge => crate::map::DoorKind::Large,
            Brush::DoorGrilled => crate::map::DoorKind::Grilled,
            _ => crate::map::DoorKind::Normal,
        }
    }

    /// Huella de una brocha que ocupa varias casillas en un solo clic.
    pub fn multi_footprint(self, rotation: u16) -> Option<(u32, u32)> {
        match self {
            Brush::Stairs | Brush::Pit2x2 => Some((2, 2)),
            Brush::DoubleBlock | Brush::Pit2x1 => {
                if matches!(rotation % 360, 90 | 270) {
                    Some((1, 2))
                } else {
                    Some((2, 1))
                }
            }
            _ => None,
        }
    }

    /// Nombre corto para la paleta visual.
    pub fn label(self) -> &'static str {
        match self {
            Brush::Wall => "Muro",
            Brush::Floor => "Suelo",
            Brush::Blocked => "Bloqueo",
            Brush::DoubleBlock => "Bloqueo doble",
            Brush::Door => "Puerta",
            Brush::SecretDoor => "P. secreta",
            Brush::DoubleDoor => "Puerta doble",
            Brush::DoorEntrance => "Puerta de entrada",
            Brush::DoorExit => "Puerta de salida",
            Brush::DoorStone => "Puerta de piedra",
            Brush::DoorLarge => "Puerta grande",
            Brush::DoorGrilled => "Puerta enrejada",
            Brush::IceTunnel => "Túnel de hielo",
            Brush::Trapdoor => "Trampilla",
            Brush::Spear => "Lanza",
            Brush::Pit => "Foso",
            Brush::Pit2x1 => "Foso 2x1",
            Brush::Pit2x2 => "Foso 2x2",
            Brush::FallingBlock => "Roca",
            Brush::Axe => "Hacha oscilante",
            Brush::PendulumTrigger => "Péndulo dorado",
            Brush::PendulumArea => "Péndulo plateado",
            Brush::Acid => "Ácido",
            Brush::Vine => "Enredadera",
            Brush::Stalactite => "Estalactita",
            Brush::WanderingMonster => "Errante",
            Brush::Stairs => "Escalera 2x2",
            Brush::MovingBlock => "Movedizo",
            Brush::Entry => "Entrada",
            Brush::Exit => "Salida / fin",
            Brush::Teleport => "Teletransp. A",
            Brush::TeleportB => "Teletransp. B",
            Brush::MagicTeleport => "Destino mágico",
            Brush::MineGold => "Oro mina",
        }
    }

    /// Tecla rápida que selecciona esta brocha.
    pub fn shortcut(self) -> &'static str {
        match self {
            Brush::Wall => "1",
            Brush::Floor => "2",
            Brush::Blocked => "B",
            Brush::DoubleBlock => "",
            Brush::Door => "3",
            Brush::SecretDoor => "4",
            Brush::DoubleDoor
            | Brush::DoorEntrance
            | Brush::DoorExit
            | Brush::DoorStone
            | Brush::DoorLarge
            | Brush::DoorGrilled
            | Brush::IceTunnel
            | Brush::Trapdoor => "",
            Brush::Spear => "5",
            Brush::Pit => "6",
            Brush::Pit2x1 | Brush::Pit2x2 => "",
            Brush::FallingBlock => "7",
            Brush::Axe => "",
            Brush::PendulumTrigger => "8",
            Brush::PendulumArea => "9",
            Brush::Acid => "0",
            Brush::Vine => "V",
            Brush::Stalactite => "T",
            Brush::WanderingMonster => "W",
            Brush::Stairs => "-",
            Brush::MovingBlock => "=",
            Brush::Entry => "E",
            Brush::Exit => "S",
            Brush::Teleport => ",",
            Brush::TeleportB | Brush::MagicTeleport => "",
            Brush::MineGold => ".",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Brush::Wall => "Muro: bloquea el paso y la visión. Úsalo para cerrar salas y pasillos.",
            Brush::Floor => {
                "Suelo transitable. Si pintas en zona vacía hereda la sala vecina o crea una nueva; R rota la pieza activa."
            }
            Brush::Blocked => "Roca/bloqueo: bloquea el paso y la visión.",
            Brush::DoubleBlock => {
                "Bloqueo doble: ocupa dos casillas seguidas (2x1). R lo gira 90º para colocarlo en vertical."
            }
            Brush::Door => {
                "Puerta en el borde de la casilla; al cruzarla se abre. R la gira 90º (E→S→O→N)."
            }
            Brush::SecretDoor => {
                "Puerta secreta en el borde: se descubre al buscar. R la gira 90º (E→S→O→N)."
            }
            Brush::DoubleDoor => {
                "Puerta doble: ocupa dos casillas seguidas de la misma pared (dos cuadros amarillos). R la gira 90º."
            }
            Brush::DoorEntrance => {
                "Puerta de entrada: puerta de borde con el arte de entrada. R la gira 90º (E→S→O→N)."
            }
            Brush::DoorExit => {
                "Puerta de salida: puerta de borde con el arte de salida. R la gira 90º (E→S→O→N)."
            }
            Brush::DoorStone => {
                "Puerta de piedra (La Horda del Ogro): puerta de borde de piedra. R la gira 90º (E→S→O→N)."
            }
            Brush::DoorLarge => "Puerta grande: puerta de borde ancha. R la gira 90º (E→S→O→N).",
            Brush::DoorGrilled => {
                "Puerta enrejada: puerta de borde con reja metálica. R la gira 90º (E→S→O→N)."
            }
            Brush::IceTunnel => {
                "Túnel de hielo: haz clic en dos casillas para enlazarlas (traslado instantáneo sin daño)."
            }
            Brush::Trapdoor => {
                "Trampilla de madera: haz clic en dos casillas para enlazarlas (caída de 1 PC)."
            }
            Brush::Spear => "Trampa de lanzas: hiere al héroe que la pisa.",
            Brush::Pit => "Foso: obliga a saltar o buscar otra ruta.",
            Brush::Pit2x1 => {
                "Foso 2x1: trampa de foso que ocupa dos casillas seguidas. R la gira 90º."
            }
            Brush::Pit2x2 => "Foso 2x2: trampa de foso que ocupa cuatro casillas.",
            Brush::FallingBlock => "Roca que cae del techo al pisar la casilla (trampa).",
            Brush::Axe => {
                "Hacha oscilante (El Horror Congelado): tira 2 dados de combate al pisarla; 1 PC por calavera."
            }
            Brush::PendulumTrigger => {
                "Péndulo cortante (La Horda del Ogro): casilla DORADA que activa el péndulo al entrar un Héroe. La zona de efecto son las casillas plateadas conectadas."
            }
            Brush::PendulumArea => {
                "Zona del péndulo cortante: casilla PLATEADA alcanzada por las hojas cuando se activa la casilla dorada. Por sí sola no hace nada."
            }
            Brush::Acid => "Charco de ácido: daña al cruzarlo.",
            Brush::Vine => "Trampa de enredadera (Delthrak): puede atrapar al héroe.",
            Brush::Stalactite => "Trampa de estalactita (El Horror Congelado).",
            Brush::WanderingMonster => "Trampa de Monstruo Errante (El Horror Congelado).",
            Brush::Stairs => "Escalera 2x2 hacia otra planta o nivel (ocupa 4 casillas).",
            Brush::MovingBlock => "Bloque movedizo que se desplaza por la sala.",
            Brush::Entry => "Marca la entrada exterior de la misión (se guarda en [ENTRY]).",
            Brush::Exit => "Marca la casilla de salida / fin de misión (se guarda en [EXIT]).",
            Brush::Teleport => {
                "Teletransporte A (origen): marca la casilla de salida y luego usa Teletransporte B para fijar el destino. Va solo de A a B."
            }
            Brush::TeleportB => {
                "Teletransporte B (destino): con un A pendiente, colócalo en la casilla de llegada."
            }
            Brush::MagicTeleport => {
                "Casilla numerada de destino para puertas mágicas de Misión 10 (se guarda en [TELEPORT])."
            }
            Brush::MineGold => "Marca la sala como mina de oro (se guarda en [MINE_GOLD]).",
        }
    }

    /// Ruta PNG que representa la brocha en la paleta lateral.
    pub fn icon(self) -> &'static str {
        use crate::gfx::assets::{TileIcon, tile_icon};
        match self {
            Brush::Wall => "images/Items/wall_gray.png",
            Brush::Floor => "images/Tiles/floor_yellow.png",
            Brush::Blocked => tile_icon(TileIcon::Blocked),
            Brush::DoubleBlock => tile_icon(TileIcon::BlockedDouble),
            Brush::Door => tile_icon(TileIcon::DoorClosed),
            Brush::SecretDoor => tile_icon(TileIcon::SecretClosed),
            Brush::DoubleDoor => "images/Doors/Door_Double.png",
            Brush::DoorEntrance => "images/Doors/Door_in.png",
            Brush::DoorExit => "images/Doors/Door_out.png",
            Brush::DoorStone => "images/Doors/Door_Stone.png",
            Brush::DoorLarge => "images/Doors/Door_large.png",
            Brush::DoorGrilled => "images/Doors/Grilled_door.png",
            Brush::IceTunnel => "images/Doors/Ice_tunnel_1.png",
            Brush::Trapdoor => "images/Doors/trapdoor.png",
            Brush::Spear => tile_icon(TileIcon::Trap(TrapType::Spear)),
            Brush::Pit => tile_icon(TileIcon::Pit),
            Brush::Pit2x1 => tile_icon(TileIcon::PitDouble),
            Brush::Pit2x2 => tile_icon(TileIcon::PitSquare),
            Brush::FallingBlock => tile_icon(TileIcon::Trap(TrapType::FallingBlock)),
            Brush::Axe => tile_icon(TileIcon::Trap(TrapType::SwingingAxe)),
            Brush::PendulumTrigger => tile_icon(TileIcon::Trap(TrapType::PendulumTrigger)),
            Brush::PendulumArea => tile_icon(TileIcon::Trap(TrapType::PendulumArea)),
            Brush::Acid => tile_icon(TileIcon::Trap(TrapType::Acid)),
            Brush::Vine => tile_icon(TileIcon::Trap(TrapType::Vine)),
            Brush::Stalactite => tile_icon(TileIcon::Trap(TrapType::Stalactite)),
            Brush::WanderingMonster => tile_icon(TileIcon::Trap(TrapType::WanderingMonster)),
            Brush::Stairs => tile_icon(TileIcon::Stairs),
            Brush::MovingBlock => tile_icon(TileIcon::Trap(TrapType::MovingBlock)),
            Brush::Entry => tile_icon(TileIcon::DoorOpen),
            Brush::Exit => "images/Items/Treasure.png",
            Brush::Teleport => tile_icon(TileIcon::TeleportA),
            Brush::TeleportB => tile_icon(TileIcon::TeleportB),
            Brush::MagicTeleport => "images/Items/Portal.png",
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

/// Tipo de elemento ya colocado que puede seleccionarse en el editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionKind {
    Hero,
    Monster,
    Furniture,
    Door,
    RoomTile,
    /// Casilla con un elemento del terreno (escalera, trampa, foso, roca,
    /// puerta de casilla...). Se puede borrar con Supr.
    Tile,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EditorSelection {
    pub kind: SelectionKind,
    pub index: usize,
}

#[derive(Debug, Clone, Copy)]
struct DragState {
    offset_x: i32,
    offset_y: i32,
    history_pushed: bool,
}

#[derive(Debug, Clone)]
struct SelectorOption {
    value: String,
    label: String,
}

#[derive(Debug, Clone)]
enum SelectorPurpose {
    TreasureKind {
        index: usize,
    },
    TreasureRoom {
        index: usize,
    },
    TreasureValue {
        index: usize,
    },
    TreasurePotion {
        index: usize,
    },
    /// Añade marca(s) del catálogo como tesoros nuevos en esta sala/etiqueta.
    TreasureMultiAdd {
        room: u32,
        label: String,
    },
    FurnitureTrapName {
        index: usize,
    },
    FurnitureTrapDamage {
        index: usize,
        name: String,
    },
    /// Elige o quita la cerradura `[LOCK]` de una puerta de borde.
    DoorLockKey {
        index: usize,
    },
    EffectTrigger {
        index: usize,
    },
    EffectRoom {
        index: usize,
    },
    EffectConditionAdd {
        index: usize,
    },
    EffectConditionValue {
        effect: usize,
        condition: usize,
    },
    EffectActionAdd {
        index: usize,
    },
    EffectActionValue {
        effect: usize,
        action: usize,
    },
    /// Selector del monstruo que se colocará en la acción de invocación.
    SpawnRace,
    /// Selector de un tipo nuevo que añadir a la invocación múltiple.
    SpawnAddRace,
    /// Selector de la cantidad total de monstruos a invocar.
    SpawnCount,
    EffectMultiAdd,
    EffectDarknessRadius,
    EffectDarknessScope,
}

#[derive(Debug, Clone)]
struct SelectorState {
    title: String,
    options: Vec<SelectorOption>,
    index: usize,
    scroll: usize,
    multi: bool,
    marked: Vec<bool>,
    purpose: SelectorPurpose,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorKind {
    Mission,
    Campaign,
}

impl EditorKind {
    pub fn label(self) -> &'static str {
        match self {
            EditorKind::Mission => "Misión suelta",
            EditorKind::Campaign => "Campaña / expansión",
        }
    }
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

/// Metadatos de una línea de monstruo cargada de un mapa: tipo de entidad
/// (Enemy/Ally/Npc), clase y campos extra (arma, opciones, overrides...).
#[derive(Debug, Clone)]
struct MonsterMeta {
    kind: String,
    class: String,
    extra: String,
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

/// Catálogo de monstruos colocables en el editor. `Guerrero del Terror` es
/// la única ficha de esa criatura: `ChaosWarrior` es un alias antiguo del
/// mismo monstruo y no se duplica en la paleta.
pub const MONSTER_RACES: &[(&str, &str)] = &[
    ("Goblin", "Goblin"),
    ("Orco", "Orc"),
    ("Esqueleto", "Skeleton"),
    ("Zombi", "Zombie"),
    ("Momia", "Mummy"),
    ("Abominación", "Abomination"),
    ("Guerrero del Terror", "TerrorWarrior"),
    ("Gárgola", "Gargoyle"),
    ("Hechicero del Caos", "ChaosSorcerer"),
    ("Fimir", "Fimir"),
    ("Guerrero Ogro", "OgreWarrior"),
    ("Campeón Ogro", "OgreChampion"),
    ("Comandante Ogro", "OgreCommander"),
    ("Señor Ogro", "OgreLord"),
    ("Ogro Mercenario", "OgreMercenary"),
    ("Oso Polar de Guerra", "PolarWarBear"),
    ("Goblin Arquero", "GoblinArcher"),
    ("Orco Arquero", "OrcArcher"),
    ("Esqueleto Arquero", "SkeletonArcher"),
    ("Gremlin de Hielo", "Gremlin"),
    ("Yeti", "Yeti"),
    ("Lobo Gigante", "Wolf"),
    ("Espectro", "Specter"),
    ("Guardia Mágico", "MagicGuard"),
    ("Asesino", "Assassin"),
    ("Guerrero Élfico", "ElfWarrior"),
    ("Arquero Élfico", "ElfArcher"),
    ("Sectario del Terror", "Sectario"),
    ("Araña de la Maldición", "BlightCrawler"),
    ("Sectario de la Maldición", "BlightWeaver"),
    ("Simio Gigante", "GiantApe"),
    ("Raptor", "Raptor"),
    ("Serpiente", "Serpent"),
    ("Calavera de la Maldición", "Skullblight"),
    ("Engendro", "Engendro"),
    ("Centinela de Piedra", "StoneSentry"),
    ("Gólem Corazón de Forja", "ForgeHeart"),
    ("Momia Arcana", "ArcaneMummy"),
    ("Guardián del Estanque", "ReservoirGuardian"),
    ("Zarzillo", "Tendril"),
    ("Archimago", "Archimage"),
    ("Artificiero", "Artificier"),
    ("Balrog", "Balrog"),
    ("Banshee", "Banshee"),
    ("Señor de las Bestias", "BeastLord"),
    ("Chamán de las Bestias", "BeastShaman"),
    ("Beholder", "Beholder"),
    ("Cíclope", "Cyclops"),
    ("Dragón", "Dragon"),
    ("Cultista del Terror", "DreadCultist"),
    ("Horror Congelado", "FrozenHorror"),
    ("Ghoul", "Ghoul"),
    ("Araña Gigante", "GiantSpider"),
    ("Araña", "Spider"),
    ("Gólem de Piedra", "Golem"),
    ("Alto Mago", "HighMage"),
    ("Insaciable", "Insatiable"),
    ("Kraken", "Kraken"),
    ("Liche", "Liche"),
    ("Guerrero Lagarto", "LizardmanWarrior"),
    ("Lancero Lagarto", "LizardmanSpear"),
    ("Medusa", "Medusa"),
    ("Minotauro", "Minotaur"),
    ("Nazgul", "Nazgul"),
    ("Nigromante", "Nigromante"),
    ("Chamán Orco", "OrcShaman"),
    ("Guerrero Esqueleto", "SkeletonWarrior"),
    ("Troll de Piedra", "StoneTroll"),
    ("Señor de la Tormenta", "StormMaster"),
    ("Taumaturga", "Taumaturga"),
    ("Tiamat", "Tiamat"),
    ("Troll de la Caverna", "TrollCavern"),
    ("Wendigo", "Wendigo"),
    ("Espectro Funesto", "Wraith"),
    ("Aparición del Terror", "TerrorApparition"),
    ("Saprolito", "Saprolite"),
    ("Serpiente Gigante", "GiantSerpent"),
    ("Ballestero", "Crossbowman"),
    ("Alabardera", "Halberdier"),
    ("Espadachín", "SwordMan"),
    ("Exploradora Mercenaria", "Scout"),
    ("Skaven", "Skaven"),
];

pub const FURNITURE_KINDS: &[(&str, char)] = &[
    ("Mesa", 'T'),
    ("Mesa de hechicero", 'H'),
    ("Mesa arcana", 'K'),
    ("Cofre", 'C'),
    ("Tumba", 'U'),
    ("Trono", 'R'),
    ("Trono grande", 'r'),
    ("Chimenea", 'F'),
    ("Hoguera", 'p'),
    ("Armario", 'B'),
    ("Librería", 'L'),
    ("Potro", 'P'),
    ("Armero", 'W'),
    ("Prisión arcana", 'J'),
    ("Banco del alquimista", 'Q'),
    ("Forja", 'f'),
    ("Forja grande", 'f'),
    ("Escombros grandes", 'e'),
    ("Escombros", 'e'),
    ("Borde", 'b'),
    ("Escalera corta", 's'),
    ("Escalera larga", 'S'),
    ("Columna", 'N'),
    ("Estatua", 'E'),
    ("Estatua ofrenda", 'o'),
    ("Estatua maldita (peligro)", 'e'),
    ("Pino", 'P'),
    ("Pino grande", 'p'),
    ("Pino nórdico", 'N'),
    ("Pino nórdico grande", 'n'),
    ("Cama", 'c'),
    ("Rastrillo", 'G'),
    ("Crisálida", 'X'),
    ("Portal", 'O'),
    ("Palanca", 'V'),
    ("Yunque", 'Y'),
    ("Pozo", 'Z'),
    ("Espejo arquera", 'z'),
    ("Espejo princesa", 'q'),
    ("Núcleo de cristal", 'k'),
    ("Núcleo de fuego", 'h'),
    ("Pico", 'I'),
];

/// Superposiciones que se dibujan sobre el suelo sin bloquear el paso.
pub const OVERLAY_KINDS: &[(&str, char, bool)] = &[
    ("Lava", 'L', false),
    ("Agua", 'W', false),
    ("Inundado", 'I', false),
    ("Estanque sagrado", 'S', false),
    ("Niebla", 'N', true),
    ("Muerte brumosa", 'M', true),
    ("Telaraña", 'T', false),
    ("Huesos", 'H', false),
    ("Abrojos", 'A', false),
    ("Muro de fuego", 'F', true),
    ("Muro de hielo", 'Y', true),
    ("Muro de piedra", 'P', true),
    ("Cuchillas giratorias", 'C', false),
    ("Puente de cuerda", 'U', false),
    ("Jungla", 'J', false),
    ("Telaraña vieja", 'W', false),
    ("Llave de hielo", 'K', false),
];

/// Nombre canónico de la paleta para un mueble (acepta alias de los mapas).
pub fn canonical_furniture_name(name: &str) -> Option<&'static str> {
    use crate::gfx::assets::normalize_piece_name;
    Some(match normalize_piece_name(name).as_str() {
        "mesa" => "Mesa",
        // Alias heredados de versiones anteriores de la paleta: los mapas
        // antiguos siguen cargando, pero la paleta ya no muestra duplicados.
        "altar" | "mesa de hechicero" | "mesa del hechicero" | "mesa del brujo" => {
            "Mesa de hechicero"
        }
        "mesa arcana" | "altar arcano" => "Mesa arcana",
        "cofre" => "Cofre",
        "tumba" | "sarcofago" | "ataud" | "tumba real" | "sarcofago real" => "Tumba",
        "trono" => "Trono",
        "trono grande" => "Trono grande",
        "chimenea" => "Chimenea",
        "hoguera" | "fogata" | "bonfire" | "brasero" => "Hoguera",
        "armario" | "aparador" | "alacena" => "Armario",
        "libreria" | "estante" | "estanteria" | "biblioteca" => "Librería",
        "potro" | "potro de tortura" => "Potro",
        "armero" | "armeria" | "estante de armas" => "Armero",
        "prision arcana" => "Prisión arcana",
        "banco del alquimista" | "mesa del alquimista" => "Banco del alquimista",
        "forja" | "forja enana" => "Forja",
        "forja grande" | "horno" | "forja doble" => "Forja grande",
        "escombros grandes" | "escombros 2x1" | "escombros largos" => "Escombros grandes",
        "roca" | "piedra" => "Roca",
        "escombros" => "Escombros",
        "borde" | "borde de acantilado" | "acantilado" => "Borde",
        "escalera corta" => "Escalera corta",
        "escalera larga" => "Escalera larga",
        "columna" | "pilar" | "columna inestable" => "Columna",
        "estatua" => "Estatua",
        "estatua ofrenda"
        | "estatua_ofrenda"
        | "estatua del anciano"
        | "estatua anciano"
        | "ofrenda" => "Estatua ofrenda",
        "estatua maldita"
        | "estatua maldita (peligro)"
        | "estatua maldita peligro"
        | "estatua maldita activa" => "Estatua maldita (peligro)",
        "pino" | "pino 1x1" | "pino 70x70" | "pino_70x70" | "pino_1x1" | "arbol" | "arbol 1x1" => {
            "Pino"
        }
        "pino grande" | "pino 2x2" | "pino 140x140" | "pino_140x140" | "pino_2x2"
        | "arbol grande" | "arbol 2x2" => "Pino grande",
        "pino nordico" | "pino nordico 1x1" | "pino nordico 70x70" | "pino_nordico_70x70"
        | "pino_nordico_1x1" | "abeto nordico" => "Pino nórdico",
        "pino nordico grande"
        | "pino nordico 2x2"
        | "pino nordico 140x140"
        | "pino_nordico_140x140"
        | "pino_nordico_2x2"
        | "abeto nordico grande" => "Pino nórdico grande",
        "cama" => "Cama",
        "rastrillo" => "Rastrillo",
        "puerta" => "Puerta",
        "crisalida" | "capullo" => "Crisálida",
        "portal" => "Portal",
        "palanca" => "Palanca",
        "yunque" => "Yunque",
        "pozo" => "Pozo",
        "espejo arquera" | "arquera del espejo" => "Espejo arquera",
        "espejo princesa" | "princesa del espejo" => "Espejo princesa",
        "nucleo de cristal" => "Núcleo de cristal",
        "nucleo de fuego" => "Núcleo de fuego",
        "pico" => "Pico",
        _ => return None,
    })
}

/// Nombre canónico de la paleta para una capa/overlay.
pub fn canonical_overlay_name(name: &str) -> Option<&'static str> {
    use crate::gfx::assets::normalize_piece_name;
    Some(match normalize_piece_name(name).as_str() {
        "lava" => "Lava",
        "agua" | "estanque" => "Agua",
        "inundado" | "cuenca" => "Inundado",
        "estanque sagrado" => "Estanque sagrado",
        "niebla" | "niebla del caos" => "Niebla",
        "muerte brumosa" | "bruma mortal" => "Muerte brumosa",
        "telarana" | "red" => "Telaraña",
        "huesos" | "huesos de la jungla" => "Huesos",
        "abrojos" => "Abrojos",
        "muro de fuego" => "Muro de fuego",
        "muro de hielo" => "Muro de hielo",
        "muro de piedra" => "Muro de piedra",
        "cuchillas giratorias" => "Cuchillas giratorias",
        "puente de cuerda" => "Puente de cuerda",
        "jungla" | "terreno peligroso" | "terreno_peligroso" => "Jungla",
        "telarana vieja" | "telarana densa" | "web" => "Telaraña vieja",
        "llave de hielo" | "key ice" => "Llave de hielo",
        "bloque doble" | "doubleblockedsquare" => "Bloque doble",
        _ => return None,
    })
}

/// Superposiciones que son trampas de terreno: se ofrecen en la categoría
/// **Trampas** del editor aunque se sigan guardando como `Overlay`.
pub fn overlay_is_trap(name: &str) -> bool {
    matches!(
        crate::gfx::assets::normalize_piece_name(name).as_str(),
        "abrojos" | "cuchillas giratorias"
    )
}

/// Categorías visuales de la paleta lateral del editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaletteCategory {
    Terrain,
    Doors,
    Traps,
    Rooms,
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
        Self::Rooms,
        Self::RoomTiles,
        Self::Heroes,
        Self::Monsters,
        Self::Furniture,
        Self::Overlays,
        Self::Eraser,
    ];

    pub fn for_step(step: EditorStep) -> &'static [Self] {
        match step {
            EditorStep::Paint => Self::PAINT,
            _ => &[],
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Terrain => "Terreno",
            Self::Doors => "Puertas",
            Self::Traps => "Trampas",
            Self::Rooms => "Salas",
            Self::RoomTiles => "Losetas",
            Self::Heroes => "Héroes",
            Self::Monsters => "Monstruos",
            Self::Furniture => "Muebles",
            Self::Overlays => "Items",
            Self::Eraser => "Borrar",
        }
    }

    pub fn icon(self) -> Option<&'static str> {
        Some(match self {
            Self::Terrain => "images/Editor/pal_terreno.png",
            Self::Doors => "images/Editor/pal_puertas.png",
            Self::Traps => "images/Editor/pal_trampas.png",
            Self::Rooms => "images/Editor/pal_salas.png",
            Self::RoomTiles => "images/Editor/pal_losetas.png",
            Self::Heroes => "images/Editor/pal_heroes.png",
            Self::Monsters => "images/Editor/pal_monstruos.png",
            Self::Furniture => "images/Editor/pal_muebles.png",
            Self::Overlays => "images/Editor/pal_items.png",
            Self::Eraser => "images/Editor/pal_borrar.png",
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
            Brush::Wall | Brush::Floor | Brush::Blocked | Brush::DoubleBlock => Self::Terrain,
            Brush::Door
            | Brush::SecretDoor
            | Brush::DoorEntrance
            | Brush::DoorExit
            | Brush::DoorStone
            | Brush::DoorLarge
            | Brush::DoorGrilled => Self::Doors,
            Brush::Spear
            | Brush::Pit
            | Brush::Pit2x1
            | Brush::Pit2x2
            | Brush::FallingBlock
            | Brush::Axe
            | Brush::PendulumTrigger
            | Brush::PendulumArea
            | Brush::Acid
            | Brush::Vine
            | Brush::Stalactite
            | Brush::WanderingMonster
            | Brush::MovingBlock => Self::Traps,
            Brush::DoubleDoor | Brush::IceTunnel | Brush::Trapdoor => Self::Doors,
            Brush::Entry
            | Brush::Exit
            | Brush::Stairs
            | Brush::Teleport
            | Brush::TeleportB
            | Brush::MagicTeleport
            | Brush::MineGold => Self::Overlays,
        }
    }

    pub fn for_tool(tool: EntTool) -> Self {
        match tool {
            EntTool::Hero(_) => Self::Heroes,
            EntTool::Monster(_) => Self::Monsters,
            EntTool::Furniture(_) => Self::Furniture,
            EntTool::Overlay(i) => OVERLAY_KINDS
                .get(i)
                .map(|(name, _, _)| {
                    if overlay_is_trap(name) {
                        Self::Traps
                    } else {
                        Self::Overlays
                    }
                })
                .unwrap_or(Self::Overlays),
            EntTool::Eraser => Self::Eraser,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaletteAction {
    Brush(Brush),
    Room(u32),
    /// Herramienta para dividir una loseta de habitación en dos salas (IDs).
    SplitRoom,
    /// Herramienta para dividir una loseta de habitación convirtiendo la zona
    /// elegida en pasillo (sala 0), sin muro ni puerta entre pasillos.
    SplitRoomCorridor,
    Hero(usize),
    Monster(usize),
    Furniture(usize),
    Overlay(usize),
    /// Abre una carpeta de losetas de habitación.
    RoomTileFolder(usize),
    /// Vuelve a la cuadrícula de carpetas de losetas.
    RoomTilesRoot,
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

const ROOM_PALETTE_LABELS: [&str; 36] = [
    "Pasillo (0)",
    "Sala 1",
    "Sala 2",
    "Sala 3",
    "Sala 4",
    "Sala 5",
    "Sala 6",
    "Sala 7",
    "Sala 8",
    "Sala 9",
    "Sala 10",
    "Sala 11",
    "Sala 12",
    "Sala 13",
    "Sala 14",
    "Sala 15",
    "Sala 16",
    "Sala 17",
    "Sala 18",
    "Sala 19",
    "Sala 20",
    "Sala 21",
    "Sala 22",
    "Sala 23",
    "Sala 24",
    "Sala 25",
    "Sala 26",
    "Sala 27",
    "Sala 28",
    "Sala 29",
    "Sala 30",
    "Sala 31",
    "Sala 32",
    "Sala 33",
    "Sala 34",
    "Sala 35",
];

/// Construye las piezas visibles de una categoría de la paleta.
pub fn palette_entries(category: PaletteCategory) -> Vec<PaletteEntry> {
    use crate::gfx::assets::{furniture_icon, token_icon};
    match category {
        PaletteCategory::Terrain | PaletteCategory::Doors | PaletteCategory::Traps => {
            let mut entries: Vec<PaletteEntry> = Brush::ALL
                .iter()
                .filter(|(brush, _, _)| PaletteCategory::for_brush(*brush) == category)
                .map(|(brush, _, _)| PaletteEntry {
                    action: PaletteAction::Brush(*brush),
                    label: brush.label(),
                    image: Some(brush.icon()),
                    description: brush.description(),
                    shortcut: Some(brush.shortcut()),
                })
                .collect();
            if category == PaletteCategory::Terrain {
                entries.push(PaletteEntry {
                    action: PaletteAction::Brush(Brush::DoubleBlock),
                    label: Brush::DoubleBlock.label(),
                    image: Some(Brush::DoubleBlock.icon()),
                    description: Brush::DoubleBlock.description(),
                    shortcut: None,
                });
            }
            if category == PaletteCategory::Traps {
                let pos = entries
                    .iter()
                    .position(|e| e.action == PaletteAction::Brush(Brush::Pit))
                    .map(|i| i + 1)
                    .unwrap_or(entries.len());
                for (offset, brush) in [Brush::Pit2x1, Brush::Pit2x2].into_iter().enumerate() {
                    entries.insert(
                        (pos + offset).min(entries.len()),
                        PaletteEntry {
                            action: PaletteAction::Brush(brush),
                            label: brush.label(),
                            image: Some(brush.icon()),
                            description: brush.description(),
                            shortcut: None,
                        },
                    );
                }
                // El hacha del Horror Congelado se mantiene accesible en la
                // paleta aunque no tenga tecla directa (8/9 son el péndulo).
                entries.push(PaletteEntry {
                    action: PaletteAction::Brush(Brush::Axe),
                    label: Brush::Axe.label(),
                    image: Some(Brush::Axe.icon()),
                    description: Brush::Axe.description(),
                    shortcut: None,
                });
                // Abrojos y Cuchillas giratorias son trampas de terreno,
                // aunque se guarden como Overlay para conservar su mecánica.
                entries.extend(
                    OVERLAY_KINDS
                        .iter()
                        .enumerate()
                        .filter(|(_, (name, _, _))| overlay_is_trap(name))
                        .map(|(i, (name, _, vision))| PaletteEntry {
                            action: PaletteAction::Overlay(i),
                            label: name,
                            image: furniture_icon(name),
                            description: if *vision {
                                "Trampa sobre el suelo: bloquea la visión pero no el paso; R la gira 90º."
                            } else {
                                "Trampa sobre el suelo: no bloquea el paso; R la gira 90º."
                            },
                            shortcut: Some("O"),
                        }),
                );
            }
            if category == PaletteCategory::Doors {
                for brush in [
                    Brush::DoubleDoor,
                    Brush::DoorEntrance,
                    Brush::DoorExit,
                    Brush::DoorStone,
                    Brush::DoorLarge,
                    Brush::DoorGrilled,
                    Brush::IceTunnel,
                    Brush::Trapdoor,
                ] {
                    entries.push(PaletteEntry {
                        action: PaletteAction::Brush(brush),
                        label: brush.label(),
                        image: Some(brush.icon()),
                        description: brush.description(),
                        shortcut: None,
                    });
                }
            }
            entries
        }
        PaletteCategory::Rooms => {
            let mut entries = vec![
                PaletteEntry {
                    action: PaletteAction::SplitRoom,
                    label: "Dividir loseta",
                    image: Some("images/Markers/Token_X.png"),
                    description: "Arrastra un rectángulo dentro de una loseta para pasar esa zona a una sala (ID) nueva, o una línea recta de borde a borde para cortar la loseta en dos. La imagen sigue cubriendo toda la loseta; deja una puerta en la línea divisoria para conectarlas.",
                    shortcut: Some("D"),
                },
                PaletteEntry {
                    action: PaletteAction::SplitRoomCorridor,
                    label: "Dividir a pasillo",
                    image: Some("images/Markers/Token_X.png"),
                    description: "Arrastra un rectángulo o línea dentro de una loseta para convertir esa zona en pasillo (sala 0). El arte se conserva y los pasillos contiguos quedan conectados sin muro ni puerta; ideal para bordear el exterior de una loseta grande.",
                    shortcut: None,
                },
            ];
            entries.extend((0u32..=35).map(|id| PaletteEntry {
                action: PaletteAction::Room(id),
                label: ROOM_PALETTE_LABELS[id as usize],
                image: Some("images/Tiles/floor_yellow.png"),
                description: "Pinta suelo en la sala indicada. Las salas contiguas con distinto número se separan solas con línea negra; 0 = pasillo.",
                shortcut: None,
            }));
            entries
        }
        PaletteCategory::RoomTiles => crate::map::room_tile::ROOM_TILE_IMAGES
            .iter()
            .enumerate()
            .map(|(i, (name, path))| PaletteEntry {
                action: PaletteAction::RoomTile(i),
                label: name,
                image: Some(path),
                description: "Loseta de habitación. Un clic en el mapa la coloca desde su esquina superior izquierda; R gira 90º.",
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
                description: "Mueble sólido: ocupa su huella, bloquea el paso y R lo gira 90º.",
                shortcut: Some("F"),
            })
            .collect(),
        PaletteCategory::Overlays => {
            let mut entries: Vec<PaletteEntry> = Brush::ALL
                .iter()
                .filter(|(brush, _, _)| PaletteCategory::for_brush(*brush) == category)
                .map(|(brush, _, _)| PaletteEntry {
                    action: PaletteAction::Brush(*brush),
                    label: brush.label(),
                    image: Some(brush.icon()),
                    description: brush.description(),
                    shortcut: Some(brush.shortcut()),
                })
                .collect();
            // Teletransporte A, B y destino mágico, juntos en la paleta.
            if let Some(pos) = entries
                .iter()
                .position(|e| e.action == PaletteAction::Brush(Brush::Teleport))
            {
                for (offset, brush) in [Brush::TeleportB, Brush::MagicTeleport].into_iter().enumerate()
                {
                    entries.insert(
                        pos + 1 + offset,
                        PaletteEntry {
                            action: PaletteAction::Brush(brush),
                            label: brush.label(),
                            image: Some(brush.icon()),
                            description: brush.description(),
                            shortcut: (!brush.shortcut().is_empty()).then_some(brush.shortcut()),
                        },
                    );
                }
            }
            entries.extend(
                OVERLAY_KINDS
                    .iter()
                    .enumerate()
                    .filter(|(_, (name, _, _))| !overlay_is_trap(name))
                    .map(|(i, (name, _, vision))| PaletteEntry {
                        action: PaletteAction::Overlay(i),
                        label: name,
                        image: furniture_icon(name),
                        description: if *vision {
                            "Item sobre el suelo: bloquea la visión pero no el paso; R lo gira 90º."
                        } else {
                            "Item sobre el suelo: no bloquea el paso; R lo gira 90º."
                        },
                        shortcut: Some("O"),
                    }),
            );
            entries
        }
        PaletteCategory::Eraser => vec![PaletteEntry {
            action: PaletteAction::Eraser,
            label: "Borrar",
            image: token_icon('X'),
            description: "Borra héroes, monstruos, muebles, items, trampas y fosos de la casilla. También puedes seleccionar un elemento, arrastrarlo, girarlo con R y borrarlo con Supr.",
            shortcut: Some("X"),
        }],
    }
}

/// Entradas visibles de la paleta según el estado del editor. En **Losetas**
/// muestra primero las carpetas (Base, Descent_2_Tiles, Dun, Loke_Maps y
/// Module_Tiles) y, dentro de una carpeta, sus losetas con una tarjeta para
/// volver a las carpetas.
pub fn palette_entries_for_state(ed: &EditorState, category: PaletteCategory) -> Vec<PaletteEntry> {
    if category != PaletteCategory::RoomTiles {
        return palette_entries(category);
    }
    match ed.room_tile_folder {
        None => crate::map::room_tile::ROOM_TILE_FOLDERS
            .iter()
            .enumerate()
            .map(|(i, folder)| PaletteEntry {
                action: PaletteAction::RoomTileFolder(i),
                label: folder.label,
                image: Some(folder.icon),
                description: "Carpeta de losetas de habitación. Haz clic para ver sus losetas.",
                shortcut: None,
            })
            .collect(),
        Some(folder) => {
            let mut entries = vec![PaletteEntry {
                action: PaletteAction::RoomTilesRoot,
                label: "Volver a carpetas",
                image: None,
                description: "Vuelve a la lista de carpetas de losetas de habitación.",
                shortcut: None,
            }];
            entries.extend(
                crate::map::room_tile::ROOM_TILE_IMAGES
                    .iter()
                    .enumerate()
                    .filter(|(_, (_, path))| {
                        crate::map::room_tile::room_tile_in_folder(path, folder)
                    })
                    .map(|(i, (name, path))| PaletteEntry {
                        action: PaletteAction::RoomTile(i),
                        label: name,
                        image: Some(path),
                        description: "Loseta de habitación. Un clic en el mapa la coloca desde su esquina superior izquierda; R gira 90º.",
                        shortcut: Some("G"),
                    }),
            );
            entries
        }
    }
}

pub fn is_palette_action_active(ed: &EditorState, action: PaletteAction) -> bool {
    if ed.selection_mode {
        return false;
    }
    match action {
        PaletteAction::Brush(Brush::Floor) => {
            !ed.entity_tool_active && ed.brush == Brush::Floor && ed.room_paint.is_none()
        }
        PaletteAction::Brush(brush) => !ed.entity_tool_active && ed.brush == brush,
        PaletteAction::Room(id) => {
            !ed.entity_tool_active && ed.brush == Brush::Floor && ed.room_paint == Some(id)
        }
        PaletteAction::SplitRoom => ed.room_split_tool && !ed.room_split_corridor,
        PaletteAction::SplitRoomCorridor => ed.room_split_tool && ed.room_split_corridor,
        PaletteAction::Hero(i) => ed.entity_tool_active && ed.tool == EntTool::Hero(i),
        PaletteAction::Monster(i) => ed.entity_tool_active && ed.tool == EntTool::Monster(i),
        PaletteAction::Furniture(i) => ed.entity_tool_active && ed.tool == EntTool::Furniture(i),
        PaletteAction::Overlay(i) => ed.entity_tool_active && ed.tool == EntTool::Overlay(i),
        PaletteAction::RoomTileFolder(i) => ed.room_tile_folder == Some(i),
        PaletteAction::RoomTilesRoot => false,
        PaletteAction::RoomTile(i) => ed.room_tile_choice == Some(i),
        PaletteAction::Eraser => ed.entity_tool_active && ed.tool == EntTool::Eraser,
    }
}

/// Aplica la pieza elegida en la paleta como herramienta activa.
pub fn apply_palette_action(ed: &mut EditorState, action: PaletteAction) {
    ed.selection_mode = false;
    ed.clear_selection();
    ed.room_paint = None;
    ed.room_split_tool = false;
    ed.room_split_corridor = false;
    ed.room_split_drag = None;
    ed.link_start = None;
    if !matches!(action, PaletteAction::Brush(Brush::TeleportB)) {
        ed.portal_start = None;
    }
    match action {
        PaletteAction::Brush(brush) => {
            ed.brush = brush;
            ed.entity_tool_active = false;
            ed.room_tile_choice = None;
            ed.rotation = 0;
            ed.palette_category = PaletteCategory::for_brush(brush);
            ed.status = format!("Brocha: {} · R gira 90º", brush.label());
        }
        PaletteAction::Room(id) => {
            ed.brush = Brush::Floor;
            ed.entity_tool_active = false;
            ed.room_paint = Some(id.min(35));
            ed.room_tile_choice = None;
            ed.rotation = 0;
            ed.palette_category = PaletteCategory::Rooms;
            let label = if id == 0 {
                "pasillo (sala 0)".to_string()
            } else {
                format!("sala {id}")
            };
            ed.status =
                format!("Suelo: pinta {label} · salas distintas se separan con línea negra");
        }
        PaletteAction::SplitRoom | PaletteAction::SplitRoomCorridor => {
            ed.brush = Brush::Floor;
            ed.entity_tool_active = false;
            ed.room_paint = None;
            ed.room_tile_choice = None;
            ed.rotation = 0;
            ed.room_split_tool = true;
            ed.room_split_corridor = matches!(action, PaletteAction::SplitRoomCorridor);
            ed.room_split_drag = None;
            ed.palette_category = PaletteCategory::Rooms;
            ed.status = if ed.room_split_corridor {
                "Dividir a pasillo: arrastra una zona o línea dentro de una loseta para convertirla en pasillo (sala 0). Los pasillos contiguos quedan conectados sin muro ni puerta.".to_string()
            } else {
                "Dividir loseta: arrastra un rectángulo sobre una zona o una línea de borde a borde para cortar la loseta en otra sala (ID). La imagen se conserva; pon una puerta en la línea divisoria.".to_string()
            };
        }
        PaletteAction::Hero(i) => {
            if let Some(arch) = HERO_ARCHETYPES.get(i) {
                ed.tool = EntTool::Hero(i);
                ed.entity_tool_active = true;
                ed.room_tile_choice = None;
                ed.rotation = 0;
                ed.palette_category = PaletteCategory::Heroes;
                ed.status = format!("Héroe: {}", arch.display);
            }
        }
        PaletteAction::Monster(i) => {
            if let Some((name, _)) = MONSTER_RACES.get(i) {
                ed.tool = EntTool::Monster(i);
                ed.entity_tool_active = true;
                ed.room_tile_choice = None;
                ed.rotation = 0;
                ed.palette_category = PaletteCategory::Monsters;
                ed.status = format!("Monstruo: {name}");
            }
        }
        PaletteAction::Furniture(i) => {
            if let Some((name, _)) = FURNITURE_KINDS.get(i) {
                ed.tool = EntTool::Furniture(i);
                ed.entity_tool_active = true;
                ed.room_tile_choice = None;
                ed.rotation = 0;
                let (fw, fh) = editor_furniture_base_size(name);
                ed.palette_category = PaletteCategory::Furniture;
                ed.status = format!("Mueble: {name} ({fw}x{fh}) · R rota 90º");
            }
        }
        PaletteAction::Overlay(i) => {
            if let Some((name, _, _)) = OVERLAY_KINDS.get(i) {
                ed.tool = EntTool::Overlay(i);
                ed.entity_tool_active = true;
                ed.room_tile_choice = None;
                ed.rotation = 0;
                let (fw, fh) = editor_furniture_base_size(name);
                ed.palette_category = if overlay_is_trap(name) {
                    PaletteCategory::Traps
                } else {
                    PaletteCategory::Overlays
                };
                ed.status = if overlay_is_trap(name) {
                    format!("Trampa: {name} ({fw}x{fh}) · R rota 90º")
                } else {
                    format!("Item: {name} ({fw}x{fh}) · R rota 90º")
                };
            }
        }
        PaletteAction::RoomTileFolder(i) => {
            if let Some(folder) = crate::map::room_tile::ROOM_TILE_FOLDERS.get(i) {
                ed.entity_tool_active = false;
                ed.palette_category = PaletteCategory::RoomTiles;
                ed.room_tile_folder = Some(i);
                ed.room_tile_choice = None;
                ed.palette_scroll = 0;
                ed.rotation = 0;
                ed.status = format!(
                    "Losetas — {}: elige una loseta de la carpeta; R gira 90º.",
                    folder.label
                );
            }
        }
        PaletteAction::RoomTilesRoot => {
            ed.entity_tool_active = false;
            ed.palette_category = PaletteCategory::RoomTiles;
            ed.room_tile_folder = None;
            ed.room_tile_choice = None;
            ed.palette_scroll = 0;
            ed.rotation = 0;
            ed.status = "Losetas: elige una carpeta.".to_string();
        }
        PaletteAction::RoomTile(i) => {
            if let Some((name, path)) = crate::map::room_tile::ROOM_TILE_IMAGES.get(i) {
                ed.entity_tool_active = false;
                ed.room_tile_choice = Some(i);
                ed.rotation = 0;
                ed.palette_category = PaletteCategory::RoomTiles;
                if let Some(folder) = (0..crate::map::room_tile::ROOM_TILE_FOLDERS.len())
                    .find(|folder| crate::map::room_tile::room_tile_in_folder(path, *folder))
                {
                    ed.room_tile_folder = Some(folder);
                }
                let (w, h) = crate::map::room_tile::room_tile_size(name).unwrap_or((1, 1));
                ed.status =
                    format!("Loseta {name} ({w}x{h}): clic en el mapa para colocarla; R gira 90º");
            }
        }
        PaletteAction::Eraser => {
            ed.tool = EntTool::Eraser;
            ed.entity_tool_active = true;
            ed.room_tile_choice = None;
            ed.rotation = 0;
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
    if ed.step == EditorStep::Paint && ed.selection_mode {
        return PieceInfo {
            label: "Seleccionar".to_string(),
            description: "Modo selección: haz clic en un objeto del mapa para elegirlo y arrastra para moverlo. R lo gira, Supr/Retroceso lo borra y el clic derecho deselecciona.".to_string(),
            image: Some("images/Editor/pal_seleccion.png"),
            hint: Some("Estado por defecto del editor · elige una pieza en la paleta para pintar".to_string()),
        };
    }
    if category == PaletteCategory::RoomTiles {
        if let Some((name, path)) = ed
            .room_tile_choice
            .and_then(|i| crate::map::room_tile::ROOM_TILE_IMAGES.get(i))
        {
            let (bw, bh) = crate::map::room_tile::room_tile_size(name).unwrap_or((1, 1));
            let (w, h) = crate::map::room_tile::rotated_room_tile_footprint(bw, bh, ed.rotation);
            return PieceInfo {
                label: name.replace('_', " "),
                description: "Loseta de habitación: un clic la coloca con la casilla clicada como esquina superior izquierda (se ajusta si toca el borde). R gira 90º; G también la coloca y Ctrl+G la quita.".to_string(),
                image: Some(path),
                hint: Some(format!("Huella {w}x{h} · giro {}º · Tecla G", ed.rotation)),
            };
        }
        if let Some(folder_idx) = ed.room_tile_folder
            && let Some(folder) = crate::map::room_tile::ROOM_TILE_FOLDERS.get(folder_idx)
        {
            let count = crate::map::room_tile::ROOM_TILE_IMAGES
                .iter()
                .filter(|(_, path)| crate::map::room_tile::room_tile_in_folder(path, folder_idx))
                .count();
            return PieceInfo {
                label: format!("Carpeta {}", folder.label),
                description:
                    "Elige una loseta de esta carpeta y haz un clic en el mapa para colocarla ocupando su huella completa; R gira 90º. Usa «Volver a carpetas» para cambiar de carpeta."
                        .to_string(),
                image: Some(folder.icon),
                hint: Some(format!("{count} losetas en la carpeta · Tecla G")),
            };
        }
        return PieceInfo {
            label: "Losetas de habitación".to_string(),
            description:
                "Elige una carpeta (Base, Descent_2_Tiles, Dun, Loke_Maps o Module_Tiles), entra y elige una loseta; un clic en el mapa la coloca ocupando su huella completa; R gira 90º."
                    .to_string(),
            image: crate::map::room_tile::ROOM_TILE_IMAGES
                .first()
                .map(|(_, path)| *path),
            hint: Some(format!(
                "{} carpetas · {} losetas disponibles",
                crate::map::room_tile::ROOM_TILE_FOLDERS.len(),
                crate::map::room_tile::ROOM_TILE_IMAGES.len()
            )),
        };
    }
    if ed.step == EditorStep::Paint && !ed.entity_tool_active && ed.room_split_tool {
        if ed.room_split_corridor {
            return PieceInfo {
                label: "Dividir a pasillo (sala 0)".to_string(),
                description: "Dibuja un rectángulo o una línea recta de borde a borde dentro de una loseta para convertir esa zona en pasillo (sala 0). El arte de la loseta se conserva y los pasillos contiguos quedan conectados sin muro ni puerta: ideal para bordear el exterior de una iglesia o edificio y que el héroe explore libremente.".to_string(),
                image: Some("images/Tiles/Church_room.png"),
                hint: Some("Arrastra con el ratón · Esc o D para salir".to_string()),
            };
        }
        return PieceInfo {
            label: "Dividir loseta".to_string(),
            description: "Dibuja un rectángulo sobre la zona que quieres convertir en otra sala, o una línea recta de borde a borde para cortar la loseta en dos mitades (la más pequeña recibe el ID nuevo). La imagen se conserva en toda la loseta. Entre salas distintas se dibuja el muro de borde automático: coloca una puerta (tecla 3) en la línea divisoria para conectarlas. Así una loseta grande puede contener varias habitaciones con visión y activación separadas. Usa «Dividir a pasillo» si quieres que la zona sea pasillo exterior sin puertas.".to_string(),
            image: Some("images/Tiles/Church_room.png"),
            hint: Some("Arrastra con el ratón · Esc o D para salir".to_string()),
        };
    }
    if ed.step == EditorStep::Paint
        && !ed.entity_tool_active
        && ed.brush == Brush::Floor
        && let Some(id) = ed.room_paint
    {
        let label = if id == 0 {
            "Pasillo (sala 0)".to_string()
        } else {
            format!("Pintar sala {id}")
        };
        return PieceInfo {
            label,
            description: "Pinta Suelo asignado exactamente a ese número de sala. Dos salas contiguas con distinto número se separan automáticamente por una línea negra (aunque no uses [BASE]). Con 0 pintas pasillo.".to_string(),
            image: Some("images/Tiles/floor_yellow.png"),
            hint: Some("Tecla 2: vuelve al Suelo automático".to_string()),
        };
    }
    if ed.step == EditorStep::Paint && !ed.entity_tool_active {
        let shortcut = ed.brush.shortcut();
        let mut hint = if shortcut.is_empty() {
            format!("R: girar / orientar · {}º", ed.rotation)
        } else {
            format!("Tecla {shortcut}")
        };
        if ed.brush.edge_dir().is_some() {
            let base = ed.brush.edge_dir().unwrap_or(0);
            let side = (base + (ed.rotation / 90) as u8) % 4;
            hint = format!(
                "Borde {} · giro {}º · R rota",
                edge_side_label(side),
                ed.rotation
            );
        } else if matches!(ed.brush, Brush::IceTunnel | Brush::Trapdoor) {
            hint = "Dos clics para enlazar las casillas".to_string();
        }
        return PieceInfo {
            label: ed.brush.label().to_string(),
            description: ed.brush.description().to_string(),
            image: Some(ed.brush.icon()),
            hint: Some(hint),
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
                let (bw, bh) = editor_furniture_base_size(name);
                let (fw, fh) = rotated_footprint(bw, bh, ed.rotation);
                PieceInfo {
                    label: (*name).to_string(),
                    description: if name.to_lowercase().contains("estatua maldita") {
                        "Estatua maldita: al terminar un Héroe su turno en esta sala tira 1 Dado Rojo; con 1-3 pierde 1 Punto Corporal. Clic en una colocada la elige; arrastra para mover, R gira 90º y Supr la borra.".to_string()
                    } else if name.to_lowercase().contains("ofrenda") {
                        "Estatua de ofrenda: mueble decorativo sin efecto. Bloquea el paso y la visión. Clic en una colocada la elige; arrastra para mover, R gira 90º y Supr la borra.".to_string()
                    } else {
                        "Mueble sólido: ocupa su huella y bloquea el paso. Clic en uno colocado lo elige; arrastra para mover, R gira 90º y Supr lo borra.".to_string()
                    },
                    image: furniture_icon(name),
                    hint: Some(format!(
                        "Huella {fw}x{fh} · giro {}º · Tecla F",
                        ed.rotation
                    )),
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
                let (bw, bh) = editor_furniture_base_size(name);
                let (fw, fh) = rotated_footprint(bw, bh, ed.rotation);
                PieceInfo {
                    label: (*name).to_string(),
                    description: if overlay_is_trap(name) {
                        "Trampa sobre el suelo: no bloquea el paso. Clic en una colocada la elige; arrastra para mover, R gira 90º y Supr la borra.".to_string()
                    } else if *vision {
                        "Item sobre el suelo: bloquea la visión pero no el paso. Clic en uno colocado lo elige; arrastra para mover, R gira 90º y Supr lo borra.".to_string()
                    } else {
                        "Item sobre el suelo: no bloquea el paso. Clic en uno colocado lo elige; arrastra para mover, R gira 90º y Supr lo borra.".to_string()
                    },
                    image: furniture_icon(name),
                    hint: Some(format!(
                        "Huella {fw}x{fh} · giro {}º · bloquea visión: {} · Tecla O",
                        ed.rotation,
                        if *vision { "sí" } else { "no" }
                    )),
                }
            } else {
                PieceInfo {
                    label: "Item".to_string(),
                    description: "Elige un item en la paleta.".to_string(),
                    image: None,
                    hint: None,
                }
            }
        }
        EntTool::Eraser => PieceInfo {
            label: "Borrar".to_string(),
            description: "Borra héroes, monstruos, muebles, capas, trampas y fosos de la casilla. También puedes seleccionar un elemento, arrastrarlo, girarlo con R y borrarlo con Supr.".to_string(),
            image: token_icon('X'),
            hint: Some("Tecla X".to_string()),
        },
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorStep {
    Size,
    Campaign,
    Paint,
    Effects,
    Treasures,
    Mission,
    Logic,
    Save,
}

#[derive(Clone)]
struct EditorHistory {
    tiles: Vec<Tile>,
    tile_rotations: HashMap<(i32, i32), u16>,
    room_ids: Vec<Vec<u32>>,
    doors: Vec<crate::map::map::DoorEdge>,
    tunnels: Vec<crate::map::map::TunnelLink>,
    trapdoors: Vec<crate::map::map::TrapdoorLink>,
    entries: Vec<(i32, i32)>,
    exit: Option<(i32, i32)>,
    exit_requires: crate::map::ExitRequirement,
    locks: Vec<crate::map::map::MapLock>,
    teleports: Vec<(u8, i32, i32)>,
    portals: Vec<crate::map::PortalLink>,
    mine_gold: Option<(u32, u32)>,
    heroes: Vec<EditorHero>,
    monsters: Vec<EditorMonster>,
    furniture: Vec<EditorFurniture>,
    furniture_rotations: HashMap<(i32, i32), u16>,
    furniture_footprints: HashMap<(i32, i32), (u32, u32)>,
    furniture_extras: HashMap<(i32, i32), String>,
    furniture_explicit_rotation: HashSet<(i32, i32)>,
    hero_extras: HashMap<(i32, i32, String), String>,
    monster_meta: HashMap<(i32, i32, String), MonsterMeta>,
    effects: Vec<MissionEffect>,
    room_tiles: Vec<crate::map::RoomTile>,
    treasures: Vec<SpecialTreasure>,
    mission_title: String,
    mission_description: String,
    mission_objective: String,
    mission_notes: String,
    darkness_radius: Option<u32>,
    darkness_rooms: Vec<u32>,
    darkness_scope: crate::map::DarknessScope,
    darkness_areas: Vec<(i32, i32)>,
    darkness_attack_penalty: Vec<u8>,
    no_shop: bool,
    wandering: Vec<String>,
    exit_suffix: String,
    extra_sections: Vec<String>,
    extra_entity_lines: Vec<String>,
    trap_undetectable: HashSet<(i32, i32)>,
    trap_slides: HashMap<(i32, i32), (i32, i32)>,
}

#[derive(Clone)]
struct EffectEdit {
    /// 0 = id, 1 = mensaje principal, 2 = valor de condición, 3 = valor de acción.
    field: u8,
    buffer: String,
    /// Posición del cursor en caracteres (0 = inicio, len = final).
    cursor: usize,
    effect_index: usize,
    target_index: usize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum EffectEditHold {
    Left,
    Right,
    Backspace,
    Delete,
}

/// Qué elemento está esperando que el jugador elija una casilla en el mapa.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EffectCellPick {
    Trigger {
        effect_index: usize,
    },
    Action {
        effect_index: usize,
        action_index: usize,
    },
}

impl EffectCellPick {
    fn effect_index(self) -> usize {
        match self {
            Self::Trigger { effect_index } | Self::Action { effect_index, .. } => effect_index,
        }
    }
}

/// Monstruo ya colocado en el mapa durante la edición de una acción `spawn`.
#[derive(Clone, Debug, PartialEq, Eq)]
struct SpawnPlacement {
    race: String,
    x: i32,
    y: i32,
    room: u32,
}

/// Tipo y cantidad pedidos dentro de una invocación (p. ej. 2 Esqueletos).
#[derive(Clone, Debug, PartialEq, Eq)]
struct SpawnGroup {
    race: String,
    count: u32,
}

/// Borrador de una acción de invocación: permite elegir varios tipos de
/// monstruo con su cantidad y colocarlos uno a uno con clics en el tablero.
/// Al confirmar se convierte en una o varias acciones `EffectAction::Spawn`.
#[derive(Clone)]
struct SpawnEdit {
    effect_index: usize,
    /// Acción `Spawn` existente que se está editando, o `None` si es nueva.
    action_index: Option<usize>,
    groups: Vec<SpawnGroup>,
    active_group: usize,
    placements: Vec<SpawnPlacement>,
}

impl SpawnEdit {
    fn active_group(&self) -> Option<&SpawnGroup> {
        self.groups.get(self.active_group)
    }

    fn active_group_mut(&mut self) -> Option<&mut SpawnGroup> {
        self.groups.get_mut(self.active_group)
    }

    fn total_target(&self) -> u32 {
        self.groups.iter().map(|g| g.count).sum()
    }

    fn placed_for_race(&self, race: &str) -> usize {
        self.placements
            .iter()
            .filter(|p| p.race.eq_ignore_ascii_case(race))
            .count()
    }

    fn remaining_for_group(&self, group: &SpawnGroup) -> u32 {
        group
            .count
            .saturating_sub(self.placed_for_race(&group.race) as u32)
    }

    fn next_group_with_room(&self, from: usize) -> Option<usize> {
        (0..self.groups.len())
            .map(|offset| (from + offset) % self.groups.len())
            .find(|&i| self.remaining_for_group(&self.groups[i]) > 0)
    }
}

#[derive(Clone)]
struct TreasureEdit {
    /// 1 = sala, 2 = etiqueta, 4 = valor principal, 5 = opción extra.
    field: u8,
    buffer: String,
}

#[derive(Clone)]
struct MissionEdit {
    /// 0 = título, 1 = descripción, 2 = objetivo, 3 = notas.
    field: u8,
    buffer: String,
}

#[derive(Clone)]
struct CampaignEdit {
    /// 0 = carpeta, 1 = título, 2 = descripción, 3 = historia,
    /// 4 = reglas nuevas, 5 = notas, 6 = cartas nuevas.
    field: u8,
    buffer: String,
}

#[derive(Clone)]
struct LogicEdit {
    /// 0 = texto del objetivo, 1 = objeto/llave de salida, 2 = llave actual.
    field: u8,
    buffer: String,
}

#[derive(Clone)]
struct SizeEdit {
    /// 0 = ancho, 1 = alto.
    field: u8,
    buffer: String,
}

#[derive(Debug, Clone, Copy)]
pub struct EditorLayers {
    pub terrain: bool,
    pub furniture: bool,
    pub overlays: bool,
    pub heroes: bool,
    pub monsters: bool,
    pub traps: bool,
    pub rooms: bool,
    pub labels: bool,
    pub effects: bool,
    pub diagnostics: bool,
    pub footprints: bool,
}

impl Default for EditorLayers {
    fn default() -> Self {
        Self {
            terrain: true,
            furniture: true,
            overlays: true,
            heroes: true,
            monsters: true,
            traps: true,
            rooms: true,
            labels: true,
            effects: true,
            diagnostics: true,
            footprints: false,
        }
    }
}

#[derive(Clone)]
pub struct EditorState {
    pub width: usize,
    pub height: usize,
    pub tiles: Vec<Tile>,
    /// Sala lógica actual de cada casilla (0 = pasillo/sin sala). Se carga
    /// de la plantilla y se conserva al editar para que `[BASE]` mantenga las
    /// letras originales de cada habitación.
    pub room_ids: Vec<Vec<u32>>,
    pub doors: Vec<crate::map::map::DoorEdge>,
    /// Túneles de hielo enlazados de dos en dos (`[TUNNEL]`).
    pub tunnels: Vec<crate::map::map::TunnelLink>,
    /// Trampillas de madera enlazadas de dos en dos (`[TRAPDOOR]`).
    pub trapdoors: Vec<crate::map::map::TrapdoorLink>,
    /// Primera casilla elegida al crear un túnel/trampilla de dos clics.
    link_start: Option<(i32, i32)>,
    pub teleports: Vec<(u8, i32, i32)>,
    /// Portales A → B de un solo sentido (sección [PORTAL]).
    pub portals: Vec<crate::map::PortalLink>,
    /// Casilla A pendiente de emparejar con una B.
    portal_start: Option<(i32, i32)>,
    pub mine_gold: Option<(u32, u32)>,
    undo: Vec<EditorHistory>,
    redo: Vec<EditorHistory>,
    pub heroes: Vec<EditorHero>,
    pub monsters: Vec<EditorMonster>,
    pub furniture: Vec<EditorFurniture>,
    furniture_rotations: HashMap<(i32, i32), u16>,
    /// Huella base (sin rotar) de muebles cargados con tamaño propio.
    furniture_footprints: HashMap<(i32, i32), (u32, u32)>,
    /// Opciones extra de muebles cargados (trampas, engendros, botín...).
    furniture_extras: HashMap<(i32, i32), String>,
    /// Muebles con `giro=` explícito (aunque sea 0).
    furniture_explicit_rotation: HashSet<(i32, i32)>,
    /// Campos extra de héroes cargados (arma, hechizos...).
    hero_extras: HashMap<(i32, i32, String), String>,
    /// Tipo/clase/opciones de monstruos cargados (Enemy/Ally/Npc, overrides).
    monster_meta: HashMap<(i32, i32, String), MonsterMeta>,
    /// Monstruos errantes de la misión (línea `Wandering`).
    wandering: Vec<String>,
    /// Campos extra de la sección `[EXIT]` (p. ej. `requiere=kill_all`).
    exit_suffix: String,
    /// Secciones no editables por el editor que se conservan tal cual.
    extra_sections: Vec<String>,
    /// Directivas especiales de `[ENTITIES]` (tesoros, objetos, etc.).
    extra_entity_lines: Vec<String>,
    /// Metadatos de `[TRAPS]` que no viven en el tile: trampas indetectables y
    /// destino de las trampas de deslizamiento.
    trap_undetectable: HashSet<(i32, i32)>,
    trap_slides: HashMap<(i32, i32), (i32, i32)>,
    pub entries: Vec<(i32, i32)>,
    pub exit: Option<(i32, i32)>,
    /// Tipo de contenido a crear al guardar.
    pub kind: EditorKind,
    /// Número de misión dentro de la carpeta de campaña (1..99).
    pub mission_slot: u32,
    /// Ruta exacta de la misión cargada para editar. Si existe, guardar
    /// sobrescribe siempre ese mismo archivo (no crea otro).
    loaded_path: Option<String>,
    /// Se cargó el tablero común y se guardará como [BASE] + máscara.
    pub use_base: bool,
    base_path: Option<String>,
    base_tiles: Option<Vec<Tile>>,
    base_rooms: Option<Vec<Vec<u32>>>,
    pub brush: Brush,
    pub tool: EntTool,
    /// true = la paleta activa coloca entidades/items con `tool`; false = pinta
    /// terreno/puertas/trampas/salas/losetas con `brush`.
    pub entity_tool_active: bool,
    pub step: EditorStep,
    /// Categoría visible en la paleta lateral.
    pub palette_category: PaletteCategory,
    /// Primera fila visible de la cuadrícula de la paleta.
    pub palette_scroll: usize,
    /// Loseta de habitación elegida en la paleta (si hay alguna).
    pub room_tile_choice: Option<usize>,
    /// Carpeta de losetas abierta en la paleta; `None` = cuadrícula de carpetas.
    pub room_tile_folder: Option<usize>,
    /// Si es Some(id), el pincel Suelo pinta esa sala exacta (0 = pasillo)
    /// en lugar de heredar/crear sala automáticamente.
    room_paint: Option<u32>,
    /// Orientación activa en grados (0, 90, 180, 270) para la pieza a colocar.
    pub rotation: u16,
    /// Edición numérica de ancho/alto en la pestaña Tamaño.
    size_edit: Option<SizeEdit>,
    /// Giros guardados por casilla para escaleras/trampas/fosos/etc.
    tile_rotations: HashMap<(i32, i32), u16>,
    pub name: String,
    /// Título visible de la misión (`# Misión - Título`).
    pub mission_title: String,
    /// Introducción / descripción (`[MISSION]`).
    pub mission_description: String,
    /// Objetivo siempre visible (`[OBJECTIVE]`).
    pub mission_objective: String,
    /// Notas de la misión (`[NOTES]`).
    pub mission_notes: String,
    /// Niebla/oscuridad: radio de visión (None = sin límite).
    pub darkness_radius: Option<u32>,
    /// Salas concretas donde aplica la niebla (si está vacío manda `scope`).
    pub darkness_rooms: Vec<u32>,
    /// Ámbito de la niebla: salas, pasillos o ambos.
    pub darkness_scope: crate::map::DarknessScope,
    /// Áreas concretas elegidas en el mapa (una casilla por sala/pasillo).
    pub darkness_areas: Vec<(i32, i32)>,
    /// Modo de selección de áreas de niebla en el mapa.
    pub darkness_area_pick: bool,
    /// Penalización de ataque a ciegas (se conserva de mapas existentes).
    pub darkness_attack_penalty: Vec<u8>,
    pub mission_field: usize,
    mission_edit: Option<MissionEdit>,
    /// Cerraduras con llave (`[LOCK]`).
    pub locks: Vec<crate::map::map::MapLock>,
    /// Requisito de la salida (`[EXIT] ... requiere=...`).
    pub exit_requires: crate::map::ExitRequirement,
    /// Llave u objeto de misión actual para asignar desde la pestaña Lógica.
    pub mission_key: String,
    pub logic_field: usize,
    logic_edit: Option<LogicEdit>,
    /// Metadatos de campaña (`maps/<clave>/campana.txt`).
    pub campaign_title: String,
    pub campaign_description: String,
    pub campaign_story: String,
    pub campaign_rules: String,
    pub campaign_notes: String,
    pub campaign_new_cards: String,
    pub campaign_field: usize,
    campaign_edit: Option<CampaignEdit>,
    /// Si la carpeta se genera automáticamente desde el título.
    campaign_name_auto: bool,
    /// Si al guardar se debe escribir/actualizar `campana.txt`.
    campaign_meta_owned: bool,
    pub no_shop: bool,
    pub effects: Vec<MissionEffect>,
    pub room_tiles: Vec<crate::map::RoomTile>,
    /// Tesoros especiales de misión (`Treasure`, `Scroll`, `Weapon`, ...).
    pub treasures: Vec<SpecialTreasure>,
    pub treasure_index: usize,
    treasure_edit: Option<TreasureEdit>,
    pub effect_index: usize,
    /// La tarjeta especial de Oscuridad (DARKNESS) está seleccionada.
    effect_darkness_selected: bool,
    effect_edit: Option<EffectEdit>,
    /// Efecto/casilla que se está eligiendo con un clic en el mapa.
    effect_cell_pick: Option<EffectCellPick>,
    effect_edit_hold: Option<EffectEditHold>,
    effect_edit_hold_since: f64,
    effect_edit_repeat_at: f64,
    effect_req_scroll: usize,
    effect_act_scroll: usize,
    /// Edición interactiva de una acción `spawn` (colocar monstruos en el mapa).
    spawn_edit: Option<SpawnEdit>,
    /// Elemento colocado actualmente seleccionado.
    selection: Option<EditorSelection>,
    /// Arrastre en curso del elemento seleccionado.
    drag: Option<DragState>,
    /// Selector modal (catálogos de tesoros, trampas, etc.).
    selector: Option<SelectorState>,
    selector_hold_dir: i8,
    selector_hold_since: f64,
    selector_repeat_at: f64,
    /// Diálogo de entrada/carga de misiones guardadas.
    load_open: bool,
    /// `true` = submenú inicial (crear campaña/misión/editar); `false` = lista para editar.
    load_menu: bool,
    load_files: Vec<String>,
    /// Carpetas navegadas dentro de `maps/` (vacío = raíz `maps/`).
    load_dir: Vec<String>,
    load_index: usize,
    load_scroll: usize,
    load_hold_dir: i8,
    load_hold_since: f64,
    load_repeat_at: f64,
    /// Ruta de misión pendiente de confirmar con un segundo Supr.
    load_delete_pending: Option<String>,
    /// Zoom y desplazamiento del tablero (rueda y clic central).
    pub zoom: f32,
    pub pan: (f32, f32),
    pan_drag_last: Option<(f32, f32)>,
    /// Capas visuales activas en el tablero.
    pub layers: EditorLayers,
    /// Herramienta activa para dividir una loseta de habitación en varias salas.
    room_split_tool: bool,
    /// Modo de división: true convierte la zona elegida en pasillo (sala 0)
    /// en vez de crear una sala nueva.
    room_split_corridor: bool,
    /// Modo Seleccionar (por defecto al abrir el editor): sin brocha activa,
    /// el cursor es un cuadrado para elegir/mover objetos con clic izquierdo
    /// y clic derecho deselecciona.
    pub selection_mode: bool,
    /// Arrastre en curso de la herramienta Dividir loseta: (inicio, casilla actual).
    room_split_drag: Option<((i32, i32), (i32, i32))>,
    /// Sala seleccionada para el inspector (clic derecho en vacío).
    pub selected_room: Option<u32>,
    /// Ancho configurable del panel lateral (barra divisoria arrastrable).
    pub panel_w: f32,
    panel_dragging: bool,
    /// Rectángulos clicables del informe de Revisión (coordenada a la que saltar).
    review_links: Vec<(macroquad::prelude::Rect, i32, i32)>,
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
            room_ids: vec![vec![0u32; width]; height],
            doors: Vec::new(),
            tunnels: Vec::new(),
            trapdoors: Vec::new(),
            link_start: None,
            teleports: Vec::new(),
            portals: Vec::new(),
            portal_start: None,
            mine_gold: None,
            undo: Vec::new(),
            redo: Vec::new(),
            heroes: Vec::new(),
            monsters: Vec::new(),
            furniture: Vec::new(),
            furniture_rotations: HashMap::new(),
            furniture_footprints: HashMap::new(),
            furniture_extras: HashMap::new(),
            furniture_explicit_rotation: HashSet::new(),
            hero_extras: HashMap::new(),
            monster_meta: HashMap::new(),
            wandering: vec!["Goblin".to_string()],
            exit_suffix: String::new(),
            extra_sections: Vec::new(),
            extra_entity_lines: Vec::new(),
            trap_undetectable: HashSet::new(),
            trap_slides: HashMap::new(),
            entries: Vec::new(),
            exit: None,
            kind: EditorKind::Mission,
            mission_slot: 1,
            loaded_path: None,
            use_base: false,
            base_path: None,
            base_tiles: None,
            base_rooms: None,
            brush: Brush::Floor,
            tool: EntTool::Hero(0),
            entity_tool_active: false,
            step: EditorStep::Size,
            palette_category: PaletteCategory::Terrain,
            palette_scroll: 0,
            room_tile_choice: None,
            room_tile_folder: None,
            room_paint: None,
            room_split_tool: false,
            room_split_corridor: false,
            selection_mode: false,
            room_split_drag: None,
            rotation: 0,
            size_edit: None,
            tile_rotations: HashMap::new(),
            name: "mision_custom".to_string(),
            mission_title: String::new(),
            mission_description: String::new(),
            mission_objective: String::new(),
            mission_notes: String::new(),
            darkness_radius: None,
            darkness_rooms: Vec::new(),
            darkness_scope: crate::map::DarknessScope::All,
            darkness_areas: Vec::new(),
            darkness_area_pick: false,
            darkness_attack_penalty: Vec::new(),
            mission_field: 0,
            mission_edit: None,
            locks: Vec::new(),
            exit_requires: crate::map::ExitRequirement::Free,
            mission_key: "Llave de la misión".to_string(),
            logic_field: 0,
            logic_edit: None,
            campaign_title: String::new(),
            campaign_description: String::new(),
            campaign_story: String::new(),
            campaign_rules: String::new(),
            campaign_notes: String::new(),
            campaign_new_cards: String::new(),
            campaign_field: 0,
            campaign_edit: None,
            campaign_name_auto: false,
            campaign_meta_owned: false,
            no_shop: false,
            effects: Vec::new(),
            room_tiles: Vec::new(),
            treasures: Vec::new(),
            treasure_index: 0,
            treasure_edit: None,
            effect_index: 0,
            effect_darkness_selected: false,
            effect_edit: None,
            effect_cell_pick: None,
            effect_edit_hold: None,
            effect_edit_hold_since: 0.0,
            effect_edit_repeat_at: 0.0,
            effect_req_scroll: 0,
            effect_act_scroll: 0,
            spawn_edit: None,
            selection: None,
            drag: None,
            selector: None,
            selector_hold_dir: 0,
            selector_hold_since: 0.0,
            selector_repeat_at: 0.0,
            load_open: false,
            load_menu: false,
            load_files: Vec::new(),
            load_dir: Vec::new(),
            load_index: 0,
            load_scroll: 0,
            load_hold_dir: 0,
            load_hold_since: 0.0,
            load_repeat_at: 0.0,
            load_delete_pending: None,
            zoom: 1.0,
            pan: (0.0, 0.0),
            pan_drag_last: None,
            layers: EditorLayers::default(),
            selected_room: None,
            panel_w: PANEL_W,
            panel_dragging: false,
            review_links: Vec::new(),
            status: "Flechas/IzqDer: tamaño. Enter: pintar.".to_string(),
        }
    }

    /// Entrada desde el menú principal: abre el submenú para crear campaña,
    /// crear misión o editar una misión guardada.
    pub fn new_editor() -> Self {
        let mut ed = Self::new();
        ed.selection_mode = true;
        ed.open_entry_menu();
        ed
    }

    /// Carga el tablero común como punto de partida. El autor puede borrar
    /// las salas/pasillos que no use y guardar la misión.
    pub fn load_common_board(&mut self) -> Result<(), String> {
        self.load_template("maps/templates/board.txt")
    }

    /// Carga una plantilla de tablero (`maps/templates/*.txt`).
    /// Cambia el tamaño del mapa conservando la parte que cabe en la
    /// esquina superior izquierda y rellenando el resto con muro. Las
    /// entidades/muebles que queden fuera se descartan. Invalida [BASE].
    pub fn resize_map(&mut self, width: usize, height: usize) -> bool {
        let new_w = width.clamp(MIN_MAP_W, MAX_MAP_W);
        let new_h = height.clamp(MIN_MAP_H, MAX_MAP_H);
        if new_w == self.width && new_h == self.height {
            return false;
        }
        let old_w = self.width;
        let old_h = self.height;
        let old_tiles = self.tiles.clone();
        let old_rooms = self.room_ids.clone();
        self.width = new_w;
        self.height = new_h;
        self.tiles = vec![Tile::Wall; new_w * new_h];
        self.room_ids = vec![vec![0u32; new_w]; new_h];
        for y in 0..old_h.min(new_h) {
            for x in 0..old_w.min(new_w) {
                self.tiles[y * new_w + x] = old_tiles[y * old_w + x];
                self.room_ids[y][x] = old_rooms[y][x];
            }
        }
        self.tile_rotations
            .retain(|&(x, y), _| x >= 0 && y >= 0 && (x as usize) < new_w && (y as usize) < new_h);
        self.heroes
            .retain(|h| h.x >= 0 && h.y >= 0 && (h.x as usize) < new_w && (h.y as usize) < new_h);
        self.monsters
            .retain(|m| m.x >= 0 && m.y >= 0 && (m.x as usize) < new_w && (m.y as usize) < new_h);
        self.hero_extras.retain(|&(x, y, _), _| {
            x >= 0 && y >= 0 && (x as usize) < new_w && (y as usize) < new_h
        });
        self.monster_meta.retain(|&(x, y, _), _| {
            x >= 0 && y >= 0 && (x as usize) < new_w && (y as usize) < new_h
        });
        let furniture_keep: Vec<bool> = self
            .furniture
            .iter()
            .map(|f| {
                let (bw, bh) = self.base_footprint(f);
                let (w, h) = rotated_footprint(bw, bh, self.furniture_rotation_at(f.x, f.y));
                f.x >= 0
                    && f.y >= 0
                    && f.x + w as i32 <= new_w as i32
                    && f.y + h as i32 <= new_h as i32
            })
            .collect();
        let mut furniture_i = 0usize;
        self.furniture.retain(|_| {
            let keep = furniture_keep[furniture_i];
            furniture_i += 1;
            keep
        });
        let kept_anchors: HashSet<(i32, i32)> = self.furniture.iter().map(|f| (f.x, f.y)).collect();
        self.furniture_rotations
            .retain(|p, _| kept_anchors.contains(p));
        self.furniture_footprints
            .retain(|p, _| kept_anchors.contains(p));
        self.furniture_extras
            .retain(|p, _| kept_anchors.contains(p));
        self.furniture_explicit_rotation
            .retain(|p| kept_anchors.contains(p));
        self.doors.retain(|d| {
            let (nx, ny) = if d.dir == 0 {
                (d.x + 1, d.y)
            } else {
                (d.x, d.y + 1)
            };
            d.x >= 0
                && d.y >= 0
                && (d.x as usize) < new_w
                && (d.y as usize) < new_h
                && nx >= 0
                && ny >= 0
                && (nx as usize) < new_w
                && (ny as usize) < new_h
        });
        self.tunnels.retain(|t| {
            t.ax >= 0
                && t.ay >= 0
                && t.bx >= 0
                && t.by >= 0
                && (t.ax as usize) < new_w
                && (t.ay as usize) < new_h
                && (t.bx as usize) < new_w
                && (t.by as usize) < new_h
        });
        self.trapdoors.retain(|t| {
            t.ax >= 0
                && t.ay >= 0
                && t.bx >= 0
                && t.by >= 0
                && (t.ax as usize) < new_w
                && (t.ay as usize) < new_h
                && (t.bx as usize) < new_w
                && (t.by as usize) < new_h
        });
        self.link_start = None;
        self.entries
            .retain(|&(x, y)| x >= 0 && y >= 0 && (x as usize) < new_w && (y as usize) < new_h);
        self.teleports
            .retain(|&(_, x, y)| x >= 0 && y >= 0 && (x as usize) < new_w && (y as usize) < new_h);
        self.portals.retain(|p| {
            let inside =
                |x: i32, y: i32| x >= 0 && y >= 0 && (x as usize) < new_w && (y as usize) < new_h;
            inside(p.ax, p.ay) && inside(p.bx, p.by)
        });
        self.portal_start = None;
        if self
            .exit
            .is_some_and(|(x, y)| x < 0 || y < 0 || (x as usize) >= new_w || (y as usize) >= new_h)
        {
            self.exit = None;
            self.exit_suffix.clear();
        }
        let room_tile_keep: Vec<bool> = self
            .room_tiles
            .iter()
            .map(|rt| {
                let (x, y, w, h) = self.room_tile_rect(rt);
                x >= 0 && y >= 0 && x + w as i32 <= new_w as i32 && y + h as i32 <= new_h as i32
            })
            .collect();
        let mut room_tile_i = 0usize;
        self.room_tiles.retain(|_| {
            let keep = room_tile_keep[room_tile_i];
            room_tile_i += 1;
            keep
        });
        self.base_path = None;
        self.base_tiles = None;
        self.base_rooms = None;
        self.use_base = false;
        self.selection = None;
        self.drag = None;
        self.undo.clear();
        self.redo.clear();
        self.status = format!("Tamaño del mapa: {new_w} × {new_h} casillas.");
        true
    }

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
        self.base_rooms = Some(rooms.clone());
        self.base_path = Some(path.to_string());
        self.use_base = true;
        self.width = width;
        self.height = height;
        self.tiles = tiles;
        self.tile_rotations.clear();
        self.room_ids = rooms;
        self.doors.clear();
        self.tunnels.clear();
        self.trapdoors.clear();
        self.link_start = None;
        self.teleports.clear();
        self.portals.clear();
        self.portal_start = None;
        self.mine_gold = None;
        self.heroes.clear();
        self.monsters.clear();
        self.furniture.clear();
        self.furniture_rotations.clear();
        self.furniture_footprints.clear();
        self.furniture_extras.clear();
        self.furniture_explicit_rotation.clear();
        self.hero_extras.clear();
        self.monster_meta.clear();
        self.wandering = vec!["Goblin".to_string()];
        self.exit_suffix.clear();
        self.extra_sections.clear();
        self.extra_entity_lines.clear();
        self.trap_undetectable.clear();
        self.trap_slides.clear();
        self.entries.clear();
        self.exit = None;
        self.no_shop = false;
        self.effects.clear();
        self.room_tiles.clear();
        self.treasures.clear();
        self.treasure_index = 0;
        self.treasure_edit = None;
        self.mission_title.clear();
        self.mission_description.clear();
        self.mission_objective.clear();
        self.mission_notes.clear();
        self.darkness_radius = None;
        self.darkness_rooms.clear();
        self.darkness_scope = crate::map::DarknessScope::All;
        self.darkness_areas.clear();
        self.darkness_area_pick = false;
        self.darkness_attack_penalty.clear();
        self.mission_field = 0;
        self.mission_edit = None;
        self.room_tile_choice = None;
        self.room_tile_folder = None;
        self.room_paint = None;
        self.room_split_tool = false;
        self.room_split_corridor = false;
        self.selection_mode = true;
        self.room_split_drag = None;
        self.rotation = 0;
        self.size_edit = None;
        self.effect_index = 0;
        self.effect_darkness_selected = false;
        self.effect_edit = None;
        self.effect_cell_pick = None;
        self.effect_edit_hold = None;
        self.effect_req_scroll = 0;
        self.effect_act_scroll = 0;
        self.spawn_edit = None;
        self.selection = None;
        self.drag = None;
        self.selector = None;
        self.palette_scroll = 0;
        self.load_open = false;
        self.load_menu = false;
        self.load_delete_pending = None;
        self.undo.clear();
        self.redo.clear();
        self.status = "Tablero común cargado: borra las zonas que no uses.".to_string();
        Ok(())
    }

    /// Lista recursiva de misiones guardadas en `maps/` (excluye plantillas).
    pub fn mission_files() -> Vec<String> {
        fn walk(dir: &std::path::Path, root: &std::path::Path, out: &mut Vec<String>) {
            let Ok(entries) = std::fs::read_dir(dir) else {
                return;
            };
            let mut items: Vec<_> = entries.flatten().collect();
            items.sort_by_key(|e| e.file_name());
            for entry in items {
                let path = entry.path();
                if path.is_dir() {
                    if path.file_name().and_then(|n| n.to_str()) == Some("templates") {
                        continue;
                    }
                    walk(&path, root, out);
                } else if path.extension().and_then(|e| e.to_str()) == Some("txt") {
                    let rel = path
                        .strip_prefix(root)
                        .unwrap_or(&path)
                        .to_string_lossy()
                        .replace('\\', "/");
                    if rel.ends_with("/campana.txt") || rel == "campana.txt" {
                        continue;
                    }
                    out.push(rel);
                }
            }
        }
        let project = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let maps = project.join("maps");
        let mut out = Vec::new();
        if maps.is_dir() {
            walk(&maps, project, &mut out);
        } else {
            let local = std::path::PathBuf::from("maps");
            if local.is_dir() {
                walk(&local, std::path::Path::new("."), &mut out);
            }
        }
        out.sort();
        out
    }

    /// Abre el submenú de entrada del editor: crear campaña, crear misión o
    /// editar una misión guardada.
    pub fn open_entry_menu(&mut self) {
        self.selector = None;
        self.spawn_edit = None;
        self.load_files = Self::mission_files();
        self.load_dir.clear();
        self.load_index = 0;
        self.load_scroll = 0;
        self.load_hold_dir = 0;
        self.load_hold_since = 0.0;
        self.load_repeat_at = 0.0;
        self.load_delete_pending = None;
        self.load_open = true;
        self.load_menu = true;
        self.status = "Elige: crear campaña, crear misión o editar misión.".to_string();
    }

    /// Abre la lista de misiones guardadas para elegir cuál editar.
    pub fn open_load_dialog(&mut self) {
        self.selector = None;
        self.spawn_edit = None;
        self.load_files = Self::mission_files();
        self.load_dir.clear();
        self.load_index = 0;
        self.load_scroll = 0;
        self.load_hold_dir = 0;
        self.load_hold_since = 0.0;
        self.load_repeat_at = 0.0;
        self.load_delete_pending = None;
        self.load_open = true;
        self.load_menu = false;
        self.status = "Elige una carpeta o misión dentro de maps/ para editarla.".to_string();
    }

    fn set_target_from_path(&mut self, path: &str) {
        let p = std::path::Path::new(path);
        let stem = p
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("mision_custom");
        let parent = p
            .parent()
            .and_then(|d| d.file_name())
            .and_then(|s| s.to_str())
            .unwrap_or("");
        if let Some(rest) = stem.strip_prefix("mision")
            && rest.len() == 2
            && rest.chars().all(|c| c.is_ascii_digit())
            && !parent.is_empty()
            && parent != "maps"
        {
            self.kind = EditorKind::Campaign;
            self.mission_slot = rest.parse::<u32>().unwrap_or(1).clamp(1, 99);
            self.name = parent.chars().take(24).collect();
            return;
        }
        self.kind = EditorKind::Mission;
        self.mission_slot = 1;
        self.name = stem.chars().take(24).collect();
    }

    /// Carga cualquier misión guardada (suelta, de campaña o expansión) en
    /// el editor conservando terreno, salas, entidades, objetos, efectos y
    /// secciones extra que el editor no edita directamente.
    pub fn load_map(&mut self, path: &str) -> Result<(), String> {
        let resolved = resolve_existing_map(path)
            .ok_or_else(|| format!("No se encuentra la misión '{path}'."))?;
        let content = std::fs::read_to_string(&resolved)
            .map_err(|e| format!("No se pudo leer '{path}': {e}"))?;
        let mission_path = resolved.to_string_lossy().to_string();
        let map = crate::map::Map::parse_with_base(&content, &mission_path)
            .map_err(|e| format!("Mapa inválido: {e}"))?;

        let blocks = split_raw_sections(&content);
        let mut base_path = raw_base_path(&content);
        let mut base_tiles = None;
        let mut base_rooms = None;
        if let Some(base) = base_path.clone() {
            let (template, normalized) = read_base_template_text(&base, &mission_path)?;
            let (bw, bh, bt, br) = parse_template_grid(&template)?;
            if bw != map.width || bh != map.height {
                return Err(format!(
                    "La plantilla [BASE] {base} ({bw}x{bh}) no coincide con el mapa ({}x{}).",
                    map.width, map.height
                ));
            }
            base_path = Some(normalized);
            base_tiles = Some(bt);
            base_rooms = Some(br);
        }

        self.width = map.width;
        self.height = map.height;
        self.tiles = map.tiles.clone();
        self.tile_rotations = map
            .tile_rotations
            .iter()
            .map(|&(x, y, rot)| ((x, y), rot % 360))
            .filter(|(_, rot)| *rot != 0)
            .collect();
        self.room_ids = map.room_ids.clone();
        self.doors = map.doors.clone();
        self.tunnels = map.tunnels.clone();
        self.trapdoors = map.trapdoors.clone();
        self.link_start = None;
        self.teleports = map
            .teleport_cells
            .iter()
            .map(|t| (t.number, t.x, t.y))
            .collect();
        self.portals = map.portals.clone();
        self.portal_start = None;
        self.mine_gold = map.mine_gold.as_ref().map(|m| (m.room, m.amount));
        self.entries = map.entries.clone();
        self.exit = map.exit;
        self.exit_requires = map.exit_requires.clone();
        self.locks = map.locks.clone();
        self.exit_suffix.clear();
        self.logic_field = 0;
        self.logic_edit = None;
        self.mission_key =
            first_key_in_loaded_map(&map).unwrap_or_else(|| "Llave de la misión".to_string());
        self.no_shop = map.no_shop;
        self.effects = map.effects.clone();
        self.room_tiles = map.room_tiles.clone();
        self.treasures = map.special_treasures.clone();
        self.treasure_index = 0;
        self.treasure_edit = None;
        self.mission_title = extract_mission_title(&content, path);
        self.mission_description = map.intro.clone().unwrap_or_default();
        self.mission_objective = map.objective.clone().unwrap_or_default();
        self.mission_notes = map.notes.clone().unwrap_or_default();
        self.darkness_radius = map.darkness.as_ref().and_then(|d| d.vision_radius);
        self.darkness_rooms = map
            .darkness
            .as_ref()
            .map(|d| d.rooms.clone())
            .unwrap_or_default();
        self.darkness_scope = map.darkness.as_ref().map(|d| d.scope).unwrap_or_default();
        self.darkness_areas = map
            .darkness
            .as_ref()
            .map(|d| d.areas.clone())
            .unwrap_or_default();
        self.darkness_area_pick = false;
        self.darkness_attack_penalty = map
            .darkness
            .as_ref()
            .map(|d| d.attack_penalty.clone())
            .unwrap_or_default();
        self.mission_field = 0;
        self.mission_edit = None;
        self.use_base = base_path.is_some();
        self.base_path = base_path;
        self.base_tiles = base_tiles;
        self.base_rooms = base_rooms;
        self.heroes.clear();
        self.monsters.clear();
        self.furniture.clear();
        self.furniture_rotations.clear();
        self.furniture_footprints.clear();
        self.furniture_extras.clear();
        self.furniture_explicit_rotation.clear();
        self.hero_extras.clear();
        self.monster_meta.clear();
        self.wandering.clear();
        self.extra_sections.clear();
        self.extra_entity_lines.clear();

        for (key, block) in &blocks {
            match key.as_str() {
                "ENTITIES" => {
                    for raw in block.lines().skip(1) {
                        let line = raw.trim();
                        if line.is_empty() || line.starts_with('#') {
                            continue;
                        }
                        let parts: Vec<&str> = line.split(',').map(str::trim).collect();
                        if parts.is_empty() {
                            continue;
                        }
                        let head = parts[0].to_ascii_lowercase();
                        if head == "wandering" {
                            let races: Vec<String> = parts
                                .iter()
                                .skip(1)
                                .filter(|s| !is_default_field(s))
                                .map(|s| s.to_string())
                                .collect();
                            if !races.is_empty() {
                                self.wandering = races;
                            }
                            continue;
                        }
                        if matches!(
                            head.as_str(),
                            "hero" | "enemy" | "ally" | "aliado" | "npc" | "pnj"
                        ) {
                            if parts.len() < 6 {
                                return Err(format!("Línea de entidad inválida: '{line}'"));
                            }
                            let x: i32 = parts[1]
                                .parse()
                                .map_err(|_| format!("Coordenada x inválida: '{}'", parts[1]))?;
                            let y: i32 = parts[2]
                                .parse()
                                .map_err(|_| format!("Coordenada y inválida: '{}'", parts[2]))?;
                            let extra = if parts.len() > 6 {
                                parts[6..].join(", ")
                            } else {
                                "-".to_string()
                            };
                            if head == "hero" {
                                self.heroes.push(EditorHero {
                                    x,
                                    y,
                                    class: parts[5].to_string(),
                                });
                                self.hero_extras.insert((x, y, parts[5].to_string()), extra);
                            } else {
                                self.monsters.push(EditorMonster {
                                    x,
                                    y,
                                    race: parts[4].to_string(),
                                });
                                self.monster_meta.insert(
                                    (x, y, parts[4].to_string()),
                                    MonsterMeta {
                                        kind: parts[0].to_string(),
                                        class: parts[5].to_string(),
                                        extra,
                                    },
                                );
                            }
                            continue;
                        }
                        if matches!(
                            head.as_str(),
                            "furniture"
                                | "mueble"
                                | "overlay"
                                | "superposicion"
                                | "superposición"
                                | "objeto"
                                | "treasure"
                                | "scroll"
                                | "weapon"
                                | "armor"
                                | "armadura"
                                | "artifact"
                                | "artefacto"
                                | "equipment"
                                | "equipo"
                                | "reagent"
                                | "reactivo"
                        ) {
                            continue;
                        }
                        self.extra_entity_lines.push(line.to_string());
                    }
                }
                "EXIT" | "SALIDA" => {
                    for raw in block.lines().skip(1) {
                        let line = raw.trim();
                        if line.is_empty() || line.starts_with('#') {
                            continue;
                        }
                        let parts: Vec<&str> = line.split(',').map(str::trim).collect();
                        if parts.len() > 2 {
                            let suffix = parts[2..].join(", ");
                            if !suffix.trim_start().starts_with("requiere=") {
                                self.exit_suffix = suffix;
                            }
                        }
                    }
                }
                key if is_regenerated_section(key) => {}
                _ => self.extra_sections.push(block.trim_end().to_string()),
            }
        }

        // Respaldo por si el mapa usa una sintaxis de entidad no estándar.
        if self.heroes.is_empty() {
            for placement in &map.entity_placements {
                let e = &placement.entity;
                let pos = e.position;
                if e.is_hero() {
                    self.heroes.push(EditorHero {
                        x: pos.x,
                        y: pos.y,
                        class: e.identity.class.clone(),
                    });
                    self.hero_extras
                        .insert((pos.x, pos.y, e.identity.class.clone()), "-".to_string());
                } else {
                    self.monsters.push(EditorMonster {
                        x: pos.x,
                        y: pos.y,
                        race: e.identity.race.clone(),
                    });
                    let kind = match e.entity_type {
                        crate::entity::EntityType::Ally => "Ally",
                        crate::entity::EntityType::Npc => "Npc",
                        _ => "Enemy",
                    };
                    self.monster_meta.insert(
                        (pos.x, pos.y, e.identity.race.clone()),
                        MonsterMeta {
                            kind: kind.to_string(),
                            class: e.identity.class.clone(),
                            extra: "-".to_string(),
                        },
                    );
                }
            }
        }
        if self.wandering.is_empty() {
            self.wandering = map.wandering.clone();
        }
        self.trap_undetectable = map.undetectable_traps.iter().copied().collect();
        self.trap_slides = map
            .slide_tiles
            .iter()
            .map(|s| ((s.from_x, s.from_y), (s.to_x, s.to_y)))
            .collect();
        for f in &map.furniture {
            let rotation = f.rotation.map(|q| (q as u16 * 90) % 360).unwrap_or(0);
            if rotation != 0 {
                self.furniture_rotations.insert((f.x, f.y), rotation);
            }
            if f.rotation.is_some() {
                self.furniture_explicit_rotation.insert((f.x, f.y));
            }
            let (bw, bh) = if matches!(rotation, 90 | 270) {
                (f.height, f.width)
            } else {
                (f.width, f.height)
            };
            self.furniture_footprints.insert((f.x, f.y), (bw, bh));
            let mut opts = Vec::new();
            if let Some(trap) = &f.trap {
                opts.push(format!("trampa={}:{}", trap.name, trap.damage));
            }
            if f.spawnlings_on_destroy > 0 {
                opts.push(format!("engendros={}", f.spawnlings_on_destroy));
            }
            if f.gold_on_destroy > 0 {
                opts.push(format!("oro={}", f.gold_on_destroy));
            }
            if let Some(potion) = &f.potion_on_destroy {
                opts.push(format!("pocion={potion}"));
            }
            if let Some(monster) = &f.monster_on_destroy {
                opts.push(format!("spawn={monster}"));
            }
            if f.end_turn_on_destroy {
                opts.push("fin_turno=si".to_string());
            }
            if !opts.is_empty() {
                self.furniture_extras.insert((f.x, f.y), opts.join(", "));
            }
            self.furniture.push(EditorFurniture {
                x: f.x,
                y: f.y,
                name: f.name.clone(),
                symbol: f.symbol,
                blocks_movement: f.blocks_movement,
                blocks_vision: f.blocks_vision,
            });
        }

        self.set_target_from_path(path);
        self.loaded_path = Some(normalized_mission_path(path));
        self.campaign_title.clear();
        self.campaign_description.clear();
        self.campaign_story.clear();
        self.campaign_rules.clear();
        self.campaign_notes.clear();
        self.campaign_new_cards.clear();
        self.campaign_field = 0;
        self.campaign_edit = None;
        self.campaign_name_auto = false;
        self.campaign_meta_owned = false;
        if self.kind == EditorKind::Campaign {
            let slug = self.name.clone();
            if let Some(meta) = crate::map::campaign::load_meta(&slug) {
                self.campaign_title = meta.title;
                self.campaign_description = meta.description;
                self.campaign_story = meta.story;
                self.campaign_rules = meta.rules;
                self.campaign_notes = meta.notes;
                self.campaign_new_cards = meta.new_cards;
                self.campaign_meta_owned = true;
            } else {
                self.campaign_title = crate::game::profile::campaign_label(&slug);
            }
        }
        self.room_tile_choice = None;
        self.room_tile_folder = None;
        self.room_paint = None;
        self.room_split_tool = false;
        self.room_split_corridor = false;
        self.selection_mode = true;
        self.room_split_drag = None;
        self.rotation = 0;
        self.size_edit = None;
        self.effect_index = 0;
        self.effect_darkness_selected = false;
        self.effect_edit = None;
        self.effect_cell_pick = None;
        self.effect_edit_hold = None;
        self.effect_req_scroll = 0;
        self.effect_act_scroll = 0;
        self.spawn_edit = None;
        self.selection = None;
        self.drag = None;
        self.selector = None;
        self.palette_scroll = 0;
        self.load_open = false;
        self.load_menu = false;
        self.load_delete_pending = None;
        self.load_dir.clear();
        self.load_index = 0;
        self.load_scroll = 0;
        self.undo.clear();
        self.redo.clear();
        set_editor_step(self, EditorStep::Paint);
        self.status = format!(
            "Misión cargada: {path} ({}x{}, {} héroes, {} monstruos).",
            self.width,
            self.height,
            self.heroes.len(),
            self.monsters.len()
        );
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

    fn tile_index_coords(&self, index: usize) -> Option<(i32, i32)> {
        if index >= self.tiles.len() || self.width == 0 {
            return None;
        }
        Some(((index % self.width) as i32, (index / self.width) as i32))
    }

    pub fn tile_rotation_at(&self, x: i32, y: i32) -> u16 {
        self.tile_rotations.get(&(x, y)).copied().unwrap_or(0) % 360
    }

    fn set_tile_rotation(&mut self, x: i32, y: i32, rotation: u16) {
        let rotation = rotation % 360;
        if rotation == 0 {
            self.tile_rotations.remove(&(x, y));
        } else {
            self.tile_rotations.insert((x, y), rotation);
        }
    }

    fn snapshot(&self) -> EditorHistory {
        EditorHistory {
            tiles: self.tiles.clone(),
            tile_rotations: self.tile_rotations.clone(),
            room_ids: self.room_ids.clone(),
            doors: self.doors.clone(),
            tunnels: self.tunnels.clone(),
            trapdoors: self.trapdoors.clone(),
            entries: self.entries.clone(),
            exit: self.exit,
            exit_requires: self.exit_requires.clone(),
            locks: self.locks.clone(),
            teleports: self.teleports.clone(),
            portals: self.portals.clone(),
            mine_gold: self.mine_gold,
            heroes: self.heroes.clone(),
            monsters: self.monsters.clone(),
            furniture: self.furniture.clone(),
            furniture_rotations: self.furniture_rotations.clone(),
            furniture_footprints: self.furniture_footprints.clone(),
            furniture_extras: self.furniture_extras.clone(),
            furniture_explicit_rotation: self.furniture_explicit_rotation.clone(),
            hero_extras: self.hero_extras.clone(),
            monster_meta: self.monster_meta.clone(),
            effects: self.effects.clone(),
            room_tiles: self.room_tiles.clone(),
            treasures: self.treasures.clone(),
            mission_title: self.mission_title.clone(),
            mission_description: self.mission_description.clone(),
            mission_objective: self.mission_objective.clone(),
            mission_notes: self.mission_notes.clone(),
            darkness_radius: self.darkness_radius,
            darkness_rooms: self.darkness_rooms.clone(),
            darkness_scope: self.darkness_scope,
            darkness_areas: self.darkness_areas.clone(),
            darkness_attack_penalty: self.darkness_attack_penalty.clone(),
            no_shop: self.no_shop,
            wandering: self.wandering.clone(),
            exit_suffix: self.exit_suffix.clone(),
            extra_sections: self.extra_sections.clone(),
            extra_entity_lines: self.extra_entity_lines.clone(),
            trap_undetectable: self.trap_undetectable.clone(),
            trap_slides: self.trap_slides.clone(),
        }
    }

    fn restore(&mut self, h: EditorHistory) {
        self.tiles = h.tiles;
        self.tile_rotations = h.tile_rotations;
        self.room_ids = h.room_ids;
        self.doors = h.doors;
        self.tunnels = h.tunnels;
        self.trapdoors = h.trapdoors;
        self.link_start = None;
        self.entries = h.entries;
        self.exit = h.exit;
        self.exit_requires = h.exit_requires;
        self.locks = h.locks;
        self.teleports = h.teleports;
        self.portals = h.portals;
        self.portal_start = None;
        self.mine_gold = h.mine_gold;
        self.heroes = h.heroes;
        self.monsters = h.monsters;
        self.furniture = h.furniture;
        self.furniture_rotations = h.furniture_rotations;
        self.furniture_footprints = h.furniture_footprints;
        self.furniture_extras = h.furniture_extras;
        self.furniture_explicit_rotation = h.furniture_explicit_rotation;
        self.hero_extras = h.hero_extras;
        self.monster_meta = h.monster_meta;
        self.effects = h.effects;
        self.room_tiles = h.room_tiles;
        self.treasures = h.treasures;
        self.mission_title = h.mission_title;
        self.mission_description = h.mission_description;
        self.mission_objective = h.mission_objective;
        self.mission_notes = h.mission_notes;
        if self.treasure_index >= self.treasures.len() {
            self.treasure_index = self.treasures.len().saturating_sub(1);
        }
        self.treasure_edit = None;
        self.mission_edit = None;
        self.logic_edit = None;
        self.darkness_radius = h.darkness_radius;
        self.darkness_rooms = h.darkness_rooms;
        self.darkness_scope = h.darkness_scope;
        self.darkness_areas = h.darkness_areas;
        self.darkness_attack_penalty = h.darkness_attack_penalty;
        self.no_shop = h.no_shop;
        self.wandering = h.wandering;
        self.exit_suffix = h.exit_suffix;
        self.extra_sections = h.extra_sections;
        self.extra_entity_lines = h.extra_entity_lines;
        self.trap_undetectable = h.trap_undetectable;
        self.trap_slides = h.trap_slides;
        self.selection = None;
        self.drag = None;
        if self.effect_index >= self.effects.len() {
            self.effect_index = self.effects.len().saturating_sub(1);
        }
        self.effect_edit = None;
        self.effect_cell_pick = None;
        self.effect_edit_hold = None;
        self.effect_req_scroll = 0;
        self.effect_act_scroll = 0;
        self.spawn_edit = None;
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
            self.selection = None;
            self.drag = None;
            self.restore(h);
            self.status = "Deshecho.".to_string();
        }
    }

    fn redo(&mut self) {
        if let Some(h) = self.redo.pop() {
            self.undo.push(self.snapshot());
            self.selection = None;
            self.drag = None;
            self.restore(h);
            self.status = "Rehecho.".to_string();
        }
    }

    fn room_grid_shape_ok(&self) -> bool {
        self.room_ids.len() == self.height
            && self.room_ids.iter().all(|row| row.len() == self.width)
    }

    /// Fallback de compatibilidad: si un test o una carga externa cambia
    /// `tiles`/`width`/`height` sin mantener `room_ids`, se reconstruyen salas
    /// por inundación como antes (solo para mapas sin asignación de salas).
    fn compute_rooms_legacy(&self) -> Vec<Vec<u32>> {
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

    fn has_any_room_id(&self) -> bool {
        self.room_ids.iter().flatten().any(|&r| r > 0)
    }

    fn has_any_passable_tile(&self) -> bool {
        self.tiles.iter().any(|t| {
            matches!(
                t,
                Tile::Floor | Tile::Trap { .. } | Tile::Pit { .. } | Tile::Stairs
            )
        })
    }

    /// Matriz de salas efectiva para leer/dibujar/exportar sin mutar.
    fn effective_room_ids(&self) -> Vec<Vec<u32>> {
        if self.room_grid_shape_ok() && (self.has_any_room_id() || !self.has_any_passable_tile()) {
            self.room_ids.clone()
        } else {
            self.compute_rooms_legacy()
        }
    }

    /// Asegura que `room_ids` tenga la forma actual antes de editar.
    pub fn ensure_room_grid(&mut self) {
        if !self.room_grid_shape_ok() || (!self.has_any_room_id() && self.has_any_passable_tile()) {
            self.room_ids = self.compute_rooms_legacy();
        }
    }

    pub fn room_id_at(&self, x: i32, y: i32) -> u32 {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return 0;
        }
        if self.room_grid_shape_ok() && (self.has_any_room_id() || !self.has_any_passable_tile()) {
            self.room_ids[y as usize][x as usize]
        } else {
            self.effective_room_ids()[y as usize][x as usize]
        }
    }

    fn allocate_room_id(&self) -> u32 {
        let max = self.room_ids.iter().flatten().copied().max().unwrap_or(0);
        if max < 61 {
            return max + 1;
        }
        for candidate in 1..=61 {
            if !self.room_ids.iter().flatten().any(|&r| r == candidate) {
                return candidate;
            }
        }
        max + 1
    }

    fn is_room_tile(tile: Tile) -> bool {
        matches!(
            tile,
            Tile::Floor | Tile::Trap { .. } | Tile::Pit { .. } | Tile::Stairs
        )
    }

    fn is_walkable_for_inherit(tile: Tile) -> bool {
        matches!(
            tile,
            Tile::Floor
                | Tile::Stairs
                | Tile::Trap { .. }
                | Tile::Pit { .. }
                | Tile::Door { open: true }
                | Tile::SecretDoor {
                    discovered: true,
                    open: true
                }
        )
    }

    /// Sala que hereda una casilla de suelo nueva: la vecina de sala
    /// mayoritaria; si no hay vecinas de una sala, crea una sala nueva.
    fn floor_room_for(&self, x: i32, y: i32) -> u32 {
        let mut counts: HashMap<u32, usize> = HashMap::new();
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (x + dx, y + dy);
            let Some(idx) = self.idx(nx, ny) else {
                continue;
            };
            let tile = self.tiles[idx];
            if !matches!(
                tile,
                Tile::Floor | Tile::Stairs | Tile::Trap { .. } | Tile::Pit { .. }
            ) {
                continue;
            }
            let r = self.room_ids[ny as usize][nx as usize];
            if r > 0 {
                *counts.entry(r).or_insert(0) += 1;
            }
        }
        if let Some((&r, _)) = counts
            .iter()
            .max_by_key(|(r, n)| (**n, std::cmp::Reverse(**r)))
        {
            return r;
        }
        self.allocate_room_id()
    }

    /// Misma herencia de sala que aplica el parser a trampas/fosos/escaleras
    /// dentro de una habitación (solo si todas las vecinas transitables son
    /// de la misma sala no pasillo).
    fn inherit_room_for_special(&self, x: i32, y: i32) -> u32 {
        let mut counts: HashMap<u32, usize> = HashMap::new();
        let mut walkable_neighbors = 0usize;
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (x + dx, y + dy);
            let Some(idx) = self.idx(nx, ny) else {
                continue;
            };
            if !Self::is_walkable_for_inherit(self.tiles[idx]) {
                continue;
            }
            walkable_neighbors += 1;
            let r = self.room_ids[ny as usize][nx as usize];
            if r != 0 {
                *counts.entry(r).or_insert(0) += 1;
            }
        }
        counts
            .into_iter()
            .filter(|(_, n)| walkable_neighbors > 0 && *n == walkable_neighbors)
            .max_by_key(|(r, n)| (*n, *r))
            .map(|(r, _)| r)
            .unwrap_or(0)
    }

    /// Si un muro/puerta divide una sala, separa sus componentes conexas:
    /// la mayor conserva el id original y las demás reciben ids nuevos.
    /// Las salas no tocadas mantienen su letra.
    fn reconcile_room_components(&mut self) {
        self.ensure_room_grid();
        for y in 0..self.height {
            for x in 0..self.width {
                let idx = y * self.width + x;
                if !Self::is_room_tile(self.tiles[idx]) {
                    self.room_ids[y][x] = 0;
                }
            }
        }
        let mut components: HashMap<u32, Vec<Vec<(i32, i32)>>> = HashMap::new();
        let mut seen = vec![vec![false; self.width]; self.height];
        for y in 0..self.height {
            for x in 0..self.width {
                let room = self.room_ids[y][x];
                if room == 0 || seen[y][x] || !Self::is_room_tile(self.tiles[y * self.width + x]) {
                    continue;
                }
                let mut cells = Vec::new();
                let mut stack = vec![(x as i32, y as i32)];
                seen[y][x] = true;
                while let Some((cx, cy)) = stack.pop() {
                    cells.push((cx, cy));
                    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        let (nx, ny) = (cx + dx, cy + dy);
                        if nx < 0 || ny < 0 || nx >= self.width as i32 || ny >= self.height as i32 {
                            continue;
                        }
                        let (ux, uy) = (nx as usize, ny as usize);
                        if seen[uy][ux]
                            || self.room_ids[uy][ux] != room
                            || !Self::is_room_tile(self.tiles[uy * self.width + ux])
                        {
                            continue;
                        }
                        seen[uy][ux] = true;
                        stack.push((nx, ny));
                    }
                }
                components.entry(room).or_default().push(cells);
            }
        }
        let mut keys: Vec<u32> = components.keys().copied().collect();
        keys.sort_unstable();
        let mut max_id = self.room_ids.iter().flatten().copied().max().unwrap_or(0);
        for room in keys {
            let Some(mut parts) = components.remove(&room) else {
                continue;
            };
            if parts.len() <= 1 {
                continue;
            }
            parts.sort_by(|a, b| {
                b.len().cmp(&a.len()).then_with(|| {
                    let min_a = a.iter().min();
                    let min_b = b.iter().min();
                    min_a.cmp(&min_b)
                })
            });
            for part in parts.into_iter().skip(1) {
                max_id += 1;
                let new_id = if max_id <= 61 {
                    max_id
                } else {
                    let mut candidate = 1;
                    while self.room_ids.iter().flatten().any(|&r| r == candidate) {
                        candidate += 1;
                    }
                    candidate
                };
                for (cx, cy) in part {
                    self.room_ids[cy as usize][cx as usize] = new_id;
                }
            }
        }
    }

    /// Coloca la loseta de escalera inicial de 2x2 casillas (4 casillas
    /// `Tile::Stairs`) en un solo gesto; ajusta el ancla para que quepa.
    pub fn place_stairs_block_at(&mut self, x: i32, y: i32) -> bool {
        self.ensure_room_grid();
        let w = self.width as i32;
        let h = self.height as i32;
        if w < 2 || h < 2 {
            self.status = "No cabe una escalera 2x2 en este tablero.".to_string();
            return false;
        }
        let x = x.clamp(0, w - 2);
        let y = y.clamp(0, h - 2);
        let cells = [(x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)];
        let rotation = self.rotation % 360;
        let all_stairs = cells
            .iter()
            .all(|&(cx, cy)| self.tile_at(cx, cy) == Tile::Stairs);
        if all_stairs && self.tile_rotation_at(x, y) == rotation {
            self.status = format!("Escalera 2x2 ya colocada en ({x},{y}).");
            return false;
        }
        let old_rooms: Vec<u32> = cells
            .iter()
            .map(|&(cx, cy)| self.room_ids[cy as usize][cx as usize])
            .collect();
        self.push_history();
        for &(cx, cy) in &cells {
            if let Some(i) = self.idx(cx, cy) {
                self.tiles[i] = Tile::Stairs;
            }
            self.set_tile_rotation(cx, cy, rotation);
        }
        for ((cx, cy), old_room) in cells.iter().zip(old_rooms) {
            let room = if old_room != 0 {
                old_room
            } else {
                self.inherit_room_for_special(*cx, *cy)
            };
            self.room_ids[*cy as usize][*cx as usize] = room;
        }
        self.reconcile_room_components();
        self.status = format!("Escalera 2x2 colocada en ({x},{y}).");
        true
    }

    /// Coloca un bloque de terreno multipieza (bloqueo doble, foso 2x1 o
    /// foso 2x2) en un solo gesto, ajustando el ancla para que quepa.
    pub fn place_feature_block_at(&mut self, x: i32, y: i32, brush: Brush) -> bool {
        if brush == Brush::Stairs {
            return self.place_stairs_block_at(x, y);
        }
        let Some((bw, bh)) = brush.multi_footprint(self.rotation) else {
            return false;
        };
        self.ensure_room_grid();
        let w = self.width as i32;
        let h = self.height as i32;
        if bw as i32 > w || bh as i32 > h {
            self.status = format!(
                "No cabe {} {}x{} en este tablero.",
                brush.label().to_lowercase(),
                bw,
                bh
            );
            return false;
        }
        let x = x.clamp(0, w - bw as i32);
        let y = y.clamp(0, h - bh as i32);
        let rotation = self.rotation % 360;
        let tile = brush.to_tile();
        let cells: Vec<(i32, i32)> = (0..bh as i32)
            .flat_map(|ly| (0..bw as i32).map(move |lx| (x + lx, y + ly)))
            .collect();
        let all_same = cells.iter().all(|&(cx, cy)| {
            self.tile_at(cx, cy) == tile && self.tile_rotation_at(cx, cy) == rotation
        });
        if all_same {
            self.status = format!("{} ya colocado en ({x},{y}).", brush.label());
            return false;
        }
        let old_rooms: Vec<u32> = cells
            .iter()
            .map(|&(cx, cy)| self.room_ids[cy as usize][cx as usize])
            .collect();
        self.push_history();
        for &(cx, cy) in &cells {
            if let Some(i) = self.idx(cx, cy) {
                self.tiles[i] = tile;
            }
            self.set_tile_rotation(cx, cy, rotation);
        }
        if matches!(tile, Tile::Blocked) {
            for &(cx, cy) in &cells {
                self.room_ids[cy as usize][cx as usize] = 0;
            }
        } else {
            for ((cx, cy), old_room) in cells.iter().zip(old_rooms) {
                let room = if old_room != 0 {
                    old_room
                } else {
                    self.inherit_room_for_special(*cx, *cy)
                };
                self.room_ids[*cy as usize][*cx as usize] = room;
            }
        }
        self.reconcile_room_components();
        self.status = format!("{} colocado en ({x},{y}) ({bw}x{bh}).", brush.label());
        true
    }

    /// Pinta una casilla con una brocha de terreno y mantiene las salas.
    pub fn paint_tile_at(&mut self, x: i32, y: i32, brush: Brush) {
        if brush == Brush::Stairs {
            self.place_stairs_block_at(x, y);
            return;
        }
        if brush.multi_footprint(self.rotation).is_some() {
            self.place_feature_block_at(x, y, brush);
            return;
        }
        self.ensure_room_grid();
        let Some(i) = self.idx(x, y) else {
            return;
        };
        let new_tile = brush.to_tile();
        let old_tile = self.tiles[i];
        let old_room = self.room_ids[y as usize][x as usize];
        let old_rotation = self.tile_rotation_at(x, y);
        let new_rotation = if tile_supports_rotation(new_tile) {
            self.rotation % 360
        } else {
            0
        };
        let mut new_room = old_room;
        let mut changed = old_rotation != new_rotation;
        match brush {
            Brush::Floor => match self.room_paint {
                Some(room) => {
                    let target_room = room.min(35);
                    if old_tile != Tile::Floor || old_room != target_room {
                        changed = true;
                        new_room = target_room;
                    }
                }
                None => {
                    if old_tile != Tile::Floor {
                        changed = true;
                        new_room = self.floor_room_for(x, y);
                    }
                }
            },
            Brush::Wall | Brush::Blocked | Brush::Door | Brush::SecretDoor => {
                new_room = 0;
                changed = old_tile != new_tile || old_room != 0;
            }
            Brush::DoubleBlock => {
                new_room = 0;
                changed = old_tile != new_tile || old_room != 0;
            }
            Brush::Spear
            | Brush::Pit
            | Brush::Pit2x1
            | Brush::Pit2x2
            | Brush::FallingBlock
            | Brush::Axe
            | Brush::PendulumTrigger
            | Brush::PendulumArea
            | Brush::Acid
            | Brush::Vine
            | Brush::Stalactite
            | Brush::WanderingMonster
            | Brush::Stairs
            | Brush::MovingBlock => {
                changed = old_tile != new_tile;
                new_room = old_room;
            }
            _ => {
                changed = old_tile != new_tile;
            }
        }
        if !changed {
            return;
        }
        self.push_history();
        self.tiles[i] = new_tile;
        self.set_tile_rotation(x, y, new_rotation);
        self.room_ids[y as usize][x as usize] = new_room;
        // Una trampa, foso o escalera pintada sobre una casilla de sala
        // conserva esa sala; solo intenta heredarla si venía de pasillo/muro.
        if matches!(
            new_tile,
            Tile::Trap { .. } | Tile::Pit { .. } | Tile::Stairs
        ) && new_room == 0
        {
            self.room_ids[y as usize][x as usize] = self.inherit_room_for_special(x, y);
        }
        if !matches!(brush, Brush::Floor) {
            self.reconcile_room_components();
        }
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
                TrapType::PendulumTrigger => '=',
                TrapType::PendulumArea => '&',
                TrapType::Acid => '~',
                TrapType::Pit => 'P',
                TrapType::MovingBlock => '%',
                TrapType::Vine => 'v',
                TrapType::Stalactite => 't',
                TrapType::WanderingMonster => 'w',
                TrapType::Quicksand => 'q',
                TrapType::Slide => 'l',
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
        let rooms = self.effective_room_ids();
        let room_of = |x: i32, y: i32| {
            if self.entries.contains(&(x, y)) {
                0
            } else {
                rooms
                    .get(y as usize)
                    .and_then(|row| row.get(x as usize))
                    .copied()
                    .unwrap_or(0)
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
        let title = if !self.mission_title.trim().is_empty() {
            self.mission_title.trim().to_string()
        } else if self.name.trim().is_empty() {
            "Misión creada en el editor".to_string()
        } else {
            self.name.trim().replace('_', " ")
        };
        let mut out = format!("# Misión - {title}\n");
        if !self.mission_description.trim().is_empty() {
            out.push_str(&format!(
                "\n[MISSION]\n{}\n",
                self.mission_description.trim()
            ));
        }
        if !self.mission_objective.trim().is_empty() {
            out.push_str(&format!(
                "\n[OBJECTIVE]\n{}\n",
                self.mission_objective.trim()
            ));
        }
        if !self.mission_notes.trim().is_empty() {
            out.push_str(&format!("\n[NOTES]\n{}\n", self.mission_notes.trim()));
        }
        if self.use_base && self.base_tiles.is_some() && self.base_rooms.is_some() {
            let base = self
                .base_path
                .as_deref()
                .unwrap_or("maps/templates/board.txt");
            out.push_str(&format!("\n[BASE]\n{base}\n"));
        }
        let mut trap_lines: Vec<String> = Vec::new();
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
                        let unchanged = tile == base_tile
                            && (!matches!(tile, Tile::Floor) || base_room == room);
                        if unchanged {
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
                // Escaleras, trampas y fosos con sala se escriben como suelo
                // de esa sala en [TILES] y las secciones [STAIRS]/[TRAPS] los
                // convierten después; así las entidades de la casilla validan
                // su sala y se conserva la sala real del tile.
                let trap_line = (room > 0)
                    .then(|| {
                        trap_line_for_with(
                            x as i32,
                            y as i32,
                            tile,
                            self.trap_undetectable.contains(&(x as i32, y as i32)),
                            self.trap_slides.get(&(x as i32, y as i32)).copied(),
                        )
                    })
                    .flatten();
                let is_room_special =
                    (matches!(tile, Tile::Stairs) && room > 0) || trap_line.is_some();
                let ch = if is_room_special {
                    room_char(room, Self::tile_char(tile, room))
                } else {
                    ch
                };
                if let Some(line) = trap_line {
                    trap_lines.push(line);
                }
                out.push(ch);
            }
            out.push('\n');
        }
        if !trap_lines.is_empty() {
            out.push_str("\n[TRAPS]\n");
            for line in trap_lines {
                out.push_str(&line);
                out.push('\n');
            }
        }
        if !self.entries.is_empty() {
            out.push_str("\n[ENTRY]\n");
            for (x, y) in &self.entries {
                out.push_str(&format!("{x}, {y}\n"));
            }
        }
        if let Some((x, y)) = self.exit {
            out.push_str("\n[EXIT]\n");
            let req = exit_requirement_token(&self.exit_requires);
            match (req, self.exit_suffix.trim().is_empty()) {
                (Some(req), true) => out.push_str(&format!("{x}, {y}, {req}\n")),
                (Some(req), false) => {
                    out.push_str(&format!("{x}, {y}, {req}, {}\n", self.exit_suffix.trim()))
                }
                (None, true) => out.push_str(&format!("{x}, {y}\n")),
                (None, false) => out.push_str(&format!("{x}, {y}, {}\n", self.exit_suffix.trim())),
            }
        }
        let mut stairs: Vec<(i32, i32, u32)> = Vec::new();
        for y in 0..self.height {
            for x in 0..self.width {
                if matches!(self.tiles[y * self.width + x], Tile::Stairs) {
                    stairs.push((x as i32, y as i32, room_of(x as i32, y as i32)));
                }
            }
        }
        if !stairs.is_empty() {
            out.push_str("\n[STAIRS]\n");
            for (x, y, room) in stairs {
                out.push_str(&format!("{x}, {y}, {room}\n"));
            }
        }
        let mut rotations: Vec<(i32, i32, u16)> = self
            .tile_rotations
            .iter()
            .filter(|&(&(x, y), rot)| *rot % 360 != 0 && tile_supports_rotation(self.tile_at(x, y)))
            .map(|(&(x, y), &rot)| (x, y, rot % 360))
            .collect();
        rotations.sort_by_key(|&(x, y, _)| (y, x));
        if !rotations.is_empty() {
            out.push_str("\n[TILE_ROT]\n");
            for (x, y, rot) in rotations {
                out.push_str(&format!("{x}, {y}, {rot}\n"));
            }
        }
        out.push_str("\n[ENTITIES]\n");
        for hero in &self.heroes {
            let room = room_of(hero.x, hero.y);
            let race = match hero.class.as_str() {
                "Dwarf" => "Dwarf",
                "Elfo" | "Elf" | "Ranger" => "Elf",
                _ => "Human",
            };
            let extra = self
                .hero_extras
                .get(&(hero.x, hero.y, hero.class.clone()))
                .map(|v| v.trim())
                .filter(|v| !v.is_empty())
                .unwrap_or("-");
            out.push_str(&format!(
                "Hero, {}, {}, {}, {}, {}, {}\n",
                hero.x, hero.y, room, race, hero.class, extra
            ));
        }
        for monster in &self.monsters {
            if self.idx(monster.x, monster.y).is_none() {
                continue;
            }
            let room = room_of(monster.x, monster.y);
            let (kind, class, fallback_extra) = self
                .monster_meta
                .get(&(monster.x, monster.y, monster.race.clone()))
                .map(|m| (m.kind.as_str(), m.class.as_str(), m.extra.as_str()))
                .unwrap_or(("Enemy", "Minion", "-"));
            let extra = if fallback_extra.trim().is_empty() {
                "-"
            } else {
                fallback_extra.trim()
            };
            out.push_str(&format!(
                "{}, {}, {}, {}, {}, {}, {}\n",
                kind, monster.x, monster.y, room, monster.race, class, extra
            ));
        }
        if self.wandering.is_empty() {
            out.push_str("Wandering, Goblin\n");
        } else {
            out.push_str(&format!("Wandering, {}\n", self.wandering.join(", ")));
        }
        for line in &self.extra_entity_lines {
            out.push_str(line.trim_end());
            out.push('\n');
        }
        for treasure in &self.treasures {
            out.push_str(&treasure_directive_line(treasure));
            out.push('\n');
        }
        if !self.furniture.is_empty() {
            out.push_str("\n[OBJECTS]\n");
            for furniture in &self.furniture {
                if self.idx(furniture.x, furniture.y).is_none() {
                    continue;
                }
                let room = room_of(furniture.x, furniture.y);
                let rotation = self
                    .furniture_rotations
                    .get(&(furniture.x, furniture.y))
                    .copied()
                    .unwrap_or(0);
                let (bw, bh) = self.base_footprint(furniture);
                let (fw, fh) = rotated_footprint(bw, bh, rotation);
                let explicit_rot = self
                    .furniture_explicit_rotation
                    .contains(&(furniture.x, furniture.y));
                let turn = if rotation != 0 || explicit_rot {
                    format!(", giro={rotation}")
                } else {
                    String::new()
                };
                // Si el tamaño canónico del parser no coincide con la huella
                // PNG (ni siquiera permutado), fijarlo con `tamano=`.
                let size_opt = match crate::map::furniture_size(&furniture.name) {
                    Some((cw, ch)) if (fw, fh) == (cw, ch) || (fw, fh) == (ch, cw) => String::new(),
                    _ => format!(", tamano={fw}x{fh}"),
                };
                let extra_opt = self
                    .furniture_extras
                    .get(&(furniture.x, furniture.y))
                    .map(|v| v.trim().trim_start_matches(',').trim())
                    .filter(|v| !v.is_empty())
                    .map(|v| format!(", {v}"))
                    .unwrap_or_default();
                let inferred_vision = crate::map::map::inferred_blocks_vision(&furniture.name);
                if furniture.blocks_movement {
                    let vision = if furniture.blocks_vision != inferred_vision {
                        if furniture.blocks_vision {
                            ", vision=si"
                        } else {
                            ", vision=no"
                        }
                    } else {
                        ""
                    };
                    out.push_str(&format!(
                        "Furniture, {}, {}, {}, {}, {}, {}{}{}{}{}\n",
                        furniture.x,
                        furniture.y,
                        room,
                        furniture.name,
                        fw,
                        fh,
                        vision,
                        turn,
                        size_opt,
                        extra_opt
                    ));
                } else {
                    let vision = if furniture.blocks_vision {
                        ", vision=si"
                    } else if inferred_vision {
                        ", vision=no"
                    } else {
                        ""
                    };
                    out.push_str(&format!(
                        "Overlay, {}, {}, {}, {}, {}, {}, bloquea=no{}{}{}{}\n",
                        furniture.x,
                        furniture.y,
                        room,
                        furniture.name,
                        fw,
                        fh,
                        vision,
                        turn,
                        size_opt,
                        extra_opt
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
                match tile.kind {
                    crate::map::RoomTileKind::Normal => {}
                    crate::map::RoomTileKind::Rotating => out.push_str(", tipo=giratoria"),
                    crate::map::RoomTileKind::Sanctum => out.push_str(", tipo=sanctasanctorum"),
                    crate::map::RoomTileKind::IceSlide => out.push_str(", tipo=tobogan"),
                }
                if !tile.doors.is_empty() {
                    out.push_str(", puertas=");
                    for (i, (dx, dy)) in tile.doors.iter().enumerate() {
                        if i > 0 {
                            out.push(';');
                        }
                        out.push_str(&format!("{dx}:{dy}"));
                    }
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
                    EffectTrigger::StepCell => "pisar_casilla",
                    EffectTrigger::NearCell => "cerca_casilla",
                    EffectTrigger::UseCell => "usar_casilla",
                };
                out.push_str(&format!("trigger = {trigger}\n"));
                if let Some(room) = effect.room {
                    out.push_str(&format!("sala = {room}\n"));
                }
                if effect_trigger_uses_cell(effect.trigger)
                    && let Some((x, y)) = effect.trigger_cell
                {
                    out.push_str(&format!("casilla = {x}, {y}\n"));
                }
                if effect.trigger == EffectTrigger::NearCell && effect.trigger_radius > 0 {
                    out.push_str(&format!("radio = {}\n", effect.trigger_radius));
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
                        EffectCondition::HasReputation(n) => format!("reputacion:{n}"),
                        EffectCondition::HasHolyWater(n) => format!("agua_bendita:{n}"),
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
                        EffectAction::OpenPassage { x, y, dir } => {
                            format!("paso:{x},{y},{}", if *dir == 0 { "E" } else { "S" })
                        }
                        EffectAction::WakeEnemy(name) => format!("despertar:{name}"),
                        EffectAction::GiveArtifact(id) => format!("artefacto:{id}"),
                        EffectAction::GiveReputation(n) => format!("reputacion:{n}"),
                        EffectAction::SpendReputation(n) => format!("gastar_reputacion:{n}"),
                        EffectAction::SpendGold(n) => format!("gastar_oro:{n}"),
                        EffectAction::GiveHolyWater(n) => format!("agua_bendita:{n}"),
                        EffectAction::SpendHolyWater(n) => format!("gastar_agua_bendita:{n}"),
                        EffectAction::ClearBlocked { x, y } => format!("despejar:{x},{y}"),
                        EffectAction::GiveEquipment { id, count } => {
                            format!("equipo:{id},{count}")
                        }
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
        if !self.portals.is_empty() {
            out.push_str("\n[PORTAL]\n");
            for p in &self.portals {
                out.push_str(&format!("{}, {}, {}, {}\n", p.ax, p.ay, p.bx, p.by));
            }
        }
        if let Some((room, amount)) = self.mine_gold {
            out.push_str("\n[MINE_GOLD]\n");
            out.push_str(&format!("{room}, {amount}\n"));
        }
        // La sección [DOORS] siempre se emite (aunque esté vacía): el motor
        // usa el modelo de muros de borde entre salas si existe. Sin ella,
        // un mapa del editor con varias salas y sin puertas se interpretaría
        // como tablero antiguo de muros-casilla y las habitaciones quedarían
        // abiertas/unidas.
        out.push_str("\n[DOORS]\n");
        for door in &self.doors {
            let dir = if door.dir == 0 { "E" } else { "S" };
            let secret = if door.secret { ", secreta" } else { "" };
            let double = if door.double { ", doble" } else { "" };
            let kind = door
                .kind
                .token()
                .map(|t| format!(", {t}"))
                .unwrap_or_default();
            out.push_str(&format!(
                "{}, {}, {}{}{}{}\n",
                door.x, door.y, dir, secret, double, kind
            ));
        }
        if !self.tunnels.is_empty() {
            out.push_str("\n[TUNNEL]\n");
            for t in &self.tunnels {
                out.push_str(&format!("{}, {}, {}, {}\n", t.ax, t.ay, t.bx, t.by));
            }
        }
        if !self.trapdoors.is_empty() {
            out.push_str("\n[TRAPDOOR]\n");
            for t in &self.trapdoors {
                out.push_str(&format!("{}, {}, {}, {}\n", t.ax, t.ay, t.bx, t.by));
            }
        }
        if !self.locks.is_empty() {
            out.push_str("\n[LOCK]\n");
            for lock in &self.locks {
                let dir = if lock.dir == 0 { "E" } else { "S" };
                out.push_str(&format!("{}, {}, {}, {}\n", lock.x, lock.y, dir, lock.item));
            }
        }
        if self.darkness_radius.is_some()
            || !self.darkness_rooms.is_empty()
            || !self.darkness_areas.is_empty()
            || !self.darkness_attack_penalty.is_empty()
        {
            out.push_str("\n[DARKNESS]\n");
            if let Some(radius) = self.darkness_radius {
                out.push_str(&format!("radio = {radius}\n"));
            }
            if !self.darkness_rooms.is_empty() {
                let list = self
                    .darkness_rooms
                    .iter()
                    .map(u32::to_string)
                    .collect::<Vec<_>>()
                    .join(", ");
                out.push_str(&format!("salas = {list}\n"));
            }
            if !self.darkness_areas.is_empty() {
                let list = self
                    .darkness_areas
                    .iter()
                    .map(|(x, y)| format!("{x}, {y}"))
                    .collect::<Vec<_>>()
                    .join("; ");
                out.push_str(&format!("zonas = {list}\n"));
            } else {
                let scope = match self.darkness_scope {
                    crate::map::DarknessScope::All => "ambos",
                    crate::map::DarknessScope::Rooms => "salas",
                    crate::map::DarknessScope::Corridors => "pasillos",
                };
                if (self.darkness_scope != crate::map::DarknessScope::All
                    || self.darkness_rooms.is_empty())
                    && self.darkness_radius.is_some()
                {
                    out.push_str(&format!("ambito = {scope}\n"));
                }
            }
            if !self.darkness_attack_penalty.is_empty() {
                let list = self
                    .darkness_attack_penalty
                    .iter()
                    .map(u8::to_string)
                    .collect::<Vec<_>>()
                    .join(", ");
                out.push_str(&format!("ataque = {list}\n"));
            }
        }
        for section in &self.extra_sections {
            let text = section.trim();
            if !text.is_empty() {
                out.push('\n');
                out.push_str(text);
                out.push('\n');
            }
        }
        Ok(out)
    }

    /// Gira 90º la orientación activa y devuelve el nuevo ángulo.
    pub fn rotate_active(&mut self) -> u16 {
        self.rotation = (self.rotation + 90) % 360;
        let msg = if self.step == EditorStep::Paint {
            if self.entity_tool_active {
                match self.tool {
                    EntTool::Furniture(i) => {
                        if let Some((name, _)) = FURNITURE_KINDS.get(i) {
                            let (bw, bh) = editor_furniture_base_size(name);
                            let (w, h) = rotated_footprint(bw, bh, self.rotation);
                            format!("Giro {}º · {name} ({w}x{h})", self.rotation)
                        } else {
                            format!("Giro {}º", self.rotation)
                        }
                    }
                    EntTool::Overlay(i) => {
                        if let Some((name, _, _)) = OVERLAY_KINDS.get(i) {
                            let (bw, bh) = editor_furniture_base_size(name);
                            let (w, h) = rotated_footprint(bw, bh, self.rotation);
                            format!("Giro {}º · {name} ({w}x{h})", self.rotation)
                        } else {
                            format!("Giro {}º", self.rotation)
                        }
                    }
                    _ => format!("Giro {}º (esta pieza no usa orientación)", self.rotation),
                }
            } else if let Some(base) = self.brush.edge_dir() {
                let side = (base + (self.rotation / 90) as u8) % 4;
                format!(
                    "Giro {}º · {} (borde {})",
                    self.rotation,
                    self.brush.label(),
                    edge_side_label(side)
                )
            } else if let Some(i) = self.room_tile_choice {
                if let Some((name, _)) = crate::map::room_tile::ROOM_TILE_IMAGES.get(i) {
                    let (bw, bh) = crate::map::room_tile::room_tile_size(name).unwrap_or((1, 1));
                    let (w, h) = rotated_footprint(bw, bh, self.rotation);
                    format!("Giro {}º · Loseta {name} ({w}x{h})", self.rotation)
                } else {
                    format!("Giro {}º", self.rotation)
                }
            } else {
                format!("Giro {}º · {}", self.rotation, self.brush.label())
            }
        } else {
            format!("Giro {}º", self.rotation)
        };
        self.status = msg;
        self.rotation
    }

    /// Rectángulo efectivo de una loseta de habitación (explícito o bbox de sala).
    fn room_tile_rect(&self, rt: &crate::map::RoomTile) -> (i32, i32, u32, u32) {
        let rooms = self.effective_room_ids();
        room_tile_rect_from(rt, &rooms)
    }

    /// Elemento seleccionado si el índice sigue siendo válido.
    pub fn selected(&self) -> Option<EditorSelection> {
        let sel = self.selection?;
        let valid = match sel.kind {
            SelectionKind::Hero => sel.index < self.heroes.len(),
            SelectionKind::Monster => sel.index < self.monsters.len(),
            SelectionKind::Furniture => sel.index < self.furniture.len(),
            SelectionKind::Door => sel.index < self.doors.len(),
            SelectionKind::RoomTile => sel.index < self.room_tiles.len(),
            SelectionKind::Tile => sel.index < self.tiles.len(),
        };
        valid.then_some(sel)
    }

    pub fn clear_selection(&mut self) {
        self.selection = None;
        self.drag = None;
    }

    /// Rectángulo en casillas del elemento seleccionado (para dibujar/resaltar).
    pub fn selected_rect(&self) -> Option<(i32, i32, u32, u32)> {
        let sel = self.selected()?;
        match sel.kind {
            SelectionKind::Hero => self.heroes.get(sel.index).map(|h| (h.x, h.y, 1, 1)),
            SelectionKind::Monster => self.monsters.get(sel.index).map(|m| (m.x, m.y, 1, 1)),
            SelectionKind::Furniture => {
                let f = self.furniture.get(sel.index)?;
                let (bw, bh) = self.base_footprint(f);
                let rot = self.furniture_rotation_at(f.x, f.y);
                let (w, h) = rotated_footprint(bw, bh, rot);
                Some((f.x, f.y, w, h))
            }
            SelectionKind::Door => self.doors.get(sel.index).map(|d| {
                if d.dir == 0 {
                    (d.x, d.y, 2, 1)
                } else {
                    (d.x, d.y, 1, 2)
                }
            }),
            SelectionKind::RoomTile => {
                let rt = self.room_tiles.get(sel.index)?;
                let (x, y, w, h) = self.room_tile_rect(rt);
                Some((x, y, w, h))
            }
            SelectionKind::Tile => {
                let (x, y) = self.tile_index_coords(sel.index)?;
                if let Some(rect) = feature_block_rect_at(self, x, y) {
                    return Some(rect);
                }
                Some((x, y, 1, 1))
            }
        }
    }

    fn selection_label(&self, sel: EditorSelection) -> String {
        match sel.kind {
            SelectionKind::Hero => self
                .heroes
                .get(sel.index)
                .map(|h| format!("Héroe {}", h.class))
                .unwrap_or_else(|| "Héroe".into()),
            SelectionKind::Monster => self
                .monsters
                .get(sel.index)
                .map(|m| format!("Monstruo {}", m.race))
                .unwrap_or_else(|| "Monstruo".into()),
            SelectionKind::Furniture => self
                .furniture
                .get(sel.index)
                .map(|f| {
                    if f.blocks_movement {
                        format!("Mueble {}", f.name)
                    } else {
                        format!("Item {}", f.name)
                    }
                })
                .unwrap_or_else(|| "Mueble".into()),
            SelectionKind::Door => self
                .doors
                .get(sel.index)
                .map(|d| {
                    if d.secret {
                        "Puerta secreta".to_string()
                    } else if d.double {
                        "Puerta doble".to_string()
                    } else {
                        d.kind.label().to_string()
                    }
                })
                .unwrap_or_else(|| "Puerta".into()),
            SelectionKind::RoomTile => self
                .room_tiles
                .get(sel.index)
                .map(|rt| format!("Loseta {}", rt.image))
                .unwrap_or_else(|| "Loseta".into()),
            SelectionKind::Tile => self
                .tile_index_coords(sel.index)
                .map(|(x, y)| tile_feature_label(self, x, y))
                .unwrap_or_else(|| "Terreno".into()),
        }
    }

    /// Selecciona un elemento ya colocado y prepara su arrastre desde la
    /// casilla clicada. Devuelve false si el índice no es válido.
    pub fn select_placed(
        &mut self,
        kind: SelectionKind,
        index: usize,
        click_x: i32,
        click_y: i32,
    ) -> bool {
        let (ax, ay) = match kind {
            SelectionKind::Hero => match self.heroes.get(index) {
                Some(h) => (h.x, h.y),
                None => return false,
            },
            SelectionKind::Monster => match self.monsters.get(index) {
                Some(m) => (m.x, m.y),
                None => return false,
            },
            SelectionKind::Furniture => match self.furniture.get(index) {
                Some(f) => (f.x, f.y),
                None => return false,
            },
            SelectionKind::Door => match self.doors.get(index) {
                Some(d) => (d.x, d.y),
                None => return false,
            },
            SelectionKind::RoomTile => match self.room_tiles.get(index) {
                Some(rt) => {
                    let (x, y, ..) = self.room_tile_rect(rt);
                    (x, y)
                }
                None => return false,
            },
            SelectionKind::Tile => match self.tile_index_coords(index) {
                Some(coords) => coords,
                None => return false,
            },
        };
        let sel = EditorSelection { kind, index };
        self.selection = Some(sel);
        self.drag = Some(DragState {
            offset_x: click_x - ax,
            offset_y: click_y - ay,
            history_pushed: false,
        });
        let trap_note = if kind == SelectionKind::Furniture {
            match current_furniture_trap(self, (ax, ay)) {
                Some(trap) => format!(" · Trampa: {trap} (P cambiar)"),
                None => " · P añadir trampa".to_string(),
            }
        } else {
            String::new()
        };
        self.status = format!(
            "{} seleccionado{} · arrastra para mover · R girar · Supr borrar",
            self.selection_label(sel),
            trap_note
        );
        true
    }

    fn placed_hit_at(&self, x: i32, y: i32) -> Option<EditorSelection> {
        for i in (0..self.furniture.len()).rev() {
            if self.furniture_covers(&self.furniture[i], x, y) {
                return Some(EditorSelection {
                    kind: SelectionKind::Furniture,
                    index: i,
                });
            }
        }
        for i in (0..self.monsters.len()).rev() {
            let m = &self.monsters[i];
            if m.x == x && m.y == y {
                return Some(EditorSelection {
                    kind: SelectionKind::Monster,
                    index: i,
                });
            }
        }
        for i in (0..self.heroes.len()).rev() {
            let h = &self.heroes[i];
            if h.x == x && h.y == y {
                return Some(EditorSelection {
                    kind: SelectionKind::Hero,
                    index: i,
                });
            }
        }
        None
    }

    /// Selecciona en una casilla el elemento colocado que esté encima
    /// (mueble/capa, monstruo o héroe). Si no hay ninguno limpia la selección.
    pub fn select_at(&mut self, x: i32, y: i32) -> bool {
        if let Some(sel) = self.placed_hit_at(x, y) {
            self.select_placed(sel.kind, sel.index, x, y)
        } else {
            self.clear_selection();
            false
        }
    }

    fn selected_anchor(&self, sel: EditorSelection) -> Option<(i32, i32)> {
        match sel.kind {
            SelectionKind::Hero => self.heroes.get(sel.index).map(|h| (h.x, h.y)),
            SelectionKind::Monster => self.monsters.get(sel.index).map(|m| (m.x, m.y)),
            SelectionKind::Furniture => self.furniture.get(sel.index).map(|f| (f.x, f.y)),
            SelectionKind::Door => self.doors.get(sel.index).map(|d| (d.x, d.y)),
            SelectionKind::RoomTile => self.room_tiles.get(sel.index).map(|rt| {
                let (x, y, ..) = self.room_tile_rect(rt);
                (x, y)
            }),
            SelectionKind::Tile => self.tile_index_coords(sel.index),
        }
    }

    /// Mueve el ancla del elemento seleccionado a `(x, y)` sin registrar
    /// historial (el arrastre de la UI lo registra una vez al empezar).
    pub fn drag_selected_to(&mut self, x: i32, y: i32) -> bool {
        let Some(sel) = self.selected() else {
            return false;
        };
        match sel.kind {
            SelectionKind::Hero => {
                let Some(hero) = self.heroes.get(sel.index) else {
                    return false;
                };
                let old = (hero.x, hero.y);
                let class = hero.class.clone();
                if !matches!(
                    self.tile_at(x, y),
                    Tile::Floor | Tile::Trap { .. } | Tile::Pit { .. } | Tile::Stairs
                ) {
                    self.status = "El héroe debe quedar sobre una casilla transitable.".into();
                    return false;
                }
                if old == (x, y) {
                    return true;
                }
                if let Some(extra) = self.hero_extras.remove(&(old.0, old.1, class.clone())) {
                    self.hero_extras.insert((x, y, class.clone()), extra);
                }
                self.heroes[sel.index].x = x;
                self.heroes[sel.index].y = y;
                self.status = format!("Héroe {class} movido a ({x}, {y}).");
                true
            }
            SelectionKind::Monster => {
                let Some(monster) = self.monsters.get(sel.index) else {
                    return false;
                };
                let old = (monster.x, monster.y);
                let race = monster.race.clone();
                if matches!(self.tile_at(x, y), Tile::Wall | Tile::Blocked) {
                    self.status = "El monstruo no puede quedar sobre un muro o bloqueo.".into();
                    return false;
                }
                if old == (x, y) {
                    return true;
                }
                if let Some(meta) = self.monster_meta.remove(&(old.0, old.1, race.clone())) {
                    self.monster_meta.insert((x, y, race.clone()), meta);
                }
                self.monsters[sel.index].x = x;
                self.monsters[sel.index].y = y;
                self.status = format!("Monstruo {race} movido a ({x}, {y}).");
                true
            }
            SelectionKind::Furniture => {
                let Some(f) = self.furniture.get(sel.index) else {
                    return false;
                };
                let old = (f.x, f.y);
                let (bw, bh) = self.base_footprint(f);
                let rot = self.furniture_rotation_at(old.0, old.1);
                let (w, h) = rotated_footprint(bw, bh, rot);
                if x < 0
                    || y < 0
                    || x + w as i32 > self.width as i32
                    || y + h as i32 > self.height as i32
                {
                    self.status = "El mueble no cabe en esa posición.".into();
                    return false;
                }
                if old == (x, y) {
                    return true;
                }
                let new = (x, y);
                if let Some(v) = self.furniture_rotations.remove(&old) {
                    self.furniture_rotations.insert(new, v);
                }
                if let Some(v) = self.furniture_footprints.remove(&old) {
                    self.furniture_footprints.insert(new, v);
                }
                if let Some(v) = self.furniture_extras.remove(&old) {
                    self.furniture_extras.insert(new, v);
                }
                if self.furniture_explicit_rotation.remove(&old) {
                    self.furniture_explicit_rotation.insert(new);
                }
                self.furniture[sel.index].x = x;
                self.furniture[sel.index].y = y;
                let name = self.furniture[sel.index].name.clone();
                self.status = format!("{name} movido a ({x}, {y}).");
                true
            }
            SelectionKind::Door => {
                let Some(door) = self.doors.get(sel.index) else {
                    return false;
                };
                let dir = door.dir;
                if !self.edge_cells_in_bounds(x, y, dir) {
                    self.status = "La puerta quedaría fuera del tablero.".into();
                    return false;
                }
                if door.x == x && door.y == y {
                    return true;
                }
                if self
                    .doors
                    .iter()
                    .enumerate()
                    .any(|(i, d)| i != sel.index && d.x == x && d.y == y && d.dir == dir)
                {
                    self.status = "Ya hay una puerta en ese borde.".into();
                    return false;
                }
                self.doors[sel.index].x = x;
                self.doors[sel.index].y = y;
                self.status = format!(
                    "Puerta movida a ({x}, {y}) borde {}.",
                    edge_side_label(if dir == 0 { 0 } else { 1 })
                );
                true
            }
            SelectionKind::RoomTile => self.drag_room_tile_to(sel.index, x, y),
            SelectionKind::Tile => self.drag_tile_feature_to(sel.index, x, y),
        }
    }

    /// Arrastra el elemento seleccionado manteniendo el punto de agarre del
    /// clic (`click_x, click_y` es la casilla actual bajo el ratón).
    pub fn drag_selected_to_cursor(&mut self, click_x: i32, click_y: i32) -> bool {
        let Some(drag) = self.drag else {
            return self.drag_selected_to(click_x, click_y);
        };
        let target_x = click_x - drag.offset_x;
        let target_y = click_y - drag.offset_y;
        self.drag_selected_to(target_x, target_y)
    }

    /// Mueve una loseta de habitación a `(x, y)`. Si la loseta representa toda
    /// su sala (huella = bbox de la sala), la sala y su suelo se trasladan con
    /// ella: el hueco antiguo vuelve a ser muro y el nuevo se rellena con
    /// suelo. Las casillas del destino que ya tenían suelo conservan su id.
    fn drag_room_tile_to(&mut self, index: usize, x: i32, y: i32) -> bool {
        let Some(rt) = self.room_tiles.get(index) else {
            return false;
        };
        let (old_x, old_y, w, h) = self.room_tile_rect(rt);
        let room = rt.room;
        if w == 0 || h == 0 {
            return false;
        }
        if x < 0 || y < 0 || x + w as i32 > self.width as i32 || y + h as i32 > self.height as i32 {
            self.status = "La loseta no cabe en esa posición.".into();
            return false;
        }
        if (old_x, old_y) == (x, y) {
            return true;
        }
        let image = rt.image.clone();
        let rooms = self.effective_room_ids();
        let old_rect = (old_x, old_y, w, h);
        let room_is_tile = room_bbox_from_rooms(&rooms, room) == Some(old_rect)
            && (old_y..old_y + h as i32).all(|cy| {
                (old_x..old_x + w as i32).all(|cx| {
                    rooms
                        .get(cy as usize)
                        .and_then(|row| row.get(cx as usize))
                        .copied()
                        == Some(room)
                })
            });
        // Sala de destino: la primera sala existente en la huella (se respeta
        // su id en las casillas que ya tenían suelo) o la propia sala movida.
        let dest_room = (y..y + h as i32)
            .flat_map(|cy| (x..x + w as i32).map(move |cx| (cx, cy)))
            .find_map(|(cx, cy)| {
                let r = rooms
                    .get(cy as usize)
                    .and_then(|row| row.get(cx as usize))
                    .copied()
                    .unwrap_or(0);
                let has_floor = self
                    .idx(cx, cy)
                    .is_some_and(|i| !matches!(self.tiles[i], Tile::Wall | Tile::Blocked));
                (has_floor && r > 0).then_some(r)
            })
            .or_else(|| room_is_tile.then_some(room))
            .unwrap_or_else(|| self.allocate_room_id());
        if room_is_tile {
            for cy in old_y..old_y + h as i32 {
                for cx in old_x..old_x + w as i32 {
                    let Some(i) = self.idx(cx, cy) else {
                        continue;
                    };
                    if self.room_ids[cy as usize][cx as usize] == room {
                        if matches!(self.tiles[i], Tile::Floor) {
                            self.tiles[i] = Tile::Wall;
                        }
                        self.room_ids[cy as usize][cx as usize] = 0;
                        self.tile_rotations.remove(&(cx, cy));
                    }
                }
            }
        }
        let mut generated = 0usize;
        for cy in y..y + h as i32 {
            for cx in x..x + w as i32 {
                let Some(i) = self.idx(cx, cy) else {
                    continue;
                };
                match self.tiles[i] {
                    Tile::Wall | Tile::Blocked => {
                        self.tiles[i] = Tile::Floor;
                        self.room_ids[cy as usize][cx as usize] = dest_room;
                        self.tile_rotations.remove(&(cx, cy));
                        generated += 1;
                    }
                    _ => {
                        if self.room_ids[cy as usize][cx as usize] == 0 {
                            self.room_ids[cy as usize][cx as usize] = dest_room;
                        }
                    }
                }
            }
        }
        let dx = x - old_x;
        let dy = y - old_y;
        let tile = &mut self.room_tiles[index];
        tile.x = x;
        tile.y = y;
        tile.w = w;
        tile.h = h;
        if !room_is_tile && dest_room != room {
            tile.room = dest_room;
        }
        for door in &mut tile.doors {
            door.0 += dx;
            door.1 += dy;
        }
        let suffix = if generated > 0 {
            format!(" · suelo generado: {generated} casillas")
        } else {
            String::new()
        };
        self.status = format!("Loseta {image} movida a ({x}, {y}){suffix}.");
        true
    }

    /// Mueve una casilla con elemento del terreno (trampa, foso, escalera,
    /// roca, puerta de casilla) a otra posición. Las escaleras multipieza se
    /// mueven completas conservando su orientación.
    fn drag_tile_feature_to(&mut self, index: usize, x: i32, y: i32) -> bool {
        let Some((sx, sy)) = self.tile_index_coords(index) else {
            return false;
        };
        let source_tile = self.tile_at(sx, sy);
        if !tile_feature_selectable(source_tile) {
            return false;
        }
        let (bx, by, bw, bh) = feature_block_rect_at(self, sx, sy).unwrap_or((sx, sy, 1, 1));
        let off_x = sx - bx;
        let off_y = sy - by;
        let nx = bx + (x - sx);
        let ny = by + (y - sy);
        if nx < 0
            || ny < 0
            || nx + bw as i32 > self.width as i32
            || ny + bh as i32 > self.height as i32
        {
            self.status = "El elemento no cabe en esa posición.".to_string();
            return false;
        }
        if (nx, ny) == (bx, by) {
            return true;
        }
        let label = tile_feature_label(self, sx, sy);
        // Captura las casillas de origen antes de tocar nada.
        let mut cells: Vec<(i32, i32, Tile, u16, u32)> = Vec::new();
        for ly in 0..bh as i32 {
            for lx in 0..bw as i32 {
                let cx = bx + lx;
                let cy = by + ly;
                let t = self.tile_at(cx, cy);
                let room = self.room_id_at(cx, cy);
                let rot = self.tile_rotation_at(cx, cy);
                cells.push((cx, cy, t, rot, room));
            }
        }
        if cells.is_empty() {
            return false;
        }
        // Restaura el origen como suelo conservando su sala.
        for &(cx, cy, _, _, room) in &cells {
            if let Some(i) = self.idx(cx, cy) {
                self.tiles[i] = Tile::Floor;
            }
            self.room_ids[cy as usize][cx as usize] = if room != 0 {
                room
            } else {
                self.inherit_room_for_special(cx, cy)
            };
            self.tile_rotations.remove(&(cx, cy));
        }
        // Coloca las casillas en el destino conservando el id si ya había
        // suelo allí (o el de origen si la casilla era muro/pasillo).
        for &(cx, cy, t, rot, room) in cells.iter() {
            let dx = nx + (cx - bx);
            let dy = ny + (cy - by);
            let Some(i) = self.idx(dx, dy) else {
                continue;
            };
            let dest_room = self.room_id_at(dx, dy);
            self.tiles[i] = t;
            self.room_ids[dy as usize][dx as usize] = if dest_room != 0 { dest_room } else { room };
            if rot != 0 {
                self.tile_rotations.insert((dx, dy), rot);
            } else {
                self.tile_rotations.remove(&(dx, dy));
            }
        }
        let new_sx = nx + off_x;
        let new_sy = ny + off_y;
        if let Some(new_index) = self.idx(new_sx, new_sy) {
            self.selection = Some(EditorSelection {
                kind: SelectionKind::Tile,
                index: new_index,
            });
        }
        self.status = format!("{label} movido a ({new_sx}, {new_sy}).");
        true
    }

    /// Gira 90º el elemento seleccionado si es una puerta, loseta o mueble.
    pub fn rotate_selected(&mut self) -> bool {
        let Some(sel) = self.selected() else {
            return false;
        };
        self.drag = None;
        match sel.kind {
            SelectionKind::Hero | SelectionKind::Monster => {
                self.status = "Héroes y monstruos no tienen orientación que girar.".into();
                false
            }
            SelectionKind::Furniture => {
                let Some(f) = self.furniture.get(sel.index) else {
                    return false;
                };
                let anchor = (f.x, f.y);
                let name = f.name.clone();
                let current = self.furniture_rotation_at(anchor.0, anchor.1);
                let next = (current + 90) % 360;
                let (bw, bh) = self.base_footprint(f);
                self.push_history();
                self.furniture_rotations.insert(anchor, next);
                self.furniture_explicit_rotation.insert(anchor);
                let (w, h) = rotated_footprint(bw, bh, next);
                self.status = format!("{name} girado a {next}º ({w}x{h}).");
                true
            }
            SelectionKind::Door => {
                let Some(door) = self.doors.get(sel.index) else {
                    return false;
                };
                let (ax, ay) = (door.x, door.y);
                let side = if door.dir == 0 { 0u8 } else { 1u8 };
                let next_side = (side + 1) % 4;
                let Some((nx, ny, n_dir)) = self.edge_for_cell_side(ax, ay, next_side) else {
                    self.status = "No se puede girar: la puerta quedaría fuera del tablero.".into();
                    return false;
                };
                if self
                    .doors
                    .iter()
                    .enumerate()
                    .any(|(i, d)| i != sel.index && d.x == nx && d.y == ny && d.dir == n_dir)
                {
                    self.status = "Ya hay una puerta en ese borde.".into();
                    return false;
                }
                self.push_history();
                let door = &mut self.doors[sel.index];
                door.x = nx;
                door.y = ny;
                door.dir = n_dir;
                self.status = format!(
                    "Puerta girada a borde {} en ({nx}, {ny}).",
                    edge_side_label(next_side)
                );
                true
            }
            SelectionKind::RoomTile => self.rotate_room_tile_index(sel.index),
            SelectionKind::Tile => {
                let Some((x, y)) = self.tile_index_coords(sel.index) else {
                    return false;
                };
                let label = tile_feature_label(self, x, y);
                let source_tile = self.tile_at(x, y);
                let next = (self.tile_rotation_at(x, y) + 90) % 360;
                if let Some((bx, by, bw, bh)) = feature_block_rect_at(self, x, y)
                    && bw != bh
                    && matches!(source_tile, Tile::Pit { .. } | Tile::Blocked)
                {
                    // Foso 2x1 y bloqueo doble cambian de huella al girar.
                    let (nw, nh) = (bh, bw);
                    let (nx, ny) = (
                        bx.min(self.width as i32 - nw as i32).max(0),
                        by.min(self.height as i32 - nh as i32).max(0),
                    );
                    if nw as usize > self.width || nh as usize > self.height {
                        self.status = "El elemento no cabe girado en el tablero.".into();
                        return false;
                    }
                    let mut old_cells: Vec<(i32, i32, u32)> = Vec::new();
                    for cy in by..by + bh as i32 {
                        for cx in bx..bx + bw as i32 {
                            old_cells.push((cx, cy, self.room_id_at(cx, cy)));
                        }
                    }
                    self.push_history();
                    for &(cx, cy, room) in &old_cells {
                        if let Some(i) = self.idx(cx, cy) {
                            self.tiles[i] = Tile::Floor;
                        }
                        self.room_ids[cy as usize][cx as usize] = room;
                        self.tile_rotations.remove(&(cx, cy));
                    }
                    for ly in 0..nh as i32 {
                        for lx in 0..nw as i32 {
                            let cx = nx + lx;
                            let cy = ny + ly;
                            if let Some(i) = self.idx(cx, cy) {
                                self.tiles[i] = source_tile;
                            }
                            self.set_tile_rotation(cx, cy, next);
                            let room = if matches!(source_tile, Tile::Blocked) {
                                0
                            } else {
                                let old = old_cells
                                    .iter()
                                    .find(|&&(ox, oy, _)| ox == cx && oy == cy)
                                    .map(|&(_, _, room)| room)
                                    .unwrap_or(0);
                                if old != 0 {
                                    old
                                } else {
                                    let current = self.room_id_at(cx, cy);
                                    if current != 0 {
                                        current
                                    } else {
                                        self.inherit_room_for_special(cx, cy)
                                    }
                                }
                            };
                            self.room_ids[cy as usize][cx as usize] = room;
                        }
                    }
                    self.reconcile_room_components();
                    if let Some(new_index) = self.idx(nx, ny) {
                        self.selection = Some(EditorSelection {
                            kind: SelectionKind::Tile,
                            index: new_index,
                        });
                    }
                    self.status = format!("{label} girada a {next}º ({nw}x{nh}).");
                    return true;
                }
                let cells: Vec<(i32, i32)> = feature_block_rect_at(self, x, y)
                    .map(|(bx, by, w, h)| {
                        (by..by + h as i32)
                            .flat_map(|cy| (bx..bx + w as i32).map(move |cx| (cx, cy)))
                            .collect()
                    })
                    .unwrap_or_else(|| vec![(x, y)]);
                self.push_history();
                for (cx, cy) in cells {
                    self.set_tile_rotation(cx, cy, next);
                }
                self.status = format!("{label} girada a {next}º.");
                true
            }
        }
    }

    /// Borra la característica de terreno de una casilla (trampa, foso,
    /// escalera, bloqueo, puerta de casilla...). Conserva la sala y limpia
    /// metadatos asociados. Devuelve la etiqueta de lo borrado.
    fn delete_tile_feature_at(&mut self, x: i32, y: i32) -> Option<String> {
        if !tile_feature_selectable(self.tile_at(x, y)) {
            return None;
        }
        let label = tile_feature_label(self, x, y);
        let cells: Vec<(i32, i32)> = feature_block_rect_at(self, x, y)
            .map(|(bx, by, w, h)| {
                (by..by + h as i32)
                    .flat_map(|cy| (bx..bx + w as i32).map(move |cx| (cx, cy)))
                    .collect()
            })
            .unwrap_or_else(|| vec![(x, y)]);
        let old_rooms: Vec<u32> = cells
            .iter()
            .map(|&(cx, cy)| self.room_ids[cy as usize][cx as usize])
            .collect();
        for &(cx, cy) in &cells {
            if let Some(i) = self.idx(cx, cy) {
                self.tiles[i] = Tile::Floor;
            }
            self.set_tile_rotation(cx, cy, 0);
            self.trap_undetectable.remove(&(cx, cy));
            self.trap_slides.remove(&(cx, cy));
        }
        for ((cx, cy), old_room) in cells.iter().zip(old_rooms) {
            let room = if old_room != 0 {
                old_room
            } else {
                self.inherit_room_for_special(*cx, *cy)
            };
            self.room_ids[*cy as usize][*cx as usize] = room;
        }
        self.reconcile_room_components();
        Some(label)
    }

    /// Borra solo el elemento seleccionado (no todo lo que haya en la casilla).
    pub fn delete_selected(&mut self) -> bool {
        let Some(sel) = self.selected() else {
            return false;
        };
        self.push_history();
        match sel.kind {
            SelectionKind::Hero => {
                let hero = self.heroes.remove(sel.index);
                self.hero_extras
                    .remove(&(hero.x, hero.y, hero.class.clone()));
                self.status = format!("Héroe {} borrado.", hero.class);
            }
            SelectionKind::Monster => {
                let monster = self.monsters.remove(sel.index);
                self.monster_meta
                    .remove(&(monster.x, monster.y, monster.race.clone()));
                self.status = format!("Monstruo {} borrado.", monster.race);
            }
            SelectionKind::Furniture => {
                let furniture = self.furniture.remove(sel.index);
                let anchor = (furniture.x, furniture.y);
                self.furniture_rotations.remove(&anchor);
                self.furniture_footprints.remove(&anchor);
                self.furniture_extras.remove(&anchor);
                self.furniture_explicit_rotation.remove(&anchor);
                self.status = format!("{} borrado.", furniture.name);
            }
            SelectionKind::Door => {
                let door = self.doors.remove(sel.index);
                self.locks
                    .retain(|l| !(l.x == door.x && l.y == door.y && l.dir == door.dir));
                self.status = "Puerta borrada.".to_string();
            }
            SelectionKind::RoomTile => {
                let tile = self.room_tiles.remove(sel.index);
                self.status = format!("Loseta {} borrada.", tile.image);
            }
            SelectionKind::Tile => {
                let Some((x, y)) = self.tile_index_coords(sel.index) else {
                    self.clear_selection();
                    return false;
                };
                if let Some(label) = self.delete_tile_feature_at(x, y) {
                    self.status = format!("{label} borrada.");
                } else {
                    self.status = "No hay ningún elemento que borrar en esa casilla.".to_string();
                }
            }
        }
        self.clear_selection();
        true
    }

    /// Acción de la tecla R: gira la puerta bajo el cursor si existe (aunque
    /// la casilla esté cubierta por una loseta de habitación), después la
    /// loseta de habitación bajo el cursor, y si no la orientación activa.
    pub fn rotate_at_or_active(&mut self, cell: Option<(i32, i32)>) -> bool {
        if let Some((cx, cy)) = cell {
            if self.rotate_door_at(cx, cy) {
                return true;
            }
            if self.room_tiles.iter().any(|rt| rt.contains(cx, cy))
                && self.rotate_room_tile_at(cx, cy)
            {
                return true;
            }
        }
        self.rotate_active();
        false
    }

    fn room_tile_placement_for(
        &self,
        name: &str,
        rotation: u16,
        click_x: i32,
        click_y: i32,
    ) -> Result<RoomTilePlacement, String> {
        if self.idx(click_x, click_y).is_none() {
            return Err("Haz clic dentro del tablero.".to_string());
        }
        let (bw, bh) = crate::map::room_tile::room_tile_size(name)
            .ok_or_else(|| format!("La loseta '{name}' no tiene tamaño conocido."))?;
        let (w, h) = rotated_footprint(bw, bh, rotation);
        if w as usize > self.width || h as usize > self.height {
            return Err(format!(
                "La loseta {name} ({w}x{h}) no cabe en el tablero ({}x{}).",
                self.width, self.height
            ));
        }
        let x = click_x.clamp(0, self.width as i32 - w as i32);
        let y = click_y.clamp(0, self.height as i32 - h as i32);
        let rooms = self.effective_room_ids();
        let mut room = rooms
            .get(click_y as usize)
            .and_then(|row| row.get(click_x as usize))
            .copied()
            .unwrap_or(0);
        if room == 0 {
            // Si la esquina cae sobre un muro, busca la sala más cercana
            // dentro de la huella de la loseta.
            let mut best: Option<(i32, u32)> = None;
            for fy in y..y + h as i32 {
                for fx in x..x + w as i32 {
                    let r = rooms
                        .get(fy as usize)
                        .and_then(|row| row.get(fx as usize))
                        .copied()
                        .unwrap_or(0);
                    if r == 0 {
                        continue;
                    }
                    let dist = (fx - click_x).abs() + (fy - click_y).abs();
                    if best.is_none_or(|(bd, _)| dist < bd) {
                        best = Some((dist, r));
                    }
                }
            }
            room = best.map(|(_, r)| r).unwrap_or(0);
        }
        // Si no hay ninguna sala en la huella, `room == 0`: al colocarla se
        // generará una sala nueva con suelo en las casillas que sean muro.
        let overlaps = self.room_tiles.iter().any(|rt| {
            if rt.room == room {
                return false;
            }
            let (ox, oy, ow, oh) = room_tile_rect_from(rt, &rooms);
            if ow == 0 || oh == 0 {
                return false;
            }
            x < ox + ow as i32 && x + w as i32 > ox && y < oy + oh as i32 && y + h as i32 > oy
        });
        if overlaps {
            return Err("La loseta se solapa con otra loseta de habitación.".to_string());
        }
        Ok(RoomTilePlacement {
            x,
            y,
            w,
            h,
            rotation,
            room,
        })
    }

    fn room_tile_preview_at(&self, x: i32, y: i32) -> Option<RoomTilePlacement> {
        let i = self.room_tile_choice?;
        let (name, _) = crate::map::room_tile::ROOM_TILE_IMAGES.get(i)?;
        self.room_tile_placement_for(name, self.rotation, x, y).ok()
    }

    /// Divide una loseta de habitación: las casillas de habitación dentro del
    /// rectángulo `(x0,y0)-(x1,y1)` pasan a una sala (ID) nueva. La imagen de
    /// la loseta y su rectángulo no cambian; solo cambia el ID lógico de esas
    /// casillas, de modo que la visión, la activación de monstruos y los muros
    /// de borde funcionan por habitación independiente.
    pub fn split_room_tile_rect(
        &mut self,
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
    ) -> Result<u32, String> {
        self.split_room_tile_rect_mode(x0, y0, x1, y1, false)
    }

    /// Como `split_room_tile_rect`, pero convierte la zona elegida en pasillo
    /// (sala 0) en vez de crear una sala nueva. El arte de la loseta se
    /// conserva y los pasillos contiguos no necesitan puertas entre sí.
    pub fn split_room_tile_rect_to_corridor(
        &mut self,
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
    ) -> Result<u32, String> {
        self.split_room_tile_rect_mode(x0, y0, x1, y1, true)
    }

    fn split_room_tile_rect_mode(
        &mut self,
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        to_corridor: bool,
    ) -> Result<u32, String> {
        self.ensure_room_grid();
        let rx0 = x0.min(x1);
        let rx1 = x0.max(x1);
        let ry0 = y0.min(y1);
        let ry1 = y0.max(y1);
        let rooms = self.effective_room_ids();
        let intersects = |rt: &crate::map::RoomTile| {
            let (tx, ty, tw, th) = room_tile_rect_from(rt, &rooms);
            tw > 0
                && th > 0
                && rx0 < tx + tw as i32
                && rx1 >= tx
                && ry0 < ty + th as i32
                && ry1 >= ty
        };
        let Some(tile_index) = self
            .room_tiles
            .iter()
            .position(|rt| {
                let (tx, ty, tw, th) = room_tile_rect_from(rt, &rooms);
                tw > 0
                    && th > 0
                    && rx0 >= tx
                    && rx0 < tx + tw as i32
                    && ry0 >= ty
                    && ry0 < ty + th as i32
            })
            .or_else(|| self.room_tiles.iter().position(intersects))
        else {
            return Err(
                "Empieza el rectángulo dentro de una loseta de habitación (iglesia, taberna, etc.)."
                    .to_string(),
            );
        };
        let rect = room_tile_rect_from(&self.room_tiles[tile_index], &rooms);
        let (tx, ty, tw, th) = rect;
        if tw == 0 || th == 0 {
            return Err("La loseta seleccionada no tiene un rectángulo válido.".to_string());
        }
        let sx0 = rx0.max(tx);
        let sx1 = rx1.min(tx + tw as i32 - 1);
        let sy0 = ry0.max(ty);
        let sy1 = ry1.min(ty + th as i32 - 1);
        if sx0 > sx1 || sy0 > sy1 {
            return Err("El rectángulo no toca la loseta seleccionada.".to_string());
        }
        let mut total_by_room: HashMap<u32, usize> = HashMap::new();
        for row in &rooms {
            for &room in row {
                if room > 0 {
                    *total_by_room.entry(room).or_default() += 1;
                }
            }
        }
        let passable = |cx: i32, cy: i32| -> bool {
            self.idx(cx, cy).is_some_and(|idx| {
                matches!(
                    self.tiles[idx],
                    Tile::Floor | Tile::Trap { .. } | Tile::Pit { .. } | Tile::Stairs
                ) && rooms[cy as usize][cx as usize] > 0
            })
        };
        let collect = |x_a: i32, x_b: i32, y_a: i32, y_b: i32| -> Vec<(i32, i32)> {
            let mut cells = Vec::new();
            for cy in y_a..=y_b {
                for cx in x_a..=x_b {
                    if passable(cx, cy) {
                        cells.push((cx, cy));
                    }
                }
            }
            cells
        };
        let full_width = sx0 == tx && sx1 == tx + tw as i32 - 1;
        let full_height = sy0 == ty && sy1 == ty + th as i32 - 1;
        let line_cut = (full_width && sy0 == sy1 && th >= 3)
            .then_some(0)
            .or_else(|| (full_height && sx0 == sx1 && tw >= 3).then_some(1));
        let mut cells = Vec::new();
        if let Some(axis) = line_cut {
            // Un arrastre en línea recta de borde a borde de la loseta se
            // interpreta como un corte: la loseta se parte en dos mitades y
            // la más pequeña (o la que no vacía una sala) recibe el ID nuevo.
            let (side_a, side_b) = if axis == 0 {
                let boundary = if sy0 > ty { sy0 } else { sy0 + 1 };
                (
                    collect(tx, tx + tw as i32 - 1, ty, boundary - 1),
                    collect(tx, tx + tw as i32 - 1, boundary, ty + th as i32 - 1),
                )
            } else {
                let boundary = if sx0 > tx { sx0 } else { sx0 + 1 };
                (
                    collect(tx, boundary - 1, ty, ty + th as i32 - 1),
                    collect(boundary, tx + tw as i32 - 1, ty, ty + th as i32 - 1),
                )
            };
            if side_a.is_empty() || side_b.is_empty() {
                return Err(
                    "La línea de corte debe dejar casillas a ambos lados de la loseta.".to_string(),
                );
            }
            let primary = self.room_tiles[tile_index].room;
            let has_primary = |side: &[(i32, i32)]| {
                side.iter()
                    .any(|&(cx, cy)| rooms[cy as usize][cx as usize] == primary)
            };
            let a_primary = has_primary(&side_a);
            let b_primary = has_primary(&side_b);
            let prefer_a = (!a_primary && b_primary)
                || (a_primary == b_primary && side_a.len() <= side_b.len());
            let candidates: Vec<Vec<(i32, i32)>> = if prefer_a {
                vec![side_a, side_b]
            } else {
                vec![side_b, side_a]
            };
            for side in candidates {
                let mut selected: HashMap<u32, usize> = HashMap::new();
                for &(cx, cy) in &side {
                    *selected.entry(rooms[cy as usize][cx as usize]).or_default() += 1;
                }
                let empties = selected
                    .iter()
                    .any(|(room, count)| total_by_room.get(room).copied().unwrap_or(0) <= *count);
                if !empties {
                    cells = side;
                    break;
                }
            }
            if cells.is_empty() {
                return Err(
                    "El corte dejaría una sala sin casillas; mueve la línea o usa un rectángulo."
                        .to_string(),
                );
            }
        } else {
            cells = collect(sx0, sx1, sy0, sy1);
        }
        if cells.is_empty() {
            return Err(
                "El rectángulo no contiene casillas de habitación de la loseta.".to_string(),
            );
        }
        let mut selected_by_room: HashMap<u32, usize> = HashMap::new();
        for &(cx, cy) in &cells {
            *selected_by_room
                .entry(rooms[cy as usize][cx as usize])
                .or_default() += 1;
        }
        for (room, selected) in &selected_by_room {
            if total_by_room.get(room).copied().unwrap_or(0) <= *selected {
                return Err(format!(
                    "El rectángulo abarcaría toda la sala {room}; deja al menos una casilla en su ID original."
                ));
            }
        }
        let target_room = if to_corridor {
            0
        } else {
            self.allocate_room_id()
        };
        let count = cells.len();
        self.push_history();
        for (cx, cy) in cells {
            self.room_ids[cy as usize][cx as usize] = target_room;
        }
        let old_rooms: Vec<u32> = selected_by_room.keys().copied().collect();
        let old_label = old_rooms
            .iter()
            .map(|r| r.to_string())
            .collect::<Vec<_>>()
            .join("/");
        self.status = if to_corridor {
            format!(
                "Loseta dividida: {count} casilla(s) pasan de sala {old_label} a pasillo (sala 0). El arte se conserva; los pasillos contiguos quedan conectados sin muro ni puerta."
            )
        } else {
            format!(
                "Loseta dividida: {count} casilla(s) pasan de sala {old_label} a la sala nueva {target_room}. La imagen sigue igual; pon una puerta en la línea divisoria."
            )
        };
        Ok(target_room)
    }

    /// Coloca la loseta de habitación elegida con un solo clic, ocupando toda
    /// su huella (esquina superior izquierda en la casilla clicada, ajustada
    /// al tablero si toca el borde).
    pub fn place_room_tile_at(&mut self, x: i32, y: i32) -> Result<(), String> {
        self.ensure_room_grid();
        let Some(i) = self.room_tile_choice else {
            let msg = "Elige una loseta de habitación en la paleta.".to_string();
            self.status = msg.clone();
            return Err(msg);
        };
        let Some((name, _)) = crate::map::room_tile::ROOM_TILE_IMAGES.get(i) else {
            let msg = "Loseta de habitación inválida.".to_string();
            self.status = msg.clone();
            return Err(msg);
        };
        let name = *name;
        let mut placement = match self.room_tile_placement_for(name, self.rotation, x, y) {
            Ok(p) => p,
            Err(err) => {
                self.status = err.clone();
                return Err(err);
            }
        };
        let new_room = placement.room == 0;
        if new_room {
            placement.room = self.allocate_room_id();
        }
        self.push_history();
        // La loseta genera suelo en las casillas que no lo tenían (muros o
        // bloqueos) y les asigna una sala: la existente de la huella o una
        // nueva. Las casillas que ya eran suelo conservan su id de sala.
        let mut generated = 0usize;
        for ly in 0..placement.h as i32 {
            for lx in 0..placement.w as i32 {
                let cx = placement.x + lx;
                let cy = placement.y + ly;
                let Some(idx) = self.idx(cx, cy) else {
                    continue;
                };
                match self.tiles[idx] {
                    Tile::Wall | Tile::Blocked => {
                        self.tiles[idx] = Tile::Floor;
                        self.room_ids[cy as usize][cx as usize] = placement.room;
                        self.tile_rotations.remove(&(cx, cy));
                        generated += 1;
                    }
                    _ => {
                        if self.room_ids[cy as usize][cx as usize] == 0 {
                            self.room_ids[cy as usize][cx as usize] = placement.room;
                        }
                    }
                }
            }
        }
        self.room_tiles.retain(|t| t.room != placement.room);
        self.room_tiles.push(crate::map::RoomTile {
            room: placement.room,
            image: name.to_string(),
            kind: crate::map::RoomTileKind::Normal,
            x: placement.x,
            y: placement.y,
            w: placement.w,
            h: placement.h,
            rotation: placement.rotation,
            doors: Vec::new(),
        });
        let suffix = if generated > 0 {
            format!(" · suelo generado: {generated} casillas")
        } else {
            String::new()
        };
        let room_label = if new_room {
            format!("nueva {}", placement.room)
        } else {
            placement.room.to_string()
        };
        self.status = format!(
            "Loseta {name} en sala {room_label}: ({}, {}) {}x{}, giro {}º{suffix}",
            placement.x, placement.y, placement.w, placement.h, placement.rotation
        );
        Ok(())
    }

    /// Gira 90º una loseta ya colocada bajo la casilla indicada. Intercambia
    /// ancho y alto de su rectángulo y la mantiene dentro del tablero.
    pub fn rotate_room_tile_at(&mut self, x: i32, y: i32) -> bool {
        self.ensure_room_grid();
        let rooms = self.effective_room_ids();
        let Some(pos) = self
            .room_tiles
            .iter()
            .position(|rt| rect_contains_cell(room_tile_rect_from(rt, &rooms), x, y))
        else {
            return false;
        };
        self.rotate_room_tile_index(pos)
    }

    fn rotate_room_tile_index(&mut self, pos: usize) -> bool {
        let Some(old) = self.room_tiles.get(pos).cloned() else {
            return false;
        };
        let new_rotation = (old.rotation + 90) % 360;
        let (base_x, base_y, base_w, base_h) = if old.w > 0 && old.h > 0 {
            (old.x, old.y, old.w, old.h)
        } else {
            let rooms = self.effective_room_ids();
            room_bbox_from_rooms(&rooms, old.room).unwrap_or((old.x, old.y, old.w, old.h))
        };
        let (w, h) = if base_w > 0 && base_h > 0 {
            (base_h, base_w)
        } else {
            (base_w, base_h)
        };
        if w as usize > self.width || h as usize > self.height {
            self.status = format!("La loseta {} no cabe girada en el tablero.", old.image);
            return false;
        }
        let nx = base_x.clamp(0, self.width as i32 - w as i32);
        let ny = base_y.clamp(0, self.height as i32 - h as i32);
        let rooms = self.effective_room_ids();
        let overlaps = self.room_tiles.iter().enumerate().any(|(i, rt)| {
            if i == pos {
                return false;
            }
            let (ox, oy, ow, oh) = if rt.w > 0 && rt.h > 0 {
                (rt.x, rt.y, rt.w, rt.h)
            } else {
                room_bbox_from_rooms(&rooms, rt.room).unwrap_or((rt.x, rt.y, rt.w, rt.h))
            };
            ow > 0
                && oh > 0
                && nx < ox + ow as i32
                && nx + w as i32 > ox
                && ny < oy + oh as i32
                && ny + h as i32 > oy
        });
        if overlaps {
            self.status = "No se puede girar: la loseta se solaparía con otra.".to_string();
            return false;
        }
        self.push_history();
        let tile = &mut self.room_tiles[pos];
        tile.rotation = new_rotation;
        tile.x = nx;
        tile.y = ny;
        tile.w = w;
        tile.h = h;
        self.status = format!(
            "Loseta {} girada a {}º ({}x{})",
            tile.image, tile.rotation, tile.w, tile.h
        );
        true
    }

    /// Marca o quita la casilla de salida / fin de misión ([EXIT]).
    pub fn toggle_exit_at(&mut self, x: i32, y: i32) {
        self.ensure_room_grid();
        if self.idx(x, y).is_none() {
            return;
        }
        self.push_history();
        if self.exit == Some((x, y)) {
            self.exit = None;
            self.exit_suffix.clear();
            self.status = "Salida / fin de misión quitada.".to_string();
            return;
        }
        if let Some(i) = self.idx(x, y)
            && matches!(self.tiles[i], Tile::Wall | Tile::Blocked)
        {
            self.tiles[i] = Tile::Floor;
            let room = self.floor_room_for(x, y);
            self.room_ids[y as usize][x as usize] = room;
            self.reconcile_room_components();
        }
        self.exit = Some((x, y));
        self.exit_suffix.clear();
        self.exit_requires = crate::map::ExitRequirement::Free;
        self.status = format!("Salida / fin de misión en ({x}, {y}).");
    }

    fn edge_for_cell_side(&self, x: i32, y: i32, side: u8) -> Option<(i32, i32, u8)> {
        let (ex, ey, dir) = match side % 4 {
            0 => (x, y, 0u8),
            1 => (x, y, 1u8),
            2 => (x - 1, y, 0u8),
            3 => (x, y - 1, 1u8),
            _ => return None,
        };
        self.edge_cells_in_bounds(ex, ey, dir)
            .then_some((ex, ey, dir))
    }

    fn edge_cells_in_bounds(&self, ex: i32, ey: i32, dir: u8) -> bool {
        if self.idx(ex, ey).is_none() {
            return false;
        }
        let (nx, ny) = if dir == 0 { (ex + 1, ey) } else { (ex, ey + 1) };
        self.idx(nx, ny).is_some()
    }

    /// Coloca o quita una puerta de borde en el lado indicado alrededor de la
    /// casilla `(x, y)`. `rotation` usa 0=E, 90=S, 180=O, 270=N y normaliza
    /// los bordes Oeste/Norte a la casilla vecina.
    pub fn toggle_door_edge_at(
        &mut self,
        x: i32,
        y: i32,
        secret: bool,
        rotation: u16,
    ) -> Result<(), String> {
        self.toggle_door_edge_kind_at(x, y, secret, false, rotation)
    }

    /// Como `toggle_door_edge_at`, pero distingue puertas dobles. Si ya hay
    /// una puerta en ese borde del mismo tipo se quita; si es de otro tipo se
    /// convierte (normal, secreta o doble).
    pub fn toggle_door_edge_kind_at(
        &mut self,
        x: i32,
        y: i32,
        secret: bool,
        double: bool,
        rotation: u16,
    ) -> Result<(), String> {
        self.toggle_door_edge_styled_at(
            x,
            y,
            secret,
            double,
            crate::map::DoorKind::Normal,
            rotation,
        )
    }

    /// Coloca, quita o convierte una puerta de borde con su estilo visual
    /// (normal, entrada, salida, piedra, grande o enrejada).
    pub fn toggle_door_edge_styled_at(
        &mut self,
        x: i32,
        y: i32,
        secret: bool,
        double: bool,
        door_kind: crate::map::DoorKind,
        rotation: u16,
    ) -> Result<(), String> {
        let side = ((rotation / 90) % 4) as u8;
        let Some((ex, ey, dir)) = self.edge_for_cell_side(x, y, side) else {
            let msg = "La puerta quedaría fuera del tablero.".to_string();
            self.status = msg.clone();
            return Err(msg);
        };
        let kind = match (secret, double) {
            (true, _) => "secreta",
            (_, true) => "doble",
            _ => door_kind.token().unwrap_or("normal"),
        };
        if let Some(pos) = self
            .doors
            .iter()
            .position(|d| d.x == ex && d.y == ey && d.dir == dir)
        {
            self.push_history();
            if self.doors[pos].secret == secret
                && self.doors[pos].double == double
                && self.doors[pos].kind == door_kind
            {
                self.doors.remove(pos);
                self.status = format!(
                    "Puerta quitada en ({ex},{ey}) borde {}",
                    edge_side_label(if dir == 0 { 0 } else { 1 })
                );
            } else {
                let door = &mut self.doors[pos];
                door.secret = secret;
                door.was_secret = secret;
                door.double = double;
                door.kind = door_kind;
                self.status = format!(
                    "Puerta convertida a {kind} en ({ex},{ey}) borde {}",
                    edge_side_label(if dir == 0 { 0 } else { 1 })
                );
            }
        } else {
            self.push_history();
            self.doors.push(crate::map::map::DoorEdge {
                x: ex,
                y: ey,
                dir,
                open: false,
                secret,
                was_secret: secret,
                double,
                kind: door_kind,
            });
            self.status = format!(
                "Puerta {kind} en ({ex},{ey}) borde {}",
                edge_side_label(if dir == 0 { 0 } else { 1 })
            );
        }
        Ok(())
    }

    /// Borra la puerta (o pareja de puerta doble contigua) en `index`,
    /// junto con su cerradura si la tenía. No registra historial.
    fn remove_door_edge_at(&mut self, index: usize) -> Option<(i32, i32, u8)> {
        let target = self.doors.get(index)?.clone();
        let mut edges = vec![(target.x, target.y, target.dir)];
        if target.double {
            loop {
                let before = edges.len();
                for d in &self.doors {
                    let edge = (d.x, d.y, d.dir);
                    if !d.double || d.dir != target.dir || edges.contains(&edge) {
                        continue;
                    }
                    let adjacent = edges.iter().any(|&(ex, ey, edir)| {
                        edir == d.dir
                            && if d.dir == 0 {
                                d.x == ex && (d.y - ey).abs() == 1
                            } else {
                                d.y == ey && (d.x - ex).abs() == 1
                            }
                    });
                    if adjacent {
                        edges.push(edge);
                    }
                }
                if edges.len() == before {
                    break;
                }
            }
        }
        self.doors.retain(|d| !edges.contains(&(d.x, d.y, d.dir)));
        self.locks.retain(|l| !edges.contains(&(l.x, l.y, l.dir)));
        self.clear_selection();
        Some((target.x, target.y, target.dir))
    }

    /// Borra la puerta de borde bajo el cursor (con su pareja si es doble).
    pub fn erase_door_at_pixel(&mut self, mx: f32, my: f32) -> bool {
        let Some(index) = door_hit_at_pixel(self, mx, my) else {
            return false;
        };
        self.push_history();
        if let Some((x, y, dir)) = self.remove_door_edge_at(index) {
            self.status = format!(
                "Puerta borrada en ({x},{y}) borde {}.",
                edge_side_label(if dir == 0 { 0 } else { 1 })
            );
            true
        } else {
            false
        }
    }

    /// Coloca o quita una puerta doble: dos puertas de borde adyacentes en
    /// la misma pared, de modo que ocupa dos casillas seguidas (dos cuadros
    /// amarillos en el editor). `rotation` usa 0=E, 90=S, 180=O, 270=N.
    pub fn toggle_double_door_at(&mut self, x: i32, y: i32, rotation: u16) -> Result<(), String> {
        let side = ((rotation / 90) % 4) as u8;
        let Some(first) = self.edge_for_cell_side(x, y, side) else {
            let msg = "La puerta doble quedaría fuera del tablero.".to_string();
            self.status = msg.clone();
            return Err(msg);
        };
        let (second, nx, ny) = {
            let positive = if side.is_multiple_of(2) {
                (x, y + 1)
            } else {
                (x + 1, y)
            };
            let negative = if side.is_multiple_of(2) {
                (x, y - 1)
            } else {
                (x - 1, y)
            };
            if let Some(edge) = self.edge_for_cell_side(positive.0, positive.1, side) {
                (edge, positive.0, positive.1)
            } else if let Some(edge) = self.edge_for_cell_side(negative.0, negative.1, side) {
                (edge, negative.0, negative.1)
            } else {
                let msg = "La puerta doble no cabe en el tablero.".to_string();
                self.status = msg.clone();
                return Err(msg);
            }
        };
        let targets = [first, second];
        let both_present = targets.iter().all(|&(ex, ey, dir)| {
            self.doors
                .iter()
                .any(|d| d.x == ex && d.y == ey && d.dir == dir)
        });
        let both_double = targets.iter().all(|&(ex, ey, dir)| {
            self.doors
                .iter()
                .any(|d| d.x == ex && d.y == ey && d.dir == dir && d.double)
        });
        self.push_history();
        if both_present && both_double {
            self.doors.retain(|d| {
                !targets
                    .iter()
                    .any(|&(ex, ey, dir)| d.x == ex && d.y == ey && d.dir == dir)
            });
            self.status = format!("Puerta doble quitada en ({x},{y}) y ({nx},{ny}).");
        } else {
            for (ex, ey, dir) in targets {
                if let Some(door) = self
                    .doors
                    .iter_mut()
                    .find(|d| d.x == ex && d.y == ey && d.dir == dir)
                {
                    door.secret = false;
                    door.was_secret = false;
                    door.double = true;
                } else {
                    self.doors.push(crate::map::map::DoorEdge {
                        x: ex,
                        y: ey,
                        dir,
                        open: false,
                        secret: false,
                        was_secret: false,
                        double: true,
                        kind: Default::default(),
                    });
                }
            }
            self.status = format!(
                "Puerta doble en ({x},{y}) y ({nx},{ny}) borde {}.",
                edge_side_label(side)
            );
        }
        Ok(())
    }

    /// Coloca un túnel de hielo o una trampilla enlazando dos casillas con
    /// dos clics. Un clic sobre una casilla ya enlazada quita su enlace.
    fn place_link_at(&mut self, x: i32, y: i32) {
        if self.idx(x, y).is_none() {
            return;
        }
        let tunnel = self.brush == Brush::IceTunnel;
        let label = if tunnel {
            "Túnel de hielo"
        } else {
            "Trampilla"
        };
        if let Some((sx, sy)) = self.link_start.take() {
            if (sx, sy) == (x, y) {
                self.status = format!("{label}: enlace cancelado.");
                return;
            }
            self.push_history();
            if tunnel {
                self.tunnels.retain(|t| {
                    !((t.ax == sx && t.ay == sy)
                        || (t.bx == sx && t.by == sy)
                        || (t.ax == x && t.ay == y)
                        || (t.bx == x && t.by == y))
                });
                self.tunnels.push(crate::map::map::TunnelLink {
                    ax: sx,
                    ay: sy,
                    bx: x,
                    by: y,
                });
            } else {
                self.trapdoors.retain(|t| {
                    !((t.ax == sx && t.ay == sy)
                        || (t.bx == sx && t.by == sy)
                        || (t.ax == x && t.ay == y)
                        || (t.bx == x && t.by == y))
                });
                self.trapdoors.push(crate::map::map::TrapdoorLink {
                    ax: sx,
                    ay: sy,
                    bx: x,
                    by: y,
                });
            }
            self.status = format!("{label}: ({sx},{sy}) ↔ ({x},{y}).");
            return;
        }
        let existing = if tunnel {
            self.tunnels
                .iter()
                .position(|t| (t.ax == x && t.ay == y) || (t.bx == x && t.by == y))
        } else {
            None
        };
        let existing = existing.or_else(|| {
            if tunnel {
                None
            } else {
                self.trapdoors
                    .iter()
                    .position(|t| (t.ax == x && t.ay == y) || (t.bx == x && t.by == y))
            }
        });
        if let Some(pos) = existing {
            self.push_history();
            if tunnel {
                self.tunnels.remove(pos);
            } else {
                self.trapdoors.remove(pos);
            }
            self.status = format!("{label} quitada de ({x},{y}).");
        } else {
            self.link_start = Some((x, y));
            self.status = format!("{label}: primer extremo en ({x},{y}); haz clic en el otro.");
        }
    }

    /// Coloca A o B de un portal A → B de un solo sentido. Con una A
    /// pendiente, el clic con la brocha B crea el enlace. Un clic sobre una
    /// casilla que ya es extremo de un portal quita ese enlace.
    pub fn place_portal_at(&mut self, x: i32, y: i32, as_destination: bool) {
        if self.idx(x, y).is_none() {
            return;
        }
        if let Some(pos) = self
            .portals
            .iter()
            .position(|p| (p.ax == x && p.ay == y) || (p.bx == x && p.by == y))
        {
            self.push_history();
            let p = self.portals.remove(pos);
            if self.portal_start == Some((x, y)) {
                self.portal_start = None;
            }
            self.status = format!(
                "Portal quitado en ({x},{y}): era {} de A ({},{}) → B ({},{}).",
                if p.ax == x && p.ay == y { "A" } else { "B" },
                p.ax,
                p.ay,
                p.bx,
                p.by
            );
            return;
        }
        if !as_destination {
            self.portal_start = Some((x, y));
            self.status = format!(
                "Teletransporte A en ({x},{y}): elige Teletransporte B para marcar el destino."
            );
            return;
        }
        let Some((ax, ay)) = self.portal_start else {
            self.status = "Coloca primero un Teletransporte A en la casilla de origen.".to_string();
            return;
        };
        if (ax, ay) == (x, y) {
            self.status = "A y B deben ocupar casillas distintas.".to_string();
            return;
        }
        self.push_history();
        self.portals
            .retain(|p| !((p.ax == ax && p.ay == ay) || (p.ax == x && p.ay == y)));
        self.portals.push(crate::map::PortalLink {
            ax,
            ay,
            bx: x,
            by: y,
        });
        self.portal_start = None;
        self.status = format!("Teletransporte A ({ax},{ay}) → B ({x},{y}) (un solo sentido).");
    }

    /// Gira 90º (horario) una puerta existente alrededor de la casilla
    /// indicada, normalizando el lado Oeste/Norte a la casilla vecina.
    pub fn rotate_door_at(&mut self, x: i32, y: i32) -> bool {
        let mut found: Option<(usize, u8)> = None;
        for side in 0..4u8 {
            let Some((ex, ey, dir)) = self.edge_for_cell_side(x, y, side) else {
                continue;
            };
            if let Some(pos) = self
                .doors
                .iter()
                .position(|d| d.x == ex && d.y == ey && d.dir == dir)
            {
                found = Some((pos, side));
                break;
            }
        }
        let Some((pos, side)) = found else {
            return false;
        };
        let new_side = (side + 1) % 4;
        let Some((nx, ny, ndir)) = self.edge_for_cell_side(x, y, new_side) else {
            self.status = "No se puede girar: la puerta quedaría fuera del tablero.".to_string();
            return false;
        };
        let duplicate = self
            .doors
            .iter()
            .enumerate()
            .any(|(i, d)| i != pos && d.x == nx && d.y == ny && d.dir == ndir);
        if duplicate {
            self.status = "Ya hay una puerta en ese borde.".to_string();
            return false;
        }
        self.push_history();
        let door = &mut self.doors[pos];
        door.x = nx;
        door.y = ny;
        door.dir = ndir;
        self.status = format!(
            "Puerta girada a borde {} en ({nx},{ny})",
            edge_side_label(new_side)
        );
        true
    }

    pub fn furniture_rotation_at(&self, x: i32, y: i32) -> u16 {
        self.furniture_rotations.get(&(x, y)).copied().unwrap_or(0)
    }

    /// Huella base (sin rotar) del mueble: la cargada del mapa si existe,
    /// o la derivada del PNG/tabla canónica para los colocados en el editor.
    fn base_footprint(&self, f: &EditorFurniture) -> (u32, u32) {
        self.furniture_footprints
            .get(&(f.x, f.y))
            .copied()
            .unwrap_or_else(|| editor_furniture_base_size(&f.name))
    }

    fn furniture_covers(&self, f: &EditorFurniture, x: i32, y: i32) -> bool {
        let (bw, bh) = self.base_footprint(f);
        let (w, h) = rotated_footprint(bw, bh, self.furniture_rotation_at(f.x, f.y));
        x >= f.x && y >= f.y && x < f.x + w as i32 && y < f.y + h as i32
    }

    fn furniture_index_at(&self, x: i32, y: i32) -> Option<usize> {
        self.furniture
            .iter()
            .position(|f| self.furniture_covers(f, x, y))
    }

    /// Gira 90º un mueble/capa ya colocado bajo la casilla indicada.
    pub fn rotate_furniture_at(&mut self, x: i32, y: i32) -> bool {
        let Some(pos) = self.furniture_index_at(x, y) else {
            return false;
        };
        let anchor = (self.furniture[pos].x, self.furniture[pos].y);
        let current = self.furniture_rotation_at(anchor.0, anchor.1);
        let next = (current + 90) % 360;
        let name = self.furniture[pos].name.clone();
        let (bw, bh) = self.base_footprint(&self.furniture[pos]);
        self.push_history();
        self.furniture_rotations.insert(anchor, next);
        self.furniture_explicit_rotation.insert(anchor);
        let (w, h) = rotated_footprint(bw, bh, next);
        self.status = format!("{name} girado a {next}º ({w}x{h})");
        true
    }

    pub fn slug(&self) -> Result<String, String> {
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
        Ok(slug)
    }

    /// Carpeta de la campaña actual (`maps/<slug>/`). Si la misión se cargó
    /// desde una carpeta existente, manda esa carpeta.
    pub fn campaign_slug(&self) -> Result<String, String> {
        if self.kind == EditorKind::Campaign
            && let Some(path) = &self.loaded_path
        {
            let normalized = path.replace('\\', "/");
            if let Some(rest) = normalized.strip_prefix("maps/")
                && let Some((folder, _)) = rest.split_once('/')
                && !folder.is_empty()
            {
                return Ok(folder.to_string());
            }
        }
        self.slug()
    }

    pub fn campaign_meta(&self) -> crate::map::campaign::CampaignMeta {
        crate::map::campaign::CampaignMeta {
            title: self.campaign_title.clone(),
            description: self.campaign_description.clone(),
            story: self.campaign_story.clone(),
            rules: self.campaign_rules.clone(),
            notes: self.campaign_notes.clone(),
            new_cards: self.campaign_new_cards.clone(),
        }
    }

    /// Ruta final según el tipo elegido (misión suelta o misión de campaña).
    /// Si la misión se cargó para editar, se mantiene exactamente su archivo.
    pub fn target_path(&self) -> Result<String, String> {
        if let Some(path) = &self.loaded_path {
            return Ok(path.clone());
        }
        let slug = self.slug()?;
        Ok(match self.kind {
            EditorKind::Mission => format!("maps/{slug}.txt"),
            EditorKind::Campaign => {
                format!(
                    "maps/{slug}/mision{:02}.txt",
                    self.mission_slot.clamp(1, 99)
                )
            }
        })
    }

    pub fn save(&self) -> Result<String, String> {
        let content = self.render_map()?;
        let relative = self.target_path()?;
        // Resuelve la ruta de escritura respecto al proyecto aunque el juego
        // se haya lanzado desde otro directorio de trabajo.
        let write_path = project_write_path(&relative);
        let mission_path = write_path.to_string_lossy().to_string();
        // Valida que el motor lo acepta con la ruta real de destino.
        crate::map::Map::parse_with_base(&content, &mission_path)
            .map_err(|e| format!("Mapa inválido: {e}"))?;
        if let Some(parent) = write_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("No se pudo crear la carpeta: {e}"))?;
        }
        std::fs::write(&write_path, content).map_err(|e| format!("No se pudo guardar: {e}"))?;
        if self.kind == EditorKind::Campaign && self.campaign_meta_owned {
            let slug = self.campaign_slug()?;
            crate::map::campaign::save_meta(&slug, &self.campaign_meta())?;
        }
        Ok(relative)
    }

    /// Guarda una copia temporal del estado actual para probarlo sin
    /// convertirlo todavía en la misión final.
    pub fn playtest(&self) -> Result<String, String> {
        let content = self.render_map()?;
        let path = std::env::temp_dir()
            .join("rolegame_editor_playtest.txt")
            .to_string_lossy()
            .to_string();
        crate::map::Map::parse_with_base(&content, &path)
            .map_err(|e| format!("Mapa inválido: {e}"))?;
        std::fs::write(&path, content).map_err(|e| format!("No se pudo probar: {e}"))?;
        Ok(path)
    }
}

fn extract_mission_title(content: &str, path: &str) -> String {
    let mut first_comment: Option<String> = None;
    for raw in content.lines().take(20) {
        let t = raw.trim();
        if t.is_empty() {
            continue;
        }
        if !t.starts_with('#') {
            continue;
        }
        let text = t.trim_start_matches('#').trim();
        if text.is_empty() {
            continue;
        }
        let lower = text.to_lowercase();
        let is_mission_line = lower.starts_with("mision") || lower.starts_with("misión");
        let title = if let Some((_, rest)) = text.split_once(" - ") {
            rest.trim().to_string()
        } else {
            text.to_string()
        };
        if is_mission_line {
            return title;
        }
        if first_comment.is_none() {
            first_comment = Some(title);
        }
    }
    if let Some(title) = first_comment {
        return title;
    }
    std::path::Path::new(path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Misión")
        .replace('_', " ")
}

const TREASURE_KIND_COUNT: u8 = 7;

fn treasure_kind(tr: &SpecialTreasure) -> u8 {
    if tr.scroll.is_some() {
        1
    } else if tr.weapon.is_some() {
        2
    } else if tr.armor.is_some() {
        3
    } else if tr.artifact.is_some() {
        4
    } else if tr.equipment.is_some() {
        5
    } else if tr.reagent.is_some() {
        6
    } else {
        0
    }
}

fn treasure_kind_label(kind: u8) -> &'static str {
    match kind {
        0 => "Oro / Poción",
        1 => "Pergamino",
        2 => "Arma",
        3 => "Armadura",
        4 => "Artefacto",
        5 => "Equipo especial",
        6 => "Reactivo",
        _ => "?",
    }
}

fn set_treasure_kind(tr: &mut SpecialTreasure, kind: u8) {
    tr.gold = 0;
    tr.scroll = None;
    tr.potion = None;
    tr.weapon = None;
    tr.armor = None;
    tr.artifact = None;
    tr.equipment = None;
    tr.equipment_count = 0;
    tr.random_potion = false;
    tr.reagent = None;
    match kind % TREASURE_KIND_COUNT {
        0 => tr.gold = 50,
        1 => tr.scroll = Some("Bola de Fuego".to_string()),
        2 => tr.weapon = Some("Espada larga".to_string()),
        3 => tr.armor = Some("borin".to_string()),
        4 => tr.artifact = Some("retorno".to_string()),
        5 => {
            tr.equipment = Some("abrojos".to_string());
            tr.equipment_count = 1;
        }
        _ => tr.reagent = Some("flor_misteriosa".to_string()),
    }
}

fn clean_treasure_label(label: &str) -> String {
    let trimmed = label.trim();
    if trimmed.is_empty() {
        "Cofre".to_string()
    } else {
        trimmed.replace(',', " ")
    }
}

fn treasure_directive_line(tr: &SpecialTreasure) -> String {
    let room = tr.room;
    let label = clean_treasure_label(&tr.label);
    match treasure_kind(tr) {
        0 => {
            let mut line = format!("Treasure, {room}, {label}, {}", tr.gold);
            if tr.random_potion {
                line.push_str(", Poción al azar");
            } else if let Some(potion) = &tr.potion {
                line.push_str(&format!(", {potion}"));
            }
            line
        }
        1 => format!(
            "Scroll, {room}, {label}, {}",
            tr.scroll.as_deref().unwrap_or("Bola de Fuego")
        ),
        2 => format!(
            "Weapon, {room}, {label}, {}",
            tr.weapon.as_deref().unwrap_or("Espada larga")
        ),
        3 => format!(
            "Armor, {room}, {label}, {}",
            tr.armor.as_deref().unwrap_or("borin")
        ),
        4 => format!(
            "Artifact, {room}, {label}, {}",
            tr.artifact.as_deref().unwrap_or("retorno")
        ),
        5 => {
            let id = tr.equipment.as_deref().unwrap_or("abrojos");
            let count = tr.equipment_count.max(1);
            if count > 1 {
                format!("Equipment, {room}, {label}, {id}, {count}")
            } else {
                format!("Equipment, {room}, {label}, {id}")
            }
        }
        _ => format!(
            "Reagent, {room}, {label}, {}",
            tr.reagent.as_deref().unwrap_or("flor_misteriosa")
        ),
    }
}

fn treasure_summary(tr: &SpecialTreasure) -> String {
    let label = clean_treasure_label(&tr.label);
    let content = match treasure_kind(tr) {
        0 => {
            let mut s = format!("{} oro", tr.gold);
            if tr.random_potion {
                s.push_str(" + poción al azar");
            } else if let Some(potion) = &tr.potion {
                s.push_str(&format!(" + {potion}"));
            }
            s
        }
        1 => format!(
            "Pergamino: {}",
            tr.scroll.as_deref().unwrap_or("(sin hechizo)")
        ),
        2 => format!("Arma: {}", tr.weapon.as_deref().unwrap_or("(sin arma)")),
        3 => format!(
            "Armadura: {}",
            tr.armor.as_deref().unwrap_or("(sin armadura)")
        ),
        4 => format!(
            "Artefacto: {}",
            tr.artifact.as_deref().unwrap_or("(sin artefacto)")
        ),
        5 => format!(
            "Equipo: {} x{}",
            tr.equipment.as_deref().unwrap_or("(sin equipo)"),
            tr.equipment_count.max(1)
        ),
        _ => format!(
            "Reactivo: {}",
            tr.reagent.as_deref().unwrap_or("(sin reactivo)")
        ),
    };
    format!("Sala {} · {} · {}", tr.room, label, content)
}

fn treasure_field_value(tr: &SpecialTreasure, field: u8) -> String {
    match field {
        1 => tr.room.to_string(),
        2 => tr.label.clone(),
        3 => treasure_kind_label(treasure_kind(tr)).to_string(),
        4 => match treasure_kind(tr) {
            0 => tr.gold.to_string(),
            1 => tr.scroll.clone().unwrap_or_default(),
            2 => tr.weapon.clone().unwrap_or_default(),
            3 => tr.armor.clone().unwrap_or_default(),
            4 => tr.artifact.clone().unwrap_or_default(),
            5 => tr.equipment.clone().unwrap_or_default(),
            _ => tr.reagent.clone().unwrap_or_default(),
        },
        5 => match treasure_kind(tr) {
            0 => {
                if tr.random_potion {
                    "azar".to_string()
                } else {
                    tr.potion.clone().unwrap_or_default()
                }
            }
            5 => tr.equipment_count.max(1).to_string(),
            _ => String::new(),
        },
        _ => String::new(),
    }
}

fn treasure_edit_label(tr: &SpecialTreasure, field: u8) -> String {
    match field {
        1 => "Sala (1-35)".to_string(),
        2 => "Etiqueta del tesoro (p. ej. Cofre, Armero)".to_string(),
        3 => "Tipo de tesoro (selector)".to_string(),
        4 => match treasure_kind(tr) {
            0 => "Oro (número de monedas)".to_string(),
            1 => "Hechizo del pergamino".to_string(),
            2 => "Arma que entrega".to_string(),
            3 => "Id de armadura (borin, shield, helmet...)".to_string(),
            4 => "Id de artefacto (retorno, estrella, hechizos...)".to_string(),
            5 => "Id de equipo (abrojos, smoke_bomb, reagent_case...)".to_string(),
            _ => "Id de reactivo (flor_misteriosa, planta_sagrada...)".to_string(),
        },
        5 => match treasure_kind(tr) {
            0 => "Poción extra (vacío = ninguna; 'azar' = aleatoria)".to_string(),
            5 => "Cantidad de equipo".to_string(),
            _ => "Sin opción extra".to_string(),
        },
        _ => String::new(),
    }
}

fn apply_treasure_edit(tr: &mut SpecialTreasure, field: u8, text: &str) -> Result<(), String> {
    match field {
        1 => {
            let room: u32 = text
                .trim()
                .parse()
                .map_err(|_| "Sala inválida: escribe un número del 1 al 35.".to_string())?;
            if !(1..=35).contains(&room) {
                return Err("La sala debe estar entre 1 y 35.".into());
            }
            tr.room = room;
        }
        2 => {
            let cleaned = text.trim().replace(',', " ");
            if cleaned.is_empty() {
                return Err("La etiqueta no puede estar vacía.".into());
            }
            tr.label = cleaned.chars().take(48).collect();
        }
        4 => match treasure_kind(tr) {
            0 => {
                tr.gold = text
                    .trim()
                    .parse()
                    .map_err(|_| "Oro inválido: escribe un número.".to_string())?;
            }
            1 => {
                let sp = crate::entity::shared::spell::by_name(text)
                    .ok_or_else(|| format!("Hechizo desconocido: '{}'", text.trim()))?;
                tr.scroll = Some(sp.name);
            }
            2 => {
                let weapon = crate::entity::shared::weapon::by_name(text)
                    .ok_or_else(|| format!("Arma desconocida: '{}'", text.trim()))?;
                tr.weapon = Some(weapon.name);
            }
            3 => {
                let item = crate::game::shop::armor_item(text)
                    .ok_or_else(|| format!("Armadura desconocida: '{}'", text.trim()))?;
                tr.armor = Some(item.id);
            }
            4 => {
                let id = text.trim().to_ascii_lowercase();
                if !crate::map::map::is_known_artifact(&id) {
                    return Err(format!("Artefacto desconocido: '{}'", text.trim()));
                }
                tr.artifact = Some(id);
            }
            5 => {
                let id = crate::game::shop::special_equipment_id(text)
                    .ok_or_else(|| format!("Equipo desconocido: '{}'", text.trim()))?;
                tr.equipment = Some(id.to_string());
                if tr.equipment_count == 0 {
                    tr.equipment_count = 1;
                }
            }
            _ => {
                let reagent = crate::game::alchemy::ReagentKind::from_id(text)
                    .ok_or_else(|| format!("Reactivo desconocido: '{}'", text.trim()))?;
                tr.reagent = Some(reagent.id().to_string());
            }
        },
        5 => match treasure_kind(tr) {
            0 => {
                let trimmed = text.trim();
                let norm = crate::game::cartas::normalizar(trimmed);
                if trimmed.is_empty() || matches!(norm.as_str(), "ninguna" | "ninguno" | "no" | "-")
                {
                    tr.potion = None;
                    tr.random_potion = false;
                } else if matches!(
                    norm.as_str(),
                    "alquimia" | "pocion al azar" | "al azar" | "azar" | "random"
                ) {
                    tr.potion = None;
                    tr.random_potion = true;
                } else {
                    let potion = crate::entity::shared::potion::by_name(trimmed)
                        .ok_or_else(|| format!("Poción desconocida: '{}'", trimmed))?;
                    tr.potion = Some(potion.name);
                    tr.random_potion = false;
                }
            }
            5 => {
                let count: u32 = text
                    .trim()
                    .parse()
                    .map_err(|_| "Cantidad inválida: escribe un número >= 1.".to_string())?;
                if count == 0 {
                    return Err("La cantidad debe ser como mínimo 1.".into());
                }
                tr.equipment_count = count;
            }
            _ => return Err("Este tipo de tesoro no tiene opción extra.".into()),
        },
        _ => {}
    }
    Ok(())
}

fn empty_treasure(room: u32, label: &str) -> SpecialTreasure {
    SpecialTreasure {
        room,
        label: label.to_string(),
        gold: 0,
        scroll: None,
        potion: None,
        weapon: None,
        armor: None,
        artifact: None,
        equipment: None,
        equipment_count: 0,
        random_potion: false,
        reagent: None,
    }
}

fn treasure_kind_options() -> Vec<SelectorOption> {
    (0..TREASURE_KIND_COUNT)
        .map(|kind| SelectorOption {
            value: kind.to_string(),
            label: treasure_kind_label(kind).to_string(),
        })
        .collect()
}

fn treasure_room_options() -> Vec<SelectorOption> {
    (1..=35)
        .map(|room| SelectorOption {
            value: room.to_string(),
            label: format!("Sala {room}"),
        })
        .collect()
}

fn spell_selector_options() -> Vec<SelectorOption> {
    crate::entity::shared::spell::catalog()
        .into_iter()
        .map(|spell| SelectorOption {
            value: spell.name.clone(),
            label: spell.name,
        })
        .collect()
}

fn weapon_selector_options() -> Vec<SelectorOption> {
    use crate::entity::shared::weapon as w;
    let mut seen = HashSet::new();
    [
        w::dagger(),
        w::short_sword(),
        w::broad_sword(),
        w::long_sword(),
        w::small_axe(),
        w::dwarven_axe(),
        w::battle_axe(),
        w::war_hammer(),
        w::rapier(),
        w::staff(),
        w::wand(),
        w::bow(),
        w::crossbow(),
        w::azote_de_orcos(),
        w::baculo_magico(),
        w::filo_del_espiritu(),
        w::espada_larga_fortuna(),
        w::magic_throwing_dagger(),
        w::filo_del_fantasma(),
        w::hoja_fantasma(),
        w::baston_del_mago(),
        w::arco_elfico_venganza(),
        w::lanza_de_dragon(),
        w::espada_larga_hueso(),
        w::hacha_batalla_hielo(),
        w::lanza_reina_hielo(),
    ]
    .into_iter()
    .filter_map(|weapon| {
        let key = weapon.name.to_lowercase();
        seen.insert(key).then(|| SelectorOption {
            value: weapon.name.clone(),
            label: weapon.name,
        })
    })
    .collect()
}

fn armor_selector_options() -> Vec<SelectorOption> {
    const ARMOR_IDS: &[&str] = &[
        "helmet",
        "shield",
        "escudo_alba",
        "mail",
        "bracers",
        "plate",
        "borin",
        "wild_bracers",
        "tiara_gema",
        "girdle",
        "gauntlets",
        "corona_sombras",
        "hierro_frio",
        "escudo_pinchos",
        "elethorn",
    ];
    ARMOR_IDS
        .iter()
        .filter_map(|id| {
            let item = crate::game::shop::armor_item(id)?;
            Some(SelectorOption {
                value: (*id).to_string(),
                label: format!("{} ({})", item.name, id),
            })
        })
        .collect()
}

fn artifact_selector_options() -> Vec<SelectorOption> {
    crate::map::map::KNOWN_ARTIFACTS
        .iter()
        .map(|id| SelectorOption {
            value: (*id).to_string(),
            label: format!("{} ({})", crate::game::board::artifact_display_name(id), id),
        })
        .collect()
}

fn equipment_selector_options() -> Vec<SelectorOption> {
    const EQUIPMENT_IDS: &[&str] = &[
        "abrojos",
        "smoke_bomb",
        "reagent_case",
        "water_orb",
        "tools",
        "bandolier",
    ];
    EQUIPMENT_IDS
        .iter()
        .map(|id| SelectorOption {
            value: (*id).to_string(),
            label: format!("{} ({})", crate::game::shop::special_equipment_name(id), id),
        })
        .collect()
}

fn reagent_selector_options() -> Vec<SelectorOption> {
    use crate::game::alchemy::ReagentKind;
    [
        ReagentKind::MysteriousFlower,
        ReagentKind::SacredPlant,
        ReagentKind::UnknownIngredient,
    ]
    .into_iter()
    .map(|kind| SelectorOption {
        value: kind.id().to_string(),
        label: format!("{} ({})", kind.name(), kind.id()),
    })
    .collect()
}

fn potion_selector_options() -> Vec<SelectorOption> {
    use crate::entity::shared::potion;
    const POTION_NAMES: &[&str] = &[
        "Poción curativa",
        "Poción de curación",
        "Poción de curación mayor",
        "Poción heroica",
        "Poción de defensa",
        "Poción de fuerza",
        "Poción de velocidad",
        "Poción de magia",
        "Poción de sabiduría ancestral",
        "Elixir de pasos de araña",
        "Poción de sangre de serpiente",
        "Poción de Restablecimiento",
        "Poción de Restauración",
        "Elixir de Vida",
        "Poción de Calidez",
        "Poción de Resistencia Mágica",
        "Poción de Furia de Batalla",
        "Poción de Fuerza Gélida",
        "Poción de Rejuvenecimiento",
        "Poción de Piel Congelada",
        "Poción de Curación de la Maldición",
        "Poción de Destreza",
        "Poción de Visión",
    ];
    let mut seen = HashSet::new();
    POTION_NAMES
        .iter()
        .filter(|name| potion::by_name(name).is_some())
        .filter_map(|name| {
            let key = name.to_lowercase();
            seen.insert(key).then(|| SelectorOption {
                value: (*name).to_string(),
                label: (*name).to_string(),
            })
        })
        .collect()
}

fn treasure_value_options(kind: u8) -> Vec<SelectorOption> {
    match kind {
        1 => spell_selector_options(),
        2 => weapon_selector_options(),
        3 => armor_selector_options(),
        4 => artifact_selector_options(),
        5 => equipment_selector_options(),
        6 => reagent_selector_options(),
        _ => Vec::new(),
    }
}

fn treasure_potion_options() -> Vec<SelectorOption> {
    let mut out = vec![
        SelectorOption {
            value: String::new(),
            label: "Sin poción".to_string(),
        },
        SelectorOption {
            value: "azar".to_string(),
            label: "Poción al azar (mazo de Alquimia)".to_string(),
        },
    ];
    out.extend(potion_selector_options());
    out
}

fn treasure_multi_add_options() -> Vec<SelectorOption> {
    let mut out = vec![SelectorOption {
        value: "gold|50".to_string(),
        label: "Tesoro · 50 monedas de oro".to_string(),
    }];
    for opt in potion_selector_options() {
        out.push(SelectorOption {
            value: format!("potion|{}", opt.value),
            label: format!("Poción · {}", opt.label),
        });
    }
    out.push(SelectorOption {
        value: "potion_random|".to_string(),
        label: "Poción · al azar (mazo de Alquimia)".to_string(),
    });
    for opt in spell_selector_options() {
        out.push(SelectorOption {
            value: format!("scroll|{}", opt.value),
            label: format!("Pergamino · {}", opt.label),
        });
    }
    for opt in weapon_selector_options() {
        out.push(SelectorOption {
            value: format!("weapon|{}", opt.value),
            label: format!("Arma · {}", opt.label),
        });
    }
    for opt in armor_selector_options() {
        out.push(SelectorOption {
            value: format!("armor|{}", opt.value),
            label: format!("Armadura · {}", opt.label),
        });
    }
    for opt in artifact_selector_options() {
        out.push(SelectorOption {
            value: format!("artifact|{}", opt.value),
            label: format!("Artefacto · {}", opt.label),
        });
    }
    for opt in equipment_selector_options() {
        out.push(SelectorOption {
            value: format!("equipment|{}", opt.value),
            label: format!("Equipo · {}", opt.label),
        });
    }
    for opt in reagent_selector_options() {
        out.push(SelectorOption {
            value: format!("reagent|{}", opt.value),
            label: format!("Reactivo · {}", opt.label),
        });
    }
    out
}

const FURNITURE_TRAP_CATALOG: &[(&str, u8)] = &[
    ("Aguja envenenada", 1),
    ("Gas tóxico", 2),
    ("Gas venenoso", 1),
    ("Cerradura explosiva", 3),
    ("Dardo envenenado", 2),
    ("Dardo de pared", 1),
    ("Bola en Llamas", 2),
];

fn furniture_extra_tokens(ed: &EditorState, x: i32, y: i32) -> Vec<String> {
    ed.furniture_extras
        .get(&(x, y))
        .map(|raw| {
            raw.split(',')
                .map(|part| part.trim().to_string())
                .filter(|part| !part.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

fn current_furniture_trap(ed: &EditorState, pos: (i32, i32)) -> Option<String> {
    for token in furniture_extra_tokens(ed, pos.0, pos.1) {
        if let Some((key, value)) = token.split_once('=')
            && key.trim().eq_ignore_ascii_case("trampa")
        {
            let value = value.trim();
            if !value.is_empty() && !is_default_field(value) {
                return Some(value.to_string());
            }
        }
    }
    None
}

fn split_furniture_trap(raw: &str) -> (String, Option<u8>) {
    match raw.rsplit_once(':') {
        Some((name, damage)) => (name.trim().to_string(), damage.trim().parse::<u8>().ok()),
        None => (raw.trim().to_string(), None),
    }
}

fn set_furniture_trap(ed: &mut EditorState, pos: (i32, i32), trap: Option<(&str, u8)>) {
    let mut tokens = furniture_extra_tokens(ed, pos.0, pos.1);
    tokens.retain(|token| {
        !token
            .split_once('=')
            .is_some_and(|(key, _)| key.trim().eq_ignore_ascii_case("trampa"))
    });
    if let Some((name, damage)) = trap {
        let name = clean_treasure_label(name);
        tokens.push(format!("trampa={name}:{}", damage.max(1)));
    }
    if tokens.is_empty() {
        ed.furniture_extras.remove(&pos);
    } else {
        ed.furniture_extras.insert(pos, tokens.join(", "));
    }
}

fn open_selector(
    ed: &mut EditorState,
    title: impl Into<String>,
    options: Vec<SelectorOption>,
    current: Option<&str>,
    multi: bool,
    purpose: SelectorPurpose,
) {
    if options.is_empty() {
        ed.selector = None;
        ed.status = "No hay opciones disponibles.".to_string();
        return;
    }
    let index = current
        .and_then(|cur| {
            options.iter().position(|opt| {
                opt.value.eq_ignore_ascii_case(cur) || opt.label.eq_ignore_ascii_case(cur)
            })
        })
        .unwrap_or(0);
    let len = options.len();
    ed.selector = Some(SelectorState {
        title: title.into(),
        options,
        index: index.min(len.saturating_sub(1)),
        scroll: 0,
        multi,
        marked: vec![false; len],
        purpose,
    });
    ed.selector_hold_dir = 0;
    ed.selector_hold_since = 0.0;
    ed.selector_repeat_at = 0.0;
}

fn open_treasure_room_selector(ed: &mut EditorState, index: usize) {
    let Some(tr) = ed.treasures.get(index) else {
        return;
    };
    let current = tr.room.to_string();
    open_selector(
        ed,
        "Sala del tesoro",
        treasure_room_options(),
        Some(&current),
        false,
        SelectorPurpose::TreasureRoom { index },
    );
}

fn open_treasure_kind_selector(ed: &mut EditorState, index: usize) {
    let Some(tr) = ed.treasures.get(index) else {
        return;
    };
    let current = treasure_kind(tr).to_string();
    open_selector(
        ed,
        "Tipo de tesoro",
        treasure_kind_options(),
        Some(&current),
        false,
        SelectorPurpose::TreasureKind { index },
    );
}

fn open_treasure_value_selector(ed: &mut EditorState, index: usize) {
    let Some(tr) = ed.treasures.get(index) else {
        return;
    };
    let kind = treasure_kind(tr);
    if kind == 0 {
        ed.treasure_edit = Some(TreasureEdit {
            field: 4,
            buffer: tr.gold.to_string(),
        });
        ed.status = "Oro: escribe la cantidad y pulsa Enter.".to_string();
        return;
    }
    let current = treasure_field_value(tr, 4);
    let options = treasure_value_options(kind);
    let title = match kind {
        1 => "Hechizo del pergamino",
        2 => "Arma del tesoro",
        3 => "Armadura del tesoro",
        4 => "Artefacto del tesoro",
        5 => "Equipo especial del tesoro",
        _ => "Reactivo del tesoro",
    };
    open_selector(
        ed,
        title,
        options,
        Some(&current),
        false,
        SelectorPurpose::TreasureValue { index },
    );
}

fn open_treasure_potion_selector(ed: &mut EditorState, index: usize) {
    let Some(tr) = ed.treasures.get(index) else {
        return;
    };
    match treasure_kind(tr) {
        0 => {
            let current = if tr.random_potion {
                "azar".to_string()
            } else {
                tr.potion.clone().unwrap_or_default()
            };
            open_selector(
                ed,
                "Poción extra del tesoro",
                treasure_potion_options(),
                Some(&current),
                false,
                SelectorPurpose::TreasurePotion { index },
            );
        }
        5 => {
            ed.treasure_edit = Some(TreasureEdit {
                field: 5,
                buffer: tr.equipment_count.max(1).to_string(),
            });
            ed.status = "Cantidad de equipo: escribe un número y pulsa Enter.".to_string();
        }
        _ => {
            ed.status = "Este tipo de tesoro no tiene opción extra.".to_string();
        }
    }
}

fn open_treasure_multi_add_for(ed: &mut EditorState, room: u32, label: &str) {
    let label = clean_treasure_label(label);
    open_selector(
        ed,
        format!("Añadir tesoro(s) · sala {room} · {label}"),
        treasure_multi_add_options(),
        None,
        true,
        SelectorPurpose::TreasureMultiAdd { room, label },
    );
}

fn open_treasure_multi_add_selector(ed: &mut EditorState) {
    let (room, label) = ed
        .treasures
        .get(ed.treasure_index)
        .map(|t| (t.room, clean_treasure_label(&t.label)))
        .unwrap_or_else(|| (1, "Cofre".to_string()));
    open_treasure_multi_add_for(ed, room, &label);
}

/// Abre el selector de tesoros para un mueble seleccionado: usa la sala del
/// mueble y su nombre como etiqueta.
fn open_furniture_treasure_selector(ed: &mut EditorState, index: usize) {
    let Some(furniture) = ed.furniture.get(index) else {
        ed.status = "Selecciona un mueble para añadirle un tesoro.".to_string();
        return;
    };
    let room = ed.room_id_at(furniture.x, furniture.y);
    if room == 0 {
        ed.status = "El mueble debe estar dentro de una sala para añadir un tesoro.".to_string();
        return;
    }
    let label = clean_treasure_label(&furniture.name);
    open_treasure_multi_add_for(ed, room, &label);
}

fn open_furniture_trap_selector(ed: &mut EditorState, index: usize) {
    let Some(furniture) = ed.furniture.get(index) else {
        ed.status = "Selecciona un mueble para elegir su trampa.".to_string();
        return;
    };
    let pos = (furniture.x, furniture.y);
    let label = furniture.name.clone();
    let current_raw = current_furniture_trap(ed, pos);
    let (current_name, _current_damage) = current_raw
        .as_deref()
        .map(split_furniture_trap)
        .unwrap_or_default();
    let mut options = vec![SelectorOption {
        value: String::new(),
        label: "Sin trampa".to_string(),
    }];
    if !current_name.is_empty()
        && !FURNITURE_TRAP_CATALOG
            .iter()
            .any(|(name, _)| name.eq_ignore_ascii_case(&current_name))
    {
        options.push(SelectorOption {
            value: current_name.clone(),
            label: format!("{current_name} (actual)"),
        });
    }
    for (name, damage) in FURNITURE_TRAP_CATALOG {
        options.push(SelectorOption {
            value: (*name).to_string(),
            label: format!("{name} ({damage} PC por defecto)"),
        });
    }
    let current = (!current_name.is_empty()).then_some(current_name.as_str());
    open_selector(
        ed,
        format!("Trampa de {label}"),
        options,
        current,
        false,
        SelectorPurpose::FurnitureTrapName { index },
    );
}

fn open_furniture_trap_damage_selector(
    ed: &mut EditorState,
    index: usize,
    name: &str,
    current_damage: Option<u8>,
) {
    let mut options: Vec<SelectorOption> = (1..=6u8)
        .map(|damage| SelectorOption {
            value: damage.to_string(),
            label: if damage == 1 {
                "1 Punto Corporal".to_string()
            } else {
                format!("{damage} Puntos Corporales")
            },
        })
        .collect();
    if let Some(damage) = current_damage
        && !(1..=6).contains(&damage)
    {
        options.push(SelectorOption {
            value: damage.to_string(),
            label: format!("{damage} Puntos Corporales"),
        });
    }
    let current = current_damage.unwrap_or(1).to_string();
    open_selector(
        ed,
        format!("Daño de la trampa: {name}"),
        options,
        Some(&current),
        false,
        SelectorPurpose::FurnitureTrapDamage {
            index,
            name: name.to_string(),
        },
    );
}

fn apply_selector_choices(ed: &mut EditorState, purpose: SelectorPurpose, values: Vec<String>) {
    let Some(first) = values.first().cloned() else {
        return;
    };
    match purpose {
        SelectorPurpose::TreasureKind { index } => {
            let Ok(kind) = first.parse::<u8>() else {
                ed.status = "Tipo de tesoro inválido.".to_string();
                return;
            };
            let Some(tr) = ed.treasures.get(index) else {
                return;
            };
            if treasure_kind(tr) == kind {
                ed.status = format!("Tipo: {}", treasure_kind_label(kind));
                return;
            }
            ed.push_history();
            if let Some(tr) = ed.treasures.get_mut(index) {
                set_treasure_kind(tr, kind);
            }
            ed.treasure_edit = None;
            ed.status = format!("Tipo de tesoro: {}.", treasure_kind_label(kind));
        }
        SelectorPurpose::TreasureRoom { index } => {
            let Ok(room) = first.parse::<u32>() else {
                ed.status = "Sala inválida.".to_string();
                return;
            };
            if !(1..=35).contains(&room) {
                ed.status = "La sala debe estar entre 1 y 35.".to_string();
                return;
            }
            let Some(tr) = ed.treasures.get(index) else {
                return;
            };
            if tr.room == room {
                ed.status = format!("Sala del tesoro: {room}.");
                return;
            }
            ed.push_history();
            if let Some(tr) = ed.treasures.get_mut(index) {
                tr.room = room;
            }
            ed.status = format!("Sala del tesoro: {room}.");
        }
        SelectorPurpose::TreasureValue { index } => {
            let Some(tr) = ed.treasures.get(index) else {
                return;
            };
            let mut updated = tr.clone();
            match apply_treasure_edit(&mut updated, 4, &first) {
                Ok(()) => {
                    ed.push_history();
                    ed.treasures[index] = updated;
                    ed.treasure_edit = None;
                    ed.status = format!(
                        "Valor actualizado: {}.",
                        treasure_summary(&ed.treasures[index])
                    );
                }
                Err(err) => ed.status = err,
            }
        }
        SelectorPurpose::TreasurePotion { index } => {
            let Some(tr) = ed.treasures.get(index) else {
                return;
            };
            let mut updated = tr.clone();
            match apply_treasure_edit(&mut updated, 5, &first) {
                Ok(()) => {
                    ed.push_history();
                    ed.treasures[index] = updated;
                    ed.treasure_edit = None;
                    ed.status = format!(
                        "Tesoro actualizado: {}.",
                        treasure_summary(&ed.treasures[index])
                    );
                }
                Err(err) => ed.status = err,
            }
        }
        SelectorPurpose::TreasureMultiAdd { room, label } => {
            let label = clean_treasure_label(&label);
            let mut added = Vec::new();
            for raw in &values {
                let Some((kind, value)) = raw.split_once('|') else {
                    continue;
                };
                let mut tr = empty_treasure(room, &label);
                let ok = match kind {
                    "gold" => {
                        if let Ok(gold) = value.parse::<u32>() {
                            tr.gold = gold;
                            true
                        } else {
                            false
                        }
                    }
                    "potion" => match crate::entity::shared::potion::by_name(value) {
                        Some(potion) => {
                            tr.potion = Some(potion.name);
                            true
                        }
                        None => false,
                    },
                    "potion_random" => {
                        tr.random_potion = true;
                        true
                    }
                    "scroll" => match crate::entity::shared::spell::by_name(value) {
                        Some(spell) => {
                            tr.scroll = Some(spell.name);
                            true
                        }
                        None => false,
                    },
                    "weapon" => match crate::entity::shared::weapon::by_name(value) {
                        Some(weapon) => {
                            tr.weapon = Some(weapon.name);
                            true
                        }
                        None => false,
                    },
                    "armor" => match crate::game::shop::armor_item(value) {
                        Some(item) => {
                            tr.armor = Some(item.id);
                            true
                        }
                        None => false,
                    },
                    "artifact" => {
                        let id = value.trim().to_ascii_lowercase();
                        if crate::map::map::is_known_artifact(&id) {
                            tr.artifact = Some(id);
                            true
                        } else {
                            false
                        }
                    }
                    "equipment" => match crate::game::shop::special_equipment_id(value) {
                        Some(id) => {
                            tr.equipment = Some(id.to_string());
                            tr.equipment_count = 1;
                            true
                        }
                        None => false,
                    },
                    "reagent" => match crate::game::alchemy::ReagentKind::from_id(value) {
                        Some(reagent) => {
                            tr.reagent = Some(reagent.id().to_string());
                            true
                        }
                        None => false,
                    },
                    _ => false,
                };
                if ok {
                    added.push(tr);
                }
            }
            if added.is_empty() {
                ed.status = "No se seleccionó ningún tesoro válido.".to_string();
                return;
            }
            ed.push_history();
            let count = added.len();
            let first_index = ed.treasures.len();
            ed.treasures.extend(added);
            ed.treasure_index = first_index;
            ed.treasure_edit = None;
            ed.status = format!("Añadidos {count} tesoro(s) en sala {room} · {label}.");
        }
        SelectorPurpose::FurnitureTrapName { index } => {
            let Some(furniture) = ed.furniture.get(index) else {
                return;
            };
            let pos = (furniture.x, furniture.y);
            let name = first.trim().to_string();
            if name.is_empty() {
                if current_furniture_trap(ed, pos).is_some() {
                    ed.push_history();
                    set_furniture_trap(ed, pos, None);
                    ed.status = "Trampa del mueble quitada.".to_string();
                } else {
                    ed.status = "Ese mueble no tiene trampa.".to_string();
                }
                return;
            }
            let current_raw = current_furniture_trap(ed, pos);
            let (current_name, current_damage) = current_raw
                .as_deref()
                .map(split_furniture_trap)
                .unwrap_or_default();
            let default_damage = if current_name.eq_ignore_ascii_case(&name)
                && let Some(damage) = current_damage
            {
                damage
            } else {
                FURNITURE_TRAP_CATALOG
                    .iter()
                    .find(|(trap_name, _)| trap_name.eq_ignore_ascii_case(&name))
                    .map(|(_, damage)| *damage)
                    .unwrap_or(1)
            };
            open_furniture_trap_damage_selector(ed, index, &name, Some(default_damage));
        }
        SelectorPurpose::FurnitureTrapDamage { index, name } => {
            let Ok(damage) = first.parse::<u8>() else {
                ed.status = "Daño de trampa inválido.".to_string();
                return;
            };
            let Some(furniture) = ed.furniture.get(index) else {
                return;
            };
            let pos = (furniture.x, furniture.y);
            let furniture_name = furniture.name.clone();
            ed.push_history();
            set_furniture_trap(ed, pos, Some((&name, damage)));
            ed.status = format!("Trampa de {furniture_name}: {name}:{damage}.");
        }
        SelectorPurpose::DoorLockKey { index } => {
            let Some(door) = ed.doors.get(index).cloned() else {
                return;
            };
            let item = first.trim().to_string();
            ed.push_history();
            ed.locks
                .retain(|lock| !(lock.x == door.x && lock.y == door.y && lock.dir == door.dir));
            if item.is_empty() {
                ed.status = "Cerradura quitada.".to_string();
            } else {
                ed.locks.push(crate::map::map::MapLock {
                    x: door.x,
                    y: door.y,
                    dir: door.dir,
                    item: item.clone(),
                });
                let lower = item.to_lowercase();
                let bypass = lower.starts_with("fortaleza")
                    || lower.starts_with("fortificado")
                    || lower.contains("oriental")
                    || lower.contains("magia_mental");
                if !bypass {
                    ed.mission_key = item.clone();
                }
                ed.status = format!(
                    "Puerta de ({}, {}) borde {} cerrada con «{item}».",
                    door.x,
                    door.y,
                    if door.dir == 0 { "E" } else { "S" }
                );
            }
        }
        SelectorPurpose::EffectTrigger { index } => {
            let Some(trigger) = effect_trigger_from_token(&first) else {
                ed.status = "Disparador de efecto inválido.".to_string();
                return;
            };
            let Some(effect) = ed.effects.get(index) else {
                return;
            };
            if effect.trigger == trigger {
                ed.status = format!("Disparador: {}.", effect_trigger_label(trigger));
                return;
            }
            ed.push_history();
            let default_cell = default_effect_trigger_cell(ed);
            if let Some(effect) = ed.effects.get_mut(index) {
                effect.trigger = trigger;
                if matches!(trigger, EffectTrigger::Start | EffectTrigger::ZargonTurn) {
                    effect.room = None;
                }
                if effect_trigger_uses_cell(trigger) {
                    if effect.trigger_cell.is_none() {
                        effect.trigger_cell = Some(default_cell);
                    }
                    if trigger == EffectTrigger::NearCell && effect.trigger_radius == 0 {
                        effect.trigger_radius = 1;
                    }
                } else {
                    effect.trigger_cell = None;
                    effect.trigger_radius = 0;
                }
            }
            ed.effect_edit = None;
            ed.status = format!("Disparador del efecto: {}.", effect_trigger_label(trigger));
        }
        SelectorPurpose::EffectRoom { index } => {
            let room = if first.trim().is_empty() {
                None
            } else {
                match first.trim().parse::<u32>() {
                    Ok(0) => {
                        ed.status = "Sala inválida: elige una sala o «Ninguna».".to_string();
                        return;
                    }
                    Ok(room) => Some(room),
                    Err(_) => {
                        ed.status = "Sala inválida.".to_string();
                        return;
                    }
                }
            };
            let Some(effect) = ed.effects.get(index) else {
                return;
            };
            if room.is_some()
                && matches!(
                    effect.trigger,
                    EffectTrigger::Start | EffectTrigger::ZargonTurn
                )
            {
                ed.status = "Este disparador no admite sala.".to_string();
                return;
            }
            if effect.room == room {
                ed.status = match room {
                    Some(room) => format!("Sala del efecto: {room}."),
                    None => "Efecto sin sala (cualquier sala / pasillo).".to_string(),
                };
                return;
            }
            ed.push_history();
            let room_fallback = room.and_then(|room| first_floor_cell_in_room(ed, room));
            let uses_cell = ed
                .effects
                .get(index)
                .is_some_and(|effect| effect_trigger_uses_cell(effect.trigger));
            let current_cell = ed.effects.get(index).and_then(|effect| effect.trigger_cell);
            let needs_fallback = room.is_some_and(|room| {
                uses_cell && current_cell.is_none_or(|(x, y)| ed.room_id_at(x, y) != room)
            });
            if let Some(effect) = ed.effects.get_mut(index) {
                effect.room = room;
                if needs_fallback && let Some(cell) = room_fallback {
                    effect.trigger_cell = Some(cell);
                }
            }
            ed.status = match room {
                Some(room) => format!("Sala del efecto: {room}."),
                None => "Efecto sin sala (cualquier sala / pasillo).".to_string(),
            };
        }
        SelectorPurpose::EffectConditionAdd { index } => {
            let Some(condition) = effect_condition_default(&first) else {
                ed.status = "Condición de efecto inválida.".to_string();
                return;
            };
            if ed.effects.get(index).is_none() {
                return;
            }
            ed.push_history();
            let cond_idx = {
                let effect = &mut ed.effects[index];
                effect.requires.push(condition);
                effect.requires.len() - 1
            };
            ed.effect_req_scroll = usize::MAX;
            ed.effect_edit = None;
            ed.status = format!(
                "Condición añadida: {}.",
                effect_condition_kind_label(&first)
            );
            open_effect_condition_value_editor(ed, index, cond_idx);
        }
        SelectorPurpose::EffectConditionValue { effect, condition } => {
            let Some(current) = ed
                .effects
                .get(effect)
                .and_then(|effect| effect.requires.get(condition))
                .cloned()
            else {
                return;
            };
            let kind = effect_condition_kind(&current);
            if first == EFFECT_CUSTOM_VALUE {
                let buffer = effect_condition_value_text(&current);
                start_effect_condition_text_edit(ed, effect, condition, kind, buffer);
                return;
            }
            match effect_condition_parse(kind, &first) {
                Ok(updated) => {
                    if updated != current {
                        ed.push_history();
                        ed.effects[effect].requires[condition] = updated;
                    }
                    ed.effect_edit = None;
                    ed.status = format!(
                        "Condición actualizada: {}.",
                        effect_condition_kind_label(kind)
                    );
                }
                Err(err) => ed.status = err,
            }
        }
        SelectorPurpose::EffectActionAdd { index } => {
            if ed.effects.get(index).is_none() {
                return;
            }
            if first == "spawn" {
                start_spawn_edit(ed, index, None);
                return;
            }
            let Some(action) = effect_action_default(&first) else {
                ed.status = "Acción de efecto inválida.".to_string();
                return;
            };
            ed.push_history();
            let act_idx = {
                let effect = &mut ed.effects[index];
                effect.actions.push(action);
                effect.actions.len() - 1
            };
            ed.effect_act_scroll = usize::MAX;
            ed.effect_edit = None;
            ed.status = format!("Acción añadida: {}.", effect_action_kind_label(&first));
            open_effect_action_value_editor(ed, index, act_idx);
        }
        SelectorPurpose::EffectActionValue { effect, action } => {
            let Some(current) = ed
                .effects
                .get(effect)
                .and_then(|effect| effect.actions.get(action))
                .cloned()
            else {
                return;
            };
            let kind = effect_action_kind(&current);
            if first == EFFECT_CUSTOM_VALUE {
                let buffer = effect_action_value_text(&current);
                start_effect_action_text_edit(ed, effect, action, kind, buffer);
                return;
            }
            match effect_action_parse(kind, &first) {
                Ok(updated) => {
                    if updated != current {
                        ed.push_history();
                        ed.effects[effect].actions[action] = updated;
                    }
                    ed.effect_edit = None;
                    ed.status = format!("Acción actualizada: {}.", effect_action_kind_label(kind));
                }
                Err(err) => ed.status = err,
            }
        }
        SelectorPurpose::SpawnRace => {
            let Some(spawn) = ed.spawn_edit.as_mut() else {
                return;
            };
            let race = first.trim().to_string();
            if race.is_empty() {
                return;
            }
            let active = spawn.active_group;
            let Some(old_race) = spawn.groups.get(active).map(|g| g.race.clone()) else {
                return;
            };
            if spawn
                .groups
                .iter()
                .enumerate()
                .any(|(i, g)| i != active && g.race.eq_ignore_ascii_case(&race))
            {
                ed.status = format!(
                    "{} ya está en la lista de tipos; selecciónalo o pulsa T para añadir otro.",
                    spawn_race_label(&race)
                );
                return;
            }
            if let Some(group) = spawn.active_group_mut() {
                group.race = race.clone();
            }
            for placement in &mut spawn.placements {
                if placement.race.eq_ignore_ascii_case(&old_race) {
                    placement.race = race.clone();
                }
            }
            let label = spawn_race_label(&race);
            let count = spawn.active_group().map(|g| g.count).unwrap_or(1);
            let placed = spawn.placed_for_race(&race);
            ed.status = format!("Tipo seleccionado: {label} · {placed}/{count} colocados.",);
        }
        SelectorPurpose::SpawnAddRace => {
            let race = first.trim().to_string();
            if race.is_empty() {
                return;
            }
            let Some(spawn) = ed.spawn_edit.as_mut() else {
                return;
            };
            if let Some(existing) = spawn
                .groups
                .iter()
                .position(|g| g.race.eq_ignore_ascii_case(&race))
            {
                spawn.active_group = existing;
                let label = spawn_race_label(&race);
                let count = spawn.groups[existing].count;
                let placed = spawn.placed_for_race(&race);
                ed.status = format!("{label} ya estaba en la lista: {placed}/{count} colocados.");
                return;
            }
            spawn.groups.push(SpawnGroup {
                race: race.clone(),
                count: 1,
            });
            spawn.active_group = spawn.groups.len() - 1;
            let label = spawn_race_label(&race);
            ed.status =
                format!("Añadido tipo: {label} x1. Ajusta la cantidad con −/+ o el selector.");
        }
        SelectorPurpose::SpawnCount => {
            let Ok(count) = first.trim().parse::<u32>() else {
                ed.status = "Cantidad inválida.".to_string();
                return;
            };
            let count = count.clamp(1, SPAWN_EDIT_MAX);
            let Some(spawn) = ed.spawn_edit.as_mut() else {
                return;
            };
            let Some(group) = spawn.active_group_mut() else {
                return;
            };
            group.count = count;
            let race = group.race.clone();
            let placed = spawn.placed_for_race(&race);
            if placed > count as usize {
                let mut to_remove = placed - count as usize;
                let mut i = spawn.placements.len();
                while i > 0 && to_remove > 0 {
                    i -= 1;
                    if spawn.placements[i].race.eq_ignore_ascii_case(&race) {
                        spawn.placements.remove(i);
                        to_remove -= 1;
                    }
                }
            }
            let label = spawn_race_label(&race);
            ed.status = format!(
                "{label}: cantidad fijada en {count}. Colocados {}/{}.",
                spawn.placed_for_race(&race),
                count
            );
        }
        SelectorPurpose::EffectDarknessRadius => {
            let radius: u32 = first.trim().parse().unwrap_or(0);
            if radius == 0 {
                if ed.darkness_radius.is_some() {
                    ed.push_history();
                    ed.darkness_radius = None;
                }
                ed.status = "Niebla desactivada.".to_string();
            } else {
                if ed.darkness_radius != Some(radius) {
                    ed.push_history();
                    ed.darkness_radius = Some(radius);
                }
                ed.status = format!("Niebla: {radius} casilla(s) desde el héroe.");
            }
        }
        SelectorPurpose::EffectDarknessScope => {
            if first.trim() == "mapa" {
                ed.effect_darkness_selected = true;
                ed.darkness_area_pick = true;
                ed.status = "Elige áreas en el mapa: clic izquierdo activa/desactiva una sala o pasillo · Esc o clic derecho termina".to_string();
                return;
            }
            let scope = match first.trim() {
                "salas" => crate::map::DarknessScope::Rooms,
                "pasillos" => crate::map::DarknessScope::Corridors,
                _ => crate::map::DarknessScope::All,
            };
            if ed.darkness_scope != scope
                || !ed.darkness_rooms.is_empty()
                || !ed.darkness_areas.is_empty()
            {
                ed.push_history();
                ed.darkness_scope = scope;
                ed.darkness_rooms.clear();
                ed.darkness_areas.clear();
            }
            ed.darkness_area_pick = false;
            ed.status = format!(
                "La niebla se aplica en {}.",
                match scope {
                    crate::map::DarknessScope::All => "todo el mapa (salas y pasillos)",
                    crate::map::DarknessScope::Rooms => "todas las salas",
                    crate::map::DarknessScope::Corridors => "todos los pasillos",
                }
            );
        }
        SelectorPurpose::EffectMultiAdd => {
            add_effects_from_templates(ed, &values);
        }
    }
}

/// Línea de `[TRAPS]` para una trampa/foso que necesita conservar su sala.
fn trap_line_for_with(
    x: i32,
    y: i32,
    tile: Tile,
    undetectable: bool,
    slide_to: Option<(i32, i32)>,
) -> Option<String> {
    let flags = |discovered: bool, active: bool, identified: bool| {
        let mut s = String::new();
        if discovered {
            s.push_str(", descubierta");
        }
        if identified {
            s.push_str(", identificada");
        }
        if !active {
            s.push_str(", inactiva");
        }
        if undetectable {
            s.push_str(", indetectable");
        }
        s
    };
    match tile {
        Tile::Pit {
            discovered,
            active,
            identified,
        } => Some(format!(
            "{x}, {y}, foso{}",
            flags(discovered, active, identified)
        )),
        Tile::Trap {
            kind,
            discovered,
            active,
            identified,
        } => {
            let name = match kind {
                TrapType::Spear => "lanza",
                TrapType::FallingBlock => "bloque",
                TrapType::SwingingAxe => "hacha",
                TrapType::PendulumTrigger => "pendulo",
                TrapType::PendulumArea => "pendulo_zona",
                TrapType::Acid => "acido",
                TrapType::Vine => "enredadera",
                TrapType::Stalactite => "estalactita",
                TrapType::WanderingMonster => "errante",
                TrapType::Pit => "foso",
                TrapType::MovingBlock => return None,
                TrapType::Quicksand => "arenas",
                TrapType::Slide => "desliz",
            };
            let mut line = format!("{x}, {y}, {name}");
            if kind == TrapType::Slide
                && let Some((tx, ty)) = slide_to
            {
                line.push_str(&format!(", {tx}, {ty}"));
            }
            line.push_str(&flags(discovered, active, identified));
            Some(line)
        }
        _ => None,
    }
}

fn tile_supports_rotation(tile: Tile) -> bool {
    matches!(
        tile,
        Tile::Stairs
            | Tile::Trap { .. }
            | Tile::Pit { .. }
            | Tile::Blocked
            | Tile::Door { .. }
            | Tile::SecretDoor { .. }
    )
}

fn tile_feature_selectable(tile: Tile) -> bool {
    matches!(
        tile,
        Tile::Stairs
            | Tile::Trap { .. }
            | Tile::Pit { .. }
            | Tile::Blocked
            | Tile::Door { .. }
            | Tile::SecretDoor { .. }
    )
}

fn tile_feature_hit_at(ed: &EditorState, x: i32, y: i32) -> Option<EditorSelection> {
    let index = ed.idx(x, y)?;
    tile_feature_selectable(ed.tile_at(x, y)).then_some(EditorSelection {
        kind: SelectionKind::Tile,
        index,
    })
}

/// Bloque de escalera (p. ej. 2x2 o 1x1) que contiene la casilla indicada.
fn stairs_block_rect_at(ed: &EditorState, x: i32, y: i32) -> Option<(i32, i32, u32, u32)> {
    crate::gfx::map::stairs_blocks_for_tiles(&ed.tiles, ed.width, ed.height)
        .into_iter()
        .find(|(bx, by, w, h)| x >= *bx && y >= *by && x < bx + *w as i32 && y < by + *h as i32)
}

/// Bloque multipieza (escalera, foso 2x1/2x2 o bloqueo doble) que contiene
/// la casilla indicada. Devuelve `None` para piezas de 1x1.
fn feature_block_rect_at(ed: &EditorState, x: i32, y: i32) -> Option<(i32, i32, u32, u32)> {
    let blocks = match ed.tile_at(x, y) {
        Tile::Stairs => {
            return stairs_block_rect_at(ed, x, y);
        }
        Tile::Pit { .. } => crate::gfx::map::pit_blocks_for_tiles(&ed.tiles, ed.width, ed.height),
        Tile::Blocked => crate::gfx::map::blocked_blocks_for_tiles(&ed.tiles, ed.width, ed.height),
        _ => return None,
    };
    blocks
        .into_iter()
        .find(|(bx, by, w, h)| x >= *bx && y >= *by && x < bx + *w as i32 && y < by + *h as i32)
}

fn tile_feature_label(ed: &EditorState, x: i32, y: i32) -> String {
    match ed.tile_at(x, y) {
        Tile::Stairs => {
            if let Some((_, _, w, h)) = stairs_block_rect_at(ed, x, y)
                && (w > 1 || h > 1)
            {
                format!("Escalera {w}x{h}")
            } else {
                "Escalera".to_string()
            }
        }
        Tile::Trap { kind, .. } => format!("Trampa de {}", crate::game::event::trap_name(kind)),
        Tile::Pit { .. } => {
            if let Some((_, _, w, h)) = feature_block_rect_at(ed, x, y)
                && (w > 1 || h > 1)
            {
                format!("Foso {w}x{h}")
            } else {
                "Foso".to_string()
            }
        }
        Tile::Blocked => {
            if feature_block_rect_at(ed, x, y).is_some() {
                "Bloqueo doble".to_string()
            } else {
                "Roca / bloqueo".to_string()
            }
        }
        Tile::Door { .. } => "Puerta".to_string(),
        Tile::SecretDoor { .. } => "Puerta secreta".to_string(),
        Tile::Wall => "Muro".to_string(),
        Tile::Floor => "Suelo".to_string(),
    }
}

#[derive(Debug, Clone, Copy)]
struct RoomTilePlacement {
    x: i32,
    y: i32,
    w: u32,
    h: u32,
    rotation: u16,
    room: u32,
}

fn rotated_footprint(w: u32, h: u32, rotation: u16) -> (u32, u32) {
    match rotation % 360 {
        90 | 270 => (h, w),
        _ => (w, h),
    }
}

fn edge_side_label(side: u8) -> &'static str {
    match side % 4 {
        0 => "E",
        1 => "S",
        2 => "O",
        3 => "N",
        _ => "?",
    }
}

/// Tamaño base de un mueble/capa en el editor. Usa la tabla canónica del
/// parser y, para piezas de mapas sin tamaño canónico, un valor razonable.
fn editor_furniture_base_size(name: &str) -> (u32, u32) {
    // El tamaño de un objeto sale de su PNG: 70 px por casilla, redondeo
    // hacia abajo (p. ej. Yunque 142x70 → 2x1).
    if let Some(size) = crate::gfx::assets::furniture_png_footprint(name) {
        return size;
    }
    if let Some(size) = crate::map::furniture_size(name) {
        return size;
    }
    use crate::gfx::assets::normalize_piece_name;
    match normalize_piece_name(name).as_str() {
        "cama" => (3, 2),
        "portal" => (2, 2),
        "espejo arquera" | "espejo princesa" => (1, 2),
        "estanque sagrado" | "puente de cuerda" => (2, 1),
        "columna inestable" | "estatua maldita" | "crisalida" | "nucleo de cristal"
        | "nucleo de fuego" | "pico" => (1, 1),
        _ => (1, 1),
    }
}

fn room_bbox_from_rooms(rooms: &[Vec<u32>], room: u32) -> Option<(i32, i32, u32, u32)> {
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
}

fn room_tile_rect_from(rt: &crate::map::RoomTile, rooms: &[Vec<u32>]) -> (i32, i32, u32, u32) {
    if rt.w > 0 && rt.h > 0 {
        (rt.x, rt.y, rt.w, rt.h)
    } else {
        room_bbox_from_rooms(rooms, rt.room).unwrap_or((rt.x, rt.y, rt.w, rt.h))
    }
}

fn rect_contains_cell(rect: (i32, i32, u32, u32), x: i32, y: i32) -> bool {
    let (rx, ry, rw, rh) = rect;
    rw > 0 && rh > 0 && x >= rx && y >= ry && x < rx + rw as i32 && y < ry + rh as i32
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

const MIN_MAP_W: usize = 8;
const MAX_MAP_W: usize = 64;
const MIN_MAP_H: usize = 8;
const MAX_MAP_H: usize = 64;
const PANEL_W: f32 = 440.0;
const MIN_PANEL_W: f32 = 300.0;
const MAX_PANEL_W: f32 = 680.0;
const PANEL_MARGIN: f32 = 10.0;
const TOP_BAR_H: f32 = 56.0;
const BOTTOM_BAR_H: f32 = 34.0;
const INFO_H: f32 = 176.0;
const CARD_GAP: f32 = 8.0;
const CARD_H: f32 = 104.0;

fn point_in_rect(r: Rect, p: Vec2) -> bool {
    p.x >= r.x && p.x <= r.x + r.w && p.y >= r.y && p.y <= r.y + r.h
}

fn canvas_rect(panel_w: f32) -> Rect {
    Rect::new(
        8.0,
        TOP_BAR_H + 8.0,
        (screen_width() - panel_w - 24.0).max(160.0),
        (screen_height() - TOP_BAR_H - BOTTOM_BAR_H - 16.0).max(160.0),
    )
}

fn panel_width_limits() -> (f32, f32) {
    let max_w = (screen_width() - 320.0)
        .clamp(MIN_PANEL_W, MAX_PANEL_W)
        .max(MIN_PANEL_W);
    (MIN_PANEL_W.min(max_w), max_w)
}

fn panel_width(ed: &EditorState) -> f32 {
    let (min_w, max_w) = panel_width_limits();
    ed.panel_w.clamp(min_w, max_w)
}

fn panel_rect(ed: &EditorState) -> Rect {
    let width = panel_width(ed);
    Rect::new(
        screen_width() - width - PANEL_MARGIN,
        TOP_BAR_H + 8.0,
        width,
        (screen_height() - TOP_BAR_H - BOTTOM_BAR_H - 16.0).max(240.0),
    )
}

fn splitter_rect(ed: &EditorState) -> Rect {
    let panel = panel_rect(ed);
    Rect::new(panel.x - 6.0, panel.y, 12.0, panel.h)
}

struct PanelLayout {
    panel: Rect,
    header: Rect,
    body: Rect,
    rail: Rect,
    grid: Rect,
    scrollbar: Rect,
    info: Option<Rect>,
}

fn panel_layout(ed: &EditorState, step: EditorStep) -> PanelLayout {
    let panel = panel_rect(ed);
    let pad = 12.0;
    let header = Rect::new(panel.x + pad, panel.y + 8.0, panel.w - pad * 2.0, 112.0);
    let has_palette = !PaletteCategory::for_step(step).is_empty();
    let info = has_palette.then(|| {
        Rect::new(
            panel.x + pad,
            panel.y + panel.h - pad - INFO_H,
            panel.w - pad * 2.0,
            INFO_H,
        )
    });
    let body_top = header.y + header.h + 6.0;
    let body_bottom = info.map(|r| r.y - 8.0).unwrap_or(panel.y + panel.h - pad);
    let body = Rect::new(
        panel.x + pad,
        body_top,
        panel.w - pad * 2.0,
        (body_bottom - body_top).max(120.0),
    );
    let rail_w = 132.0;
    let rail = Rect::new(body.x, body.y, rail_w, body.h);
    let grid_x = rail.x + rail.w + 10.0;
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
    }
}

fn editor_steps(kind: EditorKind) -> &'static [EditorStep] {
    const MISSION_STEPS: &[EditorStep] = &[
        EditorStep::Size,
        EditorStep::Paint,
        EditorStep::Effects,
        EditorStep::Treasures,
        EditorStep::Mission,
        EditorStep::Logic,
        EditorStep::Save,
    ];
    const CAMPAIGN_STEPS: &[EditorStep] = &[
        EditorStep::Size,
        EditorStep::Campaign,
        EditorStep::Paint,
        EditorStep::Effects,
        EditorStep::Treasures,
        EditorStep::Mission,
        EditorStep::Logic,
        EditorStep::Save,
    ];
    match kind {
        EditorKind::Mission => MISSION_STEPS,
        EditorKind::Campaign => CAMPAIGN_STEPS,
    }
}

fn step_short_name(step: EditorStep) -> &'static str {
    match step {
        EditorStep::Size => "Tablero",
        EditorStep::Campaign => "Campaña",
        EditorStep::Paint => "Contenido",
        EditorStep::Effects => "Efectos",
        EditorStep::Treasures => "Tesoros",
        EditorStep::Mission => "Misión",
        EditorStep::Logic => "Lógica",
        EditorStep::Save => "Probar",
    }
}

/// Botones fijos de la cabecera del panel: Guardar (sin salir) y Probar.
fn panel_header_action_rects(header: Rect) -> [Rect; 2] {
    let gap = 5.0;
    let bw = (header.w * 0.21).clamp(58.0, 82.0);
    let y = header.y + 4.0;
    let h = 24.0;
    let probar = Rect::new(header.x + header.w - bw, y, bw, h);
    let guardar = Rect::new(probar.x - gap - bw, y, bw, h);
    [guardar, probar]
}

fn step_tab_rects(header: Rect, kind: EditorKind) -> Vec<(EditorStep, Rect)> {
    let steps = editor_steps(kind);
    let cols = 4usize;
    let gap = 5.0;
    let w = ((header.w - gap * (cols.saturating_sub(1)) as f32) / cols as f32).max(40.0);
    let y = header.y + 34.0;
    let h = 30.0;
    steps
        .iter()
        .enumerate()
        .map(|(i, step)| {
            let row = i / cols;
            let col = i % cols;
            (
                *step,
                Rect::new(
                    header.x + col as f32 * (w + gap),
                    y + row as f32 * (h + 4.0),
                    w,
                    h,
                ),
            )
        })
        .collect()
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

fn footer_help(step: EditorStep, entity_tool_active: bool, selection_mode: bool) -> &'static str {
    match step {
        EditorStep::Size => {
            "T: misión/campaña · Clic/A/H: ancho y alto · C/F tableros · F5 guardar · F9 submenú · F10 menú principal"
        }
        EditorStep::Campaign => {
            "↑↓ campo · 1-7 editar · N nueva misión · Enter guardar · F9 submenú · Esc atrás · F10 menú principal"
        }
        EditorStep::Paint => {
            if selection_mode {
                "Clic: elegir · arrastrar: mover · R girar · Supr borrar · clic der.: deseleccionar · F10 menú"
            } else if entity_tool_active {
                "Clic: colocar/elegir · arrastrar: mover · R girar · P trampa · Supr borrar · clic der.: seleccionar · F10 menú"
            } else {
                "Clic: pintar · Clic der.: seleccionar/deseleccionar · arrastrar: mover · R girar · Supr borrar · F10 menú"
            }
        }
        EditorStep::Effects => {
            "A añadir · M varios · Supr/X borrar · ↑↓ · 1 trigger · 2 sala · 3 id · 4 mensaje · 5 objetivo · 6 repetir · 7 casilla (clic en mapa) · 8 radio · F9 submenú · Enter tesoros · Esc atrás · F10 menú"
        }
        EditorStep::Treasures => {
            "A añadir · M varios · Supr/X borrar · ↑↓ · 1-5 editar · Enter misión · Esc atrás · F10 menú"
        }
        EditorStep::Mission => {
            "↑↓ campo · 1 Título · 2 Descripción · 3 Objetivo · 4 Notas · Enter lógica · Esc atrás · F10 menú"
        }
        EditorStep::Logic => {
            "1-5 objetivo · T texto · I objeto · K llave · M mueble · N enemigo · E efecto · L puerta · F10 menú"
        }
        EditorStep::Save => {
            "Ctrl+S guardar sin salir · Enter/F5 guardar y jugar · F6 probar · F9 submenú · ←→ nº misión · Esc/F10 menú principal"
        }
    }
}

const LOAD_ROW_H: f32 = 23.0;

#[derive(Debug, Clone, PartialEq, Eq)]
enum LoadEntry {
    /// Fila para volver a la carpeta superior.
    Parent { label: String },
    /// Carpeta de `maps/` con el número de misiones que contiene.
    Folder { name: String, count: usize },
    /// Misión editable con su ruta completa (`maps/...`).
    Mission { label: String, path: String },
}

impl LoadEntry {
    fn label(&self) -> String {
        match self {
            LoadEntry::Parent { label } => label.clone(),
            LoadEntry::Folder { name, count } => format!(
                "{name}/  ·  {count} misión{}",
                if *count == 1 { "" } else { "es" }
            ),
            LoadEntry::Mission { label, .. } => label.clone(),
        }
    }
}

fn load_dir_label(ed: &EditorState) -> String {
    if ed.load_dir.is_empty() {
        "maps/".to_string()
    } else {
        format!("maps/{}/", ed.load_dir.join("/"))
    }
}

/// Entradas visibles de la carpeta actual del navegador de misiones:
/// primero "volver" (si no estamos en maps/), luego carpetas y después
/// misiones. Todo se deriva de `mission_files()` para no mantener otra lista.
fn load_browser_entries(ed: &EditorState) -> Vec<LoadEntry> {
    let mut entries = Vec::new();
    if !ed.load_dir.is_empty() {
        let parent = if ed.load_dir.len() <= 1 {
            "maps/".to_string()
        } else {
            format!("maps/{}/", ed.load_dir[..ed.load_dir.len() - 1].join("/"))
        };
        entries.push(LoadEntry::Parent {
            label: format!("..  Subir a {parent}"),
        });
    }
    let prefix = if ed.load_dir.is_empty() {
        "maps/".to_string()
    } else {
        format!("maps/{}/", ed.load_dir.join("/"))
    };
    let mut folders: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    let mut missions: Vec<(String, String)> = Vec::new();
    for path in &ed.load_files {
        let Some(rest) = path.strip_prefix(&prefix) else {
            continue;
        };
        let mut parts = rest.split('/');
        let Some(first) = parts.next() else {
            continue;
        };
        if first.is_empty() {
            continue;
        }
        if parts.next().is_some() {
            *folders.entry(first.to_string()).or_default() += 1;
        } else {
            missions.push((first.to_string(), path.clone()));
        }
    }
    for (name, count) in folders {
        entries.push(LoadEntry::Folder { name, count });
    }
    missions.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    for (label, path) in missions {
        entries.push(LoadEntry::Mission { label, path });
    }
    entries
}

fn enter_load_folder(ed: &mut EditorState, name: &str) {
    ed.load_dir.push(name.to_string());
    ed.load_index = 0;
    ed.load_scroll = 0;
    ed.load_hold_dir = 0;
    ed.status = format!("Carpeta {} · elige una misión.", load_dir_label(ed));
}

fn leave_load_folder(ed: &mut EditorState) {
    ed.load_hold_dir = 0;
    if ed.load_dir.pop().is_some() {
        ed.load_index = 0;
        ed.load_scroll = 0;
        ed.status = format!(
            "Carpeta {} · elige una carpeta o misión.",
            load_dir_label(ed)
        );
    } else {
        ed.open_entry_menu();
    }
}

fn activate_load_entry(ed: &mut EditorState, entry: &LoadEntry) -> bool {
    match entry {
        LoadEntry::Parent { .. } => {
            leave_load_folder(ed);
            false
        }
        LoadEntry::Folder { name, .. } => {
            enter_load_folder(ed, name);
            false
        }
        LoadEntry::Mission { path, .. } => {
            ed.load_open = false;
            ed.load_menu = false;
            ed.load_hold_dir = 0;
            ed.load_dir.clear();
            if let Err(err) = ed.load_map(path) {
                ed.status = err;
            }
            true
        }
    }
}

fn load_dialog_rect() -> Rect {
    use macroquad::prelude::*;
    let w = (screen_width() - 80.0).clamp(360.0, 660.0);
    let h = (screen_height() - 60.0).clamp(300.0, 540.0);
    Rect::new(
        (screen_width() - w) / 2.0,
        (screen_height() - h) / 2.0,
        w,
        h,
    )
}

fn load_visible_rows(area: Rect) -> usize {
    (((area.h - 84.0) / LOAD_ROW_H).floor() as usize).max(4)
}

fn load_row_rect(area: Rect, row: usize) -> Rect {
    Rect::new(
        area.x + 14.0,
        area.y + 48.0 + row as f32 * LOAD_ROW_H,
        area.w - 28.0,
        LOAD_ROW_H - 3.0,
    )
}

fn clamp_load_scroll(ed: &mut EditorState, rows: usize, total: usize) {
    if total == 0 {
        ed.load_index = 0;
        ed.load_scroll = 0;
        return;
    }
    ed.load_index = ed.load_index.min(total - 1);
    let max_scroll = total.saturating_sub(rows);
    ed.load_scroll = ed.load_scroll.min(max_scroll);
    if ed.load_index < ed.load_scroll {
        ed.load_scroll = ed.load_index;
    }
    if ed.load_index >= ed.load_scroll + rows {
        ed.load_scroll = ed.load_index + 1 - rows;
    }
    ed.load_scroll = ed.load_scroll.min(max_scroll);
}

/// Aplica una opción del submenú inicial: 0 campaña, 1 misión, 2 editar.
fn apply_entry_choice(ed: &mut EditorState, choice: usize) {
    match choice {
        0 => {
            *ed = EditorState::new();
            ed.selection_mode = true;
            ed.kind = EditorKind::Campaign;
            ed.name = "campana_custom".to_string();
            ed.campaign_name_auto = true;
            ed.campaign_meta_owned = true;
            ed.step = EditorStep::Campaign;
            ed.status =
                "Nueva campaña: edita sus datos (1-7) y pulsa N para crear su primera misión."
                    .to_string();
        }
        1 => {
            *ed = EditorState::new();
            ed.selection_mode = true;
            ed.kind = EditorKind::Mission;
            ed.status =
                "Nueva misión en blanco. Flechas/IzqDer: tamaño. Enter: pintar.".to_string();
        }
        2 => ed.open_load_dialog(),
        _ => {}
    }
}

fn handle_load_dialog(ed: &mut EditorState) -> bool {
    if ed.load_menu {
        handle_entry_menu(ed)
    } else {
        handle_edit_list(ed)
    }
}

/// Geometría del submenú inicial: cabecera despejada, tres tarjetas
/// grandes con icono a la izquierda y panel de detalle a la derecha.
fn entry_menu_layout() -> ([Rect; 3], Option<Rect>) {
    use macroquad::prelude::*;
    let (w, h) = (screen_width(), screen_height());
    let content_w = (w - 88.0).clamp(320.0, 1120.0);
    let wide = w >= 980.0;
    let info_w = if wide {
        (content_w * 0.38).clamp(330.0, 420.0)
    } else {
        0.0
    };
    let col_gap = 28.0;
    let card_w = if wide {
        content_w - info_w - col_gap
    } else {
        content_w
    };
    let card_h = 100.0;
    let gap = 14.0;
    let cards_h = 3.0 * card_h + 2.0 * gap;
    let header_h = 128.0;
    let group_h = header_h + cards_h;
    let top = ((h - group_h - 54.0) * 0.5).max(24.0);
    let x = (w - content_w) * 0.5;
    let y0 = top + header_h;
    let rects =
        std::array::from_fn(|i| Rect::new(x, y0 + i as f32 * (card_h + gap), card_w, card_h));
    let info = wide.then(|| Rect::new(x + card_w + col_gap, y0, info_w, cards_h));
    (rects, info)
}

fn handle_entry_menu(ed: &mut EditorState) -> bool {
    use macroquad::prelude::*;
    const OPTIONS: usize = 3;
    let (rects, _) = entry_menu_layout();
    if is_key_pressed(KeyCode::Escape) {
        ed.load_open = false;
        ed.load_menu = false;
        ed.load_hold_dir = 0;
        ed.load_delete_pending = None;
        ed.status = "Volviendo al menú principal.".to_string();
        return true;
    }
    if is_key_pressed(KeyCode::Up) {
        ed.load_index = ed.load_index.saturating_sub(1);
    }
    if is_key_pressed(KeyCode::Down) && ed.load_index + 1 < OPTIONS {
        ed.load_index += 1;
    }
    if is_key_pressed(KeyCode::Home) {
        ed.load_index = 0;
    }
    if is_key_pressed(KeyCode::End) {
        ed.load_index = OPTIONS - 1;
    }
    let (mx, my) = mouse_position();
    let mp = vec2(mx, my);
    let wheel = mouse_wheel().1;
    if wheel.abs() > 0.01 {
        if wheel > 0.0 {
            ed.load_index = ed.load_index.saturating_sub(1);
        } else {
            ed.load_index = (ed.load_index + 1).min(OPTIONS - 1);
        }
    }
    let mut choose = false;
    let direct = if is_key_pressed(KeyCode::Key1) {
        Some(0)
    } else if is_key_pressed(KeyCode::Key2) {
        Some(1)
    } else if is_key_pressed(KeyCode::Key3) {
        Some(2)
    } else {
        None
    };
    if let Some(choice) = direct {
        ed.load_index = choice;
        choose = true;
    }
    if is_mouse_button_pressed(MouseButton::Left) {
        for (row, rect) in rects.iter().enumerate() {
            if point_in_rect(*rect, mp) {
                ed.load_index = row;
                choose = true;
                break;
            }
        }
    }
    if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
        choose = true;
    }
    if choose {
        let choice = ed.load_index.min(OPTIONS - 1);
        apply_entry_choice(ed, choice);
    }
    false
}

fn handle_edit_list(ed: &mut EditorState) -> bool {
    use macroquad::prelude::*;
    let area = load_dialog_rect();
    let rows = load_visible_rows(area);
    if is_key_pressed(KeyCode::Escape) && ed.load_delete_pending.is_some() {
        let pending = ed.load_delete_pending.take().unwrap_or_default();
        ed.status = format!("Borrado cancelado: {pending}.");
        return false;
    }
    if is_key_pressed(KeyCode::Escape)
        || is_key_pressed(KeyCode::Left)
        || is_key_pressed(KeyCode::Backspace)
    {
        leave_load_folder(ed);
        return false;
    }
    let entries = load_browser_entries(ed);
    let total = entries.len();
    if total == 0 {
        return false;
    }
    if is_key_pressed(KeyCode::Delete) {
        let index = ed.load_index.min(total - 1);
        match &entries[index] {
            LoadEntry::Mission { label, path } => {
                if ed.load_delete_pending.as_deref() == Some(path.as_str()) {
                    match delete_mission_file(path) {
                        Ok(()) => {
                            ed.load_delete_pending = None;
                            ed.load_files = EditorState::mission_files();
                            let new_total = load_browser_entries(ed).len();
                            ed.load_index = ed.load_index.min(new_total.saturating_sub(1));
                            ed.load_scroll = 0;
                            ed.status = format!("Misión borrada: {label}.");
                        }
                        Err(err) => {
                            ed.load_delete_pending = None;
                            ed.status = format!("No se pudo borrar {label}: {err}");
                        }
                    }
                } else {
                    ed.load_delete_pending = Some(path.clone());
                    ed.status = format!(
                        "¿Borrar la misión {label}? Pulsa Supr otra vez para confirmar o Esc para cancelar."
                    );
                }
            }
            LoadEntry::Folder { name, .. } => {
                ed.load_delete_pending = None;
                ed.status = format!(
                    "Entra en la carpeta {name}/ para borrar sus misiones (no se borran carpetas completas)."
                );
            }
            LoadEntry::Parent { .. } => {
                ed.load_delete_pending = None;
                ed.status = "Selecciona una misión para borrarla.".to_string();
            }
        }
        return false;
    }
    let now = get_time();
    let up_pressed = is_key_pressed(KeyCode::Up);
    let down_pressed = is_key_pressed(KeyCode::Down);
    let up_held = is_key_down(KeyCode::Up);
    let down_held = is_key_down(KeyCode::Down);
    let mut delta: i16 = 0;
    if up_pressed {
        ed.load_hold_dir = -1;
        ed.load_hold_since = now;
        ed.load_repeat_at = now + 0.28;
        delta = -1;
    } else if down_pressed {
        ed.load_hold_dir = 1;
        ed.load_hold_since = now;
        ed.load_repeat_at = now + 0.28;
        delta = 1;
    } else {
        let held = if up_held && !down_held {
            -1
        } else if down_held && !up_held {
            1
        } else {
            0
        };
        if held == 0 {
            ed.load_hold_dir = 0;
        } else if held != ed.load_hold_dir {
            ed.load_hold_dir = held;
            ed.load_hold_since = now;
            ed.load_repeat_at = now + 0.28;
            delta = held as i16;
        } else if now >= ed.load_repeat_at {
            delta = held as i16;
            let interval = if now - ed.load_hold_since > 1.1 {
                0.022
            } else {
                0.048
            };
            ed.load_repeat_at = now + interval;
        }
    }
    if delta < 0 {
        ed.load_index = ed.load_index.saturating_sub((-delta) as usize);
    } else if delta > 0 {
        ed.load_index = (ed.load_index + delta as usize).min(total - 1);
    }
    if is_key_pressed(KeyCode::PageUp) {
        ed.load_index = ed.load_index.saturating_sub(rows);
    }
    if is_key_pressed(KeyCode::PageDown) {
        ed.load_index = (ed.load_index + rows).min(total - 1);
    }
    if is_key_pressed(KeyCode::Home) {
        ed.load_index = 0;
    }
    if is_key_pressed(KeyCode::End) {
        ed.load_index = total - 1;
    }
    let wheel = mouse_wheel().1;
    if wheel.abs() > 0.01 {
        if wheel > 0.0 {
            ed.load_index = ed.load_index.saturating_sub(1);
        } else {
            ed.load_index = (ed.load_index + 1).min(total - 1);
        }
    }
    clamp_load_scroll(ed, rows, total);
    let mut activate_now = false;
    let mut open_selected_folder = false;
    if is_mouse_button_pressed(MouseButton::Left) {
        let (mx, my) = mouse_position();
        let mp = vec2(mx, my);
        for row in 0..rows {
            let idx = ed.load_scroll + row;
            if idx >= total {
                break;
            }
            if point_in_rect(load_row_rect(area, row), mp) {
                ed.load_index = idx;
                activate_now = true;
                break;
            }
        }
    }
    if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
        activate_now = true;
    }
    if is_key_pressed(KeyCode::Right) {
        open_selected_folder = true;
    }
    if activate_now {
        let index = ed.load_index.min(total - 1);
        let entry = entries[index].clone();
        let _ = activate_load_entry(ed, &entry);
    } else if open_selected_folder {
        let index = ed.load_index.min(total - 1);
        if matches!(entries[index], LoadEntry::Folder { .. }) {
            let entry = entries[index].clone();
            let _ = activate_load_entry(ed, &entry);
        }
    }
    false
}

/// Borra del disco una misión de `maps/` (solo archivos .txt dentro de maps/).
fn delete_mission_file(path: &str) -> Result<(), String> {
    if !path.starts_with("maps/") || !path.ends_with(".txt") || path.contains("..") {
        return Err("ruta no permitida".to_string());
    }
    let full = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    if !full.is_file() {
        return Err("el archivo ya no existe".to_string());
    }
    std::fs::remove_file(&full).map_err(|e| e.to_string())
}

fn draw_entry_row(area: Rect, row: usize, label: &str, selected: bool, hot: bool, folder: bool) {
    use macroquad::prelude::*;
    let rect = load_row_rect(area, row);
    if selected {
        draw_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            Color::new(0.23, 0.19, 0.14, 1.0),
        );
        draw_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            1.0,
            crate::gfx::theme::active().gold,
        );
    } else if hot {
        draw_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            1.0,
            crate::gfx::theme::active().bronze,
        );
    }
    let text = crate::gfx::menu::ellipsis(label, rect.w - 16.0, 14);
    crate::gfx::menu::text(
        &text,
        rect.x + 8.0,
        rect.y + 16.0,
        14.0,
        if selected {
            crate::gfx::theme::active().gold
        } else if hot {
            WHITE
        } else if folder {
            Color::new(0.68, 0.86, 1.0, 1.0)
        } else {
            Color::new(0.90, 0.87, 0.78, 1.0)
        },
    );
}

struct EntryOption {
    title: &'static str,
    hint: &'static str,
    tag: &'static str,
    icon: &'static str,
    description: &'static str,
    bullets: &'static [&'static str],
}

const ENTRY_OPTIONS: [EntryOption; 3] = [
    EntryOption {
        title: "Crear campaña",
        hint: "Carpeta maps/<nombre>/ con campana.txt y misiones",
        tag: "NUEVA CAMPAÑA",
        icon: "images/Editor/menu_crear_campana.png",
        description: "Organiza una campaña completa en su propia carpeta, con narrativa y varias misiones dentro.",
        bullets: &[
            "Crea maps/<nombre>/campana.txt con historia, reglas, notas y cartas.",
            "El nombre de la carpeta sale del título abreviado o puedes escribirlo.",
            "Pulsa N para añadir mision01.txt, mision02.txt… dentro.",
            "Al guardar se escribe la misión actual y el archivo de campaña.",
        ],
    },
    EntryOption {
        title: "Crear misión",
        hint: "Asistente rápido: tamaño, contenido y probar",
        tag: "MISIÓN SUELTA",
        icon: "images/Editor/menu_crear_mision.png",
        description: "Un único archivo .txt listo para jugar o compartir, sin carpeta de campaña.",
        bullets: &[
            "Se guarda en maps/<nombre>.txt.",
            "Asistente de tamaño (12×10, 16×12, 24×18) y plantillas.",
            "Flujo: Tablero → Contenido → Misión → Probar.",
            "Botón Probar (F6) siempre visible sin guardar la misión final.",
        ],
    },
    EntryOption {
        title: "Editar misión",
        hint: "Carga y modifica una misión guardada",
        tag: "EDITAR",
        icon: "images/Editor/menu_editar_mision.png",
        description: "Abre una misión ya guardada y sigue trabajando exactamente sobre su archivo original.",
        bullets: &[
            "Misiones sueltas, de campaña o expansiones de maps/.",
            "Al guardar se sobrescribe el mismo archivo original.",
            "Las misiones de campaña conservan su campana.txt.",
            "Esc en la lista vuelve a este menú.",
        ],
    },
];

fn draw_entry_menu(ed: &EditorState, assets: &Assets) {
    use macroquad::prelude::*;
    let (w, h) = (screen_width(), screen_height());
    draw_rectangle(0.0, 0.0, w, h, Color::new(0.065, 0.058, 0.095, 1.0));
    // Fondo con bandas y viñeta, coherente con el resto del juego.
    for i in 0..14 {
        let k = i as f32 / 14.0;
        draw_rectangle_lines(
            k * w * 0.45,
            k * h * 0.45,
            w * (1.0 - k * 0.9),
            h * (1.0 - k * 0.9),
            2.0,
            Color::new(0.0, 0.0, 0.0, 0.035),
        );
    }
    draw_circle(
        w * 0.5,
        h * 0.10,
        h * 0.24,
        Color::new(0.20, 0.15, 0.08, 0.12),
    );
    let (rects, info_rect) = entry_menu_layout();
    let top = rects[0].y - 128.0;
    let cx = w * 0.5;
    // Cabecera.
    crate::gfx::menu::text_centered(
        "HERRAMIENTAS DEL NARRADOR",
        cx,
        top + 10.0,
        11.0,
        crate::gfx::theme::active().text_muted,
    );
    draw_line(
        cx - 210.0,
        top + 22.0,
        cx - 72.0,
        top + 22.0,
        1.0,
        Color::new(0.95, 0.80, 0.35, 0.35),
    );
    draw_line(
        cx + 72.0,
        top + 22.0,
        cx + 210.0,
        top + 22.0,
        1.0,
        Color::new(0.95, 0.80, 0.35, 0.35),
    );
    draw_circle(cx, top + 22.0, 4.0, crate::gfx::theme::active().gold);
    crate::gfx::menu::text_centered(
        "EDITOR DE MISIONES",
        cx + 3.0,
        top + 65.0 + 3.0,
        39.0,
        Color::new(0.0, 0.0, 0.0, 0.65),
    );
    crate::gfx::menu::text_centered(
        "EDITOR DE MISIONES",
        cx,
        top + 65.0,
        39.0,
        crate::gfx::theme::active().gold,
    );
    crate::gfx::menu::text_centered(
        "Crea una campaña, una misión suelta o edita una guardada",
        cx,
        top + 94.0,
        14.0,
        crate::gfx::theme::active().text_muted,
    );

    let (mx, my) = mouse_position();
    let mp = vec2(mx, my);
    let selected = ed.load_index.min(2);
    for (i, rect) in rects.iter().enumerate() {
        let opt = &ENTRY_OPTIONS[i];
        let hovered = point_in_rect(*rect, mp);
        let active = i == selected;
        // Sombra y tarjeta.
        draw_rectangle(
            rect.x + 4.0,
            rect.y + 5.0,
            rect.w,
            rect.h,
            Color::new(0.0, 0.0, 0.0, 0.38),
        );
        let fill = if active {
            Color::new(0.20, 0.16, 0.11, 1.0)
        } else if hovered {
            crate::gfx::theme::active().panel_hi
        } else {
            Color::new(0.115, 0.10, 0.16, 1.0)
        };
        draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);
        draw_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if active { 2.0 } else { 1.0 },
            if active {
                crate::gfx::theme::active().gold
            } else if hovered {
                Color::new(0.62, 0.56, 0.44, 1.0)
            } else {
                crate::gfx::theme::active().bronze
            },
        );
        if active {
            draw_rectangle(
                rect.x,
                rect.y,
                4.0,
                rect.h,
                crate::gfx::theme::active().gold,
            );
        }
        // Icono enmarcado.
        let icon_side = rect.h - 24.0;
        let icon_rect = Rect::new(rect.x + 16.0, rect.y + 12.0, icon_side, icon_side);
        draw_rectangle(
            icon_rect.x,
            icon_rect.y,
            icon_rect.w,
            icon_rect.h,
            Color::new(0.06, 0.05, 0.09, 0.95),
        );
        draw_rectangle_lines(
            icon_rect.x,
            icon_rect.y,
            icon_rect.w,
            icon_rect.h,
            1.0,
            if active {
                crate::gfx::theme::active().gold
            } else {
                crate::gfx::theme::active().bronze
            },
        );
        crate::gfx::assets::draw_fit(
            assets,
            opt.icon,
            icon_rect.x + 6.0,
            icon_rect.y + 6.0,
            icon_rect.w - 12.0,
            icon_rect.h - 12.0,
        );
        let text_x = icon_rect.x + icon_rect.w + 16.0;
        let text_w = (rect.x + rect.w - text_x - 32.0).max(80.0);
        crate::gfx::menu::text(
            opt.title,
            text_x,
            rect.y + 42.0,
            20.0,
            if active {
                crate::gfx::theme::active().gold
            } else {
                WHITE
            },
        );
        let hint = crate::gfx::menu::ellipsis(opt.hint, text_w, 13);
        crate::gfx::menu::text(
            &hint,
            text_x,
            rect.y + 70.0,
            13.0,
            crate::gfx::theme::active().text_muted,
        );
        // Número en insignia y flecha del elemento activo.
        let badge_c = vec2(rect.x + 18.0, rect.y + 18.0);
        draw_circle(
            badge_c.x,
            badge_c.y,
            11.0,
            Color::new(0.06, 0.05, 0.09, 0.95),
        );
        draw_circle_lines(
            badge_c.x,
            badge_c.y,
            10.0,
            1.0,
            if active {
                crate::gfx::theme::active().gold
            } else {
                crate::gfx::theme::active().bronze
            },
        );
        crate::gfx::menu::text_centered(
            &format!("{}", i + 1),
            badge_c.x,
            badge_c.y + 5.0,
            11.0,
            if active {
                crate::gfx::theme::active().gold
            } else {
                crate::gfx::theme::active().text_muted
            },
        );
        if active {
            crate::gfx::menu::text_centered(
                "›",
                rect.x + rect.w - 16.0,
                rect.y + rect.h * 0.5 + 9.0,
                24.0,
                crate::gfx::theme::active().gold,
            );
        }
    }

    if let Some(info) = info_rect {
        draw_rectangle(
            info.x + 4.0,
            info.y + 5.0,
            info.w,
            info.h,
            Color::new(0.0, 0.0, 0.0, 0.38),
        );
        draw_rectangle(
            info.x,
            info.y,
            info.w,
            info.h,
            Color::new(0.095, 0.082, 0.130, 1.0),
        );
        draw_rectangle_lines(
            info.x,
            info.y,
            info.w,
            info.h,
            1.0,
            crate::gfx::theme::active().bronze,
        );
        draw_rectangle(
            info.x,
            info.y,
            info.w,
            3.0,
            Color::new(0.95, 0.80, 0.35, 0.72),
        );
        let opt = &ENTRY_OPTIONS[selected];
        crate::gfx::menu::text(
            opt.tag,
            info.x + 20.0,
            info.y + 28.0,
            10.5,
            crate::gfx::theme::active().gold,
        );
        crate::gfx::menu::text(opt.title, info.x + 20.0, info.y + 58.0, 21.0, WHITE);
        let mut y = info.y + 80.0;
        for line in crate::gfx::menu::wrap_all(opt.description, info.w - 40.0, 13) {
            crate::gfx::menu::text(
                &line,
                info.x + 20.0,
                y,
                13.0,
                crate::gfx::theme::active().text_muted,
            );
            y += 18.0;
        }
        y += 4.0;
        draw_line(
            info.x + 16.0,
            y - 2.0,
            info.x + info.w - 16.0,
            y - 2.0,
            1.0,
            crate::gfx::theme::active().bronze,
        );
        y += 12.0;
        for bullet in opt.bullets {
            draw_circle(
                info.x + 22.0,
                y - 4.0,
                2.5,
                crate::gfx::theme::active().gold,
            );
            for line in crate::gfx::menu::wrap_all(bullet, info.w - 58.0, 12) {
                if y > info.y + info.h - 30.0 {
                    break;
                }
                crate::gfx::menu::text(&line, info.x + 32.0, y, 12.0, WHITE);
                y += 17.0;
            }
            y += 3.0;
        }
        let footer = if selected == 2 {
            format!("{} misiones guardadas en maps/", ed.load_files.len())
        } else {
            "Enter para continuar".to_string()
        };
        let footer = crate::gfx::menu::ellipsis(&footer, info.w - 40.0, 11);
        crate::gfx::menu::text(
            &footer,
            info.x + 20.0,
            info.y + info.h - 16.0,
            11.0,
            crate::gfx::theme::active().text_muted,
        );
    }

    crate::gfx::menu::text_centered(
        "↑ ↓ elegir  ·  Enter empezar  ·  1 / 2 / 3 acceso directo  ·  Esc/F10 menú principal",
        cx,
        h - 24.0,
        11.5,
        crate::gfx::theme::active().text_muted,
    );
}

fn draw_edit_list(ed: &EditorState) {
    use macroquad::prelude::*;
    let area = load_dialog_rect();
    let rows = load_visible_rows(area);
    let entries = load_browser_entries(ed);
    let total = entries.len();
    let mission_count = entries
        .iter()
        .filter(|entry| matches!(entry, LoadEntry::Mission { .. }))
        .count();
    draw_rectangle(
        0.0,
        0.0,
        screen_width(),
        screen_height(),
        Color::new(0.0, 0.0, 0.0, 0.68),
    );
    draw_rectangle(
        area.x,
        area.y,
        area.w,
        area.h,
        crate::gfx::theme::active().panel,
    );
    draw_rectangle_lines(
        area.x,
        area.y,
        area.w,
        area.h,
        2.0,
        crate::gfx::theme::active().gold,
    );
    let dir_label = load_dir_label(ed);
    let count_label = if ed.load_dir.is_empty() {
        format!("{} misiones en total", ed.load_files.len())
    } else {
        format!("{mission_count} misiones")
    };
    let title = crate::gfx::menu::ellipsis(
        &format!("EDITOR DE MISIONES — EDITAR · {dir_label} ({count_label})"),
        area.w - 32.0,
        17,
    );
    crate::gfx::menu::text(
        &title,
        area.x + 16.0,
        area.y + 30.0,
        17.0,
        crate::gfx::theme::active().gold,
    );
    if total == 0 {
        crate::gfx::menu::text(
            "Esta carpeta no tiene misiones para editar.",
            area.x + 16.0,
            area.y + 76.0,
            15.0,
            WHITE,
        );
    } else {
        let scroll = ed.load_scroll.min(total.saturating_sub(rows));
        for row in 0..rows {
            let idx = scroll + row;
            if idx >= total {
                break;
            }
            let selected = idx == ed.load_index.min(total - 1);
            let label = entries[idx].label();
            let folder = matches!(
                entries[idx],
                LoadEntry::Folder { .. } | LoadEntry::Parent { .. }
            );
            draw_entry_row(area, row, &label, selected, false, folder);
        }
        if total > rows {
            crate::gfx::menu::text(
                &format!(
                    "Mostrando {}-{} de {total}",
                    scroll + 1,
                    (scroll + rows).min(total)
                ),
                area.x + 16.0,
                area.y + area.h - 34.0,
                12.0,
                crate::gfx::theme::active().text_muted,
            );
        }
    }
    let hint = if ed.load_dir.is_empty() {
        "↑↓ mantener · rueda · Enter/clic abrir · Supr borrar misión · Esc submenú · F10 menú principal"
    } else {
        "↑↓ mantener · rueda · Enter/clic abrir/cargar · Supr borrar · ←/Esc/Retroceso subir · F10 menú principal"
    };
    crate::gfx::menu::text(
        hint,
        area.x + 16.0,
        area.y + area.h - 14.0,
        13.0,
        crate::gfx::theme::active().text_muted,
    );
}

const SELECTOR_ROW_H: f32 = 23.0;

fn selector_dialog_rect() -> Rect {
    use macroquad::prelude::*;
    let w = (screen_width() - 80.0).clamp(360.0, 660.0);
    let h = (screen_height() - 60.0).clamp(300.0, 540.0);
    Rect::new(
        (screen_width() - w) / 2.0,
        (screen_height() - h) / 2.0,
        w,
        h,
    )
}

fn selector_visible_rows(area: Rect) -> usize {
    (((area.h - 112.0) / SELECTOR_ROW_H).floor() as usize).max(4)
}

fn selector_row_rect(area: Rect, row: usize) -> Rect {
    Rect::new(
        area.x + 14.0,
        area.y + 48.0 + row as f32 * SELECTOR_ROW_H,
        area.w - 28.0,
        SELECTOR_ROW_H - 3.0,
    )
}

fn clamp_selector_scroll(sel: &mut SelectorState, rows: usize) {
    let total = sel.options.len();
    let max_scroll = total.saturating_sub(rows);
    sel.index = sel.index.min(total.saturating_sub(1));
    sel.scroll = sel.scroll.min(max_scroll);
    if sel.index < sel.scroll {
        sel.scroll = sel.index;
    }
    if sel.index >= sel.scroll + rows {
        sel.scroll = sel.index + 1 - rows;
    }
    sel.scroll = sel.scroll.min(max_scroll);
}

fn handle_selector(ed: &mut EditorState) {
    use macroquad::prelude::*;
    let Some(mut sel) = ed.selector.take() else {
        return;
    };
    let area = selector_dialog_rect();
    let rows = selector_visible_rows(area);
    let total = sel.options.len();
    if total == 0 {
        ed.selector_hold_dir = 0;
        ed.status = "No hay opciones disponibles.".to_string();
        return;
    }
    if is_key_pressed(KeyCode::Escape) {
        ed.selector_hold_dir = 0;
        ed.status = "Selector cancelado.".to_string();
        return;
    }
    let now = get_time();
    let up_pressed = is_key_pressed(KeyCode::Up);
    let down_pressed = is_key_pressed(KeyCode::Down);
    let up_held = is_key_down(KeyCode::Up);
    let down_held = is_key_down(KeyCode::Down);
    let mut delta: i16 = 0;
    if up_pressed {
        ed.selector_hold_dir = -1;
        ed.selector_hold_since = now;
        ed.selector_repeat_at = now + 0.28;
        delta = -1;
    } else if down_pressed {
        ed.selector_hold_dir = 1;
        ed.selector_hold_since = now;
        ed.selector_repeat_at = now + 0.28;
        delta = 1;
    } else {
        let held = if up_held && !down_held {
            -1
        } else if down_held && !up_held {
            1
        } else {
            0
        };
        if held == 0 {
            ed.selector_hold_dir = 0;
        } else if held != ed.selector_hold_dir {
            ed.selector_hold_dir = held;
            ed.selector_hold_since = now;
            ed.selector_repeat_at = now + 0.28;
            delta = held as i16;
        } else if now >= ed.selector_repeat_at {
            delta = held as i16;
            let interval = if now - ed.selector_hold_since > 1.1 {
                0.022
            } else {
                0.048
            };
            ed.selector_repeat_at = now + interval;
        }
    }
    if delta < 0 {
        sel.index = sel.index.saturating_sub((-delta) as usize);
    } else if delta > 0 {
        sel.index = (sel.index + delta as usize).min(total - 1);
    }
    if is_key_pressed(KeyCode::PageUp) {
        sel.index = sel.index.saturating_sub(rows);
    }
    if is_key_pressed(KeyCode::PageDown) {
        sel.index = (sel.index + rows).min(total - 1);
    }
    if is_key_pressed(KeyCode::Home) {
        sel.index = 0;
    }
    if is_key_pressed(KeyCode::End) {
        sel.index = total - 1;
    }
    let (mx, my) = mouse_position();
    let mp = vec2(mx, my);
    let wheel = mouse_wheel().1;
    if wheel.abs() > 0.01 && point_in_rect(area, mp) {
        if wheel > 0.0 {
            sel.index = sel.index.saturating_sub(1);
        } else {
            sel.index = (sel.index + 1).min(total - 1);
        }
    }
    let mut confirm = false;
    if sel.multi {
        if is_key_pressed(KeyCode::Space) {
            if let Some(mark) = sel.marked.get_mut(sel.index) {
                *mark = !*mark;
            }
            sel.index = (sel.index + 1).min(total - 1);
        }
        if is_key_pressed(KeyCode::Enter) {
            confirm = true;
        }
    } else if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
        confirm = true;
    }
    if is_mouse_button_pressed(MouseButton::Left) && point_in_rect(area, mp) {
        let scroll = sel.scroll.min(total.saturating_sub(rows));
        for row in 0..rows {
            let idx = scroll + row;
            if idx >= total {
                break;
            }
            if point_in_rect(selector_row_rect(area, row), mp) {
                sel.index = idx;
                if sel.multi {
                    if let Some(mark) = sel.marked.get_mut(idx) {
                        *mark = !*mark;
                    }
                } else {
                    confirm = true;
                }
                break;
            }
        }
    }
    clamp_selector_scroll(&mut sel, rows);
    if confirm {
        ed.selector_hold_dir = 0;
        let chosen: Vec<String> = if sel.multi {
            let marked: Vec<String> = sel
                .options
                .iter()
                .zip(sel.marked.iter())
                .filter(|(_, mark)| **mark)
                .map(|(opt, _)| opt.value.clone())
                .collect();
            if marked.is_empty() {
                vec![sel.options[sel.index].value.clone()]
            } else {
                marked
            }
        } else {
            vec![sel.options[sel.index].value.clone()]
        };
        let purpose = sel.purpose;
        apply_selector_choices(ed, purpose, chosen);
        return;
    }
    ed.selector = Some(sel);
}

fn draw_selector_dialog(sel: &SelectorState) {
    use macroquad::prelude::*;
    let area = selector_dialog_rect();
    let rows = selector_visible_rows(area);
    let total = sel.options.len();
    draw_rectangle(
        0.0,
        0.0,
        screen_width(),
        screen_height(),
        Color::new(0.0, 0.0, 0.0, 0.72),
    );
    draw_rectangle(
        area.x,
        area.y,
        area.w,
        area.h,
        crate::gfx::theme::active().panel,
    );
    draw_rectangle_lines(
        area.x,
        area.y,
        area.w,
        area.h,
        2.0,
        crate::gfx::theme::active().gold,
    );
    let title = crate::gfx::menu::ellipsis(&sel.title, area.w - 32.0, 17);
    crate::gfx::menu::text(
        &title,
        area.x + 16.0,
        area.y + 30.0,
        17.0,
        crate::gfx::theme::active().gold,
    );
    let scroll = sel.scroll.min(total.saturating_sub(rows));
    for row in 0..rows {
        let idx = scroll + row;
        if idx >= total {
            break;
        }
        let rect = selector_row_rect(area, row);
        let selected = idx == sel.index;
        let marked = sel.multi && sel.marked.get(idx).copied().unwrap_or(false);
        if selected {
            draw_rectangle(
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                Color::new(0.23, 0.19, 0.14, 1.0),
            );
            draw_rectangle_lines(
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                1.0,
                crate::gfx::theme::active().gold,
            );
        } else if marked {
            draw_rectangle(
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                Color::new(0.12, 0.20, 0.14, 1.0),
            );
            draw_rectangle_lines(
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                1.0,
                Color::new(0.45, 0.80, 0.55, 1.0),
            );
        }
        let prefix = if sel.multi {
            if marked { "[x] " } else { "[ ] " }
        } else if selected {
            "> "
        } else {
            "  "
        };
        let label = format!("{prefix}{}", sel.options[idx].label);
        let label = crate::gfx::menu::ellipsis(&label, rect.w - 12.0, 14);
        let color = if selected {
            crate::gfx::theme::active().gold
        } else if marked {
            Color::new(0.65, 0.95, 0.70, 1.0)
        } else {
            WHITE
        };
        crate::gfx::menu::text(&label, rect.x + 8.0, rect.y + 16.0, 14.0, color);
    }
    if total > rows {
        crate::gfx::menu::text(
            &format!(
                "Mostrando {}-{} de {total}",
                scroll + 1,
                (scroll + rows).min(total)
            ),
            area.x + 16.0,
            area.y + area.h - 62.0,
            12.0,
            crate::gfx::theme::active().text_muted,
        );
    }
    if sel.multi {
        let marked_count = sel.marked.iter().filter(|mark| **mark).count();
        let info = if marked_count == 0 {
            "Sin marcas: Enter elige la opción resaltada.".to_string()
        } else {
            format!("{marked_count} opción(es) marcada(s).")
        };
        crate::gfx::menu::text(
            &info,
            area.x + 16.0,
            area.y + area.h - 34.0,
            12.0,
            crate::gfx::theme::active().text_muted,
        );
        crate::gfx::menu::text(
            "↑↓ mover (mantén pulsado) · Espacio marca · Enter confirma · Esc cancela",
            area.x + 16.0,
            area.y + area.h - 14.0,
            12.0,
            crate::gfx::theme::active().text_muted,
        );
    } else {
        crate::gfx::menu::text(
            "↑↓ mover (mantén pulsado) · rueda · Enter/clic elegir · Esc cancela",
            area.x + 16.0,
            area.y + area.h - 14.0,
            12.0,
            crate::gfx::theme::active().text_muted,
        );
    }
}

fn draw_splitter(ed: &EditorState) {
    use macroquad::prelude::*;
    let rect = splitter_rect(ed);
    let mp = vec2(mouse_position().0, mouse_position().1);
    let hover = point_in_rect(rect, mp);
    let active = ed.panel_dragging || hover;
    let center = rect.x + rect.w / 2.0;
    let col = if active {
        crate::gfx::theme::active().gold
    } else {
        crate::gfx::theme::active().text_muted
    };
    draw_line(
        center,
        rect.y + 6.0,
        center,
        rect.y + rect.h - 6.0,
        2.0,
        if active {
            Color::new(0.95, 0.80, 0.35, 0.75)
        } else {
            Color::new(0.36, 0.33, 0.42, 0.55)
        },
    );
    // Agarre central con puntos.
    let grip_y = rect.y + rect.h * 0.5;
    draw_rectangle(
        center - 7.0,
        grip_y - 30.0,
        14.0,
        60.0,
        if active {
            Color::new(0.22, 0.18, 0.12, 0.95)
        } else {
            Color::new(0.13, 0.115, 0.17, 0.92)
        },
    );
    draw_rectangle_lines(
        center - 7.0,
        grip_y - 30.0,
        14.0,
        60.0,
        1.0,
        if active {
            crate::gfx::theme::active().gold
        } else {
            crate::gfx::theme::active().bronze
        },
    );
    for i in -2..=2 {
        draw_circle(center, grip_y + i as f32 * 10.0, 1.8, col);
    }
}

fn draw_editor_backdrop(ed: &EditorState) {
    use macroquad::prelude::*;
    let pal = crate::gfx::theme::active();
    let (w, h) = (screen_width(), screen_height());
    draw_rectangle(0.0, 0.0, w, h, pal.bg);
    // Viñeta suave para dar profundidad al lienzo.
    for i in 0..10 {
        let k = i as f32 / 10.0;
        draw_rectangle_lines(
            k * w * 0.25,
            k * h * 0.25,
            w * (1.0 - k * 0.5),
            h * (1.0 - k * 0.5),
            2.0,
            Color::new(0.0, 0.0, 0.0, 0.035),
        );
    }
    let canvas = canvas_rect(panel_width(ed));
    draw_rectangle(canvas.x, canvas.y, canvas.w, canvas.h, pal.void);
    let grid_step = 36.0;
    let mut x = canvas.x + grid_step;
    while x < canvas.x + canvas.w {
        draw_line(
            x,
            canvas.y,
            x,
            canvas.y + canvas.h,
            1.0,
            Color::new(1.0, 1.0, 1.0, 0.022),
        );
        x += grid_step;
    }
    let mut y = canvas.y + grid_step;
    while y < canvas.y + canvas.h {
        draw_line(
            canvas.x,
            y,
            canvas.x + canvas.w,
            y,
            1.0,
            Color::new(1.0, 1.0, 1.0, 0.022),
        );
        y += grid_step;
    }
    draw_rectangle_lines(canvas.x, canvas.y, canvas.w, canvas.h, 1.5, pal.bronze);
    // Barra superior.
    draw_rectangle(0.0, 0.0, w, TOP_BAR_H, pal.panel);
    draw_rectangle(
        0.0,
        TOP_BAR_H - 2.0,
        w,
        2.0,
        Color::new(pal.gold.r, pal.gold.g, pal.gold.b, 0.55),
    );
    // Barra de estado inferior.
    draw_rectangle(0.0, h - BOTTOM_BAR_H, w, BOTTOM_BAR_H, pal.void);
    draw_rectangle(
        0.0,
        h - BOTTOM_BAR_H,
        w,
        1.0,
        Color::new(pal.gold.r, pal.gold.g, pal.gold.b, 0.35),
    );
}

fn draw_top_bar(ed: &EditorState) {
    use macroquad::prelude::*;
    let pal = crate::gfx::theme::active();
    let w = screen_width();
    let narrow = w < 980.0;
    draw_rectangle(0.0, 0.0, w, TOP_BAR_H, pal.panel);
    draw_rectangle(0.0, TOP_BAR_H - 2.0, w, 2.0, pal.bronze);
    // Emblema.
    draw_circle(28.0, TOP_BAR_H / 2.0, 17.0, pal.panel_hi);
    draw_circle(28.0, TOP_BAR_H / 2.0, 15.0, pal.gold);
    draw_circle(28.0, TOP_BAR_H / 2.0, 12.0, pal.void);
    crate::gfx::menu::text_centered("HQ", 28.0, TOP_BAR_H / 2.0 + 4.0, 10.5, pal.gold);
    if narrow {
        crate::gfx::menu::text("EDITOR", 52.0, 34.0, 14.5, pal.gold);
    } else {
        crate::gfx::menu::text("HEROQUEST", 54.0, 24.0, 16.5, pal.gold);
        crate::gfx::menu::text(
            if ed.kind == EditorKind::Campaign {
                "EDITOR DE CAMPAÑA"
            } else {
                "EDITOR DE MISIONES"
            },
            54.0,
            43.0,
            11.5,
            pal.text_muted,
        );
        draw_line(236.0, 12.0, 236.0, TOP_BAR_H - 12.0, 1.0, pal.bronze);
    }
    // Tipo de contenido.
    let kind_label = match ed.kind {
        EditorKind::Mission => "MISIÓN",
        EditorKind::Campaign => "CAMPAÑA",
    };
    let pill_x = if narrow { 132.0 } else { 250.0 };
    let pill = Rect::new(pill_x, 15.0, 90.0, 26.0);
    draw_rectangle(
        pill.x,
        pill.y,
        pill.w,
        pill.h,
        if ed.kind == EditorKind::Campaign {
            pal.panel_hi
        } else {
            pal.panel
        },
    );
    draw_rectangle_lines(pill.x, pill.y, pill.w, pill.h, 1.0, pal.gold);
    crate::gfx::menu::text_centered(
        kind_label,
        pill.x + pill.w / 2.0,
        pill.y + 18.0,
        11.5,
        pal.gold_hi,
    );
    // Indicadores derecha: tamaño y zoom (se adaptan a ventanas estrechas).
    let margin = 12.0;
    let zoom_w = if narrow { 112.0 } else { 132.0 };
    let size_w = if narrow { 122.0 } else { 136.0 };
    let zoom_pill = Rect::new(w - margin - zoom_w, 14.0, zoom_w, 28.0);
    let size_pill = Rect::new(zoom_pill.x - 8.0 - size_w, 14.0, size_w, 28.0);
    for (rect, label, color) in [
        (
            size_pill,
            format!("MAPA {}×{}", ed.width, ed.height),
            pal.text,
        ),
        (zoom_pill, format!("ZOOM {:.0}%", ed.zoom * 100.0), pal.gold),
    ] {
        draw_rectangle(rect.x, rect.y, rect.w, rect.h, pal.bg);
        draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1.0, pal.bronze);
        let shown = crate::gfx::menu::ellipsis(&label, rect.w - 10.0, 11);
        crate::gfx::menu::text_centered(&shown, rect.x + rect.w / 2.0, rect.y + 19.0, 11.0, color);
    }
    // Título de la misión/campaña en el hueco entre tipo y tamaño.
    let title = if ed.kind == EditorKind::Campaign && !ed.campaign_title.trim().is_empty() {
        ed.campaign_title.clone()
    } else if !ed.mission_title.trim().is_empty() {
        ed.mission_title.clone()
    } else {
        ed.name.replace('_', " ")
    };
    let title_x = pill.x + pill.w + 14.0;
    let title_w = (size_pill.x - 12.0 - title_x).max(40.0);
    let shown = crate::gfx::menu::ellipsis(&title, title_w, 14);
    crate::gfx::menu::text(&shown, title_x, 34.0, 14.0, pal.text);
}

fn draw_bottom_bar(ed: &EditorState) {
    use macroquad::prelude::*;
    let pal = crate::gfx::theme::active();
    let w = screen_width();
    let h = screen_height();
    let y = h - BOTTOM_BAR_H;
    draw_rectangle(0.0, y, w, BOTTOM_BAR_H, pal.void);
    draw_rectangle(
        0.0,
        y,
        w,
        1.0,
        Color::new(pal.gold.r, pal.gold.g, pal.gold.b, 0.45),
    );
    draw_circle(18.0, y + BOTTOM_BAR_H / 2.0, 4.0, pal.gold);
    let status_w = (w * 0.44).max(180.0);
    let status = crate::gfx::menu::ellipsis(&ed.status, status_w, 12);
    crate::gfx::menu::text(
        &status,
        28.0,
        y + BOTTOM_BAR_H * 0.5 + 5.0,
        12.0,
        pal.gold_hi,
    );
    let help_text = if ed.spawn_edit.is_some() {
        "Clic mapa: colocar · clic der./Retroceso: quitar · M tipo · T añadir tipo · Enter confirmar · Esc cancelar"
    } else {
        footer_help(ed.step, ed.entity_tool_active, ed.selection_mode)
    };
    let right_pad = 16.0;
    let help_max = (w - status_w - 52.0 - right_pad).max(120.0);
    let help = crate::gfx::menu::ellipsis(help_text, help_max, 11);
    let size = crate::gfx::menu::scaled(11.0).round() as u16;
    let dims = measure_text(&help, None, size, 1.0);
    crate::gfx::menu::text(
        &help,
        (w - right_pad - dims.width).max(28.0 + status_w),
        y + BOTTOM_BAR_H * 0.5 + 5.0,
        11.0,
        pal.text_muted,
    );
}

/// Dibuja el editor: rejilla + paleta lateral con miniaturas reales. El
/// submenú inicial ocupa toda la pantalla como el menú principal; la lista
/// para editar se muestra como modal sobre el editor.
pub fn draw_editor(ed: &mut EditorState, assets: &Assets) {
    if ed.load_open && ed.load_menu {
        draw_entry_menu(ed, assets);
        return;
    }
    draw_editor_backdrop(ed);
    draw_grid(ed, assets);
    draw_panel(ed, assets);
    draw_splitter(ed);
    draw_top_bar(ed);
    draw_bottom_bar(ed);
    if ed.load_open {
        draw_edit_list(ed);
    }
    if let Some(selector) = &ed.selector {
        draw_selector_dialog(selector);
    }
}

fn tile_px(ed: &EditorState, panel_w: f32) -> (f32, f32, f32) {
    let canvas = canvas_rect(panel_w);
    let base = (canvas.w / ed.width as f32)
        .min(canvas.h / ed.height as f32)
        .clamp(4.0, 96.0);
    let tile = (base * ed.zoom).clamp(3.0, 144.0);
    let ox = canvas.x + (canvas.w - tile * ed.width as f32) / 2.0 + ed.pan.0;
    let oy = canvas.y + (canvas.h - tile * ed.height as f32) / 2.0 + ed.pan.1;
    (ox, oy, tile)
}

fn zoom_editor_at(ed: &mut EditorState, mx: f32, my: f32, delta: f32) {
    let (ox, oy, tile) = tile_px(ed, panel_width(ed));
    let fx = (mx - ox) / tile;
    let fy = (my - oy) / tile;
    let factor = if delta > 0.0 { 1.12 } else { 1.0 / 1.12 };
    ed.zoom = (ed.zoom * factor).clamp(0.35, 4.0);
    let (nox, noy, ntile) = tile_px(ed, panel_width(ed));
    ed.pan.0 += (mx - fx * ntile) - nox;
    ed.pan.1 += (my - fy * ntile) - noy;
}

const LAYER_CHIP_LABELS: [&str; 11] = [
    "Terreno",
    "Muebles",
    "Items",
    "Héroes",
    "Monstruos",
    "Trampas",
    "Salas",
    "Notas",
    "Efectos",
    "Diagn.",
    "Huella",
];

fn layer_chip_rects(ed: &EditorState) -> [(usize, Rect); 11] {
    use macroquad::prelude::*;
    let canvas = canvas_rect(panel_width(ed));
    let avail = (canvas.w - 24.0).max(320.0);
    let w = ((avail - 5.0 * 6.0) / 6.0).clamp(56.0, 82.0);
    let h = 23.0;
    let gap = 6.0;
    let x0 = canvas.x + 10.0;
    let y0 = canvas.y + 10.0;
    std::array::from_fn(|i| {
        let row = i / 6;
        let col = i % 6;
        (
            i,
            Rect::new(
                x0 + col as f32 * (w + gap),
                y0 + row as f32 * (h + 4.0),
                w,
                h,
            ),
        )
    })
}

fn layer_enabled(ed: &EditorState, index: usize) -> bool {
    match index {
        0 => ed.layers.terrain,
        1 => ed.layers.furniture,
        2 => ed.layers.overlays,
        3 => ed.layers.heroes,
        4 => ed.layers.monsters,
        5 => ed.layers.traps,
        6 => ed.layers.rooms,
        7 => ed.layers.labels,
        8 => ed.layers.effects,
        9 => ed.layers.diagnostics,
        _ => ed.layers.footprints,
    }
}

fn toggle_layer(ed: &mut EditorState, index: usize) {
    match index {
        0 => ed.layers.terrain = !ed.layers.terrain,
        1 => ed.layers.furniture = !ed.layers.furniture,
        2 => ed.layers.overlays = !ed.layers.overlays,
        3 => ed.layers.heroes = !ed.layers.heroes,
        4 => ed.layers.monsters = !ed.layers.monsters,
        5 => ed.layers.traps = !ed.layers.traps,
        6 => ed.layers.rooms = !ed.layers.rooms,
        7 => ed.layers.labels = !ed.layers.labels,
        8 => ed.layers.effects = !ed.layers.effects,
        9 => ed.layers.diagnostics = !ed.layers.diagnostics,
        _ => ed.layers.footprints = !ed.layers.footprints,
    }
    ed.status = format!(
        "Item {}: {}",
        LAYER_CHIP_LABELS[index.min(LAYER_CHIP_LABELS.len() - 1)],
        if layer_enabled(ed, index) {
            "visible"
        } else {
            "oculta"
        }
    );
}

fn minimap_rect(ed: &EditorState) -> Rect {
    use macroquad::prelude::*;
    let canvas = canvas_rect(panel_width(ed));
    let max_w = 176.0;
    let max_h = 130.0;
    let scale = (max_w / ed.width.max(1) as f32).min(max_h / ed.height.max(1) as f32);
    Rect::new(
        canvas.x + 10.0,
        canvas.y + 66.0,
        ed.width as f32 * scale,
        ed.height as f32 * scale,
    )
}

fn room_inspector_rect(ed: &EditorState) -> Option<Rect> {
    use macroquad::prelude::*;
    let room = ed.selected_room?;
    if room == 0 {
        return None;
    }
    let canvas = canvas_rect(panel_width(ed));
    let h = 214.0;
    let w = 320.0f32.min(canvas.w - 20.0);
    Some(Rect::new(
        canvas.x + 10.0,
        (canvas.y + canvas.h - h - 10.0).max(canvas.y + 10.0),
        w,
        h,
    ))
}

fn cell_color(tile: Tile, has_entity: bool) -> macroquad::prelude::Color {
    use macroquad::prelude::*;
    let pal = crate::gfx::theme::active();
    let base = match tile {
        Tile::Wall => pal.wall,
        Tile::Blocked => mix_color(pal.wall, pal.bronze, 0.35),
        Tile::Floor => pal.floor_a,
        Tile::Stairs => pal.movement,
        Tile::Door { open: false } => pal.gold,
        Tile::Door { open: true } => pal.parchment_shade,
        Tile::SecretDoor { .. } => pal.arcane,
        Tile::Trap { .. } => pal.danger,
        Tile::Pit { .. } => mix_color(pal.arcane, pal.void, 0.55),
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

fn mix_color(a: Color, b: Color, t: f32) -> Color {
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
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

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (f32, f32, f32) {
    let h = (h.rem_euclid(1.0)) * 6.0;
    let i = h.floor() as i32;
    let f = h - i as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));
    match i.rem_euclid(6) {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    }
}

/// Color opaco de cada sala para la paleta; el pasillo (0) es gris neutro y
/// cada sala recibe un tono distinto (ángulo áureo para separar vecinas).
fn room_swatch_color(room: u32) -> Color {
    if room == 0 {
        return Color::new(0.42, 0.42, 0.48, 1.0);
    }
    let hue = (room as f32 * 137.508) / 360.0;
    let (r, g, b) = hsv_to_rgb(hue, 0.55, 0.95);
    Color::new(r, g, b, 1.0)
}

fn room_tint_color(room: u32) -> Color {
    let c = room_swatch_color(room);
    Color::new(c.r, c.g, c.b, 0.30)
}

#[allow(clippy::too_many_arguments)]
fn draw_room_tile_rect(
    ed: &EditorState,
    assets: &Assets,
    image: &str,
    x: i32,
    y: i32,
    w: u32,
    h: u32,
    rotation: u16,
    ox: f32,
    oy: f32,
    tile: f32,
    alpha: f32,
    floor_only: bool,
) -> bool {
    if w == 0 || h == 0 {
        return false;
    }
    let Some(path) = crate::map::room_tile::room_tile_path(image) else {
        return false;
    };
    let Some(tex) = assets.get(path) else {
        return false;
    };
    let tw = tex.width();
    let th = tex.height();
    let mut drawn = false;
    for ly in 0..h as i32 {
        for lx in 0..w as i32 {
            let cx = x + lx;
            let cy = y + ly;
            if ed.idx(cx, cy).is_none() {
                continue;
            }
            if floor_only && !crate::gfx::map::tile_takes_room_art(ed.tile_at(cx, cy)) {
                continue;
            }
            let Some((u0, v0, u1, v1)) =
                crate::map::room_tile::rotated_source_uv(rotation, w, h, lx, ly)
            else {
                continue;
            };
            let px = ox + cx as f32 * tile;
            let py = oy + cy as f32 * tile;
            draw_texture_ex(
                &tex,
                px,
                py,
                Color::new(1.0, 1.0, 1.0, alpha),
                DrawTextureParams {
                    dest_size: Some(vec2(tile, tile)),
                    source: Some(Rect::new(u0 * tw, v0 * th, (u1 - u0) * tw, (v1 - v0) * th)),
                    // La UV elige la casilla de origen ya girada como bloque;
                    // además se gira el contenido de la casilla para rotar la
                    // imagen entera, no solo reubicar casillas sueltas.
                    rotation: (rotation % 360) as f32 * std::f32::consts::PI / 180.0,
                    pivot: Some(vec2(px + tile / 2.0, py + tile / 2.0)),
                    ..Default::default()
                },
            );
            drawn = true;
        }
    }
    drawn
}

fn editor_edge_blocked(
    ed: &EditorState,
    rooms: &[Vec<u32>],
    ax: i32,
    ay: i32,
    bx: i32,
    by: i32,
) -> bool {
    if ed.idx(bx, by).is_none() {
        return true;
    }
    let ta = ed.tile_at(ax, ay);
    let tb = ed.tile_at(bx, by);
    if matches!(ta, Tile::Wall | Tile::Blocked) || matches!(tb, Tile::Wall | Tile::Blocked) {
        return true;
    }
    let door_cell = |t: Tile| matches!(t, Tile::Door { .. } | Tile::SecretDoor { .. });
    if door_cell(ta) || door_cell(tb) {
        return false;
    }
    let ra = rooms
        .get(ay as usize)
        .and_then(|row| row.get(ax as usize))
        .copied()
        .unwrap_or(0);
    let rb = rooms
        .get(by as usize)
        .and_then(|row| row.get(bx as usize))
        .copied()
        .unwrap_or(0);
    if ra == rb {
        return false;
    }
    (ra != 0) || (rb != 0)
}

fn door_hit_at_pixel(ed: &EditorState, mx: f32, my: f32) -> Option<usize> {
    let (ox, oy, tile) = tile_px(ed, panel_width(ed));
    let gx = (mx - ox) / tile;
    let gy = (my - oy) / tile;
    if gx < 0.0 || gy < 0.0 || gx > ed.width as f32 || gy > ed.height as f32 {
        return None;
    }
    let mut best: Option<(f32, usize)> = None;
    for (i, d) in ed.doors.iter().enumerate() {
        let (dx, dy) = if d.dir == 0 {
            let edge_x = d.x as f32 + 1.0;
            let y0 = d.y as f32;
            let y1 = y0 + 1.0;
            let dist_x = (gx - edge_x).abs();
            let dist_y = if gy < y0 {
                y0 - gy
            } else if gy > y1 {
                gy - y1
            } else {
                0.0
            };
            (dist_x, dist_y)
        } else {
            let edge_y = d.y as f32 + 1.0;
            let x0 = d.x as f32;
            let x1 = x0 + 1.0;
            let dist_y = (gy - edge_y).abs();
            let dist_x = if gx < x0 {
                x0 - gx
            } else if gx > x1 {
                gx - x1
            } else {
                0.0
            };
            (dist_x, dist_y)
        };
        let dist = (dx * dx + dy * dy).sqrt();
        if dist <= 0.24 && best.is_none_or(|(bd, _)| dist < bd) {
            best = Some((dist, i));
        }
    }
    best.map(|(_, i)| i)
}

/// Vuelve al modo Seleccionar: sin brocha activa, cuadrado bajo el cursor y
/// clic derecho para deseleccionar.
fn enter_selection_mode(ed: &mut EditorState) {
    ed.clear_selection();
    ed.selected_room = None;
    ed.selection_mode = true;
    ed.entity_tool_active = false;
    ed.room_paint = None;
    ed.room_tile_choice = None;
    ed.room_split_tool = false;
    ed.room_split_corridor = false;
    ed.room_split_drag = None;
    ed.link_start = None;
    ed.rotation = 0;
    ed.status =
        "Selección: clic en un objeto para elegirlo · arrastrar para mover · R girar · Supr borrar · clic der.: deseleccionar"
            .to_string();
}

/// Elige el primer objeto bajo el cursor en modo Seleccionar; si no hay,
/// deselecciona (y deja la sala activa para el inspector si es una sala).
fn select_object_at_cursor(
    ed: &mut EditorState,
    cell: Option<(i32, i32)>,
    mx: f32,
    my: f32,
) -> bool {
    let hits = selection_hits_at(ed, cell, mx, my);
    if let Some(hit) = hits.first() {
        let (cx, cy) = cell.unwrap_or((0, 0));
        ed.selected_room = None;
        if ed.select_placed(hit.kind, hit.index, cx, cy) {
            return true;
        }
    }
    ed.clear_selection();
    if let Some((cx, cy)) = cell
        && ed.room_id_at(cx, cy) > 0
    {
        let room = ed.room_id_at(cx, cy);
        ed.selected_room = Some(room);
        ed.status =
            format!("Sala {room} seleccionada · Inspector abajo a la izquierda · F2 limpia");
    } else {
        ed.selected_room = None;
        ed.status = "Sin elemento seleccionado.".to_string();
    }
    false
}

fn selection_hit_at(
    ed: &EditorState,
    sel: EditorSelection,
    cell: Option<(i32, i32)>,
    mx: f32,
    my: f32,
) -> bool {
    match sel.kind {
        SelectionKind::Door => door_hit_at_pixel(ed, mx, my) == Some(sel.index),
        SelectionKind::RoomTile => cell.is_some_and(|(x, y)| {
            ed.room_tiles
                .get(sel.index)
                .is_some_and(|rt| rect_contains_cell(ed.room_tile_rect(rt), x, y))
        }),
        SelectionKind::Hero => cell.is_some_and(|(x, y)| {
            ed.heroes
                .get(sel.index)
                .is_some_and(|h| h.x == x && h.y == y)
        }),
        SelectionKind::Monster => cell.is_some_and(|(x, y)| {
            ed.monsters
                .get(sel.index)
                .is_some_and(|m| m.x == x && m.y == y)
        }),
        SelectionKind::Furniture => cell.is_some_and(|(x, y)| {
            ed.furniture
                .get(sel.index)
                .is_some_and(|f| ed.furniture_covers(f, x, y))
        }),
        SelectionKind::Tile => cell.is_some_and(|(x, y)| {
            ed.selected_rect()
                .is_some_and(|rect| rect_contains_cell(rect, x, y))
        }),
    }
}

/// Todos los elementos seleccionables bajo una casilla, de arriba a abajo:
/// puertas de borde, muebles/items, monstruos, héroes, elemento del terreno
/// (escalera, trampa, foso...) y loseta de habitación. Clic derecho repite
/// para ir pasando entre elementos apilados.
fn selection_hits_at(
    ed: &EditorState,
    cell: Option<(i32, i32)>,
    mx: f32,
    my: f32,
) -> Vec<EditorSelection> {
    let mut hits = Vec::new();
    if !ed.doors.is_empty()
        && let Some(i) = door_hit_at_pixel(ed, mx, my)
    {
        hits.push(EditorSelection {
            kind: SelectionKind::Door,
            index: i,
        });
    }
    if let Some((cx, cy)) = cell {
        hits.extend(selection_hits_in_cell(ed, cx, cy));
    }
    hits
}

fn selection_hits_in_cell(ed: &EditorState, cx: i32, cy: i32) -> Vec<EditorSelection> {
    let mut hits = Vec::new();
    for i in (0..ed.furniture.len()).rev() {
        if ed.furniture_covers(&ed.furniture[i], cx, cy) {
            hits.push(EditorSelection {
                kind: SelectionKind::Furniture,
                index: i,
            });
        }
    }
    for i in (0..ed.monsters.len()).rev() {
        let m = &ed.monsters[i];
        if m.x == cx && m.y == cy {
            hits.push(EditorSelection {
                kind: SelectionKind::Monster,
                index: i,
            });
        }
    }
    for i in (0..ed.heroes.len()).rev() {
        let h = &ed.heroes[i];
        if h.x == cx && h.y == cy {
            hits.push(EditorSelection {
                kind: SelectionKind::Hero,
                index: i,
            });
        }
    }
    if let Some(sel) = tile_feature_hit_at(ed, cx, cy) {
        hits.push(sel);
    }
    let rooms = ed.effective_room_ids();
    for (i, rt) in ed.room_tiles.iter().enumerate().rev() {
        let rect = room_tile_rect_from(rt, &rooms);
        if rect_contains_cell(rect, cx, cy) {
            hits.push(EditorSelection {
                kind: SelectionKind::RoomTile,
                index: i,
            });
        }
    }
    hits
}

fn update_room_split_drag(ed: &mut EditorState, cell: Option<(i32, i32)>, over_panel: bool) {
    use macroquad::prelude::MouseButton;
    if !over_panel
        && is_mouse_button_pressed(MouseButton::Left)
        && let Some(p) = cell
    {
        ed.room_split_drag = Some((p, p));
    }
    if let Some((start, mut end)) = ed.room_split_drag {
        if let Some(p) = cell {
            end = p;
            ed.room_split_drag = Some((start, end));
        }
        if !is_mouse_button_down(MouseButton::Left) {
            ed.room_split_drag = None;
            let result = if ed.room_split_corridor {
                ed.split_room_tile_rect_to_corridor(start.0, start.1, end.0, end.1)
            } else {
                ed.split_room_tile_rect(start.0, start.1, end.0, end.1)
            };
            if let Err(err) = result {
                ed.status = err;
            }
        }
    }
}

fn update_drag_input(ed: &mut EditorState, cell: Option<(i32, i32)>, left_down: bool) {
    let Some(mut drag) = ed.drag else {
        return;
    };
    if !left_down {
        ed.drag = None;
        return;
    }
    let Some((cx, cy)) = cell else {
        ed.drag = Some(drag);
        return;
    };
    let Some(sel) = ed.selected() else {
        ed.drag = None;
        return;
    };
    let target = (cx - drag.offset_x, cy - drag.offset_y);
    if ed.selected_anchor(sel) == Some(target) {
        ed.drag = Some(drag);
        return;
    }
    if !drag.history_pushed {
        ed.push_history();
        if ed.drag_selected_to_cursor(cx, cy) {
            drag.history_pushed = true;
        } else {
            ed.undo.pop();
        }
    } else {
        ed.drag_selected_to_cursor(cx, cy);
    }
    ed.drag = Some(drag);
}

fn draw_selection_highlight(ed: &EditorState, ox: f32, oy: f32, tile: f32) {
    use macroquad::prelude::*;
    let Some(sel) = ed.selected() else {
        return;
    };
    let color = Color::new(0.30, 0.95, 1.0, 1.0);
    if sel.kind == SelectionKind::Door {
        if let Some(d) = ed.doors.get(sel.index) {
            let px = ox + d.x as f32 * tile;
            let py = oy + d.y as f32 * tile;
            if d.dir == 0 {
                draw_rectangle_lines(px + tile - 4.0, py + 1.0, 8.0, tile - 2.0, 3.0, color);
            } else {
                draw_rectangle_lines(px + 1.0, py + tile - 4.0, tile - 2.0, 8.0, 3.0, color);
            }
        }
        return;
    }
    let Some((x, y, w, h)) = ed.selected_rect() else {
        return;
    };
    if w == 0 || h == 0 {
        return;
    }
    let px = ox + x as f32 * tile;
    let py = oy + y as f32 * tile;
    let pw = w as f32 * tile;
    let ph = h as f32 * tile;
    draw_rectangle_lines(px - 2.0, py - 2.0, pw + 4.0, ph + 4.0, 3.0, color);
    // Pequeñas esquinas para que se vea claramente qué pieza está elegida.
    let s = (tile * 0.22).clamp(4.0, 9.0);
    for (cx, cy) in [
        (px - 2.0, py - 2.0),
        (px + pw + 2.0 - s, py - 2.0),
        (px - 2.0, py + ph + 2.0 - s),
        (px + pw + 2.0 - s, py + ph + 2.0 - s),
    ] {
        draw_rectangle(cx, cy, s, s, color);
    }
}

fn draw_grid(ed: &EditorState, assets: &Assets) {
    use crate::gfx::assets::{draw_furniture_oriented, draw_icon};
    use macroquad::prelude::*;
    let (ox, oy, tile) = tile_px(ed, panel_width(ed));
    let rooms = ed.effective_room_ids();
    let stair_blocks = crate::gfx::map::stairs_blocks_for_tiles(&ed.tiles, ed.width, ed.height);
    let mut multi_covered: HashSet<(i32, i32)> = HashSet::new();
    let mut multi_spans: Vec<(i32, i32, u32, u32, crate::gfx::assets::TileIcon)> = Vec::new();
    for (bx, by, w, h) in stair_blocks {
        let Some(art) = crate::gfx::map::stairs_art(w, h) else {
            continue;
        };
        for sy in by..by + h as i32 {
            for sx in bx..bx + w as i32 {
                multi_covered.insert((sx, sy));
            }
        }
        multi_spans.push((bx, by, w, h, art));
    }
    if ed.layers.traps {
        for (bx, by, w, h) in crate::gfx::map::pit_blocks_for_tiles(&ed.tiles, ed.width, ed.height)
        {
            let art = if w == 2 && h == 2 {
                crate::gfx::assets::TileIcon::PitSquare
            } else {
                crate::gfx::assets::TileIcon::PitDouble
            };
            for sy in by..by + h as i32 {
                for sx in bx..bx + w as i32 {
                    multi_covered.insert((sx, sy));
                }
            }
            multi_spans.push((bx, by, w, h, art));
        }
        for (bx, by, w, h) in
            crate::gfx::map::blocked_blocks_for_tiles(&ed.tiles, ed.width, ed.height)
        {
            for sy in by..by + h as i32 {
                for sx in bx..bx + w as i32 {
                    multi_covered.insert((sx, sy));
                }
            }
            multi_spans.push((bx, by, w, h, crate::gfx::assets::TileIcon::BlockedDouble));
        }
    }
    for y in 0..ed.height as i32 {
        for x in 0..ed.width as i32 {
            let px = ox + x as f32 * tile;
            let py = oy + y as f32 * tile;
            let has_entity = (ed.layers.heroes && ed.heroes.iter().any(|e| e.x == x && e.y == y))
                || (ed.layers.monsters && ed.monsters.iter().any(|e| e.x == x && e.y == y))
                || ((ed.layers.furniture || ed.layers.overlays)
                    && ed.furniture.iter().any(|e| e.x == x && e.y == y));
            let raw_kind = ed.tile_at(x, y);
            let kind = if !ed.layers.traps
                && matches!(
                    raw_kind,
                    Tile::Trap { .. } | Tile::Pit { .. } | Tile::Blocked
                ) {
                Tile::Floor
            } else {
                raw_kind
            };
            if ed.layers.terrain {
                draw_rectangle(px, py, tile, tile, cell_color(kind, has_entity));
            } else {
                let c = if (x + y) % 2 == 0 {
                    Color::new(0.08, 0.075, 0.11, 1.0)
                } else {
                    Color::new(0.06, 0.055, 0.085, 1.0)
                };
                draw_rectangle(px, py, tile, tile, c);
            }
            let room = rooms
                .get(y as usize)
                .and_then(|row| row.get(x as usize))
                .copied()
                .unwrap_or(0);
            if ed.layers.terrain
                && room > 0
                && ed.layers.rooms
                && matches!(
                    kind,
                    Tile::Floor | Tile::Trap { .. } | Tile::Pit { .. } | Tile::Stairs
                )
            {
                draw_rectangle(px, py, tile, tile, room_tint_color(room));
            }
            if ed.layers.terrain
                && tile >= 14.0
                && !multi_covered.contains(&(x, y))
                && let Some(path) = tile_editor_icon(kind)
            {
                let rot = ed.tile_rotation_at(x, y);
                if !draw_furniture_oriented(
                    assets,
                    path,
                    px + 1.0,
                    py + 1.0,
                    tile - 2.0,
                    tile - 2.0,
                    (rot / 90) as u8,
                    WHITE,
                ) {
                    draw_icon(assets, path, px + 1.0, py + 1.0, tile - 2.0);
                }
            }
            draw_rectangle_lines(px, py, tile, tile, 1.0, BLACK);
        }
    }
    // Escaleras, fosos y bloqueos multipieza: un solo PNG para toda la loseta.
    if ed.layers.terrain {
        for (bx, by, w, h, art) in &multi_spans {
            let rot = ed.tile_rotation_at(*bx, *by);
            draw_furniture_oriented(
                assets,
                crate::gfx::assets::tile_icon(*art),
                ox + *bx as f32 * tile,
                oy + *by as f32 * tile,
                *w as f32 * tile,
                *h as f32 * tile,
                crate::gfx::map::block_art_quarter_turns(*w, *h, rot),
                WHITE,
            );
        }
    }
    // Losetas de habitación existentes (debajo de muros/entidades).
    for rt in &ed.room_tiles {
        if !ed.layers.terrain {
            break;
        }
        let (x, y, w, h) = if rt.w > 0 && rt.h > 0 {
            (rt.x, rt.y, rt.w, rt.h)
        } else {
            room_bbox_from_rooms(&rooms, rt.room).unwrap_or((rt.x, rt.y, rt.w, rt.h))
        };
        draw_room_tile_rect(
            ed,
            assets,
            &rt.image,
            x,
            y,
            w,
            h,
            rt.rotation,
            ox,
            oy,
            tile,
            1.0,
            true,
        );
    }
    // Muros de borde entre salas/pasillos y puertas de borde.
    let wall_w = (tile * 0.11).max(2.0);
    let wall_col = Color::new(0.18, 0.15, 0.20, 1.0);
    for y in 0..ed.height as i32 {
        for x in 0..ed.width as i32 {
            let px = ox + x as f32 * tile;
            let py = oy + y as f32 * tile;
            for dir in 0..2u8 {
                let (nx, ny) = crate::map::Map::edge_neighbor(x, y, dir);
                if ed.idx(nx, ny).is_none() {
                    continue;
                }
                if let Some(d) = ed
                    .doors
                    .iter()
                    .find(|d| d.x == x && d.y == y && d.dir == dir)
                {
                    // Las puertas dobles ocupan dos bordes contiguos: un solo
                    // PNG doble dibujado desde la casilla ancla (menor x/y).
                    if d.double {
                        let prev = if d.dir == 0 {
                            (d.x, d.y - 1)
                        } else {
                            (d.x - 1, d.y)
                        };
                        if ed
                            .doors
                            .iter()
                            .any(|o| o.double && o.dir == d.dir && o.x == prev.0 && o.y == prev.1)
                        {
                            continue;
                        }
                    }
                    // La puerta secreta usa su ficha propia de casilla completa
                    // (SecretDoor.png); el bloqueo/efecto sigue en el borde.
                    if d.secret
                        && draw_icon(
                            assets,
                            crate::gfx::assets::tile_icon(
                                crate::gfx::assets::TileIcon::SecretClosed,
                            ),
                            px + 1.0,
                            py + 1.0,
                            tile - 2.0,
                        )
                    {
                        continue;
                    }
                    let path = if d.double {
                        "images/Doors/Door_Double.png"
                    } else {
                        crate::gfx::assets::door_kind_icon(d.kind, d.open)
                    };
                    let tint = if d.open {
                        Color::new(1.0, 1.0, 1.0, 0.72)
                    } else {
                        WHITE
                    };
                    if crate::gfx::assets::draw_edge_door(
                        assets, path, px, py, tile, dir, d.double, tint,
                    ) {
                        continue;
                    }
                    let color = if d.secret {
                        Color::new(0.62, 0.38, 0.82, 1.0)
                    } else if d.open {
                        Color::new(0.62, 0.50, 0.30, 1.0)
                    } else {
                        Color::new(0.92, 0.70, 0.28, 1.0)
                    };
                    let (dx, dy, dw, dh) = if dir == 0 {
                        (px + tile - wall_w, py + 2.0, wall_w * 2.0, tile - 4.0)
                    } else {
                        (px + 2.0, py + tile - wall_w, tile - 4.0, wall_w * 2.0)
                    };
                    draw_rectangle(dx, dy, dw, dh, color);
                    draw_rectangle_lines(dx, dy, dw, dh, 1.0, Color::new(0.2, 0.1, 0.1, 1.0));
                    continue;
                }
                if editor_edge_blocked(ed, &rooms, x, y, nx, ny) {
                    if dir == 0 {
                        draw_rectangle(px + tile - wall_w / 2.0, py, wall_w, tile, wall_col);
                    } else {
                        draw_rectangle(px, py + tile - wall_w / 2.0, tile, wall_w, wall_col);
                    }
                }
            }
        }
    }
    // Enlaces de túnel de hielo y trampillas: línea guía + icono en cada extremo.
    for t in &ed.tunnels {
        let (ax, ay) = (
            ox + t.ax as f32 * tile + tile / 2.0,
            oy + t.ay as f32 * tile + tile / 2.0,
        );
        let (bx, by) = (
            ox + t.bx as f32 * tile + tile / 2.0,
            oy + t.by as f32 * tile + tile / 2.0,
        );
        draw_line(
            ax,
            ay,
            bx,
            by,
            (tile * 0.12).max(2.0),
            Color::new(0.35, 0.85, 1.0, 0.55),
        );
        for (tx, ty) in [(t.ax, t.ay), (t.bx, t.by)] {
            let px = ox + tx as f32 * tile;
            let py = oy + ty as f32 * tile;
            let _ = crate::gfx::assets::draw_icon(
                assets,
                crate::gfx::assets::tile_icon(crate::gfx::assets::TileIcon::IceTunnel),
                px,
                py,
                tile,
            );
        }
    }
    for t in &ed.trapdoors {
        let (ax, ay) = (
            ox + t.ax as f32 * tile + tile / 2.0,
            oy + t.ay as f32 * tile + tile / 2.0,
        );
        let (bx, by) = (
            ox + t.bx as f32 * tile + tile / 2.0,
            oy + t.by as f32 * tile + tile / 2.0,
        );
        draw_line(
            ax,
            ay,
            bx,
            by,
            (tile * 0.12).max(2.0),
            Color::new(0.90, 0.72, 0.35, 0.55),
        );
        for (tx, ty) in [(t.ax, t.ay), (t.bx, t.by)] {
            let px = ox + tx as f32 * tile;
            let py = oy + ty as f32 * tile;
            let _ = crate::gfx::assets::draw_icon(
                assets,
                crate::gfx::assets::tile_icon(crate::gfx::assets::TileIcon::Trapdoor),
                px,
                py,
                tile,
            );
        }
    }
    if let Some((sx, sy)) = ed.link_start {
        let px = ox + sx as f32 * tile;
        let py = oy + sy as f32 * tile;
        draw_rectangle_lines(
            px + 2.0,
            py + 2.0,
            tile - 4.0,
            tile - 4.0,
            2.5,
            Color::new(0.4, 0.95, 1.0, 0.95),
        );
    }
    // Portales A → B (un solo sentido) y destinos mágicos numerados.
    for p in &ed.portals {
        let (ax, ay) = (
            ox + p.ax as f32 * tile + tile / 2.0,
            oy + p.ay as f32 * tile + tile / 2.0,
        );
        let (bx, by) = (
            ox + p.bx as f32 * tile + tile / 2.0,
            oy + p.by as f32 * tile + tile / 2.0,
        );
        draw_line(
            ax,
            ay,
            bx,
            by,
            (tile * 0.10).max(1.5),
            Color::new(0.75, 0.55, 1.0, 0.55),
        );
        for (tx, ty, art) in [
            (p.ax, p.ay, crate::gfx::assets::TileIcon::TeleportA),
            (p.bx, p.by, crate::gfx::assets::TileIcon::TeleportB),
        ] {
            let px = ox + tx as f32 * tile;
            let py = oy + ty as f32 * tile;
            let _ = draw_icon(
                assets,
                crate::gfx::assets::tile_icon(art),
                px + tile * 0.04,
                py + tile * 0.04,
                tile * 0.92,
            );
        }
    }
    if let Some((sx, sy)) = ed.portal_start {
        let px = ox + sx as f32 * tile;
        let py = oy + sy as f32 * tile;
        let _ = draw_icon(
            assets,
            crate::gfx::assets::tile_icon(crate::gfx::assets::TileIcon::TeleportA),
            px + tile * 0.04,
            py + tile * 0.04,
            tile * 0.92,
        );
        draw_rectangle_lines(px + 2.0, py + 2.0, tile - 4.0, tile - 4.0, 2.5, YELLOW);
    }
    for &(number, tx, ty) in &ed.teleports {
        let px = ox + tx as f32 * tile;
        let py = oy + ty as f32 * tile;
        let badge = (tile * 0.48).clamp(10.0, 20.0);
        let bx = px + (tile - badge) / 2.0;
        let by = py + (tile - badge) / 2.0;
        draw_rectangle(bx, by, badge, badge, Color::new(0.22, 0.12, 0.36, 0.92));
        draw_rectangle_lines(bx, by, badge, badge, 1.5, Color::new(0.85, 0.70, 1.0, 1.0));
        let label = number.to_string();
        let size = (badge * 0.72).max(8.0);
        let width = measure_text(&label, None, size as u16, 1.0).width;
        draw_text(
            &label,
            bx + (badge - width) / 2.0,
            by + badge * 0.78,
            size,
            Color::new(0.95, 0.90, 1.0, 1.0),
        );
    }
    for &(ex, ey) in &ed.entries {
        let (px, py) = (ox + ex as f32 * tile, oy + ey as f32 * tile);
        draw_rectangle_lines(
            px + 2.0,
            py + 2.0,
            tile - 4.0,
            tile - 4.0,
            1.5,
            crate::gfx::theme::active().gold,
        );
        draw_text(
            "IN",
            px + 3.0,
            py + tile - 3.0,
            (tile * 0.32).max(8.0),
            crate::gfx::theme::active().gold,
        );
    }
    if let Some((ex, ey)) = ed.exit {
        let (px, py) = (ox + ex as f32 * tile, oy + ey as f32 * tile);
        draw_rectangle_lines(px + 1.0, py + 1.0, tile - 2.0, tile - 2.0, 2.5, GREEN);
        draw_text(
            "FIN",
            px + 2.0,
            py + tile - 3.0,
            (tile * 0.32).max(8.0),
            GREEN,
        );
    }
    if ed.layers.heroes {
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
    }
    if ed.layers.monsters {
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
    }
    for furniture in &ed.furniture {
        if furniture.blocks_movement && !ed.layers.furniture {
            continue;
        }
        if !furniture.blocks_movement && !ed.layers.overlays {
            continue;
        }
        let rotation = ed.furniture_rotation_at(furniture.x, furniture.y);
        let (bw, bh) = ed.base_footprint(furniture);
        let (w, h) = rotated_footprint(bw, bh, rotation);
        let px = ox + furniture.x as f32 * tile;
        let py = oy + furniture.y as f32 * tile;
        let fw = w as f32 * tile;
        let fh = h as f32 * tile;
        let drawn = crate::gfx::assets::furniture_icon(&furniture.name).is_some_and(|path| {
            draw_furniture_oriented(assets, path, px, py, fw, fh, (rotation / 90) as u8, WHITE)
        });
        if !drawn {
            draw_rectangle(
                px + tile * 0.15,
                py + tile * 0.15,
                (fw - tile * 0.3).max(2.0),
                (fh - tile * 0.3).max(2.0),
                YELLOW,
            );
        }
    }
    // Indicador de sala: etiqueta con la letra/número en la primera casilla
    // visible de cada habitación (la tinta tenue por sala ya se pintó arriba).
    let mut seen_rooms: HashSet<u32> = HashSet::new();
    if ed.layers.rooms {
        for y in 0..ed.height as i32 {
            for x in 0..ed.width as i32 {
                let room = rooms
                    .get(y as usize)
                    .and_then(|row| row.get(x as usize))
                    .copied()
                    .unwrap_or(0);
                if room == 0
                    || !matches!(
                        ed.tile_at(x, y),
                        Tile::Floor | Tile::Trap { .. } | Tile::Pit { .. } | Tile::Stairs
                    )
                    || !seen_rooms.insert(room)
                {
                    continue;
                }
                let px = ox + x as f32 * tile;
                let py = oy + y as f32 * tile;
                let badge = (tile * 0.42).clamp(8.0, 16.0);
                draw_rectangle(
                    px + 1.0,
                    py + 1.0,
                    badge,
                    badge,
                    Color::new(0.05, 0.04, 0.08, 0.78),
                );
                draw_rectangle_lines(
                    px + 1.0,
                    py + 1.0,
                    badge,
                    badge,
                    1.0,
                    crate::gfx::theme::active().gold,
                );
                let label = room_char(room, '?').to_string();
                crate::gfx::menu::text_centered(
                    &label,
                    px + 1.0 + badge / 2.0,
                    py + 1.0 + badge * 0.78,
                    (badge * 0.78).max(8.0),
                    crate::gfx::theme::active().gold,
                );
            }
        }
    }
    draw_selection_highlight(ed, ox, oy, tile);
    if ed.step == EditorStep::Effects && (ed.effect_darkness_selected || ed.darkness_area_pick) {
        for &(ax, ay) in &ed.darkness_areas {
            for (x, y) in editor_darkness_area_cells(ed, ax, ay) {
                let px = ox + x as f32 * tile;
                let py = oy + y as f32 * tile;
                draw_rectangle(
                    px + 1.0,
                    py + 1.0,
                    (tile - 2.0).max(2.0),
                    (tile - 2.0).max(2.0),
                    Color::new(0.32, 0.52, 1.0, 0.20),
                );
                draw_rectangle_lines(
                    px + 1.0,
                    py + 1.0,
                    (tile - 2.0).max(2.0),
                    (tile - 2.0).max(2.0),
                    1.0,
                    Color::new(0.45, 0.68, 1.0, 0.55),
                );
            }
        }
        if ed.darkness_area_pick {
            let (mx, my) = mouse_position();
            let mp = vec2(mx, my);
            if !point_in_rect(panel_rect(ed), mp)
                && let Some((hx, hy)) = pixel_to_cell_editor(ed, mx, my, panel_width(ed))
                && let Some(key) = editor_darkness_area_key(ed, hx, hy)
            {
                for (x, y) in editor_darkness_area_cells(ed, key.0, key.1) {
                    let px = ox + x as f32 * tile;
                    let py = oy + y as f32 * tile;
                    draw_rectangle(
                        px + 1.0,
                        py + 1.0,
                        (tile - 2.0).max(2.0),
                        (tile - 2.0).max(2.0),
                        Color::new(0.98, 0.78, 0.22, 0.18),
                    );
                    draw_rectangle_lines(
                        px + 1.0,
                        py + 1.0,
                        (tile - 2.0).max(2.0),
                        (tile - 2.0).max(2.0),
                        1.5,
                        Color::new(0.98, 0.78, 0.22, 0.85),
                    );
                }
            }
        }
    }
    if let Some(pick) = ed.effect_cell_pick
        && let Some(effect) = ed.effects.get(pick.effect_index())
    {
        let pick_cell = match pick {
            EffectCellPick::Trigger { .. } => effect.trigger_cell,
            EffectCellPick::Action { action_index, .. } => match effect.actions.get(action_index) {
                Some(EffectAction::Teleport { x, y })
                | Some(EffectAction::ClearBlocked { x, y })
                | Some(EffectAction::OpenDoor { x, y, .. }) => Some((*x, *y)),
                Some(EffectAction::OpenPassage { x, y, dir }) => {
                    let (nx, ny) = crate::map::Map::edge_neighbor(*x, *y, *dir);
                    let (px, py) = (ox + *x as f32 * tile, oy + *y as f32 * tile);
                    let thick = (tile * 0.16).max(3.0);
                    let color = crate::gfx::theme::active().gold;
                    let (ex, ey) = (ox + nx as f32 * tile, oy + ny as f32 * tile);
                    if *dir == 0 {
                        draw_rectangle(px + tile - thick / 2.0, py, thick, tile, color);
                    } else {
                        draw_rectangle(px, py + tile - thick / 2.0, tile, thick, color);
                    }
                    let _ = (ex, ey);
                    None
                }
                Some(EffectAction::RevealRoom(room)) => {
                    // Resaltar toda la sala asociada a la acción.
                    for y in 0..ed.height {
                        for x in 0..ed.width {
                            if ed.room_id_at(x as i32, y as i32) == *room && *room > 0 {
                                let px = ox + x as f32 * tile;
                                let py = oy + y as f32 * tile;
                                draw_rectangle(
                                    px + 2.0,
                                    py + 2.0,
                                    (tile - 4.0).max(2.0),
                                    (tile - 4.0).max(2.0),
                                    Color::new(0.98, 0.78, 0.22, 0.16),
                                );
                                draw_rectangle_lines(
                                    px + 2.0,
                                    py + 2.0,
                                    (tile - 4.0).max(2.0),
                                    (tile - 4.0).max(2.0),
                                    2.0,
                                    crate::gfx::theme::active().gold,
                                );
                            }
                        }
                    }
                    None
                }
                _ => None,
            },
        };
        if let Some((cx, cy)) = pick_cell
            && cx >= 0
            && cy >= 0
            && (cx as usize) < ed.width
            && (cy as usize) < ed.height
        {
            let px = ox + cx as f32 * tile;
            let py = oy + cy as f32 * tile;
            draw_rectangle(
                px + 2.0,
                py + 2.0,
                (tile - 4.0).max(2.0),
                (tile - 4.0).max(2.0),
                Color::new(0.98, 0.78, 0.22, 0.16),
            );
            draw_rectangle_lines(
                px + 2.0,
                py + 2.0,
                (tile - 4.0).max(2.0),
                (tile - 4.0).max(2.0),
                2.0,
                crate::gfx::theme::active().gold,
            );
        }
        let (mx, my) = mouse_position();
        let mp = vec2(mx, my);
        if !point_in_rect(panel_rect(ed), mp)
            && let Some((hx, hy)) = pixel_to_cell_editor(ed, mx, my, panel_width(ed))
        {
            let px = ox + hx as f32 * tile;
            let py = oy + hy as f32 * tile;
            draw_rectangle(
                px + 1.0,
                py + 1.0,
                (tile - 2.0).max(2.0),
                (tile - 2.0).max(2.0),
                Color::new(0.98, 0.78, 0.22, 0.28),
            );
            draw_rectangle_lines(px, py, tile, tile, 2.5, YELLOW);
        }
        if let EffectCellPick::Action {
            effect_index,
            action_index,
        } = pick
        {
            let is_passage = ed
                .effects
                .get(effect_index)
                .and_then(|e| e.actions.get(action_index))
                .is_some_and(|a| matches!(a, EffectAction::OpenPassage { .. }));
            if is_passage
                && !point_in_rect(panel_rect(ed), mp)
                && let Some((x, y, dir)) = effect_passage_hit_at_pixel(ed, mx, my)
            {
                let px = ox + x as f32 * tile;
                let py = oy + y as f32 * tile;
                let thick = (tile * 0.16).max(3.0);
                let color = crate::gfx::theme::active().gold;
                if dir == 0 {
                    draw_rectangle(px + tile - thick / 2.0, py, thick, tile, color);
                } else {
                    draw_rectangle(px, py + tile - thick / 2.0, tile, thick, color);
                }
            }
        }
    }
    if ed.room_split_tool
        && let Some((start, mut end)) = ed.room_split_drag
    {
        let (mx, my) = mouse_position();
        if let Some(p) = pixel_to_cell_editor(ed, mx, my, panel_width(ed)) {
            end = p;
        }
        let x0 = start.0.min(end.0);
        let y0 = start.1.min(end.1);
        let x1 = start.0.max(end.0);
        let y1 = start.1.max(end.1);
        let px = ox + x0 as f32 * tile;
        let py = oy + y0 as f32 * tile;
        let pw = (x1 - x0 + 1) as f32 * tile;
        let ph = (y1 - y0 + 1) as f32 * tile;
        let (fill, edge) = if ed.room_split_corridor {
            (
                Color::new(0.20, 1.0, 0.45, 0.20),
                Color::new(0.25, 1.0, 0.50, 0.95),
            )
        } else {
            (
                Color::new(1.0, 0.20, 0.20, 0.22),
                Color::new(1.0, 0.25, 0.25, 0.95),
            )
        };
        draw_rectangle(px, py, pw, ph, fill);
        draw_rectangle_lines(px, py, pw, ph, 2.5, edge);
    }

    // Invocaciones en edición: marca cada monstruo ya colocado sobre el mapa.
    if ed.step == EditorStep::Effects
        && let Some(spawn) = &ed.spawn_edit
    {
        for (i, placement) in spawn.placements.iter().enumerate() {
            let px = ox + placement.x as f32 * tile;
            let py = oy + placement.y as f32 * tile;
            draw_rectangle(
                px + 1.0,
                py + 1.0,
                (tile - 2.0).max(2.0),
                (tile - 2.0).max(2.0),
                Color::new(0.98, 0.78, 0.22, 0.20),
            );
            if let Some(path) = monster_palette_image(&placement.race) {
                draw_furniture_oriented(
                    assets,
                    path,
                    px + tile * 0.08,
                    py + tile * 0.08,
                    (tile * 0.84).max(2.0),
                    (tile * 0.84).max(2.0),
                    0,
                    WHITE,
                );
            } else {
                let name = spawn_race_label(&placement.race);
                crate::gfx::menu::text_centered(
                    &name.chars().next().unwrap_or('M').to_string(),
                    px + tile / 2.0,
                    py + tile * 0.68,
                    (tile * 0.55).max(8.0),
                    WHITE,
                );
            }
            draw_rectangle_lines(
                px + 1.5,
                py + 1.5,
                (tile - 3.0).max(2.0),
                (tile - 3.0).max(2.0),
                2.0,
                crate::gfx::theme::active().gold,
            );
            let badge = (tile * 0.42).clamp(9.0, 17.0);
            draw_rectangle(
                px + 2.0,
                py + 2.0,
                badge,
                badge,
                Color::new(0.08, 0.06, 0.10, 0.92),
            );
            draw_rectangle_lines(
                px + 2.0,
                py + 2.0,
                badge,
                badge,
                1.0,
                crate::gfx::theme::active().gold,
            );
            crate::gfx::menu::text_centered(
                &format!("{}", i + 1),
                px + 2.0 + badge / 2.0,
                py + 2.0 + badge * 0.72,
                (badge * 0.62).max(7.5),
                crate::gfx::theme::active().gold,
            );
        }
    }

    // Hover y previsualización de la pieza activa.
    let (mx, my) = mouse_position();
    let mp = vec2(mx, my);
    if !point_in_rect(panel_rect(ed), mp)
        && let Some((cx, cy)) = pixel_to_cell_editor(ed, mx, my, panel_width(ed))
    {
        let mut previewed = false;
        if ed.step == EditorStep::Effects
            && let Some(spawn) = &ed.spawn_edit
        {
            let px = ox + cx as f32 * tile;
            let py = oy + cy as f32 * tile;
            let group_idx = spawn
                .next_group_with_room(spawn.active_group.min(spawn.groups.len().saturating_sub(1)));
            let next_race = group_idx
                .and_then(|i| spawn.groups.get(i))
                .map(|g| g.race.as_str())
                .unwrap_or("");
            let can_place = group_idx.is_some()
                && !next_race.is_empty()
                && spawn_cell_valid(ed, cx, cy)
                && !spawn.placements.iter().any(|p| p.x == cx && p.y == cy);
            let color = if can_place {
                crate::gfx::theme::active().gold
            } else {
                Color::new(1.0, 0.32, 0.28, 0.95)
            };
            draw_rectangle(
                px + 2.0,
                py + 2.0,
                (tile - 4.0).max(2.0),
                (tile - 4.0).max(2.0),
                if can_place {
                    Color::new(0.98, 0.78, 0.22, 0.14)
                } else {
                    Color::new(1.0, 0.25, 0.20, 0.14)
                },
            );
            if let Some(path) = monster_palette_image(next_race) {
                draw_furniture_oriented(
                    assets,
                    path,
                    px + tile * 0.08,
                    py + tile * 0.08,
                    (tile * 0.84).max(2.0),
                    (tile * 0.84).max(2.0),
                    0,
                    Color::new(1.0, 1.0, 1.0, if can_place { 0.62 } else { 0.28 }),
                );
            }
            draw_rectangle_lines(
                px + 1.5,
                py + 1.5,
                (tile - 3.0).max(2.0),
                (tile - 3.0).max(2.0),
                2.0,
                color,
            );
            previewed = true;
        } else if ed.step == EditorStep::Paint && ed.selection_mode {
            let px = ox + cx as f32 * tile;
            let py = oy + cy as f32 * tile;
            draw_rectangle(
                px + 2.0,
                py + 2.0,
                tile - 4.0,
                tile - 4.0,
                Color::new(0.95, 0.80, 0.35, 0.12),
            );
            draw_rectangle_lines(px + 1.5, py + 1.5, tile - 3.0, tile - 3.0, 2.0, YELLOW);
            previewed = true;
        } else if ed.step == EditorStep::Paint && ed.room_tile_choice.is_some() {
            if let Some(i) = ed.room_tile_choice
                && let Some((name, _)) = crate::map::room_tile::ROOM_TILE_IMAGES.get(i)
            {
                let valid = ed.room_tile_preview_at(cx, cy).is_some();
                let (bw, bh) = crate::map::room_tile::room_tile_size(name).unwrap_or((1, 1));
                let (w, h) = rotated_footprint(bw, bh, ed.rotation);
                let x = cx.clamp(0, (ed.width as i32 - w as i32).max(0));
                let y = cy.clamp(0, (ed.height as i32 - h as i32).max(0));
                draw_room_tile_rect(
                    ed,
                    assets,
                    name,
                    x,
                    y,
                    w,
                    h,
                    ed.rotation,
                    ox,
                    oy,
                    tile,
                    0.55,
                    false,
                );
                let color = if valid {
                    crate::gfx::theme::active().gold
                } else {
                    RED
                };
                draw_rectangle_lines(
                    ox + x as f32 * tile,
                    oy + y as f32 * tile,
                    w as f32 * tile,
                    h as f32 * tile,
                    2.0,
                    color,
                );
                previewed = true;
            }
        } else if ed.step == EditorStep::Paint
            && !ed.entity_tool_active
            && let Some((fw, fh)) = ed.brush.multi_footprint(ed.rotation)
        {
            let bx = cx.clamp(0, (ed.width as i32 - fw as i32).max(0));
            let by = cy.clamp(0, (ed.height as i32 - fh as i32).max(0));
            let px = ox + bx as f32 * tile;
            let py = oy + by as f32 * tile;
            let ghost = Color::new(1.0, 1.0, 1.0, 0.55);
            let path = if ed.brush == Brush::Stairs {
                crate::gfx::assets::tile_icon(crate::gfx::assets::TileIcon::Stairs)
            } else {
                ed.brush.icon()
            };
            if !draw_furniture_oriented(
                assets,
                path,
                px,
                py,
                fw as f32 * tile,
                fh as f32 * tile,
                crate::gfx::map::block_art_quarter_turns(fw, fh, ed.rotation),
                ghost,
            ) {
                draw_rectangle(
                    px,
                    py,
                    fw as f32 * tile,
                    fh as f32 * tile,
                    Color::new(1.0, 1.0, 1.0, 0.18),
                );
            }
            draw_rectangle_lines(px, py, fw as f32 * tile, fh as f32 * tile, 2.0, YELLOW);
            previewed = true;
        } else if ed.step == EditorStep::Paint
            && !ed.entity_tool_active
            && let Some(base) = ed.brush.edge_dir()
        {
            let side = (base + (ed.rotation / 90) as u8) % 4;
            let mut cells = vec![(cx, cy)];
            if ed.brush == Brush::DoubleDoor {
                let positive = if side.is_multiple_of(2) {
                    (cx, cy + 1)
                } else {
                    (cx + 1, cy)
                };
                let negative = if side.is_multiple_of(2) {
                    (cx, cy - 1)
                } else {
                    (cx - 1, cy)
                };
                let second = if ed
                    .edge_for_cell_side(positive.0, positive.1, side)
                    .is_some()
                {
                    Some(positive)
                } else if ed
                    .edge_for_cell_side(negative.0, negative.1, side)
                    .is_some()
                {
                    Some(negative)
                } else {
                    None
                };
                if let Some(second) = second {
                    cells.push(second);
                }
            }
            let valid = cells
                .iter()
                .all(|&(cx, cy)| ed.edge_for_cell_side(cx, cy, side).is_some());
            let color = if valid {
                crate::gfx::theme::active().gold
            } else {
                RED
            };
            let thick = (tile * 0.18).max(3.0);
            for &(cx, cy) in &cells {
                let px = ox + cx as f32 * tile;
                let py = oy + cy as f32 * tile;
                match side {
                    0 => draw_rectangle(px + tile - thick / 2.0, py, thick, tile, color),
                    1 => draw_rectangle(px, py + tile - thick / 2.0, tile, thick, color),
                    2 => draw_rectangle(px - thick / 2.0, py, thick, tile, color),
                    3 => draw_rectangle(px, py - thick / 2.0, tile, thick, color),
                    _ => {}
                }
                if ed.brush == Brush::DoubleDoor {
                    // La puerta doble se previsualiza como una sola pieza
                    // anclada al borde canónico (igual que al dibujarla).
                    let mut edges: Vec<(i32, i32, u8)> = cells
                        .iter()
                        .filter_map(|&(cx, cy)| ed.edge_for_cell_side(cx, cy, side))
                        .collect();
                    edges.sort_by_key(|&(ex, ey, dir)| if dir == 0 { (ey, ex) } else { (ex, ey) });
                    if let Some(&(ex, ey, dir)) = edges.first() {
                        let ax = ox + ex as f32 * tile;
                        let ay = oy + ey as f32 * tile;
                        let _ = crate::gfx::assets::draw_edge_door(
                            assets,
                            "images/Doors/Door_Double.png",
                            ax,
                            ay,
                            tile,
                            dir,
                            true,
                            Color::new(1.0, 1.0, 1.0, 0.50),
                        );
                    }
                } else if ed.brush.edge_secret() {
                    let _ = draw_furniture_oriented(
                        assets,
                        ed.brush.icon(),
                        px,
                        py,
                        tile,
                        tile,
                        0,
                        Color::new(1.0, 1.0, 1.0, 0.50),
                    );
                } else if let Some((ex, ey, dir)) = ed.edge_for_cell_side(cx, cy, side) {
                    // La puerta normal/estilizada usa la misma orientación y
                    // anclaje de borde que el mapa: vertical en E/O y
                    // horizontal en S/N, igual que la señal amarilla.
                    let ax = ox + ex as f32 * tile;
                    let ay = oy + ey as f32 * tile;
                    let _ = crate::gfx::assets::draw_edge_door(
                        assets,
                        ed.brush.icon(),
                        ax,
                        ay,
                        tile,
                        dir,
                        false,
                        Color::new(1.0, 1.0, 1.0, 0.50),
                    );
                }
            }
            previewed = true;
        } else if ed.step == EditorStep::Paint && !ed.entity_tool_active {
            let px = ox + cx as f32 * tile;
            let py = oy + cy as f32 * tile;
            let ghost = Color::new(1.0, 1.0, 1.0, 0.55);
            let drawn = draw_furniture_oriented(
                assets,
                ed.brush.icon(),
                px,
                py,
                tile,
                tile,
                (ed.rotation / 90) as u8,
                ghost,
            );
            if !drawn {
                draw_rectangle(
                    px + tile * 0.12,
                    py + tile * 0.12,
                    tile * 0.76,
                    tile * 0.76,
                    Color::new(1.0, 0.9, 0.2, 0.28),
                );
            }
            draw_rectangle_lines(px, py, tile, tile, 2.0, YELLOW);
            previewed = true;
        } else if ed.step == EditorStep::Paint && ed.entity_tool_active {
            let name_opt = match ed.tool {
                EntTool::Furniture(i) => FURNITURE_KINDS.get(i).map(|(n, _)| *n),
                EntTool::Overlay(i) => OVERLAY_KINDS.get(i).map(|(n, _, _)| *n),
                _ => None,
            };
            if let Some(name) = name_opt {
                let (bw, bh) = editor_furniture_base_size(name);
                let (w, h) = rotated_footprint(bw, bh, ed.rotation);
                let fits = cx >= 0
                    && cy >= 0
                    && cx + w as i32 <= ed.width as i32
                    && cy + h as i32 <= ed.height as i32;
                let px = ox + cx as f32 * tile;
                let py = oy + cy as f32 * tile;
                draw_rectangle(
                    px,
                    py,
                    w as f32 * tile,
                    h as f32 * tile,
                    Color::new(1.0, 1.0, 1.0, 0.10),
                );
                let drawn = crate::gfx::assets::furniture_icon(name).is_some_and(|path| {
                    draw_furniture_oriented(
                        assets,
                        path,
                        px,
                        py,
                        w as f32 * tile,
                        h as f32 * tile,
                        (ed.rotation / 90) as u8,
                        Color::new(1.0, 1.0, 1.0, 0.72),
                    )
                });
                if !drawn {
                    draw_rectangle(
                        px + tile * 0.15,
                        py + tile * 0.15,
                        (w as f32 * tile - tile * 0.3).max(2.0),
                        (h as f32 * tile - tile * 0.3).max(2.0),
                        Color::new(1.0, 0.9, 0.2, 0.55),
                    );
                }
                draw_rectangle_lines(
                    px,
                    py,
                    w as f32 * tile,
                    h as f32 * tile,
                    2.0,
                    if fits {
                        crate::gfx::theme::active().gold
                    } else {
                        RED
                    },
                );
                previewed = true;
            } else {
                let px = ox + cx as f32 * tile;
                let py = oy + cy as f32 * tile;
                let ghost = Color::new(1.0, 1.0, 1.0, 0.55);
                match ed.tool {
                    EntTool::Hero(i) => {
                        let path = HERO_ARCHETYPES
                            .get(i)
                            .and_then(|arch| hero_palette_image(arch.class));
                        let drawn = path.is_some_and(|path| {
                            draw_furniture_oriented(
                                assets,
                                path,
                                px + tile * 0.04,
                                py + tile * 0.04,
                                tile * 0.92,
                                tile * 0.92,
                                0,
                                ghost,
                            )
                        });
                        if !drawn {
                            draw_circle(
                                px + tile / 2.0,
                                py + tile / 2.0,
                                tile * 0.35,
                                Color::new(0.3, 0.55, 1.0, 0.55),
                            );
                        }
                    }
                    EntTool::Monster(i) => {
                        let path = MONSTER_RACES
                            .get(i)
                            .and_then(|(_, race)| monster_palette_image(race));
                        let drawn = path.is_some_and(|path| {
                            draw_furniture_oriented(
                                assets,
                                path,
                                px + tile * 0.04,
                                py + tile * 0.04,
                                tile * 0.92,
                                tile * 0.92,
                                0,
                                ghost,
                            )
                        });
                        if !drawn {
                            draw_circle(
                                px + tile / 2.0,
                                py + tile / 2.0,
                                tile * 0.35,
                                Color::new(1.0, 0.3, 0.3, 0.55),
                            );
                        }
                    }
                    EntTool::Eraser => {
                        if let Some(path) = crate::gfx::assets::token_icon('X') {
                            let _ = draw_furniture_oriented(
                                assets,
                                path,
                                px,
                                py,
                                tile,
                                tile,
                                0,
                                Color::new(1.0, 0.4, 0.4, 0.70),
                            );
                        }
                    }
                    EntTool::Furniture(_) | EntTool::Overlay(_) => {}
                }
                draw_rectangle_lines(px, py, tile, tile, 2.0, YELLOW);
                previewed = true;
            }
        }
        if !previewed {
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
    draw_board_hud(ed, assets, ox, oy, tile);
}

fn room_first_cell(rooms: &[Vec<u32>], room: u32) -> Option<(i32, i32)> {
    for (y, row) in rooms.iter().enumerate() {
        for (x, value) in row.iter().enumerate() {
            if *value == room {
                return Some((x as i32, y as i32));
            }
        }
    }
    None
}

fn draw_layer_chips(ed: &EditorState) {
    use macroquad::prelude::*;
    let mp = vec2(mouse_position().0, mouse_position().1);
    for (index, rect) in layer_chip_rects(ed) {
        let active = layer_enabled(ed, index);
        let hover = point_in_rect(rect, mp);
        draw_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if active {
                Color::new(0.28, 0.23, 0.14, 0.92)
            } else if hover {
                Color::new(0.22, 0.20, 0.28, 0.92)
            } else {
                Color::new(0.08, 0.07, 0.11, 0.86)
            },
        );
        draw_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            1.0,
            if active {
                crate::gfx::theme::active().gold
            } else {
                crate::gfx::theme::active().bronze
            },
        );
        let label = crate::gfx::menu::ellipsis(LAYER_CHIP_LABELS[index], rect.w - 4.0, 10);
        crate::gfx::menu::text_centered(
            &label,
            rect.x + rect.w / 2.0,
            rect.y + 16.0,
            9.5,
            if active {
                crate::gfx::theme::active().gold
            } else {
                crate::gfx::theme::active().text_muted
            },
        );
    }
}

fn draw_minimap(ed: &EditorState, ox: f32, oy: f32, tile: f32) {
    use macroquad::prelude::*;
    let pal = crate::gfx::theme::active();
    let rect = minimap_rect(ed);
    if rect.w <= 0.0 || rect.h <= 0.0 {
        return;
    }
    draw_rectangle(
        rect.x - 2.0,
        rect.y - 2.0,
        rect.w + 4.0,
        rect.h + 4.0,
        Color::new(pal.void.r, pal.void.g, pal.void.b, 0.9),
    );
    draw_rectangle_lines(
        rect.x - 2.0,
        rect.y - 2.0,
        rect.w + 4.0,
        rect.h + 4.0,
        1.0,
        pal.gold,
    );
    let sx = rect.w / ed.width.max(1) as f32;
    let sy = rect.h / ed.height.max(1) as f32;
    for y in 0..ed.height {
        for x in 0..ed.width {
            let kind = ed.tile_at(x as i32, y as i32);
            let color = match kind {
                Tile::Wall => pal.wall,
                Tile::Blocked => mix_color(pal.wall, pal.bronze, 0.35),
                Tile::Floor => pal.floor_a,
                Tile::Stairs => pal.movement,
                Tile::Trap { .. } => pal.danger,
                Tile::Pit { .. } => mix_color(pal.arcane, pal.void, 0.55),
                Tile::Door { .. } => pal.gold,
                Tile::SecretDoor { .. } => pal.arcane,
            };
            draw_rectangle(
                rect.x + x as f32 * sx,
                rect.y + y as f32 * sy,
                sx.max(0.6),
                sy.max(0.6),
                color,
            );
        }
    }
    for f in &ed.furniture {
        if f.blocks_movement && !ed.layers.furniture {
            continue;
        }
        if !f.blocks_movement && !ed.layers.overlays {
            continue;
        }
        let (bw, bh) = ed.base_footprint(f);
        let (w, h) = rotated_footprint(bw, bh, ed.furniture_rotation_at(f.x, f.y));
        draw_rectangle(
            rect.x + f.x as f32 * sx,
            rect.y + f.y as f32 * sy,
            (w as f32 * sx).max(1.0),
            (h as f32 * sy).max(1.0),
            Color::new(0.85, 0.70, 0.25, 0.85),
        );
    }
    for hero in &ed.heroes {
        draw_circle(
            rect.x + (hero.x as f32 + 0.5) * sx,
            rect.y + (hero.y as f32 + 0.5) * sy,
            (sx.min(sy) * 0.45).clamp(1.0, 3.0),
            Color::new(0.25, 0.55, 1.0, 1.0),
        );
    }
    for monster in &ed.monsters {
        draw_circle(
            rect.x + (monster.x as f32 + 0.5) * sx,
            rect.y + (monster.y as f32 + 0.5) * sy,
            (sx.min(sy) * 0.45).clamp(1.0, 3.0),
            Color::new(1.0, 0.25, 0.25, 1.0),
        );
    }
    if let Some((ex, ey)) = ed.exit {
        draw_rectangle_lines(
            rect.x + ex as f32 * sx - 1.0,
            rect.y + ey as f32 * sy - 1.0,
            (sx + 2.0).max(3.0),
            (sy + 2.0).max(3.0),
            1.5,
            Color::new(0.25, 1.0, 0.35, 1.0),
        );
    }
    // Rectángulo de la zona visible del tablero.
    let canvas = canvas_rect(panel_width(ed));
    let board_right = canvas.x + canvas.w;
    let board_top = canvas.y;
    let board_bottom = canvas.y + canvas.h;
    let vx0 = ((canvas.x - ox) / tile).clamp(0.0, ed.width as f32);
    let vy0 = ((board_top - oy) / tile).clamp(0.0, ed.height as f32);
    let vx1 = ((board_right - ox) / tile).clamp(0.0, ed.width as f32);
    let vy1 = ((board_bottom - oy) / tile).clamp(0.0, ed.height as f32);
    draw_rectangle_lines(
        rect.x + vx0 * sx,
        rect.y + vy0 * sy,
        ((vx1 - vx0) * sx).max(2.0),
        ((vy1 - vy0) * sy).max(2.0),
        1.0,
        Color::new(1.0, 1.0, 1.0, 0.85),
    );
    crate::gfx::menu::text_centered(
        &format!("{:.0}%", ed.zoom * 100.0),
        rect.x + rect.w / 2.0,
        rect.y + rect.h + 13.0,
        10.5,
        crate::gfx::theme::active().text_muted,
    );
}

fn draw_board_hud(ed: &EditorState, _assets: &Assets, ox: f32, oy: f32, tile: f32) {
    use macroquad::prelude::*;
    let rooms = ed.effective_room_ids();

    // Huellas de muebles, losetas y entidades.
    if ed.layers.footprints {
        for f in &ed.furniture {
            let (bw, bh) = ed.base_footprint(f);
            let (w, h) = rotated_footprint(bw, bh, ed.furniture_rotation_at(f.x, f.y));
            let color = if f.blocks_movement {
                Color::new(1.0, 0.82, 0.30, 0.9)
            } else {
                Color::new(0.30, 0.85, 0.95, 0.9)
            };
            draw_rectangle_lines(
                ox + f.x as f32 * tile + 1.0,
                oy + f.y as f32 * tile + 1.0,
                w as f32 * tile - 2.0,
                h as f32 * tile - 2.0,
                1.5,
                color,
            );
        }
        for rt in &ed.room_tiles {
            let (x, y, w, h) = if rt.w > 0 && rt.h > 0 {
                (rt.x, rt.y, rt.w, rt.h)
            } else {
                room_bbox_from_rooms(&rooms, rt.room).unwrap_or((rt.x, rt.y, rt.w, rt.h))
            };
            if w > 0 && h > 0 {
                draw_rectangle_lines(
                    ox + x as f32 * tile + 1.0,
                    oy + y as f32 * tile + 1.0,
                    w as f32 * tile - 2.0,
                    h as f32 * tile - 2.0,
                    1.5,
                    Color::new(0.35, 0.95, 1.0, 0.85),
                );
            }
        }
    }

    // Marcadores de efectos por sala.
    if ed.layers.effects {
        let mut per_room: HashMap<u32, usize> = HashMap::new();
        for effect in &ed.effects {
            let Some(room) = effect.room else {
                continue;
            };
            let Some((cx, cy)) = room_first_cell(&rooms, room) else {
                continue;
            };
            let n = per_room.entry(room).or_insert(0);
            let dx = (*n % 3) as f32 * 0.18;
            let dy = (*n / 3) as f32 * 0.18;
            *n += 1;
            let px = ox + (cx as f32 + 0.58 + dx) * tile;
            let py = oy + (cy as f32 + 0.10 + dy) * tile;
            let s = (tile * 0.34).clamp(8.0, 15.0);
            draw_rectangle(px, py, s, s, Color::new(0.55, 0.25, 0.70, 0.95));
            draw_rectangle_lines(px, py, s, s, 1.0, WHITE);
            crate::gfx::menu::text_centered(
                "E",
                px + s / 2.0,
                py + s * 0.78,
                (s * 0.72).max(7.0),
                WHITE,
            );
        }
    }

    // Etiquetas, notas de sala, diagnóstico, llaves y cerraduras.
    let parsed = if ed.layers.labels || ed.layers.diagnostics {
        ed.render_map().ok().and_then(|text| {
            crate::map::Map::parse_with_base(&text, "maps/editor_preview.txt").ok()
        })
    } else {
        None
    };
    if ed.layers.labels
        && let Some(map) = &parsed
    {
        for note in &map.room_notes {
            if let Some((cx, cy)) = room_first_cell(&rooms, note.0) {
                let px = ox + cx as f32 * tile;
                let py = oy + cy as f32 * tile;
                let s = (tile * 0.34).clamp(8.0, 15.0);
                draw_rectangle(
                    px + tile - s - 1.0,
                    py + 1.0,
                    s,
                    s,
                    Color::new(0.20, 0.30, 0.55, 0.95),
                );
                draw_rectangle_lines(px + tile - s - 1.0, py + 1.0, s, s, 1.0, WHITE);
                crate::gfx::menu::text_centered(
                    "N",
                    px + tile - s / 2.0 - 1.0,
                    py + s * 0.78,
                    (s * 0.72).max(7.0),
                    WHITE,
                );
            }
        }
        for label in &map.labels {
            let px = ox + label.x as f32 * tile;
            let py = oy + label.y as f32 * tile;
            let shown = crate::gfx::menu::ellipsis(&label.text, (tile * 1.6).max(30.0), 10);
            draw_rectangle(
                px + 1.0,
                py + tile - 13.0,
                (tile - 2.0).max(20.0),
                12.0,
                Color::new(0.04, 0.04, 0.07, 0.72),
            );
            crate::gfx::menu::text(
                &shown,
                px + 3.0,
                py + tile - 3.0,
                10.0,
                Color::new(0.95, 0.90, 0.72, 1.0),
            );
        }
    }
    if ed.layers.diagnostics {
        if let Some(map) = &parsed {
            let reachable = crate::map::reachable_from_start(map);
            for y in 0..map.height as i32 {
                for x in 0..map.width as i32 {
                    if map.is_walkable_or_door(x, y) && !reachable.contains(&(x, y)) {
                        draw_rectangle(
                            ox + x as f32 * tile,
                            oy + y as f32 * tile,
                            tile,
                            tile,
                            Color::new(0.95, 0.18, 0.18, 0.22),
                        );
                    }
                }
            }
            for (x, y, dir) in crate::map::suggest_connections(map).into_iter().take(12) {
                let px = ox + x as f32 * tile;
                let py = oy + y as f32 * tile;
                let thick = (tile * 0.18).max(3.0);
                let color = Color::new(0.20, 0.95, 0.95, 0.95);
                if dir == 0 {
                    draw_rectangle(px + tile - thick / 2.0, py, thick, tile, color);
                } else {
                    draw_rectangle(px, py + tile - thick / 2.0, tile, thick, color);
                }
            }
            for (x, y) in crate::map::suggest_wall_breaks(map).into_iter().take(12) {
                draw_rectangle_lines(
                    ox + x as f32 * tile + 2.0,
                    oy + y as f32 * tile + 2.0,
                    tile - 4.0,
                    tile - 4.0,
                    2.0,
                    Color::new(1.0, 0.55, 0.15, 0.95),
                );
            }
        }
        for lock in &ed.locks {
            let px = ox + lock.x as f32 * tile;
            let py = oy + lock.y as f32 * tile;
            let (cx, cy) = if lock.dir == 0 {
                (px + tile, py + tile / 2.0)
            } else {
                (px + tile / 2.0, py + tile)
            };
            let s = (tile * 0.36).clamp(9.0, 16.0);
            let lower = lock.item.to_lowercase();
            let glyph = if lower.starts_with("fortaleza") || lower.starts_with("fortificado") {
                "F"
            } else if lower.contains("oriental") || lower.contains("magia_mental") {
                "O"
            } else {
                "L"
            };
            draw_rectangle(
                cx - s / 2.0,
                cy - s / 2.0,
                s,
                s,
                Color::new(0.95, 0.72, 0.15, 0.95),
            );
            draw_rectangle_lines(
                cx - s / 2.0,
                cy - s / 2.0,
                s,
                s,
                1.0,
                Color::new(0.2, 0.12, 0.05, 1.0),
            );
            crate::gfx::menu::text_centered(
                glyph,
                cx,
                cy + s * 0.30,
                (s * 0.78).max(8.0),
                Color::new(0.12, 0.08, 0.02, 1.0),
            );
        }
        // Llaves/objetos de misión en tesoros.
        for treasure in &ed.treasures {
            if !treasure.label.to_lowercase().contains("llave") {
                continue;
            }
            let Some((cx, cy)) = room_first_cell(&rooms, treasure.room) else {
                continue;
            };
            let px = ox + (cx as f32 + 0.62) * tile;
            let py = oy + (cy as f32 + 0.42) * tile;
            let s = (tile * 0.34).clamp(8.0, 15.0);
            draw_circle(
                px + s / 2.0,
                py + s / 2.0,
                s * 0.55,
                Color::new(0.95, 0.80, 0.25, 0.95),
            );
            draw_rectangle_lines(px, py, s, s, 1.0, Color::new(0.2, 0.12, 0.05, 1.0));
            crate::gfx::menu::text_centered(
                "K",
                px + s / 2.0,
                py + s * 0.78,
                (s * 0.72).max(7.0),
                Color::new(0.12, 0.08, 0.02, 1.0),
            );
        }
    }

    draw_minimap(ed, ox, oy, tile);
    draw_layer_chips(ed);

    if let Some(rect) = room_inspector_rect(ed) {
        draw_room_inspector(ed, rect, parsed.as_ref(), &rooms);
    }
}

fn draw_room_inspector(
    ed: &EditorState,
    rect: Rect,
    map: Option<&crate::map::Map>,
    rooms: &[Vec<u32>],
) {
    use macroquad::prelude::*;
    let Some(room) = ed.selected_room else {
        return;
    };
    let cells: Vec<(i32, i32)> = rooms
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .filter(move |(_, r)| **r == room)
                .map(move |(x, _)| (x as i32, y as i32))
        })
        .collect();
    if cells.is_empty() {
        return;
    }
    let heroes = ed
        .heroes
        .iter()
        .filter(|h| ed.room_id_at(h.x, h.y) == room)
        .count();
    let enemies = ed
        .monsters
        .iter()
        .filter(|m| ed.room_id_at(m.x, m.y) == room)
        .count();
    let furniture = ed
        .furniture
        .iter()
        .filter(|f| ed.room_id_at(f.x, f.y) == room)
        .count();
    let treasures = ed.treasures.iter().filter(|t| t.room == room).count();
    let effects = ed.effects.iter().filter(|e| e.room == Some(room)).count();
    let traps = cells
        .iter()
        .filter(|(x, y)| {
            matches!(
                ed.tile_at(*x, *y),
                Tile::Trap { .. } | Tile::Pit { .. } | Tile::Blocked
            )
        })
        .count();
    let stairs = cells
        .iter()
        .any(|(x, y)| matches!(ed.tile_at(*x, *y), Tile::Stairs));
    let has_exit = ed
        .exit
        .is_some_and(|(ex, ey)| ed.room_id_at(ex, ey) == room);
    let has_entry = ed
        .entries
        .iter()
        .any(|&(ex, ey)| ed.room_id_at(ex, ey) == room);
    let room_doors: Vec<_> = ed
        .doors
        .iter()
        .filter(|d| {
            ed.room_id_at(d.x, d.y) == room
                || ed.room_id_at(
                    if d.dir == 0 { d.x + 1 } else { d.x },
                    if d.dir == 0 { d.y } else { d.y + 1 },
                ) == room
        })
        .collect();
    let locks = room_doors
        .iter()
        .filter(|d| {
            ed.locks
                .iter()
                .any(|l| l.x == d.x && l.y == d.y && l.dir == d.dir)
        })
        .count();
    let tile_name = ed
        .room_tiles
        .iter()
        .find(|rt| rt.room == room)
        .map(|rt| rt.image.as_str())
        .unwrap_or("—");
    let mut tags: Vec<&str> = Vec::new();
    if has_exit {
        tags.push("Salida");
    }
    if has_entry || stairs || heroes > 0 {
        tags.push("Inicio");
    }
    if treasures > 0 {
        tags.push("Tesoro");
    }
    if enemies > 0 {
        tags.push("Combate");
    }
    if traps > 0 {
        tags.push("Trampas");
    }
    if effects > 0 {
        tags.push("Evento");
    }
    if tags.is_empty() {
        if furniture > 0 {
            tags.push("Mobiliario");
        } else {
            tags.push("Vacía");
        }
    }
    draw_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        Color::new(0.06, 0.05, 0.09, 0.92),
    );
    draw_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        1.5,
        crate::gfx::theme::active().gold,
    );
    crate::gfx::menu::text(
        &format!("INSPECTOR · SALA {room} ({})", room_char(room, '?')),
        rect.x + 10.0,
        rect.y + 20.0,
        13.5,
        crate::gfx::theme::active().gold,
    );
    draw_line(
        rect.x + 8.0,
        rect.y + 28.0,
        rect.x + rect.w - 8.0,
        rect.y + 28.0,
        1.0,
        crate::gfx::theme::active().bronze,
    );
    let mut y = rect.y + 46.0;
    let lines = [
        format!("Rol: {}", tags.join(" / ")),
        format!("Casillas: {} · Loseta: {tile_name}", cells.len()),
        format!("Héroes {heroes} · Enemigos {enemies} · Muebles {furniture} · Trampas {traps}"),
        format!(
            "Tesoros {treasures} · Efectos {effects} · Puertas {} · Cerraduras {locks}",
            room_doors.len()
        ),
    ];
    for line in lines {
        for wrapped in crate::gfx::menu::wrap_all(&line, rect.w - 20.0, 12) {
            if y > rect.y + rect.h - 20.0 {
                break;
            }
            crate::gfx::menu::text(&wrapped, rect.x + 10.0, y, 12.0, WHITE);
            y += 16.0;
        }
    }
    if let Some(map) = map
        && let Some((_, note)) = map.room_notes.iter().find(|(r, _)| *r == room)
    {
        for wrapped in
            crate::gfx::menu::ellipsis(&format!("Nota: {note}"), rect.w - 20.0, 11).lines()
        {
            if y + 15.0 > rect.y + rect.h - 4.0 {
                break;
            }
            crate::gfx::menu::text(
                wrapped,
                rect.x + 10.0,
                y,
                11.0,
                crate::gfx::theme::active().text_muted,
            );
            y += 15.0;
        }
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

fn step_stage(step: EditorStep) -> usize {
    match step {
        EditorStep::Size | EditorStep::Campaign => 0,
        EditorStep::Paint => 1,
        EditorStep::Effects | EditorStep::Treasures | EditorStep::Mission | EditorStep::Logic => 2,
        EditorStep::Save => 3,
    }
}

fn draw_panel(ed: &mut EditorState, assets: &Assets) {
    use macroquad::prelude::*;
    let pal = crate::gfx::theme::active();
    let layout = panel_layout(ed, ed.step);
    let mp = vec2(mouse_position().0, mouse_position().1);
    draw_rectangle(
        layout.panel.x + 4.0,
        layout.panel.y + 5.0,
        layout.panel.w,
        layout.panel.h,
        Color::new(0.0, 0.0, 0.0, 0.35),
    );
    draw_rectangle(
        layout.panel.x,
        layout.panel.y,
        layout.panel.w,
        layout.panel.h,
        pal.panel,
    );
    draw_rectangle_lines(
        layout.panel.x,
        layout.panel.y,
        layout.panel.w,
        layout.panel.h,
        1.5,
        pal.bronze,
    );
    draw_rectangle(
        layout.panel.x,
        layout.panel.y,
        layout.panel.w,
        3.0,
        Color::new(pal.gold.r, pal.gold.g, pal.gold.b, 0.78),
    );
    // Cabecera: título, acciones fijas (Guardar / Probar) y pestañas agrupadas.
    let actions = panel_header_action_rects(layout.header);
    let title_w = (actions[0].x - layout.header.x - 8.0).max(40.0);
    let title = if ed.kind == EditorKind::Campaign {
        "CAMPAÑA"
    } else {
        "MISIÓN"
    };
    crate::gfx::menu::text(
        &crate::gfx::menu::ellipsis(title, title_w, 15),
        layout.header.x,
        layout.header.y + 20.0,
        15.0,
        pal.gold,
    );
    for (i, (rect, label, primary)) in
        [(actions[0], "Guardar", false), (actions[1], "Probar", true)]
            .into_iter()
            .enumerate()
    {
        let hovered = point_in_rect(rect, mp);
        let fill = if primary {
            if hovered { pal.gold_hi } else { pal.gold }
        } else {
            pal.panel_hi
        };
        draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);
        draw_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if primary { 1.5 } else { 1.0 },
            if primary { pal.gold_hi } else { pal.bronze },
        );
        let label = crate::gfx::menu::ellipsis(label, rect.w - 6.0, 11);
        crate::gfx::menu::text_centered(
            &label,
            rect.x + rect.w / 2.0,
            rect.y + rect.h / 2.0 + 4.5,
            11.0,
            if primary { pal.ink } else { pal.text },
        );
        let _ = i;
    }
    let stage_accents = [pal.arcane, pal.movement, pal.amber, pal.gold];
    for (tab_index, (step, rect)) in step_tab_rects(layout.header, ed.kind)
        .into_iter()
        .enumerate()
    {
        let selected = ed.step == step;
        let hovered = point_in_rect(rect, mp);
        let accent = stage_accents[step_stage(step)];
        let fill = if selected {
            pal.panel_hi
        } else if hovered {
            Color::new(
                (pal.panel.r + 0.06).min(1.0),
                (pal.panel.g + 0.055).min(1.0),
                (pal.panel.b + 0.07).min(1.0),
                1.0,
            )
        } else {
            pal.panel
        };
        draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);
        draw_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if selected { 1.5 } else { 1.0 },
            if selected {
                accent
            } else if hovered {
                pal.gold_hi
            } else {
                pal.bronze
            },
        );
        if selected {
            draw_rectangle(rect.x + 1.0, rect.y + 1.0, 3.0, rect.h - 2.0, accent);
        }
        let label = format!("{} {}", tab_index + 1, step_short_name(step));
        let label = crate::gfx::menu::ellipsis(&label, rect.w - 8.0, 11);
        crate::gfx::menu::text_centered(
            &label,
            rect.x + rect.w / 2.0,
            rect.y + rect.h / 2.0 + 4.5,
            11.0,
            if selected {
                pal.gold_hi
            } else if hovered {
                pal.text
            } else {
                pal.text_muted
            },
        );
    }
    match ed.step {
        EditorStep::Size => draw_size_body(ed, layout.body),
        EditorStep::Campaign => draw_campaign_body(ed, layout.body),
        EditorStep::Paint => {
            draw_palette_body(ed, assets, &layout);
        }
        EditorStep::Effects => draw_effects_body(ed, assets, layout.body),
        EditorStep::Treasures => draw_treasures_body(ed, assets, layout.body),
        EditorStep::Mission => draw_mission_body(ed, layout.body),
        EditorStep::Logic => draw_logic_body(ed, layout.body),
        EditorStep::Save => draw_save_body(ed, layout.body),
    }
    if let Some(info) = layout.info {
        draw_piece_info(ed, assets, info, current_palette_category(ed));
    }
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
            crate::gfx::theme::active().panel_hi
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
                crate::gfx::theme::active().gold
            } else {
                crate::gfx::theme::active().bronze
            },
        );
        let icon_size = (rect.h - 10.0).clamp(20.0, 28.0);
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
                crate::gfx::theme::active().bronze,
            );
        }
        let max_label_w = rect.w - 38.0 - if cat.shortcut().is_some() { 14.0 } else { 4.0 };
        let label = crate::gfx::menu::ellipsis(cat.label(), max_label_w, 12);
        crate::gfx::menu::text(
            &label,
            rect.x + 36.0,
            rect.y + rect.h * 0.64,
            12.0,
            if selected {
                crate::gfx::theme::active().gold
            } else {
                WHITE
            },
        );
        if let Some(shortcut) = cat.shortcut() {
            crate::gfx::menu::text(
                shortcut,
                rect.x + rect.w - 15.0,
                rect.y + rect.h * 0.64,
                10.5,
                crate::gfx::theme::active().text_muted,
            );
        }
    }

    let entries = palette_entries_for_state(ed, category);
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
                crate::gfx::theme::active().panel_hi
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
                    crate::gfx::theme::active().gold
                } else if hovered {
                    Color::new(0.55, 0.50, 0.45, 1.0)
                } else {
                    crate::gfx::theme::active().bronze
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
            let drawn = if matches!(entry.action, PaletteAction::RoomTilesRoot) {
                crate::gfx::menu::text_centered(
                    "←",
                    thumb.x + thumb.w / 2.0,
                    thumb.y + thumb.h * 0.68,
                    26.0,
                    crate::gfx::theme::active().gold,
                );
                true
            } else if let PaletteAction::Room(id) = entry.action {
                let color = room_swatch_color(id);
                let sw = (thumb.w - 24.0).max(8.0);
                let sh = (thumb.h - 14.0).max(8.0);
                draw_rectangle(
                    thumb.x + (thumb.w - sw) / 2.0,
                    thumb.y + (thumb.h - sh) / 2.0,
                    sw,
                    sh,
                    color,
                );
                draw_rectangle_lines(
                    thumb.x + (thumb.w - sw) / 2.0,
                    thumb.y + (thumb.h - sh) / 2.0,
                    sw,
                    sh,
                    1.5,
                    Color::new(0.05, 0.04, 0.08, 0.85),
                );
                true
            } else {
                entry.image.is_some_and(|path| {
                    crate::gfx::assets::draw_fit(
                        assets,
                        path,
                        thumb.x + 3.0,
                        thumb.y + 2.0,
                        thumb.w - 6.0,
                        thumb.h - 4.0,
                    )
                })
            };
            if matches!(entry.action, PaletteAction::RoomTileFolder(_)) {
                // Pestaña dorada para distinguir las tarjetas de carpeta.
                draw_rectangle(
                    thumb.x + 3.0,
                    thumb.y + 2.0,
                    24.0,
                    7.0,
                    crate::gfx::theme::active().gold,
                );
                draw_rectangle_lines(
                    thumb.x + 1.0,
                    thumb.y + 6.0,
                    thumb.w - 2.0,
                    thumb.h - 8.0,
                    1.5,
                    crate::gfx::theme::active().gold,
                );
            }
            if !drawn {
                let ch = entry.label.chars().next().unwrap_or('?').to_string();
                crate::gfx::menu::text_centered(
                    &ch,
                    thumb.x + thumb.w / 2.0,
                    thumb.y + thumb.h * 0.68,
                    20.0,
                    crate::gfx::theme::active().text_muted,
                );
            }
            let label = crate::gfx::menu::ellipsis(entry.label, rect.w - 8.0, 12);
            crate::gfx::menu::text_centered(
                &label,
                rect.x + rect.w / 2.0,
                rect.y + rect.h - 7.0,
                12.0,
                if selected {
                    crate::gfx::theme::active().gold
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
                    crate::gfx::theme::active().gold,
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
        crate::gfx::theme::active().bronze,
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
        crate::gfx::theme::active().gold,
    );
}

struct SelectedFurnitureInfo {
    index: usize,
    room: u32,
    treasure_count: usize,
    treasure_label: String,
    trap_label: String,
    has_trap: bool,
}

fn selected_furniture_info(ed: &EditorState) -> Option<SelectedFurnitureInfo> {
    if !matches!(ed.step, EditorStep::Paint) {
        return None;
    }
    let sel = ed.selected()?;
    if sel.kind != SelectionKind::Furniture {
        return None;
    }
    let furniture = ed.furniture.get(sel.index)?;
    let room = ed.room_id_at(furniture.x, furniture.y);
    let label = clean_treasure_label(&furniture.name);
    let treasure_count = ed
        .treasures
        .iter()
        .filter(|t| t.room == room && clean_treasure_label(&t.label).eq_ignore_ascii_case(&label))
        .count();
    let treasure_label = if room == 0 {
        "Tesoro: mueble fuera de sala".to_string()
    } else if treasure_count == 0 {
        "Añadir tesoro · clic".to_string()
    } else {
        format!("Añadir tesoro ({treasure_count} existente(s)) · clic")
    };
    let trap = current_furniture_trap(ed, (furniture.x, furniture.y));
    let has_trap = trap.is_some();
    let trap_label = match trap {
        Some(trap) => format!("Trampa: {trap} · clic/P"),
        None => "Añadir trampa · clic/P".to_string(),
    };
    Some(SelectedFurnitureInfo {
        index: sel.index,
        room,
        treasure_count,
        treasure_label,
        trap_label,
        has_trap,
    })
}

fn furniture_treasure_button_rect(info_rect: Rect) -> Rect {
    Rect::new(
        info_rect.x + 6.0,
        info_rect.y + info_rect.h - 62.0,
        info_rect.w - 12.0,
        26.0,
    )
}

fn furniture_trap_button_rect(info_rect: Rect) -> Rect {
    Rect::new(
        info_rect.x + 6.0,
        info_rect.y + info_rect.h - 32.0,
        info_rect.w - 12.0,
        26.0,
    )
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
        crate::gfx::theme::active().bronze,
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
    let room_paint_swatch =
        (ed.step == EditorStep::Paint && !ed.entity_tool_active && ed.brush == Brush::Floor)
            .then_some(ed.room_paint)
            .flatten();
    let drawn = if let Some(id) = room_paint_swatch {
        let sw = (img_rect.w - 12.0).max(8.0);
        let sh = (img_rect.h - 12.0).max(8.0);
        draw_rectangle(
            img_rect.x + 6.0,
            img_rect.y + 6.0,
            sw,
            sh,
            room_swatch_color(id),
        );
        draw_rectangle_lines(
            img_rect.x + 6.0,
            img_rect.y + 6.0,
            sw,
            sh,
            1.5,
            Color::new(0.05, 0.04, 0.08, 0.85),
        );
        true
    } else {
        info.image.is_some_and(|path| {
            crate::gfx::assets::draw_fit(
                assets,
                path,
                img_rect.x + 3.0,
                img_rect.y + 3.0,
                img_rect.w - 6.0,
                img_rect.h - 6.0,
            )
        })
    };
    if !drawn {
        let ch = info.label.chars().next().unwrap_or('?').to_string();
        crate::gfx::menu::text_centered(
            &ch,
            img_rect.x + img_rect.w / 2.0,
            img_rect.y + img_rect.h * 0.66,
            24.0,
            crate::gfx::theme::active().text_muted,
        );
    }
    let tx = info_rect.x + 8.0 + img_size + 10.0;
    let tw = (info_rect.x + info_rect.w - 8.0 - tx).max(80.0);
    let label = crate::gfx::menu::ellipsis(&info.label, tw, 15);
    crate::gfx::menu::text(
        &label,
        tx,
        info_rect.y + 22.0,
        15.0,
        crate::gfx::theme::active().gold,
    );
    if let Some(hint) = &info.hint {
        let hint = crate::gfx::menu::ellipsis(hint, tw, 10);
        crate::gfx::menu::text(
            &hint,
            tx,
            info_rect.y + 38.0,
            10.0,
            crate::gfx::theme::active().text_muted,
        );
    }
    let furniture_info = selected_furniture_info(ed);
    let desc_bottom = if furniture_info.is_some() {
        info_rect.y + info_rect.h - 68.0
    } else {
        info_rect.y + info_rect.h - 7.0
    };
    let mut y = info_rect.y + crate::gfx::menu::scaled(56.0);
    let line_step = crate::gfx::menu::scaled(15.0);
    let wrapped = crate::gfx::menu::wrap_all(&info.description, tw, 12);
    let max_lines = (((desc_bottom - y) / line_step).floor() as usize).saturating_add(1);
    let shown = wrapped.len().min(max_lines);
    for (i, line) in wrapped.iter().take(shown).enumerate() {
        let text = if i + 1 == shown && wrapped.len() > shown {
            crate::gfx::menu::ellipsis(&format!("{line}…"), tw, 12)
        } else {
            line.clone()
        };
        crate::gfx::menu::text(&text, tx, y, 12.0, WHITE);
        y += line_step;
    }
    if let Some(furniture) = furniture_info {
        let mp = vec2(mouse_position().0, mouse_position().1);
        let buttons = [
            (
                furniture_treasure_button_rect(info_rect),
                furniture.treasure_label,
                crate::gfx::assets::tile_icon(crate::gfx::assets::TileIcon::Loot),
                furniture.treasure_count > 0 && furniture.room > 0,
                furniture.room > 0,
            ),
            (
                furniture_trap_button_rect(info_rect),
                furniture.trap_label,
                crate::gfx::assets::tile_icon(crate::gfx::assets::TileIcon::Trap(TrapType::Spear)),
                furniture.has_trap,
                true,
            ),
        ];
        for (btn, label, icon, highlighted, enabled) in buttons {
            let hovered = point_in_rect(btn, mp);
            draw_rectangle(
                btn.x,
                btn.y,
                btn.w,
                btn.h,
                if hovered && enabled {
                    Color::new(0.27, 0.22, 0.15, 1.0)
                } else {
                    Color::new(0.14, 0.12, 0.16, 1.0)
                },
            );
            draw_rectangle_lines(
                btn.x,
                btn.y,
                btn.w,
                btn.h,
                if hovered && enabled { 2.0 } else { 1.0 },
                if highlighted {
                    crate::gfx::theme::active().gold
                } else {
                    crate::gfx::theme::active().text_muted
                },
            );
            let _ =
                crate::gfx::assets::draw_fit(assets, icon, btn.x + 5.0, btn.y + 4.0, 18.0, 18.0);
            let label = crate::gfx::menu::ellipsis(&label, btn.w - 34.0, 12);
            crate::gfx::menu::text(
                &label,
                btn.x + 28.0,
                btn.y + 17.0,
                12.0,
                if highlighted {
                    crate::gfx::theme::active().gold
                } else if enabled {
                    WHITE
                } else {
                    crate::gfx::theme::active().text_muted
                },
            );
        }
    }
}

fn editor_kind_rects(body: Rect) -> [(EditorKind, Rect); 2] {
    let gap = 8.0;
    let w = ((body.w - gap) / 2.0).max(40.0);
    let y = body.y + 30.0;
    [
        (EditorKind::Mission, Rect::new(body.x, y, w, 28.0)),
        (
            EditorKind::Campaign,
            Rect::new(body.x + w + gap, y, w, 28.0),
        ),
    ]
}

const SIZE_PRESETS: [(&str, usize, usize); 3] = [
    ("Pequeña 12×10", 12, 10),
    ("Mediana 16×12", 16, 12),
    ("Grande 24×18", 24, 18),
];

fn size_preset_rects(body: Rect) -> [Rect; 3] {
    let gap = 6.0;
    let w = ((body.w - 2.0 * gap) / 3.0).max(40.0);
    let y = body.y + 140.0;
    std::array::from_fn(|i| Rect::new(body.x + i as f32 * (w + gap), y, w, 28.0))
}

fn size_action_rects(body: Rect) -> [Rect; 2] {
    let gap = 8.0;
    let w = ((body.w - gap) / 2.0).max(40.0);
    let y = body.y + 178.0;
    [
        Rect::new(body.x, y, w, 36.0),
        Rect::new(body.x + w + gap, y, w, 36.0),
    ]
}

fn size_control_rects(body: Rect) -> [(Rect, Rect, Rect); 2] {
    let row_h = 30.0;
    let label_w = 64.0;
    let btn_w = 32.0;
    let val_w = 64.0;
    let gap = 6.0;
    let y0 = body.y + 64.0;
    let y1 = y0 + row_h + 8.0;
    let make = |y: f32| {
        let minus = Rect::new(body.x + label_w, y, btn_w, row_h);
        let value = Rect::new(minus.x + btn_w + gap, y, val_w, row_h);
        let plus = Rect::new(value.x + val_w + gap, y, btn_w, row_h);
        (minus, value, plus)
    };
    [make(y0), make(y1)]
}

fn draw_size_body(ed: &EditorState, body: Rect) {
    use macroquad::prelude::*;
    let pal = crate::gfx::theme::active();
    let mp = vec2(mouse_position().0, mouse_position().1);
    crate::gfx::menu::text("ASISTENTE DE MISIÓN", body.x, body.y + 16.0, 15.0, pal.gold);
    for (kind, rect) in editor_kind_rects(body) {
        let active = ed.kind == kind;
        let hover = point_in_rect(rect, mp);
        let fill = if active || hover {
            pal.panel_hi
        } else {
            pal.panel
        };
        draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);
        draw_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if active { 2.0 } else { 1.0 },
            if active { pal.gold } else { pal.bronze },
        );
        let label = match kind {
            EditorKind::Mission => "Misión suelta",
            EditorKind::Campaign => "Campaña / expansión",
        };
        crate::gfx::menu::text_centered(
            label,
            rect.x + rect.w / 2.0,
            rect.y + rect.h / 2.0 + 4.5,
            12.0,
            if active { pal.gold_hi } else { pal.text },
        );
    }
    let controls = size_control_rects(body);
    let labels = ["Ancho", "Alto"];
    let values = [ed.width, ed.height];
    let limits = [
        format!("{MIN_MAP_W}-{MAX_MAP_W}"),
        format!("{MIN_MAP_H}-{MAX_MAP_H}"),
    ];
    for (i, (minus, value_rect, plus)) in controls.iter().enumerate() {
        let row_y = minus.y;
        crate::gfx::menu::text(labels[i], body.x, row_y + 20.0, 13.5, pal.text);
        for (rect, symbol) in [(minus, "−"), (plus, "+")] {
            let hover = point_in_rect(*rect, mp);
            draw_rectangle(
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                if hover { pal.panel_hi } else { pal.panel },
            );
            draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1.0, pal.bronze);
            crate::gfx::menu::text_centered(
                symbol,
                rect.x + rect.w / 2.0,
                rect.y + rect.h / 2.0 + 5.0,
                18.0,
                pal.gold,
            );
        }
        let editing = ed.size_edit.as_ref().is_some_and(|e| e.field as usize == i);
        draw_rectangle(
            value_rect.x,
            value_rect.y,
            value_rect.w,
            value_rect.h,
            Color::new(0.06, 0.05, 0.09, 1.0),
        );
        draw_rectangle_lines(
            value_rect.x,
            value_rect.y,
            value_rect.w,
            value_rect.h,
            if editing { 2.0 } else { 1.0 },
            if editing { pal.gold } else { pal.bronze },
        );
        let shown = if let Some(edit) = ed.size_edit.as_ref().filter(|e| e.field as usize == i) {
            format!("{}_", edit.buffer)
        } else {
            values[i].to_string()
        };
        crate::gfx::menu::text_centered(
            &shown,
            value_rect.x + value_rect.w / 2.0,
            value_rect.y + value_rect.h / 2.0 + 5.0,
            17.0,
            if editing { pal.gold } else { pal.text },
        );
        crate::gfx::menu::text(
            &format!("casillas ({})", limits[i]),
            plus.x + plus.w + 8.0,
            row_y + 20.0,
            11.5,
            pal.text_muted,
        );
    }
    // Presets de tamaño rápido.
    for (rect, (label, w, h)) in size_preset_rects(body).into_iter().zip(SIZE_PRESETS.iter()) {
        let selected = ed.width == *w && ed.height == *h;
        let hover = point_in_rect(rect, mp);
        draw_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if selected || hover {
                pal.panel_hi
            } else {
                pal.panel
            },
        );
        draw_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if selected { 1.5 } else { 1.0 },
            if selected { pal.gold } else { pal.bronze },
        );
        let text = crate::gfx::menu::ellipsis(label, rect.w - 8.0, 11);
        crate::gfx::menu::text_centered(
            &text,
            rect.x + rect.w / 2.0,
            rect.y + rect.h / 2.0 + 4.5,
            11.0,
            if selected { pal.gold_hi } else { pal.text },
        );
    }
    // Acciones grandes: pintar o probar el borrador.
    let actions = size_action_rects(body);
    for (rect, label, primary) in [
        (actions[0], "Empezar a pintar →", true),
        (actions[1], "Probar borrador (F6)", false),
    ] {
        let hover = point_in_rect(rect, mp);
        let fill = if primary {
            if hover { pal.gold_hi } else { pal.gold }
        } else if hover {
            pal.panel_hi
        } else {
            pal.panel
        };
        draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);
        draw_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if primary { 2.0 } else { 1.0 },
            if primary { pal.gold_hi } else { pal.bronze },
        );
        let text = crate::gfx::menu::ellipsis(label, rect.w - 10.0, 13);
        crate::gfx::menu::text_centered(
            &text,
            rect.x + rect.w / 2.0,
            rect.y + rect.h / 2.0 + 5.0,
            12.5,
            if primary { pal.ink } else { pal.text },
        );
    }
    let mut y = actions[0].y + actions[0].h + 20.0;
    for line in crate::gfx::menu::wrap_all(
        &format!(
            "Mapa actual: {} × {} casillas · 1 Tablero → 2 Contenido → 3 Misión → 4 Probar.",
            ed.width, ed.height
        ),
        body.w,
        12,
    ) {
        if y > body.y + body.h - 4.0 {
            return;
        }
        crate::gfx::menu::text(&line, body.x, y, 12.0, pal.gold);
        y += 16.0;
    }
    for help in [
        "Clic o T: tipo de contenido (misión suelta o campaña/expansión).",
        "Clic en A/H o A/H: escribir medidas · Flechas: ±1 · C: tablero común · F: First Light.",
        "B: guardar con [BASE] + máscara o [TILES] completo · F9: submenú · F10: menú.",
    ] {
        for line in crate::gfx::menu::wrap_all(help, body.w, 12) {
            if y > body.y + body.h - 4.0 {
                return;
            }
            crate::gfx::menu::text(&line, body.x, y, 11.5, pal.text);
            y += 15.0;
        }
    }
    let base = match (&ed.base_path, ed.use_base) {
        (Some(path), true) => format!("Plantilla activa: {path} ([BASE] activado)."),
        (Some(path), false) => {
            format!("Plantilla cargada: {path} (se guardará [TILES] completo).")
        }
        _ => "Sin plantilla: mapa nuevo desde cero.".to_string(),
    };
    for line in crate::gfx::menu::wrap_all(&base, body.w, 12) {
        if y > body.y + body.h - 4.0 {
            return;
        }
        crate::gfx::menu::text(&line, body.x, y, 11.5, pal.text_muted);
        y += 15.0;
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
        EffectTrigger::StepCell => "pisar_casilla",
        EffectTrigger::NearCell => "cerca_casilla",
        EffectTrigger::UseCell => "usar_casilla",
    }
}

fn effect_trigger_options() -> Vec<SelectorOption> {
    [
        (EffectTrigger::Start, "Inicio (al empezar la misión)"),
        (EffectTrigger::EnterRoom, "Entrar en una sala"),
        (EffectTrigger::SearchTreasure, "Buscar tesoro en una sala"),
        (EffectTrigger::Kill, "Matar a un monstruo"),
        (EffectTrigger::SearchTraps, "Buscar trampas"),
        (EffectTrigger::EndTurn, "Fin del turno de un héroe"),
        (EffectTrigger::ZargonTurn, "Inicio del turno de Zargon"),
        (EffectTrigger::StepCell, "Pisar una casilla concreta"),
        (
            EffectTrigger::NearCell,
            "Acercarse a X casillas de una casilla",
        ),
        (
            EffectTrigger::UseCell,
            "Usar/interactuar con una casilla adyacente (gasta acción)",
        ),
    ]
    .into_iter()
    .map(|(trigger, label)| SelectorOption {
        value: effect_trigger_label(trigger).to_string(),
        label: format!("{label} ({})", effect_trigger_label(trigger)),
    })
    .collect()
}

fn effect_trigger_from_token(value: &str) -> Option<EffectTrigger> {
    Some(match value.trim() {
        "inicio" => EffectTrigger::Start,
        "entrar_sala" => EffectTrigger::EnterRoom,
        "buscar_tesoro" => EffectTrigger::SearchTreasure,
        "matar" => EffectTrigger::Kill,
        "buscar_trampas" => EffectTrigger::SearchTraps,
        "fin_turno" => EffectTrigger::EndTurn,
        "turno_zargon" => EffectTrigger::ZargonTurn,
        "pisar_casilla" => EffectTrigger::StepCell,
        "cerca_casilla" => EffectTrigger::NearCell,
        "usar_casilla" => EffectTrigger::UseCell,
        _ => return None,
    })
}

fn effect_trigger_uses_cell(trigger: EffectTrigger) -> bool {
    matches!(
        trigger,
        EffectTrigger::StepCell | EffectTrigger::NearCell | EffectTrigger::UseCell
    )
}

fn default_effect_trigger_cell(ed: &EditorState) -> (i32, i32) {
    for y in 0..ed.height as i32 {
        for x in 0..ed.width as i32 {
            let idx = y as usize * ed.width + x as usize;
            if matches!(ed.tiles.get(idx), Some(Tile::Floor)) {
                return (x, y);
            }
        }
    }
    (1, 1)
}

fn first_floor_cell_in_room(ed: &EditorState, room: u32) -> Option<(i32, i32)> {
    for y in 0..ed.height as i32 {
        for x in 0..ed.width as i32 {
            let idx = y as usize * ed.width + x as usize;
            if matches!(ed.tiles.get(idx), Some(Tile::Floor)) && ed.room_id_at(x, y) == room {
                return Some((x, y));
            }
        }
    }
    None
}

fn effect_room_options(current: Option<u32>) -> Vec<SelectorOption> {
    let mut rooms: Vec<u32> = (1..=35).collect();
    if let Some(room) = current
        && room > 0
        && !rooms.contains(&room)
    {
        rooms.push(room);
    }
    let mut options = vec![SelectorOption {
        value: String::new(),
        label: "Ninguna (cualquier sala / pasillo)".to_string(),
    }];
    for room in rooms {
        options.push(SelectorOption {
            value: room.to_string(),
            label: if current == Some(room) {
                format!("Sala {room} (actual)")
            } else {
                format!("Sala {room}")
            },
        });
    }
    options
}

fn effect_condition_kind(condition: &EffectCondition) -> &'static str {
    match condition {
        EffectCondition::HasKey(_) => "llave",
        EffectCondition::HasFlag(_) => "flag",
        EffectCondition::NotFlag(_) => "no_flag",
        EffectCondition::Gold(_) => "oro",
        EffectCondition::NoEnemies => "sin_monstruos",
        EffectCondition::NoEnemy(_) => "sin_enemigo",
        EffectCondition::ObjectiveMet => "objetivo",
        EffectCondition::EnemyName(_) => "enemigo",
        EffectCondition::HasReputation(_) => "reputacion",
        EffectCondition::HasHolyWater(_) => "agua_bendita",
    }
}

fn effect_condition_kind_label(kind: &str) -> &'static str {
    match kind {
        "llave" => "Llevar llave/objeto",
        "flag" => "Bandera activa",
        "no_flag" => "Bandera inactiva",
        "oro" => "Oro mínimo",
        "sin_monstruos" => "Sin monstruos",
        "sin_enemigo" => "Sin ese enemigo",
        "objetivo" => "Objetivo cumplido",
        "enemigo" => "Enemigo concreto",
        "reputacion" => "Reputación mínima",
        "agua_bendita" => "Agua Bendita mínima",
        _ => "Condición",
    }
}

fn effect_condition_kind_options() -> Vec<SelectorOption> {
    [
        ("llave", "Llevar llave/objeto (llave:...)"),
        ("flag", "Bandera activa (flag:...)"),
        ("no_flag", "Bandera inactiva (no_flag:...)"),
        ("oro", "Oro mínimo (oro:N)"),
        ("sin_monstruos", "Sin monstruos (sin_monstruos)"),
        ("enemigo", "Enemigo concreto (enemigo:...)"),
        ("sin_enemigo", "Sin ese enemigo (sin_enemigo:...)"),
        ("objetivo", "Objetivo cumplido (objetivo)"),
        ("reputacion", "Reputación mínima (reputacion:N)"),
        ("agua_bendita", "Agua Bendita mínima (agua_bendita:N)"),
    ]
    .into_iter()
    .map(|(kind, label)| SelectorOption {
        value: kind.to_string(),
        label: label.to_string(),
    })
    .collect()
}

fn effect_condition_needs_value(kind: &str) -> bool {
    !matches!(kind, "sin_monstruos" | "objetivo")
}

fn effect_condition_default(kind: &str) -> Option<EffectCondition> {
    Some(match kind {
        "llave" => EffectCondition::HasKey("Llave de la misión".to_string()),
        "flag" => EffectCondition::HasFlag("flag_mision".to_string()),
        "no_flag" => EffectCondition::NotFlag("flag_mision".to_string()),
        "oro" => EffectCondition::Gold(50),
        "sin_monstruos" => EffectCondition::NoEnemies,
        "enemigo" => EffectCondition::EnemyName("Goblin".to_string()),
        "sin_enemigo" => EffectCondition::NoEnemy("Goblin".to_string()),
        "objetivo" => EffectCondition::ObjectiveMet,
        "reputacion" => EffectCondition::HasReputation(1),
        "agua_bendita" => EffectCondition::HasHolyWater(1),
        _ => return None,
    })
}

fn effect_condition_value_text(condition: &EffectCondition) -> String {
    match condition {
        EffectCondition::HasKey(value)
        | EffectCondition::HasFlag(value)
        | EffectCondition::NotFlag(value)
        | EffectCondition::NoEnemy(value)
        | EffectCondition::EnemyName(value) => value.clone(),
        EffectCondition::Gold(value)
        | EffectCondition::HasReputation(value)
        | EffectCondition::HasHolyWater(value) => value.to_string(),
        EffectCondition::NoEnemies | EffectCondition::ObjectiveMet => String::new(),
    }
}

fn effect_condition_token(condition: &EffectCondition) -> String {
    match condition {
        EffectCondition::HasKey(v) => format!("llave:{v}"),
        EffectCondition::HasFlag(v) => format!("flag:{v}"),
        EffectCondition::NotFlag(v) => format!("no_flag:{v}"),
        EffectCondition::Gold(n) => format!("oro:{n}"),
        EffectCondition::NoEnemies => "sin_monstruos".to_string(),
        EffectCondition::NoEnemy(v) => format!("sin_enemigo:{v}"),
        EffectCondition::ObjectiveMet => "objetivo".to_string(),
        EffectCondition::EnemyName(v) => format!("enemigo:{v}"),
        EffectCondition::HasReputation(n) => format!("reputacion:{n}"),
        EffectCondition::HasHolyWater(n) => format!("agua_bendita:{n}"),
    }
}

fn effect_condition_parse(kind: &str, value: &str) -> Result<EffectCondition, String> {
    let trimmed = value.trim();
    let require_text = |what: &str| -> Result<String, String> {
        if trimmed.is_empty() {
            Err(format!("{what} no puede estar vacío."))
        } else {
            Ok(trimmed.to_string())
        }
    };
    let require_number = |what: &str| -> Result<u32, String> {
        trimmed
            .parse::<u32>()
            .map_err(|_| format!("{what} inválido: escribe un número entero."))
    };
    match kind {
        "llave" => Ok(EffectCondition::HasKey(require_text("La llave/objeto")?)),
        "flag" => Ok(EffectCondition::HasFlag(require_text("La bandera")?)),
        "no_flag" => Ok(EffectCondition::NotFlag(require_text("La bandera")?)),
        "oro" => Ok(EffectCondition::Gold(require_number("El oro")?)),
        "sin_monstruos" => Ok(EffectCondition::NoEnemies),
        "enemigo" => Ok(EffectCondition::EnemyName(require_text("El enemigo")?)),
        "sin_enemigo" => Ok(EffectCondition::NoEnemy(require_text("El enemigo")?)),
        "objetivo" => Ok(EffectCondition::ObjectiveMet),
        "reputacion" => Ok(EffectCondition::HasReputation(require_number(
            "La reputación",
        )?)),
        "agua_bendita" => Ok(EffectCondition::HasHolyWater(require_number(
            "El Agua Bendita",
        )?)),
        _ => Err(format!("Condición desconocida: '{kind}'.")),
    }
}

fn effect_action_kind(action: &EffectAction) -> &'static str {
    match action {
        EffectAction::Message(_) => "mensaje",
        EffectAction::SetFlag(_) => "flag",
        EffectAction::ClearFlag(_) => "quitar_flag",
        EffectAction::GiveKey(_) => "llave",
        EffectAction::GiveGold(_) => "oro",
        EffectAction::OpenDoor { .. } => "abrir",
        EffectAction::Spawn { .. } => "spawn",
        EffectAction::Heal(_) => "curar",
        EffectAction::MarkObjective => "objetivo",
        EffectAction::Teleport { .. } => "teleport",
        EffectAction::RevealRoom(_) => "revelar",
        EffectAction::OpenPassage { .. } => "paso",
        EffectAction::WakeEnemy(_) => "despertar",
        EffectAction::GiveArtifact(_) => "artefacto",
        EffectAction::GiveReputation(_) => "reputacion",
        EffectAction::SpendReputation(_) => "gastar_reputacion",
        EffectAction::SpendGold(_) => "gastar_oro",
        EffectAction::GiveHolyWater(_) => "agua_bendita",
        EffectAction::SpendHolyWater(_) => "gastar_agua_bendita",
        EffectAction::ClearBlocked { .. } => "despejar",
        EffectAction::GiveEquipment { .. } => "equipo",
    }
}

fn effect_action_kind_label(kind: &str) -> &'static str {
    match kind {
        "mensaje" => "Mensaje",
        "flag" => "Activar bandera",
        "quitar_flag" => "Desactivar bandera",
        "llave" => "Entregar llave/objeto",
        "oro" => "Entregar oro",
        "abrir" => "Abrir puerta de borde",
        "spawn" => "Invocar monstruo",
        "curar" => "Curar",
        "objetivo" => "Marcar objetivo",
        "teleport" => "Teletransportar",
        "revelar" => "Revelar sala",
        "paso" => "Abrir paso sin puerta",
        "despertar" => "Despertar monstruo",
        "artefacto" => "Entregar artefacto",
        "reputacion" => "Entregar reputación",
        "gastar_reputacion" => "Gastar reputación",
        "gastar_oro" => "Gastar oro",
        "agua_bendita" => "Entregar Agua Bendita",
        "gastar_agua_bendita" => "Gastar Agua Bendita",
        "despejar" => "Despejar paso (muro/bloqueo)",
        "equipo" => "Entregar equipo especial",
        _ => "Acción",
    }
}

fn effect_action_kind_options() -> Vec<SelectorOption> {
    [
        ("mensaje", "Mensaje (mensaje:...)"),
        ("flag", "Activar bandera (flag:...)"),
        ("quitar_flag", "Desactivar bandera (quitar_flag:...)"),
        ("llave", "Entregar llave/objeto (llave:...)"),
        ("oro", "Entregar oro (oro:N)"),
        ("abrir", "Abrir puerta de borde (abrir:x,y,E|S)"),
        ("spawn", "Invocar monstruo (spawn:Raza,x,y,sala)"),
        ("revelar", "Revelar sala / aparecer (revelar:sala)"),
        ("paso", "Abrir paso sin puerta entre salas (paso:x,y,E|S)"),
        ("curar", "Curar (curar:N)"),
        ("objetivo", "Marcar objetivo (objetivo)"),
        ("teleport", "Teletransportar (teleport:x,y)"),
        ("despertar", "Despertar monstruo (despertar:Nombre)"),
        ("artefacto", "Entregar artefacto (artefacto:id)"),
        ("reputacion", "Entregar reputación (reputacion:N)"),
        (
            "gastar_reputacion",
            "Gastar reputación (gastar_reputacion:N)",
        ),
        ("gastar_oro", "Gastar oro (gastar_oro:N)"),
        ("agua_bendita", "Entregar Agua Bendita (agua_bendita:N)"),
        (
            "gastar_agua_bendita",
            "Gastar Agua Bendita (gastar_agua_bendita:N)",
        ),
        ("despejar", "Despejar paso (despejar:x,y)"),
        ("equipo", "Entregar equipo especial (equipo:id[,cantidad])"),
    ]
    .into_iter()
    .map(|(kind, label)| SelectorOption {
        value: kind.to_string(),
        label: label.to_string(),
    })
    .collect()
}

fn effect_action_needs_value(kind: &str) -> bool {
    kind != "objetivo"
}

fn effect_action_default(kind: &str) -> Option<EffectAction> {
    Some(match kind {
        "mensaje" => EffectAction::Message("Nuevo efecto de misión.".to_string()),
        "flag" => EffectAction::SetFlag("flag_mision".to_string()),
        "quitar_flag" => EffectAction::ClearFlag("flag_mision".to_string()),
        "llave" => EffectAction::GiveKey("Llave de la misión".to_string()),
        "oro" => EffectAction::GiveGold(50),
        "abrir" => EffectAction::OpenDoor { x: 1, y: 1, dir: 0 },
        "spawn" => EffectAction::Spawn {
            race: "Goblin".to_string(),
            x: 1,
            y: 1,
            room: 1,
        },
        "curar" => EffectAction::Heal(1),
        "objetivo" => EffectAction::MarkObjective,
        "teleport" => EffectAction::Teleport { x: 1, y: 1 },
        "revelar" => EffectAction::RevealRoom(1),
        "paso" => EffectAction::OpenPassage { x: 1, y: 1, dir: 0 },
        "despertar" => EffectAction::WakeEnemy("Goblin".to_string()),
        "artefacto" => EffectAction::GiveArtifact("retorno".to_string()),
        "reputacion" => EffectAction::GiveReputation(1),
        "gastar_reputacion" => EffectAction::SpendReputation(1),
        "gastar_oro" => EffectAction::SpendGold(50),
        "agua_bendita" => EffectAction::GiveHolyWater(1),
        "gastar_agua_bendita" => EffectAction::SpendHolyWater(1),
        "despejar" => EffectAction::ClearBlocked { x: 1, y: 1 },
        "equipo" => EffectAction::GiveEquipment {
            id: "sales_estimulantes".to_string(),
            count: 1,
        },
        _ => return None,
    })
}

fn effect_action_value_text(action: &EffectAction) -> String {
    match action {
        EffectAction::Message(value)
        | EffectAction::SetFlag(value)
        | EffectAction::ClearFlag(value)
        | EffectAction::GiveKey(value)
        | EffectAction::WakeEnemy(value)
        | EffectAction::GiveArtifact(value) => value.clone(),
        EffectAction::GiveGold(value)
        | EffectAction::RevealRoom(value)
        | EffectAction::GiveReputation(value)
        | EffectAction::SpendReputation(value)
        | EffectAction::SpendGold(value)
        | EffectAction::GiveHolyWater(value)
        | EffectAction::SpendHolyWater(value) => value.to_string(),
        EffectAction::Heal(value) => value.to_string(),
        EffectAction::OpenDoor { x, y, dir } | EffectAction::OpenPassage { x, y, dir } => {
            format!("{x},{y},{}", if *dir == 0 { "E" } else { "S" })
        }
        EffectAction::Spawn { race, x, y, room } => format!("{race},{x},{y},{room}"),
        EffectAction::MarkObjective => String::new(),
        EffectAction::Teleport { x, y } => format!("{x},{y}"),
        EffectAction::ClearBlocked { x, y } => format!("{x},{y}"),
        EffectAction::GiveEquipment { id, count } => format!("{id},{count}"),
    }
}

fn effect_action_token(action: &EffectAction) -> String {
    match action {
        EffectAction::Message(v) => format!("mensaje:{v}"),
        EffectAction::SetFlag(v) => format!("flag:{v}"),
        EffectAction::ClearFlag(v) => format!("quitar_flag:{v}"),
        EffectAction::GiveKey(v) => format!("llave:{v}"),
        EffectAction::GiveGold(n) => format!("oro:{n}"),
        EffectAction::Heal(n) => format!("curar:{n}"),
        EffectAction::OpenDoor { x, y, dir } => {
            format!("abrir:{x},{y},{}", if *dir == 0 { "E" } else { "S" })
        }
        EffectAction::Spawn { race, x, y, room } => format!("spawn:{race},{x},{y},{room}"),
        EffectAction::MarkObjective => "objetivo".to_string(),
        EffectAction::Teleport { x, y } => format!("teleport:{x},{y}"),
        EffectAction::RevealRoom(room) => format!("revelar:{room}"),
        EffectAction::OpenPassage { x, y, dir } => {
            format!("paso:{x},{y},{}", if *dir == 0 { "E" } else { "S" })
        }
        EffectAction::WakeEnemy(name) => format!("despertar:{name}"),
        EffectAction::GiveArtifact(id) => format!("artefacto:{id}"),
        EffectAction::GiveReputation(n) => format!("reputacion:{n}"),
        EffectAction::SpendReputation(n) => format!("gastar_reputacion:{n}"),
        EffectAction::SpendGold(n) => format!("gastar_oro:{n}"),
        EffectAction::GiveHolyWater(n) => format!("agua_bendita:{n}"),
        EffectAction::SpendHolyWater(n) => format!("gastar_agua_bendita:{n}"),
        EffectAction::ClearBlocked { x, y } => format!("despejar:{x},{y}"),
        EffectAction::GiveEquipment { id, count } => format!("equipo:{id},{count}"),
    }
}

fn effect_action_parse(kind: &str, value: &str) -> Result<EffectAction, String> {
    let trimmed = value.trim();
    let require_text = |what: &str| -> Result<String, String> {
        if trimmed.is_empty() {
            Err(format!("{what} no puede estar vacío."))
        } else {
            Ok(trimmed.to_string())
        }
    };
    let parse_u32 = |what: &str| -> Result<u32, String> {
        trimmed
            .parse::<u32>()
            .map_err(|_| format!("{what} inválido: escribe un número entero."))
    };
    match kind {
        "mensaje" => Ok(EffectAction::Message(trimmed.to_string())),
        "flag" => Ok(EffectAction::SetFlag(require_text("La bandera")?)),
        "quitar_flag" => Ok(EffectAction::ClearFlag(require_text("La bandera")?)),
        "llave" => Ok(EffectAction::GiveKey(require_text("La llave/objeto")?)),
        "oro" => Ok(EffectAction::GiveGold(parse_u32("El oro")?)),
        "abrir" => {
            let parts: Vec<&str> = trimmed.split(',').map(str::trim).collect();
            if parts.len() < 3 {
                return Err("Apertura inválida: escribe x,y,Borde (E o S).".into());
            }
            let x = parts[0]
                .parse::<i32>()
                .map_err(|_| "Coordenada x inválida.".to_string())?;
            let y = parts[1]
                .parse::<i32>()
                .map_err(|_| "Coordenada y inválida.".to_string())?;
            let dir = match parts[2].to_ascii_uppercase().as_str() {
                "E" | "ESTE" | "0" => 0u8,
                "S" | "SUR" | "1" => 1u8,
                _ => return Err("Borde de puerta inválido: usa E o S.".into()),
            };
            Ok(EffectAction::OpenDoor { x, y, dir })
        }
        "spawn" => {
            let parts: Vec<&str> = trimmed.split(',').map(str::trim).collect();
            if parts.len() < 4 {
                return Err("Invocación inválida: escribe Raza,x,y,sala.".into());
            }
            if parts[0].is_empty() {
                return Err("La raza no puede estar vacía.".into());
            }
            let x = parts[1]
                .parse::<i32>()
                .map_err(|_| "Coordenada x inválida.".to_string())?;
            let y = parts[2]
                .parse::<i32>()
                .map_err(|_| "Coordenada y inválida.".to_string())?;
            let room = parts[3]
                .parse::<u32>()
                .map_err(|_| "Sala inválida.".to_string())?;
            Ok(EffectAction::Spawn {
                race: parts[0].to_string(),
                x,
                y,
                room,
            })
        }
        "curar" => {
            let value = trimmed
                .parse::<u8>()
                .map_err(|_| "Curación inválida: escribe un número entre 0 y 255.".to_string())?;
            Ok(EffectAction::Heal(value))
        }
        "objetivo" => Ok(EffectAction::MarkObjective),
        "teleport" => {
            let parts: Vec<&str> = trimmed.split([',', ':', '/']).collect();
            if parts.len() != 2 {
                return Err("Destino inválido: escribe x,y.".into());
            }
            let x = parts[0]
                .trim()
                .parse::<i32>()
                .map_err(|_| "Coordenada x inválida.".to_string())?;
            let y = parts[1]
                .trim()
                .parse::<i32>()
                .map_err(|_| "Coordenada y inválida.".to_string())?;
            Ok(EffectAction::Teleport { x, y })
        }
        "revelar" => Ok(EffectAction::RevealRoom(parse_u32("La sala")?)),
        "paso" => {
            let parts: Vec<&str> = trimmed.split(',').map(str::trim).collect();
            if parts.len() < 3 {
                return Err("Paso inválido: escribe x,y,Borde (E o S).".into());
            }
            let x = parts[0]
                .parse::<i32>()
                .map_err(|_| "Coordenada x inválida.".to_string())?;
            let y = parts[1]
                .parse::<i32>()
                .map_err(|_| "Coordenada y inválida.".to_string())?;
            let dir = match parts[2].to_ascii_uppercase().as_str() {
                "E" | "ESTE" | "0" => 0u8,
                "S" | "SUR" | "1" => 1u8,
                _ => return Err("Borde de paso inválido: usa E o S.".into()),
            };
            Ok(EffectAction::OpenPassage { x, y, dir })
        }
        "despertar" => Ok(EffectAction::WakeEnemy(require_text("El monstruo")?)),
        "artefacto" => Ok(EffectAction::GiveArtifact(
            require_text("El artefacto")?.to_ascii_lowercase(),
        )),
        "reputacion" => Ok(EffectAction::GiveReputation(parse_u32("La reputación")?)),
        "gastar_reputacion" => Ok(EffectAction::SpendReputation(parse_u32("La reputación")?)),
        "gastar_oro" => Ok(EffectAction::SpendGold(parse_u32("El oro")?)),
        "agua_bendita" => Ok(EffectAction::GiveHolyWater(parse_u32("El Agua Bendita")?)),
        "gastar_agua_bendita" => Ok(EffectAction::SpendHolyWater(parse_u32("El Agua Bendita")?)),
        "despejar" => {
            let parts: Vec<&str> = trimmed.split([',', ':', '/']).collect();
            if parts.len() != 2 {
                return Err("Casilla inválida: escribe x,y.".into());
            }
            let x = parts[0]
                .trim()
                .parse::<i32>()
                .map_err(|_| "Coordenada x inválida.".to_string())?;
            let y = parts[1]
                .trim()
                .parse::<i32>()
                .map_err(|_| "Coordenada y inválida.".to_string())?;
            Ok(EffectAction::ClearBlocked { x, y })
        }
        "equipo" => {
            let parts: Vec<&str> = trimmed.split(',').map(str::trim).collect();
            let raw_id = parts.first().copied().unwrap_or("");
            let Some(id) = crate::game::shop::special_equipment_id(raw_id) else {
                return Err(format!("Equipo especial desconocido: '{raw_id}'."));
            };
            let count = match parts.get(1) {
                Some(n) => n
                    .parse::<u32>()
                    .map_err(|_| "Cantidad inválida: escribe un número >= 1.".to_string())?,
                None => 1,
            };
            if count == 0 {
                return Err("La cantidad debe ser como mínimo 1.".into());
            }
            Ok(EffectAction::GiveEquipment {
                id: id.to_string(),
                count,
            })
        }
        _ => Err(format!("Acción desconocida: '{kind}'.")),
    }
}

const EFFECT_CUSTOM_VALUE: &str = "__custom__";

fn push_selector_option(options: &mut Vec<SelectorOption>, value: &str, label: String) {
    let value = value.trim();
    if value.is_empty() || options.iter().any(|o| o.value.eq_ignore_ascii_case(value)) {
        return;
    }
    options.push(SelectorOption {
        value: value.to_string(),
        label,
    });
}

fn selector_options_with_custom(
    mut options: Vec<SelectorOption>,
    current: &str,
) -> Vec<SelectorOption> {
    let current = current.trim();
    if !current.is_empty()
        && !options
            .iter()
            .any(|o| o.value.eq_ignore_ascii_case(current))
    {
        options.insert(
            0,
            SelectorOption {
                value: current.to_string(),
                label: format!("{current} (actual)"),
            },
        );
    }
    options.push(SelectorOption {
        value: EFFECT_CUSTOM_VALUE.to_string(),
        label: "Escribir otro valor…".to_string(),
    });
    options
}

fn effect_key_value_options(ed: &EditorState, current: &str) -> Vec<SelectorOption> {
    let mut options = Vec::new();
    for key in mission_key_names(ed) {
        push_selector_option(&mut options, &key, format!("Llave/objeto: {key}"));
    }
    for effect in &ed.effects {
        for condition in &effect.requires {
            if let EffectCondition::HasKey(key) = condition {
                push_selector_option(&mut options, key, format!("Llave/objeto: {key}"));
            }
        }
    }
    selector_options_with_custom(options, current)
}

fn effect_flag_value_options(ed: &EditorState, current: &str) -> Vec<SelectorOption> {
    let mut options = Vec::new();
    for effect in &ed.effects {
        for condition in &effect.requires {
            match condition {
                EffectCondition::HasFlag(flag) | EffectCondition::NotFlag(flag) => {
                    push_selector_option(&mut options, flag, format!("Bandera: {flag}"));
                }
                _ => {}
            }
        }
        for action in &effect.actions {
            match action {
                EffectAction::SetFlag(flag) | EffectAction::ClearFlag(flag) => {
                    push_selector_option(&mut options, flag, format!("Bandera: {flag}"));
                }
                _ => {}
            }
        }
    }
    selector_options_with_custom(options, current)
}

fn effect_enemy_value_options(ed: &EditorState, current: &str) -> Vec<SelectorOption> {
    let mut options = Vec::new();
    for monster in &ed.monsters {
        push_selector_option(
            &mut options,
            &monster.race,
            format!("Enemigo: {}", monster.race),
        );
    }
    for (name, race) in MONSTER_RACES {
        push_selector_option(&mut options, name, format!("{name} ({race})"));
    }
    for effect in &ed.effects {
        for condition in &effect.requires {
            match condition {
                EffectCondition::EnemyName(name) | EffectCondition::NoEnemy(name) => {
                    push_selector_option(&mut options, name, format!("Enemigo: {name}"));
                }
                _ => {}
            }
        }
        for action in &effect.actions {
            if let EffectAction::WakeEnemy(name) = action {
                push_selector_option(&mut options, name, format!("Enemigo: {name}"));
            }
        }
    }
    selector_options_with_custom(options, current)
}

fn effect_artifact_value_options(current: &str) -> Vec<SelectorOption> {
    selector_options_with_custom(artifact_selector_options(), current)
}

fn open_effect_trigger_selector(ed: &mut EditorState, index: usize) {
    let Some(effect) = ed.effects.get(index) else {
        return;
    };
    let current = effect_trigger_label(effect.trigger).to_string();
    open_selector(
        ed,
        format!("Disparador del efecto '{}'", effect.id),
        effect_trigger_options(),
        Some(&current),
        false,
        SelectorPurpose::EffectTrigger { index },
    );
}

fn open_effect_room_selector(ed: &mut EditorState, index: usize) {
    let Some(effect) = ed.effects.get(index) else {
        return;
    };
    if matches!(
        effect.trigger,
        EffectTrigger::Start | EffectTrigger::ZargonTurn
    ) {
        ed.status = "Este disparador no admite sala: el efecto se aplica siempre.".to_string();
        return;
    }
    let current = effect.room.map(|room| room.to_string()).unwrap_or_default();
    open_selector(
        ed,
        format!("Sala del efecto '{}'", effect.id),
        effect_room_options(effect.room),
        Some(&current),
        false,
        SelectorPurpose::EffectRoom { index },
    );
}

fn open_effect_darkness_radius_selector(ed: &mut EditorState) {
    let current = ed.darkness_radius.unwrap_or(0).to_string();
    let mut options = vec![SelectorOption {
        value: "0".to_string(),
        label: "Sin niebla (0)".to_string(),
    }];
    for radius in 1..=20u32 {
        options.push(SelectorOption {
            value: radius.to_string(),
            label: if radius == 1 {
                "1 casilla desde el héroe".to_string()
            } else {
                format!("{radius} casillas desde el héroe")
            },
        });
    }
    open_selector(
        ed,
        "Niebla / oscuridad: radio desde el héroe",
        options,
        Some(&current),
        false,
        SelectorPurpose::EffectDarknessRadius,
    );
}

fn open_effect_darkness_scope_selector(ed: &mut EditorState) {
    let current = if !ed.darkness_areas.is_empty() {
        "mapa"
    } else {
        match ed.darkness_scope {
            crate::map::DarknessScope::All => "ambos",
            crate::map::DarknessScope::Rooms => "salas",
            crate::map::DarknessScope::Corridors => "pasillos",
        }
    };
    let options = vec![
        SelectorOption {
            value: "mapa".to_string(),
            label: "Elegir áreas en el mapa (salas y pasillos)…".to_string(),
        },
        SelectorOption {
            value: "ambos".to_string(),
            label: "Todo el mapa (salas y pasillos)".to_string(),
        },
        SelectorOption {
            value: "salas".to_string(),
            label: "Todas las salas / habitaciones".to_string(),
        },
        SelectorOption {
            value: "pasillos".to_string(),
            label: "Todos los pasillos".to_string(),
        },
    ];
    open_selector(
        ed,
        "Niebla / oscuridad: dónde se aplica",
        options,
        Some(current),
        false,
        SelectorPurpose::EffectDarknessScope,
    );
}

/// ¿Se puede caminar por esta casilla para conectar áreas de pasillo?
fn editor_area_passable(ed: &EditorState, x: i32, y: i32) -> bool {
    ed.idx(x, y).is_some()
        && matches!(
            ed.tile_at(x, y),
            Tile::Floor
                | Tile::Trap { .. }
                | Tile::Pit { .. }
                | Tile::Stairs
                | Tile::Door { .. }
                | Tile::SecretDoor { .. }
        )
}

/// Celdas que forman el área de una casilla: toda la sala (room > 0) o el
/// componente conexo de pasillo (room = 0).
fn editor_darkness_area_cells(ed: &EditorState, ax: i32, ay: i32) -> Vec<(i32, i32)> {
    if ed.idx(ax, ay).is_none() {
        return Vec::new();
    }
    let room = ed.room_id_at(ax, ay);
    let mut cells = Vec::new();
    if room > 0 {
        for y in 0..ed.height {
            for x in 0..ed.width {
                if ed.room_id_at(x as i32, y as i32) == room {
                    cells.push((x as i32, y as i32));
                }
            }
        }
        return cells;
    }
    if !editor_area_passable(ed, ax, ay) {
        return cells;
    }
    let mut seen = vec![vec![false; ed.width]; ed.height];
    let mut stack = vec![(ax, ay)];
    seen[ay as usize][ax as usize] = true;
    while let Some((x, y)) = stack.pop() {
        cells.push((x, y));
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let nx = x + dx;
            let ny = y + dy;
            if ed.idx(nx, ny).is_none()
                || seen[ny as usize][nx as usize]
                || ed.room_id_at(nx, ny) != 0
                || !editor_area_passable(ed, nx, ny)
            {
                continue;
            }
            seen[ny as usize][nx as usize] = true;
            stack.push((nx, ny));
        }
    }
    cells
}

fn editor_darkness_area_key(ed: &EditorState, x: i32, y: i32) -> Option<(i32, i32)> {
    ed.idx(x, y)?;
    let room = ed.room_id_at(x, y);
    if room > 0 {
        return Some((x, y));
    }
    if !editor_area_passable(ed, x, y) {
        return None;
    }
    ed_darkness_area_canonical(ed, x, y)
}

fn ed_darkness_area_canonical(ed: &EditorState, x: i32, y: i32) -> Option<(i32, i32)> {
    let cells = editor_darkness_area_cells(ed, x, y);
    cells
        .into_iter()
        .min_by_key(|&(cx, cy)| (cy, cx))
        .or(Some((x, y)))
}

fn same_editor_darkness_area(ed: &EditorState, a: (i32, i32), b: (i32, i32)) -> bool {
    if ed.idx(a.0, a.1).is_none() || ed.idx(b.0, b.1).is_none() {
        return false;
    }
    let ra = ed.room_id_at(a.0, a.1);
    let rb = ed.room_id_at(b.0, b.1);
    if ra > 0 || rb > 0 {
        return ra == rb;
    }
    editor_darkness_area_key(ed, a.0, a.1) == editor_darkness_area_key(ed, b.0, b.1)
}

/// Activa/desactiva en la niebla el área de la casilla clickeada. Devuelve
/// `Some((activa, celdas))` si la casilla pertenece a un área seleccionable.
fn toggle_darkness_area_at(ed: &mut EditorState, x: i32, y: i32) -> Option<(bool, usize)> {
    let key = editor_darkness_area_key(ed, x, y)?;
    let cells = editor_darkness_area_cells(ed, key.0, key.1);
    if let Some(pos) = ed
        .darkness_areas
        .iter()
        .position(|&a| same_editor_darkness_area(ed, a, key))
    {
        ed.push_history();
        ed.darkness_areas.remove(pos);
        Some((false, cells.len()))
    } else {
        ed.push_history();
        ed.darkness_areas.push(key);
        Some((true, cells.len()))
    }
}

fn open_effect_condition_add_selector(ed: &mut EditorState, index: usize) {
    let Some(effect) = ed.effects.get(index) else {
        return;
    };
    open_selector(
        ed,
        format!("Añadir condición al efecto '{}'", effect.id),
        effect_condition_kind_options(),
        None,
        false,
        SelectorPurpose::EffectConditionAdd { index },
    );
}

fn open_effect_action_add_selector(ed: &mut EditorState, index: usize) {
    let Some(effect) = ed.effects.get(index) else {
        return;
    };
    open_selector(
        ed,
        format!("Añadir acción al efecto '{}'", effect.id),
        effect_action_kind_options(),
        None,
        false,
        SelectorPurpose::EffectActionAdd { index },
    );
}

fn start_effect_condition_text_edit(
    ed: &mut EditorState,
    effect_index: usize,
    condition_index: usize,
    kind: &str,
    buffer: String,
) {
    let cursor = buffer.chars().count();
    ed.effect_edit = Some(EffectEdit {
        field: 2,
        buffer,
        cursor,
        effect_index,
        target_index: condition_index,
    });
    ed.effect_edit_hold = None;
    ed.status = match kind {
        "oro" => "Oro mínimo: escribe un número y pulsa Enter.".to_string(),
        "reputacion" => "Reputación mínima: escribe un número y pulsa Enter.".to_string(),
        "agua_bendita" => "Agua Bendita mínima: escribe un número y pulsa Enter.".to_string(),
        _ => format!(
            "{}: escribe el valor y pulsa Enter.",
            effect_condition_kind_label(kind)
        ),
    };
}

fn start_effect_action_text_edit(
    ed: &mut EditorState,
    effect_index: usize,
    action_index: usize,
    kind: &str,
    buffer: String,
) {
    let cursor = buffer.chars().count();
    ed.effect_edit = Some(EffectEdit {
        field: 3,
        buffer,
        cursor,
        effect_index,
        target_index: action_index,
    });
    ed.effect_edit_hold = None;
    ed.status = match kind {
        "mensaje" => {
            "Mensaje del efecto (modal al activarse): escribe el texto · ←→/Inicio/Fin mueven el cursor · Retroceso/Supr borran (mantén pulsado) · Enter guarda."
                .to_string()
        }
        "oro" | "gastar_oro" => "Oro: escribe un número y pulsa Enter.".to_string(),
        "curar" => "Curación: escribe los PC y pulsa Enter.".to_string(),
        "abrir" => "Puerta: escribe x,y,E|S y pulsa Enter.".to_string(),
        "spawn" => "Invocar: escribe Raza,x,y,sala y pulsa Enter.".to_string(),
        "teleport" => "Destino: escribe x,y y pulsa Enter.".to_string(),
        "revelar" => "Sala a revelar: escribe un número y pulsa Enter.".to_string(),
        "reputacion" | "gastar_reputacion" => {
            "Reputación: escribe un número y pulsa Enter.".to_string()
        }
        "agua_bendita" | "gastar_agua_bendita" => {
            "Agua Bendita: escribe la cantidad y pulsa Enter.".to_string()
        }
        "despejar" => "Despejar: escribe x,y y pulsa Enter.".to_string(),
        "equipo" => "Equipo: escribe id[,cantidad] (p. ej. sales_estimulantes) y pulsa Enter."
            .to_string(),
        _ => format!(
            "{}: escribe el valor y pulsa Enter.",
            effect_action_kind_label(kind)
        ),
    };
}

fn open_effect_condition_value_editor(
    ed: &mut EditorState,
    effect_index: usize,
    condition_index: usize,
) {
    let Some(condition) = ed
        .effects
        .get(effect_index)
        .and_then(|effect| effect.requires.get(condition_index))
        .cloned()
    else {
        return;
    };
    let kind = effect_condition_kind(&condition);
    let current = effect_condition_value_text(&condition);
    let title = format!("Valor de condición: {}", effect_condition_kind_label(kind));
    match kind {
        "llave" => open_selector(
            ed,
            title,
            effect_key_value_options(ed, &current),
            Some(&current),
            false,
            SelectorPurpose::EffectConditionValue {
                effect: effect_index,
                condition: condition_index,
            },
        ),
        "flag" | "no_flag" => open_selector(
            ed,
            title,
            effect_flag_value_options(ed, &current),
            Some(&current),
            false,
            SelectorPurpose::EffectConditionValue {
                effect: effect_index,
                condition: condition_index,
            },
        ),
        "enemigo" | "sin_enemigo" => open_selector(
            ed,
            title,
            effect_enemy_value_options(ed, &current),
            Some(&current),
            false,
            SelectorPurpose::EffectConditionValue {
                effect: effect_index,
                condition: condition_index,
            },
        ),
        _ if effect_condition_needs_value(kind) => {
            start_effect_condition_text_edit(ed, effect_index, condition_index, kind, current)
        }
        _ => {
            ed.status = "Esta condición no necesita valor.".to_string();
        }
    }
}

const SPAWN_EDIT_MAX: u32 = 20;

/// Etiqueta legible de una raza de monstruo (acepta tanto el nombre visible
/// como la raza interna o alias normalizados).
fn spawn_race_label(race: &str) -> String {
    let key = crate::entity::enemy::normalize_race(race);
    MONSTER_RACES
        .iter()
        .find(|(label, internal)| {
            crate::entity::enemy::normalize_race(label) == key
                || crate::entity::enemy::normalize_race(internal) == key
        })
        .map(|(label, _)| (*label).to_string())
        .unwrap_or_else(|| race.to_string())
}

fn spawn_race_selector_value(race: &str) -> String {
    let key = crate::entity::enemy::normalize_race(race);
    MONSTER_RACES
        .iter()
        .find(|(label, internal)| {
            crate::entity::enemy::normalize_race(label) == key
                || crate::entity::enemy::normalize_race(internal) == key
        })
        .map(|(_, internal)| (*internal).to_string())
        .unwrap_or_else(|| race.to_string())
}

fn spawn_race_options() -> Vec<SelectorOption> {
    MONSTER_RACES
        .iter()
        .map(|(label, race)| SelectorOption {
            value: (*race).to_string(),
            label: if label.eq_ignore_ascii_case(race) {
                (*label).to_string()
            } else {
                format!("{label} ({race})")
            },
        })
        .collect()
}

fn start_spawn_edit(ed: &mut EditorState, effect_index: usize, action_index: Option<usize>) {
    if ed.effects.get(effect_index).is_none() {
        return;
    }
    ed.ensure_room_grid();
    let id = ed.effects[effect_index].id.clone();
    let action_index = action_index.filter(|idx| *idx < ed.effects[effect_index].actions.len());
    let (groups, placements) =
        match action_index.and_then(|idx| ed.effects[effect_index].actions.get(idx).cloned()) {
            Some(EffectAction::Spawn { race, x, y, room }) => (
                vec![SpawnGroup {
                    race: race.clone(),
                    count: 1,
                }],
                vec![SpawnPlacement { race, x, y, room }],
            ),
            _ => (
                vec![SpawnGroup {
                    race: "Goblin".to_string(),
                    count: 1,
                }],
                Vec::new(),
            ),
        };
    let is_editing = action_index.is_some();
    let total = groups.iter().map(|g| g.count).sum::<u32>();
    ed.spawn_edit = Some(SpawnEdit {
        effect_index,
        action_index,
        groups,
        active_group: 0,
        placements,
    });
    ed.effect_edit = None;
    ed.selector = None;
    ed.status = if is_editing {
        format!(
            "Editando invocación de '{id}': {} colocado(s) de {total}. Clic en el mapa para añadir · M tipo · T añadir tipo · Enter confirma.",
            ed.spawn_edit
                .as_ref()
                .map(|s| s.placements.len())
                .unwrap_or(0)
        )
    } else {
        format!(
            "Invocar en '{id}': elige tipo y cantidad; clic en el mapa para colocar (0/{total}). T añade otro tipo · M cambia el actual · Enter confirma."
        )
    };
}

fn open_spawn_race_selector(ed: &mut EditorState) {
    let Some(spawn) = ed.spawn_edit.as_ref() else {
        return;
    };
    let Some(group) = spawn.active_group() else {
        return;
    };
    let current = spawn_race_selector_value(&group.race);
    open_selector(
        ed,
        "Tipo de monstruo de la invocación",
        spawn_race_options(),
        Some(&current),
        false,
        SelectorPurpose::SpawnRace,
    );
}

fn open_spawn_add_race_selector(ed: &mut EditorState) {
    let Some(spawn) = ed.spawn_edit.as_ref() else {
        return;
    };
    let options: Vec<SelectorOption> = spawn_race_options()
        .into_iter()
        .filter(|opt| {
            !spawn
                .groups
                .iter()
                .any(|g| g.race.eq_ignore_ascii_case(&opt.value))
        })
        .collect();
    if options.is_empty() {
        ed.status = "Ya has añadido todos los tipos de monstruo disponibles.".to_string();
        return;
    }
    open_selector(
        ed,
        "Añadir otro tipo de monstruo a la invocación",
        options,
        None,
        false,
        SelectorPurpose::SpawnAddRace,
    );
}

fn open_spawn_count_selector(ed: &mut EditorState) {
    let Some(spawn) = ed.spawn_edit.as_ref() else {
        return;
    };
    let Some(group) = spawn.active_group() else {
        return;
    };
    let current = group.count.to_string();
    let label = spawn_race_label(&group.race);
    let options = (1..=SPAWN_EDIT_MAX)
        .map(|n| SelectorOption {
            value: n.to_string(),
            label: if n == 1 {
                "1 monstruo".to_string()
            } else {
                format!("{n} monstruos")
            },
        })
        .collect();
    open_selector(
        ed,
        format!("Cantidad de {label} a invocar"),
        options,
        Some(&current),
        false,
        SelectorPurpose::SpawnCount,
    );
}

/// ¿Se puede colocar una invocación en esta casilla? Debe estar dentro del
/// mapa y no ser muro ni bloqueo (igual que valida el formato de mapas).
fn spawn_cell_valid(ed: &EditorState, x: i32, y: i32) -> bool {
    ed.idx(x, y).is_some() && !matches!(ed.tile_at(x, y), Tile::Wall | Tile::Blocked)
}

fn adjust_spawn_count(ed: &mut EditorState, delta: i32) {
    let Some(spawn) = ed.spawn_edit.as_mut() else {
        return;
    };
    let Some(group) = spawn.active_group_mut() else {
        return;
    };
    let count = (group.count as i32 + delta).clamp(1, SPAWN_EDIT_MAX as i32) as u32;
    group.count = count;
    let race = group.race.clone();
    let placed = spawn.placed_for_race(&race);
    if placed > count as usize {
        let mut to_remove = placed - count as usize;
        let mut i = spawn.placements.len();
        while i > 0 && to_remove > 0 {
            i -= 1;
            if spawn.placements[i].race.eq_ignore_ascii_case(&race) {
                spawn.placements.remove(i);
                to_remove -= 1;
            }
        }
    }
    let label = spawn_race_label(&race);
    ed.status = format!(
        "{label}: cantidad {count}. Colocados {}/{}.",
        ed.spawn_edit
            .as_ref()
            .map(|s| s.placed_for_race(&race))
            .unwrap_or(0),
        count
    );
}

fn remove_last_spawn_placement(ed: &mut EditorState) {
    let Some(spawn) = ed.spawn_edit.as_mut() else {
        return;
    };
    let Some(removed) = spawn.placements.pop() else {
        ed.status = "No hay ningún monstruo colocado que quitar.".to_string();
        return;
    };
    if let Some(index) = spawn
        .groups
        .iter()
        .position(|g| g.race.eq_ignore_ascii_case(&removed.race))
    {
        spawn.active_group = index;
    }
    let group_text = spawn
        .active_group()
        .map(|g| {
            format!(
                "{}: {}/{}",
                spawn_race_label(&g.race),
                spawn.placed_for_race(&g.race),
                g.count
            )
        })
        .unwrap_or_default();
    ed.status = format!(
        "Quitado {} de ({},{}). {}.",
        spawn_race_label(&removed.race),
        removed.x,
        removed.y,
        group_text
    );
}

fn place_spawn_at(ed: &mut EditorState, x: i32, y: i32) {
    if ed.spawn_edit.is_none() {
        return;
    }
    ed.ensure_room_grid();
    if !spawn_cell_valid(ed, x, y) {
        ed.status = format!("No se puede invocar en ({x},{y}): es un muro o un bloqueo.");
        return;
    }
    let room = ed.room_id_at(x, y);
    let Some(spawn) = ed.spawn_edit.as_mut() else {
        return;
    };
    if spawn.placements.iter().any(|p| p.x == x && p.y == y) {
        ed.status = format!("Ya hay un monstruo asignado a ({x},{y}). Elige otra casilla.");
        return;
    }
    let start = spawn.active_group.min(spawn.groups.len().saturating_sub(1));
    let Some(group_idx) = spawn.next_group_with_room(start) else {
        let total = spawn.total_target();
        ed.status = format!(
            "Ya has colocado {total} monstruo(s) (todos los tipos). Añade otro tipo o pulsa Enter para confirmar."
        );
        return;
    };
    spawn.active_group = group_idx;
    let race = spawn.groups[group_idx].race.clone();
    let label = spawn_race_label(&race);
    spawn.placements.push(SpawnPlacement { race, x, y, room });
    let total_target = spawn.total_target();
    let active_now = spawn.groups[group_idx].count;
    let placed_race = spawn.placed_for_race(&spawn.groups[group_idx].race);
    let group_done = placed_race >= active_now as usize;
    let next = if group_done {
        spawn.next_group_with_room(group_idx + 1)
    } else {
        None
    };
    let next_text = next
        .and_then(|i| spawn.groups.get(i))
        .map(|g| {
            format!(
                " Siguiente tipo: {} ({}/{}).",
                spawn_race_label(&g.race),
                spawn.placed_for_race(&g.race),
                g.count
            )
        })
        .unwrap_or_default();
    if let Some(i) = next {
        spawn.active_group = i;
    }
    let placed_total = spawn.placements.len();
    ed.status = if placed_total >= total_target as usize {
        format!(
            "Colocado {label} en ({x},{y}) [sala {room}] · {placed_total}/{total_target} · ¡Todos colocados! Enter para confirmar."
        )
    } else {
        format!(
            "Colocado {label} en ({x},{y}) [sala {room}] · {placed_total}/{total_target}.{next_text} Sigue colocando."
        )
    };
}

fn commit_spawn_edit(ed: &mut EditorState) -> bool {
    let Some(spawn) = ed.spawn_edit.clone() else {
        return true;
    };
    if spawn.placements.is_empty() {
        ed.status =
            "Haz clic en el mapa para colocar al menos un monstruo (o pulsa Esc para cancelar)."
                .to_string();
        return false;
    }
    if ed.effects.get(spawn.effect_index).is_none() {
        ed.spawn_edit = None;
        ed.status = "El efecto ya no existe.".to_string();
        return false;
    }
    let actions: Vec<EffectAction> = spawn
        .placements
        .iter()
        .map(|p| EffectAction::Spawn {
            race: p.race.clone(),
            x: p.x,
            y: p.y,
            room: p.room,
        })
        .collect();
    let replace_at = spawn.action_index.filter(|idx| {
        ed.effects
            .get(spawn.effect_index)
            .is_some_and(|effect| *idx < effect.actions.len())
    });
    ed.push_history();
    let effect = &mut ed.effects[spawn.effect_index];
    match replace_at {
        Some(idx) => {
            effect.actions.splice(idx..=idx, actions);
        }
        None => {
            effect.actions.extend(actions);
        }
    }
    ed.effect_act_scroll = usize::MAX;
    ed.effect_edit = None;
    ed.spawn_edit = None;
    let summary = spawn
        .placements
        .iter()
        .take(4)
        .map(|p| format!("{} ({},{})", spawn_race_label(&p.race), p.x, p.y))
        .collect::<Vec<_>>()
        .join(", ");
    let extra = if spawn.placements.len() > 4 {
        format!(" … +{}", spawn.placements.len() - 4)
    } else {
        String::new()
    };
    ed.status = format!(
        "Invocación guardada: {} monstruo(s) · {summary}{extra}.",
        spawn.placements.len()
    );
    true
}

fn cancel_spawn_edit(ed: &mut EditorState) {
    ed.spawn_edit = None;
    ed.status = "Edición de invocación cancelada.".to_string();
}

fn open_effect_action_value_editor(ed: &mut EditorState, effect_index: usize, action_index: usize) {
    let Some(action) = ed
        .effects
        .get(effect_index)
        .and_then(|effect| effect.actions.get(action_index))
        .cloned()
    else {
        return;
    };
    let kind = effect_action_kind(&action);
    let current = effect_action_value_text(&action);
    let title = format!("Valor de acción: {}", effect_action_kind_label(kind));
    match kind {
        "flag" | "quitar_flag" => open_selector(
            ed,
            title,
            effect_flag_value_options(ed, &current),
            Some(&current),
            false,
            SelectorPurpose::EffectActionValue {
                effect: effect_index,
                action: action_index,
            },
        ),
        "llave" => open_selector(
            ed,
            title,
            effect_key_value_options(ed, &current),
            Some(&current),
            false,
            SelectorPurpose::EffectActionValue {
                effect: effect_index,
                action: action_index,
            },
        ),
        "artefacto" => open_selector(
            ed,
            title,
            effect_artifact_value_options(&current),
            Some(&current),
            false,
            SelectorPurpose::EffectActionValue {
                effect: effect_index,
                action: action_index,
            },
        ),
        "despertar" => open_selector(
            ed,
            title,
            effect_enemy_value_options(ed, &current),
            Some(&current),
            false,
            SelectorPurpose::EffectActionValue {
                effect: effect_index,
                action: action_index,
            },
        ),
        "spawn" => {
            start_spawn_edit(ed, effect_index, Some(action_index));
        }
        "abrir" | "teleport" | "despejar" | "revelar" | "paso" => {
            start_effect_action_cell_pick(ed, effect_index, action_index);
        }
        "objetivo" => {
            ed.status = "La acción «Marcar objetivo» no necesita valor.".to_string();
        }
        _ if effect_action_needs_value(kind) => {
            start_effect_action_text_edit(ed, effect_index, action_index, kind, current)
        }
        _ => {}
    }
}

fn add_mission_effect(ed: &mut EditorState) {
    ed.push_history();
    let mut n = ed.effects.len() + 1;
    let id = loop {
        let candidate = format!("efecto_{n}");
        if !ed.effects.iter().any(|effect| effect.id == candidate) {
            break candidate;
        }
        n += 1;
    };
    ed.effects.push(MissionEffect {
        id: id.clone(),
        trigger: EffectTrigger::SearchTreasure,
        room: None,
        requires: Vec::new(),
        actions: vec![EffectAction::Message("Nuevo efecto de misión.".to_string())],
        repeat: false,
        trigger_cell: None,
        trigger_radius: 0,
    });
    ed.effect_index = ed.effects.len() - 1;
    ed.effect_darkness_selected = false;
    ed.effect_edit = None;
    ed.effect_cell_pick = None;
    ed.effect_darkness_selected = false;
    ed.darkness_area_pick = false;
    ed.effect_edit_hold = None;
    ed.effect_req_scroll = 0;
    ed.effect_act_scroll = 0;
    ed.spawn_edit = None;
    ed.status = format!("Efecto '{id}' añadido: edita sus datos en el panel inferior.");
}

fn delete_selected_effect(ed: &mut EditorState) {
    if ed.effects.is_empty() {
        return;
    }
    ed.effect_darkness_selected = false;
    let idx = ed.effect_index.min(ed.effects.len() - 1);
    ed.push_history();
    ed.effects.remove(idx);
    ed.effect_index = idx.min(ed.effects.len().saturating_sub(1));
    ed.effect_edit = None;
    ed.effect_cell_pick = None;
    ed.effect_edit_hold = None;
    ed.effect_req_scroll = 0;
    ed.effect_act_scroll = 0;
    ed.spawn_edit = None;
    ed.status = "Efecto borrado.".to_string();
}

fn remove_effect_condition(ed: &mut EditorState, effect_index: usize, condition_index: usize) {
    let Some(effect) = ed.effects.get(effect_index) else {
        return;
    };
    if condition_index >= effect.requires.len() {
        return;
    }
    ed.push_history();
    ed.effects[effect_index].requires.remove(condition_index);
    ed.effect_edit = None;
    ed.status = "Condición quitada.".to_string();
}

fn remove_effect_action(ed: &mut EditorState, effect_index: usize, action_index: usize) {
    let Some(effect) = ed.effects.get(effect_index) else {
        return;
    };
    if action_index >= effect.actions.len() {
        return;
    }
    ed.push_history();
    ed.effects[effect_index].actions.remove(action_index);
    ed.effect_edit = None;
    ed.status = "Acción quitada.".to_string();
}

fn toggle_effect_repeat(ed: &mut EditorState, effect_index: usize) {
    if ed.effects.get(effect_index).is_none() {
        return;
    }
    ed.push_history();
    ed.effects[effect_index].repeat = !ed.effects[effect_index].repeat;
    ed.status = if ed.effects[effect_index].repeat {
        "Efecto repetible activado.".to_string()
    } else {
        "Efecto repetible desactivado.".to_string()
    };
}

fn toggle_effect_objective(ed: &mut EditorState, effect_index: usize) {
    if ed.effects.get(effect_index).is_none() {
        return;
    }
    ed.push_history();
    let effect = &mut ed.effects[effect_index];
    if let Some(pos) = effect
        .actions
        .iter()
        .position(|action| matches!(action, EffectAction::MarkObjective))
    {
        effect.actions.remove(pos);
    } else {
        effect.actions.push(EffectAction::MarkObjective);
    }
}

fn effect_multi_add_options() -> Vec<SelectorOption> {
    [
        ("aviso_inicio", "Aviso al iniciar la misión"),
        ("aviso_sala", "Aviso al entrar en una sala"),
        ("llave_tesoro", "Dar llave al buscar tesoro"),
        ("objetivo_matar", "Marcar objetivo al matar a un enemigo"),
        ("flag_trampas", "Activar bandera al buscar trampas"),
        ("oro_sala", "Dar oro al entrar en una sala"),
    ]
    .into_iter()
    .map(|(value, label)| SelectorOption {
        value: value.to_string(),
        label: label.to_string(),
    })
    .collect()
}

fn open_effect_multi_add_selector(ed: &mut EditorState) {
    open_selector(
        ed,
        "Añadir varios efectos de misión",
        effect_multi_add_options(),
        None,
        true,
        SelectorPurpose::EffectMultiAdd,
    );
}

fn effect_from_template(ed: &EditorState, code: &str) -> Option<MissionEffect> {
    let first_room = ed
        .effective_room_ids()
        .iter()
        .flatten()
        .copied()
        .find(|room| *room > 0);
    let room = first_room.or(Some(1));
    match code {
        "aviso_inicio" => Some(MissionEffect {
            id: next_effect_id(ed, "aviso_inicio"),
            trigger: EffectTrigger::Start,
            room: None,
            requires: Vec::new(),
            actions: vec![EffectAction::Message("La misión comienza.".to_string())],
            repeat: false,
            trigger_cell: None,
            trigger_radius: 0,
        }),
        "aviso_sala" => Some(MissionEffect {
            id: next_effect_id(ed, "aviso_sala"),
            trigger: EffectTrigger::EnterRoom,
            room,
            requires: Vec::new(),
            actions: vec![EffectAction::Message(
                "Habéis entrado en una sala importante.".to_string(),
            )],
            repeat: false,
            trigger_cell: None,
            trigger_radius: 0,
        }),
        "llave_tesoro" => Some(MissionEffect {
            id: next_effect_id(ed, "dar_llave"),
            trigger: EffectTrigger::SearchTreasure,
            room,
            requires: Vec::new(),
            actions: vec![
                EffectAction::Message("¡Encontráis una llave!".to_string()),
                EffectAction::GiveKey("Llave de la misión".to_string()),
            ],
            repeat: false,
            trigger_cell: None,
            trigger_radius: 0,
        }),
        "objetivo_matar" => Some(MissionEffect {
            id: next_effect_id(ed, "objetivo_matar"),
            trigger: EffectTrigger::Kill,
            room: None,
            requires: vec![EffectCondition::EnemyName("Jefe".to_string())],
            actions: vec![
                EffectAction::Message("¡Habéis derrotado al enemigo!".to_string()),
                EffectAction::MarkObjective,
            ],
            repeat: false,
            trigger_cell: None,
            trigger_radius: 0,
        }),
        "flag_trampas" => Some(MissionEffect {
            id: next_effect_id(ed, "flag_trampas"),
            trigger: EffectTrigger::SearchTraps,
            room: None,
            requires: Vec::new(),
            actions: vec![EffectAction::SetFlag("flag_mision".to_string())],
            repeat: false,
            trigger_cell: None,
            trigger_radius: 0,
        }),
        "oro_sala" => Some(MissionEffect {
            id: next_effect_id(ed, "oro_sala"),
            trigger: EffectTrigger::EnterRoom,
            room,
            requires: Vec::new(),
            actions: vec![
                EffectAction::Message("¡Encontráis un pequeño tesoro!".to_string()),
                EffectAction::GiveGold(50),
            ],
            repeat: false,
            trigger_cell: None,
            trigger_radius: 0,
        }),
        _ => None,
    }
}

fn add_effects_from_templates(ed: &mut EditorState, codes: &[String]) {
    let mut created = Vec::new();
    for code in codes {
        if let Some(effect) = effect_from_template(ed, code) {
            created.push(effect);
        }
    }
    if created.is_empty() {
        ed.status = "No se seleccionó ningún efecto válido.".to_string();
        return;
    }
    ed.push_history();
    let count = created.len();
    let first_index = ed.effects.len();
    ed.effects.extend(created);
    ed.effect_index = first_index;
    ed.effect_edit = None;
    ed.effect_cell_pick = None;
    ed.effect_edit_hold = None;
    ed.effect_req_scroll = 0;
    ed.effect_act_scroll = 0;
    ed.status = format!("Añadidos {count} efecto(s) de misión.");
}

fn apply_effect_edit(ed: &mut EditorState, edit: &EffectEdit) -> Result<(), String> {
    let idx = edit.effect_index;
    if ed.effects.get(idx).is_none() {
        return Err("Efecto no encontrado.".to_string());
    }
    match edit.field {
        0 => {
            let text = edit.buffer.trim().to_string();
            if text.is_empty() {
                return Err("El id del efecto no puede estar vacío.".to_string());
            }
            if ed
                .effects
                .iter()
                .enumerate()
                .any(|(i, effect)| i != idx && effect.id == text)
            {
                return Err("Id de efecto duplicado.".to_string());
            }
            if ed.effects[idx].id == text {
                return Ok(());
            }
            ed.push_history();
            ed.effects[idx].id = text;
        }
        1 => {
            let text = edit.buffer.trim().to_string();
            ed.push_history();
            let effect = &mut ed.effects[idx];
            if let Some(EffectAction::Message(value)) = effect
                .actions
                .iter_mut()
                .find(|action| matches!(action, EffectAction::Message(_)))
            {
                *value = text;
            } else {
                effect.actions.push(EffectAction::Message(text));
            }
        }
        2 => {
            let cond_idx = edit.target_index;
            let Some(current) = ed.effects[idx].requires.get(cond_idx).cloned() else {
                return Err("Condición no encontrada.".to_string());
            };
            let kind = effect_condition_kind(&current);
            let updated = effect_condition_parse(kind, &edit.buffer)?;
            if updated == current {
                return Ok(());
            }
            ed.push_history();
            ed.effects[idx].requires[cond_idx] = updated;
        }
        3 => {
            let action_idx = edit.target_index;
            let Some(current) = ed.effects[idx].actions.get(action_idx).cloned() else {
                return Err("Acción no encontrada.".to_string());
            };
            let kind = effect_action_kind(&current);
            let updated = effect_action_parse(kind, &edit.buffer)?;
            if updated == current {
                return Ok(());
            }
            ed.push_history();
            ed.effects[idx].actions[action_idx] = updated;
        }
        4 => {
            let parts: Vec<&str> = edit.buffer.trim().split([',', ':', '/']).collect();
            if parts.len() != 2 {
                return Err("Casilla inválida: escribe x,y (por ejemplo 12,7).".to_string());
            }
            let x: i32 = parts[0]
                .trim()
                .parse()
                .map_err(|_| "Coordenada x inválida.".to_string())?;
            let y: i32 = parts[1]
                .trim()
                .parse()
                .map_err(|_| "Coordenada y inválida.".to_string())?;
            set_effect_cell(ed, idx, x, y)?;
        }
        5 => {
            let radius: u32 =
                edit.buffer.trim().parse().map_err(|_| {
                    "Radio inválido: escribe un número entero mayor que 0.".to_string()
                })?;
            if radius == 0 {
                return Err("El radio debe ser al menos 1.".to_string());
            }
            if ed.effects[idx].trigger_radius == radius {
                return Ok(());
            }
            ed.push_history();
            ed.effects[idx].trigger_radius = radius;
        }
        _ => {}
    }
    Ok(())
}

fn effect_edit_label(effect: &MissionEffect, edit: &EffectEdit) -> String {
    match edit.field {
        0 => format!("Id del efecto (actual: {})", effect.id),
        1 => "Mensaje principal del efecto".to_string(),
        2 => effect
            .requires
            .get(edit.target_index)
            .map(|condition| {
                format!(
                    "Condición #{} ({})",
                    edit.target_index + 1,
                    effect_condition_kind_label(effect_condition_kind(condition))
                )
            })
            .unwrap_or_else(|| "Condición".to_string()),
        3 => effect
            .actions
            .get(edit.target_index)
            .map(|action| {
                format!(
                    "Acción #{} ({})",
                    edit.target_index + 1,
                    effect_action_kind_label(effect_action_kind(action))
                )
            })
            .unwrap_or_else(|| "Acción".to_string()),
        4 => "Casilla del disparador (x,y)".to_string(),
        5 => "Radio en casillas del disparador".to_string(),
        _ => "Efecto".to_string(),
    }
}

fn effect_first_message(effect: &MissionEffect) -> String {
    effect
        .actions
        .iter()
        .find_map(|action| match action {
            EffectAction::Message(message) => Some(message.clone()),
            _ => None,
        })
        .unwrap_or_default()
}

fn effect_card_summary(effect: &MissionEffect) -> String {
    let room = effect
        .room
        .map(|room| format!("sala {room}"))
        .unwrap_or_else(|| "sin sala".to_string());
    format!(
        "{} · {room} · {} req · {} acc{}",
        effect_trigger_label(effect.trigger),
        effect.requires.len(),
        effect.actions.len(),
        if effect.repeat { " · repite" } else { "" }
    )
}

const EFFECT_CARD_H: f32 = 50.0;
const EFFECT_CARD_GAP: f32 = 6.0;
const EFFECT_ROW_H: f32 = 21.0;
const EFFECT_ROW_GAP: f32 = 3.0;

fn effect_toolbar_rects(body: Rect) -> [Rect; 3] {
    use macroquad::prelude::*;
    let gap = 6.0;
    let w = ((body.w - gap * 2.0) / 3.0).max(70.0);
    let y = body.y + 50.0;
    std::array::from_fn(|i| Rect::new(body.x + i as f32 * (w + gap), y, w, 32.0))
}

fn effect_darkness_detail_rects(detail: Rect) -> (Rect, Rect) {
    use macroquad::prelude::*;
    let x = detail.x + 8.0;
    let w = detail.w - 16.0;
    let radius = Rect::new(x, detail.y + 112.0, w, 36.0);
    let scope = Rect::new(x, detail.y + 158.0, w, 36.0);
    (radius, scope)
}

fn effect_darkness_scope_label(ed: &EditorState) -> String {
    if !ed.darkness_areas.is_empty() {
        return format!("{} área(s) elegida(s) en el mapa", ed.darkness_areas.len());
    }
    if !ed.darkness_rooms.is_empty() {
        "Salas/pasillos concretos".to_string()
    } else {
        match ed.darkness_scope {
            crate::map::DarknessScope::All => "Salas y pasillos",
            crate::map::DarknessScope::Rooms => "Solo salas",
            crate::map::DarknessScope::Corridors => "Solo pasillos",
        }
        .to_string()
    }
}

fn effect_darkness_summary(ed: &EditorState) -> String {
    match ed.darkness_radius {
        Some(radius) => format!("{radius} casilla(s) · {}", effect_darkness_scope_label(ed)),
        None => "Sin niebla (desactivada)".to_string(),
    }
}

fn effect_detail_height(body: Rect) -> f32 {
    let max = (body.h - 146.0).max(250.0);
    (body.h * 0.60).clamp(250.0, 350.0).min(max)
}

fn effect_list_rect(body: Rect, has_selected: bool) -> Rect {
    use macroquad::prelude::*;
    let top = body.y + 90.0;
    let bottom = if has_selected {
        body.y + body.h - effect_detail_height(body) - 8.0
    } else {
        body.y + body.h
    };
    Rect::new(body.x, top, body.w, (bottom - top).max(44.0))
}

fn effect_detail_rect(body: Rect) -> Rect {
    use macroquad::prelude::*;
    let h = effect_detail_height(body);
    Rect::new(body.x, body.y + body.h - h, body.w, h)
}

fn effect_list_visible(ed: &EditorState, list: Rect) -> (usize, usize) {
    let row_step = EFFECT_CARD_H + EFFECT_CARD_GAP;
    let rows = (((list.h + EFFECT_CARD_GAP) / row_step).floor() as usize).max(1);
    let total = ed.effects.len() + 1;
    let selected = if ed.effect_darkness_selected {
        0
    } else {
        ed.effect_index.min(ed.effects.len().saturating_sub(1)) + 1
    };
    if total <= rows {
        return (0, rows.min(total));
    }
    let max_scroll = total - rows;
    let mut start = selected
        .saturating_sub(rows.saturating_sub(1))
        .min(max_scroll);
    if selected < start {
        start = selected;
    }
    (start, rows.min(total.saturating_sub(start)))
}

fn effect_list_card_rect(list: Rect, row: usize) -> Rect {
    use macroquad::prelude::*;
    Rect::new(
        list.x,
        list.y + row as f32 * (EFFECT_CARD_H + EFFECT_CARD_GAP),
        list.w,
        EFFECT_CARD_H,
    )
}

fn effect_field_rects(detail: Rect) -> (Rect, Rect, Rect, Rect) {
    use macroquad::prelude::*;
    let x = detail.x + 8.0;
    let w = detail.w - 16.0;
    let gap = 8.0;
    let half = ((w - gap) / 2.0).max(60.0);
    let id = Rect::new(x, detail.y + 32.0, w, 30.0);
    let trigger = Rect::new(x, detail.y + 66.0, half, 30.0);
    let room = Rect::new(x + half + gap, detail.y + 66.0, w - half - gap, 30.0);
    let repeat = Rect::new(x, detail.y + 100.0, w, 24.0);
    (id, trigger, room, repeat)
}

fn effect_cell_rects(detail: Rect) -> (Rect, Rect) {
    use macroquad::prelude::*;
    let x = detail.x + 8.0;
    let w = detail.w - 16.0;
    let gap = 8.0;
    let half = ((w - gap) / 2.0).max(60.0);
    let cell = Rect::new(x, detail.y + 132.0, half, 30.0);
    let radius = Rect::new(x + half + gap, detail.y + 132.0, w - half - gap, 30.0);
    (cell, radius)
}

fn effect_section_rects(detail: Rect) -> (Rect, Rect) {
    use macroquad::prelude::*;
    let x = detail.x + 8.0;
    let w = detail.w - 16.0;
    let gap = 8.0;
    let half = ((w - gap) / 2.0).max(60.0);
    let y = detail.y + 170.0;
    let h = (detail.y + detail.h - 22.0 - y).max(48.0);
    (
        Rect::new(x, y, half, h),
        Rect::new(x + half + gap, y, w - half - gap, h),
    )
}

fn effect_section_add_rect(section: Rect) -> Rect {
    use macroquad::prelude::*;
    Rect::new(section.x, section.y + 18.0, section.w, 24.0)
}

fn effect_section_list_rect(section: Rect) -> Rect {
    use macroquad::prelude::*;
    Rect::new(
        section.x,
        section.y + 46.0,
        section.w,
        (section.h - 46.0).max(24.0),
    )
}

fn effect_section_visible_rows(list: Rect) -> usize {
    let step = EFFECT_ROW_H + EFFECT_ROW_GAP;
    (((list.h + EFFECT_ROW_GAP) / step).floor() as usize).max(1)
}

fn effect_section_row_rect(list: Rect, row: usize) -> Rect {
    use macroquad::prelude::*;
    Rect::new(
        list.x,
        list.y + row as f32 * (EFFECT_ROW_H + EFFECT_ROW_GAP),
        list.w,
        EFFECT_ROW_H,
    )
}

fn effect_row_remove_rect(row: Rect) -> Rect {
    use macroquad::prelude::*;
    Rect::new(row.x + row.w - 22.0, row.y, 22.0, row.h)
}

fn effect_row_main_rect(row: Rect) -> Rect {
    use macroquad::prelude::*;
    Rect::new(row.x, row.y, (row.w - 24.0).max(20.0), row.h)
}

fn effect_section_start(scroll: usize, total: usize, visible: usize) -> usize {
    scroll.min(total.saturating_sub(visible))
}

#[allow(clippy::too_many_arguments)]
fn draw_effect_field_box(
    rect: Rect,
    label: &str,
    value: &str,
    badge: &str,
    editing: bool,
    disabled: bool,
    hover: bool,
    mp: Vec2,
) {
    use macroquad::prelude::*;
    let hovered = hover && point_in_rect(rect, mp) && !disabled;
    draw_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        if editing {
            Color::new(0.20, 0.16, 0.10, 1.0)
        } else if hovered {
            crate::gfx::theme::active().panel_hi
        } else {
            Color::new(0.10, 0.09, 0.15, 1.0)
        },
    );
    draw_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        if editing { 2.0 } else { 1.0 },
        if editing {
            crate::gfx::theme::active().gold
        } else if hovered {
            Color::new(0.65, 0.58, 0.45, 1.0)
        } else {
            crate::gfx::theme::active().bronze
        },
    );
    crate::gfx::menu::text(
        label,
        rect.x + 8.0,
        rect.y + 11.0,
        8.5,
        if disabled {
            Color::new(0.45, 0.43, 0.50, 1.0)
        } else {
            crate::gfx::theme::active().text_muted
        },
    );
    let value_width = if badge.is_empty() {
        rect.w - 16.0
    } else {
        rect.w - 38.0
    };
    let value = crate::gfx::menu::ellipsis(value, value_width.max(20.0), 11);
    crate::gfx::menu::text(
        &value,
        rect.x + 8.0,
        rect.y + rect.h - 5.0,
        11.0,
        if disabled {
            Color::new(0.45, 0.43, 0.50, 1.0)
        } else if editing {
            crate::gfx::theme::active().gold
        } else {
            WHITE
        },
    );
    if !badge.is_empty() {
        let badge_rect = Rect::new(rect.x + rect.w - 25.0, rect.y + 6.0, 19.0, 18.0);
        draw_rectangle(
            badge_rect.x,
            badge_rect.y,
            badge_rect.w,
            badge_rect.h,
            Color::new(0.06, 0.05, 0.09, 0.95),
        );
        draw_rectangle_lines(
            badge_rect.x,
            badge_rect.y,
            badge_rect.w,
            badge_rect.h,
            1.0,
            crate::gfx::theme::active().bronze,
        );
        crate::gfx::menu::text_centered(
            badge,
            badge_rect.x + badge_rect.w / 2.0,
            badge_rect.y + 13.0,
            9.0,
            crate::gfx::theme::active().text_muted,
        );
    }
}

struct SpawnEditorRects {
    monster: Rect,
    minus: Rect,
    count: Rect,
    plus: Rect,
    undo: Rect,
    add_type: Rect,
    list: Rect,
    confirm: Rect,
    cancel: Rect,
}

fn spawn_editor_rects(body: Rect) -> SpawnEditorRects {
    use macroquad::prelude::*;
    let monster = Rect::new(body.x, body.y + 72.0, body.w, 40.0);
    let controls_y = body.y + 122.0;
    let minus = Rect::new(body.x, controls_y, 34.0, 30.0);
    let count = Rect::new(body.x + 38.0, controls_y, 62.0, 30.0);
    let plus = Rect::new(body.x + 104.0, controls_y, 34.0, 30.0);
    let undo = Rect::new(body.x + 144.0, controls_y, (body.w - 144.0).max(60.0), 30.0);
    let add_type = Rect::new(body.x, controls_y + 36.0, body.w, 28.0);
    let confirm = Rect::new(body.x, body.y + body.h - 38.0, (body.w - 8.0) / 2.0, 32.0);
    let cancel = Rect::new(
        body.x + (body.w + 8.0) / 2.0,
        body.y + body.h - 38.0,
        (body.w - 8.0) / 2.0,
        32.0,
    );
    let list_y = add_type.y + add_type.h + 20.0;
    let list = Rect::new(
        body.x,
        list_y,
        body.w,
        (confirm.y - 10.0 - list_y).max(24.0),
    );
    SpawnEditorRects {
        monster,
        minus,
        count,
        plus,
        undo,
        add_type,
        list,
        confirm,
        cancel,
    }
}

fn spawn_group_row_rect(list: Rect, index: usize) -> Rect {
    use macroquad::prelude::*;
    Rect::new(
        list.x + 2.0,
        list.y + 2.0 + index as f32 * 26.0,
        (list.w - 4.0).max(20.0),
        24.0,
    )
}

fn draw_spawn_editor_body(ed: &EditorState, assets: &Assets, body: Rect) {
    use macroquad::prelude::*;
    let mp = vec2(mouse_position().0, mouse_position().1);
    let Some(spawn) = ed.spawn_edit.as_ref() else {
        return;
    };
    let effect_id = ed
        .effects
        .get(spawn.effect_index)
        .map(|effect| effect.id.as_str())
        .unwrap_or("?");
    let active = spawn.active_group().cloned().unwrap_or_else(|| SpawnGroup {
        race: "Goblin".to_string(),
        count: 1,
    });
    let label = spawn_race_label(&active.race);
    let active_count = active.count;
    let total_target = spawn.total_target();
    let total_placed = spawn.placements.len();
    crate::gfx::menu::text(
        "INVOCAR MONSTRUOS EN EL MAPA",
        body.x,
        body.y + 18.0,
        16.0,
        crate::gfx::theme::active().gold,
    );
    let help = format!(
        "Efecto '{effect_id}'. Añade varios tipos con su cantidad (T) y colócalos con clic en el mapa; al completar un tipo pasa al siguiente. Cada casilla guarda su sala."
    );
    let mut y = body.y + 36.0;
    for line in crate::gfx::menu::wrap_all(&help, body.w, 11) {
        if y > body.y + 68.0 {
            break;
        }
        crate::gfx::menu::text(
            &line,
            body.x,
            y,
            10.5,
            crate::gfx::theme::active().text_muted,
        );
        y += 13.0;
    }
    let rects = spawn_editor_rects(body);

    // Tipo activo (clic o M para cambiarlo).
    let monster_hover = point_in_rect(rects.monster, mp);
    draw_rectangle(
        rects.monster.x,
        rects.monster.y,
        rects.monster.w,
        rects.monster.h,
        if monster_hover {
            crate::gfx::theme::active().panel_hi
        } else {
            Color::new(0.10, 0.09, 0.15, 1.0)
        },
    );
    draw_rectangle_lines(
        rects.monster.x,
        rects.monster.y,
        rects.monster.w,
        rects.monster.h,
        if monster_hover { 2.0 } else { 1.0 },
        if monster_hover {
            crate::gfx::theme::active().gold
        } else {
            crate::gfx::theme::active().bronze
        },
    );
    if let Some(path) = monster_palette_image(&active.race) {
        crate::gfx::assets::draw_furniture_oriented(
            assets,
            path,
            rects.monster.x + 4.0,
            rects.monster.y + 4.0,
            32.0,
            32.0,
            0,
            WHITE,
        );
    }
    crate::gfx::menu::text(
        &format!(
            "Tipo activo {} de {} (clic / M)",
            spawn.active_group + 1,
            spawn.groups.len()
        ),
        rects.monster.x + 44.0,
        rects.monster.y + 13.0,
        9.0,
        crate::gfx::theme::active().text_muted,
    );
    crate::gfx::menu::text(
        &format!("{}  ·  interno: {}", label, active.race),
        rects.monster.x + 44.0,
        rects.monster.y + 31.0,
        12.0,
        if monster_hover {
            crate::gfx::theme::active().gold
        } else {
            WHITE
        },
    );

    // Cantidad del tipo activo: − / selector / +.
    for (rect, symbol, hover) in [
        (rects.minus, "−", point_in_rect(rects.minus, mp)),
        (rects.count, "", point_in_rect(rects.count, mp)),
        (rects.plus, "+", point_in_rect(rects.plus, mp)),
    ] {
        draw_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if hover {
                crate::gfx::theme::active().panel_hi
            } else {
                Color::new(0.10, 0.09, 0.15, 1.0)
            },
        );
        draw_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if hover { 2.0 } else { 1.0 },
            if hover {
                crate::gfx::theme::active().gold
            } else {
                crate::gfx::theme::active().bronze
            },
        );
        if symbol.is_empty() {
            crate::gfx::menu::text(
                "Cantidad",
                rect.x + 6.0,
                rect.y + 12.0,
                8.5,
                crate::gfx::theme::active().text_muted,
            );
            crate::gfx::menu::text_centered(
                &active_count.to_string(),
                rect.x + rect.w / 2.0,
                rect.y + 26.0,
                14.0,
                if hover {
                    crate::gfx::theme::active().gold
                } else {
                    WHITE
                },
            );
        } else {
            crate::gfx::menu::text_centered(
                symbol,
                rect.x + rect.w / 2.0,
                rect.y + 21.0,
                20.0,
                if hover {
                    crate::gfx::theme::active().gold
                } else {
                    WHITE
                },
            );
        }
    }
    let undo_hover = point_in_rect(rects.undo, mp);
    let can_undo = !spawn.placements.is_empty();
    draw_rectangle(
        rects.undo.x,
        rects.undo.y,
        rects.undo.w,
        rects.undo.h,
        if undo_hover && can_undo {
            crate::gfx::theme::active().panel_hi
        } else {
            Color::new(0.10, 0.09, 0.15, 1.0)
        },
    );
    draw_rectangle_lines(
        rects.undo.x,
        rects.undo.y,
        rects.undo.w,
        rects.undo.h,
        if undo_hover && can_undo { 2.0 } else { 1.0 },
        if undo_hover && can_undo {
            crate::gfx::theme::active().gold
        } else {
            crate::gfx::theme::active().bronze
        },
    );
    crate::gfx::menu::text_centered(
        "Quitar último",
        rects.undo.x + rects.undo.w / 2.0,
        rects.undo.y + 19.0,
        10.5,
        if can_undo {
            WHITE
        } else {
            crate::gfx::theme::active().text_muted
        },
    );

    // Botón para añadir otro tipo.
    let add_hover = point_in_rect(rects.add_type, mp);
    draw_rectangle(
        rects.add_type.x,
        rects.add_type.y,
        rects.add_type.w,
        rects.add_type.h,
        if add_hover {
            Color::new(0.27, 0.22, 0.15, 1.0)
        } else {
            Color::new(0.13, 0.11, 0.16, 1.0)
        },
    );
    draw_rectangle_lines(
        rects.add_type.x,
        rects.add_type.y,
        rects.add_type.w,
        rects.add_type.h,
        if add_hover { 2.0 } else { 1.0 },
        if add_hover {
            crate::gfx::theme::active().gold
        } else {
            crate::gfx::theme::active().bronze
        },
    );
    crate::gfx::menu::text_centered(
        "T · Añadir otro tipo de monstruo",
        rects.add_type.x + rects.add_type.w / 2.0,
        rects.add_type.y + 19.0,
        11.0,
        if add_hover {
            crate::gfx::theme::active().gold
        } else {
            WHITE
        },
    );

    // Lista de tipos a invocar.
    crate::gfx::menu::text(
        &format!(
            "TIPOS A INVOCAR ({} tipos · {}/{} colocados)",
            spawn.groups.len(),
            total_placed,
            total_target
        ),
        body.x,
        rects.list.y - 7.0,
        11.0,
        crate::gfx::theme::active().gold,
    );
    draw_rectangle(
        rects.list.x,
        rects.list.y,
        rects.list.w,
        rects.list.h,
        Color::new(0.055, 0.048, 0.082, 0.85),
    );
    draw_rectangle_lines(
        rects.list.x,
        rects.list.y,
        rects.list.w,
        rects.list.h,
        1.0,
        crate::gfx::theme::active().bronze,
    );
    let max_rows = (((rects.list.h - 4.0) / 26.0).floor() as usize).max(1);
    for (i, group) in spawn.groups.iter().enumerate().take(max_rows) {
        let row = spawn_group_row_rect(rects.list, i);
        let active_row = i == spawn.active_group;
        let hover = point_in_rect(row, mp);
        draw_rectangle(
            row.x,
            row.y,
            row.w,
            row.h,
            if active_row {
                Color::new(0.22, 0.18, 0.12, 1.0)
            } else if hover {
                crate::gfx::theme::active().panel_hi
            } else {
                Color::new(0.085, 0.075, 0.125, 1.0)
            },
        );
        draw_rectangle_lines(
            row.x,
            row.y,
            row.w,
            row.h,
            if active_row { 2.0 } else { 1.0 },
            if active_row {
                crate::gfx::theme::active().gold
            } else {
                crate::gfx::theme::active().bronze
            },
        );
        let placed = spawn.placed_for_race(&group.race);
        let race_label = spawn_race_label(&group.race);
        let line = format!(
            "{} {}. {}  x{}  · {}/{} colocados",
            if active_row { ">" } else { " " },
            i + 1,
            race_label,
            group.count,
            placed,
            group.count
        );
        let line = crate::gfx::menu::ellipsis(&line, row.w - 12.0, 11);
        crate::gfx::menu::text(
            &line,
            row.x + 6.0,
            row.y + 16.0,
            11.0,
            if active_row {
                WHITE
            } else {
                pal_gold_or_white(active_row)
            },
        );
    }
    if spawn.groups.len() > max_rows {
        crate::gfx::menu::text(
            &format!("… y {} tipo(s) más", spawn.groups.len() - max_rows),
            rects.list.x + 8.0,
            rects.list.y + rects.list.h - 4.0,
            9.5,
            crate::gfx::theme::active().text_muted,
        );
    }

    // Botones de confirmar / cancelar.
    for (rect, label, active_color) in [
        (
            rects.confirm,
            "Enter · Confirmar invocación",
            crate::gfx::theme::active().gold,
        ),
        (rects.cancel, "Esc · Cancelar", WHITE),
    ] {
        let hover = point_in_rect(rect, mp);
        draw_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if hover {
                Color::new(0.27, 0.22, 0.15, 1.0)
            } else if rect == rects.confirm {
                Color::new(0.20, 0.16, 0.10, 1.0)
            } else {
                Color::new(0.10, 0.09, 0.15, 1.0)
            },
        );
        draw_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if hover { 2.0 } else { 1.0 },
            if hover {
                crate::gfx::theme::active().gold
            } else {
                crate::gfx::theme::active().bronze
            },
        );
        let can_confirm = rect != rects.confirm || !spawn.placements.is_empty();
        crate::gfx::menu::text_centered(
            label,
            rect.x + rect.w / 2.0,
            rect.y + 21.0,
            11.0,
            if hover && can_confirm {
                active_color
            } else if can_confirm {
                WHITE
            } else {
                crate::gfx::theme::active().text_muted
            },
        );
    }
}

fn pal_gold_or_white(active: bool) -> Color {
    if active {
        crate::gfx::theme::active().gold
    } else {
        macroquad::prelude::WHITE
    }
}

fn effect_char_to_byte(text: &str, char_index: usize) -> usize {
    text.char_indices()
        .nth(char_index)
        .map(|(byte, _)| byte)
        .unwrap_or(text.len())
}

/// Texto con el cursor visible insertado en su posición actual.
fn effect_edit_display_with_cursor(buffer: &str, cursor: usize) -> String {
    let count = buffer.chars().count();
    let cursor = cursor.min(count);
    let mut out = String::with_capacity(buffer.len() + 1);
    for (i, ch) in buffer.chars().enumerate() {
        if i == cursor {
            out.push('_');
        }
        out.push(ch);
    }
    if cursor >= count {
        out.push('_');
    }
    out
}

fn effect_edit_insert_char(edit: &mut EffectEdit, ch: char, limit: usize) {
    let count = edit.buffer.chars().count();
    if count >= limit {
        return;
    }
    let cursor = edit.cursor.min(count);
    let byte = effect_char_to_byte(&edit.buffer, cursor);
    edit.buffer.insert(byte, ch);
    edit.cursor = cursor + 1;
}

fn effect_edit_backspace(edit: &mut EffectEdit) {
    let count = edit.buffer.chars().count();
    let cursor = edit.cursor.min(count);
    if cursor == 0 {
        edit.cursor = 0;
        return;
    }
    let start = effect_char_to_byte(&edit.buffer, cursor - 1);
    let end = effect_char_to_byte(&edit.buffer, cursor);
    edit.buffer.replace_range(start..end, "");
    edit.cursor = cursor - 1;
}

fn effect_edit_delete_forward(edit: &mut EffectEdit) {
    let count = edit.buffer.chars().count();
    let cursor = edit.cursor.min(count);
    if cursor >= count {
        edit.cursor = count;
        return;
    }
    let start = effect_char_to_byte(&edit.buffer, cursor);
    let end = effect_char_to_byte(&edit.buffer, cursor + 1);
    edit.buffer.replace_range(start..end, "");
}

fn effect_edit_char_limit(field: u8) -> usize {
    match field {
        0 => 48,
        1 => 240,
        // Los mensajes de misión pueden ser largos: el cuadro ajusta líneas.
        2 | 3 => 2000,
        4 => 12,
        5 => 3,
        _ => 48,
    }
}

fn start_effect_cell_pick(ed: &mut EditorState, effect_index: usize) {
    let Some(effect) = ed.effects.get(effect_index) else {
        return;
    };
    if !effect_trigger_uses_cell(effect.trigger) {
        return;
    }
    let id = effect.id.clone();
    ed.effect_edit = None;
    ed.effect_edit_hold = None;
    ed.effect_cell_pick = Some(EffectCellPick::Trigger { effect_index });
    ed.effect_index = effect_index;
    ed.status = format!(
        "Casilla del efecto '{id}': haz clic izquierdo en una casilla del mapa · Esc o clic derecho cancela"
    );
}

/// Asigna la casilla objetivo de un efecto (usado por el selector del mapa y
/// por la edición de texto).
fn set_effect_cell(
    ed: &mut EditorState,
    effect_index: usize,
    x: i32,
    y: i32,
) -> Result<(), String> {
    let Some(effect) = ed.effects.get(effect_index) else {
        return Err("Efecto no encontrado.".to_string());
    };
    if x < 0 || y < 0 || x >= ed.width as i32 || y >= ed.height as i32 {
        return Err(format!("La casilla ({x},{y}) está fuera del mapa."));
    }
    let cell_idx = y as usize * ed.width + x as usize;
    if effect.trigger != EffectTrigger::UseCell
        && matches!(ed.tiles.get(cell_idx), Some(Tile::Wall | Tile::Blocked))
    {
        return Err(format!("La casilla ({x},{y}) es un muro o roca."));
    }
    if effect.trigger != EffectTrigger::UseCell
        && let Some(room) = effect.room
    {
        let actual = ed.room_id_at(x, y);
        if room > 0 && actual != room {
            return Err(format!(
                "La casilla ({x},{y}) pertenece a la sala {actual}, no a la sala {room}."
            ));
        }
    }
    if ed.effects[effect_index].trigger_cell == Some((x, y)) {
        return Ok(());
    }
    ed.push_history();
    ed.effects[effect_index].trigger_cell = Some((x, y));
    Ok(())
}

fn start_effect_action_cell_pick(ed: &mut EditorState, effect_index: usize, action_index: usize) {
    let Some(action) = ed
        .effects
        .get(effect_index)
        .and_then(|effect| effect.actions.get(action_index))
        .cloned()
    else {
        return;
    };
    let kind = effect_action_kind(&action);
    let hint = match kind {
        "abrir" => "Elige la puerta en el mapa: haz clic sobre ella · Esc o clic derecho cancela",
        "teleport" => {
            "Elige la casilla de destino en el mapa: clic izquierdo · Esc o clic derecho cancela"
        }
        "despejar" => {
            "Elige la casilla a despejar en el mapa: clic izquierdo · Esc o clic derecho cancela"
        }
        "revelar" => {
            "Elige la sala que aparece: haz clic en una casilla de esa sala · Esc o clic derecho cancela"
        }
        "paso" => {
            "Elige el muro a abrir: haz clic sobre la línea de pared entre dos salas o sala y pasillo · Esc o clic derecho cancela"
        }
        _ => return,
    };
    ed.effect_edit = None;
    ed.effect_edit_hold = None;
    ed.effect_cell_pick = Some(EffectCellPick::Action {
        effect_index,
        action_index,
    });
    ed.effect_index = effect_index;
    ed.status = hint.to_string();
}

/// Asigna la casilla de una acción `teleport` o `despejar` elegida en el mapa.
fn set_effect_action_cell(
    ed: &mut EditorState,
    effect_index: usize,
    action_index: usize,
    x: i32,
    y: i32,
) -> Result<String, String> {
    let Some(action) = ed
        .effects
        .get(effect_index)
        .and_then(|effect| effect.actions.get(action_index))
        .cloned()
    else {
        return Err("Acción no encontrada.".to_string());
    };
    if x < 0 || y < 0 || x >= ed.width as i32 || y >= ed.height as i32 {
        return Err(format!("La casilla ({x},{y}) está fuera del mapa."));
    }
    match action {
        EffectAction::Teleport { x: ox, y: oy } => {
            if matches!(ed.tile_at(x, y), Tile::Wall | Tile::Blocked) {
                return Err(format!("La casilla ({x},{y}) es un muro o roca."));
            }
            if (ox, oy) == (x, y) {
                return Ok(format!("Destino del efecto: ({x}, {y})."));
            }
            ed.push_history();
            ed.effects[effect_index].actions[action_index] = EffectAction::Teleport { x, y };
            Ok(format!("Destino del efecto: ({x}, {y})."))
        }
        EffectAction::ClearBlocked { x: ox, y: oy } => {
            if (ox, oy) == (x, y) {
                return Ok(format!("Casilla a despejar: ({x}, {y})."));
            }
            ed.push_history();
            ed.effects[effect_index].actions[action_index] = EffectAction::ClearBlocked { x, y };
            Ok(format!("Casilla a despejar: ({x}, {y})."))
        }
        _ => Err("Esta acción no usa una casilla del mapa.".to_string()),
    }
}

fn set_effect_action_reveal_room(
    ed: &mut EditorState,
    effect_index: usize,
    action_index: usize,
    room: u32,
) -> Result<String, String> {
    if room == 0 {
        return Err("Elige una casilla de una sala (no de un pasillo).".to_string());
    }
    if ed
        .effects
        .get(effect_index)
        .and_then(|effect| effect.actions.get(action_index))
        .is_none()
    {
        return Err("Acción no encontrada.".to_string());
    }
    if ed.effects[effect_index].actions[action_index] == EffectAction::RevealRoom(room) {
        return Ok(format!("Aparecerá la sala {room}."));
    }
    ed.push_history();
    ed.effects[effect_index].actions[action_index] = EffectAction::RevealRoom(room);
    Ok(format!("Aparecerá la sala {room}."))
}

fn set_effect_action_door(
    ed: &mut EditorState,
    effect_index: usize,
    action_index: usize,
    door_x: i32,
    door_y: i32,
    dir: u8,
) -> Result<String, String> {
    if !ed
        .doors
        .iter()
        .any(|d| d.x == door_x && d.y == door_y && d.dir == dir)
    {
        return Err("No hay ninguna puerta en esa casilla.".to_string());
    }
    if ed
        .effects
        .get(effect_index)
        .and_then(|effect| effect.actions.get(action_index))
        .is_none()
    {
        return Err("Acción no encontrada.".to_string());
    }
    let current = ed.effects[effect_index].actions[action_index].clone();
    if let EffectAction::OpenDoor { x, y, dir: d } = current
        && (x, y, d) == (door_x, door_y, dir)
    {
        return Ok(format!(
            "Puerta del efecto: ({door_x}, {door_y}) borde {}.",
            if dir == 0 { "E" } else { "S" }
        ));
    }
    ed.push_history();
    ed.effects[effect_index].actions[action_index] = EffectAction::OpenDoor {
        x: door_x,
        y: door_y,
        dir,
    };
    Ok(format!(
        "Puerta del efecto: ({door_x}, {door_y}) borde {}.",
        if dir == 0 { "E" } else { "S" }
    ))
}

/// ¿Es una casilla válida a un lado de un paso entre salas?
fn passage_side_walkable(tile: Tile) -> bool {
    matches!(
        tile,
        Tile::Floor | Tile::Trap { .. } | Tile::Pit { .. } | Tile::Stairs
    )
}

fn editor_passage_edge_candidate(ed: &EditorState, x: i32, y: i32, dir: u8) -> bool {
    let (nx, ny) = crate::map::Map::edge_neighbor(x, y, dir);
    if ed.idx(x, y).is_none() || ed.idx(nx, ny).is_none() {
        return false;
    }
    if !passage_side_walkable(ed.tile_at(x, y)) || !passage_side_walkable(ed.tile_at(nx, ny)) {
        return false;
    }
    let ra = ed.room_id_at(x, y);
    let rb = ed.room_id_at(nx, ny);
    if ra == rb || (ra == 0 && rb == 0) {
        return false;
    }
    !ed.doors
        .iter()
        .any(|d| d.x == x && d.y == y && d.dir == dir)
}

/// Borde de pared entre dos salas (o sala y pasillo) más cercano al ratón.
fn effect_passage_hit_at_pixel(ed: &EditorState, mx: f32, my: f32) -> Option<(i32, i32, u8)> {
    let (ox, oy, tile) = tile_px(ed, panel_width(ed));
    let gx = (mx - ox) / tile;
    let gy = (my - oy) / tile;
    if gx < -0.5 || gy < -0.5 || gx > ed.width as f32 + 0.5 || gy > ed.height as f32 + 0.5 {
        return None;
    }
    let mut best: Option<(f32, (i32, i32, u8))> = None;
    for y in 0..ed.height as i32 {
        for x in 0..ed.width as i32 {
            for dir in 0..2u8 {
                if !editor_passage_edge_candidate(ed, x, y, dir) {
                    continue;
                }
                let (dx, dy) = if dir == 0 {
                    let edge_x = x as f32 + 1.0;
                    let y0 = y as f32;
                    let y1 = y0 + 1.0;
                    let dx = (gx - edge_x).abs();
                    let dy = if gy < y0 {
                        y0 - gy
                    } else if gy > y1 {
                        gy - y1
                    } else {
                        0.0
                    };
                    (dx, dy)
                } else {
                    let edge_y = y as f32 + 1.0;
                    let x0 = x as f32;
                    let x1 = x0 + 1.0;
                    let dy = (gy - edge_y).abs();
                    let dx = if gx < x0 {
                        x0 - gx
                    } else if gx > x1 {
                        gx - x1
                    } else {
                        0.0
                    };
                    (dx, dy)
                };
                let dist = (dx * dx + dy * dy).sqrt();
                if dist <= 0.35 && best.is_none_or(|(bd, _)| dist < bd) {
                    best = Some((dist, (x, y, dir)));
                }
            }
        }
    }
    best.map(|(_, edge)| edge)
}

fn set_effect_action_passage(
    ed: &mut EditorState,
    effect_index: usize,
    action_index: usize,
    x: i32,
    y: i32,
    dir: u8,
) -> Result<String, String> {
    if !editor_passage_edge_candidate(ed, x, y, dir) {
        return Err(
            "Elige una pared entre dos salas (o entre sala y pasillo) sin puerta.".to_string(),
        );
    }
    if ed
        .effects
        .get(effect_index)
        .and_then(|effect| effect.actions.get(action_index))
        .is_none()
    {
        return Err("Acción no encontrada.".to_string());
    }
    let (nx, ny) = crate::map::Map::edge_neighbor(x, y, dir);
    let msg = format!(
        "Paso sin puerta entre ({x},{y}) y ({nx},{ny}) (borde {}).",
        if dir == 0 { "E" } else { "S" }
    );
    if ed.effects[effect_index].actions[action_index] == (EffectAction::OpenPassage { x, y, dir }) {
        return Ok(msg);
    }
    ed.push_history();
    ed.effects[effect_index].actions[action_index] = EffectAction::OpenPassage { x, y, dir };
    Ok(msg)
}

fn pick_effect_passage_at(
    ed: &mut EditorState,
    effect_index: usize,
    action_index: usize,
    mx: f32,
    my: f32,
) -> Result<String, String> {
    let Some((x, y, dir)) = effect_passage_hit_at_pixel(ed, mx, my) else {
        return Err(
            "Haz clic sobre la línea de pared entre dos salas o entre sala y pasillo.".to_string(),
        );
    };
    set_effect_action_passage(ed, effect_index, action_index, x, y, dir)
}

fn pick_effect_door_at(
    ed: &mut EditorState,
    effect_index: usize,
    action_index: usize,
    mx: f32,
    my: f32,
    cell: Option<(i32, i32)>,
) -> Result<String, String> {
    if mx >= 0.0
        && my >= 0.0
        && let Some(i) = door_hit_at_pixel(ed, mx, my)
        && let Some(door) = ed.doors.get(i)
    {
        let (dx, dy, dir) = (door.x, door.y, door.dir);
        return set_effect_action_door(ed, effect_index, action_index, dx, dy, dir);
    }
    let Some((cx, cy)) = cell else {
        return Err("Haz clic sobre una puerta del mapa.".to_string());
    };
    let mut candidates: Vec<(i32, i32, u8)> = Vec::new();
    for door in &ed.doors {
        let (nx, ny) = crate::map::Map::edge_neighbor(door.x, door.y, door.dir);
        let incident = (door.x == cx && door.y == cy) || (nx == cx && ny == cy);
        if incident
            && !candidates
                .iter()
                .any(|&(x, y, d)| x == door.x && y == door.y && d == door.dir)
        {
            candidates.push((door.x, door.y, door.dir));
        }
    }
    match candidates.len() {
        0 => Err("No hay ninguna puerta en esa casilla.".to_string()),
        _ => {
            let (dx, dy, dir) = candidates[0];
            set_effect_action_door(ed, effect_index, action_index, dx, dy, dir)
        }
    }
}

fn start_effect_radius_edit(ed: &mut EditorState, effect_index: usize) {
    let Some(effect) = ed.effects.get(effect_index) else {
        return;
    };
    let buffer = if effect.trigger_radius > 0 {
        effect.trigger_radius.to_string()
    } else {
        String::new()
    };
    let cursor = buffer.chars().count();
    ed.effect_edit = Some(EffectEdit {
        field: 5,
        buffer,
        cursor,
        effect_index,
        target_index: 0,
    });
    ed.effect_edit_hold = None;
    ed.status = "Radio del efecto: escribe cuántas casillas (distancia Manhattan) y pulsa Enter."
        .to_string();
}

struct EffectTextEditorRects {
    field: Rect,
    save: Rect,
    cancel: Rect,
    delete: Option<Rect>,
}

fn effect_text_editor_rects(body: Rect, has_delete: bool) -> EffectTextEditorRects {
    use macroquad::prelude::*;
    let buttons_y = body.y + body.h - 40.0;
    let field = Rect::new(
        body.x,
        body.y + 86.0,
        body.w,
        (buttons_y - 10.0 - (body.y + 86.0)).max(60.0),
    );
    let gap = 6.0;
    if has_delete {
        let w = ((body.w - gap * 2.0) / 3.0).max(50.0);
        EffectTextEditorRects {
            field,
            save: Rect::new(body.x, buttons_y, w, 34.0),
            cancel: Rect::new(body.x + w + gap, buttons_y, w, 34.0),
            delete: Some(Rect::new(body.x + (w + gap) * 2.0, buttons_y, w, 34.0)),
        }
    } else {
        let w = ((body.w - gap) / 2.0).max(70.0);
        EffectTextEditorRects {
            field,
            save: Rect::new(body.x, buttons_y, w, 34.0),
            cancel: Rect::new(body.x + w + gap, buttons_y, w, 34.0),
            delete: None,
        }
    }
}

fn draw_effect_text_editor(ed: &EditorState, body: Rect, edit: &EffectEdit) {
    use macroquad::prelude::*;
    let mp = vec2(mouse_position().0, mouse_position().1);
    let effect_id = ed
        .effects
        .get(edit.effect_index)
        .map(|effect| effect.id.as_str())
        .unwrap_or("?");
    let action = ed
        .effects
        .get(edit.effect_index)
        .and_then(|effect| effect.actions.get(edit.target_index));
    let (title, subtitle, has_delete) = match edit.field {
        1 => (
            "EDITAR MENSAJE PRINCIPAL DEL EFECTO".to_string(),
            format!(
                "Efecto '{effect_id}'. Este texto se muestra como modal cuando se activa el efecto."
            ),
            false,
        ),
        3 => {
            let kind = action.map(effect_action_kind).unwrap_or("acción");
            let kind_label = effect_action_kind_label(kind);
            if kind == "mensaje" {
                (
                    format!("EDITAR MENSAJE · ACCIÓN #{}", edit.target_index + 1),
                    format!(
                        "Efecto '{effect_id}'. Este texto se muestra como modal cuando se activa el efecto."
                    ),
                    true,
                )
            } else {
                (
                    format!(
                        "EDITAR {} · ACCIÓN #{}",
                        kind_label.to_uppercase(),
                        edit.target_index + 1
                    ),
                    format!("Efecto '{effect_id}'. Edita el valor de la acción y pulsa Guardar."),
                    true,
                )
            }
        }
        _ => (
            "EDITAR VALOR".to_string(),
            format!("Efecto '{effect_id}'."),
            false,
        ),
    };
    let rects = effect_text_editor_rects(body, has_delete && action.is_some());
    crate::gfx::menu::text(
        &title,
        body.x,
        body.y + 18.0,
        15.0,
        crate::gfx::theme::active().gold,
    );
    let mut sy = body.y + 36.0;
    for line in crate::gfx::menu::wrap_all(&subtitle, body.w, 11) {
        crate::gfx::menu::text(
            &line,
            body.x,
            sy,
            11.0,
            crate::gfx::theme::active().text_muted,
        );
        sy += 14.0;
    }

    // Cuadro de texto completo (con ajuste de líneas y cursor al final).
    draw_rectangle(
        rects.field.x,
        rects.field.y,
        rects.field.w,
        rects.field.h,
        Color::new(0.055, 0.048, 0.082, 1.0),
    );
    draw_rectangle_lines(
        rects.field.x,
        rects.field.y,
        rects.field.w,
        rects.field.h,
        2.0,
        crate::gfx::theme::active().gold,
    );
    let with_cursor = effect_edit_display_with_cursor(&edit.buffer, edit.cursor);
    let lines = crate::gfx::menu::wrap_all(&with_cursor, rects.field.w - 16.0, 16);
    let max_lines = (((rects.field.h - 24.0) / 21.0).floor() as usize).max(1);
    let start = lines.len().saturating_sub(max_lines);
    let mut ty = rects.field.y + 22.0;
    for (row, line) in lines.iter().skip(start).enumerate() {
        let prefix = if row == 0 && start > 0 { "…" } else { "" };
        let shown =
            crate::gfx::menu::ellipsis(&format!("{prefix}{line}"), rects.field.w - 16.0, 15);
        crate::gfx::menu::text(&shown, rects.field.x + 8.0, ty, 15.0, WHITE);
        ty += 21.0;
    }
    let count = format!(
        "{} / {} caracteres",
        edit.buffer.chars().count(),
        effect_edit_char_limit(edit.field)
    );
    crate::gfx::menu::text(
        &count,
        rects.field.x + rects.field.w - 116.0,
        rects.field.y + rects.field.h - 8.0,
        10.0,
        crate::gfx::theme::active().text_muted,
    );

    let draw_button = |rect: Rect, label: &str, danger: bool| {
        let hover = point_in_rect(rect, mp);
        let fill = if danger {
            if hover {
                Color::new(0.38, 0.14, 0.14, 1.0)
            } else {
                Color::new(0.22, 0.09, 0.10, 1.0)
            }
        } else if hover {
            Color::new(0.27, 0.22, 0.15, 1.0)
        } else if rect == rects.save {
            Color::new(0.20, 0.16, 0.10, 1.0)
        } else {
            Color::new(0.10, 0.09, 0.15, 1.0)
        };
        draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);
        draw_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if hover { 2.0 } else { 1.0 },
            if hover {
                crate::gfx::theme::active().gold
            } else {
                crate::gfx::theme::active().bronze
            },
        );
        let text_label = crate::gfx::menu::ellipsis(label, rect.w - 8.0, 11);
        crate::gfx::menu::text_centered(
            &text_label,
            rect.x + rect.w / 2.0,
            rect.y + 22.0,
            11.0,
            if hover {
                crate::gfx::theme::active().gold
            } else if danger {
                Color::new(1.0, 0.65, 0.55, 1.0)
            } else {
                WHITE
            },
        );
    };
    draw_button(rects.save, "Guardar (Enter)", false);
    draw_button(rects.cancel, "Cancelar (Esc)", false);
    if let Some(delete) = rects.delete {
        draw_button(delete, "Eliminar acción", true);
    }
}

fn commit_effect_edit(ed: &mut EditorState, edit: EffectEdit) {
    match apply_effect_edit(ed, &edit) {
        Ok(()) => {
            let msg = match edit.field {
                0 => "Id de efecto actualizado.",
                1 => "Mensaje actualizado.",
                2 => "Condición actualizada.",
                3 => "Acción actualizada.",
                4 => "Casilla del efecto actualizada.",
                5 => "Radio del efecto actualizado.",
                _ => "Efecto actualizado.",
            };
            ed.effect_edit = None;
            ed.effect_edit_hold = None;
            ed.status = msg.to_string();
        }
        Err(err) => {
            ed.status = err;
            ed.effect_edit = Some(edit);
        }
    }
}

fn draw_effect_darkness_detail(ed: &EditorState, body: Rect, mp: Vec2) {
    use macroquad::prelude::*;
    let detail = effect_detail_rect(body);
    draw_rectangle(
        detail.x,
        detail.y,
        detail.w,
        detail.h,
        Color::new(0.075, 0.065, 0.105, 1.0),
    );
    draw_rectangle_lines(
        detail.x,
        detail.y,
        detail.w,
        detail.h,
        1.0,
        crate::gfx::theme::active().bronze,
    );
    draw_rectangle(
        detail.x,
        detail.y,
        detail.w,
        2.0,
        Color::new(0.95, 0.80, 0.35, 0.65),
    );
    crate::gfx::menu::text(
        "EDITAR EFECTO: OSCURIDAD (DARKNESS)",
        detail.x + 10.0,
        detail.y + 20.0,
        12.0,
        crate::gfx::theme::active().gold,
    );
    let help = "Limita la visión, los ataques a distancia y los hechizos a N casillas desde el héroe. Elige el radio y dónde se aplica.";
    let mut y = detail.y + 38.0;
    for line in crate::gfx::menu::wrap_all(help, detail.w - 20.0, 11) {
        crate::gfx::menu::text(
            &line,
            detail.x + 10.0,
            y,
            10.5,
            crate::gfx::theme::active().text_muted,
        );
        y += 13.0;
    }
    let (radius_rect, scope_rect) = effect_darkness_detail_rects(detail);
    let radius_value = ed
        .darkness_radius
        .map(|r| format!("{r} casilla(s) desde el héroe"))
        .unwrap_or_else(|| "Sin niebla".to_string());
    draw_effect_field_box(
        radius_rect,
        "Casillas desde el héroe",
        &radius_value,
        "",
        false,
        false,
        true,
        mp,
    );
    draw_effect_field_box(
        scope_rect,
        "Se aplica en",
        &effect_darkness_scope_label(ed),
        "",
        false,
        false,
        true,
        mp,
    );
    crate::gfx::menu::text(
        "Clic en un campo para cambiarlo · Esc atrás · Supr no borra la oscuridad",
        detail.x + 12.0,
        detail.y + detail.h - 8.0,
        10.0,
        crate::gfx::theme::active().text_muted,
    );
}

fn draw_effects_body(ed: &EditorState, assets: &Assets, body: Rect) {
    if ed.spawn_edit.is_some() {
        draw_spawn_editor_body(ed, assets, body);
        return;
    }
    if let Some(edit) = ed
        .effect_edit
        .as_ref()
        .filter(|edit| matches!(edit.field, 1 | 3))
    {
        draw_effect_text_editor(ed, body, edit);
        return;
    }
    use macroquad::prelude::*;
    let mp = vec2(mouse_position().0, mouse_position().1);
    crate::gfx::menu::text(
        "EFECTOS DE MISIÓN",
        body.x,
        body.y + 18.0,
        16.0,
        crate::gfx::theme::active().gold,
    );
    let count_badge = Rect::new(body.x + body.w - 94.0, body.y + 4.0, 94.0, 22.0);
    draw_rectangle(
        count_badge.x,
        count_badge.y,
        count_badge.w,
        count_badge.h,
        Color::new(0.16, 0.14, 0.22, 1.0),
    );
    draw_rectangle_lines(
        count_badge.x,
        count_badge.y,
        count_badge.w,
        count_badge.h,
        1.0,
        crate::gfx::theme::active().bronze,
    );
    crate::gfx::menu::text_centered(
        &format!("{} efecto(s)", ed.effects.len()),
        count_badge.x + count_badge.w / 2.0,
        count_badge.y + 15.0,
        10.5,
        crate::gfx::theme::active().gold,
    );
    crate::gfx::menu::text(
        "Se ejecutan según su disparador. Selecciona una tarjeta para editar el efecto.",
        body.x,
        body.y + 38.0,
        10.5,
        crate::gfx::theme::active().text_muted,
    );
    let toolbar = effect_toolbar_rects(body);
    let action_labels = ["+ Añadir", "+ Varios", "Eliminar"];
    let action_hints = ["A", "M", "Supr"];
    for (i, rect) in toolbar.iter().enumerate() {
        let hover = point_in_rect(*rect, mp);
        let enabled = i != 2 || !ed.effects.is_empty();
        draw_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if hover && enabled {
                Color::new(0.27, 0.22, 0.15, 1.0)
            } else if i == 0 {
                Color::new(0.20, 0.16, 0.10, 1.0)
            } else {
                Color::new(0.10, 0.09, 0.145, 1.0)
            },
        );
        draw_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if hover && enabled { 2.0 } else { 1.0 },
            if i == 0 {
                Color::new(0.95, 0.80, 0.35, 0.75)
            } else if hover && enabled {
                crate::gfx::theme::active().gold
            } else {
                crate::gfx::theme::active().bronze
            },
        );
        let color = if enabled {
            if hover {
                crate::gfx::theme::active().gold
            } else {
                WHITE
            }
        } else {
            crate::gfx::theme::active().text_muted
        };
        crate::gfx::menu::text(action_labels[i], rect.x + 8.0, rect.y + 21.0, 11.5, color);
        let hint = action_hints[i];
        let size = crate::gfx::menu::scaled(9.0).round() as u16;
        let dims = measure_text(hint, None, size, 1.0);
        crate::gfx::menu::text(
            hint,
            rect.x + rect.w - dims.width - 6.0,
            rect.y + 20.0,
            9.0,
            crate::gfx::theme::active().text_muted,
        );
    }

    let has_detail = ed.effect_darkness_selected || !ed.effects.is_empty();
    let total_entries = ed.effects.len() + 1;
    let selected_effect = if ed.effects.is_empty() {
        usize::MAX
    } else {
        ed.effect_index.min(ed.effects.len() - 1)
    };
    let list = effect_list_rect(body, has_detail);
    let (start, rows) = effect_list_visible(ed, list);
    if total_entries > rows {
        let track = Rect::new(list.x + list.w - 5.0, list.y, 4.0, list.h);
        draw_rectangle(
            track.x,
            track.y,
            track.w,
            track.h,
            Color::new(0.06, 0.05, 0.09, 1.0),
        );
        let total = total_entries as f32;
        let thumb_h = (track.h * rows as f32 / total).max(18.0);
        let max_start = total_entries.saturating_sub(rows).max(1) as f32;
        let thumb_y = track.y + (start as f32 / max_start) * (track.h - thumb_h);
        draw_rectangle(
            track.x,
            thumb_y,
            track.w,
            thumb_h,
            crate::gfx::theme::active().gold,
        );
    }
    for row in 0..rows {
        let entry = start + row;
        if entry >= total_entries {
            break;
        }
        let rect = effect_list_card_rect(list, row);
        let is_darkness = entry == 0;
        let effect_ref = if is_darkness {
            None
        } else {
            ed.effects.get(entry - 1)
        };
        let selected = if is_darkness {
            ed.effect_darkness_selected
        } else {
            !ed.effect_darkness_selected && entry - 1 == selected_effect
        };
        let hover = point_in_rect(rect, mp);
        draw_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if selected {
                Color::new(0.22, 0.18, 0.12, 1.0)
            } else if hover {
                crate::gfx::theme::active().panel_hi
            } else {
                Color::new(0.085, 0.075, 0.125, 1.0)
            },
        );
        draw_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if selected { 2.0 } else { 1.0 },
            if selected {
                crate::gfx::theme::active().gold
            } else if hover {
                Color::new(0.55, 0.50, 0.45, 1.0)
            } else {
                crate::gfx::theme::active().bronze
            },
        );
        if selected {
            draw_rectangle(
                rect.x,
                rect.y,
                4.0,
                rect.h,
                crate::gfx::theme::active().gold,
            );
        }
        let fx_rect = Rect::new(rect.x + 10.0, rect.y + 10.0, 30.0, 30.0);
        draw_rectangle(
            fx_rect.x,
            fx_rect.y,
            fx_rect.w,
            fx_rect.h,
            Color::new(0.13, 0.10, 0.18, 1.0),
        );
        draw_rectangle_lines(
            fx_rect.x,
            fx_rect.y,
            fx_rect.w,
            fx_rect.h,
            1.0,
            if selected {
                crate::gfx::theme::active().gold
            } else {
                crate::gfx::theme::active().bronze
            },
        );
        crate::gfx::menu::text_centered(
            if is_darkness { "DK" } else { "EF" },
            fx_rect.x + fx_rect.w / 2.0,
            fx_rect.y + 20.0,
            11.0,
            if selected {
                crate::gfx::theme::active().gold
            } else {
                crate::gfx::theme::active().text_muted
            },
        );
        let badge_text = if is_darkness {
            "DARK".to_string()
        } else {
            effect_ref
                .and_then(|effect| effect.room)
                .map(|room| format!("S{room}"))
                .unwrap_or_else(|| "—".to_string())
        };
        let room_badge = Rect::new(rect.x + rect.w - 52.0, rect.y + 8.0, 44.0, 19.0);
        draw_rectangle(
            room_badge.x,
            room_badge.y,
            room_badge.w,
            room_badge.h,
            Color::new(0.17, 0.15, 0.24, 1.0),
        );
        draw_rectangle_lines(
            room_badge.x,
            room_badge.y,
            room_badge.w,
            room_badge.h,
            1.0,
            crate::gfx::theme::active().bronze,
        );
        crate::gfx::menu::text_centered(
            &badge_text,
            room_badge.x + room_badge.w / 2.0,
            room_badge.y + 14.0,
            if is_darkness { 8.5 } else { 10.0 },
            crate::gfx::theme::active().gold,
        );
        let text_x = fx_rect.x + fx_rect.w + 8.0;
        let text_w = (room_badge.x - text_x - 6.0).max(70.0);
        let (title, subtitle) = if is_darkness {
            (
                "Oscuridad (DARKNESS)".to_string(),
                effect_darkness_summary(ed),
            )
        } else if let Some(effect) = effect_ref {
            (effect.id.clone(), effect_card_summary(effect))
        } else {
            (String::new(), String::new())
        };
        let title = crate::gfx::menu::ellipsis(&title, text_w, 13);
        crate::gfx::menu::text(
            &title,
            text_x,
            rect.y + 21.0,
            12.5,
            if selected {
                crate::gfx::theme::active().gold
            } else {
                WHITE
            },
        );
        let subtitle = crate::gfx::menu::ellipsis(&subtitle, text_w, 10);
        crate::gfx::menu::text(
            &subtitle,
            text_x,
            rect.y + 39.0,
            10.0,
            crate::gfx::theme::active().text_muted,
        );
    }

    if ed.effect_darkness_selected {
        draw_effect_darkness_detail(ed, body, mp);
        return;
    }
    if ed.effects.is_empty() {
        return;
    }
    let idx = selected_effect;
    let detail = effect_detail_rect(body);
    draw_rectangle(
        detail.x,
        detail.y,
        detail.w,
        detail.h,
        Color::new(0.075, 0.065, 0.105, 1.0),
    );
    draw_rectangle_lines(
        detail.x,
        detail.y,
        detail.w,
        detail.h,
        1.0,
        crate::gfx::theme::active().bronze,
    );
    draw_rectangle(
        detail.x,
        detail.y,
        detail.w,
        2.0,
        Color::new(0.95, 0.80, 0.35, 0.65),
    );
    let effect = &ed.effects[idx];
    crate::gfx::menu::text(
        "EDITAR EFECTO SELECCIONADO",
        detail.x + 10.0,
        detail.y + 19.0,
        12.0,
        crate::gfx::theme::active().gold,
    );
    let (id_rect, trigger_rect, room_rect, repeat_rect) = effect_field_rects(detail);
    let editing_id = ed
        .effect_edit
        .as_ref()
        .is_some_and(|edit| edit.field == 0 && edit.effect_index == idx);
    let id_value = if let Some(edit) = ed
        .effect_edit
        .as_ref()
        .filter(|edit| edit.field == 0 && edit.effect_index == idx)
    {
        effect_edit_display_with_cursor(&edit.buffer, edit.cursor)
    } else {
        effect.id.clone()
    };
    draw_effect_field_box(id_rect, "Id", &id_value, "3", editing_id, false, true, mp);
    draw_effect_field_box(
        trigger_rect,
        "Trigger",
        effect_trigger_label(effect.trigger),
        "1",
        false,
        false,
        true,
        mp,
    );
    let room_disabled = matches!(
        effect.trigger,
        EffectTrigger::Start | EffectTrigger::ZargonTurn
    );
    let room_value = if room_disabled {
        "No aplica".to_string()
    } else if let Some(room) = effect.room {
        format!("Sala {room}")
    } else {
        "Ninguna (pasillo)".to_string()
    };
    draw_effect_field_box(
        room_rect,
        "Sala",
        &room_value,
        "2",
        false,
        room_disabled,
        true,
        mp,
    );
    draw_effect_field_box(
        repeat_rect,
        "Repetir",
        if effect.repeat {
            "Sí (puede dispararse varias veces)"
        } else {
            "No (una sola vez)"
        },
        "6",
        false,
        false,
        true,
        mp,
    );
    let (cell_rect, radius_rect) = effect_cell_rects(detail);
    let cell_trigger = effect_trigger_uses_cell(effect.trigger);
    let picking_cell = matches!(
        ed.effect_cell_pick,
        Some(EffectCellPick::Trigger { effect_index }) if effect_index == idx
    );
    let picking_action_index = match ed.effect_cell_pick {
        Some(EffectCellPick::Action {
            effect_index,
            action_index,
        }) if effect_index == idx => Some(action_index),
        _ => None,
    };
    let editing_cell = picking_cell
        || ed
            .effect_edit
            .as_ref()
            .is_some_and(|edit| edit.field == 4 && edit.effect_index == idx);
    let cell_value = if let Some(edit) = ed
        .effect_edit
        .as_ref()
        .filter(|edit| edit.field == 4 && edit.effect_index == idx)
    {
        effect_edit_display_with_cursor(&edit.buffer, edit.cursor)
    } else if let Some((x, y)) = effect.trigger_cell {
        format!("({x}, {y})")
    } else {
        "No aplica".to_string()
    };
    draw_effect_field_box(
        cell_rect,
        "Casilla",
        &cell_value,
        "7",
        editing_cell,
        !cell_trigger,
        true,
        mp,
    );
    let radius_trigger = effect.trigger == EffectTrigger::NearCell;
    let editing_radius = ed
        .effect_edit
        .as_ref()
        .is_some_and(|edit| edit.field == 5 && edit.effect_index == idx);
    let radius_value = if let Some(edit) = ed
        .effect_edit
        .as_ref()
        .filter(|edit| edit.field == 5 && edit.effect_index == idx)
    {
        effect_edit_display_with_cursor(&edit.buffer, edit.cursor)
    } else if radius_trigger {
        format!("{} casilla(s)", effect.trigger_radius)
    } else {
        "No aplica".to_string()
    };
    draw_effect_field_box(
        radius_rect,
        "Radio (a X casillas)",
        &radius_value,
        "8",
        editing_radius,
        !radius_trigger,
        true,
        mp,
    );

    let (req_section, act_section) = effect_section_rects(detail);
    for (section, title, add_label, total) in [
        (
            req_section,
            format!("REQUISITOS ({})", effect.requires.len()),
            "+ Añadir requisito",
            effect.requires.len(),
        ),
        (
            act_section,
            format!("ACCIONES ({})", effect.actions.len()),
            "+ Añadir acción",
            effect.actions.len(),
        ),
    ] {
        crate::gfx::menu::text(
            &title,
            section.x + 2.0,
            section.y + 12.0,
            10.0,
            crate::gfx::theme::active().gold,
        );
        let add_rect = effect_section_add_rect(section);
        let hover = point_in_rect(add_rect, mp);
        draw_rectangle(
            add_rect.x,
            add_rect.y,
            add_rect.w,
            add_rect.h,
            if hover {
                Color::new(0.27, 0.22, 0.15, 1.0)
            } else {
                Color::new(0.12, 0.105, 0.16, 1.0)
            },
        );
        draw_rectangle_lines(
            add_rect.x,
            add_rect.y,
            add_rect.w,
            add_rect.h,
            if hover { 2.0 } else { 1.0 },
            if hover {
                crate::gfx::theme::active().gold
            } else {
                crate::gfx::theme::active().bronze
            },
        );
        let label = crate::gfx::menu::ellipsis(add_label, add_rect.w - 10.0, 10);
        crate::gfx::menu::text(
            &label,
            add_rect.x + 6.0,
            add_rect.y + 16.0,
            10.5,
            if hover {
                crate::gfx::theme::active().gold
            } else {
                WHITE
            },
        );
        let list_rect = effect_section_list_rect(section);
        draw_rectangle(
            list_rect.x,
            list_rect.y,
            list_rect.w,
            list_rect.h,
            Color::new(0.055, 0.048, 0.082, 0.8),
        );
        draw_rectangle_lines(
            list_rect.x,
            list_rect.y,
            list_rect.w,
            list_rect.h,
            1.0,
            Color::new(0.24, 0.22, 0.30, 1.0),
        );
        if total == 0 {
            crate::gfx::menu::text(
                "(ninguno)",
                list_rect.x + 6.0,
                list_rect.y + 16.0,
                10.0,
                crate::gfx::theme::active().text_muted,
            );
        }
    }

    // Filas de requisitos.
    let req_list = effect_section_list_rect(req_section);
    let req_visible = effect_section_visible_rows(req_list);
    let req_start = effect_section_start(ed.effect_req_scroll, effect.requires.len(), req_visible);
    for row in 0..req_visible {
        let cond_idx = req_start + row;
        let Some(condition) = effect.requires.get(cond_idx) else {
            break;
        };
        let row_rect = effect_section_row_rect(req_list, row);
        let hover = point_in_rect(row_rect, mp);
        let editing = ed.effect_edit.as_ref().is_some_and(|edit| {
            edit.field == 2 && edit.effect_index == idx && edit.target_index == cond_idx
        });
        draw_rectangle(
            row_rect.x,
            row_rect.y,
            row_rect.w,
            row_rect.h,
            if editing {
                Color::new(0.23, 0.19, 0.12, 1.0)
            } else if hover {
                crate::gfx::theme::active().panel_hi
            } else {
                Color::new(0.09, 0.08, 0.13, 1.0)
            },
        );
        draw_rectangle_lines(
            row_rect.x,
            row_rect.y,
            row_rect.w,
            row_rect.h,
            1.0,
            if editing {
                crate::gfx::theme::active().gold
            } else {
                crate::gfx::theme::active().bronze
            },
        );
        let token = effect_condition_token(condition);
        let label = format!("{}. {token}", cond_idx + 1);
        let shown = crate::gfx::menu::ellipsis(&label, row_rect.w - 30.0, 10);
        crate::gfx::menu::text(
            &shown,
            row_rect.x + 5.0,
            row_rect.y + 15.0,
            10.5,
            if editing {
                crate::gfx::theme::active().gold
            } else {
                WHITE
            },
        );
        let remove = effect_row_remove_rect(row_rect);
        let remove_hover = point_in_rect(remove, mp);
        draw_rectangle(
            remove.x,
            remove.y,
            remove.w,
            remove.h,
            if remove_hover {
                Color::new(0.32, 0.12, 0.12, 1.0)
            } else {
                Color::new(0.10, 0.08, 0.11, 1.0)
            },
        );
        draw_rectangle_lines(
            remove.x,
            remove.y,
            remove.w,
            remove.h,
            1.0,
            crate::gfx::theme::active().bronze,
        );
        crate::gfx::menu::text_centered(
            "x",
            remove.x + remove.w / 2.0,
            remove.y + 15.0,
            10.5,
            if remove_hover {
                WHITE
            } else {
                crate::gfx::theme::active().text_muted
            },
        );
    }
    if effect.requires.len() > req_visible {
        crate::gfx::menu::text(
            &format!(
                "{}-{} de {}",
                req_start + 1,
                (req_start + req_visible).min(effect.requires.len()),
                effect.requires.len()
            ),
            req_section.x + req_section.w - 72.0,
            req_section.y + 12.0,
            8.5,
            crate::gfx::theme::active().text_muted,
        );
    }

    // Filas de acciones.
    let act_list = effect_section_list_rect(act_section);
    let act_visible = effect_section_visible_rows(act_list);
    let act_start = effect_section_start(ed.effect_act_scroll, effect.actions.len(), act_visible);
    for row in 0..act_visible {
        let act_idx = act_start + row;
        let Some(action) = effect.actions.get(act_idx) else {
            break;
        };
        let row_rect = effect_section_row_rect(act_list, row);
        let hover = point_in_rect(row_rect, mp);
        let editing = picking_action_index == Some(act_idx)
            || ed.effect_edit.as_ref().is_some_and(|edit| {
                edit.field == 3 && edit.effect_index == idx && edit.target_index == act_idx
            });
        draw_rectangle(
            row_rect.x,
            row_rect.y,
            row_rect.w,
            row_rect.h,
            if editing {
                Color::new(0.23, 0.19, 0.12, 1.0)
            } else if hover {
                crate::gfx::theme::active().panel_hi
            } else {
                Color::new(0.09, 0.08, 0.13, 1.0)
            },
        );
        draw_rectangle_lines(
            row_rect.x,
            row_rect.y,
            row_rect.w,
            row_rect.h,
            1.0,
            if editing {
                crate::gfx::theme::active().gold
            } else {
                crate::gfx::theme::active().bronze
            },
        );
        let label = if editing && let Some(edit) = ed.effect_edit.as_ref() {
            let kind = effect_action_kind(action);
            let shown_buffer = effect_edit_display_with_cursor(&edit.buffer, edit.cursor);
            if kind == "mensaje" {
                format!("{}. mensaje:{shown_buffer}", act_idx + 1)
            } else {
                format!("{}. {kind}:{shown_buffer}", act_idx + 1)
            }
        } else {
            let token = effect_action_token(action);
            format!("{}. {token}", act_idx + 1)
        };
        let shown = crate::gfx::menu::ellipsis(&label, row_rect.w - 30.0, 10);
        crate::gfx::menu::text(
            &shown,
            row_rect.x + 5.0,
            row_rect.y + 15.0,
            10.5,
            if editing {
                crate::gfx::theme::active().gold
            } else {
                WHITE
            },
        );
        let remove = effect_row_remove_rect(row_rect);
        let remove_hover = point_in_rect(remove, mp);
        draw_rectangle(
            remove.x,
            remove.y,
            remove.w,
            remove.h,
            if remove_hover {
                Color::new(0.32, 0.12, 0.12, 1.0)
            } else {
                Color::new(0.10, 0.08, 0.11, 1.0)
            },
        );
        draw_rectangle_lines(
            remove.x,
            remove.y,
            remove.w,
            remove.h,
            1.0,
            crate::gfx::theme::active().bronze,
        );
        crate::gfx::menu::text_centered(
            "x",
            remove.x + remove.w / 2.0,
            remove.y + 15.0,
            10.5,
            if remove_hover {
                WHITE
            } else {
                crate::gfx::theme::active().text_muted
            },
        );
    }
    if effect.actions.len() > act_visible {
        crate::gfx::menu::text(
            &format!(
                "{}-{} de {}",
                act_start + 1,
                (act_start + act_visible).min(effect.actions.len()),
                effect.actions.len()
            ),
            act_section.x + act_section.w - 72.0,
            act_section.y + 12.0,
            8.5,
            crate::gfx::theme::active().text_muted,
        );
    }

    let pick_for_selected = ed
        .effect_cell_pick
        .filter(|pick| pick.effect_index() == idx);
    let footer = if let Some(pick) = pick_for_selected {
        match pick {
            EffectCellPick::Trigger { .. } => {
                let current = effect
                    .trigger_cell
                    .map(|(x, y)| format!("({x},{y})"))
                    .unwrap_or_else(|| "sin casilla".to_string());
                format!(
                    "Elige la casilla en el mapa: clic izquierdo elige · Esc / clic derecho cancela · actual {current}"
                )
            }
            EffectCellPick::Action { action_index, .. } => {
                let kind = effect
                    .actions
                    .get(action_index)
                    .map(effect_action_kind)
                    .unwrap_or("");
                let what = match kind {
                    "abrir" => "Haz clic sobre una puerta del mapa",
                    "teleport" => "Elige la casilla de destino en el mapa",
                    "despejar" => "Elige la casilla a despejar en el mapa",
                    "revelar" => "Haz clic en la sala que debe aparecer",
                    "paso" => "Haz clic en la pared entre dos salas",
                    _ => "Elige la casilla en el mapa",
                };
                format!("{what} · Esc / clic derecho cancela")
            }
        }
    } else if let Some(edit) = &ed.effect_edit {
        let label = effect_edit_label(effect, edit);
        crate::gfx::menu::ellipsis(
            &format!("Editando: {label} · Enter confirmar · Esc cancelar"),
            detail.w - 24.0,
            10,
        )
    } else {
        "Clic en una fila para editarla · Supr/X borra · Enter siguiente pestaña · Esc atrás"
            .to_string()
    };
    crate::gfx::menu::text(
        &footer,
        detail.x + 12.0,
        detail.y + detail.h - 8.0,
        10.0,
        if ed.effect_edit.is_some() || pick_for_selected.is_some() {
            crate::gfx::theme::active().gold
        } else {
            crate::gfx::theme::active().text_muted
        },
    );
}

fn treasure_kind_icon(kind: u8) -> &'static str {
    match kind {
        0 => "images/Items/Treasure.png",
        1 => "images/Furniture/SorcerersTable.png",
        2 => "images/Furniture/WeaponsRack.png",
        3 => "images/Heroes/Knight.png",
        4 => "images/Items/Cristal_Core.png",
        5 => "images/Items/Abrojos.png",
        _ => "images/Items/jungle_magic.png",
    }
}

const TREASURE_CARD_H: f32 = 60.0;
const TREASURE_CARD_GAP: f32 = 6.0;
const TREASURE_DETAIL_H: f32 = 262.0;

fn treasure_toolbar_rects(body: Rect) -> [Rect; 3] {
    use macroquad::prelude::*;
    let gap = 6.0;
    let w = ((body.w - gap * 2.0) / 3.0).max(70.0);
    let y = body.y + 50.0;
    std::array::from_fn(|i| Rect::new(body.x + i as f32 * (w + gap), y, w, 32.0))
}

fn treasure_list_rect(body: Rect, has_selected: bool) -> Rect {
    use macroquad::prelude::*;
    let top = body.y + 90.0;
    let bottom = if has_selected {
        body.y + body.h - TREASURE_DETAIL_H - 10.0
    } else {
        body.y + body.h
    };
    Rect::new(body.x, top, body.w, (bottom - top).max(44.0))
}

fn treasure_detail_rect(body: Rect) -> Rect {
    use macroquad::prelude::*;
    Rect::new(
        body.x,
        body.y + body.h - TREASURE_DETAIL_H,
        body.w,
        TREASURE_DETAIL_H,
    )
}

fn treasure_detail_field_rects(detail: Rect) -> [(u8, Rect); 5] {
    use macroquad::prelude::*;
    std::array::from_fn(|i| {
        (
            (i + 1) as u8,
            Rect::new(
                detail.x + 8.0,
                detail.y + 36.0 + i as f32 * 41.0,
                detail.w - 16.0,
                36.0,
            ),
        )
    })
}

fn treasure_list_visible(ed: &EditorState, list: Rect) -> (usize, usize) {
    let row_step = TREASURE_CARD_H + TREASURE_CARD_GAP;
    let rows = (((list.h + TREASURE_CARD_GAP) / row_step).floor() as usize).max(1);
    let total = ed.treasures.len();
    if total <= rows {
        return (0, rows.min(total));
    }
    let max_scroll = total - rows;
    let mut start = ed
        .treasure_index
        .saturating_sub(rows.saturating_sub(1))
        .min(max_scroll);
    if ed.treasure_index < start {
        start = ed.treasure_index;
    }
    (start, rows)
}

fn treasure_list_card_rect(list: Rect, row: usize) -> Rect {
    Rect::new(
        list.x,
        list.y + row as f32 * (TREASURE_CARD_H + TREASURE_CARD_GAP),
        list.w,
        TREASURE_CARD_H,
    )
}

fn treasure_field_display(tr: &SpecialTreasure, field: u8) -> (String, String) {
    use crate::entity::shared::potion;
    match field {
        1 => ("Sala".to_string(), format!("Sala {}", tr.room)),
        2 => ("Etiqueta".to_string(), clean_treasure_label(&tr.label)),
        3 => (
            "Tipo".to_string(),
            treasure_kind_label(treasure_kind(tr)).to_string(),
        ),
        4 => {
            let label = match treasure_kind(tr) {
                0 => "Oro",
                1 => "Hechizo",
                2 => "Arma",
                3 => "Armadura",
                4 => "Artefacto",
                5 => "Equipo",
                _ => "Reactivo",
            };
            let value = match treasure_kind(tr) {
                0 => format!("{} monedas", tr.gold),
                1 => tr.scroll.clone().unwrap_or_else(|| "(sin hechizo)".into()),
                2 => tr.weapon.clone().unwrap_or_else(|| "(sin arma)".into()),
                3 => tr.armor.clone().unwrap_or_else(|| "(sin armadura)".into()),
                4 => tr
                    .artifact
                    .clone()
                    .unwrap_or_else(|| "(sin artefacto)".into()),
                5 => tr
                    .equipment
                    .clone()
                    .unwrap_or_else(|| "(sin equipo)".into()),
                _ => tr
                    .reagent
                    .clone()
                    .unwrap_or_else(|| "(sin reactivo)".into()),
            };
            (label.to_string(), value)
        }
        5 => match treasure_kind(tr) {
            0 => {
                let label = "Poción extra".to_string();
                let value = if tr.random_potion {
                    "Al azar".to_string()
                } else if let Some(name) = &tr.potion {
                    potion::by_name(name)
                        .map(|p| p.name)
                        .unwrap_or_else(|| name.clone())
                } else {
                    "Ninguna".to_string()
                };
                (label, value)
            }
            5 => (
                "Cantidad".to_string(),
                format!("{} unidad(es)", tr.equipment_count.max(1)),
            ),
            _ => ("Extra".to_string(), "—".to_string()),
        },
        _ => (String::new(), String::new()),
    }
}

fn add_special_treasure(ed: &mut EditorState) {
    let (room, label) = ed
        .treasures
        .get(ed.treasure_index)
        .map(|t| (t.room, clean_treasure_label(&t.label)))
        .unwrap_or_else(|| (1, "Cofre".to_string()));
    ed.push_history();
    ed.treasures.push(SpecialTreasure {
        room,
        label,
        gold: 50,
        scroll: None,
        potion: None,
        weapon: None,
        armor: None,
        artifact: None,
        equipment: None,
        equipment_count: 0,
        random_potion: false,
        reagent: None,
    });
    ed.treasure_index = ed.treasures.len() - 1;
    ed.treasure_edit = None;
    ed.status = "Tesoro añadido: edita sus datos en el panel inferior.".to_string();
}

fn delete_selected_treasure(ed: &mut EditorState) {
    if ed.treasures.is_empty() {
        return;
    }
    ed.push_history();
    ed.treasures.remove(ed.treasure_index);
    ed.treasure_index = ed.treasure_index.min(ed.treasures.len().saturating_sub(1));
    ed.treasure_edit = None;
    ed.status = "Tesoro borrado.".to_string();
}

fn open_treasure_field(ed: &mut EditorState, field: u8) {
    let idx = ed.treasure_index;
    let Some(tr) = ed.treasures.get(idx) else {
        return;
    };
    match field {
        1 => open_treasure_room_selector(ed, idx),
        2 => {
            ed.treasure_edit = Some(TreasureEdit {
                field: 2,
                buffer: treasure_field_value(tr, 2),
            });
            ed.status = "Etiqueta del tesoro: escribe el texto y pulsa Enter.".to_string();
        }
        3 => open_treasure_kind_selector(ed, idx),
        4 => open_treasure_value_selector(ed, idx),
        5 => {
            if matches!(treasure_kind(tr), 0 | 5) {
                open_treasure_potion_selector(ed, idx);
            } else {
                ed.status = "Este tipo de tesoro no tiene opción extra.".to_string();
            }
        }
        _ => {}
    }
}

fn draw_treasures_body(ed: &EditorState, assets: &Assets, body: Rect) {
    use macroquad::prelude::*;
    let mp = vec2(mouse_position().0, mouse_position().1);
    // Cabecera.
    crate::gfx::menu::text(
        "TESOROS DE LA MISIÓN",
        body.x,
        body.y + 18.0,
        16.0,
        crate::gfx::theme::active().gold,
    );
    let count_badge = Rect::new(body.x + body.w - 94.0, body.y + 4.0, 94.0, 22.0);
    draw_rectangle(
        count_badge.x,
        count_badge.y,
        count_badge.w,
        count_badge.h,
        Color::new(0.16, 0.14, 0.22, 1.0),
    );
    draw_rectangle_lines(
        count_badge.x,
        count_badge.y,
        count_badge.w,
        count_badge.h,
        1.0,
        crate::gfx::theme::active().bronze,
    );
    crate::gfx::menu::text_centered(
        &format!("{} tesoro(s)", ed.treasures.len()),
        count_badge.x + count_badge.w / 2.0,
        count_badge.y + 15.0,
        10.5,
        crate::gfx::theme::active().gold,
    );
    crate::gfx::menu::text(
        "Se entregan al buscar tesoros en su sala. Selecciona una tarjeta para editar sus datos.",
        body.x,
        body.y + 38.0,
        10.5,
        crate::gfx::theme::active().text_muted,
    );
    // Barra de acciones.
    let toolbar = treasure_toolbar_rects(body);
    let action_labels = ["+ Añadir", "+ Varios", "Eliminar"];
    let action_hints = ["A", "M", "Supr"];
    for (i, rect) in toolbar.iter().enumerate() {
        let hover = point_in_rect(*rect, mp);
        let enabled = i != 2 || !ed.treasures.is_empty();
        draw_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if hover && enabled {
                Color::new(0.27, 0.22, 0.15, 1.0)
            } else if i == 0 {
                Color::new(0.20, 0.16, 0.10, 1.0)
            } else {
                Color::new(0.10, 0.09, 0.145, 1.0)
            },
        );
        draw_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if hover && enabled { 2.0 } else { 1.0 },
            if i == 0 {
                Color::new(0.95, 0.80, 0.35, 0.75)
            } else if hover && enabled {
                crate::gfx::theme::active().gold
            } else {
                crate::gfx::theme::active().bronze
            },
        );
        let color = if enabled {
            if hover {
                crate::gfx::theme::active().gold
            } else {
                WHITE
            }
        } else {
            crate::gfx::theme::active().text_muted
        };
        crate::gfx::menu::text(action_labels[i], rect.x + 8.0, rect.y + 21.0, 11.5, color);
        let hint = action_hints[i];
        let size = crate::gfx::menu::scaled(9.0).round() as u16;
        let dims = measure_text(hint, None, size, 1.0);
        crate::gfx::menu::text(
            hint,
            rect.x + rect.w - dims.width - 6.0,
            rect.y + 20.0,
            9.0,
            crate::gfx::theme::active().text_muted,
        );
    }

    if ed.treasures.is_empty() {
        let empty = Rect::new(body.x + 10.0, body.y + 120.0, body.w - 20.0, 150.0);
        draw_rectangle(
            empty.x,
            empty.y,
            empty.w,
            empty.h,
            Color::new(0.08, 0.07, 0.12, 0.75),
        );
        draw_rectangle_lines(
            empty.x,
            empty.y,
            empty.w,
            empty.h,
            1.0,
            crate::gfx::theme::active().bronze,
        );
        crate::gfx::assets::draw_fit(
            assets,
            "images/Furniture/Chest.png",
            empty.x + empty.w / 2.0 - 34.0,
            empty.y + 22.0,
            68.0,
            68.0,
        );
        crate::gfx::menu::text_centered(
            "Aún no hay tesoros especiales",
            empty.x + empty.w / 2.0,
            empty.y + 112.0,
            14.0,
            WHITE,
        );
        crate::gfx::menu::text_centered(
            "Pulsa A o el botón Añadir para crear el primero",
            empty.x + empty.w / 2.0,
            empty.y + 134.0,
            11.0,
            crate::gfx::theme::active().text_muted,
        );
        return;
    }

    let idx = ed.treasure_index.min(ed.treasures.len() - 1);
    let list = treasure_list_rect(body, true);
    let (start, rows) = treasure_list_visible(ed, list);
    // Barra de desplazamiento fina si hay más tesoros de los visibles.
    if ed.treasures.len() > rows {
        let track = Rect::new(list.x + list.w - 5.0, list.y, 4.0, list.h);
        draw_rectangle(
            track.x,
            track.y,
            track.w,
            track.h,
            Color::new(0.06, 0.05, 0.09, 1.0),
        );
        let total = ed.treasures.len() as f32;
        let thumb_h = (track.h * rows as f32 / total).max(22.0);
        let max_start = ed.treasures.len().saturating_sub(rows).max(1) as f32;
        let thumb_y = track.y + (start as f32 / max_start) * (track.h - thumb_h);
        draw_rectangle(
            track.x,
            thumb_y,
            track.w,
            thumb_h,
            crate::gfx::theme::active().gold,
        );
    }
    for row in 0..rows {
        let i = start + row;
        let Some(tr) = ed.treasures.get(i) else {
            break;
        };
        let rect = treasure_list_card_rect(list, row);
        let selected = i == idx;
        let hover = point_in_rect(rect, mp);
        draw_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if selected {
                Color::new(0.22, 0.18, 0.12, 1.0)
            } else if hover {
                crate::gfx::theme::active().panel_hi
            } else {
                Color::new(0.085, 0.075, 0.125, 1.0)
            },
        );
        draw_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if selected { 2.0 } else { 1.0 },
            if selected {
                crate::gfx::theme::active().gold
            } else if hover {
                Color::new(0.55, 0.50, 0.45, 1.0)
            } else {
                crate::gfx::theme::active().bronze
            },
        );
        if selected {
            draw_rectangle(
                rect.x,
                rect.y,
                4.0,
                rect.h,
                crate::gfx::theme::active().gold,
            );
        }
        let icon_rect = Rect::new(rect.x + 12.0, rect.y + 9.0, 42.0, 42.0);
        draw_rectangle(
            icon_rect.x,
            icon_rect.y,
            icon_rect.w,
            icon_rect.h,
            Color::new(0.05, 0.04, 0.08, 1.0),
        );
        draw_rectangle_lines(
            icon_rect.x,
            icon_rect.y,
            icon_rect.w,
            icon_rect.h,
            1.0,
            if selected {
                crate::gfx::theme::active().gold
            } else {
                crate::gfx::theme::active().bronze
            },
        );
        crate::gfx::assets::draw_fit(
            assets,
            treasure_kind_icon(treasure_kind(tr)),
            icon_rect.x + 4.0,
            icon_rect.y + 4.0,
            icon_rect.w - 8.0,
            icon_rect.h - 8.0,
        );
        let room_badge = Rect::new(rect.x + rect.w - 46.0, rect.y + 8.0, 36.0, 20.0);
        draw_rectangle(
            room_badge.x,
            room_badge.y,
            room_badge.w,
            room_badge.h,
            Color::new(0.17, 0.15, 0.24, 1.0),
        );
        draw_rectangle_lines(
            room_badge.x,
            room_badge.y,
            room_badge.w,
            room_badge.h,
            1.0,
            crate::gfx::theme::active().bronze,
        );
        crate::gfx::menu::text_centered(
            &format!("S{}", tr.room),
            room_badge.x + room_badge.w / 2.0,
            room_badge.y + 14.0,
            10.0,
            crate::gfx::theme::active().gold,
        );
        let text_x = icon_rect.x + icon_rect.w + 12.0;
        let text_w = (room_badge.x - text_x - 8.0).max(80.0);
        let title = clean_treasure_label(&tr.label);
        let title = crate::gfx::menu::ellipsis(&title, text_w, 14);
        crate::gfx::menu::text(
            &title,
            text_x,
            rect.y + 26.0,
            13.5,
            if selected {
                crate::gfx::theme::active().gold
            } else {
                WHITE
            },
        );
        let (_, summary) = treasure_field_display(tr, 4);
        let subtitle = format!("{} · {}", treasure_kind_label(treasure_kind(tr)), summary);
        let subtitle = crate::gfx::menu::ellipsis(&subtitle, text_w, 11);
        crate::gfx::menu::text(
            &subtitle,
            text_x,
            rect.y + 46.0,
            10.5,
            crate::gfx::theme::active().text_muted,
        );
    }

    // Loseta de edición del tesoro seleccionado.
    let detail = treasure_detail_rect(body);
    draw_rectangle(
        detail.x,
        detail.y,
        detail.w,
        detail.h,
        Color::new(0.075, 0.065, 0.105, 1.0),
    );
    draw_rectangle_lines(
        detail.x,
        detail.y,
        detail.w,
        detail.h,
        1.0,
        crate::gfx::theme::active().bronze,
    );
    draw_rectangle(
        detail.x,
        detail.y,
        detail.w,
        2.0,
        Color::new(0.95, 0.80, 0.35, 0.65),
    );
    let tr = &ed.treasures[idx];
    crate::gfx::assets::draw_fit(
        assets,
        treasure_kind_icon(treasure_kind(tr)),
        detail.x + 10.0,
        detail.y + 6.0,
        24.0,
        24.0,
    );
    crate::gfx::menu::text(
        "EDITAR TESORO SELECCIONADO",
        detail.x + 40.0,
        detail.y + 23.0,
        12.5,
        crate::gfx::theme::active().gold,
    );
    let edit_label = ed.treasure_edit.as_ref().map(|edit| {
        crate::gfx::menu::ellipsis(
            &format!("Editando: {}", treasure_edit_label(tr, edit.field)),
            detail.w - 24.0,
            10,
        )
    });
    if let Some(label) = edit_label {
        crate::gfx::menu::text(
            &label,
            detail.x + 12.0,
            detail.y + detail.h - 8.0,
            10.0,
            crate::gfx::theme::active().gold,
        );
    } else {
        crate::gfx::menu::text(
            "Haz clic en una fila para cambiarla · Enter siguiente pestaña · Esc atrás",
            detail.x + 12.0,
            detail.y + detail.h - 8.0,
            10.0,
            crate::gfx::theme::active().text_muted,
        );
    }
    for (field, rect) in treasure_detail_field_rects(detail) {
        let hover = point_in_rect(rect, mp);
        let editing = ed.treasure_edit.as_ref().filter(|e| e.field == field);
        let (label, mut value) = treasure_field_display(tr, field);
        if let Some(edit) = editing {
            value = format!("{}_", edit.buffer);
        }
        let disabled = field == 5 && !matches!(treasure_kind(tr), 0 | 5);
        draw_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if editing.is_some() {
                Color::new(0.20, 0.16, 0.10, 1.0)
            } else if hover && !disabled {
                crate::gfx::theme::active().panel_hi
            } else {
                Color::new(0.10, 0.09, 0.15, 1.0)
            },
        );
        draw_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if editing.is_some() { 2.0 } else { 1.0 },
            if editing.is_some() {
                crate::gfx::theme::active().gold
            } else if hover && !disabled {
                Color::new(0.65, 0.58, 0.45, 1.0)
            } else {
                crate::gfx::theme::active().bronze
            },
        );
        crate::gfx::menu::text(
            &label,
            rect.x + 10.0,
            rect.y + 14.0,
            9.5,
            if disabled {
                Color::new(0.45, 0.43, 0.50, 1.0)
            } else {
                crate::gfx::theme::active().text_muted
            },
        );
        let value = crate::gfx::menu::ellipsis(&value, rect.w - 42.0, 12);
        crate::gfx::menu::text(
            &value,
            rect.x + 10.0,
            rect.y + 30.0,
            11.5,
            if disabled {
                Color::new(0.45, 0.43, 0.50, 1.0)
            } else if editing.is_some() {
                crate::gfx::theme::active().gold
            } else {
                WHITE
            },
        );
        // Insignia de atajo y flecha.
        let key_badge = Rect::new(rect.x + rect.w - 28.0, rect.y + 8.0, 20.0, 20.0);
        draw_rectangle(
            key_badge.x,
            key_badge.y,
            key_badge.w,
            key_badge.h,
            Color::new(0.06, 0.05, 0.09, 0.95),
        );
        draw_rectangle_lines(
            key_badge.x,
            key_badge.y,
            key_badge.w,
            key_badge.h,
            1.0,
            crate::gfx::theme::active().bronze,
        );
        crate::gfx::menu::text_centered(
            &field.to_string(),
            key_badge.x + key_badge.w / 2.0,
            key_badge.y + 14.0,
            9.5,
            crate::gfx::theme::active().text_muted,
        );
    }
}

fn campaign_field_value(ed: &EditorState, field: usize) -> String {
    match field {
        0 => format!("maps/{}/", ed.name),
        1 => ed.campaign_title.clone(),
        2 => ed.campaign_description.clone(),
        3 => ed.campaign_story.clone(),
        4 => ed.campaign_rules.clone(),
        5 => ed.campaign_notes.clone(),
        _ => ed.campaign_new_cards.clone(),
    }
}

/// Muestra en el panel los metadatos de la campaña y la lista de misiones que
/// contiene su carpeta.
fn draw_campaign_body(ed: &EditorState, body: Rect) {
    use macroquad::prelude::*;
    crate::gfx::menu::text(
        "DATOS DE LA CAMPAÑA",
        body.x,
        body.y + 18.0,
        16.0,
        crate::gfx::theme::active().gold,
    );
    let slug = ed.campaign_slug().unwrap_or_else(|_| ed.name.clone());
    let missions = crate::map::campaign::missions_in_folder(&slug);
    let mut y = body.y + 36.0;
    let folder_line = format!(
        "Carpeta: maps/{}/ · {} misión(es) · archivo campana.txt",
        slug,
        missions.len()
    );
    for line in crate::gfx::menu::wrap_all(&folder_line, body.w, 11) {
        crate::gfx::menu::text(
            &line,
            body.x,
            y,
            11.0,
            crate::gfx::theme::active().text_muted,
        );
        y += 14.0;
    }
    let help = if let Some(edit) = &ed.campaign_edit {
        let name = match edit.field {
            0 => "Carpeta",
            1 => "Título",
            2 => "Descripción",
            3 => "Historia",
            4 => "Reglas nuevas",
            5 => "Notas",
            _ => "Cartas nuevas",
        };
        format!(
            "Editando {name} · Enter confirmar{} · Esc cancelar",
            if edit.field >= 2 {
                " · Mayús+Enter nueva línea"
            } else {
                ""
            }
        )
    } else {
        "↑↓ campo · 1 Carpeta · 2 Título · 3 Descripción · 4 Historia · 5 Reglas · 6 Notas · 7 Cartas · N nueva misión · Enter guardar"
            .to_string()
    };
    for line in crate::gfx::menu::wrap_all(&help, body.w, 11) {
        crate::gfx::menu::text(
            &line,
            body.x,
            y,
            11.0,
            crate::gfx::theme::active().text_muted,
        );
        y += 14.0;
    }
    y += 4.0;
    let labels = [
        "1. Carpeta",
        "2. Título",
        "3. Descripción",
        "4. Historia",
        "5. Reglas nuevas",
        "6. Notas",
        "7. Cartas nuevas",
    ];
    let bottom = body.y + body.h - 4.0;
    for (i, label) in labels.iter().enumerate() {
        let value = campaign_field_value(ed, i);
        let selected = ed.campaign_field == i;
        let editing = ed.campaign_edit.as_ref().filter(|e| e.field as usize == i);
        let shown = if let Some(edit) = editing {
            format!("{}_", edit.buffer)
        } else if value.trim().is_empty() {
            "(vacío)".to_string()
        } else if i == 0 {
            format!("maps/{}/", ed.name)
        } else {
            value.clone()
        };
        let all_lines = crate::gfx::menu::wrap_all(&shown, body.w - 14.0, 12);
        let max_lines = if i == 3 || i == 4 { 2 } else { 1 };
        let lines: Vec<String> = if all_lines.len() > max_lines {
            if editing.is_some() {
                all_lines
                    .iter()
                    .rev()
                    .take(max_lines)
                    .rev()
                    .cloned()
                    .collect()
            } else {
                let mut v: Vec<String> = all_lines
                    .iter()
                    .take(max_lines.saturating_sub(1))
                    .cloned()
                    .collect();
                v.push("…".to_string());
                v
            }
        } else {
            all_lines
        };
        let block_h = 18.0 + lines.len() as f32 * 14.0 + 4.0;
        if y + block_h > bottom {
            break;
        }
        if selected || editing.is_some() {
            draw_rectangle(
                body.x,
                y - 2.0,
                body.w,
                block_h,
                Color::new(0.17, 0.15, 0.13, 1.0),
            );
            draw_rectangle_lines(
                body.x,
                y - 2.0,
                body.w,
                block_h,
                1.0,
                crate::gfx::theme::active().gold,
            );
        }
        crate::gfx::menu::text(
            &format!("{} {}", if selected { ">" } else { " " }, label),
            body.x + 6.0,
            y + 12.0,
            12.0,
            crate::gfx::theme::active().gold,
        );
        let is_folder_locked = i == 0 && ed.loaded_path.is_some();
        let color = if editing.is_some() {
            crate::gfx::theme::active().gold
        } else if value.trim().is_empty() || is_folder_locked {
            crate::gfx::theme::active().text_muted
        } else {
            WHITE
        };
        let mut ty = y + 14.0;
        for line in lines {
            crate::gfx::menu::text(&line, body.x + 12.0, ty + 11.0, 12.0, color);
            ty += 14.0;
        }
        y += block_h + 4.0;
    }
    y += 4.0;
    if y + 40.0 <= bottom {
        crate::gfx::menu::text(
            &format!("MISIONES EN LA CARPETA ({})", missions.len()),
            body.x,
            y + 14.0,
            13.0,
            crate::gfx::theme::active().gold,
        );
        y += 24.0;
        if missions.is_empty() {
            crate::gfx::menu::text(
                "Todavía no hay misiones. Pulsa N para crear mision01.txt.",
                body.x,
                y + 12.0,
                12.0,
                crate::gfx::theme::active().text_muted,
            );
        } else {
            let next_slot = crate::map::campaign::next_mission_slot(&slug);
            for (num, name) in &missions {
                if y + 16.0 > bottom {
                    break;
                }
                let marker = if *num == ed.mission_slot && ed.loaded_path.is_some() {
                    ">"
                } else {
                    " "
                };
                let label = format!("{marker} {name}");
                crate::gfx::menu::text(&label, body.x + 4.0, y + 12.0, 12.0, WHITE);
                y += 17.0;
            }
            if y + 16.0 <= bottom {
                crate::gfx::menu::text(
                    &format!("N: añadir misión (se propone mision{next_slot:02}.txt)"),
                    body.x,
                    y + 12.0,
                    11.0,
                    crate::gfx::theme::active().text_muted,
                );
            }
        }
    }
}

/// Pasa del panel de campaña a editar una misión nueva dentro de la misma
/// carpeta, conservando los metadatos de campaña.
fn start_campaign_mission(ed: &mut EditorState) {
    let slug = match ed.campaign_slug() {
        Ok(slug) => slug,
        Err(err) => {
            ed.status = err;
            return;
        }
    };
    let slot = crate::map::campaign::next_mission_slot(&slug);
    start_campaign_mission_with_slot(ed, &slug, slot);
}

fn start_campaign_mission_with_slot(ed: &mut EditorState, slug: &str, slot: u32) {
    let mut next = EditorState::new();
    next.kind = EditorKind::Campaign;
    next.name = ed.name.clone();
    next.mission_slot = slot;
    next.campaign_title = ed.campaign_title.clone();
    next.campaign_description = ed.campaign_description.clone();
    next.campaign_story = ed.campaign_story.clone();
    next.campaign_rules = ed.campaign_rules.clone();
    next.campaign_notes = ed.campaign_notes.clone();
    next.campaign_new_cards = ed.campaign_new_cards.clone();
    next.campaign_name_auto = ed.campaign_name_auto;
    next.campaign_meta_owned = ed.campaign_meta_owned;
    next.step = EditorStep::Size;
    let title = if ed.campaign_title.trim().is_empty() {
        slug.to_string()
    } else {
        ed.campaign_title.trim().to_string()
    };
    next.status = format!(
        "Nueva misión {slot:02} de la campaña «{title}»: elige tamaño y edita el mapa. Se guardará en maps/{slug}/mision{slot:02}.txt.",
    );
    *ed = next;
}

fn draw_mission_body(ed: &EditorState, body: Rect) {
    use macroquad::prelude::*;
    crate::gfx::menu::text(
        "MISIÓN: TÍTULO, DESCRIPCIÓN Y NOTAS",
        body.x,
        body.y + 18.0,
        16.0,
        crate::gfx::theme::active().gold,
    );
    let mut y = body.y + 40.0;
    let help = if let Some(edit) = &ed.mission_edit {
        let name = match edit.field {
            0 => "Título",
            1 => "Descripción",
            2 => "Objetivo",
            _ => "Notas",
        };
        format!(
            "Editando {name} · Enter confirmar{} · Esc cancelar",
            if edit.field == 1 || edit.field == 3 {
                " · Mayús+Enter nueva línea"
            } else {
                ""
            }
        )
    } else {
        "↑↓ elegir campo · 1 Título · 2 Descripción · 3 Objetivo · 4 Notas · Enter guardar"
            .to_string()
    };
    for line in crate::gfx::menu::wrap_all(&help, body.w, 12) {
        crate::gfx::menu::text(
            &line,
            body.x,
            y,
            12.0,
            crate::gfx::theme::active().text_muted,
        );
        y += 15.0;
    }
    y += 6.0;
    let labels = ["1. Título", "2. Descripción", "3. Objetivo", "4. Notas"];
    let values = [
        ed.mission_title.as_str(),
        ed.mission_description.as_str(),
        ed.mission_objective.as_str(),
        ed.mission_notes.as_str(),
    ];
    let bottom = body.y + body.h - 4.0;
    for (i, (label, value)) in labels.iter().zip(values).enumerate() {
        if y + 24.0 > bottom {
            break;
        }
        let selected = ed.mission_field == i;
        let editing = ed.mission_edit.as_ref().filter(|e| e.field as usize == i);
        let shown = if let Some(edit) = editing {
            format!("{}_", edit.buffer)
        } else if value.trim().is_empty() {
            "(vacío)".to_string()
        } else {
            value.to_string()
        };
        let all_lines = crate::gfx::menu::wrap_all(&shown, body.w - 14.0, 13);
        let available_lines = (((bottom - y - 26.0) / 16.0).floor() as usize).max(1);
        let max_lines = if i == 0 { 2 } else { 5 }.min(available_lines);
        let lines: Vec<String> = if all_lines.len() > max_lines {
            if editing.is_some() {
                all_lines
                    .iter()
                    .rev()
                    .take(max_lines)
                    .rev()
                    .cloned()
                    .collect()
            } else {
                let mut v: Vec<String> = all_lines
                    .iter()
                    .take(max_lines.saturating_sub(1))
                    .cloned()
                    .collect();
                v.push("…".to_string());
                v
            }
        } else {
            all_lines
        };
        let block_h = 22.0 + lines.len() as f32 * 16.0 + 6.0;
        if selected || editing.is_some() {
            draw_rectangle(
                body.x,
                y - 2.0,
                body.w,
                block_h.min(bottom - y + 2.0),
                Color::new(0.17, 0.15, 0.13, 1.0),
            );
            draw_rectangle_lines(
                body.x,
                y - 2.0,
                body.w,
                block_h.min(bottom - y + 2.0),
                1.0,
                crate::gfx::theme::active().gold,
            );
        }
        crate::gfx::menu::text(
            &format!("{} {}", if selected { ">" } else { " " }, label),
            body.x + 6.0,
            y + 15.0,
            13.0,
            crate::gfx::theme::active().gold,
        );
        y += 22.0;
        let color = if editing.is_some() {
            crate::gfx::theme::active().gold
        } else if value.trim().is_empty() {
            crate::gfx::theme::active().text_muted
        } else {
            WHITE
        };
        for line in lines {
            if y > bottom - 2.0 {
                break;
            }
            crate::gfx::menu::text(&line, body.x + 12.0, y + 12.0, 13.0, color);
            y += 16.0;
        }
        y += 9.0;
    }
}

fn exit_requirement_token(req: &crate::map::ExitRequirement) -> Option<String> {
    use crate::map::ExitRequirement;
    match req {
        ExitRequirement::Free => None,
        ExitRequirement::KillAll => Some("requiere=kill_all".to_string()),
        ExitRequirement::Objective => Some("requiere=objetivo".to_string()),
        ExitRequirement::Item(item) => Some(format!("requiere=objeto:{item}")),
    }
}

fn exit_requirement_label(req: &crate::map::ExitRequirement) -> String {
    use crate::map::ExitRequirement;
    match req {
        ExitRequirement::Free => "Libre".to_string(),
        ExitRequirement::KillAll => "Matar a todos".to_string(),
        ExitRequirement::Objective => "Objetivo cumplido".to_string(),
        ExitRequirement::Item(item) => format!("Objeto/llave: {item}"),
    }
}

fn first_key_in_loaded_map(map: &crate::map::Map) -> Option<String> {
    for treasure in &map.special_treasures {
        if treasure.label.to_lowercase().contains("llave") && !treasure.label.trim().is_empty() {
            return Some(treasure.label.trim().to_string());
        }
    }
    for effect in &map.effects {
        for action in &effect.actions {
            if let crate::map::EffectAction::GiveKey(key) = action
                && !key.trim().is_empty()
            {
                return Some(key.trim().to_string());
            }
        }
    }
    for lock in &map.locks {
        let lower = lock.item.to_lowercase();
        let bypass = lower.starts_with("fortaleza")
            || lower.starts_with("fortificado")
            || lower.contains("oriental")
            || lower.contains("magia_mental");
        if !bypass && !lock.item.trim().is_empty() {
            return Some(lock.item.trim().to_string());
        }
    }
    None
}

fn mission_key_names(ed: &EditorState) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    let mut push = |key: &str| {
        let trimmed = key.trim();
        if !trimmed.is_empty() && !names.iter().any(|n| n.eq_ignore_ascii_case(trimmed)) {
            names.push(trimmed.to_string());
        }
    };
    push(&ed.mission_key);
    for treasure in &ed.treasures {
        if treasure.label.to_lowercase().contains("llave") {
            push(&treasure.label);
        }
    }
    for effect in &ed.effects {
        for action in &effect.actions {
            if let crate::map::EffectAction::GiveKey(key) = action {
                push(key);
            }
        }
    }
    for lock in &ed.locks {
        let lower = lock.item.to_lowercase();
        if !(lower.starts_with("fortaleza")
            || lower.starts_with("fortificado")
            || lower.contains("oriental")
            || lower.contains("magia_mental"))
        {
            push(&lock.item);
        }
    }
    names
}

fn open_door_lock_selector(ed: &mut EditorState, door_index: usize) {
    let Some(door) = ed.doors.get(door_index).cloned() else {
        ed.status = "Puerta no encontrada.".to_string();
        return;
    };
    let current = ed
        .locks
        .iter()
        .find(|lock| lock.x == door.x && lock.y == door.y && lock.dir == door.dir)
        .map(|lock| lock.item.clone());
    let mut options = vec![
        SelectorOption {
            value: String::new(),
            label: "Sin cerradura".to_string(),
        },
        SelectorOption {
            value: "fortificado".to_string(),
            label: "Fortificado (2 dados rojos < Cuerpo)".to_string(),
        },
        SelectorOption {
            value: "puerta_oriental".to_string(),
            label: "Puerta Oriental (tirada de Mente)".to_string(),
        },
    ];
    for key in mission_key_names(ed) {
        let lower = key.to_lowercase();
        if lower == "fortificado" || lower == "puerta_oriental" {
            continue;
        }
        let label = if key.eq_ignore_ascii_case(&ed.mission_key) {
            format!("Llave actual: {key}")
        } else {
            format!("Llave: {key}")
        };
        if !options
            .iter()
            .any(|opt| opt.value.eq_ignore_ascii_case(&key))
        {
            options.push(SelectorOption { value: key, label });
        }
    }
    open_selector(
        ed,
        format!(
            "Cerradura de puerta ({}, {}) borde {}",
            door.x,
            door.y,
            if door.dir == 0 { "E" } else { "S" }
        ),
        options,
        current.as_deref(),
        false,
        SelectorPurpose::DoorLockKey { index: door_index },
    );
}

fn next_effect_id(ed: &EditorState, base: &str) -> String {
    let mut clean = String::new();
    for ch in base.trim().to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            clean.push(ch);
        } else if !clean.ends_with('_') {
            clean.push('_');
        }
    }
    let base = clean.trim_matches('_');
    let base = if base.is_empty() { "efecto" } else { base };
    if !ed.effects.iter().any(|e| e.id == base) {
        return base.to_string();
    }
    (2..1000)
        .map(|n| format!("{base}_{n}"))
        .find(|id| !ed.effects.iter().any(|e| e.id == *id))
        .unwrap_or_else(|| format!("{base}_nuevo"))
}

fn objective_template_text(_ed: &EditorState, index: usize) -> &'static str {
    match index {
        0 => "Derrota al jefe de la misión.",
        1 => "Consigue el objeto de misión y llega a la salida.",
        2 => "Escapa por la salida.",
        3 => "Sobrevive y elimina a todos los enemigos.",
        4 => "Rescata al PNJ y llega a la salida.",
        _ => "Cumple el objetivo de la misión.",
    }
}

fn looks_like_template_objective(text: &str) -> bool {
    let t = text.trim();
    t.is_empty()
        || t.starts_with("Derrota al jefe")
        || t.starts_with("Consigue el objeto")
        || t.starts_with("Consigue «")
        || t.starts_with("Escapa por la salida")
        || t.starts_with("Sobrevive")
        || t.starts_with("Rescata al PNJ")
}

fn objective_template_index(ed: &EditorState) -> usize {
    let text = ed.mission_objective.trim();
    if text.starts_with("Derrota al jefe") {
        0
    } else if text.starts_with("Consigue el objeto") || text.starts_with("Consigue «") {
        1
    } else if text.starts_with("Escapa por la salida") {
        2
    } else if text.starts_with("Sobrevive") {
        3
    } else if text.starts_with("Rescata al PNJ") {
        4
    } else {
        use crate::map::ExitRequirement;
        match ed.exit_requires {
            ExitRequirement::KillAll => 0,
            ExitRequirement::Item(_) => 1,
            ExitRequirement::Free => 2,
            ExitRequirement::Objective => 4,
        }
    }
}

fn apply_objective_template(ed: &mut EditorState, index: usize) {
    use crate::map::ExitRequirement;
    ed.push_history();
    let default_text = objective_template_text(ed, index);
    if looks_like_template_objective(&ed.mission_objective) {
        ed.mission_objective = default_text.to_string();
    }
    match index {
        0 => ed.exit_requires = ExitRequirement::KillAll,
        1 => {
            let item = match &ed.exit_requires {
                ExitRequirement::Item(item) if !item.trim().is_empty() => item.clone(),
                _ => {
                    if ed.mission_key.trim().is_empty() {
                        "Llave de la misión".to_string()
                    } else {
                        ed.mission_key.trim().to_string()
                    }
                }
            };
            ed.mission_key = item.clone();
            ed.exit_requires = ExitRequirement::Item(item);
        }
        2 => ed.exit_requires = ExitRequirement::Free,
        3 => ed.exit_requires = ExitRequirement::KillAll,
        _ => ed.exit_requires = ExitRequirement::Objective,
    }
    ed.logic_field = index.min(2);
    ed.status = format!(
        "Objetivo rápido: {} · salida: {}",
        match index {
            0 => "derrotar al jefe",
            1 => "conseguir objeto",
            2 => "escapar",
            3 => "sobrevivir",
            _ => "rescatar PNJ",
        },
        exit_requirement_label(&ed.exit_requires)
    );
}

fn set_exit_requirement_choice(ed: &mut EditorState, choice: usize) {
    use crate::map::ExitRequirement;
    ed.push_history();
    match choice {
        0 => ed.exit_requires = ExitRequirement::Free,
        1 => ed.exit_requires = ExitRequirement::KillAll,
        2 => ed.exit_requires = ExitRequirement::Objective,
        _ => {
            let item = match &ed.exit_requires {
                ExitRequirement::Item(item) if !item.trim().is_empty() => item.clone(),
                _ => {
                    if ed.mission_key.trim().is_empty() {
                        "Llave de la misión".to_string()
                    } else {
                        ed.mission_key.trim().to_string()
                    }
                }
            };
            ed.mission_key = item.clone();
            ed.exit_requires = ExitRequirement::Item(item);
        }
    }
    ed.status = format!(
        "Requisito de salida: {}.",
        exit_requirement_label(&ed.exit_requires)
    );
}

fn cycle_exit_requirement(ed: &mut EditorState) {
    let next = match ed.exit_requires {
        crate::map::ExitRequirement::Free => 1,
        crate::map::ExitRequirement::KillAll => 2,
        crate::map::ExitRequirement::Objective => 3,
        crate::map::ExitRequirement::Item(_) => 0,
    };
    set_exit_requirement_choice(ed, next);
}

fn handle_door_lock_key(ed: &mut EditorState) {
    match ed.selected() {
        Some(EditorSelection {
            kind: SelectionKind::Door,
            index,
        }) => open_door_lock_selector(ed, index),
        _ => {
            ed.status =
                "Selecciona una puerta (clic derecho en Pintar o clic en Entidades) para cerrarla con llave."
                    .to_string();
        }
    }
}

fn selected_target_room(ed: &EditorState) -> Option<u32> {
    match ed.selected()? {
        EditorSelection {
            kind: SelectionKind::Furniture,
            index,
        } => {
            let f = ed.furniture.get(index)?;
            let room = ed.room_id_at(f.x, f.y);
            (room > 0).then_some(room)
        }
        EditorSelection {
            kind: SelectionKind::Monster,
            index,
        } => {
            let m = ed.monsters.get(index)?;
            let room = ed.room_id_at(m.x, m.y);
            (room > 0).then_some(room)
        }
        EditorSelection {
            kind: SelectionKind::Door,
            index,
        } => {
            let d = ed.doors.get(index)?;
            let room = ed
                .room_id_at(d.x, d.y)
                .max(ed.room_id_at(d.x + 1, d.y))
                .max(ed.room_id_at(d.x, d.y + 1));
            (room > 0).then_some(room)
        }
        EditorSelection {
            kind: SelectionKind::RoomTile,
            index,
        } => ed.room_tiles.get(index).map(|rt| rt.room),
        EditorSelection {
            kind: SelectionKind::Tile,
            index,
        } => ed
            .tile_index_coords(index)
            .map(|(x, y)| ed.room_id_at(x, y))
            .filter(|room| *room > 0),
        _ => None,
    }
}

fn selected_label(ed: &EditorState) -> String {
    match ed.selected() {
        Some(sel) => format!(
            "{} en {:?}",
            ed.selection_label(sel),
            ed.selected_anchor(sel)
                .map(|(x, y)| format!("({x},{y})"))
                .unwrap_or_else(|| "(?)".to_string())
        ),
        None => "ninguna".to_string(),
    }
}

fn assign_key_to_selected_furniture(ed: &mut EditorState) -> Result<(), String> {
    let key = ed.mission_key.trim().to_string();
    if key.is_empty() {
        return Err("Escribe primero una llave/objeto actual (K).".into());
    }
    if !key.to_lowercase().contains("llave") {
        return Err(
            "Para asignar a un mueble/sala el nombre debe contener «llave» (p. ej. Llave de Cobre)."
                .to_string(),
        );
    }
    let Some(sel) = ed.selected() else {
        return Err("Selecciona un mueble en Pintar/Entidades y vuelve a Lógica.".into());
    };
    if sel.kind != SelectionKind::Furniture {
        return Err("La selección actual no es un mueble.".into());
    }
    let Some(f) = ed.furniture.get(sel.index).cloned() else {
        return Err("Mueble no encontrado.".into());
    };
    let room = ed.room_id_at(f.x, f.y);
    if room == 0 {
        return Err("El mueble está en pasillo; colócalo en una sala o usa E (efecto).".into());
    }
    ed.push_history();
    if let Some(existing) = ed
        .treasures
        .iter_mut()
        .find(|t| t.room == room && t.label.eq_ignore_ascii_case(&key))
    {
        existing.label = key.clone();
    } else {
        let tr = empty_treasure(room, &key);
        ed.treasures.push(tr);
        ed.treasure_index = ed.treasures.len() - 1;
    }
    ed.status = format!(
        "Llave «{key}» asignada como tesoro de la sala {room} (mueble {}).",
        f.name
    );
    Ok(())
}

fn assign_key_to_selected_enemy(ed: &mut EditorState) -> Result<(), String> {
    let key = ed.mission_key.trim().to_string();
    if key.is_empty() {
        return Err("Escribe primero una llave/objeto actual (K).".into());
    }
    let Some(sel) = ed.selected() else {
        return Err("Selecciona un enemigo en Pintura/Entidades y vuelve a Lógica.".into());
    };
    if sel.kind != SelectionKind::Monster {
        return Err("La selección actual no es un enemigo.".into());
    }
    let Some(m) = ed.monsters.get(sel.index).cloned() else {
        return Err("Enemigo no encontrado.".into());
    };
    let enemy_name = ed
        .monster_meta
        .get(&(m.x, m.y, m.race.clone()))
        .map(|meta| {
            meta.extra
                .split(',')
                .find_map(|part| {
                    let (k, v) = part.split_once('=')?;
                    k.trim()
                        .eq_ignore_ascii_case("nombre")
                        .then(|| v.trim().to_string())
                })
                .filter(|name| !name.is_empty())
                .unwrap_or_else(|| m.race.clone())
        })
        .unwrap_or_else(|| m.race.clone());
    let room = ed.room_id_at(m.x, m.y);
    let id = next_effect_id(ed, &format!("dar_{}", key));
    ed.push_history();
    ed.effects.push(MissionEffect {
        id: id.clone(),
        trigger: EffectTrigger::Kill,
        room: (room > 0).then_some(room),
        requires: vec![EffectCondition::EnemyName(enemy_name.clone())],
        actions: vec![
            EffectAction::Message(format!("{enemy_name} suelta {key}.")),
            EffectAction::GiveKey(key.clone()),
        ],
        repeat: false,
        trigger_cell: None,
        trigger_radius: 0,
    });
    ed.status = format!("Efecto '{id}': {enemy_name} suelta «{key}» al morir.");
    Ok(())
}

fn create_key_effect(ed: &mut EditorState) -> Result<(), String> {
    let key = ed.mission_key.trim().to_string();
    if key.is_empty() {
        return Err("Escribe primero una llave/objeto actual (K).".into());
    }
    let room = selected_target_room(ed).or_else(|| {
        ed.effective_room_ids()
            .iter()
            .flatten()
            .copied()
            .find(|room| *room > 0)
    });
    let Some(room) = room else {
        return Err("No hay salas en el mapa para el efecto.".into());
    };
    let id = next_effect_id(ed, &format!("dar_{}", key));
    ed.push_history();
    ed.effects.push(MissionEffect {
        id: id.clone(),
        trigger: EffectTrigger::SearchTreasure,
        room: Some(room),
        requires: Vec::new(),
        actions: vec![
            EffectAction::Message(format!("¡Encontráis {key}!")),
            EffectAction::GiveKey(key.clone()),
        ],
        repeat: false,
        trigger_cell: None,
        trigger_radius: 0,
    });
    ed.status = format!("Efecto '{id}': al buscar tesoro en la sala {room} se entrega «{key}».");
    Ok(())
}

fn logic_template_rects(body: Rect) -> [Rect; 5] {
    use macroquad::prelude::*;
    let gap = 4.0;
    let w = ((body.w - gap * 4.0) / 5.0).max(24.0);
    let y = body.y + 48.0;
    std::array::from_fn(|i| Rect::new(body.x + i as f32 * (w + gap), y, w, 26.0))
}

fn logic_exit_rects(body: Rect) -> [Rect; 4] {
    use macroquad::prelude::*;
    let gap = 4.0;
    let w = ((body.w - gap * 3.0) / 4.0).max(30.0);
    let y = body.y + 94.0;
    std::array::from_fn(|i| Rect::new(body.x + i as f32 * (w + gap), y, w, 26.0))
}

fn logic_field_rects(body: Rect) -> [Rect; 3] {
    use macroquad::prelude::*;
    std::array::from_fn(|i| Rect::new(body.x, body.y + 134.0 + i as f32 * 38.0, body.w, 34.0))
}

fn logic_action_rects(body: Rect) -> [Rect; 4] {
    use macroquad::prelude::*;
    let gap = 4.0;
    let w = ((body.w - gap) / 2.0).max(60.0);
    let y0 = body.y + 272.0;
    std::array::from_fn(|i| {
        let row = i / 2;
        let col = i % 2;
        Rect::new(
            body.x + col as f32 * (w + gap),
            y0 + row as f32 * 31.0,
            w,
            27.0,
        )
    })
}

fn draw_logic_body(ed: &EditorState, body: Rect) {
    use macroquad::prelude::*;
    crate::gfx::menu::text(
        "OBJETIVOS Y LÓGICA DE LA MISIÓN",
        body.x,
        body.y + 18.0,
        16.0,
        crate::gfx::theme::active().gold,
    );
    crate::gfx::menu::text(
        "TIPO DE OBJETIVO (clic o teclas 1-5)",
        body.x,
        body.y + 40.0,
        11.0,
        crate::gfx::theme::active().text_muted,
    );
    let mp = vec2(mouse_position().0, mouse_position().1);
    let active_template = objective_template_index(ed);
    let template_labels = [
        "1 Jefe",
        "2 Objeto",
        "3 Escapar",
        "4 Sobrevivir",
        "5 Rescatar",
    ];
    for (i, rect) in logic_template_rects(body).iter().enumerate() {
        let active = i == active_template;
        let hover = point_in_rect(*rect, mp);
        draw_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if active {
                Color::new(0.28, 0.23, 0.14, 1.0)
            } else if hover {
                crate::gfx::theme::active().panel_hi
            } else {
                Color::new(0.09, 0.08, 0.13, 1.0)
            },
        );
        draw_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if active { 2.0 } else { 1.0 },
            if active {
                crate::gfx::theme::active().gold
            } else {
                crate::gfx::theme::active().bronze
            },
        );
        let label = crate::gfx::menu::ellipsis(template_labels[i], rect.w - 4.0, 10);
        crate::gfx::menu::text_centered(
            &label,
            rect.x + rect.w / 2.0,
            rect.y + 17.0,
            10.0,
            if active {
                crate::gfx::theme::active().gold
            } else {
                WHITE
            },
        );
    }
    crate::gfx::menu::text(
        "REQUISITO DE SALIDA (R o clic)",
        body.x,
        body.y + 86.0,
        11.0,
        crate::gfx::theme::active().text_muted,
    );
    let active_exit = match ed.exit_requires {
        crate::map::ExitRequirement::Free => 0,
        crate::map::ExitRequirement::KillAll => 1,
        crate::map::ExitRequirement::Objective => 2,
        crate::map::ExitRequirement::Item(_) => 3,
    };
    let exit_labels = ["Libre", "Matar a todos", "Objetivo", "Objeto/llave"];
    for (i, rect) in logic_exit_rects(body).iter().enumerate() {
        let active = i == active_exit;
        let hover = point_in_rect(*rect, mp);
        draw_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if active {
                Color::new(0.28, 0.23, 0.14, 1.0)
            } else if hover {
                crate::gfx::theme::active().panel_hi
            } else {
                Color::new(0.08, 0.07, 0.12, 1.0)
            },
        );
        draw_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if active { 2.0 } else { 1.0 },
            if active {
                crate::gfx::theme::active().gold
            } else {
                crate::gfx::theme::active().bronze
            },
        );
        let label = crate::gfx::menu::ellipsis(exit_labels[i], rect.w - 4.0, 10);
        crate::gfx::menu::text_centered(
            &label,
            rect.x + rect.w / 2.0,
            rect.y + 17.0,
            10.0,
            if active {
                crate::gfx::theme::active().gold
            } else {
                WHITE
            },
        );
    }
    let item_text = match &ed.exit_requires {
        crate::map::ExitRequirement::Item(item) => item.clone(),
        _ => "(no requerido)".to_string(),
    };
    let field_labels = [
        "T · Texto del objetivo",
        "I · Objeto/llave de salida",
        "K · Llave/objeto actual",
    ];
    let field_values = [
        ed.mission_objective.clone(),
        item_text,
        ed.mission_key.clone(),
    ];
    for (i, rect) in logic_field_rects(body).iter().enumerate() {
        let selected = ed.logic_field == i;
        let editing = ed.logic_edit.as_ref().filter(|e| e.field as usize == i);
        let shown = if let Some(edit) = editing {
            format!("{}_", edit.buffer)
        } else if field_values[i].trim().is_empty() {
            "(vacío)".to_string()
        } else {
            field_values[i].clone()
        };
        draw_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if selected || editing.is_some() {
                Color::new(0.17, 0.15, 0.13, 1.0)
            } else {
                Color::new(0.09, 0.08, 0.13, 0.85)
            },
        );
        draw_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if selected || editing.is_some() {
                1.5
            } else {
                1.0
            },
            if selected || editing.is_some() {
                crate::gfx::theme::active().gold
            } else {
                crate::gfx::theme::active().bronze
            },
        );
        crate::gfx::menu::text(
            field_labels[i],
            rect.x + 6.0,
            rect.y + 13.0,
            10.0,
            crate::gfx::theme::active().text_muted,
        );
        let label = crate::gfx::menu::ellipsis(&shown, rect.w - 12.0, 12);
        crate::gfx::menu::text(
            &label,
            rect.x + 6.0,
            rect.y + 28.0,
            12.0,
            if editing.is_some() {
                crate::gfx::theme::active().gold
            } else if field_values[i].trim().is_empty() {
                crate::gfx::theme::active().text_muted
            } else {
                WHITE
            },
        );
    }
    crate::gfx::menu::text(
        &format!("ASIGNAR LLAVE/OBJETO · selección: {}", selected_label(ed)),
        body.x,
        body.y + 264.0,
        10.0,
        crate::gfx::theme::active().text_muted,
    );
    let action_labels = [
        "M · A mueble/sala",
        "N · A enemigo",
        "E · Crear efecto",
        "L · Cerradura de puerta",
    ];
    for (i, rect) in logic_action_rects(body).iter().enumerate() {
        let hover = point_in_rect(*rect, mp);
        draw_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if hover {
                crate::gfx::theme::active().panel_hi
            } else {
                Color::new(0.10, 0.09, 0.14, 1.0)
            },
        );
        draw_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            1.0,
            if hover {
                crate::gfx::theme::active().gold
            } else {
                crate::gfx::theme::active().bronze
            },
        );
        let label = crate::gfx::menu::ellipsis(action_labels[i], rect.w - 6.0, 11);
        crate::gfx::menu::text(
            &label,
            rect.x + 5.0,
            rect.y + 18.0,
            11.0,
            if hover {
                crate::gfx::theme::active().gold
            } else {
                WHITE
            },
        );
    }
    let mut y = body.y + 344.0;
    let bottom = body.y + body.h - 4.0;
    crate::gfx::menu::text(
        "SALIDA Y CERRADURAS",
        body.x,
        y,
        13.0,
        crate::gfx::theme::active().gold,
    );
    y += 18.0;
    let exit_line = match ed.exit {
        Some((x, y)) => format!(
            "Salida en ({x}, {y}) · requisito: {}",
            exit_requirement_label(&ed.exit_requires)
        ),
        None => "Sin salida [EXIT] marcada (pincel Salida, tecla S).".to_string(),
    };
    for line in crate::gfx::menu::wrap_all(&exit_line, body.w, 12) {
        if y + 14.0 > bottom {
            return;
        }
        crate::gfx::menu::text(&line, body.x, y, 12.0, WHITE);
        y += 15.0;
    }
    y += 4.0;
    if ed.locks.is_empty() {
        if y + 14.0 <= bottom {
            crate::gfx::menu::text(
                "Sin cerraduras. Selecciona una puerta en Pintar/Ent y pulsa K o L.",
                body.x,
                y,
                11.0,
                crate::gfx::theme::active().text_muted,
            );
        }
    } else {
        for lock in &ed.locks {
            if y + 14.0 > bottom {
                break;
            }
            let line = format!(
                "({}, {}) borde {} · {}",
                lock.x,
                lock.y,
                if lock.dir == 0 { "E" } else { "S" },
                lock.item
            );
            let line = crate::gfx::menu::ellipsis(&line, body.w, 11);
            crate::gfx::menu::text(&line, body.x + 4.0, y, 11.0, WHITE);
            y += 15.0;
        }
    }
    if y + 28.0 <= bottom {
        let help = "↑↓ campo · Enter editar · Esc volver a Misión. La selección de mueble/enemigo/puerta se conserva al entrar en Lógica.";
        for line in crate::gfx::menu::wrap_all(help, body.w, 10) {
            if y + 12.0 > bottom {
                break;
            }
            crate::gfx::menu::text(
                &line,
                body.x,
                y + 8.0,
                10.0,
                crate::gfx::theme::active().text_muted,
            );
            y += 13.0;
        }
    }
}

#[derive(Debug, Clone, Default)]
struct EditorReview {
    errors: Vec<String>,
    warnings: Vec<String>,
    suggestions: Vec<String>,
    metrics: Vec<String>,
}

fn add_unique_line(list: &mut Vec<String>, line: String) {
    if !line.is_empty() && !list.contains(&line) {
        list.push(line);
    }
}

/// Analiza la misión como lo haría un diseñador antes de probarla: errores
/// estructurales (`validate_map`), accesibilidad (`validate_reachability`),
/// sugerencias de conexión, avisos de ritmo/contenido y métricas del tablero.
fn editor_review(ed: &EditorState) -> EditorReview {
    let mut report = EditorReview::default();
    if ed.heroes.is_empty() {
        report
            .errors
            .push("Falta al menos un héroe (paso Entidades).".to_string());
    }
    let mut parsed: Option<crate::map::Map> = None;
    match ed.render_map() {
        Ok(text) => match crate::map::Map::parse_with_base(&text, "maps/editor_review.txt") {
            Ok(map) => parsed = Some(map),
            Err(err) => add_unique_line(
                &mut report.errors,
                format!("El mapa aún no se puede interpretar: {err}"),
            ),
        },
        Err(err) => {
            if !(ed.heroes.is_empty() && err.contains("héroe")) {
                add_unique_line(&mut report.errors, err);
            }
        }
    }

    let rooms: HashSet<u32> = ed
        .effective_room_ids()
        .iter()
        .flatten()
        .copied()
        .filter(|room| *room > 0)
        .collect();
    let floor_cells = ed.tiles.iter().filter(|t| matches!(t, Tile::Floor)).count();
    let corridor_cells = ed
        .effective_room_ids()
        .iter()
        .enumerate()
        .flat_map(|(y, row)| row.iter().enumerate().map(move |(x, r)| (x, y, *r)))
        .filter(|(x, y, room)| *room == 0 && !matches!(ed.tiles[y * ed.width + x], Tile::Wall))
        .count();
    let stair_cells = ed
        .tiles
        .iter()
        .filter(|t| matches!(t, Tile::Stairs))
        .count();
    let tile_traps = ed
        .tiles
        .iter()
        .filter(|t| matches!(t, Tile::Trap { .. } | Tile::Pit { .. }))
        .count();
    let furniture_traps = ed
        .furniture_extras
        .values()
        .filter(|v| v.contains("trampa="))
        .count();
    let solid_furniture = ed.furniture.iter().filter(|f| f.blocks_movement).count();
    let overlays = ed.furniture.len().saturating_sub(solid_furniture);
    let gold: u32 = ed.treasures.iter().map(|t| t.gold).sum();
    let threat: u32 = ed
        .monsters
        .iter()
        .map(|m| {
            let s = crate::entity::enemy::stats_for(&m.race);
            s.attack as u32 + s.defense as u32 + s.body as u32
        })
        .sum();

    report.metrics.push(format!(
        "Tablero {}×{} · {} salas · {} casillas de suelo · {} de pasillo",
        ed.width,
        ed.height,
        rooms.len(),
        floor_cells,
        corridor_cells
    ));
    report.metrics.push(format!(
        "Héroes {} · Enemigos {} (amenaza {}) · Errantes {}",
        ed.heroes.len(),
        ed.monsters.len(),
        threat,
        ed.wandering.len()
    ));
    report.metrics.push(format!(
        "Muebles sólidos {} · Items {} · Trampas/fosos {} ({} en muebles) · Escaleras {} casillas",
        solid_furniture,
        overlays,
        tile_traps + furniture_traps,
        furniture_traps,
        stair_cells
    ));
    report.metrics.push(format!(
        "Tesoros {} ({} oro) · Efectos {} · Losetas de sala {} · Puertas {} · Túneles {} · Trampillas {} · Entradas {}",
        ed.treasures.len(),
        gold,
        ed.effects.len(),
        ed.room_tiles.len(),
        ed.doors.len(),
        ed.tunnels.len(),
        ed.trapdoors.len(),
        ed.entries.len()
    ));

    if let Some(map) = parsed {
        for err in crate::map::validate_map(&map) {
            add_unique_line(&mut report.errors, err);
        }
        for warning in crate::map::validate_progression(&map) {
            add_unique_line(&mut report.warnings, warning);
        }
        let reach = crate::map::validate_reachability(&map);
        for err in &reach {
            add_unique_line(&mut report.warnings, format!("Accesibilidad: {err}"));
        }
        if !reach.is_empty() {
            for (x, y, dir) in crate::map::suggest_connections(&map).into_iter().take(4) {
                let side = if dir == 0 { "E" } else { "S" };
                add_unique_line(
                    &mut report.suggestions,
                    format!("Añade una puerta de borde en ({x}, {y}), borde {side}."),
                );
            }
            for (x, y) in crate::map::suggest_wall_breaks(&map).into_iter().take(4) {
                add_unique_line(
                    &mut report.suggestions,
                    format!("O abre un paso en el muro de ({x}, {y})."),
                );
            }
        }
        let heroes = map
            .entity_placements
            .iter()
            .filter(|p| p.entity.is_hero())
            .count();
        let enemies: Vec<(i32, i32, String)> = map
            .entity_placements
            .iter()
            .filter(|p| p.entity.is_enemy())
            .map(|p| {
                (
                    p.entity.position.x,
                    p.entity.position.y,
                    p.entity.identity.race.clone(),
                )
            })
            .collect();
        let exit_defined = map.exit.is_some() || map.objective_ends;
        if !exit_defined {
            add_unique_line(
                &mut report.warnings,
                "No hay salida [EXIT] ni objetivo final: define cómo termina la misión."
                    .to_string(),
            );
        }
        if map.stairs().is_empty() && map.entries.is_empty() {
            add_unique_line(
                &mut report.warnings,
                "No hay escalera ni entrada [ENTRY] para el punto de inicio.".to_string(),
            );
        }
        if enemies.is_empty() {
            add_unique_line(
                &mut report.warnings,
                "Sin enemigos: la misión no tiene combate.".to_string(),
            );
        } else if heroes > 0 && enemies.len() > heroes * 5 {
            add_unique_line(
                &mut report.warnings,
                format!(
                    "Densidad alta de enemigos: {} para {} héroe(s); revisa el equilibrio.",
                    enemies.len(),
                    heroes
                ),
            );
        }
        if ed.treasures.is_empty() && map.special_treasures.is_empty() {
            add_unique_line(
                &mut report.warnings,
                "Sin tesoros especiales: la misión no reparte recompensas fijas.".to_string(),
            );
        }
        if rooms.len() > 1 && ed.doors.is_empty() {
            add_unique_line(
                &mut report.warnings,
                "Hay varias salas pero ninguna puerta de borde.".to_string(),
            );
        }
        let start_cells: Vec<(i32, i32)> = {
            let stairs = map.stairs();
            if !stairs.is_empty() {
                stairs
            } else {
                map.entity_placements
                    .iter()
                    .filter(|p| p.entity.is_hero())
                    .map(|p| (p.entity.position.x, p.entity.position.y))
                    .collect()
            }
        };
        if let Some((ex, ey, _)) = enemies.iter().find(|(ex, ey, _)| {
            start_cells
                .iter()
                .any(|(sx, sy)| (ex - sx).abs() + (ey - sy).abs() <= 1)
        }) {
            add_unique_line(
                &mut report.warnings,
                format!("Hay un enemigo junto al inicio en ({ex}, {ey})."),
            );
        }
    }

    report
}

fn first_coordinate(text: &str) -> Option<(i32, i32)> {
    let start = text.find('(')?;
    let rest = &text[start + 1..];
    let end = rest.find(')')?;
    let inner = &rest[..end];
    let (x, y) = inner.split_once(',')?;
    Some((x.trim().parse().ok()?, y.trim().parse().ok()?))
}

fn draw_review_lines(
    body: Rect,
    y: &mut f32,
    lines: &[String],
    marker: &str,
    color: macroquad::prelude::Color,
    max_lines: usize,
    links: &mut Vec<(macroquad::prelude::Rect, i32, i32)>,
) {
    let line_h = (crate::gfx::menu::scaled(12.0) * 1.38).max(15.0);
    let text_base = crate::gfx::menu::scaled(12.0);
    let bottom = body.y + body.h - 2.0;
    for (idx, line) in lines.iter().enumerate() {
        if idx >= max_lines || *y + line_h > bottom {
            let remaining = lines.len().saturating_sub(idx);
            if remaining > 0 && *y + line_h <= bottom {
                crate::gfx::menu::text(
                    &format!("  ... y {remaining} más"),
                    body.x,
                    *y + text_base,
                    12.0,
                    color,
                );
                *y += line_h;
            }
            return;
        }
        let coord = first_coordinate(line);
        let wrapped = crate::gfx::menu::wrap_all(&format!("{marker} {line}"), body.w, 12);
        for (wi, text_line) in wrapped.iter().enumerate() {
            if *y + text_base > bottom {
                return;
            }
            if wi == 0
                && let Some((cx, cy)) = coord
            {
                links.push((
                    macroquad::prelude::Rect::new(body.x, *y, body.w, line_h),
                    cx,
                    cy,
                ));
            }
            crate::gfx::menu::text(text_line, body.x, *y + text_base, 12.0, color);
            *y += line_h;
        }
    }
}

/// Botones de la pantalla de guardado: guardar sin salir y guardar y jugar.
fn save_button_rects(body: Rect) -> [Rect; 2] {
    let gap = 8.0;
    let w = ((body.w - gap) / 2.0).max(40.0);
    let y = body.y + 98.0;
    [
        Rect::new(body.x, y, w, 34.0),
        Rect::new(body.x + w + gap, y, w, 34.0),
    ]
}

fn draw_save_body(ed: &mut EditorState, body: Rect) {
    use macroquad::prelude::*;
    let scaled = crate::gfx::menu::scaled;
    let line_h = |size: f32| (scaled(size) * 1.36).max(size + 2.0);
    crate::gfx::menu::text(
        "GUARDAR MISIÓN",
        body.x,
        body.y + scaled(16.0),
        16.0,
        crate::gfx::theme::active().gold,
    );
    crate::gfx::menu::text(
        "Nombre del archivo:",
        body.x,
        body.y + scaled(16.0) + line_h(12.0) + 4.0,
        12.0,
        crate::gfx::theme::active().text_muted,
    );
    let field = Rect::new(
        body.x,
        body.y + scaled(16.0) + line_h(12.0) + 10.0,
        body.w,
        38.0,
    );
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
        crate::gfx::theme::active().gold,
    );
    let target = ed.target_path().unwrap_or_else(|e| format!("({e})"));
    let target = crate::gfx::menu::ellipsis(&target, field.w - 20.0, 15);
    crate::gfx::menu::text(
        &target,
        field.x + 10.0,
        field.y + field.h * 0.5 + scaled(5.0),
        15.0,
        WHITE,
    );
    let rects = save_button_rects(body);
    let mp = vec2(mouse_position().0, mouse_position().1);
    for (rect, label, primary) in [
        (rects[0], "Guardar (Ctrl+S)", true),
        (rects[1], "Guardar y jugar", false),
    ] {
        let hover = point_in_rect(rect, mp);
        draw_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if hover || primary {
                crate::gfx::theme::active().panel_hi
            } else {
                crate::gfx::theme::active().panel
            },
        );
        draw_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            1.0,
            if primary {
                crate::gfx::theme::active().gold
            } else {
                crate::gfx::theme::active().bronze
            },
        );
        let label = crate::gfx::menu::ellipsis(label, rect.w - 8.0, 12);
        crate::gfx::menu::text_centered(
            &label,
            rect.x + rect.w / 2.0,
            rect.y + rect.h * 0.5 + scaled(4.0),
            12.0,
            if primary {
                WHITE
            } else {
                crate::gfx::theme::active().text_muted
            },
        );
    }
    let mut y = body.y + 142.0;
    let save_help = if ed.loaded_path.is_some() {
        "Ctrl+S guarda este archivo sin salir. Enter/F5 guarda y juega; F6 prueba sin guardar. Esc vuelve al menú.".to_string()
    } else {
        format!(
            "Tipo: {}. Nombre: letras, números, _ o -. Ctrl+S guarda sin salir; Enter/F5 guarda y juega; F6 prueba sin guardar.",
            ed.kind.label()
        )
    };
    for line in crate::gfx::menu::wrap_all(&save_help, body.w, 12) {
        crate::gfx::menu::text(
            &line,
            body.x,
            y + scaled(12.0),
            12.0,
            crate::gfx::theme::active().text_muted,
        );
        y += line_h(12.0);
    }
    if ed.kind == EditorKind::Campaign && ed.loaded_path.is_none() {
        let slug = ed.slug().unwrap_or_else(|_| "nombre".to_string());
        for line in crate::gfx::menu::wrap_all(
            &format!(
                "Campaña: maps/{slug}/mision{:02}.txt + campana.txt. Izq./Der. cambian el nº de misión (1-99).",
                ed.mission_slot.clamp(1, 99)
            ),
            body.w,
            12,
        ) {
            crate::gfx::menu::text(
                &line,
                body.x,
                y + scaled(12.0),
                12.0,
                crate::gfx::theme::active().text_muted,
            );
            y += line_h(12.0);
        }
    }
    let report = editor_review(ed);
    ed.review_links.clear();
    y += 8.0;
    if y + line_h(15.0) > body.y + body.h {
        return;
    }
    crate::gfx::menu::text(
        "REVISIÓN Y DISEÑO DE LA MISIÓN",
        body.x,
        y + scaled(15.0),
        15.0,
        crate::gfx::theme::active().gold,
    );
    y += line_h(15.0);
    let summary = match (report.errors.is_empty(), report.warnings.is_empty()) {
        (true, true) => "Sin errores ni avisos estructurales.".to_string(),
        (true, false) => format!(
            "Sin errores · {} aviso(s) de diseño.",
            report.warnings.len()
        ),
        (false, _) => format!(
            "{} error(es) · {} aviso(s). Corrígelos antes de jugar.",
            report.errors.len(),
            report.warnings.len()
        ),
    };
    let summary_color = if report.errors.is_empty() {
        if report.warnings.is_empty() {
            Color::new(0.55, 0.90, 0.60, 1.0)
        } else {
            Color::new(1.0, 0.82, 0.40, 1.0)
        }
    } else {
        Color::new(1.0, 0.50, 0.42, 1.0)
    };
    for line in crate::gfx::menu::wrap_all(&summary, body.w, 13) {
        if y + scaled(13.0) > body.y + body.h {
            return;
        }
        crate::gfx::menu::text(&line, body.x, y + scaled(13.0), 13.0, summary_color);
        y += line_h(13.0);
    }
    draw_review_lines(
        body,
        &mut y,
        &report.errors,
        "X",
        Color::new(1.0, 0.50, 0.42, 1.0),
        3,
        &mut ed.review_links,
    );
    draw_review_lines(
        body,
        &mut y,
        &report.warnings,
        "!",
        Color::new(1.0, 0.82, 0.40, 1.0),
        3,
        &mut ed.review_links,
    );
    draw_review_lines(
        body,
        &mut y,
        &report.suggestions,
        ">",
        Color::new(0.70, 0.82, 1.0, 1.0),
        3,
        &mut ed.review_links,
    );
    y += 4.0;
    if y + line_h(12.0) <= body.y + body.h {
        crate::gfx::menu::text(
            "MÉTRICAS",
            body.x,
            y + scaled(12.0),
            12.0,
            crate::gfx::theme::active().gold,
        );
        y += line_h(12.0);
    }
    draw_review_lines(
        body,
        &mut y,
        &report.metrics,
        "-",
        crate::gfx::theme::active().text_muted,
        6,
        &mut ed.review_links,
    );
}

/// Resultado del editor tras procesar input.
/// Resultado del editor tras procesar input.
pub enum EditorOutcome {
    /// Seguir editando.
    Continue,
    /// Volver al menú.
    Exit,
    /// Jugar la misión recién guardada.
    Play(String),
    /// Probar el borrador actual sin guardarlo como misión final.
    Playtest(String),
}

fn set_editor_step(ed: &mut EditorState, step: EditorStep) {
    if ed.step == step {
        return;
    }
    if step != EditorStep::Logic {
        ed.clear_selection();
    }
    ed.step = step;
    ed.effect_edit = None;
    ed.effect_cell_pick = None;
    ed.effect_edit_hold = None;
    ed.effect_req_scroll = 0;
    ed.effect_act_scroll = 0;
    ed.spawn_edit = None;
    ed.treasure_edit = None;
    ed.mission_edit = None;
    ed.logic_edit = None;
    ed.campaign_edit = None;
    ed.size_edit = None;
    ed.selector = None;
    ed.selector_hold_dir = 0;
    ed.palette_scroll = 0;
    ed.link_start = None;
    if step == EditorStep::Paint {
        ed.palette_category = if ed.entity_tool_active {
            PaletteCategory::for_tool(ed.tool)
        } else {
            PaletteCategory::for_brush(ed.brush)
        };
    }
}

fn ensure_palette_selection_visible(ed: &mut EditorState) {
    let layout = panel_layout(ed, ed.step);
    if PaletteCategory::for_step(ed.step).is_empty() {
        return;
    }
    let category = current_palette_category(ed);
    let entries = palette_entries_for_state(ed, category);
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
    ed.selection_mode = false;
    ed.entity_tool_active = false;
    ed.palette_category = PaletteCategory::for_brush(ed.brush);
    ensure_palette_selection_visible(ed);
}

fn sync_palette_to_tool(ed: &mut EditorState) {
    ed.selection_mode = false;
    ed.entity_tool_active = true;
    ed.palette_category = PaletteCategory::for_tool(ed.tool);
    ensure_palette_selection_visible(ed);
}

/// Gestiona clics/rueda sobre la pestaña de pasos y la paleta lateral.
fn handle_panel_input(ed: &mut EditorState, mp: Vec2, left_click: bool, wheel: f32) {
    let layout = panel_layout(ed, ed.step);
    if left_click
        && let Some(furniture) = selected_furniture_info(ed)
        && let Some(info) = layout.info
    {
        if point_in_rect(furniture_treasure_button_rect(info), mp) {
            open_furniture_treasure_selector(ed, furniture.index);
            return;
        }
        if point_in_rect(furniture_trap_button_rect(info), mp) {
            open_furniture_trap_selector(ed, furniture.index);
            return;
        }
    }
    if left_click {
        for (step, rect) in step_tab_rects(layout.header, ed.kind) {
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
                if *cat == PaletteCategory::RoomTiles {
                    ed.palette_category = *cat;
                    ed.room_tile_folder = None;
                    ed.palette_scroll = 0;
                } else if ed.palette_category != *cat {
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
    let entries = palette_entries_for_state(ed, category);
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

fn handle_effects_mouse(ed: &mut EditorState, mp: Vec2, left_click: bool, wheel: f32) {
    let body = panel_layout(ed, EditorStep::Effects).body;
    if ed.spawn_edit.is_some() {
        if left_click {
            let rects = spawn_editor_rects(body);
            if point_in_rect(rects.monster, mp) {
                open_spawn_race_selector(ed);
            } else if point_in_rect(rects.minus, mp) {
                adjust_spawn_count(ed, -1);
            } else if point_in_rect(rects.count, mp) {
                open_spawn_count_selector(ed);
            } else if point_in_rect(rects.plus, mp) {
                adjust_spawn_count(ed, 1);
            } else if point_in_rect(rects.undo, mp) {
                remove_last_spawn_placement(ed);
            } else if point_in_rect(rects.add_type, mp) {
                open_spawn_add_race_selector(ed);
            } else if point_in_rect(rects.confirm, mp) {
                commit_spawn_edit(ed);
            } else if point_in_rect(rects.cancel, mp) {
                cancel_spawn_edit(ed);
            } else if point_in_rect(rects.list, mp) {
                let Some(spawn) = ed.spawn_edit.as_ref() else {
                    return;
                };
                let max_rows = ((rects.list.h - 4.0) / 26.0).floor() as usize;
                for i in 0..spawn.groups.len().min(max_rows) {
                    if point_in_rect(spawn_group_row_rect(rects.list, i), mp) {
                        if let Some(spawn) = ed.spawn_edit.as_mut() {
                            spawn.active_group = i;
                            let g = &spawn.groups[i];
                            let label = spawn_race_label(&g.race);
                            let placed = spawn.placed_for_race(&g.race);
                            let count = g.count;
                            ed.status =
                                format!("Tipo activo: {label} · colocados {placed}/{count}.");
                        }
                        return;
                    }
                }
            }
        }
        return;
    }
    if left_click {
        for (i, rect) in effect_toolbar_rects(body).iter().enumerate() {
            if point_in_rect(*rect, mp) {
                match i {
                    0 => add_mission_effect(ed),
                    1 => open_effect_multi_add_selector(ed),
                    _ if !ed.effects.is_empty() => delete_selected_effect(ed),
                    _ => {}
                }
                return;
            }
        }
        let has_detail = ed.effect_darkness_selected || !ed.effects.is_empty();
        let total_entries = ed.effects.len() + 1;
        let list = effect_list_rect(body, has_detail);
        if point_in_rect(list, mp) {
            let (start, rows) = effect_list_visible(ed, list);
            for row in 0..rows {
                if point_in_rect(effect_list_card_rect(list, row), mp) {
                    let entry = start + row;
                    if entry >= total_entries {
                        return;
                    }
                    if entry == 0 {
                        ed.effect_darkness_selected = true;
                        ed.darkness_area_pick = false;
                        ed.effect_cell_pick = None;
                        ed.effect_edit = None;
                        ed.effect_edit_hold = None;
                        ed.status =
                            format!("Oscuridad seleccionada: {}.", effect_darkness_summary(ed));
                    } else {
                        let idx = entry - 1;
                        if idx < ed.effects.len() {
                            ed.effect_darkness_selected = false;
                            ed.darkness_area_pick = false;
                            ed.effect_index = idx;
                            ed.effect_cell_pick = None;
                            ed.effect_edit = None;
                            ed.effect_req_scroll = 0;
                            ed.effect_act_scroll = 0;
                            ed.status = format!("Efecto seleccionado: {}", ed.effects[idx].id);
                        }
                    }
                    return;
                }
            }
        }
        let detail = effect_detail_rect(body);
        if !point_in_rect(detail, mp) {
            return;
        }
        if ed.effect_darkness_selected {
            let (radius_rect, scope_rect) = effect_darkness_detail_rects(detail);
            if point_in_rect(radius_rect, mp) {
                open_effect_darkness_radius_selector(ed);
            } else if point_in_rect(scope_rect, mp) {
                open_effect_darkness_scope_selector(ed);
            }
            return;
        }
        if ed.effects.is_empty() {
            return;
        }
        let idx = ed.effect_index.min(ed.effects.len() - 1);
        let (id_rect, trigger_rect, room_rect, repeat_rect) = effect_field_rects(detail);
        if point_in_rect(id_rect, mp) {
            let id = ed.effects[idx].id.clone();
            let cursor = id.chars().count();
            ed.effect_edit = Some(EffectEdit {
                field: 0,
                buffer: id,
                cursor,
                effect_index: idx,
                target_index: 0,
            });
            ed.effect_edit_hold = None;
            ed.status = "Id del efecto: escribe el nuevo id y pulsa Enter.".to_string();
            return;
        }
        if point_in_rect(trigger_rect, mp) {
            open_effect_trigger_selector(ed, idx);
            return;
        }
        if point_in_rect(room_rect, mp) {
            open_effect_room_selector(ed, idx);
            return;
        }
        if point_in_rect(repeat_rect, mp) {
            toggle_effect_repeat(ed, idx);
            return;
        }
        let (cell_rect, radius_rect) = effect_cell_rects(detail);
        if point_in_rect(cell_rect, mp) && effect_trigger_uses_cell(ed.effects[idx].trigger) {
            start_effect_cell_pick(ed, idx);
            return;
        }
        if point_in_rect(radius_rect, mp) && ed.effects[idx].trigger == EffectTrigger::NearCell {
            start_effect_radius_edit(ed, idx);
            return;
        }
        let (req_section, act_section) = effect_section_rects(detail);
        if point_in_rect(effect_section_add_rect(req_section), mp) {
            open_effect_condition_add_selector(ed, idx);
            return;
        }
        if point_in_rect(effect_section_add_rect(act_section), mp) {
            open_effect_action_add_selector(ed, idx);
            return;
        }
        let req_list = effect_section_list_rect(req_section);
        if point_in_rect(req_list, mp) {
            let visible = effect_section_visible_rows(req_list);
            let total = ed.effects[idx].requires.len();
            let start = effect_section_start(ed.effect_req_scroll, total, visible);
            for row in 0..visible {
                let cond_idx = start + row;
                if cond_idx >= total {
                    break;
                }
                let row_rect = effect_section_row_rect(req_list, row);
                if point_in_rect(effect_row_remove_rect(row_rect), mp) {
                    remove_effect_condition(ed, idx, cond_idx);
                    return;
                }
                if point_in_rect(effect_row_main_rect(row_rect), mp) {
                    open_effect_condition_value_editor(ed, idx, cond_idx);
                    return;
                }
            }
            return;
        }
        let act_list = effect_section_list_rect(act_section);
        if point_in_rect(act_list, mp) {
            let visible = effect_section_visible_rows(act_list);
            let total = ed.effects[idx].actions.len();
            let start = effect_section_start(ed.effect_act_scroll, total, visible);
            for row in 0..visible {
                let act_idx = start + row;
                if act_idx >= total {
                    break;
                }
                let row_rect = effect_section_row_rect(act_list, row);
                if point_in_rect(effect_row_remove_rect(row_rect), mp) {
                    remove_effect_action(ed, idx, act_idx);
                    return;
                }
                if point_in_rect(effect_row_main_rect(row_rect), mp) {
                    open_effect_action_value_editor(ed, idx, act_idx);
                    return;
                }
            }
        }
        return;
    }
    if wheel.abs() <= 0.01 || ed.effects.is_empty() {
        return;
    }
    let list = effect_list_rect(body, true);
    if point_in_rect(list, mp) {
        if wheel > 0.0 {
            ed.effect_index = ed.effect_index.saturating_sub(1);
        } else if ed.effect_index + 1 < ed.effects.len() {
            ed.effect_index += 1;
        }
        ed.effect_edit = None;
        ed.effect_req_scroll = 0;
        ed.effect_act_scroll = 0;
        return;
    }
    let detail = effect_detail_rect(body);
    if !point_in_rect(detail, mp) {
        return;
    }
    let idx = ed.effect_index.min(ed.effects.len() - 1);
    let (req_section, act_section) = effect_section_rects(detail);
    let req_list = effect_section_list_rect(req_section);
    if point_in_rect(req_list, mp) {
        let visible = effect_section_visible_rows(req_list);
        let total = ed.effects[idx].requires.len();
        let max_scroll = total.saturating_sub(visible);
        let start = effect_section_start(ed.effect_req_scroll, total, visible);
        let next = if wheel > 0.0 {
            start.saturating_sub(1)
        } else {
            (start + 1).min(max_scroll)
        };
        ed.effect_req_scroll = next;
        return;
    }
    let act_list = effect_section_list_rect(act_section);
    if point_in_rect(act_list, mp) {
        let visible = effect_section_visible_rows(act_list);
        let total = ed.effects[idx].actions.len();
        let max_scroll = total.saturating_sub(visible);
        let start = effect_section_start(ed.effect_act_scroll, total, visible);
        let next = if wheel > 0.0 {
            start.saturating_sub(1)
        } else {
            (start + 1).min(max_scroll)
        };
        ed.effect_act_scroll = next;
    }
}

/// Teclas y ratón del editor. Devuelve el resultado del frame.
pub fn handle_editor(ed: &mut EditorState) -> EditorOutcome {
    use macroquad::prelude::*;
    ed.ensure_room_grid();
    if is_key_pressed(KeyCode::F10) {
        ed.load_open = false;
        ed.load_menu = false;
        ed.load_delete_pending = None;
        ed.status = "Volviendo al menú principal.".to_string();
        return EditorOutcome::Exit;
    }
    if ed.load_open {
        if handle_load_dialog(ed) {
            return EditorOutcome::Exit;
        }
        return EditorOutcome::Continue;
    }
    if ed.selector.is_some() {
        handle_selector(ed);
        return EditorOutcome::Continue;
    }
    if is_key_pressed(KeyCode::F9)
        || (is_key_pressed(KeyCode::L)
            && ed.step != EditorStep::Save
            && ed.effect_edit.is_none()
            && ed.treasure_edit.is_none()
            && ed.mission_edit.is_none()
            && ed.selector.is_none())
    {
        ed.open_entry_menu();
        return EditorOutcome::Continue;
    }
    // Hover para pintar/colocar; el panel lateral y el HUD nunca pintan.
    let (mx, my) = mouse_position();
    let mp = vec2(mx, my);
    let splitter = splitter_rect(ed);
    let over_splitter = point_in_rect(splitter, mp);
    let over_panel_raw = point_in_rect(panel_rect(ed), mp) || over_splitter;
    if is_mouse_button_pressed(MouseButton::Left) && over_splitter {
        ed.panel_dragging = true;
        ed.status = "Arrastra la barra para cambiar el ancho del panel.".to_string();
        return EditorOutcome::Continue;
    }
    if ed.panel_dragging {
        if is_mouse_button_down(MouseButton::Left) {
            let (min_w, max_w) = panel_width_limits();
            ed.panel_w = (screen_width() - PANEL_MARGIN - mx).clamp(min_w, max_w);
            ed.status = format!(
                "Ancho del panel: {} px (F2 restablece la vista).",
                ed.panel_w.round() as i32
            );
        } else {
            ed.panel_dragging = false;
        }
        return EditorOutcome::Continue;
    }
    let inspector_rect = room_inspector_rect(ed);
    let over_hud = minimap_rect(ed).contains(mp)
        || inspector_rect.is_some_and(|rect| point_in_rect(rect, mp))
        || layer_chip_rects(ed)
            .iter()
            .any(|(_, rect)| point_in_rect(*rect, mp));
    if is_mouse_button_pressed(MouseButton::Left) {
        for (index, rect) in layer_chip_rects(ed) {
            if point_in_rect(rect, mp) {
                toggle_layer(ed, index);
                return EditorOutcome::Continue;
            }
        }
    }
    if is_key_pressed(KeyCode::F2) {
        ed.zoom = 1.0;
        ed.pan = (0.0, 0.0);
        ed.panel_w = PANEL_W;
        ed.selected_room = None;
        ed.status = "Vista restablecida (zoom 100%, panel y paneo por defecto).".to_string();
        return EditorOutcome::Continue;
    }
    if is_mouse_button_pressed(MouseButton::Middle) {
        ed.pan_drag_last = Some((mx, my));
    }
    if is_mouse_button_down(MouseButton::Middle) {
        if let Some((lx, ly)) = ed.pan_drag_last {
            ed.pan.0 += mx - lx;
            ed.pan.1 += my - ly;
        }
        ed.pan_drag_last = Some((mx, my));
    } else {
        ed.pan_drag_last = None;
    }
    if !over_panel_raw && !over_hud {
        let wheel = mouse_wheel().1;
        if wheel.abs() > 0.01 {
            zoom_editor_at(ed, mx, my, wheel);
        }
    }
    let over_panel = over_panel_raw || over_hud;
    let cell = if over_panel {
        None
    } else {
        pixel_to_cell_editor(ed, mx, my, panel_width(ed))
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
    if (is_key_pressed(KeyCode::F5)
        || is_key_pressed(KeyCode::F6)
        || (ctrl && is_key_pressed(KeyCode::S)))
        && ed.spawn_edit.is_some()
        && !commit_spawn_edit(ed)
    {
        return EditorOutcome::Continue;
    }
    if ctrl && is_key_pressed(KeyCode::S) {
        match ed.save() {
            Ok(path) => {
                ed.status = format!("Misión guardada en {path}. Puedes seguir editando.");
            }
            Err(err) => ed.status = err,
        }
        return EditorOutcome::Continue;
    }
    if is_key_pressed(KeyCode::F5) {
        match ed.save() {
            Ok(path) => return EditorOutcome::Play(path),
            Err(err) => ed.status = err,
        }
        return EditorOutcome::Continue;
    }
    if is_key_pressed(KeyCode::F6) {
        match ed.playtest() {
            Ok(path) => return EditorOutcome::Playtest(path),
            Err(err) => ed.status = err,
        }
        return EditorOutcome::Continue;
    }
    // Botones fijos de la cabecera del panel: Guardar (sin salir) y Probar.
    if is_mouse_button_pressed(MouseButton::Left) && ed.selector.is_none() && !ed.load_open {
        let header = panel_layout(ed, ed.step).header;
        let actions = panel_header_action_rects(header);
        let click = vec2(mouse_position().0, mouse_position().1);
        if point_in_rect(actions[0], click) {
            match ed.save() {
                Ok(path) => {
                    ed.status = format!("Misión guardada en {path}. Puedes seguir editando.");
                }
                Err(err) => ed.status = err,
            }
            return EditorOutcome::Continue;
        }
        if point_in_rect(actions[1], click) {
            match ed.playtest() {
                Ok(path) => return EditorOutcome::Playtest(path),
                Err(err) => ed.status = err,
            }
            return EditorOutcome::Continue;
        }
    }
    handle_panel_input(
        ed,
        mp,
        is_mouse_button_pressed(MouseButton::Left),
        mouse_wheel().1,
    );
    if matches!(ed.step, EditorStep::Paint)
        && ed.selected().is_some()
        && (is_key_pressed(KeyCode::Delete) || is_key_pressed(KeyCode::Backspace))
    {
        ed.delete_selected();
        return EditorOutcome::Continue;
    }

    match ed.step {
        EditorStep::Size => {
            if let Some(mut edit) = ed.size_edit.clone() {
                if let Some(ch) = get_char_pressed()
                    && ch.is_ascii_digit()
                    && edit.buffer.len() < 3
                {
                    edit.buffer.push(ch);
                }
                if is_key_pressed(KeyCode::Backspace) {
                    edit.buffer.pop();
                }
                if is_key_pressed(KeyCode::Escape) {
                    ed.size_edit = None;
                    ed.status = "Edición de tamaño cancelada.".to_string();
                } else if is_key_pressed(KeyCode::Enter) {
                    let parsed = edit.buffer.trim().parse::<usize>();
                    let (min, max, name) = if edit.field == 0 {
                        (MIN_MAP_W, MAX_MAP_W, "ancho")
                    } else {
                        (MIN_MAP_H, MAX_MAP_H, "alto")
                    };
                    match parsed {
                        Ok(value) if (min..=max).contains(&value) => {
                            let (w, h) = if edit.field == 0 {
                                (value, ed.height)
                            } else {
                                (ed.width, value)
                            };
                            ed.size_edit = None;
                            ed.resize_map(w, h);
                        }
                        Ok(_) => {
                            ed.status =
                                format!("El {name} debe estar entre {min} y {max} casillas.");
                            ed.size_edit = Some(edit);
                        }
                        Err(_) => {
                            ed.status = format!("Escribe un número de {name} válido.");
                            ed.size_edit = Some(edit);
                        }
                    }
                } else {
                    ed.size_edit = Some(edit);
                }
                return EditorOutcome::Continue;
            }
            if is_key_pressed(KeyCode::T) {
                ed.kind = match ed.kind {
                    EditorKind::Mission => EditorKind::Campaign,
                    EditorKind::Campaign => EditorKind::Mission,
                };
                if ed.kind == EditorKind::Campaign && ed.loaded_path.is_none() {
                    ed.campaign_meta_owned = true;
                }
                if ed.kind == EditorKind::Mission && ed.step == EditorStep::Campaign {
                    ed.step = EditorStep::Size;
                }
                ed.status = format!("Tipo: {}", ed.kind.label());
            }
            if is_mouse_button_pressed(MouseButton::Left) {
                let layout = panel_layout(ed, EditorStep::Size);
                for (i, rect) in size_preset_rects(layout.body).iter().enumerate() {
                    if point_in_rect(*rect, mp) {
                        let (_, w, h) = SIZE_PRESETS[i];
                        ed.resize_map(w, h);
                        ed.status =
                            format!("Tamaño predefinido: {} ({}×{}).", SIZE_PRESETS[i].0, w, h);
                        return EditorOutcome::Continue;
                    }
                }
                let actions = size_action_rects(layout.body);
                if point_in_rect(actions[0], mp) {
                    set_editor_step(ed, EditorStep::Paint);
                    return EditorOutcome::Continue;
                }
                if point_in_rect(actions[1], mp) {
                    match ed.playtest() {
                        Ok(path) => return EditorOutcome::Playtest(path),
                        Err(err) => ed.status = err,
                    }
                    return EditorOutcome::Continue;
                }
                for (kind, rect) in editor_kind_rects(layout.body) {
                    if point_in_rect(rect, mp) {
                        ed.kind = kind;
                        if kind == EditorKind::Campaign && ed.loaded_path.is_none() {
                            ed.campaign_meta_owned = true;
                        }
                        ed.status = format!("Tipo: {}", kind.label());
                    }
                }
                for (i, (minus, value_rect, plus)) in
                    size_control_rects(layout.body).iter().enumerate()
                {
                    if point_in_rect(*minus, mp) {
                        let (w, h) = if i == 0 {
                            (ed.width.saturating_sub(1), ed.height)
                        } else {
                            (ed.width, ed.height.saturating_sub(1))
                        };
                        ed.resize_map(w.max(MIN_MAP_W), h.max(MIN_MAP_H));
                    } else if point_in_rect(*plus, mp) {
                        let (w, h) = if i == 0 {
                            (ed.width.saturating_add(1), ed.height)
                        } else {
                            (ed.width, ed.height.saturating_add(1))
                        };
                        ed.resize_map(w.min(MAX_MAP_W), h.min(MAX_MAP_H));
                    } else if point_in_rect(*value_rect, mp) {
                        ed.size_edit = Some(SizeEdit {
                            field: i as u8,
                            buffer: String::new(),
                        });
                        ed.status = if i == 0 {
                            "Escribe el ancho (8-64) y pulsa Enter.".to_string()
                        } else {
                            "Escribe el alto (8-64) y pulsa Enter.".to_string()
                        };
                    }
                }
            }
            if is_key_pressed(KeyCode::A) {
                ed.size_edit = Some(SizeEdit {
                    field: 0,
                    buffer: String::new(),
                });
                ed.status = "Escribe el ancho (8-64) y pulsa Enter.".to_string();
            }
            if is_key_pressed(KeyCode::H) {
                ed.size_edit = Some(SizeEdit {
                    field: 1,
                    buffer: String::new(),
                });
                ed.status = "Escribe el alto (8-64) y pulsa Enter.".to_string();
            }
            if is_key_pressed(KeyCode::Left) && ed.width > MIN_MAP_W {
                ed.resize_map(ed.width - 1, ed.height);
            }
            if is_key_pressed(KeyCode::Right) && ed.width < MAX_MAP_W {
                ed.resize_map(ed.width + 1, ed.height);
            }
            if is_key_pressed(KeyCode::Up) && ed.height > MIN_MAP_H {
                ed.resize_map(ed.width, ed.height - 1);
            }
            if is_key_pressed(KeyCode::Down) && ed.height < MAX_MAP_H {
                ed.resize_map(ed.width, ed.height + 1);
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
        EditorStep::Campaign => {
            if let Some(mut edit) = ed.campaign_edit.clone() {
                let shift = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
                if is_key_pressed(KeyCode::Enter) {
                    if shift && edit.field >= 2 {
                        edit.buffer.push('\n');
                        ed.campaign_edit = Some(edit);
                    } else {
                        let text = edit.buffer.trim_end().to_string();
                        match edit.field {
                            0 => {
                                let slug = text.trim().to_lowercase();
                                if slug.is_empty() {
                                    ed.status = "Escribe un nombre de carpeta válido.".to_string();
                                    ed.campaign_edit = Some(edit);
                                    return EditorOutcome::Continue;
                                }
                                ed.name = slug;
                                ed.campaign_name_auto = false;
                                ed.status = format!("Carpeta de campaña: maps/{}/", ed.name);
                            }
                            1 => {
                                ed.campaign_title =
                                    text.lines().next().unwrap_or("").trim().to_string();
                                if ed.campaign_name_auto {
                                    let slug =
                                        crate::map::campaign::slug_from_title(&ed.campaign_title);
                                    if !slug.is_empty() {
                                        ed.name = slug;
                                    }
                                }
                                ed.status = "Título de campaña actualizado.".to_string();
                            }
                            2 => {
                                ed.campaign_description = text;
                                ed.status = "Descripción de campaña actualizada.".to_string();
                            }
                            3 => {
                                ed.campaign_story = text;
                                ed.status = "Historia de campaña actualizada.".to_string();
                            }
                            4 => {
                                ed.campaign_rules = text;
                                ed.status = "Reglas nuevas actualizadas.".to_string();
                            }
                            5 => {
                                ed.campaign_notes = text;
                                ed.status = "Notas de campaña actualizadas.".to_string();
                            }
                            _ => {
                                ed.campaign_new_cards = text;
                                ed.status = "Cartas nuevas actualizadas.".to_string();
                            }
                        }
                        ed.campaign_meta_owned = true;
                        ed.campaign_edit = None;
                    }
                } else if is_key_pressed(KeyCode::Escape) {
                    ed.campaign_edit = None;
                    ed.status = "Edición de campaña cancelada.".to_string();
                } else {
                    if let Some(ch) = get_char_pressed() {
                        match edit.field {
                            0 => {
                                if (ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')
                                    && edit.buffer.len() < 24
                                {
                                    edit.buffer.push(ch.to_ascii_lowercase());
                                }
                            }
                            1 => {
                                if !ch.is_control() && edit.buffer.chars().count() < 120 {
                                    edit.buffer.push(ch);
                                }
                            }
                            _ => {
                                if !ch.is_control() && edit.buffer.chars().count() < 4000 {
                                    edit.buffer.push(ch);
                                }
                            }
                        }
                    }
                    if is_key_pressed(KeyCode::Backspace) {
                        edit.buffer.pop();
                    }
                    ed.campaign_edit = Some(edit);
                }
                return EditorOutcome::Continue;
            }
            if is_key_pressed(KeyCode::Up) {
                ed.campaign_field = ed.campaign_field.saturating_sub(1);
            }
            if is_key_pressed(KeyCode::Down) && ed.campaign_field < 6 {
                ed.campaign_field += 1;
            }
            let start_field = if is_key_pressed(KeyCode::Key1) {
                Some(0u8)
            } else if is_key_pressed(KeyCode::Key2) {
                Some(1)
            } else if is_key_pressed(KeyCode::Key3) {
                Some(2)
            } else if is_key_pressed(KeyCode::Key4) {
                Some(3)
            } else if is_key_pressed(KeyCode::Key5) {
                Some(4)
            } else if is_key_pressed(KeyCode::Key6) {
                Some(5)
            } else if is_key_pressed(KeyCode::Key7) {
                Some(6)
            } else {
                None
            };
            if let Some(field) = start_field {
                if field == 0 && ed.loaded_path.is_some() {
                    ed.status =
                        "La carpeta de una campaña existente no se cambia desde aquí.".to_string();
                } else {
                    let buffer = match field {
                        0 => ed.name.clone(),
                        1 => ed.campaign_title.clone(),
                        2 => ed.campaign_description.clone(),
                        3 => ed.campaign_story.clone(),
                        4 => ed.campaign_rules.clone(),
                        5 => ed.campaign_notes.clone(),
                        _ => ed.campaign_new_cards.clone(),
                    };
                    ed.campaign_field = field as usize;
                    ed.campaign_edit = Some(CampaignEdit { field, buffer });
                }
            }
            if is_key_pressed(KeyCode::N) {
                start_campaign_mission(ed);
                return EditorOutcome::Continue;
            }
            if is_key_pressed(KeyCode::Enter) {
                set_editor_step(ed, EditorStep::Save);
                ed.status =
                    "Pulsa Enter/F5 para guardar la misión y los datos de campaña.".to_string();
            }
            if is_key_pressed(KeyCode::Escape) {
                set_editor_step(ed, EditorStep::Size);
            }
        }
        EditorStep::Paint => {
            if ed.selection_mode {
                if is_mouse_button_pressed(MouseButton::Right) && !over_panel {
                    ed.clear_selection();
                    ed.selected_room = None;
                    ed.status =
                        "Selección: clic en un objeto para elegirlo · clic der.: deseleccionar"
                            .to_string();
                }
                if is_key_pressed(KeyCode::R) {
                    if ed.selected().is_some() {
                        ed.rotate_selected();
                    } else {
                        ed.rotate_at_or_active(cell);
                    }
                }
                if is_key_pressed(KeyCode::P) {
                    match ed.selected() {
                        Some(EditorSelection {
                            kind: SelectionKind::Furniture,
                            index,
                        }) => open_furniture_trap_selector(ed, index),
                        _ => {
                            ed.status = "Selecciona un mueble para elegir su trampa.".to_string();
                        }
                    }
                }
                if is_key_pressed(KeyCode::K) {
                    handle_door_lock_key(ed);
                }
                if is_mouse_button_pressed(MouseButton::Left) && !over_panel {
                    // Resuelve siempre el objeto superior bajo el cursor: si
                    // hay otra pieza encima de la seleccionada (o dentro de
                    // una loseta seleccionada) debe poder elegirse; si se
                    // pulsa la misma pieza seleccionada, select_placed
                    // conserva el arrastre.
                    select_object_at_cursor(ed, cell, mx, my);
                }
                if is_key_pressed(KeyCode::Enter) {
                    set_editor_step(ed, EditorStep::Effects);
                    ed.status = "Efectos de misión: A añadir, 1-6 editar.".to_string();
                }
                if is_key_pressed(KeyCode::Escape) {
                    set_editor_step(ed, EditorStep::Size);
                }
            } else if ed.entity_tool_active {
                if is_key_pressed(KeyCode::R) {
                    if ed.selected().is_some() {
                        ed.rotate_selected();
                    } else {
                        let rotated_existing =
                            cell.is_some_and(|(cx, cy)| ed.rotate_furniture_at(cx, cy));
                        if !rotated_existing {
                            ed.rotate_active();
                        }
                    }
                }
                if is_key_pressed(KeyCode::P) {
                    match ed.selected() {
                        Some(EditorSelection {
                            kind: SelectionKind::Furniture,
                            index,
                        }) => open_furniture_trap_selector(ed, index),
                        _ => {
                            ed.status = "Selecciona un mueble para elegir su trampa.".to_string();
                        }
                    }
                }
                if is_key_pressed(KeyCode::K) {
                    handle_door_lock_key(ed);
                }
                if is_key_pressed(KeyCode::H) {
                    ed.tool = EntTool::Hero(0);
                    ed.rotation = 0;
                    sync_palette_to_tool(ed);
                }
                if is_key_pressed(KeyCode::M) {
                    ed.tool = EntTool::Monster(0);
                    ed.rotation = 0;
                    sync_palette_to_tool(ed);
                }
                if is_key_pressed(KeyCode::F) {
                    ed.tool = EntTool::Furniture(0);
                    ed.rotation = 0;
                    sync_palette_to_tool(ed);
                }
                if is_key_pressed(KeyCode::O) {
                    ed.tool = EntTool::Overlay(0);
                    ed.rotation = 0;
                    sync_palette_to_tool(ed);
                }
                if is_key_pressed(KeyCode::X) {
                    ed.tool = EntTool::Eraser;
                    ed.rotation = 0;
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
                    if ed.tool == EntTool::Eraser {
                        if !ed.erase_door_at_pixel(mx, my) {
                            ed.clear_selection();
                            ed.push_history();
                            erase_at(ed, x, y);
                            if let Some(label) = ed.delete_tile_feature_at(x, y) {
                                ed.status = format!("{label} borrado en ({x},{y}).");
                            }
                        }
                    } else {
                        let hit = ed.placed_hit_at(x, y).or_else(|| {
                            door_hit_at_pixel(ed, mx, my).map(|i| EditorSelection {
                                kind: SelectionKind::Door,
                                index: i,
                            })
                        });
                        if let Some(sel) = hit {
                            ed.select_placed(sel.kind, sel.index, x, y);
                        } else {
                            ed.clear_selection();
                            ed.push_history();
                            place_at(ed, x, y);
                        }
                    }
                }
                if is_mouse_button_pressed(MouseButton::Right) && !over_panel {
                    enter_selection_mode(ed);
                }
                if is_key_pressed(KeyCode::Enter) {
                    set_editor_step(ed, EditorStep::Effects);
                    ed.status = "Efectos de misión: A añadir, 1-6 editar.".to_string();
                }
                if is_key_pressed(KeyCode::Escape) {
                    set_editor_step(ed, EditorStep::Size);
                }
            } else {
                if is_key_pressed(KeyCode::D) {
                    if ed.room_split_tool {
                        ed.room_split_tool = false;
                        ed.room_split_corridor = false;
                        ed.room_split_drag = None;
                        ed.status = "Herramienta Dividir desactivada.".to_string();
                    } else {
                        ed.clear_selection();
                        ed.room_split_tool = true;
                        ed.room_split_corridor = false;
                        ed.room_split_drag = None;
                        ed.room_paint = None;
                        ed.room_tile_choice = None;
                        ed.brush = Brush::Floor;
                        ed.palette_category = PaletteCategory::Rooms;
                        ed.status = "Dividir loseta: arrastra un rectángulo dentro de una loseta para crear otra sala (ID). La imagen se conserva; pon una puerta en la línea divisoria.".to_string();
                    }
                }
                if ed.room_split_tool {
                    update_room_split_drag(ed, cell, over_panel);
                }
                if is_key_pressed(KeyCode::R) {
                    if ed.selected().is_some() {
                        ed.rotate_selected();
                    } else {
                        ed.rotate_at_or_active(cell);
                    }
                }
                if is_key_pressed(KeyCode::P) {
                    match ed.selected() {
                        Some(EditorSelection {
                            kind: SelectionKind::Furniture,
                            index,
                        }) => open_furniture_trap_selector(ed, index),
                        _ => {
                            ed.status =
                                "Selecciona un mueble (clic derecho) para elegir su trampa."
                                    .to_string();
                        }
                    }
                }
                if is_key_pressed(KeyCode::K) {
                    handle_door_lock_key(ed);
                }
                if is_mouse_button_pressed(MouseButton::Right) && !over_panel {
                    enter_selection_mode(ed);
                }
                if is_key_pressed(KeyCode::G)
                    && let Some((cx, cy)) = cell
                {
                    ed.ensure_room_grid();
                    let room = ed.room_id_at(cx, cy);
                    if ctrl {
                        if room > 0 {
                            let tile_pos = ed.room_tiles.iter().position(|rt| {
                                let (tx, ty, tw, th) = ed.room_tile_rect(rt);
                                tw > 0
                                    && th > 0
                                    && cx >= tx
                                    && cx < tx + tw as i32
                                    && cy >= ty
                                    && cy < ty + th as i32
                            });
                            if let Some(pos) = tile_pos {
                                ed.push_history();
                                let removed = ed.room_tiles.remove(pos);
                                ed.status = format!(
                                    "Loseta {} eliminada (las salas conservan su ID).",
                                    removed.image
                                );
                            } else {
                                ed.status =
                                    "Esa casilla no tiene una loseta de habitación.".to_string();
                            }
                        } else {
                            ed.status = "Esa casilla no pertenece a ninguna sala.".to_string();
                        }
                    } else if ed.room_tile_choice.is_some() {
                        let _ = ed.place_room_tile_at(cx, cy);
                    } else if room > 0 {
                        let images = crate::map::room_tile::ROOM_TILE_IMAGES;
                        let chosen = ed
                            .room_tile_choice
                            .and_then(|i| images.get(i))
                            .map(|(name, _)| *name);
                        let tile_pos = ed.room_tiles.iter().position(|rt| {
                            let (tx, ty, tw, th) = ed.room_tile_rect(rt);
                            tw > 0
                                && th > 0
                                && cx >= tx
                                && cx < tx + tw as i32
                                && cy >= ty
                                && cy < ty + th as i32
                        });
                        if let Some(pos) = tile_pos {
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
                            ed.status = format!("Sala {room}: loseta {next}");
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
                            ed.status = format!("Sala {room}: loseta {chosen}");
                        }
                    } else {
                        ed.status = "Esa casilla no pertenece a ninguna sala.".to_string();
                    }
                }
                for (brush, _, code) in Brush::ALL {
                    if is_key_pressed(*code) {
                        ed.brush = *brush;
                        ed.entity_tool_active = false;
                        ed.link_start = None;
                        ed.room_paint = None;
                        ed.room_tile_choice = None;
                        ed.rotation = 0;
                        ed.status = format!("Brocha: {} · R gira 90º", brush.label());
                        sync_palette_to_brush(ed);
                    }
                }
                let mut dragging_selected = false;
                let mut room_tile_clicked = false;
                if is_mouse_button_pressed(MouseButton::Left)
                    && !over_panel
                    && !ed.room_split_tool
                    && let Some(sel) = ed.selected()
                {
                    if selection_hit_at(ed, sel, cell, mx, my) {
                        if let Some((cx, cy)) = cell {
                            ed.select_placed(sel.kind, sel.index, cx, cy);
                            dragging_selected = true;
                        }
                    } else if cell.is_some() {
                        ed.clear_selection();
                    }
                }
                if !ed.room_split_tool
                    && !dragging_selected
                    && is_mouse_button_pressed(MouseButton::Left)
                    && let Some((x, y)) = cell
                {
                    if ed.room_tile_choice.is_some() {
                        let _ = ed.place_room_tile_at(x, y);
                        room_tile_clicked = true;
                    } else if ed.brush == Brush::DoubleDoor {
                        let _ = ed.toggle_double_door_at(x, y, ed.rotation);
                    } else if let Some(base) = ed.brush.edge_dir() {
                        let side = (base + (ed.rotation / 90) as u8) % 4;
                        let _ = ed.toggle_door_edge_styled_at(
                            x,
                            y,
                            ed.brush.edge_secret(),
                            ed.brush.edge_double(),
                            ed.brush.edge_kind(),
                            side as u16 * 90,
                        );
                    } else if matches!(ed.brush, Brush::IceTunnel | Brush::Trapdoor) {
                        ed.place_link_at(x, y);
                    } else if ed.brush == Brush::Exit {
                        ed.toggle_exit_at(x, y);
                    } else if matches!(ed.brush, Brush::Teleport | Brush::TeleportB) {
                        ed.place_portal_at(x, y, ed.brush == Brush::TeleportB);
                    } else if ed.brush == Brush::MagicTeleport {
                        ed.push_history();
                        if let Some(pos) = ed.teleports.iter().position(|t| t.1 == x && t.2 == y) {
                            ed.teleports.remove(pos);
                        } else {
                            let n = 2 + (ed.teleports.len() as u8 % 11);
                            ed.teleports.push((n, x, y));
                        }
                    } else if ed.brush == Brush::MineGold {
                        ed.ensure_room_grid();
                        let room = ed.room_id_at(x, y);
                        ed.push_history();
                        ed.mine_gold = Some((room, 5000));
                        ed.status = format!("Mina de oro en sala {room}.");
                    } else if ed.brush == Brush::Entry {
                        ed.ensure_room_grid();
                        ed.push_history();
                        if let Some(pos) =
                            ed.entries.iter().position(|&(ex, ey)| ex == x && ey == y)
                        {
                            ed.entries.remove(pos);
                        } else {
                            ed.entries.push((x, y));
                            if let Some(i) = ed.idx(x, y) {
                                ed.tiles[i] = Tile::Floor;
                            }
                            ed.room_ids[y as usize][x as usize] = 0;
                            ed.reconcile_room_components();
                        }
                    }
                }
                if !ed.room_split_tool
                    && !room_tile_clicked
                    && !dragging_selected
                    && ed.drag.is_none()
                    && ed.room_tile_choice.is_none()
                    && is_mouse_button_down(MouseButton::Left)
                    && let Some((x, y)) = cell
                    && !matches!(
                        ed.brush,
                        Brush::Door
                            | Brush::SecretDoor
                            | Brush::DoubleDoor
                            | Brush::DoorEntrance
                            | Brush::DoorExit
                            | Brush::DoorStone
                            | Brush::DoorLarge
                            | Brush::DoorGrilled
                            | Brush::IceTunnel
                            | Brush::Trapdoor
                            | Brush::Teleport
                            | Brush::TeleportB
                            | Brush::MagicTeleport
                            | Brush::MineGold
                            | Brush::Entry
                            | Brush::Exit
                    )
                {
                    ed.paint_tile_at(x, y, ed.brush);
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
                    set_editor_step(ed, EditorStep::Effects);
                }
                if is_key_pressed(KeyCode::Escape) {
                    set_editor_step(ed, EditorStep::Size);
                }
            }
        }
        EditorStep::Effects => {
            if ed.effect_index >= ed.effects.len() && !ed.effects.is_empty() {
                ed.effect_index = ed.effects.len() - 1;
            }
            if ed.spawn_edit.is_some() {
                if is_mouse_button_pressed(MouseButton::Left)
                    && !over_panel
                    && let Some((x, y)) = cell
                {
                    place_spawn_at(ed, x, y);
                    return EditorOutcome::Continue;
                }
                if is_mouse_button_pressed(MouseButton::Right) && !over_panel {
                    remove_last_spawn_placement(ed);
                    return EditorOutcome::Continue;
                }
                if is_key_pressed(KeyCode::Backspace) || is_key_pressed(KeyCode::Delete) {
                    remove_last_spawn_placement(ed);
                    return EditorOutcome::Continue;
                }
                if is_key_pressed(KeyCode::M) {
                    open_spawn_race_selector(ed);
                    return EditorOutcome::Continue;
                }
                if is_key_pressed(KeyCode::T) {
                    open_spawn_add_race_selector(ed);
                    return EditorOutcome::Continue;
                }
                if is_key_pressed(KeyCode::Enter) {
                    commit_spawn_edit(ed);
                    return EditorOutcome::Continue;
                }
                if is_key_pressed(KeyCode::Escape) {
                    cancel_spawn_edit(ed);
                    return EditorOutcome::Continue;
                }
                let mp = vec2(mouse_position().0, mouse_position().1);
                handle_effects_mouse(
                    ed,
                    mp,
                    is_mouse_button_pressed(MouseButton::Left),
                    mouse_wheel().1,
                );
                return EditorOutcome::Continue;
            }
            if ed.darkness_area_pick {
                if is_mouse_button_pressed(MouseButton::Left)
                    && !over_panel
                    && let Some((x, y)) = cell
                {
                    if let Some((active, cells)) = toggle_darkness_area_at(ed, x, y) {
                        ed.status = format!(
                            "Área de niebla {} en ({x},{y}): {cells} casilla(s) · {} área(s) seleccionada(s).",
                            if active { "activada" } else { "desactivada" },
                            ed.darkness_areas.len()
                        );
                    } else {
                        ed.status = "Haz clic en una sala o pasillo del mapa.".to_string();
                    }
                    return EditorOutcome::Continue;
                }
                if is_key_pressed(KeyCode::Escape)
                    || (is_mouse_button_pressed(MouseButton::Right) && !over_panel)
                {
                    ed.darkness_area_pick = false;
                    ed.status = format!(
                        "Áreas de niebla: {} área(s) seleccionada(s).",
                        ed.darkness_areas.len()
                    );
                    return EditorOutcome::Continue;
                }
                let mp = vec2(mouse_position().0, mouse_position().1);
                if is_mouse_button_pressed(MouseButton::Left) {
                    ed.darkness_area_pick = false;
                    handle_effects_mouse(ed, mp, true, mouse_wheel().1);
                    return EditorOutcome::Continue;
                }
                handle_effects_mouse(ed, mp, false, mouse_wheel().1);
                return EditorOutcome::Continue;
            }
            if let Some(pick) = ed.effect_cell_pick {
                if is_mouse_button_pressed(MouseButton::Left) && !over_panel {
                    let clicked = cell;
                    let result = match pick {
                        EffectCellPick::Trigger { effect_index } => {
                            if let Some((x, y)) = clicked {
                                set_effect_cell(ed, effect_index, x, y).map(|()| {
                                    let id = ed
                                        .effects
                                        .get(effect_index)
                                        .map(|effect| effect.id.clone())
                                        .unwrap_or_default();
                                    format!("Casilla del efecto '{id}': ({x}, {y}).")
                                })
                            } else {
                                Err("Haz clic dentro del tablero.".to_string())
                            }
                        }
                        EffectCellPick::Action {
                            effect_index,
                            action_index,
                        } => {
                            let kind = ed
                                .effects
                                .get(effect_index)
                                .and_then(|effect| effect.actions.get(action_index))
                                .map(effect_action_kind)
                                .unwrap_or("");
                            if kind == "abrir" {
                                pick_effect_door_at(ed, effect_index, action_index, mx, my, clicked)
                            } else if kind == "revelar" {
                                if let Some((x, y)) = clicked {
                                    let room = ed.room_id_at(x, y);
                                    set_effect_action_reveal_room(
                                        ed,
                                        effect_index,
                                        action_index,
                                        room,
                                    )
                                } else {
                                    Err("Haz clic en una sala del mapa.".to_string())
                                }
                            } else if kind == "paso" {
                                pick_effect_passage_at(ed, effect_index, action_index, mx, my)
                            } else if let Some((x, y)) = clicked {
                                set_effect_action_cell(ed, effect_index, action_index, x, y)
                            } else {
                                Err("Haz clic dentro del tablero.".to_string())
                            }
                        }
                    };
                    match result {
                        Ok(msg) => {
                            ed.effect_cell_pick = None;
                            ed.status = msg;
                        }
                        Err(err) => ed.status = err,
                    }
                    return EditorOutcome::Continue;
                }
                if is_key_pressed(KeyCode::Escape)
                    || (is_mouse_button_pressed(MouseButton::Right) && !over_panel)
                {
                    ed.effect_cell_pick = None;
                    ed.status = "Elección de casilla cancelada.".to_string();
                    return EditorOutcome::Continue;
                }
                let mp = vec2(mouse_position().0, mouse_position().1);
                if is_mouse_button_pressed(MouseButton::Left) {
                    ed.effect_cell_pick = None;
                    handle_effects_mouse(ed, mp, true, mouse_wheel().1);
                    return EditorOutcome::Continue;
                }
                handle_effects_mouse(ed, mp, false, mouse_wheel().1);
                return EditorOutcome::Continue;
            }
            if let Some(mut edit) = ed.effect_edit.clone() {
                // Botones del editor de texto (Guardar / Cancelar / Eliminar acción).
                if matches!(edit.field, 1 | 3) && is_mouse_button_pressed(MouseButton::Left) {
                    let body = panel_layout(ed, EditorStep::Effects).body;
                    let has_delete = edit.field == 3
                        && ed
                            .effects
                            .get(edit.effect_index)
                            .is_some_and(|effect| edit.target_index < effect.actions.len());
                    let rects = effect_text_editor_rects(body, has_delete);
                    let mp = vec2(mouse_position().0, mouse_position().1);
                    if point_in_rect(rects.save, mp) {
                        commit_effect_edit(ed, edit);
                        return EditorOutcome::Continue;
                    }
                    if point_in_rect(rects.cancel, mp) {
                        ed.effect_edit = None;
                        ed.status = "Edición de efecto cancelada.".to_string();
                        return EditorOutcome::Continue;
                    }
                    if let Some(delete) = rects.delete
                        && point_in_rect(delete, mp)
                    {
                        remove_effect_action(ed, edit.effect_index, edit.target_index);
                        ed.effect_edit = None;
                        return EditorOutcome::Continue;
                    }
                }
                // Teclas de cursor y borrado con repetición continua al mantenerlas.
                let now = get_time();
                let held = if is_key_down(KeyCode::Backspace) {
                    Some(EffectEditHold::Backspace)
                } else if is_key_down(KeyCode::Delete) {
                    Some(EffectEditHold::Delete)
                } else if is_key_down(KeyCode::Left) {
                    Some(EffectEditHold::Left)
                } else if is_key_down(KeyCode::Right) {
                    Some(EffectEditHold::Right)
                } else {
                    None
                };
                let mut action = None;
                if let Some(held) = held {
                    let pressed = match held {
                        EffectEditHold::Left => is_key_pressed(KeyCode::Left),
                        EffectEditHold::Right => is_key_pressed(KeyCode::Right),
                        EffectEditHold::Backspace => is_key_pressed(KeyCode::Backspace),
                        EffectEditHold::Delete => is_key_pressed(KeyCode::Delete),
                    };
                    if pressed || ed.effect_edit_hold != Some(held) {
                        action = Some(held);
                        ed.effect_edit_hold = Some(held);
                        ed.effect_edit_hold_since = now;
                        ed.effect_edit_repeat_at = now + 0.32;
                    } else if now >= ed.effect_edit_repeat_at {
                        action = Some(held);
                        let interval = if now - ed.effect_edit_hold_since > 1.2 {
                            0.025
                        } else {
                            0.055
                        };
                        ed.effect_edit_repeat_at = now + interval;
                    }
                } else {
                    ed.effect_edit_hold = None;
                }
                if let Some(action) = action {
                    match action {
                        EffectEditHold::Left => {
                            edit.cursor = edit.cursor.min(edit.buffer.chars().count());
                            edit.cursor = edit.cursor.saturating_sub(1);
                        }
                        EffectEditHold::Right => {
                            let count = edit.buffer.chars().count();
                            edit.cursor = (edit.cursor.min(count) + 1).min(count);
                        }
                        EffectEditHold::Backspace => effect_edit_backspace(&mut edit),
                        EffectEditHold::Delete => effect_edit_delete_forward(&mut edit),
                    }
                }
                if is_key_pressed(KeyCode::Home) || is_key_pressed(KeyCode::Up) {
                    edit.cursor = 0;
                }
                if is_key_pressed(KeyCode::End) || is_key_pressed(KeyCode::Down) {
                    edit.cursor = edit.buffer.chars().count();
                }
                let limit = effect_edit_char_limit(edit.field);
                if let Some(ch) = get_char_pressed()
                    && !ch.is_control()
                {
                    effect_edit_insert_char(&mut edit, ch, limit);
                }
                if is_key_pressed(KeyCode::Escape) {
                    ed.effect_edit = None;
                    ed.effect_edit_hold = None;
                    ed.status = "Edición de efecto cancelada.".to_string();
                } else if is_key_pressed(KeyCode::Enter) {
                    commit_effect_edit(ed, edit);
                } else {
                    ed.effect_edit = Some(edit);
                }
                return EditorOutcome::Continue;
            }
            if !ed.effects.is_empty() {
                if is_key_pressed(KeyCode::Up) {
                    ed.effect_index = ed.effect_index.saturating_sub(1);
                    ed.effect_edit = None;
                    ed.effect_req_scroll = 0;
                    ed.effect_act_scroll = 0;
                }
                if is_key_pressed(KeyCode::Down) && ed.effect_index + 1 < ed.effects.len() {
                    ed.effect_index += 1;
                    ed.effect_edit = None;
                    ed.effect_req_scroll = 0;
                    ed.effect_act_scroll = 0;
                }
            }
            let mp = vec2(mouse_position().0, mouse_position().1);
            handle_effects_mouse(
                ed,
                mp,
                is_mouse_button_pressed(MouseButton::Left),
                mouse_wheel().1,
            );
            if is_key_pressed(KeyCode::A) {
                add_mission_effect(ed);
            }
            if is_key_pressed(KeyCode::M) {
                open_effect_multi_add_selector(ed);
            }
            if (is_key_pressed(KeyCode::Delete) || is_key_pressed(KeyCode::X))
                && !ed.effects.is_empty()
            {
                delete_selected_effect(ed);
            }
            if ed.effect_index >= ed.effects.len() && !ed.effects.is_empty() {
                ed.effect_index = ed.effects.len() - 1;
            }
            let idx = ed.effect_index;
            if ed.effects.get(idx).is_some() {
                if is_key_pressed(KeyCode::Key1) {
                    open_effect_trigger_selector(ed, idx);
                }
                if is_key_pressed(KeyCode::Key2) {
                    open_effect_room_selector(ed, idx);
                }
                if is_key_pressed(KeyCode::Key3)
                    && let Some(effect) = ed.effects.get(idx)
                {
                    let buffer = effect.id.clone();
                    let cursor = buffer.chars().count();
                    ed.effect_edit = Some(EffectEdit {
                        field: 0,
                        buffer,
                        cursor,
                        effect_index: idx,
                        target_index: 0,
                    });
                    ed.effect_edit_hold = None;
                    ed.status = "Id del efecto: escribe el nuevo id y pulsa Enter.".to_string();
                }
                if is_key_pressed(KeyCode::Key4)
                    && let Some(effect) = ed.effects.get(idx)
                {
                    let buffer = effect_first_message(effect);
                    let cursor = buffer.chars().count();
                    ed.effect_edit = Some(EffectEdit {
                        field: 1,
                        buffer,
                        cursor,
                        effect_index: idx,
                        target_index: 0,
                    });
                    ed.effect_edit_hold = None;
                    ed.status = "Mensaje: escribe el texto · flechas mueven el cursor · Retroceso/Supr borran (mantén pulsado) · Enter guarda.".to_string();
                }
                if is_key_pressed(KeyCode::Key5) && ed.effects.get(idx).is_some() {
                    toggle_effect_objective(ed, idx);
                }
                if is_key_pressed(KeyCode::Key6) && ed.effects.get(idx).is_some() {
                    toggle_effect_repeat(ed, idx);
                }
                if is_key_pressed(KeyCode::Key7)
                    && ed
                        .effects
                        .get(idx)
                        .is_some_and(|effect| effect_trigger_uses_cell(effect.trigger))
                {
                    start_effect_cell_pick(ed, idx);
                }
                if is_key_pressed(KeyCode::Key8)
                    && ed
                        .effects
                        .get(idx)
                        .is_some_and(|effect| effect.trigger == EffectTrigger::NearCell)
                {
                    start_effect_radius_edit(ed, idx);
                }
            }
            if is_key_pressed(KeyCode::Enter) {
                set_editor_step(ed, EditorStep::Treasures);
                ed.status =
                    "Tesoros: A añadir, M varios, 1-5 selector/editar, Enter misión.".to_string();
            }
            if is_key_pressed(KeyCode::Escape) {
                set_editor_step(ed, EditorStep::Paint);
            }
        }
        EditorStep::Treasures => {
            if ed.treasure_index >= ed.treasures.len() {
                ed.treasure_index = ed.treasures.len().saturating_sub(1);
            }
            if let Some(mut edit) = ed.treasure_edit.clone() {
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
                    ed.treasure_edit = None;
                    ed.status = "Edición de tesoro cancelada.".to_string();
                } else if is_key_pressed(KeyCode::Enter) {
                    let idx = ed.treasure_index;
                    let result = ed
                        .treasures
                        .get_mut(idx)
                        .map(|tr| apply_treasure_edit(tr, edit.field, &edit.buffer));
                    match result {
                        Some(Ok(())) => {
                            ed.treasure_edit = None;
                            ed.status = "Tesoro actualizado.".to_string();
                        }
                        Some(Err(err)) => {
                            ed.status = err;
                            ed.treasure_edit = Some(edit);
                        }
                        None => ed.treasure_edit = None,
                    }
                } else {
                    ed.treasure_edit = Some(edit);
                }
                return EditorOutcome::Continue;
            }
            if !ed.treasures.is_empty() {
                if is_key_pressed(KeyCode::Up) {
                    ed.treasure_index = ed.treasure_index.saturating_sub(1);
                }
                if is_key_pressed(KeyCode::Down) && ed.treasure_index + 1 < ed.treasures.len() {
                    ed.treasure_index += 1;
                }
            }
            // Ratón: barra de acciones, tarjetas y filas de la loseta.
            let body = panel_layout(ed, EditorStep::Treasures).body;
            let mp = vec2(mouse_position().0, mouse_position().1);
            let wheel = mouse_wheel().1;
            if !ed.treasures.is_empty() && is_mouse_button_pressed(MouseButton::Left) {
                for (i, rect) in treasure_toolbar_rects(body).iter().enumerate() {
                    if point_in_rect(*rect, mp) {
                        match i {
                            0 => add_special_treasure(ed),
                            1 => open_treasure_multi_add_selector(ed),
                            _ => delete_selected_treasure(ed),
                        }
                        return EditorOutcome::Continue;
                    }
                }
                let list = treasure_list_rect(body, true);
                if point_in_rect(list, mp) {
                    let (start, rows) = treasure_list_visible(ed, list);
                    for row in 0..rows {
                        if point_in_rect(treasure_list_card_rect(list, row), mp) {
                            let idx = start + row;
                            if idx < ed.treasures.len() {
                                ed.treasure_index = idx;
                                ed.treasure_edit = None;
                                ed.status = format!(
                                    "Tesoro seleccionado: {}",
                                    clean_treasure_label(&ed.treasures[idx].label)
                                );
                            }
                            return EditorOutcome::Continue;
                        }
                    }
                }
                let detail = treasure_detail_rect(body);
                if point_in_rect(detail, mp) {
                    for (field, rect) in treasure_detail_field_rects(detail) {
                        if point_in_rect(rect, mp) {
                            open_treasure_field(ed, field);
                            return EditorOutcome::Continue;
                        }
                    }
                }
            } else if is_mouse_button_pressed(MouseButton::Left) && ed.treasures.is_empty() {
                for (i, rect) in treasure_toolbar_rects(body).iter().enumerate() {
                    if point_in_rect(*rect, mp) {
                        match i {
                            0 => add_special_treasure(ed),
                            1 => open_treasure_multi_add_selector(ed),
                            _ => {}
                        }
                        return EditorOutcome::Continue;
                    }
                }
            }
            if wheel.abs() > 0.01 && !ed.treasures.is_empty() {
                let list = treasure_list_rect(body, true);
                if point_in_rect(list, mp) {
                    if wheel > 0.0 {
                        ed.treasure_index = ed.treasure_index.saturating_sub(1);
                    } else if ed.treasure_index + 1 < ed.treasures.len() {
                        ed.treasure_index += 1;
                    }
                    ed.treasure_edit = None;
                }
            }
            if is_key_pressed(KeyCode::A) {
                add_special_treasure(ed);
            }
            if (is_key_pressed(KeyCode::Delete) || is_key_pressed(KeyCode::X))
                && !ed.treasures.is_empty()
            {
                delete_selected_treasure(ed);
            }
            let idx = ed.treasure_index;
            if is_key_pressed(KeyCode::Key1) && ed.treasures.get(idx).is_some() {
                open_treasure_field(ed, 1);
            }
            if is_key_pressed(KeyCode::Key2) && ed.treasures.get(idx).is_some() {
                open_treasure_field(ed, 2);
            }
            if is_key_pressed(KeyCode::Key3) && ed.treasures.get(idx).is_some() {
                open_treasure_field(ed, 3);
            }
            if is_key_pressed(KeyCode::Key4) && ed.treasures.get(idx).is_some() {
                open_treasure_field(ed, 4);
            }
            if is_key_pressed(KeyCode::Key5) && ed.treasures.get(idx).is_some() {
                open_treasure_field(ed, 5);
            }
            if is_key_pressed(KeyCode::M) {
                open_treasure_multi_add_selector(ed);
            }
            if is_key_pressed(KeyCode::Enter) {
                set_editor_step(ed, EditorStep::Mission);
                ed.status = "Misión: 1 Título · 2 Descripción · 3 Objetivo · 4 Notas".to_string();
            }
            if is_key_pressed(KeyCode::Escape) {
                set_editor_step(ed, EditorStep::Effects);
            }
        }
        EditorStep::Mission => {
            if let Some(mut edit) = ed.mission_edit.clone() {
                let shift = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
                if is_key_pressed(KeyCode::Enter) {
                    if shift && matches!(edit.field, 1 | 3) {
                        edit.buffer.push('\n');
                        ed.mission_edit = Some(edit);
                    } else {
                        let text = edit.buffer.trim_end().to_string();
                        match edit.field {
                            0 => {
                                ed.mission_title =
                                    text.lines().next().unwrap_or("").trim().to_string();
                            }
                            1 => ed.mission_description = text,
                            2 => {
                                ed.mission_objective =
                                    text.lines().next().unwrap_or("").trim().to_string();
                            }
                            _ => ed.mission_notes = text,
                        }
                        ed.mission_edit = None;
                        ed.status = "Texto de misión actualizado.".to_string();
                    }
                } else if is_key_pressed(KeyCode::Escape) {
                    ed.mission_edit = None;
                    ed.status = "Edición de misión cancelada.".to_string();
                } else {
                    if let Some(ch) = get_char_pressed()
                        && !ch.is_control()
                    {
                        let limit = match edit.field {
                            0 => 80,
                            2 => 160,
                            _ => 800,
                        };
                        if edit.buffer.chars().count() < limit {
                            edit.buffer.push(ch);
                        }
                    }
                    if is_key_pressed(KeyCode::Backspace) {
                        edit.buffer.pop();
                    }
                    ed.mission_edit = Some(edit);
                }
                return EditorOutcome::Continue;
            }
            if is_key_pressed(KeyCode::Up) {
                ed.mission_field = ed.mission_field.saturating_sub(1);
            }
            if is_key_pressed(KeyCode::Down) && ed.mission_field < 3 {
                ed.mission_field += 1;
            }
            let start_field = if is_key_pressed(KeyCode::Key1) {
                Some(0u8)
            } else if is_key_pressed(KeyCode::Key2) {
                Some(1)
            } else if is_key_pressed(KeyCode::Key3) {
                Some(2)
            } else if is_key_pressed(KeyCode::Key4) {
                Some(3)
            } else {
                None
            };
            if let Some(field) = start_field {
                let buffer = match field {
                    0 => ed.mission_title.clone(),
                    1 => ed.mission_description.clone(),
                    2 => ed.mission_objective.clone(),
                    _ => ed.mission_notes.clone(),
                };
                ed.mission_field = field as usize;
                ed.mission_edit = Some(MissionEdit { field, buffer });
            }
            if is_key_pressed(KeyCode::Enter) {
                set_editor_step(ed, EditorStep::Logic);
                ed.status =
                    "Objetivos y lógica: elige objetivo, salida, llaves y cerraduras.".to_string();
            }
            if is_key_pressed(KeyCode::Escape) {
                set_editor_step(ed, EditorStep::Treasures);
            }
        }
        EditorStep::Logic => {
            if let Some(mut edit) = ed.logic_edit.clone() {
                if is_key_pressed(KeyCode::Enter) {
                    let text = edit.buffer.trim().to_string();
                    match edit.field {
                        0 => {
                            ed.mission_objective =
                                text.lines().next().unwrap_or("").trim().to_string();
                            ed.logic_edit = None;
                            ed.status = "Texto del objetivo actualizado.".to_string();
                        }
                        1 => {
                            if text.is_empty() {
                                ed.status =
                                    "Escribe un objeto/llave o elige otro requisito.".to_string();
                                ed.logic_edit = Some(edit);
                            } else {
                                ed.exit_requires = crate::map::ExitRequirement::Item(text.clone());
                                ed.mission_key = text;
                                ed.logic_edit = None;
                                ed.status = format!(
                                    "Salida condicionada a llevar «{}».",
                                    exit_requirement_label(&ed.exit_requires)
                                );
                            }
                        }
                        _ => {
                            if text.is_empty() {
                                ed.status =
                                    "La llave/objeto actual no puede estar vacío.".to_string();
                                ed.logic_edit = Some(edit);
                            } else {
                                ed.mission_key = text;
                                ed.logic_edit = None;
                                ed.status = format!("Llave/objeto actual: {}.", ed.mission_key);
                            }
                        }
                    }
                } else if is_key_pressed(KeyCode::Escape) {
                    ed.logic_edit = None;
                    ed.status = "Edición de lógica cancelada.".to_string();
                } else {
                    if let Some(ch) = get_char_pressed()
                        && !ch.is_control()
                    {
                        let limit = match edit.field {
                            0 => 180,
                            _ => 64,
                        };
                        if edit.buffer.chars().count() < limit {
                            edit.buffer.push(ch);
                        }
                    }
                    if is_key_pressed(KeyCode::Backspace) {
                        edit.buffer.pop();
                    }
                    ed.logic_edit = Some(edit);
                }
                return EditorOutcome::Continue;
            }
            if is_key_pressed(KeyCode::Up) {
                ed.logic_field = ed.logic_field.saturating_sub(1);
            }
            if is_key_pressed(KeyCode::Down) && ed.logic_field < 2 {
                ed.logic_field += 1;
            }
            for i in 0..5 {
                let code = match i {
                    0 => KeyCode::Key1,
                    1 => KeyCode::Key2,
                    2 => KeyCode::Key3,
                    3 => KeyCode::Key4,
                    _ => KeyCode::Key5,
                };
                if is_key_pressed(code) {
                    apply_objective_template(ed, i);
                }
            }
            if is_key_pressed(KeyCode::T) {
                ed.logic_field = 0;
                ed.logic_edit = Some(LogicEdit {
                    field: 0,
                    buffer: ed.mission_objective.clone(),
                });
            }
            if is_key_pressed(KeyCode::I) {
                ed.logic_field = 1;
                let buffer = match &ed.exit_requires {
                    crate::map::ExitRequirement::Item(item) => item.clone(),
                    _ => String::new(),
                };
                ed.logic_edit = Some(LogicEdit { field: 1, buffer });
            }
            if is_key_pressed(KeyCode::K) {
                ed.logic_field = 2;
                ed.logic_edit = Some(LogicEdit {
                    field: 2,
                    buffer: ed.mission_key.clone(),
                });
            }
            if is_key_pressed(KeyCode::Enter) {
                let field = ed.logic_field.min(2) as u8;
                let buffer = match field {
                    0 => ed.mission_objective.clone(),
                    1 => match &ed.exit_requires {
                        crate::map::ExitRequirement::Item(item) => item.clone(),
                        _ => String::new(),
                    },
                    _ => ed.mission_key.clone(),
                };
                ed.logic_edit = Some(LogicEdit { field, buffer });
            }
            if is_key_pressed(KeyCode::R) {
                cycle_exit_requirement(ed);
            }
            if is_key_pressed(KeyCode::M)
                && let Err(err) = assign_key_to_selected_furniture(ed)
            {
                ed.status = err;
            }
            if is_key_pressed(KeyCode::N)
                && let Err(err) = assign_key_to_selected_enemy(ed)
            {
                ed.status = err;
            }
            if is_key_pressed(KeyCode::E)
                && let Err(err) = create_key_effect(ed)
            {
                ed.status = err;
            }
            if is_key_pressed(KeyCode::L) {
                handle_door_lock_key(ed);
            }
            if is_mouse_button_pressed(MouseButton::Left) {
                let mp = vec2(mouse_position().0, mouse_position().1);
                let mut clicked = false;
                for (i, rect) in logic_template_rects(panel_layout(ed, EditorStep::Logic).body)
                    .iter()
                    .enumerate()
                {
                    if point_in_rect(*rect, mp) {
                        apply_objective_template(ed, i);
                        clicked = true;
                        break;
                    }
                }
                if !clicked {
                    for (i, rect) in logic_exit_rects(panel_layout(ed, EditorStep::Logic).body)
                        .iter()
                        .enumerate()
                    {
                        if point_in_rect(*rect, mp) {
                            set_exit_requirement_choice(ed, i);
                            clicked = true;
                            break;
                        }
                    }
                }
                if !clicked {
                    for (i, rect) in logic_field_rects(panel_layout(ed, EditorStep::Logic).body)
                        .iter()
                        .enumerate()
                    {
                        if point_in_rect(*rect, mp) {
                            ed.logic_field = i;
                            clicked = true;
                            break;
                        }
                    }
                }
                if !clicked {
                    for (i, rect) in logic_action_rects(panel_layout(ed, EditorStep::Logic).body)
                        .iter()
                        .enumerate()
                    {
                        if point_in_rect(*rect, mp) {
                            match i {
                                0 => {
                                    if let Err(err) = assign_key_to_selected_furniture(ed) {
                                        ed.status = err;
                                    }
                                }
                                1 => {
                                    if let Err(err) = assign_key_to_selected_enemy(ed) {
                                        ed.status = err;
                                    }
                                }
                                2 => {
                                    if let Err(err) = create_key_effect(ed) {
                                        ed.status = err;
                                    }
                                }
                                _ => handle_door_lock_key(ed),
                            }
                            clicked = true;
                            break;
                        }
                    }
                }
                let _ = clicked;
            }
            if is_key_pressed(KeyCode::Escape) {
                set_editor_step(ed, EditorStep::Mission);
            }
        }
        EditorStep::Save => {
            if is_mouse_button_pressed(MouseButton::Left) {
                let mp = vec2(mouse_position().0, mouse_position().1);
                let rects = save_button_rects(panel_layout(ed, EditorStep::Save).body);
                if point_in_rect(rects[0], mp) {
                    match ed.save() {
                        Ok(path) => {
                            ed.status =
                                format!("Misión guardada en {path}. Puedes seguir editando.");
                        }
                        Err(err) => ed.status = err,
                    }
                    return EditorOutcome::Continue;
                }
                if point_in_rect(rects[1], mp) {
                    match ed.save() {
                        Ok(path) => return EditorOutcome::Play(path),
                        Err(err) => ed.status = err,
                    }
                    return EditorOutcome::Continue;
                }
                let hit = ed
                    .review_links
                    .iter()
                    .find(|(rect, _, _)| point_in_rect(*rect, mp))
                    .map(|&(_, x, y)| (x, y));
                if let Some((x, y)) = hit {
                    let (ox, oy, tile) = tile_px(ed, panel_width(ed));
                    let board_cx = (screen_width() - panel_width(ed)) / 2.0;
                    let board_cy = screen_height() / 2.0;
                    ed.pan.0 += board_cx - (ox + (x as f32 + 0.5) * tile);
                    ed.pan.1 += board_cy - (oy + (y as f32 + 0.5) * tile);
                    ed.selected_room = (ed.room_id_at(x, y) > 0).then(|| ed.room_id_at(x, y));
                    ed.status = format!("Revisión: saltar a ({x}, {y}).");
                    return EditorOutcome::Continue;
                }
            }
            if ed.loaded_path.is_none() {
                if let Some(ch) = get_char_pressed()
                    && (ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')
                    && ed.name.len() < 24
                {
                    ed.name.push(ch.to_ascii_lowercase());
                }
                if is_key_pressed(KeyCode::Backspace) {
                    ed.name.pop();
                }
                if ed.kind == EditorKind::Campaign {
                    if is_key_pressed(KeyCode::Left) {
                        ed.mission_slot = ed.mission_slot.saturating_sub(1).max(1);
                        ed.status = format!("Misión de campaña nº {}", ed.mission_slot);
                    }
                    if is_key_pressed(KeyCode::Right) {
                        ed.mission_slot = (ed.mission_slot + 1).min(99);
                        ed.status = format!("Misión de campaña nº {}", ed.mission_slot);
                    }
                }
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
    update_drag_input(ed, cell, is_mouse_button_down(MouseButton::Left));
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

pub fn place_at(ed: &mut EditorState, x: i32, y: i32) {
    ed.ensure_room_grid();
    match ed.tool {
        EntTool::Furniture(i) => {
            if let Some((name, symbol)) = FURNITURE_KINDS.get(i % FURNITURE_KINDS.len().max(1)) {
                let (bw, bh) = editor_furniture_base_size(name);
                let (w, h) = rotated_footprint(bw, bh, ed.rotation);
                if x + w as i32 > ed.width as i32 || y + h as i32 > ed.height as i32 {
                    ed.status = format!("El mueble {name} ({w}x{h}) no cabe en ({x},{y}).");
                    return;
                }
                erase_at(ed, x, y);
                ed.furniture_rotations.insert((x, y), ed.rotation);
                ed.furniture.push(EditorFurniture {
                    x,
                    y,
                    name: name.to_string(),
                    symbol: *symbol,
                    blocks_movement: true,
                    blocks_vision: crate::map::map::inferred_blocks_vision(name),
                });
                ed.status = format!(
                    "Mueble {name} colocado en ({x},{y}) {}x{}, giro {}º",
                    w, h, ed.rotation
                );
            }
        }
        EntTool::Overlay(i) => {
            if let Some((name, symbol, vision)) = OVERLAY_KINDS.get(i % OVERLAY_KINDS.len().max(1))
            {
                let (bw, bh) = editor_furniture_base_size(name);
                let (w, h) = rotated_footprint(bw, bh, ed.rotation);
                if x + w as i32 > ed.width as i32 || y + h as i32 > ed.height as i32 {
                    ed.status = format!("El item {name} ({w}x{h}) no cabe en ({x},{y}).");
                    return;
                }
                erase_at(ed, x, y);
                ed.furniture_rotations.insert((x, y), ed.rotation);
                ed.furniture.push(EditorFurniture {
                    x,
                    y,
                    name: name.to_string(),
                    symbol: *symbol,
                    blocks_movement: false,
                    blocks_vision: *vision,
                });
                ed.status = format!(
                    "Item {name} colocado en ({x},{y}) {}x{}, giro {}º",
                    w, h, ed.rotation
                );
            }
        }
        _ => {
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
                EntTool::Eraser => {}
                EntTool::Furniture(_) | EntTool::Overlay(_) => {}
            }
        }
    }
}

pub fn erase_at(ed: &mut EditorState, x: i32, y: i32) {
    ed.selection = None;
    ed.drag = None;
    ed.entries.retain(|&(ex, ey)| !(ex == x && ey == y));
    ed.heroes.retain(|e| !(e.x == x && e.y == y));
    ed.monsters.retain(|e| !(e.x == x && e.y == y));
    ed.hero_extras
        .retain(|(hx, hy, _), _| !(*hx == x && *hy == y));
    ed.monster_meta
        .retain(|(mx, my, _), _| !(*mx == x && *my == y));
    let covers: Vec<bool> = ed
        .furniture
        .iter()
        .map(|f| ed.furniture_covers(f, x, y))
        .collect();
    let mut removed_anchors = Vec::new();
    for (i, f) in ed.furniture.iter().enumerate() {
        if covers[i] {
            removed_anchors.push((f.x, f.y));
        }
    }
    let mut idx = 0usize;
    ed.furniture.retain(|_| {
        let keep = !covers[idx];
        idx += 1;
        keep
    });
    for anchor in removed_anchors {
        ed.furniture_rotations.remove(&anchor);
        ed.furniture_footprints.remove(&anchor);
        ed.furniture_extras.remove(&anchor);
        ed.furniture_explicit_rotation.remove(&anchor);
    }
}

fn resolve_existing_map(path: &str) -> Option<std::path::PathBuf> {
    let direct = std::path::Path::new(path);
    if direct.is_file() {
        return Some(direct.to_path_buf());
    }
    let in_project = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    in_project.is_file().then_some(in_project)
}

fn is_default_field(value: &str) -> bool {
    matches!(
        value.trim().to_ascii_lowercase().as_str(),
        "" | "-" | "none" | "default" | "ninguno"
    )
}

fn raw_base_path(content: &str) -> Option<String> {
    let lines: Vec<&str> = content.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        let t = line.trim();
        if !t.to_ascii_uppercase().starts_with("[BASE]") {
            continue;
        }
        let inline = t
            .split_once(']')
            .map(|(_, rest)| rest.trim().to_string())
            .unwrap_or_default();
        if !inline.is_empty() {
            return Some(inline);
        }
        for next in lines.iter().skip(i + 1) {
            let cand = next.trim();
            if cand.is_empty() || cand.starts_with('#') {
                continue;
            }
            if cand.starts_with('[') {
                break;
            }
            return Some(cand.to_string());
        }
    }
    None
}

fn normalized_mission_path(path: &str) -> String {
    let p = std::path::Path::new(path);
    let candidate = if p.is_absolute() {
        p.to_path_buf()
    } else {
        let in_project = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(p);
        if in_project.is_file() {
            in_project
        } else {
            p.to_path_buf()
        }
    };
    let absolute = std::fs::canonicalize(&candidate).unwrap_or(candidate);
    let manifest = std::fs::canonicalize(env!("CARGO_MANIFEST_DIR"))
        .unwrap_or_else(|_| std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")));
    if let Ok(rel) = absolute.strip_prefix(&manifest) {
        rel.to_string_lossy().replace('\\', "/")
    } else {
        absolute.to_string_lossy().replace('\\', "/")
    }
}

fn project_write_path(path: &str) -> std::path::PathBuf {
    let p = std::path::Path::new(path);
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(p)
    }
}

/// Devuelve el contenido de la plantilla y una ruta normalizada que se puede
/// resolver desde cualquier directorio de trabajo (relativa al proyecto o
/// absoluta si la plantilla está fuera de él).
fn read_base_template_text(
    base_path: &str,
    mission_path: &str,
) -> Result<(String, String), String> {
    let mut candidates = Vec::new();
    let mission = std::path::Path::new(mission_path);
    if let Some(parent) = mission.parent() {
        candidates.push(parent.join(base_path));
    }
    candidates.push(std::path::PathBuf::from(base_path));
    candidates.push(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(base_path));
    let manifest = std::fs::canonicalize(env!("CARGO_MANIFEST_DIR"))
        .unwrap_or_else(|_| std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")));
    for candidate in candidates {
        if let Ok(text) = std::fs::read_to_string(&candidate) {
            let absolute = std::fs::canonicalize(&candidate).unwrap_or(candidate);
            let normalized = if let Ok(rel) = absolute.strip_prefix(&manifest) {
                rel.to_string_lossy().replace('\\', "/")
            } else {
                absolute.to_string_lossy().replace('\\', "/")
            };
            return Ok((text, normalized));
        }
    }
    Err(format!(
        "No se encuentra la plantilla [BASE] '{base_path}'."
    ))
}

type TemplateGrid = (usize, usize, Vec<Tile>, Vec<Vec<u32>>);

fn parse_template_grid(text: &str) -> Result<TemplateGrid, String> {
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
        return Err("La plantilla [BASE] no tiene un [TILES] rectangular.".into());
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
    Ok((width, height, tiles, rooms))
}

fn section_key(line: &str) -> Option<String> {
    let t = line.trim();
    if !t.starts_with('[') {
        return None;
    }
    let end = t.find(']')?;
    let inner = t[1..end].trim().to_ascii_uppercase();
    const KEYS: &[&str] = &[
        "TILES",
        "ENTITIES",
        "OBJECTS",
        "OBJETOS",
        "ROOM_TILES",
        "TILES_HABITACION",
        "TILES_HABITACIÓN",
        "DOORS",
        "STAIRS",
        "TRAPS",
        "TRAMPAS",
        "TELEPORT",
        "TELETRANSPORTE",
        "MINE_GOLD",
        "ORO_MINA",
        "TRAPDOOR",
        "TRAMPILLA",
        "TUNNEL",
        "TUNEL",
        "PORTAL",
        "PORTALES",
        "EXIT",
        "SALIDA",
        "ROOM_NOTE",
        "NOTA_SALA",
        "LOCK",
        "CERRADURA",
        "EFFECT",
        "EFECTO",
        "ENTRY",
        "ENTRADA",
        "LABEL",
        "LETRA",
        "MISSION",
        "OBJECTIVE",
        "OBJETIVO",
        "NOTES",
        "NOTAS",
        "RIFT",
        "FISURA",
        "HEART",
        "CORAZON",
        "CORAZÓN",
        "NO_SHOP",
        "OBJECTIVE_ENDS",
        "OBJETIVO_FINAL",
        "REFUERZOS",
        "REINFORCEMENTS",
        "FORJA",
        "FORGE",
        "WATER",
        "AGUA",
        "BLACK_MARKET",
        "MERCADO_NEGRO",
        "DISGUISE",
        "DISFRAZ",
        "REPUTATION",
        "REPUTACION",
        "REPUTACIÓN",
        "DARKNESS",
        "OSCURIDAD",
        "OSCURIDAD_MAGICA",
        "OSCURIDAD_MÁGICA",
        "BASE",
    ];
    if inner == "BASE" {
        return Some(inner);
    }
    if !KEYS.contains(&inner.as_str()) {
        return None;
    }
    if !t[end + 1..].trim().is_empty() {
        return None;
    }
    Some(inner)
}

fn split_raw_sections(content: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut current: Option<(String, Vec<&str>)> = None;
    for line in content.lines() {
        if let Some(key) = section_key(line) {
            if let Some((k, lines)) = current.take() {
                out.push((k, lines.join("\n")));
            }
            current = Some((key, vec![line]));
        } else if let Some((_, lines)) = current.as_mut() {
            lines.push(line);
        }
    }
    if let Some((k, lines)) = current {
        out.push((k, lines.join("\n")));
    }
    out
}

fn is_regenerated_section(key: &str) -> bool {
    matches!(
        key,
        "TILES"
            | "MISSION"
            | "OBJECTIVE"
            | "OBJETIVO"
            | "NOTES"
            | "NOTAS"
            | "ENTRY"
            | "ENTRADA"
            | "EXIT"
            | "SALIDA"
            | "STAIRS"
            | "TILE_ROT"
            | "TILE_ROTATIONS"
            | "GIROS"
            | "ENTITIES"
            | "OBJECTS"
            | "OBJETOS"
            | "ROOM_TILES"
            | "TILES_HABITACION"
            | "TILES_HABITACIÓN"
            | "EFFECT"
            | "EFECTO"
            | "NO_SHOP"
            | "TELEPORT"
            | "TELETRANSPORTE"
            | "MINE_GOLD"
            | "ORO_MINA"
            | "DOORS"
            | "TUNNEL"
            | "TUNEL"
            | "TÚNEL"
            | "PORTAL"
            | "PORTALES"
            | "TRAPDOOR"
            | "TRAMPILLA"
            | "LOCK"
            | "CERRADURA"
            | "BASE"
            | "TRAPS"
            | "TRAMPAS"
            | "DARKNESS"
            | "OSCURIDAD"
            | "OSCURIDAD_MAGICA"
            | "OSCURIDAD_MÁGICA"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn all_categories() -> Vec<PaletteCategory> {
        PaletteCategory::PAINT.to_vec()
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
            OVERLAY_KINDS.len() - 2 + 7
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

        ed.step = EditorStep::Paint;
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
    fn room_tiles_palette_uses_folders_with_base_first() {
        use crate::map::room_tile::{ROOM_TILE_FOLDERS, ROOM_TILE_IMAGES, room_tile_in_folder};
        let mut ed = EditorState::new();
        ed.step = EditorStep::Paint;
        ed.palette_category = PaletteCategory::RoomTiles;

        let folders = palette_entries_for_state(&ed, PaletteCategory::RoomTiles);
        assert_eq!(folders.len(), ROOM_TILE_FOLDERS.len());
        assert_eq!(folders[0].label, "Base");
        assert_eq!(folders[0].action, PaletteAction::RoomTileFolder(0));
        assert_eq!(folders[1].label, "Descent_2_Tiles");
        assert_eq!(folders[2].label, "Dun");
        assert_eq!(folders[3].label, "Loke_Maps");
        assert_eq!(folders[4].label, "Module_Tiles");
        assert!(folders.iter().all(|entry| entry.image.is_some()));

        let mut total_tiles = 0;
        for folder in 0..ROOM_TILE_FOLDERS.len() {
            apply_palette_action(&mut ed, PaletteAction::RoomTileFolder(folder));
            assert_eq!(ed.room_tile_folder, Some(folder));
            assert_eq!(ed.room_tile_choice, None);
            assert_eq!(ed.palette_category, PaletteCategory::RoomTiles);
            let entries = palette_entries_for_state(&ed, PaletteCategory::RoomTiles);
            assert_eq!(entries[0].action, PaletteAction::RoomTilesRoot);
            let tiles: Vec<usize> = entries[1..]
                .iter()
                .filter_map(|entry| match entry.action {
                    PaletteAction::RoomTile(i) => Some(i),
                    _ => None,
                })
                .collect();
            let expected = ROOM_TILE_IMAGES
                .iter()
                .filter(|(_, path)| room_tile_in_folder(path, folder))
                .count();
            assert_eq!(tiles.len(), expected, "carpeta {folder}");
            assert!(expected > 0, "carpeta {folder} vacía");
            if folder == 0 {
                assert_eq!(expected, 58, "la carpeta Base son las 58 originales");
            }
            total_tiles += tiles.len();
        }
        assert_eq!(total_tiles, ROOM_TILE_IMAGES.len());

        apply_palette_action(&mut ed, PaletteAction::RoomTilesRoot);
        assert_eq!(ed.room_tile_folder, None);
        assert_eq!(ed.room_tile_choice, None);
        let entries = palette_entries_for_state(&ed, PaletteCategory::RoomTiles);
        assert_eq!(entries.len(), ROOM_TILE_FOLDERS.len());
        assert!(
            entries
                .iter()
                .all(|entry| matches!(entry.action, PaletteAction::RoomTileFolder(_)))
        );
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

        ed.step = EditorStep::Paint;
        ed.tool = EntTool::Monster(0);
        ed.entity_tool_active = true;
        let piece = selected_piece(&ed, PaletteCategory::Monsters);
        assert_eq!(piece.label, "Goblin");
        assert!(piece.image.is_some());
    }

    fn normalize_label(s: &str) -> String {
        crate::gfx::assets::normalize_piece_name(s)
    }

    fn collect_txt_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                collect_txt_files(&path, out);
            } else if path.extension().and_then(|e| e.to_str()) == Some("txt") {
                out.push(path);
            }
        }
    }

    fn png_size(path: &Path) -> (u32, u32) {
        let bytes = std::fs::read(path).expect("leer imagen");
        if bytes.len() >= 24 && &bytes[..8] == b"\x89PNG\r\n\x1a\n" {
            let w = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
            let h = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
            return (w, h);
        }
        // JPEG: buscar un marcador SOF (0xC0..0xCF salvo DHT/JPG/DAC).
        assert!(
            bytes.len() >= 4 && bytes[0] == 0xFF && bytes[1] == 0xD8,
            "no es PNG ni JPEG: {}",
            path.display()
        );
        let mut i = 2;
        while i + 4 <= bytes.len() {
            if bytes[i] != 0xFF {
                i += 1;
                continue;
            }
            while i < bytes.len() && bytes[i] == 0xFF {
                i += 1;
            }
            if i >= bytes.len() {
                break;
            }
            let marker = bytes[i];
            i += 1;
            if marker == 0xD8 || marker == 0xD9 || (0xD0..=0xD7).contains(&marker) {
                continue;
            }
            if i + 2 > bytes.len() {
                break;
            }
            let seg_len = u16::from_be_bytes([bytes[i], bytes[i + 1]]) as usize;
            if matches!(
                marker,
                0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF
            ) {
                assert!(i + 7 <= bytes.len(), "SOF truncado: {}", path.display());
                let h = u16::from_be_bytes([bytes[i + 3], bytes[i + 4]]) as u32;
                let w = u16::from_be_bytes([bytes[i + 5], bytes[i + 6]]) as u32;
                return (w, h);
            }
            i += seg_len;
        }
        panic!("JPEG sin cabecera SOF: {}", path.display());
    }

    #[test]
    fn palette_has_no_duplicate_pieces_and_covers_map_objects() {
        let mut seen = HashSet::new();
        for category in all_categories() {
            for entry in palette_entries(category) {
                let key = normalize_label(entry.label);
                assert!(
                    seen.insert(key.clone()),
                    "pieza duplicada en la paleta: '{}' ({category:?})",
                    entry.label
                );
                let image = entry.image.expect("miniatura");
                assert!(
                    Path::new(env!("CARGO_MANIFEST_DIR")).join(image).exists(),
                    "no existe {image} para {}",
                    entry.label
                );
            }
        }
        for (name, _) in FURNITURE_KINDS {
            assert_eq!(canonical_furniture_name(name), Some(*name), "{name}");
            let image = crate::gfx::assets::furniture_icon(name)
                .unwrap_or_else(|| panic!("mueble sin icono: {name}"));
            assert!(
                Path::new(env!("CARGO_MANIFEST_DIR")).join(image).exists(),
                "no existe {image} para {name}"
            );
        }
        for (name, _, _) in OVERLAY_KINDS {
            assert_eq!(canonical_overlay_name(name), Some(*name), "{name}");
            let image = crate::gfx::assets::furniture_icon(name)
                .unwrap_or_else(|| panic!("capa sin icono: {name}"));
            assert!(
                Path::new(env!("CARGO_MANIFEST_DIR")).join(image).exists(),
                "no existe {image} para {name}"
            );
        }
        for (name, _) in crate::map::room_tile::ROOM_TILE_IMAGES {
            assert!(
                crate::map::room_tile::room_tile_size(name).is_some(),
                "loseta sin tamaño nominal: {name}"
            );
        }
        // Todos los muebles/objetos usados en los mapas deben estar cubiertos
        // por la paleta y tener icono existente.
        let maps_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("maps");
        let mut files = Vec::new();
        collect_txt_files(&maps_dir, &mut files);
        assert!(!files.is_empty(), "no se encontraron mapas");
        for file in files {
            let text = std::fs::read_to_string(&file).expect("leer mapa");
            for raw in text.lines() {
                let line = raw.trim();
                if line.starts_with('#') {
                    continue;
                }
                let (is_overlay, rest) = if let Some(rest) = line.strip_prefix("Overlay,") {
                    (true, rest)
                } else if let Some(rest) = line.strip_prefix("Furniture,") {
                    (false, rest)
                } else {
                    continue;
                };
                let parts: Vec<&str> = rest.split(',').map(str::trim).collect();
                let Some(name) = parts.get(3) else {
                    continue;
                };
                let canonical = if is_overlay {
                    canonical_overlay_name(name)
                } else {
                    canonical_furniture_name(name)
                };
                assert!(
                    canonical.is_some(),
                    "objeto de {} sin entrada en la paleta: '{name}'",
                    file.display()
                );
                let image = crate::gfx::assets::furniture_icon(name)
                    .unwrap_or_else(|| panic!("objeto sin icono: '{name}' en {}", file.display()));
                assert!(
                    Path::new(env!("CARGO_MANIFEST_DIR")).join(image).exists(),
                    "no existe {image} para '{name}'"
                );
            }
        }
    }

    #[test]
    fn room_tile_sizes_match_png_dimensions_and_rotation_swaps_axes() {
        for (name, path) in crate::map::room_tile::ROOM_TILE_IMAGES {
            let (px_w, px_h) = png_size(&Path::new(env!("CARGO_MANIFEST_DIR")).join(path));
            let expected = (
                (px_w as f32 / crate::map::room_tile::ROOM_TILE_PX_PER_CELL).round() as u32,
                (px_h as f32 / crate::map::room_tile::ROOM_TILE_PX_PER_CELL).round() as u32,
            );
            assert_eq!(
                crate::map::room_tile::room_tile_size(name),
                Some(expected),
                "tamaño de {name}"
            );
        }
        assert_eq!(
            crate::map::room_tile::room_tile_size("Throne_room"),
            Some((5, 6))
        );
        assert_eq!(rotated_footprint(5, 6, 0), (5, 6));
        assert_eq!(rotated_footprint(5, 6, 90), (6, 5));
        assert_eq!(rotated_footprint(5, 6, 180), (5, 6));
        assert_eq!(rotated_footprint(5, 6, 270), (6, 5));
    }

    fn floor_editor(width: usize, height: usize, room: u32) -> EditorState {
        let mut ed = EditorState::new();
        ed.width = width;
        ed.height = height;
        ed.tiles = vec![Tile::Floor; width * height];
        ed.room_ids = vec![vec![room; width]; height];
        ed.heroes.push(EditorHero {
            x: 1,
            y: 1,
            class: "Barbarian".to_string(),
        });
        ed
    }

    #[test]
    fn editor_places_room_tile_with_one_click_and_roundtrips() {
        let mut ed = floor_editor(14, 12, 1);
        let idx = crate::map::room_tile::ROOM_TILE_IMAGES
            .iter()
            .position(|(n, _)| *n == "Throne_room")
            .expect("Throne_room");
        ed.room_tile_choice = Some(idx);
        ed.rotation = 90;
        ed.place_room_tile_at(2, 1).expect("colocar loseta");
        assert_eq!(ed.room_tiles.len(), 1);
        let tile = &ed.room_tiles[0];
        assert_eq!(
            (tile.room, tile.x, tile.y, tile.w, tile.h, tile.rotation),
            (1, 2, 1, 6, 5, 90)
        );
        let text = ed.render_map().expect("render");
        assert!(
            text.contains("1, Throne_room, x=2, y=1, w=6, h=5, giro=90"),
            "{text}"
        );
        let map = crate::map::Map::parse(&text).expect("parse");
        let rt = map.room_tile_for(1).expect("loseta");
        assert_eq!((rt.x, rt.y, rt.w, rt.h, rt.rotation), (2, 1, 6, 5, 90));

        // Un clic junto al borde ajusta el ancla para no salir del tablero.
        ed.rotation = 0;
        ed.place_room_tile_at(13, 11)
            .expect("loseta junto al borde");
        let tile = ed.room_tiles.iter().find(|t| t.room == 1).unwrap();
        assert_eq!(
            (tile.x, tile.y, tile.w, tile.h, tile.rotation),
            (9, 6, 5, 6, 0)
        );
        let map = crate::map::Map::parse(&ed.render_map().unwrap()).expect("parse borde");
        let rt = map.room_tile_for(1).unwrap();
        assert!(rt.x >= 0 && rt.y >= 0);
        assert!(rt.x + rt.w as i32 <= 14 && rt.y + rt.h as i32 <= 12);

        // Girar la loseta existente intercambia ancho/alto y sigue siendo válida.
        assert!(ed.rotate_room_tile_at(10, 7));
        let tile = ed.room_tiles.iter().find(|t| t.room == 1).unwrap();
        assert_eq!(tile.rotation, 90);
        assert_eq!((tile.w, tile.h), (6, 5));
        assert!(tile.x + tile.w as i32 <= 14 && tile.y + tile.h as i32 <= 12);
        let map = crate::map::Map::parse(&ed.render_map().unwrap()).expect("parse girada");
        assert_eq!(map.room_tile_for(1).unwrap().rotation, 90);

        // Sobre muro sin sala se genera una sala nueva con suelo en la huella.
        let mut walls = EditorState::new();
        walls.tiles = vec![Tile::Wall; walls.width * walls.height];
        walls.room_ids = vec![vec![0; walls.width]; walls.height];
        walls.heroes.push(EditorHero {
            x: 0,
            y: 0,
            class: "Barbarian".to_string(),
        });
        walls.room_tile_choice = Some(idx);
        assert!(
            walls.room_tile_preview_at(0, 0).is_some(),
            "la vista previa debe ser válida sobre muro"
        );
        walls
            .place_room_tile_at(0, 0)
            .expect("generar sala desde la loseta");
        assert_eq!(walls.room_tiles.len(), 1);
        let rt = walls.room_tiles[0].clone();
        assert!(rt.room > 0, "se asigna una sala nueva");
        assert_eq!((rt.x, rt.y, rt.w, rt.h), (0, 0, 5, 6));
        for y in 0..6 {
            for x in 0..5 {
                assert_eq!(walls.tile_at(x, y), Tile::Floor, "suelo en ({x},{y})");
                assert_eq!(walls.room_id_at(x, y), rt.room, "sala en ({x},{y})");
            }
        }
        assert_eq!(walls.tile_at(5, 0), Tile::Wall);
        assert_eq!(walls.room_id_at(5, 0), 0);
        let text = walls.render_map().expect("render sala generada");
        assert!(
            text.contains(&format!("{}, Throne_room, x=0, y=0, w=5, h=6", rt.room)),
            "{text}"
        );
        let map = crate::map::Map::parse(&text).expect("parse sala generada");
        assert_eq!(map.room_id_at(2, 2), rt.room);
        assert_eq!(map.tile_at(2, 2), Some(&Tile::Floor));

        // Otra loseta en zona vacía distinta recibe otra sala y no borra la anterior.
        walls.rotation = 0;
        walls.place_room_tile_at(0, 6).expect("segunda sala nueva");
        assert_eq!(walls.room_tiles.len(), 2);
        let rooms: HashSet<u32> = walls.room_tiles.iter().map(|t| t.room).collect();
        assert_eq!(rooms.len(), 2, "cada loseta nueva genera su propia sala");
        assert!(rooms.iter().all(|&r| r > 0));
    }

    #[test]
    fn room_tile_on_existing_floor_respects_room_ids_and_fills_walls() {
        let mut ed = floor_editor(14, 12, 1);
        let idx = crate::map::room_tile::ROOM_TILE_IMAGES
            .iter()
            .position(|(n, _)| *n == "Throne_room")
            .expect("Throne_room");
        // Zona con dos salas existentes (1 y 5) y dos muros en la huella.
        ed.room_ids[2][2] = 5;
        ed.room_ids[2][3] = 5;
        ed.tiles[ed.width + 2] = Tile::Wall;
        ed.tiles[ed.width + 3] = Tile::Wall;
        ed.room_ids[1][2] = 0;
        ed.room_ids[1][3] = 0;
        ed.room_tile_choice = Some(idx);
        ed.rotation = 0;
        ed.place_room_tile_at(2, 1).expect("colocar sobre mixto");
        let tile = ed.room_tiles[0].clone();
        assert_eq!(tile.room, 5, "usa la sala existente más cercana");
        // Las casillas que ya tenían suelo conservan exactamente su id.
        assert_eq!(ed.room_id_at(2, 2), 5);
        assert_eq!(ed.room_id_at(3, 2), 5);
        assert_eq!(ed.room_id_at(4, 2), 1);
        assert_eq!(ed.tile_at(4, 2), Tile::Floor);
        // Los muros se convierten en suelo de la sala elegida.
        assert_eq!(ed.tile_at(2, 1), Tile::Floor);
        assert_eq!(ed.tile_at(3, 1), Tile::Floor);
        assert_eq!(ed.room_id_at(2, 1), 5);
        assert_eq!(ed.room_id_at(3, 1), 5);
    }

    #[test]
    fn editor_rotates_doors_and_normalizes_edges() {
        let mut ed = floor_editor(10, 10, 1);
        ed.doors.push(crate::map::map::DoorEdge {
            x: 2,
            y: 2,
            dir: 0,
            open: false,
            secret: false,
            was_secret: false,
            double: false,
            kind: Default::default(),
        });
        assert!(ed.rotate_door_at(2, 2));
        assert_eq!((ed.doors[0].x, ed.doors[0].y, ed.doors[0].dir), (2, 2, 1));
        assert!(ed.rotate_door_at(2, 2));
        assert_eq!((ed.doors[0].x, ed.doors[0].y, ed.doors[0].dir), (1, 2, 0));
        assert!(ed.rotate_door_at(2, 2));
        assert_eq!((ed.doors[0].x, ed.doors[0].y, ed.doors[0].dir), (2, 1, 1));
        assert!(ed.rotate_door_at(2, 2));
        assert_eq!((ed.doors[0].x, ed.doors[0].y, ed.doors[0].dir), (2, 2, 0));
        let text = ed.render_map().expect("render puertas");
        assert!(text.contains("[DOORS]\n2, 2, E"), "{text}");
        let map = crate::map::Map::parse(&text).expect("parse puertas");
        assert!(map.doors.iter().any(|d| d.x == 2 && d.y == 2 && d.dir == 0));

        // Girar contra el borde no crea puertas fuera del tablero.
        ed.doors = vec![crate::map::map::DoorEdge {
            x: 0,
            y: 0,
            dir: 1,
            open: false,
            secret: false,
            was_secret: false,
            double: false,
            kind: Default::default(),
        }];
        assert!(!ed.rotate_door_at(0, 0));
        assert_eq!((ed.doors[0].x, ed.doors[0].y, ed.doors[0].dir), (0, 0, 1));

        // Colocación en las cuatro orientaciones normaliza Oeste/Norte.
        let mut place = floor_editor(10, 10, 1);
        place.toggle_door_edge_at(3, 3, false, 0).unwrap();
        place.toggle_door_edge_at(3, 3, false, 90).unwrap();
        place.toggle_door_edge_at(3, 3, false, 180).unwrap();
        place.toggle_door_edge_at(3, 3, false, 270).unwrap();
        assert!(
            place
                .doors
                .iter()
                .any(|d| d.x == 3 && d.y == 3 && d.dir == 0)
        );
        assert!(
            place
                .doors
                .iter()
                .any(|d| d.x == 3 && d.y == 3 && d.dir == 1)
        );
        assert!(
            place
                .doors
                .iter()
                .any(|d| d.x == 2 && d.y == 3 && d.dir == 0)
        );
        assert!(
            place
                .doors
                .iter()
                .any(|d| d.x == 3 && d.y == 2 && d.dir == 1)
        );
        place.toggle_door_edge_at(3, 3, false, 0).unwrap();
        assert!(
            !place
                .doors
                .iter()
                .any(|d| d.x == 3 && d.y == 3 && d.dir == 0)
        );
        assert!(place.toggle_door_edge_at(0, 0, true, 180).is_err());
    }

    #[test]
    fn editor_rotates_furniture_and_persists_giro() {
        let mut ed = floor_editor(10, 10, 1);
        let mesa = FURNITURE_KINDS
            .iter()
            .position(|(n, _)| *n == "Mesa")
            .expect("Mesa");
        ed.tool = EntTool::Furniture(mesa);
        ed.rotation = 90;
        place_at(&mut ed, 2, 2);
        assert_eq!(ed.furniture.len(), 1);
        assert_eq!(ed.furniture_rotation_at(2, 2), 90);
        let text = ed.render_map().expect("render mesa girada");
        assert!(
            text.contains("Furniture, 2, 2, 1, Mesa, 2, 3, giro=90"),
            "{text}"
        );
        let map = crate::map::Map::parse(&text).expect("parse mesa girada");
        let mesa_f = map.furniture.iter().find(|f| f.name == "Mesa").unwrap();
        assert_eq!(
            (mesa_f.width, mesa_f.height, mesa_f.rotation),
            (2, 3, Some(1))
        );

        assert!(ed.rotate_furniture_at(2, 2));
        assert_eq!(ed.furniture_rotation_at(2, 2), 180);
        let text = ed.render_map().expect("render mesa 180");
        assert!(
            text.contains("Furniture, 2, 2, 1, Mesa, 3, 2, giro=180"),
            "{text}"
        );
        let map = crate::map::Map::parse(&text).expect("parse mesa 180");
        let mesa_f = map.furniture.iter().find(|f| f.name == "Mesa").unwrap();
        assert_eq!(
            (mesa_f.width, mesa_f.height, mesa_f.rotation),
            (3, 2, Some(2))
        );
    }

    #[test]
    fn editor_resize_preserves_overlap_and_clamps_limits() {
        let mut ed = EditorState::new();
        ed.tiles[2 * ed.width + 2] = Tile::Floor;
        ed.room_ids[2][2] = 1;
        ed.paint_tile_at(2, 2, Brush::Floor);
        ed.heroes.push(EditorHero {
            x: 2,
            y: 2,
            class: "Barbarian".to_string(),
        });
        assert!(ed.resize_map(20, 16));
        assert_eq!((ed.width, ed.height), (20, 16));
        assert_eq!(ed.tile_at(2, 2), Tile::Floor);
        assert_eq!(ed.room_id_at(2, 2), 1);
        assert_eq!(ed.heroes.len(), 1);
        assert_eq!(
            ed.tile_at(19, 15),
            Tile::Wall,
            "lo nuevo se rellena con muro"
        );

        // Al encoger se conserva lo que cabe y se descartan entidades fuera.
        ed.heroes.push(EditorHero {
            x: 10,
            y: 10,
            class: "Dwarf".to_string(),
        });
        assert!(ed.resize_map(8, 8));
        assert_eq!((ed.width, ed.height), (8, 8));
        assert_eq!(ed.tile_at(2, 2), Tile::Floor);
        assert_eq!(ed.heroes.len(), 1);
        assert_eq!(ed.heroes[0].class, "Barbarian");

        // Límites 8..64 x 8..64 y sin cambios si repite tamaño.
        assert!(ed.resize_map(1, 999));
        assert_eq!((ed.width, ed.height), (8, 64));
        assert!(ed.resize_map(999, 1));
        assert_eq!((ed.width, ed.height), (64, 8));
        assert!(!ed.resize_map(64, 8));
    }

    #[test]
    fn editor_common_board_preserves_rooms_and_base_mask() {
        let mut ed = EditorState::new();
        ed.load_common_board().expect("tablero común");
        assert_eq!((ed.width, ed.height), (28, 21));
        let distinct: HashSet<u32> = ed
            .room_ids
            .iter()
            .flatten()
            .copied()
            .filter(|r| *r > 0)
            .collect();
        assert!(distinct.len() >= 10, "pocas salas distintas: {distinct:?}");
        assert_eq!(ed.room_ids[2][2], 1);
        assert_eq!(ed.room_ids[2][7], 9);
        assert_eq!(ed.room_ids[2][11], 3);
        assert_eq!(ed.room_ids[1][1], 0);
        ed.heroes.push(EditorHero {
            x: 2,
            y: 2,
            class: "Barbarian".to_string(),
        });
        let text = ed.render_map().expect("render tablero común");
        assert!(text.contains("[BASE]"));
        assert!(text.contains("maps/templates/board.txt"));
        let map =
            crate::map::Map::parse_with_base(&text, "maps/test_board.txt").expect("parse base");
        assert_eq!((map.width, map.height), (28, 21));
        for y in 0..ed.height {
            for x in 0..ed.width {
                assert_eq!(
                    map.room_id_at(x as i32, y as i32),
                    ed.room_ids[y][x],
                    "sala en ({x},{y})"
                );
            }
        }
    }

    #[test]
    fn editor_room_tiles_and_entities_use_real_rooms() {
        let mut ed = EditorState::new();
        ed.load_common_board().expect("tablero común");
        // Sala 1 es el bloque 4x4 de (2,2); Battle_room es 4x4.
        let idx = crate::map::room_tile::ROOM_TILE_IMAGES
            .iter()
            .position(|(n, _)| *n == "Battle_room")
            .unwrap();
        ed.room_tile_choice = Some(idx);
        ed.rotation = 0;
        ed.place_room_tile_at(2, 2).expect("loseta en sala 1");
        assert_eq!(ed.room_tiles[0].room, 1);
        assert_eq!(
            (
                ed.room_tiles[0].x,
                ed.room_tiles[0].y,
                ed.room_tiles[0].w,
                ed.room_tiles[0].h
            ),
            (2, 2, 4, 4)
        );
        ed.heroes.push(EditorHero {
            x: 2,
            y: 2,
            class: "Barbarian".to_string(),
        });
        ed.monsters.push(EditorMonster {
            x: 6,
            y: 2,
            race: "Goblin".to_string(),
        });
        ed.furniture.push(EditorFurniture {
            x: 3,
            y: 3,
            name: "Mesa".to_string(),
            symbol: 'T',
            blocks_movement: true,
            blocks_vision: false,
        });
        let text = ed.render_map().expect("render");
        let map = crate::map::Map::parse_with_base(&text, "maps/test_rooms.txt").expect("parse");
        let rt = map.room_tile_for(1).expect("loseta sala 1");
        assert_eq!(rt.image, "Battle_room");
        assert!(map.entity_placements.iter().any(|p| {
            p.entity.position.x == 2 && p.entity.position.y == 2 && p.declared_room == 1
        }));
        assert!(map.entity_placements.iter().any(|p| {
            p.entity.position.x == 6 && p.entity.position.y == 2 && p.declared_room == 9
        }));
        let mesa = map.furniture.iter().find(|f| f.name == "Mesa").unwrap();
        assert_eq!(mesa.room_id, 1);
    }

    #[test]
    fn editor_painting_floor_keeps_existing_rooms_and_splits_on_walls() {
        let mut ed = EditorState::new();
        ed.load_common_board().expect("tablero común");
        ed.paint_tile_at(0, 0, Brush::Floor);
        assert_eq!(ed.tile_at(0, 0), Tile::Floor);
        let new_room = ed.room_ids[0][0];
        assert!(new_room > 0);
        assert_eq!(ed.room_ids[2][2], 1);
        assert_eq!(ed.room_ids[2][7], 9);
        assert_eq!(ed.room_ids[2][11], 3);

        // Pintar muro dentro de una sala no cambia las demás salas.
        ed.paint_tile_at(4, 3, Brush::Wall);
        assert_eq!(ed.tile_at(4, 3), Tile::Wall);
        assert_eq!(ed.room_ids[2][2], 1);
        assert_eq!(ed.room_ids[2][7], 9);

        // Sala sintética que se parte en dos con un muro: una conserva su id
        // y la otra recibe uno nuevo; la sala 9 intacta no cambia.
        let mut split = EditorState::new();
        split.width = 7;
        split.height = 5;
        split.tiles = vec![Tile::Floor; 35];
        split.room_ids = vec![vec![0; 7]; 5];
        for y in 0..5 {
            for x in 0..5 {
                split.room_ids[y][x] = 7;
            }
            split.room_ids[y][6] = 9;
        }
        for y in 0..5 {
            split.paint_tile_at(2, y, Brush::Wall);
        }
        let left = split.room_ids[0][0];
        let right = split.room_ids[0][3];
        assert_eq!(left, 7);
        assert_ne!(right, 7);
        assert!(right > 0);
        assert_eq!(split.room_ids[0][6], 9);
        // Suelo nuevo junto a una sala existente hereda su sala.
        let mut inherit = EditorState::new();
        inherit.width = 5;
        inherit.height = 5;
        inherit.tiles = vec![Tile::Wall; 25];
        inherit.room_ids = vec![vec![0; 5]; 5];
        inherit.tiles[2 * 5 + 2] = Tile::Floor;
        inherit.room_ids[2][2] = 5;
        inherit.paint_tile_at(2, 3, Brush::Floor);
        assert_eq!(inherit.room_ids[3][2], 5);
    }

    #[test]
    fn editor_paints_explicit_room_numbers_and_separates_them_with_edge_walls() {
        let mut ed = EditorState::new();
        ed.width = 8;
        ed.height = 5;
        ed.tiles = vec![Tile::Wall; 40];
        ed.room_ids = vec![vec![0u32; 8]; 5];
        ed.heroes.push(EditorHero {
            x: 1,
            y: 1,
            class: "Barbarian".to_string(),
        });
        // Sala 1 en x=1..2, pasillo 0 en x=3, sala 2 en x=4..5 (todas contiguas).
        for (id, cells) in [
            (1u32, vec![(1, 1), (2, 1), (1, 2), (2, 2)]),
            (0u32, vec![(3, 1), (3, 2)]),
            (2u32, vec![(4, 1), (5, 1), (4, 2), (5, 2)]),
        ] {
            ed.room_paint = Some(id);
            for (x, y) in cells {
                ed.paint_tile_at(x, y, Brush::Floor);
            }
        }
        assert_eq!(ed.room_id_at(1, 1), 1);
        assert_eq!(ed.room_id_at(2, 1), 1);
        assert_eq!(ed.room_id_at(3, 1), 0);
        assert_eq!(ed.room_id_at(4, 1), 2);
        let text = ed.render_map().expect("render salas explícitas");
        assert!(text.contains("#11.22##"), "{text}");
        let map = crate::map::Map::parse(&text).expect("parse salas explícitas");
        assert_eq!(map.room_id_at(1, 1), 1);
        assert_eq!(map.room_id_at(3, 1), 0);
        assert_eq!(map.room_id_at(4, 1), 2);
        // El modelo de bordes ([DOORS]) separa salas distintas con muro negro.
        assert!(map.edge_blocked(2, 1, 3, 1), "sala 1 vs pasillo");
        assert!(map.edge_blocked(3, 1, 4, 1), "pasillo vs sala 2");
        assert!(!map.edge_blocked(1, 1, 2, 1), "dentro de la misma sala");
    }

    #[test]
    fn rooms_palette_exposes_numeric_rooms_and_pasillo() {
        let entries = palette_entries(PaletteCategory::Rooms);
        assert_eq!(entries.len(), 38);
        assert_eq!(entries[0].action, PaletteAction::SplitRoom);
        assert_eq!(entries[0].label, "Dividir loseta");
        assert_eq!(entries[1].action, PaletteAction::SplitRoomCorridor);
        assert_eq!(entries[1].label, "Dividir a pasillo");
        assert_eq!(entries[2].action, PaletteAction::Room(0));
        assert_eq!(entries[3].label, "Sala 1");
        assert_eq!(entries[37].label, "Sala 35");
        let mut ed = EditorState::new();
        ed.step = EditorStep::Paint;
        apply_palette_action(&mut ed, PaletteAction::Room(7));
        assert_eq!(ed.brush, Brush::Floor);
        assert_eq!(ed.room_paint, Some(7));
        assert!(is_palette_action_active(&ed, PaletteAction::Room(7)));
        assert!(!is_palette_action_active(
            &ed,
            PaletteAction::Brush(Brush::Floor)
        ));
        apply_palette_action(&mut ed, PaletteAction::Brush(Brush::Floor));
        assert_eq!(ed.room_paint, None);
        assert!(is_palette_action_active(
            &ed,
            PaletteAction::Brush(Brush::Floor)
        ));
    }

    #[test]
    fn floor_palette_icon_is_the_yellow_square_and_categories_have_custom_icons() {
        assert_eq!(Brush::Floor.icon(), "images/Tiles/floor_yellow.png");
        assert_eq!(
            PaletteCategory::Terrain.icon(),
            Some("images/Editor/pal_terreno.png")
        );
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(Brush::Floor.icon());
        assert!(path.is_file(), "falta {}", path.display());
        for category in all_categories() {
            let p = category.icon().expect("icono de categoría");
            assert!(
                Path::new(env!("CARGO_MANIFEST_DIR")).join(p).is_file(),
                "falta {p} para {category:?}"
            );
        }
        for (i, opt) in ENTRY_OPTIONS.iter().enumerate() {
            assert!(
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join(opt.icon)
                    .is_file(),
                "falta icono de menú {i}: {}",
                opt.icon
            );
        }
    }

    #[test]
    fn wall_and_blocked_use_distinct_correct_icons() {
        use crate::gfx::assets::{TileIcon, tile_icon};
        assert_eq!(Brush::Blocked.icon(), tile_icon(TileIcon::Blocked));
        assert_eq!(
            Brush::Blocked.icon(),
            "images/Items/SingleBlockedSquare.png"
        );
        assert_ne!(Brush::Wall.icon(), Brush::Blocked.icon());
        assert_eq!(Brush::Wall.icon(), "images/Items/wall_gray.png");
        for brush in [Brush::Wall, Brush::Blocked] {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(brush.icon());
            assert!(
                path.exists(),
                "falta icono de {}: {}",
                brush.label(),
                path.display()
            );
        }
    }

    #[test]
    fn monster_palette_covers_all_races_with_valid_stats_and_no_aliases() {
        use crate::entity::enemy::{is_known_race, normalize_race, stats_for};
        assert!(
            !MONSTER_RACES
                .iter()
                .any(|(label, _)| label.eq_ignore_ascii_case("Guerrero del Caos")),
            "Guerrero del Caos es alias de Guerrero del Terror"
        );
        let mut seen_races = HashSet::new();
        let mut seen_labels = HashSet::new();
        for (label, race) in MONSTER_RACES {
            assert!(
                seen_labels.insert(normalize_label(label)),
                "etiqueta duplicada {label}"
            );
            let key = normalize_race(race);
            assert!(
                seen_races.insert(key.clone()),
                "raza duplicada {race} ({key})"
            );
            assert!(
                is_known_race(race),
                "raza desconocida para el motor: {race}"
            );
            assert_ne!(stats_for(race).name, "Monstruo", "sin perfil para {race}");
            let image = monster_palette_image(race).expect("icono de monstruo");
            assert!(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join(image)
                    .exists(),
                "no existe {image} para {label}"
            );
        }
        // Enemigos inventados o que no son monstruos genéricos no deben
        // ofrecerse en la paleta. Los cuatro monstruos de Delthrak sí existen
        // en el libreto oficial (`docs/fuentes/nuevos-heroes-delthrak.md`).
        for forbidden in ["Ghoul Carroñero", "Núcleo de Cristal (monstruo)"] {
            assert!(
                !MONSTER_RACES
                    .iter()
                    .any(|(label, _)| label.eq_ignore_ascii_case(forbidden)),
                "{forbidden} no debe estar en la paleta de monstruos"
            );
        }
        for real in [
            "Centinela de Piedra",
            "Gólem Corazón de Forja",
            "Momia Arcana",
            "Guardián del Estanque",
        ] {
            assert!(
                MONSTER_RACES.iter().any(|(label, _)| *label == real),
                "falta el monstruo oficial de Delthrak {real}"
            );
        }
        // Cobertura de los enemigos que aparecen en los mapas (razas genéricas).
        let maps_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("maps");
        let mut files = Vec::new();
        collect_txt_files(&maps_dir, &mut files);
        let mut missing = HashSet::new();
        for file in files {
            let text = std::fs::read_to_string(&file).expect("leer mapa");
            for raw in text.lines() {
                let line = raw.trim();
                if line.starts_with('#') {
                    continue;
                }
                let mut races = Vec::new();
                if let Some(rest) = line.strip_prefix("Enemy,") {
                    let parts: Vec<&str> = rest.split(',').map(str::trim).collect();
                    if let Some(race) = parts.get(3) {
                        races.push(*race);
                    }
                } else if let Some(rest) = line.strip_prefix("Wandering,") {
                    races.extend(rest.split(',').map(str::trim).filter(|r| !r.is_empty()));
                }
                for raw in races {
                    // Criaturas únicas con nombre propio de misión no son
                    // piezas genéricas de la paleta.
                    let key = normalize_race(raw);
                    if key == "sirragnar" || key.starts_with("ladr") {
                        continue;
                    }
                    // El Núcleo de cristal de Delthrak es un objeto destructible
                    // que se modela como entidad para poder atacarlo (6 PC),
                    // no un monstruo genérico; en el editor está en Muebles.
                    if key == "crystalcore" {
                        continue;
                    }
                    // `ChaosWarrior` es el alias histórico de la misma loseta
                    // que la paleta ofrece como Guerrero del Terror.
                    let key = if key == "chaoswarrior" {
                        "terrorwarrior".to_string()
                    } else {
                        key
                    };
                    if !seen_races.contains(&key) {
                        missing.insert(format!("{raw} ({key})"));
                    }
                }
            }
        }
        assert!(missing.is_empty(), "faltan razas en la paleta: {missing:?}");
    }

    #[test]
    fn r_rotates_door_before_room_tile_and_active_orientation() {
        let mut ed = floor_editor(10, 10, 1);
        let idx = crate::map::room_tile::ROOM_TILE_IMAGES
            .iter()
            .position(|(n, _)| *n == "Throne_room")
            .expect("Throne_room");
        ed.room_tile_choice = Some(idx);
        ed.place_room_tile_at(1, 1).expect("colocar loseta");
        let tile_before = ed.room_tiles[0].clone();
        ed.doors.push(crate::map::map::DoorEdge {
            x: 2,
            y: 2,
            dir: 0,
            open: false,
            secret: false,
            was_secret: false,
            double: false,
            kind: Default::default(),
        });
        // Con una loseta de habitación bajo el cursor, R debe girar la puerta
        // incidente antes que la loseta.
        assert!(ed.rotate_at_or_active(Some((2, 2))));
        assert_eq!((ed.doors[0].x, ed.doors[0].y, ed.doors[0].dir), (2, 2, 1));
        assert_eq!(
            (
                ed.room_tiles[0].x,
                ed.room_tiles[0].y,
                ed.room_tiles[0].w,
                ed.room_tiles[0].h,
                ed.room_tiles[0].rotation
            ),
            (
                tile_before.x,
                tile_before.y,
                tile_before.w,
                tile_before.h,
                tile_before.rotation
            )
        );
        // Sin puerta incidente, gira la loseta de habitación.
        ed.doors.clear();
        assert!(ed.rotate_at_or_active(Some((2, 2))));
        assert_eq!(ed.room_tiles[0].rotation, 90);
        // Sin loseta ni puerta, gira la orientación activa.
        ed.room_tiles.clear();
        ed.rotation = 0;
        assert!(!ed.rotate_at_or_active(Some((9, 9))));
        assert_eq!(ed.rotation, 90);
    }

    #[test]
    fn furniture_sizes_come_from_png_dimensions_floor() {
        use crate::gfx::assets::{furniture_icon, furniture_png_footprint};
        // Ejemplo pedido: Anvil 142x70 → 142/70=2.02 → 2, 70/70=1.
        assert_eq!(editor_furniture_base_size("Yunque"), (2, 1));
        assert_eq!(editor_furniture_base_size("Hoguera"), (2, 2));
        assert_eq!(editor_furniture_base_size("Pico"), (2, 1));
        assert_eq!(editor_furniture_base_size("Portal"), (1, 1));
        assert_eq!(editor_furniture_base_size("Espejo arquera"), (1, 1));
        assert_eq!(editor_furniture_base_size("Cama"), (1, 2));
        assert_eq!(editor_furniture_base_size("Estanque sagrado"), (2, 2));
        assert_eq!(editor_furniture_base_size("Puente de cuerda"), (4, 1));
        assert_eq!(editor_furniture_base_size("Tumba"), (3, 2));
        assert_eq!(editor_furniture_base_size("Pino"), (1, 1));
        assert_eq!(editor_furniture_base_size("Pino grande"), (2, 2));
        assert_eq!(editor_furniture_base_size("Pino nórdico"), (1, 1));
        assert_eq!(editor_furniture_base_size("Pino nórdico grande"), (2, 2));
        for (name, _) in FURNITURE_KINDS {
            let path = furniture_icon(name).expect("icono de mueble");
            let (pw, ph) = png_size(&Path::new(env!("CARGO_MANIFEST_DIR")).join(path));
            let expected = ((pw / 70).max(1), (ph / 70).max(1));
            assert_eq!(furniture_png_footprint(name), Some(expected), "{name}");
            assert_eq!(editor_furniture_base_size(name), expected, "{name}");
        }
        for (name, _, _) in OVERLAY_KINDS {
            let path = furniture_icon(name).expect("icono de capa");
            let (pw, ph) = png_size(&Path::new(env!("CARGO_MANIFEST_DIR")).join(path));
            let expected = ((pw / 70).max(1), (ph / 70).max(1));
            assert_eq!(editor_furniture_base_size(name), expected, "{name}");
        }
    }

    #[test]
    fn furniture_rotation_swaps_png_footprint_and_roundtrips() {
        let mut ed = floor_editor(10, 10, 1);
        let yunque = FURNITURE_KINDS
            .iter()
            .position(|(n, _)| *n == "Yunque")
            .expect("Yunque");
        ed.tool = EntTool::Furniture(yunque);
        ed.rotation = 90;
        place_at(&mut ed, 2, 2);
        assert_eq!(ed.furniture.len(), 1);
        assert_eq!(ed.furniture_rotation_at(2, 2), 90);
        // La huella girada de 2x1 pasa a 1x2.
        assert!(ed.furniture_index_at(2, 2).is_some());
        assert!(ed.furniture_index_at(2, 3).is_some());
        assert!(ed.furniture_index_at(3, 2).is_none());
        let text = ed.render_map().expect("render yunque");
        assert!(
            text.contains("Furniture, 2, 2, 1, Yunque, 1, 2, giro=90"),
            "{text}"
        );
        let map = crate::map::Map::parse(&text).expect("parse yunque");
        let placed = map.furniture.iter().find(|f| f.name == "Yunque").unwrap();
        assert_eq!(
            (placed.width, placed.height, placed.rotation),
            (1, 2, Some(1))
        );

        // La hoguera (antiguo Brasero) ocupa 2x2 según Bonfire.png y
        // sobrevive al roundtrip del mapa.
        let mut tr = floor_editor(10, 10, 1);
        let hoguera = FURNITURE_KINDS
            .iter()
            .position(|(n, _)| *n == "Hoguera")
            .expect("Hoguera");
        tr.tool = EntTool::Furniture(hoguera);
        place_at(&mut tr, 2, 2);
        assert_eq!(tr.furniture.len(), 1);
        let text = tr.render_map().expect("render hoguera");
        let map = crate::map::Map::parse(&text).expect("parse hoguera");
        let placed = map.furniture.iter().find(|f| f.name == "Hoguera").unwrap();
        assert_eq!((placed.width, placed.height), (2, 2));
    }

    #[test]
    fn trees_statues_and_columns_are_blocking_furniture() {
        let cases = [
            ("Pino", (1, 1)),
            ("Pino grande", (2, 2)),
            ("Pino nórdico", (1, 1)),
            ("Pino nórdico grande", (2, 2)),
            ("Estatua", (1, 1)),
            ("Estatua ofrenda", (1, 1)),
            ("Estatua maldita (peligro)", (1, 1)),
            ("Columna", (1, 1)),
        ];
        for (name, expected_size) in cases {
            let idx = FURNITURE_KINDS
                .iter()
                .position(|(n, _)| *n == name)
                .unwrap_or_else(|| panic!("{name} debe estar en la paleta de muebles"));
            let mut ed = floor_editor(10, 10, 1);
            ed.tool = EntTool::Furniture(idx);
            ed.rotation = 0;
            place_at(&mut ed, 2, 2);
            assert_eq!(ed.furniture.len(), 1, "{name}");
            assert!(ed.furniture[0].blocks_movement, "{name}");
            assert_eq!(editor_furniture_base_size(name), expected_size, "{name}");
            let text = ed.render_map().expect("render");
            let map = crate::map::Map::parse(&text).expect("parse");
            let placed = map.furniture.iter().find(|f| f.name == name).expect(name);
            assert!(placed.blocks_movement, "{name} debe bloquear el paso");
            assert!(placed.blocks_vision, "{name} debe bloquear la visión");
            assert_eq!(
                (placed.width, placed.height),
                expected_size,
                "tamaño de {name}"
            );
        }
    }

    #[test]
    fn doors_palette_includes_double_ice_tunnel_and_trapdoor() {
        let entries = palette_entries(PaletteCategory::Doors);
        assert_eq!(
            entries.len(),
            10,
            "Puerta, secreta, doble, entrada, salida, piedra, grande, enrejada, túnel y trampilla"
        );
        let labels: Vec<&str> = entries.iter().map(|e| e.label).collect();
        for expected in [
            "Puerta",
            "P. secreta",
            "Puerta doble",
            "Puerta de entrada",
            "Puerta de salida",
            "Puerta de piedra",
            "Puerta grande",
            "Puerta enrejada",
            "Túnel de hielo",
            "Trampilla",
        ] {
            assert!(labels.contains(&expected), "falta {expected}: {labels:?}");
        }
        for (brush, image) in [
            (Brush::DoorEntrance, "images/Doors/Door_in.png"),
            (Brush::DoorExit, "images/Doors/Door_out.png"),
            (Brush::DoorStone, "images/Doors/Door_Stone.png"),
            (Brush::DoorLarge, "images/Doors/Door_large.png"),
            (Brush::DoorGrilled, "images/Doors/Grilled_door.png"),
        ] {
            assert_eq!(brush.icon(), image);
            assert!(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join(image)
                    .is_file(),
                "falta {image}"
            );
            assert_eq!(PaletteCategory::for_brush(brush), PaletteCategory::Doors);
            assert_eq!(brush.edge_dir(), Some(0));
        }
        assert_eq!(
            Brush::DoorEntrance.edge_kind(),
            crate::map::DoorKind::Entrance
        );
        assert_eq!(Brush::DoorExit.edge_kind(), crate::map::DoorKind::Exit);
        assert_eq!(Brush::DoorStone.edge_kind(), crate::map::DoorKind::Stone);
        assert_eq!(Brush::DoorLarge.edge_kind(), crate::map::DoorKind::Large);
        assert_eq!(
            Brush::DoorGrilled.edge_kind(),
            crate::map::DoorKind::Grilled
        );
        assert_eq!(Brush::DoubleDoor.edge_dir(), Some(0));
        assert!(Brush::DoubleDoor.edge_double());
        assert!(!Brush::DoubleDoor.edge_secret());
        assert!(
            !labels.iter().any(|l| l.ends_with(" E")
                || l.ends_with(" S")
                || l.contains('[')
                || l.contains(']')),
            "no debe haber variantes E/S: {labels:?}"
        );
        assert_eq!(Brush::Door.edge_dir(), Some(0));
        assert!(!Brush::Door.edge_secret());
        assert_eq!(Brush::SecretDoor.edge_dir(), Some(0));
        assert!(Brush::SecretDoor.edge_secret());

        // Una única brocha de puerta rota con R y coloca en las cuatro
        // orientaciones (normalizando Oeste/Norte a la casilla vecina).
        let mut ed = floor_editor(10, 10, 1);
        ed.brush = Brush::Door;
        for (turns, expected) in [
            (0, (2, 2, 0)),
            (90, (2, 2, 1)),
            (180, (1, 2, 0)),
            (270, (2, 1, 1)),
        ] {
            ed.rotation = turns;
            ed.doors.clear();
            let side =
                ((Brush::Door.edge_dir().unwrap() + (ed.rotation / 90) as u8) % 4) as u16 * 90;
            ed.toggle_door_edge_at(2, 2, Brush::Door.edge_secret(), side)
                .unwrap();
            let d = &ed.doors[0];
            assert_eq!((d.x, d.y, d.dir), expected, "giro {turns}");
            assert!(!d.secret);
        }
        // La secreta usa la misma rotación pero guarda `secreta`.
        ed.doors.clear();
        ed.rotation = 90;
        let side =
            ((Brush::SecretDoor.edge_dir().unwrap() + (ed.rotation / 90) as u8) % 4) as u16 * 90;
        ed.toggle_door_edge_at(2, 2, Brush::SecretDoor.edge_secret(), side)
            .unwrap();
        assert!(ed.doors[0].secret);
        assert_eq!((ed.doors[0].x, ed.doors[0].y, ed.doors[0].dir), (2, 2, 1));
    }

    #[test]
    fn styled_doors_roundtrip_in_map_and_keep_kind_in_editor() {
        let mut ed = floor_editor(12, 10, 1);
        for (i, (brush, kind)) in [
            (Brush::DoorEntrance, crate::map::DoorKind::Entrance),
            (Brush::DoorExit, crate::map::DoorKind::Exit),
            (Brush::DoorStone, crate::map::DoorKind::Stone),
            (Brush::DoorLarge, crate::map::DoorKind::Large),
            (Brush::DoorGrilled, crate::map::DoorKind::Grilled),
        ]
        .into_iter()
        .enumerate()
        {
            ed.rotation = 0;
            ed.brush = brush;
            let side = ((brush.edge_dir().unwrap() + (ed.rotation / 90) as u8) % 4) as u16 * 90;
            ed.toggle_door_edge_styled_at(
                2 + i as i32,
                2,
                brush.edge_secret(),
                brush.edge_double(),
                brush.edge_kind(),
                side,
            )
            .unwrap();
            let placed = ed
                .doors
                .iter()
                .find(|d| d.x == 2 + i as i32 && d.y == 2 && d.dir == 0)
                .expect("puerta colocada");
            assert_eq!(placed.kind, kind);
        }
        let text = ed.render_map().expect("render");
        for token in ["entrada", "salida", "piedra", "grande", "enrejada"] {
            assert!(text.contains(token), "falta {token} en {text}");
        }
        let map = crate::map::Map::parse(&text).expect("parse");
        assert_eq!(map.doors.len(), 5);
        assert_eq!(
            map.doors.iter().map(|d| d.kind).collect::<Vec<_>>(),
            vec![
                crate::map::DoorKind::Entrance,
                crate::map::DoorKind::Exit,
                crate::map::DoorKind::Stone,
                crate::map::DoorKind::Large,
                crate::map::DoorKind::Grilled,
            ]
        );

        // Repetir la misma brocha sobre una puerta de otro estilo la convierte,
        // y repetir la del mismo estilo la quita.
        let mut ed2 = floor_editor(8, 8, 1);
        ed2.rotation = 0;
        ed2.toggle_door_edge_styled_at(2, 2, false, false, crate::map::DoorKind::Stone, 0)
            .unwrap();
        ed2.toggle_door_edge_styled_at(2, 2, false, false, crate::map::DoorKind::Grilled, 0)
            .unwrap();
        assert_eq!(ed2.doors.len(), 1);
        assert_eq!(ed2.doors[0].kind, crate::map::DoorKind::Grilled);
        ed2.toggle_door_edge_styled_at(2, 2, false, false, crate::map::DoorKind::Grilled, 0)
            .unwrap();
        assert!(ed2.doors.is_empty());
    }

    #[test]
    fn portals_ab_are_one_way_and_roundtrip() {
        let mut ed = floor_editor(8, 8, 1);
        ed.place_portal_at(2, 2, false);
        assert_eq!(ed.portal_start, Some((2, 2)));
        assert!(ed.portals.is_empty());
        ed.place_portal_at(5, 2, true);
        assert_eq!(ed.portal_start, None);
        assert_eq!(
            ed.portals,
            vec![crate::map::PortalLink {
                ax: 2,
                ay: 2,
                bx: 5,
                by: 2
            }]
        );
        let text = ed.render_map().expect("render portales");
        assert!(text.contains("\n[PORTAL]\n2, 2, 5, 2\n"), "{text}");
        let map = crate::map::Map::parse(&text).expect("parse portales");
        assert_eq!(map.portal_destination(2, 2), Some((5, 2)));
        assert_eq!(
            map.portal_destination(5, 2),
            None,
            "el portal va solo de A a B"
        );
        assert_eq!(map.portal_side_at(2, 2), Some(crate::map::PortalSide::A));
        assert_eq!(map.portal_side_at(5, 2), Some(crate::map::PortalSide::B));

        // Volver a pulsar un extremo quita el enlace y se puede deshacer.
        ed.place_portal_at(5, 2, true);
        assert!(ed.portals.is_empty());
        ed.undo();
        assert_eq!(ed.portals.len(), 1);

        let entries = palette_entries(PaletteCategory::Overlays);
        for (label, image) in [
            ("Teletransp. A", "images/Traps/Teletransporte_A.png"),
            ("Teletransp. B", "images/Traps/Teletransporte_B.png"),
        ] {
            let entry = entries
                .iter()
                .find(|e| e.label == label)
                .unwrap_or_else(|| panic!("falta {label}"));
            assert_eq!(entry.image, Some(image));
            assert!(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join(image)
                    .is_file(),
                "falta {image}"
            );
        }
    }

    #[test]
    fn treasure_detail_shows_type_field() {
        let tr = SpecialTreasure {
            room: 5,
            label: "B".to_string(),
            gold: 0,
            scroll: None,
            potion: None,
            weapon: Some("Filo del Espíritu".to_string()),
            armor: None,
            artifact: None,
            equipment: None,
            equipment_count: 0,
            random_potion: false,
            reagent: None,
        };
        let (label, value) = treasure_field_display(&tr, 3);
        assert_eq!(label, "Tipo");
        assert_eq!(value, "Arma");
        assert_eq!(
            treasure_field_display(
                &SpecialTreasure {
                    weapon: None,
                    gold: 125,
                    ..tr
                },
                3
            ),
            ("Tipo".to_string(), "Oro / Poción".to_string())
        );
    }

    #[test]
    fn exit_marker_and_content_kind_paths_roundtrip() {
        let mut ed = floor_editor(10, 10, 1);
        ed.toggle_exit_at(3, 3);
        assert_eq!(ed.exit, Some((3, 3)));
        let text = ed.render_map().expect("render salida");
        assert!(text.contains("\n[EXIT]\n3, 3\n"), "{text}");
        let map = crate::map::Map::parse(&text).expect("parse salida");
        assert_eq!(map.exit, Some((3, 3)));
        ed.undo();
        assert_eq!(ed.exit, None, "deshacer quita la salida");
        // La brocha Salida existe en la paleta especial.
        assert_eq!(Brush::Exit.shortcut(), "S");
        assert!(
            palette_entries(PaletteCategory::Overlays)
                .iter()
                .any(|e| e.action == PaletteAction::Brush(Brush::Exit))
        );

        ed.name = "Mi Aventura".to_string();
        ed.kind = EditorKind::Mission;
        assert_eq!(ed.target_path().unwrap(), "maps/mi_aventura.txt");
        ed.kind = EditorKind::Campaign;
        ed.mission_slot = 3;
        let campaign_path = ed.target_path().unwrap();
        assert_eq!(campaign_path, "maps/mi_aventura/mision03.txt");
        let content = ed.render_map().expect("render campaña");
        assert!(
            crate::map::Map::parse_with_base(&content, &campaign_path).is_ok(),
            "la misión de campaña debe ser válida"
        );
    }

    #[test]
    fn playtest_writes_a_loadable_temporary_mission() {
        let mut ed = floor_editor(10, 10, 1);
        ed.toggle_exit_at(4, 4);
        let path = ed.playtest().expect("playtest");
        assert!(
            path.ends_with("rolegame_editor_playtest.txt"),
            "ruta temporal: {path}"
        );
        let map = crate::map::Map::load(&path).expect("cargar playtest");
        assert_eq!(map.exit, Some((4, 4)));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn saved_map_without_doors_keeps_room_edge_walls() {
        let mut ed = floor_editor(8, 8, 1);
        for row in ed.room_ids.iter_mut() {
            for (x, room) in row.iter_mut().enumerate() {
                if x >= 4 {
                    *room = 2;
                }
            }
        }
        ed.exit = Some((2, 2));
        let text = ed.render_map().expect("render dos salas");
        assert!(text.contains("\n[DOORS]\n"), "{text}");
        let map = crate::map::Map::parse(&text).expect("parse dos salas");
        assert!(map.edge_walls, "debe usar muros de borde entre salas");
        assert!(
            map.edge_blocked(3, 1, 4, 1),
            "las salas contiguas distintas deben estar separadas por muro"
        );
        assert!(map.doors.is_empty());
    }

    #[test]
    fn stairs_rotation_and_tile_rotation_roundtrip() {
        let mut ed = floor_editor(8, 8, 1);
        ed.rotation = 90;
        assert!(ed.place_stairs_block_at(2, 2));
        for (x, y) in [(2, 2), (3, 2), (2, 3), (3, 3)] {
            assert_eq!(ed.tile_rotation_at(x, y), 90, "giro en ({x},{y})");
        }
        let text = ed.render_map().expect("render giro");
        assert!(
            text.contains("[TILE_ROT]\n2, 2, 90\n3, 2, 90\n2, 3, 90\n3, 3, 90\n"),
            "{text}"
        );
        let map = crate::map::Map::parse(&text).expect("parse giro");
        assert_eq!(map.tile_rotation_at(2, 2), 90);
        assert_eq!(map.tile_rotation_at(3, 3), 90);

        // Girar la escalera seleccionada actualiza las 4 casillas.
        let idx = ed.idx(2, 2).unwrap();
        assert!(ed.select_placed(SelectionKind::Tile, idx, 2, 2));
        assert!(ed.rotate_selected());
        for (x, y) in [(2, 2), (3, 2), (2, 3), (3, 3)] {
            assert_eq!(ed.tile_rotation_at(x, y), 180);
        }

        // Una trampa también conserva su giro.
        ed.rotation = 270;
        ed.paint_tile_at(5, 5, Brush::Spear);
        assert_eq!(ed.tile_rotation_at(5, 5), 270);
        let text = ed.render_map().expect("render giro trampa");
        assert!(text.contains("5, 5, 270"), "{text}");
        let map = crate::map::Map::parse(&text).expect("parse giro trampa");
        assert_eq!(map.tile_rotation_at(5, 5), 270);
    }

    #[test]
    fn abrojos_and_rotating_blades_are_listed_under_traps() {
        let traps = palette_entries(PaletteCategory::Traps);
        let overlays = palette_entries(PaletteCategory::Overlays);
        for name in ["Abrojos", "Cuchillas giratorias"] {
            let idx = OVERLAY_KINDS
                .iter()
                .position(|(n, _, _)| *n == name)
                .unwrap_or_else(|| panic!("falta {name} en OVERLAY_KINDS"));
            assert!(
                traps
                    .iter()
                    .any(|e| e.action == PaletteAction::Overlay(idx) && e.label == name),
                "{name} debe estar en Trampas"
            );
            assert!(
                !overlays
                    .iter()
                    .any(|e| e.action == PaletteAction::Overlay(idx)),
                "{name} no debe estar en Items"
            );
            assert!(overlay_is_trap(name));
        }
        let mut ed = EditorState::new();
        ed.step = EditorStep::Paint;
        let blades = OVERLAY_KINDS
            .iter()
            .position(|(n, _, _)| *n == "Cuchillas giratorias")
            .unwrap();
        apply_palette_action(&mut ed, PaletteAction::Overlay(blades));
        assert_eq!(ed.palette_category, PaletteCategory::Traps);
        assert_eq!(
            PaletteCategory::for_tool(EntTool::Overlay(blades)),
            PaletteCategory::Traps
        );
        let lava = OVERLAY_KINDS
            .iter()
            .position(|(n, _, _)| *n == "Lava")
            .unwrap();
        apply_palette_action(&mut ed, PaletteAction::Overlay(lava));
        assert_eq!(ed.palette_category, PaletteCategory::Overlays);
    }

    #[test]
    fn multicell_block_and_pits_palette_place_rotate_and_roundtrip() {
        use crate::gfx::assets::{TileIcon, tile_icon};
        // Las nuevas piezas están en la paleta con sus iconos reales.
        let terrain = palette_entries(PaletteCategory::Terrain);
        assert!(
            terrain
                .iter()
                .any(|e| e.action == PaletteAction::Brush(Brush::DoubleBlock)
                    && e.label == "Bloqueo doble"
                    && e.image == Some(tile_icon(TileIcon::BlockedDouble)))
        );
        let traps = palette_entries(PaletteCategory::Traps);
        assert!(
            traps
                .iter()
                .any(|e| e.action == PaletteAction::Brush(Brush::Pit2x1)
                    && e.label == "Foso 2x1"
                    && e.image == Some(tile_icon(TileIcon::PitDouble)))
        );
        assert!(
            traps
                .iter()
                .any(|e| e.action == PaletteAction::Brush(Brush::Pit2x2)
                    && e.label == "Foso 2x2"
                    && e.image == Some(tile_icon(TileIcon::PitSquare)))
        );
        assert_eq!(PaletteCategory::RoomTiles.label(), "Losetas");
        for path in [
            tile_icon(TileIcon::BlockedDouble),
            tile_icon(TileIcon::PitDouble),
            tile_icon(TileIcon::PitSquare),
        ] {
            assert!(Path::new(env!("CARGO_MANIFEST_DIR")).join(path).exists());
        }

        // Bloqueo doble 2x1: ocupa dos casillas y se puede girar a 1x2.
        let mut ed = floor_editor(10, 10, 1);
        ed.rotation = 0;
        ed.paint_tile_at(2, 2, Brush::DoubleBlock);
        assert_eq!(ed.tile_at(2, 2), Tile::Blocked);
        assert_eq!(ed.tile_at(3, 2), Tile::Blocked);
        assert_eq!(ed.room_id_at(2, 2), 0, "el bloqueo sale de la sala");
        assert_eq!(ed.room_id_at(3, 2), 0);
        assert_eq!(
            crate::gfx::map::blocked_blocks_for_tiles(&ed.tiles, ed.width, ed.height),
            vec![(2, 2, 2, 1)]
        );
        let idx = ed.idx(2, 2).unwrap();
        assert!(ed.select_placed(SelectionKind::Tile, idx, 2, 2));
        assert_eq!(ed.selected_rect(), Some((2, 2, 2, 1)));
        assert!(ed.rotate_selected());
        assert_eq!(ed.tile_at(2, 2), Tile::Blocked);
        assert_eq!(ed.tile_at(2, 3), Tile::Blocked);
        assert_eq!(ed.tile_at(3, 2), Tile::Floor);
        assert_eq!(
            crate::gfx::map::blocked_blocks_for_tiles(&ed.tiles, ed.width, ed.height),
            vec![(2, 2, 1, 2)]
        );
        let text = ed.render_map().expect("render bloqueo doble");
        let map = crate::map::Map::parse(&text).expect("parse bloqueo doble");
        assert_eq!(map.tile_at(2, 2), Some(&Tile::Blocked));
        assert_eq!(map.tile_at(2, 3), Some(&Tile::Blocked));
        assert!(ed.delete_selected());
        assert_eq!(ed.tile_at(2, 2), Tile::Floor);
        assert_eq!(ed.tile_at(2, 3), Tile::Floor);

        // Foso 2x1 vertical y giro a horizontal conservando la sala.
        let mut ed = floor_editor(10, 10, 3);
        ed.rotation = 90;
        ed.paint_tile_at(5, 4, Brush::Pit2x1);
        assert!(matches!(ed.tile_at(5, 4), Tile::Pit { .. }));
        assert!(matches!(ed.tile_at(5, 5), Tile::Pit { .. }));
        assert_eq!(ed.tile_at(6, 4), Tile::Floor);
        assert_eq!(ed.room_id_at(5, 4), 3);
        assert_eq!(ed.room_id_at(5, 5), 3);
        assert_eq!(
            crate::gfx::map::pit_blocks_for_tiles(&ed.tiles, ed.width, ed.height),
            vec![(5, 4, 1, 2)]
        );
        let idx = ed.idx(5, 4).unwrap();
        assert!(ed.select_placed(SelectionKind::Tile, idx, 5, 4));
        assert_eq!(ed.selected_rect(), Some((5, 4, 1, 2)));
        assert!(ed.rotate_selected());
        assert!(matches!(ed.tile_at(5, 4), Tile::Pit { .. }));
        assert!(matches!(ed.tile_at(6, 4), Tile::Pit { .. }));
        assert_eq!(ed.tile_at(5, 5), Tile::Floor);
        assert_eq!(
            crate::gfx::map::pit_blocks_for_tiles(&ed.tiles, ed.width, ed.height),
            vec![(5, 4, 2, 1)]
        );
        let text = ed.render_map().expect("render foso 2x1");
        assert!(
            text.contains("5, 4, foso") && text.contains("6, 4, foso"),
            "{text}"
        );
        let map = crate::map::Map::parse(&text).expect("parse foso 2x1");
        assert!(matches!(map.tile_at(5, 4), Some(Tile::Pit { .. })));
        assert!(matches!(map.tile_at(6, 4), Some(Tile::Pit { .. })));
        assert!(ed.delete_selected());
        assert_eq!(ed.tile_at(5, 4), Tile::Floor);
        assert_eq!(ed.tile_at(6, 4), Tile::Floor);

        // Foso 2x2: cuatro casillas en un solo clic.
        let mut ed = floor_editor(10, 10, 2);
        ed.rotation = 0;
        ed.paint_tile_at(7, 7, Brush::Pit2x2);
        for (x, y) in [(7, 7), (8, 7), (7, 8), (8, 8)] {
            assert!(matches!(ed.tile_at(x, y), Tile::Pit { .. }), "({x},{y})");
            assert_eq!(ed.room_id_at(x, y), 2);
        }
        assert_eq!(
            crate::gfx::map::pit_blocks_for_tiles(&ed.tiles, ed.width, ed.height),
            vec![(7, 7, 2, 2)]
        );
        let idx = ed.idx(8, 8).unwrap();
        assert!(ed.select_placed(SelectionKind::Tile, idx, 8, 8));
        assert_eq!(ed.selected_rect(), Some((7, 7, 2, 2)));
        let text = ed.render_map().expect("render foso 2x2");
        let map = crate::map::Map::parse(&text).expect("parse foso 2x2");
        for (x, y) in [(7, 7), (8, 7), (7, 8), (8, 8)] {
            assert!(matches!(map.tile_at(x, y), Some(Tile::Pit { .. })));
        }
        assert!(ed.delete_selected());
        for (x, y) in [(7, 7), (8, 7), (7, 8), (8, 8)] {
            assert_eq!(ed.tile_at(x, y), Tile::Floor);
        }
    }

    #[test]
    fn room_swatches_give_each_room_a_distinct_color() {
        assert_eq!(room_swatch_color(0), Color::new(0.42, 0.42, 0.48, 1.0));
        let mut seen = HashSet::new();
        for room in 1..=35 {
            let c = room_swatch_color(room);
            assert!(
                seen.insert((c.r.to_bits(), c.g.to_bits(), c.b.to_bits())),
                "color repetido en sala {room}"
            );
            assert!(
                room_tint_color(room).a < 1.0 && room_tint_color(room).a > 0.1,
                "tinte visible en sala {room}"
            );
        }
        assert_ne!(room_swatch_color(1), room_swatch_color(2));
    }

    #[test]
    fn editor_selects_and_deletes_legacy_single_stairs_tile() {
        let mut ed = floor_editor(8, 8, 3);
        let idx = ed.idx(2, 2).unwrap();
        ed.tiles[idx] = Tile::Stairs;
        assert!(ed.select_placed(SelectionKind::Tile, idx, 2, 2));
        assert_eq!(ed.selected_rect(), Some((2, 2, 1, 1)));
        assert!(ed.selected().is_some());
        assert!(ed.delete_selected());
        assert_eq!(ed.tile_at(2, 2), Tile::Floor);
        assert_eq!(ed.room_id_at(2, 2), 3, "la sala se conserva al borrar");
        assert!(ed.selected().is_none());
        let text = ed.render_map().unwrap();
        assert!(!text.contains("[STAIRS]"), "{text}");
    }

    #[test]
    fn editor_selects_and_deletes_whole_2x2_stairs_block() {
        let mut ed = floor_editor(8, 8, 1);
        assert!(ed.place_stairs_block_at(2, 2));
        let idx = ed.idx(3, 3).unwrap();
        assert!(ed.select_placed(SelectionKind::Tile, idx, 3, 3));
        assert_eq!(ed.selected_rect(), Some((2, 2, 2, 2)));
        assert!(ed.delete_selected());
        for (x, y) in [(2, 2), (3, 2), (2, 3), (3, 3)] {
            assert_eq!(ed.tile_at(x, y), Tile::Floor, "casilla ({x},{y})");
            assert_eq!(ed.room_id_at(x, y), 1);
        }
    }

    #[test]
    fn selection_hits_include_tile_under_hero_for_right_click_cycling() {
        let mut ed = floor_editor(8, 8, 2);
        let idx = ed.idx(2, 2).unwrap();
        ed.tiles[idx] = Tile::Stairs;
        ed.heroes.push(EditorHero {
            x: 2,
            y: 2,
            class: "Barbarian".to_string(),
        });
        let hits = selection_hits_in_cell(&ed, 2, 2);
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].kind, SelectionKind::Hero);
        assert_eq!(hits[1].kind, SelectionKind::Tile);
        assert!(ed.select_placed(hits[1].kind, hits[1].index, 2, 2));
        assert!(ed.delete_selected());
        assert_eq!(ed.tile_at(2, 2), Tile::Floor);
    }

    #[test]
    fn stairs_in_room_keep_room_and_reveal_room_in_game() {
        let mut ed = EditorState::new();
        ed.load_common_board().expect("tablero común");
        // (4,2) es la esquina superior izquierda interior de la sala 1;
        // la loseta de escalera inicial ocupa 2x2 casillas.
        ed.paint_tile_at(4, 2, Brush::Stairs);
        for (x, y) in [(4, 2), (5, 2), (4, 3), (5, 3)] {
            assert_eq!(ed.tile_at(x, y), Tile::Stairs, "escalera en ({x},{y})");
            assert_eq!(ed.room_id_at(x, y), 1, "la escalera conserva la sala 1");
        }
        ed.heroes.push(EditorHero {
            x: 4,
            y: 2,
            class: "Barbarian".to_string(),
        });
        let text = ed.render_map().expect("render");
        assert!(
            text.contains("\n[STAIRS]\n4, 2, 1\n5, 2, 1\n4, 3, 1\n5, 3, 1\n"),
            "{text}"
        );
        let map = crate::map::Map::parse_with_base(&text, "maps/test_stairs.txt").expect("parse");
        assert_eq!(map.room_id_at(4, 2), 1);
        assert_eq!(map.room_id_at(5, 3), 1);
        assert_eq!(
            map.entity_placements
                .iter()
                .find(|p| p.entity.is_hero())
                .map(|p| p.declared_room),
            Some(1)
        );
        // El motor activa y revela entera la sala donde está el Héroe.
        let mut board = crate::game::Board::new(map);
        board.update_visibility();
        assert!(board.map.active_rooms.get(1).copied().unwrap_or(false));
        let visible_in_room: usize = (0..board.map.height as i32)
            .flat_map(|y| (0..board.map.width as i32).map(move |x| (x, y)))
            .filter(|&(x, y)| board.map.room_id_at(x, y) == 1 && board.map.is_visible(x, y))
            .count();
        assert_eq!(visible_in_room, 12, "la sala 1 (4x3) debe verse entera");
    }

    #[test]
    fn editor_selects_drags_rotates_and_deletes_furniture() {
        let mut ed = floor_editor(10, 8, 1);
        let mesa = FURNITURE_KINDS
            .iter()
            .position(|(n, _)| *n == "Mesa")
            .expect("Mesa");
        ed.tool = EntTool::Furniture(mesa);
        ed.rotation = 0;
        place_at(&mut ed, 2, 2);
        assert_eq!(ed.furniture.len(), 1);
        assert!(ed.select_at(2, 2));
        assert_eq!(
            ed.selected(),
            Some(EditorSelection {
                kind: SelectionKind::Furniture,
                index: 0
            })
        );
        assert!(ed.drag_selected_to_cursor(5, 4));
        assert_eq!((ed.furniture[0].x, ed.furniture[0].y), (5, 4));
        assert!(ed.select_at(6, 5));
        assert!(ed.drag_selected_to_cursor(7, 5));
        assert_eq!((ed.furniture[0].x, ed.furniture[0].y), (6, 4));
        assert!(ed.rotate_selected());
        assert_eq!(ed.furniture_rotation_at(6, 4), 90);
        assert!(ed.delete_selected());
        assert!(ed.furniture.is_empty());
        assert!(ed.selected().is_none());
        ed.undo();
        assert_eq!(ed.furniture.len(), 1);
    }

    #[test]
    fn editor_selects_drags_heroes_and_monsters_without_losing_extra_data() {
        let mut ed = floor_editor(8, 8, 1);
        ed.heroes.clear();
        ed.heroes.push(EditorHero {
            x: 1,
            y: 1,
            class: "Barbarian".to_string(),
        });
        ed.hero_extras
            .insert((1, 1, "Barbarian".to_string()), "broad_sword".to_string());
        ed.monsters.push(EditorMonster {
            x: 2,
            y: 2,
            race: "Orc".to_string(),
        });
        ed.monster_meta.insert(
            (2, 2, "Orc".to_string()),
            MonsterMeta {
                kind: "Enemy".to_string(),
                class: "Warrior".to_string(),
                extra: "-, ataque=4".to_string(),
            },
        );
        assert!(ed.select_at(1, 1));
        assert!(ed.drag_selected_to(3, 2));
        assert_eq!((ed.heroes[0].x, ed.heroes[0].y), (3, 2));
        assert_eq!(
            ed.hero_extras
                .get(&(3, 2, "Barbarian".to_string()))
                .map(String::as_str),
            Some("broad_sword")
        );
        assert!(ed.select_at(2, 2));
        assert!(ed.drag_selected_to(5, 4));
        assert_eq!((ed.monsters[0].x, ed.monsters[0].y), (5, 4));
        assert!(
            ed.monster_meta
                .get(&(5, 4, "Orc".to_string()))
                .is_some_and(|m| m.extra.contains("ataque=4"))
        );
        assert!(ed.delete_selected());
        assert!(ed.monsters.is_empty());
        assert_eq!(ed.heroes.len(), 1, "borrar el monstruo no toca al héroe");
    }

    #[test]
    fn editor_can_select_another_object_after_rotating_or_deleting() {
        let mut ed = floor_editor(12, 10, 1);
        ed.room_tiles.push(crate::map::RoomTile {
            room: 1,
            image: "Throne_room".to_string(),
            kind: crate::map::RoomTileKind::Normal,
            x: 0,
            y: 0,
            w: 6,
            h: 4,
            rotation: 0,
            doors: Vec::new(),
        });
        for (x, y, name) in [(2, 2, "Mesa"), (5, 5, "Cofre"), (7, 3, "Mesa")] {
            ed.furniture.push(EditorFurniture {
                x,
                y,
                name: name.to_string(),
                symbol: name.chars().next().unwrap_or('?'),
                blocks_movement: true,
                blocks_vision: matches!(name, "Mesa"),
            });
        }
        // Elegir A, girar: luego se puede elegir B.
        assert!(select_object_at_cursor(&mut ed, Some((2, 2)), 0.0, 0.0));
        let a_furniture = matches!(
            ed.selected(),
            Some(EditorSelection {
                kind: SelectionKind::Furniture,
                ..
            })
        );
        assert!(a_furniture);
        let selected_a = ed.selected().unwrap();
        assert!(ed.rotate_selected());
        assert!(select_object_at_cursor(&mut ed, Some((5, 5)), 0.0, 0.0));
        assert!(matches!(
            ed.selected(),
            Some(EditorSelection {
                kind: SelectionKind::Furniture,
                index: 1
            })
        ));
        assert_ne!(ed.selected(), Some(selected_a));

        // Si se seleccionó una loseta y se giró, pulsar un objeto dentro de
        // ella elige el objeto (no vuelve a quedar atrapada la loseta).
        assert!(select_object_at_cursor(&mut ed, Some((1, 3)), 0.0, 0.0));
        assert!(matches!(
            ed.selected(),
            Some(EditorSelection {
                kind: SelectionKind::RoomTile,
                ..
            })
        ));
        assert!(ed.rotate_selected());
        assert!(select_object_at_cursor(&mut ed, Some((5, 5)), 0.0, 0.0));
        assert!(matches!(
            ed.selected(),
            Some(EditorSelection {
                kind: SelectionKind::Furniture,
                index: 1
            })
        ));

        // Borrar el objeto seleccionado deja elegir inmediatamente otro.
        assert!(ed.delete_selected());
        assert!(ed.selected().is_none());
        assert!(select_object_at_cursor(&mut ed, Some((7, 3)), 0.0, 0.0));
        assert!(matches!(
            ed.selected(),
            Some(EditorSelection {
                kind: SelectionKind::Furniture,
                index: 1
            })
        ));
    }

    #[test]
    fn editor_starts_in_selection_mode_and_palette_leaves_it() {
        let mut ed = EditorState::new_editor();
        assert!(ed.selection_mode, "el submenú abre en modo selección");
        assert!(
            !is_palette_action_active(&ed, PaletteAction::Brush(Brush::Wall)),
            "en modo selección ninguna pieza está activa"
        );
        ed.step = EditorStep::Paint;
        let piece = selected_piece(&ed, PaletteCategory::Terrain);
        assert_eq!(piece.label, "Seleccionar");
        assert_eq!(piece.image, Some("images/Editor/pal_seleccion.png"));
        apply_palette_action(&mut ed, PaletteAction::Brush(Brush::Wall));
        assert!(!ed.selection_mode);
        assert!(is_palette_action_active(
            &ed,
            PaletteAction::Brush(Brush::Wall)
        ));
        // El clic derecho vuelve al estado por defecto sin pieza activa.
        ed.selected_room = Some(3);
        enter_selection_mode(&mut ed);
        assert!(ed.selection_mode);
        assert!(ed.selected().is_none());
        assert!(ed.selected_room.is_none());
        assert!(!is_palette_action_active(
            &ed,
            PaletteAction::Brush(Brush::Wall)
        ));
        assert!(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("images/Editor/pal_seleccion.png")
                .is_file()
        );
    }

    #[test]
    fn eraser_removes_single_and_double_doors_with_their_locks() {
        let mut ed = floor_editor(10, 10, 1);
        ed.doors.push(crate::map::map::DoorEdge {
            x: 2,
            y: 2,
            dir: 0,
            open: false,
            secret: false,
            was_secret: false,
            double: false,
            kind: Default::default(),
        });
        ed.locks.push(crate::map::map::MapLock {
            x: 2,
            y: 2,
            dir: 0,
            item: "Llave de hierro".to_string(),
        });
        assert!(ed.remove_door_edge_at(0).is_some());
        assert!(ed.doors.is_empty());
        assert!(
            ed.locks.is_empty(),
            "la cerradura de la puerta se borra con ella"
        );

        ed.doors.push(crate::map::map::DoorEdge {
            x: 4,
            y: 4,
            dir: 0,
            open: false,
            secret: false,
            was_secret: false,
            double: true,
            kind: Default::default(),
        });
        ed.doors.push(crate::map::map::DoorEdge {
            x: 4,
            y: 5,
            dir: 0,
            open: false,
            secret: false,
            was_secret: false,
            double: true,
            kind: Default::default(),
        });
        assert!(ed.remove_door_edge_at(0).is_some());
        assert!(
            ed.doors.is_empty(),
            "borrar una puerta doble quita las dos casillas"
        );
        assert!(ed.remove_door_edge_at(0).is_none());
    }

    #[test]
    fn editor_selects_drags_rotates_and_deletes_doors_and_room_tiles() {
        let mut ed = floor_editor(12, 10, 1);
        ed.doors.push(crate::map::map::DoorEdge {
            x: 2,
            y: 3,
            dir: 0,
            open: false,
            secret: false,
            was_secret: false,
            double: false,
            kind: Default::default(),
        });
        assert!(ed.select_placed(SelectionKind::Door, 0, 2, 3));
        assert!(ed.drag_selected_to(4, 5));
        assert_eq!((ed.doors[0].x, ed.doors[0].y, ed.doors[0].dir), (4, 5, 0));
        assert!(ed.rotate_selected());
        assert_eq!((ed.doors[0].x, ed.doors[0].y, ed.doors[0].dir), (4, 5, 1));
        assert!(ed.delete_selected());
        assert!(ed.doors.is_empty());

        ed.room_tiles.push(crate::map::RoomTile {
            room: 1,
            image: "Throne_room".to_string(),
            kind: crate::map::RoomTileKind::Normal,
            x: 2,
            y: 2,
            w: 3,
            h: 2,
            rotation: 0,
            doors: Vec::new(),
        });
        assert!(ed.select_placed(SelectionKind::RoomTile, 0, 2, 2));
        assert!(ed.drag_selected_to(5, 4));
        assert_eq!((ed.room_tiles[0].x, ed.room_tiles[0].y), (5, 4));
        assert!(ed.rotate_selected());
        assert_eq!(
            (
                ed.room_tiles[0].x,
                ed.room_tiles[0].y,
                ed.room_tiles[0].w,
                ed.room_tiles[0].h,
                ed.room_tiles[0].rotation
            ),
            (5, 4, 2, 3, 90)
        );
        assert!(ed.delete_selected());
        assert!(ed.room_tiles.is_empty());
    }

    #[test]
    fn moving_room_tile_carries_generated_room_and_floor() {
        let mut ed = EditorState::new();
        let idx = crate::map::room_tile::ROOM_TILE_IMAGES
            .iter()
            .position(|(n, _)| *n == "Throne_room")
            .expect("Throne_room");
        ed.room_tile_choice = Some(idx);
        ed.rotation = 0;
        ed.place_room_tile_at(0, 0).expect("colocar loseta");
        let room = ed.room_tiles[0].room;
        assert_eq!(ed.tile_at(0, 0), Tile::Floor);
        assert_eq!(ed.room_id_at(0, 0), room);
        assert!(ed.select_placed(SelectionKind::RoomTile, 0, 0, 0));
        assert!(ed.drag_selected_to(5, 5), "mover la loseta a zona vacía");
        assert_eq!((ed.room_tiles[0].x, ed.room_tiles[0].y), (5, 5));
        // El hueco antiguo vuelve a ser muro y el nuevo tiene suelo y sala.
        assert_eq!(ed.tile_at(0, 0), Tile::Wall);
        assert_eq!(ed.room_id_at(0, 0), 0);
        for y in 5..11 {
            for x in 5..10 {
                assert_eq!(ed.tile_at(x, y), Tile::Floor, "suelo en ({x},{y})");
                assert_eq!(ed.room_id_at(x, y), room, "sala en ({x},{y})");
            }
        }
        assert_eq!(ed.room_id_at(5, 5), room);
    }

    #[test]
    fn moving_selected_terrain_feature_relocates_block_and_selection() {
        let mut ed = floor_editor(10, 8, 2);
        ed.rotation = 90;
        assert!(ed.place_stairs_block_at(1, 1));
        let idx = ed.idx(2, 2).unwrap();
        assert!(ed.select_placed(SelectionKind::Tile, idx, 2, 2));
        assert_eq!(ed.selected_rect(), Some((1, 1, 2, 2)));
        assert!(ed.drag_selected_to(5, 4), "mover escalera 2x2");
        for (x, y) in [(1, 1), (2, 1), (1, 2), (2, 2)] {
            assert_eq!(ed.tile_at(x, y), Tile::Floor, "origen ({x},{y})");
            assert_eq!(ed.room_id_at(x, y), 2);
        }
        for (x, y) in [(4, 3), (5, 3), (4, 4), (5, 4)] {
            assert_eq!(ed.tile_at(x, y), Tile::Stairs, "escalera en ({x},{y})");
            assert_eq!(ed.tile_rotation_at(x, y), 90);
        }
        assert_eq!(ed.selected_rect(), Some((4, 3, 2, 2)));

        ed.rotation = 270;
        ed.paint_tile_at(8, 1, Brush::Spear);
        let idx = ed.idx(8, 1).unwrap();
        assert!(ed.select_placed(SelectionKind::Tile, idx, 8, 1));
        assert!(ed.drag_selected_to(8, 6), "mover trampa");
        assert_eq!(ed.tile_at(8, 1), Tile::Floor);
        assert_eq!(ed.room_id_at(8, 1), 2);
        assert!(matches!(
            ed.tile_at(8, 6),
            Tile::Trap {
                kind: TrapType::Spear,
                ..
            }
        ));
        assert_eq!(ed.tile_rotation_at(8, 6), 270);
        assert_eq!(ed.selected_rect(), Some((8, 6, 1, 1)));
    }

    #[test]
    fn editor_review_reports_errors_warnings_suggestions_and_metrics() {
        // Sin héroe: error de guardado/juego.
        let empty = EditorState::new();
        let review = editor_review(&empty);
        assert!(
            review.errors.iter().any(|e| e.contains("héroe")),
            "errores: {:?}",
            review.errors
        );
        assert!(review.metrics.iter().any(|m| m.contains("Tablero")));

        // Misión mínima jugable pero sin salida, enemigos ni tesoros.
        let mut ed = floor_editor(8, 5, 1);
        ed.exit = Some((7, 4));
        let review = editor_review(&ed);
        assert!(review.errors.is_empty(), "errores: {:?}", review.errors);
        assert!(review.metrics.iter().any(|m| m.contains("Héroes 1")));
        assert!(
            review.warnings.iter().any(|w| w.contains("Sin enemigos")),
            "avisos: {:?}",
            review.warnings
        );

        // Dos salas contiguas sin puerta: aviso de accesibilidad + sugerencia.
        let mut split = floor_editor(8, 5, 1);
        split.exit = Some((7, 4));
        for row in &mut split.room_ids {
            for cell in row.iter_mut().skip(4) {
                *cell = 2;
            }
        }
        let review = editor_review(&split);
        assert!(
            review
                .warnings
                .iter()
                .any(|w| w.contains("Accesibilidad") && w.contains("sala 2")),
            "avisos: {:?}",
            review.warnings
        );
        assert!(
            review
                .suggestions
                .iter()
                .any(|s| s.contains("puerta de borde")),
            "sugerencias: {:?}",
            review.suggestions
        );
    }

    #[test]
    fn editor_drag_records_one_history_step_and_respects_bounds() {
        let mut ed = floor_editor(8, 8, 1);
        ed.heroes.clear();
        ed.heroes.push(EditorHero {
            x: 1,
            y: 1,
            class: "Barbarian".to_string(),
        });
        assert!(ed.select_at(1, 1));
        update_drag_input(&mut ed, Some((3, 3)), true);
        assert_eq!((ed.heroes[0].x, ed.heroes[0].y), (3, 3));
        update_drag_input(&mut ed, Some((4, 3)), true);
        assert_eq!((ed.heroes[0].x, ed.heroes[0].y), (4, 3));
        update_drag_input(&mut ed, Some((4, 3)), false);
        assert!(ed.drag.is_none());
        ed.undo();
        assert_eq!((ed.heroes[0].x, ed.heroes[0].y), (1, 1));

        ed.room_tiles.push(crate::map::RoomTile {
            room: 1,
            image: "Throne_room".to_string(),
            kind: crate::map::RoomTileKind::Normal,
            x: 2,
            y: 2,
            w: 3,
            h: 2,
            rotation: 0,
            doors: Vec::new(),
        });
        assert!(ed.select_placed(SelectionKind::RoomTile, 0, 2, 2));
        assert!(
            !ed.drag_selected_to(7, 8),
            "la loseta no debe salir del tablero"
        );
        assert_eq!((ed.room_tiles[0].x, ed.room_tiles[0].y), (2, 2));
        assert!(!ed.drag_selected_to(7, 2), "tampoco por la derecha");
        assert_eq!((ed.room_tiles[0].x, ed.room_tiles[0].y), (2, 2));
    }

    #[test]
    fn editor_entry_opens_submenu_with_campaign_mission_and_edit() {
        let mut ed = EditorState::new_editor();
        assert!(ed.load_open, "al entrar debe mostrarse el submenú");
        assert!(ed.load_menu, "el submenú no es la lista de edición");
        assert_eq!(ed.load_index, 0, "Crear campaña es la primera opción");
        assert!(!ed.load_files.is_empty());
        assert!(ed.load_files.iter().any(|f| f == "maps/base/mision01.txt"));

        apply_entry_choice(&mut ed, 0);
        assert!(!ed.load_open);
        assert_eq!(ed.kind, EditorKind::Campaign);
        assert_eq!(ed.step, EditorStep::Campaign);
        assert_eq!(ed.name, "campana_custom");
        assert!(ed.campaign_name_auto);
        assert!(ed.campaign_meta_owned);

        let mut ed = EditorState::new_editor();
        apply_entry_choice(&mut ed, 1);
        assert!(!ed.load_open);
        assert_eq!(ed.kind, EditorKind::Mission);
        assert_eq!(ed.step, EditorStep::Size);
        assert_eq!(ed.name, "mision_custom");

        let mut ed = EditorState::new_editor();
        apply_entry_choice(&mut ed, 2);
        assert!(ed.load_open && !ed.load_menu, "abre la lista de edición");
        assert_eq!(ed.load_index, 0);
        assert!(ed.load_files.iter().any(|f| f == "maps/base/mision01.txt"));
    }

    #[test]
    fn editor_edit_dialog_browses_maps_by_folders() {
        let mut ed = EditorState::new_editor();
        apply_entry_choice(&mut ed, 2);
        ed.load_files.push("maps/level_prueba.txt".to_string());
        assert!(ed.load_open && !ed.load_menu);
        assert!(ed.load_dir.is_empty(), "empieza en maps/");
        let root = load_browser_entries(&ed);
        assert!(
            root.iter()
                .any(|e| matches!(e, LoadEntry::Folder { name, .. } if name == "base")),
            "debe mostrar carpetas: {root:?}"
        );
        assert!(
            root.iter()
                .any(|e| matches!(e, LoadEntry::Folder { name, .. } if name == "luna")),
            "debe mostrar la carpeta luna"
        );
        assert!(
            !root.iter().any(|e| matches!(
                e,
                LoadEntry::Mission { path, .. } if path == "maps/base/mision01.txt"
            )),
            "las misiones de una carpeta no se mezclan en maps/"
        );
        assert!(
            root.iter().any(|e| matches!(
                e,
                LoadEntry::Mission { path, .. } if path == "maps/level_prueba.txt"
            )),
            "las misiones sueltas de maps/ sí aparecen en la raíz"
        );

        enter_load_folder(&mut ed, "base");
        assert_eq!(ed.load_dir, vec!["base".to_string()]);
        let inside = load_browser_entries(&ed);
        assert!(matches!(inside[0], LoadEntry::Parent { .. }));
        assert!(inside.iter().any(|e| matches!(
            e,
            LoadEntry::Mission { path, .. } if path == "maps/base/mision01.txt"
        )));
        assert!(!inside.iter().any(|e| matches!(e, LoadEntry::Folder { .. })));

        // Volver con la entrada "..".
        let parent = inside[0].clone();
        assert!(!activate_load_entry(&mut ed, &parent));
        assert!(ed.load_dir.is_empty());
        assert_eq!(ed.load_index, 0);

        // Abrir carpeta y salir con Esc/← vuelve a la raíz, no cierra el diálogo.
        ed.open_load_dialog();
        enter_load_folder(&mut ed, "luna");
        leave_load_folder(&mut ed);
        assert!(ed.load_open && !ed.load_menu && ed.load_dir.is_empty());
    }

    #[test]
    fn campaign_creation_prepares_metadata_and_multiple_missions() {
        let slug = "mi_campana_prueba";
        let root =
            std::env::temp_dir().join(format!("rolegame_campaign_editor_{}", std::process::id()));
        let dir = root.join("maps").join(slug);
        let _ = std::fs::remove_dir_all(&root);

        let mut ed = EditorState::new_editor();
        apply_entry_choice(&mut ed, 0);
        ed.name = slug.to_string();
        ed.campaign_name_auto = false;
        ed.campaign_title = "La Sombra de Prueba".to_string();
        ed.campaign_description = "Una campaña de prueba.".to_string();
        ed.campaign_story = "Historia de la campaña.".to_string();
        ed.campaign_rules = "Regla nueva de prueba.".to_string();
        ed.campaign_notes = "Notas de prueba.".to_string();
        ed.campaign_new_cards = "Carta nueva de prueba.".to_string();
        ed.width = 8;
        ed.height = 8;
        ed.tiles = vec![Tile::Floor; 64];
        ed.room_ids = vec![vec![1u32; 8]; 8];
        ed.heroes.push(EditorHero {
            x: 1,
            y: 1,
            class: "Barbarian".to_string(),
        });
        ed.mission_slot = 1;
        assert_eq!(
            ed.target_path().unwrap(),
            format!("maps/{slug}/mision01.txt")
        );
        assert_eq!(ed.campaign_slug().unwrap(), slug);
        assert_eq!(ed.campaign_meta().title, "La Sombra de Prueba");
        assert!(ed.campaign_meta_owned);

        // Carpeta de campaña con campana.txt y dos misiones (en un directorio
        // temporal para no ensuciar maps/ durante los tests).
        crate::map::campaign::save_meta_in_dir(&dir, &ed.campaign_meta()).unwrap();
        assert!(dir.join("campana.txt").is_file());
        std::fs::write(dir.join("mision01.txt"), "mapa 1").unwrap();
        let meta = crate::map::campaign::load_meta_from_dir(&dir).unwrap();
        assert_eq!(meta, ed.campaign_meta());
        assert_eq!(
            crate::map::campaign::missions_in_dir(&dir),
            vec![(1, "mision01.txt".to_string())]
        );

        // N crea la siguiente misión dentro de la misma carpeta conservando
        // los metadatos de la campaña.
        start_campaign_mission_with_slot(&mut ed, slug, 2);
        assert_eq!(ed.kind, EditorKind::Campaign);
        assert_eq!(ed.name, slug);
        assert_eq!(ed.mission_slot, 2);
        assert_eq!(ed.step, EditorStep::Size);
        assert_eq!(ed.campaign_title, "La Sombra de Prueba");
        assert_eq!(ed.campaign_story, "Historia de la campaña.");
        assert_eq!(ed.campaign_rules, "Regla nueva de prueba.");
        assert_eq!(ed.campaign_new_cards, "Carta nueva de prueba.");
        assert!(ed.campaign_meta_owned);
        assert_eq!(
            ed.target_path().unwrap(),
            format!("maps/{slug}/mision02.txt")
        );
        std::fs::write(dir.join("mision02.txt"), "mapa 2").unwrap();
        std::fs::write(dir.join("campana.txt"), ed.campaign_meta().render()).unwrap();
        assert_eq!(
            crate::map::campaign::missions_in_dir(&dir)
                .into_iter()
                .map(|(n, _)| n)
                .collect::<Vec<_>>(),
            vec![1, 2],
            "campana.txt no cuenta como misión"
        );
        assert_eq!(crate::map::campaign::next_mission_slot_in_dir(&dir), 3);

        let title = crate::map::campaign::slug_from_title("La Sombra de Prueba");
        assert_eq!(title, "la_sombra_de_prueba");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn editor_loaded_mission_always_overwrites_its_own_path() {
        let mut ed = EditorState::new();
        ed.load_map("maps/base/mision02.txt").unwrap();
        assert_eq!(ed.loaded_path.as_deref(), Some("maps/base/mision02.txt"));
        // Aunque se cambie el nombre o el tipo, sigue apuntando al archivo cargado.
        ed.name = "otro_nombre".to_string();
        ed.kind = EditorKind::Mission;
        ed.mission_slot = 9;
        assert_eq!(ed.target_path().unwrap(), "maps/base/mision02.txt");

        let path = std::env::temp_dir().join(format!(
            "rolegame_editor_overwrite_{}.txt",
            std::process::id()
        ));
        let path_str = path.to_string_lossy().to_string();
        std::fs::write(
            &path,
            "[TILES]\n#####\n#111#\n#####\n[ENTITIES]\nHero, 1, 1, 1, Human, Barbarian, broad_sword\n",
        )
        .unwrap();
        let mut ed = EditorState::new();
        ed.load_map(&path_str).unwrap();
        assert_eq!(ed.target_path().unwrap(), path_str);
        ed.heroes.push(EditorHero {
            x: 2,
            y: 1,
            class: "Dwarf".to_string(),
        });
        let saved = ed.save().expect("guardar sobrescribiendo");
        assert_eq!(saved, path_str);
        let content = std::fs::read_to_string(&path).unwrap();
        assert!(
            content.contains("Dwarf"),
            "el archivo original debe contener los cambios: {content}"
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn editor_edits_special_treasures_and_renders_all_kinds() {
        fn empty_treasure() -> SpecialTreasure {
            SpecialTreasure {
                room: 1,
                label: "Cofre".to_string(),
                gold: 0,
                scroll: None,
                potion: None,
                weapon: None,
                armor: None,
                artifact: None,
                equipment: None,
                equipment_count: 0,
                random_potion: false,
                reagent: None,
            }
        }
        let mut gold = empty_treasure();
        apply_treasure_edit(&mut gold, 4, "125").unwrap();
        apply_treasure_edit(&mut gold, 5, "Poción Curativa").unwrap();

        let mut scroll = empty_treasure();
        scroll.label = "Altar".to_string();
        set_treasure_kind(&mut scroll, 1);
        apply_treasure_edit(&mut scroll, 4, "Agua Milagrosa").unwrap();

        let mut weapon = empty_treasure();
        weapon.label = "Armero".to_string();
        set_treasure_kind(&mut weapon, 2);
        apply_treasure_edit(&mut weapon, 4, "Espada larga").unwrap();

        let mut armor = empty_treasure();
        armor.label = "Armero".to_string();
        set_treasure_kind(&mut armor, 3);
        apply_treasure_edit(&mut armor, 4, "borin").unwrap();

        let mut artifact = empty_treasure();
        set_treasure_kind(&mut artifact, 4);
        apply_treasure_edit(&mut artifact, 4, "retorno").unwrap();

        let mut equipment = empty_treasure();
        set_treasure_kind(&mut equipment, 5);
        apply_treasure_edit(&mut equipment, 4, "abrojos").unwrap();
        apply_treasure_edit(&mut equipment, 5, "3").unwrap();

        let mut reagent = empty_treasure();
        set_treasure_kind(&mut reagent, 6);
        apply_treasure_edit(&mut reagent, 4, "planta_sagrada").unwrap();

        assert!(apply_treasure_edit(&mut gold, 1, "0").is_err());
        assert!(apply_treasure_edit(&mut gold, 2, "   ").is_err());
        assert!(apply_treasure_edit(&mut scroll, 4, "Hechizo inexistente").is_err());

        let mut ed = floor_editor(8, 8, 1);
        ed.treasures = vec![
            gold.clone(),
            scroll.clone(),
            weapon.clone(),
            armor.clone(),
            artifact.clone(),
            equipment.clone(),
            reagent.clone(),
        ];
        let text = ed.render_map().expect("render tesoros");
        assert!(
            text.contains("Treasure, 1, Cofre, 125, Poción curativa"),
            "{text}"
        );
        assert!(text.contains("Scroll, 1, Altar, Agua Milagrosa"), "{text}");
        assert!(text.contains("Weapon, 1, Armero, Espada Larga"), "{text}");
        assert!(text.contains("Armor, 1, Armero, borin"), "{text}");
        assert!(text.contains("Artifact, 1, Cofre, retorno"), "{text}");
        assert!(text.contains("Equipment, 1, Cofre, abrojos, 3"), "{text}");
        assert!(text.contains("Reagent, 1, Cofre, planta_sagrada"), "{text}");
        let map = crate::map::Map::parse(&text).expect("parse tesoros");
        assert_eq!(map.special_treasures.len(), 7);
        assert_eq!(map.special_treasures[0].gold, 125);
        assert_eq!(
            map.special_treasures[0].potion.as_deref(),
            Some("Poción curativa")
        );
        assert!(map.special_treasures[1].scroll.is_some());
        assert_eq!(
            map.special_treasures[2].weapon.as_deref(),
            Some("Espada Larga")
        );
        assert_eq!(map.special_treasures[3].armor.as_deref(), Some("borin"));
        assert_eq!(
            map.special_treasures[4].artifact.as_deref(),
            Some("retorno")
        );
        assert_eq!(
            map.special_treasures[5].equipment.as_deref(),
            Some("abrojos")
        );
        assert_eq!(map.special_treasures[5].equipment_count, 3);
        assert_eq!(
            map.special_treasures[6].reagent.as_deref(),
            Some("planta_sagrada")
        );
    }

    #[test]
    fn selector_catalogs_only_offer_values_the_editor_accepts() {
        assert!(selector_catalogs_are_valid());

        let mut tr = empty_treasure(1, "Cofre");
        set_treasure_kind(&mut tr, 1);
        for opt in spell_selector_options() {
            apply_treasure_edit(&mut tr, 4, &opt.value)
                .unwrap_or_else(|err| panic!("pergamino {}: {err}", opt.label));
        }
        set_treasure_kind(&mut tr, 2);
        for opt in weapon_selector_options() {
            apply_treasure_edit(&mut tr, 4, &opt.value)
                .unwrap_or_else(|err| panic!("arma {}: {err}", opt.label));
        }
        set_treasure_kind(&mut tr, 3);
        for opt in armor_selector_options() {
            apply_treasure_edit(&mut tr, 4, &opt.value)
                .unwrap_or_else(|err| panic!("armadura {}: {err}", opt.label));
        }
        set_treasure_kind(&mut tr, 4);
        for opt in artifact_selector_options() {
            apply_treasure_edit(&mut tr, 4, &opt.value)
                .unwrap_or_else(|err| panic!("artefacto {}: {err}", opt.label));
        }
        set_treasure_kind(&mut tr, 5);
        for opt in equipment_selector_options() {
            apply_treasure_edit(&mut tr, 4, &opt.value)
                .unwrap_or_else(|err| panic!("equipo {}: {err}", opt.label));
        }
        set_treasure_kind(&mut tr, 6);
        for opt in reagent_selector_options() {
            apply_treasure_edit(&mut tr, 4, &opt.value)
                .unwrap_or_else(|err| panic!("reactivo {}: {err}", opt.label));
        }
        set_treasure_kind(&mut tr, 0);
        for opt in potion_selector_options() {
            apply_treasure_edit(&mut tr, 5, &opt.value)
                .unwrap_or_else(|err| panic!("poción {}: {err}", opt.label));
        }
        assert!(treasure_kind_options().len() == TREASURE_KIND_COUNT as usize);
        assert_eq!(treasure_room_options().len(), 35);
        assert!(treasure_multi_add_options().len() > 60);
    }

    fn selector_catalogs_are_valid() -> bool {
        for o in spell_selector_options() {
            assert!(
                crate::entity::shared::spell::by_name(&o.value).is_some(),
                "spell {}",
                o.label
            );
        }
        for o in weapon_selector_options() {
            assert!(
                crate::entity::shared::weapon::by_name(&o.value).is_some(),
                "weapon {}",
                o.label
            );
        }
        for o in armor_selector_options() {
            assert!(
                crate::game::shop::armor_item(&o.value).is_some(),
                "armor {}",
                o.label
            );
        }
        for o in artifact_selector_options() {
            assert!(
                crate::map::map::is_known_artifact(&o.value),
                "artifact {}",
                o.label
            );
        }
        for o in equipment_selector_options() {
            assert!(
                crate::game::shop::special_equipment_id(&o.value).is_some(),
                "equipment {} ({})",
                o.label,
                o.value
            );
        }
        for o in reagent_selector_options() {
            assert!(
                crate::game::alchemy::ReagentKind::from_id(&o.value).is_some(),
                "reagent {}",
                o.label
            );
        }
        for o in potion_selector_options() {
            assert!(
                crate::entity::shared::potion::by_name(&o.value).is_some(),
                "potion {}",
                o.label
            );
        }
        true
    }

    #[test]
    fn selector_edits_treasures_and_multi_adds_several_contents() {
        let mut ed = floor_editor(8, 8, 1);
        ed.treasures.push(empty_treasure(1, "Cofre"));
        ed.treasure_index = 0;

        open_treasure_room_selector(&mut ed, 0);
        let room_sel = ed.selector.take().expect("selector de sala");
        assert_eq!(room_sel.options[0].value, "1");
        apply_selector_choices(&mut ed, room_sel.purpose, vec!["3".to_string()]);
        assert_eq!(ed.treasures[0].room, 3);

        open_treasure_kind_selector(&mut ed, 0);
        let kind_sel = ed.selector.take().expect("selector de tipo");
        assert_eq!(kind_sel.options.len(), TREASURE_KIND_COUNT as usize);
        apply_selector_choices(&mut ed, kind_sel.purpose, vec!["4".to_string()]);
        assert_eq!(ed.treasures[0].artifact.as_deref(), Some("retorno"));

        open_treasure_value_selector(&mut ed, 0);
        let value_sel = ed.selector.take().expect("selector de artefacto");
        assert!(
            value_sel
                .options
                .iter()
                .any(|opt| opt.value == "retorno" && opt.label.contains("Anillo del Retorno")),
            "el selector de artefactos muestra los disponibles"
        );
        let pick = value_sel
            .options
            .iter()
            .find(|opt| opt.value == "estrella")
            .unwrap()
            .value
            .clone();
        apply_selector_choices(&mut ed, value_sel.purpose, vec![pick]);
        assert_eq!(ed.treasures[0].artifact.as_deref(), Some("estrella"));

        set_treasure_kind(&mut ed.treasures[0], 0);
        open_treasure_potion_selector(&mut ed, 0);
        let potion_sel = ed.selector.take().expect("selector de poción");
        assert_eq!(potion_sel.options[0].value, "");
        assert_eq!(potion_sel.options[1].value, "azar");
        apply_selector_choices(&mut ed, potion_sel.purpose, vec!["azar".to_string()]);
        assert!(ed.treasures[0].random_potion);

        open_treasure_multi_add_selector(&mut ed);
        let multi_sel = ed.selector.take().expect("selector múltiple");
        assert!(multi_sel.multi);
        let picked: Vec<String> = multi_sel
            .options
            .iter()
            .filter(|opt| {
                matches!(
                    opt.value.as_str(),
                    "scroll|Bola de Fuego"
                        | "weapon|Espada Larga"
                        | "armor|borin"
                        | "artifact|retorno"
                        | "equipment|abrojos"
                        | "reagent|flor_misteriosa"
                        | "potion|Poción curativa"
                        | "potion_random|"
                        | "gold|50"
                )
            })
            .map(|opt| opt.value.clone())
            .collect();
        assert_eq!(picked.len(), 9);
        apply_selector_choices(&mut ed, multi_sel.purpose, picked);
        assert_eq!(ed.treasures.len(), 10);
        for tr in &ed.treasures[1..] {
            assert_eq!(tr.room, 3, "los añadidos usan la sala del tesoro elegido");
            assert_eq!(tr.label, "Cofre");
        }
        assert!(
            ed.treasures[1..]
                .iter()
                .any(|tr| tr.scroll.as_deref() == Some("Bola de Fuego"))
        );
        assert!(
            ed.treasures[1..]
                .iter()
                .any(|tr| tr.weapon.as_deref() == Some("Espada Larga"))
        );
        assert!(
            ed.treasures[1..]
                .iter()
                .any(|tr| tr.artifact.as_deref() == Some("retorno"))
        );
        assert!(
            ed.treasures[1..]
                .iter()
                .any(|tr| tr.random_potion && tr.gold == 0)
        );
        assert!(
            ed.treasures[1..]
                .iter()
                .any(|tr| tr.gold == 50 && tr.potion.is_none())
        );
        assert_eq!(
            ed.treasures[1..]
                .iter()
                .filter(|tr| !tr.label.is_empty())
                .count(),
            9
        );
        let text = ed.render_map().expect("render multi tesoros");
        let map = crate::map::Map::parse(&text).expect("parse multi tesoros");
        assert_eq!(
            map.special_treasures.len(),
            ed.treasures.len(),
            "todos los tesoros añadidos se escriben y se puede volver a cargar"
        );
    }

    #[test]
    fn selector_edits_and_clears_furniture_trap_preserving_other_options() {
        let mut ed = floor_editor(8, 8, 1);
        ed.furniture.push(EditorFurniture {
            x: 2,
            y: 2,
            name: "Cofre".to_string(),
            symbol: 'C',
            blocks_movement: true,
            blocks_vision: false,
        });
        ed.furniture_extras
            .insert((2, 2), "oro=25, engendros=2".to_string());

        open_furniture_trap_selector(&mut ed, 0);
        let name_sel = ed.selector.take().expect("selector de trampa");
        assert!(
            name_sel
                .options
                .iter()
                .any(|o| o.value.is_empty() && o.label == "Sin trampa")
        );
        assert!(
            name_sel
                .options
                .iter()
                .any(|o| o.value == "Aguja envenenada")
        );
        apply_selector_choices(
            &mut ed,
            name_sel.purpose,
            vec!["Aguja envenenada".to_string()],
        );
        let dmg_sel = ed.selector.take().expect("selector de daño");
        assert_eq!(dmg_sel.options.len(), 6);
        apply_selector_choices(&mut ed, dmg_sel.purpose, vec!["2".to_string()]);
        assert_eq!(
            ed.furniture_extras.get(&(2, 2)).map(String::as_str),
            Some("oro=25, engendros=2, trampa=Aguja envenenada:2")
        );
        assert_eq!(
            current_furniture_trap(&ed, (2, 2)).as_deref(),
            Some("Aguja envenenada:2")
        );
        let text = ed.render_map().expect("render trampa");
        assert!(
            text.contains("oro=25, engendros=2, trampa=Aguja envenenada:2"),
            "{text}"
        );
        let map = crate::map::Map::parse(&text).expect("parse trampa");
        let cofre = map.furniture.iter().find(|f| f.name == "Cofre").unwrap();
        let trap = cofre.trap.as_ref().expect("trampa guardada");
        assert_eq!((trap.name.as_str(), trap.damage), ("Aguja envenenada", 2));

        // Reabrir conserva el daño actual y permite cambiarlo por catálogo.
        open_furniture_trap_selector(&mut ed, 0);
        let name_sel = ed.selector.take().expect("selector de trampa actual");
        apply_selector_choices(
            &mut ed,
            name_sel.purpose,
            vec!["Aguja envenenada".to_string()],
        );
        let dmg_sel = ed.selector.take().expect("selector de daño actual");
        assert_eq!(dmg_sel.index, 1, "daño actual 2 preseleccionado");
        apply_selector_choices(&mut ed, dmg_sel.purpose, vec!["3".to_string()]);
        assert_eq!(
            current_furniture_trap(&ed, (2, 2)).as_deref(),
            Some("Aguja envenenada:3")
        );

        // "Sin trampa" la quita sin perder otras opciones del mueble.
        open_furniture_trap_selector(&mut ed, 0);
        let name_sel = ed.selector.take().unwrap();
        apply_selector_choices(&mut ed, name_sel.purpose, vec![String::new()]);
        assert!(current_furniture_trap(&ed, (2, 2)).is_none());
        assert_eq!(
            ed.furniture_extras.get(&(2, 2)).map(String::as_str),
            Some("oro=25, engendros=2")
        );

        // También funciona con trampas personalizadas desconocidas.
        ed.furniture_extras
            .insert((2, 2), "trampa=Gas raro:2".to_string());
        open_furniture_trap_selector(&mut ed, 0);
        let sel = ed.selector.take().unwrap();
        assert!(
            sel.options
                .iter()
                .any(|o| o.value == "Gas raro" && o.label.contains("actual"))
        );
        assert_eq!(
            sel.index, 1,
            "la trampa personalizada actual está preseleccionada"
        );
    }

    #[test]
    fn selected_furniture_offers_add_treasure_in_its_room() {
        let mut ed = floor_editor(8, 8, 3);
        ed.step = EditorStep::Paint;
        ed.furniture.push(EditorFurniture {
            x: 2,
            y: 2,
            name: "Cofre".to_string(),
            symbol: 'C',
            blocks_movement: true,
            blocks_vision: false,
        });
        ed.selection = Some(EditorSelection {
            kind: SelectionKind::Furniture,
            index: 0,
        });

        let info = selected_furniture_info(&ed).expect("información del mueble");
        assert_eq!(info.index, 0);
        assert_eq!(info.room, 3);
        assert_eq!(info.treasure_count, 0);
        assert!(
            info.treasure_label.contains("Añadir tesoro"),
            "{}",
            info.treasure_label
        );
        assert!(
            info.trap_label.contains("Añadir trampa"),
            "{}",
            info.trap_label
        );

        open_furniture_treasure_selector(&mut ed, 0);
        let sel = ed.selector.take().expect("selector de tesoro del mueble");
        assert!(sel.multi, "permite elegir una o varias cosas");
        assert!(sel.title.contains("sala 3"), "{}", sel.title);
        assert!(sel.title.contains("Cofre"), "{}", sel.title);
        apply_selector_choices(
            &mut ed,
            sel.purpose,
            vec![
                "artifact|retorno".to_string(),
                "scroll|Bola de Fuego".to_string(),
                "gold|50".to_string(),
            ],
        );
        assert_eq!(ed.treasures.len(), 3);
        for tr in &ed.treasures {
            assert_eq!(tr.room, 3, "usa la sala del mueble");
            assert_eq!(tr.label, "Cofre", "usa el nombre del mueble como etiqueta");
        }
        assert_eq!(ed.treasures[0].artifact.as_deref(), Some("retorno"));
        assert_eq!(ed.treasures[1].scroll.as_deref(), Some("Bola de Fuego"));
        assert_eq!(ed.treasures[2].gold, 50);

        let info = selected_furniture_info(&ed).unwrap();
        assert_eq!(info.treasure_count, 3);
        assert!(
            info.treasure_label.contains("3 existente"),
            "{}",
            info.treasure_label
        );
        let text = ed.render_map().expect("render tesoro de mueble");
        let map = crate::map::Map::parse(&text).expect("parse tesoro de mueble");
        assert_eq!(map.special_treasures.len(), 3);
        assert!(map.special_treasures.iter().all(|t| t.room == 3));

        // Un mueble fuera de sala avisa y no abre el selector.
        let mut wall = EditorState::new();
        wall.step = EditorStep::Paint;
        wall.furniture.push(EditorFurniture {
            x: 2,
            y: 2,
            name: "Armero".to_string(),
            symbol: 'A',
            blocks_movement: true,
            blocks_vision: false,
        });
        wall.selection = Some(EditorSelection {
            kind: SelectionKind::Furniture,
            index: 0,
        });
        let info = selected_furniture_info(&wall).unwrap();
        assert_eq!(info.room, 0);
        assert!(info.treasure_label.contains("fuera de sala"));
        open_furniture_treasure_selector(&mut wall, 0);
        assert!(wall.selector.is_none());
        assert!(
            wall.status.contains("dentro de una sala"),
            "{}",
            wall.status
        );
    }

    #[test]
    fn editor_logic_builds_key_lock_exit_and_effect_roundtrip() {
        use crate::map::{EffectAction, ExitRequirement};
        let mut ed = floor_editor(8, 8, 1);
        ed.exit = Some((7, 7));
        ed.exit_requires = ExitRequirement::Free;
        ed.mission_key = "Llave de Prueba".to_string();
        ed.toggle_door_edge_at(2, 2, false, 0).unwrap();
        apply_selector_choices(
            &mut ed,
            SelectorPurpose::DoorLockKey { index: 0 },
            vec!["Llave de Prueba".to_string()],
        );
        assert_eq!(ed.locks.len(), 1);
        assert_eq!(ed.locks[0].item, "Llave de Prueba");
        assert_eq!((ed.locks[0].x, ed.locks[0].y, ed.locks[0].dir), (2, 2, 0));

        ed.furniture.push(EditorFurniture {
            x: 3,
            y: 3,
            name: "Cofre".to_string(),
            symbol: 'C',
            blocks_movement: true,
            blocks_vision: false,
        });
        assert!(ed.select_placed(SelectionKind::Furniture, 0, 3, 3));
        assign_key_to_selected_furniture(&mut ed).expect("llave en mueble");
        assert!(
            ed.treasures
                .iter()
                .any(|t| t.room == 1 && t.label == "Llave de Prueba")
        );

        ed.monsters.push(EditorMonster {
            x: 4,
            y: 4,
            race: "Orc".to_string(),
        });
        assert!(ed.select_placed(SelectionKind::Monster, 0, 4, 4));
        assign_key_to_selected_enemy(&mut ed).expect("llave en enemigo");
        assert!(ed.effects.iter().any(|effect| {
            effect.trigger == EffectTrigger::Kill
                && effect
                    .actions
                    .iter()
                    .any(|a| matches!(a, EffectAction::GiveKey(k) if k == "Llave de Prueba"))
        }));

        apply_objective_template(&mut ed, 1);
        assert_eq!(
            ed.exit_requires,
            ExitRequirement::Item("Llave de Prueba".to_string())
        );
        assert!(ed.mission_objective.contains("objeto de misión"));

        let text = ed.render_map().expect("render lógica");
        assert!(text.contains("[LOCK]\n2, 2, E, Llave de Prueba"), "{text}");
        assert!(
            text.contains("[EXIT]\n7, 7, requiere=objeto:Llave de Prueba"),
            "{text}"
        );
        let map = crate::map::Map::parse(&text).expect("parse lógica");
        assert_eq!(map.locks.len(), 1);
        assert_eq!(map.locks[0].item, "Llave de Prueba");
        assert_eq!(
            map.exit_requires,
            ExitRequirement::Item("Llave de Prueba".to_string())
        );
        let warnings = crate::map::validate_progression(&map);
        assert!(
            !warnings.iter().any(|w| w.contains("Llave de Prueba")),
            "la llave se obtiene y abre la cerradura: {warnings:?}"
        );

        // La cerradura se puede quitar desde el selector.
        apply_selector_choices(
            &mut ed,
            SelectorPurpose::DoorLockKey { index: 0 },
            vec![String::new()],
        );
        assert!(ed.locks.is_empty());
    }

    #[test]
    fn editor_line_cut_splits_tile_into_top_and_bottom_halves() {
        let mut ed = EditorState::new();
        ed.width = 5;
        ed.height = 8;
        ed.tiles = vec![Tile::Floor; 40];
        ed.room_ids = vec![vec![1; 5]; 8];
        ed.room_tiles.push(crate::map::RoomTile {
            room: 1,
            image: "Dun_CHURCH".to_string(),
            kind: crate::map::RoomTileKind::Normal,
            x: 0,
            y: 0,
            w: 5,
            h: 8,
            rotation: 0,
            doors: Vec::new(),
        });
        // Línea horizontal completa por la fila 5: arriba (filas 0..4) es la
        // iglesia; abajo (5..7) pasa a sala nueva.
        let new_room = ed.split_room_tile_rect(0, 5, 4, 5).expect("corte en línea");
        assert_ne!(new_room, 1);
        assert_eq!(ed.room_id_at(0, 0), 1);
        assert_eq!(ed.room_id_at(4, 4), 1);
        assert_eq!(ed.room_id_at(0, 5), new_room);
        assert_eq!(ed.room_id_at(4, 7), new_room);
    }

    #[test]
    fn editor_layers_and_zoom_state_toggle() {
        let mut ed = EditorState::new();
        assert!(ed.layers.terrain && ed.layers.diagnostics && !ed.layers.footprints);
        for index in 0..11 {
            let before = layer_enabled(&ed, index);
            toggle_layer(&mut ed, index);
            assert_eq!(layer_enabled(&ed, index), !before, "capa {index}");
        }
        assert_eq!(first_coordinate("Mueble 'Mesa' en (4, 2)."), Some((4, 2)));
        assert_eq!(
            first_coordinate("Añade una puerta de borde en (3, 1), borde E."),
            Some((3, 1))
        );
        assert_eq!(first_coordinate("Sin coordenadas."), None);
    }

    #[test]
    fn editor_mission_metadata_roundtrips_title_description_objective_notes() {
        let mut ed = floor_editor(8, 8, 1);
        ed.mission_title = "La Cripta Perdida".to_string();
        ed.mission_description = "Línea uno.\nLínea dos.".to_string();
        ed.mission_objective = "Escapa con el tesoro.".to_string();
        ed.mission_notes = "Nota A: trampa en la sala 1.\nNota B: jefe final.".to_string();
        let text = ed.render_map().expect("render misión");
        assert!(text.starts_with("# Misión - La Cripta Perdida"), "{text}");
        assert!(text.contains("[MISSION]\nLínea uno.\nLínea dos."), "{text}");
        assert!(
            text.contains("[OBJECTIVE]\nEscapa con el tesoro."),
            "{text}"
        );
        assert!(
            text.contains("[NOTES]\nNota A: trampa en la sala 1.\nNota B: jefe final."),
            "{text}"
        );
        let map = crate::map::Map::parse(&text).expect("parse misión");
        assert_eq!(map.intro.as_deref(), Some("Línea uno.\nLínea dos."));
        assert_eq!(map.objective.as_deref(), Some("Escapa con el tesoro."));
        assert_eq!(
            map.notes.as_deref(),
            Some("Nota A: trampa en la sala 1.\nNota B: jefe final.")
        );
        assert_eq!(
            extract_mission_title("# Misión 3 - La Guarida Orca\n", "maps/x.txt"),
            "La Guarida Orca"
        );
    }

    #[test]
    fn editor_effects_fog_panel_roundtrips() {
        let mut ed = floor_editor(8, 8, 1);
        open_effect_darkness_radius_selector(&mut ed);
        let sel = ed.selector.take().expect("selector radio niebla");
        assert_eq!(sel.options[0].value, "0");
        apply_selector_choices(&mut ed, sel.purpose, vec!["4".to_string()]);
        assert_eq!(ed.darkness_radius, Some(4));
        open_effect_darkness_scope_selector(&mut ed);
        let sel = ed.selector.take().expect("selector ámbito niebla");
        apply_selector_choices(&mut ed, sel.purpose, vec!["salas".to_string()]);
        assert_eq!(ed.darkness_scope, crate::map::DarknessScope::Rooms);

        let text = ed.render_map().expect("render niebla");
        assert!(text.contains("[DARKNESS]"), "{text}");
        assert!(text.contains("radio = 4"), "{text}");
        assert!(text.contains("ambito = salas"), "{text}");
        let map = crate::map::Map::parse(&text).expect("parse niebla");
        let dark = map.darkness.expect("reglas de niebla");
        assert_eq!(dark.vision_radius, Some(4));
        assert_eq!(dark.scope, crate::map::DarknessScope::Rooms);
        assert!(!dark.applies_at(0));
        assert!(dark.applies_at(1));
        assert!(dark.applies_at(2));

        open_effect_darkness_scope_selector(&mut ed);
        let sel = ed.selector.take().unwrap();
        apply_selector_choices(&mut ed, sel.purpose, vec!["pasillos".to_string()]);
        assert_eq!(ed.darkness_scope, crate::map::DarknessScope::Corridors);
        assert!(ed.darkness_scope != crate::map::DarknessScope::Rooms);
        let text = ed.render_map().expect("render niebla pasillos");
        assert!(text.contains("ambito = pasillos"), "{text}");
        let dark = crate::map::Map::parse(&text)
            .expect("parse niebla pasillos")
            .darkness
            .expect("reglas");
        assert!(dark.applies_at(0));
        assert!(!dark.applies_at(1));

        // Quitar la niebla con radio 0.
        open_effect_darkness_radius_selector(&mut ed);
        let sel = ed.selector.take().unwrap();
        apply_selector_choices(&mut ed, sel.purpose, vec!["0".to_string()]);
        assert_eq!(ed.darkness_radius, None);
        assert!(!ed.render_map().unwrap().contains("[DARKNESS]"));
    }

    #[test]
    fn editor_loads_any_saved_mission_and_roundtrips_render() {
        let files = EditorState::mission_files();
        assert!(files.iter().any(|f| f == "maps/base/mision01.txt"));
        assert!(files.iter().any(|f| f == "maps/congelado/mision01.txt"));
        assert!(
            !files.iter().any(|f| f.contains("/templates/")),
            "las plantillas no son misiones"
        );
        for path in &files {
            let original = crate::map::Map::load(path)
                .unwrap_or_else(|e| panic!("{path}: mapa original inválido: {e}"));
            let mut ed = EditorState::new();
            ed.load_map(path)
                .unwrap_or_else(|e| panic!("{path}: no se pudo cargar en el editor: {e}"));
            assert_eq!(
                (ed.width, ed.height),
                (original.width, original.height),
                "{path}"
            );
            assert_eq!(
                ed.heroes.len(),
                original.hero_spawns.len(),
                "{path}: héroes"
            );
            let text = ed
                .render_map()
                .unwrap_or_else(|e| panic!("{path}: render: {e}"));
            let roundtrip = crate::map::Map::parse_with_base(&text, path)
                .unwrap_or_else(|e| panic!("{path}: render inválido: {e}"));
            assert_eq!(roundtrip.width, original.width, "{path}");
            assert_eq!(roundtrip.height, original.height, "{path}");
            assert_eq!(
                roundtrip.entity_placements.len(),
                original.entity_placements.len(),
                "{path}: entidades"
            );
            assert_eq!(
                roundtrip.furniture.len(),
                original.furniture.len(),
                "{path}: muebles"
            );
            assert_eq!(
                roundtrip.doors.len(),
                original.doors.len(),
                "{path}: puertas"
            );
            assert_eq!(
                roundtrip.effects.len(),
                original.effects.len(),
                "{path}: efectos"
            );
            assert_eq!(
                roundtrip.room_tiles.len(),
                original.room_tiles.len(),
                "{path}: losetas"
            );
            assert_eq!(roundtrip.room_ids, original.room_ids, "{path}: salas");
            assert_eq!(roundtrip.wandering, original.wandering, "{path}: errantes");
            assert_eq!(roundtrip.exit, original.exit, "{path}: salida");
            assert_eq!(
                roundtrip.exit_requires, original.exit_requires,
                "{path}: requisito salida"
            );
            assert_eq!(roundtrip.entries, original.entries, "{path}: entradas");
        }
    }

    #[test]
    fn editor_load_preserves_base_campaign_metadata_and_entities() {
        let path = "maps/base/mision02.txt";
        let original = crate::map::Map::load(path).unwrap();
        let mut ed = EditorState::new();
        ed.load_map(path).unwrap();
        assert_eq!(ed.kind, EditorKind::Campaign);
        assert_eq!(ed.name, "base");
        assert_eq!(ed.mission_slot, 2);
        assert!(
            !ed.campaign_meta_owned,
            "una campaña oficial sin campana.txt no debe crearlo al guardar"
        );
        assert!(ed.use_base, "la misión usa [BASE]");
        assert_eq!(ed.target_path().unwrap(), path);
        let text = ed.render_map().unwrap();
        let got = crate::map::Map::parse_with_base(&text, path).unwrap();
        assert_eq!(got.objective, original.objective);
        assert_eq!(got.intro, original.intro);
        assert_eq!(
            got.special_treasures.len(),
            original.special_treasures.len()
        );
        assert_eq!(ed.treasures.len(), original.special_treasures.len());
        assert_eq!(
            got.entity_placements.len(),
            original.entity_placements.len()
        );
        assert!(
            got.entity_placements
                .iter()
                .any(|p| p.entity.is_ally() && p.entity.identity.name.contains("Ragnar")),
            "el aliado Sir Ragnar y sus opciones deben conservarse"
        );
        assert!(text.contains("Ally, 6, 12, 14"), "{text}");
        assert!(
            got.furniture
                .iter()
                .any(|f| f.trap.as_ref().is_some_and(|t| t.name.contains("Aguja"))),
            "la trampa del cofre debe conservarse"
        );
        assert!(
            text.contains("[BASE]\nmaps/templates/board.txt"),
            "la ruta [BASE] debe quedar normalizada respecto al proyecto: {text}"
        );
        // Aunque el juego se lance desde otro directorio de trabajo, la
        // plantilla normalizada se resuelve y la validación de guardado pasa.
        let map = crate::map::Map::parse_with_base(&text, "/tmp/otro/maps/base/mision02.txt")
            .expect("parse con ruta fuera del proyecto");
        assert_eq!(map.width, original.width);
        assert!(project_write_path("maps/x.txt").is_absolute());
    }
    #[test]
    fn editor_preserva_secciones_extra_y_trampas_especiales() {
        let text = "# Misión - Prueba\n\
[MISSION]\n\
Prueba.\n\
[TILES]\n\
########\n\
#111111#\n\
########\n\
[ENTITIES]\n\
Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
Wandering, Goblin\n\
[TRAPS]\n\
2, 1, desliz, 5, 1, indetectable\n\
[DISGUISE]\n\
[REPUTATION]\n\
2\n\
[WATER]\n\
inmersion = total\n\
respiracion = magica\n\
[BLACK_MARKET]\n\
[DARKNESS]\n\
radio = 3\n\
ataque = 2,1\n";
        let path = std::env::temp_dir().join(format!(
            "rolegame_editor_preserva_{}.txt",
            std::process::id()
        ));
        std::fs::write(&path, text).unwrap();
        let mut ed = EditorState::new();
        ed.load_map(path.to_string_lossy().as_ref()).unwrap();
        let rendered = ed.render_map().expect("render conservando secciones");
        for needle in [
            "[DISGUISE]",
            "[REPUTATION]",
            "2",
            "[WATER]",
            "inmersion = total",
            "[BLACK_MARKET]",
            "[DARKNESS]",
            "radio = 3",
            "2, 1, desliz, 5, 1, indetectable",
        ] {
            assert!(
                rendered.contains(needle),
                "falta {needle} en el mapa guardado:\n{rendered}"
            );
        }
        let map = crate::map::Map::parse(&rendered).expect("parse del render");
        assert!(map.disguise);
        assert_eq!(map.reputation, 2);
        assert!(map.water.is_some());
        assert!(map.black_market);
        assert!(map.darkness.is_some());
        assert!(map.undetectable_traps.contains(&(2, 1)));
        assert!(
            map.slide_tiles
                .iter()
                .any(|s| (s.from_x, s.from_y, s.to_x, s.to_y) == (2, 1, 5, 1))
        );
        let _ = std::fs::remove_file(path);
    }
    #[test]
    fn editor_splits_a_room_tile_into_multiple_room_ids_keeping_art() {
        let mut ed = EditorState::new();
        ed.load_common_board().expect("tablero común");
        let idx = crate::map::room_tile::ROOM_TILE_IMAGES
            .iter()
            .position(|(n, _)| *n == "Battle_room")
            .unwrap();
        ed.room_tile_choice = Some(idx);
        ed.rotation = 0;
        ed.place_room_tile_at(2, 2).expect("loseta en sala 1");
        ed.heroes.push(EditorHero {
            x: 2,
            y: 2,
            class: "Barbarian".to_string(),
        });
        let original_tile = ed.room_tiles[0].clone();
        assert_eq!(ed.room_id_at(2, 2), 1);
        assert_eq!(ed.room_id_at(2, 4), 1);

        // Arrastra la mitad inferior de la loseta 4x4 (filas 4 y 5) a otra sala.
        let new_room = ed.split_room_tile_rect(2, 4, 5, 5).expect("dividir loseta");
        assert!(new_room > 0 && new_room != 1);
        assert_eq!(ed.room_id_at(2, 2), 1, "la mitad superior conserva su ID");
        assert_eq!(ed.room_id_at(5, 3), 1);
        assert_eq!(ed.room_id_at(2, 4), new_room, "la mitad inferior es nueva");
        assert_eq!(ed.room_id_at(5, 5), new_room);
        assert_eq!(ed.room_tiles.len(), 1, "sigue habiendo una sola loseta");
        let tile = &ed.room_tiles[0];
        assert_eq!(
            (
                tile.image.as_str(),
                tile.x,
                tile.y,
                tile.w,
                tile.h,
                tile.room
            ),
            (
                original_tile.image.as_str(),
                original_tile.x,
                original_tile.y,
                original_tile.w,
                original_tile.h,
                original_tile.room
            )
        );

        let text = ed.render_map().expect("render con loseta dividida");
        assert!(text.contains("[ROOM_TILES]"), "{text}");
        assert!(text.contains("1, Battle_room"), "{text}");
        assert_eq!(text.matches("Battle_room").count(), 1, "{text}");
        let map =
            crate::map::Map::parse_with_base(&text, "maps/test_split_tile.txt").expect("parse");
        assert_eq!(
            map.room_tile_for(1).map(|t| t.image.as_str()),
            Some("Battle_room")
        );
        assert_eq!(
            map.room_tile_for(new_room).map(|t| t.image.as_str()),
            Some("Battle_room"),
            "la sala nueva comparte la misma loseta visual"
        );
        assert_eq!(map.room_id_at(2, 2), 1);
        assert_eq!(map.room_id_at(2, 4), new_room);
        assert_eq!(
            map.room_tile_at_cell(2, 2).map(|t| (t.x, t.y, t.w, t.h)),
            map.room_tile_at_cell(2, 4).map(|t| (t.x, t.y, t.w, t.h))
        );
        assert!(
            map.edge_blocked(2, 3, 2, 4),
            "entre salas distintas hay muro de borde"
        );

        // La misma loseta se puede dividir a pasillo (sala 0): el arte se
        // conserva y no hay muro de borde entre pasillos contiguos.
        let mut corredor = EditorState::new();
        corredor.load_common_board().expect("tablero común");
        let idx = crate::map::room_tile::ROOM_TILE_IMAGES
            .iter()
            .position(|(n, _)| *n == "Battle_room")
            .unwrap();
        corredor.room_tile_choice = Some(idx);
        corredor.room_tile_folder = None;
        corredor.rotation = 0;
        corredor.heroes.push(EditorHero {
            x: 2,
            y: 2,
            class: "Barbarian".to_string(),
        });
        corredor.place_room_tile_at(2, 2).expect("loseta en sala 1");
        assert_eq!(corredor.room_id_at(2, 2), 1);
        let target = corredor
            .split_room_tile_rect_to_corridor(2, 4, 5, 5)
            .expect("zona a pasillo");
        assert_eq!(target, 0);
        assert_eq!(corredor.room_id_at(2, 2), 1, "interior sigue siendo sala");
        assert_eq!(corredor.room_id_at(2, 4), 0, "exterior ahora es pasillo");
        assert_eq!(corredor.room_id_at(5, 5), 0);
        assert_eq!(corredor.room_tiles.len(), 1, "se mantiene la loseta visual");
        let text = corredor
            .render_map()
            .expect("render con zona de pasillo en loseta");
        let map = crate::map::Map::parse_with_base(&text, "maps/test_corridor_tile.txt")
            .expect("parse zona de pasillo");
        assert!(
            map.edge_blocked(2, 3, 2, 4),
            "sala 1 contra pasillo exterior"
        );
        assert!(
            !map.edge_blocked(2, 4, 3, 4) && !map.edge_blocked(2, 4, 2, 5),
            "los pasillos exteriores quedan conectados sin puerta"
        );

        // No se puede vaciar una sala existente por completo.
        let mut all = EditorState::new();
        all.width = 5;
        all.height = 5;
        all.tiles = vec![Tile::Floor; 25];
        all.room_ids = vec![vec![1; 5]; 5];
        all.room_tiles.push(crate::map::RoomTile {
            room: 1,
            image: "Church_room".to_string(),
            kind: crate::map::RoomTileKind::Normal,
            x: 0,
            y: 0,
            w: 5,
            h: 5,
            rotation: 0,
            doors: Vec::new(),
        });
        assert!(all.split_room_tile_rect(0, 0, 4, 4).is_err());
    }
    #[test]
    fn editor_places_double_doors_tunnels_and_trapdoors_roundtrip() {
        let mut ed = floor_editor(10, 10, 1);
        ed.brush = Brush::DoubleDoor;
        ed.rotation = 90;
        ed.toggle_double_door_at(2, 2, ed.rotation).unwrap();
        assert_eq!(ed.doors.len(), 2, "la puerta doble ocupa dos casillas");
        assert!(ed.doors.iter().all(|d| d.double && !d.secret));
        assert_eq!(
            ed.doors
                .iter()
                .map(|d| (d.x, d.y, d.dir))
                .collect::<Vec<_>>(),
            vec![(2, 2, 1), (3, 2, 1)]
        );

        ed.brush = Brush::IceTunnel;
        ed.place_link_at(1, 2);
        assert_eq!(ed.tunnels.len(), 0);
        ed.place_link_at(5, 6);
        assert_eq!(ed.tunnels.len(), 1);
        ed.brush = Brush::Trapdoor;
        ed.place_link_at(2, 3);
        ed.place_link_at(6, 7);
        assert_eq!(ed.trapdoors.len(), 1);

        let text = ed.render_map().expect("render puertas y enlaces");
        assert!(
            text.contains("[DOORS]\n2, 2, S, doble\n3, 2, S, doble"),
            "{text}"
        );
        assert!(text.contains("[TUNNEL]\n1, 2, 5, 6"), "{text}");
        assert!(text.contains("[TRAPDOOR]\n2, 3, 6, 7"), "{text}");
        let map = crate::map::Map::parse(&text).expect("parse puertas y enlaces");
        assert_eq!(
            map.doors
                .iter()
                .filter(|d| d.double)
                .map(|d| (d.x, d.y, d.dir))
                .collect::<Vec<_>>(),
            vec![(2, 2, 1), (3, 2, 1)]
        );
        assert_eq!(map.tunnels.len(), 1);
        assert_eq!(
            (
                map.tunnels[0].ax,
                map.tunnels[0].ay,
                map.tunnels[0].bx,
                map.tunnels[0].by
            ),
            (1, 2, 5, 6)
        );
        assert_eq!(map.trapdoors.len(), 1);

        // Clic en un extremo existente quita el enlace y se puede deshacer.
        ed.brush = Brush::IceTunnel;
        ed.place_link_at(5, 6);
        assert!(ed.tunnels.is_empty());
        ed.undo();
        assert_eq!(ed.tunnels.len(), 1);
        assert_eq!(ed.trapdoors.len(), 1);
    }

    #[test]
    fn effect_editor_adds_varios_and_deletes_effects() {
        let mut ed = floor_editor(8, 8, 1);
        add_mission_effect(&mut ed);
        assert_eq!(ed.effects.len(), 1);
        assert_eq!(ed.effects[0].id, "efecto_1");
        assert_eq!(ed.effect_index, 0);
        assert_eq!(ed.effects[0].trigger, EffectTrigger::SearchTreasure);
        assert!(effect_card_summary(&ed.effects[0]).contains("sin sala"));

        open_effect_multi_add_selector(&mut ed);
        let multi = ed.selector.take().expect("selector de varios efectos");
        assert!(multi.multi);
        assert!(multi.options.len() >= 4);
        apply_selector_choices(
            &mut ed,
            multi.purpose,
            vec!["aviso_inicio".to_string(), "llave_tesoro".to_string()],
        );
        assert_eq!(ed.effects.len(), 3);
        assert!(
            ed.effects
                .iter()
                .any(|effect| effect.trigger == EffectTrigger::Start && effect.room.is_none())
        );
        assert!(ed.effects.iter().any(|effect| {
            effect.trigger == EffectTrigger::SearchTreasure
                && effect
                    .actions
                    .iter()
                    .any(|action| matches!(action, EffectAction::GiveKey(_)))
        }));

        let before = ed.effects.len();
        delete_selected_effect(&mut ed);
        assert_eq!(ed.effects.len(), before - 1);
        assert!(ed.effect_index < ed.effects.len());
    }

    #[test]
    fn effect_editor_changes_trigger_room_repeat_and_objective() {
        let mut ed = floor_editor(8, 8, 1);
        add_mission_effect(&mut ed);

        open_effect_trigger_selector(&mut ed, 0);
        let sel = ed.selector.take().expect("selector de trigger");
        assert_eq!(sel.options.len(), 10);
        apply_selector_choices(&mut ed, sel.purpose, vec!["entrar_sala".to_string()]);
        assert_eq!(ed.effects[0].trigger, EffectTrigger::EnterRoom);

        open_effect_room_selector(&mut ed, 0);
        let sel = ed.selector.take().expect("selector de sala");
        assert_eq!(sel.options[0].label, "Ninguna (cualquier sala / pasillo)");
        assert_eq!(sel.options[0].value, "");
        apply_selector_choices(&mut ed, sel.purpose, vec!["3".to_string()]);
        assert_eq!(ed.effects[0].room, Some(3));
        apply_selector_choices(
            &mut ed,
            SelectorPurpose::EffectRoom { index: 0 },
            vec![String::new()],
        );
        assert_eq!(ed.effects[0].room, None);

        // Cambiar a un disparador sin sala limpia la sala y no abre selector.
        open_effect_trigger_selector(&mut ed, 0);
        let sel = ed.selector.take().unwrap();
        apply_selector_choices(&mut ed, sel.purpose, vec!["inicio".to_string()]);
        assert_eq!(ed.effects[0].trigger, EffectTrigger::Start);
        assert_eq!(ed.effects[0].room, None);
        open_effect_room_selector(&mut ed, 0);
        assert!(ed.selector.is_none());
        assert!(ed.status.contains("no admite sala"), "{}", ed.status);

        // Volver a entrar_sala y asignar sala por selector.
        apply_selector_choices(
            &mut ed,
            SelectorPurpose::EffectTrigger { index: 0 },
            vec!["entrar_sala".to_string()],
        );
        apply_selector_choices(
            &mut ed,
            SelectorPurpose::EffectRoom { index: 0 },
            vec!["1".to_string()],
        );
        assert_eq!(ed.effects[0].room, Some(1));

        toggle_effect_repeat(&mut ed, 0);
        assert!(ed.effects[0].repeat);
        toggle_effect_repeat(&mut ed, 0);
        assert!(!ed.effects[0].repeat);

        assert!(
            !ed.effects[0]
                .actions
                .iter()
                .any(|action| matches!(action, EffectAction::MarkObjective))
        );
        toggle_effect_objective(&mut ed, 0);
        assert!(
            ed.effects[0]
                .actions
                .iter()
                .any(|action| matches!(action, EffectAction::MarkObjective))
        );
        toggle_effect_objective(&mut ed, 0);
        assert!(
            !ed.effects[0]
                .actions
                .iter()
                .any(|action| matches!(action, EffectAction::MarkObjective))
        );
    }

    #[test]
    fn effect_editor_configures_cell_and_near_cell_triggers() {
        let mut ed = floor_editor(8, 8, 1);
        add_mission_effect(&mut ed);

        apply_selector_choices(
            &mut ed,
            SelectorPurpose::EffectTrigger { index: 0 },
            vec!["pisar_casilla".to_string()],
        );
        assert_eq!(ed.effects[0].trigger, EffectTrigger::StepCell);
        assert_eq!(ed.effects[0].trigger_cell, Some((0, 0)));
        assert_eq!(ed.effects[0].trigger_radius, 0);

        let mut edit = EffectEdit {
            field: 4,
            cursor: 0,
            buffer: "3,2".to_string(),
            effect_index: 0,
            target_index: 0,
        };
        apply_effect_edit(&mut ed, &edit).unwrap();
        assert_eq!(ed.effects[0].trigger_cell, Some((3, 2)));
        edit.buffer = "99,99".to_string();
        assert!(apply_effect_edit(&mut ed, &edit).is_err());

        apply_selector_choices(
            &mut ed,
            SelectorPurpose::EffectTrigger { index: 0 },
            vec!["cerca_casilla".to_string()],
        );
        assert_eq!(ed.effects[0].trigger, EffectTrigger::NearCell);
        assert_eq!(ed.effects[0].trigger_cell, Some((3, 2)));
        assert_eq!(ed.effects[0].trigger_radius, 1);

        apply_effect_edit(
            &mut ed,
            &EffectEdit {
                field: 5,
                cursor: 0,
                buffer: "4".to_string(),
                effect_index: 0,
                target_index: 0,
            },
        )
        .unwrap();
        assert_eq!(ed.effects[0].trigger_radius, 4);
        assert!(
            apply_effect_edit(
                &mut ed,
                &EffectEdit {
                    field: 5,
                    cursor: 0,
                    buffer: "0".to_string(),
                    effect_index: 0,
                    target_index: 0,
                },
            )
            .is_err()
        );

        let text = ed.render_map().expect("render triggers de casilla");
        assert!(text.contains("trigger = cerca_casilla"), "{text}");
        assert!(text.contains("casilla = 3, 2"), "{text}");
        assert!(text.contains("radio = 4"), "{text}");
        let map = crate::map::Map::parse(&text).expect("parse triggers de casilla");
        assert_eq!(map.effects[0].trigger, EffectTrigger::NearCell);
        assert_eq!(map.effects[0].trigger_cell, Some((3, 2)));
        assert_eq!(map.effects[0].trigger_radius, 4);

        // Volver a un disparador sin casilla limpia los campos auxiliares.
        apply_selector_choices(
            &mut ed,
            SelectorPurpose::EffectTrigger { index: 0 },
            vec!["inicio".to_string()],
        );
        assert_eq!(ed.effects[0].trigger_cell, None);
        assert_eq!(ed.effects[0].trigger_radius, 0);
    }

    #[test]
    fn effect_cell_picker_assigns_from_map_and_validates() {
        let mut ed = floor_editor(8, 8, 1);
        add_mission_effect(&mut ed);
        apply_selector_choices(
            &mut ed,
            SelectorPurpose::EffectTrigger { index: 0 },
            vec!["pisar_casilla".to_string()],
        );
        assert_eq!(ed.effects[0].trigger_cell, Some((0, 0)));

        start_effect_cell_pick(&mut ed, 0);
        assert_eq!(
            ed.effect_cell_pick,
            Some(EffectCellPick::Trigger { effect_index: 0 })
        );
        assert!(ed.effect_edit.is_none());
        assert!(ed.status.contains("clic"));
        set_effect_cell(&mut ed, 0, 5, 4).unwrap();
        assert_eq!(ed.effects[0].trigger_cell, Some((5, 4)));
        ed.effect_cell_pick = None;
        ed.undo();
        assert_eq!(ed.effects[0].trigger_cell, Some((0, 0)));
        assert!(set_effect_cell(&mut ed, 0, 99, 99).is_err());

        // En usar_casilla se puede señalar una casilla bloqueada o muro.
        apply_selector_choices(
            &mut ed,
            SelectorPurpose::EffectTrigger { index: 0 },
            vec!["usar_casilla".to_string()],
        );
        ed.tiles[0] = Tile::Wall;
        set_effect_cell(&mut ed, 0, 0, 0).unwrap();
        assert_eq!(ed.effects[0].trigger_cell, Some((0, 0)));
    }

    #[test]
    fn effect_action_cell_picker_assigns_teleport_clear_and_door() {
        use crate::map::DoorKind;
        use crate::map::map::DoorEdge;
        let mut ed = floor_editor(8, 8, 1);
        add_mission_effect(&mut ed);
        ed.effects[0].actions = vec![
            EffectAction::Teleport { x: 1, y: 1 },
            EffectAction::ClearBlocked { x: 1, y: 1 },
            EffectAction::OpenDoor { x: 1, y: 1, dir: 0 },
        ];
        ed.doors.push(DoorEdge {
            x: 3,
            y: 2,
            dir: 0,
            open: false,
            secret: false,
            was_secret: false,
            double: false,
            kind: DoorKind::Normal,
        });

        open_effect_action_value_editor(&mut ed, 0, 0);
        assert_eq!(
            ed.effect_cell_pick,
            Some(EffectCellPick::Action {
                effect_index: 0,
                action_index: 0,
            })
        );
        set_effect_action_cell(&mut ed, 0, 0, 5, 4).unwrap();
        assert_eq!(
            ed.effects[0].actions[0],
            EffectAction::Teleport { x: 5, y: 4 }
        );
        ed.tiles[0] = Tile::Wall;
        assert!(set_effect_action_cell(&mut ed, 0, 0, 0, 0).is_err());
        set_effect_action_cell(&mut ed, 0, 1, 0, 0).unwrap();
        assert_eq!(
            ed.effects[0].actions[1],
            EffectAction::ClearBlocked { x: 0, y: 0 }
        );

        open_effect_action_value_editor(&mut ed, 0, 2);
        assert!(matches!(
            ed.effect_cell_pick,
            Some(EffectCellPick::Action {
                effect_index: 0,
                action_index: 2,
            })
        ));
        pick_effect_door_at(&mut ed, 0, 2, -1.0, -1.0, Some((3, 2))).unwrap();
        assert_eq!(
            ed.effects[0].actions[2],
            EffectAction::OpenDoor { x: 3, y: 2, dir: 0 }
        );
    }

    #[test]
    fn effect_action_reveal_room_picks_room_by_click() {
        let mut ed = floor_editor(8, 8, 1);
        add_mission_effect(&mut ed);
        ed.effects[0].actions = vec![EffectAction::RevealRoom(1)];
        for y in 0..8 {
            for x in 5..8 {
                ed.room_ids[y][x] = 2;
            }
        }
        open_effect_action_value_editor(&mut ed, 0, 0);
        assert_eq!(
            ed.effect_cell_pick,
            Some(EffectCellPick::Action {
                effect_index: 0,
                action_index: 0,
            })
        );
        // Elegir cualquier casilla de la sala 2 asigna esa sala.
        let room = ed.room_id_at(6, 3);
        set_effect_action_reveal_room(&mut ed, 0, 0, room).unwrap();
        assert_eq!(ed.effects[0].actions[0], EffectAction::RevealRoom(2));
        // Un pasillo (sala 0) no es válido.
        assert!(set_effect_action_reveal_room(&mut ed, 0, 0, 0).is_err());

        let text = ed.render_map().expect("render con revelar");
        assert!(text.contains("accion = revelar:2"), "{text}");
        let map = crate::map::Map::parse(&text).expect("parse revelar");
        assert_eq!(map.effects[0].actions[0], EffectAction::RevealRoom(2));
    }

    #[test]
    fn effect_action_passage_picks_wall_edge_and_roundtrips() {
        let mut ed = floor_editor(8, 8, 1);
        for y in 0..8 {
            for x in 5..8 {
                ed.room_ids[y][x] = 2;
            }
        }
        add_mission_effect(&mut ed);
        ed.effects[0].actions = vec![EffectAction::OpenPassage { x: 1, y: 1, dir: 0 }];
        open_effect_action_value_editor(&mut ed, 0, 0);
        assert_eq!(
            ed.effect_cell_pick,
            Some(EffectCellPick::Action {
                effect_index: 0,
                action_index: 0,
            })
        );
        // Borde E entre (4,3) y (5,3): pared entre sala 1 y sala 2.
        set_effect_action_passage(&mut ed, 0, 0, 4, 3, 0).unwrap();
        assert_eq!(
            ed.effects[0].actions[0],
            EffectAction::OpenPassage { x: 4, y: 3, dir: 0 }
        );
        // Dentro de una misma sala no es un muro válido.
        assert!(set_effect_action_passage(&mut ed, 0, 0, 1, 1, 0).is_err());

        let text = ed.render_map().expect("render con paso");
        assert!(text.contains("accion = paso:4,3,E"), "{text}");
        let map = crate::map::Map::parse(&text).expect("parse paso");
        assert_eq!(
            map.effects[0].actions[0],
            EffectAction::OpenPassage { x: 4, y: 3, dir: 0 }
        );
    }

    #[test]
    fn editor_effects_fog_can_select_map_areas() {
        let mut ed = floor_editor(8, 4, 1);
        for y in 0..4 {
            ed.room_ids[y][6] = 2;
            ed.room_ids[y][7] = 0;
        }
        ed.darkness_radius = Some(4);
        open_effect_darkness_scope_selector(&mut ed);
        let sel = ed.selector.take().unwrap();
        assert_eq!(sel.options[0].value, "mapa");
        apply_selector_choices(&mut ed, sel.purpose, vec!["mapa".to_string()]);
        assert!(ed.darkness_area_pick);

        assert!(toggle_darkness_area_at(&mut ed, 1, 1).unwrap().0);
        assert!(toggle_darkness_area_at(&mut ed, 6, 1).unwrap().0);
        assert!(toggle_darkness_area_at(&mut ed, 7, 1).unwrap().0);
        assert_eq!(ed.darkness_areas.len(), 3);
        // Segundo clic sobre la misma área: la quita.
        assert!(!toggle_darkness_area_at(&mut ed, 6, 2).unwrap().0);
        assert_eq!(ed.darkness_areas.len(), 2);

        let text = ed.render_map().expect("render niebla por áreas");
        assert!(text.contains("radio = 4"), "{text}");
        assert!(text.contains("zonas = "), "{text}");
        let map = crate::map::Map::parse(&text).expect("parse niebla por áreas");
        let dark = map.darkness.as_ref().expect("reglas de niebla");
        assert_eq!(dark.areas.len(), 2);
        assert!(dark.applies_at_cell(&map, 1, 1), "sala 1 seleccionada");
        assert!(dark.applies_at_cell(&map, 7, 1), "pasillo seleccionado");
        assert!(!dark.applies_at_cell(&map, 6, 1), "sala 2 no seleccionada");
    }

    #[test]
    fn effect_editor_edits_fields_and_adds_or_removes_conditions_and_actions() {
        let mut ed = floor_editor(8, 8, 1);
        add_mission_effect(&mut ed);

        apply_effect_edit(
            &mut ed,
            &EffectEdit {
                field: 0,
                cursor: 0,
                buffer: "mi_efecto".to_string(),
                effect_index: 0,
                target_index: 0,
            },
        )
        .unwrap();
        assert_eq!(ed.effects[0].id, "mi_efecto");
        assert!(
            apply_effect_edit(
                &mut ed,
                &EffectEdit {
                    field: 0,
                    cursor: 0,
                    buffer: "   ".to_string(),
                    effect_index: 0,
                    target_index: 0,
                },
            )
            .is_err()
        );

        apply_effect_edit(
            &mut ed,
            &EffectEdit {
                field: 1,
                cursor: 0,
                buffer: "Hola, misión.".to_string(),
                effect_index: 0,
                target_index: 0,
            },
        )
        .unwrap();
        assert_eq!(
            ed.effects[0].actions[0],
            EffectAction::Message("Hola, misión.".to_string())
        );

        // Añadir condición con valor tipo bandera, personalizándolo.
        open_effect_condition_add_selector(&mut ed, 0);
        let sel = ed.selector.take().expect("selector de condición");
        assert_eq!(sel.options.len(), 10);
        apply_selector_choices(&mut ed, sel.purpose, vec!["flag".to_string()]);
        assert_eq!(
            ed.effects[0].requires[0],
            EffectCondition::HasFlag("flag_mision".to_string())
        );
        let value_sel = ed.selector.take().expect("selector de valor de bandera");
        apply_selector_choices(
            &mut ed,
            value_sel.purpose,
            vec![EFFECT_CUSTOM_VALUE.to_string()],
        );
        let mut edit = ed
            .effect_edit
            .take()
            .expect("edición de valor de condición");
        assert_eq!(edit.field, 2);
        edit.buffer = "flag_especial".to_string();
        apply_effect_edit(&mut ed, &edit).unwrap();
        assert_eq!(
            ed.effects[0].requires[0],
            EffectCondition::HasFlag("flag_especial".to_string())
        );

        // Condición sin valor: se añade directamente.
        open_effect_condition_add_selector(&mut ed, 0);
        let sel = ed.selector.take().unwrap();
        apply_selector_choices(&mut ed, sel.purpose, vec!["objetivo".to_string()]);
        assert_eq!(
            ed.effects[0].requires.last(),
            Some(&EffectCondition::ObjectiveMet)
        );
        assert!(ed.selector.is_none());

        // Condición numérica: se edita con texto.
        open_effect_condition_add_selector(&mut ed, 0);
        let sel = ed.selector.take().unwrap();
        apply_selector_choices(&mut ed, sel.purpose, vec!["oro".to_string()]);
        let mut edit = ed.effect_edit.take().expect("edición de oro");
        assert_eq!(edit.field, 2);
        edit.buffer = "75".to_string();
        apply_effect_edit(&mut ed, &edit).unwrap();
        assert_eq!(
            ed.effects[0].requires.last(),
            Some(&EffectCondition::Gold(75))
        );
        assert!(
            apply_effect_edit(
                &mut ed,
                &EffectEdit {
                    field: 2,
                    cursor: 0,
                    buffer: "no_es_numero".to_string(),
                    effect_index: 0,
                    target_index: 2,
                },
            )
            .is_err()
        );

        let req_len = ed.effects[0].requires.len();
        remove_effect_condition(&mut ed, 0, 1);
        assert_eq!(ed.effects[0].requires.len(), req_len - 1);
        assert!(
            !ed.effects[0]
                .requires
                .iter()
                .any(|condition| matches!(condition, EffectCondition::ObjectiveMet))
        );

        // Añadir acción con valor tipo bandera.
        open_effect_action_add_selector(&mut ed, 0);
        let sel = ed.selector.take().expect("selector de acción");
        assert_eq!(sel.options.len(), 21);
        apply_selector_choices(&mut ed, sel.purpose, vec!["flag".to_string()]);
        let value_sel = ed.selector.take().expect("selector de valor de acción");
        apply_selector_choices(
            &mut ed,
            value_sel.purpose,
            vec![EFFECT_CUSTOM_VALUE.to_string()],
        );
        let mut edit = ed.effect_edit.take().expect("edición de valor de acción");
        assert_eq!(edit.field, 3);
        edit.buffer = "accion_flag".to_string();
        apply_effect_edit(&mut ed, &edit).unwrap();
        assert_eq!(
            ed.effects[0].actions.last(),
            Some(&EffectAction::SetFlag("accion_flag".to_string()))
        );

        // Acción sin valor: se añade directamente.
        open_effect_action_add_selector(&mut ed, 0);
        let sel = ed.selector.take().unwrap();
        apply_selector_choices(&mut ed, sel.purpose, vec!["objetivo".to_string()]);
        assert_eq!(
            ed.effects[0].actions.last(),
            Some(&EffectAction::MarkObjective)
        );
        assert!(ed.selector.is_none());

        // Acción numérica y edición de mensaje existente.
        open_effect_action_add_selector(&mut ed, 0);
        let sel = ed.selector.take().unwrap();
        apply_selector_choices(&mut ed, sel.purpose, vec!["oro".to_string()]);
        let mut edit = ed.effect_edit.take().expect("edición de oro de acción");
        edit.buffer = "125".to_string();
        apply_effect_edit(&mut ed, &edit).unwrap();
        assert_eq!(
            ed.effects[0].actions.last(),
            Some(&EffectAction::GiveGold(125))
        );

        apply_effect_edit(
            &mut ed,
            &EffectEdit {
                field: 3,
                cursor: 0,
                buffer: "Mensaje editado".to_string(),
                effect_index: 0,
                target_index: 0,
            },
        )
        .unwrap();
        assert_eq!(
            ed.effects[0].actions[0],
            EffectAction::Message("Mensaje editado".to_string())
        );

        let act_len = ed.effects[0].actions.len();
        remove_effect_action(&mut ed, 0, 1);
        assert_eq!(ed.effects[0].actions.len(), act_len - 1);
        assert!(
            !ed.effects[0]
                .actions
                .iter()
                .any(|action| matches!(action, EffectAction::SetFlag(_)))
        );
    }

    #[test]
    fn effect_edit_cursor_inserts_moves_and_deletes_with_unicode() {
        let mut edit = EffectEdit {
            field: 3,
            buffer: "Hóla".to_string(),
            cursor: 2,
            effect_index: 0,
            target_index: 0,
        };
        effect_edit_insert_char(&mut edit, '!', 200);
        assert_eq!(edit.buffer, "Hó!la");
        assert_eq!(edit.cursor, 3);
        effect_edit_backspace(&mut edit);
        assert_eq!(edit.buffer, "Hóla");
        assert_eq!(edit.cursor, 2);
        effect_edit_delete_forward(&mut edit);
        assert_eq!(edit.buffer, "Hóa");
        assert_eq!(edit.cursor, 2);
        edit.cursor = 0;
        effect_edit_backspace(&mut edit);
        assert_eq!(edit.buffer, "Hóa", "Retroceso al inicio no borra nada");
        assert_eq!(effect_edit_display_with_cursor(&edit.buffer, 1), "H_óa");
        // Límite de caracteres respetado al insertar.
        edit.cursor = edit.buffer.chars().count();
        let limit = edit.buffer.chars().count();
        effect_edit_insert_char(&mut edit, 'x', limit);
        assert_eq!(edit.buffer, "Hóa");
        // Los mensajes admiten textos largos (no 200 caracteres).
        assert!(effect_edit_char_limit(3) >= 2000);
        assert!(effect_edit_char_limit(2) >= 2000);
    }

    #[test]
    fn effect_editor_visible_text_edit_saves_or_deletes_action() {
        let mut ed = floor_editor(8, 8, 1);
        add_mission_effect(&mut ed);
        ed.effects[0]
            .actions
            .push(EffectAction::Message("Viejo texto".to_string()));
        open_effect_action_value_editor(&mut ed, 0, 1);
        let mut edit = ed.effect_edit.take().expect("edición del mensaje");
        assert_eq!(edit.field, 3);
        assert_eq!(edit.buffer, "Viejo texto");
        edit.buffer = "Texto nuevo mostrado como modal".to_string();
        commit_effect_edit(&mut ed, edit);
        assert!(ed.effect_edit.is_none());
        assert_eq!(
            ed.effects[0].actions[1],
            EffectAction::Message("Texto nuevo mostrado como modal".to_string())
        );

        // Desde la edición también se puede eliminar la acción directamente.
        open_effect_action_value_editor(&mut ed, 0, 1);
        assert!(ed.effect_edit.is_some());
        let before = ed.effects[0].actions.len();
        remove_effect_action(&mut ed, 0, 1);
        ed.effect_edit = None;
        assert_eq!(ed.effects[0].actions.len(), before - 1);
        assert!(
            !ed.effects[0].actions.iter().any(
                |action| matches!(action, EffectAction::Message(text) if text.contains("modal"))
            )
        );
    }

    #[test]
    fn effect_editor_spawn_places_multiple_types_and_counts_on_map() {
        let mut ed = floor_editor(8, 8, 1);
        add_mission_effect(&mut ed);
        open_effect_action_add_selector(&mut ed, 0);
        let sel = ed.selector.take().expect("selector de acciones");
        apply_selector_choices(&mut ed, sel.purpose, vec!["spawn".to_string()]);
        assert!(
            ed.spawn_edit.is_some(),
            "debe abrir el editor de invocación"
        );
        assert_eq!(ed.effects[0].actions.len(), 1);

        open_spawn_count_selector(&mut ed);
        let sel = ed.selector.take().expect("selector de cantidad");
        assert_eq!(sel.options.len(), SPAWN_EDIT_MAX as usize);
        apply_selector_choices(&mut ed, sel.purpose, vec!["2".to_string()]);
        assert_eq!(ed.spawn_edit.as_ref().unwrap().groups[0].count, 2);

        open_spawn_race_selector(&mut ed);
        let sel = ed.selector.take().expect("selector de monstruo");
        apply_selector_choices(&mut ed, sel.purpose, vec!["Orc".to_string()]);
        assert_eq!(ed.spawn_edit.as_ref().unwrap().groups[0].race, "Orc");

        // Añadir un segundo tipo con su propia cantidad.
        open_spawn_add_race_selector(&mut ed);
        let sel = ed.selector.take().expect("selector de tipo extra");
        apply_selector_choices(&mut ed, sel.purpose, vec!["Zombie".to_string()]);
        assert_eq!(ed.spawn_edit.as_ref().unwrap().groups.len(), 2);
        assert_eq!(ed.spawn_edit.as_ref().unwrap().active_group, 1);
        assert_eq!(ed.spawn_edit.as_ref().unwrap().groups[1].race, "Zombie");
        adjust_spawn_count(&mut ed, 1);
        assert_eq!(ed.spawn_edit.as_ref().unwrap().groups[1].count, 2);

        // Volver al primer tipo y colocar 2 Orcos.
        ed.spawn_edit.as_mut().unwrap().active_group = 0;
        place_spawn_at(&mut ed, 2, 2);
        assert_eq!(ed.spawn_edit.as_ref().unwrap().placements.len(), 1);

        // Un muro no se puede usar como casilla de invocación.
        let wall_idx = ed.idx(3, 2).unwrap();
        ed.tiles[wall_idx] = Tile::Wall;
        place_spawn_at(&mut ed, 3, 2);
        assert_eq!(ed.spawn_edit.as_ref().unwrap().placements.len(), 1);
        ed.tiles[wall_idx] = Tile::Floor;

        place_spawn_at(&mut ed, 3, 2);
        // Al completar Orcos pasa automáticamente a Zombie.
        assert_eq!(ed.spawn_edit.as_ref().unwrap().active_group, 1);
        place_spawn_at(&mut ed, 4, 2);
        place_spawn_at(&mut ed, 5, 2);
        assert_eq!(ed.spawn_edit.as_ref().unwrap().placements.len(), 4);

        // Al completar todos los tipos, otro clic no añade más.
        place_spawn_at(&mut ed, 6, 2);
        assert_eq!(ed.spawn_edit.as_ref().unwrap().placements.len(), 4);

        assert!(commit_spawn_edit(&mut ed));
        assert!(ed.spawn_edit.is_none());
        assert_eq!(ed.effects[0].actions.len(), 5);
        assert_eq!(
            &ed.effects[0].actions[1..],
            &[
                EffectAction::Spawn {
                    race: "Orc".to_string(),
                    x: 2,
                    y: 2,
                    room: 1,
                },
                EffectAction::Spawn {
                    race: "Orc".to_string(),
                    x: 3,
                    y: 2,
                    room: 1,
                },
                EffectAction::Spawn {
                    race: "Zombie".to_string(),
                    x: 4,
                    y: 2,
                    room: 1,
                },
                EffectAction::Spawn {
                    race: "Zombie".to_string(),
                    x: 5,
                    y: 2,
                    room: 1,
                },
            ]
        );

        let text = ed.render_map().expect("render con invocaciones");
        assert!(text.contains("accion = spawn:Orc,2,2,1"), "{text}");
        assert!(text.contains("accion = spawn:Orc,3,2,1"), "{text}");
        assert!(text.contains("accion = spawn:Zombie,4,2,1"), "{text}");
        assert!(text.contains("accion = spawn:Zombie,5,2,1"), "{text}");
        let map = crate::map::Map::parse(&text).expect("parse de invocaciones");
        assert_eq!(
            map.effects[0]
                .actions
                .iter()
                .filter(|action| matches!(action, EffectAction::Spawn { .. }))
                .count(),
            4
        );

        // Editar una acción existente la reemplaza por las colocaciones nuevas.
        open_effect_action_value_editor(&mut ed, 0, 1);
        assert_eq!(ed.spawn_edit.as_ref().unwrap().placements.len(), 1);
        adjust_spawn_count(&mut ed, 1);
        open_spawn_add_race_selector(&mut ed);
        let sel = ed.selector.take().unwrap();
        apply_selector_choices(&mut ed, sel.purpose, vec!["Goblin".to_string()]);
        place_spawn_at(&mut ed, 5, 2);
        assert!(commit_spawn_edit(&mut ed));
        let spawns: Vec<_> = ed.effects[0]
            .actions
            .iter()
            .filter_map(|action| match action {
                EffectAction::Spawn { race, x, y, .. } => Some((race.as_str(), *x, *y)),
                _ => None,
            })
            .collect();
        assert_eq!(
            spawns,
            vec![
                ("Orc", 2, 2),
                ("Goblin", 5, 2),
                ("Orc", 3, 2),
                ("Zombie", 4, 2),
                ("Zombie", 5, 2)
            ]
        );

        // Cancelar deja las acciones como estaban.
        let before = ed.effects[0].actions.clone();
        open_effect_action_value_editor(&mut ed, 0, 1);
        adjust_spawn_count(&mut ed, 1);
        place_spawn_at(&mut ed, 6, 2);
        cancel_spawn_edit(&mut ed);
        assert_eq!(ed.effects[0].actions, before);
    }

    #[test]
    fn effect_editor_roundtrips_all_conditions_and_actions() {
        use crate::map::DoorKind;
        use crate::map::map::DoorEdge;
        let mut ed = floor_editor(10, 10, 1);
        ed.doors.push(DoorEdge {
            x: 2,
            y: 2,
            dir: 0,
            open: false,
            secret: false,
            was_secret: false,
            double: false,
            kind: DoorKind::Normal,
        });
        let requires = vec![
            EffectCondition::HasKey("Objeto raro de la misión".to_string()),
            EffectCondition::HasFlag("flag_rara".to_string()),
            EffectCondition::NotFlag("flag_rara".to_string()),
            EffectCondition::Gold(50),
            EffectCondition::NoEnemies,
            EffectCondition::NoEnemy("Momia Arcana".to_string()),
            EffectCondition::ObjectiveMet,
            EffectCondition::EnemyName("Momia Arcana".to_string()),
            EffectCondition::HasReputation(2),
            EffectCondition::HasHolyWater(1),
        ];
        let actions = vec![
            EffectAction::Message("Hola, mundo".to_string()),
            EffectAction::SetFlag("flag_rara".to_string()),
            EffectAction::ClearFlag("flag_rara".to_string()),
            EffectAction::GiveKey("Objeto raro de la misión".to_string()),
            EffectAction::GiveGold(25),
            EffectAction::OpenDoor { x: 2, y: 2, dir: 0 },
            EffectAction::Spawn {
                race: "Goblin".to_string(),
                x: 1,
                y: 1,
                room: 1,
            },
            EffectAction::Heal(2),
            EffectAction::MarkObjective,
            EffectAction::Teleport { x: 1, y: 1 },
            EffectAction::RevealRoom(1),
            EffectAction::WakeEnemy("Goblin".to_string()),
            EffectAction::GiveArtifact("retorno".to_string()),
            EffectAction::GiveReputation(3),
            EffectAction::SpendReputation(1),
            EffectAction::SpendGold(10),
            EffectAction::GiveHolyWater(2),
            EffectAction::SpendHolyWater(1),
            EffectAction::ClearBlocked { x: 3, y: 3 },
            EffectAction::GiveEquipment {
                id: "sales_estimulantes".to_string(),
                count: 1,
            },
        ];
        ed.effects.push(MissionEffect {
            id: "todos".to_string(),
            trigger: EffectTrigger::EnterRoom,
            room: Some(1),
            requires: requires.clone(),
            actions: actions.clone(),
            repeat: true,
            trigger_cell: None,
            trigger_radius: 0,
        });
        ed.effects.push(MissionEffect {
            id: "inicio".to_string(),
            trigger: EffectTrigger::Start,
            room: None,
            requires: Vec::new(),
            actions: vec![EffectAction::Message("Comienza.".to_string())],
            repeat: false,
            trigger_cell: None,
            trigger_radius: 0,
        });
        let text = ed.render_map().expect("render efectos");
        assert!(text.contains("\n[EFFECT]\n"), "{text}");
        assert!(text.contains("id = todos"), "{text}");
        assert!(text.contains("requiere = no_flag:flag_rara"), "{text}");
        assert!(text.contains("accion = abrir:2,2,E"), "{text}");
        assert!(text.contains("repetir = si"), "{text}");

        let map = crate::map::Map::parse(&text).expect("parse efectos completos");
        assert_eq!(map.effects.len(), 2);
        let parsed = &map.effects[0];
        assert_eq!(parsed.id, "todos");
        assert_eq!(parsed.trigger, EffectTrigger::EnterRoom);
        assert_eq!(parsed.room, Some(1));
        assert!(parsed.repeat);
        assert_eq!(parsed.requires, requires);
        assert_eq!(parsed.actions, actions);
        let start = &map.effects[1];
        assert_eq!(start.id, "inicio");
        assert_eq!(start.trigger, EffectTrigger::Start);
        assert_eq!(start.room, None);
        assert!(!start.repeat);

        // Los valores personalizados que no están en catálogo se ofrecen como
        // opción actual en el selector y no se pierden al editar otro valor.
        open_effect_condition_value_editor(&mut ed, 0, 0);
        let sel = ed.selector.take().expect("selector de llave actual");
        assert!(
            sel.options
                .iter()
                .any(|option| option.value == "Objeto raro de la misión"),
            "{:?}",
            sel.options
        );
    }

    #[test]
    fn secret_door_brush_uses_palette_icon_file() {
        assert_eq!(Brush::SecretDoor.icon(), "images/Doors/SecretDoor.png");
        assert!(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(Brush::SecretDoor.icon())
                .is_file(),
            "falta {}",
            Brush::SecretDoor.icon()
        );
    }
    #[test]
    fn editor_workflow_header_and_tabs_fit_across_panel_widths() {
        for kind in [EditorKind::Mission, EditorKind::Campaign] {
            for width in [276.0_f32, 416.0, 656.0] {
                let header = Rect::new(10.0, 20.0, width, 112.0);
                let actions = panel_header_action_rects(header);
                for rect in actions {
                    assert!(rect.x >= header.x && rect.x + rect.w <= header.x + header.w + 0.01);
                    assert!(rect.y >= header.y && rect.y + rect.h <= header.y + header.h);
                }
                assert!(actions[0].x + actions[0].w <= actions[1].x + 0.01);
                assert!(actions[0].y + actions[0].h <= header.y + 34.0);
                let tabs = step_tab_rects(header, kind);
                assert_eq!(tabs.len(), editor_steps(kind).len());
                for (i, (_, rect)) in tabs.iter().enumerate() {
                    assert!(rect.x >= header.x - 0.01);
                    assert!(rect.x + rect.w <= header.x + header.w + 0.01);
                    assert!(rect.y >= header.y + 34.0);
                    assert!(rect.y + rect.h <= header.y + header.h + 0.01);
                    for (_, other) in tabs.iter().skip(i + 1) {
                        let overlap = rect.x < other.x + other.w - 0.01
                            && rect.x + rect.w > other.x + 0.01
                            && rect.y < other.y + other.h - 0.01
                            && rect.y + rect.h > other.y + 0.01;
                        assert!(!overlap, "pestañas solapadas: {rect:?} y {other:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn editor_size_assistant_fits_narrow_panel() {
        let body = Rect::new(12.0, 190.0, 276.0, 320.0);
        let presets = size_preset_rects(body);
        let actions = size_action_rects(body);
        for rect in presets.into_iter().chain(actions) {
            assert!(rect.x >= body.x - 0.01);
            assert!(rect.x + rect.w <= body.x + body.w + 0.01);
            assert!(rect.y >= body.y);
            assert!(rect.y + rect.h <= body.y + body.h);
        }
        assert!(presets[0].x + presets[0].w <= presets[1].x + 0.01);
        assert!(presets[1].x + presets[1].w <= presets[2].x + 0.01);
        assert!(presets[0].y + presets[0].h <= actions[0].y);
        assert!(actions[0].x + actions[0].w <= actions[1].x + 0.01);
    }
    #[test]
    fn eraser_removes_trap_and_pit_tiles_but_keeps_room() {
        let mut ed = EditorState::new();
        ed.width = 6;
        ed.height = 5;
        ed.tiles = vec![Tile::Wall; 30];
        ed.room_ids = vec![vec![0; 6]; 5];
        ed.ensure_room_grid();
        ed.room_ids[2][2] = 1;
        ed.tiles[2 * 6 + 2] = Tile::Trap {
            kind: TrapType::PendulumTrigger,
            discovered: false,
            active: true,
            identified: false,
        };
        assert!(ed.delete_tile_feature_at(2, 2).is_some());
        assert_eq!(ed.tile_at(2, 2), Tile::Floor);
        assert_eq!(ed.room_ids[2][2], 1, "el suelo conserva la sala");
        ed.tiles[2 * 6 + 3] = Tile::Pit {
            discovered: false,
            active: true,
            identified: false,
        };
        assert!(ed.delete_tile_feature_at(3, 2).is_some());
        assert_eq!(ed.tile_at(3, 2), Tile::Floor);
        assert!(ed.delete_tile_feature_at(2, 2).is_none());
        // Seleccionar la trampa y borrarla con Supr usa exactamente el mismo camino.
        let idx = ed.idx(2, 2).unwrap();
        ed.tiles[idx] = Tile::Trap {
            kind: TrapType::PendulumArea,
            discovered: false,
            active: true,
            identified: false,
        };
        ed.room_ids[2][2] = 1;
        assert!(ed.select_placed(SelectionKind::Tile, idx, 2, 2));
        assert!(ed.delete_selected());
        assert_eq!(ed.tile_at(2, 2), Tile::Floor);
        assert_eq!(ed.room_id_at(2, 2), 1);
    }
}
