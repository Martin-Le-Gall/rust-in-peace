use macroquad::color::{Color, BLACK, WHITE};
use macroquad::input::{is_key_down, is_key_pressed, is_mouse_button_down, is_mouse_button_pressed, is_quit_requested, mouse_position, mouse_wheel, prevent_quit, KeyCode, MouseButton};
use macroquad::math::{vec2, Rect};
use macroquad::rand::gen_range;
use macroquad::shapes::{draw_circle, draw_circle_lines, draw_ellipse, draw_ellipse_lines, draw_line, draw_rectangle, draw_rectangle_lines, draw_triangle};
use macroquad::text::{draw_text, measure_text};
use macroquad::texture::{draw_texture_ex, DrawTextureParams, FilterMode, Image, Texture2D};
use macroquad::time::get_frame_time;
use macroquad::window::{clear_background, next_frame, screen_height, screen_width, Conf};

use super::asset::{self, bruit, rgb, Bords, Perso, Tuiles, MAISON_AU_DESSUS, PIX};
use crate::fonctionnement::messages::{texte_evenement, texte_position};
use crate::arsenal::competences::Competences;
use crate::arsenal::elements::{nom_element, Element};
use crate::arsenal::objets::{Arme, TypeArmure};
use crate::fonctionnement::sauvegarde;
use pause::ChoixPause;
use crate::mode_de_jeu::combat::{
    avancer_combat, avancer_sans_blesser, numero_element, vient_d_attaquer, Coup, CoupArme, Projectile, Souffle, Tir, Visee, DUREE_SOUFFLE, ELEMENTS, PREPARATION_COUP,
    PREPARATION_SOUFFLE,
};
use crate::mode_de_jeu::deplacement::{deplacer_mobs, Action, Direction, Evenement, Position};
use crate::mode_de_jeu::parties::{Compagnon, Lieu, Partie, Personnage, Poursuite, AVANCE_MATTEO, ATTENTE_MIN_MATTEO, PERIODE_MATTEO};
use crate::monde::biomes::Biome;
use crate::monde::carte::{Carte, Case, Maison, Meuble, MODELES};
use crate::monde::interieurs::{ARENE_FINALE, NOMS_DES_TOURS, NOM_ARENE, SALLE_DU_BOSS};
use crate::personnages::animaux::Espece;
use crate::personnages::boss::Boss;
use crate::personnages::entite::Entite;
use crate::personnages::heros::{Heros, Monture};
use crate::personnages::monstre::{Monstre, TypeMonstre};
use crate::personnages::pnj::{Pnj, SituationMatteo, SITUATIONS_MATTEO};
use crate::reseau::nouvelles::Nouvelle;
use crate::reseau::session::{Hote, Invite};

mod combat;
mod competences;
mod decor;
mod fenetre;
mod interface;
mod inventaire;
mod menu;
mod minicarte;
mod multijoueur;
mod pause;
mod personnages;
mod sols;
mod vue;

use combat::*;
use decor::*;
use interface::*;
use minicarte::*;
use personnages::*;
use sols::*;
use vue::*;

const ECHELLE: f32 = 3.0;
const TAILLE_CASE: f32 = PIX as f32 * ECHELLE;
const VUE_LARGEUR: i32 = 21;
const VUE_HAUTEUR: i32 = 15;
const DUREE_PAS: f32 = 0.16;

const PERIODE_MOBS: f32 = 0.45;
const DUREE_PAS_MOB: f32 = 0.35;
const DUREE_PAS_MATTEO: f32 = 0.14;
const DUREE_COUP: f32 = 0.22;
const DUREE_CHIFFRE: f32 = 0.9;
const DUREE_BLESSURE: f32 = 0.3;
const DUREE_CHOIX_ELEMENT: f32 = 1.6;
const DUREE_COUP_ENNEMI: f32 = 0.32;
const DUREE_NIVEAU: f32 = 2.8;

