# Les coniques

```tikz couverture
%! vue -2.5:2.5 -2.3:2.3
%! description {Une planète parcourt une ellipse autour d’une étoile}
%! etat m=0
%! derive m=40
%! depart
%! calcule Ea = \m+28.65*sin(\m)
%! calcule Eb = \Ea-(\Ea-28.65*sin(\Ea)-\m)/(1-.5*cos(\Ea))
%! calcule Ec = \Eb-(\Eb-28.65*sin(\Eb)-\m)/(1-.5*cos(\Eb))
%! calcule Ed = \Ec-(\Ec-28.65*sin(\Ec)-\m)/(1-.5*cos(\Ec))
\foreach \k in {.4,.7} \draw[blue!25,line width=1pt] ({1.05*(1-\k)},0) circle ({2.1*\k} and {1.819*\k});
\draw[blue!55,line width=1.6pt] (0,0) circle (2.1 and 1.819);
\fill[orange!25] (1.05,0) circle (.42); \fill[orange] (1.05,0) circle (.27);
\draw[violet!60,line width=1.6pt] (1.05,0) -- ({2.1*cos(\Ed)},{1.819*sin(\Ed)});
\fill[blue] ({2.1*cos(\Ed)},{1.819*sin(\Ed)}) circle (.17);
```

=== coupe
## Un plan coupe un cône

Le faisceau d’une lampe est un cône de lumière. Sur un mur, il dessine une courbe qui dépend de l’inclinaison.

Tournez le plan orange. Quatre familles de courbes apparaissent : ce sont les <<coniques|Les courbes obtenues en coupant un cône par un plan.>>.

- Plan horizontal : la coupe est un [[cercle|carré|triangle]].
- Plan un peu incliné : c’est une **ellipse**.
- Plan parallèle au bord du cône : c’est une **parabole**.
- Plan plus incliné encore : il coupe les deux moitiés du cône. C’est une **hyperbole**.

```tikz coupe
%! vue -3.4:3.5 -2.45:1.95
%! description {Un plan coupe un double cône, et la courbe obtenue est dessinée à côté}
%! curseur a = 20 [0:90:10] {Inclinaison (°)}
%! calcule s = sin(\a)
%! calcule c = cos(\a)
%! calcule u = .2882/(1.7321*\c+\s)
%! calcule w = \a==60 ? 0 : -.9118/(1.7321*\c-\s)
%! calcule o = \a>60 ? -.25-(\u+\w)/2 : .6
%! affiche {Cercle} si \a==0
%! affiche {Ellipse} si \a>0 && \a<60
%! affiche {Parabole} si \a==60
%! affiche {Hyperbole} si \a>60
%! mission {Cercle} : \a==0
%! mission {Parabole} : \a==60
%! mission {Hyperbole} : \a>60
\fill[blue!13] (-1.8,.25) -- (-3.155,-2.1) arc (180:360:1.355 and .24) -- cycle;
\fill[blue!13] (-1.8,.25) -- (-2.61,1.65) arc (180:0:.81 and .15) -- cycle;
\draw[blue,line width=1.8pt] (-3.155,-2.1) -- (-.99,1.65) (-2.61,1.65) -- (-.445,-2.1);
\draw[blue,line width=1.4pt] (-1.8,1.65) circle (.81 and .15) (-3.155,-2.1) arc (180:360:1.355 and .24);
\draw[blue!40,dashed,line width=1.2pt] (-.445,-2.1) arc (0:180:1.355 and .24);
\begin{scope} \clip (-3.35,-2.4) rectangle (-.1,1.9); \draw[orange,line width=3pt] ({-1.62-3.4*\c},{-.35-3.4*\s}) -- ({-1.62+3.4*\c},{-.35+3.4*\s}); \end{scope}
\fill[white] (.15,-2.35) rectangle (3.4,1.85);
\begin{scope} \clip (.15,-2.35) rectangle (3.4,1.85);
\draw[black!9,line width=.9pt] (.15,-2.35) grid[step=.5] (3.4,1.85);
\ifnum\a<60
  \pgfmathsetmacro{\h}{(\u-\w)/2}\pgfmathsetmacro{\m}{(\u+\w)/2}\pgfmathsetmacro{\b}{sqrt((-.6+\m*\s)^2/3-(.18+\m*\c)^2)}
  \filldraw[fill=orange!22,draw=orange,line width=2.8pt] (1.775,{\o+\m}) circle ({\b} and {\h});
\else
  \pgfmathsetmacro{\q}{sqrt(\u+\o+2.5)}
  \filldraw[fill=orange!22,draw=orange,line width=2.8pt] plot[domain=-\q:\q,samples=81,variable=\x] ({1.775+(\x<0?-1:1)*sqrt(max(0,(-.6+(\u-\x*\x)*\s)^2/3-(.18+(\u-\x*\x)*\c)^2))},{\o+\u-\x*\x});
  \ifnum\a>60 \filldraw[fill=orange!22,draw=orange,line width=2.8pt] plot[domain=-1.6:1.6,samples=61,variable=\x] ({1.775+(\x<0?-1:1)*sqrt(max(0,(-.6+(\w+\x*\x)*\s)^2/3-(.18+(\w+\x*\x)*\c)^2))},{\o+\w+\x*\x}); \fi
\fi
\end{scope}
\draw[black!18,rounded corners=6pt,line width=1.2pt] (.15,-2.35) rectangle (3.4,1.85);
```

