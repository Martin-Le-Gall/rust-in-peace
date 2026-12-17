//! Le menu des compétences (touche C) : les points à dépenser et les améliorations.
//!
//! Un clic sur le bouton « + » d'une ligne devient une `Action::Ameliorer`, comme une touche.

use macroquad::color::Color;
use macroquad::input::mouse_position;
use macroquad::math::{vec2, Rect};
use macroquad::shapes::{draw_rectangle, draw_rectangle_lines};
use macroquad::text::{draw_text, measure_text};
use macroquad::window::{screen_height, screen_width};

use super::{couper_en_lignes, rectangle_arrondi, rgb};
use crate::arsenal::competences::{Amelioration, AMELIORATIONS};
use crate::mode_de_jeu::deplacement::Action;
use crate::mode_de_jeu::parties::Partie;

/// Couleurs du parchemin et de l'encre (les mêmes que l'inventaire).
const PARCHEMIN: Color = Color::new(0.91, 0.84, 0.68, 1.0);
const BOIS: Color = Color::new(0.36, 0.25, 0.16, 1.0);
const ENCRE: Color = Color::new(0.22, 0.15, 0.10, 1.0);
const CASE_CLAIRE: Color = Color::new(0.87, 0.79, 0.63, 1.0);

/// Taille du parchemin.
const LARGEUR: f32 = 640.0;
const HAUTEUR: f32 = 500.0;
/// Hauteur d'une ligne d'amélioration.
const LIGNE: f32 = 50.0;

/// Coin haut gauche du parchemin, au milieu de l'écran.
fn coin() -> (f32, f32) {
    ((screen_width() - LARGEUR) / 2.0, (screen_height() - HAUTEUR) / 2.0)
}

/// Le bouton « + » de la ligne numéro `i`.
fn cadre_bouton(i: usize) -> Rect {
    let (x, y) = coin();
    Rect::new(x + LARGEUR - 80.0, y + 132.0 + i as f32 * LIGNE, 44.0, 38.0)
}

/// La souris est-elle dans ce cadre ?
fn survole(cadre: &Rect) -> bool {
    let (sx, sy) = mouse_position();
    cadre.contains(vec2(sx, sy))
}

/// Ce que fait un clic à l'endroit de la souris (`None` s'il tombe à côté d'un bouton).
pub fn action_sous_la_souris() -> Option<Action> {
    for (i, amelioration) in AMELIORATIONS.iter().enumerate() {
        if survole(&cadre_bouton(i)) {
            return Some(Action::Ameliorer(*amelioration));
        }
    }
    None
}

/// Ce que donne une amélioration, pour aider à choisir.
fn description(amelioration: Amelioration) -> String {
    let plafond = match amelioration.plafond() {
        Some(plafond) => format!(" (maximum {})", plafond),
        None => String::new(),
    };
    format!("+{} {}{}", amelioration.gain(), amelioration.nom(), plafond)
}

/// Dessine le menu par-dessus le jeu, avec le résultat du dernier clic.
pub fn dessiner(partie: &Partie, message: &str) {
    let heros = &partie.heros;
    let (x, y) = coin();

    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.0, 0.6));
    rectangle_arrondi(x - 8.0, y - 8.0, LARGEUR + 16.0, HAUTEUR + 16.0, 16.0, BOIS);
    rectangle_arrondi(x, y, LARGEUR, HAUTEUR, 10.0, PARCHEMIN);
    let titre = "Compétences";
    let l = measure_text(titre, None, 40, 1.0).width;
    draw_text(titre, x + (LARGEUR - l) / 2.0, y + 44.0, 40.0, ENCRE);
    draw_rectangle(x + 30.0, y + 58.0, LARGEUR - 60.0, 2.0, BOIS);

    // les points restants, en couleur s'il y en a
    let points = format!("Points de compétence : {}", heros.points_competence);
    let couleur = if heros.points_competence > 0 { rgb(170, 100, 20) } else { ENCRE };
    draw_text(&points, x + 30.0, y + 96.0, 28.0, couleur);
    draw_text(format!("Niveau {}", heros.niveau), x + LARGEUR - 140.0, y + 96.0, 24.0, ENCRE);
    draw_text("Coût", x + LARGEUR - 160.0, y + 122.0, 18.0, BOIS);

    let mut info = None;
    for (i, amelioration) in AMELIORATIONS.iter().enumerate() {
        let ly = y + 132.0 + i as f32 * LIGNE;
        if i % 2 == 0 {
            draw_rectangle(x + 30.0, ly - 4.0, LARGEUR - 60.0, LIGNE - 2.0, CASE_CLAIRE);
        }
        let au_max = amelioration.est_au_max(&heros.competences);
        let possible = !au_max && heros.points_competence >= amelioration.cout();

        draw_text(amelioration.nom(), x + 42.0, ly + 26.0, 24.0, ENCRE);
        let valeur = amelioration.valeur(&heros.competences).to_string();
        draw_text(&valeur, x + 260.0, ly + 26.0, 24.0, rgb(140, 40, 30));
        let gain = if au_max { String::from("max") } else { format!("+{}", amelioration.gain()) };
        draw_text(&gain, x + 340.0, ly + 26.0, 22.0, rgb(60, 120, 50));
        draw_text(amelioration.cout().to_string(), x + LARGEUR - 145.0, ly + 26.0, 22.0, ENCRE);

        // le bouton : doré si on peut dépenser, terne sinon
        let bouton = cadre_bouton(i);
        let fond = if possible { rgb(232, 190, 80) } else { rgb(190, 175, 150) };
        rectangle_arrondi(bouton.x, bouton.y, bouton.w, bouton.h, 8.0, fond);
        let plus_couleur = if possible { ENCRE } else { rgb(150, 135, 110) };
        draw_text("+", bouton.x + 13.0, bouton.y + 31.0, 38.0, plus_couleur);
        if survole(&bouton) {
            draw_rectangle_lines(bouton.x, bouton.y, bouton.w, bouton.h, 3.0, rgb(200, 140, 40));
            info = Some(description(*amelioration));
        }
    }

    // en bas : l'amélioration survolée, sinon le résultat du dernier clic
    let bas = match &info {
        Some(texte) => texte.as_str(),
        None => message,
    };
    for (n, ligne) in couper_en_lignes(bas, LARGEUR - 60.0, 18).iter().take(2).enumerate() {
        draw_text(ligne, x + 30.0, y + 446.0 + n as f32 * 18.0, 18.0, rgb(140, 40, 30));
    }

    let aide = "Clic sur + : améliorer.  C ou Échap : fermer";
    let l = measure_text(aide, None, 20, 1.0).width;
    draw_text(aide, x + (LARGEUR - l) / 2.0, y + HAUTEUR - 14.0, 20.0, BOIS);
}
