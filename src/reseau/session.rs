//! Le dialogue entre les deux joueurs. L'hôte fait tourner le jeu ; l'invité envoie ses
//! actions et reçoit l'état.
//!
//! | Qui parle | Ligne | Sens |
//! |-----------|-------|------|
//! | invité | `BONJOUR HUGO x=64\|y=109\|...` | je joue ce héros, avec cette progression |
//! | hôte | `BIENVENUE` ou `REFUS raison` | tu peux jouer, ou non |
//! | invité | `BOUGER HAUT`, `FRAPPER 12.5 8`... | une action (voir `protocole.rs`) |
//! | invité | `POINT 64 109` | j'ai sauvegardé ici |
//! | hôte | `ETAT 12 LIEU MONDE;...` | tout le jeu, après ta 12e action (voir `etat.rs`) |
//! | hôte | `TOUCHE;...`, `TEXTE;...` | ce qui vient d'arriver (voir `nouvelles.rs`) |

use crate::mode_de_jeu::deplacement::{Action, Evenement, Position};
use crate::mode_de_jeu::parties::{Partie, Personnage};
use crate::personnages::heros::Heros;
use crate::reseau::connexion::Connexion;
use crate::reseau::etat::{appliquer_etat, etat_en_texte, heros_depuis_une_ligne, heros_en_une_ligne, nombre, personnage_en_texte, position, texte_en_personnage};
use crate::reseau::nouvelles::{evenement_en_texte, texte_en_nouvelle, visible_par_tous, Nouvelle};
use crate::reseau::protocole::{action_en_texte, texte_en_action};

/// Temps entre deux envois de l'état, en secondes (une action de l'invité le fait partir tout de suite).
const PERIODE_ETAT: f32 = 0.05;

// ================================================================== l'hôte

/// Quelqu'un vient de se connecter chez l'hôte, mais n'a pas encore dit qui il est.
pub struct Visiteur {
    connexion: Connexion,
}

impl Visiteur {
    pub fn new(connexion: Connexion) -> Visiteur {
        Visiteur { connexion }
    }

