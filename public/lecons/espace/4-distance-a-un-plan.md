# Distance d’un point à un plan

```tikz couverture
%! rotation az=28 el=20 autour (0,0,.9)
%! vue -2.8:2.8 -2.2:2.2
%! description {Un point flotte au-dessus d’un plan, relié à lui par un fil perpendiculaire}
%! etat a=0
%! derive a=40
%! depart
\pgfmathsetmacro{\h}{1.7+.55*sin(\a)}
\begin{scope}[3d view={\az}{\el}]
\filldraw[fill=blue!14,draw=blue,line width=2pt] (-2,-1.7,0) -- (2,-1.7,0) -- (2,1.7,0) -- (-2,1.7,0) -- cycle;
\foreach \k in {.45,.9,1.35} \draw[blue!45,line width=1.3pt] plot[domain=0:360,samples=50] ({\k*(.8+.12*\h)*cos(\x)},{\k*(.8+.12*\h)*sin(\x)},0);
\draw[orange,line width=3.6pt] (0,0,0) -- (0,0,\h); \fill[orange] (0,0,0) circle (3.6pt);
\coordinate (A) at (0,0,\h);
\end{scope}
\fill[blue] (A) circle (.2); \fill[white] (A) ++(-.06,.06) circle (.05);
```

=== court
## Le plus court trajet

D’un point $A$, on veut rejoindre un plan incliné en parcourant le moins de distance possible.

Tirez $M$ sur le plan. Essayez d’abord juste au-dessous de $A$, puis cherchez mieux.

::: Définition
La **distance** de $A$ au plan $(P)$ est la plus petite des longueurs $AM$, quand $M$ parcourt $(P)$.
Elle est atteinte au point $H$ tel que $(AH)$ est perpendiculaire à $(P)$. Le point $H$ est le **projeté orthogonal** de $A$.
:::

La raison tient en une ligne : si $M\neq H$, alors $AM^2=AH^2+HM^2$, donc $AM>AH$.

À la verticale de $A$, on trouve $AM=3$. Le trajet perpendiculaire est [[plus court|plus long|de même longueur]].

```tikz fil
%! rotation az=58 el=18 autour (0,0,1.3)
%! vue -3.1:3.1 -2.9:2.9
%! description {Un point au-dessus d’un plan incliné, relié à un point mobile du plan}
%! point M = (-1,1) dans -2:2 -2:2 pas .5 espace {1-.5*\x-.5*\y}
%! montre M -- (1,.4)
%! calcule d = sqrt((\Mx-1)^2+(\My-1)^2+(\Mz-3)^2)
%! calcule k = \Mx==0 && \My==0
%! affiche {$AM\approx\num[precision=2]{\d}$} si \d>3.001 || \d<2.999
%! affiche {$AM=3$} si \d<3.001 && \d>2.999
%! mission {Placez $M$ juste au-dessous de $A{.}$} : \Mx==1 && \My==1
%! mission {Trouvez le trajet le plus court.} : \k==1
\begin{scope}[3d view={\az}{\el}]
\filldraw[fill=blue!18,fill opacity=.85,draw=blue,line width=1.8pt] (-2,-2,3) -- (2,-2,1) -- (2,2,-1) -- (-2,2,1) -- cycle;
\foreach \k in {-1,0,1} \draw[blue!22] (\k,-2,{2-.5*\k}) -- (\k,2,{-.5*\k}) (-2,\k,{2-.5*\k}) -- (2,\k,{-.5*\k});
\draw[gray,dashed] (1,1,3) -- (1,1,0);
\draw[orange,line width=3pt] (1,1,3) -- (\Mx,\My,\Mz);
\ifnum\k=1 \draw[violet,line width=1.8pt] (.204,-.204,1) -- (.324,-.084,1.24) -- (.12,.12,1.24); \fi
\coordinate (A) at (1,1,3); \coordinate (M) at (\Mx,\My,\Mz);
\end{scope}
\fill (A) circle (.09); \node[above=4pt] at (A) {$A$}; \node[blue,below=8pt] at (M) {$\ifnum\k=1 H\else M\fi$};
```

=== formule
## Une formule pour la distance

Soit $(P):ax+by+cz+d=0$ et $M$ un point de $(P)$. L’ombre de $\overrightarrow{MA}$ sur la direction de $\vec n$ a pour longueur $AH$.

- Le produit scalaire donne $\lvert\vec n\cdot\overrightarrow{MA}\rvert=\lVert\vec n\rVert\times AH$.
- En développant, $\vec n\cdot\overrightarrow{MA}=ax_A+by_A+cz_A+d$.

