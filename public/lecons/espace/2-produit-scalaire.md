# Produit scalaire

```tikz couverture
%! rotation az=30 el=20 autour (0,0,.8)
%! vue -2.85:2.85 -2.25:2.25
%! description {Une flèche tourne et son ombre glisse sur une droite}
%! etat a=35
%! derive a=30
%! depart
\pgfmathsetmacro{\x}{1.9*cos(\a)}\pgfmathsetmacro{\y}{1.1*sin(\a)}\pgfmathsetmacro{\z}{1.7}
\begin{scope}[3d view={\az}{\el}]
\fill[blue!7] (-2.3,-1.4,0) -- (2.3,-1.4,0) -- (2.3,1.4,0) -- (-2.3,1.4,0) -- cycle;
\draw[blue!35,line width=1.6pt] (-2.3,0,0) -- (2.3,0,0);
\draw[orange,line width=6pt,line cap=round] (0,0,0) -- (\x,0,0);
\draw[orange!80,dashed,line width=1.5pt] (\x,\y,\z) -- (\x,0,0);
\draw[->,blue,line width=3.4pt] (0,0,0) -- (\x,\y,\z);
\fill[blue] (0,0,0) circle (3.6pt);
\end{scope}
```

=== ombre
## Une ombre qui mesure

Deux vecteurs de même origine sont toujours dans un même plan. La définition du produit scalaire reste donc celle du plan.

::: Définition
$\vec u\cdot\vec v=\lVert\vec u\rVert\times\lVert\vec v\rVert\times\cos\theta$, où $\theta$ est l’angle des deux vecteurs.
Si l’un des vecteurs est nul, le produit scalaire vaut $0$.
:::

Éclairons $\vec v$ : son ombre tombe sur la droite portée par $\vec u$. Le produit scalaire vaut $\lVert\vec u\rVert$ fois la longueur de l’ombre.

- Ombre du même côté que $\vec u$ : le produit est [[positif|négatif|nul]].
- Ombre réduite à un point : le produit est [[nul|négatif|maximal]].

Faites rouler $\vec v$ sur la boule. Ici $\lVert\vec u\rVert=2$ et $\lVert\vec v\rVert=2{,}5$.

```tikz boule
%! rotation az=36 el=20
%! vue -2.9:2.9 -2.7:2.7
%! description {Un vecteur dont l’extrémité roule sur une sphère et son ombre sur une droite}
%! point V = (30,45) pas 15 espace sphere (0,0,0) 2.5
%! montre V -- (.9,-.6)
%! calcule p = 2*\Vx
%! affiche {$\vec u\cdot\vec v=\num[precision=1]{\p}$}
%! mission {Un produit scalaire nul} : abs(\p)<.01
%! mission {Le plus grand produit} : \p>4.99
%! mission {Un produit égal à $-2{,}5$} : abs(\p+2.5)<.01
\begin{scope}[3d view={\az}{\el}]
\solide[rayon=2.5,fill=blue!10,fill opacity=.35,cachees=none]{sphere}
\draw[gray!70,line width=1pt] (-3,0,0) -- (3,0,0);
\draw[orange!45,line width=9pt,line cap=round] (0,0,0) -- (\Vx,0,0);
\draw[->,orange,line width=3pt] (0,0,0) -- (2,0,0);
\draw[gray,dashed,line width=1.2pt] (\Vx,\Vy,\Vz) -- (\Vx,0,0);
\draw[->,blue,line width=3pt] (0,0,0) -- ({.94*\Vx},{.94*\Vy},{.94*\Vz});
\coordinate (O) at (0,0,0); \coordinate (U) at (2,0,0); \coordinate (W) at (\Vx,\Vy,\Vz);
\end{scope}
\fill (O) circle (.07); \node[orange,below=6pt] at (U) {$\vec u$}; \node[blue,above=7pt] at (W) {$\vec v$};
```

=== coordonnees
## Calcul avec les coordonnées

