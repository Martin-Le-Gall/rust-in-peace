//! Statistiques communes aux héros et aux monstres.

use crate::arsenal::elements::Element;

/// Statistiques d'un personnage (héros ou monstre).
pub struct Competences {
    /// Points de vie.
    pub pv: f32,
    /// PV maximum : un soin ou la régénération ne peuvent pas dépasser cette valeur.
    pub pv_max: f32,
    /// Force d'attaque (50 à 200).
    pub force: u32,
    /// Portée d'attaque, en cases (1 à 6).
    pub portee: u32,
    /// PV regagnés par seconde (0 à 10).
    pub regeneration: u32,
    /// Défense (0 à 50).
    pub defense: u32,
    /// Vitesse d'attaque (50 à 200) : plus elle est haute, plus les attaques s'enchaînent vite.
    pub vitesse_attaque: u32,
    /// Élément du personnage.
    pub element: Element,
}

/// Ce qu'un point de compétence peut améliorer.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Amelioration {
    PvMax,
    Force,
    Defense,
    Vitesse,
    Regeneration,
    Portee,
}

/// Toutes les améliorations, dans l'ordre du menu.
pub const AMELIORATIONS: [Amelioration; 6] = [
    Amelioration::PvMax,
    Amelioration::Force,
    Amelioration::Defense,
    Amelioration::Vitesse,
    Amelioration::Regeneration,
    Amelioration::Portee,
];

impl Amelioration {
    pub fn nom(&self) -> &'static str {
        match self {
            Amelioration::PvMax => "PV max",
            Amelioration::Force => "Force",
            Amelioration::Defense => "Défense",
            Amelioration::Vitesse => "Vitesse d'attaque",
            Amelioration::Regeneration => "Régénération",
            Amelioration::Portee => "Portée",
        }
    }

    /// Points de compétence à dépenser.
    pub fn cout(&self) -> u32 {
        match self {
            Amelioration::Portee => 3,
            Amelioration::PvMax
            | Amelioration::Force
            | Amelioration::Defense
            | Amelioration::Vitesse
            | Amelioration::Regeneration => 1,
        }
    }

    /// Ce que gagne la stat à chaque amélioration.
    pub fn gain(&self) -> u32 {
        match self {
            Amelioration::PvMax => 20,
            Amelioration::Force => 10,
            Amelioration::Defense => 2,
            Amelioration::Vitesse => 5,
            Amelioration::Regeneration | Amelioration::Portee => 1,
        }
    }

    /// Valeur la plus haute de la stat (`None` : pas de limite).
    pub fn plafond(&self) -> Option<u32> {
        match self {
            Amelioration::PvMax => None,
            Amelioration::Force | Amelioration::Vitesse => Some(200),
            Amelioration::Defense => Some(50),
            Amelioration::Regeneration => Some(10),
            Amelioration::Portee => Some(6),
        }
    }

    /// Valeur actuelle de la stat dans ces compétences.
    pub fn valeur(&self, competences: &Competences) -> u32 {
        match self {
            Amelioration::PvMax => competences.pv_max as u32,
            Amelioration::Force => competences.force,
            Amelioration::Defense => competences.defense,
            Amelioration::Vitesse => competences.vitesse_attaque,
            Amelioration::Regeneration => competences.regeneration,
            Amelioration::Portee => competences.portee,
        }
    }

    /// La stat a-t-elle atteint son plafond ?
    pub fn est_au_max(&self, competences: &Competences) -> bool {
        match self.plafond() {
            Some(plafond) => self.valeur(competences) >= plafond,
            None => false,
        }
    }

    /// Applique l'amélioration (sans dépasser le plafond).
    /// Les PV max gagnés sont aussi rendus au héros.
    pub fn appliquer(&self, competences: &mut Competences) {
        let gain = self.gain();
        let borne = |valeur: u32| match self.plafond() {
            Some(plafond) => valeur.min(plafond),
            None => valeur,
        };
        match self {
            Amelioration::PvMax => {
                competences.pv_max += gain as f32;
                competences.pv += gain as f32;
            }
            Amelioration::Force => competences.force = borne(competences.force + gain),
            Amelioration::Defense => competences.defense = borne(competences.defense + gain),
            Amelioration::Vitesse => competences.vitesse_attaque = borne(competences.vitesse_attaque + gain),
            Amelioration::Regeneration => competences.regeneration = borne(competences.regeneration + gain),
            Amelioration::Portee => competences.portee = borne(competences.portee + gain),
        }
    }
}
