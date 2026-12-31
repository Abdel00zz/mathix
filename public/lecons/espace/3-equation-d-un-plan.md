# Équation d’un plan

```tikz couverture
%! rotation az=30 el=32
%! vue -2.8:2.8 -2.2:2.2
%! description {Un plan bascule et suit la flèche qui lui est perpendiculaire}
%! etat a=0
%! derive a=36
%! depart
\pgfmathsetmacro{\l}{62+8*sin(2*\a)}
\begin{scope}[3d view={\az}{\el}]
\coordinate (N) at ({2*cos(\l)*cos(\a)},{2*cos(\l)*sin(\a)},{2*sin(\l)});
\foreach \n/\p/\q in {P/1/1,Q/-1/1,R/-1/-1,S/1/-1} \coordinate (\n) at ({1.7*(-\p*sin(\a)-\q*sin(\l)*cos(\a))},{1.7*(\p*cos(\a)-\q*sin(\l)*sin(\a))},{1.7*\q*cos(\l)});
\coordinate (O) at (0,0,0);
\end{scope}
\draw[blue!14,line width=9pt] (0,-2.1) -- (O);
\filldraw[fill=blue!18,draw=blue,line width=2.2pt,line join=round] (P) -- (Q) -- (R) -- (S) -- cycle;
\draw[blue!35,line width=1.1pt] ($(P)!.5!(Q)$) -- ($(R)!.5!(S)$) ($(Q)!.5!(R)$) -- ($(S)!.5!(P)$);
\draw[->,orange,line width=4pt] (O) -- (N); \fill[orange] (O) circle (.12);
```

=== normal
## Vecteur normal

Un parasol tient par son pied. Donnez la direction du pied, et l’inclinaison de la toile est fixée.

::: Définition
Un vecteur non nul est **normal** à un plan quand il est orthogonal à tous les vecteurs de ce plan.
Un point $A$ et un vecteur normal $\vec n$ déterminent un seul plan.
:::

Tirez l’extrémité de $\vec n$ : le plan bascule avec lui.

- Quand $\vec n$ est vertical, le plan est [[horizontal|vertical|incliné]].
- Si $\vec n$ est normal à $(P)$, alors $3\vec n$ et $-\vec n$ sont [[aussi normaux à $(P)$|parallèles à $(P)$|normaux à un autre plan]].

```tikz toile
%! rotation az=30 el=18
%! vue -2.9:2.9 -2.6:2.6
%! description {Un plan qui s’incline avec son vecteur normal}
%! point N = (-30,60) pas 15 couleur orange espace sphere (0,0,0) 2
%! montre N -- (1.1,.6)
%! calcule s = \Nx*sin(\az)*cos(\el)-\Ny*cos(\az)*cos(\el)+\Nz*sin(\el)
%! affiche {$\vec n\,(\num[precision=1]{\Nx}\,;\,\num[precision=1]{\Ny}\,;\,\num[precision=1]{\Nz})$}
%! mission {Un plan horizontal} : abs(\Nlat)>89
%! mission {Un plan vertical} : \Nlat==0
%! mission {$\vec n$ colinéaire à $\vec j$} : abs(\Ny)>1.999
\begin{scope}[3d view={\az}{\el}]
\foreach \n/\p/\q in {P/1/1,Q/-1/1,R/-1/-1,S/1/-1} \coordinate (\n) at ({1.75*(-\p*sin(\Nlon)-\q*sin(\Nlat)*cos(\Nlon))},{1.75*(\p*cos(\Nlon)-\q*sin(\Nlat)*sin(\Nlon))},{1.75*\q*cos(\Nlat)});
\draw[gray!70,->] (0,0,0) -- (2.7,0,0) node[right] {$x$}; \draw[gray!70,->] (0,0,0) -- (0,2.7,0) node[right] {$y$}; \draw[gray!70,->] (0,0,0) -- (0,0,2.5) node[left] {$z$};
\draw[->,orange,line width=3pt] (0,0,0) -- ({.93*\Nx},{.93*\Ny},{.93*\Nz});
\filldraw[fill=blue!25,fill opacity=.72,draw=blue,line width=1.8pt,line join=round] (P) -- (Q) -- (R) -- (S) -- cycle;
\coordinate (A) at (0,0,0); \coordinate (T) at (\Nx,\Ny,\Nz);
\foreach \n in {P,Q,R,S} \draw[->,blue!70,line width=1.4pt] (A) -- ($(A)!.62!(\n)$);
\draw[->,orange,line width=3pt,opacity={\s>0 ? 1 : 0}] (0,0,0) -- ({.93*\Nx},{.93*\Ny},{.93*\Nz});
\end{scope}
\fill (A) circle (.08); \node[below=6pt] at (A) {$A$}; \node[orange,above=7pt] at (T) {$\vec n$};
```

