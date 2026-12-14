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
    pub mod carte;
}

mod personnages{
    pub mod animaux;
    pub mod heros;
    pub mod monstre;
    pub mod pnj;
}

use arsenal::elements::Element;
use fonctionnement::affichage::{afficher_carte, afficher_evenement, lire_action};
use mode_de_jeu::deplacement::{deplacer, Action};
use monde::carte::Carte;
use personnages::heros::Heros;

fn main() {
    let carte = Carte::charger();
    let mut heros = Heros::new("Héros", Element::Feu, carte.depart);

    loop {
        afficher_carte(&carte, heros.position);
        match lire_action() {
            Action::Bouger(direction) => {
                let evenement = deplacer(&mut heros, direction, &carte);
                afficher_evenement(&evenement);
            }
            Action::Monter | Action::Descendre => {}
            Action::Quitter => break,
        }
    }
}
