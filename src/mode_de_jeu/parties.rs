//! Une partie : la carte, le héros choisi, et tout ce qui vit sur la carte.

use crate::arsenal::elements::Element;
use crate::arsenal::objets::{Arme, Armure, Emplacement, Objet, Potion, TypeArmure};
use crate::mode_de_jeu::combat::{changer_element, distance, frapper, lancer_sort, CoupArme, Projectile, Sort, Souffle};
use crate::mode_de_jeu::equipement::{retirer_equipement, utiliser_objet};
use crate::mode_de_jeu::deplacement::{case_libre_a_pied, descendre, deplacer, monter, remettre_sur_la_carte, Action, Evenement, Position, DIRECTIONS};
use crate::monde::biomes::Biome;
use crate::monde::carte::{Carte, Case, HAUTEUR, LARGEUR};
use crate::monde::interieurs::{ARENE_FINALE, ARRIVEE, ARRIVEE_ARENE, PLACE_DE_BRIEUC, PLACE_DU_BOSS, PLACE_DU_COCHON_MOUTON, SALLE_DU_BOSS};
use crate::personnages::animaux::{Animal, Espece};
use crate::personnages::boss::Boss;
use crate::personnages::heros::{Heros, Monture};
use crate::personnages::monstre::{Monstre, TypeMonstre};
use crate::personnages::pnj::{Pnj, SituationMatteo, SITUATIONS_MATTEO};

/// Nombre de monstres ajoutés dans chaque biome.
const MONSTRES_PAR_BIOME: usize = 35;
/// Nombre d'animaux ajoutés dans chaque biome.
const ANIMAUX_PAR_BIOME: usize = 45;
/// Le long des côtes, une case d'eau sur `CHANCE_ANIMAL_COTIER` reçoit un dauphin ou une baleine.
const CHANCE_ANIMAL_COTIER: u32 = 15;
/// Aucun monstre à moins de cette distance (en cases) d'un départ de héros.
const ECART_DEPARTS: i32 = 12;
/// Aucun monstre à moins de cette distance d'une construction (villages, citadelle).
const ECART_CONSTRUCTIONS: i32 = 5;
/// Graine du hasard : la même à chaque partie, pour que le monde soit toujours le même.
const GRAINE: u64 = 2026;
/// Temps entre deux apparitions de Matteo près du héros, en secondes (fenêtre graphique).
pub const PERIODE_MATTEO: f32 = 60.0;
/// Matteo surgit aussi quand le héros change de biome, mais pas moins de 8 s après
/// sa dernière apparition (sinon, en longeant une frontière, il apparaîtrait sans arrêt).
pub const ATTENTE_MIN_MATTEO: f32 = 8.0;
/// Matteo apparaît à au moins 3 cases du héros, et au plus à 6 cases sur les côtés
/// et 4 en hauteur (l'écran est plus large que haut) : assez près pour être vu.
const MATTEO_DISTANCE_MIN: i32 = 3;
const MATTEO_ECART_X: i32 = 6;
const MATTEO_ECART_Y: i32 = 4;
/// Quand il est poursuivi, Matteo entre et sort juste hors de l'écran : à 11 cases du héros
/// s'il traverse de gauche à droite, à 8 s'il traverse de haut en bas.
/// Il reste dans une bande de 4 cases de part et d'autre du héros.
const POURSUITE_ECART_X: i32 = 11;
const POURSUITE_ECART_Y: i32 = 8;
/// Avance de Matteo sur l'animal qui le poursuit, en cases.
pub const AVANCE_MATTEO: usize = 2;

/// Les trois héros jouables.
#[derive(Clone, Copy, PartialEq)]
pub enum Personnage {
    Dimitri,
    Hugo,
    Martin,
}

/// Les héros dans l'ordre de l'écran de choix (et de la planche de sprites).
pub const PERSONNAGES: [Personnage; 3] = [Personnage::Dimitri, Personnage::Hugo, Personnage::Martin];

impl Personnage {
    pub fn nom(&self) -> &'static str {
        match self {
            Personnage::Dimitri => "Dimitri",
            Personnage::Hugo => "Hugo",
            Personnage::Martin => "Martin",
        }
    }

    pub fn titre(&self) -> &'static str {
        match self {
            Personnage::Dimitri => "Le Chevalier",
            Personnage::Hugo => "Le Rôdeur",
            Personnage::Martin => "Le Berserker",
        }
    }

    /// Le lieu où le héros commence l'aventure, pour l'affichage.
    pub fn lieu_de_depart(&self) -> &'static str {
        match self {
            Personnage::Dimitri => "la tour de Dimitri",
            Personnage::Hugo => "Soulaire-et-Bourg",
            Personnage::Martin => "Corné",
        }
    }

    /// La case où le héros commence l'aventure.
    pub fn depart(&self, carte: &Carte) -> Position {
        match self {
            Personnage::Dimitri => carte.tour_dimitri,
            Personnage::Hugo => carte.soulaire,
            Personnage::Martin => carte.corne,
        }
    }
}

/// Matteo qui traverse le coin en courant, un animal du biome à ses trousses.
/// Les deux suivent le même chemin, l'animal avec `AVANCE_MATTEO` cases de retard.
pub struct Poursuite {
    /// Les cases du trajet, d'un bord de l'écran à l'autre, en évitant les obstacles.
    chemin: Vec<Position>,
    /// Nombre de pas faits depuis le départ.
    pas: usize,
    pub poursuivant: Espece,
}

impl Poursuite {
    /// Une course déjà commencée (chez l'invité, qui la reçoit de l'hôte). `None` si le chemin est vide.
    pub fn en_cours(chemin: Vec<Position>, pas: usize, poursuivant: Espece) -> Option<Poursuite> {
        if chemin.is_empty() {
            return None;
        }
        Some(Poursuite { chemin, pas, poursuivant })
    }

    /// Les cases du trajet.
    pub fn chemin(&self) -> &[Position] {
        &self.chemin
    }

