# Rayon, périmètre et aire

```tikz couverture
%! vue -2.5:2.5 -2.3:2.3
%! description {Trois planètes tournent autour d’une étoile}
%! etat a=20, b=140, c=250
%! derive a=46, b=27, c=15
%! depart
\foreach \r/\o in {.9/.55,1.5/.4,2.1/.3} \draw[blue,opacity=\o,line width=1pt] (0,0) circle (\r);
\fill[orange!30] (0,0) circle (.42); \fill[orange] (0,0) circle (.27);
\draw[violet,line width=2.4pt,line cap=round] ({\a-70}:.9) arc ({\a-70}:\a:.9);
\draw[blue,line width=2.4pt,line cap=round] ({\b-70}:1.5) arc ({\b-70}:\b:1.5);
\draw[orange,line width=2.4pt,line cap=round] ({\c-70}:2.1) arc ({\c-70}:\c:2.1);
\fill[violet] (\a:.9) circle (.11); \fill[blue] (\b:1.5) circle (.15); \fill[orange] (\c:2.1) circle (.19);
```

=== compas
## Une distance, un seul centre

Une roue, une assiette, une bulle de savon posée sur l’eau : le cercle est partout. Sa règle est pourtant très courte.

Piquez un compas au point $O$ et faites tourner le crayon. Son écartement ne change pas, donc le crayon reste toujours à la **même distance** de $O$.

Un <<cercle|L’ensemble des points du plan situés à une distance donnée d’un point fixe.>> est formé de tous les points situés à cette distance. Le point $O$ est son [[centre|sommet|milieu::On dit « milieu » pour un segment.]].

```tikz compas
%! vue -2.6:2.6 -2.35:3.5
%! description {Un compas trace un cercle de centre O}
%! curseur a = 0 [0:360:1] {Tour} lecture 4
%! mission {Fermez le cercle.} : \a>359
\coordinate (O) at (0,0); \coordinate (M) at (\a:2); \coordinate (H) at ($(O)!.5!(M)+(0,2.75)$);
\fill[blue!8] (O) -- (2,0) arc (0:\a:2) -- cycle;
\draw[blue,line width=2.6pt,line cap=round] (2,0) arc (0:\a:2);
\draw[violet,dashed,line width=1.1pt] (O) -- (M);
\draw[black!70,line width=3.4pt,line cap=round] (H) -- ($(H)!.93!(O)$);
\draw[black!70,line width=1.3pt] ($(H)!.9!(O)$) -- (O);
\draw[black!70,line width=3.4pt,line cap=round] (H) -- ($(H)!.86!(M)$);
\draw[orange,line width=3.4pt] ($(H)!.82!(M)$) -- (M);
\draw[black!70,line width=3.6pt,line cap=round] (H) -- ++(0,.38);
\filldraw[fill=white,draw=black!70,line width=1.6pt] (H) circle (.13);
\fill[black] (O) circle (.06) node[below left] {$O$}; \fill[blue] (M) circle (.07);
```

=== mots
## Rayon, diamètre, périmètre

Touchez chaque mot pour le voir sur la figure, puis déplacez le point $M$.

- Le ((bleu rayon|parties.vu=1)) relie le centre à un point du cercle.
- Le ((orange diamètre|parties.vu=2)) relie deux points du cercle en passant par le centre.
- Le ((violet périmètre|parties.vu=3)) est la longueur du tour. On dit aussi la <<circonférence|Un autre mot pour le périmètre d’un cercle.>>.

Le diamètre est formé de deux rayons bout à bout. Il mesure donc [[le double|la moitié|le triple]] du rayon.

:::  À retenir
On note $r$ le rayon et $d$ le diamètre. Alors $d=2r$.
:::

