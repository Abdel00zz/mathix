# Cylindre, cône et sphère

```tikz couverture
%! vue -2.5:2.5 -2.3:2.3
%! description {Un globe tourne sur lui-même}
%! etat a=0
%! derive a=18
%! depart
\shade[ball color=blue!16!white] (0,0) circle (1.75);
\foreach \k in {0,20,...,160} { \pgfmathsetmacro{\w}{1.75*cos(mod(\k+\a,180))} \draw[blue!38,line width=1pt] (0,-1.75) arc (-90:90:{\w} and 1.75); }
\foreach \y in {-1.2,-.6,0,.6,1.2} { \pgfmathsetmacro{\w}{sqrt(3.0625-\y*\y)} \draw[violet!45,line width=1pt] (-\w,\y) arc (180:360:{\w} and {.18*\w}); }
\draw[blue,line width=2.6pt] (0,0) circle (1.75);
\pgfmathsetmacro{\q}{mod(\a*2,360)}
\ifnum\q<180 \fill[orange] ({-1.75*cos(\q)},{-.32*sin(\q)}) circle (.14); \fi
```

=== prisme
## Du prisme au cylindre

Le volume d’un <<prisme|Un solide dont deux faces sont des polygones identiques et parallèles. Les autres faces sont des rectangles.>> droit se calcule en une ligne : aire de la base fois hauteur.

Ajoutez des côtés à la base. Le prisme s’arrondit, et il devient presque un **cylindre**. La même règle s’applique donc, avec un disque pour base.

::: Volume du cylindre
$\mathcal V=\pi r^2h$, avec $r$ le rayon de la base et $h$ la hauteur.
:::

Une boîte de conserve a un rayon de $3$ cm et une hauteur de $10$ cm. Avec $\pi\approx3{,}14$, son volume est d’environ [[=282.6]] cm$^3$.

```tikz prisme
%! vue -2.4:2.4 -1:3
%! description {Un prisme dont la base a de plus en plus de côtés}
%! curseur n = 4 [3:30:1] {Côtés} lecture 6
%! calcule v = 45*\n*sin(360/\n)
%! affiche {Prisme : $\num[precision=1,zerofill]{\v}$ cm$^3$ \\ Cylindre : $282{,}7$ cm$^3$}
%! mission {Dépassez $20$ côtés.} : \n>20
\pgfmathsetmacro{\m}{\n+1}
\foreach \k in {1,...,\n} {
  \pgfmathsetmacro{\p}{(\k-1)*360/\n-90+18}\pgfmathsetmacro{\q}{\p+360/\n}\pgfmathsetmacro{\s}{sin((\p+\q)/2)}
  \ifdim\s pt<0pt
    \pgfmathsetmacro{\c}{26+20*cos((\p+\q)/2)}
    \filldraw[fill=blue!\c,draw=blue!70,line width=.9pt,line join=round] ({1.55*cos(\p)},{.5*sin(\p)}) -- ({1.55*cos(\q)},{.5*sin(\q)}) -- ({1.55*cos(\q)},{2.3+.5*sin(\q)}) -- ({1.55*cos(\p)},{2.3+.5*sin(\p)}) -- cycle;
  \fi
}
\filldraw[fill=orange!28,draw=orange,line width=1.8pt,line join=round] plot[domain=0:360,samples=\m,variable=\x] ({1.55*cos(\x-72)},{2.3+.5*sin(\x-72)}) -- cycle;
```

=== pile
## Une pile de pièces

Empilez des pièces, puis poussez la pile. Sa forme change, mais il y a toujours autant de pièces. Son volume [[ne change pas|augmente|diminue]].

::: Principe de Cavalieri
Deux solides de même hauteur ont le même volume, si chaque coupe horizontale donne deux aires égales.
:::

Un cylindre penché de rayon $r$ et de hauteur $h$ a donc pour volume [[$\pi r^2h$|$2\pi rh$|on ne peut pas le savoir::Chaque coupe est un disque de rayon $r$.]]. La hauteur se mesure à la verticale.

