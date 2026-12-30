# Opérations dans $\mathbb C$

```tikz couverture
%! vue -2.5:2.5 -2.3:2.3
%! description {Deux flèches et leur somme tournent ensemble}
%! etat a=10
%! derive a=26
%! depart
\pgfmathsetmacro{\p}{70+35*cos(\a)}
\coordinate (O) at (0,0); \coordinate (A) at (\a:1.25); \coordinate (B) at ({\a+\p}:1.05); \coordinate (S) at ($(A)+(B)$);
\foreach \r in {.7,1.4,2.1} \draw[blue!18,line width=1pt] (O) circle (\r);
\fill[blue!12] (O) -- (A) -- (S) -- (B) -- cycle;
\draw[orange!60,dashed,line width=1.4pt] (B) -- (S); \draw[violet!60,dashed,line width=1.4pt] (A) -- (S);
\draw[orange,line width=3.2pt,->,line cap=round] (O) -- (A); \draw[violet,line width=3.2pt,->,line cap=round] (O) -- (B);
\draw[blue,line width=3.6pt,->,line cap=round] (O) -- (S); \fill[blue] (O) circle (.1);
```

=== somme
## Somme de deux complexes

Deux hélices poussent un drone en même temps. Leurs effets s’ajoutent dans chaque direction.

Pour les complexes, c’est la même règle : on ajoute les parties réelles entre elles, puis les parties imaginaires entre elles.

Déplacez les points orange et violet. Le point bleu montre leur somme.

Par exemple, $(3+i)+(-1+2i)=$ [[=2]] $+$ [[=3]] $i$.

Deux nombres dont la somme est nulle sont **opposés**. L’opposé de $2-i$ est [[$-2+i$|$2+i$::Il faut changer les deux signes.|$-2-i$]].

```tikz somme
%! vue -4.6:4.6 -3.6:4.7
%! description {Deux complexes et leur somme}
%! point A = (3,1) dans -4:4 -3:4 pas 1 couleur orange
%! point B = (-1,2) dans -4:4 -3:4 pas 1 couleur violet
%! montre B -- (-3,3)
%! calcule sx = \Ax+\Bx
%! calcule sy = \Ay+\By
%! affiche {$(\cplx{\Ax}{\Ay})+(\cplx{\Bx}{\By})=\cplx{\sx}{\sy}$}
%! mission {Formez la somme $4i$.} : \sx==0 && \sy==4
%! mission {Formez une somme nulle.} : \sx==0 && \sy==0 && abs(\Ax)+abs(\Ay)>0
\repere[complexe]{-4.4:4.4}{-3.4:4.5}
\coordinate (S) at (\sx,\sy);
\fill[blue!9] (0,0) -- (A) -- (S) -- (B) -- cycle;
\draw[violet!65,dashed,line width=1.3pt] (A) -- (S); \draw[orange!65,dashed,line width=1.3pt] (B) -- (S);
\draw[orange,line width=2.8pt] (0,0) -- (A); \draw[violet,line width=2.8pt] (0,0) -- (B);
\draw[blue,line width=3.2pt] (0,0) -- (S);
\fill[blue] (S) circle (.17);
```

=== produit
## Produit de deux complexes

Pour multiplier, on développe comme avec des nombres réels. Une seule chose change : on remplace $i^2$ par $-1$.

Développons $(2+3i)(1+2i)$. Posez chaque produit dans sa case.

Il reste à regrouper. La partie réelle vaut $2-6=$ [[=-4]] et la partie imaginaire vaut $4+3=$ [[=7]].

::: Propriété
Le produit $(x+iy)(x'+iy')$ a pour partie réelle $xx'-yy'$ et pour partie imaginaire $xy'+x'y$.
Inutile d’apprendre ces formules : on développe à chaque fois.
:::

