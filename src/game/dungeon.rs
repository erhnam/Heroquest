//! Mazo de Eventos de Mazmorra (regla opcional).
//!
//! Al final de cada ronda completa, en el turno de Zargon, si no queda ningún
//! monstruo vivo en el tablero se tira 1d6. Con 5-6 se roba una carta y se
//! resuelve. Algunas cartas piden una decisión al jugador: en ese caso la
//! partida queda en `Phase::EventChoice` hasta que llega `Action::ResolveEvent`.
//!
//! Reglas y listado de cartas: `docs/eventos.md`.

use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

use crate::dice::{DiceFace, roll_attack_faces, roll_defense_faces, roll_movement_faces};
use crate::entity::shared::{SpellElement, modifier::Duration, weapon};
use crate::entity::{EntityId, Position};
use crate::game::event::Event;
use crate::game::state::{GameState, Phase};
use crate::map::Tile;

/// Las 46 cartas del mazo de eventos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DungeonCard {
    Food,
    Ambush,
    Ancestors,
    KindGhost,
    RockTrap,
    CollapsedWall,
    DemonicPact,
    Massacre,
    Madness,
    Panic,
    Terror,
    Turbulence,
    DoubleTrouble,
    Earthquake,
    KindFairy,
    HelpfulGhost,
    HungryRats,
    InfernalHeat,
    LethalStench,
    LooseStone,
    LooseStoneSurprise,
    NoisyMonsters,
    Mimic,
    FairyMischief,
    MonsterPatrol,
    Mushroom,
    MysteryPotion,
    Phantasmagoria,
    PoisonGas,
    RabidRats,
    RestlessDead,
    SleepingDart,
    SurpriseAttack,
    AncientKing,
    GoblinApprentice,
    GoblinThief,
    HiredThugs,
    Hunters,
    Assassins,
    Assassin,
    TooCalm,
    TrapMap,
    TreasureMap,
    UnnaturalCold,
    VampireBat,
    WindsOfMagic,
}

impl DungeonCard {
    pub const ALL: [DungeonCard; 46] = [
        DungeonCard::Food,
        DungeonCard::Ambush,
        DungeonCard::Ancestors,
        DungeonCard::KindGhost,
        DungeonCard::RockTrap,
        DungeonCard::CollapsedWall,
        DungeonCard::DemonicPact,
        DungeonCard::Massacre,
        DungeonCard::Madness,
        DungeonCard::Panic,
        DungeonCard::Terror,
        DungeonCard::Turbulence,
        DungeonCard::DoubleTrouble,
        DungeonCard::Earthquake,
        DungeonCard::KindFairy,
        DungeonCard::HelpfulGhost,
        DungeonCard::HungryRats,
        DungeonCard::InfernalHeat,
        DungeonCard::LethalStench,
        DungeonCard::LooseStone,
        DungeonCard::LooseStoneSurprise,
        DungeonCard::NoisyMonsters,
        DungeonCard::Mimic,
        DungeonCard::FairyMischief,
        DungeonCard::MonsterPatrol,
        DungeonCard::Mushroom,
        DungeonCard::MysteryPotion,
        DungeonCard::Phantasmagoria,
        DungeonCard::PoisonGas,
        DungeonCard::RabidRats,
        DungeonCard::RestlessDead,
        DungeonCard::SleepingDart,
        DungeonCard::SurpriseAttack,
        DungeonCard::AncientKing,
        DungeonCard::GoblinApprentice,
        DungeonCard::GoblinThief,
        DungeonCard::HiredThugs,
        DungeonCard::Hunters,
        DungeonCard::Assassins,
        DungeonCard::Assassin,
        DungeonCard::TooCalm,
        DungeonCard::TrapMap,
        DungeonCard::TreasureMap,
        DungeonCard::UnnaturalCold,
        DungeonCard::VampireBat,
        DungeonCard::WindsOfMagic,
    ];

