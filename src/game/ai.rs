use crate::dice::Dice;
use crate::entity::{EntityId, Position};
use crate::game::board::Board;
use crate::game::event::{Direction, Event};
use crate::map::Tile;
use std::collections::VecDeque;

impl Board {
    /// Turno de Zargon completo de una vez (motor puro y tests).
    pub fn enemy_turn(&mut self, dice: &mut dyn Dice) -> Vec<Event> {
        let mut events = vec![Event::MonsterTurnStarted];
        self.enemy_turn_queue = self.enemies_in_order();
        self.enemy_turn_active = true;
        while !self.enemy_turn_queue.is_empty() {
            events.extend(self.step_one_enemy(dice));
            if self.pending_enemy_spell.is_some() {
                return events;
            }
        }
        events.extend(self.step_one_enemy(dice));
        events.extend(self.resolve_dark_wings_teleports());
        events
    }

    /// Inicia la cola de Zargon para ejecutar sus monstruos de uno en uno
    /// (la UI intercala animaciones y tiradas entre cada enemigo).
    pub fn begin_enemy_turn(&mut self) -> Vec<Event> {
        self.pending_enemy_spell = None;
        self.enemy_turn_queue = self.enemies_in_order();
        self.enemy_turn_active = true;
        vec![Event::MonsterTurnStarted]
    }

    /// ¿Queda el turno de Zargon en curso (incluida la cola vacía pendiente de
    /// emitir el cierre)?
    pub fn enemy_turn_is_active(&self) -> bool {
        self.enemy_turn_active
    }

    /// Ejecuta como máximo un monstruo de la cola. Si la cola está vacía,
    /// cierra el turno de Zargon (dominados, caducidad y `MonsterTurnEnded`).
    /// Si el monstruo va a lanzar un Hechizo de Terror con cartas diferidas,
    /// deja `pending_enemy_spell` activo y devuelve la carta para mostrar.
    pub fn step_one_enemy(&mut self, dice: &mut dyn Dice) -> Vec<Event> {
        let mut events = Vec::new();
        if !self.enemy_turn_active {
            return events;
        }
        if self.pending_enemy_spell.is_some() {
            return events;
        }
        if let Some(enemy_id) = self.enemy_turn_queue.first().copied() {
            self.enemy_turn_queue.remove(0);
            events.extend(self.act_enemy(enemy_id, dice));
            if self.pending_enemy_spell.is_none() {
                self.after_enemy_turn(enemy_id, &mut events);
                if self.enemy_turn_queue.is_empty() {
                    self.close_enemy_turn(dice, &mut events);
                }
            }
            return events;
        }
        self.close_enemy_turn(dice, &mut events);
        events
    }

    fn close_enemy_turn(&mut self, dice: &mut dyn Dice, events: &mut Vec<Event>) {
        if !self.enemy_turn_active {
            return;
        }
        events.extend(self.act_dominated_heroes(dice));
        events.extend(self.expire_end_of_caster_turn());
        events.push(Event::MonsterTurnEnded);
        self.enemy_turn_active = false;
    }

    fn after_enemy_turn(&mut self, enemy_id: EntityId, events: &mut Vec<Event>) {
        // Toque de Infierno Infinito: daño diferido al final del siguiente
        // turno del enemigo objetivo.
        if self
            .entity(enemy_id)
            .is_some_and(|e| e.is_alive() && e.monk_delayed_damage > 0)
        {
            let (name, damage) = self
                .entity(enemy_id)
                .map(|e| (e.name().to_string(), e.monk_delayed_damage))
                .unwrap_or_default();
            if let Some(entity) = self.entity_mut(enemy_id) {
                entity.monk_delayed_damage = 0;
                entity.take_damage(damage);
            }
            events.push(Event::Info(format!(
                "¡Toque de Infierno Infinito! {name} sufre {damage} de daño al final de su turno."
            )));
        }
    }

    fn cleanup_enemy_turn(&mut self, enemy_id: EntityId, events: &mut Vec<Event>) {
        if self.entity(enemy_id).is_some_and(|e| e.smoked) {
            if let Some(enemy) = self.entity_mut(enemy_id) {
                enemy.smoked = false;
            }
            let name = self
                .entity(enemy_id)
                .map(|e| e.name().to_string())
                .unwrap_or_default();
            events.push(Event::Info(format!(
                "La nube de humo que envolvía a {name} se disipa."
            )));
        }
        if let Some(event) = self.remove_abrojos_under(enemy_id) {
            events.push(event);
        }
    }

