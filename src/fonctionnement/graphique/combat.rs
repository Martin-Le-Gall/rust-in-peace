use super::*;

/// Tout ce qui bouge pendant un combat, par-dessus la scène.
pub fn dessiner_combat(partie: &Partie, camera: (f32, f32), affichage: &Affichage) {
    if affichage.age_coup < DUREE_COUP {
        let (cx, cy) = centre_du_heros(partie, affichage);
        let t = affichage.age_coup / DUREE_COUP;
        dessiner_arme(partie.heros.inventaire.arme.as_ref(), cx, cy, affichage.angle_coup, t);
    }
    for sort in &partie.sorts {
        let (px, py) = a_l_ecran(sort.x, sort.y, camera);
        dessiner_sort(&sort.element, px, py - 3.0 * ECHELLE, sort.dx, sort.dy, affichage.temps);
    }
    if let Some(souffle) = &partie.souffle {
        dessiner_souffle(souffle, camera, affichage.temps);
    }
    for coup in &partie.coups_armes {
        dessiner_coup_arme(coup, camera, affichage.temps);
    }
    for projectile in &partie.projectiles {
        dessiner_projectile(projectile, camera, affichage.temps);
    }
    for coup in &affichage.coups_ennemis {
        dessiner_coup_ennemi(coup, partie, camera, affichage);
    }
    for chiffre in &affichage.chiffres {
        let (px, py) = a_l_ecran(chiffre.position.x as f32, chiffre.position.y as f32, camera);
        let t = chiffre.age / DUREE_CHIFFRE;
        let l = measure_text(&chiffre.texte, None, 26, 1.0).width;
        let mut couleur = chiffre.couleur;
        couleur.a = 1.0 - t * t;
        texte_ombre(&chiffre.texte, px + (TAILLE_CASE - l) / 2.0, py - t * TAILLE_CASE * 0.8, 26.0, couleur);
    }
}

