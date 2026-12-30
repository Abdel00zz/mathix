# L’ensemble $\mathbb C$ et la forme algébrique

```tikz couverture
%! vue -2.5:2.5 -2.3:2.3
%! description {Un point voyage dans le plan avec ses deux projections}
%! etat a=20
%! derive a=32
%! depart
\pgfmathsetmacro{\x}{1.8*cos(\a)}\pgfmathsetmacro{\y}{1.55*sin(2*\a)}
\foreach \u in {-2,...,2} \foreach \v in {-2,...,2} \fill[blue!28] (\u,\v) circle (.035);
\draw[blue!30,line width=1.1pt] (-2.35,0) -- (2.35,0) (0,-2.15) -- (0,2.15);
\draw[blue!30,line width=1.2pt] plot[domain=0:360,samples=90,variable=\k] ({1.8*cos(\k)},{1.55*sin(2*\k)});
\draw[orange,line width=4pt,line cap=round] (0,0) -- (\x,0);
\draw[violet,line width=4pt,line cap=round] (0,0) -- (0,\y);
\draw[blue!55,dashed,line width=1.2pt] (\x,0) -- (\x,\y) -- (0,\y);
\draw[blue,line width=2pt] (0,0) -- (\x,\y);
\fill[blue] (\x,\y) circle (.16); \fill[white] (\x,\y) circle (.06);
```

=== manque
## Une équation sans solution

Le son d’un casque, le courant d’une prise, l’image qui tourne sur un téléphone : les ingénieurs décrivent tout cela avec des nombres nouveaux.

Tout commence par une équation. Déplacez la droite et comptez les points communs avec la courbe de $x\mapsto x^2$.

Quand $c$ est négatif, la droite ne touche plus la courbe. Dans $\mathbb R$, un carré n’est jamais négatif.

L’équation $x^2=-1$ a donc, dans $\mathbb R$, [[aucune solution|une solution|deux solutions::Deux solutions existent quand $c$ est strictement positif.]].

```tikz carres
%! vue -3.3:3.3 -2.6:5.3
%! description {Une parabole et une droite horizontale mobile}
%! curseur c = 0 [-2:4:.5] {$c$}
%! affiche {$x^2=\num{\c}$ : deux solutions réelles} si \c>0
%! affiche {$x^2=0$ : une seule solution réelle} si \c==0
%! affiche {$x^2=\num{\c}$ : aucune solution réelle} si \c<0
%! mission {Deux points communs} : \c>0
%! mission {Aucun point commun} : \c<0
\foreach \k in {-2,-1,...,4} \draw[blue!10,line width=.8pt] (-3.1,\k) -- (3.1,\k);
\foreach \k in {-3,-2,...,3} \draw[blue!10,line width=.8pt] (\k,-2.4) -- (\k,5);
\draw[black!45,line width=1pt,->] (-3.2,0) -- (3.25,0); \draw[black!45,line width=1pt,->] (0,-2.5) -- (0,5.2);
\draw[blue,line width=2.8pt,line cap=round] plot[domain=-2.23:2.23,samples=70,variable=\x] (\x,{\x*\x});
\draw[orange,line width=2.6pt] (-3.1,\c) -- (3.1,\c);
\pgfmathsetmacro{\r}{sqrt(max(0,\c))}
\ifdim\c pt<0pt \else \draw[orange,dashed,line width=1.2pt] (\r,\c) -- (\r,0) (-\r,\c) -- (-\r,0); \fill[orange] (\r,\c) circle (.12) (-\r,\c) circle (.12); \fi
```

=== tour
## Un quart de tour

Sur la droite des nombres, multiplier par $-1$ fait passer de l’autre côté de zéro. La flèche de $1$ fait un **demi-tour** et arrive en $-1$.

Et si l’on s’arrêtait à mi-chemin ? La flèche quitte la droite. Elle montre un nombre nouveau, noté $i$.

Multiplier par $i$, c’est faire un quart de tour. Deux quarts de tour font un demi-tour, donc $i\times i=$ [[$-1$|$1$::Un demi-tour change le signe de $1$.|$0$]].

::: Définition
L’ensemble $\mathbb C$ des nombres complexes contient $\mathbb R$ et un nombre $i$ tel que $i^2=-1$.
On y calcule avec les mêmes règles que dans $\mathbb R$.
:::

