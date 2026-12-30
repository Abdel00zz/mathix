# Notation exponentielle

```tikz couverture
%! vue -2.5:2.5 -2.3:2.3
%! description {Un point tourne sur un cercle et dessine une onde}
%! etat a=0
%! derive a=60
%! depart
\draw[blue!30,line width=1.4pt] (-1.15,.35) circle (1.05);
\draw[blue!20,line width=1.1pt] (-2.4,.35) -- (2.4,.35);
\coordinate (M) at ($(-1.15,.35)+(\a:1.05)$);
\draw[orange,line width=3pt] (-.1,.35) arc (0:{mod(\a,360)}:1.05);
\draw[blue,line width=2.6pt,line cap=round] (-1.15,.35) -- (M);
\draw[violet,line width=3pt,line cap=round] plot[domain=0:360,samples=70,variable=\k] ({.05+\k/155},{.35+1.05*sin(\a-\k)});
\draw[violet!55,dashed,line width=1.3pt] (M) -- (.05,{.35+1.05*sin(\a)});
\fill[blue] (M) circle (.15); \fill[violet] (.05,{.35+1.05*sin(\a)}) circle (.11);
```

=== notation
## Une notation qui additionne

Une note de musique, une onde radio, un courant alternatif : chacun se décrit par un point qui tourne. Il fallait une écriture courte pour ce point.

Quand on multiplie deux nombres de module $1$, leurs angles s’ajoutent. Les exposants d’une puissance s’ajoutent de la même façon.

::: Définition
Pour tout réel $\theta$, on pose $e^{i\theta}=\cos\theta+i\sin\theta$.
Ce nombre a pour module $1$ et pour argument $\theta$.
:::

Faites tourner le point et relevez les valeurs remarquables. On lit $e^{i\frac\pi2}=$ [[$i$|$-i$|$-1$]] et $e^{i\pi}=$ [[=-1]].

```tikz cercle
%! vue -1.5:1.5 -1.4:1.45
%! description {Un point tourne sur le cercle de rayon 1}
%! curseur t = 30 [0:360:15] {$\theta$ (°)} lecture 7
%! calcule c = cos(\t)
%! calcule s = sin(\t)
%! affiche {$\theta=\enpi{\t}$ \\ $e^{i\theta}\cplx[vaut]{\c}{\s}$}
%! mission {$e^{i\theta}=i$} : \t==90
%! mission {$e^{i\theta}=-1$} : \t==180
%! mission {$e^{i\theta}=-i$} : \t==270
\draw[black!30,line width=1.1pt] (-1.35,0) -- (1.35,0) (0,-1.25) -- (0,1.3);
\draw[blue!30,line width=1.5pt] (0,0) circle (1);
\draw[orange,line width=4pt,line cap=round] (1,0) arc (0:{min(\t,359.9)}:1);
\draw[blue!50,dashed,line width=1.2pt] (\c,0) -- (\t:1) -- (0,\s);
\draw[blue,line width=3pt,line cap=round] (0,0) -- (\t:1); \fill[blue] (\t:1) circle (.06) (0,0) circle (.035);
\node[blue] at (\t:1.24) {$e^{i\theta}$};
```

=== regles
## Règles de calcul

Tout complexe non nul $z=[r\,;\theta]$ s’écrit donc $z=re^{i\theta}$. C’est sa **forme exponentielle**.

On calcule ensuite comme avec des puissances ordinaires.

| Opération | Règle |
| Produit | $e^{i\theta}\times e^{i\theta'}=e^{i(\theta+\theta')}$ |
| Quotient | $\dfrac{e^{i\theta}}{e^{i\theta'}}=e^{i(\theta-\theta')}$ |
| Puissance | $\left(e^{i\theta}\right)^n=e^{in\theta}$ |
| Conjugué | $\overline{e^{i\theta}}=e^{-i\theta}=\dfrac1{e^{i\theta}}$ |

- $3e^{i\frac\pi5}\times2e^{i\frac{2\pi}5}=$ [[$6e^{i\frac{3\pi}5}$|$5e^{i\frac{3\pi}5}$::Les modules se multiplient.|$6e^{i\frac{2\pi}{25}}$::Les arguments s’ajoutent.]].
- $\dfrac{4e^{i\frac\pi2}}{2e^{i\frac\pi6}}=$ [[$2e^{i\frac\pi3}$|$2e^{3i}$|$2e^{i\frac{2\pi}3}$]].

