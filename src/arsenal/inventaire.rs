use crate::arsenal::objets::{Arme, Armure, Emplacement, Objet};

pub enum Equipement {
    Arme,
    Armure(Emplacement),
}

pub const TAILLE_MAX_SAC: usize = 20;

pub struct Inventaire {
    pub sac: Vec<Objet>,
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

    /// Retire l'objet à la position `index` du sac et le renvoie.
    pub fn retirer(&mut self, index: usize) -> Result<Objet, String> {
        if index >= self.sac.len() {
            return Err("L'objet n'existe pas dans le sac".to_string());
        }
        Ok(self.sac.remove(index))
    }

    /// Équipe l'arme ou la pièce d'armure à la position `index` du sac.
    pub fn equiper(&mut self, index: usize) -> Result<(), String> {
        match self.retirer(index)? {
            Objet::Arme(arme) => {
                if let Some(ancienne) = self.arme.take() {
                    self.sac.push(Objet::Arme(ancienne));
                }
                self.arme = Some(arme);
            }
            Objet::Armure(armure) => {
                let emplacement = match armure.emplacement {
                    Emplacement::Casque => &mut self.casque,
                    Emplacement::Bustier => &mut self.bustier,
                    Emplacement::Jambiere => &mut self.jambiere,
                };
                if let Some(ancienne) = emplacement.take() {
                    self.sac.push(Objet::Armure(ancienne));
                }
                *emplacement = Some(armure);
            }
            Objet::Potion(potion) => {
                self.sac.insert(index, Objet::Potion(potion));
                return Err("Une potion ne s'équipe pas".to_string());
            }
        }
        Ok(())
    }

    /// Retire l'arme ou la pièce d'armure portée à cette place et la range dans le sac.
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
}
