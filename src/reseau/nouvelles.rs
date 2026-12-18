use crate::fonctionnement::messages::texte_evenement;
use crate::mode_de_jeu::deplacement::{Butin, Evenement};
use crate::mode_de_jeu::parties::Partie;
use crate::reseau::etat::{coup_en_texte, nombre, position, texte_en_coup};

pub enum Nouvelle {
    Evenement(Evenement),
    Texte(String),
}

/// Les deux joueurs doivent-ils voir cet événement, peu importe à qui il arrive ?
pub fn visible_par_tous(evenement: &Evenement) -> bool {
    matches!(evenement, Evenement::Touche(..) | Evenement::EnnemiFrappe(..))
}

/// Un événement en une ligne (`None` s'il n'y a rien à montrer).
pub fn evenement_en_texte(evenement: &Evenement, partie: &Partie) -> Option<String> {
    match evenement {
        Evenement::Touche(_, perte, p) => Some(format!("TOUCHE;{};{};{}", perte, p.x, p.y)),
        Evenement::HerosBlesse(_, perte) => Some(format!("BLESSE;{}", perte)),
        Evenement::EnnemiFrappe(de, sur, coup) => Some(format!("FRAPPE;{};{};{};{};{}", de.x, de.y, sur.x, sur.y, coup_en_texte(*coup))),
        Evenement::Vaincu(nom, xp, niveaux, butin) => Some(format!("VAINCU;{};{};{};{}", nom, xp, niveaux, butin_en_texte(butin))),
        Evenement::HerosMort => Some(String::from("MORT")),
        Evenement::Reapparition => Some(String::from("REAPPARITION")),
        Evenement::ElementChoisi => Some(String::from("ELEMENT")),
        autre => {
            let texte = texte_evenement(autre, partie);
            if texte.is_empty() { None } else { Some(format!("TEXTE;{}", texte)) }
        }
    }
}

/// Relit une ligne écrite par `evenement_en_texte`.
pub fn texte_en_nouvelle(ligne: &str) -> Result<Nouvelle, String> {
    if let Some(("TEXTE", texte)) = ligne.split_once(';') {
        return Ok(Nouvelle::Texte(texte.to_string()));
    }
    let mots: Vec<&str> = ligne.split(';').collect();
    let evenement = match mots.as_slice() {
        ["TOUCHE", perte, x, y] => Evenement::Touche(String::new(), nombre(perte)?, position(x, y)?),
        ["BLESSE", perte] => Evenement::HerosBlesse(String::new(), nombre(perte)?),
        ["FRAPPE", x, y, cible_x, cible_y, coup] => Evenement::EnnemiFrappe(position(x, y)?, position(cible_x, cible_y)?, texte_en_coup(coup)?),
        ["VAINCU", nom, xp, niveaux, butin @ ..] => Evenement::Vaincu(nom.to_string(), nombre(xp)?, nombre(niveaux)?, texte_en_butin(butin)?),
        ["MORT"] => Evenement::HerosMort,
        ["REAPPARITION"] => Evenement::Reapparition,
        ["ELEMENT"] => Evenement::ElementChoisi,
        _ => return Err(format!("Nouvelle inconnue : « {} »", ligne)),
    };
    Ok(Nouvelle::Evenement(evenement))
}

/// Le butin d'un ennemi vaincu, à la fin de la ligne `VAINCU`.
fn butin_en_texte(butin: &Butin) -> String {
    match butin {
        Butin::Rien => String::from("RIEN"),
        Butin::Gagne(objet) => format!("GAGNE;{}", objet),
        Butin::SacPlein(objet) => format!("SAC_PLEIN;{}", objet),
    }
}

/// Relit un butin écrit par `butin_en_texte`.
fn texte_en_butin(mots: &[&str]) -> Result<Butin, String> {
    match mots {
        ["RIEN"] => Ok(Butin::Rien),
        ["GAGNE", objet] => Ok(Butin::Gagne(objet.to_string())),
        ["SAC_PLEIN", objet] => Ok(Butin::SacPlein(objet.to_string())),
        _ => Err(format!("Butin inconnu : « {} »", mots.join(";"))),
    }
}
