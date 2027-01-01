use crate::entity::Entity;
use crate::entity::shared::spell::{self, Spell};
use crate::entity::shared::weapon::{Weapon, broad_sword, by_name, dagger, short_sword};
use crate::entity::shared::{Abilities, Combat, Identity, Position, Vitality};

/// Ficha de una clase de héroe jugable, incluyendo expansiones.
/// `special` describe la habilidad propia en lenguaje de reglas; el motor la
/// refleja con `abilities`, hechizos y arma inicial.
#[derive(Debug, Clone)]
pub struct HeroArchetype {
    pub class: &'static str,
    pub display: &'static str,
    pub body: u8,
    pub mind: u8,
    pub defense: u8,
    pub special: &'static str,
}

pub const HERO_ARCHETYPES: &[HeroArchetype] = &[
    HeroArchetype {
        class: "Barbarian",
        display: "Bárbaro",
        body: 8,
        mind: 2,
        defense: 2,
        special: "El más fuerte cuerpo a cuerpo. Empieza con Espada Ancha (3 dados).",
    },
    HeroArchetype {
        class: "Dwarf",
        display: "Enano",
        body: 7,
        mind: 3,
        defense: 2,
        special: "Desactiva trampas sin Conjunto de Herramientas.",
    },
    HeroArchetype {
        class: "Elfo",
        display: "Elfo",
        body: 6,
        mind: 4,
        defense: 2,
        special: "Guerrero y hechicero: elige cada misión un grupo elemental (3 hechizos) o 3 hechizos élficos.",
    },
    HeroArchetype {
        class: "Mage",
        display: "Mago",
        body: 4,
        mind: 6,
        defense: 2,
        special: "Maestro arcano: recibe los grupos elementales que no elija el Elfo. Sin armadura ni armas grandes.",
    },
    HeroArchetype {
        class: "Knight",
        display: "Caballero",
        body: 7,
        mind: 2,
        defense: 3,
        special: "1. Parada con Escudo (cancela daño a adyacente) · 2. Reto (el errante va a por él) · 3. Tenacidad (sobrevive a 0 con 1 PC). Con escudo.",
    },
    HeroArchetype {
        class: "Rogue",
        display: "Pícara",
        body: 5,
        mind: 4,
        defense: 2,
        special: "Ambidiestra: 1/turno, ataque extra con Daga tras atacar con Espada Corta o Daga. Ataque de Oportunidad: +1 dado contra un monstruo junto a otro Héroe. Movilidad de Combate: atraviesa casillas de monstruos sin ser vista. Solo dagas, ballesta y cuero.",
    },
    HeroArchetype {
        class: "Monk",
        display: "Monje",
        body: 6,
        mind: 4,
        defense: 3,
        special: "Combate sin armas (+1 dado). Estilos Elementales (Aire, Tierra, Agua y Fuego): una técnica por turno; al usarla su estilo se agota; Fuego exige agotar antes Aire, Tierra y Agua; sin monstruos en la línea de visión al inicio del turno se recuperan todos.",
    },
    HeroArchetype {
        class: "Bard",
        display: "Bardo",
        body: 5,
        mind: 4,
        defense: 2,
        special: "Ligero (+1 defensa sin escudo ni metal). Cuento (+1 aliado), Cuna (duerme), Curativa (cura 2 a visibles). Estoque inicial.",
    },
    HeroArchetype {
        class: "Druid",
        display: "Druida",
        body: 6,
        mind: 4,
        defense: 2,
        special: "Sin metal. Cambio de Forma (+1 ataque/defensa), Fuerza Vital (cura 4), Hada (revela trampas y puertas).",
    },
    HeroArchetype {
        class: "Warlock",
        display: "Bruja",
        body: 4,
        mind: 5,
        defense: 2,
        special: "Cuenta como Mago. Forma Demoníaca (+1, ignora fosos), Miedo (a 1 dado), Alas Oscuras (anula daño). Varita inicial.",
    },
    HeroArchetype {
        class: "WarriorPriest",
        display: "Sacerdote Guerrero",
        body: 6,
        mind: 4,
        defense: 2,
        special: "Plegarias (elige 3 al empezar): Imposición, Furia, Restauración, Luz, Rectitud, Justicia y Oración. Solo armas contundentes; no cascos.",
    },
    HeroArchetype {
        class: "Berserker",
        display: "Berserker",
        body: 9,
        mind: 2,
        defense: 2,
        special: "Furia: +1 dado de ataque cuando está herido. Empieza con Espada Ancha.",
    },
    HeroArchetype {
        class: "Explorer",
        display: "Amazona",
        body: 7,
        mind: 3,
        defense: 2,
        special: "Lanza de Guerra (3 dados, diagonal) · Danza de combate (mover antes y después de la acción) · Reflejos de Jaguar (1/misión: esquiva un ataque cuerpo a cuerpo) · Resuelve trampas al pisarlas.",
    },
    HeroArchetype {
        class: "Ranger",
        display: "Elfa Exploradora",
        body: 6,
        mind: 5,
        defense: 2,
        special: "Ataque Múltiple (3 veces a uno o a 3 objetivos), Tiro Preciso y Golpe Letal (1/misión cada uno) · Arco Élfico · Máscara Sagrada.",
    },
];

