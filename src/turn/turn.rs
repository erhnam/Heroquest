use serde::{Deserialize, Serialize};

use crate::dice;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct HeroTurnState {
    pub movement_total: u8,
    pub movement_remaining: u8,
    /// Movimiento pendiente de tirar (el turno siempre empieza así: el
    /// jugador decide cuándo tirar, y puede actuar o beber antes).
    /// `Some(n)` = sin tirar (n = dados si tira); `None` = ya decidido.
    /// Con tirada estándar (2) y sin enemigos descubiertos, andar equivale
    /// a mover 8 sin tirar.
    pub pending_move: Option<u8>,
    /// El héroe ya ha comenzado a moverse.
    pub moved: bool,
    /// El héroe ya ha realizado alguna acción (principal o búsqueda).
    pub action_taken: bool,
    /// El héroe ya ha realizado su acción principal (atacar, lanzar,
    /// pergamino, habilidad, objeto...). Con `moved` y `search_taken` forma
    /// las dos acciones del turno.
    #[serde(default)]
    pub primary_taken: bool,
    /// El héroe ya ha realizado una búsqueda (tesoro, trampas o puertas
    /// secretas). Puede combinarse con atacar o moverse dentro de sus dos
    /// acciones.
    #[serde(default)]
    pub search_taken: bool,
    pub turn_over: bool,
    /// El héroe está sobre escombros (bloque movedizo) y debe salir a una
    /// casilla libre adyacente antes de hacer cualquier otra cosa.
    pub must_leave: bool,
    /// Ya cruzó una puerta mágica este turno (misión 10: solo una por turno).
    #[serde(default)]
    pub door_crossed: bool,
    /// Monje (Marejada): permite mover antes y después de la acción sin
    /// cerrar el turno al actuar.
    #[serde(default)]
    pub allow_split_move: bool,
}

impl HeroTurnState {
    pub fn begin(dice: &mut dyn dice::Dice) -> Self {
        Self::begin_with(dice, 2)
    }

    /// Tirada de movimiento con N dados rojos (Coraza: 1; Velocidad: doble).
    pub fn begin_with(dice: &mut dyn dice::Dice, count: u8) -> Self {
        Self::begin_with_faces(dice, count).0
    }

    /// Turno a la espera de elegir movimiento (regla de la mesa): sin
    /// monstruos a la vista el héroe tira los dados o mueve 8 sin tirar.
    pub fn awaiting_choice(dice_count: u8) -> Self {
        Self {
            movement_total: 0,
            movement_remaining: 0,
            moved: false,
            action_taken: false,
            primary_taken: false,
            search_taken: false,
            turn_over: false,
            must_leave: false,
            door_crossed: false,
            allow_split_move: false,
            pending_move: Some(dice_count),
        }
    }

    /// Como `begin_with`, pero devuelve también los valores de los dados.
    pub fn begin_with_faces(dice: &mut dyn dice::Dice, count: u8) -> (Self, Vec<u8>) {
        let faces = dice::roll_movement_faces(dice, count);
        let total = faces.iter().sum();
        (
            Self {
                movement_total: total,
                movement_remaining: total,
                moved: false,
                action_taken: false,
                primary_taken: false,
                search_taken: false,
                turn_over: false,
                must_leave: false,
                door_crossed: false,
                allow_split_move: false,
                pending_move: None,
            },
            faces,
        )
    }

    /// Acciones consumidas: moverse, acción principal y búsqueda.
    /// El héroe dispone como máximo de dos en el turno.
    pub fn actions_used(&self) -> u8 {
        u8::from(self.moved) + u8::from(self.primary_taken) + u8::from(self.search_taken)
    }

    pub fn can_move(&self) -> bool {
        // Se puede mover mientras quede movimiento y el turno siga abierto.
        // Atacar o buscar primero no recorta el movimiento; si el movimiento
        // fue la segunda acción, se puede gastar entero.
        !self.turn_over && self.movement_remaining > 0 && (self.moved || self.actions_used() < 2)
    }

    /// Acción principal disponible (atacar, lanzar, pergamino, habilidad,
    /// elaborar, usar objeto...).
    pub fn can_take_action(&self) -> bool {
        !self.turn_over && !self.must_leave && !self.primary_taken && self.actions_used() < 2
    }

    /// Búsqueda disponible (tesoro, puertas secretas o trampas). Es la otra
    /// acción que puede combinarse con moverse o atacar en el mismo turno.
    pub fn can_take_search_action(&self) -> bool {
        !self.turn_over && !self.must_leave && !self.search_taken && self.actions_used() < 2
    }

    pub fn consume_step(&mut self) {
        if self.movement_remaining > 0 {
            self.movement_remaining -= 1;
            self.moved = true;
        }
        // Si aún no se ha tirado el movimiento (solo se ha gastado el mínimo
        // gratis), el turno no termina: el jugador puede tirar los dados para
        // seguir moviéndose después de haber atacado.
        if self.movement_remaining == 0 && self.action_taken && self.pending_move.is_none() {
            self.turn_over = true;
        }
    }

    pub fn add_movement(&mut self, amount: u8) {
        self.movement_total = self.movement_total.saturating_add(amount);
        self.movement_remaining = self.movement_remaining.saturating_add(amount);
    }

    /// Consume la acción principal. No consume si ya se usó una acción
    /// principal (las llamadas repetidas dentro de la misma resolución son
    /// idempotentes).
    pub fn take_action(&mut self) {
        if self.primary_taken {
            return;
        }
        self.primary_taken = true;
        self.action_taken = true;
        let can_still_move = self.moved && self.allow_split_move && self.movement_remaining > 0;
        if self.actions_used() >= 2 && !can_still_move {
            self.turn_over = true;
        }
    }

    /// Consume la acción de búsqueda. Idempotente si ya se buscó este turno
    /// (p. ej. al confirmar una carta de tesoro diferida).
    pub fn take_search_action(&mut self) {
        if self.search_taken {
            return;
        }
        self.search_taken = true;
        self.action_taken = true;
        let can_still_move = self.moved
            && self.allow_split_move
            && self.movement_remaining > 0
            && !self.primary_taken;
        if self.actions_used() >= 2 && !can_still_move {
            self.turn_over = true;
        }
    }

    pub fn end_turn(&mut self) {
        self.turn_over = true;
    }
}
