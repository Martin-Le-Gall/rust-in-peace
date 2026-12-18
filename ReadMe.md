# Rust in Peace

Un RPG en pixel art, vu de dessus, écrit en Rust par Martin et Hugo pour le cours
« Programmation sûre et efficace » de l'ESEO.

## Principe du jeu

Le jeu est un RPG dans lequel on peut incarner 3 héros différents (Dimitri, Hugo et Martin). Le but est
d'évoluer dans un monde rempli de monstres et de combattre 3 mini-boss, puis un boss final.

Le héros possède des compétences (PV, force, défense, vitesse d'attaque, régénération, portée) et gagne de l'XP
lorsqu'il bat un ennemi, afin de les améliorer. Il peut équiper une arme pour infliger plus de dégâts au corps à
corps, et lancer des boules magiques pour atteindre des cibles lointaines. Il peut obtenir des potions, des pièces
d'armure et des armes lorsqu'il tue un ennemi.

Les monstres possèdent un élément selon le biome dans lequel ils se trouvent (forêt, montagne, mer ou désert).
Des animaux peuplent la carte, et la plupart servent de monture au héros afin qu'il se déplace plus vite.

## Lancer le jeu

Il faut [Rust](https://www.rust-lang.org/tools/install) (édition 2024, donc version 1.85 ou plus récente).

```sh
git clone https://github.com/Martin-Le-Gall/rust-in-peace.git
cd rust-in-peace
cargo run
```

Il existe aussi un mode terminal, pour explorer la carte en caractères, sans les combats :

```sh
cargo run -- terminal
```

## Commandes

| Touche | Action |
|--------|--------|
| Z Q S D ou flèches | se déplacer ; avancer vers un personnage pour lui parler, vers une porte pour entrer |
| Clic gauche | frapper avec son arme |
| Clic droit | lancer un sort vers la souris |
| Molette | changer l'élément du sort |
| F | monter sur un animal voisin, ou en descendre |
| E | inventaire |
| C | compétences |
| A | carte du monde |
| Échap | pause : reprendre, sauvegarder, quitter |

## Les héros

| Héros | Titre | Départ |
|-------|-------|--------|
| Dimitri | Le Chevalier | la forêt |
| Hugo | Le Chasseur | Soulaire-et-Bourg |
| Martin | Le Magicien | Corné |

Chaque niveau rapporte un point à dépenser dans les compétences. Une amélioration coûte 1 point, sauf la portée
qui en coûte 3.

## Le monde

| Biome | Élément des ennemis | Difficulté | Sort conseillé | Mini-boss |
|-------|---------------------|------------|----------------|-----------|
| Forêt | Terre | 1 | Feu | Maëlys, dans la Tour des Ronces |
| Montagne | Glace | 2 | Terre | Pimprenelle, dans la Tour du Givre |
| Mer | Eau | 3 | Glace | Mathis, dans la Tour des Marées |
| Désert | Feu | 4 | Eau | Brieuc (boss final) |


- Un sort inflige 1,5 fois plus de dégâts contre l'élément qu'il domine, et 2 fois moins contre celui qui le domine.
- Plus le biome est difficile, plus ses monstres sont forts et rapportent d'XP.
- Pour traverser l'eau de la mer, il faut monter sur un dauphin, une baleine ou un crabe géant.
- On peut entrer dans toutes les maisons, mais à pied.
- Matteo apparaît régulièrement près du héros, dans des situations improbables.
- On peut monter sur les épaules de Mathis : c'est un bug volontaire.

## Objets

Un ennemi vaincu laisse un objet au hasard une fois sur 20. Le sac contient 20 objets au maximum.

| Objet | Effet |
|-------|-------|
| Épée | force +20, vitesse d'attaque +30 |
| Hache | force +50, vitesse d'attaque −30 |
| Lance | force +15, portée +2, vitesse d'attaque +10 |
| Armures d'écuyer, de chevalier, royale | défense +9, +18 ou +27 avec les trois pièces |
| Potion de soin | +50 PV |
| Potions de force, de défense, de vitesse | +30 en force ou +15 en défense pendant 30 s, +40 en vitesse d'attaque pendant 20 s |

## Sauvegarde

Il y a une sauvegarde par héros, dans le dossier `sauvegardes/`. Après une mort, le héros garde son sac et réapparaît
au dernier endroit où il a sauvegardé. Pour recommencer avec un héros, il suffit de supprimer son fichier.

## Jouer à deux

Le mode multijoueur est coopératif. Les deux ordinateurs doivent être sur le même réseau et avoir la même version du
jeu.

1. Le premier joueur choisit « Créer un jeu » : son adresse s'affiche.
2. Le second choisit « Rejoindre un jeu », prend un autre héros, tape cette adresse et valide avec Entrée.

La connexion passe par le port TCP 7878 : si elle échoue, vérifier que le pare-feu du premier joueur l'autorise. Pour
essayer sur un seul ordinateur, lancer le jeu deux fois et rejoindre l'adresse `127.0.0.1`.

## Organisation du code

| Dossier | Contenu |
|---------|---------|
| `src/monde/` | la carte, les biomes, l'intérieur des bâtiments |
| `src/personnages/` | les héros, monstres, animaux, PNJ et boss, et leurs traits communs (`entite.rs`) |
| `src/arsenal/` | les compétences, les éléments, les objets et l'inventaire |
| `src/mode_de_jeu/` | les règles : partie, déplacements, combat, équipement |
| `src/reseau/` | le multijoueur : connexion TCP, messages, état de la partie |
| `src/fonctionnement/` | l'affichage (fenêtre et terminal), les images, la sauvegarde |
| `assets/` | les images du jeu |

Les règles du jeu sont séparées de l'affichage. La seule bibliothèque externe est
[macroquad](https://macroquad.rs), qui gère la fenêtre, le dessin, le clavier et la souris.

## Séparation des tâches

### Hugo

Fichiers `personnages`, `combat.rs`, `équipement.rs` et `biomes.rs`

### Martin

Fichiers `arsenal`, `déplacement.rs` et `reseau`

### IA

L'IA à été utilisée pour toute la partie interface graphique et les fichiers assets afin d'avoir un beau rendu du jeu et cette partie nous aurais pris beaucoup de temps et n'est pas la partie la plus interressante afin de mettre en application le cours.

`carte.rs` et `parties.rs` ont également à été générés avec l'IA afin d'avoir une carte toute faite et une partie générant les objets des fichiers afin de créer et placer tous les éléments sur la partie.

Les commentaires ont également été généré par IA.