/// Le coup d'arme, vu de dessus, à l'instant `t` (de 0 à 1) de son animation.
pub fn dessiner_arme(arme: Option<&Arme>, cx: f32, cy: f32, angle: f32, t: f32) {
    let e = ECHELLE;
    let point = |a: f32, distance: f32| (cx + a.cos() * distance, cy + a.sin() * distance);
    let bois = rgb(120, 78, 40);
    let acier = rgb(214, 222, 232);
    let reflet = Color::new(1.0, 1.0, 1.0, 0.8);

    match arme {
        Some(Arme::Epee) | Some(Arme::Hache) => {
            let hache = matches!(arme, Some(Arme::Hache));
            let (ouverture, longueur) = if hache { (2.4, 20.0 * e) } else { (2.0, 22.0 * e) };
            let depart = angle - ouverture / 2.0;
            let a = depart + ouverture * (1.0 - (1.0 - t) * (1.0 - t));
            let morceaux = 8;
            for k in 0..morceaux {
                let a1 = depart + (a - depart) * k as f32 / morceaux as f32;
                let a2 = depart + (a - depart) * (k + 1) as f32 / morceaux as f32;
                let (x1, y1) = point(a1, longueur);
                let (x2, y2) = point(a2, longueur);
                let (x3, y3) = point(a2, 8.0 * e);
                let alpha = 0.35 * (k + 1) as f32 / morceaux as f32 * (1.0 - t);
                draw_triangle(vec2(x1, y1), vec2(x2, y2), vec2(x3, y3), Color::new(1.0, 1.0, 1.0, alpha));
            }
            let (mx, my) = point(a, 3.0 * e);
            let (gx, gy) = point(a, 7.0 * e);
            let (bx, by) = point(a, longueur);
            if hache {
                draw_line(mx, my, bx, by, 2.5 * e, bois);
                let (hx, hy) = point(a, longueur - 4.0 * e);
                let (nx, ny) = ((a + 1.57).cos() * 6.0 * e, (a + 1.57).sin() * 6.0 * e);
                let (fx, fy) = point(a, longueur + 3.0 * e);
                draw_triangle(vec2(hx + nx, hy + ny), vec2(hx - nx * 0.3, hy - ny * 0.3), vec2(fx + nx * 0.6, fy + ny * 0.6), acier);
                draw_line(hx + nx, hy + ny, fx + nx * 0.6, fy + ny * 0.6, e, reflet);
            } else {
                draw_line(mx, my, gx, gy, 2.0 * e, bois);
                let (nx, ny) = ((a + 1.57).cos() * 3.5 * e, (a + 1.57).sin() * 3.5 * e);
                draw_line(gx - nx, gy - ny, gx + nx, gy + ny, 2.0 * e, rgb(232, 190, 80));
                draw_line(gx, gy, bx, by, 2.5 * e, acier);
                draw_line(gx, gy, bx, by, 0.8 * e, reflet);
            }
        }
        Some(Arme::Lance) => {
            let allonge = (t * std::f32::consts::PI).sin();
            let pointe = 14.0 * e + allonge * 28.0 * e;
            let (ax, ay) = point(angle, pointe - 30.0 * e);
            let (px, py) = point(angle, pointe);
            draw_line(ax, ay, px, py, 1.8 * e, bois);
            let (nx, ny) = ((angle + 1.57).cos() * 3.0 * e, (angle + 1.57).sin() * 3.0 * e);
            let (bx, by) = point(angle, pointe - 2.0 * e);
            let (tx, ty) = point(angle, pointe + 7.0 * e);
            draw_triangle(vec2(bx + nx, by + ny), vec2(bx - nx, by - ny), vec2(tx, ty), acier);
            draw_line(bx, by, tx, ty, 0.8 * e, reflet);
            if allonge > 0.7 {
                let (sx, sy) = point(angle, pointe - 20.0 * e);
                draw_line(sx + nx * 2.0, sy + ny * 2.0, px + nx * 2.0, py + ny * 2.0, e * 0.6, Color::new(1.0, 1.0, 1.0, 0.4));
            }
        }
        None => {
            let allonge = (t * std::f32::consts::PI).sin();
            let (fx, fy) = point(angle, 6.0 * e + allonge * 10.0 * e);
            draw_circle(fx, fy, 3.2 * e, rgb(60, 36, 30));
            draw_circle(fx, fy, 2.5 * e, rgb(240, 196, 160));
            if allonge > 0.8 {
                draw_circle_lines(fx, fy, 5.5 * e, e * 0.7, Color::new(1.0, 1.0, 1.0, 0.6));
            }
        }
    }
}

/// Couleurs d'un sortilège selon son élément : le cœur et le halo.
pub fn couleurs_element(element: &Element) -> (Color, Color) {
    match element {
        Element::Feu => (rgb(255, 210, 80), rgb(240, 80, 30)),
        Element::Eau => (rgb(190, 235, 255), rgb(40, 120, 230)),
        Element::Terre => (rgb(214, 230, 120), rgb(110, 150, 50)),
        Element::Glace => (rgb(240, 252, 255), rgb(120, 210, 240)),
    }
}

