use std::mem::take;

use crate::arsenal::elements::{multiplicateur, Element};
use crate::arsenal::inventaire::TAILLE_MAX_SAC;
use crate::arsenal::objets::Objet;
use crate::mode_de_jeu::deplacement::{Butin, Evenement, Position};
use crate::mode_de_jeu::parties::{Partie, Personnage};
use crate::monde::carte::Case;
use crate::personnages::animaux::Espece;
use crate::personnages::entite::{Ennemi, Entite};
use crate::personnages::monstre::{Monstre, TypeMonstre};

const VITESSE_SORT: f32 = 10.0;
const DIVISEUR_DEGATS: f32 = 4.0;
const DEFENSE_MAX: u32 = 80;
const RYTHME_HEROS: f32 = 50.0;
const RYTHME_ENNEMIS: f32 = 150.0;
const ALLONGE: u32 = 1;
const VITESSE_PROJECTILE: f32 = 7.0;
pub const PREPARATION_SOUFFLE: f32 = 0.6;
pub const DUREE_SOUFFLE: f32 = 1.0;
pub const PREPARATION_COUP: f32 = 0.45;
const OUVERTURE_SOUFFLE: f32 = 0.6;

const DISTANCE_PARTAGE_XP: u32 = 20;
const CHANCE_DE_BUTIN: u32 = 20;

pub const ELEMENTS: [Element; 4] = [Element::Feu, Element::Eau, Element::Terre, Element::Glace];

#[derive(Clone, Copy)]
pub struct Visee {
    pub x: f32,
    pub y: f32,
}

pub struct Sort {
    pub x: f32,
    pub y: f32,
    pub dx: f32,
    pub dy: f32,
    reste: f32,
    force: u32,
    pub element: Element,
    lanceur: Personnage,
}

impl Sort {
    /// Un sort reçu de l'hôte : il sert seulement à être dessiné chez l'invité.
    pub fn a_dessiner(x: f32, y: f32, dx: f32, dy: f32, element: Element, lanceur: Personnage) -> Sort {
        Sort { x, y, dx, dy, reste: 0.0, force: 0, element, lanceur }
    }
}

