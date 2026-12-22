# Mathix TikZ

Des figures TikZ qui bougent, dans le navigateur. Le même code se compile dans LaTeX et devient, sur la page, une figure avec points mobiles, curseurs et simulations. Les commandes interactives sont des commentaires `%!`, que LaTeX ignore.

```tikz
%! curseur r = 2 [0.5:3:0.1] {$r$}
%! point M = (2,1) sur cercle (0,0) \r
%! affiche {$x_M=\Mx$}
\draw[gray,->] (-3.5,0) -- (3.5,0);
\draw[thick] (0,0) circle (\r);
\draw[blue,thick] (0,0) -- (M) node[above right] {$M$};
```

## Dans ce projet

`npm run build` compile `src/` et `exemples.js` vers `vendor/mathix-tikz/`, chargé par `assets/js/express/` (fiches) et par l'atelier du Studio. Ne modifiez pas `vendor/mathix-tikz/` à la main.

### Couleurs et thèmes

Le thème clair ou sombre est déduit de la couleur du texte de la page et suit ses changements. Pour accorder les figures à une palette :

```css
:root[data-palette="ocean"] {
  --mt-blue: #0b5c8a;   /* couleur d'accent des figures */
  --mt-encre: #1b2a33;  /* traits et textes */
  --mt-papier: #ffffff; /* fond, pour les étiquettes « fill=white » */
}
```

Toute couleur de TikZ se redéfinit ainsi (`--mt-red`, `--mt-gray`…). Le nom de l'attribut, ici `data-palette`, est à adapter à celui de Mathix. Les attributs surveillés sur `html` et `body` sont `class`, `style`, `data-theme`, `data-mode`, `data-palette` et `data-color-scheme`. Pour tout autre mécanisme, appelez `figure.theme()`.

### Étiquettes floues ou mal composées

- La version doit être 2.0.1 ou plus (`version` est exporté par le module) : avant, les étiquettes étaient floues sur les écrans ordinaires.
- La feuille de style de KaTeX et ses polices (`fonts/`) doivent être chargées.
- N'agrandissez pas la figure avec `transform: scale(…)` ou `zoom` : donnez-lui une largeur plus grande, ou un texte plus grand avec `police: 16`.

## Commandes interactives

| Commande | Effet |
|---|---|
| `%! curseur a = 1 [0:5:0.1] {$a$}` | curseur ; la valeur s'écrit `\a` |
| `%! bascule v = 1 {texte}` | case à cocher, 0 ou 1 |
| `%! choix m = 1 {un, deux, trois}` | boutons au choix, `\m` vaut 1, 2, 3 |
| `%! bouton {Relancer} : v=0, y=3` | bouton qui change des variables |
| `%! point A = (1,2) dans -3:3 -2:2 pas 0.5` | point mobile ; coordonnées `\Ax`, `\Ay` |
| `… sur cercle (0,0) 2 angles 12` | point sur un cercle, avec 12 crans |
| `… sur segment A B`, `sur droite A B`, `sur axe x` | point sur une ligne |
| `… sur courbe {(\x)^2/2} dans -3:3` | point sur une courbe, `x` entre −3 et 3 |
| `%! calcule d = sqrt((\Ax)^2+(\Ay)^2)` | valeur calculée |
| `%! affiche {$d=\d$} si \d>1` | ligne sous la figure |
| `%! mission {texte} : abs(\d-2)<0.05` | objectif, validé quand la condition devient vraie |
| `%! etat x=0, v=3` | valeurs de départ d'une simulation |
| `%! derive x=\v, v=-\x` | équations différentielles ; `\t` est le temps |
| `%! evenement \x<0 : v=-\v, x=0` | action à l'instant où la condition devient vraie |
| `%! chaque 0.1 : n=\n+1, x=rnd` | mise à jour régulière, tirage au hasard |
| `%! trace (\t,\x) [blue]` | trace ; ajoutez `points` pour un nuage, un nombre pour la longueur, `si …` pour une condition |
| `%! fin \t>10` | arrêt |
| `%! boucle 6.28`, `vitesse 2`, `depart`, `pas 0.002` | réglages du temps |
| `%! rotation az el` | glisser sur la figure change deux angles |
| `%! vue -5:5 -3:3` | fenêtre fixe, conseillée pour ce qui bouge |
| `%! graine 7`, `%! description {…}` | hasard reproductible, texte pour lecteur d'écran |