/// Un sortilège en vol : une boule qui pulse, avec sa traînée derrière elle.
pub fn dessiner_sort(element: &Element, px: f32, py: f32, dx: f32, dy: f32, temps: f32) {
    let e = ECHELLE;
    let (coeur, halo) = couleurs_element(element);
    let pulse = 1.0 + 0.15 * (temps * 25.0).sin();
    for k in (1..=6).rev() {
        let recul = k as f32 * 3.0 * e;
        let alpha = 0.5 * (1.0 - k as f32 / 7.0);
        let rayon = (4.0 - k as f32 * 0.5).max(1.0) * e;
        draw_circle(px - dx * recul, py - dy * recul, rayon, Color::new(halo.r, halo.g, halo.b, alpha));
    }
    draw_circle(px, py, 7.0 * e * pulse, Color::new(halo.r, halo.g, halo.b, 0.25));
    draw_circle(px, py, 4.0 * e * pulse, halo);
    draw_circle(px, py, 2.5 * e, coeur);
    draw_circle(px - 0.8 * e, py - 0.8 * e, e, WHITE);
    match element {
        Element::Feu => {
            let f = (temps * 30.0).sin() * 2.0 * e;
            draw_circle(px - dx * 5.0 * e + dy * f, py - dy * 5.0 * e - dx * f, 1.5 * e, rgb(255, 160, 40));
        }
        Element::Glace => {
            let a = temps * 8.0;
            let (sx, sy) = (px + a.cos() * 6.0 * e, py + a.sin() * 6.0 * e);
            draw_triangle(vec2(sx, sy - 1.5 * e), vec2(sx - e, sy + e), vec2(sx + e, sy + e), coeur);
        }
        Element::Eau => {
            draw_circle_lines(px, py, 5.5 * e * pulse, e * 0.6, Color::new(coeur.r, coeur.g, coeur.b, 0.6));
        }
        Element::Terre => {
            let a = temps * 6.0;
            draw_rectangle(px + a.cos() * 5.0 * e - e, py + a.sin() * 5.0 * e - e, 2.0 * e, 2.0 * e, rgb(120, 90, 50));
        }
    }
}

/// Petit élan de l'attaquant vers le héros pendant son coup (en pixels, `(0, 0)` sinon).
pub fn fente(partie: &Partie, affichage: &Affichage, position: Position) -> (f32, f32) {
    let vers = |cible: Position| {
        let (vx, vy) = ((cible.x - position.x) as f32, (cible.y - position.y) as f32);
        let longueur = (vx * vx + vy * vy).sqrt().max(1.0);
        (vx / longueur, vy / longueur)
    };
    for coup in &affichage.coups_ennemis {
        if coup.de == position {
            let (vx, vy) = vers(coup.sur);
            let elan = (coup.age / DUREE_COUP_ENNEMI * std::f32::consts::PI).sin() * 0.3 * TAILLE_CASE;
            return (vx * elan, vy * elan);
        }
    }
    for coup in &partie.coups_armes {
        if coup.de == position {
            let (vx, vy) = vers(coup.cible);
            let avance = (coup.age / PREPARATION_COUP).min(1.0);
            let recul = -0.18 * TAILLE_CASE * avance;
            let tremble = (affichage.temps * 60.0).sin() * 1.5 * ECHELLE * avance;
            return (vx * recul + tremble, vy * recul);
        }
    }
    (0.0, 0.0)
}

/// Un coup au corps à corps en préparation.
pub fn dessiner_coup_arme(coup: &CoupArme, camera: (f32, f32), temps: f32) {
    let e = ECHELLE;
    let avance = (coup.age / PREPARATION_COUP).min(1.0);
    let (px, py) = a_l_ecran(coup.cible.x as f32, coup.cible.y as f32, camera);
    let clignote = 0.5 + 0.5 * (temps * (10.0 + 25.0 * avance)).sin();
    draw_rectangle(px, py, TAILLE_CASE, TAILLE_CASE, Color::new(0.9, 0.1, 0.05, 0.1 + 0.2 * clignote * avance));
    draw_rectangle_lines(px + e, py + e, TAILLE_CASE - 2.0 * e, TAILLE_CASE - 2.0 * e, e, Color::new(1.0, 0.3, 0.1, 0.3 + 0.5 * avance));
    let (cx, cy) = (px + TAILLE_CASE / 2.0, py + TAILLE_CASE / 2.0);
    let rayon = TAILLE_CASE * (0.55 - 0.35 * avance);
    let rouge = Color::new(1.0, 0.2, 0.1, 0.5 + 0.5 * avance);
    draw_circle_lines(cx, cy, rayon, 1.5 * e, rouge);
    for k in 0..4 {
        let a = k as f32 * std::f32::consts::FRAC_PI_2 + std::f32::consts::FRAC_PI_4;
        let (dx, dy) = (a.cos(), a.sin());
        draw_line(cx + dx * rayon, cy + dy * rayon, cx + dx * (rayon + 3.0 * e), cy + dy * (rayon + 3.0 * e), 1.5 * e, rouge);
    }
}