=== equation
## Trouver une équation

Un point $M$ est dans le plan exactement quand $\overrightarrow{AM}$ est orthogonal à $\vec n$. Il reste à écrire que le produit scalaire est nul.

::: Propriété
Le plan passant par $A$ et de vecteur normal $\vec n(a\,;b\,;c)$ a une équation de la forme $ax+by+cz+d=0$.
Réciproquement, $ax+by+cz+d=0$, avec $(a\,;b\,;c)\neq(0\,;0\,;0)$, est un plan de vecteur normal $\vec n(a\,;b\,;c)$.
:::

Prenons $A(1\,;2\,;-1)$ et $\vec n(2\,;-1\,;3)$.

- $\vec n\cdot\overrightarrow{AM}=0$ s’écrit $2(x-1)-(y-2)+3(z+1)=0$.
- On développe : $2x-y+3z+d=0$, avec $d=$ [[=3]].

Un vecteur normal au plan $x-4z+7=0$ est [[$(1\,;0\,;-4)$|$(1\,;-4\,;7)$::$7$ n’est pas une coordonnée du vecteur.|$(1\,;-4\,;0)$::Il n’y a pas de $y$ dans l’équation.]].

=== tester
## Tester un point

Pour savoir si un point est dans le plan, on remplace $x$, $y$ et $z$ par ses coordonnées. Si le résultat est nul, le point y est.

Le signe donne même le côté. D’un côté du plan, le nombre est positif ; de l’autre, il est négatif.

Le plan dessiné a pour équation $x+2y+2z-6=0$. Le point $O$ donne [[=-6]] : il est du côté négatif.

```tikz tester
%! rotation az=122 el=20 autour (2.2,1.4,1.7)
%! vue -4.2:4.2 -3.25:3.25
%! description {Un point que l’on déplace autour d’un plan}
%! curseur h = 1 [0:3:1] {$z$}
%! point M = (4,3) dans 0:6 0:3 pas 1 espace {\h}
%! montre M -- (.8,.5)
%! calcule p = \Mx+2*\My+2*\h-6
%! calcule c = \p==0 ? 100 : 0
%! affiche {$x+2y+2z-6=\num{\p}$}
%! mission {$M$ dans le plan, à la hauteur $2$} : \p==0 && \h==2
%! mission {$M$ dans le plan, à la hauteur $1$} : \p==0 && \h==1
%! mission {$M$ du côté de $O$} : \p<0
\colorlet{teinte}{orange!\c!blue}
\begin{scope}[3d view={\az}{\el}]
\axesespace{6.8,3.9,3.7}
\draw[gray,dashed] (\Mx,0,0) -- (\Mx,\My,0) -- (0,\My,0);
\ifnum\p<0 \draw[teinte,line width=1.8pt] (\Mx,\My,0) -- (\Mx,\My,\h); \fi
\filldraw[fill=teinte!30,fill opacity=.6,draw=teinte,line width=1.8pt,line join=round] (6,0,0) -- (0,3,0) -- (0,0,3) -- cycle;
\ifnum\p<0 \else \draw[teinte,line width=1.8pt] (\Mx,\My,0) -- (\Mx,\My,\h); \fi
\coordinate (M) at (\Mx,\My,\h); \coordinate (O) at (0,0,0);
\end{scope}
\node[above left] at (O) {$O$}; \node[blue,above=7pt] at (M) {$M$};
```

