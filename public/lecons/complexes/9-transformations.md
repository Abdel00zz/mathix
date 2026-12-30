# Transformations du plan

```tikz couverture
%! vue -2.5:2.5 -2.3:2.3
%! description {Une étoile de zellige tourne lentement}
%! etat a=0
%! derive a=12
%! depart
\foreach \k in {0,45,...,315} {
  \fill[blue] ({\k+\a}:1.35) -- ({\k+\a+22.5}:.95) -- (0,0) -- ({\k+\a-22.5}:.95) -- cycle;
  \fill[orange] ({\k+\a+22.5}:1.02) -- ({\k+\a+9}:1.48) -- ({\k+\a+22.5}:2) -- ({\k+\a+36}:1.48) -- cycle;
  \fill[violet] ({\k+\a}:1.5) -- ({\k+\a+7}:1.72) -- ({\k+\a}:2.05) -- ({\k+\a-7}:1.72) -- cycle;
  \draw[white,line width=1.8pt] (0,0) -- ({\k+\a+22.5}:.95);
}
\fill[white] (0,0) circle (.3); \fill[orange] (0,0) circle (.2);
```

=== translation
## Translation

Un jeu vidéo déplace, agrandit et fait tourner des images. Derrière l’écran, chaque point est un nombre, et chaque mouvement est un calcul.

Pour faire glisser une figure, on ajoute le même nombre à tous ses points. Déplacez la flèche pour poser le voilier sur son ombre.

::: Translation
La translation de vecteur $\vec u$ d’affixe $b$ associe à $M(z)$ le point $M'(z')$ tel que $z'=z+b$.
:::

La translation de vecteur d’affixe $3-2i$ envoie $A(-1+5i)$ sur le point d’affixe [[$2+3i$|$-4+7i$::On ajoute l’affixe du vecteur.|$2+7i$]].

```tikz glisse
%! vue -4.6:4.6 -3.4:3.7
%! description {Un voilier à faire glisser jusqu’à son ombre}
%! point U = (1,1) dans -4:4 -3:3 pas 1 couleur orange
%! montre U -- (2,-1)
%! affiche {$z'=z+(\cplx{\Ux}{\Uy})$}
%! mission {Voilier sur son ombre} : \Ux==4 && \Uy==-2
\repere[complexe,sans valeurs]{-4.4:4.4}{-3.2:3.5}
\foreach \x/\y/\c/\o in {4/-2/black/.16,0/0/blue/.28,\Ux/\Uy/blue/.95} \fill[\c,opacity=\o,shift={({-2.4+\x},{.7+\y})}] (-.75,0) -- (.75,0) -- (.5,-.4) -- (-.5,-.4) -- cycle (-.06,.12) -- (-.06,1.4) -- (-.75,.12) -- cycle (.06,.12) -- (.06,1.2) -- (.62,.12) -- cycle;
\ifdim\Ux pt=0pt \else \draw[orange,line width=3pt] (0,0) -- (U); \fi
\draw[orange!60,dashed,line width=1.5pt] (-2.4,.7) -- ({-2.4+\Ux},{.7+\Uy});
\node[orange,above=7pt] at (U) {$b$};
```

=== homothetie
## Homothétie

Un projecteur agrandit une image depuis un point fixe. Chaque point s’éloigne du centre dans sa propre direction.

::: Homothétie
L’homothétie de centre $\Omega(\omega)$ et de rapport $k$, réel non nul, associe à $M(z)$ le point $M'(z')$ tel que $z'-\omega=k(z-\omega)$.
:::

Réglez le rapport. Avec un rapport négatif, l’image passe de l’autre côté du centre et se retourne.

Soit $h$ l’homothétie de centre $\Omega(1-2i)$ et de rapport $3$. On écrit $z'-(1-2i)=3\big(z-(1-2i)\big)$.

Donc $z'=3z+$ [[$(-2+4i)$|$(2-4i)$::$-3(1-2i)+(1-2i)=-2(1-2i)$.|$(-3+6i)$]].

```tikz agrandit
%! vue -3.1:4.8 -1.6:2.9
%! description {Un drapeau agrandi depuis un centre}
%! curseur k = 1.5 [-1:2:.5] {Rapport}
%! mission {Deux fois plus grand} : \k==2
%! mission {Même taille, retourné} : \k==-1
\foreach \x/\y in {1/0,1/1.4,2/1.05,1/.7} \draw[orange!60,dashed,line width=1.1pt] (-.4,.3) -- ({-.4+max(\k,1)*(\x+.4)},{.3+max(\k,1)*(\y-.3)}) (-.4,.3) -- ({-.4+min(\k,0)*(\x+.4)},{.3+min(\k,0)*(\y-.3)});
\draw[blue!45,line width=2.6pt,line cap=round] (1,-.4) -- (1,1.4); \fill[blue,opacity=.3] (1,1.4) -- (2,1.05) -- (1,.7) -- cycle;
\ifdim\k pt=0pt \else
\draw[blue,line width=3.4pt,line cap=round] ({-.4+\k*1.4},{.3-\k*.7}) -- ({-.4+\k*1.4},{.3+\k*1.1}); \fill[blue,opacity=.85] ({-.4+\k*1.4},{.3+\k*1.1}) -- ({-.4+\k*2.4},{.3+\k*.75}) -- ({-.4+\k*1.4},{.3+\k*.4}) -- cycle;
\fi
\fill[orange] (-.4,.3) circle (.13); \node[orange,below left=3pt] at (-.4,.3) {$\Omega$};
```