    pub fn name(self) -> &'static str {
        match self {
            DungeonCard::Food => "Comida Abandonada",
            DungeonCard::Ambush => "Emboscada",
            DungeonCard::Ancestors => "Inspiración de los Ancestros",
            DungeonCard::KindGhost => "Fantasma Benévolo",
            DungeonCard::RockTrap => "Trampa de la Roca",
            DungeonCard::CollapsedWall => "Muro Derrumbado",
            DungeonCard::DemonicPact => "Trato Demoníaco",
            DungeonCard::Massacre => "Masacre en la Mazmorra",
            DungeonCard::Madness => "Locura de la Mazmorra",
            DungeonCard::Panic => "Pánico de la Mazmorra",
            DungeonCard::Terror => "Terror de la Mazmorra",
            DungeonCard::Turbulence => "Turbulencia en la Mazmorra",
            DungeonCard::DoubleTrouble => "Doble Problema",
            DungeonCard::Earthquake => "Terremoto",
            DungeonCard::KindFairy => "Hada Amable",
            DungeonCard::HelpfulGhost => "Fantasma Servicial",
            DungeonCard::HungryRats => "Enjambre de Ratas Hambrientas",
            DungeonCard::InfernalHeat => "Calor Infernal",
            DungeonCard::LethalStench => "Hedor Letal",
            DungeonCard::LooseStone => "Piedra Suelta",
            DungeonCard::LooseStoneSurprise => "Piedra Suelta, con Sorpresa",
            DungeonCard::NoisyMonsters => "Monstruos Ruidosos",
            DungeonCard::Mimic => "Mímico",
            DungeonCard::FairyMischief => "Hada Travesura",
            DungeonCard::MonsterPatrol => "Patrulla de Monstruos",
            DungeonCard::Mushroom => "Hongo Misterioso",
            DungeonCard::MysteryPotion => "Poción Misteriosa",
            DungeonCard::Phantasmagoria => "Fantasmagoría",
            DungeonCard::PoisonGas => "Trampa de Gas Venenoso",
            DungeonCard::RabidRats => "Enjambre de Ratas Rabiosas",
            DungeonCard::RestlessDead => "Muertos Inquietos",
            DungeonCard::SleepingDart => "Trampa de Dardo Adormecedor",
            DungeonCard::SurpriseAttack => "Ataque Sorpresa",
            DungeonCard::AncientKing => "El Rey Antiguo",
            DungeonCard::GoblinApprentice => "El Aprendiz Goblin",
            DungeonCard::GoblinThief => "El Goblin Ladrón",
            DungeonCard::HiredThugs => "Matones Contratados",
            DungeonCard::Hunters => "Los Cazadores",
            DungeonCard::Assassins => "Los Asesinos",
            DungeonCard::Assassin => "El Asesino",
            DungeonCard::TooCalm => "Demasiada Calma",
            DungeonCard::TrapMap => "Mapa de Trampas",
            DungeonCard::TreasureMap => "Mapa del Tesoro",
            DungeonCard::UnnaturalCold => "Frío Antinatural",
            DungeonCard::VampireBat => "Murciélago Vampiro",
            DungeonCard::WindsOfMagic => "Vientos de Magia",
        }
    }

    pub fn text(self) -> &'static str {
        match self {
            DungeonCard::Food => {
                "Un héroe al azar encuentra un asado abandonado. Puede comerlo (1d6: 1-2 pierde 1 PC; 3 nada; 4-6 recupera 2 PC) o pasarlo."
            }
            DungeonCard::Ambush => {
                "Aparecen tantos monstruos errantes como héroes, cada uno en una zona distinta, y actúan de inmediato."
            }
            DungeonCard::Ancestors => {
                "Un héroe al azar recibe la inspiración de sus ancestros y elige una bendición."
            }
            DungeonCard::KindGhost => {
                "El espíritu de un héroe antiguo bendice al grupo: todos recuperan 1 PC y 1 PM perdidos."
            }
            DungeonCard::RockTrap => {
                "Una roca rueda por la zona con más héroes: cada uno pierde 1 PC salvo que saque 5-6 con 1d6."
            }
            DungeonCard::CollapsedWall => {
                "Una pared se derrumba y crea un nuevo pasaje hacia otra zona."
            }
            DungeonCard::DemonicPact => {
                "Una aparición ofrece un pacto a un héroe al azar: reduce 1 su PM máximo a cambio de fuerza, riqueza o poder."
            }
            DungeonCard::Massacre => {
                "Hasta el final de la misión, todos los héroes y monstruos tiran +1 dado de ataque."
            }
            DungeonCard::Madness => {
                "Zargon controla a un héroe al azar este turno y lo usa como si fuera un monstruo."
            }
            DungeonCard::Panic => {
                "Un héroe al azar tira tantos dados rojos como PM tenga; si no saca ningún 6, pierde 1 PM."
            }
            DungeonCard::Terror => {
                "Cada héroe tira tantos dados rojos como PM tenga; quien no saque ningún 6 pierde 1 PM."
            }
            DungeonCard::Turbulence => {
                "Desde ahora los eventos ocurren con 4 o más en el dado. Conserva esta carta y roba otra inmediatamente."
            }
            DungeonCard::DoubleTrouble => {
                "Roba inmediatamente dos cartas más del mazo y resuélvelas en orden."
            }
            DungeonCard::Earthquake => {
                "La mazmorra tiembla: todos pierden 1 PC salvo que un héroe sacrifique un hechizo de tierra."
            }
            DungeonCard::KindFairy => {
                "Un hada ofrece a un héroe al azar curar todos sus PC y PM perdidos a cambio de 100 monedas de oro."
            }
            DungeonCard::HelpfulGhost => {
                "El espíritu de un aventurero revela la ubicación exacta del objetivo principal de la misión."
            }
            DungeonCard::HungryRats => {
                "Cada héroe pierde 1 PC salvo que saque un escudo blanco con sus dados de defensa."
            }
            DungeonCard::InfernalHeat => {
                "Un calor sofocante hace que todos pierdan 1 PC salvo que un héroe sacrifique un hechizo de agua."
            }
            DungeonCard::LethalStench => {
                "Un miasma pestilente hace que todos pierdan 1 PC salvo que un héroe sacrifique un hechizo de aire."
            }
            DungeonCard::LooseStone => {
                "Un héroe al azar tropieza: tira un dado menos para moverse el resto de la misión (mínimo 1)."
            }
            DungeonCard::LooseStoneSurprise => {
                "Un héroe al azar se tuerce el tobillo (-1 dado de movimiento) y encuentra un arma bajo la piedra."
            }
            DungeonCard::NoisyMonsters => {
                "Zargon revela cuántos monstruos hay en una zona aún sin explorar."
            }
            DungeonCard::Mimic => {
                "Un mueble cobra vida: sillas y cofres usan estadísticas de zombi; el resto, de momia."
            }
            DungeonCard::FairyMischief => {
                "Cada héroe tira dados rojos igual a sus PM; sin ningún 6, pierde la mitad de su oro."
            }
            DungeonCard::MonsterPatrol => {
                "Dos monstruos errantes aparecen en una zona sin héroes y actúan de inmediato."
            }
            DungeonCard::Mushroom => {
                "Un héroe al azar come un hongo y tira 1d6: 1 pierde 1 PM y 1 PC pero recupera un hechizo; 2 pierde 1 PC y recupera 1 PM; 3 pierde 1 PM y recupera 1 PC; 4 recupera 1 PM y 1 PC; 5 cura todo; 6 +1 PM máximo permanente."
            }
            DungeonCard::MysteryPotion => {
                "Un héroe al azar bebe una poción y tira 1d6: 1 pierde 1 PC pero +1 ataque; 2 nada; 3 recupera 1 PM y 1 PC; 4 +1 dado de movimiento; 5 cura todo; 6 +1 PC máximo permanente."
            }
            DungeonCard::Phantasmagoria => {
                "Ilusiones engañosas rodean al grupo: todos pierden 1 PM salvo que un héroe sacrifique cualquier hechizo."
            }
            DungeonCard::PoisonGas => {
                "Todos pierden 1 PC salvo que un enano (u otro héroe con herramientas) desactive la trampa."
            }
            DungeonCard::RabidRats => {
                "Cada héroe pierde 1 PC salvo que saque 2 escudos blancos con sus dados de defensa."
            }
            DungeonCard::RestlessDead => {
                "Tres casillas visibles se convierten en fosos y de cada uno emerge un esqueleto que actúa de inmediato."
            }
            DungeonCard::SleepingDart => {
                "Un héroe al azar necesita 2 escudos blancos o pierde su siguiente turno."
            }
            DungeonCard::SurpriseAttack => {
                "Zargon abre una puerta cerrada y juega de inmediato todos los monstruos de esa zona."
            }
            DungeonCard::AncientKing => {
                "Una casilla visible se derrumba en un foso del que surge una momia de 4 PC; al morir deja 100 monedas."
            }
            DungeonCard::GoblinApprentice => {
                "Un goblin se convierte en aprendiz de un héroe al azar y le ayuda a defenderse."
            }
            DungeonCard::GoblinThief => {
                "Cada héroe ataca a un goblin ladrón: cada calavera hace caer 2d6 monedas de oro."
            }
            DungeonCard::HiredThugs => {
                "Tres orcos aparecen en la entrada y actúan de inmediato; cada uno lleva 3d6 monedas."
            }
            DungeonCard::Hunters => {
                "Dos abominaciones aparecen en la entrada y actúan de inmediato."
            }
            DungeonCard::Assassins => {
                "Cuatro goblins con dagas aparecen en la entrada y actúan de inmediato."
            }
            DungeonCard::Assassin => {
                "Un temible guerrero con ballesta aparece en la entrada y actúa; al morir suelta la ballesta."
            }
            DungeonCard::TooCalm => {
                "Desde ahora los eventos solo ocurren con 6, pero se roban tres cartas por activación. Conserva esta carta."
            }
            DungeonCard::TrapMap => {
                "Un mapa rústico revela la ubicación exacta de una trampa aún no descubierta."
            }
            DungeonCard::TreasureMap => {
                "Revela la ubicación exacta del tesoro más grande de la misión."
            }
            DungeonCard::UnnaturalCold => {
                "Un frío helador hace que todos pierdan 1 PC salvo que un héroe sacrifique un hechizo de fuego."
            }
            DungeonCard::VampireBat => {
                "Un murciélago gigante ataca a un héroe al azar con 3 dados de ataque y luego huye."
            }
            DungeonCard::WindsOfMagic => {
                "Vientos mágicos permiten que cada héroe recupere una carta de hechizo ya utilizada."
            }
        }
    }

    /// ¿La carta tira dados al resolverse? (para etiquetar el botón).
    pub fn needs_roll(self) -> bool {
        !matches!(
            self,
            DungeonCard::Ancestors
                | DungeonCard::KindGhost
                | DungeonCard::CollapsedWall
                | DungeonCard::DemonicPact
                | DungeonCard::Massacre
                | DungeonCard::Turbulence
                | DungeonCard::DoubleTrouble
                | DungeonCard::KindFairy
                | DungeonCard::HelpfulGhost
                | DungeonCard::LooseStone
                | DungeonCard::LooseStoneSurprise
                | DungeonCard::NoisyMonsters
                | DungeonCard::GoblinApprentice
                | DungeonCard::HiredThugs
                | DungeonCard::Hunters
                | DungeonCard::Assassins
                | DungeonCard::Assassin
                | DungeonCard::TooCalm
                | DungeonCard::TrapMap
                | DungeonCard::TreasureMap
                | DungeonCard::WindsOfMagic
                | DungeonCard::Earthquake
                | DungeonCard::InfernalHeat
                | DungeonCard::LethalStench
                | DungeonCard::UnnaturalCold
                | DungeonCard::Phantasmagoria
        )
    }

    /// Opciones si la carta pide una decisión al jugador.
    pub fn options(self) -> Option<&'static [&'static str]> {
        const FOOD: &[&str] = &["Comer", "Pasar"];
        const ANCESTORS: &[&str] = &[
            "Recuperar 1 hechizo usado",
            "Recuperar 2 PC",
            "+1 dado de ataque (misión)",
            "+1 dado de defensa (misión)",
        ];
        const PACT: &[&str] = &[
            "Aceptar: +1 PC máximo y cura total",
            "Aceptar: 1.000 monedas de oro",
            "Aceptar: arma mágica",
            "Rechazar el pacto",
        ];
        const FAIRY: &[&str] = &["Pagar 100 monedas de oro", "Rechazar"];
        match self {
            DungeonCard::Food => Some(FOOD),
            DungeonCard::Ancestors => Some(ANCESTORS),
            DungeonCard::DemonicPact => Some(PACT),
            DungeonCard::KindFairy => Some(FAIRY),
            _ => None,
        }
    }
}

/// Estado del mazo: robo, descarte, umbral y cartas persistentes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DungeonDeck {
    pub enabled: bool,
    pub draw: Vec<DungeonCard>,
    pub discard: Vec<DungeonCard>,
    /// Umbral del dado (5-6 por defecto; 4 con Turbulencia; 6 con Calma).
    pub threshold: u8,
    /// Cartas robadas por activación (1 por defecto; 3 con Demasiada Calma).
    pub cards_per_activation: u8,
    #[serde(default)]
    pub turbulence: bool,
    #[serde(default)]
    pub too_calm: bool,
    #[serde(default)]
    pub shuffled: bool,
}

impl Default for DungeonDeck {
    fn default() -> Self {
        Self {
            enabled: false,
            draw: DungeonCard::ALL.to_vec(),
            discard: Vec::new(),
            threshold: 5,
            cards_per_activation: 1,
            turbulence: false,
            too_calm: false,
            shuffled: false,
        }
    }
}

impl DungeonDeck {
    pub fn new() -> Self {
        Self::default()
    }

