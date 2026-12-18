use std::array::from_fn;

use macroquad::color::Color;
use macroquad::math::Rect;
use macroquad::texture::{FilterMode, Image, Texture2D};

use crate::monde::carte::{Modele, MODELES};

pub const PIX: i32 = 16;
pub const MAISON_AU_DESSUS: i32 = 6;

/// Couleur opaque à partir de trois valeurs entre 0 et 255.
pub fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgba(r, g, b, 255)
}

/// Nombre pseudo-aléatoire entre 0 et 1, toujours le même pour (x, y, graine).
pub fn bruit(x: i32, y: i32, graine: i32) -> f32 {
    let mut n = (x.wrapping_mul(374761393)) ^ (y.wrapping_mul(668265263)) ^ (graine.wrapping_mul(1442695041));
    n = (n ^ (n >> 13)).wrapping_mul(1274126177);
    n = n ^ (n >> 16);
    (n & 0xffff) as f32 / 65535.0
}

pub struct Bords {
    pub cotes: [Texture2D; 4],
}

pub struct StyleBatiment {
    pub toit: [Texture2D; 4],
    pub mur: Texture2D,
    pub fenetre: Texture2D,
    pub fenetre_fleurs: Texture2D,
    pub portes: [Texture2D; 3],
}

pub struct Perso {
    pub images: [[Texture2D; 4]; 3],
}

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
    pub bord_tapis: Bords,
    pub tapis: Texture2D,
    pub sortie: Texture2D,
    pub planches: Texture2D,
    pub ponton: Texture2D,
    pub arbre: [Texture2D; 3],
    pub sapin: Texture2D,
    pub cypres: Texture2D,
    pub palmier: Texture2D,
    pub cactus: Texture2D,
    pub rocher: Texture2D,
    pub poteau: Texture2D,
    pub cloture_droite: Texture2D,
    pub cloture_bas: Texture2D,
    pub trone: Texture2D,
    pub torche: Texture2D,
    pub puits: Texture2D,
    pub tente: Texture2D,
    pub ruine: Texture2D,
    pub phare: Texture2D,
    pub lampadaire: Texture2D,
    pub cheminee: Texture2D,
    pub batiments: [StyleBatiment; 4],
    pub creneaux: Texture2D,
    pub banniere: Texture2D,
    pub tour: Texture2D,
    pub tour_haut: Texture2D,
    pub rempart_face: Texture2D,
    pub rempart_haut: Texture2D,
    pub heros: [Perso; 3],
    pub matteo: Perso,
    pub villageois: [Perso; 5],
    pub gobelins: [Perso; 4],
    pub geants: [Perso; 4],
    pub sorcieres: [Perso; 4],
    pub squelettes: [Perso; 4],
    pub dragons: [[Texture2D; 2]; 4],
    pub elements: [Texture2D; 4],
    pub etal: Texture2D,
    pub serviette: Texture2D,
    pub parasol: Texture2D,
    pub zombie: Perso,
    pub vacances_matteo: Texture2D,
    pub vacances_zombie: Texture2D,
    pub cheval: [Texture2D; 2],
    pub vache: [Texture2D; 2],
    pub cochon: [Texture2D; 2],
    pub loup: [Texture2D; 2],
    pub mouton: [Texture2D; 2],
    pub elephant: [Texture2D; 2],
    pub lion: [Texture2D; 2],
    pub girafe: [Texture2D; 2],
    pub zebre: [Texture2D; 2],
    pub dauphin: [Texture2D; 2],
    pub crabe: [Texture2D; 2],
    pub baleine: [Texture2D; 2],
    pub poisson: [Texture2D; 2],
    pub requin: [Texture2D; 2],
    pub cerf: [Texture2D; 2],
    pub ours: [Texture2D; 2],
    pub pingouin: [Texture2D; 2],
    pub lynx: [Texture2D; 2],
    pub seigneur: [[Texture2D; 2]; 2],
    pub flammes: [Texture2D; 3],
    pub mathis: [[Texture2D; 2]; 3],
    pub donjons: [Texture2D; 3],
    pub maelys: [Texture2D; 2],
    pub pimprenelle: [Texture2D; 2],
    pub cochon_mouton: [Texture2D; 2],
    pub portrait_maelys: Texture2D,
    pub portrait_pimprenelle: Texture2D,
    pub maisons: [[Texture2D; 3]; 9],
    pub objets: Objets,
    pub armures: Armures,
    pub interieur: Interieur,
}

