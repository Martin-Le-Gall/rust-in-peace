//! L'intérieur des tours de boss (une petite carte à part, la même pour les trois tours)
//! et celui de l'arène finale de l'ESEO.
//!
//! `X` rempart, `+` dalle, `t` tapis rouge, `Q` trône, `i` torche, `E` porte de sortie, `L` lave.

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
/// Le cochon-mouton, à droite de Pimprenelle.
pub const PLACE_DU_COCHON_MOUTON: Position = Position { x: 9, y: 3 };

/// L'arène finale, dans le bâtiment rond de l'ESEO (17 × 13 cases) : un cercle de dalles
/// au milieu d'un bassin de lave. Brieuc attend devant son trône.
pub const ARENE_FINALE: &str = "\
XXXXXXXXXXXXXXXXX
XiLLLL+++++LLLLiX
XLLLL+++Q+++LLLLX
XLLL+++++++++LLLX
XLL+++++++++++LLX
XLL+++++++++++LLX
XLL+++++++++++LLX
XLL+++++++++++LLX
XLL+++++++++++LLX
XLLL+++++++++LLLX
XLLLL+++++++LLLLX
XiLLLL+++++LLLLiX
XXXXXXXXEXXXXXXXX";

/// Le nom de l'arène finale.
pub const NOM_ARENE: &str = "Arène de l'ESEO";
/// Où arrive le héros en entrant dans l'arène : juste au-dessus de la porte.
pub const ARRIVEE_ARENE: Position = Position { x: 8, y: 11 };
/// Où attend Brieuc, devant son trône.
pub const PLACE_DE_BRIEUC: Position = Position { x: 8, y: 4 };
