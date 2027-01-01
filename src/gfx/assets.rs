//! Iconos PNG de `images/` para el frontend gráfico (solo gfx).
//!
//! Asocia cada letra/glifo del tablero con su PNG: monstruos por raza
//! normalizada, puertas, trampas y tiles sueltos de expansiones. Si un PNG
//! no carga, el dibujado usa el glifo de letra anterior (fallback).

use macroquad::prelude::*;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::sync::{Mutex, OnceLock};

/// Raza normalizada → PNG en `images/Monsters/`.
pub fn monster_icon(normalized_race: &str) -> Option<&'static str> {
    Some(match normalized_race {
        "goblin" => "images/Monsters/Goblin.png",
        "orc" => "images/Monsters/Orc.png",
        "abomination" => "images/Monsters/Abomination.png",
        "skeleton" => "images/Monsters/Skeleton.png",
        "zombie" => "images/Monsters/Zombie.png",
        "mummy" => "images/Monsters/Mummy.png",
        // Guerrero del Terror: usa la miniatura del Guerrero del Caos, su
        // equivalente oficial en la caja base.
        "terrorwarrior" => "images/Monsters/Chaos_Warrior.png",
        "chaoswarrior" => "images/Monsters/Chaos_Warrior.png",
        "chaossorcerer" => "images/Monsters/Dread_Sorcerer.png",
        "gargoyle" => "images/Monsters/Gargoyle.png",
        "fimir" => "images/Monsters/Fimir.png",
        "ogrewarrior" => "images/Monsters/Ogre_Warrior.png",
        "ogrechampion" => "images/Monsters/Ogre_champion.png",
        "ogrecommander" => "images/Monsters/Ogre_chief.png",
        "ogrelord" => "images/Monsters/Ogre_Lord.png",
        "ogremercenary" => "images/Monsters/Ogre_Warrior.png",
        "goblinarcher" => "images/Monsters/Goblin_Archer.png",
        "orcarcher" => "images/Monsters/Orc_Archer.png",
        "skeletonarcher" => "images/Monsters/Skeleton_Archer.png",
        "polarwarbear" => "images/Monsters/Polar_Bear.png",
        // Razas de expansiones (pasan sin normalizar): mejor esfuerzo.
        "giantwolf" => "images/Monsters/Giant_Wolf.png",
        "giantspider" => "images/Monsters/Giant_Spider.png",
        "spider" => "images/Monsters/Spider.png",
        "serpent" => "images/Monsters/Serpent.png",
        "giantserpent" => "images/Monsters/Giant_Serpent.png",
        "yeti" => "images/Monsters/Yeti.png",
        "troll" | "stonetroll" => "images/Monsters/Stone_Troll.png",
        "minotaur" => "images/Monsters/Minotaur.png",
        "golem" => "images/Monsters/Golem.png",
        "specter" | "spectre" => "images/Monsters/Specter.png",
        "wraith" => "images/Monsters/Dread_Wraith.png",
        "cultist" | "dreadcultist" => "images/Monsters/Dread_Cultist.png",
        "lich" | "liche" => "images/Monsters/Liche.png",
        "ghoul" => "images/Monsters/Ghoul.png",
        "cyclops" => "images/Monsters/Cyclops.png",
        "medusa" => "images/Monsters/Medusa.png",
        "dragon" => "images/Monsters/Dragon.png",
        "beholder" => "images/Monsters/Beholder.png",
        "kraken" => "images/Monsters/kraken.png",
        "balrog" => "images/Monsters/Balrog.png",
        "tiamat" => "images/Monsters/Tiamat.png",
        "nazgul" => "images/Monsters/Nazgul.png",
        "wendigo" => "images/Monsters/Wendigo.png",
        "skaven" => "images/Monsters/Skaven.png",
        "banshee" => "images/Monsters/Banshee.png",
        "assassin" | "assasin" => "images/Monsters/Assasin.png",
        "archimage" => "images/Monsters/Archimage.png",
        "highmage" => "images/Monsters/High_mage.png",
        "nigromante" | "necromancer" => "images/Monsters/Nigromante.png",
        "lizardman" | "lizardmanwarrior" => "images/Monsters/Lizardman_warrior.png",
        "lizardmanspear" => "images/Monsters/Lizardman_spear.png",
        "skeletonwarrior" => "images/Monsters/Skeleton_Warrior.png",
        "elvisharcher" | "elvenarcher" | "elfarcher" => "images/Monsters/Elvish_archer.png",
        "elvishwarrior" | "elvenwarrior" | "elfwarrior" => "images/Monsters/Elvish_warrior.png",
        "ogreshaman" | "orcshaman" => "images/Monsters/Orc_Shaman.png",
        "ape" | "giantape" => "images/Monsters/Giant_Ape.png",
        // Aliases normalizados por `enemy::normalize_race`.
        "wolf" => "images/Monsters/Giant_Wolf.png",
        "magicguard" | "magicguardian" => "images/Monsters/Magic_guardian.png",
        "arcanemummy" => "images/Monsters/Liche.png",
        "terrorapparition" => "images/Monsters/Dread_Wraith.png",
        "stonesentry" => "images/Monsters/Golem.png",
        "plant" | "tendril" => "images/Monsters/Saprolite.png",
        "artificier" => "images/Monsters/Artificier.png",
        "gremlin" | "gremlinice" | "gremlindehielo" => "images/Monsters/Gremlin_Ice.png",
        "sectario" | "sectariodelterror" => "images/Monsters/Dread_Cultist.png",
        "raptor" => "images/Monsters/Beast_Lord.png",
        "forgeheart" => "images/Items/Fire_Core.png",
        "reservoirguardian" => "images/Monsters/kraken.png",
        "frozenhorror" => "images/Monsters/Frozen_Horror.png",
        "beastlord" => "images/Monsters/Beast_Lord.png",
        "beastshaman" => "images/Monsters/Beast_Shaman.png",
        "insatiable" => "images/Monsters/Insatiable.png",
        "saprolite" => "images/Monsters/Saprolite.png",
        "stormmaster" => "images/Monsters/Storm_master.png",
        "taumaturga" => "images/Monsters/Taumaturga.png",
        "trollcavern" => "images/Monsters/Troll_Cavern.png",
        // Delthrak (nombres normalizados por enemy::normalize_race).
        "blightcrawler" => "images/Monsters/Giant_Spider.png",
        "blightweaver" => "images/Monsters/Beast_Shaman.png",
        "skullblight" => "images/Monsters/Skullblight.png",
        "crystalcore" => "images/Items/Cristal_Core.png",
        "crossbowman" => "images/Monsters/Men_at_arms_crossbowman.png",
        "halberdier" => "images/Monsters/Men_at_arms_halberdier.png",
        "swordman" => "images/Monsters/Men_at_arms_sword_man.png",
        "scout" => "images/Monsters/Men_at_arms_scout.png",
        "engendro" => "images/Monsters/Spider.png",
        _ => return None,
    })
}

