use crate::arsenal::elements::Element;

pub enum Potion {
    Vitesse,
    Soin,
    Force,
    Defense,
    Antidote(Element),
}

pub enum Arme {
    Epee,
    Hache,
    Lance,
}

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

pub enum Objet {
    Potion(Potion),
    Arme(Arme),
    Armure(Armure),
}
