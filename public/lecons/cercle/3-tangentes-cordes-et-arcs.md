# Tangentes, cordes et arcs

```tikz couverture
%! vue -2.5:2.5 -2.3:2.3
%! description {Une tangente tourne autour d’un cercle}
%! etat a=60
%! derive a=24
%! depart
\foreach \k in {0,20,...,340} \draw[blue!22,line width=.9pt] (\k:1.45) ++({\k+90}:1.7) -- ++({\k-90}:3.4);
\filldraw[fill=violet!12,draw=blue,line width=2.4pt] (0,0) circle (1.45);
\draw[orange,line width=3pt,line cap=round] (\a:1.45) ++({\a+90}:1.55) -- ++({\a-90}:3.1);
\draw[violet,line width=2pt] (0,0) -- (\a:1.45);
\fill[blue] (0,0) circle (.08); \fill[orange] (\a:1.45) circle (.13);
```

=== droite
## Une droite s’approche

Une droite et un cercle peuvent se rencontrer de trois façons. Montez et descendez la droite pour les trouver.

- Deux points communs : la droite est <<sécante|Une droite qui coupe le cercle en deux points.>>.
- Un seul point commun : elle est <<tangente|Une droite qui touche le cercle en un seul point.>>.
- Aucun point commun : elle est extérieure au cercle.

Tout dépend de la distance $h$ du centre à la droite. La droite est tangente quand $h$ est [[égale au rayon|plus petite que le rayon|nulle::La droite passe alors par le centre.]].

```tikz droite
%! vue -2.8:2.8 -2.5:2.5
%! description {Une droite mobile et un cercle}
%! point P = (0,.6) sur axe y dans -2.3:2.3 -2.3:2.3 pas .1
%! montre P -- (0,1.7)
%! calcule h = abs(\Py)
%! calcule n = \h<1.55 ? (\h>1.45 ? 1 : 2) : 0
%! affiche {$h=\num[precision=1,zerofill]{\h}$ et $r=1{,}5$}
%! mission {Sécante} : \h<1.35
%! mission {Tangente} : abs(\h-1.5)<.04
%! mission {Extérieure} : \h>1.65
\filldraw[fill=blue!9,draw=blue,line width=2.2pt] (0,0) circle (1.5);
\draw[orange,line width=2.6pt] (-2.75,\Py) -- (2.75,\Py);
\draw[violet,line width=2pt] (0,0) -- (P);
\fill[blue] (0,0) circle (.07) node[below right] {$O$};
\ifnum\n=2 \pgfmathsetmacro{\q}{sqrt(max(0,2.25-\Py*\Py))} \fill[orange] (\q,\Py) circle (.1) (-\q,\Py) circle (.1); \fi
\ifnum\n=1 \fill[orange] (0,\Py) circle (.13); \fi
```

=== tangente
## Un angle droit au bout du rayon

La droite coupe le cercle en $M$ et $N$. Rapprochez $N$ de $M$ et observez l’angle entre la droite et le rayon $[OM]$.

Le triangle $OMN$ est isocèle, car $OM=ON$. Quand l’angle en $O$ devient nul, l’angle en $M$ atteint [[=90]] degrés.

::: Propriété
La tangente en $M$ à un cercle de centre $O$ est la droite perpendiculaire au rayon $[OM]$ en $M$.
:::

Une pierre lâchée par une fronde part justement selon la [[tangente|corde|droite $(OM)$]].

