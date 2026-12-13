//! Déplacements sur la carte.

/// Position d'un personnage sur la carte, en cases.
#[derive(Clone, Copy, PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}
