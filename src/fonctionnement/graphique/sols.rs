use super::*;

pub struct Plan {
    pub largeur: usize,
    pub hauteur: usize,
    pub batiment: Vec<i32>,
    pub styles: Vec<usize>,
    pub pente: Vec<usize>,
    pub rue: Vec<bool>,
    pub tour: Vec<bool>,
    pub arene: Option<(i32, i32, i32, i32)>,
    pub ancre_maison: Vec<i32>,
    pub styles_maisons: Vec<usize>,
}

pub struct Plans {
    pub monde: Plan,
    pub tour: Plan,
    pub arene: Plan,
}

/// Numéro d'une case dans les tableaux d'un plan de cette taille (None hors de la carte).
pub fn indice_dans(largeur: usize, hauteur: usize, x: i32, y: i32) -> Option<usize> {
    if x < 0 || y < 0 || x >= largeur as i32 || y >= hauteur as i32 {
        None
    } else {
        Some(y as usize * largeur + x as usize)
    }
}

impl Plan {
    /// Prépare tout ce qu'on peut calculer d'avance sur une carte.
    pub fn nouveau(carte: &Carte) -> Plan {
        let (l_carte, h_carte) = (carte.largeur(), carte.hauteur());
        let indice = move |x: i32, y: i32| indice_dans(l_carte, h_carte, x, y);
        let numero_de = move |x: i32, y: i32| y as usize * l_carte + x as usize;
        let n = l_carte * h_carte;
        let case = |x: i32, y: i32| carte.case(Position { x, y });
        let est_bat = |x: i32, y: i32| matches!(case(x, y), Some(Case::Mur) | Some(Case::Porte));

        let mut batiment = vec![-1; n];
        let mut styles = Vec::new();
        for y0 in 0..h_carte as i32 {
            for x0 in 0..l_carte as i32 {
                let i0 = numero_de(x0, y0);
                if !est_bat(x0, y0) || batiment[i0] >= 0 {
                    continue;
                }
                let id = styles.len() as i32;
                let mut a_visiter = vec![(x0, y0)];
                batiment[i0] = id;
                let mut pres_de_l_eseo = false;
                let mut pres_de_la_neige = false;
                while let Some((x, y)) = a_visiter.pop() {
                    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        let (vx, vy) = (x + dx, y + dy);
                        match case(vx, vy) {
                            Some(Case::Dalle) | Some(Case::Rempart) => pres_de_l_eseo = true,
                            Some(Case::Neige) | Some(Case::Sapin) | Some(Case::Rocher) => pres_de_la_neige = true,
                            _ => {}
                        }
                        if let Some(iv) = indice(vx, vy) {
                            if est_bat(vx, vy) && batiment[iv] < 0 {
                                batiment[iv] = id;
                                a_visiter.push((vx, vy));
                            }
                        }
                    }
                }
                let style = if pres_de_l_eseo {
                    3
                } else if pres_de_la_neige {
                    2
                } else if bruit(x0, y0, 17) < 0.55 {
                    0
                } else {
                    1
                };
                styles.push(style);
            }
        }

        let mut ancre_maison = vec![-1; n];
        let mut styles_maisons = Vec::new();
        for (numero, maison) in carte.maisons.iter().enumerate() {
            let (largeur, hauteur) = maison.modele.taille();
            let coin = maison.coin;
            if let Some(i) = indice(coin.x, coin.y + hauteur - 1) {
                ancre_maison[i] = numero as i32;
            }
            let mut pres_de_la_neige = false;
            for y in coin.y - 1..=coin.y + hauteur {
                for x in coin.x - 1..=coin.x + largeur {
                    pres_de_la_neige |= matches!(case(x, y), Some(Case::Neige) | Some(Case::Sapin) | Some(Case::Rocher));
                }
            }
            let style = if pres_de_la_neige {
                2
            } else if bruit(coin.x, coin.y, 17) < 0.55 {
                0
            } else {
                1
            };
            styles_maisons.push(style);
        }

        let mut pente = vec![0; n];
        let toit = |x: i32, y: i32, id: i32| -> bool {
            match indice(x, y) {
                Some(i) => batiment[i] == id && est_bat(x, y + 1),
                None => false,
            }
        };
        for y in 0..h_carte as i32 {
            for x in 0..l_carte as i32 {
                let i = numero_de(x, y);
                let id = batiment[i];
                if id < 0 || !toit(x, y, id) {
                    continue;
                }
                let mut d = [0; 4];
                for (k, (dx, dy)) in [(0, -1), (1, 0), (0, 1), (-1, 0)].iter().enumerate() {
                    let mut pas = 1;
                    while pas < 40 && toit(x + dx * pas, y + dy * pas, id) {
                        pas += 1;
                    }
                    d[k] = pas;
                }
                pente[i] = if d[0].min(d[2]) <= d[1].min(d[3]) {
                    if d[0] <= d[2] { 0 } else { 2 }
                } else if d[3] <= d[1] {
                    3
                } else {
                    1
                };
            }
        }

