# L’ensemble de Mandelbrot

```tikz couverture
%! vue -2.15:.75 -1.25:1.25
%! description {L’ensemble de Mandelbrot et un point qui en suit le bord}
%! etat a=0
%! derive a=24
%! depart
\begin{scope} \clip[rounded corners=.12cm] (-2.12,-1.22) rectangle (.72,1.22); \fractale[dans={-2.15:.75,-1.25:1.25},iterations=220,fond=blue!45!black]{mandelbrot} \end{scope}
\pgfmathsetmacro{\x}{.5*cos(\a)-.25*cos(2*\a)}\pgfmathsetmacro{\y}{.5*sin(\a)-.25*sin(2*\a)}
\fill[orange!40] (\x,\y) circle (.085); \fill[orange,draw=white,line width=1.6pt] (\x,\y) circle (.05);
```

=== carres
## Répéter un carré

Choisissez un nombre. Mettez-le au carré, puis mettez le résultat au carré, et ainsi de suite. On obtient une suite : $x_{n+1}=x_n^2$.

Partez de $x_0=2$ : les nombres suivants sont $4$, $16$ et [[=256]]. La suite s’échappe vers l’infini.

Partez de $0{,}5$ : les nombres se rapprochent de [[=0]]. La frontière entre les deux comportements est en $x_0=$ [[=1]].

```tikz carres
%! vue -.75:6.6 -.75:4.5
%! description {Les premiers termes de la suite des carrés}
%! curseur x = .8 [0:1.5:.01] {$x_0$}
%! affiche {$x_3\vaut[precision=3]{\x^8}$}
%! mission {La suite s’échappe.} : \x>1.05
%! mission {La suite reste à $1$.} : abs(\x-1)<.001
\draw[black!10,line width=1pt] (0,0) grid (6,4);
\draw[black!45,line width=1.3pt,->] (0,0) -- (6.4,0); \draw[black!45,line width=1.3pt,->] (0,0) -- (0,4.4);
\draw[orange,dashed,line width=1.6pt] (0,2) -- (6,2);
\foreach \k in {0,...,6} \node[below=2pt] at (\k,0) {$\k$}; \node[left=2pt] at (0,2) {$1$}; \node[left=2pt] at (0,4) {$2$};
\begin{scope} \clip (-.3,-.2) rectangle (6.3,4.35);
  \foreach \k in {0,...,5} { \pgfmathsetmacro{\u}{min(9,2*\x^(2^\k))}\pgfmathsetmacro{\v}{min(9,2*\x^(2^(\k+1)))} \draw[blue!45,line width=2pt] (\k,\u) -- (\k+1,\v); }
  \foreach \k in {0,...,6} { \pgfmathsetmacro{\u}{min(9,2*\x^(2^\k))} \fill[violet] (\k,\u) circle (.12); }
\end{scope}
```

=== ajouter
## Ajouter un nombre

Changeons un peu la règle : $x_{n+1}=x_n^2+c$, en partant toujours de $x_0=0$. Tout dépend maintenant de $c$.

- Avec $c=1$ : $0$, $1$, $2$, $5$, puis [[=26]]. La suite s’échappe.
- Avec $c=-1$ : $0$, $-1$, $0$, puis [[=-1]]. La suite tourne en rond.

Déplacez $c$ et cherchez les valeurs pour lesquelles la suite reste **bornée**. Elles vont de $-2$ à $\dfrac14$.

```tikz ajouter
%! vue -.95:12.6 -4.1:4.1
%! description {Les treize premiers termes de la suite, selon la valeur de c}
%! curseur c = -.6 [-2.2:.6:.01] {$c$}
%! calcule e = \c<-2 || \c>.25
%! affiche {La suite s’échappe.} si \e==1
%! affiche {La suite reste bornée.} si \e==0
%! mission {Une suite qui tourne en rond} : abs(\c+1)<.006
%! mission {Une suite désordonnée, mais bornée} : \c<-1.45 && \c>=-2
%! mission {Une suite qui s’échappe} : \e==1
\fill[blue!6] (0,-4) rectangle (12.3,4);
\draw[black!40,line width=1.3pt,->] (0,0) -- (12.5,0);
\foreach \v/\l in {-4/-2,-2/-1,0/0,2/1,4/2} { \draw[black!12,line width=1pt] (0,\v) -- (12.3,\v); \node[left=2pt] at (0,\v) {$\l$}; }
\begin{scope} \clip (-.2,-4) rectangle (12.4,4);
  \foreach \k [remember=\X as \p (initially 0),evaluate=\k as \X using {max(-9,min(9,\p*\p+\c))}] in {1,...,12} \draw[blue!45,line width=1.8pt] ({\k-1},{2*\p}) -- (\k,{2*\X});
  \foreach \k [remember=\X as \p (initially 0),evaluate=\k as \X using {max(-9,min(9,\p*\p+\c))}] in {1,...,12} \fill[violet] (\k,{2*\X}) circle (.2);
\end{scope}
\fill[orange] (0,0) circle (.2);
```

