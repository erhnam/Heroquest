use serde::{Deserialize, Serialize};

use crate::dice::{Dice, RandomDice};
use crate::entity::hero::normalize_class;
use crate::entity::shared::SpellEffect;
use crate::entity::{Entity, EntityId, Position};
use crate::game::board::{Board, EffectContext};
use crate::game::card_pool::CardPool;
use crate::game::dungeon::{DungeonDeck, PendingEvent};
use crate::game::event::{Event, EventTone};
use crate::game::mercenary::{self, MercenaryContract, MercenaryOffer};
use crate::game::treasure::TreasureDeck;
use crate::map::{EffectTrigger, Map};
use crate::turn::HeroTurnState;

/// Misiones de la campaña, en orden.
pub const CAMPAIGN: &[&str] = &["maps/level1.txt", "maps/level2.txt", "maps/level3.txt"];

/// Campaña oficial del juego base: la prueba + las misiones 02-14.
pub const BASE_CAMPAIGN: &[&str] = &[
    "maps/base/mision01.txt",
    "maps/base/mision02.txt",
    "maps/base/mision03.txt",
    "maps/base/mision04.txt",
    "maps/base/mision05.txt",
    "maps/base/mision06.txt",
    "maps/base/mision07.txt",
    "maps/base/mision08.txt",
    "maps/base/mision09.txt",
    "maps/base/mision10.txt",
    "maps/base/mision11.txt",
    "maps/base/mision12.txt",
    "maps/base/mision13.txt",
    "maps/base/mision14.txt",
];

/// Campaña de la expansión La Torre de Kellar (10 misiones).
pub const LTDK_CAMPAIGN: &[&str] = &[
    "maps/ltdk/mision01.txt",
    "maps/ltdk/mision02.txt",
    "maps/ltdk/mision03.txt",
    "maps/ltdk/mision04.txt",
    "maps/ltdk/mision05.txt",
    "maps/ltdk/mision06.txt",
    "maps/ltdk/mision07.txt",
    "maps/ltdk/mision08.txt",
    "maps/ltdk/mision09.txt",
    "maps/ltdk/mision10.txt",
];

/// Campaña de El Retorno del Señor de los Brujos (10 misiones).
pub const TROWL_CAMPAIGN: &[&str] = &[
    "maps/trowl/mision01.txt",
    "maps/trowl/mision02.txt",
    "maps/trowl/mision03.txt",
    "maps/trowl/mision04.txt",
    "maps/trowl/mision05.txt",
    "maps/trowl/mision06.txt",
    "maps/trowl/mision07.txt",
    "maps/trowl/mision08.txt",
    "maps/trowl/mision09.txt",
    "maps/trowl/mision10.txt",
];

/// Campaña de La Profecía de Telor (13 misiones).
pub const TTP_CAMPAIGN: &[&str] = &[
    "maps/ttp/mision01.txt",
    "maps/ttp/mision02.txt",
    "maps/ttp/mision03.txt",
    "maps/ttp/mision04.txt",
    "maps/ttp/mision05.txt",
    "maps/ttp/mision06.txt",
    "maps/ttp/mision07.txt",
    "maps/ttp/mision08.txt",
    "maps/ttp/mision09.txt",
    "maps/ttp/mision10.txt",
    "maps/ttp/mision11.txt",
    "maps/ttp/mision12.txt",
    "maps/ttp/mision13.txt",
];

/// Campaña de El Tormento de la Reina de los Espíritus (14 misiones).
pub const TSQT_CAMPAIGN: &[&str] = &[
    "maps/tsqt/mision01.txt",
    "maps/tsqt/mision02.txt",
    "maps/tsqt/mision03.txt",
    "maps/tsqt/mision04.txt",
    "maps/tsqt/mision05.txt",
    "maps/tsqt/mision06.txt",
    "maps/tsqt/mision07.txt",
    "maps/tsqt/mision08.txt",
    "maps/tsqt/mision09.txt",
    "maps/tsqt/mision10.txt",
    "maps/tsqt/mision11.txt",
    "maps/tsqt/mision12.txt",
    "maps/tsqt/mision13.txt",
    "maps/tsqt/mision14.txt",
];

/// Campaña de Las Junglas de Delthrak (16 misiones con ramas).
pub const DELTHRAK_CAMPAIGN: &[&str] = &[
    "maps/delthrak/mision01.txt",
    "maps/delthrak/mision02.txt",
    "maps/delthrak/mision03.txt",
    "maps/delthrak/mision04.txt",
    "maps/delthrak/mision05.txt",
    "maps/delthrak/mision06.txt",
    "maps/delthrak/mision07.txt",
    "maps/delthrak/mision08.txt",
    "maps/delthrak/mision09.txt",
    "maps/delthrak/mision10.txt",
    "maps/delthrak/mision11.txt",
    "maps/delthrak/mision12.txt",
    "maps/delthrak/mision13.txt",
    "maps/delthrak/mision14.txt",
    "maps/delthrak/mision15.txt",
    "maps/delthrak/mision16.txt",
];

/// Entrada del menú de lanzamiento: hechizo propio o pergamino de un uso.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CastKind {
    Spell,
    Scroll,
}

/// Sustituye los héroes del mapa por las clases elegidas (1-4, sin duplicar),
/// conservando las posiciones de aparición en orden.
fn apply_hero_selection(map: &mut Map, classes: &[String]) -> Result<(), String> {
    if classes.is_empty() {
        return Ok(());
    }
    if classes.len() > 4 {
        return Err("Máximo 4 héroes.".to_string());
    }
    let mut seen = std::collections::HashSet::new();
    for class in classes {
        let key = crate::entity::hero::normalize_class(class);
        if !seen.insert(key) {
            return Err(format!("Héroe duplicado: {class}."));
        }
    }
    let spawns: Vec<(crate::entity::Position, u32)> = map
        .entity_placements
        .iter()
        .filter(|p| p.entity.is_hero())
        .map(|p| (p.entity.position, p.declared_room))
        .collect();
    if spawns.is_empty() {
        return Err("El mapa no tiene posiciones de héroe.".to_string());
    }
    if classes.len() > spawns.len() {
        return Err(format!(
            "El mapa solo tiene {} posiciones de héroe.",
            spawns.len()
        ));
    }
    map.entity_placements.retain(|p| !p.entity.is_hero());
    for (class, (pos, room)) in classes.iter().zip(spawns) {
        let class = crate::entity::hero::normalize_class(class);
        let race = match class.as_str() {
            "Dwarf" => "Dwarf",
            "Elfo" => "Elf",
            _ => "Human",
        };
        let entity = crate::entity::hero::new_hero(race, &class, None, pos, room);
        map.entity_placements.push(crate::map::EntityPlacement {
            entity,
            declared_room: room,
        });
    }
    map.hero_spawns = map
        .entity_placements
        .iter()
        .filter(|p| p.entity.is_hero())
        .map(|p| (p.entity.position.x, p.entity.position.y))
        .collect();
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Phase {
    #[default]
    HeroTurn,
    EnemyTurn,
    /// Entre misiones: Armería y Alquimista con el oro acumulado.
    Shop,
    /// Carta de evento de mazmorra esperando una decisión del jugador.
    EventChoice,
    /// Delthrak: elección de la siguiente misión/camino de campaña.
    MissionChoice,
    Victory,
    Defeat,
}

/// Carta de tesoro robada y mostrada, pendiente de que el jugador pulse OK.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingTreasure {
    pub hero: EntityId,
    pub card: crate::game::TreasureCard,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum PendingCastKind {
    Spell(usize),
    Scroll(usize),
}

/// Hechizo o pergamino de un Héroe esperando que se valide su carta.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingCast {
    pub caster: EntityId,
    pub kind: PendingCastKind,
    pub target: Option<EntityId>,
    /// Reparto de daño pendiente de Luz purificadora (vacío para el resto).
    #[serde(default)]
    pub light_allocations: Vec<(EntityId, u8)>,
    /// Elecciones Cuerpo/Mente pendientes de Restauración Divina.
    #[serde(default)]
    pub restore_choices: Vec<(EntityId, bool)>,
    /// Elección explícita pendiente del Hada (Druida).
    #[serde(default)]
    pub fairy_action: Option<crate::game::event::FairyAction>,
}

/// Instantánea del estado al comenzar el turno de un Héroe para Regresión.
struct TurnSnapshot {
    board: Board,
    deck: TreasureDeck,
    dungeon: DungeonDeck,
    stats: MissionStats,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissionOption {
    pub label: String,
    pub path: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MissionChoice {
    pub options: Vec<MissionOption>,
}

/// Continuación del fin de turno de un Héroe cuando un efecto `fin_turno`
/// queda pausado por su mensaje modal. `tail_done` indica que ya se
/// ejecutaron los pasos posteriores al efecto y solo falta avanzar turno.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct PendingTurnEnd {
    pub hero: Option<EntityId>,
    #[serde(default)]
    pub tail_done: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
    pub text: String,
    pub tone: EventTone,
}

/// Contadores de la misión actual para la pantalla de resumen.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct MissionStats {
    #[serde(default)]
    pub steps: u32,
    #[serde(default)]
    pub monsters_killed: u32,
    #[serde(default)]
    pub traps_triggered: u32,
    #[serde(default)]
    pub traps_disarmed: u32,
    #[serde(default)]
    pub secret_doors_found: u32,
    #[serde(default)]
    pub gold_found: u32,
    #[serde(default)]
    pub objects_found: u32,
    #[serde(default)]
    pub damage_dealt: u32,
    #[serde(default)]
    pub damage_taken: u32,
    #[serde(default)]
    pub heroes_lost: u32,
}

impl MissionStats {
    pub fn record(&mut self, event: &Event) {
        match event {
            Event::Moved { .. } => self.steps += 1,
            Event::EnemyDied { .. } => self.monsters_killed += 1,
            Event::TrapTriggered { dodged, damage, .. } => {
                self.traps_triggered += 1;
                if !*dodged {
                    self.damage_taken += u32::from(*damage);
                }
            }
            Event::TrapDisarmed { .. } => self.traps_disarmed += 1,
            Event::TrapDisarmFailed { damage, .. } => {
                self.damage_taken += u32::from(*damage);
            }
            Event::SecretDoorDiscovered { .. } => self.secret_doors_found += 1,
            Event::GoldFound { amount, .. } => self.gold_found += *amount,
            Event::LootTaken { gold, potions, .. } => {
                self.gold_found += *gold;
                self.objects_found += potions.len() as u32;
            }
            Event::PotionFound { .. }
            | Event::ScrollFound { .. }
            | Event::WeaponFound { .. }
            | Event::ArmorFound { .. }
            | Event::ArtifactFound { .. } => self.objects_found += 1,
            Event::HazardDrawn { damage, .. } => self.damage_taken += u32::from(*damage),
            Event::AttackResolved {
                defender_is_hero,
                damage,
                ..
            } => {
                if *defender_is_hero {
                    self.damage_taken += u32::from(*damage);
                } else {
                    self.damage_dealt += u32::from(*damage);
                }
            }
            Event::HeroDied { .. } => self.heroes_lost += 1,
            _ => {}
        }
    }
}

/// Datos agregados que se muestran al terminar una misión.
#[derive(Debug, Clone)]
pub struct MissionSummary {
    pub mission: String,
    pub rounds: u32,
    pub explored_percent: u32,
    pub steps: u32,
    pub monsters_killed: u32,
    pub monsters_remaining: u32,
    pub traps_triggered: u32,
    pub traps_disarmed: u32,
    pub traps_remaining: u32,
    pub secret_doors_found: u32,
    pub gold_found: u32,
    pub objects_found: u32,
    pub damage_dealt: u32,
    pub damage_taken: u32,
    pub heroes_alive: u32,
    pub heroes_lost: u32,
}

pub struct GameState {
    pub board: Board,
    pub dice: Box<dyn Dice>,
    pub phase: Phase,
    pub hero_order: Vec<EntityId>,
    pub(crate) hero_cursor: usize,
    pub active_hero: Option<EntityId>,
    pub turn: HeroTurnState,
    pub round: u32,
    pub log: Vec<LogEntry>,
    pub events: Vec<Event>,
    /// Contadores de la misión actual (resumen de fin de misión).
    pub stats: MissionStats,
    pub mission_index: usize,
    pub missions: Vec<String>,
    /// Cartas activas (Base + expansión oficial o selección personalizada).
    pub card_pool: CardPool,
    pub deck: TreasureDeck,
    /// Mazo de eventos de mazmorra (regla opcional).
    pub dungeon: DungeonDeck,
    /// Cartas de evento pendientes de resolver.
    pub pending_event: Option<PendingEvent>,
    /// Carta de tesoro mostrada y pendiente de resolver al pulsar OK.
    pub pending_treasure: Option<PendingTreasure>,
    /// Hechizo/pergamino del Héroe mostrado y pendiente de validar.
    pub pending_cast: Option<PendingCast>,
    /// Héroe seleccionado en la tienda.
    pub shop_hero: Option<EntityId>,
    /// La UI difiere el turno de Zargon hasta que el jugador ha visto sus
    /// tiradas. El motor puro y los tests lo dejan desactivado.
    pub defer_enemy_phase: bool,
    /// Hay una fase de Zargon esperando a que la UI la ejecute.
    pending_enemy_phase: bool,
    /// Evita contar en la misión nueva los eventos de la anterior tras un
    /// avance automático [NO_SHOP].
    suppress_stats_once: bool,
    /// Misiones completadas (ramas de Delthrak).
    pub completed_missions: Vec<String>,
    /// Elección de camino pendiente (Delthrak).
    pub mission_choice: Option<MissionChoice>,
    /// Héroes perdidos para siempre en la campaña (sacrificados en la fisura
    /// de la Misión 16 de Delthrak). Se guardan por clase.
    pub lost_heroes: Vec<String>,
    /// Héroes que aún deben elegir su poción de la Conclusión C.
    pub pending_reward_potions: Vec<EntityId>,
    /// Fin de turno pausado esperando confirmar el mensaje de un efecto.
    pub pending_turn_end: Option<PendingTurnEnd>,
    /// Mercenarios contratados en la tienda para la próxima misión.
    pub hired_mercenaries: Vec<MercenaryContract>,
    /// Mercenarios que sobrevivieron a la última misión (renovación con Cuerno).
    pub mercenary_survivors: Vec<MercenaryContract>,
    /// Estado al inicio del turno activo para deshacerlo con Regresión.
    turn_snapshot: Option<TurnSnapshot>,
}

/// Partida guardada en disco (JSON). Los dados no se serializan: al cargar
/// se crean dados nuevos.
#[derive(Clone, Serialize, Deserialize)]
pub struct SaveData {
    pub version: u32,
    pub mission_index: usize,
    pub missions: Vec<String>,
    pub board: Board,
    pub hero_order: Vec<EntityId>,
    pub hero_cursor: usize,
    pub active_hero: Option<EntityId>,
    pub turn: HeroTurnState,
    pub round: u32,
    pub deck: TreasureDeck,
    /// Pool de cartas activo. `None` en guardados antiguos: se deriva de la
    /// campaña/misiones al cargar.
    #[serde(default)]
    pub card_pool: Option<CardPool>,
    #[serde(default)]
    pub dungeon: DungeonDeck,
    #[serde(default)]
    pub pending_event: Option<PendingEvent>,
    #[serde(default)]
    pub pending_treasure: Option<PendingTreasure>,
    #[serde(default)]
    pub pending_cast: Option<PendingCast>,
    /// La partida quedó detenida en la tienda entre misiones (guardados
    /// antiguos; se conserva por compatibilidad).
    #[serde(default)]
    pub shop_phase: bool,
    /// Fase real de la partida (incluye Victory/Defeat y elecciones). Los
    /// guardados antiguos sin este campo deserializan como HeroTurn y se
    /// reconstruyen a partir del estado (`shop_phase`, recompensas...).
    #[serde(default)]
    pub phase: Phase,
    pub log: Vec<LogEntry>,
    #[serde(default)]
    pub stats: MissionStats,
    /// Misiones completadas por esta partida (para ramas de Delthrak).
    #[serde(default)]
    pub completed_missions: Vec<String>,
    /// Elección de camino pendiente (Delthrak).
    #[serde(default)]
    pub mission_choice: Option<MissionChoice>,
    /// Héroes perdidos para siempre (sacrificados en Delthrak M16).
    #[serde(default)]
    pub lost_heroes: Vec<String>,
    /// Héroes pendientes de elegir su poción de la Conclusión C.
    #[serde(default)]
    pub pending_reward_potions: Vec<EntityId>,
    /// Fin de turno pausado esperando confirmar un mensaje de efecto.
    #[serde(default)]
    pub pending_turn_end: Option<PendingTurnEnd>,
    #[serde(default)]
    pub hired_mercenaries: Vec<MercenaryContract>,
    #[serde(default)]
    pub mercenary_survivors: Vec<MercenaryContract>,
}

pub const SAVE_VERSION: u32 = 5;

impl GameState {
    pub(crate) fn is_delthrak_path(path: &str) -> bool {
        path.replace('\\', "/").contains("maps/delthrak/")
    }

    /// ¿La partida actual usa las pociones contextuales de Delthrak? Se mira
    /// el flag del mapa y la ruta de la campaña/misiones (compatible con
    /// guardados antiguos donde el flag del mapa no se serializaba bien).
    pub fn uses_delthrak_potions(&self) -> bool {
        self.board.map.delthrak_potions
            || self
                .missions
                .get(self.mission_index)
                .is_some_and(|p| Self::is_delthrak_path(p))
            || self.missions.iter().any(|p| Self::is_delthrak_path(p))
    }

    /// ¿El Mercado Negro está disponible entre misiones?
    pub fn black_market_open(&self) -> bool {
        self.board.map.black_market && !self.board.map.no_shop
    }

    /// Catálogo de la tienda contextual para la campaña en curso.
    pub fn shop_catalog(&self) -> Vec<crate::game::shop::ShopItem> {
        let mut catalog =
            crate::game::shop::catalog_for_pool(self.uses_delthrak_potions(), &self.card_pool);
        if self.black_market_open() {
            let extras = crate::game::shop::black_market_items(&catalog);
            catalog.extend(extras);
        }
        catalog
    }

    /// Objetos que un Héroe puede vender en el Mercado Negro: (etiqueta, hueco,
    /// precio de venta = mitad del precio redondeado hacia abajo).
    pub fn sell_offers(
        &self,
        hero: EntityId,
    ) -> Vec<(String, crate::game::event::InventorySlot, u32)> {
        use crate::game::ShopEffect;
        use crate::game::event::InventorySlot;
        let mut offers = Vec::new();
        if !self.black_market_open() {
            return offers;
        }
        let Some(entity) = self.board.entity(hero) else {
            return offers;
        };
        let catalog = self.shop_catalog();
        let half = |price: u32| price / 2;
        let potion_price = |name: &str| {
            catalog.iter().find_map(|item| match &item.effect {
                ShopEffect::Potion(p) if p.name.eq_ignore_ascii_case(name) => {
                    Some(half(item.price))
                }
                _ => None,
            })
        };
        let weapon_price = |name: &str| {
            catalog.iter().find_map(|item| match &item.effect {
                ShopEffect::Weapon(w) if w.name.eq_ignore_ascii_case(name) => {
                    Some(half(item.price))
                }
                _ => None,
            })
        };
        let armor_price = |id: &str| {
            catalog.iter().find_map(|item| match &item.effect {
                ShopEffect::Armor(piece) if *piece == id => Some(half(item.price)),
                _ => None,
            })
        };
        let special_price = |pick: fn(&ShopEffect) -> bool| {
            catalog
                .iter()
                .find(|item| pick(&item.effect))
                .map(|item| half(item.price))
        };
        for (i, p) in entity.potions.iter().enumerate() {
            if let Some(price) = potion_price(&p.name)
                && price > 0
            {
                offers.push((
                    format!("Poción: {}", p.name),
                    InventorySlot::Potion(i),
                    price,
                ));
            }
        }
        for (i, w) in entity.weapons.iter().enumerate() {
            if let Some(price) = weapon_price(&w.name)
                && price > 0
            {
                offers.push((format!("Arma: {}", w.name), InventorySlot::Weapon(i), price));
            }
        }
        for i in 0..entity.armor_item_count() {
            if let Some((piece, _)) = entity.armor_item_at(i)
                && piece != "hierro_frio"
                && let Some(price) = armor_price(piece)
                && price > 0
            {
                let name = crate::game::shop::armor_item(piece)
                    .map(|item| item.name)
                    .unwrap_or_else(|| piece.to_string());
                offers.push((format!("Armadura: {name}"), InventorySlot::Armor(i), price));
            }
        }
        if entity.has_tools
            && let Some(price) = special_price(|e| matches!(e, ShopEffect::Tools))
            && price > 0
        {
            offers.push(("Herramientas".into(), InventorySlot::Tools, price));
        }
        if entity.holy_water > 0
            && let Some(price) = special_price(|e| matches!(e, ShopEffect::HolyWater))
            && price > 0
        {
            offers.push((
                format!("Agua Bendita (x{})", entity.holy_water),
                InventorySlot::HolyWater,
                price,
            ));
        }
        if entity.abrojos > 0
            && let Some(price) = special_price(|e| matches!(e, ShopEffect::Abrojos))
            && price > 0
        {
            offers.push((
                format!("Abrojos (x{})", entity.abrojos),
                InventorySlot::Abrojos,
                price,
            ));
        }
        if entity.smoke_bombs > 0
            && let Some(price) = special_price(|e| matches!(e, ShopEffect::SmokeBomb))
            && price > 0
        {
            offers.push((
                format!("Bombas de Humo (x{})", entity.smoke_bombs),
                InventorySlot::SmokeBomb,
                price,
            ));
        }
        if entity.reagent_case_uses > 0
            && let Some(price) = special_price(|e| matches!(e, ShopEffect::ReagentCase))
            && price > 0
        {
            offers.push((
                format!("Estuche de Reactivos ({} usos)", entity.reagent_case_uses),
                InventorySlot::ReagentCase,
                price,
            ));
        }
        offers
    }