```tikz limite
%! vue -2.7:2.9 -2.4:2.7
%! description {Une sécante devient tangente}
%! curseur e = 100 [0:120:1] {Angle en $O$}
%! calcule a = 90-\e/2
%! affiche {Angle entre la droite et le rayon : $\num[precision=1]{\a}^\circ$}
%! mission {Amenez $N$ sur $M$.} : \e<1
\coordinate (O) at (0,0); \coordinate (M) at (40:1.8); \coordinate (N) at ({40+\e}:1.8);
\filldraw[fill=blue!8,draw=blue,line width=2pt] (O) circle (1.8);
\fill[violet!16] (O) -- (M) -- (N) -- cycle;
\draw[violet,line width=2.2pt] (O) -- (M); \draw[violet!55,line width=1.6pt] (O) -- (N);
\pgfmathsetmacro{\d}{130+\e/2}
\draw[orange,line width=2.8pt] ($(M)+(\d:3.6)$) -- ($(M)+(\d:-2)$);
\draw[orange,line width=1.8pt] ($(M)+(220:.5)$) arc (220:\d:.5);
\fill[blue] (O) circle (.07) node[below] {$O$}; \fill[orange] (N) circle (.09); \fill[blue] (M) circle (.1) node[right=4pt] {$M$};
\ifnum\e>12 \node[above left=2pt] at (N) {$N$}; \fi
```

=== corde
## La plus longue corde

Une <<corde|Un segment qui relie deux points d’un cercle.>> relie deux points du cercle. Déplacez $A$ et $B$ : sa longueur change.

La plus longue corde passe par le centre. C’est donc un [[diamètre|rayon|arc]].

On peut aussi mesurer la distance $h$ du centre à la corde. Plus la corde est longue, plus $h$ est [[petite|grande]].

```tikz corde
%! vue -2.7:2.7 -2.45:2.45
%! description {Une corde entre deux points mobiles du cercle}
%! point A = (-1.6,1.2) sur cercle (0,0) 2
%! point B = (1.2,1.6) sur cercle (0,0) 2
%! montre B -- (1.95,-.45)
%! calcule l = sqrt((\Ax-\Bx)^2+(\Ay-\By)^2)
%! calcule h = sqrt(max(0,4-\l*\l/4))
%! affiche {$AB\vaut[precision=2]{\l}$ et $h\vaut[precision=2]{\h}$}
%! mission {Tracez la plus longue corde.} : \l>3.985
\filldraw[fill=blue!8,draw=blue!60,line width=1.8pt] (0,0) circle (2);
\coordinate (H) at ($(A)!.5!(B)$);
\draw[violet,dashed,line width=1.5pt] (0,0) -- (H);
\draw[orange,line width=3.4pt,line cap=round] (A) -- (B);
\fill[blue] (0,0) circle (.07) node[below] {$O$}; \fill[violet] (H) circle (.07);
\node[left=6pt] at (A) {$A$}; \node[right=6pt] at (B) {$B$};
```

=== arc
## Des morceaux de disque

Deux points partagent aussi le cercle. Touchez chaque mot pour le repérer.

- L’((orange arc|morceau.vu=1)) est un morceau du cercle.
- Le ((bleu secteur|morceau.vu=2)) est une part de disque, comme une part de pizza.
- La ((violet corde|morceau.vu=3)) ferme l’arc par un segment.

Un angle de $90^\circ$ donne un quart de tour. L’arc est alors [[un quart|la moitié|un neuvième]] du périmètre, et le secteur un quart du disque.

::: Arc et secteur d’angle $a$, en degrés
Longueur de l’arc : $\ell=\dfrac{a}{360}\times2\pi r$.
Aire du secteur : $\mathcal A=\dfrac{a}{360}\times\pi r^2$.
:::

```tikz morceau
%! vue -2.6:2.6 -2.5:2.5
%! description {Un arc, un secteur et une corde}
%! curseur a = 70 [5:355:5] {Angle} lecture 6
%! mission {Prenez un quart du disque.} : \a==90
%! mission {Prenez les trois quarts.} : \a==270
\def\vu{0}
\draw[black!22,line width=1.6pt] (0,0) circle (2);
\fill[blue,opacity={\vu==2 ? .42 : .14}] (0,0) -- (2,0) arc (0:\a:2) -- cycle;
\draw[blue,line width=1.8pt,line join=round] (\a:2) -- (0,0) -- (2,0);
\draw[violet,line width={\vu==3 ? 5.5 : 2.2},line cap=round] (2,0) -- (\a:2);
\draw[orange,line width={\vu==1 ? 7 : 3.6},line cap=round] (2,0) arc (0:\a:2);
\draw[blue,line width=1.2pt] (.5,0) arc (0:\a:.5);
\fill[blue] (0,0) circle (.07);
```