=== traces
## Dessiner un plan

Trois points suffisent pour dessiner un plan. Les plus faciles à trouver sont sur les axes.

::: Méthode
Point sur l’axe des abscisses : remplacer $y$ et $z$ par $0$.
Point sur l’axe des ordonnées : remplacer $x$ et $z$ par $0$.
Point sur l’axe des cotes : remplacer $x$ et $y$ par $0$.
:::

Le plan $2x+3y+4z-12=0$ coupe les axes en $x=$ [[=6]], puis en $y=$ [[=4]] et enfin en $z=$ [[=3]].

Faites glisser les trois points sur les axes pour obtenir les plans demandés.

```tikz axes
%! rotation az=122 el=22 autour (1.4,1.4,2.1)
%! vue -3.85:3.85 -3.3:3.3
%! description {Un plan tenu par trois points mobiles sur les axes}
%! point P = (3) dans 1:4 pas 1 espace {\t}{0}{0}
%! point Q = (2) dans 1:4 pas 1 espace {0}{\t}{0}
%! point R = (2) dans 1:4 pas 1 espace {0}{0}{\t}
%! montre R -- (0,.93)
%! affiche {$\dfrac{x}{\num{\Px}}+\dfrac{y}{\num{\Qy}}+\dfrac{z}{\num{\Rz}}=1$}
%! mission {Plan $x+y+z=3$} : \Px==3 && \Qy==3 && \Rz==3
%! mission {Plan $2x+y+z=4$} : \Px==2 && \Qy==4 && \Rz==4
\begin{scope}[3d view={\az}{\el}]
\axesespace{4.6,4.6,4.5}
\foreach \k in {1,...,4} \draw[gray] (\k,-.09,0) -- (\k,.09,0) (-.09,\k,0) -- (.09,\k,0) (-.07,.07,\k) -- (.07,-.07,\k);
\filldraw[fill=blue!28,fill opacity=.6,draw=blue,line width=2pt,line join=round] (\Px,0,0) -- (0,\Qy,0) -- (0,0,\Rz) -- cycle;
\end{scope}
```

=== positions
## Plans parallèles, plans perpendiculaires

Comparer deux plans revient à comparer leurs vecteurs normaux.

::: Propriété
$(P)$ et $(P')$ sont parallèles si et seulement si $\vec n$ et $\vec{n'}$ sont colinéaires.
$(P)$ et $(P')$ sont perpendiculaires si et seulement si $\vec n\cdot\vec{n'}=0$.
Deux plans non parallèles se coupent suivant une droite.
:::

Partons du plan $(P):2x-y+3z-1=0$.

- Le plan $-4x+2y-6z+5=0$ lui est [[parallèle|perpendiculaire|sécant, sans être perpendiculaire]].
- Le plan $x+5y+z=0$ lui est [[perpendiculaire|parallèle|sécant, sans être perpendiculaire]].