    /// A-t-il dit bonjour ? Renvoie alors son héros (`None` : pas encore).
    /// Une erreur si on ne peut pas jouer avec lui : il faut en attendre un autre.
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

/// L'hôte pendant la partie.
pub struct Hote {
    connexion: Connexion,
    /// Nombre d'actions de l'invité déjà jouées.
    actions_jouees: u32,
    /// Les lignes à envoyer juste après le prochain état.
    nouvelles: Vec<String>,
    depuis_envoi: f32,
}

impl Hote {
    /// Joue les actions arrivées de l'invité. Renvoie ce que l'hôte doit voir aussi.
    /// Une erreur si l'invité est parti.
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
            self.depuis_envoi = PERIODE_ETAT; // il attend la réponse : l'état part à cette image
            // on prend la place de l'invité le temps de son action
            partie.changer_de_point_de_vue();
            if let Some(evenement) = partie.executer(action) {
                self.nouvelles.extend(evenement_en_texte(&evenement, partie));
                if visible_par_tous(&evenement) {
                    a_montrer.push(evenement);
                }
            }
            partie.changer_de_point_de_vue();
        }
        Ok(a_montrer)
    }

    /// Raconte à l'invité ce qui vient d'arriver à l'hôte, si ça se voit de chez lui.
    pub fn raconter(&mut self, evenement: &Evenement, partie: &Partie) {
        if visible_par_tous(evenement) {
            self.nouvelles.extend(evenement_en_texte(evenement, partie));
        }
    }

    /// Ce qui est arrivé au héros de l'invité pendant le combat. Renvoie ce que l'hôte doit voir aussi.
    pub fn raconter_au_compagnon(&mut self, partie: &mut Partie) -> Vec<Evenement> {
        partie.changer_de_point_de_vue();
        let evenements = std::mem::take(&mut partie.evenements);
        for evenement in &evenements {
            self.nouvelles.extend(evenement_en_texte(evenement, partie));
        }
        partie.changer_de_point_de_vue();
        evenements.into_iter().filter(visible_par_tous).collect()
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

// ================================================================== l'invité

/// L'invité, dès qu'il est connecté.
pub struct Invite {
    connexion: Connexion,
    /// Nombre d'actions envoyées, et nombre d'actions que l'hôte a déjà jouées.
    envoyees: u32,
    jouees: u32,
}

impl Invite {
    /// Se présente à l'hôte avec le héros de sa partie.
    pub fn dire_bonjour(mut connexion: Connexion, partie: &Partie) -> Result<Invite, String> {
        connexion.envoyer(&format!("BONJOUR {} {}", personnage_en_texte(partie.personnage), heros_en_une_ligne(&partie.heros)))?;
        Ok(Invite { connexion, envoyees: 0, jouees: 0 })
    }

    /// Lit ce que l'hôte a envoyé et met la partie à jour. Renvoie `true` s'il a répondu quelque chose.
    /// Les nouvelles sont ajoutées à `nouvelles`. Une erreur si l'hôte refuse, ou s'il est parti.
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

    pub fn envoyer_action(&mut self, action: &Action) -> Result<(), String> {
        self.envoyees += 1;
        self.connexion.envoyer(&action_en_texte(action))
    }

    /// Après une sauvegarde : c'est ici que l'hôte fera réapparaître notre héros.
    pub fn envoyer_point(&mut self, point: Position) -> Result<(), String> {
        self.connexion.envoyer(&format!("POINT {} {}", point.x, point.y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mode_de_jeu::combat::{avancer_combat, Visee};
    use crate::mode_de_jeu::deplacement::Direction;
    use crate::mode_de_jeu::parties::Lieu;
    use crate::monde::biomes::Biome;
    use crate::personnages::monstre::{Monstre, TypeMonstre};
    use std::net::{TcpListener, TcpStream};
    use std::thread::sleep;
    use std::time::Duration;

    /// Deux connexions reliées l'une à l'autre, sur un port libre choisi par le système.
    fn deux_bouts() -> (Connexion, Connexion) {
        let ecoute = TcpListener::bind("127.0.0.1:0").unwrap();
        let invite = TcpStream::connect(ecoute.local_addr().unwrap()).unwrap();
        let (hote, _) = ecoute.accept().unwrap();
        (Connexion::depuis_flux(hote).unwrap(), Connexion::depuis_flux(invite).unwrap())
    }

    /// Martin héberge, Hugo le rejoint à côté de lui. Renvoie les deux côtés et leurs parties.
    fn partie_a_deux() -> (Hote, Partie, Invite, Partie) {
        let (cote_hote, cote_invite) = deux_bouts();
        let mut chez_martin = Partie::new(Personnage::Martin);
        let mut chez_hugo = Partie::new(Personnage::Hugo);
        let p = chez_martin.heros.position;
        chez_hugo.heros.position = Position { x: p.x + 1, y: p.y };
        chez_hugo.heros.niveau = 7;
        let mut visiteur = Visiteur::new(cote_hote);
        let mut invite = Invite::dire_bonjour(cote_invite, &chez_hugo).unwrap();
        loop {
            if let Some((personnage, heros)) = visiteur.se_presente(Personnage::Martin).unwrap() {
                chez_martin.accueillir(personnage, heros);
                break;
            }
            sleep(Duration::from_millis(2));
        }
        let hote = visiteur.accepter();
        while !invite.recevoir(&mut chez_hugo, &mut Vec::new()).unwrap() {
            sleep(Duration::from_millis(2));
        }
        (hote, chez_martin, invite, chez_hugo)
    }

    /// L'hôte joue l'action en attente et répond ; l'invité lit la réponse.
    fn un_echange(hote: &mut Hote, a: &mut Partie, invite: &mut Invite, b: &mut Partie) -> Vec<Nouvelle> {
        let mut nouvelles = Vec::new();
        for _ in 0..1000 {
            hote.jouer_les_actions(a).unwrap();
            hote.envoyer(a, 1.0).unwrap();
            sleep(Duration::from_millis(5));
            invite.recevoir(b, &mut nouvelles).unwrap();
            if !invite.attend_une_reponse() {
                return nouvelles;
            }
        }
        panic!("l'hôte n'a pas répondu");
    }

    #[test]
    fn l_invite_marche_et_les_deux_joueurs_voient_la_meme_chose() {
        let (mut hote, mut a, mut invite, mut b) = partie_a_deux();
        let depart = a.compagnon.as_ref().unwrap().heros.position;
        let mut attendu = depart;
        for direction in [Direction::Droite, Direction::Bas, Direction::Gauche, Direction::Haut] {
            invite.envoyer_action(&Action::Bouger(direction)).unwrap();
            assert!(invite.attend_une_reponse());
            un_echange(&mut hote, &mut a, &mut invite, &mut b);
            attendu = a.compagnon.as_ref().unwrap().heros.position;
            assert_eq!(b.heros.position, attendu);
        }
        let _ = attendu;
        assert!(b.personnage == Personnage::Hugo && b.heros.niveau == 7);
        assert_eq!(b.compagnon.as_ref().unwrap().heros.position, a.heros.position);
        assert_eq!(b.monstres.len(), a.monstres.len());
        assert_eq!(b.animaux.len(), a.animaux.len());
        assert_eq!(b.pnjs.len(), a.pnjs.len());
        assert_eq!(b.heros.inventaire.sac.len(), a.compagnon.as_ref().unwrap().heros.inventaire.sac.len());
        // l'état relu puis réécrit est le même (les rôles MOI et AUTRE mis à part)
        assert_eq!(etat_en_texte(&b).split(';').nth(4), etat_en_texte(&a).split(';').nth(4));
    }

    #[test]
    fn l_invite_frappe_un_monstre_et_gagne_l_xp() {
        let (mut hote, mut a, mut invite, mut b) = partie_a_deux();
        let h = a.compagnon.as_ref().unwrap().heros.position;
        a.monstres.clear();
        a.animaux.clear();
        let place = Position { x: h.x + 1, y: h.y };
        let mut gobelin = Monstre::new(TypeMonstre::Gobelin, Biome::Foret, place);
        gobelin.competences.pv = 1.0;
        a.monstres.push(gobelin);
        invite.envoyer_action(&Action::Frapper(Visee { x: h.x as f32 + 1.5, y: h.y as f32 + 0.5 })).unwrap();
        let nouvelles = un_echange(&mut hote, &mut a, &mut invite, &mut b);
        assert!(nouvelles.iter().any(|n| matches!(n, Nouvelle::Evenement(Evenement::Vaincu(nom, 20, 0)) if nom == "Gobelin")));
        assert!(b.monstres.is_empty());
        assert_eq!(b.heros.xp, 20);
        assert_eq!(a.heros.xp, 20); // l'hôte est à côté : il la gagne aussi
    }

    #[test]
    fn tous_les_lieux_et_le_combat_passent_par_l_etat() {
        let (mut hote, mut a, mut invite, mut b) = partie_a_deux();
        for lieu in [Lieu::Tour(0), Lieu::Tour(1), Lieu::Tour(2), Lieu::Arene] {
            match lieu {
                Lieu::Tour(n) => a.entrer_dans_la_tour(n),
                Lieu::Arene | Lieu::Monde => a.entrer_dans_l_arene(),
            }
            // tout près du boss, pour qu'il attaque
            a.heros.position = Position { x: 8, y: 6 };
            for _ in 0..8 {
                avancer_combat(&mut a, 0.04);
                hote.raconter_au_compagnon(&mut a);
                invite.envoyer_action(&Action::ChangerElement(1)).unwrap();
                un_echange(&mut hote, &mut a, &mut invite, &mut b);
                assert_eq!(b.lieu(), lieu);
                assert_eq!(b.projectiles.len(), a.projectiles.len());
                assert_eq!(b.coups_armes.len(), a.coups_armes.len());
                assert_eq!(b.souffle.is_some(), a.souffle.is_some());
            }
            a.sortir();
        }
    }

    #[test]
    fn la_course_de_matteo_arrive_chez_l_invite() {
        let (mut hote, mut a, mut invite, mut b) = partie_a_deux();
        // en pleine forêt, loin des maisons
        a.heros.position = Position { x: 169, y: 156 };
        for _ in 0..200 {
            a.faire_apparaitre_matteo();
            if a.poursuite().is_some() {
                break;
            }
        }
        assert!(a.poursuite().is_some());
        invite.envoyer_action(&Action::ChangerElement(1)).unwrap();
        un_echange(&mut hote, &mut a, &mut invite, &mut b);
        let (ici, la_bas) = (a.poursuite().unwrap(), b.poursuite().unwrap());
        assert_eq!(ici.chemin(), la_bas.chemin());
        assert!(b.est_matteo_en_fuite(b.pnjs.len() - 1));
    }

    #[test]
    fn le_meme_heros_est_refuse() {
        let (cote_hote, cote_invite) = deux_bouts();
        let mut partie = Partie::new(Personnage::Martin);
        let mut visiteur = Visiteur::new(cote_hote);
        let mut invite = Invite::dire_bonjour(cote_invite, &partie).unwrap();
        while let Ok(None) = visiteur.se_presente(Personnage::Martin) {
            sleep(Duration::from_millis(2));
        }
        drop(visiteur);
        loop {
            match invite.recevoir(&mut partie, &mut Vec::new()) {
                Ok(_) => sleep(Duration::from_millis(2)),
                Err(raison) => {
                    assert!(raison.contains("déjà pris"), "{}", raison);
                    break;
                }
            }
        }
    }

    #[test]
    fn quand_un_joueur_part_l_autre_est_prevenu() {
        let (mut hote, mut a, invite, _b) = partie_a_deux();
        drop(invite);
        let mut parti = false;
        for _ in 0..500 {
            if hote.jouer_les_actions(&mut a).is_err() {
                parti = true;
                break;
            }
            sleep(Duration::from_millis(2));
        }
        assert!(parti);
        a.dire_au_revoir();
        assert!(a.compagnon.is_none());
    }

    #[test]
    fn un_etat_abime_ne_change_rien() {
        let mut partie = Partie::new(Personnage::Hugo);
        let monstres = partie.monstres.len();
        for ligne in ["", "LIEU TOUR 9", "LIEU MONDE", "MONSTRE GOBELIN FORET 1", "MOI HUGO"] {
            assert!(appliquer_etat(&mut partie, ligne).is_err(), "« {} »", ligne);
        }
        assert_eq!(partie.monstres.len(), monstres);
    }
}
