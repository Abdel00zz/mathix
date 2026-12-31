# Produit vectoriel

```tikz couverture
%! rotation az=6 el=28 autour (.3,0,.75)
%! vue -2.9:2.9 -2.35:2.35
%! description {Une flèche tourne dans un plan et une vis monte ou descend}
%! etat a=20
%! derive a=36
%! depart
\pgfmathsetmacro{\c}{40+30*sin(\a)}\pgfmathsetmacro{\w}{2.4*sin(\c)}
\begin{scope}[3d view={\az}{\el}]
\draw[blue!30,line width=1.4pt] (0,0,0) circle (1.9);
\filldraw[fill=blue!16,draw=blue!45,line width=1.4pt] (0,0,0) -- (1.5,0,0) -- ({1.5+1.5*cos(\c)},{1.5*sin(\c)},0) -- ({1.5*cos(\c)},{1.5*sin(\c)},0) -- cycle;
\draw[->,violet,line width=3.4pt] (0,0,0) -- (1.5,0,0); \draw[->,blue,line width=3.4pt] (0,0,0) -- ({1.5*cos(\c)},{1.5*sin(\c)},0);
\draw[orange!55,line width=1.8pt] plot[domain=0:1,samples=90] ({.24*cos(1440*\x)},{.24*sin(1440*\x)},{\x*\w*.8});
\draw[->,orange,line width=4pt] (0,0,0) -- (0,0,\w);
\fill (0,0,0) circle (3.4pt);
\end{scope}
```

=== sens
## Une vis qui monte

Une vis tourne, et elle avance. Tourner dans un sens la fait monter ; dans l’autre, elle descend.

Le repère $(O\,;\vec i,\vec j,\vec k)$ est **direct** : un personnage debout le long de $\vec k$, qui regarde $\vec i$, a $\vec j$ à sa gauche.

::: Définition
Soit $\vec u$ et $\vec v$ non colinéaires, d’angle $\theta$. Le vecteur $\vec w=\vec u\wedge\vec v$ est tel que :
$\vec w$ est orthogonal à $\vec u$ et à $\vec v$ ;
la base $(\vec u,\vec v,\vec w)$ est directe ;
$\lVert\vec w\rVert=\lVert\vec u\rVert\times\lVert\vec v\rVert\times\sin\theta$.
Si $\vec u$ et $\vec v$ sont colinéaires, $\vec u\wedge\vec v=\vec0$.
:::

Faites tourner $\vec v$. Quand il passe de l’autre côté de $\vec u$, le produit vectoriel [[change de sens|garde son sens|devient horizontal]].

```tikz vis
%! rotation az=8 el=26
%! vue -2.8:2.8 -2.75:2.75
%! description {Le produit vectoriel de deux vecteurs d’un plan horizontal}
%! curseur c = 60 [0:345:15] {Tour de $\vec v$}
%! calcule w = 2.2*sin(\c)
%! calcule n = abs(\w)>.01
%! mission {Le plus long, vers le haut} : \c==90
%! mission {Le vecteur nul} : \c==180 || \c==0
%! mission {Le plus long, vers le bas} : \c==270
\begin{scope}[3d view={\az}{\el}]
\ifnum\n=1 \ifdim\w pt<0pt \draw[->,orange,line width=3.2pt] (0,0,0) -- (0,0,\w); \fi \fi
\filldraw[fill=gray!14,fill opacity=.8,draw=gray!70] (0,0,0) circle (2.3);
\ifnum\c>10 \draw[->,black!45,line width=1.5pt] plot[domain=0:\c,samples=40] ({.75*cos(\x)},{.75*sin(\x)},0); \fi
\draw[->,violet,line width=3pt] (0,0,0) -- (2,0,0); \draw[->,blue,line width=3pt] (0,0,0) -- ({2*cos(\c)},{2*sin(\c)},0);
\ifnum\n=1 \ifdim\w pt>0pt \draw[->,orange,line width=3.2pt] (0,0,0) -- (0,0,\w); \fi \fi
\coordinate (U) at (2,0,0); \coordinate (V) at ({2.3*cos(\c)},{2.3*sin(\c)},0); \coordinate (W) at (0,0,\w); \fill (0,0,0) circle (3pt);
\end{scope}
\node[violet,below=4pt] at (U) {$\vec u$}; \node[blue,above=3pt] at (V) {$\vec v$}; \ifnum\n=1 \node[orange,right=5pt] at (W) {$\vec u\wedge\vec v$}; \fi
```

=== aire
## Une aire cachée

