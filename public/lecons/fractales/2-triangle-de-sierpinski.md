# Le triangle de Sierpinski

```tikz couverture
%! vue -2.35:2.35 -.95:2.85
%! description {Un triangle de Sierpinski naît de points tirés au hasard}
%! etat t=0
%! derive t=1
%! depart
\pgfmathsetmacro{\k}{min(30000,floor(60*exp(1.1*min(\t,6))))}
\fractale[dans={-2.3:2.3,-1.85:2.75},points=\k,sommets=3,depart={(0,1)},teintes={blue,violet,orange},epaisseur=2.2]{chaos}
```

=== pascal
## Les nombres pairs de Pascal

Le triangle de Sierpinski apparaît là où on ne l’attend pas. Trois chemins très différents y mènent. Le premier est un tableau de nombres.

Dans le <<triangle de Pascal|Un tableau de nombres connu en Perse, en Chine et au Maghreb bien avant Blaise Pascal.>>, chaque nombre est la somme des deux nombres placés juste au-dessus. Ainsi, sous $10$ et $5$, on écrit [[=15]].

Al-Karaji le décrivait déjà vers l’an $1000$. Au Maroc, Ibn al-Banna l’a utilisé pour compter des combinaisons.

Touchez tous les nombres **pairs**.

```tikz pascal
%! vue -4.3:4.3 -7.6:.7
%! description {Les huit premières lignes du triangle de Pascal, à toucher}
%! touche p = 0 fois 36 {Nombre}
%! calcule b = \p[4]+\p[11]+\p[12]+\p[13]+\p[17]+\p[18]+\p[22]+\p[24]+\p[26]
%! verifie {Vérifier} si \pn>0
%! mission {Tous les pairs sont trouvés.} : \pn==9 && \b==9
%! conseil {Un nombre pair se termine par $0$, $2$, $4$, $6$ ou $8$.}
\colorlet{pale}{blue!35}
\foreach \v [count=\i from 0] in {1,1,1,1,2,1,1,3,3,1,1,4,6,4,1,1,5,10,10,5,1,1,6,15,20,15,6,1,1,7,21,35,35,21,7,1} {
  \pgfmathsetmacro{\l}{floor((sqrt(8*\i+1)-1)/2+1e-6)}\pgfmathsetmacro{\k}{\i-\l*(\l+1)/2}\pgfmathsetmacro{\q}{\p[\i]}\pgfmathsetmacro{\c}{100*\q}
  \filldraw[touche={p:\i},fill=orange!\c!white,draw=orange!\c!pale,line width=1.4pt] ({\k-\l/2},{-.95*\l}) circle (.43);
  \node[text={\q==1 ? "white" : "black"}] at ({\k-\l/2},{-.95*\l}) {$\v$};
}
```

=== impairs
## Des centaines de lignes

Effacez les nombres pairs et coloriez les nombres impairs. Ajoutez des lignes : les nombres deviennent des points, puis un dessin.

Voici pourquoi ce motif se répète.

- Impair $+$ impair donne un nombre [[pair|impair::Essayez $3+5$.]].
- Pair $+$ pair donne un nombre [[pair|impair::Essayez $4+6$.]].

Les nombres pairs forment donc des triangles vides. Les huit premières lignes contiennent $27=3^3$ nombres impairs. Les seize premières en contiennent $3^4=$ [[=81]].

```tikz impairs
%! vue -2.35:2.35 -.05:4.1
%! description {Le triangle de Pascal, nombres impairs en couleur}
%! curseur k = 3 [2:8:1] {Doubler les lignes} lecture 6
%! calcule l = 2^\k
%! affiche {$\num{\l}$ lignes, $\num{3^\k}$ nombres impairs}
%! mission {Affichez $256$ lignes.} : \k==8
\fractale[dans={-2.3:2.3,0:4},lignes=\l,n=2,teintes={blue!10,violet}]{pascal}
```

=== multiples
## Changer de diviseur

Remplacez $2$ par un autre nombre $n$. En orange, les multiples de $n$ ; en bleu clair, les autres nombres.

Pour $n=3$, $5$ ou $7$, le motif est très net. Ces nombres sont [[premiers|pairs|carrés::Ils n’ont que deux diviseurs : $1$ et eux-mêmes.]]. Pour $n=6$, les motifs de $2$ et de $3$ se mélangent.

```tikz multiples
%! vue -2.35:2.35 -.05:4.1
%! description {Les multiples de n dans le triangle de Pascal}
%! curseur n = 3 [2:12:1] {Diviseur $n$}
%! curseur l = 60 [10:150:1] {Lignes} lecture 6
%! mission {Multiples de $5$ sur $100$ lignes} : \n==5 && \l>=100
\fractale[dans={-2.3:2.3,0:4},lignes=\l,n=\n]{pascal}
```

