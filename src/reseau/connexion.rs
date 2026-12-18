//! La connexion entre deux joueurs, par le réseau (TCP), sans jamais bloquer le jeu.
//!
//! Un thread lit le réseau en continu et dépose chaque ligne reçue dans un canal ;
//! la boucle de jeu vide ce canal à chaque image, sans attendre.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;

/// Le port sur lequel l'hôte attend son invité.
pub const PORT: u16 = 7878;

/// La connexion avec l'autre joueur.
pub struct Connexion {
    /// Pour écrire à l'autre joueur.
    ecriture: TcpStream,
    /// Les lignes reçues, déposées par le thread de lecture.
    recues: Receiver<String>,
}

impl Connexion {
    /// L'invité se connecte à l'hôte (adresse : "127.0.0.1" sur le même PC, sinon l'IP de l'hôte).
    pub fn rejoindre(adresse: &str) -> Result<Connexion, String> {
        match TcpStream::connect((adresse, PORT)) {
            Ok(flux) => Connexion::depuis_flux(flux),
            Err(erreur) => Err(format!("Impossible de rejoindre {} : {}", adresse, erreur)),
        }
    }

    /// Prépare une connexion : un bout du tuyau pour écrire, l'autre donné au thread de lecture.
    fn depuis_flux(flux: TcpStream) -> Result<Connexion, String> {
        let lecture = match flux.try_clone() {
            Ok(lecture) => lecture,
            Err(erreur) => return Err(format!("Connexion inutilisable : {}", erreur)),
        };
        let (deposer, recues) = mpsc::channel();
        thread::spawn(move || {
            // ce thread lit ligne par ligne jusqu'à ce que l'autre joueur coupe la connexion
            for ligne in BufReader::new(lecture).lines() {
                match ligne {
                    Ok(ligne) => {
                        if deposer.send(ligne).is_err() {
                            return; // la partie est finie : plus personne ne lit le canal
                        }
                    }
                    Err(_) => return, // connexion coupée
                }
            }
        });
        Ok(Connexion { ecriture: flux, recues })
    }

    /// Envoie une ligne à l'autre joueur.
    pub fn envoyer(&mut self, ligne: &str) -> Result<(), String> {
        match writeln!(self.ecriture, "{}", ligne) {
            Ok(()) => Ok(()),
            Err(erreur) => Err(format!("Envoi raté : {}", erreur)),
        }
    }

    /// Les lignes arrivées depuis le dernier appel, sans attendre (souvent aucune).
    ///
    /// Renvoie une erreur quand l'autre joueur est parti et qu'il ne reste rien à lire.
    pub fn recevoir(&self) -> Result<Vec<String>, String> {
        let mut lignes = Vec::new();
        loop {
            match self.recues.try_recv() {
                Ok(ligne) => lignes.push(ligne),
                Err(TryRecvError::Empty) => return Ok(lignes),
                Err(TryRecvError::Disconnected) => {
                    if lignes.is_empty() {
                        return Err(String::from("L'autre joueur s'est déconnecté."));
                    }
                    return Ok(lignes); // on donne d'abord les dernières lignes reçues
                }
            }
        }
    }
}

/// L'hôte qui attend son invité, sans bloquer le jeu : un thread attend la connexion.
pub struct Attente {
    arrivee: Receiver<Result<TcpStream, String>>,
}

impl Attente {
    /// Ouvre le port. Erreur tout de suite si c'est impossible (port déjà pris...).
    pub fn ouvrir() -> Result<Attente, String> {
        let ecoute = match TcpListener::bind(("0.0.0.0", PORT)) {
            Ok(ecoute) => ecoute,
            Err(erreur) => return Err(format!("Impossible d'ouvrir le port {} : {}", PORT, erreur)),
        };
        let (prevenir, arrivee) = mpsc::channel();
        thread::spawn(move || {
            let resultat = match ecoute.accept() {
                Ok((flux, _adresse)) => Ok(flux),
                Err(erreur) => Err(format!("L'invité n'a pas pu se connecter : {}", erreur)),
            };
            let _ = prevenir.send(resultat);
        });
        Ok(Attente { arrivee })
    }

    /// L'invité est-il arrivé ? `None` : pas encore (on réessaiera à l'image suivante).
    pub fn invite_arrive(&self) -> Option<Result<Connexion, String>> {
        match self.arrivee.try_recv() {
            Ok(Ok(flux)) => Some(Connexion::depuis_flux(flux)),
            Ok(Err(erreur)) => Some(Err(erreur)),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err(String::from("L'attente s'est arrêtée."))),
        }
    }
}