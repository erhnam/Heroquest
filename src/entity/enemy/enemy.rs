use crate::entity::Entity;
use crate::entity::shared::{Abilities, Combat, Identity, Position, Vitality};

#[derive(Debug, Clone, Copy)]
pub struct MonsterStats {
    pub name: &'static str,
    pub movement: u32,
    pub attack: u8,
    pub defense: u8,
    pub body: u8,
    pub mind: u8,
}

/// Tabla oficial de monstruos (docs/fuentes/sistema-base.md §6.1).
/// Movimiento / Ataque / Defensa / Cuerpo / Mente.
pub fn stats_for(race: &str) -> MonsterStats {
    match normalize_race(race).as_str() {
        "goblin" => MonsterStats {
            name: "Goblin",
            movement: 10,
            attack: 2,
            defense: 1,
            body: 1,
            mind: 1,
        },
        "orc" => MonsterStats {
            name: "Orco",
            movement: 8,
            attack: 3,
            defense: 2,
            body: 1,
            mind: 2,
        },
        "abomination" => MonsterStats {
            name: "Abominación",
            movement: 6,
            attack: 3,
            defense: 3,
            body: 2,
            mind: 3,
        },
        "skeleton" => MonsterStats {
            name: "Esqueleto",
            movement: 6,
            attack: 2,
            defense: 2,
            body: 1,
            mind: 0,
        },
        "zombie" => MonsterStats {
            name: "Zombi",
            movement: 5,
            attack: 2,
            defense: 3,
            body: 1,
            mind: 0,
        },
        "mummy" => MonsterStats {
            name: "Momia",
            movement: 4,
            attack: 3,
            defense: 4,
            body: 2,
            mind: 0,
        },
        "terrorwarrior" => MonsterStats {
            name: "Guerrero del Terror",
            movement: 7,
            attack: 4,
            defense: 4,
            body: 3,
            mind: 3,
        },
        "gargoyle" => MonsterStats {
            name: "Gárgola",
            movement: 6,
            attack: 4,
            defense: 5,
            body: 3,
            mind: 4,
        },
        "chaoswarrior" => MonsterStats {
            name: "Guerrero del Caos",
            movement: 7,
            attack: 4,
            defense: 4,
            body: 3,
            mind: 3,
        },
        "chaossorcerer" => MonsterStats {
            name: "Hechicero del Caos",
            movement: 6,
            attack: 2,
            defense: 2,
            body: 1,
            mind: 3,
        },
        "fimir" => MonsterStats {
            name: "Fimir",
            movement: 6,
            attack: 3,
            defense: 3,
            body: 2,
            mind: 3,
        },
        "ogrewarrior" => MonsterStats {
            name: "Guerrero Ogro",
            movement: 6,
            attack: 5,
            defense: 4,
            body: 5,
            mind: 1,
        },
        "ogrechampion" => MonsterStats {
            name: "Campeón Ogro",
            movement: 6,
            attack: 5,
            defense: 4,
            body: 6,
            mind: 1,
        },
        "ogrecommander" => MonsterStats {
            name: "Comandante Ogro",
            movement: 4,
            attack: 6,
            defense: 5,
            body: 6,
            mind: 2,
        },
        "ogrelord" => MonsterStats {
            name: "Señor Ogro",
            movement: 4,
            attack: 6,
            defense: 6,
            body: 10,
            mind: 5,
        },
        "ogremercenary" => MonsterStats {
            name: "Ogro Mercenario",
            movement: 8,
            attack: 4,
            defense: 4,
            body: 4,
            mind: 1,
        },
        "goblinarcher" => MonsterStats {
            name: "Goblin Arquero",
            movement: 10,
            attack: 2,
            defense: 1,
            body: 1,
            mind: 1,
        },
        "orcarcher" => MonsterStats {
            name: "Orco Arquero",
            movement: 8,
            attack: 3,
            defense: 2,
            body: 1,
            mind: 2,
        },
        "skeletonarcher" => MonsterStats {
            name: "Esqueleto Arquero",
            movement: 6,
            attack: 2,
            defense: 2,
            body: 1,
            mind: 0,
        },
        // Ejemplo de expansión: el oso polar de guerra ataca dos veces.
        "polarwarbear" | "osopolar" | "osopolardeguerra" => MonsterStats {
            name: "Oso Polar de Guerra",
            movement: 8,
            attack: 4,
            defense: 3,
            body: 3,
            mind: 1,
        },
        "yeti" => MonsterStats {
            name: "Yeti",
            movement: 8,
            attack: 3,
            defense: 3,
            body: 5,
            mind: 2,
        },
        "magicguard" => MonsterStats {
            name: "Guardia Mágico",
            movement: 8,
            attack: 4,
            defense: 4,
            body: 3,
            mind: 3,
        },
        "assassin" => MonsterStats {
            name: "Asesino",
            movement: 10,
            attack: 5,
            defense: 3,
            body: 2,
            mind: 3,
        },
        "elfwarrior" => MonsterStats {
            name: "Guerrero Élfico",
            movement: 6,
            attack: 4,
            defense: 3,
            body: 3,
            mind: 2,
        },
        "elfarcher" => MonsterStats {
            name: "Arquero Élfico",
            movement: 6,
            attack: 4,
            defense: 2,
            body: 3,
            mind: 2,
        },
        "gremlin" => MonsterStats {
            name: "Gremlin de Hielo",
            movement: 10,
            attack: 2,
            defense: 3,
            body: 3,
            mind: 3,
        },
        "sectario" => MonsterStats {
            name: "Sectario del Terror",
            movement: 7,
            attack: 2,
            defense: 2,
            body: 1,
            mind: 2,
        },
        // Delthrak: tabla "Monstruos de la jungla" (docs/fuentes/nuevos-heroes-delthrak.md).
        "blightcrawler" => MonsterStats {
            name: "Araña de la Maldición",
            movement: 7,
            attack: 4,
            defense: 4,
            body: 3,
            mind: 4,
        },
        "blightweaver" => MonsterStats {
            name: "Sectario de la Maldición",
            movement: 7,
            attack: 2,
            defense: 2,
            body: 1,
            mind: 2,
        },
        "giantape" => MonsterStats {
            name: "Simio Gigante",
            movement: 8,
            attack: 4,
            defense: 3,
            body: 7,
            mind: 5,
        },
        "raptor" => MonsterStats {
            name: "Raptor",
            movement: 8,
            attack: 3,
            defense: 2,
            body: 2,
            mind: 3,
        },
        "serpent" => MonsterStats {
            name: "Serpiente",
            movement: 8,
            attack: 4,
            defense: 3,
            body: 6,
            mind: 3,
        },
        "skullblight" => MonsterStats {
            name: "Calavera de la Maldición",
            movement: 6,
            attack: 3,
            defense: 2,
            body: 2,
            mind: 0,
        },
        "engendro" => MonsterStats {
            name: "Engendro",
            movement: 3,
            attack: 0,
            defense: 0,
            body: 1,
            mind: 0,
        },
        "stonesentry" => MonsterStats {
            name: "Centinela de Piedra",
            movement: 6,
            attack: 3,
            defense: 2,
            body: 2,
            mind: 0,
        },
        "forgeheart" => MonsterStats {
            name: "Gólem Corazón de Forja",
            movement: 8,
            attack: 5,
            defense: 5,
            body: 5,
            mind: 0,
        },
        "arcanemummy" => MonsterStats {
            name: "Momia Arcana",
            movement: 6,
            attack: 4,
            defense: 4,
            body: 4,
            mind: 0,
        },
        "reservoirguardian" => MonsterStats {
            name: "Guardián del Estanque",
            movement: 6,
            attack: 5,
            defense: 4,
            body: 3,
            mind: 0,
        },
        "tendril" => MonsterStats {
            name: "Zarzillo",
            movement: 6,
            attack: 3,
            defense: 2,
            body: 2,
            mind: 0,
        },
        "crystalcore" => MonsterStats {
            name: "Núcleo de cristal",
            movement: 0,
            attack: 0,
            defense: 0,
            body: 6,
            mind: 0,
        },
        "wolf" | "giantwolf" | "lobogigante" => MonsterStats {
            name: "Lobo Gigante",
            movement: 9,
            attack: 6,
            defense: 3,
            body: 5,
            mind: 1,
        },
        "specter" | "spectre" | "espectro" => MonsterStats {
            name: "Espectro",
            movement: 8,
            attack: 3,
            defense: 3,
            body: 1,
            mind: 0,
        },
        "archimage" => MonsterStats {
            name: "Archimago",
            movement: 6,
            attack: 3,
            defense: 3,
            body: 4,
            mind: 5,
        },
        "artificier" => MonsterStats {
            name: "Artificiero",
            movement: 6,
            attack: 3,
            defense: 3,
            body: 2,
            mind: 3,
        },
        "balrog" => MonsterStats {
            name: "Balrog",
            movement: 6,
            attack: 5,
            defense: 5,
            body: 6,
            mind: 6,
        },
        "banshee" => MonsterStats {
            name: "Banshee",
            movement: 8,
            attack: 3,
            defense: 3,
            body: 2,
            mind: 4,
        },
        "beastlord" => MonsterStats {
            name: "Señor de las Bestias",
            movement: 8,
            attack: 4,
            defense: 4,
            body: 5,
            mind: 4,
        },
        "beastshaman" => MonsterStats {
            name: "Chamán de las Bestias",
            movement: 7,
            attack: 2,
            defense: 2,
            body: 2,
            mind: 4,
        },
        "beholder" => MonsterStats {
            name: "Beholder",
            movement: 6,
            attack: 4,
            defense: 4,
            body: 5,
            mind: 5,
        },
        "cyclops" => MonsterStats {
            name: "Cíclope",
            movement: 6,
            attack: 4,
            defense: 4,
            body: 4,
            mind: 2,
        },
        "dragon" => MonsterStats {
            name: "Dragón",
            movement: 9,
            attack: 6,
            defense: 6,
            body: 5,
            mind: 4,
        },
        "dreadcultist" => MonsterStats {
            name: "Cultista del Terror",
            movement: 7,
            attack: 2,
            defense: 2,
            body: 1,
            mind: 2,
        },
        "frozenhorror" => MonsterStats {
            name: "Horror Congelado",
            movement: 8,
            attack: 5,
            defense: 4,
            body: 6,
            mind: 4,
        },
        "ghoul" => MonsterStats {
            name: "Ghoul",
            movement: 7,
            attack: 2,
            defense: 3,
            body: 1,
            mind: 2,
        },
        "giantspider" => MonsterStats {
            name: "Araña Gigante",
            movement: 7,
            attack: 3,
            defense: 3,
            body: 2,
            mind: 1,
        },
        "spider" => MonsterStats {
            name: "Araña",
            movement: 7,
            attack: 2,
            defense: 3,
            body: 1,
            mind: 1,
        },
        "golem" => MonsterStats {
            name: "Gólem de Piedra",
            movement: 6,
            attack: 4,
            defense: 4,
            body: 4,
            mind: 0,
        },
        "highmage" => MonsterStats {
            name: "Alto Mago",
            movement: 6,
            attack: 3,
            defense: 2,
            body: 3,
            mind: 5,
        },
        "insatiable" => MonsterStats {
            name: "Insaciable",
            movement: 6,
            attack: 4,
            defense: 3,
            body: 5,
            mind: 3,
        },
        "kraken" => MonsterStats {
            name: "Kraken",
            movement: 6,
            attack: 5,
            defense: 5,
            body: 6,
            mind: 4,
        },
        "liche" => MonsterStats {
            name: "Liche",
            movement: 6,
            attack: 4,
            defense: 4,
            body: 4,
            mind: 5,
        },
        "lizardmanwarrior" => MonsterStats {
            name: "Guerrero Lagarto",
            movement: 8,
            attack: 3,
            defense: 3,
            body: 2,
            mind: 2,
        },
        "lizardmanspear" => MonsterStats {
            name: "Lancero Lagarto",
            movement: 8,
            attack: 3,
            defense: 3,
            body: 2,
            mind: 2,
        },
        "medusa" => MonsterStats {
            name: "Medusa",
            movement: 6,
            attack: 3,
            defense: 3,
            body: 3,
            mind: 4,
        },
        "minotaur" => MonsterStats {
            name: "Minotauro",
            movement: 8,
            attack: 4,
            defense: 4,
            body: 5,
            mind: 1,
        },
        "nazgul" => MonsterStats {
            name: "Nazgul",
            movement: 8,
            attack: 5,
            defense: 4,
            body: 4,
            mind: 5,
        },
        "nigromante" => MonsterStats {
            name: "Nigromante",
            movement: 6,
            attack: 2,
            defense: 2,
            body: 3,
            mind: 5,
        },
        "orcshaman" => MonsterStats {
            name: "Chamán Orco",
            movement: 6,
            attack: 2,
            defense: 2,
            body: 2,
            mind: 4,
        },
        "skeletonwarrior" => MonsterStats {
            name: "Guerrero Esqueleto",
            movement: 6,
            attack: 3,
            defense: 2,
            body: 2,
            mind: 0,
        },
        "stonetroll" => MonsterStats {
            name: "Troll de Piedra",
            movement: 6,
            attack: 4,
            defense: 4,
            body: 5,
            mind: 1,
        },
        "stormmaster" => MonsterStats {
            name: "Señor de la Tormenta",
            movement: 7,
            attack: 3,
            defense: 3,
            body: 3,
            mind: 4,
        },
        "taumaturga" => MonsterStats {
            name: "Taumaturga",
            movement: 6,
            attack: 2,
            defense: 2,
            body: 2,
            mind: 5,
        },
        "tiamat" => MonsterStats {
            name: "Tiamat",
            movement: 9,
            attack: 6,
            defense: 6,
            body: 8,
            mind: 6,
        },
        "trollcavern" => MonsterStats {
            name: "Troll de la Caverna",
            movement: 7,
            attack: 4,
            defense: 4,
            body: 5,
            mind: 2,
        },
        "wendigo" => MonsterStats {
            name: "Wendigo",
            movement: 8,
            attack: 4,
            defense: 4,
            body: 4,
            mind: 3,
        },
        "wraith" => MonsterStats {
            name: "Espectro Funesto",
            movement: 8,
            attack: 3,
            defense: 3,
            body: 2,
            mind: 0,
        },
        "terrorapparition" => MonsterStats {
            name: "Aparición del Terror",
            movement: 9,
            attack: 6,
            defense: 4,
            body: 5,
            mind: 5,
        },
        "saprolite" => MonsterStats {
            name: "Saprolito",
            movement: 6,
            attack: 3,
            defense: 3,
            body: 4,
            mind: 2,
        },
        "giantserpent" => MonsterStats {
            name: "Serpiente Gigante",
            movement: 8,
            attack: 5,
            defense: 3,
            body: 6,
            mind: 3,
        },
        "crossbowman" => MonsterStats {
            name: "Ballestero",
            movement: 6,
            attack: 3,
            defense: 3,
            body: 2,
            mind: 2,
        },
        "halberdier" => MonsterStats {
            name: "Alabardera",
            movement: 6,
            attack: 3,
            defense: 3,
            body: 2,
            mind: 2,
        },
        "swordman" => MonsterStats {
            name: "Espadachín",
            movement: 5,
            attack: 4,
            defense: 5,
            body: 2,
            mind: 2,
        },
        "scout" => MonsterStats {
            name: "Exploradora Mercenaria",
            movement: 9,
            attack: 2,
            defense: 3,
            body: 2,
            mind: 2,
        },
        "skaven" => MonsterStats {
            name: "Skaven",
            movement: 8,
            attack: 3,
            defense: 3,
            body: 2,
            mind: 2,
        },
        _ => MonsterStats {
            name: "Monstruo",
            movement: 6,
            attack: 2,
            defense: 2,
            body: 1,
            mind: 1,
        },
    }
}

