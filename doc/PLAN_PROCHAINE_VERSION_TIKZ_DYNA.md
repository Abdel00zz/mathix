# Plan de la prochaine version de TikZ-Dyna

État au 1er janvier 2027. Ce plan suit le travail en cours sur le moteur : ce qui est fait, ce qui reste, et comment
on le contrôle. La direction générale est dans la [feuille de route](FEUILLE_DE_ROUTE_MOTEUR.md).

**Quatre buts, demandés par le propriétaire**

1. Une vraie compilation des scènes Manim en Rust et WebAssembly.
2. Un dessin par la carte graphique avec WebGPU, et le dessin actuel en secours.
3. Un moteur qui lit les codes Manim les plus avancés, sans jamais se bloquer.
4. Une vidéo interactive : le film s’arrête, interroge, sonne et se recompose sur chaque écran ([VIDEO.md](guides/VIDEO.md)).

**Où on en est.** Le nouveau noyau est en ligne depuis le 1er janvier 2027, avec TikZ-Dyna 3.19. La version 3.20 est prête sur ce
poste : le langage TikZ a son [dictionnaire](guides/TIKZ.md), dont chaque écriture est essayée par un test.

- [1. En cours](#1-en-cours)
- [2. À améliorer](#2-à-améliorer)
- [3. À corriger](#3-à-corriger)
- [4. Les tests](#4-les-tests)
- [5. Avant de livrer](#5-avant-de-livrer)
- [6. À décider](#6-à-décider)

## 1. En cours

| Travail | État | Reste à faire |
|---|---|---|
| Compiler les scènes en code compact | fait | le mettre dans l'application |
| Tableaux numpy, listes et dictionnaires exacts | fait | |
| Retour en arrière exact, même après un changement de liste | fait | |
| Compiler à part courbes, surfaces et champs | fait | |
| Dessin par la carte graphique | fait, avec le dessin ordinaire en secours | quatre scènes à regarder de près (§ 4.2) |
| Scènes abîmées et boucles sans fin | fait | continuer les tirages au hasard |
| Sons demandés par une scène | fait : `self.add_sound` | les ajouter à la vidéo MP4 et à l’Atelier |
| Vidéo interactive « Le nombre i » | un chapitre modèle, « La naissance de i », hors de l’application | l’avis du propriétaire, puis les six autres chapitres sur ce modèle |
| Vidéo « L’aire d’une sphère », tirée de la vidéo du propriétaire | cinq chapitres, hors de l’application | son avis |
| Leçon « Figures de largeur constante » | cinq chapitres, neuf questions, hors de l’application | son avis |
| Finition des traits | faite : angles vifs, ronds ou coupés, trois sortes de bouts, couverture exacte de chaque pixel, dégradés à plusieurs teintes | la regarder sur un écran ordinaire, à un point par pixel |
| Codes Manim complexes | 36 scènes originales jouées et regardées, 901 noms de la bibliothèque sur 913 reconnus | continuer avec des scènes d'auteurs |
| Surfaces lisses, éclairées point par point | faites : `lisse=True` | ombres portées, surfaces qui se traversent |
| Repère quadrillé et ordre des couches | faits : `soigne=True`, `couche("…")` | les proposer dans l’Atelier |
| Caméra de la page, résultats à côté de l’image | faite sur écran large : le dessin glisse à gauche et reste entier | l’essayer sur un téléphone couché |
| Calculs ligne par ligne, signes alignés, commentaire dit et non écrit | faits : `\ligne`, `\resultat` | écouter la voix sur plusieurs appareils |
| Pastilles pleines et numérotées, sans icône ni italique | faites | |
| Image à la forme de l’écran, nette jusqu’à la 5K | faite : 60 images par seconde en 2560 × 1440 et en 4K sur un Mac M1 | l’essayer sur un PC ordinaire |
| Mots qui se traduisent en arabe | faits, avec le lexique de l’application | faire relire l’arabe |
| Photos dans une scène : `ImageMobject("nom.webp")` | faites, à l’écran et en SVG | les lire sur Safari et Firefox |
| Passages de chapitre, questions à côté de l’image, ouverture en récit | faits | les regarder sur un téléphone |

**Premières mesures de la compilation à part**, sur ordinateur, avec cinq scènes faites pour être lourdes :

| Scène | Ouverture avant | Ouverture après | Une image avant | Une image après |
|---|---:|---:|---:|---:|
| Courbes qui bougent | 2,9 ms | 0,7 ms | 0,26 ms | 0,05 ms |
| Séries de Fourier | 8,2 ms | 1,1 ms | 1,34 ms | 0,15 ms |
| Courbe définie par une équation | 28,9 ms | 3,9 ms | 5,03 ms | 0,61 ms |
| Surface animée | 23,3 ms | 4,5 ms | 4,28 ms | 1,34 ms |
| Lignes de courant | 62,2 ms | 45,2 ms | 2,32 ms | 2,32 ms |

Les lignes de courant n'ont presque rien gagné par image. Leur temps se passe à découper les tracés, pas à calculer.

## 2. À améliorer

Dans l'ordre prévu.

### 2.1 Vitesse

- [ ] Accélérer la découpe et la mesure des tracés : c'est le frein des lignes de courant.
- [ ] Retenir les fonctions `np.…` déjà trouvées, au lieu de les chercher par leur nom à chaque appel.
- [x] Créer moins d'objets pour les facettes d'une surface animée : `lisse=True` n'en crée qu'un, quelle que soit la finesse.
- [x] Choisir le réglage de construction du moteur : le plus rapide est retenu.

| Réglage | Poids à télécharger | Ouvrir 75 scènes | Image lente (95 %) |
|---|---:|---:|---:|
| moteur actuel de l'application | 593 Ko | 1 126 ms (70 scènes) | 0,76 ms |
| le plus léger | 750 Ko | 884 ms | 0,72 ms |
| moyen | 921 Ko | 742 ms | 0,60 ms |
| le plus rapide | 990 Ko | 584 ms | 0,44 ms |

### 2.2 Dessin par la carte graphique

- [x] Envoyer à WebGPU la liste de dessin que le moteur produit déjà.
- [x] Traits, fonds, dégradés, halos et découpes aussi nets qu'aujourd'hui, à toutes les tailles.
- [x] Choisir tout seul : WebGPU s'il existe, le dessin actuel sinon. L'élève ne voit aucune différence.
- [x] Reprendre sans figure vide si le téléphone coupe la carte graphique.
- [x] Surfaces lisses : lumière en chaque pixel, translucidité, lignes et contour, traits coupés derrière une surface.
- [x] Le garder s'il va plus vite sur de vraies scènes : une image entière prend 1 à 5 ms avec la carte, sur un Mac M1 en 1170 points.
- [x] Filmer avec la carte : une vidéo MP4 a des traits deux fois plus proches de l'image idéale, pour le même temps.

### 2.3 Codes Manim avancés

- [x] Nouvelles scènes d'essai originales : plus court chemin, réseau de neurones, pavage de Penrose, machine de Turing, preuve en LaTeX,
      surface et caméra, dessin SVG, équations différentielles, animations redéfinies par l'auteur. Treize sont gardées dans
      [essais](../engines/rust/manim_engine/essais).
- [x] Chaque échec est devenu une correction, et un essai permanent quand il touche le langage ou les traits.
- [x] Bibliothèques `textwrap` et `datetime`, et plusieurs bibliothèques sur une ligne d'import.
- [ ] Noms encore absents : 12 sur 913, peu utiles dans une scène (couleurs de deux nuanciers, réglages internes).
- [ ] Classes encore absentes, 4 sur 215 : `ManimBanner`, `MathTypst`, `Typst`, `ImageMobjectFromCamera`.

### 2.4 Guides

- [x] [MANIM.md](guides/MANIM.md) : ce que le moteur lit de Python, la finition des traits, et la liste des commandes refaite.
- [ ] [Feuille de route](FEUILLE_DE_ROUTE_MOTEUR.md) : mettre à jour l'état du moteur et son numéro de version.

## 3. À corriger

| Défaut | Où | État |
|---|---|---|
| Une grille TikZ aux bornes immenses arrête le moteur | scènes Manim | corrigé, à rejouer |
| Une épaisseur ou une couleur infinie arrive jusqu'à l'image | scènes Manim | corrigé, à rejouer |
| `np.abs` et `np.sign` d'un entier rendent un nombre à virgule | scènes Manim | corrigé |
| La description écrite dans une classe (`__doc__`) n'est pas lue | scènes Manim | corrigé |
| Une boucle sans fin qui ne fait que lire une longue liste ou un long texte fige la page | scènes Manim | corrigé : 137 opérations essayées |
| Trois scènes impossibles arrêtent le moteur au lieu de rendre une faute | scènes Manim | corrigé |
| Au clavier, un point à grands pas ne bouge pas | lecteur Manim | corrigé |
| Une longue suite d'images lourdes épuise le budget de calcul de l'image suivante, et le film s'arrête | scènes Manim | corrigé |
| Des angles demandés coupés restaient ronds, un trait sans longueur laissait un point | dessin des traits | corrigé |
| Une traînée qui s'efface montrait des raccords, perdait ses couleurs et retardait sur son point | `TracedPath` | corrigé : un seul trait, dont la teinte suit le chemin |
| Un dégradé ne tournait pas avec son objet ; des teintes données avant les points se perdaient | scènes Manim | corrigé |
| `family=False` était ignoré sans avis | scènes Manim | corrigé |
| Deux formes collées de même couleur, sans contour, laissent voir un fil clair ou sombre | dessin des fonds | à faire : leur donner un contour de la même couleur en attendant |
| Deux surfaces confondues se mélangent en stries | surfaces lisses | à faire : les assembler bord à bord en attendant |
| `\foreach` avec des coordonnées après `--` est mal lu | figures TikZ | corrigé en 3.19 |
| Le langage Rasm ne connaît pas les gestes : toucher, poser, tirer | Rasm | à faire, sur demande |
| Deux essais du serveur local échouaient sur Mac | `server/server.test.mjs` | **corrigé** : l’essai ouvrait 210 connexions d’un coup, macOS n’en garde que 128 en attente ; elles partent par paquets de 70 |
| La liste publiée au Studio pointe vers les anciennes fiches Continuité et Dérivation | Studio | au propriétaire de la publier de nouveau |

## 4. Les tests

### 4.1 Les essais du moteur

| Ce qu'on vérifie | Comment | Réussi si |
|---|---|---|
| Le langage Python et numpy | 175 épreuves dont la réponse est connue | aucune différence |
| Les fonctions compilées à part | plus de 100 fonctions, comparées à l'appel ordinaire en 90 points | le même nombre, au dernier chiffre près |
| Les anciennes scènes | 68 scènes comparées image par image avec l'ancien moteur | aucune différence non voulue |
| Aller et retour dans le temps | chaque scène jouée dans l'ordre, puis dans le désordre | les mêmes images |
| Scènes abîmées | environ 90 cas durs, puis des milliers de scènes tirées au hasard | jamais de blocage, toujours un message clair |
| Vitesse | les cinq scènes du § 1 et les scènes du dépôt | jamais plus lent qu'avant |

- [x] Boucles sans fin, nombres infinis et scènes impossibles : `engines/rust/manim_engine/tests/scenes.rs` et `tests/manim_engine.test.mjs`.
- [ ] Le tirage au hasard de scènes reste hors du dépôt.

### 4.2 Les essais du dessin WebGPU

- [x] La même scène dessinée des deux façons, puis mesurée contre une image idéale (`scripts/compare-carte.mjs`). Sur 45 scènes, la carte
      est la plus fidèle dans 43 ; la selle est à égalité, et les surfaces lisses ne se comparent pas : seule la carte les éclaire.
- [x] Sans WebGPU, la figure s'affiche quand même.
- [x] Carte graphique coupée pendant une animation : la figure revient seule, sur une autre carte ou sur le dessin ordinaire. Essai fait à la
      main dans Chrome ; il n’est pas encore dans le dépôt.

### 4.3 Dans l'application

- [ ] Une fiche avec une scène, à 390 px de large, sur fond clair et sur fond sombre.
- [ ] La même, hors connexion, puis à l'impression.
- [ ] L'atelier : ouvrir, modifier et filmer une scène.
- [ ] **Sur un vrai téléphone.** Cet essai n'a jamais été fait. Il faut un appareil du propriétaire.

### 4.4 Les commandes

```bash
npm run build:rust && npm run build
```

```bash
npm run lint && npm run audit && npm test
```

```bash
npm run test:rust
```

Dernier passage le 1er janvier 2027 : les 552 essais Rust et les 780 essais JavaScript passent tous. Les deux essais du serveur local
qui échouaient sur Mac sont corrigés.

## 5. Avant de livrer

La version est prête quand tout ceci est vrai :

- [x] tous les tests du § 4 passent, le serveur local compris ;
- [ ] aucune figure publiée n'a changé d'aspect ;
- [ ] une scène s'ouvre au moins aussi vite qu'avant au téléphone ;
- [ ] le code et les fichiers construits sont validés, chacun dans son commit, puis poussés sur `gestes-figures`.

## 6. À décider

Ces points attendent l'accord du propriétaire. Rien ne sera fait avant.

- Ouvrir le moteur à tout le monde, et sous quelle licence. Voir la [feuille de route](FEUILLE_DE_ROUTE_MOTEUR.md#11-ouvrir-le-moteur).
- Montrer les vidéos interactives dans l’application.
- Mettre la branche `gestes-figures` en ligne, sur `main`.
- Ajouter les nouvelles leçons (nombres complexes, géométrie dans l'espace, continuité uniforme) dans l'application.
- Créer la page « Activités » de la 2e année du collège.
- Reprendre le calculateur de chiffres, en pause.
