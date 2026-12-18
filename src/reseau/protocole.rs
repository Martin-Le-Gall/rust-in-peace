use crate::arsenal::competences::Amelioration;
use crate::arsenal::inventaire::Equipement;
use crate::arsenal::objets::Emplacement;
use crate::mode_de_jeu::combat::Visee;
use crate::mode_de_jeu::deplacement::{Action, Direction};
use crate::reseau::etat::nombre;

/// Le texte qui représente : action du joueur.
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

/// Relit le texte qui représente : action du joueur.
pub fn texte_en_action(ligne: &str) -> Result<Action, String> {
    let ligne = ligne.trim();
    let mots: Vec<&str> = ligne.split(' ').collect();
    let action = match mots.as_slice() {
        ["BOUGER", mot] => Action::Bouger(texte_en_direction(mot)?),
        ["INTERAGIR"] => Action::Interagir,
        ["FRAPPER", x, y] => Action::Frapper(texte_en_visee(x, y)?),
        ["SORT", x, y] => Action::LancerSort(texte_en_visee(x, y)?),
        ["ELEMENT", "1"] => Action::ChangerElement(1),
        ["ELEMENT", "-1"] => Action::ChangerElement(-1),
        ["UTILISER", index] => Action::UtiliserObjet(nombre(index)?),
        ["RETIRER", mot] => Action::Retirer(texte_en_equipement(mot)?),
        ["AMELIORER", mot] => Action::Ameliorer(texte_en_amelioration(mot)?),
        ["REAPPARAITRE"] => Action::Reapparaitre,
        ["QUITTER"] => Action::Quitter,
        _ => return Err(message_inconnu(ligne)),
    };
    Ok(action)
}

/// L'erreur pour un mot que le jeu ne connaît pas.
fn message_inconnu(mot: &str) -> String {
    format!("Message inconnu : « {} »", mot)
}

/// Le point visé.
fn texte_en_visee(x: &str, y: &str) -> Result<Visee, String> {
    match (x.parse::<f32>(), y.parse::<f32>()) {
        (Ok(x), Ok(y)) if x.is_finite() && y.is_finite() => Ok(Visee { x, y }),
        _ => Err(message_inconnu(&format!("{} {}", x, y))),
    }
}

/// Le texte qui représente : équipement.
fn equipement_en_texte(equipement: &Equipement) -> &'static str {
    match equipement {
        Equipement::Arme => "ARME",
        Equipement::Armure(Emplacement::Casque) => "CASQUE",
        Equipement::Armure(Emplacement::Bustier) => "BUSTIER",
        Equipement::Armure(Emplacement::Jambiere) => "JAMBIERE",
    }
}

/// Relit le texte qui représente : équipement.
fn texte_en_equipement(mot: &str) -> Result<Equipement, String> {
    match mot {
        "ARME" => Ok(Equipement::Arme),
        "CASQUE" => Ok(Equipement::Armure(Emplacement::Casque)),
        "BUSTIER" => Ok(Equipement::Armure(Emplacement::Bustier)),
        "JAMBIERE" => Ok(Equipement::Armure(Emplacement::Jambiere)),
        _ => Err(message_inconnu(mot)),
    }
}

/// Le texte qui représente : amélioration.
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

/// Relit le texte qui représente : amélioration.
fn texte_en_amelioration(mot: &str) -> Result<Amelioration, String> {
    match mot {
        "PV_MAX" => Ok(Amelioration::PvMax),
        "FORCE" => Ok(Amelioration::Force),
        "DEFENSE" => Ok(Amelioration::Defense),
        "VITESSE" => Ok(Amelioration::Vitesse),
        "REGENERATION" => Ok(Amelioration::Regeneration),
        "PORTEE" => Ok(Amelioration::Portee),
        _ => Err(message_inconnu(mot)),
    }
}

/// Le texte qui représente : direction.
fn direction_en_texte(direction: &Direction) -> &'static str {
    match direction {
        Direction::Haut => "HAUT",
        Direction::Bas => "BAS",
        Direction::Gauche => "GAUCHE",
        Direction::Droite => "DROITE",
    }
}

/// Relit le texte qui représente : direction.
fn texte_en_direction(mot: &str) -> Result<Direction, String> {
    match mot {
        "HAUT" => Ok(Direction::Haut),
        "BAS" => Ok(Direction::Bas),
        "GAUCHE" => Ok(Direction::Gauche),
        "DROITE" => Ok(Direction::Droite),
        _ => Err(message_inconnu(mot)),
    }
}