/// Razas con ficha propia en el catálogo de monstruos. Se usa para validar
/// secciones de mapa como `[REFUERZOS]` y acciones `spawn` de efectos.
pub fn is_known_race(race: &str) -> bool {
    stats_for(race).name != "Monstruo"
}

/// ¿Es un Muerto Viviente a los efectos del Filo del Espíritu y demás armas
/// que añaden dados contra no muertos? Incluye esqueletos (también arqueros y
/// guerreros), zombis, momias (incluida la Momia Arcana), espectros, espectros
/// funestos, apariciones del Terror y calaveras de la Maldición.
pub fn is_undead_race(race: &str) -> bool {
    matches!(
        normalize_race(race).as_str(),
        "skeleton"
            | "skeletonarcher"
            | "skeletonwarrior"
            | "zombie"
            | "mummy"
            | "arcanemummy"
            | "specter"
            | "wraith"
            | "terrorapparition"
            | "skullblight"
    )
}

pub fn normalize_race(race: &str) -> String {
    match race
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '_', '-'], "")
        .as_str()
    {
        "goblin" => "goblin".into(),
        "orc" | "orco" => "orc".into(),
        "abomination" | "abominacion" | "abominación" => "abomination".into(),
        "skeleton" | "esqueleto" => "skeleton".into(),
        "zombie" | "zombi" => "zombie".into(),
        "mummy" | "momia" => "mummy".into(),
        "terrorwarrior" | "guerrerodelterror" => "terrorwarrior".into(),
        "chaos" | "chaoswarrior" | "guerrerodelcaos" => "chaoswarrior".into(),
        "chaossorcerer" | "hechicerodelcaos" => "chaossorcerer".into(),
        "gargoyle" | "gargola" | "gárgola" => "gargoyle".into(),
        "fimir" => "fimir".into(),
        "ogrewarrior" | "guerreroogro" => "ogrewarrior".into(),
        "ogrechampion" | "campeonogro" | "campeónogro" => "ogrechampion".into(),
        "ogrecommander" | "comandanteogro" => "ogrecommander".into(),
        "ogrelord" | "senorogro" | "señorogro" => "ogrelord".into(),
        "goblinarcher" | "goblinarquero" => "goblinarcher".into(),
        "orcarcher" | "orcoarquero" => "orcarcher".into(),
        "skeletonarcher" | "esqueletoarquero" => "skeletonarcher".into(),
        "ogremercenary" | "ogromercenario" => "ogremercenary".into(),
        "polarwarbear" | "osopolar" | "osopolardeguerra" => "polarwarbear".into(),
        "yeti" => "yeti".into(),
        "magicguard" | "guardiamagico" | "guardiamágico" | "magicguardian" => "magicguard".into(),
        "assassin" | "asesino" | "asesina" => "assassin".into(),
        "elfwarrior" | "elvishwarrior" | "elvenwarrior" | "guerreroelfico" | "guerreroélfico" => {
            "elfwarrior".into()
        }
        "elfarcher" | "elvisharcher" | "elvenarcher" | "arqueroelfico" | "arqueroélfico" => {
            "elfarcher".into()
        }
        "gremlin" | "gremlindehielo" | "gremlinice" => "gremlin".into(),
        "sectario" | "sectariodelterror" => "sectario".into(),
        "blightcrawler"
        | "arañadelamaldicion"
        | "arañadelamaldición"
        | "aranadelamaldicion"
        | "aranadelamaldición" => "blightcrawler".into(),
        "blightweaver" | "sectariodelamaldicion" | "sectariodelamaldición" => {
            "blightweaver".into()
        }
        "giantape" | "simiogigante" | "ape" => "giantape".into(),
        "raptor" => "raptor".into(),
        "serpent" | "serpiente" => "serpent".into(),
        "skullblight" | "calaveradelamaldicion" | "calaveradelamaldición" => "skullblight".into(),
        "engendro" | "spawnling" => "engendro".into(),
        "stonesentry" | "centineladepiedra" | "sentineladepiedra" => "stonesentry".into(),
        "forgeheart"
        | "golemcorazonddeforja"
        | "golemcorazónddeforja"
        | "golemcorazondforja"
        | "golemcorazóndforja" => "forgeheart".into(),
        "arcanemummy" | "momiaarcana" | "momiasarcanas" => "arcanemummy".into(),
        "reservoirguardian" | "guardiandelestanque" | "guardiándelestanque" => {
            "reservoirguardian".into()
        }
        "tendril" | "zarzillo" | "zarcillo" => "tendril".into(),
        "crystalcore" | "nucleodecristal" | "núcleodecristal" => "crystalcore".into(),
        "wolf" | "giantwolf" | "lobogigante" => "wolf".into(),
        "specter" | "spectre" | "espectro" | "fantasma" => "specter".into(),
        "archimago" | "archimage" => "archimage".into(),
        "artificiero" | "artificier" => "artificier".into(),
        "balrog" => "balrog".into(),
        "banshee" | "banshi" => "banshee".into(),
        "beastlord" | "senordelasbestias" | "señordelasbestias" => "beastlord".into(),
        "beastshaman" | "chamandelasbestias" | "chamándelasbestias" => "beastshaman".into(),
        "beholder" | "observador" => "beholder".into(),
        "cyclops" | "ciclope" | "cíclope" => "cyclops".into(),
        "dragon" | "dragón" => "dragon".into(),
        "dreadcultist" | "cultist" | "cultistadelterror" => "dreadcultist".into(),
        "frozenhorror" | "horrorcongelado" => "frozenhorror".into(),
        "ghoul" | "gul" => "ghoul".into(),
        "giantspider" | "aranagigante" | "arañagigante" => "giantspider".into(),
        "spider" | "arana" | "araña" => "spider".into(),
        "golem" | "gólem" | "golemdepiedra" | "gólemdepiedra" => "golem".into(),
        "highmage" | "altomago" => "highmage".into(),
        "insatiable" | "insaciable" => "insatiable".into(),
        "kraken" => "kraken".into(),
        "liche" | "lich" => "liche".into(),
        "lizardmanwarrior" | "lizardman" | "guerrerolagarto" | "hombreslagarto" => {
            "lizardmanwarrior".into()
        }
        "lizardmanspear" | "lancerolagarto" => "lizardmanspear".into(),
        "medusa" => "medusa".into(),
        "minotaur" | "minotauro" => "minotaur".into(),
        "nazgul" | "nazgûl" => "nazgul".into(),
        "nigromante" | "necromancer" | "necromante" => "nigromante".into(),
        "orcshaman" | "orcochaman" | "orcochamán" | "ogreshaman" | "chamanorco" | "chamánorco" => {
            "orcshaman".into()
        }
        "skeletonwarrior" | "esqueletoguerrero" | "guerreroesqueleto" => "skeletonwarrior".into(),
        "stonetroll" | "troll" | "trolldepiedra" => "stonetroll".into(),
        "stormmaster" | "senordelatormenta" | "señordelatormenta" => "stormmaster".into(),
        "taumaturga" | "thaumaturge" => "taumaturga".into(),
        "tiamat" => "tiamat".into(),
        "trollcavern" | "trolldecaverna" | "trolldelacaverna" => "trollcavern".into(),
        "wendigo" => "wendigo".into(),
        "wraith" | "espectrofunesto" => "wraith".into(),
        "terrorapparition" | "apariciondelterror" | "aparicióndelterror" => {
            "terrorapparition".into()
        }
        "saprolite" | "saprolito" => "saprolite".into(),
        "giantserpent" | "serpientegigante" => "giantserpent".into(),
        "crossbowman" | "ballestero" => "crossbowman".into(),
        "halberdier" | "alabardera" | "alabardero" => "halberdier".into(),
        "swordman" | "espadachin" | "espadachín" => "swordman".into(),
        "scout" | "exploradoramercenaria" | "mercenaria" => "scout".into(),
        "skaven" | "ratahombre" => "skaven".into(),
        other => other.to_string(),
    }
}