enum Cible {
    Monstre(usize),
    Animal(usize),
    Boss,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Coup {
    Lame,
    Massue,
    Griffes,
    Crocs,
    Poing,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tir {
    BouleMagique,
    BouleDeFeu,
    Epines,
    Glace,
    Boulette,
}

pub enum FaconDAttaquer {
    CorpsACorps(Coup),
    Distance(Tir),
}

/// La façon d'attaquer de chaque type de monstre.
pub fn facon_d_attaquer(type_monstre: &TypeMonstre) -> FaconDAttaquer {
    match type_monstre {
        TypeMonstre::Squelette | TypeMonstre::Gobelin => FaconDAttaquer::CorpsACorps(Coup::Lame),
        TypeMonstre::Geant => FaconDAttaquer::CorpsACorps(Coup::Massue),
        TypeMonstre::Mathis => FaconDAttaquer::CorpsACorps(Coup::Poing),
        TypeMonstre::Sorciere => FaconDAttaquer::Distance(Tir::BouleMagique),
        TypeMonstre::Dragon => FaconDAttaquer::Distance(Tir::BouleDeFeu),
        TypeMonstre::Maelys => FaconDAttaquer::Distance(Tir::Epines),
        TypeMonstre::Pimprenelle => FaconDAttaquer::Distance(Tir::Glace),
        TypeMonstre::CochonMouton => FaconDAttaquer::Distance(Tir::Boulette),
    }
}

/// Le coup d'un animal (seuls les animaux agressifs attaquent).
fn coup_d_animal(espece: &Espece) -> Coup {
    match espece {
        Espece::Requin | Espece::Dauphin | Espece::Baleine | Espece::Poisson => Coup::Crocs,
        Espece::Loup
        | Espece::Ours
        | Espece::Lion
        | Espece::Lynx
        | Espece::Cheval
        | Espece::Vache
        | Espece::Cochon
        | Espece::Mouton
        | Espece::Elephant
        | Espece::Girafe
        | Espece::Zebre
        | Espece::CrabeGeant
        | Espece::Cerf
        | Espece::Pingouin => Coup::Griffes,
    }
}

pub struct Projectile {
    pub x: f32,
    pub y: f32,
    pub dx: f32,
    pub dy: f32,
    reste: f32,
    force: u32,
    element: Element,
    pub tir: Tir,
    nom: &'static str,
}

impl Projectile {
    /// Un projectile reçu de l'hôte, seulement à dessiner.
    pub fn a_dessiner(x: f32, y: f32, dx: f32, dy: f32, tir: Tir) -> Projectile {
        Projectile { x, y, dx, dy, reste: 0.0, force: 0, element: Element::Feu, tir, nom: "" }
    }
}

pub struct CoupArme {
    pub de: Position,
    pub cible: Position,
    pub coup: Coup,
    pub age: f32,
    force: u32,
    element: Element,
    nom: String,
}

impl CoupArme {
    /// Un coup reçu de l'hôte, seulement à dessiner.
    pub fn a_dessiner(de: Position, cible: Position, coup: Coup, age: f32) -> CoupArme {
        CoupArme { de, cible, coup, age, force: 0, element: Element::Feu, nom: String::new() }
    }
}

pub struct Souffle {
    pub origine: Position,
    pub dx: f32,
    pub dy: f32,
    pub portee: u32,
    pub age: f32,
    force: u32,
    element: Element,
    a_brule: bool,
}

impl Souffle {
    /// Un jet de flammes reçu de l'hôte, seulement à dessiner.
    pub fn a_dessiner(origine: Position, dx: f32, dy: f32, portee: u32, age: f32) -> Souffle {
        Souffle { origine, dx, dy, portee, age, force: 0, element: Element::Feu, a_brule: true }
    }

    /// Cette case est-elle dans le cône de flammes ?
    pub fn contient(&self, case: Position) -> bool {
        let vx = (case.x - self.origine.x) as f32;
        let vy = (case.y - self.origine.y) as f32;
        let longueur = (vx * vx + vy * vy).sqrt();
        if longueur < 0.5 || longueur > self.portee as f32 + 0.5 {
            return false;
        }
        let cosinus = (vx * self.dx + vy * self.dy) / longueur;
        cosinus >= OUVERTURE_SOUFFLE.cos()
    }

    /// Les flammes sont-elles parties (après la préparation) ?
    pub fn brule(&self) -> bool {
        self.age >= PREPARATION_SOUFFLE
    }
}

/// Fait avancer le combat de `dt` secondes.
pub fn avancer_combat(partie: &mut Partie, dt: f32) -> Vec<Evenement> {
    if partie.heros_est_mort() && !partie.compagnon_vivant() {
        return take(&mut partie.evenements);
    }
    let j_etais_vivant = !partie.heros_est_mort();
    let il_etait_vivant = partie.compagnon_vivant();
    reposer_le_heros(partie, dt);
    if partie.compagnon.is_some() {
        partie.changer_de_point_de_vue();
        reposer_le_heros(partie, dt);
        partie.changer_de_point_de_vue();
    }
    for monstre in partie.monstres.iter_mut() {
        monstre.regenerer(dt);
    }
    for animal in partie.animaux.iter_mut() {
        animal.regenerer(dt);
    }
    if partie.boss.est_vivant() {
        partie.boss.regenerer(dt);
    }

    let mut evenements = avancer_sorts(partie, dt);
    attaques_des_ennemis(partie, dt);
    evenements.append(&mut avancer_coups(partie, dt));
    evenements.append(&mut avancer_projectiles(partie, dt));
    evenements.append(&mut avancer_souffle(partie, dt));
    if j_etais_vivant && partie.heros_est_mort() {
        evenements.push(mourir(partie));
    }
    if il_etait_vivant && !partie.compagnon_vivant() {
        partie.changer_de_point_de_vue();
        let mort = mourir(partie);
        partie.evenements.push(mort);
        partie.changer_de_point_de_vue();
    }
    evenements.append(&mut partie.evenements);
    evenements
}

/// La recharge, les bonus et la régénération du héros (rien s'il est mort).
fn reposer_le_heros(partie: &mut Partie, dt: f32) {
    if partie.heros_est_mort() {
        return;
    }
    partie.recharge_heros = (partie.recharge_heros - dt).max(0.0);
    partie.heros.avancer_bonus(dt);
    partie.heros.regenerer(dt);
}

/// Chez l'invité : fait glisser ce qui vole entre deux états reçus de l'hôte.
pub fn avancer_sans_blesser(partie: &mut Partie, dt: f32) {
    partie.recharge_heros = (partie.recharge_heros - dt).max(0.0);
    for sort in partie.sorts.iter_mut() {
        sort.x += sort.dx * VITESSE_SORT * dt;
        sort.y += sort.dy * VITESSE_SORT * dt;
    }
    for projectile in partie.projectiles.iter_mut() {
        projectile.x += projectile.dx * VITESSE_PROJECTILE * dt;
        projectile.y += projectile.dy * VITESSE_PROJECTILE * dt;
    }
    for coup in partie.coups_armes.iter_mut() {
        coup.age += dt;
    }
    if let Some(souffle) = &mut partie.souffle {
        souffle.age += dt;
    }
}

/// Blesse chaque héros vivant qui se trouve sur une de ces cases.
fn blesser(partie: &mut Partie, evenements: &mut Vec<Evenement>, cases: &[Position], nom: &str, force: u32, element: Element) -> bool {
    let mut quelqu_un = false;
    if let Some(blessure) = blesser_le_heros(partie, cases, nom, force, element) {
        evenements.push(blessure);
        quelqu_un = true;
    }
    if partie.compagnon.is_some() {
        partie.changer_de_point_de_vue();
        if let Some(blessure) = blesser_le_heros(partie, cases, nom, force, element) {
            partie.evenements.push(blessure);
            quelqu_un = true;
        }
        partie.changer_de_point_de_vue();
    }
    quelqu_un
}

/// Blesse le héros s'il est vivant et qu'il se trouve sur une de ces cases.
fn blesser_le_heros(partie: &mut Partie, cases: &[Position], nom: &str, force: u32, element: Element) -> Option<Evenement> {
    if partie.heros_est_mort() || !cases.contains(&partie.heros.position) {
        return None;
    }
    let perte = partie.heros.encaisser(force, Some(element))?;
    Some(Evenement::HerosBlesse(nom.to_string(), perte))
}

/// Fait défiler l'élément des sortilèges (molette) : `sens` vaut 1 (suivant) ou -1 (précédent).
pub fn changer_element(partie: &mut Partie, sens: i32) -> Evenement {
    let actuel = numero_element(&partie.element_sort) as i32;
    let nombre = ELEMENTS.len() as i32;
    let suivant = (actuel + sens).rem_euclid(nombre) as usize;
    partie.element_sort = ELEMENTS[suivant];
    Evenement::ElementChoisi
}

/// La place d'un élément dans `ELEMENTS`.
pub fn numero_element(element: &Element) -> usize {
    match element {
        Element::Feu => 0,
        Element::Eau => 1,
        Element::Terre => 2,
        Element::Glace => 3,
    }
}

/// La direction de l'attaque ; le héros doit être prêt, et il commence à recharger.
fn preparer_attaque(partie: &mut Partie, visee: Visee) -> Result<(f32, f32), Evenement> {
    if partie.recharge_heros > 0.0 {
        return Err(Evenement::PasPret);
    }
    let vers_la_cible = match direction(partie.heros.position, visee) {
        Some(direction) => direction,
        None => return Err(Evenement::CoupDansLeVide),
    };
    partie.recharge_heros = delai(RYTHME_HEROS, partie.heros.vitesse_attaque_totale());
    Ok(vers_la_cible)
}

/// Coup d'arme (clic gauche) vers le point visé.
pub fn frapper(partie: &mut Partie, visee: Visee) -> Evenement {
    let (dx, dy) = match preparer_attaque(partie, visee) {
        Ok(direction) => direction,
        Err(evenement) => return evenement,
    };

    let bonus = match &partie.heros.inventaire.arme {
        Some(arme) => arme.bonus_portee(),
        None => 0,
    };
    let force = partie.heros.force_totale();
    for pas in 1..=ALLONGE + bonus {
        let case = case_sur_la_ligne(partie.heros.position, dx, dy, pas as f32);
        if let Some(cible) = cible_en(partie, case) {
            return toucher(partie, cible, force, None);
        }
    }
    Evenement::CoupDansLeVide
}

/// Sortilège (clic droit) vers le point visé.
pub fn lancer_sort(partie: &mut Partie, visee: Visee) -> Evenement {
    let (dx, dy) = match preparer_attaque(partie, visee) {
        Ok(direction) => direction,
        Err(evenement) => return evenement,
    };

    let position = partie.heros.position;
    let sort = Sort {
        x: position.x as f32 + 0.5,
        y: position.y as f32 + 0.5,
        dx,
        dy,
        reste: partie.heros.competences.portee as f32,
        force: partie.heros.force_des_sorts(),
        element: partie.element_sort,
        lanceur: partie.personnage,
    };
    partie.sorts.push(sort);
    Evenement::SortLance
}

/// Dégâts d'un coup : force / 4, multipliée par l'élément.
pub fn degats(force: u32, element: Option<Element>, element_cible: Element, defense: u32) -> f32 {
    let mut degats = force as f32 / DIVISEUR_DEGATS;
    if let Some(element) = element {
        degats *= multiplicateur(&element, &element_cible);
    }
    degats * (1.0 - defense.min(DEFENSE_MAX) as f32 / 100.0)
}

/// Distance entre deux cases, en comptant les diagonales comme un seul pas.
pub fn distance(a: Position, b: Position) -> u32 {
    (a.x - b.x).unsigned_abs().max((a.y - b.y).unsigned_abs())
}

/// Direction (longueur 1) et distance du centre d'une case au centre d'une autre.
fn vers(depuis: Position, cible: Position) -> (f32, f32, f32) {
    let dx = (cible.x - depuis.x) as f32;
    let dy = (cible.y - depuis.y) as f32;
    let longueur = (dx * dx + dy * dy).sqrt().max(0.001);
    (dx / longueur, dy / longueur, longueur)
}

/// Rien n'arrête un tir entre ces deux cases (arbre, mur, rocher…).
pub fn ligne_degagee(partie: &Partie, depuis: Position, cible: Position) -> bool {
    let (dx, dy, longueur) = vers(depuis, cible);
    let mut pas = 0.25;
    while pas < longueur {
        let case = case_sur_la_ligne(depuis, dx, dy, pas);
        if case != depuis && case != cible && arrete_les_sorts(partie, case) {
            return false;
        }
        pas += 0.25;
    }
    true
}

/// Temps d'attente entre deux attaques, en secondes.
fn delai(rythme: f32, vitesse_attaque: u32) -> f32 {
    rythme / vitesse_attaque.max(1) as f32
}

const DUREE_POSE_D_ATTAQUE: f32 = 0.5;

/// Vrai juste après une attaque du monstre (pour l'afficher dans sa pose d'attaque).
pub fn vient_d_attaquer(monstre: &Monstre) -> bool {
    let attente = delai(RYTHME_ENNEMIS, monstre.competences.vitesse_attaque);
    monstre.recharge > attente - DUREE_POSE_D_ATTAQUE
}

/// Direction (de longueur 1) du centre de la case `depuis` vers le point visé.
fn direction(depuis: Position, visee: Visee) -> Option<(f32, f32)> {
    let dx = visee.x - (depuis.x as f32 + 0.5);
    let dy = visee.y - (depuis.y as f32 + 0.5);
    let longueur = (dx * dx + dy * dy).sqrt();
    if longueur < 0.1 {
        return None;
    }
    Some((dx / longueur, dy / longueur))
}

/// La case à `pas` cases du centre de `depuis`, dans la direction (dx, dy).
fn case_sur_la_ligne(depuis: Position, dx: f32, dy: f32, pas: f32) -> Position {
    Position {
        x: (depuis.x as f32 + 0.5 + dx * pas).floor() as i32,
        y: (depuis.y as f32 + 0.5 + dy * pas).floor() as i32,
    }
}

/// Le monstre, l'animal ou le boss qui se trouve sur cette case.
fn cible_en(partie: &Partie, case: Position) -> Option<Cible> {
    if let Some(index) = partie.monstre_en(case) {
        return Some(Cible::Monstre(index));
    }
    if let Some(index) = partie.animal_en(case) {
        return Some(Cible::Animal(index));
    }
    if partie.boss_en(case).is_some() {
        return Some(Cible::Boss);
    }
    None
}

/// Indique si un sortilège s'écrase sur cette case (mur, arbre, bord de la carte...).
fn arrete_les_sorts(partie: &Partie, case: Position) -> bool {
    match partie.carte_actuelle().case(case) {
        Some(case) => {
            !case.est_praticable()
                && !matches!(case, Case::Eau | Case::Lave | Case::Riviere | Case::Oasis | Case::Cloture | Case::Lampadaire)
        }
        None => true,
    }
}

/// Le héros touche une cible : elle perd des PV, et disparaît si elle tombe à 0.
fn toucher(partie: &mut Partie, cible: Cible, force: u32, element: Option<Element>) -> Evenement {
    let ennemi: &mut dyn Ennemi = match cible {
        Cible::Monstre(index) => &mut partie.monstres[index],
        Cible::Animal(index) => &mut partie.animaux[index],
        Cible::Boss => &mut partie.boss,
    };
    let nom = ennemi.nom().to_string();
    let perte = match ennemi.encaisser(force, element) {
        Some(perte) => perte,
        None => return Evenement::AnimalPassif(nom),
    };
    if ennemi.est_vivant() {
        return Evenement::Touche(nom, perte, ennemi.position());
    }
    let xp = ennemi.xp();
    match cible {
        Cible::Monstre(index) => {
            partie.monstres.remove(index);
        }
        Cible::Animal(index) => {
            partie.animaux.remove(index);
        }
        Cible::Boss => {}
    }
    victoire(partie, nom, xp)
}

/// Le héros gagne l'xp de l'ennemi vaincu, et parfois un objet ; son compagnon gagne aussi l'xp, s'il se bat à côté.
fn victoire(partie: &mut Partie, nom: String, xp: u32) -> Evenement {
    let heros = partie.heros.position;
    if let Some(compagnon) = &mut partie.compagnon {
        if compagnon.heros.est_vivant() && distance(compagnon.heros.position, heros) <= DISTANCE_PARTAGE_XP {
            let niveaux = compagnon.heros.gagner_xp(xp);
            compagnon.evenements.push(Evenement::Vaincu(nom.clone(), xp, niveaux, Butin::Rien));
        }
    }
    let niveaux = partie.heros.gagner_xp(xp);
    let butin = ramasser_butin(partie);
    Evenement::Vaincu(nom, xp, niveaux, butin)
}

/// Une fois sur `CHANCE_DE_BUTIN`, l'ennemi vaincu laisse un objet au hasard, que le héros range dans son sac.
fn ramasser_butin(partie: &mut Partie) -> Butin {
    if partie.tirer_au_hasard(CHANCE_DE_BUTIN) != 0 {
        return Butin::Rien;
    }
    let mut possibles = Objet::butins_possibles();
    let objet = possibles.swap_remove(partie.tirer_au_hasard(possibles.len() as u32) as usize);
    let nom = objet.nom();
    let sac = &mut partie.heros.inventaire.sac;
    if sac.len() >= TAILLE_MAX_SAC {
        return Butin::SacPlein(nom);
    }
    sac.push(objet);
    Butin::Gagne(nom)
}

/// Fait voler les sortilèges.
fn avancer_sorts(partie: &mut Partie, dt: f32) -> Vec<Evenement> {
    let mut evenements = Vec::new();
    let mut index = 0;
    while index < partie.sorts.len() {
        let sort = &mut partie.sorts[index];
        let avance = (VITESSE_SORT * dt).min(sort.reste);
        sort.x += sort.dx * avance;
        sort.y += sort.dy * avance;
        sort.reste -= avance;
        let case = Position { x: sort.x.floor() as i32, y: sort.y.floor() as i32 };
        let (force, element, au_bout) = (sort.force, sort.element, sort.reste <= 0.0);
        let a_moi = sort.lanceur == partie.personnage;

        if case != partie.heros.position {
            if let Some(cible) = cible_en(partie, case) {
                if a_moi {
                    evenements.push(toucher(partie, cible, force, Some(element)));
                } else {
                    partie.changer_de_point_de_vue();
                    let evenement = toucher(partie, cible, force, Some(element));
                    partie.evenements.push(evenement);
                    partie.changer_de_point_de_vue();
                }
                partie.sorts.remove(index);
                continue;
            }
        }
        if au_bout || arrete_les_sorts(partie, case) {
            partie.sorts.remove(index);
            continue;
        }
        index += 1;
    }
    evenements
}

/// Chaque ennemi attaque le héros quand il est à sa portée, au rythme de sa vitesse d'attaque.
fn attaques_des_ennemis(partie: &mut Partie, dt: f32) {
    for index in 0..partie.monstres.len() {
        let heros = partie.heros_le_plus_proche(partie.monstres[index].position);
        let monstre = &mut partie.monstres[index];
        monstre.recharge = (monstre.recharge - dt).max(0.0);
        let monstre = &partie.monstres[index];
        let c = &monstre.competences;
        if monstre.recharge > 0.0 || distance(monstre.position, heros) > c.portee {
            continue;
        }
        let facon = facon_d_attaquer(&monstre.type_monstre);
        if let FaconDAttaquer::Distance(_) = facon {
            if !ligne_degagee(partie, monstre.position, heros) {
                continue;
            }
        }
        let (position, force, element) = (monstre.position, c.force, c.element);
        let nom = monstre.type_monstre.nom();
        partie.monstres[index].recharge = delai(RYTHME_ENNEMIS, c.vitesse_attaque);
        match facon {
            FaconDAttaquer::CorpsACorps(coup) => {
                let nom = nom.to_string();
                partie.coups_armes.push(CoupArme { de: position, cible: heros, coup, age: 0.0, force, element, nom });
            }
            FaconDAttaquer::Distance(tir) => {
                let (dx, dy, longueur) = vers(position, heros);
                let x = position.x as f32 + 0.5;
                let y = position.y as f32 + 0.5;
                partie.projectiles.push(Projectile { x, y, dx, dy, reste: longueur, force, element, tir, nom });
            }
        }
    }

    for index in 0..partie.animaux.len() {
        let heros = partie.heros_le_plus_proche(partie.animaux[index].position);
        let animal = &mut partie.animaux[index];
        animal.recharge = (animal.recharge - dt).max(0.0);
        let c = match &animal.competences {
            Some(c) => c,
            None => continue,
        };
        if animal.recharge > 0.0 || distance(animal.position, heros) > c.portee {
            continue;
        }
        animal.recharge = delai(RYTHME_ENNEMIS, c.vitesse_attaque);
        partie.coups_armes.push(CoupArme {
            de: animal.position,
            cible: heros,
            coup: coup_d_animal(&animal.espece),
            age: 0.0,
            force: c.force,
            element: c.element,
            nom: animal.espece.nom().to_string(),
        });
    }

    if partie.boss_en(partie.boss.position).is_some() && partie.souffle.is_none() {
        let heros = partie.heros_le_plus_proche(partie.boss.position);
        let boss = &mut partie.boss;
        boss.recharge = (boss.recharge - dt).max(0.0);
        if boss.recharge <= 0.0 {
            let attaque = boss.attaque_a(distance(boss.position, heros)).map(|a| (a.nom, a.portee, a.force));
            if let Some((nom_attaque, portee, force)) = attaque {
                let c = &boss.competences;
                let element = c.element;
                boss.recharge = delai(RYTHME_ENNEMIS, c.vitesse_attaque);
                if portee <= 1 {
                    partie.coups_armes.push(CoupArme {
                        de: boss.position,
                        cible: heros,
                        coup: Coup::Poing,
                        age: 0.0,
                        force,
                        element,
                        nom: format!("{} ({})", boss.nom, nom_attaque),
                    });
                } else {
                    let (dx, dy, _) = vers(boss.position, heros);
                    partie.souffle = Some(Souffle {
                        origine: boss.position,
                        dx,
                        dy,
                        portee,
                        age: 0.0,
                        force,
                        element,
                        a_brule: false,
                    });
                }
            }
        }
    }
}

/// Fait tomber les coups armés au bout de leur préparation : ils blessent le héros s'il est resté sur la case visée.
fn avancer_coups(partie: &mut Partie, dt: f32) -> Vec<Evenement> {
    let mut evenements = Vec::new();
    let mut index = 0;
    while index < partie.coups_armes.len() {
        partie.coups_armes[index].age += dt;
        if partie.coups_armes[index].age < PREPARATION_COUP {
            index += 1;
            continue;
        }
        let coup = partie.coups_armes.remove(index);
        let de = coup.de;
        let encore_la = partie.monstre_en(de).is_some() || partie.animal_en(de).is_some() || partie.boss_en(de).is_some();
        if !encore_la {
            continue;
        }
        evenements.push(Evenement::EnnemiFrappe(de, coup.cible, coup.coup));
        blesser(partie, &mut evenements, &[coup.cible], &coup.nom, coup.force, coup.element);
    }
    evenements
}

/// Fait voler les projectiles ennemis.
fn avancer_projectiles(partie: &mut Partie, dt: f32) -> Vec<Evenement> {
    let mut evenements = Vec::new();
    let mut index = 0;
    while index < partie.projectiles.len() {
        let projectile = &mut partie.projectiles[index];
        let depart = Position { x: projectile.x.floor() as i32, y: projectile.y.floor() as i32 };
        let avance = (VITESSE_PROJECTILE * dt).min(projectile.reste);
        projectile.x += projectile.dx * avance;
        projectile.y += projectile.dy * avance;
        projectile.reste -= avance;
        let case = Position { x: projectile.x.floor() as i32, y: projectile.y.floor() as i32 };
        let (force, element, nom, au_bout) = (projectile.force, projectile.element, projectile.nom, projectile.reste <= 0.0);

        if blesser(partie, &mut evenements, &[case], nom, force, element) {
            partie.projectiles.remove(index);
            continue;
        }
        let bloque = case != depart && arrete_les_sorts(partie, case);
        if au_bout || bloque {
            partie.projectiles.remove(index);
            continue;
        }
        index += 1;
    }
    evenements
}

/// Fait avancer le jet de flammes du boss.
fn avancer_souffle(partie: &mut Partie, dt: f32) -> Vec<Evenement> {
    let mut evenements = Vec::new();
    let mut souffle = match partie.souffle.take() {
        Some(souffle) => souffle,
        None => return evenements,
    };
    souffle.age += dt;
    if souffle.brule() && !souffle.a_brule {
        souffle.a_brule = true;
        let nom = format!("{} (Souffle de feu)", partie.boss.nom);
        let mut cases = Vec::new();
        for heros in partie.positions_des_heros() {
            if souffle.contient(heros) {
                cases.push(heros);
            }
        }
        blesser(partie, &mut evenements, &cases, &nom, souffle.force, souffle.element);
    }
    if souffle.age < DUREE_SOUFFLE {
        partie.souffle = Some(souffle);
    }
    evenements
}

/// Le héros tombe à 0 PV : il reste sur place jusqu'à ce que le joueur le fasse réapparaître (`Action::Reapparaitre`).
fn mourir(partie: &mut Partie) -> Evenement {
    partie.heros.competences.pv = 0.0;
    if partie.compagnon_vivant() {
        return Evenement::HerosMort;
    }
    partie.sorts.clear();
    partie.projectiles.clear();
    partie.coups_armes.clear();
    partie.souffle = None;
    Evenement::HerosMort
}
