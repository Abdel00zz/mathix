# Audit du moteur de figures et comparaison avec Manim

**28 décembre 2026.** Base relue : TikZ-Dyna 3.8.0, le prototype `scene_mixte`, la
[feuille de route](FEUILLE_DE_ROUTE_MOTEUR.md) et le [plan 4.0](TIKZ_DYNA_ULTIMATE.md). Les chiffres viennent du dépôt et d'un
Mac M1. Aucun téléphone réel n'a été mesuré.

## L'essentiel

1. **TikZ-Dyna est un bon moteur de fiches.** Il est stable, rapide et bien testé. Il n'était pas un moteur Manim.
2. **La feuille de route annonçait plus que le code.** Le prototype « TikZ + Manim » lisait un point, un segment et un mouvement à
   vitesse constante. Aucune vraie scène Manim ne s'ouvrait.
3. **Un moteur Manim en Rust existe maintenant** : [manim_engine](../engines/rust/manim_engine/src/lib.rs). Il lit de vraies scènes
   Python et reconnaît 189 des 215 classes de la documentation officielle, soit 88 %.
4. **Il reste à l'amener aux élèves.** Il fonctionne dans l'Atelier, pas encore dans les fiches.

## 1. TikZ-Dyna, ce que montre l'audit

**Points forts**

- 1 202 figures publiées, toutes contrôlées par les tests.
- Une image ne dépend que de l'instant : avancer et reculer donnent le même dessin.
- 60 images par seconde sur le poste d'essai. Temps médian de 0,9 à 2,5 ms selon la scène.
- Curseurs, points à déplacer, défis : Manim n'a pas d'équivalent.

**Points faibles**

| Constat | Effet |
|---|---|
| Le TikZ est relu en JavaScript à chaque image | le coût grandit avec la figure |
| Les formules sont du texte HTML posé sur le dessin | pas de tracé lettre à lettre, ni de passage continu d'une formule à l'autre |
| Un objet n'a pas d'identité | déplacer, colorer puis transformer le même objet s'écrit à la main, avec des compteurs |
| Le film et la caméra s'excluent | on ne peut pas tourner autour d'un solide pendant une démonstration |
| Quatre effets font presque tout : `trace` (1 398), `pulse` (317), `ecris` (168), `pousse` (142) | `devient`, `deforme` et `vient` ne servent dans aucune fiche, `suit` dans deux |

## 2. Comparaison avec Manim

Manim Community sert de référence. « Avant » désigne la 3.8 ; « Maintenant », le nouveau moteur.

| Sujet | Manim | Avant | Maintenant |
|---|---|---|---|
| Écriture | Python complet | TikZ, Rasm | le Python des scènes : classes, boucles, `lambda`, `numpy` courant |
| Objets | identité, groupes, `.animate` | non | oui |
| Animations | `Create`, `Write`, `Transform`… | une dizaine d'effets | 68, avec `AnimationGroup`, `LaggedStart` et `Succession` |
| Formules | LaTeX complet, en tracés | HTML | tracés vectoriels, commandes courantes de LaTeX |
| Suiveurs | `add_updater`, `ValueTracker`, `always_redraw` | variables TikZ | oui |
| Caméra | plan et espace | l'une ou l'autre | plan et espace, pendant les mouvements |
| Espace | surfaces, solides, lumière | projection, une nappe accélérée | surfaces, solides, facettes éclairées |
| Opérations entre formes | oui | non | réunion, intersection, différence, exclusion |
| Graphes, tableaux, matrices, diagrammes | oui | en partie | oui |
| Attente avant de voir | calcul d'une vidéo | aucune | aucune : 4 à 30 ms à l'ouverture |
| Revenir en arrière | dans la vidéo seulement | oui | oui, à l'identique |
| Modifier la scène | recalculer la vidéo | immédiat | immédiat |
| Installation | Python, et LaTeX pour les formules | aucune | aucune |
| Images, fichiers SVG, son, code coloré | oui | non | **non** |
| Vidéo 4K, image par image | oui | non | **non** : 1080p, en temps réel |
| Extensions de la communauté | nombreuses | non | **non** |

**À retenir.** Mathix dépasse Manim pour l'immédiateté, le retour en arrière et la lecture dans un simple navigateur. Manim reste devant pour LaTeX complet,
la vidéo de haute définition et l'ouverture à tout Python.

