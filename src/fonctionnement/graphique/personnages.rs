use super::*;

/// Numéro d'un biome : 0 Forêt, 1 Désert, 2 Mer, 3 Montagne.
pub fn numero_biome(biome: &Biome) -> usize {
    match biome {
        Biome::Foret => 0,
        Biome::Desert => 1,
        Biome::Mer => 2,
        Biome::Montagne => 3,
    }
}

/// Le villageois qui correspond à un nom (toujours le même pour un même nom).
pub fn numero_villageois(nom: &str) -> usize {
    let mut somme = 0;
    for c in nom.chars() {
        somme += c as usize;
    }
    somme % 5
}

/// Retrouve la situation de Matteo à partir de son premier message.
pub fn situation_de_matteo(pnj: &Pnj) -> Option<SituationMatteo> {
    let premier = pnj.messages.first()?;
    SITUATIONS_MATTEO.into_iter().find(|situation| situation.messages().first() == Some(&premier.as_str()))
}

/// Un PNJ : un villageois selon son nom, ou Matteo dans sa situation loufoque.
pub fn dessiner_pnj(tuiles: &Tuiles, pnj: &Pnj, px: f32, py: f32, pas: usize, rebond: f32, temps: f32) {
    if pnj.nom != "Matteo" {
        ombre(px, py, 14.0);
        poser(&tuiles.villageois[numero_villageois(&pnj.nom)].images[0][pas], px, py, -2.0 + rebond.min(0.0), false);
        return;
    }
    let matteo = &tuiles.matteo;
    match situation_de_matteo(pnj) {
        Some(SituationMatteo::CoinceDansUnArbre) => {
            ombre(px, py, 20.0);
            poser(&tuiles.arbre[0], px, py, 0.0, false);
            let params = DrawTextureParams {
                dest_size: Some(vec2(16.0 * ECHELLE, 15.0 * ECHELLE)),
                source: Some(Rect::new(0.0, 0.0, 16.0, 15.0)),
                ..Default::default()
            };
            draw_texture_ex(&matteo.images[0][0], px, py - 13.0 * ECHELLE, WHITE, params);
        }
        Some(SituationMatteo::VendeurDeCailloux) => {
            ombre(px, py, 14.0);
            poser(&matteo.images[0][pas], px, py, -9.0 * ECHELLE, false);
            poser(&tuiles.etal, px, py, -2.0, false);
        }
        Some(SituationMatteo::DuelAvecUnPingouin) => {
            let cx = px + TAILLE_CASE / 2.0;
            let sol = py + TAILLE_CASE - 4.0 * ECHELLE;
            let bond = (temps * 1.3).fract();
            let hauteur_saut = (bond * std::f32::consts::PI).sin() * 11.0 * ECHELLE;
            let ecrase = if bond < 0.12 { ECHELLE } else { 0.0 };
            draw_ellipse(cx, sol + ECHELLE, 13.0 * ECHELLE, 3.5 * ECHELLE, 0.0, Color::new(0.35, 0.45, 0.6, 0.3));
            poser_allonge(&matteo.images[0][0], cx, sol - 3.0 * ECHELLE + ecrase);
            let gigote = if (temps * 8.0).sin() > 0.0 { ECHELLE } else { 0.0 };
            draw_rectangle(cx + 10.0 * ECHELLE, sol - 5.0 * ECHELLE - gigote, 2.0 * ECHELLE, 2.0 * ECHELLE, rgb(40, 30, 30));
            draw_rectangle(cx + 10.0 * ECHELLE, sol - 2.0 * ECHELLE + gigote, 2.0 * ECHELLE, 2.0 * ECHELLE, rgb(40, 30, 30));
            let ombre_pingouin = 5.0 * ECHELLE * (1.0 - hauteur_saut / (16.0 * ECHELLE));
            draw_ellipse(cx + 2.0 * ECHELLE, sol - 3.0 * ECHELLE, ombre_pingouin, ombre_pingouin * 0.35, 0.0, Color::new(0.0, 0.0, 0.0, 0.25));
            let image = if bond < 0.12 || bond > 0.88 { 0 } else { 1 };
            poser(&tuiles.pingouin[image], px + 2.0 * ECHELLE, py, -9.0 * ECHELLE + ecrase - hauteur_saut, false);
            if bond < 0.2 {
                let r = (0.2 - bond) * 30.0 * ECHELLE;
                for k in 0..6 {
                    let angle = k as f32 * 1.05 + 0.3;
                    let (ex, ey) = (cx + 2.0 * ECHELLE + angle.cos() * r * 1.4, sol - 4.0 * ECHELLE + angle.sin() * r * 0.5);
                    draw_rectangle(ex, ey, 2.0 * ECHELLE, 2.0 * ECHELLE, Color::new(0.95, 0.98, 1.0, 0.9));
                }
            }
            for k in 0..3 {
                let angle = temps * 4.0 + k as f32 * 2.09;
                let (ex, ey) = (cx - 10.0 * ECHELLE + angle.cos() * 5.0 * ECHELLE, sol - 9.0 * ECHELLE + angle.sin() * 1.5 * ECHELLE);
                draw_rectangle(ex, ey, ECHELLE, ECHELLE, rgb(255, 230, 80));
                draw_rectangle(ex - ECHELLE, ey + ECHELLE, 3.0 * ECHELLE, ECHELLE, rgb(255, 230, 80));
                draw_rectangle(ex, ey + 2.0 * ECHELLE, ECHELLE, ECHELLE, rgb(255, 230, 80));
            }
        }
        Some(SituationMatteo::PerduDansLeDesert) => {
            let gauche = px - 9.0 * ECHELLE;
            let haut_serviette = py + 4.0 * ECHELLE;
            draw_texture_ex(&tuiles.parasol, gauche - 16.0 * ECHELLE, haut_serviette - 26.0 * ECHELLE, WHITE, taille(28.0 * ECHELLE, 30.0 * ECHELLE));
            draw_texture_ex(&tuiles.serviette, gauche, haut_serviette, WHITE, taille(34.0 * ECHELLE, 16.0 * ECHELLE));
            draw_ellipse(gauche + 6.0 * ECHELLE, haut_serviette + 8.0 * ECHELLE, 14.0 * ECHELLE, 6.0 * ECHELLE, 0.0, Color::new(0.0, 0.0, 0.0, 0.12));
            let matteo_x = gauche + 1.0 * ECHELLE;
            let zombie_x = gauche + 17.0 * ECHELLE;
            let assis = haut_serviette + 9.0 * ECHELLE;
            let balance = if ((temps * 2.0) as usize).is_multiple_of(2) { 0.0 } else { -ECHELLE };
            poser_assis(&tuiles.zombie.images[0][0], zombie_x, assis + balance, 18.0);
            poser_assis(&tuiles.vacances_zombie, zombie_x, assis + balance, 18.0);
            poser_assis(&matteo.images[0][0], matteo_x, assis, 18.0);
            poser_assis(&tuiles.vacances_matteo, matteo_x, assis, 18.0);
        }
        Some(SituationMatteo::SurUneBaleine) => {
            let houle = ((temps * 2.0).sin() * 1.5).round() * ECHELLE;
            let souffle = ((temps * 1.2) as usize) % 2;
            poser_dans_l_eau(&tuiles.baleine[souffle], px + 13.0 * ECHELLE, py - 6.0 * ECHELLE, houle * 0.5, 6.0, 1.6, false);
            let tremble = if (temps * 24.0).sin() > 0.0 { ECHELLE } else { 0.0 };
            let ligne_d_eau = py + TAILLE_CASE - 10.0 + houle;
            let haut = ligne_d_eau - 14.0 * ECHELLE;
            poser_dans_l_eau(&matteo.images[0][0], px + tremble, py, houle, 8.0, 1.0, false);
            let bras = if (temps * 10.0).sin() > 0.0 { 2.0 * ECHELLE } else { 0.0 };
            let manche = rgb(40, 70, 140);
            let main = rgb(248, 200, 160);
            let contour = rgb(20, 16, 24);
            for (x, decale) in [(px + tremble - 3.0 * ECHELLE, bras), (px + tremble + 15.0 * ECHELLE, 2.0 * ECHELLE - bras)] {
                let y = haut - 2.0 * ECHELLE + decale;
                draw_rectangle(x - ECHELLE, y - ECHELLE, 4.0 * ECHELLE, 12.0 * ECHELLE, contour);
                draw_rectangle(x, y + 2.0 * ECHELLE, 2.0 * ECHELLE, 9.0 * ECHELLE, manche);
                draw_rectangle(x, y, 2.0 * ECHELLE, 2.0 * ECHELLE, main);
            }
            for k in 0..4 {
                let t = (temps * 2.5 + k as f32 * 0.25).fract();
                let cote = if k % 2 == 0 { -1.0 } else { 1.0 };
                let gx = px + TAILLE_CASE / 2.0 + cote * (6.0 + t * 8.0) * ECHELLE;
                let gy = ligne_d_eau - (t * (1.0 - t) * 4.0) * 10.0 * ECHELLE;
                draw_rectangle(gx, gy, ECHELLE, ECHELLE, Color::new(0.9, 0.96, 1.0, 1.0 - t));
            }
            let chute = (temps * 2.0).fract() * 4.0 * ECHELLE;
            draw_rectangle(px + 14.0 * ECHELLE, haut + chute, ECHELLE, 2.0 * ECHELLE, Color::new(0.6, 0.85, 1.0, 0.9));
            point_d_exclamation(px + TAILLE_CASE / 2.0, haut - 8.0 * ECHELLE, temps);
        }
        Some(SituationMatteo::PoursuiviParUnAnimal) | None => {
            ombre(px, py, 14.0);
            poser(&matteo.images[0][pas], px, py, -2.0 + rebond.min(0.0), false);
        }
    }
}