```tikz parties
%! vue -2.7:2.7 -2.5:2.5
%! description {Un cercle, un rayon et un diamètre}
%! point M = (1.532,1.286) sur cercle (0,0) 2
%! montre M -- (0.3,1.98)
%! mission {Déplacez $M$ sur le cercle.} : \Mx<0
\def\vu{0}
\ifnum\vu=3 \fill[violet!14] (0,0) circle (2); \fi
\draw[violet,line width={\vu==3 ? 5 : 2}] (0,0) circle (2);
\draw[orange,line width={\vu==2 ? 5 : 2},line cap=round] (0,0) -- (-\Mx,-\My);
\draw[orange,line width={\vu==2 ? 5 : 2},line cap=round,opacity={\vu==2}] (0,0) -- (M);
\draw[blue,line width={\vu==1 ? 5 : 2},line cap=round,opacity={\vu!=2}] (0,0) -- (M);
\fill[black] (0,0) circle (.08) node[below right] {$O$};
\fill[orange] (-\Mx,-\My) circle (.08);
\node[right=6pt,fill=none] at (M) {$M$};
```

=== semblables
## Tous les cercles se ressemblent

Deux rectangles peuvent avoir des formes différentes. Et deux cercles ? Déplacez le cercle orange, puis changez son rayon pour le poser exactement sur le bleu.

Il suffit de glisser et d’agrandir : tous les cercles ont la **même forme**. On dit qu’ils sont [[semblables|égaux::Deux cercles égaux ont aussi le même rayon.|parallèles]].

Voici la conséquence importante. Si le diamètre double, le périmètre [[double aussi|ne change pas|est multiplié par quatre]]. Le quotient du périmètre par le diamètre est donc le même pour tous les cercles.

```tikz superpose
%! vue -3:3 -2.6:2.6
%! description {Deux cercles à superposer}
%! point C = (-1.7,-1.4) dans -2.2:2.2 -1.8:1.8
%! curseur r = .6 [.3:2:.05] {Rayon}
%! montre C -- (1,0.5)
%! calcule e = max(sqrt((\Cx-1)^2+(\Cy-.5)^2),abs(\r-1.5))
%! mission {Posez le cercle orange sur le bleu.} : \e<.13
\filldraw[fill=blue!10,draw=blue,line width=2pt] (1,.5) circle (1.5);
\fill[blue] (1,.5) circle (.06);
\filldraw[fill=orange,fill opacity=.16,draw=orange,line width=2.4pt] (C) circle (\r);
```

=== roue
## Un nombre caché dans chaque roue

Prenons une roue dont le diamètre vaut $1$. Peignez son bord, puis faites-la rouler d’un tour : la peinture laisse sur le sol une trace aussi longue que son périmètre.

La trace mesure [[un peu plus de $3$|exactement $3$|exactement $4$]] diamètres. Ce nombre s’écrit avec la lettre grecque $\pi$, « pi ».

::: Définition
$\pi$ est le quotient du périmètre d’un cercle par son diamètre : $\pi=\dfrac{p}{d}\approx3{,}14$.
Donc $p=\pi d$, ou encore $p=2\pi r$.
:::

```tikz roue
%! vue -.75:4.35 -.75:1.35
%! description {Une roue de diamètre 1 roule sur une règle graduée}
%! curseur u = 0 [0:1:.005] {Tour} lecture 5
%! calcule p = 3.14159265*\u
%! mission {Faites un tour complet.} : \u>.99
%! affiche {Longueur de la trace : $\num[precision=2,zerofill]{\p}$}
\draw[black!35,line width=1pt] (-.55,0) -- (4.25,0);
\foreach \x in {0,1,2,3,4} { \draw[black!60,line width=1pt] (\x,.05) -- (\x,-.09); \node[below=2pt] at (\x,-.06) {$\x$}; }
\foreach \x in {0,.1,...,4.05} \draw[black!35,thin] (\x,0) -- (\x,-.05);
\draw[orange,line width=4pt,line cap=round] (0,0) -- (\p,0);
\fill[blue!9] (\p,.5) circle (.5);
\foreach \k in {0,60,...,300} \draw[blue!45,line width=1.1pt] (\p,.5) -- ++({\k-360*\u}:.5);
\draw[blue,line width=2pt] (\p,.5) circle (.5);
\draw[orange,line width=4pt] (\p,.5) ++(-90:.5) arc (-90:{-90+359.9*(1-\u)}:.5);
\fill[blue] (\p,.5) circle (.05);
```

