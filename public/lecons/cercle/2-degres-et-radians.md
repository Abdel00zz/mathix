# Degrés et radians

```tikz couverture
%! vue -2.5:2.5 -2.3:2.3
%! description {Une aiguille parcourt un cadran}
%! etat a=0
%! derive a=36
%! depart
\foreach \k in {0,10,...,350} \draw[blue!35,line width=1pt] (\k:1.95) -- (\k:2.1);
\foreach \k in {0,30,...,330} \draw[blue,line width=2pt,line cap=round] (\k:1.85) -- (\k:2.1);
\pgfmathsetmacro{\q}{mod(\a,360)}
\fill[violet!16] (0,0) -- (0:1.45) arc (0:\q:1.45) -- cycle;
\draw[orange,line width=4pt,line cap=round] (0:1.45) arc (0:\q:1.45);
\draw[blue,line width=2.4pt,line cap=round] (0,0) -- (1.45,0) (0,0) -- (\q:1.45);
\fill[blue] (0,0) circle (.1); \fill[orange] (\q:1.45) circle (.13);
```

=== tour
## Un tour en 360 parts

Pour mesurer une rotation, on a besoin d’une unité. Le <<degré|La mesure d’un angle obtenu en partageant un tour complet en 360 parts égales.>> partage le tour complet en $360$ parts.

Déplacez le point $M$. L’angle affiché mesure {=cadran: $\num{\a}^\circ$}.

Un angle droit est un quart de tour : $360\div4=$ [[=90]] degrés. Un demi-tour mesure [[=180]] degrés.

```tikz cadran
%! vue -2.6:2.6 -2.5:2.5
%! description {Un point tourne sur un cadran gradué}
%! point M = (1.732,1) sur cercle (0,0) 2 angles 72
%! montre M -- (0.3,1.98)
%! calcule a = mod(atan2(\My,\Mx)+360,360)
%! mission {Angle droit} : abs(\a-90)<2
%! mission {Demi-tour} : abs(\a-180)<2
\foreach \k in {0,5,...,355} \draw[black!30,line width=.7pt] (\k:2) -- (\k:2.1);
\foreach \k in {0,45,...,315} \draw[black!65,line width=1.4pt] (\k:2) -- (\k:2.18);
\draw[black!30,line width=1pt] (0,0) circle (2);
\fill[orange!22] (0,0) -- (0:.75) arc (0:\a:.75) -- cycle;
\draw[orange,line width=2.4pt] (0:.75) arc (0:\a:.75);
\draw[blue,line width=2.4pt,line cap=round] (0,0) -- (2,0) (0,0) -- (M);
\fill[blue] (0,0) circle (.07); \node[right=7pt] at (M) {$M$};
```

=== annee
## L’origine du nombre 360

Les astronomes de Babylone comptaient par $60$ et observaient le ciel. En un an, le Soleil semble faire le tour des étoiles.

Une année dure environ $365$ jours. Chaque jour, la Terre avance donc sur son orbite d’environ [[un degré|dix degrés|un tour]]. Le nombre $360$ est proche de $365$, et il est plus commode.

En effet, $360$ se partage sans reste de nombreuses façons. Il a $24$ diviseurs, alors que $100$ n’en a que [[$9$|$24$|$4$]]. On obtient facilement un tiers, un sixième ou un huitième de tour.

```tikz annee
%! vue -2.7:2.7 -2.4:2.4
%! description {La Terre tourne autour du Soleil en une année}
%! curseur j = 0 [0:365:1] {Jours} lecture 6
%! calcule a = \j*360/365.25
%! affiche {Angle parcouru : $\num[precision=0]{\a}^\circ$}
%! mission {Faites le tour du Soleil.} : \j>364
\foreach \x/\y/\r in {-2.4/1.9/.03,2.3/2/.04,-2.1/-1.9/.035,2.45/-1.4/.03,.4/2.2/.03,-2.5/.2/.025,1.4/-2.2/.03,-.9/2.1/.025} \fill[violet!55] (\x,\y) circle (\r);
\draw[black!25,dashed,line width=1pt] (0,0) circle (1.75);
\foreach \k in {0,30,...,330} \draw[black!40,line width=1.1pt] (\k:1.68) -- (\k:1.82);
\draw[orange,line width=3pt,line cap=round] (0:1.75) arc (0:\a:1.75);
\fill[orange!12] (0,0) circle (.72); \fill[orange!30] (0,0) circle (.55); \fill[orange] (0,0) circle (.4);
\draw[blue!50,line width=1.1pt] (\a:.45) -- (\a:1.55);
\fill[blue] (\a:1.75) circle (.17); \fill[white,opacity=.45] ($(\a:1.75)+(.05,.06)$) circle (.05);
```

=== radian
## Mesurer avec le rayon

Le nombre $360$ est un choix humain. Le cercle, lui, propose sa propre unité : son **rayon**.

Prenez une ficelle aussi longue que le rayon et posez-la sur le bord. L’angle obtenu mesure un <<radian|L’angle au centre qui découpe sur le cercle un arc aussi long que le rayon.>>, noté $1$ rad.

