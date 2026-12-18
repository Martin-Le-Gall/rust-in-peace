//! Combat : le héros vise à la souris, les ennemis frappent quand il est à leur portée.
//!
//! Tout se compte en cases : l'affichage traduit la souris en un point visé (`Visee`).
//! - clic gauche : coup d'arme au corps à corps (plus loin avec la lance) ;
//! - clic droit : sortilège, qui vole jusqu'à la portée du héros.
//!
//! Les animaux passifs peuvent être touchés, mais ne perdent jamais de PV.
//!
//! Les ennemis frappent au contact (coup armé sur la case du héros, qui rate s'il en
//! sort à temps) ou tirent de loin (projectile qui vole et qu'on peut esquiver).
//! Brieuc crache un jet de flammes en cône.

use crate::arsenal::competences::Competences;
use crate::arsenal::elements::{multiplicateur, Element};
use crate::mode_de_jeu::deplacement::{Evenement, Position};
use crate::mode_de_jeu::parties::{Partie, Personnage};
use crate::monde::carte::Case;
use crate::personnages::animaux::Espece;
use crate::personnages::monstre::{Monstre, TypeMonstre};

/// Vitesse des sortilèges, en cases par seconde.
const VITESSE_SORT: f32 = 10.0;
/// Les dégâts valent la force divisée par ce nombre (avant l'élément et la défense).
const DIVISEUR_DEGATS: f32 = 4.0;
/// Défense maximale prise en compte (80 : on bloque au plus 80 % des dégâts).
const DEFENSE_MAX: u32 = 80;
/// Temps entre deux attaques du héros : `RYTHME_HEROS / vitesse d'attaque` secondes.
const RYTHME_HEROS: f32 = 50.0;
/// Pareil pour les ennemis (plus lents, pour laisser une chance au héros).
const RYTHME_ENNEMIS: f32 = 150.0;
/// Allonge d'un coup d'arme, en cases, sans le bonus de la lance.
const ALLONGE: u32 = 1;
/// Vitesse des projectiles ennemis, en cases par seconde (assez lent pour esquiver).
const VITESSE_PROJECTILE: f32 = 7.0;
/// Le jet de flammes de Brieuc : temps de préparation (le cône s'allume),
/// puis durée totale (les flammes brûlent jusqu'à la fin).
pub const PREPARATION_SOUFFLE: f32 = 0.6;
pub const DUREE_SOUFFLE: f32 = 1.0;
/// Temps pour armer un coup au corps à corps : le héros a le temps de quitter la case visée.
pub const PREPARATION_COUP: f32 = 0.45;
/// Demi-ouverture du cône de flammes, en radians (environ 35°).
const OUVERTURE_SOUFFLE: f32 = 0.6;

/// À deux, l'xp d'un ennemi vaincu est gagnée aussi par le compagnon s'il est à cette distance.
const DISTANCE_PARTAGE_XP: u32 = 20;

/// Les quatre éléments, dans l'ordre où la molette les fait défiler.
pub const ELEMENTS: [Element; 4] = [Element::Feu, Element::Eau, Element::Terre, Element::Glace];

/// Le point visé par la souris, en cases (avec des décimales : on peut viser entre deux cases).
/// La case (x, y) va de `x` à `x + 1`.
#[derive(Clone, Copy)]
pub struct Visee {
    pub x: f32,
    pub y: f32,
}

/// Un sortilège du héros, en vol.
pub struct Sort {
    /// Position actuelle, en cases.
    pub x: f32,
    pub y: f32,
    /// Direction du vol (longueur 1).
    pub dx: f32,
    pub dy: f32,
    /// Distance qu'il peut encore parcourir, en cases.
    reste: f32,
    force: u32,
    pub element: Element,
    /// Le héros qui l'a lancé : c'est lui qui gagnera l'xp.
    lanceur: Personnage,
}

impl Sort {
    /// Un sort reçu de l'hôte : il sert seulement à être dessiné chez l'invité.
    pub fn a_dessiner(x: f32, y: f32, dx: f32, dy: f32, element: Element, lanceur: Personnage) -> Sort {
        Sort { x, y, dx, dy, reste: 0.0, force: 0, element, lanceur }
    }
}

/// Ce qui se trouve sur une case et peut recevoir un coup.
enum Cible {
    Monstre(usize),
    Animal(usize),
    Boss,
}

/// Un coup d'ennemi au contact, pour l'animation.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Coup {
    /// Épée, dague : un coup de taille.
    Lame,
    /// Massue du géant : un coup lourd qui fait trembler le sol.
    Massue,
    Griffes,
    Crocs,
    Poing,
}

/// Ce qu'un ennemi lance de loin.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tir {
    /// Sorcière.
    BouleMagique,
    /// Dragon.
    BouleDeFeu,
    /// Maëlys.
    Epines,
    /// Pimprenelle.
    Glace,
    /// Le cochon-mouton.
    Boulette,
}

/// Comment un monstre attaque.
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

/// Un projectile ennemi en vol : il va tout droit vers la case où était le héros
/// au moment du tir, et s'arrête sur un obstacle.
pub struct Projectile {
    /// Position actuelle, en cases.
    pub x: f32,
    pub y: f32,
    /// Direction du vol (longueur 1).
    pub dx: f32,
    pub dy: f32,
    /// Distance qu'il peut encore parcourir, en cases.
    reste: f32,
    force: u32,
    element: Element,
    pub tir: Tir,
    /// Qui l'a lancé (pour le message de blessure).
    nom: &'static str,
}

