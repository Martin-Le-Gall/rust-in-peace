//! Inventaire du héros : le sac et l'équipement porté.

use crate::arsenal::objets::{Arme, Armure, Emplacement, Objet};

/// Une place de l'équipement porté : l'arme, ou une pièce d'armure.
pub enum Equipement {
    Arme,
    Armure(Emplacement),
}

/// Nombre maximum d'objets dans le sac.
pub const TAILLE_MAX_SAC: usize = 20;

/// Le sac du héros et l'équipement qu'il porte.
pub struct Inventaire {
    /// Objets transportés.
    pub sac: Vec<Objet>,
    /// Équipement porté : `None` si l'emplacement est vide.
    pub casque: Option<Armure>,
    pub bustier: Option<Armure>,
    pub jambiere: Option<Armure>,
    pub arme: Option<Arme>,
}

impl Inventaire {
    /// Crée un inventaire vide.
    pub fn new() -> Self {
        Self {
            sac: Vec::new(),
            casque: None,
            bustier: None,
            jambiere: None,
            arme: None,
        }
    }

    /// Ajoute un objet dans le sac.
    ///
    /// Renvoie une erreur si le sac est plein.
    pub fn ajouter(&mut self, objet: Objet) -> Result<(), String> {
        if self.sac.len() >= TAILLE_MAX_SAC {
            return Err("Le sac est plein".to_string());
        }
        self.sac.push(objet);
        Ok(())
    }

    /// Retire l'objet à la position `index` du sac et le renvoie.
    ///
    /// Renvoie une erreur si cette position n'existe pas.
    pub fn retirer(&mut self, index: usize) -> Result<Objet, String> {
        if index >= self.sac.len() {
            return Err("L'objet n'existe pas dans le sac".to_string());
        }
        Ok(self.sac.remove(index))
    }

    /// Équipe l'arme ou la pièce d'armure à la position `index` du sac.
    ///
    /// L'équipement remplacé retourne dans le sac.
    /// Renvoie une erreur si l'objet n'existe pas ou ne s'équipe pas.
    pub fn equiper(&mut self, index: usize) -> Result<(), String> {
        if index >= self.sac.len() {
            return Err("L'objet n'existe pas dans le sac".to_string());
        }
        match &self.sac[index] {
            Objet::Potion(_) => return Err("Une potion ne s'équipe pas".to_string()),
            _ => {}
        }

        let objet = self.retirer(index)?;

        match objet {
            Objet::Arme(arme) => {
                match self.arme.replace(arme) {
                    Some(ancienne) => self.sac.push(Objet::Arme(ancienne)),
                    None => {}
                };
            }
            Objet::Armure(armure) => {
                let emplacement = match armure.emplacement {
                    Emplacement::Casque => &mut self.casque,
                    Emplacement::Bustier => &mut self.bustier,
                    Emplacement::Jambiere => &mut self.jambiere,
                };
                match emplacement.replace(armure) {
                    Some(ancienne) => self.sac.push(Objet::Armure(ancienne)),
                    None => {}
                };
            }
            Objet::Potion(_) => {}
        }
        Ok(())
    }

    /// Retire l'arme ou la pièce d'armure portée à cette place et la range dans le sac.
    ///
    /// Renvoie son nom, ou une erreur si la place est vide ou le sac plein.
    pub fn retirer_equipement(&mut self, equipement: &Equipement) -> Result<String, String> {
        if self.sac.len() >= TAILLE_MAX_SAC {
            return Err("Le sac est plein".to_string());
        }
        let objet = match equipement {
            Equipement::Arme => self.arme.take().map(Objet::Arme),
            Equipement::Armure(Emplacement::Casque) => self.casque.take().map(Objet::Armure),
            Equipement::Armure(Emplacement::Bustier) => self.bustier.take().map(Objet::Armure),
            Equipement::Armure(Emplacement::Jambiere) => self.jambiere.take().map(Objet::Armure),
        };
        match objet {
            Some(objet) => {
                let nom = objet.nom();
                self.sac.push(objet);
                Ok(nom)
            }
            None => Err("Rien n'est porté à cette place".to_string()),
        }
    }

    /// Retire du sac l'objet utilisable (potion) à la position `index` et le renvoie.
    ///
    /// L'effet est appliqué par celui qui appelle la méthode.
    /// Renvoie une erreur si l'objet n'existe pas ou ne s'utilise pas.
    pub fn utiliser_objet(&mut self, index: usize) -> Result<Objet, String> {
        if index >= self.sac.len() {
            return Err("L'objet n'existe pas dans le sac".to_string());
        }
        match &self.sac[index] {
            Objet::Potion(_) => {}
            Objet::Arme(_) => return Err("Une arme ne s'utilise pas".to_string()),
            Objet::Armure(_) => return Err("Une armure ne s'utilise pas".to_string()),
        }
        self.retirer(index)
    }
}
