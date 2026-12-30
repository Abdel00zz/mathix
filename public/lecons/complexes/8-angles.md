# Angles, triangles et points cocycliques

```tikz couverture
%! vue -2.5:2.5 -2.3:2.3
%! description {Un triangle dont un sommet parcourt un cercle}
%! etat a=60
%! derive a=30
%! depart
\pgfmathsetmacro{\k}{90+95*sin(\a)}
\coordinate (A) at (205:1.9); \coordinate (B) at (335:1.9); \coordinate (C) at (\k:1.9);
\filldraw[fill=blue!7,draw=blue!40,line width=1.8pt] (0,0) circle (1.9);
\fill[violet!16] (A) -- (B) -- (C) -- cycle;
\draw[violet,line width=3pt,line cap=round] (A) -- (B); \draw[blue,line width=2.8pt,line cap=round] (A) -- (C) -- (B);
\pgfmathsetmacro{\u}{atan2(sin(205)-sin(\k),cos(205)-cos(\k))}
\fill[orange,opacity=.35] (C) -- ++(\u:.62) arc (\u:{\u+65}:.62) -- cycle;
\fill[violet] (A) circle (.11) (B) circle (.11); \fill[orange] (C) circle (.15);
```

=== angle
## Angle de deux vecteurs

Une caméra placée en $A$ regarde $B$, puis tourne vers $C$. Quel est l’angle parcouru ?

Les directions sont données par les arguments des vecteurs. L’angle est leur différence, donc l’argument d’un quotient.

::: Propriété
Pour $A$, $B$ et $C$ distincts deux à deux : $(\overrightarrow{AB}\,;\overrightarrow{AC})\equiv\arg\left(\dfrac{z_C-z_A}{z_B-z_A}\right)\ [2\pi]$.
Plus généralement, $(\overrightarrow{AB}\,;\overrightarrow{CD})\equiv\arg\left(\dfrac{z_D-z_C}{z_B-z_A}\right)\ [2\pi]$.
:::

Le vecteur d’arrivée se place au [[numérateur|dénominateur]]. Si l’on inverse le quotient, l’angle [[change de signe|ne change pas|double]].

```tikz angle
%! vue -4.6:4.6 -3.6:3.7
%! description {Un angle entre deux vecteurs de même origine}
%! point C = (1,2) dans -4:4 -3:3 pas 1
%! montre C -- (-1,2)
%! calcule vx = \Cx+2
%! calcule vy = \Cy+2
%! calcule qx = (3*\vx+\vy)/10
%! calcule qy = (3*\vy-\vx)/10
%! calcule ok = abs(\vx)+abs(\vy)>0
%! calcule a = \ok ? atan2(\qy,\qx) : 0
%! calcule e = atan2(1,3)
%! affiche {Quotient : $\cplx{\qx}{\qy}$ \\ $(\overrightarrow{AB}\,;\overrightarrow{AC})\enpi[vaut]{\a}$} si \ok==1
%! mission {Angle $\frac\pi2$} : \ok==1 && abs(\a-90)<.1
%! mission {Angle $\frac\pi4$} : \ok==1 && abs(\a-45)<.1
\repere[complexe,sans valeurs]{-4.4:4.4}{-3.4:3.5}
\coordinate (A) at (-2,-2); \coordinate (B) at (1,-1);
\fill[orange!25] (A) -- ++(\e:.9) arc (\e:{\e+\a}:.9) -- cycle; \draw[orange,line width=2.8pt] (A) ++(\e:.9) arc (\e:{\e+\a}:.9);
\draw[violet,line width=3.2pt,->] (A) -- (B); \draw[blue,line width=3.2pt] (A) -- (C);
\fill[black] (A) circle (.08) node[below left=2pt] {$A$}; \node[violet,below right=2pt] at (B) {$B$}; \node[blue,above=7pt] at (C) {$C$};
```

=== nature
## Lire la nature d’un triangle

Le quotient $q=\dfrac{z_C-z_A}{z_B-z_A}$ contient deux informations. Son module donne le rapport $\dfrac{AC}{AB}$, et son argument donne l’angle en $A$.

Réglez ces deux nombres pour obtenir chaque triangle.

| Valeur de $q$ | Triangle $ABC$ |
| $\lvert q\rvert=1$ | isocèle en $A$ |
| $q$ imaginaire pur non nul | rectangle en $A$ |
| $q=i$ ou $q=-i$ | [[rectangle isocèle en $A$|équilatéral|rectangle en $B$]] |
| $q=e^{i\frac\pi3}$ ou $q=e^{-i\frac\pi3}$ | [[équilatéral|rectangle isocèle en $A$|aplati]] |