pub fn archetype(class: &str) -> Option<&'static HeroArchetype> {
    let key = normalize_class(class);
    HERO_ARCHETYPES.iter().find(|a| a.class == key)
}

/// Normaliza la clase del héroe (acepta español e inglés y clases de expansión).
pub fn normalize_class(class: &str) -> String {
    match class.trim().to_ascii_lowercase().as_str() {
        "barbarian" | "bárbaro" | "barbaro" | "bárbara" | "barbara" => "Barbarian".into(),
        "dwarf" | "dwarven" | "enano" | "enana" => "Dwarf".into(),
        "elf" | "elfa" | "elda" | "elfo" => "Elfo".into(),
        "mage" | "wizard" | "mago" | "maga" => "Mage".into(),
        "knight" | "caballero" => "Knight".into(),
        "rogue" | "picara" | "pícara" | "picaro" | "pícaro" | "ladron" | "ladrón" => {
            "Rogue".into()
        }
        "monk" | "monje" | "monja" => "Monk".into(),
        "bard" | "bardo" => "Bard".into(),
        "druid" | "druida" => "Druid".into(),
        "warlock" | "bruja" | "brujo" | "hechicera" => "Warlock".into(),
        "warriorpriest" | "warrior_priest" | "warrior priest" | "sacerdote"
        | "sacerdote guerrero" | "priest" => "WarriorPriest".into(),
        "berserker" => "Berserker".into(),
        "explorer" | "exploradora" | "explorador" | "amazon" | "amazona" => "Explorer".into(),
        "ranger"
        | "elfa exploradora"
        | "elfa exploradora (ranger)"
        | "elfa exploradora ranger"
        | "exploradora elfica"
        | "exploradora élfica" => "Ranger".into(),
        other => {
            let mut chars = other.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => "Hero".into(),
            }
        }
    }
}

pub fn display_name(_race: &str, class: &str) -> String {
    archetype(class)
        .map(|a| a.display.to_string())
        .unwrap_or_else(|| class.to_string())
}

pub fn default_weapon(class: &str) -> Option<Weapon> {
    use crate::entity::shared::weapon::{arco_elfico, lanza_de_guerra, rapier, wand, war_hammer};
    match normalize_class(class).as_str() {
        "Barbarian" | "Berserker" => Some(broad_sword()),
        "Dwarf" | "Elfo" => Some(short_sword()),
        "Knight" => Some(short_sword()),
        "Rogue" => Some(dagger()),
        "Monk" => None,
        "Bard" => Some(rapier()),
        "Druid" | "Mage" => Some(dagger()),
        "Warlock" => Some(wand()),
        "WarriorPriest" => Some(war_hammer()),
        "Explorer" => Some(lanza_de_guerra()),
        "Ranger" => Some(arco_elfico()),
        _ => Some(short_sword()),
    }
}

pub fn starting_spells(class: &str) -> Vec<Spell> {
    use crate::entity::shared::spell::{SpellElement, by_element};
    match normalize_class(class).as_str() {
        // El Elfo elige su grupo al empezar cada misión.
        "Elfo" => Vec::new(),
        // El Mago elige 3 de los 4 grupos al empezar la misión, salvo que
        // el Elfo coja un elemento (entonces recibe los otros 3).
        "Mage" => Vec::new(),
        "Bard" => by_element(SpellElement::Charm),
        "Druid" => by_element(SpellElement::Nature),
        "Warlock" => by_element(SpellElement::Dark),
        "Monk" => by_element(SpellElement::Style),

        "Knight" => {
            let mut spells = Vec::new();
            if let Some(s) = spell::by_name("Parada con Escudo") {
                spells.push(s);
            }
            if let Some(s) = spell::by_name("Reto del Caballero") {
                spells.push(s);
            }
            spells
        }
        "Ranger" => {
            let mut spells = Vec::new();
            if let Some(s) = spell::by_name("Ataque Múltiple") {
                spells.push(s);
            }
            if let Some(s) = spell::by_name("Ataque Múltiple (3 objetivos)") {
                spells.push(s);
            }
            if let Some(s) = spell::by_name("Golpe Letal") {
                spells.push(s);
            }
            spells
        }
        _ => Vec::new(),
    }
}

