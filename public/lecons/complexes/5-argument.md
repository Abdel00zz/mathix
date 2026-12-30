# Argument et forme trigonométrique

```tikz couverture
%! vue -2.5:2.5 -2.3:2.3
%! description {Un radar balaie l’horizon}
%! etat a=0
%! derive a=70
%! depart
\foreach \r in {.7,1.4,2.1} \draw[blue!25,line width=1.1pt] (0,0) circle (\r);
\foreach \k in {0,30,...,330} \draw[blue!14,line width=1pt] (0,0) -- (\k:2.1);
\foreach \k in {0,6,...,66} \fill[blue,opacity={.3-.0044*\k}] (0,0) -- ({\a-\k}:2.1) arc ({\a-\k}:{\a-\k-6.4}:2.1) -- cycle;
\draw[blue,line width=2.8pt,line cap=round] (0,0) -- (\a:2.1);
\foreach \t/\r/\c in {60/1.5/orange,200/1.1/violet,310/1.8/orange} { \pgfmathsetmacro{\d}{mod(\a-\t+720,360)} \fill[\c,opacity={max(.12,1-\d/200)}] (\t:\r) circle ({.1+.09*max(0,1-\d/90)}); }
\fill[blue] (0,0) circle (.09);
```

=== radar
## Une distance et une direction

Un radar ne donne pas de coordonnées. Il annonce une **distance** et une **direction**, et cela suffit pour trouver un avion.

Réglez les deux curseurs pour viser l’avion orange, puis l’avion violet.

La distance $OM$ est le module, déjà connu. La direction est un angle, mesuré depuis l’axe des réels.

::: Définition
Soit $M$ l’image d’un complexe $z$ non nul. Un **argument** de $z$ est une mesure, en radians, de l’angle orienté $(\vec{e_1}\,;\overrightarrow{OM})$.
On le note $\arg(z)$. Il est défini à $2\pi$ près.
:::

Un tour de plus ne change pas la direction. Les nombres $\dfrac\pi3$ et $\dfrac\pi3+2\pi$ désignent donc [[le même angle|deux angles opposés|deux directions différentes]].

```tikz radar
%! vue -4.7:4.7 -4.6:4.6
%! description {Un écran de radar avec deux avions}
%! curseur r = 2 [.5:4.5:.5] {Distance}
%! curseur t = 30 [-180:180:15] {Angle}
%! affiche {$OM=\num{\r}$ et $\theta=\enpi{\t}$}
%! mission {Avion orange} : \r==3 && \t==120
%! mission {Avion violet} : \r==4 && \t==-45
\foreach \q in {1,2,3,4} \draw[blue!24,line width=1.1pt] (0,0) circle (\q);
\foreach \k in {0,30,...,330} \draw[blue!14,line width=1pt] (0,0) -- (\k:4.4);
\draw[black!45,line width=1.2pt,->] (-4.5,0) -- (4.6,0);
\foreach \k/\d/\c in {120/3/orange,-45/4/violet} \fill[\c,shift={(\k:\d)},rotate=30] (.42,0) -- (.05,.09) -- (-.08,.38) -- (-.2,.38) -- (-.12,.08) -- (-.32,.07) -- (-.4,.2) -- (-.47,.2) -- (-.42,0) -- (-.47,-.2) -- (-.4,-.2) -- (-.32,-.07) -- (-.12,-.08) -- (-.2,-.38) -- (-.08,-.38) -- (.05,-.09) -- cycle;
\fill[blue,opacity=.12] (0,0) -- (0:1.1) arc (0:\t:1.1) -- cycle; \draw[orange,line width=2.6pt] (0:1.1) arc (0:\t:1.1);
\draw[blue,line width=3.2pt,line cap=round] (0,0) -- (\t:\r); \draw[blue,line width=2pt] (\t:\r) circle (.55);
\fill[blue] (0,0) circle (.1) (\t:\r) circle (.09);
```

=== usuels
## Angles usuels

Sur le cercle de rayon $1$, un point d’angle $\theta$ a pour coordonnées $\cos\theta$ et $\sin\theta$. Déplacez-le et repérez les valeurs du tableau.

