//! Déplacements sur la carte.

use crate::arsenal::competences::Amelioration;
use crate::arsenal::inventaire::Equipement;
use std::collections::VecDeque;

use crate::mode_de_jeu::combat::{distance, facon_d_attaquer, ligne_degagee, Coup, FaconDAttaquer, Visee};
use crate::mode_de_jeu::parties::{habitat_convient, Lieu, Partie};
use crate::monde::biomes::Biome;
use crate::monde::carte::Case;
use crate::personnages::animaux::Espece;
use crate::personnages::heros::Monture;
use crate::personnages::monstre::TypeMonstre;

/// Position d'un personnage sur la carte, en cases.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

/// Les quatre directions de déplacement.
#[derive(Clone, Copy)]
pub enum Direction {
    Haut,
    Bas,
    Gauche,
    Droite,
}

/// Les quatre directions, pour parcourir les cases voisines.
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

/// À chaque tour des mobs (toutes les 0,45 s), un promeneur sur `CHANCE_DE_BOUGER`
/// en moyenne fait un pas au hasard.
const CHANCE_DE_BOUGER: u32 = 5;
/// Un monstre repère le héros à cette distance (en cases), et le poursuit.
const DETECTION_MONSTRE: u32 = 5;
/// Un animal agressif ne s'approche du héros qu'à cette distance.
const DETECTION_ANIMAL: u32 = 3;
/// Un poursuivant cherche son chemin dans ce rayon autour de lui (en cases).
const RAYON_CHEMIN: i32 = 10;

/// Ce que le joueur demande de faire.
pub enum Action {
    Bouger(Direction),
    /// Monter sur l'animal d'à côté si le héros est à pied, sinon descendre (touche F).
    Interagir,
    /// Coup d'arme vers le point visé (clic gauche).
    Frapper(Visee),
    /// Sortilège vers le point visé (clic droit).
    LancerSort(Visee),
    /// Élément suivant (1) ou précédent (-1) pour les sortilèges (molette).
    ChangerElement(i32),
    /// Équiper l'objet du sac à cette place, ou le boire si c'est une potion.
    UtiliserObjet(usize),
    /// Ranger dans le sac l'arme ou la pièce d'armure portée.
    Retirer(Equipement),
    /// Dépenser des points de compétence (menu des compétences).
    Ameliorer(Amelioration),
    /// Après la mort, revenir au dernier point de sauvegarde (fenêtre validée).
    Reapparaitre,
    Quitter,
}

