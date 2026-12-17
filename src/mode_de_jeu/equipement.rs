//! L'inventaire en jeu : équiper une arme ou une armure, la ranger, boire une potion.

use crate::arsenal::inventaire::Equipement;
use crate::arsenal::objets::{Effet, Objet, Potion};
use crate::mode_de_jeu::deplacement::Evenement;
use crate::mode_de_jeu::parties::Partie;
use crate::personnages::heros::Heros;

/// Utilise l'objet du sac à cette place : une arme ou une armure s'équipe
/// (l'ancienne retourne dans le sac), une potion se boit.
pub fn utiliser_objet(partie: &mut Partie, index: usize) -> Evenement {
    let heros = &mut partie.heros;
    let objet = match heros.inventaire.sac.get(index) {
        Some(objet) => objet,
        None => return Evenement::InventaireImpossible(String::from("Cette case est vide")),
    };
    let nom = objet.nom();
    match objet {
        // aucun état (brûlure, gel...) n'est encore infligé : on garde l'antidote
        Objet::Potion(Potion::Antidote(_)) => {
            Evenement::InventaireImpossible(String::from("Tu n'as aucun état à soigner"))
        }
        Objet::Potion(_) => match heros.inventaire.utiliser_objet(index) {
            Ok(Objet::Potion(potion)) => {
                boire(heros, &potion);
                Evenement::PotionBue(nom)
            }
            Ok(Objet::Arme(_)) | Ok(Objet::Armure(_)) => Evenement::InventaireImpossible(nom),
            Err(erreur) => Evenement::InventaireImpossible(erreur),
        },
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
fn boire(heros: &mut Heros, potion: &Potion) {
    match potion.effet() {
        Effet::Soin(pv) => heros.soigner(pv),
        Effet::Bonus(caracteristique, valeur, duree) => heros.ajouter_bonus(caracteristique, valeur, duree),
        Effet::Guerison(_) => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arsenal::objets::{Arme, Emplacement};
    use crate::mode_de_jeu::parties::Personnage;

    /// La place dans le sac du premier objet qui porte ce nom.
    fn place(partie: &Partie, nom: &str) -> usize {
        let sac = &partie.heros.inventaire.sac;
        sac.iter().position(|objet| objet.nom() == nom).expect("objet absent du sac")
    }

    #[test]
    fn on_change_d_arme_et_l_ancienne_retourne_dans_le_sac() {
        let mut partie = Partie::new(Personnage::Hugo);
        let force = partie.heros.force_totale();
        let taille = partie.heros.inventaire.sac.len();

        let epee = place(&partie, "Épée");
        assert!(matches!(utiliser_objet(&mut partie, epee), Evenement::ObjetEquipe(_)));
        assert_eq!(partie.heros.force_totale(), force + 20);
        assert_eq!(partie.heros.inventaire.sac.len(), taille - 1);

        let hache = place(&partie, "Hache");
        utiliser_objet(&mut partie, hache);
        assert!(matches!(partie.heros.inventaire.arme, Some(Arme::Hache)));
        assert_eq!(partie.heros.inventaire.sac.len(), taille - 1); // l'épée est revenue

        assert!(matches!(retirer_equipement(&mut partie, &Equipement::Arme), Evenement::ObjetRetire(_)));
        assert!(partie.heros.inventaire.arme.is_none());
        assert_eq!(partie.heros.force_totale(), force);
    }

    #[test]
    fn l_armure_augmente_la_defense() {
        let mut partie = Partie::new(Personnage::Hugo);
        let defense = partie.heros.defense_totale();
        let bustier = place(&partie, "Bustier d'écuyer");
        utiliser_objet(&mut partie, bustier);
        assert_eq!(partie.heros.defense_totale(), defense + 4);
        // rien à retirer sur la tête
        let casque = Equipement::Armure(Emplacement::Casque);
        assert!(matches!(retirer_equipement(&mut partie, &casque), Evenement::InventaireImpossible(_)));
    }

    #[test]
    fn une_potion_se_boit_et_son_bonus_finit_par_passer() {
        let mut partie = Partie::new(Personnage::Hugo);
        partie.heros.competences.pv = 10.0;
        let soin = place(&partie, "Potion de soin");
        assert!(matches!(utiliser_objet(&mut partie, soin), Evenement::PotionBue(_)));
        assert_eq!(partie.heros.competences.pv, 60.0);

        let force = partie.heros.force_totale();
        let potion = place(&partie, "Potion de force");
        utiliser_objet(&mut partie, potion);
        assert_eq!(partie.heros.force_totale(), force + 30);
        partie.heros.avancer_bonus(31.0);
        assert_eq!(partie.heros.force_totale(), force);
    }
}
