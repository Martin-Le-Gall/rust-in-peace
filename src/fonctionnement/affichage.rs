//! Affichage dans le terminal : le seul endroit du jeu qui écrit à l'écran.
use std::io;

use crate::mode_de_jeu::deplacement::{Action, Direction, Evenement, Position};
use crate::monde::carte::{biome_en, Carte, Case, HAUTEUR, LARGEUR};

/// Caractère qui représente un terrain à l'écran.
fn symbole(case: Case) -> char {
    match case {
        Case::Herbe => '.',
        Case::Arbre => 'T',
        Case::Sable => 's',
        Case::Cactus => 'C',
        Case::Plage => ',',
        Case::Eau => '~',
        Case::Neige => '*',
        Case::Rocher => '^',
    }
}

/// Affiche la carte, avec le héros (`@`), Matteo (`M`) et le repaire du dragon (`D`).
pub fn afficher_carte(carte: &Carte, heros: Position) {
    for y in 0..HAUTEUR {
        let mut ligne = String::new();
        for x in 0..LARGEUR {
            let position = Position { x, y };
            let caractere = if position == heros {
                '@'
            } else if position == carte.matteo {
                'M'
            } else if position == carte.repaire_dragon {
                'D'
            } else {
                match carte.case(position) {
                    Some(case) => symbole(case),
                    None => ' ',
                }
            };
            ligne.push(caractere);
        }
        println!("{}", ligne);
    }
    println!("Biome : {}", biome_en(heros).nom());
}

/// Lit une touche au clavier et la traduit en action.
///
/// z / q / s / d : se déplacer, m : monter, n : descendre, x : quitter.
pub fn lire_action() -> Action {
    loop {
        println!("Action (z q s d : bouger, m : monter, n : descendre, x : quitter) :");
        let mut saisie = String::new();
        if io::stdin().read_line(&mut saisie).is_err() {
            return Action::Quitter;
        }
        match saisie.trim() {
            "z" => return Action::Bouger(Direction::Haut),
            "s" => return Action::Bouger(Direction::Bas),
            "q" => return Action::Bouger(Direction::Gauche),
            "d" => return Action::Bouger(Direction::Droite),
            "m" => return Action::Monter,
            "n" => return Action::Descendre,
            "x" => return Action::Quitter,
            _ => println!("Touche inconnue."),
        }
    }
}

/// Affiche le résultat d'une action.
pub fn afficher_evenement(evenement: &Evenement) {
    match evenement {
        Evenement::ADeplace => {}
        Evenement::Bloque => println!("Impossible d'aller par là."),
        Evenement::Discussion => println!("Matteo est juste devant toi."),
    }
}