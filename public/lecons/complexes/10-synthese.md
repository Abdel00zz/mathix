# Problèmes de synthèse

```tikz couverture
%! vue -2.5:2.5 -2.3:2.3
%! description {Un carré tourne dans un cercle}
%! etat a=0
%! derive a=24
%! depart
\draw[blue!30,line width=1.6pt] (0,0) circle (2);
\foreach \k/\r/\o in {0/2/.16,15/1.63/.3,30/1.37/.5,45/1.18/.8} \fill[blue,opacity=\o] ({\a+\k*1.2}:\r) -- ({\a+\k*1.2+90}:\r) -- ({\a+\k*1.2+180}:\r) -- ({\a+\k*1.2+270}:\r) -- cycle;
\foreach \k/\c in {0/orange,90/violet,180/orange,270/violet} \fill[\c] ({\a+\k}:2) circle (.16);
\fill[white] (0,0) circle (.13);
```

=== choisir
## Choisir la bonne écriture

Dans un problème, la première décision compte beaucoup : quelle écriture rend le calcul le plus court ?

Reliez chaque travail à l’outil le plus adapté.

```tikz choisir
%! vue -.25:9 -.4:4.5
%! description {Quatre travaux à relier à quatre outils}
%! prise A = (1.6,3.9) 3.2x.95 {Somme}
%! prise B = (1.6,2.7) 3.2x.95 {Puissance}
%! prise C = (1.6,1.5) 3.2x.95 {Longueur}
%! prise D = (1.6,.3) 3.2x.95 {Angle}
%! cible K = (6.95,3.9) 3.9x.95 {Argument}
%! cible L = (6.95,2.7) 3.9x.95 {Module}
%! cible N = (6.95,1.5) 3.9x.95 {Algébrique}
%! cible P = (6.95,.3) 3.9x.95 {Exponentielle}
%! verifie {Vérifier} si \A*\B*\C*\D>0
%! mission {Quatre bons outils} : \A==3 && \B==4 && \C==2 && \D==1
%! conseil {Pour une somme, on ajoute les parties réelles et les parties imaginaires.} si \A!=3
%! conseil {Pour une puissance, on multiplie l’argument par $n$.} si \B!=4
%! conseil {$AB=|z_B-z_A|$ et l’angle se lit sur un argument.}
```

=== carre
## Équation et carré

**Énoncé.** On considère l’équation $(E)$ : $z^2-4z+8=0$. On note $A$ et $B$ les images de ses solutions, avec $\operatorname{Im}(z_A)>0$.

- $\Delta=16-32=$ [[=-16]], donc $z_A=$ [[$2+2i$|$2+4i$|$4+2i$]] et $z_B=\overline{z_A}$.
- Forme exponentielle : $z_A=$ [[$2\sqrt2e^{i\frac\pi4}$|$4e^{i\frac\pi4}$::Le module vaut $\sqrt{4+4}$.|$2\sqrt2e^{i\frac\pi2}$]] et $z_B=2\sqrt2e^{-i\frac\pi4}$.
- $\dfrac{z_B}{z_A}=e^{-i\frac\pi2}=$ [[$-i$|$i$|$-1$]]. Le triangle $OAB$ est donc rectangle isocèle en $O$.

Placez le point $D$ pour que $OADB$ soit un carré. Son affixe est $z_D=z_A+z_B=$ [[=4]].

```tikz carre
%! vue -1.6:5.6 -3.4:3.5
%! description {Un quadrilatère dont le sommet D se déplace}
%! point D = (4,2) dans -1:5 -3:3 pas 1
%! montre D -- (3,1)
%! calcule ok = \Dx==4 && \Dy==0
%! mission {Formez le carré $OADB$.} : \ok==1
\repere[complexe]{-1.4:5.4}{-3.2:3.3}
\coordinate (O) at (0,0); \coordinate (A) at (2,2); \coordinate (B) at (2,-2);
\fill[blue,opacity={\ok ? .22 : .08}] (O) -- (A) -- (D) -- (B) -- cycle;
\draw[blue!55,dashed,line width=1.8pt] (A) -- (D) -- (B);
\draw[blue,line width=3pt,line cap=round] (B) -- (O) -- (A);
\draw[orange,line width=2.2pt] (45:.42) -- ($(45:.42)+(-45:.42)$) -- (-45:.42);
\fill[blue] (A) circle (.12) node[above=5pt] {$A$}; \fill[blue] (B) circle (.12) node[below=5pt] {$B$}; \node[blue,above right=5pt] at (D) {$D$};
```