=== regle
## Le jeu du chaos

Deuxième chemin : le hasard. Placez un point n’importe où, puis suivez cette règle.

- Tirez au sort l’un des trois sommets.
- Avancez jusqu’au **milieu** du chemin qui mène à ce sommet.
- Marquez le point, puis recommencez.

Si le point est à $8$ cm du sommet choisi, il s’en trouve ensuite à [[=4]] cm.

```tikz regle
%! vue -2.3:2.3 -1.5:2.35
%! description {Un point avance chaque fois de la moitié du chemin vers un sommet}
%! curseur n = 1 [0:12:1] {Sauts} lecture 8
%! mission {Faites douze sauts.} : \n==12
\coordinate (S0) at (0,2); \coordinate (S1) at (-1.9,-1.2); \coordinate (S2) at (1.9,-1.2);
\draw[blue!25,line width=1.6pt] (S0) -- (S1) -- (S2) -- cycle;
\foreach \s [count=\i,remember=\X as \px (initially .55),remember=\Y as \py (initially -.35),evaluate=\s as \X using {(\px+(\s==0 ? 0 : \s==1 ? -1.9 : 1.9))/2},evaluate=\s as \Y using {(\py+(\s==0 ? 2 : -1.2))/2}] in {1,0,0,2,1,1,2,0,1,2,2,0} {
  \ifnum\i<\n \draw[violet!30,line width=1.3pt] (\px,\py) -- (\X,\Y); \fill[violet] (\X,\Y) circle (.075); \fi
  \ifnum\i=\n \draw[orange!60,dashed,line width=1.6pt] (\X,\Y) -- (S\s); \draw[orange,line width=2.6pt] (\px,\py) -- (\X,\Y); \fill[orange] (\X,\Y) circle (.12); \draw[orange,line width=2pt] (S\s) circle (.24); \fi
}
\fill[black] (.55,-.35) circle (.09);
\foreach \k in {0,1,2} \fill[blue] (S\k) circle (.13);
```

=== chaos
## Des milliers de sauts

Quelques points ne montrent rien. Continuez jusqu’à $10\,000$ sauts et regardez le dessin.

Le hasard choisit le chemin, mais la règle choisit la forme. Le point évite toujours le grand triangle du [[milieu|haut|bas]].

Chaque couleur indique le dernier sommet tiré. Chaque tiers coloré est une copie du tout, réduite de [[moitié|un tiers|un quart]].

```tikz chaos
%! vue -2.35:2.35 -.95:2.85
%! description {Des points tirés au hasard dessinent un triangle de Sierpinski}
%! curseur k = 1 [0:4.6:.02] {Sauts} lecture 8
%! calcule n = floor(10^\k+.001)
%! affiche {$\num[precision=0,1000 sep={\,}]{\n}$ sauts}
%! mission {Dépassez $10\,000$ sauts.} : \n>10000
\fractale[dans={-2.3:2.3,-1.85:2.75},points=\n,sommets=3,depart={(0,1)},teintes={blue,violet,orange},epaisseur={\k<2.5 ? 5 : \k<3.5 ? 3 : 1.8}]{chaos}
\foreach \a/\c in {90/blue,210/violet,330/orange} \fill[\c] ({2.3/1.05*cos(\a)},{.45+2.3/1.05*sin(\a)}) circle (.1);
```

=== variantes
## Inventer sa fractale

Avec quatre sommets, les points remplissent tout le carré : aucun motif. Interdisez de tirer deux fois de suite le même sommet, et une fractale apparaît.

Changez aussi le saut. Avec cinq ou six sommets, avancez de plus de la moitié du chemin.

Un saut de $\dfrac23$ laisse derrière lui [[$\dfrac13$|$\dfrac23$|$\dfrac12$]] du chemin. Chaque copie est donc réduite trois fois.

```tikz variantes
%! vue -2.35:2.35 -2.3:2.3
%! description {Un jeu du chaos dont on règle les sommets et le saut}
%! curseur s = 4 [3:8:1] {Sommets}
%! curseur r = .5 [.4:.75:.005] {Saut}
%! bascule v = 0 {Jamais deux fois le même sommet}
%! mission {Quatre sommets, sans répéter} : \s==4 && \v==1
%! mission {Six sommets, un saut de $\frac23$} : \s==6 && abs(\r-.667)<.012
\ifnum\v=1
  \fractale[dans={-2.3:2.3,-2.3:2.3},points=40000,sommets=\s,rapport=\r,sans repeter,teintes={blue,violet,orange},epaisseur=1.4]{chaos}
\else
  \fractale[dans={-2.3:2.3,-2.3:2.3},points=40000,sommets=\s,rapport=\r,teintes={blue,violet,orange},epaisseur=1.4]{chaos}
\fi
```