pub fn display_role(class: &str) -> &'static str {
    match class.trim().to_ascii_lowercase().as_str() {
        "archer" | "arquero" => "Arquero",
        "warrior" | "guerrero" => "Guerrero",
        "mage" | "sorcerer" | "hechicero" => "Hechicero",
        "minion" | "esbirro" => "",
        _ => "",
    }
}

/// Habilidades de expansión por criatura.
pub fn abilities_for(race: &str, class: &str) -> Abilities {
    let mut abilities = Abilities::monster();
    match normalize_race(race).as_str() {
        "polarwarbear" => {
            abilities.extra_attacks = 1; // garra + maza: dos ataques por turno
        }
        "gargoyle" => {
            abilities.can_cross_pits = true;
        }
        "orcarcher" | "skeletonarcher" => {
            abilities.ranged = true;
            abilities.range = 6;
        }
        "blightcrawler" => {
            abilities.spawner = true;
            abilities.agile = true;
            abilities.poisonous = true;
        }
        "blightweaver" => {
            // Conoce Canalizar el Terror y Agarre Trepador (se cargan abajo).
        }
        "giantape" => abilities.agile = true,
        "raptor" => abilities.cunning_strategist = true,
        "serpent" => {
            abilities.spawner = true;
            abilities.poisonous = true;
        }
        "skullblight" => abilities.grasping_roots = true,
        "engendro" => {
            abilities.agile = true;
            abilities.poisonous = true;
            abilities.small = true;
        }
        "stonesentry" => {
            abilities.ranged = true;
            abilities.range = 99;
        }
        "forgeheart" => {
            abilities.forge_breath = true;
        }
        "tendril" => {
            abilities.poisonous = true;
            abilities.grasping_roots = true;
            abilities.can_attack_diagonal = true;
        }
        // La Luna del Terror / La Caída del Caballero: los Espectros y las
        // Apariciones del Terror son etéreos.
        "specter" | "terrorapparition" => abilities.ethereal = true,
        // Los Lobos (y aliados animales equivalentes) pueden atacar en diagonal.
        "wolf" => abilities.can_attack_diagonal = true,
        _ => {}
    }
    if matches!(
        class.trim().to_ascii_lowercase().as_str(),
        "archer" | "arquero"
    ) {
        abilities.ranged = true;
        abilities.range = 6;
    }
    abilities
}

