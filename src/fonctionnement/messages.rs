//! Textes montrés au joueur, communs au terminal et à la fenêtre graphique.

use crate::mode_de_jeu::deplacement::Evenement;
use crate::mode_de_jeu::parties::{Lieu, Partie};
use crate::monde::carte::biome_en;
use crate::personnages::heros::Monture;
use crate::personnages::monstre::TypeMonstre;

/// Ce que Mathis répète en permanence.
const CRI_DE_MATHIS: &str = "Mathis : Je suis grand !";

/// Phrase qui décrit un événement (vide quand il n'y a rien à dire).
pub fn texte_evenement(evenement: &Evenement, partie: &Partie) -> String {
    match evenement {
        Evenement::ADeplace => String::new(),
        Evenement::Bloque => String::from("Impossible d'aller par là."),
        Evenement::Discussion(nom, message) => format!("{} : « {} »", nom, message),
        Evenement::EntreeMaison => String::from("Chez Dimitri. Ça sent la pizza froide et la vapoteuse à la mangue..."),
        Evenement::SortieMaison => String::from("Tu ressors de la tour. Ah, l'air frais !"),
        Evenement::MontureALaPorte => String::from("Ta monture ne passe pas la porte : descends d'abord (N)."),
        Evenement::MatteoApparait => String::from("Tiens ? Matteo vient d'apparaître pas loin d'ici... Va voir ce qu'il fabrique !"),
        Evenement::Combat(index) => {
            let monstre = &partie.monstres[*index];
            match monstre.type_monstre {
                TypeMonstre::Mathis => String::from(CRI_DE_MATHIS),
                TypeMonstre::Gobelin | TypeMonstre::Geant | TypeMonstre::Sorciere | TypeMonstre::Squelette | TypeMonstre::Dragon => {
                    format!("Un {} te barre la route !", monstre.type_monstre.nom())
                }
            }
        }
        Evenement::CombatBoss(replique) => {
            // au contact, il frappe : on annonce l'attaque qu'il prépare
            match partie.boss.attaque_a(1) {
                Some(attaque) => format!("{} (Il prépare son {} !)", replique, attaque.nom),
                None => replique.clone(),
            }
        }
        Evenement::EntreeTour(0) => String::from("La salle est vide… pour l'instant."),
        Evenement::EntreeTour(_) => String::from(CRI_DE_MATHIS),
        Evenement::SortieTour => String::from("Tu ressors de la tour."),
        Evenement::MonteeMathis => format!("??? Tu es monté sur Mathis. Ce n'est sûrement pas prévu. {}", CRI_DE_MATHIS),
        Evenement::MathisCrie => String::from(CRI_DE_MATHIS),
        Evenement::MonteeMonture => match &partie.heros.monture {
            Some(Monture::Animal(animal)) => format!("Tu montes sur : {}.", animal.espece.nom()),
            Some(Monture::Mathis(_)) | None => String::new(),
        },
        Evenement::DescenteMonture => String::from("Tu mets pied à terre."),
        Evenement::MonteeImpossible => {
            if partie.heros.monture.is_some() {
                String::from("Tu as déjà une monture.")
            } else {
                String::from("Aucun animal à monter à côté de toi.")
            }
        }
        Evenement::DescenteImpossible => {
            if partie.heros.monture.is_some() {
                String::from("Impossible de descendre ici.")
            } else {
                String::from("Tu es déjà à pied.")
            }
        }
    }
}

/// Position du héros et biome où il se trouve.
pub fn texte_position(partie: &Partie) -> String {
    let position = partie.heros.position;
    match partie.lieu() {
        Lieu::Tour(0) => return String::from("Lieu : la tour de Corné"),
        Lieu::Tour(_) => return String::from("Lieu : la tour de Soulaire-et-Bourg"),
        Lieu::Monde => {}
    }
    if partie.carte.est_interieur(position) {
        return String::from("Lieu : chez Dimitri, dans la tour");
    }
    let biome = match biome_en(&partie.carte, position) {
        Some(biome) => biome.nom(),
        None => "aucun",
    };
    format!("Position : ({}, {})   Biome : {}", position.x, position.y, biome)
}