::: Propriété
$d(A,(P))=\dfrac{\lvert ax_A+by_A+cz_A+d\rvert}{\sqrt{a^2+b^2+c^2}}$.
:::

Reprenons $A(1\,;1\,;3)$ et le plan incliné, d’équation $x+y+2z-2=0$.

- En haut : $\lvert1+1+6-2\rvert=$ [[=6]].
- En bas : $\sqrt{1+1+4}=$ [[$\sqrt6$|$6$|$2$]].
- La distance vaut $\dfrac{6}{\sqrt6}=$ [[$\sqrt6$|$6$|$1$]], soit environ $2{,}45$.

=== essayer
## Lire la distance dans l’équation

Ici $(P):x+2y+2z-3=0$ et $\sqrt{1+4+4}=3$. On divise donc par $3$.

Déplacez $A$ : seul le numérateur change.

Le point $(3\,;0\,;0)$ est à la distance [[=0]] : il est dans le plan.

```tikz numerateur
%! rotation az=128 el=18 autour (1.5,1.5,1.2)
%! vue -3.5:3.5 -3.05:3.05
%! description {Un point mobile et son projeté sur un plan}
%! curseur h = 1 [0:3:1] {$z$}
%! point A = (2,2) dans 0:3 0:3 pas 1 couleur orange espace {\h}
%! montre A -- (.5,.4)
%! calcule n = \Ax+2*\Ay+2*\h-3
%! calcule k = \n/9
%! affiche {$d=\dfrac{\lvert\num{\n}\rvert}{3}=\num[precision=2]{abs(\n)/3}$} si mod(abs(\n),3)==0
%! affiche {$d=\dfrac{\lvert\num{\n}\rvert}{3}\approx\num[precision=2]{abs(\n)/3}$} si mod(abs(\n),3)!=0
%! mission {À la distance $2$} : \n==6
%! mission {À la distance $1$, à la hauteur $0$} : abs(\n)==3 && \h==0
\begin{scope}[3d view={\az}{\el}]
\draw[gray,->] (0,0,0) -- (3.8,0,0) node[below] {$x$}; \draw[gray,->] (0,0,0) -- (0,3.8,0) node[right] {$y$}; \draw[gray,->] (0,0,0) -- (0,0,3.4) node[right] {$z$};
\foreach \k in {1,2,3} \draw[gray!30] (\k,0,0) -- (\k,3,0) (0,\k,0) -- (3,\k,0);
\filldraw[fill=blue!22,fill opacity=.7,draw=blue,line width=1.8pt] (3.27,1.13,-1.13) -- (3.27,-1.27,1.27) -- (-.8,-.13,2.03) -- (-.8,2.27,-.37) -- cycle;
\draw[gray,dashed] (\Ax,\Ay,0) -- (\Ax,\Ay,\h);
\draw[orange,line width=3pt] (\Ax,\Ay,\h) -- ({\Ax-\k},{\Ay-2*\k},{\h-2*\k});
\coordinate (A) at (\Ax,\Ay,\h); \coordinate (H) at ({\Ax-\k},{\Ay-2*\k},{\h-2*\k});
\end{scope}
\ifnum\n=0 \else \fill[blue] (H) circle (.08); \node[blue,below left=3pt] at (H) {$H$}; \fi \node[orange,above=7pt] at (A) {$A$};
```

=== paralleles
## Distance entre deux plans parallèles

Entre deux plans parallèles, l’écart est le même partout. On choisit un point de l’un, puis on calcule sa distance à l’autre.