    /// Nombre de pas faits depuis le départ.
    pub fn pas(&self) -> usize {
        self.pas
    }

    /// La case de celui qui a `retard` pas de retard sur Matteo, il y a `avant` pas.
    /// (`case(0, 0)` : Matteo maintenant ; `case(AVANCE_MATTEO, 1)` : l'animal au pas d'avant.)
    pub fn case(&self, retard: usize, avant: usize) -> Position {
        let index = self.pas.saturating_sub(retard + avant);
        self.chemin[index.min(self.chemin.len() - 1)]
    }

    /// Matteo court-il vers la droite ? (Pour retourner les images.)
    pub fn vers_la_droite(&self) -> bool {
        self.chemin[self.chemin.len() - 1].x > self.chemin[0].x
    }

    /// Les deux sont arrivés au bout du chemin.
    fn est_finie(&self) -> bool {
        self.pas >= self.chemin.len() - 1 + AVANCE_MATTEO
    }
}

/// Ce que le héros a dans son sac au début : les trois armes, une armure d'écuyer
/// et quelques potions.
fn sac_de_depart() -> Vec<Objet> {
    let ecuyer = |emplacement| Objet::Armure(Armure { type_armure: TypeArmure::Ecuyer, emplacement });
    vec![
        Objet::Arme(Arme::Epee),
        Objet::Arme(Arme::Hache),
        Objet::Arme(Arme::Lance),
        ecuyer(Emplacement::Casque),
        ecuyer(Emplacement::Bustier),
        ecuyer(Emplacement::Jambiere),
        Objet::Potion(Potion::Soin),
        Objet::Potion(Potion::Soin),
        Objet::Potion(Potion::Force),
        Objet::Potion(Potion::Defense),
        Objet::Potion(Potion::Vitesse),
    ]
}

/// Où se trouve le héros : dans le monde, dans une tour de boss ou dans l'arène finale.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lieu {
    Monde,
    /// Une tour de boss : 0 forêt, 1 montagne, 2 mer (voir `Carte::tours`).
    Tour(usize),
    /// L'arène de l'ESEO, où attend Brieuc (voir `Carte::arene`).
    Arene,
}

impl Lieu {
    /// Numéro du lieu dans `Partie::ailleurs` : 0 le monde, puis les trois tours, puis l'arène.
    fn numero(&self) -> usize {
        match self {
            Lieu::Monde => 0,
            Lieu::Tour(n) => n + 1,
            Lieu::Arene => 4,
        }
    }
}

/// Les habitants d'un lieu qu'on a quitté, mis de côté en attendant qu'on y revienne.
struct Habitants {
    monstres: Vec<Monstre>,
    animaux: Vec<Animal>,
    pnjs: Vec<Pnj>,
}

impl Habitants {
    fn personne() -> Habitants {
        Habitants { monstres: Vec::new(), animaux: Vec::new(), pnjs: Vec::new() }
    }
}

/// Le héros de l'autre joueur, en multijoueur.
/// Les mêmes informations que pour le héros de `Partie` : voir `changer_de_point_de_vue`.
pub struct Compagnon {
    pub personnage: Personnage,
    pub heros: Heros,
    pub recharge: f32,
    pub element_sort: Element,
    pub point_de_reapparition: Position,
    pas_sur_mathis: u32,
    /// Ce qui lui est arrivé, en attendant d'être envoyé à l'autre joueur.
    pub evenements: Vec<Evenement>,
}

impl Compagnon {
    pub fn new(personnage: Personnage, heros: Heros) -> Compagnon {
        Compagnon {
            personnage,
            recharge: 0.0,
            element_sort: heros.competences.element,
            point_de_reapparition: heros.position,
            pas_sur_mathis: 0,
            evenements: Vec::new(),
            heros,
        }
    }
}

/// L'état complet du monde pendant une partie.
pub struct Partie {
    /// La carte du monde.
    pub carte: Carte,
    pub personnage: Personnage,
    pub heros: Heros,
    /// Le héros de l'autre joueur (`None` en solo).
    pub compagnon: Option<Compagnon>,
    /// Les monstres, animaux et PNJ du lieu où est le héros.
    pub monstres: Vec<Monstre>,
    pub animaux: Vec<Animal>,
    /// Personnages non joueurs : pour l'instant, Matteo dans ses différentes situations.
    pub pnjs: Vec<Pnj>,
    /// Brieuc Plantadinho, le boss final, dans l'arène de l'ESEO (sa position est dans l'arène).
    pub boss: Boss,
    /// Les sortilèges du héros en train de voler.
    pub sorts: Vec<Sort>,
    /// Les projectiles des ennemis en train de voler.
    pub projectiles: Vec<Projectile>,
    /// Les coups au corps à corps que les ennemis sont en train d'armer.
    pub coups_armes: Vec<CoupArme>,
    /// Le jet de flammes de Brieuc, s'il en crache un.
    pub souffle: Option<Souffle>,
    /// Secondes avant que le héros puisse attaquer de nouveau.
    pub recharge_heros: f32,
    /// L'élément de ses sortilèges, choisi à la molette.
    pub element_sort: Element,
    /// Où le héros revient après sa mort : la position de la dernière sauvegarde,
    /// sur la carte du monde (son départ s'il n'a jamais sauvegardé).
    pub point_de_reapparition: Position,
    /// Ce qui est arrivé au héros pendant le combat, en attendant d'être montré.
    pub evenements: Vec<Evenement>,
    /// Le lieu où est le héros.
    lieu: Lieu,
    /// La salle des tours de boss (la même pour les trois tours).
    salle: Carte,
    /// L'arène finale, à l'intérieur du bâtiment rond de l'ESEO.
    arene: Carte,
    /// Les habitants des autres lieux, rangés par `Lieu::numero`.
    /// La case du lieu actuel est vide : ses habitants sont dans `monstres`, `animaux`, `pnjs`.
    ailleurs: Vec<Habitants>,
    /// Nombre de pas faits sur les épaules de Mathis (il crie tous les 10 pas).
    pas_sur_mathis: u32,
    /// Index dans `pnjs` du Matteo qui apparaît de temps en temps près du héros
    /// (`None` quand il n'est pas là). Il est toujours le dernier de la liste.
    matteo_surprise: Option<usize>,
    /// Sa dernière situation, pour en changer à chaque fois.
    derniere_situation: Option<SituationMatteo>,
    /// Sa course, quand il est poursuivi par un animal.
    poursuite: Option<Poursuite>,
    /// Le hasard des apparitions de Matteo (différent à chaque partie).
    hasard: Hasard,
}

