//! Version graphique du jeu, avec macroquad, en pixel art vu de dessus.
//!
//! C'est le seul fichier qui parle en pixels : la logique ne connaît que des cases.
//! Tout ce qui est "joli" (marche fluide, animations, météo, boîte de dialogue)
//! vit ici, dans la structure `Affichage`, sans jamais toucher aux règles du jeu.

use macroquad::color::{Color, BLACK, WHITE};
use macroquad::input::{is_key_down, is_key_pressed, is_mouse_button_down, is_mouse_button_pressed, is_quit_requested, mouse_position, mouse_wheel, prevent_quit, KeyCode, MouseButton};
use macroquad::math::{vec2, Rect};
use macroquad::rand::gen_range;
use macroquad::shapes::{draw_circle, draw_circle_lines, draw_ellipse, draw_ellipse_lines, draw_line, draw_rectangle, draw_rectangle_lines, draw_triangle};
use macroquad::text::{draw_text, measure_text};
use macroquad::texture::{draw_texture_ex, DrawTextureParams, FilterMode, Image, Texture2D};
use macroquad::time::get_frame_time;
use macroquad::window::{clear_background, next_frame, screen_height, screen_width, Conf};

use super::pixels::{self, bruit, rgb, Bords, Perso, Tuiles, MAISON_AU_DESSUS, PIX};
use crate::fonctionnement::messages::{texte_evenement, texte_position};
use crate::arsenal::competences::Competences;
use crate::arsenal::elements::{nom_element, Element};
use crate::arsenal::objets::Arme;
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
use crate::personnages::heros::Monture;
use crate::personnages::monstre::{Monstre, TypeMonstre};
use crate::personnages::pnj::{Pnj, SituationMatteo, SITUATIONS_MATTEO};
use crate::reseau::nouvelles::Nouvelle;
use crate::reseau::session::{Hote, Invite};

/// L'écran titre et le choix du héros (fichier `graphique/menu.rs`).
mod menu;
/// L'écran d'inventaire, touche E (fichier `graphique/inventaire.rs`).
mod inventaire;
/// Le menu des compétences, touche C (fichier `graphique/competences.rs`).
mod competences;
/// Le menu Échap et l'écran de mort (fichier `graphique/pause.rs`).
mod pause;
/// Les écrans pour créer ou rejoindre un jeu (fichier `graphique/multijoueur.rs`).
mod multijoueur;

/// Chaque pixel du pixel art devient un carré de 3 x 3 pixels à l'écran.
const ECHELLE: f32 = 3.0;
/// Côté d'une case à l'écran, en pixels (16 x 3 = 48).
const TAILLE_CASE: f32 = PIX as f32 * ECHELLE;
/// Nombre de cases visibles (impair, pour que le héros soit bien au centre).
const VUE_LARGEUR: i32 = 21;
const VUE_HAUTEUR: i32 = 15;
/// Durée d'un pas, en secondes (plus petit = plus rapide).
const DUREE_PAS: f32 = 0.16;

/// Temps entre deux tours des mobs (chacun a alors une chance de faire un pas), en secondes.
const PERIODE_MOBS: f32 = 0.45;
/// Durée de la glissade d'un mob d'une case à la suivante.
const DUREE_PAS_MOB: f32 = 0.35;
/// Durée d'un pas de Matteo quand il est poursuivi (il court plus vite que le héros).
const DUREE_PAS_MATTEO: f32 = 0.14;
/// Durée de l'animation d'un coup d'arme, en secondes.
const DUREE_COUP: f32 = 0.22;
/// Durée de vie d'un chiffre de dégâts qui monte au-dessus d'une case.
const DUREE_CHIFFRE: f32 = 0.9;
/// Durée du flash rouge quand le héros est blessé.
const DUREE_BLESSURE: f32 = 0.3;
/// Temps pendant lequel le choix d'élément reste affiché après un coup de molette.
const DUREE_CHOIX_ELEMENT: f32 = 1.6;
/// Durée de l'animation d'un coup d'ennemi au contact, en secondes.
const DUREE_COUP_ENNEMI: f32 = 0.32;
/// Durée de l'animation de montée de niveau, en secondes.
const DUREE_NIVEAU: f32 = 2.8;

/// Numéro d'un héros dans la planche de sprites (Matteo, le 4e, est un PNJ).
fn numero_planche(personnage: Personnage) -> usize {
    match personnage {
        Personnage::Dimitri => 0,
        Personnage::Hugo => 1,
        Personnage::Martin => 2,
    }
}

/// Où se trouve le héros, pour l'ambiance : un biome, ou la cour pavée de la citadelle
/// (la dalle n'a pas de biome).
#[derive(Clone, Copy, PartialEq)]
enum Ambiance {
    Nature(Biome),
    Citadelle,
    ChezDimitri,
    /// Dans une tour de boss (0 forêt, 1 montagne, 2 mer).
    Tour(usize),
    /// Dans l'arène finale de l'ESEO.
    Arene,
}

