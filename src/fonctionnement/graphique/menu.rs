//! L'écran titre et le choix du héros, devant des morceaux de la carte floutés.
//!
//! Ce fichier est un sous-module de `graphique` : il peut utiliser ses fonctions
//! de dessin même si elles ne sont pas `pub`.

use macroquad::camera::{set_camera, set_default_camera, Camera2D};
use macroquad::color::{Color, WHITE};
use macroquad::input::{is_key_pressed, is_mouse_button_pressed, is_quit_requested, mouse_position, KeyCode, MouseButton};
use macroquad::math::{vec2, Rect};
use macroquad::shapes::draw_rectangle;
use macroquad::text::measure_text;
use macroquad::texture::{draw_texture_ex, render_target, DrawTextureParams, FilterMode, RenderTarget};
use macroquad::time::get_frame_time;
use macroquad::window::{clear_background, next_frame, screen_height, screen_width};

use super::multijoueur::Decor;
use super::{
    couper_en_lignes, dessiner_objets_et_personnages, dessiner_sols, numero_planche, rectangle_arrondi, rgb, taille, texte_ombre,
    Affichage, Tuiles, VUE_HAUTEUR, VUE_LARGEUR,
};
use crate::fonctionnement::sauvegarde;
use crate::mode_de_jeu::parties::{Partie, Personnage, PERSONNAGES};

/// Les endroits de la carte montrés derrière le menu, l'un après l'autre (centre de la vue, en cases) :
/// Corné, Soulaire, la tour de Dimitri, la citadelle de l'ESEO, le désert, le port, la montagne.
const VUES: [(f32, f32); 7] = [
    (63.0, 106.0),
    (218.0, 88.0),
    (160.0, 110.0),
    (437.0, 72.0),
    (411.0, 45.0),
    (358.0, 148.0),
    (294.0, 62.0),
];
/// Temps passé sur chaque endroit, en secondes.
const DUREE_VUE: f32 = 7.0;
/// Le décor est dessiné ce nombre de fois plus petit, puis agrandi en lissant : c'est le flou.
const FLOU: f32 = 8.0;

const BOUTONS: [&str; 3] = ["Jeu solo", "Créer un jeu", "Rejoindre un jeu"];

/// Couleur de chaque héros (bandeau de sa carte et son nom).
fn couleur(personnage: Personnage) -> Color {
    match personnage {
        Personnage::Dimitri => rgb(150, 40, 70),
        Personnage::Hugo => rgb(222, 140, 40),
        Personnage::Martin => rgb(62, 130, 70),
    }
}

/// Le décor du menu : une petite image où l'on dessine la carte, et le temps qui passe.
pub struct Fond {
    cible: RenderTarget,
    /// Pour dessiner les objets et les animaux (sans héros : il est placé hors de la carte).
    affichage: Affichage,
}

impl Fond {
    pub fn nouveau(vitrine: &Partie) -> Fond {
        let cible = render_target((screen_width() / FLOU) as u32, (screen_height() / FLOU) as u32);
        cible.texture.set_filter(FilterMode::Linear);
        let mut affichage = Affichage::nouveau(vitrine);
        affichage.x = -100.0;
        affichage.y = -100.0;
        Fond { cible, affichage }
    }

