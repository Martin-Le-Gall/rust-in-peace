//! Animaux de la carte : un prédateur agressif par biome, les autres passifs.

use crate::arsenal::competences::Competences;
use crate::mode_de_jeu::deplacement::Position;
use crate::monde::biomes::Biome;

/// Toutes les espèces d'animaux, rangées par biome.
pub enum Espece {
    // Forêt
    Cheval,
    Vache,
    Cochon,
    Loup,
    Mouton,
    // Désert
    Elephant,
    Lion,
    Girafe,
    Zebre,
    // Mer
    Dauphin,
    CrabeGeant,
    Baleine,
    Poisson,
    Requin,
    // Montagne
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

    /// Indique si l'animal attaque le héros (un prédateur par biome).
    pub fn est_agressif(&self) -> bool {
        match self {
            Espece::Loup | Espece::Lion | Espece::Requin | Espece::Ours => true,
            _ => false,
        }
    }

    /// Indique si le héros peut monter l'animal.
    pub fn est_chevauchable(&self) -> bool {
        match self {
            Espece::Loup | Espece::Lion | Espece::Poisson | Espece::Requin | Espece::Pingouin => {
                false
            }
            _ => true,
        }
    }

    /// Expérience de l'animal : elle indique sa difficulté,
    /// et c'est ce que gagne le héros en le battant.
    pub fn xp(&self) -> u32 {
        match self {
            Espece::Cheval => 5,
            Espece::Vache => 4,
            Espece::Cochon => 3,
            Espece::Loup => 20,
            Espece::Mouton => 3,
            Espece::Elephant => 10,
            Espece::Lion => 50,
            Espece::Girafe => 8,
            Espece::Zebre => 6,
            Espece::Dauphin => 8,
            Espece::CrabeGeant => 10,
            Espece::Baleine => 15,
            Espece::Poisson => 1,
            Espece::Requin => 90,
            Espece::Cerf => 8,
            Espece::Ours => 140,
            Espece::Pingouin => 3,
            Espece::Lynx => 7,
        }
    }

    /// Statistiques de l'espèce. Les animaux passifs n'attaquent pas :
    /// leur force, leur portée et leur vitesse d'attaque valent 0.
    pub fn competences(&self) -> Competences {
        // (pv, force, defense, vitesse d'attaque)
        let (pv, force, defense, vitesse_attaque) = match self {
            Espece::Cheval => (80.0, 0, 5, 0),
            Espece::Vache => (70.0, 0, 5, 0),
            Espece::Cochon => (50.0, 0, 3, 0),
            Espece::Loup => (60.0, 50, 5, 80),
            Espece::Mouton => (40.0, 0, 3, 0),
            Espece::Elephant => (200.0, 0, 20, 0),
            Espece::Lion => (120.0, 90, 10, 90),
            Espece::Girafe => (120.0, 0, 8, 0),
            Espece::Zebre => (90.0, 0, 6, 0),
            Espece::Dauphin => (100.0, 0, 8, 0),
            Espece::CrabeGeant => (150.0, 0, 30, 0),
            Espece::Baleine => (400.0, 0, 25, 0),
            Espece::Poisson => (10.0, 0, 0, 0),
            Espece::Requin => (180.0, 130, 15, 100),
            Espece::Cerf => (90.0, 0, 6, 0),
            Espece::Ours => (260.0, 170, 25, 70),
            Espece::Pingouin => (30.0, 0, 3, 0),
            Espece::Lynx => (70.0, 0, 5, 0),
        };
        Competences {
            pv,
            force,
            portee: if self.est_agressif() { 1 } else { 0 },
            regeneration: 1,
            defense,
            vitesse_attaque,
            element: self.biome().element(),
        }
    }
}

/// Un animal présent sur la carte.
pub struct Animal {
    pub espece: Espece,
    pub position: Position,
    pub competences: Competences,
    pub xp: u32,
}

impl Animal {
    /// Crée un animal de l'espèce donnée, avec les stats de son espèce.
    pub fn new(espece: Espece, position: Position) -> Self {
        let competences = espece.competences();
        let xp = espece.xp();
        Self {
            espece,
            position,
            competences,
            xp,
        }
    }
}