/// Ce qui s'est passé après une action, pour que l'affichage le montre.
#[derive(Clone)]
pub enum Evenement {
    /// Le héros a avancé.
    ADeplace,
    /// Le chemin est bloqué : le héros n'a pas bougé.
    Bloque,
    /// Le héros parle à un PNJ : son nom et la réplique qu'il dit.
    Discussion(String, String),
    /// Matteo vient d'apparaître pas loin du héros, dans une nouvelle situation.
    MatteoApparait,
    /// Le héros est au contact d'un monstre (index dans `partie.monstres`).
    Combat(usize),
    /// Le héros est monté sur un animal.
    MonteeMonture,
    /// Le héros est descendu de sa monture.
    DescenteMonture,
    /// Pas de monture possible : déjà monté, ou aucun animal chevauchable à côté.
    MonteeImpossible,
    /// Pas de descente possible : déjà à pied, ou aucune case libre à côté.
    DescenteImpossible,
    /// Le héros est entré chez Dimitri.
    EntreeMaison,
    /// Le héros est ressorti de chez Dimitri.
    SortieMaison,
    /// La monture ne passe pas la porte : il faut descendre d'abord.
    MontureALaPorte,
    /// Le héros est au contact du boss : sa réplique.
    CombatBoss(String),
    /// Le héros est entré dans une tour de boss (laquelle : `partie.lieu()`).
    EntreeTour,
    /// Le héros est ressorti d'une tour de boss.
    SortieTour,
    /// Le héros est entré dans l'arène de l'ESEO.
    EntreeArene,
    /// Le héros est ressorti de l'arène.
    SortieArene,
    /// Le bug : le héros est monté sur Mathis.
    MonteeMathis,
    /// Mathis crie (tous les 10 pas de chevauchée).
    MathisCrie,
    /// Le héros n'a pas fini de recharger son attaque.
    PasPret,
    /// Le sortilège est parti.
    SortLance,
    /// Le coup d'arme n'a touché personne.
    CoupDansLeVide,
    /// Le héros a touché un ennemi : son nom, les PV perdus et sa case.
    Touche(String, f32, Position),
    /// Le héros a touché un animal passif, qui ne perd rien : son nom.
    AnimalPassif(String),
    /// Un ennemi est vaincu : son nom, l'xp gagnée et les niveaux gagnés.
    Vaincu(String, u32, u32),
    /// Un coup au corps à corps tombe (pour l'animation) : la case de l'ennemi, la case
    /// visée et son coup. Le héros n'est blessé que s'il est resté sur la case visée.
    EnnemiFrappe(Position, Position, Coup),
    /// Un ennemi a frappé le héros : son nom et les PV perdus.
    HerosBlesse(String, f32),
    /// Le héros est tombé à 0 PV : la partie attend qu'il réapparaisse.
    HerosMort,
    /// Le héros est revenu à son dernier point de sauvegarde.
    Reapparition,
    /// L'élément des sortilèges a changé (lequel : `partie.element_sort`).
    ElementChoisi,
    /// Le héros a équipé un objet : son nom.
    ObjetEquipe(String),
    /// Le héros a rangé un objet dans son sac : son nom.
    ObjetRetire(String),
    /// Le héros a bu une potion : son nom.
    PotionBue(String),
    /// L'objet ne peut pas être utilisé ou rangé : pourquoi.
    InventaireImpossible(String),
    /// Des points de compétence ont amélioré une stat.
    CompetenceAmelioree(Amelioration),
    /// L'amélioration est refusée : pourquoi.
    AmeliorationImpossible(String),
}