=== automate
## Des cases qui se copient

Troisième chemin : une règle aveugle. On part d’une ligne avec une seule case allumée, puis on écrit la ligne suivante en dessous.

Une case regarde les trois cases du dessus : à gauche, au milieu, à droite. Chacune est allumée ou éteinte, donc il y a $2^3=$ [[=8]] situations.

Touchez les huit réponses pour changer la règle. On obtient ainsi $2^8=$ [[=256]] règles, étudiées par Stephen Wolfram dans les années $1980$.

```tikz automate
%! vue -4.1:4.1 -4.35:1.65
%! description {Huit réponses à choisir et le dessin produit par la règle}
%! touche r = 0,1,0,1,1,0,1,0 {Réponse}
%! calcule n = \r[0]+2*\r[1]+4*\r[2]+8*\r[3]+16*\r[4]+32*\r[5]+64*\r[6]+128*\r[7]
%! affiche {Règle numéro $\num{\n}$}
%! mission {Trouvez la règle $30$.} : \n==30
\colorlet{pale}{black!30}
\foreach \i in {0,...,7} {
  \pgfmathsetmacro{\x}{3.5-\i}
  \foreach \b/\d in {4/-.28,2/0,1/.28} { \pgfmathsetmacro{\e}{100*mod(floor(\i/\b+.001),2)} \filldraw[fill=blue!\e!white,draw=blue!40,line width=.9pt] ({\x+\d-.14},1.2) rectangle ++(.28,.28); }
  \pgfmathsetmacro{\q}{100*\r[\i]}
  \filldraw[touche={r:\i},fill=orange!\q!white,draw=orange!\q!pale,line width=1.4pt,rounded corners=3pt] ({\x-.27},.5) rectangle ++(.54,.54);
}
\fractale[dans={-4:4,-4.3:0},lignes=64,regle=\n,teintes={violet,blue!7}]{automate}
```

=== coquillage
## Le dessin d’un coquillage

La règle $90$ redonne le triangle de Sierpinski. La règle $30$ donne un dessin presque imprévisible.

Des coquillages comme le cône textile portent un motif qui ressemble à celui de la règle $30$. Leur coquille grandit ligne après ligne, et chaque cellule réagit à ses voisines.

Le numéro d’une règle s’écrit en binaire : $30=16+8+4+2$. Il faut donc allumer [[=4]] réponses pour l’obtenir.

```tikz coquillage
%! vue -2.5:2.5 -.35:4.9
%! description {Un coquillage dont le motif grandit ligne après ligne}
%! curseur l = 40 [4:110:1] {Lignes} lecture 7
%! mission {Terminez la coquille.} : \l>=110
\pgfmathsetmacro{\y}{4.7-5*\l/110}\pgfmathsetmacro{\w}{5*\l/110}
\begin{scope}
  \clip (0,4.7) .. controls (.5,4.3) and (2.1,1.6) .. (2.15,.95) .. controls (2.15,.2) and (1,-.2) .. (0,-.2) .. controls (-1,-.2) and (-2.15,.2) .. (-2.15,.95) .. controls (-2.1,1.6) and (-.5,4.3) .. (0,4.7);
  \fractale[dans={-\w:\w,\y:4.7},lignes=\l,regle=30,teintes={orange!75!black,orange!14}]{automate}
\end{scope}
\draw[orange!80!black,line width=2.2pt] (0,4.7) .. controls (.5,4.3) and (2.1,1.6) .. (2.15,.95) .. controls (2.15,.2) and (1,-.2) .. (0,-.2) .. controls (-1,-.2) and (-2.15,.2) .. (-2.15,.95) .. controls (-2.1,1.6) and (-.5,4.3) .. (0,4.7);
```

=== exercices
## À vous de calculer

- Dans le triangle de Pascal, sous $15$ et $20$, on écrit [[=35]].
- Les quatre premières lignes contiennent $3^2=$ [[=9]] nombres impairs.
- Au jeu du chaos, un point est à $12$ cm d’un sommet. Après deux sauts vers ce sommet, il en est à [[=3]] cm.
- La règle $90$ s’écrit $64+16+8+2$. Elle allume [[=4]] réponses.

=== bilan
## L’essentiel

::: Trois chemins, un seul triangle
Pascal : on colorie les nombres impairs.
Hasard : on avance de la moitié du chemin vers un sommet tiré au sort.
Automate : chaque case dépend des trois cases du dessus.
:::

Une règle très courte, répétée longtemps, crée une forme très riche.