impl Ambiance {
    fn nom(&self) -> &'static str {
        match self {
            Ambiance::Nature(biome) => biome.nom(),
            Ambiance::Citadelle => "Citadelle de l'ESEO",
            Ambiance::ChezDimitri => "Chez Dimitri",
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

// ================================================================== état de l'affichage

/// Vers où regarde le héros (sert seulement à choisir son image).
#[derive(Clone, Copy, PartialEq)]
enum Regard {
    Bas,
    Haut,
    Gauche,
    Droite,
}

/// Le panneau ouvert par-dessus le jeu (le héros ne bouge pas pendant ce temps).
#[derive(Clone, Copy, PartialEq)]
enum Panneau {
    Aucun,
    Carte,
    Inventaire,
    Competences,
    /// Le menu Échap : reprendre, sauvegarder ou quitter.
    Pause,
    /// Le héros est mort : la partie attend qu'on valide pour réapparaître.
    Mort,
}

/// Une particule de météo (flocon, grain de sable, luciole), en pixels d'écran.
struct Particule {
    x: f32,
    y: f32,
    vitesse: f32,
    phase: f32,
}

/// Un chiffre de dégâts qui monte au-dessus d'une case, puis s'efface.
/// Un coup d'ennemi au contact, en train d'être animé.
struct CoupEnnemi {
    /// La case de l'attaquant.
    de: Position,
    /// La case visée (le héros a pu l'esquiver).
    sur: Position,
    coup: Coup,
    age: f32,
}

struct Chiffre {
    /// Case où il est apparu.
    position: Position,
    texte: String,
    couleur: Color,
    age: f32,
}

/// Le compagnon affiché : il glisse vers sa vraie case, comme le héros.
struct CompagnonAffiche {
    x: f32,
    y: f32,
    regard: Regard,
    marche: f32,
}

/// Tout ce que l'affichage retient d'une image à l'autre.
struct Affichage {
    /// Position affichée du héros, en cases : elle glisse vers la vraie position.
    x: f32,
    y: f32,
    regard: Regard,
    /// Temps passé à marcher sans s'arrêter (pour animer les jambes).
    marche: f32,
    /// Petite pause entre deux actions, pour ne pas tout faire dans la même image.
    attente: f32,
    message: String,
    /// Nombre de lettres déjà écrites dans la boîte de dialogue (effet machine à écrire).
    lettres: f32,
    age_message: f32,
    lieu: Option<Ambiance>,
    age_biome: f32,
    particules: Vec<Particule>,
    panneau: Panneau,
    temps: f32,
    /// Où en est le pas de Matteo poursuivi, de 0 (case d'avant) à 1 (case d'arrivée).
    pas_matteo: f32,
    /// Positions des monstres et des animaux avant leur dernier tour, pour les faire glisser.
    anciens_monstres: Vec<Position>,
    anciens_animaux: Vec<Position>,
    /// Temps écoulé depuis le dernier tour des mobs.
    depuis_mobs: f32,
    /// Le dernier coup d'arme : son angle à l'écran (en radians) et son âge.
    angle_coup: f32,
    age_coup: f32,
    /// Les chiffres de dégâts en train de monter.
    chiffres: Vec<Chiffre>,
    /// Les coups des ennemis au contact, en train d'être animés.
    coups_ennemis: Vec<CoupEnnemi>,
    /// Temps depuis la dernière blessure du héros (pour le flash rouge).
    age_blessure: f32,
    /// Temps depuis le dernier changement d'élément (molette).
    age_choix_element: f32,
    /// Temps depuis la dernière montée de niveau (pour l'animation).
    age_niveau: f32,
    /// L'écran en noir et blanc, capturé à la mort du héros (`None` sinon).
    ecran_gris: Option<Texture2D>,
    /// Un clic vient de fermer une fenêtre : pas d'attaque avant de relâcher la souris.
    attendre_relache: bool,
    /// L'autre joueur, en multijoueur.
    compagnon: Option<CompagnonAffiche>,
    /// Chez l'invité : l'hôte n'a pas encore répondu à la dernière action.
    attend_l_hote: bool,
}

impl Affichage {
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
    /// (Rien ne s'ouvre par-dessus le menu Échap ni l'écran de mort.)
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
            // l'écran gris sera capturé à la fin de cette image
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
        if let Evenement::Vaincu(_, _, niveaux) = evenement {
            // un mob a quitté sa liste : les anciennes positions ne correspondent plus
            self.anciens_monstres.clear();
            self.anciens_animaux.clear();
            if *niveaux > 0 {
                self.age_niveau = 0.0;
            }
        }
        let texte = texte_evenement(evenement, partie);
        // On ne rouvre la boîte que pour un texte nouveau (ou ancien et refermé).
        if !texte.is_empty() && (texte != self.message || self.age_message > 4.0) {
            self.afficher_message(&texte);
        }
    }

    fn ajouter_chiffre(&mut self, position: Position, texte: String, couleur: Color) {
        self.chiffres.push(Chiffre { position, texte, couleur, age: 0.0 });
    }

    fn afficher_message(&mut self, texte: &str) {
        self.message = String::from(texte);
        self.lettres = 0.0;
        self.age_message = 0.0;
    }

    /// Le héros affiché est-il arrivé sur sa case ? (On attend avant le pas suivant.)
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

        // Le héros glisse vers sa vraie case (plus vite à cheval).
        let cible = partie.heros.position;
        if glisser(&mut self.x, &mut self.y, cible, partie.heros.monture.is_some(), dt) {
            self.marche += dt;
        } else {
            self.marche = 0.0;
        }
        self.avancer_compagnon(partie, dt);

        // Nouveau lieu : on affichera son nom en grand au milieu de l'écran.
        let lieu = if let Lieu::Tour(numero) = partie.lieu() {
            Some(Ambiance::Tour(numero))
        } else if partie.lieu() == Lieu::Arene {
            Some(Ambiance::Arene)
        } else if partie.carte.est_interieur(cible) {
            Some(Ambiance::ChezDimitri)
        } else {
            match partie.carte.case(cible) {
                Some(Case::Dalle) => Some(Ambiance::Citadelle),
                Some(case) => match case.biome() {
                    Some(biome) => Some(Ambiance::Nature(biome)),
                    None => self.lieu,
                },
                None => self.lieu,
            }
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
                Some(Ambiance::Nature(Biome::Foret)) | Some(Ambiance::Nature(Biome::Mer)) | Some(Ambiance::ChezDimitri) | Some(Ambiance::Tour(_)) | None => {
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

/// Fait glisser un personnage affiché vers sa vraie case. Renvoie `true` s'il marche encore.
fn glisser(x: &mut f32, y: &mut f32, cible: Position, a_une_monture: bool, dt: f32) -> bool {
    let dx = cible.x as f32 - *x;
    let dy = cible.y as f32 - *y;
    let distance = (dx * dx + dy * dy).sqrt();
    let vitesse = if a_une_monture { 1.7 } else { 1.0 } / DUREE_PAS;
    if distance > 3.0 {
        *x = cible.x as f32; // téléportation : pas de glissade
        *y = cible.y as f32;
    } else if distance > 0.0 {
        let pas = (vitesse * dt).min(distance);
        *x += dx / distance * pas;
        *y += dy / distance * pas;
        return true;
    }
    false
}

// ================================================================== la boucle de jeu

/// Qui fait tourner le jeu : moi seul, moi pour deux, ou l'autre joueur.
enum Role {
    Solo,
    Hote(Hote),
    Invite(Invite),
}

/// Comment une partie se termine.
enum Fin {
    /// Retour à l'écran titre, avec un message (vide s'il n'y a rien à dire).
    Menu(String),
    /// Le joueur a fermé la fenêtre.
    Fermer,
}

/// Lance le jeu dans la fenêtre : le menu, puis la partie du héros choisi,
/// puis de nouveau le menu, jusqu'à ce que le joueur quitte.
pub async fn jouer() {
    // On garde la main quand le joueur ferme la fenêtre, pour enregistrer sa progression.
    prevent_quit();
    let tuiles = pixels::creer();
    // La carte est la même pour toutes les parties : son plan et sa minicarte sont calculés une fois.
    let vitrine = Partie::new(Personnage::Martin);
    // un plan par lieu : le monde, la salle des tours de boss (la même pour les trois), l'arène finale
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
        // à deux, on passe par un écran d'attente ; il peut être annulé (retour au menu)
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
///
/// À chaque image : on lit le clavier, on applique l'action, on fait avancer
/// les animations, puis on redessine tout. La progression est enregistrée à la fin.
///
/// À deux, l'hôte fait tourner le jeu pour les deux joueurs et envoie l'état à l'invité ;
/// l'invité envoie ses actions et dessine ce qu'il reçoit.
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
        // ce que l'autre joueur a envoyé depuis la dernière image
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
        // à deux, le jeu ne s'arrête pas quand l'un des joueurs ouvre un panneau
        let en_marche = je_fais_tourner_le_jeu && (affichage.panneau == Panneau::Aucun || partie.compagnon.is_some());
        // Matteo surgit près du héros à chaque changement de biome, et sinon toutes les minutes
        // (pas pendant qu'on lit la carte ou le sac).
        depuis_matteo += dt;
        let biome = partie.biome_du_heros();
        let change_de_biome = match (dernier_biome, biome) {
            (Some(avant), Some(maintenant)) => avant != maintenant,
            _ => false,
        };
        if biome.is_some() {
            dernier_biome = biome;
        }
        let c_est_l_heure = depuis_matteo > PERIODE_MATTEO || (change_de_biome && depuis_matteo > ATTENTE_MIN_MATTEO);
        if c_est_l_heure && en_marche && affichage.panneau == Panneau::Aucun {
            depuis_matteo = 0.0;
            if let Some(evenement) = partie.faire_apparaitre_matteo() {
                affichage.afficher_message(&texte_evenement(&evenement, &partie));
                affichage.pas_matteo = 0.0;
            }
        }
        // Les monstres et les animaux se promènent (pas pendant qu'on lit la carte ou le sac).
        if en_marche {
            affichage.depuis_mobs += dt;
            if affichage.depuis_mobs > PERIODE_MOBS {
                affichage.depuis_mobs = 0.0;
                affichage.anciens_monstres = partie.monstres.iter().map(|m| m.position).collect();
                affichage.anciens_animaux = partie.animaux.iter().map(|a| a.position).collect();
                deplacer_mobs(&mut partie);
            }
            // le combat avance : sorts en vol, attaques des ennemis, régénération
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
            // à la mort, on sauvegarde tout de suite : le sac est gardé
            if mort {
                enregistrer(&mut partie, &mut affichage);
            }
        }
        // Matteo poursuivi avance d'une case à chaque fin de pas.
        if je_fais_tourner_le_jeu && partie.poursuite().is_some() {
            affichage.pas_matteo += dt / DUREE_PAS_MATTEO;
            while affichage.pas_matteo >= 1.0 {
                affichage.pas_matteo -= 1.0;
                partie.avancer_poursuite();
            }
        }

        // le menu Échap : reprendre, sauvegarder, ou revenir à l'écran titre (en sauvegardant)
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
                            // en cas d'échec, la coupure sera vue à la prochaine lecture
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
                // l'invité ne joue pas lui-même : il demande à l'hôte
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
        // la carte du monde ne s'ouvre que dans le monde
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

        // mort : on dessine le monde une dernière fois, puis on garde sa copie en gris
        if affichage.ecran_gris.is_none() {
            dessiner_monde(&partie, plans, tuiles, vignette, &affichage);
        }
        if affichage.panneau == Panneau::Mort && affichage.ecran_gris.is_none() {
            affichage.ecran_gris = Some(pause::capturer_en_gris());
        }
        match affichage.panneau {
            Panneau::Carte => dessiner_minicarte(minicarte, &partie, tuiles, &affichage),
            Panneau::Inventaire => {
                // le résultat du dernier clic, s'il est récent
                let message = if affichage.age_message < 4.0 { affichage.message.as_str() } else { "" };
                inventaire::dessiner(&partie, tuiles, message);
            }
            Panneau::Competences => {
                let message = if affichage.age_message < 4.0 { affichage.message.as_str() } else { "" };
                competences::dessiner(&partie, message);
            }
            Panneau::Pause => {
                let message = if affichage.age_message < 4.0 { affichage.message.as_str() } else { "" };
                pause::dessiner_pause(message);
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
    let lieu = partie.lieu();
    let pas_matteo = partie.poursuite().map(|p| p.pas());
    let mut nouvelles = Vec::new();
    invite.recevoir(partie, &mut nouvelles)?;

    // quelqu'un a bougé : il glissera de son ancienne case à la nouvelle
    let a_bouge = !partie.monstres.iter().map(|m| m.position).eq(monstres.iter().copied())
        || !partie.animaux.iter().map(|a| a.position).eq(animaux.iter().copied());
    if a_bouge {
        // une liste qui a changé de taille ne se compare plus case à case : pas de glissade
        let memes = lieu == partie.lieu();
        affichage.anciens_monstres = if memes && monstres.len() == partie.monstres.len() { monstres } else { Vec::new() };
        affichage.anciens_animaux = if memes && animaux.len() == partie.animaux.len() { animaux } else { Vec::new() };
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
                // à la mort, on sauvegarde tout de suite, comme en solo
                if let Evenement::HerosMort = evenement {
                    enregistrer(partie, affichage);
                }
            }
        }
    }
    affichage.attend_l_hote = invite.attend_une_reponse();
    Ok(())
}

/// Dessine le lieu du héros (le monde, une tour ou chez Dimitri), puis les infos par-dessus.
fn dessiner_monde(partie: &Partie, plans: &Plans, tuiles: &Tuiles, vignette: &Texture2D, affichage: &Affichage) {
    let carte = partie.carte_actuelle();
    if partie.lieu() == Lieu::Monde && carte.est_interieur(partie.heros.position) {
        // chez Dimitri : la pièce seule, au milieu du noir, sans météo
        let camera = camera_interieur(carte);
        dessiner_interieur(partie, tuiles, camera, affichage);
        dessiner_combat(partie, camera, affichage);
    } else {
        let plan = match partie.lieu() {
            Lieu::Monde => {
                clear_background(rgb(48, 104, 200));
                &plans.monde
            }
            Lieu::Tour(_) => {
                clear_background(rgb(20, 16, 26)); // autour de la salle, le noir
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

/// Lit le clavier. Les déplacements se répètent tant que la touche est enfoncée,
/// mais seulement quand le héros a fini son pas précédent.
fn lire_action(affichage: &mut Affichage, partie: &Partie) -> Option<Action> {
    // Mort : seul le bouton « Réapparaître » (ou Entrée) fait repartir la partie.
    if affichage.panneau == Panneau::Mort {
        let clic = is_mouse_button_pressed(MouseButton::Left) && pause::survole_reapparaitre();
        let entree = is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) || is_key_pressed(KeyCode::Space);
        if clic || entree {
            affichage.attendre_relache = clic;
            return Some(Action::Reapparaitre);
        }
        return None;
    }
    // Menu Échap, carte, inventaire ou compétences ouverts : le héros attend, et Échap referme le panneau.
    // Dans l'inventaire, un clic équipe, range ou fait boire ; dans les compétences, il améliore.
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
    // La molette fait défiler l'élément des sortilèges.
    let (_, molette) = mouse_wheel();
    if molette > 0.0 {
        return Some(Action::ChangerElement(-1));
    }
    if molette < 0.0 {
        return Some(Action::ChangerElement(1));
    }
    // Échap ouvre le menu (reprendre, sauvegarder, quitter) : le jeu se met en pause.
    if is_key_pressed(KeyCode::Escape) {
        affichage.panneau = Panneau::Pause;
        return None;
    }
    // La souris attaque dès que le héros a rechargé (même en marchant).
    let gauche = is_mouse_button_down(MouseButton::Left);
    let droit = is_mouse_button_down(MouseButton::Right);
    // juste après un clic sur un bouton, on attend que la souris soit relâchée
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

// ================================================================== caméra

/// Coin haut gauche de la vue, en cases (avec des virgules : la caméra glisse).
fn camera(affichage: &Affichage, carte: &Carte) -> (f32, f32) {
    let x = cadrer(affichage.x, VUE_LARGEUR, carte.largeur(), 0.0);
    // une petite carte est un peu remontée, pour laisser la place à la boîte de dialogue
    let y = cadrer(affichage.y, VUE_HAUTEUR, carte.hauteur(), 1.0);
    // On s'aligne sur la grille des gros pixels, pour que l'image reste nette.
    let grain = 1.0 / PIX as f32;
    ((x / grain).round() * grain, (y / grain).round() * grain)
}

/// Début de la vue sur un axe : centrée sur le héros sans sortir de la carte,
/// ou, si la carte est plus petite que l'écran, la carte au milieu (décalée de `remonter`).
fn cadrer(heros: f32, vue: i32, taille_carte: usize, remonter: f32) -> f32 {
    let marge = taille_carte as f32 - vue as f32;
    if marge < 0.0 {
        marge / 2.0 + remonter
    } else {
        (heros + 0.5 - vue as f32 / 2.0).clamp(0.0, marge)
    }
}

/// Chez Dimitri, la caméra ne bouge pas : la pièce est au milieu de l'écran
/// (un peu remontée, pour laisser la place à la boîte de dialogue).
fn camera_interieur(carte: &Carte) -> (f32, f32) {
    let (coin, largeur, hauteur) = carte.piece_interieure();
    let x = coin.x as f32 + largeur as f32 / 2.0 - VUE_LARGEUR as f32 / 2.0;
    let y = coin.y as f32 + hauteur as f32 / 2.0 - VUE_HAUTEUR as f32 / 2.0 + 1.0;
    (x, y)
}

/// La caméra du lieu où est le héros (fixe chez Dimitri, qui suit le héros ailleurs).
fn camera_du_lieu(partie: &Partie, affichage: &Affichage) -> (f32, f32) {
    let carte = partie.carte_actuelle();
    if partie.lieu() == Lieu::Monde && carte.est_interieur(partie.heros.position) {
        camera_interieur(carte)
    } else {
        camera(affichage, carte)
    }
}

/// Le point visé par la souris, traduit en cases pour la logique du combat.
fn visee_souris(partie: &Partie, affichage: &Affichage) -> Visee {
    let (mx, my) = mouse_position();
    let camera = camera_du_lieu(partie, affichage);
    Visee { x: camera.0 + mx / TAILLE_CASE, y: camera.1 + my / TAILLE_CASE }
}

/// Le centre du corps du héros à l'écran, en pixels (un peu au-dessus de ses pieds).
fn centre_du_heros(partie: &Partie, affichage: &Affichage) -> (f32, f32) {
    let (px, py) = a_l_ecran(affichage.x, affichage.y, camera_du_lieu(partie, affichage));
    (px + TAILLE_CASE / 2.0, py + TAILLE_CASE / 2.0 - 3.0 * ECHELLE)
}

/// Angle (en radians) du héros vers la souris, à l'écran.
fn angle_vers_souris(partie: &Partie, affichage: &Affichage) -> f32 {
    let (mx, my) = mouse_position();
    let (cx, cy) = centre_du_heros(partie, affichage);
    (my - cy).atan2(mx - cx)
}

/// Le côté vers lequel le héros se tourne pour viser dans cette direction.
fn regard_selon(angle: f32) -> Regard {
    let (dx, dy) = (angle.cos(), angle.sin());
    if dx.abs() > dy.abs() {
        if dx > 0.0 { Regard::Droite } else { Regard::Gauche }
    } else if dy > 0.0 {
        Regard::Bas
    } else {
        Regard::Haut
    }
}

/// Position à l'écran (en pixels) du coin haut gauche d'une case.
fn a_l_ecran(x: f32, y: f32, camera: (f32, f32)) -> (f32, f32) {
    ((x - camera.0) * TAILLE_CASE, (y - camera.1) * TAILLE_CASE)
}

/// Paramètres pour dessiner une texture à une taille donnée.
fn taille(largeur: f32, hauteur: f32) -> DrawTextureParams {
    DrawTextureParams { dest_size: Some(vec2(largeur, hauteur)), ..Default::default() }
}

/// Dessine une image de pixel art, posée sur le bas de sa case (elle peut dépasser vers le haut).
fn poser(texture: &Texture2D, px: f32, py: f32, decalage_y: f32, retourner: bool) {
    poser_echelle(texture, px, py, decalage_y, retourner, 1.0);
}

/// Comme `poser`, mais agrandi d'un facteur (pour les géants).
fn poser_echelle(texture: &Texture2D, px: f32, py: f32, decalage_y: f32, retourner: bool, facteur: f32) {
    let largeur = texture.width() * ECHELLE * facteur;
    let hauteur = texture.height() * ECHELLE * facteur;
    let params = DrawTextureParams { dest_size: Some(vec2(largeur, hauteur)), flip_x: retourner, ..Default::default() };
    draw_texture_ex(texture, px + (TAILLE_CASE - largeur) / 2.0, py + TAILLE_CASE - hauteur + decalage_y, WHITE, params);
}

/// Ombre douce au pied d'un personnage ou d'un arbre.
fn ombre(px: f32, py: f32, largeur: f32) {
    draw_ellipse(px + TAILLE_CASE / 2.0, py + TAILLE_CASE - 5.0, largeur, 7.0, 0.0, Color::new(0.0, 0.0, 0.0, 0.22));
}

// ================================================================== le plan (calculé une fois au lancement)

/// Ce que l'affichage a besoin de savoir sur la carte, calculé une seule fois :
/// les bâtiments (et leur style), la pente des toits, les rues, les tours, les lampadaires.
struct Plan {
    largeur: usize,
    hauteur: usize,
    /// numéro du bâtiment de chaque case (-1 si ce n'est pas un bâtiment)
    batiment: Vec<i32>,
    /// style de chaque bâtiment : 0 tuiles orange, 1 ardoise, 2 chalet, 3 ESEO
    styles: Vec<usize>,
    /// pente de chaque case de toit : 0 haut, 1 droite, 2 bas, 3 gauche
    pente: Vec<usize>,
    rue: Vec<bool>,
    tour: Vec<bool>,
    /// les cases extrêmes de l'arène (x_min, y_min, x_max, y_max), s'il y en a une
    arene: Option<(i32, i32, i32, i32)>,
    /// sur la case du bas à gauche de chaque maison : son numéro dans `carte.maisons` (-1 sinon) ;
    /// la maison est dessinée d'un bloc quand on arrive sur cette case
    ancre_maison: Vec<i32>,
    /// style de chaque maison : 0 tuiles orange, 1 ardoise, 2 chalet
    styles_maisons: Vec<usize>,
}

/// Les plans des deux sortes de lieux.
struct Plans {
    monde: Plan,
    tour: Plan,
    arene: Plan,
}

/// Numéro d'une case dans les tableaux d'un plan de cette taille (None hors de la carte).
fn indice_dans(largeur: usize, hauteur: usize, x: i32, y: i32) -> Option<usize> {
    if x < 0 || y < 0 || x >= largeur as i32 || y >= hauteur as i32 {
        None
    } else {
        Some(y as usize * largeur + x as usize)
    }
}

impl Plan {
    fn nouveau(carte: &Carte) -> Plan {
        let (l_carte, h_carte) = (carte.largeur(), carte.hauteur());
        let indice = move |x: i32, y: i32| indice_dans(l_carte, h_carte, x, y);
        let n = l_carte * h_carte;
        let case = |x: i32, y: i32| carte.case(Position { x, y });
        let est_bat = |x: i32, y: i32| matches!(case(x, y), Some(Case::Mur) | Some(Case::Porte));

        // 1. On numérote les bâtiments (cases de mur qui se touchent = un bâtiment).
        let mut batiment = vec![-1; n];
        let mut styles = Vec::new();
        for y0 in 0..h_carte as i32 {
            for x0 in 0..l_carte as i32 {
                let i0 = indice(x0, y0).unwrap();
                if !est_bat(x0, y0) || batiment[i0] >= 0 {
                    continue;
                }
                let id = styles.len() as i32;
                let mut a_visiter = vec![(x0, y0)];
                batiment[i0] = id;
                let mut pres_de_l_eseo = false;
                let mut pres_de_la_neige = false;
                while let Some((x, y)) = a_visiter.pop() {
                    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        let (vx, vy) = (x + dx, y + dy);
                        match case(vx, vy) {
                            Some(Case::Dalle) | Some(Case::Rempart) => pres_de_l_eseo = true,
                            Some(Case::Neige) | Some(Case::Sapin) | Some(Case::Rocher) => pres_de_la_neige = true,
                            _ => {}
                        }
                        if let Some(iv) = indice(vx, vy) {
                            if est_bat(vx, vy) && batiment[iv] < 0 {
                                batiment[iv] = id;
                                a_visiter.push((vx, vy));
                            }
                        }
                    }
                }
                let style = if pres_de_l_eseo {
                    3
                } else if pres_de_la_neige {
                    2
                } else if bruit(x0, y0, 17) < 0.55 {
                    0
                } else {
                    1
                };
                styles.push(style);
            }
        }

        // 1 bis. Les maisons toutes faites : un chalet près de la neige, sinon tuiles ou ardoise.
        let mut ancre_maison = vec![-1; n];
        let mut styles_maisons = Vec::new();
        for (numero, maison) in carte.maisons.iter().enumerate() {
            let (largeur, hauteur) = maison.modele.taille();
            let coin = maison.coin;
            if let Some(i) = indice(coin.x, coin.y + hauteur - 1) {
                ancre_maison[i] = numero as i32;
            }
            let mut pres_de_la_neige = false;
            for y in coin.y - 1..=coin.y + hauteur {
                for x in coin.x - 1..=coin.x + largeur {
                    pres_de_la_neige |= matches!(case(x, y), Some(Case::Neige) | Some(Case::Sapin) | Some(Case::Rocher));
                }
            }
            let style = if pres_de_la_neige {
                2
            } else if bruit(coin.x, coin.y, 17) < 0.55 {
                0
            } else {
                1
            };
            styles_maisons.push(style);
        }

        // 2. La pente de chaque case de toit : vers le bord le plus proche.
        let mut pente = vec![0; n];
        let toit = |x: i32, y: i32, id: i32| -> bool {
            match indice(x, y) {
                Some(i) => batiment[i] == id && est_bat(x, y + 1),
                None => false,
            }
        };
        for y in 0..h_carte as i32 {
            for x in 0..l_carte as i32 {
                let i = indice(x, y).unwrap();
                let id = batiment[i];
                if id < 0 || !toit(x, y, id) {
                    continue;
                }
                let mut d = [0; 4];
                for (k, (dx, dy)) in [(0, -1), (1, 0), (0, 1), (-1, 0)].iter().enumerate() {
                    let mut pas = 1;
                    while pas < 40 && toit(x + dx * pas, y + dy * pas, id) {
                        pas += 1;
                    }
                    d[k] = pas;
                }
                pente[i] = if d[0].min(d[2]) <= d[1].min(d[3]) {
                    if d[0] <= d[2] { 0 } else { 2 }
                } else if d[3] <= d[1] {
                    3
                } else {
                    1
                };
            }
        }

        // 3. Les rues goudronnées (voir `Carte::rues`) et les tours des remparts.
        let rue = carte.rues();
        let mut tour = vec![false; n];
        for y in 0..h_carte as i32 {
            for x in 0..l_carte as i32 {
                if case(x, y) != Some(Case::Rempart) {
                    continue;
                }
                let mut voisins = 0;
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        if case(x + dx, y + dy) == Some(Case::Rempart) {
                            voisins += 1;
                        }
                    }
                }
                tour[indice(x, y).unwrap()] = voisins >= 7;
            }
        }

        // 4. Le rectangle qui contient l'arène, pour la dessiner d'un seul bloc.
        let mut arene: Option<(i32, i32, i32, i32)> = None;
        for y in 0..h_carte as i32 {
            for x in 0..l_carte as i32 {
                if matches!(case(x, y), Some(Case::Arene) | Some(Case::MurArene)) {
                    arene = Some(match arene {
                        Some((x0, y0, x1, y1)) => (x0.min(x), y0.min(y), x1.max(x), y1.max(y)),
                        None => (x, y, x, y),
                    });
                }
            }
        }

        Plan { largeur: l_carte, hauteur: h_carte, batiment, styles, pente, rue, tour, arene, ancre_maison, styles_maisons }
    }

    /// Numéro d'une case dans les tableaux du plan (None hors de la carte).
    fn indice(&self, x: i32, y: i32) -> Option<usize> {
        indice_dans(self.largeur, self.hauteur, x, y)
    }

    /// Le numéro de la maison dont c'est la case du bas à gauche, s'il y en a une.
    fn maison_ancree(&self, x: i32, y: i32) -> Option<usize> {
        match self.indice(x, y) {
            Some(i) if self.ancre_maison[i] >= 0 => Some(self.ancre_maison[i] as usize),
            _ => None,
        }
    }

    fn est_rue(&self, x: i32, y: i32) -> bool {
        match self.indice(x, y) {
            Some(i) => self.rue[i],
            None => false,
        }
    }
}

// ================================================================== sols

/// Le sol d'une case, pour choisir sa texture et ses bords.
#[derive(Clone, Copy, PartialEq)]
enum Sol {
    Mer,
    EauDouce,
    Plage,
    Sable,
    Chemin,
    Rue,
    Dalle,
    Champ,
    Herbe,
    Neige,
    Glace,
}

/// Le sol sous une case, quand il est évident (None pour un mur, un rocher...).
fn sol_evident(case: Case) -> Option<Sol> {
    match case {
        Case::Herbe | Case::Arbre | Case::Lampadaire => Some(Sol::Herbe),
        Case::PorteArene | Case::Lave => Some(Sol::Dalle),
        Case::Chemin => Some(Sol::Chemin),
        Case::Champ => Some(Sol::Champ),
        Case::Riviere | Case::Pont | Case::Oasis => Some(Sol::EauDouce),
        Case::Sable | Case::Cactus | Case::Palmier | Case::Tente => Some(Sol::Sable),
        Case::Plage => Some(Sol::Plage),
        Case::Eau | Case::Ponton => Some(Sol::Mer),
        Case::Neige => Some(Sol::Neige),
        Case::LacGele => Some(Sol::Glace),
        Case::Dalle | Case::Arene | Case::MurArene => Some(Sol::Dalle),
        Case::Rocher
        | Case::Sapin
        | Case::Mur
        | Case::Porte
        | Case::Cloture
        | Case::Puits
        | Case::Ruine
        | Case::Phare
        | Case::Rempart
        | Case::Tour
        | Case::Maison => None,
        // l'intérieur de chez Dimitri a son propre dessin (`dessiner_interieur`)
        Case::Parquet | Case::MurInterieur | Case::Meuble | Case::Paillasson => None,
        // une tour de boss prend le sol de ses voisins ; sa salle est dallée
        Case::Donjon | Case::EntreeDonjon => None,
        Case::Tapis | Case::Trone | Case::Torche | Case::Sortie => Some(Sol::Dalle),
    }
}

/// Le sol sous la case (x, y). Pour un mur ou un rocher, on regarde les voisins.
fn sol_en(carte: &Carte, plan: &Plan, x: i32, y: i32) -> Sol {
    let case = match carte.case(Position { x, y }) {
        Some(case) => case,
        None => return Sol::Mer,
    };
    if let Some(sol) = sol_evident(case) {
        if sol == Sol::Chemin && plan.est_rue(x, y) {
            return Sol::Rue;
        }
        return sol;
    }
    let mut eau_vue = false;
    for rayon in 1..4 {
        for (dx, dy) in [(0, 1), (-1, 0), (1, 0), (0, -1)] {
            match carte.case(Position { x: x + dx * rayon, y: y + dy * rayon }).and_then(sol_evident) {
                Some(Sol::Mer) | Some(Sol::EauDouce) => eau_vue = true,
                Some(Sol::Chemin) => return Sol::Herbe,
                Some(sol) => return sol,
                None => {}
            }
        }
    }
    if eau_vue {
        Sol::Plage
    } else if case == Case::Rempart {
        Sol::Dalle // au milieu des remparts (ou dans le coin de la salle d'une tour)
    } else if matches!(case, Case::Rocher | Case::Sapin) {
        Sol::Neige // au milieu d'un massif de rochers ou de sapins : on est en montagne
    } else {
        Sol::Herbe
    }
}

/// Qui recouvre qui : un sol de rang plus haut déborde sur ses voisins.
fn rang(sol: Sol) -> i32 {
    match sol {
        Sol::Mer | Sol::EauDouce => 0,
        Sol::Plage | Sol::Sable | Sol::Glace => 1,
        Sol::Chemin | Sol::Rue | Sol::Dalle | Sol::Champ => 2,
        Sol::Herbe | Sol::Neige => 3,
    }
}

fn est_eau(sol: Sol) -> bool {
    sol == Sol::Mer || sol == Sol::EauDouce
}

fn texture_sol(tuiles: &Tuiles, sol: Sol, x: i32, y: i32, image: usize) -> &Texture2D {
    let variante = (bruit(x, y, 7) * 100.0) as usize;
    match sol {
        Sol::Mer => &tuiles.mer[(image + variante) % 4],
        Sol::EauDouce => &tuiles.eau_douce[(image + variante) % 4],
        Sol::Plage => &tuiles.plage[variante % 2],
        Sol::Sable => &tuiles.sable[variante % 2],
        Sol::Chemin => &tuiles.chemin[variante % 2],
        Sol::Rue => &tuiles.rue[variante % 2],
        Sol::Dalle => &tuiles.dalle[if variante.is_multiple_of(14) { 1 } else { 0 }],
        Sol::Champ => &tuiles.champ,
        Sol::Herbe => {
            // les fleurs (variante 2) sont plus rares que l'herbe simple
            let v = if variante.is_multiple_of(11) { 2 } else { [0, 1, 3][variante % 3] };
            &tuiles.herbe[v]
        }
        Sol::Neige => &tuiles.neige[variante % 2],
        Sol::Glace => &tuiles.glace,
    }
}

fn bords_de(tuiles: &Tuiles, sol: Sol) -> Option<&Bords> {
    match sol {
        Sol::Herbe => Some(&tuiles.bord_herbe),
        Sol::Chemin => Some(&tuiles.bord_chemin),
        Sol::Sable | Sol::Plage => Some(&tuiles.bord_sable),
        Sol::Neige => Some(&tuiles.bord_neige),
        Sol::Dalle => Some(&tuiles.bord_dalle),
        Sol::Mer | Sol::EauDouce | Sol::Rue | Sol::Champ | Sol::Glace => None,
    }
}

/// Premier passage : tous les sols, avec des bords doux entre deux sols différents
/// (l'herbe déborde sur les pavés et les chemins, l'écume borde l'eau).
fn dessiner_sols(carte: &Carte, plan: &Plan, tuiles: &Tuiles, camera: (f32, f32), temps: f32) {
    let x0 = camera.0.floor() as i32;
    let y0 = camera.1.floor() as i32;
    let image_eau = (temps * 3.0) as usize;
    let image_ecume = ((temps * 2.0) as usize) % 2;
    let cote_case = taille(TAILLE_CASE, TAILLE_CASE);

    for y in y0..y0 + VUE_HAUTEUR + 1 {
        for x in x0..x0 + VUE_LARGEUR + 1 {
            if carte.case(Position { x, y }).is_none() {
                continue; // hors de la carte (autour de la salle d'une tour) : rien
            }
            let (px, py) = a_l_ecran(x as f32, y as f32, camera);
            let sol = sol_en(carte, plan, x, y);
            draw_texture_ex(texture_sol(tuiles, sol, x, y, image_eau), px, py, WHITE, cote_case.clone());

            // haut, droite, bas, gauche : même ordre que les images de bords
            for (cote, (dx, dy)) in [(0, -1), (1, 0), (0, 1), (-1, 0)].iter().enumerate() {
                let voisin = sol_en(carte, plan, x + dx, y + dy);
                if rang(voisin) > rang(sol) {
                    if let Some(bords) = bords_de(tuiles, voisin) {
                        draw_texture_ex(&bords.cotes[cote], px, py, WHITE, cote_case.clone());
                    }
                }
                if est_eau(sol) && !est_eau(voisin) {
                    draw_texture_ex(&tuiles.ecume[image_ecume].cotes[cote], px, py, WHITE, cote_case.clone());
                }
            }

            match carte.case(Position { x, y }) {
                Some(Case::Pont) => draw_texture_ex(&tuiles.planches, px, py, WHITE, cote_case.clone()),
                Some(Case::Ponton) => draw_texture_ex(&tuiles.ponton, px, py, WHITE, cote_case.clone()),
                Some(Case::Tapis) => dessiner_tapis(carte, x, y, px, py),
                Some(Case::Sortie) => dessiner_sortie(px, py),
                Some(Case::Lave) => dessiner_lave(carte, x, y, px, py, temps),
                _ => {}
            }
        }
    }
}

// ================================================================== objets et personnages

/// Numéro d'un biome : 0 Forêt, 1 Désert, 2 Mer, 3 Montagne.
fn numero_biome(biome: &Biome) -> usize {
    match biome {
        Biome::Foret => 0,
        Biome::Desert => 1,
        Biome::Mer => 2,
        Biome::Montagne => 3,
    }
}

/// Le villageois qui correspond à un nom (toujours le même pour un même nom).
fn numero_villageois(nom: &str) -> usize {
    let mut somme = 0;
    for c in nom.chars() {
        somme += c as usize;
    }
    somme % 5
}

/// Retrouve la situation de Matteo à partir de son premier message.
fn situation_de_matteo(pnj: &Pnj) -> Option<SituationMatteo> {
    let premier = pnj.messages.first()?;
    SITUATIONS_MATTEO.into_iter().find(|situation| situation.messages().first() == Some(&premier.as_str()))
}

/// Un PNJ : un villageois selon son nom, ou Matteo dans sa situation loufoque.
fn dessiner_pnj(tuiles: &Tuiles, pnj: &Pnj, px: f32, py: f32, pas: usize, rebond: f32, temps: f32) {
    if pnj.nom != "Matteo" {
        ombre(px, py, 14.0);
        poser(&tuiles.villageois[numero_villageois(&pnj.nom)].images[0][pas], px, py, -2.0 + rebond.min(0.0), false);
        return;
    }
    let matteo = &tuiles.matteo;
    match situation_de_matteo(pnj) {
        Some(SituationMatteo::CoinceDansUnArbre) => {
            // coincé en haut d'un arbre, les jambes dans le feuillage
            ombre(px, py, 20.0);
            poser(&tuiles.arbre[0], px, py, 0.0, false);
            let params = DrawTextureParams {
                dest_size: Some(vec2(16.0 * ECHELLE, 15.0 * ECHELLE)),
                source: Some(Rect::new(0.0, 0.0, 16.0, 15.0)),
                ..Default::default()
            };
            draw_texture_ex(&matteo.images[0][0], px, py - 13.0 * ECHELLE, WHITE, params);
        }
        Some(SituationMatteo::VendeurDeCailloux) => {
            ombre(px, py, 14.0);
            poser(&matteo.images[0][pas], px, py, -9.0 * ECHELLE, false);
            poser(&tuiles.etal, px, py, -2.0, false);
        }
        Some(SituationMatteo::DuelAvecUnPingouin) => {
            // Matteo allongé dans la neige, le pingouin lui saute dessus encore et encore
            let cx = px + TAILLE_CASE / 2.0;
            let sol = py + TAILLE_CASE - 4.0 * ECHELLE;
            let bond = (temps * 1.3).fract(); // 0 : sur son ventre, 0.5 : en haut du saut
            let hauteur_saut = (bond * std::f32::consts::PI).sin() * 11.0 * ECHELLE;
            let ecrase = if bond < 0.12 { ECHELLE } else { 0.0 }; // il s'enfonce à l'atterrissage
            draw_ellipse(cx, sol + ECHELLE, 13.0 * ECHELLE, 3.5 * ECHELLE, 0.0, Color::new(0.35, 0.45, 0.6, 0.3));
            poser_allonge(&matteo.images[0][0], cx, sol - 3.0 * ECHELLE + ecrase);
            // ses pieds qui gigotent
            let gigote = if (temps * 8.0).sin() > 0.0 { ECHELLE } else { 0.0 };
            draw_rectangle(cx + 10.0 * ECHELLE, sol - 5.0 * ECHELLE - gigote, 2.0 * ECHELLE, 2.0 * ECHELLE, rgb(40, 30, 30));
            draw_rectangle(cx + 10.0 * ECHELLE, sol - 2.0 * ECHELLE + gigote, 2.0 * ECHELLE, 2.0 * ECHELLE, rgb(40, 30, 30));
            // le pingouin : son ombre rétrécit quand il monte
            let ombre_pingouin = 5.0 * ECHELLE * (1.0 - hauteur_saut / (16.0 * ECHELLE));
            draw_ellipse(cx + 2.0 * ECHELLE, sol - 3.0 * ECHELLE, ombre_pingouin, ombre_pingouin * 0.35, 0.0, Color::new(0.0, 0.0, 0.0, 0.25));
            let image = if bond < 0.12 || bond > 0.88 { 0 } else { 1 };
            poser(&tuiles.pingouin[image], px + 2.0 * ECHELLE, py, -9.0 * ECHELLE + ecrase - hauteur_saut, false);
            if bond < 0.2 {
                // paf ! un nuage de neige et des étoiles
                let r = (0.2 - bond) * 30.0 * ECHELLE;
                for k in 0..6 {
                    let angle = k as f32 * 1.05 + 0.3;
                    let (ex, ey) = (cx + 2.0 * ECHELLE + angle.cos() * r * 1.4, sol - 4.0 * ECHELLE + angle.sin() * r * 0.5);
                    draw_rectangle(ex, ey, 2.0 * ECHELLE, 2.0 * ECHELLE, Color::new(0.95, 0.98, 1.0, 0.9));
                }
            }
            // des étoiles tournent au-dessus de sa tête (il est sonné)
            for k in 0..3 {
                let angle = temps * 4.0 + k as f32 * 2.09;
                let (ex, ey) = (cx - 10.0 * ECHELLE + angle.cos() * 5.0 * ECHELLE, sol - 9.0 * ECHELLE + angle.sin() * 1.5 * ECHELLE);
                draw_rectangle(ex, ey, ECHELLE, ECHELLE, rgb(255, 230, 80));
                draw_rectangle(ex - ECHELLE, ey + ECHELLE, 3.0 * ECHELLE, ECHELLE, rgb(255, 230, 80));
                draw_rectangle(ex, ey + 2.0 * ECHELLE, ECHELLE, ECHELLE, rgb(255, 230, 80));
            }
        }
        Some(SituationMatteo::PerduDansLeDesert) => {
            // en vacances avec Kevin le zombie : serviette, parasol, casquettes et lunettes
            let gauche = px - 9.0 * ECHELLE;
            let haut_serviette = py + 4.0 * ECHELLE;
            // le parasol planté à gauche, son ombre sur la serviette
            draw_texture_ex(&tuiles.parasol, gauche - 16.0 * ECHELLE, haut_serviette - 26.0 * ECHELLE, WHITE, taille(28.0 * ECHELLE, 30.0 * ECHELLE));
            draw_texture_ex(&tuiles.serviette, gauche, haut_serviette, WHITE, taille(34.0 * ECHELLE, 16.0 * ECHELLE));
            draw_ellipse(gauche + 6.0 * ECHELLE, haut_serviette + 8.0 * ECHELLE, 14.0 * ECHELLE, 6.0 * ECHELLE, 0.0, Color::new(0.0, 0.0, 0.0, 0.12));
            // assis au milieu de la serviette : on ne montre pas leurs jambes
            let matteo_x = gauche + 1.0 * ECHELLE;
            let zombie_x = gauche + 17.0 * ECHELLE;
            let assis = haut_serviette + 9.0 * ECHELLE;
            // Kevin se balance un peu en rythme
            let balance = if ((temps * 2.0) as usize).is_multiple_of(2) { 0.0 } else { -ECHELLE };
            poser_assis(&tuiles.zombie.images[0][0], zombie_x, assis + balance, 18.0);
            poser_assis(&tuiles.vacances_zombie, zombie_x, assis + balance, 18.0);
            poser_assis(&matteo.images[0][0], matteo_x, assis, 18.0);
            poser_assis(&tuiles.vacances_matteo, matteo_x, assis, 18.0);
        }
        Some(SituationMatteo::SurUneBaleine) => {
            // Matteo dans l'eau, face à Gérard la baleine qui ouvre la bouche : il panique
            let houle = ((temps * 2.0).sin() * 1.5).round() * ECHELLE;
            let souffle = ((temps * 1.2) as usize) % 2;
            poser_dans_l_eau(&tuiles.baleine[souffle], px + 13.0 * ECHELLE, py - 6.0 * ECHELLE, houle * 0.5, 6.0, 1.6, false);
            // Matteo s'agite : il tremble et ses bras battent l'air
            let tremble = if (temps * 24.0).sin() > 0.0 { ECHELLE } else { 0.0 };
            let ligne_d_eau = py + TAILLE_CASE - 10.0 + houle;
            let haut = ligne_d_eau - 14.0 * ECHELLE;
            poser_dans_l_eau(&matteo.images[0][0], px + tremble, py, houle, 8.0, 1.0, false);
            // les bras levés de chaque côté de la tête, qui battent l'air
            let bras = if (temps * 10.0).sin() > 0.0 { 2.0 * ECHELLE } else { 0.0 };
            let manche = rgb(40, 70, 140);
            let main = rgb(248, 200, 160);
            let contour = rgb(20, 16, 24);
            for (x, decale) in [(px + tremble - 3.0 * ECHELLE, bras), (px + tremble + 15.0 * ECHELLE, 2.0 * ECHELLE - bras)] {
                let y = haut - 2.0 * ECHELLE + decale;
                draw_rectangle(x - ECHELLE, y - ECHELLE, 4.0 * ECHELLE, 12.0 * ECHELLE, contour);
                draw_rectangle(x, y + 2.0 * ECHELLE, 2.0 * ECHELLE, 9.0 * ECHELLE, manche);
                draw_rectangle(x, y, 2.0 * ECHELLE, 2.0 * ECHELLE, main);
            }
            // éclaboussures et gouttes de sueur
            for k in 0..4 {
                let t = (temps * 2.5 + k as f32 * 0.25).fract();
                let cote = if k % 2 == 0 { -1.0 } else { 1.0 };
                let gx = px + TAILLE_CASE / 2.0 + cote * (6.0 + t * 8.0) * ECHELLE;
                let gy = ligne_d_eau - (t * (1.0 - t) * 4.0) * 10.0 * ECHELLE;
                draw_rectangle(gx, gy, ECHELLE, ECHELLE, Color::new(0.9, 0.96, 1.0, 1.0 - t));
            }
            let chute = (temps * 2.0).fract() * 4.0 * ECHELLE;
            draw_rectangle(px + 14.0 * ECHELLE, haut + chute, ECHELLE, 2.0 * ECHELLE, Color::new(0.6, 0.85, 1.0, 0.9));
            point_d_exclamation(px + TAILLE_CASE / 2.0, haut - 8.0 * ECHELLE, temps);
        }
        Some(SituationMatteo::PoursuiviParUnAnimal) | None => {
            ombre(px, py, 14.0);
            poser(&matteo.images[0][pas], px, py, -2.0 + rebond.min(0.0), false);
        }
    }
}

/// Un « !! » rouge qui sautille au-dessus d'un personnage qui panique.
fn point_d_exclamation(cx: f32, y: f32, temps: f32) {
    let saut = if (temps * 6.0).sin() > 0.0 { -ECHELLE } else { 0.0 };
    for decalage in [-2.0, 2.0] {
        let x = cx + decalage * ECHELLE - ECHELLE / 2.0;
        draw_rectangle(x - ECHELLE, y + saut - ECHELLE, 3.0 * ECHELLE, 7.0 * ECHELLE, rgb(40, 20, 20));
        draw_rectangle(x, y + saut, ECHELLE, 4.0 * ECHELLE, rgb(250, 70, 60));
        draw_rectangle(x, y + saut + 5.0 * ECHELLE, ECHELLE, ECHELLE, rgb(250, 70, 60));
    }
}

/// Un personnage couché sur le dos, la tête à gauche, centré sur (cx, cy).
fn poser_allonge(texture: &Texture2D, cx: f32, cy: f32) {
    let (largeur, hauteur) = (texture.width() * ECHELLE, texture.height() * ECHELLE);
    let params = DrawTextureParams {
        dest_size: Some(vec2(largeur, hauteur)),
        rotation: -std::f32::consts::FRAC_PI_2, // un quart de tour vers la gauche
        ..Default::default()
    };
    draw_texture_ex(texture, cx - largeur / 2.0, cy - hauteur / 2.0, WHITE, params);
}

/// Le haut d'un personnage (ses `lignes` premières rangées de pixels), assis : le bas
/// de l'image coupée est posé sur `bas`.
fn poser_assis(texture: &Texture2D, gauche: f32, bas: f32, lignes: f32) {
    let params = DrawTextureParams {
        dest_size: Some(vec2(texture.width() * ECHELLE, lignes * ECHELLE)),
        source: Some(Rect::new(0.0, 0.0, texture.width(), lignes)),
        ..Default::default()
    };
    draw_texture_ex(texture, gauche, bas - lignes * ECHELLE, WHITE, params);
}

/// Dessine une image à moitié dans l'eau : ses `cache` rangées du bas sont sous l'eau,
/// et un remous d'écume l'entoure. `facteur` l'agrandit (la baleine de Matteo est énorme).
fn poser_dans_l_eau(image: &Texture2D, px: f32, py: f32, houle: f32, cache: f32, facteur: f32, retourner: bool) {
    let largeur = image.width() * ECHELLE * facteur;
    let hauteur = (image.height() - cache) * ECHELLE * facteur;
    let gauche = px + (TAILLE_CASE - largeur) / 2.0;
    let ligne_d_eau = py + TAILLE_CASE - 10.0 + houle;
    let params = DrawTextureParams {
        dest_size: Some(vec2(largeur, hauteur)),
        source: Some(Rect::new(0.0, 0.0, image.width(), image.height() - cache)),
        flip_x: retourner,
        ..Default::default()
    };
    draw_texture_ex(image, gauche, ligne_d_eau - hauteur, WHITE, params);
    let ecume = Color::new(0.92, 0.97, 1.0, 0.85);
    draw_ellipse_lines(px + TAILLE_CASE / 2.0, ligne_d_eau, largeur * 0.55, 5.0 * facteur, 0.0, ECHELLE, ecume);
    draw_rectangle(gauche + ECHELLE, ligne_d_eau - ECHELLE / 2.0, largeur - 2.0 * ECHELLE, ECHELLE, Color::new(0.92, 0.97, 1.0, 0.6));
}

/// Matteo qui court et l'animal à ses trousses. Chacun glisse de sa case d'avant à sa case
/// actuelle ; il est dessiné avec la rangée de sa case, pour passer derrière les arbres plus bas.
fn dessiner_poursuite(carte: &Carte, tuiles: &Tuiles, poursuite: &Poursuite, rangee: i32, camera: (f32, f32), affichage: &Affichage) {
    let temps = affichage.temps;
    for retard in [AVANCE_MATTEO, 0] {
        let ici = poursuite.case(retard, 0);
        if ici.y != rangee {
            continue;
        }
        let avant = poursuite.case(retard, 1);
        let f = affichage.pas_matteo.min(1.0);
        let x = avant.x as f32 + (ici.x - avant.x) as f32 * f;
        let y = avant.y as f32 + (ici.y - avant.y) as f32 * f;
        let (px, py) = a_l_ecran(x, y, camera);
        // les images de profil regardent à gauche : on les retourne quand il va à droite
        let droite = if ici.x != avant.x { ici.x > avant.x } else { poursuite.vers_la_droite() };
        let nage = carte.case(ici) == Some(Case::Eau);
        let foulee = ((temps * 12.0) as usize) % 4;
        let saut = if foulee % 2 == 1 { -ECHELLE } else { 0.0 };
        if retard == 0 {
            // Matteo : de profil quand il va sur le côté, de face ou de dos quand il descend ou monte
            let (orientation, droite) = if ici.y > avant.y {
                (0, false)
            } else if ici.y < avant.y {
                (1, false)
            } else {
                (2, droite)
            };
            let image = &tuiles.matteo.images[orientation][foulee];
            if nage {
                let houle = ((temps * 6.0).sin() * 1.0).round() * ECHELLE;
                poser_dans_l_eau(image, px, py, houle, 10.0, 1.0, droite);
            } else {
                ombre(px, py, 14.0);
                poser(image, px, py, -2.0 + saut, droite);
                // petits nuages de poussière derrière lui
                let arriere = if droite { px - 2.0 * ECHELLE } else { px + TAILLE_CASE };
                let t = (temps * 4.0).fract();
                draw_circle(arriere, py + TAILLE_CASE - 4.0 - t * 6.0, (1.0 - t) * 2.5 * ECHELLE, Color::new(0.95, 0.92, 0.85, 0.6 * (1.0 - t)));
            }
            point_d_exclamation(px + TAILLE_CASE / 2.0, py - 14.0 * ECHELLE, temps);
        } else {
            // l'animal : de profil vers la gauche sur son image, lui aussi retourné pour la droite
            let images = image_animal(tuiles, &poursuite.poursuivant);
            let image = &images[((temps * 8.0) as usize) % 2];
            if nage {
                let houle = ((temps * 5.0).sin() * 1.0).round() * ECHELLE;
                poser_dans_l_eau(image, px, py, houle, 4.0, 1.0, droite);
            } else {
                ombre(px, py, image.width() * 1.2);
                poser(image, px, py, -3.0 + saut, droite);
            }
        }
    }
}

/// Un monstre : son type et son biome choisissent l'image ; l'icône de l'élément flotte au-dessus.
fn dessiner_monstre(tuiles: &Tuiles, monstre: &Monstre, px: f32, py: f32, pas: usize, temps: f32) {
    let biome = numero_biome(&monstre.biome);
    let hauteur = match monstre.type_monstre {
        TypeMonstre::Dragon => {
            ombre(px, py, 30.0);
            poser_echelle(&tuiles.dragons[biome][((temps * 3.0) as usize) % 2], px, py, -4.0, false, 0.8);
            28.0
        }
        TypeMonstre::Geant => {
            ombre(px, py, 22.0);
            poser_echelle(&tuiles.geants[biome].images[0][pas], px, py, -2.0, false, 1.35);
            31.0
        }
        TypeMonstre::Gobelin => {
            ombre(px, py, 14.0);
            poser(&tuiles.gobelins[biome].images[0][pas], px, py, -2.0, false);
            24.0
        }
        TypeMonstre::Sorciere => {
            ombre(px, py, 14.0);
            poser(&tuiles.sorcieres[biome].images[0][pas], px, py, -2.0, false);
            27.0
        }
        TypeMonstre::Squelette => {
            ombre(px, py, 14.0);
            poser(&tuiles.squelettes[biome].images[0][pas], px, py, -2.0, false);
            24.0
        }
        TypeMonstre::Mathis => {
            dessiner_mathis(tuiles, px, py, 0, false, pas, temps);
            44.0
        }
        TypeMonstre::Maelys => {
            // l'orbe brille seulement quand elle tire
            let image = &tuiles.maelys[if vient_d_attaquer(monstre) { 1 } else { 0 }];
            dessiner_boss_de_tour(image, "Maëlys", Color::new(0.08, 0.2, 0.1, 0.85), px, py, &monstre.competences);
            image.height()
        }
        TypeMonstre::CochonMouton => {
            let image = &tuiles.cochon_mouton[if vient_d_attaquer(monstre) { 1 } else { 0 }];
            ombre(px, py, 14.0);
            poser(image, px, py, -2.0, false);
            image.height()
        }
        TypeMonstre::Pimprenelle => {
            // la cape flotte et l'orbe brille seulement quand elle tire
            let image = &tuiles.pimprenelle[if vient_d_attaquer(monstre) { 1 } else { 0 }];
            dessiner_boss_de_tour(image, "Pimprenelle", Color::new(0.08, 0.12, 0.3, 0.85), px, py, &monstre.competences);
            image.height()
        }
    };
    let flotte = ((temps * 3.0).sin() * 1.5).round() * ECHELLE;
    let icone = &tuiles.elements[biome];
    let haut_icone = py + TAILLE_CASE - hauteur * ECHELLE - 12.0 * ECHELLE / 2.0 + flotte;
    draw_texture_ex(icone, px + 16.0 * ECHELLE / 2.0 - 4.5 * ECHELLE + 9.0, haut_icone, WHITE, taille(9.0 * 2.0, 9.0 * 2.0));
    // les boss de tour ont leur barre au-dessus de leur nom (dans `dessiner_boss_de_tour`)
    let est_boss = matches!(monstre.type_monstre, TypeMonstre::Maelys | TypeMonstre::Pimprenelle);
    if !est_boss && est_blesse(&monstre.competences) {
        barre_de_vie(px + TAILLE_CASE / 2.0, haut_icone - 8.0, 40.0, &monstre.competences);
    }
}


/// Un boss de tour (Maëlys, Pimprenelle) : son image, et son nom au-dessus de l'icône de son élément.
fn dessiner_boss_de_tour(image: &Texture2D, nom: &str, fond: Color, px: f32, py: f32, competences: &Competences) {
    ombre(px, py, 16.0);
    poser(image, px, py, -2.0, false);
    let haut = py + TAILLE_CASE - image.height() * ECHELLE;
    let l = measure_text(nom, None, 20, 1.0).width;
    let x = px + TAILLE_CASE / 2.0 - l / 2.0;
    rectangle_arrondi(x - 8.0, haut - 52.0, l + 16.0, 24.0, 8.0, fond);
    draw_text(nom, x, haut - 34.0, 20.0, rgb(240, 236, 220));
    // un boss montre toujours sa vie, sous son nom
    barre_de_vie(px + TAILLE_CASE / 2.0, haut - 24.0, (l + 16.0).max(60.0), competences);
}

/// Deuxième passage, rangée par rangée du haut vers le bas : ce qui est plus bas
/// à l'écran passe devant (un arbre cache le personnage qui marche derrière).
fn dessiner_objets_et_personnages(partie: &Partie, plan: &Plan, tuiles: &Tuiles, camera: (f32, f32), affichage: &Affichage) {
    let carte = partie.carte_actuelle();
    let x0 = camera.0.floor() as i32;
    let y0 = camera.1.floor() as i32;
    let rangee_heros = affichage.y.round() as i32;
    let pas = ((affichage.temps * 2.5) as usize) % 2;
    // le logo est accroché au-dessus de la porte de l'arène, sur la carte du monde
    let logo = Position { x: partie.carte.arene.x, y: partie.carte.arene.y - 10 };
    dessiner_arene(plan, camera, affichage.temps);

    // trois rangées de plus en bas : leurs arbres et personnages dépassent vers le haut
    for y in y0..y0 + VUE_HAUTEUR + 3 {
        // on part de plus à gauche : une maison large peut avoir sa case d'ancrage hors de l'écran
        for x in x0 - 8..x0 + VUE_LARGEUR + 2 {
            let position = Position { x, y };
            let (px, py) = a_l_ecran(x as f32, y as f32, camera);
            if let Some(case) = carte.case(position) {
                dessiner_decor(carte, plan, tuiles, case, x, y, px, py, affichage.temps);
            }
            if let Some(numero) = plan.maison_ancree(x, y) {
                dessiner_maison(tuiles, &carte.maisons[numero], plan.styles_maisons[numero], numero, camera);
            }

            if position == partie.heros.position {
                continue;
            }
            if partie.compagnon_en(position) {
                continue;
            }
            let rebond = ((affichage.temps * 4.0 + x as f32).sin() * 1.5).round() * ECHELLE / 3.0;
            if let Some(index) = partie.pnj_en(position) {
                // le Matteo qui court est dessiné à part, avec son poursuivant
                if !partie.est_matteo_en_fuite(index) {
                    dessiner_pnj(tuiles, &partie.pnjs[index], px, py, pas, rebond, affichage.temps);
                }
            } else if partie.boss_en(position).is_some() {
                // au sommet de l'arène, dans la lueur de la lave
                draw_circle(px + TAILLE_CASE / 2.0, py + TAILLE_CASE / 2.0, 60.0, Color::new(1.0, 0.35, 0.1, 0.12 + 0.06 * (affichage.temps * 2.0).sin()));
                dessiner_brieuc(tuiles, px, py, affichage.temps, partie.souffle.as_ref());
                barre_de_vie(px + TAILLE_CASE / 2.0, py - 2.6 * TAILLE_CASE, 110.0, &partie.boss.competences);
            } else if let Some(index) = partie.monstre_en(position) {
                let (dx, dy) = glissade(affichage.anciens_monstres.get(index), position, affichage.depuis_mobs);
                let (fx, fy) = fente(partie, affichage, position);
                let (dx, dy) = (dx + fx, dy + fy);
                dessiner_monstre(tuiles, &partie.monstres[index], px + dx, py + dy, pas, affichage.temps);
            } else if let Some(index) = partie.animal_en(position) {
                let ancienne = affichage.anciens_animaux.get(index);
                let (dx, dy) = glissade(ancienne, position, affichage.depuis_mobs);
                let (fx, fy) = fente(partie, affichage, position);
                let (dx, dy) = (dx + fx, dy + fy);
                // il regarde là où il va (sinon, de quel côté il regardait déjà)
                let vers_la_droite = match ancienne {
                    Some(avant) if avant.x != position.x => Some(position.x > avant.x),
                    _ => None,
                };
                let animal = &partie.animaux[index];
                dessiner_animal(carte, tuiles, &animal.espece, position, px + dx, py + dy, affichage.temps, vers_la_droite);
                // seuls les animaux agressifs ont des PV à montrer
                if let Some(competences) = &animal.competences {
                    if est_blesse(competences) {
                        let haut = py + dy + TAILLE_CASE - image_animal(tuiles, &animal.espece)[0].height() * ECHELLE;
                        barre_de_vie(px + dx + TAILLE_CASE / 2.0, haut - 10.0, 40.0, competences);
                    }
                }
            }
        }
        if let Some(poursuite) = partie.poursuite() {
            dessiner_poursuite(carte, tuiles, poursuite, y, camera, affichage);
        }
        // le logo "eseo" sur la façade du grand hall, derrière l'arène
        if partie.lieu() == Lieu::Monde && y == logo.y {
            dessiner_logo_eseo(logo, camera);
        }
        if let (Some(compagnon), Some(affiche)) = (&partie.compagnon, &affichage.compagnon) {
            if y == affiche.y.round() as i32 {
                dessiner_compagnon(tuiles, compagnon, affiche, camera, affichage.temps);
            }
        }
        if y == rangee_heros {
            dessiner_heros(partie, tuiles, camera, affichage);
        }
    }
}

/// Décalage en pixels d'un mob qui glisse de son ancienne case vers la nouvelle :
/// plein décalage juste après le pas, plus rien après `DUREE_PAS_MOB`.
/// (Aucun décalage si on ne connaît pas son ancienne case, ou s'il a sauté plus loin.)
fn glissade(ancienne: Option<&Position>, actuelle: Position, depuis: f32) -> (f32, f32) {
    let reste = 1.0 - (depuis / DUREE_PAS_MOB).min(1.0);
    match ancienne {
        Some(avant) if (avant.x - actuelle.x).abs() + (avant.y - actuelle.y).abs() == 1 => (
            (avant.x - actuelle.x) as f32 * reste * TAILLE_CASE,
            (avant.y - actuelle.y) as f32 * reste * TAILLE_CASE,
        ),
        _ => (0.0, 0.0),
    }
}

/// Une maison toute faite, d'un seul bloc, avec son ombre portée à droite.
fn dessiner_maison(tuiles: &Tuiles, maison: &Maison, style: usize, numero: usize, camera: (f32, f32)) {
    let (largeur, hauteur) = maison.modele.taille();
    let (px, py) = a_l_ecran(maison.coin.x as f32, maison.coin.y as f32, camera);
    let modele = MODELES.iter().position(|m| *m == maison.modele).unwrap_or(0);
    let image = &tuiles.maisons[style][modele];
    let e = ECHELLE;
    draw_rectangle(px + largeur as f32 * TAILLE_CASE + e, py + 3.0 * e, 3.0 * e, hauteur as f32 * TAILLE_CASE - 2.0 * e, Color::new(0.0, 0.0, 0.0, 0.18));
    draw_rectangle(px, py + hauteur as f32 * TAILLE_CASE, largeur as f32 * TAILLE_CASE, 2.0 * e, Color::new(0.0, 0.0, 0.0, 0.2));
    // chaque maison a un mur un peu différent (crème, blanc, bleuté)
    let teintes = [WHITE, Color::new(1.0, 0.96, 0.9, 1.0), Color::new(0.96, 0.97, 1.0, 1.0)];
    let dessus = MAISON_AU_DESSUS as f32 * e;
    draw_texture_ex(image, px - e, py - dessus, teintes[numero % 3], taille(image.width() * e, image.height() * e));
}

/// L'image de chaque espèce. Le `'a` dit à Rust que l'image renvoyée vient de `tuiles`
/// (et pas de `espece`) : elle reste valable aussi longtemps que `tuiles`.
fn image_animal<'a>(tuiles: &'a Tuiles, espece: &Espece) -> &'a [Texture2D; 2] {
    match espece {
        Espece::Cheval => &tuiles.cheval,
        Espece::Vache => &tuiles.vache,
        Espece::Cochon => &tuiles.cochon,
        Espece::Loup => &tuiles.loup,
        Espece::Mouton => &tuiles.mouton,
        Espece::Elephant => &tuiles.elephant,
        Espece::Lion => &tuiles.lion,
        Espece::Girafe => &tuiles.girafe,
        Espece::Zebre => &tuiles.zebre,
        Espece::Dauphin => &tuiles.dauphin,
        Espece::CrabeGeant => &tuiles.crabe,
        Espece::Baleine => &tuiles.baleine,
        Espece::Poisson => &tuiles.poisson,
        Espece::Requin => &tuiles.requin,
        Espece::Cerf => &tuiles.cerf,
        Espece::Ours => &tuiles.ours,
        Espece::Pingouin => &tuiles.pingouin,
        Espece::Lynx => &tuiles.lynx,
    }
}

/// Dessine un animal selon son espèce. Dans l'eau, il est à moitié immergé.
/// `vers_la_droite` : le sens où il marche ; `None` s'il ne va ni à gauche ni à droite.
fn dessiner_animal(carte: &Carte, tuiles: &Tuiles, espece: &Espece, position: Position, px: f32, py: f32, temps: f32, vers_la_droite: Option<bool>) {
    let images = image_animal(tuiles, espece);
    let image = &images[((temps * 2.5 + position.x as f32 * 0.37) as usize) % 2];
    // les images regardent à gauche : on les retourne pour la droite
    let regarde_a_droite = match vers_la_droite {
        Some(droite) => droite,
        None => bruit(position.x, position.y, 42) < 0.5,
    };
    let dans_l_eau = matches!(carte.case(position), Some(Case::Eau) | Some(Case::Riviere) | Some(Case::Oasis));
    if dans_l_eau {
        // il flotte et se balance ; le bas de son corps (4 pixels) est caché sous l'eau
        let houle = ((temps * 2.0 + position.y as f32).sin() * 1.5).round() * ECHELLE;
        poser_dans_l_eau(image, px, py, houle, 4.0, 1.0, regarde_a_droite);
    } else {
        ombre(px, py, image.width() * 1.2);
        poser(image, px, py, -3.0, regarde_a_droite);
    }
}

/// Demi-hauteur du dessus de l'arène, en cases (l'ovale vu en perspective).
/// Le reste de sa hauteur sur le plan est la paroi qu'on voit dessous.
const ARENE_RAYON_Y: f32 = 3.0;

/// L'arène de l'ESEO, dessinée d'un bloc sous les personnages : un cylindre de pierre grise
/// fendu de lave, avec une porte rougeoyante au milieu (on y entre) ; sur le dessus,
/// un bassin de lave où l'on ne monte pas. Le combat a lieu dedans (`interieurs::ARENE_FINALE`).
fn dessiner_arene(plan: &Plan, camera: (f32, f32), temps: f32) {
    let (x_min, y_min, x_max, y_max) = match plan.arene {
        Some(rectangle) => rectangle,
        None => return,
    };
    let hors_ecran = (x_max as f32) < camera.0 - 1.0
        || (x_min as f32) > camera.0 + VUE_LARGEUR as f32 + 1.0
        || (y_max as f32) < camera.1 - 2.0
        || (y_min as f32) > camera.1 + VUE_HAUTEUR as f32 + 1.0;
    if hors_ecran {
        return;
    }
    let (gauche, haut) = a_l_ecran(x_min as f32, y_min as f32, camera);
    let rx = (x_max - x_min + 1) as f32 * TAILLE_CASE / 2.0;
    let ry = ARENE_RAYON_Y * TAILLE_CASE;
    let hauteur_paroi = (y_max - y_min + 1) as f32 * TAILLE_CASE - 2.0 * ry;
    let cx = gauche + rx;
    let cy = haut + ry;
    let pulsation = 0.5 + 0.5 * (temps * 2.0).sin();
    // le bas de l'ovale du dessus, à une distance `dx` du centre (-1 à gauche, 1 à droite)
    let bord_bas = |dx: f32| cy + ry * (1.0 - dx * dx).max(0.0).sqrt();

    // la paroi, en fines bandes verticales : plus claire à gauche, d'où vient la lumière
    let bande = 3.0;
    let mut x = cx - rx;
    while x < cx + rx {
        let dx = ((x + bande / 2.0 - cx) / rx).clamp(-1.0, 1.0);
        let lumiere = 0.9 - 0.22 * dx - 0.2 * dx * dx;
        let y = bord_bas(dx);
        draw_rectangle(x, y - 2.0, bande, hauteur_paroi + 2.0, Color::new(0.8 * lumiere, 0.78 * lumiere, 0.76 * lumiere, 1.0));
        // joints des rangées de pierres, qui suivent la courbe
        for k in 1..4 {
            draw_rectangle(x, y + hauteur_paroi * k as f32 / 4.0, bande, 1.0, Color::new(0.0, 0.0, 0.0, 0.12));
        }
        draw_rectangle(x, y + hauteur_paroi - 4.0, bande, 4.0, rgb(70, 58, 58));
        x += bande;
    }

    // des fissures de lave sur la paroi
    let lave = Color::new(1.0, 0.42 + 0.18 * pulsation, 0.1, 0.9);
    for k in 0..8 {
        let dx = -0.9 + 1.8 * bruit(k, 1, 140);
        if dx.abs() < 0.12 {
            continue; // pas sur la porte
        }
        let mut point = (cx + dx * rx, bord_bas(dx) + hauteur_paroi * (0.1 + 0.4 * bruit(k, 2, 140)));
        for etape in 0..3 {
            let suivant = (point.0 + (bruit(k, etape, 141) - 0.5) * 16.0, point.1 + 5.0 + 7.0 * bruit(k, etape, 142));
            draw_line(point.0, point.1, suivant.0, suivant.1, 2.0, lave);
            point = suivant;
        }
    }

    // la porte de lave, au milieu de la paroi : une arche de pierre, et la lueur de l'arène derrière
    let largeur_porte = TAILLE_CASE * 0.8;
    let bas_porte = bord_bas(0.0) + hauteur_paroi - 4.0;
    let haut_porte = bord_bas(0.0) + 0.45 * TAILLE_CASE;
    let rayon_arche = largeur_porte / 2.0;
    let pierre = rgb(70, 40, 40);
    draw_circle(cx, haut_porte + rayon_arche, rayon_arche + 5.0, pierre);
    draw_rectangle(cx - rayon_arche - 5.0, haut_porte + rayon_arche, largeur_porte + 10.0, bas_porte - haut_porte - rayon_arche, pierre);
    let braise = Color::new(1.0, 0.38 + 0.12 * pulsation, 0.1, 1.0);
    draw_circle(cx, haut_porte + rayon_arche, rayon_arche, braise);
    draw_rectangle(cx - rayon_arche, haut_porte + rayon_arche, largeur_porte, bas_porte - haut_porte - rayon_arche, braise);
    // le cœur plus clair, qui palpite
    let coeur = Color::new(1.0, 0.8, 0.4, 0.35 + 0.3 * pulsation);
    draw_circle(cx, haut_porte + rayon_arche + 6.0, rayon_arche * 0.55, coeur);
    draw_rectangle(cx - rayon_arche * 0.55, haut_porte + rayon_arche + 6.0, largeur_porte * 0.55, bas_porte - haut_porte - rayon_arche - 6.0, coeur);
    // le seuil
    draw_rectangle(cx - rayon_arche - 7.0, bas_porte, largeur_porte + 14.0, 4.0, rgb(60, 50, 52));

    // le dessus : rebord de pierre, puis le bassin de lave
    draw_ellipse(cx, cy, rx, ry, 0.0, rgb(214, 208, 202));
    draw_ellipse(cx, cy + 4.0, rx - 8.0, ry - 7.0, 0.0, rgb(92, 76, 74));
    // une croûte sombre, fendue de lave vive qui bouillonne et tourne lentement
    draw_ellipse(cx, cy + 6.0, rx - 14.0, ry - 12.0, 0.0, rgb(84, 28, 22));
    for k in 0..110 {
        let angle = bruit(k, 3, 150) * std::f32::consts::TAU + temps * 0.05 * (bruit(k, 4, 150) - 0.5);
        let distance = bruit(k, 5, 150).sqrt() * 0.9;
        let x = cx + angle.cos() * distance * (rx - 24.0);
        let y = cy + 6.0 + angle.sin() * distance * (ry - 20.0);
        let eclat = 0.5 + 0.5 * (temps * 2.5 + k as f32 * 0.7).sin();
        let largeur = 6.0 + 8.0 * bruit(k, 9, 150);
        draw_ellipse(x, y, largeur, largeur * 0.45, 0.0, Color::new(0.95, 0.3 + 0.2 * eclat, 0.06, 1.0));
        if k % 4 == 0 {
            draw_circle(x, y, 2.0 + 2.0 * eclat, rgb(255, 214, 110));
        }
    }
    // la grille au fond du rebord, comme une barrière de piques
    let mut precedent: Option<(f32, f32)> = None;
    for k in 0..=26 {
        let angle = std::f32::consts::PI * (1.0 + k as f32 / 26.0);
        let x = cx + angle.cos() * (rx - 5.0);
        let y = cy + angle.sin() * (ry - 4.0);
        draw_rectangle(x - 1.0, y - 14.0, 2.0, 14.0, rgb(40, 32, 34));
        if let Some((xp, yp)) = precedent {
            draw_line(xp, yp - 10.0, x, y - 10.0, 2.0, rgb(40, 32, 34));
        }
        precedent = Some((x, y));
    }
    // la lueur de la lave et les étincelles qui s'en échappent
    draw_ellipse(cx, cy, rx, ry, 0.0, Color::new(1.0, 0.4, 0.1, 0.06 + 0.06 * pulsation));
    for k in 0..14 {
        let age = (temps * 0.4 + bruit(k, 6, 150)).fract();
        let x = cx + (bruit(k, 7, 150) - 0.5) * 1.6 * (rx - 24.0) + (temps * 2.0 + k as f32).sin() * 6.0;
        let y = cy + (bruit(k, 8, 150) - 0.5) * ry - age * 2.5 * TAILLE_CASE;
        draw_rectangle(x, y, 3.0, 3.0, Color::new(1.0, 0.6, 0.2, 1.0 - age));
    }
}

/// Le logo de l'ESEO (un "e" rouge, puis "seo" en bleu), comme sur la citadelle de la v3,
/// sur un panneau de pierre de la façade du grand hall, au nord-ouest de l'arène.
fn dessiner_logo_eseo(ancre: Position, camera: (f32, f32)) {
    let (px, py) = a_l_ecran((ancre.x - 10) as f32, ancre.y as f32, camera);
    let largeur = 8.0 * TAILLE_CASE;
    draw_rectangle(px - 6.0, py - 30.0, largeur + 12.0, 46.0, rgb(60, 44, 48));
    draw_rectangle(px - 2.0, py - 26.0, largeur + 4.0, 38.0, rgb(232, 220, 204));
    draw_rectangle(px - 2.0, py + 8.0, largeur + 4.0, 4.0, rgb(176, 160, 144));
    let taille_police = 54.0;
    let mut largeur_logo = 0.0;
    for lettre in ["e", "s", "e", "o"] {
        largeur_logo += measure_text(lettre, None, taille_police as u16, 1.0).width + 4.0;
    }
    let mut x = px + (largeur - largeur_logo) / 2.0;
    let py = py - 38.0;
    for (lettre, couleur) in [("e", rgb(232, 72, 64)), ("s", rgb(96, 132, 204)), ("e", rgb(96, 132, 204)), ("o", rgb(96, 132, 204))] {
        draw_text(lettre, x + 3.0, py + 38.0, taille_police, Color::new(0.0, 0.0, 0.0, 0.45));
        draw_text(lettre, x, py + 35.0, taille_police, couleur);
        x += measure_text(lettre, None, taille_police as u16, 1.0).width + 4.0;
    }
}

/// Dessine ce qui est posé sur une case : arbre, rocher, bâtiment, clôture...
fn dessiner_decor(carte: &Carte, plan: &Plan, tuiles: &Tuiles, case: Case, x: i32, y: i32, px: f32, py: f32, temps: f32) {
    let cote_case = taille(TAILLE_CASE, TAILLE_CASE);
    let i = match plan.indice(x, y) {
        Some(i) => i,
        None => return,
    };
    match case {
        Case::Arbre => {
            ombre(px, py, 20.0);
            // un arbre sur cinq est un pommier, comme dans les vergers de Corné
            let v = if bruit(x, y, 2) < 0.2 { 2 } else { ((bruit(x, y, 3) * 10.0) as usize) % 2 };
            poser(&tuiles.arbre[v], px, py, 0.0, bruit(x, y, 4) < 0.5);
        }
        Case::Sapin => {
            ombre(px, py, 16.0);
            if sol_en(carte, plan, x, y) == Sol::Dalle {
                poser(&tuiles.cypres, px, py, 0.0, false);
                // la flamme au sommet vacille
                let flamme = 0.25 + 0.12 * (temps * 9.0 + x as f32 * 1.7).sin();
                draw_circle(px + TAILLE_CASE / 2.0, py + TAILLE_CASE - 27.0 * ECHELLE, 14.0, Color::new(1.0, 0.45, 0.1, flamme));
            } else {
                poser(&tuiles.sapin, px, py, 0.0, bruit(x, y, 4) < 0.5);
            }
        }
        Case::Palmier => {
            ombre(px, py, 18.0);
            poser(&tuiles.palmier, px, py, 0.0, bruit(x, y, 4) < 0.5);
        }
        Case::Cactus => poser(&tuiles.cactus, px, py, 0.0, bruit(x, y, 4) < 0.5),
        Case::Rocher => poser(&tuiles.rocher, px, py, 0.0, bruit(x, y, 4) < 0.5),
        Case::Tente => poser(&tuiles.tente, px, py, 0.0, false),
        Case::Ruine => poser(&tuiles.ruine, px, py, 0.0, bruit(x, y, 4) < 0.5),
        Case::Puits => poser(&tuiles.puits, px, py, 0.0, false),
        Case::Herbe => {}
        Case::Lampadaire => {
            ombre(px, py, 10.0);
            poser(&tuiles.lampadaire, px, py, 0.0, false);
            let lueur = 0.12 + 0.04 * (temps * 3.0 + x as f32).sin();
            draw_circle(px + TAILLE_CASE / 2.0, py + TAILLE_CASE - 28.0 * ECHELLE, 26.0, Color::new(1.0, 0.9, 0.5, lueur));
        }
        Case::Phare => {
            if est_phare(carte, x, y + 1) || est_phare(carte, x - 1, y) {
                return; // le phare prend plusieurs cases : on le dessine une fois, en bas à gauche
            }
            poser(&tuiles.phare, px, py, 0.0, false);
            let lumiere = 0.25 + 0.2 * (temps * 2.0).sin();
            draw_circle(px + TAILLE_CASE / 2.0, py + TAILLE_CASE - 26.0 * ECHELLE, 40.0, Color::new(1.0, 0.9, 0.4, lumiere));
        }
        Case::Mur | Case::Porte => dessiner_batiment(plan, tuiles, case, x, y, px, py, i),
        // les maisons sont dessinées d'un bloc (`dessiner_maison`), l'intérieur à part
        Case::Maison | Case::Parquet | Case::MurInterieur | Case::Meuble | Case::Paillasson => {}
        Case::Tour => {
            let tour = |x: i32, y: i32| carte.case(Position { x, y }) == Some(Case::Tour);
            if tour(x, y + 1) || tour(x - 1, y) {
                return; // la tour prend 2 x 2 cases : on la dessine une fois, en bas à gauche
            }
            dessiner_tour_dimitri(tuiles, px, py, temps);
        }
        Case::Rempart => {
            let face = carte.case(Position { x, y: y + 1 }) != Some(Case::Rempart);
            let texture = match (plan.tour[i], face) {
                (true, true) => &tuiles.tour,
                (true, false) => &tuiles.tour_haut,
                (false, true) => &tuiles.rempart_face,
                (false, false) => &tuiles.rempart_haut,
            };
            draw_texture_ex(texture, px, py, WHITE, cote_case);
            if plan.tour[i] && face {
                // la meurtrière rougeoie
                let lueur = 0.25 + 0.2 * (temps * 2.5 + x as f32).sin();
                draw_circle(px + TAILLE_CASE / 2.0, py + 7.5 * ECHELLE, 16.0, Color::new(1.0, 0.3, 0.1, lueur));
            }
        }
        Case::Cloture => {
            let bois = rgb(150, 100, 60);
            let clair = rgb(190, 140, 90);
            if carte.case(Position { x: x + 1, y }) == Some(Case::Cloture) {
                draw_rectangle(px + 24.0, py + 18.0, TAILLE_CASE, 5.0, bois);
                draw_rectangle(px + 24.0, py + 30.0, TAILLE_CASE, 5.0, bois);
                draw_rectangle(px + 24.0, py + 18.0, TAILLE_CASE, 2.0, clair);
            }
            if carte.case(Position { x, y: y + 1 }) == Some(Case::Cloture) {
                draw_rectangle(px + 21.0, py + 24.0, 6.0, TAILLE_CASE, bois);
            }
            poser(&tuiles.poteau, px, py, 0.0, false);
        }
        Case::Chemin
        | Case::Champ
        | Case::Riviere
        | Case::Pont
        | Case::Sable
        | Case::Oasis
        | Case::Plage
        | Case::Eau
        | Case::Ponton
        | Case::Neige
        | Case::LacGele
        | Case::Dalle => {}
        // l'arène est dessinée d'un bloc par `dessiner_arene`
        Case::Arene | Case::MurArene | Case::PorteArene => {}
        // la lave est dessinée avec les sols
        Case::Lave => {}
        Case::Donjon => {
            // la tour prend 3 x 2 cases : on la dessine une fois, depuis sa case en bas à gauche
            let a_gauche = carte.case(Position { x: x - 1, y });
            let dessous = carte.case(Position { x, y: y + 1 });
            if a_gauche == Some(Case::Donjon) || matches!(dessous, Some(Case::Donjon) | Some(Case::EntreeDonjon)) {
                return;
            }
            let numero = carte.numero_tour(Position { x, y }).unwrap_or(0);
            dessiner_donjon(tuiles, numero, px, py);
        }
        Case::Trone => dessiner_trone(px, py),
        Case::Torche => dessiner_torche(x, px, py, temps),
        // la porte fait partie du dessin de la tour ; le tapis et la sortie sont posés avec les sols
        Case::EntreeDonjon | Case::Tapis | Case::Sortie => {}
    }
}

/// Une case de bâtiment, dessinée comme un bloc de pixel art : toit en tuiles avec
/// contour sombre, arête et débord, façade (fenêtres, jardinières, porte), ombre au sol.
fn dessiner_batiment(plan: &Plan, tuiles: &Tuiles, case: Case, x: i32, y: i32, px: f32, py: f32, i: usize) {
    let id = plan.batiment[i].max(0) as usize;
    let numero_style = plan.styles.get(id).copied().unwrap_or(0);
    let style = &tuiles.batiments[numero_style];
    let cote_case = taille(TAILLE_CASE, TAILLE_CASE);
    let eseo = numero_style == 3;
    let e = ECHELLE;
    let contour = Color::new(0.16, 0.13, 0.18, 1.0);
    let meme = |dx: i32, dy: i32| match plan.indice(x + dx, y + dy) {
        Some(j) => plan.batiment[j] == plan.batiment[i],
        None => false,
    };
    // chaque maison a un mur un peu différent (crème, blanc, ocre clair)
    let teintes = [WHITE, Color::new(1.0, 0.96, 0.88, 1.0), Color::new(0.97, 0.97, 1.0, 1.0)];
    let teinte_mur = if eseo { WHITE } else { teintes[id % 3] };

    // ombre portée sur le sol, à droite du bâtiment
    if !meme(1, 0) {
        draw_rectangle(px + TAILLE_CASE, py + 2.0 * e, 3.0 * e, TAILLE_CASE, Color::new(0.0, 0.0, 0.0, 0.18));
    }

    let facade = !meme(0, 1);
    if facade {
        let texture = if case == Case::Porte {
            &style.portes[id % 3]
        } else {
            let n = bruit(x, y, 5);
            if n < 0.45 {
                &style.fenetre
            } else if n < 0.6 && !eseo {
                &style.fenetre_fleurs
            } else {
                &style.mur
            }
        };
        draw_texture_ex(texture, px, py, teinte_mur, cote_case);
        // ombre au pied du mur
        draw_rectangle(px, py + TAILLE_CASE, TAILLE_CASE, 2.0 * e, Color::new(0.0, 0.0, 0.0, 0.22));
        draw_rectangle(px, py + TAILLE_CASE - e, TAILLE_CASE, e, contour);
        if eseo && case != Case::Porte && bruit(x, y, 9) < 0.22 {
            poser(&tuiles.banniere, px, py, -6.0, false);
        }
    } else {
        draw_texture_ex(&style.toit[plan.pente[i]], px, py, WHITE, cote_case);
        if !eseo && plan.pente[i] == 0 && bruit(x, y, 11) < 0.1 {
            poser(&tuiles.cheminee, px, py, -6.0 * e, false);
        }
    }

    // le haut du toit dépasse sur la case du dessus : faîtage et débord (effet de volume)
    let haut_du_bloc = if !meme(0, -1) {
        let debord = if facade { 7.0 } else { 4.0 } * e;
        draw_texture_ex(&style.toit[0], px, py - debord, WHITE, taille(TAILLE_CASE, debord));
        if eseo {
            draw_texture_ex(&tuiles.creneaux, px, py - debord - 3.0 * e, WHITE, taille(TAILLE_CASE, 6.0 * e));
        } else {
            draw_rectangle(px, py - debord, TAILLE_CASE, e, contour);
            draw_rectangle(px, py - debord + e, TAILLE_CASE, e, Color::new(1.0, 1.0, 1.0, 0.25));
        }
        py - debord
    } else {
        py
    };

    // contour sombre sur les côtés du bloc (toit et mur)
    if !meme(-1, 0) {
        draw_rectangle(px, haut_du_bloc, e, py + TAILLE_CASE - haut_du_bloc, contour);
        if !facade {
            draw_rectangle(px + e, haut_du_bloc + e, e, py + TAILLE_CASE - haut_du_bloc - e, Color::new(1.0, 1.0, 1.0, 0.18));
        }
    }
    if !meme(1, 0) {
        draw_rectangle(px + TAILLE_CASE - e, haut_du_bloc, e, py + TAILLE_CASE - haut_du_bloc, contour);
    }
    // arête du bas du toit, juste au-dessus de la façade
    if !facade && !meme(0, 1) {
        draw_rectangle(px, py + TAILLE_CASE - e, TAILLE_CASE, e, contour);
    }
}

/// La tour de Dimitri (2 cases de large) : son bouton clignote et de la vapeur
/// s'échappe de l'embout. `px`, `py` : la case en bas à gauche de la tour.
fn dessiner_tour_dimitri(tuiles: &Tuiles, px: f32, py: f32, temps: f32) {
    let image = &tuiles.tour_dimitri[((temps * 1.5) as usize) % 2];
    let largeur = image.width() * ECHELLE;
    let hauteur = image.height() * ECHELLE;
    draw_ellipse(px + TAILLE_CASE, py + TAILLE_CASE - 4.0, largeur * 0.55, 10.0, 0.0, Color::new(0.0, 0.0, 0.0, 0.25));
    draw_texture_ex(image, px, py + TAILLE_CASE - hauteur, WHITE, taille(largeur, hauteur));
    // nuages de vapeur : ils montent, grossissent et s'effacent
    let embout_x = px + 16.0 * ECHELLE;
    let embout_y = py + TAILLE_CASE - hauteur;
    for k in 0..6 {
        let age = (temps * 0.45 + k as f32 / 6.0).fract();
        let x = embout_x + (temps * 1.3 + k as f32 * 2.1).sin() * 8.0 + age * 30.0;
        let y = embout_y - age * 90.0;
        let rayon = 6.0 + age * 22.0;
        draw_circle(x, y, rayon, Color::new(0.93, 0.88, 0.98, 0.55 * (1.0 - age)));
    }
}

fn est_phare(carte: &Carte, x: i32, y: i32) -> bool {
    carte.case(Position { x, y }) == Some(Case::Phare)
}

/// Le héros de l'autre joueur, avec son nom et sa vie au-dessus de la tête.
fn dessiner_compagnon(tuiles: &Tuiles, compagnon: &Compagnon, affiche: &CompagnonAffiche, camera: (f32, f32), temps: f32) {
    let (px, py) = a_l_ecran(affiche.x, affiche.y, camera);
    let monture = compagnon.heros.monture.as_ref();
    dessiner_personnage(tuiles, compagnon.personnage, monture, (px, py), affiche.regard, affiche.marche, temps);
    let hauteur = match monture {
        None => 22.0,
        Some(Monture::Animal(animal)) => 18.0 + (image_animal(tuiles, &animal.espece)[0].height() * 0.45).round(),
        Some(Monture::Mathis(_)) => 22.0 + tuiles.mathis[0][0].height() - 6.0,
    };
    let haut = py + TAILLE_CASE - hauteur * ECHELLE;
    let mort = compagnon.heros.competences.pv <= 0.0;
    let nom = if mort { format!("{} (K.O.)", compagnon.personnage.nom()) } else { String::from(compagnon.personnage.nom()) };
    let l = measure_text(&nom, None, 18, 1.0).width;
    let milieu = px + TAILLE_CASE / 2.0;
    rectangle_arrondi(milieu - l / 2.0 - 6.0, haut - 36.0, l + 12.0, 20.0, 6.0, Color::new(0.1, 0.25, 0.5, 0.8));
    draw_text(&nom, milieu - l / 2.0, haut - 21.0, 18.0, WHITE);
    barre_de_vie(milieu, haut - 11.0, 44.0, &compagnon.heros.competences);
}

/// Le héros choisi, avec son animation de marche, sur sa monture s'il en a une.
fn dessiner_heros(partie: &Partie, tuiles: &Tuiles, camera: (f32, f32), affichage: &Affichage) {
    let place = a_l_ecran(affichage.x, affichage.y, camera);
    dessiner_personnage(tuiles, partie.personnage, partie.heros.monture.as_ref(), place, affichage.regard, affichage.marche, affichage.temps);
}

/// Un des trois héros, là où il est à l'écran. `marche` : temps passé à marcher (0 à l'arrêt).
fn dessiner_personnage(tuiles: &Tuiles, personnage: Personnage, monture: Option<&Monture>, place: (f32, f32), regard: Regard, marche: f32, temps: f32) {
    let (px, py) = place;
    let en_marche = marche > 0.0;
    // les 4 images de marche de la planche, une tous les demi-pas
    let etape = if en_marche { ((marche / (DUREE_PAS / 2.0)) as usize) % 4 } else { 0 };
    let image = etape % 2;

    // de profil, les héros regardent vers la gauche : on retourne l'image pour la droite
    let (orientation, retourner) = match regard {
        Regard::Bas => (0, false),
        Regard::Haut => (1, false),
        Regard::Gauche => (2, false),
        Regard::Droite => (2, true),
    };

    let heros = numero_planche(personnage);
    match monture {
        Some(Monture::Animal(animal)) => {
            // l'animal monté, et le héros assis sur son dos
            let monture = &image_animal(tuiles, &animal.espece)[image];
            ombre(px, py, monture.width() * 1.2);
            poser(monture, px, py, -2.0, regard == Regard::Droite);
            // assis : immobile (pas d'image de marche) et sans les jambes, cachées par l'animal
            let assis = &tuiles.heros[heros].images[orientation][0];
            let lignes = 18.0;
            let largeur = assis.width() * ECHELLE;
            let secousse = if en_marche && image == 1 { -ECHELLE } else { 0.0 };
            let dos = py + TAILLE_CASE - 2.0 - (monture.height() * 0.45).round() * ECHELLE + secousse;
            let params = DrawTextureParams {
                dest_size: Some(vec2(largeur, lignes * ECHELLE)),
                source: Some(Rect::new(0.0, 0.0, assis.width(), lignes)),
                flip_x: retourner,
                ..Default::default()
            };
            draw_texture_ex(assis, px + (TAILLE_CASE - largeur) / 2.0, dos - lignes * ECHELLE, WHITE, params);
            return;
        }
        Some(Monture::Mathis(_)) => {
            // le bug : le héros sur les épaules de Mathis, d'un seul dessin
            dessiner_heros_sur_mathis(tuiles, &tuiles.heros[heros], px, py, orientation, retourner, etape, temps);
            return;
        }
        None => ombre(px, py, 14.0),
    }
    let rebond = if en_marche && image == 1 { -ECHELLE } else { 0.0 };
    poser(&tuiles.heros[heros].images[orientation][etape], px, py, -2.0 + rebond, retourner);
}


// ================================================================== les méchants (annexe B)

/// Brieuc Plantadinho, seigneur de l'ESEO : il vole au-dessus du sol en battant des ailes
/// et crache du feu toutes les 4 secondes.
fn dessiner_brieuc(tuiles: &Tuiles, px: f32, py: f32, temps: f32, souffle: Option<&Souffle>) {
    let vol = ((temps * 2.0).sin() * 3.0).round() * ECHELLE; // il monte et descend
    let altitude = -10.0 * ECHELLE + vol;
    let ailes = ((temps * 4.0) as usize) % 2;
    // il ouvre la gueule dès qu'il prépare son jet de flammes, et crache quand il part
    let gueule_ouverte = souffle.is_some();
    let crache = souffle.is_some_and(|s| s.brule());
    let image = &tuiles.brieuc[ailes][if gueule_ouverte { 1 } else { 0 }];

    // ombre au sol, plus petite puisqu'il vole
    draw_ellipse(px + TAILLE_CASE / 2.0, py + TAILLE_CASE - 4.0, 40.0, 8.0, 0.0, Color::new(0.0, 0.0, 0.0, 0.2));
    poser(image, px, py, altitude, false);

    let largeur = image.width() * ECHELLE;
    let hauteur = image.height() * ECHELLE;
    let gauche = px + (TAILLE_CASE - largeur) / 2.0;
    let haut = py + TAILLE_CASE - hauteur + altitude;
    if crache {
        // le jet de flammes part de sa bouche et descend vers le héros
        let flamme = &tuiles.flammes[((temps * 12.0) as usize) % 3];
        let fl = flamme.width() * ECHELLE;
        let fh = flamme.height() * ECHELLE;
        draw_texture_ex(flamme, gauche + 24.0 * ECHELLE - fl / 2.0, haut + 13.0 * ECHELLE, WHITE, taille(fl, fh));
        draw_circle(gauche + 24.0 * ECHELLE, haut + 13.0 * ECHELLE + fh * 0.95, 30.0, Color::new(1.0, 0.55, 0.1, 0.22));
    }
    // son nom au-dessus de lui
    let nom = "Brieuc Plantadinho";
    let l = measure_text(nom, None, 22, 1.0).width;
    rectangle_arrondi(gauche + largeur / 2.0 - l / 2.0 - 8.0, haut - 30.0, l + 16.0, 26.0, 8.0, Color::new(0.3, 0.02, 0.06, 0.8));
    draw_text(nom, gauche + largeur / 2.0 - l / 2.0, haut - 11.0, 22.0, rgb(255, 210, 120));
}

/// Mathis, le plus grand de tous : il répète en permanence « Je suis grand ! ».
/// orientation : 0 de face, 1 de dos, 2 de profil vers la gauche.
fn dessiner_mathis(tuiles: &Tuiles, px: f32, py: f32, orientation: usize, retourner: bool, pas: usize, temps: f32) {
    let image = &tuiles.mathis[orientation][pas];
    ombre(px, py, 16.0);
    poser(image, px, py, -2.0, retourner);
    let hauteur = image.height() * ECHELLE;
    let haut = py + TAILLE_CASE - hauteur - 2.0;
    // la bulle, qui flotte un peu
    let texte = "Je suis grand !";
    let flotte = ((temps * 2.0).sin() * 3.0).round();
    let l = measure_text(texte, None, 20, 1.0).width;
    let bx = px + TAILLE_CASE / 2.0 - l / 2.0 - 10.0;
    let by = haut - 40.0 + flotte;
    rectangle_arrondi(bx, by, l + 20.0, 28.0, 10.0, Color::new(0.16, 0.13, 0.18, 1.0));
    rectangle_arrondi(bx + 2.0, by + 2.0, l + 16.0, 24.0, 9.0, WHITE);
    draw_triangle(vec2(px + TAILLE_CASE / 2.0 - 6.0, by + 26.0), vec2(px + TAILLE_CASE / 2.0 + 6.0, by + 26.0), vec2(px + TAILLE_CASE / 2.0, by + 36.0), WHITE);
    draw_text(texte, bx + 10.0, by + 20.0, 20.0, rgb(40, 40, 60));
}

/// Une tour de village (2 cases au sol, 3 de large) : on la dessine une fois, depuis sa case
/// en bas à gauche. numero : 0 Corné, 1 Soulaire-et-Bourg (la bannière change).
fn dessiner_donjon(tuiles: &Tuiles, numero: usize, px: f32, py: f32) {
    let image = &tuiles.donjons[numero];
    let largeur = image.width() * ECHELLE;
    let hauteur = image.height() * ECHELLE;
    draw_ellipse(px + 1.5 * TAILLE_CASE, py + TAILLE_CASE - 4.0, largeur * 0.5, 12.0, 0.0, Color::new(0.0, 0.0, 0.0, 0.25));
    draw_texture_ex(image, px + 1.5 * TAILLE_CASE - largeur / 2.0, py + TAILLE_CASE - hauteur, WHITE, taille(largeur, hauteur));
}

/// Le bug : le héros assis sur les épaules de Mathis. L'image « bugue » par moments :
/// couleurs décalées (rouge à droite, bleu à gauche) et tranches qui sautent.
fn dessiner_heros_sur_mathis(tuiles: &Tuiles, heros: &Perso, px: f32, py: f32, orientation: usize, retourner: bool, etape: usize, temps: f32) {
    let mathis = &tuiles.mathis[orientation][etape % 2];
    let image_heros = &heros.images[orientation][0];
    // Le héros d'abord (ses jambes passent derrière la tête de Mathis), puis Mathis.
    let assis = -(mathis.height() - 6.0) * ECHELLE;
    let bug = (temps * 7.0).sin() > 0.75; // une image sur quatre environ
    if bug {
        let rouge = Color::new(1.0, 0.2, 0.2, 0.6);
        let bleu = Color::new(0.2, 0.4, 1.0, 0.6);
        for (decalage, teinte) in [(2.0 * ECHELLE, rouge), (-2.0 * ECHELLE, bleu)] {
            for (image, dy) in [(image_heros, assis), (mathis, -2.0)] {
                let l = image.width() * ECHELLE;
                let h = image.height() * ECHELLE;
                let params = DrawTextureParams { dest_size: Some(vec2(l, h)), flip_x: retourner, ..Default::default() };
                draw_texture_ex(image, px + (TAILLE_CASE - l) / 2.0 + decalage, py + TAILLE_CASE - h + dy, teinte, params);
            }
        }
    }
    ombre(px, py, 16.0);
    poser(image_heros, px, py, assis, retourner);
    poser(mathis, px, py, -2.0, retourner);
    if bug {
        // une tranche qui saute de côté
        let y = py + TAILLE_CASE - ((temps * 13.0) % 30.0 + 8.0) * ECHELLE;
        draw_rectangle(px - 6.0, y, TAILLE_CASE + 12.0, 2.0 * ECHELLE, Color::new(0.4, 1.0, 0.5, 0.35));
        let l = measure_text("BUG ?!", None, 18, 1.0).width;
        draw_text("BUG ?!", px + TAILLE_CASE / 2.0 - l / 2.0, py + TAILLE_CASE - (mathis.height() + 26.0) * ECHELLE, 18.0, rgb(120, 255, 140));
    }
}

// ================================================================== la salle des tours de boss

/// Un morceau de tapis rouge, bordé d'or sur les côtés qui ne touchent pas un autre tapis.
fn dessiner_tapis(carte: &Carte, x: i32, y: i32, px: f32, py: f32) {
    let e = ECHELLE;
    draw_rectangle(px, py, TAILLE_CASE, TAILLE_CASE, rgb(150, 26, 40));
    // un motif discret au milieu de chaque case
    draw_rectangle(px + TAILLE_CASE / 2.0 - e, py + TAILLE_CASE / 2.0 - e, 2.0 * e, 2.0 * e, rgb(176, 44, 56));
    let or = rgb(214, 176, 82);
    let tapis = |dx: i32, dy: i32| matches!(carte.case(Position { x: x + dx, y: y + dy }), Some(Case::Tapis) | Some(Case::Trone));
    if !tapis(0, -1) {
        draw_rectangle(px, py, TAILLE_CASE, 2.0 * e, or);
    }
    if !tapis(0, 1) {
        draw_rectangle(px, py + TAILLE_CASE - 2.0 * e, TAILLE_CASE, 2.0 * e, or);
    }
    if !tapis(-1, 0) {
        draw_rectangle(px, py, 2.0 * e, TAILLE_CASE, or);
    }
    if !tapis(1, 0) {
        draw_rectangle(px + TAILLE_CASE - 2.0 * e, py, 2.0 * e, TAILLE_CASE, or);
    }
}

/// Une case de lave de l'arène finale : une croûte sombre fendue de lave vive qui bouillonne,
/// et un rebord brûlant le long des dalles.
fn dessiner_lave(carte: &Carte, x: i32, y: i32, px: f32, py: f32, temps: f32) {
    draw_rectangle(px, py, TAILLE_CASE, TAILLE_CASE, rgb(150, 40, 16));
    for k in 0..4 {
        let phase = temps * (0.8 + bruit(x, y + k, 160)) + 6.0 * bruit(x, y + k, 161);
        let eclat = 0.5 + 0.5 * phase.sin();
        let bx = px + TAILLE_CASE * (0.15 + 0.7 * bruit(x + k, y, 162));
        let by = py + TAILLE_CASE * (0.15 + 0.7 * bruit(x, y - k, 163));
        let r = TAILLE_CASE * (0.12 + 0.1 * bruit(x - k, y, 164));
        draw_ellipse(bx, by, r * 1.4, r, 0.0, Color::new(1.0, 0.45 + 0.3 * eclat, 0.08, 1.0));
        if k == 0 {
            draw_circle(bx, by, 2.0 + 2.0 * eclat, rgb(255, 230, 140));
        }
    }
    // un rebord orangé là où la lave touche le sol
    let rebord = rgb(255, 170, 60);
    for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
        if carte.case(Position { x: x + dx, y: y + dy }) != Some(Case::Dalle) {
            continue;
        }
        match (dx, dy) {
            (0, -1) => draw_rectangle(px, py, TAILLE_CASE, 3.0, rebord),
            (0, 1) => draw_rectangle(px, py + TAILLE_CASE - 3.0, TAILLE_CASE, 3.0, rebord),
            (-1, 0) => draw_rectangle(px, py, 3.0, TAILLE_CASE, rebord),
            _ => draw_rectangle(px + TAILLE_CASE - 3.0, py, 3.0, TAILLE_CASE, rebord),
        }
    }
}

/// La porte de sortie, dans le mur du bas : deux battants de bois sous un linteau de pierre.
fn dessiner_sortie(px: f32, py: f32) {
    let e = ECHELLE;
    let contour = Color::new(0.16, 0.13, 0.18, 1.0);
    draw_rectangle(px, py, TAILLE_CASE, TAILLE_CASE, rgb(70, 66, 80)); // l'encadrement
    draw_rectangle(px + 2.0 * e, py + 2.0 * e, TAILLE_CASE - 4.0 * e, TAILLE_CASE - 2.0 * e, contour);
    draw_rectangle(px + 3.0 * e, py + 3.0 * e, TAILLE_CASE - 6.0 * e, TAILLE_CASE - 3.0 * e, rgb(120, 76, 42));
    // les planches
    for k in 1..4 {
        let x = px + 3.0 * e + k as f32 * (TAILLE_CASE - 6.0 * e) / 4.0;
        draw_rectangle(x, py + 3.0 * e, e, TAILLE_CASE - 3.0 * e, rgb(92, 56, 30));
    }
    // les ferrures et les poignées
    draw_rectangle(px + 3.0 * e, py + 6.0 * e, TAILLE_CASE - 6.0 * e, e, rgb(50, 46, 54));
    draw_rectangle(px + 3.0 * e, py + 12.0 * e, TAILLE_CASE - 6.0 * e, e, rgb(50, 46, 54));
    draw_circle(px + TAILLE_CASE / 2.0 - 2.0 * e, py + 9.5 * e, e, rgb(214, 176, 82));
    draw_circle(px + TAILLE_CASE / 2.0 + 2.0 * e, py + 9.5 * e, e, rgb(214, 176, 82));
}

/// Le trône du boss : un haut dossier de bois foncé, un coussin rouge, des pointes dorées.
fn dessiner_trone(px: f32, py: f32) {
    let e = ECHELLE;
    let contour = Color::new(0.16, 0.13, 0.18, 1.0);
    let bois = rgb(74, 44, 30);
    let bois_clair = rgb(104, 64, 40);
    let or = rgb(214, 176, 82);
    let bas = py + TAILLE_CASE;
    draw_ellipse(px + TAILLE_CASE / 2.0, bas - 3.0, 22.0, 6.0, 0.0, Color::new(0.0, 0.0, 0.0, 0.25));
    // le dossier, qui monte au-dessus de la case
    draw_rectangle(px + 2.0 * e, bas - 26.0 * e, 12.0 * e, 22.0 * e, contour);
    draw_rectangle(px + 3.0 * e, bas - 25.0 * e, 10.0 * e, 21.0 * e, bois);
    draw_rectangle(px + 5.0 * e, bas - 23.0 * e, 6.0 * e, 12.0 * e, rgb(150, 26, 40));
    draw_rectangle(px + 3.0 * e, bas - 25.0 * e, e, 21.0 * e, bois_clair);
    // trois pointes dorées en haut du dossier
    for (k, hauteur) in [(0.0, 3.0), (5.0, 5.0), (10.0, 3.0)] {
        let x = px + (3.0 + k) * e;
        draw_triangle(vec2(x, bas - 25.0 * e), vec2(x + 3.0 * e, bas - 25.0 * e), vec2(x + 1.5 * e, bas - (25.0 + hauteur) * e), or);
    }
    // le siège et son coussin rouge, les accoudoirs
    draw_rectangle(px + e, bas - 10.0 * e, 14.0 * e, 9.0 * e, contour);
    draw_rectangle(px + 2.0 * e, bas - 9.0 * e, 12.0 * e, 7.0 * e, bois);
    draw_rectangle(px + 3.0 * e, bas - 10.0 * e, 10.0 * e, 3.0 * e, rgb(176, 36, 50));
    draw_rectangle(px + 3.0 * e, bas - 10.0 * e, 10.0 * e, e, rgb(214, 70, 80));
    draw_rectangle(px + e, bas - 12.0 * e, 2.0 * e, 6.0 * e, bois_clair);
    draw_rectangle(px + 13.0 * e, bas - 12.0 * e, 2.0 * e, 6.0 * e, bois_clair);
    draw_circle(px + 2.0 * e, bas - 12.0 * e, e, or);
    draw_circle(px + 14.0 * e, bas - 12.0 * e, e, or);
}

/// Une torche sur son pied de fer : une flamme orange qui danse et un halo qui pulse.
fn dessiner_torche(x: i32, px: f32, py: f32, temps: f32) {
    let e = ECHELLE;
    let cx = px + TAILLE_CASE / 2.0;
    let bas = py + TAILLE_CASE;
    let halo = 0.16 + 0.08 * (temps * 3.0 + x as f32).sin();
    draw_circle(cx, bas - 16.0 * e, 34.0, Color::new(1.0, 0.6, 0.2, halo));
    draw_circle(cx, bas - 16.0 * e, 20.0, Color::new(1.0, 0.7, 0.3, halo));
    ombre(px, py, 8.0);
    // le pied et la coupe
    draw_rectangle(cx - e, bas - 13.0 * e, 2.0 * e, 12.0 * e, rgb(40, 36, 44));
    draw_rectangle(cx - 3.0 * e, bas - 2.0 * e, 6.0 * e, 2.0 * e, rgb(40, 36, 44));
    draw_rectangle(cx - 3.0 * e, bas - 15.0 * e, 6.0 * e, 2.0 * e, rgb(60, 54, 64));
    // la flamme : trois gouttes empilées qui vacillent
    let danse = ((temps * 10.0 + x as f32).sin() * 1.0).round() * e;
    draw_circle(cx, bas - 17.0 * e, 3.0 * e, rgb(230, 90, 30));
    draw_triangle(vec2(cx - 3.0 * e, bas - 17.0 * e), vec2(cx + 3.0 * e, bas - 17.0 * e), vec2(cx + danse, bas - 25.0 * e), rgb(230, 90, 30));
    draw_circle(cx, bas - 17.0 * e, 2.0 * e, rgb(255, 170, 50));
    draw_triangle(vec2(cx - 2.0 * e, bas - 17.0 * e), vec2(cx + 2.0 * e, bas - 17.0 * e), vec2(cx + danse / 2.0, bas - 22.0 * e), rgb(255, 170, 50));
    draw_circle(cx, bas - 17.0 * e, e, rgb(255, 240, 170));
}

// ================================================================== chez Dimitri

/// L'intérieur de la tour de Dimitri : le sol, les murs et leurs posters, puis les meubles
/// et le héros rangée par rangée (ce qui est plus bas passe devant).
fn dessiner_interieur(partie: &Partie, tuiles: &Tuiles, camera: (f32, f32), affichage: &Affichage) {
    let carte = &partie.carte;
    let images = &tuiles.interieur;
    let (coin, largeur, hauteur) = carte.piece_interieure();
    let temps = affichage.temps;
    let e = ECHELLE;
    let mur_sombre = rgb(34, 26, 46);
    let arete = rgb(86, 70, 112);
    clear_background(rgb(10, 8, 16));

    // 1. le sol et les murs
    for j in 0..hauteur {
        for i in 0..largeur {
            let (x, y) = (coin.x + i, coin.y + j);
            let (px, py) = a_l_ecran(x as f32, y as f32, camera);
            let au_fond = j < 2 && i > 0 && i < largeur - 1;
            match carte.case(Position { x, y }) {
                Some(Case::Parquet) | Some(Case::Meuble) | Some(Case::Paillasson) => {
                    draw_texture_ex(&images.parquet[((i + j) % 2) as usize], px, py, WHITE, taille(TAILLE_CASE, TAILLE_CASE));
                }
                Some(Case::MurInterieur) if au_fond => {
                    if j == 0 {
                        draw_texture_ex(&images.mur_fond, px, py, WHITE, taille(TAILLE_CASE, 2.0 * TAILLE_CASE));
                    }
                }
                Some(Case::MurInterieur) => {
                    draw_rectangle(px, py, TAILLE_CASE, TAILLE_CASE, mur_sombre);
                    // l'arête claire du haut des murs, côté pièce
                    if i == 0 {
                        draw_rectangle(px + TAILLE_CASE - e, py, e, TAILLE_CASE, arete);
                    } else if i == largeur - 1 {
                        draw_rectangle(px, py, e, TAILLE_CASE, arete);
                    } else if j == hauteur - 1 {
                        draw_rectangle(px, py, TAILLE_CASE, e, arete);
                        // le seuil de la porte, sous le paillasson
                        if carte.case(Position { x, y: y - 1 }) == Some(Case::Paillasson) {
                            draw_rectangle(px, py + e, TAILLE_CASE, TAILLE_CASE - e, rgb(60, 46, 40));
                        }
                    }
                }
                _ => {}
            }
        }
    }
    let (fond_x, fond_y) = a_l_ecran((coin.x + 1) as f32, coin.y as f32, camera);
    let largeur_fond = (largeur - 2) as f32 * TAILLE_CASE;
    // l'ombre du mur du fond sur le parquet, et le bandeau de LED qui change de couleur
    draw_rectangle(fond_x, fond_y + 2.0 * TAILLE_CASE, largeur_fond, 3.0 * e, Color::new(0.0, 0.0, 0.0, 0.3));
    let teinte_led = Color::new(0.6 + 0.4 * (temps * 1.3).sin(), 0.3 + 0.3 * (temps * 1.7 + 2.0).sin(), 0.8 + 0.2 * (temps * 1.1 + 4.0).sin(), 1.0);
    draw_rectangle(fond_x, fond_y + 2.0 * e, largeur_fond, e, teinte_led);
    draw_rectangle(fond_x, fond_y + 3.0 * e, largeur_fond, 6.0 * e, Color::new(teinte_led.r, teinte_led.g, teinte_led.b, 0.12));
    // les posters
    for (k, colonne) in [(0, 4.2), (1, 8.4), (2, 10.9)] {
        let poster = &images.posters[k];
        let (px, py) = a_l_ecran(coin.x as f32 + colonne, coin.y as f32, camera);
        draw_texture_ex(poster, px, py + 9.0 * e, WHITE, taille(poster.width() * e, poster.height() * e));
    }
    // le paillasson de la sortie (sur la première de ses cases)
    for i in 0..largeur {
        let position = Position { x: coin.x + i, y: coin.y + hauteur - 2 };
        if carte.case(position) == Some(Case::Paillasson) {
            let (px, py) = a_l_ecran(position.x as f32, position.y as f32, camera);
            draw_texture_ex(&images.paillasson, px, py + 2.0 * e, WHITE, taille(32.0 * e, 12.0 * e));
            break;
        }
    }

    // 2. les meubles et le héros, rangée par rangée
    let rangee_heros = affichage.y.round() as i32;
    for j in 0..hauteur {
        let y = coin.y + j;
        for (position, meuble) in &carte.meubles {
            let (_, h) = meuble.taille();
            if position.y + h - 1 == y {
                dessiner_meuble(tuiles, *meuble, *position, camera, temps);
            }
        }
        if let (Some(compagnon), Some(affiche)) = (&partie.compagnon, &affichage.compagnon) {
            if y == affiche.y.round() as i32 {
                dessiner_compagnon(tuiles, compagnon, affiche, camera, affichage.temps);
            }
        }
        if y == rangee_heros {
            dessiner_heros(partie, tuiles, camera, affichage);
        }
    }
}

/// Un meuble, posé sur le bas de sa place, avec ce qui bouge : écrans, vapeur, frigo qui luit.
fn dessiner_meuble(tuiles: &Tuiles, meuble: Meuble, position: Position, camera: (f32, f32), temps: f32) {
    let images = &tuiles.interieur;
    let image = match meuble {
        Meuble::Bureau => &images.bureau,
        Meuble::ChaiseGamer => &images.chaise,
        Meuble::Frigo => &images.frigo,
        Meuble::Tele => &images.tele,
        Meuble::Canape => &images.canape,
        Meuble::Canettes => &images.canettes,
        Meuble::Vapoteuses => &images.vapoteuses,
        Meuble::Pouf => &images.pouf,
    };
    let e = ECHELLE;
    let (largeur, hauteur) = meuble.taille();
    let (px, py) = a_l_ecran(position.x as f32, position.y as f32, camera);
    let (l, h) = (image.width() * e, image.height() * e);
    let gauche = px + (largeur as f32 * TAILLE_CASE - l) / 2.0;
    let haut = py + hauteur as f32 * TAILLE_CASE - h;
    draw_ellipse(px + largeur as f32 * TAILLE_CASE / 2.0, py + hauteur as f32 * TAILLE_CASE - 4.0, l * 0.45, 6.0, 0.0, Color::new(0.0, 0.0, 0.0, 0.25));
    draw_texture_ex(image, gauche, haut, WHITE, taille(l, h));

    match meuble {
        Meuble::Bureau => {
            // écran de gauche : du code qui défile ; écran de droite : un jeu qui clignote
            for k in 0..4 {
                let longueur = 3.0 + (bruit((temps * 3.0) as i32 + k, k, 31) * 8.0).floor();
                let couleur = [rgb(120, 255, 140), rgb(250, 200, 80), rgb(140, 200, 255), rgb(255, 120, 200)][k as usize];
                draw_rectangle(gauche + 6.0 * e, haut + (4.0 + 2.0 * k as f32) * e, longueur * e, e, couleur);
            }
            for k in 0..5 {
                let n = bruit((temps * 4.0) as i32, k, 32);
                let couleur = Color::new(n, 1.0 - n, 0.6, 1.0);
                draw_rectangle(gauche + (21.0 + 2.0 * k as f32) * e, haut + (4.0 + (n * 6.0).floor()) * e, 2.0 * e, 2.0 * e, couleur);
            }
        }
        Meuble::Tele => {
            for k in 0..6 {
                let n = bruit((temps * 2.5) as i32 + k, 7, 33);
                let couleur = Color::new(0.3 + 0.7 * n, 0.4, 1.0 - 0.5 * n, 1.0);
                draw_rectangle(gauche + (4.0 + 4.0 * k as f32) * e, haut + (3.0 + (n * 8.0).floor()) * e, 3.0 * e, 3.0 * e, couleur);
            }
        }
        Meuble::Vapoteuses => {
            // des nuages de vapeur parfumée qui montent
            for k in 0..4 {
                let age = (temps * 0.5 + k as f32 / 4.0).fract();
                let x = gauche + l / 2.0 + (temps * 1.7 + k as f32 * 2.0).sin() * 8.0;
                let y = haut - age * 70.0;
                draw_circle(x, y, 5.0 + age * 14.0, Color::new(0.92, 0.85, 1.0, 0.45 * (1.0 - age)));
            }
        }
        Meuble::Frigo | Meuble::ChaiseGamer | Meuble::Canape | Meuble::Canettes | Meuble::Pouf => {}
    }
}

// ================================================================== ambiance

/// Neige en montagne, vent de sable au désert, lucioles ailleurs.
fn dessiner_meteo(affichage: &Affichage) {
    match affichage.lieu {
        Some(Ambiance::Nature(Biome::Montagne)) => draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.6, 0.75, 1.0, 0.08)),
        Some(Ambiance::Nature(Biome::Desert)) => draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(1.0, 0.7, 0.3, 0.07)),
        Some(Ambiance::Citadelle) | Some(Ambiance::Arene) => draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.5, 0.0, 0.1, 0.16)),
        Some(Ambiance::Nature(Biome::Foret)) | Some(Ambiance::Nature(Biome::Mer)) | Some(Ambiance::ChezDimitri) | Some(Ambiance::Tour(_)) | None => {}
    }
    for p in &affichage.particules {
        match affichage.lieu {
            Some(Ambiance::Nature(Biome::Montagne)) => draw_rectangle(p.x, p.y, 3.0 * p.vitesse, 3.0 * p.vitesse, Color::new(1.0, 1.0, 1.0, 0.85)),
            Some(Ambiance::Nature(Biome::Desert)) => draw_rectangle(p.x, p.y, 14.0 * p.vitesse, 2.0, Color::new(0.95, 0.85, 0.6, 0.45)),
            Some(Ambiance::Citadelle) | Some(Ambiance::Arene) => {
                let eclat = 0.5 + 0.5 * (affichage.temps * 5.0 + p.phase).sin();
                draw_rectangle(p.x, p.y, 3.0, 3.0, Color::new(1.0, 0.45, 0.1, 0.4 + 0.5 * eclat));
            }
            Some(Ambiance::Nature(Biome::Foret)) | Some(Ambiance::Nature(Biome::Mer)) | Some(Ambiance::ChezDimitri) | Some(Ambiance::Tour(_)) | None => {
                let eclat = 0.5 + 0.5 * (affichage.temps * 2.0 + p.phase).sin();
                if p.vitesse > 1.15 {
                    draw_circle(p.x, p.y, 2.5, Color::new(0.95, 1.0, 0.6, 0.5 * eclat));
                }
            }
        }
    }
}

