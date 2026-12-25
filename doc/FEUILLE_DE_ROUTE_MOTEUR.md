# Feuille de route du moteur de figures

Où va le moteur (TikZ dynamique, langage Rasm, cœur Rust), dans quel ordre, et comment il profite des
progrès des modèles d'IA sans en dépendre.

Mise à jour : décembre 2026, moteur 3.1. À relire **tous les trois mois** ([§ 9](#9-la-revue-trimestrielle)).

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

**Le but.** Qu'un professeur, seul ou aidé d'un modèle d'IA, obtienne en quelques minutes une figure
animée juste, belle et lisible sur un téléphone modeste, sans connexion.

**Trois paris.**

1. **Un langage qui dit l'intention.** `place milieu(A, B)` se relit, se vérifie et se corrige ; une liste de
   coordonnées, non. Cela vaut pour une personne comme pour un modèle.
2. **Un compilateur qui sait ce qui est raté.** Une erreur a une place, un code, une correction. Un défaut visuel
   aussi : hors cadre, textes superposés, étape trop chargée.
3. **L'IA propose, le compilateur vérifie, le professeur décide.** Quand un meilleur modèle paraît, on le
   branche ; rien d'autre ne change.

**La limite.** « Meilleur moteur du monde » n'est pas une mesure. Cette feuille de route remplace la formule par des
critères : chaque étape a une condition de sortie que l'on peut vérifier.

## 2. Où nous en sommes

| Sujet | État (moteur 3.1) | Manque |
|---|---|---|
| Figures en service | 933 fichiers `.tikz`, tous dessinés par les tests | — |
| Langage | Rasm : 73 fonctions, 40 schémas, étapes, réglages, missions, outils à soi | espace, données, modules partagés |
| Vitesse de compilation | environ 2 ms pour une figure courante, 38 ms pour 450 lignes (poste de développement) | mesure sur téléphone d'entrée de gamme |
| Poids pour l'élève | moteur 115 Ko et cœur Rust 36 Ko, compressés ; Rasm (161 Ko) réservé à l'atelier | un budget vérifié à chaque publication |
| Messages | 6 erreurs, 5 conseils, correction en un clic | messages en arabe |
| Aide à l'IA | vocabulaire, grammaire GBNF, erreurs en JSON | boucle automatique, banc d'essai |
| Finition | pointes, accolades, bandes, étiquettes qui s'écartent | comparaison d'images à chaque changement |
| Accessibilité | texte alternatif, points mobiles au clavier, mouvement réduit respecté | description de chaque étape, audit complet |
| Export | LaTeX, `.tikz` | recompilation par un vrai LaTeX ; vidéo ; image |
| Tests | langage, moteur, guides, fiches ; 6 000 programmes au hasard | lancement automatique sur GitHub (aucun aujourd'hui) |

Une grande partie du dessin est encore en JavaScript ; le cœur Rust place les étiquettes, lisse les courbes et mesure
la lisibilité. Ce partage est mesuré, pas dogmatique : voir l'étape 3.4.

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
| Manim | l'animation mathématique de référence, en vidéo | la même clarté, mais l'élève agit ; export vidéo à l'étape 4.1 |
| Motion Canvas, Remotion | l'animation par le code, avec aperçu | l'aperçu immédiat : fait |
| JSXGraph | géométrie dynamique très active : 3D, cartes, versions régulières en 2026 [10] | la même richesse d'interaction, en moins de lignes |
| GeoGebra | la prise en main sans code | déplacer un objet dans l'aperçu et voir le code changer : étape 3.3 |
| Typst et CeTZ | compilation rapide, dessin proche de TikZ [11] | des messages d'erreur aussi bons |
| Penrose | on énonce des contraintes, le système place [12] | placement par contraintes, mais reproductible : étape 4.0 |
| Asymptote | l'espace, avec précision | l'espace dans Rasm : étape 3.4 |

Rasm s'inspire de leurs idées ; il ne reprend pas leur code.

## 5. Les étapes

Un ordre et des conditions, pas des dates : une étape finit quand sa condition est remplie.

### 3.1 — Le langage et la finition · fait

Rasm, ses conseils, l'atelier à deux langages, la nouvelle finition des traits, les guides vérifiés.

### 3.2 — La confiance

| Travail | Condition de sortie |
|---|---|
| Lancer les tests à chaque envoi sur GitHub | un envoi fautif est signalé avant la publication |
| Comparer 60 figures témoins image par image | un changement de rendu non voulu fait échouer le test |
| Budget de poids et de vitesse dans les tests | moteur de figures sous 160 Ko compressés ; dessin en moins de 16 ms sur un téléphone d'entrée de gamme |
| Recompiler l'export avec un vrai LaTeX | les figures témoins se compilent |
| **Banc d'essai IA** ([§ 7](#7-le-banc-dessai)) | trois modèles notés par le même script |

### 3.3 — L'atelier à deux mains

| Travail | Condition de sortie |
|---|---|
| Déplacer un point dans l'aperçu change sa ligne de code | vrai pour points, textes et curseurs |
| **Demander à un modèle** depuis l'atelier : demande, programme, erreurs renvoyées, au plus trois tours | huit demandes sur dix du banc sans erreur ni conseil |
| Le modèle reçoit aussi l'image de chaque étape et relève les écarts avec la phrase | les défauts semés exprès dans vingt figures sont trouvés |
| Messages et aide en arabe | relus par un professeur |

L'appel au modèle passe par le serveur : la clé n'est jamais dans la page, et **aucune donnée d'élève** n'est envoyée.

### 3.4 — L'espace et la vitesse

| Travail | Condition de sortie |
|---|---|
| Points, droites, plans, solides et sections dans Rasm | le chapitre de géométrie dans l'espace s'écrit sans TikZ |
| Porter en Rust ce que les mesures désignent, et cela seulement | gain d'au moins un tiers sur les figures les plus lentes |
| Description parlée de chaque étape | parcours complet au lecteur d'écran |

### 4.0 — L'intention

| Travail | Condition de sortie |
|---|---|
| Contraintes : `AB = AC`, `d parallèle à (BC)`, « triangle quelconque » | même programme, même image, toujours |
| Vérifier une propriété sur mille positions, et chercher un contre-exemple | une propriété fausse est signalée à l'auteur |
| Figures en modules, partagées entre fiches | une correction profite à toutes les fiches |

### 4.1 — Au-delà de l'écran

Export en vidéo et en image, impression soignée, petit modèle spécialisé si le banc d'essai le justifie.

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
| Vitesse | budgets de poids et de temps qui font échouer les tests | à l'étape 3.2 |
| Hors connexion | tout ce que voit l'élève marche sans réseau | fait |
| Qualité du code | un fichier, un sujet ; zéro avertissement ; chaque défaut corrigé a son test | suivi |
| Documentation | chaque exemple des guides est exécuté | fait |
| Licences | n'utiliser que des dépendances libres, notées avec leur version | à inventorier à l'étape 3.2 |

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
| décembre 2026 | 3.1 | pas encore construit | commencer par l'étape 3.2 |

## 10. Ce que nous ne ferons pas

- **Publier une figure d'IA sans relecture.** Une figure fausse et belle fait plus de mal qu'une absence de figure.
- **Animer pour animer.** L'avantage de l'animation est modeste ; un mouvement inutile le perd.
- **Tout réécrire en Rust par principe.** On porte ce que les mesures désignent.
- **Imiter un autre outil jusqu'au bout.** Rasm vise les mathématiques du collège au bac, pas tout le dessin technique.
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