impl Partie {
    /// Crée une nouvelle partie : le héros choisi sur sa case de départ, Matteo un peu partout,
    /// puis des monstres et des animaux dans chaque biome.
    pub fn new(personnage: Personnage) -> Partie {
        let carte = Carte::new();
        let mut heros = Heros::new(personnage.nom(), Element::Feu, personnage.depart(&carte));
        let element_sort = heros.competences.element;
        let point_de_reapparition = heros.position;
        // l'équipement de départ, à choisir dans l'inventaire (touche E)
        heros.inventaire.sac = sac_de_depart();

        let animaux = vec![
            Animal::new(Espece::Cheval, Position { x: 69, y: 111 }), // à côté du lampadaire
            // dans l'eau, contre le ponton du port : c'est lui qui emmène sur l'île de sable
            Animal::new(Espece::Dauphin, Position { x: 358, y: 149 }),
        ];
        let pnjs = vec![
            Pnj::matteo(SituationMatteo::VendeurDeCailloux, Position { x: 70, y: 104 }),
            Pnj::matteo(SituationMatteo::CoinceDansUnArbre, Position { x: 101, y: 140 }),
            Pnj::matteo(SituationMatteo::PerduDansLeDesert, Position { x: 411, y: 45 }),
            Pnj::matteo(SituationMatteo::DuelAvecUnPingouin, Position { x: 294, y: 65 }),
            Pnj::matteo(SituationMatteo::SurUneBaleine, Position { x: 150, y: 240 }),
        ];

        // un boss par tour : Maëlys dans la forêt, Pimprenelle (et son cochon-mouton) dans la montagne,
        // Mathis dans la mer
        let mut tours = Vec::new();
        for (type_boss, biome) in [
            (TypeMonstre::Maelys, Biome::Foret),
            (TypeMonstre::Pimprenelle, Biome::Montagne),
            (TypeMonstre::Mathis, Biome::Mer),
        ] {
            let mut habitants = Habitants::personne();
            let avec_cochon_mouton = matches!(type_boss, TypeMonstre::Pimprenelle);
            habitants.monstres.push(Monstre::new(type_boss, biome, PLACE_DU_BOSS));
            if avec_cochon_mouton {
                habitants.monstres.push(Monstre::new(TypeMonstre::CochonMouton, biome, PLACE_DU_COCHON_MOUTON));
            }
            tours.push(habitants);
        }
        let boss = Boss::brieuc(PLACE_DE_BRIEUC);

        let mut partie = Partie {
            carte,
            personnage,
            heros,
            compagnon: None,
            monstres: Vec::new(),
            animaux,
            pnjs,
            boss,
            sorts: Vec::new(),
            projectiles: Vec::new(),
            coups_armes: Vec::new(),
            souffle: None,
            recharge_heros: 0.0,
            element_sort,
            point_de_reapparition,
            evenements: Vec::new(),
            lieu: Lieu::Monde,
            salle: Carte::depuis_plan(SALLE_DU_BOSS),
            arene: Carte::depuis_plan(ARENE_FINALE),
            ailleurs: Vec::new(),
            pas_sur_mathis: 0,
            matteo_surprise: None,
            derniere_situation: None,
            poursuite: None,
            hasard: Hasard::new(graine_du_moment()),
        };
        // le monde (son numéro est 0 : ses habitants sont sortis), puis les tours, puis l'arène
        // (Brieuc n'est pas un monstre : il est à part, dans `boss`)
        partie.ailleurs.push(Habitants::personne());
        partie.ailleurs.append(&mut tours);
        partie.ailleurs.push(Habitants::personne());
        partie.peupler();
        partie
    }

    /// Applique une action du joueur et renvoie ce qui s'est passé.
    ///
    /// Renvoie `None` quand le joueur quitte la partie.
    pub fn executer(&mut self, action: Action) -> Option<Evenement> {
        // mort, le héros ne peut que réapparaître (ou quitter)
        if self.heros_est_mort() && !matches!(action, Action::Reapparaitre | Action::Quitter) {
            return Some(Evenement::PasPret);
        }
        match action {
            Action::Bouger(direction) => Some(deplacer(self, direction)),
            Action::Interagir => match self.heros.monture {
                Some(_) => Some(descendre(self)),
                None => Some(monter(self)),
            },
            Action::Frapper(visee) => Some(frapper(self, visee)),
            Action::LancerSort(visee) => Some(lancer_sort(self, visee)),
            Action::ChangerElement(sens) => Some(changer_element(self, sens)),
            Action::UtiliserObjet(index) => Some(utiliser_objet(self, index)),
            Action::Retirer(equipement) => Some(retirer_equipement(self, &equipement)),
            Action::Ameliorer(amelioration) => match self.heros.ameliorer(amelioration) {
                Ok(()) => Some(Evenement::CompetenceAmelioree(amelioration)),
                Err(raison) => Some(Evenement::AmeliorationImpossible(raison)),
            },
            Action::Reapparaitre => Some(self.reapparaitre()),
            Action::Quitter => None,
        }
    }

    /// Le héros est-il à 0 PV (en attente de réapparition) ?
    pub fn heros_est_mort(&self) -> bool {
        self.heros.competences.pv <= 0.0
    }

    /// Le compagnon est-il là, et vivant ?
    pub fn compagnon_vivant(&self) -> bool {
        match &self.compagnon {
            Some(compagnon) => compagnon.heros.competences.pv > 0.0,
            None => false,
        }
    }