/// Assombrit doucement les bords de l'écran (effet "vignette").
fn creer_vignette() -> Texture2D {
    let n = 128;
    let mut image = Image::gen_image_color(n, n, Color::new(0.0, 0.0, 0.0, 0.0));
    for y in 0..n {
        for x in 0..n {
            let dx = (x as f32 + 0.5) / n as f32 * 2.0 - 1.0;
            let dy = (y as f32 + 0.5) / n as f32 * 2.0 - 1.0;
            let d = (dx * dx + dy * dy).sqrt();
            let a = ((d - 0.75) / 0.7).clamp(0.0, 1.0);
            image.set_pixel(x as u32, y as u32, Color::new(0.0, 0.0, 0.05, a * a * 0.55));
        }
    }
    let texture = Texture2D::from_image(&image);
    texture.set_filter(FilterMode::Linear);
    texture
}

// ================================================================== interface

/// Rectangle aux coins arrondis.
fn rectangle_arrondi(x: f32, y: f32, l: f32, h: f32, r: f32, c: Color) {
    draw_rectangle(x + r, y, l - 2.0 * r, h, c);
    draw_rectangle(x, y + r, l, h - 2.0 * r, c);
    draw_circle(x + r, y + r, r, c);
    draw_circle(x + l - r, y + r, r, c);
    draw_circle(x + r, y + h - r, r, c);
    draw_circle(x + l - r, y + h - r, r, c);
}

