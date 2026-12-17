//! Les boss : des ennemis uniques, avec leurs attaques et leurs répliques.

use crate::arsenal::competences::Competences;
use crate::arsenal::elements::Element;
use crate::mode_de_jeu::deplacement::Position;

/// Une attaque de boss.
pub struct Attaque {
    pub nom: &'static str,
    /// Distance maximale, en cases.
    pub portee: u32,
    pub force: u32,
}

/// Un boss : un seul exemplaire dans tout le jeu.
pub struct Boss {
    pub nom: String,
    pub position: Position,
    pub competences: Competences,
    /// Expérience gagnée en le battant.
    pub xp: u32,
    pub attaques: Vec<Attaque>,
    /// Répliques dites à tour de rôle.
    pub repliques: Vec<String>,
    /// Index de la prochaine réplique.
    prochaine_replique: usize,
    /// Secondes avant sa prochaine attaque (voir `combat.rs`).
    pub recharge: f32,
}

impl Boss {
    /// Brieuc Plantadinho, seigneur de la citadelle de l'ESEO : il vole et crache du feu.
    pub fn brieuc(position: Position) -> Boss {
        let repliques = [
            "Tu oses entrer dans MA citadelle ?",
            "Regarde ces bras. Regarde-les bien.",
            "Mes tours, mes gardiens, mon royaume.",
            "Même Mathis n'est pas assez grand pour me renverser.",
        ];
        Boss {
            nom: String::from("Brieuc Plantadinho"),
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
            // « Nom : message » : la boîte de dialogue affiche son nom à part
            repliques: repliques.iter().map(|r| format!("Brieuc Plantadinho : {}", r)).collect(),
            prochaine_replique: 0,
            recharge: 0.0,
        }
    }

    /// Renvoie la réplique suivante ; après la dernière, il recommence à la première.
    ///
    /// Renvoie `None` s'il n'a rien à dire.
    pub fn parler(&mut self) -> Option<&str> {
        if self.repliques.is_empty() {
            return None;
        }
        let index = self.prochaine_replique;
        self.prochaine_replique = (index + 1) % self.repliques.len();
        Some(&self.repliques[index])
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brieuc_dit_ses_repliques_a_tour_de_role() {
        let mut brieuc = Boss::brieuc(Position { x: 0, y: 0 });
        assert_eq!(brieuc.parler(), Some("Brieuc Plantadinho : Tu oses entrer dans MA citadelle ?"));
        brieuc.parler();
        brieuc.parler();
        brieuc.parler();
        // après la quatrième, il recommence
        assert_eq!(brieuc.parler(), Some("Brieuc Plantadinho : Tu oses entrer dans MA citadelle ?"));
    }

    #[test]
    fn au_contact_il_frappe_de_loin_il_crache() {
        let brieuc = Boss::brieuc(Position { x: 0, y: 0 });
        assert_eq!(brieuc.attaque_a(1).map(|a| a.nom), Some("Poing de fer"));
        assert_eq!(brieuc.attaque_a(3).map(|a| a.nom), Some("Souffle de feu"));
        assert!(brieuc.attaque_a(4).is_none());
    }
}