```tikz pile
%! vue -2.6:2.6 -.5:3.2
%! description {Une pile de douze pièces que l’on déforme}
%! curseur p = 0 [-1:1:.05] {Pencher}
%! curseur w = 0 [0:1:.05] {Onduler}
%! affiche {Douze pièces, un seul volume}
%! mission {Penchez la pile.} : abs(\p)>.7
%! mission {Faites-la onduler.} : \w>.7
\draw[black!22,line width=1.4pt] (-2.5,-.32) -- (2.5,-.32);
\foreach \k in {0,...,11} {
  \pgfmathsetmacro{\x}{\p*(\k-5.5)*.2+\w*.38*sin(\k*42)}\pgfmathsetmacro{\y}{\k*.22}
  \ifodd\k \fill[orange!75] ({\x-1},{\y+.22}) -- ({\x-1},\y) arc (180:360:1 and .28) -- ({\x+1},{\y+.22}) -- cycle; \else \fill[blue!62] ({\x-1},{\y+.22}) -- ({\x-1},\y) arc (180:360:1 and .28) -- ({\x+1},{\y+.22}) -- cycle; \fi
  \ifodd\k \filldraw[fill=orange!24,draw=orange,line width=.9pt] (\x,{\y+.22}) circle (1 and .28); \else \filldraw[fill=blue!14,draw=blue,line width=.9pt] (\x,{\y+.22}) circle (1 and .28); \fi
}
```

=== rouleau
## Dérouler un cylindre

Un rouleau de peinture est un cylindre. Faites-lui faire un tour complet sur le mur : il laisse un rectangle.

La hauteur du rectangle est celle du rouleau. Sa largeur est le [[périmètre du disque|diamètre du disque|rayon du disque]], car le bord a touché le mur une seule fois.

::: Aire latérale du cylindre
$\mathcal A=2\pi r\times h$.
:::

Un rouleau de rayon $3$ cm et de hauteur $10$ cm peint à chaque tour environ [[=188.4]] cm$^2$, avec $\pi\approx3{,}14$.

```tikz rouleau
%! vue -1:5 -1:2.7
%! description {Un rouleau de peinture fait un tour et laisse un rectangle}
%! curseur u = .3 [0:1:.01] {Tour} lecture 5
%! calcule x = 3.77*\u
%! mission {Peignez un tour complet.} : \u>.99
\draw[black!12,line width=1pt] (-.9,0) -- (4.9,0) (-.9,2) -- (4.9,2);
\fill[orange!32] (0,0) rectangle (\x,2); \draw[orange,line width=2.6pt] (0,0) -- (0,2);
\ifdim\u pt>.985pt \draw[orange,line width=2.6pt] (3.77,0) -- (3.77,2); \fi
\filldraw[fill=blue!22,draw=blue,line width=1.6pt] ({\x-.6},2) -- ({\x-.6},0) arc (180:360:.6 and .17) -- ({\x+.6},2);
\filldraw[fill=blue!9,draw=blue,line width=1.6pt] (\x,2) circle (.6 and .17);
\pgfmathsetmacro{\f}{360*\u}\pgfmathsetmacro{\c}{cos(\f)}
\ifdim\c pt<0pt \draw[orange,line width=2.6pt,line cap=round] ({\x-.6*sin(\f)},{.17*\c}) -- ({\x-.6*sin(\f)},{2+.17*\c}); \fi
\draw[black!70,line width=3pt,line cap=round] (\x,2.02) -- (\x,2.5);
\draw[violet,line width=1.5pt,<->] (0,-.55) -- (3.77,-.55); \node[below=1pt,violet] at (1.885,-.55) {$2\pi r$};
```

=== cone
## Trois cônes pour un cylindre

Prenez un **cône** et un cylindre de même base et de même hauteur. Remplissez le cône d’eau, puis videz-le dans le cylindre.

Il faut vider le cône [[=3]] fois pour remplir le cylindre. Le cône occupe donc un tiers du cylindre.

::: Volume du cône
$\mathcal V=\dfrac13\pi r^2h$.
:::

Un cornet de rayon $3$ cm et de hauteur $10$ cm contient environ [[=94.2]] cm$^3$.

