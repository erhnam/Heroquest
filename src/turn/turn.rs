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
    /// El héroe ya ha realizado su acción.
    pub action_taken: bool,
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
                turn_over: false,
                must_leave: false,
                door_crossed: false,
                allow_split_move: false,
                pending_move: None,
            },
            faces,
        )
    }

    pub fn can_move(&self) -> bool {
        // Se puede mover mientras quede movimiento y el turno siga abierto.
        // Atacar primero no limita el movimiento: al agotarse, si ya se actuó
        // (`consume_step`), el turno termina igual.
        !self.turn_over && self.movement_remaining > 0
    }

    pub fn can_take_action(&self) -> bool {
        !self.turn_over && !self.action_taken && !self.must_leave
    }

    pub fn consume_step(&mut self) {
        if self.movement_remaining > 0 {
            self.movement_remaining -= 1;
            self.moved = true;
        }
        if self.movement_remaining == 0 && self.action_taken {
            self.turn_over = true;
        }
    }

    pub fn add_movement(&mut self, amount: u8) {
        self.movement_total = self.movement_total.saturating_add(amount);
        self.movement_remaining = self.movement_remaining.saturating_add(amount);
    }

    pub fn take_action(&mut self) {
        if !self.action_taken {
            self.action_taken = true;
        }
        if self.moved && !self.allow_split_move {
            self.turn_over = true;
        }
    }

    pub fn end_turn(&mut self) {
        self.turn_over = true;
    }
}
