# Guide de création d'exercices JSON

> **Statut.** Version 2, adaptée à ce dépôt : chaque règle a été vérifiée contre le moteur
> de rendu (`engines/rust/mathix_frontend/src/views/exercise.rs`, `print.rs`, `math_html.rs`)
> et contre les 498 exercices de chapitre et les sujets d'examen existants.
> Contrôle automatique : `node scripts/check-exercises.mjs` (§ 15), lancé aussi par `npm run audit`.

| Version | Changement |
|---|---|
| 1 | Guide d'origine (fidélité, structure, parties, indices, figures). |
| 2 | Comportements réels du moteur (libellés « Partie I, II… », numérotation après une partie, 3ᵉ niveau perdu sans filet, plus de corrigé). Champs réellement lus. Piège des antislashs JSON. Sujets d'examen. Script de contrôle `check-exercises.mjs` (le `npm run validate:content` cité en v1 n'existait pas). |

---

## 1. Règle d'or : fidélité absolue et rigueur pédagogique

> **Le fichier JSON est une transcription exacte, fidèle et structurée du document source (PDF, image, Markdown).**
>
> - **Interdit** : inventer, ajouter, supprimer ou reformuler le contenu des questions et énoncés ; créer des questions ou sous-questions de sa propre initiative.
> - **Interdit** : laisser des notes éditoriales internes (remarques de manuel, commentaires méta) dans un champ lu par l'élève (`context`, `content`).
> - **Obligatoire** : les solutions présentes dans la source sont **transformées en indices** (`hint`), jamais supprimées ni recopiées telles quelles. L'application n'affiche plus aucun corrigé (§ 9).

Seule la **mise en forme** change : le texte brut devient du JSON et du LaTeX. Les seules libertés sont celles de la § 4.3 : numérotation retirée du texte, libellés de partie retirés, coquille manifeste signalée.

---

## 2. Où vivent les fichiers

```text
public/data/<classe>/<slug-chapitre>/
├── manifest.json        ← liste "exercises" (ordre d'affichage)
├── exercises/
│   ├── ex_01.json
│   └── ex_02.json
├── quiz/ …
└── revisions/ …
public/data/<classe>/pictures/   ← figures de la classe (§ 10)
public/data/<classe>/<chapitre>/figures/ ← figures TikZ du chapitre (§ 10.3)
public/data/classes/<classe>.json ← "exerciseCount" de chaque chapitre (calculé)
```

**Classes** : `1ere-annee-college` · `3eme-annee-college` · `tronc-commun-sc` · `1ere-bac-sc-ex` · `1ere-bac-sc-math` · `2eme-bac-sc-ex` · `2eme-bac-sc-math`.

```json
{
  "exercises": [
    { "id": "ex-suites-01", "path": "data/2eme-bac-sc-ex/suites/exercises/ex_01.json" },
    { "id": "ex-suites-02", "path": "data/2eme-bac-sc-ex/suites/exercises/ex_02.json" }
  ]
}
```

| Règle | Pourquoi |
|---|---|
| L'`id` du manifeste et le champ `id` **dans** le fichier sont identiques. | Une seule référence. |
| L'`id` d'exercice est **unique dans le chapitre** et **ne change plus jamais**. | C'est la clé de progression de l'élève (auto-évaluation, historique, points de récompense). Renommer un id efface la progression. |
| Tout fichier de `exercises/` figure dans le manifeste, et inversement. | Un fichier absent n'est jamais affiché. Un `path` mort fait disparaître l'exercice. |
| Les exercices sont classés **du plus facile au plus difficile** : applications → perfectionnement → synthèse. | L'ordre du manifeste est l'ordre d'affichage. |
| `exerciseCount` de `classes/<classe>.json` = nombre d'exercices du manifeste. | C'est le dénominateur de la progression (portfolio, liste des élèves). `npm run build` le recalcule et `npm run audit` le vérifie : ne pas le modifier à la main. |