    /// La case du héros vivant le plus proche (celui que vise un ennemi).
    pub fn heros_le_plus_proche(&self, position: Position) -> Position {
        let moi = self.heros.position;
        match &self.compagnon {
            Some(compagnon) if compagnon.heros.competences.pv > 0.0 => {
                let lui = compagnon.heros.position;
                if self.heros_est_mort() || distance(position, lui) < distance(position, moi) { lui } else { moi }
            }
            Some(_) | None => moi,
        }
    }

    /// Ramène le héros mort à son point de réapparition, avec tous ses PV.
    /// À deux, si l'autre se bat encore dans une tour ou l'arène, il revient à l'entrée de la salle.
    /// Sa monture reste où il est tombé ; il garde son inventaire, son niveau et son xp.
    fn reapparaitre(&mut self) -> Evenement {
        if !self.heros_est_mort() {
            return Evenement::PasPret;
        }
        if let Some(monture) = self.heros.descendre() {
            let ici = self.heros.position;
            remettre_sur_la_carte(self, monture, ici);
        }
        if self.lieu != Lieu::Monde && self.compagnon_vivant() {
            let entree = if self.lieu == Lieu::Arene { ARRIVEE_ARENE } else { ARRIVEE };
            self.heros.position = self.place_libre_pres_de(entree);
        } else {
            self.sortir(); // ne fait rien si on est déjà dans le monde
            self.heros.position = self.point_de_reapparition;
        }
        self.heros.competences.pv = self.heros.competences.pv_max;
        Evenement::Reapparition
    }

    /// Fait apparaître Matteo pas loin du héros, dans une situation différente de la précédente.
    ///
    /// Une fois sur trois, il traverse le coin en courant, poursuivi par un animal du biome ;
    /// sinon il est dans une scène qui va avec le terrain (sur l'eau face à une baleine,
    /// sur une serviette dans le sable...).
    /// C'est toujours le même Matteo « surprise » qui se déplace : il ne s'accumule pas.
    /// Renvoie `None` si aucune place libre n'a été trouvée autour du héros.
    pub fn faire_apparaitre_matteo(&mut self) -> Option<Evenement> {
        if self.lieu != Lieu::Monde || self.carte.est_interieur(self.heros.position) {
            return None; // pas de Matteo dans les tours (enfin, pas encore)
        }
        let precedente = self.derniere_situation;
        if precedente != Some(SituationMatteo::PoursuiviParUnAnimal) && self.hasard.entier(3) == 0 {
            if let Some(poursuite) = self.preparer_poursuite() {
                self.placer_matteo(SituationMatteo::PoursuiviParUnAnimal, poursuite.case(0, 0));
                self.poursuite = Some(poursuite);
                return Some(Evenement::MatteoApparait);
            }
        }
        for _essai in 0..200 {
            let dx = self.hasard.entier((2 * MATTEO_ECART_X + 1) as u32) as i32 - MATTEO_ECART_X;
            let dy = self.hasard.entier((2 * MATTEO_ECART_Y + 1) as u32) as i32 - MATTEO_ECART_Y;
            if dx.abs().max(dy.abs()) < MATTEO_DISTANCE_MIN {
                continue;
            }
            let position = Position { x: self.heros.position.x + dx, y: self.heros.position.y + dy };
            let case = match self.carte.case(position) {
                Some(case) => case,
                None => continue, // hors de la carte
            };
            if !self.place_pour_matteo(position) {
                continue;
            }
            let mut possibles = Vec::new();
            for situation in SITUATIONS_MATTEO {
                if Some(situation) != precedente && situation_convient(situation, case) {
                    possibles.push(situation);
                }
            }
            if possibles.is_empty() {
                continue;
            }
            let situation = possibles[self.hasard.entier(possibles.len() as u32) as usize];
            self.placer_matteo(situation, position);
            self.poursuite = None;
            return Some(Evenement::MatteoApparait);
        }
        None
    }

    /// Un entier au hasard entre 0 et `max - 1` (pour les déplacements des mobs).
    pub fn tirer_au_hasard(&mut self, max: u32) -> u32 {
        self.hasard.entier(max)
    }

    /// Le biome où se trouve le héros (`None` dans une construction).
    pub fn biome_du_heros(&self) -> Option<Biome> {
        match self.carte_actuelle().case(self.heros.position) {
            Some(case) => case.biome(),
            None => None,
        }
    }

    /// Le lieu où est le héros.
    pub fn lieu(&self) -> Lieu {
        self.lieu
    }

    /// La carte du lieu où est le héros.
    pub fn carte_actuelle(&self) -> &Carte {
        match self.lieu {
            Lieu::Monde => &self.carte,
            Lieu::Tour(_) => &self.salle,
            Lieu::Arene => &self.arene,
        }
    }

    /// Le compagnon est-il sur cette case ?
    pub fn compagnon_en(&self, position: Position) -> bool {
        match &self.compagnon {
            Some(compagnon) => compagnon.heros.position == position,
            None => false,
        }
    }

    /// Échange mon héros et celui du compagnon (pour jouer une action à sa place).
    /// Il faut l'appeler deux fois : avant l'action, puis après pour revenir.
    pub fn changer_de_point_de_vue(&mut self) {
        if let Some(compagnon) = &mut self.compagnon {
            std::mem::swap(&mut self.heros, &mut compagnon.heros);
            std::mem::swap(&mut self.personnage, &mut compagnon.personnage);
            std::mem::swap(&mut self.recharge_heros, &mut compagnon.recharge);
            std::mem::swap(&mut self.element_sort, &mut compagnon.element_sort);
            std::mem::swap(&mut self.point_de_reapparition, &mut compagnon.point_de_reapparition);
            std::mem::swap(&mut self.pas_sur_mathis, &mut compagnon.pas_sur_mathis);
            std::mem::swap(&mut self.evenements, &mut compagnon.evenements);
        }
    }