        let rue = carte.rues();
        let mut tour = vec![false; n];
        for y in 0..h_carte as i32 {
            for x in 0..l_carte as i32 {
                if case(x, y) != Some(Case::Rempart) {
                    continue;
                }
                let mut voisins = 0;
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        if case(x + dx, y + dy) == Some(Case::Rempart) {
                            voisins += 1;
                        }
                    }
                }
                tour[numero_de(x, y)] = voisins >= 7;
            }
        }

        let mut arene: Option<(i32, i32, i32, i32)> = None;
        for y in 0..h_carte as i32 {
            for x in 0..l_carte as i32 {
                if matches!(case(x, y), Some(Case::Arene) | Some(Case::MurArene)) {
                    arene = Some(match arene {
                        Some((x0, y0, x1, y1)) => (x0.min(x), y0.min(y), x1.max(x), y1.max(y)),
                        None => (x, y, x, y),
                    });
                }
            }
        }

        Plan { largeur: l_carte, hauteur: h_carte, batiment, styles, pente, rue, tour, arene, ancre_maison, styles_maisons }
    }

    /// Numéro d'une case dans les tableaux du plan (None hors de la carte).
    pub fn indice(&self, x: i32, y: i32) -> Option<usize> {
        indice_dans(self.largeur, self.hauteur, x, y)
    }

    /// Le numéro de la maison dont c'est la case du bas à gauche, s'il y en a une.
    pub fn maison_ancree(&self, x: i32, y: i32) -> Option<usize> {
        match self.indice(x, y) {
            Some(i) if self.ancre_maison[i] >= 0 => Some(self.ancre_maison[i] as usize),
            _ => None,
        }
    }

    /// Cette case est-elle une rue goudronnée ?
    pub fn est_rue(&self, x: i32, y: i32) -> bool {
        match self.indice(x, y) {
            Some(i) => self.rue[i],
            None => false,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Sol {
    Mer,
    EauDouce,
    Plage,
    Sable,
    Chemin,
    Rue,
    Dalle,
    Champ,
    Herbe,
    Neige,
    Glace,
}

/// Le sol sous une case, quand il est évident (None pour un mur, un rocher...).
pub fn sol_evident(case: Case) -> Option<Sol> {
    match case {
        Case::Herbe | Case::Arbre | Case::Lampadaire => Some(Sol::Herbe),
        Case::PorteArene | Case::Lave => Some(Sol::Dalle),
        Case::Chemin => Some(Sol::Chemin),
        Case::Champ => Some(Sol::Champ),
        Case::Riviere | Case::Pont | Case::Oasis => Some(Sol::EauDouce),
        Case::Sable | Case::Cactus | Case::Palmier | Case::Tente => Some(Sol::Sable),
        Case::Plage => Some(Sol::Plage),
        Case::Eau | Case::Ponton => Some(Sol::Mer),
        Case::Neige => Some(Sol::Neige),
        Case::LacGele => Some(Sol::Glace),
        Case::Dalle | Case::Arene | Case::MurArene => Some(Sol::Dalle),
        Case::Rocher
        | Case::Sapin
        | Case::Mur
        | Case::Porte
        | Case::Cloture
        | Case::Puits
        | Case::Ruine
        | Case::Phare
        | Case::Rempart
        | Case::Maison => None,
        Case::Parquet | Case::MurInterieur | Case::Meuble | Case::Paillasson => None,
        Case::Donjon | Case::EntreeDonjon => None,
        Case::Tapis | Case::Trone | Case::Torche | Case::Sortie => Some(Sol::Dalle),
    }
}

/// Le sol sous la case (x, y).
pub fn sol_en(carte: &Carte, plan: &Plan, x: i32, y: i32) -> Sol {
    let case = match carte.case(Position { x, y }) {
        Some(case) => case,
        None => return Sol::Mer,
    };
    if let Some(sol) = sol_evident(case) {
        if sol == Sol::Chemin && plan.est_rue(x, y) {
            return Sol::Rue;
        }
        return sol;
    }
    let mut eau_vue = false;
    for rayon in 1..6 {
        for (dx, dy) in [(0, 1), (-1, 0), (1, 0), (0, -1)] {
            match carte.case(Position { x: x + dx * rayon, y: y + dy * rayon }).and_then(sol_evident) {
                Some(Sol::Mer) | Some(Sol::EauDouce) => eau_vue = true,
                Some(Sol::Chemin) => return Sol::Herbe,
                Some(sol) => return sol,
                None => {}
            }
        }
    }
    if eau_vue {
        Sol::Plage
    } else if case == Case::Rempart {
        Sol::Dalle
    } else if matches!(case, Case::Rocher | Case::Sapin) {
        Sol::Neige
    } else {
        Sol::Herbe
    }
}

/// Qui recouvre qui : un sol de rang plus haut déborde sur ses voisins.
pub fn rang(sol: Sol) -> i32 {
    match sol {
        Sol::Mer | Sol::EauDouce => 0,
        Sol::Plage | Sol::Sable | Sol::Glace => 1,
        Sol::Chemin | Sol::Rue | Sol::Dalle | Sol::Champ => 2,
        Sol::Herbe | Sol::Neige => 3,
    }
}

/// Ce sol est-il de l'eau ?
pub fn est_eau(sol: Sol) -> bool {
    sol == Sol::Mer || sol == Sol::EauDouce
}

/// L'image d'un sol, qui varie un peu d'une case à l'autre.
pub fn texture_sol(tuiles: &Tuiles, sol: Sol, x: i32, y: i32, image: usize) -> &Texture2D {
    let variante = (bruit(x, y, 7) * 100.0) as usize;
    match sol {
        Sol::Mer => &tuiles.mer[(image + variante) % 4],
        Sol::EauDouce => &tuiles.eau_douce[(image + variante) % 4],
        Sol::Plage => &tuiles.plage[variante % 2],
        Sol::Sable => &tuiles.sable[variante % 2],
        Sol::Chemin => &tuiles.chemin[variante % 2],
        Sol::Rue => &tuiles.rue[variante % 2],
        Sol::Dalle => &tuiles.dalle[if variante.is_multiple_of(14) { 1 } else { 0 }],
        Sol::Champ => &tuiles.champ,
        Sol::Herbe => {
            let v = if variante.is_multiple_of(11) { 2 } else { [0, 1, 3][variante % 3] };
            &tuiles.herbe[v]
        }
        Sol::Neige => &tuiles.neige[variante % 2],
        Sol::Glace => &tuiles.glace,
    }
}

/// Les bords qui dépassent de ce sol sur ses voisins.
pub fn bords_de(tuiles: &Tuiles, sol: Sol) -> Option<&Bords> {
    match sol {
        Sol::Herbe => Some(&tuiles.bord_herbe),
        Sol::Chemin => Some(&tuiles.bord_chemin),
        Sol::Sable | Sol::Plage => Some(&tuiles.bord_sable),
        Sol::Neige => Some(&tuiles.bord_neige),
        Sol::Dalle => Some(&tuiles.bord_dalle),
        Sol::Mer | Sol::EauDouce | Sol::Rue | Sol::Champ | Sol::Glace => None,
    }
}

/// Premier passage : tous les sols, avec des bords doux entre deux sols différents.
pub fn dessiner_sols(carte: &Carte, plan: &Plan, tuiles: &Tuiles, camera: (f32, f32), temps: f32) {
    let x0 = camera.0.floor() as i32;
    let y0 = camera.1.floor() as i32;
    let image_eau = (temps * 3.0) as usize;
    let image_ecume = ((temps * 2.0) as usize) % 2;
    let cote_case = taille(TAILLE_CASE, TAILLE_CASE);

    for y in y0..y0 + VUE_HAUTEUR + 1 {
        for x in x0..x0 + VUE_LARGEUR + 1 {
            if carte.case(Position { x, y }).is_none() {
                continue;
            }
            let (px, py) = a_l_ecran(x as f32, y as f32, camera);
            let sol = sol_en(carte, plan, x, y);
            draw_texture_ex(texture_sol(tuiles, sol, x, y, image_eau), px, py, WHITE, cote_case.clone());

            for (cote, (dx, dy)) in [(0, -1), (1, 0), (0, 1), (-1, 0)].iter().enumerate() {
                let voisin = sol_en(carte, plan, x + dx, y + dy);
                if rang(voisin) > rang(sol) {
                    if let Some(bords) = bords_de(tuiles, voisin) {
                        draw_texture_ex(&bords.cotes[cote], px, py, WHITE, cote_case.clone());
                    }
                }
                if est_eau(sol) && !est_eau(voisin) {
                    draw_texture_ex(&tuiles.ecume[image_ecume].cotes[cote], px, py, WHITE, cote_case.clone());
                }
            }

            match carte.case(Position { x, y }) {
                Some(Case::Pont) => draw_texture_ex(&tuiles.planches, px, py, WHITE, cote_case.clone()),
                Some(Case::Ponton) => draw_texture_ex(&tuiles.ponton, px, py, WHITE, cote_case.clone()),
                Some(Case::Tapis) => dessiner_tapis(carte, tuiles, x, y, px, py),
                Some(Case::Sortie) => draw_texture_ex(&tuiles.sortie, px, py, WHITE, cote_case.clone()),
                Some(Case::Lave) => dessiner_lave(carte, x, y, px, py, temps),
                _ => {}
            }
        }
    }
}