pub struct Interieur {
    pub paillasson: Texture2D,
    pub parquet: [Texture2D; 2],
    pub mur: Texture2D,
    pub lit: Texture2D,
    pub cheminee: [Texture2D; 2],
    pub table: Texture2D,
    pub tabouret: Texture2D,
    pub bibliotheque: Texture2D,
    pub cuisine: Texture2D,
    pub plante: Texture2D,
    pub fenetre: Texture2D,
    pub tableau: Texture2D,
}

pub struct Objets {
    pub potion_soin: Texture2D,
    pub potion_force: Texture2D,
    pub potion_defense: Texture2D,
    pub potion_vitesse: Texture2D,
    pub potion_antidote: Texture2D,
    pub epee: Texture2D,
    pub hache: Texture2D,
    pub lance: Texture2D,
    pub casques: [Texture2D; 3],
    pub bustiers: [Texture2D; 3],
    pub jambieres: [Texture2D; 3],
}

pub struct Armures {
    pub casques: [Perso; 3],
    pub bustiers: [Perso; 3],
    pub jambieres: [Perso; 3],
}

/// Découpe une planche en images de même taille, rangée par rangée, avec des pixels nets.
fn decouper<const COLONNES: usize, const RANGEES: usize>(octets: &[u8]) -> [[Texture2D; COLONNES]; RANGEES] {
    let planche = Image::from_file_with_format(octets, None).expect("image PNG illisible");
    let largeur = (planche.width() / COLONNES) as f32;
    let hauteur = (planche.height() / RANGEES) as f32;
    from_fn(|rangee| {
        from_fn(|colonne| {
            let morceau = planche.sub_image(Rect::new(colonne as f32 * largeur, rangee as f32 * hauteur, largeur, hauteur));
            let texture = Texture2D::from_image(&morceau);
            texture.set_filter(FilterMode::Nearest);
            texture
        })
    })
}

/// Une planche d'une seule rangée : les étapes d'une animation ou les variantes d'un dessin.
fn bande<const COLONNES: usize>(octets: &[u8]) -> [Texture2D; COLONNES] {
    let [rangee] = decouper(octets);
    rangee
}

/// Un fichier qui contient une seule image.
fn image(octets: &[u8]) -> Texture2D {
    let [texture] = bande(octets);
    texture
}

/// Un personnage : 3 rangées (face, dos, profil) de 4 pas.
fn perso(octets: &[u8]) -> Perso {
    Perso { images: decouper(octets) }
}

/// Les bords d'un sol : haut, droite, bas, gauche.
fn bords(octets: &[u8]) -> Bords {
    Bords { cotes: bande(octets) }
}

/// Un style de bâtiment : 4 pentes de toit, le mur, 2 fenêtres et 3 portes.
fn style_batiment(octets: &[u8]) -> StyleBatiment {
    let [t0, t1, t2, t3, mur, fenetre, fenetre_fleurs, p0, p1, p2] = bande(octets);
    StyleBatiment { toit: [t0, t1, t2, t3], mur, fenetre, fenetre_fleurs, portes: [p0, p1, p2] }
}

/// Un modèle de maison dans ses 3 styles : tuiles, ardoise, chalet.
fn maison(modele: Modele) -> [Texture2D; 3] {
    match modele {
        Modele::Remise => bande(include_bytes!("../../assets/maisons/remise.png")),
        Modele::Cabane => bande(include_bytes!("../../assets/maisons/cabane.png")),
        Modele::Maison => bande(include_bytes!("../../assets/maisons/maison.png")),
        Modele::Haute => bande(include_bytes!("../../assets/maisons/haute.png")),
        Modele::Grange => bande(include_bytes!("../../assets/maisons/grange.png")),
        Modele::Longere => bande(include_bytes!("../../assets/maisons/longere.png")),
        Modele::Grande => bande(include_bytes!("../../assets/maisons/grande.png")),
        Modele::EnL => bande(include_bytes!("../../assets/maisons/en_l.png")),
        Modele::Manoir => bande(include_bytes!("../../assets/maisons/manoir.png")),
    }
}

