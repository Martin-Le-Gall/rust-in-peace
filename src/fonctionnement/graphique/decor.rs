use super::*;

/// Deuxième passage, rangée par rangée du haut vers le bas.
pub fn dessiner_objets_et_personnages(partie: &Partie, plan: &Plan, tuiles: &Tuiles, camera: (f32, f32), affichage: &Affichage) {
    let carte = partie.carte_actuelle();
    let x0 = camera.0.floor() as i32;
    let y0 = camera.1.floor() as i32;
    let pas = ((affichage.temps * 2.5) as usize) % 2;
    let logo = Position { x: partie.carte.arene.x, y: partie.carte.arene.y - 10 };
    dessiner_arene(plan, camera, affichage.temps);

    for y in y0..y0 + VUE_HAUTEUR + 7 {
        for x in x0 - 8..x0 + VUE_LARGEUR + 2 {
            let position = Position { x, y };
            let (px, py) = a_l_ecran(x as f32, y as f32, camera);
            if let Some(case) = carte.case(position) {
                dessiner_decor(carte, plan, tuiles, case, x, y, px, py, affichage.temps);
            }
            if let Some(numero) = plan.maison_ancree(x, y) {
                dessiner_maison(tuiles, &carte.maisons[numero], plan.styles_maisons[numero], numero, camera);
            }

            if position == partie.heros.position {
                continue;
            }
            if partie.compagnon_en(position) {
                continue;
            }
            let rebond = ((affichage.temps * 4.0 + x as f32).sin() * 1.5).round() * ECHELLE / 3.0;
            if let Some(index) = partie.pnj_en(position) {
                if !partie.est_matteo_en_fuite(index) {
                    dessiner_pnj(tuiles, &partie.pnjs[index], px, py, pas, rebond, affichage.temps);
                }
            } else if partie.boss_en(position).is_some() {
                let (dx, dy) = glissade(affichage.ancien_boss.as_ref(), position, affichage.depuis_mobs);
                let (px, py) = (px + dx, py + dy);
                draw_circle(px + TAILLE_CASE / 2.0, py + TAILLE_CASE / 2.0, 60.0, Color::new(1.0, 0.35, 0.1, 0.12 + 0.06 * (affichage.temps * 2.0).sin()));
                dessiner_seigneur(tuiles, &partie.boss, px, py, affichage.temps, partie.souffle.as_ref());
                barre_de_vie(px + TAILLE_CASE / 2.0, py - 2.6 * TAILLE_CASE, 110.0, &partie.boss.competences);
            } else if let Some(index) = partie.monstre_en(position) {
                let (dx, dy) = glissade(affichage.anciens_monstres.get(index), position, affichage.depuis_mobs);
                let (fx, fy) = fente(partie, affichage, position);
                let (dx, dy) = (dx + fx, dy + fy);
                dessiner_monstre(tuiles, &partie.monstres[index], px + dx, py + dy, pas, affichage.temps);
            } else if let Some(index) = partie.animal_en(position) {
                let ancienne = affichage.anciens_animaux.get(index);
                let (dx, dy) = glissade(ancienne, position, affichage.depuis_mobs);
                let (fx, fy) = fente(partie, affichage, position);
                let (dx, dy) = (dx + fx, dy + fy);
                let vers_la_droite = match ancienne {
                    Some(avant) if avant.x != position.x => Some(position.x > avant.x),
                    _ => None,
                };
                let animal = &partie.animaux[index];
                dessiner_animal(carte, tuiles, &animal.espece, position, px + dx, py + dy, affichage.temps, vers_la_droite);
                if let Some(competences) = &animal.competences {
                    if est_blesse(competences) {
                        let haut = py + dy + TAILLE_CASE - image_animal(tuiles, &animal.espece)[0].height() * ECHELLE;
                        barre_de_vie(px + dx + TAILLE_CASE / 2.0, haut - 10.0, 40.0, competences);
                    }
                }
            }
        }
        if let Some(poursuite) = partie.poursuite() {
            dessiner_poursuite(carte, tuiles, poursuite, y, camera, affichage);
        }
        if partie.lieu() == Lieu::Monde && y == logo.y {
            dessiner_logo_eseo(logo, camera);
        }
        dessiner_rangee_des_heros(partie, tuiles, y, camera, affichage);
    }
}

