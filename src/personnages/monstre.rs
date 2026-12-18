use crate::arsenal::competences::Competences;
use crate::mode_de_jeu::deplacement::Position;
use crate::monde::biomes::Biome;
use crate::personnages::entite::{Ennemi, Entite};

pub enum TypeMonstre {
    Gobelin,
    Geant,
    Sorciere,
    Squelette,
    Dragon,
    Mathis,
    Maelys,
    Pimprenelle,
    CochonMouton,
}

impl TypeMonstre {
    /// Le nom à afficher.
    pub fn nom(&self) -> &'static str {
        match self {
            TypeMonstre::Gobelin => "Gobelin",
            TypeMonstre::Geant => "Géant",
            TypeMonstre::Sorciere => "Sorcière",
            TypeMonstre::Squelette => "Squelette",
            TypeMonstre::Dragon => "Dragon",
            TypeMonstre::Mathis => "Mathis",
            TypeMonstre::Maelys => "Maëlys",
            TypeMonstre::Pimprenelle => "Pimprenelle",
            TypeMonstre::CochonMouton => "Cochon-mouton",
        }
    }

    /// Expérience des monstres dans la Forêt (biome le plus simple).
    pub fn xp_base(&self) -> u32 {
        match self {
            TypeMonstre::Squelette => 15,
            TypeMonstre::Gobelin => 20,
            TypeMonstre::Sorciere => 30,
            TypeMonstre::Geant => 50,
            TypeMonstre::Dragon => 100,
            TypeMonstre::Mathis => 10,
            TypeMonstre::Maelys => 150,
            TypeMonstre::Pimprenelle => 200,
            TypeMonstre::CochonMouton => 40,
        }
    }
}

pub struct Monstre {
    pub type_monstre: TypeMonstre,
    pub biome: Biome,
    pub position: Position,
    pub competences: Competences,
    pub xp: u32,
    pub recharge: f32,
}

impl Monstre {
    /// Crée un monstre dans un biome.
    pub fn new(type_monstre: TypeMonstre, biome: Biome, position: Position) -> Self {
        let (pv, pv_max, force, portee, regeneration, defense, vitesse_attaque) = match type_monstre
        {
            TypeMonstre::Gobelin => (60.0, 60.0, 50, 1, 1, 5, 120),
            TypeMonstre::Squelette => (70.0, 70.0, 60, 1, 0, 10, 90),
            TypeMonstre::Sorciere => (60.0, 60.0, 70, 4, 2, 5, 70),
            TypeMonstre::Geant => (200.0, 200.0, 95, 1, 2, 20, 50),
            TypeMonstre::Dragon => (300.0, 300.0, 110, 3, 5, 28, 70),
            TypeMonstre::Mathis => (150.0, 150.0, 5, 1, 0, 10, 60),
            TypeMonstre::Maelys => (260.0, 260.0, 80, 4, 3, 15, 85),
            TypeMonstre::Pimprenelle => (320.0, 320.0, 100, 3, 4, 22, 75),
            TypeMonstre::CochonMouton => (80.0, 80.0, 25, 20, 1, 5, 40),
        };

        let m = biome.multiplicateur();
        let competences = Competences {
            pv: pv * m,
            pv_max: pv_max * m,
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
            recharge: 0.0,
        }
    }
}

impl Entite for Monstre {
    /// Le nom à afficher.
    fn nom(&self) -> &str {
        self.type_monstre.nom()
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
}

impl Ennemi for Monstre {
    /// L'expérience gagnée en le battant.
    fn xp(&self) -> u32 {
        self.xp
    }
}