```tikz deux
%! rotation az=24 el=20 autour (0,0,.6)
%! vue -2.9:2.9 -2.6:2.6
%! description {Deux plans, leurs vecteurs normaux et leur droite commune}
%! curseur t = 30 [0:90:15] {Inclinaison}
%! affiche {Plans parallèles} si \t==0
%! affiche {Plans sécants} si \t>0 && \t<90
%! affiche {Plans perpendiculaires} si \t==90
%! mission {Plans parallèles} : \t==0
%! mission {Plans perpendiculaires} : \t==90
\pgfmathsetmacro{\c}{cos(\t)}\pgfmathsetmacro{\s}{sin(\t)}
\begin{scope}[3d view={\az}{\el}]
\filldraw[fill=gray!18,fill opacity=.75,draw=gray,line width=1.4pt] (-2.3,-1.6,0) -- (2.3,-1.6,0) -- (2.3,1.6,0) -- (-2.3,1.6,0) -- cycle;
\filldraw[fill=blue!25,fill opacity=.65,draw=blue,line width=1.8pt] ({1.9*\c},-1.6,{.9-1.9*\s}) -- ({1.9*\c},1.6,{.9-1.9*\s}) -- ({-1.9*\c},1.6,{.9+1.9*\s}) -- ({-1.9*\c},-1.6,{.9+1.9*\s}) -- cycle;
\ifnum\t>29 \pgfmathsetmacro{\k}{.9*\c/\s} \draw[orange,line width=3.2pt] (\k,-1.6,0) -- (\k,1.6,0); \fi
\draw[->,line width=2.4pt] (-1.9,-1,0) -- (-1.9,-1,1.1); \draw[->,blue,line width=2.4pt] (0,0,.9) -- ({1.2*\s},0,{.9+1.2*\c});
\coordinate (N) at (-1.9,-1,1.1); \coordinate (M) at ({1.2*\s},0,{.9+1.2*\c});
\end{scope}
\node[left=2pt] at (N) {$\vec n$}; \node[blue,above right=2pt] at (M) {$\vec{n'}$};
```

=== ensemble
## Produit scalaire constant

On fixe un point $A$, un vecteur $\vec u$ non nul et un réel $k$. Cherchons les points $M$ tels que $\vec u\cdot\overrightarrow{AM}=k$.

::: Propriété
L’ensemble des points $M$ tels que $\vec u\cdot\overrightarrow{AM}=k$ est un plan de vecteur normal $\vec u$.
Pour $k=0$, ce plan passe par $A$.
:::

Quand $k$ change, le plan glisse le long de $\vec u$ sans tourner.

Avec $A(1\,;0\,;2)$, $\vec u(1\,;2\,;-1)$ et $k=3$, on a $(x-1)+2y-(z-2)=3$. L’équation est $x+2y-z+d=0$, avec $d=$ [[=-2]].

```tikz glisse
%! rotation az=70 el=18 autour (.3,.3,.3)
%! vue -3:3 -2.7:2.7
%! description {Un plan qui glisse le long d’un vecteur}
%! curseur k = 2 [-3:6:1] {$k$}
%! calcule q = \k/3
%! affiche {$x+y+z=\num{\k}$}
%! mission {Le plan passe par $A{.}$} : \k==0
%! mission {Le plan passe par $B(1\,;1\,;1){.}$} : \k==3
\begin{scope}[3d view={\az}{\el}]
\draw[gray!60,line width=1.2pt] (-1.4,-1.4,-1.4) -- (2.2,2.2,2.2);
\draw[->,orange,line width=3pt] (0,0,0) -- (1,1,1);
\foreach \n/\p/\r in {P/1/1,Q/-1/1,R/-1/-1,S/1/-1} \coordinate (\n) at ({\q+1.1*\p+.62*\r},{\q-1.1*\p+.62*\r},{\q-1.24*\r});
\filldraw[fill=blue!25,fill opacity=.6,draw=blue,line width=1.8pt] (P) -- (Q) -- (R) -- (S) -- cycle;
\coordinate (A) at (0,0,0); \coordinate (B) at (1,1,1); \coordinate (I) at (\q,\q,\q);
\end{scope}
\fill (A) circle (.08) (B) circle (.08); \fill[blue] (I) circle (.07); \node[left=4pt] at (A) {$A$}; \node[below right=2pt] at (B) {$B$};
```

=== mediateur
## Plan médiateur

Deux antennes $A$ et $B$ émettent un signal. Où se placer pour être à la même distance des deux ?

Cherchez au sol des positions où $MA=MB$. Elles dessinent une droite, trace d’un plan.

::: Propriété
L’ensemble des points $M$ tels que $MA=MB$ est le **plan médiateur** de $[AB]$.
Il passe par le milieu de $[AB]$ et admet $\overrightarrow{AB}$ pour vecteur normal.
:::

