//! Statistiques communes aux héros et aux monstres.

use crate::arsenal::elements::Element;

/// Statistiques d'un personnage (héros ou monstre).
pub struct Competences {
    /// Points de vie.
    pub pv: f32,
    /// PV maximum : un soin ou la régénération ne peuvent pas dépasser cette valeur.
    pub pv_max: f32,
    /// Force d'attaque (50 à 200).
    pub force: u32,
    /// Portée d'attaque, en cases (1 à 5).
    pub portee: u32,
    /// PV regagnés par seconde (0 à 10).
    pub regeneration: u32,
    /// Défense (0 à 50).
    pub defense: u32,
    /// Vitesse d'attaque (50 à 200) : plus elle est haute, plus les attaques s'enchaînent vite.
    pub vitesse_attaque: u32,
    /// Élément du personnage.
    pub element: Element,
}