=== cordeau
## L’ellipse du jardinier

Pour tracer un massif ovale, le jardinier plante deux piquets. Il y attache les bouts d’une corde de $40$ cm, puis fait glisser son bâton en gardant la corde tendue.

Les piquets $F$ et $F'$ sont les <<foyers|Les deux points fixes qui servent à définir l’ellipse.>>. La somme $MF+MF'$ vaut toujours [[=40]] cm.

::: Ellipse
Une ellipse est l’ensemble des points $M$ dont la somme des distances à deux points fixes est constante.
:::

Rapprochez les deux piquets jusqu’à les confondre. L’ellipse devient un [[cercle|segment|point]].

```tikz cordeau
%! vue -2.5:2.5 -2.25:2.35
%! description {Un bâton trace une ellipse en tendant une corde}
%! curseur t = 60 [0:360:2] {Tracé} lecture 6
%! curseur c = 1.4 [0:1.6:.2] {Écart}
%! calcule b = sqrt(4-\c*\c)
%! calcule p = 10*sqrt((2*cos(\t)+\c)^2+(\b*sin(\t))^2)
%! affiche {$MF\approx\num[precision=0]{\p}$ cm et $MF'\approx\num[precision=0]{40-\p}$ cm}
%! mission {Fermez la courbe.} : \t>358
%! mission {Obtenez un cercle.} : \c==0
\coordinate (M) at ({2*cos(\t)},{\b*sin(\t)});
\filldraw[fill=blue!6,draw=blue!18,line width=1.2pt] (0,0) circle (2 and {\b});
\draw[blue,line width=3pt,line cap=round] plot[domain=0:{max(1,\t)},samples=90,variable=\x] ({2*cos(\x)},{\b*sin(\x)});
\draw[violet,line width=1.8pt,line join=round] ({-\c},0) -- (M) -- ({\c},0);
\fill[orange] ({-\c},0) circle (.1) ({\c},0) circle (.1); \fill[blue] (M) circle (.12);
\ifdim\c pt>.3pt \node[below=5pt] at ({-\c},0) {$F$}; \node[below=5pt] at ({\c},0) {$F'$}; \fi \node[above right=3pt] at (M) {$M$};
```

=== epicycles
## Des cercles sur des cercles

Vues de la Terre, les planètes avancent, reculent, puis repartent. Pendant des siècles, les astronomes ont expliqué ces boucles avec un petit cercle posé sur un grand.

