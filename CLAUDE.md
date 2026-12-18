# Rust in Peace

RPG en Rust (macroquad 0.4, édition 2024) de Martin et Hugo, pour le cours ESEO
« Programmation sûre et efficace ». Deux modes : fenêtre graphique (pixel art vu de dessus)
et terminal.

## Comment travailler ici

- Martin débute en Rust : explique en français, avec le tutoiement, par petites étapes. Cite le
  cours (« Ch.X – Titre ») et signale toute notion hors cours par « Nouveauté ».
- Ne modifie pas le code sans en parler d'abord, sauf si Martin demande explicitement de tout faire.
- Hugo écrit `arsenal/*`, `personnages/{animaux, heros, monstre, pnj}.rs` : préviens Martin
  quand tu touches à ces fichiers, pour qu'il le dise à Hugo.
- Après chaque étape : `cargo check`, puis `cargo clippy`, `cargo run`.

## Règles du code

1. La logique est séparée de l'affichage. Seuls `graphique.rs`, le dossier `graphique/` et
   `asset.rs` parlent en pixels.
2. Les touches du clavier deviennent une `enum Action`, et chaque action renvoie un `Evenement`.
3. Les positions se comptent en cases (`Position { x, y }`).
4. Chaque information vit à un seul endroit.
5. On utilise `Result` et `Option` (pas de `unwrap` sur des données du joueur), `&` pour lire,
   `&mut` pour modifier.
6. On met `pub` seulement quand c'est nécessaire.
7. Les noms sont en français, sans accents. Une seule ligne de commentaire par fonction, rien d'autre.
8. Pas de sur-architecture.
9. On évite `_ =>` sur les enums du jeu : le compilateur doit signaler chaque `match` à compléter.
10. Clippy : `too_many_arguments` et `collapsible_if` sont autorisés dans `main.rs`.
    Il ne reste aucun autre avertissement.

## État d'avancement

Ce qui est fait :

- **Carte du monde :** 500 × 272 cases, 4 biomes, villages, 357 maisons tirées de modèles
  (`Modele`). Les mobs se déplacent au hasard sans quitter leur biome.
- **Intérieur des maisons :** on entre dans chaque maison en montant (Z) sur sa porte (`Modele::porte`, deux
  battants pour la grange). C'est `Lieu::Maison(n)` : une seule pièce pour toutes (`INTERIEUR_MAISON` dans
  `carte.rs`), et on ressort devant la maison `n`. On n'y entre pas sur une monture.
- **Tours de boss :** une par biome. `Lieu::Tour(0)` est la Tour des Ronces (forêt),
  `Tour(1)` la Tour du Givre (montagne), `Tour(2)` la Tour des Marées (dans la mer, avec un ponton :
  on y va à dos de dauphin). Leur salle est une carte à part, `monde/interieurs.rs`. Chaque lieu a ses propres monstres, animaux et PNJ : on les échange avec
  `std::mem::swap` en changeant de lieu.
  Chaque tour a deux donjons côte à côte, donc deux portes, qui mènent à la même salle.
- **Déplacement des méchants** (`deplacement.rs`, un pas au plus toutes les 0,45 s) : ceux qui frappent de près
  viennent au contact ; les tireurs reculent à moins de 3 cases et s'approchent s'ils sont hors de portée. Dans le
  monde ils voient le héros à 7 cases ; dans les salles, toujours, et ils laissent la sortie libre. Le boss
  final avance une fois sur deux.
- **Butin :** un ennemi vaincu laisse un objet au hasard une fois sur 20 (`CHANCE_DE_BUTIN` dans `combat.rs`,
  liste dans `Objet::butins_possibles`) ; il va dans le sac de celui qui porte le dernier coup, s'il y a de la place.
- **Armures visibles :** `tenue()` dans `graphique/personnages.rs` superpose au héros les pièces qu'il porte.
- **Montures :** animaux chevauchables. Il y a aussi le bug volontaire qui permet de monter sur Mathis.
- **Sauvegarde :** un fichier texte par héros dans `sauvegardes/`. Elle garde la position, le niveau,
  l'xp, les stats et l'inventaire. Si le héros est dans une tour ou une maison, on enregistre la case devant sa porte.
- **Multijoueur coopératif :** deux joueurs, port TCP 7878 (« Créer un jeu » / « Rejoindre un jeu »).
  L'hôte fait tourner tout le jeu ; l'invité envoie ses actions et reçoit l'état en une ligne de texte.
  `partie.heros` est toujours le héros du joueur local, l'autre est `partie.compagnon` ; pour agir à sa
  place, on appelle `changer_de_point_de_vue()` avant et après. Les deux changent de lieu ensemble, et
  partagent l'xp à moins de 20 cases. Une nouvelle `Action` se traduit dans `protocole.rs`, un nouveau
  monstre ou animal dans `etat.rs`.

