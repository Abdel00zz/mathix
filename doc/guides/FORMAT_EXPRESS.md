# Format « Révision express » (`"format": "express"`)

Format JSON des fiches de révision express, rendu par `views/express.rs` (élève, fiches statiques)
et animé par `assets/js/express/runtime.js`. Les figures sont écrites en TikZ et
dessinées par `vendor/mathix-tikz` (compilé depuis `engines/tikz/src` par `npm run build`), monté dans la page par `assets/js/express/tikz-kit.js`.
Une figure peut aussi être une scène Manim, montée par `assets/js/express/manim-kit.js` (§ 4.2).

Une fiche se lit comme un chapitre de livre : une page continue, un **sommaire** (replié derrière une icône
de la barre, sur tous les écrans) et des **sections**. Une section contient des
**idées** (le cours), des **cadres** et des **applications** dont la solution se déplie en entier.
Les paragraphes portent une lettre (A., B.…) ; figures et applications sont numérotées, les formules non. La fiche finit par
une **auto-évaluation**. La première idée d'une section fait le lien avec la précédente.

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
    "portrait": { "photo": true,           // photo en couleur, en paysage ; sans `photo` : portrait gris d'un savant
                  "name": "Satellite GPS", "dates": "USAF · domaine public",   // légende, crédit et licence
                  "src": "https://upload.wikimedia.org/…/500px-….jpg", "alt": "…" },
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
  "court": "Forme algébrique",              // titre court : sommaire, barre, navigation
  "title": "Ensemble $\\mathbb{C}$ et forme algébrique",
  "titleAr": "المجموعة $\\mathbb{C}$ والشكل الجبري",
  "blocks": [ /* idee | cadre | application */ ],
  "bilan": ["Je sais lire $\\operatorname{Re}(z)$ et $\\operatorname{Im}(z)$. \\voir{a}", "…"]
}
```

`bilan` est l'**auto-évaluation**, écrite sur la dernière section : quatre à neuf phrases « Je sais… »,
une par savoir-faire du programme. `\voir{a}`, à la fin d'une phrase, donne l'`id` de la section qui
l'enseigne. L'élève voit une case à cocher et, à côté, un bouton « Revoir A » qui le ramène au bon
paragraphe. La vérification refuse un `\voir` qui ne mène nulle part. L'ordre des phrases ne change
pas après la mise en ligne : les cases cochées sont retenues par leur rang.

Les anciens champs `depart` et `objectif` ne s'écrivent plus. Dans une fiche qui les a encore,
`depart` seul s'affiche comme un paragraphe ; le couple `depart` + `objectif` est masqué.

### Blocs

Les types de blocs et d'éléments sont déclarés une seule fois, avec leurs champs, dans
`engines/rust/json_engine/src/express_types.rs`. Le Studio en tire ses formulaires et la vérification
ses règles : un champ ajouté là devient modifiable partout.

| `type` | Champs | Rendu |
|---|---|---|
| `idee` | `title`, `titleAr`, `niveau?` (3), `body[]`, `trous{}` | une idée = le nom de la notion en titre, un énoncé, au plus une figure |
| `cadre` | `title`, `titleAr`, `body[]`, `trous{}` | passage titré : « Méthode : Résoudre… » (badge, puis verbe à l’infinitif), « Attention », « Cela permet de » |
| `questions` | `title?`, `enonce[]`, `etapes[]`, `trous{}` | les questions d’une partie d’un problème, dans une liste `ol` (`"texte"` ou `{ text, indice }`). Le bloc s’appelle « Questions 1 », « Questions 2 »… d’une partie à l’autre (`title` remplace ce nom) ; « ? » ouvre l’indice, « ▸ Solution » la correction, où `q` dit à quelle question répond chaque étape |
| `application` | `title?`, `enonce[]`, `but` (arabe), `prelim{label, items[]}`, `etapes[]`, `trous{}` | énoncé, puis « ▸ Solution » : la solution entière, ses trous à compléter |

`rang` (nombre, facultatif) fixe le numéro du bloc dans les identifiants de progression. Pour
déplacer un bloc ou une section sans effacer les réponses des élèves, écrire dans **chaque** bloc le
rang qu'il avait (1 pour le premier bloc de la fiche) ; un bloc ajouté prend un rang libre (101…).

Les applications consécutives sont regroupées et numérotées automatiquement (`Application n`).

Une étape : `{ "q": 1, "titre": "Développer", "body": [ … ] }` — `q` est le numéro de question (0 :
énoncé sans question numérotée) ; `titre` (facultatif) dit en deux ou trois mots ce que l'on fait, à
l'infinitif. Il s'écrit à la main, en bleu. La solution s'affiche d'un seul tenant ; ses trous restent à compléter.

### Éléments de `body`, `enonce`, `etapes[].body`

Une chaîne seule est un paragraphe. Sinon un objet avec `t` :

| `t` | Champs | Rendu |
|---|---|---|
| `p` | `text` | paragraphe |
| `ul`, `ol` | `items[]` | listes |
| `eq` | `text`, `label`, `encadre` | formule centrée, sans numéro ; `label` : son nom, à gauche (au-dessus sur téléphone) ; `"encadre": true` signale une formule à retenir : fin cadre bleu. Un `text` qui n’est qu’un diagramme (`tikzcd`, `\xymatrix`, `tikzpicture`) est dessiné, sans cadre ; `alt`, `aspect` et `width` le décrivent et lui réservent sa place |
| `lot` | `items[{text, label}]` | résultats côte à côte, nom dessous |
| `lignes` | `items[{label, text, encadre}]` | une puce par idée : `label` est un nom court (« Produit ») ou une phrase que la formule termine (« $OABC$ est un parallélogramme si »), puis la formule encadrée sur la même ligne, ou dessous si la place manque ; une formule nommée toute seule n’a pas de puce |
| `table` | `head[]`, `rows[[…]]`, `rowHead`, `cols[]` (largeurs %) | tableau |
| `tkz` | `src` : tableau LaTeX `\begin{array}…\end{array}` (flèches `\nearrow`, `\searrow`, signes, `\|\|`) | tableau de variations / signes (moteur tkz-tab) |
| `triangle` | `rows[[…]]`, `aria` | triangle de nombres (Pascal), une rangée par ligne, trous permis |
| `figure` | § 4 (un objet ou `items[]` pour une rangée de 2-3 figures) | figure |
| `calc` | `rows[]` | calcul aligné (§ 3.3) |
| `resultat` | `parts[]`, `mots[]` | résultat encadré ; `mots[i]` relie `parts[i]` et `parts[i+1]` |
| `reflexe` | `title` (déf. « À retenir »), `text` | réflexe à retenir, précédé de son badge |

**Paragraphes.** Les sections portent une lettre (« A. », « B. »…), ajoutée par Rust. Leur `title` est
celui d’un manuel : un nom pour une notion (« Inverse et quotient »), un verbe à l’infinitif pour une
méthode (« Résoudre une équation du second degré »), jamais une question. `court` est le nom donné dans le
sommaire. Les règles et des exemples sont dans [GUIDE_REVISION_EXPRESS.md](GUIDE_REVISION_EXPRESS.md), § 5.

**Badges.** Un titre, un `label` ou un paragraphe qui commence par `\textbf{…}` reçoit un badge
s'il annonce un genre : un petit mot sans fond ni cadre. Bleu pour ce qu'on garde (Définition, Propriété,
Méthode, À retenir…), mauve pour Exemple, rouge pour Attention (avec un filet rouge), gris pour Remarque et Démonstration. La liste est dans `views/express.rs` (`GENRES`).

## 3. Texte balisé

Le texte suit les conventions Mathix : `$…$` pour les formules (KaTeX + macros Mathix),
`\textbf{…}`, `\emph{…}`, `~` pour une espace insécable. Macros propres au format :

| Macro | Effet |
|---|---|
| `\blank[id]{réponse}` | trou. Hors formule la réponse est du texte (peut contenir `$…$`) ; dans `$…$` c'est du TeX. Un trou pris dans un groupe (`\boxed{…}`, `\frac{…}{…}`, `\left(…\right)`, tableau) est permis : la formule est alors rendue entière, trou compris. |
| `\mot{clé}{texte}` | mot de consigne : sens arabe au toucher (`consignes`). |
| `\terme{clé}{texte}` | terme du lexique : définition bilingue au toucher. |

### 3.1 Trous

Un trou est un cadre bleu pâle à trois points. Au toucher, il révèle la réponse en bleu. Les réglages `choix` et `erreurs` d'un trou sont gardés, mais ne servent que si
`"mode": "choix"` est écrit : le trou propose alors une liste.

```jsonc
"trous": {
  "c17": {
    "mode": "choix",                      // sans cette ligne, la réponse se révèle au toucher
    "choix": ["x+iy", "-x+iy"],           // leurres (la bonne réponse est ajoutée)
    "indice": "On change le signe de la partie imaginaire.",
    "erreurs": { "x+iy": "C'est $z$ lui-même." }   // explication propre à chaque leurre
  }
}
```

L'identifiant `id` est unique dans la fiche : il sert à mémoriser la progression de l'élève.

La largeur et la hauteur du trou se calculent toutes seules, d'après la plus longue réponse
possible, leurres compris (l'ancien réglage `taille` n'a plus d'effet).

La solution s'affiche en entier : **ne pas placer un trou dont la réponse est écrite à la ligne
suivante**. Le trou va dans le résultat encadré, ou à l'étape dont la valeur ne reparaît pas aussitôt.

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

Les signes `=`, `≡`, `⟺` d'une même question partagent le même axe, sauf si leurs membres de
gauche sont trop différents.

### 3.4 Taille des formules

Rien n'est mesuré dans le navigateur. `math_engine::mesure` (Rust) calcule la largeur et la hauteur
de chaque formule avec les métriques des polices KaTeX ; `express.rs` les écrit dans la page, et
`express.css` choisit selon la place :

| Cas | Ce qui se passe |
|---|---|
| Formule du texte | courte : jamais coupée, sa ponctuation reste collée ; longue : coupée devant un signe de relation |
| Formule haute (fraction…) | un peu plus petite, et le paragraphe s'aère |
| Fraction en exposant | composée à la taille du texte |
| Formule centrée | à peine trop large : elle rétrécit ; au-delà : elle garde sa taille et passe à la ligne devant `=`, `⟺`… |
| `$\boxed{…}$` seule | devient un encadré de la fiche, qui sait passer à la ligne |
| `calc` | la note passe dessous, puis le membre de droite passe sous celui de gauche |

Le plancher est 70 % de la taille normale. Après une mise à jour de KaTeX, régénérer les métriques :
`node scripts/metriques-katex.mjs`.

## 4. Figures

Trois sortes de figures, avec les mêmes réglages de position et de taille :

```jsonc
{ "kind": "media",    "src": "figures/plan.png", "alt": "…", "caption": "…" }
{ "kind": "tikz",     "ref": "conjugue",         "alt": "…", "caption": "…" }
{ "kind": "tikz",     "code": "\\draw (0,0) circle (1);", "alt": "…" }
{ "kind": "media",    "src": "figures/plan.tikz", "alt": "…" }   // un fichier .tikz ou .py est dessiné, pas affiché comme une image
{ "kind": "manim",    "ref": "poignee",          "alt": "…", "recit": true, "aspect": 1.3793 }
{ "kind": "manim",    "code": "from manim import *\n…", "alt": "…", "recit": true, "aspect": 1.3333, "instant": 10.5 }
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
| `recit` | `true` pour une figure à étapes : sa carte et sa place sont réservées avant l'arrivée du dessin | `false` |
| `instant` | scène Manim seulement : l'image du papier et de la page statique, en secondes | la dernière image |