/// Un « !! » rouge qui sautille au-dessus d'un personnage qui panique.
pub fn point_d_exclamation(cx: f32, y: f32, temps: f32) {
    let saut = if (temps * 6.0).sin() > 0.0 { -ECHELLE } else { 0.0 };
    for decalage in [-2.0, 2.0] {
        let x = cx + decalage * ECHELLE - ECHELLE / 2.0;
        draw_rectangle(x - ECHELLE, y + saut - ECHELLE, 3.0 * ECHELLE, 7.0 * ECHELLE, rgb(40, 20, 20));
        draw_rectangle(x, y + saut, ECHELLE, 4.0 * ECHELLE, rgb(250, 70, 60));
        draw_rectangle(x, y + saut + 5.0 * ECHELLE, ECHELLE, ECHELLE, rgb(250, 70, 60));
    }
}

/// Un personnage couché sur le dos, la tête à gauche, centré sur (cx, cy).
pub fn poser_allonge(texture: &Texture2D, cx: f32, cy: f32) {
    let (largeur, hauteur) = (texture.width() * ECHELLE, texture.height() * ECHELLE);
    let params = DrawTextureParams {
        dest_size: Some(vec2(largeur, hauteur)),
        rotation: -std::f32::consts::FRAC_PI_2,
        ..Default::default()
    };
    draw_texture_ex(texture, cx - largeur / 2.0, cy - hauteur / 2.0, WHITE, params);
}