/// Texte avec une petite ombre dessous, plus lisible sur la carte.
fn texte_ombre(texte: &str, x: f32, y: f32, taille_police: f32, c: Color) {
    draw_text(texte, x + 2.0, y + 2.0, taille_police, Color::new(0.0, 0.0, 0.0, 0.6 * c.a));
    draw_text(texte, x, y, taille_police, c);
}

/// Portrait d'un personnage : la tête et les épaules de son image de face, agrandies.
fn dessiner_portrait(perso: &Perso, x: f32, y: f32, cote: f32) {
    dessiner_tete(&perso.images[0][0], Some(Rect::new(0.0, 0.0, 16.0, 16.0)), x, y, cote);
}

/// Une image (ou le morceau `source` d'une image) agrandie dans un carré de `cote` pixels.
fn dessiner_tete(image: &Texture2D, source: Option<Rect>, x: f32, y: f32, cote: f32) {
    let params = DrawTextureParams { dest_size: Some(vec2(cote, cote)), source, ..Default::default() };
    draw_texture_ex(image, x, y, WHITE, params);
}

/// Une barre de jauge (PV, XP) avec son fond et son reflet.
fn jauge(x: f32, y: f32, largeur: f32, part: f32, couleur: Color) {
    rectangle_arrondi(x, y, largeur, 12.0, 6.0, Color::new(0.0, 0.0, 0.0, 0.55));
    let rempli = (largeur - 4.0) * part.clamp(0.0, 1.0);
    if rempli > 8.0 {
        rectangle_arrondi(x + 2.0, y + 2.0, rempli, 8.0, 4.0, couleur);
        draw_rectangle(x + 6.0, y + 3.0, rempli - 8.0, 2.0, Color::new(1.0, 1.0, 1.0, 0.35));
    }
}

