# Affixe d’un point et d’un vecteur

```tikz couverture
%! vue -2.5:2.5 -2.3:2.3
%! description {Un drone vole au-dessus d’un quadrillage}
%! etat a=0
%! derive a=34
%! depart
\pgfmathsetmacro{\x}{1.45*cos(\a)}\pgfmathsetmacro{\y}{1.2*sin(\a)}
\foreach \k in {-2,-1,...,2} \draw[blue!14,line width=1pt] (\k,-2.2) -- (\k,2.2) (-2.4,\k) -- (2.4,\k);
\draw[blue!35,dashed,line width=1.4pt] (0,0) ellipse (1.45 and 1.2);
\draw[orange,line width=3pt,->,line cap=round] (0,0) -- ({.74*\x},{.74*\y});
\fill[orange] (0,0) circle (.1);
\foreach \k in {45,135,225,315} { \draw[black!65,line width=2.4pt] (\x,\y) -- ++(\k:.42); \fill[blue!18] (\x,\y) ++(\k:.46) circle (.23); \draw[blue,line width=1.5pt] (\x,\y) ++(\k:.46) circle (.23); \draw[blue,line width=1.4pt] (\x,\y) ++(\k:.46) ++({9*\a}:.19) -- ++({9*\a+180}:.38); }
\fill[blue] (\x,\y) circle (.2); \fill[white] (\x,\y) circle (.07);
```

=== reperer
## Un nombre pour chaque point

Un drone, un joueur sur un terrain, un bateau sur une carte : pour les situer, il faut deux nombres. Un seul complexe en contient justement deux.

::: Définition
Le plan est muni d’un repère orthonormé direct $(O\,;\vec{e_1},\vec{e_2})$.
Le complexe $z=x+iy$ est l’**affixe** du point $M(x\,;y)$. On note $M(z)$.
Le point $M$ est l’**image** de $z$.
:::

Pilotez le drone vers les cibles demandées. Attention à l’ordre des deux nombres.

La cible de coordonnées $(-4\,;1)$ a pour affixe [[$-4+i$|$1-4i$::La première coordonnée est la partie réelle.|$4-i$]].

```tikz drone
%! vue -5:5 -4.1:4.2
%! description {Un drone à poser sur des cibles}
%! point D = (0,1) dans -4:4 -3:3 pas 1
%! montre D -- (-2,2)
%! affiche {Drone en $\cplx{\Dx}{\Dy}$}
%! mission {Survolez $2+3i$.} : \Dx==2 && \Dy==3
%! mission {Survolez $3-2i$.} : \Dx==3 && \Dy==-2
\repere[complexe]{-4.8:4.8}{-3.9:4}
\foreach \p in {(2,3),(3,2),(3,-2),(-2,3),(-4,1)} { \draw[orange!75,line width=1.5pt] \p circle (.36) circle (.18); }
\foreach \k in {45,135,225,315} { \draw[black!60,line width=2pt] (D) -- ++(\k:.5); \filldraw[fill=blue!15,draw=blue,line width=1.3pt] (D) ++(\k:.56) circle (.24); }
```

=== vecteur
## Affixe d’un vecteur

Un déplacement se décrit aussi par deux nombres. Pour aller de $A$ à $B$, on soustrait les affixes : arrivée moins départ.

::: Propriété
Le vecteur $\overrightarrow{AB}$ a pour affixe $z_B-z_A$.
Si $\vec u$ et $\vec v$ ont pour affixes $z$ et $z'$, alors $\vec u+\vec v$ a pour affixe $z+z'$.
Pour $k$ réel, $k\vec u$ a pour affixe $kz$.
:::

La flèche claire est la copie de $\overrightarrow{AB}$ à partir de $O$. Son extrémité donne l’affixe du vecteur.

Avec $A(2-i)$ et $B(5+3i)$, l’affixe de $\overrightarrow{AB}$ est [[$3+4i$|$-3-4i$::C’est l’affixe de $\overrightarrow{BA}$.|$7+2i$::Il faut soustraire.]].

