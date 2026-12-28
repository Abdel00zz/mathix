# TikZ-Dyna Ultimate 4.0 · moteur interne Manim–TikZ

**Décision d’architecture.** Mathix développe son propre moteur de scènes mathématiques interactives. TikZ décrit des constructions, la syntaxe Manim crée et anime des objets, et Rasm reste disponible pour les auteurs. Les trois entrées partagent les mêmes objets, les mêmes contraintes et le même temps dans un cœur Rust. L’élève peut saisir une construction en plein mouvement, modifier un paramètre et reprendre la démonstration.

**Sans chaîne de compilation externe.** Ouvrir une figure, la modifier, l’animer et la rejouer doit fonctionner sans installation TeX, interpréteur Python, commande `manim`, service de rendu ou vidéo précalculée. Le projet construit le moteur Rust pour les postes natifs et le compile en WebAssembly pour le navigateur lors de sa distribution. Le moteur analyse les sources localement à l’ouverture et à l’édition. Une image d’animation ne relance aucune compilation.

**État réel en [3.8.0](../engines/tikz/src/index.js).** Le [cœur Rust](../engines/rust/scene_mixte/src/lib.rs) lit les deux fragments ci-dessous et anime un point lié. Le laboratoire de l’Atelier et la page autonome utilisent le WASM issu du même code. Aucun programme Python arbitraire n’est exécuté.

**Depuis le 28 décembre 2026.** Une seconde caisse, [manim_engine](../engines/rust/manim_engine/src/lib.rs), lit de vraies scènes Manim. Groupes, transformations de formules, 3D et caméra y sont construits. Elle ne porte pas encore les gestes de l’élève, que garde `scene_mixte`. [Guide](guides/MANIM.md) · [Audit](AUDIT_MOTEUR_2026-12-28.md)

[Feuille de route générale](FEUILLE_DE_ROUTE_MOTEUR.md) · [Contrat de la première scène mixte](contrats/scene-mixte-v1.json) · [API disponible en 3.8](../engines/tikz/README.md)

## 1. La première preuve interactive

Un élève regarde un point glisser le long d’une droite. Il pose le doigt sur le point, l’entraîne au-delà de la limite et s’arrête. Le point reste sur son segment. Le trait le suit, la lettre reste au-dessus et la caméra demeure manipulable. Il revient ensuite à la demi-seconde de son choix.

### Deux sources pour une seule construction

Extraits du [contrat expérimental de la 3.8](contrats/scene-mixte-v1.json). Ouvrir **Essayer TikZ + Manim** dans l’Atelier, puis **Sources** pour modifier les deux textes.

**Construction TikZ**

```tikz
%! point M = (1,1) sur segment (0,1) (4,1)
\draw[blue] (0,0) -- (M);
\node[above] at (M) {$M$};
```

**Mouvement en syntaxe Manim** — fragment du corps de `construct` lu par le [lecteur Rust](../engines/rust/scene_mixte/src/lecture/manim.rs).

```python
p = Dot([1, 1, 0])
self.add(p)
self.play(p.animate.move_to([3, 1, 0]), run_time=2, rate_func=linear)
self.wait(1.4)
```

Le document Mathix lie explicitement `construction.M` au centre de `mouvement.p` sous l’identifiant `sommet`. Le premier impose la contrainte, le second fournit la forme visible et la trajectoire. Une seule position est modifiable. La poignée de saisie reste une zone interactive invisible. La liaison appartient à Mathix et laisse chaque source intacte.