/// Un coup d'ennemi au contact, dessiné sur la case visée, venant du côté de l'attaquant.
pub fn dessiner_coup_ennemi(coup: &CoupEnnemi, partie: &Partie, camera: (f32, f32), affichage: &Affichage) {
    let e = ECHELLE;
    let t = (coup.age / DUREE_COUP_ENNEMI).min(1.0);
    let (hx, hy) = if coup.sur == partie.heros.position {
        centre_du_heros(partie, affichage)
    } else {
        let (px, py) = a_l_ecran(coup.sur.x as f32, coup.sur.y as f32, camera);
        (px + TAILLE_CASE / 2.0, py + TAILLE_CASE / 2.0 - 3.0 * e)
    };
    let (ax, ay) = a_l_ecran(coup.de.x as f32, coup.de.y as f32, camera);
    let (ax, ay) = (ax + TAILLE_CASE / 2.0, ay + TAILLE_CASE / 2.0 - 3.0 * e);
    let angle = (hy - ay).atan2(hx - ax);
    let fondu = 1.0 - t * t;
    let avec = |c: Color, a: f32| Color::new(c.r, c.g, c.b, a * fondu);

    match coup.coup {
        Coup::Lame | Coup::Massue => {
            let lourd = coup.coup == Coup::Massue;
            let rayon = ((hx - ax).powi(2) + (hy - ay).powi(2)).sqrt().max(TAILLE_CASE * 0.8);
            let (couleur, epaisseur) = if lourd { (rgb(150, 105, 60), 5.0 * e) } else { (rgb(235, 240, 250), 3.0 * e) };
            let tete = -0.9 + 1.8 * t;
            for k in 0..8 {
                let a1 = angle + tete - k as f32 * 0.12;
                let a2 = a1 - 0.12;
                let largeur = epaisseur * (1.0 - k as f32 / 9.0);
                let alpha = 1.0 - k as f32 / 8.0;
                draw_line(ax + a1.cos() * rayon, ay + a1.sin() * rayon, ax + a2.cos() * rayon, ay + a2.sin() * rayon, largeur, avec(couleur, alpha));
            }
            if lourd && t > 0.45 {
                let choc = (t - 0.45) / 0.55;
                let sol = hy + 5.0 * e;
                draw_ellipse_lines(hx, sol, 6.0 * e + choc * 12.0 * e, 2.0 * e + choc * 4.0 * e, 0.0, 1.5 * e, avec(rgb(190, 160, 110), 1.0 - choc));
                for k in 0..4 {
                    let a = k as f32 * 1.7 + 0.4;
                    let (cx, cy) = (hx + a.cos() * choc * 10.0 * e, sol - choc * (1.0 - choc) * 16.0 * e + a.sin() * 2.0 * e);
                    draw_rectangle(cx - e, cy - e, 2.0 * e, 2.0 * e, avec(rgb(120, 96, 70), 1.0 - choc));
                }
            }
        }
        Coup::Griffes => {
            let a = angle + 0.7;
            let (ux, uy) = (a.cos(), a.sin());
            let (nx, ny) = (-uy, ux);
            let trace = (t / 0.5).min(1.0);
            for k in -1..=1 {
                let decale = k as f32 * 3.0 * e;
                let (x0, y0) = (hx - ux * 7.0 * e + nx * decale, hy - uy * 7.0 * e + ny * decale);
                let (x1, y1) = (x0 + ux * 14.0 * e * trace, y0 + uy * 14.0 * e * trace);
                draw_line(x0, y0, x1, y1, 2.5 * e, avec(rgb(200, 30, 40), 0.9));
                draw_line(x0, y0, x1, y1, e, avec(WHITE, 0.9));
            }
        }
        Coup::Crocs => {
            let ecart = (1.0 - (t / 0.4).min(1.0)) * 7.0 * e + e;
            for k in 0..4 {
                let x = hx - 6.0 * e + k as f32 * 4.0 * e;
                let haut = hy - ecart;
                let bas = hy + ecart;
                draw_triangle(vec2(x, haut - 3.0 * e), vec2(x + 4.0 * e, haut - 3.0 * e), vec2(x + 2.0 * e, haut + 2.0 * e), avec(WHITE, 1.0));
                draw_triangle(vec2(x, bas + 3.0 * e), vec2(x + 4.0 * e, bas + 3.0 * e), vec2(x + 2.0 * e, bas - 2.0 * e), avec(WHITE, 1.0));
            }
            draw_line(hx - 7.0 * e, hy - ecart - 3.0 * e, hx + 9.0 * e, hy - ecart - 3.0 * e, e, avec(rgb(140, 30, 40), 0.9));
            draw_line(hx - 7.0 * e, hy + ecart + 3.0 * e, hx + 9.0 * e, hy + ecart + 3.0 * e, e, avec(rgb(140, 30, 40), 0.9));
        }
        Coup::Poing => {
            let taille_eclat = 4.0 * e + t * 8.0 * e;
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::TAU / 8.0 + 0.2;
                let longueur = if k % 2 == 0 { taille_eclat } else { taille_eclat * 0.6 };
                draw_line(hx + a.cos() * 2.0 * e, hy + a.sin() * 2.0 * e, hx + a.cos() * longueur, hy + a.sin() * longueur, 1.5 * e, avec(rgb(255, 210, 80), 1.0));
            }
            draw_circle_lines(hx, hy, 3.0 * e + t * 10.0 * e, e, avec(rgb(255, 150, 50), 1.0));
            draw_circle(hx, hy, 2.5 * e * (1.0 - t), avec(WHITE, 1.0));
        }
    }
}

