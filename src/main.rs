mod arsenal {
    pub mod elements;
    pub mod competences;
    pub mod inventaire;
    pub mod objets;
}

mod fonctionnement{
    pub mod affichage;
    pub mod sauvegarde;
}

mod mode_de_jeu{
    pub mod combat;
    pub mod deplacement;
}

mod monde{
    pub mod donjons;
}

mod personnages{
    pub mod heros;
    pub mod pnj;
}

use arsenal::elements::{multiplicateur, nom_element, Element};

fn main() {
    let feu = Element::Feu;
    let eau = Element::Eau;
    let terre = Element::Terre;
    println!("{} contre {} : x{}", nom_element(&eau), nom_element(&feu), multiplicateur(&eau, &feu));
    println!("{} contre {} : x{}", nom_element(&feu), nom_element(&eau), multiplicateur(&feu, &eau));
    println!("{} contre {} : x{}", nom_element(&terre), nom_element(&terre), multiplicateur(&terre, &terre));
}
