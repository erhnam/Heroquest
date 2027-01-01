use crate::entity::shared::spell::MonkStyle;
use crate::entity::shared::{SpellEffect, SpellElement};
use crate::entity::{EntityId, Position};
use crate::game::board::Board;
use crate::game::event::Event;
use crate::map::Tile;
use crate::turn::HeroTurnState;

/// Decisiones adicionales que algunas plegarias piden antes de resolver.
#[derive(Clone, Copy, Default)]
struct CastResolution<'a> {
    light_allocations: Option<&'a [(EntityId, u8)]>,
    restore_choices: Option<&'a [(EntityId, bool)]>,
    fairy_action: Option<crate::game::event::FairyAction>,
}

impl Board {
    /// Lanza un hechizo. Los hechizos son de un solo uso por misión.
    pub fn cast_spell(
        &mut self,
        caster: EntityId,
        spell_index: usize,
        target: Option<EntityId>,
        turn: Option<&mut HeroTurnState>,
        dice: &mut dyn crate::dice::Dice,
    ) -> Vec<Event> {
        self.cast_spell_inner(
            caster,
            spell_index,
            target,
            CastResolution::default(),
            turn,
            dice,
        )
    }

    /// Luz purificadora: reparte 3 puntos de daño entre enemigos visibles.
    pub fn cast_spell_light(
        &mut self,
        caster: EntityId,
        spell_index: usize,
        allocations: &[(EntityId, u8)],
        turn: Option<&mut HeroTurnState>,
        dice: &mut dyn crate::dice::Dice,
    ) -> Vec<Event> {
        let Some(first) = allocations.first().map(|(id, _)| *id) else {
            return vec![Event::Info(
                "Luz purificadora debe repartir 3 puntos de daño entre enemigos visibles.".into(),
            )];
        };
        self.cast_spell_inner(
            caster,
            spell_index,
            Some(first),
            CastResolution {
                light_allocations: Some(allocations),
                restore_choices: None,
                fairy_action: None,
            },
            turn,
            dice,
        )
    }

    /// Restauración Divina: cada héroe de la sala/pasillo elige Cuerpo o Mente.
    pub fn cast_spell_restore(
        &mut self,
        caster: EntityId,
        spell_index: usize,
        choices: &[(EntityId, bool)],
        turn: Option<&mut HeroTurnState>,
        dice: &mut dyn crate::dice::Dice,
    ) -> Vec<Event> {
        self.cast_spell_inner(
            caster,
            spell_index,
            Some(caster),
            CastResolution {
                light_allocations: None,
                restore_choices: Some(choices),
                fairy_action: None,
            },
            turn,
            dice,
        )
    }

    /// Hada (Druida): curar 2 PC a un Héroe o buscar/revelar.
    pub fn cast_spell_fairy(
        &mut self,
        caster: EntityId,
        spell_index: usize,
        action: crate::game::event::FairyAction,
        turn: Option<&mut HeroTurnState>,
        dice: &mut dyn crate::dice::Dice,
    ) -> Vec<Event> {
        let target = match action {
            crate::game::event::FairyAction::Heal(id) => id,
            crate::game::event::FairyAction::Search => caster,
        };
        self.cast_spell_inner(
            caster,
            spell_index,
            Some(target),
            CastResolution {
                fairy_action: Some(action),
                ..Default::default()
            },
            turn,
            dice,
        )
    }

    /// Héroes vivos en la misma habitación o sección de pasillo que el lanzador.
    pub fn prayer_restore_allies(&self, caster: EntityId) -> Vec<EntityId> {
        if self.entity(caster).is_none() {
            return Vec::new();
        }
        self.living_heroes()
            .into_iter()
            .filter(|id| self.same_room_or_corridor_section(caster, *id))
            .collect()
    }

