# Droites de l’espace

```tikz couverture
%! rotation az=36 el=20 autour (0,0,.2)
%! vue -2.9:2.9 -2.3:2.3
%! description {Un rayon lumineux traverse un plan}
%! etat a=0
%! derive a=50
%! depart
\pgfmathsetmacro{\s}{-1.35*cos(\a)}
\begin{scope}[3d view={\az}{\el}]
\draw[orange!40,line width=2pt] (-1.6,-.9,-1.9) -- (0,0,0);
\ifdim\s pt<0pt \fill[orange] ({.94*\s},{.53*\s},{1.12*\s}) circle (6pt); \fi
\filldraw[fill=blue!20,fill opacity=.82,draw=blue,line width=2pt] (-1.9,-1.7,0) -- (1.9,-1.7,0) -- (1.9,1.7,0) -- (-1.9,1.7,0) -- cycle;
\draw[orange!55,line width=1.6pt] (0,0,0) circle (.34);
\draw[orange,line width=2.8pt] (0,0,0) -- (1.6,.9,1.9); \fill[orange] (0,0,0) circle (3.4pt);
\ifdim\s pt<0pt \else \fill[orange] ({.94*\s},{.53*\s},{1.12*\s}) circle (6pt); \fi
\end{scope}
```

=== parametre
## Représentation paramétrique

Un avion passe en $A$ et avance chaque seconde du même vecteur $\vec u$. Après $t$ secondes, il est en $M$ avec $\overrightarrow{AM}=t\,\vec u$.

::: Définition
La droite passant par $A(x_A\,;y_A\,;z_A)$ et dirigée par $\vec u(a\,;b\,;c)$ a pour **représentation paramétrique**
$\begin{cases}x=x_A+at\\y=y_A+bt\\z=z_A+ct\end{cases}\quad(t\in\mathbb R)$
Chaque valeur de $t$ donne un point de la droite.
:::

Ici $A(3\,;1\,;1)$ et $\vec u(-1\,;1\,;1)$. La valeur $t=-1$ donne le point placé juste avant $A$.

Pour $t=2$, l’abscisse vaut $3-2=$ [[=1]] et la cote vaut [[=3]].

```tikz avion
%! rotation az=118 el=20 autour (2,2,2.3)
%! vue -3.4:3.4 -3.3:3.3
%! description {Un point avance sur une droite de l’espace, avec son ombre au sol}
%! point M = (.5) dans -1:3 pas .5 espace {3-\t}{1+\t}{1+\t}
%! montre M -- (.6,.5)
%! affiche {$t=\num{\Mt}$ \quad $M\,(\num{\Mx}\,;\,\num{\My}\,;\,\num{\Mz})$}
%! mission {$M$ à l’instant $t=2$} : \Mt==2
%! mission {$M$ au sol} : \Mz==0
%! mission {$M$ dans le plan $x=0$} : \Mx==0
\begin{scope}[3d view={\az}{\el}]
\foreach \k in {0,...,4} \draw[gray!30] (\k,0,0) -- (\k,4,0) (0,\k,0) -- (4,\k,0);
\axesespace{4.6,4.6,4.4}
\draw[gray!70,dashed,line width=1.2pt] (4,0,0) -- (0,4,0); \draw[gray!70,dashed] (\Mx,\My,\Mz) -- (\Mx,\My,0);
\draw[blue,line width=2.2pt] (4,0,0) -- (0,4,4);
\draw[->,orange,line width=3.2pt] (3,1,1) -- (2.04,1.96,1.96);
\coordinate (A) at (3,1,1); \coordinate (U) at (2.5,1.5,1.5); \coordinate (M) at (\Mx,\My,\Mz);
\end{scope}
\fill (A) circle (.08); \node[above left=2pt] at (A) {$A$}; \node[orange,above left=2pt] at (U) {$\vec u$}; \node[blue,below right=5pt] at (M) {$M$};
```

=== appartenir
## Tester un point

Un point est sur la droite quand **la même** valeur de $t$ convient aux trois lignes.

Soit $(D)$ : $\begin{cases}x=1+2t\\y=2-t\\z=t\end{cases}$

- Pour $B(5\,;0\,;2)$ : la première ligne donne $t=2$, la deuxième $t=$ [[=2]], la troisième $t=2$. Donc $B$ est [[sur $(D)$|hors de $(D)$]].
- Pour $C(3\,;1\,;2)$ : la première donne $t=1$, la troisième $t=$ [[=2]]. Donc $C$ est [[hors de $(D)$|sur $(D)$]].

Un vecteur directeur se lit devant $t$ : ici $\vec u$ est [[$(2\,;-1\,;1)$|$(1\,;2\,;0)$::Ce sont les coordonnées du point obtenu pour $t=0$.|$(2\,;1\,;1)$::Devant $t$, dans la deuxième ligne, on lit $-1$.]].

=== percer
## Droite et plan

Un laser part vers un plan. Pour trouver le point touché, on remplace $x$, $y$ et $z$ par leurs expressions dans l’équation du plan.

