//! L'écran d'inventaire (touche E) : le héros, ses caractéristiques,
//! son équipement et le contenu de son sac.
//!
//! Un clic sur un objet du sac l'équipe (ou le fait boire), un clic sur une pièce
//! portée la range dans le sac : le clic devient une `Action`, comme les touches.

use macroquad::color::{Color, WHITE};
use macroquad::input::mouse_position;
use macroquad::math::Rect;
use macroquad::shapes::{draw_circle, draw_line, draw_rectangle, draw_rectangle_lines, draw_triangle};
use macroquad::math::vec2;
use macroquad::text::{draw_text, measure_text};
use macroquad::texture::draw_texture_ex;
use macroquad::window::{screen_height, screen_width};

use super::{couper_en_lignes, numero_planche, rectangle_arrondi, rgb, taille, Tuiles};
use crate::arsenal::elements::nom_element;
use crate::arsenal::inventaire::{Equipement, TAILLE_MAX_SAC};
use crate::arsenal::objets::{Arme, Effet, Emplacement, Objet, Potion, TypeArmure};
use crate::mode_de_jeu::deplacement::Action;
use crate::mode_de_jeu::parties::Partie;

/// Couleurs du parchemin et de l'encre.
const PARCHEMIN: Color = Color::new(0.91, 0.84, 0.68, 1.0);
const BOIS: Color = Color::new(0.36, 0.25, 0.16, 1.0);
const ENCRE: Color = Color::new(0.22, 0.15, 0.10, 1.0);
/// Fond des cases (opaque : une couleur transparente ferait ressortir les coins arrondis).
const CASE: Color = Color::new(0.80, 0.72, 0.56, 1.0);
const CASE_CLAIRE: Color = Color::new(0.87, 0.79, 0.63, 1.0);

/// Le sac est montré en grille : 5 colonnes × 4 lignes = 20 cases.
const COLONNES: usize = 5;
const COTE_CASE: f32 = 78.0;

/// Taille du parchemin.
const LARGEUR: f32 = 888.0;
const HAUTEUR: f32 = 620.0;

/// Coin haut gauche du parchemin, au milieu de l'écran.
fn coin() -> (f32, f32) {
    ((screen_width() - LARGEUR) / 2.0, (screen_height() - HAUTEUR) / 2.0)
}

/// Les quatre places de l'équipement, dans l'ordre où elles sont dessinées.
fn places() -> [(&'static str, Equipement); 4] {
    [
        ("Casque", Equipement::Armure(Emplacement::Casque)),
        ("Bustier", Equipement::Armure(Emplacement::Bustier)),
        ("Jambières", Equipement::Armure(Emplacement::Jambiere)),
        ("Arme", Equipement::Arme),
    ]
}

/// Le cadre de la place d'équipement numéro `i`.
fn cadre_equipement(i: usize) -> Rect {
    let (x, y) = coin();
    Rect::new(x + 450.0 + (i % 2) as f32 * 205.0, y + 104.0 + (i / 2) as f32 * 52.0, 195.0, 44.0)
}

/// Le cadre de la case numéro `i` du sac.
fn cadre_sac(i: usize) -> Rect {
    let (x, y) = coin();
    let cx = x + 450.0 + (i % COLONNES) as f32 * (COTE_CASE + 4.0);
    let cy = y + 256.0 + (i / COLONNES) as f32 * (COTE_CASE + 4.0);
    Rect::new(cx, cy, COTE_CASE, COTE_CASE)
}

/// La souris est-elle dans ce cadre ?
fn survole(cadre: &Rect) -> bool {
    let (sx, sy) = mouse_position();
    cadre.contains(vec2(sx, sy))
}

/// Ce que fait un clic à l'endroit de la souris : équiper ou boire un objet du sac,
/// ou ranger une pièce portée. `None` si le clic tombe à côté.
pub fn action_sous_la_souris(partie: &Partie) -> Option<Action> {
    let inventaire = &partie.heros.inventaire;
    for i in 0..inventaire.sac.len() {
        if survole(&cadre_sac(i)) {
            return Some(Action::UtiliserObjet(i));
        }
    }
    for (i, (_, equipement)) in places().into_iter().enumerate() {
        if survole(&cadre_equipement(i)) && nom_porte(partie, &equipement).is_some() {
            return Some(Action::Retirer(equipement));
        }
    }
    None
}

/// Le nom de ce qui est porté à cette place (`None` si elle est vide).
fn nom_porte(partie: &Partie, equipement: &Equipement) -> Option<&'static str> {
    let inventaire = &partie.heros.inventaire;
    match equipement {
        Equipement::Arme => inventaire.arme.as_ref().map(|a| a.nom()),
        Equipement::Armure(Emplacement::Casque) => inventaire.casque.as_ref().map(|a| a.nom()),
        Equipement::Armure(Emplacement::Bustier) => inventaire.bustier.as_ref().map(|a| a.nom()),
        Equipement::Armure(Emplacement::Jambiere) => inventaire.jambiere.as_ref().map(|a| a.nom()),
    }
}

