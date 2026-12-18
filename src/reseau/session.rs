use std::mem::take;

use crate::mode_de_jeu::deplacement::{Action, Evenement, Position};
use crate::mode_de_jeu::parties::{Partie, Personnage};
use crate::personnages::heros::Heros;
use crate::reseau::connexion::Connexion;
use crate::reseau::etat::{appliquer_etat, etat_en_texte, heros_depuis_une_ligne, heros_en_une_ligne, nombre, personnage_en_texte, position, texte_en_personnage};
use crate::reseau::nouvelles::{evenement_en_texte, texte_en_nouvelle, visible_par_tous, Nouvelle};
use crate::reseau::protocole::{action_en_texte, texte_en_action};

const PERIODE_ETAT: f32 = 0.05;

pub struct Visiteur {
    connexion: Connexion,
}

impl Visiteur {
    /// Un joueur qui vient de se connecter.
    pub fn new(connexion: Connexion) -> Visiteur {
        Visiteur { connexion }
    }

    /// A-t-il dit bonjour ?
    pub fn se_presente(&mut self, hote: Personnage) -> Result<Option<(Personnage, Heros)>, String> {
        let lignes = self.connexion.recevoir()?;
        let ligne = match lignes.first() {
            Some(ligne) => ligne,
            None => return Ok(None),
        };
        match lire_bonjour(ligne, hote) {
            Ok(joueur) => {
                self.connexion.envoyer("BIENVENUE")?;
                Ok(Some(joueur))
            }
            Err(raison) => {
                self.connexion.envoyer(&format!("REFUS {}", raison))?;
                Err(raison)
            }
        }
    }

    /// Le visiteur est accepté : la partie à deux peut commencer.
    pub fn accepter(self) -> Hote {
        Hote { connexion: self.connexion, actions_jouees: 0, nouvelles: Vec::new(), depuis_envoi: PERIODE_ETAT }
    }
}

/// Lit `BONJOUR HUGO x=...` et vérifie que le héros n'est pas déjà pris.
fn lire_bonjour(ligne: &str, hote: Personnage) -> Result<(Personnage, Heros), String> {
    let mots: Vec<&str> = ligne.trim().split(' ').collect();
    match mots.as_slice() {
        ["BONJOUR", personnage, progression] => {
            let personnage = texte_en_personnage(personnage)?;
            if personnage == hote {
                return Err(format!("{} est déjà pris par l'hôte : choisis un autre héros.", personnage.nom()));
            }
            Ok((personnage, heros_depuis_une_ligne(personnage, progression)?))
        }
        _ => Err(String::from("Message de bienvenue incompris : les deux jeux ont-ils la même version ?")),
    }
}

pub struct Hote {
    connexion: Connexion,
    actions_jouees: u32,
    nouvelles: Vec<String>,
    depuis_envoi: f32,
}

impl Hote {
    /// Joue les actions arrivées de l'invité.
    pub fn jouer_les_actions(&mut self, partie: &mut Partie) -> Result<Vec<Evenement>, String> {
        let mut a_montrer = Vec::new();
        for ligne in self.connexion.recevoir()? {
            let mots: Vec<&str> = ligne.trim().split(' ').collect();
            if let ["POINT", x, y] = mots.as_slice() {
                if let Some(compagnon) = &mut partie.compagnon {
                    compagnon.point_de_reapparition = position(x, y)?;
                }
                continue;
            }
            let action = texte_en_action(&ligne)?;
            self.actions_jouees += 1;
            self.depuis_envoi = PERIODE_ETAT;
            partie.changer_de_point_de_vue();
            if let Some(evenement) = partie.executer(action) {
                self.noter(&evenement, partie);
                if visible_par_tous(&evenement) {
                    a_montrer.push(evenement);
                }
            }
            partie.changer_de_point_de_vue();
        }
        Ok(a_montrer)
    }

    /// Garde un événement pour le prochain envoi, s'il y a quelque chose à montrer.
    fn noter(&mut self, evenement: &Evenement, partie: &Partie) {
        if let Some(texte) = evenement_en_texte(evenement, partie) {
            self.nouvelles.push(texte);
        }
    }

    /// Raconte à l'invité ce qui vient d'arriver à l'hôte, si ça se voit de chez lui.
    pub fn raconter(&mut self, evenement: &Evenement, partie: &Partie) {
        if visible_par_tous(evenement) {
            self.noter(evenement, partie);
        }
    }

    /// Ce qui est arrivé au héros de l'invité pendant le combat.
    pub fn raconter_au_compagnon(&mut self, partie: &mut Partie) -> Vec<Evenement> {
        partie.changer_de_point_de_vue();
        let mut a_montrer = Vec::new();
        for evenement in take(&mut partie.evenements) {
            self.noter(&evenement, partie);
            if visible_par_tous(&evenement) {
                a_montrer.push(evenement);
            }
        }
        partie.changer_de_point_de_vue();
        a_montrer
    }

    /// Envoie l'état puis les nouvelles, quand c'est l'heure.
    pub fn envoyer(&mut self, partie: &Partie, dt: f32) -> Result<(), String> {
        self.depuis_envoi += dt;
        if self.depuis_envoi < PERIODE_ETAT {
            return Ok(());
        }
        self.depuis_envoi = 0.0;
        self.connexion.envoyer(&format!("ETAT {} {}", self.actions_jouees, etat_en_texte(partie)))?;
        for nouvelle in self.nouvelles.drain(..) {
            self.connexion.envoyer(&nouvelle)?;
        }
        Ok(())
    }
}

pub struct Invite {
    connexion: Connexion,
    envoyees: u32,
    jouees: u32,
}

impl Invite {
    /// Se présente à l'hôte avec le héros de sa partie.
    pub fn dire_bonjour(mut connexion: Connexion, partie: &Partie) -> Result<Invite, String> {
        connexion.envoyer(&format!("BONJOUR {} {}", personnage_en_texte(partie.personnage), heros_en_une_ligne(&partie.heros)))?;
        Ok(Invite { connexion, envoyees: 0, jouees: 0 })
    }

    /// Lit ce que l'hôte a envoyé et met la partie à jour.
    pub fn recevoir(&mut self, partie: &mut Partie, nouvelles: &mut Vec<Nouvelle>) -> Result<bool, String> {
        let lignes = self.connexion.recevoir()?;
        for ligne in &lignes {
            match ligne.split_once(' ') {
                Some(("ETAT", reste)) => match reste.split_once(' ') {
                    Some((jouees, etat)) => {
                        appliquer_etat(partie, etat)?;
                        self.jouees = nombre(jouees)?;
                    }
                    None => return Err(String::from("État vide reçu de l'hôte.")),
                },
                Some(("REFUS", raison)) => return Err(raison.to_string()),
                _ if ligne == "BIENVENUE" => {}
                _ => nouvelles.push(texte_en_nouvelle(ligne)?),
            }
        }
        Ok(!lignes.is_empty())
    }

    /// L'hôte n'a pas encore joué toutes nos actions : on attend avant le prochain pas.
    pub fn attend_une_reponse(&self) -> bool {
        self.jouees < self.envoyees
    }

    /// Envoie une action du joueur à l'hôte.
    pub fn envoyer_action(&mut self, action: &Action) -> Result<(), String> {
        self.envoyees += 1;
        self.connexion.envoyer(&action_en_texte(action))
    }

    /// Après une sauvegarde : c'est ici que l'hôte fera réapparaître notre héros.
    pub fn envoyer_point(&mut self, point: Position) -> Result<(), String> {
        self.connexion.envoyer(&format!("POINT {} {}", point.x, point.y))
    }
}