/// Les images de l'intérieur des maisons.
fn interieur() -> Interieur {
    Interieur {
        paillasson: image(include_bytes!("../../assets/interieur/paillasson.png")),
        parquet: bande(include_bytes!("../../assets/interieur/parquet.png")),
        mur: image(include_bytes!("../../assets/interieur/mur.png")),
        lit: image(include_bytes!("../../assets/interieur/lit.png")),
        cheminee: bande(include_bytes!("../../assets/interieur/cheminee.png")),
        table: image(include_bytes!("../../assets/interieur/table.png")),
        tabouret: image(include_bytes!("../../assets/interieur/tabouret.png")),
        bibliotheque: image(include_bytes!("../../assets/interieur/bibliotheque.png")),
        cuisine: image(include_bytes!("../../assets/interieur/cuisine.png")),
        plante: image(include_bytes!("../../assets/interieur/plante.png")),
        fenetre: image(include_bytes!("../../assets/interieur/fenetre.png")),
        tableau: image(include_bytes!("../../assets/interieur/tableau.png")),
    }
}

/// Les icônes des objets de l'inventaire.
fn objets() -> Objets {
    Objets {
        potion_soin: image(include_bytes!("../../assets/objets/potion_soin.png")),
        potion_force: image(include_bytes!("../../assets/objets/potion_force.png")),
        potion_defense: image(include_bytes!("../../assets/objets/potion_defense.png")),
        potion_vitesse: image(include_bytes!("../../assets/objets/potion_vitesse.png")),
        potion_antidote: image(include_bytes!("../../assets/objets/potion_antidote.png")),
        epee: image(include_bytes!("../../assets/objets/epee.png")),
        hache: image(include_bytes!("../../assets/objets/hache.png")),
        lance: image(include_bytes!("../../assets/objets/lance.png")),
        casques: [
            image(include_bytes!("../../assets/objets/casque_ecuyer.png")),
            image(include_bytes!("../../assets/objets/casque_chevalier.png")),
            image(include_bytes!("../../assets/objets/casque_royale.png")),
        ],
        bustiers: [
            image(include_bytes!("../../assets/objets/bustier_ecuyer.png")),
            image(include_bytes!("../../assets/objets/bustier_chevalier.png")),
            image(include_bytes!("../../assets/objets/bustier_royale.png")),
        ],
        jambieres: [
            image(include_bytes!("../../assets/objets/jambiere_ecuyer.png")),
            image(include_bytes!("../../assets/objets/jambiere_chevalier.png")),
            image(include_bytes!("../../assets/objets/jambiere_royale.png")),
        ],
    }
}

/// Les armures portées, du même format que les héros et dessinées par-dessus : écuyer, chevalier, royale.
fn armures() -> Armures {
    Armures {
        casques: [
            perso(include_bytes!("../../assets/armures/casque_ecuyer.png")),
            perso(include_bytes!("../../assets/armures/casque_chevalier.png")),
            perso(include_bytes!("../../assets/armures/casque_royale.png")),
        ],
        bustiers: [
            perso(include_bytes!("../../assets/armures/bustier_ecuyer.png")),
            perso(include_bytes!("../../assets/armures/bustier_chevalier.png")),
            perso(include_bytes!("../../assets/armures/bustier_royale.png")),
        ],
        jambieres: [
            perso(include_bytes!("../../assets/armures/jambiere_ecuyer.png")),
            perso(include_bytes!("../../assets/armures/jambiere_chevalier.png")),
            perso(include_bytes!("../../assets/armures/jambiere_royale.png")),
        ],
    }
}

