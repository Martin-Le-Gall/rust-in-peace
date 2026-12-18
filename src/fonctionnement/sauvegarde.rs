//! Sauvegarde de la progression de chaque héros, dans un fichier texte par héros
//! (`sauvegardes/martin.txt`...), une ligne `cle=valeur` par information.
//!
//! On garde : la position, le niveau, l'xp, les points de compétence, les stats
//! et l'inventaire (sac et équipement). Pas encore la monture.
//! La position enregistrée devient le point de réapparition du héros.

use std::fs;

use crate::arsenal::elements::Element;
use crate::arsenal::inventaire::Inventaire;
use crate::arsenal::objets::{Arme, Armure, Emplacement, Objet, Potion, TypeArmure};
use crate::mode_de_jeu::deplacement::Position;
use crate::mode_de_jeu::parties::{Lieu, Partie, Personnage};
use crate::personnages::heros::Heros;

/// Dossier des sauvegardes, à côté de là où on lance le jeu.
const DOSSIER: &str = "sauvegardes";

/// Chemin du fichier de sauvegarde d'un héros.
fn chemin(personnage: Personnage) -> String {
    format!("{}/{}.txt", DOSSIER, personnage.nom().to_lowercase())
}

/// Écrit la progression du héros de la partie dans son fichier.
/// La position enregistrée devient son point de réapparition.
///
/// Un héros mort est enregistré comme s'il avait déjà réapparu : à son point
/// de réapparition, avec tous ses PV (mais avec son inventaire du moment).
pub fn enregistrer(partie: &mut Partie) -> Result<(), String> {
    let mort = partie.heros_est_mort();
    // dans une tour de boss ou dans l'arène, on enregistre la case devant sa porte (la salle n'est pas sur la carte du monde)
    let position = match (mort, partie.lieu()) {
        (true, _) => partie.point_de_reapparition,
        (false, Lieu::Monde) => partie.heros.position,
        (false, Lieu::Tour(_) | Lieu::Arene) => partie.position_dans_le_monde(),
    };
    let pv = if mort { partie.heros.competences.pv_max } else { partie.heros.competences.pv };
    let texte = texte_heros(&partie.heros, position, pv);
    if let Err(erreur) = fs::create_dir_all(DOSSIER) {
        return Err(format!("Impossible de créer le dossier {} : {}", DOSSIER, erreur));
    }
    match fs::write(chemin(partie.personnage), texte) {
        Ok(()) => {
            partie.point_de_reapparition = position;
            Ok(())
        }
        Err(erreur) => Err(format!("Impossible d'écrire la sauvegarde : {}", erreur)),
    }
}

/// La progression d'un héros en lignes `cle=valeur`, avec cette position et ces PV.
/// (Sert aussi à envoyer un héros à l'autre joueur, voir `reseau/etat.rs`.)
pub fn texte_heros(heros: &Heros, position: Position, pv: f32) -> String {
    let c = &heros.competences;
    let mut texte = format!(
        "x={}\ny={}\nniveau={}\nxp={}\nxp_max={}\npoints={}\npv={}\npv_max={}\nforce={}\nportee={}\nregeneration={}\ndefense={}\nvitesse_attaque={}\n",
        position.x,
        position.y,
        heros.niveau,
        heros.xp,
        heros.xp_max,
        heros.points_competence,
        pv,
        c.pv_max,
        c.force,
        c.portee,
        c.regeneration,
        c.defense,
        c.vitesse_attaque,
    );
    texte += &texte_inventaire(&heros.inventaire);
    texte
}

/// L'inventaire en lignes `cle=valeur` : un repère `inventaire`, l'équipement porté,
/// puis une ligne `sac` par objet.
fn texte_inventaire(inventaire: &Inventaire) -> String {
    let mut texte = String::from("inventaire=oui\n");
    if let Some(arme) = &inventaire.arme {
        texte += &format!("arme={}\n", texte_arme(arme));
    }
    for (cle, piece) in [
        ("casque", &inventaire.casque),
        ("bustier", &inventaire.bustier),
        ("jambiere", &inventaire.jambiere),
    ] {
        if let Some(armure) = piece {
            texte += &format!("{}={}\n", cle, texte_type_armure(&armure.type_armure));
        }
    }
    for objet in &inventaire.sac {
        texte += &format!("sac={}\n", texte_objet(objet));
    }
    texte
}

/// Reprend la progression enregistrée du héros de la partie.
///
/// Renvoie `Ok(false)` s'il n'y a pas encore de sauvegarde (nouvelle partie),
/// et une erreur si le fichier existe mais est abîmé.
pub fn charger(partie: &mut Partie) -> Result<bool, String> {
    let texte = match fs::read_to_string(chemin(partie.personnage)) {
        Ok(texte) => texte,
        Err(_) => return Ok(false),
    };
    let depart = partie.heros.position;
    let resultat = lire_heros(&texte, &mut partie.heros);
    // On ne reprend la position que si le héros peut y être à pied
    // (s'il était sur un dauphin en pleine mer, il repart de son point de départ).
    let position = partie.heros.position;
    partie.heros.position = depart;
    resultat?;
    if place_a_pied(partie, position) {
        partie.heros.position = position;
    }
    partie.point_de_reapparition = partie.heros.position;
    Ok(true)
}