    /// L'autre joueur arrive dans la partie, là où est son héros (ou juste à côté).
    pub fn accueillir(&mut self, personnage: Personnage, mut heros: Heros) {
        heros.position = self.place_libre_pres_de(heros.position);
        self.compagnon = Some(Compagnon::new(personnage, heros));
    }

    /// L'autre joueur s'en va ; sa monture reste là où il était.
    pub fn dire_au_revoir(&mut self) {
        if let Some(mut compagnon) = self.compagnon.take() {
            if let Some(monture) = compagnon.heros.descendre() {
                remettre_sur_la_carte(self, monture, compagnon.heros.position);
            }
        }
    }

    /// Cette case, ou une case voisine si quelqu'un l'occupe déjà.
    fn place_libre_pres_de(&self, position: Position) -> Position {
        if position != self.heros.position && case_libre_a_pied(self, position) {
            return position;
        }
        for direction in DIRECTIONS {
            let voisine = position.voisine(direction);
            if voisine != self.heros.position && case_libre_a_pied(self, voisine) {
                return voisine;
            }
        }
        position
    }

    /// Chez l'invité : remplace le lieu et ses habitants par ceux reçus de l'hôte.
    pub fn installer(&mut self, lieu: Lieu, monstres: Vec<Monstre>, animaux: Vec<Animal>, pnjs: Vec<Pnj>, poursuite: Option<Poursuite>) {
        self.lieu = lieu;
        self.monstres = monstres;
        self.animaux = animaux;
        self.pnjs = pnjs;
        // le Matteo qui court est toujours le dernier de la liste
        self.matteo_surprise = match poursuite {
            Some(_) => self.pnjs.len().checked_sub(1),
            None => None,
        };
        self.poursuite = poursuite;
    }

    /// Le compagnon descend de son animal (l'animal reste là où il était).
    fn faire_descendre_le_compagnon(&mut self) {
        if let Some(compagnon) = &mut self.compagnon {
            match compagnon.heros.monture.take() {
                Some(Monture::Animal(mut animal)) => {
                    animal.position = compagnon.heros.position;
                    self.animaux.push(animal);
                }
                autre => compagnon.heros.monture = autre, // à pied, ou sur Mathis : on remet
            }
        }
    }

    /// Place le compagnon à côté du héros (quand le groupe change de lieu).
    fn placer_le_compagnon(&mut self) {
        let position = self.place_libre_pres_de(self.heros.position);
        if let Some(compagnon) = &mut self.compagnon {
            compagnon.heros.position = position;
        }
    }

    /// Le boss qui se trouve à cette position de l'arène, s'il y en a un (et s'il n'est pas vaincu).
    pub fn boss_en(&self, position: Position) -> Option<&Boss> {
        if self.lieu == Lieu::Arene && self.boss.position == position && self.boss.competences.pv > 0.0 {
            Some(&self.boss)
        } else {
            None
        }
    }

    /// La position du héros sur la carte du monde : devant la tour ou l'arène où il se trouve,
    /// ou devant la tour de Dimitri s'il est chez lui.
    pub fn position_dans_le_monde(&self) -> Position {
        match self.lieu {
            Lieu::Monde => self.carte.position_exterieure(self.heros.position),
            Lieu::Tour(n) => self.devant_la_tour(n),
            Lieu::Arene => self.carte.arene,
        }
    }

    /// La case devant la porte d'une tour de boss.
    fn devant_la_tour(&self, numero: usize) -> Position {
        self.carte.tours[numero]
    }

    /// Le héros entre dans une tour de boss et arrive au bas de la salle ; son compagnon le suit.
    pub fn entrer_dans_la_tour(&mut self, numero: usize) {
        self.faire_descendre_le_compagnon(); // pendant qu'on est encore dehors : l'animal reste dehors
        self.changer_de_lieu(Lieu::Tour(numero));
        self.heros.position = ARRIVEE;
        self.placer_le_compagnon();
    }

    /// Le héros entre dans l'arène finale et arrive au bas du cercle, face à Brieuc ; son compagnon le suit.
    pub fn entrer_dans_l_arene(&mut self) {
        self.faire_descendre_le_compagnon();
        self.changer_de_lieu(Lieu::Arene);
        self.heros.position = ARRIVEE_ARENE;
        self.placer_le_compagnon();
    }

    /// Le héros sort de la tour ou de l'arène et se retrouve devant sa porte, son compagnon à côté.
    /// (Dans le monde, rien ne change.)
    pub fn sortir(&mut self) {
        let devant = self.position_dans_le_monde();
        if self.lieu != Lieu::Monde {
            self.changer_de_lieu(Lieu::Monde);
            self.heros.position = devant;
            self.placer_le_compagnon();
        }
    }

    /// Range les habitants du lieu qu'on quitte et sort ceux du lieu où l'on arrive.
    fn changer_de_lieu(&mut self, lieu: Lieu) {
        if self.lieu == Lieu::Monde {
            self.retirer_matteo_surprise(); // il ne nous suit pas
        }
        let depart = self.lieu.numero();
        let arrivee = lieu.numero();
        // `swap` échange deux valeurs sans les copier
        std::mem::swap(&mut self.monstres, &mut self.ailleurs[depart].monstres);
        std::mem::swap(&mut self.animaux, &mut self.ailleurs[depart].animaux);
        std::mem::swap(&mut self.pnjs, &mut self.ailleurs[depart].pnjs);
        std::mem::swap(&mut self.monstres, &mut self.ailleurs[arrivee].monstres);
        std::mem::swap(&mut self.animaux, &mut self.ailleurs[arrivee].animaux);
        std::mem::swap(&mut self.pnjs, &mut self.ailleurs[arrivee].pnjs);
        self.lieu = lieu;
        // les sorts, les projectiles et les coups en cours restent dans l'ancien lieu
        self.sorts.clear();
        self.projectiles.clear();
        self.coups_armes.clear();
        self.souffle = None;
    }

    /// Enlève le Matteo « surprise » (et sa course), s'il est là.
    fn retirer_matteo_surprise(&mut self) {
        self.poursuite = None;
        // il est le dernier de la liste : l'enlever ne change pas l'index des autres
        if let Some(index) = self.matteo_surprise.take() {
            self.pnjs.remove(index);
        }
    }

