# Repère, coordonnées et distance

```tikz couverture
%! rotation az=118 el=22 autour (0,0,1.2)
%! vue -2.95:2.95 -2.35:2.35
%! description {Un drone vole dans une salle quadrillée}
%! etat a=0
%! derive a=40
%! depart
\pgfmathsetmacro{\x}{1.15*cos(\a)}\pgfmathsetmacro{\y}{1.15*sin(\a)}\pgfmathsetmacro{\z}{1.6+.5*sin(2*\a)}
\begin{scope}[3d view={\az}{\el}]
\foreach \k in {-2,-1,...,2} \draw[blue!16,line width=1pt] (\k,-2,0) -- (\k,2,0) (-2,\k,0) -- (2,\k,0);
\draw[blue!45,dashed,line width=1.3pt] plot[domain=0:360,samples=60] ({1.15*cos(\x)},{1.15*sin(\x)},0);
\draw[orange!80,dashed,line width=1.6pt] (\x,\y,0) -- (\x,\y,\z);
\fill[orange] (\x,\y,0) circle (3.4pt);
\coordinate (D) at (\x,\y,\z);
\end{scope}
\foreach \k/\s in {25/1,155/-1,205/1,335/-1} { \draw[black!65,line width=2.4pt] (D) -- ++({.44*cos(\k)},{.2*sin(\k)}); \filldraw[fill=blue!18,draw=blue,line width=1.4pt] (D) ++({.5*cos(\k)},{.24*sin(\k)+.05}) ellipse (.25 and .1); }
\fill[blue] (D) ellipse (.24 and .15); \fill[white] (D) circle (.055);
```

=== trois
## Trois nombres pour un point

Sur une carte, deux nombres suffisent. Pour un drone, il en faut un troisième : la hauteur.

::: Définition
L’espace est muni d’un repère orthonormé $(O\,;\vec i,\vec j,\vec k)$.
Dire que $M$ a pour coordonnées $(x\,;y\,;z)$, c’est dire que $\overrightarrow{OM}=x\vec i+y\vec j+z\vec k$.
Les nombres $x$, $y$ et $z$ sont l’**abscisse**, l’**ordonnée** et la **cote** de $M$.
:::

Déplacez le drone, puis réglez sa hauteur. Faites aussi glisser le fond du dessin : l’espace tourne.

Un point du sol a pour cote [[=0]]. Le point $A(3\,;0\,;2)$ est à la hauteur [[=2]].

```tikz drone
%! rotation az=118 el=24 autour (2,2,1.9)
%! vue -3.4:3.4 -3.05:3.05
%! description {Un drone dans une salle ; on règle sa position et sa hauteur}
%! curseur h = 1 [0:3:1] {Hauteur}
%! point D = (1,2) dans 0:4 0:4 pas 1 espace {\h}
%! montre D -- (.2,-.5)
%! affiche {Drone en $(\num{\Dx}\,;\,\num{\Dy}\,;\,\num{\Dz})$}
%! mission {Rejoignez $(3\,;1\,;2)$.} : \Dx==3 && \Dy==1 && \h==2
%! mission {Rejoignez $(0\,;4\,;3)$.} : \Dx==0 && \Dy==4 && \h==3
\begin{scope}[3d view={\az}{\el}]
\foreach \k in {0,...,4} \draw[gray!35] (\k,0,0) -- (\k,4,0) (0,\k,0) -- (4,\k,0);
\axesespace{4.6,4.6,3.6}
\draw[orange,line width=1.8pt] (0,0,0) -- (\Dx,0,0) -- (\Dx,\Dy,0);
\draw[orange,dashed,line width=1pt] (0,\Dy,0) -- (\Dx,\Dy,0);
\draw[blue,line width=2.2pt] (\Dx,\Dy,0) -- (\Dx,\Dy,\Dz);
\draw[blue!50,dashed] (0,0,\Dz) -- (\Dx,\Dy,\Dz);
\end{scope}
\foreach \k in {25,155,205,335} { \draw[black!60,line width=1.8pt] (D) -- ++({.36*cos(\k)},{.17*sin(\k)}); \filldraw[fill=blue!15,draw=blue] (D) ++({.42*cos(\k)},{.2*sin(\k)+.04}) ellipse (.2 and .08); }
```

