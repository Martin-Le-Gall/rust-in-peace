use macroquad::color::Color;
use macroquad::input::mouse_position;
use macroquad::math::{vec2, Rect};
use macroquad::shapes::draw_rectangle;
use macroquad::text::{draw_text, measure_text};
use macroquad::window::{screen_height, screen_width};

use super::rectangle_arrondi;

pub const PARCHEMIN: Color = Color::new(0.91, 0.84, 0.68, 1.0);
pub const BOIS: Color = Color::new(0.36, 0.25, 0.16, 1.0);
pub const ENCRE: Color = Color::new(0.22, 0.15, 0.10, 1.0);
pub const CASE_CLAIRE: Color = Color::new(0.87, 0.79, 0.63, 1.0);

/// Coin haut gauche d'une fenêtre de cette taille, au milieu de l'écran.
pub fn coin(largeur: f32, hauteur: f32) -> (f32, f32) {
    ((screen_width() - largeur) / 2.0, (screen_height() - hauteur) / 2.0)
}

/// La souris est-elle dans ce cadre ?
pub fn survole(cadre: &Rect) -> bool {
    let (x, y) = mouse_position();
    cadre.contains(vec2(x, y))
}

/// Assombrit le jeu derrière une fenêtre.
pub fn dessiner_voile() {
    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.0, 0.6));
}

/// Un parchemin bordé, au milieu de l'écran.
pub fn dessiner_parchemin(largeur: f32, hauteur: f32, bord: Color) {
    let (x, y) = coin(largeur, hauteur);
    rectangle_arrondi(x - 8.0, y - 8.0, largeur + 16.0, hauteur + 16.0, 16.0, bord);
    rectangle_arrondi(x, y, largeur, hauteur, 10.0, PARCHEMIN);
}

/// Un texte centré sur `milieu`.
pub fn ecrire_centre(texte: &str, milieu: f32, y: f32, taille: u16, couleur: Color) {
    let largeur = measure_text(texte, None, taille, 1.0).width;
    draw_text(texte, milieu - largeur / 2.0, y, taille as f32, couleur);
}