/// En haut à gauche : portrait, nom, niveau, PV, XP, lieu et position.
/// Le cadre s'élargit si le texte est trop long.
fn dessiner_infos(partie: &Partie, tuiles: &Tuiles, affichage: &Affichage) {
    let heros = &partie.heros;
    let titre = partie.personnage.titre();
    let lieu = nom_du_lieu(affichage);
    let position = texte_position(partie);
    let largeur_texte = (measure_text(&heros.nom, None, 30, 1.0).width + 8.0 + measure_text(titre, None, 20, 1.0).width)
        .max(measure_text(lieu, None, 20, 1.0).width)
        .max(measure_text(&position, None, 18, 1.0).width);
    let largeur = (92.0 + largeur_texte + 16.0).max(360.0);
    rectangle_arrondi(10.0, 10.0, largeur, 118.0, 12.0, Color::new(0.06, 0.07, 0.12, 0.78));
    draw_circle(54.0, 54.0, 36.0, rgb(232, 190, 80));
    draw_circle(54.0, 54.0, 33.0, rgb(70, 40, 36));
    dessiner_portrait(&tuiles.heros[numero_planche(partie.personnage)], 24.0, 24.0, 60.0);
    // badge du niveau sous le portrait
    let niveau = format!("{}", heros.niveau);
    rectangle_arrondi(36.0, 84.0, 36.0, 24.0, 8.0, rgb(232, 190, 80));
    let l = measure_text(&niveau, None, 22, 1.0).width;
    draw_text(&niveau, 54.0 - l / 2.0, 102.0, 22.0, rgb(40, 28, 20));
    // des points à dépenser : une pastille qui pulse sur le portrait
    if heros.points_competence > 0 {
        let pulse = 1.0 + 0.12 * (affichage.temps * 5.0).sin();
        draw_circle(82.0, 24.0, 13.0 * pulse, rgb(255, 214, 90));
        let points = format!("+{}", heros.points_competence);
        let l = measure_text(&points, None, 18, 1.0).width;
        draw_text(&points, 82.0 - l / 2.0, 30.0, 18.0, rgb(40, 28, 20));
    }

    texte_ombre(&heros.nom, 102.0, 38.0, 30.0, WHITE);
    let l = measure_text(&heros.nom, None, 30, 1.0).width;
    texte_ombre(titre, 110.0 + l, 38.0, 20.0, rgb(232, 190, 80));
    jauge(102.0, 48.0, 250.0, heros.competences.pv / heros.competences.pv_max, rgb(220, 64, 64));
    let pv = format!("{:.0} / {:.0}", heros.competences.pv, heros.competences.pv_max);
    texte_ombre(&pv, 110.0, 59.0, 16.0, WHITE);
    jauge(102.0, 66.0, 250.0, heros.xp as f32 / heros.xp_max.max(1) as f32, rgb(240, 200, 70));
    texte_ombre(lieu, 102.0, 98.0, 20.0, rgb(255, 232, 150));
    texte_ombre(&position, 102.0, 118.0, 18.0, rgb(200, 200, 210));
    if affichage.panneau == Panneau::Aucun {
        let aide = "Clic G : arme    Clic D : sort    A : carte    E : inventaire    C : compétences";
        let l = measure_text(aide, None, 20, 1.0).width;
        texte_ombre(aide, screen_width() - l - 18.0, 30.0, 20.0, Color::new(1.0, 1.0, 1.0, 0.8));
    }
}

