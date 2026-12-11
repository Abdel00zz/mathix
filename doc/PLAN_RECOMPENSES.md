# Mathix — Récompense et motivation : modèle pédagogique et plan d'intégration

> Décembre 2026 · statut : **proposition à valider** (aucun code livré).
> Périmètre : application Élève, console Admin, moteur `json_engine`, données `public/data/`.

---

## 0. En une page

**Idée directrice : récompenser ce qui fait apprendre, pas ce qui fait cliquer.**
Les points ne mesurent pas le temps passé, ni le nombre de clics. Ils mesurent un effort d'apprentissage *efficace* : se tester plutôt que relire, revenir au bon moment, oser le difficile, chercher sans indice, s'auto-évaluer honnêtement.

Trois indicateurs distincts, chacun avec un sens clair, jamais mélangés :

| Indicateur | Question à laquelle il répond | Évolue | Existe déjà |
|---|---|---|---|
| **Points d'étude** | « Combien ai-je *travaillé utilement* ? » | ne baisse jamais | à créer |
| **Maîtrise** | « Qu'est-ce que je *sais faire* ? » | monte et descend selon les preuves | ✅ `op_chapter_mastery`, progression programme |
| **Mémoire** | « Qu'est-ce que je *retiens aujourd'hui* ? » | décroît avec le temps (oubli) | ✅ `json_engine::retention` |

Les points alimentent :
- **12 paliers**, nommés d'après des savants, de Thalès à Maryam Mirzakhani. On parcourt l'histoire des mathématiques en apprenant.
- **15 distinctions sobres**, qui saluent des *comportements d'apprenant* (persévérer, revenir, être lucide) plutôt que des volumes.

Principe technique clé : **les points sont calculés, pas stockés.** Un module Rust pur recalcule tout à partir des traces de progression déjà synchronisées. Cela apporte :
- aucune double comptabilisation entre appareils ;
- aucune triche par rejeu ;
- un calcul rétroactif pour les élèves existants ;
- un barème réglable à tout moment.

---

## 1. Principes pédagogiques (et ce qu'ils interdisent)

1. **Effet de test.** Se tester rapporte plus que relire : un quiz réussi vaut plus qu'une fiche relue. C'est le même rapport 1 : ½ que dans le modèle de rétention (`weight` 1.0 contre 0.5).
2. **Répétition espacée.** Réussir un quiz *au moment où la mémoire faiblit* (rétention < 80 %) vaut ×1,5. Refaire un quiz réussi une heure plus tôt ne rapporte rien.
3. **Difficulté désirable.** Le difficile rapporte plus. Un échec sur du difficile rapporte quand même, et un échec suivi d'une reprise réussie rapporte encore davantage (« retour gagnant »).
4. **Autonomie sans culpabilité.** Les indices restent encouragés : ils réduisent les points de 10 % chacun, jamais à zéro.
5. **Honnêteté récompensée.** Les auto-évaluations « maîtrisé / correct / à revoir » sont déclaratives. Le barème est conçu pour que **mentir ne paie pas** et que dire « à revoir » paie à terme (voir §4.3).
6. **Le repos fait partie de l'apprentissage.** Il n'y a pas de série punitive : on ne perd rien en sautant un jour. Au-delà d'environ 3 h par jour, les points comptent moitié, puis presque plus, avec une explication (« la mémoire consolide pendant le repos »).
7. **Compétence plutôt que compétition.** Pas de classement public entre élèves. L'élève se compare à lui-même (« ta meilleure semaine »). L'admin et le professeur voient la classe.
8. **Transparence.** Chaque gain s'explique (« difficile ×1,5 · 1 indice −10 % »). Comprendre le barème, c'est comprendre comment on apprend.