    fn shuffle(&mut self, dice: &mut dyn crate::dice::Dice) {
        for i in (1..self.draw.len()).rev() {
            let j = ((dice.d6() as usize) * 6 + dice.d6() as usize) % (i + 1);
            self.draw.swap(i, j);
        }
        self.shuffled = true;
    }

    fn draw(&mut self, dice: &mut dyn crate::dice::Dice) -> Option<DungeonCard> {
        if self.draw.is_empty() {
            if self.discard.is_empty() {
                return None;
            }
            self.draw = std::mem::take(&mut self.discard);
            self.shuffle(dice);
        }
        self.draw.pop().inspect(|&card| {
            // Las cartas persistentes se quedan a la vista, no al descarte.
            if !matches!(card, DungeonCard::Turbulence | DungeonCard::TooCalm) {
                self.discard.push(card);
            }
        })
    }
}

/// Carta pendiente de resolución. `current` es la que espera una decisión.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingEvent {
    pub queue: VecDeque<DungeonCard>,
    pub current: Option<DungeonCard>,
}

impl PendingEvent {
    fn new(cards: Vec<DungeonCard>) -> Self {
        Self {
            queue: VecDeque::from(cards),
            current: None,
        }
    }
}

impl GameState {
    /// Activa el mazo al empezar la partida (baraja la primera vez).
    pub fn set_dungeon_events(&mut self, enabled: bool) {
        self.dungeon.enabled = enabled;
        if enabled && !self.dungeon.shuffled {
            self.dungeon.shuffle(&mut *self.dice);
        }
    }

    /// Se llama al terminar la ronda de Zargon. Devuelve true si hay que
    /// esperar una decisión (o la partida ha terminado).
    pub(crate) fn trigger_dungeon_event(&mut self, events: &mut Vec<Event>) -> bool {
        // Solo cuentan los monstruos descubiertos (a la vista). Los que
        // siguen ocultos tras la niebla no impiden el evento.
        if !self.dungeon.enabled || self.board.has_visible_enemies() {
            return false;
        }
        let roll = self.dice.d6();
        let threshold = self.dungeon.threshold;
        events.push(Event::DungeonEventCheck {
            round: self.round,
            roll,
            threshold,
            drawn: roll >= threshold,
        });
        if roll < threshold {
            return false;
        }
        let count = self.dungeon.cards_per_activation.max(1);
        let mut cards = Vec::new();
        for _ in 0..count {
            if let Some(card) = self.dungeon.draw(&mut *self.dice) {
                cards.push(card);
            }
        }
        if cards.is_empty() {
            return false;
        }
        self.pending_event = Some(PendingEvent::new(cards));
        self.advance_pending_event(events)
    }

    fn queue_extra_cards(&mut self, count: usize) {
        let mut extra = Vec::new();
        for _ in 0..count {
            if let Some(card) = self.dungeon.draw(&mut *self.dice) {
                extra.push(card);
            }
        }
        if let Some(pending) = self.pending_event.as_mut() {
            for card in extra.into_iter().rev() {
                pending.queue.push_front(card);
            }
        }
    }

    /// Resuelve cartas en orden hasta que no quede ninguna o una pida decisión.
    #[allow(clippy::never_loop)]
    fn advance_pending_event(&mut self, events: &mut Vec<Event>) -> bool {
        loop {
            let card = {
                let Some(pending) = self.pending_event.as_mut() else {
                    break;
                };
                match pending.current.take().or_else(|| pending.queue.pop_front()) {
                    Some(card) => card,
                    None => break,
                }
            };
            // Todas las cartas se muestran antes de resolverse: el jugador
            // pulsa Continuar (o elige una opción) y entonces se tira lo que
            // haga falta.
            if let Some(pending) = self.pending_event.as_mut() {
                pending.current = Some(card);
            }
            self.phase = Phase::EventChoice;
            events.push(if self.event_card_options(card).is_some() {
                Event::DungeonEventChoice { card }
            } else {
                Event::DungeonEventShow { card }
            });
            return true;
        }
        self.pending_event = None;
        self.phase = Phase::HeroTurn;
        self.hero_cursor = 0;
        self.start_or_enemy(events);
        false
    }

    /// Aplica la decisión del jugador a la carta pendiente.
    pub(crate) fn resolve_event_choice(&mut self, choice: usize, events: &mut Vec<Event>) {
        let Some(card) = self
            .pending_event
            .as_mut()
            .and_then(|pending| pending.current.take())
        else {
            events.push(Event::Info("No hay ningún evento pendiente.".into()));
            return;
        };
        let outcome = self.resolve_dungeon_card(card, choice, events);
        events.push(Event::DungeonEventCard { card, outcome });
        if self.is_finished() {
            return;
        }
        self.advance_pending_event(events);
    }

    // ------------------------------------------------------------------
    // Utilidades de resolución
    // ------------------------------------------------------------------

    fn alive_hero_ids(&self) -> Vec<EntityId> {
        self.board.living_heroes()
    }

    fn random_hero(&mut self) -> Option<EntityId> {
        let heroes = self.alive_hero_ids();
        if heroes.is_empty() {
            return None;
        }
        let i = (self.dice.d6() as usize - 1) % heroes.len();
        Some(heroes[i])
    }

    fn hero_name(&self, id: EntityId) -> String {
        self.board
            .entity(id)
            .map(|e| e.name().to_string())
            .unwrap_or_else(|| "Héroe".to_string())
    }

    fn heal_hero(&mut self, id: EntityId, body: u8, mind: u8) {
        if let Some(hero) = self.board.entity_mut(id) {
            hero.heal(body);
            if mind > 0 {
                hero.vitality.mind = (hero.vitality.mind + mind).min(hero.vitality.max_mind);
            }
        }
    }

    fn full_heal(&mut self, id: EntityId) {
        if let Some(hero) = self.board.entity_mut(id) {
            hero.vitality.body = hero.vitality.max_body;
            hero.vitality.mind = hero.vitality.max_mind;
        }
    }

    fn lose_body(&mut self, id: EntityId, amount: u8) {
        if let Some(hero) = self.board.entity_mut(id) {
            hero.vitality.lose_body(amount);
        }
    }

    fn lose_mind(&mut self, id: EntityId, amount: u8) {
        if let Some(hero) = self.board.entity_mut(id) {
            hero.take_mind_damage(amount);
        }
    }

    fn recover_spell(&mut self, id: EntityId) -> Option<String> {
        let hero = self.board.entity_mut(id)?;
        for (i, used) in hero.spell_used.iter_mut().enumerate() {
            if *used && let Some(spell) = hero.spells.get(i) {
                let name = spell.name.clone();
                *used = false;
                return Some(name);
            }
        }
        None
    }

    /// Hechizos disponibles para sacrificar, uno por héroe (el primero que
    /// encaje con el elemento; `None` = cualquier hechizo).
    fn sacrifice_candidates(
        &self,
        element: Option<SpellElement>,
    ) -> Vec<(EntityId, usize, String, String)> {
        let mut out = Vec::new();
        for id in self.alive_hero_ids() {
            let Some(hero) = self.board.entity(id) else {
                continue;
            };
            let found = hero
                .spells
                .iter()
                .enumerate()
                .find(|(i, spell)| {
                    !hero.spell_used.get(*i).copied().unwrap_or(true)
                        && element.is_none_or(|e| spell.element == e)
                })
                .map(|(i, spell)| (i, spell.name.clone()));
            if let Some((index, spell)) = found {
                out.push((id, index, hero.name().to_string(), spell));
            }
        }
        out
    }

    /// Opciones de una carta: las fijas o las de sacrificio según los
    /// hechizos disponibles del grupo. `None` = solo Continuar.
    pub fn event_card_options(&self, card: DungeonCard) -> Option<Vec<String>> {
        if let Some(options) = card.options() {
            return Some(options.iter().map(|s| s.to_string()).collect());
        }
        let element = match card {
            DungeonCard::Earthquake => Some(SpellElement::Earth),
            DungeonCard::InfernalHeat => Some(SpellElement::Water),
            DungeonCard::LethalStench => Some(SpellElement::Air),
            DungeonCard::UnnaturalCold => Some(SpellElement::Fire),
            DungeonCard::Phantasmagoria => None,
            _ => return None,
        };
        let candidates = self.sacrifice_candidates(element);
        if candidates.is_empty() {
            return None;
        }
        let mut options = vec!["No sacrificar (sufrir el efecto)".to_string()];
        for (_, _, hero, spell) in candidates {
            options.push(format!("Sacrificar {spell} ({hero})"));
        }
        Some(options)
    }

    fn sacrifice_by_choice(
        &mut self,
        element: Option<SpellElement>,
        choice: usize,
    ) -> Option<(String, String)> {
        if choice == 0 {
            return None;
        }
        let candidates = self.sacrifice_candidates(element);
        let (id, index, hero, spell) = candidates.get(choice - 1)?.clone();
        if let Some(entity) = self.board.entity_mut(id)
            && let Some(used) = entity.spell_used.get_mut(index)
        {
            *used = true;
        }
        Some((hero, spell))
    }

