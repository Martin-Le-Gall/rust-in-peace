use crate::arsenal::competences::Competences;
use crate::arsenal::elements::Element;
use crate::mode_de_jeu::combat::degats;
use crate::mode_de_jeu::deplacement::Position;

pub trait Entite {
    /// Le nom à afficher.
    fn nom(&self) -> &str;

    /// La case où se trouve l'entité.
    fn position(&self) -> Position;

    /// Ses stats de combat (`None` si elle ne se bat pas).
    fn competences(&self) -> Option<&Competences>;

    /// Ses stats de combat, pour les modifier.
    fn competences_mut(&mut self) -> Option<&mut Competences>;

    /// Sa défense contre les coups.
    fn defense(&self) -> u32 {
        match self.competences() {
            Some(c) => c.defense,
            None => 0,
        }
    }

    /// Lui reste-t-il des PV ?
    fn est_vivant(&self) -> bool {
        match self.competences() {
            Some(c) => c.pv > 0.0,
            None => true,
        }
    }

    /// Rend des PV selon la régénération, sans dépasser les PV maximum.
    fn regenerer(&mut self, dt: f32) {
        if let Some(c) = self.competences_mut() {
            c.pv = (c.pv + c.regeneration as f32 * dt).min(c.pv_max);
        }
    }

    /// Perd des PV à cause d'un coup, et renvoie combien (`None` si l'entité ne se bat pas).
    fn encaisser(&mut self, force: u32, element: Option<Element>) -> Option<f32> {
        let defense = self.defense();
        let c = self.competences_mut()?;
        let perte = degats(force, element, c.element, defense);
        c.pv -= perte;
        Some(perte)
    }
}

pub trait Ennemi: Entite {
    /// L'expérience gagnée en le battant.
    fn xp(&self) -> u32;
}

pub trait Bavard {
    /// Tout ce qu'il peut dire.
    fn repliques(&self) -> &[String];

    /// Le numéro de sa prochaine réplique.
    fn prochaine_replique(&mut self) -> &mut usize;

    /// Renvoie la réplique suivante ; après la dernière, il recommence à la première.
    fn parler(&mut self) -> String {
        let nombre = self.repliques().len();
        if nombre == 0 {
            return String::from("...");
        }
        let prochaine = self.prochaine_replique();
        let index = *prochaine;
        *prochaine = (index + 1) % nombre;
        self.repliques()[index].clone()
    }
}
