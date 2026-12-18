//! Textes montrés au joueur, communs au terminal et à la fenêtre graphique.

use crate::mode_de_jeu::deplacement::Evenement;
use crate::mode_de_jeu::parties::{Lieu, Partie};
use crate::monde::carte::biome_en;
use crate::monde::interieurs::{NOMS_DES_TOURS, NOM_ARENE};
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
        TypeMonstre::Gobelin
        | TypeMonstre::Geant
        | TypeMonstre::Sorciere
        | TypeMonstre::Squelette
        | TypeMonstre::Dragon
        | TypeMonstre::CochonMouton => None,
    }
}

/// Phrase qui décrit un événement (vide quand il n'y a rien à dire).
pub fn texte_evenement(evenement: &Evenement, partie: &Partie) -> String {
    match evenement {
        Evenement::ADeplace => String::new(),
        Evenement::Bloque => String::new(), // on voit bien que le héros est bloqué
        Evenement::Discussion(nom, message) => format!("{} : « {} »", nom, message),
        Evenement::EntreeMaison => String::from("Chez Dimitri. Ça sent la pizza froide et la vapoteuse à la mangue..."),
        Evenement::SortieMaison => String::from("Tu ressors de la tour. Ah, l'air frais !"),
        Evenement::MontureALaPorte => String::from("Ta monture ne passe pas la porte : descends d'abord (F)."),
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
        Evenement::EntreeArene => match partie.boss.repliques.first() {
            Some(replique) => replique.clone(),
            None => String::from("L'arène est vide… pour l'instant."),
        },
        Evenement::SortieArene => String::from("Tu ressors de l'arène."),
        Evenement::MonteeMathis => format!("??? Tu es monté sur Mathis. Ce n'est sûrement pas prévu. {}", CRI_DE_MATHIS),
        Evenement::MathisCrie => String::from(CRI_DE_MATHIS),
        Evenement::MonteeMonture => match &partie.heros.monture {
            Some(Monture::Animal(animal)) => format!("Tu montes sur : {}.", animal.espece.nom()),
            Some(Monture::Mathis(_)) | None => String::new(),
        },
        Evenement::DescenteMonture => String::new(), // on le voit à l'écran
        // avec F, on ne tente de monter qu'à pied, et de descendre qu'en selle
        Evenement::MonteeImpossible => String::from("Aucun animal à monter à côté de toi."),
        Evenement::DescenteImpossible => String::from("Impossible de descendre ici."),
        Evenement::PasPret | Evenement::SortLance | Evenement::CoupDansLeVide => String::new(),
        Evenement::Touche(nom, perte, _) => format!("Touché ! {} perd {:.0} PV.", nom, perte),
        Evenement::AnimalPassif(nom) => format!("{} n'a rien fait de mal : il ne prend aucun dégât.", nom),
        Evenement::Vaincu(nom, xp, niveaux) => match niveaux {
            0 => format!("{} est vaincu ! +{} xp.", nom, xp),
            _ => format!(
                "{} est vaincu ! +{} xp. Niveau {} ! Tu as {} point(s) de compétence (C).",
                nom, xp, partie.heros.niveau, partie.heros.points_competence
            ),
        },
        Evenement::EnnemiFrappe(..) => String::new(), // une animation, pas de texte
        Evenement::HerosBlesse(nom, perte) => format!("{} te frappe : -{:.0} PV.", nom, perte),
        Evenement::ElementChoisi => String::new(), // l'affichage montre les éléments à part
        Evenement::ObjetEquipe(nom) => format!("Tu t'équipes : {}.", nom),
        Evenement::ObjetRetire(nom) => format!("{} retourne dans ton sac.", nom),
        Evenement::PotionBue(nom) => format!("Tu bois : {}.", nom),
        Evenement::InventaireImpossible(raison) => format!("{}.", raison),
        Evenement::CompetenceAmelioree(amelioration) => format!(
            "{} : {}. Points restants : {}.",
            amelioration.nom(),
            amelioration.valeur(&partie.heros.competences),
            partie.heros.points_competence
        ),
        Evenement::AmeliorationImpossible(raison) => format!("{}.", raison),
        Evenement::HerosMort => String::from("Tu t'effondres... Tu es mort."),
        Evenement::Reapparition if partie.lieu() != Lieu::Monde => String::from("Tu reprends tes esprits à l'entrée de la salle. Ton compagnon se bat encore !"),
        Evenement::Reapparition => String::from("Tu reprends tes esprits là où tu as sauvegardé. Ton sac est intact."),
    }
}

/// Position du héros et biome où il se trouve.
pub fn texte_position(partie: &Partie) -> String {
    let position = partie.heros.position;
    match partie.lieu() {
        Lieu::Tour(numero) => return format!("Lieu : {}", NOMS_DES_TOURS[numero]),
        Lieu::Arene => return format!("Lieu : {}", NOM_ARENE),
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
