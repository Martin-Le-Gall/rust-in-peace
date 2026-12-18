//! Les actions du joueur en texte, pour les envoyer par le réseau (une action par ligne).

use crate::arsenal::competences::Amelioration;
use crate::arsenal::inventaire::Equipement;
use crate::arsenal::objets::Emplacement;
use crate::mode_de_jeu::combat::Visee;
use crate::mode_de_jeu::deplacement::{Action, Direction};

pub fn action_en_texte(action: &Action) -> String {
    match action {
        Action::Bouger(direction) => format!("BOUGER {}", direction_en_texte(direction)),
        Action::Interagir => String::from("INTERAGIR"),
        Action::Frapper(visee) => format!("FRAPPER {} {}", visee.x, visee.y),
        Action::LancerSort(visee) => format!("SORT {} {}", visee.x, visee.y),
        Action::ChangerElement(sens) => format!("ELEMENT {}", sens),
        Action::UtiliserObjet(index) => format!("UTILISER {}", index),
        Action::Retirer(equipement) => format!("RETIRER {}", equipement_en_texte(equipement)),
        Action::Ameliorer(amelioration) => format!("AMELIORER {}", amelioration_en_texte(amelioration)),
        Action::Reapparaitre => String::from("REAPPARAITRE"),
        Action::Quitter => String::from("QUITTER"),
    }
}

pub fn texte_en_action(ligne: &str) -> Result<Action, String> {
    let ligne = ligne.trim();
    let mots: Vec<&str> = ligne.split(' ').collect();
    let action = match mots.as_slice() {
        ["BOUGER", mot] => texte_en_direction(mot).map(Action::Bouger),
        ["INTERAGIR"] => Some(Action::Interagir),
        ["FRAPPER", x, y] => texte_en_visee(x, y).map(Action::Frapper),
        ["SORT", x, y] => texte_en_visee(x, y).map(Action::LancerSort),
        ["ELEMENT", "1"] => Some(Action::ChangerElement(1)),
        ["ELEMENT", "-1"] => Some(Action::ChangerElement(-1)),
        ["UTILISER", index] => index.parse().ok().map(Action::UtiliserObjet),
        ["RETIRER", mot] => texte_en_equipement(mot).map(Action::Retirer),
        ["AMELIORER", mot] => texte_en_amelioration(mot).map(Action::Ameliorer),
        ["REAPPARAITRE"] => Some(Action::Reapparaitre),
        ["QUITTER"] => Some(Action::Quitter),
        _ => None,
    };
    match action {
        Some(action) => Ok(action),
        None => Err(format!("Message inconnu : « {} »", ligne)),
    }
}

/// Le point visé. `None` si ce ne sont pas de vrais nombres (« NaN » et « inf » sont refusés).
fn texte_en_visee(x: &str, y: &str) -> Option<Visee> {
    match (x.parse::<f32>(), y.parse::<f32>()) {
        (Ok(x), Ok(y)) if x.is_finite() && y.is_finite() => Some(Visee { x, y }),
        _ => None,
    }
}

fn equipement_en_texte(equipement: &Equipement) -> &'static str {
    match equipement {
        Equipement::Arme => "ARME",
        Equipement::Armure(Emplacement::Casque) => "CASQUE",
        Equipement::Armure(Emplacement::Bustier) => "BUSTIER",
        Equipement::Armure(Emplacement::Jambiere) => "JAMBIERE",
    }
}

fn texte_en_equipement(mot: &str) -> Option<Equipement> {
    match mot {
        "ARME" => Some(Equipement::Arme),
        "CASQUE" => Some(Equipement::Armure(Emplacement::Casque)),
        "BUSTIER" => Some(Equipement::Armure(Emplacement::Bustier)),
        "JAMBIERE" => Some(Equipement::Armure(Emplacement::Jambiere)),
        _ => None,
    }
}

fn amelioration_en_texte(amelioration: &Amelioration) -> &'static str {
    match amelioration {
        Amelioration::PvMax => "PV_MAX",
        Amelioration::Force => "FORCE",
        Amelioration::Defense => "DEFENSE",
        Amelioration::Vitesse => "VITESSE",
        Amelioration::Regeneration => "REGENERATION",
        Amelioration::Portee => "PORTEE",
    }
}

fn texte_en_amelioration(mot: &str) -> Option<Amelioration> {
    match mot {
        "PV_MAX" => Some(Amelioration::PvMax),
        "FORCE" => Some(Amelioration::Force),
        "DEFENSE" => Some(Amelioration::Defense),
        "VITESSE" => Some(Amelioration::Vitesse),
        "REGENERATION" => Some(Amelioration::Regeneration),
        "PORTEE" => Some(Amelioration::Portee),
        _ => None,
    }
}

fn direction_en_texte(direction: &Direction) -> &'static str {
    match direction {
        Direction::Haut => "HAUT",
        Direction::Bas => "BAS",
        Direction::Gauche => "GAUCHE",
        Direction::Droite => "DROITE",
    }
}

fn texte_en_direction(mot: &str) -> Option<Direction> {
    match mot {
        "HAUT" => Some(Direction::Haut),
        "BAS" => Some(Direction::Bas),
        "GAUCHE" => Some(Direction::Gauche),
        "DROITE" => Some(Direction::Droite),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chaque action, transformée en texte puis relue, redonne la même action.
    #[test]
    fn chaque_action_fait_l_aller_retour() {
        let textes = [
            "BOUGER HAUT", "BOUGER BAS", "BOUGER GAUCHE", "BOUGER DROITE", "INTERAGIR", "FRAPPER 12.5 8.25", "SORT 3 -1.5",
            "ELEMENT 1", "ELEMENT -1", "UTILISER 4", "RETIRER ARME", "RETIRER CASQUE", "RETIRER BUSTIER", "RETIRER JAMBIERE",
            "AMELIORER PV_MAX", "AMELIORER FORCE", "AMELIORER DEFENSE", "AMELIORER VITESSE",
            "AMELIORER REGENERATION", "AMELIORER PORTEE", "REAPPARAITRE", "QUITTER",
        ];
        for texte in textes {
            let action = texte_en_action(texte);
            assert!(action.is_ok(), "« {} » devrait être compris", texte);
            assert_eq!(action_en_texte(&action.unwrap()), texte);
        }
    }

    /// Une ligne reçue par le réseau finit par un retour à la ligne : il faut l'accepter.
    #[test]
    fn le_retour_a_la_ligne_est_ignore() {
        assert!(texte_en_action("INTERAGIR\n").is_ok());
        assert!(texte_en_action("BOUGER GAUCHE\r\n").is_ok());
    }

    /// Un message incompréhensible donne une erreur, au lieu de faire planter le jeu.
    #[test]
    fn un_message_inconnu_est_une_erreur() {
        for ligne in ["SAUTER", "BOUGER NULLE_PART", "INTERAGIR VITE", "FRAPPER NaN 2", "SORT 1", "UTILISER -3", ""] {
            assert!(texte_en_action(ligne).is_err(), "« {} » devrait être refusé", ligne);
        }
    }
}
