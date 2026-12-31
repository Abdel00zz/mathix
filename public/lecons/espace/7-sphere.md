# Sphère

```tikz couverture
%! rotation az=0 el=20
%! vue -2.95:2.95 -2.35:2.35
%! description {Un globe tourne, un satellite passe autour}
%! etat a=0
%! derive a=24
%! depart
\pgfmathsetmacro{\q}{\a*2.2}\pgfmathsetmacro{\d}{sin(\q)}
\begin{scope}[3d view={\az}{\el}]
\coordinate (S) at ({2.45*cos(\q)},{2.45*sin(\q)},{.7*cos(\q)});
\end{scope}
\ifdim\d pt>0pt \fill[orange] (S) circle (.13); \draw[orange,line width=2.4pt] (S) ++(-.3,0) -- ++(.6,0); \fi
\begin{scope}[3d view={\az+\a}{\el}]
\solide[rayon=1.75,fill=blue!16,meridiens=6,paralleles=5,style reseau={draw=blue!55,line width=1.1pt},cachees=none]{sphere}
\end{scope}
\ifdim\d pt>0pt \else \fill[orange] (S) circle (.15); \draw[orange,line width=2.6pt] (S) ++(-.34,0) -- ++(.68,0); \fi
```

=== portee
## Tous à la même distance

Une antenne capte jusqu’à $3$ km, dans toutes les directions. Les points placés exactement à la limite forment une sphère.

::: Propriété
La sphère de centre $\Omega(a\,;b\,;c)$ et de rayon $R$ est l’ensemble des points $M$ tels que $\Omega M=R$.
Une équation est $(x-a)^2+(y-b)^2+(z-c)^2=R^2$.
:::

Faites rouler $M$ : ses coordonnées changent, la somme de leurs carrés reste égale à $9$.

- La sphère de centre $\Omega(2\,;-1\,;3)$ et de rayon $4$ a pour équation [[$(x-2)^2+(y+1)^2+(z-3)^2=16$|$(x+2)^2+(y-1)^2+(z+3)^2=16$::On soustrait les coordonnées du centre.|$(x-2)^2+(y+1)^2+(z-3)^2=4$::À droite, c’est $R^2$.]].
- Dans $x^2+(y-5)^2+z^2=7$, le rayon est [[$\sqrt7$|$7$|$49$]].

```tikz roule
%! rotation az=122 el=20
%! vue -3.6:3.6 -3.4:3.4
%! description {Un point roule sur une sphère de rayon 3}
%! point M = (75,15) pas 15 couleur orange espace sphere (0,0,0) 3
%! montre M -- (-.8,1)
%! affiche {$M\,(\num[precision=1]{\Mx}\,;\,\num[precision=1]{\My}\,;\,\num[precision=1]{\Mz})$ \\ $x^2+y^2+z^2=9$}
%! mission {$M$ en $(0\,;0\,;3)$} : \Mz>2.999
%! mission {$M$ en $(0\,;3\,;0)$} : \My>2.999
%! mission {Un point de cote $1{,}5$} : abs(\Mz-1.5)<.001
\begin{scope}[3d view={\az}{\el}]
\solide[rayon=3,fill=blue!12,fill opacity=.6,nom=S]{sphere}
\axesespace[derriere=S]{4,4,3.7}
\draw[gray,dashed,line width=1.2pt] (0,0,0) -- (\Mx,\My,0) -- (\Mx,\My,\Mz);
\draw[orange,line width=2.6pt] (0,0,0) -- (\Mx,\My,\Mz);
\coordinate (O) at (0,0,0); \coordinate (M) at (\Mx,\My,\Mz);
\end{scope}
\fill (O) circle (.08); \node[below left=2pt] at (O) {$\Omega$}; \node[orange,above=8pt] at (M) {$M$};
```

=== carres
## Retrouver le centre et le rayon

Une équation développée cache son centre. Pour le retrouver, on regroupe les termes et on complète chaque carré.

Soit $x^2+y^2+z^2-4x+2y-6z+5=0$.

- $x^2-4x=(x-2)^2-4$ et $y^2+2y=(y+1)^2-$ [[=1]].
- $z^2-6z=(z-3)^2-$ [[=9]].
- On obtient $(x-2)^2+(y+1)^2+(z-3)^2=$ [[=9]].

C’est la sphère de centre $\Omega$ [[$(2\,;-1\,;3)$|$(-4\,;2\,;-6)$|$(-2\,;1\,;-3)$]] et de rayon [[=3]].