    fn roll_red(&mut self, count: u8) -> Vec<u8> {
        roll_movement_faces(&mut *self.dice, count.max(1))
    }

    fn roll_defense(&mut self, id: EntityId) -> (Vec<DiceFace>, u8) {
        let (count, is_hero) = self
            .board
            .entity(id)
            .map(|e| (e.defense_dice(), e.is_hero()))
            .unwrap_or((1, true));
        let faces = roll_defense_faces(&mut *self.dice, count, is_hero);
        let blocks = faces.iter().filter(|f| f.is_white()).count() as u8;
        (faces, blocks)
    }

    fn free_cells(&self, visible_only: bool) -> Vec<Position> {
        let mut cells = Vec::new();
        for y in 0..self.board.map.height as i32 {
            for x in 0..self.board.map.width as i32 {
                if !self.board.map.is_walkable(x, y)
                    || self.board.is_tile_occupied(x, y, None)
                    || self.board.blocking_furniture_at(x, y).is_some()
                {
                    continue;
                }
                if visible_only && !self.board.map.is_visible(x, y) {
                    continue;
                }
                cells.push(Position::new(x, y));
            }
        }
        cells
    }

    fn pick_free_cell(&mut self, visible_only: bool) -> Option<Position> {
        let cells = self.free_cells(visible_only);
        if cells.is_empty() {
            return None;
        }
        let i = ((self.dice.d6() as usize) * 6 + self.dice.d6() as usize) % cells.len();
        Some(cells[i])
    }

    fn rooms_with_heroes(&self) -> Vec<u32> {
        self.alive_hero_ids()
            .into_iter()
            .filter_map(|id| {
                self.board
                    .entity(id)
                    .map(|e| self.board.map.room_id_at(e.position.x, e.position.y))
            })
            .collect()
    }

    fn pick_cell_away_from_heroes(&mut self) -> Option<Position> {
        let hero_rooms = self.rooms_with_heroes();
        let cells: Vec<Position> = self
            .free_cells(false)
            .into_iter()
            .filter(|p| {
                let room = self.board.map.room_id_at(p.x, p.y);
                !hero_rooms.contains(&room)
            })
            .collect();
        if cells.is_empty() {
            return None;
        }
        let i = ((self.dice.d6() as usize) * 6 + self.dice.d6() as usize) % cells.len();
        Some(cells[i])
    }

    /// Casilla libre junto a la entrada/escalera para los monstruos que
    /// "aparecen en la entrada". Si las escaleras están ocupadas por los
    /// héroes, usa las casillas visibles de alrededor (hasta radio 3).
    fn entrance_cell(&mut self) -> Option<Position> {
        let mut origins: Vec<Position> = self
            .board
            .map
            .stairs()
            .into_iter()
            .map(|(x, y)| Position::new(x, y))
            .collect();
        origins.extend(
            self.board
                .map
                .hero_spawns
                .iter()
                .map(|(x, y)| Position::new(*x, *y)),
        );
        if origins.is_empty() {
            origins.extend(
                self.alive_hero_ids()
                    .into_iter()
                    .filter_map(|id| self.board.position_of(id)),
            );
        }
        for radius in 0i32..=3 {
            let mut cells = Vec::new();
            for origin in &origins {
                for dy in -radius..=radius {
                    for dx in -radius..=radius {
                        if dx.abs() + dy.abs() != radius {
                            continue;
                        }
                        let pos = origin.offset(dx, dy);
                        if !self.board.map.in_bounds(pos.x, pos.y)
                            || !self.board.map.is_walkable(pos.x, pos.y)
                            || self.board.is_tile_occupied(pos.x, pos.y, None)
                            || self.board.blocking_furniture_at(pos.x, pos.y).is_some()
                        {
                            continue;
                        }
                        if !cells.contains(&pos) {
                            cells.push(pos);
                        }
                    }
                }
            }
            // Prefiere casillas ya visibles para que la aparición se vea.
            let visible_cells: Vec<Position> = cells
                .iter()
                .copied()
                .filter(|p| self.board.map.is_visible(p.x, p.y))
                .collect();
            let pool = if visible_cells.is_empty() {
                &cells
            } else {
                &visible_cells
            };
            if !pool.is_empty() {
                let i = ((self.dice.d6() as usize) * 6 + self.dice.d6() as usize) % pool.len();
                return Some(pool[i]);
            }
        }
        self.pick_free_cell(false)
    }

    fn spawn_card_enemy(
        &mut self,
        race: &str,
        pos: Position,
        loot_gold: u32,
        loot_weapon: Option<crate::entity::shared::Weapon>,
        events: &mut Vec<Event>,
    ) -> Option<EntityId> {
        let room = self.board.map.room_id_at(pos.x, pos.y);
        let mut enemy = crate::entity::enemy::new_enemy(race, "Minion", None, pos, room);
        enemy.active = true;
        enemy.loot_gold = loot_gold;
        enemy.loot_weapon = loot_weapon;
        let name = enemy.name().to_string();
        let id = self.board.add_entity(enemy);
        // Las apariciones deben verse: marca la casilla y activa la sala.
        self.board.map.mark_visible(pos.x, pos.y);
        if room > 0 {
            self.board.activate_room_at(room, pos);
        }
        events.push(Event::WanderingMonster {
            enemy: id,
            name,
            pos,
        });
        Some(id)
    }

    fn wandering_race(&self) -> String {
        self.board
            .wandering
            .first()
            .cloned()
            .unwrap_or_else(|| "Goblin".to_string())
    }

    fn monsters_act(&mut self, events: &mut Vec<Event>) {
        events.extend(self.board.enemy_turn(&mut *self.dice));
    }

    fn random_weapon(&mut self) -> crate::entity::shared::Weapon {
        const NAMES: [&str; 6] = [
            "Espada Ancha",
            "Hacha de Batalla",
            "Ballesta",
            "Arco",
            "Estoque",
            "Bastón",
        ];
        let i = (self.dice.d6() as usize - 1) % NAMES.len();
        weapon::by_name(NAMES[i]).unwrap_or_else(weapon::short_sword)
    }

    fn give_weapon(&mut self, id: EntityId, weapon: crate::entity::shared::Weapon) -> String {
        let name = weapon.name.clone();
        if let Some(hero) = self.board.entity_mut(id) {
            hero.weapons.push(weapon.clone());
            if hero.weapon.is_none() {
                hero.weapon = Some(weapon);
            }
        }
        name
    }

    fn add_attack_modifier(&mut self, id: EntityId, label: &str, amount: i8) {
        if let Some(entity) = self.board.entity_mut(id) {
            entity.add_modifier(
                crate::entity::shared::Modifier::new(label, Duration::Mission).attack_bonus(amount),
            );
        }
    }

    fn add_defense_modifier(&mut self, id: EntityId, label: &str, amount: i8) {
        if let Some(entity) = self.board.entity_mut(id) {
            entity.add_modifier(
                crate::entity::shared::Modifier::new(label, Duration::Mission)
                    .defense_bonus(amount),
            );
        }
    }

    fn add_move_modifier(&mut self, id: EntityId, label: &str, amount: i8) {
        if let Some(entity) = self.board.entity_mut(id) {
            entity.add_modifier(
                crate::entity::shared::Modifier::new(label, Duration::Mission)
                    .movement_bonus(amount),
            );
        }
    }

    fn reveal_position(&mut self, pos: Position) -> bool {
        if !self.board.map.in_bounds(pos.x, pos.y) {
            return false;
        }
        self.board.map.mark_visible(pos.x, pos.y);
        let room = self.board.map.room_id_at(pos.x, pos.y);
        if room != 0 {
            self.board.map.reveal_room(room);
        }
        true
    }

    fn biggest_treasure_room(&self) -> Option<u32> {
        self.board
            .map
            .special_treasures
            .iter()
            .max_by_key(|t| t.gold)
            .map(|t| t.room)
    }

    fn room_center(&self, room: u32) -> Option<Position> {
        let mut sum = (0i64, 0i64, 0i64);
        for y in 0..self.board.map.height {
            for x in 0..self.board.map.width {
                if self.board.map.room_ids[y][x] == room {
                    sum = (sum.0 + x as i64, sum.1 + y as i64, sum.2 + 1);
                }
            }
        }
        if sum.2 == 0 {
            return None;
        }
        Some(Position::new(
            (sum.0 / sum.2) as i32,
            (sum.1 / sum.2) as i32,
        ))
    }

    fn room_with_most_heroes(&self) -> Option<u32> {
        let rooms = self.rooms_with_heroes();
        rooms
            .iter()
            .copied()
            .filter(|r| *r != 0)
            .max_by_key(|r| rooms.iter().filter(|x| *x == r).count())
    }

    fn unexplored_room_with_monsters(&self) -> Option<u32> {
        let mut best = None;
        for room in 1..self.board.map.active_rooms.len() as u32 {
            if self
                .board
                .map
                .active_rooms
                .get(room as usize)
                .copied()
                .unwrap_or(true)
            {
                continue;
            }
            let count = self
                .board
                .living_enemies()
                .into_iter()
                .filter(|id| self.board.entity(*id).is_some_and(|e| e.room_id == room))
                .count();
            if count > 0 {
                best = Some(room);
                break;
            }
        }
        best
    }