```tikz cone
%! vue -2.6:2.7 -.5:3.2
%! description {Un cône plein d’eau se vide trois fois dans un cylindre}
%! curseur v = 0 [0:3:.02] {Cônes versés} lecture 8
%! calcule f = \v>2.99 ? 0 : 1-(\v-floor(\v))
%! calcule l = \f^(1/3)
%! mission {Remplissez le cylindre.} : \v>2.97
\pgfmathsetmacro{\y}{2.4*\v/3}
\ifdim\v pt>0pt \fill[blue!42] (.6,\y) -- (.6,0) arc (180:360:.95 and .24) -- (2.5,\y) -- cycle; \filldraw[fill=blue!20,draw=blue!60,line width=1pt] (1.55,\y) circle (.95 and .24); \fi
\foreach \k in {.8,1.6} \draw[black!28,line width=1pt] (.6,\k) arc (180:360:.95 and .24);
\draw[blue,line width=2pt] (.6,2.4) -- (.6,0) arc (180:360:.95 and .24) -- (2.5,2.4) (1.55,2.4) circle (.95 and .24);
\ifdim\l pt>.02pt \fill[orange!55] (-1.45,0) -- ({-1.45-.95*\l},{2.4*\l}) arc (180:360:{.95*\l} and {.24*\l}) -- cycle; \filldraw[fill=orange!25,draw=orange!75,line width=1pt] (-1.45,{2.4*\l}) circle ({.95*\l} and {.24*\l}); \fi
\draw[orange,line width=2pt,line join=round] (-2.4,2.4) -- (-1.45,0) -- (-.5,2.4) (-1.45,2.4) circle (.95 and .24);
```

=== cornet
## Fabriquer un cône

Découpez un secteur dans un disque de carton, puis collez ses deux bords. Vous obtenez un cône.

Le bord du disque devient le tour de la base. Le rayon $g$ du disque devient la <<génératrice|Un segment qui va du sommet du cône au bord de sa base.>> du cône.

La hauteur, le rayon et la génératrice forment un triangle rectangle : $g^2=r^2+h^2$. Avec $r=3$ cm et $h=4$ cm, on trouve $g=$ [[=5]] cm.

::: Aire latérale du cône
$\mathcal A=\pi rg$.
:::

```tikz cornet
%! vue -3.5:3.3 -1.9:1.9
%! description {Un secteur de disque se roule en cône}
%! curseur a = 240 [60:330:10] {Secteur (°)}
%! calcule r = 10*\a/360
%! calcule h = sqrt(100-\r*\r)
%! affiche {$g=10$ cm, $r\vaut[precision=1]{\r}$ cm et $h\vaut[precision=1]{\h}$ cm}
%! mission {Fabriquez un cône de rayon $5$ cm.} : \a==180
\filldraw[fill=violet!14,draw=violet,line width=1.6pt,line join=round] (-1.75,0) -- ++(0:1.6) arc (0:\a:1.6) -- cycle;
\draw[orange,line width=4pt,line cap=round] (-1.75,0) ++(0:1.6) arc (0:\a:1.6);
\pgfmathsetmacro{\s}{.16*\r}\pgfmathsetmacro{\t}{.16*\h}
\fill[violet!16] (1.75,{-.8+\t}) -- ({1.75-\s},-.8) arc (180:360:{\s} and {.28*\s}) -- cycle;
\draw[violet,line width=1.6pt,line join=round] ({1.75-\s},-.8) -- (1.75,{-.8+\t}) -- ({1.75+\s},-.8);
\draw[orange!55,line width=1.6pt,dashed] ({1.75+\s},-.8) arc (0:180:{\s} and {.28*\s});
\draw[orange,line width=4pt,line cap=round] ({1.75-\s},-.8) arc (180:360:{\s} and {.28*\s});
\draw[blue,line width=1.8pt] (1.75,{-.8+\t}) -- (1.75,-.8) -- ({1.75+\s},-.8);
```

=== coupes
## Couper une demi-sphère

Voici l’idée d’Archimède et de Cavalieri. À gauche, une demi-sphère de rayon $r$. À droite, un cylindre de même rayon et de hauteur $r$, dont on a retiré un cône.

