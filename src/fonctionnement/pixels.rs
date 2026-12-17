//! Le pixel art du jeu, dessiné par le code au lancement : aucune image à charger.
//!
//! Chaque image fait 16 pixels de large,
//! puis elle est agrandie 3 fois à l'écran sans lissage, pour garder des pixels nets.

use macroquad::color::Color;
use macroquad::math::Rect;
use macroquad::texture::{FilterMode, Image, Texture2D};

use crate::monde::carte::{Modele, MODELES};

/// Taille d'une case en pixels "d'origine" (avant agrandissement).
pub const PIX: i32 = 16;

// ------------------------------------------------------------------ outils

/// Couleur opaque à partir de trois valeurs entre 0 et 255.
pub fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgba(r, g, b, 255)
}

/// Couleur un peu plus sombre (facteur < 1) ou plus claire (facteur > 1).
fn teinte(c: Color, facteur: f32) -> Color {
    Color::new((c.r * facteur).min(1.0), (c.g * facteur).min(1.0), (c.b * facteur).min(1.0), c.a)
}

/// Nombre pseudo-aléatoire entre 0 et 1, toujours le même pour (x, y, graine).
pub fn bruit(x: i32, y: i32, graine: i32) -> f32 {
    let mut n = (x.wrapping_mul(374761393)) ^ (y.wrapping_mul(668265263)) ^ (graine.wrapping_mul(1442695041));
    n = (n ^ (n >> 13)).wrapping_mul(1274126177);
    n = n ^ (n >> 16);
    (n & 0xffff) as f32 / 65535.0
}

const VIDE: Color = Color::new(0.0, 0.0, 0.0, 0.0);
const CONTOUR: Color = Color::new(0.16, 0.13, 0.18, 1.0);

/// Une petite toile de pixels sur laquelle on peint, avant d'en faire une texture.
struct Toile {
    largeur: i32,
    hauteur: i32,
    pixels: Vec<Color>,
}

impl Toile {
    fn nouvelle(largeur: i32, hauteur: i32) -> Toile {
        Toile { largeur, hauteur, pixels: vec![VIDE; (largeur * hauteur) as usize] }
    }

    fn pleine(couleur: Color) -> Toile {
        let mut t = Toile::nouvelle(PIX, PIX);
        t.rect(0, 0, PIX, PIX, couleur);
        t
    }

    fn lire(&self, x: i32, y: i32) -> Color {
        if x < 0 || y < 0 || x >= self.largeur || y >= self.hauteur {
            return VIDE;
        }
        self.pixels[(y * self.largeur + x) as usize]
    }

    fn point(&mut self, x: i32, y: i32, c: Color) {
        if x >= 0 && y >= 0 && x < self.largeur && y < self.hauteur {
            self.pixels[(y * self.largeur + x) as usize] = c;
        }
    }

    fn rect(&mut self, x: i32, y: i32, l: i32, h: i32, c: Color) {
        for j in y..y + h {
            for i in x..x + l {
                self.point(i, j, c);
            }
        }
    }

    fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, c: Color) {
        for j in 0..self.hauteur {
            for i in 0..self.largeur {
                let dx = (i as f32 + 0.5 - cx) / rx;
                let dy = (j as f32 + 0.5 - cy) / ry;
                if dx * dx + dy * dy <= 1.0 {
                    self.point(i, j, c);
                }
            }
        }
    }

    /// Triangle plein (a, b, c sont des coins en pixels).
    fn triangle(&mut self, a: (f32, f32), b: (f32, f32), c: (f32, f32), coul: Color) {
        let cote = |p: (f32, f32), q: (f32, f32), r: (f32, f32)| (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0);
        for j in 0..self.hauteur {
            for i in 0..self.largeur {
                let p = (i as f32 + 0.5, j as f32 + 0.5);
                let d1 = cote(a, b, p);
                let d2 = cote(b, c, p);
                let d3 = cote(c, a, p);
                let neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
                let pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
                if !(neg && pos) {
                    self.point(i, j, coul);
                }
            }
        }
    }

    fn ligne(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: Color) {
        let n = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
        for k in 0..=n {
            let x = x0 as f32 + (x1 - x0) as f32 * k as f32 / n as f32;
            let y = y0 as f32 + (y1 - y0) as f32 * k as f32 / n as f32;
            self.point(x.round() as i32, y.round() as i32, c);
        }
    }

    /// Donne du volume, comme sur les héros : le bord droit et le bas sont plus sombres,
    /// le bord gauche et le haut plus clairs (la lumière vient d'en haut à gauche).
    fn ombrer(&mut self) {
        let copie = self.pixels.clone();
        let (largeur, hauteur) = (self.largeur, self.hauteur);
        let vide = |x: i32, y: i32| -> bool {
            x < 0 || y < 0 || x >= largeur || y >= hauteur || copie[(y * largeur + x) as usize].a < 0.5
        };
        for y in 0..self.hauteur {
            for x in 0..self.largeur {
                let c = copie[(y * largeur + x) as usize];
                if c.a < 0.5 {
                    continue;
                }
                let facteur = if vide(x + 1, y) {
                    0.76
                } else if vide(x, y + 1) {
                    0.84
                } else if vide(x - 1, y) || vide(x, y - 1) {
                    1.14
                } else {
                    1.0
                };
                self.point(x, y, teinte(c, facteur));
            }
        }
    }

    /// Retourne la toile de gauche à droite.
    fn miroir(&mut self) {
        let copie = self.pixels.clone();
        for y in 0..self.hauteur {
            for x in 0..self.largeur {
                self.pixels[(y * self.largeur + x) as usize] = copie[(y * self.largeur + self.largeur - 1 - x) as usize];
            }
        }
    }

    /// Agrandit la toile en hauteur en doublant certaines rangées (la tête reste la même).
    fn etirer(&self, rangees_doublees: &[i32]) -> Toile {
        let mut t = Toile::nouvelle(self.largeur, self.hauteur + rangees_doublees.len() as i32);
        let mut j = 0;
        for y in 0..self.hauteur {
            let fois = if rangees_doublees.contains(&y) { 2 } else { 1 };
            for _ in 0..fois {
                for x in 0..self.largeur {
                    t.point(x, j, self.lire(x, y));
                }
                j += 1;
            }
        }
        t
    }

    /// Enlève deux rangées du corps (24 -> 22 pixels de haut) : même silhouette que les héros.
    fn tasser(&self) -> Toile {
        let mut t = Toile::nouvelle(self.largeur, self.hauteur - 2);
        let mut j = 0;
        for y in 0..self.hauteur {
            if y == 15 || y == 18 {
                continue;
            }
            for x in 0..self.largeur {
                t.point(x, j, self.lire(x, y));
            }
            j += 1;
        }
        t
    }

    /// Ajoute un contour sombre autour de tout ce qui est dessiné (le style "pixel art").
    fn contour(&mut self) {
        self.ombrer();
        let copie = self.pixels.clone();
        let opaque = |x: i32, y: i32| -> bool {
            x >= 0 && y >= 0 && x < self.largeur && y < self.hauteur && copie[(y * self.largeur + x) as usize].a > 0.5
        };
        let mut a_peindre = Vec::new();
        for y in 0..self.hauteur {
            for x in 0..self.largeur {
                if !opaque(x, y) && (opaque(x + 1, y) || opaque(x - 1, y) || opaque(x, y + 1) || opaque(x, y - 1)) {
                    a_peindre.push((x, y));
                }
            }
        }
        for (x, y) in a_peindre {
            self.point(x, y, CONTOUR);
        }
    }

    /// Parsème la toile de petits points d'une couleur (proportion entre 0 et 1).
    fn mouchetis(&mut self, c: Color, proportion: f32, graine: i32) {
        for y in 0..self.hauteur {
            for x in 0..self.largeur {
                if bruit(x, y, graine) < proportion {
                    self.point(x, y, c);
                }
            }
        }
    }

    /// Transforme la toile en texture affichable, sans lissage.
    fn texture(&self) -> Texture2D {
        let mut image = Image::gen_image_color(self.largeur as u16, self.hauteur as u16, VIDE);
        for y in 0..self.hauteur {
            for x in 0..self.largeur {
                image.set_pixel(x as u32, y as u32, self.lire(x, y));
            }
        }
        let texture = Texture2D::from_image(&image);
        texture.set_filter(FilterMode::Nearest);
        texture
    }
}

// ------------------------------------------------------------------ le catalogue des images

/// Les quatre bords d'une case, dans l'ordre : haut, droite, bas, gauche.
pub struct Bords {
    pub cotes: [Texture2D; 4],
}

/// Un style de bâtiment : le toit vu selon sa pente (haut, droite, bas, gauche),
/// la façade, la façade avec fenêtre, et les portes de plusieurs couleurs.
pub struct StyleBatiment {
    pub toit: [Texture2D; 4],
    pub mur: Texture2D,
    pub fenetre: Texture2D,
    pub fenetre_fleurs: Texture2D,
    pub portes: [Texture2D; 3],
}

/// Les images d'un personnage : 3 orientations (face, dos, profil vers la gauche)
/// x 4 images de marche.
pub struct Perso {
    pub images: [[Texture2D; 4]; 3],
}

/// Toutes les images du jeu.
pub struct Tuiles {
    pub herbe: [Texture2D; 4],
    pub chemin: [Texture2D; 2],
    pub rue: [Texture2D; 2],
    pub sable: [Texture2D; 2],
    pub plage: [Texture2D; 2],
    pub neige: [Texture2D; 2],
    pub glace: Texture2D,
    pub dalle: [Texture2D; 2],
    pub champ: Texture2D,
    pub mer: [Texture2D; 4],
    pub eau_douce: [Texture2D; 4],
    pub ecume: [Bords; 2],
    pub bord_herbe: Bords,
    pub bord_chemin: Bords,
    pub bord_sable: Bords,
    pub bord_neige: Bords,
    pub bord_dalle: Bords,
    pub planches: Texture2D,
    pub ponton: Texture2D,
    pub arbre: [Texture2D; 3],
    pub sapin: Texture2D,
    pub cypres: Texture2D,
    pub palmier: Texture2D,
    pub cactus: Texture2D,
    pub rocher: Texture2D,
    pub poteau: Texture2D,
    pub puits: Texture2D,
    pub tente: Texture2D,
    pub ruine: Texture2D,
    pub phare: Texture2D,
    pub lampadaire: Texture2D,
    pub cheminee: Texture2D,
    /// 0 tuiles orange, 1 ardoise, 2 chalet, 3 pierre de l'ESEO
    pub batiments: [StyleBatiment; 4],
    pub creneaux: Texture2D,
    pub banniere: Texture2D,
    pub tour: Texture2D,
    pub tour_haut: Texture2D,
    pub rempart_face: Texture2D,
    pub rempart_haut: Texture2D,
    /// Dimitri (rouge et violet), Hugo (orange), Martin (vert)
    pub heros: [Perso; 3],
    /// Matteo (bleu)
    pub matteo: Perso,
    /// le maire, Josette, Gaston, Lucienne, le Père Anselme
    pub villageois: [Perso; 5],
    /// les monstres par type puis par biome (0 Forêt, 1 Désert, 2 Mer, 3 Montagne)
    pub gobelins: [Perso; 4],
    pub geants: [Perso; 4],
    pub sorcieres: [Perso; 4],
    pub squelettes: [Perso; 4],
    /// petits dragons (monstres ordinaires), un par biome
    pub dragons: [[Texture2D; 2]; 4],
    /// icône de l'élément de chaque biome
    pub elements: [Texture2D; 4],
    /// accessoires des scènes de Matteo
    pub etal: Texture2D,
    pub serviette: Texture2D,
    pub parasol: Texture2D,
    /// Kevin, le zombie qui bronze avec Matteo dans le désert
    pub zombie: Perso,
    /// casquette et lunettes de soleil, à poser sur Matteo et sur le zombie (de face)
    pub vacances_matteo: Texture2D,
    pub vacances_zombie: Texture2D,
    // Les animaux, un par espèce (2 images d'animation chacun), de profil vers la gauche.
    // Forêt
    pub cheval: [Texture2D; 2],
    pub vache: [Texture2D; 2],
    pub cochon: [Texture2D; 2],
    pub loup: [Texture2D; 2],
    pub mouton: [Texture2D; 2],
    // Désert
    pub elephant: [Texture2D; 2],
    pub lion: [Texture2D; 2],
    pub girafe: [Texture2D; 2],
    pub zebre: [Texture2D; 2],
    // Mer
    pub dauphin: [Texture2D; 2],
    pub crabe: [Texture2D; 2],
    pub baleine: [Texture2D; 2],
    pub poisson: [Texture2D; 2],
    pub requin: [Texture2D; 2],
    // Montagne
    pub cerf: [Texture2D; 2],
    pub ours: [Texture2D; 2],
    pub pingouin: [Texture2D; 2],
    pub lynx: [Texture2D; 2],
    /// la tour de Dimitri (2 cases de large), voyant éteint puis allumé
    pub tour_dimitri: [Texture2D; 2],
    /// Brieuc Plantadinho, seigneur de l'ESEO : [ailes hautes / basses][bouche fermée / ouverte]
    pub brieuc: [[Texture2D; 2]; 2],
    /// son souffle de feu (3 images)
    pub flammes: [Texture2D; 3],
    /// Mathis : 3 orientations (face, dos, profil vers la gauche) x 2 pas
    pub mathis: [[Texture2D; 2]; 3],
    /// les tours de boss : 0 forêt (Maëlys), 1 montagne (Pimprenelle), 2 mer (Mathis)
    pub donjons: [Texture2D; 3],
    /// Maëlys et Pimprenelle, deux images chacune (la cape et l'orbe bougent)
    pub maelys: [Texture2D; 2],
    pub pimprenelle: [Texture2D; 2],
    /// les maisons toutes faites : une image par style (0 tuiles orange, 1 ardoise, 2 chalet)
    /// et par modèle (dans l'ordre de `MODELES`)
    pub maisons: [Vec<Texture2D>; 3],
    /// le repaire geek de Dimitri
    pub interieur: Interieur,
}

/// La planche des héros (assets/personnages.png), rangée ainsi :
/// une rangée par orientation (face, profil vers la gauche, dos), 3 rangées par personnage
/// (Dimitri, Hugo, Martin, Matteo), et 4 images de marche de 16 x 22 pixels par rangée.
/// `include_bytes!` met l'image directement dans le programme à la compilation.
const PLANCHE: &[u8] = include_bytes!("../../assets/personnages.png");

/// Découpe les 12 images d'un des quatre héros dans la planche.
fn planche(numero: usize) -> Perso {
    let image = Image::from_file_with_format(PLANCHE, None).expect("assets/personnages.png illisible");
    let case = |rangee: usize, pas: usize| -> Texture2D {
        let morceau = image.sub_image(Rect::new((pas * 16) as f32, ((numero * 3 + rangee) * 22) as f32, 16.0, 22.0));
        let texture = Texture2D::from_image(&morceau);
        texture.set_filter(FilterMode::Nearest);
        texture
    };
    // rangées de la planche : 0 face, 1 profil, 2 dos -> ordre du jeu : face, dos, profil
    Perso {
        images: [
            [case(0, 0), case(0, 1), case(0, 2), case(0, 3)],
            [case(2, 0), case(2, 1), case(2, 2), case(2, 3)],
            [case(1, 0), case(1, 1), case(1, 2), case(1, 3)],
        ],
    }
}

/// Fabrique toutes les images. À appeler une seule fois, au lancement.
pub fn creer() -> Tuiles {
    Tuiles {
        herbe: [herbe(1, false), herbe(2, false), herbe(3, true), herbe(4, false)],
        chemin: [chemin(1), chemin(2)],
        rue: [rue(1), rue(2)],
        sable: [sable(1, rgb(238, 212, 148)), sable(2, rgb(238, 212, 148))],
        plage: [sable(3, rgb(248, 232, 184)), sable(4, rgb(248, 232, 184))],
        neige: [neige(1), neige(2)],
        glace: glace(),
        dalle: [dalle(false), dalle(true)],
        champ: champ(),
        mer: [eau(0, rgb(48, 104, 200)), eau(1, rgb(48, 104, 200)), eau(2, rgb(48, 104, 200)), eau(3, rgb(48, 104, 200))],
        eau_douce: [eau(0, rgb(72, 144, 224)), eau(1, rgb(72, 144, 224)), eau(2, rgb(72, 144, 224)), eau(3, rgb(72, 144, 224))],
        ecume: [bords(rgb(236, 248, 255), 2, 1, false), bords(rgb(236, 248, 255), 2, 2, false)],
        bord_herbe: bords(rgb(120, 192, 88), 3, 3, true),
        bord_chemin: bords(rgb(214, 184, 128), 2, 4, false),
        bord_sable: bords(rgb(240, 222, 160), 3, 5, false),
        bord_neige: bords(rgb(240, 246, 255), 3, 6, false),
        bord_dalle: bords(rgb(70, 62, 66), 1, 7, false),
        planches: planches(rgb(168, 112, 64)),
        ponton: planches(rgb(130, 88, 56)),
        arbre: [arbre(1, false), arbre(2, false), arbre(3, true)],
        sapin: sapin(),
        cypres: cypres(),
        palmier: palmier(),
        cactus: cactus(),
        rocher: rocher(),
        poteau: poteau(),
        puits: puits(),
        tente: tente(),
        ruine: ruine(),
        phare: phare(),
        lampadaire: lampadaire(),
        cheminee: cheminee(),
        batiments: [
            batiment(rgb(206, 104, 70), rgb(236, 226, 204), false),  // tuiles orange (Anjou)
            batiment(rgb(84, 94, 118), rgb(232, 222, 200), false),   // ardoise
            batiment(rgb(92, 62, 46), rgb(170, 116, 70), false),     // chalet
            batiment(rgb(206, 180, 174), rgb(226, 222, 218), true),  // pierre claire de l'ESEO
        ],
        creneaux: creneaux(),
        banniere: banniere(),
        tour: tour(false),
        tour_haut: tour(true),
        rempart_face: rempart(true),
        rempart_haut: rempart(false),
        heros: [planche(0), planche(1), planche(2)],
        matteo: planche(3),
        villageois: [perso(&maire()), perso(&josette()), perso(&gaston()), perso(&lucienne()), perso(&anselme())],
        gobelins: monstres_de(gobelin),
        geants: monstres_de(geant),
        sorcieres: monstres_de(sorciere),
        squelettes: monstres_de(squelette),
        dragons: [0, 1, 2, 3].map(|b| [dragon(false, b), dragon(true, b)]),
        elements: [icone_element(0), icone_element(1), icone_element(2), icone_element(3)],
        etal: etal(),
        serviette: serviette(),
        parasol: parasol(),
        zombie: perso(&zombie()),
        // Matteo (planche) : visage centré sur x = 7, yeux sur la ligne 10 ;
        // le zombie (peint) : centré sur x = 8, yeux sur la ligne 8
        vacances_matteo: vacances(7, 10, rgb(220, 50, 50)),
        vacances_zombie: vacances(8, 8, rgb(60, 110, 220)),
        cheval: [cheval(false), cheval(true)],
        vache: [vache(false), vache(true)],
        cochon: [cochon(false), cochon(true)],
        loup: [loup(false), loup(true)],
        mouton: [mouton(false), mouton(true)],
        elephant: [elephant(false), elephant(true)],
        lion: [lion(false), lion(true)],
        girafe: [girafe(false), girafe(true)],
        zebre: [zebre(false), zebre(true)],
        dauphin: [dauphin(false), dauphin(true)],
        crabe: [crabe(false), crabe(true)],
        baleine: [baleine(false), baleine(true)],
        poisson: [poisson(false), poisson(true)],
        requin: [requin(false), requin(true)],
        cerf: [cerf(false), cerf(true)],
        ours: [ours(false), ours(true)],
        pingouin: [pingouin(false), pingouin(true)],
        lynx: [lynx(false), lynx(true)],
        tour_dimitri: [tour_dimitri(false), tour_dimitri(true)],
        brieuc: [[brieuc(false, false), brieuc(false, true)], [brieuc(true, false), brieuc(true, true)]],
        flammes: [flamme(0), flamme(1), flamme(2)],
        mathis: [[mathis(0, false), mathis(0, true)], [mathis(1, false), mathis(1, true)], [mathis(2, false), mathis(2, true)]],
        // la bannière aux couleurs du boss : vert ronce, bleu givre, violet de Mathis
        donjons: [donjon(rgb(56, 110, 48)), donjon(rgb(120, 180, 220)), donjon(rgb(80, 40, 110))],
        maelys: [maelys(0), maelys(1)],
        pimprenelle: [pimprenelle(0), pimprenelle(1)],
        maisons: [0, 1, 2].map(|style| MODELES.iter().map(|modele| maison(*modele, style)).collect()),
        interieur: interieur(),
    }
}