    /// Dessine un morceau de la carte, flou et assombri, sur tout l'écran.
    pub fn dessiner(&mut self, decor: &Decor, dt: f32) {
        let Decor { vitrine, plan, tuiles, vignette } = *decor;
        self.affichage.temps += dt;
        let temps = self.affichage.temps;
        let numero = (temps / DUREE_VUE) as usize % VUES.len();
        let avance = (temps % DUREE_VUE) / DUREE_VUE; // de 0 à 1 pendant chaque vue
        let (cx, cy) = VUES[numero];
        // la caméra glisse doucement vers la droite
        let camera = (
            (cx - VUE_LARGEUR as f32 / 2.0 - 2.0 + 4.0 * avance).clamp(0.0, (vitrine.carte.largeur() as i32 - VUE_LARGEUR) as f32),
            (cy - VUE_HAUTEUR as f32 / 2.0).clamp(0.0, (vitrine.carte.hauteur() as i32 - VUE_HAUTEUR) as f32),
        );

        let largeur = screen_width();
        let hauteur = screen_height();
        // 1. on dessine la carte dans la petite image
        let mut camera_reduite = Camera2D::from_display_rect(Rect::new(0.0, 0.0, largeur, hauteur));
        camera_reduite.render_target = Some(self.cible.clone());
        set_camera(&camera_reduite);
        clear_background(rgb(48, 104, 200));
        dessiner_sols(&vitrine.carte, plan, tuiles, camera, temps);
        dessiner_objets_et_personnages(vitrine, plan, tuiles, camera, &self.affichage);
        set_default_camera();

        // 2. on l'agrandit sur tout l'écran : le lissage la rend floue
        let params = DrawTextureParams { dest_size: Some(vec2(largeur, hauteur)), flip_y: true, ..Default::default() };
        draw_texture_ex(&self.cible.texture, 0.0, 0.0, WHITE, params);

        // 3. un voile sombre, plus noir au moment de changer d'endroit
        let secondes = avance * DUREE_VUE;
        let fondu = 1.0 - (secondes / 0.8).min((DUREE_VUE - secondes) / 0.8).min(1.0);
        draw_rectangle(0.0, 0.0, largeur, hauteur, Color::new(0.05, 0.03, 0.09, 0.45 + 0.55 * fondu));
        draw_texture_ex(vignette, 0.0, 0.0, WHITE, taille(largeur, hauteur));
    }
}

/// Les deux écrans du menu.
enum Ecran {
    Titre,
    ChoixHeros,
}

/// Ce que le joueur veut faire, dans l'ordre des boutons de l'écran titre.
#[derive(Clone, Copy)]
pub enum Mode {
    Solo,
    Creer,
    Rejoindre,
}

const MODES: [Mode; 3] = [Mode::Solo, Mode::Creer, Mode::Rejoindre];

/// Affiche le menu jusqu'à ce que le joueur choisisse un mode de jeu et un héros.
/// `message` : ce qu'il faut lui dire en arrivant (une connexion perdue, par exemple).
///
/// Renvoie `None` si le joueur quitte le jeu (Échap sur l'écran titre, ou fermeture de la fenêtre).
pub async fn choisir(fond: &mut Fond, decor: &Decor<'_>, message: &str) -> Option<(Mode, Personnage)> {
    let tuiles = decor.tuiles;
    let mut ecran = Ecran::Titre;
    let mut bouton = 0;
    let mut heros = 2; // Martin, au milieu de l'écran
    let mut niveaux = [None; 3];

    loop {
        if is_quit_requested() {
            return None;
        }
        let dt = get_frame_time().min(0.05);
        fond.dessiner(decor, dt);
        let temps = fond.affichage.temps;

        match ecran {
            Ecran::Titre => {
                dessiner_titre("Une aventure en Anjou");
                let zones = zones_boutons();
                if let Some(survole) = sous_la_souris(&zones) {
                    bouton = survole;
                }
                if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::Z) {
                    bouton = (bouton + BOUTONS.len() - 1) % BOUTONS.len();
                }
                if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
                    bouton = (bouton + 1) % BOUTONS.len();
                }
                let clic = is_mouse_button_pressed(MouseButton::Left) && sous_la_souris(&zones).is_some();
                if clic || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                    // on lit les sauvegardes une fois, en entrant dans l'écran de choix
                    for (i, personnage) in PERSONNAGES.iter().enumerate() {
                        niveaux[i] = sauvegarde::niveau_enregistre(*personnage);
                    }
                    ecran = Ecran::ChoixHeros;
                }
                if is_key_pressed(KeyCode::Escape) {
                    return None;
                }
                for (i, texte) in BOUTONS.iter().enumerate() {
                    dessiner_bouton(zones[i], texte, i == bouton);
                }
                ecrire_au_milieu(message, zones[2].y + zones[2].h + 50.0, 24, rgb(255, 217, 115));
                dessiner_aide("Flèches ou souris pour choisir, Entrée pour valider, Échap pour quitter");
            }
            Ecran::ChoixHeros => {
                dessiner_titre("Choisis ton héros");
                let zones = zones_cartes();
                if let Some(survole) = sous_la_souris(&zones) {
                    heros = survole;
                }
                if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::Q) {
                    heros = (heros + PERSONNAGES.len() - 1) % PERSONNAGES.len();
                }
                if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
                    heros = (heros + 1) % PERSONNAGES.len();
                }
                let clic = is_mouse_button_pressed(MouseButton::Left) && sous_la_souris(&zones).is_some();
                if clic || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                    return Some((MODES[bouton], PERSONNAGES[heros]));
                }
                if is_key_pressed(KeyCode::Escape) {
                    ecran = Ecran::Titre;
                }
                for (i, personnage) in PERSONNAGES.iter().enumerate() {
                    dessiner_carte(tuiles, *personnage, niveaux[i], zones[i], i == heros, temps);
                }
                dessiner_aide("Flèches ou souris pour choisir, Entrée pour jouer, Échap pour revenir");
            }
        }
        next_frame().await;
    }
}