/// Indique si on peut entrer sur cette case, à pied (`None`) ou avec la monture donnée.
///
/// Les montures de la Mer restent là où elles vivent (`habitat_convient`) : le dauphin et
/// la baleine dans l'eau, le crabe dans l'eau et sur la plage. On monte et on descend
/// depuis une case voisine (plage ou ponton).
/// Les autres montures vont partout où l'on peut marcher.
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
///
/// Le héros s'arrête devant le premier obstacle rencontré : terrain infranchissable,
/// bord de la carte, animal, PNJ, monstre ou boss. Les PNJ, les monstres et le boss
/// ne déclenchent une discussion ou un combat que s'ils sont sur la toute première case.
/// Sur les épaules de Mathis, le héros enjambe une clôture ou une rivière.
pub fn deplacer(partie: &mut Partie, direction: Direction) -> Evenement {
    let a_une_monture = partie.heros.monture.is_some();
    let sur_mathis = partie.heros.est_sur_mathis();
    let pas = if a_une_monture { 2 } else { 1 };

    let mut a_bouge = false;
    for _ in 0..pas {
        let cible = partie.heros.position.voisine(direction);
        let case = partie.carte_actuelle().case(cible);

        // la porte de la tour de Dimitri : on entre (à pied seulement)
        if partie.lieu() == Lieu::Monde && partie.carte.est_porte_de_la_tour(cible) {
            if a_bouge {
                break;
            }
            if a_une_monture {
                return Evenement::MontureALaPorte;
            }
            partie.heros.position = partie.carte.entree_interieur();
            return Evenement::EntreeMaison;
        }
        // le paillasson de chez Dimitri : on ressort devant la tour
        if case == Some(Case::Paillasson) {
            partie.heros.position = partie.carte.tour_dimitri;
            return Evenement::SortieMaison;
        }
        // la porte d'une tour de boss : on entre (Mathis passe, pas les animaux)
        if case == Some(Case::EntreeDonjon) {
            if a_bouge {
                break;
            }
            if a_une_monture && !sur_mathis {
                return Evenement::MontureALaPorte;
            }
            if let Some(numero) = partie.carte.numero_tour(cible) {
                partie.entrer_dans_la_tour(numero);
                return Evenement::EntreeTour;
            }
        }
        // la porte de l'arène de l'ESEO : on entre, comme dans une tour
        if case == Some(Case::PorteArene) {
            if a_bouge {
                break;
            }
            if a_une_monture && !sur_mathis {
                return Evenement::MontureALaPorte;
            }
            partie.entrer_dans_l_arene();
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
            let message = match pnj.parler() {
                Some(texte) => texte.to_string(),
                None => String::from("..."),
            };
            return Evenement::Discussion(pnj.nom.clone(), message);
        }

        if partie.boss_en(cible).is_some() {
            if a_bouge {
                break;
            }
            let replique = match partie.boss.parler() {
                Some(texte) => texte.to_string(),
                None => String::from("..."),
            };
            return Evenement::CombatBoss(replique);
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

        // Mathis enjambe une clôture ou une rivière, si la case d'après est libre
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
            Some(Monture::Mathis(_)) | None => None, // Mathis marche comme le héros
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
///
/// L'animal quitte la carte pour devenir la monture, et le héros prend sa place.
/// Le bug : s'il n'y a pas d'animal mais que Mathis est à côté, le héros monte sur lui.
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
                // Mathis quitte la liste des monstres : plus de combat avec lui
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
///
/// Un animal reste sur la case que le héros quitte, et le héros va sur la première
/// case voisine où l'on peut marcher. Mathis, lui, redevient un monstre sur une case
/// voisine libre, et le héros reste où il est.
pub fn descendre(partie: &mut Partie) -> Evenement {
    if partie.heros.monture.is_none() {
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

/// Fait bouger les monstres et les animaux d'une case au plus, sans qu'ils sortent de leur biome.
///
/// Un monstre qui voit le héros (à `DETECTION_MONSTRE` cases) le poursuit : un combattant
/// au corps à corps vient à son contact, un tireur se met à portée de tir et recule si le
/// héros vient au contact. Un animal agressif fait de même à `DETECTION_ANIMAL` cases.
/// Les boss de tour restent à leur place.
///
/// Les autres se promènent : chacun a une chance sur `CHANCE_DE_BOUGER` de faire un pas
/// au hasard, si la case est libre et de son biome (et qu'un animal peut y vivre).
pub fn deplacer_mobs(partie: &mut Partie) {
    for index in 0..partie.monstres.len() {
        let heros = partie.heros_le_plus_proche(partie.monstres[index].position);
        // le tirage au sort d'abord : il modifie le hasard de la partie
        let au_hasard = pas_au_hasard(partie, partie.monstres[index].position);
        let monstre = &partie.monstres[index];
        if arme_un_coup(partie, monstre.position) {
            continue; // il ne bouge pas pendant qu'il arme son coup
        }
        let biome = monstre.biome;
        let peut_aller = |p: Position| match partie.carte_actuelle().case(p) {
            Some(case) => case.biome() == Some(biome) && case.est_praticable() && case_libre_pour_un_mob(partie, p),
            None => false,
        };
        let poursuit = match monstre.type_monstre {
            TypeMonstre::Maelys | TypeMonstre::Pimprenelle | TypeMonstre::Mathis | TypeMonstre::CochonMouton => false,
            TypeMonstre::Gobelin | TypeMonstre::Geant | TypeMonstre::Sorciere | TypeMonstre::Squelette | TypeMonstre::Dragon => true,
        };
        let cible = if poursuit && distance(monstre.position, heros) <= DETECTION_MONSTRE {
            let tireur = matches!(facon_d_attaquer(&monstre.type_monstre), FaconDAttaquer::Distance(_));
            pas_de_poursuite(partie, heros, monstre.position, monstre.competences.portee, tireur, &peut_aller)
        } else {
            au_hasard.filter(|p| peut_aller(*p))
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
        let espece = &animal.espece;
        let peut_aller = |p: Position| match partie.carte_actuelle().case(p) {
            Some(case) => case.biome() == Some(espece.biome()) && habitat_convient(espece, case) && case_libre_pour_un_mob(partie, p),
            None => false,
        };
        let cible = match &animal.competences {
            // seuls les animaux agressifs ont des stats de combat
            Some(c) if distance(animal.position, heros) <= DETECTION_ANIMAL => {
                pas_de_poursuite(partie, heros, animal.position, c.portee, false, &peut_aller)
            }
            Some(_) | None => au_hasard.filter(|p| peut_aller(*p)),
        };
        if let Some(cible) = cible {
            partie.animaux[index].position = cible;
        }
    }
}

/// Le pas d'un ennemi qui poursuit le héros (`None` : il reste où il est).
///
/// Au corps à corps, il va vers une case au contact du héros. Un tireur reste là s'il
/// a le héros à portée et en vue, recule si le héros est au contact, et sinon cherche
/// une case d'où il pourra tirer.
fn pas_de_poursuite(partie: &Partie, heros: Position, depart: Position, portee: u32, tireur: bool, peut_aller: &dyn Fn(Position) -> bool) -> Option<Position> {
    let ecart = distance(depart, heros);
    if !tireur {
        if ecart <= 1 {
            return None;
        }
        return premier_pas_vers(depart, peut_aller, &|p| distance(p, heros) <= 1);
    }
    if ecart <= 1 {
        // trop près : il recule vers la case voisine la plus éloignée du héros
        let mut meilleure = None;
        let mut plus_loin = ecart;
        for direction in DIRECTIONS {
            let voisine = depart.voisine(direction);
            if peut_aller(voisine) && distance(voisine, heros) > plus_loin {
                plus_loin = distance(voisine, heros);
                meilleure = Some(voisine);
            }
        }
        return meilleure;
    }
    let bonne_place = |p: Position| {
        let d = distance(p, heros);
        d >= 2 && d <= portee && ligne_degagee(partie, p, heros)
    };
    if bonne_place(depart) {
        return None;
    }
    premier_pas_vers(depart, peut_aller, &bonne_place)
}

/// Le premier pas du plus court chemin de `depart` vers une case qui vérifie `but`,
/// en ne passant que par des cases où l'on `peut_aller`, dans un rayon de `RAYON_CHEMIN`.
/// `None` si aucune case ne convient dans ce rayon.
///
/// On explore les cases de proche en proche (parcours en largeur, avec une file d'attente) :
/// la première case trouvée qui convient est donc la plus proche.
fn premier_pas_vers(depart: Position, peut_aller: &dyn Fn(Position) -> bool, but: &dyn Fn(Position) -> bool) -> Option<Position> {
    let cote = (2 * RAYON_CHEMIN + 1) as usize;
    let indice = |p: Position| {
        let (x, y) = (p.x - depart.x + RAYON_CHEMIN, p.y - depart.y + RAYON_CHEMIN);
        if x < 0 || y < 0 || x >= cote as i32 || y >= cote as i32 {
            return None;
        }
        Some(y as usize * cote + x as usize)
    };
    // pour chaque case vue : le premier pas qui y mène
    let mut premier_pas: Vec<Option<Position>> = vec![None; cote * cote];
    let mut file = VecDeque::new();
    for direction in DIRECTIONS {
        let voisine = depart.voisine(direction);
        if let Some(i) = indice(voisine) {
            if peut_aller(voisine) && premier_pas[i].is_none() {
                premier_pas[i] = Some(voisine);
                file.push_back(voisine);
            }
        }
    }
    while let Some(ici) = file.pop_front() {
        let pas = premier_pas[indice(ici)?];
        if but(ici) {
            return pas;
        }
        for direction in DIRECTIONS {
            let voisine = ici.voisine(direction);
            if let Some(i) = indice(voisine) {
                if voisine != depart && premier_pas[i].is_none() && peut_aller(voisine) {
                    premier_pas[i] = pas;
                    file.push_back(voisine);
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
    position != partie.heros.position
        && partie.boss_en(position).is_none()
        && partie.pnj_en(position).is_none()
        && partie.monstre_en(position).is_none()
        && partie.animal_en(position).is_none()
        && !partie.compagnon_en(position)
}

/// Indique si le héros peut poser le pied sur cette case : terrain praticable,
/// et ni PNJ, ni monstre, ni animal, ni boss dessus.
pub fn case_libre_a_pied(partie: &Partie, position: Position) -> bool {
    let praticable = match partie.carte_actuelle().case(position) {
        Some(case) => case.est_praticable(),
        None => false,
    };
    praticable
        && partie.pnj_en(position).is_none()
        && partie.monstre_en(position).is_none()
        && partie.animal_en(position).is_none()
        && partie.boss_en(position).is_none()
        && !partie.compagnon_en(position)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mode_de_jeu::parties::Personnage;
    use crate::monde::interieurs::{ARRIVEE, ARRIVEE_ARENE, PLACE_DE_BRIEUC, PLACE_DU_BOSS};
    use crate::personnages::animaux::Animal;
    use crate::personnages::monstre::Monstre;

    /// Une partie sans personne autour du héros (ni monstre, ni animal, ni PNJ).
    fn partie_vide() -> Partie {
        let mut partie = Partie::new(Personnage::Martin);
        partie.monstres.clear();
        partie.animaux.clear();
        partie.pnjs.clear();
        partie
    }

    /// Les cases qu'on atteint à pied depuis `depart` sur la carte du monde.
    fn atteignable_a_pied(partie: &Partie, depart: Position, arrivee: Position) -> bool {
        let carte = &partie.carte;
        let mut vue = vec![false; carte.largeur() * carte.hauteur()];
        let mut file = vec![depart];
        vue[depart.y as usize * carte.largeur() + depart.x as usize] = true;
        while let Some(ici) = file.pop() {
            if ici == arrivee {
                return true;
            }
            for direction in DIRECTIONS {
                let voisine = ici.voisine(direction);
                if let Some(case) = carte.case(voisine) {
                    let i = voisine.y as usize * carte.largeur() + voisine.x as usize;
                    if case.est_praticable() && !vue[i] {
                        vue[i] = true;
                        file.push(voisine);
                    }
                }
            }
        }
        false
    }

    #[test]
    fn chaque_tour_est_dans_son_biome() {
        let partie = partie_vide();
        let carte = &partie.carte;
        for (numero, biome) in [(0, Biome::Foret), (1, Biome::Montagne), (2, Biome::Mer)] {
            let devant = carte.tours[numero];
            let porte = devant.voisine(Direction::Haut);
            assert!(carte.case(porte) == Some(Case::EntreeDonjon));
            assert_eq!(carte.numero_tour(porte), Some(numero));
            assert!(carte.case(devant).is_some_and(|case| case.est_praticable() && case.biome() == Some(biome)));
        }
        // plus aucune tour dans les villages
        assert!(carte.numero_tour(Position { x: 93, y: 141 }).is_none());
        assert!(carte.case(Position { x: 93, y: 141 }) != Some(Case::EntreeDonjon));
    }

    #[test]
    fn les_tours_de_la_foret_et_de_la_montagne_sont_accessibles_a_pied() {
        let partie = partie_vide();
        for numero in [0, 1] {
            assert!(atteignable_a_pied(&partie, partie.carte.corne, partie.carte.tours[numero]));
        }
    }

    #[test]
    fn le_dauphin_du_port_atteint_la_tour_de_la_mer() {
        let partie = partie_vide();
        let carte = &partie.carte;
        let dauphin = partie.animaux.iter().find(|a| matches!(a.espece, Espece::Dauphin)).map(|a| a.position);
        let depart = dauphin.unwrap_or(Position { x: 358, y: 149 });
        // parcours à la nage (dans l'eau seulement) depuis le dauphin, jusqu'à une case
        // collée au ponton devant la tour : on y descend
        let nage = |p: Position| carte.case(p).is_some_and(|case| case_franchissable(case, Some(&Espece::Dauphin)));
        let mut vue = vec![false; carte.largeur() * carte.hauteur()];
        let mut file = vec![depart];
        let mut atteinte = false;
        while let Some(ici) = file.pop() {
            if DIRECTIONS.iter().any(|d| ici.voisine(*d) == carte.tours[2]) {
                atteinte = true;
                break;
            }
            for direction in DIRECTIONS {
                let voisine = ici.voisine(direction);
                if nage(voisine) {
                    let i = voisine.y as usize * carte.largeur() + voisine.x as usize;
                    if !vue[i] {
                        vue[i] = true;
                        file.push(voisine);
                    }
                }
            }
        }
        assert!(atteinte);
    }

    #[test]
    fn le_dauphin_reste_dans_l_eau_et_le_crabe_va_aussi_sur_la_plage() {
        for case in [Case::Plage, Case::Ponton, Case::Sable] {
            assert!(!case_franchissable(case, Some(&Espece::Dauphin)));
            assert!(!case_franchissable(case, Some(&Espece::Baleine)));
            assert!(!habitat_convient(&Espece::Requin, case));
        }
        assert!(case_franchissable(Case::Eau, Some(&Espece::Dauphin)));
        assert!(habitat_convient(&Espece::CrabeGeant, Case::Plage));
        assert!(habitat_convient(&Espece::CrabeGeant, Case::Eau));
        assert!(!habitat_convient(&Espece::CrabeGeant, Case::Sable));
    }

    #[test]
    fn on_descend_du_dauphin_sur_la_plage_et_il_reste_dans_l_eau() {
        let mut partie = partie_vide();
        // une case d'eau collée à une plage
        let (eau, plage) = (0..partie.carte.hauteur() as i32)
            .flat_map(|y| (0..partie.carte.largeur() as i32).map(move |x| Position { x, y }))
            .find_map(|p| {
                let voisine = p.voisine(Direction::Droite);
                let bord = partie.carte.case(p) == Some(Case::Eau) && partie.carte.case(voisine) == Some(Case::Plage);
                bord.then_some((p, voisine))
            })
            .expect("une plage au bord de l'eau");
        partie.heros.position = plage;
        partie.animaux.push(Animal::new(Espece::Dauphin, eau));
        assert!(matches!(monter(&mut partie), Evenement::MonteeMonture));
        assert_eq!(partie.heros.position, eau);
        // à dos de dauphin, on ne remonte pas sur la plage
        assert!(matches!(deplacer(&mut partie, Direction::Droite), Evenement::Bloque));
        assert!(matches!(descendre(&mut partie), Evenement::DescenteMonture));
        let dauphin = partie.animaux.iter().find(|a| matches!(a.espece, Espece::Dauphin)).map(|a| a.position);
        assert!(dauphin.and_then(|p| partie.carte.case(p)) == Some(Case::Eau));
    }

    #[test]
    fn on_ne_marche_pas_sur_un_lampadaire() {
        let mut partie = partie_vide();
        let lampadaire = (0..partie.carte.hauteur() as i32)
            .flat_map(|y| (0..partie.carte.largeur() as i32).map(move |x| Position { x, y }))
            .find(|p| partie.carte.case(*p) == Some(Case::Lampadaire))
            .expect("des lampadaires le long des rues");
        // on arrive par une case voisine où l'on peut marcher
        let (depart, direction) = [Direction::Haut, Direction::Bas, Direction::Gauche, Direction::Droite]
            .into_iter()
            .find_map(|d| {
                let depart = lampadaire.voisine(d);
                let marchable = partie.carte.case(depart).is_some_and(|c| c.est_praticable());
                marchable.then_some((depart, oppose(d)))
            })
            .expect("une case libre à côté du lampadaire");
        partie.heros.position = depart;
        assert!(matches!(deplacer(&mut partie, direction), Evenement::Bloque));
        assert_eq!(partie.heros.position, depart);
    }

    fn oppose(direction: Direction) -> Direction {
        match direction {
            Direction::Haut => Direction::Bas,
            Direction::Bas => Direction::Haut,
            Direction::Gauche => Direction::Droite,
            Direction::Droite => Direction::Gauche,
        }
    }

    #[test]
    fn on_entre_et_on_sort_des_trois_tours_et_chacune_a_son_boss() {
        let mut partie = partie_vide();
        for numero in [0, 1, 2] {
            let devant = partie.carte.tours[numero];
            partie.heros.position = devant;
            assert!(matches!(deplacer(&mut partie, Direction::Haut), Evenement::EntreeTour));
            assert_eq!(partie.lieu(), Lieu::Tour(numero));
            assert_eq!(partie.heros.position, ARRIVEE);
            // Pimprenelle a son cochon-mouton
            assert_eq!(partie.monstres.len(), [1, 2, 1][numero]);
            let attendu = ["Maëlys", "Pimprenelle", "Mathis"][numero];
            assert_eq!(partie.monstres[0].type_monstre.nom(), attendu);
            assert!(matches!(deplacer(&mut partie, Direction::Bas), Evenement::SortieTour));
            assert_eq!(partie.lieu(), Lieu::Monde);
            assert_eq!(partie.heros.position, devant);
        }
    }

    #[test]
    fn le_bug_ne_se_declenche_que_pres_de_mathis() {
        let mut partie = partie_vide();
        partie.entrer_dans_la_tour(2); // Mathis garde la tour de la mer
        // loin de Mathis : rien
        assert!(matches!(monter(&mut partie), Evenement::MonteeImpossible));
        assert!(partie.heros.monture.is_none());
        // juste sous lui : le héros grimpe sur ses épaules
        partie.heros.position = Position { x: PLACE_DU_BOSS.x, y: PLACE_DU_BOSS.y + 1 };
        assert!(matches!(monter(&mut partie), Evenement::MonteeMathis));
        assert!(partie.heros.est_sur_mathis());
        assert!(partie.monstres.is_empty());
        // il redescend : Mathis redevient un monstre à côté
        assert!(matches!(descendre(&mut partie), Evenement::DescenteMonture));
        assert!(partie.heros.monture.is_none());
        assert_eq!(partie.monstres.len(), 1);
    }

    #[test]
    fn interagir_monte_puis_descend() {
        let mut partie = partie_vide();
        partie.entrer_dans_la_tour(2); // Mathis garde la tour de la mer
        partie.heros.position = Position { x: PLACE_DU_BOSS.x, y: PLACE_DU_BOSS.y + 1 };
        assert!(matches!(partie.executer(Action::Interagir), Some(Evenement::MonteeMathis)));
        assert!(partie.heros.monture.is_some());
        assert!(matches!(partie.executer(Action::Interagir), Some(Evenement::DescenteMonture)));
        assert!(partie.heros.monture.is_none());
    }

    #[test]
    fn les_animaux_non_chevauchables_restent_refuses() {
        let mut partie = partie_vide();
        let heros = partie.heros.position;
        let loup = Animal::new(Espece::Loup, heros.voisine(Direction::Droite));
        assert!(partie.heros.monter(Monture::Animal(loup)).is_err());
        // et par la commande Monter, avec un loup à côté
        partie.animaux.push(Animal::new(Espece::Loup, heros.voisine(Direction::Droite)));
        assert!(matches!(monter(&mut partie), Evenement::MonteeImpossible));
        assert!(partie.heros.monture.is_none());
        assert_eq!(partie.animaux.len(), 1);
    }

    #[test]
    fn sur_mathis_on_avance_de_deux_cases_et_on_enjambe_une_cloture() {
        let mut partie = partie_vide();
        // une clôture avec de l'herbe libre de chaque côté
        let mut trouve = None;
        for y in 0..partie.carte.hauteur() as i32 {
            for x in 1..partie.carte.largeur() as i32 - 1 {
                let gauche = Position { x: x - 1, y };
                let droite = Position { x: x + 1, y };
                if partie.carte.case(Position { x, y }) == Some(Case::Cloture)
                    && case_libre_a_pied(&partie, gauche)
                    && case_libre_a_pied(&partie, droite)
                    && partie.carte.case(gauche) != Some(Case::EntreeDonjon)
                {
                    trouve = Some((gauche, droite));
                }
            }
        }
        let (gauche, droite) = trouve.expect("aucune clôture franchissable sur la carte");
        let mathis = Monstre::new(TypeMonstre::Mathis, Biome::Foret, gauche);
        assert!(partie.heros.monter(Monture::Mathis(mathis)).is_ok());

        // à pied, la clôture bloque ; sur Mathis, on l'enjambe
        partie.heros.position = gauche;
        assert!(matches!(deplacer(&mut partie, Direction::Droite), Evenement::ADeplace));
        assert_eq!(partie.heros.position, droite);
    }

    #[test]
    fn sur_mathis_un_pas_fait_deux_cases() {
        let mut partie = partie_vide();
        partie.entrer_dans_la_tour(2); // Mathis garde la tour de la mer
        partie.heros.position = Position { x: PLACE_DU_BOSS.x, y: PLACE_DU_BOSS.y + 1 };
        assert!(matches!(monter(&mut partie), Evenement::MonteeMathis));
        let avant = partie.heros.position;
        deplacer(&mut partie, Direction::Bas);
        assert_eq!(partie.heros.position, Position { x: avant.x, y: avant.y + 2 });
    }

    #[test]
    fn brieuc_bloque_le_passage_et_parle() {
        let mut partie = partie_vide();
        partie.entrer_dans_l_arene();
        let boss = partie.boss.position;
        partie.heros.position = Position { x: boss.x, y: boss.y + 1 };
        match deplacer(&mut partie, Direction::Haut) {
            Evenement::CombatBoss(replique) => assert!(replique.starts_with("Brieuc Plantadinho : ")),
            _ => panic!("Brieuc aurait dû barrer la route"),
        }
        assert_eq!(partie.heros.position, Position { x: boss.x, y: boss.y + 1 });
    }

    #[test]
    fn on_entre_dans_l_arene_par_sa_porte_et_brieuc_y_attend() {
        let mut partie = partie_vide();
        let devant = partie.carte.arene;
        // dehors, Brieuc n'est nulle part, et le toit de l'arène est infranchissable
        assert!(partie.boss_en(PLACE_DE_BRIEUC).is_none());
        assert!(!partie.carte.case(Position { x: devant.x, y: devant.y - 5 }).is_some_and(|c| c.est_praticable()));
        partie.heros.position = devant;
        assert!(matches!(deplacer(&mut partie, Direction::Haut), Evenement::EntreeArene));
        assert_eq!(partie.lieu(), Lieu::Arene);
        assert_eq!(partie.heros.position, ARRIVEE_ARENE);
        assert!(partie.boss_en(PLACE_DE_BRIEUC).is_some());
        // on ressort par la porte du bas, devant l'arène
        assert!(matches!(deplacer(&mut partie, Direction::Bas), Evenement::SortieArene));
        assert_eq!(partie.lieu(), Lieu::Monde);
        assert_eq!(partie.heros.position, devant);
    }

    #[test]
    fn on_ne_monte_plus_sur_le_toit_de_l_arene() {
        let partie = partie_vide();
        for y in 0..partie.carte.hauteur() as i32 {
            for x in 0..partie.carte.largeur() as i32 {
                if let Some(Case::Arene | Case::MurArene) = partie.carte.case(Position { x, y }) {
                    assert!(!case_libre_a_pied(&partie, Position { x, y }));
                }
            }
        }
    }
}
