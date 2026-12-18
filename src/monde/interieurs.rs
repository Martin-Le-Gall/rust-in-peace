use crate::mode_de_jeu::deplacement::Position;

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

pub const NOMS_DES_TOURS: [&str; 3] = ["Tour des Ronces", "Tour du Givre", "Tour des Marées"];

pub const ARRIVEE: Position = Position { x: 7, y: 9 };
pub const PLACE_DU_BOSS: Position = Position { x: 7, y: 3 };
pub const PLACE_DU_COCHON_MOUTON: Position = Position { x: 9, y: 3 };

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

pub const NOM_ARENE: &str = "Arène de l'ESEO";
pub const ARRIVEE_ARENE: Position = Position { x: 8, y: 11 };
pub const PLACE_DU_SEIGNEUR: Position = Position { x: 8, y: 4 };