| Action | Résultat vérifiable |
|---|---|
| Observer le départ, puis avancer à 0,5 s, 1 s et 2 s | L’abscisse passe de 1 à 1,5 puis à 2 et à 3. La mesure à 0,5 s distingue la vitesse constante d’un mouvement accéléré. |
| Attendre jusqu’à 3,4 s, puis revenir à 1 s | 1,4 s de repos sans redessiner en boucle, puis retour en $(2,1)$. |
| À 1 s, tirer le point vers $(5,2)$ | La piste du point s’arrête. La projection le fixe en $(4,1)$. Le segment et la lettre suivent le même point. |
| Relâcher, reprendre ou réinitialiser | La reprise repart de la pose contrainte vers la cible sur le temps restant. Réinitialiser retire le geste. Le retour à 1 s redonne alors $(2,1)$. |
| Ouvrir la même scène hors ligne | Même identité, mêmes coordonnées et même ordre d’événements sur le poste natif et dans le navigateur. |

Le [test de référence 3.7](../tests/scene_mixte_reference.test.mjs) conserve le scénario équivalent `M=(3,1) 2s ~lineaire | 1.4s`. Les [tests natifs](../engines/rust/scene_mixte/src/lib.rs) et les [tests WASM](../tests/scene_mixte_wasm.test.mjs) lisent directement les deux sources du contrat. Les [contrôles dans Chrome](../scripts/verifie-scene-mixte.mjs) couvrent le fichier autonome hors connexion et le lancement depuis l’Atelier.

### Ce qui s’exécute en 3.8

- Les [lecteurs](../engines/rust/scene_mixte/src/lecture.rs) valident un point, un tracé, une étiquette, un `Dot` et une séquence de déplacements linéaires et d’attentes. Une erreur localisée interrompt la nouvelle édition. L’ancienne scène reste manipulable.
- La [chronologie](../engines/rust/scene_mixte/src/temps.rs) projette cibles et gestes sur le segment. Chaque geste garde son instant. Revenir en arrière puis modifier la position remplace la suite du journal. Un simple appui conserve cette suite.
- La [passerelle](../engines/tikz/src/mixte/moteur.js) partage un module compilé et isole la mémoire de chaque scène. Les sources passent une seule fois à l’ouverture. Une pose transmet quatre nombres sans reparcourir les textes.
- Le [lecteur](../engines/tikz/src/mixte/lecteur.js) conserve les éléments SVG, les commandes et la poignée clavier et tactile. Le zoom plan et le déplacement sont indépendants. Pendant une attente, en l’absence de zoom, le navigateur anime la barre de progression et réveille le calcul au prochain changement.
- Les figures classiques conservent `Figure` et `figure_engine.wasm`. L’expérience mixte est accessible dans le laboratoire local. Sa sauvegarde dans une fiche, les graphes multi-objets et l’accélération des scènes 3D relèvent des prochains lots.

## 2. Architecture cible du moteur

```text
          TikZ-Dyna                  Manim                    Rasm
              │                         │                       │
        lecture TikZ             lecture Manim           pont Rasm actuel
              └─────────────────────────┼───────────────────────┘
                                        ▼
                  objets nommés, unités, ancres, dépendances
                                        ▼
          gestes et paramètres ──► cœur Rust ◄── horloge et pistes
                                        │
                         état mathématique au temps t
                                        ▼
                 caméra, visibilité, texte et étiquettes
                                        ▼
                       liste de dessin indépendante
                        ┌───────────────┴───────────────┐
                        ▼                               ▼
             navigateur · WASM                  application native · Rust
             SVG, WebGL 2, WebGPU               rendu vectoriel ou wgpu
                        └───────────────┬───────────────┘
                                        ▼
                     lecture, impression, images et mesures
```

### Lecture des langages et édition

| Entrée | Premier périmètre | Extension après validation |
|---|---|---|
| TikZ-Dyna | Point nommé, contrainte sur segment, tracé, couleur, nœud et ancre. Préserver les directives `%!` et les explications des fiches. | Styles hérités, `scope`, boucles, macros bornées, conditions, dégradés, courbes et solides. Mesurer la couverture sur les fichiers du catalogue. |
| Manim | Affectation locale, vecteur numérique, `Dot`, `self.add`, `self.play`, `.animate.move_to`, `run_time`, `linear` et `self.wait`. | `VGroup`, `ValueTracker`, `Create`, `Transform`, `AnimationGroup`, `LaggedStart`, `MathTex`, `TransformMatchingTex`, dépendances déclaratives et caméra 3D. |
| Rasm | Garder la chaîne [Rasm vers TikZ](../engines/rust/rasm/src/lib.rs) et la correspondance avec les lignes de l’auteur. | Construire les objets communs directement lorsque les deux chemins donnent les mêmes résultats. |