    /// Compte un pas sur les épaules de Mathis. Renvoie `true` tous les 10 pas : il crie.
    pub fn compter_pas_sur_mathis(&mut self) -> bool {
        self.pas_sur_mathis += 1;
        self.pas_sur_mathis.is_multiple_of(10)
    }

    /// Remet à zéro le compte des pas sur Mathis (quand on monte sur lui).
    pub fn oublier_pas_sur_mathis(&mut self) {
        self.pas_sur_mathis = 0;
    }

    /// La course de Matteo, s'il est en train d'être poursuivi.
    pub fn poursuite(&self) -> Option<&Poursuite> {
        self.poursuite.as_ref()
    }

    /// Ce PNJ est-il le Matteo qui court ? (Il est alors dessiné à part, avec son poursuivant.)
    pub fn est_matteo_en_fuite(&self, index: usize) -> bool {
        self.poursuite.is_some() && self.matteo_surprise == Some(index)
    }

    /// Fait faire un pas à Matteo et à l'animal qui le poursuit.
    /// Arrivés au bout du chemin (hors de l'écran), Matteo disparaît.
    pub fn avancer_poursuite(&mut self) {
        let (finie, position) = match &mut self.poursuite {
            Some(poursuite) => {
                poursuite.pas += 1;
                (poursuite.est_finie(), poursuite.case(0, 0))
            }
            None => return,
        };
        if finie {
            self.retirer_matteo_surprise();
        } else if let Some(index) = self.matteo_surprise {
            self.pnjs[index].position = position;
        }
    }

    /// Met le Matteo surprise à cette place, dans cette situation.
    fn placer_matteo(&mut self, situation: SituationMatteo, position: Position) {
        let matteo = Pnj::matteo(situation, position);
        match self.matteo_surprise {
            Some(index) => self.pnjs[index] = matteo,
            None => {
                self.pnjs.push(matteo);
                self.matteo_surprise = Some(self.pnjs.len() - 1);
            }
        }
        self.derniere_situation = Some(situation);
    }

    /// Personne n'est sur la case (le Matteo surprise lui-même ne compte pas : il va bouger).
    fn place_pour_matteo(&self, position: Position) -> bool {
        let pnj_gene = match self.pnj_en(position) {
            Some(index) => Some(index) != self.matteo_surprise,
            None => false,
        };
        !pnj_gene
            && self.monstre_en(position).is_none()
            && self.animal_en(position).is_none()
            && !self.compagnon_en(position)
    }

    /// Prépare une course de Matteo d'un bord de l'écran à l'autre, en passant près du héros.
    ///
    /// Sur terre, un animal du biome le poursuit ; sur l'eau, Matteo nage et c'est un requin.
    /// Sur une plage trop étroite pour courir, il se jette à l'eau.
    fn preparer_poursuite(&mut self) -> Option<Poursuite> {
        let case_heros = self.carte.case(self.heros.position)?;
        let biome = case_heros.biome()?; // pas de course dans un village ou à la citadelle
        if case_heros != Case::Eau {
            let poursuivant = match biome {
                Biome::Foret => Espece::Loup,
                Biome::Desert => Espece::Lion,
                Biome::Mer => Espece::CrabeGeant,
                Biome::Montagne => Espece::Ours,
            };
            if let Some(chemin) = self.chemin_de_fuite(false) {
                return Some(Poursuite { chemin, pas: 0, poursuivant });
            }
        }
        if biome == Biome::Mer {
            if let Some(chemin) = self.chemin_de_fuite(true) {
                return Some(Poursuite { chemin, pas: 0, poursuivant: Espece::Requin });
            }
        }
        None
    }

    /// Un chemin de fuite en travers de l'écran ; s'il n'y a pas de passage, de haut en bas.
    fn chemin_de_fuite(&mut self, a_la_nage: bool) -> Option<Vec<Position>> {
        let sens = if self.hasard.entier(2) == 0 { 1 } else { -1 };
        match self.chemin_entre_deux_bords(true, sens, a_la_nage) {
            Some(chemin) => Some(chemin),
            None => self.chemin_entre_deux_bords(false, sens, a_la_nage),
        }
    }

