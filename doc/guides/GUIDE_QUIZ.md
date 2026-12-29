# Guide de création d'un quiz (JSON)
### Version 4.0 — Couverture complète du cours · Difficulté progressive · KaTeX

---

## Mission

À partir d'un cours de mathématiques (PDF, image, texte ou fiche de révision du
chapitre), produire un fichier JSON de quiz qui :

- **couvre toutes les parties cruciales du cours** : aucune notion essentielle
  n'est laissée de côté ;
- **monte en difficulté sans retour en arrière** : de la reconnaissance des
  définitions jusqu'aux cas limites ;
- révèle les ambiguïtés fréquentes et corrige les erreurs courantes avant
  qu'elles s'installent ;
- fait sentir l'importance des résultats-clés et de leurs conditions.

> **Règle absolue : zéro invention.** Chaque question, formule, propriété ou
> notation vient du document source. Ce qui n'est pas dans le cours n'existe pas
> dans le JSON.

> **Type retiré :** les questions « ordonner les étapes » (`order`) ne sont plus
> produites. Une méthode du cours s'évalue par un choix de méthode (QCM) ou par
> une chasse à l'erreur (`error`).

---

## Ce que voit l'élève : la certitude

L'élève valide chaque réponse avec l'un de ces trois boutons, **avant** de voir la
correction. Il n'y a rien à ajouter dans le JSON.

| Bouton | Réponse juste | Réponse fausse |
|---|---|---|
| **Sans hésiter** | acquis | idée fausse, à corriger en premier |
| **En hésitant** | à consolider | point à revoir |
| **Au hasard** | pas encore acquis | point à apprendre |

Le bilan affiche le score, puis « Vraiment acquis » : le nombre de réponses justes données
sans hésiter. Si le temps s'écoule, aucune certitude n'est notée.

Conséquences pour l'auteur :

- **un distracteur doit pouvoir être choisi sans hésiter** : c'est ainsi qu'il révèle une
  idée fausse. Un distracteur absurde ne révèle rien ;
- **l'explication s'adresse aussi à l'élève sûr de lui** : elle dit pourquoi l'idée
  séduisante est fausse, pas seulement quelle est la bonne réponse ;
- **l'énoncé reste sans ambiguïté de langue** : l'hésitation doit venir des
  mathématiques, jamais de la formulation.

---

## Étape 1 — Lire et cartographier le cours

Lire **tout** le cours avant d'écrire la première question.

### 1.1 Extraire les éléments

| Élément du cours | Ce qu'il fournit au quiz |
|---|---|
| Titre, niveau, place dans la progression | Le vocabulaire et les prérequis admis |
| Définitions encadrées | Les questions de fondation |
| Propriétés, théorèmes | Les résultats dont l'élève doit sentir l'importance et les conditions |
| Méthodes | Les choix de méthode et les chasses à l'erreur |
| Exemples résolus | Les erreurs classiques à reproduire dans les distracteurs |
| Conditions, domaines, cas particuliers | Les ambiguïtés calculées |
| Mises en garde explicites | Des Vrai/Faux ciblés |

### 1.2 Répondre à trois questions

1. **Quels sont les 3 à 5 concepts sans lesquels l'élève ne peut rien faire
   dans ce chapitre ?** Ils ouvrent le quiz.
2. **Où les élèves se trompent-ils systématiquement ?** Ces points deviennent des
   chasses à l'erreur ou des ambiguïtés calculées.
3. **Quels résultats semblent évidents mais cachent une condition ou un cas
   limite ?** Ce sont les questions de maîtrise, les plus formatrices.

### 1.3 Dresser la carte de couverture (obligatoire)

Lister **chaque partie du cours**, puis prévoir ses questions avant d'écrire.
Si le chapitre a une fiche de révision (`revisions/*.json`), ses titres de
section sont les parties à couvrir : `node scripts/check-quiz.mjs` les affiche.

