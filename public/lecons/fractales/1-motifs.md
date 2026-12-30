# Des motifs qui se répètent

```tikz couverture
%! vue -2.4:2.4 -2.3:2.3
%! description {Des flocons emboîtés tournent lentement}
%! etat a=0
%! derive a=9
%! depart
\begin{scope}[rotate=\a,scale=2.15] \fractale[ordre=4,fill=blue!14,draw=blue,line width=1.8pt]{flocon} \end{scope}
\begin{scope}[rotate={30-\a},scale=1.2] \fractale[ordre=4,fill=violet!28,draw=violet,line width=1.6pt]{flocon} \end{scope}
\begin{scope}[rotate=\a,scale=.66] \fractale[ordre=3,fill=orange,draw=none]{flocon} \end{scope}
```

=== fougere
## Une feuille faite de feuilles

Les cercles et les carrés suffisent pour dessiner une maison. Mais comment décrire un nuage, un éclair ou une fougère ?

Observez cette feuille. Chaque petite branche ressemble à [[la feuille entière|un cercle|un segment]]. Et chaque branche porte des branches plus petites, qui lui ressemblent aussi.

Une figure qui contient des copies réduites d’elle-même est <<autosimilaire|Se dit d’une figure dont chaque partie ressemble au tout, à une échelle plus petite.>>. Le mot **fractale** a été créé en 1975 par Benoît Mandelbrot pour nommer ces formes brisées.

```tikz fougere
%! vue -2.4:2.4 -.2:4.7
%! description {Une fougère dessinée point par point}
%! curseur k = 3.4 [2:4.6:.1] {Points} lecture 5
%! curseur c = .04 [-.12:.12:.01] {Courbure}
%! calcule n = floor(10^\k)
%! affiche {$\num[precision=0,1000 sep={\,}]{\n}$ points}
%! mission {Dépassez $20\,000$ points.} : \n>20000
\fractale[dans={-2.3:2.3,-.1:4.6},points=\n,courbure=\c]{fougere}
```

=== arbre
## Faire pousser un arbre

Un arbre suit une règle très courte : chaque branche se partage en deux branches plus petites.

Faites pousser l’arbre, puis déplacez les points $A$ et $B$. Toutes les branches suivent, car elles copient la première division.

Après une division, on compte $2$ branches au bout de l’arbre. Après deux divisions, on en compte $4$. Après cinq divisions, on en compte [[=32]].

```tikz arbre
%! vue -2.9:2.9 -.1:4.4
%! description {Un arbre dont chaque branche se divise en deux}
%! point A = (-.6,2.05) dans -1.2:1.2 1.5:2.4 pas .05
%! point B = (.65,1.95) dans -1.2:1.2 1.5:2.4 pas .05 couleur orange
%! curseur n = 5 [1:10:.05] {Divisions} lecture 7
%! mission {Faites dix divisions.} : \n>9.9
%! mission {Déplacez une branche.} : abs(\Ax+.6)+abs(\Bx-.65)>.25
\begin{scope}[scale=1.35] \fractale[ordre=\n,ordre max=10,a={(\Ax/1.35,\Ay/1.35)},b={(\Bx/1.35,\By/1.35)},epaisseur=9]{arbre} \end{scope}
\node[left=6pt] at (A) {$A$}; \node[right=6pt] at (B) {$B$};
```

=== triangle
## Enlever le milieu

Prenez un triangle plein. Enlevez le triangle du milieu, puis recommencez dans chaque triangle restant.

C’est le **triangle de Sierpinski**, du nom d’un mathématicien polonais. À chaque passage, le nombre de triangles pleins est multiplié par [[=3]].

Après $5$ passages, il y a donc $3^5=$ [[=243]] triangles. Chaque passage garde les $\dfrac34$ de l’aire. Si l’on continue sans fin, l’aire se rapproche de [[$0$|$1$|$\dfrac34$]].