=== decimales
## Des décimales sans fin

$\pi$ n’est ni une fraction, ni un nombre décimal. C’est un nombre <<irrationnel|Un nombre qui ne peut pas s’écrire comme le quotient de deux entiers.>> : ses décimales ne s’arrêtent jamais et ne se répètent pas en boucle.

Voici les cent soixante premières. Faites glisser le chiffre à chercher : {{chiffres.c 0:9:1}}. Il apparaît {=chiffres: $\num{\n}$} fois.

Aucun motif connu ne permet de deviner la suivante. Mathématiciens et ordinateurs en ont pourtant calculé des milliers de milliards.

Dans les exercices, on garde souvent $\pi\approx$ [[$3{,}14$|$3{,}41$|$4{,}13$]].

```tikz chiffres
%! vue -.6:15.6 -10.5:1.5
%! description {Les premières décimales de pi ; le chiffre choisi est mis en couleur}
%! curseur c = 7 [0:9:1] {Chiffre}
%! calcule n = {15,15,20,16,17,15,13,11,21,17}[\c]
%! mission {Trouvez le chiffre le plus fréquent.} : \n==21
\node[anchor=west] at (-.5,.75) {\Large $\mathbf{3{,}}$};
\foreach \d [count=\k from 0] in {1,4,1,5,9,2,6,5,3,5,8,9,7,9,3,2} { \pgfmathsetmacro{\o}{\d==\c} \fill[orange,opacity=\o] (\k,0) circle (.47); \node[text={\o==1 ? "white" : "black!55"}] at (\k,0) {$\d$}; }
\foreach \d [count=\k from 0] in {3,8,4,6,2,6,4,3,3,8,3,2,7,9,5,0} { \pgfmathsetmacro{\o}{\d==\c} \fill[orange,opacity=\o] (\k,-1) circle (.47); \node[text={\o==1 ? "white" : "black!55"}] at (\k,-1) {$\d$}; }
\foreach \d [count=\k from 0] in {2,8,8,4,1,9,7,1,6,9,3,9,9,3,7,5} { \pgfmathsetmacro{\o}{\d==\c} \fill[orange,opacity=\o] (\k,-2) circle (.47); \node[text={\o==1 ? "white" : "black!55"}] at (\k,-2) {$\d$}; }
\foreach \d [count=\k from 0] in {1,0,5,8,2,0,9,7,4,9,4,4,5,9,2,3} { \pgfmathsetmacro{\o}{\d==\c} \fill[orange,opacity=\o] (\k,-3) circle (.47); \node[text={\o==1 ? "white" : "black!55"}] at (\k,-3) {$\d$}; }
\foreach \d [count=\k from 0] in {0,7,8,1,6,4,0,6,2,8,6,2,0,8,9,9} { \pgfmathsetmacro{\o}{\d==\c} \fill[orange,opacity=\o] (\k,-4) circle (.47); \node[text={\o==1 ? "white" : "black!55"}] at (\k,-4) {$\d$}; }
\foreach \d [count=\k from 0] in {8,6,2,8,0,3,4,8,2,5,3,4,2,1,1,7} { \pgfmathsetmacro{\o}{\d==\c} \fill[orange,opacity=\o] (\k,-5) circle (.47); \node[text={\o==1 ? "white" : "black!55"}] at (\k,-5) {$\d$}; }
\foreach \d [count=\k from 0] in {0,6,7,9,8,2,1,4,8,0,8,6,5,1,3,2} { \pgfmathsetmacro{\o}{\d==\c} \fill[orange,opacity=\o] (\k,-6) circle (.47); \node[text={\o==1 ? "white" : "black!55"}] at (\k,-6) {$\d$}; }
\foreach \d [count=\k from 0] in {8,2,3,0,6,6,4,7,0,9,3,8,4,4,6,0} { \pgfmathsetmacro{\o}{\d==\c} \fill[orange,opacity=\o] (\k,-7) circle (.47); \node[text={\o==1 ? "white" : "black!55"}] at (\k,-7) {$\d$}; }
\foreach \d [count=\k from 0] in {9,5,5,0,5,8,2,2,3,1,7,2,5,3,5,9} { \pgfmathsetmacro{\o}{\d==\c} \fill[orange,opacity=\o] (\k,-8) circle (.47); \node[text={\o==1 ? "white" : "black!55"}] at (\k,-8) {$\d$}; }
\foreach \d [count=\k from 0] in {4,0,8,1,2,8,4,8,1,1,1,7,4,5,0,2} { \pgfmathsetmacro{\o}{\d==\c} \fill[orange,opacity=\o] (\k,-9) circle (.47); \node[text={\o==1 ? "white" : "black!55"}] at (\k,-9) {$\d$}; }
```

