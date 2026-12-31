# Problème de synthèse

```tikz couverture
%! rotation az=0 el=22 autour (0,0,1.15)
%! vue -2.9:2.9 -2.35:2.35
%! description {Une boule posée sur un plan, vue de tous les côtés}
%! etat a=0
%! derive a=24
%! depart
\begin{scope}[3d view={\az+\a}{\el}]
\filldraw[fill=blue!12,draw=blue,line width=2pt] (-1.9,-1.9,0) -- (1.9,-1.9,0) -- (1.9,1.9,0) -- (-1.9,1.9,0) -- cycle;
\filldraw[fill=violet!25,draw=violet,line width=2pt] (-1.5,-1,0) -- (1.3,-1.2,0) -- (.6,1.5,0) -- cycle;
\end{scope}
\begin{scope}[3d view={\az+\a}{\el}]
\solide[rayon=1.35,centre={(0,0,1.35)},fill=orange!22,fill opacity=.8,meridiens=5,paralleles=3,style reseau={draw=orange!75,line width=1.1pt},cachees=none]{sphere}
\fill[orange] (0,0,0) circle (3.4pt);
\end{scope}
```

=== outils
## Choisir le bon outil

Au baccalauréat, un exercice de géométrie enchaîne presque toujours les mêmes questions. Chacune a son outil.

Reliez chaque question à l’outil qui convient.

```tikz outils
%! vue -.25:9.2 -.4:4.5
%! description {Quatre questions à relier à quatre outils}
%! prise A = (1.6,3.9) 3.2x.95 {Plan $(ABC)$}
%! prise B = (1.6,2.7) 3.2x.95 {Tangence}
%! prise C = (1.6,1.5) 3.2x.95 {Contact}
%! prise D = (1.6,.3) 3.2x.95 {Angle droit}
%! cible K = (6.7,3.9) 4.6x.95 {Distance et $R$}
%! cible L = (6.7,2.7) 4.6x.95 {Produit scalaire}
%! cible N = (6.7,1.5) 4.6x.95 {Produit vectoriel}
%! cible P = (6.7,.3) 4.6x.95 {Droite et $\vec n$}
%! verifie {Vérifier} si \A*\B*\C*\D>0
%! mission {Quatre bons outils} : \A==3 && \B==1 && \C==4 && \D==2
%! conseil {Le plan $(ABC)$ demande un vecteur normal.} si \A!=3
%! conseil {Un plan est tangent quand $d=R$.} si \B!=1
%! conseil {Le contact est le projeté du centre sur le plan.} si \C!=4
```

=== plan
## Le plan et le triangle

**Énoncé.** On donne $A(1\,;0\,;1)$, $B(0\,;1\,;1)$ et $C(1\,;1\,;-1)$, ainsi que la sphère $(S)$ : $x^2+y^2+z^2-4x-4y-8z+15=0$.

- $\overrightarrow{AB}\,(-1\,;1\,;0)$ et $\overrightarrow{AC}$ [[$(0\,;1\,;-2)$|$(2\,;1\,;0)$::Il faut soustraire.|$(0\,;-1\,;2)$]].
- $\overrightarrow{AB}\wedge\overrightarrow{AC}$ a pour coordonnées [[$(-2\,;-2\,;-1)$|$(-2\,;2\,;-1)$::La deuxième coordonnée est $0\times0-(-1)\times(-2)$.|$(0\,;1\,;0)$]].
- L’aire du triangle $ABC$ vaut $\dfrac12\sqrt{4+4+1}=$ [[=1.5]].
- On choisit $\vec n(2\,;2\,;1)$. Le plan $(ABC)$ a pour équation $2x+2y+z+d=0$, avec $d=$ [[=-3]].