| $\theta$ | $0$ | $\dfrac\pi6$ | $\dfrac\pi4$ | $\dfrac\pi3$ | $\dfrac\pi2$ |
| $\cos\theta$ | $1$ | $\dfrac{\sqrt3}2$ | [[$\dfrac{\sqrt2}2$|$\dfrac12$|$\dfrac{\sqrt3}2$]] | $\dfrac12$ | [[=0]] |
| $\sin\theta$ | $0$ | [[$\dfrac12$|$\dfrac{\sqrt3}2$|$\dfrac{\sqrt2}2$]] | $\dfrac{\sqrt2}2$ | [[$\dfrac{\sqrt3}2$|$\dfrac12$|$\dfrac{\sqrt2}2$]] | [[=1]] |

Les autres angles s’en déduisent par symétrie. Par exemple, $\dfrac{3\pi}4$ est le symétrique de $\dfrac\pi4$ par rapport à l’axe vertical.

Donc $\cos\dfrac{3\pi}4=$ [[$-\dfrac{\sqrt2}2$|$\dfrac{\sqrt2}2$::Le point est à gauche de l’axe vertical.|$-\dfrac12$]].

```tikz usuels
%! vue -1.45:1.45 -1.35:1.35
%! description {Un point tourne sur le cercle de rayon 1}
%! point M = (.866,.5) sur cercle (0,0) 1 angles 24
%! montre M -- (.5,.866)
%! calcule a = round(atan2(\My,\Mx))
%! affiche {$\theta=\enpi{\a}$ \\ $\cos\theta\vaut{\Mx}$ et $\sin\theta\vaut{\My}$}
%! mission {$\cos\theta=\frac12$} : abs(\Mx-.5)<.01
%! mission {$\sin\theta=-\frac{\sqrt2}2$} : abs(\My+.7071)<.01
\draw[black!30,line width=1.1pt] (-1.3,0) -- (1.3,0) (0,-1.25) -- (0,1.25);
\draw[blue!35,line width=1.6pt] (0,0) circle (1);
\foreach \k in {0,30,45,60,90,120,135,150,180,210,225,240,270,300,315,330} \fill[blue!50] (\k:1) circle (.022);
\fill[blue!10] (0,0) -- (0:.3) arc (0:\a:.3) -- cycle; \draw[blue,line width=1.8pt] (0:.3) arc (0:\a:.3);
\draw[blue!50,dashed,line width=1.2pt] (\Mx,0) -- (M) -- (0,\My);
\draw[orange,line width=4.5pt,line cap=round] (0,0) -- (\Mx,0); \draw[violet,line width=4.5pt,line cap=round] (0,0) -- (0,\My);
\draw[blue,line width=2.2pt] (0,0) -- (M);
```

=== forme
## Forme trigonométrique

Un point est repéré par $r=|z|$ et $\theta=\arg(z)$. Ses coordonnées sont alors $r\cos\theta$ et $r\sin\theta$.

::: Forme trigonométrique
Tout complexe $z$ non nul s’écrit $z=r(\cos\theta+i\sin\theta)$, avec $r=|z|$ et $\theta=\arg(z)$.
On note aussi $z=[r\,;\theta]$.
:::

Déplacez $M$ et lisez les deux nombres $|z|$ et $\arg(z)$.

Le nombre $0$ n’a pas d’argument, car il n’indique aucune direction. Pour $z=-3$, le module vaut [[=3]] et un argument est [[$\pi$|$0$::C’est l’argument des réels positifs.|$-\dfrac\pi2$]].

```tikz lire
%! vue -4.6:4.6 -3.7:3.8
%! description {Un point, son module et son argument}
%! point M = (3,1) dans -4:4 -3:3 pas 1
%! montre M -- (1,3)
%! calcule n = \Mx*\Mx+\My*\My
%! calcule a = \n>0 ? atan2(\My,\Mx) : 0
%! calcule r = sqrt(\n)
%! affiche {$z=\cplx{\Mx}{\My}$ \\ $|z|=\sqrt{\num{\n}}$ et $\arg(z)\enpi[vaut]{\a}$} si \n>0
%! affiche {$z=0$ n’a pas d’argument.} si \n==0
%! mission {$\arg(z)=\frac{3\pi}4$} : \n>0 && abs(\a-135)<.1
%! mission {$|z|=2$ et $\arg(z)=-\frac\pi2$} : \Mx==0 && \My==-2
\repere[complexe]{-4.4:4.4}{-3.5:3.6}
\draw[blue!28,line width=1.4pt] (0,0) circle (\r);
\fill[orange!18] (0,0) -- (0:.9) arc (0:\a:.9) -- cycle; \draw[orange,line width=3pt] (0:.9) arc (0:\a:.9);
\draw[blue,line width=3pt,line cap=round] (0,0) -- (M);
```