/// Relit un héros écrit par `texte_heros`.
pub fn lire_heros(texte: &str, heros: &mut Heros) -> Result<(), String> {
    for ligne in texte.lines() {
        let (cle, valeur) = match ligne.split_once('=') {
            Some(morceaux) => morceaux,
            None => continue, // ligne vide
        };
        match cle {
            "x" => heros.position.x = nombre(valeur)? as i32,
            "y" => heros.position.y = nombre(valeur)? as i32,
            "niveau" => heros.niveau = nombre(valeur)? as u32,
            "xp" => heros.xp = nombre(valeur)? as u32,
            "xp_max" => heros.xp_max = nombre(valeur)? as u32,
            "points" => heros.points_competence = nombre(valeur)? as u32,
            "pv" => heros.competences.pv = nombre(valeur)?,
            "pv_max" => heros.competences.pv_max = nombre(valeur)?,
            "force" => heros.competences.force = nombre(valeur)? as u32,
            "portee" => heros.competences.portee = nombre(valeur)? as u32,
            "regeneration" => heros.competences.regeneration = nombre(valeur)? as u32,
            "defense" => heros.competences.defense = nombre(valeur)? as u32,
            "vitesse_attaque" => heros.competences.vitesse_attaque = nombre(valeur)? as u32,
            // l'inventaire enregistré remplace le sac de départ
            "inventaire" => heros.inventaire = Inventaire::new(),
            "arme" => heros.inventaire.arme = Some(lire_arme(valeur)?),
            "casque" => heros.inventaire.casque = Some(lire_armure(valeur, Emplacement::Casque)?),
            "bustier" => heros.inventaire.bustier = Some(lire_armure(valeur, Emplacement::Bustier)?),
            "jambiere" => heros.inventaire.jambiere = Some(lire_armure(valeur, Emplacement::Jambiere)?),
            "sac" => heros.inventaire.sac.push(lire_objet(valeur)?),
            _ => return Err(format!("Sauvegarde abîmée : clé inconnue « {} »", cle)),
        }
    }
    Ok(())
}

/// Le niveau enregistré d'un héros, ou `None` s'il n'a pas encore de sauvegarde.
pub fn niveau_enregistre(personnage: Personnage) -> Option<u32> {
    let texte = match fs::read_to_string(chemin(personnage)) {
        Ok(texte) => texte,
        Err(_) => return None,
    };
    for ligne in texte.lines() {
        if let Some(("niveau", valeur)) = ligne.split_once('=') {
            return valeur.trim().parse::<u32>().ok();
        }
    }
    None
}

/// Un objet du sac en texte : `potion:soin`, `potion:antidote:feu`, `arme:epee`, `armure:ecuyer:casque`.
fn texte_objet(objet: &Objet) -> String {
    match objet {
        Objet::Potion(Potion::Soin) => String::from("potion:soin"),
        Objet::Potion(Potion::Force) => String::from("potion:force"),
        Objet::Potion(Potion::Defense) => String::from("potion:defense"),
        Objet::Potion(Potion::Vitesse) => String::from("potion:vitesse"),
        Objet::Potion(Potion::Antidote(element)) => format!("potion:antidote:{}", texte_element(element)),
        Objet::Arme(arme) => format!("arme:{}", texte_arme(arme)),
        Objet::Armure(armure) => {
            let emplacement = match armure.emplacement {
                Emplacement::Casque => "casque",
                Emplacement::Bustier => "bustier",
                Emplacement::Jambiere => "jambiere",
            };
            format!("armure:{}:{}", texte_type_armure(&armure.type_armure), emplacement)
        }
    }
}

/// Relit un objet écrit par `texte_objet`.
fn lire_objet(valeur: &str) -> Result<Objet, String> {
    let morceaux: Vec<&str> = valeur.trim().split(':').collect();
    match morceaux.as_slice() {
        ["potion", "soin"] => Ok(Objet::Potion(Potion::Soin)),
        ["potion", "force"] => Ok(Objet::Potion(Potion::Force)),
        ["potion", "defense"] => Ok(Objet::Potion(Potion::Defense)),
        ["potion", "vitesse"] => Ok(Objet::Potion(Potion::Vitesse)),
        ["potion", "antidote", element] => Ok(Objet::Potion(Potion::Antidote(lire_element(element)?))),
        ["arme", arme] => Ok(Objet::Arme(lire_arme(arme)?)),
        ["armure", type_armure, "casque"] => Ok(Objet::Armure(lire_armure(type_armure, Emplacement::Casque)?)),
        ["armure", type_armure, "bustier"] => Ok(Objet::Armure(lire_armure(type_armure, Emplacement::Bustier)?)),
        ["armure", type_armure, "jambiere"] => Ok(Objet::Armure(lire_armure(type_armure, Emplacement::Jambiere)?)),
        _ => Err(objet_inconnu(valeur)),
    }
}