```tikz grille
%! vue -.35:7.3 -1.75:5.15
%! description {Un tableau de multiplication à compléter}
%! case K = (2.55,3.35) 2.1x1.1 {2 fois 1}
%! case L = (5.15,3.35) 2.1x1.1 {2 fois 2i}
%! case N = (2.55,1.95) 2.1x1.1 {3i fois 1}
%! case P = (5.15,1.95) 2.1x1.1 {3i fois 2i}
%! tuile A = (1.15,.35) 1.9x.95 {$4i$}
%! tuile B = (3.5,.35) 1.9x.95 {$6$}
%! tuile C = (5.85,.35) 1.9x.95 {$2$}
%! tuile D = (1.15,-.95) 1.9x.95 {$6i$}
%! tuile E = (3.5,-.95) 1.9x.95 {$-6$}
%! tuile F = (5.85,-.95) 1.9x.95 {$3i$}
%! verifie {Vérifier} si \Kn*\Ln*\Nn*\Pn>0
%! mission {Quatre produits justes} : \K==3 && \L==1 && \N==6 && \P==5
%! conseil {$3i\times2i=6i^2$. Remplacez $i^2$ par $-1$.} si \P!=5
%! conseil {Multipliez le nombre de la ligne par celui de la colonne.}
\node at (.55,4.6) {$\times$};
\node[blue] at (2.55,4.6) {$1$}; \node[blue] at (5.15,4.6) {$2i$};
\node[orange] at (.55,3.35) {$2$}; \node[orange] at (.55,1.95) {$3i$};
\draw[black!18,line width=1.1pt] (1.15,4.95) -- (1.15,1.3) (0,4.15) -- (6.4,4.15);
```

=== puissances
## Puissances de $i$

Chaque multiplication par $i$ fait un quart de tour. Après quatre quarts de tour, on retrouve le départ.

::: Propriété
$i^0=1$, $i^1=i$, $i^2=-1$, $i^3=-i$, puis tout recommence : $i^4=1$.
:::

Pour calculer $i^n$, il suffit donc de connaître le reste de la division de $n$ par [[=4]].

Par exemple, $2027=4\times506+3$. Donc $i^{2027}=i^3=$ [[$-i$|$i$|$-1$::C’est la valeur de $i^2$.|$1$]].

```tikz cadran
%! vue -2.15:2.15 -2:2.05
%! description {Une flèche avance d’un quart de tour à chaque multiplication par i}
%! curseur n = 0 [0:12:1] {$n$}
%! affiche {$i^{\num{\n}}=1$} si mod(\n,4)==0
%! affiche {$i^{\num{\n}}=i$} si mod(\n,4)==1
%! affiche {$i^{\num{\n}}=-1$} si mod(\n,4)==2
%! affiche {$i^{\num{\n}}=-i$} si mod(\n,4)==3
%! mission {Revenez à $1$.} : \n>0 && mod(\n,4)==0
%! mission {Calculez $i^{11}$.} : \n==11
\draw[black!25,line width=1.1pt] (-1.75,0) -- (1.75,0) (0,-1.7) -- (0,1.7);
\draw[blue!30,line width=1.4pt] (0,0) circle (1.4);
\ifnum\n>0 \draw[orange,line width=2.2pt,line cap=round] plot[domain=0:{90*\n},samples={12+8*\n},variable=\k] ({\k}:{.35+\k*.0008}); \fi
\foreach \k/\p in {0/right,90/above,180/left,270/below} \fill[blue!60] (\k:1.4) circle (.07);
\node[right=6pt] at (1.4,-.18) {$1$}; \node[above right=2pt] at (0,1.4) {$i$}; \node[left=6pt] at (-1.4,-.18) {$-1$}; \node[below right=2pt] at (0,-1.4) {$-i$};
\draw[blue,line width=3.4pt,->,line cap=round] (0,0) -- ({90*\n}:1.4); \fill[blue] (0,0) circle (.07);
```

=== carre
## Identités remarquables

Les identités remarquables restent vraies dans $\mathbb C$. Développons un carré :

$(3+2i)^2=9+12i+4i^2=$ [[=5]] $+$ [[=12]] $i$.

Certains carrés surprennent. Déplacez le point bleu : le point orange est son carré. Cherchez un nombre dont le carré vaut $2i$.

Un produit donne toujours un réel positif ou nul :

::: Propriété
$(x+iy)(x-iy)=x^2-(iy)^2=x^2+y^2$.
:::

Ainsi, $(1+2i)(1-2i)=$ [[=5]].

```tikz carre
%! vue -5.2:5.2 -4.7:4.7
%! description {Un complexe et son carré}
%! point M = (2,1) dans -2:2 -2:2 pas 1
%! montre M -- (1,2)
%! calcule cx = \Mx*\Mx-\My*\My
%! calcule cy = 2*\Mx*\My
%! affiche {$z=\cplx{\Mx}{\My}$ et $z^2=\cplx{\cx}{\cy}$}
%! mission {Un carré égal à $2i$} : \cx==0 && \cy==2
%! mission {Un carré égal à $-4$} : \cx==-4 && \cy==0
\repere[complexe]{-5:5}{-4.5:4.5}
\draw[orange,line width=2.4pt] (0,0) -- (\cx,\cy); \draw[blue,line width=2.4pt] (0,0) -- (M);
\fill[orange] (\cx,\cy) circle (.2);
```