Une figure racontée donne toujours `recit: true` et `aspect` (largeur ÷ hauteur de sa ligne `%! vue`) :
la page ne bouge pas pendant qu'on lit. Quand le dessin arrive, ce sont ses propres proportions qui comptent.

Dans un cadre (Définition, Propriété), `"float": "right"` met une figure racontée à côté du texte à partir de 900 px, et sur le
papier ; en dessous, elle passe sous le texte. Une formule encadrée peut dire où se couper : `{A,}\\quad\\allowbreak\\quad{B}`.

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

> Les commandes à régler (`curseur`, `choix`, `bascule`, `point`, `rotation`) servent à l'atelier. **Une fiche, un
> exercice ou un quiz n'en contient jamais** : on y met une figure racontée (`% etape`, `% bilan`). Le test
> `figures_racontees` refuse le reste.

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
| `%! affiche {valeur \\ note} si condition` | une valeur sous la figure, seule : la note aide l'auteur et ne s'affiche pas, donc la valeur se nomme elle-même (`$d=2$`) |
| `%! rotation az el` | figure dans l'espace qu'on tourne, avec `[3d view={\az}{\el}]` |

Angles en degrés ; dans `plot`, écrire `sin(deg(\x))` pour un angle en radians. Une ligne `%!`
inconnue est une erreur, affichée à la place de la figure.