/// Un projectile ennemi en vol, à hauteur du corps, avec une traînée derrière lui.
pub fn dessiner_projectile(projectile: &Projectile, camera: (f32, f32), temps: f32) {
    let e = ECHELLE;
    let (px, py) = a_l_ecran(projectile.x, projectile.y, camera);
    let py = py - 3.0 * e;
    let (dx, dy) = (projectile.dx, projectile.dy);
    let (nx, ny) = (-dy, dx);
    let pointe = |avant: f32, arriere: f32, cote: f32, couleur: Color| {
        let tete = vec2(px + dx * avant, py + dy * avant);
        let queue = vec2(px - dx * arriere, py - dy * arriere);
        let gauche = vec2(px + nx * cote, py + ny * cote);
        let droite = vec2(px - nx * cote, py - ny * cote);
        draw_triangle(tete, gauche, droite, couleur);
        draw_triangle(queue, gauche, droite, couleur);
    };
    match projectile.tir {
        Tir::BouleMagique => {
            let violet = rgb(170, 80, 220);
            for k in (1..=5).rev() {
                let recul = k as f32 * 3.0 * e;
                let alpha = 0.45 * (1.0 - k as f32 / 6.0);
                draw_circle(px - dx * recul, py - dy * recul, (3.0 - k as f32 * 0.4).max(1.0) * e, Color::new(violet.r, violet.g, violet.b, alpha));
            }
            let pulse = 1.0 + 0.2 * (temps * 20.0).sin();
            draw_circle(px, py, 6.0 * e * pulse, Color::new(violet.r, violet.g, violet.b, 0.25));
            draw_circle(px, py, 3.5 * e, violet);
            draw_circle(px, py, 2.0 * e, rgb(240, 180, 255));
            for k in 0..2 {
                let a = temps * 9.0 + k as f32 * std::f32::consts::PI;
                let (sx, sy) = (px + a.cos() * 6.0 * e, py + a.sin() * 6.0 * e);
                draw_line(sx - 1.5 * e, sy, sx + 1.5 * e, sy, 0.8 * e, rgb(255, 230, 255));
                draw_line(sx, sy - 1.5 * e, sx, sy + 1.5 * e, 0.8 * e, rgb(255, 230, 255));
            }
        }
        Tir::BouleDeFeu => {
            for k in (1..=7).rev() {
                let recul = k as f32 * 2.5 * e;
                let flamme = (temps * 30.0 + k as f32).sin() * 1.5 * e;
                let alpha = 0.7 * (1.0 - k as f32 / 8.0);
                let couleur = if k < 3 { rgb(255, 170, 50) } else { rgb(220, 70, 30) };
                draw_circle(px - dx * recul + nx * flamme, py - dy * recul + ny * flamme, (4.0 - k as f32 * 0.45).max(1.0) * e, Color::new(couleur.r, couleur.g, couleur.b, alpha));
            }
            draw_circle(px, py, 7.0 * e, Color::new(1.0, 0.45, 0.1, 0.25));
            draw_circle(px, py, 4.5 * e, rgb(225, 70, 30));
            draw_circle(px + dx * e, py + dy * e, 3.0 * e, rgb(255, 150, 40));
            draw_circle(px + dx * 1.5 * e, py + dy * 1.5 * e, 1.6 * e, rgb(255, 235, 140));
        }
        Tir::Epines => {
            for k in 1..=4 {
                let recul = k as f32 * 3.5 * e;
                let tremble = (temps * 18.0 + k as f32 * 2.0).sin() * 1.5 * e;
                draw_rectangle(px - dx * recul + nx * tremble - 0.5 * e, py - dy * recul + ny * tremble - 0.5 * e, e, e, Color::new(0.35, 0.6, 0.25, 0.8 - k as f32 * 0.15));
            }
            pointe(7.0 * e, 4.0 * e, 2.2 * e, rgb(34, 70, 34));
            pointe(5.5 * e, 2.5 * e, 1.2 * e, rgb(96, 150, 62));
            draw_circle(px - dx * 2.0 * e + nx * 2.0 * e, py - dy * 2.0 * e + ny * 2.0 * e, e, rgb(140, 30, 60));
        }
        Tir::Glace => {
            for k in 1..=5 {
                let recul = k as f32 * 3.0 * e;
                let alpha = 0.8 * (1.0 - k as f32 / 6.0) * (0.6 + 0.4 * (temps * 25.0 + k as f32).sin());
                draw_rectangle(px - dx * recul - 0.5 * e, py - dy * recul - 0.5 * e, e, e, Color::new(0.85, 0.95, 1.0, alpha));
            }
            draw_circle(px, py, 6.0 * e, Color::new(0.6, 0.85, 1.0, 0.2));
            pointe(7.0 * e, 4.0 * e, 2.8 * e, rgb(120, 190, 240));
            pointe(5.0 * e, 2.0 * e, 1.4 * e, rgb(210, 240, 255));
            draw_line(px - dx * 2.0 * e, py - dy * 2.0 * e, px + dx * 5.0 * e, py + dy * 5.0 * e, 0.6 * e, WHITE);
        }
        Tir::Boulette => {
            let vert = rgb(150, 220, 90);
            for k in 1..=3 {
                let recul = k as f32 * 2.5 * e;
                draw_circle(px - dx * recul, py - dy * recul, (2.0 - k as f32 * 0.4) * e, Color::new(vert.r, vert.g, vert.b, 0.5 - k as f32 * 0.12));
            }
            draw_circle(px, py, 2.5 * e, rgb(70, 140, 50));
            draw_circle(px - 0.5 * e, py - 0.5 * e, 1.5 * e, vert);
        }
    }
}

