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

La plupart des figures nouvelles s'écrivent en **Rasm**, un langage plus court compilé vers ce TikZ (`engines/rust/rasm`, guide : [RASM.md](../../doc/guides/RASM.md)). Le mode d'emploi pour auteurs est [Atelier.md](../../doc/guides/Atelier.md) ; les priorités sont dans la [feuille de route du moteur](../../doc/FEUILLE_DE_ROUTE_MOTEUR.md).

### Figures fixes et impression

`new Figure(hote, { code, fixe: true, theme: 'clair', hauteurMax: 480 })` ou
`<mathix-tikz fixe>` produit une vue SVG sans lecture, poignée ou curseur.
La largeur suit son conteneur. Le plafond de hauteur reste indépendant de la
hauteur de la fenêtre. Les étiquettes sont ajustées sur cette seule vue.
Pour une planche, attendre `document.fonts.ready` avant de lancer l'impression.

Les douze modèles de la galerie sont des sources modifiables. Après `npm run build`,
`node scripts/planche-sphere.mjs dist/figures` et
`node scripts/planche-maths.mjs dist/figures` les impriment avec Chrome et vérifient
les étiquettes au format A4 et à 390 px de large. Les polices et le moteur sont locaux.

Pour rejouer un corpus de documents, `node scripts/test-corpus-tikz.mjs entrees.json rapport.json`
lit un tableau JSON de `{ page, bloc, type, code }`. Chaque bloc est interprété seul.
Le rapport distingue les sorties vides, les erreurs, les dessins avec des options ignorées
et les dessins sans avertissement. Ajouter `--chrome` à la fin de la commande pour
tester les entrées `type: 'figure'` dans le navigateur, après `npm run build`.
Ce contrôle compare les catégories, recherche les erreurs KaTeX et signale les
étiquettes dépassant de plus de 2 px. Une lecture réussie ne garantit pas la fidélité
à PGF. Les codes des tutoriels externes restent hors du dépôt.

**Style classique (3.13.0).** `\usetikzlibrary{classique}` donne à toute une leçon le trait des figures de manuel et de
[tikz.net](https://tikz.net) : pointes de flèche LaTeX, `courbe` (bleue), `seconde` (rouge), `mobile` et `report` (le point qui
bouge et ses tirets, rouges), `appui` (tirets gris), `plage` (intervalle épais), `cote` (longueur), `vide` (point ouvert).
`\repere[classique]` trace les axes noirs, une grille très fine, et place $x$ et $y$ au bout des flèches, hors du dessin.
`O=above left` déplace le « O » quand une courbe passe par son coin. À l'export LaTeX, ces styles s'écrivent en entier.

**Nouveautés 3.20.0.** Le langage a son dictionnaire : [TIKZ.md](../../doc/guides/TIKZ.md) donne plus de mille écritures avec leur effet.
Il est produit par `npm run reference:tikz` depuis [catalogue.js](catalogue.js), et `tests/reference_tikz.test.mjs` essaie chaque
ligne : elle se lit, et une option doit changer le dessin. Une commande ajoutée au moteur sans entrée au catalogue fait échouer ce test.
Cet examen a fait corriger ce qui était accepté sans rien dessiner, ou mal dessiné :

- ombres : `drop shadow` sans valeur, `copy shadow`, `double copy shadow`, `circular glow`, `shadow scale` ;
- formes, nœuds et liens : `signal`, `every edge`, `cap=`, `pic text`, `\pgfnode`, l'inverseur `spdt` ;
- barres de TikZ : `ybar`, `xbar` et `xcomb` dans un `plot` ;
- pgfplots : `view={60}{30}`, `minor tick num` sans quadrillage, `scale only axis`, `error bars/…` et `error bar style` ;
- TeX : les registres `\newcount`, `\newdimen`, `\advance`, `\multiply`, `\divide` ; `\pgfdeclareradialshading` et ses trois arguments ;
- géométrie : `\tkzSetUpPoint`, `\tkzSetUpLine`, `\tkzSetUpStyle` ; `\tkzGetPoint` après `\tkzDefPointByFct` ; `color=` d'une aire de `tkz-fct` ;
- scènes Manim : un point à déplacer répond même si le film s'est arrêté à un arrondi de sa fin ;
- scènes Manim : `ImageMobject("nom.webp")` montre une photo confiée par la page (options `photos`, ou `images` dans le paquet).

**Nouveautés 3.19.0.** Une version de finition : aucune commande à apprendre, des figures plus justes.

- **Traits.** Les angles restent vifs (`miter limit=` est lu). Un trait de plus de 1,6 pt finit droit : un bâton s'arrête sur l'axe, à sa
  vraie hauteur. Une flèche touche son point, quelle que soit sa pointe. Les traits fins se posent sur des pixels entiers, les tirets ne
  changent plus pendant un tracé, un objet translucide pâlit d'un bloc. `ball color` a la lumière de TikZ.
- **Calculs.** Les arrondis de la machine ne trompent plus : `int(0.29*100)` vaut 29, `sin(30)` vaut 0,5, `tan(90)` n'existe pas, 2,675 s'écrit 2,68.
  Deux chemins tangents se rencontrent en un seul point (`name intersections`, `sort by`). Une oscillation rapide, comme `sin(25x)`, n'est plus
  prise pour une onde lente. Une courbe va jusqu'à son saut ou jusqu'au bord de son domaine.
- **Lecture.** `-- \foreach`, `{a,b,...,e}`, `2^1,2^...,2^5`, les autres fonctions de pgfmath (`isprime`, `hex`, `bin`, `dim`, `width`…) et les
  unités `pc`, `dd`, `cc`, `sp`.
- **Messages.** Une valeur impossible se dit, avec sa ligne : « Point impossible : « 1/0 » n'a pas de valeur. » Une figure animée qui passe par
  un instant limite dessine le reste et note la faute dans `figure.scene.fautes`.

