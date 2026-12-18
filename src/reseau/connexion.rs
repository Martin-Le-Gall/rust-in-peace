//! La connexion entre deux joueurs, par le réseau (TCP), sans jamais bloquer le jeu.
//!
//! Un thread lit le réseau en continu et dépose chaque ligne reçue dans un canal ;
//! la boucle de jeu vide ce canal à chaque image, sans attendre.

use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::net::{IpAddr, Shutdown, TcpListener, TcpStream, ToSocketAddrs, UdpSocket};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
use std::time::Duration;

/// Le port sur lequel l'hôte attend son invité.
pub const PORT: u16 = 7878;
/// Au bout de ce temps sans réponse, on abandonne la connexion (ou l'envoi).
const DELAI_MAX: Duration = Duration::from_secs(3);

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
        let mut destinations = match (adresse, PORT).to_socket_addrs() {
            Ok(destinations) => destinations,
            Err(_) => return Err(format!("« {} » n'est pas une adresse valable.", adresse)),
        };
        let destination = match destinations.next() {
            Some(destination) => destination,
            None => return Err(format!("« {} » ne mène nulle part.", adresse)),
        };
        match TcpStream::connect_timeout(&destination, DELAI_MAX) {
            Ok(flux) => Connexion::depuis_flux(flux),
            Err(erreur) => Err(format!("Impossible de rejoindre {} : {}", adresse, erreur)),
        }
    }

    /// Prépare une connexion : un bout du tuyau pour écrire, l'autre donné au thread de lecture.
    pub fn depuis_flux(flux: TcpStream) -> Result<Connexion, String> {
        // envoyer tout de suite (même une petite ligne), et ne jamais figer le jeu si l'autre ne lit plus
        let reglages = flux.set_nonblocking(false).and(flux.set_nodelay(true)).and(flux.set_write_timeout(Some(DELAI_MAX)));
        if let Err(erreur) = reglages {
            return Err(format!("Connexion inutilisable : {}", erreur));
        }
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
        // la ligne part en un seul morceau, avec son retour à la ligne
        match self.ecriture.write_all(format!("{}\n", ligne).as_bytes()) {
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

/// Quand la connexion n'est plus utilisée, on raccroche : l'autre joueur est prévenu
/// et le thread de lecture s'arrête.
impl Drop for Connexion {
    fn drop(&mut self) {
        let _ = self.ecriture.shutdown(Shutdown::Both);
    }
}

/// L'hôte qui attend son invité, sans bloquer le jeu : on regarde à chaque image s'il est là.
/// Le port se referme tout seul quand on abandonne l'attente.
pub struct Attente {
    ecoute: TcpListener,
}

impl Attente {
    /// Ouvre le port. Erreur tout de suite si c'est impossible (port déjà pris...).
    pub fn ouvrir() -> Result<Attente, String> {
        let ecoute = match TcpListener::bind(("0.0.0.0", PORT)) {
            Ok(ecoute) => ecoute,
            Err(erreur) => return Err(format!("Impossible d'ouvrir le port {} : {}", PORT, erreur)),
        };
        match ecoute.set_nonblocking(true) {
            Ok(()) => Ok(Attente { ecoute }),
            Err(erreur) => Err(format!("Impossible d'attendre un joueur : {}", erreur)),
        }
    }

    /// Quelqu'un est-il arrivé ? `None` : pas encore (on réessaiera à l'image suivante).
    pub fn invite_arrive(&self) -> Option<Result<Connexion, String>> {
        match self.ecoute.accept() {
            Ok((flux, _adresse)) => Some(Connexion::depuis_flux(flux)),
            Err(erreur) if erreur.kind() == ErrorKind::WouldBlock => None, // personne pour l'instant
            Err(erreur) => Some(Err(format!("L'invité n'a pas pu se connecter : {}", erreur))),
        }
    }
}

/// L'adresse de cet ordinateur sur le réseau local, à donner à l'invité.
///
/// On prépare un envoi vers Internet (sans rien envoyer) : le système choisit alors
/// la bonne carte réseau, et on lit son adresse.
pub fn mon_adresse() -> Option<IpAddr> {
    let prise = UdpSocket::bind("0.0.0.0:0").ok()?;
    prise.connect("8.8.8.8:80").ok()?;
    Some(prise.local_addr().ok()?.ip())
}
