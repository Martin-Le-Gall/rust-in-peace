use macroquad::math::Rect;
use macroquad::shapes::{draw_rectangle, draw_rectangle_lines};
use macroquad::text::draw_text;

use super::fenetre::{coin, dessiner_parchemin, dessiner_voile, ecrire_centre, survole, BOIS, CASE_CLAIRE, ENCRE};
use super::{couper_en_lignes, rectangle_arrondi, rgb};
use crate::arsenal::competences::{Amelioration, AMELIORATIONS};
use crate::mode_de_jeu::deplacement::Action;
use crate::mode_de_jeu::parties::Partie;


const LARGEUR: f32 = 640.0;
const HAUTEUR: f32 = 500.0;
const LIGNE: f32 = 50.0;

/// Le bouton « + » de la ligne numéro `i`.
fn cadre_bouton(i: usize) -> Rect {
    let (x, y) = coin(LARGEUR, HAUTEUR);
    Rect::new(x + LARGEUR - 80.0, y + 132.0 + i as f32 * LIGNE, 44.0, 38.0)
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
    let (x, y) = coin(LARGEUR, HAUTEUR);

    dessiner_voile();
    dessiner_parchemin(LARGEUR, HAUTEUR, BOIS);
    ecrire_centre("Compétences", x + LARGEUR / 2.0, y + 44.0, 40, ENCRE);
    draw_rectangle(x + 30.0, y + 58.0, LARGEUR - 60.0, 2.0, BOIS);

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

    let bas = match &info {
        Some(texte) => texte.as_str(),
        None => message,
    };
    for (n, ligne) in couper_en_lignes(bas, LARGEUR - 60.0, 18).iter().take(2).enumerate() {
        draw_text(ligne, x + 30.0, y + 446.0 + n as f32 * 18.0, 18.0, rgb(140, 40, 30));
    }

    let aide = "Clic sur + : améliorer.  C ou Échap : fermer";
    ecrire_centre(aide, x + LARGEUR / 2.0, y + HAUTEUR - 14.0, 20, BOIS);
}