```tikz fleche
%! vue -5:5 -4.1:4.2
%! description {Un vecteur entre deux points et sa copie à partir de l’origine}
%! point A = (-3,-2) dans -4:4 -3:3 pas 1 couleur orange
%! point B = (-1,1) dans -4:4 -3:3 pas 1
%! montre B -- (1,-1)
%! calcule vx = \Bx-\Ax
%! calcule vy = \By-\Ay
%! affiche {$z_B-z_A=\cplx{\vx}{\vy}$}
%! mission {Vecteur d’affixe $4+i$} : \vx==4 && \vy==1
%! mission {Vecteur d’affixe $-2+3i$} : \vx==-2 && \vy==3
\repere[complexe]{-4.8:4.8}{-3.9:4}
\ifnum\vx=0 \ifnum\vy=0 \else \draw[blue!40,line width=2.6pt,->] (0,0) -- (\vx,\vy); \fi \else \draw[blue!40,line width=2.6pt,->] (0,0) -- (\vx,\vy); \draw[blue,line width=3.2pt,->] (A) -- ($(A)!.94!(B)$); \fi
\ifnum\vx=0 \ifnum\vy=0 \else \draw[blue,line width=3.2pt,->] (A) -- ($(A)!.94!(B)$); \fi \fi
\node[orange,below left=5pt] at (A) {$A$}; \node[blue,above=7pt] at (B) {$B$};
```

=== milieu
## Milieu d’un segment

Le milieu se trouve à mi-chemin dans les deux directions. On prend donc la moyenne des affixes.

::: Propriété
Le milieu $I$ de $[AB]$ a pour affixe $z_I=\dfrac{z_A+z_B}{2}$.
:::

Avec $A(-3+2i)$ et $B(5-4i)$, on trouve $z_I=$ [[$1-i$|$2-2i$::Il reste à diviser par $2$.|$4-3i$]].

Quand le milieu de $[AB]$ est le point $O$, les affixes de $A$ et de $B$ sont [[opposées|égales|conjuguées]].

```tikz milieu
%! vue -5:5 -4.1:4.2
%! description {Deux points mobiles et leur milieu}
%! point A = (-4,1) dans -4:4 -3:3 pas 1 couleur orange
%! point B = (2,-2) dans -4:4 -3:3 pas 1 couleur orange
%! montre B -- (4,2)
%! calcule mx = (\Ax+\Bx)/2
%! calcule my = (\Ay+\By)/2
%! affiche {$z_I=\cplx{\mx}{\my}$}
%! mission {Placez le milieu en $1+i$.} : \mx==1 && \my==1
%! mission {Placez le milieu en $O$.} : \mx==0 && \my==0 && abs(\Ax)+abs(\Ay)>0
\repere[complexe]{-4.8:4.8}{-3.9:4}
\draw[orange,line width=2.8pt] (A) -- (B);
\coordinate (I) at (\mx,\my);
\draw[orange!70,line width=1.6pt] ($(A)!.5!(I)$) circle (.07) ($(B)!.5!(I)$) circle (.07);
\fill[blue] (I) circle (.18); \node[blue,above=6pt] at (I) {$I$};
\node[orange,above=7pt] at (A) {$A$}; \node[orange,above=7pt] at (B) {$B$};
```

=== parallelogramme
## Reconnaître un parallélogramme

Dans un parallélogramme $ABCD$, on va de $A$ à $B$ comme on va de $D$ à $C$. Les deux vecteurs ont la même affixe.

::: Propriété
$ABCD$ est un parallélogramme si et seulement si $z_B-z_A=z_C-z_D$.
:::

Déplacez $D$ pour que les deux flèches soient égales.

Vérifions par le calcul avec $A(-3-i)$, $B(1-2i)$ et $C(3+i)$. On a $z_D=z_C-(z_B-z_A)=(3+i)-(4-i)=$ [[$-1+2i$|$-1$::On soustrait $-i$, donc on ajoute $i$.|$7$]].

