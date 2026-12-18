use std::io;

use crate::fonctionnement::messages::{texte_evenement, texte_position};
use crate::fonctionnement::sauvegarde;
use crate::mode_de_jeu::deplacement::{deplacer_mobs, Action, Direction, Evenement, Position};
use crate::mode_de_jeu::parties::{Partie, Personnage, PERSONNAGES};
use crate::monde::carte::coin_vue;

const VUE_LARGEUR: i32 = 60;
const VUE_HAUTEUR: i32 = 20;
const ACTIONS_ENTRE_MATTEO: u32 = 40;
const ACTIONS_MIN_MATTEO: u32 = 5;

enum Commande {
    Jouer(Action),
    Sauvegarder,
}

/// Lance une partie dans le terminal, jusqu'à ce que le joueur quitte.
pub fn jouer() {
    let personnage = match choisir_personnage() {
        Some(personnage) => personnage,
        None => return,
    };
    let mut partie = Partie::new(personnage);
    match sauvegarde::charger(&mut partie) {
        Ok(true) => println!("Partie reprise : niveau {}.", partie.heros.niveau),
        Ok(false) => println!("Nouvelle partie : départ à {}.", partie.personnage.lieu_de_depart()),
        Err(erreur) => println!("{} (nouvelle partie)", erreur),
    }
    let mut depuis_matteo = 0;
    let mut dernier_biome = partie.biome_du_heros();
    loop {
        partie.avancer_poursuite();
        deplacer_mobs(&mut partie);
        depuis_matteo += 1;
        let change_de_biome = partie.a_change_de_biome(&mut dernier_biome);
        if depuis_matteo >= ACTIONS_ENTRE_MATTEO || (change_de_biome && depuis_matteo >= ACTIONS_MIN_MATTEO) {
            depuis_matteo = 0;
            if let Some(evenement) = partie.faire_apparaitre_matteo() {
                println!("{}", texte_evenement(&evenement, &partie));
            }
        }
        afficher_carte(&partie);
        let action = match lire_commande() {
            Commande::Jouer(action) => action,
            Commande::Sauvegarder => {
                match sauvegarde::enregistrer(&mut partie) {
                    Ok(()) => println!("Partie sauvegardée : tu réapparaîtras ici."),
                    Err(erreur) => println!("{}", erreur),
                }
                continue;
            }
        };
        match partie.executer(action) {
            Some(evenement) => {
                montrer(&evenement, &partie);
                if let Evenement::HerosMort = evenement {
                    mourir(&mut partie);
                }
            }
            None => break,
        }
    }
    match sauvegarde::enregistrer(&mut partie) {
        Ok(()) => println!("Progression enregistrée."),
        Err(erreur) => println!("{}", erreur),
    }
}

/// Écrit le texte d'un événement, s'il y en a un.
fn montrer(evenement: &Evenement, partie: &Partie) {
    let texte = texte_evenement(evenement, partie);
    if !texte.is_empty() {
        println!("{}", texte);
    }
}

/// Le héros est mort : on sauvegarde.
fn mourir(partie: &mut Partie) {
    if let Err(erreur) = sauvegarde::enregistrer(partie) {
        println!("{}", erreur);
    }
    println!("*** TU ES MORT *** (Entrée pour réapparaître)");
    let mut saisie = String::new();
    let _ = io::stdin().read_line(&mut saisie);
    if let Some(evenement) = partie.executer(Action::Reapparaitre) {
        montrer(&evenement, partie);
    }
}

/// Demande au joueur avec quel héros il veut jouer (`None` si l'entrée est fermée).
fn choisir_personnage() -> Option<Personnage> {
    loop {
        println!("Choisis ton héros :");
        for (numero, personnage) in PERSONNAGES.iter().enumerate() {
            let progression = match sauvegarde::niveau_enregistre(*personnage) {
                Some(niveau) => format!("niveau {}", niveau),
                None => String::from("nouvelle partie"),
            };
            println!("  {} : {}, {} ({})", numero + 1, personnage.nom(), personnage.titre(), progression);
        }
        let mut saisie = String::new();
        match io::stdin().read_line(&mut saisie) {
            Ok(0) | Err(_) => return None,
            Ok(_) => {}
        }
        match saisie.trim() {
            "1" => return Some(PERSONNAGES[0]),
            "2" => return Some(PERSONNAGES[1]),
            "3" => return Some(PERSONNAGES[2]),
            _ => println!("Tape 1, 2 ou 3."),
        }
    }
}

/// Affiche la partie de la carte autour du héros.
fn afficher_carte(partie: &Partie) {
    let carte = partie.carte_actuelle();
    let heros = partie.heros.position;
    let coin = coin_vue(carte, heros, VUE_LARGEUR, VUE_HAUTEUR);

    for y in coin.y..coin.y + VUE_HAUTEUR {
        let mut ligne = String::new();
        for x in coin.x..coin.x + VUE_LARGEUR {
            let position = Position { x, y };
            let caractere = if position == heros {
                '@'
            } else if partie.pnj_en(position).is_some() {
                'M'
            } else if partie.boss_en(position).is_some() {
                'D'
            } else if partie.monstre_en(position).is_some() {
                '&'
            } else if partie.animal_en(position).is_some() {
                'a'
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
    println!("{}", texte_position(partie));
}

/// Lit une touche au clavier et la traduit en commande.
fn lire_commande() -> Commande {
    loop {
        println!("Action (z q s d : bouger, f : monter / descendre, v : sauvegarder, x : quitter) :");
        let mut saisie = String::new();
        match io::stdin().read_line(&mut saisie) {
            Ok(0) | Err(_) => return Commande::Jouer(Action::Quitter),
            Ok(_) => {}
        }
        match saisie.trim() {
            "z" => return Commande::Jouer(Action::Bouger(Direction::Haut)),
            "s" => return Commande::Jouer(Action::Bouger(Direction::Bas)),
            "q" => return Commande::Jouer(Action::Bouger(Direction::Gauche)),
            "d" => return Commande::Jouer(Action::Bouger(Direction::Droite)),
            "f" => return Commande::Jouer(Action::Interagir),
            "v" => return Commande::Sauvegarder,
            "x" => return Commande::Jouer(Action::Quitter),
            _ => println!("Touche inconnue."),
        }
    }
}