/// Le nom du lieu, ou un texte vide si on ne le connaît pas encore.
fn nom_du_lieu(affichage: &Affichage) -> &'static str {
    match affichage.lieu {
        Some(lieu) => lieu.nom(),
        None => "",
    }
}

/// Le nom du lieu en grand au milieu de l'écran quand on y entre.
fn dessiner_bandeau_biome(affichage: &Affichage) {
    let t = affichage.age_biome;
    let nom = nom_du_lieu(affichage);
    if t > 3.0 || nom.is_empty() {
        return;
    }
    let opacite = (t / 0.4).min(1.0).min((3.0 - t) / 0.7);
    let y = screen_height() * 0.28;
    let largeur = screen_width();
    draw_rectangle(0.0, y - 46.0, largeur, 70.0, Color::new(0.0, 0.0, 0.0, 0.45 * opacite));
    draw_rectangle(largeur * 0.2, y - 44.0, largeur * 0.6, 2.0, Color::new(1.0, 0.85, 0.45, opacite));
    draw_rectangle(largeur * 0.2, y + 20.0, largeur * 0.6, 2.0, Color::new(1.0, 0.85, 0.45, opacite));
    let mesure = measure_text(nom, None, 52, 1.0);
    texte_ombre(nom, (largeur - mesure.width) / 2.0, y + 6.0, 52.0, Color::new(1.0, 0.95, 0.8, opacite));
}

/// Coupe un texte en lignes qui tiennent dans une largeur donnée.
fn couper_en_lignes(texte: &str, largeur_max: f32, taille_police: u16) -> Vec<String> {
    let mut lignes = Vec::new();
    let mut ligne = String::new();
    for mot in texte.split_whitespace() {
        let essai = if ligne.is_empty() { String::from(mot) } else { format!("{} {}", ligne, mot) };
        if measure_text(&essai, None, taille_police, 1.0).width > largeur_max && !ligne.is_empty() {
            lignes.push(ligne);
            ligne = String::from(mot);
        } else {
            ligne = essai;
        }
    }
    if !ligne.is_empty() {
        lignes.push(ligne);
    }
    lignes
}

/// Sépare "Matteo : Salut !" en ("Matteo", "Salut !"). Sans nom, le nom est vide.
fn separer_nom(message: &str) -> (&str, &str) {
    match message.find(" : ") {
        Some(pos) if pos < 28 && !message[..pos].contains('.') => (&message[..pos], &message[pos + 3..]),
        _ => ("", message),
    }
}

