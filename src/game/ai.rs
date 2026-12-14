use crate::dice::Dice;
use crate::entity::{EntityId, Position};
use crate::game::board::Board;
use crate::game::event::Event;
use crate::map::Tile;
use std::collections::VecDeque;

impl Board {
    /// Turno de Zargon: todos los monstruos activos se mueven y/o atacan.
    pub fn enemy_turn(&mut self, dice: &mut dyn Dice) -> Vec<Event> {
        let mut events = vec![Event::MonsterTurnStarted];
        for enemy_id in self.enemies_in_order() {
            events.extend(self.act_enemy(enemy_id, dice));
        }
        events.extend(self.act_dominated_heroes(dice));
        events.push(Event::MonsterTurnEnded);
        events
    }

    /// Turno de un solo monstruo (para escalonar la fase de Zargon en el gfx).
    pub fn act_enemy(&mut self, enemy_id: EntityId, dice: &mut dyn Dice) -> Vec<Event> {
        let mut events = Vec::new();
        let (alive, active, dormant, stunned, sleeping, cowering, hypnotized, name) =
            match self.entity(enemy_id) {
                Some(enemy) => (
                    enemy.is_alive(),
                    enemy.active,
                    enemy.dormant,
                    enemy.stunned_turns,
                    enemy.sleeping,
                    enemy.cowering,
                    enemy.hypnotized,
                    enemy.name().to_string(),
                ),
                None => return events,
            };
        if !alive || !active || dormant {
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

        let enemy_pos = self.position_of(enemy_id).unwrap_or(Position::new(0, 0));
        let movement = self
            .entity(enemy_id)
            .map(|e| e.movement_points())
            .unwrap_or(0);
        // Héroes visibles (LOS).
        let visible_heroes: Vec<EntityId> = self
            .living_heroes()
            .into_iter()
            .filter(|hero| self.can_see(enemy_id, *hero))
            .collect();

        // Objetivo: héroes a la vista; si no hay, el más cercano que esté
        // en una zona ya descubierta (pasillo o sala colocada). Se reparte:
        // primero los que tienen menos enemigos encima, luego el más cerca.
        let candidates: Vec<EntityId> = if visible_heroes.is_empty() {
            self.living_heroes()
                .into_iter()
                .filter(|hero| {
                    self.position_of(*hero)
                        .is_some_and(|p| self.map.is_visible(p.x, p.y))
                })
                .collect()
        } else {
            visible_heroes.clone()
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
        let target = candidates
            .iter()
            .copied()
            .min_by_key(|hero| {
                let d = self
                    .position_of(*hero)
                    .map(|p| p.manhattan(&enemy_pos))
                    .unwrap_or(i32::MAX);
                let (body, max_body, class) = self
                    .entity(*hero)
                    .map(|e| {
                        (
                            e.vitality.body,
                            e.vitality.max_body,
                            e.identity.class.as_str(),
                        )
                    })
                    .unwrap_or((99, 99, ""));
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
                (fragile, caster, engaged(*hero), d, hero.0)
            })
            .unwrap();
        let sees_target = visible_heroes.contains(&target);

        let mut attacked = false;

        // Hechizo de Terror en lugar de atacar (un solo uso por misión;
        // un monstruo que sobrevivió a un ataque tampoco puede lanzar).
        if sees_target
            && self
                .entity(enemy_id)
                .is_some_and(|e| e.has_available_terror())
            && let Some((spell_index, spell_target)) = self.choose_terror(enemy_id, target)
        {
            events.extend(self.cast_terror(enemy_id, spell_index, spell_target, dice));
            attacked = true;
        }

        // Primero atacar si ya está en alcance (salvo bloqueo por sobrevivir).
        if sees_target && !attacked && self.can_attack(enemy_id, target) {
            events.extend(self.attack_action(enemy_id, target, None, dice));
            attacked = true;
        }

        if !attacked {
            let path = self.monster_path(enemy_id, target);
            if let Some(path) = path {
                let mut current = enemy_pos;
                for next in path.into_iter().skip(1).take(movement as usize) {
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

                    if self.can_attack(enemy_id, target) {
                        events.extend(self.attack_action(enemy_id, target, None, dice));
                        break;
                    }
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
                E::Fireball | E::Lightning => {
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
                E::Tempest | E::Sleep | E::Fear | E::Oxidize | E::Dominate | E::TerrorCloud => {
                    if control.is_none() {
                        control = Some(index);
                    }
                }
                E::SummonUndead | E::SummonOrcs => {
                    if summon.is_none() {
                        summon = Some(index);
                    }
                }
                E::Firestorm | E::Escape => {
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

    fn monster_can_enter(&self, enemy: EntityId, pos: Position, target: EntityId) -> bool {
        if !self.map.in_bounds(pos.x, pos.y) {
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

        while let Some(current) = queue.pop_front() {
            // Destino: la casilla del objetivo (si se puede compartir) o una
            // adyacente ortogonal desde la que atacar cuerpo a cuerpo.
            let reached = current == goal_pos
                || (current.is_orthogonal_adjacent(&goal_pos)
                    && self.monster_can_enter(enemy, current, goal));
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
                if visited[uy][ux] || !self.monster_tile_walkable(next) {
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
                visited[uy][ux] = true;
                parent[uy][ux] = Some(current);
                queue.push_back(next);
            }
        }
        None
    }
}
