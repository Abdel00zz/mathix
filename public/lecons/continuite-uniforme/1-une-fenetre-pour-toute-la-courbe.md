# Une fenêtre pour toute la courbe

```tikz couverture
%! vue -2.7:2.7 -2.2:2.2
%! description {Une fenêtre rétrécit en montant le long d’une courbe}
%! etat a=0
%! derive a=36
%! depart
\pgfmathsetmacro{\p}{1.75+1.35*cos(\a)}\pgfmathsetmacro{\q}{1.4/\p}\pgfmathsetmacro{\d}{.42*\p*\p/(1.4+.42*\p)}
\draw[blue!25,line width=2pt] (-2.4,-1.9) -- (2.5,-1.9) (-2.3,-2) -- (-2.3,2.1);
\foreach \x in {3.4,2.6,1.9,1.35,.9,.6,.4} { \pgfmathsetmacro{\e}{.42*\x*\x/(1.4+.42*\x)} \fill[blue,opacity=.08] ({-2.3+\x-\e},{-2.1+1.4/\x-.42}) rectangle ({-2.3+\x+\e},{-2.1+1.4/\x+.42}); }
\draw[blue!45,line width=3pt,line cap=round] plot[domain=.35:4.6,samples=90] ({-2.3+\x},{-2.1+1.4/\x});
\filldraw[fill=violet!30,fill opacity=.5,draw=violet,line width=2.4pt,rounded corners=2pt] ({-2.3+\p-\d},{-2.1+\q-.42}) rectangle ({-2.3+\p+\d},{-2.1+\q+.42});
\fill[orange] ({-2.3+\p},{-2.1+\q}) circle (.13);
```

=== fenetre
## Une fenêtre autour d’un point

On choisit une tolérance $\varepsilon$ sur les hauteurs. On cherche alors une largeur $\delta$ telle que la courbe reste dans la fenêtre.

- La fenêtre a pour hauteur $2\varepsilon$ et pour largeur $2\delta$.
- Elle convient si la courbe sort par les côtés, jamais par le haut ni par le bas.

::: Fonction continue en $x_0$
Pour tout $\varepsilon>0$, il existe $\delta>0$ tel que, pour tout $x$ de $I$ :
si $\lvert x-x_0\rvert<\delta$, alors $\lvert f(x)-f(x_0)\rvert<\varepsilon$.
:::

Réglez $\delta$ pour que la fenêtre convienne, puis prenez une tolérance plus fine.

```tikz fenetre
%! vue -.75:5.4 -.75:3.9
%! description {Une courbe traverse une fenêtre dont on règle la hauteur et la largeur}
%! curseur e = .8 [.2:1:.2] {$\varepsilon$}
%! curseur d = 1.2 [.1:1.4:.1] {$\delta$}
%! calcule ok = 3/(1.5-\d)-2 < \e && \d<1.5
%! affiche {La courbe sort : $\delta$ est trop grand.} si \ok==0
%! affiche {La fenêtre convient.} si \ok==1
%! mission {Une fenêtre qui convient pour $\varepsilon=0{,}8$} : \ok==1 && \e==.8
%! mission {Une fenêtre qui convient pour $\varepsilon=0{,}4$} : \ok==1 && \e==.4
\pgfmathsetmacro{\h}{3/(2+\e)}
\fill[blue!8] (0,{2-\e}) rectangle (5.1,{2+\e});
\fill[violet!10] ({1.5-\d},0) rectangle ({1.5+\d},{2-\e});
\draw[->,black!60,line width=1.2pt] (-.3,0) -- (5.3,0); \draw[->,black!60,line width=1.2pt] (0,-.3) -- (0,3.8);
\filldraw[fill=blue!25,fill opacity=.45,draw=blue,line width=2pt] ({1.5-\d},{2-\e}) rectangle ({1.5+\d},{2+\e});
\draw[blue!55,line width=2.6pt] plot[domain=.8:5.1,samples=80] (\x,{3/\x});
\draw[blue,line width=4pt,line cap=round] plot[domain={max(\h,1.5-\d)}:{1.5+\d},samples=50] (\x,{3/\x});
\ifnum\ok=0 \draw[magenta,line width=4.6pt,line cap=round] plot[domain={max(.8,1.5-\d)}:\h,samples=40] (\x,{3/\x}); \fi
\draw[black!55,dashed] (1.5,0) -- (1.5,2) -- (0,2); \fill[orange] (1.5,2) circle (.1);
\node[below=3pt] at (1.5,0) {$x_0$}; \node[left=3pt] at (0,2) {$f(x_0)$};
```