/// Le haut d'un personnage (ses `lignes` premières rangées de pixels), assis.
pub fn poser_assis(texture: &Texture2D, gauche: f32, bas: f32, lignes: f32) {
    let params = DrawTextureParams {
        dest_size: Some(vec2(texture.width() * ECHELLE, lignes * ECHELLE)),
        source: Some(Rect::new(0.0, 0.0, texture.width(), lignes)),
        ..Default::default()
    };
    draw_texture_ex(texture, gauche, bas - lignes * ECHELLE, WHITE, params);
}

/// Dessine une image à moitié dans l'eau : ses `cache` rangées du bas sont sous l'eau, et un remous d'écume l'entoure.
pub fn poser_dans_l_eau(image: &Texture2D, px: f32, py: f32, houle: f32, cache: f32, facteur: f32, retourner: bool) {
    let largeur = image.width() * ECHELLE * facteur;
    let hauteur = (image.height() - cache) * ECHELLE * facteur;
    let gauche = px + (TAILLE_CASE - largeur) / 2.0;
    let ligne_d_eau = py + TAILLE_CASE - 10.0 + houle;
    let params = DrawTextureParams {
        dest_size: Some(vec2(largeur, hauteur)),
        source: Some(Rect::new(0.0, 0.0, image.width(), image.height() - cache)),
        flip_x: retourner,
        ..Default::default()
    };
    draw_texture_ex(image, gauche, ligne_d_eau - hauteur, WHITE, params);
    let ecume = Color::new(0.92, 0.97, 1.0, 0.85);
    draw_ellipse_lines(px + TAILLE_CASE / 2.0, ligne_d_eau, largeur * 0.55, 5.0 * facteur, 0.0, ECHELLE, ecume);
    draw_rectangle(gauche + ECHELLE, ligne_d_eau - ECHELLE / 2.0, largeur - 2.0 * ECHELLE, ECHELLE, Color::new(0.92, 0.97, 1.0, 0.6));
}