/// PNG para cada puerta/escalera/botín/bloqueo.
/// PNG de una puerta de borde según su estilo y estado.
pub fn door_kind_icon(kind: crate::map::DoorKind, open: bool) -> &'static str {
    use crate::map::DoorKind;
    match kind {
        DoorKind::Normal => {
            if open {
                "images/Doors/Door_out.png"
            } else {
                "images/Doors/Door.png"
            }
        }
        DoorKind::Entrance => "images/Doors/Door_in.png",
        DoorKind::Exit => "images/Doors/Door_out.png",
        DoorKind::Stone => "images/Doors/Door_Stone.png",
        DoorKind::Large => "images/Doors/Door_large.png",
        DoorKind::Grilled => "images/Doors/Grilled_door.png",
    }
}

pub fn tile_icon(kind: TileIcon) -> &'static str {
    match kind {
        TileIcon::DoorClosed => "images/Doors/Door.png",
        TileIcon::DoorOpen => "images/Doors/Door_out.png",
        TileIcon::SecretClosed => "images/Doors/SecretDoor.png",
        TileIcon::SecretOpen => "images/Doors/SecretDoorOpen.png",
        TileIcon::Stairs => "images/Items/Stairway.png",
        TileIcon::StairsLong => "images/Items/stairway_long.png",
        TileIcon::StairsShort => "images/Items/stairway_short.png",
        TileIcon::StairsWide => "images/Items/Stairway2.png",
        TileIcon::CliffEdge => "images/Items/cliff_edge.png",
        TileIcon::Loot => "images/Items/Treasure.png",
        TileIcon::Blocked => "images/Items/SingleBlockedSquare.png",
        TileIcon::BlockedDouble => "images/Items/DoubleBlockedSquare.png",
        TileIcon::Trapdoor => "images/Doors/trapdoor.png",
        TileIcon::IceTunnel => "images/Doors/Ice_tunnel_1.png",
        TileIcon::Trap(kind) => match kind {
            crate::map::TrapType::Spear => "images/Traps/SpearTrap.png",
            crate::map::TrapType::FallingBlock => "images/Traps/FallingRock.png",
            crate::map::TrapType::SwingingAxe => "images/Traps/Axe_Black.png",
            crate::map::TrapType::PendulumTrigger => "images/Traps/Axe_Black.png",
            crate::map::TrapType::PendulumArea => "images/Traps/Axe_White.png",
            crate::map::TrapType::Acid => "images/Traps/Acid_Pit.png",
            crate::map::TrapType::Pit => "images/Traps/PitTrap.png",
            crate::map::TrapType::MovingBlock => "images/Items/stone.png",
            crate::map::TrapType::Vine => "images/Traps/Vine_trap.png",
            crate::map::TrapType::Stalactite => "images/Traps/Stalactite.png",
            crate::map::TrapType::WanderingMonster => "images/Traps/Wandering_monster.png",
            crate::map::TrapType::Quicksand => "images/Traps/PitTrap.png",
            crate::map::TrapType::Slide => "images/Traps/PitTrap.png",
        },
        TileIcon::Pit => "images/Traps/PitTrap.png",
        TileIcon::PitDouble => "images/Traps/PitTrapDouble.png",
        TileIcon::PitSquare => "images/Traps/PitTrapSquare.png",
        TileIcon::Undiscovered => "images/Traps/undiscovered.png",
        TileIcon::TeleportA => "images/Traps/Teletransporte_A.png",
        TileIcon::TeleportB => "images/Traps/Teletransporte_B.png",
    }
}

#[derive(Debug, Clone, Copy)]
pub enum TileIcon {
    DoorClosed,
    DoorOpen,
    SecretClosed,
    SecretOpen,
    Stairs,
    /// Escalera larga de pasillo (5x1) y corta (3x1).
    StairsLong,
    StairsShort,
    /// Escalera de 2x1 (Stairway2.png; si es vertical se rota al dibujar).
    StairsWide,
    /// Borde de acantilado (1x8): registrado para uso futuro, sin mapas aún.
    CliffEdge,
    Loot,
    Blocked,
    /// Bloqueo doble (2x1).
    BlockedDouble,
    Trapdoor,
    IceTunnel,
    Trap(crate::map::TrapType),
    Pit,
    /// Foso de 2x1 y foso de 2x2.
    PitDouble,
    PitSquare,
    /// Trampa marcada al buscar, aún sin identificar (no se sabe cuál es).
    Undiscovered,
    /// Portal de teletransporte: cara A (origen) y cara B (destino).
    TeleportA,
    TeleportB,
}

/// Cara de dado de combate → PNG de `images/dice/`.
pub fn combat_die(face: crate::dice::DiceFace) -> &'static str {
    use crate::dice::DiceFace as F;
    match face {
        F::Skull => "images/dice/skull.png",
        F::WhiteShield => "images/dice/white_shield.png",
        F::BlackShield => "images/dice/black_shield.png",
    }
}

/// Dado rojo sin puntos: tapa los dados hasta pulsar ¡TIRAR!.
pub fn blank_die() -> &'static str {
    "images/dice/red_blank.png"
}

/// Dado rojo de movimiento (valor 1-6) → PNG de `images/dice/`.
pub fn red_die(value: u8) -> Option<&'static str> {
    Some(match value {
        1 => "images/dice/red_1.png",
        2 => "images/dice/red_2.png",
        3 => "images/dice/red_3.png",
        4 => "images/dice/red_4.png",
        5 => "images/dice/red_5.png",
        6 => "images/dice/red_6.png",
        _ => return None,
    })
}

/// Letra A-Z → `images/Markers/Token_<L>.png` (marcadores de misión y
/// símbolos de mueble/letras del tablero).
pub fn token_icon(letter: char) -> Option<&'static str> {
    let upper = letter.to_ascii_uppercase();
    if !upper.is_ascii_alphabetic() {
        return None;
    }
    Some(match upper {
        'A' => "images/Markers/Token_A.png",
        'B' => "images/Markers/Token_B.png",
        'C' => "images/Markers/Token_C.png",
        'D' => "images/Markers/Token_D.png",
        'E' => "images/Markers/Token_E.png",
        'F' => "images/Markers/Token_F.png",
        'G' => "images/Markers/Token_G.png",
        'H' => "images/Markers/Token_H.png",
        'I' => "images/Markers/Token_I.png",
        'J' => "images/Markers/Token_J.png",
        'K' => "images/Markers/Token_K.png",
        'L' => "images/Markers/Token_L.png",
        'M' => "images/Markers/Token_M.png",
        'N' => "images/Markers/Token_N.png",
        'O' => "images/Markers/Token_O.png",
        'P' => "images/Markers/Token_P.png",
        'Q' => "images/Markers/Token_Q.png",
        'R' => "images/Markers/Token_R.png",
        'S' => "images/Markers/Token_S.png",
        'T' => "images/Markers/Token_T.png",
        'U' => "images/Markers/Token_U.png",
        'V' => "images/Markers/Token_V.png",
        'W' => "images/Markers/Token_W.png",
        'X' => "images/Markers/Token_X.png",
        'Y' => "images/Markers/Token_Y.png",
        'Z' => "images/Markers/Token_Z.png",
        _ => return None,
    })
}

