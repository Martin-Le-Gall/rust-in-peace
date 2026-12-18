use crate::mode_de_jeu::deplacement::{Action, Direction};

pub fn action_en_texte(action: &Action) -> String {
    match action {
        Action::Bouger(direction) => format!("BOUGER {}", direction_en_texte(direction)),
        Action::Monter => String::from("MONTER"),
        Action::Descendre => String::from("DESCENDRE"),
        Action::Quitter => String::from("QUITTER"),
    }
}

pub fn texte_en_action(ligne: &str) -> Result<Action, String> {
    let ligne = ligne.trim();
    match ligne.split_once(' ') {
        Some(("BOUGER", mot)) => match texte_en_direction(mot) {
            Some(direction) => Ok(Action::Bouger(direction)),
            None => Err(format!("Direction inconnue : « {} »", mot)),
        },
        Some(_) => Err(format!("Message inconnu : « {} »", ligne)),
        None => match ligne {
            "MONTER" => Ok(Action::Monter),
            "DESCENDRE" => Ok(Action::Descendre),
            "QUITTER" => Ok(Action::Quitter),
            _ => Err(format!("Message inconnu : « {} »", ligne)),
        },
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
        let textes = ["BOUGER HAUT", "BOUGER BAS", "BOUGER GAUCHE", "BOUGER DROITE", "MONTER", "DESCENDRE", "QUITTER"];
        for texte in textes {
            let action = texte_en_action(texte);
            assert!(action.is_ok(), "« {} » devrait être compris", texte);
            assert_eq!(action_en_texte(&action.unwrap()), texte);
        }
    }

    /// Une ligne reçue par le réseau finit par un retour à la ligne : il faut l'accepter.
    #[test]
    fn le_retour_a_la_ligne_est_ignore() {
        assert!(texte_en_action("MONTER\n").is_ok());
        assert!(texte_en_action("BOUGER GAUCHE\r\n").is_ok());
    }

    /// Un message incompréhensible donne une erreur, au lieu de faire planter le jeu.
    #[test]
    fn un_message_inconnu_est_une_erreur() {
        for ligne in ["SAUTER", "BOUGER NULLE_PART", "MONTER VITE", ""] {
            assert!(texte_en_action(ligne).is_err(), "« {} » devrait être refusé", ligne);
        }
    }
}