    /// Cherche un chemin d'un bord à l'autre de la zone autour du héros, en évitant les obstacles.
    /// `horizontal` : de gauche à droite (ou l'inverse si `sens` vaut -1) ; sinon de haut en bas.
    ///
    /// C'est un parcours en largeur : on part de toutes les cases libres du bord de départ,
    /// on avance case par case autour des obstacles, et le premier chemin qui touche
    /// le bord d'arrivée est le plus court.
    fn chemin_entre_deux_bords(&mut self, horizontal: bool, sens: i32, a_la_nage: bool) -> Option<Vec<Position>> {
        let heros = self.heros.position;
        // la zone de recherche, en cases autour du héros
        let (ecart_x, ecart_y) = if horizontal { (POURSUITE_ECART_X, MATTEO_ECART_Y) } else { (MATTEO_ECART_Y, POURSUITE_ECART_Y) };
        let gauche = heros.x - ecart_x;
        let haut = heros.y - ecart_y;
        let largeur = 2 * ecart_x + 1;
        let hauteur = 2 * ecart_y + 1;
        let indice = |p: Position| -> Option<usize> {
            let (i, j) = (p.x - gauche, p.y - haut);
            if i < 0 || j < 0 || i >= largeur || j >= hauteur {
                None
            } else {
                Some((j * largeur + i) as usize)
            }
        };
        // « avancer » : le pas qui rapproche de l'arrivée ; « cote » : le pas de côté
        let (avancer, cote) = if horizontal { ((sens, 0), (0, 1)) } else { ((0, sens), (1, 0)) };
        let ecart = if horizontal { ecart_x } else { ecart_y };
        let arrivee = |p: Position| -> bool {
            if horizontal {
                p.x == heros.x + sens * ecart
            } else {
                p.y == heros.y + sens * ecart
            }
        };

        // pour chaque case atteinte : la case d'où l'on vient (Some(None) pour une case de départ)
        let mut venue: Vec<Option<Option<Position>>> = vec![None; (largeur * hauteur) as usize];
        let mut file = Vec::new();
        // les cases du bord de départ, dans un ordre décalé au hasard pour varier les trajets
        let nombre = if horizontal { hauteur } else { largeur };
        let decalage = self.hasard.entier(nombre as u32) as i32;
        for k in 0..nombre {
            let k = (k + decalage) % nombre;
            let depart = if horizontal {
                Position { x: heros.x - sens * ecart, y: haut + k }
            } else {
                Position { x: gauche + k, y: heros.y - sens * ecart }
            };
            if self.case_de_fuite(depart, a_la_nage) {
                if let Some(i) = indice(depart) {
                    venue[i] = Some(None);
                    file.push(depart);
                }
            }
        }

        // parcours en largeur : `file` grandit à la fin, on la lit depuis le début
        let mut lu = 0;
        while lu < file.len() {
            let ici = file[lu];
            lu += 1;
            if arrivee(ici) {
                // arrivé : on remonte le chemin à l'envers grâce à `venue`
                let mut chemin = vec![ici];
                let mut courante = ici;
                while let Some(Some(Some(avant))) = indice(courante).map(|i| venue[i]) {
                    chemin.push(avant);
                    courante = avant;
                }
                chemin.reverse();
                return Some(chemin);
            }
            // d'abord vers l'arrivée, puis sur les côtés dans un ordre au hasard
            let signe = if self.hasard.entier(2) == 0 { 1 } else { -1 };
            let voisines = [
                Position { x: ici.x + avancer.0, y: ici.y + avancer.1 },
                Position { x: ici.x + signe * cote.0, y: ici.y + signe * cote.1 },
                Position { x: ici.x - signe * cote.0, y: ici.y - signe * cote.1 },
                Position { x: ici.x - avancer.0, y: ici.y - avancer.1 },
            ];
            for voisine in voisines {
                if let Some(i) = indice(voisine) {
                    if venue[i].is_none() && self.case_de_fuite(voisine, a_la_nage) {
                        venue[i] = Some(Some(ici));
                        file.push(voisine);
                    }
                }
            }
        }
        None
    }

    /// Matteo peut-il courir (ou nager) sur cette case ?
    fn case_de_fuite(&self, position: Position, a_la_nage: bool) -> bool {
        let bon_terrain = match self.carte.case(position) {
            Some(case) if a_la_nage => case == Case::Eau,
            Some(case) => case.est_praticable(),
            None => false,
        };
        bon_terrain && self.place_pour_matteo(position)
    }

    /// Index du monstre qui se trouve à cette position, ou `None`.
    pub fn monstre_en(&self, position: Position) -> Option<usize> {
        for (index, monstre) in self.monstres.iter().enumerate() {
            if monstre.position == position {
                return Some(index);
            }
        }
        None
    }

    /// Index du PNJ qui se trouve à cette position, ou `None`.
    pub fn pnj_en(&self, position: Position) -> Option<usize> {
        for (index, pnj) in self.pnjs.iter().enumerate() {
            if pnj.position == position {
                return Some(index);
            }
        }
        None
    }

    /// Index de l'animal qui se trouve à cette position, ou `None`.
    pub fn animal_en(&self, position: Position) -> Option<usize> {
        for (index, animal) in self.animaux.iter().enumerate() {
            if animal.position == position {
                return Some(index);
            }
        }
        None
    }

    /// Ajoute des monstres et des animaux dans chaque biome, toujours aux mêmes places.
    fn peupler(&mut self) {
        let mut hasard = Hasard::new(GRAINE);
        for biome in [Biome::Foret, Biome::Desert, Biome::Mer, Biome::Montagne] {
            let mut ajoutes = 0;
            let mut essais = 0;
            while ajoutes < MONSTRES_PAR_BIOME && essais < 50_000 {
                essais += 1;
                let position = hasard.position();
                if self.place_pour_un_monstre(position, biome) {
                    self.monstres.push(Monstre::new(type_au_hasard(&mut hasard), biome, position));
                    ajoutes += 1;
                }
            }

            let mut ajoutes = 0;
            let mut essais = 0;
            while ajoutes < ANIMAUX_PAR_BIOME && essais < 50_000 {
                essais += 1;
                let position = hasard.position();
                let mut especes = especes_du_biome(biome);
                let index = hasard.entier(especes.len() as u32) as usize;
                let espece = especes.remove(index);
                if self.place_pour_un_animal(position, biome, &espece) {
                    self.animaux.push(Animal::new(espece, position));
                    ajoutes += 1;
                }
            }
        }

        // des dauphins et des baleines le long des côtes, pour partir en mer
        for y in 0..self.carte.hauteur() as i32 {
            for x in 0..self.carte.largeur() as i32 {
                let position = Position { x, y };
                if !self.est_au_bord_de_l_eau(position) || hasard.entier(CHANCE_ANIMAL_COTIER) != 0 {
                    continue;
                }
                let espece = if hasard.entier(3) == 0 { Espece::Baleine } else { Espece::Dauphin };
                if self.place_pour_un_animal(position, Biome::Mer, &espece) {
                    self.animaux.push(Animal::new(espece, position));
                }
            }
        }
    }

    /// Une case d'eau collée à une plage ou à un ponton : on peut y monter depuis la terre.
    fn est_au_bord_de_l_eau(&self, position: Position) -> bool {
        if self.carte.case(position) != Some(Case::Eau) {
            return false;
        }
        DIRECTIONS
            .iter()
            .any(|direction| matches!(self.carte.case(position.voisine(*direction)), Some(Case::Plage) | Some(Case::Ponton)))
    }

