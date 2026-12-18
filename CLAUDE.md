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
- Après chaque étape : `cargo check`, puis `cargo test`, `cargo clippy`, `cargo run`.

## Règles du code

1. La logique est séparée de l'affichage. Seuls `graphique.rs` et `pixels.rs` parlent en pixels.
2. Les touches du clavier deviennent une `enum Action`, et chaque action renvoie un `Evenement`.
3. Les positions se comptent en cases (`Position { x, y }`).
4. Chaque information vit à un seul endroit.
5. On utilise `Result` et `Option` (pas de `unwrap` sur des données du joueur), `&` pour lire,
   `&mut` pour modifier.
6. On met `pub` seulement quand c'est nécessaire.
7. Les noms sont en français, sans accents, et les commentaires sont courts.
8. Pas de sur-architecture.
9. On évite `_ =>` sur les enums du jeu : le compilateur doit signaler chaque `match` à compléter.
10. Clippy : `too_many_arguments` et `collapsible_if` sont autorisés dans `main.rs`.
    Les avertissements qui restent viennent du code de combat et d'inventaire, pas encore utilisé.

## État d'avancement

Ce qui est fait :

- **Carte du monde :** 500 × 272 cases, 4 biomes, villages, 357 maisons tirées de modèles
  (`Modele`). Les mobs se déplacent au hasard sans quitter leur biome.
- **Chez Dimitri :** l'intérieur de sa tour (une vapoteuse géante) est une pièce posée dans la mer,
  en (5, 258). On y est téléporté par la porte de la tour.
- **Tours de boss :** une par biome. `Lieu::Tour(0)` est la Tour des Ronces (forêt),
  `Tour(1)` la Tour du Givre (montagne), `Tour(2)` la Tour des Marées (dans la mer, avec un ponton :
  on y va à dos de dauphin). Leur salle est une carte à part, `monde/interieurs.rs`. Chaque lieu a ses propres monstres, animaux et PNJ : on les échange avec
  `std::mem::swap` en changeant de lieu.
- **Montures :** animaux chevauchables. Il y a aussi le bug volontaire qui permet de monter sur Mathis.
- **Sauvegarde :** un fichier texte par héros dans `sauvegardes/`. Elle garde la position, le niveau,
  l'xp et les stats. Si le héros est dans une tour, on enregistre la case devant sa porte.
- **Multijoueur coopératif :** deux joueurs, port TCP 7878 (« Créer un jeu » / « Rejoindre un jeu »).
  L'hôte fait tourner tout le jeu ; l'invité envoie ses actions et reçoit l'état en une ligne de texte.
  `partie.heros` est toujours le héros du joueur local, l'autre est `partie.compagnon` ; pour agir à sa
  place, on appelle `changer_de_point_de_vue()` avant et après. Les deux changent de lieu ensemble, et
  partagent l'xp à moins de 20 cases. Une nouvelle `Action` se traduit dans `protocole.rs`, un nouveau
  monstre ou animal dans `etat.rs`.

Ce qui reste à faire :

- Le combat : `combat.rs` est vide, et `Evenement::Combat` / `CombatBoss` affichent seulement un texte.
- L'inventaire en jeu.
- Sauvegarder le lieu, la monture et l'inventaire.

## Personnages

