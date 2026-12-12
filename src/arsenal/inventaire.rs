use crate::arsenal::objets::{Arme, Armure, Emplacement, Objet};

const TAILLE_MAX_SAC: usize = 20;

pub struct Inventaire {
    pub sac: Vec<Objet>,
    pub casque: Option<Armure>,
    pub bustier: Option<Armure>,
    pub jambiere: Option<Armure>,
    pub arme: Option<Arme>,
}

impl Inventaire {
    pub fn new() -> Self {
        Self {
            sac: Vec::new(),
            casque: None,
            bustier: None,
            jambiere: None,
            arme: None,
        }
    }

    pub fn ajouter(&mut self, objet: Objet) -> Result<(), String> {
        if self.sac.len() >= TAILLE_MAX_SAC {
            return Err("Le sac est plein".to_string());
        }
        self.sac.push(objet);
        Ok(())
    }

    pub fn retirer(&mut self, index: usize) -> Result<Objet, String> {
        if index >= self.sac.len() {
            return Err("L'objet n'existe pas dans le sac".to_string());
        }
        Ok(self.sac.remove(index))
    }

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

}