# Format « Révision express » (`"format": "express"`)

Format JSON des fiches de révision express, rendu par `views/express.rs` (élève, fiches statiques)
et animé par `assets/js/express/runtime.js`. Les figures sont écrites en TikZ et
dessinées par `vendor/mathix-tikz`, monté dans la page par `assets/js/express/tikz-kit.js`.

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
{ "kind": "tikz",     "ref": "conjugue",         "alt": "…", "caption": "…" }
{ "kind": "tikz",     "code": "\\draw (0,0) circle (1);", "alt": "…" }
```

Réglages communs (Studio) :

| Champ | Valeurs | Défaut |
|---|---|---|
| `width` | px ou % (`520`, `"80%"`) | 520 px (seule), partagée en rangée |
| `align` | `center`, `left`, `right` | `center` |
| `float` | `none`, `left`, `right` (texte autour) | `none` |
| `aspect` | rapport largeur/hauteur (`1`, `1.5`, `"auto"` pour un média) | celui du dessin |
| `frame` | `true` / `false` (cadre fin) | `true` |
| `zoomable` | média seulement | `true` |

### 4.1 Figures TikZ : code et manifeste

Le code d'une figure s'écrit dans la fiche (champ `code`, éditable dans le Studio) ou dans un
fichier du chapitre, un par figure :

```
public/data/<classe>/<chapitre>/figures/<id>.tikz
```

déclaré dans le manifeste du chapitre :

```jsonc
"figures": [
  { "id": "conjugue", "path": "data/2eme-bac-sc-ex/complexes/figures/conjugue.tikz",
    "title": "Conjugué et symétries" }
]
```

C'est du TikZ ordinaire. Les lignes `%!` rendent la figure vivante ; LaTeX les ignore.

```latex
% f(x) = x²/2 et sa tangente
%! vue -1:9 -1:9
%! curseur a = 1.5 [0:3:0.1] {$a$}
%! calcule y = (\a)^2/2
%! affiche {$f(a)=\y$ \\ hauteur de $M$}
% suivre a = x/2.5
\begin{tikzpicture}[x=2.5cm,y=1.6cm]
  \draw[->] (-.3,0) -- (3.5,0);
  \draw[very thick,domain=0:3,samples=60] plot (\x,{\x^2/2});
  \fill[blue] (\a,\y) circle (2.4pt) node[right] {$M$};
\end{tikzpicture}
```

| Commande de la bibliothèque | Effet |
|---|---|
| `%! vue xmin:xmax ymin:ymax` | cadre fixe, en cm (nombres seuls) |
| `%! curseur a = 1 [0:5:0.1] {$a$}` | curseur |
| `%! choix k = 1 {Cas 1, Cas 2}` | boutons ; `\k` vaut 1, 2… |
| `%! point M = (1,2) dans -3:3 -2:2 pas 0.5` | point à déplacer ; `\Mx`, `\My` sont ses coordonnées. Aussi `sur cercle (0,0) 2 angles 24`, `sur segment A B`, `sur courbe {…} dans a:b` |
| `%! calcule d = expression` | grandeur calculée |
| `%! affiche {valeur \\ note} si condition` | une lecture sous la figure ; un texte qui commence par `\\` complète la note de la précédente |
| `%! rotation az el` | figure dans l'espace qu'on tourne, avec `[3d view={\az}{\el}]` |

Angles en degrés ; dans `plot`, écrire `sin(deg(\x))` pour un angle en radians. Une ligne `%!`
inconnue est une erreur, affichée à la place de la figure.

Quatre commentaires de plus, propres aux fiches (`tikz-kit.js`) :

| Commentaire | Effet |
|---|---|
| `% suivre a = x/2.5` | glisser sur la figure règle le curseur (`2.5` : l'échelle de l'axe ; on peut ajouter un décalage, `x/2.5-2`) |
| `% guide M N : phrase` | phrase montrée quand on vise ces points |
| `% aimant M : \p \q si \g` | le point saute en `(\p,\q)` quand `\g` est vrai |
| `% trou f : z_B-z_A` | `\f` vaut 1 quand l'élève a trouvé le trou dont la réponse est ce TeX : la figure peut alors montrer davantage |

Dans les textes, trois commandes complètent `\num` : `\val{\num[precision=6]{…}}` écrit
« = 1,5 » ou « ≈ 0,67 » selon que la valeur est exacte ou arrondie ;
`\cx{\num{a}}{\num{b}}` écrit a + bi (`\cxp` ajoute les parenthèses utiles) ;
`\radian{\num{60}}` écrit π/3.

Dans l'argument d'une commande (`\sqrt{…}`, `\dfrac{…}{…}`), entourer les variables de `\num` :
`\sqrt{\num{\s}}`, car `\sqrt{\s}` ne serait pas remplacé.

Couleurs : `blue`, `red`, `gray`, `darkgray` (axes), `lightgray` (quadrillage), aux teintes de la
fiche. Les parties cachées des figures dans l'espace ne sont pas calculées : il faut les tracer
en `dashed` (voir `geometrie-analytique-espace/figures/tetraedre.tikz`).

Une figure qui donne `ref` ou `code` est toujours dessinée en TikZ, même si une ancienne fiche
publiée porte un autre nom dans `kind`.

**Figures d'aire.** Repère orthonormé, quadrillage de pas 1 tracé par-dessus les aires
(`\draw[gray,opacity=.38] (…) grid (…);`), carreau témoin « 1 u.a. » et fonction choisie pour
une aire exacte : l'élève peut compter les carreaux (voir `calcul-integral/figures/`).

## 5. Studio

Une fiche express s'ouvre dans le Studio avec un éditeur dédié et l'aperçu élève réel (la
page express elle-même, sans progression enregistrée, qui suit la section éditée).

- **En-tête, accueil, sections** : champs simples ; une ligne par élément pour
  l'introduction et l'auto-évaluation.
- **Blocs** : type (idée, cadre, application), titres, puis le contenu en JSON (éléments,
  étapes, réglages des trous). Les trous du bloc sont listés (nom et réponse ; en pointillé,
  ceux de la correction, qui ne comptent pas dans la progression).
- **Figures** : pour chaque figure, sa sorte (TikZ ou image), la figure du chapitre
  (choisie parmi `figures[]` du manifeste) ou son code TikZ, ou l'image (chemin, URL ou médiathèque), le texte alternatif, la
  légende, et la mise en page (§ 4) avec un schéma de placement. Boutons pour ajouter une
  figure à un bloc, à une rangée ou à l'accueil.
- **Vérification** : le lint du format (trous sans réponse ou en double, mots de consigne et
  termes sans définition, applications sans correction, figures sans source ou absentes du
  manifeste), mis à jour à chaque frappe.
- **Nouvelle fiche** : « Nouvelle révision » dans les ressources d'un chapitre crée une fiche
  express.

Le Studio publie le JSON de la fiche, code TikZ compris : c'est un texte lu par le moteur, jamais
exécuté comme un script. Les fichiers `figures/<id>.tikz`, eux, sont déployés avec le site.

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
annoncées par les anciennes fiches (`graphId`, jamais écrites), listées par le rapport.

