# Format « Révision express » (`"format": "express"`)

Format JSON des fiches de révision express, rendu par `views/express.rs` (élève, fiches statiques)
et animé par `assets/js/express/runtime.js`. Les figures interactives utilisent JSXGraph
(`vendor/jsxgraph`) au travers du kit `assets/js/express/jxg-kit.js`.

Une fiche est découpée en **sections** (une à la fois à l'écran). Chaque section suit le même
trajet : une question d'ouverture, un point de départ, un objectif, des **idées** (le cours), des
**cadres**, des **applications** corrigées pas à pas, puis une **auto-évaluation**.

## 1. Document

```jsonc
{
  "format": "express",
  "version": 1,
  "header": {
    "title": "Nombres complexes",          // titre de la fiche (h1)
    "titleAr": "الأعداد العقدية",
    "subtitle": "Révision express",
    "subtitleAr": "مراجعة سريعة",
    "context": "2BAC PC / SVT"             // facultatif (méta, SEO)
  },
  "accueil": {
    "figure": { /* § 4 */ },               // figure d'ouverture, facultative
    "intro": ["paragraphe", "…"],          // texte balisé (§ 3)
    "portrait": { "name": "Carl Friedrich Gauss", "dates": "1777–1855",
                  "src": "https://…/gauss.jpg", "alt": "Portrait de …", "quote": "« … »" },
    "planAr": "أحد عشر محورا"              // libellé arabe du sommaire, facultatif
  },
  "lexique":   [ { "key": "module", "term": "Module", "arabic": "معيار",
                   "definition": "…", "definitionAr": "…" } ],
  "consignes": { "determiner": { "fr": "Déterminer", "ar": "حدّد", "sens": "…" } },
  "sections":  [ /* § 2 */ ]
}
```

`consignes` complète le dictionnaire partagé `public/data/consignes.json` (les clés de la fiche
l'emportent). `lexique` alimente les infobulles `\terme{…}`.

## 2. Section

```jsonc
{
  "id": "a",                                // ancre stable (lettre par défaut)
  "court": "Écrire et comparer",            // titre court : sommaire, barre, navigation
  "title": "Comment écrire et comparer des nombres complexes ?",
  "titleAr": "كيف نكتب عددا عقديا؟",
  "depart": "Un seul nombre nouveau, $i$, avec $i^2=-1$.",
  "objectif": "Écrire un complexe avec deux réels…",
  "blocks": [ /* idee | cadre | application */ ],
  "bilan": ["Je sais lire $\\operatorname{Re}(z)$…", "…"]
}
```

### Blocs

| `type` | Champs | Rendu |
|---|---|---|
| `idee` | `title`, `titleAr`, `body[]`, `trous{}` | une idée = un titre, un énoncé, au plus une figure |
| `cadre` | `title`, `titleAr`, `body[]`, `trous{}` | encadré bleu (« Cela permet de », méthode…) |
| `application` | `title?`, `enonce[]`, `but` (arabe), `prelim{label, items[]}`, `etapes[]`, `trous{}` | énoncé, crayon, correction guidée étape par étape |

Les applications consécutives sont regroupées et numérotées automatiquement (`Application n`).

Une étape : `{ "q": 1, "body": [ … ] }` — `q` est le numéro de question (0 : énoncé sans
question numérotée). La correction se dévoile une étape à la fois ; la suite d'une étape reste
voilée tant que le trou qui la précède n'est pas rempli.

### Éléments de `body`, `enonce`, `etapes[].body`

Une chaîne seule est un paragraphe. Sinon un objet avec `t` :

| `t` | Champs | Rendu |
|---|---|---|
| `p` | `text` | paragraphe |
| `ul`, `ol` | `items[]` | listes |
| `eq` | `text` | ligne centrée (formule mise en valeur) |
| `lot` | `items[{text, label}]` | résultats côte à côte, nom dessous |
| `lignes` | `items[{label, text}]` | un nom à gauche, une formule à droite |
| `table` | `head[]`, `rows[[…]]`, `rowHead`, `cols[]` (largeurs %) | tableau |
| `tkz` | `src` : tableau LaTeX `\begin{array}…\end{array}` (flèches `\nearrow`, `\searrow`, signes, `\|\|`) | tableau de variations / signes (moteur tkz-tab) |
| `triangle` | `rows[[…]]`, `aria` | triangle de nombres (Pascal), une rangée par ligne, trous permis |
| `figure` | § 4 (un objet ou `items[]` pour une rangée de 2-3 figures) | figure |
| `calc` | `rows[]` | calcul aligné (§ 3.3) |
| `resultat` | `parts[]`, `mots[]` | résultat encadré ; `mots[i]` relie `parts[i]` et `parts[i+1]` |
| `reflexe` | `title` (déf. « À retenir »), `text` | réflexe à retenir |

## 3. Texte balisé

Le texte suit les conventions Mathix : `$…$` pour les formules (KaTeX + macros Mathix),
`\textbf{…}`, `\emph{…}`, `~` pour une espace insécable. Macros propres au format :

| Macro | Effet |
|---|---|
| `\blank[id]{réponse}` | trou. Hors formule la réponse est du texte (peut contenir `$…$`) ; dans `$…$` c'est du TeX. Un trou pris dans un groupe (`\boxed{…}`, `\frac{…}{…}`, `\left(…\right)`, tableau) est permis : la formule est alors rendue entière, trou compris. |
| `\mot{clé}{texte}` | mot de consigne : sens arabe au toucher (`consignes`). |
| `\terme{clé}{texte}` | terme du lexique : définition bilingue au toucher. |

### 3.1 Trous

Sans métadonnée, un trou se découvre au toucher (« clic »). Avec une entrée dans `trous` du bloc,
il devient un choix :

```jsonc
"trous": {
  "c17": {
    "choix": ["x+iy", "-x+iy"],           // leurres (la bonne réponse est ajoutée)
    "indice": "On change le signe de la partie imaginaire.",
    "erreurs": { "x+iy": "C'est $z$ lui-même." },  // explication propre à chaque leurre
    "taille": "lg"                         // xs | sm | md | lg | xl (sinon automatique)
  }
}
```

L'identifiant `id` est unique dans la fiche : il sert à mémoriser la progression de l'élève.

### 3.2 Arabe

`titleAr`, `but`, `bilan` et les badges sont écrits en arabe et peuvent contenir `$…$`.

### 3.3 Calculs alignés (`calc`)

Chaque ligne est un tableau `[préfixe, gauche, relation, droite, note]` (TeX, sauf la note qui
est du texte balisé). Une chaîne seule est une ligne centrée.

```jsonc
{ "t": "calc", "rows": [
  ["", "z", "=", "(1-2i)(3+2i)"],
  ["", "", "=", "3+2i-6i-4i^2"],
  ["\\iff", "3x+y+2", "=", "0", "on divise par $-2$"]
] }
```

Les signes `=`, `≡`, `⟺` d'une même question partagent le même axe ; si la place manque, les
notes passent dessous puis chaque calcul se centre seul.

## 4. Figures

Deux sortes de figures, avec les mêmes réglages de position et de taille :

```jsonc
{ "kind": "media",    "src": "figures/plan.png", "alt": "…", "caption": "…" }
{ "kind": "jsxgraph", "ref": "conjugue",          "alt": "…", "caption": "…" }
```

Réglages communs (Studio) :

| Champ | Valeurs | Défaut |
|---|---|---|
| `width` | px ou % (`520`, `"80%"`) | 520 px (seule), partagée en rangée |
| `align` | `center`, `left`, `right` | `center` |
| `float` | `none`, `left`, `right` (texte autour) | `none` |
| `aspect` | rapport largeur/hauteur (`1`, `1.5`, `"auto"` pour un média) | `1` |
| `frame` | `true` / `false` (cadre fin) | `true` |
| `zoomable` | média seulement | `true` |

### 4.1 Figures JSXGraph : code et manifeste

Le code d'une figure vit dans le dossier de son chapitre, un fichier par figure :

```
public/data/<classe>/<chapitre>/figures/<id>.js
```

et il est déclaré dans le manifeste du chapitre :

```jsonc
"figures": [
  { "id": "conjugue", "path": "data/2eme-bac-sc-ex/complexes/figures/conjugue.js",
    "title": "Conjugué et symétries" }
]
```

Un module de figure exporte par défaut un objet, ou une fonction `(H) => objet` qui reçoit
les outils de calcul `H` (`add`, `sub`, `mul`, `mid`, `pol`, `len`, `deg`, `cx`, `num`,
`piFrac`, `nearest`, `fait`…). Le kit (`assets/js/express/jxg-kit.js`) dessine, gère les
poignées, les curseurs, les lectures en direct et le guide.

```js
// public/data/2eme-bac-sc-ex/complexes/figures/hero.js
export default (H) => ({
  box: [-0.75, 4.25, -0.75, 4.25],      // [xmin, xmax, ymin, ymax]
  axes: { unit: true },                 // { re, im, origin, unit } ou false ; grid: pas | false
  state: { M: [3, 2] },                 // état initial : points, nombres, angles
  handles: { M: { bounds: [0, 3.4, 0, 3.6] } },     // poignées ; { angle: 't' } pour un angle
  // sliders: { k: { min, max, step, label: (k) => tex, aria } },
  // ok: (s) => bool,                   // l'état est-il acceptable ?
  // scene(K) { … },                    // objets fixes
  draw(K, { M }) {                      // chaque objet a une clé ; un appel le crée puis le met à jour
    K.seg('px', M, [M[0], 0], { dash: true, fine: true });
    K.vec('v', [0, 0], M);
    K.pt('M', M);
    K.lab('lM', M, 'z=x+iy', 90);       // étiquette TeX, direction en degrés
  },
  read: ({ M }) => [`z=${H.cx(M)}`],    // lectures sous la figure, après un premier geste
  // names: ['le nombre', …],           // nom de chaque lecture
  // say: (s) => '',                    // phrase d'état
  guide: [['M v lM', '$z$ : un point, un vecteur et un nombre.']],  // sens d'un objet touché
});
```

`H.fait('z_B-z_A')` vaut vrai quand l'élève a trouvé le trou dont la réponse est ce TeX :
la figure peut alors montrer davantage (la figure est redessinée à chaque trou trouvé).

## 5. Studio

Une fiche express s'ouvre dans le Studio avec un éditeur dédié et l'aperçu élève réel (la
page express elle-même, sans progression enregistrée, qui suit la section éditée).

- **En-tête, accueil, sections** : champs simples ; une ligne par élément pour
  l'introduction et l'auto-évaluation.
- **Blocs** : type (idée, cadre, application), titres, puis le contenu en JSON (éléments,
  étapes, réglages des trous). Les trous du bloc sont listés (nom et réponse ; en pointillé,
  ceux de la correction, qui ne comptent pas dans la progression).
- **Figures** : pour chaque figure, sa sorte (JSXGraph ou image), le module (choisi parmi
  `figures[]` du manifeste) ou l'image (chemin, URL ou médiathèque), le texte alternatif, la
  légende, et la mise en page (§ 4) avec un schéma de placement. Boutons pour ajouter une
  figure à un bloc, à une rangée ou à l'accueil.
- **Vérification** : le lint du format (trous sans réponse ou en double, mots de consigne et
  termes sans définition, applications sans correction, figures sans source ou absentes du
  manifeste), mis à jour à chaque frappe.
- **Nouvelle fiche** : « Nouvelle révision » dans les ressources d'un chapitre crée une fiche
  express.

Le Studio publie le JSON de la fiche. Le **code** d'une figure JSXGraph n'est pas publié
par le Studio : c'est un fichier du site (`public/data/<classe>/<chapitre>/figures/<id>.js`)
déployé avec lui, pour qu'aucun script ne soit servi aux élèves depuis la base de données.

## 6. Conversion des anciennes fiches

`scripts/legacy-to-express.mjs` convertit les fiches de l'ancien format (blocs `definition`,
`theorem`, `method`, `application`… en LaTeX allégé) :

```
node scripts/legacy-to-express.mjs --tout            # rapport seul
node scripts/legacy-to-express.mjs --tout --ecrire   # écrit les fiches et repointe les manifestes
node scripts/legacy-to-express.mjs ancienne.json sortie.json
```

Chaque fiche convertie garde le chemin de sa source dans `origine` : une nouvelle
conversion repart toujours de l'ancienne fiche, laissée intacte. Correspondance :
1re section d'introduction → accueil (avec le portrait) ; introduction de section →
`depart` ; définition, propriété, théorème, remarque, exemple, démonstration → `idee` ;
méthode, « cela permet de », attention, résumé → `cadre` ; `\qst{…}` → énoncé, et une
étape par question quand la correction suit la liste numérotée de l'énoncé ; lexique →
`lexique` (un terme balisé par paragraphe) ; mots de consigne (`consignes.json`) → `\mot`.

Ce que la conversion ne peut pas écrire, et qui reste à faire à la main dans le Studio :
les objectifs de section, les trous « ··· » (choix et erreurs expliquées) et les figures
JSXGraph annoncées par les anciennes fiches (`graphId`, jamais écrites), listées par le rapport.

