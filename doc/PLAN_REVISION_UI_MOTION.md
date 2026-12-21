# Mathix — Plan de rectification de Révision Express
## Composants, lecture sur téléphone et tablette, animations et effets

**20 décembre 2026 · Plan de travail · Priorité à l’espace élève**

L’élève doit pouvoir commencer ou reprendre une fiche dès le premier écran, comprendre ce qui est attendu dans chaque exercice et suivre une correction sans perdre sa ligne. La lettre de section, la typographie de livre, les formules et le bleu de Mathix restent les repères visuels. Le mouvement sert à repérer une transition, une réponse ou une relation mathématique.

**Décision proposée** — Commencer par les blocs vides, les actions ambiguës et les éléments qui masquent la lecture. Ajuster ensuite les proportions et le rythme des animations. Valider le résultat sur quatre fiches représentatives avant de l’appliquer à tout le catalogue.

Ce document complète le [plan général](PLAN_AMELIORATION_ET_RECTIFICATION.md). Les cases à cocher sont des travaux proposés. Les tailles et durées cibles restent à valider sur appareils physiques.

**Règle visuelle** — Conserver les objets et les commandes existants. Harmoniser leurs proportions, les polices, les couleurs, les espacements et les états visuels. Aucun bouton, menu, panneau ou élément décoratif supplémentaire. Les travaux de logique interne sont à traiter séparément.

## 1. Ce qui a été vérifié

Les **42 fiches actives** utilisent toutes le format Express, rendu dans `#xp`. Le premier chantier concerne donc `views/express.rs`, `assets/css/express.css` et `assets/js/express/runtime.js`. Conserver la compatibilité de l’ancien lecteur `#les` dans `views/revision.rs` et `lesson.css`. Vérifier également la page statique et l’aperçu du Studio sur PC, qui réutilisent les composants Express.

| Inventaire du catalogue | Conséquence sur la conception |
|---|---|
| 357 sections, jusqu’à 20 dans une fiche | Un sommaire qui retrouve immédiatement la section courante est indispensable |
| 1 986 blocs, dont 1 039 idées, 284 cadres et 663 applications | Ajuster chaque famille de composants séparément |
| 480 corrections à une étape, 183 à plusieurs étapes | Simplifier d’abord la correction courte, qui représente 72 % des applications |
| 84 sections avec introduction « Point de départ », dont 30 sans champ objectif renseigné | Prévoir un rendu à une seule colonne quand le deuxième texte manque |
| 44 titres courts contiennent des délimiteurs mathématiques | Produire un titre court lisible pour la barre, le partage et le titre de fenêtre |
| Une seule section possède un bilan explicite | Vérifier que la fin de section reste utile sans bilan |

**Observations en émulation Edge**

- À **375 × 812**, sur « Arithmétique dans ℤ », la notification du chapitre offert recouvre brièvement les commandes du haut. Dans la section A, la première question commence vers le bas de l’écran. La première correction montre deux flèches et « 1 / 1 » alors qu’une réponse reste attendue.
- À **820 × 1 080**, sur « Les nombres complexes » de 2e Bac sciences mathématiques, la barre affiche littéralement `$C$`. Dans la première section, le panneau « Objectif » reste vide après la fin de l’animation. Le texte de l’objectif est intégré au départ. Le deuxième panneau et sa liaison occupent inutilement une grande partie de l’écran.
- Le mode système de réduction du mouvement existe déjà. Après activation, la section suivante s’est affichée sans les animations de titre et de trajet. Préserver ce comportement, puis compléter les essais sur les interactions, les figures et le défilement.
- Les deux largeurs testées ne présentaient pas de débordement horizontal de page sur ces parcours. Les images externes étaient bloquées pendant les essais. La vignette de remplacement a donc été observée, sans évaluation du chargement réel des portraits.

## 2. Organisation visuelle cible

### Premier écran sur téléphone

Exemple de composition pour une fiche déjà commencée. Les intitulés et les valeurs illustrent le comportement souhaité.

```text
‹   Arithmétique dans ℤ         Sommaire   ⋯
──────────────────────────────────────────
A.  Divisibilité et division euclidienne

    Quand dit-on que a divise b ?

    Soient a et b deux entiers…
    a divise b si …
```