=== puissance
## Une puissance en deux lignes

Calculons $A=\left(\dfrac{\sqrt3+i}{1+i}\right)^{12}$.

- On écrit $\sqrt3+i=2e^{i\frac\pi6}$ et $1+i=\sqrt2e^{i\frac\pi4}$. Le quotient vaut $\sqrt2e^{i\left(\frac\pi6-\frac\pi4\right)}=$ [[$\sqrt2e^{-i\frac\pi{12}}$|$\sqrt2e^{i\frac{5\pi}{12}}$::Il faut soustraire les arguments.|$2e^{-i\frac\pi{12}}$]].
- On élève à la puissance $12$ : $A=\left(\sqrt2\right)^{12}e^{-i\pi}=$ [[=-64]].

=== moivre
## Formule de Moivre

Un manège tourne du même angle $\theta$ à chaque seconde. Après $n$ secondes, il a tourné de $n\theta$.

::: Formule de Moivre
Pour tout réel $\theta$ et tout entier $n$ : $(\cos\theta+i\sin\theta)^n=\cos(n\theta)+i\sin(n\theta)$.
:::

Avec les curseurs, revenez exactement au point de départ après $5$ sauts. L’angle d’un saut est alors $\dfrac{2\pi}5$.

Pour revenir au départ après $12$ sauts en un seul tour, l’angle d’un saut est [[$\dfrac\pi6$|$\dfrac\pi{12}$::Un tour complet mesure $2\pi$.|$\dfrac{12}\pi$]].

```tikz moivre
%! vue -1.5:1.5 -1.35:1.4
%! description {Un point avance du même angle à chaque saut}
%! curseur n = 3 [1:12:1] {Sauts}
%! curseur t = 39 [9:90:3] {Angle (°)}
%! affiche {Angle total : $\num{\n}\times\num{\t}^\circ=\num{\n*\t}^\circ$}
%! mission {Retour au départ en $5$ sauts} : \n==5 && \t==72
%! mission {Retour au départ en $8$ sauts} : \n==8 && mod(\n*\t,360)==0
\draw[blue!28,line width=1.5pt] (0,0) circle (1);
\foreach \k in {1,...,\n} {
  \pgfmathsetmacro{\p}{(\k-1)*\t}
  \ifodd\k \fill[blue,opacity=.16] (0,0) -- (\p:1) arc (\p:{\p+\t}:1) -- cycle; \else \fill[orange,opacity=.16] (0,0) -- (\p:1) arc (\p:{\p+\t}:1) -- cycle; \fi
  \draw[violet,line width=2.2pt,line cap=round] (\p:1) -- ({\p+\t}:1); \fill[violet] ({\p+\t}:1) circle (.035);
}
\draw[blue,line width=3pt,line cap=round] (0,0) -- ({\n*\t}:1); \fill[blue] ({\n*\t}:1) circle (.06) (0,0) circle (.035);
\draw[orange,line width=2.4pt] (1,0) circle (.09); \node[right=7pt] at (1,0) {$1$};
```

=== triple
## Exprimer $\sin3\theta$

La formule de Moivre transforme un angle multiple en puissances. Développons $(\cos\theta+i\sin\theta)^3$, en notant $c=\cos\theta$ et $s=\sin\theta$ :

$(c+is)^3=c^3+3ic^2s-3cs^2-is^3$.

Le terme $-3cs^2$ vient de $i^2=-1$, et le terme $-is^3$ vient de $i^3=$ [[$-i$|$i$|$-1$]].

On compare les parties imaginaires : $\sin3\theta=$ [[$3c^2s-s^3$|$c^3-3cs^2$::C’est la partie réelle, donc $\cos3\theta$.|$3c^2s+s^3$]].

Avec $c^2=1-s^2$, on obtient $\sin3\theta=3\sin\theta-4\sin^3\theta$.

=== euler
## Formules d’Euler

Voici $e^{i\theta}$ et son conjugué $e^{-i\theta}$. Leur somme tombe sur l’axe des réels, et leur milieu aussi.

Ce milieu a pour affixe [[$\cos\theta$|$\sin\theta$|$2\cos\theta$::C’est la somme, pas le milieu.]].

::: Formules d’Euler
$\cos\theta=\dfrac{e^{i\theta}+e^{-i\theta}}2$ et $\sin\theta=\dfrac{e^{i\theta}-e^{-i\theta}}{2i}$.
:::