Pour chaque commande, consigner sa syntaxe, les arguments admis, les effets sur la scène, les cas refusés et les tests natif/WASM. La syntaxe Manim est analysée par un lecteur dédié avec une liste d’opérations autorisées. Les importations actives, les accès système et les appels arbitraires reçoivent un diagnostic localisé. Borner profondeur, expansions, nombre d’objets et temps de traitement.

Dans l’Atelier, conserver les deux textes, les commentaires et leurs intervalles source. Une édition valide remplace atomiquement les seuls objets affectés. Une erreur garde la dernière pose valide visible, signale la ligne et empêche de publier l’édition invalide. Distinguer la manipulation temporaire par l’élève de l’édition persistante par l’auteur. En cas de construction dérivée, proposer de modifier le paramètre qui la commande.

### Objets, contraintes et temps

- **Identité.** Chaque objet a un identifiant durable, un parent, un repère local, des ancres, un style et un ordre de dessin. Dans le tri des quinze paires, la clé correspond aux deux numéros des boules. Le tri conserve les cartes existantes.
- **Dépendances.** Résoudre les références après lecture des sources. Rejeter initialisations incompatibles, liens ambigus, cycles et écritures concurrentes sans règle explicite. Une unité commune, axe vertical vers le haut, plan $z=0$ pour les figures planes. Convertir en pixels à la projection.
- **Évaluation.** Évaluer `pose(t, paramètres, graine, journal)` dans le même ordre sur les deux cibles. Lire les pistes et les gestes, appliquer les contraintes, mettre à jour les objets dépendants, projeter, placer les étiquettes, émettre les changements de dessin. Les simulations à pas fixe repartent d’un état sauvegardé comprenant la graine.
- **Pistes.** Horloge unique, pistes indépendantes par propriété pour les objets, la caméra et les annotations. Les séquences, groupes parallèles, décalages et pauses partagent le même temps. Un geste suspend la propriété manipulée. L’action « pause générale » fige toute la scène. Une reprise recalcule le raccord depuis l’état visible.
- **Relecture.** Le journal conserve le temps de scène et l’ordre des gestes simultanés. Les effets dépendant du passé, y compris les corrections d’étiquettes, utilisent un pas reproductible ou des poses préparées. À instant, fenêtre et polices identiques, un saut retrouve le même état que la lecture continue.

### Branchement dans le dépôt

| Point actuel | Travail à effectuer |
|---|---|
| [`Figure`](../engines/tikz/src/figure.js), [dimensions](../engines/tikz/src/figure/dimensions.js), [étiquettes](../engines/tikz/src/figure/etiquettes.js) | Introduire un fournisseur commun de poses pour le dessin, les mesures et les états préparatoires. Éviter deux interprétations différentes de la même scène. |
| [Lecteur des fiches](../assets/js/express/tikz-kit.js) et [lecture TikZ](../engines/tikz/src/lecture.js) | Extraire `% etape` et `% bilan` avant de retirer les commentaires. Associer chaque phrase à un marqueur de la chronologie, sous la figure. |
| [`figure_engine`](../engines/rust/figure_engine/src/lib.rs) et [passerelle WASM](../engines/tikz/src/coeur.js) | Préserver l’interface numérique v2 et les opérations 1 à 6. Ajouter une interface de scène versionnée et un module distinct du [`scene.rs` actuel](../engines/rust/figure_engine/src/scene.rs), utilisé pour les collisions. |
| [Horloge](../engines/tikz/src/figure/horloge.js), [lecture](../engines/tikz/src/figure/lecture.js) et [caméra](../engines/tikz/src/figure/camera.js) | Aujourd’hui `camera()` arrête le film actif. Conserver un seul réveil par image et remplacer le film exclusif par plusieurs pistes. Une orbite doit pouvoir démarrer sans annuler le déplacement de $M$. |
| [Rendu](../engines/tikz/src/rendu.js) et [GPU](../engines/tikz/src/gpu.js) | Consommer la même liste ordonnée de primitives pour les moteurs de dessin, le pointage et l’impression. Exposer le chemin réellement utilisé et la raison de tout repli. |