/// Une maison toute faite, d'un seul bloc, avec son ombre portée à droite.
pub fn dessiner_maison(tuiles: &Tuiles, maison: &Maison, style: usize, numero: usize, camera: (f32, f32)) {
    let (largeur, hauteur) = maison.modele.taille();
    let (px, py) = a_l_ecran(maison.coin.x as f32, maison.coin.y as f32, camera);
    let modele = MODELES.iter().position(|m| *m == maison.modele).unwrap_or(0);
    let image = &tuiles.maisons[modele][style];
    let e = ECHELLE;
    draw_rectangle(px + largeur as f32 * TAILLE_CASE + e, py + 3.0 * e, 3.0 * e, hauteur as f32 * TAILLE_CASE - 2.0 * e, Color::new(0.0, 0.0, 0.0, 0.18));
    draw_rectangle(px, py + hauteur as f32 * TAILLE_CASE, largeur as f32 * TAILLE_CASE, 2.0 * e, Color::new(0.0, 0.0, 0.0, 0.2));
    let teintes = [WHITE, Color::new(1.0, 0.96, 0.9, 1.0), Color::new(0.96, 0.97, 1.0, 1.0)];
    let dessus = MAISON_AU_DESSUS as f32 * e;
    draw_texture_ex(image, px - e, py - dessus, teintes[numero % 3], taille(image.width() * e, image.height() * e));
}

const ARENE_RAYON_Y: f32 = 3.0;

