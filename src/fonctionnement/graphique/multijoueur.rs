//! Les écrans avant une partie à deux : attendre un invité, ou taper l'adresse de l'hôte.

use macroquad::color::Color;
use macroquad::input::{get_char_pressed, is_key_down, is_key_pressed, is_quit_requested, KeyCode};
use macroquad::miniquad::window::clipboard_get;
use macroquad::shapes::draw_rectangle;
use macroquad::text::measure_text;
use macroquad::texture::Texture2D;
use macroquad::time::get_frame_time;
use macroquad::window::{next_frame, screen_width};

use super::menu::{dessiner_aide, dessiner_titre, ecrire_au_milieu, Fond};
use super::{rectangle_arrondi, rgb, texte_ombre, Fin, Plan, Tuiles};
use crate::mode_de_jeu::parties::Partie;
use crate::reseau::connexion::{mon_adresse, Attente, Connexion};
use crate::reseau::session::{Hote, Invite, Visiteur};

/// Longueur maximale de l'adresse tapée.
const LONGUEUR_ADRESSE: usize = 40;
/// Temps laissé à l'hôte pour répondre à notre bonjour, en secondes.
const PATIENCE: f32 = 8.0;

/// Ce qu'il faut pour dessiner le décor flou derrière les écrans du menu.
pub struct Decor<'a> {
    pub vitrine: &'a Partie,
    pub plan: &'a Plan,
    pub tuiles: &'a Tuiles,
    pub vignette: &'a Texture2D,
}

const BLANC: Color = Color::new(1.0, 1.0, 1.0, 1.0);
const DORE: Color = Color::new(1.0, 0.85, 0.45, 1.0);

/// Un fond sombre derrière les textes, pour les lire par-dessus le décor.
fn dessiner_cadre() {
    let largeur = screen_width() * 0.86;
    draw_rectangle((screen_width() - largeur) / 2.0, 275.0, largeur, 320.0, Color::new(0.06, 0.04, 0.09, 0.72));
}

/// Les points « ... » qui défilent pendant une attente.
fn points(temps: f32) -> String {
    ".".repeat((temps * 2.0) as usize % 4)
}

/// Écran de l'hôte : montre son adresse jusqu'à ce qu'un invité arrive dans la partie.
/// Renvoie une erreur (la fin à donner au menu) si on annule.
pub async fn attendre_un_invite(fond: &mut Fond, decor: &Decor<'_>, partie: &mut Partie) -> Result<Hote, Fin> {
    let attente = match Attente::ouvrir() {
        Ok(attente) => attente,
        Err(erreur) => return Err(Fin::Menu(erreur)),
    };
    let adresse = match mon_adresse() {
        Some(adresse) => adresse.to_string(),
        None => String::from("127.0.0.1 (pas de réseau : seulement sur cet ordinateur)"),
    };
    let mut visiteur: Option<Visiteur> = None;
    let mut message = String::new();
    let mut temps = 0.0;
    let mut depuis_arrivee = 0.0;
    loop {
        if is_quit_requested() {
            return Err(Fin::Fermer);
        }
        if is_key_pressed(KeyCode::Escape) {
            return Err(Fin::Menu(String::new()));
        }
        let dt = get_frame_time().min(0.05);
        temps += dt;
        depuis_arrivee += dt;

        // un nouveau visiteur : on attend qu'il dise bonjour avant de commencer
        match visiteur.take() {
            None => match attente.invite_arrive() {
                Some(Ok(connexion)) => {
                    visiteur = Some(Visiteur::new(connexion));
                    depuis_arrivee = 0.0;
                }
                Some(Err(erreur)) => message = erreur,
                None => {}
            },
            Some(mut arrivant) => match arrivant.se_presente(partie.personnage) {
                Ok(Some((personnage, heros))) => {
                    partie.accueillir(personnage, heros);
                    return Ok(arrivant.accepter());
                }
                // toujours muet au bout d'un moment : on laisse la place à un autre
                Ok(None) if depuis_arrivee > PATIENCE => message = String::from("Quelqu'un s'est connecté sans se présenter."),
                Ok(None) => visiteur = Some(arrivant),
                Err(erreur) => message = erreur,
            },
        }

        fond.dessiner(decor, dt);
        dessiner_titre("Créer un jeu");
        dessiner_cadre();
        ecrire_au_milieu("Donne cette adresse à l'autre joueur :", 320.0, 28, BLANC);
        ecrire_au_milieu(&adresse, 380.0, 48, DORE);
        ecrire_au_milieu("Vous devez être sur le même réseau (même Wi-Fi ou même partage de connexion).", 430.0, 22, BLANC);
        ecrire_au_milieu(&format!("{} attend son compagnon{}", partie.personnage.nom(), points(temps)), 500.0, 26, BLANC);
        ecrire_au_milieu(&message, 560.0, 22, DORE);
        dessiner_aide("Échap pour annuler");
        next_frame().await;
    }
}