::: Méthode
Compléter les carrés pour écrire $(x-a)^2+(y-b)^2+(z-c)^2=k$.
Si $k>0$ : sphère de rayon $\sqrt k$.
Si $k=0$ : un seul point, le centre.
Si $k<0$ : aucun point.
:::

Changez maintenant le dernier nombre de l’équation et regardez la sphère.

```tikz fond
%! rotation az=30 el=20
%! vue -3.5:3.5 -3.3:3.3
%! description {Une sphère qui rétrécit jusqu’à un point, puis disparaît}
%! curseur d = 5 [5:16:1] {$d$}
%! calcule k = 14-\d
%! affiche {$x^2+y^2+z^2-4x+2y-6z+\num{\d}=0$ \\ $k=14-\num{\d}=\num{\k}$}
%! mission {Une sphère de rayon $2$} : \k==4
%! mission {Un seul point} : \k==0
%! mission {Aucun point} : \k<0
\begin{scope}[3d view={\az}{\el}]
\draw[gray!45,dashed] (0,0,0) circle (3);
\ifnum\k>0 \solide[rayon={sqrt(\k)},fill=blue!16,meridiens=4,paralleles=3,style reseau={draw=blue!50}]{sphere} \draw[orange,line width=2.6pt] (0,0,0) -- ({sqrt(\k)},0,0); \fi
\coordinate (O) at (0,0,0); \coordinate (R) at ({sqrt(max(0,\k))/2},0,0);
\end{scope}
\ifnum\k<0 \else \fill[blue] (O) circle (.09); \node[blue,above left=2pt] at (O) {$\Omega$}; \fi \ifnum\k>1 \node[orange,above=3pt] at (R) {$R$}; \fi
```

=== diametre
## Sphère de diamètre donné

Un point de la sphère voit toujours un diamètre $[AB]$ sous un angle droit.

::: Propriété
$M$ est sur la sphère de diamètre $[AB]$ si et seulement si $\overrightarrow{MA}\cdot\overrightarrow{MB}=0$.
:::

La raison : si $\Omega$ est le milieu de $[AB]$, alors $\overrightarrow{MA}\cdot\overrightarrow{MB}=\Omega M^2-\Omega A^2$.

Ici $\Omega A=2$. Éloignez ou rapprochez $M$ de $\Omega$, puis faites-le tourner.

- Avec $A(1\,;2\,;-1)$ et $B(3\,;0\,;1)$, on écrit $(x-1)(x-3)+y(y-2)$ $+(z+1)(z-1)=0$.
- On développe : $x^2+y^2+z^2-4x-2y+d=0$, avec $d=$ [[=2]].
- Le centre est le milieu $(2\,;1\,;0)$ et $R^2=4+1-2=$ [[=3]].

```tikz angle
%! rotation az=30 el=18
%! vue -3.4:3.4 -3.2:3.2
%! description {Un point près d’une sphère dont le diamètre est vu sous un certain angle}
%! curseur r = 3 [1:3:.5] {$\Omega M$}
%! point M = (-45,45) pas 15 couleur orange espace sphere (0,0,0) \r
%! montre M -- (-.6,-1)
%! calcule p = \r*\r-4
%! calcule q = sqrt(\r*\r+4+4*\Mx)*sqrt(\r*\r+4-4*\Mx)
%! calcule g = \q<.01 ? 90 : acos(\p/\q)
%! affiche {$\overrightarrow{MA}\cdot\overrightarrow{MB}=\num{\p}$ \quad $\widehat{AMB}\approx\num[precision=0]{\g}^\circ$} si \p!=0
%! affiche {$\overrightarrow{MA}\cdot\overrightarrow{MB}=0$ \quad $\widehat{AMB}=90^\circ$} si \p==0
%! mission {Un angle droit} : \p==0 && \q>.01
%! mission {Un angle obtus} : \p<0
\begin{scope}[3d view={\az}{\el}]
\solide[rayon=2,fill=blue!12,fill opacity=.5]{sphere}
\draw[blue,line width=2pt] (-2,0,0) -- (2,0,0);
\draw[orange,line width=2.6pt] (-2,0,0) -- (\Mx,\My,\Mz) -- (2,0,0);
\coordinate (A) at (-2,0,0); \coordinate (B) at (2,0,0); \coordinate (O) at (0,0,0); \coordinate (M) at (\Mx,\My,\Mz);
\end{scope}
\fill[blue] (A) circle (.08) (B) circle (.08) (O) circle (.06); \node[blue,left=4pt] at (A) {$A$}; \node[blue,right=4pt] at (B) {$B$}; \node[blue,below=4pt] at (O) {$\Omega$}; \node[orange,above=7pt] at (M) {$M$};
```