// ------------------------------------------------------------------ sols

fn herbe(graine: i32, fleurs: bool) -> Texture2D {
    let mut t = Toile::pleine(rgb(120, 192, 88));
    t.mouchetis(rgb(104, 176, 72), 0.18, graine);
    // petites touffes en "v"
    for k in 0..3 {
        let x = (bruit(k, graine, 9) * 12.0) as i32 + 2;
        let y = (bruit(graine, k, 8) * 12.0) as i32 + 2;
        t.point(x, y, rgb(72, 140, 56));
        t.point(x + 2, y, rgb(72, 140, 56));
        t.point(x + 1, y + 1, rgb(72, 140, 56));
        t.point(x, y - 1, rgb(160, 216, 112));
    }
    if fleurs {
        for (x, y, c) in [(4, 4, rgb(248, 96, 96)), (11, 9, rgb(248, 232, 88)), (6, 12, rgb(248, 248, 248))] {
            t.point(x, y, c);
            t.point(x + 1, y, rgb(248, 208, 64));
            t.point(x - 1, y, c);
            t.point(x, y - 1, c);
            t.point(x, y + 1, c);
        }
    }
    t.texture()
}

fn chemin(graine: i32) -> Texture2D {
    let mut t = Toile::pleine(rgb(214, 184, 128));
    t.mouchetis(rgb(198, 166, 110), 0.2, graine);
    t.mouchetis(rgb(232, 208, 160), 0.06, graine + 10);
    for k in 0..2 {
        let x = (bruit(k, graine, 3) * 12.0) as i32 + 2;
        let y = (bruit(graine, k, 4) * 12.0) as i32 + 2;
        t.rect(x, y, 2, 1, rgb(168, 140, 100));
    }
    t.texture()
}

fn sable(graine: i32, base: Color) -> Texture2D {
    let mut t = Toile::pleine(base);
    t.mouchetis(teinte(base, 0.93), 0.15, graine);
    // ondulations du vent
    let y0 = (bruit(graine, 1, 5) * 10.0) as i32 + 3;
    for x in 2..9 {
        t.point(x, y0 + if x % 4 < 2 { 0 } else { 1 }, teinte(base, 0.86));
    }
    t.mouchetis(rgb(255, 250, 230), 0.03, graine + 7);
    t.texture()
}

fn neige(graine: i32) -> Texture2D {
    let mut t = Toile::pleine(rgb(240, 246, 255));
    t.mouchetis(rgb(214, 226, 244), 0.12, graine);
    t.mouchetis(rgb(255, 255, 255), 0.05, graine + 3);
    t.texture()
}

fn glace() -> Texture2D {
    let mut t = Toile::pleine(rgb(168, 212, 240));
    t.mouchetis(rgb(150, 198, 232), 0.12, 21);
    t.ligne(3, 12, 9, 6, rgb(232, 246, 255));
    t.ligne(6, 14, 12, 8, rgb(208, 234, 252));
    t.texture()
}

fn champ() -> Texture2D {
    let mut t = Toile::pleine(rgb(150, 104, 64));
    for y in [1, 5, 9, 13] {
        for x in 0..16 {
            let haut = if (x + y) % 3 == 0 { 3 } else { 2 };
            t.rect(x, y + 3 - haut, 1, haut, if x % 2 == 0 { rgb(224, 196, 80) } else { rgb(200, 168, 64) });
        }
    }
    t.texture()
}

/// Eau animée : 4 images où les reflets se déplacent.
fn eau(image: i32, base: Color) -> Texture2D {
    let mut t = Toile::pleine(base);
    t.mouchetis(teinte(base, 1.08), 0.1, 40);
    for k in 0..3 {
        let x = ((bruit(k, 1, 41) * 12.0) as i32 + image * 2) % 14;
        let y = (bruit(k, 2, 42) * 13.0) as i32 + 1;
        t.rect(x, y, 3, 1, teinte(base, 1.35));
        t.point(x + 3, y + 1, teinte(base, 1.2));
    }
    t.texture()
}

fn planches(bois: Color) -> Texture2D {
    let mut t = Toile::pleine(bois);
    for y in [0, 4, 8, 12] {
        t.rect(0, y + 3, 16, 1, teinte(bois, 0.7));
        t.point((y * 3) % 16, y + 1, teinte(bois, 0.8));
        t.point((y * 5 + 7) % 16, y + 2, teinte(bois, 1.15));
    }
    t.texture()
}

/// Bord irrégulier d'un sol qui déborde sur la case voisine (une image par côté).
fn bords(c: Color, epaisseur: i32, graine: i32, lisere: bool) -> Bords {
    let faire = |cote: i32| -> Texture2D {
        let mut t = Toile::nouvelle(PIX, PIX);
        for i in 0..PIX {
            let e = epaisseur + if bruit(i, graine, cote) < 0.4 { 1 } else { 0 } - if bruit(i, graine, cote + 9) < 0.2 { 1 } else { 0 };
            for k in 0..e.max(1) {
                // (i, k) dans le repère "bord du haut", tourné selon le côté
                let (x, y) = match cote {
                    0 => (i, k),
                    1 => (PIX - 1 - k, i),
                    2 => (i, PIX - 1 - k),
                    _ => (k, i),
                };
                t.point(x, y, c);
            }
            if lisere {
                let k = e.max(1);
                let (x, y) = match cote {
                    0 => (i, k),
                    1 => (PIX - 1 - k, i),
                    2 => (i, PIX - 1 - k),
                    _ => (k, i),
                };
                t.point(x, y, teinte(c, 0.7));
            }
        }
        t.texture()
    };
    Bords { cotes: [faire(0), faire(1), faire(2), faire(3)] }
}

// ------------------------------------------------------------------ décors (souvent plus hauts qu'une case)

/// Arbre feuillu : 16 x 24 pixels (il dépasse sur la case du dessus).
fn arbre(graine: i32, pommes: bool) -> Texture2D {
    let mut t = Toile::nouvelle(16, 24);
    t.rect(6, 15, 4, 8, rgb(120, 76, 44));
    t.rect(6, 15, 1, 8, rgb(92, 56, 32));
    t.ellipse(8.0, 10.0, 7.5, 7.5, rgb(40, 112, 56));
    t.ellipse(4.5, 12.0, 4.0, 3.5, rgb(40, 112, 56));
    t.ellipse(11.5, 12.0, 4.0, 3.5, rgb(40, 112, 56));
    t.ellipse(7.0, 8.0, 5.5, 5.0, rgb(64, 148, 64));
    t.ellipse(6.0, 6.5, 2.5, 2.0, rgb(104, 184, 88));
    for k in 0..6 {
        let x = (bruit(k, graine, 51) * 11.0) as i32 + 3;
        let y = (bruit(graine, k, 52) * 10.0) as i32 + 4;
        if t.lire(x, y).a > 0.5 {
            t.point(x, y, rgb(32, 92, 48));
        }
    }
    if pommes {
        for k in 0..6 {
            let x = (bruit(k, graine, 53) * 11.0) as i32 + 3;
            let y = (bruit(graine, k, 54) * 9.0) as i32 + 5;
            if t.lire(x, y).a > 0.5 {
                t.rect(x, y, 2, 1, rgb(220, 40, 40));
            }
        }
    }
    t.contour();
    t.texture()
}

fn sapin() -> Texture2D {
    let mut t = Toile::nouvelle(16, 24);
    t.rect(7, 19, 3, 4, rgb(104, 64, 40));
    t.triangle((8.0, 9.0), (1.0, 20.0), (15.0, 20.0), rgb(32, 96, 72));
    t.triangle((8.0, 5.0), (2.5, 15.0), (13.5, 15.0), rgb(40, 112, 80));
    t.triangle((8.0, 1.0), (4.0, 10.0), (12.0, 10.0), rgb(48, 128, 88));
    // neige sur les branches
    for (y, x0, x1) in [(10, 5, 11), (15, 4, 12), (20, 3, 13)] {
        for x in x0..x1 {
            if bruit(x, y, 53) < 0.6 {
                t.point(x, y - 1, rgb(240, 248, 255));
            }
        }
    }
    t.rect(7, 1, 2, 2, rgb(240, 248, 255));
    t.contour();
    t.texture()
}

fn palmier() -> Texture2D {
    let mut t = Toile::nouvelle(16, 26);
    for k in 0..16 {
        let x = 8 + (k as f32 * 0.25).sin().round() as i32;
        t.rect(x, 9 + k, 2, 1, if k % 3 == 0 { rgb(136, 96, 56) } else { rgb(168, 120, 72) });
    }
    let vert = rgb(56, 152, 72);
    let fonce = rgb(36, 112, 56);
    t.triangle((8.0, 8.0), (0.0, 13.0), (2.0, 8.0), vert);
    t.triangle((9.0, 8.0), (16.0, 13.0), (14.0, 8.0), vert);
    t.triangle((8.0, 8.0), (2.0, 2.0), (7.0, 4.0), fonce);
    t.triangle((9.0, 8.0), (14.0, 2.0), (10.0, 4.0), fonce);
    t.ellipse(8.5, 7.0, 4.0, 2.5, vert);
    t.ellipse(7.5, 10.0, 1.2, 1.2, rgb(120, 80, 40));
    t.ellipse(10.0, 10.0, 1.2, 1.2, rgb(120, 80, 40));
    t.contour();
    t.texture()
}

fn cactus() -> Texture2D {
    let mut t = Toile::nouvelle(16, 18);
    let v = rgb(72, 160, 80);
    t.rect(6, 2, 4, 15, v);
    t.rect(2, 6, 3, 2, v);
    t.rect(2, 3, 2, 4, v);
    t.rect(10, 8, 3, 2, v);
    t.rect(12, 5, 2, 4, v);
    t.rect(7, 3, 1, 13, rgb(112, 200, 112));
    t.point(8, 6, rgb(248, 248, 220));
    t.point(9, 10, rgb(248, 248, 220));
    t.point(6, 13, rgb(248, 248, 220));
    t.contour();
    t.texture()
}

fn rocher() -> Texture2D {
    let mut t = Toile::nouvelle(16, 18);
    t.ellipse(8.0, 11.0, 7.5, 6.5, rgb(128, 124, 132));
    t.ellipse(7.0, 9.0, 5.0, 4.0, rgb(156, 152, 160));
    t.ellipse(6.0, 7.5, 2.0, 1.5, rgb(196, 192, 200));
    t.ligne(9, 12, 12, 10, rgb(96, 92, 100));
    t.ligne(5, 14, 7, 13, rgb(96, 92, 100));
    t.contour();
    t.texture()
}

fn poteau() -> Texture2D {
    let mut t = Toile::nouvelle(16, 16);
    t.rect(7, 4, 3, 10, rgb(150, 100, 60));
    t.rect(7, 4, 3, 1, rgb(190, 140, 90));
    t.contour();
    t.texture()
}

fn puits() -> Texture2D {
    let mut t = Toile::nouvelle(16, 22);
    t.rect(3, 3, 1, 12, rgb(110, 70, 40));
    t.rect(12, 3, 1, 12, rgb(110, 70, 40));
    t.triangle((8.0, 0.0), (1.0, 5.0), (15.0, 5.0), rgb(200, 72, 56));
    t.ellipse(8.0, 15.0, 6.5, 5.0, rgb(150, 146, 156));
    t.ellipse(8.0, 14.0, 4.5, 2.5, rgb(40, 60, 110));
    t.rect(7, 6, 2, 6, rgb(120, 80, 50));
    t.contour();
    t.texture()
}

fn tente() -> Texture2D {
    let mut t = Toile::nouvelle(16, 18);
    t.triangle((8.0, 1.0), (0.0, 17.0), (16.0, 17.0), rgb(224, 200, 160));
    t.triangle((8.0, 1.0), (4.0, 9.0), (12.0, 9.0), rgb(200, 96, 64));
    t.triangle((8.0, 8.0), (5.0, 17.0), (11.0, 17.0), rgb(72, 48, 40));
    t.contour();
    t.texture()
}

fn ruine() -> Texture2D {
    let mut t = Toile::nouvelle(16, 20);
    t.rect(4, 5, 8, 13, rgb(196, 180, 150));
    t.rect(4, 5, 2, 13, rgb(220, 206, 178));
    t.rect(3, 17, 10, 2, rgb(168, 152, 124));
    t.triangle((4.0, 5.0), (12.0, 5.0), (12.0, 2.0), rgb(196, 180, 150));
    t.rect(9, 9, 1, 5, rgb(150, 134, 110));
    t.contour();
    t.texture()
}

fn phare() -> Texture2D {
    let mut t = Toile::nouvelle(16, 36);
    for y in 10..34 {
        let demi = 3 + (y - 10) / 8;
        let c = if (y / 5) % 2 == 0 { rgb(232, 64, 56) } else { rgb(248, 244, 236) };
        t.rect(8 - demi, y, demi * 2, 1, c);
    }
    t.rect(4, 6, 8, 4, rgb(255, 228, 96));
    t.rect(5, 6, 2, 4, rgb(255, 250, 200));
    t.triangle((8.0, 0.0), (3.0, 6.0), (13.0, 6.0), rgb(64, 64, 72));
    t.contour();
    t.texture()
}

// ------------------------------------------------------------------ rues, dalles, bâtiments (style v3)

/// Pavés clairs des rues de village (l'herbe déborde sur leurs bords).
fn rue(graine: i32) -> Texture2D {
    let joint = rgb(150, 136, 118);
    let mut t = Toile::pleine(joint);
    // rangées de pavés de 4 x 3 pixels, décalées d'une rangée à l'autre
    for rangee in 0..4 {
        let y = rangee * 4;
        let decal = if rangee % 2 == 0 { 0 } else { 2 };
        for k in -1..5 {
            let x = k * 4 + decal;
            let n = bruit(k + graine * 7, rangee, 3);
            let pierre = if n < 0.3 { rgb(206, 194, 172) } else if n < 0.7 { rgb(196, 184, 162) } else { rgb(186, 172, 150) };
            t.rect(x, y, 3, 3, pierre);
            t.rect(x, y, 3, 1, teinte(pierre, 1.08));
            t.point(x + 2, y + 2, teinte(pierre, 0.88));
        }
    }
    t.texture()
}
/// Dalles sombres de la citadelle, parfois fendues de lave.
fn dalle(fissure: bool) -> Texture2D {
    let pierre = rgb(76, 62, 60);
    let joint = rgb(56, 46, 46);
    let mut t = Toile::pleine(pierre);
    t.mouchetis(rgb(68, 56, 54), 0.18, 31);
    t.mouchetis(rgb(90, 76, 72), 0.05, 32);
    for i in 0..16 {
        t.point(i, 7, joint);
        t.point(i, 15, joint);
    }
    for j in 0..7 {
        t.point(7, j, joint);
    }
    for j in 8..15 {
        t.point(15, j, joint);
    }
    if fissure {
        let lave = rgb(255, 120, 40);
        t.ligne(2, 3, 6, 6, lave);
        t.ligne(6, 6, 5, 11, lave);
        t.ligne(5, 11, 10, 13, lave);
        t.ligne(10, 13, 13, 12, rgb(255, 200, 90));
    }
    t.texture()
}