    /// Resuelve una carta. Devuelve el resumen para el aviso.
    fn resolve_dungeon_card(
        &mut self,
        card: DungeonCard,
        choice: usize,
        events: &mut Vec<Event>,
    ) -> String {
        let mut out: Vec<String> = Vec::new();
        match card {
            DungeonCard::Food => {
                let Some(id) = self.random_hero() else {
                    return "No hay héroes.".into();
                };
                let name = self.hero_name(id);
                if choice == 1 {
                    out.push(format!("{name} pasa el plato."));
                } else {
                    let roll = self.dice.d6();
                    events.push(Event::DungeonRedRoll {
                        title: format!("{name} come el asado"),
                        faces: vec![roll],
                        result: match roll {
                            1 | 2 => "Estaba envenenado: pierde 1 PC.".into(),
                            3 => "Sabroso, pero sin efecto.".into(),
                            _ => "¡Delicioso! Recupera 2 PC.".into(),
                        },
                    });
                    match roll {
                        1 | 2 => {
                            self.lose_body(id, 1);
                            out.push(format!("{name} pierde 1 PC."));
                        }
                        3 => out.push(format!("{name} no nota nada.")),
                        _ => {
                            self.heal_hero(id, 2, 0);
                            out.push(format!("{name} recupera 2 PC."));
                        }
                    }
                }
            }
            DungeonCard::Ambush => {
                let race = self.wandering_race();
                let n = self.alive_hero_ids().len();
                let mut spawned = 0;
                for _ in 0..n {
                    if let Some(pos) = self.pick_cell_away_from_heroes()
                        && self.spawn_card_enemy(&race, pos, 0, None, events).is_some()
                    {
                        spawned += 1;
                    }
                }
                out.push(format!("{spawned} monstruo(s) errante(s) aparecen."));
                if spawned > 0 {
                    self.monsters_act(events);
                }
            }
            DungeonCard::Ancestors => {
                let Some(id) = self.random_hero() else {
                    return "No hay héroes.".into();
                };
                let name = self.hero_name(id);
                match choice {
                    0 => match self.recover_spell(id) {
                        Some(spell) => out.push(format!("{name} recupera {spell}.")),
                        None => out.push(format!("{name} no tenía hechizos usados.")),
                    },
                    1 => {
                        self.heal_hero(id, 2, 0);
                        out.push(format!("{name} recupera 2 PC."));
                    }
                    2 => {
                        self.add_attack_modifier(id, "Inspiración de los ancestros", 1);
                        out.push(format!(
                            "{name} ataca con +1 dado hasta el final de la misión."
                        ));
                    }
                    _ => {
                        self.add_defense_modifier(id, "Inspiración de los ancestros", 1);
                        out.push(format!(
                            "{name} defiende con +1 dado hasta el final de la misión."
                        ));
                    }
                }
            }
            DungeonCard::KindGhost => {
                let heroes = self.alive_hero_ids();
                for id in &heroes {
                    self.heal_hero(*id, 1, 1);
                }
                out.push("Todos recuperan 1 PC y 1 PM.".into());
            }
            DungeonCard::RockTrap => {
                let Some(room) = self.room_with_most_heroes() else {
                    return "No hay héroes en ninguna sala.".into();
                };
                let targets: Vec<EntityId> = self
                    .alive_hero_ids()
                    .into_iter()
                    .filter(|id| {
                        self.board.entity(*id).is_some_and(|e| {
                            self.board.map.room_id_at(e.position.x, e.position.y) == room
                        })
                    })
                    .collect();
                for id in targets {
                    let name = self.hero_name(id);
                    let roll = self.dice.d6();
                    let dodged = roll >= 5;
                    events.push(Event::DungeonRedRoll {
                        title: format!("{name} esquiva la roca"),
                        faces: vec![roll],
                        result: if dodged {
                            "¡La esquiva!".into()
                        } else {
                            "La roca le alcanza: 1 PC.".into()
                        },
                    });
                    if dodged {
                        out.push(format!("{name} esquiva la roca."));
                    } else {
                        self.lose_body(id, 1);
                        out.push(format!("{name} pierde 1 PC."));
                    }
                }
            }
            DungeonCard::CollapsedWall => {
                if let Some(door) = self
                    .board
                    .map
                    .doors
                    .iter_mut()
                    .find(|d| !d.open && !d.secret)
                {
                    door.open = true;
                    out.push(format!(
                        "¡La pared cae y deja un paso en ({},{})!",
                        door.x, door.y
                    ));
                } else if let Some(pos) = self.break_wall_passage() {
                    out.push(format!(
                        "¡Se abre un nuevo pasaje en ({},{})!",
                        pos.x, pos.y
                    ));
                } else {
                    out.push("El ruido no abre ningún paso nuevo.".into());
                }
            }
            DungeonCard::DemonicPact => {
                let candidates: Vec<EntityId> = self
                    .alive_hero_ids()
                    .into_iter()
                    .filter(|id| {
                        self.board
                            .entity(*id)
                            .is_some_and(|e| e.vitality.max_mind > 1)
                    })
                    .collect();
                if candidates.is_empty() {
                    out.push("Ningún héroe puede aceptar el pacto.".into());
                } else {
                    let i = (self.dice.d6() as usize - 1) % candidates.len();
                    let id = candidates[i];
                    let name = self.hero_name(id);
                    if choice >= 3 {
                        out.push(format!("{name} rechaza el pacto demoníaco."));
                    } else {
                        if let Some(hero) = self.board.entity_mut(id) {
                            hero.vitality.max_mind = hero.vitality.max_mind.saturating_sub(1);
                            hero.vitality.mind = hero.vitality.mind.min(hero.vitality.max_mind);
                        }
                        match choice {
                            0 => {
                                if let Some(hero) = self.board.entity_mut(id) {
                                    hero.vitality.max_body += 1;
                                    hero.vitality.body = hero.vitality.max_body;
                                }
                                out.push(format!(
                                    "{name} gana +1 PC máximo y cura todas sus heridas (pierde 1 PM máximo)."
                                ));
                            }
                            1 => {
                                if let Some(hero) = self.board.entity_mut(id) {
                                    hero.gold += 1000;
                                }
                                out.push(format!(
                                    "{name} gana 1.000 monedas de oro (pierde 1 PM máximo)."
                                ));
                            }
                            _ => {
                                let weapon = self.random_weapon();
                                let weapon_name = self.give_weapon(id, weapon);
                                out.push(format!(
                                    "{name} recibe {weapon_name} (pierde 1 PM máximo)."
                                ));
                            }
                        }
                    }
                }
            }
            DungeonCard::Massacre => {
                let ids: Vec<EntityId> = self
                    .board
                    .entities
                    .iter()
                    .filter(|e| e.is_alive())
                    .map(|e| e.id)
                    .collect();
                for id in ids {
                    self.add_attack_modifier(id, "Masacre en la mazmorra", 1);
                }
                out.push("Todos atacan con +1 dado hasta el final de la misión.".into());
            }
            DungeonCard::Madness => {
                let Some(id) = self.random_hero() else {
                    return "No hay héroes.".into();
                };
                let name = self.hero_name(id);
                let pos = self.board.position_of(id);
                let ally = pos.and_then(|p| {
                    self.alive_hero_ids().into_iter().find(|other| {
                        *other != id
                            && self
                                .board
                                .position_of(*other)
                                .is_some_and(|q| p.is_adjacent(&q))
                    })
                });
                if let Some(ally) = ally {
                    let ally_name = self.hero_name(ally);
                    let dmg = self.attack_hero_on_hero(id, ally, events);
                    out.push(format!(
                        "¡Zargon controla a {name}! Ataca a {ally_name}: {dmg} de daño."
                    ));
                } else {
                    out.push(format!(
                        "Zargon controla a {name}, pero no alcanza a ningún aliado."
                    ));
                }
            }
            DungeonCard::Panic => {
                let Some(id) = self.random_hero() else {
                    return "No hay héroes.".into();
                };
                let name = self.hero_name(id);
                let mind = self.board.entity(id).map(|e| e.vitality.mind).unwrap_or(0);
                if mind == 0 {
                    out.push(format!("{name} ya está inconsciente."));
                } else {
                    let faces = self.roll_red(mind);
                    let safe = faces.contains(&6);
                    events.push(Event::DungeonRedRoll {
                        title: format!("{name} resiste el pánico"),
                        faces: faces.clone(),
                        result: if safe {
                            "Resiste.".into()
                        } else {
                            "Pierde 1 PM.".into()
                        },
                    });
                    if safe {
                        out.push(format!("{name} resiste el pánico."));
                    } else {
                        self.lose_mind(id, 1);
                        out.push(format!("{name} pierde 1 PM."));
                    }
                }
            }
            DungeonCard::Terror => {
                let heroes = self.alive_hero_ids();
                for id in heroes {
                    let name = self.hero_name(id);
                    let mind = self.board.entity(id).map(|e| e.vitality.mind).unwrap_or(0);
                    if mind == 0 {
                        continue;
                    }
                    let faces = self.roll_red(mind);
                    let safe = faces.contains(&6);
                    events.push(Event::DungeonRedRoll {
                        title: format!("{name} resiste el terror"),
                        faces: faces.clone(),
                        result: if safe {
                            "Resiste.".into()
                        } else {
                            "Pierde 1 PM.".into()
                        },
                    });
                    if safe {
                        out.push(format!("{name} resiste."));
                    } else {
                        self.lose_mind(id, 1);
                        out.push(format!("{name} pierde 1 PM."));
                    }
                }
            }
            DungeonCard::Turbulence => {
                self.dungeon.threshold = 4;
                self.dungeon.turbulence = true;
                out.push("Los eventos ocurrirán con 4+ desde ahora.".into());
                self.queue_extra_cards(1);
            }
            DungeonCard::DoubleTrouble => {
                out.push("¡Doble problema! Se roban dos cartas más.".into());
                self.queue_extra_cards(2);
            }
            DungeonCard::Earthquake => {
                if let Some((name, spell)) =
                    self.sacrifice_by_choice(Some(SpellElement::Earth), choice)
                {
                    out.push(format!("{name} sacrifica {spell} y aplacа el temblor."));
                } else {
                    for id in self.alive_hero_ids() {
                        self.lose_body(id, 1);
                    }
                    out.push("¡Todos pierden 1 PC por el terremoto!".into());
                }
            }
            DungeonCard::KindFairy => {
                let Some(id) = self.random_hero() else {
                    return "No hay héroes.".into();
                };
                let name = self.hero_name(id);
                let gold = self.board.entity(id).map(|e| e.gold).unwrap_or(0);
                if choice == 1 {
                    out.push(format!("{name} rechaza el hada."));
                } else if gold < 100 {
                    out.push(format!("{name} no tiene 100 monedas para pagar."));
                } else {
                    if let Some(hero) = self.board.entity_mut(id) {
                        hero.gold -= 100;
                    }
                    self.full_heal(id);
                    out.push(format!("{name} paga 100 oro y recupera todos sus PC y PM."));
                }
            }
            DungeonCard::HelpfulGhost | DungeonCard::TreasureMap => {
                if let Some(room) = self.biggest_treasure_room() {
                    if let Some(pos) = self.room_center(room) {
                        self.reveal_position(pos);
                        out.push(format!(
                            "El espíritu señala el tesoro en la sala {room} (hacia {},{}).",
                            pos.x, pos.y
                        ));
                    } else {
                        self.board.map.reveal_room(room);
                        out.push(format!("El espíritu señala el tesoro en la sala {room}."));
                    }
                } else if let Some((x, y)) = self.board.map.stairs().first().copied() {
                    self.reveal_position(Position::new(x, y));
                    out.push(format!("El espíritu señala la salida en ({x},{y})."));
                } else {
                    out.push("No hay ningún tesoro que señalar.".into());
                    self.queue_extra_cards(1);
                }
            }
            DungeonCard::HungryRats => {
                for id in self.alive_hero_ids() {
                    let name = self.hero_name(id);
                    let (faces, blocks) = self.roll_defense(id);
                    let hurt = blocks == 0;
                    events.push(Event::DungeonDiceRoll {
                        title: format!("{name} se defiende de las ratas"),
                        faces,
                        result: if hurt {
                            "¡Le muerden! -1 PC.".into()
                        } else {
                            "Las espanta.".into()
                        },
                    });
                    if hurt {
                        self.lose_body(id, 1);
                        out.push(format!("{name} pierde 1 PC."));
                    }
                }
            }
            DungeonCard::InfernalHeat => {
                self.element_hazard(SpellElement::Water, "calor", choice, &mut out)
            }
            DungeonCard::LethalStench => {
                self.element_hazard(SpellElement::Air, "hedor", choice, &mut out)
            }
            DungeonCard::UnnaturalCold => {
                self.element_hazard(SpellElement::Fire, "frío", choice, &mut out)
            }
            DungeonCard::LooseStone | DungeonCard::LooseStoneSurprise => {
                let Some(id) = self.random_hero() else {
                    return "No hay héroes.".into();
                };
                let name = self.hero_name(id);
                self.add_move_modifier(id, "Piedra suelta", -1);
                out.push(format!(
                    "{name} se tuerce el tobillo: -1 dado de movimiento hasta el final de la misión."
                ));
                if card == DungeonCard::LooseStoneSurprise {
                    let weapon = self.random_weapon();
                    let weapon_name = self.give_weapon(id, weapon);
                    out.push(format!("Bajo la piedra encuentra {weapon_name}."));
                }
            }
            DungeonCard::NoisyMonsters => {
                if let Some(room) = self.unexplored_room_with_monsters() {
                    let count = self
                        .board
                        .living_enemies()
                        .into_iter()
                        .filter(|id| self.board.entity(*id).is_some_and(|e| e.room_id == room))
                        .count();
                    out.push(format!(
                        "En la zona sin explorar de la sala {room} hay {count} monstruo(s)."
                    ));
                } else {
                    out.push("No se oyen monstruos en las zonas sin explorar.".into());
                }
            }
            DungeonCard::Mimic => {
                if self.board.map.furniture.is_empty() {
                    out.push("No hay mobiliario que pueda animarse.".into());
                    self.queue_extra_cards(1);
                } else {
                    let i = (self.dice.d6() as usize - 1) % self.board.map.furniture.len();
                    let furniture = self.board.map.furniture.remove(i);
                    let race =
                        if furniture.name.contains("Silla") || furniture.name.contains("Cofre") {
                            "Zombie"
                        } else {
                            "Mummy"
                        };
                    let pos = Position::new(furniture.x, furniture.y);
                    let room = self.board.map.room_id_at(pos.x, pos.y);
                    let mut enemy =
                        crate::entity::enemy::new_enemy(race, "Minion", None, pos, room);
                    enemy.active = true;
                    let name = enemy.name().to_string();
                    let id = self.board.add_entity(enemy);
                    out.push(format!(
                        "¡El {} cobra vida como {} en ({},{})!",
                        furniture.name, name, pos.x, pos.y
                    ));
                    events.push(Event::WanderingMonster {
                        enemy: id,
                        name,
                        pos,
                    });
                    self.monsters_act(events);
                }
            }
            DungeonCard::FairyMischief => {
                for id in self.alive_hero_ids() {
                    let name = self.hero_name(id);
                    let mind = self
                        .board
                        .entity(id)
                        .map(|e| e.vitality.mind)
                        .unwrap_or(1)
                        .max(1);
                    let faces = self.roll_red(mind);
                    let safe = faces.contains(&6);
                    events.push(Event::DungeonRedRoll {
                        title: format!("{name} resiste la travesura"),
                        faces,
                        result: if safe {
                            "Resiste.".into()
                        } else {
                            "Pierde la mitad de su oro.".into()
                        },
                    });
                    if safe {
                        out.push(format!("{name} resiste."));
                    } else {
                        if let Some(hero) = self.board.entity_mut(id) {
                            hero.gold /= 2;
                        }
                        out.push(format!("{name} pierde la mitad de su oro."));
                    }
                }
            }
            DungeonCard::MonsterPatrol => {
                let race = self.wandering_race();
                let mut spawned = 0;
                for _ in 0..2 {
                    if let Some(pos) = self.pick_cell_away_from_heroes()
                        && self.spawn_card_enemy(&race, pos, 0, None, events).is_some()
                    {
                        spawned += 1;
                    }
                }
                out.push(format!("{spawned} monstruo(s) de patrulla aparecen."));
                if spawned > 0 {
                    self.monsters_act(events);
                }
            }
            DungeonCard::Mushroom => {
                let Some(id) = self.random_hero() else {
                    return "No hay héroes.".into();
                };
                let name = self.hero_name(id);
                let roll = self.dice.d6();
                events.push(Event::DungeonRedRoll {
                    title: format!("{name} come el hongo misterioso"),
                    faces: vec![roll],
                    result: format!("Resultado {roll}."),
                });
                match roll {
                    1 => {
                        self.lose_mind(id, 1);
                        self.lose_body(id, 1);
                        let spell = self.recover_spell(id);
                        out.push(format!(
                            "{name} pierde 1 PM y 1 PC{}.",
                            spell
                                .map(|s| format!(", pero recupera {s}"))
                                .unwrap_or_default()
                        ));
                    }
                    2 => {
                        self.lose_body(id, 1);
                        self.heal_hero(id, 0, 1);
                        out.push(format!("{name} pierde 1 PC y recupera 1 PM."));
                    }
                    3 => {
                        self.lose_mind(id, 1);
                        self.heal_hero(id, 1, 0);
                        out.push(format!("{name} pierde 1 PM y recupera 1 PC."));
                    }
                    4 => {
                        self.heal_hero(id, 1, 1);
                        out.push(format!("{name} recupera 1 PC y 1 PM."));
                    }
                    5 => {
                        self.full_heal(id);
                        out.push(format!("{name} recupera todos sus PC y PM."));
                    }
                    _ => {
                        if let Some(hero) = self.board.entity_mut(id) {
                            hero.vitality.max_mind += 1;
                            hero.vitality.mind += 1;
                        }
                        out.push(format!("¡{name} gana +1 PM máximo permanente!"));
                    }
                }
            }
            DungeonCard::MysteryPotion => {
                let Some(id) = self.random_hero() else {
                    return "No hay héroes.".into();
                };
                let name = self.hero_name(id);
                let roll = self.dice.d6();
                events.push(Event::DungeonRedRoll {
                    title: format!("{name} bebe la poción misteriosa"),
                    faces: vec![roll],
                    result: format!("Resultado {roll}."),
                });
                match roll {
                    1 => {
                        self.lose_body(id, 1);
                        self.add_attack_modifier(id, "Poción misteriosa", 1);
                        out.push(format!("{name} pierde 1 PC pero ataca con +1 dado."));
                    }
                    2 => out.push(format!("{name} no nota ningún efecto.")),
                    3 => {
                        self.heal_hero(id, 1, 1);
                        out.push(format!("{name} recupera 1 PC y 1 PM."));
                    }
                    4 => {
                        self.add_move_modifier(id, "Poción misteriosa", 1);
                        out.push(format!(
                            "{name} mueve con +1 dado hasta el final de la misión."
                        ));
                    }
                    5 => {
                        self.full_heal(id);
                        out.push(format!("{name} recupera todos sus PC y PM."));
                    }
                    _ => {
                        if let Some(hero) = self.board.entity_mut(id) {
                            hero.vitality.max_body += 1;
                            hero.vitality.body += 1;
                        }
                        out.push(format!("¡{name} gana +1 PC máximo permanente!"));
                    }
                }
            }
            DungeonCard::Phantasmagoria => {
                if let Some((name, spell)) = self.sacrifice_by_choice(None, choice) {
                    out.push(format!(
                        "{name} sacrifica {spell} y disuelve las ilusiones."
                    ));
                } else {
                    for id in self.alive_hero_ids() {
                        self.lose_mind(id, 1);
                    }
                    out.push("¡Todos pierden 1 PM!".into());
                }
            }
            DungeonCard::PoisonGas => {
                let sapper = self.alive_hero_ids().into_iter().find(|id| {
                    self.board
                        .entity(*id)
                        .is_some_and(|e| e.identity.race == "Dwarf" || e.has_tools)
                });
                if let Some(id) = sapper {
                    let name = self.hero_name(id);
                    let roll = self.dice.d6();
                    events.push(Event::DungeonRedRoll {
                        title: format!("{name} desactiva la trampa de gas"),
                        faces: vec![roll],
                        result: if roll >= 4 {
                            "¡Desactivada!".into()
                        } else {
                            "Falla: el gas se extiende.".into()
                        },
                    });
                    if roll >= 4 {
                        out.push(format!("{name} desactiva la trampa de gas."));
                    } else {
                        for id in self.alive_hero_ids() {
                            self.lose_body(id, 1);
                        }
                        out.push("El gas se extiende: todos pierden 1 PC.".into());
                    }
                } else {
                    for id in self.alive_hero_ids() {
                        self.lose_body(id, 1);
                    }
                    out.push("Nadie sabe desactivarla: todos pierden 1 PC.".into());
                }
            }
            DungeonCard::RabidRats => {
                for id in self.alive_hero_ids() {
                    let name = self.hero_name(id);
                    let (faces, blocks) = self.roll_defense(id);
                    let hurt = blocks < 2;
                    events.push(Event::DungeonDiceRoll {
                        title: format!("{name} se defiende de las ratas rabiosas"),
                        faces,
                        result: if hurt {
                            "Menos de 2 escudos: -1 PC.".into()
                        } else {
                            "¡Las espanta!".into()
                        },
                    });
                    if hurt {
                        self.lose_body(id, 1);
                        out.push(format!("{name} pierde 1 PC."));
                    }
                }
            }
            DungeonCard::RestlessDead => {
                let mut spawned = 0;
                for _ in 0..3 {
                    let Some(pos) = self.pick_free_cell(true) else {
                        break;
                    };
                    if !self.board.map.is_walkable(pos.x, pos.y) {
                        continue;
                    }
                    if let Some(tile) = self.board.map.tile_at_mut(pos.x, pos.y)
                        && matches!(tile, Tile::Floor)
                    {
                        *tile = Tile::Pit {
                            discovered: true,
                            active: true,
                            identified: true,
                        };
                    }
                    if self
                        .spawn_card_enemy("Skeleton", pos, 0, None, events)
                        .is_some()
                    {
                        spawned += 1;
                    }
                }
                out.push(format!("{spawned} esqueleto(s) emergen de fosos."));
                if spawned > 0 {
                    self.monsters_act(events);
                }
            }
            DungeonCard::SleepingDart => {
                let Some(id) = self.random_hero() else {
                    return "No hay héroes.".into();
                };
                let name = self.hero_name(id);
                let (faces, blocks) = self.roll_defense(id);
                let hurt = blocks < 2;
                events.push(Event::DungeonDiceRoll {
                    title: format!("{name} esquiva el dardo adormecedor"),
                    faces,
                    result: if hurt {
                        "Pierde su siguiente turno.".into()
                    } else {
                        "¡Lo esquiva!".into()
                    },
                });
                if hurt {
                    let immune = self
                        .board
                        .entity(id)
                        .is_some_and(|e| e.is_hero() && e.is_paralysis_immune());
                    if immune {
                        out.push(format!(
                            "{name} está protegido por las Sales Estimulantes y no pierde el turno."
                        ));
                    } else {
                        if let Some(hero) = self.board.entity_mut(id) {
                            hero.stunned_turns = hero.stunned_turns.max(1);
                        }
                        out.push(format!("{name} pierde su siguiente turno."));
                    }
                } else {
                    out.push(format!("{name} esquiva el dardo."));
                }
            }
            DungeonCard::SurpriseAttack => {
                if let Some(room) = self.unexplored_room_with_monsters() {
                    self.board.activate_room(room);
                    out.push(format!(
                        "¡Zargon abre la sala {room} y sus monstruos atacan!"
                    ));
                    self.monsters_act(events);
                } else {
                    out.push("No quedan puertas cerradas con monstruos.".into());
                    self.queue_extra_cards(1);
                }
            }
            DungeonCard::AncientKing => {
                let Some(pos) = self.pick_free_cell(true) else {
                    return "No hay casillas visibles libres.".into();
                };
                // El foso de esta carta es simbólico: no se coloca en el
                // tablero (la momia surge directamente en la casilla).
                let room = self.board.map.room_id_at(pos.x, pos.y);
                let mut mummy = crate::entity::enemy::new_enemy("Mummy", "Minion", None, pos, room);
                mummy.vitality.body = 4;
                mummy.vitality.max_body = 4;
                mummy.loot_gold = 100;
                mummy.direct_loot = true;
                mummy.active = true;
                let name = mummy.name().to_string();
                let id = self.board.add_entity(mummy);
                events.push(Event::WanderingMonster {
                    enemy: id,
                    name,
                    pos,
                });
                out.push(format!(
                    "De la casilla ({},{}) surge una momia de 4 PC con 100 monedas.",
                    pos.x, pos.y
                ));
                self.monsters_act(events);
            }
            DungeonCard::GoblinApprentice => {
                let Some(id) = self.random_hero() else {
                    return "No hay héroes.".into();
                };
                let name = self.hero_name(id);
                self.add_defense_modifier(id, "Goblin aprendiz", 1);
                out.push(format!(
                    "{name} adopta un goblin aprendiz: defiende con +1 dado el resto de la misión."
                ));
            }
            DungeonCard::GoblinThief => {
                let heroes = self.alive_hero_ids();
                let mut total_gold = 0u32;
                let mut magic = false;
                for id in heroes {
                    let name = self.hero_name(id);
                    let dice_count = self.board.entity(id).map(|e| e.attack_dice()).unwrap_or(1);
                    let faces = roll_attack_faces(&mut *self.dice, dice_count);
                    let skulls = faces.iter().filter(|f| f.is_skull()).count();
                    events.push(Event::DungeonDiceRoll {
                        title: format!("{name} ataca al goblin ladrón"),
                        faces,
                        result: format!("{skulls} calavera(s)."),
                    });
                    let mut hero_gold = 0u32;
                    for _ in 0..skulls {
                        let a = self.dice.d6();
                        let b = self.dice.d6();
                        hero_gold += u32::from(a) + u32::from(b);
                        if a + b == 12 {
                            magic = true;
                        }
                    }
                    if hero_gold > 0 {
                        if let Some(hero) = self.board.entity_mut(id) {
                            hero.gold += hero_gold;
                        }
                        total_gold += hero_gold;
                        out.push(format!("{name} recoge {hero_gold} monedas."));
                    }
                }
                if total_gold == 0 {
                    out.push("El goblin escapa sin soltar nada.".into());
                }
                if magic && let Some(id) = self.random_hero() {
                    let weapon = self.random_weapon();
                    let weapon_name = self.give_weapon(id, weapon);
                    out.push(format!("¡Un objeto mágico cae del saco: {weapon_name}!"));
                }
            }
            DungeonCard::HiredThugs => {
                let mut spawned = 0;
                for _ in 0..3 {
                    let Some(pos) = self.entrance_cell() else {
                        break;
                    };
                    let a = self.dice.d6();
                    let b = self.dice.d6();
                    let c = self.dice.d6();
                    let gold = u32::from(a) + u32::from(b) + u32::from(c);
                    if self
                        .spawn_card_enemy("Orc", pos, gold, None, events)
                        .is_some()
                    {
                        spawned += 1;
                    }
                }
                out.push(format!(
                    "{spawned} orco(s) aparecen en la entrada con su botín."
                ));
                if spawned > 0 {
                    self.monsters_act(events);
                }
            }
            DungeonCard::Hunters => {
                let mut spawned = 0;
                for _ in 0..2 {
                    let Some(pos) = self.entrance_cell() else {
                        break;
                    };
                    if self
                        .spawn_card_enemy("Abomination", pos, 0, None, events)
                        .is_some()
                    {
                        spawned += 1;
                    }
                }
                out.push(format!("{spawned} abominación(es) aparecen en la entrada."));
                if spawned > 0 {
                    self.monsters_act(events);
                }
            }
            DungeonCard::Assassins => {
                let mut spawned = 0;
                for _ in 0..4 {
                    let Some(pos) = self.entrance_cell() else {
                        break;
                    };
                    if self
                        .spawn_card_enemy("Goblin", pos, 0, Some(weapon::dagger()), events)
                        .is_some()
                    {
                        spawned += 1;
                    }
                }
                out.push(format!(
                    "{spawned} goblin(es) asesinos aparecen en la entrada."
                ));
                if spawned > 0 {
                    self.monsters_act(events);
                }
            }
            DungeonCard::Assassin => {
                if let Some(pos) = self.entrance_cell() {
                    let spawned = self
                        .spawn_card_enemy("Orc", pos, 0, Some(weapon::crossbow()), events)
                        .is_some();
                    if spawned {
                        out.push("Un asesino con ballesta aparece en la entrada.".into());
                        self.monsters_act(events);
                    }
                } else {
                    out.push("No hay sitio en la entrada.".into());
                }
            }
            DungeonCard::TooCalm => {
                self.dungeon.threshold = 6;
                self.dungeon.cards_per_activation = 3;
                self.dungeon.too_calm = true;
                out.push(
                    "Desde ahora los eventos solo ocurren con 6, pero se roban 3 cartas.".into(),
                );
            }
            DungeonCard::TrapMap => {
                let mut found = None;
                for y in 0..self.board.map.height as i32 {
                    for x in 0..self.board.map.width as i32 {
                        if let Some(Tile::Trap {
                            discovered: false, ..
                        }) = self.board.map.tile_at(x, y)
                        {
                            found = Some(Position::new(x, y));
                            break;
                        }
                    }
                    if found.is_some() {
                        break;
                    }
                }
                if let Some(pos) = found {
                    if let Some(tile) = self.board.map.tile_at_mut(pos.x, pos.y)
                        && let Tile::Trap { discovered, .. } = tile
                    {
                        *discovered = true;
                    }
                    self.reveal_position(pos);
                    out.push(format!(
                        "El mapa señala una trampa en ({},{})",
                        pos.x, pos.y
                    ));
                } else {
                    out.push("No quedan trampas por descubrir.".into());
                    self.queue_extra_cards(1);
                }
            }
            DungeonCard::VampireBat => {
                let Some(id) = self.random_hero() else {
                    return "No hay héroes.".into();
                };
                let name = self.hero_name(id);
                let attack_faces = roll_attack_faces(&mut *self.dice, 3);
                let hits = attack_faces.iter().filter(|f| f.is_skull()).count() as u8;
                events.push(Event::DungeonDiceRoll {
                    title: format!("El murciélago ataca a {name}"),
                    faces: attack_faces,
                    result: format!("{hits} calavera(s)."),
                });
                let (defense_faces, blocks) = self.roll_defense(id);
                events.push(Event::DungeonDiceRoll {
                    title: format!("{name} se defiende"),
                    faces: defense_faces,
                    result: format!("{blocks} escudo(s)."),
                });
                let damage = hits.saturating_sub(blocks);
                if damage > 0 {
                    self.lose_body(id, damage);
                    out.push(format!("{name} pierde {damage} PC y el murciélago huye."));
                } else {
                    out.push(format!("{name} repele al murciélago."));
                }
            }
            DungeonCard::WindsOfMagic => {
                let heroes = self.alive_hero_ids();
                let mut recovered = 0;
                for id in heroes {
                    if self.recover_spell(id).is_some() {
                        recovered += 1;
                    }
                }
                out.push(format!("{recovered} hechizo(s) recuperado(s)."));
            }
        }
        events.extend(self.board.remove_dead(&mut *self.dice));
        out.join(" ")
    }

