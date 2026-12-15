//! Déplacements sur la carte.

use crate::monde::carte::{Carte, Case};
use crate::personnages::animaux::Espece;
use crate::personnages::heros::Heros;

/// Position d'un personnage sur la carte, en cases.
#[derive(Clone, Copy, PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

/// Les quatre directions de déplacement.
#[derive(Clone, Copy)]
pub enum Direction {
    Haut,
    Bas,
    Gauche,
    Droite,
}

impl Position {
    /// Renvoie la case voisine dans la direction donnée (elle peut être hors de la carte).
    pub fn voisine(&self, direction: Direction) -> Position {
        match direction {
            Direction::Haut => Position { x: self.x, y: self.y - 1 },
            Direction::Bas => Position { x: self.x, y: self.y + 1 },
            Direction::Gauche => Position { x: self.x - 1, y: self.y },
            Direction::Droite => Position { x: self.x + 1, y: self.y },
        }
    }
}

/// Ce que le joueur demande de faire.
pub enum Action {
    Bouger(Direction),
    Monter,
    Descendre,
    Quitter,
}

/// Ce qui s'est passé après une action, pour que l'affichage le montre.
pub enum Evenement {
    /// Le héros a avancé.
    ADeplace,
    /// Le chemin est bloqué : le héros n'a pas bougé.
    Bloque,
    /// Le héros est devant Matteo.
    Discussion,
}

/// Indique si on peut entrer sur cette case, à pied (`None`) ou avec la monture donnée.
///
/// Le dauphin nage dans l'eau et touche la plage et les pontons, où l'on monte et descend.
/// Les autres montures vont partout où l'on peut marcher.
pub fn case_franchissable(case: Case, monture: Option<&Espece>) -> bool {
    match monture {
        Some(Espece::Dauphin) => match case {
            Case::Eau | Case::Plage | Case::Ponton => true,
            _ => false,
        },
        _ => case.est_praticable(),
    }
}

/// Fait avancer le héros dans une direction : 1 case à pied, 2 cases sur une monture.
///
/// Le héros s'arrête devant le premier obstacle rencontré.
pub fn deplacer(heros: &mut Heros, direction: Direction, carte: &Carte) -> Evenement {
    let monture = match &heros.monture {
        Some(animal) => Some(&animal.espece),
        None => None,
    };
    let pas = if monture.is_some() { 2 } else { 1 };

    let mut a_bouge = false;
    for _ in 0..pas {
        let cible = heros.position.voisine(direction);
        if cible == carte.matteo {
            if a_bouge {
                break;
            }
            return Evenement::Discussion;
        }
        match carte.case(cible) {
            Some(case) => {
                if case_franchissable(case, monture) {
                    heros.position = cible;
                    a_bouge = true;
                } else {
                    break;
                }
            }
            None => break,
        }
    }

    if a_bouge {
        Evenement::ADeplace
    } else {
        Evenement::Bloque
    }
}