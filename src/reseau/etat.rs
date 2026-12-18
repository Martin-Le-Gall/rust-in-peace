use std::str::FromStr;

use crate::arsenal::elements::Element;
use crate::arsenal::objets::Caracteristique;
use crate::fonctionnement::sauvegarde::{lire_element, lire_heros, texte_element, texte_heros};
use crate::mode_de_jeu::combat::{Coup, CoupArme, Projectile, Sort, Souffle, Tir};
use crate::mode_de_jeu::deplacement::Position;
use crate::mode_de_jeu::parties::{Compagnon, Lieu, Partie, Personnage, Poursuite};
use crate::monde::biomes::Biome;
use crate::monde::interieurs::NOMS_DES_TOURS;
use crate::personnages::animaux::{Animal, Espece};
use crate::personnages::heros::{Bonus, Heros, Monture};
use crate::personnages::monstre::{Monstre, TypeMonstre};
use crate::personnages::pnj::{Pnj, SituationMatteo, SITUATIONS_MATTEO};

/// L'état du jeu chez l'hôte, en une seule ligne.
pub fn etat_en_texte(partie: &Partie) -> String {
    let mut morceaux = vec![match partie.lieu() {
        Lieu::Monde => String::from("LIEU MONDE"),
        Lieu::Tour(numero) => format!("LIEU TOUR {}", numero),
        Lieu::Arene => String::from("LIEU ARENE"),
        Lieu::Maison(numero) => format!("LIEU MAISON {}", numero),
    }];
    morceaux.push(joueur_en_texte("AUTRE", partie.personnage, &partie.heros, partie.recharge_heros, &partie.element_sort));
    if let Some(c) = &partie.compagnon {
        morceaux.push(joueur_en_texte("MOI", c.personnage, &c.heros, c.recharge, &c.element_sort));
    }
    morceaux.push(format!("BOSS {} {} {}", partie.boss.competences.pv, partie.boss.position.x, partie.boss.position.y));
    for monstre in &partie.monstres {
        let p = monstre.position;
        let nom = type_en_texte(&monstre.type_monstre);
        morceaux.push(format!("MONSTRE {} {} {} {} {} {}", nom, biome_en_texte(monstre.biome), p.x, p.y, monstre.competences.pv, monstre.recharge));
    }
    for animal in &partie.animaux {
        let p = animal.position;
        let pv = match &animal.competences {
            Some(c) => c.pv,
            None => 0.0,
        };
        morceaux.push(format!("ANIMAL {} {} {} {}", espece_en_texte(&animal.espece), p.x, p.y, pv));
    }
    for pnj in &partie.pnjs {
        if let Some(situation) = situation_de(pnj) {
            morceaux.push(format!("PNJ {} {} {}", situation_en_texte(situation), pnj.position.x, pnj.position.y));
        }
    }
    if let Some(poursuite) = partie.poursuite() {
        let mut texte = format!("POURSUITE {} {}", espece_en_texte(&poursuite.poursuivant), poursuite.pas());
        for case in poursuite.chemin() {
            texte += &format!(" {} {}", case.x, case.y);
        }
        morceaux.push(texte);
    }
    for s in &partie.sorts {
        morceaux.push(format!("SORT {} {} {} {} {}", s.x, s.y, s.dx, s.dy, texte_element(&s.element)));
    }
    for p in &partie.projectiles {
        morceaux.push(format!("TIR {} {} {} {} {}", p.x, p.y, p.dx, p.dy, tir_en_texte(p.tir)));
    }
    for c in &partie.coups_armes {
        morceaux.push(format!("COUP {} {} {} {} {} {}", c.de.x, c.de.y, c.cible.x, c.cible.y, coup_en_texte(c.coup), c.age));
    }
    if let Some(s) = &partie.souffle {
        morceaux.push(format!("SOUFFLE {} {} {} {} {} {}", s.origine.x, s.origine.y, s.dx, s.dy, s.portee, s.age));
    }
    morceaux.join(";")
}