/// Un style de bâtiment. Le toit est fait de rangées de tuiles (ou d'ardoises) ;
/// chaque pan a sa luminosité : la lumière vient d'en haut à gauche.
fn batiment(couleur_toit: Color, couleur_mur: Color, pierre: bool) -> StyleBatiment {
    let facteurs = [1.12, 0.9, 0.97, 1.04]; // haut, droite, bas, gauche
    let faire_toit = |pente: usize| -> Texture2D {
        let base = teinte(couleur_toit, facteurs[pente]);
        let mut t = Toile::pleine(base);
        if pierre {
            // toit-terrasse en pierre : grandes dalles
            t.mouchetis(teinte(base, 0.95), 0.12, 70 + pente as i32);
            t.rect(0, 7, 16, 1, teinte(base, 0.86));
            t.rect(0, 15, 16, 1, teinte(base, 0.86));
            t.rect(7, 0, 1, 7, teinte(base, 0.86));
            t.rect(15, 8, 1, 7, teinte(base, 0.86));
        } else {
            // tuiles en écailles : rangées de 4 pixels, joints décalés
            for rangee in 0..4 {
                let y = rangee * 4;
                let decal = if rangee % 2 == 0 { 0 } else { 2 };
                t.rect(0, y + 3, 16, 1, teinte(base, 0.72));
                t.rect(0, y, 16, 1, teinte(base, 1.1));
                for k in -1..5 {
                    let x = k * 4 + decal;
                    t.rect(x, y, 1, 3, teinte(base, 0.82));
                    if bruit(k, rangee + pente as i32 * 9, 81) < 0.2 {
                        t.rect(x + 1, y + 1, 3, 2, teinte(base, 0.93));
                    }
                }
            }
        }
        t.texture()
    };
    let facade = |fenetre: bool, fleurs: bool, porte: Option<Color>| -> Texture2D {
        let mut t = Toile::pleine(couleur_mur);
        t.mouchetis(teinte(couleur_mur, 0.95), 0.08, 90);
        // avant-toit et son ombre sur le mur
        t.rect(0, 0, 16, 2, teinte(couleur_toit, 0.78));
        t.rect(0, 2, 16, 1, teinte(couleur_toit, 0.5));
        t.rect(0, 3, 16, 2, teinte(couleur_mur, 0.8));
        // soubassement en pierre
        t.rect(0, 13, 16, 3, teinte(couleur_mur, 0.72));
        t.rect(0, 13, 16, 1, teinte(couleur_mur, 0.62));
        if pierre {
            // façade nervurée de l'ESEO : de fines colonnes claires et sombres
            for x in (1..16).step_by(3) {
                t.rect(x, 5, 1, 8, teinte(couleur_mur, 0.86));
            }
            if fenetre {
                // deux hautes fenêtres éclairées par la lave
                t.rect(3, 4, 10, 10, rgb(52, 36, 40));
                for x in [4, 9] {
                    t.rect(x, 5, 3, 8, rgb(255, 112, 40));
                    t.rect(x, 5, 3, 2, rgb(255, 196, 110));
                    t.rect(x + 2, 7, 1, 6, rgb(200, 70, 30));
                }
            }
            if let Some(c) = porte {
                t.rect(4, 5, 8, 11, rgb(48, 36, 40));
                t.rect(5, 6, 6, 10, c);
                t.rect(5, 9, 6, 1, rgb(48, 36, 40));
                t.rect(5, 12, 6, 1, rgb(48, 36, 40));
            }
        } else {
            if fenetre {
                // fenêtre à quatre carreaux, encadrement blanc, volets
                t.rect(3, 5, 10, 7, rgb(70, 50, 40));
                t.rect(5, 5, 6, 7, rgb(248, 248, 242));
                t.rect(6, 6, 4, 5, rgb(84, 120, 168));
                t.rect(6, 6, 2, 2, rgb(176, 210, 240));
                t.rect(7, 6, 1, 5, rgb(248, 248, 242));
                t.rect(6, 8, 4, 1, rgb(248, 248, 242));
                t.rect(3, 5, 2, 7, rgb(86, 124, 96));
                t.rect(11, 5, 2, 7, rgb(86, 124, 96));
                t.rect(3, 5, 2, 1, rgb(110, 150, 120));
                t.rect(11, 5, 2, 1, rgb(110, 150, 120));
                if fleurs {
                    t.rect(5, 11, 6, 2, rgb(120, 76, 48));
                    for (x, c) in [(5, rgb(232, 64, 72)), (7, rgb(248, 220, 80)), (9, rgb(232, 64, 72))] {
                        t.point(x, 10, c);
                        t.point(x + 1, 10, rgb(72, 140, 64));
                    }
                }
            }
            if let Some(c) = porte {
                // porte en bois avec encadrement, poignée et marche
                t.rect(4, 4, 8, 12, rgb(70, 50, 40));
                t.rect(5, 5, 6, 10, c);
                t.rect(5, 5, 6, 1, teinte(c, 1.25));
                t.rect(7, 6, 2, 3, teinte(c, 0.8));
                t.rect(7, 10, 2, 3, teinte(c, 0.8));
                t.point(10, 10, rgb(250, 216, 96));
                t.rect(3, 15, 10, 1, rgb(170, 164, 156));
            }
        }
        t.texture()
    };
    let portes = if pierre {
        [facade(false, false, Some(rgb(96, 56, 40))), facade(false, false, Some(rgb(96, 56, 40))), facade(false, false, Some(rgb(96, 56, 40)))]
    } else {
        [facade(false, false, Some(rgb(176, 44, 48))), facade(false, false, Some(rgb(56, 110, 72))), facade(false, false, Some(rgb(128, 84, 50)))]
    };
    StyleBatiment {
        toit: [faire_toit(0), faire_toit(1), faire_toit(2), faire_toit(3)],
        mur: facade(false, false, None),
        fenetre: facade(true, false, None),
        fenetre_fleurs: facade(true, true, None),
        portes,
    }
}
fn cheminee() -> Texture2D {
    let mut t = Toile::nouvelle(8, 10);
    t.rect(1, 2, 6, 8, rgb(150, 84, 64));
    t.rect(1, 5, 6, 1, rgb(120, 64, 50));
    t.rect(0, 0, 8, 2, rgb(80, 70, 70));
    t.contour();
    t.texture()
}

/// Créneaux posés sur le bord haut d'un toit-terrasse de l'ESEO.
fn creneaux() -> Texture2D {
    let mut t = Toile::nouvelle(16, 6);
    let p = rgb(236, 224, 208);
    t.rect(0, 3, 16, 3, p);
    for x in [0, 6, 12] {
        t.rect(x, 0, 3, 3, p);
    }
    t.rect(0, 5, 16, 1, rgb(176, 160, 144));
    t.contour();
    t.texture()
}

/// Bannière rouge à crâne, accrochée sur les murs de l'ESEO.
fn banniere() -> Texture2D {
    let mut t = Toile::nouvelle(10, 18);
    t.rect(0, 0, 10, 1, rgb(220, 180, 80));
    t.rect(1, 1, 8, 14, rgb(150, 24, 36));
    t.triangle((1.0, 15.0), (9.0, 15.0), (5.0, 18.0), rgb(150, 24, 36));
    t.ellipse(5.0, 6.0, 2.5, 2.2, rgb(240, 232, 220));
    t.point(4, 6, rgb(40, 20, 20));
    t.point(6, 6, rgb(40, 20, 20));
    t.rect(4, 8, 3, 1, rgb(240, 232, 220));
    t.point(3, 3, rgb(240, 232, 220));
    t.point(7, 3, rgb(240, 232, 220));
    t.point(5, 12, rgb(230, 190, 80));
    t.contour();
    t.texture()
}

/// Tour sombre de l'ESEO, avec une meurtrière rouge (face) ou son sommet crénelé.
fn tour(haut: bool) -> Texture2D {
    let pierre = rgb(52, 48, 56);
    let mut t = Toile::pleine(pierre);
    for y in (0..16).step_by(4) {
        t.rect(0, y, 16, 1, teinte(pierre, 0.75));
        let decal = if (y / 4) % 2 == 0 { 2 } else { 6 };
        for x in (decal..16).step_by(8) {
            t.rect(x, y, 1, 4, teinte(pierre, 0.75));
        }
    }
    if haut {
        t.rect(0, 0, 16, 2, teinte(pierre, 1.3));
        t.rect(0, 0, 2, 16, teinte(pierre, 1.3));
        t.mouchetis(teinte(pierre, 1.15), 0.06, 95);
    } else {
        t.rect(7, 4, 2, 7, rgb(255, 90, 40));
        t.rect(7, 4, 2, 2, rgb(255, 180, 100));
    }
    t.texture()
}

fn rempart(face: bool) -> Texture2D {
    let pierre = rgb(70, 64, 72);
    let mut t = Toile::pleine(pierre);
    for y in (0..16).step_by(4) {
        t.rect(0, y, 16, 1, teinte(pierre, 0.7));
        let decal = if (y / 4) % 2 == 0 { 0 } else { 4 };
        for x in (decal..16).step_by(8) {
            t.rect(x, y, 1, 4, teinte(pierre, 0.7));
        }
    }
    if face {
        t.rect(0, 0, 16, 4, teinte(pierre, 1.2));
        t.rect(4, 0, 3, 2, VIDE);
        t.rect(12, 0, 3, 2, VIDE);
        t.rect(0, 4, 16, 1, teinte(pierre, 0.5));
    } else {
        t.mouchetis(teinte(pierre, 1.2), 0.08, 61);
    }
    t.texture()
}

fn lampadaire() -> Texture2D {
    let mut t = Toile::nouvelle(16, 34);
    t.rect(7, 9, 2, 23, rgb(40, 40, 46));
    t.rect(5, 31, 6, 3, rgb(40, 40, 46));
    t.rect(4, 2, 8, 7, rgb(40, 40, 46));
    t.rect(5, 3, 6, 5, rgb(255, 226, 130));
    t.rect(5, 3, 2, 5, rgb(255, 246, 200));
    t.rect(5, 0, 6, 2, rgb(40, 40, 46));
    t.contour();
    t.texture()
}

/// Cyprès noir à pointe de feu (le parvis de l'ESEO dans la v3).
fn cypres() -> Texture2D {
    let mut t = Toile::nouvelle(16, 30);
    t.ellipse(8.0, 18.0, 3.5, 11.0, rgb(30, 30, 36));
    t.ellipse(7.0, 16.0, 1.5, 8.0, rgb(52, 50, 58));
    t.triangle((8.0, 0.0), (5.0, 9.0), (11.0, 9.0), rgb(30, 30, 36));
    t.triangle((8.0, 0.0), (6.5, 5.0), (9.5, 5.0), rgb(255, 120, 40));
    t.point(8, 1, rgb(255, 220, 120));
    t.rect(7, 28, 2, 2, rgb(60, 40, 30));
    t.contour();
    t.texture()
}

// ------------------------------------------------------------------ personnages (style des héros de la v3)

#[derive(Clone, Copy, PartialEq)]
enum Coiffure {
    Courte,
    Bataille,
    Chauve,
    Longue,
    Paille,
    Pointu,
}

#[derive(Clone, Copy, PartialEq)]
enum Barbe {
    Aucune,
    Courte,
    Epaisse,
}

#[derive(Clone, Copy, PartialEq)]
enum Tenue {
    Costume,
    Tablier,
    Robe,
    Haillons,
    Os,
    Fourrure,
}

/// L'apparence d'un personnage.
struct Allure {
    peau: Color,
    cheveux: Color,
    coiffure: Coiffure,
    barbe: Barbe,
    couleur_barbe: Color,
    sourire: bool,
    sourcils_epais: bool,
    oreilles_pointues: bool,
    crane: bool,
    yeux: Color,
    haut: Color,
    accent: Color,
    tenue: Tenue,
    /// cape dans le dos, comme les héros (None : pas de cape)
    cape: Option<Color>,
    pantalon: Color,
    chaussures: Color,
}

fn allure(peau: Color, cheveux: Color, coiffure: Coiffure, haut: Color, tenue: Tenue) -> Allure {
    Allure {
        peau,
        cheveux,
        coiffure,
        barbe: Barbe::Aucune,
        couleur_barbe: cheveux,
        sourire: false,
        sourcils_epais: false,
        oreilles_pointues: false,
        crane: false,
        yeux: rgb(48, 34, 30),
        haut,
        accent: rgb(220, 180, 80),
        tenue,
        cape: None,
        pantalon: rgb(74, 64, 56),
        chaussures: rgb(70, 46, 32),
    }
}





fn maire() -> Allure {
    let mut a = allure(rgb(240, 200, 168), rgb(184, 184, 184), Coiffure::Chauve, rgb(42, 48, 64), Tenue::Costume);
    a.barbe = Barbe::Epaisse;
    a.couleur_barbe = rgb(200, 200, 200);
    a.accent = rgb(40, 80, 200); // écharpe tricolore
    a.cape = Some(rgb(48, 56, 92));
    a
}

fn josette() -> Allure {
    let mut a = allure(rgb(242, 208, 176), rgb(192, 106, 48), Coiffure::Longue, rgb(232, 160, 176), Tenue::Tablier);
    a.accent = rgb(244, 244, 240);
    a.pantalon = rgb(90, 74, 106);
    a
}

fn gaston() -> Allure {
    let mut a = allure(rgb(216, 168, 136), rgb(58, 42, 32), Coiffure::Courte, rgb(106, 64, 48), Tenue::Tablier);
    a.barbe = Barbe::Courte;
    a.couleur_barbe = rgb(80, 60, 46);
    a.accent = rgb(74, 58, 48);
    a
}

fn lucienne() -> Allure {
    let mut a = allure(rgb(232, 184, 144), rgb(122, 80, 48), Coiffure::Paille, rgb(90, 138, 74), Tenue::Robe);
    a.accent = rgb(220, 190, 110);
    a
}

fn anselme() -> Allure {
    let mut a = allure(rgb(240, 208, 176), rgb(138, 138, 138), Coiffure::Courte, rgb(26, 26, 34), Tenue::Robe);
    a.accent = rgb(240, 240, 240);
    a.cape = Some(rgb(70, 30, 40));
    a
}

/// Couleurs de l'élément de chaque biome : (principale, sombre, claire).
/// 0 Forêt (Terre), 1 Désert (Feu), 2 Mer (Eau), 3 Montagne (Glace).
fn couleurs_element(biome: usize) -> (Color, Color, Color) {
    match biome {
        0 => (rgb(104, 150, 64), rgb(110, 78, 48), rgb(176, 214, 110)),
        1 => (rgb(214, 84, 44), rgb(110, 36, 30), rgb(255, 184, 72)),
        2 => (rgb(52, 120, 200), rgb(24, 60, 110), rgb(130, 214, 236)),
        _ => (rgb(168, 208, 240), rgb(84, 120, 170), rgb(244, 250, 255)),
    }
}

fn gobelin(biome: usize) -> Allure {
    let (principale, sombre, claire) = couleurs_element(biome);
    let peau = [rgb(120, 170, 80), rgb(214, 120, 72), rgb(92, 166, 170), rgb(170, 200, 226)][biome];
    let mut a = allure(peau, teinte(peau, 0.6), Coiffure::Chauve, sombre, Tenue::Haillons);
    a.oreilles_pointues = true;
    a.sourire = true;
    a.yeux = if biome == 0 { rgb(230, 40, 30) } else { claire };
    a.cape = Some(teinte(principale, 0.7));
    a
}

fn squelette(biome: usize) -> Allure {
    let (_, _, claire) = couleurs_element(biome);
    // os : moussus, calcinés, couverts d'algues ou givrés
    let os = [rgb(220, 226, 196), rgb(196, 176, 160), rgb(206, 224, 218), rgb(226, 238, 250)][biome];
    let mut a = allure(os, os, Coiffure::Chauve, os, Tenue::Os);
    a.crane = true;
    a.yeux = claire;
    a
}

fn geant(biome: usize) -> Allure {
    let (principale, sombre, claire) = couleurs_element(biome);
    // troll de pierre, géant de lave, géant marin, géant de glace
    let peau = [rgb(132, 140, 112), rgb(150, 72, 52), rgb(88, 140, 150), rgb(160, 196, 230)][biome];
    let poils = [rgb(84, 120, 60), rgb(255, 150, 50), rgb(50, 120, 80), rgb(240, 248, 255)][biome];
    let mut a = allure(peau, poils, Coiffure::Bataille, teinte(principale, 0.9), Tenue::Fourrure);
    a.barbe = Barbe::Epaisse;
    a.couleur_barbe = poils;
    a.sourcils_epais = true;
    a.yeux = if biome == 3 { rgb(30, 60, 120) } else { claire };
    a.pantalon = sombre;
    a
}

fn sorciere(biome: usize) -> Allure {
    let (principale, sombre, claire) = couleurs_element(biome);
    let mut a = allure(rgb(170, 200, 150), rgb(30, 30, 40), Coiffure::Pointu, principale, Tenue::Robe);
    a.accent = teinte(principale, 0.8);
    a.yeux = claire;
    a.sourire = true;
    a.cape = Some(sombre);
    a
}

/// Les monstres d'un type dans les 4 biomes.
fn monstres_de(fabrique: fn(usize) -> Allure) -> [Perso; 4] {
    [perso(&fabrique(0)), perso(&fabrique(1)), perso(&fabrique(2)), perso(&fabrique(3))]
}

/// Petite icône de l'élément, qui flotte au-dessus des monstres :
/// feuille (Terre), flamme (Feu), goutte (Eau), flocon (Glace).
fn icone_element(biome: usize) -> Texture2D {
    let mut t = Toile::nouvelle(9, 9);
    let (principale, _, claire) = couleurs_element(biome);
    match biome {
        0 => {
            t.ellipse(4.5, 4.5, 3.5, 2.2, principale);
            t.ligne(1, 7, 7, 2, teinte(principale, 0.7));
        }
        1 => {
            t.ellipse(4.5, 6.0, 3.0, 2.8, principale);
            t.triangle((1.5, 6.0), (7.5, 6.0), (4.5, 0.0), principale);
            t.ellipse(4.5, 6.5, 1.5, 1.5, claire);
        }
        2 => {
            t.ellipse(4.5, 6.0, 3.0, 2.8, principale);
            t.triangle((1.5, 6.0), (7.5, 6.0), (4.5, 0.0), principale);
            t.point(3, 5, claire);
        }
        _ => {
            t.ligne(4, 0, 4, 8, claire);
            t.ligne(0, 4, 8, 4, claire);
            t.ligne(1, 1, 7, 7, principale);
            t.ligne(1, 7, 7, 1, principale);
        }
    }
    t.contour();
    t.texture()
}

/// Fabrique les 12 images d'un personnage (3 orientations x 4 pas), dans le style des héros.
fn perso(a: &Allure) -> Perso {
    let o = |orientation: i32| [peindre(a, orientation, false), peindre(a, orientation, true), peindre(a, orientation, false), peindre(a, orientation, true)];
    Perso { images: [o(0), o(1), o(2)] }
}