/// L'arène de l'ESEO, dessinée d'un bloc sous les personnages.
pub fn dessiner_arene(plan: &Plan, camera: (f32, f32), temps: f32) {
    let (x_min, y_min, x_max, y_max) = match plan.arene {
        Some(rectangle) => rectangle,
        None => return,
    };
    let hors_ecran = (x_max as f32) < camera.0 - 1.0
        || (x_min as f32) > camera.0 + VUE_LARGEUR as f32 + 1.0
        || (y_max as f32) < camera.1 - 2.0
        || (y_min as f32) > camera.1 + VUE_HAUTEUR as f32 + 1.0;
    if hors_ecran {
        return;
    }
    let (gauche, haut) = a_l_ecran(x_min as f32, y_min as f32, camera);
    let rx = (x_max - x_min + 1) as f32 * TAILLE_CASE / 2.0;
    let ry = ARENE_RAYON_Y * TAILLE_CASE;
    let hauteur_paroi = (y_max - y_min + 1) as f32 * TAILLE_CASE - 2.0 * ry;
    let cx = gauche + rx;
    let cy = haut + ry;
    let pulsation = 0.5 + 0.5 * (temps * 2.0).sin();
    let bord_bas = |dx: f32| cy + ry * (1.0 - dx * dx).max(0.0).sqrt();

    let bande = 3.0;
    let mut x = cx - rx;
    while x < cx + rx {
        let dx = ((x + bande / 2.0 - cx) / rx).clamp(-1.0, 1.0);
        let lumiere = 0.9 - 0.22 * dx - 0.2 * dx * dx;
        let y = bord_bas(dx);
        draw_rectangle(x, y - 2.0, bande, hauteur_paroi + 2.0, Color::new(0.8 * lumiere, 0.78 * lumiere, 0.76 * lumiere, 1.0));
        for k in 1..4 {
            draw_rectangle(x, y + hauteur_paroi * k as f32 / 4.0, bande, 1.0, Color::new(0.0, 0.0, 0.0, 0.12));
        }
        draw_rectangle(x, y + hauteur_paroi - 4.0, bande, 4.0, rgb(70, 58, 58));
        x += bande;
    }

    let lave = Color::new(1.0, 0.42 + 0.18 * pulsation, 0.1, 0.9);
    for k in 0..8 {
        let dx = -0.9 + 1.8 * bruit(k, 1, 140);
        if dx.abs() < 0.12 {
            continue;
        }
        let mut point = (cx + dx * rx, bord_bas(dx) + hauteur_paroi * (0.1 + 0.4 * bruit(k, 2, 140)));
        for etape in 0..3 {
            let suivant = (point.0 + (bruit(k, etape, 141) - 0.5) * 16.0, point.1 + 5.0 + 7.0 * bruit(k, etape, 142));
            draw_line(point.0, point.1, suivant.0, suivant.1, 2.0, lave);
            point = suivant;
        }
    }

    let largeur_porte = TAILLE_CASE * 0.8;
    let bas_porte = bord_bas(0.0) + hauteur_paroi - 4.0;
    let haut_porte = bord_bas(0.0) + 0.45 * TAILLE_CASE;
    let rayon_arche = largeur_porte / 2.0;
    let pierre = rgb(70, 40, 40);
    draw_circle(cx, haut_porte + rayon_arche, rayon_arche + 5.0, pierre);
    draw_rectangle(cx - rayon_arche - 5.0, haut_porte + rayon_arche, largeur_porte + 10.0, bas_porte - haut_porte - rayon_arche, pierre);
    let braise = Color::new(1.0, 0.38 + 0.12 * pulsation, 0.1, 1.0);
    draw_circle(cx, haut_porte + rayon_arche, rayon_arche, braise);
    draw_rectangle(cx - rayon_arche, haut_porte + rayon_arche, largeur_porte, bas_porte - haut_porte - rayon_arche, braise);
    let coeur = Color::new(1.0, 0.8, 0.4, 0.35 + 0.3 * pulsation);
    draw_circle(cx, haut_porte + rayon_arche + 6.0, rayon_arche * 0.55, coeur);
    draw_rectangle(cx - rayon_arche * 0.55, haut_porte + rayon_arche + 6.0, largeur_porte * 0.55, bas_porte - haut_porte - rayon_arche - 6.0, coeur);
    draw_rectangle(cx - rayon_arche - 7.0, bas_porte, largeur_porte + 14.0, 4.0, rgb(60, 50, 52));

    draw_ellipse(cx, cy, rx, ry, 0.0, rgb(214, 208, 202));
    draw_ellipse(cx, cy + 4.0, rx - 8.0, ry - 7.0, 0.0, rgb(92, 76, 74));
    draw_ellipse(cx, cy + 6.0, rx - 14.0, ry - 12.0, 0.0, rgb(84, 28, 22));
    for k in 0..110 {
        let angle = bruit(k, 3, 150) * std::f32::consts::TAU + temps * 0.05 * (bruit(k, 4, 150) - 0.5);
        let distance = bruit(k, 5, 150).sqrt() * 0.9;
        let x = cx + angle.cos() * distance * (rx - 24.0);
        let y = cy + 6.0 + angle.sin() * distance * (ry - 20.0);
        let eclat = 0.5 + 0.5 * (temps * 2.5 + k as f32 * 0.7).sin();
        let largeur = 6.0 + 8.0 * bruit(k, 9, 150);
        draw_ellipse(x, y, largeur, largeur * 0.45, 0.0, Color::new(0.95, 0.3 + 0.2 * eclat, 0.06, 1.0));
        if k % 4 == 0 {
            draw_circle(x, y, 2.0 + 2.0 * eclat, rgb(255, 214, 110));
        }
    }
    let mut precedent: Option<(f32, f32)> = None;
    for k in 0..=26 {
        let angle = std::f32::consts::PI * (1.0 + k as f32 / 26.0);
        let x = cx + angle.cos() * (rx - 5.0);
        let y = cy + angle.sin() * (ry - 4.0);
        draw_rectangle(x - 1.0, y - 14.0, 2.0, 14.0, rgb(40, 32, 34));
        if let Some((xp, yp)) = precedent {
            draw_line(xp, yp - 10.0, x, y - 10.0, 2.0, rgb(40, 32, 34));
        }
        precedent = Some((x, y));
    }
    draw_ellipse(cx, cy, rx, ry, 0.0, Color::new(1.0, 0.4, 0.1, 0.06 + 0.06 * pulsation));
    for k in 0..14 {
        let age = (temps * 0.4 + bruit(k, 6, 150)).fract();
        let x = cx + (bruit(k, 7, 150) - 0.5) * 1.6 * (rx - 24.0) + (temps * 2.0 + k as f32).sin() * 6.0;
        let y = cy + (bruit(k, 8, 150) - 0.5) * ry - age * 2.5 * TAILLE_CASE;
        draw_rectangle(x, y, 3.0, 3.0, Color::new(1.0, 0.6, 0.2, 1.0 - age));
    }
}

/// Le logo de l'ESEO (un "e" rouge, puis "seo" en bleu), sur un panneau de pierre de la façade du grand hall, au nord-ouest de l'arène.
pub fn dessiner_logo_eseo(ancre: Position, camera: (f32, f32)) {
    let (px, py) = a_l_ecran((ancre.x - 10) as f32, ancre.y as f32, camera);
    let largeur = 8.0 * TAILLE_CASE;
    draw_rectangle(px - 6.0, py - 30.0, largeur + 12.0, 46.0, rgb(60, 44, 48));
    draw_rectangle(px - 2.0, py - 26.0, largeur + 4.0, 38.0, rgb(232, 220, 204));
    draw_rectangle(px - 2.0, py + 8.0, largeur + 4.0, 4.0, rgb(176, 160, 144));
    let taille_police = 54.0;
    let mut largeur_logo = 0.0;
    for lettre in ["e", "s", "e", "o"] {
        largeur_logo += measure_text(lettre, None, taille_police as u16, 1.0).width + 4.0;
    }
    let mut x = px + (largeur - largeur_logo) / 2.0;
    let py = py - 38.0;
    for (lettre, couleur) in [("e", rgb(232, 72, 64)), ("s", rgb(96, 132, 204)), ("e", rgb(96, 132, 204)), ("o", rgb(96, 132, 204))] {
        draw_text(lettre, x + 3.0, py + 38.0, taille_police, Color::new(0.0, 0.0, 0.0, 0.45));
        draw_text(lettre, x, py + 35.0, taille_police, couleur);
        x += measure_text(lettre, None, taille_police as u16, 1.0).width + 4.0;
    }
}