```tikz tour
%! vue -2:2 -.62:1.75
%! description {Une flèche tourne de 1 jusqu’à −1 en passant par i}
%! curseur t = 0 [0:180:5] {Rotation} lecture 5
%! mission {Quart de tour} : abs(\t-90)<2
%! mission {Demi-tour} : \t>178
\draw[black!35,line width=1.2pt] (-1.9,0) -- (1.9,0);
\foreach \k in {-1,0,1} { \draw[black!55,line width=1.2pt] (\k,.06) -- (\k,-.06); \node[below=4pt] at (\k,-.05) {$\k$}; }
\draw[black!22,dashed,line width=1.1pt] (1.35,0) arc (0:180:1.35);
\fill[blue!12] (0,0) -- (.5,0) arc (0:\t:.5) -- cycle; \draw[blue,line width=1.8pt] (.5,0) arc (0:\t:.5);
\draw[violet,opacity={\t>88 ? .55 : .12},line width=1.2pt] (0,0) -- (0,1.35);
\node[violet,above=3pt,opacity={\t>88 ? 1 : .15}] at (0,1.35) {$i$};
\draw[orange,opacity=.35,line width=2.4pt,->] (0,0) -- (1.35,0);
\draw[blue,line width=3.4pt,->,line cap=round] (0,0) -- (\t:1.35);
\fill[black] (0,0) circle (.05);
```

=== forme
## Deux réels dans un seul nombre

En ajoutant un réel et un multiple de $i$, on sort de la droite et on remplit tout un plan. Déplacez le point pour écrire d’autres nombres.

::: Définition
Tout nombre complexe $z$ s’écrit d’une seule façon $z=x+iy$, avec $x$ et $y$ réels. C’est sa **forme algébrique**.
$x$ est la partie réelle : $x=\operatorname{Re}(z)$.
$y$ est la partie imaginaire : $y=\operatorname{Im}(z)$.
:::

La ((orange partie réelle|place.vu=1)) se lit sur l’axe horizontal. La ((violet partie imaginaire|place.vu=2)) se lit sur l’axe vertical, et c’est un nombre réel.

Pour $z=5-i$, on lit $\operatorname{Re}(z)=$ [[=5]] et $\operatorname{Im}(z)=$ [[$-1$|$-i$::La partie imaginaire est un réel : on n’y écrit jamais $i$.|$1$::Le signe appartient au coefficient de $i$.]].

```tikz place
%! vue -4.5:4.5 -3.5:3.6
%! description {Un point du plan et ses deux projections}
%! point M = (2,1) dans -4:4 -3:3 pas 1
%! montre M -- (-3,2)
%! affiche {$z=\cplx{\Mx}{\My}$}
%! mission {Placez $-3+2i$.} : \Mx==-3 && \My==2
%! mission {Placez $4-i$.} : \Mx==4 && \My==-1
\def\vu{0}
\repere[complexe]{-4.4:4.4}{-3.4:3.4}
\draw[blue!50,dashed,line width=1.2pt] (\Mx,0) -- (M) -- (0,\My);
\draw[orange,line width={\vu==1 ? 7 : 4},line cap=round] (0,0) -- (\Mx,0);
\draw[violet,line width={\vu==2 ? 7 : 4},line cap=round] (0,0) -- (0,\My);
\draw[blue,line width=2pt] (0,0) -- (M);
```

=== familles
## Réels et imaginaires purs

Deux familles se repèrent d’un coup d’œil.

- Si $y=0$, alors $z=x$ est un nombre **réel**. Son point est sur l’axe horizontal.
- Si $x=0$, alors $z=iy$ est un <<imaginaire pur|Un complexe dont la partie réelle est nulle. L’ensemble des imaginaires purs se note iℝ.>>. Son point est sur l’axe vertical.

Reliez chaque nombre à sa famille. Pensez à calculer d’abord ce qui peut l’être.

Un seul nombre appartient aux deux familles : c’est [[=0]].

```tikz ranger
%! vue -.25:7.95 -.4:5.6
%! description {Cinq nombres à relier à leur famille}
%! prise A = (1,5) 2x.85 {$\sqrt2$}
%! prise B = (1,3.8) 2x.85 {$-4i$}
%! prise C = (1,2.6) 2x.85 {$2i-7$}
%! prise D = (1,1.4) 2x.85 {$3i^2$}
%! prise E = (1,.2) 2x.85 {$1+3i$}
%! cible K = (5.95,4.4) 3.7x.95 {Réel}
%! cible L = (5.95,2.6) 3.7x.95 {Imaginaire pur}
%! cible N = (5.95,.8) 3.7x.95 {Ni l’un ni l’autre}
%! verifie {Vérifier} si \A*\B*\C*\D*\E>0
%! mission {Cinq nombres bien rangés} : \A==1 && \B==2 && \C==3 && \D==1 && \E==3
%! conseil {Calculez $3i^2$ : que vaut $i^2$ ?} si \D!=1
%! conseil {$-4i=0-4i$ : sa partie réelle est nulle.} si \B!=2
%! conseil {Un nombre avec deux parties non nulles n’est ni réel, ni imaginaire pur.}
```