/// Peint un personnage de 16 x 22 pixels, aux proportions des héros (grosse tête, petit corps).
/// orientation : 0 de face, 1 de dos, 2 de profil (vers la droite).
fn peindre(a: &Allure, orientation: i32, pas: bool) -> Texture2D {
    let mut t = Toile::nouvelle(16, 24);
    let face = orientation == 0;
    let dos = orientation == 1;
    let profil = orientation == 2;
    let ombre_haut = teinte(a.haut, 0.75);

    // ---- cape (derrière le personnage, comme celles des héros)
    if let Some(cape) = a.cape {
        if face {
            t.rect(2, 12, 12, 9, teinte(cape, 0.7));
        } else if profil {
            t.triangle((5.0, 12.0), (1.0, 22.0), (8.0, 22.0), teinte(cape, 0.85));
        }
    }

    // ---- jambes
    if a.tenue != Tenue::Robe {
        let (lg, ld) = if pas { (1, 0) } else { (0, 0) };
        if profil {
            let (av, ar) = if pas { (2, -2) } else { (0, 0) };
            t.rect(6 + ar, 20, 2, 3, teinte(a.pantalon, 0.8));
            t.rect(6 + ar, 23, 3, 1, a.chaussures);
            t.rect(8 + av, 20, 2, 3, a.pantalon);
            t.rect(8 + av, 23, 3, 1, a.chaussures);
        } else {
            t.rect(5, 20, 3, 3 - lg, a.pantalon);
            t.rect(5, 23 - lg, 3, 1, a.chaussures);
            t.rect(9, 20, 3, 3 - ld, a.pantalon);
            t.rect(9, 23 - ld, 3, 1, a.chaussures);
            if pas {
                t.rect(9, 20, 3, 3, a.pantalon);
                t.rect(9, 23, 3, 1, a.chaussures);
            }
        }
    }

    // ---- corps
    let (cx0, cl) = if profil { (5, 6) } else { (4, 8) };
    let bas_corps = if a.tenue == Tenue::Robe || a.tenue == Tenue::Fourrure { 23 } else { 20 };
    t.rect(cx0, 13, cl, bas_corps - 13, a.haut);
    if a.tenue == Tenue::Robe {
        t.rect(cx0 - 1, 19, cl + 2, 4, a.haut);
        t.rect(cx0 - 1, 23, cl + 2, 1, teinte(a.haut, 0.7));
    }
    // bras
    if profil {
        let balance = if pas { 1 } else { 0 };
        t.rect(7 + balance, 14, 2, 4, ombre_haut);
        t.rect(7 + balance, 18, 2, 1, a.peau);
    } else {
        t.rect(3, 14, 1, 5, ombre_haut);
        t.rect(12, 14, 1, 5, ombre_haut);
        t.point(3, 19, a.peau);
        t.point(12, 19, a.peau);
    }
    // détails de la tenue
    match a.tenue {
        Tenue::Costume => {
            if face {
                t.rect(7, 13, 2, 4, rgb(240, 240, 236));
                t.rect(7, 14, 2, 3, rgb(150, 30, 40));
                t.ligne(4, 13, 11, 18, a.accent);
                t.ligne(5, 13, 11, 17, rgb(240, 240, 240));
            }
        }
        Tenue::Tablier => {
            if face || profil {
                t.rect(cx0 + 1, 15, cl - 2, 6, a.accent);
            }
        }
        Tenue::Robe => {
            if face {
                t.rect(7, 13, 2, 2, a.accent);
            }
        }
        Tenue::Haillons => {
            for x in cx0..cx0 + cl {
                if x % 2 == 0 {
                    t.point(x, bas_corps, a.haut);
                }
            }
            t.rect(cx0, 17, cl, 1, teinte(a.haut, 0.7));
        }
        Tenue::Os => {
            t.rect(cx0, 13, cl, bas_corps - 13, VIDE);
            t.rect(7, 13, 2, 8, a.haut);
            for y in [14, 16, 18] {
                t.rect(5, y, 6, 1, a.haut);
            }
            t.rect(5, 20, 2, 3, a.haut);
            t.rect(9, 20, 2, 3, a.haut);
            t.rect(3, 14, 1, 5, a.haut);
            t.rect(12, 14, 1, 5, a.haut);
        }
        Tenue::Fourrure => {
            for y in 13..23 {
                for x in cx0..cx0 + cl {
                    if bruit(x, y, 77) < 0.3 {
                        t.point(x, y, teinte(a.haut, 0.85));
                    }
                }
            }
        }
    }

    if let (Some(cape), true) = (a.cape, dos) {
        t.rect(3, 12, 10, 10, cape);
        t.rect(3, 12, 10, 1, teinte(cape, 1.2));
        t.rect(8, 13, 1, 8, teinte(cape, 0.8));
    }
    if let (Some(cape), true) = (a.cape, face) {
        // les pans de la cape et l'attache dorée, comme les héros
        t.rect(3, 12, 1, 9, cape);
        t.rect(12, 12, 1, 9, cape);
        t.rect(7, 12, 2, 1, rgb(224, 184, 80));
    }

    // ---- tête (grosse, comme un chibi)
    let (hx, hy, rx, ry) = if profil { (8.5, 7.0, 5.6, 6.2) } else { (8.0, 7.0, 6.3, 6.2) };
    t.ellipse(hx, hy, rx, ry, a.peau);
    if a.oreilles_pointues {
        t.triangle((2.0, 6.0), (-1.0, 3.0), (3.0, 9.0), a.peau);
        t.triangle((14.0, 6.0), (17.0, 3.0), (13.0, 9.0), a.peau);
    }
    if !dos && !a.crane {
        // ombre sous le menton
        t.rect(5, 13, 6, 1, teinte(a.peau, 0.8));
    }

    // ---- visage
    if face {
        let yeux = if a.crane { rgb(20, 16, 20) } else { a.yeux };
        if a.crane {
            t.rect(4, 7, 3, 3, yeux);
            t.rect(9, 7, 3, 3, yeux);
            t.point(8, 10, yeux);
            t.rect(5, 12, 6, 1, rgb(140, 136, 124));
            t.point(6, 12, rgb(240, 236, 220));
            t.point(8, 12, rgb(240, 236, 220));
        } else {
            t.rect(5, 8, 1, 2, yeux);
            t.rect(10, 8, 1, 2, yeux);
            t.point(6, 8, rgb(250, 250, 250));
            t.point(11, 8, rgb(250, 250, 250));
            let sourcil = if a.barbe == Barbe::Epaisse && a.couleur_barbe.r > 0.7 { a.couleur_barbe } else { teinte(a.cheveux, 0.9) };
            t.rect(4, 6, 3, 1, sourcil);
            t.rect(9, 6, 3, 1, sourcil);
            if a.sourcils_epais {
                t.rect(4, 7, 3, 1, sourcil);
                t.rect(9, 7, 3, 1, sourcil);
                t.point(5, 7, a.peau);
                t.point(10, 7, a.peau);
            }
            t.point(8, 10, teinte(a.peau, 0.82));
            if a.sourire {
                t.rect(5, 11, 6, 2, rgb(120, 40, 40));
                t.rect(6, 11, 4, 1, rgb(250, 250, 246));
            } else {
                t.rect(7, 11, 2, 1, rgb(150, 80, 70));
            }
        }
    } else if profil {
        if a.crane {
            t.rect(10, 7, 3, 3, rgb(20, 16, 20));
            t.rect(11, 12, 3, 1, rgb(140, 136, 124));
        } else {
            t.rect(11, 8, 1, 2, a.yeux);
            t.rect(10, 6, 3, if a.sourcils_epais { 2 } else { 1 }, teinte(a.cheveux, 0.9));
            t.point(14, 9, a.peau);
            t.point(14, 10, teinte(a.peau, 0.85));
            if a.sourire {
                t.rect(11, 11, 3, 1, rgb(120, 40, 40));
                t.point(12, 11, rgb(250, 250, 246));
            } else {
                t.point(12, 11, rgb(150, 80, 70));
            }
        }
    }

    // ---- barbe
    if !dos {
        let b = a.couleur_barbe;
        let dans_tete = |x: i32, y: i32| {
            let dx = (x as f32 + 0.5 - hx) / rx;
            let dy = (y as f32 + 0.5 - hy) / ry;
            dx * dx + dy * dy <= 1.0
        };
        let x_min = if profil { 7 } else { 0 };
        for y in 8..15 {
            for x in x_min..16 {
                if !dans_tete(x, y) && !(y == 13 && x > 3 && x < 12) {
                    continue;
                }
                let pixel = match a.barbe {
                    Barbe::Aucune => false,
                    Barbe::Epaisse => y >= 11 || (y >= 9 && (x <= 3 || x >= 12)) || (y == 10 && (5..=10).contains(&x)),
                    Barbe::Courte => (11..=13).contains(&y) || ((8..=10).contains(&y) && (x <= 3 || x >= 12)) || (y == 10 && (6..=9).contains(&x)),
                };
                if pixel {
                    let c = if a.barbe == Barbe::Courte && bruit(x, y, 13) < 0.3 { teinte(b, 1.25) } else { b };
                    t.point(x, y, c);
                }
            }
        }
        if a.barbe != Barbe::Aucune && face {
            // la bouche reste visible dans la barbe
            if a.sourire {
                t.rect(6, 11, 4, 1, rgb(250, 250, 246));
                t.rect(6, 12, 4, 1, rgb(120, 40, 40));
            } else {
                t.rect(7, 11, 2, 1, rgb(170, 90, 80));
            }
        }
    }

    // ---- cheveux
    let c = a.cheveux;
    let clair = teinte(c, 1.3);
    match a.coiffure {
        Coiffure::Chauve => {
            if !a.crane && !a.oreilles_pointues {
                t.rect(2, 7, 1, 3, c);
                t.rect(13, 7, 1, 3, c);
                t.point(6, 2, teinte(a.peau, 1.1));
            }
        }
        Coiffure::Courte => {
            // côtés courts, du volume sur le dessus (Matteo)
            t.ellipse(8.0, 4.2, 6.6, 3.8, c);
            t.rect(4, 0, 8, 2, c);
            t.rect(5, 0, 4, 1, clair);
            t.point(10, 1, clair);
            if face {
                t.rect(2, 5, 1, 4, c);
                t.rect(13, 5, 1, 4, c);
                t.rect(3, 5, 10, 1, c);
            } else if profil {
                t.rect(3, 5, 5, 5, c);
                t.rect(8, 5, 1, 3, c);
            } else {
                t.ellipse(8.0, 7.0, 6.4, 5.2, c);
            }
        }
        Coiffure::Bataille => {
            t.ellipse(8.0, 4.5, 6.8, 4.0, c);
            for (x, h) in [(2, 3), (5, 4), (8, 5), (11, 4), (14, 3)] {
                t.triangle((x as f32 - 1.5, 3.0), (x as f32 + 1.5, 3.0), (x as f32 + 0.5, 3.0 - h as f32), c);
            }
            t.point(6, 1, clair);
            t.point(9, 0, clair);
            if face {
                t.rect(2, 5, 1, 4, c);
                t.rect(13, 5, 1, 4, c);
                t.triangle((4.0, 4.0), (9.0, 4.0), (5.0, 7.0), c);
            } else if profil {
                t.rect(3, 5, 5, 5, c);
            } else {
                t.ellipse(8.0, 7.0, 6.4, 5.2, c);
            }
        }
        Coiffure::Longue => {
            t.ellipse(8.0, 4.5, 6.9, 4.4, c);
            if face {
                t.rect(1, 5, 3, 11, c);
                t.rect(12, 5, 3, 11, c);
                t.triangle((3.0, 3.0), (10.0, 3.0), (3.0, 7.0), c);
            } else if profil {
                t.rect(3, 4, 6, 12, c);
            } else {
                t.ellipse(8.0, 8.0, 6.8, 6.5, c);
                t.rect(2, 8, 12, 8, c);
            }
            t.point(5, 2, clair);
        }
        Coiffure::Paille => {
            t.ellipse(8.0, 4.5, 6.8, 4.2, c);
            if !dos {
                t.rect(2, 5, 2, 6, c);
                t.rect(12, 5, 2, 6, c);
            }
            let paille = rgb(228, 196, 110);
            t.ellipse(8.0, 3.5, 8.0, 2.0, paille);
            t.ellipse(8.0, 2.0, 4.5, 2.4, paille);
            t.rect(4, 3, 8, 1, rgb(176, 60, 50));
        }
        Coiffure::Pointu => {
            t.ellipse(8.0, 4.5, 6.8, 4.2, c);
            if !dos {
                t.rect(2, 5, 2, 9, c);
                t.rect(12, 5, 2, 9, c);
            }
            let chapeau = a.accent;
            t.ellipse(8.0, 4.0, 8.0, 1.6, chapeau);
            t.triangle((3.5, 4.0), (12.5, 4.0), (11.0, -4.0), chapeau);
            t.rect(4, 3, 8, 1, rgb(220, 190, 60));
        }
    }

    // mèches dans les cheveux et plis dans les vêtements, comme sur les héros
    for y in 0..t.hauteur {
        for x in 0..t.largeur {
            let p = t.lire(x, y);
            let n = bruit(x, y, 31 + orientation);
            let meme = |c: Color| (p.r - c.r).abs() + (p.g - c.g).abs() + (p.b - c.b).abs() < 0.01;
            if meme(a.cheveux) || meme(a.couleur_barbe) {
                if n < 0.22 {
                    t.point(x, y, teinte(p, 0.78));
                } else if n > 0.86 {
                    t.point(x, y, teinte(p, 1.25));
                }
            } else if meme(a.haut) && a.tenue != Tenue::Os {
                if n < 0.14 {
                    t.point(x, y, teinte(p, 0.82));
                } else if n > 0.93 {
                    t.point(x, y, teinte(p, 1.15));
                }
            }
        }
    }
    let mut t = t.tasser();
    t.contour();
    if profil {
        t.miroir(); // les héros regardent vers la gauche de profil : on fait pareil
    }
    t.texture()
}

// ------------------------------------------------------------------ animaux (profil vers la gauche, comme les héros)

/// Un œil "comme les héros" : pupille noire de 2 pixels de haut avec un reflet blanc.
fn oeil(t: &mut Toile, x: i32, y: i32) {
    t.rect(x, y, 1, 2, rgb(24, 20, 24));
    t.point(x + 1, y, rgb(24, 20, 24));
    t.point(x + 1, y + 1, rgb(24, 20, 24));
    t.point(x, y, rgb(250, 250, 250));
}

/// Quatre pattes ; en marche, les pattes d'une diagonale se lèvent d'un pixel.
fn pattes(t: &mut Toile, couleur: Color, sabot: Color, pas: bool, xs: [i32; 4], y: i32, h: i32, largeur: i32) {
    for (i, x) in xs.iter().enumerate() {
        let leve = if (i == 0 || i == 3) == pas { 1 } else { 0 };
        let c = if i % 2 == 1 { teinte(couleur, 0.8) } else { couleur };
        t.rect(*x, y, largeur, h - leve, c);
        t.rect(*x, y + h - leve - 1, largeur, 1, sabot);
    }
}

fn vache(pas: bool) -> Texture2D {
    let mut t = Toile::nouvelle(22, 17);
    let blanc = rgb(246, 244, 238);
    let noir = rgb(40, 36, 40);
    pattes(&mut t, blanc, rgb(70, 56, 48), pas, [6, 9, 15, 18], 12, 5, 2);
    t.ellipse(13.0, 9.5, 8.0, 4.5, blanc);
    t.ellipse(11.0, 8.0, 2.8, 2.2, noir);
    t.ellipse(16.5, 10.5, 2.4, 2.0, noir);
    t.ellipse(14.0, 13.0, 1.8, 1.0, rgb(244, 164, 176));
    t.ligne(21, 8, 21, 12, blanc);
    t.rect(20, 12, 2, 2, noir);
    // tête
    t.ellipse(5.0, 7.5, 4.2, 4.0, blanc);
    t.ellipse(2.6, 10.0, 2.6, 1.9, rgb(244, 176, 184));
    t.point(1, 10, rgb(150, 90, 96));
    t.point(3, 10, rgb(150, 90, 96));
    t.ellipse(6.5, 5.5, 1.6, 1.5, noir);
    t.rect(3, 2, 1, 2, rgb(236, 220, 180));
    t.rect(7, 2, 1, 2, rgb(236, 220, 180));
    t.rect(8, 4, 2, 1, noir);
    oeil(&mut t, 4, 6);
    t.contour();
    t.texture()
}

fn mouton(pas: bool) -> Texture2D {
    let mut t = Toile::nouvelle(20, 16);
    let laine = rgb(244, 240, 226);
    let peau = rgb(70, 62, 66);
    pattes(&mut t, peau, rgb(40, 36, 40), pas, [6, 8, 13, 15], 11, 5, 1);
    for (cx, cy, r) in [(9.0, 7.5, 3.6), (13.0, 7.0, 3.8), (16.0, 9.0, 3.2), (11.5, 10.0, 4.0), (7.5, 10.0, 3.0)] {
        t.ellipse(cx, cy, r, r * 0.9, laine);
    }
    for k in 0..8 {
        let x = 7 + (k * 5) % 11;
        let y = 6 + (k * 3) % 6;
        t.point(x, y, rgb(222, 216, 200));
    }
    t.ellipse(4.0, 8.5, 2.8, 3.0, peau);
    t.ellipse(5.0, 5.8, 2.4, 1.4, laine);
    t.rect(5, 8, 2, 1, peau);
    t.point(7, 7, peau);
    oeil(&mut t, 3, 8);
    t.contour();
    t.texture()
}

fn cochon(pas: bool) -> Texture2D {
    let mut t = Toile::nouvelle(20, 15);
    let rose = rgb(246, 170, 176);
    pattes(&mut t, rose, rgb(150, 90, 96), pas, [6, 8, 13, 15], 11, 4, 2);
    t.ellipse(11.5, 8.5, 7.0, 4.3, rose);
    t.ellipse(10.0, 7.0, 4.0, 1.5, teinte(rose, 1.08));
    t.ligne(18, 6, 19, 5, rose);
    t.point(19, 4, rose);
    t.ellipse(4.5, 8.0, 3.6, 3.4, rose);
    t.ellipse(1.6, 9.0, 1.8, 1.6, rgb(232, 136, 146));
    t.point(1, 9, rgb(150, 70, 80));
    t.triangle((5.0, 5.0), (8.0, 5.5), (6.5, 2.0), teinte(rose, 0.9));
    oeil(&mut t, 3, 6);
    t.contour();
    t.texture()
}

fn loup(pas: bool) -> Texture2D {
    let mut t = Toile::nouvelle(22, 16);
    let gris = rgb(132, 136, 150);
    let clair = rgb(206, 208, 216);
    pattes(&mut t, gris, rgb(60, 60, 70), pas, [6, 9, 14, 17], 11, 5, 2);
    t.ellipse(13.0, 8.5, 7.5, 3.6, gris);
    t.ellipse(12.0, 10.5, 5.0, 1.5, clair);
    t.triangle((19.0, 7.0), (22.0, 3.0), (21.0, 10.0), gris);
    t.point(21, 4, clair);
    t.ellipse(5.5, 7.0, 3.5, 3.2, gris);
    t.triangle((3.0, 7.0), (0.0, 9.0), (4.0, 10.0), gris);
    t.rect(0, 8, 1, 1, rgb(30, 28, 34));
    t.ellipse(3.5, 9.3, 2.0, 1.0, clair);
    t.triangle((5.0, 4.0), (7.0, 4.5), (6.0, 0.5), gris);
    t.triangle((7.0, 4.5), (9.0, 5.0), (8.5, 1.5), teinte(gris, 0.85));
    t.rect(4, 6, 1, 2, rgb(240, 200, 60));
    t.point(4, 6, rgb(30, 28, 34));
    t.contour();
    t.texture()
}

fn lion(pas: bool) -> Texture2D {
    let mut t = Toile::nouvelle(22, 17);
    let robe = rgb(224, 172, 96);
    let criniere = rgb(156, 86, 40);
    pattes(&mut t, robe, rgb(120, 76, 40), pas, [7, 10, 15, 18], 12, 5, 2);
    t.ellipse(14.0, 9.5, 7.0, 3.8, robe);
    t.ellipse(13.0, 11.5, 4.5, 1.4, teinte(robe, 1.1));
    t.ligne(20, 9, 21, 4, robe);
    t.ellipse(21.0, 3.5, 1.2, 1.4, criniere);
    for (cx, cy, r) in [(6.0, 7.5, 5.5), (8.5, 6.0, 3.5), (8.5, 10.5, 3.2)] {
        t.ellipse(cx, cy, r, r, criniere);
    }
    for k in 0..6 {
        t.point(2 + (k * 3) % 9, 3 + (k * 5) % 10, teinte(criniere, 1.25));
    }
    t.ellipse(5.0, 8.0, 3.3, 3.2, robe);
    t.ellipse(3.0, 9.8, 2.0, 1.3, rgb(244, 216, 168));
    t.rect(2, 9, 2, 1, rgb(70, 40, 30));
    oeil(&mut t, 4, 6);
    t.contour();
    t.texture()
}

fn zebre(pas: bool) -> Texture2D {
    let mut t = Toile::nouvelle(22, 18);
    let blanc = rgb(246, 246, 242);
    let noir = rgb(36, 32, 36);
    pattes(&mut t, blanc, noir, pas, [7, 10, 15, 18], 12, 6, 2);
    t.ellipse(14.0, 9.5, 7.5, 3.8, blanc);
    t.rect(5, 3, 3, 8, blanc);
    t.ellipse(4.0, 4.5, 3.4, 2.4, blanc);
    t.ellipse(1.5, 5.5, 1.6, 1.4, rgb(60, 56, 60));
    t.rect(7, 1, 1, 10, noir); // crinière
    t.rect(6, 1, 1, 2, noir);
    t.ligne(21, 8, 21, 13, noir);
    // rayures
    for x in [8, 10, 12, 14, 16, 18, 20] {
        for y in 6..13 {
            if t.lire(x, y).a > 0.5 && t.lire(x, y).r > 0.9 && bruit(x, y, 4) < 0.85 {
                t.point(x + if y % 3 == 0 { 1 } else { 0 }, y, noir);
            }
        }
    }
    for y in [4, 6, 8] {
        t.rect(5, y, 2, 1, noir);
    }
    for (i, x) in [7, 10, 15, 18].iter().enumerate() {
        t.rect(*x, 14 + (i as i32 % 2), 2, 1, noir);
    }
    oeil(&mut t, 3, 3);
    t.contour();
    t.texture()
}

