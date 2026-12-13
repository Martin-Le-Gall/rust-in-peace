//! Personnages non joueurs : ils ne combattent pas, ils discutent.
//! Matteo est un PNJ spécial qu'on croise un peu partout dans des situations loufoques.

use crate::mode_de_jeu::deplacement::Position;

/// Un personnage non joueur.
pub struct Pnj {
    pub nom: String,
    pub position: Position,
    /// Messages dits à tour de rôle quand le héros lui parle.
    pub messages: Vec<String>,
    /// Index du prochain message à dire.
    prochain_message: usize,
}

impl Pnj {
    /// Crée un PNJ avec ses messages.
    pub fn new(nom: &str, position: Position, messages: Vec<&str>) -> Self {
        Self {
            nom: nom.to_string(),
            position,
            messages: messages.into_iter().map(|m| m.to_string()).collect(),
            prochain_message: 0,
        }
    }

    /// Crée Matteo, dans la situation donnée.
    pub fn matteo(situation: SituationMatteo, position: Position) -> Self {
        Self::new("Matteo", position, situation.messages())
    }

    /// Renvoie le message suivant du PNJ ; après le dernier, il recommence au premier.
    ///
    /// Renvoie `None` si le PNJ n'a rien à dire.
    pub fn parler(&mut self) -> Option<&str> {
        if self.messages.is_empty() {
            return None;
        }
        let index = self.prochain_message;
        self.prochain_message = (index + 1) % self.messages.len();
        Some(&self.messages[index])
    }
}

/// Situations loufoques dans lesquelles on peut croiser Matteo.
pub enum SituationMatteo {
    CoinceDansUnArbre,
    VendeurDeCailloux,
    DuelAvecUnPingouin,
    PerduDansLeDesert,
    SurUneBaleine,
}

impl SituationMatteo {
    /// Messages de Matteo dans cette situation.
    pub fn messages(&self) -> Vec<&'static str> {
        match self {
            SituationMatteo::CoinceDansUnArbre => vec![
                "Ne me regarde pas comme ça, je voulais juste voir la vue.",
                "Ça fait trois jours que je suis là. Les écureuils me connaissent par mon prénom.",
            ],
            SituationMatteo::VendeurDeCailloux => vec![
                "Cailloux ! Cailloux frais ! Ramassés ce matin !",
                "Celui-là porte bonheur. Celui-là aussi. En fait, ils portent tous bonheur.",
            ],
            SituationMatteo::DuelAvecUnPingouin => vec![
                "Recule, il est plus dangereux qu'il n'en a l'air.",
                "On se bat pour le dernier poisson. Il mène deux manches à zéro.",
            ],
            SituationMatteo::PerduDansLeDesert => vec![
                "La mer, c'est par là ? On m'avait dit qu'il y avait une plage...",
                "J'ai pris mon maillot, ma serviette, mais pas d'eau. Erreur de débutant.",
            ],
            SituationMatteo::SurUneBaleine => vec![
                "Salut ! Je te présente Gérard, ma baleine.",
                "Elle ne m'obéit pas, mais on va quelque part, c'est sûr.",
            ],
        }
    }
}
