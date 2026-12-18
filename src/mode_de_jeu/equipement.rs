use crate::arsenal::inventaire::Equipement;
use crate::arsenal::objets::{Effet, Objet, Potion};
use crate::mode_de_jeu::deplacement::Evenement;
use crate::mode_de_jeu::parties::Partie;
use crate::personnages::heros::Heros;

/// Utilise l'objet du sac à cette place.
pub fn utiliser_objet(partie: &mut Partie, index: usize) -> Evenement {
    let heros = &mut partie.heros;
    let objet = match heros.inventaire.sac.get(index) {
        Some(objet) => objet,
        None => return Evenement::InventaireImpossible(String::from("Cette case est vide")),
    };
    let nom = objet.nom();
    match objet {
        Objet::Potion(Potion::Antidote(_)) => {
            Evenement::InventaireImpossible(String::from("Tu n'as aucun état à soigner"))
        }
        Objet::Potion(potion) => {
            let effet = potion.effet();
            match heros.inventaire.retirer(index) {
                Ok(_) => {
                    boire(heros, effet);
                    Evenement::PotionBue(nom)
                }
                Err(erreur) => Evenement::InventaireImpossible(erreur),
            }
        }
        Objet::Arme(_) | Objet::Armure(_) => match heros.inventaire.equiper(index) {
            Ok(()) => Evenement::ObjetEquipe(nom),
            Err(erreur) => Evenement::InventaireImpossible(erreur),
        },
    }
}

/// Range dans le sac l'arme ou la pièce d'armure portée à cette place.
pub fn retirer_equipement(partie: &mut Partie, equipement: &Equipement) -> Evenement {
    match partie.heros.inventaire.retirer_equipement(equipement) {
        Ok(nom) => Evenement::ObjetRetire(nom),
        Err(erreur) => Evenement::InventaireImpossible(erreur),
    }
}

/// Applique l'effet d'une potion au héros.
fn boire(heros: &mut Heros, effet: Effet) {
    match effet {
        Effet::Soin(pv) => heros.soigner(pv),
        Effet::Bonus(caracteristique, valeur, duree) => heros.ajouter_bonus(caracteristique, valeur, duree),
        Effet::Guerison => {}
    }
}