fn elephant(pas: bool) -> Texture2D {
    let mut t = Toile::nouvelle(26, 20);
    let gris = rgb(150, 154, 170);
    pattes(&mut t, gris, rgb(110, 112, 126), pas, [9, 12, 18, 21], 13, 6, 3);
    t.ellipse(16.0, 10.0, 9.0, 6.0, gris);
    t.ellipse(15.0, 7.0, 6.0, 2.0, teinte(gris, 1.08));
    t.ligne(25, 9, 25, 13, gris);
    t.ellipse(7.0, 8.0, 4.8, 4.6, gris);
    // trompe recourbée
    t.rect(2, 9, 3, 6, gris);
    t.rect(1, 14, 3, 2, gris);
    t.rect(0, 13, 2, 2, gris);
    t.rect(3, 10, 3, 1, rgb(248, 244, 232)); // défense
    t.point(2, 11, rgb(248, 244, 232));
    t.ellipse(10.5, 8.0, 3.6, 4.6, teinte(gris, 0.86)); // oreille
    t.ellipse(10.0, 7.5, 2.4, 3.4, rgb(206, 170, 176));
    oeil(&mut t, 5, 6);
    t.contour();
    t.texture()
}

fn girafe(pas: bool) -> Texture2D {
    let mut t = Toile::nouvelle(20, 28);
    let jaune = rgb(240, 200, 104);
    let tache = rgb(176, 104, 52);
    pattes(&mut t, jaune, rgb(110, 70, 40), pas, [8, 10, 14, 16], 19, 8, 2);
    t.ellipse(13.0, 17.5, 6.5, 3.5, jaune);
    // long cou
    for k in 0..12 {
        t.rect(7 - k / 4, 15 - k, 3, 1, jaune);
    }
    t.ellipse(4.0, 4.5, 3.2, 2.2, jaune);
    t.ellipse(1.8, 5.2, 1.6, 1.3, rgb(220, 176, 120));
    t.rect(3, 0, 1, 3, tache);
    t.rect(5, 0, 1, 3, tache);
    t.rect(9, 4, 1, 11, tache); // crinière
    for (x, y) in [(10, 15), (13, 16), (16, 17), (12, 19), (15, 19), (7, 11), (6, 7), (8, 13)] {
        t.rect(x, y, 2, 2, tache);
    }
    t.ligne(19, 16, 19, 20, jaune);
    oeil(&mut t, 4, 3);
    t.contour();
    t.texture()
}

fn cerf(pas: bool) -> Texture2D {
    let mut t = Toile::nouvelle(22, 20);
    let robe = rgb(160, 104, 62);
    pattes(&mut t, robe, rgb(70, 46, 30), pas, [7, 9, 15, 17], 13, 7, 2);
    t.ellipse(13.0, 11.0, 7.0, 3.6, robe);
    t.ellipse(12.0, 13.0, 4.5, 1.3, rgb(232, 212, 180));
    t.rect(19, 9, 2, 2, rgb(244, 240, 232));
    t.rect(6, 5, 3, 6, robe);
    t.ellipse(5.0, 5.5, 3.2, 2.4, robe);
    t.ellipse(2.5, 6.5, 1.5, 1.2, rgb(70, 46, 30));
    let bois = rgb(232, 214, 176);
    t.ligne(6, 3, 6, 0, bois);
    t.ligne(6, 1, 4, 0, bois);
    t.ligne(8, 3, 10, 0, bois);
    t.ligne(9, 1, 11, 2, bois);
    t.point(8, 4, robe);
    for (x, y) in [(10, 9), (13, 8), (16, 9)] {
        t.point(x, y, rgb(240, 230, 210));
    }
    oeil(&mut t, 4, 4);
    t.contour();
    t.texture()
}

fn ours(pas: bool) -> Texture2D {
    let mut t = Toile::nouvelle(22, 18);
    let brun = rgb(120, 78, 50);
    pattes(&mut t, brun, rgb(60, 40, 30), pas, [6, 9, 15, 18], 12, 6, 3);
    t.ellipse(13.0, 9.5, 8.5, 5.0, brun);
    t.ellipse(12.0, 7.0, 6.0, 2.0, teinte(brun, 1.1));
    t.ellipse(5.5, 8.5, 4.2, 4.0, brun);
    t.ellipse(5.0, 5.0, 1.6, 1.6, brun);
    t.ellipse(8.5, 5.0, 1.6, 1.6, brun);
    t.point(5, 5, rgb(200, 150, 120));
    t.ellipse(2.8, 10.0, 2.2, 1.6, rgb(204, 160, 116));
    t.rect(1, 9, 2, 1, rgb(30, 24, 24));
    oeil(&mut t, 4, 7);
    t.contour();
    t.texture()
}

fn pingouin(pas: bool) -> Texture2D {
    let mut t = Toile::nouvelle(14, 18);
    let noir = rgb(40, 44, 60);
    let d = if pas { 1 } else { 0 };
    t.rect(4 + d, 16, 3, 2, rgb(248, 150, 40));
    t.rect(8 - d, 16, 3, 2, rgb(248, 150, 40));
    t.ellipse(7.0, 10.5, 5.0, 6.0, noir);
    t.ellipse(6.5, 11.5, 3.4, 4.6, rgb(246, 246, 250));
    t.ellipse(7.0, 4.5, 3.8, 3.6, noir);
    t.ellipse(6.0, 5.0, 2.2, 2.0, rgb(246, 246, 250));
    t.triangle((2.0, 5.0), (4.5, 4.0), (4.5, 6.0), rgb(248, 170, 40));
    t.triangle((11.0, 8.0), (13.5, 13.0 + d as f32), (11.0, 13.0), noir);
    oeil(&mut t, 5, 3);
    t.contour();
    t.texture()
}

fn lynx(pas: bool) -> Texture2D {
    let mut t = Toile::nouvelle(20, 16);
    let robe = rgb(214, 180, 128);
    pattes(&mut t, robe, rgb(120, 90, 60), pas, [6, 8, 13, 15], 11, 5, 2);
    t.ellipse(12.0, 8.5, 6.5, 3.3, robe);
    t.ellipse(11.0, 10.5, 4.0, 1.2, rgb(244, 232, 210));
    t.rect(18, 6, 2, 2, robe);
    t.point(19, 6, rgb(40, 32, 30));
    for (x, y) in [(9, 7), (12, 6), (15, 8), (11, 9), (14, 10)] {
        t.point(x, y, rgb(140, 100, 60));
    }
    t.ellipse(5.0, 7.5, 3.6, 3.2, robe);
    t.triangle((3.0, 5.0), (5.0, 5.0), (3.5, 1.0), robe);
    t.triangle((6.0, 5.0), (8.0, 5.0), (7.5, 1.0), robe);
    t.point(3, 0, rgb(40, 32, 30));
    t.point(7, 0, rgb(40, 32, 30));
    t.ellipse(2.5, 9.0, 1.6, 1.3, rgb(244, 232, 210));
    t.point(1, 8, rgb(60, 40, 40));
    t.rect(4, 6, 1, 2, rgb(120, 170, 70));
    t.point(4, 6, rgb(24, 20, 24));
    t.contour();
    t.texture()
}

fn crabe(pas: bool) -> Texture2D {
    let mut t = Toile::nouvelle(22, 15);
    let rouge = rgb(226, 76, 56);
    let p = if pas { 1 } else { 0 };
    for k in 0..3 {
        t.ligne(6 - k, 10 + k / 2, 3 - k, 13 - p, teinte(rouge, 0.8));
        t.ligne(15 + k, 10 + k / 2, 18 + k, 13 - p, teinte(rouge, 0.8));
    }
    t.ellipse(11.0, 9.5, 6.5, 3.8, rouge);
    t.ellipse(11.0, 8.0, 4.5, 1.6, rgb(248, 132, 100));
    for (cx, cy) in [(3.0, 4.5 + p as f32), (19.0, 5.5 - p as f32)] {
        t.ellipse(cx, cy, 2.8, 2.4, rouge);
        t.rect(cx as i32 - 1, cy as i32 - 3, 2, 2, VIDE);
    }
    t.rect(8, 4, 1, 3, rouge);
    t.rect(13, 4, 1, 3, rouge);
    t.rect(7, 2, 3, 3, rgb(250, 250, 250));
    t.rect(12, 2, 3, 3, rgb(250, 250, 250));
    t.rect(8, 3, 1, 2, rgb(20, 20, 20));
    t.rect(13, 3, 1, 2, rgb(20, 20, 20));
    t.contour();
    t.texture()
}

// ------------------------------------------------------------------ accessoires des scènes de Matteo

/// L'étal du vendeur de cailloux : une table, des cailloux et une pancarte.
fn etal() -> Texture2D {
    let mut t = Toile::nouvelle(24, 18);
    let bois = rgb(150, 100, 60);
    t.rect(1, 9, 22, 3, bois);
    t.rect(1, 9, 22, 1, teinte(bois, 1.2));
    t.rect(2, 12, 2, 6, teinte(bois, 0.8));
    t.rect(20, 12, 2, 6, teinte(bois, 0.8));
    for (x, c) in [(3, rgb(150, 150, 160)), (8, rgb(180, 176, 170)), (13, rgb(130, 128, 136)), (18, rgb(200, 196, 188))] {
        t.ellipse(x as f32 + 1.5, 7.5, 2.2, 1.6, c);
        t.point(x + 1, 6, teinte(c, 1.25));
    }
    t.rect(9, 0, 7, 5, rgb(240, 224, 180));
    t.rect(12, 5, 1, 3, bois);
    t.rect(10, 2, 5, 1, rgb(120, 60, 40));
    t.contour();
    t.texture()
}

/// La serviette de plage de Matteo, perdu dans le désert : assez grande pour deux.
fn serviette() -> Texture2D {
    let mut t = Toile::nouvelle(34, 16);
    for x in 0..34 {
        let c = if (x / 3) % 2 == 0 { rgb(240, 80, 120) } else { rgb(250, 240, 220) };
        t.rect(x, 0, 1, 16, c);
    }
    // franges aux deux bouts
    for y in (0..16).step_by(2) {
        t.point(0, y, VIDE);
        t.point(33, y, VIDE);
    }
    t.contour();
    t.texture()
}

/// Un parasol rayé, planté dans le sable.
fn parasol() -> Texture2D {
    let mut t = Toile::nouvelle(28, 30);
    t.rect(13, 8, 2, 22, rgb(200, 190, 170));
    t.ellipse(14.0, 9.0, 13.5, 8.0, rgb(250, 240, 220));
    // les rayures, en éventail depuis le sommet
    for k in 0..7 {
        if k % 2 == 0 {
            let x0 = 1.0 + k as f32 * 3.8;
            t.triangle((14.0, 1.0), (x0, 9.0), (x0 + 3.8, 9.0), rgb(250, 140, 40));
        }
    }
    t.rect(0, 9, 28, 10, VIDE); // on ne garde que le dôme
    for x in (1..27).step_by(4) {
        t.ellipse(x as f32 + 2.0, 9.0, 2.0, 1.2, rgb(250, 240, 220));
    }
    t.rect(13, 9, 2, 21, rgb(200, 190, 170));
    t.contour();
    t.texture()
}

/// Kevin le zombie : peau verte, chemise à fleurs de vacances.
fn zombie() -> Allure {
    let mut a = allure(rgb(140, 184, 116), rgb(56, 64, 44), Coiffure::Bataille, rgb(236, 120, 60), Tenue::Haillons);
    a.yeux = rgb(200, 30, 30);
    a.pantalon = rgb(90, 80, 110);
    a.chaussures = rgb(60, 50, 40);
    a
}

/// Casquette et lunettes de soleil, sur une toile de la taille d'un personnage (16 x 22).
/// `centre` : colonne du milieu du visage ; `yeux` : ligne des yeux.
fn vacances(centre: i32, yeux: i32, couleur: Color) -> Texture2D {
    let mut t = Toile::nouvelle(16, 22);
    // casquette : le dessus arrondi, puis la visière qui avance au-dessus des yeux
    t.ellipse(centre as f32 + 0.5, yeux as f32 - 5.5, 6.0, 4.0, couleur);
    t.rect(centre - 6, yeux - 6, 13, 3, couleur);
    t.point(centre - 2, yeux - 8, teinte(couleur, 1.35));
    t.point(centre - 1, yeux - 8, teinte(couleur, 1.35));
    t.rect(centre - 7, yeux - 3, 15, 1, teinte(couleur, 0.7));
    t.point(centre, yeux - 9, rgb(250, 250, 250)); // le bouton du dessus
    t.contour();
    // lunettes : deux verres noirs reliés par un pont, avec un reflet
    let noir = rgb(16, 16, 24);
    t.rect(centre - 5, yeux, 4, 2, noir);
    t.rect(centre + 1, yeux, 4, 2, noir);
    t.rect(centre - 1, yeux, 2, 1, noir);
    t.point(centre - 6, yeux, noir);
    t.point(centre + 5, yeux, noir);
    t.point(centre - 4, yeux, rgb(160, 200, 255));
    t.point(centre + 2, yeux, rgb(160, 200, 255));
    t.texture()
}

// ------------------------------------------------------------------ montures et boss

/// Cheval (animal de la forêt et monture du héros), de profil vers la gauche.
fn cheval(pas: bool) -> Texture2D {
    let mut t = Toile::nouvelle(22, 19);
    let robe = rgb(156, 98, 58);
    let criniere = rgb(64, 40, 28);
    pattes(&mut t, robe, rgb(50, 36, 30), pas, [7, 10, 16, 19], 12, 7, 2);
    t.ellipse(14.0, 10.0, 7.5, 3.8, robe);
    t.ellipse(13.0, 12.0, 5.0, 1.3, teinte(robe, 1.12));
    // queue
    t.rect(20, 8, 2, 7, criniere);
    t.point(21, 15, criniere);
    // encolure et tête allongée
    for k in 0..6 {
        t.rect(6 - k / 3, 9 - k, 4, 1, robe);
    }
    t.ellipse(4.0, 3.5, 2.6, 2.2, robe);
    t.rect(0, 3, 4, 3, robe);
    t.rect(0, 5, 2, 1, teinte(robe, 0.7));
    t.point(0, 4, rgb(40, 28, 24));
    t.triangle((5.0, 2.0), (7.0, 2.0), (6.5, -1.0), robe);
    // crinière
    for k in 0..7 {
        t.rect(8 - k / 3, 9 - k, 2, 1, criniere);
    }
    t.rect(5, 1, 3, 2, criniere);
    // selle rouge
    t.rect(11, 6, 6, 2, rgb(168, 40, 40));
    t.rect(11, 8, 6, 1, rgb(220, 180, 80));
    oeil(&mut t, 3, 2);
    t.contour();
    t.texture()
}

/// Dauphin (animal de la mer et monture sur l'eau), de profil vers la gauche.
fn dauphin(saut: bool) -> Texture2D {
    let mut t = Toile::nouvelle(24, 15);
    let peau = rgb(108, 150, 200);
    let dy = if saut { -1 } else { 0 };
    t.ellipse(12.0, 9.0 + dy as f32, 9.0, 3.6, peau);
    t.ellipse(11.0, 11.0 + dy as f32, 6.5, 1.5, rgb(222, 234, 246));
    t.rect(0, 9 + dy, 4, 2, peau); // rostre
    t.rect(0, 10 + dy, 3, 1, rgb(222, 234, 246));
    t.triangle((11.0, 6.0 + dy as f32), (15.0, 6.0 + dy as f32), (15.0, 1.0 + dy as f32), peau);
    t.triangle((20.0, 9.0 + dy as f32), (24.0, 4.0 + dy as f32), (23.0, 9.0 + dy as f32), peau);
    t.triangle((20.0, 9.0 + dy as f32), (24.0, 14.0 + dy as f32), (23.0, 9.0 + dy as f32), teinte(peau, 0.85));
    t.triangle((9.0, 11.0 + dy as f32), (12.0, 11.0 + dy as f32), (11.0, 14.0 + dy as f32), teinte(peau, 0.85));
    oeil(&mut t, 5, 7 + dy);
    t.contour();
    t.texture()
}

fn baleine(souffle: bool) -> Texture2D {
    let mut t = Toile::nouvelle(34, 18);
    let bleu = rgb(70, 96, 150);
    t.ellipse(15.0, 11.0, 14.0, 5.5, bleu);
    t.ellipse(13.0, 14.0, 10.0, 2.0, rgb(200, 214, 232));
    for x in (5..20).step_by(2) {
        t.point(x, 14, rgb(150, 170, 200));
    }
    t.triangle((27.0, 10.0), (34.0, 5.0), (32.0, 11.0), bleu);
    t.triangle((27.0, 11.0), (34.0, 16.0), (32.0, 11.0), teinte(bleu, 0.85));
    t.ellipse(14.0, 14.5, 3.0, 1.2, teinte(bleu, 0.8));
    t.rect(2, 11, 10, 1, teinte(bleu, 0.6)); // bouche
    oeil(&mut t, 7, 9);
    if souffle {
        let eau = rgb(220, 240, 255);
        t.rect(12, 2, 1, 3, eau);
        t.point(10, 1, eau);
        t.point(14, 1, eau);
        t.point(11, 0, eau);
        t.point(13, 0, eau);
    }
    t.contour();
    t.texture()
}

fn poisson(nage: bool) -> Texture2D {
    let mut t = Toile::nouvelle(14, 10);
    let orange = rgb(248, 140, 48);
    let d = if nage { 1.0 } else { 0.0 };
    t.ellipse(6.0, 5.0, 5.0, 3.2, orange);
    t.triangle((10.0, 5.0), (14.0, 1.0 + d), (14.0, 9.0 - d), orange);
    t.rect(5, 2, 1, 6, rgb(250, 250, 250));
    t.rect(8, 3, 1, 4, rgb(250, 250, 250));
    t.triangle((5.0, 2.0), (8.0, 2.0), (7.0, 0.0), teinte(orange, 0.85));
    oeil(&mut t, 2, 4);
    t.contour();
    t.texture()
}

fn requin(nage: bool) -> Texture2D {
    let mut t = Toile::nouvelle(28, 16);
    let gris = rgb(112, 124, 140);
    let d = if nage { 1.0 } else { 0.0 };
    t.ellipse(13.0, 10.0, 11.0, 3.8, gris);
    t.ellipse(12.0, 12.0, 8.0, 1.5, rgb(234, 236, 240));
    t.triangle((0.0, 10.0), (4.0, 7.0), (4.0, 12.0), gris);
    t.triangle((11.0, 7.0), (16.0, 7.0), (15.0, 0.0), gris); // aileron
    t.triangle((22.0, 9.0), (28.0, 3.0 + d), (25.0, 10.0), gris);
    t.triangle((22.0, 10.0), (28.0, 15.0 - d), (25.0, 10.0), teinte(gris, 0.85));
    t.triangle((11.0, 12.0), (15.0, 12.0), (14.0, 15.0), teinte(gris, 0.85));
    for x in [3, 5, 7] {
        t.point(x, 12, rgb(250, 250, 250)); // dents
    }
    t.rect(2, 11, 7, 1, rgb(60, 30, 40));
    for x in [9, 10, 11] {
        t.point(x, 9, teinte(gris, 0.7)); // ouïes
    }
    oeil(&mut t, 5, 8);
    t.contour();
    t.texture()
}