Coupez les deux solides à la même hauteur $z$. Sur la figure, $r=10$ cm.

- À gauche, la coupe est un disque de rayon $\sqrt{r^2-z^2}$, d’après Pythagore.
- À droite, la coupe est un anneau. Son aire est $\pi r^2-\pi z^2$.

Les deux aires sont [[toujours égales|égales seulement en bas|toujours différentes]]. Les deux solides ont donc le même volume.

```tikz coupes
%! vue -3.6:3.6 -.6:2.25
%! description {La même coupe dans une demi-sphère et dans un cylindre creusé}
%! curseur z = 3 [0:10:1] {Hauteur $z$} lecture 4
%! calcule d = 3.14159265*(100-\z*\z)
%! affiche {Disque : $\num[precision=0]{\d}$ cm$^2$ \\ Anneau : $\num[precision=0]{\d}$ cm$^2$}
%! mission {Coupez à mi-hauteur.} : \z==5
%! mission {Coupez tout en haut.} : \z==10
\pgfmathsetmacro{\y}{.16*\z}\pgfmathsetmacro{\q}{sqrt(max(0,2.56-\y*\y))}
\fill[blue!10] (-3.45,0) arc (180:0:1.6) arc (0:-180:1.6 and .4) -- cycle;
\draw[blue!45,dashed,line width=1pt] (-.25,0) arc (0:180:1.6 and .4);
\draw[blue,line width=1.8pt] (-3.45,0) arc (180:0:1.6) arc (0:-180:1.6 and .4);
\filldraw[fill=orange!55,draw=orange,line width=1.4pt] (-1.85,\y) circle ({\q} and {.25*\q});
\fill[blue!10] (.25,1.6) -- (.25,0) arc (180:360:1.6 and .4) -- (3.45,1.6) arc (0:180:1.6 and .4) -- cycle;
\draw[blue!45,dashed,line width=1pt] (3.45,0) arc (0:180:1.6 and .4);
\draw[violet!65,line width=1.4pt,line join=round] (.25,1.6) -- (1.85,0) -- (3.45,1.6);
\fill[orange!55,even odd rule] (1.85,\y) circle (1.6 and .4) (1.85,\y) circle ({\y} and {.25*\y});
\draw[orange,line width=1.4pt] (1.85,\y) circle (1.6 and .4) (1.85,\y) circle ({\y} and {.25*\y});
\draw[blue,line width=1.8pt] (.25,1.6) -- (.25,0) arc (180:360:1.6 and .4) -- (3.45,1.6) (1.85,1.6) circle (1.6 and .4);
```

=== volume
## Volume de la sphère

Il ne reste qu’à soustraire. Le cylindre a pour volume $\pi r^2\times r=\pi r^3$. Le cône retiré vaut [[$\dfrac13\pi r^3$|$\dfrac12\pi r^3$|$\pi r^2$]].

- La demi-sphère a donc pour volume $\pi r^3-\dfrac13\pi r^3=\dfrac23\pi r^3$.
- La sphère entière est deux fois plus grande.

::: Volume d’une boule
$\mathcal V=\dfrac43\pi r^3$.
:::

Un ballon de rayon $3$ dm contient environ [[=113.04]] dm$^3$ d’air, avec $\pi\approx3{,}14$. Si l’on double le rayon, le volume est multiplié par [[=8]].

=== rapport
## Trois solides, trois nombres

Archimède était si fier de ce résultat qu’il le voulait sur sa tombe. Un cône, une sphère et un cylindre ont la même largeur et la même hauteur $2r$.

- Cône : $\dfrac13\pi r^2\times2r=\dfrac23\pi r^3$.
- Sphère : $\dfrac43\pi r^3$.
- Cylindre : $\pi r^2\times2r=2\pi r^3$.

Prenez le cône comme unité, puis posez le bon nombre sous chaque solide.