À Damas, au XIVe siècle, Ibn al-Shatir a rendu ces modèles très précis.

Changez la vitesse du petit cercle et comptez les boucles. Avec une vitesse de $4$, on obtient [[=3]] boucles.

```tikz epicycles
%! vue -2.4:2.4 -2.3:2.3
%! description {Un point tourne sur un petit cercle qui tourne sur un grand}
%! curseur n = 4 [3:9:1] {Vitesse}
%! curseur t = 150 [0:360:2] {Tour} lecture 8
%! mission {Dessinez cinq boucles.} : \n==6 && \t>358
\draw[black!18,line width=1.2pt] (0,0) circle (1.4);
\coordinate (C) at (\t:1.4);
\draw[blue,line width=2.6pt,line cap=round,line join=round] plot[domain=0:{max(1,\t)},samples=220,variable=\x] ({1.4*cos(\x)+.65*cos(\n*\x)},{1.4*sin(\x)+.65*sin(\n*\x)});
\draw[violet!60,line width=1.4pt] (C) circle (.65); \draw[violet!60,line width=1.4pt] (0,0) -- (C) -- ++({\n*\t}:.65);
\fill[blue!70] (0,0) circle (.13); \fill[violet] (C) circle (.06);
\fill[orange] ($(C)+({\n*\t}:.65)$) circle (.12);
```

=== kepler
## Les planètes de Kepler

En 1609, Johannes Kepler simplifie tout. Une planète suit une ellipse, et le Soleil occupe l’un des foyers.

Voici une planète imaginaire, dont l’année dure douze mois. Lancez l’animation : chaque mois, la planète balaie une part de couleur.

Les douze parts n’ont pas la même forme, mais elles ont la même [[aire|largeur|longueur]]. La planète va donc plus vite quand elle est [[près du Soleil|loin du Soleil|au milieu de sa course]].

::: Lois de Kepler
Chaque planète décrit une ellipse dont le Soleil occupe un foyer.
En des durées égales, le segment du Soleil à la planète balaie des aires égales.
:::

```tikz kepler
%! vue -2.4:2.4 -2.1:2.1
%! description {Une planète balaie chaque mois la même aire}
%! curseur t = 2.5 [0:12:.05] {Mois} lecture 10
%! calcule m = 30*\t
%! calcule Ea = \m+28.65*sin(\m)
%! calcule Eb = \Ea-(\Ea-28.65*sin(\Ea)-\m)/(1-.5*cos(\Ea))
%! calcule Ec = \Eb-(\Eb-28.65*sin(\Eb)-\m)/(1-.5*cos(\Eb))
%! calcule Ed = \Ec-(\Ec-28.65*sin(\Ec)-\m)/(1-.5*cos(\Ec))
%! mission {Faites le tour du Soleil.} : \t>11.9
\foreach \k/\p/\q in {0/0.0/52.83,1/52.83/88.64,2/88.64/115.79,3/115.79/138.85,4/138.85/159.86,5/159.86/180.0,6/180.0/200.14,7/200.14/221.15,8/221.15/244.21,9/244.21/271.36,10/271.36/307.17,11/307.17/360.0} {
  \pgfmathsetmacro{\r}{min(\q,\Ed)}
  \ifdim\t pt>\k pt \ifodd\k \fill[orange!38] (1.05,0) -- plot[domain=\p:\r,samples=16,variable=\x] ({2.1*cos(\x)},{1.819*sin(\x)}) -- cycle; \else \fill[blue!26] (1.05,0) -- plot[domain=\p:\r,samples=16,variable=\x] ({2.1*cos(\x)},{1.819*sin(\x)}) -- cycle; \fi \fi
}
\draw[blue!60,line width=1.6pt] (0,0) circle (2.1 and 1.819);
\fill[orange!30] (1.05,0) circle (.3); \fill[orange] (1.05,0) circle (.2);
\fill[blue] ({2.1*cos(\Ed)},{1.819*sin(\Ed)}) circle (.13);
```