```tikz para
%! vue -5:5 -3.6:4.3
%! description {Un quadrilatère dont le sommet D se déplace}
%! point D = (2,3) dans -4:4 -3:3 pas 1
%! montre D -- (0,2)
%! calcule wx = 3-\Dx
%! calcule wy = 1-\Dy
%! calcule ok = \wx==4 && \wy==-1
%! affiche {$z_B-z_A=4-i$ \\ $z_C-z_D=\cplx{\wx}{\wy}$}
%! mission {Parallélogramme $ABCD$} : \ok==1
\repere[complexe]{-4.8:4.8}{-3.4:4.1}
\coordinate (A) at (-3,-1); \coordinate (B) at (1,-2); \coordinate (C) at (3,1);
\fill[blue,opacity={\ok ? .2 : .07}] (A) -- (B) -- (C) -- (D) -- cycle;
\draw[blue!45,line width=1.6pt] (B) -- (C) (D) -- (A);
\draw[orange,line width=3.2pt,->] (A) -- (B); \draw[violet,line width=3.2pt,->] (D) -- (C);
\node[below left=2pt] at (A) {$A$}; \node[below right=2pt] at (B) {$B$}; \node[above right=2pt] at (C) {$C$}; \node[blue,above=7pt] at (D) {$D$};
```

=== alignes
## Points alignés

Trois points sont alignés quand les flèches $\overrightarrow{AB}$ et $\overrightarrow{AC}$ ont la même direction. L’une est alors un multiple réel de l’autre.

::: Propriété
Soit $A$ et $B$ distincts. $A$, $B$ et $C$ sont alignés si et seulement s’il existe un réel $k$ tel que $z_C-z_A=k(z_B-z_A)$.
:::

Montrons que $A(1+2i)$, $B(3+i)$ et $C(7-i)$ sont alignés.

- $z_B-z_A=$ [[$2-i$|$4+3i$::Il faut soustraire.|$-2+i$]].
- $z_C-z_A=6-3i=$ [[=3]] $\times(2-i)$.

Le nombre trouvé est réel, donc les points sont alignés.

```tikz alignes
%! vue -5:5 -4.1:4.2
%! description {Deux points fixes et un troisième à aligner}
%! point C = (1,3) dans -4:4 -3:3 pas 1
%! montre C -- (2,1)
%! calcule cx = \Cx+3
%! calcule cy = \Cy+2
%! calcule ok = abs(\cx-2*\cy)<.01 && abs(\cx)>.01
%! affiche {$z_B-z_A=2+i$ \\ $z_C-z_A=\cplx{\cx}{\cy}$}
%! mission {Alignez $A$, $B$ et $C$.} : \ok==1 && \cx!=2
%! mission {Obtenez $\overrightarrow{AC}=3\overrightarrow{AB}$.} : \cx==6 && \cy==3
\repere[complexe]{-4.8:4.8}{-3.9:4}
\coordinate (A) at (-3,-2); \coordinate (B) at (-1,-1);
\ifnum\ok=1 \draw[blue!35,line width=5pt] (-4.8,-2.9) -- (4.8,1.9); \fi
\draw[blue,line width=2pt,dashed] (A) -- (C); \draw[orange,line width=3.4pt,->] (A) -- (B);
\fill[orange] (A) circle (.12); \node[below=5pt] at (A) {$A$}; \node[below=5pt] at (B) {$B$}; \node[blue,above=7pt] at (C) {$C$};
```

=== exercices
## À vous de calculer

On donne $A(2+i)$, $B(-1+3i)$ et $C(4-2i)$.

- L’affixe de $\overrightarrow{AC}$ est [[$2-3i$|$6-i$|$-2+3i$::C’est l’affixe de $\overrightarrow{CA}$.]].
- L’affixe de $\overrightarrow{AB}+\overrightarrow{AC}$ est [[$-1-i$|$1-i$|$-5+5i$]].
- Le milieu de $[BC]$ a pour affixe [[$1{,}5+0{,}5i$|$3+i$|$-2{,}5+2{,}5i$]].
- Le point $D$ tel que $ABDC$ soit un parallélogramme a pour affixe [[$1$|$7-4i$::Ce point donne le parallélogramme $ABCD$.|$-3+6i$]].

=== bilan
## L’essentiel

::: Traduire une figure
Point $M(x\,;y)$ : affixe $z_M=x+iy$.
Vecteur $\overrightarrow{AB}$ : affixe $z_B-z_A$.
Milieu de $[AB]$ : affixe $\dfrac{z_A+z_B}{2}$.
Parallélogramme $ABCD$ : $z_B-z_A=z_C-z_D$.
Points alignés : $z_C-z_A=k(z_B-z_A)$, avec $k$ réel.
:::