Continuez à poser des ficelles. On en place six, et il reste un petit bout : le tour complet mesure [[$2\pi$|$\pi$::C’est la moitié d’un tour.|$6$]] rad. C’est normal, car le périmètre vaut $2\pi$ fois le rayon.

```tikz ficelle
%! vue -2.6:2.6 -2.5:2.5
%! description {Des arcs aussi longs que le rayon sont posés bout à bout}
%! curseur x = .35 [0:6.2832:.01] {Angle} lecture 6
%! calcule d = \x*180/3.14159265
%! calcule n = min(6,floor(\x))
%! affiche {$\num[precision=2,zerofill]{\x}$ rad, soit $\num[precision=0]{\d}^\circ$}
%! mission {Posez $1$ radian.} : abs(\x-1)<.03
%! mission {Faites un tour complet.} : \x>6.27
\draw[black!25,line width=1.2pt] (0,0) circle (2);
\fill[violet!12] (0,0) -- (0:2) arc (0:\d:2) -- cycle;
\foreach \k in {0,...,\n} {
  \pgfmathsetmacro{\f}{min(\x,\k+1)*57.29578}\pgfmathsetmacro{\g}{\k*57.29578}
  \ifodd\k \draw[orange,line width=5pt] (\g:2) arc (\g:\f:2); \else \draw[blue,line width=5pt] (\g:2) arc (\g:\f:2); \fi
  \draw[black!35,line width=1pt] (0,0) -- (\f:2);
}
\draw[blue,line width=5pt] (0,0) -- (2,0);
\fill[black] (0,0) circle (.07);
```

=== conversion
## Passer de l’un à l’autre

Un demi-tour mesure $180^\circ$ ou $\pi$ rad. Toutes les conversions partent de là.

::: Conversion
Pour passer des degrés aux radians, on multiplie par $\dfrac{\pi}{180}$.
Pour passer des radians aux degrés, on multiplie par $\dfrac{180}{\pi}$.
:::

Complétez le tableau.

| Degrés | Radians |
| $30$ | $\dfrac{\pi}{6}$ |
| $45$ | [[$\dfrac{\pi}{4}$|$\dfrac{\pi}{3}$|$\dfrac{\pi}{8}$]] |
| $60$ | [[$\dfrac{\pi}{3}$|$\dfrac{\pi}{6}$|$\dfrac{2\pi}{3}$]] |
| $90$ | [[$\dfrac{\pi}{2}$|$\dfrac{\pi}{4}$|$\dfrac{3\pi}{2}$]] |
| [[=180]] | $\pi$ |
| $360$ | $2\pi$ |

Les radians s’écrivent souvent sans unité : on lit simplement « l’angle $\dfrac{\pi}{3}$ ».

=== roue
## Une longueur sans calcul

Pourquoi choisir une unité qui fait apparaître $\pi$ ? Parce qu’elle simplifie les formules.

La grande roue a un rayon de $20$ m. Quand elle tourne d’un angle $\theta$ en radians, la nacelle parcourt un arc de longueur $20\times\theta$. Le $\pi$ a disparu.

::: Longueur d’un arc
Si $\theta$ est en radians, un arc de rayon $r$ a pour longueur $\ell=r\theta$.
:::

Pour un angle de $2$ rad, la nacelle parcourt [[=40]] m. Pour parcourir $60$ m, elle tourne de [[=3]] rad.

```tikz grande
%! vue -2.7:2.7 -2.9:2.5
%! description {Une grande roue tourne d’un angle theta}
%! curseur t = .6 [0:6.28:.02] {$\theta$} lecture 8
%! calcule d = 20*\t
%! affiche {Arc : $20\times\num[precision=2,zerofill]{\t}=\num[precision=1,zerofill]{\d}\text{ m}$}
%! mission {Parcourez $60$ m.} : abs(\d-60)<1
\pgfmathsetmacro{\a}{\t*57.29578}
\draw[black!45,line width=3pt,line cap=round] (-1.05,-2.8) -- (0,0) -- (1.05,-2.8); \draw[black!30,line width=1.4pt] (-1.7,-2.8) -- (1.7,-2.8);
\draw[violet!45,line width=1.6pt] (0,0) circle (2) circle (1.72);
\foreach \k in {0,30,...,330} { \draw[violet!35,line width=.9pt] (0,0) -- ({\k-90+\a}:2); }
\draw[orange,line width=4.5pt,line cap=round] (-90:2) arc (-90:{-90+\a}:2);
\foreach \k/\c in {60/blue!45,120/orange!55,180/violet!55,240/blue!45,300/orange!55} { \coordinate (P) at ({\k-90+\a}:2); \draw[black!50,line width=.8pt] (P) -- ++(0,-.12); \fill[\c,rounded corners=1.5pt] ($(P)+(-.17,-.42)$) rectangle ++(.34,.3); }
\coordinate (N) at ({-90+\a}:2); \draw[black!60,line width=1pt] (N) -- ++(0,-.12); \fill[blue,rounded corners=1.5pt] ($(N)+(-.2,-.5)$) rectangle ++(.4,.38);
\fill[blue] (0,0) circle (.12);
```