| Qui | Où | Notes |
|-----|----|-------|
| Dimitri, Hugo, Martin | départs : tour de Dimitri, Soulaire, Corné | les trois héros jouables |
| Matteo | un peu partout | PNJ loufoque qui surgit près du héros à chaque changement de biome et toutes les minutes ; parfois poursuivi par un animal |
| Brieuc Plantadinho | `carte.repaire_dragon` (437, 77), au sommet de l'arène de la citadelle de l'ESEO | boss final (`personnages/boss.rs`) : PV 600, Force 160, Portée 3, Régén 5, Défense 35, Vitesse 70, XP 500, élément Feu ; « Souffle de feu » (portée 3) et « Poing de fer » (portée 1, plus fort) ; il vole et crache du feu |
| Maëlys | `Lieu::Tour(0)` (forêt), en (7, 3) | `TypeMonstre::Maelys`, sorcière des ronces : PV 260, Force 80, Portée 4, Régén 3, Défense 15, Vitesse 85, XP 150 ; longs cheveux bruns, cape verte, orbe ; image `assets/maelys.png` (2 × 28 × 36 px ; la 2e image quand elle attaque) et portrait `assets/portrait_maelys.png` (18 × 18) |
| Pimprenelle | `Lieu::Tour(1)` (montagne), en (7, 3) | `TypeMonstre::Pimprenelle`, reine du givre : PV 320, Force 100, Portée 3, Régén 4, Défense 22, Vitesse 75, XP 200 (et ×1,75 en montagne) ; chignon blond, cape crème, tunique violette, orbe de glace ; image `assets/pimprenelle.png` (2 × 28 × 36 px, original dans `assets/brut/` ; la 2e image quand elle attaque) et portrait `assets/portrait_pimprenelle.png` (32 × 32) |
| Cochon-mouton | `Lieu::Tour(1)`, en (9, 3), à droite de Pimprenelle | `TypeMonstre::CochonMouton` : PV 80, Force 25, Portée 20 (toute la salle), Régén 1, Défense 5, Vitesse 40 (un tir toutes les ~4 s), XP 40 ; ne bouge pas, lance des petites boules vertes (`Tir::Boulette`) ; image `assets/cochon_mouton.png` (2 × 20 × 26 px) |
| Mathis | `Lieu::Tour(2)` (mer), en (7, 3) | `TypeMonstre::Mathis` : PV 150, Force 5 ; il répète « Je suis grand ! ». Avec M à côté de lui, on monte sur ses épaules (bug volontaire) : pas de 2 cases, il enjambe clôtures et rivières, et crie tous les 10 pas |

## Cases et symboles

Le tableau complet des cases du monde est en tête de `src/monde/carte.rs`. Voici celles ajoutées pour les boss :

| Symbole | Case | Praticable | Où |
|---------|------|------------|----|
| `K` | `Donjon` (tour de boss, 3 × 2 cases) | non | forêt x 168–170, y 151–152 ; montagne x 318–320, y 100–101 ; mer x 344–346, y 76–77 |
| `k` | `EntreeDonjon` (porte : on entre) | oui | au milieu du bas de chaque tour ; on ressort devant, en `carte.tours[n]` : (169, 153), (319, 102), (345, 78) |
| `t` | `Tapis` | oui | salle des tours (`monde/interieurs.rs`, 15 × 11) |
| `Q` | `Trone` | non | salle des tours |
| `i` | `Torche` | non | salle des tours |
| `E` | `Sortie` (porte : on sort) | oui | salle des tours ; on arrive en (7, 9) |

Le symbole des meubles de chez Dimitri (`Case::Meuble`) est devenu `j`, pour laisser `k` aux tours.

## Organisation

- `monde/` : `carte.rs` (le plan du monde, `Carte::depuis_plan`, les maisons, chez Dimitri),
  `interieurs.rs` (salle des tours), `biomes.rs`.
- `mode_de_jeu/` : `parties.rs` (`Partie`, `Lieu`, Matteo, peuplement), `deplacement.rs`
  (actions, déplacements, montures, mobs), `combat.rs` (vide).
- `personnages/` : héros, monstres, animaux, PNJ, boss.
- `reseau/` : `connexion.rs` (TCP sans bloquer), `protocole.rs` (actions), `etat.rs` (tout le jeu en
  une ligne), `nouvelles.rs` (événements et textes), `session.rs` (`Hote`, `Invite`, et les tests).
- `fonctionnement/` : `graphique.rs` (boucle de jeu et dessin ; `graphique/menu.rs`, `graphique/multijoueur.rs`,
  `graphique/inventaire.rs`), `pixels.rs` (le pixel art : dessiné par le code, sauf les héros, Matteo, Maëlys et Pimprenelle, découpés dans des PNG de `assets/`), `terminal.rs`,
  `messages.rs` (les textes communs aux deux modes), `sauvegarde.rs`.