```tikz nature
%! vue -3.5:3.5 -.85:3.45
%! description {Un triangle réglé par un rapport de longueurs et un angle}
%! curseur r = 1.5 [.5:2:.5] {Rapport}
%! curseur t = 45 [15:165:15] {Angle (°)}
%! affiche {$\lvert q\rvert=\num{\r}$ et $\arg(q)=\enpi[petit]{\t}$}
%! mission {Rectangle isocèle en $A$} : \r==1 && \t==90
%! mission {Équilatéral} : \r==1 && \t==60
%! mission {Rectangle en $B$} : \r==2 && \t==60
\coordinate (A) at (0,0); \coordinate (B) at (1.6,0); \coordinate (C) at (\t:{1.6*\r});
\draw[blue!18,line width=1.2pt] (1.6,0) arc (0:180:1.6);
\fill[blue!13] (A) -- (B) -- (C) -- cycle;
\ifnum\t=90 \draw[orange,line width=2.2pt] (.26,0) -- (.26,.26) -- (0,.26); \else \fill[orange!30] (0,0) -- (.5,0) arc (0:\t:.5) -- cycle; \draw[orange,line width=2.2pt] (.5,0) arc (0:\t:.5); \fi
\draw[black!45,line width=2.2pt] (B) -- (C); \draw[violet,line width=3.4pt,line cap=round] (A) -- (B); \draw[blue,line width=3.4pt,line cap=round] (A) -- (C);
\fill[black] (A) circle (.06) node[below=4pt] {$A$}; \fill[violet] (B) circle (.08) node[below=4pt] {$B$}; \fill[blue] (C) circle (.08) node[above=4pt] {$C$};
```

=== methode
## Démontrer la nature d’un triangle

On donne $A(1+i)$, $B(4+2i)$ et $C(4i)$.

- $z_B-z_A=3+i$ et $z_C-z_A=$ [[$-1+3i$|$1-3i$|$-1+5i$]].
- $q=\dfrac{-1+3i}{3+i}=\dfrac{(-1+3i)(3-i)}{10}$.
- On développe : $q=\dfrac{-3+i+9i+3}{10}=$ [[$i$|$-i$|$1$]].
- $|q|=1$, donc $AC=AB$. Et $\arg(q)=\dfrac\pi2$, donc l’angle en $A$ est droit.

Le triangle $ABC$ est rectangle isocèle en $A$. Un seul quotient a suffi.

=== droites
## Alignement et perpendicularité

Deux cas particuliers reviennent sans cesse.

::: Propriété
Soit $A$, $B$ et $C$ trois points distincts deux à deux, et $q=\dfrac{z_C-z_A}{z_B-z_A}$.
Les points $A$, $B$ et $C$ sont alignés si et seulement si $q$ est réel.
Les droites $(AB)$ et $(AC)$ sont perpendiculaires si et seulement si $q$ est imaginaire pur.
:::

En effet, un réel non nul a pour argument $0$ ou $\pi$. Un imaginaire pur non nul a pour argument [[$\dfrac\pi2$ ou $-\dfrac\pi2$|$0$ ou $\pi$|$\dfrac\pi4$]].

=== lieu
## Chercher un ensemble de points

Soit $A(-2)$ et $B(2)$. Pour $z\neq-2$, on pose $Z=\dfrac{z-2}{z+2}$.

Si $M(z)$ est distinct de $A$ et de $B$, un argument de $Z$ est l’angle $(\overrightarrow{AM}\,;\overrightarrow{BM})$.

Cherchez des points $M$ d’où l’on voit $[AB]$ sous un angle droit. Chacun laisse une marque.

- $Z$ est imaginaire pur sur le ((orange cercle de diamètre $[AB]$|lieu.vu=1)), privé de [[$A$|$B$::Pour $z=2$, on a $Z=0$, qui est imaginaire pur.|$O$]].
- $Z$ est réel sur [[la droite $(AB)$ privée de $A$|le segment $[AB]$|la médiatrice de $[AB]$]].

```tikz lieu
%! vue -3.6:3.6 -2.7:2.8
%! description {Un point d’où l’on voit un segment sous un angle}
%! point M = (.6,2.5) dans -3.2:3.2 -2.4:2.5
%! montre M -- (.8,1.83)
%! calcule a = acos(max(-1,min(1,((\Mx+2)*(\Mx-2)+\My*\My)/max(.0001,sqrt(((\Mx+2)^2+\My*\My)*((\Mx-2)^2+\My*\My))))))
%! affiche {$\widehat{AMB}\approx\num[precision=0]{\a}^\circ$}
%! trace M [orange] points 400 si abs(\a-90)<1.2
%! mission {Angle droit, au-dessus} : abs(\a-90)<1.2 && \My>.2
%! mission {Angle droit, au-dessous} : abs(\a-90)<1.2 && \My<-.2
\def\vu{0}
\repere[complexe,sans valeurs]{-3.4:3.4}{-2.5:2.6}
\ifnum\vu=1 \draw[orange,line width=3.2pt] (0,0) circle (2); \fi
\fill[blue!9] (-2,0) -- (M) -- (2,0) -- cycle;
\draw[violet,line width=2.6pt,line cap=round] (-2,0) -- (2,0); \draw[blue,line width=2.4pt] (-2,0) -- (M) -- (2,0);
\ifdim\a pt>88.8pt \ifdim\a pt<91.2pt \coordinate (E) at ($(M)!.3cm!(-2,0)$); \coordinate (F) at ($(M)!.3cm!(2,0)$); \draw[orange,line width=2pt] (E) -- ($(E)+(F)-(M)$) -- (F); \fi \fi
\ifnum\vu=1 \filldraw[fill=white,draw=orange,line width=2.2pt] (-2,0) circle (.12); \else \fill[violet] (-2,0) circle (.1); \fi \fill[violet] (2,0) circle (.1);
\node[above left=4pt] at (-2,0) {$A$}; \node[above right=4pt] at (2,0) {$B$};
```