    fn cast_spell_inner(
        &mut self,
        caster: EntityId,
        spell_index: usize,
        target: Option<EntityId>,
        options: CastResolution<'_>,
        mut turn: Option<&mut HeroTurnState>,
        dice: &mut dyn crate::dice::Dice,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(caster_entity) = self.entity(caster) else {
            return events;
        };
        let caster_name = caster_entity.name().to_string();
        let caster_is_hero = caster_entity.is_hero();
        let mut second_spell_with_wand = false;
        if caster_is_hero {
            if caster_entity.vanish_active {
                events.push(Event::Blocked {
                    hero: caster,
                    name: caster_name.clone(),
                    reason: "Desaparecer: solo puedes moverte y abrir puertas.".into(),
                });
                return events;
            }
            let can_act = turn.as_ref().map(|t| t.can_take_action()).unwrap_or(false);
            if !can_act {
                let wand_second = turn.as_ref().is_some_and(|t| !t.turn_over && !t.must_leave)
                    && self.entity(caster).is_some_and(|e| {
                        e.is_hero()
                            && e.artifacts.iter().any(|a| a == "varita_magica")
                            && e.spells_cast_this_turn == 1
                    });
                if wand_second {
                    second_spell_with_wand = true;
                } else {
                    events.push(Event::Blocked {
                        hero: caster,
                        name: caster_name,
                        reason: "Ya has realizado tu acción.".into(),
                    });
                    return events;
                }
            }
            if self
                .entity(caster)
                .is_some_and(|e| e.spell_blocked_turns > 0)
            {
                events.push(Event::Blocked {
                    hero: caster,
                    name: caster_name.clone(),
                    reason:
                        "La magia del Héroe ha sido consumida: no puede lanzar hechizos este turno."
                            .into(),
                });
                return events;
            }
            if let Some(blocked) = self.sharing_blocked(caster) {
                events.push(blocked);
                return events;
            }
        }

        let Some(spell) = self
            .entity(caster)
            .and_then(|e| e.spells.get(spell_index).cloned())
        else {
            events.push(Event::Info("Ese hechizo no existe.".into()));
            return events;
        };
        let volley_ability = matches!(
            spell.effect,
            SpellEffect::RangerVolley | SpellEffect::RangerVolleyMulti
        );
        let already_used = self
            .entity(caster)
            .map(|e| {
                e.spell_used.get(spell_index).copied().unwrap_or(true)
                    || (volley_ability && e.ranger_volley_used())
            })
            .unwrap_or(true);
        // Los Estilos del Monje no se marcan como usados: se controlan por
        // Estilo Elemental agotado / una técnica por turno.
        // Anillo de Hechizos: el hechizo alojado puede lanzarse dos veces.
        let ring_owner = self
            .entity(caster)
            .is_some_and(|e| e.is_hero() && e.artifacts.iter().any(|a| a == "hechizos"));
        let ring_recast = already_used
            && ring_owner
            && self.entity(caster).is_some_and(|e| {
                !e.ring_spell_extra_used && e.ring_spell.is_none_or(|i| i == spell_index)
            });
        if already_used && spell.mind_cost == 0 && spell.element != SpellElement::Style {
            if second_spell_with_wand {
                events.push(Event::Info(
                    "La Varita Mágica exige dos Hechizos distintos.".into(),
                ));
                return events;
            }
            if !ring_recast {
                events.push(Event::Info(format!(
                    "{} ya ha sido lanzado en esta misión.",
                    spell.name
                )));
                return events;
            }
        }
        // Validación de Estilos Elementales del Monje.
        let style = spell.monk_style();
        if let Some(style) = style {
            let is_monk = self
                .entity(caster)
                .is_some_and(|e| e.is_hero() && e.identity.class == "Monk");
            if !is_monk {
                events.push(Event::Info(
                    "Solo el Monje puede usar Estilos Elementales.".into(),
                ));
                return events;
            }
            if spell.effect.monk_automatic() {
                events.push(Event::Info(format!(
                    "{} se activa automáticamente en su disparador; no gasta tu acción.",
                    spell.name
                )));
                return events;
            }
            if let Some(entity) = self
                .entity(caster)
                .filter(|e| !e.monk_style_available(style))
            {
                let reason = if entity.monk_technique_used {
                    "Ya has activado una Técnica en este turno.".to_string()
                } else if entity.monk_styles_exhausted[style.index()] {
                    format!("El Estilo Elemental de {} está agotado.", style.label())
                } else {
                    "El Estilo de Fuego exige haber agotado antes Aire, Tierra y Agua.".to_string()
                };
                events.push(Event::Info(reason));
                return events;
            }
        }

        // Objetivo por defecto: el propio lanzador para efectos beneficiosos.
        let target_id = match spell.effect {
            SpellEffect::WrathFire
            | SpellEffect::Fireball
            | SpellEffect::Genie
            | SpellEffect::Stun
            | SpellEffect::Sleep
            | SpellEffect::Slow
            | SpellEffect::Cower
            | SpellEffect::WarpWood
            | SpellEffect::DeepSleep
            | SpellEffect::FlyingKick
            | SpellEffect::MonkBlazingSpirit
            | SpellEffect::MonkInfernalTouch
            | SpellEffect::PrayerLight
            | SpellEffect::RangerVolley
            | SpellEffect::RangerVolleyMulti => match target {
                Some(id) => id,
                None => {
                    events.push(Event::Info(format!("{} necesita un objetivo.", spell.name)));
                    return events;
                }
            },
            _ => target.unwrap_or(caster),
        };

        let Some(target_entity) = self.entity(target_id) else {
            events.push(Event::Info("El objetivo ya no está en el tablero.".into()));
            return events;
        };
        if !target_entity.is_alive() {
            events.push(Event::Info("El objetivo ya está derrotado.".into()));
            return events;
        }
        if target_id != caster && target_entity.vanish_active {
            events.push(Event::Info(
                "Desaparecer: el Héroe no puede ser afectado por hechizos.".into(),
            ));
            return events;
        }

        let same_position = self
            .entity(caster)
            .map(|c| c.position == target_entity.position)
            .unwrap_or(false);
        let weapon_ability = matches!(
            spell.effect,
            SpellEffect::RangerVolley | SpellEffect::RangerVolleyMulti | SpellEffect::RangerLethal
        );
        let visible = same_position
            || self
                .entity(caster)
                .map(|c| {
                    let bow_los = matches!(
                        spell.effect,
                        SpellEffect::RangerVolley | SpellEffect::RangerVolleyMulti
                    ) && c
                        .weapon
                        .as_ref()
                        .is_some_and(|w| w.name.eq_ignore_ascii_case("Arco Élfico"));
                    if bow_los {
                        self.line_of_sight_ignoring_allies(c.position, target_entity.position)
                    } else {
                        self.line_of_sight(c.position, target_entity.position)
                    }
                })
                .unwrap_or(false);
        if !visible {
            events.push(Event::Info("El objetivo no está a la vista.".into()));
            return events;
        }

        // Luz purificadora: valida el reparto antes de consumir la acción.
        let mut light_plan: Option<Vec<(EntityId, u8)>> = None;
        if spell.effect == SpellEffect::PrayerLight {
            let mut plan: Vec<(EntityId, u8)> = Vec::new();
            match options.light_allocations {
                Some(list) => {
                    for (id, amount) in list {
                        if *amount == 0 {
                            continue;
                        }
                        if let Some((_, total)) = plan.iter_mut().find(|(eid, _)| eid == id) {
                            *total = total.saturating_add(*amount);
                        } else {
                            plan.push((*id, *amount));
                        }
                    }
                }
                None => plan.push((target_id, 3)),
            }
            let total: u16 = plan.iter().map(|(_, amount)| u16::from(*amount)).sum();
            if plan.is_empty() || total != 3 {
                events.push(Event::Info(
                    "Luz purificadora debe repartir exactamente 3 puntos de daño.".into(),
                ));
                return events;
            }
            let all_valid = plan.iter().all(|(id, _)| {
                self.entity(*id)
                    .is_some_and(|e| e.is_enemy() && e.is_alive() && self.can_see(caster, e.id))
            });
            if !all_valid {
                events.push(Event::Info(
                    "Luz purificadora solo puede repartirse entre enemigos visibles.".into(),
                ));
                return events;
            }
            light_plan = Some(plan);
        }

        let target_name = target_entity.name().to_string();
        let target_pos = target_entity.position;
        let target_is_enemy = target_entity.is_enemy();
        let target_is_hero = target_entity.is_hero();
        let target_resistant = target_entity.abilities.magic_resistant;
        let target_fire_immune = target_entity.abilities.fire_immune;
        let target_mind_immune = target_entity.abilities.sleep_immune
            || (target_entity.is_enemy() && target_entity.vitality.mind == 0);
        let target_only_spirit = target_entity.only_spirit_blade;
        let target_counter =
            target_entity.abilities.counter_spell && target_entity.is_enemy() && !weapon_ability;
        let target_shield =
            target_entity.spell_shield && !caster_is_hero && target_is_hero && !weapon_ability;
        if target_shield {
            if let Some(entity) = self.entity_mut(target_id) {
                entity.spell_shield = false;
            }
            if caster_is_hero && let Some(turn) = turn {
                turn.take_action();
            }
            events.push(Event::SpellCast {
                caster,
                caster_name,
                spell: spell.name,
                target_name: Some(target_name),
                target_pos: Some(target_pos),
                text: "¡Resistencia Mágica! El hechizo queda anulado".into(),
            });
            return events;
        }
        if target_counter && caster_is_hero && !target_only_spirit {
            if let Some(entity) = self.entity_mut(target_id) {
                entity.abilities.counter_spell = false;
            }
            if let Some(turn) = turn {
                turn.take_action();
            }
            events.push(Event::SpellCast {
                caster,
                caster_name,
                spell: spell.name,
                target_name: Some(target_name),
                target_pos: Some(target_pos),
                text: "¡Contrahechizo! El hechizo queda cancelado".into(),
            });
            return events;
        }
        let target_mirror = target_entity.magic_mirror_ready
            && target_entity.is_enemy()
            && caster_is_hero
            && !target_only_spirit
            && !weapon_ability;
        if target_mirror {
            if let Some(entity) = self.entity_mut(target_id) {
                entity.magic_mirror_ready = false;
            }
            if let Some(entity) = self.entity_mut(caster) {
                entity.take_damage(1);
            }
            if let Some(turn) = turn {
                turn.take_action();
            }
            events.push(Event::SpellCast {
                caster,
                caster_name,
                spell: spell.name,
                target_name: Some(target_name),
                target_pos: Some(target_pos),
                text: "¡Reflexión! El hechizo rebota y golpea al lanzador.".into(),
            });
            return events;
        }
        if target_only_spirit {
            let fire_allowed = target_entity.vulnerable_fire
                && matches!(spell.effect, SpellEffect::WrathFire | SpellEffect::Fireball);
            if !fire_allowed {
                // Ningún hechizo afecta al Señor de los Brujos salvo los de
                // fuego cuando la misión lo permite (trowl M10).
                if caster_is_hero && let Some(turn) = turn {
                    turn.take_action();
                }
                events.push(Event::SpellCast {
                    caster,
                    caster_name,
                    spell: spell.name,
                    target_name: Some(target_name),
                    target_pos: Some(target_pos),
                    text: "el Señor de los Brujos es inmune a la hechicería".into(),
                });
                return events;
            }
        }
        let mut text = String::new();
        let mut valid_target = true;
        let mut style_used = false;

        match spell.effect {
            SpellEffect::WrathFire => {
                if !target_is_enemy {
                    valid_target = false;
                } else if target_resistant || target_fire_immune {
                    text = "el objetivo resiste la magia".into();
                } else {
                    // El monstruo tira 1 rojo: con 5-6 niega el daño.
                    let roll = dice.d6();
                    let save = roll >= 5;
                    if !save && let Some(entity) = self.entity_mut(target_id) {
                        entity.take_damage(1);
                    }
                    let killed = self.entity(target_id).is_some_and(|e| !e.is_alive());
                    events.push(Event::SpellRoll {
                        caster: Some(caster),
                        caster_name: caster_name.clone(),
                        spell: spell.name.clone(),
                        faces: vec![roll],
                        result: if save {
                            "5-6: resiste (0 de daño)".into()
                        } else if killed {
                            "1 de daño. ¡Eliminado!".into()
                        } else {
                            "1 de daño".into()
                        },
                        target: Some(target_id),
                        target_name: Some(target_name.clone()),
                        damage: if save { 0 } else { 1 },
                        killed,
                    });
                    text = if save {
                        "el monstruo resiste las llamas".into()
                    } else if killed {
                        "1 de daño. ¡Eliminado!".into()
                    } else {
                        "1 de daño".into()
                    };
                }
            }
            SpellEffect::Fireball => {
                if !target_is_enemy {
                    valid_target = false;
                } else if target_resistant || target_fire_immune {
                    text = "el objetivo resiste la magia".into();
                } else {
                    let faces = vec![dice.d6(), dice.d6()];
                    let reductions = faces.iter().filter(|value| **value >= 5).count() as u8;
                    let damage = 2u8.saturating_sub(reductions);
                    if damage > 0
                        && let Some(entity) = self.entity_mut(target_id)
                    {
                        entity.take_damage(damage);
                    }
                    let killed = self.entity(target_id).is_some_and(|e| !e.is_alive());
                    events.push(Event::SpellRoll {
                        caster: Some(caster),
                        caster_name: caster_name.clone(),
                        spell: spell.name.clone(),
                        faces,
                        result: format!(
                            "{reductions} reducción(es): {damage} de daño{}",
                            if killed { " ¡Eliminado!" } else { "" }
                        ),
                        target: Some(target_id),
                        target_name: Some(target_name.clone()),
                        damage,
                        killed,
                    });
                    text = if killed {
                        format!("{damage} de daño. ¡Eliminado!")
                    } else {
                        format!("{damage} de daño")
                    };
                }
            }
            SpellEffect::Valour(bonus) => {
                // Cuento Inspirador: no sobre uno mismo.
                if !target_is_hero || (spell.element == SpellElement::Charm && target_id == caster)
                {
                    valid_target = false;
                } else if let Some(entity) = self.entity_mut(target_id) {
                    entity.valour = bonus;
                    entity.valour_breaks_no_los = spell.element == SpellElement::Fire;
                    text = format!("+{bonus} dados el próximo ataque");
                }
            }
            SpellEffect::Genie => {
                if !target_is_enemy {
                    valid_target = false;
                } else if target_resistant {
                    text = "el objetivo resiste la magia".into();
                } else {
                    // El Genio ataca con 5 dados; el objetivo defiende normal.
                    let attack_hits = crate::dice::roll_attack(dice, 5);
                    let defense_dice = self
                        .entity(target_id)
                        .map(|e| e.defense_dice())
                        .unwrap_or(0);
                    let defender_is_hero = false;
                    let defense_blocks = if attack_hits == 0 {
                        0
                    } else {
                        crate::dice::roll_defense(dice, defense_dice, defender_is_hero)
                    };
                    let damage = attack_hits.saturating_sub(defense_blocks);
                    if let Some(entity) = self.entity_mut(target_id) {
                        entity.take_damage(damage);
                    }
                    text = format!("el Genio causa {damage} de daño");
                }
            }
            SpellEffect::Stun => {
                if !target_is_enemy {
                    valid_target = false;
                } else if target_mind_immune {
                    text = "el objetivo es inmune a perder el turno".into();
                } else if let Some(entity) = self.entity_mut(target_id) {
                    entity.stunned_turns = entity.stunned_turns.saturating_add(1);
                    text = "pierde su siguiente turno".into();
                }
            }
            SpellEffect::Slow => {
                if !target_is_enemy {
                    valid_target = false;
                } else if target_resistant {
                    text = "el objetivo resiste la magia".into();
                } else if let Some(entity) = self.entity_mut(target_id) {
                    entity.slowed_by = Some(caster);
                    entity.modifiers.retain(|m| m.label != "Frenar");
                    entity.add_modifier(
                        crate::entity::shared::Modifier::new(
                            "Frenar",
                            crate::entity::shared::Duration::Mission,
                        )
                        .attack_bonus(-1)
                        .defense_bonus(-1),
                    );
                    text = "Frenar: movimiento 1 y -1 dado al atacar/defender mientras siga a la vista".into();
                }
            }
            SpellEffect::Sleep => {
                if !target_is_enemy {
                    valid_target = false;
                } else {
                    let undead = ["skeleton", "zombie", "mummy"].contains(
                        &crate::entity::enemy::normalize_race(
                            &self.entity(target_id).unwrap().identity.race,
                        )
                        .as_str(),
                    );
                    if undead {
                        events.push(Event::Info(
                            "No funciona contra Momias, Zombis o Esqueletos.".into(),
                        ));
                        return events;
                    }
                    if target_mind_immune {
                        text = "el objetivo es inmune al sueño".into();
                    } else if self.mind_break(target_id, dice) {
                        text = "el monstruo resiste el sueño (saca un 6)".into();
                    } else if let Some(entity) = self.entity_mut(target_id) {
                        entity.sleeping = true;
                        text = "duerme profundamente".into();
                    }
                }
            }
            SpellEffect::Cower => {
                if !target_is_enemy {
                    valid_target = false;
                } else if target_mind_immune {
                    text = "el objetivo es inmune al miedo".into();
                } else if let Some(entity) = self.entity_mut(target_id) {
                    entity.cowering = true;
                    text = "atacará con 1 dado".into();
                }
            }
            SpellEffect::DemonForm => {
                if target_id != caster {
                    valid_target = false;
                } else if let Some(entity) = self.entity_mut(target_id) {
                    entity.demon_form = true;
                    text = "+1 ataque e ignora fosos hasta sufrir daño".into();
                }
            }
            SpellEffect::BearForm => {
                if target_id != caster {
                    valid_target = false;
                } else if let Some(entity) = self.entity_mut(target_id) {
                    entity.bear_form = true;
                    text = "+1 defensa y +1 ataque contra Monstruos adyacentes hasta sufrir daño"
                        .into();
                }
            }
            SpellEffect::DarkWings => {
                if target_id != caster {
                    valid_target = false;
                } else if let Some(entity) = self.entity_mut(target_id) {
                    entity.dark_wings = true;
                    text = "Alas Oscuras responde al sufrir daño: lo anula y teletransporta".into();
                }
            }
            SpellEffect::HealMajor => {
                if !target_is_hero {
                    valid_target = false;
                } else if let Some(entity) = self.entity_mut(target_id) {
                    let before = entity.vitality.body;
                    entity.heal(4);
                    text = format!(
                        "restaura {} Puntos Corporales",
                        entity.vitality.body - before
                    );
                }
            }
            SpellEffect::HealingSong => {
                // El lanzador y los héroes que puede ver recuperan 2.
                let caster_pos = self.entity(caster).map(|e| e.position);
                let mut healed = Vec::new();
                let allies: Vec<EntityId> = self
                    .living_heroes()
                    .into_iter()
                    .filter(|id| {
                        self.entity(*id).is_some_and(|e| !e.vanish_active)
                            && (*id == caster
                                || caster_pos.is_some_and(|p| {
                                    self.entity(*id)
                                        .is_some_and(|e| self.line_of_sight(p, e.position))
                                }))
                    })
                    .collect();
                let mut total = 0;
                for ally in allies {
                    if let Some(entity) = self.entity_mut(ally) {
                        let before = entity.vitality.body;
                        entity.heal(2);
                        total += entity.vitality.body - before;
                        healed.push(entity.name().to_string());
                    }
                }
                if healed.is_empty() {
                    valid_target = false;
                } else {
                    text = format!("{} recuperan {total} en total", healed.join(", "));
                }
            }
            SpellEffect::RockSkin => {
                if !target_is_hero {
                    valid_target = false;
                } else if let Some(entity) = self.entity_mut(target_id) {
                    entity.rock_skin = true;
                    text = "+1 defensa hasta sufrir daño".into();
                }
            }
            SpellEffect::Gale => {
                if !target_is_hero {
                    valid_target = false;
                } else {
                    let mut doubled_now = false;
                    if target_id == caster
                        && let Some(t) = turn.as_deref_mut()
                        && let Some(n) = t.pending_move
                    {
                        t.pending_move = Some(n.saturating_mul(2).min(8));
                        doubled_now = true;
                    }
                    if let Some(entity) = self.entity_mut(target_id) {
                        entity.double_move = !doubled_now;
                        text = "tirará el doble de dados al moverse".into();
                    }
                }
            }
            SpellEffect::Mist => {
                if !target_is_hero {
                    valid_target = false;
                } else {
                    let defer = target_id == caster
                        && turn
                            .as_deref()
                            .is_some_and(|t| (t.moved && t.movement_remaining == 0) || t.turn_over);
                    if let Some(entity) = self.entity_mut(target_id) {
                        entity.fog_deferred = defer;
                        if !defer {
                            entity.fog = true;
                        }
                        text = "se mueve sin ser visto entre monstruos".into();
                    }
                }
            }
            SpellEffect::PassWalls => {
                if !target_is_hero {
                    valid_target = false;
                } else {
                    let defer = target_id == caster
                        && turn
                            .as_deref()
                            .is_some_and(|t| (t.moved && t.movement_remaining == 0) || t.turn_over);
                    if let Some(entity) = self.entity_mut(target_id) {
                        entity.phase_walls_deferred = defer;
                        if !defer {
                            entity.phase_walls = true;
                        }
                        text = "atravesará paredes en su siguiente movimiento".into();
                    }
                }
            }
            SpellEffect::FairyReveal => {
                let action = options.fairy_action.unwrap_or_else(|| {
                    if target_id == caster {
                        crate::game::event::FairyAction::Search
                    } else {
                        crate::game::event::FairyAction::Heal(target_id)
                    }
                });
                match action {
                    crate::game::event::FairyAction::Heal(heal_id) => {
                        if !self
                            .entity(heal_id)
                            .is_some_and(|e| e.is_hero() && e.is_alive())
                        {
                            valid_target = false;
                        } else {
                            let heal_name = self
                                .entity(heal_id)
                                .map(|e| e.name().to_string())
                                .unwrap_or_default();
                            if let Some(entity) = self.entity_mut(heal_id) {
                                let before = entity.vitality.body;
                                entity.heal(2);
                                text = format!(
                                    "el Hada restaura {} Puntos Corporales a {}",
                                    entity.vitality.body - before,
                                    heal_name
                                );
                            }
                        }
                    }
                    crate::game::event::FairyAction::Search => {
                        if !target_is_hero {
                            valid_target = false;
                        } else {
                            let mut found = 0;
                            for y in 0..self.map.height as i32 {
                                for x in 0..self.map.width as i32 {
                                    if !self.map.is_visible(x, y) {
                                        continue;
                                    }
                                    let undetectable =
                                        self.map.undetectable_traps.contains(&(x, y));
                                    match self.map.tile_at_mut(x, y) {
                                        Some(Tile::Trap {
                                            kind,
                                            discovered,
                                            active: true,
                                            ..
                                        }) if !*discovered
                                            && !undetectable
                                            && *kind != crate::map::TrapType::WanderingMonster =>
                                        {
                                            *discovered = true;
                                            found += 1;
                                        }
                                        Some(Tile::Pit {
                                            discovered,
                                            active: true,
                                            ..
                                        }) if !*discovered && !undetectable => {
                                            *discovered = true;
                                            found += 1;
                                        }
                                        Some(Tile::SecretDoor { discovered, .. })
                                            if !*discovered =>
                                        {
                                            *discovered = true;
                                            found += 1;
                                        }
                                        _ => {}
                                    }
                                }
                            }
                            // Revela trampas de muebles en zonas visibles.
                            let mut reveal_furniture = Vec::new();
                            for (i, furniture) in self.map.furniture.iter().enumerate() {
                                let mut any_visible = false;
                                for y in furniture.y..furniture.y + furniture.height as i32 {
                                    for x in furniture.x..furniture.x + furniture.width as i32 {
                                        if self.map.is_visible(x, y) {
                                            any_visible = true;
                                            break;
                                        }
                                    }
                                    if any_visible {
                                        break;
                                    }
                                }
                                if any_visible {
                                    reveal_furniture.push(i);
                                }
                            }
                            for i in reveal_furniture {
                                if let Some(furniture) = self.map.furniture.get_mut(i)
                                    && let Some(trap) = furniture.trap.as_mut()
                                    && trap.active
                                    && !trap.discovered
                                {
                                    trap.discovered = true;
                                    found += 1;
                                }
                            }
                            // Puertas secretas de borde visibles desde alguna de sus
                            // dos casillas: pasan a ser puertas normales cerradas.
                            let mut revealed_doors = Vec::new();
                            for (i, door) in self.map.doors.iter().enumerate() {
                                if !door.secret {
                                    continue;
                                }
                                let (nx, ny) =
                                    crate::map::Map::edge_neighbor(door.x, door.y, door.dir);
                                if self.map.is_visible(door.x, door.y)
                                    || self.map.is_visible(nx, ny)
                                {
                                    revealed_doors.push(i);
                                }
                            }
                            for i in revealed_doors {
                                if let Some(door) = self.map.doors.get_mut(i) {
                                    door.secret = false;
                                    door.was_secret = true;
                                    found += 1;
                                }
                            }
                            text = if found == 0 {
                                "el Hada no encuentra trampas ni puertas nuevas".into()
                            } else {
                                format!("el Hada revela {found} trampas y puertas")
                            };
                        }
                    }
                }
            }
            // --- Estilos Elementales del Monje (HQ21) ---
            SpellEffect::MonkStormEye => {
                if target_id != caster || !target_is_hero {
                    valid_target = false;
                } else {
                    let cpos = self.entity(caster).map(|e| e.position);
                    let foes: Vec<EntityId> = cpos
                        .map(|p| {
                            self.living_enemies()
                                .into_iter()
                                .filter(|id| {
                                    self.entity(*id).is_some_and(|e| {
                                        !e.dormant
                                            && (e.position.is_orthogonal_adjacent(&p)
                                                || e.position.is_diagonal(&p))
                                    })
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    if foes.is_empty() {
                        events.push(Event::Info(
                            "Ojo de la Tormenta: no hay enemigos adyacentes.".into(),
                        ));
                        return events;
                    }
                    if !self
                        .entity_mut(caster)
                        .is_some_and(|e| e.use_monk_style(MonkStyle::Air))
                    {
                        events.push(Event::Info("El Estilo de Aire no está disponible.".into()));
                        return events;
                    }
                    style_used = true;
                    let saved_weapon = self.entity(caster).and_then(|e| e.weapon.clone());
                    let saved_diagonal = self
                        .entity(caster)
                        .map(|e| e.abilities.can_attack_diagonal)
                        .unwrap_or(false);
                    if let Some(entity) = self.entity_mut(caster) {
                        entity.weapon = None;
                        entity.abilities.can_attack_diagonal = true;
                    }
                    let mut count = 0;
                    for foe in foes {
                        if self.entity(foe).is_some_and(|e| e.is_alive()) {
                            let mut tmp_turn = HeroTurnState::default();
                            let evs =
                                self.spell_attack_action(caster, foe, Some(&mut tmp_turn), dice);
                            count += evs
                                .iter()
                                .filter(|ev| matches!(ev, Event::AttackResolved { .. }))
                                .count();
                            events.extend(evs);
                        }
                    }
                    if let Some(entity) = self.entity_mut(caster) {
                        entity.weapon = saved_weapon;
                        entity.abilities.can_attack_diagonal = saved_diagonal;
                    }
                    text = format!("Ojo de la Tormenta alcanza a {count} enemigo(s)");
                }
            }
            SpellEffect::MonkDragonFlight
            | SpellEffect::MonkMountainStrength
            | SpellEffect::MonkWhirlpool => {
                events.push(Event::Info(format!(
                    "{} se activa automáticamente cuando corresponde.",
                    spell.name
                )));
                return events;
            }
            SpellEffect::MonkSpeakStone => {
                if target_id != caster || !target_is_hero {
                    valid_target = false;
                } else if !self.visible_enemies(caster).is_empty() {
                    events.push(Event::Info(
                        "No puedes buscar con monstruos visibles.".into(),
                    ));
                    return events;
                } else {
                    let mut tmp1 = HeroTurnState::default();
                    events.extend(self.search_traps(caster, &mut tmp1));
                    let mut tmp2 = HeroTurnState::default();
                    events.extend(self.search_secret_doors(caster, &mut tmp2));
                    text = "Hablar con la Piedra: puertas secretas y trampas".into();
                }
            }
            SpellEffect::MonkTide => {
                if target_id != caster || !target_is_hero {
                    valid_target = false;
                } else if let Some(t) = turn.as_deref_mut() {
                    t.allow_split_move = true;
                    text = "Marejada: reparte tu movimiento antes y después de la acción".into();
                }
            }
            SpellEffect::MonkBlazingSpirit => {
                if !target_is_enemy {
                    valid_target = false;
                } else {
                    let (Some(cpos), Some(tpos)) = (
                        self.entity(caster).map(|e| e.position),
                        self.entity(target_id).map(|e| e.position),
                    ) else {
                        return events;
                    };
                    let dx = tpos.x - cpos.x;
                    let dy = tpos.y - cpos.y;
                    if !(dx == 0 || dy == 0 || dx.abs() == dy.abs()) {
                        events.push(Event::Info(
                            "Espíritu Ardiente solo puede ir en línea recta o diagonal.".into(),
                        ));
                        return events;
                    }
                    let sx = dx.signum();
                    let sy = dy.signum();
                    let mut x = cpos.x + sx;
                    let mut y = cpos.y + sy;
                    let mut hits = 0u8;
                    while self.map.in_bounds(x, y) {
                        if (sx == 0 || sy == 0) && self.map.edge_blocked(x - sx, y - sy, x, y) {
                            break;
                        }
                        if !self.map.is_walkable(x, y) {
                            break;
                        }
                        let here: Vec<EntityId> = self
                            .living_enemies()
                            .into_iter()
                            .filter(|id| {
                                self.entity(*id).is_some_and(|e| {
                                    !e.dormant && e.position == Position::new(x, y)
                                })
                            })
                            .collect();
                        for foe in here {
                            let fname = self
                                .entity(foe)
                                .map(|e| e.name().to_string())
                                .unwrap_or_default();
                            if let Some(entity) = self.entity_mut(foe) {
                                entity.take_damage(2);
                            }
                            hits = hits.saturating_add(1);
                            events.push(Event::Info(format!(
                                "Espíritu Ardiente alcanza a {fname} (2 de daño)."
                            )));
                        }
                        x += sx;
                        y += sy;
                    }
                    text = format!("Espíritu Ardiente alcanza a {hits} enemigo(s)");
                }
            }
            SpellEffect::MonkInfernalTouch => {
                if !target_is_enemy
                    || !self
                        .entity(caster)
                        .is_some_and(|c| c.position.is_orthogonal_adjacent(&target_pos))
                {
                    valid_target = false;
                } else {
                    if let Some(entity) = self.entity_mut(target_id) {
                        entity.take_damage(1);
                        entity.monk_delayed_damage = entity.monk_delayed_damage.saturating_add(2);
                    }
                    text = "Toque de Infierno Infinito: 1 de daño ahora y 2 al final de su turno"
                        .into();
                }
            }
            // --- Estilos del Monje y Hazañas del Caballero ---
            SpellEffect::CounterAir => {
                if target_id != caster || !target_is_hero {
                    valid_target = false;
                } else if let Some(entity) = self.entity_mut(target_id) {
                    entity.counter_air = true;
                    text = "responderá al próximo ataque con 3 dados".into();
                }
            }
            SpellEffect::WindPath => {
                if target_id != caster || !target_is_hero {
                    valid_target = false;
                } else {
                    // Senda Aérea: el objetivo real se elige por cercanía visible;
                    // aquí el hechizo se lanza sobre uno mismo y busca enemigo.
                    // El flujo de UI pasa el enemigo como objetivo; si es héroe,
                    // se usa como "vuelo libre" junto a sí mismo.
                    let dest = self.free_adjacent_to(caster);
                    match dest {
                        Some(pos) => {
                            if let Some(entity) = self.entity_mut(caster) {
                                entity.position = pos;
                                entity.valour = 1;
                                text = format!("aparece en ({},{}) con +1 ataque", pos.x, pos.y);
                            }
                        }
                        None => {
                            events.push(Event::Info(
                                "No hay casilla libre junto al objetivo.".into(),
                            ));
                            return events;
                        }
                    }
                }
            }
            SpellEffect::Seismic => {
                if target_id != caster || !target_is_hero {
                    valid_target = false;
                } else {
                    // Golpe Sísmico: 3 dados a cada enemigo adyacente.
                    let Some(caster_pos) = self.entity(caster).map(|e| e.position) else {
                        return events;
                    };
                    let foes: Vec<EntityId> = self
                        .living_enemies()
                        .into_iter()
                        .filter(|id| {
                            self.entity(*id).is_some_and(|e| {
                                e.position.is_orthogonal_adjacent(&caster_pos)
                                    || e.position.is_diagonal(&caster_pos)
                            })
                        })
                        .collect();
                    let mut total = 0u8;
                    for foe in foes {
                        let hits = crate::dice::roll_attack(dice, 3);
                        let def = self.entity(foe).map(|e| e.defense_dice()).unwrap_or(0);
                        let asleep = self.entity(foe).map(|e| e.sleeping).unwrap_or(false);
                        let blocks = if hits == 0 || asleep {
                            0
                        } else {
                            crate::dice::roll_defense(dice, def, false)
                        };
                        let damage = hits.saturating_sub(blocks);
                        if let Some(entity) = self.entity_mut(foe) {
                            entity.take_damage(damage);
                        }
                        total += 1;
                        let _ = damage;
                    }
                    text = format!("golpe sísmico a {total} enemigo(s)");
                }
            }
            SpellEffect::StoneSkin => {
                if target_id != caster || !target_is_hero {
                    valid_target = false;
                } else if let Some(entity) = self.entity_mut(target_id) {
                    entity.stone_skin = true;
                    text = "+1 defensa hasta tu próximo turno".into();
                }
            }
            SpellEffect::FireFists => {
                let unarmed = self
                    .entity(caster)
                    .map(|e| e.is_hero() && e.weapon.is_none())
                    .unwrap_or(false);
                if target_id != caster || !target_is_hero || !unarmed {
                    if target_id == caster && target_is_hero && !unarmed {
                        events.push(Event::Info("Puños de Fuego exige atacar sin armas.".into()));
                        return events;
                    }
                    valid_target = false;
                } else if let Some(entity) = self.entity_mut(target_id) {
                    entity.valour = 2;
                    text = "+2 dados al atacar sin armas".into();
                }
            }
            SpellEffect::FlyingKick => {
                if !target_is_enemy {
                    valid_target = false;
                } else {
                    let dest = self.free_adjacent_to_target(caster, target_id);
                    match dest {
                        Some(pos) => {
                            if let Some(entity) = self.entity_mut(caster) {
                                entity.position = pos;
                                entity.valour = 1;
                            }
                            // Resuelve el ataque con +1 dado.
                            let attack_events =
                                self.spell_attack_action(caster, target_id, None, dice);
                            let killed = attack_events
                                .iter()
                                .any(|e| matches!(e, Event::AttackResolved { killed: true, .. }));
                            events.extend(attack_events);
                            if killed {
                                let target_pos = self.entity(target_id).map(|t| t.position);
                                if let (Some(tpos), Some(entity)) =
                                    (target_pos, self.entity_mut(caster))
                                {
                                    entity.position = tpos;
                                }
                                text = "patada demoledora (ocupa su casilla)".into();
                            } else {
                                text = format!("patada voladora a ({},{})", pos.x, pos.y);
                            }
                            // El hechizo consume mente y acción (los Estilos se
                            // reutilizan: no se marcan como usados).
                            if let Some(entity) = self.entity_mut(caster) {
                                entity.vitality.mind =
                                    entity.vitality.mind.saturating_sub(spell.mind_cost);
                            }
                            if let Some(t) = turn.as_deref_mut() {
                                t.take_action();
                            }
                            // Evita la doble consumición de abajo.
                            events.push(Event::SpellCast {
                                caster,
                                caster_name: caster_name.clone(),
                                spell: spell.name.clone(),
                                target_name: Some(target_name.clone()),
                                target_pos: Some(target_pos),
                                text: text.clone(),
                            });
                            return events;
                        }
                        None => {
                            events.push(Event::Info(
                                "No hay casilla libre junto al objetivo.".into(),
                            ));
                            return events;
                        }
                    }
                }
            }
            SpellEffect::HealingHands => {
                let adjacent_ally = self.entity(target_id).is_some_and(|t| {
                    t.is_hero()
                        && target_id != caster
                        && self
                            .entity(caster)
                            .is_some_and(|c| c.position.is_orthogonal_adjacent(&t.position))
                });
                if !adjacent_ally {
                    valid_target = false;
                } else if let Some(entity) = self.entity_mut(target_id) {
                    let before = entity.vitality.body;
                    entity.heal(2);
                    text = format!("cura {} Puntos Corporales", entity.vitality.body - before);
                }
            }
            SpellEffect::ShieldParry => {
                let has_shield = self.entity(caster).is_some_and(|e| {
                    e.is_hero()
                        && e.armor_items.iter().any(|i| {
                            matches!(i.as_str(), "shield" | "escudo_alba" | "escudo_pinchos")
                        })
                });
                if target_id != caster || !target_is_hero {
                    valid_target = false;
                } else if !has_shield {
                    events.push(Event::Info(
                        "Parada con Escudo requiere llevar escudo.".into(),
                    ));
                    return events;
                } else if let Some(entity) = self.entity_mut(target_id) {
                    entity.parry_ready = true;
                    text = "parará el próximo daño a un aliado adyacente".into();
                }
            }
            SpellEffect::KnightChallenge => {
                if target_id != caster || !target_is_hero {
                    valid_target = false;
                } else if let Some(entity) = self.entity_mut(target_id) {
                    entity.challenge_armed = true;
                    text = "el próximo errante vendrá a por él".into();
                }
            }
            SpellEffect::Vanish => {
                if !target_is_hero {
                    valid_target = false;
                } else if let Some(entity) = self.entity_mut(target_id) {
                    entity.vanish_active = true;
                    entity.fog = true;
                    text = "Desaparecer: invisible hasta que falle la tirada de movimiento (9-12) o lo cancele".into();
                }
            }
            SpellEffect::TimeStop => {
                if !target_is_hero {
                    valid_target = false;
                } else if let Some(entity) = self.entity_mut(target_id) {
                    entity.time_stop = true;
                    text = "jugará otro turno inmediatamente después del suyo".into();
                }
            }
            SpellEffect::HypnoticFire => {
                if target_id != caster || !target_is_hero {
                    valid_target = false;
                } else {
                    let Some(cpos) = self.entity(caster).map(|e| e.position) else {
                        return events;
                    };
                    let room = self.map.room_id_at(cpos.x, cpos.y);
                    let cells = self.search_area(cpos, room);
                    let targets: Vec<EntityId> = self
                        .entities
                        .iter()
                        .filter(|e| {
                            e.id != caster
                                && e.is_alive()
                                && !e.is_npc()
                                && !e.vanish_active
                                && cells.contains(&(e.position.x, e.position.y))
                        })
                        .map(|e| e.id)
                        .collect();
                    let mut affected = 0u8;
                    let mut details = Vec::new();
                    for id in targets {
                        let (name, mind) = match self.entity(id) {
                            Some(e) => (e.name().to_string(), e.vitality.mind),
                            None => continue,
                        };
                        let roll = dice.d6();
                        if roll > mind {
                            if let Some(e) = self.entity_mut(id) {
                                e.paralyzed_turns = e.paralyzed_turns.max(3);
                            }
                            affected = affected.saturating_add(1);
                            details.push(format!(
                                "{name} (dado {roll} > Mente {mind}, paralizado 3 turnos)"
                            ));
                        } else {
                            details.push(format!("{name} (dado {roll} <= Mente {mind})"));
                        }
                    }
                    text = if details.is_empty() {
                        "no hay otras figuras en la sala o pasillo".into()
                    } else {
                        format!(
                            "Fuego Hipnótico paraliza a {affected} figura(s): {}",
                            details.join(", ")
                        )
                    };
                }
            }
            SpellEffect::WarpWood => {
                if !target_is_enemy {
                    valid_target = false;
                } else {
                    let wooden = self
                        .entity(target_id)
                        .and_then(|e| e.weapon.as_ref())
                        .is_some_and(|w| w.is_wooden());
                    if !wooden {
                        events.push(Event::Info(
                            "El objetivo no empuña un arma de madera.".into(),
                        ));
                        return events;
                    }
                    if let Some(entity) = self.entity_mut(target_id) {
                        let weapon_name = entity
                            .weapon
                            .as_ref()
                            .map(|w| w.name.clone())
                            .unwrap_or_default();
                        entity.weapon = None;
                        entity.combat.attack = 1;
                        text = format!("{weapon_name} se tuerce y queda inutilizada");
                    }
                }
            }
            SpellEffect::Regression => {
                if !target_is_hero {
                    valid_target = false;
                } else if let Some(entity) = self.entity_mut(target_id) {
                    entity.time_stop = true;
                    entity.regression_pending = true;
                    text =
                        "Regresión: se deshará su turno y volverá a jugarlo (sin gastar tu acción)"
                            .into();
                }
            }
            SpellEffect::DeepSleep => {
                if !target_is_enemy {
                    valid_target = false;
                } else if target_mind_immune {
                    text = "el objetivo es inmune al sueño".into();
                } else {
                    let mind = self.entity(target_id).map(|e| e.vitality.mind).unwrap_or(0);
                    if !(1..=3).contains(&mind) {
                        events.push(Event::Info(
                            "Sueño Profundo solo afecta a Monstruos de 1 a 3 Puntos Mentales."
                                .into(),
                        ));
                        return events;
                    }
                    if let Some(entity) = self.entity_mut(target_id) {
                        entity.sleeping = true;
                        entity.deep_sleep = true;
                        text = "duerme profundamente hasta el siguiente turno de Zargon".into();
                    }
                }
            }
            SpellEffect::MirrorImage => {
                if !target_is_hero {
                    valid_target = false;
                } else if let Some(entity) = self.entity_mut(target_id) {
                    entity.mirror_image = true;
                    text = "una imagen protectora le acompañará hasta que deje de ver monstruos"
                        .into();
                }
            }
            SpellEffect::PrayerHeal => {
                let adjacent = target_id == caster
                    || self.entity(caster).is_some_and(|c| {
                        c.position.is_orthogonal_adjacent(&target_entity.position)
                    });
                if !target_is_hero || !adjacent {
                    valid_target = false;
                } else if let Some(entity) = self.entity_mut(target_id) {
                    let before = entity.vitality.body;
                    entity.heal(4);
                    text = format!(
                        "restaura {} Puntos Corporales",
                        entity.vitality.body - before
                    );
                }
            }
            SpellEffect::PrayerFury => {
                if target_id != caster {
                    valid_target = false;
                } else if let Some(entity) = self.entity_mut(caster) {
                    entity.furia_sigmar = true;
                    text = "su próximo ataque gana +1 dado (+2 contra no-muertos)".into();
                }
            }
            SpellEffect::PrayerRestore => {
                let allies = self.prayer_restore_allies(caster);
                let explicit = options.restore_choices.unwrap_or(&[]);
                let mut parts: Vec<String> = Vec::new();
                for ally in allies {
                    let Some((name, body_missing, mind_missing)) = self.entity(ally).map(|e| {
                        (
                            e.name().to_string(),
                            e.vitality.body < e.vitality.max_body,
                            e.vitality.mind < e.vitality.max_mind,
                        )
                    }) else {
                        continue;
                    };
                    if !body_missing && !mind_missing {
                        continue;
                    }
                    let want_mind = explicit
                        .iter()
                        .find(|(id, _)| *id == ally)
                        .map(|(_, mind)| *mind)
                        .unwrap_or(!body_missing);
                    let applied = if let Some(entity) = self.entity_mut(ally) {
                        if want_mind {
                            if entity.vitality.mind < entity.vitality.max_mind {
                                entity.vitality.mind += 1;
                                true
                            } else {
                                false
                            }
                        } else {
                            let before = entity.vitality.body;
                            entity.heal(1);
                            entity.vitality.body > before
                        }
                    } else {
                        false
                    };
                    if applied {
                        let stat = if want_mind { "Mente" } else { "Cuerpo" };
                        parts.push(format!("{name} +1 {stat}"));
                    }
                }
                text = if parts.is_empty() {
                    "no había puntos que restaurar".into()
                } else {
                    parts.join(", ")
                };
            }
            SpellEffect::PrayerLight => {
                if !target_is_enemy {
                    valid_target = false;
                } else {
                    let plan = light_plan.take().unwrap_or_else(|| vec![(target_id, 3)]);
                    let mut parts: Vec<String> = Vec::new();
                    for (id, allocated) in plan {
                        let Some(foe) = self.entity(id) else {
                            continue;
                        };
                        if foe.only_spirit_blade {
                            parts.push(format!("{} es inmune", foe.name()));
                            continue;
                        }
                        let undead = crate::entity::enemy::is_undead_race(&foe.identity.race);
                        let defense_dice = if undead { 0 } else { foe.defense_dice() };
                        let faces = if defense_dice == 0 {
                            Vec::new()
                        } else {
                            crate::dice::roll_defense_faces(dice, defense_dice, false)
                        };
                        let blocks = faces.iter().filter(|f| f.is_black()).count() as u8;
                        let damage = allocated.saturating_sub(blocks);
                        let name = foe.name().to_string();
                        if let Some(entity) = self.entity_mut(id) {
                            entity.take_damage(damage);
                        }
                        let killed = self.entity(id).is_some_and(|e| !e.is_alive());
                        let detail = if undead {
                            format!("{name} recibe {damage} sin defensa")
                        } else if blocks > 0 {
                            format!("{name} recibe {damage} ({blocks} bloqueado(s))")
                        } else {
                            format!("{name} recibe {damage}")
                        };
                        parts.push(if killed {
                            format!("{detail}, ¡eliminado!")
                        } else {
                            detail
                        });
                    }
                    text = parts.join("; ");
                }
            }
            SpellEffect::PrayerRighteousness => {
                if !target_is_hero {
                    valid_target = false;
                } else {
                    let allies: Vec<EntityId> = self
                        .living_heroes()
                        .into_iter()
                        .filter(|id| self.same_room_or_corridor_section(caster, *id))
                        .collect();
                    for ally in allies {
                        if let Some(entity) = self.entity_mut(ally) {
                            entity.sigmar_defense = true;
                            entity.sigmar_defense_caster = Some(caster);
                        }
                    }
                    text = "los héroes de la sala/pasillo defienden con +1 dado mientras veas enemigos".into();
                }
            }
            SpellEffect::PrayerJustice => {
                if !target_is_hero {
                    valid_target = false;
                } else {
                    let allies: Vec<EntityId> = self
                        .living_heroes()
                        .into_iter()
                        .filter(|id| self.same_room_or_corridor_section(caster, *id))
                        .collect();
                    for ally in allies {
                        if let Some(entity) = self.entity_mut(ally) {
                            entity.sigmar_attack = true;
                            entity.sigmar_attack_caster = Some(caster);
                        }
                    }
                    text =
                        "los héroes de la sala/pasillo atacan con +1 dado mientras veas enemigos"
                            .into();
                }
            }
            SpellEffect::PrayerOration => {
                if !self.visible_enemies(caster).is_empty() {
                    valid_target = false;
                    text = "no puedes orar con monstruos a la vista".into();
                } else {
                    let restored = self.entity_mut(caster).and_then(|entity| {
                        let idx = entity
                            .spell_used
                            .iter()
                            .enumerate()
                            .position(|(i, used)| *used && i != spell_index)?;
                        entity.spell_used[idx] = false;
                        entity.spells.get(idx).map(|s| s.name.clone())
                    });
                    text = match restored {
                        Some(name) => format!("recupera el uso de {name}"),
                        None => "no hay plegarias usadas que recuperar".into(),
                    };
                }
            }
            SpellEffect::Frostbite => {
                let adjacent =
                    self.entity(caster)
                        .zip(self.entity(target_id))
                        .is_some_and(|(c, t)| {
                            t.is_enemy() && c.position.is_orthogonal_adjacent(&t.position)
                        });
                if !adjacent {
                    valid_target = false;
                } else {
                    if let Some(entity) = self.entity_mut(target_id) {
                        entity.take_cold_damage(1);
                    }
                    text = "1 Punto de Daño Corporal por congelación (sin defensa)".into();
                }
            }
            SpellEffect::IceStorm => {
                if !target_is_enemy {
                    valid_target = false;
                } else {
                    let room = self.map.room_id_at(target_pos.x, target_pos.y);
                    if room == 0 {
                        valid_target = false;
                        text = "no se puede usar en pasillos".into();
                    } else {
                        let mut victims = Vec::new();
                        for dx in 0..=1 {
                            for dy in 0..=1 {
                                let p = target_pos.offset(dx, dy);
                                if let Some(id) = self.entity_at(p.x, p.y).map(|e| e.id) {
                                    victims.push(id);
                                }
                            }
                        }
                        let mut total = 0u8;
                        for id in victims {
                            let hits = crate::dice::roll_attack_faces(dice, 3)
                                .iter()
                                .filter(|f| f.is_skull())
                                .count() as u8;
                            if hits > 0
                                && let Some(entity) = self.entity_mut(id)
                            {
                                entity.take_cold_damage(hits);
                                total = total.saturating_add(hits);
                            }
                        }
                        text = format!("ventisca de hielo: {total} de daño en el área");
                    }
                }
            }
            SpellEffect::IceBridge => {
                if !target_is_hero {
                    valid_target = false;
                } else {
                    let origin = self.entity(caster).map(|e| e.position);
                    let Some(origin) = origin else {
                        return events;
                    };
                    let mut bridged = 0u32;
                    let width = self.map.width as i32;
                    let height = self.map.height as i32;
                    for y in 0..height {
                        for x in 0..width {
                            if !self.line_of_sight(origin, Position::new(x, y)) {
                                continue;
                            }
                            let dist = (x - origin.x).abs().max((y - origin.y).abs());
                            if dist > 6 {
                                continue;
                            }
                            let hazard_tile = matches!(
                                self.map.tile_at(x, y),
                                Some(Tile::Pit { .. })
                                    | Some(Tile::Trap { .. })
                                    | Some(Tile::Blocked)
                            );
                            let hazard_ice = self.map.room_tile_at_cell(x, y).is_some_and(|rt| {
                                matches!(
                                    rt.image.as_str(),
                                    "Ice_room_2x3"
                                        | "Ice_room_2_2x3"
                                        | "Ice_room_1x2"
                                        | "Ice_ledge_room"
                                        | "Flooded_corridor_1x2"
                                        | "Flooded_corridor_1x3"
                                        | "Flooded_corridor_1x4"
                                        | "Flooded_corridor_1x5"
                                        | "River_ice"
                                        | "Bottomless_chasm_room"
                                )
                            });
                            if (hazard_tile || hazard_ice)
                                && self.place_ice_cell(
                                    x,
                                    y,
                                    crate::game::board::IceKind::Bridge,
                                    None,
                                )
                            {
                                bridged += 1;
                            }
                        }
                    }
                    text = format!(
                        "puente permanente de Hielo Mágico: {bridged} casilla(s) para cruzar"
                    );
                }
            }
            SpellEffect::PsychicRecovery => {
                if !target_is_hero {
                    valid_target = false;
                } else if let Some(entity) = self.entity_mut(target_id) {
                    let missing = entity
                        .vitality
                        .max_mind
                        .saturating_sub(entity.vitality.mind);
                    entity.vitality.mind = entity.vitality.max_mind;
                    text = format!("recupera {missing} Puntos Mentales");
                }
            }
            SpellEffect::Skate => {
                if target_id != caster || !target_is_hero {
                    valid_target = false;
                } else if let Some(entity) = self.entity_mut(target_id) {
                    entity.add_modifier(
                        crate::entity::shared::Modifier::new(
                            "Patinar",
                            crate::entity::shared::Duration::Turn,
                        )
                        .movement_bonus(6),
                    );
                    entity.fog = true;
                    text = "patina: +6 al movimiento y atraviesa Héroes y Monstruos".into();
                }
            }
            SpellEffect::Calidez => {
                if !target_is_hero {
                    valid_target = false;
                } else if let Some(entity) = self.entity_mut(target_id) {
                    let before = entity.vitality.body;
                    entity.heal(3);
                    text = format!(
                        "restaura {} Puntos Corporales",
                        entity.vitality.body - before
                    );
                }
            }
            SpellEffect::LightningLine => {
                if !target_is_enemy {
                    valid_target = false;
                } else if let Some(origin) = self.entity(caster).map(|e| e.position) {
                    let dx = (target_pos.x - origin.x).signum();
                    let dy = (target_pos.y - origin.y).signum();
                    if dx == 0 && dy == 0 {
                        valid_target = false;
                    } else {
                        let mut cur = origin.offset(dx, dy);
                        let mut damaged = 0u8;
                        while self.map.in_bounds(cur.x, cur.y) {
                            if self.map.edge_blocked(cur.x - dx, cur.y - dy, cur.x, cur.y) {
                                break;
                            }
                            if let Some(id) = self.entity_at(cur.x, cur.y).map(|e| e.id)
                                && id != caster
                                && let Some(entity) = self.entity_mut(id)
                                && entity.is_alive()
                            {
                                entity.take_damage(2);
                                damaged = damaged.saturating_add(2);
                            }
                            cur = cur.offset(dx, dy);
                        }
                        text = format!("rayo mortífero: {damaged} de daño en la línea");
                    }
                }
            }
            SpellEffect::RangerVolley => {
                if !target_is_enemy || !self.can_attack(caster, target_id) {
                    valid_target = false;
                } else {
                    // Un solo adversario: 3 ataques; solo se defiende del primero.
                    let mut attacks = 0u8;
                    for i in 0..3 {
                        if !self.entity(target_id).is_some_and(|e| e.is_alive()) {
                            break;
                        }
                        let mut tmp = HeroTurnState::default();
                        let evs = if i == 0 {
                            self.attack_action(caster, target_id, Some(&mut tmp), dice)
                        } else {
                            self.attack_action_no_defense(caster, target_id, Some(&mut tmp), dice)
                        };
                        attacks += evs
                            .iter()
                            .filter(|ev| matches!(ev, Event::AttackResolved { .. }))
                            .count() as u8;
                        events.extend(evs);
                    }
                    text = format!("Ataque Múltiple: {attacks} ataque(s) al mismo objetivo");
                }
            }
            SpellEffect::RangerVolleyMulti => {
                if !target_is_enemy || !self.can_attack(caster, target_id) {
                    valid_target = false;
                } else {
                    let candidates: Vec<EntityId> = self
                        .living_enemies()
                        .into_iter()
                        .filter(|enemy| self.can_attack(caster, *enemy))
                        .collect();
                    if candidates.len() < 3 {
                        events.push(Event::Info(
                            "Ataque Múltiple (3 objetivos): necesitas al menos 3 enemigos atacables."
                                .into(),
                        ));
                        return events;
                    }
                    let mut chosen = vec![target_id];
                    for id in candidates {
                        if chosen.len() >= 3 {
                            break;
                        }
                        if !chosen.contains(&id) {
                            chosen.push(id);
                        }
                    }
                    let mut attacks = 0u8;
                    for foe in chosen {
                        if self.entity(foe).is_some_and(|e| e.is_alive()) {
                            let mut tmp = HeroTurnState::default();
                            let evs = self.attack_action(caster, foe, Some(&mut tmp), dice);
                            attacks += evs
                                .iter()
                                .filter(|ev| matches!(ev, Event::AttackResolved { .. }))
                                .count() as u8;
                            events.extend(evs);
                        }
                    }
                    text = format!("Ataque Múltiple a {attacks} objetivo(s) distinto(s)");
                }
            }
            SpellEffect::RangerLethal => {
                if target_id != caster || !target_is_hero {
                    valid_target = false;
                } else if let Some(entity) = self.entity_mut(target_id) {
                    entity.lethal_strike_ready = true;
                    text = "Golpe Letal preparado: el próximo ataque cuerpo a cuerpo inflige 2 de Cuerpo sin defensa".into();
                }
            }
        }

        if !valid_target {
            events.push(Event::Info(
                "Ese hechizo no puede lanzarse sobre ese objetivo.".into(),
            ));
            return events;
        }

        // Estilos del Monje: agotan su Estilo Elemental (no gastan Mente ni
        // se marcan como hechizo usado). El resto: coste normal de Mente o un
        // solo uso por misión.
        if let Some(style) = style {
            if !style_used && valid_target {
                let used = self
                    .entity_mut(caster)
                    .is_some_and(|e| e.use_monk_style(style));
                if !used {
                    events.push(Event::Info(
                        "Ese Estilo Elemental ya no está disponible.".into(),
                    ));
                    return events;
                }
            }
        } else if spell.mind_cost > 0 {
            let mind = self.entity(caster).map(|e| e.vitality.mind).unwrap_or(0);
            if mind < spell.mind_cost {
                events.push(Event::Info("No te queda mente suficiente.".into()));
                return events;
            }
            if let Some(entity) = self.entity_mut(caster) {
                entity.vitality.mind = entity.vitality.mind.saturating_sub(spell.mind_cost);
            }
        } else if let Some(entity) = self.entity_mut(caster) {
            if volley_ability {
                // Ataque Múltiple y su variante de 3 objetivos comparten el
                // único uso por misión.
                for (i, s) in entity.spells.iter().enumerate() {
                    if matches!(
                        s.effect,
                        SpellEffect::RangerVolley | SpellEffect::RangerVolleyMulti
                    ) && let Some(used) = entity.spell_used.get_mut(i)
                    {
                        *used = true;
                    }
                }
            } else if ring_recast {
                entity.ring_spell = Some(spell_index);
                entity.ring_spell_extra_used = true;
            } else if let Some(used) = entity.spell_used.get_mut(spell_index) {
                *used = true;
            }
            if ring_owner && entity.ring_spell.is_none() {
                entity.ring_spell = Some(spell_index);
            }
        }
        if caster_is_hero && let Some(entity) = self.entity_mut(caster) {
            entity.spells_cast_this_turn = entity.spells_cast_this_turn.saturating_add(1);
        }
        if caster_is_hero && let Some(turn) = turn {
            if spell.element == SpellElement::Style {
                if !matches!(spell.effect, SpellEffect::MonkTide) {
                    turn.take_action();
                }
            } else if !matches!(
                spell.effect,
                SpellEffect::PrayerFury | SpellEffect::Regression
            ) {
                // Furia de Sigmar permite atacar este turno; Regresión no
                // cuenta como acción.
                turn.take_action();
            }
        }
        if target_id != caster {
            self.grant_direct_loot(caster, target_id, &mut events);
        }
        if target_is_enemy
            && self.entity(target_id).is_some_and(|t| !t.is_alive())
            && caster_is_hero
            && self
                .entity(caster)
                .is_some_and(|e| e.is_hero() && e.identity.class == "Warlock")
        {
            let recovered = self.entity_mut(caster).and_then(|e| {
                e.recover_spell_effect(crate::entity::shared::spell::SpellEffect::DemonForm)
            });
            if let Some(spell_name) = recovered {
                events.push(Event::Info(format!(
                    "{caster_name} recupera {spell_name} al reducir a 0 a un Monstruo."
                )));
            }
        }
        if caster_is_hero
            && self
                .entities
                .iter()
                .any(|entity| entity.is_enemy() && !entity.is_alive())
        {
            self.last_killer = Some(caster);
        }
        events.push(Event::SpellCast {
            caster,
            caster_name,
            spell: spell.name,
            target_name: Some(target_name),
            target_pos: Some(target_pos),
            text,
        });
        events.extend(self.resolve_dark_wings_teleports());
        events
    }
}

impl Board {
    /// Tira 1 Dado Rojo por Punto Mental: con un 6 se rompe el efecto.
    pub fn mind_break(&self, id: EntityId, dice: &mut dyn crate::dice::Dice) -> bool {
        let mind = self.entity(id).map(|e| e.vitality.mind).unwrap_or(0);
        (0..mind).any(|_| dice.d6() >= 6)
    }

    /// Ruptura de Parálisis Mental al final de un turno congelado: tira
    /// Dados de Combate iguales a la Mente y rompe con 3 o más calaveras.
    pub fn mind_lock_break(&self, id: EntityId, dice: &mut dyn crate::dice::Dice) -> bool {
        let mind = self.entity(id).map(|e| e.vitality.mind).unwrap_or(0);
        let skulls = (0..mind).filter(|_| dice.face().is_skull()).count();
        skulls >= 3
    }

    /// Lanza un Hechizo de Terror (Zargon). Un solo uso por misión.
    pub fn cast_terror(
        &mut self,
        caster: EntityId,
        spell_index: usize,
        target: Option<EntityId>,
        dice: &mut dyn crate::dice::Dice,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(caster_entity) = self.entity(caster) else {
            return events;
        };
        if caster_entity.is_hero() || !caster_entity.is_alive() {
            return events;
        }
        let caster_name = caster_entity.name().to_string();
        let caster_pos = caster_entity.position;
        let caster_room = self.map.room_id_at(caster_pos.x, caster_pos.y);
        let Some(spell) = self
            .entity(caster)
            .and_then(|e| e.terror_spells.get(spell_index).cloned())
        else {
            return events;
        };
        let already_used = self
            .entity(caster)
            .and_then(|e| {
                if let Some(remaining) = e.terror_charges.get(spell_index) {
                    Some(*remaining == 0)
                } else {
                    e.terror_used.get(spell_index).copied()
                }
            })
            .unwrap_or(true);
        if already_used && !spell.at_will {
            return events;
        }

        // Hechizos con objetivo necesitan un objetivo visible.
        let targeted = matches!(
            spell.effect,
            crate::game::TerrorEffect::Tempest
                | crate::game::TerrorEffect::Sleep
                | crate::game::TerrorEffect::Oxidize
                | crate::game::TerrorEffect::Lightning
                | crate::game::TerrorEffect::Fireball
                | crate::game::TerrorEffect::Fear
                | crate::game::TerrorEffect::Dominate
                | crate::game::TerrorEffect::ChannelDread
                | crate::game::TerrorEffect::CreepingGrasp
                | crate::game::TerrorEffect::MindBurst
                | crate::game::TerrorEffect::MindLock
                | crate::game::TerrorEffect::Subjugate
                | crate::game::TerrorEffect::Chill
                | crate::game::TerrorEffect::IceStorm
                | crate::game::TerrorEffect::MindFreeze
                | crate::game::TerrorEffect::SpellBind
                | crate::game::TerrorEffect::Lycanthropy
                | crate::game::TerrorEffect::DreadLights
                | crate::game::TerrorEffect::CounterSpell
                | crate::game::TerrorEffect::MagicMirror
                | crate::game::TerrorEffect::Terror
                | crate::game::TerrorEffect::ConsumeMagic
                | crate::game::TerrorEffect::ImperiousOrder
                | crate::game::TerrorEffect::AlterReality
        );
        let target_id = if targeted {
            match target {
                Some(id) => id,
                None => return events,
            }
        } else {
            caster
        };
        // Báculo Ancestral: si el objetivo es una elfa con el Báculo, refleja
        // el Hechizo del Terror sobre el lanzador y los monstruos de su sala.
        if targeted
            && !self.terror_force_monster
            && self.entity(target_id).is_some_and(|t| {
                t.is_hero()
                    && t.is_alive()
                    && t.is_elf()
                    && t.baculo_ancestral_uses > 0
                    && t.artifacts.iter().any(|a| a == "baculo_ancestral")
            })
        {
            let elf = target_id;
            let elf_name = self
                .entity(elf)
                .map(|e| e.name().to_string())
                .unwrap_or_default();
            let elf_pos = self.entity(elf).map(|e| e.position);
            let left = self
                .entity(elf)
                .map(|e| e.baculo_ancestral_uses.saturating_sub(1))
                .unwrap_or(0);
            if let Some(entity) = self.entity_mut(elf) {
                entity.baculo_ancestral_uses = left;
                if left == 0 {
                    entity.artifacts.retain(|a| a != "baculo_ancestral");
                }
            }
            events.push(Event::ArtifactUsed {
                hero: elf,
                name: elf_name.clone(),
                artifact: "Báculo Ancestral".to_string(),
            });
            events.push(Event::Info(if left == 0 {
                "¡El Báculo Ancestral refleja el hechizo y queda inutilizado tras su quinto uso!"
                    .into()
            } else {
                format!("¡El Báculo Ancestral refleja el hechizo! Usos restantes: {left}.")
            }));
            let targets: Vec<EntityId> = self
                .entities
                .iter()
                .filter(|e| {
                    e.is_enemy()
                        && e.is_alive()
                        && self.map.room_id_at(e.position.x, e.position.y) == caster_room
                })
                .map(|e| e.id)
                .collect();
            let mut reflected_events = Vec::new();
            for t in targets
                .into_iter()
                .filter(|id| *id != elf)
                .collect::<Vec<_>>()
            {
                self.terror_force_monster = true;
                self.terror_skip_charge = true;
                let ev = self.cast_terror(caster, spell_index, Some(t), dice);
                self.terror_force_monster = false;
                self.terror_skip_charge = false;
                reflected_events.extend(ev);
            }
            if !spell.at_will
                && let Some(entity) = self.entity_mut(caster)
            {
                if let Some(remaining) = entity.terror_charges.get_mut(spell_index) {
                    *remaining = remaining.saturating_sub(1);
                } else if let Some(used) = entity.terror_used.get_mut(spell_index) {
                    *used = true;
                }
            }
            events.extend(reflected_events);
            events.push(Event::SpellCast {
                caster,
                caster_name,
                spell: spell.name,
                target_name: Some(elf_name),
                target_pos: elf_pos,
                text: "¡El Báculo Ancestral lo devuelve al lanzador y a los Monstruos de su habitación!"
                    .into(),
            });
            return events;
        }
        if targeted {
            let is_valid_target = if self.terror_force_monster {
                self.entity(target_id)
                    .is_some_and(|t| t.is_alive() && t.is_enemy())
            } else {
                match spell.effect {
                    // El Rayo puede apuntarse contra cualquiera en línea recta.
                    crate::game::TerrorEffect::Lightning => {
                        self.entity(target_id).is_some_and(|t| {
                            t.is_alive() && target_id != caster && !(t.is_hero() && t.vanish_active)
                        })
                    }
                    _ => self
                        .entity(target_id)
                        .is_some_and(|t| t.is_alive() && t.is_hero() && !t.vanish_active),
                }
            };
            let ok = is_valid_target
                && (self.terror_force_monster
                    || self.line_of_sight(caster_pos, self.entity(target_id).unwrap().position));
            if !ok {
                return events;
            }
        }
        let target_name = self
            .entity(target_id)
            .map(|e| e.name().to_string())
            .unwrap_or_default();
        let target_pos = self.entity(target_id).map(|e| e.position);
        if targeted
            && self
                .entity(target_id)
                .is_some_and(|e| e.is_hero() && e.spell_shield)
        {
            if let Some(entity) = self.entity_mut(target_id) {
                entity.spell_shield = false;
            }
            if !spell.at_will
                && let Some(entity) = self.entity_mut(caster)
            {
                if let Some(remaining) = entity.terror_charges.get_mut(spell_index) {
                    *remaining = remaining.saturating_sub(1);
                } else if let Some(used) = entity.terror_used.get_mut(spell_index) {
                    *used = true;
                }
            }
            events.push(Event::SpellCast {
                caster,
                caster_name,
                spell: spell.name,
                target_name: Some(target_name),
                target_pos,
                text: "¡Resistencia Mágica! El hechizo queda anulado".into(),
            });
            return events;
        }
        // Delthrak: inmunidad a hechizos que hagan dormir o perder el turno.
        if matches!(
            spell.effect,
            crate::game::TerrorEffect::Tempest
                | crate::game::TerrorEffect::Sleep
                | crate::game::TerrorEffect::Fear
                | crate::game::TerrorEffect::Dominate
                | crate::game::TerrorEffect::MindLock
                | crate::game::TerrorEffect::Subjugate
                | crate::game::TerrorEffect::Terror
                | crate::game::TerrorEffect::ImperiousOrder
        ) && self
            .entity(target_id)
            .is_some_and(|e| e.abilities.sleep_immune)
        {
            if !spell.at_will
                && let Some(entity) = self.entity_mut(caster)
            {
                if let Some(remaining) = entity.terror_charges.get_mut(spell_index) {
                    *remaining = remaining.saturating_sub(1);
                } else if let Some(used) = entity.terror_used.get_mut(spell_index) {
                    *used = true;
                }
            }
            events.push(Event::SpellCast {
                caster,
                caster_name,
                spell: spell.name,
                target_name: Some(target_name),
                target_pos,
                text: "el objetivo es inmune a ese hechizo".into(),
            });
            return events;
        }
        let mut text = String::new();

        match spell.effect {
            crate::game::TerrorEffect::Tempest => {
                if let Some(entity) = self.entity_mut(target_id) {
                    if entity.is_hero() && entity.is_paralysis_immune() {
                        text = "las Sales Estimulantes lo protegen de la parálisis".into();
                    } else {
                        entity.stunned_turns = entity.stunned_turns.saturating_add(1);
                        text = "pierde su siguiente turno".into();
                    }
                }
            }
            crate::game::TerrorEffect::Sleep => {
                let immune = self
                    .entity(target_id)
                    .is_some_and(|e| e.is_hero() && e.is_paralysis_immune());
                if immune {
                    text = "las Sales Estimulantes lo protegen de la parálisis".into();
                } else if self.mind_break(target_id, dice) {
                    text = "el Héroe resiste el sueño (saca un 6)".into();
                } else if let Some(entity) = self.entity_mut(target_id) {
                    entity.sleeping = true;
                    text = "duerme profundamente".into();
                }
            }
            crate::game::TerrorEffect::Fear => {
                if let Some(entity) = self.entity_mut(target_id) {
                    entity.feared = true;
                    text = "atacará con 1 dado".into();
                }
            }
            crate::game::TerrorEffect::Dominate => {
                if let Some(entity) = self.entity_mut(target_id) {
                    entity.dominated = true;
                    entity.dominated_by = Some(caster);
                    text = "luchará para Zargon hasta el final del turno del lanzador".into();
                }
            }
            crate::game::TerrorEffect::Fireball => {
                let mut damage = 2u8;
                let resist_dice = 2 + self
                    .entity(target_id)
                    .filter(|e| e.is_hero())
                    .map(|e| e.terror_resist_bonus())
                    .unwrap_or(0);
                let mut faces = Vec::new();
                for _ in 0..resist_dice {
                    let value = dice.d6();
                    faces.push(value);
                    if value >= 5 {
                        damage = damage.saturating_sub(1);
                    }
                }
                let absorbed = self.consume_fire_ring(target_id);
                let mut damage = if absorbed { 0 } else { damage };
                if absorbed {
                    text = "el Anillo de Fuego absorbe las llamas".into();
                } else {
                    if self.try_dark_wings_reaction(target_id, damage) {
                        damage = 0;
                    }
                    if damage > 0
                        && let Some(entity) = self.entity_mut(target_id)
                    {
                        entity.take_damage(damage);
                    }
                    text = format!("{damage} de daño");
                }
                let killed = self.entity(target_id).is_some_and(|e| !e.is_alive());
                events.push(Event::SpellRoll {
                    caster: Some(caster),
                    caster_name: caster_name.clone(),
                    spell: spell.name.clone(),
                    faces,
                    result: format!("{damage} de daño a {target_name}"),
                    target: Some(target_id),
                    target_name: Some(target_name.clone()),
                    damage,
                    killed,
                });
            }
            crate::game::TerrorEffect::Oxidize => {
                let destroyed = if let Some(entity) = self.entity_mut(target_id) {
                    if entity
                        .weapon
                        .as_ref()
                        .is_some_and(|w| w.is_metal() && w.name != "Varita")
                    {
                        let name = entity.weapon.as_ref().unwrap().name.clone();
                        entity.weapon = None;
                        entity.combat.attack = 1;
                        Some(format!("su {name} se deshace"))
                    } else if entity.armor_items.iter().any(|i| i == "helmet") {
                        entity.armor_items.retain(|i| i != "helmet");
                        Some("su yelmo se deshace".into())
                    } else {
                        None
                    }
                } else {
                    None
                };
                match destroyed {
                    Some(what) => text = what,
                    None => text = "pero no lleva metal".into(),
                }
            }
            crate::game::TerrorEffect::Lightning => {
                let goal = self
                    .entity(target_id)
                    .map(|e| e.position)
                    .unwrap_or(caster_pos);
                let dx = (goal.x - caster_pos.x).signum();
                let dy = (goal.y - caster_pos.y).signum();
                let aligned = dx == 0
                    || dy == 0
                    || (goal.x - caster_pos.x).abs() == (goal.y - caster_pos.y).abs();
                if !aligned || (dx == 0 && dy == 0) {
                    return events;
                }
                let mut hit = 0;
                let mut pos = caster_pos.offset(dx, dy);
                while self.map.in_bounds(pos.x, pos.y) {
                    match self.map.tile_at(pos.x, pos.y) {
                        Some(crate::map::Tile::Wall)
                        | Some(crate::map::Tile::Door { open: false })
                        | Some(crate::map::Tile::SecretDoor {
                            discovered: false, ..
                        })
                        | Some(crate::map::Tile::SecretDoor {
                            discovered: true,
                            open: false,
                        }) => break,
                        _ => {}
                    }
                    if let Some(victim) = self.entity_at(pos.x, pos.y).map(|e| e.id)
                        && victim != caster
                    {
                        let vanished = self
                            .entity(victim)
                            .is_some_and(|e| e.is_hero() && e.vanish_active);
                        if !vanished && !self.try_dark_wings_reaction(victim, 2) {
                            if let Some(entity) = self.entity_mut(victim) {
                                entity.take_damage(2);
                            }
                            hit += 1;
                        }
                    }
                    pos = pos.offset(dx, dy);
                }
                text = format!("alcanza a {hit} en línea recta");
            }
            crate::game::TerrorEffect::TerrorCloud => {
                let ids: Vec<EntityId> = self
                    .living_heroes()
                    .into_iter()
                    .filter(|id| {
                        self.entity(*id).is_some_and(|e| {
                            self.map.room_id_at(e.position.x, e.position.y) == caster_room
                                && !e.is_paralysis_immune()
                        })
                    })
                    .collect();
                for id in &ids {
                    if let Some(entity) = self.entity_mut(*id) {
                        entity.sleeping = true;
                    }
                }
                text = format!("paraliza a {} héroe(s)", ids.len());
            }
            crate::game::TerrorEffect::Firestorm => {
                if caster_room == 0 {
                    events.push(Event::Info(
                        "La Tormenta necesita una habitación (no pasillo).".into(),
                    ));
                    return events;
                }
                let ids: Vec<EntityId> = self
                    .entities
                    .iter()
                    .filter(|e| {
                        e.is_alive()
                            && e.id != caster
                            && !(e.is_hero() && e.vanish_active)
                            && self.map.room_id_at(e.position.x, e.position.y) == caster_room
                    })
                    .map(|e| e.id)
                    .collect();
                let mut total = 0;
                let mut all_faces = Vec::new();
                for id in ids {
                    let mut damage = 3u8;
                    let resist_dice = 2 + self
                        .entity(id)
                        .filter(|e| e.is_hero())
                        .map(|e| e.terror_resist_bonus())
                        .unwrap_or(0);
                    for _ in 0..resist_dice {
                        let value = dice.d6();
                        all_faces.push(value);
                        if value >= 5 {
                            damage = damage.saturating_sub(1);
                        }
                    }
                    if self.consume_fire_ring(id) {
                        continue;
                    }
                    if self.try_dark_wings_reaction(id, damage) {
                        damage = 0;
                    }
                    if damage > 0
                        && let Some(entity) = self.entity_mut(id)
                    {
                        entity.take_damage(damage);
                        total += damage;
                    }
                }
                events.push(Event::SpellRoll {
                    caster: Some(caster),
                    caster_name: caster_name.clone(),
                    spell: spell.name.clone(),
                    faces: all_faces,
                    result: format!("{total} de daño en la habitación"),
                    target: None,
                    target_name: None,
                    damage: total,
                    killed: false,
                });
                text = format!("{total} de daño en la habitación");
            }
            crate::game::TerrorEffect::ChannelDread => {
                let roll = dice.d6();
                let mut bonus = 0u8;
                if let Some(caster_pos) = self.position_of(caster) {
                    let allies = self
                        .entities
                        .iter()
                        .filter(|e| {
                            e.id != caster
                                && e.is_enemy()
                                && e.is_alive()
                                && e.terror_spells
                                    .iter()
                                    .any(|sp| sp.effect == crate::game::TerrorEffect::ChannelDread)
                                && e.position.is_orthogonal_adjacent(&caster_pos)
                        })
                        .count() as u8;
                    bonus += allies;
                    if self.adjacent_crystal_core(caster_pos) {
                        bonus += 1;
                    }
                }
                let total = roll.saturating_add(bonus);
                let damage = if total <= 3 {
                    0
                } else if total <= 5 {
                    1
                } else {
                    2
                };
                let mut applied = damage;
                if self.try_dark_wings_reaction(target_id, applied) {
                    applied = 0;
                }
                if applied > 0
                    && let Some(entity) = self.entity_mut(target_id)
                {
                    entity.take_damage(applied);
                }
                text = format!(
                    "Canaliza el Terror: dado rojo {roll}{}{} -> {}",
                    if bonus > 0 {
                        format!(" +{bonus}")
                    } else {
                        String::new()
                    },
                    if total <= 3 {
                        " (resiste)"
                    } else if total <= 5 {
                        " (1 PC)"
                    } else {
                        " (2 PC)"
                    },
                    if damage == 0 {
                        "sin daño".to_string()
                    } else {
                        format!("{damage} de daño")
                    }
                );
                let killed = self.entity(target_id).is_some_and(|e| !e.is_alive());
                events.push(Event::SpellRoll {
                    caster: Some(caster),
                    caster_name: caster_name.clone(),
                    spell: spell.name.clone(),
                    faces: vec![roll],
                    result: if damage == 0 {
                        format!("{total} (resiste)")
                    } else {
                        format!("{total} ({damage} PC)")
                    },
                    target: Some(target_id),
                    target_name: Some(target_name.clone()),
                    damage,
                    killed,
                });
            }
            crate::game::TerrorEffect::MindBurst => {
                let caster_mind = self.entity(caster).map(|e| e.vitality.mind).unwrap_or(0);
                let target_mind = self.entity(target_id).map(|e| e.vitality.mind).unwrap_or(0);
                let mut attacker_skulls = 0u8;
                for _ in 0..caster_mind {
                    if dice.face().is_skull() {
                        attacker_skulls += 1;
                    }
                }
                let mut defender_skulls = 0u8;
                let resist = if let Some(target) = self.entity(target_id) {
                    target_mind.saturating_add(target.terror_resist_bonus())
                } else {
                    target_mind
                };
                for _ in 0..resist {
                    if dice.face().is_skull() {
                        defender_skulls += 1;
                    }
                }
                if attacker_skulls > defender_skulls {
                    let damage = attacker_skulls - defender_skulls;
                    if let Some(entity) = self.entity_mut(target_id) {
                        entity.take_mind_damage(damage);
                    }
                    text = format!(
                        "Explosión Mental: {attacker_skulls} calaveras frente a {defender_skulls}; pierde {damage} Punto(s) Mental(es)"
                    );
                } else if defender_skulls > attacker_skulls {
                    let damage = defender_skulls - attacker_skulls;
                    if let Some(entity) = self.entity_mut(caster) {
                        entity.take_mind_damage(damage);
                    }
                    text = format!(
                        "Explosión Mental: {defender_skulls} calaveras frente a {attacker_skulls}; el lanzador pierde {damage} Punto(s) Mental(es)"
                    );
                } else {
                    text = "Explosión Mental: empate, sin daño".into();
                }
            }
            crate::game::TerrorEffect::MindLock => {
                let caster_mind = self.entity(caster).map(|e| e.vitality.mind).unwrap_or(0);
                let target_mind = self.entity(target_id).map(|e| e.vitality.mind).unwrap_or(0);
                let mut attacker_skulls = 0u8;
                for _ in 0..caster_mind {
                    if dice.face().is_skull() {
                        attacker_skulls += 1;
                    }
                }
                // El defensor también tira sus dados de Mente, pero la carta
                // congela un turno por cada calavera del atacante (no resta
                // las calaveras del defensor). Con 0 calaveras no hay efecto.
                let resist = if let Some(target) = self.entity(target_id) {
                    target_mind.saturating_add(target.terror_resist_bonus())
                } else {
                    target_mind
                };
                for _ in 0..resist {
                    let _ = dice.face();
                }
                if attacker_skulls > 0 {
                    let immune = self
                        .entity(target_id)
                        .is_some_and(|e| e.is_hero() && e.is_paralysis_immune());
                    if immune {
                        text = "Parálisis Mental: las Sales Estimulantes protegen al Héroe".into();
                    } else {
                        if let Some(entity) = self.entity_mut(target_id) {
                            entity.stunned_turns =
                                entity.stunned_turns.saturating_add(attacker_skulls);
                            entity.mind_locked_by = Some(caster);
                            entity.mind_lock_break_pending = false;
                        }
                        text = format!(
                            "Parálisis Mental: {attacker_skulls} calavera(s) del atacante; queda congelado {attacker_skulls} turno(s)"
                        );
                    }
                } else {
                    text = "Parálisis Mental: 0 calaveras del atacante, el hechizo no tiene efecto"
                        .into();
                }
            }
            crate::game::TerrorEffect::Subjugate => {
                let caster_mind = self.entity(caster).map(|e| e.vitality.mind).unwrap_or(0);
                let target_mind = self.entity(target_id).map(|e| e.vitality.mind).unwrap_or(0);
                let mut attacker_skulls = 0u8;
                for _ in 0..caster_mind {
                    if dice.face().is_skull() {
                        attacker_skulls += 1;
                    }
                }
                let resist = if let Some(target) = self.entity(target_id) {
                    target_mind.saturating_add(target.terror_resist_bonus())
                } else {
                    target_mind
                };
                for _ in 0..resist {
                    let _ = dice.face();
                }
                if attacker_skulls >= 2 {
                    if let Some(entity) = self.entity_mut(target_id) {
                        entity.dominated = true;
                        entity.dominated_by = Some(caster);
                    }
                    text = format!(
                        "Subyugación: {attacker_skulls} calaveras; el Héroe cae bajo control de Zargon"
                    );
                } else {
                    text = format!(
                        "Subyugación: solo {attacker_skulls} calavera(s); el Héroe resiste"
                    );
                }
            }
            crate::game::TerrorEffect::Chill => {
                let adjacent = self
                    .entity(caster)
                    .zip(self.entity(target_id))
                    .is_some_and(|(c, t)| c.position.is_orthogonal_adjacent(&t.position));
                if !adjacent {
                    text = "el objetivo no está adyacente".into();
                } else if self.entity(target_id).is_some_and(|e| e.immune_to_chill()) {
                    text = "el objetivo es inmune al Escalofrío".into();
                } else if let Some(entity) = self.entity_mut(target_id) {
                    entity.take_cold_damage(1);
                    text = "1 Punto de Daño Corporal por congelación (sin defensa)".into();
                }
            }
            crate::game::TerrorEffect::IceStorm => {
                let tp = self
                    .entity(target_id)
                    .map(|e| e.position)
                    .unwrap_or(caster_pos);
                if self.map.room_id_at(tp.x, tp.y) == 0 {
                    text = "no se puede usar en pasillos".into();
                } else {
                    let mut victims = Vec::new();
                    for dx in 0..=1 {
                        for dy in 0..=1 {
                            let p = tp.offset(dx, dy);
                            if let Some(id) = self.entity_at(p.x, p.y).map(|e| e.id) {
                                victims.push(id);
                            }
                        }
                    }
                    let mut total = 0u8;
                    for id in victims {
                        let mut hits = crate::dice::roll_attack_faces(dice, 3)
                            .iter()
                            .filter(|f| f.is_skull())
                            .count() as u8;
                        if self.entity(id).is_some_and(|e| e.reduces_ice_storm()) {
                            hits = hits.saturating_sub(1);
                        }
                        if hits > 0
                            && let Some(entity) = self.entity_mut(id)
                        {
                            entity.take_cold_damage(hits);
                            total = total.saturating_add(hits);
                        }
                    }
                    text = format!("ventisca de hielo: {total} de daño en el área");
                }
            }
            crate::game::TerrorEffect::Skate => {
                if let Some(entity) = self.entity_mut(caster) {
                    entity.add_modifier(
                        crate::entity::shared::Modifier::new(
                            "Patinar",
                            crate::entity::shared::Duration::Turn,
                        )
                        .movement_bonus(6),
                    );
                    entity.fog = true;
                }
                text = "patina: +6 al movimiento y atraviesa Héroes y Monstruos".into();
            }
            crate::game::TerrorEffect::Calm => {
                if let Some(entity) = self.entity_mut(caster) {
                    let before = entity.vitality.body;
                    entity.heal(3);
                    text = format!(
                        "restaura {} Puntos Corporales",
                        entity.vitality.body - before
                    );
                }
            }
            crate::game::TerrorEffect::MindFreeze => {
                if self
                    .entity(target_id)
                    .is_some_and(|e| e.immune_to_mind_freeze())
                {
                    text = "el objetivo es inmune a la Congelación Mental".into();
                } else {
                    let (mind, resist_bonus) = self
                        .entity(target_id)
                        .map(|e| (e.vitality.mind, e.terror_resist_bonus()))
                        .unwrap_or((0, 0));
                    let mut shield = false;
                    for _ in 0..mind.saturating_add(resist_bonus) {
                        if dice.face().is_white() {
                            shield = true;
                        }
                    }
                    if let Some(entity) = self.entity_mut(target_id) {
                        let current = entity.vitality.mind;
                        let desired_loss = if shield {
                            current.saturating_sub(1)
                        } else {
                            current
                        };
                        let lost = entity.take_mind_damage(desired_loss);
                        if shield {
                            text = if lost == 0 && desired_loss > 0 {
                                "Congelación Mental: la Esfera Celestial absorbe el daño Mental"
                                    .into()
                            } else {
                                "Congelación Mental: conserva 1 Punto Mental".into()
                            };
                        } else if lost == 0 && desired_loss > 0 {
                            text = "Congelación Mental: la Esfera Celestial absorbe el daño Mental"
                                .into();
                        } else {
                            text =
                                "Congelación Mental: los Puntos Mentales caen a 0 (shock)".into();
                        }
                    }
                }
            }
            crate::game::TerrorEffect::IceWall => {
                let origin = self
                    .entity(target_id)
                    .map(|e| e.position)
                    .unwrap_or(caster_pos);
                let mut placed = 0u32;
                for (dx, dy) in [
                    (1, 0),
                    (-1, 0),
                    (0, 1),
                    (0, -1),
                    (1, 1),
                    (-1, -1),
                    (1, -1),
                    (-1, 1),
                ] {
                    if placed >= 4 {
                        break;
                    }
                    let p = origin.offset(dx, dy);
                    if self.map.in_bounds(p.x, p.y)
                        && matches!(self.map.tile_at(p.x, p.y), Some(crate::map::Tile::Floor))
                        && self.entity_at(p.x, p.y).is_none()
                        && self.place_ice_cell(
                            p.x,
                            p.y,
                            crate::game::board::IceKind::Solid,
                            Some(caster),
                        )
                    {
                        placed += 1;
                    }
                }
                text = format!("crea {placed} casilla(s) de Hielo Sólido");
            }
            crate::game::TerrorEffect::CounterSpell => {
                if let Some(entity) = self.entity_mut(caster) {
                    entity.abilities.counter_spell = true;
                }
                text = "prepara Contrahechizo para cancelar el próximo Hechizo de Héroe".into();
            }
            crate::game::TerrorEffect::MagicMirror => {
                if let Some(entity) = self.entity_mut(caster) {
                    entity.magic_mirror_ready = true;
                }
                text = "Espejo Mágico: refleja el próximo Hechizo dirigido al lanzador".into();
            }
            crate::game::TerrorEffect::SpellBind => {
                if let Some(entity) = self.entity_mut(target_id) {
                    if entity.is_hero() && entity.is_paralysis_immune() {
                        text = "Estallido Mental: las Sales Estimulantes lo protegen".into();
                    } else {
                        entity.stunned_turns = entity.stunned_turns.max(1);
                        entity.mind_locked_by = Some(caster);
                        entity.mind_lock_break_pending = true;
                        text = "Estallido Mental: el Héroe queda paralizado (1 dado de Defensa)"
                            .into();
                    }
                }
            }
            crate::game::TerrorEffect::SummonWolves => {
                let roll = dice.d6();
                let n = if roll <= 2 {
                    1
                } else if roll <= 4 {
                    2
                } else {
                    3
                };
                let kinds = vec!["wolf"; n];
                let count = self.summon_around(caster, &kinds);
                text = format!("invoca {count} Lobo(s) Gigante(s)");
                events.push(Event::MonstersSummoned {
                    caster,
                    name: caster_name.clone(),
                    count,
                });
            }
            crate::game::TerrorEffect::Lycanthropy => {
                let roll = dice.d6();
                let result = if roll == 6 {
                    text = "La Maldición del Hombre Lobo no tiene efecto (6)".into();
                    "6: sin efecto".to_string()
                } else if let Some(entity) = self.entity_mut(target_id) {
                    entity.werewolf = true;
                    text = format!("sufre la maldición del Hombre Lobo (dado rojo {roll})");
                    "maldición aplicada".to_string()
                } else {
                    String::new()
                };
                events.push(Event::SpellRoll {
                    caster: Some(caster),
                    caster_name: caster_name.clone(),
                    spell: spell.name.clone(),
                    faces: vec![roll],
                    result,
                    target: Some(target_id),
                    target_name: Some(target_name.clone()),
                    damage: 0,
                    killed: false,
                });
            }
            crate::game::TerrorEffect::Reanimate => {
                let mut count = 0;
                for entity in self.entities.iter_mut() {
                    if entity.is_enemy()
                        && !entity.is_alive()
                        && matches!(
                            entity.identity.race.to_lowercase().as_str(),
                            "skeleton" | "zombie" | "mummy"
                        )
                        && self.map.room_id_at(entity.position.x, entity.position.y) == caster_room
                    {
                        entity.vitality.body = entity.vitality.max_body;
                        entity.vitality.mind = entity.vitality.max_mind;
                        entity.active = true;
                        count += 1;
                    }
                }
                text = format!("reanima {count} no-muerto(s)");
            }
            crate::game::TerrorEffect::RestoreTerror => {
                if let Some(entity) = self.entity_mut(caster) {
                    let before = entity.vitality.body;
                    entity.heal(6);
                    text = format!(
                        "restaura {} Puntos Corporales",
                        entity.vitality.body - before
                    );
                }
            }
            crate::game::TerrorEffect::SummonSpecters => {
                let roll = dice.d6();
                let n = if roll <= 2 {
                    1
                } else if roll <= 5 {
                    2
                } else {
                    3
                };
                let kinds = vec!["specter"; n];
                let count = self.summon_around(caster, &kinds);
                text = format!("invoca {count} Espectro(s)");
                events.push(Event::MonstersSummoned {
                    caster,
                    name: caster_name.clone(),
                    count,
                });
            }
            crate::game::TerrorEffect::DreadLights => {
                let roll = dice.d6();
                let result = if roll >= 5 {
                    text =
                        format!("Luces del Terror neutralizadas de inmediato (dado rojo {roll})");
                    "neutralizadas".to_string()
                } else if let Some(entity) = self.entity_mut(target_id) {
                    entity.dread_lights = true;
                    text = "Luces del Terror: los monstruos atacan con +1 dado".into();
                    "+1 dado a los monstruos".to_string()
                } else {
                    String::new()
                };
                events.push(Event::SpellRoll {
                    caster: Some(caster),
                    caster_name: caster_name.clone(),
                    spell: spell.name.clone(),
                    faces: vec![roll],
                    result,
                    target: Some(target_id),
                    target_name: Some(target_name.clone()),
                    damage: 0,
                    killed: false,
                });
            }
            crate::game::TerrorEffect::AcidBreath => {
                if caster_room == 0 {
                    text = "no se puede usar en pasillos".into();
                } else {
                    let ids: Vec<EntityId> = self
                        .entities
                        .iter()
                        .filter(|e| {
                            e.is_alive()
                                && e.id != caster
                                && !(e.is_hero() && e.vanish_active)
                                && self.map.room_id_at(e.position.x, e.position.y) == caster_room
                        })
                        .map(|e| e.id)
                        .collect();
                    let mut total = 0u8;
                    let mut all_faces = Vec::new();
                    for id in ids {
                        let mut damage = 3u8;
                        let resist_dice = 2 + self
                            .entity(id)
                            .filter(|e| e.is_hero())
                            .map(|e| e.terror_resist_bonus())
                            .unwrap_or(0);
                        for _ in 0..resist_dice {
                            let value = dice.d6();
                            all_faces.push(value);
                            if value >= 5 {
                                damage = damage.saturating_sub(1);
                            }
                        }
                        if self.try_dark_wings_reaction(id, damage) {
                            damage = 0;
                        }
                        if damage > 0
                            && let Some(entity) = self.entity_mut(id)
                        {
                            entity.take_damage(damage);
                            total = total.saturating_add(damage);
                        }
                    }
                    events.push(Event::SpellRoll {
                        caster: Some(caster),
                        caster_name: caster_name.clone(),
                        spell: spell.name.clone(),
                        faces: all_faces,
                        result: format!("{total} de daño en la habitación"),
                        target: None,
                        target_name: None,
                        damage: total,
                        killed: false,
                    });
                    text = format!("Aliento Ácido: {total} de daño en la habitación");
                }
            }
            crate::game::TerrorEffect::Terror => {
                let bonus = self
                    .entity(target_id)
                    .filter(|e| e.is_hero())
                    .map(|e| e.terror_resist_bonus())
                    .unwrap_or(0);
                let raw_roll = dice.d6();
                let roll = raw_roll.saturating_add(bonus);
                let immune = self
                    .entity(target_id)
                    .is_some_and(|e| e.is_hero() && e.is_paralysis_immune());
                let result = if roll >= 5 {
                    text = format!("Terror: el Héroe resiste (dado rojo {roll})");
                    "resiste".to_string()
                } else if immune {
                    text = "Terror: las Sales Estimulantes lo protegen de la parálisis".to_string();
                    "inmune a la parálisis".to_string()
                } else if let Some(entity) = self.entity_mut(target_id) {
                    entity.stunned_turns = entity.stunned_turns.saturating_add(1);
                    text = format!("Terror: el Héroe pierde su siguiente turno (dado rojo {roll})");
                    "pierde el siguiente turno".to_string()
                } else {
                    String::new()
                };
                events.push(Event::SpellRoll {
                    caster: Some(caster),
                    caster_name: caster_name.clone(),
                    spell: spell.name.clone(),
                    faces: vec![raw_roll],
                    result,
                    target: Some(target_id),
                    target_name: Some(target_name.clone()),
                    damage: 0,
                    killed: false,
                });
            }
            crate::game::TerrorEffect::ConsumeMagic => {
                if let Some(entity) = self.entity_mut(target_id) {
                    entity.modifiers.clear();
                    entity.spell_blocked_turns = entity.spell_blocked_turns.max(2);
                }
                text = "Consumir Magia: el Héroe pierde sus modificadores y no podrá lanzar hechizos en su próximo turno".into();
            }
            crate::game::TerrorEffect::Reflection => {
                if let Some(entity) = self.entity_mut(caster) {
                    entity.magic_mirror_ready = true;
                }
                text = "Reflexión: el próximo Hechizo de Héroe rebotará contra su lanzador".into();
            }
            crate::game::TerrorEffect::AlterReality => {
                if let (Some(cpos), Some(tpos)) =
                    (self.position_of(caster), self.position_of(target_id))
                {
                    if cpos != tpos {
                        if let Some(entity) = self.entity_mut(caster) {
                            entity.position = tpos;
                        }
                        if let Some(entity) = self.entity_mut(target_id) {
                            entity.position = cpos;
                        }
                        text = "Alterar Realidad: Magrian y el Héroe intercambian sus posiciones"
                            .into();
                    } else {
                        text = "Alterar Realidad: no tiene efecto".into();
                    }
                }
            }
            crate::game::TerrorEffect::ChaosCloud => {
                let ids: Vec<EntityId> = self
                    .living_heroes()
                    .into_iter()
                    .filter(|id| {
                        self.entity(*id).is_some_and(|e| {
                            self.map.room_id_at(e.position.x, e.position.y) == caster_room
                                && !e.is_paralysis_immune()
                        })
                    })
                    .collect();
                for id in &ids {
                    if let Some(entity) = self.entity_mut(*id) {
                        entity.sleeping = true;
                        entity.take_mind_damage(1);
                    }
                }
                text = format!(
                    "Nube del Caos: paraliza a {} Héroe(s) y les hace perder 1 PM",
                    ids.len()
                );
            }
            crate::game::TerrorEffect::ImperiousOrder => {
                if let Some(entity) = self.entity_mut(target_id) {
                    entity.dominated = true;
                    entity.dominated_by = Some(caster);
                }
                text = "Orden Imperiosa: el Héroe obedece a Zargon hasta el final del turno del lanzador".into();
            }
            crate::game::TerrorEffect::CreepingGrasp => {
                if let Some(entity) = self.entity_mut(target_id) {
                    entity.tangled = true;
                }
                text = "queda enredado por las enredaderas (no puede moverse hasta destruirlas)"
                    .into();
            }
            crate::game::TerrorEffect::SummonUndead => {
                let roll = dice.d6();
                let kinds: Vec<&str> = if roll <= 2 {
                    vec!["Skeleton", "Skeleton", "Skeleton", "Skeleton"]
                } else if roll <= 4 {
                    vec!["Skeleton", "Skeleton", "Skeleton", "Zombie", "Zombie"]
                } else {
                    vec!["Zombie", "Zombie", "Mummy", "Mummy"]
                };
                let count = self.summon_around(caster, &kinds);
                text = format!("invoca {count} muertos vivientes");
                events.push(Event::MonstersSummoned {
                    caster,
                    name: caster_name.clone(),
                    count,
                });
            }
            crate::game::TerrorEffect::SummonOrcs => {
                let roll = dice.d6();
                let n = if roll <= 3 {
                    4
                } else if roll <= 5 {
                    5
                } else {
                    6
                };
                // Gruulob invoca la misma cantidad de Goblins en lugar de Orcos.
                let summon_kind = if self
                    .entity(caster)
                    .is_some_and(|e| e.abilities.summon_goblins)
                {
                    "Goblin"
                } else {
                    "Orc"
                };
                let kinds = vec![summon_kind; n as usize];
                let count = self.summon_around(caster, &kinds);
                text = if summon_kind == "Goblin" {
                    format!("invoca {count} goblins")
                } else {
                    format!("invoca {count} orcos")
                };
                events.push(Event::MonstersSummoned {
                    caster,
                    name: caster_name.clone(),
                    count,
                });
            }
            crate::game::TerrorEffect::Escape => {
                let destination = self.entity(caster).and_then(|e| e.escape_to);
                if let Some(pos) = destination {
                    if let Some(entity) = self.entity_mut(caster) {
                        entity.position = pos;
                        entity.in_pit = false;
                    }
                    text = format!("se teletransporta a ({},{})", pos.x, pos.y);
                } else {
                    self.entities.retain(|e| e.id != caster);
                    text = "desaparece a un lugar seguro".into();
                }
            }
        }

        if !spell.at_will
            && !self.terror_skip_charge
            && self.entity(caster).is_some()
            && let Some(entity) = self.entity_mut(caster)
        {
            if let Some(remaining) = entity.terror_charges.get_mut(spell_index) {
                *remaining = remaining.saturating_sub(1);
            } else if let Some(used) = entity.terror_used.get_mut(spell_index) {
                *used = true;
            }
        }
        events.push(Event::SpellCast {
            caster,
            caster_name,
            spell: spell.name,
            target_name: Some(target_name),
            target_pos,
            text,
        });
        events.extend(self.resolve_dark_wings_teleports());
        events
    }

    /// Lanza un pergamino del héroe (cualquier héroe puede, un solo uso).
    /// Reutiliza `cast_spell` con un hechizo temporal; si el lanzamiento
    /// tiene éxito, el pergamino se tacha (se elimina).
    pub fn cast_scroll(
        &mut self,
        caster: EntityId,
        scroll_index: usize,
        target: Option<EntityId>,
        turn: Option<&mut HeroTurnState>,
        dice: &mut dyn crate::dice::Dice,
    ) -> Vec<Event> {
        let Some(name) = self
            .entity(caster)
            .and_then(|e| e.scrolls.get(scroll_index).cloned())
        else {
            return vec![Event::Info("Ese pergamino no existe.".into())];
        };
        let Some(spell) = crate::entity::shared::spell::by_name(&name) else {
            return vec![Event::Info("Ese pergamino es ilegible.".into())];
        };
        let spell_name = spell.name.clone();
        let Some(temp_index) = self.entity_mut(caster).map(|entity| {
            entity.spells.push(spell);
            entity.spell_used.push(false);
            entity.spells.len() - 1
        }) else {
            return Vec::new();
        };
        let mut events = self.cast_spell(caster, temp_index, target, turn, dice);
        let success = events
            .iter()
            .any(|e| matches!(e, Event::SpellCast { caster: c, .. } if *c == caster));
        // Retira el hechizo temporal en ambos casos; el pergamino solo si
        // el lanzamiento tuvo éxito.
        if let Some(entity) = self.entity_mut(caster) {
            if temp_index < entity.spells.len() {
                entity.spells.remove(temp_index);
            }
            if temp_index < entity.spell_used.len() {
                entity.spell_used.remove(temp_index);
            }
            if success && scroll_index < entity.scrolls.len() {
                entity.scrolls.remove(scroll_index);
                events.push(Event::Info(format!(
                    "El pergamino de {spell_name} se convierte en polvo."
                )));
            }
        }
        events
    }

    /// Invoca monstruos en casillas libres alrededor del lanzador.
    fn summon_around(&mut self, caster: EntityId, kinds: &[&str]) -> u8 {
        let Some(origin) = self.position_of(caster) else {
            return 0;
        };
        let room = self.map.room_id_at(origin.x, origin.y);
        let mut placed = 0u8;
        let mut spots = Vec::new();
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
            let pos = origin.offset(dx, dy);
            if self.map.in_bounds(pos.x, pos.y)
                && self.map.is_walkable(pos.x, pos.y)
                && !self.is_tile_occupied(pos.x, pos.y, None)
            {
                spots.push(pos);
            }
        }
        for (kind, pos) in kinds.iter().zip(spots) {
            let mut monster = crate::entity::enemy::new_enemy(kind, "Minion", None, pos, room);
            monster.active = true;
            self.add_entity(monster);
            placed += 1;
        }
        placed
    }

    /// Genio abre una puerta cerrada concreta del tablero. `dir` 0/1 indica
    /// borde (x,y) y `dir` 2 una loseta Door en (x,y).
    pub fn cast_genie_door(
        &mut self,
        caster: EntityId,
        x: i32,
        y: i32,
        dir: u8,
        turn: &mut HeroTurnState,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(actor) = self.entity(caster) else {
            return events;
        };
        let caster_name = actor.name().to_string();
        if !actor.is_alive() || !actor.is_hero() {
            return events;
        }
        if actor.vanish_active {
            events.push(Event::Blocked {
                hero: caster,
                name: caster_name,
                reason: "Desaparecer: solo puedes moverte y abrir puertas.".into(),
            });
            return events;
        }
        if !turn.can_take_action() {
            events.push(Event::Blocked {
                hero: caster,
                name: caster_name,
                reason: "Ya has realizado tu acción.".into(),
            });
            return events;
        }
        if let Some(blocked) = self.sharing_blocked(caster) {
            events.push(blocked);
            return events;
        }
        let Some(spell_index) = self.entity(caster).and_then(|e| {
            e.spells.iter().enumerate().find_map(|(i, sp)| {
                (matches!(sp.effect, crate::entity::shared::SpellEffect::Genie)
                    && !e.spell_used.get(i).copied().unwrap_or(true))
                .then_some(i)
            })
        }) else {
            events.push(Event::Info(
                "El Genio ya ha sido usado o no está disponible.".into(),
            ));
            return events;
        };
        let opened_pos = if dir <= 1 {
            let (nx, ny) = crate::map::Map::edge_neighbor(x, y, dir);
            let Some(idx) = self.map.door_between(x, y, nx, ny) else {
                events.push(Event::Info("No hay ninguna puerta cerrada ahí.".into()));
                return events;
            };
            if self.map.doors[idx].open {
                events.push(Event::Info("Esa puerta ya está abierta.".into()));
                return events;
            }
            let was_secret = self.map.doors[idx].secret;
            self.map.doors[idx].secret = false;
            if was_secret {
                self.map.doors[idx].was_secret = true;
            }
            self.map.doors[idx].open = true;
            let pos = Position::new(nx, ny);
            events.push(Event::DoorOpened {
                by: caster,
                name: caster_name.clone(),
                pos,
                secret: was_secret,
            });
            pos
        } else {
            match self.map.tile_at(x, y).copied() {
                Some(crate::map::Tile::Door { open: false }) => {}
                _ => {
                    events.push(Event::Info("No hay ninguna puerta cerrada ahí.".into()));
                    return events;
                }
            }
            if let Some(crate::map::Tile::Door { open }) = self.map.tile_at_mut(x, y) {
                *open = true;
            }
            let pos = Position::new(x, y);
            events.push(Event::DoorOpened {
                by: caster,
                name: caster_name.clone(),
                pos,
                secret: false,
            });
            pos
        };
        if let Some(entity) = self.entity_mut(caster)
            && let Some(used) = entity.spell_used.get_mut(spell_index)
        {
            *used = true;
        }
        turn.take_action();
        for room in self.reveal_area(opened_pos, true) {
            events.push(Event::RoomRevealed { room });
        }
        events.extend(
            self.update_visibility()
                .into_iter()
                .map(|room| Event::RoomRevealed { room }),
        );
        events.insert(
            0,
            Event::SpellCast {
                caster,
                caster_name,
                spell: "Genio".into(),
                target_name: None,
                target_pos: Some(opened_pos),
                text: "El Genio abre la puerta".into(),
            },
        );
        events
    }
}
