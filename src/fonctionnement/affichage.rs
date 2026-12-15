//! Affichage dans le terminal : le seul endroit du jeu qui écrit à l'écran.
use std::io;

use crate::mode_de_jeu::deplacement::{Action, Direction, Evenement, Position};
use crate::monde::carte::{biome_en, Carte, HAUTEUR, LARGEUR};

/// Largeur de la partie de la carte visible à l'écran, en cases.
const FENETRE_LARGEUR: i32 = 60;
/// Hauteur de la partie de la carte visible à l'écran, en cases.
const FENETRE_HAUTEUR: i32 = 20;

/// Première case visible sur un axe : la fenêtre est centrée sur le héros,
/// sans dépasser les bords de la carte.
fn debut_fenetre(centre: i32, taille_fenetre: i32, taille_carte: i32) -> i32 {
    let debut = centre - taille_fenetre / 2;
    let debut_max = taille_carte - taille_fenetre;
    if debut < 0 {
        0
    } else if debut > debut_max {
        debut_max
    } else {
        debut
    }
}

/// Affiche la partie de la carte autour du héros (`@`), avec Matteo (`M`)
/// et le repaire du dragon (`D`) s'ils sont dans la fenêtre.
pub fn afficher_carte(carte: &Carte, heros: Position) {
    let debut_x = debut_fenetre(heros.x, FENETRE_LARGEUR, LARGEUR as i32);
    let debut_y = debut_fenetre(heros.y, FENETRE_HAUTEUR, HAUTEUR as i32);

    for y in debut_y..debut_y + FENETRE_HAUTEUR {
        let mut ligne = String::new();
        for x in debut_x..debut_x + FENETRE_LARGEUR {
            let position = Position { x, y };
            let caractere = if position == heros {
                '@'
            } else if position == carte.matteo {
                'M'
            } else if position == carte.repaire_dragon {
                'D'
            } else {
                match carte.case(position) {
                    Some(case) => case.symbole(),
                    None => ' ',
                }
            };
            ligne.push(caractere);
        }
        println!("{}", ligne);
    }

    let biome = match biome_en(carte, heros) {
        Some(biome) => biome.nom(),
        None => "—",
    };
    println!("Position : ({}, {})   Biome : {}", heros.x, heros.y, biome);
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