    fn element_hazard(
        &mut self,
        element: SpellElement,
        label: &str,
        choice: usize,
        out: &mut Vec<String>,
    ) {
        if let Some((name, spell)) = self.sacrifice_by_choice(Some(element), choice) {
            out.push(format!("{name} sacrifica {spell} contra el {label}."));
        } else {
            for id in self.alive_hero_ids() {
                self.lose_body(id, 1);
            }
            out.push(format!("El {label} golpea al grupo: todos pierden 1 PC."));
        }
    }

    /// Ataque de un héroe controlado por Zargon contra otro héroe.
    fn attack_hero_on_hero(
        &mut self,
        attacker: EntityId,
        defender: EntityId,
        events: &mut Vec<Event>,
    ) -> u8 {
        let (attacker_name, attack_dice) = self
            .board
            .entity(attacker)
            .map(|e| (e.name().to_string(), e.attack_dice()))
            .unwrap_or(("Héroe".into(), 1));
        let attack_faces = roll_attack_faces(&mut *self.dice, attack_dice);
        let hits = attack_faces.iter().filter(|f| f.is_skull()).count() as u8;
        events.push(Event::DungeonDiceRoll {
            title: format!("{attacker_name} ataca a un aliado"),
            faces: attack_faces,
            result: format!("{hits} calavera(s)."),
        });
        let (defense_faces, blocks) = self.roll_defense(defender);
        let defender_name = self.hero_name(defender);
        events.push(Event::DungeonDiceRoll {
            title: format!("{defender_name} se defiende"),
            faces: defense_faces,
            result: format!("{blocks} escudo(s)."),
        });
        let damage = hits.saturating_sub(blocks);
        if damage > 0 {
            self.lose_body(defender, damage);
        }
        damage
    }