## 3. Ce qui a été construit

| Pièce | Rôle |
|---|---|
| [langage](../engines/rust/manim_engine/src/langage/interprete.rs) | lit et exécute la scène, avec des erreurs en français situées à la ligne |
| [texte](../engines/rust/manim_engine/src/texte/compose.rs) | compose les formules selon les règles de TeX ; chaque lettre est un tracé |
| [scene](../engines/rust/manim_engine/src/scene/anime.rs) | objets, animations, temps |
| [objets](../engines/rust/manim_engine/src/objets/catalogue.rs) | formes, textes, repères, graphes, solides, TikZ |
| [rendu](../engines/rust/manim_engine/src/rendu/liste.rs) | caméra, profondeur, lumière, liste de tracés, SVG |
| [lecteur](../engines/tikz/src/manim/lecteur.js) | canevas, barre de lecture, étapes, clavier, vidéo |
| [fenêtre de l'Atelier](../assets/js/express/atelier-manim.js) | éditeur, cinq scènes d'exemple, exports |

Trois scènes témoins de la feuille de route sont jouées : [les quinze paires](../engines/rust/manim_engine/scenes/paires.py),
[la sphère et le plan](../engines/rust/manim_engine/scenes/sphere.py), [le gardien](../engines/rust/manim_engine/scenes/gardien.py).
S'y ajoutent [la tangente](../engines/rust/manim_engine/scenes/tangente.py) et
[les sommes de Riemann](../engines/rust/manim_engine/scenes/riemann.py).

## 4. Mesures

Chrome sans fenêtre, Mac M1, image de 1280 × 720, 240 instants par scène. À 60 images par seconde, le budget est de 16,7 ms.

| Scène | Ouverture | Calcul Rust, médiane | Image entière, médiane | 95 % des images sous |
|---|---:|---:|---:|---:|
| Paires | 27 ms | 0,1 ms | 0,8 ms | 1,4 ms |
| Sphère et plan (2 228 objets) | 16 ms | 1,0 ms | 4,5 ms | 5,1 ms |
| Gardien | 4 ms | 0,1 ms | 0,8 ms | 1,1 ms |
| Tangente | 19 ms | 0,3 ms | 0,9 ms | 1,0 ms |
| Riemann | 7 ms | 0,1 ms | 0,5 ms | 2,2 ms |

Le module pèse 1,3 Mo, 0,5 Mo une fois compressé. Il se charge seulement quand on ouvre la fenêtre des scènes. Il n'est pas dans les
paquets hors ligne des élèves.

**Contrôles.** Chaque scène est jouée dans l'ordre puis dans le désordre : les images doivent être identiques. Les opérations entre
formes sont vérifiées par les aires sur 600 tirages. Le [test du module](../tests/manim_engine.test.mjs) rejoue tout dans le module
servi au navigateur.

## 5. Limites

- **Pas encore dans les fiches.** Il faut un bloc de fiche, son contrôle et l'ajout du module aux paquets hors ligne.
- **Fidélité.** Les images ont été comparées aux règles de Manim, pas à ses rendus : Manim n'est pas installé sur ce poste.
- **Profondeur.** Les facettes sont triées de l'arrière vers l'avant. Deux surfaces qui se traversent montrent une limite en
  escalier. Manim a la même limite avec son rendu habituel.
- **Navigateurs.** Seul Chrome a été essayé. Safari, Firefox et un vrai téléphone restent à vérifier.
- **Classes absentes.** La liste exacte est à la fin du [guide](guides/MANIM.md#référence).

## 6. Défauts vus en chemin, non corrigés

- `scene_mixte.wasm` (159 Ko, 70 Ko compressé) est entré dans le paquet hors ligne de **tous** les élèves
  ([offline-packs.mjs](../scripts/offline-packs.mjs)), alors qu'aucune fiche ne l'emploie. Cet ajout n'est pas encore en ligne.
- Le bouton « Essayer TikZ + Manim » ouvre le premier prototype. Le nouveau moteur le remplace en grande partie.
- `.claude/launch.json` désigne un fichier temporaire d'une ancienne session.
- Le test « Comptes élèves : inscription, retour, session » échoue sur ce poste (`ECONNRESET`), avant comme après ce travail.
