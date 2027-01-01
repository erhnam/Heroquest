use serde::{Deserialize, Serialize};

use crate::entity::shared::{
    Abilities, Combat, Duration, Identity, Modifier, Position, Potion, Spell, Vitality, Weapon,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct EntityId(pub u64);

impl EntityId {
    pub fn value(self) -> u64 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntityType {
    Hero,
    Enemy,
    /// Aliado combatiente o rescatable (p. ej. Sir Ragnar, Gothar o el
    /// mercenario élfico). No es objetivo de los héroes ni cuenta como
    /// monstruo, pero sí tiene estadísticas de combate/defensa.
    Ally,
    /// PNJ no combatiente (informantes, mercaderes, proyecciones, cautivos
    /// sin ficha de combate). No ataca ni puede ser atacado.
    Npc,
}

/// Fase posterior de un jefe (p. ej. Gruzbella Decidida y Temeraria).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BossPhase {
    pub name: String,
    pub movement: u32,
    pub attack: u8,
    pub defense: u8,
    pub body: u8,
    pub mind: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entity {
    pub id: EntityId,
    pub entity_type: EntityType,
    pub identity: Identity,
    pub combat: Combat,
    pub vitality: Vitality,
    pub position: Position,
    /// Destino de Huida Fugaz (jefes con teletransporte marcado en el mapa).
    #[serde(default)]
    pub escape_to: Option<Position>,
    pub weapon: Option<Weapon>,
    /// Armas que lleva encima (puede cambiar la equipada sin gastar acción).
    #[serde(default)]
    pub weapons: Vec<Weapon>,
    pub spells: Vec<Spell>,
    pub spell_used: Vec<bool>,
    /// Habilidades base (raza/clase/expansión).
    pub abilities: Abilities,
    /// Modificadores temporales o permanentes (cartas, objetos, hechizos).
    pub modifiers: Vec<Modifier>,
    pub fixed_movement: u32,
    pub room_id: u32,
    pub active: bool,
    pub in_pit: bool,
    /// Derribado en el Hielo Resbaladizo: sin acciones ni defensa hasta su próximo turno.
    #[serde(default)]
    pub ice_fallen: bool,
    pub has_tools: bool,
    /// Monedas de oro (tesoros y compras entre misiones).
    pub gold: u32,
    /// Pociones en posesión. Beber no consume acción.
    pub potions: Vec<Potion>,
    /// Pergaminos (nombres de hechizo): los puede lanzar cualquier héroe
    /// como acción, un solo uso (se tachan tras usar).
    pub scrolls: Vec<String>,
    /// Artefactos de un solo uso (p. ej. el Anillo del Retorno).
    #[serde(default)]
    pub artifacts: Vec<String>,
    /// Llaves de misión (nombres de objeto). Abren puertas con [LOCK].
    #[serde(default)]
    pub keys: Vec<String>,
    /// Piezas de armadura puestas (ids de tienda: helmet, shield...).
    pub armor_items: Vec<String>,
    /// Piezas de armadura guardadas en la mochila (no aplican bonificaciones
    /// hasta volver a ponérselas).
    #[serde(default)]
    pub stored_armor: Vec<String>,
    /// Abrojos disponibles (objeto de un solo uso; ver carta de La Luna del Terror).
    #[serde(default)]
    pub abrojos: u32,
    /// Bombas de Humo disponibles (objeto de un solo uso).
    #[serde(default)]
    pub smoke_bombs: u32,
    /// Frascos de Sales Estimulantes disponibles (curan parálisis/aturdimiento
    /// a un aliado adyacente o dan inmunidad al inhalarlos).
    #[serde(default)]
    pub stimulant_salts: u32,
    /// Monstruo envuelto en la nube de una Bomba de Humo: los héroes pueden
    /// atravesar su casilla hasta que termine su próximo turno.
    #[serde(default)]
    pub smoked: bool,
    /// Casillas por las que ha pasado el héroe en la misión (para Abrojos).
    #[serde(default)]
    pub passed_squares: Vec<Position>,
    /// Reactivos en posesión (ids canónicos de `alchemy::ReagentKind`).
    #[serde(default)]
    pub reagents: Vec<String>,
    /// Usos restantes del Estuche de Reactivos (0 = no lo lleva; máx. 5).
    #[serde(default)]
    pub reagent_case_uses: u8,
    /// Usos restantes de la Capa Élfica de Paso (0 = no la lleva; 3 al obtenerla).
    #[serde(default)]
    pub capa_elfica_uses: u8,
    /// Atrapado para siempre en la roca tras terminar el movimiento con la Capa.
    #[serde(default)]
    pub trapped_forever: bool,
    /// Paseo Aéreo: este turno no activa trampas y puede caminar sobre fosos.
    #[serde(default)]
    pub air_walk: bool,
    /// Cenizas de Fénix ya usadas para salvar a un Héroe en esta misión.
    #[serde(default)]
    pub phoenix_ashes_used: bool,
    /// Escudo del Alba ya usado para repetir la tirada de Ataque enemiga.
    #[serde(default)]
    pub alba_shield_used: bool,
    /// Manto de las Sombras ya usado en esta misión.
    #[serde(default)]
    pub shadow_cloak_used: bool,
    /// Manto de las Sombras: próximo movimiento con A Través de la Roca y Niebla.
    #[serde(default)]
    pub shadow_walk: bool,
    /// El próximo movimiento del Manto se consume al moverse en este turno.
    #[serde(default)]
    pub shadow_walk_ready: bool,
    /// Botas de Conejo ya usadas para saltar una trampa en este turno.
    #[serde(default)]
    pub rabbit_boots_used: bool,
    /// Brazalete de Curación ya usado en esta misión.
    #[serde(default)]
    pub healing_bracelet_used: bool,
    /// Polvo de Desaparición: en su siguiente turno podrá atravesar monstruos.
    #[serde(default)]
    pub dust_next_turn: bool,
    /// Tomo de Hechicero ya leído en esta misión.
    #[serde(default)]
    pub tome_used: bool,
    /// Espada Larga de la Fortuna: repetición de 1 dado ya usada esta misión.
    #[serde(default)]
    pub fortuna_reroll_used: bool,
    /// Filo/Hoja Fantasma: ataque que ignora defensa ya usado esta misión.
    #[serde(default)]
    pub ghost_blade_used: bool,
    /// Vara de Telekinesis ya usada esta misión.
    #[serde(default)]
    pub telekinesis_used: bool,
    /// Dedo con Anillo (Fuego de la Ira) ya usado.
    #[serde(default)]
    pub dedo_anillo_used: bool,
    /// Esfera Celestial: puntos de daño Mental que aún puede absorber (máx. 4).
    #[serde(default)]
    pub esfera_celestial_uses: u8,
    /// Varita de Hueso ya usada esta misión.
    #[serde(default)]
    pub varita_hueso_used: bool,
    /// Báculo Ancestral: usos restantes para reflejar Hechizos del Terror (máx. 5).
    #[serde(default)]
    pub baculo_ancestral_uses: u8,
    /// Vial de Ungüento Protector: daño de calor no mágico que aún absorbe (máx. 2).
    #[serde(default)]
    pub vial_unguento_charges: u8,
    /// Orbes de Respiración Acuática en posesión (se pierden al acabar la misión).
    #[serde(default)]
    pub water_orbs: u8,
    /// Aire restante bajo el agua (0 = sin apnea activa).
    #[serde(default)]
    pub water_air: u8,
    /// Respiración acuática mágica activa durante la misión.
    #[serde(default)]
    pub water_breathing: bool,
    /// El daño recibido se descuenta de los Puntos Mentales en vez de Corporales.
    #[serde(default)]
    pub water_damage_to_mind: bool,
    /// +1 Dado Rojo de movimiento mientras esté en agua mágica.
    #[serde(default)]
    pub water_movement_bonus: bool,
    /// Chimenea de llamas azules ya usada por este Héroe.
    #[serde(default)]
    pub blue_chimney_used: bool,
    /// Esqueleto controlado por la Varita de Hueso durante su turno.
    #[serde(default)]
    pub skeleton_controlled: bool,
    /// Anillo de Hechizos: hechizo alojado (índice) y segunda carga usada.
    #[serde(default)]
    pub ring_spell: Option<usize>,
    #[serde(default)]
    pub ring_spell_extra_used: bool,
    /// Hechizos lanzados este turno (Varita Mágica permite dos distintos).
    #[serde(default)]
    pub spells_cast_this_turn: u8,
    /// Poción de Sabiduría ya usada en esta misión (límite 1).
    pub wisdom_used: bool,
    /// Parada con Escudo preparada (Caballero): cancela el próximo daño a un aliado adyacente.
    pub parry_ready: bool,
    /// Reto del Caballero armado: el próximo errante va a por él.
    pub challenge_armed: bool,
    /// Tenacidad disponible (Caballero con escudo: sobrevive a 0 con 1 PC, 1/misión).
    pub tenacity_available: bool,
    /// Amazona: Reflejos de Jaguar ya usado esta misión (esquiva un ataque
    /// cuerpo a cuerpo por completo).
    #[serde(default)]
    pub jaguar_reflex_used: bool,
    /// Elfa Exploradora (Ranger): Tiro Preciso ya usado esta misión.
    #[serde(default)]
    pub precise_shot_used: bool,
    /// Elfa Exploradora: Golpe Letal preparado para el próximo ataque cuerpo a cuerpo.
    #[serde(default)]
    pub lethal_strike_ready: bool,
    /// Máscara Sagrada ya usada esta misión para atravesar enemigos.
    #[serde(default)]
    pub sacred_mask_used: bool,
    /// Máscara Sagrada activa durante este turno (atraviesa enemigos).
    #[serde(default)]
    pub sacred_mask_active: bool,
    /// Hipnotizado (Fuego Hipnótico): no ataca ni defiende hasta el próximo turno de Zargon.
    pub hypnotized: bool,
    /// Ataque de Oportunidad (Pícara) ya usado este turno (1/turno).
    pub opportunity_used: bool,
    /// Ambidiestra (Pícara) ya usada este turno (1/turno).
    pub offhand_used: bool,
    /// Bandolera (Pícara): herramientas + siempre armada con Daga (no se pierde al lanzar).
    pub bandolier: bool,
    /// Detener el Tiempo: el héroe repite turno.
    pub time_stop: bool,
    /// Sueño Profundo: se despierta al sufrir daño (además del 6 por mente).
    pub deep_sleep: bool,
    /// Imagen Doble (Elfo): absorbe el próximo ataque que le alcance.
    pub mirror_image: bool,
    /// Agua Bendita (mata muertos vivientes en lugar de atacar).
    pub holy_water: u32,
    /// Miedo (Terror): solo puede usar 1 dado para atacar.
    pub feared: bool,
    /// Acobardado (Miedo de Bruja): el monstruo ataca con 1 dado.
    pub cowering: bool,
    /// Dormido/paralizado: no puede moverse, atacar ni defenderse.
    pub sleeping: bool,
    /// Bajo el control de Zargon (Dominación / Dominar / Subyugación).
    pub dominated: bool,
    /// Lanzador que mantiene un control temporal de Zargon (Dominar /
    /// Subyugación): el efecto termina al final de su turno o si muere.
    #[serde(default)]
    pub dominated_by: Option<EntityId>,
    /// Niebla: se mueve entre monstruos sin ser visto.
    pub fog: bool,
    /// A Través de la Roca: atraviesa paredes.
    pub phase_walls: bool,
    /// Poción de Velocidad / Ráfaga: doble de dados al moverse.
    pub double_move: bool,
    /// Valentía / Cuento: dados extra el próximo ataque (0 = ninguno).
    pub valour: u8,
    /// Valentía base: el efecto se rompe si el Héroe no ve Monstruos.
    #[serde(default)]
    pub valour_breaks_no_los: bool,
    /// Desaparecer (Elfo): el Héroe se mueve sin ser visto y no puede
    /// atacar, buscar, desactivar, lanzar hechizos ni activar trampas.
    #[serde(default)]
    pub vanish_active: bool,
    /// Fuego Hipnótico: turnos paralizado (sin mover, atacar ni defender).
    #[serde(default)]
    pub paralyzed_turns: u8,
    /// Furia de Sigmar: +1 dado al próximo ataque (+1 extra contra no-muertos).
    #[serde(default)]
    pub furia_sigmar: bool,
    /// Justicia de Sigmar: +1 dado de ataque mientras el sacerdote vea enemigos.
    #[serde(default)]
    pub sigmar_attack: bool,
    /// Sacerdote que mantiene Justicia de Sigmar sobre este Héroe.
    #[serde(default)]
    pub sigmar_attack_caster: Option<EntityId>,
    /// Rectitud de Sigmar: +1 dado de defensa mientras el sacerdote vea enemigos.
    #[serde(default)]
    pub sigmar_defense: bool,
    /// Sacerdote que mantiene Rectitud de Sigmar sobre este Héroe.
    #[serde(default)]
    pub sigmar_defense_caster: Option<EntityId>,
    /// Inmune al aturdimiento (criaturas con nombre propio o grandes).
    #[serde(default)]
    pub stun_immune: bool,
    /// Está dentro de una trampilla/túnel y debe trepar para salir.
    #[serde(default)]
    pub in_trapdoor: bool,
    /// Piel de Roca: +1 defensa hasta sufrir daño.
    pub rock_skin: bool,
    /// Forma Demoníaca (Bruja): +1 ataque e ignora fosos hasta sufrir daño.
    pub demon_form: bool,
    /// Frenar (Elfo): lanzador que mantiene el monstruo a 1 casilla y -1 dado.
    #[serde(default)]
    pub slowed_by: Option<EntityId>,
    /// Forma de Oso (Druida): +1 ataque/defensa adyacente hasta sufrir daño.
    pub bear_form: bool,
    /// Alas Oscuras: anula el próximo daño sufrido (lanzamiento manual antiguo).
    pub dark_wings: bool,
    /// Alas Oscuras reactivo: debe resolverse el teletransporte tras anular el daño.
    #[serde(default)]
    pub dark_wings_teleport_pending: bool,
    /// Defensa ya tirada contra el Oso Polar este turno (el héroe solo tira
    /// una vez por turno contra él).
    pub bear_ward: Option<u8>,
    /// Atrapado en el abrazo del Yeti: 2 de daño por turno, sin actuar.
    pub embraced: bool,
    pub embraced_by: Option<EntityId>,
    /// Enredado: no puede moverse hasta destruir la enredadera.
    pub tangled: bool,
    /// Contraataque de Aire preparado: el próximo ataque recibido se responde.
    pub counter_air: bool,
    /// Piel de Piedra de Estilo: +1 defensa hasta el próximo turno.
    pub stone_skin: bool,
    /// Monje: Estilos Elementales agotados [Aire, Tierra, Agua, Fuego].
    #[serde(default)]
    pub monk_styles_exhausted: [bool; 4],
    /// Monje: ya activó una Técnica en este turno (o ciclo de turno).
    #[serde(default)]
    pub monk_technique_used: bool,
    /// Toque de Infierno Infinito: daño diferido al final de su próximo turno.
    #[serde(default)]
    pub monk_delayed_damage: u8,
    /// Poción de Batalla/Combate: puede repetir una tirada de Ataque floja.
    #[serde(default)]
    pub attack_reroll_ready: bool,
    /// Poción de Destreza: +5 a la próxima tirada de movimiento o salto de foso.
    #[serde(default)]
    pub dexterity_ready: bool,
    /// Poción de Fuerza Gélida: doble daño en el próximo ataque con arma.
    #[serde(default)]
    pub double_damage_attack: bool,
    /// Poción de Furia de Batalla/Combate: 2 ataques con monstruos a la vista.
    #[serde(default)]
    pub battle_fury: bool,
    /// Poción de Piel Congelada: +2 defensa con monstruos a la vista.
    #[serde(default)]
    pub frozen_skin: bool,
    /// Poción de Resistencia Mágica: anula el siguiente hechizo hostil.
    #[serde(default)]
    pub spell_shield: bool,
    /// Luces del Terror: los monstruos atacan con +1 dado a este Héroe.
    #[serde(default)]
    pub dread_lights: bool,
    /// La Maldición del Hombre Lobo.
    #[serde(default)]
    pub werewolf: bool,
    /// Daño de frío recibido en el último golpe (para Poción de Calidez).
    #[serde(default)]
    pub cold_damage_taken: u8,
    /// Poción de Calidez usada este turno (protege del frío).
    #[serde(default)]
    pub warmth_used: bool,
    /// Pasos de Araña: ignora fosos, trampas, muebles y monstruos.
    pub spider_steps: bool,
    /// Envenenado: sin moverse este turno (termina al final del turno).
    pub poisoned: bool,
    /// Hechizos de Terror (Zargon). Un solo uso por misión salvo cargas.
    pub terror_spells: Vec<crate::game::TerrorSpell>,
    /// Cargas por hechizo de Terror (vacío = 1 uso por hechizo).
    #[serde(default)]
    pub terror_charges: Vec<u8>,
    pub terror_used: Vec<bool>,
    /// Lleva las 5.000 monedas malditas de la mina (Misión 10): no puede
    /// atacar ni defenderse, y si las suelta desaparecen.
    #[serde(default)]
    pub carrying_mine_gold: bool,
    /// Si es true, `loot_gold` se entrega directamente a quien lo mate
    /// (no cae al suelo). Ej.: joyas de El Rey Antiguo.
    #[serde(default)]
    pub direct_loot: bool,
    /// Oro que suelta al morir (cartas de evento de mazmorra).
    #[serde(default)]
    pub loot_gold: u32,
    /// Arma que suelta al morir (cartas de evento de mazmorra).
    #[serde(default)]
    pub loot_weapon: Option<Weapon>,
    /// Artefactos que suelta al morir (p. ej. la Capa de Mago de Grak).
    #[serde(default)]
    pub loot_artifacts: Vec<String>,
    /// Gárgola-estatua: inerte e invulnerable hasta que despierta (misión 11).
    #[serde(default)]
    pub dormant: bool,
    /// Solo el Filo del Espíritu puede dañar a esta entidad (Señor de los Brujos).
    #[serde(default)]
    pub only_spirit_blade: bool,
    /// El Señor de los Brujos de trowl M10 también puede ser dañado por
    /// Fuego de la Ira y Bola de Fuego.
    #[serde(default)]
    pub vulnerable_fire: bool,
    /// ... y por la Daga Mágica Arrojadiza.
    #[serde(default)]
    pub vulnerable_dagger: bool,
    /// Turnos que el monstruo pierde (hechizos).
    pub stunned_turns: u8,
    /// Turnos de inmunidad a la parálisis/aturdimiento (Sales Estimulantes).
    #[serde(default)]
    pub paralysis_immune_turns: u8,
    /// Parálisis Mental: lanzador que mantiene el hechizo activo. Mientras
    /// haya turnos congelados, el héroe solo tira 1 dado de Defensa.
    #[serde(default)]
    pub mind_locked_by: Option<EntityId>,
    /// El héroe acaba de consumir un turno congelado por Parálisis Mental y
    /// debe tirar la ruptura al final de ese turno.
    #[serde(default)]
    pub mind_lock_break_pending: bool,
    /// Delthrak: Aliento de Creación ya usado esta misión.
    #[serde(default)]
    pub breath_used: bool,
    /// Delthrak: fichas de Engendro adheridas a la carta del Héroe.
    #[serde(default)]
    pub spawnlings: u8,
    /// Delthrak: ya hizo la tirada del Puente de Cuerda este turno.
    #[serde(default)]
    pub rope_rolled: bool,
    /// Delthrak: resbaló en el Puente de Cuerda (no se defiende hasta su
    /// siguiente turno).
    #[serde(default)]
    pub off_balance: bool,
    /// Delthrak: ya bebió del Estanque Sagrado en esta misión.
    #[serde(default)]
    pub pool_used: bool,
    /// Delthrak: bendición activa del estanque (+1 Mente máxima).
    #[serde(default)]
    pub pool_bonus_mind: bool,
    /// Delthrak: bendición activa del estanque (+1 Cuerpo máximo).
    #[serde(default)]
    pub pool_bonus_body: bool,
    /// Delthrak: dueño de un aliado animal (Raptor del Brazalete) o Héroe
    /// que controla a un mercenario contratado.
    #[serde(default)]
    pub owned_by: Option<EntityId>,
    /// Carta de mercenario que representa esta ficha (None para otros aliados).
    #[serde(default)]
    pub merc_card_id: Option<String>,
    /// El Héroe ya hizo sonar el Cuerno de Guerra de Mando esta misión.
    #[serde(default)]
    pub war_horn_used: bool,
    /// Mercenario que recibió la orden del Cuerno y debe actuar tras el turno
    /// del Héroe que lo hizo sonar.
    #[serde(default)]
    pub horn_ordered: bool,
    /// PNJ rescatable: al acercarse un Héroe se libera y activa esta bandera.
    #[serde(default)]
    pub rescue_flag: Option<String>,
    /// Monstruo que no ataca a Héroes que lleven esta llave/objeto.
    #[serde(default)]
    pub avoid_key: Option<String>,
    /// Anillo de Fuego: hechizos de fuego que aún puede absorber (2).
    #[serde(default)]
    pub fire_ring_uses: u8,
    /// Delthrak: Brazalete Raptoguardián ya usado esta misión.
    #[serde(default)]
    pub raptor_called: bool,
    /// Delthrak: misiones que faltan para reactivar el Brazalete Raptoguardián.
    #[serde(default)]
    pub raptor_disabled_missions: u8,
    /// Un monstruo que sobrevive a un ataque no puede atacar en el siguiente
    /// turno de Zargon.
    pub attack_blocked: bool,
    /// Fases posteriores de un jefe (Gruzbella). Al llegar a 0 Cuerpo se
    /// activa la siguiente fase en lugar de morir.
    #[serde(default)]
    pub boss_phases: Vec<BossPhase>,
    /// Índice de la siguiente fase pendiente (0 = aún en la fase inicial).
    #[serde(default)]
    pub phase_index: usize,
    /// Consumir Magia: turnos en que el Héroe no puede lanzar hechizos.
    #[serde(default)]
    pub spell_blocked_turns: u8,
    /// Reflexión / Espejo Mágico: refleja el próximo hechizo de Héroe.
    #[serde(default)]
    pub magic_mirror_ready: bool,
    /// Oscuridad mágica: número de ataques ya realizados a ciegas.
    #[serde(default)]
    pub blind_attack_count: u8,
    /// Delthrak (M16): el Héroe se ha sacrificado entrando en la fisura y
    /// queda perdido para siempre en la campaña.
    #[serde(default)]
    pub sacrificed: bool,
}

impl Entity {
    /// ¿Está el héroe paralizado o aturdido y puede despertarlo un aliado?
    pub fn is_paralyzed_or_stunned(&self) -> bool {
        self.stunned_turns > 0
            || self.paralyzed_turns > 0
            || self.sleeping
            || self.mind_locked_by.is_some()
    }

    /// ¿No puede moverse ni esquivar (parálisis, aturdimiento, enredado,
    /// en un foso o atrapado)?
    pub fn is_immobilized_or_stunned(&self) -> bool {
        self.is_paralyzed_or_stunned()
            || self.poisoned
            || self.tangled
            || self.trapped_forever
            || self.in_pit
            || self.embraced
            || self.ice_fallen
    }

    pub fn is_paralysis_immune(&self) -> bool {
        self.paralysis_immune_turns > 0
    }

    /// Disipa parálisis/aturdimiento (Sales Estimulantes).
    pub fn clear_paralysis(&mut self) {
        self.stunned_turns = 0;
        self.paralyzed_turns = 0;
        self.sleeping = false;
        self.mind_locked_by = None;
        self.mind_lock_break_pending = false;
    }

    pub fn is_hero(&self) -> bool {
        self.entity_type == EntityType::Hero
    }

    pub fn is_enemy(&self) -> bool {
        self.entity_type == EntityType::Enemy
    }

    pub fn is_ally(&self) -> bool {
        self.entity_type == EntityType::Ally
    }

    pub fn is_npc(&self) -> bool {
        self.entity_type == EntityType::Npc
    }

    /// ¿Es un mercenario contratado (El Horror Congelado / La Luna del Terror)?
    pub fn is_mercenary(&self) -> bool {
        self.is_ally() && self.merc_card_id.is_some()
    }

    /// ¿Es un aliado animal (Lobo, Alegraíz, Raptor…)? Se controla tras el
    /// turno de su Héroe, no usa equipo ni recibe tesoros y solo puede haber
    /// uno por Héroe.
    pub fn is_animal_ally(&self) -> bool {
        if !self.is_ally() || self.is_mercenary() {
            return false;
        }
        let race = crate::entity::enemy::normalize_race(&self.identity.race);
        let name = self.identity.name.to_ascii_lowercase();
        race == "wolf"
            || race == "raptor"
            || race == "plant"
            || name.contains("lobo")
            || name.contains("alegra")
            || name.contains("raptor")
    }

    pub fn is_alive(&self) -> bool {
        self.vitality.body > 0
    }

    /// ¿Es un Elfo/Elfa? (La Capa Élfica de Paso solo la puede usar una elfa.)
    pub fn is_elf(&self) -> bool {
        matches!(
            crate::entity::hero::normalize_class(&self.identity.class).as_str(),
            "Elfo" | "Ranger"
        ) || matches!(
            self.identity.race.trim().to_ascii_lowercase().as_str(),
            "elf" | "elfo" | "elfa"
        )
    }

    pub fn name(&self) -> &str {
        &self.identity.name
    }

    fn modifier_sum(&self, pick: impl Fn(&Modifier) -> i32) -> i32 {
        self.modifiers.iter().map(pick).sum()
    }

    pub fn modifier_extra_attacks(&self) -> u8 {
        self.modifiers.iter().map(|m| m.extra_attacks).sum()
    }

    /// Número de ataques por turno (1 por defecto; expansiones/objetos pueden subirlo).
    pub fn attacks_per_turn(&self) -> u8 {
        (1 + self.abilities.extra_attacks
            + self.modifier_extra_attacks()
            + u8::from(self.battle_fury))
        .max(1)
    }

    /// Dados de ataque efectivos (arma/habilidad natural + bonus - foso).
    /// Incluye la furia del Berserker: +1 dado cuando está herido.
    /// Inconsciente por 0 Puntos Mentales (regla de los Packs de Misión):
    /// mueve 1 dado rojo, ataca con 1 dado y defiende con 2, sin contar
    /// armas ni armadura (solo bonos temporales de hechizos/pergaminos).
    pub fn unconscious(&self) -> bool {
        self.is_hero() && self.vitality.mind == 0 && self.vitality.max_mind > 0
    }

    pub fn attack_dice(&self) -> u8 {
        if self.is_npc() || self.carrying_mine_gold {
            return 0;
        }
        if self.unconscious() {
            let bonus = self.modifier_sum(|m| i32::from(m.attack_bonus));
            return (1 + bonus).max(1) as u8;
        }
        let base = if self.is_hero() {
            let dagger_with_crow = self.weapon.as_ref().is_some_and(|w| w.name == "Daga")
                && self.artifacts.iter().any(|a| a == "garra_cuervo");
            if dagger_with_crow {
                2
            } else {
                self.weapon
                    .as_ref()
                    .map(|w| w.attack_dice)
                    .unwrap_or(self.combat.attack)
            }
        } else {
            self.combat.attack
        };
        let bonus = i32::from(self.abilities.attack_bonus)
            + i32::from(self.sigmar_attack)
            + self.modifier_sum(|m| i32::from(m.attack_bonus));
        let rage = if self.is_hero()
            && self.identity.class == "Berserker"
            && self.vitality.body < self.vitality.max_body
        {
            1
        } else {
            0
        };
        // Combate sin armas del Monje: +1 dado.
        let unarmed = if self.is_hero() && self.weapon.is_none() && self.identity.class == "Monk" {
            1
        } else {
            0
        };
        let form = i32::from(self.demon_form);
        let girdle = i32::from(
            self.armor_items.iter().any(|i| i == "girdle")
                && self.weapon.as_ref().is_some_and(|w| !w.is_ranged()),
        );
        let pit_penalty = i32::from(self.in_pit);
        if self.feared || self.cowering {
            // Miedo: solo puede utilizar 1 Dado de Combate para atacar.
            return if self.is_ally() && base == 0 { 0 } else { 1 };
        }
        let total = i32::from(base) + bonus + rage + unarmed + form + girdle - pit_penalty;
        if self.is_ally() {
            // Un aliado sin ataque (p. ej. Sir Ragnar) no pasa a 1 dado.
            return total.max(0) as u8;
        }
        if self.is_enemy() && base == 0 && self.weapon.is_none() {
            // Criaturas sin ataque (Engendro: 0 dados de Ataque).
            return 0;
        }
        total.max(1) as u8
    }

    /// Dados de defensa efectivos. Expuesto (Fustigar): sin defensa.
    /// La Piel de Roca da +1 hasta sufrir daño; la de Estilo hasta el turno.
    /// El Bardo ligero (+1 sin escudo ni armadura metálica) y la Forma de Oso
    /// también suman aquí.
    pub fn defense_dice(&self) -> u8 {
        // Hipnotizado / desequilibrado / caído en hielo: no puede defenderse.
        // Tampoco quien lleva el oro de la mina.
        if self.is_npc()
            || self.hypnotized
            || self.carrying_mine_gold
            || self.off_balance
            || self.ice_fallen
            || self.paralyzed_turns > 0
        {
            return 0;
        }
        // Parálisis Mental: mientras esté congelado solo puede tirar 1 dado.
        if self.mind_locked_by.is_some() && self.stunned_turns > 0 {
            return 1;
        }
        if self.unconscious() {
            let bonus = self.modifier_sum(|m| i32::from(m.defense_bonus));
            return (2 + bonus).max(1) as u8;
        }
        let mut bonus = i32::from(self.abilities.defense_bonus)
            + i32::from(self.armor_bonus())
            + i32::from(self.sigmar_defense)
            + i32::from(self.rock_skin)
            + i32::from(self.stone_skin)
            + i32::from(self.bear_form)
            + 2 * i32::from(self.frozen_skin)
            + i32::from(
                self.is_hero()
                    && matches!(self.identity.class.as_str(), "Mage" | "Warlock")
                    && self.artifacts.iter().any(|a| a == "capa_mago"),
            )
            + self.modifier_sum(|m| i32::from(m.defense_bonus));
        // Pasiva del Bardo: +1 defensa si va ligero (sin escudo ni metal).
        if self.is_hero() && self.identity.class == "Bard" {
            let has_shield = self
                .armor_items
                .iter()
                .any(|i| matches!(i.as_str(), "shield" | "escudo_alba" | "escudo_pinchos"));
            let has_metal = self.armor_items.iter().any(|i| {
                matches!(
                    i.as_str(),
                    "helmet" | "mail" | "plate" | "borin" | "hierro_frio"
                )
            });
            if !has_shield && !has_metal {
                bonus += 1;
            }
        }
        let pit_penalty = i32::from(self.in_pit);
        if self.is_enemy() && self.combat.defense == 0 && bonus == 0 && self.armor_items.is_empty()
        {
            return 0;
        }
        (i32::from(self.combat.defense) + bonus - pit_penalty).max(1) as u8
    }

    /// Bonus de armadura por piezas compradas (Yelmo/Escudo/Cota/Brazaletes/
    /// Coraza/Armadura de Borin). El Escudo no combina con Bastón ni Hacha
    /// de Batalla; el Mago (y la Bruja, que cuenta como Mago) no puede llevar
    /// Yelmo, Escudo, Cota ni Coraza.
    pub fn armor_bonus(&self) -> u8 {
        let is_mage = matches!(self.identity.class.as_str(), "Mage" | "Warlock");
        let weapon_name = self.weapon.as_ref().map(|w| w.name.as_str()).unwrap_or("");
        let shield_blocked = matches!(
            weapon_name,
            "Bastón" | "Hacha de Batalla" | "Hacha de Batalla de Hielo"
        );
        let mut bonus = 0u8;
        let has_tiara = self.armor_items.iter().any(|i| i == "tiara_gema");
        for item in &self.armor_items {
            match item.as_str() {
                "helmet" if !is_mage && !has_tiara => bonus += 1,
                "corona_sombras" if !has_tiara => bonus += 1,
                "shield" | "escudo_alba" | "escudo_pinchos" if !is_mage && !shield_blocked => {
                    bonus += 1
                }
                "mail" if !is_mage => bonus += 1,
                "hierro_frio" if !is_mage => bonus += 2,
                "bracers" | "wild_bracers" | "tiara_gema" | "gauntlets" | "elethorn" => bonus += 1,
                "plate" if !is_mage => bonus += 2,
                "borin" if !is_mage => bonus += 2,
                _ => {}
            }
        }
        bonus
    }

    pub fn has_armor_item(&self, id: &str) -> bool {
        self.armor_items.iter().any(|i| i == id)
    }

    /// ¿Lleva la pieza encima, puesta o guardada en la mochila?
    pub fn has_armor_piece(&self, id: &str) -> bool {
        self.armor_items.iter().any(|i| i == id) || self.stored_armor.iter().any(|i| i == id)
    }

    /// Total de piezas de armadura: primero las puestas y luego las guardadas.
    pub fn armor_item_count(&self) -> usize {
        self.armor_items.len() + self.stored_armor.len()
    }

    /// Pieza por índice combinado y si está puesta.
    pub fn armor_item_at(&self, index: usize) -> Option<(&str, bool)> {
        if index < self.armor_items.len() {
            Some((self.armor_items[index].as_str(), true))
        } else {
            self.stored_armor
                .get(index - self.armor_items.len())
                .map(|piece| (piece.as_str(), false))
        }
    }

    /// Saca una pieza de armadura por índice combinado, revirtiendo sus
    /// bonos de Cuerpo/Mente si estaba puesta. Devuelve (id, estaba_puesta).
    pub fn take_armor_item(&mut self, index: usize) -> Option<(String, bool)> {
        if index < self.armor_items.len() {
            let piece = self.armor_items.remove(index);
            self.apply_item_body_bonus(&piece, false);
            Some((piece, true))
        } else {
            let stored_index = index - self.armor_items.len();
            if stored_index < self.stored_armor.len() {
                Some((self.stored_armor.remove(stored_index), false))
            } else {
                None
            }
        }
    }

    /// Devuelve a la mochila una pieza extraída con `take_armor_item` en su
    /// estado original (útil si un traspaso no es válido).
    pub fn restore_armor_item(&mut self, index: usize, piece: String, worn: bool) {
        if worn {
            let at = index.min(self.armor_items.len());
            self.armor_items.insert(at, piece.clone());
            self.apply_item_body_bonus(&piece, true);
        } else {
            let at = index
                .saturating_sub(self.armor_items.len())
                .min(self.stored_armor.len());
            self.stored_armor.insert(at, piece);
        }
    }

    pub fn has_artifact(&self, id: &str) -> bool {
        self.artifacts.iter().any(|a| a == id)
    }

    /// Dado adicional al resistir efectos de un Hechizo del Terror
    /// (Escamas de Elethorn).
    pub fn terror_resist_bonus(&self) -> u8 {
        u8::from(self.armor_items.iter().any(|i| i == "elethorn"))
    }

    /// ¿Inmune a los Hechizos de Terror de frío (Escalofrío) por Anillo de
    /// Calidez o Brazalete de Hielo?
    pub fn immune_to_chill(&self) -> bool {
        self.artifacts
            .iter()
            .any(|a| matches!(a.as_str(), "anillo_calidez" | "brazalete_hielo"))
            || self.armor_items.iter().any(|a| a == "anillo_calidez")
    }

    /// ¿Inmune a Congelación Mental por el Brazalete de Hielo?
    pub fn immune_to_mind_freeze(&self) -> bool {
        self.artifacts.iter().any(|a| a == "brazalete_hielo")
    }

    /// El Brazalete de Hielo reduce en 1 el daño de Tormenta de Hielo.
    pub fn reduces_ice_storm(&self) -> bool {
        self.artifacts.iter().any(|a| a == "brazalete_hielo")
    }

    /// Protección contra el frío de las reglas de El Horror Congelado:
    /// Anillo de Calidez, Brazalete de Hielo o Poción de Calidez del turno.
    pub fn protects_from_cold(&self) -> bool {
        self.warmth_used
            || self.artifacts.iter().any(|a| {
                let a = a.to_lowercase();
                a == "anillo_calidez"
                    || a.contains("calidez")
                    || a == "brazalete_hielo"
                    || a.contains("brazalete de hielo")
            })
            || self.armor_items.iter().any(|a| {
                let a = a.to_lowercase();
                a == "anillo_calidez" || a == "brazalete_hielo"
            })
    }

    /// Bonificación de Puntos Corporales máximos que otorgan ciertos objetos
    /// (Anillo de Fortaleza y Tiara de la Gema en Delthrak).
    pub fn item_body_bonus(item: &str) -> u8 {
        match item {
            "tiara_gema" | "anillo_fortaleza" => 1,
            "amuleto_norte" | "brazaletes_elficos" => 2,
            _ => 0,
        }
    }

    /// Puntos Mentales máximos que otorgan ciertos artefactos.
    pub fn item_mind_bonus(item: &str) -> u8 {
        match item {
            "talisman_sabiduria" | "amuleto_norte" | "brazaletes_elficos" => 1,
            _ => 0,
        }
    }

    /// Aplica (o revierte) los bonus de Puntos Corporales y Mentales de un objeto.
    pub fn apply_item_body_bonus(&mut self, item: &str, add: bool) {
        let body = Self::item_body_bonus(item);
        if body > 0 {
            if add {
                self.vitality.max_body = self.vitality.max_body.saturating_add(body);
                self.vitality.body = self
                    .vitality
                    .body
                    .saturating_add(body)
                    .min(self.vitality.max_body);
            } else {
                self.vitality.max_body = self.vitality.max_body.saturating_sub(body).max(1);
                self.vitality.body = self.vitality.body.min(self.vitality.max_body);
            }
        }
        let mind = Self::item_mind_bonus(item);
        if mind > 0 {
            if add {
                self.vitality.max_mind = self.vitality.max_mind.saturating_add(mind);
                self.vitality.mind = self
                    .vitality
                    .mind
                    .saturating_add(mind)
                    .min(self.vitality.max_mind);
            } else {
                self.vitality.max_mind = self.vitality.max_mind.saturating_sub(mind).max(1);
                self.vitality.mind = self.vitality.mind.min(self.vitality.max_mind);
            }
        }
    }

    /// Bonificación de movimiento de los Brazales de la Naturaleza (+2).
    pub fn movement_roll_bonus(&self) -> u8 {
        let mut bonus = 0;
        if self.armor_items.iter().any(|i| i == "wild_bracers") {
            bonus += 2;
        }
        if self.artifacts.iter().any(|a| a == "raquetas_nieve") {
            bonus += 2;
        }
        bonus
    }

    /// Bonificación de la próxima tirada de movimiento, consumiendo la
    /// Poción de Destreza (+5) si está activa.
    pub fn consume_movement_bonus(&mut self) -> u8 {
        let mut bonus = self.movement_roll_bonus();
        if self.dexterity_ready {
            bonus = bonus.saturating_add(5);
            self.dexterity_ready = false;
        }
        bonus
    }

    /// Los Brazales de la Naturaleza permiten ignorar muebles/peligros.
    pub fn ignores_wild_terrain(&self) -> bool {
        self.armor_items.iter().any(|i| i == "wild_bracers")
    }

    /// ¿Lleva la Coraza puesta? (movimiento con 1 solo dado rojo).
    pub fn has_plate(&self) -> bool {
        self.armor_items
            .iter()
            .any(|i| matches!(i.as_str(), "plate" | "hierro_frio"))
    }

    /// ¿La armadura pesada le reduce el movimiento? El Caballero ignora esta
    /// restricción (su carta: «La Armadura no restringe tu velocidad»).
    pub fn armor_slows_movement(&self) -> bool {
        self.has_plate() && !(self.is_hero() && self.identity.class == "Knight")
    }

    /// ¿Las Raquetas de Nieve anulan el Hielo Resbaladizo?
    pub fn ignores_slippery_ice(&self) -> bool {
        self.artifacts.iter().any(|a| a == "raquetas_nieve")
    }

    /// ¿El Aceite de Inmunidad evita el daño por Ácido?
    pub fn immune_to_acid(&self) -> bool {
        self.artifacts.iter().any(|a| a == "aceite_inmunidad")
    }

    /// ¿El Vial de Ungüento absorbe daño de Horno/calor no mágico?
    pub fn absorb_heat_damage(&mut self, amount: u8) -> u8 {
        if !self.artifacts.iter().any(|a| a == "vial_unguento") || amount == 0 {
            return amount;
        }
        let absorbed = amount.min(self.vial_unguento_charges);
        self.vial_unguento_charges -= absorbed;
        amount - absorbed
    }

    /// Puntos de movimiento de un monstruo (los héroes usan 2d6).
    pub fn movement_points(&self) -> u32 {
        let bonus = i32::from(self.abilities.movement_bonus)
            + self.modifier_sum(|m| i32::from(m.movement_bonus));
        let base = (self.fixed_movement as i32 + bonus).max(0) as u32;
        if self.slowed_by.is_some() && base > 0 {
            base.min(1)
        } else {
            base
        }
    }

    pub fn can_open_doors(&self) -> bool {
        self.abilities.can_open_doors
    }

    pub fn triggers_traps(&self) -> bool {
        self.abilities.triggers_traps
    }

    pub fn can_cross_pits(&self) -> bool {
        self.abilities.can_cross_pits || self.demon_form
    }

    pub fn has_ranged_attack(&self) -> bool {
        if self.is_hero() {
            self.weapon.as_ref().is_some_and(|w| w.is_ranged())
                || self.artifacts.iter().any(|a| a == "craneo_zafiros")
        } else {
            self.abilities.ranged
        }
    }

    pub fn attack_range(&self) -> u32 {
        if self.is_hero() {
            if self.artifacts.iter().any(|a| a == "craneo_zafiros") {
                return 99;
            }
            self.weapon.as_ref().map(|w| w.range).unwrap_or(1)
        } else {
            self.abilities.range.max(1)
        }
    }

    /// Reglas de adyacencia para ataque cuerpo a cuerpo.
    pub fn can_attack_melee(&self, target: &Entity) -> bool {
        if self.position == target.position {
            return false;
        }
        if self.abilities.large
            && (self.position.x - target.position.x).abs() <= 1
            && (self.position.y - target.position.y).abs() <= 1
        {
            return true;
        }
        let diagonal_allowed = self.abilities.can_attack_diagonal
            || self
                .weapon
                .as_ref()
                .map(|w| w.allows_diagonal)
                .unwrap_or(false);
        if self.position.is_diagonal(&target.position) {
            diagonal_allowed
        } else {
            self.position.is_orthogonal_adjacent(&target.position)
        }
    }

    /// Bebe una poción (no consume acción). Devuelve nombre y texto del efecto.
    pub fn drink_potion(
        &mut self,
        index: usize,
        dice: &mut dyn crate::dice::Dice,
    ) -> Option<(String, String)> {
        self.drink_potion_with_roll(index, dice)
            .map(|(name, text, _)| (name, text))
    }

    /// Igual que `drink_potion`, devolviendo además el Dado Rojo si la poción
    /// exigía una tirada (p. ej. Poción Curativa).
    pub(crate) fn drink_potion_with_roll(
        &mut self,
        index: usize,
        dice: &mut dyn crate::dice::Dice,
    ) -> Option<(String, String, Option<u8>)> {
        if index >= self.potions.len() {
            return None;
        }
        if matches!(
            self.potions[index].effect,
            crate::entity::shared::PotionEffect::Wisdom
        ) && self.wisdom_used
        {
            return None;
        }
        // Restricciones de clase explícitas en el texto de la carta
        // (p. ej. «Solo el Bárbaro puede beber...» de El Horror Congelado).
        let desc = crate::game::cartas::normalizar(&self.potions[index].description);
        if self.is_hero() && self.identity.class != "Barbarian" && desc.contains("solo el barbaro")
        {
            return None;
        }
        let potion = self.potions.remove(index);
        let (text, roll) = self.apply_potion_effect_with_roll(&potion.effect, dice);
        let _ = self.recover_druid_form_if_full();
        Some((potion.name, text, roll))
    }

    /// Aplica el efecto devolviendo también la tirada de Dado Rojo cuando la
    /// carta la exige, para que la bandeja de dados pueda mostrarla.
    pub(crate) fn apply_potion_effect_with_roll(
        &mut self,
        effect: &crate::entity::shared::PotionEffect,
        dice: &mut dyn crate::dice::Dice,
    ) -> (String, Option<u8>) {
        if matches!(effect, crate::entity::shared::PotionEffect::RestoreRedDie) {
            let roll = dice.d6();
            let before = self.vitality.body;
            self.heal(roll);
            return (
                format!(
                    "restaura {} Puntos Corporales (dado rojo: {roll})",
                    self.vitality.body - before
                ),
                Some(roll),
            );
        }
        (self.apply_potion_effect(effect, dice), None)
    }

    pub(crate) fn apply_potion_effect(
        &mut self,
        effect: &crate::entity::shared::PotionEffect,
        dice: &mut dyn crate::dice::Dice,
    ) -> String {
        use crate::entity::shared::PotionEffect;
        match effect {
            PotionEffect::Restore(n) => {
                let before = self.vitality.body;
                self.heal(*n);
                format!("restaura {} Puntos Corporales", self.vitality.body - before)
            }
            PotionEffect::RestoreRedDie => {
                let roll = dice.d6();
                let before = self.vitality.body;
                self.heal(roll);
                format!(
                    "restaura {} Puntos Corporales (dado: {roll})",
                    self.vitality.body - before
                )
            }
            PotionEffect::FullRestore => {
                let missing = self.vitality.max_body.saturating_sub(self.vitality.body);
                self.vitality.body = self.vitality.max_body;
                format!("restaura {missing} Puntos Corporales")
            }
            PotionEffect::Heroic => {
                self.add_modifier(Modifier::new("Heroica", Duration::Turn).extra_attacks(1));
                "hará dos ataques en lugar de uno".into()
            }
            PotionEffect::Defense => {
                self.add_modifier(Modifier::new("Defensa", Duration::Turn).defense_bonus(2));
                "+2 dados la próxima vez que se defienda".into()
            }
            PotionEffect::Strength => {
                self.add_modifier(Modifier::new("Fuerza", Duration::Turn).attack_bonus(2));
                "+2 dados la próxima vez que ataque".into()
            }
            PotionEffect::Speed => {
                self.double_move = true;
                "tirará el doble de dados al moverse".into()
            }
            PotionEffect::Magic => {
                let mut restored = 0;
                for used in self.spell_used.iter_mut() {
                    if restored >= 3 {
                        break;
                    }
                    if *used {
                        *used = false;
                        restored += 1;
                    }
                }
                format!("recupera {restored} hechizos")
            }
            PotionEffect::Wisdom => {
                self.wisdom_used = true;
                let mut restored = 0;
                for used in self.spell_used.iter_mut() {
                    if *used {
                        *used = false;
                        restored += 1;
                    }
                }
                // Habilidades de un solo uso que no viven en `spells`.
                for flag in [
                    &mut self.jaguar_reflex_used,
                    &mut self.precise_shot_used,
                    &mut self.sacred_mask_used,
                ] {
                    if *flag {
                        *flag = false;
                        restored += 1;
                    }
                }
                format!("recupera {restored} hechizos y habilidades")
            }
            PotionEffect::SpiderSteps => {
                self.spider_steps = true;
                "ignora fosos, trampas, muebles y monstruos".into()
            }
            PotionEffect::SnakeBlood => {
                self.poisoned = false;
                "cura la parálisis del veneno".into()
            }
            PotionEffect::Revive => {
                let missing = self.vitality.max_body.saturating_sub(self.vitality.body);
                self.vitality.body = self.vitality.max_body;
                self.vitality.mind = self.vitality.max_mind;
                format!("restaura {missing} Puntos Corporales y toda la Mente")
            }
            PotionEffect::RestoreBodyMind(body, mind) => {
                let before_body = self.vitality.body;
                let before_mind = self.vitality.mind;
                self.vitality.body = (self.vitality.body + body).min(self.vitality.max_body);
                self.vitality.mind = (self.vitality.mind + mind).min(self.vitality.max_mind);
                format!(
                    "restaura {} Cuerpo y {} Mente",
                    self.vitality.body - before_body,
                    self.vitality.mind - before_mind
                )
            }
            PotionEffect::RestoreSpells(limit) => {
                let mut restored = 0u8;
                for used in self.spell_used.iter_mut() {
                    if restored >= *limit {
                        break;
                    }
                    if *used {
                        *used = false;
                        restored += 1;
                    }
                }
                format!("recupera {restored} hechizo(s)")
            }
            PotionEffect::Battle => {
                self.attack_reroll_ready = true;
                "puede repetir una tirada de Ataque floja".into()
            }
            PotionEffect::Celerity => {
                self.add_modifier(Modifier::new("Celeridad", Duration::Turn).extra_attacks(1));
                "puede moverse hasta 12 casillas y atacar dos veces".into()
            }
            PotionEffect::Grog => {
                let face = dice.face();
                if face.is_skull() {
                    let lost = self.take_mind_damage(1);
                    if lost == 0 {
                        format!(
                            "saca {} y la Esfera Celestial absorbe el Punto Mental",
                            face.glyph()
                        )
                    } else {
                        format!("saca {} y pierde 1 Punto Mental", face.glyph())
                    }
                } else {
                    format!("saca {} y no sufre daño", face.glyph())
                }
            }
            PotionEffect::Vision => {
                "revela las puertas secretas y trampas en su Línea de Visión".into()
            }
            PotionEffect::Dexterity => {
                self.dexterity_ready = true;
                "+5 a la próxima tirada de movimiento o salto de foso automático".into()
            }
            PotionEffect::FrostStrength => {
                self.double_damage_attack = true;
                "el próximo ataque con arma causará el doble de daño".into()
            }
            PotionEffect::BattleFury => {
                self.battle_fury = true;
                "hará dos ataques mientras haya monstruos en su Línea de Visión".into()
            }
            PotionEffect::FrozenSkin => {
                self.frozen_skin = true;
                "+2 dados de defensa mientras haya monstruos en su Línea de Visión".into()
            }
            PotionEffect::MagicResistance => {
                self.spell_shield = true;
                "anulará el siguiente hechizo hostil que le afecte".into()
            }
            PotionEffect::Warmth => {
                self.warmth_used = true;
                let heal = if self.cold_damage_taken > 0 { 2 } else { 1 };
                self.cold_damage_taken = 0;
                let before = self.vitality.body;
                self.heal(heal);
                format!(
                    "restaura {} Punto(s) Corporal(es)",
                    self.vitality.body - before
                )
            }
            PotionEffect::SupremeRestore => {
                let missing_b = self.vitality.max_body.saturating_sub(self.vitality.body);
                let missing_m = self.vitality.max_mind.saturating_sub(self.vitality.mind);
                self.vitality.body = self.vitality.max_body;
                self.vitality.mind = self.vitality.max_mind;
                format!("restaura {missing_b} Cuerpo y {missing_m} Mente")
            }
            PotionEffect::CureLycanthropy => "cura la licantropía".into(),
            PotionEffect::UnpredictableFate => {
                // El tablero intercepta esta poción para robar del mazo de
                // Alquimia real; si se aplica directamente no hay mazo.
                "requiere robar una carta del mazo de Alquimia".into()
            }
        }
    }

    /// ¿Puede el Monje activar una técnica de este Estilo Elemental ahora?
    /// Una técnica por turno; un estilo agotado no se puede usar; Fuego exige
    /// que Aire, Tierra y Agua estén ya agotados.
    pub fn monk_style_available(&self, style: crate::entity::shared::spell::MonkStyle) -> bool {
        use crate::entity::shared::spell::MonkStyle;
        if !(self.is_hero() && self.identity.class == "Monk") || self.monk_technique_used {
            return false;
        }
        if self.monk_styles_exhausted[style.index()] {
            return false;
        }
        if style == MonkStyle::Fire {
            return [MonkStyle::Air, MonkStyle::Earth, MonkStyle::Water]
                .into_iter()
                .all(|s| self.monk_styles_exhausted[s.index()]);
        }
        true
    }

    /// Marca un Estilo Elemental como usado/agotado.
    pub fn use_monk_style(&mut self, style: crate::entity::shared::spell::MonkStyle) -> bool {
        if !self.monk_style_available(style) {
            return false;
        }
        self.monk_styles_exhausted[style.index()] = true;
        self.monk_technique_used = true;
        true
    }

    pub fn available_spells(&self) -> Vec<(usize, &Spell)> {
        self.spells
            .iter()
            .enumerate()
            .filter(|(i, s)| {
                // Alas Oscuras es una reacción automática de la Bruja.
                !(s.element.is_ability()
                    || self.spell_used.get(*i).copied().unwrap_or(true)
                    || (self.is_hero()
                        && self.identity.class == "Warlock"
                        && s.effect == crate::entity::shared::spell::SpellEffect::DarkWings))
            })
            .collect()
    }

    /// ¿Ya se usó esta misión alguna de las variantes de Ataque Múltiple?
    pub fn ranger_volley_used(&self) -> bool {
        self.spells.iter().enumerate().any(|(i, s)| {
            matches!(
                s.effect,
                crate::entity::shared::SpellEffect::RangerVolley
                    | crate::entity::shared::SpellEffect::RangerVolleyMulti
            ) && self.spell_used.get(i).copied().unwrap_or(false)
        })
    }

    /// Habilidades activas (Hazañas del Caballero, Estilos del Monje).
    /// Los Estilos cuestan mente y se reutilizan: siempre se listan.
    pub fn available_abilities(&self) -> Vec<(usize, &Spell)> {
        self.spells
            .iter()
            .enumerate()
            .filter(|(i, s)| {
                if s.element == crate::entity::shared::spell::SpellElement::Style {
                    if s.effect.monk_automatic() {
                        return false;
                    }
                    return s
                        .monk_style()
                        .is_some_and(|style| self.monk_style_available(style));
                }
                if matches!(
                    s.effect,
                    crate::entity::shared::SpellEffect::RangerVolley
                        | crate::entity::shared::SpellEffect::RangerVolleyMulti
                ) && self.ranger_volley_used()
                {
                    return false;
                }
                s.element.is_ability()
                    && (s.mind_cost > 0 || !self.spell_used.get(*i).copied().unwrap_or(true))
            })
            .collect()
    }

    pub fn available_terror(&self) -> Vec<(usize, &crate::game::TerrorSpell)> {
        self.terror_spells
            .iter()
            .enumerate()
            .filter(|(i, spell)| {
                spell.at_will
                    || if let Some(remaining) = self.terror_charges.get(*i) {
                        *remaining > 0
                    } else {
                        !self.terror_used.get(*i).copied().unwrap_or(true)
                    }
            })
            .collect()
    }

    pub fn has_available_terror(&self) -> bool {
        !self.available_terror().is_empty()
    }

    pub fn has_available_spell(&self) -> bool {
        !self.available_spells().is_empty()
    }

    /// ¿Tiene este Héroe un hechizo de ese efecto aún sin usar?
    pub fn has_unused_spell_effect(
        &self,
        effect: crate::entity::shared::spell::SpellEffect,
    ) -> bool {
        self.spells
            .iter()
            .enumerate()
            .any(|(i, sp)| sp.effect == effect && !self.spell_used.get(i).copied().unwrap_or(true))
    }

    /// Recupera el uso de un hechizo propio con ese efecto (si estaba usado).
    pub fn recover_spell_effect(
        &mut self,
        effect: crate::entity::shared::spell::SpellEffect,
    ) -> Option<String> {
        let idx = self.spells.iter().enumerate().find_map(|(i, sp)| {
            (sp.effect == effect && self.spell_used.get(i).copied().unwrap_or(false)).then_some(i)
        })?;
        if let Some(used) = self.spell_used.get_mut(idx) {
            *used = false;
        }
        self.spells.get(idx).map(|sp| sp.name.clone())
    }

    /// Druida: Cambio de Forma se recupera al volver a los Puntos Corporales máximos.
    pub fn recover_druid_form_if_full(&mut self) -> Option<String> {
        if self.is_hero()
            && self.identity.class == "Druid"
            && self.vitality.body >= self.vitality.max_body
        {
            self.recover_spell_effect(crate::entity::shared::spell::SpellEffect::BearForm)
        } else {
            None
        }
    }

    pub fn take_damage(&mut self, amount: u8) {
        if self.dormant {
            return;
        }
        // Agua mágica (Tormento de la Reina de los Espíritus M8): todo el
        // daño que reciben los Héroes se descuenta de sus Puntos Mentales.
        if amount > 0 && amount < 200 && self.is_hero() && self.water_damage_to_mind {
            self.take_mind_damage(amount);
            return;
        }
        // Torrente Giratorio (Monje, Agua): cancela el Daño sufrido, aunque
        // sea durante el turno de un Monstruo. Agota el Estilo de Agua.
        if amount > 0
            && self.is_hero()
            && self.identity.class == "Monk"
            && self.monk_style_available(crate::entity::shared::spell::MonkStyle::Water)
        {
            self.use_monk_style(crate::entity::shared::spell::MonkStyle::Water);
            return;
        }
        if amount > 0 {
            // Alas Oscuras reactivo (Bruja): al sufrir daño en el turno de un
            // Monstruo, se activa sola si aún no se usó esta misión; anula el
            // daño y deja pendiente el teletransporte a una casilla visible.
            if self.is_hero()
                && self.identity.class == "Warlock"
                && self
                    .has_unused_spell_effect(crate::entity::shared::spell::SpellEffect::DarkWings)
            {
                if let Some(i) = self.spells.iter().enumerate().find_map(|(i, sp)| {
                    (sp.effect == crate::entity::shared::spell::SpellEffect::DarkWings
                        && !self.spell_used.get(i).copied().unwrap_or(true))
                    .then_some(i)
                }) && let Some(used) = self.spell_used.get_mut(i)
                {
                    *used = true;
                }
                self.dark_wings_teleport_pending = true;
                return;
            }
            self.cold_damage_taken = 0;
            self.modifiers.retain(|m| m.label != "Celeridad");
            if self.dark_wings {
                // Alas Oscuras: el daño se anula una vez.
                self.dark_wings = false;
                return;
            }
            // La Piel de Roca y las formas se rompen al sufrir daño.
            // Los Pasos de Araña terminan al sufrir daño.
            self.rock_skin = false;
            self.demon_form = false;
            self.bear_form = false;
            self.spider_steps = false;
        }
        self.vitality.lose_body(amount);
        // Jefes por fases (Gruzbella): al caer a 0 Cuerpo pasan a la
        // siguiente fase con sus nuevas características en lugar de morir.
        if !self.is_alive() && self.is_enemy() && self.phase_index < self.boss_phases.len() {
            let phase = self.boss_phases[self.phase_index].clone();
            self.phase_index += 1;
            self.identity.name = phase.name;
            self.fixed_movement = phase.movement;
            self.combat.attack = phase.attack;
            self.combat.defense = phase.defense;
            self.vitality.max_body = phase.body;
            self.vitality.body = phase.body;
            self.vitality.max_mind = phase.mind;
            self.vitality.mind = phase.mind;
            return;
        }
        // Tenacidad del Caballero: con escudo, sobrevive a 0 con 1 PC (1/misión).
        if !self.is_alive()
            && self.tenacity_available
            && self
                .armor_items
                .iter()
                .any(|i| matches!(i.as_str(), "shield" | "escudo_alba" | "escudo_pinchos"))
        {
            self.tenacity_available = false;
            self.vitality.body = 1;
        }
    }

    pub fn heal(&mut self, amount: u8) {
        self.vitality.heal_body(amount);
        let _ = self.recover_druid_form_if_full();
    }

    /// Aplica daño a los Puntos Mentales absorbiendo primero con la Esfera
    /// Celestial (hasta 4 puntos). Devuelve los Puntos Mentales realmente
    /// perdidos.
    pub fn take_mind_damage(&mut self, amount: u8) -> u8 {
        let mut remaining = amount;
        if self.is_hero()
            && self.artifacts.iter().any(|a| a == "esfera_celestial")
            && self.esfera_celestial_uses > 0
        {
            let absorbed = remaining.min(self.esfera_celestial_uses);
            self.esfera_celestial_uses -= absorbed;
            remaining -= absorbed;
            if self.esfera_celestial_uses == 0 {
                self.artifacts.retain(|a| a != "esfera_celestial");
            }
        }
        let lost = remaining.min(self.vitality.mind);
        self.vitality.mind -= lost;
        lost
    }

    /// Aplica daño de frío y recuerda cuánto se perdió para la Poción de
    /// Calidez. (Llamar en lugar de `take_damage` en fuentes de frío).
    pub fn take_cold_damage(&mut self, amount: u8) {
        let before = self.vitality.body;
        self.take_damage(amount);
        let lost = before.saturating_sub(self.vitality.body);
        if lost > 0 {
            self.cold_damage_taken = lost;
        }
    }

    /// Añade un modificador (objeto, carta, hechizo...).
    pub fn add_modifier(&mut self, modifier: Modifier) {
        self.modifiers.push(modifier);
    }

    /// Elimina los modificadores de una duración concreta.
    pub fn clear_modifiers(&mut self, duration: Duration) {
        self.modifiers.retain(|m| m.duration != duration);
    }

    /// Al empezar un nuevo turno: limpia efectos de turno.
    pub fn start_turn_effects(&mut self) {
        self.clear_modifiers(Duration::Turn);
        self.stone_skin = false;
        // Habilidades de la Pícara: una vez por turno.
        self.opportunity_used = false;
        self.offhand_used = false;
        self.rope_rolled = false;
        self.off_balance = false;
        self.monk_technique_used = false;
        self.cold_damage_taken = 0;
        self.warmth_used = false;
        self.ice_fallen = false;
        self.rabbit_boots_used = false;
        self.spells_cast_this_turn = 0;
        if self.spell_blocked_turns > 0 {
            self.spell_blocked_turns = self.spell_blocked_turns.saturating_sub(1);
        }
    }

    /// Al terminar la ronda: limpia efectos de ronda.
    pub fn end_round_effects(&mut self) {
        self.clear_modifiers(Duration::Turn);
        self.clear_modifiers(Duration::Round);
        self.bear_ward = None;
    }
}

impl std::fmt::Display for EntityId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
