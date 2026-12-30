# Conjugué et module

```tikz couverture
%! vue -2.5:2.5 -2.3:2.3
%! description {Un point et son reflet se déplacent ensemble}
%! etat a=0
%! derive a=40
%! depart
\pgfmathsetmacro{\x}{1.7*cos(\a)}\pgfmathsetmacro{\y}{1.15+.6*sin(2*\a)}
\fill[blue!10] (-2.4,0) rectangle (2.4,-2.2);
\foreach \k in {.45,.9,...,1.9} \draw[blue!25,line width=1.3pt,line cap=round] ({-1.6+.5*sin(\a+90*\k)},-\k) -- ++(.8,0) ({.5+.5*cos(\a+90*\k)},-\k) -- ++(.9,0);
\draw[blue!55,line width=1.8pt] (-2.4,0) -- (2.4,0);
\draw[violet!60,dashed,line width=1.4pt] (\x,\y) -- (\x,-\y);
\draw[blue,line width=2.6pt,line cap=round] (0,0) -- (\x,\y); \draw[orange,line width=2.6pt,line cap=round] (0,0) -- (\x,-\y);
\fill[blue] (\x,\y) circle (.19); \fill[orange] (\x,-\y) circle (.19); \fill[black] (0,0) circle (.06);
```

=== reflet
## Le reflet d’un nombre

Au bord d’un lac calme, chaque objet a son reflet. Le bord de l’eau joue ici le rôle de l’axe des réels.

Déplacez $M$ et observez son reflet. La partie réelle est conservée, et la partie imaginaire change de signe.

::: Définition
Le **conjugué** de $z=x+iy$, avec $x$ et $y$ réels, est $\bar z=x-iy$.
Les points $M(z)$ et $M'(\bar z)$ sont symétriques par rapport à l’axe des réels.
:::

Le conjugué de $-3+4i$ est [[$-3-4i$|$3-4i$::La partie réelle ne change pas.|$3+4i$]].

Un nombre égal à son conjugué est sur l’axe horizontal. Il est donc [[réel|imaginaire pur|nul]].

```tikz reflet
%! vue -4.6:4.6 -3.7:3.7
%! description {Un point et son symétrique par rapport à l’axe des réels}
%! point M = (2,2) dans -4:4 -3:3 pas 1
%! montre M -- (-2,3)
%! affiche {$z=\cplx{\Mx}{\My}$ et $\bar z=\cplx{\Mx}{-\My}$}
%! mission {Obtenez $\bar z=-2-3i$.} : \Mx==-2 && \My==3
%! mission {Trouvez $z$ égal à $\bar z$.} : \My==0
\fill[blue!7] (-4.4,0) rectangle (4.4,-3.5);
\repere[complexe]{-4.4:4.4}{-3.5:3.5}
\draw[violet,dashed,line width=1.4pt] (M) -- (\Mx,-\My);
\draw[blue,line width=2.4pt] (0,0) -- (M); \draw[orange,line width=2.4pt] (0,0) -- (\Mx,-\My);
\fill[orange] (\Mx,-\My) circle (.18);
```

=== usages
## Ce que révèle le conjugué

Ajoutez un nombre et son reflet, puis soustrayez-les. Touchez chaque mot pour le voir.

- La ((orange somme|usages.vu=1)) tombe sur l’axe des réels : $z+\bar z=2\operatorname{Re}(z)$.
- La ((violet différence|usages.vu=2)) tombe sur l’axe des imaginaires : $z-\bar z=2i\operatorname{Im}(z)$.

Pour $z=3+2i$, on obtient $z+\bar z=$ [[=6]] et $z-\bar z=$ [[$4i$|$4$::La différence est un imaginaire pur.|$2i$]].

::: Reconnaître un réel, un imaginaire pur
$z$ est réel si et seulement si $\bar z=z$.
$z$ est imaginaire pur si et seulement si $\bar z=-z$.
$z\bar z=x^2+y^2$ est un réel positif ou nul.
:::

