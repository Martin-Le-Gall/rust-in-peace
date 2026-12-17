//! Textes montrés au joueur, communs au terminal et à la fenêtre graphique.

use crate::mode_de_jeu::deplacement::Evenement;
use crate::mode_de_jeu::parties::{Lieu, Partie};
use crate::monde::carte::biome_en;
use crate::monde::interieurs::NOMS_DES_TOURS;
use crate::personnages::heros::Monture;
use crate::personnages::monstre::TypeMonstre;

/// Ce que Mathis répète en permanence.
const CRI_DE_MATHIS: &str = "Mathis : Je suis grand !";

/// Ce que dit un boss de tour quand on le croise (`None` pour un monstre ordinaire).
fn replique_de_boss(type_monstre: &TypeMonstre) -> Option<&'static str> {
    match type_monstre {
        TypeMonstre::Mathis => Some(CRI_DE_MATHIS),
        TypeMonstre::Maelys => Some("Maëlys : Les ronces t'ont laissé entrer. Elles ne te laisseront pas repartir."),
        TypeMonstre::Pimprenelle => Some("Pimprenelle : Ici, même la neige m'obéit. Tu vas geler sur place."),
        TypeMonstre::Gobelin | TypeMonstre::Geant | TypeMonstre::Sorciere | TypeMonstre::Squelette | TypeMonstre::Dragon => None,
    }
}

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
            match replique_de_boss(&monstre.type_monstre) {
                Some(replique) => String::from(replique),
                None => format!("Un {} te barre la route !", monstre.type_monstre.nom()),
            }
        }
        Evenement::CombatBoss(replique) => {
            // au contact, il frappe : on annonce l'attaque qu'il prépare
            match partie.boss.attaque_a(1) {
                Some(attaque) => format!("{} (Il prépare son {} !)", replique, attaque.nom),
                None => replique.clone(),
            }
        }
        // le boss de la tour accueille le héros
        Evenement::EntreeTour => match partie.monstres.first().and_then(|boss| replique_de_boss(&boss.type_monstre)) {
            Some(replique) => String::from(replique),
            None => String::from("La salle est vide… pour l'instant."),
        },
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
        Evenement::PasPret | Evenement::SortLance | Evenement::CoupDansLeVide => String::new(),
        Evenement::Touche(nom, perte, _) => format!("Touché ! {} perd {:.0} PV.", nom, perte),
        Evenement::AnimalPassif(nom) => format!("{} n'a rien fait de mal : il ne prend aucun dégât.", nom),
        Evenement::Vaincu(nom, xp, niveaux) => match niveaux {
            0 => format!("{} est vaincu ! +{} xp.", nom, xp),
            _ => format!("{} est vaincu ! +{} xp. Niveau {} !", nom, xp, partie.heros.niveau),
        },
        Evenement::HerosBlesse(nom, perte) => format!("{} te frappe : -{:.0} PV.", nom, perte),
        Evenement::ElementChoisi => String::new(), // l'affichage montre les éléments à part
        Evenement::ObjetEquipe(nom) => format!("Tu t'équipes : {}.", nom),
        Evenement::ObjetRetire(nom) => format!("{} retourne dans ton sac.", nom),
        Evenement::PotionBue(nom) => format!("Tu bois : {}.", nom),
        Evenement::InventaireImpossible(raison) => format!("{}.", raison),
        Evenement::HerosMort => format!("Tu t'effondres... et te réveilles à {}.", partie.personnage.lieu_de_depart()),
    }
}

/// Position du héros et biome où il se trouve.
pub fn texte_position(partie: &Partie) -> String {
    let position = partie.heros.position;
    if let Lieu::Tour(numero) = partie.lieu() {
        return format!("Lieu : {}", NOMS_DES_TOURS[numero]);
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