/// Clase de héroe normalizada ("Barbarian", "Dwarf", "Elf", "Elfo",
/// "Mage", ...) → PNG en `images/Heroes/`.
/// Sin arte: Berserker (usa Token) y clases futuras desconocidas.
pub fn hero_icon(class: &str) -> Option<&'static str> {
    Some(match class {
        "Barbarian" => "images/Heroes/Barbarian.png",
        "Dwarf" => "images/Heroes/Dwarf.png",
        "Elf" | "Elfo" => "images/Heroes/Elf.png",
        "Mage" => "images/Heroes/Wizard.png",
        "Knight" => "images/Heroes/Knight.png",
        "Rogue" => "images/Heroes/Rogue.png",
        "Monk" => "images/Heroes/Monk.png",
        "Bard" => "images/Heroes/Bard.png",
        "Druid" => "images/Heroes/Druid.png",
        "Warlock" => "images/Heroes/Warlock.png",
        "WarriorPriest" => "images/Heroes/Priest_Warrior.png",
        // Amazona (clase interna histórica `Explorer`).
        "Explorer" => "images/Heroes/Amazona.png",
        "Ranger" => "images/Heroes/Ranger.png",
        _ => return None,
    })
}

/// Normaliza un nombre de pieza para comparar alias: minúsculas, sin tildes
/// y con espacios simples.
pub(crate) fn normalize_piece_name(name: &str) -> String {
    let mut out = String::new();
    let mut prev_space = false;
    for ch in name.trim().to_lowercase().chars() {
        let mapped = match ch {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            other => other,
        };
        if mapped.is_whitespace() {
            if !out.is_empty() && !prev_space {
                out.push(' ');
                prev_space = true;
            }
        } else {
            out.push(mapped);
            prev_space = false;
        }
    }
    out.trim_end().to_string()
}

/// Nombre de mueble (minúsculas, sin tildes) → PNG.
/// Primero `images/Furniture/` (mesas, cofres, trono...), luego piezas
/// sueltas de `images/Items/` para expansiones. Sin PNG: Token del símbolo.
pub fn furniture_icon(name: &str) -> Option<&'static str> {
    Some(match normalize_piece_name(name).as_str() {
        // Muebles del sistema base y expansiones (images/Furniture/).
        "mesa" => "images/Furniture/Table.png",
        // No hay Altar como tal: lo más parecido es la mesa de hechicero.
        "altar" | "mesa de hechicero" | "mesa del hechicero" | "mesa del brujo" => {
            "images/Furniture/SorcerersTable.png"
        }
        "mesa arcana" | "altar arcano" => "images/Furniture/ArcaneSorcerersTable.png",
        "cofre" => "images/Furniture/Chest.png",
        "sarcofago" | "tumba" | "ataud" | "tumba real" | "sarcofago real" => {
            "images/Furniture/Tomb.png"
        }
        "trono" => "images/Furniture/Throne.png",
        "trono grande" => "images/Furniture/Throne_Large.png",
        "chimenea" => "images/Furniture/Fireplace.png",
        // La Hoguera de la paleta usa el arte de hoguera (antes Brasero);
        // los alias de mapas antiguos siguen apuntando al mismo PNG.
        "hoguera" | "fogata" | "bonfire" | "brasero" => "images/Items/Bonfire.png",
        // Cama de campaña: sin arte propio; se aproxima con el ataúd de madera.
        "cama" => "images/Items/coffin-fixed.png",
        "arena" => "images/Items/jungle_bones.png",
        "jungla" | "terreno peligroso" | "terreno_peligroso" => "images/Items/jungle_magic.png",
        "armario" | "aparador" | "alacena" => "images/Furniture/Cupboard.png",
        "estante" | "estanteria" | "libreria" | "biblioteca" => "images/Furniture/Bookcase.png",
        "potro" | "potro de tortura" => "images/Furniture/torture_rack.png",
        "armero" | "armeria" | "estante de armas" => "images/Furniture/WeaponsRack.png",
        // Sin arte en el lote (no hay Tonel ni Banco): bloque neutro.
        "banco" | "banca" | "tonel" | "barril" | "barrica" => return None,
        "prision arcana" => "images/Furniture/Arcane_prison.png",
        "banco del alquimista" | "mesa del alquimista" => "images/Furniture/alchemists_bench.png",
        "columna" | "columna inestable" | "pilar" => "images/Items/Column.png",
        "estatua" => "images/Items/Statue.png",
        "estatua ofrenda" | "estatua_ofrenda" | "estatua del anciano" | "estatua anciano" => {
            "images/Items/Statue_oldman.png"
        }
        "estatua maldita"
        | "estatua maldita (peligro)"
        | "estatua maldita peligro"
        | "estatua maldita activa" => "images/Items/Statue_cursed.png",
        "pino" | "pino 1x1" | "pino 70x70" | "pino_70x70" | "pino_1x1" | "arbol" | "arbol 1x1" => {
            "images/Items/Pino_70x70.png"
        }
        "pino grande" | "pino 2x2" | "pino 140x140" | "pino_140x140" | "pino_2x2"
        | "arbol grande" | "arbol 2x2" => "images/Items/Pino_140x140.png",
        "pino nordico" | "pino nordico 1x1" | "pino nordico 70x70" | "pino_nordico_70x70"
        | "pino_nordico_1x1" | "abeto nordico" => "images/Items/Pino_Nordico_70x70.png",
        "pino nordico grande"
        | "pino nordico 2x2"
        | "pino nordico 140x140"
        | "pino_nordico_140x140"
        | "pino_nordico_2x2"
        | "abeto nordico grande" => "images/Items/Pino_Nordico_140x140.png",
        "pozo" => "images/Items/Water_well.png",
        "telarana" | "red" => "images/Items/jungle_web.png",
        "telarana vieja" | "telarana densa" | "web" => "images/Items/Web.png",
        "llave de hielo" | "key ice" => "images/Items/Key_ice.png",
        "bloque doble" | "doubleblockedsquare" => "images/Items/DoubleBlockedSquare.png",
        "capullo" | "crisalida" => "images/Items/Cocoon.png",
        "escombros" => "images/Items/rubble_1x1.png",
        "escombros grandes" | "escombros 2x1" | "escombros largos" => "images/Items/rubble_1x2.png",
        "portal" => "images/Items/Portal.png",
        "palanca" => "images/Items/Switch_lever.png",
        "forja" | "forja enana" => "images/Items/forge.png",
        "forja grande" | "horno" | "forja doble" => "images/Items/forge2.png",
        "yunque" => "images/Items/Anvil.png",
        "espejo arquera" | "arquera del espejo" => "images/Items/Mirror_Archer.png",
        "espejo princesa" | "princesa del espejo" => "images/Items/Mirror_Princess.png",
        "desconocido" | "extrano" => "images/Items/Stranger.png",
        "piedra" | "roca" => "images/Items/stone.png",
        "borde" | "borde de acantilado" | "acantilado" => "images/Items/cliff_edge.png",
        "escalera corta" => "images/Items/stairway_short.png",
        "escalera larga" => "images/Items/stairway_long.png",
        "puerta" => "images/Doors/Door.png",
        "rastrillo" => "images/Doors/Dungeon_Grate.png",
        "cuchillas giratorias" => "images/Traps/Axe_White.png",
        "puente de cuerda" => "images/Tiles/f69246520.png",
        "estanque sagrado" => "images/Items/Water_well.png",
        "lava" => "images/Items/Lava.png",
        "agua" | "estanque" => "images/Items/Water.png",
        "inundado" | "cuenca" => "images/Items/Flooded.png",
        "niebla" | "niebla del caos" => "images/Items/chaos_fog.png",
        "muerte brumosa" | "bruma mortal" => "images/Items/deathmist.png",
        "huesos" | "huesos de la jungla" => "images/Items/jungle_bones.png",
        "muro de fuego" => "images/Items/wall_of_fire.png",
        "muro de hielo" => "images/Items/wall_of_ice.png",
        "muro de piedra" => "images/Items/wall_of_stone.png",
        "nucleo de cristal" => "images/Items/Cristal_Core.png",
        "nucleo de fuego" => "images/Items/Fire_Core.png",
        "pico" => "images/Items/Pickaxe.png",
        "abrojos" => "images/Items/Abrojos.png",
        _ => return None,
    })
}

