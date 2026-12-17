//! Combat : le héros vise à la souris, les ennemis frappent quand il est à leur portée.
//!
//! Tout se compte en cases : l'affichage traduit la souris en un point visé (`Visee`).
//! - clic gauche : coup d'arme au corps à corps (plus loin avec la lance) ;
//! - clic droit : sortilège, qui vole jusqu'à la portée du héros.
//!
//! Les animaux passifs peuvent être touchés, mais ne perdent jamais de PV.

use crate::arsenal::competences::Competences;
use crate::arsenal::elements::{multiplicateur, Element};
use crate::mode_de_jeu::deplacement::{remettre_sur_la_carte, Evenement, Position};
use crate::mode_de_jeu::parties::Partie;
use crate::monde::carte::Case;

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
}

/// Ce qui se trouve sur une case et peut recevoir un coup.
enum Cible {
    Monstre(usize),
    Animal(usize),
    Boss,
}

/// Fait avancer le combat de `dt` secondes : recharge et régénération du héros,
/// vol des sortilèges, attaques des ennemis. Renvoie ce qui s'est passé.
pub fn avancer_combat(partie: &mut Partie, dt: f32) -> Vec<Evenement> {
    partie.recharge_heros = (partie.recharge_heros - dt).max(0.0);
    partie.heros.avancer_bonus(dt);
    regenerer(&mut partie.heros.competences, dt);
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
    evenements.append(&mut attaques_des_ennemis(partie, dt));
    evenements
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

/// Temps d'attente entre deux attaques, en secondes.
fn delai(rythme: f32, vitesse_attaque: u32) -> f32 {
    rythme / vitesse_attaque.max(1) as f32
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
/// Il passe au-dessus de l'eau, des rivières et des clôtures.
fn arrete_les_sorts(partie: &Partie, case: Position) -> bool {
    match partie.carte_actuelle().case(case) {
        Some(case) => {
            !case.est_praticable()
                && !matches!(case, Case::Eau | Case::Riviere | Case::Oasis | Case::Cloture)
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

/// Le héros gagne l'xp de l'ennemi vaincu.
fn victoire(partie: &mut Partie, nom: String, xp: u32) -> Evenement {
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

        if case != partie.heros.position {
            if let Some(cible) = cible_en(partie, case) {
                evenements.push(toucher(partie, cible, force, Some(element)));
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

/// Chaque monstre, animal agressif ou boss frappe le héros quand il est à sa portée,
/// au rythme de sa vitesse d'attaque. Si le héros tombe à 0 PV, il retourne au départ.
fn attaques_des_ennemis(partie: &mut Partie, dt: f32) -> Vec<Evenement> {
    let mut evenements = Vec::new();
    let heros = partie.heros.position;
    let element_heros = partie.heros.competences.element;
    let defense_heros = partie.heros.defense_totale();
    let mut pertes = 0.0;

    for monstre in partie.monstres.iter_mut() {
        monstre.recharge = (monstre.recharge - dt).max(0.0);
        let c = &monstre.competences;
        if monstre.recharge > 0.0 || distance(monstre.position, heros) > c.portee {
            continue;
        }
        monstre.recharge = delai(RYTHME_ENNEMIS, c.vitesse_attaque);
        let perte = degats(c.force, Some(c.element), element_heros, defense_heros);
        pertes += perte;
        evenements.push(Evenement::HerosBlesse(monstre.type_monstre.nom().to_string(), perte));
    }

    for animal in partie.animaux.iter_mut() {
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
        let perte = degats(c.force, Some(c.element), element_heros, defense_heros);
        pertes += perte;
        evenements.push(Evenement::HerosBlesse(animal.espece.nom().to_string(), perte));
    }

    if partie.boss_en(partie.boss.position).is_some() {
        let boss = &mut partie.boss;
        boss.recharge = (boss.recharge - dt).max(0.0);
        if boss.recharge <= 0.0 {
            if let Some(attaque) = boss.attaque_a(distance(boss.position, heros)) {
                let force = attaque.force;
                let nom = format!("{} ({})", boss.nom, attaque.nom);
                let c = &boss.competences;
                boss.recharge = delai(RYTHME_ENNEMIS, c.vitesse_attaque);
                let perte = degats(force, Some(c.element), element_heros, defense_heros);
                pertes += perte;
                evenements.push(Evenement::HerosBlesse(nom, perte));
            }
        }
    }

    partie.heros.competences.pv -= pertes;
    if partie.heros.competences.pv <= 0.0 {
        evenements.push(mourir(partie));
    }
    evenements
}

/// Le héros tombe : il laisse sa monture sur place, sort de la tour
/// et se réveille à son départ avec tous ses PV (il garde son niveau et son xp).
fn mourir(partie: &mut Partie) -> Evenement {
    if let Some(monture) = partie.heros.descendre() {
        let ici = partie.heros.position;
        remettre_sur_la_carte(partie, monture, ici);
    }
    partie.sortir_de_la_tour(); // ne fait rien si on est déjà dans le monde
    partie.sorts.clear();
    let depart = partie.personnage.depart(&partie.carte);
    partie.heros.position = depart;
    partie.heros.competences.pv = partie.heros.competences.pv_max;
    Evenement::HerosMort
}

#[cfg(test)]
mod tests {
    use super::*;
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
        attaques_des_ennemis(&mut partie, 0.1);
        assert_eq!(partie.heros.competences.pv, pv); // loup trop loin, vache passive
        partie.animaux[0].position = Position { x: h.x + 1, y: h.y + 1 };
        let evenements = attaques_des_ennemis(&mut partie, 0.1);
        assert!(matches!(&evenements[..], [Evenement::HerosBlesse(nom, _)] if nom == "Loup"));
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
    fn a_zero_pv_le_heros_revient_au_depart() {
        let mut partie = partie_vide();
        partie.entrer_dans_la_tour(1);
        partie.heros.competences.pv = 0.5;
        partie.heros.position = Position { x: 7, y: 4 }; // juste sous Pimprenelle
        let evenements = attaques_des_ennemis(&mut partie, 0.1);
        assert!(evenements.iter().any(|e| matches!(e, Evenement::HerosMort)));
        assert_eq!(partie.lieu(), Lieu::Monde);
        assert_eq!(partie.heros.position, Personnage::Martin.depart(&partie.carte));
        assert_eq!(partie.heros.competences.pv, partie.heros.competences.pv_max);
    }
}
