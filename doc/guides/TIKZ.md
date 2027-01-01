# Le langage TikZ de Mathix

Toutes les écritures que le moteur comprend, avec leur effet. Le moteur lit du TikZ ordinaire et le dessine dans le navigateur, sans LaTeX.
Ce qui se compile dans un cours se colle ici presque toujours tel quel.

Pour apprendre à construire une figure, commencez par [Atelier.md](Atelier.md). Cette page sert ensuite à retrouver un mot.

- [Lire cette page](#lire-cette-page)
- [Écrire une figure](#écrire-une-figure)
- [Où s’écrit une option](#où-sécrit-une-option)
- [Corriger une erreur](#corriger-une-erreur)
- [Ce que le moteur ne lit pas](#ce-que-le-moteur-ne-lit-pas)
- [Référence](#référence)

## Lire cette page

Chaque ligne de la référence est essayée par un test (`tests/reference_tikz.test.mjs`) : elle se lit sans erreur.
Une option est aussi comparée au même dessin sans elle : elle doit le changer.
Un nombre ou une couleur d’un exemple se remplace par le vôtre. Le signe `…` remplace un argument montré juste avant.

## Écrire une figure

```tikz
\coordinate (A) at (0,0);
\coordinate (B) at (4,0);
\coordinate (C) at (1.4,2.6);
\draw[blue,thick,fill=blue!10] (A) -- (B) -- (C) -- cycle;
\draw[dashed] (C) -- ($(A)!(C)!(B)$) coordinate (H);
\node[below] at (H) {$H$};
```

- Une instruction commence par une commande et finit par un point-virgule.
- Les options se mettent entre crochets, séparées par des virgules.
- Un point s’écrit `(x,y)` en centimètres, `(60:2)` en polaire, ou par son nom.
- Un mot ou une formule se pose avec `node {…}`.
- `\begin{tikzpicture}` est facultatif. Un document LaTeX entier se colle aussi.

Une figure à réglages ajoute des lignes `%!`. LaTeX les prend pour des commentaires.

```tikz
%! curseur a = 1 [0:3:0.1] {$a$}
%! vue -1:4 -1:4
\draw[->] (-.5,0) -- (3.5,0);
\draw[blue,thick] (0,0) -- (\a,\a);
\fill[red] (\a,\a) circle (2pt);
```

## Où s’écrit une option

| Endroit | Portée |
|---|---|
| `\draw[red] …` | cette instruction |
| `\begin{scope}[red] … \end{scope}` | un groupe |
| `\begin{tikzpicture}[red]` ou `\tikzset{every path/.style={red}}` | toute la figure |
| `\tikzset{aide/.style={red,dashed}}` puis `\draw[aide]` | un style à réutiliser |
| `node[red] {…}` | ce nœud |
| `\begin{axis}[xmin=0]` | ce repère de pgfplots |
| `\addplot[red]` | cette courbe |

L’option la plus proche du tracé l’emporte.

## Corriger une erreur

| Ce que dit l’Atelier | Que faire |
|---|---|
| une erreur avec un numéro de ligne | corriger cette ligne ; le moteur propose le mot connu le plus proche |
| « ignoré : … » | le mot n’est pas connu, ou pas à cet endroit : le chercher dans la référence |
| « point inconnu » | définir le point plus haut, par `\coordinate` ou un nœud nommé |
| une formule s’affiche en code | sa commande n’est pas connue des formules |

Une accolade oubliée ou un point-virgule manquant déplace souvent l’erreur à la ligne suivante.

## Ce que le moteur ne lit pas

- la bibliothèque `turtle` ;
- les données lues dans un fichier : les écrire dans le code, par `coordinates {…}` ou `table {…}` ;
- les paquets LaTeX qui ne dessinent pas ;
- une partie du TeX interne : le détail est dans [le README du moteur](../../engines/tikz/README.md).

## Référence

<!-- reference:debut (npm run reference:tikz, ne pas modifier à la main) -->
1149 écritures, rangées en 35 parties.

[Commandes de tracé](#commandes-de-tracé) · [Mots d’un chemin](#mots-dun-chemin) · [Coordonnées](#coordonnées) · [Traits](#traits) · [Flèches](#flèches) · [Couleurs, opacité, fonds](#couleurs-opacité-fonds) · [Placer, tourner, agrandir](#placer-tourner-agrandir) · [Nœuds](#nœuds) · [Formes de nœuds](#formes-de-nœuds) · [Ombres](#ombres) · [Arbres, chaînes, cartes, automates](#arbres-chaînes-cartes-automates) · [Courbes, grilles, arcs](#courbes-grilles-arcs) · [Décorations](#décorations) · [Intersections et dessins nommés](#intersections-et-dessins-nommés) · [Styles et définitions](#styles-et-définitions) · [Boucles, conditions, calculs](#boucles-conditions-calculs) · [Fonctions de calcul](#fonctions-de-calcul) · [Repères de pgfplots](#repères-de-pgfplots) · [Courbes de pgfplots](#courbes-de-pgfplots) · [Espace](#espace) · [Vue de tikz-3dplot](#vue-de-tikz-3dplot) · [Circuits](#circuits) · [Animer un objet](#animer-un-objet) · [Schémas de calcul et d’algèbre](#schémas-de-calcul-et-dalgèbre) · [Schémas d’analyse et de géométrie](#schémas-danalyse-et-de-géométrie) · [Schémas de statistique et de hasard](#schémas-de-statistique-et-de-hasard) · [Schémas de physique](#schémas-de-physique) · [Géométrie plane : construire](#géométrie-plane--construire) · [Géométrie plane : mesurer, tracer, coder](#géométrie-plane--mesurer-tracer-coder) · [Courbes de tkz-fct](#courbes-de-tkz-fct) · [Tableaux de signes et de variations](#tableaux-de-signes-et-de-variations) · [Diagrammes de flèches](#diagrammes-de-flèches) · [Commandes de base de PGF](#commandes-de-base-de-pgf) · [Lignes interactives](#lignes-interactives) · [Document LaTeX](#document-latex)

### Commandes de tracé

Une instruction commence par une commande et finit par un point-virgule.

| Écriture | Effet |
|---|---|
| `\draw (0,0) -- (2,1);` | trace le trait |
| `\fill[blue!20] (0,0) rectangle (2,1);` | remplit sans bord |
| `\filldraw[fill=blue!20,draw=blue] (0,0) circle (1);` | remplit et trace |
| `\path (0,0) -- (2,1) node {$A$};` | parcourt un chemin sans le tracer |
| `\clip (0,0) circle (1);` | ne garde que l’intérieur pour la suite |
| `\shade[left color=blue,right color=white] (0,0) rectangle (3,1);`<br>`\shadedraw[ball color=red] (0,0) circle (1);` | remplit d’un dégradé, avec ou sans bord |
| `\pattern[pattern=north east lines] (0,0) rectangle (2,1);` | hachure |
| `\node[draw] (A) at (1,1) {$x^2$};` | pose un texte, et le nomme |
| `\coordinate (M) at (1,2);` | nomme un point |
| `\pic at (0,0) {nom};` | pose un dessin défini par `nom/.pic` |
| `\matrix[matrix of math nodes] (m) {a & b \\ c & d \\};` | range des nœuds en tableau : `m-1-2` est la case de la ligne 1, colonne 2 |
| `\graph { a -> b -> {c, d} };` | écrit un graphe |
| `\spy[size=2cm] on (1,1) in node at (4,1);` | agrandit une zone |
| `\useasboundingbox (0,0) rectangle (4,3);` | fixe le cadre de la figure |
| `\tikz \draw (0,0) -- (1,1);`<br>`\scoped[red] \draw (0,0) -- (1,1);` | une figure, ou des options, pour une seule instruction |

### Mots d’un chemin

Ils se suivent dans une même instruction.

| Écriture | Effet |
|---|---|
| `(A) -- (B)`<br>`(A) -\| (B)`<br>`(A) \|- (B)` | segment ; horizontal puis vertical ; vertical puis horizontal |
| `(0,0) -- (2,0) -- (1,2) -- cycle` | ferme le contour |
| `(0,0) .. controls (1,2) and (2,2) .. (3,0)` | courbe de Bézier |
| `(A) to (B)`<br>`(A) to[bend left=30] (B)`<br>`(A) to[out=90,in=180] (B)` | lien droit, courbé, ou d’angles donnés |
| `(A) edge[->] (B)` | lien avec ses propres options |
| `(0,0) rectangle (2,1)`<br>`(0,0) circle (1)`<br>`(0,0) circle[radius=1]`<br>`(0,0) ellipse (2 and 1)` | formes |
| `(1,0) arc (0:120:1)`<br>`(1,0) arc[start angle=0,end angle=120,radius=1]`<br>`(2,0) arc (0:90:2 and 1)` | arc : angle de départ, d’arrivée, rayon |
| `(0,0) grid (3,2)`<br>`(0,0) grid[step=.5] (3,2)` | quadrillage |
| `(0,0) parabola (2,2)`<br>`(0,0) parabola bend (1,2) (2,0)` | arc de parabole |
| `(0,0) sin (1,1) cos (2,0)` | quarts de sinusoïde |
| `plot[domain=0:3] (\x,{\x^2/4})`<br>`plot coordinates {(0,0) (1,1) (2,0)}` | courbe d’une expression, ou par des points |
| `plot[domain=0:360,samples=80] ({cos(\x)},{sin(2*\x)})` | courbe paramétrée |
| `(A) -- (B) node[midway,above] {$5$}`<br>`(A) -- node[above] {$5$} (B)` | texte sur le trait |
| `(0,0) coordinate (M) -- (1,1)` | nomme le point atteint |
| `(0,0) pic {nom}` | pose un dessin à l’endroit atteint |
| `(0,0) foreach \i in {1,2,3} { -- (\i,{mod(\i,2)}) }` | répète un morceau de chemin |
| `let \p1=(B) in (0,0) -- (\x1,0)`<br>`let \p1=($(B)-(A)$), \n1={veclen(\x1,\y1)} in (A) circle (\n1)` | calcule avant de tracer |
| `decorate[decoration=zigzag] {(0,0) -- (3,0)}` | décore une partie du chemin |
| `svg {M 0 0 L 30 20 L 60 0}` | chemin SVG, en points |
| `[rounded corners] (0,0) -- (1,1) [sharp corners] -- (2,0)` | change une option en route |
| `node {racine} child {node {a}} child {node {b}}` | arbre |

### Coordonnées

Un point s’écrit partout de la même façon.

| Écriture | Effet |
|---|---|
| `(2,1)`<br>`(20mm,1cm)` | abscisse et ordonnée, en centimètres ou avec une unité |
| `(30:2)`<br>`(30:2 and 1)` | angle et distance ; sur une ellipse |
| `(1,1,2)` | point de l’espace |
| `(N.north)`<br>`(N.30)`<br>`(N)` | bord d’un nœud : ancre, angle ; ou son centre |
| `(A -\| B)`<br>`(A \|- B)` | hauteur de A, abscisse de B ; l’inverse |
| `($(A)+(1,1)$)`<br>`($2*(B)-(A)$)` | calcul sur des points |
| `($(A)!.5!(B)$)`<br>`($(A)!1cm!(B)$)`<br>`($(A)!.5!90:(B)$)` | entre A et B : une fraction, une longueur, avec un angle |
| `($(A)!(C)!(B)$)` | projeté de C sur (AB) |
| `(intersection of A--B and C--N)`<br>`(barycentric cs:A=1,B=2,C=1)` | intersection de deux droites ; barycentre |
| `+(1,0)`<br>`++(1,0)` | depuis le point précédent ; `++` avance le point courant |

### Traits

| Écriture | Effet |
|---|---|
| `ultra thin`<br>`very thin`<br>`thick`<br>`very thick`<br>`ultra thick` | épaisseur, de 0,1 à 1,6 pt ; `thin` est celle de départ, et `semithick` s’en distingue sur une grande figure |
| `line width=2pt` | épaisseur exacte |
| `dashed`<br>`densely dashed`<br>`loosely dashed`<br>`dotted`<br>`densely dotted`<br>`loosely dotted` | tirets et pointillés |
| `dashdotted`<br>`densely dashdotted`<br>`loosely dashdotted`<br>`dash dot`<br>`dashdotdotted`<br>`densely dashdotdotted`<br>`loosely dashdotdotted`<br>`dash dot dot` | tirets et points |
| `dash pattern=on 4pt off 2pt` | vos propres tirets |
| `solid` | trait plein |
| `line cap=round`<br>`line cap=rect`<br>`cap=round` | bout du trait |
| `line join=round`<br>`line join=bevel` | angle du trait |
| `miter limit=1` | longueur permise à un angle aigu |
| `rounded corners`<br>`rounded corners=8pt` | coins arrondis |
| `sharp corners` | coins vifs, après `rounded corners` |
| `double`<br>`double=yellow,double distance=3pt` | double trait, sa couleur, son écart |
| `shorten >=5pt`<br>`shorten <=5pt` | raccourcit un bout |
| `even odd rule`<br>`nonzero rule` | comment deux contours se creusent |

### Flèches

La pointe se place avant ou après le tiret.

| Écriture | Effet |
|---|---|
| `->`<br>`<-`<br>`<->`<br>`>->`<br>`->>`<br>`\|->`<br>`\|-\|` | pointe ouverte de TikZ, butée |
| `-Stealth`<br>`-Latex`<br>`-Triangle`<br>`-{To[]}`<br>`-{Circle[open]}`<br>`-{Bar[]}`<br>`-{Hooks[]}`<br>`-Implies`<br>`-stealth`<br>`-latex` | pointes nommées |
| `-{Stealth[length=8pt,width=6pt]}`<br>`-{Triangle[open]}`<br>`-{Latex[reversed]}`<br>`-{Stealth[scale=1.5]}`<br>`-{Stealth[red]}` | taille, creuse, retournée, colorée |
| `>=Stealth,->`<br>`>=latex,->`<br>`arrows={-Stealth}` | la pointe que prend `>` ; flèche en une option |

### Couleurs, opacité, fonds

| Écriture | Effet |
|---|---|
| `red`<br>`color=red`<br>`draw=red`<br>`blue!40`<br>`blue!40!white`<br>`red!50!blue`<br>`{rgb,255:red,20;green,90;blue,160}` | couleur, mélange (40 % de bleu), couleur exacte |
| `fill=yellow!30`<br>`fill=none,draw=blue`<br>`fill` | fond |
| `text=red` | couleur du texte |
| `opacity=.4`<br>`draw opacity=.3`<br>`fill=blue,fill opacity=.3` | opacité du tout, du trait, du fond |
| `text opacity=.3` | opacité du texte |
| `transparent`<br>`nearly transparent`<br>`semitransparent`<br>`nearly opaque` | opacités toutes faites ; `opaque` rend la couleur pleine |
| `opaque` | annule une transparence |
| `pattern=north east lines`<br>`pattern=north west lines`<br>`pattern=crosshatch`<br>`pattern=dots`<br>`pattern=grid`<br>`pattern=horizontal lines`<br>`pattern=vertical lines` | hachures |
| `pattern=dots,pattern color=red` | couleur des hachures |
| `left color=blue,right color=white`<br>`top color=blue,bottom color=white`<br>`top color=blue,middle color=red,bottom color=white`<br>`inner color=white,outer color=blue` | dégradés |
| `ball color=red` | boule éclairée |
| `left color=blue,right color=white,shading angle=45` | direction du dégradé |
| `shading=ball` | genre du dégradé : `axis`, `radial`, `ball` |
| `fill=blue,path fading=east`<br>`fill=blue,path fading=north,fading angle=30`<br>`fill=blue,path fading=south,fit fading=false` | fondu vers le transparent |
| `scope fading=east` | le même, pour tout un groupe |
| `fading transform={rotate=30}` | tourne le fondu |

### Placer, tourner, agrandir

| Écriture | Effet |
|---|---|
| `shift={(1,1)}`<br>`xshift=1cm`<br>`yshift=5mm` | décale |
| `scale=.5`<br>`xscale=2`<br>`yscale=-1` | agrandit, retourne |
| `rotate=30`<br>`rotate around={30:(1,1)}` | tourne, autour de l’origine ou d’un point |
| `xslant=.3`<br>`yslant=.3`<br>`cm={1,.5,0,1,(0,0)}` | penche ; matrice complète |
| `reset cm` | oublie les transformations du groupe |
| `x=5mm`<br>`y=5mm`<br>`x={(1,.3)}` | vecteurs unités |
| `z={(-.3,-.3)}` | vecteur unité de la profondeur |
| `transform shape` | le texte suit l’agrandissement |
| `transform canvas={rotate=20}` | transforme l’image finie |
| `use as bounding box` | ce tracé fixe le cadre |
| `on background layer` | passe derrière |

### Nœuds

Un nœud est un texte avec un contour.

| Écriture | Effet |
|---|---|
| `inner sep=8pt`<br>`inner xsep=12pt`<br>`inner ysep=12pt` | marge intérieure |
| `outer sep=6pt` | marge extérieure, pour les flèches |
| `minimum size=2cm`<br>`minimum width=3cm`<br>`minimum height=2cm` | taille minimale |
| `text width=1cm,align=center` | largeur du texte, qui passe à la ligne |
| `align=right`<br>`align=center` | alignement de plusieurs lignes |
| `font=\Large`<br>`node font=\small`<br>`font=\bfseries` | police : taille, gras, italique |
| `anchor=west`<br>`anchor=north east` | le point du nœud posé à l’endroit demandé |
| `centered` | recentre, après un placement |
| `rotate=30`<br>`sloped` | tourne le texte ; suit la pente du trait |
| `fit=(A) (B)` | entoure d’autres nœuds |
| `name=M`<br>`alias=N` | nom du nœud, second nom |
| `at={(1,1)}`<br>`node contents={Oui}` | place et texte écrits en option |
| `execute at begin node=$`<br>`execute at end node=$` | ajoute un texte au début, à la fin |
| `nodes in empty cells` | cases vides d’une matrice nommée, traitées comme les autres |
| `every edge/.style={red,->}`<br>`every edge/.append style={bend left}` | style de tous les liens `edge` |
| `every node/.style={draw}` | style de tous les nœuds |
| `nodes={draw,circle}` | style des nœuds du groupe |
| `above`<br>`below`<br>`left`<br>`right`<br>`above left`<br>`above right`<br>`below left`<br>`below right`<br>`above=5mm` | place par rapport au point, avec un écart |
| `right=of A`<br>`below=1cm of A`<br>`above right=1cm and 2cm of A` | place par rapport à un nœud |
| `right of=A`<br>`left of=A`<br>`above of=A`<br>`below of=A`<br>`above left of=A`<br>`above right of=A`<br>`below left of=A`<br>`below right of=A` | ancienne écriture du même placement |
| `node distance=2cm`<br>`on grid` | écart entre nœuds ; mesuré de centre à centre |
| `pos=.3`<br>`near start`<br>`near end`<br>`very near start`<br>`very near end`<br>`at start`<br>`at end` | place le long d’un trait ; `midway`, au milieu, est la règle de départ |
| `auto`<br>`swap` | à côté du trait, puis de l’autre côté |
| `label=above:$x$`<br>`label={[red]30:$x$}`<br>`pin=above right:$x$` | étiquette ajoutée, avec ou sans trait de rappel |
| `"$f$"`<br>`"$f$"'` | étiquette d’une flèche, d’un côté ou de l’autre |
| `left delimiter=(`<br>`right delimiter=)` | parenthèses autour |
| `remember picture`<br>`overlay`<br>`baseline` | acceptées, sans effet à l’écran |

### Formes de nœuds

| Écriture | Effet |
|---|---|
| `circle`<br>`ellipse`<br>`diamond`<br>`diamond,aspect=2`<br>`rounded rectangle`<br>`trapezium`<br>`isosceles triangle`<br>`cylinder`<br>`cloud`<br>`cross out`<br>`shape=circle` | formes usuelles ; `rectangle` est celle de départ |
| `regular polygon,regular polygon sides=6`<br>`star,star points=6` | polygone régulier, étoile |
| `star,star point ratio=3`<br>`star,star point height=1cm` | longueur des branches |
| `trapezium,trapezium left angle=50`<br>`trapezium,trapezium right angle=50`<br>`trapezium,trapezium stretches=true,minimum width=3cm` | trapèze : ses angles ; il s’étire au lieu de grandir |
| `isosceles triangle,isosceles triangle apex angle=40`<br>`isosceles triangle,shape border rotate=90` | angle du sommet, orientation |
| `signal`<br>`signal,signal to=west`<br>`signal,signal from=west,signal to=east`<br>`signal,signal pointer angle=120` | panneau : sa pointe, son creux, son angle |
| `cloud,cloud puffs=14`<br>`cloud,cloud puff arc=150` | nombre et rondeur des bosses |
| `cylinder,cylinder uses custom fill,cylinder body fill=blue!20,cylinder end fill=blue!40` | couleurs du cylindre |
| `circle split` | disque en deux parties |
| `rectangle split,rectangle split parts=2` | cases empilées |
| `rectangle split horizontal`<br>`rectangle split draw splits=false`<br>`rectangle split part align={left}`<br>`rectangle split part fill={red!20,blue!20}` | cases côte à côte, sans filets, alignées, colorées |
| `rectangle callout,callout absolute pointer={(2,2)}`<br>`ellipse callout,callout relative pointer={(1,1)}`<br>`cloud callout,callout relative pointer={(1,1)}` | bulle de dialogue et sa pointe |
| `rectangle callout,callout relative pointer={(1,1)},callout pointer width=8mm`<br>`ellipse callout,callout relative pointer={(1,1)},callout pointer arc=40`<br>`cloud callout,callout relative pointer={(1.5,1.5)},callout pointer segments=3` | largeur et forme de la pointe |
| `circle through={(1,1)}` | cercle centré ici, qui passe par un point |

### Ombres

| Écriture | Effet |
|---|---|
| `drop shadow`<br>`blur shadow`<br>`circular drop shadow`<br>`circular glow={fill=yellow}` | ombre portée, floue, ronde ; halo |
| `copy shadow`<br>`double copy shadow`<br>`general shadow={fill=gray,shadow xshift=3pt}` | copies de l’objet, décalées ; ombre à régler vous-même |
| `drop shadow={shadow xshift=3mm}`<br>`drop shadow={shadow yshift=-3mm}`<br>`drop shadow={shadow scale=1.2}`<br>`drop shadow={opacity=.9}` | décalage, taille, force |
| `blur shadow={shadow opacity=80}`<br>`blur shadow={shadow blur radius=4mm}`<br>`blur shadow={shadow blur steps=8}` | réglages d’une ombre floue |

### Arbres, chaînes, cartes, automates

| Écriture | Effet |
|---|---|
| `level distance=2cm`<br>`sibling distance=2cm` | écarts d’un arbre |
| `grow=right`<br>`grow cyclic,sibling angle=60`<br>`clockwise from=30,sibling angle=40`<br>`counterclockwise from=30,sibling angle=40` | sens de pousse |
| `level 1/.style={sibling distance=3cm}` | réglage d’un seul niveau |
| `growth parent anchor=south`<br>`parent anchor=south`<br>`child anchor=north` | points d’attache |
| `edge from parent/.style={draw,->}` | style des branches |
| `start chain`<br>`on chain`<br>`join` | nœuds à la suite, reliés |
| `mindmap`<br>`concept`<br>`concept color=blue!40` | carte mentale |
| `initial`<br>`accepting`<br>`initial,initial text=départ`<br>`initial,initial where=above`<br>`initial,initial distance=1cm`<br>`initial above`<br>`initial below`<br>`initial left`<br>`initial right` | états d’un automate |
| `loop above`<br>`loop below`<br>`loop left`<br>`loop right`<br>`loop` | boucle |
| `bend left`<br>`bend right=40`<br>`out=60,in=120`<br>`out=20,in=160,relative`<br>`bend left,looseness=2`<br>`out=90,in=90,distance=2cm` | courbure d’un lien |
| `to path={-- (	ikztotarget)}` | votre propre lien |
| `insert path={circle (3pt)}` | glisse un morceau de chemin |

### Courbes, grilles, arcs

| Écriture | Effet |
|---|---|
| `domain=-2:2`<br>`domain=-2:2,samples=60`<br>`samples at={-2,-1,0,1,2}` | intervalle, nombre de points, points choisis |
| `variable=\t` | nom de la variable |
| `smooth`<br>`smooth cycle`<br>`sharp cycle`<br>`smooth,tension=1.5` | points reliés en douceur, ou en boucle ; `sharp plot`, des segments, est la règle de départ |
| `const plot`<br>`ycomb`<br>`xcomb`<br>`ybar`<br>`xbar`<br>`ybar,bar width=5pt`<br>`ybar,bar shift=5pt` | escalier, bâtons, barres |
| `only marks,mark=*`<br>`mark=x`<br>`mark=o,mark size=4pt`<br>`mark=*,mark options={red}` | marques |
| `step=.5`<br>`xstep=.5`<br>`ystep=.5` | pas d’un quadrillage |
| `radius=1`<br>`x radius=2,y radius=1` | rayons |
| `start angle=0,end angle=90,radius=1`<br>`start angle=0,delta angle=120,radius=1` | arc |

### Décorations

Elles remplacent le trait par un motif. `decorate` les met en marche.

| Écriture | Effet |
|---|---|
| `zigzag`<br>`snake`<br>`coil`<br>`bumps`<br>`saw`<br>`random steps`<br>`border`<br>`ticks` | trait en motif |
| `brace`<br>`brace,amplitude=8pt`<br>`brace,mirror,raise=5pt` | accolade, sa hauteur, son côté |
| `snake,amplitude=3pt,segment length=8pt`<br>`coil,aspect=.6` | taille du motif |
| `markings,mark=at position .5 with {\arrow{>}}`<br>`markings,mark=between positions 0 and 1 step .25 with {\fill circle (2pt);}` | une marque, ou plusieurs, sur le trait |
| `text along path,text={le long du trait}` | texte qui suit le trait |
| `show path construction` | traite chaque morceau du chemin |
| `snake=zigzag`<br>`segment amplitude=3pt`<br>`segment length=8pt`<br>`segment aspect=.5`<br>`line before snake=5mm`<br>`line after snake=5mm` | ancienne écriture |
| `postaction={draw=red,dashed}`<br>`preaction={draw=yellow,line width=6pt}` | retrace par-dessus, par-dessous |
| `l-system={koch, axiom=F, order=2}`<br>`lindenmayer system={koch, axiom=F, order=2}` | système de Lindenmayer |

### Intersections et dessins nommés

| Écriture | Effet |
|---|---|
| `name path=c`<br>`name intersections={of=c and d}` | nomme un chemin ; les points communs s’appellent `intersection-1`, `intersection-2` |
| `name path global=c`<br>`name intersections={of=c and d,by={P,Q},sort by=d,total=\n}` | visible hors du groupe ; noms choisis, rangés, comptés |
| `pic[draw] {angle=B--A--C}`<br>`pic[draw] {right angle=B--A--C}` | angle, angle droit |
| `angle radius=8mm`<br>`pic text={$\alpha$}`<br>`"$\alpha$",angle eccentricity=1.5`<br>`"$\alpha$",pic text options={red}` | taille de l’angle ; son texte, écrit de deux façons ; sa place et son style |
| `pic actions`<br>`\tikzpictext` | dans votre dessin : les options et le texte donnés à l’appel |
| `spy using outlines={circle,magnification=3}`<br>`spy using overlays={size=12mm}`<br>`spy scope={magnification=2}` | loupe |

### Styles et définitions

| Écriture | Effet |
|---|---|
| `\tikzset{gros/.style={very thick,red}}`<br>`\tikzstyle{gros}=[very thick,red]` | donne un nom à des options |
| `nom/.style 2 args={draw=#1,fill=#2}`<br>`nom/.default=red`<br>`nom/.append style={thick}` | style à paramètres, valeur par défaut, ajout |
| `nom/.pic={\draw (0,0) circle (.3);}`<br>`nom/.code={…}` | dessin réutilisable ; code joué par une option |
| `\begin{scope}[red,thick] … \end{scope}` | options communes à un groupe |
| `\definecolor{ciel}{RGB}{90,160,230}`<br>`\definecolor{ciel}{HTML}{5AA0E6}`<br>`\definecolor{ciel}{rgb}{.3,.6,.9}`<br>`\colorlet{ciel}{blue!40}` | couleur nommée |
| `\def\r{2}`<br>`\newcommand{\r}{2}`<br>`\renewcommand{\r}{2}`<br>`\providecommand{\r}{2}` | macro sans argument |
| `\newcommand{\rond}[2]{\draw (#1) circle (#2);}`<br>`\NewDocumentCommand{\rond}{mm}{\draw (#1) circle (#2);}`<br>`\def\rond#1#2{\draw (#1) circle (#2);}` | macro à arguments |
| `\let\a=\b`<br>`\edef\a{\b}`<br>`\gdef\a{2}`<br>`\xdef\a{2}` | copie, valeur figée, valeur visible partout |
| `\pgfkeys{/mes/rayon/.initial=2}`<br>`\pgfkeysvalueof{/mes/rayon}`<br>`\pgfkeyssetvalue{/mes/rayon}{2}` | range et relit une valeur |
| `\DeclareMathOperator{\pgcd}{pgcd}` | nom de fonction dans les formules |
| `\tikzfading[name=fondu,left color=transparent!0,right color=transparent!100]`<br>`\pgfdeclarefading{…}` | fondu à vous |
| `\pgfdeclareverticalshading{nom}{3cm}{…}`<br>`\pgfdeclarehorizontalshading{nom}{3cm}{…}`<br>`\pgfdeclareradialshading{nom}{…}{…}` | dégradé à vous |

### Boucles, conditions, calculs

| Écriture | Effet |
|---|---|
| `\foreach \i in {1,2,3} {…}`<br>`\foreach \i in {0,.5,...,3}`<br>`\foreach \x/\y in {0/1,2/3}`<br>`\foreach \i [count=\k] in {a,b}` | répète ; suite, couples, compteur |
| `[evaluate=\i as \j using \i*2]`<br>`[remember=\i as \avant (initially 0)]` | valeur calculée ou gardée à chaque tour |
| `\pgfmathsetmacro{\a}{2*3}`<br>`\pgfmathtruncatemacro{\a}{7/2}`<br>`\pgfmathparse{2*3}` | range un résultat ; un entier ; dans `\pgfmathresult` |
| `\pgfmathsetlengthmacro{\l}{2cm}`<br>`\pgfmathsetlength{\l}{2cm}`<br>`\newlength{\l}`<br>`\newdimen\l`<br>`\setlength{\l}{2cm}`<br>`\addtolength{\l}{5mm}` | longueurs |
| `\newcounter{n}`<br>`\setcounter{n}{2}`<br>`\stepcounter{n}`<br>`\addtocounter{n}{3}`<br>`\refstepcounter{n}` | compteurs |
| `\tikzmath{\a=2; \b=\a^2;}`<br>`\tikzmath{for \i in {1,2}{…};}`<br>`\tikzmath{function f(\x){return \x^2;};}` | petit programme |
| `\pgfmathdeclarefunction{f}{1}{\pgfmathparse{#1^2}}`<br>`declare function={f(\x)=\x^2;}`<br>`declare constant={k=2;}` | fonction, constante |
| `\ifnum\a>1 … \else … \fi`<br>`\ifodd\a … \fi`<br>`\ifx\a\b … \fi`<br>`\ifdim\l>1cm … \fi` | conditions de TeX |
| `\ifthenelse{\a>1}{…}{…}`<br>`\whiledo{\a<3}{…}`<br>`\isodd{\a}`<br>`\equal{a}{b}` | paquet `ifthen` |
| `\newcount\a`<br>`\a=3`<br>`\advance\a by 2`<br>`\multiply\a by 2`<br>`\divide\a by 3`<br>`\the\a`<br>`\newdimen\l`<br>`\l=2cm` | registres de TeX : un entier, une longueur |
| `\loop … \ifnum\a<3 … \repeat` | boucle et compteur de TeX |
| `\newif\ifplein`<br>`\pleintrue`<br>`\newbool{b}`<br>`\setbool{b}{true}`<br>`\booltrue{b}`<br>`\ifbool{b}{…}{…}`<br>`\newtoggle{b}`<br>`\toggletrue{b}`<br>`\iftoggle{b}{…}{…}` | interrupteurs |
| `\ifnumcomp{\a}{<}{3}{…}{…}`<br>`\ifnumless{\a}{3}{…}{…}`<br>`\ifdimcomp{1cm}{<}{2cm}{…}{…}`<br>`\ifstrequal{a}{b}{…}{…}` | paquet `etoolbox` |
| `\readlist\L{3,5,8}`<br>`\foreachitem\x\in\L{…}` | paquet `listofitems` : `\L[1]` est le premier élément, `\Llen` leur nombre |
| `\pgfmathsetseed{7}` | fixe le hasard |
| `\pgfmathprintnumber[precision=1]{3.14159}`<br>`\pgfmathroundto{2.345}`<br>`\pgfmathroundtozerofill{2.5}` | écrit, arrondit un nombre |

### Fonctions de calcul

Les angles sont en degrés. `\x^2` vaut le carré de `\x`, signe compris.

| Écriture | Effet |
|---|---|
| `sin(30)`<br>`cos(60)`<br>`tan(45)`<br>`sec(60)`<br>`cosec(30)`<br>`cot(45)` | trigonométrie, en degrés |
| `sinr(1)`<br>`cosr(1)`<br>`tanr(1)`<br>`sind(30)`<br>`cosd(60)`<br>`tand(45)` | la même, en radians, ou toujours en degrés |
| `asin(1)`<br>`acos(0)`<br>`atan(1)`<br>`atan2(1,1)`<br>`deg(pi)`<br>`rad(180)` | angles, conversions |
| `sinh(1)`<br>`cosh(1)`<br>`tanh(1)`<br>`exp(1)`<br>`ln(2)`<br>`log10(100)`<br>`log2(8)` | exponentielles et logarithmes |
| `sqrt(2)`<br>`cbrt(-8)`<br>`pow(2,3)`<br>`2^3`<br>`abs(-2)`<br>`sign(-2)`<br>`factorial(4)` | racines, puissances, valeur absolue |
| `round(2.5)`<br>`floor(2.7)`<br>`ceil(2.1)`<br>`int(2.7)`<br>`frac(2.7)` | arrondis |
| `mod(7,3)`<br>`Mod(-1,3)`<br>`div(7,2)`<br>`gcd(12,18)`<br>`isprime(7)`<br>`isodd(3)`<br>`iseven(4)` | division euclidienne, diviseurs |
| `min(1,2,3)`<br>`max(1,2,3)`<br>`veclen(3,4)`<br>`hypot(3,4)` | plus petit, plus grand, longueur d’un vecteur |
| `2>1 ? 5 : 6`<br>`ifthenelse(2>1,5,6)`<br>`and(1,0)`<br>`or(1,0)`<br>`not(1)`<br>`equal(1,2)`<br>`greater(2,1)`<br>`less(1,2)`<br>`notequal(1,2)`<br>`notgreater(1,2)`<br>`notless(1,2)` | choix et comparaisons |
| `add(1,2)`<br>`subtract(3,1)`<br>`multiply(2,3)`<br>`divide(6,3)`<br>`neg(2)`<br>`scalar(2)`<br>`real(3)` | opérations écrites en mots |
| `hex(255)`<br>`Hex(255)`<br>`oct(8)`<br>`bin(5)` | autres bases |
| `rnd`<br>`rand`<br>`random(1,6)` | hasard entre 0 et 1, entre −1 et 1, entier |
| `width("abc")` | largeur d’un texte |
| `hasard(1,2)`<br>`borne(5,0,1)`<br>`va(0,10,.5)`<br>`adoucit(.5)`<br>`etale(.5,1,3)` | propres à Mathix : tirage qui ne change jamais, valeur bornée, passage de 0 à 10, départ en douceur, départs l’un après l’autre |

### Repères de pgfplots

Les options se placent dans `\begin{axis}[…]`.

| Écriture | Effet |
|---|---|
| `\begin{axis} … \end{axis}` | repère ordinaire |
| `\begin{semilogxaxis}`<br>`\begin{semilogyaxis}`<br>`\begin{loglogaxis}` | échelles logarithmiques |
| `\begin{polaraxis}` | coordonnées polaires |
| `\begin{groupplot}[group style={group size=2 by 1}]`<br>`\nextgroupplot` | plusieurs repères |
| `xmin=-3`<br>`xmax=3`<br>`ymin=-1`<br>`ymax=5`<br>`enlargelimits=false`<br>`enlarge x limits=.2`<br>`enlarge y limits=.2` | bornes |
| `width=5cm`<br>`height=4cm`<br>`scale=.6`<br>`width=5cm,scale only axis`<br>`axis equal`<br>`axis equal image`<br>`x=5mm`<br>`y=5mm` | taille |
| `xlabel=$x$`<br>`ylabel=$y$`<br>`title={Parabole}` | titres |
| `axis lines=middle`<br>`axis lines=left`<br>`hide axis`<br>`hide x axis`<br>`hide y axis`<br>`axis line style={red}` | axes |
| `xtick={-1,0,1}`<br>`ytick=\empty`<br>`xtick={-1,1},xticklabels={$a$,$b$}`<br>`ticks=none`<br>`minor tick num=1`<br>`tick align=outside` | graduations |
| `grid=major`<br>`grid=both,minor tick num=1`<br>`xmajorgrids`<br>`ymajorgrids`<br>`grid=major,grid style={dashed}` | quadrillage |
| `x dir=reverse`<br>`y dir=reverse` | sens d’un axe |
| `xmode=log`<br>`ymode=log` | axe logarithmique |
| `symbolic x coords={lun,mar}`<br>`xtick=data`<br>`nodes near coords`<br>`ybar`<br>`bar width=6pt` | noms en abscisse, barres, valeurs écrites |
| `xbar`<br>`xbar stacked`<br>`ybar stacked`<br>`ybar interval` | barres couchées, empilées, histogramme |
| `legend pos=north west`<br>`legend style={draw=none}`<br>`legend entries={un,deux}` | légende |
| `view={60}{30}`<br>`colormap name=viridis`<br>`zmin=-4`<br>`zmax=12` | vue et couleurs d’une surface |

### Courbes de pgfplots

| Écriture | Effet |
|---|---|
| `\addplot {x^2};`<br>`\addplot[domain=0:3,samples=50,red] {sqrt(x)};`<br>`\addplot+[mark=none] {x};` | expression |
| `\addplot ({cos(x)},{sin(x)});` | courbe paramétrée |
| `\addplot coordinates {(0,1) (1,3) (2,2)};`<br>`\addplot table {…};` | points, tableau écrit sur place |
| `\addlegendentry{$f$}`<br>`\legend{$f$,$g$}` | légende |
| `\addplot[only marks,mark=*] coordinates {…};`<br>`\addplot[only marks] coordinates {(0,1) (1,2)};` | nuage |
| `\addplot[fill=blue!20] fill between[of=a and b];` | aire entre deux courbes |
| `\addplot[fill=blue!20] {x^2} \closedcycle;` | aire sous une courbe |
| `error bars/.cd,y dir=both,y explicit`<br>`error bars/.cd,y dir=both,y fixed=.4`<br>`error bars/.cd,x dir=plus,x fixed=.2`<br>`error bars/.cd,y dir=both,y fixed relative=.2,error bar style={red}` | barres d’erreur : lues dans les données, fixes, relatives |
| `\addplot3[surf] {x^2+y^2};`<br>`\addplot3[mesh] {x*y};`<br>`\addplot3[contour gnuplot] {x^2+y^2};`<br>`\addplot3[contour filled] {x^2+y^2};` | surface, maillage, lignes de niveau |
| `\addplot3[quiver={u={1},v={x},scale arrows=.2}] {0};` | champ de vecteurs |
| `\addplot3 ({cos(x)},{sin(x)},{x/90});` | courbe de l’espace |
| `\pgfplotsset{every axis/.append style={grid=major}}` | réglage de tous les repères |
| `\pgfplotsinvokeforeach{1,2}{\addplot {#1*x};}`<br>`\pgfplotsforeachungrouped \i in {1,2} {\addplot {\i*x};}` | plusieurs courbes d’un coup |
| `\draw (axis cs:0,1) -- (axis cs:1,2);`<br>`\node at (rel axis cs:.5,.9) {$A$};` | dessine dans le repère |

### Espace

Un groupe reçoit la vue ; les points s’y écrivent `(x,y,z)`.

| Écriture | Effet |
|---|---|
| `3d view={30}{20}`<br>`isometric view`<br>`3d view` | tour et hauteur de la vue, en degrés |
| `rotate around x=30`<br>`rotate around y=30`<br>`rotate around z=30` | tourne autour d’un axe |
| `canvas is xy plane at z=1`<br>`canvas is xz plane at y=1`<br>`canvas is yz plane at x=1` | dessine à plat dans un plan |
| `\solide{cube}`<br>`\solide[dims={3,2,1}]{pave}`<br>`\solide[cotes=6]{prisme}`<br>`\solide[cotes=4]{pyramide}`<br>`\solide{tronc}`<br>`\solide{tetraedre}`<br>`\solide{octaedre}`<br>`\solide{dodecaedre}`<br>`\solide{icosaedre}` | polyèdres, arêtes cachées en pointillés |
| `\solide{cylindre}`<br>`\solide{cone}`<br>`\solide[rayon=1.5]{sphere}`<br>`\solide{tore}`<br>`\solide{plan}` | solides ronds, plan |
| `\solide[arete=2,sommets={A,B,C,D,E,F,G,H},etiquettes]{cube}` | nomme les sommets et les écrit |
| `\solide[coupe={(0,0,1):0}]{cube}`<br>`\solide[coupe={(0,0,1):0},garde=dessous]{cube}`<br>`\solide[patron=.5]{cube}` | section par un plan, moitié gardée, patron |
| `\solide[z={\x*\y/2},domaine x={-1:1},domaine y={-1:1},nom=S]{surface}`<br>`\solide[profil={1+\t/3},domaine={0:3}]{revolution}` | surface, solide de révolution |
| `\solide[x={cos(\u)},y={sin(\u)},z={\v},domaine u={0:360},domaine v={-1:1}]{nappe}` | nappe paramétrée |
| `\courbeespace{cos(\t),sin(\t),\t/90}{0:360}`<br>`\axesespace{2,2,2}`<br>`\frenet{cos(\t),sin(\t),\t/200}{120}` | courbe, axes, repère de Frenet |
| `\courbenappe[red]{S}{\t,.2}{-.8:.8}`<br>`\geodesique[orange]{S}{0,0}{45}{1}`<br>`\lignesniveau[sol=-1]{S}{.1,.2}`<br>`\pointnappe{S}{.2,.2}{M}`<br>`\plantangent[taille=.6]{S}{.2,.2}`<br>`\transport[nombre=4]{S}{\t,0}{-.5:.5}{90}` | sur une surface nommée |

### Vue de tikz-3dplot

Écrivez `\tdplotsetmaincoords{70}{110}`, puis `tdplot_main_coords` en option.

| Écriture | Effet |
|---|---|
| `\tdplotsetmaincoords{70}{110}` | angles de la vue |
| `\tdplotsetcoord{P}{1}{60}{45}` | point sphérique : rayon, colatitude, longitude ; crée aussi `Pxy`, `Px`… |
| `\tdplotdrawarc[->]{(0,0,0)}{.5}{0}{45}{anchor=north}{$\phi$}` | arc avec son nom |
| `\tdplotsetrotatedcoords{30}{0}{0}`<br>`\tdplotsetrotatedcoordsorigin{(1,0,0)}`<br>`\tdplotresetrotatedcoordsorigin`<br>`tdplot_rotated_coords` | repère tourné, déplacé |
| `\tdplotgetpolarcoords{1}{1}{1}`<br>`\tdplotcrossprod(1,0,0)(0,1,0)`<br>`\tdplotsinandcos{\s}{\c}{30}` | calculs : `\tdplotrestheta`, `\tdplotresx`… |

### Circuits

Ceux de `circuitikz`.

| Écriture | Effet |
|---|---|
| `R`<br>`vR`<br>`pR`<br>`phR`<br>`thR`<br>`generic`<br>`vRe`<br>`pRe` | résistances : simple, variable, potentiomètre, photorésistance, thermistance ; puis les formes européennes |
| `C`<br>`cC`<br>`eC`<br>`vC`<br>`L`<br>`Le` | condensateurs et bobines |
| `battery`<br>`battery1`<br>`battery2`<br>`V`<br>`I`<br>`sV`<br>`cV`<br>`cI`<br>`Va`<br>`Ia`<br>`american voltage source`<br>`american current source` | générateurs ; `Va` et `Ia` à l’américaine |
| `D`<br>`D*`<br>`Dp`<br>`zD`<br>`led`<br>`pD` | diodes : simple, pleine, Zener, électroluminescente, photodiode |
| `lamp`<br>`lampe`<br>`ammeter`<br>`voltmeter`<br>`ohmmeter`<br>`rmeter`<br>`mesure`<br>`motor`<br>`moteur` | lampe, appareils de mesure, moteur |
| `nos`<br>`ncs`<br>`closing switch`<br>`opening switch`<br>`push button`<br>`fuse`<br>`crossing`<br>`ouvert`<br>`ferme`<br>`sefermant`<br>`souvrant`<br>`poussoir`<br>`pont` | interrupteurs, fusible, croisement ; puis les noms français |
| `short,*-*`<br>`open,v=$u$` | fil avec ses bornes ; rien, avec une tension |
| `R=$R$`<br>`R,l=$R$`<br>`R,l_=$R$`<br>`R,a=$R$`<br>`R,i=$i$`<br>`R,v=$u$`<br>`R,*-*`<br>`R,o-o` | nom, intensité, tension, bornes |
| `ground`<br>`rground`<br>`sground`<br>`cground`<br>`vcc`<br>`vee`<br>`circ`<br>`ocirc`<br>`antenna` | masses, alimentations, points, antenne |
| `op amp`<br>`npn`<br>`pnp`<br>`nmos`<br>`pmos`<br>`nigbt`<br>`pigbt`<br>`njfet`<br>`pjfet`<br>`spdt`<br>`transformer`<br>`transformer core`<br>`and port`<br>`or port`<br>`nand port`<br>`nor port`<br>`xor port`<br>`xnor port`<br>`not port`<br>`buffer port` | composants à plusieurs bornes, portes logiques |
| `\ctikzset{bipoles/length=1cm}` | réglages |

### Animer un objet

Chaque valeur va de 0 à 1 ; écrivez-y une variable, `trace=\u`.

| Écriture | Effet |
|---|---|
| `trace=.5`<br>`trace=.2:.6` | le trait avance ; une portion |
| `ecris=.5`<br>`pousse=.5`<br>`monte=.5`<br>`vient={(2,0):.5}` | apparitions : écrit, grandit, monte, arrive |
| `pulse=.5`<br>`flash=.5`<br>`secoue=.3`<br>`passe=.5` | attire l’œil un instant |
| `cerne=.5`<br>`souligne=.5` | entoure ou souligne un texte |
| `devient={(0,0) circle (1):.5}` | devient un autre tracé |
| `suit={(0,0) arc (0:180:1):.5}` | parcourt un chemin |
| `deforme={\x+\y,\y:.5}` | déforme le plan |
| `zoom={(1,1):2}` | agrandit autour d’un point |

### Schémas de calcul et d’algèbre

Ces commandes sont propres à Mathix ; l’export LaTeX les remplace par leurs tracés.

| Écriture | Effet |
|---|---|
| `\repere{-2:3}{-1:4}`<br>`\repere[fine]{-2:3}{-1:4}`<br>`\repere[classique]{-2:3}{-1:4}`<br>`\repere[complexe]{-2:3}{-1:4}`<br>`\repere[sans grille]{-2:3}{-1:4}` | repère gradué |
| `\droitegraduee[nom=$x$]{-4:4}`<br>`\intervalle[blue]{[-2;3[}` | droite graduée, intervalle |
| `\accolade{(0,0)}{(3,0)}{$n$ termes}`<br>`\cote{(0,0)}{(3,0)}{$6$ cm}` | accolade, longueur |
| `\cercletrigo[valeurs]{135}` | cercle trigonométrique |
| `\arbre{$A$:$1$ {$B$,$C$},$D$}` | arbre de probabilités |
| `\chaine{$x$/$f$/$g$,$y$/$h$,$z$}` | chaîne de fonctions, aller et retour |
| `\balance[penche=.3]{$2x+3$}{$11$}` | équation en équilibre |
| `\bande[pris=2,total={$60$ DH},valeur={$24$ DH}]{5}`<br>`\bande{$x$/3,$12$/2}` | fraction, partage |
| `\sauts[nom=u]{0}{3}{4}`<br>`\sauts{0}{5,-2}` | additions répétées |
| `\modeleaire{$a$,$b$}{$c$,$d$}` | produit vu comme une aire |
| `\tableloi[modulo=5]{0,1,2,3,4}{\x*\y}`<br>`\horloge[fois=2,depart=1]{7}`<br>`\treillis{60}`<br>`\crible{50}`<br>`\pavage[largeur=8]{21}{6}` | table d’une loi, congruences, diviseurs, nombres premiers, pgcd |
| `\produitmatrices[case=1-2]{1,2;3,4}{5,6;7,8}` | produit de matrices |
| `\application[depart=$E$,arrivee=$F$]{$a$,$b$}{$1$,$2$}{1/1,2/1}` | application entre deux ensembles |
| `\racinesunite[module=2,argument=30]{5}` | solutions de $z^n=a$ |
| `\venn[region=inter,univers]{A}{B}` | ensembles ; `region` : `inter`, `union`, `A`, `B`… |
| `\tableausignes[produit=$P$]{$-2$,$1$}{$x+2$/-0+\|+, $x-1$/-\|-0+}` | règle des signes |
| `\hasse{1/$1$,2/$2$,4/$4$}{1-2,2-4}`<br>`\sousgroupes{D4}`<br>`\tablegroupe{D4}`<br>`\cayley{D4}` | treillis, groupes finis |
| `\fractale[ordre=3]{koch}`<br>`\fractale[ordre=3]{sierpinski}`<br>`\fractale[lignes=16,n=2]{pascal}` | fractales |

### Schémas d’analyse et de géométrie

| Écriture | Effet |
|---|---|
| `\tangente{\x*\x/2}{1}`<br>`\secante{\x*\x/4}{1}{1.5}` | tangente, sécante |
| `\pente[dx=1]{(0,1)}{2}` | coefficient directeur |
| `\lecture[noms={$a$,$f(a)$}]{\x*\x/2}{1.5}`<br>`\antecedents[nom=$k$]{\x*\x-1}{-2:2}{1}` | image, antécédents |
| `\rectangles[n=8,cote=milieu]{\x*\x/5+1}{0:4}` | aire approchée |
| `\escalier[termes=5]{sqrt(\x+2)}{0:3}{0.4}`<br>`\dichotomie[etapes=4]{\x*\x-2}{1:2}` | suite récurrente, encadrement d’une solution |
| `\champ{\x-\y,\x+\y}{-2:2:.5}{-2:2:.5}`<br>`\courants{1,\x}{-2:2}{-2:2}` | champ de vecteurs, lignes de courant |
| `\implicite{\y-\x*\x}{-2:2}{0:3}`<br>`\region{min(\y-\x*\x,\x+1.5-\y)}{-2:2}{-.5:3}` | courbe $F=0$, région $F>0$ |
| `\lieu{\t}{0:360}{M}{\coordinate (M) at (\t:2);}` | lieu d’un point |
| `\trianglerectangle[noms={A,B,C},angle=$\alpha$,marque=cos]{4}{3}` | cosinus, sinus, tangente |
| `\projete[nom=H]{(1,1)}{(5,4)}{(1,4)}`<br>`\chasles[noms={A,B,C}]{(0,0),(2,1),(3,0)}` | projeté orthogonal, somme de vecteurs |

### Schémas de statistique et de hasard

| Écriture | Effet |
|---|---|
| `\barres{pile/12,face/18}`<br>`\pie{45/Maths,30/Physique,25/SVT}`<br>`\moustache{1,3,4,6,9}` | barres, secteurs, boîte à moustaches |
| `\reseau[marque={A-B}]{A-B/3,B-C/4,C-A/6}` | graphe pondéré |
| `\de[couleur=orange]{(0,0)}{6}`<br>`\piece[angle=180]{(0,0)}{1}`<br>`\boule[couleur=green,nom={$3$}]{(0,0)}`<br>`\urne[taille=3.4]{(0,0)}`<br>`\eleves[colonnes=6]{(0,0)}{11}` | dé, pièce, boule, urne, élèves |
| `\issues[mode=simultane,seuil=4]{boule}{6}{2}` | liste des issues |

### Schémas de physique

| Écriture | Effet |
|---|---|
| `\mouvement{\t}{0:8}{x=1,v=0}{x'=\v,v'=-4*\x}` | résout une équation du mouvement ; `\x` et `\v` la suivent |
| `\trajectoire[releve=.5]{\t,\x}` | chemin du mouvement |
| `\ressort[spires=9]{(0,0)}{(3,0)}`<br>`\support{(0,0)}{(4,0)}`<br>`\forces[echelle=.3]{(0,0)}{(0,-3)/$\vec P$,(3,0)/$\vec T$}` | ressort, sol, forces |
| `\circuit[courant=.5]{pile;;;lampe}` | circuit en rectangle : gauche ; haut ; droite ; bas |
| `\lignesdechamp[par=8]{1/(-1,0),-1/(1,0)}{-3:3}{-2:2}`<br>`\ondes[lambda=.5,rayon=2]{(0,0)}{-3:3}{-2:2}` | charges, ondes |
| `\refraction[n1=1,n2=1.33]{50}`<br>`\lentille[largeur=8]{1.5}{-3}{1}` | réfraction, lentille |
| `\gaz[n=20]{4}{3}{1.5}`<br>`\noyaux[lambda=.5]{100}{1}` | molécules d’un gaz, désintégrations |

### Géométrie plane : construire

Commandes de `tkz-euclide`. Une construction rend un point, que `\tkzGetPoint{M}` nomme.

| Écriture | Effet |
|---|---|
| `\tkzDefPoint(1,2){M}`<br>`\tkzDefPoints{0/0/A,4/0/B}`<br>`\tkzDefShiftPoint[A](1,1){M}` | points par leurs coordonnées |
| `\tkzDefMidPoint(A,B)`<br>`\tkzDefBarycentricPoint(A=1,B=2)`<br>`\tkzDefPointOnLine[pos=.3](A,B)`<br>`\tkzDefPointOnCircle[through=center A angle 30 point B]` | milieu, barycentre, point d’une droite, d’un cercle |
| `\tkzDefPointWith[linear,K=.5](A,B)`<br>`\tkzDefPointWith[orthogonal](A,B)`<br>`\tkzDefPointWith[colinear=at C](A,B)` | au bout d’un vecteur |
| `\tkzDefPointBy[translation=from A to B](C)`<br>`\tkzDefPointBy[rotation=center A angle 60](B)`<br>`\tkzDefPointBy[reflection=over A--B](C)`<br>`\tkzDefPointBy[symmetry=center A](C)`<br>`\tkzDefPointBy[homothety=center A ratio 2](C)`<br>`\tkzDefPointBy[projection=onto A--B](C)`<br>`\tkzDefPointBy[inversion=center A through B](C)` | image par une transformation |
| `\tkzDefPointsBy[translation=from A to B](C,D){C',D'}` | images de plusieurs points |
| `\tkzDefTriangleCenter[circum](A,B,C)`<br>`\tkzDefTriangleCenter[in](A,B,C)`<br>`\tkzDefTriangleCenter[ortho](A,B,C)`<br>`\tkzDefTriangleCenter[centroid](A,B,C)`<br>`\tkzDefTriangleCenter[euler](A,B,C)` | centres du triangle |
| `\tkzDefCircle[circum](A,B,C)`<br>`\tkzDefCircle[in](A,B,C)`<br>`\tkzDefCircle[diameter](A,B)` | cercle : son centre, puis un de ses points par `\tkzGetPoints{O}{I}` |
| `\tkzDefLine[mediator](A,B)`<br>`\tkzDefLine[perpendicular=through C](A,B)`<br>`\tkzDefLine[parallel=through C](A,B)`<br>`\tkzDefLine[bisector](A,B,C)`<br>`\tkzDefTangent[from=C](A,M)` | droites ; tangente à un cercle |
| `\tkzInterLL(A,B)(C,D)`<br>`\tkzInterLC(A,B)(A,C)`<br>`\tkzInterCC(A,C)(B,C)` | intersections ; deux points : `\tkzGetPoints{M}{N}`, `\tkzGetFirstPoint{M}`, `\tkzGetSecondPoint{N}` |
| `\tkzGetPoints{M}{N}`<br>`\tkzGetFirstPoint{M}`<br>`\tkzGetSecondPoint{N}` | nomme les points trouvés |
| `\tkzDefEquilateral(A,B)`<br>`\tkzDefTriangle[two angles=40 and 60](A,B)`<br>`\tkzDefSquare(A,B)`<br>`\tkzDefParallelogram(A,B,C)`<br>`\tkzDefRectangle(A,C)`<br>`\tkzDefRegPolygon[side,sides=7](A,B)` | figures usuelles ; le polygone crée `P1`, `P2`… |
| `\tkzDefSpcTriangle[medial](A,B,C){I,J,K}` | triangle des milieux ; aussi `orthic`, `intouch`, `excentral`, `tangential` |

### Géométrie plane : mesurer, tracer, coder

| Écriture | Effet |
|---|---|
| `\tkzCalcLength(A,B)`<br>`\tkzGetLength{d}`<br>`\tkzFindAngle(B,A,C)`<br>`\tkzFindSlopeAngle(A,C)`<br>`\tkzGetAngle{a}`<br>`\tkzGetPointCoord(C){c}` | longueur, angle, coordonnées `\cx` et `\cy` |
| `\tkzDrawPoint(A)`<br>`\tkzDrawPoints[size=5,color=red](A,B,C)` | points |
| `\tkzDrawSegment(A,B)`<br>`\tkzDrawSegments[dashed](A,B B,C)`<br>`\tkzDrawLine(A,B)`<br>`\tkzDrawLines[add=.1 and .3](A,B A,C)`<br>`\tkzDrawPolySeg(A,B,C)` | segments, droites prolongées, ligne brisée |
| `\tkzDrawPolygon(A,B,C)`<br>`\tkzDrawPolygons(A,B,C A,B,D)`<br>`\tkzFillPolygon[blue!20](A,B,C)`<br>`\tkzFillPolygons[blue!20](A,B,C)` | polygones |
| `\tkzDrawCircle(A,B)`<br>`\tkzDrawCircle[R](A,1)`<br>`\tkzDrawCircles(A,B B,C)`<br>`\tkzFillCircle[blue!20](A,C)`<br>`\tkzFillCircles[blue!20](A,C)`<br>`\tkzDrawSemiCircle(A,B)`<br>`\tkzDrawSemiCircles(A,B)`<br>`\tkzDrawEllipse(A,2,1,30)` | cercles, demi-cercles, ellipse |
| `\tkzDrawArc(A,B)(C)`<br>`\tkzDrawArc[R](A,1)(0,90)`<br>`\tkzDrawSector(A,B)(C)`<br>`\tkzFillSector[blue!20](A,B)(C)` | arcs, secteurs |
| `\tkzMarkAngle[size=.6](B,A,C)`<br>`\tkzMarkAngles[mark=\|](B,A,C)`<br>`\tkzFillAngle[blue!20](B,A,C)`<br>`\tkzFillAngles[blue!20](B,A,C)`<br>`\tkzMarkRightAngle(B,A,C)`<br>`\tkzMarkRightAngles(B,A,C)` | angles |
| `\tkzMarkSegment[mark=\|\|](A,B)`<br>`\tkzMarkSegments[mark=\|](A,B B,C)` | segments de même longueur ; `mark` : `\|`, `\|\|`, `\|\|\|`, `s\|`, `s\|\|`, `x`, `o`, `oo` |
| `\tkzLabelPoint[above](C){$C$}`<br>`\tkzLabelPoints[below](A,B)`<br>`\tkzAutoLabelPoints[center=D](A,B,C)`<br>`\tkzLabelSegment[above](A,B){$4$}`<br>`\tkzLabelSegments(A,B){$4$}`<br>`\tkzLabelLine[pos=1.2](A,B){$d$}`<br>`\tkzLabelAngle[pos=.8](B,A,C){$\alpha$}`<br>`\tkzLabelAngles[pos=.8](B,A,C){$\alpha$}`<br>`\tkzLabelCircle[above](A,B)(90){$\mathcal C$}` | noms et mesures |
| `\tkzSetUpPoint[size=6,color=red]`<br>`\tkzSetUpLine[line width=1.2pt,color=blue]`<br>`\tkzSetUpStyle[red,dashed]{aide}` | réglages de tous les points, de tous les traits ; style nommé |

### Courbes de tkz-fct

Le repère d’abord, la courbe ensuite.

| Écriture | Effet |
|---|---|
| `\tkzInit[xmin=-2,xmax=3,ymin=-1,ymax=4]`<br>`\tkzGrid`<br>`\tkzAxeXY`<br>`\tkzAxeX`<br>`\tkzAxeY`<br>`\tkzClip` | bornes, quadrillage, axes, cadre |
| `\tkzDrawX`<br>`\tkzDrawY`<br>`\tkzDrawXY`<br>`\tkzLabelX`<br>`\tkzLabelY`<br>`\tkzRep`<br>`\tkzHLine{2}`<br>`\tkzVLine{1}` | les mêmes, un à un ; droites |
| `\tkzFct[domain=-2:2]{x**2}` | courbe |
| `\tkzDefPointByFct(1) \tkzGetPoint{M} \tkzDrawPoint(M)`<br>`\tkzDrawTangentLine[kl=1,kr=1](1)`<br>`\tkzDrawArea[domain=0:1,color=blue!20]`<br>`\tkzArea[domain=0:1,color=blue!20]` | point, tangente, aire, après la courbe |
| `\tkzText(1,2){texte}` | texte dans le repère |

### Tableaux de signes et de variations

Commandes de `tkz-tab`, dans cet ordre.

| Écriture | Effet |
|---|---|
| `\tkzTabInit{$x$/1,$f'$/1,$f$/2}{$-\infty$,$0$,$+\infty$}`<br>`\tkzTabInit[lgt=2,espcl=3]{$x$/1,$f'$/1,$f$/2}{$0$,$1$}` | lignes et hauteurs, puis valeurs de $x$ |
| `\tkzTabLine{,-,z,+,}`<br>`\tkzTabLine{,-,d,+,}`<br>`\tkzTabLine{,h,,+,}` | signes : `z` un zéro, `d` une double barre, `h` une zone hachurée |
| `\tkzTabVar{+/$+\infty$,-/$0$,+/$+\infty$}`<br>`\tkzTabVar{-/$0$,+D-/$+\infty$/$-\infty$,+/$1$}`<br>`\tkzTabVar{-/$0$,R/,+/$1$}` | variations : `+` en haut, `-` en bas, `D` double barre, `R` rien |
| `\tkzTabVal{1}{3}{.5}{$\alpha$}{$0$}`<br>`\tkzTabIma{1}{3}{2}{$1$}`<br>`\tkzTabTan{1}{3}{2}{$1$}` | valeur intermédiaire, image, tangente horizontale |
| `\tkzTabSlope{1//$2$}` | demi-tangentes |

### Diagrammes de flèches

| Écriture | Effet |
|---|---|
| `\begin{tikzcd} A \arrow[r,"f"] \arrow[d] & B \arrow[d,"g"] \\ C \arrow[r] & D \end{tikzcd}` | diagramme commutatif : `r`, `l`, `u`, `d` donnent le sens |
| `hook`<br>`two heads`<br>`dashed`<br>`bend left`<br>`shift left`<br>`equal`<br>`"f"'`<br>`maps to` | style d’une flèche |
| `\rar{f}`<br>`\dar` | écriture courte |
| `\xymatrix{A \ar[r]^f \ar[d] & B \\ C}` | écriture de xy-pic |
| `\graph { a -> b -- c };`<br>`\graph { subgraph K_n [n=5,clockwise] };` | graphe |

### Commandes de base de PGF

| Écriture | Effet |
|---|---|
| `\pgfpathmoveto{\pgfpoint{0cm}{0cm}}`<br>`\pgfpathlineto{\pgfpoint{1cm}{1cm}}`<br>`\pgfpathcurveto{…}{…}{…}`<br>`\pgfpathclose`<br>`\pgfusepath{stroke}` | chemin pas à pas |
| `\pgfpathcircle{\pgfpoint{0cm}{0cm}}{1cm}`<br>`\pgfpathellipse{…}{…}{…}`<br>`\pgfpathrectangle{…}{…}`<br>`\pgfpathrectanglecorners{…}{…}`<br>`\pgfpatharc{0}{90}{1cm}` | formes |
| `\pgfsetlinewidth{2pt}`<br>`\pgfsetcolor{red}`<br>`\pgfsetstrokecolor{red}`<br>`\pgfsetfillcolor{blue}`<br>`\pgfusepathqstroke`<br>`\pgfusepathqfill` | réglages et tracé |
| `\pgfcoordinate{M}{\pgfpoint{1cm}{1cm}}`<br>`\pgfpointanchor{M}{center}`<br>`\pgfnode{rectangle}{center}{texte}{N}{\pgfusepath{stroke}}` | points et nœuds |
| `\pgfextractx{\l}{\pgfpoint{2cm}{1cm}}`<br>`\pgfextracty{\l}{\pgfpoint{2cm}{1cm}}`<br>`\pgfgetlastxy{\a}{\b}` | lit une coordonnée |
| `\pgfmathanglebetweenpoints{…}{…}`<br>`\pgfmathanglebetweenlines{…}{…}{…}{…}` | angle, dans `\pgfmathresult` |
| `\begin{pgfonlayer}{background} … \end{pgfonlayer}` | dessine sur un calque |
| `\begin{pgfinterruptboundingbox} … \end{pgfinterruptboundingbox}` | ne compte pas dans le cadre |

### Lignes interactives

LaTeX les prend pour des commentaires. Elles se placent avant le dessin.

| Écriture | Effet |
|---|---|
| `%! curseur a = 1 [0:5:0.1] {$a$}`<br>`%! curseur a = 0 [0:1:.01] {Tour} lecture 4` | curseur ; avec un bouton qui le parcourt en 4 secondes |
| `%! bascule v = 1 {Voir}`<br>`%! choix m = 1 {un, deux}`<br>`%! bouton {Relancer} : v=0` | case à cocher, boutons au choix, bouton |
| `%! point A = (1,2)`<br>`%! point A = (1,2) dans -3:3 -2:2 pas 0.5`<br>`%! point A = (2,0) sur cercle (0,0) 2 angles 12`<br>`%! point A = (1,0) sur segment (0,0) (3,2)`<br>`%! point A = (1,0) sur droite (0,0) (3,2)`<br>`%! point A = (1,0) sur axe x`<br>`%! point A = (1,.5) sur courbe {(\x)^2/2} dans -3:3`<br>`%! point A = (1,2) couleur orange` | point à tirer : `\Ax`, `\Ay` |
| `%! rotation az el`<br>`%! rotation az=118 el=22 autour (1,1,0)` | tourne la figure de l’espace en la glissant |
| `%! point M = (1,1) espace {3-\x+\y}`<br>`%! point M = (30,20) espace sphere (0,0,0) 2` | point de l’espace : `\Mz` en plus |
| `%! calcule d = sqrt(2)`<br>`%! exact A = integre(x^2, x, 0, 1)`<br>`%! affiche {$d=\d$} si \d>1` | valeur calculée, calcul exact, ligne sous la figure |
| `%! touche a = 0 {Voyant}`<br>`%! touche p = 0 fois 8 {Part}`<br>`%! touche m = 0 {carte A, carte B}` | objet à toucher |
| `%! case K = (0,0) 1.2x.9 {premier terme}`<br>`%! tuile A = (0,2) {$4x$} vaut 4` | case, et tuile à y poser |
| `%! prise A = (0,0) 2x1 {médianes}`<br>`%! cible K = (4,0) 2x1 {centre}` | objets à relier par un trait |
| `%! saisie K = (0,0) 3x.9 {aire} attend {5x+4}` | réponse écrite, jugée par le calcul exact |
| `%! mission {Atteindre 2} : abs(\a-2)<.05`<br>`%! verifie {Vérifier}`<br>`%! conseil {Essayez plus grand.} si \a<1` | objectif, bouton de correction, conseil |
| `%! montre (0,0) -- (3,0)`<br>`%! montre (1,1)` | une main montre le geste |
| `%! etat x=0, v=3`<br>`%! derive x=\v, v=-\x`<br>`%! conserve E = (\v)^2/2+(\x)^2/2`<br>`%! pas 0.004` | simulation : départ, équations, grandeur contrôlée, pas |
| `%! evenement \x<0 : v=-\v, x=0`<br>`%! chaque 0.1 : n=\n+1`<br>`%! trace (\t,\x) [blue]`<br>`%! fin \t>10` | événement, mise à jour régulière, trace, arrêt |
| `%! boucle 6.28`<br>`%! vitesse 2`<br>`%! depart`<br>`%! graine 7` | durée d’un tour, vitesse, départ sans attendre, hasard reproductible |
| `%! vue -5:5 -3:3`<br>`%! vue 0:10 0:100 cadre 3:2`<br>`%! camera (1,1) 2` | fenêtre fixe, à deux échelles ; caméra |
| `%! explore` | la vue s’agrandit et se déplace |
| `%! proportions latex`<br>`%! couleurs natives`<br>`%! couleurs theme`<br>`%! etiquettes fixes`<br>`%! tolerant` | proportions et couleurs de LaTeX, étiquettes immobiles, lecture tolérante |
| `%! type figure`<br>`%! description {Un segment.}` | type déclaré ; texte pour lecteur d’écran |

### Document LaTeX

Un document entier se colle tel quel : le moteur y prend les définitions et les figures.

| Écriture | Effet |
|---|---|
| `\begin{document} … \end{document}`<br>`\begin{tikzpicture}[…] … \end{tikzpicture}`<br>`\usetikzlibrary{calc}` | document, figure, bibliothèque |
| `\usetikzlibrary{classique}` | style de manuel : `courbe`, `seconde`, `mobile`, `report`, `appui`, `plage`, `vide` |
| `\num[precision=2]{3.14159}`<br>`\vaut[precision=2]{.5}`<br>`\cplx{3}{-1}`<br>`\enpi{135}` | écrit un nombre, sa valeur exacte ou approchée, un complexe, un angle en radians |

### Accepté sans effet

Le moteur lit ces mots et passe : un document LaTeX se colle sans qu’on les retire.

Options qui n’ont pas de sens à l’écran : `baseline`, `compat`, `overlay`, `remember picture`, `trim left`, `trim right`, `use Hobby shortcut`.

Options qui existent dans TikZ, mais le moteur ne les applique pas encore : `behind path`, `delimiter/.style`, `name prefix`, `text depth`, `text height`, `very on top`.

Commandes de mise en page : `\Huge`, `\LARGE`, `\Large`, `\arraystretch`, `\baselineskip`, `\begingroup`, `\bfseries`, `\bgroup`, `\bigskip`, `\boldmath`, `\break`, `\breakforeach`, `\caption`, `\centering`, `\clearpage`, `\color`, `\contourlength`, `\contournumber`, `\documentclass`, `\egroup`, `\endgroup`, `\endpgfinterruptpicture`, `\fboxrule`, `\fboxsep`, `\footnotesize`, `\geometry`, `\graphicspath`, `\hfill`, `\hsize`, `\hskip`, `\hspace`, `\huge`, `\hypersetup`, `\ignorespaces`, `\includegraphics`, `\indent`, `\input`, `\itshape`, `\kern`, `\label`, `\large`, `\leavevmode`, `\linebreak`, `\makeatletter`, `\makeatother`, `\maketitle`, `\mdseries`, `\medskip`, `\message`, `\newline`, `\newpage`, `\noindent`, `\nopagecolor`, `\normalfont`, `\normalsize`, `\null`, `\pagecolor`, `\pagestyle`, `\par`, `\parindent`, `\parskip`, `\pgfdeclarelayer`, `\pgfinterruptpicture`, `\pgfkeyssetvalue`, `\pgfmathsetseedglobal`, `\pgfplots@draw@axis`, `\pgfplotsset`, `\pgfresetboundingbox`, `\pgfsetlayers`, `\pgftransformreset`, `\phantom`, `\protect`, `\qquad`, `\quad`, `\raggedright`, `\relax`, `\rmfamily`, `\scriptsize`, `\selectfont`, `\setmainfont`, `\setsansfont`, `\setstretch`, `\sffamily`, `\sisetup`, `\small`, `\smallskip`, `\strut`, `\tabcolsep`, `\tdplotresetpolarplotrange`, `\thispagestyle`, `\tiny`, `\ttfamily`, `\typeout`, `\unskip`, `\upshape`, `\usegdlibrary`, `\usepackage`, `\usepgflibrary`, `\usepgfmodule`, `\usepgfplotslibrary`, `\usetikzlibrary`, `\usetkzobj`, `\usetkztool`, `\vsize`, `\vskip`, `\vspace`.
<!-- reference:fin -->