/// Un héros : qui c'est, sa recharge, son élément, ses bonus, sa monture, et toute sa progression.
fn joueur_en_texte(role: &str, personnage: Personnage, heros: &Heros, recharge: f32, element: &Element) -> String {
    let monture = match &heros.monture {
        None => "A_PIED",
        Some(Monture::Mathis(_)) => "MATHIS",
        Some(Monture::Animal(animal)) => espece_en_texte(&animal.espece),
    };
    let mut bonus = Vec::new();
    for b in &heros.bonus {
        bonus.push(format!("{}:{}:{}", caracteristique_en_texte(b.caracteristique), b.valeur, b.reste));
    }
    let bonus = if bonus.is_empty() { String::from("AUCUN") } else { bonus.join(",") };
    format!("{} {} {} {} {} {} {}", role, personnage_en_texte(personnage), recharge, texte_element(element), bonus, monture, heros_en_une_ligne(heros))
}

/// La progression d'un héros (la même que dans sa sauvegarde), sans retour à la ligne.
pub fn heros_en_une_ligne(heros: &Heros) -> String {
    texte_heros(heros, heros.position, heros.competences.pv).trim().replace('\n', "|")
}

/// Relit un héros écrit par `heros_en_une_ligne`.
pub fn heros_depuis_une_ligne(personnage: Personnage, texte: &str) -> Result<Heros, String> {
    let mut heros = Heros::new(personnage.nom(), Element::Feu, Position { x: 0, y: 0 });
    lire_heros(&texte.replace('|', "\n"), &mut heros)?;
    if !heros.competences.pv.is_finite() || !heros.competences.pv_max.is_finite() {
        return Err(String::from("Héros illisible : ses PV ne sont pas des nombres."));
    }
    Ok(heros)
}

/// La situation d'un Matteo, retrouvée grâce à ses répliques.
fn situation_de(pnj: &Pnj) -> Option<SituationMatteo> {
    SITUATIONS_MATTEO.into_iter().find(|situation| pnj.messages == situation.messages())
}

struct Joueur {
    personnage: Personnage,
    heros: Heros,
    recharge: f32,
    element_sort: Element,
}

/// Met à jour la partie de l'invité avec l'état reçu de l'hôte.
pub fn appliquer_etat(partie: &mut Partie, ligne: &str) -> Result<(), String> {
    let mut lieu = Lieu::Monde;
    let mut moi = None;
    let mut autre = None;
    let mut pv_boss = partie.boss.competences.pv;
    let mut place_boss = partie.boss.position;
    let mut monstres = Vec::new();
    let mut animaux = Vec::new();
    let mut pnjs = Vec::new();
    let mut poursuite = None;
    let mut sorts = Vec::new();
    let mut projectiles = Vec::new();
    let mut coups = Vec::new();
    let mut souffle = None;

    for morceau in ligne.trim().split(';') {
        let mots: Vec<&str> = morceau.split(' ').collect();
        match mots.as_slice() {
            ["LIEU", "MONDE"] => lieu = Lieu::Monde,
            ["LIEU", "ARENE"] => lieu = Lieu::Arene,
            ["LIEU", "TOUR", numero] => {
                let numero: usize = nombre(numero)?;
                if numero >= NOMS_DES_TOURS.len() {
                    return Err(format!("Tour inconnue : {}", numero));
                }
                lieu = Lieu::Tour(numero);
            }
            ["LIEU", "MAISON", numero] => {
                let numero: usize = nombre(numero)?;
                if numero >= partie.carte.maisons.len() {
                    return Err(format!("Maison inconnue : {}", numero));
                }
                lieu = Lieu::Maison(numero);
            }
            ["MOI", reste @ ..] => moi = Some(texte_en_joueur(reste)?),
            ["AUTRE", reste @ ..] => autre = Some(texte_en_joueur(reste)?),
            ["BOSS", pv, x, y] => {
                pv_boss = nombre(pv)?;
                place_boss = position(x, y)?;
            }
            ["MONSTRE", nom, biome, x, y, pv, recharge] => {
                let mut monstre = Monstre::new(texte_en_type(nom)?, texte_en_biome(biome)?, position(x, y)?);
                monstre.competences.pv = nombre(pv)?;
                monstre.recharge = nombre(recharge)?;
                monstres.push(monstre);
            }
            ["ANIMAL", espece, x, y, pv] => {
                let mut animal = Animal::new(texte_en_espece(espece)?, position(x, y)?);
                if let Some(c) = &mut animal.competences {
                    c.pv = nombre(pv)?;
                }
                animaux.push(animal);
            }
            ["PNJ", situation, x, y] => pnjs.push(Pnj::matteo(texte_en_situation(situation)?, position(x, y)?)),
            ["POURSUITE", espece, pas, cases @ ..] => {
                let mut chemin = Vec::new();
                for case in cases.chunks(2) {
                    match case {
                        [x, y] => chemin.push(position(x, y)?),
                        _ => return Err(String::from("Chemin de Matteo incomplet.")),
                    }
                }
                poursuite = Poursuite::en_cours(chemin, nombre(pas)?, texte_en_espece(espece)?);
            }
            ["SORT", x, y, dx, dy, element] => {
                sorts.push(Sort::a_dessiner(nombre(x)?, nombre(y)?, nombre(dx)?, nombre(dy)?, lire_element(element)?, partie.personnage));
            }
            ["TIR", x, y, dx, dy, tir] => {
                projectiles.push(Projectile::a_dessiner(nombre(x)?, nombre(y)?, nombre(dx)?, nombre(dy)?, texte_en_tir(tir)?));
            }
            ["COUP", x, y, cible_x, cible_y, coup, age] => {
                coups.push(CoupArme::a_dessiner(position(x, y)?, position(cible_x, cible_y)?, texte_en_coup(coup)?, nombre(age)?));
            }
            ["SOUFFLE", x, y, dx, dy, portee, age] => {
                souffle = Some(Souffle::a_dessiner(position(x, y)?, nombre(dx)?, nombre(dy)?, nombre(portee)?, nombre(age)?));
            }
            _ => return Err(format!("Morceau d'état inconnu : « {} »", morceau)),
        }
    }
    let (moi, autre) = match (moi, autre) {
        (Some(moi), Some(autre)) => (moi, autre),
        _ => return Err(String::from("L'état reçu ne contient pas les deux héros.")),
    };

    partie.personnage = moi.personnage;
    partie.heros = moi.heros;
    partie.recharge_heros = moi.recharge;
    partie.element_sort = moi.element_sort;
    partie.compagnon = Some(Compagnon::new(autre.personnage, autre.heros));
    partie.boss.competences.pv = pv_boss;
    partie.boss.position = place_boss;
    partie.installer(lieu, monstres, animaux, pnjs, poursuite);
    partie.sorts = sorts;
    partie.projectiles = projectiles;
    partie.coups_armes = coups;
    partie.souffle = souffle;
    Ok(())
}