=== egalite
## Égalité de deux complexes

Deux complexes sont égaux quand leurs points se superposent. Il faut donc comparer deux fois.

::: Propriété
Pour $x$, $y$, $x'$, $y'$ réels : $x+iy=x'+iy'$ équivaut à $x=x'$ et $y=y'$.
En particulier, $x+iy=0$ équivaut à $x=0$ et $y=0$.
:::

Cherchons les réels $x$ et $y$ tels que $2x+(y-1)i=(y+1)+xi$. Réglez les curseurs pour superposer les deux points.

Le calcul confirme la figure. On compare les parties réelles : $2x=y+1$. On compare les parties imaginaires : $y-1=x$.

On remplace $y$ par $x+1$ dans la première égalité. On trouve $x=$ [[=2]] et $y=$ [[=3]].

```tikz egaux
%! vue -1.2:8.7 -2.4:5
%! description {Deux points qui dépendent de x et de y}
%! curseur x = 0 [0:4:1] {$x$}
%! curseur y = 1 [0:4:1] {$y$}
%! calcule px = 2*\x
%! calcule py = \y-1
%! calcule qx = \y+1
%! calcule qy = \x
%! affiche {$\cplx{\px}{\py}$ et $\cplx{\qx}{\qy}$}
%! mission {Superposez les deux points.} : \x==2 && \y==3
\repere[complexe,pas=2]{-1:8.5}{-2.2:4.8}
\draw[orange!70,dashed,line width=1.2pt] (\px,0) -- (\px,\py) -- (0,\py);
\draw[blue!60,dashed,line width=1.2pt] (\qx,0) -- (\qx,\qy) -- (0,\qy);
\fill[orange] (\px,\py) circle (.22);
\draw[blue,line width=2.6pt] (\qx,\qy) circle (.34);
```

=== parametre
## Choisir le bon paramètre

À chaque réel $m$, on associe $z=(m^2-4)+(m-3)i$. Quand $m$ varie, le point glisse sur une courbe.

Arrêtez-le sur l’axe horizontal, puis sur l’axe vertical.

- $z$ est réel si $m-3=0$, donc si $m=$ [[=3]]. Alors $z=$ [[=5]].
- $z$ est imaginaire pur si $m^2-4=0$, donc si [[$m=2$ ou $m=-2$|$m=2$::L’équation $m^2=4$ a deux solutions.|$m=4$]].

```tikz parametre
%! vue -5.2:6.4 -6.2:2
%! description {Un point glisse sur une parabole couchée quand m varie}
%! curseur m = 0 [-3:3:.5] {$m$}
%! calcule a = \m*\m-4
%! calcule b = \m-3
%! affiche {$z=\cplx{\a}{\b}$}
%! mission {$z$ est réel} : \m==3
%! mission {$z$ est imaginaire pur} : abs(\m)==2
\repere[complexe,pas=2]{-5:6.2}{-6:1.8}
\draw[blue!35,line width=2pt] plot[domain=-3.1:3.1,samples=70,variable=\k] ({\k*\k-4},{\k-3});
\draw[orange,line width=3.4pt,line cap=round] (0,0) -- (\a,0);
\draw[violet,line width=3.4pt,line cap=round] (0,0) -- (0,\b);
\draw[blue!50,dashed,line width=1.1pt] (\a,0) -- (\a,\b) -- (0,\b);
\fill[blue] (\a,\b) circle (.2);
```

=== exercices
## À vous de calculer

- La partie imaginaire de $2i-7$ est [[=2]].
- La partie réelle de $-4i$ est [[=0]].
- Le nombre $5+i^2$ est [[réel|imaginaire pur|ni l’un ni l’autre::Remplacez $i^2$ par $-1$.]].
- Si $x$ et $y$ sont réels et $x-2+(y+1)i=0$, alors $x=$ [[=2]] et $y=$ [[=-1]].

=== bilan
## L’essentiel

::: Forme algébrique
$i^2=-1$.
Tout complexe s’écrit $z=x+iy$, avec $x$ et $y$ réels.
$z$ est réel si $\operatorname{Im}(z)=0$, imaginaire pur si $\operatorname{Re}(z)=0$.
Deux complexes sont égaux si leurs parties réelles sont égales et leurs parties imaginaires aussi.
:::