```tikz solides
%! vue -.4:7.4 -2.75:2.7
%! description {Un cylindre, un cône et une sphère de même hauteur}
%! case K = (1,-.75) 1.7x1.05 {cylindre}
%! case L = (3.5,-.75) 1.7x1.05 {cône}
%! case N = (6,-.75) 1.7x1.05 {sphère}
%! tuile A = (1,-2.1) 1.5x.95 {$1$}
%! tuile B = (3.5,-2.1) 1.5x.95 {$2$}
%! tuile C = (6,-2.1) 1.5x.95 {$3$}
%! verifie {Vérifier} si \Kn*\Ln*\Nn>0
%! mission {Trois volumes bien rangés} : \K==3 && \L==1 && \N==2
%! conseil {Divisez chaque volume par $\frac23\pi r^3$.}
\filldraw[fill=blue!12,draw=blue,line width=1.8pt] (0,2.2) -- (0,.2) arc (180:360:1 and .25) -- (2,2.2); \filldraw[fill=blue!5,draw=blue,line width=1.8pt] (1,2.2) circle (1 and .25);
\filldraw[fill=orange!16,draw=orange,line width=1.8pt,line join=round] (3.5,2.2) -- (2.5,.2) arc (180:360:1 and .25) -- cycle;
\filldraw[fill=violet!13,draw=violet,line width=1.8pt] (6,1.2) circle (1); \draw[violet!55,line width=1.2pt] (5,1.2) arc (180:360:1 and .25);
```

=== pelure
## Éplucher une orange

Combien de peau y a-t-il sur une orange ? Épluchez-la et recouvrez des disques de même rayon qu’elle.

La peau remplit exactement [[=4]] disques. Chaque disque a pour aire $\pi r^2$.

::: Aire de la sphère
$\mathcal A=4\pi r^2$.
:::

Un ballon de rayon $10$ cm demande environ [[=1256]] cm$^2$ de cuir, avec $\pi\approx3{,}14$.

```tikz pelure
%! vue -3.5:3.2 -2.1:2.1
%! description {La peau d’une orange recouvre quatre disques}
%! curseur u = 0 [0:4:.02] {Pelure} lecture 8
%! mission {Épluchez toute l’orange.} : \u>3.97
\pgfmathsetmacro{\y}{.95-.475*\u}\pgfmathsetmacro{\w}{sqrt(max(0,.9025-\y*\y))}\pgfmathsetmacro{\t}{asin(max(-1,min(1,\y/.95)))}
\filldraw[fill=orange!10,draw=orange!50,line width=1.2pt] (-2.35,0) circle (.95);
\ifdim\u pt<3.99pt \fill[orange] ({-2.35+\w},\y) arc (\t:{-180-\t}:.95) -- cycle; \filldraw[fill=orange!28,draw=orange!80!black,line width=1pt] (-2.35,\y) circle ({\w} and {.24*\w}); \fi
\foreach \k/\x/\z in {0/.1/1,1/2.15/1,2/.1/-1,3/2.15/-1} {
  \pgfmathsetmacro{\f}{360*max(0,min(1,\u-\k))}
  \fill[blue!7] (\x,\z) circle (.95);
  \ifdim\f pt>0pt \fill[orange!80] (\x,\z) -- ++(90:.95) arc (90:{90-\f}:.95) -- cycle; \fi
  \draw[blue!55,line width=1.4pt] (\x,\z) circle (.95);
}
```

=== exercices
## À vous de calculer

Prenez $\pi\approx3{,}14$ et écrivez chaque réponse sans l’unité.

- Un cylindre a un volume de $60$ cm$^3$. Un cône de même base et de même hauteur a un volume de [[=20]] cm$^3$.
- Un verre conique a un rayon de $4$ cm et une hauteur de $9$ cm. Son volume est de [[=150.72]] cm$^3$.
- Une boule a un rayon de $5$ cm. L’aire de sa surface est de [[=314]] cm$^2$.
- Une tente conique a un rayon de $2$ m et une génératrice de $3$ m. Il faut [[=18.84]] m$^2$ de toile, sans le sol.

=== bilan
## L’essentiel

::: Volumes
Cylindre : $\pi r^2h$.
Cône : $\dfrac13\pi r^2h$.
Boule : $\dfrac43\pi r^3$.
:::

::: Aires
Côté du cylindre : $2\pi rh$.
Côté du cône : $\pi rg$.
Sphère : $4\pi r^2$.
:::