Six commentaires de plus, propres aux fiches (`tikz-kit.js`) :

| Commentaire | Effet |
|---|---|
| `% suivre a = x/2.5` | glisser sur la figure règle le curseur (`2.5` : l'échelle de l'axe ; on peut ajouter un décalage, `x/2.5-2`) |
| `% guide M N : phrase` | phrase montrée quand on vise ces points |
| `% aimant M : \p \q si \g` | le point saute en `(\p,\q)` quand `\g` est vrai |
| `% trou f : z_B-z_A` | `\f` vaut 1 quand l'élève a trouvé le trou dont la réponse est ce TeX : la figure peut alors montrer davantage |
| `% etape {On tourne.} : a=90, M=(2,1)` | une étape : sa phrase, puis les valeurs où la figure va en douceur |
| `% etape {…} : a=0 \| u=1, v=1 ~cascade \| k=2 ~rebond 0.8s` | `\|` sépare des temps joués l'un après l'autre ; à la première étape, ce qui la précède est l'état de départ |
| `% bilan {Donc $i^2=-1{.}$}` | la formule ou la phrase à retenir, en dernier, un peu plus grande |

**Figures racontées.** Une figure explique ; elle ne demande rien à l'élève : ni défi, ni curseur, ni
point à déplacer. Son nom (`legend`) sert au Studio et à la recherche ; l'élève lit seulement « Figure 3 ». Ses étapes avancent une idée à la fois, et
le `% bilan` donne la réponse avec la formule du cours. Deux à quatre étapes suffisent : ce qu'on
regarde, ce qui change, pourquoi ; puis le bilan. Une figure simple se retient ; une figure chargée se
regarde sans être comprise : les tests refusent plus de 5 étapes, 6 mouvements par étape, 80 tracés ou une
phrase de plus de 16 mots ([budget de clarté](Atelier.md#14-le-style-mathix)).

Le dessin occupe la largeur ; dessous, **une seule phrase à la fois**, courte (une dizaine de mots). Des
petits traits disent où l'on en est ; toucher un trait rejoue son étape. Sur le papier, le dessin achevé
est suivi de toutes ses phrases.

**Choisir une figure.** Elle montre ce que la formule ne dit pas, et laisse une image à retenir :
une aire pour un développement (une diagonale réelle, l'autre imaginaire), un milieu pour la formule
d'Euler, des pas égaux pour une puissance, une parabole qui quitte l'axe pour $\Delta\lt0$. Si elle ne fait
que répéter la formule, on s'en passe.

**Introduction.** Une situation qui donne envie, prise dans la technologie, l'astronomie, la physique, le sport,
l'IA ou la culture, puis la question du chapitre. À droite, la photo de cette situation (libre de droits, avec son
crédit ; en haut sur téléphone). Environ une introduction sur dix garde le portrait d'un savant, quand son histoire
est elle-même la motivation. Deux ou trois paragraphes courts, des faits vérifiés.
Pas de figure : l'élève ne connaît pas encore les notions. De même, une figure n'utilise jamais une
notion qui arrive plus loin dans la leçon.

**Écrire.** Une puce, une idée : jamais deux formules sur la même ligne. Le nom de la puce ne
répète pas la formule. Avant la liste, une seule phrase courte ; un petit exemple là où il aide.
L'essentiel, sans long discours : on part de ce que l'élève sait, puis on donne la règle. L'indice et les erreurs d'un trou parlent de ce trou-là : une clé de `erreurs` est toujours un
des `choix`.

**Titres.** Marcellus, secours Georgia, graisse 400, jamais de gras. Trois niveaux : « A. » pour le paragraphe
(la section), « 1. » pour le sous-paragraphe (une `idee` titrée), « a. » pour le sous-sous-paragraphe (une
`idee` avec `"niveau": 3`, qui précise celle d'avant). Les numéros sont automatiques ; un titre seul à son
niveau n'en prend pas.

**Le « ? ».** Les titres du cours n'en ont pas. Une donnée utile à l'élève ne se met jamais dans `legend`, qui ne s'affiche
pas : elle va dans l'énoncé ou dans la phrase de la figure.

**Tailles.** Sur téléphone et tablette, les textes sont 10 % plus petits que sur ordinateur (`--t` dans `express.css`).

**Calme.** Quatre espaces seulement (`--e1` à `--e4` : dans un bloc, entre deux blocs, entre deux idées,
entre deux paragraphes), une seule carte (blanche, trait fin, sans ombre), un seul trou (le cadre
bleu pâle), un seul signe pour un mot à toucher (pointillé bleu). Les mouvements finissent en douceur
(`~pose`) ; `~rebond` attire l'œil, on l'évite dans une leçon.

**Repère gradué.** Une figure de coordonnées commence par `\repere[complexe]{-0.8:5}{-0.8:4}` : quadrillage léger, axes,
graduations. On choisit des points à coordonnées entières, pour que l'élève lise le résultat sur les axes. L'animation montre
la méthode, un geste à la fois : pour un vecteur, la différence des affixes sur chaque axe, puis le vecteur ramené en $O$.

**Géométrie, espace, schémas.** Le moteur connaît les commandes de `tkz-euclide` (`\tkzDefTriangleCenter`,
`\tkzInterLC`…), les solides (`\solide[arete=2,coupe={A,C,F}]{cube}`, arêtes cachées en pointillés, `patron=\u`)
et des schémas prêts (`\droitegraduee`, `\arbre`, `\chaine`, `\venn`, `\champ`…). Onze d'entre eux montrent un
raisonnement pas à pas : `\balance` (équation), `\bande` (fraction), `\sauts` (suite), `\pente`, `\lecture`,
`\antecedents`, `\tableausignes`, `\dichotomie`, `\projete`, `\chasles`, `\trianglerectangle`. Avant de dessiner à la
main, cherchez-y votre figure : [Atelier.md](Atelier.md#11-schémas) les présente, l'Atelier du Studio en
donne des modèles animés.

**Gestes d'animation**, dans l'esprit de Manim. Une option TikZ dont la valeur va de 0 (absent) à 1 (en place) :

| Option | Effet |
|---|---|
| `trace=\u` | le trait avance, sa pointe au bout ; la surface se colore ensuite. `trace=0.3:0.6` n'en garde qu'une portion |
| `ecris=\u` | le texte s'écrit de gauche à droite (de droite à gauche en arabe) |
| `pousse=\u` | l'objet grandit depuis son centre |
| `monte=\u` | il apparaît en montant légèrement |
| `vient={(x,y):\u}` | il part de `(x,y)` et rejoint sa place : un terme descend d'une ligne à l'autre |
| `pulse=\u` | il grossit un instant, puis revient : « regardez ici » |
| `cerne=\u` | un cadre se trace autour d'un nœud, puis s'efface |
| `devient={(0,0) circle (1):\u}` | le tracé devient l'autre tracé ; sur un nœud, une formule en devient une autre |
| `suit={(0,0) -- (3,1):\u}` | l'objet parcourt le chemin |
| `deforme={\x+\y,\y:\u}` | le plan d'un `scope` se déforme : (x ; y) va en (x + y ; y) |
| `zoom={(1,1):1+\u}`, `passe=\u` | agrandit autour d'un point ; un éclair parcourt le trait |
| `flash=\u`, `secoue=\u`, `souligne=\u` | attirent l'œil un instant |

Allures : `~lisse` (par défaut), `~lineaire`, `~lance`, `~pose`, `~rebond`, `~elastique` ; `~cascade` décale les départs ;
`1.5s` donne la durée ; un temps sans variable (`0.5s`) est une attente. Un geste par idée, dans l'ordre
de la phrase : tracer l'objet, puis écrire sa valeur, puis la faire pulser au bilan.

**Scènes complexes.** Lieux de points (`\lieu`), courbes implicites et régions (`\implicite`, `\region`), flots
(`\courants`), sécante et tangente (`\secante`, `\tangente`), diagrammes qui montent (`\barres`) et graphes
(`\reseau`) : voir « Scènes » dans `doc/guides/Atelier.md`.

**Mouvements calculés.** `\mouvement` résout une équation différentielle, `\trajectoire` trace le chemin ; ressorts,
forces, circuits, ondes et lentilles : voir « Physique » dans `doc/guides/Atelier.md`.

**Une seule couleur.** `black` pour ce qui est donné, `blue` pour ce qu'il faut voir ou trouver, `gray` pour
les constructions ; un angle est un secteur bleu très pâle (`\fill[blue,opacity=.1]`). Dans une phrase,
`\bleu{…}` et `\orange{…}` reprennent la couleur du trait dont on parle. `violet` et `green` (`\viol`, `\vrai`) restent possibles,
pour un dessin où deux couleurs ne suffisent pas.
Pas de quadrillage s'il ne sert pas à compter : seules les valeurs utiles sont écrites sur les axes.

Dans les textes, trois commandes complètent `\num` : `\val{\num[precision=6]{…}}` écrit
« = 1,5 » ou « ≈ 0,67 » selon que la valeur est exacte ou arrondie ;
`\cx{\num{a}}{\num{b}}` écrit a + bi (`\cxp` ajoute les parenthèses utiles) ;
`\radian{\num{60}}` écrit π/3.

Dans l'argument d'une commande (`\sqrt{…}`, `\dfrac{…}{…}`), entourer les variables de `\num` :
`\sqrt{\num{\s}}`, car `\sqrt{\s}` ne serait pas remplacé.

Couleurs : `blue`, `violet`, `green`, `red`, `gray`, `darkgray` (axes), `lightgray` (quadrillage), aux teintes de la
fiche. Dans l'espace, `\solide` met seul ses arêtes cachées en pointillés ; celles d'une figure tracée à la main
se tracent en `dashed` (voir `geometrie-analytique-espace/figures/coupe.tikz`).

Une figure qui donne `ref` ou `code` est dessinée en TikZ, même si une ancienne fiche
publiée porte un autre nom dans `kind`. Seule exception : `"kind": "manim"`.

**Figures d'aire.** Repère orthonormé, quadrillage de pas 1 tracé par-dessus les aires
(`\draw[gray,opacity=.38] (…) grid (…);`), carreau témoin « 1 u.a. » et fonction choisie pour
une aire exacte : l'élève peut compter les carreaux (voir `calcul-integral/figures/`).

### 4.2 Scènes Manim

`"kind": "manim"` joue une scène Python avec le moteur Rust de Mathix. La scène vient du fichier `figures/<ref>.py` du chapitre, ou de `code` ;
`code` l'emporte. Un dessin `.tikz` et une scène `.py` peuvent porter le même nom : `kind` choisit. Les étapes viennent de `self.next_section("…")` ; `recit: true` est obligatoire, sauf pour une figure fixe. `aspect` vaut 16/9 par défaut.
La carte, les phrases, les traits et la lecture sont ceux d'une figure TikZ racontée. Écrire, contrôler et choisir l'image du papier :
[MANIM.md](MANIM.md#dans-une-fiche).

### 4.3 Figure, animation, figure dynamique

`kind` dit quel moteur dessine ; le **type** dit ce que voit l'élève. Il s'écrit en tête du code, `%! type …` en TikZ, `#! type …` en
Manim, et le moteur le vérifie.

| Type | L'élève | Dans une fiche |
|---|---|---|
| `figure` | regarde une image fixe | oui, sans `recit` |
| `animation` | suit deux à quatre étapes et un bilan | oui, avec `recit: true` |
| `dynamique` | règle un curseur, déplace un point | non : Atelier et tableau seulement |

## 5. Studio

Une fiche express s'ouvre dans le Studio avec un éditeur dédié et l'aperçu élève réel (la
page express elle-même, sans progression enregistrée, qui suit la section éditée).

- **En-tête, accueil, sections** : champs simples ; une ligne par élément pour
  l'introduction et l'auto-évaluation.
- **Blocs** : type (idée, cadre, question, application), titres, puis le contenu champ par champ :
  texte, liste, formule, tableau, énoncé, indice, étapes. « Ajouter » propose les éléments déclarés ;
  « Code JSON du bloc » reste disponible, replié. Les trous du bloc sont listés (nom et réponse ; en pointillé,
  ceux de la correction, qui ne comptent pas dans la progression).
- **Figures** : pour chaque figure, sa sorte (TikZ, Manim ou image), la figure du chapitre
  (choisie parmi `figures[]` du manifeste) ou son code TikZ, le code Python de la scène et l'instant du papier, ou l'image (chemin, URL ou médiathèque), le texte alternatif, la
  légende, et la mise en page (§ 4) avec un schéma de placement. Boutons pour ajouter une
  figure à un bloc, à une rangée ou à l'accueil.
- **Atelier TikZ** (`assets/js/express/atelier-tikz.js`, chargé au premier clic) : le bouton
  « Figure TikZ » ouvre une fenêtre avec les figures du chapitre, des modèles et la galerie du
  moteur en vignettes, le code modifiable et l'aperçu élève. Rien n'est ajouté avant
  « Insérer dans la fiche ». « Aperçu et code », sur une figure déjà posée, la modifie ; « Voir »,
  dans la liste des figures du chapitre, la montre seulement. Une figure du chapitre non modifiée
  reste une référence (`ref`) à son fichier ; dès que son code change, il est écrit dans la fiche
  (`code`) et le fichier ne bouge pas. L'atelier situe les erreurs, signale les options inconnues et
  les étiquettes coupées, teste tous les réglages, et exporte en LaTeX (`.tex`) ou en `.tikz`.
  Fermer sans insérer garde un brouillon jusqu'à la fermeture de l'onglet.
- **Atelier des scènes** (`assets/js/express/atelier-manim.js`) : « Aperçu et code » d'une figure Manim, « Voir » d'une scène du
  chapitre, ou « Scènes Manim » dans l'atelier TikZ. Il insère la scène ou la met à jour comme pour un dessin.
- **Vérification** : le lint du format (trous sans réponse ou en double, mots de consigne et
  termes sans définition, applications sans correction, figures sans source ou absentes du
  manifeste), mis à jour à chaque frappe.
- **Problèmes** : groupe à part dans la liste de gauche. « Ordre, thèmes, difficulté » règle
  `problemes/index.json` ; le titre s’écrit dans le problème, la liste le reprend à la publication.
- **Nouvelle fiche** : « Nouvelle révision » dans les ressources d'un chapitre crée une fiche
  express.

Le Studio publie le JSON de la fiche, code TikZ et Python compris : c'est un texte lu par le moteur, jamais
exécuté comme un script. Les fichiers `figures/<id>.tikz` et `figures/<id>.py`, eux, sont déployés avec le site.

## 6. Conversion d'une fiche de l'ancien format

Toutes les fiches du dépôt sont au format express ; `tests/revisions_conformes.test.mjs` refuse le retour de l'ancien
format (blocs `definition`, `theorem`, `method`, `application`… en LaTeX allégé). Pour convertir un fichier
ancien venu d'ailleurs :

```
node scripts/legacy-to-express.mjs ancienne.json sortie.json
```

Correspondance :
1re section d'introduction → accueil (avec le portrait) ; introduction de section →
une première `idee` sans titre ; définition, propriété, théorème, remarque, exemple, démonstration → `idee` ;
méthode, « cela permet de », attention, résumé → `cadre` ; `\qst{…}` → énoncé, et une
étape par question quand la correction suit la liste numérotée de l'énoncé ; lexique →
`lexique` (un terme balisé par paragraphe) ; mots de consigne (`consignes.json`) → `\mot`.

Ce que la conversion ne peut pas écrire, et qui reste à faire à la main dans le Studio :
les formules à encadrer, les trous « ? » (choix et erreurs expliquées) et les figures
annoncées par les anciennes fiches (`graphId`, jamais écrites), listées par le rapport.

## Problèmes

Un problème est une fiche `"format": "express"` rangée dans `public/data/<classe>/problemes/<fichier>.json` ; ses figures
sont dans `problemes/figures/`. `problemes/index.json` donne l'ordre, le thème et la difficulté, et déclare
les figures (`figures: [{id, path, title}]`), comme le manifeste d'un chapitre.

**Listes.** Les titres des problèmes, les figures déclarées et les nombres de questions et d'exercices ne se recopient pas :
`npm run build` les reprend des fichiers (`json_engine::catalogue`), et `npm run audit` signale une liste en retard,
un fichier oublié ou une entrée sans fichier. Seul : `node scripts/manifests.mjs [--check]`.

- **Introduction** (`intro`) : une situation concrète, puis la question ; une photo de la situation à droite (`portrait`, `"photo": true`).
- **Deux ou trois parties** : les données, une figure animée, puis un bloc `questions` : la liste des questions, et une solution à trous.
- **Indice** : le champ `indice` d'une question (« Formule des probabilités totales. »). Le bouton « ? » l'ouvre, comme dans un exercice (`views/indice.rs`) ; il donne une piste, jamais la réponse.
- **À retenir** : deux ou trois phrases.

`node --test tests/problemes_1bac.test.mjs` vérifie les deux classes : index, indices, trous, formules et figures.