/// Ce que fait un objet, pour aider à choisir.
fn description(objet: &Objet) -> String {
    match objet {
        Objet::Arme(arme) => {
            let mut texte = format!("Force +{}", arme.bonus_force());
            if arme.bonus_portee() > 0 {
                texte += &format!(", portée +{}", arme.bonus_portee());
            }
            texte + &format!(", vitesse {:+}. Clic : équiper", arme.bonus_vitesse())
        }
        Objet::Armure(armure) => format!("Défense +{}. Clic : équiper", armure.bonus_defense()),
        Objet::Potion(potion) => match potion.effet() {
            Effet::Soin(pv) => format!("Rend {:.0} PV. Clic : boire", pv),
            Effet::Bonus(_, valeur, duree) => format!("+{} pendant {:.0} s. Clic : boire", valeur, duree),
            Effet::Guerison(_) => String::from("Guérit l'état de cet élément"),
        },
    }
}

/// Dessine tout l'écran d'inventaire par-dessus le jeu, avec le résultat du dernier clic.
pub fn dessiner(partie: &Partie, tuiles: &Tuiles, message: &str) {
    let heros = &partie.heros;
    let largeur = LARGEUR;
    let hauteur = HAUTEUR;
    let (x, y) = coin();

    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.0, 0.6));
    rectangle_arrondi(x - 8.0, y - 8.0, largeur + 16.0, hauteur + 16.0, 16.0, BOIS);
    rectangle_arrondi(x, y, largeur, hauteur, 10.0, PARCHEMIN);
    let titre = "Inventaire";
    let l = measure_text(titre, None, 40, 1.0).width;
    draw_text(titre, x + (largeur - l) / 2.0, y + 44.0, 40.0, ENCRE);
    draw_rectangle(x + 30.0, y + 58.0, largeur - 60.0, 2.0, BOIS);

    // ----- à gauche : le héros et ses caractéristiques
    let gx = x + 30.0;
    let image = &tuiles.heros[numero_planche(partie.personnage)].images[0][0];
    rectangle_arrondi(gx, y + 76.0, 150.0, 190.0, 10.0, rgb(120, 170, 90));
    draw_texture_ex(image, gx + 11.0, y + 88.0, WHITE, taille(128.0, 176.0));
    draw_text(&heros.nom, gx + 166.0, y + 104.0, 34.0, ENCRE);
    draw_text(partie.personnage.titre(), gx + 166.0, y + 132.0, 22.0, ENCRE);
    draw_text(format!("Niveau {}", heros.niveau), gx + 166.0, y + 160.0, 24.0, ENCRE);

    let c = &heros.competences;
    let lignes = [
        ("PV", format!("{:.0} / {:.0}", c.pv, heros.competences.pv_max)),
        ("XP", format!("{} / {}", heros.xp, heros.xp_max)),
        ("Force", heros.force_totale().to_string()),
        ("Défense", heros.defense_totale().to_string()),
        ("Portée", heros.portee_totale().to_string()),
        ("Vitesse d'attaque", heros.vitesse_attaque_totale().to_string()),
        ("Régénération", c.regeneration.to_string()),
        ("Élément", nom_element(&c.element).to_string()),
    ];
    for (i, (nom, valeur)) in lignes.iter().enumerate() {
        let ly = y + 300.0 + i as f32 * 36.0;
        if i % 2 == 0 {
            draw_rectangle(gx, ly - 24.0, 380.0, 36.0, CASE_CLAIRE);
        }
        draw_text(nom, gx + 10.0, ly, 24.0, ENCRE);
        let l = measure_text(valeur, None, 24, 1.0).width;
        draw_text(valeur, gx + 370.0 - l, ly, 24.0, rgb(140, 40, 30));
    }

    // ----- à droite : l'équipement porté (un clic le range dans le sac)
    let dx = x + 450.0;
    draw_text("Équipement", dx, y + 92.0, 26.0, ENCRE);
    let inventaire = &heros.inventaire;
    let mut info = None;
    for (i, (emplacement, equipement)) in places().iter().enumerate() {
        let cadre = cadre_equipement(i);
        let (ex, ey) = (cadre.x, cadre.y);
        let nom = nom_porte(partie, equipement);
        rectangle_arrondi(ex, ey, cadre.w, cadre.h, 8.0, CASE);
        if nom.is_some() && survole(&cadre) {
            draw_rectangle_lines(ex, ey, cadre.w, cadre.h, 3.0, rgb(200, 140, 40));
            info = Some(String::from("Clic : ranger dans le sac"));
        }
        draw_text(emplacement, ex + 8.0, ey + 17.0, 17.0, BOIS);
        let (texte, couleur) = match nom {
            Some(nom) => (nom, ENCRE),
            None => ("vide", rgb(150, 125, 95)),
        };
        draw_text(texte, ex + 8.0, ey + 37.0, 19.0, couleur);
    }

    // ----- à droite : le sac (un clic équipe l'objet, ou boit la potion)
    let sac = &inventaire.sac;
    draw_text(format!("Sac ({} / {})", sac.len(), TAILLE_MAX_SAC), dx, y + 244.0, 26.0, ENCRE);
    for i in 0..TAILLE_MAX_SAC {
        let cadre = cadre_sac(i);
        let (cx, cy) = (cadre.x, cadre.y);
        rectangle_arrondi(cx, cy, COTE_CASE, COTE_CASE, 8.0, CASE);
        let objet = match sac.get(i) {
            Some(objet) => objet,
            None => continue,
        };
        if survole(&cadre) {
            draw_rectangle_lines(cx, cy, COTE_CASE, COTE_CASE, 3.0, rgb(200, 140, 40));
            info = Some(format!("{} : {}", objet.nom(), description(objet)));
        }
        dessiner_icone(objet, cx + COTE_CASE / 2.0, cy + 26.0);
        // le nom en petit sous l'icône, sur deux lignes au plus
        for (n, ligne) in couper_en_lignes(&objet.nom(), COTE_CASE - 6.0, 13).iter().take(2).enumerate() {
            let l = measure_text(ligne, None, 13, 1.0).width;
            draw_text(ligne, cx + (COTE_CASE - l) / 2.0, cy + 56.0 + n as f32 * 12.0, 13.0, ENCRE);
        }
    }
    // en bas : l'objet survolé, sinon le résultat du dernier clic
    let bas = match &info {
        Some(texte) => texte.as_str(),
        None => message,
    };
    for (n, ligne) in couper_en_lignes(bas, 420.0, 18).iter().take(2).enumerate() {
        draw_text(ligne, dx, y + 594.0 + n as f32 * 18.0, 18.0, rgb(140, 40, 30));
    }

    let aide = "Clic : équiper, boire, ranger.  E ou Échap : fermer";
    let l = measure_text(aide, None, 20, 1.0).width;
    draw_text(aide, x + 30.0 + (380.0 - l) / 2.0, y + hauteur - 16.0, 20.0, BOIS);
}