/// La boîte de dialogue en bas de l'écran : portrait et nom de celui
/// qui parle (Matteo, Maëlys et Pimprenelle ont le leur), et le texte qui s'écrit lettre par lettre.
/// Temps de lecture du message : il s'écrit lettre par lettre, puis reste 4 secondes.
fn duree_lecture(affichage: &Affichage) -> f32 {
    let (_, texte) = separer_nom(&affichage.message);
    texte.chars().count() as f32 / 45.0 + 4.0
}

/// La boîte de dialogue est-elle à l'écran ?
fn dialogue_ouvert(affichage: &Affichage) -> bool {
    !affichage.message.is_empty() && affichage.age_message <= duree_lecture(affichage)
}

fn dessiner_dialogue(tuiles: &Tuiles, affichage: &Affichage) {
    let (nom, texte) = separer_nom(&affichage.message);
    let duree_lecture = duree_lecture(affichage);
    if !dialogue_ouvert(affichage) {
        return;
    }
    let total = texte.chars().count() as f32;
    let opacite = ((duree_lecture - affichage.age_message) / 0.4).min(1.0);
    let marge = 18.0;
    let hauteur = 136.0;
    let x = marge;
    let y = screen_height() - hauteur - marge;
    let largeur = screen_width() - 2.0 * marge;

    rectangle_arrondi(x, y, largeur, hauteur, 14.0, Color::new(0.16, 0.2, 0.36, opacite));
    rectangle_arrondi(x + 5.0, y + 5.0, largeur - 10.0, hauteur - 10.0, 10.0, Color::new(0.35, 0.5, 0.82, opacite));
    rectangle_arrondi(x + 9.0, y + 9.0, largeur - 18.0, hauteur - 18.0, 8.0, Color::new(0.98, 0.98, 0.97, opacite));

    // portrait de celui qui parle
    let mut gauche = x + 30.0;
    if !nom.is_empty() {
        rectangle_arrondi(x + 22.0, y + 20.0, 96.0, 96.0, 8.0, Color::new(0.82, 0.88, 0.96, opacite));
        if nom.contains("Matteo") {
            dessiner_portrait(&tuiles.matteo, x + 26.0, y + 22.0, 88.0);
        } else if nom == "Maëlys" {
            dessiner_tete(&tuiles.portrait_maelys, None, x + 26.0, y + 22.0, 88.0);
        } else if nom == "Pimprenelle" {
            dessiner_tete(&tuiles.portrait_pimprenelle, None, x + 26.0, y + 22.0, 88.0);
        } else {
            dessiner_portrait(&tuiles.villageois[numero_villageois(nom)], x + 26.0, y + 22.0, 88.0);
        }
        gauche = x + 136.0;
        draw_text(nom, gauche, y + 44.0, 30.0, Color::new(0.85, 0.3, 0.2, opacite));
    }

    // effet machine à écrire : on ne montre que les premières lettres
    let taille_police = 28;
    let haut_texte = if nom.is_empty() { y + 48.0 } else { y + 76.0 };
    let lignes = couper_en_lignes(texte, x + largeur - gauche - 40.0, taille_police);
    let mut reste = affichage.lettres as usize;
    for (i, ligne) in lignes.iter().take(3).enumerate() {
        let n = ligne.chars().count().min(reste);
        let morceau: String = ligne.chars().take(n).collect();
        reste = reste.saturating_sub(n + 1);
        draw_text(&morceau, gauche, haut_texte + i as f32 * 30.0, taille_police as f32, Color::new(0.2, 0.2, 0.25, opacite));
    }
    // petite flèche qui clignote quand tout est écrit
    if affichage.lettres >= total && (affichage.temps * 3.0) as i32 % 2 == 0 {
        let fx = x + largeur - 40.0;
        let fy = y + hauteur - 34.0;
        draw_triangle(vec2(fx, fy), vec2(fx + 16.0, fy), vec2(fx + 8.0, fy + 10.0), Color::new(0.85, 0.2, 0.2, opacite));
    }
}


// ================================================================== carte du monde (touche C)

/// Couleur d'une case sur la petite carte.
fn couleur_minicarte(case: Case) -> Color {
    match case {
        Case::Herbe | Case::Champ | Case::Lampadaire => rgb(120, 192, 88),
        Case::Arbre => rgb(48, 120, 56),
        Case::Chemin | Case::Pont | Case::Ponton => rgb(214, 184, 128),
        Case::Riviere | Case::Oasis => rgb(72, 144, 224),
        Case::Eau => rgb(48, 104, 200),
        Case::Sable | Case::Cactus | Case::Palmier | Case::Tente => rgb(238, 212, 148),
        Case::Plage => rgb(248, 232, 184),
        Case::Neige => rgb(240, 246, 255),
        Case::Rocher => rgb(128, 124, 132),
        Case::Sapin => rgb(40, 104, 80),
        Case::LacGele => rgb(168, 212, 240),
        Case::Mur | Case::Porte | Case::Maison => rgb(208, 72, 56),
        // la pièce de chez Dimitri est cachée en pleine mer : on la peint comme la mer
        Case::Parquet | Case::MurInterieur | Case::Meuble | Case::Paillasson => rgb(48, 104, 200),
        Case::Donjon | Case::EntreeDonjon => rgb(90, 60, 110),
        Case::Tapis | Case::Trone | Case::Torche | Case::Sortie => rgb(188, 184, 172),
        Case::Rempart => rgb(60, 56, 70),
        Case::Dalle => rgb(188, 184, 172),
        Case::Cloture | Case::Puits | Case::Ruine | Case::Phare => rgb(150, 130, 110),
        Case::Tour => rgb(150, 60, 180),
        Case::Arene => rgb(255, 110, 40),
        Case::MurArene => rgb(214, 208, 202),
        Case::PorteArene => rgb(255, 150, 60),
        Case::Lave => rgb(230, 80, 20),
    }
}

/// Fabrique une fois pour toutes une image de la carte entière (1 pixel par case).
fn creer_minicarte(carte: &Carte) -> Texture2D {
    let mut image = Image::gen_image_color(carte.largeur() as u16, carte.hauteur() as u16, BLACK);
    for y in 0..carte.hauteur() as i32 {
        for x in 0..carte.largeur() as i32 {
            if let Some(case) = carte.case(Position { x, y }) {
                image.set_pixel(x as u32, y as u32, couleur_minicarte(case));
            }
        }
    }
    let texture = Texture2D::from_image(&image);
    texture.set_filter(FilterMode::Nearest);
    texture
}

/// La carte du monde (touche A) : la zone visible, les lieux importants,
/// et le héros avec son nom et sa position.
fn dessiner_minicarte(minicarte: &Texture2D, partie: &Partie, tuiles: &Tuiles, affichage: &Affichage) {
    let carte = &partie.carte;
    let echelle = (screen_width() * 0.62) / carte.largeur() as f32;
    let largeur = carte.largeur() as f32 * echelle;
    let hauteur = carte.hauteur() as f32 * echelle;
    let x = (screen_width() - largeur) / 2.0;
    let y = (screen_height() - hauteur) / 2.0 - 10.0;
    // centre d'une case, en pixels d'écran
    let point = |position: Position| (x + (position.x as f32 + 0.5) * echelle, y + (position.y as f32 + 0.5) * echelle);

    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.0, 0.6));
    let titre = "Carte du monde";
    let l = measure_text(titre, None, 40, 1.0).width;
    texte_ombre(titre, (screen_width() - l) / 2.0, y - 34.0, 40.0, rgb(250, 228, 168));
    rectangle_arrondi(x - 14.0, y - 14.0, largeur + 28.0, hauteur + 28.0, 12.0, rgb(92, 64, 40));
    rectangle_arrondi(x - 8.0, y - 8.0, largeur + 16.0, hauteur + 16.0, 8.0, rgb(232, 212, 168));
    draw_texture_ex(minicarte, x, y, WHITE, taille(largeur, hauteur));

    // les lieux importants
    let lieux = [
        (carte.corne, "Corné"),
        (carte.soulaire, "Soulaire"),
        (carte.tour_dimitri, "Tour de Dimitri"),
        (carte.arene, "Citadelle de l'ESEO"),
        (carte.tours[0], NOMS_DES_TOURS[0]),
        (carte.tours[1], NOMS_DES_TOURS[1]),
        (carte.tours[2], NOMS_DES_TOURS[2]),
    ];
    for (position, nom) in lieux {
        let (px, py) = point(position);
        draw_circle(px, py, 4.0, rgb(40, 28, 24));
        draw_circle(px, py, 2.5, rgb(250, 228, 168));
        texte_ombre(nom, px + 7.0, py - 5.0, 16.0, rgb(255, 248, 230));
    }

    // la zone visible à l'écran
    let camera = camera(affichage, carte);
    draw_rectangle_lines(x + camera.0 * echelle, y + camera.1 * echelle, VUE_LARGEUR as f32 * echelle, VUE_HAUTEUR as f32 * echelle, 2.0, WHITE);

    // le héros : un point rouge qui pulse, et une étiquette avec son portrait et sa position
    let heros = partie.position_dans_le_monde();
    let (hx, hy) = point(heros);
    let pulsation = 0.5 + 0.5 * (affichage.temps * 5.0).sin();
    draw_circle_lines(hx, hy, 7.0 + 6.0 * pulsation, 2.0, Color::new(0.95, 0.2, 0.2, 1.0 - 0.6 * pulsation));
    draw_circle(hx, hy, 5.0, WHITE);
    draw_circle(hx, hy, 3.5, rgb(230, 40, 40));
    // le compagnon : un point bleu avec son nom
    if let Some(compagnon) = &partie.compagnon {
        let (cx, cy) = point(partie.carte.position_exterieure(compagnon.heros.position));
        draw_circle(cx, cy, 5.0, WHITE);
        draw_circle(cx, cy, 3.5, rgb(40, 110, 230));
        texte_ombre(compagnon.personnage.nom(), cx + 9.0, cy + 5.0, 18.0, rgb(150, 200, 255));
    }
    let etiquette = format!("{}  ({}, {})", partie.heros.nom, heros.x, heros.y);
    let l = measure_text(&etiquette, None, 18, 1.0).width;
    // l'étiquette reste dans la carte, même près d'un bord
    let ex = (hx - (l + 40.0) / 2.0).clamp(x, x + largeur - l - 40.0);
    let ey = if hy - y > 50.0 { hy - 46.0 } else { hy + 14.0 };
    rectangle_arrondi(ex, ey, l + 40.0, 32.0, 8.0, Color::new(0.08, 0.06, 0.1, 0.88));
    dessiner_portrait(&tuiles.heros[numero_planche(partie.personnage)], ex + 4.0, ey + 2.0, 28.0);
    texte_ombre(&etiquette, ex + 34.0, ey + 22.0, 18.0, WHITE);

    let aide = "A ou Échap pour fermer";
    let l = measure_text(aide, None, 22, 1.0).width;
    texte_ombre(aide, (screen_width() - l) / 2.0, y + hauteur + 46.0, 22.0, Color::new(1.0, 1.0, 1.0, 0.8));
}

// ================================================================== combat

/// Tout ce qui bouge pendant un combat, par-dessus la scène :
/// le coup d'arme du héros, les sortilèges en vol et les chiffres de dégâts.
fn dessiner_combat(partie: &Partie, camera: (f32, f32), affichage: &Affichage) {
    if affichage.age_coup < DUREE_COUP {
        let (cx, cy) = centre_du_heros(partie, affichage);
        let t = affichage.age_coup / DUREE_COUP;
        dessiner_arme(partie.heros.inventaire.arme.as_ref(), cx, cy, affichage.angle_coup, t);
    }
    for sort in &partie.sorts {
        let (px, py) = a_l_ecran(sort.x, sort.y, camera);
        // le sort vole à hauteur du corps, pas au ras du sol
        dessiner_sort(&sort.element, px, py - 3.0 * ECHELLE, sort.dx, sort.dy, affichage.temps);
    }
    if let Some(souffle) = &partie.souffle {
        dessiner_souffle(souffle, camera, affichage.temps);
    }
    for coup in &partie.coups_armes {
        dessiner_coup_arme(coup, camera, affichage.temps);
    }
    for projectile in &partie.projectiles {
        dessiner_projectile(projectile, camera, affichage.temps);
    }
    for coup in &affichage.coups_ennemis {
        dessiner_coup_ennemi(coup, partie, camera, affichage);
    }
    for chiffre in &affichage.chiffres {
        let (px, py) = a_l_ecran(chiffre.position.x as f32, chiffre.position.y as f32, camera);
        let t = chiffre.age / DUREE_CHIFFRE;
        let l = measure_text(&chiffre.texte, None, 26, 1.0).width;
        let mut couleur = chiffre.couleur;
        couleur.a = 1.0 - t * t;
        texte_ombre(&chiffre.texte, px + (TAILLE_CASE - l) / 2.0, py - t * TAILLE_CASE * 0.8, 26.0, couleur);
    }
}

/// Le coup d'arme, vu de dessus, à l'instant `t` (de 0 à 1) de son animation.
/// L'épée et la hache balaient un arc devant le héros, la lance pique droit devant,
/// et sans arme le héros donne un coup de poing.
fn dessiner_arme(arme: Option<&Arme>, cx: f32, cy: f32, angle: f32, t: f32) {
    let e = ECHELLE;
    // un point à `distance` pixels du héros, dans la direction `a`
    let point = |a: f32, distance: f32| (cx + a.cos() * distance, cy + a.sin() * distance);
    let bois = rgb(120, 78, 40);
    let acier = rgb(214, 222, 232);
    let reflet = Color::new(1.0, 1.0, 1.0, 0.8);

    match arme {
        Some(Arme::Epee) | Some(Arme::Hache) => {
            let hache = matches!(arme, Some(Arme::Hache));
            // la hache balaie plus large, l'épée va un peu plus loin
            let (ouverture, longueur) = if hache { (2.4, 20.0 * e) } else { (2.0, 22.0 * e) };
            // l'arc va de -ouverture/2 à +ouverture/2 autour de la direction visée
            let depart = angle - ouverture / 2.0;
            let a = depart + ouverture * (1.0 - (1.0 - t) * (1.0 - t));
            // la traînée blanche du balayage
            let morceaux = 8;
            for k in 0..morceaux {
                let a1 = depart + (a - depart) * k as f32 / morceaux as f32;
                let a2 = depart + (a - depart) * (k + 1) as f32 / morceaux as f32;
                let (x1, y1) = point(a1, longueur);
                let (x2, y2) = point(a2, longueur);
                let (x3, y3) = point(a2, 8.0 * e);
                let alpha = 0.35 * (k + 1) as f32 / morceaux as f32 * (1.0 - t);
                draw_triangle(vec2(x1, y1), vec2(x2, y2), vec2(x3, y3), Color::new(1.0, 1.0, 1.0, alpha));
            }
            let (mx, my) = point(a, 3.0 * e);
            let (gx, gy) = point(a, 7.0 * e);
            let (bx, by) = point(a, longueur);
            if hache {
                // long manche, et le fer en demi-lune au bout
                draw_line(mx, my, bx, by, 2.5 * e, bois);
                let (hx, hy) = point(a, longueur - 4.0 * e);
                let (nx, ny) = ((a + 1.57).cos() * 6.0 * e, (a + 1.57).sin() * 6.0 * e);
                let (fx, fy) = point(a, longueur + 3.0 * e);
                draw_triangle(vec2(hx + nx, hy + ny), vec2(hx - nx * 0.3, hy - ny * 0.3), vec2(fx + nx * 0.6, fy + ny * 0.6), acier);
                draw_line(hx + nx, hy + ny, fx + nx * 0.6, fy + ny * 0.6, e, reflet);
            } else {
                // poignée, garde dorée, puis la lame
                draw_line(mx, my, gx, gy, 2.0 * e, bois);
                let (nx, ny) = ((a + 1.57).cos() * 3.5 * e, (a + 1.57).sin() * 3.5 * e);
                draw_line(gx - nx, gy - ny, gx + nx, gy + ny, 2.0 * e, rgb(232, 190, 80));
                draw_line(gx, gy, bx, by, 2.5 * e, acier);
                draw_line(gx, gy, bx, by, 0.8 * e, reflet);
            }
        }
        Some(Arme::Lance) => {
            // elle part en avant puis revient (portée : 3 cases)
            let allonge = (t * std::f32::consts::PI).sin();
            let pointe = 14.0 * e + allonge * 28.0 * e;
            let (ax, ay) = point(angle, pointe - 30.0 * e);
            let (px, py) = point(angle, pointe);
            draw_line(ax, ay, px, py, 1.8 * e, bois);
            let (nx, ny) = ((angle + 1.57).cos() * 3.0 * e, (angle + 1.57).sin() * 3.0 * e);
            let (bx, by) = point(angle, pointe - 2.0 * e);
            let (tx, ty) = point(angle, pointe + 7.0 * e);
            draw_triangle(vec2(bx + nx, by + ny), vec2(bx - nx, by - ny), vec2(tx, ty), acier);
            draw_line(bx, by, tx, ty, 0.8 * e, reflet);
            // un trait de vitesse quand elle est tout au bout
            if allonge > 0.7 {
                let (sx, sy) = point(angle, pointe - 20.0 * e);
                draw_line(sx + nx * 2.0, sy + ny * 2.0, px + nx * 2.0, py + ny * 2.0, e * 0.6, Color::new(1.0, 1.0, 1.0, 0.4));
            }
        }
        None => {
            // un coup de poing : le poing part et revient
            let allonge = (t * std::f32::consts::PI).sin();
            let (fx, fy) = point(angle, 6.0 * e + allonge * 10.0 * e);
            draw_circle(fx, fy, 3.2 * e, rgb(60, 36, 30));
            draw_circle(fx, fy, 2.5 * e, rgb(240, 196, 160));
            if allonge > 0.8 {
                draw_circle_lines(fx, fy, 5.5 * e, e * 0.7, Color::new(1.0, 1.0, 1.0, 0.6));
            }
        }
    }
}

/// Couleurs d'un sortilège selon son élément : le cœur et le halo.
fn couleurs_element(element: &Element) -> (Color, Color) {
    match element {
        Element::Feu => (rgb(255, 210, 80), rgb(240, 80, 30)),
        Element::Eau => (rgb(190, 235, 255), rgb(40, 120, 230)),
        Element::Terre => (rgb(214, 230, 120), rgb(110, 150, 50)),
        Element::Glace => (rgb(240, 252, 255), rgb(120, 210, 240)),
    }
}

/// Un sortilège en vol : une boule qui pulse, avec sa traînée derrière elle.
fn dessiner_sort(element: &Element, px: f32, py: f32, dx: f32, dy: f32, temps: f32) {
    let e = ECHELLE;
    let (coeur, halo) = couleurs_element(element);
    let pulse = 1.0 + 0.15 * (temps * 25.0).sin();
    // la traînée : des boules de plus en plus petites et transparentes derrière
    for k in (1..=6).rev() {
        let recul = k as f32 * 3.0 * e;
        let alpha = 0.5 * (1.0 - k as f32 / 7.0);
        let rayon = (4.0 - k as f32 * 0.5).max(1.0) * e;
        draw_circle(px - dx * recul, py - dy * recul, rayon, Color::new(halo.r, halo.g, halo.b, alpha));
    }
    draw_circle(px, py, 7.0 * e * pulse, Color::new(halo.r, halo.g, halo.b, 0.25));
    draw_circle(px, py, 4.0 * e * pulse, halo);
    draw_circle(px, py, 2.5 * e, coeur);
    draw_circle(px - 0.8 * e, py - 0.8 * e, e, WHITE);
    // une petite touche propre à chaque élément
    match element {
        Element::Feu => {
            // des flammèches qui s'échappent vers l'arrière
            let f = (temps * 30.0).sin() * 2.0 * e;
            draw_circle(px - dx * 5.0 * e + dy * f, py - dy * 5.0 * e - dx * f, 1.5 * e, rgb(255, 160, 40));
        }
        Element::Glace => {
            // un cristal qui tourne autour de la boule
            let a = temps * 8.0;
            let (sx, sy) = (px + a.cos() * 6.0 * e, py + a.sin() * 6.0 * e);
            draw_triangle(vec2(sx, sy - 1.5 * e), vec2(sx - e, sy + e), vec2(sx + e, sy + e), coeur);
        }
        Element::Eau => {
            draw_circle_lines(px, py, 5.5 * e * pulse, e * 0.6, Color::new(coeur.r, coeur.g, coeur.b, 0.6));
        }
        Element::Terre => {
            let a = temps * 6.0;
            draw_rectangle(px + a.cos() * 5.0 * e - e, py + a.sin() * 5.0 * e - e, 2.0 * e, 2.0 * e, rgb(120, 90, 50));
        }
    }
}

/// Petit élan de l'attaquant vers le héros pendant son coup (en pixels, `(0, 0)` sinon).
fn fente(partie: &Partie, affichage: &Affichage, position: Position) -> (f32, f32) {
    // la direction de l'attaquant vers la case visée
    let vers = |cible: Position| {
        let (vx, vy) = ((cible.x - position.x) as f32, (cible.y - position.y) as f32);
        let longueur = (vx * vx + vy * vy).sqrt().max(1.0);
        (vx / longueur, vy / longueur)
    };
    for coup in &affichage.coups_ennemis {
        if coup.de == position {
            let (vx, vy) = vers(coup.sur);
            let elan = (coup.age / DUREE_COUP_ENNEMI * std::f32::consts::PI).sin() * 0.3 * TAILLE_CASE;
            return (vx * elan, vy * elan);
        }
    }
    // pendant qu'il arme son coup, il recule un peu et tremble
    for coup in &partie.coups_armes {
        if coup.de == position {
            let (vx, vy) = vers(coup.cible);
            let avance = (coup.age / PREPARATION_COUP).min(1.0);
            let recul = -0.18 * TAILLE_CASE * avance;
            let tremble = (affichage.temps * 60.0).sin() * 1.5 * ECHELLE * avance;
            return (vx * recul + tremble, vy * recul);
        }
    }
    (0.0, 0.0)
}