    /// Aplica el hechizo de Terror pausado tras validar su carta y sigue con
    /// el resto del turno de Zargon (o pausa en el siguiente hechizo).
    pub fn resume_pending_enemy_spell(&mut self, dice: &mut dyn Dice) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(pending) = self.pending_enemy_spell.take() else {
            return events;
        };
        events.extend(self.cast_terror(pending.enemy, pending.spell_index, pending.target, dice));
        self.cleanup_enemy_turn(pending.enemy, &mut events);
        self.after_enemy_turn(pending.enemy, &mut events);
        if self.pending_enemy_spell.is_none() && self.enemy_turn_queue.is_empty() {
            self.close_enemy_turn(dice, &mut events);
        }
        events
    }

    /// Gruzbella (Romper, 1/misión): al inicio de su turno termina los
    /// efectos de cualquier hechizo activo sobre ella y recupera su acción.
    pub fn try_break_magic(&mut self, enemy_id: EntityId) -> Option<String> {
        let needs_break = self.entity(enemy_id).is_some_and(|e| {
            e.is_enemy()
                && e.is_alive()
                && e.abilities.break_magic
                && (e.stunned_turns > 0
                    || e.paralyzed_turns > 0
                    || e.slowed_by.is_some()
                    || e.sleeping
                    || e.cowering
                    || e.hypnotized
                    || e.feared
                    || e.dominated
                    || e.tangled
                    || !e.modifiers.is_empty())
        });
        if !needs_break {
            return None;
        }
        let entity = self.entity_mut(enemy_id)?;
        entity.abilities.break_magic = false;
        entity.stunned_turns = 0;
        entity.paralyzed_turns = 0;
        entity.slowed_by = None;
        entity.sleeping = false;
        entity.cowering = false;
        entity.hypnotized = false;
        entity.feared = false;
        entity.dominated = false;
        entity.dominated_by = None;
        entity.tangled = false;
        entity.modifiers.clear();
        let name = entity.name().to_string();
        Some(format!(
            "¡Romper! {name} termina los efectos de los hechizos activos sobre ella."
        ))
    }

    /// Turno de un solo monstruo (para escalonar la fase de Zargon en el gfx).
    pub fn act_enemy(&mut self, enemy_id: EntityId, dice: &mut dyn Dice) -> Vec<Event> {
        let mut events = self.act_enemy_inner(enemy_id, dice);
        if self.pending_enemy_spell.is_some() {
            return events;
        }
        self.cleanup_enemy_turn(enemy_id, &mut events);
        events
    }

    /// Objetivos hostiles para los monstruos: Héroes vivos y mercenarios
    /// contratados vivos (los aliados animales siguen sin ser objetivo).
    fn enemy_combat_targets(&self) -> Vec<EntityId> {
        let mut out: Vec<EntityId> = self
            .living_heroes()
            .into_iter()
            .filter(|id| self.entity(*id).is_some_and(|e| !e.vanish_active))
            .collect();
        out.extend(
            self.entities
                .iter()
                .filter(|e| e.is_mercenary() && e.is_alive())
                .map(|e| e.id),
        );
        out
    }

    fn act_enemy_inner(&mut self, enemy_id: EntityId, dice: &mut dyn Dice) -> Vec<Event> {
        let mut events = Vec::new();
        self.expire_slows();
        if let Some(message) = self.try_break_magic(enemy_id) {
            events.push(Event::Info(message));
        }
        let deep_sleep = self.entity(enemy_id).is_some_and(|e| e.deep_sleep);
        let paralyzed = self
            .entity(enemy_id)
            .map(|e| e.paralyzed_turns)
            .unwrap_or(0);
        let (
            alive,
            active,
            dormant,
            wake_on_hit,
            mind_attack,
            stunned,
            sleeping,
            cowering,
            hypnotized,
            name,
        ) = match self.entity(enemy_id) {
            Some(enemy) => (
                enemy.is_alive(),
                enemy.active,
                enemy.dormant,
                enemy.abilities.wake_on_hit,
                enemy.abilities.mind_attack,
                enemy.stunned_turns,
                enemy.sleeping,
                enemy.cowering,
                enemy.hypnotized,
                enemy.name().to_string(),
            ),
            None => return events,
        };
        if !alive || !active || dormant || wake_on_hit {
            return events;
        }
        // Sueño Profundo: dura hasta el siguiente turno de Zargon; al
        // comenzar ese turno el Monstruo despierta y actúa con normalidad.
        if deep_sleep {
            if let Some(e) = self.entity_mut(enemy_id) {
                e.sleeping = false;
                e.deep_sleep = false;
            }
            events.push(Event::Info(format!(
                "{name} despierta al comenzar el turno de Zargon."
            )));
        }
        // Fuego Hipnótico: paralizado 3 turnos (no mueve, ataca ni defiende).
        if paralyzed > 0 {
            if let Some(e) = self.entity_mut(enemy_id) {
                e.paralyzed_turns = e.paralyzed_turns.saturating_sub(1);
            }
            events.push(Event::MonsterStunned {
                enemy: enemy_id,
                name,
            });
            return events;
        }
        // Hipnotizado: no actúa hasta el próximo turno de Zargon (se consume).
        if hypnotized {
            if let Some(e) = self.entity_mut(enemy_id) {
                e.hypnotized = false;
            }
            events.push(Event::MonsterStunned {
                enemy: enemy_id,
                name,
            });
            return events;
        }

        // Aturdido: pierde el turno.
        if stunned > 0 {
            if let Some(e) = self.entity_mut(enemy_id) {
                e.stunned_turns = e.stunned_turns.saturating_sub(1);
            }
            events.push(Event::MonsterStunned {
                enemy: enemy_id,
                name,
            });
            return events;
        }
        // Dormido o acobardado: tira 1 rojo por mente; con 6 se libera.
        if sleeping || cowering {
            let freed = self.mind_break(enemy_id, dice);
            if freed {
                if let Some(e) = self.entity_mut(enemy_id) {
                    e.sleeping = false;
                    e.cowering = false;
                }
            } else {
                events.push(Event::MonsterAsleep {
                    enemy: enemy_id,
                    name,
                });
                return events;
            }
        }

        // Varita de Hueso: el Esqueleto controlado actúa contra otros
        // Monstruos de su habitación (nunca contra los Héroes).
        if self.entity(enemy_id).is_some_and(|e| e.skeleton_controlled) {
            if let Some(e) = self.entity_mut(enemy_id) {
                e.skeleton_controlled = false;
            }
            let start = self.position_of(enemy_id).unwrap_or(Position::new(0, 0));
            let room = self.map.room_id_at(start.x, start.y);
            let target = self
                .entities
                .iter()
                .filter(|e| {
                    e.id != enemy_id
                        && e.is_enemy()
                        && e.is_alive()
                        && self.map.room_id_at(e.position.x, e.position.y) == room
                })
                .min_by_key(|e| e.position.manhattan(&start))
                .map(|e| e.id);
            let Some(target) = target else {
                events.push(Event::Info(format!(
                    "{name} no encuentra a quién atacar bajo el control de la Varita de Hueso."
                )));
                return events;
            };
            let movement = self
                .entity(enemy_id)
                .map(|e| e.movement_points())
                .unwrap_or(0);
            let mut current = start;
            if self
                .position_of(target)
                .is_some_and(|tp| !current.is_orthogonal_adjacent(&tp))
                && let Some(path) = self.monster_path(enemy_id, target)
            {
                for next in path.into_iter().skip(1).take(movement as usize) {
                    if !self.monster_can_enter(enemy_id, next, target)
                        || self.map.edge_blocked(current.x, current.y, next.x, next.y)
                    {
                        break;
                    }
                    if let Some(e) = self.entity_mut(enemy_id) {
                        e.position = next;
                    }
                    events.push(Event::MonsterMoved {
                        enemy: enemy_id,
                        name: name.clone(),
                        from: current,
                        to: next,
                    });
                    current = next;
                    if self
                        .position_of(target)
                        .is_some_and(|tp| current.is_orthogonal_adjacent(&tp))
                    {
                        break;
                    }
                }
            }
            if self
                .position_of(target)
                .is_some_and(|tp| current.is_orthogonal_adjacent(&tp))
            {
                if let Some(e) = self.entity_mut(enemy_id) {
                    e.dominated = true;
                }
                events.extend(self.attack_action(enemy_id, target, None, dice));
                if let Some(e) = self.entity_mut(enemy_id) {
                    e.dominated = false;
                }
            }
            return events;
        }

        // Borokk (Torre de Kellar): ataca la mente de un Héroe en su misma
        // habitación o pasillo y en línea de visión (2 dados; 1 PM por calavera).
        if mind_attack {
            let pos = self.position_of(enemy_id).unwrap_or(Position::new(0, 0));
            let room = self.map.room_id_at(pos.x, pos.y);
            let target = self.living_heroes().into_iter().find(|id| {
                self.entity(*id).is_some_and(|e| !e.vanish_active)
                    && self.position_of(*id).is_some_and(|hp| {
                        let hr = self.map.room_id_at(hp.x, hp.y);
                        (hr == room || (hr == 0 && room == 0)) && self.line_of_sight(pos, hp)
                    })
            });
            if let Some(target) = target {
                let mut skulls = 0u8;
                for _ in 0..2 {
                    if dice.face().is_skull() {
                        skulls += 1;
                    }
                }
                let target_name = self
                    .entity(target)
                    .map(|e| e.name().to_string())
                    .unwrap_or_default();
                let mut lost = skulls;
                if skulls > 0
                    && let Some(hero) = self.entity_mut(target)
                {
                    lost = hero.take_mind_damage(skulls);
                }
                events.push(Event::Info(if lost < skulls {
                    format!(
                        "¡{name} ataca la mente de {target_name}: {skulls} calavera(s), la Esfera Celestial absorbe {} y pierde {lost} Punto(s) Mental(es)!",
                        skulls - lost
                    )
                } else {
                    format!(
                        "¡{name} ataca la mente de {target_name}: {skulls} calavera(s), pierde {skulls} Punto(s) Mental(es)!"
                    )
                }));
                return events;
            }
        }

        // Delthrak: los Engendros son fichas pequeñas sin ataque que avanzan
        // hacia el Héroe más cercano y, al alcanzar su casilla, se adhieren a
        // su carta (1 PC al final de cada turno del Héroe).
        let is_spawnling = self
            .entity(enemy_id)
            .is_some_and(|e| crate::entity::enemy::normalize_race(&e.identity.race) == "engendro");
        if is_spawnling {
            // Los Engendros no tienen turno propio: se mueven con la acción
            // especial Engendrar de un monstruo con esa habilidad.
            return events;
        }
        let enemy_pos = self.position_of(enemy_id).unwrap_or(Position::new(0, 0));
        let movement = self
            .entity(enemy_id)
            .map(|e| e.movement_points())
            .unwrap_or(0);
        let mut remaining_movement = movement;
        // Héroes y mercenarios visibles (LOS).
        let visible_heroes: Vec<EntityId> = self
            .enemy_combat_targets()
            .into_iter()
            .filter(|hero| self.can_see(enemy_id, *hero))
            .collect();

        // Objetivo: héroes a la vista; si no hay, el más cercano que esté
        // en una zona ya descubierta (pasillo o sala colocada). Se reparte:
        // primero los que tienen menos enemigos encima, luego el más cerca.
        let avoid_key = self.entity(enemy_id).and_then(|e| e.avoid_key.clone());
        let allowed_target = |board: &Board, hero: EntityId| -> bool {
            match &avoid_key {
                Some(key) => board.entity(hero).is_some_and(|e| {
                    !e.keys.iter().any(|k| k.eq_ignore_ascii_case(key))
                        && !e.artifacts.iter().any(|k| k.eq_ignore_ascii_case(key))
                        && !e.armor_items.iter().any(|k| k.eq_ignore_ascii_case(key))
                }),
                None => true,
            }
        };
        let candidates: Vec<EntityId> = if visible_heroes.is_empty() {
            self.enemy_combat_targets()
                .into_iter()
                .filter(|hero| {
                    allowed_target(self, *hero)
                        && self
                            .position_of(*hero)
                            .is_some_and(|p| self.map.is_visible(p.x, p.y))
                })
                .collect()
        } else {
            visible_heroes
                .clone()
                .into_iter()
                .filter(|hero| allowed_target(self, *hero))
                .collect()
        };
        if candidates.is_empty() {
            return events;
        }
        let engaged = |hero: EntityId| {
            let Some(hp) = self.position_of(hero) else {
                return 0;
            };
            self.living_enemies()
                .into_iter()
                .filter(|id| {
                    self.position_of(*id)
                        .is_some_and(|p| p.is_orthogonal_adjacent(&hp))
                })
                .count()
        };
        // Prioridad: héroe frágil, lanzador, aislado y luego cercano.
        // Así Zargon remata heridos y presiona a magos antes que a tanques.
        // En Fácil va solo al más cercano; en Difícil además persigue a quien
        // lleva llaves/objetos de misión y evita quedar rodeado.
        let difficulty = self.difficulty;
        let target = candidates
            .iter()
            .copied()
            .min_by_key(|hero| {
                let d = self
                    .position_of(*hero)
                    .map(|p| p.manhattan(&enemy_pos))
                    .unwrap_or(i32::MAX);
                if difficulty == crate::game::Difficulty::Easy {
                    return (0, 0, 0, 0, d, hero.0);
                }
                let (body, max_body, class, carries_objective) = self
                    .entity(*hero)
                    .map(|e| {
                        (
                            e.vitality.body,
                            e.vitality.max_body,
                            e.identity.class.as_str(),
                            !e.keys.is_empty() || !e.artifacts.is_empty(),
                        )
                    })
                    .unwrap_or((99, 99, "", false));
                let fragile = if body <= 2 {
                    0
                } else if max_body > 0 && body * 3 <= max_body {
                    1
                } else {
                    2
                };
                let caster = if matches!(
                    class.to_ascii_lowercase().as_str(),
                    "mage" | "elf" | "elfo" | "druid" | "warlock" | "warriorpriest"
                ) {
                    0
                } else {
                    1
                };
                let carrier = if difficulty == crate::game::Difficulty::Hard && carries_objective {
                    0
                } else {
                    1
                };
                (fragile, caster, carrier, engaged(*hero), d, hero.0)
            })
            .unwrap();
        let sees_target = visible_heroes.contains(&target);

        let mut attacked = false;
        // Delthrak: Aliento de Creación del Gólem Corazón de Forja, una vez
        // por misión como acción: 2 PC a todos los Héroes de la misma sala o
        // pasillo, con tirada de 2 Dados Rojos para reducir 1 por cada 5-6.
        let enemy_room = self.map.room_id_at(enemy_pos.x, enemy_pos.y);
        let can_breath = self
            .entity(enemy_id)
            .is_some_and(|e| e.is_alive() && e.abilities.forge_breath && !e.breath_used);
        if can_breath {
            let victims: Vec<EntityId> = self
                .living_heroes()
                .into_iter()
                .filter(|id| {
                    self.entity(*id).is_some_and(|e| !e.vanish_active)
                        && self
                            .position_of(*id)
                            .is_some_and(|p| self.map.room_id_at(p.x, p.y) == enemy_room)
                })
                .collect();
            if !victims.is_empty() {
                if let Some(e) = self.entity_mut(enemy_id) {
                    e.breath_used = true;
                }
                let mut text = String::new();
                for id in victims {
                    let faces = [dice.d6(), dice.d6()];
                    let reduction = faces.iter().filter(|v| **v >= 5).count() as u8;
                    let mut damage = 2u8.saturating_sub(reduction);
                    if self.try_dark_wings_reaction(id, damage) {
                        damage = 0;
                    }
                    if damage > 0
                        && let Some(hero) = self.entity_mut(id)
                    {
                        hero.take_damage(damage);
                    }
                    if let Some(hero) = self.entity(id) {
                        text = format!(
                            "{}: {} PC (dados rojos {} y {})",
                            hero.name(),
                            damage,
                            faces[0],
                            faces[1]
                        );
                    }
                }
                events.push(Event::SpellCast {
                    caster: enemy_id,
                    caster_name: self
                        .entity(enemy_id)
                        .map(|e| e.name().to_string())
                        .unwrap_or_default(),
                    spell: "Aliento de Creación".into(),
                    target_name: None,
                    target_pos: None,
                    text,
                });
                attacked = true;
            }
        }

        let mut attacked_melee = false;
        let mut moved_before_attack = false;

        // Hechizo de Terror en lugar de atacar (un solo uso por misión;
        // un monstruo que sobrevivió a un ataque tampoco puede lanzar).
        if sees_target
            && self
                .entity(enemy_id)
                .is_some_and(|e| e.has_available_terror())
            && let Some((spell_index, spell_target)) = self.choose_terror(enemy_id, target)
        {
            if self.defer_enemy_cards {
                let (enemy_name, title, text) = self
                    .entity(enemy_id)
                    .and_then(|e| {
                        e.terror_spells
                            .get(spell_index)
                            .map(|s| (e.name().to_string(), s))
                    })
                    .map(|(enemy_name, spell)| {
                        (
                            enemy_name,
                            crate::game::cartas::titulo_o(&spell.name, &spell.name).to_string(),
                            crate::game::cartas::texto_o_tipo(
                                &spell.name,
                                "Hechizo de Terror",
                                &spell.description,
                            )
                            .to_string(),
                        )
                    })
                    .unwrap_or_default();
                self.pending_enemy_spell = Some(crate::game::board::PendingEnemySpell {
                    enemy: enemy_id,
                    spell_index,
                    target: spell_target,
                });
                events.push(Event::CardShown {
                    name: enemy_name,
                    title,
                    text,
                });
                return events;
            }
            events.extend(self.cast_terror(enemy_id, spell_index, spell_target, dice));
            attacked = true;
        }

        // Kiting: un monstruo con ataque a distancia intenta mantener la
        // distancia y retroceder si el héroe se le pega. En Fácil no lo hace.
        let ranged = self
            .entity(enemy_id)
            .is_some_and(|enemy| enemy.has_ranged_attack());
        if sees_target && !attacked && ranged && difficulty != crate::game::Difficulty::Easy {
            let too_close = self
                .position_of(target)
                .map(|target_pos| enemy_pos.manhattan(&target_pos) <= 1)
                .unwrap_or(false);
            if too_close && self.can_attack(enemy_id, target) {
                if let Some(path) = self.ranged_path(enemy_id, target, remaining_movement, true) {
                    let used = self.move_enemy_along(
                        enemy_id,
                        &path,
                        remaining_movement,
                        target,
                        dice,
                        &mut events,
                    );
                    remaining_movement = remaining_movement.saturating_sub(used);
                    moved_before_attack |= used > 0;
                }
            } else if !self.can_attack(enemy_id, target)
                && let Some(path) = self.ranged_path(enemy_id, target, remaining_movement, false)
            {
                let used = self.move_enemy_along(
                    enemy_id,
                    &path,
                    remaining_movement,
                    target,
                    dice,
                    &mut events,
                );
                remaining_movement = remaining_movement.saturating_sub(used);
                moved_before_attack |= used > 0;
            }
            if self.can_attack(enemy_id, target) {
                events.extend(self.enemy_attack_action(enemy_id, target, dice));
                attacked = true;
            }
        }

        // Primero atacar si ya está en alcance (salvo bloqueo por sobrevivir).
        if sees_target && !attacked && self.can_attack(enemy_id, target) {
            events.extend(self.enemy_attack_action(enemy_id, target, dice));
            attacked = true;
            attacked_melee = true;
        }

        if !attacked {
            let path = self.monster_path(enemy_id, target);
            if let Some(path) = path {
                let ethereal = self.enemy_is_ethereal(enemy_id);
                if ethereal {
                    // Etéreo: atraviesa muros, objetos y figuras, pero cada
                    // paso debe estar en zona descubierta y el último en una
                    // casilla libre.
                    let steps = self.ethereal_path_prefix(enemy_id, &path, remaining_movement);
                    let mut current = enemy_pos;
                    for next in path.into_iter().skip(1).take(steps) {
                        // Puede atravesar figuras, pero solo puede detenerse a
                        // atacar si esta casilla de destino está libre.
                        let can_end = self.ethereal_can_end_at(enemy_id, next);
                        if let Some(e) = self.entity_mut(enemy_id) {
                            e.position = next;
                            e.in_pit = false;
                        }
                        remaining_movement = remaining_movement.saturating_sub(1);
                        moved_before_attack = true;
                        events.push(Event::MonsterMoved {
                            enemy: enemy_id,
                            name: self
                                .entity(enemy_id)
                                .map(|e| e.name().to_string())
                                .unwrap_or_default(),
                            from: current,
                            to: next,
                        });
                        current = next;
                        if can_end && self.can_attack(enemy_id, target) {
                            events.extend(self.enemy_attack_action(enemy_id, target, dice));
                            attacked = true;
                            attacked_melee = true;
                            break;
                        }
                    }
                } else {
                    let mut current = enemy_pos;
                    let agile = self
                        .entity(enemy_id)
                        .is_some_and(|e| e.abilities.agile || e.abilities.dragon_flight);
                    for next in path.into_iter().skip(1) {
                        let cost = if self.hindering_at(next.x, next.y) && !agile {
                            2
                        } else {
                            1
                        };
                        if remaining_movement < cost {
                            break;
                        }
                        if !self.monster_can_enter(enemy_id, next, target)
                            || self.map.edge_blocked(current.x, current.y, next.x, next.y)
                        {
                            break;
                        }
                        // Los monstruos ignoran trampas y saltan fosos.
                        let is_pit = matches!(
                            self.map.tile_at(next.x, next.y),
                            Some(Tile::Pit { active: true, .. })
                        );
                        if let Some(e) = self.entity_mut(enemy_id) {
                            e.position = next;
                            e.in_pit = is_pit;
                        }
                        if self.bonfire_at(next.x, next.y) {
                            let face = dice.face();
                            if face.is_skull()
                                && let Some(e) = self.entity_mut(enemy_id)
                            {
                                e.take_damage(1);
                            }
                        }
                        remaining_movement = remaining_movement.saturating_sub(cost);
                        moved_before_attack = true;
                        events.push(Event::MonsterMoved {
                            enemy: enemy_id,
                            name: self
                                .entity(enemy_id)
                                .map(|e| e.name().to_string())
                                .unwrap_or_default(),
                            from: current,
                            to: next,
                        });
                        if let Some((stopped, event)) =
                            self.abrojos_move_check(enemy_id, next, dice)
                        {
                            events.push(event);
                            if stopped {
                                remaining_movement = 0;
                                break;
                            }
                        }
                        current = next;

                        if self.can_attack(enemy_id, target) {
                            events.extend(self.enemy_attack_action(enemy_id, target, dice));
                            attacked = true;
                            attacked_melee = true;
                            break;
                        }
                    }
                }
            }
        }

        // Después de atacar, si quedan movimientos libres:
        // - un cuerpo a cuerpo que atacó desde su casilla (sin moverse antes
        //   para llegar al héroe) puede apartarse después;
        // - un atacante a distancia que quedó pegado al héroe se retira para
        //   favorecer el kiting.
        let enemy_alive = self.entity(enemy_id).is_some_and(|enemy| enemy.is_alive());
        let target_alive = self.entity(target).is_some_and(|hero| hero.is_alive());
        // REGLAS: un monstruo puede moverse y atacar, o atacar y moverse,
        // pero no partir su movimiento alrededor del ataque. Solo puede
        // apartarse después si atacó sin haberse movido antes y le quedan
        // movimientos libres. Si se movió para llegar al héroe, se queda.
        let split_mover = self
            .entity(enemy_id)
            .is_some_and(|e| e.abilities.agile || e.abilities.cunning_strategist);
        if (split_mover || !moved_before_attack)
            && enemy_alive
            && target_alive
            && remaining_movement > 0
        {
            if attacked_melee
                && !ranged
                && let Some(path) = self.disengage_path(enemy_id, target, remaining_movement)
            {
                self.move_enemy_along(
                    enemy_id,
                    &path,
                    remaining_movement,
                    target,
                    dice,
                    &mut events,
                );
            } else if attacked
                && ranged
                && difficulty != crate::game::Difficulty::Easy
                && self.position_of(enemy_id).is_some_and(|pos| {
                    self.position_of(target)
                        .is_some_and(|hero| pos.manhattan(&hero) <= 1)
                })
            {
                let path = self
                    .ranged_path(enemy_id, target, remaining_movement, true)
                    .or_else(|| self.disengage_path(enemy_id, target, remaining_movement));
                if let Some(path) = path {
                    self.move_enemy_along(
                        enemy_id,
                        &path,
                        remaining_movement,
                        target,
                        dice,
                        &mut events,
                    );
                }
            }
        }

        // Si acaba junto a un héroe pero no ataca (diagonal, alcance...),
        // dilo para que no parezca que se ha saltado el ataque.
        if !attacked
            && let (Some(enemy_pos), Some(target_pos)) =
                (self.position_of(enemy_id), self.position_of(target))
            && enemy_pos.is_adjacent(&target_pos)
        {
            let target_name = self
                .entity(target)
                .map(|e| e.name().to_string())
                .unwrap_or_else(|| "el héroe".to_string());
            let name = self
                .entity(enemy_id)
                .map(|e| e.name().to_string())
                .unwrap_or_else(|| name.clone());
            events.push(Event::Info(format!(
                "{name} se detiene junto a {target_name}, pero no puede atacar desde esa casilla."
            )));
        }
        // Delthrak: el Vástago Putrefacto crea un Zarzillo al final de su turno
        // en la casilla desocupada más próxima.
        let vastago = self.entity(enemy_id).is_some_and(|e| {
            e.is_alive() && {
                let n = e.name().to_ascii_lowercase();
                n.contains("vástago") || n.contains("vastago")
            }
        });
        if vastago && let Some(origin) = self.position_of(enemy_id) {
            let mut spot = None;
            'rings: for radius in 1i32..=6 {
                for dy in -radius..=radius {
                    for dx in -radius..=radius {
                        if dx.abs().max(dy.abs()) != radius {
                            continue;
                        }
                        let p = origin.offset(dx, dy);
                        if self.map.in_bounds(p.x, p.y)
                            && self.map.is_walkable(p.x, p.y)
                            && self.blocking_furniture_at(p.x, p.y).is_none()
                            && !self.is_tile_occupied(p.x, p.y, None)
                        {
                            spot = Some(p);
                            break 'rings;
                        }
                    }
                }
            }
            if let Some(spot) = spot {
                let room = self.map.room_id_at(spot.x, spot.y);
                let mut tendril =
                    crate::entity::enemy::new_enemy("Tendril", "Minion", None, spot, room);
                tendril.identity.name = "Zarzillo".to_string();
                tendril.active = true;
                let id = self.add_entity(tendril);
                let _ = id;
                events.push(Event::Info(format!(
                    "¡El Vástago Putrefacto engendra un Zarzillo en ({},{})!",
                    spot.x, spot.y
                )));
            }
        }
        events
    }

    /// ¿Puede el mercenario atacar a `target` desde una casilla concreta?
    fn mercenary_can_attack_from(&self, merc: EntityId, pos: Position, target: EntityId) -> bool {
        let (Some(a), Some(t)) = (self.entity(merc), self.entity(target)) else {
            return false;
        };
        if !a.is_alive() || !t.is_alive() || t.is_npc() {
            return false;
        }
        if a.has_ranged_attack() {
            let distance = pos.manhattan(&t.position) as u32;
            let min_range = a.weapon.as_ref().map(|w| w.min_range).unwrap_or(1);
            if distance >= min_range {
                return distance <= a.attack_range() && self.line_of_sight(pos, t.position);
            }
            if !crate::game::mercenary::has_melee_fallback(a.merc_card_id.as_deref()) {
                return false;
            }
        }
        let diagonal_allowed =
            a.abilities.can_attack_diagonal || a.weapon.as_ref().is_some_and(|w| w.allows_diagonal);
        if pos.is_diagonal(&t.position) {
            diagonal_allowed && self.line_of_sight(pos, t.position)
        } else if pos.is_orthogonal_adjacent(&t.position) {
            !self
                .map
                .edge_blocked(pos.x, pos.y, t.position.x, t.position.y)
        } else {
            false
        }
    }

    /// Turno automático de un mercenario: busca la casilla alcanzable desde
    /// la que pueda atacar (cuerpo a cuerpo, diagonal o ballesta), se mueve
    /// hasta ella y ataca. Si no llega, se acerca al enemigo más cercano.
    pub fn act_mercenary(&mut self, merc: EntityId, dice: &mut dyn Dice) -> Vec<Event> {
        self.act_mercenary_with_movement(merc, dice, 0)
    }

    /// Como `act_mercenary`, con movimiento adicional (p. ej. Cuerno de Guerra
    /// de Mando: 2 Dados Rojos extra).
    pub fn act_mercenary_with_movement(
        &mut self,
        merc: EntityId,
        dice: &mut dyn Dice,
        extra_movement: u32,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(start) = self.position_of(merc) else {
            return events;
        };
        let Some(movement) = self
            .entity(merc)
            .map(|e| e.movement_points().saturating_add(extra_movement))
        else {
            return events;
        };
        let name = self
            .entity(merc)
            .map(|e| e.name().to_string())
            .unwrap_or_else(|| "Mercenario".into());
        let targets: Vec<EntityId> = self
            .living_enemies()
            .into_iter()
            .filter(|id| {
                self.entity(*id)
                    .is_some_and(|e| e.is_alive() && e.active && !e.dormant)
            })
            .collect();
        if targets.is_empty() {
            return events;
        }
        // Si ya puede atacar desde donde está, ataca al más cercano.
        let mut attackable_here: Vec<EntityId> = targets
            .iter()
            .copied()
            .filter(|target| self.can_attack(merc, *target))
            .collect();
        attackable_here.sort_by_key(|target| {
            self.position_of(*target)
                .map(|p| p.manhattan(&start))
                .unwrap_or(i32::MAX)
        });
        if let Some(target) = attackable_here.first().copied() {
            return self.attack_action(merc, target, None, dice);
        }

        // BFS de casillas alcanzables en este turno (4 direcciones).
        let width = self.map.width;
        let height = self.map.height;
        let max_steps = movement.min(30);
        let mut parent: Vec<Vec<Option<Position>>> = vec![vec![None; width]; height];
        let mut depth: Vec<Vec<u32>> = vec![vec![u32::MAX; width]; height];
        let mut order: Vec<Position> = Vec::new();
        use std::collections::VecDeque;
        let mut queue = VecDeque::new();
        queue.push_back(start);
        depth[start.y as usize][start.x as usize] = 0;
        while let Some(current) = queue.pop_front() {
            let steps = depth[current.y as usize][current.x as usize];
            order.push(current);
            if steps >= max_steps {
                continue;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let next = current.offset(dx, dy);
                if !self.map.in_bounds(next.x, next.y) {
                    continue;
                }
                let ux = next.x as usize;
                let uy = next.y as usize;
                if depth[uy][ux] != u32::MAX {
                    continue;
                }
                if self.blocking_furniture_at(next.x, next.y).is_some() {
                    continue;
                }
                if self.map.edge_blocked(current.x, current.y, next.x, next.y) {
                    // El mercenario puede abrir una puerta normal cerrada; las
                    // secretas sin descubrir siguen siendo muro.
                    let can_open = self
                        .map
                        .door_between(current.x, current.y, next.x, next.y)
                        .is_some_and(|i| {
                            let door = &self.map.doors[i];
                            (!door.secret || door.open)
                                && self
                                    .map
                                    .lock_between(current.x, current.y, next.x, next.y)
                                    .is_none()
                        });
                    if !can_open {
                        continue;
                    }
                }
                let tile_ok = match self.map.tile_at(next.x, next.y) {
                    Some(Tile::Floor)
                    | Some(Tile::Trap { .. })
                    | Some(Tile::Pit { .. })
                    | Some(Tile::Stairs) => true,
                    Some(Tile::Door { open }) => {
                        *open
                            || self
                                .map
                                .lock_between(current.x, current.y, next.x, next.y)
                                .is_none()
                    }
                    Some(Tile::SecretDoor { discovered, open }) => {
                        *open
                            || (*discovered
                                && self
                                    .map
                                    .lock_between(current.x, current.y, next.x, next.y)
                                    .is_none())
                    }
                    _ => false,
                };
                if !tile_ok {
                    continue;
                }
                if self.entity_at(next.x, next.y).is_some() {
                    continue;
                }
                depth[uy][ux] = steps + 1;
                parent[uy][ux] = Some(current);
                queue.push_back(next);
            }
        }

        // Buscar la casilla alcanzable más cercana desde la que atacar.
        let mut chosen: Option<(Position, EntityId, u32)> = None;
        for pos in &order {
            let steps = depth[pos.y as usize][pos.x as usize];
            let mut candidates = targets.clone();
            candidates.sort_by_key(|target| {
                self.position_of(*target)
                    .map(|p| p.manhattan(pos))
                    .unwrap_or(i32::MAX)
            });
            if let Some(target) = candidates
                .into_iter()
                .find(|target| self.mercenary_can_attack_from(merc, *pos, *target))
            {
                let better = chosen.is_none_or(|(_, _, best_steps)| steps < best_steps);
                if better {
                    chosen = Some((*pos, target, steps));
                }
                if steps == 0 {
                    break;
                }
            }
        }

        let destination = if let Some((pos, _, _)) = chosen {
            pos
        } else {
            // No puede atacar este turno: acercarse al enemigo más cercano.
            let nearest = targets
                .iter()
                .copied()
                .min_by_key(|target| {
                    self.position_of(*target)
                        .map(|p| p.manhattan(&start))
                        .unwrap_or(i32::MAX)
                })
                .unwrap();
            let goal = self.position_of(nearest).unwrap_or(start);
            let mut best = start;
            let mut best_dist = start.manhattan(&goal);
            for pos in &order {
                let dist = pos.manhattan(&goal);
                if dist < best_dist
                    || (dist == best_dist
                        && depth[pos.y as usize][pos.x as usize]
                            < depth[best.y as usize][best.x as usize])
                {
                    best = *pos;
                    best_dist = dist;
                }
            }
            best
        };

        if destination != start {
            let mut path = vec![destination];
            let mut cursor = destination;
            while cursor != start {
                let Some(prev) = parent[cursor.y as usize][cursor.x as usize] else {
                    break;
                };
                path.push(prev);
                cursor = prev;
            }
            path.reverse();
            let mut current = start;
            for next in path.into_iter().skip(1) {
                let dir = match (next.x - current.x, next.y - current.y) {
                    (1, 0) => Direction::East,
                    (-1, 0) => Direction::West,
                    (0, 1) => Direction::South,
                    (0, -1) => Direction::North,
                    _ => break,
                };
                let edge_closed = self
                    .map
                    .door_between(current.x, current.y, next.x, next.y)
                    .is_some_and(|i| !self.map.doors[i].open);
                let tile_closed = matches!(
                    self.map.tile_at(next.x, next.y),
                    Some(Tile::Door { open: false })
                        | Some(Tile::SecretDoor {
                            discovered: true,
                            open: false
                        })
                );
                if edge_closed || tile_closed {
                    let door_events = self.open_door(merc, dir);
                    let opened = door_events
                        .iter()
                        .any(|e| matches!(e, Event::DoorOpened { .. }));
                    events.extend(door_events);
                    if !opened {
                        break;
                    }
                }
                if let Some(entity) = self.entity_mut(merc) {
                    entity.position = next;
                }
                events.push(Event::Info(format!(
                    "{name} se mueve a ({},{}).",
                    next.x, next.y
                )));
                current = next;
            }
        }
        if let Some((pos, target, _)) = chosen
            && self.position_of(merc) == Some(pos)
            && self.can_attack(merc, target)
        {
            events.extend(self.attack_action(merc, target, None, dice));
        } else if let Some(target) = targets
            .iter()
            .copied()
            .find(|target| self.can_attack(merc, *target))
        {
            events.extend(self.attack_action(merc, target, None, dice));
        }
        events
    }

    /// Turno automático de un aliado animal o mercenario.
    pub fn act_ally(&mut self, ally: EntityId, dice: &mut dyn Dice) -> Vec<Event> {
        if self.entity(ally).is_some_and(|e| e.is_mercenary()) {
            return self.act_mercenary(ally, dice);
        }
        let mut events = Vec::new();
        let Some(start) = self.position_of(ally) else {
            return events;
        };
        let Some(movement) = self.entity(ally).map(|e| e.movement_points()) else {
            return events;
        };
        let Some(target) = self.living_enemies().into_iter().min_by_key(|enemy| {
            self.position_of(*enemy)
                .map(|p| p.manhattan(&start))
                .unwrap_or(i32::MAX)
        }) else {
            return events;
        };
        if self.can_attack(ally, target) {
            return self.attack_action(ally, target, None, dice);
        }
        // BFS hasta una casilla adyacente al objetivo.
        let goal = self.position_of(target);
        let Some(goal_pos) = goal else {
            return events;
        };
        let width = self.map.width;
        let height = self.map.height;
        let mut parent: Vec<Vec<Option<Position>>> = vec![vec![None; width]; height];
        let mut visited = vec![vec![false; width]; height];
        use std::collections::VecDeque;
        let mut queue = VecDeque::new();
        queue.push_back(start);
        visited[start.y as usize][start.x as usize] = true;
        let mut dest = None;
        while let Some(current) = queue.pop_front() {
            if current.is_orthogonal_adjacent(&goal_pos)
                && !self
                    .map
                    .edge_blocked(current.x, current.y, goal_pos.x, goal_pos.y)
            {
                dest = Some(current);
                break;
            }
            if current == goal_pos {
                continue;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let next = current.offset(dx, dy);
                if !self.map.in_bounds(next.x, next.y) {
                    continue;
                }
                let ux = next.x as usize;
                let uy = next.y as usize;
                if visited[uy][ux] {
                    continue;
                }
                if self.map.edge_blocked(current.x, current.y, next.x, next.y) {
                    continue;
                }
                if self.blocking_furniture_at(next.x, next.y).is_some() {
                    continue;
                }
                if !matches!(
                    self.map.tile_at(next.x, next.y),
                    Some(Tile::Floor)
                        | Some(Tile::Trap { .. })
                        | Some(Tile::Pit { .. })
                        | Some(Tile::Stairs)
                        | Some(Tile::Door { open: true })
                        | Some(Tile::SecretDoor {
                            discovered: true,
                            open: true
                        })
                ) {
                    continue;
                }
                if let Some(occ) = self.entity_at(next.x, next.y)
                    && occ.id != ally
                    && occ.id != target
                {
                    continue;
                }
                visited[uy][ux] = true;
                parent[uy][ux] = Some(current);
                queue.push_back(next);
            }
        }
        let Some(dest) = dest else {
            return events;
        };
        let mut path = vec![dest];
        let mut cursor = dest;
        while cursor != start {
            let Some(prev) = parent[cursor.y as usize][cursor.x as usize] else {
                break;
            };
            path.push(prev);
            cursor = prev;
        }
        path.reverse();
        let mut current = start;
        for next in path.into_iter().skip(1).take(movement as usize) {
            if let Some(entity) = self.entity_mut(ally) {
                entity.position = next;
            }
            events.push(Event::Info(format!(
                "El Raptor se mueve a ({},{}).",
                next.x, next.y
            )));
            let _ = current;
            current = next;
        }
        if self.can_attack(ally, target) {
            events.extend(self.attack_action(ally, target, None, dice));
        }
        events
    }

    /// Movimiento y adhesión de un Engendro (Spawnling) de Delthrak.
    pub(crate) fn act_spawnling(&mut self, enemy: EntityId) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(start) = self.position_of(enemy) else {
            return events;
        };
        let movement = self
            .entity(enemy)
            .map(|e| e.movement_points() as usize)
            .unwrap_or(0);
        let width = self.map.width;
        let height = self.map.height;
        let mut parent: Vec<Vec<Option<Position>>> = vec![vec![None; width]; height];
        let mut visited = vec![vec![false; width]; height];
        use std::collections::VecDeque;
        let mut queue = VecDeque::new();
        queue.push_back(start);
        visited[start.y as usize][start.x as usize] = true;
        let mut goal: Option<Position> = None;
        'bfs: while let Some(current) = queue.pop_front() {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let next = current.offset(dx, dy);
                if !self.map.in_bounds(next.x, next.y) {
                    continue;
                }
                let ux = next.x as usize;
                let uy = next.y as usize;
                if visited[uy][ux] {
                    continue;
                }
                if self.map.edge_blocked(current.x, current.y, next.x, next.y) {
                    continue;
                }
                if self.blocking_furniture_at(next.x, next.y).is_some() {
                    continue;
                }
                if !matches!(
                    self.map.tile_at(next.x, next.y),
                    Some(Tile::Floor)
                        | Some(Tile::Trap { .. })
                        | Some(Tile::Pit { .. })
                        | Some(Tile::Stairs)
                        | Some(Tile::Door { open: true })
                        | Some(Tile::SecretDoor {
                            discovered: true,
                            open: true
                        })
                ) {
                    continue;
                }
                if let Some(entity) = self.entity_at(next.x, next.y)
                    && entity.id != enemy
                {
                    if entity.is_hero() && entity.is_alive() {
                        visited[uy][ux] = true;
                        parent[uy][ux] = Some(current);
                        goal = Some(next);
                        break 'bfs;
                    }
                    continue;
                }
                visited[uy][ux] = true;
                parent[uy][ux] = Some(current);
                queue.push_back(next);
            }
        }
        let Some(goal_pos) = goal else {
            return events;
        };
        let mut path = vec![goal_pos];
        let mut cursor = goal_pos;
        while cursor != start {
            let Some(prev) = parent[cursor.y as usize][cursor.x as usize] else {
                break;
            };
            path.push(prev);
            cursor = prev;
        }
        path.reverse();
        let name = self
            .entity(enemy)
            .map(|e| e.name().to_string())
            .unwrap_or_default();
        let mut current = start;
        for next in path.into_iter().skip(1).take(movement) {
            if let Some(hero_id) = self
                .entity_at(next.x, next.y)
                .filter(|e| e.is_hero() && e.is_alive())
                .map(|e| e.id)
            {
                if let Some(hero) = self.entity_mut(hero_id) {
                    hero.spawnlings = hero.spawnlings.saturating_add(1);
                }
                let hero_name = self
                    .entity(hero_id)
                    .map(|e| e.name().to_string())
                    .unwrap_or_default();
                events.push(Event::Info(format!(
                    "¡Un {name} se adhiere a la carta de {hero_name}!"
                )));
                self.entities.retain(|e| e.id != enemy);
                return events;
            }
            if let Some(entity) = self.entity_mut(enemy) {
                entity.position = next;
            }
            events.push(Event::MonsterMoved {
                enemy,
                name: name.clone(),
                from: current,
                to: next,
            });
            current = next;
        }
        events
    }

    /// Ataque de un monstruo. Si tiene Barrido (Vástago Putrefacto), golpea
    /// con su ataque a todos los héroes adyacentes y diagonales a la vez.
    fn enemy_attack_action(
        &mut self,
        enemy: EntityId,
        target: EntityId,
        dice: &mut dyn Dice,
    ) -> Vec<Event> {
        let sweep = self
            .entity(enemy)
            .is_some_and(|e| e.is_alive() && e.abilities.sweep);
        if !sweep {
            return self.attack_action(enemy, target, None, dice);
        }
        let Some(pos) = self.position_of(enemy) else {
            return Vec::new();
        };
        let targets: Vec<EntityId> = self
            .living_heroes()
            .into_iter()
            .filter(|id| {
                let Some(hpos) = self.position_of(*id) else {
                    return false;
                };
                let dx = (hpos.x - pos.x).abs();
                let dy = (hpos.y - pos.y).abs();
                dx.max(dy) == 1 && self.can_attack(enemy, *id)
            })
            .collect();
        let mut events = Vec::new();
        for victim in targets {
            events.extend(self.attack_action(enemy, victim, None, dice));
        }
        events
    }

    /// Al final del turno del lanzador (fase de Zargon) termina el control
    /// temporal de Dominar / Subyugación. La Dominación base sin lanzador
    /// explícito conserva su ruptura por tirada de Mente.
    pub fn expire_end_of_caster_turn(&mut self) -> Vec<Event> {
        let expired: Vec<EntityId> = self
            .entities
            .iter()
            .filter(|e| e.is_hero() && e.dominated && e.dominated_by.is_some())
            .map(|e| e.id)
            .collect();
        let mut events = Vec::new();
        for id in expired {
            let name = self
                .entity(id)
                .map(|e| e.name().to_string())
                .unwrap_or_default();
            if let Some(entity) = self.entity_mut(id) {
                entity.dominated = false;
                entity.dominated_by = None;
            }
            events.push(Event::Info(format!(
                "{name} se libera del control de Zargon al terminar el turno del lanzador."
            )));
        }
        events
    }

    /// Héroes dominados: Zargon los mueve como monstruos (rara vez; lote único).
    pub fn act_dominated_heroes(&mut self, dice: &mut dyn Dice) -> Vec<Event> {
        let mut events = Vec::new();
        // Héroes dominados: Zargon los mueve como monstruos y atacan a otros héroes.
        let dominated: Vec<EntityId> = self
            .entities
            .iter()
            .filter(|e| e.is_hero() && e.is_alive() && e.dominated)
            .map(|e| e.id)
            .collect();
        for hero_id in dominated {
            let movement = crate::dice::roll_movement(dice) as usize;
            let prey = self
                .living_heroes()
                .into_iter()
                .filter(|id| *id != hero_id)
                .min_by_key(|id| {
                    let (a, b) = (self.position_of(hero_id), self.position_of(*id));
                    match (a, b) {
                        (Some(a), Some(b)) => a.manhattan(&b),
                        _ => i32::MAX,
                    }
                });
            let Some(prey) = prey else { continue };
            let from = self.position_of(hero_id).unwrap();
            if self.can_attack(hero_id, prey) {
                events.extend(self.attack_action(hero_id, prey, None, dice));
                continue;
            }
            if let Some(path) = self.monster_path(hero_id, prey) {
                let mut current = from;
                for next in path.into_iter().skip(1).take(movement) {
                    if !self.monster_can_enter(hero_id, next, prey)
                        || self.map.edge_blocked(current.x, current.y, next.x, next.y)
                    {
                        break;
                    }
                    current = next;
                    let is_pit = matches!(
                        self.map.tile_at(next.x, next.y),
                        Some(Tile::Pit { active: true, .. })
                    );
                    if let Some(e) = self.entity_mut(hero_id) {
                        e.position = next;
                        e.in_pit = is_pit;
                    }
                    events.push(Event::MonsterMoved {
                        enemy: hero_id,
                        name: self
                            .entity(hero_id)
                            .map(|e| e.name().to_string())
                            .unwrap_or_default(),
                        from: current,
                        to: next,
                    });
                    if let Some((stopped, event)) = self.abrojos_move_check(hero_id, next, dice) {
                        events.push(event);
                        if stopped {
                            break;
                        }
                    }
                    current = next;
                    if self.can_attack(hero_id, prey) {
                        events.extend(self.attack_action(hero_id, prey, None, dice));
                        break;
                    }
                }
            }
        }
        events
    }

    /// Elige qué Hechizo de Terror lanzar. Daño a distancia, control de cerca,
    /// invocaciones si quedan pocos monstruos. Devuelve (hechizo, objetivo).
    fn choose_terror(
        &self,
        enemy: EntityId,
        target: EntityId,
    ) -> Option<(usize, Option<EntityId>)> {
        let enemy_entity = self.entity(enemy)?;
        let in_range = self.can_attack(enemy, target);
        let mut damage = None;
        let mut control = None;
        let mut summon = None;
        let mut special = None;
        for (index, spell) in enemy_entity.available_terror() {
            use crate::game::TerrorEffect as E;
            match spell.effect {
                E::Fireball
                | E::Lightning
                | E::MindBurst
                | E::Chill
                | E::IceStorm
                | E::MindFreeze
                | E::AcidBreath => {
                    if damage.is_none() {
                        let ok = match spell.effect {
                            E::Lightning => self.aligned_for_lightning(enemy, target),
                            _ => true,
                        };
                        if ok {
                            damage = Some(index);
                        }
                    }
                }
                E::Tempest
                | E::Sleep
                | E::Fear
                | E::Oxidize
                | E::Dominate
                | E::TerrorCloud
                | E::CreepingGrasp
                | E::MindLock
                | E::Subjugate
                | E::SpellBind
                | E::Lycanthropy
                | E::DreadLights
                | E::Terror
                | E::ConsumeMagic
                | E::ChaosCloud
                | E::ImperiousOrder => {
                    if control.is_none() {
                        control = Some(index);
                    }
                }
                E::ChannelDread => {
                    // Solo se usa a distancia si es de un solo uso (los
                    // Hechizos de Terror clásicos ya se lanzan así). Un
                    // Espectro con Canalizar a voluntad primero se acerca y
                    // lo canaliza cuando ya está en alcance de ataque.
                    if damage.is_none() && (!spell.at_will || in_range) {
                        damage = Some(index);
                    }
                }
                E::SummonUndead | E::SummonOrcs | E::SummonWolves | E::SummonSpecters => {
                    if summon.is_none() {
                        summon = Some(index);
                    }
                }
                E::Firestorm
                | E::Escape
                | E::Skate
                | E::Calm
                | E::IceWall
                | E::CounterSpell
                | E::MagicMirror
                | E::Reflection
                | E::AlterReality
                | E::Reanimate
                | E::RestoreTerror => {
                    if special.is_none() {
                        special = Some(index);
                    }
                }
            }
        }
        // Invocar si quedan pocos monstruos activos.
        let active_enemies = self
            .entities
            .iter()
            .filter(|e| e.is_enemy() && e.is_alive() && e.active)
            .count();
        if active_enemies < 3
            && let Some(index) = summon
        {
            return Some((index, None));
        }
        let target_fragile = self
            .entity(target)
            .map(|e| e.vitality.body <= 2)
            .unwrap_or(false);
        if in_range {
            if target_fragile {
                damage
                    .map(|i| (i, Some(target)))
                    .or_else(|| control.map(|i| (i, Some(target))))
                    .or_else(|| special.map(|i| (i, None)))
            } else {
                control
                    .map(|i| (i, Some(target)))
                    .or_else(|| special.map(|i| (i, None)))
                    .or_else(|| damage.map(|i| (i, Some(target))))
            }
        } else {
            damage
                .map(|i| (i, Some(target)))
                .or_else(|| summon.map(|i| (i, None)))
        }
    }

    /// ¿Hay línea recta (horizontal, vertical o diagonal) al objetivo?
    fn aligned_for_lightning(&self, enemy: EntityId, target: EntityId) -> bool {
        let (Some(a), Some(b)) = (self.position_of(enemy), self.position_of(target)) else {
            return false;
        };
        let dx = b.x - a.x;
        let dy = b.y - a.y;
        (dx == 0 || dy == 0 || dx.abs() == dy.abs()) && (dx != 0 || dy != 0)
    }

    fn enemy_is_ethereal(&self, enemy: EntityId) -> bool {
        self.entity(enemy)
            .is_some_and(|e| e.is_alive() && e.abilities.ethereal)
    }

    /// ¿Puede un monstruo etéreo atravesar esta casilla? Solo puede pisar
    /// zonas ya descubiertas (no entra en áreas no descubiertas).
    fn ethereal_can_pass(&self, pos: Position) -> bool {
        self.map.in_bounds(pos.x, pos.y) && self.map.is_visible(pos.x, pos.y)
    }

    /// ¿Puede un monstruo etéreo terminar su movimiento aquí? Aunque cruce
    /// muros, muebles y figuras, debe acabar en un espacio desocupado.
    fn ethereal_can_end_at(&self, enemy: EntityId, pos: Position) -> bool {
        if !self.ethereal_can_pass(pos) || !self.monster_tile_walkable(pos) {
            return false;
        }
        if self.ice_cell_at(pos.x, pos.y).is_some() {
            return false;
        }
        if self.map.room_tile_at_cell(pos.x, pos.y).is_some_and(|rt| {
            matches!(
                rt.kind,
                crate::map::RoomTileKind::Sanctum | crate::map::RoomTileKind::IceSlide
            )
        }) {
            return false;
        }
        if self.blocking_furniture_at(pos.x, pos.y).is_some() {
            return false;
        }
        !matches!(self.entity_at(pos.x, pos.y), Some(entity) if entity.id != enemy)
    }

    /// Pasos de un camino etéreo que se pueden recorrer sin quedarse a mitad
    /// de un muro, mueble o figura por falta de movimiento.
    fn ethereal_path_prefix(&self, enemy: EntityId, path: &[Position], movement: u32) -> usize {
        let mut last_safe = 0usize;
        for (i, pos) in path.iter().skip(1).take(movement as usize).enumerate() {
            if !self.ethereal_can_pass(*pos) {
                break;
            }
            if self.ethereal_can_end_at(enemy, *pos) {
                last_safe = i + 1;
            }
        }
        last_safe
    }

    fn monster_can_enter(&self, enemy: EntityId, pos: Position, target: EntityId) -> bool {
        if !self.map.in_bounds(pos.x, pos.y) {
            return false;
        }
        if self.ice_cell_at(pos.x, pos.y).is_some() {
            return false;
        }
        if self.map.room_tile_at_cell(pos.x, pos.y).is_some_and(|rt| {
            matches!(
                rt.kind,
                crate::map::RoomTileKind::Sanctum | crate::map::RoomTileKind::IceSlide
            )
        }) {
            return false;
        }
        if !self.monster_tile_walkable(pos) {
            return false;
        }
        if self.blocking_furniture_at(pos.x, pos.y).is_some() {
            return false;
        }
        if let Some(entity) = self.entity_at(pos.x, pos.y) {
            if entity.id == enemy {
                return true;
            }
            // La casilla del objetivo solo se pisa si permite compartir
            // (Escalera o Foso). Si no, el monstruo se detiene adyacente.
            if entity.id == target {
                return self.tile_allows_sharing(pos.x, pos.y);
            }
            return entity.is_hero() && self.tile_allows_sharing(pos.x, pos.y);
        }
        true
    }

    fn monster_tile_walkable(&self, pos: Position) -> bool {
        matches!(
            self.map.tile_at(pos.x, pos.y),
            Some(Tile::Floor)
                | Some(Tile::Trap { .. })
                | Some(Tile::Pit { .. })
                | Some(Tile::Stairs)
                | Some(Tile::Door { open: true })
                | Some(Tile::SecretDoor {
                    discovered: true,
                    open: true
                })
        )
    }

    /// ¿Hay otro monstruo cuerpo a cuerpo que podría avanzar hasta la casilla
    /// del atacante si este se aparta?
    #[allow(dead_code)]
    fn another_monster_can_replace(&self, enemy: EntityId, target: EntityId) -> bool {
        let Some(target_pos) = self.position_of(target) else {
            return false;
        };
        self.living_enemies().into_iter().any(|other| {
            if other == enemy {
                return false;
            }
            let Some(entity) = self.entity(other) else {
                return false;
            };
            if !entity.active || entity.dormant || entity.has_ranged_attack() {
                return false;
            }
            let Some(pos) = self.position_of(other) else {
                return false;
            };
            if pos.is_orthogonal_adjacent(&target_pos) {
                return false;
            }
            pos.manhattan(&target_pos) <= entity.movement_points() as i32 + 1
        })
    }

    /// Busca una casilla libre alcanzable que no sea ortogonalmente adyacente
    /// al héroe, para apartarse tras atacar y dejar paso a otro monstruo.
    fn disengage_path(
        &self,
        enemy: EntityId,
        target: EntityId,
        max_steps: u32,
    ) -> Option<Vec<Position>> {
        let start = self.position_of(enemy)?;
        let target_pos = self.position_of(target)?;
        let width = self.map.width;
        let height = self.map.height;
        let mut visited = vec![vec![false; width]; height];
        let mut parent: Vec<Vec<Option<Position>>> = vec![vec![None; width]; height];
        let mut depth = vec![vec![u32::MAX; width]; height];
        let mut queue = VecDeque::new();
        queue.push_back(start);
        visited[start.y as usize][start.x as usize] = true;
        depth[start.y as usize][start.x as usize] = 0;
        let ethereal = self.enemy_is_ethereal(enemy);
        let mut candidates: Vec<(Position, u32, usize)> = Vec::new();

        while let Some(current) = queue.pop_front() {
            let steps = depth[current.y as usize][current.x as usize];
            let valid_end = !ethereal || self.ethereal_can_end_at(enemy, current);
            if current != start && !current.is_orthogonal_adjacent(&target_pos) && valid_end {
                let nearby_heroes = self
                    .living_heroes()
                    .into_iter()
                    .filter(|hero| {
                        self.position_of(*hero)
                            .is_some_and(|pos| pos.is_orthogonal_adjacent(&current))
                    })
                    .count();
                candidates.push((current, steps, nearby_heroes));
            }
            if steps >= max_steps {
                continue;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let next = current.offset(dx, dy);
                if !self.map.in_bounds(next.x, next.y) {
                    continue;
                }
                let ux = next.x as usize;
                let uy = next.y as usize;
                if visited[uy][ux] {
                    continue;
                }
                if ethereal {
                    if !self.ethereal_can_pass(next) {
                        continue;
                    }
                } else {
                    if next == target_pos
                        || !self.monster_tile_walkable(next)
                        || self.blocking_furniture_at(next.x, next.y).is_some()
                        || self.map.edge_blocked(current.x, current.y, next.x, next.y)
                        || !self.monster_can_enter(enemy, next, target)
                    {
                        continue;
                    }
                }
                visited[uy][ux] = true;
                depth[uy][ux] = steps + 1;
                parent[uy][ux] = Some(current);
                queue.push_back(next);
            }
        }
        if candidates.is_empty() {
            return None;
        }
        candidates.sort_by_key(|(pos, steps, nearby)| (*steps, *nearby, pos.y, pos.x));
        let (mut cursor, ..) = candidates[0];
        let mut path = vec![cursor];
        while cursor != start {
            let previous = parent[cursor.y as usize][cursor.x as usize]?;
            path.push(previous);
            cursor = previous;
        }
        path.reverse();
        Some(path)
    }

    /// Camino para un atacante a distancia. Si `retreat` es true busca una
    /// casilla más lejos del objetivo pero dentro de alcance y con línea de
    /// visión; si es false, la más cercana alcanzable que permita disparar.
    fn ranged_path(
        &self,
        enemy: EntityId,
        target: EntityId,
        max_steps: u32,
        retreat: bool,
    ) -> Option<Vec<Position>> {
        let start = self.position_of(enemy)?;
        let target_pos = self.position_of(target)?;
        let entity = self.entity(enemy)?;
        let range = entity.attack_range().max(1) as i32;
        let min_range = entity
            .weapon
            .as_ref()
            .map(|weapon| weapon.min_range as i32)
            .unwrap_or(1);
        let hard = self.difficulty == crate::game::Difficulty::Hard;
        let width = self.map.width;
        let height = self.map.height;
        let mut visited = vec![vec![false; width]; height];
        let mut parent: Vec<Vec<Option<Position>>> = vec![vec![None; width]; height];
        let mut depth = vec![vec![u32::MAX; width]; height];
        let mut queue = VecDeque::new();
        queue.push_back(start);
        visited[start.y as usize][start.x as usize] = true;
        depth[start.y as usize][start.x as usize] = 0;
        let mut candidates: Vec<(Position, u32, i32, i32)> = Vec::new();

        while let Some(current) = queue.pop_front() {
            let steps = depth[current.y as usize][current.x as usize];
            if current != start {
                let distance = current.manhattan(&target_pos);
                let in_range = distance >= min_range && distance <= range;
                if in_range && self.line_of_sight_ignoring(current, target_pos, enemy) {
                    let nearby_heroes = if hard {
                        self.living_heroes()
                            .into_iter()
                            .filter(|hero| {
                                self.position_of(*hero)
                                    .is_some_and(|pos| pos.is_orthogonal_adjacent(&current))
                            })
                            .count() as i32
                    } else {
                        0
                    };
                    if !retreat || distance > 1 {
                        candidates.push((current, steps, distance, nearby_heroes));
                    }
                }
            }
            if steps >= max_steps {
                continue;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let next = current.offset(dx, dy);
                if !self.map.in_bounds(next.x, next.y) || next == target_pos {
                    continue;
                }
                let ux = next.x as usize;
                let uy = next.y as usize;
                if visited[uy][ux]
                    || !self.monster_tile_walkable(next)
                    || self.blocking_furniture_at(next.x, next.y).is_some()
                    || self.map.edge_blocked(current.x, current.y, next.x, next.y)
                {
                    continue;
                }
                if let Some(entity) = self.entity_at(next.x, next.y)
                    && entity.id != enemy
                    && !self.tile_allows_sharing(next.x, next.y)
                {
                    continue;
                }
                visited[uy][ux] = true;
                depth[uy][ux] = steps + 1;
                parent[uy][ux] = Some(current);
                queue.push_back(next);
            }
        }

        if candidates.is_empty() {
            return None;
        }
        if retreat {
            // Menos héroes alrededor, luego más distancia y menos pasos.
            candidates.sort_by_key(|(pos, steps, distance, nearby)| {
                (*nearby, u32::MAX - *distance as u32, *steps, pos.y, pos.x)
            });
        } else {
            // Lo antes posible, luego lo más lejos dentro del alcance.
            candidates.sort_by_key(|(pos, steps, distance, nearby)| {
                (*steps, u32::MAX - *distance as u32, *nearby, pos.y, pos.x)
            });
        }
        let (mut cursor, ..) = candidates[0];
        let mut path = vec![cursor];
        while cursor != start {
            let previous = parent[cursor.y as usize][cursor.x as usize]?;
            path.push(previous);
            cursor = previous;
        }
        path.reverse();
        Some(path)
    }

    fn move_enemy_along(
        &mut self,
        enemy: EntityId,
        path: &[Position],
        movement: u32,
        target: EntityId,
        dice: &mut dyn Dice,
        events: &mut Vec<Event>,
    ) -> u32 {
        let mut current = self.position_of(enemy).unwrap_or(path[0]);
        if self.enemy_is_ethereal(enemy) {
            let steps = self.ethereal_path_prefix(enemy, path, movement);
            for next in path.iter().skip(1).copied().take(steps) {
                if let Some(entity) = self.entity_mut(enemy) {
                    entity.position = next;
                    entity.in_pit = false;
                }
                events.push(Event::MonsterMoved {
                    enemy,
                    name: self
                        .entity(enemy)
                        .map(|entity| entity.name().to_string())
                        .unwrap_or_default(),
                    from: current,
                    to: next,
                });
                current = next;
            }
            return steps as u32;
        }
        let mut spent = 0u32;
        let agile = self
            .entity(enemy)
            .is_some_and(|e| e.abilities.agile || e.abilities.dragon_flight);
        for next in path.iter().skip(1).copied() {
            let cost = if self.hindering_at(next.x, next.y) && !agile {
                2
            } else {
                1
            };
            if spent + cost > movement {
                break;
            }
            if !self.monster_can_enter(enemy, next, target)
                || self.map.edge_blocked(current.x, current.y, next.x, next.y)
            {
                break;
            }
            let is_pit = matches!(
                self.map.tile_at(next.x, next.y),
                Some(Tile::Pit { active: true, .. })
            );
            if let Some(entity) = self.entity_mut(enemy) {
                entity.position = next;
                entity.in_pit = is_pit;
            }
            if self.bonfire_at(next.x, next.y) {
                let face = dice.face();
                if face.is_skull()
                    && let Some(entity) = self.entity_mut(enemy)
                {
                    entity.take_damage(1);
                }
            }
            events.push(Event::MonsterMoved {
                enemy,
                name: self
                    .entity(enemy)
                    .map(|entity| entity.name().to_string())
                    .unwrap_or_default(),
                from: current,
                to: next,
            });
            spent += cost;
            current = next;
            if let Some((stopped, event)) = self.abrojos_move_check(enemy, next, dice) {
                events.push(event);
                if stopped {
                    return spent;
                }
            }
        }
        spent
    }

    /// ¿Este monstruo está tapando la línea de tiro de algún aliado a
    /// distancia que, si se apartara, podría atacar al objetivo?
    #[allow(dead_code)]
    fn ranged_ally_can_use_gap(&self, enemy: EntityId, target: EntityId) -> bool {
        let Some(target_pos) = self.position_of(target) else {
            return false;
        };
        self.living_enemies().into_iter().any(|other| {
            if other == enemy {
                return false;
            }
            let Some(entity) = self.entity(other) else {
                return false;
            };
            if !entity.active || entity.dormant || !entity.has_ranged_attack() {
                return false;
            }
            if self.can_attack(other, target) {
                return false;
            }
            let Some(pos) = self.position_of(other) else {
                return false;
            };
            let distance = pos.manhattan(&target_pos) as u32;
            let min_range = entity
                .weapon
                .as_ref()
                .map(|weapon| weapon.min_range)
                .unwrap_or(1);
            if distance < min_range || distance > entity.attack_range() {
                return false;
            }
            // Si el único bloqueo era este monstruo, al apartarse queda línea.
            self.line_of_sight_ignoring(pos, target_pos, enemy)
        })
    }

    fn monster_path(&self, enemy: EntityId, goal: EntityId) -> Option<Vec<Position>> {
        let start = self.position_of(enemy)?;
        let goal_pos = self.position_of(goal)?;
        let width = self.map.width;
        let height = self.map.height;
        let mut visited = vec![vec![false; width]; height];
        let mut parent: Vec<Vec<Option<Position>>> = vec![vec![None; width]; height];
        let mut queue = VecDeque::new();
        queue.push_back(start);
        visited[start.y as usize][start.x as usize] = true;
        let ethereal = self.enemy_is_ethereal(enemy);

        while let Some(current) = queue.pop_front() {
            // Destino: la casilla del objetivo (si se puede compartir) o una
            // adyacente ortogonal desde la que atacar cuerpo a cuerpo. Un
            // etéreo nunca termina sobre el objetivo: debe pisar una casilla
            // libre adyacente dentro del mismo espacio transitable.
            // La adyacencia debe tener el borde libre: una casilla al otro
            // lado de un muro o puerta cerrada no sirve para atacar.
            let adjacent_clear = current.is_orthogonal_adjacent(&goal_pos)
                && !self
                    .map
                    .edge_blocked(current.x, current.y, goal_pos.x, goal_pos.y);
            let reached = if ethereal {
                current != goal_pos && adjacent_clear && self.ethereal_can_end_at(enemy, current)
            } else {
                current == goal_pos
                    || (adjacent_clear && self.monster_can_enter(enemy, current, goal))
            };
            if reached {
                let mut path = vec![current];
                let mut cursor = current;
                while cursor != start {
                    let parent_pos = parent[cursor.y as usize][cursor.x as usize]?;
                    path.push(parent_pos);
                    cursor = parent_pos;
                }
                path.reverse();
                return Some(path);
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let next = current.offset(dx, dy);
                if !self.map.in_bounds(next.x, next.y) {
                    continue;
                }
                let ux = next.x as usize;
                let uy = next.y as usize;
                if visited[uy][ux] {
                    continue;
                }
                if ethereal {
                    // Atraviesa muros, muebles y figuras; solo importa que la
                    // zona esté descubierta.
                    if !self.ethereal_can_pass(next) {
                        continue;
                    }
                } else {
                    if !self.monster_tile_walkable(next) {
                        continue;
                    }
                    if self.blocking_furniture_at(next.x, next.y).is_some() {
                        continue;
                    }
                    if self.map.edge_blocked(current.x, current.y, next.x, next.y) {
                        continue;
                    }
                    // Solo se pisa una casilla ocupada si permite compartir.
                    if let Some(entity) = self.entity_at(next.x, next.y)
                        && entity.id != enemy
                        && !self.tile_allows_sharing(next.x, next.y)
                    {
                        continue;
                    }
                }
                visited[uy][ux] = true;
                parent[uy][ux] = Some(current);
                queue.push_back(next);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::Map;

    fn board_with_wall_and_door(door_open: bool) -> (Board, EntityId, EntityId) {
        let map = Map::parse(
            "[TILES]\n\
             ########\n\
             #111111#\n\
             #111111#\n\
             #222222#\n\
             #222222#\n\
             ########\n\
             [ENTITIES]\n\
             Hero, 1, 2, 1, Human, Barbarian, broad_sword\n\
             Enemy, 1, 3, 2, Orc, Warrior, -\n\
             [DOORS]\n\
             5, 2, S",
        )
        .unwrap();
        let mut board = Board::new(map);
        board.map.doors[0].open = door_open;
        let hero = board.living_heroes()[0];
        let enemy = board.living_enemies()[0];
        (board, enemy, hero)
    }

    #[test]
    fn monster_path_does_not_stop_adjacent_through_a_wall() {
        let (board, enemy, hero) = board_with_wall_and_door(true);
        let hero_pos = board.position_of(hero).unwrap();
        assert_eq!(hero_pos, Position::new(1, 2));
        assert!(board.map.edge_blocked(1, 2, 1, 3));
        let path = board
            .monster_path(enemy, hero)
            .expect("debe existir ruta por la puerta abierta");
        let end = *path.last().unwrap();
        assert!(end.is_orthogonal_adjacent(&hero_pos));
        assert!(
            !board.map.edge_blocked(end.x, end.y, hero_pos.x, hero_pos.y),
            "el destino debe estar en la misma sala, no al otro lado del muro"
        );
        assert!(
            path.iter().any(|p| p.x == 5 && (p.y == 2 || p.y == 3)),
            "la ruta debe cruzar la puerta: {path:?}"
        );
    }

    #[test]
    fn monster_path_waits_when_only_wall_separates_rooms() {
        let (board, enemy, hero) = board_with_wall_and_door(false);
        assert!(
            board.monster_path(enemy, hero).is_none(),
            "con la puerta cerrada no debe acercarse pegado al muro"
        );
    }
}