**Nouveautés 3.17.0.** L'élève tire un point [dans l'espace](#tirer-un-point-dans-lespace) : sur un plan, une droite ou une sphère. Il fait
tourner la figure en glissant le fond. `%! rotation` reçoit ses angles de départ et le point gardé au milieu de la vue.

**Nouveautés 3.16.0.** Les [fractales](#fractales) : quatorze motifs calculés par le cœur Rust, en image ou en tracé, qui poussent
entre deux ordres et s'agrandissent sans fin. Un curseur se lit tout seul (`lecture 4`), une main montre le geste (`montre`), un
point prend sa couleur, et une page règle une figure (`habille`). `\cplx`, `\enpi` et `\vaut` écrivent un complexe, un angle en
radians et une valeur exacte ou approchée. Plusieurs objets se relient à la même cible.

**Nouveautés 3.15.0.** L'élève écrit sa réponse, jugée par le calcul exact, et relie des objets par un trait
([mode d'emploi](#toucher-poser-vérifier)). Pendant un glissement, le texte sous la figure garde sa hauteur : le dessin ne saute plus.

**Nouveautés 3.14.0.** L'élève touche un objet du dessin, pose des tuiles dans des cases, et demande la correction
([mode d'emploi](#toucher-poser-vérifier)).

**Nouveautés 3.13.0.**

- **Calcul exact** : `%! exact` dérive, intègre, résout ou cherche une limite, et la figure s'en sert ([voir plus bas](#calcul-exact)).
- **Simulations à erreur mesurée** : méthode de Dormand et Prince, pas coupé tant que l'erreur dépasse 10⁻⁹ ; `%! conserve` contrôle une énergie.
- **Axes** : pas rond choisi selon la place, petites graduations, grille interrompue autour des nombres, `\repere[valeurs au bord]`, `pas x`, `pas y`.
- **Nombres d'axe** : toujours alignés du même côté ; une courbe passe derrière leur liseré au lieu de les déplacer. `axis` de pgfplots suit la même règle et choisit un pas plus serré.
- **Points** : un cercle plein donné en points, de `1pt` à `3.5pt`, garde sa taille quand la figure est agrandie. Un rayon en centimètres suit l'échelle.
- **Angles** : un secteur coloré s'arrête au bord des côtés déjà tracés, sans mordre sur leur trait.
- **Cadre** : `%! vue … cadre 3:2` donne à chaque axe sa propre échelle.
- **Exploration** : `%! explore` laisse agrandir et déplacer la vue ; les graduations et les courbes sont recalculées.

**Nouveautés 3.12.0.** Repère gradué à grille fine (`\repere[fine]`), nombres choisis sur les axes, `let` avec des noms (`\p{fin}`), valeurs rangées par `\pgfkeys` hors du dossier `/tikz`, tracés `svg`, dérivations `l-system`, styles `to path`, `pgfinterruptboundingbox`, fondus, axes inversés de `pgfplots`.

**Nouveautés 3.11.0.** Un premier essai sur 265 codes publiés a donné 228 lectures sans erreur, dont 184 sans option ignorée. Un autre essai sur les [tutoriels LaTeXDraw](https://latexdraw.com/blog/) porte sur 365 blocs contenant un environnement graphique complet. Il produit 325 sorties non vides, dont 283 sans option ignorée signalée. Parmi ces 283 blocs, 11 référencent des images externes absentes du test.

- Macros de TeX : `\def`, `\newcommand` avec option, `\let`, `\csname`, `\ifnum`, `\ifx`, `\pgfmathsetmacro`, listes `{…}[i]`.
- `pgfkeys`, styles à paramètres, `pic` nommés, `matrix`, couches, `\pgftransform…` et tracés `\pgfpath…`.
- Repères de l’espace : bibliothèque `3d` et `tdplot`. Circuits de `circuitikz` : `to[R=$R$]`, sources, amplificateurs.
- Lecture tolérante : l’option `tolerant` ou la ligne `%! tolerant` saute une instruction illisible et dessine le reste. `rend()` renvoie `fautes: [{ ligne, message }]`.
- Une commande inconnue est nommée, avec la plus proche : « Vouliez-vous écrire \draw ? ».
- Unités de `siunitx`, raccourcis `\vb`, `\dv`, `\pdv`, `\abs`, `align*` et `gather` dans une étiquette.

**Depuis la 3.10.0.**

- La flèche `->` a la pointe ouverte de TikZ (`to`). `-Stealth`, `-Latex` et les autres pointes nommées ne changent pas.
- Un document LaTeX entier se colle tel quel : préambule, `\tikzmath`, `\pgfkeys`, plusieurs `tikzpicture`. Il garde les couleurs de `xcolor`.
- Surfaces lissées, avec leur contour, leur courbure et leurs géodésiques ([détail](#surfaces-et-courbes)).
- Groupes finis : table, sous-groupes, quotient, graphe de Cayley ([détail](#groupes-finis)).
- Si les étiquettes débordent seules de l’écran, le texte rétrécit un peu au lieu d’écraser la figure. Une case de tableau et une légende gardent leur place.

**Depuis la 3.9.0.** La finition des figures est automatique. Une surface pâle passe sous les axes de `\repere`, et un rond vide passe sur le trait qu’il arrête. Les nombres d’un axe sont centrés sur leur graduation : le quadrillage s’interrompt derrière eux. Un trait en tirets est plein à ses bouts et à ses coins.

**Depuis la 3.8.0.** La [première scène mixte](../../doc/contrats/scene-mixte-v1.json) utilise les deux lecteurs Rust et le même objet pour le point TikZ et le `Dot` Manim. L’Atelier propose **Essayer TikZ + Manim** pour la manipuler. Le [plan Ultimate](../../doc/TIKZ_DYNA_ULTIMATE.md) précise la suite de la migration.

`npm run build` compile `src/` et `exemples.js` vers `vendor/mathix-tikz/`, chargé par `assets/js/express/` (fiches) et par l'atelier du Studio. Ne modifiez pas `vendor/mathix-tikz/` à la main.

### Une scène Manim

```js
import { chargerManim } from './src/manim/moteur.js';
import { monterManim } from './src/manim/lecteur.js';

await chargerManim('/vendor/mathix-tikz/manim_engine.wasm');
const vue = await monterManim(hote, sourcePython, { sombre: false });
vue.va(3.5);        // secondes ; aussi lis(), pause(), video(), ferme()
```

Une scène ne lit aucun fichier. Pour qu'elle montre une photo avec `ImageMobject("livre.webp")`, la lui confier par son nom : `photos: { 'livre.webp': adresse }`. `photosDe(source)` donne les noms que la scène attend.

`ouvrirManim(source)` rend le film seul : `duree`, `etapes`, `avis`, `image(t, largeur)`, `dessine(ctx, t)`, `svg(t)`. Une faute porte `ligne` et `message`. `planche(t)` donne la même image pour le papier, sur fond blanc. Ces deux modules ne sont pas dans `mathix-tikz.js` : l’Atelier les livre avec sa fenêtre, et une fiche charge `manim.js`, qui n’a que l’image et son horloge (`monterImage`). Mode d’emploi et référence : [MANIM.md](../../doc/guides/MANIM.md).

### Une scène mixte en 3.8

```js
import { monterSceneMixte } from './mathix-tikz.js';

// documentMixte est un objet conforme à doc/contrats/scene-mixte-v1.json.
const vue = await monterSceneMixte(hote, documentMixte);
vue.aller(1000);                 // temps en millisecondes
vue.lire();
vue.camera(1.25);               // la lecture continue pendant le zoom
// Au démontage du composant, appeler vue.detruit().
```

Le lecteur expose aussi `pause()`, `reinitialise()` et `etat`. Les options du troisième argument sont `lecture`, `change(etat)`, `signal` et `wasm`. Pour les calculs seuls, `await ouvrirSceneMixte(documentMixte, wasm)` fournit `pose(ms)`, `glisse(ms, [x, y])`, `reprend(ms)`, `reinitialise()` et `ferme()`. Par défaut, le WASM est chargé une fois à côté du module avec le même paramètre de version. On peut fournir une URL, des octets ou un module compilé.

Le [cœur Rust](../rust/scene_mixte/src/lib.rs) lit les deux textes et leur liaison à l’ouverture. Une instance possède une chronologie et un journal. L’hôte reçoit la construction une fois, puis quatre nombres par pose (deux coordonnées, repos en millisecondes, indicateur de suspension). Une erreur de syntaxe porte `source`, `ligne` et `message`. Une édition refusée laisse la vue précédente en place.

Le profil actuel accepte un point contraint sur un segment, un trait, une étiquette, un `Dot`, `self.add`, une ou plusieurs instructions `self.play` avec `.animate.move_to` et `rate_func=linear`, et `self.wait`. Le temps Manim s’exprime en secondes. Le plan est `z = 0`. Une instruction par ligne, 512 lignes par source, 256 actions et une heure par scène au plus. Les autres commandes reçoivent un diagnostic. Les figures TikZ et Rasm classiques restent sur leur chemin habituel.

Après `npm run build:rust` et `npm run build`, produire et vérifier une page autonome sans serveur.

```sh
node scripts/demo-scene-mixte.mjs
node scripts/verifie-scene-mixte.mjs
```

Le premier script crée `dist/scene-mixte.html`. Le second exerce le fichier hors ligne et l’Atelier distribué dans Chrome. Les deux acceptent un autre chemin de fichier en premier argument.

### Le cœur Rust des figures classiques

`figure_engine.wasm`, posé à côté du module, est écrit en Rust (`engines/rust/figure_engine`). Il assure notamment les calculs suivants.

- **placer les étiquettes** : chacune s'écarte au plus près de sa place pour ne toucher ni un trait, ni une autre étiquette, ni le bord. Le placement global utilise les étapes fournies dans `etats`. À chaque image, `protection.js` cherche d’abord du côté demandé par le nœud et amortit la correction locale. La projection du point suit directement la caméra.
- **lisser les courbes** : une suite de points devient une courbe de Bézier, coins gardés ;
- **mesurer la lisibilité** : `figure.lisibilite()`.

Le reste (lecture du code, expressions, dessin) est en JavaScript. Le cœur se charge une fois, avant la première figure :

```js
import { chargerCoeur, creerFigure } from './mathix-tikz.js';
await chargerCoeur();             // ou chargerCoeur('/chemin/figure_engine.wasm')
creerFigure(hote, { code, etats: [{ u: 0 }, { u: 1 }] });
```

Sans WebAssembly, le contrôle local des étiquettes fonctionne toujours. Le placement commun aux étapes et la mesure de lisibilité nécessitent le cœur Rust.

| Option | Effet |
|---|---|
| `etats` | valeurs des variables à la fin de chaque étape : l'étiquette trouve une place bonne pour toutes |
| `reserve` | fonction qui renvoie `{ w, h }` en pixels : coin en haut à droite gardé libre, pour un bouton de la page |
| `fixe: true` | vue courante pour une vignette ou une impression, avec placement automatique du texte |
| `etiquettes: 'fixes'` | aucune étiquette n'est déplacée ; dans le code, `%! etiquettes fixes` |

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

Une figure prend les couleurs de l’application. Un document qui contient `\begin{document}` garde celles de `xcolor` en thème
clair ; pour les demander ailleurs, écrivez `%! couleurs natives`. `%! couleurs theme` fait l’inverse.

### Étiquettes floues ou mal composées

- La version doit être 2.0.1 ou plus (`version` est exporté par le module) : avant, les étiquettes étaient floues sur les écrans ordinaires.
- La feuille de style de KaTeX et ses polices (`fonts/`) doivent être chargées.
- N'agrandissez pas la figure avec `transform: scale(…)` ou `zoom` : donnez-lui une largeur plus grande, ou un texte plus grand avec `police: 16`.

## Commandes interactives

| Commande | Effet |
|---|---|
| `%! curseur a = 1 [0:5:0.1] {$a$}` | curseur ; la valeur s'écrit `\a` |
| `%! curseur a = 0 [0:1:.01] {Tour} lecture 4` | le même, avec un bouton qui le parcourt en 4 secondes |
| `%! montre (0,0) -- (3,0)`, `%! montre (1,1)` | une main montre le geste, jusqu'au premier de l'élève |
| `%! bascule v = 1 {texte}` | case à cocher, 0 ou 1 |
| `%! choix m = 1 {un, deux, trois}` | boutons au choix, `\m` vaut 1, 2, 3 |
| `%! bouton {Relancer} : v=0, y=3` | bouton qui change des variables |
| `%! point A = (1,2) dans -3:3 -2:2 pas 0.5` | point mobile ; coordonnées `\Ax`, `\Ay` |
| `… couleur orange` | couleur du point mobile, après sa zone |
| `… sur cercle (0,0) 2 angles 12` | point sur un cercle, avec 12 crans |
| `… sur segment A B`, `sur droite A B`, `sur axe x` | point sur une ligne |
| `… sur courbe {(\x)^2/2} dans -3:3` | point sur une courbe, `x` entre −3 et 3 |
| `… espace {3-\x+\y}`, `… espace sphere (0,0,0) 2` | [point de l'espace](#tirer-un-point-dans-lespace) ; `\Az` en plus |
| `%! calcule d = sqrt((\Ax)^2+(\Ay)^2)` | valeur calculée |
| `%! exact A = integre(x^2, x, 0, 1)` | [calcul exact](#calcul-exact) : dérivée, intégrale, solutions, limite |
| `%! affiche {$d=\d$} si \d>1` | ligne sous la figure |
| `%! mission {texte} : abs(\d-2)<0.05` | objectif, validé quand la condition devient vraie |
| `%! touche a = 0 {Voyant}` | [objet à toucher](#toucher-poser-vérifier) : `\a` passe de 0 à 1 |
| `%! case K = (0,0) 1.2x.9 {nom}`, `%! tuile A = (0,2) {$4x$}` | [tuiles à poser](#toucher-poser-vérifier) dans des cases |
| `%! saisie K = (0,0) 3x.9 {nom} attend {5x+4}` | [réponse à écrire](#toucher-poser-vérifier), jugée sans arrondi |
| `%! prise A = (0,0) 2x1 {texte}`, `%! cible K = (4,0) 2x1 {texte}` | [objets à relier](#toucher-poser-vérifier) par un trait |
| `%! verifie {Vérifier} si \pn>0` | [les objectifs se jugent au bouton](#toucher-poser-vérifier), pas au passage |
| `%! conseil {texte} si \pn>4` | phrase montrée après une réponse fausse |
| `%! etat x=0, v=3` | valeurs de départ d'une simulation |
| `%! derive x=\v, v=-\x` | équations différentielles ; `\t` est le temps |
| `%! conserve E = (\v)^2/2+(\x)^2/2` | grandeur qui doit rester constante ; le contrôle de la figure le vérifie sur vingt secondes |
| `%! pas 0.004` | durée d’un pas affiché, en secondes, positive et finie. Par défaut, 1/240 s ; le calcul coupe ce pas quand la précision le demande |
| `%! evenement \x<0 : v=-\v, x=0` | action à l'instant où la condition devient vraie |
| `%! chaque 0.1 : n=\n+1, x=rnd` | mise à jour régulière, tirage au hasard |
| `%! trace (\t,\x) [blue]` | trace ; ajoutez `points` pour un nuage, un nombre pour la longueur, `si …` pour une condition |
| `%! fin \t>10` | arrêt |
| `%! boucle 6.28`, `vitesse 2`, `depart`, `pas 0.002` | réglages du temps |
| `%! rotation az el` | glisser sur la figure change deux angles, 30° et 20° au départ |
| `%! rotation az=118 el=22 autour (1,1,0)` | angles choisis ; le point `(1,1,0)` reste au milieu de la vue |
| `%! vue -5:5 -3:3` | fenêtre fixe, conseillée pour ce qui bouge |
| `%! vue 0:10 0:100 cadre 3:2` | même fenêtre dans un cadre 3:2 : chaque axe a sa propre échelle |
| `%! explore` | la vue s'agrandit et se déplace (deux doigts, ou Ctrl et molette) ; `\xmin`, `\xmax`, `\ymin`, `\ymax` donnent les bords |
| `%! graine 7`, `%! description {…}` | hasard reproductible, texte pour lecteur d'écran |
| `%! type animation` | ce que voit l'élève : `figure`, `animation` ou `dynamique` ; contrôlé par l'Atelier et les tests |
| `%! etiquettes fixes` | garde chaque étiquette exactement où le code la pose |

### Tirer un point dans l'espace

Le doigt ne donne que deux nombres. Le mot `espace` nomme le support du point, qui donne le troisième.

```latex
%! rotation az=118 el=22 autour (1,1,1)
%! vue -3:3 -2.5:2.5
%! point M = (1,1) dans 0:3 0:3 pas .5 couleur orange espace {3-\x}
\begin{scope}[3d view={\az}{\el}]
\draw[->] (0,0,0) -- (3,0,0); \draw[->] (0,0,0) -- (0,3,0); \draw[->] (0,0,0) -- (0,0,3);
\draw[dashed] (\Mx,\My,0) -- (\Mx,\My,\Mz);
\end{scope}
```

| Support | Réglages entre parenthèses et dans `dans` | Variables |
|---|---|---|
| `espace {z}`, avec `\x` et `\y` | abscisse et ordonnée ; `z` doit être affine, donc un plan | `\Mx`, `\My`, `\Mz` |
| `espace {x}{y}{z}`, avec `\t` | le paramètre de la droite | les mêmes et `\Mt` |
| `espace sphere (a,b,c) R` | longitude et latitude, en degrés ; `pas` aussi | les mêmes, `\Mlon` et `\Mlat` |

- Le support peut dépendre d'un curseur : `espace {\h}` donne un plan horizontal à la hauteur `\h`.
- La figure doit déclarer `%! rotation az el` et se dessiner dans `3d view={\az}{\el}`, sans échelle ni décalage.
- Avec `autour`, seules les dimensions de `%! vue` comptent : son centre est le point nommé.
- Un plan vu par la tranche ne suit plus le doigt. Choisissez un angle de départ qui le montre de face.

### Toucher, poser, vérifier

**Toucher.** La directive déclare l'état, l'option `touche=` désigne l'objet : un tracé, un nœud ou un scope.

```latex
%! touche p = 0 fois 8 {Part}
\foreach \i in {0,...,7} {
  \pgfmathsetmacro{\q}{70*\p[\i]}
  \filldraw[touche={p:\i},fill=blue!\q!white] (0,0) -- ({45*\i}:2) arc ({45*\i}:{45*\i+45}:2) -- cycle;
}
```

| Déclaration | Dans le dessin | Valeurs |
|---|---|---|
| `%! touche a = 0 {Voyant}` | `touche=a` | `\a` vaut 0 ou 1 ; `sur 3` : 0, 1, 2 puis 0 |
| `%! touche p = 0 fois 8 {Part}` | `touche={p:\i}`, `\i` de 0 à 7 | `\p[\i]` ; `\pn` compte les objets allumés |
| `%! touche p = 1,0,0,1 {Voyant}` | `touche={p:\i}` | le même tableau, avec ses valeurs de départ |
| `%! touche m = 0 {carte A, carte B}` | `touche={m:1}`, `touche={m:2}` | un seul choix : `\m` prend la valeur touchée |

Le texte entre accolades est le nom lu par un lecteur d'écran. Un objet plus petit que 44 pixels reçoit une marge
invisible ; entre deux voisins, le plus proche du doigt répond. Au clavier : tabulation, puis espace ou entrée.

**Poser.** `%! case` et `%! tuile` dessinent aussi l'objet ; le texte d'une tuile est son étiquette.

| Déclaration | Valeurs |
|---|---|
| `%! case K = (0,0) 1.2x.9 {premier terme}` | `\K` : ce que vaut la tuile posée ; `\Kn` : son rang ; 0 si la case est vide |
| `%! tuile A = (0,2) {$4x$} vaut 4` | `\A` : le rang de la case où elle est, 0 en réserve ; sans `vaut`, son rang |

Une case n'a qu'une tuile : l'occupante prend la place laissée libre. Lâchée ailleurs, une tuile revient en réserve ;
touchée sans glisser, elle va dans la première case libre. Au clavier, les flèches changent de case et Échap rend la tuile.
`nue` après une case retire son cadre. `\node[tuile=A,…] at (A) {…};` remplace le dessin d'une tuile ; `(A)` et `(K)` sont des points.

**Écrire.** `%! saisie` dessine une case. Un clavier s'ouvre sous la figure, avec les seules touches utiles : elles se
déduisent de la réponse attendue et des erreurs prévues. Le clavier de l'ordinateur marche aussi.

```tex
%! saisie K = (3,0) 3x.9 {forme développée} attend {x^2+6x+9}
%! verifie {Vérifier} si \Kn
%! mission {Forme développée} : \Kjuste && \Kreduit
%! conseil {Il manque le double produit.} si K vaut {x^2+9}
```

| Valeur | Sens |
|---|---|
| `\K`, `\Kn` | la valeur si c'est un nombre ; 1 dès que l'écriture est lisible |
| `\Kjuste` | égale à `attend`, sous n'importe quelle écriture : `9+6x+x²` convient |
| `\Kreduit`, `\Kfactorise` | développée et réduite ; produit dont aucun facteur ne se factorise encore |
| `\Kirreductible`, `\Kscientifique` | fraction simplifiée ; $a\times10^n$ avec $1\le a<10$ |
| `K vaut {x^2+9}` | dans une condition : la réponse est égale à cette erreur prévue |

La forme se lit sur ce qui est écrit : `2x+3x` est juste pour `5x`, mais pas réduit. Une condition ne connaît pas la négation :
écrivez `\Kreduit==0`. Un nombre simple se juge en JavaScript. Une formule charge `calcul.wasm`, qui compare sans arrondi
([reponse.rs](../rust/calcul/src/reponse.rs)). Le contrôle de la figure signale une réponse attendue illisible.

**Relier.** L'élève tire un trait d'une `prise` à une `cible`, ou touche l'une puis l'autre.

| Déclaration | Valeurs |
|---|---|
| `%! prise A = (0,0) 2x1 {médianes}` | `\A` : le rang de la cible reliée, 0 si aucune |
| `%! cible K = (4,0) 2x1 {centre}` | `\Kn` : le rang de la prise reliée ; `nue` : sans cadre, autour de votre dessin |

Une cible reçoit un seul trait ; s'il y a plus de prises que de cibles, elle en reçoit plusieurs. La taille d'une prise ou d'une cible vaut pour les suivantes. Les prises ne se mélangent pas
avec des tuiles dans une même figure.

**Vérifier.** Avec `%! verifie`, les objectifs attendent le bouton. Il s'allume quand l'élève a changé quelque chose et
que la condition est vraie. Le verdict s'efface à la première modification. Un seul conseil s'affiche : le premier qui convient.

## Caméra et haute définition

Le centre de la caméra s'exprime dans les coordonnées du dessin. Un zoom de 1 conserve
l'échelle de départ. La largeur du cadre et la taille des lettres restent stables.
Les coordonnées et le zoom sont des expressions, réévaluées à chaque image.

```tex
%! vue -4:4 -2:3
%! curseur u = 0 [0:1:0.005] {Trajet}
%! calcule a = 4*\u-2
%! camera (\a,{\a*\a/3}) {1+sin(180*\u)^2}
\draw[blue,very thick] plot[domain=-4:4] (\x,{\x*\x/3});
\fill (\a,{\a*\a/3}) circle (1.5pt) node[above right] {$M$};
```

Pour suivre un point interactif `M`, écrivez `%! camera (\Mx,\My) 1.5`.
Le zoom accepté va de 0,05 à 64. Le cadrage agit sur la fenêtre du navigateur.
L'export LaTeX conserve le dessin complet.

```js
await figure.camera({ x: 1, y: 0.5, zoom: 2 }, 1200);
await figure.camera(null, 900); // revient au cadrage du code
```

Sur une figure qui déclare `%! rotation az el` et utilise `3d view={\az}{\el}`,
ajoutez `azimut` et `elevation` en degrés dans la cible. L'orbite emprunte le chemin
le plus court entre deux poses. Depuis la version 3.5, on peut transmettre un tableau
de poses partielles pour décrire un tour complet autour du sujet.

```js
const { azimut: a, elevation, zoom } = figure.vueCamera;
await figure.camera([
  { azimut: a + 100, elevation: 38, zoom: zoom * 1.05 },
  { azimut: a + 225, elevation: 18 },
  { azimut: a + 360, elevation, zoom }
], 9000);
```

Chaque pose hérite des valeurs manquantes de la précédente. La durée totale est répartie
suivant les déplacements, les angles et le changement de zoom. Les poses intermédiaires
partagent leur vitesse et le zoom est interpolé sur une échelle logarithmique.
Les azimuts restent continus au passage de 360°. Pour échantillonner sans lecteur,
`parcoursCamera(depart, poses, duree)(u)` attend une fraction de temps **linéaire** entre 0 et 1.
Une pose unique peut aussi être donnée directement à `camera`, comme auparavant.

`suspend()` fige le mouvement et `reprend()` le poursuit. Un glissement manuel
sur une figure qui déclare `%! rotation` reprend la main sur l’orbite.

`camera` et `anime` utilisent la même chronologie. Lancer l'une interrompt l'autre.
Le réglage système de réduction des animations affiche directement la vue finale.

### Expériences finies

`denombre(6, 2, { mode: 'simultane', seuil: 4, compte: 2 })` donne un objet
immuable de cardinal 15 et la liste `issues` des six paires favorables.
Le premier nombre désigne l’effectif de départ, le second la taille du tirage.
Le filtre `premier: 1` retient les listes dont le premier objet est le numéro 1.
Il est réservé aux modes ordonnés. `cardinal` reste la taille de l’univers
initial. Pour une probabilité conditionnelle, comptez les listes satisfaisant
la condition et utilisez ce nombre comme dénominateur.
La commande `\issues` utilise ce même calcul. Le cœur WebAssembly réalise un
parcours avec élagage des sommes et des effectifs impossibles. Sans WebAssembly,
le parcours JavaScript conserve les résultats et leur ordre. Le cache conserve
les 32 dernières requêtes, indépendamment de la position de la caméra et du
temps de lecture. Les limites sont de 32 objets, huit tirages, un million
de listes avant filtrage (`n ** k`) et 64 issues retenues par schéma.
Voir le [guide Atelier](../../doc/guides/Atelier.md#11-schémas) pour les options.

### Simulation

Le moteur intègre les dérivées par la méthode de Dormand et Prince, d'ordre 5. À chaque pas, deux estimations
donnent l'erreur ; tant qu'elle dépasse 10⁻⁹, le pas est coupé. Une comète très allongée ou un ressort très raide
restent donc justes sans réglage. `simulation.bilan` donne les pas calculés, les pas coupés et la plus grande erreur
acceptée. Un frottement sec, dont la force saute sans cesse, est suivi au pas affiché.

Si plusieurs conditions deviennent
vraies au cours d’un pas, il localise le premier passage observé par dichotomie,
applique les changements puis recalcule la trajectoire restante. Les affectations
d’une même action lisent toutes les valeurs d’avant cette action. Pour éviter de
manquer un aller-retour entre deux échantillons, choisissez un pas plus court que
la durée du phénomène. Le moteur limite à 16 les reprises d’un même pas en cas
de rebonds très rapprochés.

### Calcul exact

Une ligne `%! exact` pose une question ; la réponse sert dans tout le dessin. Le calcul est fait par la crate Rust
[`calcul`](../rust/calcul/src/lib.rs), sans réseau : fractions et radicaux exacts, jamais arrondis en chemin.

```tikz
%! curseur a = 2 [0:3:0.1] {$a$}
%! exact f(x) = x^3 - 3x
%! exact df(x) = derive(f(x), x)
%! exact R = resous(df(x) = 0, x)
%! exact A = integre(f(x), x, 0, a)
\draw[blue] plot[domain=-2:2] (\x,{f(\x)});
\foreach \r in \R \fill (\r,{f(\r)}) circle (2pt);
\node at (0,3) {$f'(x)=\exact{df}$ et $A\egal{A}$};
```

| Question | Réponse |
|---|---|
| `derive(f(x), x)`, `derive(f(x), x, 2)` | dérivée, dérivée seconde |
| `primitive(f(x), x)`, `integre(f(x), x, 0, 1)` | primitive vérifiée par dérivation ; intégrale, comparée à sa valeur numérique |
| `limite(f(x), x, inf)`, `limite(f(x), x, 0, droite)` | limite, d'un côté si on le demande |
| `resous(f(x) = 0, x)` | solutions, chacune reportée dans l'équation ; une équation trigonométrique remplit la vue |
| `equadiff(y' = 2y, y(0) = 1)` | solution d'une équation différentielle, ordre 1 ou 2 |
| `simplifie`, `developpe`, `factorise`, `taylor(f(x), x, 0, 3)`, `valeur` | autres formes |

- `\exact{A}` écrit la réponse en LaTeX. `\egal{A}` ajoute « = » si elle est exacte, « ≈ » sinon.
- Une question sans réponse arrête la figure avec sa ligne et la raison : « Cette intégrale ne converge pas ».
- **L'élève ne calcule rien.** En enregistrant, l'Atelier garde les réponses dans une ligne `%=` à la fin du code. Le module
  `calcul.wasm` ne se charge que dans l'Atelier. Pour un fichier écrit à la main : `node scripts/exact.mjs figure.tikz`.
  Si l'on change une question, l'ancienne réponse ne vaut plus et les contrôles le disent.

### Tirages et calculs reproductibles en 3.7

La scène « Trier les paires » montre un tirage simultané de deux boules parmi six.
Les quatre premières sont vertes. Pour vérifier les effectifs et simuler des répétitions,
on peut appeler le même programme Rust depuis la page, le serveur natif ou Node.

```js
const r = await MT.simulerTirages({
  n: 6, k: 2, mode: 'simultane', seuil: 4, essais: 10000, graine: 42
});
console.log(r.cardinal, r.favorables); // 15, [1, 8, 6]
console.log(r.lieu, r.moteur, r.observes);
```

L’indice des colonnes est le nombre de succès. Les objets de numéro 1 à
`seuil` sont des succès. Ici, la colonne 1 contient les huit paires mixtes.
`favorables` donne les effectifs exacts sur `cardinal` issues équiprobables.
`observes` donne les effectifs expérimentaux sur `essais` tirages.
`etapes` contient au plus 32 relevés cumulés, le dernier étant `observes`.

| Option | Valeurs |
|---|---|
| `n`, `k` | 1 à 32 objets, 1 à 8 choix. Sans remise, `k` ne dépasse pas `n`. |
| `mode` | `remise` par défaut, `successif` pour des choix ordonnés sans remise ou `simultane` pour un groupe |
| `seuil` | 0 à `n`, par défaut 1 |
| `essais` | 1 à 250 000, par défaut 1 000 |
| `graine` | entier non signé sur 32 bits, par défaut 1 |

Le deuxième argument accepte `{ lieu, signal }`. En mode `auto`, sur HTTP(S),
le lecteur essaie `POST /api/figure-engine` sur la même origine avec ces six
paramètres JSON. La taille maximale du corps est de 1 024 octets. Le serveur
natif exécute le calcul hors de la boucle asynchrone. Node utilise le module
WebAssembly. En cas d’échec ou après trois secondes, le navigateur calcule
localement. `local` évite l’appel réseau si le cœur est déjà chargé. `serveur`
propage les erreurs HTTP. Le signal d’annulation interrompt l’attente réseau.
Le calcul local est synchrone. Préparer les résultats avant la lecture.

### Mise en page

Les paragraphes centrés utilisent une répartition équilibrée des lignes.
`\mbox{…}` garde un groupe ensemble et `\\[3pt]` ajoute de l’espace après une ligne.

```tikz
\node[text width=5.6cm,align=center,font={\fontsize{10pt}{14pt}\selectfont}]
  at (0,0) {\textbf{Même couleur}\\[3pt]Les boules $1$ et $2$ sont vertes.};
```

Dans une animation de cours, réserver les phrases aux commentaires `% etape` et `% bilan`.
Le lecteur les dispose sous la figure.

### Performances

- `figure.temps.rendu` mesure le temps moyen lissé du calcul et de la mise à jour en millisecondes.
  `figure.temps.fps` estime la cadence des rendus en mouvement sur des fenêtres de 250 ms.
  La dernière mesure reste consultable à l'arrêt. Cette valeur ne mesure pas la présentation physique des images par l'écran.
- `figure.temps.support` indique `svg` ou `webgl2`. Le mode automatique essaie WebGL 2
  pour une nappe opaque dessinée en premier, d'au moins 225 facettes à maillage visible, sans motif,
  dégradé, découpe ni tirets. `gpu: false` impose le SVG. `gpu: true` autorise aussi
  les contextes WebGL 2 signalés lents par le navigateur. En cas d'échec ou de perte
  du contexte, la figure revient au SVG. Les étiquettes restent composées en HTML.
- Les tracés SVG restent vectoriels. Les toiles des simulations et du GPU suivent la
  densité de l'écran, avec un plafond de 4×, 12 millions de pixels et 8 192 pixels par côté.
  Le moteur recale les lettres à l'arrêt et quand la densité de l'écran change.

La nappe peut être suivie d’axes, de traits et de nœuds. Sa projection et son
éclairage s’effectuent dans les nuanceurs pendant le mouvement. L’arrêt et
l’impression utilisent la géométrie vectorielle. La perte du contexte WebGL
laisse le dessin disponible en SVG.

Une courbe cartésienne compatible est échantillonnée dans Rust en un seul appel.
Les graphes non pris en charge et les discontinuités conservent le tracé adaptatif.
Les modules `src/figure/horloge.js` et `lecture.js` partagent un seul appel
`requestAnimationFrame` par figure pour la caméra, les gestes et la simulation.
Les traînes de longueur imposée utilisent un tampon circulaire.

Après `npm run build`, lancer `node scripts/bench-tikz.mjs` dans un environnement
avec Chrome. Le paramètre facultatif est le dossier d’un autre moteur compilé.
`TIKZ_GPU=1` autorise aussi les pilotes logiciels. Le rapport donne la médiane,
le 95e centile du temps CPU de mise à jour avec mise en page, la cadence des
callbacks et le pilote déclaré par Chrome. Il ne chronomètre pas le travail
asynchrone du GPU.

## Animer

Des options, dans l'esprit de Manim, dont la valeur va de 0 (absent) à 1 (en place) : `trace` (le trait avance ;
`trace=a:b` garde une portion), `ecris`, `pousse`, `monte`, `vient={(x,y):u}`, `pulse`, `cerne`.

| Option | Effet |
|---|---|
| `devient={(0,0) circle (1):\u}` | le tracé devient l'autre tracé ; sur un nœud, `devient={$x^2$:\u}` passe d'une formule à l'autre, terme à terme : les termes communs glissent, les autres se fondent (`{{…}}` garde un groupe) |
| `suit={(0,0) arc (0:180:2):\u}` | l'objet parcourt le chemin |
| `deforme={\x+\y,\y:\u}` | (x ; y) va en (x + y ; y) : sur un `scope`, tout le plan se déforme |
| `zoom={(1,1):1+\u}` | agrandit autour d'un point |
| `passe=\u` | un éclair parcourt le trait |
| `flash`, `secoue`, `souligne` | attirent l'œil un instant |

Allures : `~lisse`, `~lineaire`, `~lance`, `~pose`, `~rebond`, `~elastique`, `~cascade` ; `0.8s` donne la durée ; un temps sans
variable est une attente. Un nœud animé garde sa place pour les traits qui s'y attachent, et le cadre
automatique est celui de la figure achevée. L'export LaTeX définit ces options dans le préambule.

## Géométrie plane

Les commandes sont celles de `tkz-euclide` : le même code se compile dans LaTeX.

- **Points** : `\tkzDefPoint \tkzDefPoints \tkzDefMidPoint \tkzDefBarycentricPoint \tkzDefPointWith \tkzDefPointOnLine \tkzDefPointOnCircle`, puis `\tkzGetPoint{M}` ou `\tkzGetPoints{M}{N}`.
- **Transformations** : `\tkzDefPointBy[…]` avec `translation`, `rotation`, `reflection`, `symmetry`, `homothety`, `projection`, `inversion`.
- **Triangles** : `\tkzDefTriangleCenter[circum | in | ex | ortho | centroid | euler | symmedian | gergonne | nagel | spieker | feuerbach]`, `\tkzDefSpcTriangle[medial | orthic | intouch | excentral | tangential]`, `\tkzDefCircle[circum | in | ex | euler | apollonius | diameter]`.
- **Droites** : `\tkzDefLine[mediator | bisector | perpendicular=through C | parallel=through C | tangent from=P]`, `\tkzInterLL \tkzInterLC \tkzInterCC`.
- **Figures** : `\tkzDefEquilateral \tkzDefSquare \tkzDefParallelogram \tkzDefTriangle \tkzDefRegPolygon[side,sides=7]`.
- **Dessin et codage** : `\tkzDraw…`, `\tkzFill…`, `\tkzMark…`, `\tkzLabel…`, `\tkzAutoLabelPoints[center=G]`. Les gestes d'animation s'y appliquent : `\tkzDrawCircle[trace=\u](O,A)`.

## Espace

`\solide[options]{type}` dans un `scope` avec `3d view={tour}{hauteur}`. Les arêtes cachées passent seules en pointillés.

| | |
|---|---|
| Types | `cube pave prisme pyramide tronc tetraedre octaedre dodecaedre icosaedre cylindre cone sphere tore plan convexe polyedre surface revolution` |
| Taille | `arete`, `dims={3,2,1}`, `rayon`, `rayon haut`, `petit rayon`, `hauteur`, `cotes` |
| Place | `centre={(x,y,z)}`, `base=…`, `coin=…`, `axe=x`, `tourne={(0,0,1):30}` |
| Noms | `sommets={A,B,C,D}` crée les points ; `etiquettes` les écrit |
| Section | `coupe={A,B,C}` ou `coupe={(a,b,c):d}` ; `style coupe={…}` ; `nom coupe=M` nomme `M1`, `M2`… ; `garde=dessous` ou `dessus` enlève un morceau |
| Patron | `patron=\u` : de 0 (fermé) à 1 (à plat) |
| Aspect | `fill=…`, `cachees=none` ou un style, `ombrage=non` |
| Surface | `z={expression de \x et \y}`, `domaine x={-2:2}`, `domaine y={-2:2}`, `maille={18}` |
| Révolution | `profil={rayon en fonction de \t}`, `domaine={0:3}`, `angle=270` |

Pour une sphère, `nom pied=H` donne le projeté du centre sur le plan, y compris
quand le plan est extérieur. `point coupe=M` désigne un point de la section.
L'angle `angle coupe` est mesuré en degrés dans le plan, à partir de la projection
normalisée de l'axe des x (des y si la normale est presque parallèle aux x).
La tangence donne un point unique, donc `M` et `H` coïncident. À l'extérieur,
`M` n'est pas défini. `style reseau` règle les traits visibles des parallèles et
méridiens. `cachees` règle les traits cachés du réseau. `style coupe` règle la
section. `cachees=non` masque les arcs cachés du réseau et de la section.

Un point `\coordinate (P) at (1,2,3)` sert aussi à définir un plan de coupe.

### Surfaces et courbes

Une surface nommée (`nom=S`) porte des points, des courbes et des plans. Le cœur Rust calcule son contour, ce qu’elle cache,
sa courbure et ses géodésiques. Les coordonnées sont `\u,\v` pour une nappe, `\x,\y` pour une surface, longitude et latitude
pour une sphère.

| Commande | Dessin |
|---|---|
| `\solide[x={…},y={…},z={…},domaine u={0:360},domaine v={-1:1},nom=S]{nappe}` | nappe paramétrée |
| `couleur=courbure`, `couleur=hauteur` ou `couleur={expression}`, avec `teintes={blue,orange}` | une couleur par sommet |
| `\courbenappe[red]{S}{\t,30}{0:360}` | courbe tracée sur la surface |
| `\geodesique[orange]{S}{0,30}{45}{5}` | départ, direction en degrés, longueur |
| `\lignesniveau[sol=-2]{S}{0.5,1}` | lignes de niveau, sur la surface ou posées à plat |
| `\pointnappe[courbure=\K]{S}{30,45}{M}` | point `M`, tangentes `M-u` et `M-v`, normale `M-n`, courbure de Gauss dans `\K` |
| `\plantangent[taille=1.2]{S}{30,45}` | plan tangent |
| `\transport[nombre=9]{S}{\t,40}{0:360}{90}` | vecteur transporté parallèlement |
| `\courbeespace[derriere=S]{cos(\t),sin(\t),\t/90}{0:720}` | courbe de l’espace, en tirets derrière `S` |
| `\frenet[cercle,courbure=\K]{cos(\t),sin(\t),\t/200}{120}` | tangente, normale, binormale, cercle osculateur |
| `\axesespace[derriere=S]{3,3,2}` | les trois axes, en tirets derrière `S` |

Le GPU colore la nappe pendant un mouvement ; l’image arrêtée est en SVG. Sans le cœur Rust, la surface se dessine à facettes.

### Groupes finis

Le groupe s’écrit par son nom : `Z12`, `D4`, `S4`, `A4`, `Q8`, `V4`, ou un produit `Z2xZ4`.

| Commande | Dessin |
|---|---|
| `\sousgroupes[distingues,conjugues,etiquettes=type]{D4}` | tous les sous-groupes, reliés par inclusion ; `classes` n’en garde qu’un par famille conjuguée |
| `\hasse[indices,marque={Q,L}]{Q/$\mathbb{Q}$,L/$L$}{Q-L/2}` | treillis écrit à la main, le plus petit en bas |
| `\tablegroupe[quotient=centre,avance=\a]{D4}` | table ; `\a` range les classes, puis les fond en un quotient |
| `\cayley[classes=centre,contracte=\a]{D4}` | graphe de Cayley ; `\a` replie chaque classe en un point |

Un sous-groupe se désigne par son rang, par `centre`, par `derive` ou par ses générateurs (`r^2;s`). `renverse` retourne un treillis.

## Schémas

`\repere[complexe]{-1:5}{-1:4}` (repère gradué ; options `x=`, `y=`, `pas=`, `sans grille`, `sans valeurs`, `fine` pour une ligne pâle à mi-chemin ou `fine=5` pour quatre, `valeurs x={…}` et `valeurs y={…}` pour choisir les nombres écrits, `classique` pour le repère d'un manuel, `O=above left` pour déplacer le « O »), `\droitegraduee[nom=$x$]{-4:4}`, `\intervalle{]-2;3]}`, `\accolade{(A)}{(B)}{texte}`, `\cote{(A)}{(B)}{texte}`,
`\arbre{$A$:$0{,}3$ {…},…}` (nœuds `N-1`, `N-1-2` ; `avance=\u` le fait pousser étape par étape),
`\chaine{$x$/aller/retour,$3x$}`, `\venn[region=inter]{$A$}{$B$}`, `\cercletrigo[valeurs]{60}`,
`\champ{P,Q}{x0:x1:pas}{y0:y1:pas}` (`pente` pour y′ = f(x ; y)), `\pie{45/Maths,55/Autres}`,
`\moustache{min,Q1,Me,Q3,max}`, `\modeleaire{$a$,$b$}{$c$,$d$}`.

Arithmétique et algèbre (`src/algebre.js`), toutes animables avec `avance=\u` : `\tableloi[modulo=5,classes,marque=1]{0,1,2,3,4}{\x*\y}`,
`\horloge[pas=3]{7}` ou `[fois=2,depart=1]`, `\treillis{60}`, `\crible{50}`, `\pavage[largeur=8]{21}{6}`,
`\produitmatrices[case=1-2]{1,2;3,4}{5,6;7,8}`, `\application[depart=$E$,arrivee=$F$]{…}{…}{1/1,2/1}`.

Études (`src/etudes.js`), avec `avance=\u` aussi : `\escalier[termes=5]{sqrt(\x+2)}{0:3}{0.4}` (suite u(n+1) = f(u(n))),
`\rectangles[n=8,cote=milieu]{\x*\x/5+1}{0:4}` (aire approchée), `\racinesunite[module=2,argument=30]{5}` (solutions de zⁿ = a).

Scènes (`src/scenes.js`), dans l'esprit de Manim, JSXGraph, Desmos et D3 : `\implicite{F(\x ; \y)}{x0:x1}{y0:y1}` (courbe F = 0),
`\region{F}{…}{…}` (là où F > 0 ; `min` pour « et », `max` pour « ou »), `\lieu{\t}{0:360}{M}{constructions}` (trace d'un point),
`\secante{f}{a}{h}` et `\tangente{f}{a}`, `\courants[avance=\u]{P,Q}{…}{…}` (lignes de courant), `\barres[avance=\u,marque=2]{nom/valeur,…}`,
`\reseau[marque={A-B}]{A-B/3,B-C}` (graphe rangé par ressorts). Fonctions de calcul : `borne(x,a,b)`, `va(a,b,u)`, `adoucit(u)`,
`etale(u,i,n)` (n objets partent l'un après l'autre), `hasard(i,j)` (un tirage qui ne change jamais).

Physique (`src/mouvement.js`, `src/physique.js`) : `\mouvement[chocs={cond : x=…}]{\t}{0:8}{x=1,v=0}{x'=\v,v'=-4*\x}` résout
l'équation (Runge-Kutta d'ordre 4, une fois ; relue ensuite à tout instant), `\trajectoire[releve=.2,estompe]{\x,\y}` trace le chemin,
`\ressort{A}{B}`, `\support{A}{B}`, `\forces{M}{(x,y)/nom,…}`, `\circuit[courant=\q]{gauche;haut;droite;bas}`,
`\lignesdechamp[potentiels={…}]{q/(x,y),…}{…}{…}`, `\ondes[lambda,rayon,vitesse]{(x,y),…}{…}{…}`, `\refraction[n1,n2]{angle}`,
`\lentille{f}{objet}{taille}`, `\gaz{L}{H}{\t}`, `\noyaux[lambda]{n}{\t}`.

Comprendre pas à pas (`src/pedagogie.js`), un raisonnement par commande :

| Commande | Montre |
|---|---|
| `\balance[penche=\t]{$2x+3$}{$11$}` | une équation ; `penche` de −1 à 1 |
| `\bande[pris=2,total={$60$ DH},valeur={$24$ DH}]{5}`, `\bande{$x$/3,$12$/2}` | une fraction, un partage |
| `\sauts[nom=u]{0}{3}{4}`, `\sauts{0}{5,-2}` | additions répétées sur la droite graduée |
| `\pente[dx=1,noms={$1$,$a$}]{(0,1)}{2}` | le coefficient directeur |
| `\trianglerectangle[noms={A,B,C},angle=$\alpha$,marque=cos,mots]{4}{3}` | cosinus, sinus, tangente |
| `\projete[nom=H,mesure]{A}{B}{C}` | le projeté orthogonal de C sur (AB) |
| `\chasles[noms={A,B,C}]{(0,0),(2,1),(3,0)}` | une somme de vecteurs |
| `\lecture[noms={$x$,$f(x)$}]{\x*\x/2}{\a}` | l'image d'un nombre |
| `\antecedents[nom=$k$,solution=<,noms={$x_1$,$x_2$}]{\x*\x-1}{-2:2}{1}` | f(x) = k, f(x) ≤ k |
| `\tableausignes[produit=$P(x)$]{$-2$,$1$}{$x+2$/-0+\|+, $x-1$/-\|-0+}` | la règle des signes ; `d` pour une valeur interdite |
| `\dichotomie[etapes=4,bas=-.7,ecart=.3]{\x*\x-2}{1:2}` | l'encadrement d'une solution |
| `\dichotomie[largeur=5,bas=4,ecart=1,etapes=3]{\x*\x-2}{1:2}` | chaque intervalle est agrandi avec ses bornes et le milieu testé |

Toutes sauf `\balance` avancent avec `avance=\u` : une unité par geste.

Solides et schémas ne sont pas des commandes LaTeX : l'export les remplace par les tracés TikZ équivalents
(sauf dans une boucle, où un commentaire le signale).

## Piloter une figure

| | |
|---|---|
| `regle({ a: 2, M: [1, 3] })` | fixe variables et points |
| `anime({ a: 5 }, 700)` | y va en douceur, renvoie une promesse |
| `anime('u=1, v=1 ~cascade \| k=2 ~rebond 0.8s')` | plusieurs temps à la suite |
| `suspend()`, `reprend()`, `arrete()` | arrête le mouvement à l'instant près, le reprend, l'abandonne |
| `joue()`, `pause()`, `avance(0.05)`, `recommence()` | temps |
| `remplace(code)` | change le code, garde curseurs et points de même nom |
| `touche('p', 3)`, `posee('A', 2)`, `ecris('K', '5/3')`, `tape('5', 'K')` | fait le geste à la place de l'élève |
| `verifie()` | juge la réponse : `{ juste, essais, missions: [{ texte, ok }] }` |
| `fige(true)` | bloque les manipulations, pour corriger un exercice |
| `peint((ctx, { X, Y, V }) => …)` | dessin libre sur une toile |
| `latex({ document: true })` | fichier LaTeX dans l'état actuel |
| `sur('change', f)` | aussi `mission`, `verdict`, `fin`, `erreur`, `rendu` ; renvoie la fonction qui désabonne |
| `variables`, `points`, `temps` | état actuel |
| `lisibilite()` | `{ traits, etiquettes, coupees, superposees, barrees }` toutes étapes comprises, ou `null` sans le cœur Rust |

Une erreur de code s'affiche avec sa ligne (`erreur.ligne`) et la dernière figure correcte reste en place.

## TikZ pris en charge

- **Chemins** : `\draw \fill \filldraw \path \clip \shade`, droites, `-|`, `|-`, courbes de Bézier, `to[bend…, out, in]`, `rectangle circle ellipse arc grid plot`, `cycle`, coins arrondis.
- **Coordonnées** : polaires, `svg`, relatives, `calc` (barycentres, projections), intersections de chemins (`name intersections`, tangentes comprises, `sort by`), ancres, 3D avec `3d view`.
- **Nœuds** : ancres, formes usuelles, `positioning`, arbres (`child`), matrices avec délimiteurs, `pic` d'angles et d'angles droits, vos propres `pics`, étiquettes `"…"`, automates (`state`), chaînes (`on chain`, `join`), bulles, cases découpées, ombres, cartes mentales, loupe (`spy`).
- **Styles** : `\tikzset`, styles à paramètre, flèches `arrows.meta`, tirets, motifs, dégradés, opacité, décorations (`brace snake coil zigzag markings`, `text along path`), systèmes de Lindenmayer.
- **Programmation** : `\foreach` (avec `remember`, `evaluate`, `count` ; aussi après `--` ; suites de lettres et `2^1,2^...,2^5`), `\def`, `\newcommand`, `\pgfmathsetmacro`, `\pgfmathparse`, `\ifnum`, `\ifodd`, `\ifthenelse`, `\whiledo`, `\loop`, compteurs, longueurs, tableaux `\a[\i]`, fonctions déclarées.
- **Document entier** : du préambule, seules les définitions comptent (`\definecolor`, `\newcommand`, `\tikzset`, `\tikzmath`, `\pgfkeys`…). Plusieurs `tikzpicture` se rangent en lignes selon la largeur. Une parenthèse finale oubliée est tolérée.
- **pgfplots** : `axis`, axes logarithmiques, `polaraxis`, `groupplot` ; `\addplot` par expression, paramétrée, par coordonnées ou par `table` écrite dans le code ; `fill between`, barres (groupées, empilées, horizontales, histogrammes), barres d'erreur, légendes ; `\addplot3` : `surf`, `mesh`, courbes, `contour gnuplot`, `contour filled`, `quiver`.
- **Diagrammes** (`src/commutatif.js`) : `tikzcd` version 2 (`crossing over`, étiquettes nommées, flèches entre flèches, `from`/`to`, `curve`, `\rar \dar…`, collages de quiver), `\xymatrix` de xy-pic (flèches coupées `\ar'[d][dd]`, `|\hole`, `@{…}`, courbes, boucles), `\graph` (`subgraph K_n, C_n, P_n…`).
- **tkz-fct**, **tikz-3dplot** : `\tkzInit \tkzGrid \tkzAxeXY \tkzFct \tkzDrawTangentLine \tkzDrawArea`, `\tdplotsetmaincoords`.
- **tkz-tab** : `\tkzTabInit \tkzTabLine \tkzTabVar \tkzTabIma \tkzTabVal \tkzTabTan \tkzTabSlope`.

Guide illustré, exemples à copier : [doc/guides/Atelier.md](../../doc/guides/Atelier.md).

Une option inconnue est ignorée et signalée dans `figure.scene.ignores` ; le studio l'affiche.

Une courbe `plot` ou `\addplot` reçoit des points en plus là où elle tourne et se coupe à ses asymptotes et à ses sauts
(`src/echantillons.js`). `samples` reste la grille de départ ; sous 20 points, la ligne brisée est gardée telle quelle.
Une courbe qui oscille trop vite pour sa grille en reçoit une plus fine, jusqu'à seize fois.

### Fractales

`\fractale[options]{genre}` demande le motif au cœur Rust (`src/fractales.js`, `figure_engine/src/fractales.rs`).

| Genre | Rendu | Options propres |
|---|---|---|
| `mandelbrot`, `julia` | image dans `dans={x0:x1,y0:y1}` | `centre={(x,y)}`, `largeur`, `iterations`, `fond` ; `c={(x,y)}` pour Julia |
| `pascal` | image : multiples de `n`, puis les autres | `lignes`, `n` |
| `automate` | image : règle de Wolfram | `lignes`, `regle` |
| `chaos` | image : un point par saut | `points`, `sommets`, `rapport`, `sans repeter`, `depart`, `graine`, `epaisseur` |
| `fougere` | image | `points`, `courbure` |
| `koch`, `flocon`, `sierpinski`, `tapis` | tracé | `ordre` |
| `arbre` | tracé, une couleur par niveau | `ordre`, `a={(x,y)}`, `b={(x,y)}`, `desordre`, `epaisseur` |
| `cote`, `cases` | tracé : une île, ou les cases qu'elle traverse | `ordre`, `desordre`, `graine`, `regle` (compas), `n` |
| `relief` | tracé plein, de (0,0) à (1,0), jusqu'à y = −1 | `ordre`, `desordre`, `graine` |

- `teintes={blue,violet,orange}` donne les couleurs d'une image. `ordre=2.5` montre le motif à mi-chemin entre deux ordres.
- Une image se peint **derrière** les traits : un `\fill` posé avant elle la cache. `\clip` la découpe.
- `pinceau=M,rayon=.2`, avec `%! trace M`, ne découvre l'image que là où le point `M` est passé.
- Pendant un geste, l'image du plan complexe est calculée en plus gros grain ; elle s'affine dès qu'elle ne change plus.
- L'export LaTeX garde un cadre et un commentaire à la place d'une image, et le chemin complet d'un tracé.

### Écrire un nombre

| Commande | Exemple |
|---|---|
| `\num[precision=0,1000 sep={\,}]{25118}` | 25 118 |
| `\vaut[precision=2]{\x}` | « = 0,5 » si la valeur est exacte, « ≈ 0,33 » sinon |
| `\cplx[vaut]{\x}{\y}` | 3 − i, 2i, −4 |
| `\enpi[petit]{\t}` | un angle en degrés écrit en radians : 3π/4 |

## Limites

- De `circuitikz`, les dipôles, les sources, les amplificateurs et les portes logiques courants seulement : ni `muxdemux`, ni bascules à broches. Pas de bibliothèque `turtle` ni de données lues dans un fichier. De TeX, le moteur lit les macros, `\csname`, les registres, les tests et les boucles ; `\expandafter` est accepté, mais l'ordre de développement n'est pas celui de TeX.
- Deux surfaces `\addplot3` qui se croisent se dessinent l'une après l'autre, dans l'ordre du code.
- Les faces et arêtes cachées sont traitées solide par solide : deux solides qui se croisent, ou un trait qui en traverse un, se dessinent dans l'ordre du code.
- `coupe` et `garde` demandent un solide convexe ; la sphère accepte `coupe` seulement.
- L'export LaTeX n'a pas été recompilé avec une installation TeX pour les commandes de géométrie, d'espace, de schémas et de repères en 3D.
- `\x^2` vaut 9 quand `\x` vaut −3 ; LaTeX donnerait −9. L'export ajoute les parenthèses, mais écrivez de préférence `(\x)^2`.
- Le hasard et les graduations automatiques peuvent différer de ceux de LaTeX.
- Avec peu de points, `ln` ou `1/x` s'arrêtent au dernier point calculé, avant le bord du cadre : rapprocher le début, `domain=.02:5`.
  Un pic ou un pôle très étroit entre deux points peut être manqué : monter `samples`.
- `(-8)^(1/3)` n'a pas de valeur, comme dans le programme ; `cbrt(-8)` vaut −2.
- Les textes passent par KaTeX. Dans Mathix, `assets/js/express/maths.js` fait d'abord réécrire par le moteur Rust ce que KaTeX ignore (`\systeme`, `\qty`, `\ce`…) ; hors de Mathix, une commande que KaTeX ne connaît pas ne s'affichera pas.

## Modifier la bibliothèque

Un fichier, un sujet. La pièce centrale est `src/interprete.js`, qui réunit : `etat.js` (variables, mémoire), `textes.js` (étiquettes),
`styles.js` (options), `points.js` (coordonnées), `chemin.js` (un chemin), `intersections.js` (où deux chemins se rencontrent), `trace.js` (son tracé), `finition.js` (pointes, bouts de trait, accolades), `ordre.js` (ordre de peinture), `noeuds.js` et `geometrie.js`.
`coeur.js` est la porte du cœur Rust. Les schémas sont dans `schemas.js`, `algebre.js`, `etudes.js`, `scenes.js` et `pedagogie.js` ; ce qu'ils partagent, dans `outils-schemas.js`.

1. Modifiez `src/` ou la galerie `exemples.js`.
2. Montez `version` dans `src/index.js` et `TIKZ_V` dans `engines/rust/mathix_frontend/src/views/express.rs` : le navigateur garde l'ancienne version tant que le numéro ne change pas.
3. `npm run build:rust`, `npm run build`, puis `npm test` et `npm run test:rust` (les essais du moteur sont dans `essais/`, ceux du cœur dans la caisse Rust).
