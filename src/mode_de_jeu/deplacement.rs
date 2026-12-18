use crate::arsenal::competences::Amelioration;
use crate::arsenal::inventaire::Equipement;
use crate::mode_de_jeu::combat::{distance, facon_d_attaquer, ligne_degagee, Coup, FaconDAttaquer, Visee};
use crate::mode_de_jeu::parties::{habitat_convient, Lieu, Partie};
use crate::monde::biomes::Biome;
use crate::monde::carte::Case;
use crate::personnages::animaux::{Animal, Espece};
use crate::personnages::boss::Boss;
use crate::personnages::entite::Bavard;
use crate::personnages::heros::Monture;
use crate::personnages::monstre::{Monstre, TypeMonstre};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Copy)]
pub enum Direction {
    Haut,
    Bas,
    Gauche,
    Droite,
}

pub const DIRECTIONS: [Direction; 4] = [
    Direction::Haut,
    Direction::Bas,
    Direction::Gauche,
    Direction::Droite,
];

impl Position {
    /// Renvoie la case voisine dans la direction donnée (elle peut être hors de la carte).
    pub fn voisine(&self, direction: Direction) -> Position {
        match direction {
            Direction::Haut => Position { x: self.x, y: self.y - 1 },
            Direction::Bas => Position { x: self.x, y: self.y + 1 },
            Direction::Gauche => Position { x: self.x - 1, y: self.y },
            Direction::Droite => Position { x: self.x + 1, y: self.y },
        }
    }
}

const CHANCE_DE_BOUGER: u32 = 5;
const DETECTION_MONSTRE: u32 = 7;
const DISTANCE_DE_TIR: u32 = 3;
const DETECTION_ANIMAL: u32 = 3;
const RAYON_CHEMIN: i32 = 10;

pub enum Action {
    Bouger(Direction),
    Interagir,
    Frapper(Visee),
    LancerSort(Visee),
    ChangerElement(i32),
    UtiliserObjet(usize),
    Retirer(Equipement),
    Ameliorer(Amelioration),
    Reapparaitre,
    Quitter,
}

#[derive(Clone)]
pub enum Butin {
    Rien,
    Gagne(String),
    SacPlein(String),
}

#[derive(Clone)]
pub enum Evenement {
    ADeplace,
    Bloque,
    Discussion(String, String),
    MatteoApparait,
    Combat(usize),
    MonteeMonture,
    DescenteMonture,
    MonteeImpossible,
    DescenteImpossible,
    EntreeMaison,
    SortieMaison,
    MontureALaPorte,
    CombatBoss(String),
    EntreeTour,
    SortieTour,
    EntreeArene,
    SortieArene,
    MonteeMathis,
    MathisCrie,
    PasPret,
    SortLance,
    CoupDansLeVide,
    Touche(String, f32, Position),
    AnimalPassif(String),
    Vaincu(String, u32, u32, Butin),
    EnnemiFrappe(Position, Position, Coup),
    HerosBlesse(String, f32),
    HerosMort,
    Reapparition,
    ElementChoisi,
    ObjetEquipe(String),
    ObjetRetire(String),
    PotionBue(String),
    InventaireImpossible(String),
    CompetenceAmelioree(Amelioration),
    AmeliorationImpossible(String),
}

/// Indique si on peut entrer sur cette case, à pied (`None`) ou avec la monture donnée.
pub fn case_franchissable(case: Case, monture: Option<&Espece>) -> bool {
    match monture {
        Some(espece) => match espece.biome() {
            Biome::Mer => habitat_convient(espece, case),
            Biome::Foret | Biome::Desert | Biome::Montagne => case.est_praticable(),
        },
        None => case.est_praticable(),
    }
}

