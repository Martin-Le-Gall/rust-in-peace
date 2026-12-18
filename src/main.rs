#![allow(clippy::too_many_arguments)]
#![allow(clippy::collapsible_if)]

mod arsenal {
    pub mod elements;
    pub mod competences;
    pub mod inventaire;
    pub mod objets;
}

mod fonctionnement {
    pub mod graphique;
    pub mod messages;
    pub mod asset;
    pub mod sauvegarde;
    pub mod terminal;
}

mod mode_de_jeu{
    pub mod combat;
    pub mod deplacement;
    pub mod equipement;
    pub mod parties;
}

mod monde{
    pub mod biomes;
    pub mod carte;
    pub mod interieurs;
}

mod personnages{
    pub mod animaux;
    pub mod boss;
    pub mod entite;
    pub mod heros;
    pub mod monstre;
    pub mod pnj;
}

mod reseau {
    pub mod connexion;
    pub mod etat;
    pub mod nouvelles;
    pub mod protocole;
    pub mod session;
}

use fonctionnement::{graphique, terminal};
use macroquad::Window;

/// Lance le jeu : dans une fenêtre par défaut, ou dans le terminal avec `cargo run -- terminal`.
fn main() {
    let mode = std::env::args().nth(1);
    if mode == Some(String::from("terminal")) {
        terminal::jouer();
    } else {
        Window::from_config(graphique::configuration(), graphique::jouer());
    }
}