/// Píxeles por casilla de los PNG de objetos/muebles (`images/Furniture`,
/// `images/Items`, etc.). El tamaño en casillas de una pieza es el ancho y alto
/// de su PNG divididos entre 70 y redondeados a la baja (mínimo 1).
pub const OBJECT_TILE_PX: u32 = 70;

fn png_pixel_size(path: &'static str) -> Option<(u32, u32)> {
    static CACHE: OnceLock<Mutex<HashMap<&'static str, (u32, u32)>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(size) = cache
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(path)
        .copied()
    {
        return Some(size);
    }
    let full = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    let mut bytes = [0u8; 24];
    let mut file = std::fs::File::open(&full).ok()?;
    file.read_exact(&mut bytes).ok()?;
    if &bytes[..8] != b"\x89PNG\r\n\x1a\n" {
        return None;
    }
    let w = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let h = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    if w == 0 || h == 0 {
        return None;
    }
    cache
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(path, (w, h));
    Some((w, h))
}

/// Huella en casillas de un objeto según las dimensiones reales de su PNG:
/// `floor(ancho / 70) × floor(alto / 70)`, con mínimo 1 en cada eje.
pub fn furniture_png_footprint(name: &str) -> Option<(u32, u32)> {
    let path = furniture_icon(name)?;
    let (w, h) = png_pixel_size(path)?;
    Some(((w / OBJECT_TILE_PX).max(1), (h / OBJECT_TILE_PX).max(1)))
}

/// Margen (px) que se añade alrededor de cada textura con contorno horneado.
pub const OUTLINE_PAD: u32 = 2;

/// Caché de texturas. Las imágenes fijas se precargan al arrancar; los tiles
/// de habitación de la paleta se cargan bajo demanda y se reutilizan.
#[derive(Default)]
pub struct Assets {
    tex: HashMap<&'static str, Texture2D>,
    failed: HashSet<&'static str>,
    lazy: RefCell<HashMap<String, Texture2D>>,
    lazy_failed: RefCell<HashSet<String>>,
    /// Texturas con contorno oscuro cálido horneado por CPU, cacheadas por ruta.
    outlined: RefCell<HashMap<String, Texture2D>>,
    /// Rutas pedidas durante el render que se cargarán fuera del draw.
    pending: RefCell<Vec<String>>,
    queued: RefCell<HashSet<String>>,
    /// Contador de cargas perezosas resueltas (invalida cachés de render).
    generation: Cell<u64>,
}

/// Estadísticas de carga (para documentar/medir el pipeline de assets).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AssetStats {
    pub preloaded: usize,
    pub lazy_loaded: usize,
    pub outlined: usize,
    pub failed: usize,
    pub pending: usize,
}

/// Filtro de muestreo por familia de assets: arte pintado con `Linear` y
/// marcadores de token (iconos de cuadrícula pequeños) con `Nearest`.
/// Nunca se aplica `Nearest` globalmente al arte pintado.
pub fn filter_for_path(path: &str) -> FilterMode {
    if path.starts_with("images/Markers/") {
        FilterMode::Nearest
    } else {
        FilterMode::Linear
    }
}