impl Projectile {
    /// Un projectile reçu de l'hôte, seulement à dessiner.
    pub fn a_dessiner(x: f32, y: f32, dx: f32, dy: f32, tir: Tir) -> Projectile {
        Projectile { x, y, dx, dy, reste: 0.0, force: 0, element: Element::Feu, tir, nom: "" }
    }
}

/// Un coup au corps à corps en train d'être armé : il tombe sur la case visée au bout
/// de `PREPARATION_COUP` secondes, et rate si le héros n'y est plus.
pub struct CoupArme {
    /// La case de l'attaquant (il ne bouge pas pendant qu'il arme).
    pub de: Position,
    /// La case où était le héros quand le coup a été armé.
    pub cible: Position,
    pub coup: Coup,
    /// Secondes depuis le début de la préparation.
    pub age: f32,
    force: u32,
    element: Element,
    /// Qui frappe (pour le message de blessure).
    nom: String,
}

impl CoupArme {
    /// Un coup reçu de l'hôte, seulement à dessiner.
    pub fn a_dessiner(de: Position, cible: Position, coup: Coup, age: f32) -> CoupArme {
        CoupArme { de, cible, coup, age, force: 0, element: Element::Feu, nom: String::new() }
    }
}

/// Le jet de flammes de Brieuc : le cône s'allume, puis brûle.
pub struct Souffle {
    /// La case de Brieuc, d'où part le cône.
    pub origine: Position,
    /// Direction du jet (longueur 1).
    pub dx: f32,
    pub dy: f32,
    /// Longueur du cône, en cases.
    pub portee: u32,
    /// Secondes depuis le début (préparation comprise).
    pub age: f32,
    force: u32,
    element: Element,
    /// Les flammes ont-elles déjà touché (une seule fois par jet) ?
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
        // l'angle entre la case et la direction du jet
        let cosinus = (vx * self.dx + vy * self.dy) / longueur;
        cosinus >= OUVERTURE_SOUFFLE.cos()
    }

    /// Les flammes sont-elles parties (après la préparation) ?
    pub fn brule(&self) -> bool {
        self.age >= PREPARATION_SOUFFLE
    }
}

