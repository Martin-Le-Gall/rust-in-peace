//! Monstres : les mêmes partout, mais leur élément et leur difficulté dépendent du biome.

use crate::arsenal::competences::Competences;
use crate::mode_de_jeu::deplacement::Position;
use crate::monde::biomes::Biome;

/// Les cinq types de monstres.
pub enum TypeMonstre {
    Gobelin,
    Geant,
    Sorciere,
    Squelette,
    Dragon,
}

impl TypeMonstre {
    /// Renvoie le nom du monstre, pour l'affichage.
    pub fn nom(&self) -> &'static str {
        match self {
            TypeMonstre::Gobelin => "Gobelin",
            TypeMonstre::Geant => "Géant",
            TypeMonstre::Sorciere => "Sorcière",
            TypeMonstre::Squelette => "Squelette",
            TypeMonstre::Dragon => "Dragon",
        }
    }

    /// Expérience du monstre dans la Forêt (biome le plus simple).
    pub fn xp_base(&self) -> u32 {
        match self {
            TypeMonstre::Gobelin => 15,
            TypeMonstre::Squelette => 20,
            TypeMonstre::Sorciere => 30,
            TypeMonstre::Geant => 50,
            TypeMonstre::Dragon => 100,
        }
    }
}

/// Un monstre présent sur la carte.
pub struct Monstre {
    pub type_monstre: TypeMonstre,
    pub biome: Biome,
    pub position: Position,
    pub competences: Competences,
    pub xp: u32,
}

impl Monstre {
    /// Crée un monstre dans un biome.
    ///
    /// Il prend l'élément du biome. Ses PV, sa force, sa défense et son xp
    /// sont multipliés par le multiplicateur du biome.
    pub fn new(type_monstre: TypeMonstre, biome: Biome, position: Position) -> Self {
        // Stats en Forêt : (pv, force, portée, régénération, défense, vitesse d'attaque)
        let (pv, force, portee, regeneration, defense, vitesse_attaque) = match type_monstre {
            TypeMonstre::Gobelin => (60.0, 50, 1, 1, 5, 120),
            TypeMonstre::Squelette => (70.0, 60, 1, 0, 10, 90),
            TypeMonstre::Sorciere => (60.0, 70, 4, 2, 5, 70),
            TypeMonstre::Geant => (200.0, 95, 2, 2, 20, 50),
            TypeMonstre::Dragon => (300.0, 110, 3, 5, 28, 70),
        };

        let m = biome.multiplicateur();
        let competences = Competences {
            pv: pv * m,
            force: ((force as f32 * m) as u32).min(200),
            portee,
            regeneration,
            defense: ((defense as f32 * m) as u32).min(50),
            vitesse_attaque,
            element: biome.element(),
        };
        let xp = (type_monstre.xp_base() as f32 * m) as u32;

        Self {
            type_monstre,
            biome,
            position,
            competences,
            xp,
        }
    }
}
