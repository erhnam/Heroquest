use serde::{Deserialize, Serialize};

use crate::dice::{Dice, roll_defense};
use crate::entity::shared::Potion;
use crate::entity::shared::Weapon;
use crate::entity::{Entity, EntityId, EntityType, Position};
use crate::game::event::Event;
use crate::map::{
    EffectAction, EffectCondition, EffectTrigger, Map, MissionEffect, RoomTileKind, Tile, TrapType,
};
use crate::turn::HeroTurnState;
use std::collections::HashSet;

/// Botín que deja un héroe muerto: oro, pociones y arma. Otro héroe puede
/// recogerlo gratis con la acción Recoger (no consume acción).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LootPile {
    pub pos: Position,
    pub gold: u32,
    pub potions: Vec<Potion>,
    #[serde(default)]
    pub keys: Vec<String>,
    pub weapon: Option<Weapon>,
    #[serde(default)]
    pub artifacts: Vec<String>,
}

/// Nombre visible de un artefacto a partir de su id de mapa.
pub fn artifact_display_name(id: &str) -> String {
    match id {
        "retorno" => "Anillo del Retorno",
        "estrella" => "Estrella de Occidente",
        "hechizos" => "Anillo de Hechizos",
        "anillo_fortaleza" => "Anillo de Fortaleza",
        "craneo_zafiros" => "Cráneo de Zafiros",
        "brazalete_raptor" => "Brazalete Raptoguardián",
        "anillo_fuego" => "Anillo de Fuego",
        "cenizas_fenix" => "Cenizas de Fénix",
        "garra_cuervo" => "Garra de Cuervo",
        "manto_sombras" => "Manto de las Sombras",
        "botas_conejos" => "Botas de Conejo",
        "brazalete_curacion" => "Brazalete de Curación",
        "aguja_veneno" => "Aguja contra el Veneno",
        "pluma_veneno" => "Pluma Anti Veneno",
        "polvo_desaparicion" => "Polvo de Desaparición",
        "amuleto_norte" => "Amuleto del Norte",
        "brazaletes_elficos" => "Brazaletes Élficos",
        "talisman_sabiduria" => "Talismán de la Sabiduría",
        "botas_elficas" => "Botas Élficas",
        "capa_mago" => "Capa de Mago",
        "anillo_calidez" => "Anillo de Calidez",
        "brazalete_hielo" => "Brazalete de Hielo",
        "tomo_hechicero" => "Tomo de Hechicero",
        "varita_magica" => "Varita Mágica",
        "vara_telekinesis" => "Vara de Telekinesis",
        "dedo_con_anillo" => "Dedo con Anillo",
        "familiar_mago" => "Familiar de Mago",
        "esfera_celestial" => "Esfera Celestial",
        "pergamino_hechizado" => "Pergamino Hechizado",
        "varita_hueso" => "Varita de Hueso",
        "baculo_ancestral" => "Báculo Ancestral",
        "raquetas_nieve" => "Raquetas de Nieve de Velocidad",
        "vial_unguento" => "Vial de Ungüento Protector",
        "aceite_inmunidad" => "Aceite de Inmunidad",
        "cuerno_guerra" => "Cuerno de Guerra de Mando",
        "capa_elfica_paso" => "Capa Élfica de Paso",
        "relicario_sigmar" => "El Relicario de Sigmar",
        "mascara_sagrada" => "Máscara Sagrada",
        other => return other.to_string(),
    }
    .to_string()
}

impl LootPile {
    pub fn is_empty(&self) -> bool {
        self.gold == 0
            && self.potions.is_empty()
            && self.keys.is_empty()
            && self.weapon.is_none()
            && self.artifacts.is_empty()
    }

    pub fn describe(&self) -> String {
        let mut parts = Vec::new();
        if self.gold > 0 {
            parts.push(format!("{} monedas de oro", self.gold));
        }
        for potion in &self.potions {
            parts.push(potion.name.clone());
        }
        parts.extend(self.keys.iter().cloned());
        if let Some(weapon) = &self.weapon {
            parts.push(weapon.name.clone());
        }
        parts.extend(self.artifacts.iter().map(|a| artifact_display_name(a)));
        if parts.is_empty() {
            "nada".into()
        } else {
            parts.join(", ")
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct EffectContext<'a> {
    /// Héroe que dispara el efecto (buscador, el que entra en la sala...).
    pub hero: Option<EntityId>,
    /// Sala del disparador, si aplica.
    pub room: Option<u32>,
    /// Nombre del monstruo muerto (disparador `matar`).
    pub dead_enemy_name: Option<&'a str>,
    /// Raza del monstruo muerto (disparador `matar`).
    pub dead_enemy_race: Option<&'a str>,
    /// Casilla de origen del movimiento (disparadores `pisar_casilla` y
    /// `cerca_casilla`).
    pub from: Option<Position>,
    /// Casilla de destino del movimiento (disparadores `pisar_casilla` y
    /// `cerca_casilla`).
    pub to: Option<Position>,
}

/// Ficha de Hielo Mágico colocada por Muro de Hielo o Puente de Hielo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IceKind {
    /// Bloquea el paso pero no la Línea de Visión (Muro de Hielo).
    Solid,
    /// Puente de Hielo Mágico: los Héroes lo atraviesan como si no existiera.
    Bridge,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IceCell {
    pub x: i32,
    pub y: i32,
    pub kind: IceKind,
    /// Calaveras acumuladas en ataques contra la ficha (se destruye a 5).
    #[serde(default)]
    pub skulls: u8,
    /// Lanzador de Muro de Hielo: la ficha desaparece si muere.
    #[serde(default)]
    pub caster: Option<EntityId>,
}

impl IceCell {
    pub fn name(&self) -> &'static str {
        match self.kind {
            IceKind::Solid => "Hielo Sólido",
            IceKind::Bridge => "Puente de Hielo Mágico",
        }
    }
}

/// Hechizo de Terror de un monstruo listo para resolverse tras mostrar su carta.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingEnemySpell {
    pub enemy: EntityId,
    pub spell_index: usize,
    pub target: Option<EntityId>,
}

/// Contexto de efecto guardado sin préstamos para poder pausar entre acciones.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingEffectContext {
    pub hero: Option<EntityId>,
    pub room: Option<u32>,
    pub dead_enemy_name: Option<String>,
    pub dead_enemy_race: Option<String>,
}

impl PendingEffectContext {
    fn from_context(context: &EffectContext<'_>) -> Self {
        Self {
            hero: context.hero,
            room: context.room,
            dead_enemy_name: context.dead_enemy_name.map(str::to_string),
            dead_enemy_race: context.dead_enemy_race.map(str::to_string),
        }
    }

    fn as_context(&self) -> EffectContext<'_> {
        EffectContext {
            hero: self.hero,
            room: self.room,
            dead_enemy_name: self.dead_enemy_name.as_deref(),
            dead_enemy_race: self.dead_enemy_race.as_deref(),
            ..Default::default()
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingEffectBatch {
    pub effects: Vec<MissionEffect>,
    pub context: PendingEffectContext,
}

/// Efecto pausado esperando a que el jugador cierre el mensaje modal. Las
/// acciones restantes (spawns, llaves, banderas...) no se aplican hasta OK.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingEffect {
    pub message: String,
    /// Acciones restantes del efecto en curso (después del mensaje mostrado).
    pub actions: Vec<EffectAction>,
    /// Efectos candidatos posteriores del mismo lote.
    pub remaining_effects: Vec<MissionEffect>,
    /// Lotes adicionales encolados mientras estaba pausado.
    #[serde(default)]
    pub more_batches: Vec<PendingEffectBatch>,
    pub context: PendingEffectContext,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Board {
    pub map: Map,
    pub entities: Vec<Entity>,
    next_id: u64,
    pub kill_all: bool,
    pub return_to_stairs: bool,
    pub objective_met: bool,
    pub loot: Vec<LootPile>,
    /// Monstruos errantes de la misión.
    pub wandering: Vec<String>,
    /// Salas cuyo tesoro especial ya se reclamó (una vez por misión).
    pub claimed_special: HashSet<u32>,
    /// Tesoros especiales ya reclamados por índice (puede haber varios por sala).
    #[serde(default)]
    pub claimed_special_idx: HashSet<usize>,
    /// Fichas de Abrojos colocadas en el tablero.
    #[serde(default)]
    pub abrojos: Vec<Position>,
    /// Fichas de Hielo Mágico / Hielo Sólido en el tablero.
    #[serde(default)]
    pub ice_cells: Vec<IceCell>,
    /// Hechizo de Terror de un monstruo esperando que el jugador valide su carta.
    #[serde(default)]
    pub pending_enemy_spell: Option<PendingEnemySpell>,
    /// Efecto pausado esperando confirmar su mensaje modal.
    #[serde(default)]
    pub pending_effect: Option<PendingEffect>,
    /// Cola interna del turno de Zargon cuando se pausa por una carta.
    #[serde(default)]
    pub(crate) enemy_turn_queue: Vec<EntityId>,
    #[serde(default)]
    pub(crate) enemy_turn_active: bool,
    /// La UI muestra la carta del hechizo de Terror antes de aplicar su efecto.
    #[serde(default)]
    pub defer_enemy_cards: bool,
    /// Mazo de Alquimia (Pociones de La Luna del Terror).
    #[serde(default = "crate::game::alchemy::AlchemyDeck::full")]
    pub alchemy_deck: crate::game::alchemy::AlchemyDeck,
    /// Oro maldito de la mina ya cogido (Misión 10).
    #[serde(default)]
    pub mine_gold_taken: bool,
    /// Héroe que lleva el oro de la mina.
    #[serde(default)]
    pub mine_gold_carrier: Option<EntityId>,
    /// La partida ya ha salido de la escalera (evita "escapar" sin jugar).
    #[serde(default)]
    pub mission_started: bool,
    /// El grupo lleva Fichas de Disfraz activas (La Luna del Terror).
    #[serde(default)]
    pub disguised: bool,
    /// Fichas de Reputación compartidas del grupo.
    #[serde(default)]
    pub reputation: u32,
    /// Tácticas de Zargon (fácil/normal/difícil). Se guarda con la partida.
    #[serde(default)]
    pub difficulty: crate::game::Difficulty,
    /// Regla casera: los héroes y monstruos pueden atravesar muebles.
    #[serde(default)]
    pub intangible_furniture: bool,
    /// Banderas de misión activadas por la sección [EFFECT].
    #[serde(default)]
    pub effect_flags: HashSet<String>,
    /// Efectos ya disparados (los que no son repetibles).
    #[serde(default)]
    pub fired_effects: HashSet<String>,
    /// Casillas de componentes de sala ya activadas (permite distinguir
    /// regiones desconectadas que comparten ID de sala).
    #[serde(default)]
    pub activated_room_cells: HashSet<(i32, i32)>,
    /// Uso interno del Báculo Ancestral: proyecta el hechizo sobre monstruos.
    #[serde(skip)]
    pub(crate) terror_force_monster: bool,
    #[serde(skip)]
    pub(crate) terror_skip_charge: bool,
    searched_treasure: HashSet<(EntityId, u32)>,
    searched_traps: HashSet<(EntityId, u32)>,
    searched_secret_doors: HashSet<(EntityId, u32)>,
    /// Último héroe que ha abatido a un enemigo en la acción en curso; se
    /// consume en `remove_dead` para atribuir los efectos `matar`.
    #[serde(skip)]
    pub(crate) last_killer: Option<EntityId>,
}

/// Resultado de comprobar la cerradura de una puerta.
enum LockOutcome {
    Allowed,
    Blocked(String),
    TurnEnd(String),
}

impl Board {
    pub fn new(map: Map) -> Self {
        // La misión 10 usa una salida especial (todos en la escalera y 2/12).
        let has_exit = map.exit.is_some();
        let custom = map.rift.is_some() || map.heart.is_some();
        let return_to_stairs =
            !map.stairs().is_empty() && !map.has_teleport() && !has_exit && !custom;
        let wandering = map.wandering.clone();
        let disguised = map.disguise;
        let reputation = map.reputation;
        let mut board = Self {
            map,
            entities: Vec::new(),
            next_id: 1,
            kill_all: !has_exit && !custom,
            return_to_stairs,
            objective_met: false,
            loot: Vec::new(),
            wandering,
            claimed_special: HashSet::new(),
            claimed_special_idx: HashSet::new(),
            abrojos: Vec::new(),
            ice_cells: Vec::new(),
            pending_enemy_spell: None,
            pending_effect: None,
            enemy_turn_queue: Vec::new(),
            enemy_turn_active: false,
            defer_enemy_cards: false,
            alchemy_deck: crate::game::alchemy::AlchemyDeck::full(),
            mine_gold_taken: false,
            mine_gold_carrier: None,
            mission_started: false,
            disguised,
            reputation,
            difficulty: crate::game::Difficulty::default(),
            intangible_furniture: false,
            effect_flags: HashSet::new(),
            fired_effects: HashSet::new(),
            activated_room_cells: HashSet::new(),
            terror_force_monster: false,
            terror_skip_charge: false,
            searched_treasure: HashSet::new(),
            searched_traps: HashSet::new(),
            searched_secret_doors: HashSet::new(),
            last_killer: None,
        };
        // Los Abrojos colocados en el mapa como Overlay son trampas activas.
        let mut map_abrojos = Vec::new();
        for furniture in &board.map.furniture {
            if !furniture.name.to_ascii_lowercase().contains("abrojo") {
                continue;
            }
            for dy in 0..furniture.height as i32 {
                for dx in 0..furniture.width as i32 {
                    let pos = Position::new(furniture.x + dx, furniture.y + dy);
                    if !map_abrojos.contains(&pos) {
                        map_abrojos.push(pos);
                    }
                }
            }
        }
        board.abrojos = map_abrojos;
        let placements = std::mem::take(&mut board.map.entity_placements);
        for placement in placements {
            let mut entity = placement.entity;
            entity.id = board.alloc_id();
            board.entities.push(entity);
        }
        if let Some(water) = board.map.water.clone() {
            for entity in board.entities.iter_mut().filter(|e| e.is_hero()) {
                entity.water_breathing = water.magical_breathing;
                entity.water_damage_to_mind = water.damage_to_mind;
                entity.water_movement_bonus = water.movement_die_bonus;
                entity.water_air = if water.apnea_turns > 0 && !water.magical_breathing {
                    water.apnea_turns
                } else {
                    0
                };
                entity.blue_chimney_used = false;
            }
        }
        // Los aliados animales que vienen en el mapa se asignan al primer
        // Héroe libre (los escenarios ya los dan por reclutados).
        let hero_ids: Vec<EntityId> = board.living_heroes();
        let mut chosen: Vec<Option<EntityId>> = Vec::new();
        for ally_id in board
            .entities
            .iter()
            .filter(|e| e.is_animal_ally() && e.is_alive() && e.owned_by.is_none())
            .map(|e| e.id)
            .collect::<Vec<_>>()
        {
            // Un Héroe solo controla un aliado animal a la vez.
            let owner = hero_ids.iter().copied().find(|hero| {
                !chosen.contains(&Some(*hero))
                    && !board
                        .entities
                        .iter()
                        .any(|e| e.is_animal_ally() && e.is_alive() && e.owned_by == Some(*hero))
            });
            if let Some(owner) = owner {
                chosen.push(Some(owner));
                if let Some(ally) = board.entity_mut(ally_id) {
                    ally.owned_by = Some(owner);
                }
            }
        }
        board.update_visibility();
        board
    }

    /// ¿La casilla está bajo el agua según la sección `[WATER]`?
    pub fn is_water_at(&self, x: i32, y: i32) -> bool {
        let Some(water) = &self.map.water else {
            return false;
        };
        if water.submerged || water.rooms.is_empty() {
            return true;
        }
        let room = self.map.room_id_at(x, y);
        water.rooms.contains(&room)
            || self.map.room_tile_at_cell(x, y).is_some_and(|rt| {
                rt.image.starts_with("Water_room") || rt.image.starts_with("Waterfall")
            })
    }

    /// Reglas acuáticas al comenzar el turno: chimenea de llamas azules.
    pub fn start_hero_water(&mut self, hero: EntityId) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(water) = self.map.water.clone() else {
            return events;
        };
        let Some(room) = self
            .entity(hero)
            .filter(|e| e.is_hero() && e.is_alive())
            .map(|e| self.map.room_id_at(e.position.x, e.position.y))
        else {
            return events;
        };
        if water.blue_chimney_room == Some(room)
            && self.entity(hero).is_some_and(|e| !e.blue_chimney_used)
        {
            let (name, before, after) = if let Some(entity) = self.entity_mut(hero) {
                entity.blue_chimney_used = true;
                let before = entity.vitality.mind;
                entity.vitality.mind = entity.vitality.max_mind;
                (entity.name().to_string(), before, entity.vitality.mind)
            } else {
                return events;
            };
            events.push(Event::Info(format!(
                "La chimenea de llamas azules restaura la Mente de {name} ({before} -> {after})."
            )));
        }
        events
    }

    fn alloc_id(&mut self) -> EntityId {
        let id = EntityId(self.next_id);
        self.next_id += 1;
        id
    }

    /// Delthrak: al final del turno de un Héroe, cada monstruo activo con
    /// Engendrar elige entre crear un Engendro en una casilla libre adyacente
    /// o mover a todos los Engendros activos de su tipo (hasta 3 casillas);
    /// si alcanzan a un Héroe se adhieren a su carta.
    pub fn spawn_engendros(&mut self) -> Vec<Event> {
        let mut events = Vec::new();
        let spawners: Vec<(EntityId, Position)> = self
            .entities
            .iter()
            .filter(|e| e.is_enemy() && e.is_alive() && e.active && e.abilities.spawner)
            .map(|e| (e.id, e.position))
            .collect();
        for (caster, pos) in spawners {
            let living_engendros: Vec<EntityId> = self
                .entities
                .iter()
                .filter(|e| {
                    e.is_enemy()
                        && e.is_alive()
                        && crate::entity::enemy::normalize_race(&e.identity.race) == "engendro"
                })
                .map(|e| e.id)
                .collect();
            let slots = 12usize.saturating_sub(living_engendros.len());
            let dest = if slots > 0 {
                let mut found = None;
                for (dx, dy) in [
                    (1, 0),
                    (-1, 0),
                    (0, 1),
                    (0, -1),
                    (1, 1),
                    (1, -1),
                    (-1, 1),
                    (-1, -1),
                ] {
                    let candidate = pos.offset(dx, dy);
                    if self.map.is_walkable(candidate.x, candidate.y)
                        && self.entity_at(candidate.x, candidate.y).is_none()
                        && self
                            .blocking_furniture_at(candidate.x, candidate.y)
                            .is_none()
                        && !matches!(
                            self.map.tile_at(candidate.x, candidate.y),
                            Some(Tile::Wall | Tile::Blocked)
                        )
                    {
                        found = Some(candidate);
                        break;
                    }
                }
                found
            } else {
                None
            };
            let near_hero = living_engendros.iter().any(|id| {
                self.position_of(*id).is_some_and(|ep| {
                    self.living_heroes().iter().any(|h| {
                        self.position_of(*h)
                            .is_some_and(|hp| (hp.x - ep.x).abs() + (hp.y - ep.y).abs() <= 3)
                    })
                })
            });
            let choose_move = !living_engendros.is_empty() && (dest.is_none() || near_hero);
            if choose_move {
                for id in living_engendros {
                    events.extend(self.act_spawnling(id));
                }
                continue;
            }
            let Some(dest) = dest else { continue };
            let room = self.map.room_id_at(dest.x, dest.y);
            let mut engendro =
                crate::entity::enemy::new_enemy("Abomination", "Minion", None, dest, room);
            engendro.identity.name = "Engendro".to_string();
            engendro.identity.race = "Engendro".to_string();
            engendro.combat.attack = 0;
            engendro.combat.defense = 0;
            engendro.vitality = crate::entity::shared::Vitality::new(1, 0);
            engendro.fixed_movement = 3;
            engendro.abilities.agile = true;
            engendro.abilities.poisonous = true;
            engendro.abilities.small = true;
            engendro.active = true;
            let id = self.add_entity(engendro);
            let name = self
                .entity(id)
                .map(|e| e.name().to_string())
                .unwrap_or_default();
            events.push(Event::MonstersSummoned {
                caster,
                name,
                count: 1,
            });
        }
        events
    }

    /// Refuerzos de misión: al inicio de cada turno de Zargon aparecen
    /// monstruos en las casillas configuradas (sección [REFUERZOS]).
    pub fn apply_reinforcements(&mut self, dice: &mut dyn Dice) -> Vec<Event> {
        let mut events = Vec::new();
        for spec in self.map.reinforcements.clone() {
            let count = if spec.roll_red {
                dice.d6()
            } else {
                spec.per_turn
            };
            for _ in 0..count {
                let spot = spec.cells.iter().find_map(|(x, y)| {
                    if self.entity_at(*x, *y).is_none()
                        && self.blocking_furniture_at(*x, *y).is_none()
                        && self.map.is_walkable(*x, *y)
                    {
                        Some(Position::new(*x, *y))
                    } else {
                        None
                    }
                });
                let Some(pos) = spot else { break };
                let race = &spec.races[(dice.d6() as usize - 1) % spec.races.len()];
                let room = self.map.room_id_at(pos.x, pos.y);
                let mut monster = crate::entity::enemy::new_enemy(race, "Minion", None, pos, room);
                monster.active = true;
                let name = monster.name().to_string();
                self.add_entity(monster);
                events.push(Event::Info(format!(
                    "¡Refuerzos: aparece un {name} en ({},{})!",
                    pos.x, pos.y
                )));
            }
        }
        events
    }

    /// Anillo de Fuego: absorbe un hechizo de fuego y se consume tras dos.
    pub fn consume_fire_ring(&mut self, hero: EntityId) -> bool {
        let Some(entity) = self.entity_mut(hero) else {
            return false;
        };
        if !entity.artifacts.iter().any(|a| a == "anillo_fuego") || entity.fire_ring_uses == 0 {
            return false;
        }
        entity.fire_ring_uses -= 1;
        if entity.fire_ring_uses == 0 {
            entity.artifacts.retain(|a| a != "anillo_fuego");
        }
        true
    }

    /// Abrojos: coloca una ficha en cualquier casilla por la que el héroe
    /// haya pasado. No consume acción (la carta lo permite en cualquier
    /// momento del turno).
    pub fn use_abrojos(&mut self, hero: EntityId, target: Position) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(actor) = self.entity(hero) else {
            events.push(Event::Info("Héroe no disponible.".into()));
            return events;
        };
        let name = actor.name().to_string();
        if !actor.is_hero() || !actor.is_alive() {
            events.push(Event::Info("Solo un Héroe puede usar los Abrojos.".into()));
            return events;
        }
        if actor.abrojos == 0 {
            events.push(Event::Info(format!("{name} no lleva Abrojos.")));
            return events;
        }
        let tile_ok = self.map.in_bounds(target.x, target.y)
            && !matches!(
                self.map.tile_at(target.x, target.y),
                None | Some(Tile::Wall) | Some(Tile::Blocked)
            );
        if !tile_ok {
            events.push(Event::Info(
                "No puedes colocar Abrojos en esa casilla.".into(),
            ));
            return events;
        }
        let visited = actor.passed_squares.contains(&target) || actor.position == target;
        if !visited {
            events.push(Event::Info(
                "Los Abrojos solo pueden colocarse en una casilla por la que hayas pasado.".into(),
            ));
            return events;
        }
        if self.abrojos.contains(&target) {
            events.push(Event::Info(
                "Ya hay una Ficha de Abrojos en esa casilla.".into(),
            ));
            return events;
        }
        if let Some(entity) = self.entity_mut(hero) {
            entity.abrojos -= 1;
        }
        self.abrojos.push(target);
        events.push(Event::Info(format!(
            "{name} coloca una Ficha de Abrojos en ({},{}).",
            target.x, target.y
        )));
        events
    }

    /// Bomba de Humo: envuelve a un monstruo adyacente para que los héroes
    /// puedan atravesar su casilla sin ser vistos hasta su próximo turno.
    /// No consume acción (se usa durante el movimiento/turno del héroe).
    pub fn use_smoke_bomb(&mut self, hero: EntityId, target: EntityId) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(actor) = self.entity(hero) else {
            events.push(Event::Info("Héroe no disponible.".into()));
            return events;
        };
        let name = actor.name().to_string();
        if !actor.is_hero() || !actor.is_alive() {
            events.push(Event::Info(
                "Solo un Héroe puede usar la Bomba de Humo.".into(),
            ));
            return events;
        }
        if actor.smoke_bombs == 0 {
            events.push(Event::Info(format!("{name} no lleva Bombas de Humo.")));
            return events;
        }
        let Some(target_entity) = self.entity(target) else {
            events.push(Event::Info("Ese monstruo ya no está.".into()));
            return events;
        };
        if !target_entity.is_enemy() || !target_entity.is_alive() {
            events.push(Event::Info(
                "La Bomba de Humo debe envolver a un Monstruo vivo.".into(),
            ));
            return events;
        }
        if !actor
            .position
            .is_orthogonal_adjacent(&target_entity.position)
        {
            events.push(Event::Info(
                "Debes estar adyacente al Monstruo que elijas.".into(),
            ));
            return events;
        }
        if target_entity.smoked {
            events.push(Event::Info("Ese Monstruo ya está envuelto en humo.".into()));
            return events;
        }
        let target_name = target_entity.name().to_string();
        if let Some(entity) = self.entity_mut(hero) {
            entity.smoke_bombs -= 1;
        }
        if let Some(entity) = self.entity_mut(target) {
            entity.smoked = true;
        }
        events.push(Event::Info(format!(
            "{name} lanza una Bomba de Humo sobre {target_name}: los héroes pueden atravesar su casilla hasta su próximo turno."
        )));
        events
    }

    /// ¿Está el héroe junto a un Banco (o Mesa) de Alquimista? El mueble
    /// ocupa 3x2 (o el tamaño del mapa); basta una casilla ortogonalmente
    /// adyacente a cualquiera de sus casillas.
    pub fn hero_adjacent_to_alchemist(&self, hero: EntityId) -> bool {
        let Some(pos) = self.position_of(hero) else {
            return false;
        };
        self.map.furniture.iter().any(|f| {
            let name = crate::game::cartas::normalizar(&f.name);
            let is_bench = name.contains("banco del alquimista")
                || name.contains("mesa del alquimista")
                || name.contains("alchemy");
            if !is_bench {
                return false;
            }
            (f.y..f.y + f.height as i32).any(|fy| {
                (f.x..f.x + f.width as i32).any(|fx| (pos.x - fx).abs() + (pos.y - fy).abs() == 1)
            })
        })
    }

    /// Polvo de Desaparición: se lanza sobre cualquier Héroe para que pueda
    /// atravesar monstruos durante su siguiente turno (un solo uso).
    pub fn use_disappearance_dust(&mut self, user: EntityId, target: EntityId) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(actor) = self.entity(user) else {
            events.push(Event::Info("Héroe no disponible.".into()));
            return events;
        };
        let actor_name = actor.name().to_string();
        if !actor.is_hero() || !actor.is_alive() {
            events.push(Event::Info(
                "Solo un Héroe puede usar el Polvo de Desaparición.".into(),
            ));
            return events;
        }
        let Some(index) = actor
            .artifacts
            .iter()
            .position(|a| a == "polvo_desaparicion")
        else {
            events.push(Event::Info("No llevas Polvo de Desaparición.".into()));
            return events;
        };
        let Some(target_entity) = self.entity(target) else {
            events.push(Event::Info("El Héroe objetivo ya no está.".into()));
            return events;
        };
        if !target_entity.is_hero() || !target_entity.is_alive() {
            events.push(Event::Info(
                "El Polvo de Desaparición solo puede lanzarse sobre un Héroe vivo.".into(),
            ));
            return events;
        }
        let target_name = target_entity.name().to_string();
        if let Some(entity) = self.entity_mut(user)
            && index < entity.artifacts.len()
        {
            entity.artifacts.remove(index);
        }
        if let Some(entity) = self.entity_mut(target) {
            entity.dust_next_turn = true;
        }
        events.push(Event::ArtifactUsed {
            hero: user,
            name: actor_name,
            artifact: "Polvo de Desaparición".to_string(),
        });
        events.push(Event::Info(format!(
            "{target_name} podrá atravesar monstruos durante su siguiente turno."
        )));
        events
    }

    /// Varita de Hueso: una vez por misión controla a todos los Esqueletos
    /// de la habitación del Héroe durante su siguiente turno.
    pub fn use_varita_hueso(&mut self, hero: EntityId) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(actor) = self.entity(hero) else {
            events.push(Event::Info("Héroe no disponible.".into()));
            return events;
        };
        let actor_name = actor.name().to_string();
        if !actor.is_hero() || !actor.is_alive() {
            events.push(Event::Info(
                "Solo un Héroe puede usar la Varita de Hueso.".into(),
            ));
            return events;
        }
        if !actor.artifacts.iter().any(|a| a == "varita_hueso") {
            events.push(Event::Info("No llevas la Varita de Hueso.".into()));
            return events;
        }
        if actor.varita_hueso_used {
            events.push(Event::Info(
                "La Varita de Hueso solo funciona una vez por misión.".into(),
            ));
            return events;
        }
        let room = self.map.room_id_at(actor.position.x, actor.position.y);
        let skeletons: Vec<EntityId> = self
            .entities
            .iter()
            .filter(|e| {
                e.is_enemy()
                    && e.is_alive()
                    && crate::entity::enemy::normalize_race(&e.identity.race) == "skeleton"
                    && self.map.room_id_at(e.position.x, e.position.y) == room
            })
            .map(|e| e.id)
            .collect();
        if skeletons.is_empty() {
            events.push(Event::Info(
                "No hay Esqueletos en tu habitación que controlar.".into(),
            ));
            return events;
        }
        if let Some(entity) = self.entity_mut(hero) {
            entity.varita_hueso_used = true;
        }
        for id in &skeletons {
            if let Some(e) = self.entity_mut(*id) {
                e.skeleton_controlled = true;
            }
        }
        events.push(Event::ArtifactUsed {
            hero,
            name: actor_name,
            artifact: "Varita de Hueso".to_string(),
        });
        events.push(Event::Info(format!(
            "La Varita de Hueso somete a {} Esqueleto(s) de la habitación durante su siguiente turno.",
            skeletons.len()
        )));
        events
    }

    /// Familiar de Mago: una vez, delante de una puerta cerrada, revela por
    /// mensaje telepático los monstruos y muebles que hay detrás.
    pub fn use_familiar(&mut self, hero: EntityId, dir: crate::game::Direction) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(actor) = self.entity(hero) else {
            events.push(Event::Info("Héroe no disponible.".into()));
            return events;
        };
        let actor_name = actor.name().to_string();
        if !actor.is_hero() || !actor.is_alive() {
            events.push(Event::Info(
                "Solo un Héroe puede usar al Familiar de Mago.".into(),
            ));
            return events;
        }
        let Some(index) = actor.artifacts.iter().position(|a| a == "familiar_mago") else {
            events.push(Event::Info("No llevas al Familiar de Mago.".into()));
            return events;
        };
        let (dx, dy) = dir.delta();
        let pos = actor.position;
        let target = pos.offset(dx, dy);
        let mut behind: Option<Position> = None;
        if let Some(i) = self.map.door_between(pos.x, pos.y, target.x, target.y) {
            if self.map.doors[i].open {
                events.push(Event::Info("Esa puerta ya está abierta.".into()));
                return events;
            }
            behind = Some(target);
        } else {
            match self.map.tile_at(target.x, target.y) {
                Some(crate::map::Tile::Door { open: false })
                | Some(crate::map::Tile::SecretDoor {
                    discovered: true,
                    open: false,
                }) => {
                    behind = Some(target.offset(dx, dy));
                }
                _ => {}
            }
        }
        let Some(behind) = behind else {
            events.push(Event::Info(
                "No hay ninguna puerta cerrada en esa dirección.".into(),
            ));
            return events;
        };
        let room = self.map.room_id_at(behind.x, behind.y);
        let mut monsters: Vec<String> = Vec::new();
        for e in self.entities.iter().filter(|e| {
            e.is_enemy()
                && e.is_alive()
                && (if room > 0 {
                    self.map.room_id_at(e.position.x, e.position.y) == room
                } else {
                    e.position == behind
                })
        }) {
            let n = e.name().to_string();
            if !monsters.contains(&n) {
                monsters.push(n);
            }
        }
        let mut furniture: Vec<String> = Vec::new();
        for f in self.map.furniture.iter().filter(|f| {
            if room > 0 {
                f.room_id == room
            } else {
                f.covers(behind.x, behind.y)
            }
        }) {
            if !furniture.contains(&f.name) {
                furniture.push(f.name.clone());
            }
        }
        if let Some(entity) = self.entity_mut(hero)
            && index < entity.artifacts.len()
        {
            entity.artifacts.remove(index);
        }
        events.push(Event::ArtifactUsed {
            hero,
            name: actor_name,
            artifact: "Familiar de Mago".to_string(),
        });
        let mut parts = Vec::new();
        if monsters.is_empty() {
            parts.push("ningún monstruo".to_string());
        } else {
            parts.push(format!("monstruos: {}", monsters.join(", ")));
        }
        if furniture.is_empty() {
            parts.push("ningún mueble".to_string());
        } else {
            parts.push(format!("muebles: {}", furniture.join(", ")));
        }
        events.push(Event::Info(format!(
            "El ratón de {hero_name} se cuela bajo la puerta y te susurra: {}.",
            parts.join("; "),
            hero_name = self
                .entity(hero)
                .map(|e| e.name().to_string())
                .unwrap_or_default()
        )));
        events
    }

    /// Vara de Telekinesis: una vez por misión atrapa a un Monstruo visible;
    /// pierde su siguiente turno salvo que saque un 6 en sus dados de Mente.
    pub fn use_telekinesis(
        &mut self,
        user: EntityId,
        target: EntityId,
        dice: &mut dyn Dice,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(actor) = self.entity(user) else {
            events.push(Event::Info("Héroe no disponible.".into()));
            return events;
        };
        let actor_name = actor.name().to_string();
        if !actor.is_hero() || !actor.is_alive() {
            events.push(Event::Info(
                "Solo un Héroe puede usar la Vara de Telekinesis.".into(),
            ));
            return events;
        }
        if !actor.artifacts.iter().any(|a| a == "vara_telekinesis") {
            events.push(Event::Info("No llevas la Vara de Telekinesis.".into()));
            return events;
        }
        if actor.telekinesis_used {
            events.push(Event::Info(
                "La Vara de Telekinesis solo puede usarse una vez por misión.".into(),
            ));
            return events;
        }
        let Some(target_entity) = self.entity(target) else {
            events.push(Event::Info("Ese Monstruo ya no está.".into()));
            return events;
        };
        if !target_entity.is_enemy() || !target_entity.is_alive() {
            events.push(Event::Info(
                "La Vara de Telekinesis debe usarse sobre un Monstruo vivo.".into(),
            ));
            return events;
        }
        if !self.line_of_sight(actor.position, target_entity.position) {
            events.push(Event::Info(
                "Debes ver al Monstruo para usar la Vara de Telekinesis.".into(),
            ));
            return events;
        }
        let target_name = target_entity.name().to_string();
        let mind = target_entity.vitality.mind;
        let mut rolls = Vec::new();
        let mut resisted = false;
        for _ in 0..mind {
            let roll = dice.d6();
            rolls.push(roll);
            if roll == 6 {
                resisted = true;
            }
        }
        if let Some(entity) = self.entity_mut(user) {
            entity.telekinesis_used = true;
        }
        if !resisted && let Some(entity) = self.entity_mut(target) {
            entity.stunned_turns = entity.stunned_turns.max(1);
        }
        events.push(Event::ArtifactUsed {
            hero: user,
            name: actor_name,
            artifact: "Vara de Telekinesis".to_string(),
        });
        events.push(Event::Info(if resisted {
            format!(
                "{target_name} resiste la Vara de Telekinesis (dados rojos: {}).",
                rolls
                    .iter()
                    .map(|r| r.to_string())
                    .collect::<Vec<_>>()
                    .join(",")
            )
        } else {
            format!(
                "¡{target_name} queda atrapado en el campo de fuerza y pierde su siguiente turno!"
            )
        }));
        events
    }

    /// Dedo con Anillo: un uso almacenado de Fuego de la Ira contra un
    /// Monstruo visible; 1 PC salvo que saque 5-6 en 1 Dado Rojo.
    pub fn use_dedo_anillo(
        &mut self,
        user: EntityId,
        target: EntityId,
        dice: &mut dyn Dice,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(actor) = self.entity(user) else {
            events.push(Event::Info("Héroe no disponible.".into()));
            return events;
        };
        let actor_name = actor.name().to_string();
        if !actor.is_hero() || !actor.is_alive() {
            events.push(Event::Info(
                "Solo un Héroe puede usar el Dedo con Anillo.".into(),
            ));
            return events;
        }
        if !actor.artifacts.iter().any(|a| a == "dedo_con_anillo") {
            events.push(Event::Info("No llevas el Dedo con Anillo.".into()));
            return events;
        }
        if actor.dedo_anillo_used {
            events.push(Event::Info(
                "El Dedo con Anillo ya ha gastado su Fuego de la Ira.".into(),
            ));
            return events;
        }
        let Some(target_entity) = self.entity(target) else {
            events.push(Event::Info("Ese Monstruo ya no está.".into()));
            return events;
        };
        if !target_entity.is_enemy() || !target_entity.is_alive() {
            events.push(Event::Info(
                "Fuego de la Ira debe lanzarse sobre un Monstruo vivo.".into(),
            ));
            return events;
        }
        if !self.line_of_sight(actor.position, target_entity.position) {
            events.push(Event::Info(
                "Debes ver al Monstruo para lanzarle Fuego de la Ira.".into(),
            ));
            return events;
        }
        let target_name = target_entity.name().to_string();
        if let Some(entity) = self.entity_mut(user) {
            entity.dedo_anillo_used = true;
        }
        let roll = dice.d6();
        let resisted = roll >= 5;
        let immune = self.entity(target).is_some_and(|e| e.abilities.fire_immune);
        if !resisted
            && !immune
            && let Some(entity) = self.entity_mut(target)
        {
            entity.take_damage(1);
        }
        events.push(Event::ArtifactUsed {
            hero: user,
            name: actor_name,
            artifact: "Dedo con Anillo".to_string(),
        });
        events.push(Event::Info(if immune {
            format!("{target_name} es inmune al Fuego de la Ira.")
        } else if resisted {
            format!("{target_name} resiste el Fuego de la Ira (dado rojo {roll}).")
        } else {
            format!("¡Fuego de la Ira alcanza a {target_name}: 1 Punto Corporal de daño! (dado rojo {roll})")
        }));
        events
    }

    /// Tomo de Hechicero: recupera todos los hechizos gastados una vez por
    /// misión (solo si el Héroe puede lanzar hechizos).
    pub fn use_wizard_tome(&mut self, hero: EntityId) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(actor) = self.entity(hero) else {
            events.push(Event::Info("Héroe no disponible.".into()));
            return events;
        };
        let name = actor.name().to_string();
        if !actor.is_hero() || !actor.is_alive() {
            events.push(Event::Info(
                "Solo un Héroe puede leer el Tomo de Hechicero.".into(),
            ));
            return events;
        }
        if !actor.artifacts.iter().any(|a| a == "tomo_hechicero") {
            events.push(Event::Info("No llevas el Tomo de Hechicero.".into()));
            return events;
        }
        if actor.tome_used {
            events.push(Event::Info(
                "El Tomo de Hechicero solo puede usarse una vez por misión.".into(),
            ));
            return events;
        }
        if actor.spells.is_empty() {
            events.push(Event::Info(
                "Solo un Héroe que pueda lanzar Hechizos puede leer el Tomo.".into(),
            ));
            return events;
        }
        let spent = actor.spell_used.iter().filter(|u| **u).count();
        if spent == 0 {
            events.push(Event::Info(
                "No tienes hechizos gastados que recuperar.".into(),
            ));
            return events;
        }
        if let Some(entity) = self.entity_mut(hero) {
            for used in entity.spell_used.iter_mut() {
                *used = false;
            }
            entity.tome_used = true;
        }
        events.push(Event::ArtifactUsed {
            hero,
            name: name.clone(),
            artifact: "Tomo de Hechicero".to_string(),
        });
        events.push(Event::Info(format!(
            "{name} lee el Tomo de Hechicero y recupera {spent} hechizo(s)."
        )));
        events
    }

    /// Brazalete de Curación: restaura 2 PC perdidos (1/misión; gratis).
    pub fn use_healing_bracelet(&mut self, hero: EntityId) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(actor) = self.entity(hero) else {
            events.push(Event::Info("Héroe no disponible.".into()));
            return events;
        };
        let name = actor.name().to_string();
        if !actor.is_hero() || !actor.is_alive() {
            events.push(Event::Info(
                "Solo un Héroe puede usar el Brazalete de Curación.".into(),
            ));
            return events;
        }
        if !actor.artifacts.iter().any(|a| a == "brazalete_curacion") {
            events.push(Event::Info("No llevas el Brazalete de Curación.".into()));
            return events;
        }
        if actor.healing_bracelet_used {
            events.push(Event::Info(
                "El Brazalete de Curación solo puede usarse una vez por misión.".into(),
            ));
            return events;
        }
        if actor.vitality.body >= actor.vitality.max_body {
            events.push(Event::Info(
                "No tienes Puntos Corporales perdidos que restaurar.".into(),
            ));
            return events;
        }
        let before = actor.vitality.body;
        if let Some(entity) = self.entity_mut(hero) {
            entity.heal(2);
            entity.healing_bracelet_used = true;
        }
        let healed = self
            .entity(hero)
            .map(|e| e.vitality.body.saturating_sub(before))
            .unwrap_or(0);
        events.push(Event::ArtifactUsed {
            hero,
            name,
            artifact: "Brazalete de Curación".to_string(),
        });
        events.push(Event::Info(format!(
            "El Brazalete de Curación restaura {healed} Punto(s) Corporal(es)."
        )));
        events
    }

    /// Manto de las Sombras (acción, 1/misión): el héroe se vuelve incorpóreo
    /// para su próximo movimiento (A Través de la Roca + Niebla).
    /// Cuerno de Guerra de Mando: el Héroe lo hace sonar como acción para
    /// ordenar a los mercenarios de su misma habitación que actúen tras su
    /// turno (con +2 Dados Rojos de movimiento). Una vez por misión.
    pub fn use_war_horn(&mut self, hero: EntityId, turn: &mut HeroTurnState) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(actor) = self.entity(hero) else {
            events.push(Event::Info("Héroe no disponible.".into()));
            return events;
        };
        let name = actor.name().to_string();
        if !actor.is_hero() || !actor.is_alive() {
            events.push(Event::Info(
                "Solo un Héroe vivo puede hacer sonar el Cuerno de Guerra.".into(),
            ));
            return events;
        }
        if !actor
            .artifacts
            .iter()
            .any(|a| a.eq_ignore_ascii_case("cuerno_guerra"))
        {
            events.push(Event::Info(
                "No llevas el Cuerno de Guerra de Mando.".into(),
            ));
            return events;
        }
        if actor.war_horn_used {
            events.push(Event::Info(
                "El Cuerno de Guerra de Mando solo puede usarse una vez por misión.".into(),
            ));
            return events;
        }
        if !turn.can_take_action() {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "Ya has realizado tu acción este turno.".into(),
            });
            return events;
        }
        let pos = actor.position;
        let room = self.map.room_id_at(pos.x, pos.y);
        let mercs: Vec<EntityId> = self
            .entities
            .iter()
            .filter(|e| {
                e.is_mercenary()
                    && e.is_alive()
                    && self.map.room_id_at(e.position.x, e.position.y) == room
            })
            .map(|e| e.id)
            .collect();
        if mercs.is_empty() {
            events.push(Event::Info(
                "No hay ningún mercenario en tu misma habitación al que dar órdenes.".into(),
            ));
            return events;
        }
        if let Some(entity) = self.entity_mut(hero) {
            entity.war_horn_used = true;
        }
        for id in &mercs {
            if let Some(entity) = self.entity_mut(*id) {
                entity.horn_ordered = true;
            }
        }
        turn.take_action();
        events.push(Event::ArtifactUsed {
            hero,
            name: name.clone(),
            artifact: "Cuerno de Guerra de Mando".to_string(),
        });
        events.push(Event::Info(format!(
            "{} hace sonar el Cuerno de Guerra: {} mercenario(s) de la habitación actuarán tras su turno con 2 Dados Rojos extra de movimiento.",
            name,
            mercs.len()
        )));
        events
    }

    /// Máscara Sagrada: una vez por misión, permite atravesar casillas
    /// ocupadas por enemigos durante este turno (sin poder terminar en ellas).
    pub fn use_sacred_mask(&mut self, hero: EntityId) -> Vec<Event> {
        let Some(actor) = self.entity(hero) else {
            return vec![Event::Info("Héroe no disponible.".into())];
        };
        let name = actor.name().to_string();
        if !actor.is_hero() || !actor.is_alive() {
            return vec![Event::Info(
                "Solo un Héroe puede usar la Máscara Sagrada.".into(),
            )];
        }
        if !actor.artifacts.iter().any(|a| a == "mascara_sagrada") {
            return vec![Event::Info("No llevas la Máscara Sagrada.".into())];
        }
        if actor.sacred_mask_used {
            return vec![Event::Info(
                "La Máscara Sagrada solo puede usarse una vez por misión.".into(),
            )];
        }
        if let Some(entity) = self.entity_mut(hero) {
            entity.sacred_mask_used = true;
            entity.sacred_mask_active = true;
        }
        vec![Event::Info(format!(
            "{name} activa la Máscara Sagrada: este turno puede atravesar casillas ocupadas por enemigos, pero no terminar en ellas."
        ))]
    }

    pub fn use_shadow_cloak(&mut self, hero: EntityId, turn: &mut HeroTurnState) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(actor) = self.entity(hero) else {
            events.push(Event::Info("Héroe no disponible.".into()));
            return events;
        };
        let name = actor.name().to_string();
        if !actor.is_hero() || !actor.is_alive() {
            events.push(Event::Info(
                "Solo un Héroe puede usar el Manto de las Sombras.".into(),
            ));
            return events;
        }
        if !actor.artifacts.iter().any(|a| a == "manto_sombras") {
            events.push(Event::Info("No llevas el Manto de las Sombras.".into()));
            return events;
        }
        if actor.shadow_cloak_used {
            events.push(Event::Info(
                "El Manto de las Sombras solo puede usarse una vez por misión.".into(),
            ));
            return events;
        }
        if let Some(blocked) = self.sharing_blocked(hero) {
            if let Event::Blocked { reason, .. } = blocked {
                events.push(Event::Info(reason));
            }
            return events;
        }
        if !turn.can_take_action() {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "Ya has realizado tu acción este turno.".into(),
            });
            return events;
        }
        let ready_now = !turn.moved;
        if let Some(entity) = self.entity_mut(hero) {
            entity.shadow_cloak_used = true;
            entity.shadow_walk = true;
            entity.shadow_walk_ready = ready_now;
            entity.phase_walls = true;
            entity.fog = true;
        }
        turn.take_action();
        events.push(Event::ArtifactUsed {
            hero,
            name,
            artifact: "Manto de las Sombras".to_string(),
        });
        events.push(Event::Info(
            "Se vuelve incorpóreo: en su próximo movimiento atravesará paredes y monstruos como con A Través de la Roca y Niebla.".into(),
        ));
        events
    }

    /// Cenizas de Fénix como Reactivo: 5 Pociones de Curación o 1 Elixir de
    /// Vida (requiere Estuche de Reactivos, acción y Banco de Alquimista).
    pub fn craft_with_phoenix_ashes(
        &mut self,
        hero: EntityId,
        choice: usize,
        turn: &mut HeroTurnState,
        dice: &mut dyn Dice,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(actor) = self.entity(hero) else {
            events.push(Event::Info("Héroe no disponible.".into()));
            return events;
        };
        let name = actor.name().to_string();
        if !actor.is_hero() || !actor.is_alive() {
            events.push(Event::Info("Solo un Héroe puede elaborar Pociones.".into()));
            return events;
        }
        if !turn.can_take_action() {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "Ya has realizado tu acción este turno.".into(),
            });
            return events;
        }
        if actor.reagent_case_uses == 0 {
            events.push(Event::Info(format!(
                "{name} no lleva el Estuche de Reactivos."
            )));
            return events;
        }
        if !actor.artifacts.iter().any(|a| a == "cenizas_fenix") {
            events.push(Event::Info("No llevas las Cenizas de Fénix.".into()));
            return events;
        }
        if !self.hero_adjacent_to_alchemist(hero) {
            events.push(Event::Info(
                "Debes estar adyacente a un Banco de Alquimista para usar el Estuche de Reactivos."
                    .into(),
            ));
            return events;
        }
        let (label, potions) = match choice {
            0 => {
                let Some(potion) = crate::game::alchemy::potion_from_catalog("Poción de Curación")
                    .or_else(|| crate::entity::shared::potion::by_name("Poción de curación"))
                else {
                    events.push(Event::Info("No se encuentra la Poción de Curación.".into()));
                    return events;
                };
                ("5 Pociones de Curación".to_string(), vec![potion; 5])
            }
            1 => {
                let Some(potion) = crate::entity::shared::potion::by_name("Elixir de Vida") else {
                    events.push(Event::Info("No se encuentra el Elixir de Vida.".into()));
                    return events;
                };
                ("1 Elixir de Vida".to_string(), vec![potion])
            }
            _ => {
                events.push(Event::Info("Opción de elaboración no válida.".into()));
                return events;
            }
        };
        let used_before = self.entity(hero).map(|e| e.reagent_case_uses).unwrap_or(0);
        if let Some(entity) = self.entity_mut(hero) {
            entity.artifacts.retain(|a| a != "cenizas_fenix");
            entity.reagent_case_uses = entity.reagent_case_uses.saturating_sub(1);
            entity.potions.extend(potions);
        }
        let _ = dice;
        turn.take_action();
        let remaining = used_before.saturating_sub(1);
        events.push(Event::Info(format!(
            "{name} usa las Cenizas de Fénix como Reactivo: elabora {label}. Usos restantes del Estuche: {remaining}."
        )));
        if remaining == 0 {
            events.push(Event::Info(
                "El Estuche de Reactivos se ha agotado y se pierde.".into(),
            ));
        }
        events
    }

    /// Consumir un Reactivo por su efecto inmediato (Flor +1 PC, Planta +1 PM).
    /// No consume acción.
    pub fn consume_reagent(&mut self, hero: EntityId, index: usize) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(actor) = self.entity(hero) else {
            events.push(Event::Info("Héroe no disponible.".into()));
            return events;
        };
        let name = actor.name().to_string();
        if !actor.is_hero() || !actor.is_alive() {
            events.push(Event::Info(
                "Solo un Héroe puede consumir Reactivos.".into(),
            ));
            return events;
        }
        let Some(reagent_id) = actor.reagents.get(index).cloned() else {
            events.push(Event::Info("Ese Reactivo ya no está.".into()));
            return events;
        };
        let Some(kind) = crate::game::alchemy::ReagentKind::from_id(&reagent_id) else {
            events.push(Event::Info("Reactivo desconocido.".into()));
            return events;
        };
        let Some((body, mind)) = kind.consume_heal() else {
            events.push(Event::Info(format!(
                "{} no puede consumirse directamente; úsalo como Reactivo.",
                kind.name()
            )));
            return events;
        };
        if let Some(entity) = self.entity_mut(hero) {
            entity.reagents.remove(index);
            if body > 0 {
                entity.heal(body);
            }
            if mind > 0 {
                entity.vitality.mind = entity
                    .vitality
                    .mind
                    .saturating_add(mind)
                    .min(entity.vitality.max_mind);
            }
        }
        events.push(Event::Info(format!(
            "{name} consume {} y recupera {}{}{}.",
            kind.name(),
            body,
            if body > 0 { " PC" } else { "" },
            if mind > 0 {
                if body > 0 { " y 1 PM" } else { "1 PM" }
            } else {
                ""
            }
        )));
        events
    }

    /// Elaborar una Poción con el Estuche de Reactivos (acción) junto a un
    /// Banco de Alquimista. `choice` indexa las opciones de `ReagentKind`.
    pub fn craft_potion(
        &mut self,
        hero: EntityId,
        reagent_index: usize,
        choice: usize,
        turn: &mut HeroTurnState,
        dice: &mut dyn Dice,
    ) -> Vec<Event> {
        use crate::game::alchemy::{CraftOutcome, ReagentKind};
        let mut events = Vec::new();
        let Some(actor) = self.entity(hero) else {
            events.push(Event::Info("Héroe no disponible.".into()));
            return events;
        };
        let name = actor.name().to_string();
        if !actor.is_hero() || !actor.is_alive() {
            events.push(Event::Info("Solo un Héroe puede elaborar Pociones.".into()));
            return events;
        }
        if !turn.can_take_action() {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "Ya has realizado tu acción este turno.".into(),
            });
            return events;
        }
        if actor.reagent_case_uses == 0 {
            events.push(Event::Info(format!(
                "{name} no lleva el Estuche de Reactivos."
            )));
            return events;
        }
        let Some(reagent_id) = actor.reagents.get(reagent_index).cloned() else {
            events.push(Event::Info("Ese Reactivo ya no está.".into()));
            return events;
        };
        let Some(kind) = ReagentKind::from_id(&reagent_id) else {
            events.push(Event::Info("Reactivo desconocido.".into()));
            return events;
        };
        if !self.hero_adjacent_to_alchemist(hero) {
            events.push(Event::Info(
                "Debes estar adyacente a un Banco de Alquimista para usar el Estuche de Reactivos."
                    .into(),
            ));
            return events;
        }
        let outcomes = kind.craft_outcomes();
        let Some(&outcome) = outcomes.get(choice) else {
            events.push(Event::Info("Opción de elaboración no válida.".into()));
            return events;
        };
        // Resuelve el resultado antes de consumir el reactivo para no gastarlo
        // si el mazo de Alquimia está vacío.
        let (outcome_text, potion_to_add, holy_water) = match outcome {
            CraftOutcome::Potion(potion_name) => {
                let Some(potion) = crate::game::alchemy::potion_from_catalog(potion_name) else {
                    events.push(Event::Info(format!(
                        "No se encuentra la poción {potion_name} en el catálogo."
                    )));
                    return events;
                };
                (format!("elabora {}", potion.name), Some(potion), false)
            }
            CraftOutcome::HolyWater => ("elabora Agua Bendita".to_string(), None, true),
            CraftOutcome::RandomPotion => {
                let Some(potion) = self.alchemy_deck.draw() else {
                    events.push(Event::Info(
                        "El mazo de Alquimia está vacío: no se puede elaborar la Poción al azar."
                            .into(),
                    ));
                    return events;
                };
                (
                    format!("elabora {} (Poción al azar)", potion.name),
                    Some(potion),
                    false,
                )
            }
        };
        let used_before = self.entity(hero).map(|e| e.reagent_case_uses).unwrap_or(0);
        if let Some(entity) = self.entity_mut(hero) {
            if reagent_index < entity.reagents.len() {
                entity.reagents.remove(reagent_index);
            }
            entity.reagent_case_uses = entity.reagent_case_uses.saturating_sub(1);
            if let Some(potion) = potion_to_add {
                entity.potions.push(potion);
            }
            if holy_water {
                entity.holy_water += 1;
            }
        }
        let _ = dice;
        turn.take_action();
        let remaining = used_before.saturating_sub(1);
        events.push(Event::Info(format!(
            "{name} usa el Estuche de Reactivos con {}: {outcome_text}. Usos restantes: {remaining}.",
            kind.name()
        )));
        if remaining == 0 {
            events.push(Event::Info(
                "El Estuche de Reactivos se ha agotado y se pierde.".into(),
            ));
        }
        events
    }

    /// Restricciones de clase/raza para portar ciertos artefactos.
    pub fn artifact_deny_reason(entity: &crate::entity::Entity, artifact: &str) -> Option<String> {
        match artifact {
            "amuleto_norte"
                if crate::entity::hero::normalize_class(&entity.identity.class) != "Barbarian" =>
            {
                Some(format!(
                    "{} no puede portar el Amuleto del Norte: solo un Bárbaro.",
                    entity.name()
                ))
            }
            "brazaletes_elficos" | "botas_elficas" if !entity.is_elf() => Some(format!(
                "{} no puede usar ese artefacto élfico: solo una elfa.",
                entity.name()
            )),
            "tomo_hechicero" if entity.spells.is_empty() => Some(format!(
                "{} no puede leer el Tomo de Hechicero: no puede lanzar Hechizos.",
                entity.name()
            )),
            "capa_mago" if !matches!(entity.identity.class.as_str(), "Mage" | "Warlock") => {
                Some(format!(
                    "{} no puede usar la Capa de Mago: solo el Mago.",
                    entity.name()
                ))
            }
            _ => None,
        }
    }

    /// ¿Puede el héroe usar la Capa Élfica de Paso? Solo una elfa con usos.
    pub fn can_use_elf_cloak(&self, hero: EntityId) -> bool {
        self.entity(hero).is_some_and(|e| {
            e.is_hero()
                && e.is_alive()
                && e.is_elf()
                && e.capa_elfica_uses > 0
                && e.artifacts.iter().any(|a| a == "capa_elfica_paso")
        })
    }

    fn consume_elf_cloak(&mut self, hero: EntityId) -> Option<Event> {
        let entity = self.entity(hero)?;
        if entity.capa_elfica_uses == 0 || !entity.artifacts.iter().any(|a| a == "capa_elfica_paso")
        {
            return None;
        }
        let left = entity.capa_elfica_uses.saturating_sub(1);
        let name = entity.name().to_string();
        if let Some(entity) = self.entity_mut(hero) {
            entity.capa_elfica_uses = left;
            if left == 0 {
                entity.artifacts.retain(|a| a != "capa_elfica_paso");
            }
        }
        Some(Event::Info(if left == 0 {
            format!(
                "{name} usa la Capa Élfica de Paso: era su tercer y último uso y la Capa se descarta."
            )
        } else {
            format!("{name} usa la Capa Élfica de Paso: quedan {left} usos.")
        }))
    }

    pub fn ice_cell_at(&self, x: i32, y: i32) -> Option<&IceCell> {
        self.ice_cells.iter().find(|c| c.x == x && c.y == y)
    }

    pub fn ice_cell_at_mut(&mut self, x: i32, y: i32) -> Option<&mut IceCell> {
        self.ice_cells.iter_mut().find(|c| c.x == x && c.y == y)
    }

    pub fn is_solid_ice(&self, x: i32, y: i32) -> bool {
        self.ice_cell_at(x, y)
            .is_some_and(|c| c.kind == IceKind::Solid)
    }

    pub fn is_ice_bridge(&self, x: i32, y: i32) -> bool {
        self.ice_cell_at(x, y)
            .is_some_and(|c| c.kind == IceKind::Bridge)
    }

    pub(crate) fn place_ice_cell(
        &mut self,
        x: i32,
        y: i32,
        kind: IceKind,
        caster: Option<EntityId>,
    ) -> bool {
        if self.ice_cell_at(x, y).is_some() {
            return false;
        }
        self.ice_cells.push(IceCell {
            x,
            y,
            kind,
            skulls: 0,
            caster,
        });
        true
    }

    /// ¿Puede el Héroe atacar una ficha de Hielo Mágico en `(x, y)`?
    pub fn can_attack_ice(&self, attacker: EntityId, x: i32, y: i32) -> bool {
        let Some(a) = self.entity(attacker) else {
            return false;
        };
        if !a.is_hero() || !a.is_alive() || self.ice_cell_at(x, y).is_none() {
            return false;
        }
        if !self.map.in_bounds(x, y) || !self.map.is_visible(x, y) {
            return false;
        }
        let target = Position::new(x, y);
        if a.has_ranged_attack() {
            let distance = a.position.manhattan(&target) as u32;
            let min_range = a.weapon.as_ref().map(|w| w.min_range).unwrap_or(1);
            return distance >= min_range
                && distance <= a.attack_range()
                && self.line_of_sight(a.position, target);
        }
        let dx = (a.position.x - x).abs();
        let dy = (a.position.y - y).abs();
        dx.max(dy) == 1 && self.line_of_sight(a.position, target)
    }

    /// Ataque con arma contra una ficha de Hielo Mágico/Sólido: tira 3
    /// Dados de Combate; acumula Calaveras y la destruye al llegar a 5.
    pub fn attack_ice(
        &mut self,
        attacker: EntityId,
        x: i32,
        y: i32,
        turn: Option<&mut HeroTurnState>,
        dice: &mut dyn Dice,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(entity) = self.entity(attacker) else {
            return events;
        };
        let name = entity.name().to_string();
        if !entity.is_hero() {
            return events;
        }
        if let Some(t) = turn.as_ref()
            && !t.can_take_action()
        {
            events.push(Event::Blocked {
                hero: attacker,
                name,
                reason: "Ya has realizado tu acción.".into(),
            });
            return events;
        }
        if !self.can_attack_ice(attacker, x, y) {
            events.push(Event::Blocked {
                hero: attacker,
                name,
                reason: "No hay Hielo Mágico al alcance y a la vista.".into(),
            });
            return events;
        }
        let faces = crate::dice::roll_attack_faces(dice, 3);
        let hits = faces.iter().filter(|f| f.is_skull()).count() as u8;
        let cell_name = self
            .ice_cell_at(x, y)
            .map(|c| c.name().to_string())
            .unwrap_or_else(|| "Hielo Mágico".to_string());
        let (total, destroyed) = if let Some(cell) = self.ice_cell_at_mut(x, y) {
            cell.skulls = cell.skulls.saturating_add(hits);
            (cell.skulls, cell.skulls >= 5)
        } else {
            (0, false)
        };
        if destroyed {
            self.ice_cells.retain(|c| c.x != x || c.y != y);
        }
        if let Some(t) = turn {
            t.take_action();
        }
        events.push(Event::Info(format!(
            "{name} ataca {cell_name} en ({x},{y}): {hits} calavera(s), total {total}/5.{}",
            if destroyed {
                " ¡La ficha se destruye!"
            } else {
                ""
            }
        )));
        events
    }

    pub fn abrojos_at(&self, pos: Position) -> bool {
        self.abrojos.contains(&pos)
    }

    /// Si el ser entra en una casilla con Abrojos, tira un Dado de Combate:
    /// con Escudo Blanco sigue; con cualquier otro resultado su movimiento
    /// termina. Devuelve (se_detiene, evento) si había ficha.
    pub(crate) fn abrojos_move_check(
        &mut self,
        mover: EntityId,
        to: Position,
        dice: &mut dyn Dice,
    ) -> Option<(bool, Event)> {
        if !self.abrojos.contains(&to) {
            return None;
        }
        let face = dice.face();
        let name = self
            .entity(mover)
            .map(|e| e.name().to_string())
            .unwrap_or_else(|| "Un ser".to_string());
        let stopped = !face.is_white();
        let event = Event::Info(format!(
            "{name} pisa los Abrojos de ({},{}): saca {}{}.",
            to.x,
            to.y,
            face.glyph(),
            if stopped {
                " — su movimiento termina"
            } else {
                " (Escudo Blanco): puede continuar"
            }
        ));
        Some((stopped, event))
    }

    /// Retira la ficha de Abrojos si un ser termina su turno sobre ella.
    pub fn remove_abrojos_under(&mut self, entity: EntityId) -> Option<Event> {
        let pos = self.entity(entity)?.position;
        let idx = self.abrojos.iter().position(|p| *p == pos)?;
        self.abrojos.remove(idx);
        Some(Event::Info(format!(
            "Se retira la Ficha de Abrojos de ({},{}).",
            pos.x, pos.y
        )))
    }

    /// Delthrak: peligros al terminar el turno del Héroe (Estatua maldita de
    /// la Misión 4: Dado Rojo, 1-3 pierde 1 PC).
    pub fn end_turn_hazards(&mut self, hero: EntityId, dice: &mut dyn Dice) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(pos) = self.position_of(hero) else {
            return events;
        };
        if !self.entity(hero).is_some_and(|e| e.is_alive()) {
            return events;
        }
        if self.cursed_statue_room_at(pos.x, pos.y) {
            let roll = dice.d6();
            let name = self
                .entity(hero)
                .map(|e| e.name().to_string())
                .unwrap_or_default();
            events.push(Event::DungeonRedRoll {
                title: format!("Estatua maldita ({name})"),
                faces: vec![roll],
                result: if roll <= 3 {
                    "1-3: pierde 1 Punto Corporal.".into()
                } else {
                    "4-6: no ocurre nada.".into()
                },
            });
            if roll <= 3 {
                if let Some(entity) = self.entity_mut(hero) {
                    entity.take_damage(1);
                }
                events.push(Event::HazardDrawn {
                    hero,
                    name,
                    hazard: format!("Estatua maldita (dado rojo {roll})"),
                    damage: 1,
                    card: None,
                });
            }
        }
        // Agua: apnea (Torre del Agua, M11). Sin Orbe ni respiración mágica,
        // el Héroe pierde un turno de aire al final de cada turno; al agotarse,
        // muere. Un Orbe (o respiración mágica) recarga el aire.
        if self.map.water.as_ref().is_some_and(|w| w.apnea_turns > 0)
            && self.is_water_at(pos.x, pos.y)
        {
            let protected = self.entity(hero).is_some_and(|e| {
                e.water_breathing || e.water_orbs > 0 || !e.is_hero() || !e.is_alive()
            });
            let apnea_turns = self.map.water.as_ref().map(|w| w.apnea_turns).unwrap_or(0);
            if protected {
                if let Some(e) = self.entity_mut(hero)
                    && e.is_hero()
                    && e.is_alive()
                    && !e.water_breathing
                    && e.water_orbs > 0
                {
                    e.water_air = apnea_turns;
                }
            } else {
                let (left, name) = if let Some(e) = self.entity_mut(hero) {
                    e.water_air = e.water_air.saturating_sub(1);
                    (e.water_air, e.name().to_string())
                } else {
                    (0, String::new())
                };
                if left == 0 {
                    if let Some(e) = self.entity_mut(hero) {
                        e.vitality.body = 0;
                    }
                    events.push(Event::Info(format!(
                        "¡{name} se queda sin aire bajo el agua y muere!"
                    )));
                } else {
                    events.push(Event::Info(format!(
                        "{name} está bajo el agua: le quedan {left} turno(s) de aire."
                    )));
                }
            }
        }
        // Forja peligrosa de la Torre de Kellar (M4): los no Enanos tiran 1
        // dado de combate al terminar el turno en su sala; calavera = 1 PC.
        if let Some(room) = self.map.forge_hazard_room
            && self.map.room_id_at(pos.x, pos.y) == room
            && self.entity(hero).is_some_and(|e| {
                !(e.identity.class.eq_ignore_ascii_case("Dwarf")
                    || e.identity.race.eq_ignore_ascii_case("Dwarf"))
            })
            && dice.face().is_skull()
        {
            if let Some(entity) = self.entity_mut(hero) {
                entity.take_damage(1);
            }
            let name = self
                .entity(hero)
                .map(|e| e.name().to_string())
                .unwrap_or_default();
            events.push(Event::HazardDrawn {
                hero,
                name,
                hazard: "Forja de los Enanos".into(),
                damage: 1,
                card: None,
            });
        }
        events
    }

    /// Delthrak: Trampa de Silencio de Tejemuerte. Al terminar el turno de un
    /// Héroe, cada monstruo con esta habilidad que pueda actuar y lo vea
    /// puede lanzarle Canalizar el Terror sin gastar acción.
    pub fn silencing_snare(&mut self, hero: EntityId, dice: &mut dyn Dice) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(hero_pos) = self.position_of(hero).filter(|_| {
            self.entity(hero)
                .is_some_and(|e| e.is_hero() && e.is_alive())
        }) else {
            return events;
        };
        let casters: Vec<EntityId> = self
            .entities
            .iter()
            .filter(|e| {
                e.is_enemy()
                    && e.is_alive()
                    && e.active
                    && !e.dormant
                    && e.abilities.silencing_snare
                    && e.stunned_turns == 0
                    && !e.sleeping
                    && !e.hypnotized
                    && !e.dominated
                    && e.terror_spells
                        .iter()
                        .any(|sp| sp.effect == crate::game::TerrorEffect::ChannelDread)
                    && self.can_see(e.id, hero)
            })
            .map(|e| e.id)
            .collect();
        for caster in casters {
            // Si el héroe ya murió o quedó fuera de visión, no lanza.
            if !self.entity(hero).is_some_and(|e| e.is_alive()) || !self.can_see(caster, hero) {
                continue;
            }
            let spell_index = self.entity(caster).and_then(|e| {
                e.terror_spells
                    .iter()
                    .position(|sp| sp.effect == crate::game::TerrorEffect::ChannelDread)
            });
            if let Some(index) = spell_index {
                if let Some(entity) = self.entity_mut(caster)
                    && let Some(spell) = entity.terror_spells.get_mut(index)
                {
                    // La Trampa de Silencio no consume el uso normal del hechizo.
                    spell.at_will = true;
                }
                events.extend(self.cast_terror(caster, index, Some(hero), dice));
            }
        }
        let _ = hero_pos;
        events
    }

    /// Activa o desactiva las Fichas de Disfraz del grupo (si la misión lo
    /// permite). El disfraz cambia errantes, Ladrones y enemigos que ignoran
    /// a los disfrazados según la misión.
    pub fn toggle_disguise(&mut self) -> Vec<Event> {
        let mut events = Vec::new();
        if !self.map.disguise {
            events.push(Event::Info(
                "Esta misión no permite usar Fichas de Disfraz.".into(),
            ));
            return events;
        }
        self.disguised = !self.disguised;
        events.push(Event::Info(if self.disguised {
            "El grupo se pone las Fichas de Disfraz.".into()
        } else {
            "El grupo se quita las Fichas de Disfraz.".into()
        }));
        events
    }

    pub fn add_reputation(&mut self, amount: u32) -> Vec<Event> {
        self.reputation = self.reputation.saturating_add(amount);
        vec![Event::Info(format!(
            "El grupo gana {amount} Ficha(s) de Reputación (total {}).",
            self.reputation
        ))]
    }

    pub fn spend_reputation(&mut self, amount: u32) -> bool {
        if self.reputation < amount {
            return false;
        }
        self.reputation -= amount;
        true
    }

    pub fn add_entity(&mut self, mut entity: Entity) -> EntityId {
        entity.id = self.alloc_id();
        let id = entity.id;
        self.entities.push(entity);
        id
    }

    pub fn has_effect_flag(&self, name: &str) -> bool {
        self.effect_flags
            .iter()
            .any(|flag| flag.eq_ignore_ascii_case(name))
    }

    fn effect_conditions_met(&self, effect: &MissionEffect, context: &EffectContext) -> bool {
        effect.requires.iter().all(|requirement| match requirement {
            EffectCondition::HasKey(item) => context
                .hero
                .and_then(|id| self.entity(id))
                .is_some_and(|entity| entity.keys.iter().any(|key| key.eq_ignore_ascii_case(item))),
            EffectCondition::HasFlag(flag) => self.has_effect_flag(flag),
            EffectCondition::NotFlag(flag) => !self.has_effect_flag(flag),
            EffectCondition::Gold(amount) => context
                .hero
                .and_then(|id| self.entity(id))
                .is_some_and(|entity| entity.gold >= *amount),
            EffectCondition::NoEnemies => self.entities.iter().all(|entity| {
                !(entity.is_enemy() && entity.is_alive())
                    || context.room.is_some_and(|room| {
                        self.map.room_id_at(entity.position.x, entity.position.y) != room
                    })
            }),
            EffectCondition::NoEnemy(name) => {
                let wanted = name.to_lowercase();
                let wanted_norm = crate::entity::enemy::normalize_race(name);
                !self.entities.iter().any(|entity| {
                    entity.is_enemy()
                        && entity.is_alive()
                        && (entity.name().to_lowercase().contains(&wanted)
                            || entity.identity.race.to_lowercase().contains(&wanted)
                            || crate::entity::enemy::normalize_race(&entity.identity.race)
                                == wanted_norm)
                })
            }
            EffectCondition::ObjectiveMet => self.objective_met,
            EffectCondition::EnemyName(name) => {
                let wanted = name.to_lowercase();
                [context.dead_enemy_name, context.dead_enemy_race]
                    .into_iter()
                    .flatten()
                    .any(|value| value.to_lowercase().contains(&wanted))
            }
            EffectCondition::HasReputation(amount) => self.reputation >= *amount,
            EffectCondition::HasHolyWater(amount) => context
                .hero
                .and_then(|id| self.entity(id))
                .is_some_and(|entity| entity.holy_water >= *amount),
        })
    }

    /// Evalúa y ejecuta los efectos de misión que casan con el disparador.
    /// Los efectos no repetibles se recuerdan en `fired_effects` y se
    /// persisten con la partida.
    pub fn fire_effects(&mut self, trigger: EffectTrigger, context: EffectContext) -> Vec<Event> {
        let mut events = Vec::new();
        let candidates: Vec<MissionEffect> = self
            .map
            .effects
            .iter()
            .filter(|effect| effect.trigger == trigger)
            .filter(|effect| match effect.trigger {
                EffectTrigger::StepCell => {
                    let Some((x, y)) = effect.trigger_cell else {
                        return false;
                    };
                    let landed = context.to.is_some_and(|to| to.x == x && to.y == y);
                    landed
                        && effect
                            .room
                            .is_none_or(|room| self.map.room_id_at(x, y) == room)
                }
                EffectTrigger::NearCell => {
                    let (Some(from), Some(to)) = (context.from, context.to) else {
                        return false;
                    };
                    let Some((x, y)) = effect.trigger_cell else {
                        return false;
                    };
                    let before = (from.x - x).abs() + (from.y - y).abs();
                    let after = (to.x - x).abs() + (to.y - y).abs();
                    let radius = effect.trigger_radius as i32;
                    after <= radius
                        && before > radius
                        && effect
                            .room
                            .is_none_or(|room| self.map.room_id_at(x, y) == room)
                }
                EffectTrigger::UseCell => {
                    let Some((x, y)) = effect.trigger_cell else {
                        return false;
                    };
                    let used = context.to.is_some_and(|to| to.x == x && to.y == y);
                    used && (effect.room.is_none() || effect.room == context.room)
                }
                _ => effect.room.is_none() || effect.room == context.room,
            })
            .filter(|effect| effect.repeat || !self.fired_effects.contains(&effect.id))
            .cloned()
            .collect();
        if candidates.is_empty() {
            return events;
        }
        let owned = PendingEffectContext::from_context(&context);
        if let Some(pending) = self.pending_effect.as_mut() {
            // Ya hay un mensaje esperando confirmación: los efectos nuevos se
            // encolan y se resolverán en orden después de pulsar OK.
            pending.more_batches.push(PendingEffectBatch {
                effects: candidates,
                context: owned,
            });
            return events;
        }
        self.continue_effect_sequence(Vec::new(), owned, candidates, Vec::new(), &mut events);
        events
    }

    /// ¿Hay un efecto esperando confirmar su mensaje modal?
    pub fn has_pending_effect(&self) -> bool {
        self.pending_effect.is_some()
    }

    /// Texto del mensaje de efecto pendiente de confirmar.
    pub fn pending_effect_message(&self) -> Option<&str> {
        self.pending_effect
            .as_ref()
            .map(|pending| pending.message.as_str())
    }

    /// Continúa un efecto pausado tras pulsar OK en su mensaje modal.
    pub fn resume_pending_effect(&mut self) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(pending) = self.pending_effect.take() else {
            return events;
        };
        self.continue_effect_sequence(
            pending.actions,
            pending.context,
            pending.remaining_effects,
            pending.more_batches,
            &mut events,
        );
        events
    }

    fn continue_effect_sequence(
        &mut self,
        mut actions: Vec<EffectAction>,
        mut context: PendingEffectContext,
        mut remaining_effects: Vec<MissionEffect>,
        mut more_batches: Vec<PendingEffectBatch>,
        events: &mut Vec<Event>,
    ) {
        loop {
            // 1. Acciones restantes del efecto en curso.
            let mut idx = 0;
            while idx < actions.len() {
                if let EffectAction::Message(text) = &actions[idx] {
                    let rest = actions[(idx + 1)..].to_vec();
                    let message = text.clone();
                    self.pending_effect = Some(PendingEffect {
                        message: message.clone(),
                        actions: rest,
                        remaining_effects,
                        more_batches,
                        context,
                    });
                    events.push(Event::EffectMessage(message));
                    return;
                }
                let action = actions[idx].clone();
                let ctx = context.as_context();
                self.apply_effect_action(&action, &ctx, events);
                idx += 1;
            }

            // 2. Siguientes efectos del lote (condiciones evaluadas al llegar).
            let mut effect_idx = 0;
            while effect_idx < remaining_effects.len() {
                let effect = remaining_effects[effect_idx].clone();
                let ctx = context.as_context();
                if !self.effect_conditions_met(&effect, &ctx) {
                    effect_idx += 1;
                    continue;
                }
                if !effect.repeat && !self.fired_effects.insert(effect.id.clone()) {
                    effect_idx += 1;
                    continue;
                }
                if let Some(pos) = effect
                    .actions
                    .iter()
                    .position(|action| matches!(action, EffectAction::Message(_)))
                    && let EffectAction::Message(text) = &effect.actions[pos]
                {
                    let message = text.clone();
                    let mut rest_actions = effect.actions[..pos].to_vec();
                    rest_actions.extend(effect.actions[(pos + 1)..].iter().cloned());
                    let later = remaining_effects[(effect_idx + 1)..].to_vec();
                    self.pending_effect = Some(PendingEffect {
                        message: message.clone(),
                        actions: rest_actions,
                        remaining_effects: later,
                        more_batches,
                        context,
                    });
                    events.push(Event::EffectMessage(message));
                    return;
                }
                for action in &effect.actions {
                    let ctx = context.as_context();
                    self.apply_effect_action(action, &ctx, events);
                }
                effect_idx += 1;
            }

            // 3. Lotes encolados mientras había un mensaje pendiente.
            if more_batches.is_empty() {
                return;
            }
            let batch = more_batches.remove(0);
            context = batch.context;
            remaining_effects = batch.effects;
            actions = Vec::new();
        }
    }

    fn apply_effect_action(
        &mut self,
        action: &EffectAction,
        context: &EffectContext,
        events: &mut Vec<Event>,
    ) {
        match action {
            EffectAction::Message(text) => events.push(Event::EffectMessage(text.clone())),
            EffectAction::SetFlag(flag) => {
                self.effect_flags.insert(flag.clone());
            }
            EffectAction::ClearFlag(flag) => {
                self.effect_flags.remove(flag);
            }
            EffectAction::GiveKey(item) => {
                let target = self.grant_key(context.hero, item);
                let hero_name = target
                    .and_then(|id| self.entity(id))
                    .map(|entity| entity.name().to_string());
                events.push(Event::Info(match hero_name {
                    Some(name) => format!("{name} recibe {item}."),
                    None => format!("Se obtiene {item}."),
                }));
            }
            EffectAction::GiveGold(amount) => {
                let hero_name = context
                    .hero
                    .and_then(|id| self.entity(id))
                    .map(|entity| entity.name().to_string());
                if let Some(hero) = context.hero {
                    if let Some(entity) = self.entity_mut(hero) {
                        entity.gold += amount;
                    }
                    events.push(Event::GoldFound {
                        hero,
                        name: hero_name.unwrap_or_else(|| "El héroe".into()),
                        amount: *amount,
                        card: None,
                    });
                } else {
                    events.push(Event::Info(format!(
                        "Se encuentran {amount} monedas de oro."
                    )));
                }
            }
            EffectAction::OpenDoor { x, y, dir } => {
                let (nx, ny) = Map::edge_neighbor(*x, *y, *dir);
                if let Some(index) = self.map.door_between(*x, *y, nx, ny)
                    && !self.map.doors[index].open
                {
                    // Si un efecto abre una secreta, también la revela.
                    if self.map.doors[index].secret {
                        self.map.doors[index].was_secret = true;
                    }
                    self.map.doors[index].secret = false;
                    self.map.doors[index].open = true;
                    events.push(Event::Info(format!(
                        "Una puerta se abre entre ({x},{y}) y ({nx},{ny})."
                    )));
                    for room in self.reveal_area(Position::new(nx, ny), true) {
                        events.push(Event::RoomRevealed { room });
                    }
                    events.extend(
                        self.update_visibility()
                            .into_iter()
                            .map(|room| Event::RoomRevealed { room }),
                    );
                }
            }
            EffectAction::Spawn { race, x, y, room } => {
                let origin = Position::new(*x, *y);
                let Some(pos) = self.free_spawn_position(origin, *room) else {
                    events.push(Event::Info(format!(
                        "No hay casilla libre para invocar a {race} en la sala {room}."
                    )));
                    return;
                };
                let mut monster = crate::entity::enemy::new_enemy(race, "Minion", None, pos, *room);
                monster.active = true;
                let id = self.add_entity(monster);
                let name = self
                    .entity(id)
                    .map(|entity| entity.name().to_string())
                    .unwrap_or_else(|| race.clone());
                events.push(Event::Info(format!("¡{name} aparece en la sala {room}!")));
            }
            EffectAction::Heal(amount) => {
                let hero_name = context
                    .hero
                    .and_then(|id| self.entity(id))
                    .map(|entity| entity.name().to_string());
                if let Some(hero) = context.hero
                    && let Some(entity) = self.entity_mut(hero)
                {
                    entity.heal(*amount);
                }
                events.push(Event::Info(match hero_name {
                    Some(name) => format!("{name} recupera {amount} punto(s) de Cuerpo."),
                    None => format!("Se recuperan {amount} punto(s) de Cuerpo."),
                }));
            }
            EffectAction::MarkObjective => {
                if !self.objective_met {
                    self.objective_met = true;
                    events.push(Event::Info("Objetivo de misión cumplido.".into()));
                }
            }
            EffectAction::Teleport { x, y } => {
                let Some(hero) = context.hero else {
                    return;
                };
                let hero_name = self
                    .entity(hero)
                    .map(|entity| entity.name().to_string())
                    .unwrap_or_else(|| "El héroe".into());
                let blocked = !self.map.is_walkable(*x, *y)
                    || self.blocking_furniture_at(*x, *y).is_some()
                    || self
                        .entity_at(*x, *y)
                        .is_some_and(|entity| entity.id != hero);
                if blocked {
                    events.push(Event::Info(format!(
                        "{hero_name} no puede aparecer en ({x},{y}): la casilla está bloqueada u ocupada."
                    )));
                    return;
                }
                if let Some(entity) = self.entity_mut(hero) {
                    entity.position = Position::new(*x, *y);
                    entity.in_pit = false;
                }
                events.push(Event::Info(format!("{hero_name} aparece en ({x},{y}).")));
                events.extend(
                    self.update_visibility()
                        .into_iter()
                        .map(|room| Event::RoomRevealed { room }),
                );
            }
            EffectAction::RevealRoom(room) => {
                let already = self
                    .map
                    .active_rooms
                    .get(*room as usize)
                    .copied()
                    .unwrap_or(false);
                if !already {
                    self.map.reveal_room(*room);
                    events.push(Event::RoomRevealed { room: *room });
                }
            }
            EffectAction::OpenPassage { x, y, dir } => {
                if self.map.open_passage(*x, *y, *dir) {
                    let (nx, ny) = Map::edge_neighbor(*x, *y, *dir);
                    events.push(Event::Info(format!(
                        "El muro cede: se abre un paso entre ({x},{y}) y ({nx},{ny})."
                    )));
                    // La nueva abertura solo revela lo que ya ven los héroes:
                    // no se revela desde la casilla de la pared (podría estar
                    // en una zona lejana y destapar salas ocultas).
                    events.extend(
                        self.update_visibility()
                            .into_iter()
                            .map(|room| Event::RoomRevealed { room }),
                    );
                }
            }
            EffectAction::GiveArtifact(artifact) => {
                let hero_name = context
                    .hero
                    .and_then(|id| self.entity(id))
                    .map(|e| e.name().to_string());
                let mut given = None;
                if let Some(hero) = context.hero
                    && let Some(entity) = self.entity_mut(hero)
                    && !entity.artifacts.iter().any(|a| a == artifact)
                {
                    entity.artifacts.push(artifact.clone());
                    if artifact == "anillo_fuego" {
                        entity.fire_ring_uses = 2;
                    }
                    if artifact == "capa_elfica_paso" {
                        entity.capa_elfica_uses = 3;
                    }
                    if artifact == "esfera_celestial" {
                        entity.esfera_celestial_uses = 4;
                    }
                    if artifact == "baculo_ancestral" {
                        entity.baculo_ancestral_uses = 5;
                    }
                    if artifact == "vial_unguento" {
                        entity.vial_unguento_charges = 2;
                    }
                    entity.apply_item_body_bonus(artifact, true);
                    given = Some(hero);
                }
                if let Some(hero) = given {
                    let display = match artifact.as_str() {
                        "brazalete_raptor" => "Brazalete Raptoguardián",
                        "anillo_fortaleza" => "Anillo de Fortaleza",
                        "craneo_zafiros" => "Cráneo de Zafiros",
                        "estrella" => "Estrella de Occidente",
                        "hechizos" => "Anillo de Hechizos",
                        "relicario_sigmar" => "El Relicario de Sigmar",
                        other => other,
                    };
                    events.push(Event::ArtifactFound {
                        hero,
                        name: hero_name.unwrap_or_else(|| "El Héroe".into()),
                        artifact: display.to_string(),
                    });
                }
            }
            EffectAction::GiveReputation(amount) => {
                self.reputation = self.reputation.saturating_add(*amount);
                events.push(Event::Info(format!(
                    "El grupo gana {amount} Ficha(s) de Reputación (total {}).",
                    self.reputation
                )));
            }
            EffectAction::SpendReputation(amount) => {
                if self.spend_reputation(*amount) {
                    events.push(Event::Info(format!(
                        "El grupo gasta {amount} Ficha(s) de Reputación (quedan {}).",
                        self.reputation
                    )));
                } else {
                    events.push(Event::Info(
                        "No hay suficientes Fichas de Reputación.".into(),
                    ));
                }
            }
            EffectAction::SpendGold(amount) => {
                if let Some(hero) = context.hero
                    && let Some(entity) = self.entity_mut(hero)
                    && entity.gold >= *amount
                {
                    entity.gold -= *amount;
                    events.push(Event::Info(format!(
                        "{} paga {amount} monedas de oro.",
                        entity.name()
                    )));
                } else {
                    events.push(Event::Info("No hay oro suficiente para pagar.".into()));
                }
            }
            EffectAction::GiveHolyWater(amount) => {
                let hero_name = context
                    .hero
                    .and_then(|id| self.entity(id))
                    .map(|e| e.name().to_string());
                if let Some(hero) = context.hero
                    && let Some(entity) = self.entity_mut(hero)
                {
                    entity.holy_water = entity.holy_water.saturating_add(*amount);
                }
                events.push(Event::Info(match hero_name {
                    Some(name) => format!("{name} recibe {amount} Frasco(s) de Agua Bendita."),
                    None => format!("Se obtienen {amount} Frasco(s) de Agua Bendita."),
                }));
            }
            EffectAction::SpendHolyWater(amount) => {
                let ok = context.hero.and_then(|hero| {
                    self.entity_mut(hero)
                        .filter(|e| e.holy_water >= *amount)
                        .map(|e| {
                            e.holy_water -= *amount;
                        })
                });
                if ok.is_some() {
                    events.push(Event::Info(format!(
                        "Se gasta(n) {amount} Frasco(s) de Agua Bendita."
                    )));
                } else {
                    events.push(Event::Info(
                        "No hay suficiente Agua Bendita para hacer esto.".into(),
                    ));
                }
            }
            EffectAction::ClearBlocked { x, y } => {
                if self.map.in_bounds(*x, *y) {
                    let idx = *y as usize * self.map.width + *x as usize;
                    if matches!(self.map.tiles[idx], Tile::Wall | Tile::Blocked) {
                        self.map.tiles[idx] = Tile::Floor;
                        // Hereda la sala mayoritaria de las casillas contiguas
                        // para que el paso quede conectado al interior.
                        let mut counts: std::collections::HashMap<u32, usize> =
                            std::collections::HashMap::new();
                        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                            let room = self.map.room_id_at(*x + dx, *y + dy);
                            if room > 0 {
                                *counts.entry(room).or_default() += 1;
                            }
                        }
                        if let Some((&room, _)) = counts.iter().max_by_key(|(_, count)| *count) {
                            self.map.room_ids[*y as usize][*x as usize] = room;
                        }
                        events.push(Event::Info(format!(
                            "El paso queda despejado en ({x},{y})."
                        )));
                        events.extend(
                            self.update_visibility()
                                .into_iter()
                                .map(|room| Event::RoomRevealed { room }),
                        );
                    }
                }
            }
            EffectAction::GiveEquipment { id, count } => {
                let hero_name = context
                    .hero
                    .and_then(|id| self.entity(id))
                    .map(|e| e.name().to_string());
                let given = context.hero.and_then(|hero| {
                    let entity = self.entity_mut(hero)?;
                    crate::game::shop::give_special_equipment(entity, id, *count).then_some(())
                });
                let name = crate::game::shop::special_equipment_name(id);
                if given.is_some() {
                    events.push(Event::Info(match hero_name {
                        Some(hero) => format!("{hero} recibe {name} x{count}."),
                        None => format!("Se obtiene {name} x{count}."),
                    }));
                }
            }
            EffectAction::WakeEnemy(wanted) => {
                let needle = wanted.to_ascii_lowercase();
                let ids: Vec<EntityId> = self
                    .entities
                    .iter()
                    .filter(|e| {
                        e.is_enemy()
                            && e.is_alive()
                            && (e.dormant || !e.active)
                            && (e.name().to_ascii_lowercase().contains(&needle)
                                || e.identity.race.to_ascii_lowercase().contains(&needle))
                    })
                    .map(|e| e.id)
                    .collect();
                for id in ids {
                    let name = self
                        .entity(id)
                        .map(|e| e.name().to_string())
                        .unwrap_or_default();
                    if let Some(entity) = self.entity_mut(id) {
                        entity.dormant = false;
                        entity.active = true;
                    }
                    events.push(Event::Info(format!("¡{name} cobra vida!")));
                }
            }
        }
    }

    pub fn entity(&self, id: EntityId) -> Option<&Entity> {
        self.entities.iter().find(|e| e.id == id)
    }

    pub fn entity_mut(&mut self, id: EntityId) -> Option<&mut Entity> {
        self.entities.iter_mut().find(|e| e.id == id)
    }

    pub fn position_of(&self, id: EntityId) -> Option<Position> {
        self.entity(id).map(|e| e.position)
    }

    pub fn living_heroes(&self) -> Vec<EntityId> {
        self.entities
            .iter()
            .filter(|e| e.is_hero() && e.is_alive())
            .map(|e| e.id)
            .collect()
    }

    pub fn living_enemies(&self) -> Vec<EntityId> {
        self.entities
            .iter()
            .filter(|e| e.is_enemy() && e.is_alive())
            .map(|e| e.id)
            .collect()
    }

    pub fn heroes_in_order(&self) -> Vec<EntityId> {
        self.entities
            .iter()
            .filter(|e| e.is_hero())
            .map(|e| e.id)
            .collect()
    }

    pub fn enemies_in_order(&self) -> Vec<EntityId> {
        self.entities
            .iter()
            .filter(|e| e.is_enemy())
            .map(|e| e.id)
            .collect()
    }

    pub fn furniture_at(&self, x: i32, y: i32) -> Option<&crate::map::Furniture> {
        self.map.furniture.iter().find(|f| f.covers(x, y))
    }

    /// Solo los objetos que bloquean el paso. Las superposiciones (lava,
    /// agua, niebla...) se dibujan pero no impiden moverse.
    pub fn blocking_furniture_at(&self, x: i32, y: i32) -> Option<&crate::map::Furniture> {
        if self.intangible_furniture {
            return None;
        }
        self.map
            .furniture
            .iter()
            .find(|f| f.blocks_movement && f.covers(x, y))
    }

    /// Casilla libre y transitable para invocar un monstruo.
    fn is_free_spawn_cell(&self, x: i32, y: i32) -> bool {
        self.map.is_walkable(x, y)
            && self.blocking_furniture_at(x, y).is_none()
            && self.entity_at(x, y).is_none()
    }

    /// Devuelve la casilla pedida si está libre; si no, busca una adyacente
    /// libre dentro de la misma sala. Si no hay ninguna, el spawn se rechaza.
    fn free_spawn_position(&self, origin: Position, room: u32) -> Option<Position> {
        let same_room = |x: i32, y: i32| self.map.room_id_at(x, y) == room;
        if same_room(origin.x, origin.y) && self.is_free_spawn_cell(origin.x, origin.y) {
            return Some(origin);
        }
        for (dx, dy) in [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
        ] {
            let candidate = origin.offset(dx, dy);
            if same_room(candidate.x, candidate.y)
                && self.is_free_spawn_cell(candidate.x, candidate.y)
            {
                return Some(candidate);
            }
        }
        None
    }

    pub fn entity_at(&self, x: i32, y: i32) -> Option<&Entity> {
        self.entities
            .iter()
            .find(|e| e.is_alive() && e.position.x == x && e.position.y == y)
    }

    /// ¿Hay un Núcleo de Cristal (furnitura o entidad) adyacente a `pos`?
    /// Delthrak: Canalizar el Terror suma +1 si el lanzador está junto a él.
    pub fn adjacent_crystal_core(&self, pos: Position) -> bool {
        let is_core_name = |name: &str| {
            let n = name.to_ascii_lowercase();
            n.contains("núcleo de cristal") || n.contains("nucleo de cristal")
        };
        let neighbors = [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
        ];
        neighbors.iter().any(|(dx, dy)| {
            let nx = pos.x + dx;
            let ny = pos.y + dy;
            self.entities.iter().any(|e| {
                e.is_alive() && e.position.x == nx && e.position.y == ny && is_core_name(e.name())
            }) || self
                .map
                .furniture
                .iter()
                .any(|f| is_core_name(&f.name) && f.covers(nx, ny))
        })
    }

    fn furniture_named_at(&self, x: i32, y: i32, needles: &[&str]) -> bool {
        self.map.furniture.iter().any(|f| {
            f.covers(x, y) && {
                let n = f.name.to_ascii_lowercase();
                needles.iter().any(|needle| n.contains(needle))
            }
        })
    }

    /// Delthrak: Terreno Peligroso (Arena, Telaraña, Jungla).
    pub fn hindering_at(&self, x: i32, y: i32) -> bool {
        self.furniture_named_at(
            x,
            y,
            &[
                "arena",
                "telarana",
                "telaraña",
                "jungla",
                "terreno peligroso",
            ],
        )
    }

    pub fn water_at(&self, x: i32, y: i32) -> bool {
        self.furniture_named_at(x, y, &["estanque", "agua", "cuenca"])
    }

    pub fn sacred_pool_at(&self, x: i32, y: i32) -> bool {
        self.map.furniture.iter().any(|f| {
            f.covers(x, y) && {
                let n = f.name.to_ascii_lowercase();
                n.contains("estanque") && n.contains("sagrado")
            }
        })
    }

    pub fn bonfire_at(&self, x: i32, y: i32) -> bool {
        self.furniture_named_at(x, y, &["fogata", "hoguera", "bonfire", "brasero"])
    }

    pub fn rope_bridge_at(&self, x: i32, y: i32) -> bool {
        self.furniture_named_at(x, y, &["puente", "bridge"])
    }

    pub fn rotating_blades_at(&self, x: i32, y: i32) -> bool {
        !self.has_effect_flag("cuchillas_desactivadas")
            && self.furniture_named_at(
                x,
                y,
                &["cuchilla", "cuchillas", "blades", "cuchilla giratoria"],
            )
    }

    pub fn cocoon_at(&self, x: i32, y: i32) -> bool {
        self.furniture_named_at(x, y, &["crisalida", "crisálida", "capullo", "cocoon"])
    }

    pub fn unstable_column_at(&self, x: i32, y: i32) -> bool {
        self.furniture_named_at(x, y, &["columna inestable", "unstable"])
    }

    pub fn cursed_statue_room_at(&self, x: i32, y: i32) -> bool {
        let room = self.map.room_id_at(x, y);
        self.map.furniture.iter().any(|f| {
            let n = f.name.to_ascii_lowercase();
            // Solo la pieza explícita de peligro activa la regla; la estatua
            // maldita normal del editor es decorativa y no daña por sí sola.
            (n.contains("estatua maldita (peligro)")
                || n.contains("estatua maldita peligro")
                || n.contains("estatua maldita activa")
                || n.contains("cursed"))
                && (0..f.height).any(|dy| {
                    (0..f.width)
                        .any(|dx| self.map.room_id_at(f.x + dx as i32, f.y + dy as i32) == room)
                })
        })
    }

    /// ¿La sala contiene un Estanque de Agua (para la búsqueda de tesoro)?
    pub fn room_has_pool(&self, room: u32) -> bool {
        self.map.furniture.iter().any(|f| {
            let n = f.name.to_ascii_lowercase();
            (n.contains("estanque") || n.contains("agua") || n.contains("cuenca"))
                && (0..f.height).any(|dy| {
                    (0..f.width)
                        .any(|dx| self.map.room_id_at(f.x + dx as i32, f.y + dy as i32) == room)
                })
        })
    }

    pub fn hero_adjacent_to_pool(&self, hero: EntityId) -> bool {
        let Some(pos) = self.position_of(hero) else {
            return false;
        };
        [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .iter()
            .any(|(dx, dy)| self.water_at(pos.x + dx, pos.y + dy))
    }

    pub fn hero_adjacent_to_sacred_pool(&self, hero: EntityId) -> bool {
        let Some(pos) = self.position_of(hero) else {
            return false;
        };
        [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .iter()
            .any(|(dx, dy)| self.sacred_pool_at(pos.x + dx, pos.y + dy))
    }

    pub fn no_end_turn_at(&self, hero: EntityId) -> bool {
        let Some(pos) = self.position_of(hero) else {
            return false;
        };
        self.water_at(pos.x, pos.y) || self.bonfire_at(pos.x, pos.y)
    }

    pub fn is_tile_occupied(&self, x: i32, y: i32, ignore: Option<EntityId>) -> bool {
        if self.blocking_furniture_at(x, y).is_some() {
            return true;
        }
        self.entities
            .iter()
            .any(|e| e.is_alive() && Some(e.id) != ignore && e.position.x == x && e.position.y == y)
    }

    /// Solo la Escalera (despliegue inicial) y el Foso permiten compartir
    /// casilla con otra entidad viva.
    pub fn tile_allows_sharing(&self, x: i32, y: i32) -> bool {
        self.map.exit == Some((x, y))
            || self.map.entries.contains(&(x, y))
            || matches!(
                self.map.tile_at(x, y),
                Some(Tile::Stairs) | Some(Tile::Pit { .. })
            )
    }

    /// Comprueba si el héroe comparte ilegalmente su casilla con otra entidad
    /// viva (solo se permite en Escalera o Foso).
    pub fn sharing_violation(&self, hero: EntityId) -> bool {
        let Some(entity) = self.entity(hero) else {
            return false;
        };
        if self.tile_allows_sharing(entity.position.x, entity.position.y) {
            return false;
        }
        self.entities
            .iter()
            .any(|e| e.is_alive() && e.id != hero && e.position == entity.position)
    }

    /// Clave de "una búsqueda por habitación": si el héroe está en un foso,
    /// cada foso cuenta como habitación independiente (REGLAS.md §5.1).
    fn search_key(&self, hero: EntityId) -> (EntityId, u32) {
        let (pos, in_pit) = self
            .entity(hero)
            .map(|e| (e.position, e.in_pit))
            .unwrap_or((Position::new(0, 0), false));
        if in_pit {
            let key = 10_000 + (pos.x.max(0) as u32) * 1_000 + (pos.y.max(0) as u32);
            (hero, key)
        } else {
            (hero, self.map.room_id_at(pos.x, pos.y))
        }
    }

    pub fn loot_at(&self, x: i32, y: i32) -> Option<&LootPile> {
        self.loot
            .iter()
            .find(|pile| pile.pos.x == x && pile.pos.y == y)
    }

    fn loot_at_mut(&mut self, x: i32, y: i32) -> Option<&mut LootPile> {
        self.loot
            .iter_mut()
            .find(|pile| pile.pos.x == x && pile.pos.y == y)
    }

    /// Trampa de mueble activa en una casilla (si la hay).
    pub fn furniture_trap_at(&self, x: i32, y: i32) -> Option<(usize, &crate::map::FurnitureTrap)> {
        self.map
            .furniture
            .iter()
            .enumerate()
            .filter(|(_, f)| f.covers(x, y))
            .find_map(|(i, f)| f.trap.as_ref().filter(|t| t.active).map(|t| (i, t)))
    }

    /// ¿Tiene el héroe alguna casilla libre adyacente a la que salir?
    pub fn has_free_adjacent(&self, hero: EntityId) -> bool {
        self.free_adjacent_to(hero).is_some()
    }

    /// Primera casilla ortogonal libre junto al héroe (para Senda Aérea, etc.).
    pub fn free_adjacent_to(&self, hero: EntityId) -> Option<Position> {
        let entity = self.entity(hero)?;
        let from = entity.position;
        [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .iter()
            .find_map(|(dx, dy)| {
                let to = from.offset(*dx, *dy);
                (self.map.in_bounds(to.x, to.y)
                    && self.map.is_walkable(to.x, to.y)
                    && !self.map.edge_blocked(from.x, from.y, to.x, to.y)
                    && !self.is_tile_occupied(to.x, to.y, Some(hero)))
                .then_some(to)
            })
    }

    /// Primera casilla ortogonal libre junto a un objetivo (para Senda Aérea y
    /// Patada Voladora: el lanzador aparece junto al enemigo).
    pub fn free_adjacent_to_target(&self, mover: EntityId, target: EntityId) -> Option<Position> {
        let target_pos = self.entity(target)?.position;
        [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .iter()
            .find_map(|(dx, dy)| {
                let to = target_pos.offset(*dx, *dy);
                (self.map.in_bounds(to.x, to.y)
                    && self.map.is_walkable(to.x, to.y)
                    && !self
                        .map
                        .edge_blocked(target_pos.x, target_pos.y, to.x, to.y)
                    && !self.is_tile_occupied(to.x, to.y, Some(mover)))
                .then_some(to)
            })
    }

    /// ¿Debe el héroe apartarse antes de terminar? Comparte ilegalmente su
    /// casilla, está consciente y tiene una casilla libre adyacente a la que
    /// salir (el paso de recuperación vale aunque no quede movimiento).
    pub fn can_recover_from_sharing(&self, hero: EntityId) -> bool {
        self.sharing_violation(hero)
            && self
                .entity(hero)
                .is_some_and(|e| e.is_alive() && !e.sleeping && e.stunned_turns == 0)
            && self.has_free_adjacent(hero)
    }

    /// Parada con Escudo: si el defensor es un héroe y un Caballero aliado
    /// adyacente tiene la parada preparada (y lleva escudo), cancela el daño.
    /// Consume la parada. Devuelve true si paró el golpe.
    /// Cuento Inspirador (Bardo): recupera el hechizo si otro Héroe visible
    /// saca 2 o más Escudos Blancos al defenderse.
    pub fn trigger_inspiration_recovery(
        &mut self,
        defender: EntityId,
        faces: &[crate::dice::DiceFace],
    ) -> Vec<Event> {
        let mut events = Vec::new();
        if faces.iter().filter(|f| f.is_white()).count() < 2
            || !self.entity(defender).is_some_and(|e| e.is_hero())
        {
            return events;
        }
        let bards: Vec<EntityId> = self
            .living_heroes()
            .into_iter()
            .filter(|id| {
                *id != defender
                    && self.can_see(*id, defender)
                    && self
                        .entity(*id)
                        .is_some_and(|e| e.is_hero() && e.identity.class == "Bard")
            })
            .collect();
        for bid in bards {
            let recovered = self.entity_mut(bid).and_then(|e| {
                e.recover_spell_effect(crate::entity::shared::spell::SpellEffect::Valour(1))
            });
            if let Some(spell_name) = recovered {
                let bname = self
                    .entity(bid)
                    .map(|e| e.name().to_string())
                    .unwrap_or_default();
                events.push(Event::Info(format!(
                    "¡{bname} recupera {spell_name} al ver 2 Escudos Blancos!"
                )));
            }
        }
        events
    }

    pub fn try_parry(&mut self, defender: EntityId, damage: u8) -> bool {
        if damage == 0 {
            return false;
        }
        let Some(def_pos) = self.entity(defender).map(|e| e.position) else {
            return false;
        };
        // Solo protege a héroes.
        if !self.entity(defender).is_some_and(|e| e.is_hero()) {
            return false;
        }
        let parrier = self
            .living_heroes()
            .into_iter()
            .filter(|id| *id != defender)
            .find(|id| {
                self.entity(*id).is_some_and(|e| {
                    e.is_alive()
                        && (e.parry_ready
                            || (e.is_hero()
                                && e.identity.class == "Knight"
                                && e.has_unused_spell_effect(
                                    crate::entity::shared::spell::SpellEffect::ShieldParry,
                                )))
                        && e.armor_items.iter().any(|i| {
                            matches!(i.as_str(), "shield" | "escudo_alba" | "escudo_pinchos")
                        })
                        && e.position.is_orthogonal_adjacent(&def_pos)
                })
            });
        if let Some(id) = parrier {
            if let Some(e) = self.entity_mut(id) {
                if e.parry_ready {
                    e.parry_ready = false;
                } else if let Some(idx) = e.spells.iter().enumerate().find_map(|(i, sp)| {
                    (sp.effect == crate::entity::shared::spell::SpellEffect::ShieldParry
                        && !e.spell_used.get(i).copied().unwrap_or(true))
                    .then_some(i)
                }) && let Some(used) = e.spell_used.get_mut(idx)
                {
                    *used = true;
                }
            }
            return true;
        }
        false
    }

    /// ¿Hay enemigos a la vista (casilla visible)? Solo entonces se exige
    /// tirar dados; sin enemigos descubiertos se puede mover 8 sin tirar.
    /// Cuenta solo monstruos mostrados (activos): los de pasillo se activan
    /// al ser vistos, como los de sala al abrir su puerta.
    pub fn has_visible_enemies(&self) -> bool {
        self.entities.iter().any(|e| {
            e.is_enemy()
                && e.is_alive()
                && e.active
                && !e.dormant
                && self.map.is_visible(e.position.x, e.position.y)
        })
    }

    /// Rechazo estándar cuando el héroe intenta actuar compartiendo casilla
    /// o dentro de un muro (A Través de la Roca).
    pub fn sharing_blocked(&self, hero: EntityId) -> Option<Event> {
        let entity = self.entity(hero)?;
        if self.sharing_violation(hero) {
            return Some(Event::Blocked {
                hero,
                name: entity.name().to_string(),
                reason: "No puedes actuar compartiendo casilla; apártate primero.".into(),
            });
        }
        if matches!(
            self.map.tile_at(entity.position.x, entity.position.y),
            Some(Tile::Wall)
        ) {
            return Some(Event::Blocked {
                hero,
                name: entity.name().to_string(),
                reason: "No puedes actuar dentro de un muro; sal a una casilla libre.".into(),
            });
        }
        if entity.trapped_forever {
            return Some(Event::Blocked {
                hero,
                name: entity.name().to_string(),
                reason: "Has quedado atrapado para siempre en la roca sólida.".into(),
            });
        }
        None
    }

    pub fn on_wall(&self, hero: EntityId) -> bool {
        self.entity(hero).is_some_and(|e| {
            matches!(
                self.map.tile_at(e.position.x, e.position.y),
                Some(Tile::Wall)
            )
        })
    }

    /// Línea de visión del manual: recta de centro a centro; bloquean pared,
    /// puerta cerrada, héroe y monstruo; tocar esquina o borde no bloquea.
    /// Los muebles no bloquean (REGLAS.md §3).
    pub fn line_of_sight(&self, from: Position, to: Position) -> bool {
        self.los_internal(from, to, false, None, false)
    }

    /// Línea de visión para el Arco Élfico: los aliados (héroes y aliados)
    /// no obstruyen el disparo, pero muros, puertas y monstruos sí.
    pub fn line_of_sight_ignoring_allies(&self, from: Position, to: Position) -> bool {
        self.los_internal(from, to, false, None, true)
    }

    /// Línea de visión ignorando la miniatura indicada. La usa la IA a
    /// distancia para evaluar casillas de retirada sin que el propio arquero
    /// tape su línea de tiro actual.
    pub fn line_of_sight_ignoring(&self, from: Position, to: Position, ignore: EntityId) -> bool {
        self.los_internal(from, to, false, Some(ignore), false)
    }

    /// Visión para descubrir el mapa (explorar): las miniaturas no tapan,
    /// solo paredes y puertas cerradas. Los hechizos y ataques sí usan
    /// `line_of_sight` (los monstruos bloquean).
    pub fn line_of_sight_sight(&self, from: Position, to: Position) -> bool {
        self.los_internal(from, to, true, None, false)
    }

    /// Como `line_of_sight`, pero las miniaturas no bloquean: para determinar
    /// lo que se coloca al abrir una puerta (así lo dice el manual).
    pub fn line_of_sight_placing(&self, from: Position, to: Position) -> bool {
        self.los_internal(from, to, true, None, false)
    }

    fn los_internal(
        &self,
        from: Position,
        to: Position,
        placing: bool,
        ignore: Option<EntityId>,
        ignore_allies: bool,
    ) -> bool {
        if from == to {
            return true;
        }
        if let Some(dark) = &self.map.darkness
            && let Some(radius) = dark.vision_radius
            && dark.applies_at_cell(&self.map, from.x, from.y)
            && from.x.abs_diff(to.x).max(from.y.abs_diff(to.y)) > radius
        {
            return false;
        }
        let (x0, y0) = (from.x as f64 + 0.5, from.y as f64 + 0.5);
        let (x1, y1) = (to.x as f64 + 0.5, to.y as f64 + 0.5);
        let (dx, dy) = (x1 - x0, y1 - y0);
        let step_x = if dx > 0.0 { 1 } else { -1 };
        let step_y = if dy > 0.0 { 1 } else { -1 };
        // Amanatides & Woo: primera frontera de cada eje.
        let mut t_max_x = if dx == 0.0 {
            f64::INFINITY
        } else if step_x > 0 {
            (from.x as f64 + 1.0 - x0) / dx
        } else {
            (x0 - from.x as f64) / -dx
        };
        let mut t_max_y = if dy == 0.0 {
            f64::INFINITY
        } else if step_y > 0 {
            (from.y as f64 + 1.0 - y0) / dy
        } else {
            (y0 - from.y as f64) / -dy
        };
        let (t_delta_x, t_delta_y) = ((1.0 / dx).abs(), ((1.0 / dy).abs()));
        let (mut cx, mut cy) = (from.x, from.y);
        loop {
            let (px, py) = (cx, cy);
            if t_max_x < t_max_y {
                cx += step_x;
                t_max_x += t_delta_x;
            } else {
                cy += step_y;
                t_max_y += t_delta_y;
            }
            // Cruzar un borde con muro o puerta cerrada corta la vista.
            if self.map.edge_blocked(px, py, cx, cy) {
                return false;
            }
            // Llegar a la casilla objetivo es verla (su ocupante no tapa).
            if cx == to.x && cy == to.y {
                return true;
            }
            if !self.map.in_bounds(cx, cy) {
                return false;
            }
            if self.los_cell_blocked(cx, cy, placing, x0, y0, dx, dy, ignore, ignore_allies) {
                return false;
            }
        }
    }

    /// Una casilla intermedia tapa si es sólida (muro, bloqueo, puerta
    /// cerrada) u ocupada por una miniatura viva, y la recta cruza de verdad
    /// su interior (celda encogida: rozar esquina o borde no cuenta).
    #[allow(clippy::too_many_arguments)]
    fn los_cell_blocked(
        &self,
        x: i32,
        y: i32,
        placing: bool,
        x0: f64,
        y0: f64,
        dx: f64,
        dy: f64,
        ignore: Option<EntityId>,
        ignore_allies: bool,
    ) -> bool {
        let solid = self.blocks_los(x, y);
        let occupied = !placing
            && self.entities.iter().any(|e| {
                e.is_alive()
                    && !e.abilities.small
                    && e.position.x == x
                    && e.position.y == y
                    && Some(e.id) != ignore
                    && !(ignore_allies && (e.is_hero() || e.is_ally()))
            });
        if !solid && !occupied {
            return false;
        }
        Self::segment_hits_inner(x0, y0, dx, dy, x, y)
    }

    /// La recta (origen + t·(dx,dy), t en [0,1]) cruza el interior de la
    /// casilla (encogida un 2% por lado): rozar esquina o borde no cuenta.
    fn segment_hits_inner(x0: f64, y0: f64, dx: f64, dy: f64, cx: i32, cy: i32) -> bool {
        const E: f64 = 0.02;
        let (xmin, xmax) = (cx as f64 + E, cx as f64 + 1.0 - E);
        let (ymin, ymax) = (cy as f64 + E, cy as f64 + 1.0 - E);
        let (mut t0, mut t1): (f64, f64) = (0.0, 1.0);
        if dx.abs() < 1e-12 {
            if x0 < xmin || x0 > xmax {
                return false;
            }
        } else {
            let (mut ta, mut tb) = ((xmin - x0) / dx, (xmax - x0) / dx);
            if ta > tb {
                std::mem::swap(&mut ta, &mut tb);
            }
            t0 = t0.max(ta);
            t1 = t1.min(tb);
            if t0 > t1 {
                return false;
            }
        }
        if dy.abs() < 1e-12 {
            if y0 < ymin || y0 > ymax {
                return false;
            }
        } else {
            let (mut ta, mut tb) = ((ymin - y0) / dy, (ymax - y0) / dy);
            if ta > tb {
                std::mem::swap(&mut ta, &mut tb);
            }
            t0 = t0.max(ta);
            t1 = t1.min(tb);
            if t0 > t1 {
                return false;
            }
        }
        true
    }

    fn blocks_los(&self, x: i32, y: i32) -> bool {
        if self
            .map
            .furniture
            .iter()
            .any(|f| f.blocks_vision && f.covers(x, y))
        {
            return true;
        }
        match self.map.tile_at(x, y) {
            Some(Tile::Wall) | Some(Tile::Blocked) => true,
            Some(Tile::Door { open }) => !*open,
            Some(Tile::SecretDoor { discovered, open }) => !*discovered || !*open,
            _ => false,
        }
    }

    pub fn can_see(&self, observer: EntityId, target: EntityId) -> bool {
        let (Some(observer), Some(target_entity)) = (self.entity(observer), self.entity(target))
        else {
            return false;
        };
        // La Niebla oculta al héroe de los monstruos.
        if target_entity.fog && observer.id != target {
            return false;
        }
        target_entity.is_alive() && self.line_of_sight(observer.position, target_entity.position)
    }

    pub fn visible_enemies(&self, hero: EntityId) -> Vec<EntityId> {
        self.living_enemies()
            .into_iter()
            .filter(|enemy| {
                self.entity(*enemy).is_some_and(|e| !e.dormant) && self.can_see(hero, *enemy)
            })
            .collect()
    }

    /// Recalcula la visibilidad desde los héroes y activa habitaciones.
    /// Al mostrar un tramo se enseña su contorno ortogonal (muros y puertas
    /// adyacentes; por la esquina no se cuela la sala vecina): lo único que
    /// sigue oculto es lo que exige buscar (puertas secretas y trampas/fosos
    /// tienen su propio flag de descubrimiento).
    /// Una sala se activa (y revela entera) solo con un héroe dentro o con
    /// una puerta abierta: mirarla por una esquina no la coloca.
    pub fn update_visibility(&mut self) -> Vec<u32> {
        let heroes = self.living_heroes();
        let width = self.map.width;
        let height = self.map.height;
        for hero_id in &heroes {
            let Some(hero) = self.entity(*hero_id) else {
                continue;
            };
            let origin = hero.position;
            for y in 0..height {
                for x in 0..width {
                    if self.line_of_sight_sight(origin, Position::new(x as i32, y as i32)) {
                        self.map.visible[y][x] = true;
                    }
                }
            }
        }
        // En los mapas de bordes el muro se dibuja en la línea: no hay que
        // revelar casillas de roca (serían zona oculta visible).
        if self.map.edge_walls {
            let newly_active = self.activate_triggered_room_components();
            let seen: Vec<EntityId> = self
                .living_enemies()
                .into_iter()
                .filter(|id| {
                    self.entity(*id).is_some_and(|e| {
                        !e.dormant && self.map.is_visible(e.position.x, e.position.y)
                    })
                })
                .collect();
            for id in seen {
                if let Some(enemy) = self.entity_mut(id) {
                    enemy.active = true;
                }
            }
            return newly_active;
        }
        // Contorno: del suelo visto se ven las casillas ortogonales vecinas
        // (muros y puertas del tramo). Las diagonales no: por la esquina de
        // un muro se colaría la sala vecina y se revelaría entera.
        let mut shell = Vec::new();
        for y in 0..height {
            for x in 0..width {
                if !self.map.visible[y][x] {
                    continue;
                }
                let open_passage = matches!(
                    self.map.tile_at(x as i32, y as i32),
                    Some(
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
                );
                if !open_passage {
                    continue;
                }
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                    // Solo el borde (muros, bloqueos y puertas): el suelo
                    // vecino no, o el contorno iría comiéndose el pasillo
                    // casilla a casilla en cada acción.
                    let edge = matches!(
                        self.map.tile_at(nx, ny),
                        Some(Tile::Wall)
                            | Some(Tile::Blocked)
                            | Some(Tile::Door { .. })
                            | Some(Tile::SecretDoor { .. })
                    );
                    if edge && self.map.in_bounds(nx, ny) {
                        shell.push((nx, ny));
                    }
                }
            }
        }
        for (x, y) in shell {
            self.map.visible[y as usize][x as usize] = true;
        }
        // Poda de vistazos: una baldosa de suelo aislada (vista solo por
        // rozar la esquina de un muro) no se enseña, salvo que esté en una
        // sala ya colocada o pegada a otra baldosa visible.
        let walkable = |t: Option<&Tile>| {
            matches!(
                t,
                Some(Tile::Floor)
                    | Some(Tile::Stairs)
                    | Some(Tile::Trap { .. })
                    | Some(Tile::Pit { .. })
            )
        };
        let mut prune = Vec::new();
        for y in 0..height {
            for x in 0..width {
                if !self.map.visible[y][x] {
                    continue;
                }
                let (px, py) = (x as i32, y as i32);
                if !walkable(self.map.tile_at(px, py)) {
                    continue;
                }
                let room = self.map.room_ids[y][x];
                if room > 0
                    && self
                        .map
                        .active_rooms
                        .get(room as usize)
                        .copied()
                        .unwrap_or(false)
                {
                    continue;
                }
                let has_hero = heroes
                    .iter()
                    .filter_map(|id| self.entity(*id))
                    .any(|h| h.position.x == px && h.position.y == py);
                let connected = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| {
                    let (nx, ny) = (px + dx, py + dy);
                    self.map.in_bounds(nx, ny)
                        && self.map.visible[ny as usize][nx as usize]
                        && (walkable(self.map.tile_at(nx, ny))
                            || matches!(self.map.tile_at(nx, ny), Some(Tile::Door { open: true })))
                });
                if !has_hero && !connected {
                    prune.push((x, y));
                }
            }
        }
        for (x, y) in prune {
            self.map.visible[y][x] = false;
        }
        let newly_active = self.activate_triggered_room_components();
        // Los monstruos de pasillo (sala 0) no tienen puerta que los revele:
        // se activan al ser vistos, como el resto al abrir la suya.
        let seen: Vec<EntityId> = self
            .living_enemies()
            .into_iter()
            .filter(|id| {
                self.entity(*id)
                    .is_some_and(|e| !e.dormant && self.map.is_visible(e.position.x, e.position.y))
            })
            .collect();
        for id in seen {
            if let Some(enemy) = self.entity_mut(id) {
                enemy.active = true;
            }
        }
        newly_active
    }

    /// Puntos que colocan una sala: cada Héroe dentro de una sala y cada
    /// casilla de sala adyacente a una puerta abierta (de casilla o de borde).
    fn room_activation_seeds(&self) -> Vec<(u32, Position)> {
        let mut seeds = Vec::new();
        for hero in self
            .living_heroes()
            .iter()
            .filter_map(|id| self.entity(*id))
        {
            let room = self.map.room_id_at(hero.position.x, hero.position.y);
            if room > 0 {
                seeds.push((room, hero.position));
            }
        }
        for y in 0..self.map.height as i32 {
            for x in 0..self.map.width as i32 {
                let room = self.map.room_id_at(x, y);
                if room == 0 {
                    continue;
                }
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    if matches!(
                        self.map.tile_at(x + dx, y + dy),
                        Some(Tile::Door { open: true })
                            | Some(Tile::SecretDoor {
                                discovered: true,
                                open: true,
                            })
                    ) {
                        seeds.push((room, Position::new(x, y)));
                        break;
                    }
                    if let Some(i) = self.map.door_between(x, y, x + dx, y + dy)
                        && self.map.doors[i].open
                    {
                        seeds.push((room, Position::new(x, y)));
                        break;
                    }
                }
            }
        }
        for &(x, y, dir) in &self.map.open_passages {
            let (nx, ny) = Map::edge_neighbor(x, y, dir);
            // Solo activa salas si la abertura ya es visible desde algún
            // héroe; un paso abierto en una zona lejana no debe destapar
            // habitaciones ocultas.
            if !self.map.is_visible(x, y) && !self.map.is_visible(nx, ny) {
                continue;
            }
            let ra = self.map.room_id_at(x, y);
            let rb = self.map.room_id_at(nx, ny);
            if ra > 0 {
                seeds.push((ra, Position::new(x, y)));
            }
            if rb > 0 {
                seeds.push((rb, Position::new(nx, ny)));
            }
        }
        seeds
    }

    /// Activa los componentes de sala que tocan héroes o puertas abiertas.
    /// Si una sala tiene regiones desconectadas (p. ej. una ficha grande
    /// dividida por una tira de otro ID), solo se revela y activa la región
    /// que corresponde, no toda la sala.
    fn activate_triggered_room_components(&mut self) -> Vec<u32> {
        let seeds = self.room_activation_seeds();
        let mut newly = Vec::new();
        for (room, seed) in seeds {
            if self.activate_room_at(room, seed) && !newly.contains(&room) {
                newly.push(room);
            }
        }
        newly.sort_unstable();
        newly
    }

    /// Activa la región conexa de `room` que contiene `seed` (casilla desde
    /// la que entra el Héroe, se abre la puerta o aparece un monstruo).
    pub fn activate_room_at(&mut self, room: u32, seed: Position) -> bool {
        if room == 0 || room as usize >= self.map.active_rooms.len() {
            return false;
        }
        let cells = self.map.room_component_cells(room, seed);
        if cells.is_empty() {
            return false;
        }
        let newly = cells
            .iter()
            .any(|&cell| !self.activated_room_cells.contains(&cell));
        for &(x, y) in &cells {
            self.map.mark_visible(x, y);
            self.activated_room_cells.insert((x, y));
        }
        self.map.active_rooms[room as usize] = true;
        let cell_set: HashSet<(i32, i32)> = cells.into_iter().collect();
        for enemy in self.entities.iter_mut() {
            if enemy.is_enemy()
                && !enemy.dormant
                && cell_set.contains(&(enemy.position.x, enemy.position.y))
            {
                enemy.active = true;
            }
        }
        newly
    }

    /// Una sala se coloca (activa) con un héroe dentro o con una puerta
    /// abierta que dé a ella. Mirarla por una esquina o rendija no basta.
    pub fn room_should_activate(&self, room: u32) -> bool {
        if room == 0 || room as usize >= self.map.active_rooms.len() {
            return false;
        }
        self.room_activation_seeds().iter().any(|(r, _)| *r == room)
    }

    pub fn room_has_visible_tile(&self, room: u32) -> bool {
        for y in 0..self.map.height {
            for x in 0..self.map.width {
                if self.map.room_ids[y][x] == room && self.map.visible[y][x] {
                    return true;
                }
            }
        }
        false
    }

    /// Truco de depuración (F2): revela todo el mapa con su contenido,
    /// incluidas puertas secretas y trampas, para probar más rápido.
    pub fn debug_reveal_all(&mut self) {
        for y in 0..self.map.height {
            for x in 0..self.map.width {
                self.map.visible[y][x] = true;
            }
        }
        for room in 1..self.map.active_rooms.len() {
            self.map.active_rooms[room] = true;
        }
        for y in 0..self.map.height as i32 {
            for x in 0..self.map.width as i32 {
                if self.map.room_id_at(x, y) > 0 {
                    self.activated_room_cells.insert((x, y));
                }
            }
        }
        for enemy in self.entities.iter_mut() {
            if enemy.is_enemy() && !enemy.dormant {
                enemy.active = true;
            }
        }
        for door in self.map.doors.iter_mut() {
            if door.secret {
                door.was_secret = true;
            }
            door.secret = false;
        }
        for tile in self.map.tiles.iter_mut() {
            match tile {
                Tile::SecretDoor { discovered, .. } => *discovered = true,
                Tile::Trap {
                    kind: TrapType::WanderingMonster,
                    ..
                } => {}
                Tile::Trap {
                    discovered,
                    identified,
                    ..
                }
                | Tile::Pit {
                    discovered,
                    identified,
                    ..
                } => {
                    *discovered = true;
                    *identified = true;
                }
                _ => {}
            }
        }
        for furniture in self.map.furniture.iter_mut() {
            if let Some(trap) = furniture.trap.as_mut() {
                trap.discovered = true;
            }
        }
    }

    /// Activa todos los monstruos de una habitación y revela sus teselas.
    pub fn activate_room(&mut self, room: u32) -> bool {
        if room == 0 || room as usize >= self.map.active_rooms.len() {
            return false;
        }
        let newly = !self.map.active_rooms[room as usize];
        self.map.reveal_room(room);
        for y in 0..self.map.height as i32 {
            for x in 0..self.map.width as i32 {
                if self.map.room_id_at(x, y) == room {
                    self.activated_room_cells.insert((x, y));
                }
            }
        }
        for enemy in self.entities.iter_mut() {
            if enemy.is_enemy()
                && !enemy.dormant
                && (enemy.room_id == room
                    || self.map.room_id_at(enemy.position.x, enemy.position.y) == room)
            {
                enemy.active = true;
            }
        }
        newly
    }

    /// Revela lo visible desde `start` (puerta abierta o casilla de llegada):
    /// solo línea de vista (muros, puertas cerradas y miniaturas tapan;
    /// las esquinas no). Las habitaciones con alguna casilla vista se
    /// activan y revelan enteras, como al abrir su puerta.
    /// Con `placing` (abrir puertas) las miniaturas no bloquean, como dice
    /// el manual al determinar lo que se coloca.
    pub fn reveal_area(&mut self, start: Position, placing: bool) -> Vec<u32> {
        if self.map.in_bounds(start.x, start.y) {
            self.map.visible[start.y as usize][start.x as usize] = true;
        }
        for y in 0..self.map.height {
            for x in 0..self.map.width {
                let to = Position::new(x as i32, y as i32);
                let seen = if placing {
                    self.line_of_sight_placing(start, to)
                } else {
                    self.line_of_sight_sight(start, to)
                };
                if seen {
                    self.map.visible[y][x] = true;
                }
            }
        }
        self.activate_triggered_room_components()
    }

    pub fn open_door(&mut self, by: EntityId, dir: crate::game::Direction) -> Vec<Event> {
        self.open_door_impl(by, dir, None, None)
    }

    pub fn open_door_with_dice(
        &mut self,
        by: EntityId,
        dir: crate::game::Direction,
        dice: &mut dyn Dice,
        turn: &mut HeroTurnState,
    ) -> Vec<Event> {
        self.open_door_impl(by, dir, Some(dice), Some(turn))
    }

    /// Comprueba la cerradura: llave normal, puerta fortificada (2 dados rojos
    /// menores que el Cuerpo inicial) o Puerta Oriental mágica (dados contra
    /// la Mente actual; el Enano tira 1 dado).
    fn check_door_lock(
        &mut self,
        hero: EntityId,
        lock: &crate::map::map::MapLock,
        dice: Option<&mut dyn Dice>,
    ) -> LockOutcome {
        let key = lock.item.trim().to_ascii_lowercase();
        if key.starts_with("fortaleza") || key.starts_with("fortificado") {
            let Some(dice) = dice else {
                return LockOutcome::Blocked("La puerta fortificada requiere una tirada.".into());
            };
            let initial = self.entity(hero).map(|e| e.vitality.max_body).unwrap_or(0);
            let roll = dice.d6() + dice.d6();
            if (roll as u16) < initial as u16 {
                LockOutcome::Allowed
            } else {
                LockOutcome::Blocked(format!(
                    "La puerta fortificada no cede: {roll} no es menor que vuestro Cuerpo inicial ({initial})."
                ))
            }
        } else if key.contains("oriental") || key.contains("magia_mental") {
            let Some(dice) = dice else {
                return LockOutcome::Blocked(
                    "La Puerta Oriental requiere una tirada de Mente.".into(),
                );
            };
            let (is_dwarf, mind) = self
                .entity(hero)
                .map(|e| {
                    (
                        e.identity.class.eq_ignore_ascii_case("Dwarf")
                            || e.identity.race.eq_ignore_ascii_case("Dwarf"),
                        e.vitality.mind,
                    )
                })
                .unwrap_or((false, 0));
            let count = if is_dwarf { 1 } else { 2 };
            let mut roll = 0u8;
            for _ in 0..count {
                roll = roll.saturating_add(dice.d6());
            }
            if roll <= mind {
                LockOutcome::Allowed
            } else {
                LockOutcome::TurnEnd(format!(
                    "La Puerta Oriental rechaza el paso ({roll} supera vuestra Mente actual de {mind}). El turno termina."
                ))
            }
        } else {
            let has = self
                .entity(hero)
                .is_some_and(|e| e.keys.iter().any(|k| k.eq_ignore_ascii_case(&lock.item)));
            if has {
                LockOutcome::Allowed
            } else {
                LockOutcome::Blocked(format!(
                    "La puerta está cerrada con llave: necesitas {}.",
                    lock.item
                ))
            }
        }
    }

    fn open_door_impl(
        &mut self,
        by: EntityId,
        dir: crate::game::Direction,
        dice: Option<&mut dyn Dice>,
        turn: Option<&mut HeroTurnState>,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(actor) = self.entity(by) else {
            return events;
        };
        let name = actor.name().to_string();
        let pos = actor.position;
        let (dx, dy) = dir.delta();
        let target = pos.offset(dx, dy);
        // Puerta de borde entre esta casilla y la de enfrente.
        if let Some(i) = self.map.door_between(pos.x, pos.y, target.x, target.y) {
            let secret = self.map.doors[i].secret;
            if secret && !self.map.doors[i].open {
                // Una secreta sin descubrir no se distingue de un muro.
                events.push(Event::Blocked {
                    hero: by,
                    name,
                    reason: "No hay una puerta cerrada en esa dirección.".into(),
                });
                return events;
            }
            if !self.map.doors[i].open {
                if let Some(lock) = self
                    .map
                    .lock_between(pos.x, pos.y, target.x, target.y)
                    .cloned()
                {
                    match self.check_door_lock(by, &lock, dice) {
                        LockOutcome::Allowed => {}
                        LockOutcome::Blocked(reason) => {
                            events.push(Event::Blocked {
                                hero: by,
                                name,
                                reason,
                            });
                            return events;
                        }
                        LockOutcome::TurnEnd(reason) => {
                            events.push(Event::Info(reason));
                            if let Some(turn) = turn {
                                turn.end_turn();
                            }
                            return events;
                        }
                    }
                }
                self.map.doors[i].open = true;
                events.push(Event::DoorOpened {
                    by,
                    name,
                    pos: target,
                    secret,
                });
                for room in self.reveal_area(target, true) {
                    events.push(Event::RoomRevealed { room });
                }
                events.extend(
                    self.update_visibility()
                        .into_iter()
                        .map(|room| Event::RoomRevealed { room }),
                );
            } else {
                events.push(Event::Info("La puerta ya está abierta.".into()));
            }
            return events;
        }
        let Some(tile) = self.map.tile_at(target.x, target.y).copied() else {
            events.push(Event::Blocked {
                hero: by,
                name,
                reason: "No hay ninguna puerta ahí.".into(),
            });
            return events;
        };
        match tile {
            Tile::Door { open: false } => {
                if let Some(lock) = self
                    .map
                    .lock_between(pos.x, pos.y, target.x, target.y)
                    .cloned()
                {
                    match self.check_door_lock(by, &lock, dice) {
                        LockOutcome::Allowed => {}
                        LockOutcome::Blocked(reason) => {
                            events.push(Event::Blocked {
                                hero: by,
                                name,
                                reason,
                            });
                            return events;
                        }
                        LockOutcome::TurnEnd(reason) => {
                            events.push(Event::Info(reason));
                            if let Some(turn) = turn {
                                turn.end_turn();
                            }
                            return events;
                        }
                    }
                }
                if let Some(Tile::Door { open }) = self.map.tile_at_mut(target.x, target.y) {
                    *open = true;
                }
                events.push(Event::DoorOpened {
                    by,
                    name,
                    pos: target,
                    secret: false,
                });
                for room in self.reveal_area(target, true) {
                    events.push(Event::RoomRevealed { room });
                }
                events.extend(
                    self.update_visibility()
                        .into_iter()
                        .map(|room| Event::RoomRevealed { room }),
                );
            }
            Tile::SecretDoor {
                discovered: true,
                open: false,
            } => {
                if let Some(lock) = self
                    .map
                    .lock_between(pos.x, pos.y, target.x, target.y)
                    .cloned()
                {
                    match self.check_door_lock(by, &lock, dice) {
                        LockOutcome::Allowed => {}
                        LockOutcome::Blocked(reason) => {
                            events.push(Event::Blocked {
                                hero: by,
                                name,
                                reason,
                            });
                            return events;
                        }
                        LockOutcome::TurnEnd(reason) => {
                            events.push(Event::Info(reason));
                            if let Some(turn) = turn {
                                turn.end_turn();
                            }
                            return events;
                        }
                    }
                }
                if let Some(Tile::SecretDoor { open, .. }) =
                    self.map.tile_at_mut(target.x, target.y)
                {
                    *open = true;
                }
                events.push(Event::DoorOpened {
                    by,
                    name,
                    pos: target,
                    secret: true,
                });
                for room in self.reveal_area(target, true) {
                    events.push(Event::RoomRevealed { room });
                }
                events.extend(
                    self.update_visibility()
                        .into_iter()
                        .map(|room| Event::RoomRevealed { room }),
                );
            }
            Tile::SecretDoor {
                discovered: false, ..
            } => {
                events.push(Event::Blocked {
                    hero: by,
                    name,
                    reason: "No hay una puerta cerrada en esa dirección.".into(),
                });
            }
            _ => {
                events.push(Event::Blocked {
                    hero: by,
                    name,
                    reason: "No hay una puerta cerrada en esa dirección.".into(),
                });
            }
        }
        events
    }

    /// Movimiento de un héroe, un paso. Aplica reglas de puertas y trampas.
    pub fn move_step(
        &mut self,
        hero: EntityId,
        dir: crate::game::Direction,
        turn: &mut HeroTurnState,
        dice: &mut dyn Dice,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(actor) = self.entity(hero) else {
            return events;
        };
        if !actor.is_alive() || !actor.is_hero() {
            return events;
        }
        if actor.tangled {
            events.push(Event::Blocked {
                hero,
                name: actor.name().to_string(),
                reason: "Estás atrapado por enredaderas: destruye las enredaderas para moverte."
                    .into(),
            });
            return events;
        }
        if actor.trapped_forever {
            events.push(Event::Blocked {
                hero,
                name: actor.name().to_string(),
                reason: "Has quedado atrapado para siempre en la roca sólida.".into(),
            });
            return events;
        }
        let name = actor.name().to_string();
        let can_pass_through = actor.abilities.can_pass_through_monsters
            || actor.abilities.dragon_flight
            || actor.spider_steps
            || actor.sacred_mask_active;
        let flies = actor.abilities.dragon_flight;
        let ignores_furniture =
            actor.abilities.agile || flies || actor.spider_steps || actor.ignores_wild_terrain();
        let phase_walls = actor.phase_walls;
        let elf_cloak = actor.is_elf()
            && actor.capa_elfica_uses > 0
            && actor.artifacts.iter().any(|a| a == "capa_elfica_paso");
        let mut cloak_used = false;
        let air_walk = actor.air_walk;
        let fog = actor.fog;
        let vanished = actor.vanish_active;
        let in_trapdoor = actor.in_trapdoor;
        let agile_terrain =
            actor.abilities.agile || actor.spider_steps || actor.ignores_wild_terrain();
        let from = actor.position;
        if in_trapdoor && !turn.turn_over {
            // Trepar desde la trampilla: no depende del movimiento pendiente
            // ni del movimiento restante. Se intenta una vez por turno; con
            // Escudo Negro sale y puede seguir moviendo, y con cualquier otro
            // resultado permanece y su movimiento termina.
            let face = dice.face();
            if face.is_black() {
                if let Some(entity) = self.entity_mut(hero) {
                    entity.in_trapdoor = false;
                }
                events.push(Event::Info(format!(
                    "{name} trepa y sale de la trampilla (escudo negro)."
                )));
            } else {
                events.push(Event::Info(format!(
                    "{name} no logra trepar y sigue en la trampilla ({}). Su movimiento termina.",
                    face.glyph()
                )));
                turn.end_turn();
                return events;
            }
        }
        // Recuperación: si el héroe comparte ilegalmente su casilla (p. ej.
        // terminó de pasar sobre otro héroe), puede apartarse a una casilla
        // libre adyacente aunque no le quede movimiento.
        let stacked = self.sharing_violation(hero);
        if !turn.can_move() && !turn.must_leave && !stacked {
            events.push(Event::Blocked {
                hero,
                name,
                reason: if turn.pending_move.is_some() {
                    "Elige movimiento primero (botón Mover o tecla M)."
                } else {
                    "No te queda movimiento este turno."
                }
                .into(),
            });
            return events;
        }
        let (dx, dy) = dir.delta();
        let mut to = from.offset(dx, dy);

        if turn.must_leave {
            // Saliendo de los escombros: solo vale moverse a una casilla libre.
            if self.is_tile_occupied(to.x, to.y, Some(hero)) {
                events.push(Event::Blocked {
                    hero,
                    name,
                    reason: "Debes salir de los escombros a una casilla libre.".into(),
                });
                return events;
            }
        }

        if !self.map.in_bounds(to.x, to.y) {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "Estás en el borde del tablero.".into(),
            });
            return events;
        }

        // Delthrak (M16): un Héroe con la Tiara de la Gema y el Cráneo de
        // Zafiros puede entrar en la fisura y sacrificarse; al hacerlo sella
        // el desgarro y todos los monstruos caen.
        let rift_here = self.map.rift.as_ref().is_some_and(|rift| {
            rift.spawn && rift.cells.iter().any(|(x, y)| *x == to.x && *y == to.y)
        });
        if rift_here
            && self.hero_has_quest_item(hero, "Tiara de la Gema")
            && self.hero_has_quest_item(hero, "Cráneo de Zafiros")
        {
            self.take_quest_item(hero, "Tiara de la Gema");
            self.take_quest_item(hero, "Cráneo de Zafiros");
            if let Some(entity) = self.entity_mut(hero) {
                entity.position = to;
                entity.vitality.body = 0;
                entity.vitality.mind = 0;
                entity.sacrificed = true;
            }
            let enemies: Vec<EntityId> = self
                .entities
                .iter()
                .filter(|e| e.is_enemy() && e.is_alive())
                .map(|e| e.id)
                .collect();
            for id in enemies {
                if let Some(entity) = self.entity_mut(id) {
                    entity.vitality.body = 0;
                }
            }
            self.objective_met = true;
            turn.end_turn();
            events.push(Event::Info(format!(
                "¡{name} entra en la Fisura de la Realidad con la Tiara y el Cráneo: el desgarro se sella y {name} se pierde para siempre!"
            )));
            return events;
        }
        // Solo una puerta mágica por turno (misión 10).
        if turn.door_crossed && self.map.door_between(from.x, from.y, to.x, to.y).is_some() {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "Solo puedes cruzar una puerta mágica por turno.".into(),
            });
            return events;
        }

        // Muros y puertas del borde entre casillas (modelo del tablero).
        if self.map.edge_blocked(from.x, from.y, to.x, to.y) {
            if let Some(i) = self.map.door_between(from.x, from.y, to.x, to.y) {
                let is_secret = self.map.doors[i].secret;
                let open = self.map.doors[i].open;
                if is_secret && !open {
                    // Igual que un muro: no debe delatar la puerta oculta.
                    events.push(Event::Blocked {
                        hero,
                        name,
                        reason: "Hay un muro.".into(),
                    });
                    return events;
                }
                if !open {
                    if let Some(lock) = self.map.lock_between(from.x, from.y, to.x, to.y).cloned() {
                        match self.check_door_lock(hero, &lock, Some(dice)) {
                            LockOutcome::Allowed => {}
                            LockOutcome::Blocked(reason) => {
                                events.push(Event::Blocked { hero, name, reason });
                                return events;
                            }
                            LockOutcome::TurnEnd(reason) => {
                                events.push(Event::Info(reason));
                                turn.end_turn();
                                return events;
                            }
                        }
                    }
                    // Atravesar andando una puerta cerrada equivale a abrirla.
                    self.map.doors[i].open = true;
                    events.push(Event::DoorOpened {
                        by: hero,
                        name: name.clone(),
                        pos: to,
                        secret: is_secret,
                    });
                    for room in self.reveal_area(to, true) {
                        events.push(Event::RoomRevealed { room });
                    }
                    events.extend(
                        self.update_visibility()
                            .into_iter()
                            .map(|room| Event::RoomRevealed { room }),
                    );
                }
            } else if phase_walls {
                // A Través de la Roca: atraviesa el muro de borde.
            } else if elf_cloak {
                // Capa Élfica de Paso: atraviesa la pared consumiendo un uso.
                cloak_used = true;
            } else {
                events.push(Event::Blocked {
                    hero,
                    name,
                    reason: "Hay un muro.".into(),
                });
                return events;
            }
        }

        // Sala Giratoria (El Retorno del Señor de los Brujos): al intentar
        // salir de la habitación se tira 1 Dado Rojo y se sale por la puerta
        // que corresponda (1-2 = 1, 3 = 2, 4-5 = 3, 6 = 4).
        if let Some(rt) = self
            .map
            .room_tile_at_cell(from.x, from.y)
            .filter(|rt| rt.kind == RoomTileKind::Rotating)
            && self.map.room_tile_at_cell(to.x, to.y).is_none()
        {
            let roll = dice.d6();
            let door = match roll {
                1 | 2 => 0,
                3 => 1,
                4 | 5 => 2,
                _ => 3,
            };
            let (ex, ey) = rt.doors[door];
            events.push(Event::Info(format!(
                "{name} intenta salir de la Sala Giratoria: dado rojo {roll} → Puerta {}.",
                door + 1
            )));
            to = crate::entity::Position::new(ex, ey);
            let blocked = !self.map.in_bounds(to.x, to.y)
                || !self.map.is_walkable(to.x, to.y)
                || self.blocking_furniture_at(to.x, to.y).is_some()
                || self.is_tile_occupied(to.x, to.y, Some(hero));
            if blocked {
                events.push(Event::Blocked {
                    hero,
                    name,
                    reason: format!(
                        "La Puerta {} de la Sala Giratoria está bloqueada.",
                        door + 1
                    ),
                });
                return events;
            }
        }

        if self.is_solid_ice(to.x, to.y) {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "Hay un bloque de Hielo Sólido en esa casilla.".into(),
            });
            return events;
        }
        if let Some(rt) = self.map.room_tile_at_cell(to.x, to.y)
            && rt.kind == RoomTileKind::IceSlide
        {
            let (sdx, sdy) = Self::ice_slide_direction(rt.rotation).delta();
            let (mdx, mdy) = dir.delta();
            if mdx == -sdx && mdy == -sdy {
                events.push(Event::Blocked {
                    hero,
                    name,
                    reason: "No puedes moverte por el Tobogán de Hielo en dirección opuesta."
                        .into(),
                });
                return events;
            }
        }
        if self
            .map
            .room_tile_at_cell(to.x, to.y)
            .is_some_and(|rt| rt.kind == RoomTileKind::Sanctum)
            && !self
                .entity(hero)
                .is_some_and(|e| e.artifacts.iter().any(|a| a == "esfera_celestial"))
        {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "Solo puede entrar en el Sanctasanctórum un Héroe que lleve la Esfera Celestial."
                    .into(),
            });
            return events;
        }
        let mut tile = *self.map.tile_at(to.x, to.y).unwrap_or(&Tile::Wall);
        let on_bridge = self.is_ice_bridge(to.x, to.y);
        if on_bridge {
            // El Puente de Hielo permite cruzar fosos, trampas y abismos.
            tile = Tile::Floor;
        }
        let hindering = self.hindering_at(to.x, to.y) && !agile_terrain;
        if hindering && turn.movement_remaining < 2 {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "El Terreno Peligroso cuesta 2 casillas de movimiento.".into(),
            });
            return events;
        }
        let river_ice = self.river_ice_at(to.x, to.y) && !on_bridge;
        if river_ice && turn.movement_remaining < 2 {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "El Río Helado cuesta 2 casillas de movimiento.".into(),
            });
            return events;
        }
        // El Estanque y la Fogata son atravesables, pero no se puede terminar
        // el turno en su casilla: hace falta movimiento para entrar y salir.
        if (self.water_at(to.x, to.y) || self.bonfire_at(to.x, to.y)) && turn.movement_remaining < 2
        {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "No puedes terminar el turno sobre el agua o la fogata.".into(),
            });
            return events;
        }
        match tile {
            Tile::Wall if !(phase_walls || elf_cloak) => {
                events.push(Event::Blocked {
                    hero,
                    name,
                    reason: "Hay un muro o una casilla bloqueada.".into(),
                });
                return events;
            }
            Tile::Blocked => {
                events.push(Event::Blocked {
                    hero,
                    name,
                    reason: "Hay un muro o una casilla bloqueada.".into(),
                });
                return events;
            }
            Tile::Wall => {
                // A Través de la Roca / Capa Élfica: se atraviesa el muro.
                if elf_cloak && !phase_walls {
                    cloak_used = true;
                }
            }
            Tile::Door { open: false } => {
                // Abrir la puerta es gratis y no entra en la casilla.
                // Se pasan dados y turno para respetar cerraduras especiales.
                let open_events = self.open_door_with_dice(hero, dir, dice, turn);
                let opened = open_events
                    .iter()
                    .any(|e| matches!(e, Event::DoorOpened { .. }));
                events.extend(open_events);
                if opened {
                    events.push(Event::Info(
                        "La puerta está abierta. Muévete de nuevo para entrar.".into(),
                    ));
                }
                return events;
            }
            Tile::SecretDoor {
                discovered: false, ..
            } => {
                if !phase_walls {
                    events.push(Event::Blocked {
                        hero,
                        name,
                        reason: "Hay un muro o una casilla bloqueada.".into(),
                    });
                    return events;
                }
                // A Través de la Roca: se comporta como el muro que aparenta.
            }
            Tile::SecretDoor {
                discovered: true,
                open: false,
            } => {
                let open_events = self.open_door_with_dice(hero, dir, dice, turn);
                let opened = open_events
                    .iter()
                    .any(|e| matches!(e, Event::DoorOpened { .. }));
                events.extend(open_events);
                if opened {
                    events.push(Event::Info(
                        "La puerta secreta está abierta. Muévete de nuevo para entrar.".into(),
                    ));
                }
                return events;
            }
            _ => {}
        }

        // Los muebles bloquean siempre. Se puede pasar por encima de otros
        // héroes, pero no terminar en su casilla (salvo foso o escalera). Los
        // monstruos bloquean el paso, salvo Niebla o habilidad de expansión.
        if !ignores_furniture && self.blocking_furniture_at(to.x, to.y).is_some() {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "Hay un mueble en esa casilla.".into(),
            });
            return events;
        }
        let occupant = self.entity_at(to.x, to.y).filter(|e| e.id != hero);
        let occupied = if ignores_furniture {
            occupant.is_some() && !self.tile_allows_sharing(to.x, to.y)
        } else {
            self.is_tile_occupied(to.x, to.y, Some(hero)) && !self.tile_allows_sharing(to.x, to.y)
        };
        if occupied {
            let pass_hero = occupant.is_some_and(|e| e.is_alive() && e.is_hero());
            let smoked_monster = occupant.is_some_and(|e| e.is_enemy() && e.is_alive() && e.smoked);
            let pass_monster = (can_pass_through || fog || smoked_monster)
                && occupant.is_some_and(|e| e.is_alive() && e.is_enemy());
            if pass_hero || pass_monster {
                if turn.movement_remaining <= 1 {
                    events.push(Event::Blocked {
                        hero,
                        name,
                        reason: "No puedes terminar tu movimiento en una casilla ocupada.".into(),
                    });
                    return events;
                }
            } else {
                events.push(Event::Blocked {
                    hero,
                    name,
                    reason: "La casilla está ocupada.".into(),
                });
                return events;
            }
        }

        // Tirada de la Exploradora al resolver una trampa (se muestra al jugador).
        let mut explorer_trap_roll: Option<crate::dice::DiceFace> = None;
        // Exploradora: al pisar una trampa activa puede resolverla como si
        // llevara herramientas, pero sin desactivarla: si no sale calavera
        // la esquiva y la trampa queda descubierta para el resto.
        if !flies
            && !air_walk
            && !vanished
            && self
                .entity(hero)
                .is_some_and(|e| e.identity.class.eq_ignore_ascii_case("Explorer"))
            && let Some(kind) = match tile {
                Tile::Pit { active: true, .. } => Some(TrapType::Pit),
                Tile::Trap {
                    kind, active: true, ..
                } if !matches!(
                    kind,
                    TrapType::PendulumArea | TrapType::MovingBlock | TrapType::WanderingMonster
                ) =>
                {
                    Some(kind)
                }
                _ => None,
            }
        {
            let face = dice.face();
            explorer_trap_roll = Some(face);
            match self.map.tile_at_mut(to.x, to.y) {
                Some(Tile::Pit {
                    discovered,
                    identified,
                    ..
                })
                | Some(Tile::Trap {
                    discovered,
                    identified,
                    ..
                }) => {
                    *discovered = true;
                    *identified = true;
                }
                _ => {}
            }
            if !face.is_skull() {
                events.push(Event::Info(format!(
                    "{name} resuelve la trampa de {} en ({},{}) [{}]: la esquiva sin desactivarla y queda descubierta.",
                    crate::game::event::trap_name(kind),
                    to.x,
                    to.y,
                    face.glyph()
                )));
                // La tirada se muestra como una tirada de dado normal.
                events.push(Event::TrapTriggered {
                    hero,
                    name: name.clone(),
                    pos: to,
                    kind,
                    damage: 0,
                    dodged: true,
                    faces: vec![face],
                });
                // Esquiva la trampa sin entrar en su casilla; gasta solo el
                // paso intentado y puede seguir moviéndose con lo que le quede.
                turn.consume_step();
                self.finish_must_leave_step(hero, turn, &mut events);
                return events;
            } else {
                events.push(Event::Info(format!(
                    "{name} intenta resolver la trampa de {} en ({},{}) [{}] pero falla.",
                    crate::game::event::trap_name(kind),
                    to.x,
                    to.y,
                    face.glyph()
                )));
            }
        }

        match tile {
            Tile::Trap {
                kind, active: true, ..
            } if !flies && !air_walk && !vanished && !matches!(kind, TrapType::PendulumArea) => {
                // Al pisarla se identifica: ahora sí se sabe de cuál se trata.
                if let Some(Tile::Trap {
                    discovered,
                    identified,
                    ..
                }) = self.map.tile_at_mut(to.x, to.y)
                {
                    *discovered = true;
                    *identified = true;
                }
                events.extend(self.trigger_trap_on_enter(hero, &name, to, kind, turn, dice));
            }
            Tile::Pit { active: true, .. } if !vanished => {
                if let Some(Tile::Pit {
                    discovered,
                    identified,
                    ..
                }) = self.map.tile_at_mut(to.x, to.y)
                {
                    *discovered = true;
                    *identified = true;
                }
                // Criaturas con habilidad de atravesar fosos (no la Exploradora
                // normal: ella usa su tirada de resolver trampas).
                let crosser = self
                    .entity(hero)
                    .map(|e| e.can_cross_pits() || e.spider_steps || e.air_walk)
                    .unwrap_or(false);
                if air_walk
                    && !self
                        .entity(hero)
                        .is_some_and(|e| e.can_cross_pits() || e.spider_steps)
                {
                    // Paseo Aéreo: solo cruza si hay una casilla desocupada al otro lado.
                    let mut landing = to;
                    loop {
                        landing = landing.offset(dx, dy);
                        if !self.map.in_bounds(landing.x, landing.y) {
                            break;
                        }
                        match self.map.tile_at(landing.x, landing.y) {
                            Some(Tile::Pit { active: true, .. }) => continue,
                            _ => break,
                        }
                    }
                    let landing_ok = self.map.in_bounds(landing.x, landing.y)
                        && self.map.is_walkable(landing.x, landing.y)
                        && self.blocking_furniture_at(landing.x, landing.y).is_none()
                        && !self.is_tile_occupied(landing.x, landing.y, Some(hero));
                    if !landing_ok {
                        events.push(Event::Blocked {
                            hero,
                            name,
                            reason: "No hay una casilla desocupada al otro lado del foso para cruzar sobre el aire.".into(),
                        });
                        return events;
                    }
                }
                if crosser {
                    if let Some(entity) = self.entity_mut(hero) {
                        entity.position = to;
                        entity.in_pit = false;
                        if !entity.passed_squares.contains(&to) {
                            entity.passed_squares.push(to);
                        }
                    }
                    if !self.map.is_stairs(to.x, to.y) {
                        self.mission_started = true;
                    }
                    turn.consume_step();
                    if let Some((stopped, event)) = self.abrojos_move_check(hero, to, dice) {
                        events.push(event);
                        if stopped {
                            turn.movement_remaining = 0;
                        }
                    }
                    events.push(Event::Moved {
                        hero,
                        name: name.clone(),
                        from,
                        to,
                        remaining: turn.movement_remaining,
                    });
                    events.push(Event::Info(format!(
                        "{name} cruza el foso de ({},{}) sin caer.",
                        to.x, to.y
                    )));
                    let room = self.map.room_id_at(to.x, to.y);
                    if room > 0 && self.activate_room_at(room, to) {
                        events.push(Event::RoomRevealed { room });
                    }
                    self.finish_must_leave_step(hero, turn, &mut events);
                    return events;
                }
                let abyss = self
                    .map
                    .room_tile_at_cell(to.x, to.y)
                    .is_some_and(|rt| rt.image == "Bottomless_chasm_room");
                if abyss {
                    if let Some(entity) = self.entity_mut(hero) {
                        entity.position = to;
                        entity.in_pit = true;
                        entity.trapped_forever = true;
                        entity.vitality.body = 0;
                    }
                    turn.consume_step();
                    turn.end_turn();
                    events.push(Event::TrapTriggered {
                        hero,
                        name: name.clone(),
                        pos: to,
                        kind: TrapType::Pit,
                        damage: 1,
                        dodged: false,
                        faces: Vec::new(),
                    });
                    events.push(Event::Info(format!(
                        "{name} cae en el Abismo Insondable y se pierde para siempre."
                    )));
                } else {
                    if let Some(entity) = self.entity_mut(hero) {
                        entity.position = to;
                        entity.in_pit = true;
                        entity.take_damage(1);
                    }
                    turn.consume_step();
                    turn.end_turn();
                    events.push(Event::TrapTriggered {
                        hero,
                        name,
                        pos: to,
                        kind: TrapType::Pit,
                        damage: 1,
                        dodged: false,
                        faces: explorer_trap_roll.iter().copied().collect(),
                    });
                    events.push(Event::Info("Has caído en un foso. Turno terminado.".into()));
                }
            }
            _ => {
                if let Some(entity) = self.entity_mut(hero) {
                    entity.position = to;
                    entity.in_pit = false;
                    if !entity.passed_squares.contains(&to) {
                        entity.passed_squares.push(to);
                    }
                }
                if !self.map.is_stairs(to.x, to.y) {
                    self.mission_started = true;
                }
                turn.consume_step();
                if hindering || river_ice {
                    turn.consume_step();
                }
                if cloak_used && let Some(event) = self.consume_elf_cloak(hero) {
                    events.push(event);
                }
                if matches!(tile, Tile::Wall | Tile::Blocked) && turn.movement_remaining == 0 {
                    if let Some(entity) = self.entity_mut(hero) {
                        entity.trapped_forever = true;
                    }
                    events.push(Event::Info(format!(
                        "{name} termina su movimiento en la roca sólida y queda atrapado para siempre."
                    )));
                }
                if let Some((stopped, event)) = self.abrojos_move_check(hero, to, dice) {
                    events.push(event);
                    if stopped {
                        turn.movement_remaining = 0;
                    }
                }
                let moved_remaining = turn.movement_remaining;
                events.push(Event::Moved {
                    hero,
                    name: name.clone(),
                    from,
                    to,
                    remaining: moved_remaining,
                });
                self.apply_ice_terrain(hero, from, to, turn, dice, &mut events);
                // Fogata: 1 Dado de Combate; calavera = 1 PC.
                if self.bonfire_at(to.x, to.y) {
                    let face = dice.face();
                    if face.is_skull() {
                        if let Some(entity) = self.entity_mut(hero) {
                            entity.take_damage(1);
                        }
                        events.push(Event::HazardDrawn {
                            hero,
                            name: name.clone(),
                            hazard: "Fogata".into(),
                            damage: 1,
                            card: None,
                        });
                        events.push(Event::Info(format!(
                            "{name} atraviesa la fogata y pierde 1 PC."
                        )));
                    } else {
                        events.push(Event::Info(format!(
                            "{name} atraviesa la fogata sin sufrir daño."
                        )));
                    }
                }
                // Cuchillas giratorias: 1 dado rojo por cada Punto Mental;
                // con al menos un 6 continúa (Enano/Explorador con 5-6).
                if self.rotating_blades_at(to.x, to.y)
                    && let Some(mind) = self.entity(hero).map(|e| e.vitality.mind)
                    && let Some(is_dwarf_or_explorer) = self.entity(hero).map(|e| {
                        e.identity.class.eq_ignore_ascii_case("Dwarf")
                            || e.identity.race.eq_ignore_ascii_case("Dwarf")
                            || e.identity.class.eq_ignore_ascii_case("Explorer")
                            || e.identity.class.eq_ignore_ascii_case("Rogue")
                    })
                {
                    let mut faces = Vec::new();
                    let mut passed = false;
                    for _ in 0..mind {
                        let roll = dice.d6();
                        faces.push(roll);
                        if roll == 6 || (is_dwarf_or_explorer && roll == 5) {
                            passed = true;
                        }
                    }
                    let faces_text = faces
                        .iter()
                        .map(u8::to_string)
                        .collect::<Vec<_>>()
                        .join(", ");
                    if !passed {
                        if let Some(entity) = self.entity_mut(hero) {
                            entity.take_damage(1);
                        }
                        turn.end_turn();
                        events.push(Event::HazardDrawn {
                            hero,
                            name: name.clone(),
                            hazard: format!("Cuchillas giratorias ({faces_text})"),
                            damage: 1,
                            card: None,
                        });
                    } else {
                        events.push(Event::Info(format!(
                            "{name} supera las cuchillas giratorias ({faces_text})."
                        )));
                    }
                }
                // Puente de cuerda: 1 dado rojo una vez por turno.
                if self.rope_bridge_at(to.x, to.y)
                    && !self.entity(hero).is_some_and(|e| e.spider_steps)
                {
                    let already_rolled = self.entity(hero).is_some_and(|e| e.rope_rolled);
                    if !already_rolled {
                        if let Some(entity) = self.entity_mut(hero) {
                            entity.rope_rolled = true;
                        }
                        let roll = dice.d6();
                        if roll <= 2 {
                            if let Some(entity) = self.entity_mut(hero) {
                                entity.off_balance = true;
                            }
                            turn.end_turn();
                            events.push(Event::Info(format!(
                                "¡{name} resbala en el puente de cuerda ({roll})! Su turno termina."
                            )));
                        } else {
                            events.push(Event::Info(format!(
                                "{name} cruza el puente con agilidad ({roll})."
                            )));
                        }
                    }
                }
                // Trampilla: esquiva con escudo negro; si no, cae al otro extremo.
                if !vanished && let Some((tx, ty)) = self.map.trapdoor_at(to.x, to.y) {
                    let face = dice.face();
                    if face.is_black() {
                        events.push(Event::Info(format!(
                            "{name} esquiva la trampilla (escudo negro)."
                        )));
                    } else {
                        let dest = if self.entity_at(tx, ty).is_none() {
                            crate::entity::Position::new(tx, ty)
                        } else {
                            to
                        };
                        if let Some(entity) = self.entity_mut(hero) {
                            entity.position = dest;
                            entity.in_trapdoor = true;
                            entity.take_damage(1);
                        }
                        turn.end_turn();
                        events.push(Event::Info(format!(
                            "{name} cae por la trampilla: 1 PC y movimiento terminado. En su próximo movimiento podrá intentar trepar con 1 Dado de Combate (Escudo Negro)."
                        )));
                        let room = self.map.room_id_at(dest.x, dest.y);
                        if room > 0 && self.activate_room_at(room, dest) {
                            events.push(Event::RoomRevealed { room });
                        }
                        events.extend(
                            self.update_visibility()
                                .into_iter()
                                .map(|room| Event::RoomRevealed { room }),
                        );
                        return events;
                    }
                }
                // Túnel de hielo: traslado instantáneo y sin daño.
                if let Some((tx, ty)) = self.map.tunnel_at(to.x, to.y) {
                    if let Some(occ_id) = self.entity_at(tx, ty).map(|e| e.id) {
                        let mut free = None;
                        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                            let (nx, ny) = (tx + dx, ty + dy);
                            if self.entity_at(nx, ny).is_none()
                                && self.map.is_walkable(nx, ny)
                                && self.blocking_furniture_at(nx, ny).is_none()
                            {
                                free = Some(crate::entity::Position::new(nx, ny));
                                break;
                            }
                        }
                        if let Some(pos) = free
                            && let Some(entity) = self.entity_mut(occ_id)
                        {
                            entity.position = pos;
                        }
                    }
                    if let Some(entity) = self.entity_mut(hero) {
                        entity.position = crate::entity::Position::new(tx, ty);
                    }
                    events.push(Event::Info(format!(
                        "El túnel de hielo desliza a {name} hasta ({tx},{ty})."
                    )));
                    let room = self.map.room_id_at(tx, ty);
                    if room > 0 && self.activate_room_at(room, crate::entity::Position::new(tx, ty))
                    {
                        events.push(Event::RoomRevealed { room });
                    }
                    events.extend(
                        self.update_visibility()
                            .into_iter()
                            .map(|room| Event::RoomRevealed { room }),
                    );
                    return events;
                }
                // Portal A → B: un solo sentido; al pisar A se sale por B.
                if let Some((tx, ty)) = self.map.portal_destination(to.x, to.y) {
                    let dest = crate::entity::Position::new(tx, ty);
                    let dest_blocked = !self.map.is_walkable(tx, ty)
                        || self.blocking_furniture_at(tx, ty).is_some();
                    if !dest_blocked {
                        let mut occupant_can_move = true;
                        if let Some(occ_id) = self.entity_at(tx, ty).map(|e| e.id) {
                            let mut free = None;
                            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                                let (nx, ny) = (tx + dx, ty + dy);
                                if self.entity_at(nx, ny).is_none()
                                    && self.map.is_walkable(nx, ny)
                                    && self.blocking_furniture_at(nx, ny).is_none()
                                {
                                    free = Some(crate::entity::Position::new(nx, ny));
                                    break;
                                }
                            }
                            if let Some(pos) = free {
                                if let Some(entity) = self.entity_mut(occ_id) {
                                    entity.position = pos;
                                }
                            } else {
                                occupant_can_move = false;
                            }
                        }
                        if occupant_can_move {
                            let in_pit = matches!(
                                self.map.tile_at(tx, ty),
                                Some(Tile::Pit { active: true, .. })
                            );
                            if let Some(entity) = self.entity_mut(hero) {
                                entity.position = dest;
                                entity.in_pit = in_pit;
                                if !entity.passed_squares.contains(&dest) {
                                    entity.passed_squares.push(dest);
                                }
                            }
                            events.push(Event::Teleported {
                                hero,
                                name: name.clone(),
                                from: to,
                                to: dest,
                            });
                            events.push(Event::Info(format!(
                                "{name} entra en el portal A ({},{}) y aparece en B ({},{})",
                                to.x, to.y, tx, ty
                            )));
                            let room = self.map.room_id_at(tx, ty);
                            if room > 0 && self.activate_room_at(room, dest) {
                                events.push(Event::RoomRevealed { room });
                            }
                            events.extend(
                                self.update_visibility()
                                    .into_iter()
                                    .map(|room| Event::RoomRevealed { room }),
                            );
                            return events;
                        }
                    }
                    events.push(Event::Info(format!(
                        "El portal A ({},{}) no puede llevar a B ({},{}): la salida está bloqueada.",
                        to.x, to.y, tx, ty
                    )));
                }
                let room = self.map.room_id_at(to.x, to.y);
                if room > 0 && self.activate_room_at(room, to) {
                    events.push(Event::RoomRevealed { room });
                }
                for room in self.reveal_area(to, false) {
                    events.push(Event::RoomRevealed { room });
                }
                events.extend(
                    self.update_visibility()
                        .into_iter()
                        .map(|room| Event::RoomRevealed { room }),
                );
                self.finish_must_leave_step(hero, turn, &mut events);
                let column_events = self.unstable_columns_after_move(hero, turn, dice);
                events.extend(column_events);
            }
        }
        events
    }

    /// Delthrak: Columnas inestables. Al pasar junto a una columna, tirada de
    /// Dado Rojo: 1-3 se desploma (Trampa de Escombros en la casilla del
    /// Héroe); 4-6 no ocurre nada. Cada columna se retira al desplomarse.
    fn unstable_columns_after_move(
        &mut self,
        hero: EntityId,
        turn: &mut HeroTurnState,
        dice: &mut dyn Dice,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(pos) = self.position_of(hero) else {
            return events;
        };
        if !self
            .entity(hero)
            .is_some_and(|e| e.is_hero() && e.is_alive())
        {
            return events;
        }
        let mut columns = Vec::new();
        for dy in -1..=1 {
            for dx in -1..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let nx = pos.x + dx;
                let ny = pos.y + dy;
                if self.unstable_column_at(nx, ny) && !columns.contains(&(nx, ny)) {
                    columns.push((nx, ny));
                }
            }
        }
        let name = self
            .entity(hero)
            .map(|e| e.name().to_string())
            .unwrap_or_default();
        for (cx, cy) in columns {
            if !self.unstable_column_at(cx, cy) {
                continue;
            }
            let roll = dice.d6();
            if roll <= 3 {
                if let Some(index) = self.map.furniture.iter().position(|f| {
                    f.covers(cx, cy) && {
                        let n = f.name.to_ascii_lowercase();
                        n.contains("columna inestable") || n.contains("unstable")
                    }
                }) {
                    self.map.furniture.remove(index);
                }
                let block_faces: Vec<crate::dice::DiceFace> = (0..3).map(|_| dice.face()).collect();
                let hits = block_faces.iter().filter(|f| f.is_skull()).count() as u8;
                if let Some(tile) = self.map.tile_at_mut(pos.x, pos.y) {
                    *tile = Tile::Blocked;
                }
                if let Some(entity) = self.entity_mut(hero) {
                    entity.position = pos;
                    entity.in_pit = false;
                    entity.take_damage(hits);
                }
                turn.must_leave = true;
                events.push(Event::TrapTriggered {
                    hero,
                    name: name.clone(),
                    pos,
                    kind: TrapType::FallingBlock,
                    damage: hits,
                    dodged: false,
                    faces: block_faces,
                });
                events.push(Event::Info(
                    "¡La columna se desploma! Trampa de Escombros: sal a una casilla libre adyacente.".into(),
                ));
            } else {
                events.push(Event::Info(format!(
                    "La columna inestable amenaza con caer, pero no ocurre nada (dado rojo {roll})."
                )));
            }
        }
        events
    }

    /// Casillas afectadas por el Péndulo Cortante: el activador dorado y las
    /// casillas plateadas conectadas a él (incluye diagonales).
    pub(crate) fn pendulum_area_cells(&self, trigger: Position) -> Vec<Position> {
        let mut cells = vec![trigger];
        let mut seen = std::collections::HashSet::new();
        seen.insert((trigger.x, trigger.y));
        let mut stack = vec![trigger];
        while let Some(pos) = stack.pop() {
            for (dx, dy) in [
                (1, 0),
                (-1, 0),
                (0, 1),
                (0, -1),
                (1, 1),
                (1, -1),
                (-1, 1),
                (-1, -1),
            ] {
                let next = pos.offset(dx, dy);
                if !seen.insert((next.x, next.y)) {
                    continue;
                }
                if matches!(
                    self.map.tile_at(next.x, next.y),
                    Some(Tile::Trap {
                        kind: TrapType::PendulumArea,
                        ..
                    })
                ) {
                    cells.push(next);
                    stack.push(next);
                }
            }
        }
        cells
    }

    /// Marca como descubiertas e identificadas todas las casillas del péndulo.
    fn mark_pendulum_revealed(&mut self, trigger: Position) -> Vec<Position> {
        let cells = self.pendulum_area_cells(trigger);
        for cell in &cells {
            if let Some(Tile::Trap {
                kind,
                discovered,
                identified,
                ..
            }) = self.map.tile_at_mut(cell.x, cell.y)
                && matches!(kind, TrapType::PendulumTrigger | TrapType::PendulumArea)
            {
                *discovered = true;
                *identified = true;
            }
        }
        cells
    }

    /// Activa el Péndulo Cortante: Zargon tira 2 dados de Ataque una vez y
    /// cada Héroe en la zona (activador + casillas plateadas conectadas) tira
    /// sus dados de Defensa como de costumbre. Devuelve el daño del Héroe que
    /// pisó el activador y los eventos de todos los afectados.
    fn activate_pendulum(&mut self, trigger: Position, dice: &mut dyn Dice) -> (u8, Vec<Event>) {
        let cells = self.mark_pendulum_revealed(trigger);
        let area: std::collections::HashSet<(i32, i32)> =
            cells.iter().map(|p| (p.x, p.y)).collect();
        let attack_faces: Vec<crate::dice::DiceFace> = (0..2).map(|_| dice.face()).collect();
        let hits = attack_faces.iter().filter(|f| f.is_skull()).count() as u8;
        let victims: Vec<(EntityId, Position, String, u8)> = self
            .living_heroes()
            .into_iter()
            .filter_map(|id| {
                let entity = self.entity(id)?;
                if !entity.is_alive()
                    || entity.vanish_active
                    || !area.contains(&(entity.position.x, entity.position.y))
                {
                    return None;
                }
                Some((
                    id,
                    entity.position,
                    entity.name().to_string(),
                    entity.defense_dice(),
                ))
            })
            .collect();
        let mut events = Vec::new();
        let mut trigger_damage = 0;
        for (victim, pos, victim_name, defense_dice) in victims {
            let (defense_faces, blocks) = if hits > 0 {
                let faces = crate::dice::roll_defense_faces(dice, defense_dice, true);
                let blocks = faces.iter().filter(|face| face.is_white()).count() as u8;
                (faces, blocks)
            } else {
                (Vec::new(), 0)
            };
            let damage = hits.saturating_sub(blocks);
            if damage > 0
                && let Some(entity) = self.entity_mut(victim)
            {
                entity.take_damage(damage);
            }
            if pos == trigger {
                trigger_damage = damage;
            }
            events.push(Event::TrapTriggered {
                hero: victim,
                name: victim_name.clone(),
                pos,
                kind: TrapType::PendulumTrigger,
                damage,
                dodged: damage == 0,
                faces: attack_faces.clone(),
            });
            let detail = if hits == 0 {
                format!(
                    "Péndulo cortante: Zargon saca {} (sin impactos); {victim_name} no recibe daño.",
                    crate::dice::faces_text(&attack_faces)
                )
            } else {
                format!(
                    "Péndulo cortante: Zargon saca {} ({hits} impacto(s)); {victim_name} defiende con {defense_dice} dado(s) {} ({} escudo(s)): {}.",
                    crate::dice::faces_text(&attack_faces),
                    if defense_faces.is_empty() {
                        "(sin dados)".to_string()
                    } else {
                        crate::dice::faces_text(&defense_faces)
                    },
                    blocks,
                    if damage == 0 {
                        "bloqueado, sin daño".to_string()
                    } else {
                        format!("{damage} de daño")
                    }
                )
            };
            events.push(Event::Info(detail));
            events.extend(self.trigger_inspiration_recovery(victim, &defense_faces));
        }
        (trigger_damage, events)
    }

    fn trigger_trap_on_enter(
        &mut self,
        hero: EntityId,
        name: &str,
        pos: Position,
        kind: TrapType,
        turn: &mut HeroTurnState,
        dice: &mut dyn Dice,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        match kind {
            TrapType::Vine => {
                let face = dice.face();
                let skull = face.is_skull();
                if let Some(entity) = self.entity_mut(hero) {
                    entity.position = pos;
                    entity.in_pit = false;
                    if skull {
                        entity.take_damage(1);
                        entity.tangled = true;
                    }
                }
                // La trampa permanece en el tablero hasta que se destruya la
                // enredadera (acción del héroe atrapado o de uno adyacente).
                turn.consume_step();
                if skull {
                    turn.end_turn();
                }
                events.push(Event::TrapTriggered {
                    hero,
                    name: name.to_string(),
                    pos,
                    kind,
                    damage: u8::from(skull),
                    dodged: !skull,
                    faces: vec![face],
                });
                if skull {
                    events.push(Event::Info(
                        "¡Las enredaderas atrapan al héroe! Turno terminado.".into(),
                    ));
                }
                self.finish_must_leave_step(hero, turn, &mut events);
            }
            TrapType::Spear => {
                let face = dice.face();
                let skull = face.is_skull();
                if let Some(entity) = self.entity_mut(hero) {
                    entity.position = pos;
                    entity.in_pit = false;
                    if skull {
                        entity.take_damage(1);
                    }
                }
                if let Some(tile) = self.map.tile_at_mut(pos.x, pos.y) {
                    *tile = Tile::Floor; // la lanza desaparece siempre
                }
                turn.consume_step();
                if skull {
                    turn.end_turn();
                }
                events.push(Event::TrapTriggered {
                    hero,
                    name: name.to_string(),
                    pos,
                    kind,
                    damage: u8::from(skull),
                    dodged: !skull,
                    faces: vec![face],
                });
                self.finish_must_leave_step(hero, turn, &mut events);
            }
            TrapType::SwingingAxe => {
                let axe_faces: Vec<crate::dice::DiceFace> = (0..2).map(|_| dice.face()).collect();
                let hits = axe_faces.iter().filter(|f| f.is_skull()).count() as u8;
                if let Some(entity) = self.entity_mut(hero) {
                    entity.position = pos;
                    entity.in_pit = false;
                    entity.take_damage(hits);
                }
                if let Some(tile) = self.map.tile_at_mut(pos.x, pos.y) {
                    *tile = Tile::Floor; // el hacha queda inservible
                }
                turn.consume_step();
                events.push(Event::TrapTriggered {
                    hero,
                    name: name.to_string(),
                    pos,
                    kind,
                    damage: hits,
                    dodged: hits == 0,
                    faces: axe_faces,
                });
                if hits > 0 {
                    turn.end_turn();
                }
                self.finish_must_leave_step(hero, turn, &mut events);
            }
            TrapType::PendulumTrigger => {
                if let Some(entity) = self.entity_mut(hero) {
                    entity.position = pos;
                    entity.in_pit = false;
                }
                turn.consume_step();
                let (trigger_damage, mut pendulum_events) = self.activate_pendulum(pos, dice);
                events.append(&mut pendulum_events);
                if trigger_damage > 0 {
                    turn.end_turn();
                }
                self.finish_must_leave_step(hero, turn, &mut events);
            }
            TrapType::PendulumArea => {
                // Las casillas plateadas no activan la trampa por sí solas.
            }
            TrapType::Acid => {
                if self.entity(hero).is_some_and(|e| e.immune_to_acid()) {
                    if let Some(entity) = self.entity_mut(hero) {
                        entity.position = pos;
                        entity.in_pit = true;
                    }
                    events.push(Event::Info(
                        "El Aceite de Inmunidad evita el daño del ácido.".into(),
                    ));
                } else if let Some(entity) = self.entity_mut(hero) {
                    entity.position = pos;
                    entity.in_pit = true; // el ácido cubre como un foso
                    entity.take_damage(2);
                }
                turn.consume_step();
                turn.end_turn();
                events.push(Event::TrapTriggered {
                    hero,
                    name: name.to_string(),
                    pos,
                    kind,
                    damage: 2,
                    dodged: false,
                    faces: Vec::new(),
                });
                self.finish_must_leave_step(hero, turn, &mut events);
            }
            TrapType::FallingBlock => {
                let block_faces: Vec<crate::dice::DiceFace> = (0..3).map(|_| dice.face()).collect();
                let hits = block_faces.iter().filter(|f| f.is_skull()).count() as u8;
                if let Some(tile) = self.map.tile_at_mut(pos.x, pos.y) {
                    *tile = Tile::Blocked;
                }
                if let Some(entity) = self.entity_mut(hero) {
                    // La figura queda sobre los escombros y debe salir a una
                    // casilla libre adyacente (avanzar o retroceder).
                    entity.position = pos;
                    entity.in_pit = false;
                    entity.take_damage(hits);
                }
                turn.consume_step();
                turn.must_leave = true;
                events.push(Event::TrapTriggered {
                    hero,
                    name: name.to_string(),
                    pos,
                    kind,
                    damage: hits,
                    dodged: false,
                    faces: block_faces,
                });
                events.push(Event::Info(
                    "El techo se derrumba. Sal a una casilla libre adyacente en cualquier dirección (aunque no te quede movimiento).".into(),
                ));
            }
            TrapType::MovingBlock => {
                let roll = dice.d6();
                let helmet = self
                    .entity(hero)
                    .is_some_and(|e| e.armor_items.iter().any(|i| i == "helmet"));
                let damage = u8::from((helmet && roll == 6) || (!helmet && roll >= 4));
                if let Some(entity) = self.entity_mut(hero) {
                    entity.position = pos;
                    entity.in_pit = false;
                    entity.take_damage(damage);
                }
                turn.consume_step();
                events.push(Event::DungeonRedRoll {
                    title: format!("{name} pisa un bloque movedizo"),
                    faces: vec![roll],
                    result: if damage > 0 {
                        "Pierde 1 PC.".into()
                    } else {
                        "Resiste.".into()
                    },
                });
                events.push(Event::TrapTriggered {
                    hero,
                    name: name.to_string(),
                    pos,
                    kind,
                    damage,
                    dodged: damage == 0,
                    faces: Vec::new(),
                });
            }
            TrapType::Pit => {
                if let Some(entity) = self.entity_mut(hero) {
                    entity.position = pos;
                    entity.in_pit = true;
                    entity.take_damage(1);
                }
                turn.consume_step();
                turn.end_turn();
                events.push(Event::TrapTriggered {
                    hero,
                    name: name.to_string(),
                    pos,
                    kind,
                    damage: 1,
                    dodged: false,
                    faces: Vec::new(),
                });
                self.finish_must_leave_step(hero, turn, &mut events);
            }
            TrapType::Stalactite => {
                let face = dice.face();
                let skull = face.is_skull();
                if let Some(entity) = self.entity_mut(hero) {
                    entity.position = pos;
                    entity.in_pit = false;
                    if skull {
                        entity.take_damage(1);
                    }
                }
                if skull && let Some(tile) = self.map.tile_at_mut(pos.x, pos.y) {
                    *tile = Tile::Floor;
                }
                turn.consume_step();
                events.push(Event::TrapTriggered {
                    hero,
                    name: name.to_string(),
                    pos,
                    kind,
                    damage: u8::from(skull),
                    dodged: !skull,
                    faces: vec![face],
                });
                self.finish_must_leave_step(hero, turn, &mut events);
            }
            TrapType::WanderingMonster => {
                // Trampa indetectable: aparece un Monstruo Errante junto al
                // héroe y la casilla queda limpia.
                if let Some(tile) = self.map.tile_at_mut(pos.x, pos.y) {
                    *tile = Tile::Floor;
                }
                let spawned = self.spawn_wandering_monster(hero, dice);
                events.push(Event::TrapTriggered {
                    hero,
                    name: name.to_string(),
                    pos,
                    kind,
                    damage: 0,
                    dodged: true,
                    faces: Vec::new(),
                });
                events.extend(spawned);
                turn.consume_step();
            }
            TrapType::Slide => {
                // Trampa de deslizamiento: arrastra al Héroe hasta el destino
                // (o hasta la última casilla libre anterior). Termina el
                // movimiento pero puede realizar su acción.
                let Some(slide) = self
                    .map
                    .slide_tiles
                    .iter()
                    .find(|s| s.from_x == pos.x && s.from_y == pos.y)
                    .copied()
                else {
                    turn.movement_remaining = 0;
                    turn.moved = true;
                    events.push(Event::TrapTriggered {
                        hero,
                        name: name.to_string(),
                        pos,
                        kind,
                        damage: 0,
                        dodged: true,
                        faces: Vec::new(),
                    });
                    return events;
                };
                let dx = (slide.to_x - pos.x).signum();
                let dy = (slide.to_y - pos.y).signum();
                let mut current = pos;
                let mut collision: Option<EntityId> = None;
                loop {
                    let next = current.offset(dx, dy);
                    if next.x == current.x && next.y == current.y {
                        break;
                    }
                    if !self.map.in_bounds(next.x, next.y)
                        || !self.map.is_walkable(next.x, next.y)
                        || matches!(
                            self.map.tile_at(next.x, next.y),
                            Some(Tile::Blocked)
                                | Some(Tile::Wall)
                                | Some(Tile::Door { open: false })
                        )
                        || self.map.edge_blocked(current.x, current.y, next.x, next.y)
                    {
                        break;
                    }
                    if let Some(occupant) = self.entity_at(next.x, next.y).filter(|e| e.id != hero)
                    {
                        collision = Some(occupant.id);
                        break;
                    }
                    if next.x == slide.to_x && next.y == slide.to_y {
                        current = next;
                        break;
                    }
                    current = next;
                }
                if let Some(entity) = self.entity_mut(hero) {
                    entity.position = current;
                    entity.in_pit = false;
                }
                let mut damage = 0u8;
                let mut faces = Vec::new();
                if let Some(victim) = collision {
                    // Aterriza sobre otra figura: 2 dados de combate para ver
                    // si el Héroe o el Monstruo reciben daño.
                    let rolled: Vec<crate::dice::DiceFace> = (0..2).map(|_| dice.face()).collect();
                    let skulls = rolled.iter().filter(|f| f.is_skull()).count() as u8;
                    faces = rolled;
                    if skulls > 0 {
                        if let Some(entity) = self.entity_mut(hero) {
                            entity.take_damage(1);
                        }
                        damage = 1;
                    }
                    if skulls >= 2
                        && let Some(entity) = self.entity_mut(victim)
                    {
                        entity.take_damage(1);
                    }
                }
                turn.movement_remaining = 0;
                turn.moved = true;
                events.push(Event::TrapTriggered {
                    hero,
                    name: name.to_string(),
                    pos: current,
                    kind,
                    damage,
                    dodged: collision.is_none(),
                    faces,
                });
                if collision.is_some() {
                    events.push(Event::Info(
                        "¡El deslizamiento choca con otra figura!".into(),
                    ));
                }
            }
            TrapType::Quicksand => {
                // Arenas Movedizas: 1 Dado de Combate; Escudo Negro = salta
                // con éxito (no se hunde). Cualquier otro resultado = se hunde,
                // descarta dos objetos y termina el turno.
                let face = dice.face();
                if face.is_black() {
                    if let Some(entity) = self.entity_mut(hero) {
                        entity.position = pos;
                        entity.in_pit = false;
                    }
                    turn.consume_step();
                    events.push(Event::TrapTriggered {
                        hero,
                        name: name.to_string(),
                        pos,
                        kind,
                        damage: 0,
                        dodged: true,
                        faces: vec![face],
                    });
                } else {
                    let discarded = self.entity_mut(hero).map(discard_two_items).unwrap_or(0);
                    if let Some(entity) = self.entity_mut(hero) {
                        entity.position = pos;
                        entity.in_pit = true;
                    }
                    turn.consume_step();
                    turn.end_turn();
                    events.push(Event::TrapTriggered {
                        hero,
                        name: name.to_string(),
                        pos,
                        kind,
                        damage: 0,
                        dodged: false,
                        faces: vec![face],
                    });
                    events.push(Event::Info(format!(
                        "¡El Héroe se hunde en las Arenas Movedizas! Descarta {discarded} objeto(s) y termina el turno."
                    )));
                    self.finish_must_leave_step(hero, turn, &mut events);
                }
            }
        }
        events
    }

    /// Dirección del Tobogán de Hielo según la rotación del tile.
    fn ice_slide_direction(rotation: u16) -> crate::game::Direction {
        match rotation {
            90 => crate::game::Direction::South,
            180 => crate::game::Direction::West,
            270 => crate::game::Direction::North,
            _ => crate::game::Direction::East,
        }
    }

    fn ice_slide_contains(rect: (i32, i32, u32, u32), p: crate::entity::Position) -> bool {
        p.x >= rect.0
            && p.y >= rect.1
            && p.x < rect.0 + rect.2 as i32
            && p.y < rect.1 + rect.3 as i32
    }

    /// ¿La casilla es un corredor de Río Helado de El Horror Congelado?
    fn river_ice_at(&self, x: i32, y: i32) -> bool {
        self.map.room_tile_at_cell(x, y).is_some_and(|rt| {
            matches!(
                rt.image.as_str(),
                "Flooded_corridor_1x2"
                    | "Flooded_corridor_1x3"
                    | "Flooded_corridor_1x4"
                    | "Flooded_corridor_1x5"
                    | "River_ice"
            )
        })
    }

    /// ¿El movimiento entra en una habitación/tile distinto del de salida?
    /// Se comparan los IDs lógicos de sala además de la ficha visual, porque
    /// una ficha grande puede estar dividida en varias habitaciones.
    fn enters_room_tile(&self, from: crate::entity::Position, to: crate::entity::Position) -> bool {
        let Some(to_rt) = self.map.room_tile_at_cell(to.x, to.y) else {
            return false;
        };
        if self.map.room_id_at(from.x, from.y) != self.map.room_id_at(to.x, to.y) {
            return true;
        }
        self.map
            .room_tile_at_cell(from.x, from.y)
            .is_none_or(|from_rt| from_rt.room != to_rt.room)
    }

    /// Tirada de la Cornisa de Hielo (M4-E): calavera/escudo blanco = sigue;
    /// escudo negro = 1 PC y segunda tirada: otro negro = desaparece; si no,
    /// vuelve a la casilla anterior y termina el turno. Devuelve `true` si el
    /// turno del Héroe debe terminar.
    fn resolve_ice_crevasse(
        &mut self,
        hero: EntityId,
        fallback: crate::entity::Position,
        name: &str,
        dice: &mut dyn Dice,
        events: &mut Vec<Event>,
    ) -> bool {
        let first = dice.face();
        if !first.is_black() {
            return false;
        }
        if let Some(entity) = self.entity_mut(hero) {
            entity.take_cold_damage(1);
        }
        events.push(Event::Info(format!(
            "{name} comienza a caer en la grieta ({}): pierde 1 PC. Tira de nuevo.",
            first.glyph()
        )));
        let second = dice.face();
        if second.is_black() {
            if let Some(entity) = self.entity_mut(hero) {
                entity.vitality.body = 0;
                entity.trapped_forever = true;
            }
            events.push(Event::Info(format!(
                "{name} saca otro Escudo Negro ({}) y se precipita en la grieta: desaparece para siempre.",
                second.glyph()
            )));
        } else {
            if let Some(entity) = self.entity_mut(hero) {
                entity.position = fallback;
            }
            events.push(Event::Info(format!(
                "{name} se agarra al borde ({}), vuelve a ({},{}) y termina su turno.",
                second.glyph(),
                fallback.x,
                fallback.y
            )));
        }
        true
    }

    /// Reglas de las fichas de hielo de El Horror Congelado al pisar una
    /// casilla: resbaladizo, cornisa, Sala del Cetro, Bóveda y Río Helado.
    fn apply_ice_terrain(
        &mut self,
        hero: EntityId,
        from: crate::entity::Position,
        to: crate::entity::Position,
        turn: &mut HeroTurnState,
        dice: &mut dyn Dice,
        events: &mut Vec<Event>,
    ) {
        if self.is_ice_bridge(to.x, to.y) {
            return;
        }
        let Some((image, room, kind, rotation, rect)) =
            self.map.room_tile_at_cell(to.x, to.y).map(|rt| {
                (
                    rt.image.clone(),
                    rt.room,
                    rt.kind,
                    rt.rotation,
                    (rt.x, rt.y, rt.w, rt.h),
                )
            })
        else {
            return;
        };
        let name = self
            .entity(hero)
            .map(|e| e.name().to_string())
            .unwrap_or_default();
        if kind == RoomTileKind::IceSlide {
            let (dx, dy) = Self::ice_slide_direction(rotation).delta();
            let mut dest = to;
            loop {
                let next = dest.offset(dx, dy);
                if !Self::ice_slide_contains(rect, next) {
                    break;
                }
                if !self.map.is_walkable(next.x, next.y)
                    || self.blocking_furniture_at(next.x, next.y).is_some()
                {
                    break;
                }
                if let Some(occ) = self.entity_at(next.x, next.y) {
                    // Más de un Héroe puede ocupar la casilla de salida; un
                    // Monstruo no puede estar en el Tobogán.
                    let further = next.offset(dx, dy);
                    if !Self::ice_slide_contains(rect, further) && occ.is_hero() && occ.id != hero {
                        dest = next;
                    }
                    break;
                }
                dest = next;
            }
            if dest != to {
                if let Some(entity) = self.entity_mut(hero) {
                    entity.position = dest;
                    if !entity.passed_squares.contains(&dest) {
                        entity.passed_squares.push(dest);
                    }
                }
                events.push(Event::Moved {
                    hero,
                    name: name.clone(),
                    from: to,
                    to: dest,
                    remaining: turn.movement_remaining,
                });
                events.push(Event::Info(format!(
                    "{name} se desliza por el Tobogán de Hielo hasta ({},{}) y su turno termina.",
                    dest.x, dest.y
                )));
            } else {
                events.push(Event::Info(format!(
                    "{name} pisa el Tobogán de Hielo (salida en ({},{}) bloqueada): su turno termina.",
                    dest.x, dest.y
                )));
            }
            let face = dice.face();
            if face.is_white() {
                if let Some(entity) = self.entity_mut(hero) {
                    entity.take_cold_damage(1);
                }
                events.push(Event::Info(format!(
                    "El Tobogán de Hielo golpea a {name} ({}): pierde 1 PC.",
                    face.glyph()
                )));
            }
            turn.movement_remaining = 0;
            turn.end_turn();
            return;
        }
        let protected = self.entity(hero).is_some_and(|e| e.protects_from_cold());
        let entered = self.enters_room_tile(from, to);
        match image.as_str() {
            // Hielo Resbaladizo: escudo blanco = cae y termina el turno;
            // cualquier otro resultado permite seguir. Raquetas lo anulan.
            "Ice_room_2x3" | "Ice_room_2_2x3" | "Ice_room_1x2" => {
                let raquetas = self.entity(hero).is_some_and(|e| e.ignores_slippery_ice());
                if !raquetas {
                    let face = dice.face();
                    if face.is_white() {
                        if let Some(entity) = self.entity_mut(hero) {
                            entity.ice_fallen = true;
                        }
                        turn.movement_remaining = 0;
                        turn.end_turn();
                        events.push(Event::Info(format!(
                            "{name} resbala en el Hielo Resbaladizo ({}): cae y su turno termina; no podrá actuar ni defenderse hasta su siguiente turno.",
                            face.glyph()
                        )));
                    }
                }
            }
            // Cornisa de Hielo: tirada al entrar en la habitación desde fuera.
            "Ice_ledge_room" if entered => {
                let ended = self.resolve_ice_crevasse(hero, from, &name, dice, events);
                if ended {
                    turn.movement_remaining = 0;
                    turn.end_turn();
                }
            }
            // Sala del Cetro: solo se tira al entrar en ella.
            "Scepter_room" if entered => {
                let face = dice.face();
                if !face.is_black() {
                    turn.movement_remaining = 0;
                    turn.end_turn();
                    events.push(Event::Info(format!(
                        "{name} no supera la prueba de la Sala del Cetro ({}): su turno termina.",
                        face.glyph()
                    )));
                }
            }
            // Bóveda de Hielo: al entrar en ella, 1 dado; calavera = 1 PC.
            "Ice_vault" if entered => {
                events.extend(self.ice_vault_roll(hero, room, &name, dice));
            }
            // Río Helado: cada casilla cuesta 2 de movimiento (ya cobrado en
            // move_step) y al entrar se tira 1 dado: escudo blanco = 1 PC.
            "Flooded_corridor_1x2"
            | "Flooded_corridor_1x3"
            | "Flooded_corridor_1x4"
            | "Flooded_corridor_1x5"
            | "River_ice"
                if !protected =>
            {
                let face = dice.face();
                if face.is_white() {
                    if let Some(entity) = self.entity_mut(hero) {
                        entity.take_cold_damage(1);
                    }
                    events.push(Event::Info(format!(
                        "{name} pisa el Río Helado ({}): pierde 1 PC por el frío.",
                        face.glyph()
                    )));
                }
            }
            _ => {}
        }
    }

    /// Tirada de frío de la Bóveda de Hielo (al entrar o al empezar turno).
    fn ice_vault_roll(
        &mut self,
        hero: EntityId,
        _room: u32,
        name: &str,
        dice: &mut dyn Dice,
    ) -> Vec<Event> {
        if self.entity(hero).is_some_and(|e| e.protects_from_cold()) {
            return Vec::new();
        }
        let face = dice.face();
        if !face.is_skull() {
            return Vec::new();
        }
        if let Some(entity) = self.entity_mut(hero) {
            entity.take_cold_damage(1);
        }
        vec![Event::Info(format!(
            "{name} siente el frío de la Bóveda de Hielo ({}): pierde 1 PC.",
            face.glyph()
        ))]
    }

    /// Reglas de terreno al comienzo del turno de un Héroe: frío de la
    /// Bóveda de Hielo y comprobación de la Cornisa de Hielo. Devuelve los
    /// eventos y si el turno debe terminar.
    pub fn start_hero_terrain(
        &mut self,
        hero: EntityId,
        dice: &mut dyn Dice,
    ) -> (Vec<Event>, bool) {
        let Some(pos) = self.entity(hero).map(|e| e.position) else {
            return (Vec::new(), false);
        };
        let Some((image, room)) = self
            .map
            .room_tile_at_cell(pos.x, pos.y)
            .map(|rt| (rt.image.clone(), rt.room))
        else {
            return (Vec::new(), false);
        };
        let name = self
            .entity(hero)
            .map(|e| e.name().to_string())
            .unwrap_or_default();
        match image.as_str() {
            "Ice_vault" => (self.ice_vault_roll(hero, room, &name, dice), false),
            "Ice_ledge_room" => {
                let mut events = Vec::new();
                let ended = self.resolve_ice_crevasse(hero, pos, &name, dice, &mut events);
                (events, ended)
            }
            _ => (Vec::new(), false),
        }
    }

    /// Tras dar un paso saliendo de los escombros, el turno termina.
    fn finish_must_leave_step(
        &self,
        hero: EntityId,
        turn: &mut HeroTurnState,
        events: &mut Vec<Event>,
    ) {
        if turn.must_leave {
            turn.must_leave = false;
            turn.end_turn();
            if let Some(entity) = self.entity(hero) {
                events.push(Event::Info(format!(
                    "{} sale de los escombros. Turno terminado.",
                    entity.name()
                )));
            }
        }
    }

    /// Varios pasos seguidos; se detiene al bloquearse, activar una trampa o
    /// terminar el turno. Abrir una puerta no consume el paso.
    pub fn move_steps(
        &mut self,
        hero: EntityId,
        dir: crate::game::Direction,
        steps: u8,
        turn: &mut HeroTurnState,
        dice: &mut dyn Dice,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        let mut remaining_steps = steps;
        let mut attempts = 0;
        while remaining_steps > 0 && attempts < steps.saturating_add(4) {
            attempts += 1;
            let before = turn.movement_remaining;
            let pos_before = self.entity(hero).map(|e| e.position);
            let step_events = self.move_step(hero, dir, turn, dice);
            let blocked = step_events
                .iter()
                .any(|e| matches!(e, Event::Blocked { .. }));
            let opened_door = step_events
                .iter()
                .any(|e| matches!(e, Event::DoorOpened { .. }));
            let crossed_door = step_events.iter().any(|e| {
                if let Event::Moved { from, to, .. } = e {
                    self.map.door_between(from.x, from.y, to.x, to.y).is_some()
                } else {
                    false
                }
            });
            let evaded_trap = step_events
                .iter()
                .any(|e| matches!(e, Event::TrapTriggered { dodged: true, .. }));
            events.extend(step_events);
            // Solo detiene el movimiento múltiple la evasión que deja al
            // héroe en la casilla anterior (Exploradora/Amazona). Otras
            // trampas esquivadas (lanza, enredadera...) sí dejan avanzar.
            let stayed_after_evade =
                evaded_trap && self.entity(hero).map(|e| e.position) == pos_before;
            if crossed_door || stayed_after_evade {
                break;
            }
            if blocked {
                break;
            }
            if turn.turn_over {
                break;
            }
            if opened_door && turn.movement_remaining == before {
                continue;
            }
            if before > turn.movement_remaining {
                remaining_steps = remaining_steps.saturating_sub(1);
            }
            if !turn.can_move() {
                break;
            }
        }
        events
    }

    /// Salto sobre una trampa de foso (o cualquier trampa descubierta).
    pub fn jump(
        &mut self,
        hero: EntityId,
        dir: crate::game::Direction,
        turn: &mut HeroTurnState,
        dice: &mut dyn Dice,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(actor) = self.entity(hero) else {
            return events;
        };
        if actor.tangled {
            events.push(Event::Blocked {
                hero,
                name: actor.name().to_string(),
                reason: "Estás atrapado por enredaderas: destruye las enredaderas para moverte."
                    .into(),
            });
            return events;
        }
        if actor.trapped_forever {
            events.push(Event::Blocked {
                hero,
                name: actor.name().to_string(),
                reason: "Has quedado atrapado para siempre en la roca sólida.".into(),
            });
            return events;
        }
        if !turn.can_move() {
            events.push(Event::Blocked {
                hero,
                name: actor.name().to_string(),
                reason: "No te queda movimiento.".into(),
            });
            return events;
        }
        if turn.must_leave {
            events.push(Event::Blocked {
                hero,
                name: actor.name().to_string(),
                reason: "Estás entre escombros: sal a una casilla libre.".into(),
            });
            return events;
        }
        if turn.movement_remaining < 2 {
            events.push(Event::Blocked {
                hero,
                name: actor.name().to_string(),
                reason: "Necesitas al menos 2 casillas de movimiento para saltar.".into(),
            });
            return events;
        }
        let name = actor.name().to_string();
        let from = actor.position;
        let (dx, dy) = dir.delta();
        let trap_pos = from.offset(dx, dy);
        let landing = from.offset(dx * 2, dy * 2);

        let trap = match self.map.tile_at(trap_pos.x, trap_pos.y) {
            Some(Tile::Pit {
                discovered: true,
                active: true,
                ..
            }) => Some(TrapType::Pit),
            Some(Tile::Trap {
                kind,
                discovered: true,
                active: true,
                ..
            }) => Some(*kind),
            _ => None,
        };
        let Some(kind) = trap else {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "No hay una trampa descubierta que saltar ahí.".into(),
            });
            return events;
        };

        if !self.map.in_bounds(landing.x, landing.y)
            || !self.map.is_walkable(landing.x, landing.y)
            || self.is_tile_occupied(landing.x, landing.y, Some(hero))
            || self.is_solid_ice(landing.x, landing.y)
            || matches!(
                self.map.tile_at(landing.x, landing.y),
                Some(Tile::Trap { active: true, .. }) | Some(Tile::Pit { active: true, .. })
            )
            || self
                .map
                .edge_blocked(from.x, from.y, trap_pos.x, trap_pos.y)
            || self
                .map
                .edge_blocked(trap_pos.x, trap_pos.y, landing.x, landing.y)
        {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "No puedes aterrizar al otro lado.".into(),
            });
            return events;
        }

        let dragon_flight = self.entity(hero).is_some_and(|e| {
            e.is_hero()
                && e.identity.class == "Monk"
                && e.monk_style_available(crate::entity::shared::spell::MonkStyle::Air)
        });
        let dexterity_jump =
            kind == TrapType::Pit && self.entity(hero).is_some_and(|e| e.dexterity_ready);
        let boots_jump = self.entity(hero).is_some_and(|e| {
            e.is_hero() && e.artifacts.iter().any(|a| a == "botas_conejos") && !e.rabbit_boots_used
        });
        if boots_jump && let Some(entity) = self.entity_mut(hero) {
            entity.rabbit_boots_used = true;
        }
        let entry = if dexterity_jump {
            if let Some(entity) = self.entity_mut(hero) {
                entity.dexterity_ready = false;
            }
            crate::dice::DiceFace::WhiteShield
        } else if dragon_flight {
            if let Some(entity) = self.entity_mut(hero) {
                entity.use_monk_style(crate::entity::shared::spell::MonkStyle::Air);
            }
            crate::dice::DiceFace::WhiteShield
        } else {
            dice.face()
        };
        let failed = if boots_jump {
            entry.is_black()
        } else {
            entry.is_skull()
        };
        if dexterity_jump {
            events.push(Event::Info(
                "¡Poción de Destreza! Saltas el foso con éxito automático.".into(),
            ));
        } else if dragon_flight {
            events.push(Event::Info(
                "¡Dragón Volador! Saltas la trampa con éxito automático (Estilo de Aire agotado)."
                    .into(),
            ));
        } else if boots_jump {
            events.push(Event::Info(
                "¡Botas de Conejo! Solo fallas el salto con un Escudo Negro.".into(),
            ));
        }
        events.push(Event::JumpRoll {
            hero,
            name: name.clone(),
            faces: vec![entry],
            success: !failed,
        });
        // Dados adicionales de la trampa (hacha, bloque...); la tirada de
        // salto va aparte en `JumpRoll`.
        let mut jump_faces = Vec::new();
        if failed {
            // Falla el salto: activa la trampa y termina el turno en ella.
            // Al activarse queda identificada.
            if let Some(Tile::Trap { identified, .. }) =
                self.map.tile_at_mut(trap_pos.x, trap_pos.y)
            {
                *identified = true;
            }
            if let Some(Tile::Pit { identified, .. }) = self.map.tile_at_mut(trap_pos.x, trap_pos.y)
            {
                *identified = true;
            }
            let trap_is_pit = matches!(
                self.map.tile_at(trap_pos.x, trap_pos.y),
                Some(Tile::Pit { .. })
                    | Some(Tile::Trap {
                        kind: TrapType::Acid,
                        ..
                    })
            );
            if let Some(entity) = self.entity_mut(hero) {
                entity.position = trap_pos;
                entity.in_pit = trap_is_pit;
            }
            let damage = match kind {
                TrapType::Vine => {
                    if let Some(entity) = self.entity_mut(hero) {
                        entity.in_pit = false;
                        entity.take_damage(1);
                        entity.tangled = true;
                    }
                    1
                }
                TrapType::Spear => {
                    let is_pit = matches!(
                        self.map.tile_at(trap_pos.x, trap_pos.y),
                        Some(Tile::Pit { .. })
                    );
                    if is_pit {
                        if let Some(entity) = self.entity_mut(hero) {
                            entity.take_damage(1);
                        }
                    } else {
                        if let Some(tile) = self.map.tile_at_mut(trap_pos.x, trap_pos.y) {
                            *tile = Tile::Floor;
                        }
                        if let Some(entity) = self.entity_mut(hero) {
                            entity.take_damage(1);
                        }
                    }
                    1
                }
                TrapType::FallingBlock => {
                    let block_faces: Vec<crate::dice::DiceFace> =
                        (0..3).map(|_| dice.face()).collect();
                    let hits = block_faces.iter().filter(|f| f.is_skull()).count() as u8;
                    jump_faces.extend(block_faces);
                    if let Some(tile) = self.map.tile_at_mut(trap_pos.x, trap_pos.y) {
                        *tile = Tile::Blocked;
                    }
                    if let Some(entity) = self.entity_mut(hero) {
                        entity.take_damage(hits);
                    }
                    // Queda sobre los escombros: deberá salir a una casilla libre.
                    turn.must_leave = true;
                    hits
                }
                TrapType::SwingingAxe => {
                    let axe_faces: Vec<crate::dice::DiceFace> =
                        (0..2).map(|_| dice.face()).collect();
                    let hits = axe_faces.iter().filter(|f| f.is_skull()).count() as u8;
                    jump_faces.extend(axe_faces);
                    if let Some(tile) = self.map.tile_at_mut(trap_pos.x, trap_pos.y) {
                        *tile = Tile::Floor;
                    }
                    if let Some(entity) = self.entity_mut(hero) {
                        entity.in_pit = false;
                        entity.take_damage(hits);
                    }
                    hits
                }
                TrapType::PendulumTrigger => {
                    let (damage, mut pendulum_events) = self.activate_pendulum(trap_pos, dice);
                    events.append(&mut pendulum_events);
                    damage
                }
                TrapType::PendulumArea => 0,
                TrapType::Acid => {
                    if let Some(entity) = self.entity_mut(hero) {
                        entity.in_pit = true;
                        entity.take_damage(2);
                    }
                    2
                }
                TrapType::MovingBlock => {
                    let roll = dice.d6();
                    let helmet = self
                        .entity(hero)
                        .is_some_and(|e| e.armor_items.iter().any(|i| i == "helmet"));
                    let damage = u8::from((helmet && roll == 6) || (!helmet && roll >= 4));
                    if let Some(entity) = self.entity_mut(hero) {
                        entity.position = trap_pos;
                        entity.in_pit = false;
                        entity.take_damage(damage);
                    }
                    events.push(Event::DungeonRedRoll {
                        title: format!("{name} cae en un bloque movedizo"),
                        faces: vec![roll],
                        result: if damage > 0 {
                            "Pierde 1 PC.".into()
                        } else {
                            "Resiste.".into()
                        },
                    });
                    damage
                }
                TrapType::Pit => {
                    if let Some(entity) = self.entity_mut(hero) {
                        entity.in_pit = true;
                        entity.take_damage(1);
                    }
                    1
                }
                TrapType::Stalactite => {
                    let face = dice.face();
                    jump_faces.push(face);
                    let damage = u8::from(face.is_skull());
                    if damage > 0
                        && let Some(entity) = self.entity_mut(hero)
                    {
                        entity.take_damage(1);
                    }
                    if damage > 0
                        && let Some(tile) = self.map.tile_at_mut(trap_pos.x, trap_pos.y)
                    {
                        *tile = Tile::Floor;
                    }
                    damage
                }
                TrapType::WanderingMonster => {
                    if let Some(tile) = self.map.tile_at_mut(trap_pos.x, trap_pos.y) {
                        *tile = Tile::Floor;
                    }
                    events.extend(self.spawn_wandering_monster(hero, dice));
                    0
                }
                TrapType::Quicksand => {
                    let discarded = self.entity_mut(hero).map(discard_two_items).unwrap_or(0);
                    jump_faces.clear();
                    events.push(Event::Info(format!(
                        "Cae en las Arenas Movedizas y descarta {discarded} objeto(s)."
                    )));
                    0
                }
                TrapType::Slide => {
                    let slide = self
                        .map
                        .slide_tiles
                        .iter()
                        .find(|s| s.from_x == trap_pos.x && s.from_y == trap_pos.y)
                        .copied();
                    if let Some(slide) = slide
                        && let Some(entity) = self.entity_mut(hero)
                    {
                        entity.position = Position::new(slide.to_x, slide.to_y);
                    }
                    0
                }
            };
            turn.movement_remaining = turn.movement_remaining.saturating_sub(2);
            turn.end_turn();
            // Paso visual hasta la trampa: la UI lo anima después de mostrar
            // la tirada del salto, no antes.
            events.push(Event::Moved {
                hero,
                name: name.clone(),
                from,
                to: trap_pos,
                remaining: turn.movement_remaining,
            });
            events.push(Event::TrapTriggered {
                hero,
                name,
                pos: trap_pos,
                kind,
                damage,
                dodged: false,
                faces: jump_faces,
            });
            return events;
        }

        if let Some(entity) = self.entity_mut(hero) {
            entity.position = landing;
            entity.in_pit = false;
        }
        turn.movement_remaining = turn.movement_remaining.saturating_sub(2);
        turn.moved = true;
        events.push(Event::Moved {
            hero,
            name,
            from,
            to: landing,
            remaining: turn.movement_remaining,
        });
        events.push(Event::Info("Saltas la trampa con éxito.".into()));
        for room in self.reveal_area(landing, false) {
            events.push(Event::RoomRevealed { room });
        }
        events.extend(
            self.update_visibility()
                .into_iter()
                .map(|room| Event::RoomRevealed { room }),
        );
        events
    }

    /// Delthrak: un héroe enredado (por Agarre Trepador o Trampa de
    /// Enredadera) gasta su acción en liberarse.
    pub fn break_free(&mut self, hero: EntityId, turn: &mut HeroTurnState) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(actor) = self.entity(hero) else {
            return events;
        };
        let name = actor.name().to_string();
        if !actor.is_alive() || !actor.is_hero() {
            return events;
        }
        if !turn.can_take_action() {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "Ya has realizado tu acción.".into(),
            });
            return events;
        }
        if !actor.tangled {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "No estás atrapado por enredaderas.".into(),
            });
            return events;
        }
        let pos = actor.position;
        if let Some(entity) = self.entity_mut(hero) {
            entity.tangled = false;
        }
        let mut removed_tile = false;
        if let Some(tile) = self.map.tile_at_mut(pos.x, pos.y)
            && matches!(
                tile,
                Tile::Trap {
                    kind: TrapType::Vine,
                    active: true,
                    ..
                }
            )
        {
            *tile = Tile::Floor;
            removed_tile = true;
        }
        turn.take_action();
        events.push(Event::Info(format!(
            "{name} destruye las enredaderas y queda libre."
        )));
        if removed_tile {
            events.push(Event::TrapDisarmed {
                hero,
                name,
                pos,
                kind: TrapType::Vine,
                face: crate::dice::DiceFace::WhiteShield,
            });
        }
        events
    }

    /// Delthrak: destruir enredaderas de una casilla adyacente (o liberar a
    /// un héroe enredado en ella) con una acción.
    pub fn cut_vines(
        &mut self,
        hero: EntityId,
        dir: crate::game::Direction,
        turn: &mut HeroTurnState,
        dice: &mut dyn Dice,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(actor) = self.entity(hero) else {
            return events;
        };
        let name = actor.name().to_string();
        if !actor.is_alive() || !actor.is_hero() {
            return events;
        }
        if !turn.can_take_action() {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "Ya has realizado tu acción.".into(),
            });
            return events;
        }
        let (dx, dy) = dir.delta();
        let pos = actor.position.offset(dx, dy);
        let vine_trap = matches!(
            self.map.tile_at(pos.x, pos.y),
            Some(Tile::Trap {
                kind: TrapType::Vine,
                active: true,
                ..
            })
        );
        let trapped_hero = self
            .entities
            .iter()
            .any(|e| e.is_hero() && e.is_alive() && e.position == pos && e.tangled);
        let cocoon = self.cocoon_at(pos.x, pos.y);
        if !vine_trap && !trapped_hero && !cocoon {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "No hay enredaderas ni crisálida que destruir en esa casilla.".into(),
            });
            return events;
        }
        if self
            .map
            .edge_blocked(actor.position.x, actor.position.y, pos.x, pos.y)
        {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "Las paredes bloquean el paso a las enredaderas.".into(),
            });
            return events;
        }
        if vine_trap && let Some(tile) = self.map.tile_at_mut(pos.x, pos.y) {
            *tile = Tile::Floor;
        }
        let trapped: Vec<EntityId> = self
            .entities
            .iter()
            .filter(|e| e.is_hero() && e.is_alive() && e.position == pos && e.tangled)
            .map(|e| e.id)
            .collect();
        let target_name = trapped
            .first()
            .and_then(|id| self.entity(*id))
            .map(|e| e.name().to_string())
            .unwrap_or_default();
        for id in &trapped {
            if let Some(entity) = self.entity_mut(*id) {
                entity.tangled = false;
            }
        }
        let mut cocoon_end_turn = false;
        if cocoon
            && let Some(index) = self.map.furniture.iter().position(|f| {
                f.covers(pos.x, pos.y) && {
                    let n = f.name.to_ascii_lowercase();
                    n.contains("crisalida")
                        || n.contains("crisálida")
                        || n.contains("capullo")
                        || n.contains("cocoon")
                }
            })
        {
            let furniture = self.map.furniture.remove(index);
            events.push(Event::Info(format!("{name} destruye {}.", furniture.name)));
            let has_explicit = furniture.spawnlings_on_destroy > 0
                || furniture.gold_on_destroy > 0
                || furniture.potion_on_destroy.is_some()
                || furniture.monster_on_destroy.is_some();
            if furniture.spawnlings_on_destroy > 0 {
                let count = furniture.spawnlings_on_destroy;
                if let Some(entity) = self.entity_mut(hero) {
                    entity.spawnlings = entity.spawnlings.saturating_add(count);
                }
                events.push(Event::Info(format!(
                    "{name} recibe {count} ficha(s) de Engendro."
                )));
                cocoon_end_turn = true;
            }
            if furniture.gold_on_destroy > 0 {
                if let Some(entity) = self.entity_mut(hero) {
                    entity.gold += furniture.gold_on_destroy;
                }
                events.push(Event::GoldFound {
                    hero,
                    name: name.clone(),
                    amount: furniture.gold_on_destroy,
                    card: None,
                });
            }
            if let Some(potion_name) = furniture.potion_on_destroy.clone()
                && let Some(potion) = crate::entity::shared::potion::by_name_for(
                    &potion_name,
                    self.map.delthrak_potions,
                )
            {
                if let Some(entity) = self.entity_mut(hero) {
                    entity.potions.push(potion);
                }
                events.push(Event::PotionFound {
                    hero,
                    name: name.clone(),
                    potion: potion_name,
                });
            }
            if let Some(monster_race) = furniture.monster_on_destroy.clone() {
                let origin = self
                    .position_of(hero)
                    .unwrap_or_else(|| crate::entity::Position::new(0, 0));
                let room = self.map.room_id_at(origin.x, origin.y);
                let spot = [
                    (1, 0),
                    (-1, 0),
                    (0, 1),
                    (0, -1),
                    (1, 1),
                    (-1, 1),
                    (1, -1),
                    (-1, -1),
                ]
                .iter()
                .map(|(dx, dy)| origin.offset(*dx, *dy))
                .find(|p| {
                    self.map.in_bounds(p.x, p.y)
                        && self.map.is_walkable(p.x, p.y)
                        && !self.is_tile_occupied(p.x, p.y, None)
                });
                if let Some(spot) = spot {
                    let mut monster =
                        crate::entity::enemy::new_enemy(&monster_race, "Minion", None, spot, room);
                    monster.active = true;
                    let monster_id = self.add_entity(monster);
                    events.extend(self.act_enemy(monster_id, dice));
                }
            }
            if furniture.end_turn_on_destroy {
                cocoon_end_turn = true;
            }
            if !has_explicit {
                let room = self.map.room_id_at(pos.x, pos.y);
                self.claim_next_special_for_hero(hero, room, &mut events);
            }
        }
        turn.take_action();
        if cocoon_end_turn {
            turn.end_turn();
        }
        if !cocoon || !target_name.is_empty() || vine_trap {
            events.push(Event::Info(if target_name.is_empty() {
                format!("{name} destruye las enredaderas.")
            } else {
                format!("{name} destruye las enredaderas y libera a {target_name}.")
            }));
        }
        if vine_trap {
            events.push(Event::TrapDisarmed {
                hero,
                name,
                pos,
                kind: TrapType::Vine,
                face: crate::dice::DiceFace::WhiteShield,
            });
        }
        events
    }

    /// Entrega el siguiente tesoro especial pendiente de la sala (si lo hay).
    fn claim_next_special_for_hero(&mut self, hero: EntityId, room: u32, events: &mut Vec<Event>) {
        let pending = {
            let claimed = &self.claimed_special_idx;
            self.map
                .special_treasures
                .iter()
                .enumerate()
                .find(|(i, s)| s.room == room && !claimed.contains(i))
                .map(|(i, s)| (i, s.clone()))
        };
        let Some((idx, special)) = pending else {
            return;
        };
        if special.label.to_lowercase().contains("llave") {
            self.grant_key(Some(hero), &special.label);
        }
        self.claimed_special_idx.insert(idx);
        self.claimed_special.insert(room);
        if special.gold > 0
            && let Some(entity) = self.entity_mut(hero)
        {
            entity.gold += special.gold;
        }
        if let Some(potion) = special.potion.clone()
            && let Some(p) =
                crate::entity::shared::potion::by_name_for(&potion, self.map.delthrak_potions)
            && let Some(entity) = self.entity_mut(hero)
        {
            entity.potions.push(p);
        }
        if let Some(weapon_name) = special.weapon.clone()
            && let Some(weapon) = crate::entity::shared::weapon::by_name(&weapon_name)
            && let Some(entity) = self.entity_mut(hero)
        {
            entity.weapon = Some(weapon.clone());
            entity.combat.attack = weapon.attack_dice;
            entity.weapons.push(weapon);
        }
        if let Some(armor_id) = special.armor.clone()
            && let Some(entity) = self.entity_mut(hero)
            && !entity.has_armor_piece(&armor_id)
        {
            entity.armor_items.push(armor_id.clone());
            entity.apply_item_body_bonus(&armor_id, true);
        }
        if let Some(artifact) = special.artifact.clone()
            && let Some(entity) = self.entity_mut(hero)
            && !entity.artifacts.contains(&artifact)
        {
            entity.artifacts.push(artifact.clone());
            if artifact == "anillo_fuego" {
                entity.fire_ring_uses = 2;
            }
            if artifact == "capa_elfica_paso" {
                entity.capa_elfica_uses = 3;
            }
            if artifact == "esfera_celestial" {
                entity.esfera_celestial_uses = 4;
            }
            if artifact == "baculo_ancestral" {
                entity.baculo_ancestral_uses = 5;
            }
            if artifact == "vial_unguento" {
                entity.vial_unguento_charges = 2;
            }
            entity.apply_item_body_bonus(&artifact, true);
        }
        if let Some(equipment) = special.equipment.clone()
            && let Some(entity) = self.entity_mut(hero)
        {
            crate::game::shop::give_special_equipment(entity, &equipment, special.equipment_count);
        }
        if let Some(reagent_id) = special.reagent.clone()
            && let Some(entity) = self.entity_mut(hero)
        {
            entity.reagents.push(reagent_id);
        }
        if special.random_potion
            && let Some(potion) = self.alchemy_deck.draw()
            && let Some(entity) = self.entity_mut(hero)
        {
            entity.potions.push(potion);
        }
        if let Some(scroll) = special.scroll.clone()
            && let Some(entity) = self.entity_mut(hero)
        {
            entity.scrolls.push(scroll);
        }
        if special.gold > 0 {
            events.push(Event::GoldFound {
                hero,
                name: self
                    .entity(hero)
                    .map(|e| e.name().to_string())
                    .unwrap_or_default(),
                amount: special.gold,
                card: None,
            });
        }
    }

    /// Delthrak: beber del Estanque Sagrado (M11) con una acción adyacente.
    pub fn drink_pool(
        &mut self,
        hero: EntityId,
        turn: &mut HeroTurnState,
        dice: &mut dyn Dice,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(actor) = self.entity(hero) else {
            return events;
        };
        let name = actor.name().to_string();
        if !actor.is_alive() || !actor.is_hero() {
            return events;
        }
        if !turn.can_take_action() {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "Ya has realizado tu acción.".into(),
            });
            return events;
        }
        if !self.hero_adjacent_to_sacred_pool(hero) {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "Debes estar adyacente al Estanque Sagrado para beber.".into(),
            });
            return events;
        }
        let guardians_alive = self.entities.iter().any(|e| {
            e.is_enemy()
                && e.is_alive()
                && e.identity
                    .name
                    .to_lowercase()
                    .contains("guardián del estanque")
        });
        if guardians_alive {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "Los Guardianes del Estanque aún custodian el agua.".into(),
            });
            return events;
        }
        let already = self.entity(hero).is_some_and(|e| e.pool_used);
        if already {
            let (rev_mind, rev_body) = self
                .entity(hero)
                .map(|e| (e.pool_bonus_mind, e.pool_bonus_body))
                .unwrap_or((false, false));
            if let Some(entity) = self.entity_mut(hero) {
                if rev_mind {
                    entity.vitality.max_mind = entity.vitality.max_mind.saturating_sub(1).max(1);
                    entity.vitality.mind = entity.vitality.mind.min(entity.vitality.max_mind);
                    entity.pool_bonus_mind = false;
                }
                if rev_body {
                    entity.vitality.max_body = entity.vitality.max_body.saturating_sub(1).max(1);
                    entity.vitality.body = entity.vitality.body.min(entity.vitality.max_body);
                    entity.pool_bonus_body = false;
                }
                entity.take_damage(3);
            }
            turn.take_action();
            events.push(Event::HazardDrawn {
                hero,
                name,
                hazard: "Beber de nuevo del Estanque Sagrado".into(),
                damage: 3,
                card: None,
            });
            events.push(Event::Info(
                "Las bendiciones anteriores se revierten y pierdes 3 PC.".into(),
            ));
            return events;
        }
        let roll = dice.d6();
        if let Some(entity) = self.entity_mut(hero) {
            entity.pool_used = true;
            match roll {
                1..=4 => {
                    entity.vitality.body = entity.vitality.max_body;
                }
                5 => {
                    entity.vitality.max_mind = entity.vitality.max_mind.saturating_add(1);
                    entity.vitality.mind = entity.vitality.mind.saturating_add(1);
                    entity.pool_bonus_mind = true;
                }
                _ => {
                    entity.vitality.max_body = entity.vitality.max_body.saturating_add(1);
                    entity.vitality.body = entity.vitality.body.saturating_add(1);
                    entity.pool_bonus_body = true;
                }
            }
        }
        turn.take_action();
        let text = match roll {
            1..=4 => "recupera todos sus Puntos Corporales".to_string(),
            5 => "aumenta en 1 su máximo de Puntos Mentales".to_string(),
            _ => "aumenta en 1 su máximo de Puntos Corporales".to_string(),
        };
        events.push(Event::Info(format!(
            "{name} bebe del Estanque Sagrado (dado rojo {roll}): {text}."
        )));
        events
    }

    /// Delthrak: buscar tesoro en una sala con Estanque de Agua optando por
    /// recuperar 1 PC en lugar de robar carta.
    /// ¿Dos entidades están en la misma habitación o en el mismo tramo de pasillo?
    pub fn same_room_or_corridor_section(&self, a: EntityId, b: EntityId) -> bool {
        let (Some(pa), Some(pb)) = (self.position_of(a), self.position_of(b)) else {
            return false;
        };
        let ra = self.map.room_id_at(pa.x, pa.y);
        let rb = self.map.room_id_at(pb.x, pb.y);
        if ra > 0 || rb > 0 {
            ra > 0 && ra == rb
        } else {
            self.search_area(pa, 0).contains(&(pb.x, pb.y))
        }
    }

    /// Alas Oscuras (Bruja): al sufrir daño en el turno de un Monstruo,
    /// anula ese daño y deja pendiente el teletransporte a una casilla visible.
    /// Devuelve `true` si la reacción se ha activado.
    pub fn try_dark_wings_reaction(&mut self, hero: EntityId, damage: u8) -> bool {
        if damage == 0 {
            return false;
        }
        let can = self.entity(hero).is_some_and(|e| {
            e.is_hero()
                && e.is_alive()
                && crate::entity::hero::normalize_class(&e.identity.class) == "Warlock"
                && e.has_unused_spell_effect(crate::entity::shared::spell::SpellEffect::DarkWings)
        });
        if !can {
            return false;
        }
        if let Some(entity) = self.entity_mut(hero)
            && let Some(i) = entity.spells.iter().enumerate().find_map(|(i, sp)| {
                (sp.effect == crate::entity::shared::spell::SpellEffect::DarkWings
                    && !entity.spell_used.get(i).copied().unwrap_or(true))
                .then_some(i)
            })
            && let Some(used) = entity.spell_used.get_mut(i)
        {
            *used = true;
        }
        if let Some(entity) = self.entity_mut(hero) {
            entity.dark_wings_teleport_pending = true;
            entity.dark_wings = false;
        }
        true
    }

    /// El Héroe cancela voluntariamente Desaparecer.
    pub fn cancel_vanish(&mut self, hero: EntityId) -> Vec<Event> {
        let Some(actor) = self.entity(hero) else {
            return Vec::new();
        };
        if !actor.is_hero() || !actor.is_alive() || !actor.vanish_active {
            return Vec::new();
        }
        let name = actor.name().to_string();
        if let Some(entity) = self.entity_mut(hero) {
            entity.vanish_active = false;
            entity.fog = false;
        }
        vec![Event::Info(format!(
            "{name} cancela Desaparecer y vuelve a ser visible."
        ))]
    }

    /// Resuelve el teletransporte de Alas Oscuras tras anular el daño.
    pub fn resolve_dark_wings_teleports(&mut self) -> Vec<Event> {
        let ids: Vec<EntityId> = self
            .entities
            .iter()
            .filter(|e| e.is_hero() && e.is_alive() && e.dark_wings_teleport_pending)
            .map(|e| e.id)
            .collect();
        let mut events = Vec::new();
        for id in ids {
            let Some(from) = self.position_of(id) else {
                continue;
            };
            if let Some(e) = self.entity_mut(id) {
                e.dark_wings_teleport_pending = false;
                e.dark_wings = false;
            }
            let enemies: Vec<Position> = self
                .living_enemies()
                .into_iter()
                .filter_map(|e| self.position_of(e))
                .collect();
            let mut best: Option<(Position, i32)> = None;
            for y in 0..self.map.height as i32 {
                for x in 0..self.map.width as i32 {
                    let pos = Position::new(x, y);
                    if pos == from
                        || !self.map.is_visible(x, y)
                        || !self.map.is_walkable(x, y)
                        || self.blocking_furniture_at(x, y).is_some()
                        || self
                            .entities
                            .iter()
                            .any(|e| e.is_alive() && e.id != id && e.position == pos)
                    {
                        continue;
                    }
                    let safety = enemies
                        .iter()
                        .map(|e| pos.manhattan(e))
                        .min()
                        .unwrap_or(999);
                    if best.is_none_or(|(_, bes)| safety > bes) {
                        best = Some((pos, safety));
                    }
                }
            }
            let name = self
                .entity(id)
                .map(|e| e.name().to_string())
                .unwrap_or_default();
            if let Some((to, _)) = best {
                if let Some(e) = self.entity_mut(id) {
                    e.position = to;
                }
                events.push(Event::Info(format!(
                    "¡Alas Oscuras! {name} anula el daño y vuela hasta ({},{}).",
                    to.x, to.y
                )));
            } else {
                events.push(Event::Info(format!(
                    "¡Alas Oscuras! {name} anula el daño, pero no hay casilla libre visible."
                )));
            }
        }
        if !events.is_empty() {
            events.extend(
                self.update_visibility()
                    .into_iter()
                    .map(|room| Event::RoomRevealed { room }),
            );
        }
        events
    }

    /// Retira Justicia/Rectitud de Sigmar si el sacerdote ya no ve enemigos o
    /// el Héroe salió de su habitación/pasillo.
    pub fn refresh_sigmar_buffs(&mut self) {
        let ids: Vec<EntityId> = self
            .entities
            .iter()
            .filter(|e| e.is_hero() && (e.sigmar_attack || e.sigmar_defense))
            .map(|e| e.id)
            .collect();
        for id in ids {
            let (ca, cd) = match self.entity(id) {
                Some(e) => (e.sigmar_attack_caster, e.sigmar_defense_caster),
                None => continue,
            };
            let check = |caster: Option<EntityId>| -> bool {
                let Some(cid) = caster else { return false };
                self.entity(cid)
                    .is_some_and(|c| c.is_alive() && c.is_hero())
                    && !self.visible_enemies(cid).is_empty()
                    && self.same_room_or_corridor_section(cid, id)
            };
            let atk_ok = check(ca);
            let def_ok = check(cd);
            if let Some(e) = self.entity_mut(id) {
                if !atk_ok {
                    e.sigmar_attack = false;
                    e.sigmar_attack_caster = None;
                }
                if !def_ok {
                    e.sigmar_defense = false;
                    e.sigmar_defense_caster = None;
                }
            }
        }
    }

    /// Frenar termina si el lanzador muere o el Monstruo sale de su Línea de Visión.
    pub fn expire_slows(&mut self) {
        let expired: Vec<EntityId> = self
            .entities
            .iter()
            .filter_map(|e| {
                let caster = e.slowed_by?;
                let keep =
                    self.entity(caster).is_some_and(|c| c.is_alive()) && self.can_see(caster, e.id);
                (!keep).then_some(e.id)
            })
            .collect();
        for id in expired {
            if let Some(entity) = self.entity_mut(id) {
                entity.slowed_by = None;
                entity.modifiers.retain(|m| m.label != "Frenar");
            }
        }
    }

    pub fn search_treasure_pool(&mut self, hero: EntityId, turn: &mut HeroTurnState) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(actor) = self.entity(hero) else {
            return events;
        };
        let name = actor.name().to_string();
        let origin = actor.position;
        let in_pit = actor.in_pit;
        if !actor.is_alive() || !actor.is_hero() {
            return events;
        }
        if actor.vanish_active {
            events.push(Event::SearchResult(
                "Desaparecer: solo puedes moverte y abrir puertas.".into(),
            ));
            return events;
        }
        if !turn.can_take_search_action() {
            events.push(Event::SearchResult(
                "Ya has realizado tu acción este turno.".into(),
            ));
            return events;
        }
        let room = self.map.room_id_at(origin.x, origin.y);
        if room == 0 && !in_pit {
            events.push(Event::SearchResult(
                "Solo se buscan tesoros en habitaciones.".into(),
            ));
            return events;
        }
        if !self.room_has_pool(room) {
            events.push(Event::SearchResult(
                "Esta habitación no tiene un Estanque de Agua.".into(),
            ));
            return events;
        }
        let enemies_in_room = self.entities.iter().any(|e| {
            e.is_enemy()
                && e.is_alive()
                && !e.dormant
                && self.map.room_id_at(e.position.x, e.position.y) == room
        });
        if enemies_in_room && !in_pit {
            events.push(Event::SearchResult(
                "No puedes buscar tesoros con monstruos en la habitación.".into(),
            ));
            return events;
        }
        let key = self.search_key(hero);
        if !self.searched_treasure.insert(key) {
            events.push(Event::SearchResult(
                "Ya has buscado tesoro en esta habitación.".into(),
            ));
            return events;
        }
        events.extend(self.fire_effects(
            crate::map::EffectTrigger::SearchTreasure,
            EffectContext {
                hero: Some(hero),
                room: Some(room),
                ..Default::default()
            },
        ));
        if let Some(entity) = self.entity_mut(hero) {
            entity.heal(1);
        }
        turn.take_search_action();
        events.push(Event::SearchResult(format!(
            "{name} se refresca en el estanque y recupera 1 PC."
        )));
        events
    }

    /// Desactivar una trampa descubierta: el héroe se mueve a la casilla y tira.
    pub fn disarm(
        &mut self,
        hero: EntityId,
        dir: crate::game::Direction,
        turn: &mut HeroTurnState,
        dice: &mut dyn Dice,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(actor) = self.entity(hero) else {
            return events;
        };
        if actor.vanish_active {
            events.push(Event::Blocked {
                hero,
                name: actor.name().to_string(),
                reason: "Desaparecer: solo puedes moverte y abrir puertas.".into(),
            });
            return events;
        }
        if !turn.can_take_action() {
            events.push(Event::Blocked {
                hero,
                name: actor.name().to_string(),
                reason: "Ya has realizado tu acción.".into(),
            });
            return events;
        }
        if let Some(blocked) = self.sharing_blocked(hero) {
            events.push(blocked);
            return events;
        }
        if !turn.can_move() && turn.movement_remaining == 0 {
            events.push(Event::Blocked {
                hero,
                name: actor.name().to_string(),
                reason: "Necesitas moverte a la casilla de la trampa.".into(),
            });
            return events;
        }
        let name = actor.name().to_string();
        let can_always = actor.identity.can_always_disarm;
        let has_tools = actor.has_tools;
        let trap_expert = actor.identity.race.eq_ignore_ascii_case("Dwarf")
            || actor.identity.class.eq_ignore_ascii_case("Dwarf");
        let from = actor.position;
        let (dx, dy) = dir.delta();
        let pos = from.offset(dx, dy);

        // Trampa de mueble: no se puede entrar en el mueble; se desactiva
        // desde la casilla adyacente sin moverse.
        if let Some((furniture_index, trap)) = self.furniture_trap_at(pos.x, pos.y) {
            if !trap.discovered {
                events.push(Event::Blocked {
                    hero,
                    name,
                    reason: "Ahí no ves ninguna trampa.".into(),
                });
                return events;
            }
            if !can_always && !has_tools {
                events.push(Event::Blocked {
                    hero,
                    name,
                    reason: "Necesitas un Conjunto de Herramientas para desactivar trampas.".into(),
                });
                return events;
            }
            let trap_name = trap.name.clone();
            let face = dice.face();
            let success = if can_always && trap_expert {
                !face.is_black()
            } else {
                !face.is_skull()
            };
            if success {
                if let Some(furniture) = self.map.furniture.get_mut(furniture_index)
                    && let Some(trap) = furniture.trap.as_mut()
                {
                    trap.active = false;
                }
                turn.take_action();
                events.push(Event::SearchResult(format!(
                    "{name} desactiva la trampa del mueble ({trap_name})."
                )));
            } else {
                let damage = trap.damage;
                if let Some(furniture) = self.map.furniture.get_mut(furniture_index)
                    && let Some(trap) = furniture.trap.as_mut()
                {
                    trap.active = false; // al fallar se dispara y se gasta
                }
                if let Some(entity) = self.entity_mut(hero) {
                    entity.take_damage(damage);
                }
                turn.take_action();
                turn.end_turn();
                events.push(Event::HazardDrawn {
                    hero,
                    name,
                    hazard: trap_name,
                    damage,
                    card: None,
                });
            }
            return events;
        }

        let trap = match self.map.tile_at(pos.x, pos.y) {
            Some(Tile::Trap {
                kind,
                discovered: true,
                active: true,
                ..
            }) => Some(*kind),
            Some(Tile::Pit {
                discovered: true,
                active: true,
                ..
            }) => Some(TrapType::Pit),
            _ => None,
        };
        let Some(kind) = trap else {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "No hay una trampa descubierta y activa ahí.".into(),
            });
            return events;
        };
        if matches!(kind, TrapType::MovingBlock) {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "No se puede desactivar: es una casilla de bloque movedizo.".into(),
            });
            return events;
        }
        if matches!(kind, TrapType::WanderingMonster) {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "La trampa de Monstruo Errante no se puede detectar ni desarmar.".into(),
            });
            return events;
        }
        if matches!(kind, TrapType::Slide | TrapType::Quicksand) {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "Esa trampa no se puede desarmar.".into(),
            });
            return events;
        }
        if matches!(kind, TrapType::PendulumArea) {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "La casilla plateada es zona de efecto: desactiva el péndulo desde la casilla dorada."
                    .into(),
            });
            return events;
        }
        if !can_always && !has_tools {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "Necesitas un Conjunto de Herramientas para desactivar trampas.".into(),
            });
            return events;
        }
        if self.is_tile_occupied(pos.x, pos.y, Some(hero)) {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "La casilla de la trampa está ocupada.".into(),
            });
            return events;
        }

        // Moverse a la casilla de la trampa.
        if let Some(entity) = self.entity_mut(hero) {
            entity.position = pos;
            entity.in_pit = false;
        }
        turn.consume_step();

        let face = dice.face();
        let success = if kind == TrapType::PendulumTrigger && can_always && trap_expert {
            // El Enano desactiva automáticamente el Péndulo Cortante.
            true
        } else if can_always && trap_expert {
            // Enano: solo falla con escudo negro.
            !face.is_black()
        } else {
            // Con herramientas (o Exploradora): solo falla con calavera.
            !face.is_skull()
        };

        if success {
            if kind == TrapType::PendulumTrigger {
                let cells = self.pendulum_area_cells(pos);
                for cell in cells {
                    if let Some(tile) = self.map.tile_at_mut(cell.x, cell.y)
                        && matches!(
                            tile,
                            Tile::Trap {
                                kind: TrapType::PendulumTrigger | TrapType::PendulumArea,
                                ..
                            }
                        )
                    {
                        *tile = Tile::Floor;
                    }
                }
            } else if let Some(tile) = self.map.tile_at_mut(pos.x, pos.y) {
                *tile = Tile::Floor;
            }
            turn.take_action();
            events.push(Event::TrapDisarmed {
                hero,
                name,
                pos,
                kind,
                face,
            });
        } else {
            let damage = match kind {
                TrapType::Vine => {
                    if let Some(entity) = self.entity_mut(hero) {
                        entity.take_damage(1);
                        entity.tangled = true;
                    }
                    1
                }
                TrapType::Spear => {
                    let is_pit = matches!(self.map.tile_at(pos.x, pos.y), Some(Tile::Pit { .. }));
                    if is_pit {
                        if let Some(entity) = self.entity_mut(hero) {
                            entity.in_pit = true;
                            entity.take_damage(1);
                        }
                    } else {
                        if let Some(tile) = self.map.tile_at_mut(pos.x, pos.y) {
                            *tile = Tile::Floor;
                        }
                        if let Some(entity) = self.entity_mut(hero) {
                            entity.take_damage(1);
                        }
                    }
                    1
                }
                TrapType::SwingingAxe => {
                    let hits = (0..2).filter(|_| dice.face().is_skull()).count() as u8;
                    if let Some(tile) = self.map.tile_at_mut(pos.x, pos.y) {
                        *tile = Tile::Floor;
                    }
                    if let Some(entity) = self.entity_mut(hero) {
                        entity.take_damage(hits);
                    }
                    hits
                }
                TrapType::PendulumTrigger => {
                    let (damage, mut pendulum_events) = self.activate_pendulum(pos, dice);
                    events.append(&mut pendulum_events);
                    damage
                }
                TrapType::PendulumArea => 0,
                TrapType::Acid => {
                    if let Some(entity) = self.entity_mut(hero) {
                        entity.in_pit = true;
                        entity.take_damage(2);
                    }
                    // Al fallar se dispara y queda identificada.
                    if let Some(Tile::Trap { identified, .. }) = self.map.tile_at_mut(pos.x, pos.y)
                    {
                        *identified = true;
                    }
                    2
                }
                TrapType::FallingBlock => {
                    let hits = (0..3).filter(|_| dice.face().is_skull()).count() as u8;
                    if let Some(tile) = self.map.tile_at_mut(pos.x, pos.y) {
                        *tile = Tile::Blocked;
                    }
                    if let Some(entity) = self.entity_mut(hero) {
                        entity.position = from;
                        entity.take_damage(hits);
                    }
                    hits
                }
                TrapType::MovingBlock => 0,
                TrapType::Pit => {
                    if let Some(entity) = self.entity_mut(hero) {
                        entity.in_pit = true;
                        entity.take_damage(1);
                    }
                    // Al fallar se dispara y queda identificado.
                    if let Some(Tile::Pit { identified, .. }) = self.map.tile_at_mut(pos.x, pos.y) {
                        *identified = true;
                    }
                    1
                }
                TrapType::Stalactite => {
                    let face = dice.face();
                    let damage = u8::from(face.is_skull());
                    if damage > 0 {
                        if let Some(entity) = self.entity_mut(hero) {
                            entity.take_damage(1);
                        }
                        if let Some(tile) = self.map.tile_at_mut(pos.x, pos.y) {
                            *tile = Tile::Floor;
                        }
                    }
                    damage
                }
                TrapType::WanderingMonster => 0,
                TrapType::Quicksand => {
                    let discarded = self.entity_mut(hero).map(discard_two_items).unwrap_or(0);
                    events.push(Event::Info(format!(
                        "Se hunde en las Arenas Movedizas y descarta {discarded} objeto(s)."
                    )));
                    0
                }
                TrapType::Slide => {
                    let slide = self
                        .map
                        .slide_tiles
                        .iter()
                        .find(|s| s.from_x == pos.x && s.from_y == pos.y)
                        .copied();
                    if let Some(slide) = slide
                        && let Some(entity) = self.entity_mut(hero)
                    {
                        entity.position = Position::new(slide.to_x, slide.to_y);
                    }
                    0
                }
            };
            turn.take_action();
            turn.end_turn();
            events.push(Event::TrapDisarmFailed {
                hero,
                name,
                pos,
                kind,
                damage,
                face,
            });
            self.finish_must_leave_step(hero, turn, &mut events);
        }
        events
    }

    pub fn search_traps(&mut self, hero: EntityId, turn: &mut HeroTurnState) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(actor) = self.entity(hero) else {
            return events;
        };
        let origin = actor.position;
        if !turn.can_take_search_action() {
            events.push(Event::SearchResult(
                "Ya has realizado tu acción este turno; podrás buscar en el siguiente.".into(),
            ));
            return events;
        }
        if actor.vanish_active {
            events.push(Event::SearchResult(
                "Desaparecer: solo puedes moverte y abrir puertas.".into(),
            ));
            return events;
        }
        if let Some(blocked) = self.sharing_blocked(hero) {
            if let Event::Blocked { reason, .. } = blocked {
                events.push(Event::SearchResult(reason));
            }
            return events;
        }
        if !self.visible_enemies(hero).is_empty() {
            events.push(Event::SearchResult(
                "No puedes buscar trampas con monstruos visibles.".into(),
            ));
            return events;
        }
        let search_key = self.search_key(hero);
        let room = self.map.room_id_at(origin.x, origin.y);
        if !self.searched_traps.insert(search_key) {
            events.push(Event::SearchResult(
                "Ya has buscado trampas en esta zona.".into(),
            ));
            return events;
        }
        let mut found = 0;
        let area = self.search_area(origin, room);
        for &(x, y) in &area {
            if self.map.undetectable_traps.contains(&(x, y)) {
                continue;
            }
            match self.map.tile_at_mut(x, y) {
                Some(Tile::Trap {
                    kind,
                    discovered,
                    active: true,
                    ..
                }) if !*discovered
                    && !matches!(
                        kind,
                        TrapType::WanderingMonster
                            | TrapType::PendulumTrigger
                            | TrapType::PendulumArea
                    ) =>
                {
                    *discovered = true;
                    let kind = *kind;
                    found += 1;
                    events.push(Event::TrapDiscovered {
                        pos: Position::new(x, y),
                        kind,
                    });
                }
                Some(Tile::Pit {
                    discovered,
                    active: true,
                    ..
                }) if !*discovered => {
                    *discovered = true;
                    found += 1;
                    events.push(Event::TrapDiscovered {
                        pos: Position::new(x, y),
                        kind: TrapType::Pit,
                    });
                }
                _ => {}
            }
        }
        // Péndulo cortante: la trampa se descubre solo al buscar en la zona
        // que contiene la casilla dorada (activador); revela a la vez sus
        // casillas plateadas conectadas (zona de efecto).
        let triggers: Vec<Position> = area
            .iter()
            .copied()
            .filter(|&(x, y)| {
                matches!(
                    self.map.tile_at(x, y),
                    Some(Tile::Trap {
                        kind: TrapType::PendulumTrigger,
                        discovered: false,
                        active: true,
                        ..
                    })
                )
            })
            .map(|(x, y)| Position::new(x, y))
            .collect();
        for trigger in triggers {
            self.mark_pendulum_revealed(trigger);
            found += 1;
            events.push(Event::TrapDiscovered {
                pos: trigger,
                kind: TrapType::PendulumTrigger,
            });
        }
        // Trampas de cofres y muebles: Zargon dice qué mueble parece peligroso.
        let mut furniture_indices = Vec::new();
        for (i, furniture) in self.map.furniture.iter().enumerate() {
            let visible = (furniture.y..furniture.y + furniture.height as i32).any(|y| {
                (furniture.x..furniture.x + furniture.width as i32)
                    .any(|x| self.map.is_visible(x, y))
            });
            if visible
                && let Some(trap) = furniture.trap.as_ref()
                && trap.active
                && !trap.discovered
            {
                furniture_indices.push(i);
            }
        }
        for i in furniture_indices {
            if let Some(furniture) = self.map.furniture.get_mut(i)
                && let Some(trap) = furniture.trap.as_mut()
            {
                trap.discovered = true;
                found += 1;
                events.push(Event::FurnitureTrapDiscovered {
                    pos: Position::new(furniture.x, furniture.y),
                    name: format!("{} ({})", furniture.name, trap.name),
                });
            }
        }
        turn.take_search_action();
        events.insert(
            0,
            Event::SearchResult(if found == 0 {
                "No encuentras trampas.".into()
            } else {
                format!("Encuentras {found} trampa(s).")
            }),
        );
        events.extend(self.fire_effects(
            EffectTrigger::SearchTraps,
            EffectContext {
                hero: Some(hero),
                room: Some(room),
                ..Default::default()
            },
        ));
        events
    }

    pub fn search_secret_doors(&mut self, hero: EntityId, turn: &mut HeroTurnState) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(actor) = self.entity(hero) else {
            return events;
        };
        let origin = actor.position;
        if !turn.can_take_search_action() {
            events.push(Event::SearchResult(
                "Ya has realizado tu acción este turno; podrás buscar en el siguiente.".into(),
            ));
            return events;
        }
        if actor.vanish_active {
            events.push(Event::SearchResult(
                "Desaparecer: solo puedes moverte y abrir puertas.".into(),
            ));
            return events;
        }
        if let Some(blocked) = self.sharing_blocked(hero) {
            if let Event::Blocked { reason, .. } = blocked {
                events.push(Event::SearchResult(reason));
            }
            return events;
        }
        if !self.visible_enemies(hero).is_empty()
            && !actor.artifacts.iter().any(|a| a == "mascara_sagrada")
        {
            events.push(Event::SearchResult(
                "No puedes buscar puertas secretas con monstruos visibles (la Máscara Sagrada lo permite).".into(),
            ));
            return events;
        }
        let search_key = self.search_key(hero);
        let room = self.map.room_id_at(origin.x, origin.y);
        if !self.searched_secret_doors.insert(search_key) {
            events.push(Event::SearchResult(
                "Ya has buscado puertas secretas en esta zona.".into(),
            ));
            return events;
        }
        let mut found = 0;
        let area = self.search_area(origin, room);
        for (x, y) in area.iter().copied() {
            if let Some(Tile::SecretDoor { discovered, .. }) = self.map.tile_at_mut(x, y)
                && !*discovered
            {
                *discovered = true;
                found += 1;
                events.push(Event::SecretDoorDiscovered {
                    pos: Position::new(x, y),
                });
            }
        }
        // Puertas secretas de borde: al descubrirlas dejan de ser secretas,
        // conservan su ficha de puerta secreta y se abren como una normal.
        let mut edged = Vec::new();
        for (i, door) in self.map.doors.iter().enumerate() {
            if !door.secret {
                continue;
            }
            let (nx, ny) = crate::map::Map::edge_neighbor(door.x, door.y, door.dir);
            if area.contains(&(door.x, door.y)) || area.contains(&(nx, ny)) {
                edged.push(i);
            }
        }
        for i in edged {
            if let Some(door) = self.map.doors.get_mut(i) {
                door.secret = false;
                door.was_secret = true;
                found += 1;
                events.push(Event::SecretDoorDiscovered {
                    pos: Position::new(door.x, door.y),
                });
            }
        }
        turn.take_search_action();
        events.insert(
            0,
            Event::SearchResult(if found == 0 {
                "No encuentras puertas secretas.".into()
            } else {
                format!("Encuentras {found} puerta(s) secreta(s).")
            }),
        );
        events
    }

    /// Equipa un arma de la mochila del héroe (cambio gratuito).
    pub fn equip_weapon(&mut self, hero: EntityId, index: usize) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(entity) = self.entity_mut(hero) else {
            return events;
        };
        if entity.weapons.is_empty()
            && let Some(w) = entity.weapon.clone()
        {
            entity.weapons.push(w);
        }
        let Some(weapon) = entity.weapons.get(index).cloned() else {
            events.push(Event::Info("Esa arma no está en tu equipo.".into()));
            return events;
        };
        if let Some(reason) = crate::entity::shared::weapon::deny_reason(entity, &weapon.name) {
            events.push(Event::Info(reason));
            return events;
        }
        entity.weapon = Some(weapon.clone());
        entity.combat.attack = weapon.attack_dice;
        let two_handed = matches!(weapon.name.as_str(), "Bastón" | "Hacha de Batalla");
        let has_shield = entity
            .armor_items
            .iter()
            .any(|i| matches!(i.as_str(), "shield" | "escudo_alba"));
        let name = entity.name().to_string();
        events.push(Event::Info(if two_handed && has_shield {
            format!(
                "{name} empuña {} (a dos manos); el escudo no cuenta.",
                weapon.name
            )
        } else {
            format!("{name} empuña {}.", weapon.name)
        }));
        events
    }

    /// Pone o guarda una pieza de armadura. Guardada no aplica bonificaciones
    /// (defensa, movimiento, pasivas...) hasta volver a ponérsela.
    pub fn toggle_armor(&mut self, hero: EntityId, index: usize) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(entity) = self.entity_mut(hero) else {
            return events;
        };
        let name = entity.name().to_string();
        let Some((piece, worn)) = entity
            .armor_item_at(index)
            .map(|(piece, worn)| (piece.to_string(), worn))
        else {
            events.push(Event::Info("Esa armadura ya no está.".into()));
            return events;
        };
        let display = crate::game::shop::armor_item(&piece)
            .map(|item| item.name)
            .unwrap_or_else(|| piece.clone());
        if worn {
            entity.armor_items.remove(index);
            entity.apply_item_body_bonus(&piece, false);
            entity.stored_armor.push(piece);
            events.push(Event::Info(format!(
                "{name} se quita {display} (guardada en la mochila)."
            )));
        } else {
            if let Some(reason) = crate::game::shop::armor_deny_reason(entity, &piece) {
                events.push(Event::Info(reason));
                return events;
            }
            let stored_index = index.saturating_sub(entity.armor_items.len());
            entity
                .stored_armor
                .remove(stored_index.min(entity.stored_armor.len().saturating_sub(1)));
            entity.armor_items.push(piece.clone());
            entity.apply_item_body_bonus(&piece, true);
            events.push(Event::Info(format!("{name} se pone {display}.")));
        }
        events
    }

    /// Pasa oro de un héroe a otro (no cuesta acción).
    pub fn transfer_gold(&mut self, from: EntityId, to: EntityId, amount: u32) -> Vec<Event> {
        let mut events = Vec::new();
        if from == to {
            events.push(Event::Info("Elige otro héroe como destinatario.".into()));
            return events;
        }
        let Some(source_name) = self.entity(from).map(|e| e.name().to_string()) else {
            events.push(Event::Info("Héroe de origen no disponible.".into()));
            return events;
        };
        if !self
            .entity(from)
            .is_some_and(|e| e.is_hero() && e.is_alive())
            || !self.entity(to).is_some_and(|e| e.is_hero() && e.is_alive())
        {
            events.push(Event::Info(
                "Solo los héroes vivos pueden intercambiar.".into(),
            ));
            return events;
        }
        let available = self.entity(from).map(|e| e.gold).unwrap_or(0);
        let moved = amount.min(available);
        if moved == 0 {
            events.push(Event::Info(format!("{source_name} no tiene oro.")));
            return events;
        }
        if let Some(entity) = self.entity_mut(from) {
            entity.gold -= moved;
        }
        if let Some(entity) = self.entity_mut(to) {
            entity.gold += moved;
        }
        let to_name = self
            .entity(to)
            .map(|e| e.name().to_string())
            .unwrap_or_default();
        events.push(Event::Info(format!(
            "{source_name} entrega {moved} de oro a {to_name}."
        )));
        events
    }

    /// Comprueba si un objeto puede pasar de un héroe a otro sin ejecutar la
    /// transferencia. La usa la ventana de grupo para resaltar destinatarios.
    pub fn transfer_check(
        &self,
        from: EntityId,
        to: EntityId,
        slot: crate::game::event::InventorySlot,
    ) -> Result<(), String> {
        use crate::game::event::InventorySlot;
        if from == to {
            return Err("Elige otro héroe como destinatario.".into());
        }
        if !self
            .entity(from)
            .is_some_and(|e| e.is_hero() && e.is_alive())
            || !self.entity(to).is_some_and(|e| e.is_hero() && e.is_alive())
        {
            return Err("Solo los héroes vivos pueden intercambiar.".into());
        }
        let Some(source) = self.entity(from) else {
            return Err("Héroe de origen no disponible.".into());
        };
        match slot {
            InventorySlot::Potion(i) => {
                if i >= source.potions.len() {
                    return Err("Esa poción ya no está.".into());
                }
            }
            InventorySlot::Scroll(i) => {
                if i >= source.scrolls.len() {
                    return Err("Ese pergamino ya no está.".into());
                }
            }
            InventorySlot::Weapon(i) => {
                let weapon = if i < source.weapons.len() {
                    source.weapons.get(i)
                } else if i == source.weapons.len() {
                    source.weapon.as_ref()
                } else {
                    None
                };
                let Some(weapon) = weapon else {
                    return Err("Esa arma ya no está.".into());
                };
                if let Some(target) = self.entity(to)
                    && let Some(reason) =
                        crate::entity::shared::weapon::deny_reason(target, &weapon.name)
                {
                    return Err(reason);
                }
            }
            InventorySlot::Armor(i) => {
                let Some((piece, _)) = source.armor_item_at(i) else {
                    return Err("Esa armadura ya no está.".into());
                };
                if let Some(target) = self.entity(to)
                    && let Some(reason) = crate::game::shop::armor_deny_reason(target, piece)
                {
                    return Err(reason);
                }
            }
            InventorySlot::Artifact(i) => {
                if i >= source.artifacts.len() {
                    return Err("Ese artefacto ya no está.".into());
                }
            }
            InventorySlot::Key(i) => {
                if i >= source.keys.len() {
                    return Err("Esa llave ya no está.".into());
                }
            }
            InventorySlot::Tools => {
                if !source.has_tools {
                    return Err("No hay herramientas que entregar.".into());
                }
            }
            InventorySlot::HolyWater => {
                if source.holy_water == 0 {
                    return Err("No hay Agua Bendita que entregar.".into());
                }
            }
            InventorySlot::WaterOrb => {
                if source.water_orbs == 0 {
                    return Err("No hay Orbe de Respiración Acuática que entregar.".into());
                }
                if self.map.water.is_some()
                    && self.mission_started
                    && self.entity(to).is_some_and(|target| {
                        !source.position.is_orthogonal_adjacent(&target.position)
                    })
                {
                    return Err("El Orbe de Respiración Acuática solo puede compartirse con un Héroe adyacente.".into());
                }
            }
            InventorySlot::Abrojos => {
                if source.abrojos == 0 {
                    return Err("No hay Abrojos que entregar.".into());
                }
            }
            InventorySlot::SmokeBomb => {
                if source.smoke_bombs == 0 {
                    return Err("No hay Bombas de Humo que entregar.".into());
                }
            }
            InventorySlot::ReagentCase => {
                if source.reagent_case_uses == 0 {
                    return Err("No hay Estuche de Reactivos que entregar.".into());
                }
                if self.entity(to).is_some_and(|e| e.reagent_case_uses > 0) {
                    return Err("El destinatario ya lleva un Estuche de Reactivos.".into());
                }
            }
            InventorySlot::Reagent(i) => {
                if i >= source.reagents.len() {
                    return Err("Ese Reactivo ya no está.".into());
                }
            }
        }
        Ok(())
    }

    /// Comprueba si se puede pasar oro (para resaltar destinos al arrastrar).
    pub fn transfer_gold_check(&self, from: EntityId, to: EntityId) -> Result<(), String> {
        if from == to {
            return Err("Elige otro héroe como destinatario.".into());
        }
        if !self
            .entity(from)
            .is_some_and(|e| e.is_hero() && e.is_alive())
            || !self.entity(to).is_some_and(|e| e.is_hero() && e.is_alive())
        {
            return Err("Solo los héroes vivos pueden intercambiar.".into());
        }
        if self.entity(from).is_none_or(|e| e.gold == 0) {
            return Err("El héroe de origen no tiene oro.".into());
        }
        Ok(())
    }

    /// Pasa un objeto del inventario a otro héroe (no cuesta acción).
    pub fn transfer_item(
        &mut self,
        from: EntityId,
        to: EntityId,
        slot: crate::game::event::InventorySlot,
    ) -> Vec<Event> {
        use crate::game::event::InventorySlot;
        let mut events = Vec::new();
        if from == to {
            events.push(Event::Info("Elige otro héroe como destinatario.".into()));
            return events;
        }
        if !self
            .entity(from)
            .is_some_and(|e| e.is_hero() && e.is_alive())
            || !self.entity(to).is_some_and(|e| e.is_hero() && e.is_alive())
        {
            events.push(Event::Info(
                "Solo los héroes vivos pueden intercambiar.".into(),
            ));
            return events;
        }
        let source_name = self
            .entity(from)
            .map(|e| e.name().to_string())
            .unwrap_or_default();

        // Nombre del objeto para el mensaje.
        let item_name: String;
        match slot {
            InventorySlot::Potion(i) => {
                let Some(potion) = self.entity_mut(from).and_then(|e| {
                    if i < e.potions.len() {
                        Some(e.potions.remove(i))
                    } else {
                        None
                    }
                }) else {
                    events.push(Event::Info("Esa poción ya no está.".into()));
                    return events;
                };
                item_name = potion.name.clone();
                if let Some(entity) = self.entity_mut(to) {
                    entity.potions.push(potion);
                }
            }
            InventorySlot::Scroll(i) => {
                let Some(scroll) = self.entity_mut(from).and_then(|e| {
                    if i < e.scrolls.len() {
                        Some(e.scrolls.remove(i))
                    } else {
                        None
                    }
                }) else {
                    events.push(Event::Info("Ese pergamino ya no está.".into()));
                    return events;
                };
                item_name = scroll.clone();
                if let Some(entity) = self.entity_mut(to) {
                    entity.scrolls.push(scroll);
                }
            }
            InventorySlot::Weapon(i) => {
                if let Some(entity) = self.entity_mut(from) {
                    // El arma empuñada puede no estar todavía en la mochila;
                    // se añade para que el índice de la ventana de grupo valga.
                    if let Some(w) = entity.weapon.clone()
                        && !entity.weapons.iter().any(|x| x.name == w.name)
                    {
                        entity.weapons.push(w);
                    }
                }
                let Some(weapon) = self.entity_mut(from).and_then(|e| {
                    if i < e.weapons.len() {
                        Some(e.weapons.remove(i))
                    } else {
                        None
                    }
                }) else {
                    events.push(Event::Info("Esa arma ya no está.".into()));
                    return events;
                };
                item_name = weapon.name.clone();
                if let Some(reason) = self
                    .entity(to)
                    .and_then(|e| crate::entity::shared::weapon::deny_reason(e, &weapon.name))
                {
                    if let Some(entity) = self.entity_mut(from) {
                        entity.weapons.insert(i.min(entity.weapons.len()), weapon);
                    }
                    events.push(Event::Info(reason));
                    return events;
                }
                if let Some(entity) = self.entity_mut(to) {
                    if !entity.weapons.iter().any(|w| w.name == weapon.name) {
                        entity.weapons.push(weapon.clone());
                    }
                    let current = entity.weapon.as_ref().map(|w| w.attack_dice).unwrap_or(0);
                    if weapon.attack_dice > current {
                        entity.weapon = Some(weapon.clone());
                        entity.combat.attack = weapon.attack_dice;
                    }
                }
                // Reequipa al donante si entregó el arma empuñada.
                if let Some(entity) = self.entity_mut(from) {
                    let equipped_missing =
                        entity.weapon.as_ref().is_some_and(|w| w.name == item_name);
                    if equipped_missing {
                        let best = entity.weapons.iter().max_by_key(|w| w.attack_dice).cloned();
                        entity.combat.attack = best.as_ref().map(|w| w.attack_dice).unwrap_or(1);
                        entity.weapon = best;
                    }
                }
            }
            InventorySlot::Armor(i) => {
                let Some((piece, was_worn)) =
                    self.entity_mut(from).and_then(|e| e.take_armor_item(i))
                else {
                    events.push(Event::Info("Esa armadura ya no está.".into()));
                    return events;
                };
                let display = crate::game::shop::armor_item(&piece)
                    .map(|item| item.name)
                    .unwrap_or_else(|| piece.clone());
                item_name = display.clone();
                let denied = self
                    .entity(to)
                    .and_then(|e| crate::game::shop::armor_deny_reason(e, &piece));
                if let Some(reason) = denied {
                    if let Some(entity) = self.entity_mut(from) {
                        entity.restore_armor_item(i, piece, was_worn);
                    }
                    events.push(Event::Info(reason));
                    return events;
                }
                if let Some(entity) = self.entity_mut(to)
                    && entity.has_armor_piece(&piece)
                {
                    if let Some(entity) = self.entity_mut(from) {
                        entity.restore_armor_item(i, piece, was_worn);
                    }
                    events.push(Event::Info(format!("El destinatario ya lleva {display}.")));
                    return events;
                }
                if let Some(entity) = self.entity_mut(to) {
                    entity.armor_items.push(piece.clone());
                    entity.apply_item_body_bonus(&piece, true);
                }
            }
            InventorySlot::Artifact(i) => {
                let Some((
                    artifact,
                    fire_ring_uses,
                    capa_uses,
                    phoenix_used,
                    esfera_uses,
                    baculo_uses,
                )) = self.entity_mut(from).and_then(|e| {
                    if i < e.artifacts.len() {
                        let artifact = e.artifacts.remove(i);
                        let uses = if artifact == "anillo_fuego" {
                            let uses = e.fire_ring_uses;
                            e.fire_ring_uses = 0;
                            uses
                        } else {
                            0
                        };
                        let capa = if artifact == "capa_elfica_paso" {
                            let capa = e.capa_elfica_uses;
                            e.capa_elfica_uses = 0;
                            capa
                        } else {
                            0
                        };
                        let esfera = if artifact == "esfera_celestial" {
                            let uses = e.esfera_celestial_uses;
                            e.esfera_celestial_uses = 0;
                            uses
                        } else {
                            0
                        };
                        let baculo = if artifact == "baculo_ancestral" {
                            let uses = e.baculo_ancestral_uses;
                            e.baculo_ancestral_uses = 0;
                            uses
                        } else {
                            0
                        };
                        let phoenix = if artifact == "cenizas_fenix" {
                            let used = e.phoenix_ashes_used;
                            e.phoenix_ashes_used = false;
                            used
                        } else {
                            false
                        };
                        Some((artifact, uses, capa, phoenix, esfera, baculo))
                    } else {
                        None
                    }
                })
                else {
                    events.push(Event::Info("Ese artefacto ya no está.".into()));
                    return events;
                };
                item_name = artifact.clone();
                if let Some(entity) = self.entity_mut(from) {
                    entity.apply_item_body_bonus(&artifact, false);
                }
                if let Some(entity) = self.entity_mut(to) {
                    entity.artifacts.push(artifact.clone());
                    if artifact == "anillo_fuego" {
                        // Conserva las cargas restantes del Anillo de Fuego.
                        entity.fire_ring_uses =
                            entity.fire_ring_uses.saturating_add(fire_ring_uses);
                    }
                    if artifact == "capa_elfica_paso" {
                        entity.capa_elfica_uses = capa_uses;
                    }
                    if artifact == "cenizas_fenix" {
                        entity.phoenix_ashes_used = phoenix_used;
                    }
                    if artifact == "esfera_celestial" {
                        entity.esfera_celestial_uses = esfera_uses;
                    }
                    if artifact == "baculo_ancestral" {
                        entity.baculo_ancestral_uses = baculo_uses;
                    }
                    entity.apply_item_body_bonus(&artifact, true);
                }
            }
            InventorySlot::Key(i) => {
                let Some(key) = self.entity_mut(from).and_then(|e| {
                    if i < e.keys.len() {
                        Some(e.keys.remove(i))
                    } else {
                        None
                    }
                }) else {
                    events.push(Event::Info("Esa llave ya no está.".into()));
                    return events;
                };
                item_name = key.clone();
                if let Some(entity) = self.entity_mut(to)
                    && !entity
                        .keys
                        .iter()
                        .any(|other| other.eq_ignore_ascii_case(&key))
                {
                    entity.keys.push(key);
                }
            }
            InventorySlot::Tools => {
                if !self.entity(from).is_some_and(|e| e.has_tools) {
                    events.push(Event::Info("No hay herramientas que entregar.".into()));
                    return events;
                }
                item_name = "Conjunto de herramientas".to_string();
                if let Some(entity) = self.entity_mut(from) {
                    entity.has_tools = false;
                }
                if let Some(entity) = self.entity_mut(to) {
                    entity.has_tools = true;
                }
            }
            InventorySlot::HolyWater => {
                if self.entity(from).is_none_or(|e| e.holy_water == 0) {
                    events.push(Event::Info("No hay Agua Bendita que entregar.".into()));
                    return events;
                }
                item_name = "Agua Bendita".to_string();
                if let Some(entity) = self.entity_mut(from) {
                    entity.holy_water -= 1;
                }
                if let Some(entity) = self.entity_mut(to) {
                    entity.holy_water += 1;
                }
            }
            InventorySlot::WaterOrb => {
                let adjacent = self
                    .entity(from)
                    .zip(self.entity(to))
                    .is_some_and(|(a, b)| a.position.is_orthogonal_adjacent(&b.position));
                if self.map.water.is_some() && self.mission_started && !adjacent {
                    events.push(Event::Info(
                        "El Orbe de Respiración Acuática solo puede compartirse con un Héroe adyacente."
                            .into(),
                    ));
                    return events;
                }
                if self.entity(from).is_none_or(|e| e.water_orbs == 0) {
                    events.push(Event::Info(
                        "No hay Orbe de Respiración Acuática que entregar.".into(),
                    ));
                    return events;
                }
                item_name = "Orbe de Respiración Acuática".to_string();
                if let Some(entity) = self.entity_mut(from) {
                    entity.water_orbs -= 1;
                }
                if let Some(entity) = self.entity_mut(to) {
                    entity.water_orbs += 1;
                }
            }
            InventorySlot::Abrojos => {
                if self.entity(from).is_none_or(|e| e.abrojos == 0) {
                    events.push(Event::Info("No hay Abrojos que entregar.".into()));
                    return events;
                }
                item_name = "Abrojos".to_string();
                if let Some(entity) = self.entity_mut(from) {
                    entity.abrojos -= 1;
                }
                if let Some(entity) = self.entity_mut(to) {
                    entity.abrojos += 1;
                }
            }
            InventorySlot::SmokeBomb => {
                if self.entity(from).is_none_or(|e| e.smoke_bombs == 0) {
                    events.push(Event::Info("No hay Bombas de Humo que entregar.".into()));
                    return events;
                }
                item_name = "Bomba de Humo".to_string();
                if let Some(entity) = self.entity_mut(from) {
                    entity.smoke_bombs -= 1;
                }
                if let Some(entity) = self.entity_mut(to) {
                    entity.smoke_bombs += 1;
                }
            }
            InventorySlot::ReagentCase => {
                let Some(uses) = self
                    .entity(from)
                    .and_then(|e| (e.reagent_case_uses > 0).then_some(e.reagent_case_uses))
                else {
                    events.push(Event::Info(
                        "No hay Estuche de Reactivos que entregar.".into(),
                    ));
                    return events;
                };
                if self.entity(to).is_some_and(|e| e.reagent_case_uses > 0) {
                    events.push(Event::Info(
                        "El destinatario ya lleva un Estuche de Reactivos.".into(),
                    ));
                    return events;
                }
                item_name = format!("Estuche de Reactivos ({uses} usos)");
                if let Some(entity) = self.entity_mut(from) {
                    entity.reagent_case_uses = 0;
                }
                if let Some(entity) = self.entity_mut(to) {
                    entity.reagent_case_uses = uses;
                }
            }
            InventorySlot::Reagent(i) => {
                let Some(reagent) = self.entity_mut(from).and_then(|e| {
                    if i < e.reagents.len() {
                        Some(e.reagents.remove(i))
                    } else {
                        None
                    }
                }) else {
                    events.push(Event::Info("Ese Reactivo ya no está.".into()));
                    return events;
                };
                item_name = crate::game::alchemy::ReagentKind::from_id(&reagent)
                    .map(|r| r.name().to_string())
                    .unwrap_or_else(|| reagent.clone());
                if let Some(entity) = self.entity_mut(to) {
                    entity.reagents.push(reagent);
                }
            }
        }
        let to_name = self
            .entity(to)
            .map(|e| e.name().to_string())
            .unwrap_or_default();
        events.push(Event::Info(format!(
            "{source_name} entrega {item_name} a {to_name}."
        )));
        events
    }

    /// Crea un aliado animal con las estadísticas oficiales de su especie.
    pub fn add_animal_ally(
        &mut self,
        owner: EntityId,
        kind: &str,
        custom_name: Option<&str>,
    ) -> Result<EntityId, String> {
        let Some(hero_pos) = self.position_of(owner) else {
            return Err("Héroe no disponible.".into());
        };
        if !self
            .entity(owner)
            .is_some_and(|e| e.is_hero() && e.is_alive())
        {
            return Err("Solo un Héroe vivo puede reclutar aliados animales.".into());
        }
        if self
            .entities
            .iter()
            .any(|e| e.is_animal_ally() && e.is_alive() && e.owned_by == Some(owner))
        {
            return Err("Ese Héroe ya controla un aliado animal.".into());
        }
        let Some(spot) = self.free_adjacent_to(owner) else {
            return Err("No hay casilla libre junto al Héroe para el aliado.".into());
        };
        let room = self.map.room_id_at(spot.x, spot.y);
        let key = crate::game::cartas::normalizar(kind);
        let (race, default_name, movement, attack, defense, body, mind, diagonal) =
            match key.as_str() {
                "lobo" | "wolf" | "lobo de la horda" | "lobo del fin del mundo" => {
                    ("Wolf", "Lobo", 10, 3, 2, 5, 1, true)
                }
                "alegraiz" | "alegraíz" | "plant" | "planta" => {
                    ("Plant", "Alegraíz", 8, 0, 3, 2, 1, false)
                }
                "raptor" => ("Raptor", "Raptor", 8, 3, 2, 2, 3, false),
                other => return Err(format!("Aliado animal desconocido: '{other}'")),
            };
        let mut ally = crate::entity::enemy::new_enemy(race, "Ally", None, spot, room);
        ally.entity_type = crate::entity::EntityType::Ally;
        ally.identity.name = custom_name.unwrap_or(default_name).to_string();
        ally.fixed_movement = movement;
        ally.combat.attack = attack;
        ally.combat.defense = defense;
        ally.vitality = crate::entity::shared::Vitality::new(body, mind);
        ally.abilities.can_attack_diagonal = diagonal;
        ally.active = true;
        ally.owned_by = Some(owner);
        let id = self.add_entity(ally);
        let _ = hero_pos;
        Ok(id)
    }

    /// ¿Puede el grupo reclutar un aliado animal? Solo antes de empezar la
    /// misión, en solitario o con menos de cuatro Héroes.
    pub fn can_recruit_animal_ally(&self, heroes: usize) -> bool {
        !self.mission_started && (heroes == 1 || heroes < 4)
    }

    /// Reasigna aliados animales cuyo Héroe dueño ha caído (siguen en la
    /// misión controlados por un Héroe vivo).
    pub fn adopt_orphan_animal_allies(&mut self) -> Vec<Event> {
        let mut events = Vec::new();
        let living_heroes = self.living_heroes();
        if living_heroes.is_empty() {
            return events;
        }
        let orphan_ids: Vec<EntityId> = self
            .entities
            .iter()
            .filter(|e| {
                e.is_animal_ally()
                    && e.is_alive()
                    && e.owned_by
                        .is_none_or(|owner| !self.entity(owner).is_some_and(|h| h.is_alive()))
            })
            .map(|e| e.id)
            .collect();
        for ally in orphan_ids {
            let owner = living_heroes
                .iter()
                .copied()
                .find(|hero| {
                    !self
                        .entities
                        .iter()
                        .any(|e| e.is_animal_ally() && e.is_alive() && e.owned_by == Some(*hero))
                })
                .unwrap_or(living_heroes[0]);
            let (ally_name, owner_name) = (
                self.entity(ally)
                    .map(|e| e.name().to_string())
                    .unwrap_or_default(),
                self.entity(owner)
                    .map(|e| e.name().to_string())
                    .unwrap_or_default(),
            );
            if let Some(entity) = self.entity_mut(ally) {
                entity.owned_by = Some(owner);
            }
            events.push(Event::Info(format!(
                "{ally_name} continúa la misión bajo el control de {owner_name}."
            )));
        }
        events
    }

    /// ¿Es un Gremlin de Hielo? Se reconoce por raza o por el nombre usado
    /// en mapas antiguos (`Goblin ..., nombre=Gremlin de Hielo`).
    pub fn is_ice_gremlin_entity(entity: &Entity) -> bool {
        crate::entity::enemy::normalize_race(&entity.identity.race) == "gremlin"
            || entity
                .identity
                .name
                .to_ascii_lowercase()
                .contains("gremlin")
    }

    fn is_ice_gremlin(&self, id: EntityId) -> bool {
        self.entity(id)
            .is_some_and(|e| e.is_enemy() && Self::is_ice_gremlin_entity(e))
    }

    /// Elige y roba un objeto al azar del Héroe (devolviéndolo a la caja).
    fn steal_random_item(
        &mut self,
        hero: EntityId,
        dice: &mut dyn Dice,
    ) -> Option<(String, crate::game::event::InventorySlot)> {
        use crate::game::event::InventorySlot;
        let entity = self.entity(hero)?;
        let mut choices: Vec<(String, InventorySlot)> = Vec::new();
        for (i, p) in entity.potions.iter().enumerate() {
            choices.push((p.name.clone(), InventorySlot::Potion(i)));
        }
        for (i, s) in entity.scrolls.iter().enumerate() {
            choices.push((s.clone(), InventorySlot::Scroll(i)));
        }
        for (i, w) in entity.weapons.iter().enumerate() {
            choices.push((w.name.clone(), InventorySlot::Weapon(i)));
        }
        for i in 0..entity.armor_item_count() {
            if let Some((piece, _)) = entity.armor_item_at(i)
                && piece != "hierro_frio"
            {
                let name = crate::game::shop::armor_item(piece)
                    .map(|item| item.name)
                    .unwrap_or_else(|| piece.to_string());
                choices.push((name, InventorySlot::Armor(i)));
            }
        }
        for (i, a) in entity.artifacts.iter().enumerate() {
            choices.push((artifact_display_name(a), InventorySlot::Artifact(i)));
        }
        for (i, k) in entity.keys.iter().enumerate() {
            choices.push((k.clone(), InventorySlot::Key(i)));
        }
        if entity.has_tools {
            choices.push(("Conjunto de herramientas".into(), InventorySlot::Tools));
        }
        if entity.holy_water > 0 {
            choices.push(("Agua Bendita".into(), InventorySlot::HolyWater));
        }
        if entity.water_orbs > 0 {
            choices.push((
                "Orbe de Respiración Acuática".into(),
                InventorySlot::WaterOrb,
            ));
        }
        if entity.abrojos > 0 {
            choices.push(("Abrojos".into(), InventorySlot::Abrojos));
        }
        if entity.smoke_bombs > 0 {
            choices.push(("Bomba de Humo".into(), InventorySlot::SmokeBomb));
        }
        if entity.reagent_case_uses > 0 {
            choices.push((
                format!("Estuche de Reactivos ({} usos)", entity.reagent_case_uses),
                InventorySlot::ReagentCase,
            ));
        }
        for (i, r) in entity.reagents.iter().enumerate() {
            let label = crate::game::alchemy::ReagentKind::from_id(r)
                .map(|kind| kind.name().to_string())
                .unwrap_or_else(|| r.clone());
            choices.push((label, InventorySlot::Reagent(i)));
        }
        if choices.is_empty() {
            return None;
        }
        let pick = ((dice.d6() as usize).saturating_sub(1)) % choices.len();
        let (name, slot) = choices.swap_remove(pick);
        match slot {
            InventorySlot::Key(i) => {
                if let Some(entity) = self.entity_mut(hero)
                    && i < entity.keys.len()
                {
                    entity.keys.remove(i);
                }
            }
            _ => {
                self.drop_item(hero, slot);
            }
        }
        Some((name, slot))
    }

    /// Un Gremlin de Hielo roba un objeto al Héroe y huye con él.
    fn gremlin_steal_and_flee(
        &mut self,
        gremlin: EntityId,
        hero: EntityId,
        dice: &mut dyn Dice,
        events: &mut Vec<Event>,
    ) {
        if !self.is_ice_gremlin(gremlin) {
            return;
        }
        let gremlin_name = self
            .entity(gremlin)
            .map(|e| e.name().to_string())
            .unwrap_or_else(|| "Gremlin de Hielo".into());
        let hero_name = self
            .entity(hero)
            .map(|e| e.name().to_string())
            .unwrap_or_else(|| "el Héroe".into());
        if let Some((item, _)) = self.steal_random_item(hero, dice) {
            self.entities.retain(|e| e.id != gremlin);
            events.push(Event::Info(format!(
                "¡{gremlin_name} roba {item} a {hero_name} y huye con el botín!"
            )));
        } else {
            events.push(Event::Info(format!(
                "{gremlin_name} rebusca en la mochila de {hero_name}, pero no encuentra nada que robar."
            )));
        }
    }

    /// Tras un ataque de un Gremlin de Hielo a un Héroe (haga o no daño),
    /// el Héroe tira 1 Dado de Combate: Calavera = robo y huida.
    pub(crate) fn ice_gremlin_attack_effect(
        &mut self,
        attacker: EntityId,
        target: EntityId,
        dice: &mut dyn Dice,
        events: &mut Vec<Event>,
    ) {
        if !self.is_ice_gremlin(attacker)
            || !self
                .entity(target)
                .is_some_and(|e| e.is_hero() && e.is_alive())
        {
            return;
        }
        let face = dice.face();
        let hero_name = self
            .entity(target)
            .map(|e| e.name().to_string())
            .unwrap_or_default();
        events.push(Event::Info(format!(
            "{hero_name} intenta proteger su mochila del Gremlin de Hielo: saca {}.",
            face.glyph()
        )));
        if face.is_skull() {
            self.gremlin_steal_and_flee(attacker, target, dice, events);
        }
    }

    /// Un Héroe ataca/libera a un Gremlin de Hielo enjaulado (inerte): se
    /// rinde ofreciendo la Ballesta a cambio de su vida y huye.
    pub(crate) fn ice_gremlin_surrender(
        &mut self,
        attacker: EntityId,
        target: EntityId,
        events: &mut Vec<Event>,
    ) -> bool {
        if !self.is_ice_gremlin(target) {
            return false;
        }
        let gremlin_name = self
            .entity(target)
            .map(|e| e.name().to_string())
            .unwrap_or_else(|| "Gremlin de Hielo".into());
        let hero_name = self
            .entity(attacker)
            .map(|e| e.name().to_string())
            .unwrap_or_default();
        self.entities.retain(|e| e.id != target);
        let bow = crate::entity::shared::weapon::crossbow();
        if let Some(hero) = self.entity_mut(attacker) {
            if !hero.weapons.iter().any(|w| w.name == bow.name) {
                hero.weapons.push(bow.clone());
            }
            if crate::game::shop::is_upgrade(&hero.weapon, &bow) {
                hero.weapon = Some(bow.clone());
                hero.combat.attack = bow.attack_dice;
            }
        }
        events.push(Event::Info(format!(
            "¡{gremlin_name} se rinde ante {hero_name} y le entrega la Ballesta a cambio de su vida! El Gremlin huye."
        )));
        true
    }

    /// Robo de un Gremlin de Hielo en la sala al buscar tesoros.
    fn gremlin_search_theft(
        &mut self,
        hero: EntityId,
        room: u32,
        dice: &mut dyn Dice,
        events: &mut Vec<Event>,
    ) {
        let gremlin = self
            .entities
            .iter()
            .find(|e| {
                e.is_enemy()
                    && e.is_alive()
                    && Self::is_ice_gremlin_entity(e)
                    && self.map.room_id_at(e.position.x, e.position.y) == room
            })
            .map(|e| e.id);
        if let Some(gremlin) = gremlin {
            self.gremlin_steal_and_flee(gremlin, hero, dice, events);
        }
    }

    /// Tira un objeto del inventario. El equipo pesado se pierde (no hay
    /// montones de armadura en el mapa).
    pub fn drop_item(
        &mut self,
        hero: EntityId,
        slot: crate::game::event::InventorySlot,
    ) -> Vec<Event> {
        use crate::game::event::InventorySlot;
        let mut events = Vec::new();
        if let InventorySlot::Key(i) = slot {
            let Some(entity) = self.entity(hero) else {
                events.push(Event::Info("Héroe no disponible.".into()));
                return events;
            };
            let name = entity.name().to_string();
            let pos = entity.position;
            if i >= entity.keys.len() {
                events.push(Event::Info("Esa llave ya no está.".into()));
                return events;
            }
            let key = self
                .entity_mut(hero)
                .map(|e| e.keys.remove(i))
                .unwrap_or_default();
            match self.loot_at_mut(pos.x, pos.y) {
                Some(pile) => {
                    if !pile.keys.iter().any(|k| k.eq_ignore_ascii_case(&key)) {
                        pile.keys.push(key.clone());
                    }
                }
                None => self.loot.push(LootPile {
                    pos,
                    gold: 0,
                    potions: Vec::new(),
                    keys: vec![key.clone()],
                    weapon: None,
                    artifacts: Vec::new(),
                }),
            }
            events.push(Event::Info(format!(
                "{name} deja {key} en ({},{}).",
                pos.x, pos.y
            )));
            return events;
        }
        let Some(entity) = self.entity_mut(hero) else {
            events.push(Event::Info("Héroe no disponible.".into()));
            return events;
        };
        let name = entity.name().to_string();
        let item = match slot {
            InventorySlot::Potion(i) => {
                if i < entity.potions.len() {
                    Some(entity.potions.remove(i).name)
                } else {
                    None
                }
            }
            InventorySlot::Scroll(i) => {
                if i < entity.scrolls.len() {
                    Some(entity.scrolls.remove(i))
                } else {
                    None
                }
            }
            InventorySlot::Artifact(i) => {
                if i < entity.artifacts.len() {
                    let artifact = entity.artifacts.remove(i);
                    if artifact == "anillo_fuego" {
                        entity.fire_ring_uses = 0;
                    }
                    if artifact == "capa_elfica_paso" {
                        entity.capa_elfica_uses = 0;
                    }
                    if artifact == "cenizas_fenix" {
                        entity.phoenix_ashes_used = false;
                    }
                    if artifact == "esfera_celestial" {
                        entity.esfera_celestial_uses = 0;
                    }
                    if artifact == "baculo_ancestral" {
                        entity.baculo_ancestral_uses = 0;
                    }
                    entity.apply_item_body_bonus(&artifact, false);
                    Some(match artifact.as_str() {
                        "retorno" => "Anillo del Retorno".to_string(),
                        "estrella" => "Estrella de Occidente".to_string(),
                        "hechizos" => "Anillo de Hechizos".to_string(),
                        "anillo_fortaleza" => "Anillo de Fortaleza".to_string(),
                        "craneo_zafiros" => "Cráneo de Zafiros".to_string(),
                        "brazalete_raptor" => "Brazalete Raptoguardián".to_string(),
                        "anillo_fuego" => "Anillo de Fuego".to_string(),
                        "cenizas_fenix" => "Cenizas de Fénix".to_string(),
                        "garra_cuervo" => "Garra de Cuervo".to_string(),
                        "manto_sombras" => "Manto de las Sombras".to_string(),
                        "botas_conejos" => "Botas de Conejo".to_string(),
                        "brazalete_curacion" => "Brazalete de Curación".to_string(),
                        "aguja_veneno" => "Aguja contra el Veneno".to_string(),
                        "pluma_veneno" => "Pluma Anti Veneno".to_string(),
                        "polvo_desaparicion" => "Polvo de Desaparición".to_string(),
                        "amuleto_norte" => "Amuleto del Norte".to_string(),
                        "brazaletes_elficos" => "Brazaletes Élficos".to_string(),
                        "talisman_sabiduria" => "Talismán de la Sabiduría".to_string(),
                        "botas_elficas" => "Botas Élficas".to_string(),
                        "capa_mago" => "Capa de Mago".to_string(),
                        "anillo_calidez" => "Anillo de Calidez".to_string(),
                        "brazalete_hielo" => "Brazalete de Hielo".to_string(),
                        "tomo_hechicero" => "Tomo de Hechicero".to_string(),
                        "varita_magica" => "Varita Mágica".to_string(),
                        "vara_telekinesis" => "Vara de Telekinesis".to_string(),
                        "dedo_con_anillo" => "Dedo con Anillo".to_string(),
                        "familiar_mago" => "Familiar de Mago".to_string(),
                        "esfera_celestial" => "Esfera Celestial".to_string(),
                        "pergamino_hechizado" => "Pergamino Hechizado".to_string(),
                        "varita_hueso" => "Varita de Hueso".to_string(),
                        "baculo_ancestral" => "Báculo Ancestral".to_string(),
                        "raquetas_nieve" => "Raquetas de Nieve de Velocidad".to_string(),
                        "vial_unguento" => "Vial de Ungüento Protector".to_string(),
                        "aceite_inmunidad" => "Aceite de Inmunidad".to_string(),
                        "cuerno_guerra" => "Cuerno de Guerra de Mando".to_string(),
                        "capa_elfica_paso" => "Capa Élfica de Paso".to_string(),
                        other => other.to_string(),
                    })
                } else {
                    None
                }
            }
            InventorySlot::Armor(i) => entity.take_armor_item(i).map(|(piece, _)| {
                crate::game::shop::armor_item(&piece)
                    .map(|item| item.name)
                    .unwrap_or(piece)
            }),
            InventorySlot::Weapon(i) => {
                if entity.weapons.is_empty()
                    && let Some(w) = entity.weapon.clone()
                {
                    entity.weapons.push(w);
                }
                let removed = if i < entity.weapons.len() {
                    Some(entity.weapons.remove(i).name)
                } else {
                    None
                };
                if let Some(weapon_name) = &removed {
                    let equipped_missing = entity
                        .weapon
                        .as_ref()
                        .is_some_and(|w| &w.name == weapon_name);
                    if equipped_missing {
                        let best = entity.weapons.iter().max_by_key(|w| w.attack_dice).cloned();
                        entity.combat.attack = best.as_ref().map(|w| w.attack_dice).unwrap_or(1);
                        entity.weapon = best;
                    }
                }
                removed
            }
            InventorySlot::Key(_) => None,
            InventorySlot::Tools => {
                if entity.has_tools {
                    entity.has_tools = false;
                    Some("Conjunto de herramientas".to_string())
                } else {
                    None
                }
            }
            InventorySlot::HolyWater => {
                if entity.holy_water > 0 {
                    entity.holy_water -= 1;
                    Some("Agua Bendita".to_string())
                } else {
                    None
                }
            }
            InventorySlot::WaterOrb => {
                if entity.water_orbs > 0 {
                    entity.water_orbs -= 1;
                    Some("Orbe de Respiración Acuática".to_string())
                } else {
                    None
                }
            }
            InventorySlot::Abrojos => {
                if entity.abrojos > 0 {
                    entity.abrojos -= 1;
                    Some("Abrojos".to_string())
                } else {
                    None
                }
            }
            InventorySlot::SmokeBomb => {
                if entity.smoke_bombs > 0 {
                    entity.smoke_bombs -= 1;
                    Some("Bomba de Humo".to_string())
                } else {
                    None
                }
            }
            InventorySlot::ReagentCase => {
                if entity.reagent_case_uses > 0 {
                    let uses = entity.reagent_case_uses;
                    entity.reagent_case_uses = 0;
                    Some(format!("Estuche de Reactivos ({uses} usos)"))
                } else {
                    None
                }
            }
            InventorySlot::Reagent(i) => {
                if i < entity.reagents.len() {
                    let id = entity.reagents.remove(i);
                    Some(
                        crate::game::alchemy::ReagentKind::from_id(&id)
                            .map(|r| r.name().to_string())
                            .unwrap_or(id),
                    )
                } else {
                    None
                }
            }
        };
        match item {
            Some(name_item) => events.push(Event::Info(format!("{name} tira {name_item}."))),
            None => events.push(Event::Info("Ese objeto ya no está.".into())),
        }
        events
    }

    /// Aplica el efecto de una trampa de mueble ya identificada (al buscar
    /// tesoro o al activarla voluntariamente desde una casilla adyacente).
    #[allow(clippy::too_many_arguments)]
    fn apply_furniture_trap_effect(
        &mut self,
        hero: EntityId,
        actor_name: &str,
        room: u32,
        index: usize,
        furniture_name: &str,
        trap_name: &str,
        damage: u8,
        turn: &mut HeroTurnState,
        dice: &mut dyn Dice,
        events: &mut Vec<Event>,
    ) {
        if let Some(furniture) = self.map.furniture.get_mut(index)
            && let Some(trap) = furniture.trap.as_mut()
        {
            trap.active = false; // al dispararse se gasta
        }
        let lower = trap_name.to_lowercase();
        if lower.contains("gárgola") || lower.contains("gargola") {
            // La gárgola-estatua despierta y actúa inmediatamente.
            let gargoyles: Vec<EntityId> = self
                .entities
                .iter()
                .filter(|e| {
                    e.is_enemy()
                        && e.dormant
                        && self.map.room_id_at(e.position.x, e.position.y) == room
                })
                .map(|e| e.id)
                .collect();
            for id in &gargoyles {
                if let Some(entity) = self.entity_mut(*id) {
                    entity.dormant = false;
                    entity.active = true;
                }
            }
            for id in gargoyles {
                events.extend(self.act_enemy(id, dice));
            }
            turn.take_search_action();
            turn.end_turn();
            events.push(Event::SearchResult(format!(
                "¡La gárgola del {furniture_name} cobra vida y ataca!"
            )));
            return;
        }
        let all_room = lower.contains("gas") || lower.contains("vapor");
        if all_room {
            let victims: Vec<EntityId> = self
                .living_heroes()
                .into_iter()
                .filter(|id| {
                    self.entity(*id)
                        .is_some_and(|e| self.map.room_id_at(e.position.x, e.position.y) == room)
                })
                .collect();
            for id in victims {
                let victim_name = self
                    .entity(id)
                    .map(|e| e.name().to_string())
                    .unwrap_or_default();
                if let Some(entity) = self.entity_mut(id) {
                    entity.take_damage(damage);
                }
                events.push(Event::HazardDrawn {
                    hero: id,
                    name: victim_name,
                    hazard: format!("trampa en {furniture_name} ({trap_name})"),
                    damage,
                    card: None,
                });
            }
        } else {
            let mut final_damage = damage;
            let lower_trap = trap_name.to_lowercase();
            let lower_furniture = furniture_name.to_lowercase();
            if (lower_trap.contains("ácido") || lower_trap.contains("acido"))
                && self.entity(hero).is_some_and(|e| e.immune_to_acid())
            {
                final_damage = 0;
                events.push(Event::Info(
                    "El Aceite de Inmunidad evita el daño del ácido.".into(),
                ));
            }
            let heat_trap = lower_trap.contains("horno")
                || lower_furniture.contains("horno")
                || lower_furniture.contains("forja");
            if heat_trap && final_damage > 0 {
                let absorbed = self
                    .entity_mut(hero)
                    .map(|e| final_damage - e.absorb_heat_damage(final_damage))
                    .unwrap_or(0);
                if absorbed > 0 {
                    final_damage -= absorbed;
                    events.push(Event::Info(format!(
                        "El Vial de Ungüento Protector absorbe {absorbed} punto(s) de daño de calor."
                    )));
                }
            }
            if final_damage > 0
                && let Some(entity) = self.entity_mut(hero)
            {
                entity.take_damage(final_damage);
            }
            events.push(Event::HazardDrawn {
                hero,
                name: actor_name.to_string(),
                hazard: format!("trampa en {furniture_name} ({trap_name})"),
                damage: final_damage,
                card: None,
            });
        }
        turn.take_search_action();
        turn.end_turn();
    }

    /// Activar voluntariamente la trampa de un mueble descubierto adyacente.
    pub fn trigger_furniture_trap(
        &mut self,
        hero: EntityId,
        dir: crate::game::Direction,
        turn: &mut HeroTurnState,
        dice: &mut dyn Dice,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(actor) = self.entity(hero) else {
            return events;
        };
        if !actor.is_hero() || !actor.is_alive() {
            return events;
        }
        let name = actor.name().to_string();
        if !turn.can_take_search_action() {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "Ya has realizado tu acción este turno; podrás activar la trampa en el siguiente.".into(),
            });
            return events;
        }
        if let Some(blocked) = self.sharing_blocked(hero) {
            events.push(blocked);
            return events;
        }
        let from = actor.position;
        let (dx, dy) = dir.delta();
        let pos = from.offset(dx, dy);
        let found = self.map.furniture.iter().enumerate().find_map(|(i, f)| {
            if !f.covers(pos.x, pos.y) {
                return None;
            }
            let trap = f.trap.as_ref()?;
            (trap.active && trap.discovered).then(|| (i, trap.name.clone(), trap.damage))
        });
        let Some((index, trap_name, damage)) = found else {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "Ahí no hay una trampa de mueble descubierta que activar.".into(),
            });
            return events;
        };
        let furniture = &self.map.furniture[index];
        let furniture_name = furniture.name.clone();
        let room = self.map.room_id_at(pos.x, pos.y).max(furniture.room_id);
        self.apply_furniture_trap_effect(
            hero,
            &name,
            room,
            index,
            &furniture_name,
            &trap_name,
            damage,
            turn,
            dice,
            &mut events,
        );
        events
    }

    /// Buscar tesoro resolviendo la carta al instante (API directa y tests).
    pub fn search_treasure(
        &mut self,
        hero: EntityId,
        turn: &mut HeroTurnState,
        dice: &mut dyn Dice,
        deck: &mut crate::game::TreasureDeck,
    ) -> Vec<Event> {
        let mut pending = None;
        self.search_treasure_inner(hero, turn, dice, deck, false, &mut pending)
    }

    /// Buscar tesoro dejando la carta robada pendiente de mostrar y resolver
    /// cuando el jugador pulse OK (flujo de la interfaz).
    pub fn search_treasure_deferred(
        &mut self,
        hero: EntityId,
        turn: &mut HeroTurnState,
        dice: &mut dyn Dice,
        deck: &mut crate::game::TreasureDeck,
    ) -> (Vec<Event>, Option<crate::game::TreasureCard>) {
        let mut pending = None;
        let events = self.search_treasure_inner(hero, turn, dice, deck, true, &mut pending);
        (events, pending)
    }

    /// Aplica el efecto de una carta de tesoro ya mostrada al jugador.
    pub fn resolve_treasure_card(
        &mut self,
        hero: EntityId,
        card: crate::game::TreasureCard,
        turn: &mut HeroTurnState,
        dice: &mut dyn Dice,
        deck: &mut crate::game::TreasureDeck,
    ) -> Vec<Event> {
        let actor_name = self
            .entity(hero)
            .map(|e| e.name().to_string())
            .unwrap_or_default();
        let mut events = Vec::new();
        self.resolve_treasure_card_events(
            hero,
            actor_name,
            card,
            turn,
            dice,
            deck,
            true,
            &mut events,
        );
        events
    }

    fn search_treasure_inner(
        &mut self,
        hero: EntityId,
        turn: &mut HeroTurnState,
        dice: &mut dyn Dice,
        deck: &mut crate::game::TreasureDeck,
        defer_cards: bool,
        pending_out: &mut Option<crate::game::TreasureCard>,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(actor) = self.entity(hero) else {
            return events;
        };
        let actor_name = actor.name().to_string();
        let origin = actor.position;
        let in_pit = actor.in_pit;
        if !turn.can_take_search_action() {
            events.push(Event::SearchResult(
                "Ya has realizado tu acción este turno; podrás buscar en el siguiente.".into(),
            ));
            return events;
        }
        if actor.vanish_active {
            events.push(Event::SearchResult(
                "Desaparecer: solo puedes moverte y abrir puertas.".into(),
            ));
            return events;
        }
        if let Some(blocked) = self.sharing_blocked(hero) {
            if let Event::Blocked { reason, .. } = blocked {
                events.push(Event::SearchResult(reason));
            }
            return events;
        }
        let room = self.map.room_id_at(origin.x, origin.y);
        // Desde un foso se registra como habitación independiente; en el
        // resto del tablero solo se busca en habitaciones.
        if room == 0 && !in_pit {
            events.push(Event::SearchResult(
                "Solo se buscan tesoros en habitaciones.".into(),
            ));
            return events;
        }
        // Las gárgolas-estatua inertes no impiden registrar la habitación.
        // Los Gremlins de Hielo sí dejan buscar, pero roban un objeto y huyen.
        let enemies_in_room = self.entities.iter().any(|e| {
            e.is_enemy()
                && e.is_alive()
                && !e.dormant
                && !Self::is_ice_gremlin_entity(e)
                && self.map.room_id_at(e.position.x, e.position.y) == room
        });
        if enemies_in_room && !in_pit {
            events.push(Event::SearchResult(
                "No puedes buscar tesoros con monstruos en la habitación.".into(),
            ));
            return events;
        }
        let key = self.search_key(hero);
        if self.searched_treasure.contains(&key) {
            events.push(Event::SearchResult(
                "Ya has buscado tesoro en esta habitación.".into(),
            ));
            return events;
        }
        self.gremlin_search_theft(hero, room, dice, &mut events);

        // Efectos de misión al registrar la habitación (llaves, puertas,
        // invocaciones...). Se disparan antes de resolver el tesoro.
        events.extend(self.fire_effects(
            EffectTrigger::SearchTreasure,
            EffectContext {
                hero: Some(hero),
                room: Some(room),
                ..Default::default()
            },
        ));

        // Trampa de cofre/mobiliario activa en la habitación: se dispara
        // antes de poder registrar nada (hay que desactivarla primero).
        let mut trapped = self
            .map
            .furniture
            .iter()
            .enumerate()
            .filter(|(_, f)| f.room_id == room || self.map.room_id_at(f.x, f.y) == room)
            .find_map(|(i, f)| {
                f.trap
                    .as_ref()
                    .filter(|t| t.active)
                    .map(|t| (i, f.name.clone(), t.name.clone(), t.damage))
            });
        if let Some((index, furniture_name, ..)) = trapped.clone()
            && furniture_name.to_lowercase().contains("cofre")
            && self
                .entity(hero)
                .is_some_and(|e| e.artifacts.iter().any(|a| a == "pergamino_hechizado"))
        {
            for f in self.map.furniture.iter_mut() {
                if f.room_id == room
                    && let Some(trap) = f.trap.as_mut()
                {
                    trap.active = false;
                }
            }
            if let Some(entity) = self.entity_mut(hero) {
                entity.artifacts.retain(|a| a != "pergamino_hechizado");
            }
            events.push(Event::ArtifactUsed {
                hero,
                name: actor_name.clone(),
                artifact: "Pergamino Hechizado".to_string(),
            });
            events.push(Event::Info(format!(
                "El Pergamino Hechizado abre {furniture_name} sin activar su trampa y se vuelve polvo."
            )));
            let _ = index;
            trapped = None;
        }
        if let Some((index, furniture_name, trap_name, damage)) = trapped {
            self.apply_furniture_trap_effect(
                hero,
                &actor_name,
                room,
                index,
                &furniture_name,
                &trap_name,
                damage,
                turn,
                dice,
                &mut events,
            );
            return events;
        }

        let key = self.search_key(hero);
        self.searched_treasure.insert(key);

        // Tesoro especial de la misión: lo encuentra el primer héroe que
        // registra la sala (oro, pergamino y/o arma), en lugar de robar carta.
        // Puede haber varios tesoros en la misma sala: se reclaman por
        // índice, uno por búsqueda, cada uno una sola vez.
        let pending = {
            let claimed = &self.claimed_special_idx;
            self.map
                .special_treasures
                .iter()
                .enumerate()
                .find(|(i, s)| s.room == room && !claimed.contains(i))
                .map(|(i, s)| (i, s.clone()))
        };
        if let Some((special_idx, special)) = pending {
            {
                // Restricciones de equipo también para el botín: si el héroe
                // no puede llevar el arma, no se reclama (otro podrá).
                if let Some(weapon_name) = special.weapon.clone() {
                    let blocked = self.entity(hero).and_then(|e| {
                        if let Some(reason) =
                            crate::entity::shared::weapon::deny_reason(e, &weapon_name)
                        {
                            return Some(reason);
                        }
                        if crate::game::shop::is_mage(e)
                            && matches!(
                                weapon_name.as_str(),
                                "Filo del Espíritu" | "Azote de Orcos"
                            )
                        {
                            return Some(format!("{} no puede llevar {}.", e.name(), weapon_name));
                        }
                        crate::game::shop::find_weapon_item(&weapon_name).and_then(|item| {
                            if item.no_mage && crate::game::shop::is_mage(e) {
                                Some(format!("{} no puede llevar {}.", e.name(), item.name))
                            } else {
                                crate::game::shop::class_deny_reason(e, &item)
                            }
                        })
                    });
                    if let Some(reason) = blocked {
                        turn.take_search_action();
                        events.push(Event::SearchResult(reason));
                        return events;
                    }
                }
                if let Some(armor_id) = special.armor.clone() {
                    let blocked = self
                        .entity(hero)
                        .and_then(|e| crate::game::shop::armor_deny_reason(e, &armor_id));
                    if let Some(reason) = blocked {
                        turn.take_search_action();
                        events.push(Event::SearchResult(reason));
                        return events;
                    }
                }
                if let Some(artifact) = special.artifact.clone() {
                    let blocked = self
                        .entity(hero)
                        .and_then(|e| Self::artifact_deny_reason(e, &artifact));
                    if let Some(reason) = blocked {
                        turn.take_search_action();
                        events.push(Event::SearchResult(reason));
                        return events;
                    }
                }
                self.claimed_special.insert(room);
                self.claimed_special_idx.insert(special_idx);
                if special.label.to_lowercase().contains("llave") {
                    self.grant_key(Some(hero), &special.label);
                    events.push(Event::Info(format!(
                        "{} encuentra {}.",
                        actor_name, special.label
                    )));
                }
                if special.gold > 0
                    && let Some(entity) = self.entity_mut(hero)
                {
                    entity.gold += special.gold;
                }
                if let Some(artifact) = special.artifact.clone() {
                    if let Some(entity) = self.entity_mut(hero)
                        && !entity.artifacts.contains(&artifact)
                    {
                        entity.artifacts.push(artifact.clone());
                        if artifact == "anillo_fuego" {
                            entity.fire_ring_uses = 2;
                        }
                        if artifact == "capa_elfica_paso" {
                            entity.capa_elfica_uses = 3;
                        }
                        if artifact == "esfera_celestial" {
                            entity.esfera_celestial_uses = 4;
                        }
                        if artifact == "baculo_ancestral" {
                            entity.baculo_ancestral_uses = 5;
                        }
                        if artifact == "vial_unguento" {
                            entity.vial_unguento_charges = 2;
                        }
                        entity.apply_item_body_bonus(&artifact, true);
                    }
                    if special.gold > 0 {
                        events.push(Event::GoldFound {
                            hero,
                            name: actor_name.clone(),
                            amount: special.gold,
                            card: None,
                        });
                    }
                    let artifact_name = match artifact.as_str() {
                        "retorno" => "Anillo del Retorno",
                        "estrella" => "Estrella de Occidente",
                        "hechizos" => "Anillo de Hechizos",
                        "anillo_fortaleza" => "Anillo de Fortaleza",
                        "craneo_zafiros" => "Cráneo de Zafiros",
                        "brazalete_raptor" => "Brazalete Raptoguardián",
                        "anillo_fuego" => "Anillo de Fuego",
                        "capa_elfica_paso" => "Capa Élfica de Paso",
                        "cenizas_fenix" => "Cenizas de Fénix",
                        "garra_cuervo" => "Garra de Cuervo",
                        "manto_sombras" => "Manto de las Sombras",
                        "botas_conejos" => "Botas de Conejo",
                        "brazalete_curacion" => "Brazalete de Curación",
                        "aguja_veneno" => "Aguja contra el Veneno",
                        "pluma_veneno" => "Pluma Anti Veneno",
                        "polvo_desaparicion" => "Polvo de Desaparición",
                        "amuleto_norte" => "Amuleto del Norte",
                        "brazaletes_elficos" => "Brazaletes Élficos",
                        "talisman_sabiduria" => "Talismán de la Sabiduría",
                        "botas_elficas" => "Botas Élficas",
                        "capa_mago" => "Capa de Mago",
                        "anillo_calidez" => "Anillo de Calidez",
                        "brazalete_hielo" => "Brazalete de Hielo",
                        "tomo_hechicero" => "Tomo de Hechicero",
                        "varita_magica" => "Varita Mágica",
                        "vara_telekinesis" => "Vara de Telekinesis",
                        "dedo_con_anillo" => "Dedo con Anillo",
                        "familiar_mago" => "Familiar de Mago",
                        "esfera_celestial" => "Esfera Celestial",
                        "pergamino_hechizado" => "Pergamino Hechizado",
                        "varita_hueso" => "Varita de Hueso",
                        "baculo_ancestral" => "Báculo Ancestral",
                        "raquetas_nieve" => "Raquetas de Nieve de Velocidad",
                        "vial_unguento" => "Vial de Ungüento Protector",
                        "aceite_inmunidad" => "Aceite de Inmunidad",
                        "cuerno_guerra" => "Cuerno de Guerra de Mando",
                        "relicario_sigmar" => "El Relicario de Sigmar",
                        _ => "Artefacto",
                    };
                    turn.take_search_action();
                    events.push(Event::ArtifactFound {
                        hero,
                        name: actor_name,
                        artifact: artifact_name.to_string(),
                    });
                    return events;
                }
                if let Some(armor_id) = special.armor.clone() {
                    let armor_name = crate::game::shop::armor_item(&armor_id)
                        .map(|item| item.name.to_string())
                        .unwrap_or_else(|| armor_id.clone());
                    if let Some(entity) = self.entity_mut(hero)
                        && !entity.has_armor_piece(&armor_id)
                    {
                        entity.armor_items.push(armor_id.clone());
                        entity.apply_item_body_bonus(&armor_id, true);
                    }
                    if special.gold > 0 {
                        events.push(Event::GoldFound {
                            hero,
                            name: actor_name.clone(),
                            amount: special.gold,
                            card: None,
                        });
                    }
                    turn.take_search_action();
                    events.push(Event::ArmorFound {
                        hero,
                        name: actor_name,
                        armor: armor_name,
                    });
                    return events;
                }
                if let Some(equipment) = special.equipment.clone() {
                    if let Some(entity) = self.entity_mut(hero) {
                        crate::game::shop::give_special_equipment(
                            entity,
                            &equipment,
                            special.equipment_count,
                        );
                    }
                    let count = special.equipment_count.max(1);
                    if special.gold > 0 {
                        if let Some(entity) = self.entity_mut(hero) {
                            entity.gold += special.gold;
                        }
                        events.push(Event::GoldFound {
                            hero,
                            name: actor_name.clone(),
                            amount: special.gold,
                            card: None,
                        });
                    }
                    turn.take_search_action();
                    let item_name = crate::game::shop::special_equipment_name(&equipment);
                    events.push(Event::Info(format!(
                        "{} encuentra {}: {} x{}.",
                        actor_name, special.label, item_name, count
                    )));
                    return events;
                }
                if let Some(scroll) = special.scroll.clone() {
                    if let Some(entity) = self.entity_mut(hero) {
                        entity.scrolls.push(scroll.clone());
                    }
                    turn.take_search_action();
                    events.push(Event::ScrollFound {
                        hero,
                        name: actor_name,
                        scroll,
                    });
                    return events;
                }
                if let Some(weapon_name) = special.weapon.clone() {
                    if let Some(weapon) = crate::entity::shared::weapon::by_name(&weapon_name) {
                        let attack = weapon.attack_dice;
                        if let Some(entity) = self.entity_mut(hero) {
                            if !entity.weapons.iter().any(|w| w.name == weapon.name) {
                                entity.weapons.push(weapon.clone());
                            }
                            entity.weapon = Some(weapon.clone());
                            entity.combat.attack = attack;
                        }
                    }
                    turn.take_search_action();
                    events.push(Event::WeaponFound {
                        hero,
                        name: actor_name,
                        weapon: weapon_name,
                    });
                    return events;
                }
                if let Some(reagent_id) = special.reagent.clone() {
                    let reagent_name = crate::game::alchemy::ReagentKind::from_id(&reagent_id)
                        .map(|r| r.name().to_string())
                        .unwrap_or_else(|| reagent_id.clone());
                    if let Some(entity) = self.entity_mut(hero) {
                        entity.reagents.push(reagent_id.clone());
                    }
                    turn.take_search_action();
                    events.push(Event::Info(format!(
                        "{} encuentra {}: {}.",
                        actor_name, special.label, reagent_name
                    )));
                    return events;
                }
                let mut extra = String::new();
                if special.random_potion {
                    if let Some(potion) = self.alchemy_deck.draw() {
                        let potion_name = potion.name.clone();
                        if let Some(entity) = self.entity_mut(hero) {
                            entity.potions.push(potion);
                        }
                        events.push(Event::PotionFound {
                            hero,
                            name: actor_name.clone(),
                            potion: potion_name.clone(),
                        });
                        extra = format!(" + {potion_name} (Alquimia)");
                    } else {
                        extra = " (mazo de Alquimia vacío)".to_string();
                    }
                }
                if let Some(potion_name) = special.potion.clone()
                    && let Some(potion) = crate::entity::shared::potion::by_name_for(
                        &potion_name,
                        self.map.delthrak_potions,
                    )
                {
                    if let Some(entity) = self.entity_mut(hero) {
                        entity.potions.push(potion.clone());
                    }
                    events.push(Event::PotionFound {
                        hero,
                        name: actor_name.clone(),
                        potion: potion.name.clone(),
                    });
                    extra = format!(" + {}", potion.name);
                }
                turn.take_search_action();
                events.push(Event::SearchResult(
                    if special.gold > 0 || !extra.is_empty() {
                        if special.gold > 0 {
                            format!(
                                "{}: {} monedas de oro{}.",
                                special.label, special.gold, extra
                            )
                        } else {
                            format!("{}:{}.", special.label, extra)
                        }
                    } else {
                        format!("{}: nada de valor.", special.label)
                    },
                ));
                return events;
            }
        }

        let card = loop {
            let Some(card) = deck.draw() else {
                turn.take_search_action();
                events.push(Event::SearchResult(
                    "Registras la habitación pero no encuentras ningún tesoro.".into(),
                ));
                return events;
            };
            let ignored = matches!(
                card,
                crate::game::TreasureCard::Hazard { .. }
                    | crate::game::TreasureCard::WanderingMonster
            );
            let has_parchment = self
                .entity(hero)
                .is_some_and(|e| e.artifacts.iter().any(|a| a == "pergamino_hechizado"));
            if ignored && has_parchment {
                if let Some(entity) = self.entity_mut(hero) {
                    entity.artifacts.retain(|a| a != "pergamino_hechizado");
                }
                events.push(Event::ArtifactUsed {
                    hero,
                    name: actor_name.clone(),
                    artifact: "Pergamino Hechizado".to_string(),
                });
                events.push(Event::Info(format!(
                    "El Pergamino Hechizado ignora {} y se vuelve polvo.",
                    card.titulo()
                )));
                deck.return_to_deck(card, dice);
                continue;
            }
            break card;
        };
        if defer_cards {
            turn.take_search_action();
            *pending_out = Some(card.clone());
            events.push(Event::TreasureCardShown {
                hero,
                name: actor_name,
                title: card.titulo(),
                text: card.texto_carta(),
            });
            return events;
        }
        let actor_name = self
            .entity(hero)
            .map(|e| e.name().to_string())
            .unwrap_or_default();
        self.resolve_treasure_card_events(
            hero,
            actor_name,
            card,
            turn,
            dice,
            deck,
            false,
            &mut events,
        );
        events
    }

    #[allow(clippy::too_many_arguments)]
    fn resolve_treasure_card_events(
        &mut self,
        hero: EntityId,
        actor_name: String,
        card: crate::game::TreasureCard,
        turn: &mut HeroTurnState,
        dice: &mut dyn Dice,
        deck: &mut crate::game::TreasureDeck,
        card_already_shown: bool,
        events: &mut Vec<Event>,
    ) {
        let returned = if card.returns_to_deck() {
            Some(card.clone())
        } else {
            None
        };
        let describe = card.describe();
        let card_title = card.titulo();
        match card {
            crate::game::TreasureCard::Gold { amount, .. } => {
                if let Some(entity) = self.entity_mut(hero) {
                    entity.gold += amount;
                }
                turn.take_search_action();
                events.push(Event::GoldFound {
                    hero,
                    name: actor_name,
                    amount,
                    card: if card_already_shown {
                        None
                    } else {
                        Some(describe)
                    },
                });
            }
            crate::game::TreasureCard::Potion(potion) => {
                let potion_name = potion.name.clone();
                if let Some(entity) = self.entity_mut(hero) {
                    entity.potions.push(potion);
                }
                turn.take_search_action();
                events.push(Event::PotionFound {
                    hero,
                    name: actor_name,
                    potion: potion_name,
                });
            }
            crate::game::TreasureCard::Hazard { damage, .. } => {
                if let Some(entity) = self.entity_mut(hero) {
                    entity.take_damage(damage);
                }
                turn.take_search_action();
                turn.end_turn();
                events.push(Event::HazardDrawn {
                    hero,
                    name: actor_name,
                    hazard: card_title,
                    damage,
                    card: if card_already_shown {
                        None
                    } else {
                        Some(describe)
                    },
                });
            }
            crate::game::TreasureCard::WanderingMonster => {
                turn.take_search_action();
                if !card_already_shown {
                    events.push(Event::SearchResult(describe));
                }
                let engendro = self
                    .wandering
                    .first()
                    .is_some_and(|r| crate::entity::enemy::normalize_race(r) == "engendro");
                events.extend(self.spawn_wandering_monster(hero, dice));
                if engendro {
                    turn.end_turn();
                }
            }
            crate::game::TreasureCard::Nothing => {
                turn.take_search_action();
                events.push(if card_already_shown {
                    Event::Info("No encuentras nada de valor.".into())
                } else {
                    Event::SearchResult(describe)
                });
            }
            crate::game::TreasureCard::Special { id } => {
                turn.take_search_action();
                let mut aviso = if card_already_shown {
                    String::new()
                } else {
                    describe
                };
                match id.as_str() {
                    "congelado_veneno" | "luna_veneno" => {
                        let face = dice.face();
                        let outcome = if face.is_skull() {
                            let lost = self
                                .entity_mut(hero)
                                .map(|entity| entity.take_mind_damage(1))
                                .unwrap_or(1);
                            if lost == 0 {
                                format!(
                                    "{} saca {} y la Esfera Celestial absorbe el Punto Mental.",
                                    actor_name,
                                    face.glyph()
                                )
                            } else {
                                format!(
                                    "{} saca {} y pierde 1 Punto Mental.",
                                    actor_name,
                                    face.glyph()
                                )
                            }
                        } else {
                            format!("{} saca {} y no sufre daño.", actor_name, face.glyph())
                        };
                        aviso.push_str("\n\n");
                        aviso.push_str(&outcome);
                    }
                    "espejo_capa_elfica_paso" => {
                        if let Some(entity) = self.entity_mut(hero)
                            && !entity.artifacts.iter().any(|a| a == "capa_elfica_paso")
                        {
                            entity.artifacts.push("capa_elfica_paso".to_string());
                            entity.capa_elfica_uses = 3;
                        }
                        aviso.push_str("\n\nSe guarda como artefacto en la mochila (3 usos).");
                    }
                    "espejo_paseo_aereo" => {
                        if let Some(entity) = self.entity_mut(hero) {
                            entity.air_walk = true;
                        }
                        aviso.push_str(
                                "\n\nCaminas sobre una barrera de aire este turno: no activas Trampas y puedes cruzar fosos si hay una casilla desocupada al otro lado.",
                            );
                    }
                    _ => {}
                }
                let aviso = aviso.trim().to_string();
                if !aviso.is_empty() {
                    events.push(Event::SearchResult(aviso));
                }
            }
        }
        if let Some(card) = returned {
            deck.return_to_deck(card, dice);
        }
    }

    /// Un monstruo errante sale junto al héroe y lo ataca de inmediato.
    /// Después permanece en el tablero como un monstruo normal.
    /// Reto del Caballero: si un Caballero en la misma habitación lo tiene
    /// armado, el errante sale junto a él y lo ataca a él.
    pub fn spawn_wandering_monster(&mut self, near: EntityId, dice: &mut dyn Dice) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(searcher) = self.entity(near) else {
            return events;
        };
        // Reto del Caballero: redirige el encuentro al retador.
        let mut target_id = near;
        let searcher_room = self
            .map
            .room_id_at(searcher.position.x, searcher.position.y);
        let challenger = self.living_heroes().into_iter().find(|id| {
            self.entity(*id).is_some_and(|e| {
                e.is_alive()
                    && self.map.room_id_at(e.position.x, e.position.y) == searcher_room
                    && (e.challenge_armed
                        || (e.is_hero()
                            && e.identity.class == "Knight"
                            && e.has_unused_spell_effect(
                                crate::entity::shared::spell::SpellEffect::KnightChallenge,
                            )))
            })
        });
        if let Some(cid) = challenger {
            if let Some(e) = self.entity_mut(cid) {
                if e.challenge_armed {
                    e.challenge_armed = false;
                } else if let Some(idx) = e.spells.iter().enumerate().find_map(|(i, sp)| {
                    (sp.effect == crate::entity::shared::spell::SpellEffect::KnightChallenge
                        && !e.spell_used.get(i).copied().unwrap_or(true))
                    .then_some(i)
                }) && let Some(used) = e.spell_used.get_mut(idx)
                {
                    *used = true;
                }
            }
            target_id = cid;
            events.push(Event::Info(
                "¡Reto del Caballero! El errante va a por él.".into(),
            ));
        }
        let Some(searcher) = self.entity(target_id) else {
            return events;
        };
        let origin = searcher.position;
        let room = self.map.room_id_at(origin.x, origin.y);
        // Si la misión tiene errante alternativo sin disfraz, se usa según
        // lleve o no el grupo Fichas de Disfraz (La Luna del Terror M3/M5).
        let race_pool: Vec<String> = if !self.disguised
            && let Some(alt) = &self.map.wandering_undisguised
        {
            alt.clone()
        } else {
            self.wandering.clone()
        };
        let race = race_pool
            .first()
            .cloned()
            .unwrap_or_else(|| "Goblin".to_string());
        let is_thief = matches!(
            crate::game::cartas::normalizar(&race).as_str(),
            "ladron" | "ladrón" | "thief"
        ) || race.to_lowercase().contains("ladr");
        if is_thief && !self.disguised {
            let stolen = if let Some(hero) = self.entity_mut(target_id) {
                let amount = hero.gold.min(25);
                hero.gold -= amount;
                amount
            } else {
                0
            };
            let hero_name = self
                .entity(target_id)
                .map(|e| e.name().to_string())
                .unwrap_or_default();
            if stolen > 0 {
                events.push(Event::Info(format!(
                    "¡Un Ladrón errante roba {stolen} monedas de oro a {hero_name} y huye!"
                )));
                return events;
            }
        }
        // Delthrak: el errante Engendro coloca una ficha de Engendro sobre la
        // carta del Héroe que la robó (su turno termina de inmediato).
        if crate::entity::enemy::normalize_race(&race) == "engendro" {
            if let Some(entity) = self.entity_mut(target_id) {
                entity.spawnlings = entity.spawnlings.saturating_add(1);
            }
            let hero_name = self
                .entity(target_id)
                .map(|e| e.name().to_string())
                .unwrap_or_default();
            events.push(Event::Info(format!(
                "Un Engendro se adhiere a la carta de {hero_name}."
            )));
            return events;
        }
        // Varias entradas iguales (p. ej. «Goblin, Goblin») son varios
        // monstruos errantes; si son distintas, se usa la primera.
        let spawn_count = if race_pool.iter().all(|r| r.eq_ignore_ascii_case(&race)) {
            race_pool.len().max(1)
        } else {
            1
        };
        let free_spots = self.free_spots_adjacent(origin, spawn_count);
        if free_spots.is_empty() {
            events.push(Event::Info(
                "Oyes algo en las paredes... pero no hay sitio para que salga.".into(),
            ));
            return events;
        }
        for spot in free_spots {
            if !self.entity(target_id).is_some_and(|e| e.is_alive()) {
                break;
            }
            let mut monster = crate::entity::enemy::new_enemy(&race, "Minion", None, spot, room);
            monster.active = true;
            let monster_name = monster.name().to_string();
            let monster_id = self.add_entity(monster);
            events.push(Event::WanderingMonster {
                enemy: monster_id,
                name: monster_name.clone(),
                pos: spot,
            });
            // Ataque inmediato solo contra el buscador (o el retador).
            if let (Some(attacker), Some(defender)) =
                (self.entity(monster_id), self.entity(target_id))
            {
                let attack_dice = attacker.attack_dice();
                if attack_dice == 0 {
                    continue;
                }
                let defense_dice = defender.defense_dice();
                let defender_is_hero = defender.is_hero() || defender.is_ally();
                let defender_name = defender.name().to_string();
                let attack_faces = crate::dice::roll_attack_faces(dice, attack_dice);
                let attack_hits = attack_faces.iter().filter(|f| f.is_skull()).count() as u8;
                let (defense_faces, defense_blocks) = if attack_hits == 0 {
                    (Vec::new(), 0)
                } else {
                    let faces =
                        crate::dice::roll_defense_faces(dice, defense_dice, defender_is_hero);
                    let blocks = faces
                        .iter()
                        .filter(|f| {
                            if defender_is_hero {
                                f.is_white()
                            } else {
                                f.is_black()
                            }
                        })
                        .count() as u8;
                    (faces, blocks)
                };
                let mut damage = attack_hits.saturating_sub(defense_blocks);
                if self.try_parry(target_id, damage) {
                    damage = 0;
                    events.push(Event::Info(
                        "¡Parada con Escudo! El daño queda cancelado.".into(),
                    ));
                }
                if damage > 0 && self.try_dark_wings_reaction(target_id, damage) {
                    damage = 0;
                }
                if damage > 0
                    && let Some(defender) = self.entity_mut(target_id)
                {
                    defender.take_damage(damage);
                }
                let killed = self
                    .entity(target_id)
                    .map(|e| !e.is_alive())
                    .unwrap_or(true);
                events.push(Event::AttackResolved {
                    attacker: monster_id,
                    attacker_name: monster_name,
                    defender: target_id,
                    defender_name,
                    attack_dice,
                    defense_dice,
                    attack_hits,
                    attack_faces,
                    defense_blocks,
                    defense_faces,
                    defender_is_hero,
                    damage,
                    killed,
                    blunt: false,
                    stunned: false,
                });
            }
        }
        events
    }

    /// Huecos libres adyacentes (8 direcciones) alrededor de `origin`.
    fn free_spots_adjacent(&self, origin: Position, limit: usize) -> Vec<Position> {
        let mut out = Vec::new();
        for (dx, dy) in [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
        ] {
            if out.len() >= limit {
                break;
            }
            let pos = origin.offset(dx, dy);
            if self.map.in_bounds(pos.x, pos.y)
                && self.map.is_walkable(pos.x, pos.y)
                && !self.is_tile_occupied(pos.x, pos.y, None)
            {
                out.push(pos);
            }
        }
        out
    }

    pub(crate) fn search_area(&self, origin: Position, room: u32) -> Vec<(i32, i32)> {
        // Reglas: solo se busca en la MISMA habitación o pasillo donde está
        // el Héroe. No se cuentan habitaciones contiguas aunque estén
        // visibles a través de una puerta abierta.
        let mut result = Vec::new();
        let mut included: HashSet<(i32, i32)> = HashSet::new();
        if room > 0 {
            for y in 0..self.map.height as i32 {
                for x in 0..self.map.width as i32 {
                    if self.map.room_id_at(x, y) == room {
                        included.insert((x, y));
                        result.push((x, y));
                    }
                }
            }
            // Puertas secretas de casilla incrustadas en las paredes de la
            // sala: cuentan como parte de la sala que tocan.
            for y in 0..self.map.height as i32 {
                for x in 0..self.map.width as i32 {
                    if !matches!(self.map.tile_at(x, y), Some(Tile::SecretDoor { .. })) {
                        continue;
                    }
                    let touches_room = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                        .into_iter()
                        .any(|(dx, dy)| self.map.room_id_at(x + dx, y + dy) == room);
                    if touches_room && included.insert((x, y)) {
                        result.push((x, y));
                    }
                }
            }
            return result;
        }
        // Pasillo: solo el tramo de pasillo conectado con el Héroe, sin
        // cruzar puertas cerradas ni entrar en salas.
        let mut queue = std::collections::VecDeque::new();
        if self.map.in_bounds(origin.x, origin.y) && self.map.room_id_at(origin.x, origin.y) == 0 {
            included.insert((origin.x, origin.y));
            queue.push_back((origin.x, origin.y));
        }
        while let Some((x, y)) = queue.pop_front() {
            result.push((x, y));
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                if !self.map.in_bounds(nx, ny) {
                    continue;
                }
                if matches!(self.map.tile_at(nx, ny), Some(Tile::SecretDoor { .. })) {
                    if included.insert((nx, ny)) {
                        result.push((nx, ny));
                    }
                    continue;
                }
                if self.map.room_id_at(nx, ny) != 0
                    || included.contains(&(nx, ny))
                    || !self.map.is_walkable_or_door(nx, ny)
                    || self.map.edge_blocked(x, y, nx, ny)
                {
                    continue;
                }
                included.insert((nx, ny));
                queue.push_back((nx, ny));
            }
        }
        result
    }

    /// Elimina entidades muertas y devuelve los eventos de muerte. El botín de
    /// un héroe muerto (oro, pociones y arma) queda en su casilla si hay otro
    /// héroe vivo en la habitación; si no, los monstruos lo reclaman y se pierde.
    pub fn remove_dead(&mut self, dice: &mut dyn Dice) -> Vec<Event> {
        let mut events = Vec::new();
        let killer = self.last_killer.take();
        // Muro de Hielo: las fichas creadas por un lanzador desaparecen al morir.
        let dead: HashSet<EntityId> = self
            .entities
            .iter()
            .filter(|e| !e.is_alive())
            .map(|e| e.id)
            .collect();
        if !dead.is_empty() {
            self.ice_cells
                .retain(|c| c.caster.is_none_or(|id| !dead.contains(&id)));
        }
        // Brazalete de Curación: si su portador cae a 0 PC, se usa de inmediato
        // para recuperar 2 PC (una vez por misión).
        let bracelet_hero = self
            .entities
            .iter()
            .find(|e| {
                e.is_hero()
                    && !e.is_alive()
                    && !e.sacrificed
                    && e.artifacts.iter().any(|a| a == "brazalete_curacion")
                    && !e.healing_bracelet_used
            })
            .map(|e| e.id);
        if let Some(id) = bracelet_hero {
            let name = self
                .entity(id)
                .map(|e| e.name().to_string())
                .unwrap_or_default();
            if let Some(entity) = self.entity_mut(id) {
                entity.healing_bracelet_used = true;
                entity.vitality.body = 2.min(entity.vitality.max_body);
            }
            events.push(Event::ArtifactUsed {
                hero: id,
                name: name.clone(),
                artifact: "Brazalete de Curación".to_string(),
            });
            events.push(Event::Info(format!(
                "¡El Brazalete de Curación salva a {name} y le restaura 2 PC!"
            )));
        }
        // Cenizas de Fénix: una vez por misión, cuando cualquier Héroe queda
        // a 0 PC puede quedar a 1; tras usarlas se tira 1 Dado Rojo y con 5-6
        // se pierden.
        let ash_holder = self
            .entities
            .iter()
            .find(|e| {
                e.is_hero()
                    && !e.sacrificed
                    && e.artifacts.iter().any(|a| a == "cenizas_fenix")
                    && !e.phoenix_ashes_used
            })
            .map(|e| e.id);
        let dying_hero = self
            .entities
            .iter()
            .find(|e| e.is_hero() && !e.is_alive() && !e.sacrificed)
            .map(|e| e.id);
        if let (Some(holder), Some(dying)) = (ash_holder, dying_hero) {
            let holder_name = self
                .entity(holder)
                .map(|e| e.name().to_string())
                .unwrap_or_default();
            let dying_name = self
                .entity(dying)
                .map(|e| e.name().to_string())
                .unwrap_or_default();
            if let Some(entity) = self.entity_mut(dying) {
                entity.vitality.body = 1;
            }
            if let Some(entity) = self.entity_mut(holder) {
                entity.phoenix_ashes_used = true;
            }
            let roll = dice.d6();
            let lost = roll >= 5;
            if lost && let Some(entity) = self.entity_mut(holder) {
                entity.artifacts.retain(|a| a != "cenizas_fenix");
            }
            events.push(Event::ArtifactUsed {
                hero: holder,
                name: holder_name,
                artifact: "Cenizas de Fénix".to_string(),
            });
            events.push(Event::Info(format!(
                "¡Las Cenizas de Fénix salvan a {dying_name} con 1 PC! Dado Rojo: {roll}: {}",
                if lost {
                    "las Cenizas se pierden."
                } else {
                    "conservas las Cenizas."
                }
            )));
        }
        // Salvación a 0 Puntos: beber una poción curativa de inmediato.
        let dying: Vec<EntityId> = self
            .entities
            .iter()
            .filter(|e| {
                e.is_hero()
                    && !e.is_alive()
                    && !e.sacrificed
                    && e.potions.iter().any(|p| p.saves_from_death())
            })
            .map(|e| e.id)
            .collect();
        for id in dying {
            let best = self.entity(id).and_then(|e| {
                e.potions
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| p.saves_from_death())
                    .max_by_key(|(_, p)| match &p.effect {
                        crate::entity::shared::PotionEffect::FullRestore => 100,
                        crate::entity::shared::PotionEffect::RestoreRedDie => 50,
                        crate::entity::shared::PotionEffect::Restore(n) => *n,
                        _ => 0,
                    })
                    .map(|(i, _)| i)
            });
            if let Some(index) = best
                && let Some((potion, text, roll)) = self
                    .entity_mut(id)
                    .and_then(|e| e.drink_potion_with_roll(index, dice))
                && self.entity(id).map(|e| e.is_alive()).unwrap_or(false)
                && let Some(entity) = self.entity(id)
            {
                events.push(Event::PotionDrunk {
                    hero: id,
                    name: entity.name().to_string(),
                    potion: potion.clone(),
                    text: text.clone(),
                    roll,
                });
                events.push(Event::Info(format!(
                    "¡{} se salva de la muerte con {}!",
                    entity.name(),
                    potion
                )));
            }
        }
        // Salvación con magia a 0 Puntos: si no hay poción (o no bastó),
        // el héroe se lanza su mejor curación sin usar (o un pergamino).
        let still_dying: Vec<EntityId> = self
            .entities
            .iter()
            .filter(|e| e.is_hero() && !e.is_alive() && !e.sacrificed)
            .map(|e| e.id)
            .collect();
        for id in still_dying {
            // Mejor hechizo propio sin usar que cure al lanzador.
            let best = self.entity(id).and_then(|e| {
                e.spells
                    .iter()
                    .enumerate()
                    .filter(|(i, s)| {
                        !e.spell_used.get(*i).copied().unwrap_or(true)
                            && matches!(
                                s.effect,
                                crate::entity::shared::SpellEffect::HealMajor
                                    | crate::entity::shared::SpellEffect::HealingSong
                            )
                    })
                    .max_by_key(|(_, s)| match s.effect {
                        crate::entity::shared::SpellEffect::HealMajor => 4,
                        _ => 2,
                    })
                    .map(|(i, s)| (i, s.name.clone(), s.effect))
            });
            if let Some((index, spell_name, effect)) = best {
                if let Some(entity) = self.entity_mut(id) {
                    if let Some(used) = entity.spell_used.get_mut(index) {
                        *used = true;
                    }
                    // Cura Corporal / Agua Milagrosa / Fuerza Vital: hasta 4.
                    // Canción Curativa: 2 (más 2 a los visibles, abajo).
                    entity.heal(
                        if matches!(effect, crate::entity::shared::SpellEffect::HealMajor) {
                            4
                        } else {
                            2
                        },
                    );
                }
                // Canción Curativa también alivia a los héroes visibles.
                if matches!(effect, crate::entity::shared::SpellEffect::HealingSong) {
                    let allies: Vec<EntityId> = self
                        .living_heroes()
                        .into_iter()
                        .filter(|ally| *ally != id && self.can_see(id, *ally))
                        .collect();
                    for ally in allies {
                        if let Some(entity) = self.entity_mut(ally) {
                            entity.heal(2);
                        }
                    }
                }
                if self.entity(id).map(|e| e.is_alive()).unwrap_or(false) {
                    if let Some(entity) = self.entity(id) {
                        let name = entity.name().to_string();
                        events.push(Event::SpellCast {
                            caster: id,
                            caster_name: name.clone(),
                            spell: spell_name.clone(),
                            target_name: Some(name.clone()),
                            target_pos: Some(entity.position),
                            text: "cura sus heridas al borde de la muerte".into(),
                        });
                        events.push(Event::Info(format!(
                            "¡{name} se salva de la muerte con {spell_name}!"
                        )));
                    }
                    continue;
                }
            }
            // Último recurso: un pergamino de curación.
            let scroll = self.entity(id).and_then(|e| {
                e.scrolls.iter().find_map(|s| {
                    crate::entity::shared::spell::by_name(s).and_then(|spell| {
                        matches!(
                            spell.effect,
                            crate::entity::shared::SpellEffect::HealMajor
                                | crate::entity::shared::SpellEffect::HealingSong
                        )
                        .then(|| spell.name.clone())
                    })
                })
            });
            if let Some(scroll_name) = scroll {
                if let Some(entity) = self.entity_mut(id) {
                    entity.heal(4);
                    entity.scrolls.retain(|s| s != &scroll_name);
                }
                if self.entity(id).map(|e| e.is_alive()).unwrap_or(false)
                    && let Some(entity) = self.entity(id)
                {
                    let name = entity.name().to_string();
                    events.push(Event::SpellCast {
                        caster: id,
                        caster_name: name.clone(),
                        spell: scroll_name.clone(),
                        target_name: Some(name.clone()),
                        target_pos: Some(entity.position),
                        text: "cura sus heridas al borde de la muerte".into(),
                    });
                    events.push(Event::Info(format!(
                            "¡{name} se salva de la muerte con un pergamino de {scroll_name}! (se convierte en polvo)"
                        )));
                }
            }
        }
        // El oro de la mina desaparece con el héroe que lo llevaba.
        let mine_amount = self.map.mine_gold.as_ref().map(|g| g.amount).unwrap_or(0);
        let mut mine_lost = false;
        for entity in self.entities.iter_mut() {
            if entity.carrying_mine_gold && !entity.is_alive() {
                entity.gold = entity.gold.saturating_sub(mine_amount);
                entity.carrying_mine_gold = false;
                mine_lost = true;
            }
        }
        if mine_lost {
            self.mine_gold_carrier = None;
        }
        // Delthrak: Gretzl la Oradora se transforma en Araña Demoníaca y
        // después en Simia Demoníaca al ser derrotada, conservando la casilla.
        let gretzl_next = self
            .entities
            .iter()
            .find(|e| {
                !e.is_alive()
                    && e.is_enemy()
                    && matches!(
                        e.identity.name.as_str(),
                        "Gretzl la Oradora" | "Gretzl la Araña Demoníaca"
                    )
            })
            .map(|e| (e.id, e.identity.name.clone()));
        if let Some((id, form)) = gretzl_next {
            let (name, body, mind, attack, defense, movimento, agile, poisonous) =
                if form == "Gretzl la Oradora" {
                    ("Gretzl la Araña Demoníaca", 4, 3, 5, 4, 8, true, true)
                } else {
                    ("Gretzl la Simia Demoníaca", 6, 1, 6, 2, 8, true, false)
                };
            if let Some(e) = self.entity_mut(id) {
                e.identity.name = name.to_string();
                e.identity.race = "Abomination".to_string();
                e.vitality.body = body;
                e.vitality.max_body = body;
                e.vitality.mind = mind;
                e.vitality.max_mind = mind;
                e.combat.attack = attack;
                e.combat.defense = defense;
                e.fixed_movement = movimento;
                e.abilities.agile = agile;
                e.abilities.poisonous = poisonous;
                e.abilities.cunning_strategist = false;
                e.dark_wings = false;
                e.abilities.counter_spell = false;
                e.terror_spells.clear();
                e.terror_used.clear();
            }
            events.push(Event::Info(format!("¡Gretzl se transforma en {name}!")));
        }

        // Delthrak: Gruulob pasa a su Forma de Demonio al caer.
        let gruulob = self
            .entities
            .iter()
            .find(|e| {
                !e.is_alive() && e.is_enemy() && {
                    let n = e.identity.name.to_ascii_lowercase();
                    (n.contains("gruulob") || n.contains("groolub")) && !n.contains("demonio")
                }
            })
            .map(|e| e.id);
        if let Some(id) = gruulob {
            if let Some(e) = self.entity_mut(id) {
                e.identity.name = "Gruulob, Forma de Demonio".to_string();
                e.vitality.body = 3;
                e.vitality.max_body = 3;
                e.vitality.mind = 4;
                e.vitality.max_mind = 4;
                e.combat.attack = 4;
                e.combat.defense = 5;
                e.fixed_movement = 6;
                e.active = true;
                e.dormant = false;
                e.stun_immune = true;
            }
            events.push(Event::Info(
                "¡Gruulob adopta su Forma de Demonio y continúa el combate!".into(),
            ));
        }

        // Delthrak: el Vástago Putrefacto puede sacrificar un Zarcillo vivo
        // para conservar 1 Punto Corporal al llegar a 0.
        let dying_vastago = self
            .entities
            .iter()
            .find(|e| {
                !e.is_alive() && e.is_enemy() && e.identity.name.to_lowercase().contains("vástago")
            })
            .map(|e| e.id);
        if let Some(vastago) = dying_vastago {
            let zarcillo = self
                .entities
                .iter()
                .find(|e| e.is_alive() && e.identity.name.eq_ignore_ascii_case("Zarzillo"))
                .map(|e| e.id);
            if let Some(zarcillo_id) = zarcillo {
                self.entities.retain(|e| e.id != zarcillo_id);
                if let Some(v) = self.entity_mut(vastago) {
                    v.vitality.body = 1;
                }
                events.push(Event::Info(
                    "¡El Vástago Putrefacto sacrifica un Zarzillo y conserva 1 PC!".into(),
                ));
            }
        }
        // Delthrak (M4-E): si un Goblin cae en la sala del Núcleo de cristal
        // y el Núcleo sigue vivo, se alza como Calavera de la Maldición.
        let core_rooms: Vec<u32> = self
            .entities
            .iter()
            .filter(|e| {
                e.is_alive()
                    && crate::entity::enemy::normalize_race(&e.identity.race) == "crystalcore"
            })
            .map(|e| self.map.room_id_at(e.position.x, e.position.y))
            .collect();
        if !core_rooms.is_empty() {
            let to_raise: Vec<EntityId> = self
                .entities
                .iter()
                .filter(|e| {
                    !e.is_alive()
                        && crate::entity::enemy::normalize_race(&e.identity.race) == "goblin"
                        && core_rooms.contains(&self.map.room_id_at(e.position.x, e.position.y))
                })
                .map(|e| e.id)
                .collect();
            for id in to_raise {
                if let Some(e) = self.entity_mut(id) {
                    e.identity.name = "Calavera de la Maldición".to_string();
                    e.identity.race = "Skullblight".to_string();
                    e.vitality.body = 2;
                    e.vitality.max_body = 2;
                    e.vitality.mind = 0;
                    e.vitality.max_mind = 0;
                    e.combat.attack = 3;
                    e.combat.defense = 2;
                    e.fixed_movement = 6;
                    e.abilities.grasping_roots = true;
                    e.abilities.agile = false;
                    e.abilities.poisonous = false;
                    e.abilities.spawner = false;
                    e.abilities.ranged = false;
                    e.active = true;
                    e.dormant = false;
                }
                events.push(Event::Info(
                    "¡Un Goblin caído se alza como Calavera de la Maldición junto al Núcleo de cristal!"
                        .into(),
                ));
            }
        }
        // Elixir de Vida: devuelve la vida a un Héroe caído (una sola vez).
        let revivable: Vec<EntityId> = self
            .entities
            .iter()
            .filter(|e| {
                e.is_hero()
                    && !e.is_alive()
                    && !e.sacrificed
                    && e.potions
                        .iter()
                        .any(|p| matches!(p.effect, crate::entity::shared::PotionEffect::Revive))
            })
            .map(|e| e.id)
            .collect();
        for id in revivable {
            let mut revived_name = String::new();
            if let Some(e) = self.entity_mut(id) {
                if let Some(idx) = e
                    .potions
                    .iter()
                    .position(|p| matches!(p.effect, crate::entity::shared::PotionEffect::Revive))
                {
                    e.potions.remove(idx);
                }
                e.vitality.body = e.vitality.max_body;
                e.vitality.mind = e.vitality.max_mind;
                e.in_pit = false;
                e.tangled = false;
                revived_name = e.name().to_string();
            }
            events.push(Event::Info(format!(
                "¡El Elixir de Vida devuelve a la vida a {revived_name}!"
            )));
        }
        // Cambiaformas (Torre de Kellar M9): al caer adopta otra forma de
        // monstruo; solo desaparece si la nueva forma coincide con la actual.
        // Dos dados de seis dan 36 resultados equiprobables que se reparten
        // módulo 8 entre todas las formas (4 o 5 resultados cada una).
        let shifters: Vec<EntityId> = self
            .entities
            .iter()
            .filter(|e| !e.is_alive() && e.is_enemy() && e.abilities.shapeshifter)
            .map(|e| e.id)
            .collect();
        for id in shifters {
            let Some(old) = self.entity(id).cloned() else {
                continue;
            };
            let current = crate::entity::enemy::normalize_race(&old.identity.race);
            let pos = old.position;
            let room = old.room_id;
            let forms = [
                "Abomination",
                "Orc",
                "Goblin",
                "Skeleton",
                "Zombie",
                "Mummy",
                "ChaosWarrior",
                "Gargoyle",
            ];
            let d1 = dice.d6().clamp(1, 6) as usize;
            let d2 = dice.d6().clamp(1, 6) as usize;
            let roll = (d1 - 1) * 6 + (d2 - 1);
            let new_race = forms[roll % forms.len()];
            if crate::entity::enemy::normalize_race(new_race) == current {
                events.push(Event::Info(
                    "¡El Cambiaformas adopta de nuevo su forma actual y se deshace definitivamente!"
                        .into(),
                ));
                continue;
            }
            let mut fresh = crate::entity::enemy::new_enemy(new_race, "Warrior", None, pos, room);
            let form_name = fresh.name().to_string();
            fresh.id = id;
            fresh.identity.name = "Cambiaformas".to_string();
            fresh.abilities.shapeshifter = true;
            fresh.stun_immune = old.stun_immune;
            fresh.abilities.sleep_immune = old.abilities.sleep_immune;
            fresh.abilities.fire_immune = old.abilities.fire_immune;
            fresh.abilities.magic_resistant = old.abilities.magic_resistant;
            fresh.active = true;
            fresh.dormant = false;
            if let Some(entity) = self.entity_mut(id) {
                *entity = fresh;
            }
            events.push(Event::Info(format!(
                "¡El Cambiaformas renace con la forma de {form_name}!"
            )));
        }
        let dead: Vec<EntityId> = self
            .entities
            .iter()
            .filter(|e| !e.is_alive())
            .map(|e| e.id)
            .collect();
        let mut killed_enemies: Vec<(String, String, u32)> = Vec::new();
        for id in dead {
            let (
                is_hero,
                is_ally,
                is_npc,
                name,
                race,
                pos,
                room,
                gold,
                potions,
                keys,
                relic_armor,
                relic_artifacts,
                weapon,
                loot_gold,
                loot_weapon,
                loot_artifacts,
            ) = match self.entity(id) {
                Some(entity) => (
                    entity.is_hero(),
                    entity.is_ally() || entity.is_npc(),
                    entity.is_npc(),
                    entity.name().to_string(),
                    entity.identity.race.clone(),
                    entity.position,
                    self.map.room_id_at(entity.position.x, entity.position.y),
                    entity.gold,
                    entity.potions.clone(),
                    entity.keys.clone(),
                    entity
                        .armor_items
                        .iter()
                        .chain(entity.stored_armor.iter())
                        .filter(|item| item.eq_ignore_ascii_case("tiara_gema"))
                        .cloned()
                        .collect::<Vec<_>>(),
                    entity
                        .artifacts
                        .iter()
                        .filter(|item| item.eq_ignore_ascii_case("craneo_zafiros"))
                        .cloned()
                        .collect::<Vec<_>>(),
                    entity.weapon.clone(),
                    entity.loot_gold,
                    entity.loot_weapon.clone(),
                    entity.loot_artifacts.clone(),
                ),
                None => continue,
            };
            if is_hero {
                let sacrificed = self.entity(id).is_some_and(|e| e.sacrificed);
                events.push(Event::HeroDied {
                    hero: id,
                    name: name.clone(),
                });
                // Las llaves y reliquias de misión no se pierden con su
                // portador: pasan a otro Héroe vivo para evitar bloqueos.
                if let Some(recipient) = self.living_heroes().into_iter().find(|other| *other != id)
                {
                    let recipient_name = self
                        .entity(recipient)
                        .map(|e| e.name().to_string())
                        .unwrap_or_default();
                    let mut transferred = Vec::new();
                    if let Some(hero) = self.entity_mut(recipient) {
                        for key in keys {
                            if !hero.keys.iter().any(|k| k.eq_ignore_ascii_case(&key)) {
                                hero.keys.push(key.clone());
                                transferred.push(key);
                            }
                        }
                        for armor in relic_armor {
                            if !hero.has_armor_piece(&armor) {
                                hero.armor_items.push(armor.clone());
                                hero.apply_item_body_bonus(&armor, true);
                                transferred.push(match armor.as_str() {
                                    "tiara_gema" => "Tiara de la Gema".to_string(),
                                    other => other.to_string(),
                                });
                            }
                        }
                        for artifact in relic_artifacts {
                            if !hero.artifacts.iter().any(|item| item == &artifact) {
                                hero.artifacts.push(artifact.clone());
                                hero.apply_item_body_bonus(&artifact, true);
                                transferred.push(match artifact.as_str() {
                                    "craneo_zafiros" => "Cráneo de Zafiros".to_string(),
                                    other => other.to_string(),
                                });
                            }
                        }
                    }
                    if !transferred.is_empty() {
                        events.push(Event::Info(format!(
                            "{} pasa a {recipient_name}: {}.",
                            name,
                            transferred.join(", ")
                        )));
                    }
                }
                let has_loot = !sacrificed && (gold > 0 || !potions.is_empty() || weapon.is_some());
                if has_loot {
                    let companion_near = self.entities.iter().any(|e| {
                        e.is_alive()
                            && e.is_hero()
                            && e.id != id
                            && self.map.room_id_at(e.position.x, e.position.y) == room
                    });
                    if companion_near {
                        match self.loot_at_mut(pos.x, pos.y) {
                            Some(pile) => {
                                pile.gold += gold;
                                pile.potions.extend(potions);
                                if pile.weapon.is_none() {
                                    pile.weapon = weapon;
                                }
                            }
                            None => self.loot.push(LootPile {
                                pos,
                                gold,
                                potions,
                                keys: Vec::new(),
                                weapon,
                                artifacts: Vec::new(),
                            }),
                        }
                        events.push(Event::Info(format!(
                            "El botín de {name} queda en ({},{}).",
                            pos.x, pos.y
                        )));
                    } else {
                        events.push(Event::Info(format!(
                            "Sin héroes en la habitación, las posesiones de {name} se pierden."
                        )));
                    }
                }
            } else if is_ally {
                let is_animal = self.entity(id).is_some_and(|e| e.is_animal_ally());
                let owner = self.entity(id).and_then(|e| e.owned_by);
                if is_animal
                    && let Some(owner_id) = owner
                    && let Some(owner_entity) = self.entity_mut(owner_id)
                {
                    owner_entity.raptor_called = false;
                    owner_entity.raptor_disabled_missions = 2;
                }
                if is_npc {
                    events.push(Event::Info(format!("{name} ya no está en el tablero.")));
                } else {
                    events.push(Event::Info(format!("{name} ha caído.")));
                }
            } else {
                killed_enemies.push((name.clone(), race, room));
                events.push(Event::EnemyDied { enemy: id, name });
                if loot_gold > 0 || loot_weapon.is_some() || !loot_artifacts.is_empty() {
                    match self.loot_at_mut(pos.x, pos.y) {
                        Some(pile) => {
                            pile.gold += loot_gold;
                            if pile.weapon.is_none() {
                                pile.weapon = loot_weapon;
                            }
                            pile.artifacts.extend(loot_artifacts);
                        }
                        None => {
                            self.loot.push(LootPile {
                                pos,
                                gold: loot_gold,
                                potions: Vec::new(),
                                keys: Vec::new(),
                                weapon: loot_weapon,
                                artifacts: loot_artifacts,
                            });
                        }
                    }
                    events.push(Event::Info(format!(
                        "El botín queda en ({},{}).",
                        pos.x, pos.y
                    )));
                }
            }
            self.entities.retain(|e| e.id != id);
        }
        for (name, race, room) in killed_enemies {
            let living = self.living_heroes();
            let hero = killer
                .filter(|id| living.contains(id))
                .or_else(|| {
                    living.iter().copied().find(|id| {
                        self.entity(*id).is_some_and(|entity| {
                            self.map.room_id_at(entity.position.x, entity.position.y) == room
                        })
                    })
                })
                .or_else(|| living.first().copied());
            events.extend(self.fire_effects(
                EffectTrigger::Kill,
                EffectContext {
                    hero,
                    room: Some(room),
                    dead_enemy_name: Some(&name),
                    dead_enemy_race: Some(&race),
                    ..Default::default()
                },
            ));
        }
        // Delthrak (M12): al derrotar a Gretzl y sus lugartenientes, el fuego
        // arcano que bloquea la fisura se retira del tablero.
        if let Some(rift) = self.map.rift.clone()
            && rift.clear_on_clear
            && self.living_enemies().is_empty()
            && !rift.cells.is_empty()
            && rift
                .cells
                .iter()
                .any(|(x, y)| matches!(self.map.tile_at(*x, *y), Some(Tile::Blocked)))
        {
            for (x, y) in &rift.cells {
                if matches!(self.map.tile_at(*x, *y), Some(Tile::Blocked))
                    && let Some(tile) = self.map.tile_at_mut(*x, *y)
                {
                    *tile = Tile::Floor;
                }
            }
            events.push(Event::Info(
                "¡El fuego arcano se extingue! La fisura planar queda accesible.".into(),
            ));
        }
        events
    }

    /// Entrega una llave u objeto de misión a un Héroe vivo. Si el Héroe del
    /// contexto murió o no existe, la recibe otro Héroe vivo del grupo.
    fn grant_key(&mut self, hero: Option<EntityId>, item: &str) -> Option<EntityId> {
        let target = hero
            .filter(|id| {
                self.entity(*id)
                    .is_some_and(|e| e.is_hero() && e.is_alive())
            })
            .or_else(|| self.living_heroes().first().copied())?;
        if let Some(entity) = self.entity_mut(target)
            && !entity.keys.iter().any(|k| k.eq_ignore_ascii_case(item))
        {
            entity.keys.push(item.to_string());
        }
        Some(target)
    }

    fn hero_has_quest_item(&self, hero: EntityId, item: &str) -> bool {
        self.entity(hero).is_some_and(|e| {
            e.keys
                .iter()
                .chain(e.armor_items.iter())
                .chain(e.stored_armor.iter())
                .chain(e.artifacts.iter())
                .any(|i| i.eq_ignore_ascii_case(item))
        })
    }

    fn take_quest_item(&mut self, hero: EntityId, item: &str) {
        if let Some(e) = self.entity_mut(hero) {
            e.keys.retain(|i| !i.eq_ignore_ascii_case(item));
            if let Some(idx) = e
                .armor_items
                .iter()
                .position(|i| i.eq_ignore_ascii_case(item))
            {
                let removed = e.armor_items.remove(idx);
                e.apply_item_body_bonus(&removed, false);
            }
            e.stored_armor.retain(|i| !i.eq_ignore_ascii_case(item));
            e.artifacts.retain(|i| !i.eq_ignore_ascii_case(item));
        }
    }

    fn near_any(&self, pos: Position, cells: &[(i32, i32)]) -> bool {
        cells.iter().any(|(x, y)| {
            let p = Position::new(*x, *y);
            p == pos || p.is_orthogonal_adjacent(&pos)
        })
    }

    /// Libera a los PNJ rescatables que estén junto al Héroe indicado.
    pub fn check_npc_rescues(&mut self, hero: EntityId, events: &mut Vec<Event>) {
        let Some(pos) = self.position_of(hero) else {
            return;
        };
        if !self
            .entity(hero)
            .is_some_and(|e| e.is_hero() && e.is_alive())
        {
            return;
        }
        let rescued: Vec<(EntityId, String, String, u32)> = self
            .entities
            .iter()
            .filter(|e| {
                e.is_npc()
                    && e.is_alive()
                    && e.rescue_flag.is_some()
                    && pos.is_orthogonal_adjacent(&e.position)
            })
            .map(|e| {
                (
                    e.id,
                    e.rescue_flag.clone().unwrap_or_default(),
                    e.name().to_string(),
                    self.map.room_id_at(e.position.x, e.position.y),
                )
            })
            .collect();
        let mut rescued_rooms = Vec::new();
        for (id, flag, name, room) in rescued {
            self.effect_flags.insert(flag);
            self.entities.retain(|e| e.id != id);
            events.push(Event::Info(format!(
                "¡{name} ha sido liberado y se marcha con un gesto de agradecimiento!"
            )));
            if !rescued_rooms.contains(&room) {
                rescued_rooms.push(room);
            }
        }
        for room in rescued_rooms {
            events.extend(self.fire_effects(
                EffectTrigger::EnterRoom,
                EffectContext {
                    hero: Some(hero),
                    room: Some(room),
                    ..Default::default()
                },
            ));
        }
    }

    /// Delthrak: acción de objetivo especial (sellar la fisura en M12/M16 o
    /// tocar el corazón del Vástago con el Lirio Abisal en M14).
    pub fn use_objective(&mut self, hero: EntityId, turn: &mut HeroTurnState) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(actor) = self.entity(hero) else {
            return events;
        };
        let name = actor.name().to_string();
        let pos = actor.position;
        if !actor.is_alive() || !actor.is_hero() {
            return events;
        }
        if !turn.can_take_action() {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "Ya has realizado tu acción.".into(),
            });
            return events;
        }
        if let Some(rift) = self.map.rift.clone() {
            if !self.near_any(pos, &rift.cells) {
                events.push(Event::Blocked {
                    hero,
                    name,
                    reason: "Debes estar junto a la fisura planar.".into(),
                });
                return events;
            }
            let needs_tiara = self.map.heart.is_none() && !rift.spawn;
            // M12: una sola reliquia (Tiara de la Gema) y sin enemigos.
            // M16: Tiara + Cráneo de Zafiros; los monstruos pueden seguir vivos.
            let required: Vec<&str> = if self.map.heart.is_some() || !rift.spawn {
                if rift.spawn {
                    vec!["Tiara de la Gema", "Cráneo de Zafiros"]
                } else {
                    vec!["Tiara de la Gema"]
                }
            } else {
                vec!["Tiara de la Gema", "Cráneo de Zafiros"]
            };
            let _ = needs_tiara;
            if !rift.spawn && !self.living_enemies().is_empty() {
                events.push(Event::Blocked {
                    hero,
                    name,
                    reason:
                        "La fisura sigue protegida: derrota antes a Gretzl y sus lugartenientes."
                            .into(),
                });
                return events;
            }
            for item in &required {
                if !self.hero_has_quest_item(hero, item) {
                    events.push(Event::Blocked {
                        hero,
                        name,
                        reason: format!("Necesitas {item} para sellar la fisura."),
                    });
                    return events;
                }
            }
            for item in &required {
                self.take_quest_item(hero, item);
            }
            if rift.spawn {
                let enemies: Vec<EntityId> = self
                    .entities
                    .iter()
                    .filter(|e| e.is_enemy() && e.is_alive())
                    .map(|e| e.id)
                    .collect();
                for id in enemies {
                    if let Some(e) = self.entity_mut(id) {
                        e.vitality.body = 0;
                    }
                }
            }
            self.objective_met = true;
            turn.take_action();
            events.push(Event::Info(if rift.spawn {
                "¡La Tiara de la Gema y el Cráneo de Zafiros sellan la fisura y todos los monstruos caen!"
                    .into()
            } else {
                "¡La Tiara de la Gema sella la fisura para siempre!".to_string()
            }));
            return events;
        }
        if let Some((hx, hy)) = self.map.heart {
            let heart_pos = Position::new(hx, hy);
            if !(heart_pos == pos || heart_pos.is_orthogonal_adjacent(&pos)) {
                events.push(Event::Blocked {
                    hero,
                    name,
                    reason: "Debes estar junto al corazón del Vástago Putrefacto.".into(),
                });
                return events;
            }
            let vastago_alive = self.entities.iter().any(|e| {
                e.is_enemy() && e.is_alive() && {
                    let n = e.name().to_ascii_lowercase();
                    n.contains("vástago") || n.contains("vastago")
                }
            });
            if vastago_alive {
                events.push(Event::Blocked {
                    hero,
                    name,
                    reason: "El Vástago Putrefacto aún vive: derrótalo antes de tocar su corazón."
                        .into(),
                });
                return events;
            }
            let lirio = ["Lirio Abisal", "lirio_abisal"]
                .into_iter()
                .find(|item| self.hero_has_quest_item(hero, item));
            let Some(lirio) = lirio else {
                events.push(Event::Blocked {
                    hero,
                    name,
                    reason: "Necesitas el Lirio Abisal para tocar el corazón.".into(),
                });
                return events;
            };
            self.take_quest_item(hero, lirio);
            self.objective_met = true;
            turn.take_action();
            events.push(Event::Info(
                "¡Aplicas el Lirio Abisal al corazón del Vástago y la plaga se neutraliza!".into(),
            ));
            return events;
        }
        let cells = self.adjacent_use_cells(hero);
        if let Some((pos, _)) = cells
            .iter()
            .find(|(_, ready)| *ready)
            .or_else(|| cells.first())
            .copied()
        {
            return self.use_cell(hero, pos.x, pos.y, turn);
        }
        events.push(Event::Blocked {
            hero,
            name,
            reason: "No hay ningún objetivo especial que activar aquí.".into(),
        });
        events
    }

    /// Casillas adyacentes (ortogonales) con algún efecto `usar_casilla`.
    /// Devuelve `(casilla, listo)` indicando si se cumplen sus requisitos.
    pub fn adjacent_use_cells(&self, hero: EntityId) -> Vec<(Position, bool)> {
        let Some(actor) = self.entity(hero) else {
            return Vec::new();
        };
        if !actor.is_alive() || !actor.is_hero() {
            return Vec::new();
        }
        let origin = actor.position;
        let mut out = Vec::new();
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let target = Position::new(origin.x + dx, origin.y + dy);
            if !self.map.in_bounds(target.x, target.y) {
                continue;
            }
            let hero_room = self.map.room_id_at(origin.x, origin.y);
            let ctx = EffectContext {
                hero: Some(hero),
                room: (hero_room > 0).then_some(hero_room),
                from: Some(origin),
                to: Some(target),
                ..Default::default()
            };
            let mut found = false;
            let mut ready = false;
            for effect in &self.map.effects {
                if effect.trigger != EffectTrigger::UseCell
                    || effect.trigger_cell != Some((target.x, target.y))
                {
                    continue;
                }
                if effect.room.is_some_and(|room| room != hero_room) {
                    continue;
                }
                found = true;
                if self.effect_conditions_met(effect, &ctx)
                    && (effect.repeat || !self.fired_effects.contains(&effect.id))
                {
                    ready = true;
                    break;
                }
            }
            if found {
                out.push((target, ready));
            }
        }
        out
    }

    /// Interactúa con una casilla adyacente usando los efectos `usar_casilla`.
    /// Consume la acción del Héroe si hay algún efecto listo para ejecutarse.
    pub fn use_cell(
        &mut self,
        hero: EntityId,
        x: i32,
        y: i32,
        turn: &mut HeroTurnState,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(actor) = self.entity(hero) else {
            return events;
        };
        let name = actor.name().to_string();
        if !actor.is_alive() || !actor.is_hero() {
            return events;
        }
        let origin = actor.position;
        let target = Position::new(x, y);
        if !self.map.in_bounds(x, y)
            || !(origin == target || origin.is_orthogonal_adjacent(&target))
        {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "Debes estar junto a la casilla que quieres usar.".into(),
            });
            return events;
        }
        if !turn.can_take_action() {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "Ya has realizado tu acción este turno.".into(),
            });
            return events;
        }
        let room = self.map.room_id_at(origin.x, origin.y);
        let context = EffectContext {
            hero: Some(hero),
            room: (room > 0).then_some(room),
            from: Some(origin),
            to: Some(target),
            ..Default::default()
        };
        let mut any_feature = false;
        let mut any_ready = false;
        for effect in &self.map.effects {
            if effect.trigger != EffectTrigger::UseCell || effect.trigger_cell != Some((x, y)) {
                continue;
            }
            if effect.room.is_some_and(|declared| room != declared) {
                continue;
            }
            any_feature = true;
            if self.effect_conditions_met(effect, &context)
                && (effect.repeat || !self.fired_effects.contains(&effect.id))
            {
                any_ready = true;
                break;
            }
        }
        if !any_feature {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "No hay nada que usar ahí.".into(),
            });
            return events;
        }
        if !any_ready {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "No cumples los requisitos para usar eso.".into(),
            });
            return events;
        }
        turn.take_action();
        events.extend(self.fire_effects(EffectTrigger::UseCell, context));
        events
    }

    /// Sales Estimulantes: con objetivo cura la parálisis/aturdimiento de un
    /// aliado adyacente (cuesta acción); sin objetivo las inhala el propio
    /// Héroe y gana inmunidad a la parálisis durante 3 turnos.
    pub fn use_smelling_salts(
        &mut self,
        hero: EntityId,
        target: Option<EntityId>,
        turn: &mut HeroTurnState,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(actor) = self.entity(hero) else {
            return events;
        };
        let name = actor.name().to_string();
        if !actor.is_alive() || !actor.is_hero() {
            return events;
        }
        if actor.stimulant_salts == 0 {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "No tienes Frasco de Sales Estimulantes.".into(),
            });
            return events;
        }
        match target {
            Some(ally) => {
                if ally == hero {
                    events.push(Event::Blocked {
                        hero,
                        name,
                        reason: "Para inhalar las sales, usa la opción de inhalar.".into(),
                    });
                    return events;
                }
                let Some(ally_entity) = self.entity(ally) else {
                    return events;
                };
                if !ally_entity.is_alive() || !ally_entity.is_hero() {
                    events.push(Event::Blocked {
                        hero,
                        name,
                        reason: "Solo puedes administrar las sales a un Héroe vivo.".into(),
                    });
                    return events;
                }
                if !actor.position.is_orthogonal_adjacent(&ally_entity.position) {
                    events.push(Event::Blocked {
                        hero,
                        name,
                        reason: "El Héroe debe estar en una casilla adyacente.".into(),
                    });
                    return events;
                }
                if !ally_entity.is_paralyzed_or_stunned() {
                    events.push(Event::Blocked {
                        hero,
                        name,
                        reason: "Ese Héroe no está paralizado ni aturdido.".into(),
                    });
                    return events;
                }
                if !turn.can_take_action() {
                    events.push(Event::Blocked {
                        hero,
                        name,
                        reason: "Ya has realizado tu acción este turno.".into(),
                    });
                    return events;
                }
                let ally_name = ally_entity.name().to_string();
                if let Some(entity) = self.entity_mut(hero) {
                    entity.stimulant_salts -= 1;
                }
                if let Some(entity) = self.entity_mut(ally) {
                    entity.clear_paralysis();
                }
                turn.take_action();
                events.push(Event::Info(format!(
                    "¡{name} administra las Sales Estimulantes a {ally_name}: la parálisis se disipa de inmediato!"
                )));
            }
            None => {
                if let Some(entity) = self.entity_mut(hero) {
                    entity.stimulant_salts -= 1;
                    entity.paralysis_immune_turns = 3;
                }
                events.push(Event::Info(format!(
                    "¡{name} inhala las Sales Estimulantes: inmune a la parálisis durante 3 turnos!"
                )));
            }
        }
        events
    }

    /// Delthrak (M16): la Fisura de la Realidad crea un monstruo al final del
    /// turno de Zargon en una casilla libre dentro de 5 casillas de la fisura.
    pub fn rift_spawn(&mut self, dice: &mut dyn Dice) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(rift) = self.map.rift.clone() else {
            return events;
        };
        if !rift.spawn || self.objective_met {
            return events;
        }
        let Some((rx, ry)) = rift.cells.first().copied() else {
            return events;
        };
        let races = ["Raptor", "Skullblight", "Zombie", "Skeleton"];
        let raced = races[(dice.d6() as usize - 1) % races.len()];
        let mut spot = None;
        'search: for radius in 1..=5i32 {
            for dy in -radius..=radius {
                for dx in -radius..=radius {
                    if dx.abs() + dy.abs() > 5 {
                        continue;
                    }
                    let x = rx + dx;
                    let y = ry + dy;
                    if !self.map.in_bounds(x, y) {
                        continue;
                    }
                    let near_any = rift
                        .cells
                        .iter()
                        .any(|(cx, cy)| (cx - x).abs() + (cy - y).abs() <= 5);
                    if !near_any {
                        continue;
                    }
                    let tile_ok = matches!(
                        self.map.tile_at(x, y),
                        Some(Tile::Floor)
                            | Some(Tile::Trap { .. })
                            | Some(Tile::Stairs)
                            | Some(Tile::Door { open: true })
                    );
                    if tile_ok
                        && self.blocking_furniture_at(x, y).is_none()
                        && self.entity_at(x, y).is_none()
                    {
                        spot = Some(Position::new(x, y));
                        break 'search;
                    }
                }
            }
        }
        if let Some(spot) = spot {
            let room = self.map.room_id_at(spot.x, spot.y);
            let mut monster = crate::entity::enemy::new_enemy(raced, "Minion", None, spot, room);
            monster.active = true;
            let monster_name = monster.name().to_string();
            self.add_entity(monster);
            events.push(Event::Info(format!(
                "La Fisura de la Realidad engendra un {monster_name} en ({},{}).",
                spot.x, spot.y
            )));
        }
        events
    }

    /// Agua Bendita: en lugar de atacar, mata a un Muerto Viviente adyacente.
    /// Consume la acción del héroe.
    pub fn use_holy_water(
        &mut self,
        hero: EntityId,
        target: EntityId,
        turn: &mut HeroTurnState,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(actor) = self.entity(hero) else {
            return events;
        };
        if !turn.can_take_action() {
            events.push(Event::Blocked {
                hero,
                name: actor.name().to_string(),
                reason: "Ya has realizado tu acción.".into(),
            });
            return events;
        }
        if let Some(blocked) = self.sharing_blocked(hero) {
            events.push(blocked);
            return events;
        }
        let name = actor.name().to_string();
        if actor.holy_water == 0 {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "No tienes Agua Bendita.".into(),
            });
            return events;
        }
        let Some(victim) = self.entity(target) else {
            events.push(Event::Info("El objetivo ya no está.".into()));
            return events;
        };
        let undead = matches!(
            crate::entity::enemy::normalize_race(&victim.identity.race).as_str(),
            "skeleton" | "zombie" | "mummy"
        );
        if !victim.is_enemy() || !victim.is_alive() || !undead {
            events.push(Event::Info(
                "El Agua Bendita solo afecta a Muertos Vivientes.".into(),
            ));
            return events;
        }
        if !actor.position.is_orthogonal_adjacent(&victim.position) {
            events.push(Event::Info(
                "El Muerto Viviente debe estar adyacente.".into(),
            ));
            return events;
        }
        if !self.line_of_sight(actor.position, victim.position) {
            events.push(Event::Info("El objetivo no está a la vista.".into()));
            return events;
        }
        let victim_name = victim.name().to_string();
        if let Some(entity) = self.entity_mut(hero) {
            entity.holy_water -= 1;
        }
        if let Some(entity) = self.entity_mut(target) {
            entity.take_damage(255);
        }
        self.last_killer = Some(hero);
        turn.take_action();
        self.grant_direct_loot(hero, target, &mut events);
        events.push(Event::Info(format!(
            "¡{name} arroja Agua Bendita y {victim_name} se deshace!"
        )));
        events
    }

    /// Delthrak: invocar al Raptor con el Brazalete Raptoguardián.
    pub fn summon_raptor(&mut self, hero: EntityId, turn: &mut HeroTurnState) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(actor) = self.entity(hero) else {
            return events;
        };
        let name = actor.name().to_string();
        if !actor.is_alive() || !actor.is_hero() {
            return events;
        }
        if !actor.has_artifact("brazalete_raptor") {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "No llevas el Brazalete Raptoguardián.".into(),
            });
            return events;
        }
        if actor.raptor_disabled_missions > 0 {
            events.push(Event::Blocked {
                hero,
                name,
                reason: format!(
                    "El Brazalete Raptoguardián está inactivo (faltan {} misión(es)).",
                    actor.raptor_disabled_missions
                ),
            });
            return events;
        }
        if actor.raptor_called {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "Ya has invocado al Raptor en esta misión.".into(),
            });
            return events;
        }
        if self
            .entities
            .iter()
            .any(|e| e.is_animal_ally() && e.is_alive() && e.owned_by == Some(hero))
        {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "Solo puedes controlar un aliado animal a la vez.".into(),
            });
            return events;
        }
        if !turn.can_take_action() {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "Ya has realizado tu acción.".into(),
            });
            return events;
        }
        let Some(spot) = self.free_adjacent_to(hero) else {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "No hay casilla libre junto a ti para el Raptor.".into(),
            });
            return events;
        };
        let room = self.map.room_id_at(spot.x, spot.y);
        let mut raptor = crate::entity::enemy::new_enemy("Raptor", "Minion", None, spot, room);
        raptor.entity_type = crate::entity::EntityType::Ally;
        raptor.identity.name = "Raptor".to_string();
        raptor.active = true;
        raptor.owned_by = Some(hero);
        let raptor_id = self.add_entity(raptor);
        if let Some(entity) = self.entity_mut(hero) {
            entity.raptor_called = true;
        }
        turn.take_action();
        events.push(Event::Info(format!(
            "{name} invoca al Raptor aliado ({},{}).",
            spot.x, spot.y
        )));
        events.push(Event::ArtifactUsed {
            hero,
            name,
            artifact: "Brazalete Raptoguardián".to_string(),
        });
        let _ = raptor_id;
        events
    }

    /// Turno de los aliados animales que siguen al Héroe indicado.
    pub fn ally_followers_turn(&mut self, owner: EntityId, dice: &mut dyn Dice) -> Vec<Event> {
        let followers: Vec<EntityId> = self
            .entities
            .iter()
            .filter(|e| e.is_ally() && e.is_alive() && e.owned_by == Some(owner))
            .map(|e| e.id)
            .collect();
        let mut events = Vec::new();
        for follower in followers {
            events.extend(self.act_ally(follower, dice));
        }
        events
    }

    /// Mercenarios que recibieron la orden del Cuerno de Guerra de Mando:
    /// actúan inmediatamente después del turno del Héroe que lo hizo sonar,
    /// sumando dos Dados Rojos a su movimiento normal.
    pub fn horn_mercenaries_turn(&mut self, _caller: EntityId, dice: &mut dyn Dice) -> Vec<Event> {
        let ordered: Vec<EntityId> = self
            .entities
            .iter()
            .filter(|e| e.is_mercenary() && e.is_alive() && e.horn_ordered)
            .map(|e| e.id)
            .collect();
        if ordered.is_empty() {
            return Vec::new();
        }
        let mut events = Vec::new();
        for merc in ordered {
            if let Some(entity) = self.entity_mut(merc) {
                entity.horn_ordered = false;
            }
            let name = self
                .entity(merc)
                .map(|e| e.name().to_string())
                .unwrap_or_else(|| "Mercenario".into());
            let d1 = dice.d6();
            let d2 = dice.d6();
            let bonus = d1.saturating_add(d2) as u32;
            events.push(Event::Info(format!(
                "¡Orden del Cuerno! {name} suma +{bonus} de movimiento (dados rojos {d1} y {d2})."
            )));
            events.extend(self.act_mercenary_with_movement(merc, dice, bonus));
        }
        events
    }

    /// Anillo del Retorno: devuelve a todos los héroes visibles al inicio.
    pub fn use_ring_of_return(&mut self, hero: EntityId, turn: &mut HeroTurnState) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(actor) = self.entity(hero) else {
            return events;
        };
        if !actor.is_alive() || !actor.is_hero() {
            return events;
        }
        if !turn.can_take_action() {
            events.push(Event::Blocked {
                hero,
                name: actor.name().to_string(),
                reason: "Ya has realizado tu acción.".into(),
            });
            return events;
        }
        if !actor.artifacts.iter().any(|a| a == "retorno") {
            events.push(Event::Blocked {
                hero,
                name: actor.name().to_string(),
                reason: "No llevas el Anillo del Retorno.".into(),
            });
            return events;
        }
        let Some((sx, sy)) = self
            .map
            .stairs()
            .first()
            .copied()
            .or_else(|| self.map.hero_spawns.first().copied())
        else {
            events.push(Event::Blocked {
                hero,
                name: actor.name().to_string(),
                reason: "No hay un punto de partida al que volver.".into(),
            });
            return events;
        };
        let visible: Vec<EntityId> = self
            .living_heroes()
            .into_iter()
            .filter(|id| *id == hero || self.can_see(hero, *id))
            .collect();
        let name = actor.name().to_string();
        for id in &visible {
            if let Some(entity) = self.entity_mut(*id) {
                entity.position = Position::new(sx, sy);
                entity.in_pit = false;
            }
        }
        if let Some(entity) = self.entity_mut(hero) {
            entity.artifacts.retain(|a| a != "retorno");
        }
        turn.take_action();
        events.push(Event::ArtifactUsed {
            hero,
            name,
            artifact: "Anillo del Retorno".to_string(),
        });
        events
    }

    /// Recoger el botín de la casilla (gratis, no consume acción).
    pub fn pick_up(&mut self, hero: EntityId, turn: &mut HeroTurnState) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(actor) = self.entity(hero) else {
            return events;
        };
        if !actor.is_alive() || !actor.is_hero() {
            return events;
        }
        if turn.turn_over {
            events.push(Event::Blocked {
                hero,
                name: actor.name().to_string(),
                reason: "Tu turno ya ha terminado.".into(),
            });
            return events;
        }
        if let Some(blocked) = self.sharing_blocked(hero) {
            events.push(blocked);
            return events;
        }
        let name = actor.name().to_string();
        let pos = actor.position;
        let Some(index) = self.loot.iter().position(|p| p.pos == pos) else {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "Aquí no hay ningún botín que recoger.".into(),
            });
            return events;
        };
        let pile = self.loot.remove(index);
        let mut taken_gold = 0;
        let mut taken_potions = Vec::new();
        let taken_keys = pile.keys.clone();
        let mut taken_weapon = None;
        let mut taken_artifacts = Vec::new();
        if let Some(entity) = self.entity_mut(hero) {
            taken_gold = pile.gold;
            entity.gold += pile.gold;
            taken_potions = pile.potions.iter().map(|p| p.name.clone()).collect();
            entity.potions.extend(pile.potions);
            for key in pile.keys {
                if !entity.keys.iter().any(|k| k.eq_ignore_ascii_case(&key)) {
                    entity.keys.push(key);
                }
            }
            for artifact in pile.artifacts {
                if !entity.artifacts.iter().any(|a| a == &artifact) {
                    entity.artifacts.push(artifact.clone());
                    entity.apply_item_body_bonus(&artifact, true);
                    taken_artifacts.push(artifact);
                }
            }
            if let Some(weapon) = pile.weapon {
                if crate::game::shop::is_upgrade(&entity.weapon, &weapon) {
                    let old = entity.weapon.replace(weapon.clone());
                    entity.combat.attack = weapon.attack_dice;
                    taken_weapon = Some(weapon.name.clone());
                    if let Some(old_weapon) = old {
                        self.loot.push(LootPile {
                            pos,
                            gold: 0,
                            potions: Vec::new(),
                            keys: Vec::new(),
                            weapon: Some(old_weapon),
                            artifacts: Vec::new(),
                        });
                    }
                } else {
                    self.loot.push(LootPile {
                        pos,
                        gold: 0,
                        potions: Vec::new(),
                        keys: Vec::new(),
                        weapon: Some(weapon),
                        artifacts: Vec::new(),
                    });
                }
            }
        }
        events.push(Event::LootTaken {
            hero,
            name: name.clone(),
            gold: taken_gold,
            potions: taken_potions,
            keys: taken_keys,
            weapon: taken_weapon,
        });
        for artifact in taken_artifacts {
            events.push(Event::ArtifactFound {
                hero,
                name: name.clone(),
                artifact: artifact_display_name(&artifact),
            });
        }
        events
    }

    /// Beber una poción (gratis, no consume acción; puede hacerse en
    /// cualquier momento del turno, incluso después de gastar las acciones).
    /// ¿Puede este Héroe administrar una poción a este aliado animal? Motivo
    /// de bloqueo si no (para la UI y las acciones).
    pub fn administration_block_reason(&self, hero: EntityId, ally: EntityId) -> Option<String> {
        let Some(hero_entity) = self.entity(hero) else {
            return Some("Héroe no disponible.".into());
        };
        let Some(ally_entity) = self.entity(ally) else {
            return Some("Aliado no disponible.".into());
        };
        if !hero_entity.is_hero() || !hero_entity.is_alive() {
            return Some("Solo un Héroe vivo puede administrar pociones.".into());
        }
        if !ally_entity.is_animal_ally() || !ally_entity.is_alive() {
            return Some("Solo se puede administrar una poción a un aliado animal vivo.".into());
        }
        if !hero_entity
            .position
            .is_orthogonal_adjacent(&ally_entity.position)
        {
            return Some("El aliado animal debe estar en una casilla adyacente.".into());
        }
        let near_monster = |pos: Position| {
            self.living_enemies()
                .into_iter()
                .filter_map(|id| self.position_of(id))
                .any(|mp| mp.is_orthogonal_adjacent(&pos))
        };
        if near_monster(hero_entity.position) || near_monster(ally_entity.position) {
            return Some(
                "No se puede administrar una poción si el Héroe o el aliado están adyacentes a un Monstruo."
                    .into(),
            );
        }
        None
    }

    /// Administra una poción del Héroe a un aliado animal adyacente (acción).
    pub fn administer_potion_to_ally(
        &mut self,
        hero: EntityId,
        ally: EntityId,
        potion_index: usize,
        turn: &mut HeroTurnState,
        dice: &mut dyn Dice,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        let name = self
            .entity(hero)
            .map(|e| e.name().to_string())
            .unwrap_or_else(|| "Héroe".into());
        if let Some(reason) = self.administration_block_reason(hero, ally) {
            events.push(Event::Blocked { hero, name, reason });
            return events;
        }
        if !turn.can_take_action() {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "Ya has realizado tu acción este turno.".into(),
            });
            return events;
        }
        let Some(potion) = self
            .entity(hero)
            .and_then(|e| e.potions.get(potion_index))
            .cloned()
        else {
            events.push(Event::Blocked {
                hero,
                name,
                reason: "No tienes esa poción.".into(),
            });
            return events;
        };
        if let Some(entity) = self.entity_mut(hero)
            && potion_index < entity.potions.len()
        {
            entity.potions.remove(potion_index);
        }
        let ally_name = self
            .entity(ally)
            .map(|e| e.name().to_string())
            .unwrap_or_else(|| "Aliado".into());
        let text = self
            .entity_mut(ally)
            .map(|e| e.apply_potion_effect(&potion.effect, dice))
            .unwrap_or_default();
        turn.take_action();
        events.push(Event::Info(format!(
            "{name} administra {} a {ally_name}: {text}.",
            potion.name
        )));
        events
    }

    pub fn drink_potion(
        &mut self,
        hero: EntityId,
        index: usize,
        turn: &mut HeroTurnState,
        dice: &mut dyn Dice,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(actor) = self.entity(hero) else {
            return events;
        };
        if !actor.is_alive() {
            return events;
        }
        let name = actor.name().to_string();
        let effect = self
            .entity(hero)
            .and_then(|e| e.potions.get(index))
            .map(|p| p.effect.clone());
        if matches!(
            effect,
            Some(crate::entity::shared::PotionEffect::UnpredictableFate)
        ) {
            let Some(hand_potion) = self
                .entity(hero)
                .and_then(|e| e.potions.get(index))
                .map(|p| p.name.clone())
            else {
                events.push(Event::Blocked {
                    hero,
                    name,
                    reason: "No tienes esa poción.".into(),
                });
                return events;
            };
            if let Some(entity) = self.entity_mut(hero)
                && index < entity.potions.len()
            {
                entity.potions.remove(index);
            }
            let mut skipped = Vec::new();
            let mut tries = 0usize;
            loop {
                tries += 1;
                if tries > 40 {
                    break;
                }
                let Some(drawn) = self.alchemy_deck.draw() else {
                    break;
                };
                if matches!(
                    drawn.effect,
                    crate::entity::shared::PotionEffect::UnpredictableFate
                ) {
                    skipped.push(drawn.name);
                    continue;
                }
                let (text, roll) = self
                    .entity_mut(hero)
                    .map(|entity| entity.apply_potion_effect_with_roll(&drawn.effect, dice))
                    .unwrap_or_else(|| (String::new(), None));
                let prefix = if skipped.is_empty() {
                    String::new()
                } else {
                    format!("({} repetidas) ", skipped.join(", "))
                };
                events.push(Event::PotionDrunk {
                    hero,
                    name,
                    potion: format!("{hand_potion} → {}", drawn.name),
                    text: format!("{prefix}saca «{}» del mazo de Alquimia: {text}", drawn.name),
                    roll,
                });
                self.after_potion_effect(hero, &drawn.effect, turn, &mut events);
                return events;
            }
            events.push(Event::PotionDrunk {
                hero,
                name,
                potion: hand_potion,
                text: "El mazo de Alquimia está vacío o no tiene una carta aplicable.".into(),
                roll: None,
            });
            return events;
        }
        let vision = matches!(effect, Some(crate::entity::shared::PotionEffect::Vision));
        let celerity = matches!(effect, Some(crate::entity::shared::PotionEffect::Celerity));
        match self
            .entity_mut(hero)
            .and_then(|e| e.drink_potion_with_roll(index, dice))
        {
            Some((potion, text, roll)) => {
                events.push(Event::PotionDrunk {
                    hero,
                    name,
                    potion,
                    text,
                    roll,
                });
                if vision {
                    events.extend(self.reveal_visible_secrets(hero));
                }
                if celerity {
                    let used = turn.movement_total.saturating_sub(turn.movement_remaining);
                    turn.pending_move = None;
                    turn.movement_total = 12;
                    turn.movement_remaining = 12u8.saturating_sub(used);
                }
                self.refresh_los_potion_effects(hero);
            }
            None => {
                events.push(Event::Blocked {
                    hero,
                    name,
                    reason: "No tienes esa poción.".into(),
                });
            }
        }
        events
    }

    fn after_potion_effect(
        &mut self,
        hero: EntityId,
        effect: &crate::entity::shared::PotionEffect,
        turn: &mut HeroTurnState,
        events: &mut Vec<Event>,
    ) {
        match effect {
            crate::entity::shared::PotionEffect::Vision => {
                events.extend(self.reveal_visible_secrets(hero));
            }
            crate::entity::shared::PotionEffect::Celerity => {
                let used = turn.movement_total.saturating_sub(turn.movement_remaining);
                turn.pending_move = None;
                turn.movement_total = 12;
                turn.movement_remaining = 12u8.saturating_sub(used);
            }
            _ => {}
        }
        self.refresh_los_potion_effects(hero);
    }

    /// Las pociones de Furia de Batalla y Piel Congelada duran mientras el
    /// héroe tenga Monstruos en su Línea de Visión.
    pub fn refresh_los_potion_effects(&mut self, hero: EntityId) {
        let has_foes = !self.visible_enemies(hero).is_empty();
        if !has_foes && let Some(entity) = self.entity_mut(hero) {
            entity.battle_fury = false;
            entity.frozen_skin = false;
        }
    }

    /// Poción de Visión: revela trampas y puertas secretas en la Línea de
    /// Visión del héroe (sin coste de acción).
    fn reveal_visible_secrets(&mut self, hero: EntityId) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(pos) = self.position_of(hero) else {
            return events;
        };
        let width = self.map.width as i32;
        let height = self.map.height as i32;
        for y in 0..height {
            for x in 0..width {
                if !self.line_of_sight(pos, Position::new(x, y)) {
                    continue;
                }
                if let Some(tile) = self.map.tile_at_mut(x, y) {
                    match tile {
                        Tile::Trap {
                            kind, discovered, ..
                        } if !*discovered && *kind != TrapType::WanderingMonster => {
                            let kind = *kind;
                            *discovered = true;
                            events.push(Event::TrapDiscovered {
                                pos: Position::new(x, y),
                                kind,
                            });
                        }
                        Tile::Pit { discovered, .. } if !*discovered => {
                            *discovered = true;
                            events.push(Event::TrapDiscovered {
                                pos: Position::new(x, y),
                                kind: TrapType::Pit,
                            });
                        }
                        Tile::SecretDoor { discovered, .. } if !*discovered => {
                            *discovered = true;
                            events.push(Event::SecretDoorDiscovered {
                                pos: Position::new(x, y),
                            });
                        }
                        _ => {}
                    }
                }
            }
        }
        let mut edged = Vec::new();
        for (i, door) in self.map.doors.iter().enumerate() {
            if !door.secret {
                continue;
            }
            let (nx, ny) = crate::map::Map::edge_neighbor(door.x, door.y, door.dir);
            if self.line_of_sight(pos, Position::new(door.x, door.y))
                || self.line_of_sight(pos, Position::new(nx, ny))
            {
                edged.push(i);
            }
        }
        for i in edged {
            if let Some(door) = self.map.doors.get_mut(i) {
                door.secret = false;
                door.was_secret = true;
                events.push(Event::SecretDoorDiscovered {
                    pos: Position::new(door.x, door.y),
                });
            }
        }
        let mut furniture_indices = Vec::new();
        for (i, furniture) in self.map.furniture.iter().enumerate() {
            if let Some(trap) = furniture.trap.as_ref()
                && trap.active
                && !trap.discovered
                && (furniture.y..furniture.y + furniture.height as i32).any(|y| {
                    (furniture.x..furniture.x + furniture.width as i32)
                        .any(|x| self.line_of_sight(pos, Position::new(x, y)))
                })
            {
                furniture_indices.push(i);
            }
        }
        for i in furniture_indices {
            if let Some(furniture) = self.map.furniture.get_mut(i)
                && let Some(trap) = furniture.trap.as_mut()
            {
                trap.discovered = true;
                events.push(Event::FurnitureTrapDiscovered {
                    pos: Position::new(furniture.x, furniture.y),
                    name: format!("{} ({})", furniture.name, trap.name),
                });
            }
        }
        events
    }

    /// Al entrar en la sala del oro maldito se coge automáticamente.
    pub fn claim_mine_gold(&mut self, hero: EntityId) -> Option<Event> {
        let (room, amount) = {
            let gold = self.map.mine_gold.as_ref()?;
            if self.mine_gold_taken {
                return None;
            }
            (gold.room, gold.amount)
        };
        let entity = self.entity(hero)?;
        if !entity.is_hero() || !entity.is_alive() {
            return None;
        }
        if self.map.room_id_at(entity.position.x, entity.position.y) != room {
            return None;
        }
        let name = entity.name().to_string();
        self.mine_gold_taken = true;
        self.mine_gold_carrier = Some(hero);
        if let Some(entity) = self.entity_mut(hero) {
            entity.gold += amount;
            entity.carrying_mine_gold = true;
        }
        Some(Event::MineGoldTaken { hero, name, amount })
    }

    /// El héroe suelta el oro de la mina: desaparece y no se puede recuperar.
    pub fn drop_mine_gold(&mut self, hero: EntityId) -> Option<Event> {
        if self.mine_gold_carrier != Some(hero) {
            return None;
        }
        let amount = self.map.mine_gold.as_ref().map(|g| g.amount).unwrap_or(0);
        self.mine_gold_carrier = None;
        let name = self.entity(hero).map(|e| e.name().to_string())?;
        if let Some(entity) = self.entity_mut(hero) {
            entity.gold = entity.gold.saturating_sub(amount);
            entity.carrying_mine_gold = false;
        }
        Some(Event::MineGoldDropped { hero, name, amount })
    }

    /// Al terminar la misión el oro de la mina resulta ser falso.
    pub fn confiscate_mine_gold(&mut self) -> Option<Event> {
        let carrier = self.mine_gold_carrier.take()?;
        let amount = self.map.mine_gold.as_ref().map(|g| g.amount).unwrap_or(0);
        let name = self.entity(carrier).map(|e| e.name().to_string())?;
        if let Some(entity) = self.entity_mut(carrier) {
            entity.gold = entity.gold.saturating_sub(amount);
            entity.carrying_mine_gold = false;
        }
        Some(Event::Info(format!(
            "El oro de la mina era falso: {name} pierde {amount} monedas."
        )))
    }

    /// Todos los héroes vivos están en la escalera (salida de la misión 10).
    pub fn all_heroes_on_stairs(&self) -> bool {
        if !self.mission_started {
            return false;
        }
        let heroes = self.living_heroes();
        !heroes.is_empty()
            && heroes.iter().all(|id| {
                self.entity(*id)
                    .is_some_and(|e| self.map.is_stairs(e.position.x, e.position.y))
            })
    }

    /// Casillas a las que el héroe puede llegar con `max_steps` pasos.
    /// Las puertas cerradas se consideran abribles gratis; los monstruos
    /// bloquean el paso y los héroes se pueden atravesar.
    pub fn reachable_cells(
        &self,
        hero: EntityId,
        max_steps: u8,
    ) -> std::collections::HashSet<(i32, i32)> {
        use std::collections::{HashSet, VecDeque};
        let mut out = HashSet::new();
        let Some(start) = self.entity(hero).map(|e| e.position) else {
            return out;
        };
        let max_steps = max_steps as i32;
        let mut best: std::collections::HashMap<(i32, i32), i32> = std::collections::HashMap::new();
        let mut queue = VecDeque::new();
        best.insert((start.x, start.y), 0);
        queue.push_back((start.x, start.y, 0));
        while let Some((x, y, steps)) = queue.pop_front() {
            if steps >= max_steps {
                continue;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                if !self.map.in_bounds(nx, ny) || !self.map.is_walkable_or_door(nx, ny) {
                    continue;
                }
                if self.blocking_furniture_at(nx, ny).is_some() {
                    continue;
                }
                // Puerta de borde: se puede abrir gratis. Muro: no. Una
                // secreta sin descubrir sigue siendo un muro.
                if let Some(i) = self.map.door_between(x, y, nx, ny) {
                    if self.map.doors[i].secret && !self.map.doors[i].open {
                        continue;
                    }
                } else if self.map.edge_blocked(x, y, nx, ny) {
                    continue;
                }
                let mask_active = self.entity(hero).is_some_and(|e| e.sacred_mask_active);
                if !mask_active
                    && let Some(occupant) = self.entity_at(nx, ny)
                    && occupant.id != hero
                    && occupant.is_enemy()
                    && occupant.is_alive()
                    && !occupant.dormant
                {
                    continue;
                }
                let next = steps + 1;
                if best.get(&(nx, ny)).is_some_and(|d| *d <= next) {
                    continue;
                }
                best.insert((nx, ny), next);
                out.insert((nx, ny));
                queue.push_back((nx, ny, next));
            }
        }
        out.remove(&(start.x, start.y));
        out
    }

    pub fn check_objective(&mut self) -> Option<Event> {
        if self.map.objective_ends && self.objective_met {
            return Some(Event::Victory);
        }
        if self.map.rift.is_some() || self.map.heart.is_some() {
            return self.objective_met.then_some(Event::Victory);
        }
        if let Some((ex, ey)) = self.map.exit {
            let heroes = self.living_heroes();
            let on_exit = !heroes.is_empty()
                && heroes.iter().all(|id| {
                    self.entity(*id)
                        .is_some_and(|e| e.position.x == ex && e.position.y == ey)
                });
            if !on_exit {
                return None;
            }
            if let crate::map::map::ExitRequirement::Item(item) = &self.map.exit_requires {
                let has = heroes.iter().any(|id| {
                    self.entity(*id).is_some_and(|e| {
                        e.keys.iter().any(|k| k.eq_ignore_ascii_case(item))
                            || e.armor_items.iter().any(|a| a.eq_ignore_ascii_case(item))
                            || e.stored_armor.iter().any(|a| a.eq_ignore_ascii_case(item))
                            || e.artifacts.iter().any(|a| a.eq_ignore_ascii_case(item))
                    })
                });
                if !has {
                    return None;
                }
                return Some(Event::Victory);
            }
            match self.map.exit_requires {
                crate::map::map::ExitRequirement::Free => return Some(Event::Victory),
                crate::map::map::ExitRequirement::KillAll => {
                    if self.living_enemies().is_empty() {
                        return Some(Event::Victory);
                    }
                    return None;
                }
                crate::map::map::ExitRequirement::Objective => {
                    if !self.objective_met {
                        if !self.living_enemies().is_empty() {
                            return None;
                        }
                        self.objective_met = true;
                    }
                    return Some(Event::Victory);
                }
                crate::map::map::ExitRequirement::Item(_) => {}
            }
        }
        if self.objective_met {
            if self.return_to_stairs {
                return self.heroes_on_stairs().then_some(Event::Victory);
            }
            return Some(Event::Victory);
        }
        if self.kill_all && !self.living_enemies().is_empty() {
            return None;
        }
        self.objective_met = true;
        if !self.return_to_stairs {
            return Some(Event::Victory);
        }
        Some(Event::ObjectiveMet)
    }

    pub fn heroes_on_stairs(&self) -> bool {
        self.living_heroes().into_iter().any(|id| {
            self.entity(id)
                .map(|e| self.map.is_stairs(e.position.x, e.position.y))
                .unwrap_or(false)
        })
    }

    /// Movimiento de monstruos usado por la IA: sin trampas, atravesando fosos.
    pub fn move_monster_step(&mut self, enemy: EntityId, to: Position) -> bool {
        let is_pit = matches!(
            self.map.tile_at(to.x, to.y),
            Some(Tile::Pit { active: true, .. })
        );
        let Some(entity) = self.entity_mut(enemy) else {
            return false;
        };
        entity.position = to;
        entity.in_pit = is_pit;
        true
    }

    /// Defensa usada por ataques de monstruos.
    pub fn roll_defense_for(&self, defender: EntityId, dice: &mut dyn Dice) -> u8 {
        let Some(defender) = self.entity(defender) else {
            return 0;
        };
        let count = defender.defense_dice();
        roll_defense(dice, count, defender.is_hero() || defender.is_ally())
    }

    pub fn tile_name(&self, x: i32, y: i32) -> &'static str {
        match self.map.tile_at(x, y) {
            Some(Tile::Floor) => "suelo",
            Some(Tile::Wall) => "muro",
            Some(Tile::Door { .. }) => "puerta",
            Some(Tile::SecretDoor { .. }) => "puerta secreta",
            Some(Tile::Trap { .. }) => "trampa",
            Some(Tile::Pit { .. }) => "foso",
            Some(Tile::Blocked) => "bloqueado",
            Some(Tile::Stairs) => "escalera",
            None => "fuera del mapa",
        }
    }

    pub fn entity_type_at(&self, x: i32, y: i32) -> Option<EntityType> {
        self.entity_at(x, y).map(|e| e.entity_type)
    }
}

/// Descarta hasta dos objetos del Héroe (artefactos, pociones, pergaminos,
/// armadura o arma) al hundirse en Arenas Movedizas. Devuelve cuántos salieron.
fn discard_two_items(entity: &mut crate::entity::Entity) -> u8 {
    let mut discarded = 0u8;
    while discarded < 2 {
        if entity.artifacts.pop().is_some()
            || entity.potions.pop().is_some()
            || entity.scrolls.pop().is_some()
            || entity.stored_armor.pop().is_some()
            || entity.armor_items.pop().is_some()
        {
            discarded += 1;
            continue;
        }
        if entity.weapon.take().is_some() {
            entity.combat.attack = 1;
            discarded += 1;
            continue;
        }
        break;
    }
    discarded
}