=== methode
## Passer à la forme trigonométrique

Écrivons $z=-\sqrt3+i$ sous forme trigonométrique.

- On calcule le module : $|z|=\sqrt{3+1}=$ [[=2]].
- On factorise par le module : $z=2\left(-\dfrac{\sqrt3}2+\dfrac12i\right)$.
- On lit $\cos\theta=-\dfrac{\sqrt3}2$ et $\sin\theta=\dfrac12$. Donc $\theta=$ [[$\dfrac{5\pi}6$|$\dfrac\pi6$::Le cosinus est négatif : le point est à gauche.|$\dfrac{2\pi}3$|$-\dfrac\pi6$]].

On obtient $z=\left[2\,;\dfrac{5\pi}6\right]$.

::: Attention au signe
Un module est toujours positif. L’écriture $-2\left(\cos\dfrac\pi5+i\sin\dfrac\pi5\right)$ n’est pas une forme trigonométrique.
Le signe $-$ ajoute un demi-tour : ce nombre est $\left[2\,;\dfrac\pi5+\pi\right]=\left[2\,;\dfrac{6\pi}5\right]$.
:::

=== produit
## Multiplier, c’est tourner et agrandir

Voici l’idée la plus utile du chapitre. On multiplie tous les points de la fusée claire par un même nombre $w$.

Déplacez $w$ et observez la fusée bleue. Son angle est celui de $w$, et sa taille est multipliée par $|w|$.

Pour faire tourner une image d’un quart de tour sans la déformer, on multiplie donc par [[$i$|$-1$::C’est un demi-tour.|$2$::L’image serait deux fois plus grande.]].

::: Propriété
Pour $z$ et $z'$ non nuls : $|zz'|=|z|\times|z'|$ et $\arg(zz')\equiv\arg(z)+\arg(z')\ [2\pi]$.
:::

```tikz fusee
%! vue -3.7:3.7 -3.3:3.5
%! description {Une fusée et son image quand on la multiplie par w}
%! point W = (1,1) dans -2:2 -2:2 pas .5 couleur orange
%! montre W -- (0,1.5)
%! calcule r = sqrt(\Wx*\Wx+\Wy*\Wy)
%! calcule a = \r>0 ? atan2(\Wy,\Wx) : 0
%! affiche {$w=\cplx{\Wx}{\Wy}$ \\ $|w|\vaut{\r}$ et $\arg(w)\enpi[vaut]{\a}$} si \r>0
%! affiche {$w=0$ : tout se réduit au point $O$.} si \r==0
%! mission {Quart de tour} : \Wx==0 && \Wy==1
%! mission {Demi-tour} : \Wx==-1 && \Wy==0
%! mission {Deux fois plus grande} : \Wx==2 && \Wy==0
\repere[complexe,sans valeurs]{-3.5:3.5}{-3.1:3.3}
\draw[blue!25,line width=1.1pt] (0,0) circle (1);
\filldraw[fill=blue!10,draw=blue!40,line width=1.3pt] (.62,.17) -- (1.3,.19) .. controls (1.6,.17) .. (1.85,0) .. controls (1.6,-.17) .. (1.3,-.19) -- (.62,-.17) -- (.3,-.46) -- (.48,0) -- (.3,.46) -- cycle;
\filldraw[fill=blue,fill opacity=.72,draw=blue,line width=1.6pt,cm={\Wx,\Wy,-\Wy,\Wx,(0,0)}] (.62,.17) -- (1.3,.19) .. controls (1.6,.17) .. (1.85,0) .. controls (1.6,-.17) .. (1.3,-.19) -- (.62,-.17) -- (.3,-.46) -- (.48,0) -- (.3,.46) -- cycle;
\ifdim\r pt>0pt \draw[orange,line width=2.4pt] (0:.55) arc (0:\a:.55); \fi
\draw[orange,line width=2.6pt] (0,0) -- (W); \node[orange,above left=6pt] at (W) {$w$};
\fill[black] (1,0) circle (.06) node[below=4pt] {$1$};
```

=== preuve
## Pourquoi les angles s’ajoutent

Prenons $z=[r\,;\theta]$ et $z'=[r'\,;\theta']$, puis développons le produit.

- Partie réelle : $rr'(\cos\theta\cos\theta'-\sin\theta\sin\theta')$.
- Partie imaginaire : $rr'(\sin\theta\cos\theta'+\cos\theta\sin\theta')$.

On reconnaît les formules d’addition. La première parenthèse vaut $\cos(\theta+\theta')$ et la seconde vaut [[$\sin(\theta+\theta')$|$\sin(\theta-\theta')$|$\cos(\theta-\theta')$]].