/// Matteo qui court et l'animal à ses trousses.
pub fn dessiner_poursuite(carte: &Carte, tuiles: &Tuiles, poursuite: &Poursuite, rangee: i32, camera: (f32, f32), affichage: &Affichage) {
    let temps = affichage.temps;
    for retard in [AVANCE_MATTEO, 0] {
        let ici = poursuite.case(retard, 0);
        if ici.y != rangee {
            continue;
        }
        let avant = poursuite.case(retard, 1);
        let f = affichage.pas_matteo.min(1.0);
        let x = avant.x as f32 + (ici.x - avant.x) as f32 * f;
        let y = avant.y as f32 + (ici.y - avant.y) as f32 * f;
        let (px, py) = a_l_ecran(x, y, camera);
        let droite = if ici.x != avant.x { ici.x > avant.x } else { poursuite.vers_la_droite() };
        let nage = carte.case(ici) == Some(Case::Eau);
        let foulee = ((temps * 12.0) as usize) % 4;
        let saut = if foulee % 2 == 1 { -ECHELLE } else { 0.0 };
        if retard == 0 {
            let (orientation, droite) = if ici.y > avant.y {
                (0, false)
            } else if ici.y < avant.y {
                (1, false)
            } else {
                (2, droite)
            };
            let image = &tuiles.matteo.images[orientation][foulee];
            if nage {
                let houle = ((temps * 6.0).sin() * 1.0).round() * ECHELLE;
                poser_dans_l_eau(image, px, py, houle, 10.0, 1.0, droite);
            } else {
                ombre(px, py, 14.0);
                poser(image, px, py, -2.0 + saut, droite);
                let arriere = if droite { px - 2.0 * ECHELLE } else { px + TAILLE_CASE };
                let t = (temps * 4.0).fract();
                draw_circle(arriere, py + TAILLE_CASE - 4.0 - t * 6.0, (1.0 - t) * 2.5 * ECHELLE, Color::new(0.95, 0.92, 0.85, 0.6 * (1.0 - t)));
            }
            point_d_exclamation(px + TAILLE_CASE / 2.0, py - 14.0 * ECHELLE, temps);
        } else {
            let images = image_animal(tuiles, &poursuite.poursuivant);
            let image = &images[((temps * 8.0) as usize) % 2];
            if nage {
                let houle = ((temps * 5.0).sin() * 1.0).round() * ECHELLE;
                poser_dans_l_eau(image, px, py, houle, 4.0, 1.0, droite);
            } else {
                ombre(px, py, image.width() * 1.2);
                poser(image, px, py, -3.0 + saut, droite);
            }
        }
    }
}