    /// Un monstre va sur une case libre où l'on marche, dans son biome,
    /// loin des départs des héros et des constructions.
    fn place_pour_un_monstre(&self, position: Position, biome: Biome) -> bool {
        let case = match self.carte.case(position) {
            Some(case) => case,
            None => return false,
        };
        case.biome() == Some(biome)
            && case.est_praticable()
            && self.est_libre(position)
            && self.loin_des_departs(position, ECART_DEPARTS)
            && self.loin_des_constructions(position)
    }

    /// Un animal va sur une case libre de son biome où il peut vivre.
    fn place_pour_un_animal(&self, position: Position, biome: Biome, espece: &Espece) -> bool {
        let case = match self.carte.case(position) {
            Some(case) => case,
            None => return false,
        };
        case.biome() == Some(biome)
            && habitat_convient(espece, case)
            && self.est_libre(position)
            && self.loin_des_departs(position, 3)
    }

    /// Personne n'est déjà sur cette case du monde (ni le héros).
    fn est_libre(&self, position: Position) -> bool {
        self.monstre_en(position).is_none()
            && self.animal_en(position).is_none()
            && self.pnj_en(position).is_none()
            && position != self.heros.position
    }

    /// La case est à plus de `ecart` cases de chaque départ de héros.
    fn loin_des_departs(&self, position: Position, ecart: i32) -> bool {
        for personnage in PERSONNAGES {
            let depart = personnage.depart(&self.carte);
            if (position.x - depart.x).abs() <= ecart && (position.y - depart.y).abs() <= ecart {
                return false;
            }
        }
        true
    }

    /// Aucune case sans biome (maison, rempart, dalle...) autour de la position.
    fn loin_des_constructions(&self, position: Position) -> bool {
        for dy in -ECART_CONSTRUCTIONS..=ECART_CONSTRUCTIONS {
            for dx in -ECART_CONSTRUCTIONS..=ECART_CONSTRUCTIONS {
                let voisine = Position { x: position.x + dx, y: position.y + dy };
                if let Some(case) = self.carte.case(voisine) {
                    if case.biome().is_none() {
                        return false;
                    }
                }
            }
        }
        true
    }
}

/// Les poissons et les grands animaux marins restent dans l'eau, le crabe va dans l'eau
/// et sur la plage ; les autres marchent.
pub fn habitat_convient(espece: &Espece, case: Case) -> bool {
    match espece {
        Espece::Dauphin | Espece::Baleine | Espece::Poisson | Espece::Requin => case == Case::Eau,
        Espece::CrabeGeant => matches!(case, Case::Eau | Case::Plage),
        Espece::Cheval | Espece::Vache | Espece::Cochon | Espece::Loup | Espece::Mouton => case.est_praticable(),
        Espece::Elephant | Espece::Lion | Espece::Girafe | Espece::Zebre => case.est_praticable(),
        Espece::Cerf | Espece::Ours | Espece::Pingouin | Espece::Lynx => case.est_praticable(),
    }
}

/// Les espèces qui vivent dans un biome (d'après `Espece::biome`).
fn especes_du_biome(biome: Biome) -> Vec<Espece> {
    let toutes = vec![
        Espece::Cheval,
        Espece::Vache,
        Espece::Cochon,
        Espece::Loup,
        Espece::Mouton,
        Espece::Elephant,
        Espece::Lion,
        Espece::Girafe,
        Espece::Zebre,
        Espece::Dauphin,
        Espece::CrabeGeant,
        Espece::Baleine,
        Espece::Poisson,
        Espece::Requin,
        Espece::Cerf,
        Espece::Ours,
        Espece::Pingouin,
        Espece::Lynx,
    ];
    let mut du_biome = Vec::new();
    for espece in toutes {
        if espece.biome() == biome {
            du_biome.push(espece);
        }
    }
    du_biome
}

/// Un type de monstre au hasard : beaucoup de gobelins, peu de dragons.
fn type_au_hasard(hasard: &mut Hasard) -> TypeMonstre {
    let tirage = hasard.entier(100);
    if tirage < 30 {
        TypeMonstre::Gobelin
    } else if tirage < 55 {
        TypeMonstre::Squelette
    } else if tirage < 75 {
        TypeMonstre::Sorciere
    } else if tirage < 90 {
        TypeMonstre::Geant
    } else {
        TypeMonstre::Dragon
    }
}

/// Indique si Matteo peut être dans cette situation sur cette case.
fn situation_convient(situation: SituationMatteo, case: Case) -> bool {
    match situation {
        SituationMatteo::SurUneBaleine => case == Case::Eau,
        SituationMatteo::PerduDansLeDesert => matches!(case, Case::Sable | Case::Plage),
        SituationMatteo::DuelAvecUnPingouin => matches!(case, Case::Neige | Case::LacGele),
        SituationMatteo::CoinceDansUnArbre => case == Case::Herbe,
        SituationMatteo::VendeurDeCailloux => case.est_praticable(),
        SituationMatteo::PoursuiviParUnAnimal => false, // préparé à part (`preparer_poursuite`)
    }
}

/// Une graine tirée de l'horloge : elle change à chaque lancement du jeu.
fn graine_du_moment() -> u64 {
    match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(duree) => duree.as_nanos() as u64,
        Err(_) => GRAINE, // horloge réglée avant 1970 : on garde la graine fixe
    }
}

/// Un petit générateur de nombres pseudo-aléatoires : la même graine donne
/// toujours la même suite de nombres.
struct Hasard {
    etat: u64,
}

impl Hasard {
    fn new(graine: u64) -> Hasard {
        Hasard { etat: graine }
    }

    /// Un entier entre 0 et `max - 1`.
    fn entier(&mut self, max: u32) -> u32 {
        // Formule classique (congruence linéaire) : on multiplie, on ajoute,
        // et on garde les bits du haut, les plus « mélangés ».
        self.etat = self.etat.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        ((self.etat >> 33) % max as u64) as u32
    }

    /// Une case au hasard sur la carte.
    fn position(&mut self) -> Position {
        Position {
            x: self.entier(LARGEUR as u32) as i32,
            y: self.entier(HAUTEUR as u32) as i32,
        }
    }
}