Ce qui reste à faire :

- Sauvegarder la monture.

## Personnages

| Qui | Où | Notes |
|-----|----|-------|
| Dimitri, Hugo, Martin | départs : la forêt en (160, 114), Soulaire, Corné | les trois héros jouables : Le Chevalier, Le Chasseur, Le Magicien |
| Matteo | un peu partout | PNJ loufoque qui surgit près du héros à chaque changement de biome et toutes les minutes ; parfois poursuivi par un animal |
| Seigneur de l'ESEO | `Lieu::Arene`, en (8, 4) ; l'arène est dans la citadelle de l'ESEO | boss final (`personnages/boss.rs`, `Boss::seigneur`) : PV 600, Force 160, Portée 3, Régén 5, Défense 35, Vitesse 70, XP 500, élément Feu ; « Souffle de feu » (portée 3) et « Poing de fer » (portée 1, plus fort) ; il vole et crache du feu |
| Maëlys | `Lieu::Tour(0)` (forêt), en (7, 3) | `TypeMonstre::Maelys`, sorcière des ronces : PV 260, Force 80, Portée 4, Régén 3, Défense 15, Vitesse 85, XP 150 ; longs cheveux bruns, cape verte, orbe ; image `assets/monstres/maelys.png` (2 × 28 × 36 px ; la 2e image quand elle attaque) et portrait `assets/portraits/maelys.png` (18 × 18) |
| Pimprenelle | `Lieu::Tour(1)` (montagne), en (7, 3) | `TypeMonstre::Pimprenelle`, reine du givre : PV 320, Force 100, Portée 3, Régén 4, Défense 22, Vitesse 75, XP 200 (et ×1,75 en montagne) ; chignon blond, cape crème, tunique violette, orbe de glace ; image `assets/monstres/pimprenelle.png` (2 × 28 × 36 px ; la 2e image quand elle attaque) et portrait `assets/portraits/pimprenelle.png` (32 × 32) |
| Cochon-mouton | `Lieu::Tour(1)`, en (9, 3), à droite de Pimprenelle | `TypeMonstre::CochonMouton` : PV 80, Force 25, Portée 20 (toute la salle), Régén 1, Défense 5, Vitesse 40 (un tir toutes les ~4 s), XP 40 ; garde ses distances et lance des petites boules vertes (`Tir::Boulette`) ; image `assets/monstres/cochon_mouton.png` (2 × 20 × 26 px) |
| Mathis | `Lieu::Tour(2)` (mer), en (7, 3) | `TypeMonstre::Mathis` : PV 150, Force 5 ; il répète « Je suis grand ! ». Avec M à côté de lui, on monte sur ses épaules (bug volontaire) : pas de 2 cases, il enjambe clôtures et rivières, et crie tous les 10 pas |

## Cases et symboles

Les cases du monde (X = obstacle), dans le plan de `src/monde/carte.rs` :

| Symbole | Case     | Biome    |   | Symbole | Case     | Biome    |
|---------|----------|----------|---|---------|----------|----------|
| `.`     | Herbe    | Forêt    |   | `,`     | Plage    | Mer      |
| `T`     | Arbre X  | Forêt    |   | `~`     | Eau X    | Mer (dauphin seulement) |
| `:`     | Chemin   | Forêt    |   | `H`     | Ponton   | Mer      |
| `%`     | Champ    | Forêt    |   | `*`     | Neige    | Montagne |
| `w`     | Rivière X| Forêt    |   | `^`     | Rocher X | Montagne |
| `=`     | Pont     | Forêt    |   | `Y`     | Sapin X  | Montagne |
| `s`     | Sable    | Désert   |   | `_`     | Lac gelé | Montagne |
| `C`     | Cactus X | Désert   |   | `#`     | Mur X    | aucun    |
| `P`     | Palmier X| Désert   |   | `n`     | Porte X  | aucun    |
| `o`     | Oasis X  | Désert   |   | `\|`    | Clôture X| aucun    |
| `O`     | Puits X  | aucun    |   | `A`     | Tente X  | aucun    |
| `R`     | Ruine X  | aucun    |   | `!`     | Phare X  | aucun    |
| `X`     | Rempart X| aucun    |   | `+`     | Dalle    | aucun    |
| `U`     | Arène (toit de lave) X | aucun | |   |          |          |
| `m`     | Maison X | aucun    |   | `u`     | Paroi d'arène X | aucun |
| `a`     | Porte de l'arène | aucun |   | `L`     | Lave X (arène finale) | aucun |
| `K`     | Tour de boss X | aucun |  | `k`     | Porte de la tour de boss | aucun |
| `l`     | Lampadaire X (posé par le code) | Forêt | | | | |