    /// Rompe una pared entre dos casillas de suelo y deja el paso abierto.
    fn break_wall_passage(&mut self) -> Option<Position> {
        let w = self.board.map.width as i32;
        let h = self.board.map.height as i32;
        for y in 1..h - 1 {
            for x in 1..w - 1 {
                if !matches!(self.board.map.tile_at(x, y), Some(Tile::Wall)) {
                    continue;
                }
                let horizontal =
                    self.board.map.is_walkable(x - 1, y) && self.board.map.is_walkable(x + 1, y);
                let vertical =
                    self.board.map.is_walkable(x, y - 1) && self.board.map.is_walkable(x, y + 1);
                if !horizontal && !vertical {
                    continue;
                }
                let room = if horizontal {
                    self.board.map.room_id_at(x - 1, y)
                } else {
                    self.board.map.room_id_at(x, y - 1)
                };
                if let Some(tile) = self.board.map.tile_at_mut(x, y) {
                    *tile = Tile::Floor;
                }
                if let Some(row) = self.board.map.room_ids.get_mut(y as usize)
                    && let Some(cell) = row.get_mut(x as usize)
                {
                    *cell = room;
                }
                for (dx, dy, d) in if horizontal {
                    vec![(x - 1, y, 0u8), (x, y, 0u8)]
                } else {
                    vec![(x, y - 1, 1u8), (x, y, 1u8)]
                } {
                    self.board.map.doors.push(crate::map::map::DoorEdge {
                        x: dx,
                        y: dy,
                        dir: d,
                        open: true,
                        secret: false,
                        was_secret: false,
                        double: false,
                        kind: Default::default(),
                    });
                }
                self.board.map.mark_visible(x, y);
                self.board.update_visibility();
                return Some(Position::new(x, y));
            }
        }
        None
    }
}