/// Un monstre : son type et son biome choisissent l'image ; l'icône de l'élément flotte au-dessus.
pub fn dessiner_monstre(tuiles: &Tuiles, monstre: &Monstre, px: f32, py: f32, pas: usize, temps: f32) {
    let biome = numero_biome(&monstre.biome);
    let hauteur = match monstre.type_monstre {
        TypeMonstre::Dragon => {
            ombre(px, py, 30.0);
            poser_echelle(&tuiles.dragons[biome][((temps * 3.0) as usize) % 2], px, py, -4.0, false, 0.8);
            28.0
        }
        TypeMonstre::Geant => {
            ombre(px, py, 22.0);
            poser_echelle(&tuiles.geants[biome].images[0][pas], px, py, -2.0, false, 1.35);
            31.0
        }
        TypeMonstre::Gobelin => {
            ombre(px, py, 14.0);
            poser(&tuiles.gobelins[biome].images[0][pas], px, py, -2.0, false);
            24.0
        }
        TypeMonstre::Sorciere => {
            ombre(px, py, 14.0);
            poser(&tuiles.sorcieres[biome].images[0][pas], px, py, -2.0, false);
            27.0
        }
        TypeMonstre::Squelette => {
            ombre(px, py, 14.0);
            poser(&tuiles.squelettes[biome].images[0][pas], px, py, -2.0, false);
            24.0
        }
        TypeMonstre::Mathis => {
            dessiner_mathis(tuiles, px, py, 0, false, pas, temps);
            44.0
        }
        TypeMonstre::Maelys => {
            let image = &tuiles.maelys[if vient_d_attaquer(monstre) { 1 } else { 0 }];
            dessiner_boss_de_tour(image, "Maëlys", Color::new(0.08, 0.2, 0.1, 0.85), px, py, &monstre.competences);
            image.height()
        }
        TypeMonstre::CochonMouton => {
            let image = &tuiles.cochon_mouton[if vient_d_attaquer(monstre) { 1 } else { 0 }];
            ombre(px, py, 14.0);
            poser(image, px, py, -2.0, false);
            image.height()
        }
        TypeMonstre::Pimprenelle => {
            let image = &tuiles.pimprenelle[if vient_d_attaquer(monstre) { 1 } else { 0 }];
            dessiner_boss_de_tour(image, "Pimprenelle", Color::new(0.08, 0.12, 0.3, 0.85), px, py, &monstre.competences);
            image.height()
        }
    };
    let flotte = ((temps * 3.0).sin() * 1.5).round() * ECHELLE;
    let icone = &tuiles.elements[biome];
    let haut_icone = py + TAILLE_CASE - hauteur * ECHELLE - 12.0 * ECHELLE / 2.0 + flotte;
    draw_texture_ex(icone, px + 16.0 * ECHELLE / 2.0 - 4.5 * ECHELLE + 9.0, haut_icone, WHITE, taille(9.0 * 2.0, 9.0 * 2.0));
    let est_boss = matches!(monstre.type_monstre, TypeMonstre::Maelys | TypeMonstre::Pimprenelle);
    if !est_boss && est_blesse(&monstre.competences) {
        barre_de_vie(px + TAILLE_CASE / 2.0, haut_icone - 8.0, 40.0, &monstre.competences);
    }
}

/// Un boss de tour (Maëlys, Pimprenelle) : son image, et son nom au-dessus de l'icône de son élément.
pub fn dessiner_boss_de_tour(image: &Texture2D, nom: &str, fond: Color, px: f32, py: f32, competences: &Competences) {
    ombre(px, py, 16.0);
    poser(image, px, py, -2.0, false);
    let haut = py + TAILLE_CASE - image.height() * ECHELLE;
    let l = measure_text(nom, None, 20, 1.0).width;
    let x = px + TAILLE_CASE / 2.0 - l / 2.0;
    rectangle_arrondi(x - 8.0, haut - 52.0, l + 16.0, 24.0, 8.0, fond);
    draw_text(nom, x, haut - 34.0, 20.0, rgb(240, 236, 220));
    barre_de_vie(px + TAILLE_CASE / 2.0, haut - 24.0, (l + 16.0).max(60.0), competences);
}

/// Les héros (le mien et le compagnon) qui se trouvent sur la rangée `y`.
pub fn dessiner_rangee_des_heros(partie: &Partie, tuiles: &Tuiles, y: i32, camera: (f32, f32), affichage: &Affichage) {
    if let (Some(compagnon), Some(affiche)) = (&partie.compagnon, &affichage.compagnon) {
        if y == affiche.y.round() as i32 {
            dessiner_compagnon(tuiles, compagnon, affiche, camera, affichage.temps);
        }
    }
    if y == affichage.y.round() as i32 {
        dessiner_heros(partie, tuiles, camera, affichage);
    }
}