=== velo
## Compter les tours

Une roue de vélo a un diamètre de $70$ cm. À chaque tour, le vélo avance de son périmètre, soit environ [[$2{,}2$ m|$70$ cm::C’est le diamètre, pas le périmètre.|$4{,}4$ m::C’est $2\pi\times70$ cm : on a doublé le diamètre.]].

Avec {{velo.n 1:12:1}} tours, il parcourt {=velo: $\num[precision=1,zerofill]{\d}$} m.

Un cycliste roule sur $1$ km. Sa roue fait environ [[455|45|4550]] tours : on divise $1000$ par $2{,}2$.

```tikz velo
%! vue -1.1:7.1 -.5:3
%! description {Une roue de vélo avance d’autant de périmètres qu’elle fait de tours}
%! curseur n = 1 [1:12:1] {Tours}
%! calcule d = .7*3.14159265*\n
%! mission {Dépassez $20$ m.} : \d>20
\draw[black!30,line width=1.2pt] (-1,0) -- (7,0);
\foreach \k in {1,...,\n} { \draw[orange,line width=3.4pt,line cap=round] ({(\k-1)*.5+.05},0) -- ({\k*.5-.05},0); }
\pgfmathsetmacro{\x}{.5*\n}
\foreach \k in {0,20,...,340} \draw[black!35,line width=.6pt] (\x,1.05) -- ++({\k-40*\n}:.98);
\draw[black!75,line width=5pt] (\x,1.05) circle (.98); \draw[blue!50,line width=1pt] (\x,1.05) circle (.84);
\fill[blue] (\x,1.05) circle (.12); \draw[blue,line width=3pt,line cap=round] (\x,1.05) -- ++(.28,1.5) -- ++(-.3,.08);
\draw[blue,line width=3pt,line cap=round] (\x,1.05)++(.28,1.5) -- ++(.1,.32);
```

=== corde
## La plus grande surface

Vous avez une corde de $12$ m et vous voulez entourer le plus grand jardin possible. Quelle forme choisir ?

Augmentez le nombre de côtés. Le périmètre reste égal à $12$ m, mais l’aire [[augmente|diminue|reste la même]].

Plus il y a de côtés, plus la forme ressemble à un cercle. C’est lui qui l’emporte : à périmètre égal, **aucune figure n’a une aire plus grande que le disque**. Une bulle de savon applique la même idée dans l’espace.