=== glisser large
## Faire glisser la même fenêtre

Gardons la même tolérance, et déplaçons $x_0$. En haut, une seule largeur suffit pour toute la courbe. En bas, la fenêtre doit rétrécir sans fin.

```tikz duel
%! vue -.7:6.65 -.75:9.3
%! description {La même fenêtre glisse sur une vague et sur une hyperbole. Sur la vague elle convient partout ; près de zéro, sur l’hyperbole, la courbe en sort et la fenêtre doit rétrécir}
%! etat a=0
%! derive a=1
%! depart
%! calcule s = mod(\a,24)
%! calcule u = va(0,1,adoucit(borne(\s/7,0,1)))
%! calcule v = adoucit(borne((\s-7.5)/2.5,0,1))
%! calcule w = adoucit(borne((\s-11.5)/2,0,1))
%! calcule z = adoucit(borne((\s-14)/6,0,1))
%! calcule r = adoucit(borne((\s-22)/2,0,1))
%! calcule p = 5.2-(3.85*\u+.5*\v+.57*\z)*(1-\r)
%! calcule m = .5*\p*\p/(1+.5*\p)
%! calcule d = \w<1 ? .5+(\m-.5)*\w : min(.5,\m)
%! calcule q = 3.1+2.4*cos(15*\s)
%! calcule rate = \d>\m+.004 ? 1 : 0
%! affiche {La même fenêtre glisse partout.} si \s<7.5 || \s>=22
%! affiche {En bas, la courbe sort par le haut.} si \s>=7.5 && \s<11.5
%! affiche {On rétrécit $\delta{}$, et tout rentre.} si \s>=11.5 && \s<14
%! affiche {Près de $0$, il faut rétrécir encore.} si \s>=14 && \s<20
%! affiche {En bas, aucun $\delta$ ne suffit partout.} si \s>=20 && \s<22
\begin{scope}[shift={(0,5.2)}]
\fill[blue!7] (0,{2+sin(\q r)-.5}) rectangle (6.4,{2+sin(\q r)+.5});
\foreach \k in {.5,1.1,...,6.1} \fill[blue,opacity=.05] ({\k-.5},{2+sin(\k r)-.5}) rectangle ({\k+.5},{2+sin(\k r)+.5});
\draw[->,black!55,line width=1.1pt] (-.3,0) -- (6.55,0); \draw[->,black!55,line width=1.1pt] (0,-.3) -- (0,3.85);
\draw[blue!50,line width=2.6pt] plot[domain=0:6.4,samples=120] (\x,{2+sin(\x r)});
\filldraw[fill=blue!30,fill opacity=.42,draw=blue,line width=2.2pt] ({\q-.5},{2+sin(\q r)-.5}) rectangle ({\q+.5},{2+sin(\q r)+.5});
\draw[blue,line width=4.2pt,line cap=round] plot[domain={\q-.5}:{\q+.5},samples=30] (\x,{2+sin(\x r)});
\draw[orange,line width=5pt,line cap=round] ({\q-.5},0) -- ({\q+.5},0);
\fill[orange] (\q,{2+sin(\q r)}) circle (.1); \node[orange,below=4pt] at (\q,0) {$2\delta$};
\node[blue] at (5.4,3.45) {$y=2+\sin x$};
\end{scope}
\fill[blue!7] (0,{1/\p-.5}) rectangle (6.4,{1/\p+.5});
\foreach \k in {5.2,4.2,3.3,2.5,1.9,1.45,1.1,.85,.65,.5,.4,.32} { \pgfmathsetmacro{\e}{\s<14 ? .5 : .5*\k*\k/(1+.5*\k)} \pgfmathsetmacro{\o}{\k>\p ? .06 : 0} \fill[blue,opacity=\o] ({\k-\e},{1/\k-.5}) rectangle ({\k+\e},{1/\k+.5}); }
\draw[->,black!55,line width=1.1pt] (-.3,0) -- (6.55,0); \draw[->,black!55,line width=1.1pt] (0,-.3) -- (0,4.35);
\draw[blue!50,line width=2.6pt] plot[domain=.245:6.4,samples=160] (\x,{1/\x});
\ifnum\rate=1 \filldraw[fill=magenta!22,fill opacity=.5,draw=magenta,line width=2.2pt] ({\p-\d},{1/\p-.5}) rectangle ({\p+\d},{1/\p+.5}); \else \filldraw[fill=blue!30,fill opacity=.42,draw=blue,line width=2.2pt] ({\p-\d},{1/\p-.5}) rectangle ({\p+\d},{1/\p+.5}); \fi
\draw[blue,line width=4.2pt,line cap=round] plot[domain={max(\p-\d,\p-\m)}:{\p+\d},samples=40] (\x,{1/\x});
\ifnum\rate=1 \draw[magenta,line width=5pt,line cap=round] plot[domain={max(.245,\p-\d)}:{\p-\m},samples=40] (\x,{1/\x}); \fi
\draw[orange,line width=5pt,line cap=round] ({\p-\d},0) -- ({\p+\d},0);
\fill[orange] (\p,{1/\p}) circle (.1); \node[orange,below=4pt] at (\p,0) {$2\delta$};
\node[blue] at (5.5,2.2) {$y=\dfrac1x$};
```