/// Dessine ce qui est posé sur une case : arbre, rocher, bâtiment, clôture...
pub fn dessiner_decor(carte: &Carte, plan: &Plan, tuiles: &Tuiles, case: Case, x: i32, y: i32, px: f32, py: f32, temps: f32) {
    let cote_case = taille(TAILLE_CASE, TAILLE_CASE);
    let i = match plan.indice(x, y) {
        Some(i) => i,
        None => return,
    };
    match case {
        Case::Arbre => {
            ombre(px, py, 20.0);
            let v = if bruit(x, y, 2) < 0.2 { 2 } else { ((bruit(x, y, 3) * 10.0) as usize) % 2 };
            poser(&tuiles.arbre[v], px, py, 0.0, bruit(x, y, 4) < 0.5);
        }
        Case::Sapin => {
            ombre(px, py, 16.0);
            if sol_en(carte, plan, x, y) == Sol::Dalle {
                poser(&tuiles.cypres, px, py, 0.0, false);
                let flamme = 0.25 + 0.12 * (temps * 9.0 + x as f32 * 1.7).sin();
                draw_circle(px + TAILLE_CASE / 2.0, py + TAILLE_CASE - 27.0 * ECHELLE, 14.0, Color::new(1.0, 0.45, 0.1, flamme));
            } else {
                poser(&tuiles.sapin, px, py, 0.0, bruit(x, y, 4) < 0.5);
            }
        }
        Case::Palmier => {
            ombre(px, py, 18.0);
            poser(&tuiles.palmier, px, py, 0.0, bruit(x, y, 4) < 0.5);
        }
        Case::Cactus => poser(&tuiles.cactus, px, py, 0.0, bruit(x, y, 4) < 0.5),
        Case::Rocher => poser(&tuiles.rocher, px, py, 0.0, bruit(x, y, 4) < 0.5),
        Case::Tente => poser(&tuiles.tente, px, py, 0.0, false),
        Case::Ruine => poser(&tuiles.ruine, px, py, 0.0, bruit(x, y, 4) < 0.5),
        Case::Puits => poser(&tuiles.puits, px, py, 0.0, false),
        Case::Herbe => {}
        Case::Lampadaire => {
            ombre(px, py, 10.0);
            poser(&tuiles.lampadaire, px, py, 0.0, false);
            let lueur = 0.12 + 0.04 * (temps * 3.0 + x as f32).sin();
            draw_circle(px + TAILLE_CASE / 2.0, py + TAILLE_CASE - 28.0 * ECHELLE, 26.0, Color::new(1.0, 0.9, 0.5, lueur));
        }
        Case::Phare => {
            if est_phare(carte, x, y + 1) || est_phare(carte, x - 1, y) {
                return;
            }
            poser(&tuiles.phare, px, py, 0.0, false);
            let lumiere = 0.25 + 0.2 * (temps * 2.0).sin();
            draw_circle(px + TAILLE_CASE / 2.0, py + TAILLE_CASE - 26.0 * ECHELLE, 40.0, Color::new(1.0, 0.9, 0.4, lumiere));
        }
        Case::Mur | Case::Porte => dessiner_batiment(plan, tuiles, case, x, y, px, py, i),
        Case::Maison | Case::Parquet | Case::MurInterieur | Case::Meuble | Case::Paillasson => {}
        Case::Rempart => {
            let face = carte.case(Position { x, y: y + 1 }) != Some(Case::Rempart);
            let texture = match (plan.tour[i], face) {
                (true, true) => &tuiles.tour,
                (true, false) => &tuiles.tour_haut,
                (false, true) => &tuiles.rempart_face,
                (false, false) => &tuiles.rempart_haut,
            };
            draw_texture_ex(texture, px, py, WHITE, cote_case);
            if plan.tour[i] && face {
                let lueur = 0.25 + 0.2 * (temps * 2.5 + x as f32).sin();
                draw_circle(px + TAILLE_CASE / 2.0, py + 7.5 * ECHELLE, 16.0, Color::new(1.0, 0.3, 0.1, lueur));
            }
        }
        Case::Cloture => {
            if carte.case(Position { x: x + 1, y }) == Some(Case::Cloture) {
                draw_texture_ex(&tuiles.cloture_droite, px + TAILLE_CASE / 2.0, py, WHITE, cote_case.clone());
            }
            if carte.case(Position { x, y: y + 1 }) == Some(Case::Cloture) {
                draw_texture_ex(&tuiles.cloture_bas, px, py + TAILLE_CASE / 2.0, WHITE, cote_case);
            }
            poser(&tuiles.poteau, px, py, 0.0, false);
        }
        Case::Chemin
        | Case::Champ
        | Case::Riviere
        | Case::Pont
        | Case::Sable
        | Case::Oasis
        | Case::Plage
        | Case::Eau
        | Case::Ponton
        | Case::Neige
        | Case::LacGele
        | Case::Dalle => {}
        Case::Arene | Case::MurArene | Case::PorteArene => {}
        Case::Lave => {}
        Case::Donjon => {
            if carte.case(Position { x: x + 1, y }) == Some(Case::EntreeDonjon) {
                let numero = carte.numero_tour(Position { x, y }).unwrap_or(0);
                dessiner_donjon(tuiles, numero, px, py);
            }
        }
        Case::Trone => dessiner_trone(tuiles, px, py),
        Case::Torche => dessiner_torche(tuiles, x, px, py, temps),
        Case::EntreeDonjon | Case::Tapis | Case::Sortie => {}
    }
}

