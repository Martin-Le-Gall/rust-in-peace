use crate::arsenal::elements::Element;

pub struct Competences {
    pub pv: f32,
    pub pv_max: f32,
    pub force: u32,
    pub portee: u32,
    pub regeneration: u32,
    pub defense: u32,
    pub vitesse_attaque: u32,
    pub element: Element,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Amelioration {
    PvMax,
    Force,
    Defense,
    Vitesse,
    Regeneration,
    Portee,
}

pub const AMELIORATIONS: [Amelioration; 6] = [
    Amelioration::PvMax,
    Amelioration::Force,
    Amelioration::Defense,
    Amelioration::Vitesse,
    Amelioration::Regeneration,
    Amelioration::Portee,
];

impl Amelioration {
    /// Le nom à afficher.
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
