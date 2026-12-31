# Sphère, plan et droite

```tikz couverture
%! rotation az=28 el=22
%! vue -2.8:2.8 -2.3:2.3
%! description {Un plan monte et descend à travers une boule}
%! etat a=0
%! derive a=45
%! depart
\pgfmathsetmacro{\h}{1.15*sin(\a)}
\begin{scope}[3d view={\az}{\el}]
\solide[rayon=1.8,fill=blue!14,fill opacity=.7,coupe={(0,0,1):\h},style coupe={draw=orange,fill=orange!30,line width=3.4pt}]{sphere}
\draw[blue!55,line width=1.8pt] (-2,-1.9,\h) -- (2,-1.9,\h) -- (2,1.9,\h) -- (-2,1.9,\h) -- cycle;
\end{scope}
```

=== trancher
## Trancher une boule

Coupez une orange : la tranche est ronde. Plus on coupe loin du centre, plus elle est petite.

On note $d$ la distance du centre $\Omega$ au plan $(P)$, et $H$ le projeté de $\Omega$ sur $(P)$.

::: Propriété
Si $d<R$ : $(P)$ coupe la sphère suivant le cercle de centre $H$ et de rayon $r=\sqrt{R^2-d^2}$.
Si $d=R$ : $(P)$ est **tangent** à la sphère en $H$.
Si $d>R$ : $(P)$ ne coupe pas la sphère.
:::

Le rayon vient du triangle $\Omega HM$, rectangle en $H$ : $d^2+r^2=R^2$.

Ici $R=5$. Pour $d=3$, le rayon de la tranche est $\sqrt{25-9}=$ [[=4]].

```tikz tranche
%! rotation az=28 el=20 autour (0,0,.35)
%! vue -3.3:3.3 -3.15:3.15
%! description {Un plan qui s’éloigne du centre d’une sphère}
%! curseur d = 2 [0:6:1] {$d$}
%! calcule k = 25-\d*\d
%! affiche {$r=\sqrt{25-\num{\d}^2}\approx\num[precision=2]{sqrt(max(0,\k))}$} si \k>0 && \d!=0 && \d!=3 && \d!=4
%! affiche {$r=\sqrt{25-\num{\d}^2}=\num{sqrt(max(0,\k))}$} si \d==0 || \d==3 || \d==4
%! affiche {$d=R$ : le plan est tangent.} si \k==0
%! affiche {$d>R$ : aucun point commun.} si \k<0
%! mission {Un cercle de rayon $3$} : \d==4
%! mission {Le plus grand cercle} : \d==0
%! mission {Un plan tangent} : \d==5
%! mission {Aucun point commun} : \d==6
\pgfmathsetmacro{\h}{\d/2}\pgfmathsetmacro{\r}{sqrt(max(0,\k))/2}
\begin{scope}[3d view={\az}{\el}]
\solide[rayon=2.5,fill=blue!11,fill opacity=.6,cachees=none]{sphere}
\filldraw[fill=gray!30,fill opacity=.35,draw=gray!80,line width=1.3pt] (-2.4,-2.3,\h) -- (2.4,-2.3,\h) -- (2.4,2.3,\h) -- (-2.4,2.3,\h) -- cycle;
\ifnum\k>0 \filldraw[fill=orange!35,fill opacity=.45,draw=orange,line width=2.6pt] (0,0,\h) circle (\r); \draw[orange,line width=2.4pt] (0,0,\h) -- (\r,0,\h); \draw[violet,line width=2.4pt] (0,0,0) -- (\r,0,\h); \fi
\ifnum\d>0 \draw[blue,line width=2.8pt] (0,0,0) -- (0,0,\h); \fi
\coordinate (O) at (0,0,0); \coordinate (H) at (0,0,\h); \coordinate (M) at (\r,0,\h); \coordinate (S) at ({.6*\r},0,{.42*\h});
\end{scope}
\fill (O) circle (.08); \node[left=4pt] at (O) {$\Omega$};
\ifnum\d>0 \fill[blue] (H) circle (.08); \node[blue,above left=2pt] at (H) {$H$}; \fi
\ifnum\k>0 \fill[orange] (M) circle (.08); \node[orange,right=5pt] at (M) {$M$}; \fi
```