/// Lit un joueur écrit par `joueur_en_texte` (sans le mot MOI ou AUTRE du début).
fn texte_en_joueur(mots: &[&str]) -> Result<Joueur, String> {
    let (personnage, recharge, element, bonus, monture, progression) = match mots {
        [personnage, recharge, element, bonus, monture, progression] => (personnage, recharge, element, bonus, monture, progression),
        _ => return Err(format!("Héros mal écrit : « {} »", mots.join(" "))),
    };
    let personnage = texte_en_personnage(personnage)?;
    let mut heros = heros_depuis_une_ligne(personnage, progression)?;
    heros.monture = match *monture {
        "A_PIED" => None,
        "MATHIS" => Some(Monture::Mathis(Monstre::new(TypeMonstre::Mathis, Biome::Mer, heros.position))),
        espece => Some(Monture::Animal(Animal::new(texte_en_espece(espece)?, heros.position))),
    };
    if *bonus != "AUCUN" {
        for un_bonus in bonus.split(',') {
            let morceaux: Vec<&str> = un_bonus.split(':').collect();
            match morceaux.as_slice() {
                [nom, valeur, reste] => {
                    heros.bonus.push(Bonus { caracteristique: texte_en_caracteristique(nom)?, valeur: nombre(valeur)?, reste: nombre(reste)? });
                }
                _ => return Err(format!("Bonus mal écrit : « {} »", un_bonus)),
            }
        }
    }
    Ok(Joueur { personnage, heros, recharge: nombre(recharge)?, element_sort: lire_element(element)? })
}

/// Lit un nombre de n'importe quel type (entier ou à virgule).
pub fn nombre<T: FromStr>(mot: &str) -> Result<T, String> {
    match mot.parse::<T>() {
        Ok(n) => Ok(n),
        Err(_) => Err(format!("« {} » n'est pas un nombre", mot)),
    }
}

/// Lit une position écrite en deux nombres.
pub fn position(x: &str, y: &str) -> Result<Position, String> {
    Ok(Position { x: nombre(x)?, y: nombre(y)? })
}

/// Le texte qui représente : personnage.
pub fn personnage_en_texte(personnage: Personnage) -> &'static str {
    match personnage {
        Personnage::Dimitri => "DIMITRI",
        Personnage::Hugo => "HUGO",
        Personnage::Martin => "MARTIN",
    }
}

