use super::*;

/// Assombrit doucement les bords de l'écran (effet "vignette").
pub fn creer_vignette() -> Texture2D {
    let n = 128;
    let mut image = Image::gen_image_color(n, n, Color::new(0.0, 0.0, 0.0, 0.0));
    for y in 0..n {
        for x in 0..n {
            let dx = (x as f32 + 0.5) / n as f32 * 2.0 - 1.0;
            let dy = (y as f32 + 0.5) / n as f32 * 2.0 - 1.0;
            let d = (dx * dx + dy * dy).sqrt();
            let a = ((d - 0.75) / 0.7).clamp(0.0, 1.0);
            image.set_pixel(x as u32, y as u32, Color::new(0.0, 0.0, 0.05, a * a * 0.55));
        }
    }
    let texture = Texture2D::from_image(&image);
    texture.set_filter(FilterMode::Linear);
    texture
}

/// Rectangle aux coins arrondis.
pub fn rectangle_arrondi(x: f32, y: f32, l: f32, h: f32, r: f32, c: Color) {
    draw_rectangle(x + r, y, l - 2.0 * r, h, c);
    draw_rectangle(x, y + r, l, h - 2.0 * r, c);
    draw_circle(x + r, y + r, r, c);
    draw_circle(x + l - r, y + r, r, c);
    draw_circle(x + r, y + h - r, r, c);
    draw_circle(x + l - r, y + h - r, r, c);
}

/// Texte avec une petite ombre dessous, plus lisible sur la carte.
pub fn texte_ombre(texte: &str, x: f32, y: f32, taille_police: f32, c: Color) {
    draw_text(texte, x + 2.0, y + 2.0, taille_police, Color::new(0.0, 0.0, 0.0, 0.6 * c.a));
    draw_text(texte, x, y, taille_police, c);
}

/// Portrait d'un personnage : la tête et les épaules de son image de face, agrandies.
pub fn dessiner_portrait(perso: &Perso, x: f32, y: f32, cote: f32) {
    dessiner_tete(&perso.images[0][0], Some(Rect::new(0.0, 0.0, 16.0, 16.0)), x, y, cote);
}

/// Une image (ou le morceau `source` d'une image) agrandie dans un carré de `cote` pixels.
pub fn dessiner_tete(image: &Texture2D, source: Option<Rect>, x: f32, y: f32, cote: f32) {
    let params = DrawTextureParams { dest_size: Some(vec2(cote, cote)), source, ..Default::default() };
    draw_texture_ex(image, x, y, WHITE, params);
}

/// Une barre de jauge (PV, XP) avec son fond et son reflet.
pub fn jauge(x: f32, y: f32, largeur: f32, part: f32, couleur: Color) {
    rectangle_arrondi(x, y, largeur, 12.0, 6.0, Color::new(0.0, 0.0, 0.0, 0.55));
    let rempli = (largeur - 4.0) * part.clamp(0.0, 1.0);
    if rempli > 8.0 {
        rectangle_arrondi(x + 2.0, y + 2.0, rempli, 8.0, 4.0, couleur);
        draw_rectangle(x + 6.0, y + 3.0, rempli - 8.0, 2.0, Color::new(1.0, 1.0, 1.0, 0.35));
    }
}