=== suite
## Puissances et entiers

On garde $z_A=2\sqrt2e^{i\frac\pi4}$. Calculons $z_A^4$.

- $\left(2\sqrt2\right)^4=8^2=$ [[=64]] et $4\times\dfrac\pi4=\pi$. Donc $z_A^4=$ [[=-64]].
- Le nombre $z_A^n$ est réel quand $n\dfrac\pi4$ est un multiple de $\pi$. L’entier $n$ est alors un multiple de [[=4]].

=== rotation
## Rotation et cercle

**Énoncé.** Soit $r$ la rotation de centre $\Omega(1+i)$ et d’angle $\dfrac\pi2$. On donne $A(4+i)$.

- L’écriture complexe de $r$ est $z'=iz+$ [[=2]].
- Le point $B=r(A)$ a pour affixe $i(4+i)+2=$ [[$1+4i$|$3+4i$::$i\times i=-1$.|$1+i$]].
- Le point $C=r(B)$ a pour affixe [[$-2+i$|$2+i$|$-2-i$]].
- Le point $D=r(C)$ a pour affixe $i(-2+i)+2=$ [[$1-2i$|$-1-2i$|$3-2i$]].

La rotation conserve la distance à $\Omega$. Les quatre points sont donc sur le cercle de centre $\Omega$ et de rayon $\Omega A=$ [[=3]].

Ce cercle est l’ensemble des points $M(z)$ tels que $|z-1-i|=3$, et $ABCD$ est un [[carré|losange non carré|rectangle non carré]].

```tikz tourne
%! vue -2.9:4.9 -2.9:4.9
%! description {Un point tourne par quarts de tour autour d’un centre}
%! curseur t = 0 [0:270:1] {Rotation} lecture 6
%! mission {Faites trois quarts de tour.} : \t>269
\repere[complexe]{-2.7:4.7}{-2.7:4.7}
\coordinate (W) at (1,1); \coordinate (M) at ($(W)+(\t:3)$);
\draw[blue!22,line width=1.4pt] (W) circle (3);
\fill[blue!8] (W) -- (4,1) arc (0:\t:3) -- cycle;
\draw[orange,line width=3pt,line cap=round] (4,1) arc (0:\t:3);
\ifdim\t pt>89.5pt \draw[blue,line width=2.6pt] (4,1) -- (1,4); \fill[blue] (1,4) circle (.14) node[above=5pt] {$B$}; \fi
\ifdim\t pt>179.5pt \draw[blue,line width=2.6pt] (1,4) -- (-2,1); \fill[blue] (-2,1) circle (.14) node[above left=4pt] {$C$}; \fi
\ifdim\t pt>269.5pt \draw[blue,line width=2.6pt] (-2,1) -- (1,-2) -- (4,1); \fill[blue] (1,-2) circle (.14) node[below=5pt] {$D$}; \fi
\draw[violet,line width=2.4pt] (W) -- (M); \fill[orange] (M) circle (.16);
\fill[blue] (4,1) circle (.12) node[above right=4pt] {$A$}; \fill[violet] (W) circle (.11) node[below left=3pt] {$\Omega$};
```

=== ensemble
## Équation et ensemble de points

**Énoncé.** On cherche l’ensemble $\mathscr E$ des points $M(z)$ tels que $|iz-1+3i|=2$.

- On factorise par $i$ : $iz-1+3i=i\left(z+\dfrac{-1+3i}i\right)$.
- Comme $\dfrac{-1+3i}i=-i(-1+3i)=$ [[$3+i$|$-3+i$::$-i\times3i=3$.|$3-i$]], on obtient $|i|\times|z+3+i|=2$.
- Or $|i|=1$. Donc $\mathscr E$ est le cercle de rayon [[=2]] et de centre d’affixe [[$-3-i$|$3+i$::Écrivez $z+3+i=z-(-3-i)$.|$-3+i$]].

=== bilan
## Pour bien rédiger

::: Avant de rendre sa copie
Écrire « $x$ et $y$ réels » avant de comparer des parties réelles.
Vérifier qu’un module est positif et qu’un argument est donné à $2\pi$ près.
Vérifier un résultat sur la figure : quadrant, longueur, angle.
Donner l’ensemble complet : nature, centre, rayon ou droite.
:::

Vous savez maintenant calculer avec les complexes, et lire une figure dans un calcul.
