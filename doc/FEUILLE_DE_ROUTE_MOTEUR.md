# Feuille de route du moteur de figures

**Cap retenu pour Ultimate 4.0** — Un moteur interne Manim–TikZ, écrit en Rust et distribué en WebAssembly dans le navigateur. Les constructions TikZ et les commandes Manim prises en charge agissent directement sur une scène interactive commune. Rasm reste une porte d’entrée pour les auteurs.

**Moteur Manim disponible dans l’Atelier.** Le bouton « Scènes Manim » ouvre un éditeur qui lit de vraies scènes Python et les joue aussitôt. Le cœur est la caisse Rust [manim_engine](../engines/rust/manim_engine/src/lib.rs). Elle reconnaît 211 des 215 classes de la documentation officielle ; il reste `ImageMobjectFromCamera`, `ManimBanner`, `Typst` et `MathTypst`. [Guide et référence](guides/MANIM.md) · [Audit et comparaison avec Manim](AUDIT_MOTEUR_2026-12-28.md)

**Dans les fiches.** Une fiche express joue une scène Manim, en ligne, hors ligne et sur le papier ([mode d’emploi](guides/MANIM.md#dans-une-fiche)). Elle prend le fond de l’application, clair ou sombre. En 2e bac sciences expérimentales, 14 exercices de Calcul intégral et de Probabilités montrent une scène. Le cours de ces deux chapitres utilise 19 figures TikZ racontées. **Prochaine étape :** les lire sur un vrai téléphone. Le premier prototype, « Essayer TikZ + Manim », garde le [point lié](contrats/scene-mixte-v1.json) que l’on tire au doigt. [Architecture, jalons et critères de validation](TIKZ_DYNA_ULTIMATE.md)

**Base de travail** — TikZ-Dyna 3.17.0. Les sections 1, 2 et 5 donnent les priorités de développement. Les recherches et le banc d’essai IA servent à la préparation des contenus. Revue [trimestrielle](#9-la-revue-trimestrielle).

- [1. L'idée en une page](#1-lidée-en-une-page)
- [2. Où nous en sommes](#2-où-nous-en-sommes)
- [3. Ce que disent les recherches](#3-ce-que-disent-les-recherches)
- [4. Ce que font les autres outils](#4-ce-que-font-les-autres-outils)
- [5. Les étapes](#5-les-étapes)
- [6. Suivre les modèles d'IA](#6-suivre-les-modèles-dia)
- [7. Le banc d'essai](#7-le-banc-dessai)
- [8. Les normes à tenir](#8-les-normes-à-tenir)
- [9. La revue trimestrielle](#9-la-revue-trimestrielle)
- [10. Ce que nous ne ferons pas](#10-ce-que-nous-ne-ferons-pas)
- [Sources](#sources)

## 1. L'idée en une page

Un auteur construit un segment en TikZ, indique le déplacement de son extrémité en syntaxe Manim et vérifie le résultat dans l’Atelier. L’élève peut déplacer le point au doigt pendant une orbite. L’étiquette, les longueurs, les courbes et les contraintes dépendent tous du même état.

1. **Un objet conserve son identité.** Le code, le geste, le calcul Rust et le dessin ciblent le même point.
2. **Une horloge pilote plusieurs pistes.** Un zoom, un déplacement et une transformation de formule peuvent se dérouler ensemble. Le même journal de gestes redonne la même scène après un saut temporel.
3. **La lecture est autonome.** Le moteur est construit à la distribution. Une fois la fiche et ses ressources locales disponibles, on peut modifier la figure sans compilation standard, téléchargement ou rendu distant.
4. **L’auteur garde le contrôle.** Chaque syntaxe prise en charge a ses tests. Les commandes inconnues sont localisées. Les éventuels outils d’IA assistent le professeur, qui valide le résultat mathématique et visuel.

## 2. Où nous en sommes

| Sujet | Disponible en 3.17.0 | À construire |
|---|---|---|
| Catalogue | 1 202 fichiers `.tikz` sous `public/data` lors du relevé | Inventaire par commande et tests de parité par famille |
| Langages | Rasm produit du TikZ. `manim_engine` lit le Python des scènes Manim et le TikZ de base (`TikZ(r"…")`), avec des erreurs situées. Sa [couverture](guides/MANIM.md#référence) est calculée et testée. Le lecteur classique reste en JavaScript. | Commandes interactives de TikZ-Dyna |
| Calcul | `calcul` donne dérivées, primitives, limites et solutions exactes aux figures TikZ (`%! exact`) et aux scènes Manim (`sympy`, `scipy`). Il juge aussi la réponse écrite par l’élève : égalité sans arrondi, forme réduite, factorisée ou simplifiée. `figure_engine` assure étiquettes, courbes, lisibilité, tirages, surfaces (contour, courbure, géodésiques), groupes finis et treillis. `manim_engine` porte les objets, les groupes, les suiveurs et le temps. | Contraintes entre objets. Les curseurs et les points à tirer sont faits (`#! type dynamique`) |
| Animation | Scènes Manim : pistes simultanées, métamorphoses de formules, orbite pendant les mouvements, retour en arrière à l’identique. Point lié : gestes et reprise. Figures TikZ : objets à toucher, tuiles à poser, traits à tirer, réponse écrite et jugée par le calcul exact, vérifiée à la demande. | Gestes de l’élève pendant une scène Manim |
| Rendu | Figures classiques : SVG, KaTeX, WebGL 2 pour une nappe. Scènes Manim : tout en tracés, formules comprises, sur canevas ou en SVG. | Surfaces qui se traversent, essai sur GPU si une scène dépasse le budget |
| Qualité | Scènes jouées dans l’ordre et dans le désordre, natif et WASM. Tests de figures, contrôles des deux cours de probabilités, mesures CPU et cadence des rappels du navigateur | Rendre l’audit des trajectoires reproductible, mesurer la présentation sur appareils physiques |
| Édition et diffusion | Atelier rangé par type (figure, animation, figure dynamique). Une scène s’insère et se modifie d’un bouton. Exports SVG, `.py` et MP4 jusqu’en 4K, image par image. Fiches et packs hors connexion, avec contrôle avant publication. | Champs pour changer une scène sans toucher au code |

Le [plan Ultimate](TIKZ_DYNA_ULTIMATE.md) consigne les mesures, les limites connues et les fichiers concernés. Les jalons ci-dessous remplacent l’ancien calendrier 3.1–4.1.

## 3. Ce que disent les recherches

Lecture de résumés et d'extraits, pas des articles entiers ; plusieurs sont des prépublications. À prendre comme
des directions, pas comme des preuves.

**Sur l'apprentissage**

| Constat | Conséquence pour Mathix |
|---|---|
| Les visualisations aident en mathématiques : effet moyen g ≈ 0,50 sur 41 études [1] | continuer, en mesurant |
| Animé contre fixe : avantage réel mais modeste, g ≈ 0,23 sur 46 études [2], d ≈ 0,37 dans une synthèse plus ancienne [3] | n'animer que ce qui *est* un mouvement ou un passage ; sinon, une image fixe |

**Sur les modèles d'IA qui écrivent des figures**

| Constat | Conséquence pour Mathix |
|---|---|
| Du code Manim qui s'exécute peut ne pas montrer ce que dit le texte : la « dérive visuelle » [4] | vérifier la figure, pas seulement le code |
| Débordements et chevauchements sont le défaut typique ; les modèles raisonnent mieux sur les symboles que sur l'espace [5] | laisser le compilateur placer ; conseils R13 et R14 |
| Un banc d'essai de 10 372 exemples sépare « s'exécute » et « bien disposé » [6] | deux notes distinctes dans notre banc |
| De petits modèles spécialisés (3 et 8 milliards de paramètres) dépassent un grand modèle généraliste en TikZ [7] | un petit modèle formé à Rasm est réaliste |
| Contraindre l'écriture par les types réduit de plus de moitié les erreurs de compilation [8] | grammaire d'abord, types ensuite |
| Une grammaire ne corrige que la forme, pas le sens | la coupler aux messages du compilateur |
| Un modèle peut tourner dans le navigateur en suivant une grammaire [9] | une aide hors connexion est envisageable, sur les appareils qui le permettent |

## 4. Ce que font les autres outils

| Outil | Son point fort | Ce que nous visons |
|---|---|---|
| Manim | Objets mathématiques et composition d’animations | Lire directement les commandes retenues dans le moteur interne |
| Motion Canvas, Remotion | Aperçu du mouvement | Aperçu immédiat et contrôle du temps |
| JSXGraph | Géométrie dynamique [10] | Construction et interaction en 2D et 3D |
| GeoGebra | Prise en main visuelle | Modifier un objet et retrouver sa source |
| Typst et CeTZ | Composition et dessin [11] | Diagnostics localisés et mise en page prévisible |
| Penrose | Placement par contraintes [12] | Placement reproductible des étiquettes pendant les mouvements |
| Asymptote | Géométrie spatiale | Visibilité et sections calculées dans l’espace |

## 5. Les étapes

La [spécification technique](TIKZ_DYNA_ULTIMATE.md) détaille les tests du premier prototype et les prochains lots.

| Jalon | Action prioritaire | Démonstration attendue |
|---|---|---|
| **3.8 · fait** | Lire directement les deux sources et lier un point dans le cœur Rust | `Dot` déplace `M`, le segment TikZ suit et le glissement reste contraint. Le test passe en natif et en WASM. |
| **Moteur Manim · fait dans l’Atelier** | Groupes, pistes, temps, formules en tracés, espace et caméra | [Quinze paires triées](../engines/tikz/scenes/paires.py), [cases du gardien](../engines/tikz/scenes/gardien.py) et [sphère coupée par un plan](../engines/tikz/scenes/sphere.py), à l’identique dans les deux sens. |
| **3.9 · dans les fiches : fait, reste l’essai sur téléphone** | Un bloc de fiche, son contrôle, le module dans les packs hors ligne | Une scène Manim lue hors connexion par un élève, sur un vrai téléphone. Vu à 390 px dans un navigateur d’ordinateur. |
| **4.0 alpha** | Gestes de l’élève et contraintes pendant une scène | Tirer un point au doigt, puis reprendre la scène sans saut de cadrage ou d’étiquette. |
| **4.0 bêta** | Mesurer les rendus accélérés, l’édition et la lecture hors connexion | Tester chaque filière sur ses douze animations et dix-neuf pauses, puis la nappe 3D et la perte du GPU. |
| **4.0 Ultimate** | Migrer famille par famille avec diagnostics et retour arrière | Publier la couverture TikZ et Manim vérifiée. Les figures historiques non migrées restent lisibles. |

### Tâches transversales

- **Qualité.** Automatiser les tests à chaque intégration. Comparer un corpus de 60 figures par images, positions et valeurs. Mesurer poids, cadence, mémoire et latence tactile.
- **Atelier.** Proposer la modification directe des points, textes et curseurs, des modules partagés, des diagnostics en arabe et une description accessible de chaque étape.
- **Mathématiques.** Vérifier les propriétés sur des positions variées, signaler un contre-exemple et intégrer progressivement les contraintes spatiales dans Rasm.
- **Sorties.** Imprimer les dessins vectoriels et produire des images ou une vidéo facultative à partir des mêmes poses. L’export texte LaTeX reste indépendant de la lecture.
- **Aide à l’auteur.** Conserver le [banc d’essai](#7-le-banc-dessai). Une éventuelle assistance à la création protège les données des élèves et reste indépendante de l’exécution du moteur.

## 6. Suivre les modèles d'IA

Les modèles changent plus vite que notre moteur. On ne parie donc pas sur un modèle, mais sur ce qui reste utile
quel que soit le modèle : un langage court, une grammaire, des erreurs lisibles, un banc d'essai.

| Quand on observe | On fait |
|---|---|
| un modèle réussit 60 % du banc du premier coup | l'aide de l'atelier propose un brouillon |
| 80 %, sans conseil | elle propose trois figures au choix ; le professeur prend et retouche |
| 95 %, et la relecture d'image fiable | création de séries (une notion, cinq figures), toujours relues |
| un petit modèle libre atteint 80 % | l'aide fonctionne sans service payant, puis hors connexion si l'appareil suit |
| les modèles savent lire une vidéo courte | relecture du rythme, pas seulement des images fixes |
| les modèles échouent encore sur l'espace | on renforce le placement automatique, pas la demande |
| un modèle fait moins bien qu'avant | on garde le précédent : la version du modèle est toujours notée |

**À préparer dès maintenant**, car cela servira à tout modèle :

1. garder chaque paire « demande → programme validé par un professeur » : un jeu d'exemples précieux ;
2. garder aussi les programmes refusés, avec leur message ;
3. ne jamais changer le sens d'un mot de Rasm sans changer de version majeure ;
4. des messages d'erreur courts, stables, avec un code.

## 7. Le banc d'essai

Cent demandes réelles, du collège au bac, écrites par des professeurs. Pour chacune : la phrase à faire comprendre, le
niveau, ce qui doit bouger. Six mesures, jamais réunies en une seule note :

| Mesure | Comment |
|---|---|
| se compile | le compilateur |
| sans conseil | R10 à R14 |
| se dessine à tous les réglages | `node scripts/rasm.mjs --verifie` |
| budget de clarté | les limites de [Atelier.md](guides/Atelier.md#14-le-style-mathix) |
| l'image dit ce que dit la phrase | un modèle qui voit, puis un professeur sur un échantillon |
| mathématiquement vrai | un professeur, toujours |

On note aussi le nombre de tours, la durée et le coût. Vingt demandes restent secrètes, pour qu'on ne règle pas
l'outil sur l'examen.

## 8. Les normes à tenir

| Domaine | Règle | Aujourd'hui |
|---|---|---|
| Versions | SemVer : une figure écrite en 3.x se dessine pareil dans tout 3.x | suivi ; à tester par images |
| Accessibilité | WCAG 2.2, niveau AA ; ce qui bouge seul plus de cinq secondes peut s'arrêter (2.2.2) [13] | bouton de pause, mouvement réduit ; audit à faire |
| Sécurité | le code d'une figure est un texte lu, jamais exécuté ; boucles et profondeur bornées | fait ; essais au hasard à chaque test |
| Vie privée | aucune donnée d'élève vers un service d'IA | aucun appel d'IA aujourd'hui |
| Vitesse | budgets de poids et de temps qui font échouer les tests | à mesurer dès la 3.8 |
| Hors connexion | tout ce que voit l'élève marche sans réseau | fait |
| Qualité du code | un fichier, un sujet ; zéro avertissement ; chaque défaut corrigé a son test | suivi |
| Documentation | chaque exemple des guides est exécuté | fait |
| Licences | n'utiliser que des dépendances libres, notées avec leur version | à inventorier dès la 3.8 |

## 9. La revue trimestrielle

Une demi-journée, quatre fois par an :

- [ ] relancer le banc d'essai sur les nouveaux modèles et noter les résultats ici ;
- [ ] relire le tableau du § 6 : un seuil est-il franchi ?
- [ ] chercher les nouveautés : génération de Manim et de TikZ, écriture contrainte, modèles dans le navigateur ;
- [ ] parcourir les nouvelles versions de JSXGraph, Typst, CeTZ, Manim ;
- [ ] relever les cinq erreurs Rasm les plus fréquentes et améliorer leur message ;
- [ ] regarder dix figures au hasard sur un téléphone ;
- [ ] mettre à jour le § 2, la date en tête, et retirer ce qui n'a plus de sens.

| Revue | Moteur | Banc d'essai | Décision |
|---|---|---|---|
| décembre 2026 | 3.1 | pas encore construit | amorcer les contrôles de qualité |
| Réorientation Ultimate | 3.7.0 | indépendant de la lecture | créer le moteur interne Manim–TikZ et vérifier la scène mixte |
| Premier prototype | 3.8.0 | indépendant de la lecture | conserver les tests du point M pour chaque extension du profil |

## 10. Ce que nous ne ferons pas

- **Publier une figure d'IA sans relecture.** Une figure fausse et belle fait plus de mal qu'une absence de figure.
- **Animer pour animer.** L'avantage de l'animation est modeste ; un mouvement inutile le perd.
- **Externaliser le calcul d’une image.** Les langages, les objets et le temps de la scène Ultimate sont gérés par Rust. Le navigateur fournit les entrées, l’affichage et l’accessibilité.
- **Exécuter des scripts arbitraires.** La compatibilité Manim est explicite, testée et étendue par étapes. Une construction non reconnue reçoit une erreur localisée.
- **Casser les figures existantes.** Le TikZ écrit aujourd'hui doit encore se dessiner dans dix ans.

## Sources

1. Visualisations et apprentissage des mathématiques, méta-analyse de 41 études : [x-mol.com](https://x-mol.com/paper/1837140231402532864)
2. Visualisations dynamiques et statiques, 46 études : [Educational Psychology Review](https://link.springer.com/article/10.1007/s10648-019-09469-1)
3. Höffler et Leutner, 2007, animation et images fixes : [PDF](https://wikicap.ulb.be/images/e/ef/Hoffler_Leutner_2007.pdf)
4. ManiBench, dérive visuelle dans le code Manim : [arXiv 2603.13251](https://arxiv.org/abs/2603.13251)
5. See Before You Code, défauts de disposition : [arXiv 2605.15585](https://arxiv.org/pdf/2605.15585)
6. PRISM, raisonnement spatial et temporel : [arXiv 2605.19382](https://arxiv.org/pdf/2605.19382)
7. TikZilla, petits modèles pour TikZ : [arXiv 2603.03072](https://arxiv.org/html/2603.03072)
8. Génération contrainte par les types : [arXiv 2504.09246](https://arxiv.org/pdf/2504.09246)
9. WebLLM, modèle dans le navigateur : [arXiv 2412.15803](https://arxiv.org/html/2412.15803v2)
10. JSXGraph, nouvelles : [jsxgraph.uni-bayreuth.de](https://jsxgraph.uni-bayreuth.de/home/news/)
11. CeTZ, dessin pour Typst : [github.com/johannes-wolf/cetz](https://github.com/johannes-wolf/cetz)
12. Penrose : [penrose.cs.cmu.edu](https://penrose.cs.cmu.edu/siggraph20)
13. WCAG 2.2, critère 2.2.2 : [w3.org](https://www.w3.org/WAI/WCAG22/Understanding/pause-stop-hide)

À lire aussi : [Code2Video](https://arxiv.org/pdf/2510.01174) (planifier, écrire, critiquer),
[ManimTrainer](https://arxiv.org/html/2604.18364) (récompense sur le code et sur l'image),
[vTikZ](https://arxiv.org/abs/2505.04670v1) (modifier une figure existante),
[SynCode](https://arxiv.org/pdf/2403.01632) (écriture guidée par une grammaire).
