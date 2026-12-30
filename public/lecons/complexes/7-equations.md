# Équations du second degré

```tikz couverture
%! vue -2.5:2.5 -2.3:2.3
%! description {Deux points glissent l’un vers l’autre puis se séparent}
%! etat a=0
%! derive a=50
%! depart
\pgfmathsetmacro{\c}{1.7*cos(\a)}
\pgfmathsetmacro{\u}{\c>0 ? \c : 0}\pgfmathsetmacro{\v}{\c<0 ? -\c : 0}
\draw[blue!25,line width=1.2pt] (-2.35,0) -- (2.35,0) (0,-2.15) -- (0,2.15);
\draw[blue!35,line width=5pt,line cap=round] (-1.7,0) -- (1.7,0) (0,-1.7) -- (0,1.7);
\draw[violet!60,dashed,line width=1.6pt] (-\u,-\v) -- (\u,\v);
\fill[orange] (\u,\v) circle (.2); \fill[blue] (-\u,-\v) circle (.2);
```

=== negatif
## Racines carrées d’un réel négatif

Un pont, un amortisseur, un circuit de radio : tous peuvent osciller. Pour le savoir, l’ingénieur résout une équation du second degré.

Quand les solutions ne sont pas réelles, l’objet oscille. Il faut donc savoir les écrire.

Commençons par $z^2=-9$. On sait que $i^2=-1$, donc $(3i)^2=$ [[=-9]]. De même, $(-3i)^2=-9$.

Les solutions sont [[$3i$ et $-3i$|$3$ et $-3$::Leur carré vaut $9$.|$9i$ et $-9i$]].

::: Propriété
Pour $a>0$, l’équation $z^2=-a$ a deux solutions : $i\sqrt a$ et $-i\sqrt a$.
:::

=== trinome
## Quand la courbe quitte l’axe

En haut, la courbe de $x\mapsto x^2-4x+c$. En bas, les solutions de $z^2-4z+c=0$ dans le plan complexe.

Augmentez $c$. Les deux solutions se rapprochent, se rejoignent, puis quittent l’axe des réels.

- Si la courbe coupe l’axe en deux points, il y a deux solutions réelles.
- Si elle le touche en un point, il y a une solution double : $z=$ [[=2]].
- Si elle ne le touche plus, les solutions sont [[conjuguées|opposées::Leur somme vaut toujours $4$.|égales]].

```tikz trinome
%! vue -1.75:5.75 -2.45:6.35
%! description {Une parabole et les deux solutions de l’équation associée}
%! curseur c = 1 [0:8:1] {$c$}
%! calcule d = 16-4*\c
%! calcule q = sqrt(abs(\d))/2
%! affiche {$\Delta=\num{\d}$ : deux solutions réelles} si \d>0
%! affiche {$\Delta=0$ : une solution double, $z=2$} si \d==0
%! affiche {$\Delta=\num{\d}$ : $z=2\pm\num[precision=2]{\q}\,i$} si \d<0 && \q!=1
%! affiche {$\Delta=\num{\d}$ : $z=2\pm i$} si \d<0 && \q==1
%! mission {Une solution double} : \d==0
%! mission {Les solutions $2+i$ et $2-i$} : \c==5
\begin{scope}
\clip (-1.6,2.55) rectangle (5.6,6.2);
\draw[blue,line width=3pt] plot[domain=-1.6:5.6,samples=80,variable=\x] (\x,{3.75+.27*(\x*\x-4*\x+\c)});
\end{scope}
\draw[black!40,line width=1.2pt] (-1.6,3.75) -- (5.6,3.75);
\foreach \k in {-1,...,5} \draw[blue!9,line width=1pt] (\k,-2.3) -- (\k,2.25);
\foreach \k in {-2,-1,1,2} \draw[blue!9,line width=1pt] (-1.6,\k) -- (5.6,\k);
\draw[black!45,line width=1.2pt,->] (-1.6,0) -- (5.65,0); \draw[black!45,line width=1.2pt,->] (0,-2.35) -- (0,2.35);
\node[below left=1pt] at (0,0) {$O$}; \node[below right=3pt] at (2,0) {$2$}; \node[left=3pt] at (0,1) {$i$};
\ifdim\d pt<0pt
  \draw[violet!70,dashed,line width=1.5pt] (2,-\q) -- (2,\q); \fill[orange] (2,\q) circle (.18); \fill[blue] (2,-\q) circle (.18);
\else
  \draw[violet!55,dashed,line width=1.4pt] ({2-\q},0) -- ({2-\q},3.75) ({2+\q},0) -- ({2+\q},3.75);
  \fill[orange] ({2+\q},3.75) circle (.13) ({2+\q},0) circle (.18); \fill[blue] ({2-\q},3.75) circle (.13) ({2-\q},0) circle (.18);
\fi
```

=== formules
## Résoudre $az^2+bz+c=0$

Ici, $a$, $b$ et $c$ sont des réels, avec $a\neq0$. On calcule comme d’habitude $\Delta=b^2-4ac$.

| Signe de $\Delta$ | Solutions |
| $\Delta>0$ | $z=\dfrac{-b-\sqrt\Delta}{2a}$ et $z=\dfrac{-b+\sqrt\Delta}{2a}$ |
| $\Delta=0$ | $z=-\dfrac b{2a}$ |
| $\Delta<0$ | $z=\dfrac{-b-i\sqrt{-\Delta}}{2a}$ et $z=\dfrac{-b+i\sqrt{-\Delta}}{2a}$ |