/// Une petite icône dessinée selon le type d'objet, centrée sur (x, y).
fn dessiner_icone(objet: &Objet, x: f32, y: f32) {
    match objet {
        Objet::Potion(potion) => {
            let couleur = match potion {
                Potion::Soin => rgb(220, 50, 60),
                Potion::Force => rgb(240, 140, 40),
                Potion::Defense => rgb(60, 110, 220),
                Potion::Vitesse => rgb(80, 200, 90),
                Potion::Antidote(_) => rgb(170, 80, 200),
            };
            draw_rectangle(x - 4.0, y - 18.0, 8.0, 8.0, rgb(200, 220, 230)); // le goulot
            draw_rectangle(x - 5.0, y - 21.0, 10.0, 4.0, rgb(140, 90, 50)); // le bouchon
            draw_circle(x, y + 2.0, 13.0, rgb(200, 220, 230)); // le verre
            draw_circle(x, y + 4.0, 10.0, couleur); // le liquide
            draw_circle(x - 4.0, y - 2.0, 3.0, Color::new(1.0, 1.0, 1.0, 0.6)); // le reflet
        }
        Objet::Arme(Arme::Epee) => {
            draw_line(x - 13.0, y + 13.0, x + 13.0, y - 13.0, 5.0, rgb(200, 205, 215)); // la lame
            draw_line(x - 11.0, y + 3.0, x - 3.0, y + 11.0, 4.0, rgb(150, 100, 40)); // la garde
            draw_line(x - 13.0, y + 13.0, x - 18.0, y + 18.0, 4.0, rgb(90, 60, 30)); // la poignée
        }
        Objet::Arme(Arme::Hache) => {
            draw_line(x - 14.0, y + 18.0, x + 8.0, y - 14.0, 4.0, rgb(120, 78, 40)); // le manche
            // le fer, en demi-lune
            draw_triangle(vec2(x + 2.0, y - 18.0), vec2(x + 18.0, y - 2.0), vec2(x + 14.0, y - 16.0), rgb(200, 205, 215));
            draw_triangle(vec2(x + 2.0, y - 18.0), vec2(x + 18.0, y - 2.0), vec2(x + 4.0, y - 6.0), rgb(170, 175, 190));
        }
        Objet::Arme(Arme::Lance) => {
            draw_line(x - 18.0, y + 18.0, x + 10.0, y - 10.0, 3.0, rgb(120, 78, 40)); // la hampe
            draw_triangle(vec2(x + 19.0, y - 19.0), vec2(x + 6.0, y - 12.0), vec2(x + 12.0, y - 6.0), rgb(200, 205, 215)); // la pointe
        }
        Objet::Armure(armure) => {
            let couleur = match armure.type_armure {
                TypeArmure::Ecuyer => rgb(150, 100, 60),
                TypeArmure::Chevalier => rgb(170, 175, 190),
                TypeArmure::Royale => rgb(230, 190, 60),
            };
            // un écusson : un carré et une pointe vers le bas
            draw_rectangle(x - 14.0, y - 16.0, 28.0, 18.0, couleur);
            draw_triangle(vec2(x - 14.0, y + 2.0), vec2(x + 14.0, y + 2.0), vec2(x, y + 18.0), couleur);
            draw_line(x, y - 14.0, x, y + 14.0, 2.0, Color::new(0.0, 0.0, 0.0, 0.25));
        }
    }
}
