use crate::mode_de_jeu::deplacement::{Butin, Evenement};
use crate::mode_de_jeu::parties::{Lieu, Partie};
use crate::monde::carte::biome_en;
use crate::monde::interieurs::{NOMS_DES_TOURS, NOM_ARENE};
use crate::personnages::heros::Monture;
use crate::personnages::monstre::TypeMonstre;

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
        Evenement::Bloque => String::new(),
        Evenement::Discussion(nom, message) => format!("{} : « {} »", nom, message),
        Evenement::EntreeMaison => String::from("Tu pousses la porte. Le feu crépite dans la cheminée, mais il n'y a personne."),
        Evenement::SortieMaison => String::from("Tu ressors de la maison et tu refermes la porte."),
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
            match partie.boss.attaque_a(1) {
                Some(attaque) => format!("{} (Il prépare son {} !)", replique, attaque.nom),
                None => replique.clone(),
            }
        }
        Evenement::EntreeTour => {
            if let Some(boss) = partie.monstres.first() {
                if let Some(replique) = replique_de_boss(&boss.type_monstre) {
                    return String::from(replique);
                }
            }
            String::from("La salle est vide… pour l'instant.")
        }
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
        Evenement::DescenteMonture => String::new(),
        Evenement::MonteeImpossible => String::from("Aucun animal à monter à côté de toi."),
        Evenement::DescenteImpossible => String::from("Impossible de descendre ici."),
        Evenement::PasPret | Evenement::SortLance | Evenement::CoupDansLeVide => String::new(),
        Evenement::Touche(nom, perte, _) => format!("Touché ! {} perd {:.0} PV.", nom, perte),
        Evenement::AnimalPassif(nom) => format!("{} n'a rien fait de mal : il ne prend aucun dégât.", nom),
        Evenement::Vaincu(nom, xp, niveaux, butin) => {
            let mut texte = format!("{} est vaincu ! +{} xp.", nom, xp);
            match butin {
                Butin::Rien => {}
                Butin::Gagne(objet) => texte += &format!(" Tu ramasses : {} !", objet),
                Butin::SacPlein(objet) => texte += &format!(" Il laisse : {}, mais ton sac est plein.", objet),
            }
            if *niveaux > 0 {
                texte += &format!(" Niveau {} ! Tu as {} point(s) de compétence (C).", partie.heros.niveau, partie.heros.points_competence);
            }
            texte
        }
        Evenement::EnnemiFrappe(..) => String::new(),
        Evenement::HerosBlesse(nom, perte) => format!("{} te frappe : -{:.0} PV.", nom, perte),
        Evenement::ElementChoisi => String::new(),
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
        Lieu::Maison(_) => {
            let devant = partie.position_dans_le_monde();
            return format!("Maison en ({}, {})", devant.x, devant.y);
        }
        Lieu::Monde => {}
    }
    let biome = match biome_en(&partie.carte, position) {
        Some(biome) => biome.nom(),
        None => "aucun",
    };
    format!("Position : ({}, {})   Biome : {}", position.x, position.y, biome)
}
