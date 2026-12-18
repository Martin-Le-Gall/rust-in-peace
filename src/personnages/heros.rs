use crate::arsenal::competences::{Amelioration, Competences};
use crate::arsenal::elements::Element;
use crate::arsenal::inventaire::Inventaire;
use crate::arsenal::objets::Caracteristique;
use crate::mode_de_jeu::deplacement::Position;
use crate::personnages::animaux::Animal;
use crate::personnages::entite::Entite;
use crate::personnages::monstre::Monstre;

const XP_MAX_DEPART: u32 = 100;

pub enum Monture {
    Animal(Animal),
    Mathis(Monstre),
}

pub struct Bonus {
    pub caracteristique: Caracteristique,
    pub valeur: u32,
    pub reste: f32,
}

pub struct Heros {
    pub nom: String,
    pub position: Position,
    pub niveau: u32,
    pub xp: u32,
    pub xp_max: u32,
    pub points_competence: u32,
    pub competences: Competences,
    pub inventaire: Inventaire,
    pub bonus: Vec<Bonus>,
    pub monture: Option<Monture>,
}

impl Heros {
    /// Crée un héros de niveau 1, avec les stats de départ et un inventaire vide.
    pub fn new(nom: &str, element: Element, position: Position) -> Self {
        Self {
            nom: nom.to_string(),
            position,
            niveau: 1,
            xp: 0,
            xp_max: XP_MAX_DEPART,
            points_competence: 0,
            competences: Competences {
                pv: 100.0,
                pv_max: 100.0,
                force: 50,
                portee: 3,
                regeneration: 1,
                defense: 5,
                vitesse_attaque: 50,
                element,
            },
            inventaire: Inventaire::new(),
            bonus: Vec::new(),
            monture: None,
        }
    }

    /// Ajoute de l'xp au héros et le fait monter de niveau autant de fois que nécessaire.
    pub fn gagner_xp(&mut self, xp: u32) -> u32 {
        self.xp += xp;
        let mut niveaux = 0;
        while self.xp >= self.xp_max {
            self.xp -= self.xp_max;
            self.monter_niveau();
            niveaux += 1;
        }
        niveaux
    }

    /// Passe au niveau suivant : un point de compétence en plus, et le prochain niveau demande 50 % d'xp en plus.
    fn monter_niveau(&mut self) {
        self.niveau += 1;
        self.xp_max = self.xp_max * 3 / 2;
        self.points_competence += 1;
    }

    /// Dépense des points de compétence pour améliorer une stat.
    pub fn ameliorer(&mut self, amelioration: Amelioration) -> Result<(), String> {
        if amelioration.est_au_max(&self.competences) {
            return Err(format!("{} est déjà au maximum", amelioration.nom()));
        }
        let cout = amelioration.cout();
        if self.points_competence < cout {
            return Err(format!("Il faut {} point(s) pour améliorer : {}", cout, amelioration.nom()));
        }
        self.points_competence -= cout;
        amelioration.appliquer(&mut self.competences);
        Ok(())
    }

    /// Rend des PV au héros, sans dépasser ses PV maximum.
    pub fn soigner(&mut self, pv: f32) {
        self.competences.pv = (self.competences.pv + pv).min(self.competences.pv_max);
    }

    /// Total des bonus de potion actifs pour cette caractéristique.
    pub fn bonus_de(&self, caracteristique: Caracteristique) -> u32 {
        let mut total = 0;
        for bonus in &self.bonus {
            if bonus.caracteristique == caracteristique {
                total += bonus.valeur;
            }
        }
        total
    }

    /// Ajoute le bonus d'une potion (il remplace celui d'une potion du même genre).
    pub fn ajouter_bonus(&mut self, caracteristique: Caracteristique, valeur: u32, duree: f32) {
        self.bonus.retain(|bonus| bonus.caracteristique != caracteristique);
        self.bonus.push(Bonus { caracteristique, valeur, reste: duree });
    }

    /// Fait passer le temps sur les bonus : ceux qui sont finis disparaissent.
    pub fn avancer_bonus(&mut self, dt: f32) {
        for bonus in self.bonus.iter_mut() {
            bonus.reste -= dt;
        }
        self.bonus.retain(|bonus| bonus.reste > 0.0);
    }

    /// Force des sortilèges : la force de base et les potions (l'arme ne compte pas).
    pub fn force_des_sorts(&self) -> u32 {
        self.competences.force + self.bonus_de(Caracteristique::Force)
    }

    /// Force avec le bonus de l'arme équipée et des potions.
    pub fn force_totale(&self) -> u32 {
        let arme = match &self.inventaire.arme {
            Some(arme) => arme.bonus_force(),
            None => 0,
        };
        self.force_des_sorts() + arme
    }

    /// Portée avec le bonus de l'arme équipée.
    pub fn portee_totale(&self) -> u32 {
        match &self.inventaire.arme {
            Some(arme) => self.competences.portee + arme.bonus_portee(),
            None => self.competences.portee,
        }
    }

    /// Vitesse d'attaque avec le bonus (ou le malus) de l'arme équipée et des potions.
    pub fn vitesse_attaque_totale(&self) -> u32 {
        let base = self.competences.vitesse_attaque + self.bonus_de(Caracteristique::Vitesse);
        match &self.inventaire.arme {
            Some(arme) => (base as i32 + arme.bonus_vitesse()).max(0) as u32,
            None => base,
        }
    }

    /// Défense avec les bonus des pièces d'armure équipées et des potions.
    pub fn defense_totale(&self) -> u32 {
        let mut defense = self.competences.defense + self.bonus_de(Caracteristique::Defense);
        let pieces = [&self.inventaire.casque, &self.inventaire.bustier, &self.inventaire.jambiere];
        for piece in pieces {
            defense += match piece {
                Some(armure) => armure.bonus_defense(),
                None => 0,
            };
        }
        defense
    }

    /// Fait monter le héros sur une monture.
    pub fn monter(&mut self, monture: Monture) -> Result<(), Monture> {
        if self.monture.is_some() {
            return Err(monture);
        }
        if let Monture::Animal(animal) = &monture {
            if !animal.espece.est_chevauchable() {
                return Err(monture);
            }
        }
        self.monture = Some(monture);
        Ok(())
    }

    /// Fait descendre le héros de sa monture et la renvoie (`None` s'il était à pied).
    pub fn descendre(&mut self) -> Option<Monture> {
        self.monture.take()
    }

    /// Le héros est-il sur les épaules de Mathis ?
    pub fn est_sur_mathis(&self) -> bool {
        matches!(self.monture, Some(Monture::Mathis(_)))
    }
}

impl Entite for Heros {
    /// Le nom à afficher.
    fn nom(&self) -> &str {
        &self.nom
    }

    /// La case où il se trouve.
    fn position(&self) -> Position {
        self.position
    }

    /// Ses stats de combat.
    fn competences(&self) -> Option<&Competences> {
        Some(&self.competences)
    }

    /// Ses stats de combat, pour les modifier.
    fn competences_mut(&mut self) -> Option<&mut Competences> {
        Some(&mut self.competences)
    }

    /// Sa défense, avec l'armure et les potions.
    fn defense(&self) -> u32 {
        self.defense_totale()
    }
}
