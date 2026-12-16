//! Le héros : ses stats, son niveau, son inventaire et sa monture.

use crate::arsenal::competences::Competences;
use crate::arsenal::elements::Element;
use crate::arsenal::inventaire::Inventaire;
use crate::mode_de_jeu::deplacement::Position;
use crate::personnages::animaux::Animal;
use crate::personnages::monstre::Monstre;

/// Xp à atteindre pour passer du niveau 1 au niveau 2.
const XP_MAX_DEPART: u32 = 100;

/// Ce sur quoi le héros peut être monté.
pub enum Monture {
    Animal(Animal),
    /// Un bug (volontaire) : Monter oublie de vérifier que la cible est un animal.
    Mathis(Monstre),
}

/// Le personnage du joueur.
pub struct Heros {
    pub nom: String,
    pub position: Position,
    pub niveau: u32,
    /// Xp gagnée depuis le dernier niveau.
    pub xp: u32,
    /// Xp à atteindre pour passer au niveau suivant.
    pub xp_max: u32,
    /// PV maximum : un soin ne peut pas dépasser cette valeur.
    pub pv_max: f32,
    /// Stats de base, sans les bonus de l'équipement.
    pub competences: Competences,
    pub inventaire: Inventaire,
    /// Monture du héros : `None` s'il est à pied.
    pub monture: Option<Monture>,
}

impl Heros {
    /// Crée un héros de niveau 1, avec les stats de départ et un inventaire vide.
    pub fn new(nom: &str, element: Element, position: Position) -> Self {
        Self {
            nom: nom.to_string(),
            position,
            niveau: 1,
            xp: 0,
            xp_max: XP_MAX_DEPART,
            pv_max: 100.0,
            competences: Competences {
                pv: 100.0,
                force: 50,
                portee: 1,
                regeneration: 1,
                defense: 5,
                vitesse_attaque: 50,
                element,
            },
            inventaire: Inventaire::new(),
            monture: None,
        }
    }

    /// Ajoute de l'xp au héros et le fait monter de niveau autant de fois que nécessaire.
    ///
    /// Renvoie le nombre de niveaux gagnés.
    pub fn gagner_xp(&mut self, xp: u32) -> u32 {
        self.xp += xp;
        let mut niveaux = 0;
        while self.xp >= self.xp_max {
            self.xp -= self.xp_max;
            self.monter_niveau();
            niveaux += 1;
        }
        niveaux
    }

    /// Passe au niveau suivant : les stats augmentent (dans leurs limites),
    /// les PV remontent au maximum et le prochain niveau demande 50 % d'xp en plus.
    fn monter_niveau(&mut self) {
        self.niveau += 1;
        self.xp_max = self.xp_max * 3 / 2;
        self.pv_max += 20.0;
        self.competences.pv = self.pv_max;
        self.competences.force = (self.competences.force + 10).min(200);
        self.competences.defense = (self.competences.defense + 2).min(50);
        self.competences.vitesse_attaque = (self.competences.vitesse_attaque + 5).min(200);
        self.competences.regeneration = (self.competences.regeneration + 1).min(10);
    }

    /// Rend des PV au héros, sans dépasser ses PV maximum.
    pub fn soigner(&mut self, pv: f32) {
        self.competences.pv = (self.competences.pv + pv).min(self.pv_max);
    }

    /// Force avec le bonus de l'arme équipée.
    pub fn force_totale(&self) -> u32 {
        match &self.inventaire.arme {
            Some(arme) => self.competences.force + arme.bonus_force(),
            None => self.competences.force,
        }
    }

    /// Portée avec le bonus de l'arme équipée.
    pub fn portee_totale(&self) -> u32 {
        match &self.inventaire.arme {
            Some(arme) => self.competences.portee + arme.bonus_portee(),
            None => self.competences.portee,
        }
    }

    /// Vitesse d'attaque avec le bonus (ou le malus) de l'arme équipée.
    pub fn vitesse_attaque_totale(&self) -> u32 {
        match &self.inventaire.arme {
            Some(arme) => (self.competences.vitesse_attaque as i32 + arme.bonus_vitesse()).max(0) as u32,
            None => self.competences.vitesse_attaque,
        }
    }

    /// Défense avec les bonus des pièces d'armure équipées.
    pub fn defense_totale(&self) -> u32 {
        let mut defense = self.competences.defense;
        for piece in [
            &self.inventaire.casque,
            &self.inventaire.bustier,
            &self.inventaire.jambiere,
        ] {
            if let Some(armure) = piece {
                defense += armure.bonus_defense();
            }
        }
        defense
    }

    /// Fait monter le héros sur une monture.
    ///
    /// Renvoie la monture en erreur si le héros en a déjà une, ou si c'est un animal
    /// qui ne se monte pas. (Le bug : rien n'est vérifié pour un monstre.)
    pub fn monter(&mut self, monture: Monture) -> Result<(), Monture> {
        if self.monture.is_some() {
            return Err(monture);
        }
        if let Monture::Animal(animal) = &monture {
            if !animal.espece.est_chevauchable() {
                return Err(monture);
            }
        }
        self.monture = Some(monture);
        Ok(())
    }

    /// Fait descendre le héros de sa monture et la renvoie (`None` s'il était à pied).
    pub fn descendre(&mut self) -> Option<Monture> {
        self.monture.take()
    }

    /// Le héros est-il sur les épaules de Mathis ?
    pub fn est_sur_mathis(&self) -> bool {
        matches!(self.monture, Some(Monture::Mathis(_)))
    }
}