fn texte_arme(arme: &Arme) -> &'static str {
    match arme {
        Arme::Epee => "epee",
        Arme::Hache => "hache",
        Arme::Lance => "lance",
    }
}

fn lire_arme(valeur: &str) -> Result<Arme, String> {
    match valeur.trim() {
        "epee" => Ok(Arme::Epee),
        "hache" => Ok(Arme::Hache),
        "lance" => Ok(Arme::Lance),
        _ => Err(objet_inconnu(valeur)),
    }
}

fn texte_type_armure(type_armure: &TypeArmure) -> &'static str {
    match type_armure {
        TypeArmure::Ecuyer => "ecuyer",
        TypeArmure::Chevalier => "chevalier",
        TypeArmure::Royale => "royale",
    }
}

fn lire_armure(valeur: &str, emplacement: Emplacement) -> Result<Armure, String> {
    let type_armure = match valeur.trim() {
        "ecuyer" => TypeArmure::Ecuyer,
        "chevalier" => TypeArmure::Chevalier,
        "royale" => TypeArmure::Royale,
        _ => return Err(objet_inconnu(valeur)),
    };
    Ok(Armure { type_armure, emplacement })
}

pub fn texte_element(element: &Element) -> &'static str {
    match element {
        Element::Feu => "feu",
        Element::Eau => "eau",
        Element::Terre => "terre",
        Element::Glace => "glace",
    }
}

pub fn lire_element(valeur: &str) -> Result<Element, String> {
    match valeur {
        "feu" => Ok(Element::Feu),
        "eau" => Ok(Element::Eau),
        "terre" => Ok(Element::Terre),
        "glace" => Ok(Element::Glace),
        _ => Err(objet_inconnu(valeur)),
    }
}

fn objet_inconnu(valeur: &str) -> String {
    format!("Sauvegarde abîmée : objet inconnu « {} »", valeur.trim())
}

/// Lit un nombre dans le fichier.
fn nombre(valeur: &str) -> Result<f32, String> {
    match valeur.trim().parse::<f32>() {
        Ok(n) => Ok(n),
        Err(_) => Err(format!("Sauvegarde abîmée : « {} » n'est pas un nombre", valeur)),
    }
}

/// La case existe, on y marche, et personne n'y est.
fn place_a_pied(partie: &Partie, position: Position) -> bool {
    let praticable = match partie.carte.case(position) {
        Some(case) => case.est_praticable(),
        None => false,
    };
    praticable
        && partie.monstre_en(position).is_none()
        && partie.animal_en(position).is_none()
        && partie.pnj_en(position).is_none()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_objet_se_relit_tel_quel() {
        let mut objets = vec![
            Objet::Potion(Potion::Soin),
            Objet::Potion(Potion::Force),
            Objet::Potion(Potion::Defense),
            Objet::Potion(Potion::Vitesse),
            Objet::Arme(Arme::Epee),
            Objet::Arme(Arme::Hache),
            Objet::Arme(Arme::Lance),
        ];
        for element in [Element::Feu, Element::Eau, Element::Terre, Element::Glace] {
            objets.push(Objet::Potion(Potion::Antidote(element)));
        }
        for type_armure in [TypeArmure::Ecuyer, TypeArmure::Chevalier, TypeArmure::Royale] {
            for emplacement in [Emplacement::Casque, Emplacement::Bustier, Emplacement::Jambiere] {
                let type_armure = match type_armure {
                    TypeArmure::Ecuyer => TypeArmure::Ecuyer,
                    TypeArmure::Chevalier => TypeArmure::Chevalier,
                    TypeArmure::Royale => TypeArmure::Royale,
                };
                objets.push(Objet::Armure(Armure { type_armure, emplacement }));
            }
        }
        for objet in &objets {
            let texte = texte_objet(objet);
            match lire_objet(&texte) {
                Ok(relu) => assert_eq!(relu.nom(), objet.nom(), "{}", texte),
                Err(erreur) => panic!("{}", erreur),
            }
        }
        assert!(lire_objet("potion:bizarre").is_err());
    }

    #[test]
    fn l_inventaire_ecrit_son_equipement_et_son_sac() {
        let mut inventaire = Inventaire::new();
        inventaire.arme = Some(Arme::Lance);
        inventaire.bustier = Some(Armure { type_armure: TypeArmure::Royale, emplacement: Emplacement::Bustier });
        inventaire.sac.push(Objet::Potion(Potion::Soin));
        let texte = texte_inventaire(&inventaire);
        assert_eq!(texte, "inventaire=oui\narme=lance\nbustier=royale\nsac=potion:soin\n");
    }
}