impl Assets {
    /// Carga todos los PNG mapeados; los que falten quedan en `failed` y el
    /// tablero usa el glifo de letra anterior.
    pub async fn load() -> Self {
        let mut assets = Assets::default();
        let mut paths: Vec<&'static str> = Vec::new();
        for race in [
            "goblin",
            "orc",
            "abomination",
            "skeleton",
            "zombie",
            "mummy",
            "terrorwarrior",
            "chaoswarrior",
            "chaossorcerer",
            "gargoyle",
            "fimir",
            "ogrewarrior",
            "ogrechampion",
            "ogrecommander",
            "ogrelord",
            "ogremercenary",
            "goblinarcher",
            "orcarcher",
            "skeletonarcher",
            "polarwarbear",
            "giantwolf",
            "giantspider",
            "spider",
            "serpent",
            "yeti",
            "stonetroll",
            "minotaur",
            "golem",
            "specter",
            "dreadcultist",
            "liche",
            "ghoul",
            "cyclops",
            "medusa",
            "dragon",
            "beholder",
            "kraken",
            "balrog",
            "tiamat",
            "nazgul",
            "wendigo",
            "skaven",
            "banshee",
            "assasin",
            "archimage",
            "highmage",
            "nigromante",
            "lizardmanwarrior",
            "lizardmanspear",
            "skeletonwarrior",
            "elvisharcher",
            "elvishwarrior",
            "orcshaman",
            "giantape",
            "wolf",
            "magicguard",
            "terrorapparition",
            "arcanemummy",
            "stonesentry",
            "plant",
            "tendril",
            "artificier",
            "gremlinice",
            "frozenhorror",
            "beastlord",
            "beastshaman",
            "insatiable",
            "saprolite",
            "stormmaster",
            "taumaturga",
            "trollcavern",
            "archimage",
            "artificier",
            "balrog",
            "banshee",
            "beastlord",
            "beastshaman",
            "beholder",
            "cyclops",
            "dragon",
            "frozenhorror",
            "giantserpent",
            "giantspider",
            "golem",
            "highmage",
            "insatiable",
            "kraken",
            "liche",
            "lizardmanspear",
            "lizardmanwarrior",
            "medusa",
            "minotaur",
            "nazgul",
            "nigromante",
            "orcshaman",
            "saprolite",
            "skeletonwarrior",
            "skaven",
            "spider",
            "stonetroll",
            "stormmaster",
            "taumaturga",
            "terrorapparition",
            "tiamat",
            "wendigo",
            "wraith",
            "crossbowman",
            "halberdier",
            "swordman",
            "scout",
        ] {
            if let Some(p) = monster_icon(race)
                && !paths.contains(&p)
            {
                paths.push(p);
            }
        }
        for kind in [
            TileIcon::DoorClosed,
            TileIcon::DoorOpen,
            TileIcon::SecretClosed,
            TileIcon::SecretOpen,
            TileIcon::Stairs,
            TileIcon::StairsLong,
            TileIcon::StairsShort,
            TileIcon::StairsWide,
            TileIcon::CliffEdge,
            TileIcon::Loot,
            TileIcon::Blocked,
            TileIcon::BlockedDouble,
            TileIcon::Trapdoor,
            TileIcon::IceTunnel,
            TileIcon::Pit,
            TileIcon::PitDouble,
            TileIcon::PitSquare,
            TileIcon::Undiscovered,
            TileIcon::TeleportA,
            TileIcon::TeleportB,
        ] {
            let p = tile_icon(kind);
            if !paths.contains(&p) {
                paths.push(p);
            }
        }
        for kind in [
            crate::map::TrapType::Spear,
            crate::map::TrapType::FallingBlock,
            crate::map::TrapType::SwingingAxe,
            crate::map::TrapType::PendulumTrigger,
            crate::map::TrapType::PendulumArea,
            crate::map::TrapType::Acid,
            crate::map::TrapType::Pit,
            crate::map::TrapType::MovingBlock,
            crate::map::TrapType::Vine,
            crate::map::TrapType::Stalactite,
            crate::map::TrapType::WanderingMonster,
            crate::map::TrapType::Quicksand,
            crate::map::TrapType::Slide,
        ] {
            let p = tile_icon(TileIcon::Trap(kind));
            if !paths.contains(&p) {
                paths.push(p);
            }
        }
        for path in paths {
            match load_texture(path).await {
                Ok(t) => {
                    assets.tex.insert(path, t);
                }
                Err(_) => {
                    assets.failed.insert(path);
                }
            }
        }
        // Dados de combate, rojos y tapa-dados (bandeja de dados).
        for face in ["skull", "white_shield", "black_shield"] {
            let p: &'static str = match face {
                "skull" => "images/dice/skull.png",
                "white_shield" => "images/dice/white_shield.png",
                _ => "images/dice/black_shield.png",
            };
            if !assets.tex.contains_key(p) && !assets.failed.contains(p) {
                match load_texture(p).await {
                    Ok(t) => {
                        assets.tex.insert(p, t);
                    }
                    Err(_) => {
                        assets.failed.insert(p);
                    }
                }
            }
        }
        // Fondos, portada y arte de combate usado por menús/modales: se
        // precargan aquí para que el primer frame ya tenga textura.
        for path in [
            "images/portada.png",
            "images/portada.jpg",
            "images/Tiles/Tablero.png",
            "images/Combat/espada.png",
            "images/Combat/espadas_cruzadas.png",
            "images/Combat/mancha_sangre.png",
            "images/Combat/marca_x.png",
            "images/Items/Treasure.png",
        ] {
            let p: &'static str = path;
            if !assets.tex.contains_key(p) && !assets.failed.contains(p) {
                match load_texture(p).await {
                    Ok(t) => {
                        assets.tex.insert(p, t);
                    }
                    Err(_) => {
                        assets.failed.insert(p);
                    }
                }
            }
        }
        // Los tiles de habitación (incluida la paleta completa del editor) se
        // cargan bajo demanda con cola fuera del render: en el primer frame
        // sin textura se usa el fallback y se encola la carga para el siguiente.
        for path in [
            crate::gfx::assets::blank_die(),
            "images/Traps/Teletransporte_A.png",
            "images/Traps/Teletransporte_B.png",
            "images/dice/red_1.png",
            "images/dice/red_2.png",
            "images/dice/red_3.png",
            "images/dice/red_4.png",
            "images/dice/red_5.png",
            "images/dice/red_6.png",
        ] {
            let p: &'static str = path;
            if !assets.tex.contains_key(p) && !assets.failed.contains(p) {
                match load_texture(p).await {
                    Ok(t) => {
                        assets.tex.insert(p, t);
                    }
                    Err(_) => {
                        assets.failed.insert(p);
                    }
                }
            }
        }
        // Marcadores A-Z y muebles: se cargan bajo demanda con la misma
        // lista; aquí se precargan los tokens y la tabla de muebles.
        for letter in 'A'..='Z' {
            if let Some(p) = token_icon(letter)
                && !assets.tex.contains_key(p)
                && !assets.failed.contains(p)
            {
                match load_texture(p).await {
                    Ok(t) => {
                        assets.tex.insert(p, t);
                    }
                    Err(_) => {
                        assets.failed.insert(p);
                    }
                }
            }
        }
        for name in [
            "mesa",
            "mesa del hechicero",
            "mesa arcana",
            "cofre",
            "sarcofago",
            "tumba",
            "trono",
            "chimenea",
            "hoguera",
            "armario",
            "aparador",
            "estante",
            "potro",
            "armero",
            "altar",
            "altar arcano",
            "prision arcana",
            "banco del alquimista",
            "columna",
            "estatua",
            "estatua ofrenda",
            "estatua maldita (peligro)",
            "pozo",
            "telaraña",
            "capullo",
            "crisalida",
            "escombros",
            "portal",
            "palanca",
            "forja",
            "yunque",
            "espejo arquera",
            "espejo princesa",
            "extraño",
            "piedra",
            "lava",
            "agua",
            "estanque",
            "niebla",
            "huesos",
            "muro de fuego",
            "muro de hielo",
            "muro de piedra",
            "nucleo de cristal",
            "nucleo de fuego",
            "pico",
            "abrojos",
            "barbarian",
            "dwarf",
            "elf",
            "mage",
            "knight",
            "rogue",
            "monk",
            "bard",
            "druid",
            "warlock",
            "explorer",
            "warriorpriest",
            "ranger",
        ] {
            // Héroes por clase; el resto por nombre de mueble.
            let found = if matches!(
                name,
                "barbarian"
                    | "dwarf"
                    | "elf"
                    | "mage"
                    | "knight"
                    | "rogue"
                    | "monk"
                    | "bard"
                    | "druid"
                    | "warlock"
                    | "explorer"
                    | "warriorpriest"
                    | "ranger"
            ) {
                let class = match name {
                    "barbarian" => "Barbarian",
                    "dwarf" => "Dwarf",
                    "elf" => "Elf",
                    "mage" => "Mage",
                    "knight" => "Knight",
                    "rogue" => "Rogue",
                    "monk" => "Monk",
                    "bard" => "Bard",
                    "druid" => "Druid",
                    "warlock" => "Warlock",
                    "warriorpriest" => "WarriorPriest",
                    "ranger" => "Ranger",
                    _ => "Explorer",
                };
                hero_icon(class)
            } else {
                furniture_icon(name)
            };
            if let Some(p) = found
                && !assets.tex.contains_key(p)
                && !assets.failed.contains(p)
            {
                match load_texture(p).await {
                    Ok(t) => {
                        assets.tex.insert(p, t);
                    }
                    Err(_) => {
                        assets.failed.insert(p);
                    }
                }
            }
        }
        // Todas las piezas de la paleta del editor (muebles y capas).
        for (name, _) in crate::gfx::editor::FURNITURE_KINDS {
            if let Some(p) = furniture_icon(name)
                && !assets.tex.contains_key(p)
                && !assets.failed.contains(p)
            {
                match load_texture(p).await {
                    Ok(t) => {
                        assets.tex.insert(p, t);
                    }
                    Err(_) => {
                        assets.failed.insert(p);
                    }
                }
            }
        }
        for (name, _, _) in crate::gfx::editor::OVERLAY_KINDS {
            if let Some(p) = furniture_icon(name)
                && !assets.tex.contains_key(p)
                && !assets.failed.contains(p)
            {
                match load_texture(p).await {
                    Ok(t) => {
                        assets.tex.insert(p, t);
                    }
                    Err(_) => {
                        assets.failed.insert(p);
                    }
                }
            }
        }
        // Contornos horneados en CPU una sola vez (héroes, monstruos y
        // muebles): el render solo consulta la caché, sin shaders por sprite.
        let outline_paths: Vec<&'static str> = assets
            .tex
            .keys()
            .copied()
            .filter(|p| {
                p.starts_with("images/Monsters/")
                    || p.starts_with("images/Heroes/")
                    || p.starts_with("images/Furniture/")
            })
            .collect();
        for path in outline_paths {
            if let Some(tex) = build_outline_texture(path) {
                assets.outlined.borrow_mut().insert(path.to_string(), tex);
            }
        }
        // Filtro por familia para todas las texturas precargadas.
        for (path, tex) in &assets.tex {
            tex.set_filter(filter_for_path(path));
        }
        assets
    }

    /// Versión de la caché de texturas: cambia cuando se resuelve una carga
    /// perezosa, para invalidar la capa estática cacheada.
    pub fn generation(&self) -> u64 {
        self.generation.get()
    }

    /// Estadísticas de la caché (documentación/medición del pipeline).
    pub fn stats(&self) -> AssetStats {
        AssetStats {
            preloaded: self.tex.len() + self.failed.len(),
            lazy_loaded: self.lazy.borrow().len(),
            outlined: self.outlined.borrow().len(),
            failed: self.failed.len() + self.lazy_failed.borrow().len(),
            pending: self.pending.borrow().len(),
        }
    }

    /// Carga las rutas encoladas durante el render. Se llama una vez por
    /// frame fuera de las funciones de dibujo (nunca dentro de `draw`).
    pub fn preload_pending(&self) -> usize {
        let batch: Vec<String> = {
            let mut pending = self.pending.borrow_mut();
            let take = pending.len().min(16);
            pending.drain(0..take).collect()
        };
        let mut loaded = 0usize;
        for path in batch {
            self.queued.borrow_mut().remove(&path);
            if self.is_loaded(&path) {
                continue;
            }
            match load_lazy_texture(&path) {
                Ok(tex) => {
                    self.lazy.borrow_mut().insert(path, tex);
                    loaded += 1;
                }
                Err(_) => {
                    self.lazy_failed.borrow_mut().insert(path);
                }
            }
        }
        if loaded > 0 {
            self.generation.set(self.generation.get().wrapping_add(1));
        }
        loaded
    }

    fn is_loaded(&self, path: &str) -> bool {
        self.tex.contains_key(path)
            || self.lazy.borrow().contains_key(path)
            || self.failed.iter().any(|p| *p == path)
            || self.lazy_failed.borrow().contains(path)
    }

    /// Textura con contorno oscuro cálido horneado; si no está horneada
    /// (p. ej. textura cargada al vuelo) devuelve la textura normal sin leer
    /// de disco durante el render.
    pub fn outlined(&self, path: &str) -> Option<Texture2D> {
        if let Some(tex) = self.outlined.borrow().get(path) {
            return Some(tex.clone());
        }
        self.get(path)
    }

    /// Devuelve la textura de `path` desde la caché (precargada o perezosa ya
    /// resuelta). Si aún no está cargada, la encola para `preload_pending` y
    /// devuelve `None`: nunca lee de disco durante el render.
    pub fn get(&self, path: &str) -> Option<Texture2D> {
        if let Some(tex) = self.tex.get(path) {
            return Some(tex.clone());
        }
        if let Some(tex) = self.lazy.borrow().get(path) {
            return Some(tex.clone());
        }
        if self.failed.iter().any(|p| *p == path) || self.lazy_failed.borrow().contains(path) {
            return None;
        }
        if self.queued.borrow_mut().insert(path.to_string()) {
            self.pending.borrow_mut().push(path.to_string());
        }
        None
    }

    pub fn missing(&self) -> Vec<&'static str> {
        self.failed.iter().copied().collect()
    }
}