/// Numéro d'un héros dans la planche de sprites (Matteo, le 4e, est un PNJ).
fn numero_planche(personnage: Personnage) -> usize {
    match personnage {
        Personnage::Dimitri => 0,
        Personnage::Hugo => 1,
        Personnage::Martin => 2,
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Ambiance {
    Nature(Biome),
    Citadelle,
    Maison,
    Tour(usize),
    Arene,
}

impl Ambiance {
    /// Le nom à afficher.
    fn nom(&self) -> &'static str {
        match self {
            Ambiance::Nature(biome) => biome.nom(),
            Ambiance::Citadelle => "Citadelle de l'ESEO",
            Ambiance::Maison => "Dans une maison",
            Ambiance::Tour(numero) => NOMS_DES_TOURS[*numero],
            Ambiance::Arene => NOM_ARENE,
        }
    }
}

const AIDE: &str = "Bienvenue ! Z Q S D ou flèches pour bouger (garde la touche enfoncée). Clic gauche : arme, clic droit : sortilège (vers la souris), molette : élément du sort. F : monter / descendre, A : carte, E : inventaire, C : compétences, Échap : menu.";

/// Réglages de la fenêtre : titre et taille.
pub fn configuration() -> Conf {
    Conf {
        window_title: String::from("Rust in Peace"),
        window_width: (VUE_LARGEUR as f32 * TAILLE_CASE) as i32,
        window_height: (VUE_HAUTEUR as f32 * TAILLE_CASE) as i32,
        window_resizable: false,
        ..Default::default()
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Regard {
    Bas,
    Haut,
    Gauche,
    Droite,
}

#[derive(Clone, Copy, PartialEq)]
enum Panneau {
    Aucun,
    Carte,
    Inventaire,
    Competences,
    Pause,
    Mort,
}

struct Particule {
    x: f32,
    y: f32,
    vitesse: f32,
    phase: f32,
}

struct CoupEnnemi {
    de: Position,
    sur: Position,
    coup: Coup,
    age: f32,
}

struct Chiffre {
    position: Position,
    texte: String,
    couleur: Color,
    age: f32,
}

struct CompagnonAffiche {
    x: f32,
    y: f32,
    regard: Regard,
    marche: f32,
}

struct Affichage {
    x: f32,
    y: f32,
    regard: Regard,
    marche: f32,
    attente: f32,
    message: String,
    lettres: f32,
    age_message: f32,
    lieu: Option<Ambiance>,
    age_biome: f32,
    particules: Vec<Particule>,
    panneau: Panneau,
    temps: f32,
    pas_matteo: f32,
    anciens_monstres: Vec<Position>,
    anciens_animaux: Vec<Position>,
    ancien_boss: Option<Position>,
    depuis_mobs: f32,
    angle_coup: f32,
    age_coup: f32,
    chiffres: Vec<Chiffre>,
    coups_ennemis: Vec<CoupEnnemi>,
    age_blessure: f32,
    age_choix_element: f32,
    age_niveau: f32,
    ecran_gris: Option<Texture2D>,
    attendre_relache: bool,
    compagnon: Option<CompagnonAffiche>,
    attend_l_hote: bool,
}

impl Affichage {
    /// L'affichage au début d'une partie.
    fn nouveau(partie: &Partie) -> Affichage {
        let mut particules = Vec::new();
        for _ in 0..90 {
            particules.push(Particule {
                x: gen_range(0.0, screen_width()),
                y: gen_range(0.0, screen_height()),
                vitesse: gen_range(0.6, 1.4),
                phase: gen_range(0.0, std::f32::consts::TAU),
            });
        }
        Affichage {
            x: partie.heros.position.x as f32,
            y: partie.heros.position.y as f32,
            regard: Regard::Bas,
            marche: 0.0,
            attente: 0.0,
            message: String::new(),
            lettres: 0.0,
            age_message: 0.0,
            lieu: None,
            age_biome: 0.0,
            particules,
            panneau: Panneau::Aucun,
            temps: 0.0,
            pas_matteo: 0.0,
            anciens_monstres: Vec::new(),
            anciens_animaux: Vec::new(),
            ancien_boss: None,
            depuis_mobs: 0.0,
            angle_coup: 0.0,
            age_coup: DUREE_COUP,
            chiffres: Vec::new(),
            coups_ennemis: Vec::new(),
            age_blessure: DUREE_BLESSURE,
            age_choix_element: DUREE_CHOIX_ELEMENT,
            age_niveau: DUREE_NIVEAU,
            ecran_gris: None,
            attendre_relache: false,
            compagnon: None,
            attend_l_hote: false,
        }
    }

    /// Ouvre un panneau, ou le referme s'il est déjà ouvert.
    fn basculer(&mut self, panneau: Panneau) {
        if matches!(self.panneau, Panneau::Pause | Panneau::Mort) {
            return;
        }
        self.panneau = if self.panneau == panneau { Panneau::Aucun } else { panneau };
    }

    /// Montre un événement : les dégâts en chiffres flottants, le reste dans la boîte de dialogue.
    fn montrer(&mut self, evenement: &Evenement, partie: &Partie) {
        if let Evenement::Touche(_, perte, position) = evenement {
            self.ajouter_chiffre(*position, format!("-{:.0}", perte), rgb(255, 230, 90));
            return;
        }
        if let Evenement::HerosBlesse(_, perte) = evenement {
            self.ajouter_chiffre(partie.heros.position, format!("-{:.0}", perte), rgb(255, 80, 70));
            self.age_blessure = 0.0;
            return;
        }
        if let Evenement::ElementChoisi = evenement {
            self.age_choix_element = 0.0;
            return;
        }
        if let Evenement::EnnemiFrappe(de, sur, coup) = evenement {
            self.coups_ennemis.push(CoupEnnemi { de: *de, sur: *sur, coup: *coup, age: 0.0 });
            return;
        }
        if let Evenement::HerosMort = evenement {
            self.panneau = Panneau::Mort;
            self.ecran_gris = None;
            return;
        }
        if let Evenement::Reapparition = evenement {
            self.panneau = Panneau::Aucun;
            self.ecran_gris = None;
            self.coups_ennemis.clear();
            self.anciens_monstres.clear();
            self.anciens_animaux.clear();
        }
        if let Evenement::Vaincu(_, _, niveaux, _) = evenement {
            self.anciens_monstres.clear();
            self.anciens_animaux.clear();
            if *niveaux > 0 {
                self.age_niveau = 0.0;
            }
        }
        let texte = texte_evenement(evenement, partie);
        if !texte.is_empty() && (texte != self.message || self.age_message > 4.0) {
            self.afficher_message(&texte);
        }
    }

    /// Fait monter un texte au-dessus d'une case (les dégâts).
    fn ajouter_chiffre(&mut self, position: Position, texte: String, couleur: Color) {
        self.chiffres.push(Chiffre { position, texte, couleur, age: 0.0 });
    }

    /// Le message affiché, ou un texte vide s'il est trop ancien.
    fn message_recent(&self) -> &str {
        if self.age_message < 4.0 { &self.message } else { "" }
    }

    /// Ouvre la boîte de dialogue avec ce texte.
    fn afficher_message(&mut self, texte: &str) {
        self.message = String::from(texte);
        self.lettres = 0.0;
        self.age_message = 0.0;
    }

    /// Le héros affiché est-il arrivé sur sa case ?
    fn arrive(&self, partie: &Partie) -> bool {
        let cible = partie.heros.position;
        (self.x - cible.x as f32).abs() < 0.001 && (self.y - cible.y as f32).abs() < 0.001
    }

    /// Fait avancer le temps : glissement du héros, animations, textes, météo.
    fn avancer(&mut self, partie: &Partie, dt: f32) {
        self.temps += dt;
        self.attente -= dt;
        self.age_message += dt;
        self.age_biome += dt;
        self.lettres += dt * 45.0;
        self.age_coup += dt;
        self.age_blessure += dt;
        self.age_choix_element += dt;
        self.age_niveau += dt;
        for chiffre in self.chiffres.iter_mut() {
            chiffre.age += dt;
        }
        self.chiffres.retain(|chiffre| chiffre.age < DUREE_CHIFFRE);
        for coup in self.coups_ennemis.iter_mut() {
            coup.age += dt;
        }
        self.coups_ennemis.retain(|coup| coup.age < DUREE_COUP_ENNEMI);

        let cible = partie.heros.position;
        if glisser(&mut self.x, &mut self.y, cible, partie.heros.monture.is_some(), dt) {
            self.marche += dt;
        } else {
            self.marche = 0.0;
        }
        self.avancer_compagnon(partie, dt);

        let lieu = match partie.lieu() {
            Lieu::Tour(numero) => Some(Ambiance::Tour(numero)),
            Lieu::Arene => Some(Ambiance::Arene),
            Lieu::Maison(_) => Some(Ambiance::Maison),
            Lieu::Monde => match partie.carte.case(cible) {
                Some(Case::Dalle) => Some(Ambiance::Citadelle),
                Some(case) => match case.biome() {
                    Some(biome) => Some(Ambiance::Nature(biome)),
                    None => self.lieu,
                },
                None => self.lieu,
            },
        };
        if lieu != self.lieu {
            self.lieu = lieu;
            self.age_biome = 0.0;
        }

        self.bouger_particules(dt);
    }

    /// Le compagnon glisse aussi vers sa case, et regarde là où il va.
    fn avancer_compagnon(&mut self, partie: &Partie, dt: f32) {
        let heros = match &partie.compagnon {
            Some(compagnon) => &compagnon.heros,
            None => {
                self.compagnon = None;
                return;
            }
        };
        let cible = heros.position;
        let affiche = self.compagnon.get_or_insert(CompagnonAffiche { x: cible.x as f32, y: cible.y as f32, regard: Regard::Bas, marche: 0.0 });
        let dx = cible.x as f32 - affiche.x;
        let dy = cible.y as f32 - affiche.y;
        if dx.abs() > dy.abs() {
            affiche.regard = if dx > 0.0 { Regard::Droite } else { Regard::Gauche };
        } else if dy != 0.0 {
            affiche.regard = if dy > 0.0 { Regard::Bas } else { Regard::Haut };
        }
        if glisser(&mut affiche.x, &mut affiche.y, cible, heros.monture.is_some(), dt) {
            affiche.marche += dt;
        } else {
            affiche.marche = 0.0;
        }
    }

    /// Fait tomber la neige, le sable ou les lucioles.
    fn bouger_particules(&mut self, dt: f32) {
        let largeur = screen_width();
        let hauteur = screen_height();
        for p in self.particules.iter_mut() {
            match self.lieu {
                Some(Ambiance::Nature(Biome::Montagne)) => {
                    p.y += 60.0 * p.vitesse * dt;
                    p.x += (self.temps * 1.5 + p.phase).sin() * 20.0 * dt - 15.0 * dt;
                }
                Some(Ambiance::Nature(Biome::Desert)) => {
                    p.x += 260.0 * p.vitesse * dt;
                    p.y += (self.temps * 3.0 + p.phase).sin() * 10.0 * dt;
                }
                Some(Ambiance::Citadelle) | Some(Ambiance::Arene) => {
                    p.y -= 40.0 * p.vitesse * dt;
                    p.x += (self.temps * 2.0 + p.phase).sin() * 15.0 * dt;
                }
                Some(Ambiance::Nature(Biome::Foret)) | Some(Ambiance::Nature(Biome::Mer)) | Some(Ambiance::Maison) | Some(Ambiance::Tour(_)) | None => {
                    p.x += (self.temps * 0.7 + p.phase).cos() * 12.0 * dt;
                    p.y += (self.temps * 0.9 + p.phase).sin() * 12.0 * dt;
                }
            }
            if p.y > hauteur {
                p.y -= hauteur;
            }
            if p.x > largeur {
                p.x -= largeur;
            }
            if p.x < 0.0 {
                p.x += largeur;
            }
            if p.y < 0.0 {
                p.y += hauteur;
            }
        }
    }
}

/// Fait glisser un personnage affiché vers sa vraie case.
fn glisser(x: &mut f32, y: &mut f32, cible: Position, a_une_monture: bool, dt: f32) -> bool {
    let dx = cible.x as f32 - *x;
    let dy = cible.y as f32 - *y;
    let distance = (dx * dx + dy * dy).sqrt();
    let vitesse = if a_une_monture { 1.7 } else { 1.0 } / DUREE_PAS;
    if distance > 3.0 {
        *x = cible.x as f32;
        *y = cible.y as f32;
    } else if distance > 0.0 {
        let pas = (vitesse * dt).min(distance);
        *x += dx / distance * pas;
        *y += dy / distance * pas;
        return true;
    }
    false
}

enum Role {
    Solo,
    Hote(Hote),
    Invite(Invite),
}

enum Fin {
    Menu(String),
    Fermer,
}

/// Lance le jeu dans la fenêtre.
pub async fn jouer() {
    prevent_quit();
    let tuiles = asset::creer();
    let vitrine = Partie::new(Personnage::Martin);
    let plans = Plans {
        monde: Plan::nouveau(&vitrine.carte),
        tour: Plan::nouveau(&Carte::depuis_plan(SALLE_DU_BOSS)),
        arene: Plan::nouveau(&Carte::depuis_plan(ARENE_FINALE)),
    };
    let minicarte = creer_minicarte(&vitrine.carte);
    let vignette = creer_vignette();
    let mut fond = menu::Fond::nouveau(&vitrine);

    let mut message = String::new();
    loop {
        let decor = multijoueur::Decor { vitrine: &vitrine, plan: &plans.monde, tuiles: &tuiles, vignette: &vignette };
        let choix = match menu::choisir(&mut fond, &decor, &message).await {
            Some(choix) => choix,
            None => break,
        };
        let (mode, personnage) = choix;
        let mut partie = Partie::new(personnage);
        let accueil = accueillir_le_joueur(&mut partie);
        let pret = match mode {
            menu::Mode::Solo => Ok(Role::Solo),
            menu::Mode::Creer => multijoueur::attendre_un_invite(&mut fond, &decor, &mut partie).await.map(Role::Hote),
            menu::Mode::Rejoindre => multijoueur::rejoindre(&mut fond, &decor, &mut partie).await.map(Role::Invite),
        };
        let fin = match pret {
            Ok(role) => jouer_partie(partie, role, &accueil, &plans, &tuiles, &minicarte, &vignette).await,
            Err(fin) => fin,
        };
        match fin {
            Fin::Menu(texte) => message = texte,
            Fin::Fermer => break,
        }
    }
}

/// Reprend la sauvegarde du héros, et renvoie la phrase de début de partie.
fn accueillir_le_joueur(partie: &mut Partie) -> String {
    let personnage = partie.personnage;
    match sauvegarde::charger(partie) {
        Ok(true) => format!("Bon retour, {} ! Tu reprends au niveau {}. {}", personnage.nom(), partie.heros.niveau, AIDE),
        Ok(false) => format!("{} commence l'aventure à {}. {}", personnage.nom(), personnage.lieu_de_depart(), AIDE),
        Err(erreur) => format!("{} Nouvelle partie.", erreur),
    }
}

/// Une partie avec le héros choisi, reprise là où il en était.
async fn jouer_partie(mut partie: Partie, mut role: Role, accueil: &str, plans: &Plans, tuiles: &Tuiles, minicarte: &Texture2D, vignette: &Texture2D) -> Fin {
    let mut affichage = Affichage::nouveau(&partie);
    affichage.afficher_message(accueil);
    let mut depuis_matteo = 0.0;
    let mut dernier_biome = partie.biome_du_heros();

    loop {
        let dt = get_frame_time().min(0.05);
        if is_quit_requested() {
            enregistrer(&mut partie, &mut affichage);
            return Fin::Fermer;
        }
        let mut depart = None;
        match &mut role {
            Role::Solo => {}
            Role::Hote(hote) => match hote.jouer_les_actions(&mut partie) {
                Ok(evenements) => {
                    for evenement in evenements {
                        affichage.montrer(&evenement, &partie);
                    }
                }
                Err(erreur) => depart = Some(erreur),
            },
            Role::Invite(invite) => {
                if let Err(erreur) = suivre_l_hote(invite, &mut partie, &mut affichage, dt) {
                    enregistrer(&mut partie, &mut affichage);
                    return Fin::Menu(format!("{} Ta progression est enregistrée.", erreur));
                }
            }
        }
        if let Some(erreur) = depart {
            continuer_seul(&mut role, &mut partie, &mut affichage, &erreur);
        }
        let je_fais_tourner_le_jeu = !matches!(role, Role::Invite(_));
        let en_marche = je_fais_tourner_le_jeu && (affichage.panneau == Panneau::Aucun || partie.compagnon.is_some());
        depuis_matteo += dt;
        let change_de_biome = partie.a_change_de_biome(&mut dernier_biome);
        let c_est_l_heure = depuis_matteo > PERIODE_MATTEO || (change_de_biome && depuis_matteo > ATTENTE_MIN_MATTEO);
        if c_est_l_heure && en_marche && affichage.panneau == Panneau::Aucun {
            depuis_matteo = 0.0;
            if let Some(evenement) = partie.faire_apparaitre_matteo() {
                affichage.afficher_message(&texte_evenement(&evenement, &partie));
                affichage.pas_matteo = 0.0;
            }
        }
        if en_marche {
            affichage.depuis_mobs += dt;
            if affichage.depuis_mobs > PERIODE_MOBS {
                affichage.depuis_mobs = 0.0;
                affichage.anciens_monstres = partie.monstres.iter().map(|m| m.position).collect();
                affichage.anciens_animaux = partie.animaux.iter().map(|a| a.position).collect();
                affichage.ancien_boss = Some(partie.boss.position);
                deplacer_mobs(&mut partie);
            }
            let mut mort = false;
            for evenement in avancer_combat(&mut partie, dt) {
                mort = mort || matches!(evenement, Evenement::HerosMort);
                affichage.montrer(&evenement, &partie);
                if let Role::Hote(hote) = &mut role {
                    hote.raconter(&evenement, &partie);
                }
            }
            if let Role::Hote(hote) = &mut role {
                for evenement in hote.raconter_au_compagnon(&mut partie) {
                    affichage.montrer(&evenement, &partie);
                }
            }
            if mort {
                enregistrer(&mut partie, &mut affichage);
            }
        }
        if je_fais_tourner_le_jeu && partie.poursuite().is_some() {
            affichage.pas_matteo += dt / DUREE_PAS_MATTEO;
            while affichage.pas_matteo >= 1.0 {
                affichage.pas_matteo -= 1.0;
                partie.avancer_poursuite();
            }
        }

        if affichage.panneau == Panneau::Pause && is_mouse_button_pressed(MouseButton::Left) {
            match pause::choix_sous_la_souris() {
                Some(ChoixPause::Reprendre) => {
                    affichage.panneau = Panneau::Aucun;
                    affichage.attendre_relache = true;
                }
                Some(ChoixPause::Sauvegarder) => match sauvegarde::enregistrer(&mut partie) {
                    Ok(()) => {
                        affichage.afficher_message("Partie sauvegardée : tu réapparaîtras ici.");
                        if let Role::Invite(invite) = &mut role {
                            let _ = invite.envoyer_point(partie.point_de_reapparition);
                        }
                    }
                    Err(erreur) => affichage.afficher_message(&erreur),
                },
                Some(ChoixPause::Quitter) => {
                    enregistrer(&mut partie, &mut affichage);
                    return Fin::Menu(String::new());
                }
                None => {}
            }
        }
        if let Some(action) = lire_action(&mut affichage, &partie) {
            if let Role::Invite(invite) = &mut role {
                let _ = invite.envoyer_action(&action);
                affichage.attend_l_hote = true;
            } else {
                match partie.executer(action) {
                    Some(evenement) => {
                        affichage.montrer(&evenement, &partie);
                        if let Role::Hote(hote) = &mut role {
                            hote.raconter(&evenement, &partie);
                        }
                    }
                    None => {
                        enregistrer(&mut partie, &mut affichage);
                        return Fin::Menu(String::new());
                    }
                }
            }
        }
        if let Role::Hote(hote) = &mut role {
            if let Err(erreur) = hote.envoyer(&partie, dt) {
                continuer_seul(&mut role, &mut partie, &mut affichage, &erreur);
            }
        }
        if is_key_pressed(KeyCode::A) && partie.lieu() == Lieu::Monde {
            affichage.basculer(Panneau::Carte);
        }
        if is_key_pressed(KeyCode::E) {
            affichage.basculer(Panneau::Inventaire);
        }
        if is_key_pressed(KeyCode::C) {
            affichage.basculer(Panneau::Competences);
        }
        affichage.avancer(&partie, dt);

        if affichage.ecran_gris.is_none() {
            dessiner_monde(&partie, plans, tuiles, vignette, &affichage);
        }
        if affichage.panneau == Panneau::Mort && affichage.ecran_gris.is_none() {
            affichage.ecran_gris = Some(pause::capturer_en_gris());
        }
        match affichage.panneau {
            Panneau::Carte => dessiner_minicarte(minicarte, &partie, tuiles, &affichage),
            Panneau::Inventaire => {
                inventaire::dessiner(&partie, tuiles, affichage.message_recent());
            }
            Panneau::Competences => {
                competences::dessiner(&partie, affichage.message_recent());
            }
            Panneau::Pause => {
                pause::dessiner_pause(affichage.message_recent());
            }
            Panneau::Mort => {
                if let Some(gris) = &affichage.ecran_gris {
                    pause::dessiner_mort(gris, partie.lieu() != Lieu::Monde && partie.compagnon_vivant());
                }
            }
            Panneau::Aucun => {
                dessiner_montee_niveau(&partie, &affichage);
                dessiner_dialogue(tuiles, &affichage);
                dessiner_choix_element(&partie, &affichage);
                dessiner_viseur();
            }
        }
        next_frame().await;
    }
}

/// L'invité est parti : l'hôte continue la partie tout seul.
fn continuer_seul(role: &mut Role, partie: &mut Partie, affichage: &mut Affichage, erreur: &str) {
    *role = Role::Solo;
    partie.dire_au_revoir();
    affichage.afficher_message(&format!("{} Tu continues seul.", erreur));
}

/// Chez l'invité : applique l'état et les nouvelles reçus de l'hôte, et fait glisser ce qui bouge.
fn suivre_l_hote(invite: &mut Invite, partie: &mut Partie, affichage: &mut Affichage, dt: f32) -> Result<(), String> {
    affichage.depuis_mobs += dt;
    affichage.pas_matteo = (affichage.pas_matteo + dt / DUREE_PAS_MATTEO).min(1.0);
    avancer_sans_blesser(partie, dt);

    let monstres: Vec<Position> = partie.monstres.iter().map(|m| m.position).collect();
    let animaux: Vec<Position> = partie.animaux.iter().map(|a| a.position).collect();
    let boss = partie.boss.position;
    let lieu = partie.lieu();
    let pas_matteo = partie.poursuite().map(|p| p.pas());
    let mut nouvelles = Vec::new();
    invite.recevoir(partie, &mut nouvelles)?;

    let a_bouge = !partie.monstres.iter().map(|m| m.position).eq(monstres.iter().copied())
        || !partie.animaux.iter().map(|a| a.position).eq(animaux.iter().copied())
        || partie.boss.position != boss;
    if a_bouge {
        let memes = lieu == partie.lieu();
        affichage.anciens_monstres = if memes && monstres.len() == partie.monstres.len() { monstres } else { Vec::new() };
        affichage.anciens_animaux = if memes && animaux.len() == partie.animaux.len() { animaux } else { Vec::new() };
        affichage.ancien_boss = Some(boss);
        affichage.depuis_mobs = 0.0;
    }
    if partie.poursuite().map(|p| p.pas()) != pas_matteo {
        affichage.pas_matteo = 0.0;
    }
    for nouvelle in nouvelles {
        match nouvelle {
            Nouvelle::Texte(texte) => affichage.afficher_message(&texte),
            Nouvelle::Evenement(evenement) => {
                affichage.montrer(&evenement, partie);
                if let Evenement::HerosMort = evenement {
                    enregistrer(partie, affichage);
                }
            }
        }
    }
    affichage.attend_l_hote = invite.attend_une_reponse();
    Ok(())
}

/// Dessine le lieu du héros (le monde, une tour ou une maison), puis les infos par-dessus.
fn dessiner_monde(partie: &Partie, plans: &Plans, tuiles: &Tuiles, vignette: &Texture2D, affichage: &Affichage) {
    let carte = partie.carte_actuelle();
    if matches!(partie.lieu(), Lieu::Maison(_)) {
        let camera = camera_interieur(carte);
        dessiner_interieur(partie, tuiles, camera, affichage);
        dessiner_combat(partie, camera, affichage);
    } else {
        let plan = match partie.lieu() {
            Lieu::Monde | Lieu::Maison(_) => {
                clear_background(rgb(48, 104, 200));
                &plans.monde
            }
            Lieu::Tour(_) => {
                clear_background(rgb(20, 16, 26));
                &plans.tour
            }
            Lieu::Arene => {
                clear_background(rgb(20, 16, 26));
                &plans.arene
            }
        };
        let camera = camera(affichage, carte);
        dessiner_sols(carte, plan, tuiles, camera, affichage.temps);
        dessiner_objets_et_personnages(partie, plan, tuiles, camera, affichage);
        dessiner_combat(partie, camera, affichage);
        dessiner_meteo(affichage);
    }
    draw_texture_ex(vignette, 0.0, 0.0, WHITE, taille(screen_width(), screen_height()));
    dessiner_blessure(affichage);
    dessiner_infos(partie, tuiles, affichage);
    dessiner_bandeau_biome(affichage);
}

/// Enregistre la progression ; en cas d'échec, le joueur est prévenu dans la boîte de dialogue.
fn enregistrer(partie: &mut Partie, affichage: &mut Affichage) {
    if let Err(erreur) = sauvegarde::enregistrer(partie) {
        affichage.afficher_message(&erreur);
    }
}

/// Lit le clavier.
fn lire_action(affichage: &mut Affichage, partie: &Partie) -> Option<Action> {
    if affichage.panneau == Panneau::Mort {
        let clic = is_mouse_button_pressed(MouseButton::Left) && pause::survole_reapparaitre();
        let entree = is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) || is_key_pressed(KeyCode::Space);
        if clic || entree {
            affichage.attendre_relache = clic;
            return Some(Action::Reapparaitre);
        }
        return None;
    }
    if affichage.panneau != Panneau::Aucun {
        if is_key_pressed(KeyCode::Escape) {
            affichage.panneau = Panneau::Aucun;
        }
        if affichage.panneau == Panneau::Inventaire && is_mouse_button_pressed(MouseButton::Left) {
            return inventaire::action_sous_la_souris(partie);
        }
        if affichage.panneau == Panneau::Competences && is_mouse_button_pressed(MouseButton::Left) {
            return competences::action_sous_la_souris();
        }
        return None;
    }
    let (_, molette) = mouse_wheel();
    if molette > 0.0 {
        return Some(Action::ChangerElement(-1));
    }
    if molette < 0.0 {
        return Some(Action::ChangerElement(1));
    }
    if is_key_pressed(KeyCode::Escape) {
        affichage.panneau = Panneau::Pause;
        return None;
    }
    let gauche = is_mouse_button_down(MouseButton::Left);
    let droit = is_mouse_button_down(MouseButton::Right);
    affichage.attendre_relache = affichage.attendre_relache && (gauche || droit);
    if (gauche || droit) && !affichage.attendre_relache && !affichage.attend_l_hote && partie.recharge_heros <= 0.0 {
        let visee = visee_souris(partie, affichage);
        let angle = angle_vers_souris(partie, affichage);
        affichage.regard = regard_selon(angle);
        if gauche {
            affichage.angle_coup = angle;
            affichage.age_coup = 0.0;
            return Some(Action::Frapper(visee));
        }
        return Some(Action::LancerSort(visee));
    }
    if affichage.attente > 0.0 || affichage.attend_l_hote || !affichage.arrive(partie) {
        return None;
    }
    let (action, regard) = if is_key_down(KeyCode::Z) || is_key_down(KeyCode::Up) {
        (Action::Bouger(Direction::Haut), Regard::Haut)
    } else if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
        (Action::Bouger(Direction::Bas), Regard::Bas)
    } else if is_key_down(KeyCode::Q) || is_key_down(KeyCode::Left) {
        (Action::Bouger(Direction::Gauche), Regard::Gauche)
    } else if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
        (Action::Bouger(Direction::Droite), Regard::Droite)
    } else if is_key_pressed(KeyCode::F) {
        (Action::Interagir, affichage.regard)
    } else {
        return None;
    };
    affichage.regard = regard;
    affichage.attente = 0.06;
    Some(action)
}