/// Le jet de flammes du Seigneur de l'ESEO.
pub fn dessiner_souffle(souffle: &Souffle, camera: (f32, f32), temps: f32) {
    let e = ECHELLE;
    let portee = souffle.portee as i32;
    let o = souffle.origine;
    for y in o.y - portee..=o.y + portee {
        for x in o.x - portee..=o.x + portee {
            let case = Position { x, y };
            if !souffle.contient(case) {
                continue;
            }
            let (px, py) = a_l_ecran(x as f32, y as f32, camera);
            if !souffle.brule() {
                let avance = souffle.age / PREPARATION_SOUFFLE;
                let clignote = 0.5 + 0.5 * (temps * (8.0 + 20.0 * avance)).sin();
                draw_rectangle(px, py, TAILLE_CASE, TAILLE_CASE, Color::new(0.9, 0.15, 0.05, 0.12 + 0.18 * clignote * avance));
                draw_rectangle_lines(px + e, py + e, TAILLE_CASE - 2.0 * e, TAILLE_CASE - 2.0 * e, e, Color::new(1.0, 0.35, 0.1, 0.5 * avance));
            } else {
                let fin = 1.0 - (souffle.age - PREPARATION_SOUFFLE) / (DUREE_SOUFFLE - PREPARATION_SOUFFLE);
                let fin = fin.clamp(0.0, 1.0);
                draw_rectangle(px, py, TAILLE_CASE, TAILLE_CASE, Color::new(1.0, 0.45, 0.1, 0.25 * fin));
                for k in 0..4 {
                    let graine = k as f32 * 1.9 + x as f32 * 3.1 + y as f32 * 1.7;
                    let fx = px + TAILLE_CASE * (0.25 + 0.5 * ((graine * 7.3).sin() * 0.5 + 0.5));
                    let fy = py + TAILLE_CASE * (0.3 + 0.5 * ((graine * 3.7).cos() * 0.5 + 0.5)) - (temps * 40.0 + graine * 10.0) % (4.0 * e);
                    let danse = 1.0 + 0.25 * (temps * 24.0 + graine).sin();
                    draw_circle(fx, fy, 5.0 * e * danse, Color::new(0.85, 0.2, 0.05, 0.7 * fin));
                    draw_circle(fx, fy - e, 3.4 * e * danse, Color::new(1.0, 0.55, 0.1, 0.85 * fin));
                    draw_circle(fx, fy - 1.5 * e, 1.8 * e, Color::new(1.0, 0.9, 0.5, fin));
                }
            }
        }
    }
}