/// Carga síncrona de una textura perezosa (fuera del render).
fn load_lazy_texture(path: &str) -> Result<Texture2D, String> {
    let full = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    let bytes = std::fs::read(path)
        .or_else(|_| std::fs::read(&full))
        .map_err(|e| e.to_string())?;
    let image = Image::from_file_with_format(&bytes, None).map_err(|e| e.to_string())?;
    let tex = Texture2D::from_image(&image);
    tex.set_filter(filter_for_path(path));
    Ok(tex)
}

/// Lee los bytes de una imagen PNG/TGA desde disco (ruta relativa o raíz del
/// proyecto) y la decodifica en CPU.
fn read_image_cpu(path: &str) -> Option<Image> {
    let full = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    let data = std::fs::read(path).or_else(|_| std::fs::read(&full)).ok()?;
    Image::from_file_with_format(&data, None).ok()
}

/// Genera los píxeles RGBA con margen y contorno oscuro alrededor de las
/// zonas opacas (`alpha > 28`). Función pura para poder probarla sin GPU.
#[allow(clippy::too_many_arguments)]
fn outline_rgba(
    w: u32,
    h: u32,
    src: &[[u8; 4]],
    pad: u32,
    radius: i32,
    outline: [u8; 4],
) -> Vec<[u8; 4]> {
    let pw = w + pad * 2;
    let ph = h + pad * 2;
    let mut out = vec![[0u8; 4]; (pw * ph) as usize];
    let opaque = |sx: i32, sy: i32| -> Option<u8> {
        if sx < 0 || sy < 0 || sx >= w as i32 || sy >= h as i32 {
            return None;
        }
        let px = src[sy as usize * w as usize + sx as usize];
        (px[3] > 28).then_some(px[3])
    };
    for py in 0..ph {
        for px in 0..pw {
            let sx = px as i32 - pad as i32;
            let sy = py as i32 - pad as i32;
            if let Some(alpha) = opaque(sx, sy) {
                let src_px = src[sy as usize * w as usize + sx as usize];
                out[py as usize * pw as usize + px as usize] =
                    [src_px[0], src_px[1], src_px[2], alpha];
                continue;
            }
            let mut best = 0u8;
            for dy in -radius..=radius {
                for dx in -radius..=radius {
                    let d = dx.abs().max(dy.abs());
                    if d == 0 || d > radius {
                        continue;
                    }
                    if let Some(a) = opaque(sx + dx, sy + dy) {
                        let strength = if d <= 1 { 210 } else { 120 };
                        let a = (a as u16 * strength as u16 / 255) as u8;
                        best = best.max(a);
                    }
                }
            }
            if best > 0 {
                out[py as usize * pw as usize + px as usize] =
                    [outline[0], outline[1], outline[2], best];
            }
        }
    }
    out
}

