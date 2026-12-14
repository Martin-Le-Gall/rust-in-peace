//! Carte du monde : une grille de 40 × 20 cases dessinée à la main.

use crate::mode_de_jeu::deplacement::Position;
use crate::monde::biomes::Biome;

/// Nombre de colonnes de la carte.
pub const LARGEUR: i32 = 40;
/// Nombre de lignes de la carte.
pub const HAUTEUR: i32 = 20;

/// Plan de la carte, une ligne de texte par ligne de cases.
const PLAN: &str = "\
****^*********^^***^~~~~~~~~~~~~~~~~~~~~
^*D***^*******^^***^~~~~~~~~~~~~~~~~~~~~
********^**********^~~~~~~~~~~~~~~~~~~~~
**^^****^*****^^***,~~~~~~~~~~~~~~~~~~~~
***^***************,~~~~~~~~~~~~~~~~~~~~
**^********^*******^~~~~~~~~~~~~~~~~~~~~
********^*****^****^~~~~~~~~~~~~~~~~~~~~
****************^**^~~~~~~~~~~~~~~~~~~~~
****^************^^^~~~~~,,~~~~,~~~~,~~~
^^^^^^^^^^^^^^^^^^^^,,,,,,,,,,,,,,,,,,,,
..T.....T...T......TsssssssCsssssssssssC
.TTT.T...T.........TssssssssssssssCCssss
...T.T....M....TT..TssssssssssssssssssCs
.....T.......T.....TsssssCCsssssssssssCs
....................ssssssssssssssssssss
.T..................ssssssssssssssssssss
.T......T....T....TTssssssssssssssssssss
...@.T..T.T.....T..Tssssssssssssssssssss
....T.......TT.....TssssssssssssCsssssss
.T.T.......TT..T...Tssssssssssssssssssss";

/// Terrain d'une case.
#[derive(Clone, Copy, PartialEq)]
pub enum Case {
    Herbe,
    Arbre,
    Sable,
    Cactus,
    Plage,
    Eau,
    Neige,
    Rocher,
}

/// La carte du monde et ses lieux remarquables.
pub struct Carte {
    /// Les cases, ligne par ligne : `cases[y][x]`.
    cases: Vec<Vec<Case>>,
    /// Case de départ du héros.
    pub depart: Position,
    /// Case où se tient Matteo.
    pub matteo: Position,
    /// Repaire du dragon, lieu du combat final.
    pub repaire_dragon: Position,
}

impl Carte {
    /// Construit la carte à partir du plan.
    pub fn charger() -> Self {
        let mut cases = Vec::new();
        let mut depart = Position { x: 0, y: 0 };
        let mut matteo = Position { x: 0, y: 0 };
        let mut repaire_dragon = Position { x: 0, y: 0 };

        for (y, ligne) in PLAN.lines().enumerate() {
            let mut rangee = Vec::new();
            for (x, symbole) in ligne.chars().enumerate() {
                let position = Position { x: x as i32, y: y as i32 };
                let case = match symbole {
                    '.' => Case::Herbe,
                    'T' => Case::Arbre,
                    's' => Case::Sable,
                    'C' => Case::Cactus,
                    ',' => Case::Plage,
                    '~' => Case::Eau,
                    '*' => Case::Neige,
                    '^' => Case::Rocher,
                    '@' => {
                        depart = position;
                        Case::Herbe
                    }
                    'M' => {
                        matteo = position;
                        Case::Herbe
                    }
                    'D' => {
                        repaire_dragon = position;
                        Case::Neige
                    }
                    _ => panic!("Symbole inconnu dans le plan de la carte : {}", symbole),
                };
                rangee.push(case);
            }
            cases.push(rangee);
        }

        Self { cases, depart, matteo, repaire_dragon }
    }

    /// Renvoie le terrain de la case, ou `None` si la position est hors de la carte.
    pub fn case(&self, position: Position) -> Option<Case> {
        if position.x < 0 || position.y < 0 || position.x >= LARGEUR || position.y >= HAUTEUR {
            return None;
        }
        Some(self.cases[position.y as usize][position.x as usize])
    }
}

/// Renvoie le biome d'une case, selon le quart de carte où elle se trouve.
pub fn biome_en(position: Position) -> Biome {
    let bas = position.y >= HAUTEUR / 2;
    let droite = position.x >= LARGEUR / 2;
    match (bas, droite) {
        (true, false) => Biome::Foret,
        (true, true) => Biome::Desert,
        (false, true) => Biome::Mer,
        (false, false) => Biome::Montagne,
    }
}