=== eratosthene
## Mesurer la Terre avec une ombre

Il y a plus de $2\,200$ ans, Ératosthène a mesuré la Terre sans quitter l’Égypte. À Syène, le jour du solstice, le Soleil éclairait le fond d’un puits à midi.

Au même moment, à Alexandrie, un bâton faisait une ombre. L’((orange angle de l’ombre|terre.vu=1)) mesurait $7{,}2^\circ$.

Les rayons du Soleil sont parallèles. L’angle de l’ombre est donc égal à l’((violet angle au centre|terre.vu=2)) de la Terre. Vérifiez-le en déplaçant la ville $A$. Le dessin agrandit beaucoup cet angle.

L’angle de $7{,}2^\circ$ représente un tour divisé par [[=50]]. Les deux villes sont distantes d’environ $800$ km. Le tour de la Terre mesure donc près de [[$40\,000$ km|$5\,760$ km::Multipliez $800$ par $50$.|$400\,000$ km]].

```tikz terre
%! vue -2.35:4.25 -2.35:2.9
%! description {Les rayons du Soleil arrivent parallèles sur la Terre}
%! point A = (1.678,1.089) sur cercle (0,0) 2
%! montre A -- (1.2,1.6)
%! calcule a = atan2(\Ay,\Ax)
%! affiche {Les deux angles mesurent $\num[precision=0]{\a}^\circ$.}
%! mission {Formez un angle de $45^\circ$.} : abs(\a-45)<2
\def\vu{0}
\filldraw[fill=blue!11,draw=blue,line width=2pt] (0,0) circle (2);
\foreach \y in {-1.5,-.75,0,.75,1.5,2.25} \draw[orange!60,line width=1.3pt,->] (4.2,\y) -- (3.35,\y);
\coordinate (T) at ({\a}:2.75);
\draw[orange,line width=1.5pt] (4.2,{2.75*sin(\a)}) -- (T);
\pgfmathsetmacro{\s}{2.75*sin(\a)}
\ifdim\s pt<2pt \draw[orange,dashed,line width=1.3pt] (T) -- ({sqrt(max(0,4-\s*\s))},\s); \fi
\draw[orange,line width=1.5pt] (4.2,0) -- (2,0);
\draw[violet,dashed,line width=1.3pt] (0,0) -- (2,0) (0,0) -- (A);
\fill[violet,opacity={\vu==2 ? .7 : .28}] (0,0) -- (.85,0) arc (0:\a:.85) -- cycle;
\fill[orange,opacity={\vu==1 ? .8 : .35}] (T) -- ++(180:.62) arc (180:{180+\a}:.62) -- cycle;
\draw[black!75,line width=3.4pt,line cap=round] (A) -- (T);
\fill[black!75] (2,0) circle (.09); \fill[blue] (0,0) circle (.06);
\node[below right=1pt] at (2,-.02) {$S$}; \node[above left=4pt] at (A) {$A$};
```

=== exercices
## À vous de calculer

Prenez $\pi\approx3{,}14$ et écrivez chaque réponse sans l’unité.

- Un arc de $60^\circ$ sur un cercle de rayon $30$ cm mesure [[=31.4]] cm.
- Une part de pizza a un angle de $45^\circ$ et un rayon de $20$ cm. Son aire vaut [[=157]] cm$^2$.
- Une droite est à $7$ cm du centre d’un cercle de rayon $5$ cm. Elle a [[=0]] point commun avec lui.
- Une corde passe à $3$ cm du centre d’un cercle de rayon $5$ cm. Avec Pythagore, elle mesure [[=8]] cm.

=== bilan
## L’essentiel

::: Droite et cercle
La tangente en $M$ est perpendiculaire au rayon $[OM]$.
Le diamètre est la plus longue corde.
Un arc et un secteur sont proportionnels à leur angle au centre.
:::
