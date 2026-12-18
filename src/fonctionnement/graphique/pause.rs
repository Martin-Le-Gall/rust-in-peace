use macroquad::color::WHITE;
use macroquad::math::{vec2, Rect};
use macroquad::shapes::draw_rectangle_lines;
use macroquad::texture::{draw_texture_ex, get_screen_data, DrawTextureParams, FilterMode, Texture2D};
use macroquad::window::{screen_height, screen_width};

use super::fenetre::{coin, dessiner_parchemin, dessiner_voile, ecrire_centre, survole, BOIS, ENCRE};
use super::{couper_en_lignes, rectangle_arrondi, rgb};


#[derive(Clone, Copy)]
pub enum ChoixPause {
    Reprendre,
    Sauvegarder,
    Quitter,
}

const BOUTONS: [(ChoixPause, &str); 3] = [
    (ChoixPause::Reprendre, "Reprendre"),
    (ChoixPause::Sauvegarder, "Sauvegarder la partie"),
    (ChoixPause::Quitter, "Quitter le jeu"),
];

const LARGEUR_BOUTON: f32 = 300.0;
const HAUTEUR_BOUTON: f32 = 52.0;

const LARGEUR_PAUSE: f32 = 400.0;
const HAUTEUR_PAUSE: f32 = 330.0;

/// Le bouton numéro `i` du menu Échap.
fn cadre_bouton_pause(i: usize) -> Rect {
    let (x, y) = coin(LARGEUR_PAUSE, HAUTEUR_PAUSE);
    let bx = x + (LARGEUR_PAUSE - LARGEUR_BOUTON) / 2.0;
    Rect::new(bx, y + 82.0 + i as f32 * (HAUTEUR_BOUTON + 14.0), LARGEUR_BOUTON, HAUTEUR_BOUTON)
}

/// Un bouton doré, plus clair et bordé quand la souris passe dessus.
fn bouton(cadre: &Rect, texte: &str) {
    let fond = if survole(cadre) { rgb(245, 210, 110) } else { rgb(232, 190, 80) };
    rectangle_arrondi(cadre.x, cadre.y, cadre.w, cadre.h, 10.0, fond);
    if survole(cadre) {
        draw_rectangle_lines(cadre.x, cadre.y, cadre.w, cadre.h, 3.0, rgb(200, 140, 40));
    }
    ecrire_centre(texte, cadre.x + cadre.w / 2.0, cadre.y + cadre.h / 2.0 + 9.0, 26, ENCRE);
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
    dessiner_voile();
    dessiner_parchemin(LARGEUR_PAUSE, HAUTEUR_PAUSE, BOIS);
    let milieu = x + LARGEUR_PAUSE / 2.0;
    ecrire_centre("Pause", milieu, y + 48.0, 40, ENCRE);
    for (i, (_, texte)) in BOUTONS.iter().enumerate() {
        bouton(&cadre_bouton_pause(i), texte);
    }
    if let Some(ligne) = couper_en_lignes(message, LARGEUR_PAUSE - 40.0, 18).first() {
        ecrire_centre(ligne, milieu, y + 296.0, 18, rgb(140, 40, 30));
    }
    ecrire_centre("Échap : reprendre", milieu, y + HAUTEUR_PAUSE - 10.0, 18, BOIS);
}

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
pub fn capturer_en_gris() -> Texture2D {
    let mut image = get_screen_data();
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
pub fn dessiner_mort(gris: &Texture2D, a_l_entree: bool) {
    let params = DrawTextureParams {
        dest_size: Some(vec2(screen_width(), screen_height())),
        flip_y: true,
        ..Default::default()
    };
    draw_texture_ex(gris, 0.0, 0.0, WHITE, params);

    let (x, y) = coin(LARGEUR_MORT, HAUTEUR_MORT);
    dessiner_parchemin(LARGEUR_MORT, HAUTEUR_MORT, rgb(90, 20, 20));
    let milieu = x + LARGEUR_MORT / 2.0;
    ecrire_centre("Tu es mort", milieu, y + 62.0, 52, rgb(140, 25, 25));
    let lignes = [
        if a_l_entree { "Tu reviendras à l'entrée de la salle de combat." } else { "Tu reviendras là où tu as sauvegardé pour la dernière fois." },
        "Ton sac et ton équipement sont intacts.",
    ];
    for (n, ligne) in lignes.iter().enumerate() {
        ecrire_centre(ligne, milieu, y + 104.0 + n as f32 * 24.0, 20, ENCRE);
    }
    bouton(&cadre_bouton_mort(), "Réapparaître");
    ecrire_centre("Clic ou Entrée", milieu, y + HAUTEUR_MORT - 12.0, 18, BOIS);
}