=== plan
## Passer au plan complexe

Sur une droite, il y a peu de place. Les nombres **complexes** $z=x+iy$ remplissent un plan entier.

Mettre $z$ au carré a un effet simple : la distance à l’origine est élevée au carré, et l’angle est [[doublé|divisé par deux|conservé]].

Déplacez $z$. À l’intérieur du cercle de rayon $1$, les carrés vont en spirale vers [[$0$|$1$|l’infini]]. À l’extérieur, ils s’échappent.

```tikz plan
%! vue -1.75:1.75 -1.6:1.6
%! description {Les carrés successifs d’un nombre complexe}
%! point Z = (.9,.35) dans -1.4:1.4 -1.4:1.4
%! calcule r = sqrt(\Zx^2+\Zy^2)
%! calcule t = atan2(\Zy,\Zx)
%! affiche {$z=\cplx{\Zx}{\Zy}$, à la distance $\num{\r}$ de l’origine}
%! mission {Les carrés s’échappent.} : \r>1.05
%! mission {Les carrés vont vers $0$.} : \r<.8
\draw[black!9,line width=1pt] (-1.5,-1.5) grid[step=.5] (1.5,1.5);
\draw[black!40,line width=1.2pt] (-1.6,0) -- (1.6,0) (0,-1.6) -- (0,1.6);
\draw[blue,line width=2pt,fill=blue,fill opacity=.07] (0,0) circle (1);
\begin{scope} \clip (-1.75,-1.6) rectangle (1.75,1.6);
  \foreach \k in {0,...,7} { \pgfmathsetmacro{\a}{min(4,\r^(2^\k))}\pgfmathsetmacro{\b}{min(4,\r^(2^(\k+1)))}\pgfmathsetmacro{\s}{\t*2^\k}
    \draw[violet!55,line width=1.7pt] ({\a*cos(\s)},{\a*sin(\s)}) -- ({\b*cos(2*\s)},{\b*sin(2*\s)}); \fill[violet] ({\b*cos(2*\s)},{\b*sin(2*\s)}) circle (.045); }
\end{scope}
\node[above right=3pt] at (Z) {$z$};
```

=== julia
## Les ensembles de Julia

Reprenons $z_{n+1}=z_n^2+c$ dans le plan. Pour chaque départ $z_0$, on regarde si la suite s’échappe.

On colorie en foncé les départs qui restent bornés. C’est l’**ensemble de Julia rempli** de $c$. Gaston Julia l’a étudié en $1918$, sans ordinateur.

Pour $c=0$, on retrouve un [[disque|carré|triangle]]. Déplacez $c$ : la forme se plisse, se troue, puis éclate en poussière.

```tikz julia
%! vue -1.7:1.7 -1.45:1.45
%! description {Un ensemble de Julia et le point c qui le commande}
%! point C = (-.12,.75) dans -1.4:.6 -1.1:1.1 couleur orange
%! affiche {$c=\cplx{\Cx}{\Cy}$}
%! mission {Obtenez un disque.} : \Cx^2+\Cy^2<.004
%! mission {Faites éclater la forme.} : \Cx>.4 || \Cy>1.02 || \Cy<-1.02
\begin{scope} \clip[rounded corners=.13cm] (-1.7,-1.45) rectangle (1.7,1.45); \fractale[dans={-1.7:1.7,-1.45:1.45},c={(\Cx,\Cy)},iterations=160,fond=blue!45!black]{julia} \end{scope}
\node[right=7pt,text=blue!45!black,fill=white,fill opacity=.8,text opacity=1,rounded corners=4pt,inner sep=3pt] at (C) {$c$};
```

=== orbite
## Suivre une orbite

Gardons le départ $z_0=0$ et déplaçons seulement $c$. Les points $z_1$, $z_2$, $z_3$ dessinent une **orbite**.

Selon $c$, l’orbite se pose sur un point, tourne entre plusieurs points, ou s’échappe. Dès qu’un point est à une distance supérieure à [[=2]] de l’origine, il ne revient plus.