=== quotient
## Trouver le facteur manquant

Diviser $4+3i$ par $1+2i$, c’est chercher le nombre $z$ tel que $z\times(1+2i)=4+3i$.

Déplacez $z$. Le point orange montre le produit $z(1+2i)$. Amenez-le sur la cible.

On trouve $z=$ [[$2-i$|$2+i$|$1+2i$]]. Il reste à retrouver ce résultat par le calcul.

```tikz cherche
%! vue -4.6:6.6 -4.1:5.2
%! description {Un point z et son produit par 1+2i, à amener sur une cible}
%! point Z = (1,1) dans -2:3 -2:2 pas 1
%! montre Z -- (0,-1)
%! calcule wx = \Zx-2*\Zy
%! calcule wy = 2*\Zx+\Zy
%! affiche {$(\cplx{\Zx}{\Zy})(1+2i)=\cplx{\wx}{\wy}$}
%! mission {Atteignez $4+3i$.} : \wx==4 && \wy==3
\repere[complexe]{-4.4:6.4}{-3.9:5}
\draw[orange!70,line width=1.6pt] (4,3) circle (.42) circle (.24);
\draw[orange,line width=2.4pt] (0,0) -- (\wx,\wy); \draw[blue,line width=2.4pt] (0,0) -- (Z);
\fill[orange] (\wx,\wy) circle (.19);
```

=== methode
## Diviser deux complexes

On veut un dénominateur réel. L’identité $(x+iy)(x-iy)=x^2+y^2$ fait disparaître $i$.

- On multiplie le numérateur et le dénominateur par $1-2i$ : $\dfrac{4+3i}{1+2i}=\dfrac{(4+3i)(1-2i)}{(1+2i)(1-2i)}$.
- Le numérateur vaut $4-8i+3i-6i^2=$ [[$10-5i$|$-2-5i$::Attention : $-6i^2=+6$.|$10-11i$]].
- Le dénominateur vaut $1^2+2^2=$ [[=5]].

On divise chaque partie par $5$ : $\dfrac{4+3i}{1+2i}=$ [[$2-i$|$2-5i$::Les deux parties se divisent par $5$.|$10-i$]].

::: Inverse d’un complexe non nul
$\dfrac1{x+iy}=\dfrac{x-iy}{x^2+y^2}$.
:::

=== equation
## Résoudre une équation du premier degré

Une équation avec un seul $z$ se résout comme dans $\mathbb R$. Résolvons $(3+i)z=z+5i$.

- On regroupe les termes en $z$ : $(3+i)z-z=5i$, soit ([[$2+i$|$3$::On factorise : $3+i-1$.|$4+i$]])$\,z=5i$.
- On divise : $z=\dfrac{5i}{2+i}=\dfrac{5i(2-i)}{5}=i(2-i)$.
- On développe : $z=2i-i^2=$ [[=1]] $+$ [[=2]] $i$.

On vérifie toujours : $(3+i)(1+2i)=1+7i$ et $(1+2i)+5i=1+7i$.

=== exercices
## À vous de calculer

- $(5-2i)-(1+4i)=$ [[$4-6i$|$4+2i$::On soustrait aussi $4i$.|$6-6i$]].
- $(1+i)^2=$ [[$2i$|$2$|$1+2i$]].
- On en déduit $(1+i)^8=\left((1+i)^2\right)^4=(2i)^4=$ [[=16]].
- $\dfrac1i=$ [[$-i$|$i$::Vérifiez : $i\times i=-1$.|$-1$]].
- $i^{40}+i^{41}=$ [[$1+i$|$0$|$2i$]].

=== bilan
## L’essentiel

::: Calculer dans $\mathbb C$
Somme : on ajoute les parties réelles, puis les parties imaginaires.
Produit : on développe et on remplace $i^2$ par $-1$.
Quotient : on multiplie en haut et en bas par $x-iy$ pour obtenir le dénominateur réel $x^2+y^2$.
Puissances de $i$ : elles se répètent toutes les quatre.
:::