| Partie du cours | Notions cruciales | Questions prévues | Paliers |
|---|---|---|---|
| A. Continuité en un point | définition, limite à gauche et à droite | Q1, Q8, Q15 | facile, moyen, difficile |
| B. Fonction définie par morceaux | raccord, paramètre | Q9, Q16 | moyen, difficile |
| … | … | … | … |

Règles de couverture :

- **Chaque partie cruciale reçoit au moins une question.** Une partie sans
  question est un trou dans l'évaluation.
- **Chaque théorème central reçoit au moins deux questions à deux paliers
  différents** : l'une le fait reconnaître, l'autre le fait appliquer ou
  vérifier ses conditions.
- **Aucune partie ne dépasse un quart du quiz.** Le quiz évalue le chapitre,
  pas sa partie la plus facile à questionner.
- Les parties introductives (rappels, prérequis) peuvent n'avoir qu'une
  question de fondation ; la partie « synthèse » se couvre par les questions de
  maîtrise et de dépassement qui croisent plusieurs parties.
- Chaque question porte le champ `notion` : le **titre exact** de la partie du
  cours qu'elle évalue (titre de section de la fiche quand elle existe). Une
  question qui croise plusieurs parties porte celle qu'elle sollicite le plus.

---

## Étape 2 — Architecture du quiz

### 2.1 Quatre paliers, difficulté jamais décroissante

```
Q1  – Q6   FONDATIONS     facile     Définitions, reconnaissance, propriétés directes
Q7  – Q13  CONSTRUCTION   moyen      Calculs, combinaison de 2–3 éléments, choix de méthode
Q14 – Q19  MAÎTRISE       difficile  Synthèse, conditions cachées, chasses à l'erreur
Q20 – Q24  DÉPASSEMENT    difficile  Généralisations, cas limites, ponts vers la suite
```

Le champ `difficulty` prend **uniquement** `facile`, `moyen` ou `difficile`.
Dans l'ordre des questions, la difficulté **ne redescend jamais** : aucune
question `facile` après une `moyen`, aucune `moyen` après une `difficile`.
L'audit et `check-quiz` le vérifient.

| Palier | Questions | Min | Max | `difficulty` | `category` typique |
|---|---|---|---|---|---|
| Fondations | Q1–Q6 | 5 | 6 | `facile` | Définition, Propriété |
| Construction | Q7–Q13 | 6 | 8 | `moyen` | Propriété, Méthode, Application |
| Maîtrise | Q14–Q19 | 5 | 6 | `difficile` | Application, Synthèse |
| Dépassement | Q20–Q24 | 3 | 5 | `difficile` | Dépassement |

**Cible : 21 à 24 questions.**

### 2.2 Ce qui rend une question plus difficile

La progression se construit sur des critères explicites, pas sur une impression :

| Critère | Plus facile | Plus difficile |
|---|---|---|
| Notions mobilisées | une seule | plusieurs, de parties différentes |
| Distance au cours | formulation du cours | situation nouvelle, transfert |
| Étapes de calcul | aucune ou une | plusieurs, avec un choix de méthode |
| Conditions | explicites dans l'énoncé | à vérifier soi-même (domaine, hypothèse) |
| Distracteurs | une confusion de vocabulaire | une erreur de raisonnement plausible |

À l'intérieur d'un palier, ordonner les questions selon ces critères, puis
selon l'ordre du cours à difficulté égale.

### 2.3 Paliers en détail

**Fondations (`facile`)** — L'élève reconnaît. Pas de calcul complexe. Une
erreur ici signifie que le cours n'a pas été lu.
*« Quelle est la définition de… » · « Cette affirmation est-elle vraie ? »*

**Construction (`moyen`)** — L'élève combine 2 ou 3 éléments. Calculs standards.
Les distracteurs exploitent les confusions naturelles.
*« Calculer $f'(x)$ en appliquant… » · « Dans quelle situation cette méthode s'applique-t-elle ? »*

**Maîtrise (`difficile`)** — Plusieurs propriétés mobilisées ensemble.
Ambiguïtés calculées, chasses à l'erreur réalistes. Qui réussit ici maîtrise le
chapitre.
*« Identifier l'étape incorrecte… » · « Cette affirmation est-elle vraie en général ? »*