```tikz triangle
%! rotation az=86 el=16 autour (.7,.7,.4)
%! vue -2.6:2.6 -2.2:2.2
%! description {Le triangle ABC et son vecteur normal}
\begin{scope}[3d view={\az}{\el}]
\draw[gray,->] (0,0,0) -- (2.1,0,0) node[right] {$x$}; \draw[gray,->] (0,0,0) -- (0,2.1,0) node[right] {$y$}; \draw[gray,->] (0,0,0) -- (0,0,2.1) node[left] {$z$};
\filldraw[fill=blue!30,fill opacity=.65,draw=blue,line width=2.4pt,line join=round] (1,0,1) -- (0,1,1) -- (1,1,-1) -- cycle;
\draw[->,orange,line width=3pt] (.667,.667,.333) -- (1.867,1.867,.933);
\coordinate (A) at (1,0,1); \coordinate (B) at (0,1,1); \coordinate (C) at (1,1,-1); \coordinate (N) at (1.867,1.867,.933);
\end{scope}
\foreach \n/\p in {A/left,B/above,C/below} { \fill[blue] (\n) circle (.08); \node[blue,\p=4pt] at (\n) {$\n$}; }
\node[orange,right=3pt] at (N) {$\vec n$};
```

=== contact
## La sphère et le point de contact

- On complète les carrés : $(x-2)^2+(y-2)^2+(z-4)^2=$ [[=9]].
- Le centre est $\Omega$ [[$(2\,;2\,;4)$|$(-2\,;-2\,;-4)$|$(4\,;4\,;8)$]] et le rayon [[=3]].
- $d(\Omega,(ABC))=\dfrac{\lvert4+4+4-3\rvert}{3}=$ [[=3]]. Le plan $(ABC)$ est donc [[tangent à $(S)$|sécant avec $(S)$|extérieur à $(S)$]].

La droite $(\Delta)$ passe par $\Omega$ et suit $\vec n$ : $x=2+2t$, $y=2+2t$, $z=4+t$.

- Dans l’équation du plan : $9+9t=0$, donc $t=$ [[=-1]].
- Le point de contact est $H$ [[$(0\,;0\,;3)$|$(4\,;4\,;5)$::Ce point correspond à $t=1$.|$(1\,;1\,;1)$]].

Faites glisser $M$ sur $(\Delta)$. Un autre point de la droite est aussi sur la sphère.

```tikz contact
%! rotation az=80 el=14 autour (1.7,1.7,2.5)
%! vue -5:5 -4.75:4.75
%! description {Une sphère tangente à un plan et un point mobile sur la perpendiculaire}
%! point M = (.5) dans -1.5:1.5 pas .5 couleur orange espace {2+2*\t}{2+2*\t}{4+\t}
%! montre M -- (-2.4,-1.2)
%! affiche {$t=\num{\Mt}$ \quad $M\,(\num{\Mx}\,;\,\num{\My}\,;\,\num{\Mz})$}
%! mission {$M$ au point de contact} : \Mt==-1
%! mission {$M$ à l’autre bout du diamètre} : \Mt==1
\begin{scope}[3d view={\az}{\el}]
\filldraw[fill=blue!20,fill opacity=.8,draw=blue,line width=1.8pt] (2.88,-.52,-1.71) -- (-.52,2.88,-1.71) -- (-2.5,.9,6.2) -- (.9,-2.5,6.2) -- cycle;
\filldraw[fill=blue!45,fill opacity=.7,draw=blue,line width=1.8pt] (1,0,1) -- (0,1,1) -- (1,1,-1) -- cycle;
\solide[rayon=3,centre={(2,2,4)},fill=orange!14,fill opacity=.45,cachees=none]{sphere}
\draw[violet,line width=2pt] (-1.4,-1.4,2.3) -- (5.4,5.4,5.7);
\coordinate (O) at (2,2,4); \coordinate (H) at (0,0,3); \coordinate (M) at (\Mx,\My,\Mz);
\end{scope}
\fill (O) circle (.12) (H) circle (.12); \node[below right=2pt] at (O) {$\Omega$}; \node[above left=3pt] at (H) {$H$};
```