```tikz triangle
%! vue -1.95:1.95 -1.15:2.15
%! description {On enlève le triangle du milieu, encore et encore}
%! curseur n = 1 [0:7:.05] {Passages} lecture 8
%! calcule p = floor(\n+.001)
%! affiche {$3^{\num{\p}}=\num{3^\p}$ triangles, aire : $\num[precision=1]{100*.75^\p}\,\%$}
%! mission {Obtenez $729$ triangles.} : \p==6
\begin{scope}[scale=2.05] \fractale[ordre=\n,fill=violet,draw=none]{sierpinski} \end{scope}
```

=== doubler
## Compter les copies

Un segment a une dimension, un carré en a deux, un cube en a trois. Voici une façon de retrouver ces nombres.

Doublez la taille de chaque objet, puis comptez combien de copies de l’objet de départ il contient.

- Segment : $2=2^1$ copies.
- Carré : $4=2^2$ copies.
- Cube : [[=8]] $=2^3$ copies.

L’exposant donne la **dimension**. Si $d$ est la dimension, il faut $2^d$ copies.

```tikz doubler
%! vue -.3:7.8 -.5:2.6
%! description {Un segment, un carré et un cube dont on double la taille}
%! curseur u = 0 [0:1:.02] {Doubler} lecture 3
%! mission {Doublez les trois objets.} : \u>.98
\foreach \i in {0,1} { \ifnum\i=0 \draw[blue,line width=5pt] (0,0) -- (.85,0); \else \draw[orange,line width=5pt,opacity=\u] ({.85*\u},0) -- ({.85+.85*\u},0); \fi }
\foreach \i in {1,0} \foreach \j in {1,0} { \pgfmathsetmacro{\k}{\i+\j} \ifnum\k=0 \filldraw[fill=blue!35,draw=blue,line width=1.6pt] (2.5,0) rectangle (3.35,.85); \else \filldraw[fill=orange!30,draw=orange,line width=1.6pt,opacity=\u] ({2.5+.85*\i*\u},{.85*\j*\u}) rectangle ++(.85,.85); \fi }
\foreach \z in {1,0} \foreach \j in {0,1} \foreach \i in {0,1} {
  \pgfmathsetmacro{\k}{\i+\j+\z}\pgfmathsetmacro{\o}{\k==0 ? 1 : \u}\pgfmathsetmacro{\x}{5+.85*\i*\u+.38*\z*\u}\pgfmathsetmacro{\y}{.85*\j*\u+.3*\z*\u}
  \ifnum\k=0
    \filldraw[fill=blue!35,draw=blue,line width=1.3pt,line join=round] (\x,\y) rectangle ++(.85,.85); \filldraw[fill=blue!18,draw=blue,line width=1.3pt,line join=round] (\x,{\y+.85}) -- ++(.38,.3) -- ++(.85,0) -- ++(-.38,-.3) -- cycle; \filldraw[fill=blue!55,draw=blue,line width=1.3pt,line join=round] ({\x+.85},\y) -- ++(.38,.3) -- ++(0,.85) -- ++(-.38,-.3) -- cycle;
  \else
    \filldraw[fill=orange!30,draw=orange,line width=1.3pt,line join=round,opacity=\o] (\x,\y) rectangle ++(.85,.85); \filldraw[fill=orange!14,draw=orange,line width=1.3pt,line join=round,opacity=\o] (\x,{\y+.85}) -- ++(.38,.3) -- ++(.85,0) -- ++(-.38,-.3) -- cycle; \filldraw[fill=orange!55,draw=orange,line width=1.3pt,line join=round,opacity=\o] ({\x+.85},\y) -- ++(.38,.3) -- ++(0,.85) -- ++(-.38,-.3) -- cycle;
  \fi
}
```

=== dimension
## Une dimension à virgule

Doublez maintenant un triangle de Sierpinski. Il contient [[=3]] copies de lui-même.

