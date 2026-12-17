//! L'intérieur des tours de boss : une petite carte à part, la même pour les deux tours.
//!
//! `X` rempart, `+` dalle, `t` tapis rouge, `Q` trône, `i` torche, `E` porte de sortie.

use crate::mode_de_jeu::deplacement::Position;

/// Le plan de la salle du boss (15 × 11 cases).
pub const SALLE_DU_BOSS: &str = "\
XXXXXXXXXXXXXXX
Xi++++tQt++++iX
X+++++ttt+++++X
X++X++ttt++X++X
X+++++ttt+++++X
X+++++ttt+++++X
X+++++ttt+++++X
X++X++ttt++X++X
X+++++ttt+++++X
Xi++++ttt++++iX
XXXXXXXEXXXXXXX";

/// Le nom de chaque tour de boss, dans l'ordre de `Carte::tours` (forêt, montagne, mer).
pub const NOMS_DES_TOURS: [&str; 3] = ["Tour des Ronces", "Tour du Givre", "Tour des Marées"];

/// Où arrive le héros en entrant : juste au-dessus de la porte.
pub const ARRIVEE: Position = Position { x: 7, y: 9 };
/// Où attend le boss, devant son trône.
pub const PLACE_DU_BOSS: Position = Position { x: 7, y: 3 };