/// Le viseur, sous la souris.
pub fn dessiner_viseur() {
    let (mx, my) = mouse_position();
    let blanc = Color::new(1.0, 1.0, 1.0, 0.85);
    draw_circle_lines(mx, my, 10.0, 2.0, Color::new(0.0, 0.0, 0.0, 0.5));
    draw_circle_lines(mx, my, 9.0, 2.0, blanc);
    for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        draw_line(mx + dx * 5.0, my + dy * 5.0, mx + dx * 13.0, my + dy * 13.0, 2.0, blanc);
    }
    draw_circle(mx, my, 1.5, blanc);
}

/// Le héros est-il blessé ?
pub fn est_blesse(competences: &Competences) -> bool {
    competences.pv < competences.pv_max - 0.5
}

/// Une barre de vie centrée sur `cx` : verte, puis jaune, puis rouge quand la vie baisse.
pub fn barre_de_vie(cx: f32, y: f32, largeur: f32, competences: &Competences) {
    let part = (competences.pv / competences.pv_max.max(1.0)).clamp(0.0, 1.0);
    let x = cx - largeur / 2.0;
    let couleur = if part > 0.5 {
        rgb(90, 200, 80)
    } else if part > 0.25 {
        rgb(235, 190, 50)
    } else {
        rgb(225, 60, 50)
    };
    draw_rectangle(x - 2.0, y - 2.0, largeur + 4.0, 9.0, Color::new(0.0, 0.0, 0.0, 0.7));
    draw_rectangle(x, y, largeur, 5.0, rgb(70, 30, 30));
    draw_rectangle(x, y, largeur * part, 5.0, couleur);
    draw_rectangle(x, y, largeur * part, 1.5, Color::new(1.0, 1.0, 1.0, 0.35));
}