/// Écran de l'invité : on tape l'adresse de l'hôte, puis on attend sa réponse.
/// Renvoie une erreur (la fin à donner au menu) si on annule.
pub async fn rejoindre(fond: &mut Fond, decor: &Decor<'_>, partie: &mut Partie) -> Result<Invite, Fin> {
    while get_char_pressed().is_some() {} // on oublie les touches tapées dans le menu
    let mut adresse = String::new();
    let mut message = String::new();
    let mut temps = 0.0;
    let mut connexion_demandee = false;
    let mut invite: Option<Invite> = None;
    let mut depuis_bonjour = 0.0;
    loop {
        if is_quit_requested() {
            return Err(Fin::Fermer);
        }
        if is_key_pressed(KeyCode::Escape) {
            return Err(Fin::Menu(String::new()));
        }
        let dt = get_frame_time().min(0.05);
        temps += dt;
        depuis_bonjour += dt;

        if let Some(mut en_attente) = invite.take() {
            // les nouvelles du tout début ne sont pas montrées : la partie n'est pas encore à l'écran
            match en_attente.recevoir(partie, &mut Vec::new()) {
                Ok(true) => return Ok(en_attente),
                Ok(false) if depuis_bonjour > PATIENCE => message = String::from("L'hôte ne répond pas."),
                Ok(false) => invite = Some(en_attente),
                Err(erreur) => message = erreur,
            }
        } else if connexion_demandee {
            // « Connexion... » est déjà à l'écran : on peut attendre quelques secondes ici
            connexion_demandee = false;
            match Connexion::rejoindre(&adresse).and_then(|connexion| Invite::dire_bonjour(connexion, partie)) {
                Ok(nouveau) => {
                    invite = Some(nouveau);
                    depuis_bonjour = 0.0;
                }
                Err(erreur) => message = erreur,
            }
        } else {
            taper_l_adresse(&mut adresse);
            if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
                // rien de tapé : on essaie sur cet ordinateur
                if adresse.is_empty() {
                    adresse = String::from("127.0.0.1");
                }
                message.clear();
                connexion_demandee = true;
            }
        }

        fond.dessiner(decor, dt);
        dessiner_titre("Rejoindre un jeu");
        dessiner_cadre();
        ecrire_au_milieu("Tape l'adresse affichée chez l'hôte :", 320.0, 28, BLANC);
        dessiner_champ(&adresse, temps);
        ecrire_au_milieu("Vous devez être sur le même réseau (même Wi-Fi ou même partage de connexion).", 450.0, 22, BLANC);
        if connexion_demandee || invite.is_some() {
            ecrire_au_milieu("Connexion...", 510.0, 26, BLANC);
        } else {
            ecrire_au_milieu(&message, 510.0, 22, DORE);
        }
        dessiner_aide("Entrée pour valider, Ctrl+V pour coller, Échap pour annuler");
        next_frame().await;
    }
}

/// Ajoute les lettres tapées (ou collées) à l'adresse, et efface avec Retour arrière.
fn taper_l_adresse(adresse: &mut String) {
    let ctrl = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
    let mut nouveau = String::new();
    while let Some(lettre) = get_char_pressed() {
        if !ctrl {
            nouveau.push(lettre);
        }
    }
    if ctrl && is_key_pressed(KeyCode::V) {
        nouveau = clipboard_get().unwrap_or_default();
    }
    for lettre in nouveau.chars() {
        // une adresse : des chiffres et des points, ou un nom d'ordinateur
        if adresse.len() < LONGUEUR_ADRESSE && (lettre.is_ascii_alphanumeric() || lettre == '.' || lettre == '-') {
            adresse.push(lettre);
        }
    }
    if is_key_pressed(KeyCode::Backspace) {
        adresse.pop();
    }
}

/// Le champ où s'écrit l'adresse, avec son curseur qui clignote.
fn dessiner_champ(adresse: &str, temps: f32) {
    let (largeur, hauteur) = (560.0, 58.0);
    let x = (screen_width() - largeur) / 2.0;
    let y = 350.0;
    rectangle_arrondi(x, y, largeur, hauteur, 12.0, rgb(232, 190, 80));
    rectangle_arrondi(x + 3.0, y + 3.0, largeur - 6.0, hauteur - 6.0, 10.0, rgb(40, 30, 46));
    let curseur = if ((temps * 2.0) as usize).is_multiple_of(2) { "|" } else { "" };
    let l = measure_text(adresse, None, 34, 1.0).width;
    texte_ombre(&format!("{}{}", adresse, curseur), (screen_width() - l) / 2.0, y + 40.0, 34.0, BLANC);
}