/// Hechizos de Terror iniciales por monstruo. El Hechicero del Caos y la
/// Gárgola jefa lanzan magia; el resto no.
pub fn starting_terror_spells(race: &str, class: &str) -> Vec<crate::game::TerrorSpell> {
    use crate::game::terror;
    let key = normalize_race(race);
    if key == "chaossorcerer" {
        return terror::chaos_sorcerer_spells();
    }
    if key == "gargoyle"
        && matches!(
            class.trim().to_ascii_lowercase().as_str(),
            "mage" | "sorcerer" | "hechicero" | "jefe" | "boss"
        )
    {
        return terror::gargoyle_spells();
    }
    if key == "blightweaver" {
        return ["Canalizar el Terror", "Agarre Trepador"]
            .into_iter()
            .filter_map(terror::by_name)
            .collect();
    }
    if key == "arcanemummy" {
        return ["Canalizar el Terror", "Agarre Trepador", "Bola de Fuego"]
            .into_iter()
            .filter_map(terror::by_name)
            .collect();
    }
    if key == "specter" || key == "terrorapparition" {
        // Cada Espectro puede lanzar Canalizar el Terror siempre que quiera
        // (una vez por turno, sin consumir el uso de la misión).
        return ["Canalizar el Terror"]
            .into_iter()
            .filter_map(terror::by_name)
            .map(terror::TerrorSpell::at_will)
            .collect();
    }
    Vec::new()
}