=== rotation
## Rotation

Une grande roue, une aiguille, un patineur : la distance au centre ne change pas, seul l’angle change. On multiplie donc par un nombre de module [[=1]].

::: Rotation
La rotation de centre $\Omega(\omega)$ et d’angle $\theta$ associe à $M(z)$ le point $M'(z')$ tel que $z'-\omega=e^{i\theta}(z-\omega)$.
:::

Soit $r$ la rotation de centre $\Omega(2+i)$ et d’angle $\dfrac\pi2$. Ici $e^{i\frac\pi2}=i$.

- $z'=i(z-2-i)+2+i$.
- On développe : $z'=iz-2i+1+2+i$.
- On regroupe : $z'=iz+$ [[$(3-i)$|$(1+i)$|$(3+i)$]].
- L’image de $B(4-i)$ a pour affixe $i(4-i)+3-i=$ [[$4+3i$|$2+3i$::$i\times(-i)=1$.|$4+i$]].

```tikz roue
%! vue -3.2:3.2 -3.1:3.1
%! description {Une figure tourne autour d’un centre}
%! curseur t = 30 [0:360:15] {Angle (°)} lecture 6
%! mission {Quart de tour} : \t==90
%! mission {Demi-tour} : \t==180
\foreach \r in {1.2,2.7} \draw[blue!16,line width=1.2pt] (0,0) circle (\r);
\draw[blue!30,dashed,line width=1.5pt] (0,0) circle (2);
\foreach \a/\o in {0/.26,\t/.95} { \begin{scope}[rotate=\a,opacity=\o] \fill[blue] (1.2,-.42) rectangle (2.2,.42); \fill[violet] (2.2,-.6) -- (2.75,0) -- (2.2,.6) -- cycle; \fill[white] (1.45,-.17) rectangle (1.8,.17); \end{scope} }
\fill[orange!22] (0,0) -- (.8,0) arc (0:\t:.8) -- cycle; \draw[orange,line width=3pt] (.8,0) arc (0:\t:.8);
\draw[orange!70,line width=1.8pt] (0,0) -- (1.2,0) (0,0) -- (\t:1.2);
\fill[orange] (0,0) circle (.13); \node[orange,below left=4pt] at (0,0) {$\Omega$};
```

=== invariant
## Point invariant

La transformation $f$ associe à $M(z)$ le point $M'(z')$ tel que $z'=iz+2$. Déplacez $M$ et cherchez un point qui ne bouge pas.

Ce point est **invariant**. Son affixe $\omega$ vérifie $\omega=i\omega+2$, donc $\omega(1-i)=2$.

On calcule $\omega=\dfrac2{1-i}=\dfrac{2(1+i)}2=$ [[$1+i$|$2+2i$|$1-i$]].

Comme $|i|=1$ et $\arg(i)=\dfrac\pi2$, $f$ est la rotation de centre $\Omega(1+i)$ et d’angle [[$\dfrac\pi2$|$\pi$|$\dfrac\pi4$]].

```tikz invariant
%! vue -4.4:6.1 -3.5:4.7
%! description {Un point et son image par une transformation}
%! point M = (4,2) dans -2:4 -2:4 pas 1
%! montre M -- (3,0)
%! calcule u = 2-\My
%! calcule v = \Mx
%! affiche {$z=\cplx{\Mx}{\My}$ et $z'=\cplx{\u}{\v}$}
%! mission {Trouvez le point invariant.} : \u==\Mx && \v==\My
\repere[complexe]{-4.2:5.9}{-3.3:4.5}
\draw[violet!70,dashed,line width=1.8pt] (M) -- (\u,\v);
\fill[orange] (\u,\v) circle (.2);
\node[blue,above right=4pt] at (M) {$M$}; \ifnum\u=\Mx \ifnum\v=\My \else \node[orange,above left=4pt] at (\u,\v) {$M'$}; \fi \else \node[orange,above left=4pt] at (\u,\v) {$M'$}; \fi
```

=== reconnaitre
## Reconnaître une transformation

Toute écriture $z'=az+b$ se lit en regardant d’abord $a$.

| Valeur de $a$ | Nature |
| $a=1$ | translation de vecteur d’affixe $b$ |
| $a$ réel, différent de $0$ et de $1$ | homothétie de rapport $a$ |
| $\lvert a\rvert=1$ et $a\neq1$ | rotation d’angle $\arg(a)$ |

Quand $a\neq1$, le centre est le point invariant : $\omega=\dfrac b{1-a}$.