=== cube
## Coordonnées dans un cube

Un cube posé dans un coin donne des coordonnées faciles à lire. Ici son arête mesure $2$.

Le point $B$ est sur l’axe des abscisses, $D$ sur celui des ordonnées et $E$ sur celui des cotes.

- $B$ a pour coordonnées [[$(2\,;0\,;0)$|$(0\,;2\,;0)$::C’est le point $D$.|$(0\,;0\,;2)$::C’est le point $E$.]].
- $G$ est au bout de la grande diagonale : [[$(2\,;2\,;2)$|$(2\,;2\,;0)$::C’est le point $C$.|$(0\,;2\,;2)$::C’est le point $H$.]].

Réglez les trois nombres pour amener le point $M$ à l’endroit demandé.

```tikz cube
%! rotation az=118 el=20 autour (1,1,1)
%! vue -2.35:2.35 -2.15:2.15
%! description {Un cube d’arête 2 et un point que l’on place avec trois réglages}
%! curseur x = 1 [0:2:1] {$x$}
%! curseur y = 0 [0:2:1] {$y$}
%! curseur z = 0 [0:2:1] {$z$}
%! affiche {$M\,(\num{\x}\,;\,\num{\y}\,;\,\num{\z})$}
%! mission {$M$ en $F$} : \x==2 && \y==0 && \z==2
%! mission {$M$ au centre du cube} : \x==1 && \y==1 && \z==1
%! mission {$M$ au milieu de $[GH]$} : \x==1 && \y==2 && \z==2
\begin{scope}[3d view={\az}{\el}]
\solide[arete=2,coin={(0,0,0)},fill=blue!12,fill opacity=.5,sommets={A,B,C,D,E,F,G,H},etiquettes]{cube}
\draw[->,line width=1.4pt] (2,0,0) -- (2.8,0,0) node[below] {$x$}; \draw[->,line width=1.4pt] (0,2,0) -- (0,2.8,0) node[right] {$y$}; \draw[->,line width=1.4pt] (0,0,2) -- (0,0,2.6) node[right] {$z$};
\draw[orange,line width=2.4pt] (0,0,0) -- (\x,0,0) -- (\x,\y,0) -- (\x,\y,\z);
\fill[orange] (\x,\y,\z) circle (3.6pt);
\end{scope}
```

=== vecteur
## Vecteur et milieu

Pour aller de $A$ à $B$, on avance, on se décale, puis on monte. Chaque nombre se calcule seul : arrivée moins départ.

::: Propriété
$\overrightarrow{AB}\,(x_B-x_A\,;\,y_B-y_A\,;\,z_B-z_A)$.
Le milieu $I$ de $[AB]$ a pour coordonnées $\left(\dfrac{x_A+x_B}{2}\,;\,\dfrac{y_A+y_B}{2}\,;\,\dfrac{z_A+z_B}{2}\right)$.
:::

Le point $A(3\,;1\,;0)$ est fixe. Placez $B$ pour obtenir les vecteurs demandés.

Avec $C(2\,;-1\,;5)$ et $E(4\,;3\,;1)$, on trouve $\overrightarrow{CE}$ [[$(2\,;4\,;-4)$|$(-2\,;-4\,;4)$::C’est le vecteur $\overrightarrow{EC}$.|$(6\,;2\,;6)$::Il faut soustraire.]]. Le milieu de $[CE]$ est [[$(3\,;1\,;3)$|$(6\,;2\,;6)$::Il reste à diviser par $2$.|$(1\,;2\,;-2)$]].