/// Un dragon de 32 x 32 pixels, ailes hautes ou basses.
/// couleur : 0 vert (Forêt), 1 doré (Désert), 2 bleu (Mer), 3 blanc (Montagne), 4 rouge (le boss).
fn dragon(ailes_basses: bool, couleur: usize) -> Texture2D {
    let mut t = Toile::nouvelle(32, 32);
    let (rouge, sombre, ventre) = match couleur {
        0 => (rgb(76, 148, 72), rgb(40, 92, 48), rgb(214, 220, 130)),
        1 => (rgb(222, 156, 52), rgb(150, 82, 30), rgb(255, 230, 150)),
        2 => (rgb(56, 112, 196), rgb(30, 60, 120), rgb(150, 220, 236)),
        3 => (rgb(214, 232, 248), rgb(120, 156, 200), rgb(250, 252, 255)),
        _ => (rgb(184, 40, 48), rgb(120, 20, 36), rgb(240, 176, 96)),
    };
    let h = if ailes_basses { 10.0 } else { 0.0 };
    t.triangle((12.0, 14.0), (0.0, 2.0 + h), (4.0, 18.0), sombre);
    t.triangle((20.0, 14.0), (32.0, 2.0 + h), (28.0, 18.0), sombre);
    t.triangle((12.0, 14.0), (2.0, 6.0 + h), (6.0, 16.0), teinte(rouge, 0.82));
    t.triangle((20.0, 14.0), (30.0, 6.0 + h), (26.0, 16.0), teinte(rouge, 0.82));
    t.triangle((16.0, 24.0), (28.0, 30.0), (24.0, 26.0), rouge);
    t.ellipse(16.0, 20.0, 7.0, 8.0, rouge);
    t.ellipse(16.0, 22.0, 4.0, 5.5, ventre);
    for y in [19, 22, 25] {
        t.rect(13, y, 6, 1, teinte(ventre, 0.85));
    }
    t.ellipse(16.0, 9.0, 5.5, 5.0, rouge);
    t.triangle((12.0, 6.0), (10.0, 0.0), (14.0, 5.0), rgb(240, 232, 208));
    t.triangle((20.0, 6.0), (22.0, 0.0), (18.0, 5.0), rgb(240, 232, 208));
    t.ellipse(16.0, 12.0, 3.5, 2.0, teinte(rouge, 1.12));
    t.rect(13, 8, 2, 2, rgb(255, 232, 64));
    t.rect(17, 8, 2, 2, rgb(255, 232, 64));
    t.point(14, 9, CONTOUR);
    t.point(17, 9, CONTOUR);
    t.rect(10, 27, 3, 3, sombre);
    t.rect(19, 27, 3, 3, sombre);
    t.contour();
    t.texture()
}

// ------------------------------------------------------------------ la tour de Dimitri

// ------------------------------------------------------------------ les méchants (annexe A)

/// Brieuc Plantadinho, seigneur de la citadelle de l'ESEO : 48 x 38 pixels.
/// Visage d'après la photo (mèche châtain clair, yeux bleu-gris) avec une grosse barbe,
/// couronne de fer noir, armure noire à liseré rouge et or, col de fourrure,
/// épaulières à pointes, bras nus énormes et poilus, cape rouge, ailes de dragon.
fn brieuc(ailes_basses: bool, bouche_ouverte: bool) -> Texture2D {
    let mut t = Toile::nouvelle(48, 38);
    let peau = rgb(240, 196, 166);
    let poils = rgb(120, 76, 46);
    let cheveux = rgb(164, 112, 64);
    let barbe = rgb(118, 74, 44);
    let fer = rgb(46, 44, 56);
    let fer_clair = rgb(92, 90, 108);
    let rouge = rgb(150, 26, 40);
    let or = rgb(214, 176, 82);
    let fourrure = rgb(78, 58, 46);
    let aile = rgb(120, 22, 36);
    let aile_sombre = rgb(78, 12, 26);

    // ailes de dragon
    let h = if ailes_basses { 8.0 } else { 0.0 };
    for (cote, x_epaule, x_bout) in [(-1.0, 17.0, 1.0), (1.0, 31.0, 47.0)] {
        let x_mi = (x_epaule + x_bout) / 2.0;
        t.triangle((x_epaule, 14.0), (x_bout, 1.0 + h), (x_bout - cote * 2.0, 22.0 + h * 0.5), aile);
        t.triangle((x_epaule, 14.0), (x_mi, 4.0 + h), (x_mi, 24.0), aile);
        t.ligne(x_epaule as i32, 14, x_bout as i32, (1.0 + h) as i32, aile_sombre);
        t.ligne(x_epaule as i32, 15, x_mi as i32, 24, aile_sombre);
        t.ligne(x_epaule as i32, 14, (x_bout - cote * 2.0) as i32, (22.0 + h * 0.5) as i32, aile_sombre);
        t.point(x_bout as i32, (1.0 + h) as i32 - 1, rgb(230, 220, 200));
    }
    // cape rouge derrière les jambes
    t.triangle((15.0, 18.0), (33.0, 18.0), (36.0, 37.0), teinte(rouge, 0.75));
    t.triangle((15.0, 18.0), (12.0, 37.0), (36.0, 37.0), teinte(rouge, 0.75));

    // jambières de fer (il vole : les pieds pendent)
    for x in [18, 26] {
        t.rect(x, 29, 4, 6, fer);
        t.rect(x, 29, 1, 6, fer_clair);
        t.rect(x - 1, 35, 6, 2, rgb(30, 28, 36));
        t.point(x + 2, 31, or);
    }
    // cuirasse noire, liseré rouge et or, tassette rouge au crâne
    t.ellipse(24.0, 20.5, 10.0, 7.0, fer);
    t.rect(15, 20, 18, 9, fer);
    t.ellipse(21.0, 19.0, 3.0, 2.0, fer_clair); // reflets des pectoraux
    t.ellipse(27.0, 19.0, 3.0, 2.0, fer_clair);
    t.rect(16, 25, 16, 1, rouge);
    t.rect(16, 26, 16, 1, or);
    t.rect(20, 27, 8, 4, rouge);
    t.ellipse(24.0, 28.5, 1.6, 1.4, rgb(236, 228, 210)); // crâne
    t.point(23, 28, rgb(30, 20, 20));
    t.point(25, 28, rgb(30, 20, 20));
    for x in [17, 21, 27, 31] {
        t.point(x, 23, or); // rivets
    }
    // bras nus énormes et poilus, brassards à pointes
    for (cote, cx) in [(-1.0, 11.5f32), (1.0, 36.5f32)] {
        t.ellipse(cx, 19.5, 4.8, 4.2, peau);
        t.ellipse(cx - 1.2, 18.5, 2.2, 1.6, teinte(peau, 1.12));
        t.ellipse(cx - cote * 0.8, 25.0, 3.8, 3.0, fer); // brassard
        t.point((cx - cote * 4.6) as i32, 24, fer_clair); // pointe
        t.point((cx - cote * 4.6) as i32, 26, fer_clair);
        let px = (cx - cote * 0.8) as i32 - 2;
        t.rect(px, 27, 5, 3, peau);
        t.rect(px, 29, 5, 1, teinte(peau, 0.82));
        for (dx, dy) in [(-2.0, 19.0), (1.0, 21.0), (-1.0, 17.0)] {
            t.point((cx + dx) as i32, dy as i32, poils);
        }
    }
    // épaulières à pointes
    for (cx, pointe) in [(11.0f32, 6.0f32), (37.0, 42.0)] {
        t.ellipse(cx, 15.0, 5.0, 2.8, fer);
        t.ellipse(cx - 1.0, 14.2, 2.5, 1.0, fer_clair);
        t.triangle((cx - 1.5, 13.0), (cx + 1.5, 13.0), (pointe, 10.0), fer_clair);
        t.rect(cx as i32 - 4, 17, 9, 1, or);
    }
    // col de fourrure
    t.ellipse(24.0, 14.5, 8.0, 2.8, fourrure);
    for x in (17..32).step_by(2) {
        t.point(x, 13, teinte(fourrure, 1.3));
    }

    // tête : mèche châtain clair, yeux bleu-gris, grosse barbe
    t.ellipse(24.0, 8.0, 7.0, 7.0, peau);
    for y in 9..17 {
        for x in 15..34 {
            let dx = (x as f32 + 0.5 - 24.0) / 7.4;
            let dy = (y as f32 + 0.5 - 9.5) / 6.8;
            if dx * dx + dy * dy <= 1.0 && (y >= 11 || x <= 18 || x >= 30) {
                t.point(x, y, if bruit(x, y, 7) < 0.25 { teinte(barbe, 1.25) } else { barbe });
            }
        }
    }
    t.rect(21, 11, 6, 1, barbe);
    if bouche_ouverte {
        t.ellipse(24.0, 13.0, 2.6, 1.8, rgb(90, 20, 20));
        t.ellipse(24.0, 13.2, 1.6, 1.0, rgb(255, 170, 60));
    } else {
        t.rect(22, 12, 4, 1, rgb(150, 70, 60));
        t.point(26, 11, rgb(150, 70, 60)); // rictus
    }
    for x in [20, 26] {
        t.rect(x, 7, 2, 2, rgb(80, 112, 146));
        t.point(x, 7, rgb(250, 250, 250));
        t.rect(x - 1, 5, 4, 1, teinte(cheveux, 0.6)); // sourcils froncés
    }
    t.point(20, 5, teinte(cheveux, 0.6));
    t.point(28, 5, teinte(cheveux, 0.6));
    t.point(24, 9, teinte(peau, 0.85));
    t.ellipse(24.0, 3.5, 7.6, 3.8, cheveux);
    t.triangle((17.0, 3.0), (29.0, 2.0), (30.0, 7.0), cheveux);
    t.rect(17, 3, 2, 5, cheveux);
    t.rect(30, 3, 2, 5, cheveux);
    // couronne de fer noir aux pierres rouges
    t.rect(18, 1, 13, 2, fer);
    for x in [18, 21, 24, 27, 30] {
        t.rect(x, -1, 1, 2, fer);
        t.point(x, 0, fer_clair);
    }
    t.point(24, 1, rgb(230, 40, 50));
    t.point(20, 1, rgb(230, 40, 50));
    t.point(28, 1, rgb(230, 40, 50));
    t.contour();
    t.texture()
}

/// Le souffle de feu de Brieuc : un jet de flammes de 16 x 30 pixels, en 3 images.
fn flamme(image: i32) -> Texture2D {
    let mut t = Toile::nouvelle(16, 30);
    let decal = image as f32 * 1.3;
    t.triangle((5.5, 0.0), (10.5, 0.0), (8.0 + (decal - 1.3), 30.0), rgb(220, 50, 30));
    t.ellipse(8.0, 20.0 + decal, 6.0, 8.0, rgb(240, 90, 30));
    t.ellipse(8.0, 18.0 + decal, 4.0, 6.5, rgb(255, 160, 40));
    t.ellipse(8.0, 15.0 + decal, 2.2, 5.0, rgb(255, 236, 140));
    for k in 0..5 {
        let x = (bruit(k, image, 8) * 14.0) as i32 + 1;
        let y = (bruit(image, k, 9) * 26.0) as i32 + 2;
        t.point(x, y, rgb(255, 220, 90));
    }
    t.texture()
}

/// Mathis, gardien d'une tour : 18 x 42 pixels, le plus grand de tous.
/// Boucles châtain-roux, taches de rousseur, sourire en coin, petite touffe au menton.
/// Chevalier noir dégingandé : cotte de mailles, tabard violet sombre brodé d'une flèche
/// dorée vers le haut (« je suis grand »), cape, et une minuscule dague (il tape mollement).
/// orientation : 0 de face, 1 de dos, 2 de profil vers la gauche.
fn mathis(orientation: i32, pas: bool) -> Texture2D {
    let mut t = Toile::nouvelle(18, 36);
    let peau = rgb(244, 210, 184);
    let cheveux = rgb(132, 74, 38);
    let boucle = rgb(196, 122, 62);
    let mailles = rgb(128, 132, 146);
    let tabard = rgb(58, 30, 78);
    let cape = rgb(34, 20, 46);
    let or = rgb(214, 176, 82);
    let cuir = rgb(70, 48, 34);
    let face = orientation == 0;
    let dos = orientation == 1;
    let profil = orientation == 2;

    // cape (derrière)
    if face {
        t.rect(3, 13, 12, 12, teinte(cape, 0.8));
    } else if profil {
        t.triangle((10.0, 13.0), (15.0, 26.0), (8.0, 26.0), cape);
    }
    // longues jambes en chausses sombres, bottes de cuir
    let (lg, ld) = if pas { (1, 0) } else { (0, 0) };
    if profil {
        let (av, ar) = if pas { (-2, 2) } else { (0, 0) };
        for (x, c) in [(7 + ar, rgb(40, 34, 48)), (9 + av, rgb(52, 44, 62))] {
            t.rect(x, 25, 2, 6, c);
            t.rect(x - 1, 31, 3, 5, cuir);
        }
    } else {
        for (x, l) in [(5, lg), (10, ld)] {
            t.rect(x, 25, 3, 6 - l, rgb(48, 40, 58));
            t.rect(x, 31 - l, 3, 4, cuir);
            t.rect(x, 31 - l, 3, 1, teinte(cuir, 1.3));
        }
    }
    // cotte de mailles et tabard
    let (x0, l0) = if profil { (6, 6) } else { (4, 10) };
    t.rect(x0, 12, l0, 13, mailles);
    for y in 12..25 {
        for x in x0..x0 + l0 {
            if (x + y) % 2 == 0 {
                t.point(x, y, teinte(mailles, 0.8));
            }
        }
    }
    if dos {
        t.rect(3, 12, 12, 13, cape);
        t.rect(3, 12, 12, 1, teinte(cape, 1.4));
    } else {
        let (tx, tl) = if profil { (7, 4) } else { (6, 6) };
        t.rect(tx, 13, tl, 12, tabard);
        t.rect(tx, 22, tl, 1, or);
        if face {
            // flèche dorée vers le haut : « je suis grand »
            t.rect(8, 15, 2, 1, or);
            t.rect(7, 16, 4, 1, or);
            t.rect(6, 17, 6, 1, or);
            t.rect(8, 18, 2, 3, or);
        }
    }
    t.rect(x0, 21, l0, 1, cuir); // ceinture
    // longs bras et minuscule dague
    if profil {
        let b = if pas { 1 } else { 0 };
        t.rect(8 + b, 13, 2, 7, mailles);
        t.rect(8 + b, 20, 2, 2, peau);
        t.rect(7 + b, 22, 1, 2, rgb(200, 204, 214));
    } else {
        t.rect(3, 13, 1, 7, mailles);
        t.rect(14, 13, 1, 7, mailles);
        t.rect(3, 20, 1, 3, peau);
        t.rect(14, 20, 1, 3, peau);
        if face {
            t.rect(15, 21, 1, 1, cuir);
            t.rect(16, 20, 1, 1, rgb(210, 214, 224)); // la dague, ridiculement petite
        }
    }
    // épaulières
    if !profil {
        t.rect(3, 12, 3, 2, rgb(70, 72, 86));
        t.rect(12, 12, 3, 2, rgb(70, 72, 86));
    }

    // tête
    let (hx, hy) = if profil { (8.5, 7.0) } else { (9.0, 7.0) };
    t.ellipse(hx, hy, 6.2, 6.2, peau);
    if face {
        t.rect(6, 8, 1, 2, rgb(70, 56, 44));
        t.rect(11, 8, 1, 2, rgb(70, 56, 44));
        t.point(7, 8, rgb(250, 250, 250));
        t.point(12, 8, rgb(250, 250, 250));
        t.rect(5, 6, 3, 1, teinte(cheveux, 0.8));
        t.rect(10, 5, 3, 1, teinte(cheveux, 0.8)); // sourcil haussé
        t.point(9, 10, teinte(peau, 0.85));
        t.rect(8, 11, 3, 1, rgb(160, 84, 74));
        t.point(11, 10, rgb(160, 84, 74)); // sourire en coin
        t.rect(8, 13, 2, 1, cheveux); // touffe au menton
        for (x, y) in [(5, 10), (6, 11), (12, 10), (13, 11), (7, 10)] {
            t.point(x, y, rgb(214, 150, 120));
        }
    } else if profil {
        t.rect(5, 8, 1, 2, rgb(70, 56, 44));
        t.rect(4, 6, 3, 1, teinte(cheveux, 0.8));
        t.point(2, 9, peau);
        t.point(4, 11, rgb(160, 84, 74));
        t.point(5, 13, cheveux);
        t.point(6, 10, rgb(214, 150, 120));
    }
    // boucles
    let boucles: [(f32, f32); 13] = [
        (3.0, 4.5), (4.5, 2.5), (6.5, 1.2), (9.0, 0.8), (11.5, 1.2), (13.5, 2.5), (15.0, 4.5),
        (5.5, 4.0), (8.0, 3.0), (10.5, 3.2), (12.8, 4.0), (7.0, 2.0), (11.0, 2.0),
    ];
    for (bx, by) in boucles {
        t.ellipse(bx, by, 1.9, 1.7, cheveux);
    }
    if dos {
        t.ellipse(9.0, 6.5, 6.6, 5.2, cheveux);
        for (bx, by) in [(4.0, 7.0), (7.0, 7.5), (10.0, 7.5), (13.5, 7.0), (5.5, 9.5), (9.0, 10.0), (12.5, 9.5)] {
            t.ellipse(bx, by, 1.9, 1.7, cheveux);
        }
    } else if profil {
        for (bx, by) in [(11.0, 5.5), (13.0, 7.0), (12.0, 9.0), (14.0, 4.5)] {
            t.ellipse(bx, by, 1.9, 1.7, cheveux);
        }
    } else {
        t.rect(3, 5, 1, 3, cheveux);
        t.rect(14, 5, 1, 3, cheveux);
    }
    for (bx, by) in boucles {
        t.point(bx as i32 - 1, by as i32 - 1, boucle);
    }
    // il est immense : on allonge le buste et les jambes (36 -> 42 pixels), la tête ne change pas
    let mut t = t.etirer(&[16, 19, 27, 28, 29, 30]);
    t.contour();
    t.texture()
}

