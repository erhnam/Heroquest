use crate::dice::{Dice, roll_attack, roll_defense};
use crate::entity::EntityId;
use crate::game::board::Board;
use crate::game::event::Event;
use crate::turn::HeroTurnState;

impl Board {
    /// Comprueba alcance y línea de visión según el tipo de ataque.
    pub fn can_attack(&self, attacker: EntityId, target: EntityId) -> bool {
        let (Some(a), Some(t)) = (self.entity(attacker), self.entity(target)) else {
            return false;
        };
        if !a.is_alive() || !t.is_alive() {
            return false;
        }
        if t.vanish_active {
            return false;
        }
        // Hipnotizado o sin ataque (p. ej. Núcleo de cristal): no ataca.
        if a.hypnotized || (a.is_enemy() && a.attack_dice() == 0) {
            return false;
        }
        // Los PNJ no combaten en ningún sentido.
        if a.is_npc() || t.is_npc() {
            return false;
        }
        // Los aliados (animales y mercenarios) atacan monstruos. Los héroes
        // no atacan a sus aliados; los monstruos solo pueden atacar a los
        // mercenarios (los animales siguen siendo no objetivo).
        if a.is_ally() && !t.is_enemy() {
            return false;
        }
        if t.is_ally() && (!a.is_enemy() || !t.is_mercenary()) {
            return false;
        }
        // Un héroe dominado ataca a otros héroes como un monstruo.
        if a.entity_type == t.entity_type && !a.dominated {
            return false;
        }
        if a.has_ranged_attack() {
            let distance = a.position.manhattan(&t.position) as u32;
            let min_range = a.weapon.as_ref().map(|w| w.min_range).unwrap_or(1);
            // La Ballesta no puede disparar a un Monstruo adyacente; la
            // Ballestera sí puede atacar en adyacente con su Espada Ancha.
            if distance >= min_range {
                let ignores_allies = a
                    .weapon
                    .as_ref()
                    .is_some_and(|w| w.name.eq_ignore_ascii_case("Arco Élfico"));
                let los = if ignores_allies {
                    self.line_of_sight_ignoring_allies(a.position, t.position)
                } else {
                    self.line_of_sight(a.position, t.position)
                };
                return distance <= a.attack_range() && los;
            }
            if !crate::game::mercenary::has_melee_fallback(a.merc_card_id.as_deref()) {
                return false;
            }
        }
        if !a.can_attack_melee(t) {
            return false;
        }
        if a.position.is_diagonal(&t.position) {
            // Ataque diagonal: exige línea de visión (esquinas de pared).
            // `edge_blocked` solo tiene sentido entre casillas ortogonales.
            return self.line_of_sight(a.position, t.position);
        }
        // Un muro de borde, cambio de sala sin puerta o puerta cerrada
        // bloquea también el ataque cuerpo a cuerpo ortogonal.
        if self
            .map
            .edge_blocked(a.position.x, a.position.y, t.position.x, t.position.y)
        {
            return false;
        }
        true
    }

    /// Resuelve una acción de ataque. Si el atacante es héroe, consume su acción.
    /// Las criaturas con `attacks_per_turn() > 1` atacan varias veces seguidas.
    pub fn attack_action(
        &mut self,
        attacker: EntityId,
        target: EntityId,
        turn: Option<&mut HeroTurnState>,
        dice: &mut dyn Dice,
    ) -> Vec<Event> {
        self.attack_action_inner(attacker, target, turn, dice, false, false)
    }

    /// Ataque en el que el defensor no puede tirar dados de Defensa (p. ej.
    /// segundo y tercer golpe de Ataque Múltiple).
    pub fn attack_action_no_defense(
        &mut self,
        attacker: EntityId,
        target: EntityId,
        turn: Option<&mut HeroTurnState>,
        dice: &mut dyn Dice,
    ) -> Vec<Event> {
        self.attack_action_inner(attacker, target, turn, dice, false, true)
    }

    /// Ataque realizado como parte de un hechizo o técnica (Ojo de la
    /// Tormenta, Patada Voladora...). Contra monstruos etéreos no se aplica
    /// la regla de impactar con escudos negros.
    pub fn spell_attack_action(
        &mut self,
        attacker: EntityId,
        target: EntityId,
        turn: Option<&mut HeroTurnState>,
        dice: &mut dyn Dice,
    ) -> Vec<Event> {
        self.attack_action_inner(attacker, target, turn, dice, true, false)
    }