```tikz vecteur
%! rotation az=118 el=24 autour (2,2,1.4)
%! vue -3.4:3.4 -2.75:2.75
%! description {Un vecteur de l’espace, décomposé selon les trois directions}
%! curseur h = 2 [0:2:1] {Hauteur de $B$}
%! point B = (2,3) dans 0:4 0:4 pas 1 espace {\h}
%! montre B -- (-.5,-.4)
%! calcule u = \Bx-3
%! calcule v = \By-1
%! affiche {$\overrightarrow{AB}\,(\num{\u}\,;\,\num{\v}\,;\,\num{\h})$}
%! mission {$\overrightarrow{AB}\,(-2\,;2\,;1)$} : \u==-2 && \v==2 && \h==1
%! mission {$\overrightarrow{AB}\,(0\,;-1\,;2)$} : \u==0 && \v==-1 && \h==2
\begin{scope}[3d view={\az}{\el}]
\foreach \k in {0,...,4} \draw[gray!35] (\k,0,0) -- (\k,4,0) (0,\k,0) -- (4,\k,0);
\axesespace{4.6,4.6,2.8}
\draw[orange,line width=1.8pt] (3,1,0) -- (\Bx,1,0);
\draw[violet,line width=1.8pt] (\Bx,1,0) -- (\Bx,\By,0);
\draw[blue!55,line width=1.8pt] (\Bx,\By,0) -- (\Bx,\By,\h);
\coordinate (A) at (3,1,0); \coordinate (P) at (\Bx,\By,\h);
\ifnum\numexpr(\u)*(\u)+(\v)*(\v)+\h\relax>0 \draw[->,blue,line width=2.8pt] (3,1,0) -- ({3+.95*\u},{1+.95*\v},{.95*\h}); \fi
\end{scope}
\fill (A) circle (.09); \node[below=5pt] at (A) {$A$}; \node[blue,above=7pt] at (P) {$B$};
```

=== distance
## Distance entre deux points

La longueur de la grande diagonale d’une boîte se trouve avec deux fois le théorème de Pythagore.

- ((orange Au sol|boite.vu=1)) : $OH^2=x^2+y^2$.
- ((bleu Debout|boite.vu=2)) : $OM^2=OH^2+z^2$, car $(HM)$ est perpendiculaire au sol.

::: Propriété
La norme de $\vec u(x\,;y\,;z)$ est $\lVert\vec u\rVert=\sqrt{x^2+y^2+z^2}$.
La distance $AB$ est la norme de $\overrightarrow{AB}$, égale à $\sqrt{(x_B-x_A)^2+(y_B-y_A)^2+(z_B-z_A)^2}$.
:::

Cherchez deux boîtes dont la diagonale est un nombre entier.

```tikz boite
%! rotation az=118 el=20 autour (\a/2,\b/2,\c/2)
%! vue -3.05:3.05 -3:3
%! description {Une boîte, la diagonale de sa base et sa grande diagonale}
%! curseur a = 3 [1:4:1] {$x$}
%! curseur b = 3 [1:4:1] {$y$}
%! curseur c = 1 [1:4:1] {$z$}
%! calcule d = \a*\a+\b*\b+\c*\c
%! affiche {$OM^2=\num{\a}^2+\num{\b}^2+\num{\c}^2=\num{\d}$ \\ $OM\approx\num[precision=2]{sqrt(\d)}$} si \d!=9 && \d!=36
%! affiche {$OM^2=\num{\a}^2+\num{\b}^2+\num{\c}^2=\num{\d}$ \\ $OM=\num{sqrt(\d)}$} si \d==9 || \d==36
%! mission {Diagonale égale à $3$} : \d==9
%! mission {Diagonale égale à $6$} : \d==36
\begin{scope}[3d view={\az}{\el}]
\def\vu{0}
\solide[dims={\a,\b,\c},coin={(0,0,0)},fill=gray!8,fill opacity=.35]{pave}
\fill[orange,opacity={\vu==1 ? .45 : .16}] (0,0,0) -- (\a,0,0) -- (\a,\b,0) -- cycle;
\fill[blue,opacity={\vu==2 ? .4 : .14}] (0,0,0) -- (\a,\b,0) -- (\a,\b,\c) -- cycle;
\draw[orange,line width=2.2pt] (0,0,0) -- (\a,\b,0);
\draw[blue,line width=3pt] (0,0,0) -- (\a,\b,\c);
\coordinate (O) at (0,0,0); \coordinate (H) at (\a,\b,0); \coordinate (M) at (\a,\b,\c);
\end{scope}
\fill (O) circle (.07); \fill[orange] (H) circle (.08); \fill[blue] (M) circle (.09);
\node[above left=2pt] at (O) {$O$}; \node[orange,below=4pt] at (H) {$H$}; \node[blue,above=5pt] at (M) {$M$};
```