/// En haut à gauche : portrait, nom, niveau, PV, XP, lieu et position.
pub fn dessiner_infos(partie: &Partie, tuiles: &Tuiles, affichage: &Affichage) {
    let heros = &partie.heros;
    let titre = partie.personnage.titre();
    let lieu = nom_du_lieu(affichage);
    let position = texte_position(partie);
    let largeur_texte = (measure_text(&heros.nom, None, 30, 1.0).width + 8.0 + measure_text(titre, None, 20, 1.0).width)
        .max(measure_text(lieu, None, 20, 1.0).width)
        .max(measure_text(&position, None, 18, 1.0).width);
    let largeur = (92.0 + largeur_texte + 16.0).max(360.0);
    rectangle_arrondi(10.0, 10.0, largeur, 118.0, 12.0, Color::new(0.06, 0.07, 0.12, 0.78));
    draw_circle(54.0, 54.0, 36.0, rgb(232, 190, 80));
    draw_circle(54.0, 54.0, 33.0, rgb(70, 40, 36));
    for habit in tenue(tuiles, partie.personnage, heros) {
        dessiner_portrait(habit, 24.0, 24.0, 60.0);
    }
    let niveau = format!("{}", heros.niveau);
    rectangle_arrondi(36.0, 84.0, 36.0, 24.0, 8.0, rgb(232, 190, 80));
    let l = measure_text(&niveau, None, 22, 1.0).width;
    draw_text(&niveau, 54.0 - l / 2.0, 102.0, 22.0, rgb(40, 28, 20));
    if heros.points_competence > 0 {
        let pulse = 1.0 + 0.12 * (affichage.temps * 5.0).sin();
        draw_circle(82.0, 24.0, 13.0 * pulse, rgb(255, 214, 90));
        let points = format!("+{}", heros.points_competence);
        let l = measure_text(&points, None, 18, 1.0).width;
        draw_text(&points, 82.0 - l / 2.0, 30.0, 18.0, rgb(40, 28, 20));
    }

    texte_ombre(&heros.nom, 102.0, 38.0, 30.0, WHITE);
    let l = measure_text(&heros.nom, None, 30, 1.0).width;
    texte_ombre(titre, 110.0 + l, 38.0, 20.0, rgb(232, 190, 80));
    jauge(102.0, 48.0, 250.0, heros.competences.pv / heros.competences.pv_max, rgb(220, 64, 64));
    let pv = format!("{:.0} / {:.0}", heros.competences.pv, heros.competences.pv_max);
    texte_ombre(&pv, 110.0, 59.0, 16.0, WHITE);
    jauge(102.0, 66.0, 250.0, heros.xp as f32 / heros.xp_max.max(1) as f32, rgb(240, 200, 70));
    texte_ombre(lieu, 102.0, 98.0, 20.0, rgb(255, 232, 150));
    texte_ombre(&position, 102.0, 118.0, 18.0, rgb(200, 200, 210));
    if affichage.panneau == Panneau::Aucun {
        dessiner_commandes(10.0 + largeur);
    }
}

/// Le rappel des commandes en haut à droite, ou sous le cadre du joueur (qui finit en `bord`) si la fenêtre est étroite.
pub fn dessiner_commandes(bord: f32) {
    let lignes = ["Clic G : arme     Clic D : sort     F : monture", "A : carte     E : inventaire     C : compétences"];
    let largeurs = lignes.map(|ligne| measure_text(ligne, None, 18, 1.0).width);
    let largeur = largeurs[0].max(largeurs[1]) + 24.0;
    let droite = screen_width() - largeur - 10.0;
    let (x, y) = if droite > bord + 10.0 { (droite, 10.0) } else { (10.0, 138.0) };
    rectangle_arrondi(x, y, largeur, 52.0, 10.0, Color::new(0.06, 0.07, 0.12, 0.6));
    for (n, ligne) in lignes.iter().enumerate() {
        draw_text(ligne, x + (largeur - largeurs[n]) / 2.0, y + 21.0 + 21.0 * n as f32, 18.0, Color::new(1.0, 1.0, 1.0, 0.9));
    }
}

/// Le nom du lieu, ou un texte vide si on ne le connaît pas encore.
pub fn nom_du_lieu(affichage: &Affichage) -> &'static str {
    match affichage.lieu {
        Some(lieu) => lieu.nom(),
        None => "",
    }
}

/// Le nom du lieu en grand au milieu de l'écran quand on y entre.
pub fn dessiner_bandeau_biome(affichage: &Affichage) {
    let t = affichage.age_biome;
    let nom = nom_du_lieu(affichage);
    if t > 3.0 || nom.is_empty() {
        return;
    }
    let opacite = (t / 0.4).min(1.0).min((3.0 - t) / 0.7);
    let y = screen_height() * 0.28;
    let largeur = screen_width();
    draw_rectangle(0.0, y - 46.0, largeur, 70.0, Color::new(0.0, 0.0, 0.0, 0.45 * opacite));
    draw_rectangle(largeur * 0.2, y - 44.0, largeur * 0.6, 2.0, Color::new(1.0, 0.85, 0.45, opacite));
    draw_rectangle(largeur * 0.2, y + 20.0, largeur * 0.6, 2.0, Color::new(1.0, 0.85, 0.45, opacite));
    let mesure = measure_text(nom, None, 52, 1.0);
    texte_ombre(nom, (largeur - mesure.width) / 2.0, y + 6.0, 52.0, Color::new(1.0, 0.95, 0.8, opacite));
}

/// Coupe un texte en lignes qui tiennent dans une largeur donnée.
pub fn couper_en_lignes(texte: &str, largeur_max: f32, taille_police: u16) -> Vec<String> {
    let mut lignes = Vec::new();
    let mut ligne = String::new();
    for mot in texte.split_whitespace() {
        let essai = if ligne.is_empty() { String::from(mot) } else { format!("{} {}", ligne, mot) };
        if measure_text(&essai, None, taille_police, 1.0).width > largeur_max && !ligne.is_empty() {
            lignes.push(ligne);
            ligne = String::from(mot);
        } else {
            ligne = essai;
        }
    }
    if !ligne.is_empty() {
        lignes.push(ligne);
    }
    lignes
}

