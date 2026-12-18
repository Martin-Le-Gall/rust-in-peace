use super::*;

/// Couleur d'une case sur la petite carte.
pub fn couleur_minicarte(case: Case) -> Color {
    match case {
        Case::Herbe | Case::Champ | Case::Lampadaire => rgb(120, 192, 88),
        Case::Arbre => rgb(48, 120, 56),
        Case::Chemin | Case::Pont | Case::Ponton => rgb(214, 184, 128),
        Case::Riviere | Case::Oasis => rgb(72, 144, 224),
        Case::Eau => rgb(48, 104, 200),
        Case::Sable | Case::Cactus | Case::Palmier | Case::Tente => rgb(238, 212, 148),
        Case::Plage => rgb(248, 232, 184),
        Case::Neige => rgb(240, 246, 255),
        Case::Rocher => rgb(128, 124, 132),
        Case::Sapin => rgb(40, 104, 80),
        Case::LacGele => rgb(168, 212, 240),
        Case::Mur | Case::Porte | Case::Maison => rgb(208, 72, 56),
        Case::Parquet | Case::MurInterieur | Case::Meuble | Case::Paillasson => rgb(48, 104, 200),
        Case::Donjon | Case::EntreeDonjon => rgb(90, 60, 110),
        Case::Tapis | Case::Trone | Case::Torche | Case::Sortie => rgb(188, 184, 172),
        Case::Rempart => rgb(60, 56, 70),
        Case::Dalle => rgb(188, 184, 172),
        Case::Cloture | Case::Puits | Case::Ruine | Case::Phare => rgb(150, 130, 110),
        Case::Arene => rgb(255, 110, 40),
        Case::MurArene => rgb(214, 208, 202),
        Case::PorteArene => rgb(255, 150, 60),
        Case::Lave => rgb(230, 80, 20),
    }
}

/// Fabrique une fois pour toutes une image de la carte entière (1 pixel par case).
pub fn creer_minicarte(carte: &Carte) -> Texture2D {
    let mut image = Image::gen_image_color(carte.largeur() as u16, carte.hauteur() as u16, BLACK);
    for y in 0..carte.hauteur() as i32 {
        for x in 0..carte.largeur() as i32 {
            if let Some(case) = carte.case(Position { x, y }) {
                image.set_pixel(x as u32, y as u32, couleur_minicarte(case));
            }
        }
    }
    let texture = Texture2D::from_image(&image);
    texture.set_filter(FilterMode::Nearest);
    texture
}

/// La carte du monde (touche A) : la zone visible, les lieux importants, et le héros avec son nom et sa position.
pub fn dessiner_minicarte(minicarte: &Texture2D, partie: &Partie, tuiles: &Tuiles, affichage: &Affichage) {
    let carte = &partie.carte;
    let echelle = (screen_width() * 0.62) / carte.largeur() as f32;
    let largeur = carte.largeur() as f32 * echelle;
    let hauteur = carte.hauteur() as f32 * echelle;
    let x = (screen_width() - largeur) / 2.0;
    let y = (screen_height() - hauteur) / 2.0 - 10.0;
    let point = |position: Position| (x + (position.x as f32 + 0.5) * echelle, y + (position.y as f32 + 0.5) * echelle);

    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.0, 0.6));
    let titre = "Carte du monde";
    let l = measure_text(titre, None, 40, 1.0).width;
    texte_ombre(titre, (screen_width() - l) / 2.0, y - 34.0, 40.0, rgb(250, 228, 168));
    rectangle_arrondi(x - 14.0, y - 14.0, largeur + 28.0, hauteur + 28.0, 12.0, rgb(92, 64, 40));
    rectangle_arrondi(x - 8.0, y - 8.0, largeur + 16.0, hauteur + 16.0, 8.0, rgb(232, 212, 168));
    draw_texture_ex(minicarte, x, y, WHITE, taille(largeur, hauteur));

    let lieux = [
        (carte.corne, "Corné"),
        (carte.soulaire, "Soulaire"),
        (carte.arene, "Citadelle de l'ESEO"),
        (carte.tours[0], NOMS_DES_TOURS[0]),
        (carte.tours[1], NOMS_DES_TOURS[1]),
        (carte.tours[2], NOMS_DES_TOURS[2]),
    ];
    for (position, nom) in lieux {
        let (px, py) = point(position);
        draw_circle(px, py, 4.0, rgb(40, 28, 24));
        draw_circle(px, py, 2.5, rgb(250, 228, 168));
        texte_ombre(nom, px + 7.0, py - 5.0, 16.0, rgb(255, 248, 230));
    }

    let camera = camera(affichage, carte);
    draw_rectangle_lines(x + camera.0 * echelle, y + camera.1 * echelle, VUE_LARGEUR as f32 * echelle, VUE_HAUTEUR as f32 * echelle, 2.0, WHITE);

    let heros = partie.position_dans_le_monde();
    let (hx, hy) = point(heros);
    let pulsation = 0.5 + 0.5 * (affichage.temps * 5.0).sin();
    draw_circle_lines(hx, hy, 7.0 + 6.0 * pulsation, 2.0, Color::new(0.95, 0.2, 0.2, 1.0 - 0.6 * pulsation));
    draw_circle(hx, hy, 5.0, WHITE);
    draw_circle(hx, hy, 3.5, rgb(230, 40, 40));
    if let Some(compagnon) = &partie.compagnon {
        let (cx, cy) = point(compagnon.heros.position);
        draw_circle(cx, cy, 5.0, WHITE);
        draw_circle(cx, cy, 3.5, rgb(40, 110, 230));
        texte_ombre(compagnon.personnage.nom(), cx + 9.0, cy + 5.0, 18.0, rgb(150, 200, 255));
    }
    let etiquette = format!("{}  ({}, {})", partie.heros.nom, heros.x, heros.y);
    let l = measure_text(&etiquette, None, 18, 1.0).width;
    let ex = (hx - (l + 40.0) / 2.0).clamp(x, x + largeur - l - 40.0);
    let ey = if hy - y > 50.0 { hy - 46.0 } else { hy + 14.0 };
    rectangle_arrondi(ex, ey, l + 40.0, 32.0, 8.0, Color::new(0.08, 0.06, 0.1, 0.88));
    for habit in tenue(tuiles, partie.personnage, &partie.heros) {
        dessiner_portrait(habit, ex + 4.0, ey + 2.0, 28.0);
    }
    texte_ombre(&etiquette, ex + 34.0, ey + 22.0, 18.0, WHITE);

    let aide = "A ou Échap pour fermer";
    let l = measure_text(aide, None, 22, 1.0).width;
    texte_ombre(aide, (screen_width() - l) / 2.0, y + hauteur + 46.0, 22.0, Color::new(1.0, 1.0, 1.0, 0.8));
}