## Animer

Des options, dans l'esprit de Manim, dont la valeur va de 0 (absent) à 1 (en place) : `trace` (le trait avance ;
`trace=a:b` garde une portion), `ecris`, `pousse`, `monte`, `vient={(x,y):u}`, `pulse`, `cerne`.
Allures : `~lisse`, `~lineaire`, `~lance`, `~pose`, `~rebond`, `~cascade` ; `0.8s` donne la durée ; un temps sans
variable est une attente. Un nœud animé garde sa place pour les traits qui s'y attachent, et le cadre
automatique est celui de la figure achevée. L'export LaTeX définit ces options dans le préambule.

## Piloter une figure

| | |
|---|---|
| `regle({ a: 2, M: [1, 3] })` | fixe variables et points |
| `anime({ a: 5 }, 700)` | y va en douceur, renvoie une promesse |
| `anime('u=1, v=1 ~cascade \| k=2 ~rebond 0.8s')` | plusieurs temps à la suite |
| `suspend()`, `reprend()`, `arrete()` | arrête le mouvement à l'instant près, le reprend, l'abandonne |
| `joue()`, `pause()`, `avance(0.05)`, `recommence()` | temps |
| `remplace(code)` | change le code, garde curseurs et points de même nom |
| `fige(true)` | bloque les manipulations, pour corriger un exercice |
| `peint((ctx, { X, Y, V }) => …)` | dessin libre sur une toile |
| `latex({ document: true })` | fichier LaTeX dans l'état actuel |
| `sur('change', f)` | aussi `mission`, `fin`, `erreur`, `rendu` ; renvoie la fonction qui désabonne |
| `variables`, `points`, `temps` | état actuel |

Une erreur de code s'affiche avec sa ligne (`erreur.ligne`) et la dernière figure correcte reste en place.

## TikZ pris en charge

- **Chemins** : `\draw \fill \filldraw \path \clip \shade`, droites, `-|`, `|-`, courbes de Bézier, `to[bend…, out, in]`, `rectangle circle ellipse arc grid plot`, `cycle`, coins arrondis.
- **Coordonnées** : polaires, relatives, `calc` (barycentres, projections), intersections de chemins, ancres, 3D avec `3d view`.
- **Nœuds** : ancres, formes usuelles, `positioning`, arbres (`child`), matrices, `pic` d'angles et d'angles droits, étiquettes `"…"`.
- **Styles** : `\tikzset`, styles à paramètre, flèches `arrows.meta`, tirets, motifs, dégradés, opacité, décorations (`brace snake coil zigzag markings`).
- **Programmation** : `\foreach` (avec `remember`, `evaluate`, `count`), `\def`, `\newcommand`, `\pgfmathsetmacro`, `\ifnum`, fonctions déclarées.
- **pgfplots** : `axis` en 2D, `\addplot` par expression, paramétrée ou par coordonnées, `fill between`, barres, légendes.
- **tkz-tab** : `\tkzTabInit \tkzTabLine \tkzTabVar \tkzTabIma`.

Une option inconnue est ignorée et signalée dans `figure.scene.ignores` ; le studio l'affiche.

## Limites

- Pas de `\addplot3`, d'axes logarithmiques, ni de données lues dans un fichier.
- Pas d'élimination automatique des faces cachées en 3D.
- `\x^2` vaut 9 quand `\x` vaut −3 ; LaTeX donnerait −9. L'export ajoute les parenthèses, mais écrivez de préférence `(\x)^2`.
- Le hasard et les graduations automatiques peuvent différer de ceux de LaTeX.
- Les textes passent par KaTeX : une commande LaTeX que KaTeX ne connaît pas ne s'affichera pas.

## Modifier la bibliothèque

1. Modifiez `src/` ou la galerie `exemples.js`.
2. Montez `version` dans `src/index.js` et `TIKZ_V` dans `engines/rust/mathix_frontend/src/views/express.rs` : le navigateur garde l'ancienne version tant que le numéro ne change pas.
3. `npm run build:rust`, `npm run build`, puis `npm test` (les essais du moteur sont dans `essais/`).