```tikz usages
%! vue -3.2:8.2 -4.6:4.8
%! description {La somme et la différence d’un complexe et de son conjugué}
%! point M = (2,2) dans -1:4 -2:2 pas 1
%! calcule s = 2*\Mx
%! calcule d = 2*\My
%! affiche {$z+\bar z=\num{\s}$ et $z-\bar z=\cplx{0}{\d}$}
%! mission {Somme égale à $6$} : \s==6
%! mission {Différence égale à $-2i$} : \d==-2
\def\vu{1}
\repere[complexe,pas=2]{-3:8}{-4.4:4.6}
\coordinate (N) at (\Mx,-\My);
\ifnum\vu=1 \fill[orange!13] (0,0) -- (M) -- (\s,0) -- (N) -- cycle; \draw[orange,line width=3.6pt,line cap=round] (0,0) -- (\s,0); \draw[orange!60,dashed,line width=1.3pt] (M) -- (\s,0) -- (N); \fill[orange] (\s,0) circle (.2); \fi
\ifnum\vu=2 \fill[violet!12] (0,0) -- (M) -- (0,\d) -- (-\Mx,\My) -- cycle; \draw[violet,line width=3.6pt,line cap=round] (0,0) -- (0,\d); \draw[violet!60,dashed,line width=1.3pt] (M) -- (0,\d) -- (-\Mx,\My) -- (0,0); \fill[violet] (0,\d) circle (.2); \fi
\draw[blue,line width=2.4pt] (0,0) -- (M); \draw[blue!45,line width=2.2pt] (0,0) -- (N); \fill[blue!55] (N) circle (.17);
```

=== regles
## Conjugué et opérations

Le conjugué traverse toutes les opérations. On peut calculer d’abord, ou conjuguer d’abord : le résultat est le même.

