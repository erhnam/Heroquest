#![allow(clippy::module_inception)]

pub mod dice;

pub use dice::{
    Dice, DiceFace, RandomDice, ScriptedDice, faces_text, roll_attack, roll_attack_faces,
    roll_defense, roll_defense_faces, roll_movement, roll_movement_faces,
};