=== onde
## Du cercle à la vague

Un point tourne sur un cercle de rayon $1$. Notons sa hauteur à chaque instant, en fonction de l’angle parcouru.

On obtient une vague régulière : c’est la courbe de la fonction <<sinus|La hauteur du point du cercle de rayon 1 repéré par l’angle x, mesuré en radians.>>. Elle se répète à chaque tour, donc tous les [[$2\pi$|$\pi$|$360$::Ici, l’angle est en radians.]].

La hauteur la plus grande vaut [[=1]]. Elle est atteinte pour $x=\dfrac{\pi}{2}$, un quart de tour.

```tikz onde
%! vue -2.35:6.75 -1.6:1.6
%! description {La hauteur d’un point du cercle dessine la courbe du sinus}
%! curseur t = .9 [0:12.566:.02] {Angle} lecture 8
%! mission {Dessinez deux vagues.} : \t>12.5
\pgfmathsetmacro{\a}{\t*57.29578}
\draw[black!30,line width=1pt] (-2.3,0) -- (6.7,0); \draw[black!30,line width=1pt] (0,-1.3) -- (0,1.3);
\foreach \k/\l in {1/\pi,2/2\pi,3/3\pi,4/4\pi} { \draw[black!45,line width=1pt] ({\k*pi/2},.06) -- ({\k*pi/2},-.06); \node[below=2pt] at ({\k*pi/2},-.05) {$\l$}; }
\draw[blue!55,line width=1.4pt] (-1.2,0) circle (1);
\draw[orange,line width=3.4pt] (-.2,0) arc (0:{mod(\a,360.0001)}:1);
\coordinate (M) at ($(-1.2,0)+(\a:1)$); \coordinate (S) at ({\t/2},{sin(\a)});
\draw[black!35,line width=1pt] (-1.2,0) -- (M);
\draw[blue,line width=2.8pt] plot[domain=0:{max(.01,\t)},samples=120,variable=\x] ({\x/2},{sin(\x r)});
\draw[violet,dashed,line width=1.1pt] (M) -- (S);
\draw[violet,line width=2.6pt] (S) -- ({\t/2},0);
\fill[orange] (M) circle (.1); \fill[blue] (S) circle (.1);
```

=== petits
## Quand l’angle est petit

Regardez de près un angle de sommet $O$. La ((violet hauteur|petit.vu=1)) mesure $\sin x$. L’((orange arc|petit.vu=2)) mesure $x$, si l’angle est en radians.

Refermez l’angle : les deux longueurs se confondent. Pour un petit angle, on peut donc écrire $\sin x\approx$ [[$x$|$1$|$0$]].

Par exemple, $\sin(0{,}1)\approx0{,}0998$. L’erreur commise en écrivant $0{,}1$ est inférieure à [[$0{,}001$|$0{,}0001$|$0{,}00001$]]. Les physiciens utilisent cette idée pour étudier un pendule.

```tikz petit
%! vue -.35:4.35 -.45:3.75
%! description {Un angle dont la hauteur et l’arc deviennent presque égaux}
%! curseur x = 1.1 [.05:1.2:.01] {$x$} lecture 5
%! calcule s = sin(\x*180/3.14159265)
%! affiche {$x=\num[precision=2,zerofill]{\x}$ et $\sin x\approx\num[precision=4,zerofill]{\s}$}
%! mission {Rendez l’écart plus petit que $0{,}001$.} : \x-\s<.001
\def\vu{0}
\pgfmathsetmacro{\a}{\x*57.29578}
\fill[blue!9] (0,0) -- (4,0) arc (0:\a:4) -- cycle;
\draw[blue,line width=2pt,line cap=round] (0,0) -- (4,0) (0,0) -- (\a:4);
\draw[orange,line width={\vu==2 ? 6 : 3.2},line cap=round] (4,0) arc (0:\a:4);
\draw[violet,line width={\vu==1 ? 6 : 3.2},line cap=round] (\a:4) -- ({4*cos(\a)},0);
\draw[orange,line width=1.4pt] (.7,0) arc (0:\a:.7);
\fill[blue] (0,0) circle (.07) node[below left=0pt] {$O$};
```

=== exercices
## À vous de calculer

- Un angle de $120^\circ$ mesure [[$\dfrac{2\pi}{3}$|$\dfrac{3\pi}{2}$|$\dfrac{\pi}{3}$]] rad.
- Un angle de $\dfrac{3\pi}{4}$ rad mesure [[=135]] degrés.
- Une aiguille de $10$ cm tourne de $1{,}5$ rad. Sa pointe parcourt [[=15]] cm.
- La petite aiguille d’une montre avance de [[=30]] degrés en une heure.

=== bilan
## L’essentiel

::: Mesurer un angle
Un tour : $360^\circ=2\pi$ rad.
Un demi-tour : $180^\circ=\pi$ rad.
Longueur d’un arc : $\ell=r\theta$, avec $\theta$ en radians.
Petit angle : $\sin x\approx x$, avec $x$ en radians.
:::