/// L'image de chaque espèce.
pub fn image_animal<'a>(tuiles: &'a Tuiles, espece: &Espece) -> &'a [Texture2D; 2] {
    match espece {
        Espece::Cheval => &tuiles.cheval,
        Espece::Vache => &tuiles.vache,
        Espece::Cochon => &tuiles.cochon,
        Espece::Loup => &tuiles.loup,
        Espece::Mouton => &tuiles.mouton,
        Espece::Elephant => &tuiles.elephant,
        Espece::Lion => &tuiles.lion,
        Espece::Girafe => &tuiles.girafe,
        Espece::Zebre => &tuiles.zebre,
        Espece::Dauphin => &tuiles.dauphin,
        Espece::CrabeGeant => &tuiles.crabe,
        Espece::Baleine => &tuiles.baleine,
        Espece::Poisson => &tuiles.poisson,
        Espece::Requin => &tuiles.requin,
        Espece::Cerf => &tuiles.cerf,
        Espece::Ours => &tuiles.ours,
        Espece::Pingouin => &tuiles.pingouin,
        Espece::Lynx => &tuiles.lynx,
    }
}

/// Dessine un animal selon son espèce.
pub fn dessiner_animal(carte: &Carte, tuiles: &Tuiles, espece: &Espece, position: Position, px: f32, py: f32, temps: f32, vers_la_droite: Option<bool>) {
    let images = image_animal(tuiles, espece);
    let image = &images[((temps * 2.5 + position.x as f32 * 0.37) as usize) % 2];
    let regarde_a_droite = match vers_la_droite {
        Some(droite) => droite,
        None => bruit(position.x, position.y, 42) < 0.5,
    };
    let dans_l_eau = matches!(carte.case(position), Some(Case::Eau) | Some(Case::Riviere) | Some(Case::Oasis));
    if dans_l_eau {
        let houle = ((temps * 2.0 + position.y as f32).sin() * 1.5).round() * ECHELLE;
        poser_dans_l_eau(image, px, py, houle, 4.0, 1.0, regarde_a_droite);
    } else {
        ombre(px, py, image.width() * 1.2);
        poser(image, px, py, -3.0, regarde_a_droite);
    }
}

/// Le héros de l'autre joueur, avec son nom et sa vie au-dessus de la tête.
pub fn dessiner_compagnon(tuiles: &Tuiles, compagnon: &Compagnon, affiche: &CompagnonAffiche, camera: (f32, f32), temps: f32) {
    let (px, py) = a_l_ecran(affiche.x, affiche.y, camera);
    let monture = compagnon.heros.monture.as_ref();
    dessiner_personnage(tuiles, compagnon.personnage, &compagnon.heros, (px, py), affiche.regard, affiche.marche, temps);
    let hauteur = match monture {
        None => 22.0,
        Some(Monture::Animal(animal)) => 18.0 + (image_animal(tuiles, &animal.espece)[0].height() * 0.45).round(),
        Some(Monture::Mathis(_)) => 22.0 + tuiles.mathis[0][0].height() - 6.0,
    };
    let haut = py + TAILLE_CASE - hauteur * ECHELLE;
    let mort = !compagnon.heros.est_vivant();
    let nom = if mort { format!("{} (K.O.)", compagnon.personnage.nom()) } else { String::from(compagnon.personnage.nom()) };
    let l = measure_text(&nom, None, 18, 1.0).width;
    let milieu = px + TAILLE_CASE / 2.0;
    rectangle_arrondi(milieu - l / 2.0 - 6.0, haut - 36.0, l + 12.0, 20.0, 6.0, Color::new(0.1, 0.25, 0.5, 0.8));
    draw_text(&nom, milieu - l / 2.0, haut - 21.0, 18.0, WHITE);
    barre_de_vie(milieu, haut - 11.0, 44.0, &compagnon.heros.competences);
}

/// Le héros choisi, avec son animation de marche, sur sa monture s'il en a une.
pub fn dessiner_heros(partie: &Partie, tuiles: &Tuiles, camera: (f32, f32), affichage: &Affichage) {
    let place = a_l_ecran(affichage.x, affichage.y, camera);
    dessiner_personnage(tuiles, partie.personnage, &partie.heros, place, affichage.regard, affichage.marche, affichage.temps);
}

/// Les images à superposer pour dessiner un héros : lui, puis les pièces d'armure qu'il porte.
pub fn tenue<'a>(tuiles: &'a Tuiles, personnage: Personnage, heros: &Heros) -> Vec<&'a Perso> {
    let armures = &tuiles.armures;
    let inventaire = &heros.inventaire;
    let mut images = vec![&tuiles.heros[numero_planche(personnage)]];
    for (piece, modeles) in [
        (&inventaire.jambiere, &armures.jambieres),
        (&inventaire.bustier, &armures.bustiers),
        (&inventaire.casque, &armures.casques),
    ] {
        if let Some(armure) = piece {
            images.push(&modeles[numero_armure(&armure.type_armure)]);
        }
    }
    images
}

