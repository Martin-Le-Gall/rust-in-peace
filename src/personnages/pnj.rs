use crate::mode_de_jeu::deplacement::Position;
use crate::personnages::entite::Bavard;

pub struct Pnj {
    pub nom: String,
    pub position: Position,
    pub messages: Vec<String>,
    prochain_message: usize,
}

impl Pnj {
    /// Crée un PNJ avec ses messages.
    pub fn new(nom: &str, position: Position, textes: Vec<&str>) -> Self {
        let mut messages = Vec::new();
        for texte in textes {
            messages.push(texte.to_string());
        }
        Self {
            nom: nom.to_string(),
            position,
            messages,
            prochain_message: 0,
        }
    }

    /// Crée Matteo, dans la situation donnée.
    pub fn matteo(situation: SituationMatteo, position: Position) -> Self {
        Self::new("Matteo", position, situation.messages())
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum SituationMatteo {
    CoinceDansUnArbre,
    VendeurDeCailloux,
    DuelAvecUnPingouin,
    PerduDansLeDesert,
    SurUneBaleine,
    PoursuiviParUnAnimal,
}

pub const SITUATIONS_MATTEO: [SituationMatteo; 6] = [
    SituationMatteo::CoinceDansUnArbre,
    SituationMatteo::VendeurDeCailloux,
    SituationMatteo::DuelAvecUnPingouin,
    SituationMatteo::PerduDansLeDesert,
    SituationMatteo::SurUneBaleine,
    SituationMatteo::PoursuiviParUnAnimal,
];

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
                "On se bat pour le dernier poisson. Il mène deux manches à zéro. Aïe ! Trois.",
            ],
            SituationMatteo::PerduDansLeDesert => vec![
                "La mer, c'est par là ? On m'avait dit qu'il y avait une plage...",
                "Je te présente Kevin. Il ne parle pas beaucoup, mais il bronze bien. Enfin, il reste vert.",
            ],
            SituationMatteo::SurUneBaleine => vec![
                "AAAH ! Gérard ! C'est moi, Matteo ! Ne m'avale pas !",
                "Je voulais juste lui faire un câlin... elle l'a très mal pris.",
            ],
            SituationMatteo::PoursuiviParUnAnimal => vec![
                "Pas le temps de discuter ! COURS !",
                "Je lui ai juste dit qu'il était mignon !",
            ],
        }
    }
}

impl Bavard for Pnj {
    /// Tout ce qu'il peut dire.
    fn repliques(&self) -> &[String] {
        &self.messages
    }

    /// Le numéro de sa prochaine réplique.
    fn prochaine_replique(&mut self) -> &mut usize {
        &mut self.prochain_message
    }
}