/// Construye la textura con contorno horneado en CPU a partir del PNG.
fn build_outline_texture(path: &str) -> Option<Texture2D> {
    let img = read_image_cpu(path)?;
    let (w, h) = (img.width() as u32, img.height() as u32);
    if w == 0 || h == 0 {
        return None;
    }
    let src = img.get_image_data();
    // Contorno cálido oscuro (marrón tinta) para separar la ficha del suelo.
    let pixels = outline_rgba(w, h, src, OUTLINE_PAD, 2, [30, 20, 14, 255]);
    let pw = (w + OUTLINE_PAD * 2) as u16;
    let ph = (h + OUTLINE_PAD * 2) as u16;
    let mut out = Image::gen_image_color(pw, ph, Color::new(0.0, 0.0, 0.0, 0.0));
    {
        let dst = out.get_image_data_mut();
        for (slot, px) in dst.iter_mut().zip(pixels.iter()) {
            *slot = *px;
        }
    }
    let tex = Texture2D::from_image(&out);
    tex.set_filter(filter_for_path(path));
    Some(tex)
}

/// Dibuja un PNG encajado en la casilla conservando proporción, o false.
pub fn draw_icon(assets: &Assets, path: &str, px: f32, py: f32, tile: f32) -> bool {
    draw_fit(assets, path, px, py, tile, tile)
}

/// Encaja un PNG en un rectángulo conservando proporción, centrado.
/// Devuelve false si no está cargado.
pub fn draw_fit(assets: &Assets, path: &str, px: f32, py: f32, w: f32, h: f32) -> bool {
    if let Some(tex) = assets.get(path) {
        let (tw, th) = (tex.width(), tex.height());
        if tw <= 0.0 || th <= 0.0 {
            return false;
        }
        let s = (w / tw).min(h / th);
        let (dw, dh) = (tw * s, th * s);
        draw_texture_ex(
            &tex,
            px + (w - dw) / 2.0,
            py + (h - dh) / 2.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(dw, dh)),
                ..Default::default()
            },
        );
        true
    } else {
        false
    }
}

/// Dibuja un sprite con contorno horneado (si existe) encajado en un
/// rectángulo, conservando su tamaño de arte original y admitiendo espejo
/// horizontal para la orientación de paso.
#[allow(clippy::too_many_arguments)]
pub fn draw_fit_outlined(
    assets: &Assets,
    path: &str,
    px: f32,
    py: f32,
    w: f32,
    h: f32,
    flip_x: bool,
    tint: Color,
) -> bool {
    let (tex, pad) = match assets.outlined(path) {
        Some(t) => (t, OUTLINE_PAD as f32),
        None => match assets.get(path) {
            Some(t) => (t, 0.0),
            None => return false,
        },
    };
    let (tw, th) = (tex.width(), tex.height());
    let base_w = (tw - pad * 2.0).max(1.0);
    let base_h = (th - pad * 2.0).max(1.0);
    if tw <= 0.0 || th <= 0.0 || w <= 0.0 || h <= 0.0 {
        return false;
    }
    // El tamaño se calcula con el arte sin el margen para que el sprite con
    // contorno ocupe la misma casilla que el original.
    let s = (w / base_w).min(h / base_h);
    let (dw, dh) = (tw * s, th * s);
    draw_texture_ex(
        &tex,
        px + (w - dw) / 2.0,
        py + (h - dh) / 2.0,
        tint,
        DrawTextureParams {
            dest_size: Some(vec2(dw, dh)),
            flip_x,
            ..Default::default()
        },
    );
    true
}

/// Igual que `draw_furniture_oriented` pero con contorno horneado para
/// muebles pequeños (ocupación de una casilla).
#[allow(clippy::too_many_arguments)]
pub fn draw_furniture_oriented_outlined(
    assets: &Assets,
    path: &str,
    px: f32,
    py: f32,
    fw: f32,
    fh: f32,
    quarter_turns: u8,
    tint: Color,
) -> bool {
    let (tex, pad) = match assets.outlined(path) {
        Some(t) => (t, OUTLINE_PAD as f32),
        None => match assets.get(path) {
            Some(t) => (t, 0.0),
            None => return false,
        },
    };
    let (tw, th) = (tex.width(), tex.height());
    let base_w = (tw - pad * 2.0).max(1.0);
    let base_h = (th - pad * 2.0).max(1.0);
    if tw <= 0.0 || th <= 0.0 || fw <= 0.0 || fh <= 0.0 {
        return false;
    }
    let q = quarter_turns % 4;
    let (uw, uh) = if q.is_multiple_of(2) {
        (fw, fh)
    } else {
        (fh, fw)
    };
    let scale = (uw / base_w).min(uh / base_h);
    let (dw, dh) = (tw * scale, th * scale);
    let cx = px + fw / 2.0;
    let cy = py + fh / 2.0;
    draw_texture_ex(
        &tex,
        cx - dw / 2.0,
        cy - dh / 2.0,
        tint,
        DrawTextureParams {
            dest_size: Some(vec2(dw, dh)),
            rotation: q as f32 * std::f32::consts::FRAC_PI_2,
            pivot: Some(vec2(cx, cy)),
            ..Default::default()
        },
    );
    true
}

/// Dibuja un mueble/objeto como bloque completo: su huella real es `fw × fh`
/// y la imagen se gira `quarter_turns` cuartos de vuelta en sentido horario
/// alrededor del centro, encajando dentro de la huella. Se usa en el editor
/// y en el render del mapa para que una pieza girada se vea igual antes y
/// después de colocarla.
#[allow(clippy::too_many_arguments)]
pub fn draw_furniture_oriented(
    assets: &Assets,
    path: &str,
    px: f32,
    py: f32,
    fw: f32,
    fh: f32,
    quarter_turns: u8,
    color: Color,
) -> bool {
    let Some(tex) = assets.get(path) else {
        return false;
    };
    let (tw, th) = (tex.width(), tex.height());
    if tw <= 0.0 || th <= 0.0 || fw <= 0.0 || fh <= 0.0 {
        return false;
    }
    let q = quarter_turns % 4;
    // Antes de girar, la imagen ocupa la huella con ancho y alto permutados
    // cuando el giro es de 90/270 grados; así el rectángulo girado encaja
    // exactamente en `fw × fh`.
    let (uw, uh) = if q.is_multiple_of(2) {
        (fw, fh)
    } else {
        (fh, fw)
    };
    let scale = (uw / tw).min(uh / th);
    let dw = tw * scale;
    let dh = th * scale;
    let cx = px + fw / 2.0;
    let cy = py + fh / 2.0;
    draw_texture_ex(
        &tex,
        cx - dw / 2.0,
        cy - dh / 2.0,
        color,
        DrawTextureParams {
            dest_size: Some(vec2(dw, dh)),
            rotation: q as f32 * std::f32::consts::FRAC_PI_2,
            pivot: Some(vec2(cx, cy)),
            ..Default::default()
        },
    );
    true
}

