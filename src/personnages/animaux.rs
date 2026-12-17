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
    /// Seuls ces animaux se combattent : les autres ne peuvent pas être attaqués.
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

    /// Expérience gagnée par le héros en battant l'animal.
    /// "None" pour un animal passif, qui ne se combat pas.
    pub fn xp(&self) -> Option<u32> {
        match self {
            Espece::Loup => Some(20),
            Espece::Ours => Some(50),
            Espece::Requin => Some(90),
            Espece::Lion => Some(140),
            _ => None,
        }
    }

    /// Statistiques de combat de l'espèce.
    /// "None" pour un animal passif, qui ne se combat pas.
    pub fn competences(&self) -> Option<Competences> {
        // (pv, force, defense, vitesse d'attaque)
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

/// Un animal présent sur la carte.
pub struct Animal {
    pub espece: Espece,
    pub position: Position,
    /// Statistiques de combat : "None" pour un animal passif.
    pub competences: Option<Competences>,
    /// Secondes avant sa prochaine attaque (voir `combat.rs`).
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

    /// Expérience gagnée en battant l'animal ("None" s'il est passif).
    pub fn xp(&self) -> Option<u32> {
        self.espece.xp()
    }
}