/// La place d'un type d'armure dans les listes d'images.
pub fn numero_armure(type_armure: &TypeArmure) -> usize {
    match type_armure {
        TypeArmure::Ecuyer => 0,
        TypeArmure::Chevalier => 1,
        TypeArmure::Royale => 2,
    }
}

/// Un des trois héros dans sa tenue, là où il est à l'écran.
pub fn dessiner_personnage(tuiles: &Tuiles, personnage: Personnage, heros: &Heros, place: (f32, f32), regard: Regard, marche: f32, temps: f32) {
    let (px, py) = place;
    let en_marche = marche > 0.0;
    let etape = if en_marche { ((marche / (DUREE_PAS / 2.0)) as usize) % 4 } else { 0 };
    let image = etape % 2;

    let (orientation, retourner) = match regard {
        Regard::Bas => (0, false),
        Regard::Haut => (1, false),
        Regard::Gauche => (2, false),
        Regard::Droite => (2, true),
    };

    let tenue = tenue(tuiles, personnage, heros);
    match &heros.monture {
        Some(Monture::Animal(animal)) => {
            let monture = &image_animal(tuiles, &animal.espece)[image];
            ombre(px, py, monture.width() * 1.2);
            poser(monture, px, py, -2.0, regard == Regard::Droite);
            let lignes = 18.0;
            let largeur = PIX as f32 * ECHELLE;
            let secousse = if en_marche && image == 1 { -ECHELLE } else { 0.0 };
            let dos = py + TAILLE_CASE - 2.0 - (monture.height() * 0.45).round() * ECHELLE + secousse;
            let params = DrawTextureParams {
                dest_size: Some(vec2(largeur, lignes * ECHELLE)),
                source: Some(Rect::new(0.0, 0.0, PIX as f32, lignes)),
                flip_x: retourner,
                ..Default::default()
            };
            for habit in tenue {
                draw_texture_ex(&habit.images[orientation][0], px + (TAILLE_CASE - largeur) / 2.0, dos - lignes * ECHELLE, WHITE, params.clone());
            }
            return;
        }
        Some(Monture::Mathis(_)) => {
            dessiner_heros_sur_mathis(tuiles, &tenue, px, py, orientation, retourner, etape, temps);
            return;
        }
        None => ombre(px, py, 14.0),
    }
    let rebond = if en_marche && image == 1 { -ECHELLE } else { 0.0 };
    for habit in tenue {
        poser(&habit.images[orientation][etape], px, py, -2.0 + rebond, retourner);
    }
}

/// Le seigneur de l'ESEO, le boss final.
pub fn dessiner_seigneur(tuiles: &Tuiles, boss: &Boss, px: f32, py: f32, temps: f32, souffle: Option<&Souffle>) {
    let vol = ((temps * 2.0).sin() * 3.0).round() * ECHELLE;
    let altitude = -10.0 * ECHELLE + vol;
    let ailes = ((temps * 4.0) as usize) % 2;
    let (gueule_ouverte, crache) = match souffle {
        Some(souffle) => (true, souffle.brule()),
        None => (false, false),
    };
    let image = &tuiles.seigneur[ailes][if gueule_ouverte { 1 } else { 0 }];

    draw_ellipse(px + TAILLE_CASE / 2.0, py + TAILLE_CASE - 4.0, 40.0, 8.0, 0.0, Color::new(0.0, 0.0, 0.0, 0.2));
    poser(image, px, py, altitude, false);

    let largeur = image.width() * ECHELLE;
    let hauteur = image.height() * ECHELLE;
    let gauche = px + (TAILLE_CASE - largeur) / 2.0;
    let haut = py + TAILLE_CASE - hauteur + altitude;
    if crache {
        let flamme = &tuiles.flammes[((temps * 12.0) as usize) % 3];
        let fl = flamme.width() * ECHELLE;
        let fh = flamme.height() * ECHELLE;
        draw_texture_ex(flamme, gauche + 24.0 * ECHELLE - fl / 2.0, haut + 13.0 * ECHELLE, WHITE, taille(fl, fh));
        draw_circle(gauche + 24.0 * ECHELLE, haut + 13.0 * ECHELLE + fh * 0.95, 30.0, Color::new(1.0, 0.55, 0.1, 0.22));
    }
    let nom = boss.nom();
    let l = measure_text(nom, None, 22, 1.0).width;
    rectangle_arrondi(gauche + largeur / 2.0 - l / 2.0 - 8.0, haut - 30.0, l + 16.0, 26.0, 8.0, Color::new(0.3, 0.02, 0.06, 0.8));
    draw_text(nom, gauche + largeur / 2.0 - l / 2.0, haut - 11.0, 22.0, rgb(255, 210, 120));
}