/// Une case de bâtiment, dessinée comme un bloc de pixel art.
pub fn dessiner_batiment(plan: &Plan, tuiles: &Tuiles, case: Case, x: i32, y: i32, px: f32, py: f32, i: usize) {
    let id = plan.batiment[i].max(0) as usize;
    let numero_style = plan.styles.get(id).copied().unwrap_or(0);
    let style = &tuiles.batiments[numero_style];
    let cote_case = taille(TAILLE_CASE, TAILLE_CASE);
    let eseo = numero_style == 3;
    let e = ECHELLE;
    let contour = Color::new(0.16, 0.13, 0.18, 1.0);
    let meme = |dx: i32, dy: i32| match plan.indice(x + dx, y + dy) {
        Some(j) => plan.batiment[j] == plan.batiment[i],
        None => false,
    };
    let teintes = [WHITE, Color::new(1.0, 0.96, 0.88, 1.0), Color::new(0.97, 0.97, 1.0, 1.0)];
    let teinte_mur = if eseo { WHITE } else { teintes[id % 3] };

    if !meme(1, 0) {
        draw_rectangle(px + TAILLE_CASE, py + 2.0 * e, 3.0 * e, TAILLE_CASE, Color::new(0.0, 0.0, 0.0, 0.18));
    }

    let facade = !meme(0, 1);
    if facade {
        let texture = if case == Case::Porte {
            &style.portes[id % 3]
        } else {
            let n = bruit(x, y, 5);
            if n < 0.45 {
                &style.fenetre
            } else if n < 0.6 && !eseo {
                &style.fenetre_fleurs
            } else {
                &style.mur
            }
        };
        draw_texture_ex(texture, px, py, teinte_mur, cote_case);
        draw_rectangle(px, py + TAILLE_CASE, TAILLE_CASE, 2.0 * e, Color::new(0.0, 0.0, 0.0, 0.22));
        draw_rectangle(px, py + TAILLE_CASE - e, TAILLE_CASE, e, contour);
        if eseo && case != Case::Porte && bruit(x, y, 9) < 0.22 {
            poser(&tuiles.banniere, px, py, -6.0, false);
        }
    } else {
        draw_texture_ex(&style.toit[plan.pente[i]], px, py, WHITE, cote_case);
        if !eseo && plan.pente[i] == 0 && bruit(x, y, 11) < 0.1 {
            poser(&tuiles.cheminee, px, py, -6.0 * e, false);
        }
    }

    let haut_du_bloc = if !meme(0, -1) {
        let debord = if facade { 7.0 } else { 4.0 } * e;
        draw_texture_ex(&style.toit[0], px, py - debord, WHITE, taille(TAILLE_CASE, debord));
        if eseo {
            draw_texture_ex(&tuiles.creneaux, px, py - debord - 3.0 * e, WHITE, taille(TAILLE_CASE, 6.0 * e));
        } else {
            draw_rectangle(px, py - debord, TAILLE_CASE, e, contour);
            draw_rectangle(px, py - debord + e, TAILLE_CASE, e, Color::new(1.0, 1.0, 1.0, 0.25));
        }
        py - debord
    } else {
        py
    };

    if !meme(-1, 0) {
        draw_rectangle(px, haut_du_bloc, e, py + TAILLE_CASE - haut_du_bloc, contour);
        if !facade {
            draw_rectangle(px + e, haut_du_bloc + e, e, py + TAILLE_CASE - haut_du_bloc - e, Color::new(1.0, 1.0, 1.0, 0.18));
        }
    }
    if !meme(1, 0) {
        draw_rectangle(px + TAILLE_CASE - e, haut_du_bloc, e, py + TAILLE_CASE - haut_du_bloc, contour);
    }
    if !facade && !meme(0, 1) {
        draw_rectangle(px, py + TAILLE_CASE - e, TAILLE_CASE, e, contour);
    }
}