```tikz jardin
%! vue -2.6:2.6 -2.45:2.6
%! description {Des polygones réguliers de même périmètre}
%! curseur n = 3 [3:24:1] {Côtés} lecture 5
%! calcule a = 36/(\n*tan(180/\n))
%! calcule r = 6/(\n*sin(180/\n))
%! affiche {Périmètre : $12$ m, aire : $\num[precision=2,zerofill]{\a}$ m$^2$}
%! mission {Dépassez $11$ m$^2$.} : \a>11
\draw[orange!70,dashed,line width=1.1pt] (0,0) circle (1.9099);
\filldraw[fill=blue!13,draw=blue,line width=2.4pt,line join=round] plot[domain=0:360,samples=\n+1,variable=\t] ({90+\t}:\r) -- cycle;
\foreach \k in {1,...,\n} \fill[blue] ({90+360*\k/\n}:\r) circle (.065);
```

=== secteurs
## L’aire du disque

On connaît l’aire d’un rectangle, pas celle d’un disque. Découpons-le donc en parts, et rangeons les parts tête-bêche.

Ouvrez le disque, puis coupez-le en {{parts.n 6:40:2}} parts. Plus les parts sont fines, plus la forme obtenue ressemble à un [[rectangle|triangle|losange]].

- Sa hauteur est le [[rayon $r$|diamètre $d$|périmètre $p$]].
- Sa largeur est la moitié du périmètre, soit [[$\pi r$|$2\pi r$::C’est le périmètre entier.|$r^2$]].

::: À retenir
L’aire d’un disque de rayon $r$ est $\mathcal A=\pi r\times r=\pi r^2$.
:::

```tikz parts
%! vue -3.1:3.1 -3.15:1.85
%! description {Les parts d’un disque se rangent en un rectangle}
%! curseur u = 0 [0:1:.01] {Ouvrir} lecture 3
%! curseur n = 6 [6:40:2] {Parts}
%! mission {Ouvrez le disque.} : \u>.99
%! mission {Prenez au moins $20$ parts.} : \n>=20 && \u>.99
\pgfmathsetmacro{\R}{1.7}\pgfmathsetmacro{\h}{180/\n}\pgfmathsetmacro{\w}{2*\R*sin(\h)}
\foreach \k in {1,...,\n} {
  \pgfmathsetmacro{\pair}{mod(\k,2)}
  \pgfmathsetmacro{\a}{90+360*(\k-.5)/\n}
  \pgfmathsetmacro{\fin}{\pair ? 90+360*(\k>\n/2) : 270}
  \pgfmathsetmacro{\q}{(1-\u)*\a+\u*\fin}
  \pgfmathsetmacro{\px}{\u*((\k-.5)*\w/2-\n*\w/4)}
  \pgfmathsetmacro{\py}{\u*(\pair ? -2.95 : -2.95+\R*cos(\h))}
  \ifodd\k \def\teinte{blue}\else\def\teinte{orange}\fi
  \filldraw[fill=\teinte!22,draw=\teinte,line width=.9pt,line join=round] (\px,\py) -- ++({\q-\h}:\R) arc ({\q-\h}:{\q+\h}:\R) -- cycle;
}
```

=== anneaux
## Une deuxième preuve

Une idée se vérifie bien de deux façons. Cette fois, découpez le disque en anneaux, comme un oignon, puis déroulez-les.

Chaque anneau devient une bande. La plus longue a pour longueur le périmètre, $2\pi r$. L’ensemble forme un triangle de base $2\pi r$ et de hauteur $r$.

Son aire vaut $\dfrac{2\pi r\times r}{2}$, c’est-à-dire [[$\pi r^2$|$2\pi r^2$::N’oubliez pas de diviser par $2$.|$\pi r$]]. Le résultat est bien le même.

