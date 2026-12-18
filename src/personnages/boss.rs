use crate::arsenal::competences::Competences;
use crate::arsenal::elements::Element;
use crate::mode_de_jeu::deplacement::Position;
use crate::personnages::entite::{Bavard, Ennemi, Entite};

pub struct Attaque {
    pub nom: &'static str,
    pub portee: u32,
    pub force: u32,
}

pub struct Boss {
    pub nom: String,
    pub position: Position,
    pub competences: Competences,
    pub xp: u32,
    pub attaques: Vec<Attaque>,
    pub repliques: Vec<String>,
    prochaine_replique: usize,
    pub recharge: f32,
}

impl Boss {
    /// Le seigneur de la citadelle de l'ESEO : il vole et crache du feu.
    pub fn seigneur(position: Position) -> Boss {
        let nom = String::from("Seigneur de l'ESEO");
        let mut repliques = Vec::new();
        for replique in [
            "Tu oses entrer dans MA citadelle ?",
            "Regarde ces bras. Regarde-les bien.",
            "Mes tours, mes gardiens, mon royaume.",
            "Même Mathis n'est pas assez grand pour me renverser.",
        ] {
            repliques.push(format!("{} : {}", nom, replique));
        }
        Boss {
            nom,
            position,
            competences: Competences {
                pv: 600.0,
                pv_max: 600.0,
                force: 160,
                portee: 3,
                regeneration: 5,
                defense: 35,
                vitesse_attaque: 70,
                element: Element::Feu,
            },
            xp: 500,
            attaques: vec![
                Attaque { nom: "Souffle de feu", portee: 3, force: 160 },
                Attaque { nom: "Poing de fer", portee: 1, force: 220 },
            ],
            repliques,
            prochaine_replique: 0,
            recharge: 0.0,
        }
    }

    /// L'attaque la plus forte qui atteint le héros à cette distance (en cases).
    pub fn attaque_a(&self, distance: u32) -> Option<&Attaque> {
        let mut meilleure: Option<&Attaque> = None;
        for attaque in &self.attaques {
            let plus_forte = match meilleure {
                Some(m) => attaque.force > m.force,
                None => true,
            };
            if attaque.portee >= distance && plus_forte {
                meilleure = Some(attaque);
            }
        }
        meilleure
    }
}

impl Entite for Boss {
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
}

impl Ennemi for Boss {
    /// L'expérience gagnée en le battant.
    fn xp(&self) -> u32 {
        self.xp
    }
}

impl Bavard for Boss {
    /// Tout ce qu'il peut dire.
    fn repliques(&self) -> &[String] {
        &self.repliques
    }

    /// Le numéro de sa prochaine réplique.
    fn prochaine_replique(&mut self) -> &mut usize {
        &mut self.prochaine_replique
    }
}