=== calcul
## Calculer une distance

Soit $A(1\,;-2\,;3)$ et $B(3\,;1\,;9)$. On calcule d’abord le vecteur, puis sa norme.

- $\overrightarrow{AB}$ a pour coordonnées $(2\,;3\,;$ [[=6]] $)$.
- $AB^2=2^2+3^2+6^2=$ [[=49]], donc $AB=$ [[=7]].

Le triangle de la figure a ses sommets sur les trois axes. Faites-le tourner : aucun côté ne semble plus court qu’un autre.

- $A(2\,;0\,;0)$ et $B(0\,;2\,;0)$ donnent $AB=$ [[$2\sqrt2$|$4$::$AB^2=4+4$.|$2$]].
- De même $BC=CA=2\sqrt2$. Le triangle est [[équilatéral|rectangle|isocèle, sans plus]].

```tikz triangle
%! rotation az=122 el=26 autour (.8,.8,1)
%! vue -2.7:2.7 -2.2:2.25
%! description {Un triangle équilatéral dont les sommets sont sur les trois axes}
\begin{scope}[3d view={\az}{\el}]
\axesespace{2.8,2.8,2.7}
\filldraw[fill=blue!30,fill opacity=.55,draw=blue,line width=2.4pt] (2,0,0) -- (0,2,0) -- (0,0,2) -- cycle;
\coordinate (A) at (2,0,0); \coordinate (B) at (0,2,0); \coordinate (C) at (0,0,2);
\end{scope}
\foreach \n/\p in {A/below left,B/below right,C/right} { \fill[blue] (\n) circle (.08); \node[blue,\p=4pt] at (\n) {$\n$}; }
```

=== exercices
## À vous de calculer

On donne $A(1\,;-2\,;3)$, $B(3\,;1\,;9)$ et $C(4\,;0\,;5)$.

- Le milieu de $[AC]$ est [[$(2{,}5\,;-1\,;4)$|$(1{,}5\,;1\,;1)$::On prend la moyenne, donc une somme.|$(5\,;-2\,;8)$]].
- $\overrightarrow{BC}$ a pour coordonnées [[$(1\,;-1\,;-4)$|$(-1\,;1\,;4)$|$(7\,;1\,;14)$]].
- $BC=$ [[$3\sqrt2$|$\sqrt{16}$|$18$::C’est $BC^2$.]].
- $ABCD$ est un parallélogramme quand $D$ a pour coordonnées [[$(2\,;-3\,;-1)$|$(6\,;3\,;11)$::Ce point donne le parallélogramme $ABDC$.|$(0\,;-1\,;7)$]].

=== bilan
## L’essentiel

::: Repère orthonormé $(O\,;\vec i,\vec j,\vec k)$
Vecteur $\overrightarrow{AB}$ : arrivée moins départ, pour chaque coordonnée.
Milieu de $[AB]$ : moyenne des coordonnées.
Norme : $\lVert\vec u\rVert=\sqrt{x^2+y^2+z^2}$.
Distance : $AB=\lVert\overrightarrow{AB}\rVert$.
:::