- Sur l’accueil, conserver le titre, le portrait, la citation et le sommaire à leur place. Ajuster les marges et la taille du portrait pour faciliter l’accès au contenu.
- Dans une section, garder une rangée de navigation. Préférer la lettre et le titre côte à côte si le titre tient confortablement. Autoriser le titre sur plusieurs lignes. Laisser le reste de l’écran au cours.
- Dans une correction, conserver l’énoncé au-dessus de l’étape active. Les actions doivent indiquer ce qui va se passer. Sur tablette, élargir la zone de calcul dans la limite de la largeur de lecture.

### Proportions proposées

| Composant | Téléphone, 320 à 430 px | Tablette, 768 à 1 024 px |
|---|---|---|
| Barre de lecture | 52 px hors zone sûre | 56 à 60 px hors zone sûre |
| Retour, options, fermeture, flèches | Disque de 34 px, icône de 17 px | Disque de 34 à 36 px, icône de 17 à 18 px |
| Cible des commandes isolées | 44 × 44 px minimum | 44 × 44 px minimum |
| Marges de lecture | 16 à 22 px | 32 à 48 px, colonne de 640 à 700 px maximum |
| Lettre de section | 60 à 80 px, contre 164 px actuellement sous 700 px | 88 à 112 px, contre 232 px dans la règle générale |
| Titre de section | 26 à 31 px, interligne de 1,18 | 32 à 38 px, interligne de 1,2 |
| Corps du cours | 18 à 20 px, interligne de 1,55 à 1,7 | 19 à 21 px, interligne de 1,6 à 1,75 |
| Action secondaire | 34 à 36 px visibles | 36 px visibles |
| Choix de réponse et action principale | 44 px minimum, extensible | 44 px minimum, extensible |

Préserver le zoom de lecture existant de 85 à 135 % et le zoom du navigateur. Les formules et les réponses longues déterminent leur propre hauteur. Dans une formule dense, agrandir la cible seulement si elle ne chevauche pas un autre trou. Sinon, proposer les choix sur une ligne dédiée.

## 3. Rectifications par composant

### R1 · P0 · Barre de lecture, messages et titres

- [ ] Ajuster la marge supérieure du message d’activation existant pour éviter le chevauchement avec la barre. Préserver le retour, le sommaire et les options dès l’arrivée.
- [ ] Employer un libellé mathématique en texte simple dans la barre et le titre de fenêtre. Garder le rendu KaTeX dans le grand titre et le sommaire. Tester les 44 titres concernés.
- [ ] Conserver les boutons Retour et Options à 34 px visibles. Aligner la fermeture du sommaire, les commandes de zoom et les flèches de correction sur la même famille. Vérifier l’espace réellement cliquable.
- [ ] Sous 700 px, la barre masque actuellement le nom de section et le pourcentage. Ajuster la taille de la lettre de section et le contraste des compteurs existants dans le sommaire.

**Acceptation** — À 320 px avec un titre long, Retour et Options restent directement utilisables. Aucun dollar de balisage n’est visible. Le titre complet est accessible en dehors de la barre.

### R2 · P0 · Point de départ et objectif

| Données présentes | Rendu attendu |
|---|---|
| Départ et objectif | Deux contenus lisibles immédiatement. Une liaison courte montre leur relation |
| Départ seul | Un seul bloc sur toute la largeur, sans flèche ou panneau vide |
| Objectif seul | Un seul bloc « Objectif » avec son texte |
| Aucun des deux | Début direct du cours, sans espace réservé |

- [ ] Corriger la génération du composant dans `render_express_view`. Tester les valeurs absentes, vides ou composées uniquement d’espaces.
- [ ] Signaler dans le Studio les départs qui contiennent déjà une consigne d’objectif. Faire relire les 30 sections concernées avant toute séparation du contenu. Ne pas découper automatiquement une formule ou une phrase.
- [ ] Sur téléphone, ramener la liaison verticale de 112 px à 24–36 px. Sur tablette, passer à une colonne si la largeur disponible ou le zoom rend les deux colonnes difficiles à lire.

**Acceptation** — Sur « Les nombres complexes », section A, le texte occupe la largeur utile. Aucune carte grise vide, aucune animation dirigée vers un emplacement vide.

### R3 · P0 · Applications et correction pas à pas