/// Mathis, le plus grand de tous.
pub fn dessiner_mathis(tuiles: &Tuiles, px: f32, py: f32, orientation: usize, retourner: bool, pas: usize, temps: f32) {
    let image = &tuiles.mathis[orientation][pas];
    ombre(px, py, 16.0);
    poser(image, px, py, -2.0, retourner);
    let hauteur = image.height() * ECHELLE;
    let haut = py + TAILLE_CASE - hauteur - 2.0;
    let texte = "Je suis grand !";
    let flotte = ((temps * 2.0).sin() * 3.0).round();
    let l = measure_text(texte, None, 20, 1.0).width;
    let bx = px + TAILLE_CASE / 2.0 - l / 2.0 - 10.0;
    let by = haut - 40.0 + flotte;
    rectangle_arrondi(bx, by, l + 20.0, 28.0, 10.0, Color::new(0.16, 0.13, 0.18, 1.0));
    rectangle_arrondi(bx + 2.0, by + 2.0, l + 16.0, 24.0, 9.0, WHITE);
    draw_triangle(vec2(px + TAILLE_CASE / 2.0 - 6.0, by + 26.0), vec2(px + TAILLE_CASE / 2.0 + 6.0, by + 26.0), vec2(px + TAILLE_CASE / 2.0, by + 36.0), WHITE);
    draw_text(texte, bx + 10.0, by + 20.0, 20.0, rgb(40, 40, 60));
}

/// Le bug : le héros assis sur les épaules de Mathis.
pub fn dessiner_heros_sur_mathis(tuiles: &Tuiles, tenue: &[&Perso], px: f32, py: f32, orientation: usize, retourner: bool, etape: usize, temps: f32) {
    let mathis = &tuiles.mathis[orientation][etape % 2];
    let image_heros = &tenue[0].images[orientation][0];
    let assis = -(mathis.height() - 6.0) * ECHELLE;
    let bug = (temps * 7.0).sin() > 0.75;
    if bug {
        let rouge = Color::new(1.0, 0.2, 0.2, 0.6);
        let bleu = Color::new(0.2, 0.4, 1.0, 0.6);
        for (decalage, teinte) in [(2.0 * ECHELLE, rouge), (-2.0 * ECHELLE, bleu)] {
            for (image, dy) in [(image_heros, assis), (mathis, -2.0)] {
                let l = image.width() * ECHELLE;
                let h = image.height() * ECHELLE;
                let params = DrawTextureParams { dest_size: Some(vec2(l, h)), flip_x: retourner, ..Default::default() };
                draw_texture_ex(image, px + (TAILLE_CASE - l) / 2.0 + decalage, py + TAILLE_CASE - h + dy, teinte, params);
            }
        }
    }
    ombre(px, py, 16.0);
    for habit in tenue {
        poser(&habit.images[orientation][0], px, py, assis, retourner);
    }
    poser(mathis, px, py, -2.0, retourner);
    if bug {
        let y = py + TAILLE_CASE - ((temps * 13.0) % 30.0 + 8.0) * ECHELLE;
        draw_rectangle(px - 6.0, y, TAILLE_CASE + 12.0, 2.0 * ECHELLE, Color::new(0.4, 1.0, 0.5, 0.35));
        let l = measure_text("BUG ?!", None, 18, 1.0).width;
        draw_text("BUG ?!", px + TAILLE_CASE / 2.0 - l / 2.0, py + TAILLE_CASE - (mathis.height() + 26.0) * ECHELLE, 18.0, rgb(120, 255, 140));
    }
}