/// Maëlys, la sorcière des ronces (boss de la tour de la forêt) : 22 x 36 pixels.
/// Longs cheveux bruns ondulés, cape noire doublée de bordeaux et bordée d'épines,
/// corset de cuir lacé de vert, et une orbe noire où pulse une lueur verte.
/// `image` : 0 ou 1 (le bas de la cape ondule, l'orbe pulse).
fn maelys(image: i32) -> Texture2D {
    let mut t = Toile::nouvelle(22, 36);
    let peau = rgb(236, 200, 172);
    let cheveux = rgb(56, 34, 28);
    let meche = rgb(96, 62, 46);
    let cape = rgb(26, 34, 30);
    let doublure = rgb(96, 22, 44);
    let epine = rgb(118, 168, 64);
    let cuir = rgb(34, 26, 30);
    let bottes = rgb(66, 42, 36);
    let tunique = rgb(48, 52, 46);
    let os = rgb(226, 214, 190);
    let levres = rgb(110, 36, 66);
    let lueur = if image == 0 { rgb(120, 230, 90) } else { rgb(196, 255, 150) };

    // la cape, évasée, au bas déchiqueté et bordé d'épines
    t.triangle((11.0, 13.0), (1.0, 34.0), (21.0, 34.0), cape);
    for x in 1..21 {
        if (x + image) % 3 == 0 {
            t.rect(x, 34, 1, 2, cape);
        }
    }
    t.triangle((7.0, 16.0), (3.0, 33.0), (8.0, 33.0), doublure);
    t.triangle((14.0, 16.0), (18.0, 33.0), (13.0, 33.0), doublure);
    for x in (2..20).step_by(3) {
        t.point(x, 32, epine);
        t.point(x + 1, 31, epine);
    }
    // les longs cheveux, derrière les épaules
    t.ellipse(11.0, 9.0, 7.5, 7.0, cheveux);
    t.rect(4, 9, 14, 13, cheveux);
    for (x, y) in [(4, 22), (6, 23), (15, 23), (17, 22)] {
        t.rect(x, y, 2, 1, cheveux);
    }
    // les jambes : collants sombres, hautes bottes noires à boucle d'os
    for x in [7, 12] {
        t.rect(x, 26, 3, 4, rgb(44, 34, 40));
        t.rect(x, 29, 3, 7, bottes);
        t.rect(x, 29, 3, 1, teinte(bottes, 1.4));
        t.point(x + 1, 32, os);
    }
    // la tunique sombre et le corset de cuir lacé de vert
    t.rect(7, 14, 8, 12, tunique);
    t.rect(7, 18, 8, 6, cuir);
    for y in [19, 21] {
        t.rect(10, y, 2, 1, epine);
    }
    t.rect(7, 23, 8, 1, rgb(92, 70, 52));
    t.rect(10, 23, 2, 1, os);

    // la tête
    t.ellipse(11.0, 9.0, 5.0, 5.3, peau);
    // regard mauvais : sourcils en V, yeux verts mi-clos
    for (x, y) in [(7, 7), (8, 7), (9, 8), (14, 7), (13, 7), (12, 8)] {
        t.point(x, y, cheveux);
    }
    t.rect(8, 9, 2, 1, rgb(40, 24, 30));
    t.rect(12, 9, 2, 1, rgb(40, 24, 30));
    t.point(9, 9, epine);
    t.point(12, 9, epine);
    // lèvres sombres, sourire en coin
    t.rect(10, 12, 2, 1, levres);
    t.point(12, 11, levres);
    // la frange séparée au milieu, et les mèches qui tombent sur les épaules
    t.ellipse(11.0, 4.5, 6.0, 2.6, cheveux);
    t.point(10, 3, teinte(cheveux, 1.5));
    t.rect(5, 6, 2, 12, cheveux);
    t.rect(15, 6, 2, 12, cheveux);
    for (x, y) in [(7, 3), (13, 3), (5, 9), (16, 11), (6, 14), (15, 16)] {
        t.point(x, y, meche);
    }
    // le col sombre et la broche verte qui ferme la cape
    t.rect(8, 14, 6, 1, cape);
    t.rect(10, 14, 2, 1, lueur);

    // le bras levé, qui brandit l'orbe
    t.rect(5, 15, 2, 2, tunique);
    t.rect(4, 12, 2, 5, tunique);
    t.rect(4, 11, 2, 2, peau);
    t.ellipse(4.5, 8.5, 2.7, 2.7, rgb(22, 18, 26));
    t.ellipse(4.5, 7.6, 2.4, 1.6, rgb(64, 28, 78));
    t.rect(2, 8, 5, 1, lueur);
    t.point(4, 8, os);
    // l'autre bras, le long du corps, enlacé par une ronce
    t.rect(15, 15, 2, 7, tunique);
    t.rect(15, 22, 2, 2, cuir);
    for (x, y) in [(15, 16), (16, 18), (15, 20)] {
        t.point(x, y, epine);
    }
    t.contour();
    t.texture()
}

/// Pimprenelle, la reine du givre (boss de la tour de la montagne) : 22 x 36 pixels.
/// Chignon blond, boucles d'oreilles dorées, couronne d'éclats de glace, robe bleu nuit
/// bordée de givre, cape noire doublée de blanc, et une orbe de glace.
/// `image` : 0 ou 1 (les flocons de la cape scintillent, l'orbe pulse).
fn pimprenelle(image: i32) -> Texture2D {
    let mut t = Toile::nouvelle(22, 36);
    let peau = rgb(240, 206, 178);
    let blond = rgb(196, 152, 92);
    let clair = rgb(236, 204, 146);
    let robe = rgb(34, 36, 66);
    let givre = rgb(150, 210, 240);
    let blanc = rgb(228, 238, 246);
    let cape = rgb(22, 24, 38);
    let or = rgb(214, 176, 82);
    let sombre = rgb(30, 30, 50);
    let lueur = if image == 0 { rgb(110, 200, 255) } else { rgb(210, 244, 255) };

    // la cape noire, doublée de blanc givré, semée de flocons
    t.triangle((11.0, 15.0), (0.0, 35.0), (22.0, 35.0), cape);
    t.triangle((7.0, 18.0), (3.0, 34.0), (8.0, 34.0), blanc);
    t.triangle((14.0, 18.0), (18.0, 34.0), (13.0, 34.0), blanc);
    let flocons: [(i32, i32); 4] = if image == 0 { [(5, 31), (16, 29), (6, 26), (17, 33)] } else { [(6, 32), (15, 30), (5, 28), (16, 26)] };
    for (x, y) in flocons {
        t.point(x, y, givre);
    }
    // les jambes : collants sombres, bottes bleu nuit à revers de fourrure
    for x in [7, 12] {
        t.rect(x, 27, 3, 3, rgb(30, 28, 40));
        t.rect(x, 30, 3, 6, rgb(40, 44, 70));
        t.rect(x, 30, 3, 1, blanc);
    }
    // la robe bleu nuit, bordée de givre, et la ceinture à boucle d'or
    t.rect(7, 16, 8, 12, robe);
    t.rect(10, 17, 2, 10, teinte(robe, 1.35));
    t.rect(9, 17, 1, 10, givre);
    t.rect(12, 17, 1, 10, givre);
    t.rect(7, 27, 8, 1, givre);
    t.rect(7, 22, 8, 1, rgb(60, 52, 64));
    t.rect(10, 22, 2, 1, or);
    // le haut col pointu, derrière la nuque
    t.triangle((6.0, 16.0), (9.0, 16.0), (6.0, 11.0), cape);
    t.triangle((16.0, 16.0), (13.0, 16.0), (16.0, 11.0), cape);
    t.point(6, 12, givre);
    t.point(15, 12, givre);

    // la tête
    t.ellipse(11.0, 11.0, 5.0, 5.3, peau);
    // les cheveux tirés en arrière et le chignon
    t.ellipse(11.0, 7.5, 5.8, 3.0, blond);
    t.ellipse(11.0, 3.0, 3.6, 2.8, blond);
    for (x, y) in [(10, 1), (12, 2), (9, 3), (8, 6), (10, 5), (13, 6), (14, 7)] {
        t.point(x, y, clair);
    }
    // deux boucles qui encadrent le visage, et les boucles d'oreilles
    t.rect(5, 8, 1, 5, blond);
    t.rect(16, 8, 1, 5, blond);
    t.point(5, 14, or);
    t.point(16, 14, or);
    // la couronne d'éclats de glace
    t.triangle((7.5, 6.0), (10.0, 6.0), (8.75, 3.0), givre);
    t.triangle((9.5, 6.0), (12.5, 6.0), (11.0, 1.5), givre);
    t.triangle((12.0, 6.0), (14.5, 6.0), (13.25, 3.0), givre);
    t.point(11, 2, blanc);
    // un regard glacial : yeux bleu pâle, trait d'eye-liner relevé
    t.rect(8, 11, 2, 1, sombre);
    t.rect(12, 11, 2, 1, sombre);
    t.point(9, 11, givre);
    t.point(12, 11, givre);
    t.point(7, 10, sombre);
    t.point(14, 10, sombre);
    // lèvres violet sombre
    t.rect(10, 14, 2, 1, rgb(84, 40, 96));
    // le col bordé de givre
    t.rect(8, 16, 6, 1, givre);

    // le bras levé, qui brandit l'orbe de glace
    t.rect(5, 17, 2, 2, robe);
    t.rect(4, 14, 2, 5, robe);
    t.rect(4, 13, 2, 2, peau);
    t.ellipse(4.5, 10.5, 2.7, 2.7, rgb(20, 22, 34));
    t.ellipse(4.5, 9.6, 2.4, 1.6, rgb(44, 64, 110));
    t.rect(2, 10, 5, 1, lueur);
    t.point(4, 10, blanc);
    // l'autre bras, le long du corps, ganté de bleu nuit
    t.rect(15, 17, 2, 7, robe);
    t.rect(15, 24, 2, 2, rgb(40, 44, 70));
    t.contour();
    t.texture()
}

/// Tour de boss (donjon) : 48 x 100 pixels, soit 3 cases de large.
/// Tour ronde en pierre sombre, meurtrières rougeoyantes, créneaux, toit conique d'ardoise,
/// porte cloutée, et une bannière aux couleurs du boss qui l'habite.
fn donjon(banniere: Color) -> Texture2D {
    let mut t = Toile::nouvelle(48, 100);
    let pierre = rgb(96, 90, 98);
    let joint = rgb(66, 62, 72);
    // socle évasé
    t.rect(4, 88, 40, 12, teinte(pierre, 0.9));
    // fût de la tour, avec des pierres décalées et un dégradé (lumière à gauche)
    t.rect(7, 30, 34, 60, pierre);
    for y in (30..90).step_by(4) {
        t.rect(7, y, 34, 1, joint);
        let d = if (y / 4) % 2 == 0 { 0 } else { 3 };
        for x in (7 + d..41).step_by(6) {
            t.rect(x, y, 1, 4, joint);
        }
    }
    t.rect(7, 30, 4, 60, teinte(pierre, 1.2));
    t.rect(36, 30, 5, 60, teinte(pierre, 0.75));
    t.rect(4, 88, 40, 1, joint);
    // chemin de ronde crénelé
    t.rect(4, 24, 40, 7, teinte(pierre, 1.05));
    for x in (4..44).step_by(6) {
        t.rect(x, 20, 4, 4, teinte(pierre, 1.05));
    }
    t.rect(4, 30, 40, 1, joint);
    // toit conique d'ardoise et bannière
    t.triangle((24.0, 0.0), (5.0, 21.0), (43.0, 21.0), rgb(54, 58, 82));
    t.triangle((24.0, 0.0), (5.0, 21.0), (20.0, 21.0), rgb(72, 78, 106));
    t.rect(24, 0, 1, 2, rgb(40, 40, 46));
    t.rect(25, 0, 7, 4, banniere);
    t.point(31, 4, banniere);
    // meurtrières qui rougeoient
    for (x, y) in [(14, 38), (31, 38), (22, 52), (14, 64), (31, 64)] {
        t.rect(x, y, 2, 6, rgb(30, 24, 30));
        t.rect(x, y + 1, 2, 4, rgb(255, 110, 50));
    }
    // bannière accrochée au-dessus de la porte
    t.rect(19, 70, 10, 9, banniere);
    t.triangle((19.0, 79.0), (29.0, 79.0), (24.0, 83.0), banniere);
    t.ellipse(24.0, 74.0, 2.0, 1.8, rgb(236, 228, 210));
    // porte cloutée en arc
    t.rect(18, 84, 12, 16, rgb(40, 30, 28));
    t.rect(19, 85, 10, 15, rgb(98, 62, 38));
    t.rect(20, 83, 8, 2, rgb(40, 30, 28));
    for y in [88, 93, 98] {
        t.rect(19, y, 10, 1, rgb(60, 60, 70));
    }
    t.point(27, 92, rgb(230, 190, 80));
    t.contour();
    t.texture()
}

/// La tour de Dimitri, en forme de cigarette électronique : 32 x 88 pixels (2 cases de large).
/// De haut en bas : l'embout, le réservoir de liquide, le bouton qui s'allume,
/// l'écran de batterie, les fenêtres, et la porte au pied.
fn tour_dimitri(allume: bool) -> Texture2D {
    let mut t = Toile::nouvelle(32, 88);
    let metal = rgb(64, 60, 78);
    let violet = rgb(120, 48, 150);
    let rouge = rgb(176, 36, 56);

    // le corps (la batterie) : métal sombre, une bande violette et une bande rouge
    t.rect(4, 32, 24, 52, metal);
    t.rect(4, 32, 24, 2, teinte(metal, 1.3));
    t.rect(4, 58, 24, 3, violet);
    t.rect(4, 61, 24, 1, rouge);
    t.rect(6, 34, 2, 48, teinte(metal, 1.45)); // reflet du métal
    t.rect(25, 34, 2, 48, teinte(metal, 0.7));
    // le socle
    t.rect(2, 82, 28, 6, teinte(metal, 0.75));
    t.rect(2, 82, 28, 1, teinte(metal, 1.1));

    // le bouton de tir, qui s'allume
    let lueur = if allume { rgb(255, 90, 200) } else { rgb(140, 50, 120) };
    t.ellipse(16.0, 38.5, 4.0, 2.5, lueur);
    t.point(15, 37, if allume { rgb(255, 220, 245) } else { teinte(lueur, 1.2) });

    // l'écran : la batterie en vert
    t.rect(10, 44, 12, 8, rgb(24, 24, 32));
    for k in 0..3 {
        t.rect(12 + k * 3, 46, 2, 4, rgb(90, 220, 120));
    }
    t.rect(21, 46, 1, 4, rgb(90, 90, 110));

    // les fenêtres éclairées
    let y = 64;
    t.rect(8, y, 4, 5, rgb(40, 30, 40));
    t.rect(20, y, 4, 5, rgb(40, 30, 40));
    t.rect(9, y + 1, 2, 3, rgb(255, 214, 110));
    t.rect(21, y + 1, 2, 3, rgb(255, 214, 110));

    // la porte en arc, large (on peut entrer !), à deux battants et poignées dorées
    t.rect(8, 71, 16, 13, rgb(36, 26, 34));
    t.ellipse(16.0, 71.5, 8.0, 3.5, rgb(36, 26, 34));
    t.rect(9, 72, 14, 12, rouge);
    t.ellipse(16.0, 72.5, 6.8, 2.5, rouge);
    t.rect(16, 71, 1, 13, rgb(36, 26, 34));
    t.rect(9, 72, 1, 12, teinte(rouge, 1.3));
    t.rect(17, 72, 1, 12, teinte(rouge, 1.2));
    t.point(14, 78, rgb(250, 210, 90));
    t.point(18, 78, rgb(250, 210, 90));
    // un néon « ouvert » violet au-dessus de la porte
    t.rect(11, 66, 10, 2, rgb(230, 120, 255));

    // le réservoir en verre, à moitié plein de liquide violet, avec des bulles
    t.rect(6, 14, 20, 2, teinte(metal, 1.2)); // bague du haut
    t.rect(6, 30, 20, 2, teinte(metal, 1.2)); // bague du bas
    t.rect(7, 16, 18, 14, rgb(206, 220, 236));
    t.rect(7, 21, 18, 9, rgb(168, 70, 190));
    t.rect(7, 21, 18, 1, rgb(220, 140, 236));
    for (x, y) in [(10, 26), (14, 23), (19, 27), (22, 24)] {
        t.point(x, y, rgb(240, 210, 250));
    }
    t.rect(9, 16, 1, 13, rgb(250, 252, 255)); // reflet sur le verre

    // l'embout, arrondi en haut
    t.rect(11, 4, 10, 10, rgb(34, 30, 40));
    t.ellipse(16.0, 4.0, 5.0, 3.0, rgb(34, 30, 40));
    t.rect(13, 3, 2, 9, rgb(90, 84, 104));
    t.rect(15, 0, 2, 2, rgb(20, 18, 24)); // le trou

    t.contour();
    t.texture()
}

// ------------------------------------------------------------------ maisons toutes faites

/// De combien de pixels le toit d'une maison dépasse au-dessus de sa forme.
pub const MAISON_AU_DESSUS: i32 = 6;

/// Peint une maison entière d'un modèle, dans un style, d'un seul bloc (comme dans Pokémon).
/// L'image fait la taille de la forme (16 pixels par case) plus 1 pixel de débord de chaque
/// côté et `MAISON_AU_DESSUS` pixels de toit au-dessus.
fn maison(modele: Modele, style: usize) -> Texture2D {
    let (largeur, hauteur) = modele.taille();
    let mut t = Toile::nouvelle(largeur * 16 + 2, hauteur * 16 + MAISON_AU_DESSUS);
    let (toit, mur, volet, porte) = match style {
        0 => (rgb(206, 104, 70), rgb(238, 228, 206), rgb(74, 134, 94), rgb(150, 62, 52)),
        1 => (rgb(84, 94, 124), rgb(234, 224, 204), rgb(62, 96, 158), rgb(172, 52, 52)),
        _ => (rgb(108, 70, 50), rgb(178, 122, 76), rgb(128, 44, 44), rgb(92, 60, 40)),
    };
    let chalet = style == 2;
    // façade : un étage, ou deux pour les grandes maisons
    let facade = match modele {
        Modele::Haute | Modele::Manoir => 28,
        Modele::Grande => 26,
        _ => 14,
    };
    let bas = MAISON_AU_DESSUS + hauteur * 16; // le bas de la toile
    let (colonne_porte, _) = modele.porte();

    match modele {
        Modele::EnL => {
            // le corps (3 rangées) puis l'aile de droite, qui avance d'une rangée
            bloc(&mut t, 1, 6 * 16, bas - 16, facade, toit, mur, chalet);
            fenetres(&mut t, 1, &[0, 2, 3], bas - 16 - 12, volet, true);
            porte_de_maison(&mut t, 1 + colonne_porte * 16 + 3, bas - 16, porte);
            bloc(&mut t, 1 + 4 * 16, 2 * 16, bas, facade, teinte(toit, 0.96), mur, chalet);
            t.rect(1 + 4 * 16 - 1, 0, 1, bas - facade, teinte(toit, 0.6)); // l'arête entre les deux toits
            fenetres(&mut t, 1 + 4 * 16, &[0, 1], bas - 12, volet, true);
        }
        _ => {
            bloc(&mut t, 1, largeur * 16, bas, facade, toit, mur, chalet);
            let mut colonnes = Vec::new();
            for c in 0..largeur {
                if c != colonne_porte && !(modele == Modele::Grange && c == colonne_porte + 1) {
                    colonnes.push(c);
                }
            }
            match modele {
                Modele::Remise => {}
                Modele::Grange => {
                    // la grande porte de grange, à deux battants en croix
                    let x = 1 + colonne_porte * 16 + 2;
                    t.rect(x - 1, bas - 14, 30, 14, rgb(50, 34, 28));
                    t.rect(x, bas - 13, 28, 13, rgb(150, 50, 40));
                    t.rect(x + 14, bas - 13, 1, 13, rgb(50, 34, 28));
                    for k in 0..2 {
                        let x0 = x + k * 14;
                        t.ligne(x0, bas - 13, x0 + 13, bas - 1, rgb(236, 220, 196));
                        t.ligne(x0 + 13, bas - 13, x0, bas - 1, rgb(236, 220, 196));
                    }
                }
                _ => fenetres(&mut t, 1, &colonnes, bas - 12, volet, true),
            }
            if facade > 14 {
                // l'étage : une fenêtre par colonne
                let toutes: Vec<i32> = (0..largeur).collect();
                fenetres(&mut t, 1, &toutes, bas - facade + 3, volet, false);
            }
            if modele != Modele::Grange {
                porte_de_maison(&mut t, 1 + colonne_porte * 16 + 3, bas, porte);
            }
        }
    }
    // une cheminée sur le toit des maisons habitées
    if !matches!(modele, Modele::Remise | Modele::Grange | Modele::Cabane) {
        let x = 1 + (largeur - 2) * 16 + 5;
        t.rect(x, 1, 5, 7, rgb(150, 72, 56));
        t.rect(x, 4, 5, 1, rgb(110, 52, 42));
        t.rect(x - 1, 0, 7, 2, rgb(70, 60, 60));
    }
    t.contour();
    t.texture()
}