/// Fait avancer le héros dans une direction : 1 case à pied, 2 cases sur une monture.
pub fn deplacer(partie: &mut Partie, direction: Direction) -> Evenement {
    let a_une_monture = partie.heros.monture.is_some();
    let sur_mathis = partie.heros.est_sur_mathis();
    let pas = if a_une_monture { 2 } else { 1 };

    let mut a_bouge = false;
    for _ in 0..pas {
        let cible = partie.heros.position.voisine(direction);
        let case = partie.carte_actuelle().case(cible);

        if case == Some(Case::Paillasson) {
            partie.sortir();
            return Evenement::SortieMaison;
        }
        if case == Some(Case::Maison) && matches!(direction, Direction::Haut) {
            if let Some(numero) = partie.carte.maison_a_la_porte(cible) {
                if a_bouge {
                    break;
                }
                if a_une_monture {
                    return Evenement::MontureALaPorte;
                }
                partie.entrer(Lieu::Maison(numero));
                return Evenement::EntreeMaison;
            }
        }
        if case == Some(Case::EntreeDonjon) {
            if a_bouge {
                break;
            }
            if a_une_monture && !sur_mathis {
                return Evenement::MontureALaPorte;
            }
            if let Some(numero) = partie.carte.numero_tour(cible) {
                partie.entrer(Lieu::Tour(numero));
                return Evenement::EntreeTour;
            }
        }
        if case == Some(Case::PorteArene) {
            if a_bouge {
                break;
            }
            if a_une_monture && !sur_mathis {
                return Evenement::MontureALaPorte;
            }
            partie.entrer(Lieu::Arene);
            return Evenement::EntreeArene;
        }
        if case == Some(Case::Sortie) {
            let evenement = if partie.lieu() == Lieu::Arene { Evenement::SortieArene } else { Evenement::SortieTour };
            partie.sortir();
            return evenement;
        }

        if let Some(index) = partie.pnj_en(cible) {
            if a_bouge {
                break;
            }
            let pnj = &mut partie.pnjs[index];
            let message = pnj.parler();
            return Evenement::Discussion(pnj.nom.clone(), message);
        }

        if partie.boss_en(cible).is_some() {
            if a_bouge {
                break;
            }
            return Evenement::CombatBoss(partie.boss.parler());
        }

        if let Some(index) = partie.monstre_en(cible) {
            if a_bouge {
                break;
            }
            return Evenement::Combat(index);
        }

        if partie.animal_en(cible).is_some() || partie.compagnon_en(cible) {
            break;
        }

        if sur_mathis && !a_bouge && matches!(case, Some(Case::Cloture) | Some(Case::Riviere)) {
            let arrivee = cible.voisine(direction);
            if case_libre_a_pied(partie, arrivee) {
                partie.heros.position = arrivee;
                a_bouge = true;
            }
            break;
        }

        let espece = match &partie.heros.monture {
            Some(Monture::Animal(animal)) => Some(&animal.espece),
            Some(Monture::Mathis(_)) | None => None,
        };
        match case {
            Some(case) if case_franchissable(case, espece) => {
                partie.heros.position = cible;
                a_bouge = true;
            }
            Some(_) | None => break,
        }
    }

    if !a_bouge {
        return Evenement::Bloque;
    }
    if sur_mathis && partie.compter_pas_sur_mathis() {
        return Evenement::MathisCrie;
    }
    Evenement::ADeplace
}

/// Fait monter le héros sur le premier animal chevauchable d'une case voisine.
pub fn monter(partie: &mut Partie) -> Evenement {
    if partie.heros.monture.is_some() {
        return Evenement::MonteeImpossible;
    }

    for direction in DIRECTIONS {
        let voisine = partie.heros.position.voisine(direction);
        if let Some(index) = partie.animal_en(voisine) {
            if partie.animaux[index].espece.est_chevauchable() {
                let animal = partie.animaux.remove(index);
                return match partie.heros.monter(Monture::Animal(animal)) {
                    Ok(()) => {
                        partie.heros.position = voisine;
                        Evenement::MonteeMonture
                    }
                    Err(monture) => {
                        remettre_sur_la_carte(partie, monture, voisine);
                        Evenement::MonteeImpossible
                    }
                };
            }
        }
    }

    for direction in DIRECTIONS {
        let voisine = partie.heros.position.voisine(direction);
        if let Some(index) = partie.monstre_en(voisine) {
            if matches!(partie.monstres[index].type_monstre, TypeMonstre::Mathis) {
                let mathis = partie.monstres.remove(index);
                return match partie.heros.monter(Monture::Mathis(mathis)) {
                    Ok(()) => {
                        partie.heros.position = voisine;
                        partie.oublier_pas_sur_mathis();
                        Evenement::MonteeMathis
                    }
                    Err(monture) => {
                        remettre_sur_la_carte(partie, monture, voisine);
                        Evenement::MonteeImpossible
                    }
                };
            }
        }
    }
    Evenement::MonteeImpossible
}