- [ ] Pour les 480 applications à une étape, atténuer le compteur « 1 / 1 » et la flèche désactivée tout en préservant leur lisibilité. Renforcer le contraste de la commande active.
- [ ] Pour les 183 applications à plusieurs étapes, conserver « Étape 2 sur 4 », Précédent et Suivant. Ne dévoiler que le morceau de calcul nécessaire. Laisser les étapes précédentes consultables.
- [ ] Clarifier les états de la commande existante « Choisir une réponse » ou « Voir la réponse ». Une seconde pression rapide sur la même flèche ne doit jamais révéler la solution involontairement.
- [ ] Remplacer l’opacité globale de 12 % du contexte en mode correction par un encadrement de la correction active. Garder la définition précédente lisible et rétablir le focus sur le crayon à la fermeture.
- [ ] Lors d’une ouverture, attendre la mise en page effective de la formule. Défiler uniquement si le contenu utile est hors champ. Annuler le déplacement si l’élève ferme la correction ou commence à défiler.

**Acceptation** — Deux pressions rapides ne sautent aucune étape. Fermer puis rouvrir ne déplace pas l’élève vers une autre application. Le clavier et le toucher déclenchent les mêmes résultats.

### R4 · P0 · Trous, aides et définitions

- [ ] Distinguer les états « À compléter », « Choix ouvert », « À réessayer », « Trouvé », « Réponse consultée » et « Masqué de nouveau ». Employer un indice ou un libellé accessible en complément de la couleur.
- [ ] Un trou en mode `clic` révèle la solution. Aujourd’hui, il appelle `juste(b)`, comme une réponse correcte. Enregistrer une consultation distincte. Le signal envoyé au moteur devra porter l’origine de la révélation. Conserver la lecture des anciens historiques sans en déduire une réussite certaine.
- [ ] Dans `poser`, tenir compte de la zone réellement visible, du zoom et de la barre fixe. Si la bulle ne tient ni au-dessus ni au-dessous du trou, limiter la hauteur de la bulle existante à la zone disponible et autoriser son défilement interne.
- [ ] À la fermeture, remettre `aria-expanded` à jour et restaurer le focus. Échap ferme la bulle en premier, puis la correction à la pression suivante. Conserver la saisie et l’étape.
- [ ] Maintenir l’alignement lors d’une révélation dans une fraction, une racine ou une formule encadrée. Réserver la place nécessaire tant que cela reste compatible avec la largeur de ligne.

**Acceptation** — Sur la dernière ligne visible, toutes les options restent accessibles. Un choix incorrect affiche une aide précise. Une réponse consultée ne reçoit pas le statut de réussite autonome après synchronisation.

### R5 · P1 · Sommaire, reprise et fin de fiche

- [ ] Ajuster la taille de la croix de fermeture existante et renforcer la graisse du titre de section actif. À l’ouverture, placer la section en cours dans la zone visible, même à la vingtième section.
- [ ] Afficher les titres longs sur plusieurs lignes. Garder le numéro et l’avancement alignés.
- [ ] Conserver par fiche et par profil l’identifiant de section, le dernier bloc utile et l’étape ouverte. Restaurer après rendu. Un ancrage explicite dans un lien partagé prime sur le dernier emplacement local.
- [ ] Distinguer retour au programme, accueil de la fiche et section précédente. Le geste de retour ferme d’abord la couche ouverte. Préserver la route de la plateforme et prévoir un comportement défini pour les pages statiques.
- [ ] À la dernière section, harmoniser les marges, la couleur et les dimensions des seules commandes de navigation présentes.

**Acceptation** — Reprendre après une rotation, une fermeture et un changement de compte. Aucun état d’un autre profil ne s’affiche. Le lien partagé ouvre la bonne section sans transmettre de réponses.

### R6 · P1 · Idées, cadres, formules et figures

- [ ] **Idée** — Conserver une question d’ouverture bien identifiable. Réduire les espaces verticaux qui repoussent la première définition hors écran.
- [ ] **Cadre** — Différencier définition, propriété et exemple par un titre et un filet discret. Éviter l’accumulation de fonds, d’ombres et de bordures.
- [ ] **Mathématiques** — Aligner les signes égal, préserver les fractions et exposants. Limiter le défilement horizontal à la formule ou au tableau qui en a besoin. Garder le sens mathématique lorsque les annotations arabes sont affichées.
- [ ] **Figures** — Conserver le chargement différé. Réserver les dimensions avant chargement. Harmoniser les titres, consignes, messages d’échec et commandes de remise à zéro quand ils existent. Autoriser le défilement vertical de la page hors des poignées.
- [ ] **Thèmes** — Le lecteur définit actuellement un fond blanc et un schéma clair. Préparer une palette sombre pour le texte, les formules, les figures et les bulles. L’impression reste sur fond clair.

