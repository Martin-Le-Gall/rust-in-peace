use super::*;

/// Coin haut gauche de la vue, en cases (avec des virgules : la caméra glisse).
pub fn camera(affichage: &Affichage, carte: &Carte) -> (f32, f32) {
    let x = cadrer(affichage.x, VUE_LARGEUR, carte.largeur(), 0.0);
    let y = cadrer(affichage.y, VUE_HAUTEUR, carte.hauteur(), 1.0);
    let grain = 1.0 / PIX as f32;
    ((x / grain).round() * grain, (y / grain).round() * grain)
}

/// Début de la vue sur un axe.
pub fn cadrer(heros: f32, vue: i32, taille_carte: usize, remonter: f32) -> f32 {
    let marge = taille_carte as f32 - vue as f32;
    if marge < 0.0 {
        marge / 2.0 + remonter
    } else {
        (heros + 0.5 - vue as f32 / 2.0).clamp(0.0, marge)
    }
}

/// Dans une maison, la caméra ne bouge pas.
pub fn camera_interieur(carte: &Carte) -> (f32, f32) {
    let (largeur, hauteur) = (carte.largeur() as i32, carte.hauteur() as i32);
    let x = largeur as f32 / 2.0 - VUE_LARGEUR as f32 / 2.0;
    let y = hauteur as f32 / 2.0 - VUE_HAUTEUR as f32 / 2.0 + 1.0;
    (x, y)
}

/// La caméra du lieu où est le héros (fixe dans une maison, qui suit le héros ailleurs).
pub fn camera_du_lieu(partie: &Partie, affichage: &Affichage) -> (f32, f32) {
    let carte = partie.carte_actuelle();
    if matches!(partie.lieu(), Lieu::Maison(_)) {
        camera_interieur(carte)
    } else {
        camera(affichage, carte)
    }
}

/// Le point visé par la souris, traduit en cases pour la logique du combat.
pub fn visee_souris(partie: &Partie, affichage: &Affichage) -> Visee {
    let (mx, my) = mouse_position();
    let camera = camera_du_lieu(partie, affichage);
    Visee { x: camera.0 + mx / TAILLE_CASE, y: camera.1 + my / TAILLE_CASE }
}

/// Le centre du corps du héros à l'écran, en pixels (un peu au-dessus de ses pieds).
pub fn centre_du_heros(partie: &Partie, affichage: &Affichage) -> (f32, f32) {
    let (px, py) = a_l_ecran(affichage.x, affichage.y, camera_du_lieu(partie, affichage));
    (px + TAILLE_CASE / 2.0, py + TAILLE_CASE / 2.0 - 3.0 * ECHELLE)
}

/// Angle (en radians) du héros vers la souris, à l'écran.
pub fn angle_vers_souris(partie: &Partie, affichage: &Affichage) -> f32 {
    let (mx, my) = mouse_position();
    let (cx, cy) = centre_du_heros(partie, affichage);
    (my - cy).atan2(mx - cx)
}

/// Le côté vers lequel le héros se tourne pour viser dans cette direction.
pub fn regard_selon(angle: f32) -> Regard {
    let (dx, dy) = (angle.cos(), angle.sin());
    if dx.abs() > dy.abs() {
        if dx > 0.0 { Regard::Droite } else { Regard::Gauche }
    } else if dy > 0.0 {
        Regard::Bas
    } else {
        Regard::Haut
    }
}

/// Position à l'écran (en pixels) du coin haut gauche d'une case.
pub fn a_l_ecran(x: f32, y: f32, camera: (f32, f32)) -> (f32, f32) {
    ((x - camera.0) * TAILLE_CASE, (y - camera.1) * TAILLE_CASE)
}

/// Paramètres pour dessiner une texture à une taille donnée.
pub fn taille(largeur: f32, hauteur: f32) -> DrawTextureParams {
    DrawTextureParams { dest_size: Some(vec2(largeur, hauteur)), ..Default::default() }
}

/// Dessine une image de pixel art, posée sur le bas de sa case (elle peut dépasser vers le haut).
pub fn poser(texture: &Texture2D, px: f32, py: f32, decalage_y: f32, retourner: bool) {
    poser_echelle(texture, px, py, decalage_y, retourner, 1.0);
}

/// Comme `poser`, mais agrandi d'un facteur (pour les géants).
pub fn poser_echelle(texture: &Texture2D, px: f32, py: f32, decalage_y: f32, retourner: bool, facteur: f32) {
    let largeur = texture.width() * ECHELLE * facteur;
    let hauteur = texture.height() * ECHELLE * facteur;
    let params = DrawTextureParams { dest_size: Some(vec2(largeur, hauteur)), flip_x: retourner, ..Default::default() };
    draw_texture_ex(texture, px + (TAILLE_CASE - largeur) / 2.0, py + TAILLE_CASE - hauteur + decalage_y, WHITE, params);
}

/// Ombre douce au pied d'un personnage ou d'un arbre.
pub fn ombre(px: f32, py: f32, largeur: f32) {
    draw_ellipse(px + TAILLE_CASE / 2.0, py + TAILLE_CASE - 5.0, largeur, 7.0, 0.0, Color::new(0.0, 0.0, 0.0, 0.22));
}

/// Décalage en pixels d'un mob qui glisse de son ancienne case vers la nouvelle.
pub fn glissade(ancienne: Option<&Position>, actuelle: Position, depuis: f32) -> (f32, f32) {
    let reste = 1.0 - (depuis / DUREE_PAS_MOB).min(1.0);
    match ancienne {
        Some(avant) if (avant.x - actuelle.x).abs() + (avant.y - actuelle.y).abs() == 1 => (
            (avant.x - actuelle.x) as f32 * reste * TAILLE_CASE,
            (avant.y - actuelle.y) as f32 * reste * TAILLE_CASE,
        ),
        _ => (0.0, 0.0),
    }
}
