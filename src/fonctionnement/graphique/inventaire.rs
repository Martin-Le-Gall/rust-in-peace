use macroquad::color::{Color, WHITE};
use macroquad::math::Rect;
use macroquad::shapes::{draw_rectangle, draw_rectangle_lines};
use macroquad::text::{draw_text, measure_text};
use macroquad::texture::{draw_texture_ex, Texture2D};

use super::fenetre::{coin, dessiner_parchemin, dessiner_voile, ecrire_centre, survole, BOIS, CASE_CLAIRE, ENCRE};
use super::{couper_en_lignes, numero_armure, rectangle_arrondi, rgb, taille, tenue, Tuiles};
use crate::arsenal::elements::nom_element;
use crate::arsenal::inventaire::{Equipement, TAILLE_MAX_SAC};
use crate::arsenal::objets::{Arme, Armure, Effet, Emplacement, Objet, Potion};
use crate::mode_de_jeu::deplacement::Action;
use crate::mode_de_jeu::parties::Partie;

const CASE: Color = Color::new(0.80, 0.72, 0.56, 1.0);

const COLONNES: usize = 5;
const COTE_CASE: f32 = 78.0;
const COTE_ICONE: f32 = 40.0;

const LARGEUR: f32 = 888.0;
const HAUTEUR: f32 = 620.0;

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
    let (x, y) = coin(LARGEUR, HAUTEUR);
    Rect::new(x + 450.0 + (i % 2) as f32 * 205.0, y + 104.0 + (i / 2) as f32 * 52.0, 195.0, 44.0)
}

/// Le cadre de la case numéro `i` du sac.
fn cadre_sac(i: usize) -> Rect {
    let (x, y) = coin(LARGEUR, HAUTEUR);
    let cx = x + 450.0 + (i % COLONNES) as f32 * (COTE_CASE + 4.0);
    let cy = y + 256.0 + (i / COLONNES) as f32 * (COTE_CASE + 4.0);
    Rect::new(cx, cy, COTE_CASE, COTE_CASE)
}

/// Ce que fait un clic à l'endroit de la souris : équiper ou boire un objet du sac, ou ranger une pièce portée.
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

/// L'image de ce qui est porté à cette place (`None` si elle est vide).
fn icone_portee<'a>(partie: &Partie, tuiles: &'a Tuiles, equipement: &Equipement) -> Option<&'a Texture2D> {
    let inventaire = &partie.heros.inventaire;
    let piece = match equipement {
        Equipement::Arme => return inventaire.arme.as_ref().map(|arme| icone_arme(tuiles, arme)),
        Equipement::Armure(Emplacement::Casque) => &inventaire.casque,
        Equipement::Armure(Emplacement::Bustier) => &inventaire.bustier,
        Equipement::Armure(Emplacement::Jambiere) => &inventaire.jambiere,
    };
    piece.as_ref().map(|armure| icone_armure(tuiles, armure))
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
            Effet::Guerison => String::from("Guérit l'état de cet élément"),
        },
    }
}

/// Dessine tout l'écran d'inventaire par-dessus le jeu, avec le résultat du dernier clic.
pub fn dessiner(partie: &Partie, tuiles: &Tuiles, message: &str) {
    let heros = &partie.heros;
    let (x, y) = coin(LARGEUR, HAUTEUR);

    dessiner_voile();
    dessiner_parchemin(LARGEUR, HAUTEUR, BOIS);
    ecrire_centre("Inventaire", x + LARGEUR / 2.0, y + 44.0, 40, ENCRE);
    draw_rectangle(x + 30.0, y + 58.0, LARGEUR - 60.0, 2.0, BOIS);

    let gx = x + 30.0;
    rectangle_arrondi(gx, y + 76.0, 150.0, 190.0, 10.0, rgb(120, 170, 90));
    for habit in tenue(tuiles, partie.personnage, heros) {
        draw_texture_ex(&habit.images[0][0], gx + 11.0, y + 88.0, WHITE, taille(128.0, 176.0));
    }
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
        let gauche = match icone_portee(partie, tuiles, equipement) {
            Some(image) => {
                draw_texture_ex(image, ex + 3.0, ey + 2.0, WHITE, taille(COTE_ICONE, COTE_ICONE));
                ex + COTE_ICONE + 7.0
            }
            None => ex + 8.0,
        };
        draw_text(emplacement, gauche, ey + 17.0, 17.0, BOIS);
        let (texte, couleur) = match nom {
            Some(nom) => (nom, ENCRE),
            None => ("vide", rgb(150, 125, 95)),
        };
        draw_text(texte, gauche, ey + 36.0, 15.0, couleur);
    }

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
        draw_texture_ex(icone(tuiles, objet), cx + (COTE_CASE - COTE_ICONE) / 2.0, cy + 4.0, WHITE, taille(COTE_ICONE, COTE_ICONE));
        for (n, ligne) in couper_en_lignes(&objet.nom(), COTE_CASE - 6.0, 13).iter().take(2).enumerate() {
            let l = measure_text(ligne, None, 13, 1.0).width;
            draw_text(ligne, cx + (COTE_CASE - l) / 2.0, cy + 56.0 + n as f32 * 12.0, 13.0, ENCRE);
        }
    }
    let bas = match &info {
        Some(texte) => texte.as_str(),
        None => message,
    };
    for (n, ligne) in couper_en_lignes(bas, 420.0, 18).iter().take(2).enumerate() {
        draw_text(ligne, dx, y + 594.0 + n as f32 * 18.0, 18.0, rgb(140, 40, 30));
    }

    let aide = "Clic : équiper, boire, ranger.  E ou Échap : fermer";
    ecrire_centre(aide, x + 220.0, y + HAUTEUR - 16.0, 20, BOIS);
}

/// L'image d'un objet du sac.
fn icone<'a>(tuiles: &'a Tuiles, objet: &Objet) -> &'a Texture2D {
    let images = &tuiles.objets;
    match objet {
        Objet::Potion(Potion::Soin) => &images.potion_soin,
        Objet::Potion(Potion::Force) => &images.potion_force,
        Objet::Potion(Potion::Defense) => &images.potion_defense,
        Objet::Potion(Potion::Vitesse) => &images.potion_vitesse,
        Objet::Potion(Potion::Antidote(_)) => &images.potion_antidote,
        Objet::Arme(arme) => icone_arme(tuiles, arme),
        Objet::Armure(armure) => icone_armure(tuiles, armure),
    }
}

/// L'image d'une arme.
fn icone_arme<'a>(tuiles: &'a Tuiles, arme: &Arme) -> &'a Texture2D {
    match arme {
        Arme::Epee => &tuiles.objets.epee,
        Arme::Hache => &tuiles.objets.hache,
        Arme::Lance => &tuiles.objets.lance,
    }
}

/// L'image d'une pièce d'armure.
fn icone_armure<'a>(tuiles: &'a Tuiles, armure: &Armure) -> &'a Texture2D {
    let modeles = match armure.emplacement {
        Emplacement::Casque => &tuiles.objets.casques,
        Emplacement::Bustier => &tuiles.objets.bustiers,
        Emplacement::Jambiere => &tuiles.objets.jambieres,
    };
    &modeles[numero_armure(&armure.type_armure)]
}