/// Charge toutes les images du jeu.
pub fn creer() -> Tuiles {
    Tuiles {
        herbe: bande(include_bytes!("../../assets/sols/herbe.png")),
        chemin: bande(include_bytes!("../../assets/sols/chemin.png")),
        rue: bande(include_bytes!("../../assets/sols/rue.png")),
        sable: bande(include_bytes!("../../assets/sols/sable.png")),
        plage: bande(include_bytes!("../../assets/sols/plage.png")),
        neige: bande(include_bytes!("../../assets/sols/neige.png")),
        glace: image(include_bytes!("../../assets/sols/glace.png")),
        dalle: bande(include_bytes!("../../assets/sols/dalle.png")),
        champ: image(include_bytes!("../../assets/sols/champ.png")),
        mer: bande(include_bytes!("../../assets/sols/mer.png")),
        eau_douce: bande(include_bytes!("../../assets/sols/eau_douce.png")),
        ecume: decouper(include_bytes!("../../assets/sols/ecume.png")).map(|cotes| Bords { cotes }),
        bord_herbe: bords(include_bytes!("../../assets/sols/bord_herbe.png")),
        bord_chemin: bords(include_bytes!("../../assets/sols/bord_chemin.png")),
        bord_sable: bords(include_bytes!("../../assets/sols/bord_sable.png")),
        bord_neige: bords(include_bytes!("../../assets/sols/bord_neige.png")),
        bord_dalle: bords(include_bytes!("../../assets/sols/bord_dalle.png")),
        bord_tapis: bords(include_bytes!("../../assets/sols/bord_tapis.png")),
        tapis: image(include_bytes!("../../assets/sols/tapis.png")),
        sortie: image(include_bytes!("../../assets/sols/sortie.png")),
        planches: image(include_bytes!("../../assets/sols/pont.png")),
        ponton: image(include_bytes!("../../assets/sols/ponton.png")),
        arbre: bande(include_bytes!("../../assets/decor/arbre.png")),
        sapin: image(include_bytes!("../../assets/decor/sapin.png")),
        cypres: image(include_bytes!("../../assets/decor/cypres.png")),
        palmier: image(include_bytes!("../../assets/decor/palmier.png")),
        cactus: image(include_bytes!("../../assets/decor/cactus.png")),
        rocher: image(include_bytes!("../../assets/decor/rocher.png")),
        poteau: image(include_bytes!("../../assets/decor/poteau.png")),
        cloture_droite: image(include_bytes!("../../assets/decor/cloture_droite.png")),
        cloture_bas: image(include_bytes!("../../assets/decor/cloture_bas.png")),
        trone: image(include_bytes!("../../assets/decor/trone.png")),
        torche: image(include_bytes!("../../assets/decor/torche.png")),
        puits: image(include_bytes!("../../assets/decor/puits.png")),
        tente: image(include_bytes!("../../assets/decor/tente.png")),
        ruine: image(include_bytes!("../../assets/decor/ruine.png")),
        phare: image(include_bytes!("../../assets/batiments/phare.png")),
        lampadaire: image(include_bytes!("../../assets/decor/lampadaire.png")),
        cheminee: image(include_bytes!("../../assets/batiments/cheminee.png")),
        batiments: [
            style_batiment(include_bytes!("../../assets/batiments/style_tuiles.png")),
            style_batiment(include_bytes!("../../assets/batiments/style_ardoise.png")),
            style_batiment(include_bytes!("../../assets/batiments/style_chalet.png")),
            style_batiment(include_bytes!("../../assets/batiments/style_eseo.png")),
        ],
        creneaux: image(include_bytes!("../../assets/batiments/creneaux.png")),
        banniere: image(include_bytes!("../../assets/batiments/banniere.png")),
        tour: image(include_bytes!("../../assets/batiments/tour.png")),
        tour_haut: image(include_bytes!("../../assets/batiments/tour_haut.png")),
        rempart_face: image(include_bytes!("../../assets/batiments/rempart_face.png")),
        rempart_haut: image(include_bytes!("../../assets/batiments/rempart_haut.png")),
        heros: [
            perso(include_bytes!("../../assets/personnages/dimitri.png")),
            perso(include_bytes!("../../assets/personnages/hugo.png")),
            perso(include_bytes!("../../assets/personnages/martin.png")),
        ],
        matteo: perso(include_bytes!("../../assets/personnages/matteo.png")),
        villageois: [
            perso(include_bytes!("../../assets/personnages/maire.png")),
            perso(include_bytes!("../../assets/personnages/josette.png")),
            perso(include_bytes!("../../assets/personnages/gaston.png")),
            perso(include_bytes!("../../assets/personnages/lucienne.png")),
            perso(include_bytes!("../../assets/personnages/anselme.png")),
        ],
        gobelins: [
            perso(include_bytes!("../../assets/monstres/gobelin_foret.png")),
            perso(include_bytes!("../../assets/monstres/gobelin_desert.png")),
            perso(include_bytes!("../../assets/monstres/gobelin_mer.png")),
            perso(include_bytes!("../../assets/monstres/gobelin_montagne.png")),
        ],
        geants: [
            perso(include_bytes!("../../assets/monstres/geant_foret.png")),
            perso(include_bytes!("../../assets/monstres/geant_desert.png")),
            perso(include_bytes!("../../assets/monstres/geant_mer.png")),
            perso(include_bytes!("../../assets/monstres/geant_montagne.png")),
        ],
        sorcieres: [
            perso(include_bytes!("../../assets/monstres/sorciere_foret.png")),
            perso(include_bytes!("../../assets/monstres/sorciere_desert.png")),
            perso(include_bytes!("../../assets/monstres/sorciere_mer.png")),
            perso(include_bytes!("../../assets/monstres/sorciere_montagne.png")),
        ],
        squelettes: [
            perso(include_bytes!("../../assets/monstres/squelette_foret.png")),
            perso(include_bytes!("../../assets/monstres/squelette_desert.png")),
            perso(include_bytes!("../../assets/monstres/squelette_mer.png")),
            perso(include_bytes!("../../assets/monstres/squelette_montagne.png")),
        ],
        dragons: [
            bande(include_bytes!("../../assets/monstres/dragon_foret.png")),
            bande(include_bytes!("../../assets/monstres/dragon_desert.png")),
            bande(include_bytes!("../../assets/monstres/dragon_mer.png")),
            bande(include_bytes!("../../assets/monstres/dragon_montagne.png")),
        ],
        elements: bande(include_bytes!("../../assets/objets/elements.png")),
        etal: image(include_bytes!("../../assets/decor/etal.png")),
        serviette: image(include_bytes!("../../assets/decor/serviette.png")),
        parasol: image(include_bytes!("../../assets/decor/parasol.png")),
        zombie: perso(include_bytes!("../../assets/personnages/zombie.png")),
        vacances_matteo: image(include_bytes!("../../assets/personnages/matteo_vacances.png")),
        vacances_zombie: image(include_bytes!("../../assets/personnages/zombie_vacances.png")),
        cheval: bande(include_bytes!("../../assets/animaux/cheval.png")),
        vache: bande(include_bytes!("../../assets/animaux/vache.png")),
        cochon: bande(include_bytes!("../../assets/animaux/cochon.png")),
        loup: bande(include_bytes!("../../assets/animaux/loup.png")),
        mouton: bande(include_bytes!("../../assets/animaux/mouton.png")),
        elephant: bande(include_bytes!("../../assets/animaux/elephant.png")),
        lion: bande(include_bytes!("../../assets/animaux/lion.png")),
        girafe: bande(include_bytes!("../../assets/animaux/girafe.png")),
        zebre: bande(include_bytes!("../../assets/animaux/zebre.png")),
        dauphin: bande(include_bytes!("../../assets/animaux/dauphin.png")),
        crabe: bande(include_bytes!("../../assets/animaux/crabe.png")),
        baleine: bande(include_bytes!("../../assets/animaux/baleine.png")),
        poisson: bande(include_bytes!("../../assets/animaux/poisson.png")),
        requin: bande(include_bytes!("../../assets/animaux/requin.png")),
        cerf: bande(include_bytes!("../../assets/animaux/cerf.png")),
        ours: bande(include_bytes!("../../assets/animaux/ours.png")),
        pingouin: bande(include_bytes!("../../assets/animaux/pingouin.png")),
        lynx: bande(include_bytes!("../../assets/animaux/lynx.png")),
        seigneur: decouper(include_bytes!("../../assets/monstres/seigneur.png")),
        flammes: bande(include_bytes!("../../assets/monstres/flammes_seigneur.png")),
        mathis: decouper(include_bytes!("../../assets/monstres/mathis.png")),
        donjons: bande(include_bytes!("../../assets/batiments/donjons.png")),
        maelys: bande(include_bytes!("../../assets/monstres/maelys.png")),
        pimprenelle: bande(include_bytes!("../../assets/monstres/pimprenelle.png")),
        cochon_mouton: bande(include_bytes!("../../assets/monstres/cochon_mouton.png")),
        portrait_maelys: image(include_bytes!("../../assets/portraits/maelys.png")),
        portrait_pimprenelle: image(include_bytes!("../../assets/portraits/pimprenelle.png")),
        maisons: MODELES.map(maison),
        objets: objets(),
        armures: armures(),
        interieur: interieur(),
    }
}