N’oubliez pas le $i$ au dénominateur du sinus. En effet, $e^{i\theta}-e^{-i\theta}=2i\sin\theta$ est un imaginaire pur.

```tikz euler
%! vue -1.35:2.25 -1.35:1.4
%! description {Le milieu de deux points symétriques}
%! curseur t = 50 [0:180:5] {$\theta$ (°)} lecture 5
%! calcule c = cos(\t)
%! calcule d = 2*\c
%! affiche {$e^{i\theta}+e^{-i\theta}\vaut{\d}$}
%! mission {Milieu en $\frac12$} : \t==60
%! mission {Milieu en $O$} : \t==90
\draw[black!30,line width=1.1pt] (-1.25,0) -- (2.2,0) (0,-1.25) -- (0,1.3);
\draw[blue!28,line width=1.5pt] (0,0) circle (1);
\fill[violet!10] (0,0) -- (\t:1) -- ({2*\c},0) -- (-\t:1) -- cycle;
\draw[violet!60,dashed,line width=1.4pt] (\t:1) -- ({2*\c},0) -- (-\t:1); \draw[black!40,line width=1.6pt] (\t:1) -- (-\t:1);
\draw[blue,line width=2.8pt] (0,0) -- (\t:1); \draw[orange,line width=2.8pt] (0,0) -- (-\t:1);
\draw[violet,line width=4pt,line cap=round] (0,0) -- (\c,0);
\fill[blue] (\t:1) circle (.06); \fill[orange] (-\t:1) circle (.06); \fill[violet] (\c,0) circle (.065); \draw[violet,line width=1.6pt] ({2*\c},0) circle (.055);
\node[blue] at (\t:1.23) {$e^{i\theta}$}; \node[orange] at (-\t:1.25) {$e^{-i\theta}$};
```

=== vagues
## Linéariser $\cos^2x$

La courbe bleue est celle de $x\mapsto\cos^2x$. C’est une vague, mais elle oscille deux fois plus vite que $\cos x$.

Transformez la vague orange $a\cos2x+b$ pour la poser exactement sur la bleue.

On a trouvé $a=b=$ [[=0.5]]. Donc $\cos^2x=\dfrac12\cos2x+\dfrac12$. Il n’y a plus de carré : on a **linéarisé**.

Les formules d’Euler expliquent ce résultat :

- $\cos^2x=\left(\dfrac{e^{ix}+e^{-ix}}2\right)^2=\dfrac{e^{2ix}+2+e^{-2ix}}4$.
- On regroupe $e^{2ix}+e^{-2ix}=$ [[$2\cos2x$|$\cos2x$|$2i\sin2x$]].
- Donc $\cos^2x=\dfrac{2\cos2x+2}4=\dfrac{1+\cos2x}2$.

```tikz vagues
%! vue -.35:6.75 -1.35:1.65 cadre 3:2
%! description {Une vague à poser sur la courbe du carré du cosinus}
%! curseur a = 1 [0:1:.25] {$a$}
%! curseur b = 0 [-.5:1:.25] {$b$}
%! mission {Superposez les deux courbes.} : \a==.5 && \b==.5
\draw[black!35,line width=1.1pt,->] (-.3,0) -- (6.7,0); \draw[black!35,line width=1.1pt,->] (0,-1.25) -- (0,1.55);
\foreach \k/\l in {1/{\frac\pi2},2/\pi,3/{\frac{3\pi}2},4/{2\pi}} { \draw[black!45,line width=1pt] ({\k*pi/2},.04) -- ({\k*pi/2},-.04); \node[below=3pt] at ({\k*pi/2},-.04) {$\l$}; }
\draw[blue!12,line width=1pt] (0,1) -- (6.6,1); \node[left=3pt] at (0,1) {$1$};
\draw[blue,line width=6pt,opacity=.38,line cap=round] plot[domain=0:6.4,samples=140,variable=\x] (\x,{cos(\x r)^2});
\draw[orange,line width=2.8pt,line cap=round] plot[domain=0:6.4,samples=140,variable=\x] (\x,{\a*cos(2*\x r)+\b});
```

=== cube
## Linéariser une puissance plus grande

La méthode reste la même pour $\cos^3x$. On développe le cube, puis on regroupe les termes conjugués.

