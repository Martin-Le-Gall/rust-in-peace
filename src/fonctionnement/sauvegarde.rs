//! Sauvegarde de la progression de chaque héros, dans un fichier texte par héros
//! (`sauvegardes/martin.txt`...), une ligne `cle=valeur` par information.
//!
//! On garde : la position, le niveau, l'xp et les stats. Pas encore l'inventaire ni la monture.

use std::fs;

use crate::mode_de_jeu::deplacement::Position;
use crate::mode_de_jeu::parties::{Lieu, Partie, Personnage};

/// Dossier des sauvegardes, à côté de là où on lance le jeu.
const DOSSIER: &str = "sauvegardes";

/// Chemin du fichier de sauvegarde d'un héros.
fn chemin(personnage: Personnage) -> String {
    format!("{}/{}.txt", DOSSIER, personnage.nom().to_lowercase())
}

/// Écrit la progression du héros de la partie dans son fichier.
pub fn enregistrer(partie: &Partie) -> Result<(), String> {
    let heros = &partie.heros;
    let c = &heros.competences;
    // dans une tour de boss, on enregistre la case devant sa porte (la salle n'est pas sur la carte du monde)
    let position = match partie.lieu() {
        Lieu::Monde => heros.position,
        Lieu::Tour(_) => partie.position_dans_le_monde(),
    };
    let texte = format!(
        "x={}\ny={}\nniveau={}\nxp={}\nxp_max={}\npv={}\npv_max={}\nforce={}\nportee={}\nregeneration={}\ndefense={}\nvitesse_attaque={}\n",
        position.x,
        position.y,
        heros.niveau,
        heros.xp,
        heros.xp_max,
        c.pv,
        c.pv_max,
        c.force,
        c.portee,
        c.regeneration,
        c.defense,
        c.vitesse_attaque,
    );
    if let Err(erreur) = fs::create_dir_all(DOSSIER) {
        return Err(format!("Impossible de créer le dossier {} : {}", DOSSIER, erreur));
    }
    match fs::write(chemin(partie.personnage), texte) {
        Ok(()) => Ok(()),
        Err(erreur) => Err(format!("Impossible d'écrire la sauvegarde : {}", erreur)),
    }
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
    let mut position = partie.heros.position;
    let heros = &mut partie.heros;
    for ligne in texte.lines() {
        let (cle, valeur) = match ligne.split_once('=') {
            Some(morceaux) => morceaux,
            None => continue, // ligne vide
        };
        match cle {
            "x" => position.x = nombre(valeur)? as i32,
            "y" => position.y = nombre(valeur)? as i32,
            "niveau" => heros.niveau = nombre(valeur)? as u32,
            "xp" => heros.xp = nombre(valeur)? as u32,
            "xp_max" => heros.xp_max = nombre(valeur)? as u32,
            "pv" => heros.competences.pv = nombre(valeur)?,
            "pv_max" => heros.competences.pv_max = nombre(valeur)?,
            "force" => heros.competences.force = nombre(valeur)? as u32,
            "portee" => heros.competences.portee = nombre(valeur)? as u32,
            "regeneration" => heros.competences.regeneration = nombre(valeur)? as u32,
            "defense" => heros.competences.defense = nombre(valeur)? as u32,
            "vitesse_attaque" => heros.competences.vitesse_attaque = nombre(valeur)? as u32,
            _ => return Err(format!("Sauvegarde abîmée : clé inconnue « {} »", cle)),
        }
    }
    // On ne reprend la position que si le héros peut y être à pied
    // (s'il était sur un dauphin en pleine mer, il repart de son point de départ).
    if place_a_pied(partie, position) {
        partie.heros.position = position;
    }
    Ok(true)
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