=== globe
## Deux angles pour un globe

Sur la Terre, la longitude et la latitude suffisent pour situer une ville. Sur une sphère, deux angles donnent aussi chaque point.

::: Propriété
La sphère de centre $\Omega(a\,;b\,;c)$ et de rayon $R$ a pour représentation paramétrique
$\begin{cases}x=a+R\sin\varphi\cos\theta\\y=b+R\sin\varphi\sin\theta\\z=c+R\cos\varphi\end{cases}$
où $\varphi$ parcourt $[0\,;\pi]$ et $\theta$ parcourt $[0\,;2\pi]$.
:::

- L’((orange angle $\varphi$|globe.vu=1)) se compte à partir du pôle Nord.
- L’((violet angle $\theta$|globe.vu=2)) fait le tour de l’équateur.

Rabat est à $34^\circ$ de latitude nord. À partir du pôle Nord, son angle $\varphi$ mesure [[=56]] degrés.

```tikz globe
%! rotation az=118 el=22
%! vue -3.1:3.1 -2.9:2.9
%! description {Un globe et un point repéré par deux angles}
%! curseur a = 45 [0:360:15] {$\theta$ (degrés)}
%! curseur f = 45 [0:180:15] {$\varphi$ (degrés)}
%! mission {Le pôle Nord} : \f==0
%! mission {Un point de l’équateur} : \f==90
%! mission {Le pôle Sud} : \f==180
\def\vu{0}
\begin{scope}[3d view={\az}{\el}]
\solide[rayon=2.4,fill=blue!9,meridiens=6,paralleles=5,style reseau={draw=blue!28},nom=S]{sphere}
\ifnum\f>0 \draw[blue!45,dashed,line width=1.3pt] (0,0,0) -- ({2.4*sin(\f)*cos(\a)},{2.4*sin(\f)*sin(\a)},{2.4*cos(\f)}); \courbeespace[derriere=S,orange,line width={\vu==1 ? 5.5pt : 3.2pt}]{2.4*sin(\t)*cos(\a),2.4*sin(\t)*sin(\a),2.4*cos(\t)}{0:\f} \fi
\ifnum\a>0 \courbeespace[derriere=S,violet,line width={\vu==2 ? 5.5pt : 3.2pt}]{2.4*cos(\t),2.4*sin(\t),0}{0:\a} \fi
\coordinate (N) at (0,0,2.4); \coordinate (E) at (2.4,0,0); \coordinate (M) at ({2.4*sin(\f)*cos(\a)},{2.4*sin(\f)*sin(\a)},{2.4*cos(\f)});
\end{scope}
\fill[blue] (N) circle (.07) (E) circle (.07); \fill (M) circle (.1); \node[above=4pt] at (M) {$M$};
```

=== exercices
## À vous de calculer

- La sphère d’équation $x^2+y^2+z^2+2x-4z-4=0$ a pour centre [[$(-1\,;0\,;2)$|$(1\,;0\,;-2)$::$x^2+2x=(x+1)^2-1$.|$(2\,;0\,;-4)$]] et pour rayon [[=3]].
- L’ensemble d’équation $x^2+y^2+z^2-2x+5=0$ est [[vide|un point|une sphère de rayon $2$::On obtient $(x-1)^2+y^2+z^2=-4$.]].
- La sphère de centre $O$ qui passe par $A(2\,;-1\,;2)$ a pour rayon [[=3]].
- Le point $B(1\,;1\,;1)$ est, pour cette sphère, [[à l’intérieur|à l’extérieur|sur la sphère]].

=== bilan
## L’essentiel

::: Sphère de centre $\Omega(a\,;b\,;c)$ et de rayon $R$
Équation : $(x-a)^2+(y-b)^2+(z-c)^2=R^2$.
Équation développée : compléter les carrés.
Diamètre $[AB]$ : $\overrightarrow{MA}\cdot\overrightarrow{MB}=0$.
Paramétrage : $x=a+R\sin\varphi\cos\theta$, $y=b+R\sin\varphi\sin\theta$, $z=c+R\cos\varphi$.
:::
