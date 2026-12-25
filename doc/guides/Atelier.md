# Atelier : formules, figures TikZ et schémas

Ce guide montre comment écrire une formule, une figure ou un schéma dans Mathix. La
syntaxe est celle de LaTeX : ce qui se compile dans un cours LaTeX se colle ici presque
toujours tel quel.

- [1. Les formules](#1-les-formules)
- [2. Une première figure](#2-une-première-figure)
- [3. Rendre une figure vivante](#3-rendre-une-figure-vivante)
- [4. Courbes et repères](#4-courbes-et-repères)
- [5. Géométrie plane](#5-géométrie-plane)
- [6. Espace](#6-espace)
- [7. Schémas](#7-schémas)
- [8. Tableaux de variations](#8-tableaux-de-variations)
- [9. Programmer une figure](#9-programmer-une-figure)
- [10. Le style Mathix](#10-le-style-mathix)
- [11. Vérifier, exporter, dépanner](#11-vérifier-exporter-dépanner)

Tous les exemples `tikz` de ce guide sont dessinés par les tests du projet
(`tests/atelier_guide.test.mjs`) : ils fonctionnent tels quels.

## 1. Les formules

Entre `$…$` dans une phrase, entre `$$…$$` seules et centrées. Dans un fichier JSON, chaque
antislash se double : `\\frac{1}{2}`.

### Nombres, unités, chimie

| On écrit | Pour |
|---|---|
| `\num{12345,67}` | un nombre, chiffres groupés par trois |
| `\qty{9,8}{\metre\per\second\squared}`, `\SI{3}{km.h^{-1}}` | un nombre et son unité |
| `\unit{\kilo\gram}`, `\ang{30}`, `\euro`, `\permil` | une unité, un angle, €, ‰ |
| `\ce{2H2 + O2 -> 2H2O}` | une équation chimique |

### Ensembles, vecteurs, analyse

| On écrit | Pour |
|---|---|
| `\N \Z \Q \R \C`, `\NN \RR` | les ensembles de nombres |
| `\intervalleff{a}{b}`, `\intff{a}{b}` | `[a ; b]` ; `ff`, `of`, `fo`, `oo` pour fermé ou ouvert |
| `\vv{AB}`, `\wideparen{AB}`, `\norm{u}`, `\abs{x}` | vecteur, arc, norme, valeur absolue |
| `\abs*{\frac{a}{b}}`, `\norm*{…}`, `\set*{…}` | les mêmes, à la taille du contenu |
| `\dv{f}{x}`, `\pdv{f}{x}`, `\eval{F(x)}_{a}^{b}` | dérivée, dérivée partielle, barre d'évaluation |
| `\Cnk{n}{k}`, `\binom{n}{k}`, `\PGCD`, `\congru{a}{b}{n}` | combinaisons, arithmétique |
| `\indep`, `\mathbb{1}` | indépendance, indicatrice |

### Systèmes, cas, opérations posées

```latex
\systeme{x+y=5,2x-y=1}
```

```latex
\begin{cases} x+1 & \text{si } x\ge 0 \\ -x & \text{sinon} \end{cases}
```

```latex
\polylongdiv{x^3-2x+1}{x-1}
```

```latex
\opdiv{157}{12}
```

`\systeme` aligne les inconnues. `\polylongdiv` et `\opdiv` **calculent** la division et la
posent à la française.

### Tableaux

```latex
\begin{array}{|c|*{3}{c}|} \hline x & 0 & 1 & 2 \\ \hline f(x) & 1 & 3 & 9 \\ \hline \end{array}
```

`tabular`, `\toprule`, `\midrule`, `\bottomrule`, `\cline{2-3}` et `\multicolumn` sont compris.

### Vos propres commandes

```latex
\newcommand{\pt}[2]{\left(#1\,;\,#2\right)} M\pt{2}{3}
```

`\DeclareMathOperator{\rg}{rg}` fonctionne aussi. La commande vaut pour la formule où elle est
écrite.

> **Dans une étiquette de figure**, tout ce qui précède marche aussi : `\systeme`, `\qty`, `\ce`,
> `\polylongdiv`, `\intff`… Le moteur de formules (Rust) est chargé par la figure seulement quand
> elle en a besoin. Une seule différence : `\num` y écrit un nombre **calculé**, par exemple `\num{\a}`.

```tikz
%! description {Un système et une réaction chimique dans des étiquettes}
\node[draw,rounded corners,inner sep=8pt] (s) at (0,0) {$\systeme{x+y=5,2x-y=1}$};
\node[draw,rounded corners,inner sep=8pt] (c) at (5,0) {$\ce{2H2 + O2 -> 2H2O}$};
\draw[->,blue] (s) -- (c);
```

## 2. Une première figure

Dans le Studio, ouvrez la fiche, puis l'atelier TikZ de la figure : le code à gauche, l'aperçu
à droite, des modèles prêts et l'aide des commandes. Une figure de chapitre est un fichier
`public/data/<classe>/<chapitre>/figures/<nom>.tikz`, déclaré dans le `manifest.json`.

```tikz
%! description {Un triangle et sa hauteur}
\coordinate (A) at (0,0);
\coordinate (B) at (4,0);
\coordinate (C) at (1.4,2.6);
\coordinate (H) at ($(A)!(C)!(B)$);
\filldraw[fill=blue!10,draw=blue,thick] (A) -- (B) -- (C) -- cycle;
\draw[dashed] (C) -- (H);
\pic[draw=gray,angle radius=2.6mm] {right angle=C--H--B};
\node[left] at (A) {$A$};
\node[right] at (B) {$B$};
\node[above] at (C) {$C$};
\node[below] at (H) {$H$};
```

À retenir :

- `$(A)!.5!(B)$` est le milieu de `[AB]` ; `$(A)!(C)!(B)$` est le projeté de `C` sur `(AB)` ;
- `(60:2)` est un point en coordonnées polaires ;
- `node[above] {$f$}` écrit une formule au-dessus d'un point ou d'un trait.

## 3. Rendre une figure vivante

Les lignes `%!` commandent la figure. LaTeX les ignore : le code reste compilable.

```tikz
%! description {Un point tourne sur le cercle ; son projeté donne le cosinus}
%! vue -1.6:1.6 -1.35:1.35
%! curseur a = 40 [0:360:1] {$\theta$}
\draw[->,gray] (-1.5,0) -- (1.5,0);
\draw[->,gray] (0,-1.25) -- (0,1.25);
\draw (0,0) circle (1);
\coordinate (M) at (\a:1);
\coordinate (H) at ({cos(\a)},0);
\draw[blue,thick] (0,0) -- (M) node[above right] {$M$};
\draw[dashed,gray] (M) -- (H);
\draw[blue,very thick] (0,0) -- (H);
```

| Ligne | Effet |
|---|---|
| `%! curseur a = 1 [0:5:0.1] {$a$}` | un curseur ; la valeur s'écrit `\a` |
| `%! point M = (1,2) dans 0:4 0:3` | un point que l'on déplace ; `\Mx`, `\My` |
| `%! calcule d = sqrt((\Mx)^2+(\My)^2)` | une valeur calculée |
| `%! affiche {$d=\num{\d}$ \\ distance}` | une lecture sous la figure |
| `%! etat x=0, v=3` puis `%! derive x=\v, v=-\x` | un mouvement donné par une équation différentielle |
| `%! vue -5:5 -3:3` | un cadre fixe, à mettre dès que quelque chose bouge |

### Animer

Une valeur de 0 (absent) à 1 (en place) pilote chaque geste.

| Option | Effet |
|---|---|
| `trace=\u`, `ecris=\u`, `pousse=\u`, `monte=\u` | le trait avance, le texte s'écrit, l'objet grandit ou apparaît |
| `devient={…:\u}` | une forme ou une formule en devient une autre ; les termes communs d'une formule glissent à leur nouvelle place |
| `suit={…:\u}`, `deforme={…:\u}`, `zoom={(1,1):1+\u}` | suivre un chemin, déformer le plan, agrandir |
| `passe`, `flash`, `cerne`, `souligne` | attirer l'œil un instant |

Pour montrer un calcul, écrivez la nouvelle formule dans `devient` : dans
`\node[devient={$x=7-3$:\u}] {$x+3=7$};`, le $3$ passe de l'autre côté sous les yeux de l'élève. Les
accolades doubles `{{x+1}}` gardent un groupe d'un seul tenant.

### Raconter en étapes

Dans une fiche, l'animation se découpe en étapes. Chaque étape a sa phrase, puis les valeurs que la figure
rejoint en douceur ; le bilan dit ce qu'il faut retenir.

```tikz
%! vue -1.2:4 -1.2:4.6
%! description {Quand on avance de 1, la droite monte de 2}
% etape {Une droite passe par $(0\,;1){.}$} : u=0 | g=1 1.2s
% etape {On avance de $1{.}$} : u=1 1s
% etape {On monte de $2{.}$} : u=2 1.2s
% bilan {Le coefficient directeur est $2{.}$} : k=1 0.8s
\repere{-1:3.8}{-1:4.4}
\draw[thick,trace=\g,domain=-.95:1.65] plot (\x,{2*\x+1});
\pente[avance=\u]{(0,1)}{2}
```

Pour qu'un élève suive sans effort :

1. **Une étape, un geste.** Ce qui bouge est ce dont parle la phrase, rien d'autre.
2. **La phrase d'abord courte** : une dizaine de mots, au présent, avec le mot du cours.
3. **Le noir est donné, le bleu est à regarder, le gris aide à construire.** Le bleu change de place d'une étape à l'autre ; tout mettre en bleu, c'est ne rien montrer.
4. **Laisser le temps** : de 0,8 à 1,6 seconde par geste ; plus pour une construction qui se répète.
5. **Effacer ce qui ne sert plus** : `opacity=\a` ramène un ancien trait au gris ou le retire.
6. **Finir sur une image qui se suffit** : la dernière image, imprimée, doit rappeler l'idée.

L'allure par défaut finit en douceur. `~pose` convient à presque tout, `~cascade` fait partir les objets l'un après
l'autre ; évitez `~rebond` et `~elastique`, qui attirent l'œil sans rien expliquer.

Dans les fiches, une figure animée démarre seule quand elle apparaît à l'écran. Une petite icône
en haut à droite la met en pause. Le format des étapes est décrit dans
[FORMAT_EXPRESS.md](FORMAT_EXPRESS.md).

## 4. Courbes et repères

Les repères sont ceux de `pgfplots`. Le moteur ajoute seul des points là où la courbe tourne, et la
coupe à une asymptote ou à un saut : `plot (\x,{1/\x})` ne trace pas de trait vertical en $0$.

```tikz
%! description {Parabole et valeur remarquable}
\begin{axis}[axis lines=middle,xmin=-1,xmax=3,ymin=-3,ymax=4,width=8cm,height=6cm,
  extra x ticks={1.41},extra x tick labels={$\sqrt2$},extra x tick style={grid=major}]
\addplot[blue,thick,domain=-1:2.4,samples=80] {x^2-2};
\end{axis}
```

| Pour | On écrit |
|---|---|
| une échelle logarithmique | `\begin{semilogyaxis}`, `semilogxaxis`, `loglogaxis`, ou `ymode=log` |
| une courbe polaire | `\begin{polaraxis}` |
| plusieurs repères alignés | `\begin{groupplot}[group style={group size=2 by 1}]` puis `\nextgroupplot` |
| une aire entre deux courbes | `\addplot[blue!15] fill between[of=f and g]` avec `name path=f` et `name path=g` |
| des barres | `ybar`, `xbar`, `ybar stacked`, `ybar interval` (histogramme) |
| des données | `coordinates {(0,1)(1,3)}` ou `table[x=t,y=v,row sep=\\] {…}` |
| des incertitudes | `error bars/.cd,y dir=both,y explicit` et `(1,2)+-(0,.3)` |

```tikz
%! description {Histogramme}
\begin{axis}[ybar interval,width=7cm,height=5cm]
\addplot[fill=blue!20,draw=blue] coordinates {(0,2)(1,4)(2,6)(3,3)(4,0)};
\end{axis}
```

```tikz
%! description {Une rosace en coordonnées polaires}
\begin{polaraxis}
\addplot[domain=0:360,samples=240,blue,thick,fill=blue!12] {2*cos(3*x)};
\end{polaraxis}
```

```tikz
%! description {Croissance exponentielle : une droite en échelle logarithmique}
\begin{semilogyaxis}[grid=both,width=7cm,height=5.4cm]
\addplot[domain=0:5,blue,thick] {exp(x)};
\end{semilogyaxis}
```

Une surface, une courbe de l'espace ou des lignes de niveau se tracent avec `\addplot3` :

```tikz
%! description {Selle de cheval}
\begin{axis}[view={30}{30},grid=major,xlabel=$x$,ylabel=$y$,zlabel=$z$]
\addplot3[surf,domain=-2:2,samples=17] {x^2-y^2};
\end{axis}
```

```tikz
%! description {Lignes de niveau}
\begin{axis}[view={0}{90},width=7cm,height=7cm]
\addplot3[contour gnuplot={number=8},domain=-2:2,samples=31] {x^2+2*y^2};
\end{axis}
```

Champ de vecteurs : `\addplot3[quiver={u={-y},v={x},scale arrows=.16},-stealth] {0};`, ou le
raccourci `\champ` de la partie 7. Sur un téléphone, gardez `samples` sous 25 pour une surface.

## 5. Géométrie plane

Les commandes sont celles de `tkz-euclide` : on définit, on récupère le point, on dessine, on code.

```tikz
%! description {Un triangle, son cercle circonscrit et un angle codé}
\tkzDefPoints{0/0/A,4/0/B,1/3/C}
\tkzDefTriangleCenter[circum](A,B,C) \tkzGetPoint{O}
\tkzDrawPolygon[thick](A,B,C)
\tkzDrawCircle[blue](O,A)
\tkzMarkAngle[size=.6](B,A,C)
\tkzDrawPoints(A,B,C,O)
\tkzLabelPoints[below](A,B,O)
\tkzLabelPoints[above](C)
```

| Besoin | Commande |
|---|---|
| milieu, barycentre | `\tkzDefMidPoint(A,B)`, `\tkzDefBarycentricPoint(A=1,B=2)` |
| image par une transformation | `\tkzDefPointBy[rotation=center O angle 60](A)`, `translation`, `homothety`, `symmetry`… |
| centre d'un triangle | `\tkzDefTriangleCenter[in \| circum \| ortho \| centroid](A,B,C)` |
| médiatrice, bissectrice, tangente | `\tkzDefLine[mediator](A,B)`, `[bisector]`, `[tangent from=P]` |
| intersection | `\tkzInterLL`, `\tkzInterLC`, `\tkzInterCC` |

Après chaque définition : `\tkzGetPoint{M}`, ou `\tkzGetPoints{M}{N}` s'il y a deux points.

## 6. Espace

```tikz
%! description {Section d'un cube par un plan}
%! curseur t = 30 [0:90:1] {tour}
\begin{scope}[3d view={\t}{20}]
\solide[arete=2,fill=blue!10,coupe={(1,1,1):.4},style coupe={fill=blue!35}]{cube}
\end{scope}
```

Les arêtes cachées passent seules en pointillés. Types : `cube pave prisme pyramide tronc
tetraedre octaedre dodecaedre icosaedre cylindre cone sphere tore plan surface revolution`.
`patron=\u` déplie le solide, `coupe={A,B,C}` le coupe par trois points, `garde=dessous` enlève
un morceau.

`\tdplotsetmaincoords{70}{110}` et `tdplot_main_coords` (paquet `tikz-3dplot`) sont aussi compris.

## 7. Schémas

### Raccourcis Mathix

| On écrit | On obtient |
|---|---|
| `\repere[complexe]{-1:5}{-1:4}` | repère gradué ; sans `complexe`, axes $x$ et $y$ ; options `pas=2`, `sans grille`, `sans valeurs` |
| `\droitegraduee[nom=$x$]{-4:4} \intervalle[blue]{[-2;3[}` | droite graduée et intervalle |
| `\arbre{$A$:$0{,}3$ {…},$\bar A$:$0{,}7$}` | arbre de probabilités |
| `\venn[region=inter]{$A$}{$B$}` | diagramme d'ensembles |
| `\cercletrigo[valeurs]{60}` | cercle trigonométrique |
| `\chaine{$x$/$\times 3$/$\div 3$,$3x$}` | programme de calcul, aller et retour |
| `\accolade{(0,0)}{(4,0)}{$n$ termes}`, `\cote{…}{…}{…}` | accolade, cote |
| `\champ{-\y,\x}{-2:2:.5}{-2:2:.5}` | champ de vecteurs |
| `\pie{45/Maths,55/Autres}`, `\moustache{2,4,5,7,10}` | statistiques |
| `\modeleaire{$a$,$b$}{$c$,$d$}` | produit lu comme une aire |

```tikz
%! description {Arbre de probabilités}
\arbre{$A$:$0{,}3$ {$B$:$0{,}2$,$\bar B$:$0{,}8$},$\bar A$:$0{,}7$ {$B$:$0{,}5$,$\bar B$:$0{,}5$}}
```

### Comprendre pas à pas

Onze schémas montrent un raisonnement du cours. Avec `avance=\u`, ils se construisent geste après geste : `\u=1` pour
le premier, `\u=2` pour le deuxième, et ainsi de suite.

| On écrit | L'élève voit |
|---|---|
| `\balance{$2x+3$}{$11$}` | une équation en équilibre ; `penche=\t` (de −1 à 1) la déséquilibre |
| `\bande[pris=2,total={$60$ DH},valeur={$24$ DH}]{5}` | une fraction d'une quantité ; `\bande{$x$/3,$12$/2}` pour des parts inégales |
| `\sauts[nom=u]{1}{2}{4}` | une suite arithmétique : départ, saut, nombre de sauts ; `\sauts{0}{5,-2}` pour une somme de relatifs |
| `\pente[dx=1,noms={$1$,$a$}]{(0,1)}{2}` | on avance de `dx`, on monte du coefficient directeur |
| `\trianglerectangle[noms={A,B,C},angle=$\alpha$,marque=cos,mots]{4}{3}` | les deux côtés du cosinus (`sin`, `tan`), leur nom avec `mots` |
| `\projete[nom=H,mesure]{A}{B}{C}` | le projeté orthogonal de `C` sur `(AB)`, l'angle droit |
| `\chasles[noms={A,B,C}]{(0,0),(1.6,2.1),(4.4,.4)}` | des vecteurs bout à bout, puis leur somme |
| `\lecture[noms={$a$,$f(a)$}]{\x*\x/2}{2}` | l'image d'un nombre : axe, courbe, axe |
| `\antecedents[nom=$k$,solution=<]{\x*\x-1}{-2:2}{1}` | les solutions de $f(x)=k$ ; `solution=<` ou `>` colorie celles d'une inéquation |
| `\tableausignes[produit=$P(x)$]{$-2$,$1$}{…}` | le signe d'un produit ; pour chaque facteur `-0+\|+`, avec `d` pour une valeur interdite |
| `\dichotomie[etapes=4]{\x*\x-2}{1:2}` | l'intervalle coupé en deux, la moitié gardée ; `bas` et `ecart` placent les segments |

`\pente`, `\lecture`, `\antecedents` et `\dichotomie` ne tracent ni la courbe ni les axes : ajoutez `\repere` et votre
`plot`, avec la même fonction.

```tikz
%! vue -3.2:3.2 -2.5:.9
%! description {Une balance en équilibre : on retire la même chose des deux côtés}
% etape {La balance est en équilibre : $2x+3=11{.}$} : b=0, c=0 | a=1 1s
% etape {On retire $3$ des deux côtés.} : b=1 1.4s
% etape {On partage en deux.} : c=1 1.4s
% bilan {La solution est $x=4{.}$} : k=1 0.8s
\begin{scope}[opacity={\a*(1-\b)}]\balance{$2x+3$}{$11$}\end{scope}
\begin{scope}[opacity={\b*(1-\c)}]\balance{$2x$}{$8$}\end{scope}
\begin{scope}[opacity=\c]\balance{$x$}{$4$}\end{scope}
```

```tikz
%! description {Le signe d'un produit de deux facteurs}
% etape {On écrit le signe de chaque facteur.} : u=0 | u=2 3s
% etape {Dans chaque colonne, on applique la règle des signes.} : u=3 2s
% bilan {$P(x)<0$ entre $-2$ et $1{.}$} : k=1 0.8s
\tableausignes[produit=$P(x)$,avance=\u]{$-2$,$1$}{$x+2$/-0+|+, $x-1$/-|-0+}
```

```tikz
%! vue -2.6:3 -1.6:3.4
%! description {Les solutions d'une inéquation, lues sur la courbe}
\repere[sans valeurs]{-2.5:2.6}{-1.4:3.2}
\draw[thick,domain=-2.03:2.03] plot (\x,{\x*\x-1});
\antecedents[nom=$k$,solution=<,noms={$x_1$,$x_2$}]{\x*\x-1}{-2.03:2.03}{1.5}
```

```tikz
%! description {Le côté adjacent et l'hypoténuse}
\trianglerectangle[noms={A,B,C},angle=$\alpha$,marque=cos,mots]{4}{3}
```

```tikz
%! vue -.8:9.6 -2.2:1.9
%! description {On ajoute 2 à chaque terme}
\droitegraduee{0:9}
\sauts[nom=u]{1}{2}{4}
```

| La leçon parle de… | Figure à essayer d'abord |
|---|---|
| équations du 1er degré | `\balance`, `\bande` |
| fractions, pourcentages, proportionnalité | `\bande`, `\modeleaire` |
| nombres relatifs, suites arithmétiques | `\sauts` |
| suites récurrentes, point fixe | `\escalier` |
| fonctions : image, équation, inéquation | `\lecture`, `\antecedents` |
| signe d'un produit, d'un quotient | `\tableausignes` |
| fonctions affines, dérivée | `\pente`, `\secante`, `\tangente` |
| théorème des valeurs intermédiaires | `\dichotomie` |
| intégrale | `\rectangles` |
| trigonométrie | `\trianglerectangle`, `\cercletrigo` |
| vecteurs, produit scalaire | `\chasles`, `\projete` |
| probabilités, dénombrement | `\arbre`, `\barres`, `\venn` |

### Études : suites, aires, racines n-ièmes

La fonction s'écrit avec `\x`. Avec `avance=\u`, la construction avance quand `\u` grandit.

| On écrit | On obtient |
|---|---|
| `\escalier[termes=5]{sqrt(\x+2)}{0:3}{0.4}` | suite $u_{n+1}=f(u_n)$ : courbe, droite $y=x$, termes sur l'axe ; options `nom=v`, `sans noms` |
| `\rectangles[n=8,cote=milieu]{\x*\x/5+1}{0:4}` | aire approchée par des rectangles ; `cote=gauche`, `droite` ou `milieu` |
| `\racinesunite[module=2,argument=30]{5}` | les 5 solutions de $z^5=a$ sur leur cercle |

Ces schémas ne tracent pas les axes : ajoutez `\repere` ou vos propres flèches.

### Scènes : lieux, régions, courants, réseaux

| On écrit | On obtient |
|---|---|
| `\implicite{\x*\x+4*\y*\y-4}{-3:3}{-2:2}` | la courbe d'équation F(x ; y) = 0 |
| `\region{min(\y-\x*\x,2-\y)}{-2:2}{-1:3}` | la région où F(x ; y) > 0 ; `min` pour « et », `max` pour « ou » |
| `\lieu{\t}{0:360}{M}{…}` | la trace du point `M` quand `\t` varie ; le dernier groupe le construit |
| `\secante{\x*\x/4}{1}{\h}`, `\tangente{\x*\x/4}{1}` | la sécante entre a et a + h ; quand `\h` va vers 0, elle devient la tangente |
| `\courants[avance=\u]{-\y,\x}{-3:3}{-2:2}` | les lignes de courant d'un champ, parcourues par un éclat bleu |
| `\barres[avance=\u,marque=2]{pile/12,face/18}` | des barres qui poussent l'une après l'autre |
| `\reseau[marque={A-B}]{A-B/3,B-C,C-A}` | un graphe qui se range seul, avec un chemin en bleu |

```tikz
%! description {Le milieu d'un segment dont une extrémité tourne sur un cercle}
\coordinate (A) at (4,0);
\draw[gray] (0,0) circle (2);
\lieu{\t}{0:360}{M}{\coordinate (P) at (\t:2); \coordinate (M) at ($(A)!.5!(P)$);}
\fill (A) circle (2pt) node[right] {$A$};
```

```tikz
%! description {La région au-dessus d'une parabole et sous une droite}
\region{min(\y-\x*\x,\x+1.5-\y)}{-2:2}{-.5:3.2}
\implicite[black]{\y-\x*\x}{-1.8:1.8}{0:3.2}
```

```tikz
%! description {Un réseau de quatre villes et le plus court chemin}
\reseau[marque={A-B,B-D}]{A-B/3,B-C/4,C-A/6,B-D/2,C-D/5}
```

Cinq fonctions aident à animer beaucoup d'objets : `borne(x,a,b)`, `va(a,b,u)` (de a à b), `adoucit(u)`,
`etale(\u,\i,8)` (huit objets partent l'un après l'autre) et `hasard(\i,1)` (un nombre entre 0 et 1, tiré
au sort une fois pour toutes : la figure ne tremble pas).

```tikz
%! description {Quarante points placés au hasard, toujours aux mêmes endroits}
\foreach \i in {1,...,40} \fill[blue!60] ({5*hasard(\i)},{3*hasard(\i,1)}) circle (2pt);
```

### Physique : mouvements, forces, circuits, ondes, lumière

**Un mouvement se calcule.** On donne le départ et l'équation ; le moteur la résout.

```tikz
%! description {Une masse au bout d'un ressort, et sa position au cours du temps}
%! vue -.4:7.2 -3.4:1.3
\mouvement{\t}{0:8}{x=1.4,v=0}{x'=\v,v'=-9*\x-.4*\v}
\support{(0,-.6)}{(0,1)}
\ressort{(0,0)}{({3.2+\x},0)}
\draw[blue,thick] ({3.2+\x},-.4) rectangle ({4+\x},.4);
\trajectoire{.4+.8*\t,-2.2+.8*\x}
% etape {On lâche la masse.} : t=0 | t=8 8s ~ lineaire
```

| Partie | Ce qu'on écrit |
|---|---|
| `{\t}` | le nom du temps ; les étapes le font avancer (`t=8 8s ~ lineaire`) |
| `{0:8}` | la durée étudiée |
| `{x=1.4,v=0}` | les valeurs au départ |
| `{x'=\v,v'=-9*\x-.4*\v}` | la dérivée de chaque grandeur |
| `[chocs={\y<0 : y=0,v=-.8*\v}]` | facultatif : quand la condition devient vraie, de nouvelles valeurs |

Une équation du second ordre s'écrit avec deux grandeurs : $x''=-9x$ devient `x'=\v,v'=-9*\x`.
Ensuite, `\x` et `\v` valent la position et la vitesse à l'instant `\t`, et `x(2)` la position à
l'instant 2. L'image ne dépend que de `\t` : l'animation peut reculer ou s'arrêter.

`\trajectoire{…,…}` trace le chemin suivi jusqu'à `\t`. On y met ce qu'on veut : `\x,\y` pour le chemin,
`\t,\x` pour un graphique, `\x,\v` pour un portrait de phase. Options : `releve=.2` (un point toutes les
0,2 unités de temps), `estompe` (le passé s'efface), `de={\t-2}` (seulement la fin), `points=1500` (plus lisse).

```tikz
%! description {Une balle qui rebondit, relevée à intervalles réguliers}
\mouvement[chocs={\y<0 : y=0,v=-.75*\v}]{\t}{0:5}{x=0,y=3.6,v=0}{x'=1.2,y'=\v,v'=-9.8}
\support{(-.3,0)}{(6.5,0)}
\trajectoire[releve=.1]{\x,\y}
```

| On écrit | On obtient |
|---|---|
| `\ressort[spires=9]{(0,0)}{(3,0)}` | un ressort entre deux points ; il s'étire sans perdre de spire |
| `\support{(0,0)}{(3,0)}` | un sol hachuré ; de droite à gauche, un plafond |
| `\forces[echelle=.2]{(M)}{(0,-9.8)/$\vec P$,(3,0)/$\vec T$/orange}` | des forces partant du même point |
| `\circuit[courant=\q]{gauche;haut;droite;bas}` | un circuit ; sur chaque côté, `composant/nom/état` |
| `\lignesdechamp[par=12,potentiels={.5,1}]{1/(-1,0),-1/(1,0)}{-3:3}{-2:2}` | lignes de champ et équipotentielles |
| `\ondes[lambda=.5,rayon=\t,vitesse=.4]{(0,0)}{-3:3}{-2:2}` | ondes circulaires ; deux sources pour les interférences |
| `\refraction[n1=1,n2=1.33,milieux={air,eau},avance=\u]{50}` | rayons réfracté et réfléchi ; au-delà de l'angle limite, réflexion totale |
| `\lentille[avance=\u]{2}{-3}{1}` | les trois rayons et l'image ; distance focale négative : lentille divergente |
| `\gaz[n=40,marque]{4}{3}{\t}` | des molécules dans une boîte ; `marque` en suit une |
| `\noyaux[lambda=.3]{60}{\t}` | des noyaux qui se désintègrent ; `\restants` les compte |

Composants d'un circuit : `pile`, `resistance`, `condensateur`, `bobine`, `interrupteur`, `lampe`, `diode`,
`amperemetre`, `voltmetre`, `moteur`. L'état va de 0 à 1 : interrupteur fermé, lampe allumée, condensateur chargé.

```tikz
%! description {La charge d'un condensateur dans un circuit RC}
\mouvement{\t}{0:3}{q=0}{q'=(1-\q)/1.2}
\circuit[courant={5*\q}]{pile/$E$;interrupteur/$K$/1,resistance/$R$;condensateur/$C$/\q;}
```

```tikz
%! description {L'image d'un objet par une lentille convergente}
\lentille{2}{-3.4}{1}
```

```tikz
%! description {Un rayon qui passe de l'air à l'eau}
\refraction[n1=1,n2=1.33,milieux={air,eau}]{50}
```

Dix modèles prêts à modifier sont dans l'atelier : ressort, rebonds, circuit, désintégration, planète,
effet Doppler, champ, réfraction, lentille, pendule double.

### Arithmétique et algèbre

Le moteur calcule les valeurs ; on donne seulement les nombres. Avec `avance=\u`, le schéma se
construit étape par étape quand `\u` grandit.

| On écrit | On obtient |
|---|---|
| `\tableloi[nom=$\times$,modulo=5,classes,marque=1]{1,2,3,4}{\x*\y}` | table d'une loi calculée, les `1` marqués |
| `\tableloi{$e$,$a$}{$e$,$a$;$a$,$e$}` | table écrite à la main, une ligne par `;` |
| `\horloge[pas=3]{7}`, `\horloge[fois=2,depart=1]{7}` | restes modulo 7 : on ajoute 3, ou on multiplie par 2 |
| `\treillis{12}` | diviseurs de 12, reliés de proche en proche |
| `\crible{50}` | crible d'Ératosthène |
| `\pavage[largeur=8]{21}{6}` | algorithme d'Euclide avec des carrés |
| `\produitmatrices[case=1-2]{1,2;3,4}{5,6;7,8}` | ligne fois colonne |
| `\application[depart=$G$,arrivee=$G'$,nom=$f$]{$a$,$b$,$c$}{$1$,$2$}{1/1,2/1,3/2}` | application entre deux ensembles |

```tikz
%! description {Table de multiplication modulo 5, les 1 sont marqués}
\tableloi[nom=$\times$,modulo=5,classes,marque=1]{1,2,3,4}{\x*\y}
```

```tikz
%! description {Les diviseurs de 60 rangés}
\treillis{60}
```

```tikz
%! description {Les puissances de 2 modulo 7}
\horloge[fois=2,depart=1]{7}
```

### Diagramme de flèches

```tikz
%! description {Diagramme commutatif}
\begin{tikzcd}
A \arrow[r,"f"] \arrow[d,"g"'] & B \arrow[d,"h"] \\
C \arrow[r,"k"'] & D
\end{tikzcd}
```

L'apostrophe de `"g"'` fait passer l'étiquette de l'autre côté. Styles : `hook`, `two heads`,
`dashed`, `maps to`, `Rightarrow`, `equal`, `bend left`, `curve={height=18pt}`, `shift left`,
`loop above`, `crossing over`. Une flèche va où l'on veut : `\arrow[from=1-1,to=2-3]`, ou `\rar`,
`\dar`, `\drar`.

Le théorème d'isomorphisme, avec une surjection et une injection :

```tikz
%! description {Théorème d'isomorphisme}
\begin{tikzcd}
G \arrow[r,"\varphi"] \arrow[d,two heads,"\pi"'] & \operatorname{im}\varphi \\
G/\ker\varphi \arrow[ur,hook,dashed,blue,"\tilde\varphi"'] &
\end{tikzcd}
```

Un diagramme dessiné sur [quiver](https://q.uiver.app) se colle tel quel, avec ses flèches entre
flèches.

### Diagramme en volume (`\xymatrix`)

La syntaxe de `xy-pic` est comprise. `\ar'[d][dd]` passe **derrière** : la flèche se coupe au
croisement. `^`, `_` et `|` placent l'étiquette ; `^(.3)` la fait glisser.

```tikz
%! description {Cube commutatif}
\xymatrix@C=1.6em@R=1.6em{
& K' \ar[rr] \ar[dl] \ar'[d][dd]^{e'} & & K \ar[dl] \ar[dd]^{e} \\
L' \ar[rr] \ar[dd]_{F'} & & L \ar[dd]^(.3){F} & \\
& P' \ar'[r][rr] \ar[dl] & & P \ar[dl] \\
Q' \ar[rr] & & Q & }
```

**Dans une fiche**, un diagramme s'écrit comme une formule : un bloc `eq` (ou un paragraphe) qui ne
contient que `tikzcd`, `\xymatrix` ou `tikzpicture` est dessiné, sans cadre.

```json
{ "t": "eq", "alt": "Composée de f et g", "aspect": 1.35, "width": "230",
  "text": "\\begin{tikzcd}G\\arrow[r,\"f\"]&G'\\end{tikzcd}" }
```

### Graphe

```tikz
%! description {Graphe complet à cinq sommets}
\graph[nodes={draw,circle,inner sep=2pt},clockwise,radius=1.4cm] {subgraph K_n[n=5]};
```

Un graphe libre s'écrit `\graph {a -> {b,c} -> d};`.

### Automate, chaîne de Markov

```tikz
%! description {Chaîne à deux états}
\begin{tikzpicture}[node distance=2.4cm]
\node[state] (a) {$A$};
\node[state,right=of a] (b) {$B$};
\path[->] (a) edge[loop left] node {$0{,}6$} (a) edge[bend left] node[above] {$0{,}4$} (b)
  (b) edge[loop right] node {$0{,}7$} (b) edge[bend left] node[below] {$0{,}3$} (a);
\end{tikzpicture}
```

### Étapes d'une méthode

```tikz
%! description {Trois étapes reliées}
\begin{tikzpicture}[start chain=going right,node distance=7mm,
  every node/.style={draw,rounded corners,inner sep=6pt},every join/.style={->}]
\node[on chain] {Lire};
\node[on chain,join] {Poser};
\node[on chain,join] {Résoudre};
\end{tikzpicture}
```

### Matrice annotée

```tikz
%! description {Matrice et sa diagonale}
\matrix[matrix of math nodes,left delimiter=(,right delimiter=),row sep=3pt,column sep=5pt] (m)
  {1&2&3\\4&5&6\\7&8&9\\};
\draw[blue,thick] (m-1-1.north west) -- (m-3-3.south east);
```

### Aussi disponibles

Carte mentale (`mindmap`, `concept`), bulles (`rectangle callout`, `ellipse callout`), cases
découpées (`rectangle split`), ombre (`drop shadow`), loupe (`spy using outlines` et
`\spy on (…) in node at (…);`), texte le long d'une courbe (`text along path`), fractales
(`lindenmayer system`).

## 8. Tableaux de variations

```tikz
%! description {Tableau de variations avec une valeur intermédiaire}
\begin{tikzpicture}
\tkzTabInit[espcl=3]{$x$/1,$f'(x)$/1,$f$/2}{$-\infty$,$1$,$+\infty$}
\tkzTabLine{,+,z,-,}
\tkzTabVar{-/$-\infty$,+/$3$,-/$-\infty$}
\tkzTabVal[draw]{1}{2}{0.5}{$0$}{$2$}
\end{tikzpicture}
```

`\tkzTabIma` place une image entre deux colonnes, `\tkzTabVal` une valeur à un endroit choisi,
`\tkzTabTan` une tangente horizontale, `\tkzTabSlope` les nombres dérivés à gauche et à droite.

## 9. Programmer une figure

```tikz
%! description {Nombres pairs pleins, nombres impairs vides}
\foreach \i in {1,...,8} {
  \ifthenelse{\isodd{\i}}{\draw (\i,0) circle (3pt);}{\fill[blue] (\i,0) circle (3pt);}
  \node[below=5pt] at (\i,0) {$\i$};
}
```

| Besoin | Commande |
|---|---|
| répéter | `\foreach \x/\y [count=\i] in {…}`, `\whiledo`, `\loop … \repeat` |
| calculer | `\pgfmathsetmacro{\r}{sqrt(2)}`, `\pgfmathparse{…}\pgfmathresult`, `\the\numexpr…\relax` |
| choisir | `\ifnum`, `\ifodd`, `\ifthenelse`, `cond ? a : b` |
| une liste | `\def\a{{2,3,5}}` puis `\a[1]` |
| un compteur | `\newcounter{k}`, `\stepcounter{k}`, `\thek` |
| une commande, un style | `\newcommand{\pt}[2][blue]{…}`, `\tikzset{regle/.style={…}}` |
| une fonction | `\begin{tikzpicture}[declare function={f(\x)=\x^2;}]` |

Écrivez `(\x)^2` plutôt que `\x^2` : avec `\x` négatif, LaTeX calculerait `-(x^2)`.

## 10. Le style Mathix

- **Une idée par figure.** Elle répond à une question que se pose l'élève et n'utilise aucune
  notion qu'il n'a pas encore vue.
- **Une seule couleur d'accent**, `blue`. Le reste est `black` ou `gray`. Les fonds vont de
  `blue!8` à `blue!20`.
- **De l'air** : peu d'étiquettes. Chacune se place seule, au plus près de l'endroit demandé, sans toucher un
  trait, une autre étiquette ni le bord, à toutes les étapes. Donnez donc seulement le bon côté (`above`,
  `right`…), sans régler les décalages au millimètre. Une étiquette posée exprès sur un trait garde sa
  place avec `fill=white` ; `%! etiquettes fixes` les garde toutes.
- **Pas de consigne dans la figure** : elle explique, l'exercice demande.
- **Un mouvement lent et utile** : il montre ce qui change et ce qui ne change pas.
- **Une phrase de description** (`%! description {…}`) pour les lecteurs d'écran.
- **Le signe « : » d'une formule annoncée** s'ajoute seul dans les fiches : écrivez le nom sans
  deux-points, par exemple `f'' ≥ 0 sur I`. Un nom qui finit par « si », « est » ou « donc »
  n'en reçoit pas.

### Le budget de clarté

Une figure se comprend d'un coup d'œil ou pas du tout. L'atelier donne un conseil dès la première colonne ;
au-delà de la seconde, `npm test` refuse la figure.

| Ce que l'élève voit | Conseil | Limite |
|---|---|---|
| tracés visibles à la fois | 45 | 80 |
| étiquettes visibles à la fois | 16 | 64 |
| étapes, bilan compris | 5 | 5 |
| mouvements dans une étape | 4 | 6 |
| mots dans une phrase | 14 | 16 |
| signes de code | 2 600 | 4 600 |

La grande limite des étiquettes sert aux tableaux et aux grilles, où elles se lisent case par case. Une figure trop chargée se
corrige dans cet ordre :

1. enlever le décor : grille, graduations, objets que la phrase ne nomme pas ;
2. montrer **un** cas bien choisi plutôt que cent : cinq points tirés au sort, pas deux cents ;
3. remplacer le dessin réaliste par le schéma du cours : une bande, un arbre, une courbe ;
4. couper en deux figures, chacune à côté du passage qu'elle explique.

## 11. Vérifier, exporter, dépanner

| Message ou défaut | Que faire |
|---|---|
| une erreur avec un numéro de ligne | corriger cette ligne ; la dernière figure correcte reste affichée |
| « option ignorée » | l'option n'est pas connue : vérifier l'orthographe, ou s'en passer |
| une étiquette s'affiche en code | la commande n'est pas connue des formules : voir la partie 1 |
| la figure saute quand elle bouge | ajouter `%! vue …` |
| une étiquette n'est pas exactement où le code la pose | elle a évité un trait ou le bord ; la rapprocher d'un côté libre, ou `%! etiquettes fixes` |
| l'atelier conseille d'alléger | suivre le conseil : voir « Le budget de clarté », partie 10 |
| la figure est lente sur téléphone | baisser `samples`, ou le nombre d'objets des boucles |

L'atelier exporte le code LaTeX complet, avec les paquets et bibliothèques nécessaires. Les
raccourcis Mathix (`\solide`, `\arbre`…) y deviennent du TikZ ordinaire.

Ce qui n'est pas pris en charge : `circuitikz`, la bibliothèque `turtle`, les données lues dans
un fichier, et le code TeX de bas niveau (`\expandafter`, `\csname`…).

```bash
npm test
```

La liste complète des commandes du moteur est dans
[engines/tikz/README.md](../../engines/tikz/README.md).