/// Remet une monture refusée sur la carte, à cette position.
pub fn remettre_sur_la_carte(partie: &mut Partie, monture: Monture, position: Position) {
    match monture {
        Monture::Animal(mut animal) => {
            animal.position = position;
            partie.animaux.push(animal);
        }
        Monture::Mathis(mut mathis) => {
            mathis.position = position;
            partie.monstres.push(mathis);
        }
    }
}

/// Fait descendre le héros de sa monture.
pub fn descendre(partie: &mut Partie) -> Evenement {
    if partie.heros.monture.is_none() || matches!(partie.lieu(), Lieu::Maison(_)) {
        return Evenement::DescenteImpossible;
    }

    for direction in DIRECTIONS {
        let voisine = partie.heros.position.voisine(direction);
        if case_libre_a_pied(partie, voisine) {
            match partie.heros.descendre() {
                Some(Monture::Animal(mut animal)) => {
                    animal.position = partie.heros.position;
                    partie.animaux.push(animal);
                    partie.heros.position = voisine;
                }
                Some(Monture::Mathis(mut mathis)) => {
                    mathis.position = voisine;
                    partie.monstres.push(mathis);
                }
                None => return Evenement::DescenteImpossible,
            }
            return Evenement::DescenteMonture;
        }
    }
    Evenement::DescenteImpossible
}

trait Marcheur {
    /// Peut-il poser le pied sur cette case ?
    fn peut_aller(&self, partie: &Partie, position: Position) -> bool;
}

impl Marcheur for Monstre {
    /// Dans le monde, un monstre reste dans son biome ; dans une salle, il va partout sauf devant la sortie.
    fn peut_aller(&self, partie: &Partie, position: Position) -> bool {
        if partie.lieu() != Lieu::Monde {
            return place_dans_la_salle(partie, position);
        }
        match partie.carte.case(position) {
            Some(case) => case.biome() == Some(self.biome) && case.est_praticable() && case_libre_pour_un_mob(partie, position),
            None => false,
        }
    }
}

impl Marcheur for Animal {
    /// Un animal reste dans son biome, sur les cases où il peut vivre.
    fn peut_aller(&self, partie: &Partie, position: Position) -> bool {
        match partie.carte_actuelle().case(position) {
            Some(case) => case.biome() == Some(self.espece.biome()) && habitat_convient(&self.espece, case) && case_libre_pour_un_mob(partie, position),
            None => false,
        }
    }
}

impl Marcheur for Boss {
    /// Le boss va partout dans son arène, sauf devant la sortie.
    fn peut_aller(&self, partie: &Partie, position: Position) -> bool {
        place_dans_la_salle(partie, position)
    }
}