=== deux
## Deux définitions, un seul mot déplacé

Tout se joue sur l’ordre : choisit-on $\delta$ avant ou après avoir vu le point $x_0$ ?

::: Continuité sur un intervalle $I$
Pour tout $\varepsilon>0$ et pour tout $x_0$ de $I$, il existe $\delta>0$ qui convient en $x_0$.
Le nombre $\delta$ peut changer d’un point à l’autre.
:::

::: Continuité uniforme sur $I$
Pour tout $\varepsilon>0$, il existe $\delta>0$ qui convient pour **tous** les $x_0$ de $I$.
Autrement dit, si $\lvert x-y\rvert<\delta$, alors $\lvert f(x)-f(y)\rvert<\varepsilon$, partout dans $I$.
:::

- La fonction $x\mapsto\dfrac1x$ est continue sur $]0\,;+\infty[$ : [[oui|non]].
- Elle y est uniformément continue : [[non|oui::Près de $0$, il faut réduire $\delta$ sans fin.]].
- Une fonction uniformément continue est toujours [[continue|bornée::Pensez à $x\mapsto x$ sur $\mathbb R$.|croissante]].

=== zone
## Chercher les points qui résistent

On fixe $\varepsilon=0{,}5$. Pour chaque $\delta$, l’axe montre en rose les points $x_0$ où la fenêtre échoue.

Réduisez $\delta$ et observez la zone rose.

- Pour $\sqrt x$, elle disparaît dès que $\delta\leqslant$ [[=0.25]]. La fonction est uniformément continue, même si sa pente est infinie en $0$.
- Pour $\dfrac1x$, elle recule vers $0$ et [[ne disparaît jamais|finit par disparaître]].

```tikz zone
%! vue -.7:5.4 -.75:3.9
%! description {Une fenêtre et, sur l’axe, la zone où elle échoue}
%! choix f = 1 {$\sqrt x$, $\dfrac1x$}
%! curseur d = .6 [.05:.8:.05] {$\delta$}
%! point X = (1.4,0) sur axe x dans .3:4.6 couleur orange
%! montre X -- (.45,0)
%! calcule y = \f==1 ? sqrt(\Xx) : 1/\Xx
%! calcule l = \f==1 ? ((\d+.25))^2 : (.5*\d+sqrt(.25*\d*\d+2*\d))
%! calcule vide = \f==1 && \d<=.25001
%! calcule rate = \f==1 ? (\Xx<\l && \Xx>=.25 && \d>.25001) : (\Xx<\l-.0001)
%! affiche {Fenêtre trop large : la courbe en sort.} si \rate==1
%! affiche {La fenêtre convient en ce point.} si \rate==0
%! mission {$\sqrt x$ : plus de zone rose} : \f==1 && \vide==1
%! mission {$\dfrac1x$ : piégez $\delta=0{,}05$} : \f==2 && \d==.05 && \rate==1
\fill[blue!7] (0,{\y-.5}) rectangle (5.1,{\y+.5});
\draw[->,black!55,line width=1.1pt] (-.3,0) -- (5.3,0); \draw[->,black!55,line width=1.1pt] (0,-.3) -- (0,3.8);
\ifnum\rate=1 \filldraw[fill=magenta!22,fill opacity=.5,draw=magenta,line width=2pt] ({\Xx-\d},{\y-.5}) rectangle ({\Xx+\d},{\y+.5}); \else \filldraw[fill=blue!30,fill opacity=.42,draw=blue,line width=2pt] ({\Xx-\d},{\y-.5}) rectangle ({\Xx+\d},{\y+.5}); \fi
\ifnum\f=1 \draw[blue,line width=3pt,line cap=round] plot[domain=0:1,samples=60] ({5.1*\x*\x},{sqrt(5.1)*\x}); \else \draw[blue,line width=3pt,line cap=round] plot[domain=.27:5.1,samples=120] (\x,{1/\x}); \fi
\ifnum\vide=0 \ifnum\f=1 \draw[magenta,line width=6pt] (.25,0) -- (\l,0); \ifdim\d pt>.25pt \draw[magenta,line width=6pt] (0,0) -- ({(\d-.25)^2},0); \fi \else \draw[magenta,line width=6pt] (0,0) -- (\l,0); \fi \fi
\draw[black!45,dashed] (\Xx,0) -- (\Xx,\y); \fill[orange] (\Xx,\y) circle (.09);
\node[orange,below=9pt] at (\Xx,0) {$x_0$};
```

=== heine
## Le cas d’un segment

Le danger vient du bord ouvert : on peut s’approcher de $0$ autant que l’on veut. Fermons l’intervalle, et tout change.

::: Théorème de Heine
Une fonction continue sur un segment $[a\,;b]$ y est uniformément continue.
:::

Sur $[a\,;4]$, le point le plus exigeant est $x_0=a$. La largeur trouvée en $a$ convient alors partout : la fenêtre glisse sans jamais échouer.

Rapprochez $a$ de $0$ : la largeur diminue, mais elle reste [[strictement positive|nulle]].

```tikz heine
%! vue -.7:5.4 -.75:4.9
%! description {Une fenêtre de largeur fixe glisse sur une courbe limitée à un segment}
%! curseur b = .8 [.3:1.5:.1] {$a$}
%! etat a=0
%! derive a=40
%! depart
%! calcule d = .5*\b*\b/(1+.5*\b)
%! calcule p = \b+(4-\b)*(.5+.5*cos(\a))
%! affiche {$\varepsilon=0{,}5$ \quad $\delta\approx\num[precision=3]{\d}$ convient sur $[\num{\b}\,;4]$}
\draw[->,black!55,line width=1.1pt] (-.3,0) -- (5.3,0); \draw[->,black!55,line width=1.1pt] (0,-.3) -- (0,4.8);
\fill[blue!7] (0,{1/\p-.5}) rectangle (4,{1/\p+.5});
\draw[blue!22,line width=1.6pt,dashed] plot[domain=.23:\b,samples=40] (\x,{1/\x});
\filldraw[fill=blue!30,fill opacity=.42,draw=blue,line width=2pt] ({\p-\d},{1/\p-.5}) rectangle ({\p+\d},{1/\p+.5});
\draw[blue,line width=3pt,line cap=round] plot[domain=\b:4,samples=100] (\x,{1/\x});
\draw[violet,line width=5pt,line cap=round] (\b,0) -- (4,0); \draw[orange,line width=5pt,line cap=round] ({max(\b,\p-\d)},0) -- ({min(4,\p+\d)},0);
\fill[orange] (\p,{1/\p}) circle (.1);
\node[violet,below=5pt] at (\b,0) {$a$}; \node[violet,below=5pt] at (4,0) {$4$};
```

=== bilan
## L’essentiel

::: Une fenêtre par point, ou une pour tous
Continuité : $\delta$ dépend de $\varepsilon$ **et** du point $x_0$.
Continuité uniforme : $\delta$ dépend de $\varepsilon$ seulement.
Sur un segment, les deux notions coïncident.
Sur $]0\,;+\infty[$, $\dfrac1x$ est continue sans être uniformément continue.
:::