/// Un coup au corps à corps en préparation : la case visée clignote en rouge, de plus en
/// plus vite, et une cible se resserre dessus jusqu'à ce que le coup tombe.
fn dessiner_coup_arme(coup: &CoupArme, camera: (f32, f32), temps: f32) {
    let e = ECHELLE;
    let avance = (coup.age / PREPARATION_COUP).min(1.0);
    let (px, py) = a_l_ecran(coup.cible.x as f32, coup.cible.y as f32, camera);
    let clignote = 0.5 + 0.5 * (temps * (10.0 + 25.0 * avance)).sin();
    draw_rectangle(px, py, TAILLE_CASE, TAILLE_CASE, Color::new(0.9, 0.1, 0.05, 0.1 + 0.2 * clignote * avance));
    draw_rectangle_lines(px + e, py + e, TAILLE_CASE - 2.0 * e, TAILLE_CASE - 2.0 * e, e, Color::new(1.0, 0.3, 0.1, 0.3 + 0.5 * avance));
    // la cible qui se resserre
    let (cx, cy) = (px + TAILLE_CASE / 2.0, py + TAILLE_CASE / 2.0);
    let rayon = TAILLE_CASE * (0.55 - 0.35 * avance);
    let rouge = Color::new(1.0, 0.2, 0.1, 0.5 + 0.5 * avance);
    draw_circle_lines(cx, cy, rayon, 1.5 * e, rouge);
    for k in 0..4 {
        let a = k as f32 * std::f32::consts::FRAC_PI_2 + std::f32::consts::FRAC_PI_4;
        let (dx, dy) = (a.cos(), a.sin());
        draw_line(cx + dx * rayon, cy + dy * rayon, cx + dx * (rayon + 3.0 * e), cy + dy * (rayon + 3.0 * e), 1.5 * e, rouge);
    }
}

/// Un coup d'ennemi au contact, dessiné sur la case visée, venant du côté de l'attaquant.
fn dessiner_coup_ennemi(coup: &CoupEnnemi, partie: &Partie, camera: (f32, f32), affichage: &Affichage) {
    let e = ECHELLE;
    let t = (coup.age / DUREE_COUP_ENNEMI).min(1.0);
    // le coup tombe sur la case visée : sur le héros s'il y est resté, sinon dans le vide
    let (hx, hy) = if coup.sur == partie.heros.position {
        centre_du_heros(partie, affichage)
    } else {
        let (px, py) = a_l_ecran(coup.sur.x as f32, coup.sur.y as f32, camera);
        (px + TAILLE_CASE / 2.0, py + TAILLE_CASE / 2.0 - 3.0 * e)
    };
    let (ax, ay) = a_l_ecran(coup.de.x as f32, coup.de.y as f32, camera);
    let (ax, ay) = (ax + TAILLE_CASE / 2.0, ay + TAILLE_CASE / 2.0 - 3.0 * e);
    // l'angle de l'attaquant vers le héros
    let angle = (hy - ay).atan2(hx - ax);
    let fondu = 1.0 - t * t;
    let avec = |c: Color, a: f32| Color::new(c.r, c.g, c.b, a * fondu);

    match coup.coup {
        Coup::Lame | Coup::Massue => {
            // un arc balayé autour de l'attaquant, qui passe sur le héros
            let lourd = coup.coup == Coup::Massue;
            let rayon = ((hx - ax).powi(2) + (hy - ay).powi(2)).sqrt().max(TAILLE_CASE * 0.8);
            let (couleur, epaisseur) = if lourd { (rgb(150, 105, 60), 5.0 * e) } else { (rgb(235, 240, 250), 3.0 * e) };
            let tete = -0.9 + 1.8 * t; // la tête de l'arc avance de -0,9 à +0,9 radian
            for k in 0..8 {
                let a1 = angle + tete - k as f32 * 0.12;
                let a2 = a1 - 0.12;
                let largeur = epaisseur * (1.0 - k as f32 / 9.0);
                let alpha = 1.0 - k as f32 / 8.0;
                draw_line(ax + a1.cos() * rayon, ay + a1.sin() * rayon, ax + a2.cos() * rayon, ay + a2.sin() * rayon, largeur, avec(couleur, alpha));
            }
            if lourd && t > 0.45 {
                // l'impact : une onde de poussière et des cailloux qui volent
                let choc = (t - 0.45) / 0.55;
                let sol = hy + 5.0 * e;
                draw_ellipse_lines(hx, sol, 6.0 * e + choc * 12.0 * e, 2.0 * e + choc * 4.0 * e, 0.0, 1.5 * e, avec(rgb(190, 160, 110), 1.0 - choc));
                for k in 0..4 {
                    let a = k as f32 * 1.7 + 0.4;
                    let (cx, cy) = (hx + a.cos() * choc * 10.0 * e, sol - choc * (1.0 - choc) * 16.0 * e + a.sin() * 2.0 * e);
                    draw_rectangle(cx - e, cy - e, 2.0 * e, 2.0 * e, avec(rgb(120, 96, 70), 1.0 - choc));
                }
            }
        }
        Coup::Griffes => {
            // trois entailles parallèles qui se tracent en travers du héros
            let a = angle + 0.7;
            let (ux, uy) = (a.cos(), a.sin());
            let (nx, ny) = (-uy, ux);
            let trace = (t / 0.5).min(1.0);
            for k in -1..=1 {
                let decale = k as f32 * 3.0 * e;
                let (x0, y0) = (hx - ux * 7.0 * e + nx * decale, hy - uy * 7.0 * e + ny * decale);
                let (x1, y1) = (x0 + ux * 14.0 * e * trace, y0 + uy * 14.0 * e * trace);
                draw_line(x0, y0, x1, y1, 2.5 * e, avec(rgb(200, 30, 40), 0.9));
                draw_line(x0, y0, x1, y1, e, avec(WHITE, 0.9));
            }
        }
        Coup::Crocs => {
            // deux rangées de dents qui se referment sur le héros
            let ecart = (1.0 - (t / 0.4).min(1.0)) * 7.0 * e + e;
            for k in 0..4 {
                let x = hx - 6.0 * e + k as f32 * 4.0 * e;
                let haut = hy - ecart;
                let bas = hy + ecart;
                draw_triangle(vec2(x, haut - 3.0 * e), vec2(x + 4.0 * e, haut - 3.0 * e), vec2(x + 2.0 * e, haut + 2.0 * e), avec(WHITE, 1.0));
                draw_triangle(vec2(x, bas + 3.0 * e), vec2(x + 4.0 * e, bas + 3.0 * e), vec2(x + 2.0 * e, bas - 2.0 * e), avec(WHITE, 1.0));
            }
            draw_line(hx - 7.0 * e, hy - ecart - 3.0 * e, hx + 9.0 * e, hy - ecart - 3.0 * e, e, avec(rgb(140, 30, 40), 0.9));
            draw_line(hx - 7.0 * e, hy + ecart + 3.0 * e, hx + 9.0 * e, hy + ecart + 3.0 * e, e, avec(rgb(140, 30, 40), 0.9));
        }
        Coup::Poing => {
            // un éclat d'impact : des rayons et un anneau qui s'élargit
            let taille_eclat = 4.0 * e + t * 8.0 * e;
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::TAU / 8.0 + 0.2;
                let longueur = if k % 2 == 0 { taille_eclat } else { taille_eclat * 0.6 };
                draw_line(hx + a.cos() * 2.0 * e, hy + a.sin() * 2.0 * e, hx + a.cos() * longueur, hy + a.sin() * longueur, 1.5 * e, avec(rgb(255, 210, 80), 1.0));
            }
            draw_circle_lines(hx, hy, 3.0 * e + t * 10.0 * e, e, avec(rgb(255, 150, 50), 1.0));
            draw_circle(hx, hy, 2.5 * e * (1.0 - t), avec(WHITE, 1.0));
        }
    }
}

/// Un projectile ennemi en vol, à hauteur du corps, avec une traînée derrière lui.
fn dessiner_projectile(projectile: &Projectile, camera: (f32, f32), temps: f32) {
    let e = ECHELLE;
    let (px, py) = a_l_ecran(projectile.x, projectile.y, camera);
    let py = py - 3.0 * e;
    let (dx, dy) = (projectile.dx, projectile.dy);
    let (nx, ny) = (-dy, dx); // perpendiculaire au vol
    // une pointe (épine, éclat de glace) : un losange allongé dans le sens du vol
    let pointe = |avant: f32, arriere: f32, cote: f32, couleur: Color| {
        let tete = vec2(px + dx * avant, py + dy * avant);
        let queue = vec2(px - dx * arriere, py - dy * arriere);
        let gauche = vec2(px + nx * cote, py + ny * cote);
        let droite = vec2(px - nx * cote, py - ny * cote);
        draw_triangle(tete, gauche, droite, couleur);
        draw_triangle(queue, gauche, droite, couleur);
    };
    match projectile.tir {
        Tir::BouleMagique => {
            let violet = rgb(170, 80, 220);
            for k in (1..=5).rev() {
                let recul = k as f32 * 3.0 * e;
                let alpha = 0.45 * (1.0 - k as f32 / 6.0);
                draw_circle(px - dx * recul, py - dy * recul, (3.0 - k as f32 * 0.4).max(1.0) * e, Color::new(violet.r, violet.g, violet.b, alpha));
            }
            let pulse = 1.0 + 0.2 * (temps * 20.0).sin();
            draw_circle(px, py, 6.0 * e * pulse, Color::new(violet.r, violet.g, violet.b, 0.25));
            draw_circle(px, py, 3.5 * e, violet);
            draw_circle(px, py, 2.0 * e, rgb(240, 180, 255));
            // deux étincelles en croix qui tournent autour
            for k in 0..2 {
                let a = temps * 9.0 + k as f32 * std::f32::consts::PI;
                let (sx, sy) = (px + a.cos() * 6.0 * e, py + a.sin() * 6.0 * e);
                draw_line(sx - 1.5 * e, sy, sx + 1.5 * e, sy, 0.8 * e, rgb(255, 230, 255));
                draw_line(sx, sy - 1.5 * e, sx, sy + 1.5 * e, 0.8 * e, rgb(255, 230, 255));
            }
        }
        Tir::BouleDeFeu => {
            for k in (1..=7).rev() {
                let recul = k as f32 * 2.5 * e;
                let flamme = (temps * 30.0 + k as f32).sin() * 1.5 * e;
                let alpha = 0.7 * (1.0 - k as f32 / 8.0);
                let couleur = if k < 3 { rgb(255, 170, 50) } else { rgb(220, 70, 30) };
                draw_circle(px - dx * recul + nx * flamme, py - dy * recul + ny * flamme, (4.0 - k as f32 * 0.45).max(1.0) * e, Color::new(couleur.r, couleur.g, couleur.b, alpha));
            }
            draw_circle(px, py, 7.0 * e, Color::new(1.0, 0.45, 0.1, 0.25));
            draw_circle(px, py, 4.5 * e, rgb(225, 70, 30));
            draw_circle(px + dx * e, py + dy * e, 3.0 * e, rgb(255, 150, 40));
            draw_circle(px + dx * 1.5 * e, py + dy * 1.5 * e, 1.6 * e, rgb(255, 235, 140));
        }
        Tir::Epines => {
            // des brindilles vertes qui tombent derrière l'épine
            for k in 1..=4 {
                let recul = k as f32 * 3.5 * e;
                let tremble = (temps * 18.0 + k as f32 * 2.0).sin() * 1.5 * e;
                draw_rectangle(px - dx * recul + nx * tremble - 0.5 * e, py - dy * recul + ny * tremble - 0.5 * e, e, e, Color::new(0.35, 0.6, 0.25, 0.8 - k as f32 * 0.15));
            }
            pointe(7.0 * e, 4.0 * e, 2.2 * e, rgb(34, 70, 34));
            pointe(5.5 * e, 2.5 * e, 1.2 * e, rgb(96, 150, 62));
            draw_circle(px - dx * 2.0 * e + nx * 2.0 * e, py - dy * 2.0 * e + ny * 2.0 * e, e, rgb(140, 30, 60)); // une baie de ronce
        }
        Tir::Glace => {
            // du givre qui scintille derrière l'éclat
            for k in 1..=5 {
                let recul = k as f32 * 3.0 * e;
                let alpha = 0.8 * (1.0 - k as f32 / 6.0) * (0.6 + 0.4 * (temps * 25.0 + k as f32).sin());
                draw_rectangle(px - dx * recul - 0.5 * e, py - dy * recul - 0.5 * e, e, e, Color::new(0.85, 0.95, 1.0, alpha));
            }
            draw_circle(px, py, 6.0 * e, Color::new(0.6, 0.85, 1.0, 0.2));
            pointe(7.0 * e, 4.0 * e, 2.8 * e, rgb(120, 190, 240));
            pointe(5.0 * e, 2.0 * e, 1.4 * e, rgb(210, 240, 255));
            draw_line(px - dx * 2.0 * e, py - dy * 2.0 * e, px + dx * 5.0 * e, py + dy * 5.0 * e, 0.6 * e, WHITE);
        }
        Tir::Boulette => {
            // une petite boule verte, comme les étincelles du cochon-mouton
            let vert = rgb(150, 220, 90);
            for k in 1..=3 {
                let recul = k as f32 * 2.5 * e;
                draw_circle(px - dx * recul, py - dy * recul, (2.0 - k as f32 * 0.4) * e, Color::new(vert.r, vert.g, vert.b, 0.5 - k as f32 * 0.12));
            }
            draw_circle(px, py, 2.5 * e, rgb(70, 140, 50));
            draw_circle(px - 0.5 * e, py - 0.5 * e, 1.5 * e, vert);
        }
    }
}

/// Le jet de flammes de Brieuc : pendant la préparation, les cases du cône rougeoient
/// de plus en plus vite (pour laisser le temps d'en sortir) ; puis elles s'embrasent.
fn dessiner_souffle(souffle: &Souffle, camera: (f32, f32), temps: f32) {
    let e = ECHELLE;
    let portee = souffle.portee as i32;
    let o = souffle.origine;
    for y in o.y - portee..=o.y + portee {
        for x in o.x - portee..=o.x + portee {
            let case = Position { x, y };
            if !souffle.contient(case) {
                continue;
            }
            let (px, py) = a_l_ecran(x as f32, y as f32, camera);
            if !souffle.brule() {
                // l'alerte : un rouge qui clignote de plus en plus vite
                let avance = souffle.age / PREPARATION_SOUFFLE;
                let clignote = 0.5 + 0.5 * (temps * (8.0 + 20.0 * avance)).sin();
                draw_rectangle(px, py, TAILLE_CASE, TAILLE_CASE, Color::new(0.9, 0.15, 0.05, 0.12 + 0.18 * clignote * avance));
                draw_rectangle_lines(px + e, py + e, TAILLE_CASE - 2.0 * e, TAILLE_CASE - 2.0 * e, e, Color::new(1.0, 0.35, 0.1, 0.5 * avance));
            } else {
                // les flammes : des boules qui dansent, rouges dehors, jaunes au cœur
                let fin = 1.0 - (souffle.age - PREPARATION_SOUFFLE) / (DUREE_SOUFFLE - PREPARATION_SOUFFLE);
                let fin = fin.clamp(0.0, 1.0);
                draw_rectangle(px, py, TAILLE_CASE, TAILLE_CASE, Color::new(1.0, 0.45, 0.1, 0.25 * fin));
                for k in 0..4 {
                    let graine = k as f32 * 1.9 + x as f32 * 3.1 + y as f32 * 1.7;
                    let fx = px + TAILLE_CASE * (0.25 + 0.5 * ((graine * 7.3).sin() * 0.5 + 0.5));
                    let fy = py + TAILLE_CASE * (0.3 + 0.5 * ((graine * 3.7).cos() * 0.5 + 0.5)) - (temps * 40.0 + graine * 10.0) % (4.0 * e);
                    let danse = 1.0 + 0.25 * (temps * 24.0 + graine).sin();
                    draw_circle(fx, fy, 5.0 * e * danse, Color::new(0.85, 0.2, 0.05, 0.7 * fin));
                    draw_circle(fx, fy - e, 3.4 * e * danse, Color::new(1.0, 0.55, 0.1, 0.85 * fin));
                    draw_circle(fx, fy - 1.5 * e, 1.8 * e, Color::new(1.0, 0.9, 0.5, fin));
                }
            }
        }
    }
}

/// Un flash rouge sur les bords de l'écran quand le héros vient d'être blessé.
fn dessiner_blessure(affichage: &Affichage) {
    if affichage.age_blessure >= DUREE_BLESSURE {
        return;
    }
    let alpha = 0.35 * (1.0 - affichage.age_blessure / DUREE_BLESSURE);
    let rouge = Color::new(0.85, 0.05, 0.05, alpha);
    let (l, h) = (screen_width(), screen_height());
    let bord = 40.0;
    draw_rectangle(0.0, 0.0, l, bord, rouge);
    draw_rectangle(0.0, h - bord, l, bord, rouge);
    draw_rectangle(0.0, bord, bord, h - 2.0 * bord, rouge);
    draw_rectangle(l - bord, bord, bord, h - 2.0 * bord, rouge);
}

/// Montée de niveau : des anneaux dorés et des étincelles autour du héros,
/// et « Niveau N ! » en grand au-dessus. Le tout s'efface au bout d'un moment.
fn dessiner_montee_niveau(partie: &Partie, affichage: &Affichage) {
    if affichage.age_niveau >= DUREE_NIVEAU {
        return;
    }
    let t = affichage.age_niveau;
    let opacite = ((DUREE_NIVEAU - t) / 0.6).min(1.0);
    let or = |a: f32| Color::new(1.0, 0.84, 0.35, a * opacite);
    let (cx, cy) = centre_du_heros(partie, affichage);

    // trois anneaux qui s'élargissent l'un après l'autre
    for n in 0..3 {
        let age = t - n as f32 * 0.25;
        if (0.0..1.0).contains(&age) {
            draw_circle_lines(cx, cy, 10.0 + age * 90.0, 4.0 * (1.0 - age), or(1.0 - age));
        }
    }
    // des étincelles qui montent en tournant
    for n in 0..14 {
        let angle = n as f32 * std::f32::consts::TAU / 14.0 + t * 1.5;
        let rayon = 26.0 + 10.0 * (t * 3.0 + n as f32).sin();
        let monte = (t * 60.0 + n as f32 * 7.0) % 70.0;
        draw_circle(cx + angle.cos() * rayon, cy + 20.0 - monte, 2.5, or(1.0 - monte / 70.0));
    }

    // le texte grossit vite puis se pose au-dessus du héros
    let grossit = (t / 0.25).min(1.0);
    let taille = 30.0 + 24.0 * grossit;
    let titre = format!("Niveau {} !", partie.heros.niveau);
    let l = measure_text(&titre, None, taille as u16, 1.0).width;
    texte_ombre(&titre, cx - l / 2.0, cy - 70.0 - 20.0 * grossit, taille, or(1.0));
    let sous_titre = "+1 point de compétence (C)";
    let l = measure_text(sous_titre, None, 22, 1.0).width;
    texte_ombre(sous_titre, cx - l / 2.0, cy - 58.0, 22.0, Color::new(1.0, 1.0, 1.0, opacite));
}

/// Le viseur, sous la souris.
fn dessiner_viseur() {
    let (mx, my) = mouse_position();
    let blanc = Color::new(1.0, 1.0, 1.0, 0.85);
    draw_circle_lines(mx, my, 10.0, 2.0, Color::new(0.0, 0.0, 0.0, 0.5));
    draw_circle_lines(mx, my, 9.0, 2.0, blanc);
    for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        draw_line(mx + dx * 5.0, my + dy * 5.0, mx + dx * 13.0, my + dy * 13.0, 2.0, blanc);
    }
    draw_circle(mx, my, 1.5, blanc);
}

/// Le héros est-il blessé ? (On ne montre la barre de vie d'un mob qu'à partir de là.)
fn est_blesse(competences: &Competences) -> bool {
    competences.pv < competences.pv_max - 0.5
}

/// Une barre de vie centrée sur `cx` : verte, puis jaune, puis rouge quand la vie baisse.
fn barre_de_vie(cx: f32, y: f32, largeur: f32, competences: &Competences) {
    let part = (competences.pv / competences.pv_max.max(1.0)).clamp(0.0, 1.0);
    let x = cx - largeur / 2.0;
    let couleur = if part > 0.5 {
        rgb(90, 200, 80)
    } else if part > 0.25 {
        rgb(235, 190, 50)
    } else {
        rgb(225, 60, 50)
    };
    draw_rectangle(x - 2.0, y - 2.0, largeur + 4.0, 9.0, Color::new(0.0, 0.0, 0.0, 0.7));
    draw_rectangle(x, y, largeur, 5.0, rgb(70, 30, 30));
    draw_rectangle(x, y, largeur * part, 5.0, couleur);
    draw_rectangle(x, y, largeur * part, 1.5, Color::new(1.0, 1.0, 1.0, 0.35));
}

/// Après un coup de molette : les quatre éléments en bas de l'écran,
/// celui des sortilèges en grand. Le tout s'efface au bout d'un moment.
fn dessiner_choix_element(partie: &Partie, affichage: &Affichage) {
    if affichage.age_choix_element >= DUREE_CHOIX_ELEMENT {
        return;
    }
    let reste = DUREE_CHOIX_ELEMENT - affichage.age_choix_element;
    let opacite = (reste / 0.4).min(1.0);
    let ecart = 64.0;
    let largeur = ecart * ELEMENTS.len() as f32 + 24.0;
    let hauteur = 96.0;
    let x = (screen_width() - largeur) / 2.0;
    // au-dessus de la boîte de dialogue si elle est ouverte
    let bas = if dialogue_ouvert(affichage) { screen_height() - 136.0 - 18.0 - 12.0 } else { screen_height() - 18.0 };
    let y = bas - hauteur;
    rectangle_arrondi(x, y, largeur, hauteur, 14.0, Color::new(0.06, 0.07, 0.12, 0.8 * opacite));

    let choisi = numero_element(&partie.element_sort);
    for (i, element) in ELEMENTS.iter().enumerate() {
        let cx = x + 12.0 + ecart * (i as f32 + 0.5);
        let cy = y + 38.0;
        let (coeur, halo) = couleurs_element(element);
        let avec = |c: Color, a: f32| Color::new(c.r, c.g, c.b, a * opacite);
        if i == choisi {
            let pulse = 1.0 + 0.08 * (affichage.temps * 8.0).sin();
            draw_circle(cx, cy, 26.0 * pulse, avec(halo, 0.3));
            draw_circle(cx, cy, 18.0, avec(halo, 1.0));
            draw_circle(cx, cy, 11.0, avec(coeur, 1.0));
            draw_circle_lines(cx, cy, 21.0, 2.0, avec(WHITE, 0.9));
        } else {
            draw_circle(cx, cy, 11.0, avec(halo, 0.55));
            draw_circle(cx, cy, 6.0, avec(coeur, 0.55));
        }
    }
    let nom = format!("Sort : {}", nom_element(&partie.element_sort));
    let l = measure_text(&nom, None, 22, 1.0).width;
    texte_ombre(&nom, (screen_width() - l) / 2.0, y + hauteur - 12.0, 22.0, Color::new(1.0, 1.0, 1.0, opacite));
}