    fn attack_action_inner(
        &mut self,
        attacker: EntityId,
        mut target: EntityId,
        mut turn: Option<&mut HeroTurnState>,
        dice: &mut dyn Dice,
        from_spell: bool,
        no_defense: bool,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(attacker_entity) = self.entity(attacker) else {
            return events;
        };
        if attacker_entity.is_npc() {
            return events;
        }
        if attacker_entity.vanish_active {
            events.push(Event::Blocked {
                hero: attacker,
                name: attacker_entity.name().to_string(),
                reason: "Desaparecer: solo puedes moverte y abrir puertas.".into(),
            });
            return events;
        }
        let attacker_name = attacker_entity.name().to_string();
        let attacker_is_hero = attacker_entity.is_hero();
        let attacker_dominated = attacker_entity.dominated;
        // Golpe Letal (Elfa Exploradora): se consume en el siguiente ataque
        // cuerpo a cuerpo (arma no a distancia).
        let lethal_attack = attacker_entity.lethal_strike_ready
            && attacker_entity
                .weapon
                .as_ref()
                .is_none_or(|w| !w.is_ranged());
        // Hipnotizado: no puede atacar.
        if attacker_entity.hypnotized {
            events.push(Event::Blocked {
                hero: attacker,
                name: attacker_name,
                reason: "Está hipnotizado y no puede atacar.".into(),
            });
            return events;
        }
        if attacker_entity.carrying_mine_gold {
            events.push(Event::Blocked {
                hero: attacker,
                name: attacker_name,
                reason: "Llevas el oro de la mina: no puedes atacar (G para soltarlo).".into(),
            });
            return events;
        }
        if attacker_is_hero {
            // Un héroe normal necesita su HeroTurnState; uno dominado actúa
            // durante el turno de Zargon, sin turno propio (turn == None).
            let can_act = match turn.as_ref() {
                Some(t) => t.can_take_action(),
                None => attacker_dominated,
            };
            if !can_act {
                events.push(Event::Blocked {
                    hero: attacker,
                    name: attacker_name,
                    reason: "Ya has realizado tu acción.".into(),
                });
                return events;
            }
            if let Some(blocked) = self.sharing_blocked(attacker) {
                events.push(blocked);
                return events;
            }
        }
        // Gruzbella (Desviar, 1/misión): si es el objetivo de un ataque,
        // redirige el ataque a un Héroe cercano (hasta 10 casillas).
        let mut diverted = false;
        if attacker_is_hero && !from_spell {
            let can_divert = self
                .entity(target)
                .is_some_and(|t| t.is_enemy() && t.is_alive() && t.abilities.divert_attack);
            if can_divert
                && let Some(tpos) = self.position_of(target)
                && let Some(redirect) = self
                    .living_heroes()
                    .into_iter()
                    .filter(|id| *id != attacker)
                    .filter_map(|id| {
                        let pos = self.position_of(id)?;
                        let dist = pos.x.abs_diff(tpos.x).max(pos.y.abs_diff(tpos.y));
                        (dist <= 10).then_some((dist, id, pos))
                    })
                    .min_by_key(|(dist, _, _)| *dist)
                    .map(|(_, id, _)| id)
            {
                if let Some(entity) = self.entity_mut(target) {
                    entity.abilities.divert_attack = false;
                }
                let attacker_label = attacker_name.clone();
                let redirect_name = self
                    .entity(redirect)
                    .map(|e| e.name().to_string())
                    .unwrap_or_default();
                events.push(Event::Info(format!(
                    "¡Desviar! {attacker_label} ataca a {redirect_name} en lugar de a {}.",
                    self.entity(target)
                        .map(|e| e.name().to_string())
                        .unwrap_or_default()
                )));
                target = redirect;
                diverted = true;
            }
        }
        if self
            .entity(target)
            .is_some_and(|t| t.is_hero() && t.vanish_active)
        {
            events.push(Event::Info(
                "Desaparecer: el Héroe no puede ser afectado por ataques.".into(),
            ));
            return events;
        }
        if self.entity(target).is_some_and(|t| t.dormant) {
            // Gremlin de Hielo enjaulado: si un Héroe va a liberarlo/atacarlo,
            // se rinde de inmediato y ofrece la Ballesta a cambio de su vida.
            if attacker_is_hero && self.ice_gremlin_surrender(attacker, target, &mut events) {
                if let Some(turn) = turn.as_deref_mut() {
                    turn.take_action();
                }
                return events;
            }
            events.push(Event::Blocked {
                hero: attacker,
                name: attacker_name,
                reason: "La gárgola es una estatua inerte e invulnerable.".into(),
            });
            return events;
        }
        if attacker_is_hero
            && let Some(weapon_name) = self
                .entity(attacker)
                .and_then(|e| e.weapon.as_ref())
                .map(|w| w.name.clone())
            && let Some(entity) = self.entity(attacker)
            && let Some(reason) = crate::entity::shared::weapon::deny_reason(entity, &weapon_name)
        {
            events.push(Event::Blocked {
                hero: attacker,
                name: attacker_name,
                reason,
            });
            return events;
        }
        // Guardias que no actúan hasta ser atacados (Esqueletos del Antiguo
        // Rey, Torre de Kellar M5): al atacar a uno despiertan todos los del
        // mismo nombre.
        let wake_name = self
            .entity(target)
            .filter(|t| t.abilities.wake_on_hit)
            .map(|t| t.identity.name.clone());
        if let Some(wake_name) = wake_name {
            for entity in self.entities.iter_mut() {
                if entity.is_enemy()
                    && entity.is_alive()
                    && entity.abilities.wake_on_hit
                    && entity.identity.name.eq_ignore_ascii_case(&wake_name)
                {
                    entity.abilities.wake_on_hit = false;
                    entity.active = true;
                }
            }
            events.push(Event::Info(format!(
                "¡Los {wake_name} despiertan y se disponen a luchar!"
            )));
        }
        if self.entity(target).is_some_and(|t| t.only_spirit_blade) {
            let (has_blade, allows_dagger) = self
                .entity(attacker)
                .map(|e| {
                    let weapon = e.weapon.as_ref();
                    (
                        weapon.is_some_and(|w| w.name == "Filo del Espíritu"),
                        self.entity(target).is_some_and(|t| t.vulnerable_dagger)
                            && weapon.is_some_and(|w| {
                                w.name == "Daga Mágica Arrojadiza" && w.is_ranged()
                            }),
                    )
                })
                .unwrap_or((false, false));
            if !has_blade && !allows_dagger {
                let extra = self
                    .entity(target)
                    .is_some_and(|t| t.vulnerable_fire || t.vulnerable_dagger);
                events.push(Event::Blocked {
                    hero: attacker,
                    name: attacker_name,
                    reason: if extra {
                        "Solo el Filo del Espíritu, Fuego de la Ira, Bola de Fuego o la Daga Mágica Arrojadiza pueden dañar al Señor de los Brujos.".into()
                    } else {
                        "Solo el Filo del Espíritu puede dañar al Señor de los Brujos.".into()
                    },
                });
                return events;
            }
        }
        if !diverted && !self.can_attack(attacker, target) {
            events.push(Event::Blocked {
                hero: attacker,
                name: attacker_name,
                reason: "El objetivo está fuera de alcance o sin línea de visión.".into(),
            });
            return events;
        }
        // Habitación de Niebla Viviente (Horror Congelado M7-D): al atacar a
        // un Monstruo, tira primero 1 Dado de Combate. Escudo Negro o
        // Calavera = ataca a una ilusión y pierde el ataque; solo el Escudo
        // Blanco permite atacar al Monstruo real. Los Monstruos sí ven a los
        // Héroes.
        if attacker_is_hero
            && self.entity(target).is_some_and(|t| t.is_enemy())
            && self.position_of(target).is_some_and(|tp| {
                self.map
                    .room_tile_at_cell(tp.x, tp.y)
                    .is_some_and(|rt| rt.image == "Living_fog_room")
            })
        {
            let face = dice.face();
            if !face.is_white() {
                if let Some(turn_state) = turn.as_deref_mut() {
                    turn_state.take_action();
                }
                let defender_name = self
                    .entity(target)
                    .map(|e| e.name().to_string())
                    .unwrap_or_default();
                events.push(Event::AttackResolved {
                    attacker,
                    attacker_name: attacker_name.clone(),
                    defender: target,
                    defender_name: defender_name.clone(),
                    attack_dice: 1,
                    attack_hits: 0,
                    attack_faces: vec![face],
                    defense_dice: 0,
                    defense_blocks: 0,
                    defense_faces: Vec::new(),
                    defender_is_hero: false,
                    damage: 0,
                    killed: false,
                    blunt: false,
                    stunned: false,
                });
                events.push(Event::Info(format!(
                    "{attacker_name} ataca a una ilusión de la Niebla Viviente ({}): pierde el ataque contra {defender_name}.",
                    face.glyph()
                )));
                return events;
            }
        }
        // Arco Élfico de la Venganza: solo Elfa; 4 flechas; mata al
        // Monstruo salvo que saque un Escudo Negro en 1 Dado de Combate.
        let elf_arc = attacker_is_hero
            && self
                .entity(attacker)
                .and_then(|e| e.weapon.as_ref())
                .is_some_and(|w| w.name == "Arco Élfico de la Venganza");
        if elf_arc {
            let remaining = self
                .entity(attacker)
                .and_then(|e| e.weapon.as_ref())
                .map(|w| w.shots)
                .unwrap_or(0);
            if remaining == 0 {
                events.push(Event::Blocked {
                    hero: attacker,
                    name: attacker_name,
                    reason: "El Arco Élfico de la Venganza no tiene flechas.".into(),
                });
                return events;
            }
            let defender_name = self
                .entity(target)
                .map(|e| e.name().to_string())
                .unwrap_or_default();
            let face = dice.face();
            let killed = !face.is_black();
            if killed && let Some(defender) = self.entity_mut(target) {
                defender.vitality.body = 0;
            }
            if killed {
                self.last_killer = Some(attacker);
                self.grant_direct_loot(attacker, target, &mut events);
            }
            let mut exhausted = false;
            if let Some(entity) = self.entity_mut(attacker) {
                if let Some(w) = entity.weapon.as_mut() {
                    w.shots = w.shots.saturating_sub(1);
                    exhausted = w.shots == 0;
                }
                let left = entity.weapon.as_ref().map(|w| w.shots);
                if let Some(left) = left
                    && let Some(w) = entity
                        .weapons
                        .iter_mut()
                        .find(|w| w.name == "Arco Élfico de la Venganza")
                {
                    w.shots = left;
                }
                if exhausted {
                    entity.weapon = None;
                    entity.combat.attack = 1;
                    entity
                        .weapons
                        .retain(|w| w.name != "Arco Élfico de la Venganza");
                }
            }
            if let Some(turn) = turn {
                turn.take_action();
            }
            events.push(Event::AttackResolved {
                attacker,
                attacker_name: attacker_name.clone(),
                defender: target,
                defender_name: defender_name.clone(),
                attack_dice: 1,
                attack_hits: u8::from(killed),
                attack_faces: vec![face],
                defense_dice: 0,
                defense_blocks: 0,
                defense_faces: Vec::new(),
                defender_is_hero: false,
                damage: u8::from(killed),
                killed,
                blunt: false,
                stunned: false,
            });
            events.push(Event::Info(format!(
                "{attacker_name} dispara el Arco Élfico de la Venganza contra {defender_name}: {} ({}).{}",
                if killed {
                    "¡impacto mortal!"
                } else {
                    "el Monstruo saca Escudo Negro y sobrevive"
                },
                face.glyph(),
                if exhausted {
                    " El Arco queda inutilizado sin flechas."
                } else {
                    ""
                }
            )));
            return events;
        }
        // Daga Mágica Arrojadiza: impacto automático de 1 de daño sin
        // defensa del monstruo; se pierde al lanzarla.
        let magic_dagger = attacker_is_hero
            && self
                .entity(attacker)
                .and_then(|e| e.weapon.as_ref())
                .is_some_and(|w| w.name == "Daga Mágica Arrojadiza" && w.is_ranged())
            && self.entity(target).is_some_and(|t| t.is_enemy());
        if magic_dagger {
            let defender_name = self
                .entity(target)
                .map(|e| e.name().to_string())
                .unwrap_or_default();
            if let Some(defender) = self.entity_mut(target) {
                defender.take_damage(1);
            }
            let killed = self.entity(target).map(|t| !t.is_alive()).unwrap_or(true);
            if killed {
                self.last_killer = Some(attacker);
                self.grant_direct_loot(attacker, target, &mut events);
            }
            events.push(Event::AttackResolved {
                attacker,
                attacker_name: attacker_name.clone(),
                defender: target,
                defender_name,
                attack_dice: 0,
                attack_hits: 1,
                attack_faces: Vec::new(),
                defense_dice: 0,
                defense_blocks: 0,
                defense_faces: Vec::new(),
                defender_is_hero: false,
                damage: 1,
                killed,
                blunt: false,
                stunned: false,
            });
            if let Some(turn) = turn {
                turn.take_action();
            }
            if let Some(entity) = self.entity_mut(attacker) {
                entity.weapon = None;
                entity.combat.attack = 1;
            }
            events.push(Event::Info(format!(
                "{attacker_name} lanza la Daga Mágica Arrojadiza: 1 de daño sin defensa."
            )));
            return events;
        }

        // Monstruos etéreos (Espectros, Apariciones del Terror): los Héroes
        // les aciertan con Escudos Negros en lugar de Calaveras, salvo con
        // ataques procedentes de artefactos o hechizos.
        let defender_ethereal = self.entity(target).is_some_and(|t| t.abilities.ethereal);
        let artifact_attack = attacker_is_hero
            && self.entity(attacker).is_some_and(|e| {
                e.weapon
                    .as_ref()
                    .is_some_and(|w| crate::entity::shared::weapon::is_artifact_weapon(&w.name))
            });
        let ethereal_hits =
            attacker_is_hero && defender_ethereal && !artifact_attack && !from_spell;

        let mut attacks_per_turn = self
            .entity(attacker)
            .map(|e| e.attacks_per_turn())
            .unwrap_or(1);
        // Azote de Orcos: puede atacar dos veces si el objetivo es un Orco.
        if attacker_is_hero
            && self
                .entity(attacker)
                .and_then(|e| e.weapon.as_ref())
                .is_some_and(|w| w.name == "Azote de Orcos")
            && self
                .entity(target)
                .is_some_and(|t| t.identity.race.eq_ignore_ascii_case("Orc"))
        {
            attacks_per_turn += 1;
        }
        if lethal_attack && let Some(entity) = self.entity_mut(attacker) {
            entity.lethal_strike_ready = false;
        }
        for _ in 0..attacks_per_turn {
            let target_alive = self.entity(target).map(|t| t.is_alive()).unwrap_or(false);
            if !target_alive {
                break;
            }
            let attack_dice = {
                let mut valour = self.entity(attacker).map(|e| e.valour).unwrap_or(0);
                if valour > 0
                    && self
                        .entity(attacker)
                        .is_some_and(|e| e.valour_breaks_no_los)
                    && self.visible_enemies(attacker).is_empty()
                {
                    valour = 0;
                    if let Some(entity) = self.entity_mut(attacker) {
                        entity.valour = 0;
                        entity.valour_breaks_no_los = false;
                    }
                    events.push(Event::Info(
                        "Valentía se rompe: no hay Monstruos en tu Línea de Visión.".into(),
                    ));
                }
                let mut dice_count = self.entity(attacker).map(|e| e.attack_dice()).unwrap_or(1);
                // Cambio de Forma (Druida): +1 ataque solo contra un Monstruo adyacente.
                if self
                    .entity(attacker)
                    .is_some_and(|e| e.is_hero() && e.identity.class == "Druid" && e.bear_form)
                    && self.entity(target).is_some_and(|t| t.is_enemy())
                    && self
                        .position_of(attacker)
                        .zip(self.position_of(target))
                        .is_some_and(|(a, t)| a.is_orthogonal_adjacent(&t))
                {
                    dice_count = dice_count.saturating_add(1);
                }
                // Cráneo de Zafiros: 2 dados contra cualquier monstruo en la
                // línea de visión (a distancia).
                if self
                    .entity(attacker)
                    .is_some_and(|e| e.is_hero() && e.has_artifact("craneo_zafiros"))
                    && self
                        .position_of(attacker)
                        .zip(self.position_of(target))
                        .is_some_and(|(a, t)| a != t && !a.is_orthogonal_adjacent(&t))
                {
                    dice_count = dice_count.max(2);
                }
                // Enemigos con ataque a distancia (Delthrak): contra un objetivo
                // adyacente tiran solo 1 Dado de Ataque.
                if !attacker_is_hero
                    && self.entity(attacker).is_some_and(|e| e.has_ranged_attack())
                    && self.position_of(attacker).is_some_and(|a| {
                        self.position_of(target)
                            .is_some_and(|t| a.is_orthogonal_adjacent(&t))
                    })
                {
                    dice_count = 1;
                }
                // Furia de Sigmar: +1 dado, +1 extra contra no-muertos.
                if self.entity(attacker).is_some_and(|e| e.furia_sigmar) {
                    dice_count = dice_count.saturating_add(1);
                    if self.entity(target).is_some_and(|t| {
                        matches!(
                            crate::entity::enemy::normalize_race(&t.identity.race).as_str(),
                            "skeleton" | "zombie" | "mummy"
                        )
                    }) {
                        dice_count = dice_count.saturating_add(1);
                    }
                    if let Some(entity) = self.entity_mut(attacker) {
                        entity.furia_sigmar = false;
                    }
                }
                // Filo del Espíritu: +1 dado contra Muertos Vivientes.
                if self
                    .entity(attacker)
                    .and_then(|e| e.weapon.as_ref())
                    .is_some_and(|w| w.name == "Filo del Espíritu")
                    && self
                        .entity(target)
                        .is_some_and(|t| crate::entity::enemy::is_undead_race(&t.identity.race))
                {
                    dice_count = dice_count.saturating_add(1);
                }
                // Valentía/Cuento: +N dados este ataque (se consume siempre).
                // Si al atacar no hay monstruos visibles, el hechizo se rompe.
                if valour > 0 {
                    dice_count = dice_count.saturating_add(valour);
                    if let Some(entity) = self.entity_mut(attacker) {
                        entity.valour = 0;
                        entity.valour_breaks_no_los = false;
                    }
                }
                // Ataque de Oportunidad (Pícara, 1/turno): +1 dado si el
                // objetivo está junto a otro Héroe.
                let flanked = self.entity(attacker).is_some_and(|a| {
                    a.is_hero()
                        && a.identity.class == "Rogue"
                        && !a.opportunity_used
                        && self.entity(target).is_some_and(|t| t.is_enemy())
                        && self.living_heroes().into_iter().any(|ally| {
                            ally != attacker
                                && self.entity(ally).is_some_and(|h| {
                                    h.is_alive()
                                        && (h.position.is_orthogonal_adjacent(
                                            &self.entity(target).unwrap().position,
                                        ) || h
                                            .position
                                            .is_diagonal(&self.entity(target).unwrap().position))
                                })
                        })
                });
                if flanked {
                    dice_count = dice_count.saturating_add(1);
                    if let Some(entity) = self.entity_mut(attacker) {
                        entity.opportunity_used = true;
                    }
                }
                if self
                    .entity(attacker)
                    .is_some_and(|e| e.abilities.cunning_strategist)
                    && self.entity(target).is_some_and(|t| t.is_hero())
                    && let Some(tpos) = self.position_of(target)
                {
                    let flanked = self.living_enemies().into_iter().any(|other| {
                        other != attacker
                            && self.position_of(other).is_some_and(|pos| {
                                pos.is_orthogonal_adjacent(&tpos) || pos.is_diagonal(&tpos)
                            })
                    });
                    if flanked {
                        dice_count = dice_count.saturating_add(1);
                    }
                }
                // Luces del Terror: los Monstruos tiran +1 dado de Ataque.
                if !attacker_is_hero
                    && self
                        .entity(target)
                        .is_some_and(|t| t.is_hero() && t.dread_lights)
                {
                    dice_count = dice_count.saturating_add(1);
                }
                // Fuerza de Montaña (Monje, Tierra): +2 dados en un Ataque
                // sin Arma. Agota el Estilo de Tierra y consume la técnica
                // del turno.
                if self.entity(attacker).is_some_and(|e| {
                    e.is_hero()
                        && e.identity.class == "Monk"
                        && e.weapon.is_none()
                        && e.monk_style_available(crate::entity::shared::spell::MonkStyle::Earth)
                }) {
                    if let Some(entity) = self.entity_mut(attacker) {
                        entity.use_monk_style(crate::entity::shared::spell::MonkStyle::Earth);
                    }
                    dice_count = dice_count.saturating_add(2);
                    events.push(Event::Info(
                        "¡Fuerza de Montaña! +2 Dados de Ataque en el ataque sin arma.".into(),
                    ));
                }
                // Lanza de Dragón: 5 dados contra un Dragón.
                if self
                    .entity(attacker)
                    .and_then(|e| e.weapon.as_ref())
                    .is_some_and(|w| w.name == "Lanza de Dragón")
                    && self.entity(target).is_some_and(|t| {
                        let hay = format!(
                            "{} {}",
                            t.identity.name.to_lowercase(),
                            t.identity.race.to_lowercase()
                        );
                        hay.contains("drag") || hay.contains("dragon")
                    })
                {
                    dice_count = dice_count.max(5);
                }
                // Oscuridad mágica: el Héroe ataca a ciegas con penalización
                // decreciente (-2 dados el primer ataque, -1 el segundo...).
                if attacker_is_hero
                    && let Some(dark) = &self.map.darkness
                    && !dark.attack_penalty.is_empty()
                    && self.entity(attacker).is_some_and(|e| {
                        dark.applies_at_cell(&self.map, e.position.x, e.position.y)
                    })
                {
                    let index = self
                        .entity(attacker)
                        .map(|e| e.blind_attack_count as usize)
                        .unwrap_or(usize::MAX);
                    if let Some(&penalty) = dark.attack_penalty.get(index) {
                        dice_count = dice_count.saturating_sub(penalty).max(1);
                        if let Some(entity) = self.entity_mut(attacker) {
                            entity.blind_attack_count = entity.blind_attack_count.saturating_add(1);
                        }
                    }
                }
                // Lanza de la Reina de Hielo: 3 dados contra un Oso de Guerra Polar.
                if self
                    .entity(attacker)
                    .and_then(|e| e.weapon.as_ref())
                    .is_some_and(|w| w.name == "Lanza de la Reina de Hielo")
                    && self.entity(target).is_some_and(|t| {
                        let race = crate::entity::enemy::normalize_race(&t.identity.race);
                        race == "polarwarbear" || t.identity.name.to_lowercase().contains("polar")
                    })
                {
                    dice_count = dice_count.max(3);
                }
                dice_count
            };
            let (defense_dice, defender_is_hero, defender_name, defender_asleep) = {
                let defender = self.entity(target).unwrap();
                (
                    defender.defense_dice(),
                    defender.is_hero() || defender.is_ally(),
                    defender.name().to_string(),
                    defender.sleeping || defender.hypnotized,
                )
            };
            // Contraataque de Aire: en lugar de defender, responde con 3 dados.
            let countering = self
                .entity(target)
                .is_some_and(|e| e.counter_air && e.is_hero());
            if countering && let Some(e) = self.entity_mut(target) {
                e.counter_air = false;
            }

            let blunt = self
                .entity(attacker)
                .and_then(|e| e.weapon.as_ref())
                .is_some_and(|w| w.blunt);
            let hits_for = |faces: &[crate::dice::DiceFace], blunt: bool| -> (u8, u8, u8) {
                let white = faces.iter().filter(|f| f.is_white()).count() as u8;
                let black = faces.iter().filter(|f| f.is_black()).count() as u8;
                let hits = if blunt {
                    white + black
                } else if ethereal_hits {
                    black
                } else {
                    faces.iter().filter(|f| f.is_skull()).count() as u8
                };
                (white, black, hits)
            };
            let mut attack_faces = crate::dice::roll_attack_faces(dice, attack_dice);
            let (mut white_hits, mut black_hits, mut attack_hits) = hits_for(&attack_faces, blunt);
            // Tiro Preciso (Elfa Exploradora, 1/misión): tras un ataque a
            // distancia, repite hasta 2 dados que no hayan salido calavera.
            let ranger_ranged = attacker_is_hero
                && self.entity(attacker).is_some_and(|e| {
                    crate::entity::hero::normalize_class(&e.identity.class) == "Ranger"
                        && !e.precise_shot_used
                        && e.weapon.as_ref().is_some_and(|w| w.is_ranged())
                });
            if ranger_ranged {
                let non_skulls: Vec<usize> = attack_faces
                    .iter()
                    .enumerate()
                    .filter(|(_, f)| !f.is_skull())
                    .map(|(i, _)| i)
                    .take(2)
                    .collect();
                if !non_skulls.is_empty() {
                    if let Some(entity) = self.entity_mut(attacker) {
                        entity.precise_shot_used = true;
                    }
                    let mut rerolled = Vec::new();
                    for pos in non_skulls {
                        let face = dice.face();
                        attack_faces[pos] = face;
                        rerolled.push(face.glyph());
                    }
                    (white_hits, black_hits, attack_hits) = hits_for(&attack_faces, blunt);
                    events.push(Event::Info(format!(
                        "¡Tiro Preciso! Repite {} dado(s): {}.",
                        rerolled.len(),
                        rerolled.join(", ")
                    )));
                }
            }
            // Garra de Cuervo: al empuñar una Daga, una vez por tirada puede
            // volver a tirar 1 Dado de Ataque que haya salido Escudo Negro.
            let crow_dagger = attacker_is_hero
                && self.entity(attacker).is_some_and(|e| {
                    e.artifacts.iter().any(|a| a == "garra_cuervo")
                        && e.weapon.as_ref().is_some_and(|w| w.name == "Daga")
                });
            if crow_dagger
                && !ethereal_hits
                && let Some(pos) = attack_faces.iter().position(|f| f.is_black())
            {
                let reroll = dice.face();
                attack_faces[pos] = reroll;
                (white_hits, black_hits, attack_hits) = hits_for(&attack_faces, blunt);
                events.push(Event::Info(format!(
                    "¡Garra de Cuervo! Repite el Dado de Ataque con Escudo Negro: {}.",
                    reroll.glyph()
                )));
            }
            // Espada Larga de la Fortuna: una vez por misión, repite 1 Dado
            // de Ataque (se usa automáticamente sobre un dado sin calavera).
            let fortuna = attacker_is_hero
                && self.entity(attacker).is_some_and(|e| {
                    !e.fortuna_reroll_used
                        && e.weapon.as_ref().is_some_and(|w| {
                            w.name == "Espada Larga de la Fortuna" && !w.is_ranged()
                        })
                });
            if fortuna && let Some(pos) = attack_faces.iter().position(|f| !f.is_skull()) {
                if let Some(entity) = self.entity_mut(attacker) {
                    entity.fortuna_reroll_used = true;
                }
                let reroll = dice.face();
                attack_faces[pos] = reroll;
                (white_hits, black_hits, attack_hits) = hits_for(&attack_faces, blunt);
                events.push(Event::Info(format!(
                    "¡Espada Larga de la Fortuna! Repite 1 Dado de Ataque: {}.",
                    reroll.glyph()
                )));
            }
            // Poción de Batalla/Combate: si la tirada sale sin impactos, se
            // repite una vez.
            if attack_hits == 0 && self.entity(attacker).is_some_and(|e| e.attack_reroll_ready) {
                if let Some(entity) = self.entity_mut(attacker) {
                    entity.attack_reroll_ready = false;
                }
                events.push(Event::Info(
                    "¡Poción de Batalla! Repite la tirada de Ataque.".into(),
                ));
                attack_faces = crate::dice::roll_attack_faces(dice, attack_dice);
                (white_hits, black_hits, attack_hits) = hits_for(&attack_faces, blunt);
            }
            // Escudo del Alba: una vez por misión, antes de que un Héroe
            // tire Defensa, un Héroe que lo lleve obliga al Monstruo atacante
            // a repetir su tirada de Ataque.
            if attack_hits > 0
                && !defender_asleep
                && !countering
                && !attacker_is_hero
                && self.entity(target).is_some_and(|t| t.is_hero())
            {
                let holder = self.living_heroes().into_iter().find(|id| {
                    self.entity(*id).is_some_and(|e| {
                        e.is_alive()
                            && !e.alba_shield_used
                            && e.armor_items.iter().any(|i| i == "escudo_alba")
                    })
                });
                if let Some(holder) = holder {
                    let holder_name = self
                        .entity(holder)
                        .map(|e| e.name().to_string())
                        .unwrap_or_default();
                    if let Some(entity) = self.entity_mut(holder) {
                        entity.alba_shield_used = true;
                    }
                    events.push(Event::Info(format!(
                        "¡{holder_name} usa el Escudo del Alba! El Monstruo atacante debe repetir su tirada de Ataque."
                    )));
                    attack_faces = crate::dice::roll_attack_faces(dice, attack_dice);
                    (white_hits, black_hits, attack_hits) = hits_for(&attack_faces, blunt);
                }
            }
            // Filo/Hoja Fantasma: una vez por misión, el objetivo no se
            // defiende del ataque.
            let ghost_blade = attacker_is_hero
                && attack_hits > 0
                && self.entity(attacker).is_some_and(|e| {
                    !e.ghost_blade_used
                        && e.weapon.as_ref().is_some_and(|w| {
                            matches!(w.name.as_str(), "Filo del Fantasma" | "Hoja Fantasma")
                        })
                });
            if ghost_blade {
                if let Some(entity) = self.entity_mut(attacker) {
                    entity.ghost_blade_used = true;
                }
                events.push(Event::Info(
                    "¡El arma atraviesa la Armadura! El objetivo no puede defenderse.".into(),
                ));
            }
            let lethal_hit = lethal_attack && attack_hits > 0;
            let (defense_faces, defense_blocks) = if attack_hits == 0
                || defender_asleep
                || countering
                || ghost_blade
                || no_defense
                || lethal_hit
            {
                // Dormido/hipnotizado, contraatacando, sin defensa o
                // Golpe Letal: no tira defensa.
                (Vec::new(), 0)
            } else {
                let faces = crate::dice::roll_defense_faces(dice, defense_dice, defender_is_hero);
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
                // Cuento Inspirador (Bardo): recupera si otro Héroe visible
                // saca 2 o más Escudos Blancos al defenderse.
                if self.entity(target).is_some_and(|e| e.is_hero())
                    && faces.iter().filter(|f| f.is_white()).count() >= 2
                {
                    let bards: Vec<EntityId> = self
                        .living_heroes()
                        .into_iter()
                        .filter(|id| {
                            *id != target
                                && self.can_see(*id, target)
                                && self
                                    .entity(*id)
                                    .is_some_and(|e| e.is_hero() && e.identity.class == "Bard")
                        })
                        .collect();
                    for bid in bards {
                        let recovered = self.entity_mut(bid).and_then(|e| {
                            e.recover_spell_effect(
                                crate::entity::shared::spell::SpellEffect::Valour(1),
                            )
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
                }
                (faces, blocks)
            };
            let (mut damage, mut stunned) = if blunt {
                // Primero se bloquean los escudos blancos (daño) y luego los
                // negros (aturdimiento).
                let blocked_white = defense_blocks.min(white_hits);
                let leftover = defense_blocks.saturating_sub(white_hits);
                let damage = white_hits.saturating_sub(blocked_white);
                let stun = black_hits.saturating_sub(leftover) > 0;
                (damage, stun)
            } else {
                (attack_hits.saturating_sub(defense_blocks), false)
            };
            if lethal_hit {
                damage = 2;
                stunned = false;
                events.push(Event::Info(format!(
                    "¡Golpe Letal! {attacker_name} inflige 2 Puntos de Cuerpo a {defender_name} sin que pueda pararlo."
                )));
            }
            // Parada con Escudo: un Caballero adyacente cancela el daño (1/misión).
            let parried = if lethal_hit {
                false
            } else {
                self.try_parry(target, damage)
            };
            if parried {
                damage = 0;
                events.push(Event::Info(
                    "¡Parada con Escudo! El daño queda cancelado.".into(),
                ));
            }
            // Imagen Doble (Elfo): si el ataque tiene éxito, tira 1 Dado
            // Rojo; con 1-3 la imagen recibe el ataque y el Héroe no sufre daño.
            if damage > 0 && self.entity(target).is_some_and(|t| t.mirror_image) {
                let roll = dice.d6();
                let absorbed = roll <= 3;
                if absorbed {
                    damage = 0;
                    stunned = false;
                }
                events.push(Event::DungeonRedRoll {
                    title: format!("Imagen Doble de {defender_name}"),
                    faces: vec![roll],
                    result: if absorbed {
                        "1-3: la imagen recibe el ataque; el Héroe no sufre daño.".into()
                    } else {
                        "4-6: el ataque alcanza al Héroe.".into()
                    },
                });
            }
            // Poción de Fuerza Gélida: doble daño en el próximo ataque con arma.
            let frost_attack = self
                .entity(attacker)
                .is_some_and(|e| e.is_hero() && e.double_damage_attack && e.weapon.is_some());
            if frost_attack {
                if let Some(entity) = self.entity_mut(attacker) {
                    entity.double_damage_attack = false;
                }
                damage = damage.saturating_mul(2);
                events.push(Event::Info(
                    "¡Poción de Fuerza Gélida! El daño se duplica.".into(),
                ));
            }

            // Reflejos de Jaguar (Amazona, 1/misión): esquiva por completo un
            // ataque cuerpo a cuerpo si no está inmovilizada ni aturdida.
            let melee_attack = !from_spell
                && self
                    .position_of(attacker)
                    .zip(self.position_of(target))
                    .is_some_and(|(a, t)| {
                        let dx = a.x.abs_diff(t.x);
                        let dy = a.y.abs_diff(t.y);
                        dx <= 1 && dy <= 1 && (dx > 0 || dy > 0)
                    })
                && self
                    .entity(attacker)
                    .is_none_or(|a| a.weapon.as_ref().is_none_or(|w| !w.is_ranged()));
            if damage > 0
                && melee_attack
                && self.entity(target).is_some_and(|t| {
                    t.is_hero()
                        && crate::entity::hero::normalize_class(&t.identity.class) == "Explorer"
                        && !t.jaguar_reflex_used
                        && !t.is_immobilized_or_stunned()
                })
            {
                if let Some(entity) = self.entity_mut(target) {
                    entity.jaguar_reflex_used = true;
                }
                damage = 0;
                stunned = false;
                events.push(Event::Info(format!(
                    "¡Reflejos de Jaguar! {defender_name} esquiva por completo el ataque cuerpo a cuerpo de {attacker_name}."
                )));
            }

            // Gruzbella (Resistir, 1/misión): ignora todo el daño de un ataque.
            if damage > 0
                && self
                    .entity(target)
                    .is_some_and(|t| t.is_enemy() && t.abilities.resist_damage)
            {
                if let Some(entity) = self.entity_mut(target) {
                    entity.abilities.resist_damage = false;
                }
                damage = 0;
                events.push(Event::Info(format!(
                    "¡Resistir! {defender_name} ignora todo el daño del ataque."
                )));
            }
            if damage > 0
                && !attacker_is_hero
                && self.entity(attacker).is_some_and(|e| e.is_enemy())
                && self.try_dark_wings_reaction(target, damage)
            {
                damage = 0;
                stunned = false;
            }
            if stunned {
                let immune = self.entity(target).is_some_and(|t| {
                    t.stun_immune
                        || (t.is_hero() && t.is_paralysis_immune())
                        || (!t.is_hero() && large_race(&t.identity.race))
                });
                if immune {
                    stunned = false;
                } else if let Some(defender) = self.entity_mut(target) {
                    defender.stunned_turns = defender.stunned_turns.max(1);
                    events.push(Event::Info(format!(
                        "¡{defender_name} queda aturdido y perderá su próximo turno!"
                    )));
                }
            }
            let phase_before = self.entity(target).map(|e| e.phase_index).unwrap_or(0);
            let target_was_enemy = self.entity(target).is_some_and(|t| t.is_enemy());
            if let Some(defender) = self.entity_mut(target) {
                defender.take_damage(damage);
            }
            if let Some(phase_name) = self.entity(target).and_then(|e| {
                (e.phase_index > phase_before && e.is_alive()).then(|| e.identity.name.clone())
            }) {
                let body = self
                    .entity(target)
                    .map(|e| e.vitality.body)
                    .unwrap_or_default();
                events.push(Event::Info(format!(
                    "¡{phase_name} entra en una nueva fase! (Cuerpo {body})"
                )));
            }
            if damage > 0
                && !parried
                && defender_is_hero
                && self.entity(attacker).is_some_and(|e| e.abilities.poisonous)
            {
                let roll = dice.d6();
                if roll < 5 {
                    let antidote = self.entity_mut(target).and_then(|entity| {
                        let index = entity
                            .artifacts
                            .iter()
                            .position(|a| matches!(a.as_str(), "aguja_veneno" | "pluma_veneno"))?;
                        let artifact = entity.artifacts.remove(index);
                        entity.poisoned = false;
                        Some(artifact)
                    });
                    if let Some(artifact) = antidote {
                        let label = if artifact == "pluma_veneno" {
                            "Pluma Anti Veneno"
                        } else {
                            "Aguja contra el Veneno"
                        };
                        events.push(Event::ArtifactUsed {
                            hero: target,
                            name: defender_name.clone(),
                            artifact: label.to_string(),
                        });
                        events.push(Event::Info(format!(
                            "¡{defender_name} usa {label} de inmediato y neutraliza la parálisis del veneno!"
                        )));
                    } else {
                        if let Some(entity) = self.entity_mut(target) {
                            entity.poisoned = true;
                        }
                        events.push(Event::Info(format!(
                            "¡{defender_name} queda paralizado por el veneno! (dado rojo {roll}; 5-6 lo resiste)"
                        )));
                    }
                } else {
                    events.push(Event::Info(format!(
                        "{defender_name} resiste el veneno (dado rojo {roll})."
                    )));
                }
            }
            // El contraataque responde con 3 dados al atacante.
            if countering {
                let counter_hits = roll_attack(dice, 3);
                let attacker_def = self.entity(attacker).map(|e| e.defense_dice()).unwrap_or(0);
                let attacker_is_hero = self.entity(attacker).map(|e| e.is_hero()).unwrap_or(false);
                let counter_blocks = if counter_hits == 0 {
                    0
                } else {
                    roll_defense(dice, attacker_def, attacker_is_hero)
                };
                let counter_damage = counter_hits.saturating_sub(counter_blocks);
                if let Some(a) = self.entity_mut(attacker) {
                    a.take_damage(counter_damage);
                }
                events.push(Event::Info(format!(
                    "¡Contraataque de Aire! {counter_damage} de daño al atacante."
                )));
            }
            let killed = self.entity(target).map(|t| !t.is_alive()).unwrap_or(true);
            if killed {
                if attacker_is_hero {
                    self.last_killer = Some(attacker);
                }
                self.grant_direct_loot(attacker, target, &mut events);
                if target_was_enemy
                    && attacker_is_hero
                    && self
                        .entity(attacker)
                        .is_some_and(|e| e.is_hero() && e.identity.class == "Warlock")
                {
                    let recovered = self.entity_mut(attacker).and_then(|e| {
                        e.recover_spell_effect(crate::entity::shared::spell::SpellEffect::DemonForm)
                    });
                    if let Some(spell_name) = recovered {
                        let aname = self
                            .entity(attacker)
                            .map(|e| e.name().to_string())
                            .unwrap_or_default();
                        events.push(Event::Info(format!(
                            "¡{aname} recupera {spell_name} al reducir a 0 a un Monstruo!"
                        )));
                    }
                }
            }

            events.push(Event::AttackResolved {
                attacker,
                attacker_name: attacker_name.clone(),
                defender: target,
                defender_name,
                attack_dice,
                attack_hits,
                attack_faces,
                defense_dice,
                defense_blocks,
                defense_faces,
                defender_is_hero,
                damage,
                killed,
                blunt,
                stunned,
            });
            // Gremlin de Hielo: tras atacar a un Héroe (haga o no daño) el
            // Héroe tira 1 Dado de Combate; Calavera = robo de objeto y huida.
            if !killed {
                self.ice_gremlin_attack_effect(attacker, target, dice, &mut events);
            }
            if killed || self.entity(attacker).is_none() {
                break;
            }
        }

        // Ambidiestra (Pícara, 1/turno): si atacó con Espada Corta o Daga,
        // realiza un ataque adicional con una Daga (1 dado).
        let offhand = attacker_is_hero
            && self.entity(attacker).is_some_and(|a| {
                a.identity.class == "Rogue"
                    && !a.offhand_used
                    && a.weapon.as_ref().is_some_and(|w| {
                        matches!(w.name.as_str(), "Daga" | "Espada Corta")
                    })
                    // La segunda arma debe ser una Daga (la Bandolera la garantiza).
                    && (a.bandolier
                        || a.weapon.as_ref().is_some_and(|w| w.name == "Daga")
                        || a.weapons.iter().any(|w| w.name == "Daga"))
            })
            && self.entity(target).is_some_and(|t| t.is_alive());
        if offhand {
            if let Some(entity) = self.entity_mut(attacker) {
                entity.offhand_used = true;
            }
            let attack_faces = crate::dice::roll_attack_faces(dice, 1);
            let offhand_artifact = attacker_is_hero
                && self.entity(attacker).is_some_and(|e| {
                    e.weapon
                        .as_ref()
                        .is_some_and(|w| crate::entity::shared::weapon::is_artifact_weapon(&w.name))
                });
            let offhand_ethereal_hits =
                attacker_is_hero && defender_ethereal && !from_spell && !offhand_artifact;
            let attack_hits = attack_faces
                .iter()
                .filter(|f| {
                    if offhand_ethereal_hits {
                        f.is_black()
                    } else {
                        f.is_skull()
                    }
                })
                .count() as u8;
            let (defense_dice, defender_is_hero, defender_name) = {
                let defender = self.entity(target).unwrap();
                (
                    defender.defense_dice(),
                    defender.is_hero() || defender.is_ally(),
                    defender.name().to_string(),
                )
            };
            let (defense_faces, defense_blocks) = if attack_hits == 0 {
                (Vec::new(), 0)
            } else {
                let faces = crate::dice::roll_defense_faces(dice, defense_dice, defender_is_hero);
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
            let damage = attack_hits.saturating_sub(defense_blocks);
            let target_was_enemy = self.entity(target).is_some_and(|t| t.is_enemy());
            if let Some(defender) = self.entity_mut(target) {
                defender.take_damage(damage);
            }
            let killed = self.entity(target).map(|t| !t.is_alive()).unwrap_or(true);
            if killed
                && target_was_enemy
                && attacker_is_hero
                && self
                    .entity(attacker)
                    .is_some_and(|e| e.is_hero() && e.identity.class == "Warlock")
            {
                let recovered = self.entity_mut(attacker).and_then(|e| {
                    e.recover_spell_effect(crate::entity::shared::spell::SpellEffect::DemonForm)
                });
                if let Some(spell_name) = recovered {
                    let aname = self
                        .entity(attacker)
                        .map(|e| e.name().to_string())
                        .unwrap_or_default();
                    events.push(Event::Info(format!(
                        "¡{aname} recupera {spell_name} al reducir a 0 a un Monstruo!"
                    )));
                }
            }
            if killed {
                if attacker_is_hero {
                    self.last_killer = Some(attacker);
                }
                self.grant_direct_loot(attacker, target, &mut events);
            }
            events.push(Event::AttackResolved {
                attacker,
                attacker_name: format!("{} (Ambidiestra)", attacker_name),
                defender: target,
                defender_name,
                attack_dice: 1,
                attack_hits,
                attack_faces,
                defense_dice,
                defense_blocks,
                defense_faces,
                defender_is_hero,
                damage,
                killed,
                blunt: false,
                stunned: false,
            });
        }

        if attacker_is_hero {
            if let Some(turn) = turn {
                turn.take_action();
            }
            // Las armas arrojadizas (Daga, Hacha Enana) se pierden al lanzarlas,
            // salvo la Bandolera de la Pícara (siempre armada con una Daga).
            let thrown = self
                .entity(attacker)
                .and_then(|e| {
                    e.weapon.as_ref().map(|w| {
                        w.thrown_lost
                            && w.is_ranged()
                            && !(e.bandolier && e.identity.class == "Rogue")
                    })
                })
                .unwrap_or(false);
            if thrown && let Some(entity) = self.entity_mut(attacker) {
                let name = entity.weapon.as_ref().map(|w| w.name.clone());
                entity.weapon = None;
                entity.combat.attack = 1;
                if let Some(name) = name {
                    events.push(Event::Info(format!(
                        "{} pierde su {} al lanzarla.",
                        entity.name(),
                        name
                    )));
                }
            }
        }
        events.extend(self.resolve_dark_wings_teleports());
        events
    }

    /// Botín directo (p. ej. las joyas de El Rey Antiguo): lo cobra quien
    /// asesta el golpe mortal, sin dejar una pila en el suelo.
    pub(crate) fn grant_direct_loot(
        &mut self,
        attacker: EntityId,
        target: EntityId,
        events: &mut Vec<Event>,
    ) {
        if !self
            .entity(attacker)
            .is_some_and(|e| e.is_hero() && e.is_alive())
        {
            return;
        }
        let (gold, loot_weapon) = self
            .entity(target)
            .filter(|t| t.is_enemy() && t.direct_loot)
            .map(|t| (t.loot_gold, t.loot_weapon.clone()))
            .unwrap_or((0, None));
        if gold == 0 && loot_weapon.is_none() {
            return;
        }
        let name = self
            .entity(attacker)
            .map(|e| e.name().to_string())
            .unwrap_or_default();
        if gold > 0 {
            if let Some(entity) = self.entity_mut(attacker) {
                entity.gold += gold;
            }
            events.push(Event::GoldFound {
                hero: attacker,
                name: name.clone(),
                amount: gold,
                card: None,
            });
        }
        if let Some(weapon) = loot_weapon {
            let blocked = self.entity(attacker).is_some_and(|e| {
                weapon.name == "Azote de Orcos"
                    && matches!(e.identity.class.as_str(), "Mage" | "Warlock")
            });
            if blocked {
                events.push(Event::Info(format!(
                    "{name} no puede usar el Azote de Orcos; queda en el suelo."
                )));
            } else {
                if let Some(entity) = self.entity_mut(attacker) {
                    if !entity.weapons.iter().any(|w| w.name == weapon.name) {
                        entity.weapons.push(weapon.clone());
                    }
                    if entity.weapon.is_none() {
                        entity.weapon = Some(weapon.clone());
                        entity.combat.attack = weapon.attack_dice;
                    }
                }
                if let Some(entity) = self.entity_mut(target) {
                    entity.loot_weapon = None;
                }
                events.push(Event::WeaponFound {
                    hero: attacker,
                    name: name.clone(),
                    weapon: weapon.name,
                });
            }
        }
        if let Some(entity) = self.entity_mut(target) {
            entity.loot_gold = 0;
            if entity.loot_weapon.is_none() {
                entity.direct_loot = false;
            }
        }
    }
}

/// Criaturas grandes: inmunes al aturdimiento de las armas contundentes.
fn large_race(race: &str) -> bool {
    let key = crate::entity::enemy::normalize_race(race);
    key.starts_with("ogre")
        || matches!(
            key.as_str(),
            "troll"
                | "greattroll"
                | "gargoyle"
                | "yeti"
                | "dragon"
                | "giant"
                | "minotaur"
                | "manticore"
                | "fimir"
        )
}

/// Distribución de daño (índice = daño 0..=dados de ataque) para una tirada
/// de ataque contra defensa. Los dados de combate tienen 3 calaveras de 6;
/// el arma contundente usa escudos blancos (2 de 6) como impactos. La defensa
/// bloquea con escudos blancos (héroe/aliado, 2 de 6) o negros (monstruo, 1 de 6).
pub fn damage_distribution(
    attack_dice: u8,
    defense_dice: u8,
    defender_is_hero: bool,
    blunt: bool,
) -> Vec<f32> {
    fn binomial(n: u8, favorable: u32, sides: u32) -> Vec<f64> {
        let p = f64::from(favorable) / f64::from(sides);
        let q = 1.0 - p;
        let n = n as usize;
        (0..=n)
            .map(|k| {
                let mut c = 1.0_f64;
                for i in 0..k {
                    c = c * (n - i) as f64 / (i + 1) as f64;
                }
                c * p.powi(k as i32) * q.powi((n - k) as i32)
            })
            .collect()
    }
    let hits = binomial(attack_dice, if blunt { 2 } else { 3 }, 6);
    let blocks = binomial(defense_dice, if defender_is_hero { 2 } else { 1 }, 6);
    let mut out = vec![0.0_f64; attack_dice as usize + 1];
    for (h, ph) in hits.iter().enumerate() {
        for (b, pb) in blocks.iter().enumerate() {
            let damage = h.saturating_sub(b);
            if damage < out.len() {
                out[damage] += ph * pb;
            }
        }
    }
    out.into_iter().map(|p| p as f32).collect()
}