::: Propriété
Soit $\vec u$ un vecteur directeur de $(D)$ et $\vec n$ un vecteur normal à $(P)$.
Si $\vec u\cdot\vec n\neq0$, alors $(D)$ coupe $(P)$ en un seul point.
Si $\vec u\cdot\vec n=0$, alors $(D)$ est parallèle à $(P)$, ou contenue dans $(P)$.
Si $\vec u$ et $\vec n$ sont colinéaires, alors $(D)$ est perpendiculaire à $(P)$.
:::

Le laser suit $x=3-t$, $y=2-t$, $z=2$. Le plan est $x+y+z-3=0$.

- On remplace : $(3-t)+(2-t)+2-3=0$, donc $4-2t=0$ et $t=$ [[=2]].
- Le point touché est [[$(1\,;0\,;2)$|$(3\,;2\,;2)$::C’est le point de départ, pour $t=0$.|$(2\,;1\,;2)$]].

```tikz laser
%! rotation az=100 el=20 autour (1.2,.7,1.6)
%! vue -3.4:3.4 -2.7:2.7
%! description {Un point avance sur un rayon laser jusqu’à un plan}
%! point M = (.5) dans 0:3 pas .5 couleur orange espace {3-\t}{2-\t}{2}
%! montre M -- (-.6,.45)
%! calcule p = 4-2*\Mt
%! affiche {$t=\num{\Mt}$ \quad $x+y+z-3=\num{\p}$}
%! mission {$M$ au point touché} : \p==0
%! mission {$M$ derrière le plan} : \p<0
\begin{scope}[3d view={\az}{\el}]
\axesespace{3.8,3.8,3.5}
\draw[orange!45,line width=2pt] (1,0,2) -- (-.4,-1.4,2);
\ifdim\p pt<0pt \fill[orange!80] (\Mx,\My,\Mz) circle (4pt); \fi
\filldraw[fill=blue!25,fill opacity=.78,draw=blue,line width=1.8pt,line join=round] (3,0,0) -- (0,3,0) -- (0,0,3) -- cycle;
\draw[orange,line width=3pt] (3.4,2.4,2) -- (1,0,2);
\ifdim\p pt=0pt \draw[orange,line width=1.6pt] (1,0,2) circle (9pt); \fi
\coordinate (M) at (\Mx,\My,\Mz);
\end{scope}
\node[orange,above=7pt] at (M) {$M$};
```

=== projeter
## Projeté orthogonal d’un point

Pour descendre de $A$ jusqu’au plan par le plus court trajet, on suit la direction de $\vec n$.

::: Méthode
Écrire la droite passant par $A$ et dirigée par $\vec n$.
Chercher son point commun $H$ avec le plan.
:::

Prenons $A(4\,;-1\,;3)$ et $(P):2x-y+2z+3=0$.

- La droite : $x=4+2t$, $y=-1-t$, $z=3+2t$.
- Dans l’équation : $18+9t=0$, donc $t=$ [[=-2]].
- Le projeté est $H$ [[$(0\,;1\,;-1)$|$(8\,;-3\,;7)$::Remplacez $t$ par $-2$, pas par $2$.|$(2\,;0\,;1)$]].
- La distance $AH$ vaut $2\lVert\vec n\rVert=$ [[=6]]. La formule donne aussi $\dfrac{18}{3}=6$.

```tikz projete
%! rotation az=-14 el=18 autour (1.7,.1,.5)
%! vue -3.65:3.65 -3.1:3.1
%! description {Un point descend vers un plan en suivant la direction normale}
%! point M = (0) dans -2.5:0 pas .5 couleur orange espace {4+2*\t}{-1-\t}{3+2*\t}
%! montre M -- (-1,-.9)
%! calcule p = 18+9*\Mt
%! affiche {$t=\num{\Mt}$ \quad $2x-y+2z+3=\num{\p}$}
%! mission {Amenez $M$ sur le plan.} : \p==0
\begin{scope}[3d view={\az}{\el}]
\ifdim\p pt<0pt \draw[orange!50,line width=2pt] (0,1,-1) -- (\Mx,\My,\Mz); \fi
\filldraw[fill=blue!22,fill opacity=.78,draw=blue,line width=1.8pt] (-.22,2.79,.12) -- (-1.56,.11,.12) -- (.22,-.79,-2.12) -- (1.56,1.89,-2.12) -- cycle;
\draw[gray,dashed,line width=1.3pt] (4,-1,3) -- (0,1,-1);
\ifdim\p pt<0pt \draw[orange,line width=3pt] (4,-1,3) -- (0,1,-1); \else \draw[orange,line width=3pt] (4,-1,3) -- (\Mx,\My,\Mz); \fi
\coordinate (A) at (4,-1,3); \coordinate (H) at (0,1,-1); \coordinate (M) at (\Mx,\My,\Mz);
\end{scope}
\fill (A) circle (.09); \fill[blue] (H) circle (.08); \node[above=4pt] at (A) {$A$}; \node[blue,below=5pt] at (H) {$H$};
```

=== livre
## Intersection de deux plans