/// Relit le texte qui représente : personnage.
pub fn texte_en_personnage(mot: &str) -> Result<Personnage, String> {
    match mot {
        "DIMITRI" => Ok(Personnage::Dimitri),
        "HUGO" => Ok(Personnage::Hugo),
        "MARTIN" => Ok(Personnage::Martin),
        _ => Err(format!("Personnage inconnu : « {} »", mot)),
    }
}

/// Le texte qui représente : biome.
fn biome_en_texte(biome: Biome) -> &'static str {
    match biome {
        Biome::Foret => "FORET",
        Biome::Desert => "DESERT",
        Biome::Mer => "MER",
        Biome::Montagne => "MONTAGNE",
    }
}

/// Relit le texte qui représente : biome.
fn texte_en_biome(mot: &str) -> Result<Biome, String> {
    match mot {
        "FORET" => Ok(Biome::Foret),
        "DESERT" => Ok(Biome::Desert),
        "MER" => Ok(Biome::Mer),
        "MONTAGNE" => Ok(Biome::Montagne),
        _ => Err(format!("Biome inconnu : « {} »", mot)),
    }
}

/// Le texte qui représente : type de monstre.
fn type_en_texte(type_monstre: &TypeMonstre) -> &'static str {
    match type_monstre {
        TypeMonstre::Gobelin => "GOBELIN",
        TypeMonstre::Geant => "GEANT",
        TypeMonstre::Sorciere => "SORCIERE",
        TypeMonstre::Squelette => "SQUELETTE",
        TypeMonstre::Dragon => "DRAGON",
        TypeMonstre::Mathis => "MATHIS",
        TypeMonstre::Maelys => "MAELYS",
        TypeMonstre::Pimprenelle => "PIMPRENELLE",
        TypeMonstre::CochonMouton => "COCHON_MOUTON",
    }
}

/// Relit le texte qui représente : type de monstre.
fn texte_en_type(mot: &str) -> Result<TypeMonstre, String> {
    match mot {
        "GOBELIN" => Ok(TypeMonstre::Gobelin),
        "GEANT" => Ok(TypeMonstre::Geant),
        "SORCIERE" => Ok(TypeMonstre::Sorciere),
        "SQUELETTE" => Ok(TypeMonstre::Squelette),
        "DRAGON" => Ok(TypeMonstre::Dragon),
        "MATHIS" => Ok(TypeMonstre::Mathis),
        "MAELYS" => Ok(TypeMonstre::Maelys),
        "PIMPRENELLE" => Ok(TypeMonstre::Pimprenelle),
        "COCHON_MOUTON" => Ok(TypeMonstre::CochonMouton),
        _ => Err(format!("TypeMonstre inconnu : « {} »", mot)),
    }
}

/// Le texte qui représente : espèce.
fn espece_en_texte(espece: &Espece) -> &'static str {
    match espece {
        Espece::Cheval => "CHEVAL",
        Espece::Vache => "VACHE",
        Espece::Cochon => "COCHON",
        Espece::Loup => "LOUP",
        Espece::Mouton => "MOUTON",
        Espece::Elephant => "ELEPHANT",
        Espece::Lion => "LION",
        Espece::Girafe => "GIRAFE",
        Espece::Zebre => "ZEBRE",
        Espece::Dauphin => "DAUPHIN",
        Espece::CrabeGeant => "CRABE_GEANT",
        Espece::Baleine => "BALEINE",
        Espece::Poisson => "POISSON",
        Espece::Requin => "REQUIN",
        Espece::Cerf => "CERF",
        Espece::Ours => "OURS",
        Espece::Pingouin => "PINGOUIN",
        Espece::Lynx => "LYNX",
    }
}

/// Relit le texte qui représente : espèce.
fn texte_en_espece(mot: &str) -> Result<Espece, String> {
    match mot {
        "CHEVAL" => Ok(Espece::Cheval),
        "VACHE" => Ok(Espece::Vache),
        "COCHON" => Ok(Espece::Cochon),
        "LOUP" => Ok(Espece::Loup),
        "MOUTON" => Ok(Espece::Mouton),
        "ELEPHANT" => Ok(Espece::Elephant),
        "LION" => Ok(Espece::Lion),
        "GIRAFE" => Ok(Espece::Girafe),
        "ZEBRE" => Ok(Espece::Zebre),
        "DAUPHIN" => Ok(Espece::Dauphin),
        "CRABE_GEANT" => Ok(Espece::CrabeGeant),
        "BALEINE" => Ok(Espece::Baleine),
        "POISSON" => Ok(Espece::Poisson),
        "REQUIN" => Ok(Espece::Requin),
        "CERF" => Ok(Espece::Cerf),
        "OURS" => Ok(Espece::Ours),
        "PINGOUIN" => Ok(Espece::Pingouin),
        "LYNX" => Ok(Espece::Lynx),
        _ => Err(format!("Espece inconnu : « {} »", mot)),
    }
}

