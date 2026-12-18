use crate::arsenal::elements::{nom_element, Element};

pub enum Objet {
    Potion(Potion),
    Arme(Arme),
    Armure(Armure),
}

impl Objet {
    /// Tous les objets qu'un ennemi vaincu peut laisser tomber.
    pub fn butins_possibles() -> Vec<Objet> {
        let mut objets = vec![
            Objet::Potion(Potion::Soin),
            Objet::Potion(Potion::Force),
            Objet::Potion(Potion::Defense),
            Objet::Potion(Potion::Vitesse),
            Objet::Arme(Arme::Epee),
            Objet::Arme(Arme::Hache),
            Objet::Arme(Arme::Lance),
        ];
        for type_armure in [TypeArmure::Ecuyer, TypeArmure::Chevalier, TypeArmure::Royale] {
            for emplacement in [Emplacement::Casque, Emplacement::Bustier, Emplacement::Jambiere] {
                objets.push(Objet::Armure(Armure { type_armure, emplacement }));
            }
        }
        objets
    }

    /// Renvoie le nom de l'objet, pour l'affichage.
    pub fn nom(&self) -> String {
        match self {
            Objet::Potion(potion) => potion.nom(),
            Objet::Arme(arme) => arme.nom().to_string(),
            Objet::Armure(armure) => armure.nom().to_string(),
        }
    }
}

pub enum Potion {
    Soin,
    Force,
    Defense,
    Vitesse,
    Antidote(Element),
}

#[derive(Clone, Copy, PartialEq)]
pub enum Caracteristique {
    Force,
    Defense,
    Vitesse,
}

pub enum Effet {
    Soin(f32),
    Bonus(Caracteristique, u32, f32),
    Guerison,
}

impl Potion {
    /// Renvoie le nom de la potion, pour l'affichage.
    pub fn nom(&self) -> String {
        match self {
            Potion::Soin => "Potion de soin".to_string(),
            Potion::Force => "Potion de force".to_string(),
            Potion::Defense => "Potion de défense".to_string(),
            Potion::Vitesse => "Potion de vitesse".to_string(),
            Potion::Antidote(element) => format!("Antidote ({})", nom_element(element)),
        }
    }

    /// Renvoie l'effet de la potion.
    pub fn effet(&self) -> Effet {
        match self {
            Potion::Soin => Effet::Soin(50.0),
            Potion::Force => Effet::Bonus(Caracteristique::Force, 30, 30.0),
            Potion::Defense => Effet::Bonus(Caracteristique::Defense, 15, 30.0),
            Potion::Vitesse => Effet::Bonus(Caracteristique::Vitesse, 40, 20.0),
            Potion::Antidote(_) => Effet::Guerison,
        }
    }
}

pub enum Arme {
    Epee,
    Hache,
    Lance,
}

impl Arme {
    /// Renvoie le nom de l'arme, pour l'affichage.
    pub fn nom(&self) -> &'static str {
        match self {
            Arme::Epee => "Épée",
            Arme::Hache => "Hache",
            Arme::Lance => "Lance",
        }
    }

    /// Force ajoutée quand l'arme est équipée.
    pub fn bonus_force(&self) -> u32 {
        match self {
            Arme::Epee => 20,
            Arme::Hache => 50,
            Arme::Lance => 15,
        }
    }

    /// Portée ajoutée (en cases) quand l'arme est équipée.
    pub fn bonus_portee(&self) -> u32 {
        match self {
            Arme::Epee => 0,
            Arme::Hache => 0,
            Arme::Lance => 2,
        }
    }

    /// Vitesse d'attaque ajoutée quand l'arme est équipée (négative : l'arme ralentit).
    pub fn bonus_vitesse(&self) -> i32 {
        match self {
            Arme::Epee => 30,
            Arme::Hache => -30,
            Arme::Lance => 10,
        }
    }
}

#[derive(Clone, Copy)]
pub enum TypeArmure {
    Ecuyer,
    Chevalier,
    Royale,
}

pub enum Emplacement {
    Casque,
    Bustier,
    Jambiere,
}

pub struct Armure {
    pub type_armure: TypeArmure,
    pub emplacement: Emplacement,
}

impl Armure {
    /// Renvoie le nom de la pièce d'armure, pour l'affichage.
    pub fn nom(&self) -> &'static str {
        match (&self.type_armure, &self.emplacement) {
            (TypeArmure::Ecuyer, Emplacement::Casque) => "Casque d'écuyer",
            (TypeArmure::Ecuyer, Emplacement::Bustier) => "Bustier d'écuyer",
            (TypeArmure::Ecuyer, Emplacement::Jambiere) => "Jambières d'écuyer",
            (TypeArmure::Chevalier, Emplacement::Casque) => "Casque de chevalier",
            (TypeArmure::Chevalier, Emplacement::Bustier) => "Bustier de chevalier",
            (TypeArmure::Chevalier, Emplacement::Jambiere) => "Jambières de chevalier",
            (TypeArmure::Royale, Emplacement::Casque) => "Casque royal",
            (TypeArmure::Royale, Emplacement::Bustier) => "Bustier royal",
            (TypeArmure::Royale, Emplacement::Jambiere) => "Jambières royales",
        }
    }

    /// Défense ajoutée quand la pièce d'armure est équipée.
    pub fn bonus_defense(&self) -> u32 {
        match (&self.type_armure, &self.emplacement) {
            (TypeArmure::Ecuyer, Emplacement::Casque) => 2,
            (TypeArmure::Ecuyer, Emplacement::Bustier) => 4,
            (TypeArmure::Ecuyer, Emplacement::Jambiere) => 3,
            (TypeArmure::Chevalier, Emplacement::Casque) => 4,
            (TypeArmure::Chevalier, Emplacement::Bustier) => 8,
            (TypeArmure::Chevalier, Emplacement::Jambiere) => 6,
            (TypeArmure::Royale, Emplacement::Casque) => 6,
            (TypeArmure::Royale, Emplacement::Bustier) => 12,
            (TypeArmure::Royale, Emplacement::Jambiere) => 9,
        }
    }
}