- $\cos^3x=\dfrac{e^{3ix}+3e^{ix}+3e^{-ix}+e^{-3ix}}8$.
- On sait que $e^{3ix}+e^{-3ix}=2\cos3x$.
- De même, $3e^{ix}+3e^{-ix}=$ [[$6\cos x$|$3\cos x$|$6\cos3x$]].
- Donc $\cos^3x=\dfrac{2\cos3x+6\cos x}8$.
- On obtient $\cos^3x=\dfrac14\cos3x+$ [[$\dfrac34\cos x$|$\dfrac14\cos x$|$\dfrac68\cos3x$]].

On vérifie avec $x=0$ : à gauche $1$, à droite $\dfrac14+\dfrac34=1$.

::: Cela permet de
Calculer une primitive. Une primitive de $\cos^3x$ n’est pas immédiate.
Une primitive de $\dfrac14(\cos3x+3\cos x)$ se lit terme à terme : $\dfrac1{12}\sin3x+\dfrac34\sin x$.
:::

=== moitie
## Factoriser par l’angle moitié

Comment écrire $1+e^{i\theta}$ sous forme exponentielle ? Deux côtés de longueur $1$ forment un losange. La somme est sa diagonale.

La diagonale d’un losange partage l’angle en deux. L’argument de $1+e^{i\theta}$ est donc [[$\dfrac\theta2$|$\theta$|$2\theta$]], pour $0<\theta<\pi$.

Le calcul donne aussi le module :

$1+e^{i\theta}=e^{i\frac\theta2}\left(e^{-i\frac\theta2}+e^{i\frac\theta2}\right)=2\cos\dfrac\theta2\;e^{i\frac\theta2}$.

```tikz losange
%! vue -1.35:2.35 -.4:1.4
%! description {Un losange de côté 1 et sa diagonale}
%! curseur t = 60 [10:170:10] {$\theta$ (°)}
%! calcule m = 2*cos(\t/2)
%! affiche {$|1+e^{i\theta}|\vaut{\m}$ \\ argument : $\enpi[petit]{\t/2}$}
%! mission {Argument égal à $\frac\pi4$} : \t==90
%! mission {Module égal à $1$} : \t==120
\draw[black!30,line width=1.1pt] (-1.25,0) -- (2.25,0);
\draw[blue!25,line width=1.4pt] (1,0) arc (0:180:1);
\coordinate (O) at (0,0); \coordinate (U) at (1,0); \coordinate (V) at (\t:1); \coordinate (S) at ($(U)+(V)$);
\fill[violet!11] (O) -- (U) -- (S) -- (V) -- cycle;
\draw[orange!60,dashed,line width=1.5pt] (V) -- (S); \draw[blue!55,dashed,line width=1.5pt] (U) -- (S);
\draw[orange,line width=3pt,line cap=round] (O) -- (U); \draw[blue,line width=3pt,line cap=round] (O) -- (V);
\draw[violet,line width=3.6pt,line cap=round] (O) -- (S);
\draw[violet,line width=1.6pt] (0:.34) arc (0:{\t/2}:.34); \draw[blue,line width=1.6pt] ({\t/2}:.4) arc ({\t/2}:\t:.4);
\fill[violet] (S) circle (.06); \fill[blue] (V) circle (.05); \fill[orange] (U) circle (.05);
\node[below=5pt] at (U) {$1$}; \node[blue] at (\t:1.2) {$e^{i\theta}$};
```

=== exercices
## À vous de calculer

- La forme exponentielle de $-2i$ est [[$2e^{-i\frac\pi2}$|$-2e^{i\frac\pi2}$::Un module est positif.|$2e^{i\pi}$]].
- $e^{i\frac\pi3}+e^{-i\frac\pi3}=$ [[=1]].
- $\left(e^{i\frac\pi4}\right)^8=$ [[=1]].
- $\sin^2x=$ [[$\dfrac{1-\cos2x}2$|$\dfrac{1+\cos2x}2$::C’est $\cos^2x$.|$\dfrac{1-\sin2x}2$]].

=== bilan
## L’essentiel

::: Notation exponentielle
$e^{i\theta}=\cos\theta+i\sin\theta$ et $z=re^{i\theta}$.
Moivre : $\left(e^{i\theta}\right)^n=e^{in\theta}$.
Euler : $\cos\theta=\dfrac{e^{i\theta}+e^{-i\theta}}2$ et $\sin\theta=\dfrac{e^{i\theta}-e^{-i\theta}}{2i}$.
Linéariser : remplacer par Euler, développer, regrouper les termes conjugués.
:::
