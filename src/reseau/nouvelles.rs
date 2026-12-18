//! Ce qui arrive pendant la partie, envoyé par l'hôte à l'invité : des effets à animer
//! (dégâts, coups, mort...) et des textes pour la boîte de dialogue.

use crate::fonctionnement::messages::texte_evenement;
use crate::mode_de_jeu::deplacement::Evenement;
use crate::mode_de_jeu::parties::Partie;
use crate::reseau::etat::{coup_en_texte, nombre, position, texte_en_coup};

/// Une nouvelle reçue par l'invité.
pub enum Nouvelle {
    /// À montrer comme en solo (avec son animation).
    Evenement(Evenement),
    /// Une phrase toute prête.
    Texte(String),
}

/// Les deux joueurs doivent-ils voir cet événement, peu importe à qui il arrive ?
pub fn visible_par_tous(evenement: &Evenement) -> bool {
    matches!(evenement, Evenement::Touche(..) | Evenement::EnnemiFrappe(..))
}

/// Un événement en une ligne (`None` s'il n'y a rien à montrer).
/// Les textes sont écrits du point de vue du héros de `partie`.
pub fn evenement_en_texte(evenement: &Evenement, partie: &Partie) -> Option<String> {
    // seuls les événements animés ont leur mot à eux ; tous les autres deviennent un texte
    match evenement {
        Evenement::Touche(_, perte, p) => Some(format!("TOUCHE;{};{};{}", perte, p.x, p.y)),
        Evenement::HerosBlesse(_, perte) => Some(format!("BLESSE;{}", perte)),
        Evenement::EnnemiFrappe(de, sur, coup) => Some(format!("FRAPPE;{};{};{};{};{}", de.x, de.y, sur.x, sur.y, coup_en_texte(*coup))),
        Evenement::Vaincu(nom, xp, niveaux) => Some(format!("VAINCU;{};{};{}", nom, xp, niveaux)),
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
        ["VAINCU", nom, xp, niveaux] => Evenement::Vaincu(nom.to_string(), nombre(xp)?, nombre(niveaux)?),
        ["MORT"] => Evenement::HerosMort,
        ["REAPPARITION"] => Evenement::Reapparition,
        ["ELEMENT"] => Evenement::ElementChoisi,
        _ => return Err(format!("Nouvelle inconnue : « {} »", ligne)),
    };
    Ok(Nouvelle::Evenement(evenement))
}