=== cercle
## Centre et rayon de la section

Soit $(S)$ la sphère de centre $\Omega(1\,;2\,;-1)$ et de rayon $5$, et $(P):2x-2y+z-6=0$.

- $d(\Omega,(P))=\dfrac{\lvert2-4-1-6\rvert}{3}=$ [[=3]]. Comme $3<5$, la section est un cercle.
- Son rayon est $\sqrt{25-9}=$ [[=4]].
- La droite passant par $\Omega$ et dirigée par $\vec n$ : $x=1+2t$, $y=2-2t$, $z=-1+t$.
- Dans l’équation de $(P)$ : $9t-9=0$, donc $t=$ [[=1]].
- Le centre du cercle est $H$ [[$(3\,;0\,;0)$|$(1\,;2\,;-1)$::C’est le centre de la sphère.|$(2\,;-2\,;1)$::Ce sont les coordonnées de $\vec n$.]].

::: Méthode
Calculer $d(\Omega,(P))$ et la comparer à $R$.
Calculer $r=\sqrt{R^2-d^2}$.
Trouver $H$ sur la droite passant par $\Omega$ et perpendiculaire à $(P)$.
:::

=== tangent
## Plan tangent en un point

Un ballon posé sur le sol le touche en un seul point $A$. Le rayon $[\Omega A]$ est alors perpendiculaire au sol.

::: Propriété
En un point $A$ de la sphère, il y a un seul plan tangent.
C’est le plan passant par $A$ et de vecteur normal $\overrightarrow{\Omega A}$.
:::

La sphère de centre $\Omega(1\,;0\,;2)$ et de rayon $3$ passe par $A(3\,;1\,;4)$.

- $\overrightarrow{\Omega A}$ a pour coordonnées [[$(2\,;1\,;2)$|$(4\,;1\,;6)$::Il faut soustraire.|$(-2\,;-1\,;-2)$]].
- Le plan tangent en $A$ a pour équation $2x+y+2z+d=0$, avec $d=$ [[=-15]].

```tikz tangent
%! rotation az=30 el=18
%! vue -3.2:3.2 -3:3
%! description {Un plan qui touche une sphère en un point mobile}
%! point A = (0,30) pas 15 couleur orange espace sphere (0,0,0) 2
%! montre A -- (.4,-.6)
%! calcule s = \Ax*sin(\az)*cos(\el)-\Ay*cos(\az)*cos(\el)+\Az*sin(\el)
%! mission {Un plan tangent horizontal} : abs(\Alat)>89
%! mission {Un plan tangent vertical} : \Alat==0
\begin{scope}[3d view={\az}{\el}]
\foreach \n/\p/\q in {P/1/1,Q/-1/1,R/-1/-1,S/1/-1} \coordinate (\n) at ({\Ax+1.2*(-\p*sin(\Alon)-\q*sin(\Alat)*cos(\Alon))},{\Ay+1.2*(\p*cos(\Alon)-\q*sin(\Alat)*sin(\Alon))},{\Az+1.2*\q*cos(\Alat)});
\ifdim\s pt<0pt \filldraw[fill=orange!22,draw=orange,line width=1.8pt] (P) -- (Q) -- (R) -- (S) -- cycle; \fi
\solide[rayon=2,fill=blue!14,fill opacity=.8,cachees=none]{sphere}
\draw[blue,dashed,line width=2pt] (0,0,0) -- (\Ax,\Ay,\Az);
\ifdim\s pt<0pt \else \filldraw[fill=orange!30,fill opacity=.6,draw=orange,line width=1.8pt] (P) -- (Q) -- (R) -- (S) -- cycle; \fi
\draw[->,blue,line width=2.8pt] (\Ax,\Ay,\Az) -- ({1.45*\Ax},{1.45*\Ay},{1.45*\Az});
\coordinate (O) at (0,0,0); \coordinate (T) at (\Ax,\Ay,\Az);
\end{scope}
\fill[blue] (O) circle (.08); \node[blue,below=4pt] at (O) {$\Omega$}; \node[orange,below=8pt] at (T) {$A$};
```

