import { ALGEBRE } from './exemples-algebre.js';
import { ANALYSE } from './exemples-analyse.js';
import { DIFFERENTIELLE } from './exemples-differentielle.js';
import { SECTIONS } from './exemples-espace.js';
import { AVANCES } from './exemples-avances.js';
import { LOGO } from './exemples-logo.js';
import { LATEX } from './exemples-latex.js';
/* Galerie : chaque figure est un texte TikZ. Les lignes « %! » la rendent interactive. */
const r = String.raw;
export const EXEMPLES = [
{ id: 'angle-inscrit', groupe: 'Géométrie', titre: 'Angle inscrit et angle au centre', code: r`%! description {Un point M se déplace sur un cercle. L'angle inscrit vaut la moitié de l'angle au centre.}
%! point M = (-1,2) sur cercle (0,0) 2.5
%! point B = (2,-1.5) sur cercle (0,0) 2.5
%! calcule a = mod(atan2(\By,\Bx)-200+720,360)
%! affiche {Angle au centre : $\a^\circ$ \quad Angle inscrit : $\pgfmathprintnumber{\a/2}^\circ$}
%! mission {Obtenez un angle inscrit droit.} : abs(\a-180)<1.5
\coordinate (O) at (0,0);
\coordinate (A) at (200:2.5);
\draw[thick] (O) circle (2.5);
\pic[draw=gray,fill=gray!20,angle radius=8mm] {angle=A--O--B};
\pic[draw=blue,fill=blue!20,angle radius=9mm] {angle=A--M--B};
\draw[gray] (A) -- (O) -- (B);
\draw[blue,thick] (A) -- (M) -- (B);
\fill (O) circle (1.4pt) node[above right] {$O$} (A) circle (1.8pt) node[left] {$A$};
\node at ($(O)!1.13!(M)$) {$M$};
\node at ($(O)!1.13!(B)$) {$B$};` },
{ id: 'inversion', groupe: 'Géométrie', titre: 'Intersection d’une droite et d’un cercle', code: r`%! point P = (-3,1) dans -4:4 -3:3
%! curseur m = 0.3 [-2:2:0.1] {$m$}
%! curseur R = 2 [0.5:3:0.1] {$R$}
%! vue -4.5:4.5 -3.3:3.3
\draw[help lines] (-4.5,-3.3) grid (4.5,3.3);
\draw[->] (-4.4,0) -- (4.4,0) node[below left] {$x$};
\draw[->] (0,-3.2) -- (0,3.2) node[below right] {$y$};
\draw[thick,name path=C] (0,0) circle (\R);
\path[name path=D] ($(P)+(-9,-9*\m)$) -- ($(P)+(9,9*\m)$);
\draw[blue,thick] ($(P)+(-9,-9*\m)$) -- ($(P)+(9,9*\m)$);
\begin{scope}[name intersections={of=C and D,total=\n}]
  \ifnum \n>0
    \foreach \i in {1,...,\n} \filldraw[fill=white,draw=blue,thick] (intersection-\i) circle (2.4pt) node[above right] {$I_{\i}$};
  \fi
  \node[fill=white,inner sep=3pt,rounded corners=2pt] at (2.6,2.8) {\n{} point(s) commun(s)};
\end{scope}
\node[below] at (P) {$P$};` },
{ id: 'racines', groupe: 'Géométrie', titre: 'Racines n-ièmes de l’unité', code: r`%! curseur n = 5 [2:12:1] {$n$}
%! curseur k = 1 [1:11:1] {$k$}
%! bascule e = 1 {Polygone étoilé}
%! vue -3.3:3.3 -3:3
\draw[->] (-3.1,0) -- (3.1,0) node[below left] {Re};
\draw[->] (0,-2.8) -- (0,2.8) node[below right] {Im};
\draw[gray] (0,0) circle (2.3);
\foreach \j in {1,...,\n} \draw[blue!35,opacity={\e>0 ? 1 : 0}] ({360*\j/\n}:2.3) -- ({360*(\j+\k)/\n}:2.3);
\foreach \j in {1,...,\n} \draw[thin,gray!60] (0,0) -- ({360*\j/\n}:2.3);
\foreach \j in {1,...,\n} \fill[blue] ({360*\j/\n}:2.3) circle (2.2pt);
\draw[->,thick] (0,0) -- ({360*\k/\n}:2.3);
\draw[->,gray,thick] (.6,0) arc (0:{360*\k/\n}:.6);
\node at ({360*\k/\n}:2.72) {$z_{\k}$};` },
{ id: 'cycloide', groupe: 'Géométrie', titre: 'Cycloïde : une roue qui avance', code: r`%! vue -1.2:13.8 -1.3:3
%! curseur d = 1 [0.2:1.4:0.1] {$d$}
%! boucle 12.566
%! vitesse 2
%! trace (\t-\d*sin(deg(\t)),1-\d*cos(deg(\t))) [blue,thick]
\draw (-.6,0) -- (13.2,0);
\foreach \x/\l in {0/0,6.2832/2\pi,12.5664/4\pi} \draw (\x,.08) -- (\x,-.08) node[below] {$\l$};
\filldraw[fill=gray!12,draw=black,thick] (\t,1) circle (1);
\foreach \a in {0,60,...,300} \draw[gray] (\t,1) -- ++({\a-deg(\t)}:1);
\draw[blue,thick] (\t,1) -- ({\t-\d*sin(deg(\t))},{1-\d*cos(deg(\t))});
\fill[blue] ({\t-\d*sin(deg(\t))},{1-\d*cos(deg(\t))}) circle (2.6pt);
\fill (\t,1) circle (1.4pt);` },

{ id: 'translation', groupe: 'Nombres complexes', titre: 'Translation : z′ = z + b', code: r`%! vue -5:6 -3.5:4.5
%! point U = (4,2) dans -5:6 -3:4 pas 0.5
%! calcule p = -3+\Ux
%! calcule q = -1+\Uy
%! affiche {$z'=z+b$ \quad avec \quad $\mathrm{Re}(b)=\Ux$ \quad $\mathrm{Im}(b)=\Uy$}
%! affiche {$\mathrm{Re}(z_{A'})=\p$ \quad $\mathrm{Im}(z_{A'})=\q$}
%! mission {Amenez $A'$ sur l'origine.} : abs(\p)+abs(\q)<0.05
%! mission {Choisissez $b$ imaginaire pur, non nul.} : abs(\Ux)<0.05 && abs(\Uy)>0.4
\draw[help lines] (-5,-3) grid (6,4);
\draw[->] (-5,0) -- (6,0) node[below left] {Re};
\draw[->] (0,-3.4) -- (0,4.4) node[below right] {Im};
\coordinate (O) at (0,0);
\coordinate (A) at (-3,-1);
\coordinate (B) at (-1,-1);
\coordinate (C) at (-2.5,1);
% z' = z + b
\coordinate (A') at ($(A)+(U)$);
\coordinate (B') at ($(B)+(U)$);
\coordinate (C') at ($(C)+(U)$);
\filldraw[fill=gray!20,draw=black,thick] (A) -- (B) -- (C) -- cycle;
\filldraw[fill=blue!15,draw=blue,thick] (A') -- (B') -- (C') -- cycle;
\foreach \s in {A,B,C} \draw[->,gray,dashed] (\s) -- (\s');
\draw[->,blue,very thick] (O) -- (U) node[above right] {$b$};
\node[below left] at (A) {$A$};
\node[below right] at (B) {$B$};
\node[above left] at (C) {$C$};
\node[below left,blue] at (A') {$A'$};
\node[below right,blue] at (B') {$B'$};
\node[above,blue] at (C') {$C'$};` },

{ id: 'rotation', groupe: 'Nombres complexes', titre: 'Rotation de centre Ω', code: r`%! vue -6:6 -5:5
%! curseur a = 60 [-180:180:5] {$\theta$ (degrés)}
%! point W = (1,0) dans -2:2 -2:2 pas 0.5
%! point A = (3,1) dans -4:4 -3:3 pas 0.5
%! calcule p = \Wx+(\Ax-\Wx)*cos(\a)-(\Ay-\Wy)*sin(\a)
%! calcule q = \Wy+(\Ax-\Wx)*sin(\a)+(\Ay-\Wy)*cos(\a)
%! affiche {$z'-\omega=e^{i\theta}(z-\omega)$}
%! affiche {$\mathrm{Re}(z_{A'})=\p$ \quad $\mathrm{Im}(z_{A'})=\q$}
%! bouton {Quart de tour} : a=90
%! mission {Réglez la figure pour que $z'=iz$.} : abs(\Wx)+abs(\Wy)<0.05 && abs(\a-90)<0.5
%! mission {Obtenez la symétrie de centre $\Omega$.} : abs(abs(\a)-180)<0.5
\draw[help lines] (-6,-4) grid (6,4);
\draw[->] (-6,0) -- (6,0) node[below left] {Re};
\draw[->] (0,-4.9) -- (0,4.9) node[below right] {Im};
\coordinate (B) at ($(A)+(1.5,.5)$);
\coordinate (C) at ($(A)+(.5,1.5)$);
% rotation de centre W et d'angle \a
\coordinate (A') at ($(W)!1!\a:(A)$);
\coordinate (B') at ($(W)!1!\a:(B)$);
\coordinate (C') at ($(W)!1!\a:(C)$);
\filldraw[fill=gray!20,draw=black,thick] (A) -- (B) -- (C) -- cycle;
\filldraw[fill=blue!15,draw=blue,thick] (A') -- (B') -- (C') -- cycle;
\pgfmathsetmacro{\d}{veclen(\Ax-\Wx,\Ay-\Wy)}
\pgfmathsetmacro{\e}{atan2(\Ay-\Wy,\Ax-\Wx)}
\draw[gray,dashed] (W) -- (A);
\draw[blue,dashed] (W) -- (A');
\draw[gray,dotted] (W) circle (\d);
\draw[->,blue,thick] ($(W)+(\e:.8)$) arc (\e:{\e+\a}:.8);
\node[blue] at ($(W)+({\e+\a/2}:1.15)$) {$\theta$};
\node[below] at (W) {$\Omega$};
\node[below right] at (A) {$A$};
\node[right] at (B) {$B$};
\node[above] at (C) {$C$};
\node[below left,blue] at (A') {$A'$};
\node[above right,blue] at (B') {$B'$};
\node[above left,blue] at (C') {$C'$};` },

{ id: 'homothetie', groupe: 'Nombres complexes', titre: 'Homothétie de centre Ω', code: r`%! vue -6:6 -5:5
%! curseur k = 2 [-1.5:2:0.25] {$k$}
%! point W = (-2,-1) dans -4:4 -3:3 pas 0.5
%! calcule p = \Wx+\k*(-1-\Wx)
%! calcule q = \Wy+\k*(0-\Wy)
%! calcule s = (\k)^2
%! affiche {$z'-\omega=k\,(z-\omega)$}
%! affiche {$\mathrm{Re}(z_{A'})=\p$ \quad $\mathrm{Im}(z_{A'})=\q$}
%! affiche {$k=0$ : ce n'est plus une homothétie.} si abs(\k)<0.01
%! affiche {Aire de $A'B'C'$ $=\s\times$ aire de $ABC$}
%! mission {Obtenez la symétrie de centre $\Omega$.} : abs(\k+1)<0.01
%! mission {Obtenez une aire 4 fois plus petite.} : abs(\s-0.25)<0.01
\draw[help lines] (-6,-4) grid (6,4);
\draw[->] (-6,0) -- (6,0) node[below left] {Re};
\draw[->] (0,-4.9) -- (0,4.9) node[below right] {Im};
\coordinate (A) at (-1,0);
\coordinate (B) at (.5,.5);
\coordinate (C) at (-1,1.5);
% homothétie de centre W et de rapport \k
\coordinate (A') at ($(W)!\k!(A)$);
\coordinate (B') at ($(W)!\k!(B)$);
\coordinate (C') at ($(W)!\k!(C)$);
\foreach \s in {A,B,C} {
  \draw[gray,dashed] (W) -- (\s);
  \draw[gray,dashed] (W) -- (\s');
}
\filldraw[fill=gray!20,draw=black,thick] (A) -- (B) -- (C) -- cycle;
\filldraw[fill=blue!15,draw=blue,thick] (A') -- (B') -- (C') -- cycle;
\node[below left] at (W) {$\Omega$};
\node[below] at (A) {$A$};
\node[right] at (B) {$B$};
\node[above left] at (C) {$C$};
\node[below,blue] at (A') {$A'$};
\node[right,blue] at (B') {$B'$};
\node[above left,blue] at (C') {$C'$};` },

{ id: 'tangente', groupe: 'Fonctions', titre: 'Tangente et nombre dérivé', code: r`%! vue -3.6:3.6 -2.6:3.6
%! point M = (-1,1) sur courbe {(\x)^3/4-\x} dans -3:3
%! calcule s = 3*(\Mx)^2/4-1
%! affiche {$f'(\Mx)=\s$}
%! mission {Trouvez une tangente horizontale.} : abs(\s)<0.06
%! mission {Trouvez une tangente de pente 1.} : abs(\s-1)<0.06
\draw[help lines] (-3.6,-2.6) grid (3.6,3.6);
\draw[->] (-3.5,0) -- (3.5,0) node[below left] {$x$};
\draw[->] (0,-2.5) -- (0,3.5) node[below right] {$y$};
\begin{scope}
  \clip (-3.6,-2.6) rectangle (3.6,3.6);
  \draw[thick,domain=-3.2:3.2,samples=90] plot (\x,{(\x)^3/4-\x});
  \draw[blue,thick] ({\Mx-4},{\My-4*\s}) -- ({\Mx+4},{\My+4*\s});
\end{scope}
\draw[dashed,gray] (\Mx,0) -- (M) -- (0,\My);
\node[above left] at (M) {$M$};` },
{ id: 'riemann', groupe: 'Fonctions', titre: 'Intégrale et sommes de Riemann', code: r`%! curseur n = 6 [1:60:1] {$n$}
%! choix c = 1 {à gauche, au milieu, à droite}
%! calcule h = 3/\n
%! affiche {Aire exacte : $\int_0^3 f(x)\,dx = 7{,}5$}
\begin{scope}[x=2.6cm,y=1.1cm]
  \foreach \i in {1,...,\n} {
    \pgfmathsetmacro{\a}{(\i-1)*\h}
    \pgfmathsetmacro{\m}{\a+(\c-1)*\h/2}
    \pgfmathsetmacro{\y}{(\m)^2/2-\m/3+1.5}
    \filldraw[fill=blue!18,draw=blue,thin] (\a,0) rectangle ({\a+\h},\y);
  }
  \draw[->] (-.4,0) -- (3.6,0) node[below left] {$x$};
  \draw[->] (0,-.4) -- (0,5.6) node[below right] {$y$};
  \foreach \x in {1,2,3} \draw (\x,2pt) -- (\x,-2pt) node[below] {$\x$};
  \foreach \y in {1,...,5} \draw (2pt,\y) -- (-2pt,\y) node[left] {$\y$};
  \draw[very thick,domain=-.3:3.2,samples=80] plot (\x,{(\x)^2/2-\x/3+1.5}) node[left=3pt] {$\mathcal C_f$};
\end{scope}` },
{ id: 'escalier', groupe: 'Fonctions', titre: 'Suite récurrente en escalier', code: r`%! curseur u = 0.5 [0:5.5:0.1] {$u_0$}
%! curseur n = 6 [1:20:1] {$n$}
%! vue -0.6:6.2 -0.6:4.6
%! mission {Partez d'au-dessus de la limite.} : \u>3.2
\draw[->] (-.4,0) -- (6,0) node[below left] {$x$};
\draw[->] (0,-.4) -- (0,4.4) node[below right] {$y$};
\draw[gray] (0,0) -- (4.4,4.4) node[pos=.95,right] {$y=x$};
\draw[thick,domain=0:5.8,samples=100] plot (\x,{sqrt(2*\x+3)});
\node[above left] at (5.8,2.55) {$y=\sqrt{2x+3}$};
\foreach \k [remember=\v as \w (initially \u)] in {1,...,\n} {
  \pgfmathsetmacro{\v}{sqrt(2*\w+3)}
  \draw[blue] (\w,{\k==1 ? 0 : \w}) -- (\w,\v) -- (\v,\v);
  \draw[dotted,gray] (\v,\v) -- (\v,0);
}
\fill[blue] (\u,0) circle (2.2pt) node[below] {$u_0$};
\draw[dashed] (3,3) -- (3,0) node[below] {$3$};` },
{ id: 'variations', groupe: 'Fonctions', titre: 'Tableau de variations', code: r`\tkzTabInit[lgt=2.6,espcl=2.6]{$x$/.8,$f'(x)$/.8,$f(x)$/2}{$-\infty$,$-1$,$0$,$1$,$+\infty$}
\tkzTabLine{,+,z,-,d,-,z,+,}
\tkzTabVar{-/$-\infty$,+/$-2$,-D+/$-\infty$/$+\infty$,-/$2$,+/$+\infty$}` },
{ id: 'champ', groupe: 'Fonctions', titre: 'Équation différentielle y′ = ay + b', code: r`%! vue -0.4:6.4 -2.6:3.2
%! curseur a = -0.8 [-1.5:0.6:0.1] {$a$}
%! curseur b = 0.8 [-2:2:0.1] {$b$}
%! point M = (0,-2) dans 0:3 -2.4:3
%! affiche {Solution passant par $M$ : $y'=\a\,y+\b$}
\foreach \x in {.25,.75,...,6} \foreach \y in {-2.25,-1.75,...,2.8} {
  \pgfmathsetmacro{\p}{atan(\a*\y+\b)}
  \draw[gray!70,thin] (\x,\y) ++({\p}:-.16) -- ++({\p}:.32);
}
\draw[->] (-.3,0) -- (6.3,0) node[below left] {$t$};
\draw[->] (0,-2.5) -- (0,3.1) node[below right] {$y$};
\begin{scope}
  \clip (0,-2.55) rectangle (6.2,3.1);
  \draw[blue,very thick,domain=0:6.2,samples=90] plot (\x,{abs(\a)<.01 ? \My+\b*(\x-\Mx) : (\My+\b/\a)*exp(\a*(\x-\Mx))-\b/\a});
  \draw[dashed] (0,{abs(\a)<.01 ? 9 : -\b/\a}) -- (6.2,{abs(\a)<.01 ? 9 : -\b/\a});
\end{scope}
\node[above left] at (M) {$M$};` },
{ id: 'cercle-trigo', groupe: 'Fonctions', titre: 'Du cercle à la sinusoïde', code: r`%! vue -1.5:8.2 -1.6:1.6
%! curseur w = 1 [1:4:1] {$\omega$}
%! boucle 6.2832
%! trace (1.6+\t,sin(deg(\w*\t))) [blue,very thick]
\draw[gray] (0,0) circle (1);
\draw[->] (-1.4,0) -- (1.35,0);
\draw[->] (0,-1.4) -- (0,1.45);
\draw[->] (1.6,0) -- (8.1,0) node[above left] {$t$};
\draw[->] (1.6,-1.4) -- (1.6,1.45);
\foreach \k/\l in {1.5708/\frac{\pi}{2},3.1416/\pi,4.7124/\frac{3\pi}{2},6.2832/2\pi} \draw (1.6+\k,.06) -- (1.6+\k,-.06) node[below] {$\l$};
\coordinate (M) at ({deg(\w*\t)}:1);
\draw[thick] (0,0) -- (M);
\draw[blue,thick] (M |- 0,0) -- (M);
\draw[dashed,gray] (M) -- (1.6+\t,{sin(deg(\w*\t))});
\fill[blue] (M) circle (2.4pt) (1.6+\t,{sin(deg(\w*\t))}) circle (2.4pt);` },
{ id: 'aire', groupe: 'Fonctions', titre: 'Aire entre deux courbes', code: r`%! curseur a = 0 [-1:1.5:0.1] {$a$}
%! curseur b = 2 [1.6:3:0.1] {$b$}
\begin{axis}[axis lines=middle,xmin=-1.6,xmax=3.6,ymin=-1.4,ymax=5.6,width=11cm,height=8cm,xlabel=$x$,ylabel=$y$,grid=major,xtick distance=1,ytick distance=1,legend pos=south east]
  \addplot[blue,thick,domain=-1.4:3.2,samples=80,name path=F]{4-(x-1)^2/1};
  \addplot[thick,domain=-1.4:3.4,samples=2,name path=G]{x/2};
  \addplot[blue!18] fill between[of=F and G,soft clip={domain=\a:\b}];
  \legend{$f$,$g$}
  \draw[dashed,gray] (\a,0) -- (\a,{4-(\a-1)^2});
  \draw[dashed,gray] (\b,0) -- (\b,{4-(\b-1)^2});
\end{axis}` },

{ id: 'continuite-uniforme', groupe: 'Fonctions', titre: 'Continuité uniforme : la fenêtre ε–δ', code: r`%! vue -0.9:6.8 -3.9:5.1
%! choix m = 1 {$f(x)=\sqrt{x}$, $f(x)=1/x$}
%! curseur e = 0.5 [0.3:0.8:0.1] {$\varepsilon$}
%! curseur d = 0.5 [0.05:1:0.05] {$\delta$}
%! point A = (2.5,0) sur axe x dans 0:6 -1:1
%! calcule a = max(\Ax,0.25*(\m-1))
%! calcule h = \m<1.5 ? sqrt(\a) : 1/\a
%! calcule g = \m<1.5 ? 2*\e*sqrt(\a)+(sqrt(\a)<\e ? (\e)^2 : -(\e)^2) : \e*(\a)^2/(1+\e*\a)
%! affiche {En $a=\a$, ce $\delta$ convient.} si \d<=\g+0.000001
%! affiche {En $a=\a$, $\delta$ est trop grand : la courbe sort par le haut ou par le bas.} si \d>\g+0.000001
%! mission {Avec $\sqrt{x}$, trouvez un $\delta$ qui convient pour tous les $a$.} : \m<1.5 && \d<=(\e)^2+0.000001
%! mission {Avec $1/x$ et $\delta=0{,}05$, trouvez un $a$ où la courbe sort.} : \m>1.5 && \d<0.06 && \d>\g+0.000001
\ifnum\m=1
  \tikzset{declare function={f(\x)=sqrt(max(\x,0));}}
\else
  \tikzset{declare function={f(\x)=1/max(\x,0.15);}}
\fi
% la courbe et la fenêtre de largeur 2 delta, de hauteur 2 epsilon
\begin{scope}
  \clip (-.8,-.35) rectangle (6.7,5);
  \fill[gray!15] ({\a-\d},{\h-\e}) rectangle ({\a+\d},{\h+\e});
  \draw[->] (-.3,0) -- (6.6,0) node[above left] {$x$};
  \draw[->] (0,-.3) -- (0,5) node[below right] {$y$};
  \ifnum\m=1
    \draw[thick,domain=0:6,samples=200] plot (\x,{f(\x)});
  \else
    \draw[thick,domain=.2:6,samples=200] plot (\x,{f(\x)});
  \fi
  \draw[blue,line width=2pt,domain={max(\a-\d,0.2*(\m-1))}:{min(\a+\d,6)},samples=100] plot (\x,{f(\x)});
  \draw[blue] ({\a-\d},{\h-\e}) rectangle ({\a+\d},{\h+\e});
  \draw[gray,dashed] (\a,0) -- (\a,\h) -- (0,\h);
  \fill (\a,\h) circle (1.8pt);
  \draw[<->,gray] ({\a+\d+.15},\h) -- ({\a+\d+.15},{\h+\e}) node[midway,right] {$\varepsilon$};
\end{scope}
\node[below] at (\a,-.1) {$a$};
% le plus grand delta possible en chaque point a
\begin{scope}[shift={(0,-3.4)}]
  \draw[->] (-.3,0) -- (6.6,0) node[above left] {$a$};
  \draw[->] (0,-.3) -- (0,2.3) node[right] {plus grand $\delta$ possible en $a$};
  \clip (-.8,-.35) rectangle (6.7,2);
  \ifnum\m=1
    \draw[thick,domain=0:{\e*\e},samples=30] plot (\x,{2*\e*f(\x)+\e*\e});
    \draw[thick,domain={\e*\e}:6,samples=120] plot (\x,{2*\e*f(\x)-\e*\e});
  \else
    \draw[thick,domain=.01:6,samples=120] plot (\x,{\e*\x*\x/(1+\e*\x)});
  \fi
  \draw[blue,thick] (0,\d) -- (6.4,\d);
  \node[blue,left] at (0,\d) {$\delta$};
  \draw[gray,dashed] (\a,0) -- (\a,\g);
  \fill (\a,\g) circle (1.8pt);
\end{scope}` },

{ id: 'arbre', groupe: 'Probabilités', titre: 'Arbre pondéré', code: r`%! curseur p = 0.3 [0:1:0.05] {$P(A)$}
%! curseur q = 0.8 [0:1:0.05] {$P_A(B)$}
%! curseur r = 0.1 [0:1:0.05] {$P_{\bar A}(B)$}
%! affiche {$P(B)=\pgfmathprintnumber[precision=3]{\p*\q+(1-\p)*\r}$}
\tikzset{level 1/.style={sibling distance=2.6cm},level 2/.style={sibling distance=1.2cm},prob/.style={midway,fill=white,inner sep=2pt,font=\small}}
\node[circle,fill,inner sep=1.4pt] {} [grow=right,level distance=3cm]
  child {node {$\bar A$}
    child {node {$\bar B$} edge from parent node[prob] {$\pgfmathprintnumber{1-\r}$}}
    child {node {$B$} edge from parent node[prob] {$\r$}}
    edge from parent node[prob] {$\pgfmathprintnumber{1-\p}$}}
  child {node {$A$}
    child {node {$\bar B$} edge from parent node[prob] {$\pgfmathprintnumber{1-\q}$}}
    child {node {$B$} edge from parent node[prob] {$\q$}}
    edge from parent node[prob] {$\p$}};` },
{ id: 'binomiale', groupe: 'Probabilités', titre: 'Loi binomiale', code: r`%! curseur n = 12 [1:20:1] {$n$}
%! curseur p = 0.4 [0.05:0.95:0.05] {$p$}
%! affiche {$E(X)=\pgfmathprintnumber{\n*\p}$ \quad $\sigma(X)=\pgfmathprintnumber{sqrt(\n*\p*(1-\p))}$}
\begin{scope}[x=.5cm,y=9cm]
  \foreach \v in {.1,.2,...,.5} \draw[gray!35,very thin] (-1,\v) -- (21,\v);
  \foreach \v in {0,.1,.2,.3,.4,.5} \node[left,font=\small] at (-1,\v) {$\pgfmathprintnumber{\v}$};
  \foreach \k [remember=\z as \y (initially {(1-\p)^\n})] in {0,...,\n} {
    \filldraw[fill=blue!25,draw=blue] ({\k-.4},0) rectangle ({\k+.4},{\y});
    \pgfmathsetmacro{\z}{\y*(\n-\k)/(\k+1)*\p/(1-\p)}
  }
  \draw[->] (-1,0) -- (21.6,0) node[below left] {$k$};
  \draw[->] (-1,0) -- (-1,.58) node[right] {$P(X=k)$};
  \foreach \k in {0,2,...,20} \node[below,font=\small] at (\k,0) {$\k$};
  \draw[dashed,thick] ({\n*\p},0) -- ({\n*\p},.54) node[right] {$E(X)$};
\end{scope}` },
{ id: 'monte-carlo', groupe: 'Probabilités', titre: 'Estimer π au hasard', code: r`%! vue -0.1:1.1 -0.1:1.1
%! etat n=0, s=0, x=2, y=2
%! chaque 0.01 : x=rnd, y=rnd, n=\n+1, s=\s+((\x)^2+(\y)^2<1)
%! calcule e = \n<1 ? 0 : 4*(\s+((\x)^2+(\y)^2<1))/\n
%! affiche {$n=\n$ points \quad $\pi\approx\pgfmathprintnumber[precision=4]{\e}$} si \n>0
%! trace (\x,\y) [blue] points si \n>0 && (\x)^2+(\y)^2<1
%! trace (\x,\y) [gray] points si \n>0 && (\x)^2+(\y)^2>=1
%! fin \n>=4000
\draw[thick] (0,0) rectangle (1,1);
\draw[thick] (1,0) arc (0:90:1);
\foreach \v in {0,1} {\node[below] at (\v,0) {$\v$}; \node[left] at (0,\v) {$\v$};}` },

{ id: 'pendule', groupe: 'Physique', titre: 'Pendule et portrait de phase', code: r`%! vue -2.8:7.4 -2.9:2.5
%! curseur A = 70 [10:170:5] {$\theta_0$}
%! curseur f = 0.15 [0:1:0.05] {frottement}
%! bouton {Lâcher sans vitesse} : a=rad(\A), w=0
%! etat a=rad(\A), w=0
%! derive a=\w, w=-9.8/2*sin(deg(\a))-\f*\w
%! trace (4.8+\a*0.75,-0.2+\w*0.42) [blue] 6000
%! fin \t>60
\draw[thick] (-1,0) -- (1,0);
\fill[pattern=north east lines] (-1,0) rectangle (1,.18);
\coordinate (O) at (0,0);
\coordinate (P) at ({deg(\a)-90}:2);
\draw[dashed,gray] (O) -- (0,-2.5);
\draw[gray] (O) +(-150:2) arc (-150:-30:2);
\draw[thick] (O) -- (P);
\draw[->,blue,thick] (P) -- ++({deg(\a)}:{\w*.32});
\shade[ball color=blue] (P) circle (.19);
\draw[->] (2.7,-.2) -- (7.1,-.2) node[above left] {$\theta$};
\draw[->] (4.8,-2.6) -- (4.8,2.2) node[right] {$\dot\theta$};
\fill[blue] ({4.8+\a*.75},{-.2+\w*.42}) circle (2.4pt);` },
{ id: 'ressort', groupe: 'Physique', titre: 'Oscillateur amorti', code: r`%! vue -1.6:9.4 -2.9:2.6
%! curseur k = 12 [4:30:1] {$k$}
%! curseur m = 1 [0.3:3:0.1] {$m$}
%! curseur c = 0.4 [0:4:0.1] {$c$}
%! etat x=1.3, v=0
%! derive x=\v, v=(-\k*\x-\c*\v)/\m
%! trace (1.8+\t*0.7,\x) [blue,thick]
%! fin \t>10.4
%! affiche {Période propre : $T_0=\pgfmathprintnumber{2*pi*sqrt(\m/\k)}$ s}
\fill[pattern=north east lines] (-1.2,2.3) rectangle (.8,2.5);
\draw[thick] (-1.2,2.3) -- (.8,2.3);
\draw[thick,decorate,decoration={coil,aspect=.45,amplitude=5pt,segment length={(2-\x)/12*1cm},pre length=5pt,post length=5pt}] (-.2,2.3) -- (-.2,{\x+.3});
\filldraw[fill=blue!18,draw=black,thick,rounded corners=2pt] (-.65,{\x-.3}) rectangle (.25,{\x+.3});
\node at (-.2,\x) {$m$};
\draw[dashed,gray] (.25,\x) -- ({1.8+\t*.7},\x);
\draw[->] (1.8,0) -- (9.3,0) node[below left] {$t$};
\draw[->] (1.8,-2.2) -- (1.8,2.4) node[below right] {$x$};
\fill[blue] ({1.8+\t*.7},\x) circle (2.4pt);` },
{ id: 'projectile', groupe: 'Physique', titre: 'Tir et rebonds', code: r`%! vue -0.6:12 -1.3:6
%! curseur a = 60 [10:85:1] {$\alpha$}
%! curseur u = 9 [4:10.5:0.1] {$v_0$}
%! curseur r = 0.75 [0:1:0.05] {rebond}
%! etat x=0, y=0.01, p=\u*cos(\a), q=\u*sin(\a)
%! derive x=\p, y=\q, p=0, q=-9.8
%! evenement \y<0 : y=0, q=-\r*\q, p=0.96*\p
%! trace (\x,\y) [blue,thick]
%! fin \x>11.8 || \t>9
\draw[thick] (-.5,0) -- (11.9,0);
\foreach \i in {0,1,...,11} \draw (\i,0) -- (\i,-.12) node[below] {$\i$};
\draw[->,thick] (0,0) -- (\a:{\u*.2}) node[above] {$\vec v_0$};
\coordinate (Z) at (0,0); \coordinate (X) at (1,0); \coordinate (V) at (\a:1);
\pic[draw=gray,fill=gray!18,angle radius=7mm] {angle=X--Z--V};
\draw[dashed,gray,domain=0:{(\u)^2*sin(2*\a)/9.8},samples=60] plot (\x,{tan(\a)*\x-4.9*(\x)^2/(\u*cos(\a))^2});
\shade[ball color=blue] (\x,{\y+.12}) circle (.13);
\draw[->,blue] (\x,{\y+.12}) -- ++({\p*.1},{\q*.1});` },
{ id: 'kepler', groupe: 'Physique', titre: 'Orbite et loi des aires', code: r`%! vue -5.2:3.4 -2.9:2.9
%! curseur s = 1.15 [0.7:1.35:0.01] {vitesse}
%! bouton {Relancer d'ici} : x=2, y=0, p=0, q=\s*1.4
%! etat x=2, y=0, p=0, q=\s*1.4
%! derive x=\p, y=\q, p=-4*\x/((\x)^2+(\y)^2)^1.5, q=-4*\y/((\x)^2+(\y)^2)^1.5
%! vitesse 1.5
%! trace (\x,\y) [blue,thick] 3000
%! calcule d = sqrt((\x)^2+(\y)^2)
%! affiche {Distance : $\d$ \quad Vitesse : $\pgfmathprintnumber{sqrt((\p)^2+(\q)^2)}$}
\draw[gray!50] (-5,0) -- (3.2,0) (0,-2.7) -- (0,2.7);
\draw[gray] (0,0) -- (\x,\y);
\shade[ball color=orange] (0,0) circle (.26);
\draw[->,blue,thick] (\x,\y) -- ++({\p*.45},{\q*.45});
\draw[->,thick] (\x,\y) -- ($(\x,\y)!{.9/\d}!(0,0)$) node[pos=.6,above left] {$\vec F$};
\shade[ball color=blue] (\x,\y) circle (.12);` },

{ id: 'cube', groupe: 'Espace', titre: 'Section d’un cube par un plan', code: r`%! rotation az el
%! curseur h = 1.5 [0.2:2.8:0.1] {$h$}
%! curseur az = 32 [-180:180:1] {tour}
%! curseur el = 22 [-10:80:1] {hauteur}
%! vue -3.2:3.2 -2.8:3
\begin{scope}[3d view={\az}{\el},shift={(0,0)}]
\foreach \n/\x/\y in {A/-1.5/-1.5,B/1.5/-1.5,C/1.5/1.5,D/-1.5/1.5} {
  \coordinate (\n) at (\x,\y,-1.5);
  \coordinate (\n') at (\x,\y,1.5);
}
\coordinate (P) at (-1.5,-1.5,{\h-1.5});
\coordinate (Q) at (1.5,-1.5,{\h*.6-1.5});
\coordinate (R) at (1.5,1.5,{\h*.8-1.5});
\coordinate (S) at ($(P)+(R)-(Q)$);
\draw[gray] (A) -- (B) -- (C) -- (D) -- cycle (A') -- (B') -- (C') -- (D') -- cycle;
\foreach \n in {A,B,C,D} \draw[gray] (\n) -- (\n');
\filldraw[fill=blue!30,fill opacity=.6,draw=blue,thick] (P) -- (Q) -- (R) -- (S) -- cycle;
\foreach \n in {P,Q,R,S} \fill[blue] (\n) circle (1.8pt);
\end{scope}
\foreach \n/\p in {A/below left,B/below,C/right,D/left} \node[\p] at (\n) {$\n$};
\node[left] at (P) {$P$}; \node[below right] at (Q) {$Q$}; \node[right] at (R) {$R$};` },
{ id: 'surface', groupe: 'Espace', titre: 'Surface z = f(x ; y)', code: r`%! rotation az el
%! curseur az = 40 [-180:180:1] {tour}
%! curseur el = 28 [5:85:1] {hauteur}
%! curseur w = 1.6 [0.4:3:0.1] {$\omega$}
%! vue -3.6:3.6 -2.6:3
\tikzset{declare function={f(\x,\y)=.8*cos(deg(\w*sqrt(\x*\x+\y*\y)))*exp(-.12*(\x*\x+\y*\y));}}
\begin{scope}[3d view={\az}{\el}]
\foreach \y in {-2.4,-2,...,2.4} \draw[blue!70,thin,domain=-2.4:2.4,samples=25] plot (\x,\y,{f(\x,\y)});
\foreach \x in {-2.4,-2,...,2.4} \draw[gray!80,thin,domain=-2.4:2.4,samples=25,variable=\y] plot (\x,\y,{f(\x,\y)});
\draw[->,thick] (0,0,0) -- (3.2,0,0) node[right] {$x$};
\draw[->,thick] (0,0,0) -- (0,3.2,0) node[right] {$y$};
\draw[->,thick] (0,0,0) -- (0,0,2.2) node[above] {$z$};
\end{scope}` },
...SECTIONS,
...ALGEBRE,
...ANALYSE,
...DIFFERENTIELLE,
...AVANCES,
...LATEX,
...LOGO,
{ id: 'sphere', groupe: 'Espace', titre: 'Sphère coupée par un plan', code: r`%! curseur d = 0.9 [-1.95:1.95:0.05] {$d$}
%! calcule r = sqrt(4-(\d)^2)
%! affiche {Rayon du cercle : $r=\sqrt{R^2-d^2}\approx\r$}
%! vue -3.6:3.6 -2.5:2.6
\shade[ball color=blue,opacity=.45] (0,0) circle (2);
\draw (0,0) circle (2);
\filldraw[fill=gray!25,fill opacity=.55,draw=gray] ({-3.2},{\d*.94-.55}) -- (2.4,{\d*.94-.55}) -- (3.3,{\d*.94+.6}) -- (-2.3,{\d*.94+.6}) -- cycle;
\filldraw[fill=blue!25,draw=blue,thick] (0,{\d*.94}) ellipse ({\r} and {\r*.32});
\draw[dashed] (0,0) -- (0,{\d*.94}) node[midway,left] {$d$};
\draw[dashed] (0,{\d*.94}) -- ({\r},{\d*.94}) node[midway,above] {$r$};
\draw (0,0) -- ({\r},{\d*.94}) node[midway,below right] {$R$};
\fill (0,0) circle (1.6pt) node[below left] {$O$} (0,{\d*.94}) circle (1.6pt) node[above left] {$H$};` },

{ id: 'neuf-points', groupe: 'Géométrie', titre: 'Cercle des neuf points', code: r`%! vue -1:6.5 -1.2:4.9
%! description {Le cercle des neuf points passe par les milieux des côtés et les pieds des hauteurs}
%! point C = (1.6,4) dans -0.5:6 1:4.6
\tkzDefPoints{0/0/A,5.4/0/B}
\tkzDefSpcTriangle[medial](A,B,C){Ma,Mb,Mc}
\tkzDefSpcTriangle[orthic](A,B,C){Ha,Hb,Hc}
\tkzDefTriangleCenter[ortho](A,B,C) \tkzGetPoint{H}
\tkzDefTriangleCenter[euler](A,B,C) \tkzGetPoint{N}
\tkzDrawSegments[gray,dashed](A,Ha B,Hb C,Hc)
\tkzDrawPolygon[thick](A,B,C)
\tkzDrawCircle[blue,thick](N,Ma)
\tkzDrawPoints[color=blue,size=4](Ma,Mb,Mc,Ha,Hb,Hc)
\tkzDrawPoints(H,N) \tkzLabelPoints[right](H,N)
\tkzLabelPoints[below](A,B) \tkzLabelPoints[above](C)` },
{ id: 'inversion-cercle', groupe: 'Géométrie', titre: 'Inversion : une droite devient un cercle', code: r`%! vue -3:4.2 -2.9:2.9
%! curseur d = 1.4 [0.6:3.6:0.1] {$d$}
\coordinate (O) at (0,0); \coordinate (R) at (2,0);
\tkzDrawCircle[gray,dashed](O,R)
\draw[thick] (\d,-2.8) -- (\d,2.8);
\draw[blue,thick] ({2/\d},0) circle ({2/\d});
\foreach \y in {-2.4,-1.2,0,1.2,2.4} {
  \coordinate (P) at (\d,\y);
  \tkzDefPointBy[inversion=center O through R](P) \tkzGetPoint{Q}
  \draw[gray!60] (O) -- (P); \fill (P) circle (1.6pt); \fill[blue] (Q) circle (1.6pt);
}
\tkzDrawPoints(O) \tkzLabelPoints[below left](O)` },
{ id: 'section-pave', groupe: 'Espace', titre: 'Section, arêtes cachées en pointillés', code: r`%! rotation az el
%! curseur az = 32 [-180:180:1] {tour}
%! curseur el = 20 [-60:80:1] {hauteur}
%! curseur h = 0.4 [-2:2:0.1] {$h$}
%! vue -3.4:3.4 -2.8:3
\begin{scope}[3d view={\az}{\el}]
\solide[dims={3.4,2.6,2.6},coupe={(.5,-.4,1):\h},style coupe=blue,fill=gray!10,sommets={A,B,C,D,E,F,G,H},etiquettes]{pave}
\end{scope}` },
{ id: 'platon', groupe: 'Espace', titre: 'Les solides de Platon et leurs patrons', code: r`%! rotation az el
%! choix s = 1 {tétraèdre, cube, octaèdre, dodécaèdre, icosaèdre}
%! curseur u = 0 [0:1:0.02] {ouvrir}
%! curseur az = 20 [-180:180:1] {tour}
%! curseur el = 25 [-60:90:1] {hauteur}
%! vue -5:5 -4.6:4.8
\begin{scope}[3d view={\az}{\el}]
\ifnum\s=1 \solide[arete=2.6,patron=\u,fill=blue!12]{tetraedre} \fi
\ifnum\s=2 \solide[arete=1.9,patron=\u,fill=blue!12]{cube} \fi
\ifnum\s=3 \solide[arete=2,patron=\u,fill=blue!12]{octaedre} \fi
\ifnum\s=4 \solide[arete=1.1,patron=\u,fill=blue!12]{dodecaedre} \fi
\ifnum\s=5 \solide[arete=1.6,patron=\u,fill=blue!12]{icosaedre} \fi
\end{scope}` },
{ id: 'coniques', groupe: 'Espace', titre: 'Un plan coupe un cylindre', code: r`%! curseur p = 0.4 [0:0.9:0.05] {pente}
%! curseur az = 25 [-180:180:1] {tour}
%! vue -2.6:2.6 -.8:4.6
\begin{scope}[3d view={\az}{20}]
\solide[rayon=1.6,hauteur=3.8,coupe={(\p,0,1):1.9},style coupe=blue,fill=gray!12]{cylindre}
\end{scope}` },
{ id: 'surface-pleine', groupe: 'Espace', titre: 'Surface pleine : une selle', code: r`%! rotation az el
%! curseur az = 35 [-180:180:1] {tour}
%! curseur el = 28 [-80:85:1] {hauteur}
%! vue -3.6:3.6 -2.8:3
\begin{scope}[3d view={\az}{\el}]
\solide[z={(\x*\x-\y*\y)/3},domaine x={-2:2},domaine y={-2:2},maille={16},fill=blue!25,draw=blue!50,line width=.3pt]{surface}
\end{scope}` },
{ id: 'schemas', groupe: 'Schémas', titre: 'Droite, intervalle, accolade, cote', code: r`\droitegraduee[nom=$x$]{-4:4}
\intervalle[blue]{]-2;3]}
\begin{scope}[yshift=-2.4cm]
\draw[thick] (-3,0) -- (3,0); \accolade[blue]{(-3,0)}{(3,0)}{$n$ termes} \cote{(-3,0)}{(3,0)}{$6$ cm}
\end{scope}` },
{ id: 'ensembles', groupe: 'Schémas', titre: 'Diagrammes d’ensembles', code: r`%! choix q = 1 {intersection, union, A sans B, hors de A et B}
\ifnum\q=1 \venn[region=inter,univers]{$A$}{$B$} \fi
\ifnum\q=2 \venn[region=union,univers]{$A$}{$B$} \fi
\ifnum\q=3 \venn[region=diff,univers]{$A$}{$B$} \fi
\ifnum\q=4 \venn[region=hors,univers]{$A$}{$B$} \fi` },
{ id: 'champ-vecteurs', groupe: 'Schémas', titre: 'Champ de vecteurs', code: r`%! curseur a = 1 [-1:1:0.1] {$a$}
%! vue -3.3:3.3 -3.1:3.1
\champ{\a*\x-\y,\x+\a*\y}{-2.4:2.4:.6}{-2.4:2.4:.6}` },
{ id: 'statistiques', groupe: 'Schémas', titre: 'Secteurs et boîte à moustaches', code: r`\pie[radius=1.8]{45/Maths,30/Physique,15/SVT,10/Autres}
\begin{scope}[xshift=-4cm,yshift=-3.6cm,xscale=.75]
\moustache{2,4,5,7,10}
\begin{scope}[yshift=-1cm]\droitegraduee{0:11}\end{scope}
\end{scope}` },
{ id: 'balance', groupe: 'Comprendre', titre: 'Une équation sur une balance', code: r`%! curseur e = 0 [0:2:1] {étape}
%! vue -3.2:3.2 -2.5:.9
\ifnum\e=0 \balance{$2x+3$}{$11$} \fi
\ifnum\e=1 \balance{$2x$}{$8$} \fi
\ifnum\e=2 \balance{$x$}{$4$} \fi` },
{ id: 'sauts', groupe: 'Comprendre', titre: 'Une suite arithmétique en sauts', code: r`%! curseur u = 4 [0:4:0.05] {sauts}
%! vue -.8:9.6 -2.2:1.9
\droitegraduee{0:9}
\sauts[nom=u,avance=\u]{1}{2}{4}` },
{ id: 'antecedents', groupe: 'Comprendre', titre: 'Résoudre f(x) ≤ k sur une courbe', code: r`%! curseur k = 1.5 [-0.8:2.8:0.1] {$k$}
%! vue -2.6:3 -1.6:3.4
\repere[sans valeurs]{-2.5:2.6}{-1.4:3.2}
\draw[thick,domain=-2.03:2.03] plot (\x,{(\x)^2-1});
\antecedents[nom=$k$,solution=<,noms={$x_1$,$x_2$}]{\x*\x-1}{-2.03:2.03}{\k}` },
{ id: 'signes', groupe: 'Comprendre', titre: 'Le signe d’un produit', code: r`%! curseur u = 3 [0:3:0.05] {avancement}
\tableausignes[produit=$P(x)$,avance=\u]{$-2$,$1$}{$x+2$/-0+|+, $x-1$/-|-0+}` },
{ id: 'cosinus', groupe: 'Comprendre', titre: 'Cosinus, sinus ou tangente', code: r`%! choix m = 1 {cos, sin, tan}
%! vue -.8:4.8 -.9:3.7
\ifnum\m=1 \trianglerectangle[noms={A,B,C},angle=$\alpha$,marque=cos]{4}{3} \fi
\ifnum\m=2 \trianglerectangle[noms={A,B,C},angle=$\alpha$,marque=sin]{4}{3} \fi
\ifnum\m=3 \trianglerectangle[noms={A,B,C},angle=$\alpha$,marque=tan]{4}{3} \fi` },
{ id: 'libre', groupe: 'Débuter', titre: 'Premier exemple', code: r`% Les lignes %! rendent la figure interactive. LaTeX les ignore.
%! point A = (0,0)
%! point B = (4,0)
%! point C = (1.4,2.6)
%! curseur r = 0.5 [0:1:0.05] {position}
\filldraw[fill=blue!10,draw=blue,thick] (A) -- (B) -- (C) -- cycle;
\coordinate (I) at ($(A)!\r!(B)$);
\coordinate (H) at ($(A)!(C)!(B)$);
\draw[dashed] (C) -- (H);
\draw[gray] (C) -- (I);
\pic[draw=gray,angle radius=2.6mm] {right angle=C--H--B};
\pic[draw=black,fill=black!10,"$\alpha$",angle radius=9mm,angle eccentricity=1.4] {angle=B--A--C};
\filldraw[fill=white,draw=blue] (I) circle (2.4pt) node[below=2pt] {$I$};
\node[left] at (A) {$A$}; \node[right] at (B) {$B$}; \node[above] at (C) {$C$};` },
{ id: 'bibliotheque', groupe: 'Débuter', titre: 'Formes, flèches et décorations', code: r`\begin{scope}[every node/.style={draw,minimum size=9mm,thick}]
\node[circle,fill=blue!12] (a) at (0,0) {$a$};
\node[diamond,fill=gray!15] (b) at (2.4,0) {$b$};
\node[regular polygon,regular polygon sides=6] (c) at (4.8,0) {$c$};
\node[rounded corners=4pt,double] (d) at (7.2,0) {$d$};
\end{scope}
\draw[-Latex] (a) -- (b); \draw[-{Stealth[scale=1.3]},blue] (b) to[bend left=35] node[above] {$f$} (c); \draw[|->] (c) -- (d);
\draw[<->,gray] (a) to[out=-60,in=-120] node[below] {$g\circ f$} (d);
\draw[decorate,decoration={snake,amplitude=3pt,segment length=9pt},blue,thick] (0,-2.2) -- (2.2,-2.2);
\draw[decorate,decoration={zigzag,amplitude=3pt,segment length=8pt}] (2.7,-2.2) -- (4.6,-2.2);
\draw[decorate,decoration={brace,amplitude=6pt}] (5.1,-2.3) -- (7.2,-2.3) node[midway,above=7pt] {$n$ termes};
\draw[thick,postaction={decorate,decoration={markings,mark=at position .55 with {\arrow{Stealth}}}}] (0,-3.4) .. controls (2,-2.4) and (4,-4.4) .. (7.2,-3.4);
\fill[pattern=north east lines,pattern color=blue] (0,-4.8) rectangle (1.6,-4.1);
\shade[left color=blue!60,right color=white,draw=gray] (2.1,-4.8) rectangle (4.1,-4.1);
\draw[dash pattern=on 6pt off 2pt on 1pt off 2pt,line width=1.2pt] (4.6,-4.45) -- (7.2,-4.45);` },
{ id: 'camera', groupe: 'Comprendre', titre: 'Caméra mobile sur une parabole', code: r`%! vue -4:4 -1:4
%! curseur u = 0 [0:1:0.005] {Trajet}
%! calcule a = 5*\u-2.5
%! camera (\a,{\a*\a/3}) {1+1.5*sin(180*\u)^2}
%! description {La caméra suit le point de tangence et se rapproche du sommet.}
% etape {La tangente descend.} : u=0 | u=.5 3s
% etape {Au sommet, elle est horizontale.} : 1s
% bilan {Puis la tangente monte.} : u=1 3s
\draw[gray!20,thin] (-7,-3) grid (7,5);
\draw[gray] (-7,0) -- (7,0) (0,-3) -- (0,5);
\draw[blue,very thick] plot[domain=-4:4,samples=81] (\x,{\x*\x/3});
\draw[orange,thick] ({\a-2},{(\a*\a-4*\a)/3}) -- ({\a+2},{(\a*\a+4*\a)/3});
\fill (\a,{\a*\a/3}) circle (1.2pt) node[above right=4pt] {$M$};` },
];