/// Sépare "Matteo : Salut !" en ("Matteo", "Salut !").
pub fn separer_nom(message: &str) -> (&str, &str) {
    match message.find(" : ") {
        Some(pos) if pos < 28 && !message[..pos].contains('.') => (&message[..pos], &message[pos + 3..]),
        _ => ("", message),
    }
}

/// La boîte de dialogue en bas de l'écran.
pub fn duree_lecture(affichage: &Affichage) -> f32 {
    let (_, texte) = separer_nom(&affichage.message);
    texte.chars().count() as f32 / 45.0 + 4.0
}

/// La boîte de dialogue est-elle à l'écran ?
pub fn dialogue_ouvert(affichage: &Affichage) -> bool {
    !affichage.message.is_empty() && affichage.age_message <= duree_lecture(affichage)
}

/// La boîte de dialogue en bas de l'écran.
pub fn dessiner_dialogue(tuiles: &Tuiles, affichage: &Affichage) {
    let (nom, texte) = separer_nom(&affichage.message);
    let duree_lecture = duree_lecture(affichage);
    if !dialogue_ouvert(affichage) {
        return;
    }
    let total = texte.chars().count() as f32;
    let opacite = ((duree_lecture - affichage.age_message) / 0.4).min(1.0);
    let marge = 18.0;
    let hauteur = 136.0;
    let x = marge;
    let y = screen_height() - hauteur - marge;
    let largeur = screen_width() - 2.0 * marge;

    rectangle_arrondi(x, y, largeur, hauteur, 14.0, Color::new(0.16, 0.2, 0.36, opacite));
    rectangle_arrondi(x + 5.0, y + 5.0, largeur - 10.0, hauteur - 10.0, 10.0, Color::new(0.35, 0.5, 0.82, opacite));
    rectangle_arrondi(x + 9.0, y + 9.0, largeur - 18.0, hauteur - 18.0, 8.0, Color::new(0.98, 0.98, 0.97, opacite));

    let mut gauche = x + 30.0;
    if !nom.is_empty() {
        rectangle_arrondi(x + 22.0, y + 20.0, 96.0, 96.0, 8.0, Color::new(0.82, 0.88, 0.96, opacite));
        if nom.contains("Matteo") {
            dessiner_portrait(&tuiles.matteo, x + 26.0, y + 22.0, 88.0);
        } else if nom == "Maëlys" {
            dessiner_tete(&tuiles.portrait_maelys, None, x + 26.0, y + 22.0, 88.0);
        } else if nom == "Pimprenelle" {
            dessiner_tete(&tuiles.portrait_pimprenelle, None, x + 26.0, y + 22.0, 88.0);
        } else {
            dessiner_portrait(&tuiles.villageois[numero_villageois(nom)], x + 26.0, y + 22.0, 88.0);
        }
        gauche = x + 136.0;
        draw_text(nom, gauche, y + 44.0, 30.0, Color::new(0.85, 0.3, 0.2, opacite));
    }

    let taille_police = 28;
    let haut_texte = if nom.is_empty() { y + 48.0 } else { y + 76.0 };
    let lignes = couper_en_lignes(texte, x + largeur - gauche - 40.0, taille_police);
    let mut reste = affichage.lettres as usize;
    for (i, ligne) in lignes.iter().take(3).enumerate() {
        let n = ligne.chars().count().min(reste);
        let morceau: String = ligne.chars().take(n).collect();
        reste = reste.saturating_sub(n + 1);
        draw_text(&morceau, gauche, haut_texte + i as f32 * 30.0, taille_police as f32, Color::new(0.2, 0.2, 0.25, opacite));
    }
    if affichage.lettres >= total && (affichage.temps * 3.0) as i32 % 2 == 0 {
        let fx = x + largeur - 40.0;
        let fy = y + hauteur - 34.0;
        draw_triangle(vec2(fx, fy), vec2(fx + 16.0, fy), vec2(fx + 8.0, fy + 10.0), Color::new(0.85, 0.2, 0.2, opacite));
    }
}

/// Un flash rouge sur les bords de l'écran quand le héros vient d'être blessé.
pub fn dessiner_blessure(affichage: &Affichage) {
    if affichage.age_blessure >= DUREE_BLESSURE {
        return;
    }
    let alpha = 0.35 * (1.0 - affichage.age_blessure / DUREE_BLESSURE);
    let rouge = Color::new(0.85, 0.05, 0.05, alpha);
    let (l, h) = (screen_width(), screen_height());
    let bord = 40.0;
    draw_rectangle(0.0, 0.0, l, bord, rouge);
    draw_rectangle(0.0, h - bord, l, bord, rouge);
    draw_rectangle(0.0, bord, bord, h - 2.0 * bord, rouge);
    draw_rectangle(l - bord, bord, bord, h - 2.0 * bord, rouge);
}