| Opération | Règle |
| Somme | $\overline{z+z'}=\bar z+\overline{z'}$ |
| Produit | $\overline{zz'}=\bar z\times\overline{z'}$ |
| Quotient | $\overline{\left(\dfrac z{z'}\right)}=\dfrac{\bar z}{\overline{z'}}$ |
| Puissance | $\overline{z^n}=(\bar z)^n$ |

Voici une application sans aucun développement. Soit $u=(2+3i)^n+(2-3i)^n$, avec $n$ entier.

On conjugue : $\bar u=(2-3i)^n+(2+3i)^n=$ [[$u$|$-u$|$0$]]. Donc $u$ est [[un réel|un imaginaire pur]], quel que soit $n$.

=== conjequation
## Une équation avec $z$ et $\bar z$

Quand $z$ et $\bar z$ apparaissent ensemble, on ne peut pas factoriser. On pose $z=x+iy$, avec $x$ et $y$ réels.

Résolvons $2z+\bar z=6+3i$.

- On remplace : $2(x+iy)+(x-iy)=$ [[$3x+iy$|$3x+3iy$::$2iy-iy=iy$.|$x+iy$]].
- On compare les parties réelles : $3x=6$, donc $x=$ [[=2]].
- On compare les parties imaginaires : $y=$ [[=3]].

La solution est $z=2+3i$.

=== module
## Module d’un complexe

À quelle distance de $O$ se trouve le point $M(z)$ ? Le triangle rectangle de la figure donne la réponse avec Pythagore.

::: Définition
Le **module** de $z=x+iy$, avec $x$ et $y$ réels, est la distance $OM$ :
$|z|=\sqrt{x^2+y^2}=\sqrt{z\bar z}$.
:::

Déplacez $M$ et cherchez un point à la distance $5$ de $O$, en dehors des axes.

Pour $z=-3+4i$, on calcule $|z|=\sqrt{9+16}=$ [[=5]]. Pour un réel, le module est la valeur absolue : $|-7|=$ [[=7]].

```tikz module
%! vue -5.2:5.2 -4.4:5
%! description {La distance d’un point à l’origine}
%! point M = (2,1) dans -5:5 -4:4 pas 1
%! montre M -- (4,2)
%! calcule n = \Mx*\Mx+\My*\My
%! calcule r = sqrt(\n)
%! affiche {$|z|=\sqrt{\num{\n}}\vaut{\r}$}
%! mission {$|z|=5$, hors des axes} : \n==25 && \Mx*\My!=0
\repere[complexe]{-5:5}{-4.2:4.8}
\draw[blue!30,line width=1.4pt] (0,0) circle (\r);
\fill[blue!10] (0,0) -- (\Mx,0) -- (M) -- cycle;
\draw[orange,line width=3.6pt,line cap=round] (0,0) -- (\Mx,0); \draw[violet,line width=3.6pt,line cap=round] (\Mx,0) -- (M);
\draw[blue,line width=3.4pt,line cap=round] (0,0) -- (M);
```

=== reglesmodule
## Module et opérations

Le module se comporte très bien avec les produits. C’est la clé de nombreux calculs rapides.

::: Propriétés
$|zz'|=|z|\times|z'|$, $\left|\dfrac z{z'}\right|=\dfrac{|z|}{|z'|}$ et $|z^n|=|z|^n$.
$|\bar z|=|-z|=|z|$. De plus, $|z|=0$ équivaut à $z=0$.
:::

Calculons le module de $Z=\dfrac{(1+i)^6}{3-4i}$ sans développer.

- $|1+i|=$ [[$\sqrt2$|$2$::On prend la racine de $1+1$.|$1$]], donc $|(1+i)^6|=\left(\sqrt2\right)^6=$ [[=8]].
- $|3-4i|=$ [[=5]].

Donc $|Z|=\dfrac85$.

Pour une somme, il n’y a pas d’égalité en général.

=== bras
## Inégalité triangulaire

Le bras d’un robot a deux parties, de longueurs $|z|$ et $|z'|$. Sa pince est au point d’affixe $z+z'$.

Pliez le coude. La pince est au plus loin quand les deux parties sont [[alignées, dans le même sens|perpendiculaires|repliées l’une sur l’autre]].

::: Inégalité triangulaire
Pour tous complexes $z$ et $z'$ : $|z+z'|\leq|z|+|z'|$.
:::

```tikz bras
%! vue -2.2:4.3 -2.2:2.6
%! description {Un bras articulé formé de deux segments}
%! curseur a = 95 [0:180:1] {Coude}
%! calcule px = 2.4*cos(18)+1.5*cos(18+\a)
%! calcule py = 2.4*sin(18)+1.5*sin(18+\a)
%! calcule r = sqrt(\px*\px+\py*\py)
%! affiche {$|z|=2{,}4$ et $|z'|=1{,}5$ \\ $|z+z'|\vaut{\r}$}
%! mission {Portée la plus grande} : \a<1
%! mission {Portée la plus petite} : \a>179
\draw[black!18,dashed,line width=1.1pt] (0,0) circle (3.9); \draw[black!30,line width=1.2pt] (-2,-.42) -- (4,-.42);
\coordinate (O) at (0,0); \coordinate (E) at (18:2.4); \coordinate (P) at (\px,\py);
\fill[black!55,rounded corners=3pt] (-.45,-.42) rectangle (.45,-.05);
\draw[violet,dashed,line width=1.8pt] (O) -- (P);
\draw[blue,line width=9pt,line cap=round] (O) -- (E); \draw[orange,line width=7pt,line cap=round] (E) -- (P);
\fill[white] (O) circle (.09) (E) circle (.08); \draw[black!65,line width=2.4pt,line cap=round] (P) ++({18+\a+35}:.3) -- (P) -- ++({18+\a-35}:.3);
```

=== distance
## Distance et cercle

L’affixe de $\overrightarrow{AM}$ est $z-z_A$. Sa longueur est donc un module.

::: Propriété
$AB=|z_B-z_A|$.
:::

Une antenne placée en $A(1+i)$ couvre une zone de rayon $2$. Cherchez des points situés à la distance $2$ de $A$ : chacun laisse une marque.

Tous ces points forment un ((orange cercle|antenne.vu=1)). L’égalité $|z-(1+i)|=2$ décrit le cercle de centre $A(1+i)$ et de rayon $2$.

L’égalité $|z-3+2i|=4$ décrit le cercle de rayon $4$ et de centre d’affixe [[$3-2i$|$-3+2i$|$3+2i$::Écrivez $z-3+2i=z-(3-2i)$.]].

```tikz antenne
%! vue -3.2:5.2 -2.8:5
%! description {Un point à placer à une distance donnée d’une antenne}
%! point M = (4,3.5) dans -2.6:4.6 -2.2:4.2
%! montre M -- (3,1)
%! calcule d = sqrt((\Mx-1)^2+(\My-1)^2)
%! affiche {$AM\vaut{\d}$}
%! trace M [orange] points 400 si abs(\d-2)<.05
%! mission {Distance $2$, à droite de $A$} : abs(\d-2)<.05 && \Mx>1.6
%! mission {Distance $2$, à gauche de $A$} : abs(\d-2)<.05 && \Mx<.4
\def\vu{0}
\repere[complexe]{-3:5}{-2.6:4.8}
\ifnum\vu=1 \filldraw[fill=orange!10,draw=orange,line width=3pt] (1,1) circle (2); \fi
\draw[blue!60,line width=1.8pt] (1,1) -- (M);
\draw[black!70,line width=2.2pt,line cap=round] (.78,.45) -- (1,1) -- (1.22,.45) (.87,.68) -- (1.13,.68);
\foreach \r in {.2,.34} \draw[orange,line width=1.6pt] (1,1) ++(-40:\r) arc (-40:40:\r) (1,1) ++(140:\r) arc (140:220:\r);
\fill[blue] (1,1) circle (.09); \node[above=11pt] at (1,1) {$A$};
```

=== mediatrice
## Médiatrice d’un segment

Deux antennes sont placées en $A(-2-i)$ et $B(2+i)$. Un téléphone se connecte à la plus proche.

Cherchez des points $M$ situés à égale distance des deux antennes.

Ces points forment la ((orange frontière|frontiere.vu=1)) entre les deux zones. C’est la [[médiatrice|bissectrice|médiane]] du segment $[AB]$.

::: Propriété
L’ensemble des points $M(z)$ tels que $|z-z_A|=|z-z_B|$ est la médiatrice de $[AB]$.
:::

```tikz frontiere
%! vue -4.6:4.6 -3.8:3.9
%! description {Un point à placer à égale distance de deux autres}
%! point M = (3,-1) dans -4:4 -3:3 pas .5
%! montre M -- (1,-2)
%! calcule a = sqrt((\Mx+2)^2+(\My+1)^2)
%! calcule b = sqrt((\Mx-2)^2+(\My-1)^2)
%! affiche {$MA\vaut{\a}$ et $MB\vaut{\b}$}
%! trace M [orange] points 60 si abs(\a-\b)<.01
%! mission {Au-dessous de l’axe réel} : abs(\a-\b)<.01 && \My<0
%! mission {Au-dessus de l’axe réel} : abs(\a-\b)<.01 && \My>0
\def\vu{0}
\ifnum\vu=1 \fill[blue!9] (-4.4,3.6) -- (-1.8,3.6) -- (1.75,-3.5) -- (-4.4,-3.5) -- cycle; \fill[violet!9] (4.4,3.6) -- (-1.8,3.6) -- (1.75,-3.5) -- (4.4,-3.5) -- cycle; \fi
\repere[complexe]{-4.4:4.4}{-3.6:3.7}
\ifnum\vu=1 \draw[orange,line width=3pt] (-1.8,3.6) -- (1.75,-3.5); \fi
\draw[black!30,line width=1.3pt] (-2,-1) -- (2,1);
\draw[blue,line width=2.2pt] (-2,-1) -- (M); \draw[violet,line width=2.2pt] (2,1) -- (M);
\fill[blue] (-2,-1) circle (.17) node[below=6pt] {$A$}; \fill[violet] (2,1) circle (.17) node[above=6pt] {$B$};
```

=== triangle
## Nature d’un triangle

On donne $A(2+i)$, $B(-1+2i)$ et $C(1-2i)$. Calculons les trois longueurs.

- $AB=|-3+i|=$ [[$\sqrt{10}$|$\sqrt8$::On ajoute les carrés : $9+1$.|$10$]].
- $AC=|-1-3i|=\sqrt{10}$.
- $BC=|2-4i|=$ [[$\sqrt{20}$|$\sqrt{12}$|$6$]].

Comme $AB=AC$, le triangle est isocèle en $A$. De plus, $AB^2+AC^2=20=BC^2$.

Le triangle $ABC$ est donc [[rectangle isocèle en $A$|équilatéral|rectangle en $B$]].

=== exercices
## À vous de calculer

- Le module de $5-12i$ est [[=13]].
- Le module de $\dfrac{3+4i}{1-i}$ est [[$\dfrac5{\sqrt2}$|$\dfrac52$|$5\sqrt2$]].
- L’égalité $|2z-4i|=6$ s’écrit aussi $|z-2i|=$ [[=3]].
- L’ensemble des points $M(z)$ tels que $|z-1|=|z+i|$ est [[une médiatrice|un cercle|un point]].
- Si $|z|=1$, alors $\dfrac1z=$ [[$\bar z$|$z$|$-z$]].

=== bilan
## L’essentiel

::: Conjugué
$\bar z=x-iy$ est le symétrique de $z$ par rapport à l’axe des réels.
$z$ est réel si $\bar z=z$, imaginaire pur si $\bar z=-z$.
:::

::: Module
$|z|=\sqrt{x^2+y^2}=OM$ et $AB=|z_B-z_A|$.
$|z-z_A|=r$ : cercle de centre $A$ et de rayon $r$.
$|z-z_A|=|z-z_B|$ : médiatrice de $[AB]$.
:::