=== section
## Un second plan

Le plan $(Q)$ a pour équation $z=2$.

- $d(\Omega,(Q))=\lvert4-2\rvert=$ [[=2]], et $2<3$. Donc $(Q)$ coupe $(S)$ suivant un cercle.
- Son rayon est [[$\sqrt5$|$1$::$r^2=9-4$.|$\sqrt{13}$]].
- Son centre est [[$(2\,;2\,;2)$|$(2\,;2\,;4)$::C’est le centre de la sphère.|$(0\,;0\,;2)$]].

Une dernière question : les plans $(ABC)$ et $(Q)$ sont-ils perpendiculaires ? On calcule $\vec n\cdot\vec k=$ [[=1]]. La réponse est [[non|oui]].

```tikz section
%! rotation az=40 el=16 autour (2,2,3.7)
%! vue -4.3:4.3 -3.8:3.8
%! description {Une sphère coupée par un plan horizontal}
%! curseur h = 2 [1:4:1] {Plan $z=h{}$}
%! calcule k = 9-(4-\h)^2
%! affiche {$r^2=9-(4-\num{\h})^2=\num{\k}$}
%! mission {Un cercle de rayon $\sqrt8$} : \h==3
%! mission {Un seul point} : \h==1
%! mission {Le plus grand cercle} : \h==4
\pgfmathsetmacro{\r}{sqrt(\k)}
\begin{scope}[3d view={\az}{\el}]
\solide[rayon=3,centre={(2,2,4)},fill=orange!14,fill opacity=.5,cachees=none]{sphere}
\filldraw[fill=gray!25,fill opacity=.4,draw=gray,line width=1.4pt] (-.9,-.9,\h) -- (4.9,-.9,\h) -- (4.9,4.9,\h) -- (-.9,4.9,\h) -- cycle;
\ifnum\k>0 \filldraw[fill=blue!35,fill opacity=.45,draw=blue,line width=2.6pt] (2,2,\h) circle (\r); \fi
\ifnum\h<4 \draw[violet,line width=2.6pt] (2,2,4) -- (2,2,\h); \fi
\coordinate (O) at (2,2,4); \coordinate (I) at (2,2,\h);
\end{scope}
\fill (O) circle (.1); \fill[blue] (I) circle (.1); \node[above=4pt] at (O) {$\Omega$};
```

=== exercices
## À vous de jouer

Autre sphère, mêmes gestes. On donne $(S')$ : $x^2+y^2+z^2-2x-8=0$ et le plan $(P):x+2y+2z+8=0$.

- Le centre de $(S')$ est $\Omega'(1\,;0\,;0)$ et son rayon est [[=3]].
- $d(\Omega',(P))=\dfrac{\lvert1+8\rvert}{3}=$ [[=3]], donc $(P)$ est tangent à $(S')$.
- La droite passant par $\Omega'$ et dirigée par $\vec n(1\,;2\,;2)$ rencontre $(P)$ pour $t=$ [[=-1]].
- Le point de contact est [[$(0\,;-2\,;-2)$|$(2\,;2\,;2)$|$(1\,;0\,;0)$]].

=== bilan
## Plan de travail

| Question | Outil |
| Équation de $(ABC)$ | $\overrightarrow{AB}\wedge\overrightarrow{AC}$, puis un point |
| Aire de $ABC$ | $\dfrac12\lVert\overrightarrow{AB}\wedge\overrightarrow{AC}\rVert$ |
| Centre et rayon | Compléter les carrés |
| Position du plan | Comparer $d$ et $R$ |
| Contact, centre du cercle | Droite passant par $\Omega$, dirigée par $\vec n$ |
| Rayon du cercle | $r=\sqrt{R^2-d^2}$ |

Vérifiez toujours qu’un point trouvé satisfait l’équation du plan **et** celle de la sphère.