**Dépassement (`difficile`, catégorie `Dépassement`)** — Analogie,
généralisation, cas limite. Distingue celui qui comprend de celui qui récite.
*« Si on généralise cette propriété à…, que peut-on dire ? »*

### 2.4 Répartition par type (sur 22 questions)

| Type | Part | Sur 22 questions |
|---|---|---|
| QCM (`mcq`) | environ 60 % | 13 à 14 |
| Vrai/Faux (`boolean`) | environ 22 % | 5 |
| Chasse à l'erreur (`error`) | environ 13 % | 2 à 3 |

Au moins une question à **ambiguïté calculée** (`mcq` avec `ambiguity_note`) au
palier maîtrise.

---

## Étape 3 — Structure du fichier

### 3.1 Emplacement et déclaration

```
public/data/<classe>/<chapitre>/quiz/<chapitre>_quiz.json
```

1. Déclarer le quiz dans le manifeste du chapitre
   (`public/data/<classe>/<chapitre>/manifest.json`) :
   ```json
   "quizzes": [
     { "id": "quiz-<chapitre>-01", "path": "data/<classe>/<chapitre>/quiz/<chapitre>_quiz.json", "questionsCount": 22 }
   ]
   ```
   Les nombres de questions (`questionsCount`, `quizCount`) sont ensuite
   recalculés d'après les fichiers par `npm run build`, ici et dans le manifeste
   de classe : ne pas les tenir à la main.