=== parabole
## Le secret des antennes

Une antenne parabolique reçoit des rayons presque parallèles, venus d’un satellite. La forme de la **parabole** les renvoie tous vers un seul point : son foyer.

Il y a mille ans, Ibn al-Haytham étudiait déjà ces miroirs, qui concentrent la lumière du Soleil.

Montez et descendez le capteur pour recevoir le meilleur signal. Il faut le placer [[au foyer|au sommet de la parabole|le plus haut possible]].

```tikz antenne
%! vue -2.8:2.8 -.35:3.1
%! description {Des rayons parallèles se réfléchissent vers le foyer d’une parabole}
%! point C = (0,2.2) sur axe y dans -2.5:2.5 .3:2.6 pas .1
%! montre C -- (0,1.5)
%! calcule s = 100*exp(-(\Cy-1)^2/.12)
%! affiche {Signal reçu : $\num[precision=0]{\s}\,\%$}
%! mission {Recevez $100\,\%$ du signal.} : abs(\Cy-1)<.01
\foreach \x in {-2.4,-1.8,-1.2,-.6,.6,1.2,1.8,2.4} {
  \pgfmathsetmacro{\y}{\x*\x/4}
  \draw[orange!80,line width=1.5pt] (\x,3.05) -- (\x,\y) -- (0,1); \draw[orange!35,line width=1.2pt] (0,1) -- ({-.35*\x},{1+.35*(1-\y)});
}
\draw[blue,line width=4.5pt,line cap=round] plot[domain=-2.7:2.7,samples=60,variable=\x] (\x,{\x*\x/4});
\draw[blue!45,line width=1.6pt] (0,0) -- (C);
\fill[violet] (C) circle (.17);
```

=== hyperbole
## Écouter avec deux micros

Jetez deux cailloux dans l’eau. Les ronds grandissent à la même vitesse, mais le premier caillou est tombé plus tôt.

Les ronds se croisent en deux points. Ces points suivent une **hyperbole** : la différence $MF-MF'$ reste [[constante|de plus en plus grande|nulle]].

::: Hyperbole
Une hyperbole est l’ensemble des points $M$ pour lesquels $|MF-MF'|$ est constant.
:::

Deux micros entendent le même bruit avec un petit décalage. La source est donc sur une hyperbole. Un troisième micro permet de la localiser.

```tikz ondes
%! vue -2.9:3.1 -2.6:2.6
%! description {Deux ondes circulaires se croisent sur une hyperbole}
%! curseur s = 1.8 [1.3:3.6:.02] {Temps} lecture 6
%! calcule x = \s*.5385
%! calcule y = sqrt(max(0,(\s+.7)^2-(\x+1.3)^2))
%! affiche {$MF-MF'=\num[precision=1]{\s+.7}-\num[precision=1]{\s-.7}=1{,}4$}
%! mission {Tracez la courbe.} : \s>3.5
\foreach \k/\o in {.35/.16,.7/.1} { \draw[orange,opacity=\o,line width=1.6pt] (-1.3,0) circle ({max(.01,\s+.7-\k)}); \ifdim\s pt>1.45pt \draw[blue,opacity=\o,line width=1.6pt] (1.3,0) circle ({max(.01,\s-.7-\k)}); \fi }
\draw[orange!75,line width=2pt] (-1.3,0) circle ({\s+.7}); \draw[blue!65,line width=2pt] (1.3,0) circle ({\s-.7});
\ifdim\s pt>1.31pt \draw[violet,line width=3.2pt,line cap=round] plot[domain={-sqrt(\s-1.3)}:{sqrt(\s-1.3)},samples=61,variable=\q] ({(1.3+\q*\q)*.5385},{(\q<0?-1:1)*sqrt(max(0,(2+\q*\q)^2-((1.3+\q*\q)*.5385+1.3)^2))}); \fi
\fill[orange] (-1.3,0) circle (.1) node[below=5pt] {$F$}; \fill[blue] (1.3,0) circle (.1) node[below=5pt] {$F'$};
\fill[violet] (\x,\y) circle (.12) (\x,{-\y}) circle (.12);
```

