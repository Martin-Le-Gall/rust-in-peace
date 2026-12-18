//! Les fenêtres qui interrompent la partie : le menu Échap (reprendre, sauvegarder,
//! quitter) et l'écran de mort, à valider pour réapparaître.

use macroquad::color::{Color, WHITE};
use macroquad::input::mouse_position;
use macroquad::math::{vec2, Rect};
use macroquad::shapes::{draw_rectangle, draw_rectangle_lines};
use macroquad::text::{draw_text, measure_text};
use macroquad::texture::{draw_texture_ex, DrawTextureParams, FilterMode, Texture2D};
use macroquad::texture::get_screen_data;
use macroquad::window::{screen_height, screen_width};

use super::{couper_en_lignes, rectangle_arrondi, rgb};

/// Couleurs du parchemin et de l'encre (les mêmes que l'inventaire).
const PARCHEMIN: Color = Color::new(0.91, 0.84, 0.68, 1.0);
const BOIS: Color = Color::new(0.36, 0.25, 0.16, 1.0);
const ENCRE: Color = Color::new(0.22, 0.15, 0.10, 1.0);

/// Les boutons du menu Échap.
#[derive(Clone, Copy)]
pub enum ChoixPause {
    Reprendre,
    Sauvegarder,
    Quitter,
}

/// Les boutons du menu, dans l'ordre, avec leur texte.
const BOUTONS: [(ChoixPause, &str); 3] = [
    (ChoixPause::Reprendre, "Reprendre"),
    (ChoixPause::Sauvegarder, "Sauvegarder la partie"),
    (ChoixPause::Quitter, "Quitter le jeu"),
];

/// Taille d'un bouton.
const LARGEUR_BOUTON: f32 = 300.0;
const HAUTEUR_BOUTON: f32 = 52.0;

/// Le menu Échap : sa taille.
const LARGEUR_PAUSE: f32 = 400.0;
const HAUTEUR_PAUSE: f32 = 330.0;

/// Coin haut gauche d'une fenêtre de cette taille, au milieu de l'écran.
fn coin(largeur: f32, hauteur: f32) -> (f32, f32) {
    ((screen_width() - largeur) / 2.0, (screen_height() - hauteur) / 2.0)
}

/// Le bouton numéro `i` du menu Échap.
fn cadre_bouton_pause(i: usize) -> Rect {
    let (x, y) = coin(LARGEUR_PAUSE, HAUTEUR_PAUSE);
    let bx = x + (LARGEUR_PAUSE - LARGEUR_BOUTON) / 2.0;
    Rect::new(bx, y + 82.0 + i as f32 * (HAUTEUR_BOUTON + 14.0), LARGEUR_BOUTON, HAUTEUR_BOUTON)
}

/// La souris est-elle dans ce cadre ?
fn survole(cadre: &Rect) -> bool {
    let (sx, sy) = mouse_position();
    cadre.contains(vec2(sx, sy))
}

/// Un bouton doré, plus clair et bordé quand la souris passe dessus.
fn bouton(cadre: &Rect, texte: &str) {
    let fond = if survole(cadre) { rgb(245, 210, 110) } else { rgb(232, 190, 80) };
    rectangle_arrondi(cadre.x, cadre.y, cadre.w, cadre.h, 10.0, fond);
    if survole(cadre) {
        draw_rectangle_lines(cadre.x, cadre.y, cadre.w, cadre.h, 3.0, rgb(200, 140, 40));
    }
    let l = measure_text(texte, None, 26, 1.0).width;
    draw_text(texte, cadre.x + (cadre.w - l) / 2.0, cadre.y + cadre.h / 2.0 + 9.0, 26.0, ENCRE);
}

/// Le bouton du menu Échap sous la souris (`None` si le clic tombe à côté).
pub fn choix_sous_la_souris() -> Option<ChoixPause> {
    for (i, (choix, _)) in BOUTONS.iter().enumerate() {
        if survole(&cadre_bouton_pause(i)) {
            return Some(*choix);
        }
    }
    None
}

