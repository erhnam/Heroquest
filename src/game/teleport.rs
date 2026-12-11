//! Puertas mágicas de teletransporte (Misión 10: El Castillo Misterioso).
//!
//! Al cruzar una puerta de un mapa con `[TELEPORT]`, el héroe se detiene y
//! tira 2 dados rojos. Se traslada a la casilla con ese número. Si está
//! ocupada, el ocupante pierde 1 PC y, si sigue vivo, tira a su vez. Solo se
//! puede cruzar una puerta mágica por turno.

use crate::entity::{EntityId, Position};
use crate::game::event::Event;
use crate::game::state::GameState;
use crate::map::Tile;

/// Último paso que ha cruzado una puerta de borde, si lo hay.
pub(crate) fn crossed_door(
    events: &[Event],
    map: &crate::map::Map,
) -> Option<(Position, Position)> {
    events.iter().find_map(|event| {
        if let Event::Moved { from, to, .. } = event {
            if map.door_between(from.x, from.y, to.x, to.y).is_some() {
                return Some((*from, *to));
            }
        }
        None
    })
}

impl GameState {
    /// Resuelve la puerta mágica que acaba de cruzar `hero`.
    pub(crate) fn teleport_after_door(
        &mut self,
        hero: EntityId,
        events: &mut Vec<Event>,
    ) {
        if !self.board.map.has_teleport() {
            return;
        }
        if self.turn.door_crossed {
            events.push(Event::Info(
                "Solo puedes cruzar una puerta mágica por turno.".into(),
            ));
            return;
        }
        self.turn.door_crossed = true;
        // Debe detenerse inmediatamente: se acaba el movimiento del turno.
        self.turn.movement_remaining = 0;
        self.turn.moved = true;
        if self.turn.action_taken {
            self.turn.turn_over = true;
        }

        let mut current = hero;
        // Límite defensivo: la cadena de ocupantes no debería ser larga.
        for _ in 0..32 {
            let Some(from) = self.board.position_of(current) else {
                break;
            };
            let name = self
                .board
                .entity(current)
                .map(|e| e.name().to_string())
                .unwrap_or_else(|| "Figura".to_string());
            // Si el resultado coincide con el número de la casilla actual,
            // se vuelve a tirar (regla del libro).
            let (faces, total) = loop {
                let faces = vec![self.dice.d6(), self.dice.d6()];
                let total: u8 = faces.iter().sum();
                if self.board.map.teleport_number_at(from.x, from.y) != Some(total) {
                    break (faces, total);
                }
            };
            let destination = self.board.map.teleport_destination(total);
            events.push(Event::TeleportRoll {
                name: name.clone(),
                faces,
                total,
                to: destination,
            });
            let Some(to) = destination else {
                break;
            };
            let occupant = self
                .board
                .entity_at(to.x, to.y)
                .filter(|e| e.is_alive() && e.id != current)
                .map(|e| e.id);
            let in_pit = matches!(
                self.board.map.tile_at(to.x, to.y),
                Some(Tile::Pit { active: true, .. })
            );
            if let Some(entity) = self.board.entity_mut(current) {
                entity.position = to;
                entity.in_pit = in_pit;
            }
            self.board.mission_started = true;
            events.push(Event::Teleported {
                hero: current,
                name: name.clone(),
                from,
                to,
            });
            if let Some(event) = self.board.claim_mine_gold(current) {
                events.push(event);
            }
            // La casilla de destino puede estar en una sala sin explorar.
            let room = self.board.map.room_id_at(to.x, to.y);
            if room > 0 && self.board.activate_room(room) {
                events.push(Event::RoomRevealed { room });
            }
            for room in self.board.reveal_area(to, false) {
                events.push(Event::RoomRevealed { room });
            }
            events.extend(
                self.board
                    .update_visibility()
                    .into_iter()
                    .map(|room| Event::RoomRevealed { room }),
            );

            let Some(occupant) = occupant else {
                break;
            };
            // El ocupante recibe 1 PC y, si sobrevive, vuelve a tirar.
            if let Some(entity) = self.board.entity_mut(occupant) {
                entity.take_damage(1);
            }
            if !self
                .board
                .entity(occupant)
                .is_some_and(|e| e.is_alive())
            {
                break;
            }
            current = occupant;
        }
        events.extend(self.board.remove_dead(&mut *self.dice));
    }
}