/// Montée de niveau : des anneaux dorés et des étincelles autour du héros, et « Niveau N ! » en grand au-dessus.
pub fn dessiner_montee_niveau(partie: &Partie, affichage: &Affichage) {
    if affichage.age_niveau >= DUREE_NIVEAU {
        return;
    }
    let t = affichage.age_niveau;
    let opacite = ((DUREE_NIVEAU - t) / 0.6).min(1.0);
    let or = |a: f32| Color::new(1.0, 0.84, 0.35, a * opacite);
    let (cx, cy) = centre_du_heros(partie, affichage);

    for n in 0..3 {
        let age = t - n as f32 * 0.25;
        if (0.0..1.0).contains(&age) {
            draw_circle_lines(cx, cy, 10.0 + age * 90.0, 4.0 * (1.0 - age), or(1.0 - age));
        }
    }
    for n in 0..14 {
        let angle = n as f32 * std::f32::consts::TAU / 14.0 + t * 1.5;
        let rayon = 26.0 + 10.0 * (t * 3.0 + n as f32).sin();
        let monte = (t * 60.0 + n as f32 * 7.0) % 70.0;
        draw_circle(cx + angle.cos() * rayon, cy + 20.0 - monte, 2.5, or(1.0 - monte / 70.0));
    }

    let grossit = (t / 0.25).min(1.0);
    let taille = 30.0 + 24.0 * grossit;
    let titre = format!("Niveau {} !", partie.heros.niveau);
    let l = measure_text(&titre, None, taille as u16, 1.0).width;
    texte_ombre(&titre, cx - l / 2.0, cy - 70.0 - 20.0 * grossit, taille, or(1.0));
    let sous_titre = "+1 point de compétence (C)";
    let l = measure_text(sous_titre, None, 22, 1.0).width;
    texte_ombre(sous_titre, cx - l / 2.0, cy - 58.0, 22.0, Color::new(1.0, 1.0, 1.0, opacite));
}

/// Après un coup de molette : les quatre éléments en bas de l'écran, celui des sortilèges en grand.
pub fn dessiner_choix_element(partie: &Partie, affichage: &Affichage) {
    if affichage.age_choix_element >= DUREE_CHOIX_ELEMENT {
        return;
    }
    let reste = DUREE_CHOIX_ELEMENT - affichage.age_choix_element;
    let opacite = (reste / 0.4).min(1.0);
    let ecart = 64.0;
    let largeur = ecart * ELEMENTS.len() as f32 + 24.0;
    let hauteur = 96.0;
    let x = (screen_width() - largeur) / 2.0;
    let bas = if dialogue_ouvert(affichage) { screen_height() - 136.0 - 18.0 - 12.0 } else { screen_height() - 18.0 };
    let y = bas - hauteur;
    rectangle_arrondi(x, y, largeur, hauteur, 14.0, Color::new(0.06, 0.07, 0.12, 0.8 * opacite));

    let choisi = numero_element(&partie.element_sort);
    for (i, element) in ELEMENTS.iter().enumerate() {
        let cx = x + 12.0 + ecart * (i as f32 + 0.5);
        let cy = y + 38.0;
        let (coeur, halo) = couleurs_element(element);
        let avec = |c: Color, a: f32| Color::new(c.r, c.g, c.b, a * opacite);
        if i == choisi {
            let pulse = 1.0 + 0.08 * (affichage.temps * 8.0).sin();
            draw_circle(cx, cy, 26.0 * pulse, avec(halo, 0.3));
            draw_circle(cx, cy, 18.0, avec(halo, 1.0));
            draw_circle(cx, cy, 11.0, avec(coeur, 1.0));
            draw_circle_lines(cx, cy, 21.0, 2.0, avec(WHITE, 0.9));
        } else {
            draw_circle(cx, cy, 11.0, avec(halo, 0.55));
            draw_circle(cx, cy, 6.0, avec(coeur, 0.55));
        }
    }
    let nom = format!("Sort : {}", nom_element(&partie.element_sort));
    let l = measure_text(&nom, None, 22, 1.0).width;
    texte_ombre(&nom, (screen_width() - l) / 2.0, y + hauteur - 12.0, 22.0, Color::new(1.0, 1.0, 1.0, opacite));
}
