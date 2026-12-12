//! Éléments, forces et faiblesses, et états qu'ils peuvent infliger.

use crate::arsenal::objets::Caracteristique;

/// Probabilité qu'une attaque inflige l'état de son élément (entre 0 et 1).
pub const CHANCE_ETAT: f32 = 0.2;

/// Les quatre éléments, en cycle : Eau bat Feu, Feu bat Terre, Terre bat Glace, Glace bat Eau.
#[derive(Clone, Copy)]
pub enum Element {
    Feu,
    Eau,
    Terre,
    Glace,
}

/// Renvoie le nom de l'élément, pour l'affichage.
pub fn nom_element(element: &Element) -> &'static str {
    match element {
        Element::Feu => "Feu",
        Element::Eau => "Eau",
        Element::Terre => "Terre",
        Element::Glace => "Glace",
    }
}

/// Indique si l'élément `attaque` est fort contre l'élément `defense`.
pub fn superiorite(attaque: &Element, defense: &Element) -> bool {
    match (attaque, defense) {
        (Element::Feu, Element::Terre) => true,
        (Element::Eau, Element::Feu) => true,
        (Element::Terre, Element::Glace) => true,
        (Element::Glace, Element::Eau) => true,
        _ => false,
    }
}

/// Multiplicateur de dégâts : x1.5 si l'attaque est forte, x0.5 si elle est faible, x1 sinon.
pub fn multiplicateur(attaque: &Element, defense: &Element) -> f32 {
    if superiorite(attaque, defense) {
        1.5
    } else if superiorite(defense, attaque) {
        0.5
    } else {
        1.0
    }
}

/// Altérations que peut infliger une attaque élémentaire.
pub enum Etat {
    Brulure,
    Gel,
    Trempe,
    Enlise,
}

/// Effet d'un état sur celui qui le subit.
pub enum Alteration {
    /// PV perdus chaque seconde.
    PerteParSeconde(f32),
    /// Compétence diminuée et valeur du malus.
    Malus(Caracteristique, u32),
    /// Ne peut plus se déplacer.
    Immobilise,
}

/// Renvoie l'état associé à un élément.
pub fn etat_inflige(element: &Element) -> Etat {
    match element {
        Element::Feu => Etat::Brulure,
        Element::Glace => Etat::Gel,
        Element::Eau => Etat::Trempe,
        Element::Terre => Etat::Enlise,
    }
}

impl Etat {
    /// Renvoie le nom de l'état, pour l'affichage.
    pub fn nom(&self) -> &'static str {
        match self {
            Etat::Brulure => "Brûlure",
            Etat::Gel => "Gel",
            Etat::Trempe => "Trempé",
            Etat::Enlise => "Enlisé",
        }
    }

    /// Renvoie l'effet de l'état.
    pub fn alteration(&self) -> Alteration {
        match self {
            Etat::Brulure => Alteration::PerteParSeconde(3.0),
            Etat::Gel => Alteration::Malus(Caracteristique::Vitesse, 40),
            Etat::Trempe => Alteration::Malus(Caracteristique::Defense, 10),
            Etat::Enlise => Alteration::Immobilise,
        }
    }

    /// Durée de l'état, en secondes.
    pub fn duree(&self) -> f32 {
        match self {
            Etat::Brulure => 5.0,
            Etat::Gel => 4.0,
            Etat::Trempe => 6.0,
            Etat::Enlise => 2.0,
        }
    }
}