Dans un parallélogramme de côtés $\vec u$ et $\vec v$, la hauteur vaut $\lVert\vec v\rVert\sin\theta$. Base fois hauteur donne exactement $\lVert\vec u\wedge\vec v\rVert$.

::: Propriété
$\lVert\overrightarrow{AB}\wedge\overrightarrow{AC}\rVert$ est l’aire du parallélogramme construit sur $\overrightarrow{AB}$ et $\overrightarrow{AC}$.
L’aire du triangle $ABC$ est $\dfrac12\lVert\overrightarrow{AB}\wedge\overrightarrow{AC}\rVert$.
$\vec u\wedge\vec v=\vec0$ si et seulement si $\vec u$ et $\vec v$ sont colinéaires.
:::

Tirez l’extrémité de $\vec v$. La flèche orange a pour longueur l’aire du parallélogramme.

Si l’aire du parallélogramme est $7$, celle du triangle est [[=3.5]].

```tikz aire
%! rotation az=8 el=28 autour (.9,.4,1.15)
%! vue -3.35:3.35 -2.4:2.4
%! description {Un parallélogramme et un vecteur dont la longueur égale son aire}
%! point V = (1,1) dans -2:2 0:1.5 pas .5 espace {0}
%! montre V -- (-.9,.35)
%! calcule a = 2*\Vy
%! affiche {Aire : $\num{\a}$}
%! mission {Une aire de $3$} : \a==3
%! mission {Une aire de $2$, avec $\vec v\perp\vec u$} : \a==2 && \Vx==0
%! mission {Des vecteurs colinéaires} : \a==0 && \Vx!=0
\begin{scope}[3d view={\az}{\el}]
\foreach \k in {-4,...,4} \draw[gray!22] ({\k/2},0,0) -- ({\k/2},1.5,0); \foreach \k in {0,...,3} \draw[gray!22] (-2,{\k/2},0) -- (2,{\k/2},0);
\ifdim\a pt>0pt \filldraw[fill=blue!28,fill opacity=.75,draw=blue!60,line width=1.4pt] (0,0,0) -- (2,0,0) -- ({2+\Vx},\Vy,0) -- (\Vx,\Vy,0) -- cycle; \draw[->,orange,line width=3.2pt] (0,0,0) -- (0,0,\a); \fi
\draw[->,violet,line width=3pt] (0,0,0) -- (2,0,0); \draw[blue,line width=3pt] (0,0,0) -- (\Vx,\Vy,0);
\coordinate (U) at (2,0,0); \coordinate (V) at (\Vx,\Vy,0); \fill (0,0,0) circle (3pt);
\end{scope}
\node[violet,below=4pt] at (U) {$\vec u$}; \node[blue,above=7pt] at (V) {$\vec v$};
```

=== coordonnees
## Calcul en croix

On écrit les deux vecteurs en colonnes, puis on recopie les deux premières lignes en dessous. Une fenêtre descend et donne une coordonnée à chaque arrêt.