2. Régénérer les métadonnées de récompense : `node scripts/rewards-meta.mjs`
   (l'audit échoue sinon).

### 3.2 Squelette

```json
{
  "questions": [
    {
      "id": "q1",
      "type": "mcq",
      "difficulty": "facile",
      "category": "Définition",
      "notion": "Étudier la continuité en un point",
      "prompt": "Énoncé avec KaTeX : $\\lim_{x \\to a} f(x)$",
      "options": [ … ],
      "explanation": "Justification qui enseigne.",
      "hint": "Facultatif : piste sans donner la réponse."
    }
  ]
}
```

| Champ | Obligatoire | Rôle |
|---|---|---|
| `id` | oui | `q1`, `q2`… unique dans le fichier ; ne plus le changer une fois publié (la progression des élèves y est rattachée) |
| `type` | oui | `mcq`, `boolean` ou `error` |
| `difficulty` | oui | `facile`, `moyen` ou `difficile` |
| `category` | oui | voir étape 7 |
| `notion` | oui | titre de la partie du cours évaluée (carte de couverture) |
| `prompt` | oui | énoncé (KaTeX autorisé) |
| `options` | `mcq`, `error` | 4 options, une seule correcte |
| `isTrue` | `boolean` | `true` ou `false` |
| `explanation` | oui | affichée après validation : elle enseigne |
| `hint` | non | indice proposé avant de répondre |
| `ambiguity_note` | non | note d'auteur sur la source d'ambiguïté (non affichée) |
| `media` | non | figure de la question (étape 8) |

Ne pas écrire `difficultyAuto` : ce champ marque les difficultés estimées par
script sur les anciens quiz.

---

## Étape 4 — Types de questions

### 4.1 QCM (`mcq`) — environ 60 %

```json
{
  "id": "q7",
  "type": "mcq",
  "difficulty": "moyen",
  "category": "Méthode",
  "notion": "Étudier une fonction définie par morceaux",
  "prompt": "Pour quelle valeur de $m$ la fonction $f$ est-elle continue en $1$ ?",
  "options": [
    { "id": "a", "text": "$m = 2$", "isCorrect": true },
    { "id": "b", "text": "$m = -2$", "isCorrect": false },
    { "id": "c", "text": "$m = 1$", "isCorrect": false },
    { "id": "d", "text": "Aucune valeur", "isCorrect": false }
  ],
  "explanation": "On impose $\\lim_{x \\to 1^-} f(x) = \\lim_{x \\to 1^+} f(x) = f(1)$…"
}
```

Règles :

- **Exactement 4 options** (`a`, `b`, `c`, `d`), **une seule** avec
  `"isCorrect": true`. Deux bonnes réponses : l'application n'en reconnaît
  qu'une et compte l'autre comme fausse.
- Chaque distracteur correspond à une **erreur nommée et réaliste** (étape 5).
- Varier la position de la bonne réponse d'une question à l'autre.
- Options courtes (moins de 48 caractères) : affichage en grille 2 × 2 ; plus
  longues : affichage en liste. Garder des options de longueur comparable, pour
  que la bonne réponse ne se repère pas à sa longueur.

#### Ambiguïté calculée (palier maîtrise)

Un QCM dont l'énoncé cache une condition ou un cas limite. Le champ
`ambiguity_note` documente la source de l'ambiguïté pour les relecteurs.

```json
{
  "id": "q15",
  "type": "mcq",
  "difficulty": "difficile",
  "category": "Propriété",
  "notion": "Utiliser les valeurs intermédiaires",
  "ambiguity_note": "La continuité sur l'intervalle fermé est oubliée par la majorité des élèves.",
  "prompt": "…",
  "options": [ … ],
  "explanation": "…"
}
```

Sources d'ambiguïté à exploiter :

- propriété vraie en général, fausse dans un cas particulier ;
- ordre des quantificateurs (« pour tout $x$ » ou « il existe $x$ ») ;
- formule valable seulement sous une condition que l'élève oublie de vérifier ;
- deux réponses qui semblent correctes au premier regard, une seule l'est.

### 4.2 Vrai/Faux (`boolean`) — environ 22 %

```json
{
  "id": "q3",
  "type": "boolean",
  "difficulty": "facile",
  "category": "Propriété",
  "notion": "Reconnaître la continuité sur un intervalle",
  "prompt": "Toute fonction polynôme est continue sur $\\mathbb{R}$.",
  "isTrue": true,
  "explanation": "…"
}
```

Règles :

- une seule idée par affirmation ;
- environ autant de vraies que de fausses sur l'ensemble du quiz ;
- une affirmation fausse reproduit une **erreur réaliste**, jamais une absurdité.

### 4.3 Chasse à l'erreur (`error`) — 2 à 3 questions

Un raisonnement d'élève, réaliste, dont **une seule** étape est fausse. Le
raisonnement complet figure dans `prompt` ; les options désignent les étapes.

```json
{
  "id": "q17",
  "type": "error",
  "difficulty": "difficile",
  "category": "Application",
  "notion": "Calculer une limite",
  "prompt": "Un élève calcule $\\lim_{x \\to +\\infty} \\left(\\sqrt{x^2+1} - x\\right)$ : \\begin{enumerate}\\item $\\sqrt{x^2+1} \\to +\\infty$ et $x \\to +\\infty$ ; \\item donc la limite vaut $+\\infty - (+\\infty) = 0$ ; \\item la limite est $0$.\\end{enumerate} Quelle étape est incorrecte ?",
  "options": [
    { "id": "a", "text": "Étape 1", "isCorrect": false },
    { "id": "b", "text": "Étape 2 : « $+\\infty - (+\\infty) = 0$ »", "isCorrect": true },
    { "id": "c", "text": "Étape 3", "isCorrect": false },
    { "id": "d", "text": "Aucune étape n'est incorrecte", "isCorrect": false }
  ],
  "explanation": "$+\\infty - (+\\infty)$ est une forme indéterminée : on multiplie par la quantité conjuguée…"
}
```

Règles :

- les étapes s'écrivent en liste numérotée
  `\\begin{enumerate}\\item … \\item …\\end{enumerate}` : l'application les
  affiche une par ligne, avec leur numéro ;
- 3 ou 4 étapes, **une seule** fausse, de préférence au milieu du raisonnement ;
- l'erreur est celle qu'un élève fait vraiment (exemples résolus, mises en garde
  du cours) ;
- les options sont **exactement 4** et utilisent `options`. Ne pas utiliser
  `steps`, `isError` ni `context` : l'application ne les affiche pas, et la
  question devient impossible à répondre ;
- l'explication nomme l'erreur et donne l'étape corrigée.

---

## Étape 5 — Construire des distracteurs efficaces

Un bon distracteur n'est pas absurde : c'est la réponse qu'on obtient en
commettant **une erreur précise et prévisible**.

| Type d'erreur | Stratégie |
|---|---|
| Erreur de signe | Changer un $+$ en $-$, inverser une fraction |
| Règle de composition oubliée | Appliquer la règle externe sans dériver l'intérieur |
| Confusion entre deux formules proches | $\ln(a+b)$ au lieu de $\ln(ab)$ |
| Coefficient manquant ou doublé | Omettre le facteur de la dérivée externe |
| Condition de domaine ignorée | Oublier une restriction du type $x > 0$ |
| Inversion de sens | Confondre $f$ et $f^{-1}$, ou $f'$ et $f$ |
| Généralisation abusive | Étendre une propriété hors de son domaine de validité |

> **Test du distracteur :** un élève qui ne maîtrise pas le cours doit être
> naturellement attiré par ce distracteur.

---

## Étape 6 — KaTeX dans le JSON

**Échappement :** dans un fichier JSON, chaque `\` LaTeX s'écrit `\\`.

| LaTeX | JSON |
|---|---|
| `\frac{a}{b}` | `\\frac{a}{b}` |
| `\ln` | `\\ln` |
| `\sqrt{x}` | `\\sqrt{x}` |
| `\vec{u}` | `\\vec{u}` |
| `\lim_{x \to a}` | `\\lim_{x \\to a}` |
| `\mathbb{R}` | `\\mathbb{R}` |
| `\int_a^b f(x)\,dx` | `\\int_a^b f(x)\\,dx` |

- Formule en ligne : `$…$`. Formule centrée : `$$…$$`.
- **`\displaystyle` dans les formules en ligne** qui contiennent `\lim`, `\int`,
  `\sum`, `\prod` ou une fraction : sans lui, indices, bornes et fractions se
  tassent et deviennent illisibles sur téléphone. Un seul `\displaystyle` en
  tête de formule suffit : `$\\displaystyle\\lim_{x \\to 0} \\frac{\\sin x}{x} = 1$`.
  Rien à ajouter dans une formule centrée `$$…$$`.
- **Limites complètes** : toujours la variable et sa valeur,
  `\lim_{x \to a} f(x)`, jamais `\lim f` ni une limite écrite avec une flèche
  (« $f(x) \to 0$ » s'écrit « $\displaystyle\lim_{x \to +\infty} f(x) = 0$ »).
- Raccourcis disponibles (macros de l'application) : `\R`, `\N`, `\Z`, `\Q`,
  `\C`, `\Rstar`, `\Rplus`, `\Nstar`… (liste dans
  `engines/rust/math_engine/src/macros.rs`).
- Retour à la ligne dans un énoncé : `\\\\` dans le JSON (soit `\\` dans
  l'énoncé). Un `\n` est ignoré à l'affichage.
- Liste numérotée : `\\begin{enumerate}\\item … \\item …\\end{enumerate}`.
- Chaque `$` ouvert est refermé.

---

## Étape 7 — Catégories

| Catégorie | Usage | Palier typique |
|---|---|---|
| `Définition` | Termes, concepts de base | Fondations |
| `Propriété` | Théorèmes, formules, règles | Fondations à construction |
| `Méthode` | Techniques, choix de méthode | Construction |
| `Application` | Calculs, mises en œuvre | Construction à maîtrise |
| `Synthèse` | Combinaison de plusieurs notions | Maîtrise |
| `Dépassement` | Généralisations, cas limites | Dépassement |

Écrire ces six valeurs exactement (accents compris).

---

## Étape 8 — Figures d'une question

Quand une question s'appuie sur un graphique, le média se place au niveau de la
question :

```json
"media": {
  "src": "/data/2eme-bac-sc-math/mise-a-niveau/quiz/figures/qcm_lecture_graphique.svg",
  "alt": "Courbe de f avec son asymptote verticale x = 1 et son minimum en (3 ; 2).",
  "position": "bottom",
  "width": "62%",
  "style": { "border": false, "shadow": false, "rounded": true }
}
```

- **Pas de légende dans un quiz** : `caption` et `captionStyle` sont
  interdits. L'énoncé pose la question, la figure la fait comprendre ; une
  légende donnerait la réponse ou ferait doublon.
- **`alt` décrit ce qu'on peut lire, jamais la réponse** : « Courbe coupant la
  droite $y = k$ en trois points », et non « donc il y a trois solutions ». Il
  est lu par les lecteurs d'écran.
- **La figure se lit seule** : étiquettes mathématiques uniquement (`a`, `b`,
  `k`, `𝒞_f`), aucune annotation en mots.
- **Fichier** : de préférence une figure **TikZ** du chapitre
  (`data/<classe>/<chapitre>/figures/q_<nom>.tikz`), avec son `aspect` (largeur ÷
  hauteur de `%! vue`), ou son code dans le champ `code` à la place de `src` ; sinon un SVG dans `quiz/figures/`, fond transparent, texte
  en police de l'application. Jamais de curseur ni de bouton.
- **`width` proportionnelle au `viewBox`** : deux figures de même échelle ont la
  même taille apparente.

---

## Étape 9 — Vérifier avant de livrer

```bash
node scripts/check-quiz.mjs public/data/<classe>/<chapitre>/quiz/<chapitre>_quiz.json
```

Ce script signale :

- **en erreur** : JSON invalide, type inconnu ou `order`, chasse à l'erreur
  écrite avec `steps`, nombre d'options différent de 4, zéro ou deux bonnes
  réponses, `isTrue` absent, difficulté hors vocabulaire ou qui redescend,
  formule KaTeX invalide ou `$` non refermé, figure introuvable, sans `alt` ou
  avec légende ;
- **en avertissement** : nombre de questions, effectif de chaque palier, part et
  équilibre des Vrai/Faux, absence de chasse à l'erreur ou d'ambiguïté calculée,
  parties de la fiche sans question (`notion`).

Puis :

```bash
node scripts/rewards-meta.mjs
npm run audit
```

Enfin, ouvrir le quiz dans l'application et le parcourir en entier, sur
téléphone et sur ordinateur.

---

## Checklist finale

- [ ] Cours lu en entier, éléments extraits (étape 1.1)
- [ ] Trois questions de cartographie répondues avant d'écrire
- [ ] Carte de couverture dressée : **chaque partie cruciale a au moins une
      question**, chaque théorème central au moins deux, aucune partie au-delà
      d'un quart du quiz
- [ ] Champ `notion` sur chaque question
- [ ] 21 à 24 questions
- [ ] Difficulté **jamais décroissante** : `facile` → `moyen` → `difficile`
- [ ] Effectifs des paliers respectés (5–6 / 6–8 / 5–6 / 3–5)
- [ ] Aucune question « ordonner les étapes »
- [ ] 2 à 3 chasses à l'erreur, écrites avec `options`
- [ ] Au moins une ambiguïté calculée (`ambiguity_note`) au palier maîtrise
- [ ] Chaque QCM : 4 options, une seule correcte, distracteurs nommés
- [ ] Vrai/Faux équilibrés entre vrais et faux
- [ ] KaTeX échappé (`\\`), chaque `$` refermé
- [ ] `\displaystyle` dans les formules en ligne avec `\lim`, `\int`, `\sum`, `\prod` ou une fraction
- [ ] Énoncés clairs : une question explicite, terminée par « ? » ou par une consigne, compréhensible sans les options
- [ ] Figures sans `caption`, `alt` descriptif, `width` proportionnelle
- [ ] Chaque explication enseigne, elle ne se contente pas de valider
- [ ] Aucune invention : tout vient du document source
- [ ] Les questions de maîtrise et de dépassement ciblent les ambiguïtés et les
      résultats importants mal compris
- [ ] Quiz déclaré dans les manifestes, `rewards-meta` régénéré
- [ ] `check-quiz` sans erreur, `npm run audit` réussi