/// Le titre du jeu en haut de l'écran, et une ligne en dessous.
pub fn dessiner_titre(sous_titre: &str) {
    let titre = "RUST IN PEACE";
    let l = measure_text(titre, None, 110, 1.0).width;
    let x = (screen_width() - l) / 2.0;
    texte_ombre(titre, x + 4.0, 154.0, 110.0, Color::new(0.0, 0.0, 0.0, 0.5));
    texte_ombre(titre, x, 150.0, 110.0, rgb(250, 228, 168));
    draw_rectangle(screen_width() * 0.3, 172.0, screen_width() * 0.4, 3.0, rgb(232, 190, 80));
    let l = measure_text(sous_titre, None, 32, 1.0).width;
    texte_ombre(sous_titre, (screen_width() - l) / 2.0, 214.0, 32.0, rgb(235, 225, 210));
}

/// Un texte centré, à cette hauteur ; il passe à la ligne s'il est trop long.
pub fn ecrire_au_milieu(texte: &str, y: f32, taille_police: u16, couleur: Color) {
    for (n, ligne) in couper_en_lignes(texte, screen_width() * 0.8, taille_police).iter().enumerate() {
        let l = measure_text(ligne, None, taille_police, 1.0).width;
        texte_ombre(ligne, (screen_width() - l) / 2.0, y + n as f32 * (taille_police as f32 + 6.0), taille_police as f32, couleur);
    }
}

/// Une ligne d'aide en bas de l'écran.
pub fn dessiner_aide(texte: &str) {
    let l = measure_text(texte, None, 20, 1.0).width;
    texte_ombre(texte, (screen_width() - l) / 2.0, screen_height() - 24.0, 20.0, Color::new(1.0, 1.0, 1.0, 0.75));
}

/// Les rectangles des trois boutons, les uns sous les autres.
fn zones_boutons() -> [Rect; 3] {
    let largeur = 380.0;
    let hauteur = 64.0;
    let x = (screen_width() - largeur) / 2.0;
    let y = 290.0;
    [
        Rect::new(x, y, largeur, hauteur),
        Rect::new(x, y + 86.0, largeur, hauteur),
        Rect::new(x, y + 172.0, largeur, hauteur),
    ]
}

/// Les rectangles des trois cartes de héros, côte à côte.
fn zones_cartes() -> [Rect; 3] {
    let largeur = 260.0;
    let hauteur = 380.0;
    let ecart = 40.0;
    let x = (screen_width() - 3.0 * largeur - 2.0 * ecart) / 2.0;
    let y = 250.0;
    [
        Rect::new(x, y, largeur, hauteur),
        Rect::new(x + largeur + ecart, y, largeur, hauteur),
        Rect::new(x + 2.0 * (largeur + ecart), y, largeur, hauteur),
    ]
}

/// Le numéro de la zone sous la souris, ou `None`.
fn sous_la_souris(zones: &[Rect; 3]) -> Option<usize> {
    let (x, y) = mouse_position();
    for (i, zone) in zones.iter().enumerate() {
        if zone.contains(vec2(x, y)) {
            return Some(i);
        }
    }
    None
}