Deux pages d’un livre ouvert se rencontrent sur la reliure. Cette droite est dans les deux plans, donc elle est orthogonale à $\vec n$ et à $\vec{n'}$.

::: Propriété
Si $(P)$ et $(P')$ sont sécants, leur droite commune est dirigée par $\vec u=\vec n\wedge\vec{n'}$.
:::

Prenons $(P):x+y+z-3=0$ et $(P'):x-y+2z-1=0$.

- $\vec n(1\,;1\,;1)$ et $\vec{n'}(1\,;-1\,;2)$ donnent $\vec u$ [[$(3\,;-1\,;-2)$|$(3\,;1\,;-2)$::La deuxième coordonnée est $1\times1-1\times2$.|$(2\,;0\,;3)$::C’est la somme des deux vecteurs.]].
- Pour trouver un point, on choisit $z=0$ : $x+y=3$ et $x-y=1$, donc $x=$ [[=2]] et $y=$ [[=1]].
- La droite est $x=2+3t$, $y=1-t$, $z=-2t$.

```tikz livre
%! rotation az=-32 el=22 autour (0,0,.2)
%! vue -2.9:2.9 -2.5:2.5
%! description {Deux plans sécants, leurs vecteurs normaux et leur droite commune}
%! curseur a = 45 [0:180:15] {Ouverture}
%! calcule n = sin(\a)>.01
%! affiche {Plans confondus, $\vec n\wedge\vec{n'}=\vec0$} si \n==0
%! affiche {Droite dirigée par $\vec n\wedge\vec{n'}$} si \n==1
%! mission {$\vec u$ le plus long possible} : \a==90
%! mission {$\vec u$ nul} : \n==0
\pgfmathsetmacro{\c}{cos(\a)}\pgfmathsetmacro{\s}{sin(\a)}
\begin{scope}[3d view={\az}{\el}]
\fill[blue!25,opacity=.7] (0,-1.7,0) -- (0,1.7,0) -- ({-1.7*\c},1.7,{-1.7*\s}) -- ({-1.7*\c},-1.7,{-1.7*\s}) -- cycle;
\filldraw[fill=gray!22,fill opacity=.8,draw=gray,line width=1.4pt] (-2,-1.7,0) -- (2,-1.7,0) -- (2,1.7,0) -- (-2,1.7,0) -- cycle;
\fill[blue!25,opacity=.75] (0,-1.7,0) -- (0,1.7,0) -- ({1.7*\c},1.7,{1.7*\s}) -- ({1.7*\c},-1.7,{1.7*\s}) -- cycle;
\draw[blue,line width=1.8pt] ({-1.7*\c},-1.7,{-1.7*\s}) -- ({1.7*\c},-1.7,{1.7*\s}) -- ({1.7*\c},1.7,{1.7*\s}) -- ({-1.7*\c},1.7,{-1.7*\s}) -- cycle;
\ifnum\n=1 \draw[orange!60,line width=2pt] (0,-1.7,0) -- (0,1.7,0); \draw[->,orange,line width=3.6pt] (0,0,0) -- (0,{-1.6*\s},0); \fi
\draw[->,line width=2.4pt] (0,0,0) -- (0,0,1.3); \draw[->,blue,line width=2.4pt] (0,0,0) -- ({-1.3*\s},0,{1.3*\c});
\coordinate (N) at (0,0,1.3); \coordinate (M) at ({-1.3*\s},0,{1.3*\c}); \coordinate (U) at (0,{-1.6*\s},0);
\end{scope}
\node[right=3pt] at (N) {$\vec n$}; \node[blue,left=3pt] at (M) {$\vec{n'}$}; \ifnum\n=1 \node[orange,below=4pt] at (U) {$\vec u$}; \fi
```

=== exercices
## À vous de calculer

Soit $(D)$ la droite passant par $A(1\,;-2\,;0)$ et dirigée par $\vec u(3\,;1\,;-1)$.

- Le point $B(7\,;0\,;-2)$ est sur $(D)$, pour $t=$ [[=2]].
- $(D)$ coupe le plan $x+y+z-5=0$ au point [[$B$|$A$::$1-2+0-5\neq0$.|$O$]].
- Le projeté de $C(0\,;3\,;0)$ sur le plan $x-2y+z=0$ est [[$(1\,;1\,;1)$|$(-1\,;5\,;-1)$::Vérifiez que le point est dans le plan.|$(0\,;0\,;0)$]].
- Une droite dirigée par $\vec v(1\,;1\,;0)$ et passant par $O$ est, pour le plan $x-y+2z-4=0$, [[parallèle au plan|contenue dans le plan::Le point $O$ n’est pas dans le plan.|perpendiculaire au plan]].

=== bilan
## L’essentiel

::: Droites et plans
Droite : $\overrightarrow{AM}=t\,\vec u$, avec $t\in\mathbb R$.
Droite et plan : remplacer $x$, $y$ et $z$, puis résoudre en $t$.
Droite perpendiculaire à $(P)$ : dirigée par $\vec n$.
Projeté de $A$ sur $(P)$ : point commun à $(P)$ et à cette droite.
Intersection de deux plans : dirigée par $\vec n\wedge\vec{n'}$.
:::