::: Propriété
Si $(P):ax+by+cz+d=0$ et $(P'):ax+by+cz+d'=0$, leur distance vaut $\dfrac{\lvert d-d'\rvert}{\sqrt{a^2+b^2+c^2}}$.
:::

- Entre $x+2y+2z-3=0$ et $x+2y+2z+6=0$ : $\dfrac{9}{3}=$ [[=3]].
- Entre $x+y+z-1=0$ et $2x+2y+2z+4=0$ : on divise d’abord la seconde équation par $2$. La distance est [[$\sqrt3$|$\dfrac{5}{\sqrt3}$::Les coefficients doivent être les mêmes.|$3$]].

```tikz ecart
%! rotation az=84 el=16 autour (.3,.6,.6)
%! vue -3:3 -2.8:2.8
%! description {Deux plans parallèles dont on règle l’écart}
%! curseur k = 2 [-3:6:1] {$k$}
%! calcule q = \k/9
%! affiche {$x+2y+2z=0$ et $x+2y+2z=\num{\k}$}
%! mission {Écart de $2$} : \k==6
%! mission {Écart de $1$} : abs(\k)==3
\begin{scope}[3d view={\az}{\el}]
\foreach \n/\p/\r in {P/1/1,Q/-1/1,R/-1/-1,S/1/-1} { \coordinate (\n) at ({1.41*\r},{1.06*\p-.35*\r},{-1.06*\p-.35*\r}); \coordinate (\n') at ({\q+1.41*\r},{2*\q+1.06*\p-.35*\r},{2*\q-1.06*\p-.35*\r}); }
\filldraw[fill=gray!22,fill opacity=.75,draw=gray,line width=1.5pt] (P) -- (Q) -- (R) -- (S) -- cycle;
\draw[orange,line width=3.2pt] (0,0,0) -- (\q,{2*\q},{2*\q});
\filldraw[fill=blue!25,fill opacity=.55,draw=blue,line width=1.8pt] (P') -- (Q') -- (R') -- (S') -- cycle;
\coordinate (O) at (0,0,0); \coordinate (I) at (\q,{2*\q},{2*\q});
\end{scope}
\fill (O) circle (.07); \fill[blue] (I) circle (.07);
```

=== chercher
## Points à une distance donnée

Quels points de l’axe des cotes sont à la distance $2$ du plan $2x-y+2z-4=0$ ?

Un point de cet axe s’écrit $M(0\,;0\,;z)$. La condition devient $\dfrac{\lvert2z-4\rvert}{3}=2$, donc $\lvert2z-4\rvert=6$.

- Premier cas : $2z-4=6$, donc $z=$ [[=5]].
- Second cas : $2z-4=-6$, donc $z=$ [[=-1]].

Il y a une solution de chaque côté du plan. Retrouvez-les sur la figure.

```tikz axe
%! rotation az=-16 el=16 autour (0,0,2)
%! vue -3.4:3.4 -4.05:4.05
%! description {Un point mobile sur un axe vertical qui traverse un plan}
%! point M = (3) dans -1.5:5.5 pas .5 couleur orange espace {0}{0}{\t}
%! montre M -- (0,.9)
%! calcule n = 2*\Mz-4
%! calcule q = \n/9
%! affiche {$z=\num{\Mz}$ \quad $d\approx\num[precision=2]{abs(\n)/3}$} si abs(\n)!=6
%! affiche {$z=\num{\Mz}$ \quad $d=2$} si abs(\n)==6
%! mission {$d=2$, au-dessus du plan} : \n==6
%! mission {$d=2$, au-dessous du plan} : \n==-6
\begin{scope}[3d view={\az}{\el}]
\draw[gray,line width=1.2pt] (0,0,-1.9) -- (0,0,2);
\ifdim\n pt<0pt \draw[orange,line width=3pt] (0,0,\Mz) -- ({-2*\q},\q,{\Mz-2*\q}); \fi
\filldraw[fill=blue!22,fill opacity=.75,draw=blue,line width=1.8pt] (-.97,1.94,3.94) -- (-2.13,-.39,3.94) -- (.97,-1.94,.06) -- (2.13,.39,.06) -- cycle;
\draw[gray,line width=1.2pt,->] (0,0,2) -- (0,0,5.9) node[right] {$z$};
\ifdim\n pt>0pt \draw[orange,line width=3pt] (0,0,\Mz) -- ({-2*\q},\q,{\Mz-2*\q}); \fi
\coordinate (H) at ({-2*\q},\q,{\Mz-2*\q}); \coordinate (M) at (0,0,\Mz);
\end{scope}
\fill[blue] (H) circle (.08); \node[orange,right=8pt] at (M) {$M$};
```

=== exercices
## À vous de calculer

- La distance de $O$ au plan $2x-y+2z-9=0$ est [[=3]].
- La distance de $A(1\,;2\,;3)$ au plan $2x+2y-z+9=0$ est [[=4]].
- La distance entre les plans $3x+4z-5=0$ et $3x+4z+10=0$ est [[=3]].
- Le point $B(1\,;1\,;1)$ est à la distance $0$ du plan $x+y+z-3=0$. Il est [[dans le plan|au-dessus du plan|sur l’axe des cotes]].

=== bilan
## L’essentiel

::: Distance de $A$ au plan $(P):ax+by+cz+d=0$
C’est la longueur $AH$, où $H$ est le projeté orthogonal de $A$.
Formule : $d(A,(P))=\dfrac{\lvert ax_A+by_A+cz_A+d\rvert}{\sqrt{a^2+b^2+c^2}}$.
Plans parallèles : distance d’un point de l’un à l’autre plan.
:::