::: Propriété
Si $\vec u(x\,;y\,;z)$ et $\vec v(x'\,;y'\,;z')$, alors
$\vec u\wedge\vec v\,(yz'-zy'\,;\,zx'-xz'\,;\,xy'-yx')$.
:::

Avec $\vec u(2\,;-1\,;1)$ et $\vec v(1\,;3\,;2)$ :

- première coordonnée : $-1\times2-1\times3=$ [[=-5]] ;
- deuxième coordonnée : $1\times1-2\times2=$ [[=-3]] ;
- troisième coordonnée : $2\times3-(-1)\times1=$ [[=7]].

On vérifie : $\vec u\cdot(\vec u\wedge\vec v)=-10+3+7=$ [[=0]].

```tikz croix
%! vue -2.1:3.5 -4.75:1
%! description {Deux colonnes de nombres et une fenêtre qui descend}
%! curseur l = 1 [1:3:1] {Coordonnée}
%! affiche {$-1\times2-1\times3=-5$} si \l==1
%! affiche {$1\times1-2\times2=-3$} si \l==2
%! affiche {$2\times3-(-1)\times1=7$} si \l==3
\fill[blue!8,rounded corners=8pt] (-.75,{-\l+.48}) rectangle (2.45,{-\l-1.48});
\draw[violet!55,line width=3pt,dashed] (.35,{-\l-.8}) -- (1.35,{-\l-.2});
\draw[orange,line width=3.4pt] (.35,{-\l-.2}) -- (1.35,{-\l-.8});
\draw[blue,line width=1.8pt,rounded corners=8pt] (-.75,{-\l+.48}) rectangle (2.45,{-\l-1.48});
\node[blue] at (0,.6) {$\vec u$}; \node[blue] at (1.7,.6) {$\vec v$};
\foreach \u/\v/\n [count=\i from 0] in {2/1/x,-1/3/y,1/2/z,2/1/x,-1/3/y} { \pgfmathsetmacro{\o}{\i>2 ? .5 : 1}
  \node[opacity=\o,font=\large] at (0,-\i) {$\u$}; \node[opacity=\o,font=\large] at (1.7,-\i) {$\v$}; \node[gray,opacity=\o] at (-1.5,-\i) {$\n$}; }
\draw[gray!50] (-1.8,-2.5) -- (2.8,-2.5);
```

=== plan
## Plan passant par trois points

Trois points non alignés donnent deux vecteurs du plan. Leur produit vectoriel est orthogonal aux deux : c’est un vecteur normal.

::: Méthode
Calculer $\overrightarrow{AB}$ et $\overrightarrow{AC}$.
Calculer $\vec n=\overrightarrow{AB}\wedge\overrightarrow{AC}$. S’il est nul, les points sont alignés.
Écrire l’équation du plan de vecteur normal $\vec n$ passant par $A$.
:::

Prenons $A(1\,;1\,;0)$, $B(2\,;3\,;1)$ et $C(0\,;2\,;3)$.

- $\overrightarrow{AB}\,(1\,;2\,;1)$ et $\overrightarrow{AC}\,(-1\,;1\,;3)$, donc $\vec n$ est [[$(5\,;-4\,;3)$|$(5\,;4\,;3)$::$1\times(-1)-1\times3=-4$.|$(-1\,;2\,;3)$::Il faut croiser les lignes.]].
- Le plan $(ABC)$ a pour équation $5x-4y+3z+d=0$, avec $d=$ [[=-1]].
- L’aire du triangle est $\dfrac12\sqrt{25+16+9}=$ [[$\dfrac{5\sqrt2}{2}$|$5\sqrt2$::C’est l’aire du parallélogramme.|$25$]].

```tikz trois
%! rotation az=108 el=20 autour (.9,.9,2.2)
%! vue -3.3:3.3 -3.25:3.25
%! description {Un triangle dont un sommet monte sur un axe, avec son vecteur normal}
%! point C = (1) dans 0:4 pas 1 espace {0}{0}{\t}
%! montre C -- (0,.94)
%! calcule n = 2*\Cz
%! affiche {$\overrightarrow{AB}\wedge\overrightarrow{AC}\,(\num{\n}\,;\,\num{\n}\,;\,4)$ \\ Aire : $\num[precision=2]{sqrt(2*\Cz*\Cz+4)}$}
%! mission {Vecteur normal $(4\,;4\,;4)$} : \Cz==2
%! mission {Triangle d’aire $6$} : \Cz==4
\begin{scope}[3d view={\az}{\el}]
\axesespace{3.2,3.2,4.7}
\filldraw[fill=blue!28,fill opacity=.65,draw=blue,line width=2pt,line join=round] (2,0,0) -- (0,2,0) -- (0,0,\Cz) -- cycle;
\pgfmathsetmacro{\k}{1.5/sqrt(8*\Cz*\Cz+16)}
\draw[->,orange,line width=3pt] (.667,.667,{\Cz/3}) -- ({.667+\n*\k},{.667+\n*\k},{\Cz/3+4*\k});
\coordinate (A) at (2,0,0); \coordinate (B) at (0,2,0); \coordinate (C) at (0,0,\Cz); \coordinate (N) at ({.667+\n*\k},{.667+\n*\k},{\Cz/3+4*\k});
\end{scope}
\fill (A) circle (.08) (B) circle (.08); \node[below right=2pt] at (A) {$A$}; \node[below=4pt] at (B) {$B$}; \node[blue,left=8pt] at (C) {$C$}; \node[orange,right=3pt] at (N) {$\vec n$};
```

=== droite
## Distance d’un point à une droite

Un parallélogramme a pour base $\vec u$, porté par la droite $(D)$, et pour sommet $M$. Sa hauteur est la distance de $M$ à $(D)$.

::: Propriété
Si $(D)$ passe par $A$ et a pour vecteur directeur $\vec u$, alors $d(M,(D))=\dfrac{\lVert\overrightarrow{AM}\wedge\vec u\rVert}{\lVert\vec u\rVert}$.
:::

Faites glisser $A$ sur la droite : le parallélogramme penche, mais son aire ne change pas. Le point $A$ choisi sur $(D)$ est donc sans importance.

Avec $A(1\,;0\,;2)$, $\vec u(2\,;1\,;2)$ et $M(4\,;3\,;2)$ :

- $\overrightarrow{AM}\,(3\,;3\,;0)$ et $\overrightarrow{AM}\wedge\vec u\,(6\,;-6\,;-3)$, de norme [[=9]] ;
- $\lVert\vec u\rVert=$ [[=3]], donc la distance vaut [[=3]].

```tikz penche
%! rotation az=78 el=22 autour (.4,.4,.7)
%! vue -3.4:3.4 -2.3:2.3
%! description {Un parallélogramme qui penche quand un point glisse sur une droite}
%! point A = (-2) dans -2.5:2 pas .5 couleur orange espace {0}{\t}{0}
%! montre A -- (.8,.1)
%! calcule m = sqrt(4+\Ay*\Ay)
%! affiche {$\lVert\overrightarrow{AM}\wedge\vec u\rVert=4$ \quad $d=\dfrac42=2$ \\ $AM\approx\num[precision=2]{\m}$} si \Ay!=0 && abs(\Ay)!=1.5
%! affiche {$\lVert\overrightarrow{AM}\wedge\vec u\rVert=4$ \quad $d=\dfrac42=2$ \\ $AM=\num{\m}$} si \Ay==0 || abs(\Ay)==1.5
%! mission {$AM$ égal à la distance} : \Ay==0
%! mission {$AM=2{,}5$} : abs(\Ay)==1.5
\begin{scope}[3d view={\az}{\el}]
\draw[gray,line width=1.4pt] (0,-3.2,0) -- (0,4.3,0);
\filldraw[fill=blue!25,fill opacity=.6,draw=blue!50,line width=1.3pt] (0,\Ay,0) -- (0,{\Ay+2},0) -- (1.2,2,1.6) -- (1.2,0,1.6) -- cycle;
\draw[violet,dashed,line width=2pt] (1.2,0,1.6) -- (0,0,0); \draw[violet,line width=1.3pt] (.15,0,.2) -- (.15,.25,.2) -- (0,.25,0);
\draw[blue,line width=2.6pt] (0,\Ay,0) -- (1.2,0,1.6); \draw[->,orange,line width=3.2pt] (0,\Ay,0) -- (0,{\Ay+2},0);
\coordinate (A) at (0,\Ay,0); \coordinate (M) at (1.2,0,1.6); \coordinate (U) at (0,{\Ay+1.2},0); \coordinate (H) at (0,0,0);
\end{scope}
\fill[blue] (M) circle (.09); \fill[violet] (H) circle (.07); \node[blue,above=4pt] at (M) {$M$}; \node[orange,below=7pt] at (A) {$A$}; \node[orange,below=4pt] at (U) {$\vec u$};
```

=== exercices
## À vous de calculer

- Dans un repère direct, $\vec i\wedge\vec j=\vec k$. Donc $\vec j\wedge\vec i$ vaut [[$-\vec k$|$\vec k$|$\vec0$]] et $\vec i\wedge\vec i$ vaut [[$\vec0$|$\vec i$|$1$]].
- Avec $\vec u(1\,;2\,;0)$ et $\vec v(0\,;1\,;1)$, $\vec u\wedge\vec v$ est [[$(2\,;-1\,;1)$|$(2\,;1\,;1)$::La deuxième coordonnée est $0\times0-1\times1$.|$(0\,;2\,;0)$]].
- Si $\overrightarrow{AB}\wedge\overrightarrow{AC}$ a pour coordonnées $(2\,;-1\,;2)$, l’aire de $ABC$ est [[=1.5]].
- Les points $A(1\,;1\,;1)$, $B(2\,;3\,;4)$ et $C(3\,;5\,;7)$ sont [[alignés|les sommets d’un triangle]].

=== bilan
## L’essentiel

::: Le produit vectoriel $\vec u\wedge\vec v$
Coordonnées : $(yz'-zy'\,;\,zx'-xz'\,;\,xy'-yx')$.
Il est orthogonal à $\vec u$ et à $\vec v$, et $\vec v\wedge\vec u=-\vec u\wedge\vec v$.
Aire du triangle $ABC$ : $\dfrac12\lVert\overrightarrow{AB}\wedge\overrightarrow{AC}\rVert$.
Vecteur normal au plan $(ABC)$ : $\overrightarrow{AB}\wedge\overrightarrow{AC}$.
Distance de $M$ à la droite $(D)$ : $\dfrac{\lVert\overrightarrow{AM}\wedge\vec u\rVert}{\lVert\vec u\rVert}$.
:::