=== fleche
## Sphère et droite

Une flèche peut traverser une boule, la frôler ou la manquer. L’équation en $t$ le dit.

::: Méthode
Remplacer $x$, $y$ et $z$ par leurs expressions en $t$ dans l’équation de la sphère.
Résoudre l’équation du second degré obtenue.
$\Delta>0$ : deux points. $\Delta=0$ : un point, la droite est tangente. $\Delta<0$ : aucun point.
:::

Ici la sphère est $x^2+y^2+z^2=4$ et la droite $x=t$, $y=0$, $z=h$.

Soit maintenant $(S):x^2+y^2+z^2=9$ et $(D)$ : $x=1+t$, $y=2$, $z=2-3t$.

- On obtient $10t^2-10t+9=9$, donc $t=0$ ou $t=$ [[=1]].
- Les points communs sont $(1\,;2\,;2)$ et [[$(2\,;2\,;-1)$|$(1\,;0\,;-3)$::C’est le vecteur directeur.|$(2\,;2\,;1)$]].

```tikz fleche
%! rotation az=24 el=16
%! vue -3.3:3.3 -2.7:2.9
%! description {Une droite horizontale qui monte à travers une sphère}
%! curseur h = .5 [0:2.5:.5] {$h$}
%! calcule k = 4-\h*\h
%! affiche {$t^2=4-\num{\h}^2=\num{\k}$}
%! mission {Deux points, avec $t^2=3$} : \k==3
%! mission {Une droite tangente} : \k==0
%! mission {Aucun point commun} : \k<0
\pgfmathsetmacro{\r}{sqrt(max(0,\k))}
\begin{scope}[3d view={\az}{\el}]
\solide[rayon=2,fill=blue!14,fill opacity=.55]{sphere}
\ifdim\k pt>0pt \draw[orange,line width=2.6pt] (-3.1,0,\h) -- (-\r,0,\h); \draw[orange,dashed,line width=1.8pt] (-\r,0,\h) -- (\r,0,\h); \draw[->,orange,line width=2.6pt] (\r,0,\h) -- (3.1,0,\h); \else \draw[->,orange,line width=2.6pt] (-3.1,0,\h) -- (3.1,0,\h); \fi
\coordinate (A) at (-\r,0,\h); \coordinate (B) at (\r,0,\h); \coordinate (O) at (0,0,0);
\end{scope}
\fill[blue] (O) circle (.06); \node[blue,below=3pt] at (O) {$O$};
\ifdim\k pt<0pt \else \fill (A) circle (.1) (B) circle (.1); \fi
```

=== exercices
## À vous de calculer

La sphère $(S)$ a pour centre $\Omega(0\,;1\,;2)$ et pour rayon $3$.

- Le plan $z=0$ est à la distance [[=2]] de $\Omega$. Il coupe $(S)$ suivant un cercle de rayon [[$\sqrt5$|$1$::$r^2=R^2-d^2$, et non $R-d$.|$\sqrt{13}$]].
- Le centre de ce cercle est [[$(0\,;1\,;0)$|$(0\,;1\,;2)$|$(0\,;0\,;0)$]].
- Le plan $2x+2y+z+5=0$ est, pour $(S)$, [[tangent|sécant|extérieur]].
- Le plan $x=4$ est, pour $(S)$, [[extérieur|tangent|sécant]].

=== bilan
## L’essentiel

::: Comparer $d$ et $R$
Plan : $d<R$ cercle, $d=R$ tangent, $d>R$ aucun point commun.
Cercle : rayon $\sqrt{R^2-d^2}$ et centre $H$, projeté de $\Omega$ sur le plan.
Plan tangent en $A$ : passe par $A$, vecteur normal $\overrightarrow{\Omega A}$.
Droite : remplacer dans l’équation de la sphère, puis lire le signe de $\Delta$.
:::