pub fn new_enemy(
    race: &str,
    class: &str,
    _weapon: Option<crate::entity::shared::Weapon>,
    position: Position,
    room_id: u32,
) -> Entity {
    let stats = stats_for(race);
    let role = display_role(class);
    let name = if role.is_empty() {
        stats.name.to_string()
    } else {
        format!("{} {}", stats.name, role)
    };
    let terror_spells = starting_terror_spells(race, class);

    Entity {
        id: crate::entity::EntityId(0),
        entity_type: crate::entity::EntityType::Enemy,
        identity: Identity::new(name, race, class),
        combat: Combat {
            attack: stats.attack,
            defense: stats.defense,
        },
        vitality: Vitality::new(stats.body, stats.mind),
        position,
        escape_to: None,
        weapons: Vec::new(),
        weapon: None, // los monstruos atacan con habilidad natural
        spells: Vec::new(),
        spell_used: Vec::new(),
        abilities: abilities_for(race, class),
        modifiers: Vec::new(),
        fixed_movement: stats.movement,
        room_id,
        active: false,
        in_pit: false,
        ice_fallen: false,
        has_tools: false,
        carrying_mine_gold: false,
        direct_loot: false,
        loot_gold: 0,
        loot_weapon: None,
        loot_artifacts: Vec::new(),
        dormant: false,
        only_spirit_blade: false,
        vulnerable_fire: false,
        vulnerable_dagger: false,
        stunned_turns: 0,
        paralysis_immune_turns: 0,
        mind_locked_by: None,
        mind_lock_break_pending: false,
        breath_used: false,
        spawnlings: 0,
        rope_rolled: false,
        off_balance: false,
        pool_used: false,
        pool_bonus_mind: false,
        pool_bonus_body: false,
        owned_by: None,
        merc_card_id: None,
        war_horn_used: false,
        horn_ordered: false,
        rescue_flag: None,
        avoid_key: None,
        fire_ring_uses: 0,
        raptor_called: false,
        raptor_disabled_missions: 0,
        attack_blocked: false,
        sacrificed: false,
        boss_phases: Vec::new(),
        phase_index: 0,
        spell_blocked_turns: 0,
        magic_mirror_ready: false,
        blind_attack_count: 0,
        gold: 0,
        potions: Vec::new(),
        scrolls: Vec::new(),
        artifacts: Vec::new(),
        keys: Vec::new(),
        armor_items: Vec::new(),
        stored_armor: Vec::new(),
        abrojos: 0,
        smoke_bombs: 0,
        stimulant_salts: 0,
        smoked: false,
        passed_squares: Vec::new(),
        reagents: Vec::new(),
        reagent_case_uses: 0,
        capa_elfica_uses: 0,
        trapped_forever: false,
        air_walk: false,
        phoenix_ashes_used: false,
        alba_shield_used: false,
        shadow_cloak_used: false,
        shadow_walk: false,
        shadow_walk_ready: false,
        rabbit_boots_used: false,
        healing_bracelet_used: false,
        dust_next_turn: false,
        tome_used: false,
        fortuna_reroll_used: false,
        ghost_blade_used: false,
        telekinesis_used: false,
        dedo_anillo_used: false,
        esfera_celestial_uses: 0,
        varita_hueso_used: false,
        baculo_ancestral_uses: 0,
        vial_unguento_charges: 0,
        water_orbs: 0,
        water_air: 0,
        water_breathing: false,
        water_damage_to_mind: false,
        water_movement_bonus: false,
        blue_chimney_used: false,
        skeleton_controlled: false,
        ring_spell: None,
        ring_spell_extra_used: false,
        spells_cast_this_turn: 0,
        holy_water: 0,
        feared: false,
        cowering: false,
        sleeping: false,
        dominated: false,
        dominated_by: None,
        fog: false,
        fog_deferred: false,
        phase_walls: false,
        phase_walls_deferred: false,
        double_move: false,
        valour: 0,
        valour_breaks_no_los: false,
        vanish_active: false,
        paralyzed_turns: 0,
        furia_sigmar: false,
        sigmar_attack: false,
        sigmar_attack_caster: None,
        sigmar_defense: false,
        sigmar_defense_caster: None,
        stun_immune: false,
        in_trapdoor: false,
        rock_skin: false,
        demon_form: false,
        slowed_by: None,
        bear_form: false,
        dark_wings: false,
        dark_wings_teleport_pending: false,
        bear_ward: None,
        embraced: false,
        embraced_by: None,
        tangled: false,
        counter_air: false,
        stone_skin: false,
        monk_styles_exhausted: [false; 4],
        monk_technique_used: false,
        monk_delayed_damage: 0,
        attack_reroll_ready: false,
        dexterity_ready: false,
        double_damage_attack: false,
        battle_fury: false,
        frozen_skin: false,
        spell_shield: false,
        dread_lights: false,
        werewolf: false,
        cold_damage_taken: 0,
        warmth_used: false,
        spider_steps: false,
        poisoned: false,
        wisdom_used: false,
        parry_ready: false,
        challenge_armed: false,
        tenacity_available: false,
        jaguar_reflex_used: false,
        precise_shot_used: false,
        lethal_strike_ready: false,
        sacred_mask_used: false,
        sacred_mask_active: false,
        hypnotized: false,
        opportunity_used: false,
        offhand_used: false,
        bandolier: false,
        time_stop: false,
        regression_pending: false,
        deep_sleep: false,
        mirror_image: false,
        terror_spells: terror_spells.clone(),
        terror_used: vec![false; terror_spells.len()],
        terror_charges: Vec::new(),
    }
}