Sa dimension $d$ vérifie donc $2^d=3$. Or $2^1=2$ et $2^2=4$ : le nombre $d$ est entre $1$ et $2$. Cherchez-le.

On trouve $d\approx$ [[$1{,}58$|$1{,}5$|$3$]]. Ce triangle est plus qu’une ligne, mais moins qu’une surface. C’est la marque des fractales.

```tikz dimension
%! vue -.75:4.6 -.75:4.6
%! description {La courbe de 2 puissance d et la hauteur 3}
%! curseur d = 1 [0:2:.01] {$d$}
%! calcule y = 2^\d
%! affiche {$2^{\num[precision=2]{\d}}\vaut[precision=2]{\y}$}
%! mission {Trouvez $2^d\approx3$.} : abs(\y-3)<.02
\draw[black!10,line width=1pt] (0,0) grid[step=1] (4.3,4.3);
\draw[black!45,line width=1.3pt,->] (0,0) -- (4.5,0); \draw[black!45,line width=1.3pt,->] (0,0) -- (0,4.5);
\foreach \k/\l in {2/1,4/2} \node[below=2pt] at (\k,0) {$\l$}; \foreach \k in {1,2,3,4} \node[left=2pt] at (0,\k) {$\k$};
\draw[orange,dashed,line width=1.8pt] (0,3) -- (4.3,3);
\draw[blue!55,line width=2.4pt] plot[domain=0:2.05,samples=50,variable=\x] ({2*\x},{2^\x});
\draw[violet,line width=1.6pt,dashed] ({2*\d},0) -- ({2*\d},\y) -- (0,\y);
\fill[violet] ({2*\d},\y) circle (.13);
```

=== flocon
## Le flocon de Koch

Partez d’un triangle. Au milieu de chaque côté, ajoutez un triangle trois fois plus petit, puis recommencez.

Chaque segment est remplacé par quatre segments trois fois plus courts. À chaque passage, la longueur du bord est donc multipliée par [[$\dfrac43$|$\dfrac34$|$4$]].

Le bord devient aussi long que l’on veut. Pourtant, le flocon ne sort jamais de son [[cercle|carré|triangle de départ]] : son aire reste limitée.

::: Une longueur infinie, une aire finie
Le bord du flocon a une longueur infinie. L’aire du flocon vaut exactement $\dfrac85$ de celle du triangle de départ.
:::

Pour agrandir ce bord trois fois, il faut $4$ copies : $3^d=4$. Sa dimension est donc $d\approx1{,}26$.

```tikz flocon
%! vue -1.25:1.25 -1.25:1.25
%! description {Un flocon de Koch dont le bord se plisse}
%! curseur n = 0 [0:6:.05] {Passages} lecture 7
%! calcule p = floor(\n+.001)
%! calcule l = 9*(4/3)^\p
%! affiche {Longueur du bord : $\num[precision=1]{\l}$ cm \\ Aire : $\num[precision=1]{100*(1+.6*(1-(4/9)^\p))}\,\%$ du triangle}
%! mission {Dépassez $40$ cm.} : \l>40
\draw[orange,dashed,line width=1.6pt] (0,0) circle (1.01);
\fractale[ordre=\n,fill=blue!14,draw=blue,line width=2pt]{flocon}
```

=== cote
## La longueur d’une côte

Quelle est la longueur de la côte de cette île imaginaire ? Tout dépend de la règle que l’on pose sur la carte.

Prenez une règle plus courte. Elle entre dans les petites baies, donc la longueur mesurée [[augmente|diminue|ne change pas]].

Avec une règle de $80$ km, on trouve $4\times80=320$ km. Avec une règle de $10$ km, on la pose $42$ fois, donc on trouve [[=420]] km.

Une côte n’a pas de longueur précise. Elle ressemble à une fractale.