Chaque groupe de `m` doit avoir exactement la forme d'un des `MODELES` de maison, et deux maisons sont
séparées d'au moins une case. Détail des cases des boss :

| Symbole | Case | Praticable | Où |
|---------|------|------------|----|
| `K` | `Donjon` (tour de boss, 5 × 5 cases) | non | forêt x 168–172, y 148–152 ; montagne x 318–322, y 97–101 ; mer x 344–348, y 73–77 |
| `k` | `EntreeDonjon` (porte : on entre) | porte | deux par tour, sur la rangée du bas (`KkKkK`) ; on ressort devant celle de gauche, en `carte.tours[n]` : (169, 153), (319, 102), (345, 78) |
| `t` | `Tapis` | oui | salle des tours (`monde/interieurs.rs`, 15 × 11) |
| `Q` | `Trone` | non | salle des tours |
| `i` | `Torche` | non | salle des tours |
| `E` | `Sortie` (porte : on sort) | porte | salle des tours ; on arrive en (7, 9) |

Les portes (`k`, `a`, `E` et le paillasson) ne sont pas « praticables » : `deplacer` les traite avant, et change de lieu.

Le symbole des meubles des maisons (`Case::Meuble`) est devenu `j`, pour laisser `k` aux tours.

## Organisation

- `monde/` : `carte.rs` (le plan du monde, `Carte::depuis_plan`, les maisons et leur intérieur),
  `interieurs.rs` (salle des tours), `biomes.rs`.
- `mode_de_jeu/` : `parties.rs` (`Partie`, `Lieu`, Matteo, peuplement), `deplacement.rs`
  (actions, déplacements, montures, mobs), `combat.rs`, `equipement.rs`.
- `personnages/` : héros, monstres, animaux, PNJ, boss, et `entite.rs` (les traits communs).
- `reseau/` : `connexion.rs` (TCP sans bloquer), `protocole.rs` (actions), `etat.rs` (tout le jeu en
  une ligne), `nouvelles.rs` (événements et textes), `session.rs` (`Hote`, `Invite`).
- `fonctionnement/` : `graphique.rs` (boucle de jeu, clavier, `Affichage`), `asset.rs` (charge et découpe les
  PNG de `assets/`), `terminal.rs`, `messages.rs` (les textes communs aux deux modes), `sauvegarde.rs`.
- `fonctionnement/graphique/` : `vue.rs` (caméra), `sols.rs`, `decor.rs`, `personnages.rs`, `combat.rs` (sorts,
  coups, flammes), `interface.rs` (jauges, dialogues), `minicarte.rs`, et les fenêtres : `fenetre.rs` (parchemin,
  couleurs et textes communs), `menu.rs`, `multijoueur.rs`, `inventaire.rs`, `competences.rs`, `pause.rs`.

## Traits (Ch.8)

- `Entite` : nom, position, stats ; donne `defense`, `est_vivant`, `regenerer`, `encaisser`. Héros, monstres,
  animaux et boss.
- `Ennemi : Entite` : ajoute `xp`. `toucher()` dans `combat.rs` frappe n'importe quel `&mut dyn Ennemi`.
- `Bavard` : donne `parler`. PNJ et boss.
- `Marcheur` (`deplacement.rs`) : `peut_aller` dit sur quelles cases un monstre, un animal ou le boss peut marcher.

## Images

Règle : **tout dessin fixe est un PNG dans `assets/`**. Le code ne dessine que ce qui bouge ou dépend de
la partie (sorts, coups d'arme, flammes, lave, ombres, toit de l'arène) et l'interface (fenêtres, jauges).

- Un pixel du PNG fait 3 pixels à l'écran (2 pour les icônes) ; une case fait 16 × 16 ; le fond est transparent.
- Les dossiers : `sols/`, `decor/`, `batiments/`, `maisons/`, `interieur/`, `personnages/`, `monstres/`,
  `animaux/`, `armures/` (pièces portées, au format des héros et posées par-dessus), `objets/` (icônes de
  l'inventaire et des éléments), `portraits/`.
- Une planche contient des images de même taille, côte à côte. Personnages et monstres ordinaires : 3 rangées
  (face, dos, profil) × 4 pas. Animaux et dragons : 2 étapes. Sols `bord_*` : haut, droite, bas, gauche.
  Maisons : 3 styles (tuiles, ardoise, chalet). `batiments/style_*` : 4 toits, mur, 2 fenêtres, 3 portes.
- Ajouter une image : poser le PNG, ajouter un champ à `Tuiles` et une ligne dans `creer()` de `asset.rs`
  (`image`, `bande`, `perso` ou `bords`). Un fichier manquant est une erreur de compilation.