/// Cette case est-elle le phare ?
pub fn est_phare(carte: &Carte, x: i32, y: i32) -> bool {
    carte.case(Position { x, y }) == Some(Case::Phare)
}

/// Une tour de village (2 cases au sol, 3 de large).
pub fn dessiner_donjon(tuiles: &Tuiles, numero: usize, px: f32, py: f32) {
    let image = &tuiles.donjons[numero];
    let largeur = image.width() * ECHELLE;
    let hauteur = image.height() * ECHELLE;
    draw_ellipse(px + 1.5 * TAILLE_CASE, py + TAILLE_CASE - 4.0, largeur * 0.5, 12.0, 0.0, Color::new(0.0, 0.0, 0.0, 0.25));
    draw_texture_ex(image, px + 1.5 * TAILLE_CASE - largeur / 2.0, py + TAILLE_CASE - hauteur, WHITE, taille(largeur, hauteur));
}

/// Un morceau de tapis rouge, bordé d'or sur les côtés qui ne touchent pas un autre tapis.
pub fn dessiner_tapis(carte: &Carte, tuiles: &Tuiles, x: i32, y: i32, px: f32, py: f32) {
    draw_texture_ex(&tuiles.tapis, px, py, WHITE, taille(TAILLE_CASE, TAILLE_CASE));
    for (cote, (dx, dy)) in [(0, -1), (1, 0), (0, 1), (-1, 0)].into_iter().enumerate() {
        if !matches!(carte.case(Position { x: x + dx, y: y + dy }), Some(Case::Tapis) | Some(Case::Trone)) {
            draw_texture_ex(&tuiles.bord_tapis.cotes[cote], px, py, WHITE, taille(TAILLE_CASE, TAILLE_CASE));
        }
    }
}

/// Une case de lave de l'arène finale.
pub fn dessiner_lave(carte: &Carte, x: i32, y: i32, px: f32, py: f32, temps: f32) {
    draw_rectangle(px, py, TAILLE_CASE, TAILLE_CASE, rgb(150, 40, 16));
    for k in 0..4 {
        let phase = temps * (0.8 + bruit(x, y + k, 160)) + 6.0 * bruit(x, y + k, 161);
        let eclat = 0.5 + 0.5 * phase.sin();
        let bx = px + TAILLE_CASE * (0.15 + 0.7 * bruit(x + k, y, 162));
        let by = py + TAILLE_CASE * (0.15 + 0.7 * bruit(x, y - k, 163));
        let r = TAILLE_CASE * (0.12 + 0.1 * bruit(x - k, y, 164));
        draw_ellipse(bx, by, r * 1.4, r, 0.0, Color::new(1.0, 0.45 + 0.3 * eclat, 0.08, 1.0));
        if k == 0 {
            draw_circle(bx, by, 2.0 + 2.0 * eclat, rgb(255, 230, 140));
        }
    }
    let rebord = rgb(255, 170, 60);
    for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
        if carte.case(Position { x: x + dx, y: y + dy }) != Some(Case::Dalle) {
            continue;
        }
        match (dx, dy) {
            (0, -1) => draw_rectangle(px, py, TAILLE_CASE, 3.0, rebord),
            (0, 1) => draw_rectangle(px, py + TAILLE_CASE - 3.0, TAILLE_CASE, 3.0, rebord),
            (-1, 0) => draw_rectangle(px, py, 3.0, TAILLE_CASE, rebord),
            _ => draw_rectangle(px + TAILLE_CASE - 3.0, py, 3.0, TAILLE_CASE, rebord),
        }
    }
}

/// Le trône du boss, avec son ombre.
pub fn dessiner_trone(tuiles: &Tuiles, px: f32, py: f32) {
    ombre(px, py, 22.0);
    poser(&tuiles.trone, px, py, 0.0, false);
}