/// Fait avancer le combat de `dt` secondes : recharge et régénération des héros,
/// vol des sortilèges, attaques des ennemis. Renvoie ce qui est arrivé au héros ;
/// ce qui est arrivé au compagnon est rangé dans ses `evenements`.
pub fn avancer_combat(partie: &mut Partie, dt: f32) -> Vec<Evenement> {
    // plus personne n'est debout : tout attend une réapparition
    if partie.heros_est_mort() && !partie.compagnon_vivant() {
        return std::mem::take(&mut partie.evenements);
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
        regenerer(&mut monstre.competences, dt);
    }
    for animal in partie.animaux.iter_mut() {
        if let Some(competences) = &mut animal.competences {
            regenerer(competences, dt);
        }
    }
    // un boss vaincu ne revient pas à la vie
    if partie.boss.competences.pv > 0.0 {
        regenerer(&mut partie.boss.competences, dt);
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
    // l'xp partagée d'un ennemi vaincu par le compagnon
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
    regenerer(&mut partie.heros.competences, dt);
}

/// Chez l'invité : fait glisser ce qui vole entre deux états reçus de l'hôte. Personne n'est
/// blessé ici, c'est l'hôte qui décide.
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

/// Blesse chaque héros vivant dont la case vérifie `touche`. Renvoie `true` si quelqu'un est touché.
/// La blessure du héros va dans `evenements`, celle du compagnon dans les siens.
fn blesser(partie: &mut Partie, evenements: &mut Vec<Evenement>, touche: &dyn Fn(Position) -> bool, nom: &str, force: u32, element: Element) -> bool {
    let mut quelqu_un = false;
    if let Some(blessure) = blesser_le_heros(partie, touche, nom, force, element) {
        evenements.push(blessure);
        quelqu_un = true;
    }
    if partie.compagnon.is_some() {
        partie.changer_de_point_de_vue();
        if let Some(blessure) = blesser_le_heros(partie, touche, nom, force, element) {
            partie.evenements.push(blessure);
            quelqu_un = true;
        }
        partie.changer_de_point_de_vue();
    }
    quelqu_un
}

/// Blesse le héros s'il est vivant et que sa case vérifie `touche`.
fn blesser_le_heros(partie: &mut Partie, touche: &dyn Fn(Position) -> bool, nom: &str, force: u32, element: Element) -> Option<Evenement> {
    if partie.heros_est_mort() || !touche(partie.heros.position) {
        return None;
    }
    let perte = degats(force, Some(element), partie.heros.competences.element, partie.heros.defense_totale());
    partie.heros.competences.pv -= perte;
    Some(Evenement::HerosBlesse(nom.to_string(), perte))
}

/// Rend des PV selon la régénération, sans dépasser les PV maximum.
fn regenerer(competences: &mut Competences, dt: f32) {
    let gain = competences.regeneration as f32 * dt;
    competences.pv = (competences.pv + gain).min(competences.pv_max);
}

/// Fait défiler l'élément des sortilèges (molette) : `sens` vaut 1 (suivant) ou -1 (précédent).
pub fn changer_element(partie: &mut Partie, sens: i32) -> Evenement {
    let actuel = numero_element(&partie.element_sort) as i32;
    let nombre = ELEMENTS.len() as i32;
    // rem_euclid : un reste toujours positif, même pour -1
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

/// Coup d'arme (clic gauche) vers le point visé : touche le premier ennemi
/// dans la direction de la souris, à 1 case (3 avec la lance).
pub fn frapper(partie: &mut Partie, visee: Visee) -> Evenement {
    if partie.recharge_heros > 0.0 {
        return Evenement::PasPret;
    }
    let (dx, dy) = match direction(partie.heros.position, visee) {
        Some(d) => d,
        None => return Evenement::CoupDansLeVide,
    };
    partie.recharge_heros = delai(RYTHME_HEROS, partie.heros.vitesse_attaque_totale());

    let bonus = match &partie.heros.inventaire.arme {
        Some(arme) => arme.bonus_portee(),
        None => 0,
    };
    let force = partie.heros.force_totale();
    for pas in 1..=ALLONGE + bonus {
        let case = case_sur_la_ligne(partie.heros.position, dx, dy, pas as f32);
        if let Some(cible) = cible_en(partie, case) {
            // une arme n'a pas d'élément : dégâts neutres
            return toucher(partie, cible, force, None);
        }
    }
    Evenement::CoupDansLeVide
}

/// Sortilège (clic droit) vers le point visé : il part du héros et vole
/// jusqu'à sa portée, avec l'élément choisi à la molette.
pub fn lancer_sort(partie: &mut Partie, visee: Visee) -> Evenement {
    if partie.recharge_heros > 0.0 {
        return Evenement::PasPret;
    }
    let (dx, dy) = match direction(partie.heros.position, visee) {
        Some(d) => d,
        None => return Evenement::CoupDansLeVide,
    };
    partie.recharge_heros = delai(RYTHME_HEROS, partie.heros.vitesse_attaque_totale());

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

/// Dégâts d'un coup : force / 4, multipliée par l'élément (x1.5, x1 ou x0.5),
/// puis réduite par la défense (1 % de moins par point de défense).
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

/// Combien de temps un ennemi garde sa pose d'attaque, en secondes.
const DUREE_POSE_D_ATTAQUE: f32 = 0.5;

/// Vrai juste après une attaque du monstre (pour l'afficher dans sa pose d'attaque).
pub fn vient_d_attaquer(monstre: &Monstre) -> bool {
    let attente = delai(RYTHME_ENNEMIS, monstre.competences.vitesse_attaque);
    monstre.recharge > attente - DUREE_POSE_D_ATTAQUE
}

/// Direction (de longueur 1) du centre de la case `depuis` vers le point visé.
/// `None` si on vise le héros lui-même.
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
/// Il passe au-dessus de l'eau, de la lave, des rivières, des clôtures et des lampadaires.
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
    match cible {
        Cible::Monstre(index) => {
            let monstre = &mut partie.monstres[index];
            let c = &mut monstre.competences;
            let perte = degats(force, element, c.element, c.defense);
            c.pv -= perte;
            let nom = monstre.type_monstre.nom().to_string();
            if c.pv > 0.0 {
                return Evenement::Touche(nom, perte, monstre.position);
            }
            let xp = monstre.xp;
            partie.monstres.remove(index);
            victoire(partie, nom, xp)
        }
        Cible::Animal(index) => {
            let animal = &mut partie.animaux[index];
            let position = animal.position;
            let nom = animal.espece.nom().to_string();
            let xp = animal.xp().unwrap_or(0);
            // un animal passif n'a pas de stats de combat : il ne perd rien
            let c = match &mut animal.competences {
                Some(c) => c,
                None => return Evenement::AnimalPassif(nom),
            };
            let perte = degats(force, element, c.element, c.defense);
            c.pv -= perte;
            if c.pv > 0.0 {
                return Evenement::Touche(nom, perte, position);
            }
            partie.animaux.remove(index);
            victoire(partie, nom, xp)
        }
        Cible::Boss => {
            let boss = &mut partie.boss;
            let c = &mut boss.competences;
            let perte = degats(force, element, c.element, c.defense);
            c.pv -= perte;
            if c.pv > 0.0 {
                return Evenement::Touche(boss.nom.clone(), perte, boss.position);
            }
            // il reste dans `partie.boss`, mais `boss_en` ne le trouve plus
            let (nom, xp) = (boss.nom.clone(), boss.xp);
            victoire(partie, nom, xp)
        }
    }
}

/// Le héros gagne l'xp de l'ennemi vaincu ; son compagnon aussi, s'il se bat à côté.
fn victoire(partie: &mut Partie, nom: String, xp: u32) -> Evenement {
    let heros = partie.heros.position;
    if let Some(compagnon) = &mut partie.compagnon {
        if compagnon.heros.competences.pv > 0.0 && distance(compagnon.heros.position, heros) <= DISTANCE_PARTAGE_XP {
            let niveaux = compagnon.heros.gagner_xp(xp);
            compagnon.evenements.push(Evenement::Vaincu(nom.clone(), xp, niveaux));
        }
    }
    let niveaux = partie.heros.gagner_xp(xp);
    Evenement::Vaincu(nom, xp, niveaux)
}

/// Fait voler les sortilèges. Un sortilège s'arrête sur la première cible,
/// sur un obstacle, ou au bout de sa portée.
fn avancer_sorts(partie: &mut Partie, dt: f32) -> Vec<Evenement> {
    let mut evenements = Vec::new();
    let mut index = 0;
    while index < partie.sorts.len() {
        let sort = &mut partie.sorts[index];
        // au plus 0,5 case par image (dt <= 0,05 s) : il ne saute pas de case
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
                    // le sort du compagnon : c'est lui qui touche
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

/// Chaque ennemi attaque le héros quand il est à sa portée, au rythme de sa vitesse d'attaque :
/// au contact, il arme un coup sur la case du héros (voir `avancer_coups`) ; de loin, un
/// projectile part (s'il n'y a pas d'obstacle entre eux). Brieuc arme son poing au contact,
/// et crache un jet de flammes de loin. Aucune attaque ne blesse ici : elles partent seulement.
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
                continue; // il attend d'avoir le héros en vue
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
        // seuls les animaux agressifs ont des stats de combat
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

    // Brieuc attend la fin de son jet de flammes avant d'attaquer de nouveau
    if partie.boss_en(partie.boss.position).is_some() && partie.souffle.is_none() {
        let heros = partie.heros_le_plus_proche(partie.boss.position);
        let boss = &mut partie.boss;
        boss.recharge = (boss.recharge - dt).max(0.0);
        if boss.recharge <= 0.0 {
            // on copie l'attaque : `boss` sera modifié juste après
            let attaque = boss.attaque_a(distance(boss.position, heros)).map(|a| (a.nom, a.portee, a.force));
            if let Some((nom_attaque, portee, force)) = attaque {
                let c = &boss.competences;
                let element = c.element;
                boss.recharge = delai(RYTHME_ENNEMIS, c.vitesse_attaque);
                if portee <= 1 {
                    // une attaque de portée 1 se donne au contact (le Poing de fer)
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
                    // de plus loin : le jet de flammes, dans la direction du héros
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

/// Fait tomber les coups armés au bout de leur préparation : ils blessent le héros s'il est
/// resté sur la case visée. Un attaquant vaincu entre-temps ne frappe pas.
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
        blesser(partie, &mut evenements, &|p| p == coup.cible, &coup.nom, coup.force, coup.element);
    }
    evenements
}

/// Fait voler les projectiles ennemis : ils blessent le héros s'ils entrent sur sa case,
/// et disparaissent sur un obstacle ou au bout de leur course.
fn avancer_projectiles(partie: &mut Partie, dt: f32) -> Vec<Evenement> {
    let mut evenements = Vec::new();
    let mut index = 0;
    while index < partie.projectiles.len() {
        let projectile = &mut partie.projectiles[index];
        let depart = Position { x: projectile.x.floor() as i32, y: projectile.y.floor() as i32 };
        // au plus 0,35 case par image (dt <= 0,05 s) : il ne saute pas de case
        let avance = (VITESSE_PROJECTILE * dt).min(projectile.reste);
        projectile.x += projectile.dx * avance;
        projectile.y += projectile.dy * avance;
        projectile.reste -= avance;
        let case = Position { x: projectile.x.floor() as i32, y: projectile.y.floor() as i32 };
        let (force, element, nom, au_bout) = (projectile.force, projectile.element, projectile.nom, projectile.reste <= 0.0);

        if blesser(partie, &mut evenements, &|p| p == case, nom, force, element) {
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

/// Fait avancer le jet de flammes de Brieuc : après la préparation, il brûle le héros
/// une fois s'il est dans le cône, puis s'éteint.
fn avancer_souffle(partie: &mut Partie, dt: f32) -> Vec<Evenement> {
    let mut evenements = Vec::new();
    // on le sort de la partie le temps de brûler, et on le remet s'il n'est pas fini
    let mut souffle = match partie.souffle.take() {
        Some(souffle) => souffle,
        None => return evenements,
    };
    souffle.age += dt;
    if souffle.brule() && !souffle.a_brule {
        souffle.a_brule = true;
        let nom = format!("{} (Souffle de feu)", partie.boss.nom);
        blesser(partie, &mut evenements, &|p| souffle.contient(p), &nom, souffle.force, souffle.element);
    }
    if souffle.age < DUREE_SOUFFLE {
        partie.souffle = Some(souffle);
    }
    evenements
}

/// Le héros tombe à 0 PV : il reste sur place jusqu'à ce que le joueur le fasse
/// réapparaître (`Action::Reapparaitre`).
fn mourir(partie: &mut Partie) -> Evenement {
    partie.heros.competences.pv = 0.0;
    if partie.compagnon_vivant() {
        return Evenement::HerosMort; // le combat continue sans lui
    }
    partie.sorts.clear();
    partie.projectiles.clear();
    partie.coups_armes.clear();
    partie.souffle = None;
    Evenement::HerosMort
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mode_de_jeu::deplacement::{deplacer_mobs, Action, Direction};
    use crate::mode_de_jeu::parties::{Lieu, Personnage};
    use crate::monde::biomes::Biome;
    use crate::personnages::animaux::{Animal, Espece};
    use crate::personnages::monstre::{Monstre, TypeMonstre};

    /// Une partie sans personne autour du héros, posé sur une case d'herbe dégagée.
    fn partie_vide() -> Partie {
        let mut partie = Partie::new(Personnage::Martin);
        partie.monstres.clear();
        partie.animaux.clear();
        partie.pnjs.clear();
        partie.heros.position = Position { x: 1000, y: 1000 }; // loin de Brieuc
        let carte = &partie.carte;
        'recherche: for y in 5..carte.hauteur() as i32 - 5 {
            for x in 5..carte.largeur() as i32 - 5 {
                let mut libre = true;
                for dy in -5..=5 {
                    for dx in -5..=5 {
                        let p = Position { x: x + dx, y: y + dy };
                        if carte.case(p) != Some(Case::Herbe) {
                            libre = false;
                        }
                    }
                }
                if libre {
                    partie.heros.position = Position { x, y };
                    break 'recherche;
                }
            }
        }
        partie
    }

    /// Le centre de la case à (dx, dy) du héros : ce que viserait la souris.
    fn viser(h: Position, dx: i32, dy: i32) -> Visee {
        Visee { x: (h.x + dx) as f32 + 0.5, y: (h.y + dy) as f32 + 0.5 }
    }

    #[test]
    fn l_element_et_la_defense_changent_les_degats() {
        assert_eq!(degats(100, None, Element::Feu, 0), 25.0);
        assert_eq!(degats(100, Some(Element::Eau), Element::Feu, 0), 37.5); // fort
        assert_eq!(degats(100, Some(Element::Feu), Element::Eau, 0), 12.5); // faible
        assert_eq!(degats(100, None, Element::Feu, 20), 20.0);
        // la défense est plafonnée : on prend toujours un peu
        assert!(degats(100, None, Element::Feu, 500) > 0.0);
    }

    #[test]
    fn le_coup_d_arme_part_vers_la_souris() {
        let mut partie = partie_vide();
        let h = partie.heros.position;
        let gauche = Position { x: h.x - 1, y: h.y };
        partie.monstres.push(Monstre::new(TypeMonstre::Gobelin, Biome::Foret, gauche));
        let pv = partie.monstres[0].competences.pv;
        // on vise à droite : rien
        assert!(matches!(frapper(&mut partie, viser(h, 3, 0)), Evenement::CoupDansLeVide));
        // on vise à gauche (après la recharge) : touché
        partie.recharge_heros = 0.0;
        assert!(matches!(frapper(&mut partie, viser(h, -3, 0)), Evenement::Touche(_, _, _)));
        assert!(partie.monstres[0].competences.pv < pv);
        // tout de suite après : pas prêt
        assert!(matches!(frapper(&mut partie, viser(h, -3, 0)), Evenement::PasPret));
    }

    #[test]
    fn le_sort_vole_jusqu_a_sa_portee() {
        let mut partie = partie_vide();
        let h = partie.heros.position;
        let portee = partie.heros.competences.portee as i32;
        let loin = Position { x: h.x + portee + 1, y: h.y };
        let pres = Position { x: h.x, y: h.y + portee };
        partie.monstres.push(Monstre::new(TypeMonstre::Gobelin, Biome::Foret, loin));
        partie.monstres.push(Monstre::new(TypeMonstre::Gobelin, Biome::Foret, pres));
        let pv = partie.monstres[0].competences.pv;

        // trop loin : le sort s'éteint avant
        lancer_sort(&mut partie, viser(h, 1, 0));
        for _ in 0..100 {
            avancer_sorts(&mut partie, 0.05);
        }
        assert!(partie.sorts.is_empty());
        assert_eq!(partie.monstres[0].competences.pv, pv);

        // à la portée, vers le bas : touché
        partie.recharge_heros = 0.0;
        lancer_sort(&mut partie, viser(h, 0, 1));
        let mut touche = false;
        for _ in 0..100 {
            for evenement in avancer_sorts(&mut partie, 0.05) {
                touche |= matches!(evenement, Evenement::Touche(_, _, _));
            }
        }
        assert!(touche);
        assert!(partie.monstres[1].competences.pv < pv);
    }

    #[test]
    fn un_animal_passif_ne_perd_pas_de_pv() {
        let mut partie = partie_vide();
        let h = partie.heros.position;
        partie.animaux.push(Animal::new(Espece::Mouton, Position { x: h.x + 1, y: h.y }));
        match frapper(&mut partie, viser(h, 1, 0)) {
            Evenement::AnimalPassif(nom) => assert_eq!(nom, "Mouton"),
            _ => panic!("le mouton aurait dû être touché sans dégâts"),
        }
        assert_eq!(partie.animaux.len(), 1);
    }

    #[test]
    fn vaincre_un_monstre_donne_son_xp() {
        let mut partie = partie_vide();
        let h = partie.heros.position;
        partie.monstres.push(Monstre::new(TypeMonstre::Squelette, Biome::Foret, Position { x: h.x, y: h.y - 1 }));
        let mut vaincu = false;
        for _ in 0..50 {
            partie.recharge_heros = 0.0;
            if let Evenement::Vaincu(_, xp, _) = frapper(&mut partie, viser(h, 0, -1)) {
                assert_eq!(xp, 15);
                vaincu = true;
                break;
            }
        }
        assert!(vaincu);
        assert!(partie.monstres.is_empty());
        assert_eq!(partie.heros.xp, 15);
    }

    #[test]
    fn les_mechants_frappent_seulement_de_pres() {
        let mut partie = partie_vide();
        let h = partie.heros.position;
        partie.animaux.push(Animal::new(Espece::Loup, Position { x: h.x + 3, y: h.y }));
        partie.animaux.push(Animal::new(Espece::Vache, Position { x: h.x - 1, y: h.y }));
        let pv = partie.heros.competences.pv;
        laisser_passer(&mut partie, 1.0);
        assert_eq!(partie.heros.competences.pv, pv); // loup trop loin, vache passive
        assert!(partie.coups_armes.is_empty());
        partie.animaux[0].position = Position { x: h.x + 1, y: h.y + 1 };
        let evenements = laisser_passer(&mut partie, PREPARATION_COUP + 0.05);
        assert!(matches!(&evenements[..], [Evenement::EnnemiFrappe(_, _, Coup::Griffes), Evenement::HerosBlesse(nom, _)] if nom == "Loup"));
        assert!(partie.heros.competences.pv < pv);
    }

    #[test]
    fn la_molette_fait_tourner_les_elements() {
        let mut partie = partie_vide();
        assert_eq!(numero_element(&partie.element_sort), 0); // Feu
        changer_element(&mut partie, -1);
        assert_eq!(numero_element(&partie.element_sort), 3); // Glace
        changer_element(&mut partie, 1);
        changer_element(&mut partie, 1);
        assert_eq!(numero_element(&partie.element_sort), 1); // Eau
        // le sort part avec l'élément choisi
        let h = partie.heros.position;
        lancer_sort(&mut partie, viser(h, 1, 0));
        assert_eq!(numero_element(&partie.sorts[0].element), 1);
    }

    #[test]
    fn un_monstre_blesse_se_regenere_sans_depasser_son_maximum() {
        let mut partie = partie_vide();
        partie.monstres.push(Monstre::new(TypeMonstre::Dragon, Biome::Foret, Position { x: 0, y: 0 }));
        let max = partie.monstres[0].competences.pv_max;
        partie.monstres[0].competences.pv = max - 1.0;
        avancer_combat(&mut partie, 1.0);
        assert_eq!(partie.monstres[0].competences.pv, max);
    }

    #[test]
    fn a_zero_pv_le_heros_attend_puis_reapparait_a_sa_sauvegarde() {
        let mut partie = partie_vide();
        let sauvegarde = Position { x: 100, y: 100 };
        partie.point_de_reapparition = sauvegarde;
        let sac = partie.heros.inventaire.sac.len();
        partie.entrer_dans_la_tour(1);
        partie.heros.competences.pv = 0.5;
        let ici = Position { x: 7, y: 6 };
        partie.heros.position = ici;
        // un squelette au contact (Pimprenelle, elle, tire de loin)
        partie.monstres.push(Monstre::new(TypeMonstre::Squelette, Biome::Foret, Position { x: 7, y: 7 }));
        let evenements = laisser_passer(&mut partie, PREPARATION_COUP + 0.05);
        assert!(evenements.iter().any(|e| matches!(e, Evenement::HerosMort)));
        // la partie attend : le héros est toujours dans la tour, sans PV, et ne bouge plus
        assert!(partie.heros_est_mort());
        assert_eq!(partie.lieu(), Lieu::Tour(1));
        assert!(avancer_combat(&mut partie, 1.0).is_empty());
        assert!(matches!(partie.executer(Action::Bouger(Direction::Bas)), Some(Evenement::PasPret)));
        assert_eq!(partie.heros.position, ici);
        // le joueur valide : retour au point de sauvegarde, avec tout son sac
        assert!(matches!(partie.executer(Action::Reapparaitre), Some(Evenement::Reapparition)));
        assert_eq!(partie.lieu(), Lieu::Monde);
        assert_eq!(partie.heros.position, sauvegarde);
        assert_eq!(partie.heros.competences.pv, partie.heros.competences.pv_max);
        assert_eq!(partie.heros.inventaire.sac.len(), sac);
    }

    /// Fait avancer le combat pendant `secondes`, par petites images ; renvoie tous les événements.
    fn laisser_passer(partie: &mut Partie, secondes: f32) -> Vec<Evenement> {
        let mut evenements = Vec::new();
        let mut temps = 0.0;
        while temps < secondes {
            evenements.append(&mut avancer_combat(partie, 0.02));
            temps += 0.02;
        }
        evenements
    }

    fn blesse(evenements: &[Evenement]) -> bool {
        evenements.iter().any(|e| matches!(e, Evenement::HerosBlesse(..)))
    }

    #[test]
    fn le_squelette_arme_son_coup_et_frappe_si_on_reste_la() {
        let mut partie = partie_vide();
        let h = partie.heros.position;
        partie.monstres.push(Monstre::new(TypeMonstre::Squelette, Biome::Foret, Position { x: h.x + 1, y: h.y }));
        // il arme son coup : rien ne tombe encore
        let evenements = avancer_combat(&mut partie, 0.01);
        assert!(evenements.is_empty());
        assert_eq!(partie.coups_armes.len(), 1);
        assert!(partie.projectiles.is_empty());
        // le héros reste sur sa case : la lame tombe
        let evenements = laisser_passer(&mut partie, PREPARATION_COUP);
        assert!(evenements.iter().any(|e| matches!(e, Evenement::EnnemiFrappe(_, _, Coup::Lame))));
        assert!(blesse(&evenements));
        assert!(partie.coups_armes.is_empty());
    }

    #[test]
    fn on_esquive_un_coup_au_corps_a_corps_en_quittant_sa_case() {
        let mut partie = partie_vide();
        let h = partie.heros.position;
        partie.monstres.push(Monstre::new(TypeMonstre::Geant, Biome::Foret, Position { x: h.x + 1, y: h.y }));
        avancer_combat(&mut partie, 0.01);
        // un pas de côté pendant la préparation, en restant au contact du géant
        partie.heros.position = Position { x: h.x, y: h.y + 1 };
        let evenements = laisser_passer(&mut partie, PREPARATION_COUP);
        assert!(evenements.iter().any(|e| matches!(e, Evenement::EnnemiFrappe(_, _, Coup::Massue))));
        assert!(!blesse(&evenements));
        // pendant qu'il arme, il ne bouge pas
        partie.heros.position = Position { x: h.x - 3, y: h.y };
        avancer_combat(&mut partie, 0.01);
        assert!(partie.coups_armes.is_empty()); // trop loin pour un nouveau coup
    }

    #[test]
    fn un_ennemi_vaincu_pendant_qu_il_arme_ne_frappe_pas() {
        let mut partie = partie_vide();
        let h = partie.heros.position;
        partie.monstres.push(Monstre::new(TypeMonstre::Gobelin, Biome::Foret, Position { x: h.x + 1, y: h.y }));
        avancer_combat(&mut partie, 0.01);
        partie.monstres.clear();
        let evenements = laisser_passer(&mut partie, PREPARATION_COUP);
        assert!(evenements.is_empty());
        assert!(partie.coups_armes.is_empty());
    }

    #[test]
    fn le_loup_ne_bouge_pas_pendant_qu_il_arme() {
        let mut partie = partie_vide();
        let h = partie.heros.position;
        let loup = Position { x: h.x + 1, y: h.y };
        partie.animaux.push(Animal::new(Espece::Loup, loup));
        avancer_combat(&mut partie, 0.01);
        partie.heros.position = Position { x: h.x - 1, y: h.y };
        deplacer_mobs(&mut partie);
        assert_eq!(partie.animaux[0].position, loup);
    }

    #[test]
    fn le_cochon_mouton_tire_dans_toute_la_salle() {
        let mut partie = partie_vide();
        partie.entrer_dans_la_tour(1); // la tour de Pimprenelle
        partie.monstres.retain(|m| matches!(m.type_monstre, TypeMonstre::CochonMouton));
        assert_eq!(partie.monstres.len(), 1);
        // le héros reste à l'entrée, à 6 cases : le cochon-mouton tire quand même
        partie.heros.position = crate::monde::interieurs::ARRIVEE;
        avancer_combat(&mut partie, 0.01);
        assert_eq!(partie.projectiles.len(), 1);
        assert!(matches!(partie.projectiles[0].tir, Tir::Boulette));
    }

    #[test]
    fn la_sorciere_tire_un_projectile_qu_on_peut_esquiver() {
        let mut partie = partie_vide();
        let h = partie.heros.position;
        partie.monstres.push(Monstre::new(TypeMonstre::Sorciere, Biome::Foret, Position { x: h.x + 3, y: h.y }));
        assert!(!vient_d_attaquer(&partie.monstres[0]));
        // le tir part, mais ne touche pas tout de suite
        let evenements = avancer_combat(&mut partie, 0.01);
        assert!(!blesse(&evenements));
        assert_eq!(partie.projectiles.len(), 1);
        assert!(matches!(partie.projectiles[0].tir, Tir::BouleMagique));
        assert!(vient_d_attaquer(&partie.monstres[0]));
        // le héros reste là : la boule arrive et le blesse
        assert!(blesse(&laisser_passer(&mut partie, 0.5)));

        // un autre tir ; cette fois, le héros fait un pas de côté
        let mut partie = partie_vide();
        partie.monstres.push(Monstre::new(TypeMonstre::Sorciere, Biome::Foret, Position { x: h.x + 3, y: h.y }));
        avancer_combat(&mut partie, 0.01);
        partie.heros.position = Position { x: h.x, y: h.y + 1 };
        partie.monstres[0].recharge = 10.0; // elle ne retire pas
        assert!(!blesse(&laisser_passer(&mut partie, 0.6)));
        assert!(partie.projectiles.is_empty());
    }

    #[test]
    fn le_squelette_poursuit_le_heros_et_la_sorciere_garde_ses_distances() {
        let mut partie = partie_vide();
        let h = partie.heros.position;
        partie.monstres.push(Monstre::new(TypeMonstre::Squelette, Biome::Foret, Position { x: h.x + 4, y: h.y }));
        deplacer_mobs(&mut partie);
        assert_eq!(distance(partie.monstres[0].position, h), 3);

        // la sorcière au contact recule ; à bonne distance, elle reste
        let mut partie = partie_vide();
        partie.monstres.push(Monstre::new(TypeMonstre::Sorciere, Biome::Foret, Position { x: h.x + 1, y: h.y }));
        deplacer_mobs(&mut partie);
        assert_eq!(distance(partie.monstres[0].position, h), 2);
        let place = partie.monstres[0].position;
        deplacer_mobs(&mut partie);
        assert_eq!(partie.monstres[0].position, place);
    }

    #[test]
    fn le_loup_ne_s_approche_qu_a_trois_cases() {
        let mut partie = partie_vide();
        let h = partie.heros.position;
        partie.animaux.push(Animal::new(Espece::Loup, Position { x: h.x + 3, y: h.y }));
        deplacer_mobs(&mut partie);
        assert_eq!(distance(partie.animaux[0].position, h), 2);
    }

    #[test]
    fn le_jet_de_flammes_de_brieuc_brule_ceux_qui_restent_dans_le_cone() {
        let mut partie = partie_vide();
        partie.entrer_dans_l_arene();
        let boss = partie.boss.position;
        // à deux cases sous Brieuc : il prépare son jet de flammes
        partie.heros.position = Position { x: boss.x, y: boss.y + 2 };
        let evenements = avancer_combat(&mut partie, 0.01);
        assert!(!blesse(&evenements));
        assert!(partie.souffle.as_ref().is_some_and(|s| s.contient(Position { x: boss.x, y: boss.y + 2 })));
        // le héros reste dans le cône : il brûle
        assert!(blesse(&laisser_passer(&mut partie, PREPARATION_SOUFFLE + 0.05)));

        // cette fois, il s'écarte pendant la préparation
        let mut partie = partie_vide();
        partie.entrer_dans_l_arene();
        partie.heros.position = Position { x: boss.x, y: boss.y + 2 };
        avancer_combat(&mut partie, 0.01);
        partie.heros.position = Position { x: boss.x + 3, y: boss.y - 3 };
        assert!(!blesse(&laisser_passer(&mut partie, DUREE_SOUFFLE)));
        assert!(partie.souffle.is_none());
    }

    /// Hugo rejoint la partie, à (dx, dy) du héros.
    fn inviter_hugo(partie: &mut Partie, dx: i32, dy: i32) {
        let h = partie.heros.position;
        let place = Position { x: h.x + dx, y: h.y + dy };
        partie.accueillir(Personnage::Hugo, crate::personnages::heros::Heros::new("Hugo", Element::Feu, place));
    }

    fn pv_de_hugo(partie: &Partie) -> f32 {
        partie.compagnon.as_ref().expect("Hugo est là").heros.competences.pv
    }

    #[test]
    fn a_deux_l_ennemi_vise_le_heros_le_plus_proche() {
        let mut partie = partie_vide();
        inviter_hugo(&mut partie, 4, 0);
        let h = partie.heros.position;
        partie.monstres.push(Monstre::new(TypeMonstre::Squelette, Biome::Foret, Position { x: h.x + 5, y: h.y }));
        let pv = partie.heros.competences.pv;
        let mes_evenements = laisser_passer(&mut partie, PREPARATION_COUP + 0.05);
        assert_eq!(partie.heros.competences.pv, pv);
        assert!(!blesse(&mes_evenements));
        assert!(pv_de_hugo(&partie) < 100.0);
        let compagnon = partie.compagnon.as_ref().expect("Hugo est là");
        assert!(blesse(&compagnon.evenements));
    }

    #[test]
    fn a_deux_l_xp_est_partagee_et_le_sort_du_compagnon_est_a_lui() {
        let mut partie = partie_vide();
        inviter_hugo(&mut partie, 1, 0);
        let h = partie.heros.position;
        let mut squelette = Monstre::new(TypeMonstre::Squelette, Biome::Foret, Position { x: h.x + 3, y: h.y });
        squelette.competences.pv = 1.0;
        partie.monstres.push(squelette);
        // Hugo lance un sort, puis on revient au point de vue de Martin
        partie.changer_de_point_de_vue();
        let visee = viser(h, 3, 0);
        assert!(matches!(partie.executer(Action::LancerSort(visee)), Some(Evenement::SortLance)));
        partie.changer_de_point_de_vue();
        assert_eq!(partie.recharge_heros, 0.0); // c'est Hugo qui recharge, pas Martin
        let evenements = laisser_passer(&mut partie, 0.5);
        assert!(partie.monstres.is_empty());
        assert_eq!(partie.heros.xp, 15);
        assert!(evenements.iter().any(|e| matches!(e, Evenement::Vaincu(..))));
        let compagnon = partie.compagnon.as_ref().expect("Hugo est là");
        assert_eq!(compagnon.heros.xp, 15);
        assert_eq!(compagnon.evenements.iter().filter(|e| matches!(e, Evenement::Vaincu(..))).count(), 1);
    }

    #[test]
    fn a_deux_le_combat_continue_quand_un_heros_tombe() {
        let mut partie = partie_vide();
        inviter_hugo(&mut partie, 1, 0);
        partie.entrer_dans_la_tour(1);
        let hugo = partie.compagnon.as_ref().expect("Hugo est là").heros.position;
        assert_eq!(distance(hugo, partie.heros.position), 1); // il a suivi
        partie.monstres.clear();
        partie.monstres.push(Monstre::new(TypeMonstre::Squelette, Biome::Foret, Position { x: 7, y: 7 }));
        partie.heros.position = Position { x: 7, y: 6 };
        partie.heros.competences.pv = 0.5;
        let evenements = laisser_passer(&mut partie, PREPARATION_COUP + 0.05);
        assert_eq!(evenements.iter().filter(|e| matches!(e, Evenement::HerosMort)).count(), 1);
        // un mort ne se régénère pas, et ne meurt pas deux fois
        let evenements = laisser_passer(&mut partie, 1.0);
        assert!(partie.heros_est_mort());
        assert!(!evenements.iter().any(|e| matches!(e, Evenement::HerosMort)));
        // Hugo est debout : on revient à l'entrée de la salle, sans le faire sortir
        assert!(matches!(partie.executer(Action::Reapparaitre), Some(Evenement::Reapparition)));
        assert_eq!(partie.lieu(), Lieu::Tour(1));
        assert!(!partie.heros_est_mort());
        assert!(!partie.compagnon_en(partie.heros.position));
    }
}