Le nombre $-1$ apparaît dans deux lignes. L’homothétie de rapport $-1$ est aussi la rotation d’angle [[$\pi$|$\dfrac\pi2$|$2\pi$]].

```tikz relier
%! vue -.25:8.95 -.4:4.5
%! description {Quatre écritures à relier à leur transformation}
%! prise A = (1.8,3.9) 3.7x.95 {$z'=3z+1$}
%! prise B = (1.8,2.7) 3.7x.95 {$z'=z+2-i$}
%! prise C = (1.8,1.5) 3.7x.95 {$z'=e^{i\frac\pi5}z$}
%! prise D = (1.8,.3) 3.7x.95 {$z'=-iz+4$}
%! cible K = (7.05,3.5) 3.4x.95 {Translation}
%! cible L = (7.05,2.1) 3.4x.95 {Homothétie}
%! cible N = (7.05,.7) 3.4x.95 {Rotation}
%! verifie {Vérifier} si \A*\B*\C*\D>0
%! mission {Quatre bonnes réponses} : \A==2 && \B==1 && \C==3 && \D==3
%! conseil {Dans $z'=z+2-i$, le coefficient de $z$ vaut $1$.} si \B!=1
%! conseil {$|-i|=1$ : que fait un nombre de module $1$ ?} si \D!=3
%! conseil {Un réel différent de $1$ agrandit ou réduit.} si \A!=2
%! conseil {$e^{i\frac\pi5}$ a pour module $1$.}
```

=== zellige
## Une rosace de zellige

Le maître artisan taille une seule pièce, puis la répète autour d’un centre. Pour dessiner la même rosace, il suffit d’une rotation.

Avec $n$ branches, chaque pièce est l’image de la précédente par la rotation d’angle $\dfrac{2\pi}n$. On multiplie donc par $e^{i\frac{2\pi}n}$.

Pour l’étoile à huit branches, l’angle vaut [[$\dfrac\pi4$|$\dfrac\pi8$::Un tour complet mesure $2\pi$.|$\dfrac\pi2$]]. Après huit rotations, on revient au départ, car $\left(e^{i\frac\pi4}\right)^8=$ [[=1]].

```tikz zellige
%! vue -2.6:2.6 -2.5:2.5
%! description {Une rosace formée d’une même pièce répétée autour d’un centre}
%! curseur n = 5 [4:16:1] {Branches}
%! curseur u = 1 [0:1:.01] {Pose} lecture 5
%! affiche {Angle : $\frac{2\pi}{\num{\n}}$}
%! mission {L’étoile à $8$ branches} : \n==8
%! mission {L’étoile à $16$ branches} : \n==16
\draw[blue!15,line width=1.2pt] (0,0) circle (2.3);
\pgfmathsetmacro{\h}{180/\n}\pgfmathsetmacro{\w}{\u*360/\n}
\foreach \k in {1,...,\n} {
  \pgfmathsetmacro{\a}{90+(\k-1)*\w}\pgfmathsetmacro{\s}{.95*\h}
  \fill[blue] (\a:1.55) -- ({\a+\s}:1.02) -- (\a:.3) -- ({\a-\s}:1.02) -- cycle;
  \fill[violet!65] (\a:.98) -- ({\a+.42*\s}:.8) -- (\a:.5) -- ({\a-.42*\s}:.8) -- cycle;
  \fill[orange] ({\a+\h}:1.14) -- ({\a+\h+.62*\s}:1.62) -- ({\a+\h}:2.22) -- ({\a+\h-.62*\s}:1.62) -- cycle;
}
\fill[orange] (0,0) circle (.17);
```

=== exercices
## À vous de calculer

- La transformation $z'=z-4i$ est une translation de vecteur d’affixe [[$-4i$|$4i$|$-4$]].
- La transformation $z'=-z+4-2i$ a pour point invariant le point d’affixe [[$2-i$|$4-2i$::Résolvez $2\omega=4-2i$.|$-2+i$]].
- La transformation $z'=2z-3+i$ est une homothétie de rapport [[=2]] et de centre d’affixe [[$3-i$|$-3+i$::On calcule $\dfrac b{1-a}$ avec $a=2$.|$1+i$]].
- L’image de $1$ par la rotation de centre $O$ et d’angle $\dfrac{2\pi}3$ a pour affixe [[$-\dfrac12+\dfrac{\sqrt3}2i$|$\dfrac12+\dfrac{\sqrt3}2i$|$-\dfrac{\sqrt3}2+\dfrac12i$]].

=== bilan
## L’essentiel

::: Écritures complexes
Translation de vecteur d’affixe $b$ : $z'=z+b$.
Homothétie de centre $\Omega(\omega)$, de rapport $k$ : $z'-\omega=k(z-\omega)$.
Rotation de centre $\Omega(\omega)$, d’angle $\theta$ : $z'-\omega=e^{i\theta}(z-\omega)$.
Centre de $z'=az+b$, avec $a\neq1$ : $\omega=\dfrac b{1-a}$.
:::