**Ce que le système refuse explicitement :**
- les points au temps passé (on laisserait l'app ouverte) ;
- les points au clic ;
- la perte de points ;
- la série brisée qui culpabilise ;
- les récompenses aléatoires (« coffres ») ;
- le classement public ;
- les confettis à chaque action.

---

## 2. Inventaire des signaux : ce que l'app sait déjà, et ce qui manque

| Activité | Signal | Où | Nature | État |
|---|---|---|---|---|
| Fiche de cours | % lu par fiche (monotone) | `progress-revision[k].sheets[path]` | mesuré | ✅ |
| | temps actif, défilement, sections visitées, blocs ouverts | `…signals[path]` (`activeSec`, `scrollPct`, `visitedSections`, `openedBlocks`) | mesuré | ✅ |
| | textes à trous : qualité de cadence par blanc (0,45 / 0,72 / 1,0) | `…signals[path].blankQuality` (`pedagogy::cadence_quality`) | mesuré | ✅ |
| | fiche marquée terminée | `…signals[path].manualDone` | déclaré | ✅ |
| Quiz | essais horodatés : score, total, %, durée | `progress-quiz[k].history[]` | mesuré | ✅ |
| | réponse par question : juste, indice, passée | `progress-quiz[k].attempt.slots[]` (tentative en cours) | mesuré | ⚠️ perdu à la fin de l'essai |
| | difficulté par question | fichier quiz `questions[].difficulty` | contenu | ⚠️ libellés mixtes (`easy`/`facile`), 284 questions sans difficulté en 1re Bac SM |
| Exercices | auto-évaluation, durée, indices utilisés / tout affiché | `progress-exercises[k].exercises[id]` | déclaré + mesuré | ✅ |
| | historique des évaluations d'un même exercice | — | — | ❌ écrasé à chaque évaluation |
| | difficulté de l'exercice | fichier exercice `difficulty` | contenu | ⚠️ 34 exercices sans difficulté en 2e Bac SM |
| Examens nationaux | évaluation par exercice d'épreuve | `progress-exercises["exam-<id>"]` | déclaré | ✅ |
| | barème (points), durée officielle, session | fichier examen `exercises[].points`, `duration`, `totalPoints` | contenu | ✅ |
| | épreuve faite d'une traite, minuteur actif | — | — | ❌ non tracé |
| Concours | meilleur %, essais, date par école et mode | `progress-core.concours` | mesuré | ✅ |
| Cadre référentiel | compétences cochées | `progress-core.masteredSkills` | déclaré | ✅ |
| Régularité | jours d'étude | dérivé des horodatages | mesuré | ✅ (portfolio, onglet Activité) |
| Mémoire | rétention par chapitre, date de révision due | `retention::estimate` | calculé | ✅ |

**À ajouter (petits ajouts rétrocompatibles, à collecter dès maintenant, avant toute interface)** :

| Ajout | Donnée |
|---|---|
| **A1. Historique d'exercice** | `exercises[id].history: [{at, ev, sec, hints}]`, 6 entrées au maximum. Indispensable pour le « retour gagnant » et contre le rejeu. |
| **A2. Réussites de quiz par question** | `progress-quiz[k].okIds: [...]` : questions réussies au moins une fois sans indice. Chaque entrée d'`history` gagne `byDiff: {f:[ok,n], m:[ok,n], d:[ok,n]}` et `hints`. |
| **A3. Séances d'examen** | `progress-exercises["exam-<id>"].sessions: [{start, end, timer, hints, done, total}]` |
| **A4. Normalisation des difficultés** | `facile / moyen / difficile / expert` partout. Une règle d'audit l'impose, comme pour `exerciseCount`. |

---

## 3. La formule générale

```
points(action) = Base(type)
               × D  (difficulté du contenu)
               × Q  (qualité du résultat ou de l'engagement)
               × A  (autonomie : indices)
               × E  (espacement : révision au bon moment)
               × N  (nouveauté : première fois ou amélioration seulement)
puis plafond quotidien doux (§5)
```

Chaque facteur est borné, et chaque gain mémorise la liste de ses raisons (pour l'affichage « pourquoi »).

| Facteur | Valeurs |
|---|---|
| **D** difficulté | facile 1,0 · moyen 1,5 · difficile 2,0 · expert/olympiade 3,0 |
| **Q** qualité | dépend de l'activité (taux de réussite, auto-évaluation, cadence des blancs) |
| **A** autonomie | `max(0,6 ; 1 − 0,10 × indices)` ; « tout afficher » → 0,5 |
| **E** espacement | 1,0 par défaut ; **1,5** si révision faite alors que la rétention du chapitre est < 80 % |
| **N** nouveauté | 1,0 la première fois ; ensuite **seule l'amélioration** est payée (§4) |

**Ordre de grandeur visé : 60 à 80 points par heure d'étude réelle**, quelle que soit l'activité. Aucune activité ne doit être « rentable » au détriment des autres.

---

## 4. Barème détaillé par activité

### 4.1 Fiche de cours (lecture active)

| Élément | Points | Conditions |
|---|---|---|
| Palier de lecture 25 / 50 / 75 / 100 % | 10 chacun (40 par fiche) | temps actif ≥ 35 % du temps de lecture estimé pour ce palier. Sinon le palier compte « survolé » : 2 points. |
| Blanc travaillé (texte à trous) | 1 × qualité de cadence (0,45 à 1) | une fois par blanc et par fiche |
| Fiche complète (100 %, sections toutes visitées) | +10 | une fois |
| Relecture utile | 10 | fiche relue ≥ 50 % alors que la rétention du chapitre est < 80 % ; une fois par cycle de révision |

Temps de lecture estimé : nombre de blocs × 25 s (ou nombre de mots ÷ 180 par minute, une fois la donnée disponible). Une fiche typique de 25 blancs rapporte **≈ 70 points** pour environ 45 minutes.

### 4.2 Quiz

| Élément | Points | Conditions |
|---|---|---|
| Question réussie pour la première fois | facile 2 · moyen 3 · difficile 4 | sans indice ; avec indice ×0,7 ; une seule fois par question (`okIds`) |
| Validation du quiz (≥ 60 %) | +20 | première validation seulement |
| Amélioration du meilleur score | 0,5 point par point de % gagné | ne paie que le delta (refaire 20 fois rapporte au plus 100 %) |
| Rappel espacé réussi (≥ 60 %) | 30 % de la valeur du quiz | ≥ 2 jours après l'essai précédent ; 3 rappels au maximum par quiz (idéal : J+2, J+7, J+21) ; **×1,5** si la rétention était < 80 % |
| « Refaire mes erreurs » | 50 % des points des questions corrigées | une fois par question |
| Anti-hasard | ×0,5 sur l'essai | temps médian < 3 s par question |

La vitesse n'est jamais récompensée : on ne veut pas de pression, seulement écarter le hasard. Un quiz de 20 questions rapporte **≈ 80 points** la première fois, puis environ 25 par rappel espacé réussi.

### 4.3 Exercices (le cœur du travail)

| Élément | Valeur |
|---|---|
| Base par difficulté | facile 20 · moyen 35 · difficile 50 · expert 75 |
| **Q** auto-évaluation | maîtrisé 1,0 · correct 0,85 · à revoir 0,70 |
| **A** indices | −10 % par indice (plancher 0,6) ; tout afficher → 0,5 |
| Durée plausible | si la durée est < 20 % du temps attendu (facile 6 min, moyen 12, difficile 20), le gain compte « survol » : ×0,3, sans distinction. Aucun bonus pour la lenteur. |
| **Retour gagnant** | exercice repris ≥ 1 jour plus tard avec une meilleure évaluation : +60 % de la base. Une fois par exercice. Les reprises sans progrès ne rapportent rien. |
| Calibration (honnêteté) | si les « maîtrisé » d'un chapitre ne sont pas confirmés par le quiz (< 50 %), le facteur Q de ce chapitre est plafonné à 0,85, avec un message bienveillant (« ton quiz dit autre chose, refais un exercice pour trancher »). Rien n'est retiré. |

**Pourquoi l'honnêteté gagne :** déclarer « maîtrisé » au lieu de « à revoir » rapporte au mieux +30 % une fois. Déclarer « à revoir » puis réussir plus tard rapporte 0,7 + 0,6 = **1,3**, en plus de la distinction « Retour gagnant », et un rappel est programmé. Mentir est donc moins rentable que d'être lucide, et la calibration le rend visible.

### 4.4 Examens nationaux (annales)

| Élément | Valeur |
|---|---|
| Exercice d'épreuve | barème officiel × 8 × Q × A. Exemple : un exercice difficile de 12 points maîtrisé sans indice rapporte 96 points. |
| Épreuve complète (tous les exercices évalués dans une même séance, durée ≤ 1,5 × durée officielle) | +60 |
| Conditions réelles (minuteur actif, aucun indice, durée ≤ durée officielle) | ×1,2 sur toute l'épreuve |
| Mode thème (exercice isolé) | même calcul par exercice, sans bonus d'épreuve |
| Refaire une épreuve | seule l'amélioration est payée (retour gagnant par exercice) |

Les épreuves complètes échappent au plafond quotidien : une épreuve de 4 heures est un effort légitime.

### 4.5 Concours et olympiades

| Activité | Points |
|---|---|
| Concours | même logique que le quiz : question réussie pour la première fois × difficulté, amélioration du meilleur % (0,5 point par point de %), rappel espacé (≥ 3 jours, 3 au maximum par école). |
| Olympiades | facteur D = 3 (expert). Un problème « correct » vaut autant qu'un exercice difficile « maîtrisé ». |

### 4.6 Cadre référentiel

| Élément | Points |
|---|---|
| Compétence cochée | 3, en attente de confirmation (déclaratif) |
| Confirmation | +3 quand le quiz du chapitre lié est ≥ 70 % ou qu'un exercice du chapitre est « maîtrisé » |

L'affichage distingue « confirmée » et « déclarée ».

### 4.7 Régularité (sans série punitive)

| Élément | Points | Conditions |
|---|---|---|
| Semaine active | +40 | ≥ 3 jours d'étude réelle (≥ 30 points ou ≥ 15 minutes actives) sur la semaine |
| Pause | aucune pénalité | une semaine sans travail ne retire rien |

Le message de reprise est sans reproche : « Content de te revoir, voici où tu en étais. » Il est déjà prévu par `nudge.rs`.

---

## 5. Garde-fous contre le contournement

| Risque | Parade |
|---|---|
| Rejouer le même quiz | `okIds` (première réussite seulement) et paiement du seul delta du meilleur score |
| Cliquer « maîtrisé » en boucle | historique A1 : les ré-évaluations sans progrès sont gratuites ; durée plausible ; calibration |
| Dérouler une fiche sans la lire | palier conditionné au temps actif ; blancs pondérés par la cadence (déjà mesurée) |
| Laisser l'app ouverte | aucun point au temps ; `activeSec` ignore l'inactivité |
| Synchroniser plusieurs appareils | points **recalculés** depuis l'état fusionné, jamais additionnés par événement |
| Abuser d'une journée | plafond doux : 0 à 250 points à 100 %, 250 à 400 à 50 %, au-delà à 10 % (épreuves complètes exclues) |
| Copier une progression | hors périmètre : la progression reste déclarée par le client, comme aujourd'hui. L'admin voit les incohérences dans le portfolio (calibration). |

---

## 6. Les paliers : la galerie des savants

Douze paliers chronologiques. Chacun débloque une courte notice : une phrase sur le savant et une idée qu'il a apportée, en lien avec le programme quand c'est possible. On parcourt l'histoire en apprenant, dans l'esprit des encadrés « Savant / Histoire » des fiches.

| # | Palier | Seuil (points) | Notice (exemple) |
|---|---|---|---|
| 1 | Thalès | 0 | Les rapports de longueurs (*Tronc commun*) |
| 2 | Pythagore | 100 | Le théorème et les nombres |
| 3 | Euclide | 300 | La démonstration, *Les Éléments* |
| 4 | Archimède | 600 | Encadrer π, ancêtre du calcul intégral |
| 5 | Hypatie | 1 000 | Enseigner les coniques à Alexandrie |
| 6 | Al-Khwarizmi | 1 600 | Al-jabr : l'algèbre et l'algorithme |
| 7 | Omar Khayyam | 2 400 | Équations du 3e degré, géométrie |
| 8 | Ibn al-Banna al-Marrakushi | 3 400 | Marrakech, XIIIe–XIVe siècles : notations, combinatoire |
| 9 | Descartes | 4 700 | La géométrie analytique |
| 10 | Euler | 6 300 | e, les fonctions, les complexes |
| 11 | Gauss | 8 300 | Arithmétique, loi normale, moindres carrés |
| 12 | Maryam Mirzakhani | 11 000 | Première femme médaille Fields (2014) |

**Calibrage**, à partir du contenu réel de la 2e Bac Sciences Expérimentales (15 fiches, 301 questions, 112 exercices, 39 épreuves) :

| Activité | Points (élève assidu) |
|---|---|
| Fiches | ≈ 1 000 |
| Quiz et rappels | ≈ 1 500 |
| Exercices | ≈ 2 500 |
| 10 épreuves | ≈ 2 500 |
| Régularité | ≈ 900 |
| **Total sur l'année** | **≈ 8 000 (palier Euler)** |

Le palier 12 suppose environ 150 heures de travail réel, donc l'élève très investi.

Les seuils et les textes vivent dans `rewards.json` (§9) : on peut les régler sans recompiler.

---

## 7. Les distinctions (comportements, pas volumes)

| Distinction | Condition |
|---|---|
| **Premier pas** | une fiche lue activement en entier |
| **Sans-faute** | un quiz à 100 % au premier essai, sans indice |
| **Retour gagnant** | un exercice « à revoir » repris plus tard et « maîtrisé » |
| **Mémoire longue** | un quiz réussi ≥ 30 jours après sa première validation |
| **Persévérance** | un quiz amené de < 60 % à ≥ 80 % en plusieurs essais espacés |
| **Autonome** | 10 exercices difficiles maîtrisés sans indice |
| **Juge lucide** | auto-évaluations confirmées par les quiz sur 5 chapitres |
| **Explorateur** | tous les blancs d'une fiche travaillés avec une cadence réfléchie |
| **Régulier** | 4 semaines actives consécutives |
| **Chapitre accompli** | fiche lue, quiz ≥ 80 %, ≥ 60 % des exercices du chapitre |
| **Conditions réelles** | une épreuve nationale complète, minutée, sans indice |
| **Annaliste** | 10 épreuves complètes |
| **Cadre confirmé** | toutes les compétences du cadre de la classe confirmées |
| **Concours** | ≥ 70 % dans une école |
| **Esprit d'Olympiade** | un problème d'olympiade traité |

Chaque distinction n'est célébrée qu'**une seule fois**, sobrement. Les distinctions non obtenues sont visibles avec leur condition : savoir ce qui est valorisé guide l'élève.

---

## 8. Restitution

### 8.1 Côté élève (sobre, explicatif, jamais envahissant)

- **En-tête du tableau de bord** : une pastille discrète « Al-Khwarizmi · 72 % vers Omar Khayyam » (anneau fin). Un toucher ouvre **Mon parcours**.
- **Mon parcours** (feuille modale, même grammaire que la modale Paramètres) :
  1. total et palier ;
  2. galerie des savants (débloqués, avec leur notice ; à venir, en silhouette et seuil) ;
  3. répartition par activité (fiches, quiz, exercices, épreuves, régularité) ;
  4. 12 dernières semaines, avec « ta meilleure semaine » ;
  5. distinctions ;
  6. « points disponibles maintenant » (par exemple « Révision à temps sur *Suites* : ×1,5 »).
- **Fin d'activité uniquement** (pas de notification à chaque clic) : une carte de gain dans l'écran de résultat du quiz, après l'auto-évaluation, en fin de fiche et en fin d'épreuve. Exemple :
  > **+46 pts** — 14 bonnes réponses dont 5 difficiles · rappel espacé ×1,5
  > *Pourquoi ?* Se tester au moment où l'on commence à oublier ancre la mémoire.
- **Nouveau palier** : une modale unique, avec le trait du savant, sa notice et la prochaine étape conseillée (reprise de `nextStep`). Son et retour haptique discrets, déjà disponibles (`sound`, `vibrate`).
- **Plafond atteint** : « Belle séance. Au-delà de 3 h, les points comptent moitié : la mémoire consolide pendant le repos. »
- **Rappels** (`nudge.rs`) : le rappel de révision mentionne le bonus (« 10 minutes, points ×1,5 »). Un bilan hebdomadaire optionnel le dimanche : jours actifs, révisions à temps.
- **Arabe** : tous les libellés, noms et notices en français et en arabe (le moteur connaît déjà `is_ar`).

### 8.1 bis Effets visuels : même grammaire que la navigation, coût GPU nul

Les effets de récompense suivent la charte de mouvement de l'app (`--mo-*`, `tokens.css`) :

| Moment | Effet | Durée (bureau / tactile) | Propriétés animées |
|---|---|---|---|
| Carte de gain (fin d'activité) | montée de 8 px + fondu, puis le nombre compte jusqu'au total | 240 / 180 ms, compteur 600 ms | `transform`, `opacity` ; texte du compteur en `requestAnimationFrame`, arrêté hors écran |
| Pastille de palier (en-tête) | l'anneau se remplit du gain | 420 / 300 ms | propriété enregistrée (`@property`) sur un SVG de 40 px |
| Nouveau palier | modale native (même ouverture que Paramètres), trait du savant dessiné | 420 ms | `stroke-dashoffset` sur un seul tracé |
| Distinction | puce qui apparaît dans la carte de gain, sans confettis | 240 ms | `transform`, `opacity` |

Règles :
- **un seul effet à la fois** ; jamais pendant une transition de page ;
- **rien en boucle infinie** ;
- **aucun `filter`, `backdrop-filter` ou `box-shadow` animé** : une ombre se peint une fois sur un pseudo-élément dont seule l'opacité varie (même technique que le halo de bonne réponse du quiz) ;
- `prefers-reduced-motion` : état final immédiat ;
- son et vibration courts, une fois par fin d'activité, désactivables (réglages existants).

### 8.2 Côté admin et professeur

- **Portfolio**, onglet Bilan : points par activité, palier, distinctions, gains récents avec leurs raisons.
  - Le **quadrant effort × maîtrise** guide l'action : beaucoup d'effort et peu de maîtrise signale une difficulté réelle, à accompagner ; peu d'effort et beaucoup de maîtrise signale un élève à défier.
  - **Écart de calibration** (auto-évaluation contre quiz).
- **Liste des comptes** : points de la semaine et palier, à côté de la progression.
- **Pilotage de classe** : médiane hebdomadaire, élèves sans semaine active depuis 14 jours.
- Pas de classement public. Option à trancher : un classement de *progression hebdomadaire*, à activer par l'élève (§12).

---

## 9. Architecture technique

```text
progress-revision / quiz / exercises / core   (état fusionné, déjà synchronisé)
             │            + rewards-meta (difficultés, nb de questions, barèmes, durées)
             │            + public/data/rewards.json (barème v1, paliers, distinctions FR/AR)
             ▼
   json_engine::rewards::op_rewards(req)   ← module PUR, déterministe, testé
             │
             ├─► { total, byKind, byWeek[12], level{idx,name,from,to,pct},
             │     distinctions[], ledger[30 derniers gains + raisons],
             │     opportunities[] (révisions à temps, rappels possibles), capToday }
             │
   Élève : diff avant/après une action → carte de gain ; Mon parcours ; pastille
   Admin : même fonction sur le dossier complet (portfolio) → vérification exacte
   Résumé : progress-core.rewards = { total, level, v, at, seen[] } → liste des comptes
```

| Décision | Raison |
|---|---|
| **Dérivé, non stocké** | idempotent, multi-appareils sans conflit, rétroactif, barème réglable. Seul un *instantané* (`progress-core.rewards`) est écrit, pour la liste admin et pour mémoriser les célébrations déjà vues (`seen`). |
| **Barème dans `public/data/rewards.json`** (versionné `rulesVersion`, valeurs par défaut compilées en secours) | ajustable depuis le Studio sans rebuild WASM |
| **`rewards-meta`** | métadonnées par chapitre générées au build (questions par difficulté, exercices par difficulté, barèmes et durées d'épreuve) et vérifiées par l'audit, comme `exerciseCount`. Le tableau de bord n'a pas à charger les fichiers de contenu. |
| **Même moteur Élève et Admin** | même chiffre partout : c'est la leçon de la « progression globale » |
| **Coût** | recalcul O(traces), quelques milliers d'entrées au plus : négligeable en WASM. Mémorisé par révision du store. |

Points d'accroche dans le code existant :

| Moment | Fichier / action | Effet |
|---|---|---|
| Fin de quiz | `record_quiz_attempt` + vue des résultats | A2 + carte de gain |
| Auto-évaluation | `Action::EvalSave` (exercice et épreuve) | A1, A3 + carte de gain |
| Fiche | enregistrement des `signals` | paliers de lecture et blancs |
| Concours | `record_concours_attempt` | carte de gain |
| Cadre | `toggle_skill_mastered` | déclaré puis confirmé |
| Rappels | `nudge.rs` + `sw.js` | bonus de révision à temps |
| API | `summarizeStudent` (`api/_crdt.js`) | recopie `progress-core.rewards` |
| Admin | `op_student_portfolio`, `op_unify_admin_users` | Bilan et liste |

---

## 10. Plan d'intégration par phases

| Phase | Contenu | Livrable / critère d'acceptation | Charge |
|---|---|---|---|
| **P0 — Données et décisions** | normaliser les difficultés (quiz 1re Bac SM, exercices 2e Bac SM, `easy`→`facile`…) ; `rewards-meta` + règle d'audit ; `rewards.json` v1 ; trancher §12 | audit vert ; 100 % des questions et exercices ont une difficulté | 1–2 j |
| **P1 — Collecte** | A1 historique d'exercice, A2 `okIds` et `byDiff`, A3 séances d'examen (rétrocompatible, synchronisé) | tests de fusion ; aucune régression | 1 j |
| **P2 — Moteur** | `json_engine::rewards` + tests unitaires par règle, tests anti-contournement (20 rejeux ⇒ gain borné, survol ⇒ ×0,3, plafond), élèves types | `cargo test` vert ; même total Élève et Admin | 3 j |
| **P3 — Retour immédiat Élève** | cartes de gain (quiz, évaluation, fiche, épreuve) ; pastille ; Mon parcours ; FR/AR | revue visuelle mobile et ordinateur ; aucune notification hors fin d'activité | 3 j |
| **P4 — Paliers et distinctions** | galerie des savants (notices) ; distinctions ; célébration unique (`seen`) | chaque célébration n'apparaît qu'une fois, sur tous les appareils | 2 j |
| **P5 — Admin et professeur** | Bilan du portfolio, quadrant, calibration, liste, pilotage | chiffres identiques Élève et Admin | 2 j |
| **P6 — Calibrage** | après 3–4 semaines : indicateurs §11 ; réglage de `rewards.json` | écart < 20 % entre activités sur les points par heure | continu |

**Ordre conseillé : P0 et P1 tout de suite.** Plus tôt l'historique est collecté, plus le premier calcul sera juste quand l'interface arrivera.

---

## 11. Mesurer que ça marche (et pas seulement que ça plaît)

| Indicateur | Cible |
|---|---|
| Corrélation points de la semaine ↔ gain de maîtrise la semaine suivante | r > 0,5 (sinon le barème récompense le mauvais effort) |
| Part des points « survolés » | < 5 % |
| Taux de révisions faites à temps (rétention < 80 %) | en hausse |
| Écart de calibration (auto-évaluation contre quiz) | en baisse |
| Part des élèves qui atteignent le plafond quotidien | < 5 % (sinon le plafond est trop bas ou le barème trop généreux) |
| Rétention d'usage J+7 et J+30 | en hausse, sans hausse des séances de plus de 3 h |
| Équilibre entre activités | points par heure réelle de chaque activité dans ±20 % de la moyenne |

---

## 12. Décisions à prendre

| Question | Recommandation |
|---|---|
| Nom de l'unité : « points d'étude », « savoir » ou « XP » ? | « points d'étude » (« pts »), le plus sobre |
| Montrer la galerie des savants aux élèves dès le départ ? | oui : c'est le fil culturel et pédagogique |
| Classement entre élèves ? | non par défaut. Option : progression hebdomadaire, sur activation par l'élève, visible seulement dans sa classe. |
| Attestation imprimable « Mon parcours » (palier, distinctions, chapitres accomplis) ? | oui, en P4 : l'impression A4 existe déjà, utile pour les parents |
| Barème modifiable par le professeur ou seulement par l'admin ? | admin seulement en v1 |