=== canon
## Le canon de Newton

Au sommet d’une très haute montagne, Isaac Newton imagine un canon. Plus le boulet part vite, plus il tombe loin.

À $7{,}9$ km/s, il tombe sans cesse, mais la Terre s’arrondit autant sous lui. Il est en orbite : sa trajectoire est un [[cercle|carré|segment]].

- Un peu plus vite, la trajectoire est une [[ellipse|parabole|droite]].
- Au-delà de $11{,}2$ km/s environ, le boulet s’échappe et ne revient plus.

Un satellite n’est donc pas « sans gravité » : il tombe en permanence.

```tikz canon
%! vue -3.1:3.1 -3.5:1.9
%! description {Un boulet lancé du haut d’une montagne}
%! curseur v = .7 [.4:1.6:.1] {Force}
%! curseur q = 1 [0:1:.01] {Vol} lecture 4
%! calcule e = \v*\v-1
%! calcule p = 1.25*\v*\v
%! calcule z = \v<.95 ? acos((\p-1)/\e) : (\e>=1 ? acos(-1/\e)-6 : 360)
%! calcule o = \q*\z
%! affiche {Vitesse : $\num[precision=1,zerofill]{7.9*\v}$ km/s}
%! mission {Orbite circulaire} : \v==1
%! mission {Orbite en ellipse} : \v>1.05 && \v<1.41
%! mission {Le boulet s’échappe.} : \v>1.42
\foreach \x/\y/\r in {-2.7/1.5/.03,2.5/1.6/.04,-2.4/-2.9/.035,2.8/-2.2/.03,1.7/1.4/.025,-2.8/-.8/.03} \fill[violet!45] (\x,\y) circle (\r);
\filldraw[fill=violet!30,draw=violet!60,line width=1pt,line join=round] (-.3,.93) -- (-.07,1.21) -- (.07,1.21) -- (.3,.93) -- cycle;
\shade[ball color=blue!45!white] (0,0) circle (1); \draw[blue,line width=1.6pt] (0,0) circle (1);
\draw[orange!32,line width=1.6pt,dashed] plot[domain=0:\z,samples=160,variable=\x] ({\p/(1+\e*cos(\x))*sin(\x)},{\p/(1+\e*cos(\x))*cos(\x)});
\draw[orange,line width=2.6pt,line cap=round] plot[domain=0:{max(.5,\o)},samples=160,variable=\x] ({\p/(1+\e*cos(\x))*sin(\x)},{\p/(1+\e*cos(\x))*cos(\x)});
\draw[black!75,line width=4.5pt,line cap=round] (-.1,1.25) -- (.12,1.25);
\fill[orange] ({\p/(1+\e*cos(\o))*sin(\o)},{\p/(1+\e*cos(\o))*cos(\o)}) circle (.1);
```

=== exercices
## À vous de choisir

- Une corde de $50$ cm est tendue entre les deux foyers d’une ellipse. Si $MF=18$ cm, alors $MF'=$ [[=32]] cm.
- Une ellipse dont les deux foyers sont confondus est [[un cercle|une parabole|une hyperbole]].
- Un plan parallèle au bord du cône donne [[une parabole|une ellipse|un cercle]].
- Le Soleil est placé [[à un foyer|au centre|au bord::Relisez la première loi de Kepler.]] de l’orbite de la Terre.

=== bilan
## L’essentiel

::: Quatre courbes, un seul cône
Cercle : tous les points sont à la même distance du centre.
Ellipse : la somme des distances aux foyers est constante.
Parabole : elle renvoie les rayons parallèles vers son foyer.
Hyperbole : la différence des distances aux foyers est constante.
:::

Du compas à l’orbite des satellites, vous avez suivi une seule idée : une distance qui obéit à une règle.