**Nommage des nouveaux fichiers** : `ex_01.json`, `ex_02.json`… et `id` `ex-<slug>-01`. Les fichiers existants gardent leur `id` (`ex_01`, `ex-01`, `ch1-ex2`…) : ne pas les « normaliser ».

---

## 3. Structure d'un exercice

```json
{
  "id": "ex-suites-01",
  "difficulty": "moyen",
  "theme": "suites",
  "topic": "Suites - Suite définie par une intégrale",
  "context": "Soit $(u_n)$ la suite définie par $u_n = \\displaystyle\\int_0^1 \\frac{x^{n}}{1+x}\\,dx$.",
  "questions": [ … ]
}
```

| Champ | Obligatoire | Rôle réel dans l'application |
|---|---|---|
| `id` | oui | Clé de progression (§ 2). |
| `difficulty` | oui | `facile`, `moyen` ou `difficile`, et rien d'autre. Affichée dans l'en-tête et utilisée par le barème de récompenses. `npm run audit` refuse tout autre libellé. |
| `theme` | conseillé | Slug du chapitre (ou thème d'examen) : sert aux filtres par thème. |
| `topic` | conseillé | Libellé « Thème - Sous-thème » affiché dans le Studio. |
| `context` | si la source a un énoncé introductif | Énoncé global, affiché en tête (§ 5). |
| `questions` | oui | Questions, blocs `partie` et blocs `text`, dans l'ordre de la source. |
| `media` | si figure globale | § 10. |
| `examenYear`, `examenSession` | pour un exercice tiré d'un examen | Provenance (`2024`, `"Normale"` / `"Rattrapage"`) : elle ne doit pas vivre seulement dans le nom du fichier. |
| `requiresRedaction` | non | Métadonnée conservée, non lue par l'application. |
| `sessionDate` | non | Métadonnée conservée, **non lue** par l'application (pas de chronomètre associé). |

---

## 4. Les questions

### 4.1 Les quatre formes

**Cas 1 — question simple** (par défaut, si la source ne découpe pas en `a)`, `b)`…) :

```json
{ "id": "q1", "content": "Calculer $u_0$.", "hint": "…" }
```

**Cas 2 — introduction + sous-questions** (la source a un texte entre le numéro et les `a)`) :

```json
{
  "id": "q2",
  "content": "Soit $f(x) = x^2 - 3x + 2$.",
  "subQuestions": [
    { "id": "q2a", "content": "Calculer $f(0)$ et $f(1)$.", "hint": "…" },
    { "id": "q2b", "content": "Factoriser $f(x)$.", "hint": "…" }
  ]
}
```

**Cas 3 — conteneur sans texte propre** : uniquement si la source passe **directement** de `3.` à `a)`. Le `content` est alors une chaîne vide :

```json
{
  "id": "q3",
  "content": "",
  "subQuestions": [
    { "id": "q3a", "content": "Déterminer les réels $a$, $b$ et $c$.", "hint": "…" },
    { "id": "q3b", "content": "En déduire une factorisation de $P(x)$.", "hint": "…" }
  ]
}
```

**Cas 4 — sous-sous-parties `i.`, `ii.`** : il n'y a pas de 3ᵉ niveau (§ 7). Les fusionner au niveau `subQuestion`, dans l'ordre :

```json
{
  "id": "q2",
  "content": "Soit $(u_n)$ la suite définie par …",
  "subQuestions": [
    { "id": "q2a", "content": "Montrer que $u_n > 0$ pour tout $n$.", "hint": "…" },
    { "id": "q2b", "content": "En déduire la convergence de la suite.", "hint": "…" }
  ]
}
```

### 4.2 Règles

- **Pas de sous-question artificielle.** `subQuestions` n'existe que si la source découpe réellement la question.
- **Une sous-question a toujours un `content`.** Ne jamais créer une sous-question vide pour porter un indice : elle s'affiche comme une ligne « a. » vide avec son bouton « ? ». L'indice se met sur la question elle-même (`hint` est lu aussi sur une question qui a des sous-questions).
- **Ne jamais omettre `content`** sur une question, ne jamais l'inventer, ne jamais reformuler l'énoncé.
- **Blocs `text`** : un texte intercalaire **non numéroté** de la source (« On admet que… », « Dans la suite, on pose… ») entre deux questions devient `{ "id": "t1", "type": "text", "content": "…" }`. Il ne prend pas de numéro.
- **`number`** (facultatif) force le numéro affiché d'une question quand la source saute un numéro.

### 4.3 Numérotation et ids

Le moteur **génère** les numéros `1.`, `2.`… des questions et les lettres `a.`, `b.`… des sous-questions.

- ❌ Ne jamais écrire `1)`, `2.`, `a)`, `b.`, `•` au début d'un `content` : ils s'afficheraient en double.
- Les `id` des questions ne servent ni à la progression ni à l'affichage, sauf pour la numérotation des parties (§ 6). Ils doivent quand même refléter la position dans la source et être **uniques dans le fichier**. C'est utile pour le Studio, la relecture et les références croisées :

| Contexte | Question | Sous-question |
|---|---|---|
| Exercice **sans** parties | `q1`, `q2`… | `q1a`, `q1b`… |
| Exercice **avec** parties | `p1q1`, `p1q2`, `p2q1`… | `p1q1a`, `p2q1b`… |
| Question sans numéro (exercice court) | `q1`, `q2`… dans l'ordre | — |

> Éviter les ids courts réutilisés d'une question à l'autre (`a`, `b`, `1a`…). Le script le signale (avertissement).

---

## 5. Le champ `context`

Il isole l'énoncé introductif qui pose le cadre de **tout** l'exercice.

```json
{
  "context": "Soit $f$ la fonction définie sur $]0;+\\infty[$ par $f(x) = x + \\ln x$.",
  "questions": [
    { "id": "q1", "content": "Calculer $\\displaystyle\\lim_{x \\to 0^+} f(x)$.", "hint": "…" }
  ]
}
```

❌ Ne pas mettre l'énoncé global dans `q1.content`. Un énoncé propre à une partie va dans le bloc `partie` (§ 6).

---

## 6. Les parties (`type: "partie"`)

Quand la source découpe l'exercice en **Partie I / Partie II**, **A / B**, **1ʳᵉ partie**…, la partie est un **bloc séparateur frère des questions**, jamais un conteneur.

```json
{
  "questions": [
    { "id": "p1", "type": "partie", "content": "On considère dans $\\mathbb{C}$ l'équation $(E) : z^2 - 2iz + \\alpha = 0$." },
    { "id": "p1q1", "content": "", "subQuestions": [ … ] },
    { "id": "p1q2", "content": "…", "hint": "…" },

    { "id": "p2", "type": "partie", "content": "Le plan complexe est rapporté à un repère orthonormé direct." },
    { "id": "p2q1", "content": "", "subQuestions": [ … ] }
  ]
}
```

Ce que fait le moteur :

| Élément | Comportement réel |
|---|---|
| Libellé du badge | **« Partie I », « Partie II »…** (chiffres romains, dans l'ordre des blocs). Pour reprendre exactement le libellé de la source (« Partie A », « Problème »), le mettre dans `title` : `{ "id": "p1", "type": "partie", "title": "Partie A", "content": "…" }`. |
| Affichage du badge | Seulement s'il y a **au moins deux** parties, ou si le bloc a un `title` ou un `content`. |
| `content` du bloc | Énoncé propre à la partie, affiché sous le badge (il accepte une `media`). |
| Numérotation des questions | Elle **repart à 1** après la partie si la première question qui suit a un id de début de partie : `p2q1`, `p3q1`, `qb1`, `qII1`, `r1`, `s1`… (lettres, puis `1`). Sinon elle **continue** (`q5`, `q6`…). Choisir l'id selon ce que fait la source. |
| Couleur | Une seule, sobre, pour toutes les parties. |
| Impression | Mêmes libellés et même numérotation. |

Conséquences :

- ❌ `"content": "Partie 1 : On considère…"` → le libellé s'affiche deux fois. ✅ `"content": "On considère…"`, avec `"title": "Partie 1"` si le libellé exact compte.
- ❌ `"content": "I- Soit $a$ un complexe…"` → retirer le `I-`.
- Un bloc `partie` **n'a pas** de `subQuestions` (erreur bloquante) ni de `hint`.
- Une source qui n'écrit qu'un titre nu (« Partie 1 ») : `"content": ""`, seul le badge s'affiche.
- `"type": "header"` est accepté comme synonyme de `"partie"` (anciens fichiers) ; écrire `"partie"`.

---

## 7. Profondeur maximale : 2 niveaux

> ⚠️ **Le rendu s'arrête à `question > subQuestion`.** Un `subQuestions` placé dans une sous-question est chargé mais **jamais affiché**, ni à l'écran ni à l'impression. Aucun mécanisme ne le récupère : le contenu est perdu en silence. `check-exercises.mjs` en fait une erreur bloquante.

Une source à trois niveaux (Partie → `1)` → `a)`) s'aplatit : la partie devient un bloc `partie`, le `1)` une question, le `a)` une sous-question.

❌ Trois niveaux, `a)` et `b)` invisibles :

```json
{ "id": "p2", "content": "Partie 2 : …", "subQuestions": [
    { "id": "p2q1", "content": "On pose $Z = …$", "subQuestions": [
        { "id": "p2q1a", "content": "Vérifier que…" },
        { "id": "p2q1b", "content": "Montrer que…" }
    ]}
]}
```

✅ Deux niveaux et un bloc partie :

```json
{ "id": "p2", "type": "partie", "content": "…" },
{ "id": "p2q1", "content": "On pose $Z = …$", "subQuestions": [
    { "id": "p2q1a", "content": "Vérifier que…", "hint": "…" },
    { "id": "p2q1b", "content": "Montrer que…", "hint": "…" }
]}
```

Sans partie dans la source, des `i.`/`ii.` sous un `b)` se fusionnent au niveau `subQuestion` (Cas 4).

---

## 8. Le champ `hint` : philosophie et rédaction

### 8.1 Principe

> **Lire tout l'exercice avant de rédiger les indices.** Un indice s'appuie sur la logique de l'exercice : résultats des questions précédentes, outils déjà introduits.

Un bon indice **oriente** sans donner la réponse. Il répond à « Par où je commence ? » ou « Qu'est-ce que je n'ai pas vu ? ». Il est masqué par défaut : l'élève l'ouvre avec le bouton « ? ».

| Situation dans la source | Action |
|---|---|
| Ni indice ni solution | Pas de `hint` : ne rien inventer. |
| Un indice partiel | Le reprendre fidèlement, le reformuler s'il est trop direct. |
| Une solution complète | **Obligatoire** : la transformer en chemin de réflexion. |

**Coquille manifeste de la source** (borne ou coefficient faux) : ne pas commenter dans `content`. Soit rectifier l'énoncé selon la consigne éditoriale retenue, soit avertir discrètement dans le `hint`.

### 8.2 Ce qu'un indice fait, et ne fait pas

| ✅ Il fait | ❌ Il ne fait pas |
|---|---|
| Rappelle un outil ou un résultat vu plus tôt. | Donner la réponse finale, même reformulée. |
| Oriente vers l'approche sans la nommer entièrement. | Dérouler toutes les étapes du calcul. |
| Alerte sur un piège fréquent. | Dépasser une ou deux phrases. |
| Débloque la **première** étape seulement. | Recopier la solution du manuel. |

### 8.3 Style : direct, en texte simple

- Une à deux phrases, comme un professeur qui glisse un conseil.
- Texte simple et formules `$…$`. **Pas de commandes** `\method`, `\step`, `\tip`, `\conclusion` dans un nouveau contenu. Le moteur les affiche en pastilles, mais elles alourdissent l'indice. Elles restent tolérées dans les anciens fichiers, et le script les compte.
- Pas de tableau ni de formule centrée `$$…$$` dans un indice.

### 8.4 Exemples

**Limite en $0^+$ avec logarithme** — Calculer $\lim_{x \to 0^+} f(x)$ avec $f(x) = x + \frac12 - \ln x + \frac12(\ln x)^2$.

```text
❌ "Quand x→0⁺, ln x → -∞, donc (ln x)² → +∞ et f(x) → +∞."
✅ "Quel terme domine quand $x \\to 0^+$ ? Comparez $(\\ln x)^2$ et $\\ln x$."
```

**« En déduire »** — En déduire que $\lim_{x \to +\infty} f(x) = +\infty$.

```text
❌ "x tend vers +∞ et ln x aussi, donc f(x) → +∞."
✅ "Reprenez l'expression établie à la question précédente : comment se comporte chaque terme quand $x \\to +\\infty$ ?"
```

**Identité remarquable** — Montrer que $f(x) - x = \frac12(\ln x - 1)^2$.

```text
❌ "Développez ½(ln x − 1)² = ½(ln x)² − ln x + ½ et vous retrouvez f(x) − x."
✅ "Calculez $f(x) - x$ directement. Reconnaissez-vous une identité remarquable ?"
```

---

## 9. Barème, et pas de corrigé

- **`bareme`** (ou `points`), sur une question ou une sous-question, en points : `0.5`, `1.25`. Il s'affiche en petite étiquette « 1,25 pt » juste avant le bouton « ? ». Sur mobile, il suit le texte. Il est imprimé et masquable par l'élève.
- **Plus de corrigé.** Le champ `correction` n'est plus affiché nulle part, ni à l'écran ni à l'impression. N'en écrivez pas. La solution de la source devient un indice (§ 8). Le script signale tout `correction` restant.

---

## 10. Figures et médias

### 10.1 Règle

- **La source a une figure** (courbe donnée, repère, solide, arbre, tableau graphique…) : la mentionner **obligatoirement** via `media`, et la **recréer** proprement, de préférence avec le **moteur TikZ** (§ 10.3), sinon en SVG vectoriel. Proportions exactes, étiquettes lisibles sans chevauchement, typographie mathématique, palette sobre du projet.
- **La source n'a pas de figure** (l'énoncé demande de tracer $\mathcal{C}_f$) : pas de `media`.

### 10.2 Champ `media`

```json
{
  "media": {
    "src": "/data/2eme-bac-sc-ex/pictures/ex_01_courbe_f.svg",
    "position": "right",
    "width": "35%",
    "alt": "Courbe de f sur [0;4] avec sa tangente en A(1;2)",
    "caption": "Figure 1",
    "border": true,
    "shadow": true
  }
}
```

| Champ | Rôle |
|---|---|
| `code` | À la place de `src` : le code TikZ de la figure, écrit dans le contenu (§ 10.3). |
| `src` | Image (`png`, `jpg`, `gif`, `svg`, `webp`) ou figure (`.tikz`, `.py`). Chemin depuis `public/` (`/data/<classe>/pictures/ex_<n°>_<description>.svg`). Le fichier doit exister : sinon, erreur bloquante. Le dossier `pictures/` existe pour `1ere-bac-sc-math`, `2eme-bac-sc-ex` et `2eme-bac-sc-math`. Le créer pour une autre classe. |
| `position` | `top` (défaut), `bottom`, `left`, `right`, `inline`, `inline-right`, `float-left`, `float-right`. `center` est lu comme `bottom` : ne pas l'utiliser. |
| `width`, `height`, `maxHeight` | `35%`, `240px`… |
| `alt` | **Obligatoire** : description précise (accessibilité, et texte de secours si l'image ne charge pas). |
| `caption`, `captionStyle` | Légende (LaTeX accepté). `captionStyle` : `{ "align": "center", "size": "sm" }`, avec `align` = `left`, `center` ou `right` et `size` = `xs`, `sm`, `md` ou `lg`. Autorisée dans un exercice ; **interdite dans un quiz** (elle donne la réponse). |
| `border`, `shadow`, `autoFit` | Cadre, ombre, ajustement automatique à la largeur. |

`media` se place sur l'exercice (figure globale), sur un bloc `partie`, sur une question ou sur une sous-question. Une **liste** de figures est acceptée : `"media": [ {…}, {…} ]`.

Privilégier un fichier **local** : une URL externe peut disparaître et ne fonctionne pas hors ligne.

### 10.3 Figure du moteur TikZ

Une figure s'écrit en TikZ dans `public/data/<classe>/<chapitre>/figures/ex_<nom>.tikz`, puis se place comme une image. Elle est nette à toute taille, ses étiquettes sont de vraies formules, elle suit le thème sombre, elle s'imprime et elle marche hors ligne. Le même champ `media` marche dans un quiz.

```json
{
  "media": {
    "src": "data/2eme-bac-sc-ex/suites/figures/ex_escalier.tikz",
    "position": "right",
    "width": "42%",
    "aspect": 1.5,
    "alt": "Courbe de f, droite y = x et premiers termes de la suite",
    "caption": "Courbe de $f$ et droite $y=x$"
  }
}
```

| Champ | Rôle |
|---|---|
| `aspect` | Largeur divisée par hauteur de la ligne `%! vue xmin:xmax ymin:ymax`. La page garde la place : rien ne saute. |
| `recit` | `true` si la figure a des étapes (`% etape`) : elle se construit une phrase à la fois, et `caption` devient sa question, placée au-dessus. |

**Sans fichier.** Le code peut s'écrire dans le champ `code`, à la place de `src`. C'est ce que fait le bouton
**Figure TikZ** du Studio, dans la fenêtre « Images et figures » :

```json
{ "media": { "code": "%! vue 0:4 0:3\n\\draw[->] (0,0) -- (4,0);", "alt": "Un axe gradué", "position": "right", "width": "42%" } }
```

Dans un texte, `\image[width=60%]{data/…/figures/ex_courbe.tikz}` pose la même figure, et un bloc
`\begin{tikzpicture}…\end{tikzpicture}` se dessine sur place. Une figure utile à deux endroits garde son fichier.

**Fixe ou animée ?**
- La figure **donne** l'énoncé (courbe, solide, arbre, triangle) : **fixe**, sans aucune étape. C'est le cas ordinaire.
- La figure **montre un mouvement** dont parle l'exercice (point mobile, rebonds, remplissage) : racontée, trois étapes au plus.
- La figure ne donne jamais la réponse d'une question. Une valeur à trouver ne s'y écrit pas, et ne s'y lit pas.

Écriture, commandes et budget de clarté : [Atelier.md](Atelier.md). `npm test` dessine chaque fichier `.tikz` et chaque `code` ; `check-exercises.mjs` vérifie que le fichier existe, que le `code` se lit et que `aspect` est juste.

---

## 11. Mise en forme du texte

### 11.1 Formules

- Toutes les formules en LaTeX : `$…$` dans le texte, `$$…$$` pour une formule centrée. Dans `context` et `content` seulement, jamais dans un `hint`.
- **`\displaystyle`** dans une formule en ligne qui contient une limite, une intégrale, une somme, un produit ou une fraction : `$\displaystyle\lim_{x \to 0^+} f(x)$`, `$\displaystyle\int_0^1 f(x)\,dx$`. Jamais dans un titre, jamais dans `$$…$$` (déjà en grand).
- Un `$` non refermé ou une formule que KaTeX refuse est une erreur bloquante. Exemple : `\textbf{…}` autour d'une fraction ; écrire `\boldsymbol{…}`.

### 11.2 Le piège des antislashs JSON

Dans un fichier JSON, **chaque antislash LaTeX se double** : `\\frac`, `\\to`, `\\text`. Un antislash simple devant `t`, `n`, `f`, `r` ou `b` est lu par JSON comme un caractère de contrôle, et la formule casse sans message :

| Écrit dans le JSON | Lu par l'application | Affiché |
|---|---|---|
| `"\to"` | tabulation + `o` | « o » au lieu de « → » |
| `"\text{si}"` | tabulation + `ext{si}` | formule cassée |
| `"\nombre"` | retour à la ligne + `ombre` | « ombre » |
| `"\\to"` ✅ | `\to` | → |

Le script détecte ces caractères de contrôle (erreur bloquante). Le cas s'est produit dans deux exercices de limites.

### 11.3 Commandes de mise en page

Les champs `context`, `content` et `hint` acceptent :

- le surlignage : `\hl{…}`, `\hlyellow{…}`, `\hlgreen{…}`, `\hlblue{…}`, `\hlred{…}`… ;
- les listes : `\begin{enumerate}\item …\item …\end{enumerate}` ;
- le retour à la ligne : `\\` (le `\n` est ignoré à l'affichage) ;
- les colonnes : `\begin{columns} … \column … \end{columns}`, où chaque `\column` ouvre une colonne ;
- une image dans le texte : `\image[width=50%,align=center]{src}{légende}`.

> La fidélité reste première : ces commandes restituent la mise en page de la source (mot surligné, énoncé en colonnes, figure dans le texte), jamais un embellissement gratuit.

---

## 12. Impression

Studio › Imprimer propose trois modèles : **Sujet** (énoncé, 1 colonne), **Cahier** (cadres Seyès), **Compact** (2 colonnes), et un contenu « Énoncé » ou « Avec indices ». L'impression reprend les parties, la numérotation, le barème et les figures, sans les boutons. Il n'y a plus de modèle « correction ». Dans un document en 2 colonnes, ne pas ajouter de `\begin{columns}`.

---

## 13. Sujets d'examen

Les annales vivent dans `public/data/<classe>/examen/` : un fichier par sujet (`nat_2019_normale.json`) et un `index.json`, qui liste les sujets et les **thèmes** (`analyse`, `nombres-complexes`, `suites-numeriques`, `probabilites`, `geometrie-espace`…).

```json
{
  "id": "nat-2019-n",
  "title": "Examen national 2019 — Session normale",
  "type": "national",
  "year": 2019,
  "session": "normale",
  "classId": "2eme-bac-sc-ex",
  "duration": 180,
  "totalPoints": 20,
  "exercises": [
    {
      "id": "nat2019n-ex1",
      "number": 1,
      "theme": "geometrie-espace",
      "difficulty": "moyen",
      "points": 3,
      "topic": "Géométrie dans l'espace",
      "context": "…",
      "questions": [ … ]
    }
  ]
}
```

- Chaque exercice suit **exactement** les règles des § 4 à § 11 (questions, parties, 2 niveaux, indices, barème, figures).
- `theme` reprend un id de `index.json` : c'est lui qui alimente l'onglet Thèmes. Un problème qui couvre plusieurs thèmes ajoute `subThemes`.
- `points` de l'exercice = somme des `bareme` de ses questions ; `totalPoints` du sujet = somme des `points`.

---

## 14. Conversion LaTeX : référence rapide

Dans le fichier JSON, chaque `\` s'écrit `\\` (§ 11.2) ; le tableau donne la forme écrite dans le fichier.

| Source | JSON |
|---|---|
| A(-3 ; 1) | `$A(-3;\\,1)$` |
| vecteur AB | `$\\overrightarrow{AB}$` |
| x² · √x | `$x^2$` · `$\\sqrt{x}$` |
| fraction a/b | `$\\dfrac{a}{b}$` (ou `\\frac` avec `\\displaystyle`) |
| ≤ ≥ ≠ | `$\\leq$` · `$\\geq$` · `$\\neq$` |
| → (limite) · ∞ | `$\\to$` · `$\\infty$` |
| ∈ · ℝ · ℂ | `$\\in$` · `$\\mathbb{R}$` · `$\\mathbb{C}$` |
| ]0 ; +∞[ | `$]0;+\\infty[$` |
| f'(x) | `$f'(x)$` |
| lim x→0⁺ | `$\\displaystyle\\lim_{x \\to 0^+}$` |
| intégrale | `$\\displaystyle\\int_a^b f(x)\\,dx$` |
| somme | `$\\displaystyle\\sum_{k=0}^{n} u_k$` |
| texte dans une formule | `$\\text{si } x < -1$` |
| fonction par morceaux | `$$f(x) = \\begin{cases} … & \\text{si } x < 0 \\\\ … & \\text{si } x \\geq 0 \\end{cases}$$` |

---

## 15. Validation automatique

```bash
node scripts/check-exercises.mjs
```

Sans argument, le script parcourt tous les manifestes de chapitre, leurs fichiers, les dossiers `exercises/` et les sujets d'examen. Avec des fichiers en argument, il ne contrôle que leur structure : `node scripts/check-exercises.mjs public/data/…/ex_03.json`. `--quiet` n'affiche que les erreurs. **`npm run audit` le lance** et échoue à la première erreur bloquante.

| Erreur (bloquante) | Conséquence si elle passe |
|---|---|
| manifeste → fichier inexistant | l'exercice disparaît du chapitre |
| fichier orphelin dans `exercises/` | exercice écrit mais jamais affiché |
| id du manifeste ≠ id du fichier | référence incohérente |
| exercice listé deux fois | deux entrées partagent la même progression |
| 3ᵉ niveau de sous-questions | contenu **jamais affiché** |
| bloc `partie` avec sous-questions | imbrication perdue |
| difficulté hors `facile`/`moyen`/`difficile` | barème de récompenses faussé |
| `$` non refermé, KaTeX invalide, caractère de contrôle | formule cassée à l'écran |
| figure locale introuvable | image absente |

| Avertissement | Conséquence |
|---|---|
| libellé « Partie 1 : », « I- », « A) » en dur | libellé affiché en double |
| numérotation `1)`, `a)`, `•` en dur | doublon avec la numérotation générée |
| question ou sous-question vide | ligne vide à l'écran |
| ids réutilisés dans le fichier | relecture et Studio ambigus |
| champ `correction` | plus affiché : le transformer en indice |
| position de figure inconnue, figure sans `alt` | mise en page ou accessibilité dégradées |
| `topic` manquant | libellé vide dans le Studio |

Notes : nombre d'indices avec `\method`/`\step`/`\tip`/`\conclusion` et nombre d'indices de plus de 320 caractères (style à revoir).

`npm run audit` vérifie aussi `exerciseCount` et les difficultés de tout le corpus.

---

## 16. Checklist avant validation

### Structure

- [ ] Fichier dans `exercises/`, listé dans le manifeste, `id` identique des deux côtés, jamais renommé.
- [ ] Exercices classés du plus facile au plus difficile ; `npm run build` lancé (il met `exerciseCount` à jour).
- [ ] `difficulty` = `facile`, `moyen` ou `difficile`.
- [ ] Chaque partie de la source est un bloc `{ "type": "partie" }` **frère** des questions, sans sous-questions ; `title` seulement pour reprendre un libellé exact.
- [ ] Après chaque partie, l'id de la première question (`p2q1` ou `q5`) donne la numérotation voulue.
- [ ] Aucun `content` ne commence par `Partie 1 :`, `I-`, `A)`, ni par une numérotation `1)`, `a.`, `•`.
- [ ] Aucune hiérarchie à 3 niveaux. Aucune sous-question vide ou créée artificiellement.
- [ ] Ids uniques dans le fichier (`p1q1a` et non `a` répété).

### Contenu, indices, figures

- [ ] Transcription exacte de la source : rien d'inventé, de reformulé ni de commentaire méta.
- [ ] Énoncé global dans `context`, énoncé de partie dans le bloc `partie`.
- [ ] J'ai lu tout l'exercice avant d'écrire les indices. Chaque solution de la source est devenue un indice de 1 à 2 phrases, sans la réponse ni commande `\method`.
- [ ] Aucun champ `correction`.
- [ ] Toute figure de la source est dans `media`, recréée proprement (TikZ de préférence, § 10.3), avec un `alt` précis et un `src` qui existe. Une figure animée se raconte : ni curseur, ni bouton.
- [ ] Formules en `$…$` / `$$…$$`, `\displaystyle` pour limites, intégrales, sommes et fractions en ligne, antislashs doublés dans le JSON.
- [ ] `node scripts/check-exercises.mjs` : aucune erreur.