    /// Vende un objeto del Héroe en el Mercado Negro (mitad de precio).
    pub fn sell_item(
        &mut self,
        hero: EntityId,
        slot: crate::game::event::InventorySlot,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        if self.phase != Phase::Shop {
            events.push(Event::Info("Solo se vende entre misiones.".into()));
            return events;
        }
        if !self.black_market_open() {
            events.push(Event::Info(
                "El Mercado Negro no está disponible en esta misión.".into(),
            ));
            return events;
        }
        let Some((label, _, price)) = self
            .sell_offers(hero)
            .into_iter()
            .find(|(_, offer_slot, _)| *offer_slot == slot)
        else {
            events.push(Event::Info(
                "Ese objeto no se puede vender en el Mercado Negro.".into(),
            ));
            return events;
        };
        let Some(hero_name) = self
            .board
            .entity(hero)
            .filter(|e| e.is_hero() && e.is_alive())
            .map(|e| e.name().to_string())
        else {
            events.push(Event::Info("Héroe no disponible.".into()));
            return events;
        };
        let _ = self.board.drop_item(hero, slot);
        if let Some(entity) = self.board.entity_mut(hero) {
            entity.gold += price;
        }
        events.push(Event::Info(format!(
            "{hero_name} vende {label} en el Mercado Negro por {price} de oro."
        )));
        events
    }

    /// Pociones que pueden elegirse como premio de la Conclusión C (todas
    /// las de la tienda del alquimista). Variante histórica sin contexto de
    /// campaña: conserva las dos variantes de curación para compatibilidad.
    pub fn reward_potion_choices() -> Vec<crate::entity::shared::Potion> {
        let mut choices: Vec<crate::entity::shared::Potion> = crate::game::shop::catalog_for(false)
            .into_iter()
            .filter_map(|item| match item.effect {
                crate::game::ShopEffect::Potion(potion) => Some(potion),
                _ => None,
            })
            .collect();
        if !choices
            .iter()
            .any(|p| p.name == "Poción de curación (Delthrak)")
        {
            choices.push(crate::entity::shared::potion::delthrak_healing_potion());
        }
        choices
    }

    /// Pociones de premio contextuales para esta partida: en Delthrak la
    /// "Poción de curación" es la de 1 Dado Rojo (500); en otras campañas no
    /// aparece la variante de Delthrak.
    pub fn reward_potion_choices_for(&self) -> Vec<crate::entity::shared::Potion> {
        self.shop_catalog()
            .into_iter()
            .filter_map(|item| match item.effect {
                crate::game::ShopEffect::Potion(potion) => Some(potion),
                _ => None,
            })
            .collect()
    }

    /// Héroe que debe elegir su poción de premio, si queda alguno.
    pub fn pending_reward_potion_hero(&self) -> Option<EntityId> {
        self.pending_reward_potions.iter().copied().find(|id| {
            self.board
                .entity(*id)
                .is_some_and(|e| e.is_alive() && e.is_hero())
        })
    }

    pub fn new() -> Result<Self, String> {
        let source: &[&str] = if CAMPAIGN
            .iter()
            .all(|path| std::path::Path::new(path).is_file())
        {
            CAMPAIGN
        } else {
            BASE_CAMPAIGN
        };
        let missions: Vec<String> = source.iter().map(|s| s.to_string()).collect();
        let map = Map::load(&missions[0])?;
        let card_pool = CardPool::base_only();
        let mut deck = TreasureDeck::from_pool(&card_pool);
        let mut dice = RandomDice::new();
        deck.shuffle(&mut dice);
        // Mazo personalizado si el usuario aporta maps/treasure.txt.
        let custom = Self::load_custom_deck(&mut dice);
        Ok(Self::with_missions(
            map,
            Box::new(dice),
            missions,
            0,
            custom.unwrap_or(deck),
            card_pool,
        ))
    }

    pub fn with_dice(map: Map, dice: Box<dyn Dice>) -> Self {
        let card_pool = CardPool::base_only();
        let deck = TreasureDeck::from_pool(&card_pool);
        Self::with_missions(
            map,
            dice,
            vec!["maps/level1.txt".to_string()],
            0,
            deck,
            card_pool,
        )
    }

    /// Misión suelta fuera de campaña (del editor o de maps/*.txt).
    pub fn single_mission(path: &str) -> Result<Self, String> {
        Self::single_mission_with_heroes(path, &[])
    }

    /// Misión suelta con héroes elegidos (1-4 clases, sin duplicados).
    /// Si `classes` está vacío se usan los héroes definidos en el mapa.
    pub fn single_mission_with_heroes(path: &str, classes: &[String]) -> Result<Self, String> {
        let pool = CardPool::for_mission_path(path);
        Self::single_mission_with_heroes_and_pool(path, classes, pool)
    }

    /// Misión suelta con héroes y un pool de cartas explícito (misiones
    /// personalizadas: Base + las cartas que elija el jugador).
    pub fn single_mission_with_heroes_and_pool(
        path: &str,
        classes: &[String],
        card_pool: CardPool,
    ) -> Result<Self, String> {
        let mut map = Map::load(path)?;
        apply_hero_selection(&mut map, classes)?;
        let mut dice = RandomDice::new();
        let mut deck = TreasureDeck::from_pool(&card_pool);
        deck.shuffle(&mut dice);
        let custom = Self::load_custom_deck(&mut dice);
        Ok(Self::with_missions(
            map,
            Box::new(dice),
            vec![path.to_string()],
            0,
            custom.unwrap_or(deck),
            card_pool,
        ))
    }

    /// Campaña oficial del juego base con los héroes del mapa.
    pub fn new_base() -> Result<Self, String> {
        Self::campaign_from(BASE_CAMPAIGN, &[])
    }

    /// Campaña oficial del juego base con héroes elegidos (1-4, sin duplicados).
    pub fn base_campaign_with_heroes(classes: &[String]) -> Result<Self, String> {
        Self::campaign_from(BASE_CAMPAIGN, classes)
    }

    /// Campaña con héroes elegidos (1-4 clases, sin duplicados).
    pub fn campaign_with_heroes(classes: &[String]) -> Result<Self, String> {
        Self::campaign_from(CAMPAIGN, classes)
    }

    /// Campaña base empezando por la misión `start` (0 = la primera).
    pub fn base_campaign_from(start: usize, classes: &[String]) -> Result<Self, String> {
        Self::campaign_from_start(BASE_CAMPAIGN, start, classes)
    }

    /// Campaña de La Torre de Kellar con héroes elegidos.
    pub fn ltdk_campaign_with_heroes(classes: &[String]) -> Result<Self, String> {
        Self::campaign_from(LTDK_CAMPAIGN, classes)
    }

    /// Campaña de La Torre de Kellar empezando por la misión `start`.
    pub fn ltdk_campaign_from(start: usize, classes: &[String]) -> Result<Self, String> {
        Self::campaign_from_start(LTDK_CAMPAIGN, start, classes)
    }

    /// Campaña de El Retorno del Señor de los Brujos con héroes elegidos.
    pub fn trowl_campaign_with_heroes(classes: &[String]) -> Result<Self, String> {
        Self::campaign_from(TROWL_CAMPAIGN, classes)
    }

    /// Campaña de El Retorno del Señor de los Brujos desde `start`.
    pub fn trowl_campaign_from(start: usize, classes: &[String]) -> Result<Self, String> {
        Self::campaign_from_start(TROWL_CAMPAIGN, start, classes)
    }

    /// Campaña de La Profecía de Telor con héroes elegidos.
    pub fn ttp_campaign_with_heroes(classes: &[String]) -> Result<Self, String> {
        Self::campaign_from(TTP_CAMPAIGN, classes)
    }

    /// Campaña de La Profecía de Telor desde `start`.
    pub fn ttp_campaign_from(start: usize, classes: &[String]) -> Result<Self, String> {
        Self::campaign_from_start(TTP_CAMPAIGN, start, classes)
    }

    /// Campaña de El Tormento de la Reina de los Espíritus con héroes elegidos.
    pub fn tsqt_campaign_with_heroes(classes: &[String]) -> Result<Self, String> {
        Self::campaign_from(TSQT_CAMPAIGN, classes)
    }

    /// Campaña de El Tormento de la Reina de los Espíritus desde `start`.
    pub fn tsqt_campaign_from(start: usize, classes: &[String]) -> Result<Self, String> {
        Self::campaign_from_start(TSQT_CAMPAIGN, start, classes)
    }

    /// Campaña de Las Junglas de Delthrak con héroes elegidos.
    pub fn delthrak_campaign_with_heroes(classes: &[String]) -> Result<Self, String> {
        Self::campaign_from(DELTHRAK_CAMPAIGN, classes)
    }

    /// Campaña de Las Junglas de Delthrak desde una misión concreta.
    pub fn delthrak_campaign_from(start: usize, classes: &[String]) -> Result<Self, String> {
        Self::campaign_from_start(DELTHRAK_CAMPAIGN, start, classes)
    }

    /// Campaña corta empezando por la misión `start` (0 = la primera).
    pub fn campaign_from_index(start: usize, classes: &[String]) -> Result<Self, String> {
        Self::campaign_from_start(CAMPAIGN, start, classes)
    }

    fn campaign_from(missions: &[&str], classes: &[String]) -> Result<Self, String> {
        Self::campaign_from_start(missions, 0, classes)
    }

    /// Arranca una campaña desde una lista de misiones arbitraria. Es la vía
    /// genérica que usan los perfiles guardados y servirá a futuras campañas
    /// sin depender de rutas o constantes concretas.
    pub fn from_missions(
        missions: Vec<String>,
        start: usize,
        classes: &[String],
    ) -> Result<Self, String> {
        let first_path = missions.first().map(String::as_str).unwrap_or("");
        let pool = CardPool::for_mission_path(first_path);
        Self::from_missions_with_pool(missions, start, classes, pool)
    }

    /// Campaña/misiones con un pool de cartas explícito.
    pub fn from_missions_with_pool(
        missions: Vec<String>,
        start: usize,
        classes: &[String],
        card_pool: CardPool,
    ) -> Result<Self, String> {
        if missions.is_empty() {
            return Err("La campaña no tiene misiones.".to_string());
        }
        let start = start.min(missions.len().saturating_sub(1));
        let mut map = Map::load(&missions[start])?;
        apply_hero_selection(&mut map, classes)?;
        let mut dice = RandomDice::new();
        let mut deck = TreasureDeck::from_pool(&card_pool);
        deck.shuffle(&mut dice);
        let custom = Self::load_custom_deck(&mut dice);
        Ok(Self::with_missions(
            map,
            Box::new(dice),
            missions,
            start,
            custom.unwrap_or(deck),
            card_pool,
        ))
    }

    fn campaign_from_start(
        missions: &[&str],
        start: usize,
        classes: &[String],
    ) -> Result<Self, String> {
        let missions: Vec<String> = missions.iter().map(|s| s.to_string()).collect();
        Self::from_missions(missions, start, classes)
    }

    pub(crate) fn with_missions(
        map: Map,
        dice: Box<dyn Dice>,
        missions: Vec<String>,
        mission_index: usize,
        deck: TreasureDeck,
        card_pool: CardPool,
    ) -> Self {
        let mut dice = dice;
        let mut board = Board::new(map);
        board.alchemy_deck = crate::game::alchemy::AlchemyDeck::from_pool(&card_pool);
        board.alchemy_deck.shuffle(&mut *dice);
        let hero_order = board.heroes_in_order();
        let mut state = Self {
            board,
            dice,
            phase: Phase::HeroTurn,
            hero_order,
            hero_cursor: 0,
            active_hero: None,
            turn: HeroTurnState::default(),
            round: 1,
            log: Vec::new(),
            events: Vec::new(),
            stats: MissionStats::default(),
            mission_index,
            missions,
            card_pool,
            deck,
            dungeon: DungeonDeck::default(),
            pending_event: None,
            pending_treasure: None,
            pending_cast: None,
            shop_hero: None,
            defer_enemy_phase: false,
            pending_enemy_phase: false,
            suppress_stats_once: false,
            completed_missions: Vec::new(),
            mission_choice: None,
            lost_heroes: Vec::new(),
            pending_reward_potions: Vec::new(),
            pending_turn_end: None,
            hired_mercenaries: Vec::new(),
            mercenary_survivors: Vec::new(),
            turn_snapshot: None,
        };
        let start_hero = state.board.living_heroes().first().copied();
        let mut events = state.board.fire_effects(
            EffectTrigger::Start,
            EffectContext {
                hero: start_hero,
                ..Default::default()
            },
        );
        state.process_room_effects(&mut events);
        state.start_or_enemy(&mut events);
        state.commit(events);
        state
    }

    /// Lee `maps/treasure.txt` si existe (formato en REGLAS.md, Anexo E).
    fn load_custom_deck(dice: &mut dyn Dice) -> Option<TreasureDeck> {
        for path in ["maps/treasure.txt", "treasure.txt"] {
            let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
            let content = std::fs::read_to_string(path)
                .or_else(|_| std::fs::read_to_string(&manifest))
                .ok()?;
            match Self::parse_deck(&content) {
                Ok(mut deck) => {
                    deck.shuffle(dice);
                    return Some(deck);
                }
                Err(_) => continue,
            }
        }
        None
    }