**Acceptation** — Aucun saut de page à l’arrivée d’une figure, aucune formule coupée, aucune perte de lisibilité en français, avec annotations arabes ou en thème sombre.

## 4. Direction des animations et des effets

**Principe de lecture** — Le texte, les résultats et les commandes sont disponibles dès que leur état le permet. Les animations accompagnent la compréhension. Aucune information essentielle ne doit attendre la fin d’un effet.

### M1 · P1 · Tableau des effets à conserver, raccourcir ou retirer

Les durées actuelles proviennent des règles CSS. Les cibles sont des valeurs initiales à comparer sur téléphone et tablette.

| Interaction | Valeur ou effet actuel | Cible proposée | Intention |
|---|---|---|---|
| Appui sur un bouton | Réactions variables selon le composant | 80 à 110 ms, teinte de fond | Confirmer le toucher sans déplacer la cible |
| Changement de section | Transition de 550 ms, translation de 28 à 36 px | 220 à 280 ms, 8 à 12 px | Signaler le sens de navigation, barre fixe |
| Lettre de section | Gravure de 1 800 ms, point animé depuis −70 px | 260 à 320 ms, déplacement maximal de 6 px | Conserver la signature visuelle sur la première entrée |
| Titre et sous-titre arabe | Entrées de 900 ms avec délais distincts | Texte immédiatement lisible, accent de 160 ms | Éviter deux entrées concurrentes |
| Blocs au défilement | Opacité initiale nulle, 22 px sur 900 ms | Contenu visible par défaut, accent facultatif de 140 ms | Permettre la lecture rapide et le retour en arrière |
| Départ vers objectif | Dernier texte révélé entre 2 350 et 3 100 ms, comète répétée | Deux textes visibles dès le départ, trait dessiné une fois en 320 à 420 ms | Montrer la relation entre les deux notions |
| Ouverture du sommaire | Fondu de 300 ms | 160 à 200 ms, déplacement maximal de 6 px | Repérer le panneau sans déplacer le cours |
| Choix et définitions | Bulle de 180 ms | 120 à 160 ms, fondu simple | Conserver le lien avec le mot ou la formule |
| Bonne réponse | Effet d’encre de 700 ms | 180 à 240 ms, soulignement local | Rendre le résultat lisible immédiatement |
| Erreur | Secousse de 380 ms | Accent de bordure de 140 ms et indice persistant | Expliquer l’erreur sans faire trembler l’équation |
| Correction | Carte de 500 ms et lignes de 550 ms | 180 à 220 ms pour la carte, 120 à 160 ms pour la nouvelle ligne | Montrer exactement où reprend le calcul |
| Progression | Barre de 900 ms | 180 à 240 ms, mise à jour depuis la valeur affichée | Suivre les réponses rapprochées sans accumuler de retard |
| Poignée de figure | Halo de 3 600 ms en boucle | Une ou deux pulsations de 600 ms à la première visibilité | Indiquer une manipulation possible puis arrêter le mouvement |
| Fin de section | Message temporaire de 2 600 ms dans une zone masquée sur téléphone | Accent de 180 ms sur le texte existant du sommaire | Rendre la fin perceptible sur tous les écrans |

### M2 · P1 · Trois séquences à prototyper

**Sélection d’une section depuis le sommaire**

1. À l’appui, fermer le panneau et mettre à jour la section active. Garder Retour et Options stables.
2. Sur les 240 ms suivantes, faire apparaître le nouveau contenu avec un déplacement court dans le sens de lecture. La lettre seule peut assurer la continuité visuelle.
3. Donner le focus au titre sans nouveau défilement. Si le navigateur ne gère pas les transitions de vues, afficher directement la section.
4. Si une nouvelle destination est choisie pendant la transition, garder la dernière intention et nettoyer l’effet précédent.

**Réponse et correction**

1. Au toucher, rendre immédiatement visible le choix ou la réponse. Réserver l’emplacement du résultat.
2. Sur les 180 ms suivantes, confirmer localement la réponse. Pour une erreur, afficher l’explication, conserver les autres choix et annoncer l’état.
3. Au passage suivant, mettre en évidence la nouvelle ligne. Ne pas rejouer les lignes déjà lues, y compris lors d’un redimensionnement ou d’une synchronisation.

