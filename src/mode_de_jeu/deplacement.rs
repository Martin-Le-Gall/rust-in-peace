//! Déplacements sur la carte.

use crate::arsenal::inventaire::Equipement;
use crate::mode_de_jeu::combat::Visee;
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
const DIRECTIONS: [Direction; 4] = [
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

/// À chaque tour des mobs, un sur `CHANCE_DE_BOUGER` en moyenne fait un pas.
const CHANCE_DE_BOUGER: u32 = 3;

/// Ce que le joueur demande de faire.
pub enum Action {
    Bouger(Direction),
    Monter,
    Descendre,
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
    Quitter,
}

/// Ce qui s'est passé après une action, pour que l'affichage le montre.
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
    /// Un ennemi a frappé le héros : son nom et les PV perdus.
    HerosBlesse(String, f32),
    /// Le héros est tombé à 0 PV : il revient à son départ.
    HerosMort,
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
}

/// Indique si on peut entrer sur cette case, à pied (`None`) ou avec la monture donnée.
///
/// Les montures de la Mer (dauphin, baleine…) nagent : elles vont dans l'eau et touchent
/// la plage et les pontons, où l'on monte et descend.
/// Les autres montures vont partout où l'on peut marcher.
pub fn case_franchissable(case: Case, monture: Option<&Espece>) -> bool {
    match monture {
        Some(espece) => match espece.biome() {
            Biome::Mer => matches!(case, Case::Eau | Case::Plage | Case::Ponton),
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
        if case == Some(Case::Sortie) {
            partie.sortir_de_la_tour();
            return Evenement::SortieTour;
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

        if partie.animal_en(cible).is_some() {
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

/// Fait faire un pas au hasard aux monstres et aux animaux, sans qu'ils sortent de leur biome.
///
/// Chacun a une chance sur `CHANCE_DE_BOUGER` de bouger d'une case, dans une direction
/// au hasard. Il ne bouge que si la case est libre et de son biome ; un animal doit en plus
/// pouvoir y vivre (les poissons restent dans l'eau, le crabe sur la plage).
/// S'il ne peut pas aller par là, il reste sur place jusqu'au tour suivant.
pub fn deplacer_mobs(partie: &mut Partie) {
    for index in 0..partie.monstres.len() {
        let cible = match pas_au_hasard(partie, partie.monstres[index].position) {
            Some(cible) => cible,
            None => continue,
        };
        let biome = partie.monstres[index].biome;
        let bon_terrain = match partie.carte_actuelle().case(cible) {
            Some(case) => case.biome() == Some(biome) && case.est_praticable(),
            None => false,
        };
        if bon_terrain && case_libre_pour_un_mob(partie, cible) {
            partie.monstres[index].position = cible;
        }
    }

    for index in 0..partie.animaux.len() {
        let cible = match pas_au_hasard(partie, partie.animaux[index].position) {
            Some(cible) => cible,
            None => continue,
        };
        let espece = &partie.animaux[index].espece;
        let bon_terrain = match partie.carte_actuelle().case(cible) {
            Some(case) => case.biome() == Some(espece.biome()) && habitat_convient(espece, case),
            None => false,
        };
        if bon_terrain && case_libre_pour_un_mob(partie, cible) {
            partie.animaux[index].position = cible;
        }
    }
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
}

/// Indique si le héros peut poser le pied sur cette case : terrain praticable,
/// et ni PNJ, ni monstre, ni animal, ni boss dessus.
fn case_libre_a_pied(partie: &Partie, position: Position) -> bool {
    let praticable = match partie.carte_actuelle().case(position) {
        Some(case) => case.est_praticable(),
        None => false,
    };
    praticable
        && partie.pnj_en(position).is_none()
        && partie.monstre_en(position).is_none()
        && partie.animal_en(position).is_none()
        && partie.boss_en(position).is_none()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mode_de_jeu::parties::Personnage;
    use crate::monde::interieurs::{ARRIVEE, PLACE_DU_BOSS};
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
        // parcours à la nage (eau, plage et ponton) depuis le dauphin
        let nage = |p: Position| carte.case(p).is_some_and(|case| case_franchissable(case, Some(&Espece::Dauphin)));
        let mut vue = vec![false; carte.largeur() * carte.hauteur()];
        let mut file = vec![depart];
        let mut atteinte = false;
        while let Some(ici) = file.pop() {
            if ici == carte.tours[2] {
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
    fn on_entre_et_on_sort_des_trois_tours_et_chacune_a_son_boss() {
        let mut partie = partie_vide();
        for numero in [0, 1, 2] {
            let devant = partie.carte.tours[numero];
            partie.heros.position = devant;
            assert!(matches!(deplacer(&mut partie, Direction::Haut), Evenement::EntreeTour));
            assert_eq!(partie.lieu(), Lieu::Tour(numero));
            assert_eq!(partie.heros.position, ARRIVEE);
            assert_eq!(partie.monstres.len(), 1);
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
        let boss = partie.boss.position;
        partie.heros.position = Position { x: boss.x, y: boss.y + 1 };
        match deplacer(&mut partie, Direction::Haut) {
            Evenement::CombatBoss(replique) => assert!(replique.starts_with("Brieuc Plantadinho : ")),
            _ => panic!("Brieuc aurait dû barrer la route"),
        }
        assert_eq!(partie.heros.position, Position { x: boss.x, y: boss.y + 1 });
    }
}