/// Fait bouger le boss, les monstres et les animaux d'une case au plus, sans qu'ils sortent de leur biome.
pub fn deplacer_mobs(partie: &mut Partie) {
    deplacer_boss(partie);
    for index in 0..partie.monstres.len() {
        let heros = partie.heros_le_plus_proche(partie.monstres[index].position);
        let au_hasard = pas_au_hasard(partie, partie.monstres[index].position);
        let monstre = &partie.monstres[index];
        if arme_un_coup(partie, monstre.position) {
            continue;
        }
        let voit_le_heros = partie.lieu() != Lieu::Monde || distance(monstre.position, heros) <= DETECTION_MONSTRE;
        let cible = if voit_le_heros {
            match facon_d_attaquer(&monstre.type_monstre) {
                FaconDAttaquer::CorpsACorps(_) => pas_vers_le_heros(partie, monstre, monstre.position, heros),
                FaconDAttaquer::Distance(_) => pas_de_tireur(partie, monstre, heros, au_hasard),
            }
        } else {
            si_possible(partie, monstre, au_hasard)
        };
        if let Some(cible) = cible {
            partie.monstres[index].position = cible;
        }
    }

    for index in 0..partie.animaux.len() {
        let heros = partie.heros_le_plus_proche(partie.animaux[index].position);
        let au_hasard = pas_au_hasard(partie, partie.animaux[index].position);
        let animal = &partie.animaux[index];
        if arme_un_coup(partie, animal.position) {
            continue;
        }
        let cible = if animal.competences.is_some() && distance(animal.position, heros) <= DETECTION_ANIMAL {
            pas_vers_le_heros(partie, animal, animal.position, heros)
        } else {
            si_possible(partie, animal, au_hasard)
        };
        if let Some(cible) = cible {
            partie.animaux[index].position = cible;
        }
    }
}

/// Le boss s'approche du héros, une fois sur deux, sauf pendant qu'il attaque.
fn deplacer_boss(partie: &mut Partie) {
    let depart = partie.boss.position;
    if partie.boss_en(depart).is_none() || partie.souffle.is_some() || arme_un_coup(partie, depart) || partie.tirer_au_hasard(2) == 0 {
        return;
    }
    let heros = partie.heros_le_plus_proche(depart);
    if let Some(cible) = pas_vers_le_heros(partie, &partie.boss, depart, heros) {
        partie.boss.position = cible;
    }
}

/// Garde ce pas seulement si le marcheur peut aller sur la case.
fn si_possible(partie: &Partie, marcheur: &dyn Marcheur, pas: Option<Position>) -> Option<Position> {
    match pas {
        Some(position) if marcheur.peut_aller(partie, position) => Some(position),
        Some(_) | None => None,
    }
}

/// Un ennemi peut-il aller sur cette case d'une salle ? Il laisse libres la sortie et la case juste devant.
fn place_dans_la_salle(partie: &Partie, position: Position) -> bool {
    let carte = partie.carte_actuelle();
    let devant_la_sortie = carte.case(position.voisine(Direction::Bas)) == Some(Case::Sortie);
    match carte.case(position) {
        Some(case) => case.est_praticable() && !devant_la_sortie && case_libre_pour_un_mob(partie, position),
        None => false,
    }
}

/// Le pas d'un ennemi qui attaque de près : il s'approche jusqu'à toucher le héros (`None` : il y est déjà).
fn pas_vers_le_heros(partie: &Partie, marcheur: &dyn Marcheur, depart: Position, heros: Position) -> Option<Position> {
    if distance(depart, heros) <= 1 {
        return None;
    }
    premier_pas_vers(partie, marcheur, depart, heros, None)
}

/// Le pas d'un tireur : il recule si le héros est trop près, s'approche s'il est trop loin, et sinon se décale un peu.
fn pas_de_tireur(partie: &Partie, monstre: &Monstre, heros: Position, au_hasard: Option<Position>) -> Option<Position> {
    let depart = monstre.position;
    let portee = monstre.competences.portee;
    if distance(depart, heros) < DISTANCE_DE_TIR.min(portee) {
        return pas_de_recul(partie, monstre, heros);
    }
    if !bien_place(partie, depart, heros, Some(portee)) {
        return premier_pas_vers(partie, monstre, depart, heros, Some(portee));
    }
    match si_possible(partie, monstre, au_hasard) {
        Some(position) if bien_place(partie, position, heros, Some(portee)) => Some(position),
        Some(_) | None => None,
    }
}

/// Peut-on attaquer le héros depuis cette case : au contact (`None`), ou en tirant à cette portée ?
fn bien_place(partie: &Partie, position: Position, heros: Position, portee: Option<u32>) -> bool {
    let d = distance(position, heros);
    match portee {
        None => d <= 1,
        Some(portee) => d >= DISTANCE_DE_TIR.min(portee) && d <= portee && ligne_degagee(partie, position, heros),
    }
}

