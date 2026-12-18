use crate::arsenal::competences::Competences;
use crate::mode_de_jeu::deplacement::Position;
use crate::monde::biomes::Biome;
use crate::personnages::entite::{Ennemi, Entite};

pub enum Espece {
    Cheval,
    Vache,
    Cochon,
    Loup,
    Mouton,
    Elephant,
    Lion,
    Girafe,
    Zebre,
    Dauphin,
    CrabeGeant,
    Baleine,
    Poisson,
    Requin,
    Cerf,
    Ours,
    Pingouin,
    Lynx,
}

impl Espece {
    /// Renvoie le nom de l'espèce, pour l'affichage.
    pub fn nom(&self) -> &'static str {
        match self {
            Espece::Cheval => "Cheval",
            Espece::Vache => "Vache",
            Espece::Cochon => "Cochon",
            Espece::Loup => "Loup",
            Espece::Mouton => "Mouton",
            Espece::Elephant => "Éléphant",
            Espece::Lion => "Lion",
            Espece::Girafe => "Girafe",
            Espece::Zebre => "Zèbre",
            Espece::Dauphin => "Dauphin",
            Espece::CrabeGeant => "Crabe géant",
            Espece::Baleine => "Baleine",
            Espece::Poisson => "Poisson",
            Espece::Requin => "Requin",
            Espece::Cerf => "Cerf",
            Espece::Ours => "Ours",
            Espece::Pingouin => "Pingouin",
            Espece::Lynx => "Lynx",
        }
    }

    /// Biome où vit l'espèce.
    pub fn biome(&self) -> Biome {
        match self {
            Espece::Cheval | Espece::Vache | Espece::Cochon | Espece::Loup | Espece::Mouton => {
                Biome::Foret
            }
            Espece::Elephant | Espece::Lion | Espece::Girafe | Espece::Zebre => Biome::Desert,
            Espece::Dauphin
            | Espece::CrabeGeant
            | Espece::Baleine
            | Espece::Poisson
            | Espece::Requin => Biome::Mer,
            Espece::Cerf | Espece::Ours | Espece::Pingouin | Espece::Lynx => Biome::Montagne,
        }
    }

    /// Indique si le héros peut monter l'animal.
    pub fn est_chevauchable(&self) -> bool {
        !matches!(self, Espece::Loup | Espece::Lion | Espece::Poisson | Espece::Requin | Espece::Pingouin)
    }

    /// Expérience gagnée par le héros en battant l'animal. "None" pour un animal passif, qui ne se combat pas.
    pub fn xp(&self) -> Option<u32> {
        match self {
            Espece::Loup => Some(20),
            Espece::Ours => Some(50),
            Espece::Requin => Some(90),
            Espece::Lion => Some(140),
            _ => None,
        }
    }

    /// Statistiques de combat de l'espèce. "None" pour un animal passif, qui ne se combat pas.
    pub fn competences(&self) -> Option<Competences> {
        let (pv, force, defense, vitesse_attaque) = match self {
            Espece::Loup => (60.0, 50, 5, 80),
            Espece::Ours => (120.0, 90, 10, 90),
            Espece::Requin => (180.0, 130, 15, 100),
            Espece::Lion => (260.0, 170, 25, 70),
            _ => return None,
        };
        Some(Competences {
            pv,
            pv_max: pv,
            force,
            portee: 1,
            regeneration: 1,
            defense,
            vitesse_attaque,
            element: self.biome().element(),
        })
    }
}

pub struct Animal {
    pub espece: Espece,
    pub position: Position,
    pub competences: Option<Competences>,
    pub recharge: f32,
}

impl Animal {
    /// Crée un animal de l'espèce donnée, avec les stats de son espèce.
    pub fn new(espece: Espece, position: Position) -> Self {
        let competences = espece.competences();
        Self {
            espece,
            position,
            competences,
            recharge: 0.0,
        }
    }
}

impl Entite for Animal {
    /// Le nom à afficher.
    fn nom(&self) -> &str {
        self.espece.nom()
    }

    /// La case où il se trouve.
    fn position(&self) -> Position {
        self.position
    }

    /// Ses stats de combat.
    fn competences(&self) -> Option<&Competences> {
        self.competences.as_ref()
    }

    /// Ses stats de combat, pour les modifier.
    fn competences_mut(&mut self) -> Option<&mut Competences> {
        self.competences.as_mut()
    }
}

impl Ennemi for Animal {
    /// L'expérience gagnée en le battant (0 s'il est passif).
    fn xp(&self) -> u32 {
        self.espece.xp().unwrap_or(0)
    }
}