**Figure interactive**

1. Lorsque la figure devient visible, indiquer une fois la poignée manipulable.
2. Pendant le déplacement, faire suivre la figure au doigt, au maximum une mise à jour par image. Maintenir les valeurs numériques stables et lisibles.
3. Au relâchement, arrêter le halo et afficher la relation observée si le contenu en fournit une. Suspendre les calculs visuels lorsque la figure sort de l’écran.

### M3 · P0 · Réduction du mouvement et interruptions

- [ ] Conserver `prefers-reduced-motion: reduce` et le contrôle JavaScript `calme()`. Donner la priorité à cette préférence. Rendre le texte, les étapes révélées et les commandes directement dans leur état final.
- [ ] En mouvement réduit, supprimer translation, secousse, zoom, dessin progressif, pulsation et défilement animé. Conserver les indicateurs fixes, libellés, contrastes et annonces de statut.
- [ ] Réagir au changement de préférence sans rechargement. Annuler une animation en cours et rendre visibles les blocs encore en attente. Une figure reste manipulable manuellement.
- [ ] Supprimer les animations décoratives infinies. Suspendre les effets si l’onglet est masqué. Aucun effet d’entrée rejoué à chaque frappe dans l’aperçu Studio, aucun effet à l’impression.
- [ ] Pour les transitions interrompues, vérifier que la classe `xp-vt`, le sens de retour et le nom de transition de la lettre sont correctement nettoyés. La fin d’une ancienne transition ne doit pas interrompre la suivante.

**Acceptation** — Enchaîner cinq changements de section, puis activer la réduction du mouvement pendant une correction. Le dernier titre demandé est visible, la barre reste utilisable, aucun bloc ne reste transparent et la réponse est conservée.

## 5. Plan technique par fichier

Les chemins Rust ci-dessous sont relatifs à `engines/rust/`.

| Fichier | Intervention concrète |
|---|---|
| `mathix_frontend/src/views/express.rs` | Adapter `render_express_view`, `plan_html`, `app_html`, `suite_html` et `blank_html`. Adapter les styles aux contenus à une seule borne et aux corrections à une seule étape. Générer un titre court en texte simple |
| `assets/css/express.css` | Rassembler les variables de lecture et de mouvement sous `#xp`. Regrouper les règles de barre, de section, de correction et de trajet. Réduire les redéfinitions successives |
| `assets/css/perf.css`, `assets/css/motions.css` | Vérifier les priorités de styles, les surfaces tactiles, la réduction du mouvement et l’absence de double transition entre page et section |
| `assets/js/express/runtime.js` | Revoir `aller`, `passer`, `poser`, `juste`, `fermer`, `avancer`, `etapes`, `montrerPas`, `progres` et `figure`. Partager la fermeture des couches et restaurer le focus |
| `assets/js/express/jxg-kit.js`, `jxg-scenes.js` | Suspendre les effets hors écran, libérer les ressources des figures démontées, conserver le déplacement direct |
| `mathix_frontend/src/student.rs`, `store.rs`, `json_engine/src/pedagogy.rs` | Propager l’origine de la réponse, préserver les données historiques, tester la reprise et les calculs par fiche |
| `assets/js/wasm-host.js`, `assets/js/express/static.js` | Vérifier les trois contextes de montage, la reprise, les liens partagés et l’aperçu sans écriture dans la session élève |

### Optimisations internes à contrôler

- Construire une fois un index des trous par section et par étape. Actuellement, `progres` filtre les trous de toute la fiche pour chaque section. Mettre à jour la section modifiée et les deux exemplaires du sommaire. Recalculer intégralement après remplacement du document.
- Regrouper les lectures de dimensions avant les écritures CSS dans `aligner`. Remplacer les délais fixes de 60 ms par une mise en page synchronisée avec le rendu, annulable si le contexte change.
- Supprimer la lecture forcée de largeur utilisée pour relancer la secousse d’erreur. Favoriser opacité et transformation pour les effets courts. Ne pas animer les dimensions d’une formule.
- Déconnecter les observateurs, temporisations et animations d’un lecteur démonté. Prévoir une nouvelle tentative de chargement de figure après retour du réseau.
- Protéger la lecture si JavaScript est retardé, si une transition est rejetée ou si un observateur manque. L’état par défaut du texte doit rester visible.