pub fn starting_abilities(class: &str) -> Abilities {
    let mut abilities = Abilities::hero();
    if normalize_class(class).as_str() == "Rogue" {
        // Movilidad de Combate: se mueve sin ser vista por monstruos.
        abilities.can_pass_through_monsters = true;
    }
    abilities
}

/// Un héroe puede desactivar sin herramientas si es Enano o Amazona.
/// La Pícara lo consigue con la Bandolera (o comprando herramientas).
pub fn can_disarm_without_tools(class: &str) -> bool {
    matches!(normalize_class(class).as_str(), "Dwarf" | "Explorer")
}

pub fn new_hero(
    race: &str,
    class: &str,
    weapon: Option<Weapon>,
    position: Position,
    room_id: u32,
) -> Entity {
    let class = normalize_class(class);
    let (body, mind, defense) = archetype(&class)
        .map(|a| (a.body, a.mind, a.defense))
        .unwrap_or((5, 3, 2));
    let weapon = weapon.or_else(|| default_weapon(&class));
    let spells = starting_spells(&class);
    let spell_used = vec![false; spells.len()];
    let attack = weapon.as_ref().map(|w| w.attack_dice).unwrap_or(1);

    let mut identity = Identity::new(display_name(race, &class), race, &class);
    identity.can_always_disarm = can_disarm_without_tools(&class);
    // Compatibilidad con mapas antiguos que usan "Dwarf"/"Enano" como clase.
    if class == "Dwarf" {
        identity.can_always_disarm = true;
    }

    let abilities = starting_abilities(&class);
    if identity.can_always_disarm {
        // sin cambios en Abilities; queda registrado en Identity
    }

    // La Pícara lleva de serie la Bandolera (herramientas + Daga siempre
    // disponible). La Amazona no lleva herramientas: resuelve trampas
    // con su habilidad (como con herramientas), sin necesitarlas.
    let has_tools = matches!(class.as_str(), "Rogue");
    // El Caballero empieza con Escudo y Tenacidad lista.
    let (armor_items, tenacity_available) = if class.as_str() == "Knight" {
        (vec!["shield".to_string()], true)
    } else {
        (Vec::new(), false)
    };
    // La Elfa Exploradora viene con la Máscara Sagrada.
    let starting_artifacts = if class.as_str() == "Ranger" {
        vec!["mascara_sagrada".to_string()]
    } else {
        Vec::new()
    };

    Entity {
        id: crate::entity::EntityId(0),
        entity_type: crate::entity::EntityType::Hero,
        identity,
        combat: Combat { attack, defense },
        vitality: Vitality::new(body, mind),
        position,
        escape_to: None,
        weapons: weapon.iter().cloned().collect(),
        weapon,
        spells,
        spell_used,
        abilities,
        modifiers: Vec::new(),
        fixed_movement: 0,
        room_id,
        active: true,
        in_pit: false,
        ice_fallen: false,
        has_tools,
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
        artifacts: starting_artifacts,
        keys: Vec::new(),
        armor_items,
        stored_armor: Vec::new(),
        abrojos: 0,
        smoke_bombs: 0,
        stimulant_salts: 0,
        smoked: false,
        passed_squares: vec![position],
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
        tenacity_available,
        jaguar_reflex_used: false,
        precise_shot_used: false,
        lethal_strike_ready: false,
        sacred_mask_used: false,
        sacred_mask_active: false,
        hypnotized: false,
        opportunity_used: false,
        offhand_used: false,
        bandolier: class == "Rogue",
        time_stop: false,
        regression_pending: false,
        deep_sleep: false,
        mirror_image: false,
        terror_spells: Vec::new(),
        terror_used: Vec::new(),
        terror_charges: Vec::new(),
    }
}

/// Permite que un mapa asigne un arma concreta por nombre.
pub fn weapon_from_name(name: Option<&str>) -> Option<Weapon> {
    match name.map(str::trim) {
        None | Some("") | Some("-") | Some("none") | Some("ninguna") => None,
        Some(other) => by_name(other),
    }
}

/// Hechizos extra declarados en el mapa (se añaden a los iniciales).
pub fn extra_spells(names: &[String]) -> Vec<Spell> {
    names.iter().filter_map(|n| spell::by_name(n)).collect()
}