```tikz orbite
%! vue -2.15:1.15 -1.5:1.5
%! description {L’orbite de zéro pour un nombre c que l’on déplace}
%! point C = (-.3,.55) dans -1.9:.7 -1.2:1.2 couleur orange
%! affiche {$c=\cplx{\Cx}{\Cy}$}
%! mission {L’orbite saute entre deux points.} : (\Cx+1)^2+\Cy^2<.012
%! mission {L’orbite saute entre trois points.} : (\Cx+.123)^2+(abs(\Cy)-.745)^2<.004
\draw[black!9,line width=1pt] (-2,-1.5) grid[step=.5] (1,1.5);
\draw[black!40,line width=1.2pt] (-2.15,0) -- (1.1,0) (0,-1.5) -- (0,1.5);
\draw[blue!35,dashed,line width=1.5pt] (0,0) circle (2);
\begin{scope} \clip (-2.15,-1.5) rectangle (1.15,1.5);
  \foreach \k [remember=\X as \p (initially 0),remember=\Y as \q (initially 0),evaluate=\k as \X using {max(-9,min(9,\p*\p-\q*\q+\Cx))},evaluate=\k as \Y using {max(-9,min(9,2*\p*\q+\Cy))}] in {1,...,60} { \pgfmathsetmacro{\o}{\k<8 ? 1 : .4} \draw[violet,line width=1.5pt,opacity=\o] (\p,\q) -- (\X,\Y); \fill[violet] (\X,\Y) circle (.035); }
\end{scope}
\fill[blue] (0,0) circle (.05); \node[above left=2pt] at (0,0) {$0$}; \node[above right=4pt] at (C) {$c$};
```

=== decouvrir
## Découvrir la carte

Coloriez maintenant le plan lui-même. En foncé, les nombres $c$ dont l’orbite reste bornée. En couleur, les autres : la teinte dit à quelle vitesse ils s’échappent.

Passez le pinceau sur le plan. Une forme inattendue apparaît.

::: Ensemble de Mandelbrot
C’est l’ensemble des nombres $c$ pour lesquels la suite $z_0=0$, $z_{n+1}=z_n^2+c$ reste bornée.
:::

Le nombre $-1$ appartient à cet ensemble. Le nombre $1$ [[n’y appartient pas|y appartient::Sa suite est $0$, $1$, $2$, $5$, $26$…]].

```tikz decouvrir
%! vue -2.2:.8 -1.25:1.25
%! description {Un pinceau découvre l’ensemble de Mandelbrot}
%! point P = (-1.7,.9) dans -2.15:.75 -1.2:1.2 couleur orange
%! trace P [white,opacity=0] points 3000
%! bascule v = 0 {Tout voir}
%! mission {Passez sur le grand cœur.} : (\Px+.2)^2+\Py^2<.05
%! mission {Passez sur le disque voisin.} : (\Px+1)^2+\Py^2<.02
%! mission {Suivez l’antenne à gauche.} : \Px<-1.6 && abs(\Py)<.1
\begin{scope} \clip[rounded corners=.12cm] (-2.2,-1.25) rectangle (.8,1.25);
\ifnum\v=1 \fractale[dans={-2.2:.8,-1.25:1.25},iterations=250,fond=blue!45!black]{mandelbrot} \else \fractale[dans={-2.2:.8,-1.25:1.25},iterations=250,fond=blue!45!black,pinceau=P,rayon=.2]{mandelbrot} \fi
\end{scope}
\draw[blue!25,line width=1.6pt,rounded corners=.12cm] (-2.2,-1.25) rectangle (.8,1.25);
```

=== plonger
## Plonger dans le bord

Le bord de cette carte est d’une finesse infinie. Agrandissez-le : des spirales, des filaments, puis de petites copies de l’ensemble entier.

Lancez la plongée. Le mot fractale prend ici tout son sens : à chaque échelle, de nouveaux détails [[apparaissent|disparaissent|se répètent à l’identique]].

Mitsuhiro Shishikura a démontré que ce bord a pour dimension $2$. C’est une ligne aussi compliquée qu’une surface.

```tikz plonger
%! vue -1.5:1.5 -1.3:1.3
%! description {Un agrandissement progressif du bord de l’ensemble de Mandelbrot}
%! curseur z = 0 [0:11:.02] {Plongée} lecture 22
%! calcule g = floor(2^\z+.001)
%! affiche {Agrandi $\num[precision=0,1000 sep={\,}]{\g}$ fois}
%! mission {Agrandissez $1000$ fois.} : \g>=1000
\pgfmathsetmacro{\l}{3/2^\z}\pgfmathsetmacro{\n}{160+40*\z}
\begin{scope} \clip[rounded corners=.12cm] (-1.5,-1.3) rectangle (1.5,1.3);
\fractale[dans={-1.5:1.5,-1.3:1.3},centre={(-.743643887,.131825904)},largeur=\l,iterations=\n,fond=blue!45!black]{mandelbrot} \end{scope}
```