Avec $A(1\,;0\,;2)$ et $B(3\,;4\,;0)$, le milieu est $I(2\,;2\,;1)$ et $\overrightarrow{AB}\,(2\,;4\,;-2)$. Le plan médiateur a pour équation [[$x+2y-z-5=0$|$x+2y-z=0$::Il doit passer par $I$.|$2x+2y+z-5=0$::Le vecteur normal est $\overrightarrow{AB}$, pas $I$.]].

```tikz antennes
%! rotation az=62 el=22 autour (0,0,.8)
%! vue -3.1:3.1 -2.5:2.5
%! description {Deux antennes et un point du sol dont on compare les distances}
%! point M = (1,1) dans -2:2 -2:2 pas 1 espace {0}
%! montre M -- (.3,-.5)
%! calcule a = sqrt(\Mx*\Mx+(\My+2)*(\My+2)+2.56)
%! calcule b = sqrt(\Mx*\Mx+(\My-2)*(\My-2)+2.56)
%! calcule e = \My==0 ? 1 : 0
%! affiche {$MA\approx\num[precision=2]{\a}$ \quad $MB\approx\num[precision=2]{\b}$} si \My!=0
%! affiche {$MA=MB$} si \My==0
%! mission {$MA=MB$, avec $x=2$} : \My==0 && \Mx==2
%! mission {$MA=MB$, avec $x=-1$} : \My==0 && \Mx==-1
\begin{scope}[3d view={\az}{\el}]
\foreach \k in {-2,...,2} \draw[gray!30] (\k,-2,0) -- (\k,2,0) (-2,\k,0) -- (2,\k,0);
\filldraw[fill=blue!25,fill opacity={.08+.5*\e},draw=blue,draw opacity={.15+.85*\e},line width=1.6pt] (-2,0,0) -- (2,0,0) -- (2,0,2.3) -- (-2,0,2.3) -- cycle;
\foreach \n/\y in {A/-2,B/2} { \draw[black!60,line width=3pt] (0,\y,0) -- (0,\y,1.6); \coordinate (\n) at (0,\y,1.6); }
\draw[orange,line width=2.4pt] (\Mx,\My,0) -- (A) (\Mx,\My,0) -- (B);
\coordinate (M) at (\Mx,\My,0);
\end{scope}
\foreach \n in {A,B} { \draw[orange!70,line width=1.4pt] (\n) circle (.18); \fill[orange] (\n) circle (.1); \node[above=6pt] at (\n) {$\n$}; }
\node[blue,below=7pt] at (M) {$M$};
```

=== exercices
## À vous de calculer

- Le plan passant par $A(2\,;0\,;1)$ et de vecteur normal $\vec n(1\,;-3\,;2)$ a pour équation $x-3y+2z+d=0$, avec $d=$ [[=-4]].
- Le plan passant par $B(1\,;1\,;3)$ et parallèle à $x-2y+z+5=0$ a pour équation [[$x-2y+z-2=0$|$x-2y+z+2=0$::Remplacez $x$, $y$ et $z$ par les coordonnées de $B$.|$x+y+3z=0$]].
- Le point $C(4\,;1\,;0)$ est-il dans ce dernier plan ? [[Oui|Non::$4-2+0-2=0$.]]
- Le plan $z=5$ est parallèle au plan [[$(O\,;\vec i,\vec j)$|$(O\,;\vec i,\vec k)$|$(O\,;\vec j,\vec k)$]].

=== bilan
## L’essentiel

::: Équation $ax+by+cz+d=0$
Vecteur normal : $\vec n(a\,;b\,;c)$.
Trouver $d$ : remplacer $x$, $y$ et $z$ par les coordonnées d’un point du plan.
Plans parallèles : $\vec n$ et $\vec{n'}$ colinéaires.
Plans perpendiculaires : $\vec n\cdot\vec{n'}=0$.
Plan médiateur de $[AB]$ : il passe par le milieu, avec $\overrightarrow{AB}$ pour vecteur normal.
:::