```tikz cote
%! vue -1.05:1.05 -1:1
%! description {Une règle avance le long de la côte d’une île}
%! curseur k = 1 [1:5:1] {Règle}
%! calcule d = {.8,.4,.2,.1,.05}[\k-1]
%! calcule n = {4,9,20,42,93}[\k-1]
%! affiche {$\num{\n}\times\num{\d*100}\text{ km}=\num{\n*\d*100}\text{ km}$}
%! mission {Mesurez avec la règle de $5$ km.} : \k==5
\fill[blue!8] (-1.05,-1) rectangle (1.05,1);
\fractale[ordre=9,graine=5,fill=orange!20,draw=orange!70,line width=1.2pt]{cote}
\fractale[ordre=9,graine=5,regle=\d,draw=blue,line width=2.6pt,line join=round]{cote}
```

=== cases
## Compter des cases

Comment trouver la dimension d’une côte ? On pose un quadrillage, puis on compte les cases traversées.

Coupez les cases en deux. Pour une ligne droite, leur nombre serait multiplié par $2$. Pour une surface pleine, il serait multiplié par [[=4]].

Ici, il est multiplié par $2{,}1$ environ. Comme $2^{1{,}1}\approx2{,}14$, la dimension de cette côte est proche de [[$1{,}1$|$2$|$1$]].

```tikz cases
%! vue -1.05:1.05 -1.05:1.05
%! description {Les cases d’un quadrillage que la côte traverse}
%! curseur k = 1 [1:5:1] {Finesse} lecture 5
%! calcule c = 2^(\k+1)
%! calcule n = {11,22,47,96,211}[\k-1]
%! affiche {Cases traversées : $\num{\n}$}
%! mission {Prenez les cases les plus fines.} : \k==5
\fractale[ordre=9,graine=5,n=\c,fill=violet!42,draw=none]{cases}
\draw[blue!30,line width=.7pt] (-1,-1) grid[step={2/\c}] (1,1);
\fractale[ordre=9,graine=5,draw=orange,line width=2pt]{cote}
```

=== eponge
## L’éponge de Menger

Le même jeu marche avec un carré. On le coupe en $9$ carrés égaux, puis on enlève celui du centre : il en reste [[=8]].

En volume, on coupe un cube en $27$ petits cubes et on creuse trois tunnels. C’est <<l’éponge de Menger|Un cube creusé de tunnels de plus en plus fins, imaginé par Karl Menger en 1926.>>.

À la limite, son volume est nul, mais l’aire de sa surface est infinie. Les poumons et les filtres utilisent cette idée : une grande surface dans un petit volume.

```tikz eponge
%! vue -2.05:2.05 -2.15:2.15
%! description {Un cube creusé de tunnels carrés}
%! curseur n = 1 [0:3:.02] {Passages} lecture 6
%! mission {Faites trois passages.} : \n>2.98
\begin{scope}[cm={1.732,-1,0,2,(-1.732,-1)}] \fractale[ordre=\n,fill=blue!62,draw=none]{tapis} \end{scope}
\begin{scope}[cm={1.732,1,0,2,(0,-2)}] \fractale[ordre=\n,fill=violet!62,draw=none]{tapis} \end{scope}
\begin{scope}[cm={1.732,1,-1.732,1,(0,0)}] \fractale[ordre=\n,fill=orange!62,draw=none]{tapis} \end{scope}
```

=== exercices
## À vous de calculer

- Après $4$ passages, le triangle de Sierpinski contient [[=81]] triangles pleins.
- Un arbre qui se divise en trois a [[=27]] branches au bout après trois divisions.
- Le bord d’un triangle mesure $27$ cm. Après un passage de Koch, il mesure [[=36]] cm.
- On triple la taille d’un tapis de Sierpinski. Il contient alors [[=8]] copies de lui-même.

=== bilan
## L’essentiel

::: Reconnaître une fractale
Chaque partie ressemble au tout.
On la construit en répétant une règle courte.
Sa dimension est souvent un nombre à virgule.
:::

::: Trouver une dimension
On agrandit $k$ fois, puis on compte $N$ copies : $k^d=N$.
:::