    /// Formato: `Gold, cantidad, etiqueta` / `Potion, nombre` /
    /// `Hazard, nombre, descripción, daño` / `Wandering`.
    pub fn parse_deck(content: &str) -> Result<TreasureDeck, String> {
        use crate::game::TreasureCard;
        let mut cards = Vec::new();
        for (number, raw) in content.lines().enumerate() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if line.eq_ignore_ascii_case("[TREASURE]") {
                continue;
            }
            let parts: Vec<&str> = line.split(',').map(str::trim).collect();
            match parts.first().map(|s| s.to_ascii_lowercase()).as_deref() {
                Some("gold") => {
                    if parts.len() < 3 {
                        return Err(format!(
                            "Línea {}: Gold necesita cantidad y etiqueta",
                            number + 1
                        ));
                    }
                    let amount: u32 = parts[1]
                        .parse()
                        .map_err(|_| format!("Línea {}: oro inválido", number + 1))?;
                    cards.push(TreasureCard::Gold {
                        amount,
                        label: parts[2].to_string(),
                        card_id: None,
                    });
                }
                Some("potion") => {
                    if parts.len() < 2 {
                        return Err(format!("Línea {}: Potion necesita nombre", number + 1));
                    }
                    match crate::entity::shared::potion::by_name(parts[1]) {
                        Some(potion) => cards.push(TreasureCard::Potion(potion)),
                        None => return Err(format!("Línea {}: poción desconocida", number + 1)),
                    }
                }
                Some("hazard") => {
                    if parts.len() < 4 {
                        return Err(format!(
                            "Línea {}: Hazard necesita nombre, descripción y daño",
                            number + 1
                        ));
                    }
                    let damage: u8 = parts[3]
                        .parse()
                        .map_err(|_| format!("Línea {}: daño inválido", number + 1))?;
                    cards.push(TreasureCard::Hazard {
                        name: parts[1].to_string(),
                        description: parts[2].to_string(),
                        damage,
                        card_id: None,
                    });
                }
                Some("wandering") => cards.push(TreasureCard::WanderingMonster),
                other => {
                    return Err(format!(
                        "Línea {}: carta desconocida '{:?}'",
                        number + 1,
                        other
                    ));
                }
            }
        }
        if cards.is_empty() {
            return Err("El mazo personalizado está vacío".into());
        }
        Ok(TreasureDeck::with_cards(cards))
    }

    pub fn current_hero(&self) -> Option<&Entity> {
        self.active_hero.and_then(|id| self.board.entity(id))
    }

    pub fn current_hero_id(&self) -> Option<EntityId> {
        self.active_hero
    }

    pub fn is_hero_phase(&self) -> bool {
        self.phase == Phase::HeroTurn
    }

    pub fn is_finished(&self) -> bool {
        matches!(self.phase, Phase::Victory | Phase::Defeat)
    }

    pub fn mission_name(&self) -> String {
        format!("Misión {}/{}", self.mission_index + 1, self.missions.len())
    }

    /// Prepara la carta de un hechizo del Héroe activo antes de resolverlo.
    /// Devuelve los eventos a publicar, o `None` si no procede (no hay héroe,
    /// índice inválido o ya hay otra carta abierta).
    fn begin_pending_spell_card(
        &mut self,
        spell_index: usize,
        target: Option<EntityId>,
        light_allocations: Vec<(EntityId, u8)>,
        restore_choices: Vec<(EntityId, bool)>,
        fairy_action: Option<crate::game::event::FairyAction>,
    ) -> Option<Vec<Event>> {
        if self.pending_cast.is_some() {
            return None;
        }
        let caster = self.active_hero?;
        let (name, title, text) = {
            let entity = self.board.entity(caster)?;
            let sp = entity.spells.get(spell_index)?;
            let name = entity.name().to_string();
            let title = crate::game::cartas::titulo_o(&sp.name, &sp.name).to_string();
            let tipo = match sp.element {
                crate::entity::shared::spell::SpellElement::Style
                | crate::entity::shared::spell::SpellElement::Deed => "Habilidad",
                _ => "Hechizo de Héroe",
            };
            let text =
                crate::game::cartas::texto_o_tipo(&sp.name, tipo, &sp.description).to_string();
            (name, title, text)
        };
        if let Some(reason) = self.cast_block_reason() {
            return Some(vec![Event::Blocked {
                hero: caster,
                name,
                reason,
            }]);
        }
        self.pending_cast = Some(PendingCast {
            caster,
            kind: PendingCastKind::Spell(spell_index),
            target,
            light_allocations,
            restore_choices,
            fairy_action,
        });
        Some(vec![Event::CardShown { name, title, text }])
    }

    pub fn apply(&mut self, action: crate::game::Action) -> Vec<Event> {
        let mut events = Vec::new();
        // Mensaje de efecto modal: el efecto queda pausado hasta OK/Enter.
        if self.board.pending_effect.is_some() {
            match action {
                crate::game::Action::ResolveEffectMessage => {
                    events.extend(self.board.resume_pending_effect());
                    if !self.board.has_pending_effect() {
                        if let Some(pending) = self.pending_turn_end.take() {
                            self.resume_pending_turn_end(pending, &mut events);
                        } else {
                            self.process_room_effects_since(&mut events, 0);
                            if !self.board.has_pending_effect() {
                                self.check_end(&mut events);
                                // Un efecto de movimiento pudo activar el
                                // mensaje justo al agotar el turno: se cierra
                                // ahora que el jugador ya lo ha confirmado.
                                if !self.is_finished()
                                    && self.phase == Phase::HeroTurn
                                    && self.turn.turn_over
                                    && self.pending_treasure.is_none()
                                    && self.pending_cast.is_none()
                                    && self.active_hero.is_some()
                                {
                                    self.finish_hero_turn(&mut events);
                                }
                            }
                        }
                    }
                }
                _ => events.push(Event::Info(
                    "Pulsa OK en el mensaje del efecto para continuar.".into(),
                )),
            }
            self.commit(events);
            return self.events.clone();
        }
        // Carta de hechizo de un monstruo pendiente durante el turno de Zargon:
        // solo se puede validar con OK antes de continuar su turno.
        if self.board.pending_enemy_spell.is_some() {
            match action {
                crate::game::Action::ResolveCard => {
                    events.extend(self.board.resume_pending_enemy_spell(&mut *self.dice));
                    if self.board.pending_enemy_spell.is_none() {
                        self.pending_enemy_phase = self.board.enemy_turn_is_active();
                        if !self.pending_enemy_phase {
                            self.finish_enemy_phase(&mut events);
                        }
                    }
                }
                _ => events.push(Event::Info(
                    "Valida la carta del hechizo para continuar.".into(),
                )),
            }
            self.commit(events);
            return self.events.clone();
        }
        // Mientras se ve una carta, solo se puede confirmar con OK.
        if (self.pending_treasure.is_some() || self.pending_cast.is_some())
            && !matches!(action, crate::game::Action::ResolveCard)
        {
            events.push(Event::Info(
                "Pulsa OK en la carta para aplicar su efecto.".into(),
            ));
            self.commit(events);
            return self.events.clone();
        }
        // Intercambio de objetos y oro entre héroes: gratis y válido tanto
        // durante la misión como en la pantalla de grupo entre misiones.
        match &action {
            crate::game::Action::TransferGold { from, to, amount } => {
                events.extend(self.board.transfer_gold(*from, *to, *amount));
                self.commit(events);
                return self.events.clone();
            }
            crate::game::Action::TransferItem { from, to, slot } => {
                events.extend(self.board.transfer_item(*from, *to, *slot));
                self.commit(events);
                return self.events.clone();
            }
            crate::game::Action::DropItem { hero, slot } => {
                events.extend(self.board.drop_item(*hero, *slot));
                self.commit(events);
                return self.events.clone();
            }
            crate::game::Action::ChoosePrayers { hero, names } => {
                events.extend(self.choose_prayers(*hero, names));
                self.commit(events);
                return self.events.clone();
            }
            crate::game::Action::ChooseElfSpells { element } => {
                events.extend(self.choose_elf_spells(element));
                self.commit(events);
                return self.events.clone();
            }
            crate::game::Action::ChooseMageSpells { groups } => {
                events.extend(self.choose_mage_spells(groups));
                self.commit(events);
                return self.events.clone();
            }
            crate::game::Action::Cast { spell, target } => {
                if let Some(mut shown) =
                    self.begin_pending_spell_card(*spell, *target, Vec::new(), Vec::new(), None)
                {
                    events.append(&mut shown);
                    self.commit(events);
                    return self.events.clone();
                }
            }
            crate::game::Action::CastLight { spell, allocations } => {
                let target = allocations.first().map(|(id, _)| *id);
                if let Some(mut shown) = self.begin_pending_spell_card(
                    *spell,
                    target,
                    allocations.clone(),
                    Vec::new(),
                    None,
                ) {
                    events.append(&mut shown);
                    self.commit(events);
                    return self.events.clone();
                }
            }
            crate::game::Action::CastRestore { spell, choices } => {
                let target = self.active_hero;
                if let Some(mut shown) =
                    self.begin_pending_spell_card(*spell, target, Vec::new(), choices.clone(), None)
                {
                    events.append(&mut shown);
                    self.commit(events);
                    return self.events.clone();
                }
            }
            crate::game::Action::CastFairy { spell, action } => {
                let target = match action {
                    crate::game::event::FairyAction::Heal(id) => Some(*id),
                    crate::game::event::FairyAction::Search => None,
                };
                if let Some(mut shown) = self.begin_pending_spell_card(
                    *spell,
                    target,
                    Vec::new(),
                    Vec::new(),
                    Some(*action),
                ) {
                    events.append(&mut shown);
                    self.commit(events);
                    return self.events.clone();
                }
            }
            crate::game::Action::CancelVanish => {
                if let Some(hero) = self.active_hero {
                    events.extend(self.board.cancel_vanish(hero));
                    self.commit(events);
                    return self.events.clone();
                }
            }
            crate::game::Action::CastScroll { scroll, target } => {
                if self.pending_cast.is_none()
                    && let Some(caster) = self.active_hero
                    && let Some(entity) = self.board.entity(caster)
                    && let Some(name) = entity.scrolls.get(*scroll)
                {
                    let caster_name = entity.name().to_string();
                    if let Some(reason) = self.cast_block_reason() {
                        events.push(Event::Blocked {
                            hero: caster,
                            name: caster_name,
                            reason,
                        });
                        self.commit(events);
                        return self.events.clone();
                    }
                    let title = crate::game::cartas::titulo_o(name, name).to_string();
                    let fallback = crate::entity::shared::spell::by_name(name)
                        .map(|sp| sp.description)
                        .unwrap_or_default();
                    let text =
                        crate::game::cartas::texto_o_tipo(name, "Pergamino de Hechizo", &fallback)
                            .to_string();
                    self.pending_cast = Some(PendingCast {
                        caster,
                        kind: PendingCastKind::Scroll(*scroll),
                        target: *target,
                        light_allocations: Vec::new(),
                        restore_choices: Vec::new(),
                        fairy_action: None,
                    });
                    events.push(Event::CardShown {
                        name: caster_name,
                        title,
                        text,
                    });
                    self.commit(events);
                    return self.events.clone();
                }
            }
            _ => {}
        }
        if let crate::game::Action::ChooseRewardPotion { potion } = &action {
            if self.phase != Phase::Victory {
                events.push(Event::Info(
                    "Las pociones de premio solo se eligen al terminar la campaña.".into(),
                ));
            } else {
                events.extend(self.choose_reward_potion(potion));
            }
            self.commit(events);
            return self.events.clone();
        }
        if self.phase == Phase::Shop {
            events.push(Event::Info(
                "Estás en la tienda entre misiones: compra y pulsa N para continuar.".into(),
            ));
            self.commit(events);
            return self.events.clone();
        }
        if self.phase == Phase::MissionChoice {
            match action {
                crate::game::Action::ResolveMissionChoice { choice } => {
                    self.resolve_mission_choice(choice, &mut events);
                }
                _ => events.push(Event::Info(
                    "Elige el próximo camino de la campaña para continuar.".into(),
                )),
            }
            self.commit(events);
            return self.events.clone();
        }
        if self.phase == Phase::EventChoice {
            match action {
                crate::game::Action::ResolveEvent { choice } => {
                    self.resolve_event_choice(choice, &mut events);
                }
                _ => events.push(Event::Info(
                    "Resuelve la carta de evento pendiente para continuar.".into(),
                )),
            }
            self.commit(events);
            return self.events.clone();
        }
        if self.phase != Phase::HeroTurn {
            let text = match self.phase {
                Phase::Victory => "La campaña ha terminado en victoria.",
                Phase::Defeat => "La misión ha terminado en derrota.",
                _ => "No es el turno de los héroes.",
            };
            events.push(Event::Info(text.into()));
            self.commit(events);
            return self.events.clone();
        }
        let Some(hero_id) = self.active_hero else {
            events.push(Event::Info("No hay héroe activo.".into()));
            self.commit(events);
            return self.events.clone();
        };
        // Si el turno ya terminó (p. ej. héroe aturdido), se avanza. Pero un
        // paso de recuperación (héroe compartiendo casilla que aún puede
        // apartarse) tiene prioridad: se ejecuta antes de avanzar.
        // Una carta de tesoro pendiente debe resolverse antes de cerrar el
        // turno aunque el Héroe ya se hubiera movido (acción = buscar).
        let resolving_pending_treasure =
            self.pending_treasure.is_some() && matches!(&action, crate::game::Action::ResolveCard);
        let resolving_pending_cast =
            self.pending_cast.is_some() && matches!(&action, crate::game::Action::ResolveCard);
        // Beber una poción es gratis y puede hacerse en cualquier momento del
        // turno, incluso cuando ya se han usado las acciones.
        let drinking_potion = matches!(&action, crate::game::Action::DrinkPotion { .. });
        let explicit_end_turn = matches!(&action, crate::game::Action::EndTurn);
        if self.turn.turn_over
            && !resolving_pending_treasure
            && !resolving_pending_cast
            && !drinking_potion
        {
            if let crate::game::Action::Step(dir) = action
                && self.board.can_recover_from_sharing(hero_id)
            {
                events.extend(
                    self.board
                        .move_step(hero_id, dir, &mut self.turn, &mut *self.dice),
                );
                self.process_movement_effects(&mut events);
                if !self.board.has_pending_effect() && !self.board.sharing_violation(hero_id) {
                    self.finish_hero_turn(&mut events);
                }
                self.commit(events);
                return self.events.clone();
            }
            self.finish_hero_turn(&mut events);
            self.commit(events);
            return self.events.clone();
        }

        if self.board.entity(hero_id).is_some_and(|e| e.vanish_active) {
            let allowed = matches!(
                &action,
                crate::game::Action::Step(_)
                    | crate::game::Action::Move { .. }
                    | crate::game::Action::RollMove { .. }
                    | crate::game::Action::AdjustMove { .. }
                    | crate::game::Action::TakeEight
                    | crate::game::Action::OpenDoor(_)
                    | crate::game::Action::EndTurn
                    | crate::game::Action::CancelVanish
                    | crate::game::Action::ResolveCard
                    | crate::game::Action::ResolveEffectMessage
            );
            if !allowed {
                let name = self
                    .board
                    .entity(hero_id)
                    .map(|e| e.name().to_string())
                    .unwrap_or_default();
                events.push(Event::Blocked {
                    hero: hero_id,
                    name,
                    reason: "Desaparecer: solo puedes moverte y abrir puertas.".into(),
                });
                self.commit(events);
                return self.events.clone();
            }
        }
        let action = if matches!(action, crate::game::Action::ResolveCard) {
            if let Some(pending) = self.pending_cast.take() {
                match pending.kind {
                    PendingCastKind::Spell(spell) if !pending.light_allocations.is_empty() => {
                        crate::game::Action::CastLight {
                            spell,
                            allocations: pending.light_allocations,
                        }
                    }
                    PendingCastKind::Spell(spell) if !pending.restore_choices.is_empty() => {
                        crate::game::Action::CastRestore {
                            spell,
                            choices: pending.restore_choices,
                        }
                    }
                    PendingCastKind::Spell(spell) if pending.fairy_action.is_some() => {
                        crate::game::Action::CastFairy {
                            spell,
                            action: pending.fairy_action.unwrap(),
                        }
                    }
                    PendingCastKind::Spell(spell) => crate::game::Action::Cast {
                        spell,
                        target: pending.target,
                    },
                    PendingCastKind::Scroll(scroll) => crate::game::Action::CastScroll {
                        scroll,
                        target: pending.target,
                    },
                }
            } else {
                action
            }
        } else {
            action
        };
        match action {
            crate::game::Action::TransferGold { .. }
            | crate::game::Action::TransferItem { .. }
            | crate::game::Action::DropItem { .. }
            | crate::game::Action::ChoosePrayers { .. }
            | crate::game::Action::ChooseElfSpells { .. }
            | crate::game::Action::ChooseMageSpells { .. } => {
                // Ya se han resuelto antes de llegar al turno.
            }
            crate::game::Action::ResolveEvent { .. } => {
                events.push(Event::Info(
                    "No hay ninguna carta de evento pendiente.".into(),
                ));
            }
            crate::game::Action::ResolveMissionChoice { .. } => {
                events.push(Event::Info(
                    "No hay ninguna elección de camino pendiente.".into(),
                ));
            }
            crate::game::Action::ResolveEffectMessage => {
                events.push(Event::Info(
                    "No hay ningún mensaje de efecto pendiente.".into(),
                ));
            }
            crate::game::Action::EndTurn => {
                // Terminar sin haber elegido movimiento lo pierde.
                self.turn.pending_move = None;
                if self.turn.must_leave && self.board.has_free_adjacent(hero_id) {
                    events.push(Event::Blocked {
                        hero: hero_id,
                        name: self
                            .board
                            .entity(hero_id)
                            .map(|e| e.name().to_string())
                            .unwrap_or_default(),
                        reason: "Estás entre escombros: sal a una casilla libre.".into(),
                    });
                    self.commit(events);
                    return self.events.clone();
                }
                if self.board.no_end_turn_at(hero_id) {
                    events.push(Event::Blocked {
                        hero: hero_id,
                        name: self
                            .board
                            .entity(hero_id)
                            .map(|e| e.name().to_string())
                            .unwrap_or_default(),
                        reason: "No puedes terminar el turno sobre el estanque o la fogata: muévete a una casilla adyacente.".into(),
                    });
                    self.commit(events);
                    return self.events.clone();
                }
                if self.board.sharing_violation(hero_id) || self.board.on_wall(hero_id) {
                    // Compartir casilla (o estar en un muro) no termina el turno
                    // si aún puede apartarse a una casilla libre.
                    let must_step_off =
                        self.board.on_wall(hero_id) || self.board.can_recover_from_sharing(hero_id);
                    if must_step_off {
                        events.push(Event::Blocked {
                            hero: hero_id,
                            name: self
                                .board
                                .entity(hero_id)
                                .map(|e| e.name().to_string())
                                .unwrap_or_default(),
                            reason: "No puedes terminar compartiendo casilla: apártate a una libre (vale aunque no te quede movimiento).".into(),
                        });
                        self.commit(events);
                        return self.events.clone();
                    }
                }
                self.turn.end_turn();
            }
            crate::game::Action::Step(dir) => {
                self.take_pending_move(hero_id, &mut events);
                let moved = self
                    .board
                    .move_step(hero_id, dir, &mut self.turn, &mut *self.dice);
                let crossed =
                    crate::game::teleport::crossed_door(&moved, &self.board.map).is_some();
                let hero_moved = moved.iter().any(|e| matches!(e, Event::Moved { .. }));
                events.extend(moved);
                if crossed {
                    self.teleport_after_door(hero_id, &mut events);
                }
                if let Some(event) = self.board.claim_mine_gold(hero_id) {
                    events.push(event);
                }
                if hero_moved {
                    self.apply_grasping_roots(hero_id, &mut events);
                }
            }
            crate::game::Action::Move { dir, steps } => {
                self.take_pending_move(hero_id, &mut events);
                let moved =
                    self.board
                        .move_steps(hero_id, dir, steps, &mut self.turn, &mut *self.dice);
                let crossed =
                    crate::game::teleport::crossed_door(&moved, &self.board.map).is_some();
                let hero_moved = moved.iter().any(|e| matches!(e, Event::Moved { .. }));
                events.extend(moved);
                if crossed {
                    self.teleport_after_door(hero_id, &mut events);
                }
                if let Some(event) = self.board.claim_mine_gold(hero_id) {
                    events.push(event);
                }
                if hero_moved {
                    self.apply_grasping_roots(hero_id, &mut events);
                }
            }
            crate::game::Action::Jump(dir) => {
                self.take_pending_move(hero_id, &mut events);
                events.extend(
                    self.board
                        .jump(hero_id, dir, &mut self.turn, &mut *self.dice),
                );
                if let Some(event) = self.board.claim_mine_gold(hero_id) {
                    events.push(event);
                }
            }
            crate::game::Action::TriggerTrap(dir) => {
                events.extend(self.board.trigger_furniture_trap(
                    hero_id,
                    dir,
                    &mut self.turn,
                    &mut *self.dice,
                ));
            }
            crate::game::Action::OpenDoor(dir) => {
                if self.turn.must_leave {
                    events.push(Event::Blocked {
                        hero: hero_id,
                        name: self
                            .board
                            .entity(hero_id)
                            .map(|e| e.name().to_string())
                            .unwrap_or_default(),
                        reason: "Estás entre escombros: sal a una casilla libre.".into(),
                    });
                } else {
                    events.extend(self.board.open_door_with_dice(
                        hero_id,
                        dir,
                        &mut *self.dice,
                        &mut self.turn,
                    ));
                }
            }
            crate::game::Action::Attack(target) => {
                events.extend(self.board.attack_action(
                    hero_id,
                    target,
                    Some(&mut self.turn),
                    &mut *self.dice,
                ));
            }
            crate::game::Action::AttackIce { x, y } => {
                events.extend(self.board.attack_ice(
                    hero_id,
                    x,
                    y,
                    Some(&mut self.turn),
                    &mut *self.dice,
                ));
            }
            crate::game::Action::Cast { spell, target } => {
                events.extend(self.board.cast_spell(
                    hero_id,
                    spell,
                    target,
                    Some(&mut self.turn),
                    &mut *self.dice,
                ));
            }
            crate::game::Action::CastLight { spell, allocations } => {
                events.extend(self.board.cast_spell_light(
                    hero_id,
                    spell,
                    &allocations,
                    Some(&mut self.turn),
                    &mut *self.dice,
                ));
            }
            crate::game::Action::CastRestore { spell, choices } => {
                events.extend(self.board.cast_spell_restore(
                    hero_id,
                    spell,
                    &choices,
                    Some(&mut self.turn),
                    &mut *self.dice,
                ));
            }
            crate::game::Action::CastFairy { spell, action } => {
                events.extend(self.board.cast_spell_fairy(
                    hero_id,
                    spell,
                    action,
                    Some(&mut self.turn),
                    &mut *self.dice,
                ));
            }
            crate::game::Action::CancelVanish => {
                events.extend(self.board.cancel_vanish(hero_id));
            }
            crate::game::Action::CastScroll { scroll, target } => {
                events.extend(self.board.cast_scroll(
                    hero_id,
                    scroll,
                    target,
                    Some(&mut self.turn),
                    &mut *self.dice,
                ));
            }
            crate::game::Action::CastGenieDoor { x, y, dir } => {
                events.extend(
                    self.board
                        .cast_genie_door(hero_id, x, y, dir, &mut self.turn),
                );
            }
            crate::game::Action::EquipWeapon { weapon } => {
                events.extend(self.board.equip_weapon(hero_id, weapon));
            }
            crate::game::Action::ToggleArmor { armor } => {
                events.extend(self.board.toggle_armor(hero_id, armor));
            }
            crate::game::Action::DrinkPotion { potion } => {
                events.extend(self.board.drink_potion(
                    hero_id,
                    potion,
                    &mut self.turn,
                    &mut *self.dice,
                ));
            }
            crate::game::Action::AdministerPotion { ally, potion } => {
                events.extend(self.board.administer_potion_to_ally(
                    hero_id,
                    ally,
                    potion,
                    &mut self.turn,
                    &mut *self.dice,
                ));
            }
            crate::game::Action::UseRingOfReturn => {
                events.extend(self.board.use_ring_of_return(hero_id, &mut self.turn));
            }
            crate::game::Action::SummonRaptor => {
                events.extend(self.board.summon_raptor(hero_id, &mut self.turn));
            }
            crate::game::Action::UseSmokeBomb { target } => {
                events.extend(self.board.use_smoke_bomb(hero_id, target));
            }
            crate::game::Action::UseAbrojos { target } => {
                events.extend(self.board.use_abrojos(hero_id, target));
            }
            crate::game::Action::UseReagent { reagent } => {
                events.extend(self.board.consume_reagent(hero_id, reagent));
            }
            crate::game::Action::UseSacredMask => {
                events.extend(self.board.use_sacred_mask(hero_id));
            }
            crate::game::Action::UseShadowCloak => {
                events.extend(self.board.use_shadow_cloak(hero_id, &mut self.turn));
            }
            crate::game::Action::UseWarHorn => {
                events.extend(self.board.use_war_horn(hero_id, &mut self.turn));
            }
            crate::game::Action::UseHealingBracelet => {
                events.extend(self.board.use_healing_bracelet(hero_id));
            }
            crate::game::Action::UseDisappearanceDust { target } => {
                events.extend(self.board.use_disappearance_dust(hero_id, target));
            }
            crate::game::Action::UseWizardTome => {
                events.extend(self.board.use_wizard_tome(hero_id));
            }
            crate::game::Action::UseTelekinesis { target } => {
                events.extend(self.board.use_telekinesis(hero_id, target, &mut *self.dice));
            }
            crate::game::Action::UseDedoAnillo { target } => {
                events.extend(self.board.use_dedo_anillo(hero_id, target, &mut *self.dice));
            }
            crate::game::Action::UseFamiliar { dir } => {
                events.extend(self.board.use_familiar(hero_id, dir));
            }
            crate::game::Action::CraftPotion { reagent, choice } => {
                events.extend(self.board.craft_potion(
                    hero_id,
                    reagent,
                    choice,
                    &mut self.turn,
                    &mut *self.dice,
                ));
            }
            crate::game::Action::CraftWithPhoenixAshes { choice } => {
                events.extend(self.board.craft_with_phoenix_ashes(
                    hero_id,
                    choice,
                    &mut self.turn,
                    &mut *self.dice,
                ));
            }
            crate::game::Action::PickUp => {
                // Con el oro de la mina, G lo suelta (y desaparece).
                if let Some(event) = self.board.drop_mine_gold(hero_id) {
                    events.push(event);
                } else {
                    events.extend(self.board.pick_up(hero_id, &mut self.turn));
                }
            }
            crate::game::Action::UseHolyWater { target } => {
                events.extend(self.board.use_holy_water(hero_id, target, &mut self.turn));
            }
            crate::game::Action::ToggleDisguise => {
                events.extend(self.board.toggle_disguise());
            }
            crate::game::Action::SearchTreasure => {
                let (search_events, pending) = self.board.search_treasure_deferred(
                    hero_id,
                    &mut self.turn,
                    &mut *self.dice,
                    &mut self.deck,
                );
                events.extend(search_events);
                if let Some(card) = pending {
                    self.pending_treasure = Some(PendingTreasure {
                        hero: hero_id,
                        card,
                    });
                }
            }
            crate::game::Action::ResolveCard => {
                if let Some(pending) = self.pending_treasure.take() {
                    events.extend(self.board.resolve_treasure_card(
                        pending.hero,
                        pending.card,
                        &mut self.turn,
                        &mut *self.dice,
                        &mut self.deck,
                    ));
                } else if self.pending_cast.is_none() && self.board.pending_enemy_spell.is_none() {
                    events.push(Event::Info("No hay ninguna carta pendiente.".into()));
                }
            }
            crate::game::Action::SearchSecretDoors => {
                events.extend(self.board.search_secret_doors(hero_id, &mut self.turn));
            }
            crate::game::Action::SearchTraps => {
                events.extend(self.board.search_traps(hero_id, &mut self.turn));
            }
            crate::game::Action::RollMove { faces } => {
                if let Some(dice_count) = self.turn.pending_move.take() {
                    // Caras válidas de la bandeja del jugador; si no, las tira el motor.
                    let acted = self.turn.action_taken;
                    let primary = self.turn.primary_taken;
                    let searched = self.turn.search_taken;
                    let allow_split = self.turn.allow_split_move;
                    // Pasos ya dados con el mínimo gratis: la tirada es el
                    // total del turno, así que se descuentan de lo que queda.
                    let used = self
                        .turn
                        .movement_total
                        .saturating_sub(self.turn.movement_remaining);
                    let bonus = self
                        .board
                        .entity_mut(hero_id)
                        .map(|e| e.consume_movement_bonus())
                        .unwrap_or(0);
                    let (turn, move_faces, rolled_faces) = if !faces.is_empty()
                        && faces.len() <= 8
                        && faces.iter().all(|&d| (1..=6).contains(&d))
                    {
                        let total: u8 = faces.iter().sum::<u8>().saturating_add(bonus);
                        (
                            HeroTurnState {
                                movement_total: total,
                                movement_remaining: total.saturating_sub(used),
                                moved: used > 0,
                                action_taken: acted,
                                primary_taken: primary,
                                search_taken: searched,
                                turn_over: false,
                                must_leave: false,
                                door_crossed: false,
                                allow_split_move: allow_split,
                                pending_move: None,
                            },
                            Vec::new(),
                            faces.clone(),
                        )
                    } else {
                        let (mut turn, move_faces) =
                            HeroTurnState::begin_with_faces(&mut *self.dice, dice_count);
                        turn.movement_total = turn.movement_total.saturating_add(bonus);
                        turn.action_taken = acted;
                        turn.primary_taken = primary;
                        turn.search_taken = searched;
                        turn.allow_split_move = allow_split;
                        turn.movement_remaining = turn.movement_total.saturating_sub(used);
                        turn.moved = used > 0;
                        let rolled = move_faces.clone();
                        (turn, move_faces, rolled)
                    };
                    self.turn = turn;
                    // Desaparecer: con 9-12 en los Dados Rojos de Movimiento
                    // el efecto termina; con 8 o menos sigue invisible.
                    let roll_sum: u8 = if !rolled_faces.is_empty() {
                        rolled_faces.iter().sum()
                    } else if !move_faces.is_empty() {
                        move_faces.iter().sum()
                    } else {
                        self.turn.movement_total
                    };
                    let vanished_ended = self.board.entity_mut(hero_id).is_some_and(|e| {
                        if e.vanish_active && roll_sum > 8 {
                            e.vanish_active = false;
                            e.fog = false;
                            true
                        } else {
                            false
                        }
                    });
                    if vanished_ended {
                        let hero_name = self
                            .board
                            .entity(hero_id)
                            .map(|e| e.name().to_string())
                            .unwrap_or_default();
                        events.push(Event::Info(format!(
                            "Desaparecer termina: {hero_name} obtiene {roll_sum} en los Dados Rojos de Movimiento (9-12)."
                        )));
                    }
                    if rolled_faces.len() == 3
                        && rolled_faces[0] == rolled_faces[1]
                        && rolled_faces[1] == rolled_faces[2]
                        && self.board.entity(hero_id).is_some_and(|e| {
                            e.is_elf() && e.artifacts.iter().any(|a| a == "botas_elficas")
                        })
                    {
                        if let Some(entity) = self.board.entity_mut(hero_id) {
                            entity.artifacts.retain(|a| a != "botas_elficas");
                        }
                        let hero_name = self
                            .board
                            .entity(hero_id)
                            .map(|e| e.name().to_string())
                            .unwrap_or_default();
                        events.push(Event::Info(format!(
                            "¡{hero_name} saca tres números idénticos ({},{},{}): las Botas Élficas quedan inutilizadas!",
                            rolled_faces[0], rolled_faces[1], rolled_faces[2]
                        )));
                    }
                    if let Some(entity) = self.board.entity(hero_id) {
                        events.push(Event::TurnStarted {
                            hero: hero_id,
                            name: entity.name().to_string(),
                            movement: self.turn.movement_total,
                            move_faces,
                        });
                    }
                } else {
                    events.push(Event::Info("Ya tienes movimiento este turno.".into()));
                }
            }
            crate::game::Action::AdjustMove { delta } => {
                if let Some(n) = self.turn.pending_move {
                    let next = (n as i16 + delta as i16).clamp(1, 8) as u8;
                    self.turn.pending_move = Some(next);
                    if !self.turn.moved {
                        self.turn.movement_total = next;
                        self.turn.movement_remaining = next;
                    }
                    events.push(Event::Info(format!("Movimiento: {next} dados.")));
                } else {
                    events.push(Event::Info(
                        "No hay movimiento pendiente de ajustar.".into(),
                    ));
                }
            }
            crate::game::Action::TakeEight => {
                // Los 8 sin tirar solo valen sin enemigos descubiertos y con
                // tirada estándar (2 dados); si no, hay que tirar.
                let ok =
                    matches!(self.turn.pending_move, Some(2)) && !self.board.has_visible_enemies();
                if ok {
                    self.turn.pending_move = None;
                    let total = self
                        .board
                        .entity_mut(hero_id)
                        .map(|e| 8u8.saturating_add(e.consume_movement_bonus()))
                        .unwrap_or(8);
                    self.turn.movement_total = total;
                    self.turn.movement_remaining = total;
                    if let Some(entity) = self.board.entity(hero_id) {
                        events.push(Event::TurnStarted {
                            hero: hero_id,
                            name: entity.name().to_string(),
                            movement: total,
                            move_faces: Vec::new(),
                        });
                    }
                } else if self.turn.pending_move.is_some() {
                    events.push(Event::Info(
                        "Con enemigos a la vista hay que tirar los dados (M).".into(),
                    ));
                } else {
                    events.push(Event::Info("Ya tienes movimiento este turno.".into()));
                }
            }
            crate::game::Action::Disarm(dir) => {
                events.extend(
                    self.board
                        .disarm(hero_id, dir, &mut self.turn, &mut *self.dice),
                );
            }
            crate::game::Action::BreakFree => {
                events.extend(self.board.break_free(hero_id, &mut self.turn));
            }
            crate::game::Action::CutVines(dir) => {
                events.extend(
                    self.board
                        .cut_vines(hero_id, dir, &mut self.turn, &mut *self.dice),
                );
            }
            crate::game::Action::DrinkPool => {
                events.extend(
                    self.board
                        .drink_pool(hero_id, &mut self.turn, &mut *self.dice),
                );
            }
            crate::game::Action::SearchTreasurePool => {
                events.extend(self.board.search_treasure_pool(hero_id, &mut self.turn));
            }
            crate::game::Action::UseObjective => {
                events.extend(self.board.use_objective(hero_id, &mut self.turn));
            }
            crate::game::Action::Interact { x, y } => {
                events.extend(self.board.use_cell(hero_id, x, y, &mut self.turn));
            }
            crate::game::Action::UseSalts { target } => {
                events.extend(
                    self.board
                        .use_smelling_salts(hero_id, target, &mut self.turn),
                );
            }
            crate::game::Action::ChooseRewardPotion { .. } => {
                events.push(Event::Info(
                    "Las pociones de premio solo se eligen al terminar la campaña.".into(),
                ));
            }
        }

        // Si el héroe está en una trampilla y una acción ha revelado
        // monstruos, su mínimo gratis de movimiento debe quedar disponible
        // (igual que al inicio de turno con enemigos a la vista) para poder
        // intentar trepar sin pasar antes por la tirada de movimiento.
        if let Some(hero_id) = self.active_hero
            && self.phase == Phase::HeroTurn
            && !self.turn.turn_over
            && self.board.entity(hero_id).is_some_and(|e| e.in_trapdoor)
            && self.turn.pending_move.is_some()
            && self.turn.movement_remaining == 0
            && !self.turn.moved
            && self.board.has_visible_enemies()
        {
            self.take_pending_move(hero_id, &mut events);
        }

        if let Some(hero_id) = self.active_hero {
            self.board.check_npc_rescues(hero_id, &mut events);
        }
        let sacrificed: Vec<String> = self
            .board
            .entities
            .iter()
            .filter(|e| e.is_hero() && e.sacrificed)
            .map(|e| e.identity.class.clone())
            .collect();
        for class in sacrificed {
            if !self
                .lost_heroes
                .iter()
                .any(|c| c.eq_ignore_ascii_case(&class))
            {
                self.lost_heroes.push(class);
            }
        }
        self.process_movement_effects(&mut events);
        events.extend(self.board.remove_dead(&mut *self.dice));
        self.process_room_effects(&mut events);
        if let Some(hero_id) = self.active_hero {
            self.board.refresh_los_potion_effects(hero_id);
        }
        self.check_end(&mut events);
        if !self.is_finished()
            && self.phase == Phase::HeroTurn
            && self.turn.turn_over
            && self.board.no_end_turn_at(hero_id)
            && self.board.entity(hero_id).is_some_and(|e| e.is_alive())
        {
            self.turn.turn_over = false;
            events.push(Event::Blocked {
                hero: hero_id,
                name: self
                    .board
                    .entity(hero_id)
                    .map(|e| e.name().to_string())
                    .unwrap_or_default(),
                reason: "No puedes terminar el turno sobre el estanque o la fogata: muévete a una casilla adyacente.".into(),
            });
        }
        // Si el Héroe aún lleva pociones, su turno queda abierto tras gastar
        // las acciones para que pueda beberlas en cualquier momento antes de
        // pulsar Fin (o beber la última, que cierra el turno).
        let keeping_turn_for_potion = self.turn.turn_over
            && !explicit_end_turn
            && self.active_hero.is_some_and(|id| {
                self.board
                    .entity(id)
                    .is_some_and(|e| e.is_alive() && !e.potions.is_empty())
            });
        if !self.is_finished()
            && self.phase == Phase::HeroTurn
            && self.turn.turn_over
            && self.pending_treasure.is_none()
            && self.pending_cast.is_none()
            && !keeping_turn_for_potion
            && !self.board.has_pending_effect()
        {
            self.finish_hero_turn(&mut events);
        }
        self.commit(events);
        self.events.clone()
    }

    /// Resuelve el movimiento pendiente al empezar a andar sin tirar:
    /// - Sin enemigos descubiertos y tirada estándar (2 dados): 8 casillas.
    /// - En otro caso se conserva el mínimo gratis ya inicializado (1 por
    ///   dado); el jugador podrá tirar M cuando intente pasar de ahí.
    fn take_pending_move(&mut self, hero_id: EntityId, events: &mut Vec<Event>) {
        let Some(n) = self.turn.pending_move else {
            return;
        };
        if n == 2 && !self.board.has_visible_enemies() {
            self.turn.pending_move = None;
            let total = self
                .board
                .entity_mut(hero_id)
                .map(|e| 8u8.saturating_add(e.consume_movement_bonus()))
                .unwrap_or(8);
            self.turn.movement_total = total;
            self.turn.movement_remaining = total;
            if let Some(entity) = self.board.entity(hero_id) {
                events.push(Event::TurnStarted {
                    hero: hero_id,
                    name: entity.name().to_string(),
                    movement: total,
                    move_faces: Vec::new(),
                });
            }
        } else if self.turn.movement_remaining == 0 && !self.turn.moved {
            // Aún no se ha gastado movimiento: garantiza el mínimo gratis (1
            // casilla por dado) aunque haya cambiado la visibilidad de
            // monstruos desde el inicio del turno (p. ej. al abrir una puerta
            // o revelar una sala). Sin esto el héroe no podía ni empezar a
            // moverse ni intentar trepar de una trampilla.
            self.turn.movement_total = n;
            self.turn.movement_remaining = n;
        }
    }

    /// Dispara los efectos de misión ligados al movimiento: `pisar_casilla`
    /// al llegar a una casilla concreta (incluidos teletransportes) y
    /// `cerca_casilla` al entrar en su radio por primera vez desde fuera.
    fn process_movement_effects(&mut self, events: &mut Vec<Event>) {
        let transitions: Vec<(EntityId, Position, Position)> = events
            .iter()
            .filter_map(|event| match event {
                Event::Moved { hero, from, to, .. } | Event::Teleported { hero, from, to, .. } => {
                    Some((*hero, *from, *to))
                }
                _ => None,
            })
            .collect();
        for (hero, from, to) in transitions {
            if from == to {
                continue;
            }
            let room = self.board.map.room_id_at(to.x, to.y);
            let context = EffectContext {
                hero: Some(hero),
                room: (room > 0).then_some(room),
                from: Some(from),
                to: Some(to),
                ..Default::default()
            };
            let mut triggered = self.board.fire_effects(EffectTrigger::StepCell, context);
            triggered.extend(self.board.fire_effects(EffectTrigger::NearCell, context));
            events.extend(triggered);
        }
    }

    /// Delthrak: si un Héroe termina un paso adyacente a un monstruo con
    /// Raíces Apresadoras (sin muro/puerta cerrada entre ambos), su
    /// movimiento termina de inmediato (puede seguir actuando).
    fn apply_grasping_roots(&mut self, hero: EntityId, events: &mut Vec<Event>) {
        let Some(hero_pos) = self.board.position_of(hero) else {
            return;
        };
        let rooted = self.board.entities.iter().any(|enemy| {
            if !(enemy.is_enemy() && enemy.is_alive() && enemy.abilities.grasping_roots) {
                return false;
            }
            let ep = enemy.position;
            let dx = (ep.x - hero_pos.x).abs();
            let dy = (ep.y - hero_pos.y).abs();
            if dx.max(dy) > 1 || (dx == 0 && dy == 0) {
                return false;
            }
            if dx == 1 && dy == 0 {
                !self
                    .board
                    .map
                    .edge_blocked(hero_pos.x, hero_pos.y, ep.x, ep.y)
            } else {
                self.board.line_of_sight(hero_pos, ep)
            }
        });
        if rooted && self.turn.movement_remaining > 0 {
            self.turn.movement_remaining = 0;
            self.turn.pending_move = None;
            if self.turn.action_taken {
                self.turn.turn_over = true;
            }
            let name = self
                .board
                .entity(hero)
                .map(|e| e.name().to_string())
                .unwrap_or_default();
            events.push(Event::Info(format!(
                "Las raíces apresadoras detienen el movimiento de {name}."
            )));
        }
    }

    fn finish_hero_turn(&mut self, events: &mut Vec<Event>) {
        if let Some(id) = self.active_hero {
            // Regresión: se cancelan todos los resultados del primer turno
            // del Héroe y se le deja jugar de nuevo su turno completo.
            let regression = self.board.entity(id).is_some_and(|e| e.regression_pending);
            if regression {
                let name = self
                    .board
                    .entity(id)
                    .map(|e| e.name().to_string())
                    .unwrap_or_default();
                if let Some(snapshot) = self.turn_snapshot.take() {
                    self.board = snapshot.board;
                    self.deck = snapshot.deck;
                    self.dungeon = snapshot.dungeon;
                    self.stats = snapshot.stats;
                }
                if let Some(entity) = self.board.entity_mut(id) {
                    entity.time_stop = false;
                    entity.regression_pending = false;
                    // Si el propio Héroe lanzó Regresión, el snapshot la
                    // dejó sin usar; se marca como usada para no repetirla.
                    if let Some(idx) = entity.spells.iter().position(|sp| {
                        sp.effect == crate::entity::shared::spell::SpellEffect::Regression
                    }) && entity.spell_used.get(idx).copied() == Some(false)
                    {
                        entity.spell_used[idx] = true;
                    }
                }
                events.push(Event::TurnEnded { hero: id, name });
                self.active_hero = None;
                // No avanza hero_cursor: repite el mismo Héroe.
                if !self.is_finished() && self.phase == Phase::HeroTurn {
                    self.start_hero_turn(id, events);
                }
                return;
            }
            // Detener el Tiempo: el héroe repite turno (consume la marca).
            if self
                .board
                .entity(id)
                .is_some_and(|e| e.time_stop && e.is_alive())
            {
                if let Some(entity) = self.board.entity_mut(id) {
                    entity.time_stop = false;
                    entity.regression_pending = false;
                }
                if let Some(entity) = self.board.entity(id) {
                    events.push(Event::TurnEnded {
                        hero: id,
                        name: entity.name().to_string(),
                    });
                }
                self.active_hero = None;
                // No avanza hero_cursor: repite el mismo héroe.
                if !self.is_finished() && self.phase == Phase::HeroTurn {
                    self.start_hero_turn(id, events);
                }
                return;
            }
            // No se puede terminar compartiendo casilla si aún puede apartarse
            // a una libre (el paso de recuperación no gasta movimiento).
            if self.board.can_recover_from_sharing(id) {
                events.push(Event::Blocked {
                    hero: id,
                    name: self
                        .board
                        .entity(id)
                        .map(|e| e.name().to_string())
                        .unwrap_or_default(),
                    reason: "No puedes terminar compartiendo casilla: apártate a una libre (vale aunque no te quede movimiento).".into(),
                });
                return;
            }
            // Parálisis Mental: al final de cada turno congelado el Héroe tira
            // dados de Combate iguales a su Mente y rompe con 3+ calaveras.
            if self
                .board
                .entity(id)
                .is_some_and(|e| e.is_alive() && e.mind_lock_break_pending)
            {
                let remaining = self.board.entity(id).map(|e| e.stunned_turns).unwrap_or(0);
                let broke = remaining > 0 && self.board.mind_lock_break(id, &mut *self.dice);
                let name = self
                    .board
                    .entity(id)
                    .map(|e| e.name().to_string())
                    .unwrap_or_default();
                if let Some(entity) = self.board.entity_mut(id) {
                    entity.mind_lock_break_pending = false;
                    if broke || remaining == 0 {
                        if broke {
                            entity.stunned_turns = 0;
                        }
                        entity.mind_locked_by = None;
                    }
                }
                if broke {
                    events.push(Event::Info(format!(
                        "¡{name} rompe la Parálisis Mental con 3 o más calaveras; el hechizo concluye!"
                    )));
                }
            }
            // Consume el Manto de las Sombras si el héroe se movió tras usarlo.
            let moved_this_turn = self.turn.moved;
            if moved_this_turn
                && let Some(entity) = self.board.entity_mut(id)
                && entity.shadow_walk
                && entity.shadow_walk_ready
            {
                entity.shadow_walk = false;
                entity.shadow_walk_ready = false;
                entity.fog = false;
                entity.phase_walls = false;
            }
            if moved_this_turn && let Some(entity) = self.board.entity_mut(id) {
                if !entity.vanish_active {
                    entity.fog = false;
                }
                if !entity.shadow_walk {
                    entity.phase_walls = false;
                }
            }
            // Retira la Ficha de Abrojos si el héroe termina su turno sobre ella.
            if let Some(event) = self.board.remove_abrojos_under(id) {
                events.push(event);
            }
            if let Some(entity) = self.board.entity(id) {
                events.push(Event::TurnEnded {
                    hero: id,
                    name: entity.name().to_string(),
                });
            }
            // Delthrak: Engendros adheridos a la carta del Héroe.
            let spawnling_damage = self.board.entity(id).map(|e| e.spawnlings).unwrap_or(0);
            if spawnling_damage > 0 && self.board.entity(id).is_some_and(|e| e.is_alive()) {
                let name = self
                    .board
                    .entity(id)
                    .map(|e| e.name().to_string())
                    .unwrap_or_default();
                if let Some(entity) = self.board.entity_mut(id) {
                    entity.take_damage(spawnling_damage);
                }
                events.push(Event::HazardDrawn {
                    hero: id,
                    name,
                    hazard: "Engendros adheridos".into(),
                    damage: spawnling_damage,
                    card: None,
                });
                events.extend(self.board.remove_dead(&mut *self.dice));
                let mission_before = self.mission_index;
                self.check_end(events);
                if self.is_finished() || self.mission_index != mission_before {
                    return;
                }
            }
            // Delthrak: Estatua maldita (M4): al terminar el turno en su sala.
            events.extend(self.board.end_turn_hazards(id, &mut *self.dice));
            if !self.board.entity(id).is_some_and(|e| e.is_alive()) {
                events.extend(self.board.remove_dead(&mut *self.dice));
                let mission_before = self.mission_index;
                self.check_end(events);
                if self.is_finished() || self.mission_index != mission_before {
                    return;
                }
            }
            if let Some(entity) = self.board.entity_mut(id)
                && entity.is_alive()
            {
                entity.poisoned = false;
            }
            // Delthrak: Trampa de Silencio de Tejemuerte al acabar el turno.
            events.extend(self.board.silencing_snare(id, &mut *self.dice));
            // Si el Héroe murió durante el fin de turno, los efectos
            // `fin_turno` se disparan sin contexto de Héroe.
            let turn_hero = self
                .board
                .entity(id)
                .is_some_and(|e| e.is_alive())
                .then_some(id);
            let end_room = turn_hero.and_then(|hero_id| {
                self.board
                    .entity(hero_id)
                    .map(|e| self.board.map.room_id_at(e.position.x, e.position.y))
            });
            let end_turn_event_start = events.len();
            events.extend(self.board.fire_effects(
                EffectTrigger::EndTurn,
                EffectContext {
                    hero: turn_hero,
                    room: end_room,
                    ..Default::default()
                },
            ));
            if self.board.has_pending_effect() {
                // El efecto tiene mensaje modal: no se avanza el turno ni se
                // permite actuar a los monstruos hasta que el jugador pulse OK.
                self.active_hero = turn_hero;
                self.pending_turn_end = Some(PendingTurnEnd {
                    hero: turn_hero,
                    tail_done: false,
                });
                return;
            }
            self.finish_hero_turn_tail(turn_hero, events, end_turn_event_start);
            return;
        }
        self.advance_after_hero_turn(events);
    }

    /// Pasos posteriores a los efectos de `fin_turno` (engendros, aliados,
    /// muertes, salas reveladas) y avance al siguiente Héroe/Zargon.
    fn finish_hero_turn_tail(
        &mut self,
        turn_hero: Option<EntityId>,
        events: &mut Vec<Event>,
        room_effects_from: usize,
    ) {
        events.extend(self.board.spawn_engendros());
        // Delthrak: el aliado animal (Raptor) actúa tras su Héroe. Los
        // mercenarios contratados también, y los que recibieron la orden del
        // Cuerno de Guerra actúan justo después con movimiento extra.
        if let Some(hero_id) = turn_hero {
            events.extend(self.board.ally_followers_turn(hero_id, &mut *self.dice));
            events.extend(self.board.horn_mercenaries_turn(hero_id, &mut *self.dice));
        }
        // Los efectos de fin de turno pueden revelar salas o marcar el
        // objetivo: se resuelven antes de avanzar al siguiente Héroe.
        self.active_hero = turn_hero;
        events.extend(self.board.remove_dead(&mut *self.dice));
        self.process_room_effects_since(events, room_effects_from);
        if self.board.has_pending_effect() {
            self.pending_turn_end = Some(PendingTurnEnd {
                hero: turn_hero,
                tail_done: true,
            });
            return;
        }
        let mission_before = self.mission_index;
        self.check_end(events);
        if self.is_finished() || self.mission_index != mission_before {
            return;
        }
        self.advance_after_hero_turn(events);
    }

    fn resume_pending_turn_end(&mut self, pending: PendingTurnEnd, events: &mut Vec<Event>) {
        if pending.tail_done {
            self.process_room_effects_since(events, 0);
            if self.board.has_pending_effect() {
                self.pending_turn_end = Some(pending);
                return;
            }
            let mission_before = self.mission_index;
            self.check_end(events);
            if self.is_finished() || self.mission_index != mission_before {
                return;
            }
            self.advance_after_hero_turn(events);
        } else {
            self.finish_hero_turn_tail(pending.hero, events, 0);
        }
    }

    fn advance_after_hero_turn(&mut self, events: &mut Vec<Event>) {
        self.turn_snapshot = None;
        self.active_hero = None;
        self.hero_cursor += 1;
        if !self.is_finished() && self.phase == Phase::HeroTurn {
            self.start_or_enemy(events);
        }
    }

    pub(crate) fn start_or_enemy(&mut self, events: &mut Vec<Event>) {
        if self.board.living_heroes().is_empty() {
            self.phase = Phase::Defeat;
            events.push(Event::Defeat);
            return;
        }
        if let Some(id) = self.next_living_hero() {
            self.start_hero_turn(id, events);
            return;
        }
        self.begin_enemy_phase(events);
    }

    /// Inicia la fase de Zargon. La UI puede aplazarla para que el jugador
    /// termine de ver las tiradas de su ataque antes de que los monstruos
    /// se muevan o contraataquen.
    fn begin_enemy_phase(&mut self, events: &mut Vec<Event>) {
        if self.defer_enemy_phase {
            self.pending_enemy_phase = true;
            return;
        }
        self.run_enemy_phase(events);
    }

    /// La UI difiere la fase de Zargon hasta que no quedan dados ni modales.
    pub fn set_defer_enemy_phase(&mut self, defer: bool) {
        self.defer_enemy_phase = defer;
        self.board.defer_enemy_cards = defer;
    }

    pub fn has_pending_enemy_phase(&self) -> bool {
        self.pending_enemy_phase
    }

    /// Ejecuta la fase de Zargon aplazada y devuelve sus eventos.
    pub fn run_pending_enemy_phase(&mut self) -> Vec<Event> {
        if !self.pending_enemy_phase || self.is_finished() {
            return Vec::new();
        }
        self.pending_enemy_phase = false;
        let mut events = Vec::new();
        self.run_enemy_phase(&mut events);
        self.commit(events.clone());
        events
    }

    fn next_living_hero(&mut self) -> Option<EntityId> {
        while self.hero_cursor < self.hero_order.len() {
            let id = self.hero_order[self.hero_cursor];
            if self.board.entity(id).map(|e| e.is_alive()).unwrap_or(false) {
                return Some(id);
            }
            self.hero_cursor += 1;
        }
        None
    }

    fn start_hero_turn(&mut self, id: EntityId, events: &mut Vec<Event>) {
        self.turn_snapshot = Some(TurnSnapshot {
            board: self.board.clone(),
            deck: self.deck.clone(),
            dungeon: self.dungeon.clone(),
            stats: self.stats.clone(),
        });
        // Frenar termina si el Monstruo sale de la línea de visión del lanzador.
        self.board.expire_slows();
        self.board.refresh_sigmar_buffs();
        // Aliados animales cuyo dueño cayó siguen la misión con un Héroe vivo.
        events.extend(self.board.adopt_orphan_animal_allies());
        // Valentía se rompe sin monstruos a la vista; Imagen Doble también.
        for hero_id in self.board.living_heroes() {
            let no_los = self.board.visible_enemies(hero_id).is_empty();
            if !no_los {
                continue;
            }
            let name = self
                .board
                .entity(hero_id)
                .map(|e| e.name().to_string())
                .unwrap_or_default();
            let (broke_valour, broke_image) = self
                .board
                .entity_mut(hero_id)
                .map(|e| {
                    let v = e.valour_breaks_no_los && e.valour > 0;
                    if v {
                        e.valour = 0;
                        e.valour_breaks_no_los = false;
                    }
                    let m = e.mirror_image;
                    if m {
                        e.mirror_image = false;
                    }
                    (v, m)
                })
                .unwrap_or((false, false));
            if broke_valour {
                events.push(Event::Info(format!(
                    "Valentía se rompe: {name} no tiene Monstruos en su Línea de Visión."
                )));
            }
            if broke_image {
                events.push(Event::Info(format!(
                    "Imagen Doble se rompe: {name} no ve ningún Monstruo."
                )));
            }
        }
        // Si el lanzador murió, los hechizos mentales que mantenía terminan.
        let mind_lock_caster_dead = self
            .board
            .entity(id)
            .and_then(|e| e.mind_locked_by)
            .is_some_and(|c| !self.board.entity(c).is_some_and(|ce| ce.is_alive()));
        if mind_lock_caster_dead && let Some(entity) = self.board.entity_mut(id) {
            entity.mind_locked_by = None;
            entity.mind_lock_break_pending = false;
            entity.stunned_turns = 0;
        }
        let domination_caster_dead = self
            .board
            .entity(id)
            .filter(|e| e.dominated)
            .and_then(|e| e.dominated_by)
            .is_some_and(|c| !self.board.entity(c).is_some_and(|ce| ce.is_alive()));
        if domination_caster_dead && let Some(entity) = self.board.entity_mut(id) {
            entity.dominated = false;
            entity.dominated_by = None;
        }
        // Rupturas de control mental: 1 rojo por mente, con 6 se rompe.
        let mut skip_turn = false;
        let mut woke = false;
        if self
            .board
            .entity(id)
            .is_some_and(|e| e.sleeping || e.dominated || e.feared)
        {
            if self.board.mind_break(id, &mut *self.dice) {
                if let Some(entity) = self.board.entity_mut(id) {
                    entity.sleeping = false;
                    entity.dominated = false;
                    entity.dominated_by = None;
                    entity.feared = false;
                    woke = true;
                }
            } else {
                skip_turn = true;
            }
        }
        let _ = woke;
        // Para la regla de movimiento sin monstruos (se mira antes del
        // préstamo mutable de la entidad): solo cuentan los enemigos en
        // casillas descubiertas.
        let no_foes = !self.board.has_visible_enemies();
        let is_amazon = self.board.entity(id).is_some_and(|e| {
            e.is_hero() && crate::entity::hero::normalize_class(&e.identity.class) == "Explorer"
        });
        // Monje: si al comienzo de su turno no hay Monstruos en su Línea de
        // visión, recupera todos los Estilos Elementales agotados.
        let no_los_foes = self.board.visible_enemies(id).is_empty();
        let monk_recovers = self
            .board
            .entity(id)
            .is_some_and(|e| e.is_hero() && e.identity.class == "Monk")
            && no_los_foes;
        let water_move_bonus = self.board.entity(id).is_some_and(|e| {
            e.water_movement_bonus && self.board.is_water_at(e.position.x, e.position.y)
        });
        {
            let Some(entity) = self.board.entity_mut(id) else {
                self.hero_cursor += 1;
                self.start_or_enemy(events);
                return;
            };
            entity.start_turn_effects();
            entity.sacred_mask_active = false;
            if entity.paralysis_immune_turns > 0 {
                entity.paralysis_immune_turns -= 1;
            }
            if no_los_foes {
                entity.battle_fury = false;
                entity.frozen_skin = false;
            }
            if monk_recovers {
                entity.monk_styles_exhausted = [false; 4];
            }
            if let Some(spell_name) = entity.recover_druid_form_if_full() {
                let hero_name = entity.name().to_string();
                events.push(Event::Info(format!(
                    "{hero_name} recupera {spell_name} al volver a sus Puntos Corporales iniciales."
                )));
            }
        }
        // Reglas de agua al comenzar el turno (chimenea azul).
        events.extend(self.board.start_hero_water(id));
        // Reglas de terreno al comenzar el turno (Bóveda de Hielo, Cornisa).
        let (terrain_events, terrain_ends_turn) =
            self.board.start_hero_terrain(id, &mut *self.dice);
        events.extend(terrain_events);
        if terrain_ends_turn {
            skip_turn = true;
        }
        let Some(entity) = self.board.entity_mut(id) else {
            self.hero_cursor += 1;
            self.start_or_enemy(events);
            return;
        };
        // La Niebla y el paso de muros duran hasta el siguiente turno; el
        // Manto de las Sombras los mantiene hasta consumir su próximo movimiento.
        let dust_turn = entity.dust_next_turn;
        if entity.fog_deferred {
            entity.fog_deferred = false;
            entity.fog = true;
        }
        if entity.phase_walls_deferred {
            entity.phase_walls_deferred = false;
            entity.phase_walls = true;
        }
        if dust_turn {
            entity.dust_next_turn = false;
            entity.fog = true;
        } else if entity.shadow_walk {
            entity.fog = true;
            entity.phase_walls = true;
            entity.shadow_walk_ready = true;
        } else if entity.vanish_active {
            entity.fog = true;
        }
        entity.air_walk = false;
        let name = entity.name().to_string();
        let poisoned = entity.poisoned;
        let in_trapdoor = entity.in_trapdoor;
        // Movimiento: Coraza = 1 dado; Botas Élficas = +1 dado rojo para
        // una elfa; Velocidad/Ráfaga = doble.
        let mut dice_count: u8 = if entity.unconscious() || entity.armor_slows_movement() {
            1
        } else {
            2
        };
        if entity.is_elf()
            && !entity.unconscious()
            && entity.artifacts.iter().any(|a| a == "botas_elficas")
        {
            dice_count = dice_count.saturating_add(1);
        }
        if water_move_bonus && !entity.unconscious() {
            dice_count = dice_count.saturating_add(1);
        }
        if entity.double_move && !entity.unconscious() && !entity.armor_slows_movement() {
            entity.double_move = false;
            dice_count = dice_count.saturating_mul(2);
        }
        self.active_hero = Some(id);
        self.phase = Phase::HeroTurn;
        // El movimiento nunca se tira solo al empezar: el jugador decide
        // cuándo tirar (M / botón Mover) y puede actuar o beber antes.
        // Sin enemigos descubiertos y tirada estándar (2 dados), andar
        // equivale a aceptar los 8. En el resto de casos puede andar gratis
        // el mínimo garantizado (1 casilla por dado) antes de tirar.
        self.turn = HeroTurnState::awaiting_choice(dice_count);
        // Amazona: Danza de combate (mover antes y después de la acción).
        self.turn.allow_split_move = is_amazon;
        if !(dice_count == 2 && no_foes) {
            self.turn.movement_total = dice_count;
            self.turn.movement_remaining = dice_count;
        }
        if poisoned {
            self.turn.pending_move = None;
            self.turn.movement_total = 0;
            self.turn.movement_remaining = 0;
            events.push(Event::Info(format!(
                "{name} está paralizado por veneno: no puede moverse este turno (sí actuar)."
            )));
        }
        let mut paralyzed_turn = false;
        if entity.paralyzed_turns > 0 {
            entity.paralyzed_turns = entity.paralyzed_turns.saturating_sub(1);
            skip_turn = true;
            paralyzed_turn = true;
        }
        if entity.stunned_turns > 0 {
            entity.stunned_turns = entity.stunned_turns.saturating_sub(1);
            if entity.mind_locked_by.is_some() {
                entity.mind_lock_break_pending = true;
            }
            skip_turn = true;
        }
        if skip_turn || self.board.entity(id).is_some_and(|e| e.dominated) {
            self.turn.end_turn();
            let label = if self.board.entity(id).is_some_and(|e| e.sleeping) {
                Event::HeroAsleep { hero: id, name }
            } else if paralyzed_turn {
                Event::HeroStunned { hero: id, name }
            } else if self.board.entity(id).is_some_and(|e| e.dominated) {
                Event::Info(format!("{name} está bajo el control de Zargon."))
            } else {
                Event::HeroStunned { hero: id, name }
            };
            events.push(label);
            return;
        }
        if in_trapdoor {
            events.push(Event::Info(format!(
                "{name} está sobre una trampilla: muévete en una dirección para intentar trepar (1 Dado de Combate; con Escudo Negro sales y puedes seguir moviendo, si no tu movimiento termina)."
            )));
        } else if dice_count == 2 && no_foes {
            events.push(Event::Info(format!(
                "{name}: sin enemigos descubiertos. Muévete y serán 8, o pulsa M (ver barra superior) para tirar los dados."
            )));
        } else {
            events.push(Event::Info(format!(
                "{name}: puedes andar {dice_count} casilla(s) gratis; para mover más, pulsa M y tira los dados. También puedes actuar o beber antes."
            )));
        }
    }

    fn run_enemy_phase(&mut self, events: &mut Vec<Event>) {
        if self.is_finished() {
            return;
        }
        if self.board.living_heroes().is_empty() {
            self.phase = Phase::Defeat;
            events.push(Event::Defeat);
            return;
        }
        self.phase = Phase::EnemyTurn;
        if !self.defer_enemy_phase {
            events.extend(self.board.apply_reinforcements(&mut *self.dice));
            events.extend(
                self.board
                    .fire_effects(EffectTrigger::ZargonTurn, EffectContext::default()),
            );
            events.extend(self.board.enemy_turn(&mut *self.dice));
            if self.board.pending_enemy_spell.is_some() {
                return;
            }
            self.finish_enemy_phase(events);
            return;
        }
        // Flujo de interfaz: un monstruo por lote. Entre cada uno se animan
        // sus pasos y se resuelven sus tiradas antes de pasar al siguiente.
        if !self.board.enemy_turn_is_active() {
            events.extend(self.board.apply_reinforcements(&mut *self.dice));
            events.extend(
                self.board
                    .fire_effects(EffectTrigger::ZargonTurn, EffectContext::default()),
            );
            events.extend(self.board.begin_enemy_turn());
        }
        events.extend(self.board.step_one_enemy(&mut *self.dice));
        if self.board.pending_enemy_spell.is_some() {
            return;
        }
        if self.board.enemy_turn_is_active() {
            self.pending_enemy_phase = true;
            return;
        }
        self.finish_enemy_phase(events);
    }

    fn finish_enemy_phase(&mut self, events: &mut Vec<Event>) {
        events.extend(self.board.remove_dead(&mut *self.dice));
        events.extend(self.board.rift_spawn(&mut *self.dice));
        self.process_room_effects(events);
        for entity in self.board.entities.iter_mut() {
            entity.end_round_effects();
        }
        self.round += 1;
        self.check_end(events);
        if self.is_finished() || self.phase == Phase::Shop {
            return;
        }
        // Misión 10: la salida exige que todos los héroes estén en la
        // escalera y sacar 2 o 12 al final de la ronda.
        if self.board.map.has_teleport() && self.board.all_heroes_on_stairs() {
            let faces = vec![self.dice.d6(), self.dice.d6()];
            let total: u8 = faces.iter().sum();
            let success = total == 2 || total == 12;
            events.push(Event::ExitRoll {
                faces,
                total,
                success,
            });
            if success {
                self.mission_victory(events);
                return;
            }
        }
        // Mazo de eventos opcional: al final de la ronda, si no queda ningún
        // monstruo en el tablero, Zargon tira 1d6.
        if self.trigger_dungeon_event(events) {
            return;
        }
        self.hero_cursor = 0;
        self.start_or_enemy(events);
    }

    /// Dispara los efectos de entrada de cada sala recién revelada. Si un
    /// efecto revela otra sala, se procesa en cadena (con un límite de
    /// seguridad para evitar bucles de contenido mal escrito).
    fn process_room_effects(&mut self, events: &mut Vec<Event>) {
        self.process_room_effects_since(events, 0);
    }

    /// Como `process_room_effects`, pero solo mira los eventos añadidos desde
    /// `from` para no volver a disparar salas ya procesadas.
    fn process_room_effects_since(&mut self, events: &mut Vec<Event>, from: usize) {
        let mut pending: Vec<u32> = events
            .iter()
            .skip(from)
            .filter_map(|event| match event {
                Event::RoomRevealed { room } => Some(*room),
                _ => None,
            })
            .collect();
        let mut seen = std::collections::HashSet::new();
        let mut guard = 0;
        while !pending.is_empty() && guard < 32 {
            guard += 1;
            let mut next = Vec::new();
            for room in pending.drain(..) {
                if !seen.insert(room) {
                    continue;
                }
                let mut effect_events = self.board.fire_effects(
                    EffectTrigger::EnterRoom,
                    EffectContext {
                        hero: self.active_hero,
                        room: Some(room),
                        ..Default::default()
                    },
                );
                for event in &effect_events {
                    if let Event::RoomRevealed { room } = event {
                        next.push(*room);
                    }
                }
                events.append(&mut effect_events);
            }
            pending = next;
        }
    }

    pub(crate) fn check_end(&mut self, events: &mut Vec<Event>) {
        if self.board.living_heroes().is_empty() {
            // Delthrak M16: un Héroe puede sacrificarse entrando en la fisura
            // con ambas reliquias; la misión se gana aunque sea el último.
            if self.board.objective_met && self.board.map.rift.is_some() {
                self.mission_victory(events);
                return;
            }
            if self.phase != Phase::Defeat {
                self.phase = Phase::Defeat;
                events.push(Event::Defeat);
            }
            return;
        }
        if let Some(event) = self.board.check_objective() {
            match event {
                Event::Victory => self.mission_victory(events),
                Event::ObjectiveMet => {
                    events.push(Event::ObjectiveMet);
                }
                other => events.push(other),
            }
        }
    }

    /// Cierra la misión con victoria (y pasa a la tienda o a la campaña).
    fn mission_victory(&mut self, events: &mut Vec<Event>) {
        // Idempotencia: si ya se cerró la campaña no se repiten recompensas.
        if self.phase == Phase::Victory {
            return;
        }
        let current = self
            .missions
            .get(self.mission_index)
            .cloned()
            .unwrap_or_default();
        if !self.completed_missions.contains(&current) {
            self.completed_missions.push(current.clone());
        }
        self.record_mercenary_survivors();
        let options = self.next_mission_options();
        if options.is_empty() {
            // Última misión del camino: campaña ganada.
            self.phase = Phase::Victory;
            events.push(Event::Victory);
            if Self::delthrak_mission_number(&current) == Some(16) {
                // Conclusión C: 1.400 oro para el grupo.
                if let Some(hero) = self.board.living_heroes().first().copied()
                    && let Some(entity) = self.board.entity_mut(hero)
                {
                    entity.gold += 1400;
                }
                events.push(Event::Info(
                    "Conclusión C: los Enanos recompensan al grupo con 1.400 monedas de oro."
                        .into(),
                ));
                // Cinturón del Poder para un héroe que aún no lo tenga y
                // pueda llevarlo según las restricciones de clase/equipo.
                let living = self.board.living_heroes();
                let holder = living.iter().copied().find(|id| {
                    self.board.entity(*id).is_some_and(|e| {
                        !e.has_armor_piece("girdle")
                            && crate::game::shop::armor_deny_reason(e, "girdle").is_none()
                    })
                });
                if let Some(id) = holder
                    && let Some(entity) = self.board.entity_mut(id)
                {
                    entity.armor_items.push("girdle".to_string());
                    entity.apply_item_body_bonus("girdle", true);
                    let name = entity.name().to_string();
                    events.push(Event::ArmorFound {
                        hero: id,
                        name,
                        armor: "Cinturón del Poder".into(),
                    });
                }
                // Cada héroe vivo elige una poción de la tienda del alquimista.
                if !living.is_empty() {
                    self.pending_reward_potions = living;
                    events.push(Event::Info(
                        "Conclusión C: cada Héroe elige una poción de la tienda del alquimista."
                            .into(),
                    ));
                }
            } else if Self::delthrak_mission_number(&current) == Some(12) {
                if let Some(hero) = self.board.living_heroes().first().copied()
                    && let Some(entity) = self.board.entity_mut(hero)
                {
                    entity.gold += 1200;
                }
                events.push(Event::Info(
                    "Conclusión A: los Héroes reciben 1.200 monedas de oro.".into(),
                ));
            } else if Self::delthrak_mission_number(&current) == Some(14) {
                if let Some(hero) = self.board.living_heroes().first().copied()
                    && let Some(entity) = self.board.entity_mut(hero)
                {
                    entity.gold += 800;
                }
                events.push(Event::Info(
                    "Conclusión B: los Enanos recompensan al grupo con 800 monedas de oro.".into(),
                ));
            }
            return;
        }
        if options.len() == 1 && Self::is_no_restore_transition(&current, &options[0].path) {
            // Delthrak: sin tienda y sin restauración entre 11→12, 13→14 y 15→16.
            events.push(Event::Victory);
            events.push(Event::Info(
                "¡Misión completada! No hay tienda ni restauración antes de la siguiente misión."
                    .into(),
            ));
            let option = options[0].clone();
            let next_index = self
                .missions
                .iter()
                .position(|p| p == &option.path)
                .or_else(|| {
                    Self::delthrak_mission_number(&option.path)
                        .map(|n| (n as usize).saturating_sub(1))
                })
                .unwrap_or(self.mission_index + 1);
            match self.enter_mission(&option.path, false, next_index) {
                Ok(new_events) => events.extend(new_events),
                Err(err) => events.push(Event::Info(format!("No se pudo avanzar: {err}"))),
            }
            return;
        }
        if self.board.map.no_shop {
            // [NO_SHOP]: se pasa directamente a la siguiente misión.
            events.push(Event::Victory);
            events.push(Event::Info(
                "¡Misión completada! Esta misión no permite comprar: pasáis directamente a la siguiente.".into(),
            ));
            let option = options[0].clone();
            let next_index = self
                .missions
                .iter()
                .position(|p| p == &option.path)
                .unwrap_or(self.mission_index + 1);
            match self.enter_mission(&option.path, true, next_index) {
                Ok(new_events) => events.extend(new_events),
                Err(err) => events.push(Event::Info(format!("No se pudo avanzar: {err}"))),
            }
            self.suppress_stats_once = true;
            return;
        }
        self.phase = Phase::Shop;
        self.active_hero = None;
        self.shop_hero = self.board.living_heroes().first().copied();
        events.push(Event::Victory);
        events.push(Event::Info(
            "¡Misión completada! Hora de visitar la Armería.".into(),
        ));
        if let Some(event) = self.board.confiscate_mine_gold() {
            events.push(event);
        }
    }

    fn record_mercenary_survivors(&mut self) {
        self.mercenary_survivors.clear();
        let mut survivors = Vec::new();
        for entity in self
            .board
            .entities
            .iter()
            .filter(|e| e.is_mercenary() && e.is_alive())
        {
            let Some(card_id) = entity.merc_card_id.clone() else {
                continue;
            };
            let Some(owner_class) = entity
                .owned_by
                .and_then(|owner| self.board.entity(owner))
                .filter(|owner| owner.is_hero())
                .map(|owner| owner.identity.class.clone())
            else {
                continue;
            };
            survivors.push(MercenaryContract {
                card_id,
                owner_class,
            });
        }
        self.mercenary_survivors = survivors;
    }

    /// Ofertas de mercenarios disponibles en la tienda para un Héroe según
    /// el pool de cartas de la campaña. El Cuerno de Guerra de Mando permite
    /// renovar al mismo mercenario superviviente y Héroe por la mitad.
    pub fn mercenary_offers_for(&self, hero: EntityId) -> Vec<MercenaryOffer> {
        let Some(hero_entity) = self.board.entity(hero) else {
            return Vec::new();
        };
        if !hero_entity.is_hero() || !hero_entity.is_alive() {
            return Vec::new();
        }
        let hero_class = hero_entity.identity.class.clone();
        let has_horn = hero_entity
            .artifacts
            .iter()
            .any(|a| a.eq_ignore_ascii_case("cuerno_guerra"));
        let mut offers = Vec::new();
        for spec in mercenary::MERCENARIES {
            if !self.card_pool.contains_id(spec.card_id) {
                continue;
            }
            let survivor = self.mercenary_survivors.iter().any(|contract| {
                contract.card_id.eq_ignore_ascii_case(spec.card_id)
                    && contract.owner_class.eq_ignore_ascii_case(&hero_class)
            });
            let discount = survivor && has_horn;
            let price = if discount { spec.price / 2 } else { spec.price };
            let hired = self
                .hired_mercenaries
                .iter()
                .any(|contract| contract.card_id.eq_ignore_ascii_case(spec.card_id));
            offers.push(MercenaryOffer {
                card_id: spec.card_id.to_string(),
                name: spec.name.to_string(),
                description: spec.description.to_string(),
                base_price: spec.price,
                price,
                hired,
                discount,
                survivor,
            });
        }
        offers
    }

    /// Contrata un mercenario para el Héroe indicado en la tienda entre
    /// misiones. Cobra del oro común del grupo.
    pub fn hire_mercenary(&mut self, hero: EntityId, card_id: &str) -> Vec<Event> {
        let mut events = Vec::new();
        if self.phase != Phase::Shop {
            events.push(Event::Info(
                "Los mercenarios solo se contratan entre misiones.".into(),
            ));
            return events;
        }
        let Some(offer) = self
            .mercenary_offers_for(hero)
            .into_iter()
            .find(|offer| offer.card_id.eq_ignore_ascii_case(card_id))
        else {
            events.push(Event::Info(
                "Ese mercenario no está disponible en esta campaña.".into(),
            ));
            return events;
        };
        if offer.hired {
            events.push(Event::Info(format!(
                "{} ya está contratado para la próxima misión.",
                offer.name
            )));
            return events;
        }
        if self.group_gold() < offer.price {
            events.push(Event::Info(format!(
                "El grupo solo tiene {} de oro; {} cuesta {}.",
                self.group_gold(),
                offer.name,
                offer.price
            )));
            return events;
        }
        let hero_name = self
            .board
            .entity(hero)
            .map(|entity| entity.name().to_string())
            .unwrap_or_else(|| "El Héroe".into());
        // Reúne el oro igual que en las compras de tienda.
        let mut missing = offer
            .price
            .saturating_sub(self.board.entity(hero).map(|e| e.gold).unwrap_or(0));
        if missing > 0 {
            let others: Vec<EntityId> = self
                .board
                .living_heroes()
                .into_iter()
                .filter(|id| *id != hero)
                .collect();
            for id in others {
                if missing == 0 {
                    break;
                }
                let taken = self
                    .board
                    .entity(id)
                    .map(|e| e.gold.min(missing))
                    .unwrap_or(0);
                if taken > 0 {
                    if let Some(entity) = self.board.entity_mut(id) {
                        entity.gold -= taken;
                    }
                    if let Some(entity) = self.board.entity_mut(hero) {
                        entity.gold += taken;
                    }
                    missing -= taken;
                }
            }
        }
        if let Some(entity) = self.board.entity_mut(hero) {
            entity.gold = entity.gold.saturating_sub(offer.price);
        }
        let owner_class = self
            .board
            .entity(hero)
            .map(|e| e.identity.class.clone())
            .unwrap_or_else(|| "Hero".into());
        self.hired_mercenaries.push(MercenaryContract {
            card_id: offer.card_id.clone(),
            owner_class,
        });
        events.push(Event::ShopBought {
            hero,
            name: hero_name,
            item: format!("Mercenario: {}", offer.name),
            price: offer.price,
        });
        events
    }

    fn mercenary_spawn_spot(&self, owner: EntityId) -> Option<crate::entity::Position> {
        if let Some(pos) = self.board.free_adjacent_to(owner) {
            return Some(pos);
        }
        let origin = self.board.position_of(owner)?;
        let room = self.board.map.room_id_at(origin.x, origin.y);
        for radius in 1i32..=6 {
            for dy in -radius..=radius {
                for dx in -radius..=radius {
                    if dx.abs().max(dy.abs()) != radius {
                        continue;
                    }
                    let pos = origin.offset(dx, dy);
                    if self.board.map.in_bounds(pos.x, pos.y)
                        && self.board.map.room_id_at(pos.x, pos.y) == room
                        && self.board.map.is_walkable(pos.x, pos.y)
                        && self.board.blocking_furniture_at(pos.x, pos.y).is_none()
                        && self.board.entity_at(pos.x, pos.y).is_none()
                    {
                        return Some(pos);
                    }
                }
            }
        }
        None
    }

    fn deploy_hired_mercenaries(&mut self) -> Vec<Event> {
        let hires = std::mem::take(&mut self.hired_mercenaries);
        self.mercenary_survivors.clear();
        let mut events = Vec::new();
        for contract in hires {
            let Some(spec) = mercenary::spec_by_card_id(&contract.card_id) else {
                continue;
            };
            if self
                .board
                .entities
                .iter()
                .any(|e| e.is_mercenary() && e.merc_card_id.as_deref() == Some(spec.card_id))
            {
                continue;
            }
            let Some(owner) = self
                .board
                .entities
                .iter()
                .find(|e| {
                    e.is_hero()
                        && e.is_alive()
                        && e.identity.class.eq_ignore_ascii_case(&contract.owner_class)
                })
                .map(|e| e.id)
            else {
                events.push(Event::Info(format!(
                    "{} no puede unirse: su Héroe no está disponible.",
                    spec.name
                )));
                continue;
            };
            let Some(pos) = self.mercenary_spawn_spot(owner) else {
                events.push(Event::Info(format!(
                    "No hay casilla libre junto a su Héroe para {}.",
                    spec.name
                )));
                continue;
            };
            let owner_name = self
                .board
                .entity(owner)
                .map(|e| e.name().to_string())
                .unwrap_or_default();
            let room = self.board.map.room_id_at(pos.x, pos.y);
            if let Some(merc) = mercenary::new_mercenary(&contract.card_id, owner, pos, room) {
                self.board.add_entity(merc);
                events.push(Event::Info(format!(
                    "{} se une al grupo de {} en ({},{}).",
                    spec.name, owner_name, pos.x, pos.y
                )));
            }
        }
        events
    }

    /// Entrega la poción elegida al siguiente Héroe pendiente de la
    /// Conclusión C (Delthrak M16).
    pub fn choose_reward_potion(&mut self, potion_name: &str) -> Vec<Event> {
        let mut events = Vec::new();
        if self.phase != Phase::Victory {
            events.push(Event::Info(
                "Las pociones de premio solo se eligen al terminar la campaña.".into(),
            ));
            return events;
        }
        // Descartar héroes que ya no estén vivos.
        while let Some(first) = self.pending_reward_potions.first().copied() {
            if self
                .board
                .entity(first)
                .is_some_and(|e| e.is_alive() && e.is_hero())
            {
                break;
            }
            self.pending_reward_potions.remove(0);
        }
        let Some(hero) = self.pending_reward_potions.first().copied() else {
            events.push(Event::Info(
                "No queda ninguna poción de premio por elegir.".into(),
            ));
            return events;
        };
        let delthrak = self.uses_delthrak_potions();
        let choices = self.reward_potion_choices_for();
        let asked = potion_name.trim();
        let legacy_delthrak_alias = matches!(
            asked.to_lowercase().as_str(),
            "pocion de curacion (delthrak)" | "poción de curación (delthrak)"
        );
        let Some(potion) = choices
            .iter()
            .find(|p| p.name.eq_ignore_ascii_case(asked))
            .cloned()
            .or_else(|| {
                if delthrak && legacy_delthrak_alias {
                    choices
                        .iter()
                        .find(|p| p.name == "Poción de curación")
                        .cloned()
                } else {
                    None
                }
            })
        else {
            events.push(Event::Info(format!(
                "La poción '{potion_name}' no está en la tienda del alquimista."
            )));
            return events;
        };
        self.pending_reward_potions.remove(0);
        let name = self
            .board
            .entity(hero)
            .map(|e| e.name().to_string())
            .unwrap_or_else(|| "El Héroe".into());
        if let Some(entity) = self.board.entity_mut(hero) {
            entity.potions.push(potion.clone());
        }
        events.push(Event::PotionFound {
            hero,
            name,
            potion: potion.name.clone(),
        });
        events
    }

    /// Oro total del grupo: al comprar se une el de todos los héroes.
    pub fn group_gold(&self) -> u32 {
        self.board
            .living_heroes()
            .into_iter()
            .filter_map(|id| self.board.entity(id))
            .map(|h| h.gold)
            .sum()
    }

    /// Recluta un aliado animal (Lobo, Alegraíz, Lobo de la Horda...) para un
    /// Héroe antes de comenzar la misión. Sin coste; uno por Héroe; solo en
    /// misión en solitario o con menos de cuatro Héroes.
    pub fn recruit_animal_ally(
        &mut self,
        hero: EntityId,
        kind: &str,
        custom_name: Option<&str>,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        let heroes = self.board.living_heroes();
        if !self.board.can_recruit_animal_ally(heroes.len()) {
            events.push(Event::Info(if heroes.len() >= 4 {
                "Con cuatro Héroes no se puede reclutar un aliado animal.".into()
            } else {
                "Los aliados animales se reclutan antes de comenzar la misión.".into()
            }));
            return events;
        }
        match self.board.add_animal_ally(hero, kind, custom_name) {
            Ok(id) => {
                let (ally_name, hero_name) = (
                    self.board
                        .entity(id)
                        .map(|e| e.name().to_string())
                        .unwrap_or_default(),
                    self.board
                        .entity(hero)
                        .map(|e| e.name().to_string())
                        .unwrap_or_default(),
                );
                events.push(Event::Info(format!(
                    "{hero_name} recluta a {ally_name} como aliado animal."
                )));
            }
            Err(reason) => events.push(Event::Info(reason)),
        }
        events
    }

    /// Compra un artículo de la tienda para un héroe (fase Shop).
    /// El precio se paga con el oro unificado del grupo, empezando por el
    /// héroe comprador y repartiendo el resto entre los demás.
    pub fn buy_for(&mut self, hero: EntityId, item_id: &str) -> Vec<Event> {
        let mut events = Vec::new();
        if self.phase != Phase::Shop {
            events.push(Event::Info("La tienda solo abre entre misiones.".into()));
            return events;
        }
        let wanted_id = if self.uses_delthrak_potions() && item_id == "potion_heal_delthrak" {
            "potion_heal"
        } else {
            item_id
        };
        let Some(item) = self
            .shop_catalog()
            .into_iter()
            .find(|item| item.id == wanted_id)
        else {
            events.push(Event::Info("Ese artículo no existe.".into()));
            return events;
        };
        let price = item.price;
        let name = item.name.to_string();
        if !self
            .board
            .entity(hero)
            .is_some_and(|e| e.is_hero() && e.is_alive())
        {
            events.push(Event::Info("Héroe no disponible.".into()));
            return events;
        }
        if self.group_gold() < price {
            let hero_name = self
                .board
                .entity(hero)
                .map(|e| e.name().to_string())
                .unwrap_or_default();
            events.push(Event::Info(format!(
                "El grupo solo tiene {} de oro; {} cuesta {}.",
                self.group_gold(),
                hero_name,
                item.name
            )));
            return events;
        }
        // Guarda el oro de cada héroe para restaurarlo si la compra no vale.
        let before: Vec<(EntityId, u32)> = self
            .board
            .living_heroes()
            .into_iter()
            .filter_map(|id| self.board.entity(id).map(|e| (id, e.gold)))
            .collect();
        // Reúne el oro en el comprador si le falta.
        let mut missing =
            price.saturating_sub(self.board.entity(hero).map(|e| e.gold).unwrap_or(0));
        if missing > 0 {
            let others: Vec<EntityId> = self
                .board
                .living_heroes()
                .into_iter()
                .filter(|id| *id != hero)
                .collect();
            for id in others {
                if missing == 0 {
                    break;
                }
                let taken = self
                    .board
                    .entity(id)
                    .map(|e| e.gold.min(missing))
                    .unwrap_or(0);
                if taken > 0 {
                    if let Some(entity) = self.board.entity_mut(id) {
                        entity.gold -= taken;
                    }
                    if let Some(entity) = self.board.entity_mut(hero) {
                        entity.gold += taken;
                    }
                    missing -= taken;
                }
            }
        }
        match self.board.entity_mut(hero) {
            Some(entity) if entity.is_hero() && entity.is_alive() => {
                match crate::game::shop::apply_purchase(entity, &item) {
                    Ok(_) => {
                        events.push(Event::ShopBought {
                            hero,
                            name: entity.name().to_string(),
                            item: name,
                            price,
                        });
                    }
                    Err(reason) => {
                        for (id, gold) in &before {
                            if let Some(entity) = self.board.entity_mut(*id) {
                                entity.gold = *gold;
                            }
                        }
                        events.push(Event::Info(reason));
                    }
                }
            }
            _ => events.push(Event::Info("Héroe no disponible.".into())),
        }
        events
    }

    /// Número de misión de Delthrak a partir de su ruta (`.../misionNN.txt`).
    fn delthrak_mission_number(path: &str) -> Option<u8> {
        let normalized = path.replace('\\', "/");
        if !normalized.split('/').any(|part| part == "delthrak") {
            return None;
        }
        let stem = normalized
            .rsplit('/')
            .next()
            .unwrap_or("")
            .trim_end_matches(".txt");
        let digits: String = stem
            .chars()
            .rev()
            .take_while(|c| c.is_ascii_digit())
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        digits.parse().ok()
    }

    fn delthrak_path_like(current: &str, number: u8) -> String {
        let normalized = current.replace('\\', "/");
        if let Some(idx) = normalized.rfind('/') {
            format!("{}mision{number:02}.txt", &normalized[..=idx])
        } else {
            format!("maps/delthrak/mision{number:02}.txt")
        }
    }

    fn is_no_restore_transition(current: &str, next: &str) -> bool {
        matches!(
            (
                Self::delthrak_mission_number(current),
                Self::delthrak_mission_number(next)
            ),
            (Some(11), Some(12)) | (Some(13), Some(14)) | (Some(15), Some(16))
        )
    }

    fn mission_option_for(&self, current: &str, number: u8, label: &str) -> MissionOption {
        let path = self
            .missions
            .iter()
            .find(|p| Self::delthrak_mission_number(p) == Some(number))
            .cloned()
            .unwrap_or_else(|| Self::delthrak_path_like(current, number));
        MissionOption {
            label: label.to_string(),
            path,
        }
    }

    /// Opciones de la siguiente misión para la campaña actual.
    pub fn next_mission_options(&self) -> Vec<MissionOption> {
        let current = self
            .missions
            .get(self.mission_index)
            .cloned()
            .unwrap_or_default();
        if let Some(n) = Self::delthrak_mission_number(&current) {
            let op = |num: u8, label: &str| self.mission_option_for(&current, num, label);
            return match n {
                1 => vec![
                    op(2, "Ir al Puesto de Vigilancia de Durlan (M2)"),
                    op(3, "Investigar la maldición (M3)"),
                ],
                2 | 3 => vec![op(4, "Los Túmulos de la Maldición (M4)")],
                4 => vec![op(5, "¡Rescatad a Alegraíz! (M5)")],
                5 => vec![
                    op(6, "Aceptar el pedido de Tharn: Cámaras de Kadum-Thrak (M6)"),
                    op(7, "Ayudar a Alegraíz: Una Morada en Peligro (M7)"),
                ],
                6 | 7 => vec![op(8, "El Templo en Ruinas (M8)")],
                8 => vec![op(9, "La Necrópolis (M9)")],
                9 => vec![op(10, "La Bruja Fatídica (M10)")],
                10 => {
                    let mut options = vec![
                        op(11, "Camino A: cerrar el desgarro (M11)"),
                        op(13, "Camino B: neutralizar la plaga (M13)"),
                    ];
                    let m7_done = self
                        .completed_missions
                        .iter()
                        .any(|p| Self::delthrak_mission_number(p) == Some(7));
                    if m7_done {
                        options.push(op(15, "Camino C: ambas cosas (M15)"));
                    }
                    options
                }
                11 => vec![op(12, "El Desgarro de la Maldición (M12)")],
                12 => Vec::new(),
                13 => vec![op(14, "El Vástago Putrefacto (M14)")],
                14 => Vec::new(),
                15 => vec![op(16, "La Coronación (M16)")],
                16 => Vec::new(),
                _ => Vec::new(),
            };
        }
        if self.mission_index + 1 < self.missions.len() {
            vec![MissionOption {
                label: format!("Misión {}", self.mission_index + 2),
                path: self.missions[self.mission_index + 1].clone(),
            }]
        } else {
            Vec::new()
        }
    }

    fn resolve_mission_choice(&mut self, choice: usize, events: &mut Vec<Event>) {
        let Some(pending) = self.mission_choice.clone() else {
            events.push(Event::Info(
                "No hay ninguna elección de camino pendiente.".into(),
            ));
            return;
        };
        let Some(option) = pending.options.get(choice).cloned() else {
            events.push(Event::Info("Esa opción de camino no existe.".into()));
            return;
        };
        let current = self
            .missions
            .get(self.mission_index)
            .cloned()
            .unwrap_or_default();
        let restore = !Self::is_no_restore_transition(&current, &option.path);
        let next_index = self
            .missions
            .iter()
            .position(|p| p == &option.path)
            .or_else(|| {
                Self::delthrak_mission_number(&option.path).map(|n| (n as usize).saturating_sub(1))
            })
            .unwrap_or(self.mission_index + 1);
        self.mission_choice = None;
        match self.enter_mission(&option.path, restore, next_index) {
            Ok(new_events) => {
                events.push(Event::Info(format!("Camino elegido: {}.", option.label)));
                if !restore {
                    events.push(Event::Info(
                        "Cuerpo, mente, hechizos y habilidades no se restablecen.".into(),
                    ));
                }
                events.extend(new_events);
            }
            Err(err) => {
                self.mission_choice = Some(pending);
                events.push(Event::Info(format!("No se pudo cargar la misión: {err}")));
            }
        }
    }

    /// Avanza a la siguiente misión llevando oro, equipo y pociones.
    /// Si hay una bifurcación (Delthrak) abre `Phase::MissionChoice`.
    pub fn next_mission(&mut self) -> Result<bool, String> {
        let options = self.next_mission_options();
        if options.is_empty() {
            return Ok(false);
        }
        if options.len() > 1 {
            self.mission_choice = Some(MissionChoice { options });
            self.phase = Phase::MissionChoice;
            return Ok(true);
        }
        let option = options[0].clone();
        let current = self
            .missions
            .get(self.mission_index)
            .cloned()
            .unwrap_or_default();
        let restore = !Self::is_no_restore_transition(&current, &option.path);
        let next_index = self
            .missions
            .iter()
            .position(|p| p == &option.path)
            .or_else(|| {
                Self::delthrak_mission_number(&option.path).map(|n| (n as usize).saturating_sub(1))
            })
            .unwrap_or(self.mission_index + 1);
        let events = self.enter_mission(&option.path, restore, next_index)?;
        self.commit(events);
        Ok(true)
    }

    fn enter_mission(
        &mut self,
        path: &str,
        restore: bool,
        next_index: usize,
    ) -> Result<Vec<Event>, String> {
        let map = Map::load(path)?;
        // Conserva las pertenencias de los héroes supervivientes, por clase.
        type Carried = (
            u32,
            Vec<crate::entity::shared::Potion>,
            Option<crate::entity::shared::Weapon>,
            Vec<String>,
            Vec<String>,
            Vec<String>,
            u8,
            bool,
            u32,
            bool,
            u8,
            u8,
            u8,
            Vec<bool>,
            bool,
            bool,
            u32,
            u32,
            u8,
            u8,
        );
        let mut carried: std::collections::HashMap<String, Carried> =
            std::collections::HashMap::new();
        for entity in self
            .board
            .entities
            .iter()
            .filter(|e| e.is_hero() && e.is_alive())
        {
            carried.insert(
                entity.identity.class.clone(),
                (
                    entity.gold,
                    entity.potions.clone(),
                    entity.weapon.clone(),
                    entity.armor_items.clone(),
                    entity.stored_armor.clone(),
                    entity.artifacts.clone(),
                    entity.fire_ring_uses,
                    entity.has_tools,
                    entity.holy_water,
                    entity.raptor_called,
                    entity.raptor_disabled_missions,
                    entity.vitality.body,
                    entity.vitality.mind,
                    entity.spell_used.clone(),
                    entity.pool_bonus_mind,
                    entity.pool_bonus_body,
                    entity.abrojos,
                    entity.smoke_bombs,
                    entity.reagent_case_uses,
                    entity.capa_elfica_uses,
                ),
            );
        }
        let mut board = Board::new(map);
        board.alchemy_deck = crate::game::alchemy::AlchemyDeck::from_pool(&self.card_pool);
        board.alchemy_deck.shuffle(&mut *self.dice);
        if !self.lost_heroes.is_empty() {
            board.entities.retain(|e| {
                !(e.is_hero()
                    && self
                        .lost_heroes
                        .iter()
                        .any(|c| c.eq_ignore_ascii_case(&e.identity.class)))
            });
        }
        for entity in board.entities.iter_mut().filter(|e| e.is_hero()) {
            if let Some((
                gold,
                potions,
                weapon,
                armor,
                stored_armor,
                artifacts,
                fire_ring_uses,
                tools,
                holy,
                raptor_called,
                raptor_disabled,
                old_body,
                old_mind,
                old_spell_used,
                pool_mind,
                pool_body,
                abrojos,
                smoke_bombs,
                reagent_case_uses,
                capa_elfica_uses,
            )) = carried.remove(&entity.identity.class)
            {
                entity.gold = gold;
                entity.potions = potions;
                if let Some(weapon) = weapon {
                    entity.weapon = Some(weapon.clone());
                    entity.combat.attack = weapon.attack_dice;
                }
                entity.armor_items = armor;
                entity.stored_armor = stored_armor;
                for piece in entity.armor_items.clone() {
                    entity.apply_item_body_bonus(&piece, true);
                }
                entity.artifacts = artifacts;
                entity.fire_ring_uses = if entity.artifacts.iter().any(|a| a == "anillo_fuego") {
                    fire_ring_uses
                } else {
                    0
                };
                for artifact in entity.artifacts.clone() {
                    entity.apply_item_body_bonus(&artifact, true);
                }
                if pool_mind {
                    entity.vitality.max_mind = entity.vitality.max_mind.saturating_add(1);
                    entity.vitality.mind = entity.vitality.mind.saturating_add(1);
                    entity.pool_bonus_mind = true;
                }
                if pool_body {
                    entity.vitality.max_body = entity.vitality.max_body.saturating_add(1);
                    entity.vitality.body = entity.vitality.body.saturating_add(1);
                    entity.pool_bonus_body = true;
                }
                entity.has_tools = entity.has_tools || tools;
                entity.holy_water = holy;
                entity.abrojos = abrojos;
                entity.smoke_bombs = smoke_bombs;
                entity.reagent_case_uses = reagent_case_uses;
                if entity.artifacts.iter().any(|a| a == "capa_elfica_paso") {
                    entity.capa_elfica_uses = capa_elfica_uses;
                } else {
                    entity.capa_elfica_uses = 0;
                }
                entity.raptor_called = false;
                entity.raptor_disabled_missions = if raptor_disabled > 0 {
                    raptor_disabled.saturating_sub(1)
                } else {
                    0
                };
                let _ = raptor_called;
                if restore {
                    entity.vitality.body = entity.vitality.max_body;
                    entity.vitality.mind = entity.vitality.max_mind;
                    entity.spell_used = vec![false; entity.spells.len()];
                    entity.terror_used = vec![false; entity.terror_spells.len()];
                    entity.wisdom_used = false;
                    entity.pool_used = false;
                } else {
                    // Delthrak: entre 11→12, 13→14 y 15→16 no se restablecen
                    // Cuerpo, Mente, hechizos ni habilidades.
                    entity.vitality.body = old_body.min(entity.vitality.max_body);
                    entity.vitality.mind = old_mind.min(entity.vitality.max_mind);
                    entity.spell_used = (0..entity.spells.len())
                        .map(|i| old_spell_used.get(i).copied().unwrap_or(false))
                        .collect();
                    entity.pool_used = false;
                }
            }
            entity
                .modifiers
                .retain(|m| matches!(m.duration, crate::entity::shared::Duration::Permanent));
            entity.in_pit = false;
            entity.stunned_turns = 0;
            entity.mind_locked_by = None;
            entity.mind_lock_break_pending = false;
            entity.sleeping = false;
            entity.poisoned = false;
            entity.tangled = false;
            entity.spawnlings = 0;
            entity.rope_rolled = false;
            entity.off_balance = false;
            entity.dominated = false;
            entity.dominated_by = None;
            entity.feared = false;
            entity.cowering = false;
            entity.fog = false;
            entity.phase_walls = false;
            entity.double_move = false;
            entity.valour = 0;
            entity.rock_skin = false;
            entity.demon_form = false;
            entity.bear_form = false;
            entity.dark_wings = false;
            entity.slowed_by = None;
            entity.paralyzed_turns = 0;
            entity.vanish_active = false;
            entity.mirror_image = false;
            entity.valour_breaks_no_los = false;
            entity.sigmar_attack = false;
            entity.sigmar_attack_caster = None;
            entity.sigmar_defense = false;
            entity.sigmar_defense_caster = None;
            entity.dark_wings_teleport_pending = false;
        }
        let mut deck = TreasureDeck::from_pool(&self.card_pool);
        deck.shuffle(&mut *self.dice);
        self.board = board;
        self.deck = deck;
        self.mission_index = next_index;
        self.stats = MissionStats::default();
        if !restore {
            // Los eventos de la misión anterior (y de la transición) no
            // deben contarse en las estadísticas de la misión nueva.
            self.suppress_stats_once = true;
        }
        self.hero_order = self.board.heroes_in_order();
        self.hero_cursor = 0;
        self.active_hero = None;
        self.turn = HeroTurnState::default();
        self.round = 1;
        self.phase = Phase::HeroTurn;
        self.pending_event = None;
        self.pending_treasure = None;
        self.pending_cast = None;
        self.board.pending_enemy_spell = None;
        self.mission_choice = None;
        self.shop_hero = None;
        self.pending_turn_end = None;
        let mut events = Vec::new();
        events.push(Event::Info(if restore {
            format!(
                "Comienza la misión {}/{}. Cuerpo y mente restaurados.",
                self.mission_index + 1,
                self.missions.len()
            )
        } else {
            format!(
                "Comienza la misión {}/{} sin restablecer cuerpo, mente ni hechizos.",
                self.mission_index + 1,
                self.missions.len()
            )
        }));
        events.extend(self.deploy_hired_mercenaries());
        let start_hero = self.board.living_heroes().first().copied();
        events.extend(self.board.fire_effects(
            EffectTrigger::Start,
            EffectContext {
                hero: start_hero,
                ..Default::default()
            },
        ));
        self.process_room_effects(&mut events);
        self.start_or_enemy(&mut events);
        Ok(events)
    }

    /// Carta pendiente visible en la interfaz: (nombre, título, texto).
    pub fn pending_card_info(&self) -> Option<(String, String, String)> {
        if let Some(pending) = self.pending_treasure.as_ref() {
            let name = self
                .board
                .entity(pending.hero)
                .map(|e| e.name().to_string())
                .unwrap_or_default();
            return Some((name, pending.card.titulo(), pending.card.texto_carta()));
        }
        if let Some(pending) = self.pending_cast.as_ref() {
            let entity = self.board.entity(pending.caster)?;
            return match pending.kind {
                PendingCastKind::Spell(index) => {
                    let sp = entity.spells.get(index)?;
                    let title = crate::game::cartas::titulo_o(&sp.name, &sp.name).to_string();
                    let tipo = match sp.element {
                        crate::entity::shared::spell::SpellElement::Style
                        | crate::entity::shared::spell::SpellElement::Deed => "Habilidad",
                        _ => "Hechizo de Héroe",
                    };
                    let text = crate::game::cartas::texto_o_tipo(&sp.name, tipo, &sp.description)
                        .to_string();
                    Some((entity.name().to_string(), title, text))
                }
                PendingCastKind::Scroll(index) => {
                    let scroll = entity.scrolls.get(index)?;
                    let title = crate::game::cartas::titulo_o(scroll, scroll).to_string();
                    let fallback = crate::entity::shared::spell::by_name(scroll)
                        .map(|sp| sp.description)
                        .unwrap_or_default();
                    let text = crate::game::cartas::texto_o_tipo(
                        scroll,
                        "Pergamino de Hechizo",
                        &fallback,
                    )
                    .to_string();
                    Some((entity.name().to_string(), title, text))
                }
            };
        }
        if let Some(pending) = self.board.pending_enemy_spell.as_ref() {
            let entity = self.board.entity(pending.enemy)?;
            let sp = entity.terror_spells.get(pending.spell_index)?;
            let title = crate::game::cartas::titulo_o(&sp.name, &sp.name).to_string();
            let text =
                crate::game::cartas::texto_o_tipo(&sp.name, "Hechizo de Terror", &sp.description)
                    .to_string();
            return Some((entity.name().to_string(), title, text));
        }
        None
    }

    /// Instantánea completa de la partida (para guardados y perfiles).
    pub fn snapshot(&self) -> Result<SaveData, String> {
        Ok(SaveData {
            version: SAVE_VERSION,
            mission_index: self.mission_index,
            missions: self.missions.clone(),
            board: self.board_snapshot()?,
            hero_order: self.hero_order.clone(),
            hero_cursor: self.hero_cursor,
            active_hero: self.active_hero,
            turn: self.turn,
            round: self.round,
            deck: self.deck.clone(),
            card_pool: Some(self.card_pool.clone()),
            dungeon: self.dungeon.clone(),
            pending_event: self.pending_event.clone(),
            pending_treasure: self.pending_treasure.clone(),
            pending_cast: self.pending_cast.clone(),
            shop_phase: self.phase == Phase::Shop,
            phase: self.phase,
            log: self.log.clone(),
            stats: self.stats.clone(),
            completed_missions: self.completed_missions.clone(),
            mission_choice: self.mission_choice.clone(),
            lost_heroes: self.lost_heroes.clone(),
            pending_reward_potions: self.pending_reward_potions.clone(),
            pending_turn_end: self.pending_turn_end,
            hired_mercenaries: self.hired_mercenaries.clone(),
            mercenary_survivors: self.mercenary_survivors.clone(),
        })
    }

    pub fn save_to(&self, path: &str) -> Result<(), String> {
        let data = self.snapshot()?;
        let json = serde_json::to_string_pretty(&data).map_err(|e| e.to_string())?;
        std::fs::write(path, json).map_err(|e| e.to_string())?;
        Ok(())
    }

    fn board_snapshot(&self) -> Result<Board, String> {
        serde_json::to_string(&self.board)
            .and_then(|json| serde_json::from_str(&json))
            .map_err(|e| e.to_string())
    }

    pub fn load_from(path: &str) -> Result<Self, String> {
        let content = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let data: SaveData = serde_json::from_str(&content).map_err(|e| e.to_string())?;
        Self::from_save_data(data)
    }

    pub fn from_save_data(data: SaveData) -> Result<Self, String> {
        // Se aceptan guardados antiguos: los campos nuevos tienen
        // `#[serde(default)]` y se rellenan solos al deserializar.
        if data.version == 0 || data.version > SAVE_VERSION {
            return Err(format!(
                "Versión de guardado incompatible: {}",
                data.version
            ));
        }
        let saved_phase = data.phase;
        let legacy_shop_phase = data.shop_phase;
        let mut card_pool = data.card_pool.clone().unwrap_or_else(|| {
            CardPool::for_mission_path(data.missions.first().map(String::as_str).unwrap_or(""))
        });
        card_pool.ensure_always_included();
        let mut state = Self {
            board: data.board,
            dice: Box::new(RandomDice::new()),
            phase: Phase::HeroTurn,
            hero_order: data.hero_order,
            hero_cursor: data.hero_cursor,
            active_hero: data.active_hero,
            turn: data.turn,
            round: data.round,
            log: data.log.clone(),
            events: Vec::new(),
            stats: data.stats,
            mission_index: data.mission_index,
            missions: data.missions,
            card_pool,
            deck: data.deck,
            dungeon: data.dungeon,
            pending_event: data.pending_event,
            pending_treasure: data.pending_treasure,
            pending_cast: data.pending_cast,
            shop_hero: None,
            defer_enemy_phase: false,
            pending_enemy_phase: false,
            suppress_stats_once: false,
            completed_missions: data.completed_missions,
            mission_choice: data.mission_choice.clone(),
            lost_heroes: data.lost_heroes,
            pending_reward_potions: data.pending_reward_potions,
            pending_turn_end: data.pending_turn_end,
            hired_mercenaries: data.hired_mercenaries,
            mercenary_survivors: data.mercenary_survivors,
            turn_snapshot: None,
        };
        // Guardados antiguos de Delthrak: el flag del mapa podía faltar o
        // venir a false; se deriva de la ruta de la campaña/misiones.
        if !state.board.map.delthrak_potions
            && state.missions.iter().any(|p| Self::is_delthrak_path(p))
        {
            state.board.map.delthrak_potions = true;
        }
        // Reconstruye la fase. Victory/Defeat guardados mandan; los
        // guardados antiguos (sin `phase`) se infieren del estado.
        let current_mission = state
            .missions
            .get(state.mission_index)
            .cloned()
            .unwrap_or_default();
        let campaign_completed = state.completed_missions.contains(&current_mission)
            && state.next_mission_options().is_empty();
        let legacy_victory = !state.pending_reward_potions.is_empty() || campaign_completed;
        if saved_phase == Phase::Victory || (saved_phase == Phase::HeroTurn && legacy_victory) {
            state.phase = Phase::Victory;
        } else if saved_phase == Phase::Defeat || state.board.living_heroes().is_empty() {
            state.phase = Phase::Defeat;
        } else if saved_phase == Phase::Shop || legacy_shop_phase {
            state.phase = Phase::Shop;
            state.active_hero = None;
            state.shop_hero = state.board.living_heroes().first().copied();
        } else if state.mission_choice.is_some() {
            state.phase = Phase::MissionChoice;
        } else if state
            .pending_event
            .as_ref()
            .is_some_and(|pending| pending.current.is_some())
        {
            state.phase = Phase::EventChoice;
        } else if state.board.pending_enemy_spell.is_some() {
            state.phase = Phase::EnemyTurn;
        } else if state.active_hero.is_some() {
            state.phase = Phase::HeroTurn;
        } else {
            let mut events = Vec::new();
            state.start_or_enemy(&mut events);
            state.commit(events);
            return Ok(state);
        }
        Ok(state)
    }

    /// Sacerdote Guerrero que aún no ha elegido sus 3 plegarias.
    pub fn needs_prayer_choice(&self) -> Option<EntityId> {
        self.board.living_heroes().into_iter().find(|id| {
            self.board.entity(*id).is_some_and(|e| {
                crate::entity::hero::normalize_class(&e.identity.class) == "WarriorPriest"
                    && e.spells.is_empty()
            })
        })
    }

    /// Asigna las 3 Plegarias elegidas al Sacerdote Guerrero.
    pub fn choose_prayers(&mut self, hero: EntityId, names: &[String]) -> Vec<Event> {
        let mut events = Vec::new();
        if names.len() != 3 {
            events.push(Event::Info(
                "El Sacerdote Guerrero debe elegir exactamente 3 plegarias.".into(),
            ));
            return events;
        }
        let catalog = crate::entity::shared::spell::by_element(
            crate::entity::shared::spell::SpellElement::Prayer,
        );
        let mut chosen = Vec::new();
        for name in names {
            let Some(spell) = catalog
                .iter()
                .find(|s| s.name.eq_ignore_ascii_case(name.trim()))
                .cloned()
            else {
                events.push(Event::Info(format!("Plegaria desconocida: {name}.")));
                return events;
            };
            if chosen
                .iter()
                .any(|s: &crate::entity::shared::Spell| s.name == spell.name)
            {
                events.push(Event::Info("No puedes repetir plegarias.".into()));
                return events;
            }
            chosen.push(spell);
        }
        let Some(entity) = self.board.entity_mut(hero) else {
            events.push(Event::Info("Sacerdote no disponible.".into()));
            return events;
        };
        if crate::entity::hero::normalize_class(&entity.identity.class) != "WarriorPriest" {
            events.push(Event::Info("Ese héroe no es Sacerdote Guerrero.".into()));
            return events;
        }
        entity.spells = chosen.clone();
        entity.spell_used = vec![false; chosen.len()];
        events.push(Event::Info(format!(
            "{} prepara sus plegarias: {}.",
            entity.name(),
            chosen
                .iter()
                .map(|s| s.name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        )));
        events
    }

    /// Elfo base que aún no ha elegido grupo de hechizos.
    pub fn needs_elf_choice(&self) -> Option<EntityId> {
        self.board.living_heroes().into_iter().find(|id| {
            self.board.entity(*id).is_some_and(|e| {
                normalize_class(&e.identity.class) == "Elfo" && e.spells.is_empty()
            })
        })
    }

    /// Elfo elige grupo elemental (fire/water/earth/air) o los 3 élficos.
    /// El Mago recibe automáticamente los grupos normales que no elija el Elfo.
    pub fn choose_elf_spells(&mut self, element: &str) -> Vec<Event> {
        use crate::entity::shared::spell::{SpellElement, by_element};
        let mut events = Vec::new();
        let key = element.trim().to_lowercase();
        let elf = self.board.living_heroes().into_iter().find(|id| {
            self.board
                .entity(*id)
                .is_some_and(|e| normalize_class(&e.identity.class) == "Elfo")
        });
        let Some(elf) = elf else {
            events.push(Event::Info("No hay Elfo en el grupo.".into()));
            return events;
        };
        let normal = match key.as_str() {
            "fire" | "fuego" => Some(SpellElement::Fire),
            "water" | "agua" => Some(SpellElement::Water),
            "earth" | "tierra" => Some(SpellElement::Earth),
            "air" | "aire" => Some(SpellElement::Air),
            "elven" | "elfico" | "élfico" | "elf" => None,
            _ => {
                events.push(Event::Info("Grupo de hechizos desconocido.".into()));
                return events;
            }
        };
        let elf_spells = match normal {
            Some(element) => by_element(element),
            // Opción élfica: 3 hechizos élficos de la lista disponible.
            None => by_element(SpellElement::Elven)
                .into_iter()
                .take(3)
                .collect(),
        };
        let elf_name = self
            .board
            .entity(elf)
            .map(|e| e.name().to_string())
            .unwrap_or_default();
        if let Some(entity) = self.board.entity_mut(elf) {
            entity.spells = elf_spells.clone();
            entity.spell_used = vec![false; elf_spells.len()];
        }
        // El Mago recibe los grupos normales restantes.
        let mage = self.board.living_heroes().into_iter().find(|id| {
            self.board
                .entity(*id)
                .is_some_and(|e| normalize_class(&e.identity.class) == "Mage")
        });
        if let Some(mage) = mage {
            if let Some(chosen) = normal {
                // El Elfo cogió un elemento: el Mago recibe los otros 3.
                let mut mage_spells = Vec::new();
                for group in [
                    SpellElement::Fire,
                    SpellElement::Water,
                    SpellElement::Earth,
                    SpellElement::Air,
                ] {
                    if group != chosen {
                        mage_spells.extend(by_element(group));
                    }
                }
                if let Some(entity) = self.board.entity_mut(mage) {
                    entity.spells = mage_spells.clone();
                    entity.spell_used = vec![false; mage_spells.len()];
                }
            } else if let Some(entity) = self.board.entity_mut(mage) {
                // Elfo élfico: el Mago elige 3 de los 4 grupos.
                entity.spells.clear();
                entity.spell_used.clear();
            }
        }
        let label = match normal {
            Some(SpellElement::Fire) => "Fuego",
            Some(SpellElement::Water) => "Agua",
            Some(SpellElement::Earth) => "Tierra",
            Some(SpellElement::Air) => "Aire",
            None => "Élfico",
            _ => "?",
        };
        events.push(Event::Info(format!(
            "{elf_name} elige el grupo de {label}. El Mago recibe el resto."
        )));
        events
    }

    /// Mago que aún no ha elegido sus 3 grupos (sin Elfo o Elfo élfico).
    pub fn needs_mage_choice(&self) -> Option<EntityId> {
        self.board.living_heroes().into_iter().find(|id| {
            self.board.entity(*id).is_some_and(|e| {
                normalize_class(&e.identity.class) == "Mage" && e.spells.is_empty()
            })
        })
    }

    /// Asigna al Mago exactamente 3 de los 4 grupos elementales.
    pub fn choose_mage_spells(&mut self, groups: &[String]) -> Vec<Event> {
        use crate::entity::shared::spell::{SpellElement, by_element};
        let mut events = Vec::new();
        let mut chosen = Vec::new();
        for raw in groups {
            let key = raw.trim().to_lowercase();
            let group = match key.as_str() {
                "fire" | "fuego" => SpellElement::Fire,
                "water" | "agua" => SpellElement::Water,
                "earth" | "tierra" => SpellElement::Earth,
                "air" | "aire" => SpellElement::Air,
                _ => {
                    events.push(Event::Info(format!("Grupo desconocido: {raw}.")));
                    return events;
                }
            };
            if chosen.contains(&group) {
                events.push(Event::Info("No puedes repetir grupos de hechizos.".into()));
                return events;
            }
            chosen.push(group);
        }
        if chosen.len() != 3 {
            events.push(Event::Info(
                "El Mago debe elegir exactamente 3 grupos elementales.".into(),
            ));
            return events;
        }
        let mage = self.board.living_heroes().into_iter().find(|id| {
            self.board
                .entity(*id)
                .is_some_and(|e| normalize_class(&e.identity.class) == "Mage")
        });
        let Some(mage) = mage else {
            events.push(Event::Info("No hay Mago en el grupo.".into()));
            return events;
        };
        let mut spells = Vec::new();
        for group in &chosen {
            spells.extend(by_element(*group));
        }
        let mage_name = self
            .board
            .entity(mage)
            .map(|e| e.name().to_string())
            .unwrap_or_default();
        if let Some(entity) = self.board.entity_mut(mage) {
            entity.spells = spells.clone();
            entity.spell_used = vec![false; spells.len()];
        }
        events.push(Event::Info(format!(
            "{mage_name} elige 3 grupos elementales ({} hechizos).",
            spells.len()
        )));
        events
    }

    /// Habilidades pasivas del héroe activo, para mostrarlas con H aunque
    /// no sean lanzables (Pícara, Tenacidad del Caballero, etc.).
    pub fn passive_ability_lines(&self) -> Vec<String> {
        let Some(hero) = self.current_hero() else {
            return Vec::new();
        };
        let class = crate::entity::hero::normalize_class(&hero.identity.class);
        match class.as_str() {
            "Rogue" => {
                let mut lines = vec![
                    "Ambidiestra: una vez por turno, tras atacar con Espada Corta o Daga, haces un ataque adicional con una Daga.".to_string(),
                    "Ataque de Oportunidad: una vez por turno, +1 dado al atacar a un monstruo que esté junto a otro Héroe.".to_string(),
                    "Movilidad de Combate: puedes atravesar casillas ocupadas por monstruos sin ser vista.".to_string(),
                ];
                if hero.bandolier {
                    lines.push("Bandolera: llevas herramientas para desactivar trampas y siempre tienes una Daga disponible.".to_string());
                } else {
                    lines.push("Bandolera (tienda, 300): herramientas para desactivar trampas y una Daga siempre disponible.".to_string());
                }
                lines
            }
            "Knight" => vec![
                "Tenacidad: una vez por misión, si vas a caer a 0 PC te quedas con 1.".to_string(),
                "Parada con Escudo y Reto del Caballero se lanzan desde C.".to_string(),
            ],
            "Warlock" => vec![
                "Alas Oscuras (reacción automática, 1/misión): al sufrir daño en el turno de un Monstruo lo anulas y vuelas a una casilla visible libre.".to_string(),
                "Forma Demoníaca se recupera al reducir a 0 los Puntos Corporales de un Monstruo.".to_string(),
            ],
            "Explorer" => vec![
                "Danza de combate: puedes moverte antes y después de tu acción si te quedan movimientos.".to_string(),
                format!(
                    "Reflejos de Jaguar: {} (1/misión; esquiva por completo un ataque cuerpo a cuerpo si no estás inmovilizada ni aturdida).",
                    if hero.jaguar_reflex_used {
                        "ya usada"
                    } else {
                        "disponible"
                    }
                ),
                "Resolver trampas: al pisar una trampa activa tira 1 dado; si no sale calavera la esquivas sin desactivarla y queda descubierta. También desactivas trampas descubiertas sin herramientas.".to_string(),
            ],
            "Ranger" => vec![
                "Arco Élfico: 2 dados a distancia; los aliados no obstruyen la línea de tiro.".to_string(),
                format!(
                    "Tiro Preciso: {} (1/misión; tras un ataque a distancia repite hasta 2 dados que no sean calavera).",
                    if hero.precise_shot_used {
                        "ya usado"
                    } else {
                        "automático, disponible"
                    }
                ),
                "Ataque Múltiple (3 veces a un objetivo o a 3 objetivos distintos) y Golpe Letal se activan desde H (1/misión cada uno).".to_string(),
                format!(
                    "Máscara Sagrada: busca puertas secretas con enemigos presentes; {} (1/misión, tecla Y: atraviesa enemigos este turno).",
                    if hero.sacred_mask_used {
                        "ya usada"
                    } else {
                        "disponible"
                    }
                ),
            ],
            "Monk" => {
                use crate::entity::shared::spell::{MonkStyle, SpellElement, by_element};
                let mut lines = vec![
                    "Estilos Elementales: una Técnica por turno; al usarla, su Estilo se agota.".to_string(),
                    "El Estilo de Fuego exige agotar antes Aire, Tierra y Agua.".to_string(),
                    "Sin monstruos en tu Línea de visión al inicio del turno recuperas todos los Estilos.".to_string(),
                    "Automáticas: Dragón Volador (saltar), Fuerza de Montaña (+2 ataque sin arma) y Torrente Giratorio (cancela Daño).".to_string(),
                ];
                for style in MonkStyle::ALL {
                    let estado = if hero.monk_style_available(style) {
                        "disponible"
                    } else if hero.monk_styles_exhausted[style.index()] {
                        "agotado"
                    } else if style == MonkStyle::Fire {
                        "bloqueado"
                    } else {
                        "no disponible"
                    };
                    let style_spells = by_element(SpellElement::Style);
                    let tecnicas: Vec<&str> = style_spells
                        .iter()
                        .filter(|spell| spell.monk_style() == Some(style))
                        .map(|spell| spell.name.as_str())
                        .collect();
                    lines.push(format!(
                        "{} [{}]: {}",
                        style.label(),
                        estado,
                        tecnicas.join(" / ")
                    ));
                }
                lines
            }
            _ => Vec::new(),
        }
    }

    /// Pasos disponibles para previsualizar el movimiento. Incluye el 8
    /// automático cuando aún no se ha tirado y no hay monstruos visibles.
    /// Objetivo legible de la misión según sus banderas de mapa.
    /// Pistas contextuales de Mentor para el diario de misión (F4).
    pub fn mentor_hints(&self) -> Vec<String> {
        let mut hints: Vec<String> = Vec::new();
        match self.phase {
            Phase::Victory => {
                hints.push("¡Misión completada! Puedes volver al menú o repetirla.".to_string());
            }
            Phase::Defeat => {
                hints.push("La misión ha fallado. Pulsa R para intentarlo de nuevo o Q para volver al menú.".to_string());
            }
            Phase::Shop => {
                hints.push(
                    "Aprovecha la Armería y el Alquimista antes de partir: pulsa N para continuar."
                        .to_string(),
                );
            }
            _ => {}
        }
        if self.board.objective_met {
            hints.push(
                "El objetivo de la misión está cumplido. Vuelve a la Escalera o a la salida."
                    .to_string(),
            );
        } else if let Some(hero) = self.current_hero() {
            if hero.vitality.body <= 2 && !hero.potions.is_empty() {
                hints.push(
                    "Tu héroe está muy herido y lleva pociones: pulsa V para beber una antes de arriesgarte."
                        .to_string(),
                );
            }
            if !self.board.visible_enemies(hero.id).is_empty() {
                hints.push(
                    "Hay enemigos a la vista. Pulsa A y haz clic en un enemigo al alcance; también puedes consultar su ficha con un clic normal.".to_string(),
                );
            }
            if !self.turn.turn_over && !self.turn.must_leave {
                let primary = self.turn.can_take_action();
                let search = self.turn.can_take_search_action();
                if primary || search {
                    let extra = if primary && search {
                        "Puedes hacer hasta dos acciones: mover, atacar, buscar, abrir una puerta o lanzar un hechizo/pergamino."
                    } else if primary {
                        "Aún te queda una acción principal: atacar, abrir una puerta, lanzar un hechizo/pergamino o usar un objeto."
                    } else {
                        "Aún te queda una búsqueda: tesoro, puertas secretas o trampas (si no hay monstruos a la vista)."
                    };
                    hints.push(extra.to_string());
                }
            }
            if hero.in_trapdoor {
                hints.push(
                    "Estás en una trampilla: muévete en una dirección para intentar trepar (1 Dado de Combate; con Escudo Negro sales). Solo una vez por turno."
                        .to_string(),
                );
            } else if self.turn.pending_move.is_some() && self.turn.movement_remaining == 0 {
                hints.push(
                    "Puedes tirar los dados de movimiento con M para seguir avanzando este turno."
                        .to_string(),
                );
            }
        }
        if self
            .board
            .map
            .tiles
            .iter()
            .any(|t| matches!(t, crate::map::Tile::Trap { active: true, .. }))
        {
            hints.push(
                "Las trampas pueden estar ocultas: acércate con cuidado y usa Buscar trampas (R)."
                    .to_string(),
            );
        }
        if self.board.map.doors.iter().any(|door| door.secret)
            || self.board.map.tiles.iter().any(|t| {
                matches!(
                    t,
                    crate::map::Tile::SecretDoor {
                        discovered: false,
                        ..
                    }
                )
            })
        {
            hints.push(
                "Algunos muros esconden puertas secretas. Prueba Buscar puertas secretas (U) junto a paredes sospechosas."
                    .to_string(),
            );
        }
        let undiscovered_rooms = self
            .board
            .map
            .active_rooms
            .iter()
            .enumerate()
            .skip(1)
            .filter(|(_, active)| !**active)
            .count();
        if undiscovered_rooms > 0 {
            hints.push(
                "Quedan salas por descubrir: explora pasillos y abre las puertas que encuentres."
                    .to_string(),
            );
        }
        if self.current_hero().is_some_and(|h| h.has_tools) {
            hints.push(
                "Con el Conjunto de Herramientas puedes desactivar trampas acercándote y usando Desactivar (J)."
                    .to_string(),
            );
        }
        if !self.current_hero().is_some_and(|h| h.has_tools) {
            hints.push(
                "Recuerda: el Enano puede desactivar trampas sin Conjunto de Herramientas."
                    .to_string(),
            );
        }
        hints
    }

    pub fn objective_text(&self) -> &str {
        if let Some(objective) = self.board.map.objective.as_deref() {
            return objective;
        }
        if self.board.map.has_teleport() {
            "Elimina a todos los monstruos o sal de la escalera con 2 o 12."
        } else if self.board.kill_all {
            if self.board.return_to_stairs {
                "Elimina a todos los monstruos y vuelve a la escalera."
            } else {
                "Elimina a todos los monstruos."
            }
        } else {
            "Explora la mazmorra y cumple el objetivo de la misión."
        }
    }

    pub fn movement_preview_steps(&self) -> u8 {
        if let Some(n) = self.turn.pending_move {
            if n == 2 && !self.board.has_visible_enemies() {
                8
            } else {
                // Solo el mínimo gratis que queda; al agotarse hay que tirar.
                self.turn.movement_remaining
            }
        } else {
            self.turn.movement_remaining
        }
    }

    pub fn valid_attack_targets(&self) -> Vec<EntityId> {
        let Some(hero) = self.active_hero else {
            return Vec::new();
        };
        self.board
            .living_enemies()
            .into_iter()
            .filter(|enemy| self.board.can_attack(hero, *enemy))
            .collect()
    }

    pub fn valid_spell_targets(&self, spell_index: usize) -> Vec<EntityId> {
        let Some(hero_id) = self.active_hero else {
            return Vec::new();
        };
        let Some(hero) = self.board.entity(hero_id) else {
            return Vec::new();
        };
        let Some(spell) = hero.spells.get(spell_index) else {
            return Vec::new();
        };
        self.valid_targets_for(hero_id, spell)
    }

    /// Objetivos válidos para un lanzamiento (hechizo o pergamino).
    pub fn valid_targets_for(
        &self,
        hero_id: EntityId,
        spell: &crate::entity::shared::Spell,
    ) -> Vec<EntityId> {
        match spell.effect {
            SpellEffect::WrathFire
            | SpellEffect::Fireball
            | SpellEffect::Genie
            | SpellEffect::Stun
            | SpellEffect::Slow
            | SpellEffect::Sleep
            | SpellEffect::WarpWood
            | SpellEffect::DeepSleep
            | SpellEffect::FlyingKick
            | SpellEffect::PrayerLight
            | SpellEffect::Cower => self
                .board
                .living_enemies()
                .into_iter()
                .filter(|enemy| self.board.can_see(hero_id, *enemy))
                .collect(),
            SpellEffect::Valour(_) => {
                // Valentía: cualquier héroe. Cuento Inspirador: todos menos el lanzador.
                let charm = matches!(spell.element, crate::entity::shared::SpellElement::Charm);
                self.board
                    .living_heroes()
                    .into_iter()
                    .filter(|id| {
                        (*id == hero_id || self.board.can_see(hero_id, *id))
                            && (!charm || *id != hero_id)
                    })
                    .collect()
            }
            SpellEffect::HealMajor
            | SpellEffect::Gale
            | SpellEffect::Mist
            | SpellEffect::RockSkin
            | SpellEffect::DemonForm
            | SpellEffect::DarkWings
            | SpellEffect::BearForm
            | SpellEffect::PassWalls
            | SpellEffect::CounterAir
            | SpellEffect::WindPath
            | SpellEffect::Seismic
            | SpellEffect::StoneSkin
            | SpellEffect::FireFists
            | SpellEffect::ShieldParry
            | SpellEffect::KnightChallenge
            | SpellEffect::Vanish
            | SpellEffect::TimeStop
            | SpellEffect::Regression
            | SpellEffect::MirrorImage
            | SpellEffect::FairyReveal
            | SpellEffect::MonkStormEye
            | SpellEffect::MonkSpeakStone
            | SpellEffect::MonkTide
            | SpellEffect::MonkDragonFlight
            | SpellEffect::MonkMountainStrength
            | SpellEffect::MonkWhirlpool => self
                .board
                .living_heroes()
                .into_iter()
                .filter(|id| *id == hero_id || self.board.can_see(hero_id, *id))
                .collect(),
            SpellEffect::HealingSong | SpellEffect::HealingHands => self.board.living_heroes(),
            SpellEffect::Frostbite => {
                let Some(hp) = self.board.entity(hero_id).map(|e| e.position) else {
                    return Vec::new();
                };
                self.board
                    .living_enemies()
                    .into_iter()
                    .filter(|enemy| {
                        self.board
                            .entity(*enemy)
                            .is_some_and(|e| hp.is_orthogonal_adjacent(&e.position))
                    })
                    .collect()
            }
            SpellEffect::IceStorm | SpellEffect::LightningLine => self
                .board
                .living_enemies()
                .into_iter()
                .filter(|enemy| self.board.can_see(hero_id, *enemy))
                .collect(),
            SpellEffect::IceBridge
            | SpellEffect::PsychicRecovery
            | SpellEffect::Skate
            | SpellEffect::Calidez => self
                .board
                .living_heroes()
                .into_iter()
                .filter(|id| *id == hero_id || self.board.can_see(hero_id, *id))
                .collect(),
            SpellEffect::PrayerHeal => self
                .board
                .living_heroes()
                .into_iter()
                .filter(|id| {
                    *id == hero_id
                        || self.board.entity(hero_id).is_some_and(|c| {
                            self.board
                                .entity(*id)
                                .is_some_and(|h| c.position.is_orthogonal_adjacent(&h.position))
                        })
                })
                .collect(),
            SpellEffect::PrayerFury
            | SpellEffect::PrayerRestore
            | SpellEffect::PrayerRighteousness
            | SpellEffect::PrayerJustice
            | SpellEffect::PrayerOration => vec![hero_id],
            SpellEffect::MonkBlazingSpirit => {
                let Some(hp) = self.board.entity(hero_id).map(|e| e.position) else {
                    return Vec::new();
                };
                self.board
                    .living_enemies()
                    .into_iter()
                    .filter(|enemy| {
                        let Some(ep) = self.board.entity(*enemy).map(|e| e.position) else {
                            return false;
                        };
                        let dx = (ep.x - hp.x).abs();
                        let dy = (ep.y - hp.y).abs();
                        let aligned = dx == 0 || dy == 0 || dx == dy;
                        aligned && self.board.can_see(hero_id, *enemy)
                    })
                    .collect()
            }
            SpellEffect::MonkInfernalTouch => {
                let Some(hp) = self.board.entity(hero_id).map(|e| e.position) else {
                    return Vec::new();
                };
                self.board
                    .living_enemies()
                    .into_iter()
                    .filter(|enemy| {
                        self.board
                            .entity(*enemy)
                            .is_some_and(|e| hp.is_orthogonal_adjacent(&e.position))
                    })
                    .collect()
            }
            SpellEffect::HypnoticFire => vec![hero_id],
            SpellEffect::RangerVolley => self
                .board
                .living_enemies()
                .into_iter()
                .filter(|enemy| self.board.can_attack(hero_id, *enemy))
                .collect(),
            SpellEffect::RangerVolleyMulti => {
                let enemies: Vec<_> = self
                    .board
                    .living_enemies()
                    .into_iter()
                    .filter(|enemy| self.board.can_attack(hero_id, *enemy))
                    .collect();
                if enemies.len() >= 3 {
                    enemies
                } else {
                    Vec::new()
                }
            }
            SpellEffect::RangerLethal => vec![hero_id],
        }
    }

    /// Tipo de carta con el que buscar el texto de un hechizo/habilidad.
    fn tipo_carta_lanzable(spell: &crate::entity::shared::Spell) -> &'static str {
        if spell.element.is_ability() {
            "Habilidad"
        } else if spell.element == crate::entity::shared::SpellElement::Scroll {
            "Pergamino de Hechizo"
        } else {
            "Hechizo de Héroe"
        }
    }

    pub fn available_spells(&self) -> Vec<(usize, String, String)> {
        let Some(id) = self.active_hero else {
            return Vec::new();
        };
        self.board
            .entity(id)
            .map(|hero| {
                hero.available_spells()
                    .into_iter()
                    .map(|(index, spell)| {
                        (
                            index,
                            spell.name.clone(),
                            format!(
                                "[{}] {}",
                                spell.element.name(),
                                crate::game::cartas::texto_o_tipo(
                                    &spell.name,
                                    Self::tipo_carta_lanzable(spell),
                                    &spell.description,
                                )
                            ),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Habilidades del héroe activo (tecla propia, separadas de hechizos).
    pub fn available_abilities(&self) -> Vec<(usize, String, String)> {
        let Some(id) = self.active_hero else {
            return Vec::new();
        };
        let Some(hero) = self.board.entity(id) else {
            return Vec::new();
        };
        let abilities: Vec<(usize, String, String)> = hero
            .available_abilities()
            .into_iter()
            .map(|(index, spell)| {
                (
                    index,
                    spell.name.clone(),
                    format!(
                        "[{}] {}",
                        spell.element.name(),
                        crate::game::cartas::texto_o_tipo(
                            &spell.name,
                            Self::tipo_carta_lanzable(spell),
                            &spell.description,
                        )
                    ),
                )
            })
            .collect();
        abilities
            .into_iter()
            .filter(|(index, _, _)| {
                let effect = self
                    .board
                    .entity(id)
                    .and_then(|h| h.spells.get(*index))
                    .map(|s| s.effect);
                if matches!(
                    effect,
                    Some(crate::entity::shared::SpellEffect::RangerVolleyMulti)
                ) {
                    self.valid_ability_targets(*index).len() >= 3
                } else {
                    true
                }
            })
            .collect()
    }

    /// Objetivos válidos para una habilidad (mismo sistema que hechizos).
    pub fn valid_ability_targets(&self, ability_index: usize) -> Vec<EntityId> {
        self.valid_spell_targets(ability_index)
    }

    /// Motivo por el que el héroe activo no puede iniciar un lanzamiento
    /// (acción gastada, magia consumida o casilla compartida). Devuelve `None`
    /// si puede lanzar ahora mismo. Se comprueba antes de mostrar la carta
    /// para no enseñar un hechizo que luego el motor va a bloquear.
    pub fn cast_block_reason(&self) -> Option<String> {
        if self.phase != Phase::HeroTurn {
            return Some("No es el turno de los héroes.".into());
        }
        let hero_id = self.active_hero?;
        let entity = self.board.entity(hero_id)?;
        if !self.turn.can_take_action() {
            let wand_second = !self.turn.turn_over
                && !self.turn.must_leave
                && entity.artifacts.iter().any(|a| a == "varita_magica")
                && entity.spells_cast_this_turn == 1;
            if !wand_second {
                return Some("Ya has realizado tu acción.".into());
            }
        }
        if entity.spell_blocked_turns > 0 {
            return Some(
                "La magia del Héroe ha sido consumida: no puede lanzar hechizos este turno.".into(),
            );
        }
        if let Some(Event::Blocked { reason, .. }) = self.board.sharing_blocked(hero_id) {
            return Some(reason);
        }
        None
    }

    /// Hechizos + pergaminos lanzables (tecla `c`): cada entrada indica si
    /// es hechizo propio o pergamino de un solo uso (vale para no lanzadores).
    pub fn available_casts(&self) -> Vec<(CastKind, usize, String, String)> {
        let Some(id) = self.active_hero else {
            return Vec::new();
        };
        let Some(hero) = self.board.entity(id) else {
            return Vec::new();
        };
        let mut out: Vec<(CastKind, usize, String, String)> = hero
            .available_spells()
            .into_iter()
            .map(|(index, spell)| {
                (
                    CastKind::Spell,
                    index,
                    spell.name.clone(),
                    format!(
                        "[{}] {}",
                        spell.element.name(),
                        crate::game::cartas::texto_o_tipo(
                            &spell.name,
                            Self::tipo_carta_lanzable(spell),
                            &spell.description,
                        )
                    ),
                )
            })
            .collect();
        for (i, name) in hero.scrolls.iter().enumerate() {
            if let Some(spell) = crate::entity::shared::spell::by_name(name) {
                let titulo = crate::game::cartas::titulo_o(&spell.name, &spell.name);
                let texto_base = crate::game::cartas::texto_o_tipo(
                    &spell.name,
                    "Hechizo de Héroe",
                    &spell.description,
                );
                let texto = crate::game::cartas::texto_o_tipo(
                    &spell.name,
                    "Pergamino de Hechizo",
                    texto_base,
                );
                out.push((
                    CastKind::Scroll,
                    i,
                    format!("{titulo} (pergamino)"),
                    format!("[Pergamino, un uso] {texto}"),
                ));
            }
        }
        out
    }

    /// Objetivos válidos para una entrada del menú de lanzamiento.
    /// Puertas cerradas que el Genio puede abrir (opciones extra del menú de objetivo).
    pub fn genie_door_targets(&self, kind: CastKind, index: usize) -> Vec<(i32, i32, u8, String)> {
        if kind != CastKind::Spell {
            return Vec::new();
        }
        let Some(hero_id) = self.active_hero else {
            return Vec::new();
        };
        let Some(hero) = self.board.entity(hero_id) else {
            return Vec::new();
        };
        let Some(spell) = hero.spells.get(index) else {
            return Vec::new();
        };
        if spell.effect != crate::entity::shared::SpellEffect::Genie
            || hero.spell_used.get(index).copied().unwrap_or(true)
        {
            return Vec::new();
        }
        let mut out = Vec::new();
        for door in &self.board.map.doors {
            if !door.open && !door.secret {
                let (nx, ny) = crate::map::Map::edge_neighbor(door.x, door.y, door.dir);
                out.push((
                    door.x,
                    door.y,
                    door.dir,
                    format!(
                        "Abrir puerta entre ({},{}) y ({},{})",
                        door.x, door.y, nx, ny
                    ),
                ));
            }
        }
        for y in 0..self.board.map.height as i32 {
            for x in 0..self.board.map.width as i32 {
                if matches!(
                    self.board.map.tile_at(x, y),
                    Some(crate::map::Tile::Door { open: false })
                ) && !out
                    .iter()
                    .any(|(ox, oy, od, _)| *ox == x && *oy == y && *od == 2)
                {
                    out.push((x, y, 2, format!("Abrir puerta en ({x},{y})")));
                }
            }
        }
        out
    }

    pub fn valid_cast_targets(&self, kind: CastKind, index: usize) -> Vec<EntityId> {
        let Some(hero_id) = self.active_hero else {
            return Vec::new();
        };
        let Some(hero) = self.board.entity(hero_id) else {
            return Vec::new();
        };
        let spell = match kind {
            CastKind::Spell => hero.spells.get(index).cloned(),
            CastKind::Scroll => hero
                .scrolls
                .get(index)
                .and_then(|n| crate::entity::shared::spell::by_name(n)),
        };
        let Some(spell) = spell else {
            return Vec::new();
        };
        self.valid_targets_for(hero_id, &spell)
    }

    pub fn phase_text(&self) -> String {
        match self.phase {
            Phase::HeroTurn => "Turno de los héroes".into(),
            Phase::EnemyTurn => "Turno de Zargon".into(),
            Phase::Shop => "Entre misiones: la tienda".into(),
            Phase::EventChoice => "Evento de mazmorra: elige una opción".into(),
            Phase::MissionChoice => "Elige el siguiente camino de la campaña".into(),
            Phase::Victory => "¡Campaña completada!".into(),
            Phase::Defeat => "Misión fallida".into(),
        }
    }

    /// Resumen agregado de la misión actual para la pantalla de fin de misión.
    pub fn mission_summary(&self) -> MissionSummary {
        let map = &self.board.map;
        let mut walkable = 0u32;
        let mut seen = 0u32;
        for y in 0..map.height {
            for x in 0..map.width {
                if matches!(
                    map.tile_at(x as i32, y as i32),
                    Some(crate::map::Tile::Wall) | Some(crate::map::Tile::Blocked)
                ) {
                    continue;
                }
                walkable += 1;
                if map.visible[y][x] {
                    seen += 1;
                }
            }
        }
        let explored_percent = (seen * 100).checked_div(walkable).unwrap_or(100).min(100);
        let traps_remaining = map
            .tiles
            .iter()
            .filter(|tile| matches!(tile, crate::map::Tile::Trap { active: true, .. }))
            .count() as u32
            + map
                .furniture
                .iter()
                .filter(|furniture| furniture.trap.as_ref().is_some_and(|trap| trap.active))
                .count() as u32;
        MissionSummary {
            mission: self.mission_name(),
            rounds: self.round,
            explored_percent,
            steps: self.stats.steps,
            monsters_killed: self.stats.monsters_killed,
            monsters_remaining: self.board.living_enemies().len() as u32,
            traps_triggered: self.stats.traps_triggered,
            traps_disarmed: self.stats.traps_disarmed,
            traps_remaining,
            secret_doors_found: self.stats.secret_doors_found,
            gold_found: self.stats.gold_found,
            objects_found: self.stats.objects_found,
            damage_dealt: self.stats.damage_dealt,
            damage_taken: self.stats.damage_taken,
            heroes_alive: self.board.living_heroes().len() as u32,
            heroes_lost: self.stats.heroes_lost,
        }
    }

    fn commit(&mut self, events: Vec<Event>) {
        let mut events = events;
        self.board.refresh_sigmar_buffs();
        events.extend(self.board.resolve_dark_wings_teleports());
        if self.suppress_stats_once {
            self.suppress_stats_once = false;
        } else {
            for event in &events {
                self.stats.record(event);
            }
        }
        for event in &events {
            self.log.push(LogEntry {
                text: event.text(),
                tone: event.tone(),
            });
        }
        if self.log.len() > 500 {
            let drain = self.log.len() - 500;
            self.log.drain(0..drain);
        }
        self.events = events;
    }
}