L’interface proposée ouvre les sources UTF-8 une fois et renvoie une référence de scène. Les opérations suivantes modifient un paramètre ou un fragment, demandent la pose à un instant donné et libèrent la scène. Transférer uniquement les tableaux numériques modifiés. Réserver les traitements lourds à un Worker après mesure et écarter les réponses d’une ancienne révision. Le serveur peut fournir des simulations facultatives. Aucun aller-retour réseau ne conditionne une image ou un geste.

## 3. Qualité visuelle et comportement

Les références fonctionnelles retenues sont les objets et groupes de [Mobject](https://docs.manim.community/en/stable/reference/manim.mobject.mobject.Mobject.html), les paramètres de [ValueTracker](https://docs.manim.community/en/stable/reference/manim.mobject.value_tracker.ValueTracker.html), les [mises à jour dépendantes](https://docs.manim.community/en/stable/reference/manim.animation.updaters.mobject_update_utils.html), le décalage de [AnimationGroup](https://docs.manim.community/en/stable/reference/manim.animation.composition.AnimationGroup.html), l’association des termes de [TransformMatchingTex](https://docs.manim.community/en/stable/reference/manim.animation.transform_matching_parts.TransformMatchingTex.html) et les mouvements de [ThreeDScene](https://docs.manim.community/en/stable/reference/manim.scene.three_d_scene.ThreeDScene.html). Ces références servent à écrire les tests de comportement de Mathix.

- **Formes.** Faire correspondre les sous-chemins par rôle, orientation et longueur d’arc. Préserver les contours fermés et les trous. Exiger une association explicite pour les fusions ambiguës. Préférer un fondu court si une transformation géométrique suggère une propriété fausse.
- **Caméra.** Cible, cadrage automatique avec marges, travelling, orbite et zoom continu. Interpoler le logarithme du zoom et les orientations par quaternions. Raccorder vitesse et accélération. Séparer les éléments du monde, les lettres orientées vers le lecteur et les éléments fixes à l’écran.
- **Texte.** Les [métriques Rust actuelles](../engines/rust/math_engine/src/mesure.rs) donnent largeur, hauteur et profondeur. Les prolonger en boîtes, glyphes positionnés et traits de fractions avec identifiants sémantiques. Conserver les polices en local et tester français, arabe et texte bidirectionnel. Le cas témoin fait passer le 23 de $23/49$ au dénominateur de $20/23$ sans déplacer les autres chiffres à tort.
- **Étiquettes.** Suivre l’ancre immédiatement, lisser seulement le décalage relatif et conserver le côté choisi. Anticiper les collisions entre les poses clés. Agrandir le cadre ou avertir l’auteur si aucune place proche ne convient. Aucune pastille opaque ne doit cacher une construction.
- **GPU.** Garder SVG comme référence vectorielle. Regrouper les instances répétées et ne transférer que les transformations modifiées. Tester profondeur, transparence et arcs cachés séparément. Comparer WebGL 2 à [WebGPU](https://www.w3.org/TR/webgpu/) dans le navigateur et évaluer [wgpu](https://docs.rs/wgpu/latest/wgpu/) sur Metal. La scène reste manipulable après perte du contexte graphique.
- **Sortie.** Une capture ou un export facultatif évalue la même scène aux temps `i / fréquence`. L’encodeur reçoit des images déjà dessinées. L’export texte LaTeX reste une commodité pour l’auteur. L’expérience interactive fonctionne indépendamment de ces sorties.

### Direction artistique commune

Un thème central doit donner une valeur par défaut à chaque rôle, de la géométrie de fond jusqu’au résultat. Les couleurs d’un même objet restent stables entre les étapes et les deux filières. Une palette pour l’impression garde les distinctions par la forme, les points ou les tirets.

- **Trait.** Tracé vectoriel avec raccords arrondis, épaisseurs séparées pour le cadre, la construction et le sujet. Ajuster les pointes de flèche à la longueur projetée. Raccourcir le fût jusqu’à la base de la pointe. Stabiliser les pointillés pendant les zooms.
- **Hiérarchie.** Réserver le contraste maximal à l’objet actif. Garder les étiquettes mathématiques nettes et les tailles cohérentes entre la vue générale et le gros plan. Prévisualiser les glyphes réels, les indices et les exposants à 320 pixels.
- **Rythme.** Chaque mouvement indique une relation. Marquer le contact avant la coupe, le changement d’univers avant le dénominateur, la fusion avant la division. Ne lancer un mouvement de caméra que si le cadrage actuel gêne la lecture.
- **Atelier.** Proposer une piste par groupe, une courbe de vitesse, des poignées de trajectoire et des repères « observation », « prévision » et « calcul ». Un mode de contrôle affiche les ancres, les rectangles du texte, le coût de chaque étape et les conflits. Ces indicateurs restent réservés à l’auteur.

## 4. Trajet de la 3.7 vers Ultimate

| Jalon proposé | Travail prioritaire | Condition de passage |
|---|---|---|
| **3.8 · prototype opérationnel** | Lecteurs Rust minimaux, objet commun, contrainte, temps absolu et interaction. | Le [point lié](contrats/scene-mixte-v1.json) passe sur Rust natif et WASM hors ligne. Aucun doublon, aucune commande ignorée et aucun processus externe. |
| **3.9 · composition** | Groupes, comportements liés, temporisation, gestes rejouables et pistes simultanées. Couvrir les boucles, macros, conditions et styles des pilotes. | Les 15 cartes gardent leur identité. Les 49 cases donnent 23 puis 20. Une caméra peut changer de piste sans interrompre les objets. |
| **4.0 alpha · espace et texte** | Géométrie 3D, caméra, transformations par terme et typographie interne. | Les trois états de la sphère sont exacts. La transition de la fraction et le suivi des lettres passent les contrôles de fidélité. |
| **4.0 bêta · accélération et Atelier** | Comparaison SVG/GPU, édition directe, diagnostics, impression, packs et tests sur matériel réel. | Les 12 scénarios de chaque filière conservent leurs 19 pauses. Perte de contexte, mobilité, gestes et reprise sont validés sur les appareils cibles. |
| **4.0 Ultimate · généralisation** | Activation progressive par chapitre. Publier la matrice des commandes prises en charge et les écarts restants. | Chaque scène active est qualifiée sur le chemin interne. Les autres figures existantes gardent un lecteur compatible identifié. |

### Suite du prototype

1. Comparer les temps de réponse sur de vrais téléphones et mesurer la mémoire après cent ouvertures. Étendre les vérifications à Safari et Firefox.
2. Permettre à l’auteur d’enregistrer les deux sources et la liaison dans une fiche, avec un format versionné, une description accessible et un contrôle avant publication.
3. Passer du point unique à une collection d’objets nommés. Utiliser les quinze paires pour vérifier la stabilité des identités, le regroupement et les pistes indépendantes.

### Scènes de qualification

| Scène témoin | Ce qui change | Critère décisif |
|---|---|---|
| [Trier les paires](../public/data/2eme-bac-sc-ex/probabilites/figures/paires.tikz) | Les 15 cartes conservent leurs deux boules pendant le tri. Le regard suit naturellement une paire choisie. | Une carte par paire, 6 vertes, 1 rouge, 8 mixtes. Le retour arrière retrouve les mêmes partenaires. |
| [Une sphère et un plan](../public/data/2eme-bac-sc-ex/geometrie-analytique-espace/figures/coupe.tikz) | La caméra s’arrête au contact, puis s’élève pour révéler le cercle. Les arcs cachés deviennent pointillés. | Pour $R=2$, aucun cercle à $d>2$, tangence à $d=2$, rayon $1{,}6$ à $d=1{,}2$. Le rayon et le centre restent identifiables pendant l’orbite. |
| [Le gardien](../public/data/2eme-bac-sc-math/calcul-probabilites/figures/gardien.tikz) | Les deux tirs construisent la grille. Les 23 cases retenues se déplacent ensemble en conservant leur couleur. | Le dénominateur se lit d’abord sur 49 cases, puis sur 23. On retrouve exactement 20 doubles arrêts. |

Pour les deux cours de probabilités, conserver la convention actuelle. Les objets bougent, le « ? » reste immobile au moins 1,4 seconde, puis vient le calcul. Les explications, les indices et les justifications restent sous la figure. Le professeur peut prolonger la pause. Une scène reste compréhensible quand l’élève avance sans mouvement.

**Épreuve 3D.** Conserver la figure projetée actuelle comme témoin et créer une variante définie en géométrie spatiale. Pour une distance positive, parcourir $2{,}65 \to 2 \to 1{,}2$ dans les deux sens et tester $2\pm10^{-6}$. Contrôler $\Omega M=2$ et $\Omega H\perp HM$ quand la section est un cercle. Rejouer une [orbite franchissant 360°](../engines/tikz/essais/orbite.test.mjs), interrompre au doigt et vérifier le passage des arcs visibles aux arcs cachés.

**Épreuve GPU distincte.** Les trois scènes pédagogiques ne suffisent pas pour démontrer l’accélération. Utiliser également la nappe de maille 36, ses 1 296 facettes, son axe et son étiquette du [banc Chrome](../scripts/bench-tikz.mjs). Enregistrer le pilote et le support effectivement sélectionné. Provoquer une perte de contexte en orbite et comparer la reprise vectorielle, puis l’impression.

## 5. Mesures et critères de livraison

### Mesures de départ

Un passage de `node scripts/bench-tikz.mjs` dans Chrome sans fenêtre sur Apple M1, à une densité simulée de 2×, a produit les résultats suivants. Le pilote déclaré était ANGLE Metal. Le test utilise une zone de 530 pixels CSS, 11 images de chauffe puis 80 images mesurées par scène.

| Scène | Rendu choisi automatiquement | CPU médian | CPU au 95e centile |
|---|---|---:|---:|
| Courbe de 800 échantillons | SVG | 1,4 ms | 2,0 ms |
| Surface à maille 36 avec axe et étiquette | WebGL 2 | 1,2 ms | 1,8 ms |
| Sept paragraphes mathématiques | HTML et SVG | 0,5 ms | 0,8 ms |
| Tirage de deux boules parmi cinq | SVG | 1,4 ms | 2,3 ms |

Le navigateur a fourni environ 60 rappels d’animation par seconde dans les quatre cas. Ces chiffres décrivent ce poste et ce passage. Les coûts varient entre les essais. Avant d’accepter une optimisation, faire cinq passages alternés avec et sans elle, comparer la médiane des passages et vérifier le rendu obtenu.

Le contrôle initial de la 3.7 a porté sur **1 202 fichiers** à 320 et 470 pixels de largeur. Il a échantillonné 46 972 poses d’animation et 21 636 poses de zoom. Les diagnostics géométriques n’ont signalé ni trait barrant une étiquette ni superposition. Ce contrôle par échantillonnage ne garantit pas tous les instants, toutes les polices et tous les appareils.

| Dimension | Objectif proposé pour 4.0 | Vérification |
|---|---|---|
| Mathématiques | Aucun écart sur les résultats exacts. Pour les grandeurs réelles, fixer une tolérance par scène. | Comparer les résultats mathématiques attendus et les invariants en Rust natif et en WASM. |
| Temps | À 60 Hz, 16,67 ms disponibles par image. Viser un 95e centile CPU inférieur à 8 ms et moins de 1 % d’images manquées sur les pilotes. | Mesurer sur ordinateur et téléphone physiques après échauffement, sur 30 secondes et sur cinq minutes. Consigner les appareils et les limites thermiques. |
| Continuité | Même état au même instant. Aucune permutation d’identité. Écart de position inférieur à 0,5 pixel CSS sur les points témoins après un saut. | Comparer lecture directe et reprise à 30, 60 et 120 Hz. Vérifier les franchissements de seuil et les arrêts. |
| Lisibilité | Aucun chevauchement involontaire, aucun masque blanc, aucun changement de côté non prévu. | Tous les instants des pilotes à 60 images/s. Largeurs 320, 375, 470, 768 et 1 440 px. Densités 1×, 2× et 3×. Vérification humaine des cas limites. |
| Sortie | 1080p60 avec un nombre exact d’images et aucun calcul révélé avant sa pause. | Rendu hors ligne à l’instant `i / 60`. Pour un film de 20 secondes, 1 200 images. Valider séparément le profil 4K. |
| Robustesse | Après installation du pack, le lecteur fonctionne hors connexion. Pas de boucle de rendu au repos, pas de croissance continue après 100 montages et destructions. | Désactiver le réseau, couper le GPU, interrompre une requête et alterner les chapitres. |

### Migration réversible

- Conserver l’API `Figure`, les sources et les réglages actuels. Inventorier les commandes utilisées par les 1 202 fichiers et comparer chaque migration au dessin et au comportement de référence.
- Une figure TikZ existante peut revenir entièrement au lecteur 3.7. Une scène mixte exige le lecteur adéquat. Si une commande manque, afficher un diagnostic à l’auteur, sans perdre la partie Manim. Un test de qualification échoue en cas de repli sur le lecteur historique.
- Charger les modules supplémentaires à la demande. Si un nouveau WASM est créé, l’inscrire dans les scripts de [construction Rust](../scripts/build-rust.mjs), [distribution](../scripts/build.mjs) et [packs hors ligne](../scripts/offline-packs.mjs). Synchroniser le numéro du moteur dans [index.js](../engines/tikz/src/index.js) et [express.rs](../engines/rust/mathix_frontend/src/views/express.rs) au moment de livrer la version.
- Comparer les poses clés, la trajectoire, le temps de réponse au geste, le poids distribué et les erreurs d’accessibilité avant d’activer une nouvelle famille de figures. Les performances GPU réelles et la présentation à 120 Hz doivent être mesurées sur le matériel correspondant.

### Vérifications disponibles aujourd’hui

Depuis la racine, après compilation des modules Rust si leurs sources changent.

```sh
npm run build
node --test tests/scene_mixte_wasm.test.mjs tests/scene_mixte_reference.test.mjs tests/probabilites_bac.test.mjs tests/figures_tikz.test.mjs engines/tikz/essais/*.test.mjs
cargo test --release --manifest-path engines/rust/Cargo.toml -p scene_mixte -p figure_engine -p mathix_backend
node scripts/demo-scene-mixte.mjs
node scripts/verifie-scene-mixte.mjs
node scripts/bench-tikz.mjs
```

Le [banc de mesure](../scripts/bench-tikz.mjs) actuel couvre une courbe, une nappe, du texte et une urne dans Chrome. Son chronomètre mesure la préparation CPU et la mise en page. Le premier cycle doit ajouter la mesure de présentation et publier les parcours d’audit des deux largeurs dans le dépôt.