On développe $\vec u\cdot\vec v=(x\vec i+y\vec j+z\vec k)\cdot(x'\vec i+y'\vec j+z'\vec k)$. Neuf produits apparaissent.

Les vecteurs $\vec i$, $\vec j$ et $\vec k$ ont pour norme $1$ et sont orthogonaux deux à deux. Touchez les produits qui valent zéro.

::: Propriété
Si $\vec u(x\,;y\,;z)$ et $\vec v(x'\,;y'\,;z')$, alors $\vec u\cdot\vec v=xx'+yy'+zz'$.
:::

Avec $\vec u(2\,;-1\,;3)$ et $\vec v(4\,;5\,;1)$, on trouve $8-5+3=$ [[=6]].

```tikz produits
%! vue -.95:3.15 -3.15:.95
%! description {Neuf produits de vecteurs à trier}
%! touche p = 0 fois 9 {Produit}
%! calcule b = \p[1]+\p[2]+\p[3]+\p[5]+\p[6]+\p[7]
%! verifie {Vérifier} si \pn>0
%! mission {Six produits nuls trouvés} : \pn==6 && \b==6
%! conseil {$\vec i\cdot\vec i=1$, mais $\vec i\cdot\vec j=0$.}
\foreach \k/\a/\b in {0/x/i,1/y/j,2/z/k} { \node[blue] at (\k,.75) {$\a'\vec{\b}$}; \node[orange] at (-.72,-\k) {$\a\vec{\b}$}; }
\foreach \t [count=\i from 0] in {xx',xy',xz',yx',yy',yz',zx',zy',zz'} {
  \pgfmathsetmacro{\c}{mod(\i,3)}\pgfmathsetmacro{\l}{floor(\i/3)}\pgfmathsetmacro{\q}{\p[\i]}\pgfmathsetmacro{\e}{100-88*\q}
  \filldraw[touche={p:\i},fill=blue!\e!white,fill opacity={\q==1 ? .1 : .16},draw=blue!50,draw opacity={\q==1 ? .25 : 1},line width=1.3pt,rounded corners=6pt] ({\c-.45},{-\l-.45}) rectangle ++(.9,.9);
  \node[opacity={\q==1 ? .25 : 1}] at (\c,-\l) {$\t$};
}
```

=== orthogonaux
## Vecteurs orthogonaux

Quand l’angle est droit, son cosinus est nul. Un simple calcul suffit donc à reconnaître la perpendicularité.

::: Propriété
$\vec u$ et $\vec v$ sont orthogonaux si et seulement si $\vec u\cdot\vec v=0$.
:::

- $\vec u(3\,;-2\,;4)$ et $\vec v(2\,;1\,;-1)$ : le produit vaut $6-2-4=$ [[=0]].
- $\vec u(1\,;2\,;m)$ et $\vec v(4\,;1\,;-2)$ sont orthogonaux quand $6-2m=0$, donc $m=$ [[=3]].

Réglez $\vec v(a\,;b\,;1)$ pour le rendre orthogonal à $\vec u(2\,;1\,;1)$. Il y a plusieurs réponses.

```tikz droit
%! rotation az=52 el=22 autour (0,0,.3)
%! vue -3:3 -2.3:2.3
%! description {Deux vecteurs de l’espace que l’on veut rendre orthogonaux}
%! curseur a = 1 [-2:2:1] {$a$}
%! curseur b = 2 [-2:2:1] {$b$}
%! calcule p = 2*\a+\b+1
%! calcule n = sqrt(\a*\a+\b*\b+1)
%! affiche {$\vec u\cdot\vec v=2a+b+1=\num{\p}$}
%! mission {Orthogonal, avec $a=0$} : \p==0 && \a==0
%! mission {Orthogonal, avec $a\neq0$} : \p==0 && \a!=0
\begin{scope}[3d view={\az}{\el}]
\foreach \k in {-2,...,2} \draw[gray!25] (\k,-2,0) -- (\k,2,0) (-2,\k,0) -- (2,\k,0);
\draw[gray,->] (0,0,0) -- (2.7,0,0) node[below] {$x$}; \draw[gray,->] (0,0,0) -- (0,2.7,0) node[right] {$y$}; \draw[gray,->] (0,0,0) -- (0,0,2.2) node[right] {$z$};
\draw[orange!60,dashed] (2,1,0) -- (2,1,1); \draw[blue!50,dashed] (\a,\b,0) -- (\a,\b,1);
\draw[->,orange,line width=3pt] (0,0,0) -- (2,1,1); \draw[->,blue,line width=3pt] (0,0,0) -- (\a,\b,1);
\coordinate (U) at (2,1,1); \coordinate (V) at (\a,\b,1);
\ifnum\p=0 \fill[violet,opacity=.3] (0,0,0) -- (.326,.163,.163) -- ({.326+.4*\a/\n},{.163+.4*\b/\n},{.163+.4/\n}) -- ({.4*\a/\n},{.4*\b/\n},{.4/\n}) -- cycle; \draw[violet,line width=1.6pt] (.326,.163,.163) -- ({.326+.4*\a/\n},{.163+.4*\b/\n},{.163+.4/\n}) -- ({.4*\a/\n},{.4*\b/\n},{.4/\n}); \fi
\end{scope}
\node[orange,left=4pt] at (U) {$\vec u$}; \node[blue,above=4pt] at (V) {$\vec v$};
```

=== angle
## Angle de deux vecteurs

Le produit scalaire se calcule de deux façons. En les comparant, on trouve l’angle.

::: Méthode
Calculer $\vec u\cdot\vec v$ avec les coordonnées.
Calculer les normes $\lVert\vec u\rVert$ et $\lVert\vec v\rVert$.
Conclure avec $\cos\theta=\dfrac{\vec u\cdot\vec v}{\lVert\vec u\rVert\times\lVert\vec v\rVert}$.
:::

La tente a pour base un carré : $A(2\,;0\,;0)$, $B(0\,;2\,;0)$ et $C(-2\,;0\,;0)$. Son sommet est $S(0\,;0\,;2)$.

- $\overrightarrow{SA}\cdot\overrightarrow{SC}=-4+0+4=$ [[=0]], donc $\widehat{ASC}$ est [[droit|aigu|obtus]].
- $\overrightarrow{SA}\cdot\overrightarrow{SB}=4$ et $SA=SB=2\sqrt2$, donc $\cos\widehat{ASB}=$ [[$\dfrac12$|$\dfrac14$::$SA\times SB=8$.|$\sqrt2$]].
- L’angle $\widehat{ASB}$ mesure [[=60]] degrés : la toile de la tente est faite de triangles équilatéraux.

```tikz tente
%! rotation az=62 el=16 autour (0,0,1.6)
%! vue -2.9:2.9 -2.95:2.95
%! description {Une tente à base carrée dont on règle la hauteur}
%! curseur h = 1 [.5:4:.5] {Hauteur}
%! calcule c = 2*atan(2/\h)
%! calcule b = acos(\h*\h/(4+\h*\h))
%! affiche {$\widehat{ASC}\approx\num[precision=0]{\c}^\circ$ \quad $\widehat{ASB}\approx\num[precision=0]{\b}^\circ$} si \h!=2
%! affiche {$\widehat{ASC}=90^\circ$ \quad $\widehat{ASB}=60^\circ$} si \h==2
%! mission {Rendez $\widehat{ASC}$ droit.} : \h==2
%! mission {Rendez $\widehat{ASC}$ plus petit que $60^\circ{.}$} : \h==4
\begin{scope}[3d view={\az}{\el}]
\draw[gray,dashed] (0,0,0) -- (0,0,\h) (2,0,0) -- (-2,0,0) (0,2,0) -- (0,-2,0);
\filldraw[fill=gray!10,fill opacity=.6,draw=gray] (2,0,0) -- (0,2,0) -- (-2,0,0) -- (0,-2,0) -- cycle;
\draw[gray] (0,-2,0) -- (0,0,\h);
\fill[orange,opacity=.22] (2,0,0) -- (0,0,\h) -- (-2,0,0) -- cycle;
\fill[blue,opacity=.22] (2,0,0) -- (0,0,\h) -- (0,2,0) -- cycle;
\draw[blue,line width=2pt] (0,2,0) -- (0,0,\h); \draw[orange,line width=2.6pt] (2,0,0) -- (0,0,\h) -- (-2,0,0);
\coordinate (A) at (2,0,0); \coordinate (B) at (0,2,0); \coordinate (C) at (-2,0,0); \coordinate (S) at (0,0,\h);
\end{scope}
\foreach \n/\p in {A/below,B/right,C/left,S/above} \node[\p=4pt] at (\n) {$\n$};
```

=== exercices
## À vous de calculer

On donne $A(1\,;0\,;2)$, $B(3\,;2\,;1)$ et $C(2\,;-2\,;0)$.

- $\overrightarrow{AB}$ a pour coordonnées $(2\,;2\,;-1)$ et $AB=$ [[=3]].
- $\overrightarrow{AC}$ a pour coordonnées [[$(1\,;-2\,;-2)$|$(3\,;-2\,;2)$|$(-1\,;2\,;2)$]] et $AC=$ [[=3]].
- $\overrightarrow{AB}\cdot\overrightarrow{AC}=2-4+2=$ [[=0]].
- Le triangle $ABC$ est [[rectangle et isocèle en $A$|équilatéral|rectangle en $B$]].

=== bilan
## L’essentiel

::: Le produit scalaire
Avec l’angle : $\vec u\cdot\vec v=\lVert\vec u\rVert\times\lVert\vec v\rVert\times\cos\theta$.
Avec les coordonnées : $\vec u\cdot\vec v=xx'+yy'+zz'$.
Orthogonaux : $\vec u\cdot\vec v=0$.
Angle : $\cos\theta=\dfrac{\vec u\cdot\vec v}{\lVert\vec u\rVert\times\lVert\vec v\rVert}$.
:::
