//! Version terminal du jeu : la carte en caractères, les actions au clavier avec Entrée.
use std::io;

use crate::fonctionnement::messages::{texte_evenement, texte_position};
use crate::fonctionnement::sauvegarde;
use crate::mode_de_jeu::deplacement::{deplacer_mobs, Action, Direction, Evenement, Position};
use crate::mode_de_jeu::parties::{Partie, Personnage, PERSONNAGES};
use crate::monde::carte::coin_vue;

/// Largeur de la partie de la carte visible à l'écran, en cases.
const VUE_LARGEUR: i32 = 60;
/// Hauteur de la partie de la carte visible à l'écran, en cases.
const VUE_HAUTEUR: i32 = 20;
/// Nombre d'actions entre deux apparitions de Matteo près du héros.
const ACTIONS_ENTRE_MATTEO: u32 = 40;
/// Après un changement de biome, Matteo ne revient pas avant ce nombre d'actions.
const ACTIONS_MIN_MATTEO: u32 = 5;

/// Ce que le joueur tape : une action de jeu, ou sauvegarder.
enum Commande {
    Jouer(Action),
    Sauvegarder,
}

/// Lance une partie dans le terminal, jusqu'à ce que le joueur quitte.
/// La progression du héros est reprise au début et enregistrée à la fin.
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
        // Au tour par tour, Matteo court d'une case à chaque action, et surgit près du héros
        // à chaque changement de biome ou toutes les quelques actions.
        partie.avancer_poursuite();
        deplacer_mobs(&mut partie);
        depuis_matteo += 1;
        let biome = partie.biome_du_heros();
        let change_de_biome = match (dernier_biome, biome) {
            (Some(avant), Some(maintenant)) => avant != maintenant,
            _ => false,
        };
        if biome.is_some() {
            dernier_biome = biome;
        }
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

/// Le héros est mort : on sauvegarde (son sac est gardé), puis le joueur valide
/// avec Entrée pour réapparaître à son dernier point de sauvegarde.
fn mourir(partie: &mut Partie) {
    if let Err(erreur) = sauvegarde::enregistrer(partie) {
        println!("{}", erreur);
    }
    println!("*** TU ES MORT *** (Entrée pour réapparaître)");
    let mut saisie = String::new();
    let _ = io::stdin().read_line(&mut saisie); // n'importe quelle réponse valide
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
            Ok(0) | Err(_) => return None, // fin de l'entrée (Ctrl+D) ou erreur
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

/// Affiche la partie de la carte autour du héros (`@`), avec les PNJ (`M`),
/// le repaire du dragon (`D`), les monstres (`&`) et les animaux (`a`) visibles.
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
///
/// z / q / s / d : se déplacer, f : monter ou descendre, v : sauvegarder,
/// x : quitter (en sauvegardant).
fn lire_commande() -> Commande {
    loop {
        println!("Action (z q s d : bouger, f : monter / descendre, v : sauvegarder, x : quitter) :");
        let mut saisie = String::new();
        match io::stdin().read_line(&mut saisie) {
            Ok(0) | Err(_) => return Commande::Jouer(Action::Quitter), // fin de l'entrée (Ctrl+D) ou erreur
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