/// Un bloc de maison : le toit en tuiles (vu un peu de face, comme dans Pokémon) au-dessus
/// d'une façade de `facade` pixels de haut, entre x et x + largeur, avec le bas en `bas`.
fn bloc(t: &mut Toile, x: i32, largeur: i32, bas: i32, facade: i32, toit: Color, mur: Color, chalet: bool) {
    let bas_du_toit = bas - facade;
    // le toit : versant arrière (plus sombre) puis versant avant, en rangées de tuiles
    let faitage = bas_du_toit / 3;
    t.rect(x - 1, 0, largeur + 2, bas_du_toit, toit);
    t.rect(x - 1, 0, largeur + 2, faitage, teinte(toit, 0.86));
    t.rect(x - 1, faitage, largeur + 2, 1, teinte(toit, 1.3));
    let mut rangee = 0;
    let mut y = faitage + 4;
    while y < bas_du_toit - 1 {
        t.rect(x - 1, y, largeur + 2, 1, teinte(toit, 0.78));
        // les joints entre les tuiles, décalés d'une rangée à l'autre
        let mut xx = x + if rangee % 2 == 0 { 2 } else { 5 };
        while xx < x + largeur {
            t.point(xx, y - 1, teinte(toit, 0.84));
            t.point(xx, y - 2, teinte(toit, 0.84));
            xx += 6;
        }
        t.rect(x - 1, y + 1, largeur + 2, 1, teinte(toit, 1.08));
        y += 4;
        rangee += 1;
    }
    t.rect(x - 1, 0, 1, bas_du_toit, teinte(toit, 0.7));
    t.rect(x + largeur, 0, 1, bas_du_toit, teinte(toit, 0.65));
    t.rect(x - 1, bas_du_toit - 2, largeur + 2, 2, teinte(toit, 0.58)); // la gouttière
    if chalet {
        // de la neige sur le toit, qui coule un peu sur le bord
        t.rect(x - 1, 0, largeur + 2, faitage + 1, rgb(242, 246, 255));
        for xx in (x..x + largeur).step_by(3) {
            if bruit(xx, bas, 41) < 0.6 {
                t.rect(xx, faitage + 1, 2, 1 + (bruit(xx, bas, 42) * 3.0) as i32, rgb(242, 246, 255));
            }
        }
    }
    // la façade
    t.rect(x, bas_du_toit, largeur, facade, mur);
    t.rect(x, bas_du_toit, largeur, 2, teinte(mur, 0.72)); // l'ombre sous le toit
    if chalet {
        let mut yy = bas_du_toit + 4;
        while yy < bas - 1 {
            t.rect(x, yy, largeur, 1, teinte(mur, 0.82)); // les planches
            yy += 3;
        }
    }
    t.rect(x, bas - 1, largeur, 1, teinte(mur, 0.7)); // le soubassement
}

/// Une fenêtre à volets dans chaque colonne demandée (`haut` : le haut des fenêtres).
fn fenetres(t: &mut Toile, x: i32, colonnes: &[i32], haut: i32, volet: Color, jardinieres: bool) {
    let cadre = rgb(92, 72, 62);
    for &c in colonnes {
        let fx = x + c * 16 + 4;
        t.rect(fx, haut, 8, 8, cadre);
        t.rect(fx + 1, haut + 1, 6, 6, rgb(156, 206, 236));
        t.rect(fx + 1, haut + 1, 3, 2, rgb(214, 238, 250));
        t.rect(fx + 4, haut + 1, 1, 6, cadre);
        t.rect(fx + 1, haut + 4, 6, 1, cadre);
        t.rect(fx - 2, haut, 2, 8, volet);
        t.rect(fx + 8, haut, 2, 8, volet);
        if jardinieres && bruit(fx, haut, 23) < 0.5 {
            t.rect(fx - 1, haut + 8, 10, 2, rgb(150, 92, 52));
            for k in 0..4 {
                let fleur = if k % 2 == 0 { rgb(236, 70, 80) } else { rgb(250, 214, 80) };
                t.point(fx + k * 2 + 1, haut + 7, fleur);
            }
        }
    }
}

/// Une porte large (10 pixels, presque toute la case), avec une marche devant.
fn porte_de_maison(t: &mut Toile, x: i32, bas: i32, couleur: Color) {
    let haut = bas - 13;
    t.rect(x - 1, haut, 12, 13, rgb(52, 36, 30));
    t.ellipse(x as f32 + 5.0, haut as f32 + 1.0, 6.0, 2.5, rgb(52, 36, 30));
    t.rect(x, haut + 1, 10, 11, couleur);
    t.ellipse(x as f32 + 5.0, haut as f32 + 1.5, 4.8, 1.6, couleur);
    t.rect(x, haut + 1, 1, 11, teinte(couleur, 1.3));
    t.rect(x + 2, haut + 3, 6, 3, teinte(couleur, 0.82)); // panneaux
    t.rect(x + 2, haut + 7, 6, 3, teinte(couleur, 0.82));
    t.point(x + 8, haut + 6, rgb(250, 210, 90)); // poignée
    t.rect(x - 1, bas - 1, 12, 1, rgb(176, 170, 162)); // la marche
}

// ------------------------------------------------------------------ chez Dimitri

/// Les images de l'intérieur de la tour de Dimitri.
pub struct Interieur {
    pub parquet: [Texture2D; 2],
    /// le mur du fond (2 cases de haut), papier peint violet et bandeau lumineux
    pub mur_fond: Texture2D,
    pub posters: [Texture2D; 3],
    pub paillasson: Texture2D,
    pub bureau: Texture2D,
    pub chaise: Texture2D,
    pub frigo: Texture2D,
    pub tele: Texture2D,
    pub canape: Texture2D,
    pub canettes: Texture2D,
    pub vapoteuses: Texture2D,
    pub pouf: Texture2D,
}

fn interieur() -> Interieur {
    Interieur {
        parquet: [parquet(1), parquet(2)],
        mur_fond: mur_fond(),
        posters: [poster_crabe(), poster_alien(), poster_manette()],
        paillasson: paillasson(),
        bureau: bureau(),
        chaise: chaise_gamer(),
        frigo: frigo(),
        tele: tele(),
        canape: canape(),
        canettes: canettes(),
        vapoteuses: vapoteuses(),
        pouf: pouf(),
    }
}

/// Une petite canette de boisson énergisante (3 x 5) : noire, griffures vert fluo.
fn canette(t: &mut Toile, x: i32, y: i32) {
    let fluo = rgb(130, 255, 50);
    t.rect(x, y, 3, 5, rgb(20, 22, 24));
    t.rect(x, y, 3, 1, rgb(200, 206, 210));
    t.rect(x, y + 1, 1, 3, fluo);
    t.rect(x + 2, y + 1, 1, 3, fluo);
    t.point(x + 1, y + 2, fluo);
}

/// Une grande canette de boisson énergisante (5 x 9), bien visible : noire,
/// trois griffures vert fluo, couvercle argenté et reflet.
fn grande_canette(t: &mut Toile, x: i32, y: i32) {
    let fluo = rgb(130, 255, 50);
    t.rect(x, y + 1, 5, 8, rgb(18, 20, 22));
    t.rect(x + 1, y, 3, 1, rgb(214, 218, 224));
    t.rect(x, y + 1, 5, 1, rgb(170, 176, 182));
    for k in 0..3 {
        let gx = x + 1 + k;
        t.rect(gx, y + 3 + (k % 2), 1, 4, fluo); // les griffures
    }
    t.point(x + 4, y + 2, rgb(250, 250, 250)); // reflet
    t.rect(x, y + 8, 5, 1, rgb(130, 255, 50)); // la bande fluo du bas
}

fn parquet(graine: i32) -> Texture2D {
    let mut t = Toile::nouvelle(16, 16);
    for rangee in 0..4 {
        let y = rangee * 4;
        let base = teinte(rgb(150, 98, 62), 0.92 + bruit(rangee, graine, 3) * 0.16);
        t.rect(0, y, 16, 4, base);
        t.rect(0, y + 3, 16, 1, teinte(base, 0.72));
        let joint = ((bruit(rangee, graine, 5) * 12.0) as i32 + 2) % 16;
        t.rect(joint, y, 1, 3, teinte(base, 0.72));
        t.point((joint + 5) % 16, y + 1, teinte(base, 1.12));
    }
    t.texture()
}

fn mur_fond() -> Texture2D {
    let mut t = Toile::nouvelle(16, 32);
    let violet = rgb(62, 46, 92);
    t.rect(0, 0, 16, 32, violet);
    for y in (4..28).step_by(6) {
        for x in (2..16).step_by(6) {
            t.point(x + (y / 6) % 2 * 3, y, teinte(violet, 1.25)); // motif du papier peint
        }
    }
    t.rect(0, 0, 16, 2, rgb(34, 26, 48));
    t.rect(0, 2, 16, 1, rgb(255, 80, 210)); // le bandeau de LED
    t.rect(0, 27, 16, 3, rgb(44, 32, 58)); // la plinthe
    t.rect(0, 30, 16, 2, rgb(30, 22, 40));
    t.texture()
}

/// Poster : le crabe orange de Rust (pour réviser en dormant).
fn poster_crabe() -> Texture2D {
    let mut t = Toile::nouvelle(14, 12);
    t.rect(0, 0, 14, 12, rgb(30, 34, 44));
    let orange = rgb(247, 76, 0);
    t.ellipse(7.0, 7.0, 4.0, 2.5, orange);
    t.rect(1, 4, 2, 2, orange);
    t.rect(11, 4, 2, 2, orange);
    t.point(5, 5, rgb(250, 250, 250));
    t.point(8, 5, rgb(250, 250, 250));
    for x in [3, 5, 9, 11] {
        t.point(x, 10, orange);
    }
    t.rect(0, 0, 14, 1, rgb(250, 250, 250));
    t.contour();
    t.texture()
}

/// Poster : un envahisseur de l'espace en pixels.
fn poster_alien() -> Texture2D {
    let mut t = Toile::nouvelle(12, 14);
    t.rect(0, 0, 12, 14, rgb(16, 16, 30));
    let vert = rgb(90, 250, 120);
    for (y, ligne) in ["..#....#..", "...#..#...", "..######..", ".##.##.##.", "##########", "#.######.#", "#.#....#.#", "...##.##.."].iter().enumerate() {
        for (x, c) in ligne.chars().enumerate() {
            if c == '#' {
                t.point(x as i32 + 1, y as i32 + 3, vert);
            }
        }
    }
    t.contour();
    t.texture()
}

/// Poster : une manette géante.
fn poster_manette() -> Texture2D {
    let mut t = Toile::nouvelle(14, 10);
    t.rect(0, 0, 14, 10, rgb(240, 200, 60));
    t.ellipse(7.0, 5.5, 5.5, 2.5, rgb(40, 40, 50));
    t.rect(3, 5, 3, 1, rgb(220, 220, 220));
    t.rect(4, 4, 1, 3, rgb(220, 220, 220));
    t.point(9, 4, rgb(230, 60, 60));
    t.point(10, 5, rgb(60, 120, 230));
    t.contour();
    t.texture()
}

fn paillasson() -> Texture2D {
    let mut t = Toile::nouvelle(32, 12);
    t.rect(1, 1, 30, 10, rgb(150, 44, 52));
    t.rect(3, 3, 26, 6, rgb(176, 64, 70));
    for x in (5..27).step_by(4) {
        t.rect(x, 5, 2, 2, rgb(236, 200, 120));
    }
    t.contour();
    t.texture()
}

/// Le bureau de jeu (3 cases) : deux écrans, un clavier lumineux, l'ordinateur à droite.
fn bureau() -> Texture2D {
    let mut t = Toile::nouvelle(48, 30);
    let noir = rgb(30, 28, 36);
    // le plateau et les pieds
    t.rect(1, 18, 46, 4, rgb(48, 44, 56));
    t.rect(1, 18, 46, 1, rgb(80, 76, 92));
    t.rect(3, 22, 2, 8, noir);
    t.rect(35, 22, 2, 8, noir);
    // les deux écrans (le contenu est animé par l'affichage)
    for x in [4, 19] {
        t.rect(x, 2, 14, 11, noir);
        t.rect(x + 1, 3, 12, 9, rgb(30, 60, 120));
        t.rect(x + 6, 13, 2, 4, noir);
        t.rect(x + 4, 17, 6, 1, noir);
    }
    // le clavier arc-en-ciel et la souris
    let couleurs = [rgb(255, 60, 60), rgb(255, 170, 40), rgb(250, 240, 60), rgb(80, 230, 90), rgb(60, 160, 255), rgb(180, 80, 255)];
    for (k, c) in couleurs.iter().enumerate() {
        t.rect(8 + k as i32 * 3, 16, 3, 2, *c);
    }
    t.rect(29, 16, 3, 2, rgb(200, 200, 210));
    t.rect(29, 16, 3, 1, rgb(60, 160, 255));
    // une canette posée sur le bureau
    canette(&mut t, 34, 12);
    // l'ordinateur : une tour vitrée avec des ventilateurs lumineux
    t.rect(38, 4, 9, 18, noir);
    t.rect(39, 5, 7, 16, rgb(22, 20, 30));
    for (y, c) in [(8, rgb(255, 60, 200)), (13, rgb(60, 220, 255)), (18, rgb(120, 255, 90))] {
        t.ellipse(42.5, y as f32, 2.6, 2.0, c);
        t.point(42, y, rgb(20, 20, 30));
    }
    t.contour();
    t.texture()
}

/// La chaise gamer, vue de dos (le héros la voit depuis le milieu de la pièce).
fn chaise_gamer() -> Texture2D {
    let mut t = Toile::nouvelle(16, 24);
    let noir = rgb(36, 34, 42);
    let rouge = rgb(210, 40, 50);
    t.rect(3, 1, 10, 14, noir);
    t.rect(4, 0, 8, 1, noir);
    t.rect(4, 2, 2, 12, rouge);
    t.rect(10, 2, 2, 12, rouge);
    t.rect(6, 3, 4, 2, rgb(60, 58, 70)); // l'appui-tête
    t.rect(2, 13, 12, 4, noir);
    t.rect(7, 17, 2, 4, rgb(90, 90, 100));
    t.rect(3, 21, 10, 1, rgb(90, 90, 100));
    t.point(3, 22, noir);
    t.point(12, 22, noir);
    t.point(8, 22, noir);
    t.contour();
    t.texture()
}

/// Le frigo vitré, plein de canettes de boisson énergisante.
fn frigo() -> Texture2D {
    let mut t = Toile::nouvelle(16, 30);
    t.rect(1, 0, 14, 30, rgb(206, 210, 220));
    t.rect(2, 1, 12, 26, rgb(40, 44, 60));
    t.rect(3, 2, 10, 24, rgb(170, 255, 170)); // la lumière du frigo
    for y in [2, 11] {
        for x in [3, 8] {
            grande_canette(&mut t, x, y);
        }
        t.rect(3, y + 9, 10, 1, rgb(190, 196, 206)); // l'étagère
    }
    t.rect(12, 8, 1, 8, rgb(240, 240, 250)); // la poignée
    t.rect(1, 27, 14, 3, rgb(150, 154, 166));
    t.contour();
    t.texture()
}

/// La télé sur son meuble, la console et une manette.
fn tele() -> Texture2D {
    let mut t = Toile::nouvelle(32, 26);
    let noir = rgb(26, 24, 32);
    t.rect(2, 0, 28, 16, noir);
    t.rect(3, 1, 26, 14, rgb(40, 90, 170)); // l'écran (animé par l'affichage)
    t.rect(1, 17, 30, 9, rgb(84, 60, 48)); // le meuble
    t.rect(1, 17, 30, 1, rgb(120, 90, 70));
    t.rect(4, 19, 10, 4, rgb(230, 230, 236)); // la console
    t.rect(4, 21, 10, 1, rgb(60, 180, 255));
    t.rect(18, 20, 8, 3, noir); // la manette
    t.point(19, 21, rgb(200, 200, 200));
    t.point(24, 21, rgb(230, 60, 60));
    t.contour();
    t.texture()
}

/// Le canapé (3 cases), avec un coussin et une manette oubliée.
fn canape() -> Texture2D {
    let mut t = Toile::nouvelle(48, 22);
    let tissu = rgb(96, 84, 140);
    t.rect(1, 2, 46, 10, teinte(tissu, 0.85)); // le dossier
    t.rect(1, 10, 46, 9, tissu); // l'assise
    for x in [16, 32] {
        t.rect(x, 10, 1, 8, teinte(tissu, 0.7));
    }
    t.rect(0, 6, 4, 14, teinte(tissu, 0.75)); // les accoudoirs
    t.rect(44, 6, 4, 14, teinte(tissu, 0.75));
    t.rect(6, 6, 8, 6, rgb(250, 200, 60)); // un coussin
    t.rect(34, 12, 7, 3, rgb(40, 40, 50)); // une manette oubliée
    t.point(35, 13, rgb(200, 200, 200));
    t.point(39, 13, rgb(230, 60, 60));
    t.rect(2, 19, 2, 3, rgb(40, 30, 30));
    t.rect(44, 19, 2, 3, rgb(40, 30, 30));
    t.contour();
    t.texture()
}

/// Une pyramide de grandes canettes de boisson énergisante (3, 2, 1).
fn canettes() -> Texture2D {
    let mut t = Toile::nouvelle(20, 30);
    for (rangee, nombre) in [(0, 3), (1, 2), (2, 1)] {
        for k in 0..nombre {
            let x = 1 + rangee * 3 + k * 6;
            grande_canette(&mut t, x, 20 - rangee * 9);
        }
    }
    t.contour();
    t.texture()
}

/// Une table basse couverte de cigarettes électroniques de toutes les couleurs.
fn vapoteuses() -> Texture2D {
    let mut t = Toile::nouvelle(16, 16);
    t.rect(1, 8, 14, 3, rgb(70, 50, 40));
    t.rect(1, 8, 14, 1, rgb(110, 80, 60));
    t.rect(2, 11, 2, 5, rgb(50, 36, 30));
    t.rect(12, 11, 2, 5, rgb(50, 36, 30));
    for (x, c) in [(3, rgb(170, 70, 200)), (6, rgb(60, 200, 220)), (9, rgb(240, 90, 150)), (12, rgb(120, 230, 90))] {
        t.rect(x, 2, 2, 6, c);
        t.rect(x, 1, 2, 1, rgb(30, 28, 36));
        t.point(x, 3, rgb(250, 250, 250));
    }
    t.contour();
    t.texture()
}

fn pouf() -> Texture2D {
    let mut t = Toile::nouvelle(16, 14);
    t.ellipse(8.0, 8.0, 7.0, 5.5, rgb(60, 150, 220));
    t.ellipse(7.0, 6.5, 4.0, 2.5, rgb(110, 190, 240));
    t.contour();
    t.texture()
}