=== lien
## De Mandelbrot à Julia

Chaque point $c$ de la carte possède son ensemble de Julia. Promenez $c$ à gauche et regardez à droite.

- Si $c$ est dans l’ensemble de Mandelbrot, l’ensemble de Julia est d’un seul [[morceau|point|triangle]].
- Si $c$ en sort, l’ensemble de Julia se casse en une poussière de points.

L’ensemble de Mandelbrot est donc le catalogue de tous ces dessins.

```tikz lien
%! vue -2.1:4.2 -1.45:1.45
%! description {La carte de Mandelbrot et l’ensemble de Julia du point choisi}
%! point C = (-.76,.1) dans -1.9:.6 -1.15:1.15 couleur orange
%! affiche {$c=\cplx{\Cx}{\Cy}$}
%! mission {Un seul morceau, près de $c=-1$} : (\Cx+1)^2+\Cy^2<.04
%! mission {Une poussière de points} : \Cx>.42 || abs(\Cy)>1.05
\begin{scope} \clip[rounded corners=.2cm] (-2.1,-1.4) rectangle (.75,1.4); \fractale[dans={-2.1:.75,-1.4:1.4},iterations=200,fond=blue!45!black]{mandelbrot} \end{scope}
\begin{scope} \clip[rounded corners=.2cm] (.95,-1.4) rectangle (4.2,1.4); \fractale[dans={.95:4.2,-1.4:1.4},centre={(0,0)},largeur=3.25,c={(\Cx,\Cy)},iterations=140,fond=blue!45!black]{julia} \end{scope}
```

=== monde
## Des fractales utiles

Les ordinateurs dessinent des montagnes, des nuages et des forêts avec quelques lignes de calcul. Le cinéma et les jeux vidéo s’en servent.

- Vos bronches se divisent environ $23$ fois. Leurs alvéoles offrent une surface d’environ $70$ m$^2$.
- Une antenne en forme de fractale tient dans un téléphone et capte plusieurs fréquences.

Faites naître une montagne : cassez chaque segment en son milieu, au hasard, puis recommencez.

```tikz monde
%! vue -4:4 -1.6:2.5
%! description {Une montagne dessinée en cassant des segments au hasard}
%! curseur n = 0 [0:8:.05] {Passages} lecture 9
%! mission {Faites huit passages.} : \n>7.9
\fill[blue!7,rounded corners=.2cm] (-4,-1.6) rectangle (4,2.5);
\fill[orange!55] (2.5,1.55) circle (.42);
\begin{scope} \clip[rounded corners=.2cm] (-4,-1.6) rectangle (4,2.5);
  \begin{scope}[shift={(-4,.1)},xscale=8,yscale=5] \fractale[ordre=\n,graine=7,desordre=.34,fill=violet!32,draw=none]{relief} \end{scope}
  \begin{scope}[shift={(-4,-.5)},xscale=8,yscale=4.4] \fractale[ordre=\n,graine=3,desordre=.32,fill=blue!58,draw=none]{relief} \end{scope}
  \begin{scope}[shift={(-4,-1.1)},xscale=8,yscale=2.6] \fractale[ordre=\n,graine=11,desordre=.3,fill=blue!35!black,draw=none]{relief} \end{scope}
\end{scope}
```

=== exercices
## À vous de calculer

- Avec $c=-2$, la suite est $0$, $-2$, $2$, puis [[=2]]. Elle reste bornée.
- Avec $c=2$, la suite est $0$, $2$, puis [[=6]], puis $38$. Elle s’échappe.
- Un point est à $3$ de l’origine. Son carré en est à [[=9]].
- Un nombre complexe a pour angle $40$°. Son carré a pour angle [[=80]]°.

=== bilan
## L’essentiel

::: Une règle, un monde
On répète $z\mapsto z^2+c$ et on regarde si la suite s’échappe.
Julia : on fixe $c$ et on change le départ.
Mandelbrot : on part de $0$ et on change $c$.
:::

::: Le bord
Aussi fort que l’on agrandisse, on trouve de nouveaux détails.
:::

Une formule très courte suffit à créer une forme sans fin.