## 6. Ordre de réalisation et charge indicative

| Lot | Priorité | Actions | Charge estimée | Condition de sortie |
|---|---|---|---:|---|
| 1 · Corriger les incohérences visibles | P0 | R1, R2 | 1 à 2 j | Commandes accessibles, titres propres, aucune borne vide |
| 2 · Fiabiliser les réponses | P0 | R3, R4 | 3 à 5 j | Correction courte claire, choix et consultation distincts, focus restauré |
| 3 · Maîtriser les animations | P0 puis P1 | M3, M1, M2 | 2 à 3 j | Aucun texte retardé, pas de boucle décorative, interruptions sûres |
| 4 · Lecture et continuité | P1 | R5, R6 | 3 à 5 j | Sommaire, reprise, figures, thèmes et fin de fiche validés |
| 5 · Mesures et non-régression | P1 | Instrumentation, tests et revue des trois contextes | 1,5 à 2,5 j | Matrice ci-dessous validée avec preuves |

**Total indicatif de 10,5 à 17,5 jours-personne**, hors réécriture des contenus et délais de validation sur matériel. Les optimisations de la section 5 sont comprises dans les lots correspondants. Les priorités les plus élevées concernent la lecture et l’intégrité des réponses.

## 7. Recette reproductible

### Les quatre fiches pilotes

| Classe et fiche | Scénario | Résultat attendu |
|---|---|---|
| 2e Bac sciences mathématiques · Arithmétique dans ℤ | Ouvrir en invité, choisir A, afficher la première correction, révéler puis masquer | Barre disponible, question visible plus tôt, aucune flèche ambiguë « 1 / 1 » |
| 2e Bac sciences mathématiques · Nombres complexes | Section A, puis dernière des 20 sections, retour au sommaire et reprise | Titre mathématique propre, un seul bloc au départ, bonne section active et visible |
| 2e Bac sciences expérimentales · Calcul intégral | Ouvrir les choix de la première section, se tromper, consulter l’aide, recommencer | Bulle entièrement accessible, progression explicable, alignement conservé |
| 2e Bac sciences expérimentales · Nombres complexes | Tester le bilan de la première section et rouvrir la fiche | Cases conservées pour le bon profil, auto-évaluation distincte du score |

### Matrice de validation

- [ ] **Téléphone** — 320, 375, 390 et 430 px. Tester portrait, paysage, zoom, zones sûres, geste de retour et toucher en bord de cible.
- [ ] **Tablette** — 768, 820 et 1 024 px. Tester rotation, fenêtre partagée, clavier externe et sections longues.
- [ ] **Lecture** — Français, annotations arabes affichées puis masquées, formules imbriquées, texte agrandi à 200 %, thèmes clair et sombre.
- [ ] **Mouvement** — Normal, réduit dès l’ouverture, bascule en cours d’usage, défilement rapide, cinq changements de section, sortie de l’onglet et retour.
- [ ] **Contextes** — Application élève, lien statique et aperçu Studio sur PC. Contrôler l’impression, une figure indisponible et une police chargée tardivement.
- [ ] **Catalogue complet** — Tester les 42 fiches et 357 sections en rendu automatisé. Vérifier les quatre combinaisons de départ et d’objectif avec des données de test, les 480 corrections courtes et les 183 longues.
- [ ] **Mesures proposées** — Au moins 95 % des interactions affichent un premier retour visuel sous 100 ms sur le téléphone de référence. Aucune animation ne bloque la lecture, aucune tâche de rendu d’effet supérieure à 50 ms dans les séquences pilotes. Comparer les traces avant et après sur le même appareil.

### Vérification technique après réalisation

```sh
npm test
npm run test:rust
npm run build:rust -- --wasm-only
node scripts/build.mjs
node scripts/audit.mjs
git diff --check
```

Ajouter les parcours navigateur à la suite de recette. Les contrôles du projet ne remplacent pas les mesures de gestes et d’animations. Suivre séparément l’échec d’audit déjà identifié sur les métadonnées de récompenses dans le plan général.

**Décision de livraison** — Autoriser le déploiement pilote après validation des P0, contrôle des quatre fiches et comparaison visuelle sur téléphone et tablette physiques. Conserver une désactivation des nouveaux effets indépendante de la sauvegarde des réponses, afin de pouvoir revenir au rendu sobre sans perdre la progression.