/// Un bouton du menu : doré quand il est choisi.
fn dessiner_bouton(zone: Rect, texte: &str, choisi: bool) {
    let (bord, fond, couleur_texte) = if choisi {
        (rgb(232, 190, 80), rgb(92, 60, 40), rgb(255, 240, 200))
    } else {
        (rgb(70, 54, 60), Color::new(0.12, 0.09, 0.14, 0.85), rgb(210, 200, 190))
    };
    rectangle_arrondi(zone.x, zone.y + 5.0, zone.w, zone.h, 14.0, Color::new(0.0, 0.0, 0.0, 0.4));
    rectangle_arrondi(zone.x, zone.y, zone.w, zone.h, 14.0, bord);
    rectangle_arrondi(zone.x + 4.0, zone.y + 4.0, zone.w - 8.0, zone.h - 8.0, 11.0, fond);
    let l = measure_text(texte, None, 34, 1.0).width;
    texte_ombre(texte, zone.x + (zone.w - l) / 2.0, zone.y + zone.h / 2.0 + 11.0, 34.0, couleur_texte);
}

/// La carte d'un héros : son sprite qui marche, son nom, son titre, son départ et sa progression.
fn dessiner_carte(tuiles: &Tuiles, personnage: Personnage, niveau: Option<u32>, zone: Rect, choisi: bool, temps: f32) {
    // la carte choisie se soulève un peu
    let y = if choisi { zone.y - 12.0 } else { zone.y };
    let bord = if choisi { rgb(232, 190, 80) } else { rgb(120, 96, 80) };
    rectangle_arrondi(zone.x, y + 8.0, zone.w, zone.h, 14.0, Color::new(0.0, 0.0, 0.0, 0.45));
    rectangle_arrondi(zone.x, y, zone.w, zone.h, 14.0, bord);
    rectangle_arrondi(zone.x + 4.0, y + 4.0, zone.w - 8.0, zone.h - 8.0, 11.0, rgb(250, 244, 228));
    draw_rectangle(zone.x + 14.0, y + 4.0, zone.w - 28.0, 8.0, couleur(personnage));

    // le héros sur un carré d'herbe : il marche quand sa carte est choisie
    let herbe = Rect::new(zone.x + 18.0, y + 24.0, zone.w - 36.0, 200.0);
    rectangle_arrondi(herbe.x, herbe.y, herbe.w, herbe.h, 10.0, rgb(120, 192, 88));
    let pas = if choisi { ((temps * 6.0) as usize) % 4 } else { 0 };
    let image = &tuiles.heros[numero_planche(personnage)].images[0][pas];
    let (l, h) = (16.0 * 8.0, 22.0 * 8.0);
    draw_texture_ex(image, herbe.x + (herbe.w - l) / 2.0, herbe.y + herbe.h - h - 10.0, WHITE, taille(l, h));

    let centrer = |texte: &str, taille_police: u16| zone.x + (zone.w - measure_text(texte, None, taille_police, 1.0).width) / 2.0;
    let nom = personnage.nom();
    texte_ombre(nom, centrer(nom, 40), y + 262.0, 40.0, couleur(personnage));
    let titre = personnage.titre();
    texte_ombre(titre, centrer(titre, 24), y + 290.0, 24.0, rgb(110, 96, 86));
    let depart = format!("Départ : {}", premiere_majuscule(personnage.lieu_de_depart()));
    texte_ombre(&depart, centrer(&depart, 20), y + 322.0, 20.0, rgb(110, 96, 86));
    let progression = match niveau {
        Some(niveau) => format!("Niveau {}", niveau),
        None => String::from("Nouvelle partie"),
    };
    let couleur_progression = if niveau.is_some() { rgb(40, 130, 70) } else { rgb(150, 120, 60) };
    texte_ombre(&progression, centrer(&progression, 26), y + 356.0, 26.0, couleur_progression);
}

/// « la tour de Dimitri » devient « La tour de Dimitri ».
fn premiere_majuscule(texte: &str) -> String {
    let mut resultat = String::new();
    for (i, lettre) in texte.chars().enumerate() {
        if i == 0 {
            resultat.push_str(&lettre.to_uppercase().to_string());
        } else {
            resultat.push(lettre);
        }
    }
    resultat
}
