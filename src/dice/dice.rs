use rand::Rng;
use rand::SeedableRng;
use rand::rngs::StdRng;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Caras del dado de combate de HeroQuest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiceFace {
    Skull,
    WhiteShield,
    BlackShield,
}

impl DiceFace {
    pub fn is_skull(self) -> bool {
        matches!(self, DiceFace::Skull)
    }

    pub fn is_white(self) -> bool {
        matches!(self, DiceFace::WhiteShield)
    }

    pub fn is_black(self) -> bool {
        matches!(self, DiceFace::BlackShield)
    }

    /// Glifo para mostrar el dado en el registro y la bandeja.
    pub fn glyph(self) -> &'static str {
        match self {
            DiceFace::Skull => "💀",
            DiceFace::WhiteShield => "⬜",
            DiceFace::BlackShield => "⬛",
        }
    }
}

/// Une los glifos de una tirada ([💀⬜⬛...]).
pub fn faces_text(faces: &[DiceFace]) -> String {
    faces.iter().map(|f| f.glyph()).collect()
}

/// Fuente de aleatoriedad inyectable (permite tests deterministas).
pub trait Dice: Send {
    fn face(&mut self) -> DiceFace;
    fn d6(&mut self) -> u8;
}

/// Dados reales.
pub struct RandomDice {
    rng: StdRng,
}

impl RandomDice {
    pub fn new() -> Self {
        Self {
            rng: StdRng::from_os_rng(),
        }
    }

    pub fn seeded(seed: u64) -> Self {
        Self {
            rng: StdRng::seed_from_u64(seed),
        }
    }
}

impl Default for RandomDice {
    fn default() -> Self {
        Self::new()
    }
}

impl Dice for RandomDice {
    fn face(&mut self) -> DiceFace {
        match self.rng.random_range(1..=6) {
            1 | 3 | 5 => DiceFace::Skull,
            2 | 4 => DiceFace::WhiteShield,
            6 => DiceFace::BlackShield,
            _ => unreachable!(),
        }
    }

    fn d6(&mut self) -> u8 {
        self.rng.random_range(1..=6)
    }
}

/// Dados con resultados prefijados, para tests.
pub struct ScriptedDice {
    faces: VecDeque<DiceFace>,
    d6s: VecDeque<u8>,
    fallback_face: DiceFace,
    fallback_d6: u8,
}

impl ScriptedDice {
    pub fn new(faces: impl IntoIterator<Item = DiceFace>) -> Self {
        Self {
            faces: faces.into_iter().collect(),
            d6s: VecDeque::new(),
            fallback_face: DiceFace::BlackShield,
            fallback_d6: 6,
        }
    }

    pub fn with_d6(mut self, values: impl IntoIterator<Item = u8>) -> Self {
        self.d6s = values.into_iter().collect();
        self
    }

    pub fn with_fallback_face(mut self, face: DiceFace) -> Self {
        self.fallback_face = face;
        self
    }

    pub fn with_fallback_d6(mut self, value: u8) -> Self {
        self.fallback_d6 = value;
        self
    }
}

impl Dice for ScriptedDice {
    fn face(&mut self) -> DiceFace {
        self.faces.pop_front().unwrap_or(self.fallback_face)
    }

    fn d6(&mut self) -> u8 {
        self.d6s.pop_front().unwrap_or(self.fallback_d6)
    }
}

/// Tirada de movimiento de héroe: 2 dados rojos.
pub fn roll_movement(dice: &mut dyn Dice) -> u8 {
    roll_movement_faces(dice, 2).iter().sum()
}

/// Tira N dados rojos de movimiento y devuelve sus valores.
pub fn roll_movement_faces(dice: &mut dyn Dice, count: u8) -> Vec<u8> {
    (0..count.max(1)).map(|_| dice.d6()).collect()
}

/// Cuenta calaveras de ataque.
pub fn roll_attack(dice: &mut dyn Dice, count: u8) -> u8 {
    roll_attack_faces(dice, count)
        .iter()
        .filter(|face| face.is_skull())
        .count() as u8
}

/// Tira N dados de ataque y devuelve sus caras (calaveras = impactos).
pub fn roll_attack_faces(dice: &mut dyn Dice, count: u8) -> Vec<DiceFace> {
    (0..count).map(|_| dice.face()).collect()
}

/// Tira N dados de defensa y devuelve sus caras.
pub fn roll_defense_faces(dice: &mut dyn Dice, count: u8, hero: bool) -> Vec<DiceFace> {
    let _ = hero;
    (0..count).map(|_| dice.face()).collect()
}

/// Cuenta escudos de defensa: blancos para héroes, negros para monstruos.
pub fn roll_defense(dice: &mut dyn Dice, count: u8, hero: bool) -> u8 {
    roll_defense_faces(dice, count, hero)
        .iter()
        .filter(|face| {
            if hero {
                face.is_white()
            } else {
                face.is_black()
            }
        })
        .count() as u8
}