=== inscrits
## Points d’un même cercle

Assis sur un même arc de cercle, tous les supporters voient le but sous le même angle.

Déplacez $A$ et $C$. Sur le même arc, les deux angles sont [[égaux|opposés|complémentaires]]. Sur deux arcs différents, leur somme vaut [[=180]] degrés.

::: Propriété
Soit $A$, $B$, $C$ et $D$ quatre points distincts deux à deux, non alignés.
Ils sont cocycliques si et seulement si $\dfrac{z_D-z_A}{z_B-z_A}\times\dfrac{z_B-z_C}{z_D-z_C}$ est réel.
:::

```tikz inscrits
%! vue -2.6:2.6 -2.5:2.5
%! description {Deux angles inscrits qui regardent la même corde}
%! point A = (.684,1.879) sur cercle (0,0) 2 angles 72 couleur blue
%! point C = (.347,-1.97) sur cercle (0,0) 2 angles 72 couleur orange
%! montre C -- (-1.53,1.286)
%! calcule a = \Ay>-.69 ? 70 : 110
%! calcule c = \Cy>-.69 ? 70 : 110
%! affiche {Angle en $A$ : $\num{\a}^\circ$ \\ angle en $C$ : $\num{\c}^\circ$}
%! mission {Deux angles égaux} : \a==\c && abs(\Ax-\Cx)+abs(\Ay-\Cy)>.3
\coordinate (B) at (200:2); \coordinate (D) at (340:2);
\filldraw[fill=blue!5,draw=blue!35,line width=1.8pt] (0,0) circle (2);
\fill[blue,opacity=.12] (B) -- (A) -- (D) -- cycle; \fill[orange,opacity=.14] (B) -- (C) -- (D) -- cycle;
\draw[violet,line width=3.6pt,line cap=round] (B) -- (D);
\draw[blue,line width=2.6pt] (B) -- (A) -- (D); \draw[orange,line width=2.6pt] (B) -- (C) -- (D);
\fill[violet] (B) circle (.1) (D) circle (.1); \node at (200:2.35) {$B$}; \node at (340:2.35) {$D$}; \node[blue] at ($(0,0)!1.18!(A)$) {$A$}; \node[orange] at ($(0,0)!1.18!(C)$) {$C$};
```

=== cocycliques
## Démontrer que quatre points sont cocycliques

On donne $A(5)$, $B(3+4i)$, $C(-4+3i)$ et $D(-5i)$.

- $\dfrac{z_D-z_A}{z_B-z_A}=\dfrac{-5-5i}{-2+4i}=\dfrac{-1+3i}2$. Ce nombre n’est pas réel, donc $A$, $B$ et $D$ ne sont pas alignés.
- $\dfrac{z_B-z_C}{z_D-z_C}=\dfrac{7+i}{4-8i}=\dfrac{1+3i}4$.
- Le produit vaut $\dfrac{(-1+3i)(1+3i)}8=\dfrac{-10}8$. Il est [[réel|imaginaire pur]], donc les points sont cocycliques.

On peut le vérifier autrement : $|z_A|=|z_B|=|z_C|=|z_D|=$ [[=5]]. Les quatre points sont sur le cercle de centre $O$ et de rayon $5$.

=== exercices
## À vous de calculer

- $A(i)$, $B(2+i)$ et $C(3i)$ donnent $\dfrac{z_C-z_A}{z_B-z_A}=$ [[$i$|$2i$|$-i$]].
- Si $\dfrac{z_C-z_A}{z_B-z_A}=-3$, les points $A$, $B$ et $C$ sont [[alignés|sur un cercle de centre $A$|les sommets d’un triangle rectangle]].
- Si $\dfrac{z_C-z_A}{z_B-z_A}=2i$, alors $AC=$ [[=2]] $AB$ et l’angle en $A$ est droit.
- Si $\dfrac{z_C-z_A}{z_B-z_A}=\dfrac12+\dfrac{\sqrt3}2i$, le triangle $ABC$ est [[équilatéral|rectangle en $A$|isocèle en $B$ seulement]].

=== bilan
## L’essentiel

::: Le quotient $q=\dfrac{z_C-z_A}{z_B-z_A}$
$\lvert q\rvert=\dfrac{AC}{AB}$ et $\arg(q)\equiv(\overrightarrow{AB}\,;\overrightarrow{AC})\ [2\pi]$.
$q$ réel : points alignés.
$q$ imaginaire pur non nul : angle droit en $A$.
$q=\pm i$ : rectangle isocèle en $A$. $q=e^{\pm i\frac\pi3}$ : équilatéral.
:::