```tikz anneaux
%! vue -3.6:3.6 -1.35:2.5
%! description {Les anneaux d’un disque se déroulent en un triangle}
%! curseur u = 0 [0:1:.01] {Dérouler} lecture 4
%! mission {Déroulez tous les anneaux.} : \u>.99
\foreach \k in {14,...,1} {
  \pgfmathsetmacro{\r}{1.05*(\k-.5)/14}
  \pgfmathsetmacro{\v}{min(1,max(0,\u*1.8-.8*(14-\k)/13))}
  \pgfmathsetmacro{\g}{(1-\v)*180+.02}
  \pgfmathsetmacro{\R}{\r*180/\g}
  \pgfmathsetmacro{\m}{100*(\k-1)/13}
  \pgfmathsetmacro{\y}{(1-\v)*1.25+\v*(-1.15+1.05-1.05*(\k-.5)/14)}
  \draw[blue!\m!orange,line width=2.55pt] ({-\R*sin(\g)},{\y+(1-\v)*(-\r)+\R-\R*cos(\g)}) arc ({-90-\g}:{-90+\g}:\R);
}
```

=== archimede
## Encadrer $\pi$ comme Archimède

Comment calculer $\pi$ sans dérouler de roue ? Il y a plus de deux mille ans, Archimède a coincé le cercle entre deux polygones.

Le polygone ((bleu intérieur|encadre.vu=1)) a un périmètre trop petit. Le polygone ((orange extérieur|encadre.vu=2)) a un périmètre trop grand. Avec {{encadre.n 3:96:1}} côtés, on trouve :

{=encadre: $\num[precision=4,zerofill]{\p}<\pi<\num[precision=4,zerofill]{\q}$}

Archimède est allé jusqu’à $96$ côtés, à la main. Il a prouvé que $\pi$ est compris entre $\dfrac{223}{71}$ et $\dfrac{22}{7}$.

Les deux polygones ont-ils un jour le périmètre exact du cercle ? [[Non, jamais|Oui, à $96$ côtés|Oui, à $360$ côtés]]. Ils s’en approchent autant que l’on veut.

```tikz encadre
%! vue -2.95:2.95 -2.95:2.95
%! description {Un cercle entre deux polygones réguliers}
%! curseur n = 4 [3:96:1] {Côtés} lecture 7
%! calcule p = \n*sin(180/\n)
%! calcule q = \n*tan(180/\n)
%! mission {Trouvez les décimales $3{,}14$.} : \p>=3.14 && \q<3.15
\def\vu{0}\pgfmathsetmacro{\e}{2/cos(180/\n)}
\filldraw[fill=orange!16,draw=orange,line width={\vu==2 ? 4 : 1.8},line join=round] plot[domain=0:360,samples=\n+1,variable=\t] ({90+\t}:{min(\e,4)}) -- cycle;
\filldraw[fill=white,draw=black!75,line width=1.5pt] (0,0) circle (2);
\filldraw[fill=blue!13,draw=blue,line width={\vu==1 ? 4 : 1.8},line join=round] plot[domain=0:360,samples=\n+1,variable=\t] ({90+\t}:2) -- cycle;
```

=== exercices
## À vous de calculer

Prenez $\pi\approx3{,}14$ et écrivez chaque réponse sans l’unité.

- Une table ronde a un rayon de $50$ cm. Son périmètre mesure [[=314]] cm.
- Une pizza a un diamètre de $30$ cm. Son rayon mesure [[=15]] cm, et son aire [[=706.5]] cm$^2$.
- Un arrosage tournant atteint $10$ m. Il arrose une surface de [[=314]] m$^2$.

Une pizza de $30$ cm de diamètre coûte $50$ DH, et deux pizzas de $20$ cm coûtent ensemble $50$ DH. On mange davantage avec [[la grande|les deux petites::Comparez $15^2$ et $2\times10^2$.]] : $15^2=225$ et $2\times10^2=200$.

=== bilan
## L’essentiel

::: Le cercle de rayon $r$
Diamètre : $d=2r$.
Périmètre : $p=\pi d=2\pi r$.
Aire du disque : $\mathcal A=\pi r^2$.
Valeur approchée : $\pi\approx3{,}14$.
:::

Attention à ne pas confondre les deux formules. Un périmètre se mesure en cm, une aire en cm$^2$ : le carré de $r^2$ le rappelle.