/// Une torche sur son pied de fer : une flamme orange qui danse et un halo qui pulse.
pub fn dessiner_torche(tuiles: &Tuiles, x: i32, px: f32, py: f32, temps: f32) {
    let e = ECHELLE;
    let cx = px + TAILLE_CASE / 2.0;
    let bas = py + TAILLE_CASE;
    let halo = 0.16 + 0.08 * (temps * 3.0 + x as f32).sin();
    draw_circle(cx, bas - 16.0 * e, 34.0, Color::new(1.0, 0.6, 0.2, halo));
    draw_circle(cx, bas - 16.0 * e, 20.0, Color::new(1.0, 0.7, 0.3, halo));
    ombre(px, py, 8.0);
    poser(&tuiles.torche, px, py, 0.0, false);
    let danse = ((temps * 10.0 + x as f32).sin() * 1.0).round() * e;
    draw_circle(cx, bas - 17.0 * e, 3.0 * e, rgb(230, 90, 30));
    draw_triangle(vec2(cx - 3.0 * e, bas - 17.0 * e), vec2(cx + 3.0 * e, bas - 17.0 * e), vec2(cx + danse, bas - 25.0 * e), rgb(230, 90, 30));
    draw_circle(cx, bas - 17.0 * e, 2.0 * e, rgb(255, 170, 50));
    draw_triangle(vec2(cx - 2.0 * e, bas - 17.0 * e), vec2(cx + 2.0 * e, bas - 17.0 * e), vec2(cx + danse / 2.0, bas - 22.0 * e), rgb(255, 170, 50));
    draw_circle(cx, bas - 17.0 * e, e, rgb(255, 240, 170));
}

/// L'intérieur d'une maison.
pub fn dessiner_interieur(partie: &Partie, tuiles: &Tuiles, camera: (f32, f32), affichage: &Affichage) {
    let carte = partie.carte_actuelle();
    let images = &tuiles.interieur;
    let (largeur, hauteur) = (carte.largeur() as i32, carte.hauteur() as i32);
    let temps = affichage.temps;
    let e = ECHELLE;
    let mur_sombre = rgb(58, 38, 28);
    let arete = rgb(138, 90, 52);
    clear_background(rgb(10, 8, 16));

    for y in 0..hauteur {
        for x in 0..largeur {
            let (px, py) = a_l_ecran(x as f32, y as f32, camera);
            let au_fond = y < 2 && x > 0 && x < largeur - 1;
            match carte.case(Position { x, y }) {
                Some(Case::Parquet) | Some(Case::Meuble) | Some(Case::Paillasson) => {
                    draw_texture_ex(&images.parquet[((x + y) % 2) as usize], px, py, WHITE, taille(TAILLE_CASE, TAILLE_CASE));
                }
                Some(Case::MurInterieur) if au_fond => {
                    if y == 0 {
                        draw_texture_ex(&images.mur, px, py, WHITE, taille(TAILLE_CASE, 2.0 * TAILLE_CASE));
                    }
                }
                Some(Case::MurInterieur) => {
                    draw_rectangle(px, py, TAILLE_CASE, TAILLE_CASE, mur_sombre);
                    if x == 0 {
                        draw_rectangle(px + TAILLE_CASE - e, py, e, TAILLE_CASE, arete);
                    } else if x == largeur - 1 {
                        draw_rectangle(px, py, e, TAILLE_CASE, arete);
                    } else if y == hauteur - 1 {
                        draw_rectangle(px, py, TAILLE_CASE, e, arete);
                        if carte.case(Position { x, y: y - 1 }) == Some(Case::Paillasson) {
                            draw_rectangle(px, py + e, TAILLE_CASE, TAILLE_CASE - e, rgb(60, 46, 40));
                        }
                    }
                }
                _ => {}
            }
        }
    }
    let (fond_x, fond_y) = a_l_ecran(1.0, 0.0, camera);
    let largeur_fond = (largeur - 2) as f32 * TAILLE_CASE;
    draw_rectangle(fond_x, fond_y + 2.0 * TAILLE_CASE, largeur_fond, 3.0 * e, Color::new(0.0, 0.0, 0.0, 0.3));
    for (image, colonne) in [(&images.fenetre, 4.4), (&images.tableau, 8.6), (&images.fenetre, 11.75)] {
        let (px, py) = a_l_ecran(colonne, 0.0, camera);
        draw_texture_ex(image, px, py + 5.0 * e, WHITE, taille(image.width() * e, image.height() * e));
    }
    for i in 0..largeur {
        let position = Position { x: i, y: hauteur - 2 };
        if carte.case(position) == Some(Case::Paillasson) {
            let (px, py) = a_l_ecran(position.x as f32, position.y as f32, camera);
            draw_texture_ex(&images.paillasson, px, py + 2.0 * e, WHITE, taille(32.0 * e, 12.0 * e));
            break;
        }
    }

    for y in 0..hauteur {
        for (position, meuble) in &carte.meubles {
            let (_, h) = meuble.taille();
            if position.y + h - 1 == y {
                dessiner_meuble(tuiles, *meuble, *position, camera, temps);
            }
        }
        dessiner_rangee_des_heros(partie, tuiles, y, camera, affichage);
    }
}