/// La case voisine la plus loin du héros (`None` : le monstre est coincé).
fn pas_de_recul(partie: &Partie, monstre: &Monstre, heros: Position) -> Option<Position> {
    let mut meilleure = None;
    let mut plus_loin = eloignement(monstre.position, heros);
    for direction in DIRECTIONS {
        let voisine = monstre.position.voisine(direction);
        if eloignement(voisine, heros) > plus_loin && monstre.peut_aller(partie, voisine) {
            plus_loin = eloignement(voisine, heros);
            meilleure = Some(voisine);
        }
    }
    meilleure
}

/// Le carré de la distance en ligne droite entre deux cases (pour les comparer).
fn eloignement(a: Position, b: Position) -> i32 {
    (a.x - b.x).pow(2) + (a.y - b.y).pow(2)
}

/// Le numéro d'une case dans le carré de recherche autour de `centre` (`None` : elle est trop loin).
fn indice_autour(centre: Position, position: Position) -> Option<usize> {
    let cote = 2 * RAYON_CHEMIN + 1;
    let (x, y) = (position.x - centre.x + RAYON_CHEMIN, position.y - centre.y + RAYON_CHEMIN);
    if x < 0 || y < 0 || x >= cote || y >= cote {
        return None;
    }
    Some((y * cote + x) as usize)
}

/// Le premier pas du plus court chemin vers une case d'où l'on peut attaquer le héros (au plus à `RAYON_CHEMIN` cases).
fn premier_pas_vers(partie: &Partie, marcheur: &dyn Marcheur, depart: Position, heros: Position, portee: Option<u32>) -> Option<Position> {
    let cote = (2 * RAYON_CHEMIN + 1) as usize;
    let mut premier_pas: Vec<Option<Position>> = vec![None; cote * cote];
    let mut a_visiter = Vec::new();
    for direction in DIRECTIONS {
        let voisine = depart.voisine(direction);
        if marcheur.peut_aller(partie, voisine) {
            premier_pas[indice_autour(depart, voisine)?] = Some(voisine);
            a_visiter.push(voisine);
        }
    }
    let mut lu = 0;
    while lu < a_visiter.len() {
        let ici = a_visiter[lu];
        lu += 1;
        let pas = premier_pas[indice_autour(depart, ici)?];
        if bien_place(partie, ici, heros, portee) {
            return pas;
        }
        for direction in DIRECTIONS {
            let voisine = ici.voisine(direction);
            if let Some(i) = indice_autour(depart, voisine) {
                if voisine != depart && premier_pas[i].is_none() && marcheur.peut_aller(partie, voisine) {
                    premier_pas[i] = pas;
                    a_visiter.push(voisine);
                }
            }
        }
    }
    None
}

/// L'ennemi sur cette case est-il en train d'armer un coup ?
fn arme_un_coup(partie: &Partie, position: Position) -> bool {
    partie.coups_armes.iter().any(|coup| coup.de == position)
}

/// Tire au sort si un mob bouge ce tour-ci, et vers quelle case voisine (`None` : il ne bouge pas).
fn pas_au_hasard(partie: &mut Partie, position: Position) -> Option<Position> {
    if partie.tirer_au_hasard(CHANCE_DE_BOUGER) != 0 {
        return None;
    }
    let direction = DIRECTIONS[partie.tirer_au_hasard(4) as usize];
    Some(position.voisine(direction))
}

/// Personne sur la case : ni héros, ni PNJ, ni monstre, ni animal, ni le boss.
fn case_libre_pour_un_mob(partie: &Partie, position: Position) -> bool {
    position != partie.heros.position && partie.personne_en(position)
}

/// Indique si le héros peut poser le pied sur cette case.
pub fn case_libre_a_pied(partie: &Partie, position: Position) -> bool {
    let praticable = match partie.carte_actuelle().case(position) {
        Some(case) => case.est_praticable(),
        None => false,
    };
    praticable && partie.personne_en(position)
}