Donc $zz'=[rr'\,;\theta+\theta']$. Les autres règles en découlent.

| Opération | Module | Argument |
| $zz'$ | $rr'$ | $\theta+\theta'$ |
| $\dfrac z{z'}$ | $\dfrac r{r'}$ | [[$\theta-\theta'$|$\dfrac\theta{\theta'}$|$\theta+\theta'$]] |
| $\dfrac1z$ | $\dfrac1r$ | $-\theta$ |
| $z^n$ | $r^n$ | [[$n\theta$|$\theta^n$|$\theta+n$]] |

=== spirale
## Puissances et spirales

Chaque multiplication par $w$ ajoute le même angle et multiplie la distance par le même nombre. Les puissances de $w$ dessinent donc une spirale, comme une coquille d’escargot.

- Si $|w|<1$, les points se rapprochent de $O$.
- Si $|w|>1$, ils s’éloignent.
- Si $|w|=1$, ils restent sur [[un cercle|une droite|une spirale]].

Cherchez un $w$ de module $1$, en dehors des axes. Pensez au triangle de côtés $3$, $4$ et $5$.

```tikz spirale
%! vue -1.75:1.75 -1.55:1.6
%! description {Les puissances successives d’un nombre complexe}
%! point W = (.8,.5) dans -1.1:1.1 -1.1:1.1 pas .1 couleur orange
%! curseur n = 16 [1:40:1] {Puissances} lecture 5
%! montre W -- (.8,.3)
%! calcule r = sqrt(\Wx*\Wx+\Wy*\Wy)
%! calcule a = \r>0 ? atan2(\Wy,\Wx) : 0
%! affiche {$w=\cplx{\Wx}{\Wy}$ et $|w|\vaut[precision=3]{\r}$}
%! mission {Une spirale vers $O$} : \r<.95 && \r>.5 && abs(\Wy)>.05 && \n>=12
%! mission {Des points sur un cercle} : abs(\r-1)<.001 && \Wx*\Wy!=0
\draw[black!28,line width=1.1pt] (-1.65,0) -- (1.65,0) (0,-1.45) -- (0,1.5);
\draw[blue!28,line width=1.3pt] (0,0) circle (1);
\foreach \k in {1,...,\n} {
  \pgfmathsetmacro{\p}{\r^(\k-1)}\pgfmathsetmacro{\q}{\r^\k}
  \ifdim\q pt<1.75pt \draw[blue,opacity=.45,line width=1.4pt] ({(\k-1)*\a}:\p) -- ({\k*\a}:\q); \fill[blue] ({\k*\a}:\q) circle ({.022+.022*\q}); \fi
}
\fill[violet] (1,0) circle (.04) node[below right=2pt] {$1$};
\draw[orange,line width=2.2pt] (0,0) -- (W);
```

=== grande
## Calculer une grande puissance

Développer $(1+i)^{10}$ serait long. La forme trigonométrique donne la réponse en trois lignes.

- $1+i=\left[\sqrt2\,;\dfrac\pi4\right]$.
- $(1+i)^{10}=\left[\left(\sqrt2\right)^{10}\,;\dfrac{10\pi}4\right]=\left[32\,;\dfrac{5\pi}2\right]$.
- $\dfrac{5\pi}2=2\pi+\dfrac\pi2$, donc $(1+i)^{10}=$ [[$32i$|$32$|$-32i$::L’argument $\dfrac\pi2$ est celui de $i$.]].

=== symetries
## Symétries et arguments

Quatre points d’un même cercle ont des arguments liés. Touchez chaque nombre, puis déplacez $M$.

- Le ((orange conjugué|symetrie.vu=1)) $\bar z$ a pour argument [[$-\theta$|$\pi-\theta$|$\theta+\pi$]].
- L’((violet opposé|symetrie.vu=2)) $-z$ a pour argument [[$\theta+\pi$|$-\theta$|$\pi-\theta$]].

Un réel non nul a pour argument $0$ ou $\pi$. Un imaginaire pur non nul a pour argument $\dfrac\pi2$ ou $-\dfrac\pi2$.

```tikz symetrie
%! vue -2.75:2.75 -2.5:2.5
%! description {Un point du cercle, son conjugué et son opposé}
%! point M = (1.732,1) sur cercle (0,0) 2 angles 72
%! montre M -- (1,1.732)
%! calcule a = atan2(\My,\Mx)
\def\vu{0}
\draw[black!30,line width=1.1pt] (-2.5,0) -- (2.5,0) (0,-2.35) -- (0,2.35);
\draw[blue!30,line width=1.5pt] (0,0) circle (2);
\fill[blue!12] (0,0) -- (0:.75) arc (0:\a:.75) -- cycle; \draw[blue,line width=2.2pt] (0:.75) arc (0:\a:.75);
\ifnum\vu=1 \draw[orange,line width=2.6pt] (0:.95) arc (0:-\a:.95); \draw[orange!60,dashed,line width=1.3pt] (M) -- (\Mx,-\My); \fi
\ifnum\vu=2 \draw[violet,line width=2.6pt] (0:1.15) arc (0:{\a+180}:1.15); \draw[violet!60,dashed,line width=1.3pt] (M) -- (-\Mx,-\My); \fi
\draw[orange,line width=2.2pt,opacity={\vu==2 ? .25 : 1}] (0,0) -- (\Mx,-\My); \draw[violet,line width=2.2pt,opacity={\vu==1 ? .25 : 1}] (0,0) -- (-\Mx,-\My);
\draw[blue,line width=2.8pt] (0,0) -- (M);
\fill[orange] (\Mx,-\My) circle (.11); \fill[violet] (-\Mx,-\My) circle (.11);
\node[blue] at (\a:2.42) {$z$}; \node[orange] at (-\a:2.42) {$\bar z$}; \node[violet] at ({\a+180}:2.42) {$-z$};
```

=== exactes
## Trouver des valeurs exactes

On peut écrire un même nombre de deux façons, puis comparer. Prenons $Z=\dfrac{1+i\sqrt3}{1+i}$.

**Forme trigonométrique.** $1+i\sqrt3=\left[2\,;\dfrac\pi3\right]$ et $1+i=\left[\sqrt2\,;\dfrac\pi4\right]$. Donc $Z=\left[\sqrt2\,;\right.$ [[$\dfrac\pi{12}$|$\dfrac{7\pi}{12}$::Pour un quotient, on soustrait les arguments.|$\dfrac\pi7$]] $\left.\right]$.

**Forme algébrique.** $Z=\dfrac{(1+i\sqrt3)(1-i)}2=\dfrac{\sqrt3+1}2+i\,\dfrac{\sqrt3-1}2$.

On compare les parties réelles : $\sqrt2\cos\dfrac\pi{12}=\dfrac{\sqrt3+1}2$. Donc $\cos\dfrac\pi{12}=$ [[$\dfrac{\sqrt6+\sqrt2}4$|$\dfrac{\sqrt6-\sqrt2}4$::C’est la valeur du sinus.|$\dfrac{\sqrt3+1}4$]].

=== exercices
## À vous de calculer

- Un argument de $1-i$ est [[$-\dfrac\pi4$|$\dfrac\pi4$|$\dfrac{3\pi}4$]].
- $\left[3\,;\dfrac\pi2\right]=$ [[$3i$|$3$|$-3i$]].
- $\left[2\,;\dfrac\pi3\right]\times\left[5\,;\dfrac\pi6\right]=$ [[$10i$|$10$|$7i$::Les modules se multiplient.]].
- $\left(\dfrac{1+i\sqrt3}2\right)^6=$ [[=1]].

=== bilan
## L’essentiel

::: Forme trigonométrique
$z=[r\,;\theta]=r(\cos\theta+i\sin\theta)$, avec $r=|z|>0$ et $\theta=\arg(z)$.
Produit : les modules se multiplient, les arguments s’ajoutent.
Quotient : les modules se divisent, les arguments se soustraient.
Multiplier par $i$ : un quart de tour dans le sens direct.
:::