/// Un meuble, posé sur le bas de sa place, avec la lueur du feu pour la cheminée.
pub fn dessiner_meuble(tuiles: &Tuiles, meuble: Meuble, position: Position, camera: (f32, f32), temps: f32) {
    let images = &tuiles.interieur;
    let image = match meuble {
        Meuble::Cuisine => &images.cuisine,
        Meuble::Cheminee => &images.cheminee[((temps * 5.0) as usize) % 2],
        Meuble::Bibliotheque => &images.bibliotheque,
        Meuble::Plante => &images.plante,
        Meuble::Tabouret => &images.tabouret,
        Meuble::Table => &images.table,
        Meuble::Lit => &images.lit,
    };
    let e = ECHELLE;
    let (largeur, hauteur) = meuble.taille();
    let (px, py) = a_l_ecran(position.x as f32, position.y as f32, camera);
    let (l, h) = (image.width() * e, image.height() * e);
    let gauche = px + (largeur as f32 * TAILLE_CASE - l) / 2.0;
    let haut = py + hauteur as f32 * TAILLE_CASE - h;
    draw_ellipse(px + largeur as f32 * TAILLE_CASE / 2.0, py + hauteur as f32 * TAILLE_CASE - 4.0, l * 0.45, 6.0, 0.0, Color::new(0.0, 0.0, 0.0, 0.25));
    draw_texture_ex(image, gauche, haut, WHITE, taille(l, h));

    if meuble == Meuble::Cheminee {
        let lueur = 0.14 + 0.05 * (temps * 7.0).sin();
        draw_circle(gauche + l / 2.0, haut + h - 8.0 * e, 60.0, Color::new(1.0, 0.6, 0.2, lueur));
    }
}

/// Neige en montagne, vent de sable au désert, lucioles ailleurs.
pub fn dessiner_meteo(affichage: &Affichage) {
    match affichage.lieu {
        Some(Ambiance::Nature(Biome::Montagne)) => draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.6, 0.75, 1.0, 0.08)),
        Some(Ambiance::Nature(Biome::Desert)) => draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(1.0, 0.7, 0.3, 0.07)),
        Some(Ambiance::Citadelle) | Some(Ambiance::Arene) => draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.5, 0.0, 0.1, 0.16)),
        Some(Ambiance::Nature(Biome::Foret)) | Some(Ambiance::Nature(Biome::Mer)) | Some(Ambiance::Maison) | Some(Ambiance::Tour(_)) | None => {}
    }
    for p in &affichage.particules {
        match affichage.lieu {
            Some(Ambiance::Nature(Biome::Montagne)) => draw_rectangle(p.x, p.y, 3.0 * p.vitesse, 3.0 * p.vitesse, Color::new(1.0, 1.0, 1.0, 0.85)),
            Some(Ambiance::Nature(Biome::Desert)) => draw_rectangle(p.x, p.y, 14.0 * p.vitesse, 2.0, Color::new(0.95, 0.85, 0.6, 0.45)),
            Some(Ambiance::Citadelle) | Some(Ambiance::Arene) => {
                let eclat = 0.5 + 0.5 * (affichage.temps * 5.0 + p.phase).sin();
                draw_rectangle(p.x, p.y, 3.0, 3.0, Color::new(1.0, 0.45, 0.1, 0.4 + 0.5 * eclat));
            }
            Some(Ambiance::Nature(Biome::Foret)) | Some(Ambiance::Nature(Biome::Mer)) | Some(Ambiance::Maison) | Some(Ambiance::Tour(_)) | None => {
                let eclat = 0.5 + 0.5 * (affichage.temps * 2.0 + p.phase).sin();
                if p.vitesse > 1.15 {
                    draw_circle(p.x, p.y, 2.5, Color::new(0.95, 1.0, 0.6, 0.5 * eclat));
                }
            }
        }
    }
}