Résolvons $z^2-4z+13=0$.

- $\Delta=16-52=$ [[=-36]].
- $\Delta$ est négatif, et $\sqrt{-\Delta}=$ [[=6]].
- Les solutions sont $\dfrac{4\pm6i}2$, soit [[$2+3i$ et $2-3i$|$2+6i$ et $2-6i$::On divise aussi $6$ par $2$.|$4+3i$ et $4-3i$]].

=== pourquoi
## D’où viennent ces formules

On écrit le trinôme sous forme canonique, exactement comme dans $\mathbb R$ :

$az^2+bz+c=a\left(\left(z+\dfrac b{2a}\right)^2-\dfrac{\Delta}{4a^2}\right)$.

Si $\Delta<0$, on remplace $\Delta$ par $\left(i\sqrt{-\Delta}\right)^2$. En effet, $i^2(-\Delta)=$ [[$\Delta$|$-\Delta$|$i\Delta$]].

On obtient une différence de deux carrés. Elle se factorise, et chaque facteur donne une solution.

=== paire
## Somme et produit des solutions

Déplacez une solution : l’autre est son conjugué. L’équation s’écrit toute seule sous la figure.

::: Propriété
Si $z_1$ et $z_2$ sont les solutions de $az^2+bz+c=0$, alors :
$z_1+z_2=-\dfrac ba$ et $z_1z_2=\dfrac ca$.
$az^2+bz+c=a(z-z_1)(z-z_2)$.
:::

Quelle équation a pour solutions $3+i$ et $3-i$ ? La somme vaut [[=6]] et le produit vaut [[=10]].

C’est donc $z^2-6z+10=0$.

```tikz paire
%! vue -4.7:4.7 -3.7:3.7
%! description {Deux solutions conjuguées dans le plan complexe}
%! point Z = (2,2) dans -4:4 -3:3 pas 1 couleur orange
%! montre Z -- (1,3)
%! calcule s = 2*\Zx
%! calcule p = \Zx*\Zx+\Zy*\Zy
%! calcule m = -\s
%! affiche {$z^2-\num{\s}z+\num{\p}=0$} si \s>0
%! affiche {$z^2+\num{\m}z+\num{\p}=0$} si \s<0
%! affiche {$z^2+\num{\p}=0$} si \s==0
%! mission {$z^2-2z+5=0$} : \s==2 && \p==5
%! mission {$z^2+4z+5=0$} : \s==-4 && \p==5
\repere[complexe]{-4.5:4.5}{-3.5:3.5}
\draw[violet!65,dashed,line width=1.5pt] (Z) -- (\Zx,-\Zy);
\draw[orange!55,line width=2pt] (0,0) -- (Z); \draw[blue!55,line width=2pt] (0,0) -- (\Zx,-\Zy);
\fill[blue] (\Zx,-\Zy) circle (.18);
```

=== exponentielle
## Solutions sous forme exponentielle

Résolvons $z^2-2\sqrt3\,z+4=0$, puis plaçons les solutions sur un cercle.

- $\Delta=12-16=$ [[=-4]].
- Les solutions sont $\sqrt3+i$ et $\sqrt3-i$.
- Leur module vaut [[=2]], et $\sqrt3+i=$ [[$2e^{i\frac\pi6}$|$2e^{i\frac\pi3}$::Ici $\cos\theta=\dfrac{\sqrt3}2$.|$4e^{i\frac\pi6}$]].

Les deux solutions sont conjuguées. L’autre vaut donc $2e^{-i\frac\pi6}$.

=== trois
## Une équation du troisième degré

Un énoncé donne souvent une première solution à trouver. Soit $P(z)=z^3-(4+i)z^2+(5+4i)z-5i$.

- On calcule $P(i)=-i+(4+i)+(5i-4)-5i$.
- On trouve $P(i)=$ [[=0]]. Donc $i$ est une solution.
- On factorise : $P(z)=(z-i)(z^2-4z+$ [[=5]] $)$. Le terme constant doit donner $-5i$.
- On résout $z^2-4z+5=0$ : $\Delta=-4$, donc $z=2+i$ ou $z=2-i$.

L’équation $P(z)=0$ a donc [[trois solutions|deux solutions::N’oubliez pas la solution $i$.|une solution]]. Attention : ici, les coefficients ne sont pas tous réels.

=== exercices
## À vous de calculer

- Les solutions de $z^2+4=0$ sont [[$2i$ et $-2i$|$2$ et $-2$|$4i$ et $-4i$]].
- Les solutions de $z^2-2z+2=0$ sont [[$1+i$ et $1-i$|$2+i$ et $2-i$|$1+2i$ et $1-2i$]].
- Pour $2z^2-6z+5=0$, on trouve $\Delta=$ [[=-4]] et $z=$ [[$\dfrac{3\pm i}2$|$3\pm i$::On divise par $2a=4$.|$\dfrac{3\pm2i}2$]].
- Une équation à coefficients réels a pour solution $5-2i$. L’autre solution est [[$5+2i$|$-5+2i$|$-5-2i$]].

=== bilan
## L’essentiel

::: Équation $az^2+bz+c=0$ à coefficients réels
$\Delta=b^2-4ac$.
Si $\Delta<0$ : $z=\dfrac{-b\pm i\sqrt{-\Delta}}{2a}$, deux solutions conjuguées.
Somme : $-\dfrac ba$. Produit : $\dfrac ca$.
On écrit toujours $\sqrt{-\Delta}$, jamais la racine d’un nombre négatif.
:::