/// Dessine le menu Échap par-dessus le jeu, avec le résultat de la dernière sauvegarde.
pub fn dessiner_pause(message: &str) {
    let (x, y) = coin(LARGEUR_PAUSE, HAUTEUR_PAUSE);
    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.0, 0.6));
    rectangle_arrondi(x - 8.0, y - 8.0, LARGEUR_PAUSE + 16.0, HAUTEUR_PAUSE + 16.0, 16.0, BOIS);
    rectangle_arrondi(x, y, LARGEUR_PAUSE, HAUTEUR_PAUSE, 10.0, PARCHEMIN);
    let titre = "Pause";
    let l = measure_text(titre, None, 40, 1.0).width;
    draw_text(titre, x + (LARGEUR_PAUSE - l) / 2.0, y + 48.0, 40.0, ENCRE);
    for (i, (_, texte)) in BOUTONS.iter().enumerate() {
        bouton(&cadre_bouton_pause(i), texte);
    }
    for (n, ligne) in couper_en_lignes(message, LARGEUR_PAUSE - 40.0, 18).iter().take(1).enumerate() {
        let l = measure_text(ligne, None, 18, 1.0).width;
        draw_text(ligne, x + (LARGEUR_PAUSE - l) / 2.0, y + 296.0 + n as f32 * 18.0, 18.0, rgb(140, 40, 30));
    }
    let aide = "Échap : reprendre";
    let l = measure_text(aide, None, 18, 1.0).width;
    draw_text(aide, x + (LARGEUR_PAUSE - l) / 2.0, y + HAUTEUR_PAUSE - 10.0, 18.0, BOIS);
}

/// L'écran de mort : sa taille.
const LARGEUR_MORT: f32 = 520.0;
const HAUTEUR_MORT: f32 = 250.0;

/// Le bouton « Réapparaître » de l'écran de mort.
fn cadre_bouton_mort() -> Rect {
    let (x, y) = coin(LARGEUR_MORT, HAUTEUR_MORT);
    Rect::new(x + (LARGEUR_MORT - LARGEUR_BOUTON) / 2.0, y + 160.0, LARGEUR_BOUTON, HAUTEUR_BOUTON)
}

/// La souris est-elle sur le bouton « Réapparaître » ?
pub fn survole_reapparaitre() -> bool {
    survole(&cadre_bouton_mort())
}

/// Copie l'écran tel qu'il vient d'être dessiné, en noir et blanc (un peu assombri).
/// On le fait une seule fois, au moment de la mort : la partie est arrêtée derrière.
pub fn capturer_en_gris() -> Texture2D {
    let mut image = get_screen_data();
    // chaque pixel prend 4 octets : rouge, vert, bleu, opacité
    let octets = &mut image.bytes;
    for i in (0..octets.len()).step_by(4) {
        let gris = 0.30 * octets[i] as f32 + 0.59 * octets[i + 1] as f32 + 0.11 * octets[i + 2] as f32;
        let gris = (gris * 0.8) as u8;
        octets[i] = gris;
        octets[i + 1] = gris;
        octets[i + 2] = gris;
    }
    let texture = Texture2D::from_image(&image);
    texture.set_filter(FilterMode::Nearest);
    texture
}

/// Dessine l'écran gris capturé, puis la fenêtre de mort au milieu.
/// `a_l_entree` : le compagnon se bat encore dans la salle, on reviendra à son entrée.
pub fn dessiner_mort(gris: &Texture2D, a_l_entree: bool) {
    // l'image de l'écran est rangée de bas en haut : on la retourne
    let params = DrawTextureParams {
        dest_size: Some(vec2(screen_width(), screen_height())),
        flip_y: true,
        ..Default::default()
    };
    draw_texture_ex(gris, 0.0, 0.0, WHITE, params);

    let (x, y) = coin(LARGEUR_MORT, HAUTEUR_MORT);
    rectangle_arrondi(x - 8.0, y - 8.0, LARGEUR_MORT + 16.0, HAUTEUR_MORT + 16.0, 16.0, rgb(90, 20, 20));
    rectangle_arrondi(x, y, LARGEUR_MORT, HAUTEUR_MORT, 10.0, PARCHEMIN);
    let titre = "Tu es mort";
    let l = measure_text(titre, None, 52, 1.0).width;
    draw_text(titre, x + (LARGEUR_MORT - l) / 2.0, y + 62.0, 52.0, rgb(140, 25, 25));
    let lignes = [
        if a_l_entree { "Tu reviendras à l'entrée de la salle : ton compagnon se bat encore." } else { "Tu reviendras là où tu as sauvegardé pour la dernière fois." },
        "Ton sac et ton équipement sont intacts.",
    ];
    for (n, ligne) in lignes.iter().enumerate() {
        let l = measure_text(ligne, None, 20, 1.0).width;
        draw_text(ligne, x + (LARGEUR_MORT - l) / 2.0, y + 104.0 + n as f32 * 24.0, 20.0, ENCRE);
    }
    bouton(&cadre_bouton_mort(), "Réapparaître");
    let aide = "Clic ou Entrée";
    let l = measure_text(aide, None, 18, 1.0).width;
    draw_text(aide, x + (LARGEUR_MORT - l) / 2.0, y + HAUTEUR_MORT - 12.0, 18.0, BOIS);
}
