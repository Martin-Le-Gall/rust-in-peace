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
    pub mod biomes;
    pub mod donjons;
}

mod personnages{
    pub mod animaux;
    pub mod heros;
    pub mod monstre;
    pub mod pnj;
}

use arsenal::inventaire::Inventaire;
use arsenal::objets::{Arme, Objet, Potion};

fn main() {
    let mut inventaire = Inventaire::new();

    // Test d'ajouter : 21 potions dans un sac de 20 places.
    for i in 1..=21 {
        match inventaire.ajouter(Objet::Potion(Potion::Soin)) {
            Ok(()) => {}
            Err(message) => println!("Potion {} : {}", i, message),
        }
    }
    println!("Objets dans le sac : {}", inventaire.sac.len());

    // Test de retirer : un index valide, puis un index trop grand.
    match inventaire.retirer(0) {
        Ok(_) => println!("Objet 0 retiré"),
        Err(message) => println!("Erreur : {}", message),
    }
    match inventaire.retirer(50) {
        Ok(_) => println!("Objet 50 retiré"),
        Err(message) => println!("Erreur : {}", message),
    }
    println!("Objets dans le sac : {}", inventaire.sac.len());

    // Le sac a une place libre : on peut ajouter une hache.
    match inventaire.ajouter(Objet::Arme(Arme::Hache)) {
        Ok(()) => println!("Hache ajoutée"),
        Err(message) => println!("Erreur : {}", message),
    }
}