/// Le texte qui représente : situation de Matteo.
fn situation_en_texte(situation: SituationMatteo) -> &'static str {
    match situation {
        SituationMatteo::CoinceDansUnArbre => "ARBRE",
        SituationMatteo::VendeurDeCailloux => "CAILLOUX",
        SituationMatteo::DuelAvecUnPingouin => "PINGOUIN",
        SituationMatteo::PerduDansLeDesert => "DESERT",
        SituationMatteo::SurUneBaleine => "BALEINE",
        SituationMatteo::PoursuiviParUnAnimal => "POURSUITE",
    }
}

/// Relit le texte qui représente : situation de Matteo.
fn texte_en_situation(mot: &str) -> Result<SituationMatteo, String> {
    match mot {
        "ARBRE" => Ok(SituationMatteo::CoinceDansUnArbre),
        "CAILLOUX" => Ok(SituationMatteo::VendeurDeCailloux),
        "PINGOUIN" => Ok(SituationMatteo::DuelAvecUnPingouin),
        "DESERT" => Ok(SituationMatteo::PerduDansLeDesert),
        "BALEINE" => Ok(SituationMatteo::SurUneBaleine),
        "POURSUITE" => Ok(SituationMatteo::PoursuiviParUnAnimal),
        _ => Err(format!("SituationMatteo inconnu : « {} »", mot)),
    }
}

/// Le texte qui représente : caractéristique.
fn caracteristique_en_texte(caracteristique: Caracteristique) -> &'static str {
    match caracteristique {
        Caracteristique::Force => "FORCE",
        Caracteristique::Defense => "DEFENSE",
        Caracteristique::Vitesse => "VITESSE",
    }
}

/// Relit le texte qui représente : caractéristique.
fn texte_en_caracteristique(mot: &str) -> Result<Caracteristique, String> {
    match mot {
        "FORCE" => Ok(Caracteristique::Force),
        "DEFENSE" => Ok(Caracteristique::Defense),
        "VITESSE" => Ok(Caracteristique::Vitesse),
        _ => Err(format!("Caracteristique inconnu : « {} »", mot)),
    }
}

/// Le texte qui représente : coup.
pub fn coup_en_texte(coup: Coup) -> &'static str {
    match coup {
        Coup::Lame => "LAME",
        Coup::Massue => "MASSUE",
        Coup::Griffes => "GRIFFES",
        Coup::Crocs => "CROCS",
        Coup::Poing => "POING",
    }
}

/// Relit le texte qui représente : coup.
pub fn texte_en_coup(mot: &str) -> Result<Coup, String> {
    match mot {
        "LAME" => Ok(Coup::Lame),
        "MASSUE" => Ok(Coup::Massue),
        "GRIFFES" => Ok(Coup::Griffes),
        "CROCS" => Ok(Coup::Crocs),
        "POING" => Ok(Coup::Poing),
        _ => Err(format!("Coup inconnu : « {} »", mot)),
    }
}

/// Le texte qui représente : tir.
fn tir_en_texte(tir: Tir) -> &'static str {
    match tir {
        Tir::BouleMagique => "BOULE_MAGIQUE",
        Tir::BouleDeFeu => "BOULE_DE_FEU",
        Tir::Epines => "EPINES",
        Tir::Glace => "GLACE",
        Tir::Boulette => "BOULETTE",
    }
}

/// Relit le texte qui représente : tir.
fn texte_en_tir(mot: &str) -> Result<Tir, String> {
    match mot {
        "BOULE_MAGIQUE" => Ok(Tir::BouleMagique),
        "BOULE_DE_FEU" => Ok(Tir::BouleDeFeu),
        "EPINES" => Ok(Tir::Epines),
        "GLACE" => Ok(Tir::Glace),
        "BOULETTE" => Ok(Tir::Boulette),
        _ => Err(format!("Tir inconnu : « {} »", mot)),
    }
}