/// Dibuja un PNG en un rectángulo de píxeles (alias de `draw_fit`).
pub fn draw_icon_sized(assets: &Assets, path: &str, px: f32, py: f32, w: f32, h: f32) -> bool {
    draw_fit(assets, path, px, py, w, h)
}

/// Puerta: el arte ya es una barra horizontal a casilla completa.
/// Si el muro es vertical (`rotate`) se gira 90° para cubrir el hueco.
pub fn draw_door(assets: &Assets, path: &str, px: f32, py: f32, tile: f32, rotate: bool) -> bool {
    draw_door_sized(assets, path, px, py, tile, tile, rotate, WHITE)
}

/// Puerta de borde con tamaño libre (1x1 o 2x1 para puertas dobles) y tinte.
/// El PNG se estira a la huella, igual que `draw_door` en una casilla.
#[allow(clippy::too_many_arguments)]
pub fn draw_door_sized(
    assets: &Assets,
    path: &str,
    px: f32,
    py: f32,
    w: f32,
    h: f32,
    rotate: bool,
    color: Color,
) -> bool {
    if let Some(tex) = assets.get(path) {
        let (pre_w, pre_h) = if rotate { (h, w) } else { (w, h) };
        let cx = px + w / 2.0;
        let cy = py + h / 2.0;
        draw_texture_ex(
            &tex,
            cx - pre_w / 2.0,
            cy - pre_h / 2.0,
            color,
            DrawTextureParams {
                dest_size: Some(vec2(pre_w, pre_h)),
                rotation: if rotate {
                    std::f32::consts::FRAC_PI_2
                } else {
                    0.0
                },
                pivot: Some(vec2(cx, cy)),
                ..Default::default()
            },
        );
        true
    } else {
        false
    }
}

/// Puerta de borde: centra el arte en la unión entre dos casillas (nunca en
/// medio de una casilla). `edge_x/edge_y` es la esquina superior izquierda de
/// la casilla ancla; `dir` 0 = borde Este (vertical), 1 = borde Sur (horizontal).
#[allow(clippy::too_many_arguments)]
pub fn draw_edge_door(
    assets: &Assets,
    path: &str,
    edge_x: f32,
    edge_y: f32,
    tile: f32,
    dir: u8,
    double: bool,
    color: Color,
) -> bool {
    let (x, y, w, h) = if double {
        if dir == 0 {
            (edge_x + tile / 2.0, edge_y, tile, tile * 2.0)
        } else {
            (edge_x, edge_y + tile / 2.0, tile * 2.0, tile)
        }
    } else if dir == 0 {
        (edge_x + tile / 2.0, edge_y, tile, tile)
    } else {
        (edge_x, edge_y + tile / 2.0, tile, tile)
    };
    draw_door_sized(assets, path, x, y, w, h, dir == 0, color)
}

/// Mueble: encaja el PNG en su huella (ancho×alto en píxeles). Si la
/// orientación del arte (apaisado/vertical) es la contraria a la huella,
/// se rota 90° para que no salga aplastado.
pub fn draw_furniture(
    assets: &Assets,
    path: &str,
    px: f32,
    py: f32,
    fw: f32,
    fh: f32,
    quarter_turns: u8,
) -> bool {
    if let Some(tex) = assets.get(path) {
        let (tw, th) = (tex.width(), tex.height());
        if tw <= 0.0 || th <= 0.0 || fw <= 0.0 || fh <= 0.0 {
            return false;
        }
        let tex_landscape = tw > th * 1.2;
        let tex_portrait = th > tw * 1.2;
        let rect_landscape = fw > fh * 1.2;
        let rect_portrait = fh > fw * 1.2;
        // Giro base para encajar arte horizontal en una huella vertical (o
        // al revés), más los cuartos de vuelta pedidos por el mapa.
        let mismatch = (tex_landscape && rect_portrait) || (tex_portrait && rect_landscape);
        let base = if mismatch {
            -std::f32::consts::FRAC_PI_2
        } else {
            0.0
        };
        let rotation = base + quarter_turns as f32 * std::f32::consts::FRAC_PI_2;
        let (dw, dh) = if mismatch { (fh, fw) } else { (fw, fh) };
        let cx = px + fw / 2.0;
        let cy = py + fh / 2.0;
        draw_texture_ex(
            &tex,
            cx - dw / 2.0,
            cy - dh / 2.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(dw, dh)),
                rotation,
                pivot: Some(vec2(cx, cy)),
                ..Default::default()
            },
        );
        true
    } else {
        false
    }
}

#[cfg(test)]
mod outline_tests {
    use super::*;

    #[test]
    fn outline_adds_padding_and_dark_border_without_touching_sprite() {
        // Un único píxel opaco en el centro de una imagen 3x3.
        let mut src = vec![[0u8; 4]; 9];
        src[4] = [200, 100, 50, 255];
        let out = outline_rgba(3, 3, &src, 1, 1, [30, 20, 14, 255]);
        let pw = 5usize;
        // El píxel original se conserva en (2,2) del lienzo con margen.
        assert_eq!(out[2 * pw + 2], [200, 100, 50, 255]);
        // Los vecinos inmediatos reciben contorno oscuro.
        for idx in [pw + 2, 3 * pw + 2, 2 * pw + 1, 2 * pw + 3] {
            assert_eq!(out[idx][0], 30);
            assert_eq!(out[idx][1], 20);
            assert_eq!(out[idx][2], 14);
            assert!(out[idx][3] > 0);
        }
        // Las esquinas lejanas siguen transparentes.
        assert_eq!(out[0][3], 0);
    }

    #[test]
    fn texture_filter_is_chosen_per_asset_family() {
        assert!(matches!(
            filter_for_path("images/Markers/Token_A.png"),
            FilterMode::Nearest
        ));
        assert!(matches!(
            filter_for_path("images/Monsters/Goblin.png"),
            FilterMode::Linear
        ));
        assert!(matches!(
            filter_for_path("images/Tiles/Throne_room.png"),
            FilterMode::Linear
        ));
        assert!(matches!(
            filter_for_path("images/portada.png"),
            FilterMode::Linear
        ));
    }

    #[test]
    fn outline_extends_into_padding_at_image_edges() {
        let mut src = vec![[0u8; 4]; 4];
        src[0] = [10, 20, 30, 255];
        let out = outline_rgba(2, 2, &src, 1, 1, [30, 20, 14, 255]);
        let pw = 4usize;
        // El píxel original está en (1,1) y el margen superior/izquierdo se
        // rellena con contorno.
        assert_eq!(out[pw + 1], [10, 20, 30, 255]);
        assert!(out[0][3] > 0);
        assert_eq!(out[0][0], 30);
    }
}
