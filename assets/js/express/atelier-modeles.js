/* ==========================================================================
   Atelier TikZ : modèles de départ, éléments à ajouter, aide des commandes.
   Textes seuls, sans DOM : tests/figures_tikz.test.mjs dessine chaque modèle.
   ========================================================================== */
const R = String.raw;

/** Modèles aux conventions des fiches (repère orthonormé, quadrillage, lectures). */
export const MODELES = [
  { id: 'repere', titre: 'Repère quadrillé', code: R`%! vue -3.4:3.4 -3.4:3.4
%! description {Repère orthonormé quadrillé}
\draw[gray,opacity=.38] (-3.4,-3.4) grid (3.4,3.4);
\draw[->,darkgray] (-3.4,0) -- (3.25,0) node[below left] {$x$};
\draw[->,darkgray] (0,-3.4) -- (0,3.25) node[below right] {$y$};
\draw[darkgray] (1,.08) -- (1,-.08) node[below,font=\small] {$1$};
\draw[darkgray] (.08,1) -- (-.08,1) node[left,font=\small] {$1$};
\node[below left] at (0,0) {$O$};
\coordinate (A) at (2,1);
\fill[blue] (A) circle (2.4pt) node[above right] {$A$};` },
  { id: 'point', titre: 'Point mobile et lectures', code: R`%! vue -0.9:5.1 -0.9:5.1
%! description {Un point M que l'on déplace, avec ses coordonnées et sa distance à O}
%! point M = (4,3) dans 0:4.5 0:4.5 pas 0.5
%! calcule s = (\Mx)^2+(\My)^2
%! calcule d = sqrt(\s)
%! affiche {$M\left(\num{\Mx}\,;\num{\My}\right)$ \\ coordonnées}
%! affiche {$OM=\sqrt{\num{\s}}\val{\num[precision=6]{\d}}$ \\ distance}
% guide M : Déplacez $M$.
\draw[gray,opacity=.38] (-0.9,-0.9) grid (5.1,5.1);
\draw[->,darkgray] (-0.9,0) -- (4.95,0) node[below left] {$x$};
\draw[->,darkgray] (0,-0.9) -- (0,4.95) node[below right] {$y$};
\node[below left] at (0,0) {$O$};
\draw[gray,dashed] (\Mx,0) -- (M) -- (0,\My);
\draw[blue,very thick] (0,0) -- (M);
\node[above] at (M) {$M$};` },
  { id: 'aire', titre: 'Aire sous une courbe', code: R`% f(x) = 3 - (x-3)²/3 sur [1 ; b] ; un carreau = 1 u.a.
%! vue -0.9:7.1 -1.2:4.8
%! description {Aire sous une parabole entre a et b}
%! curseur b = 4 [1:6:0.5] {$b$}
% suivre b = x
%! calcule i = 3*(\b-1)-((\b-3)^3+8)/9
%! affiche {$\int_a^b f(x)\,\mathrm dx\val{\num[precision=6]{\i}}$ \\ aire, en u.a.}
\tikzset{declare function={f(\x)=3-(\x-3)^2/3;}}
\fill[blue,opacity=.18] (1,0) -- plot[domain=1:\b,samples=50] (\x,{f(\x)}) -- (\b,0) -- cycle;
\draw[gray,opacity=.38] (-0.9,-1.2) grid (7.1,4.8);
\draw[->,darkgray] (-0.9,0) -- (6.95,0) node[below left] {$x$};
\draw[->,darkgray] (0,-1.2) -- (0,4.65) node[below right] {$y$};
\node[below left] at (0,0) {$O$};
\draw[very thick,domain=0.2:6.2,samples=70] plot (\x,{f(\x)}) node[right] {$\mathcal C_f$};
\draw[thick] (1,0) -- (1,{f(1)});
\draw[blue,very thick] (\b,0) -- (\b,{f(\b)});
\node[below] at (1,0) {$a$};
\ifdim\b pt>1.2pt \node[below,blue] at (\b,0) {$b$};\fi` },
  { id: 'tangente', titre: 'Courbe et tangente', code: R`% f(x) = x²/4
%! vue -3.6:4.4 -1.9:4.9
%! description {Courbe d'une fonction et sa tangente au point d'abscisse a}
%! curseur a = 2 [-3:3:0.5] {$a$}
% suivre a = x
%! calcule m = \a/2
%! affiche {$f'(a)=\num{\m}$ \\ pente de la tangente}
\tikzset{declare function={f(\x)=(\x)^2/4;}}
\draw[gray,opacity=.38] (-3.6,-1.9) grid (4.4,4.9);
\draw[->,darkgray] (-3.6,0) -- (4.25,0) node[below left] {$x$};
\draw[->,darkgray] (0,-1.9) -- (0,4.75) node[below right] {$y$};
\node[below left] at (0,0) {$O$};
\draw[very thick,domain=-3.6:4,samples=80] plot (\x,{f(\x)}) node[left] {$\mathcal C_f$};
\draw[blue,thick] ({\a-1.4},{f(\a)-1.4*\m}) -- ({\a+1.4},{f(\a)+1.4*\m});
\fill[blue] (\a,{f(\a)}) circle (2.4pt);
\draw[gray,dashed] (\a,{f(\a)}) -- (\a,0);
\ifdim\a pt=0pt \else \node[below,blue] at (\a,0) {$a$};\fi` },
  { id: 'cercle', titre: 'Cercle trigonométrique', code: R`%! vue -1.6:1.6 -1.6:1.6
%! description {Point du cercle trigonométrique, son cosinus et son sinus}
%! curseur t = 60 [0:360:15] {Angle (degrés)}
%! calcule c = cos(\t)
%! calcule s = sin(\t)
%! affiche {$\cos\theta\val{\num[precision=6]{\c}}$ \\ abscisse}
%! affiche {$\sin\theta\val{\num[precision=6]{\s}}$ \\ ordonnée}
\draw[->,darkgray] (-1.5,0) -- (1.5,0) node[below left] {$x$};
\draw[->,darkgray] (0,-1.5) -- (0,1.5) node[below right] {$y$};
\draw[thick] (0,0) circle (1);
\draw[red,very thick] (0,0) -- (\c,0);
\draw[blue,very thick] (0,0) -- (0,\s);
\draw[gray,dashed] (\c,0) -- (\c,\s) -- (0,\s);
\draw[thick] (0,0) -- (\t:1);
\ifnum\t>0 \draw[->,gray] (.3,0) arc (0:\t:.3);\fi
\fill (\t:1) circle (2.4pt);
\node at (\t:1.2) {$M$};` },
  { id: 'espace', titre: 'Repère de l’espace', code: R`%! vue -3.2:3.2 -2.6:3.4
%! description {Un point de l'espace et ses coordonnées dans un repère que l'on tourne}
%! rotation az el
%! calcule A = \az+80
%! calcule E = min(80,max(8,\el+5))
%! affiche {$M(2\,;1{,}5\,;2)$ \\ glissez pour tourner}
\begin{tikzpicture}[3d view={\A}{\E}]
\draw[->,darkgray] (0,0,0) -- (3,0,0) node[left] {$x$};
\draw[->,darkgray] (0,0,0) -- (0,3,0) node[right] {$y$};
\draw[->,darkgray] (0,0,0) -- (0,0,3) node[above] {$z$};
\fill[blue,opacity=.12] (0,0,0) -- (2,0,0) -- (2,1.5,0) -- (0,1.5,0) -- cycle;
\draw[gray,dashed] (2,0,0) -- (2,1.5,0) -- (0,1.5,0) (2,1.5,0) -- (2,1.5,2);
\draw[blue,very thick] (0,0,0) -- (2,1.5,2);
\fill[blue] (2,1.5,2) circle (2.4pt) node[above] {$M$};
\node[below] at (0,0,0) {$O$};
\end{tikzpicture}` },
  { id: 'euler', titre: 'Droite d’Euler, tracée pas à pas', code: R`%! vue -1.2:6.2 -1.9:4.3
%! description {Dans un triangle, le centre du cercle circonscrit, le centre de gravité et l'orthocentre sont alignés}
% etape {$O$ est à la même distance de $A$, $B$ et $C{.}$} : | a=1 1.6s | o=1 0.6s
% etape {$H$ est le point commun des trois hauteurs.} : b=1 1.6s | h=1 0.6s
% etape {$G$ est le centre de gravité.} : g=1 0.8s
% bilan {$O$, $G$ et $H$ sont alignés.} : d=1 1.6s
\tkzDefPoints{0/0/A,5/0/B,1.4/3.6/C}
\tkzDefTriangleCenter[circum](A,B,C) \tkzGetPoint{O}
\tkzDefTriangleCenter[ortho](A,B,C) \tkzGetPoint{H}
\tkzDefTriangleCenter[centroid](A,B,C) \tkzGetPoint{G}
\tkzDefSpcTriangle[orthic](A,B,C){Ha,Hb,Hc}
\tkzDrawCircle[gray,trace=\a](O,A)
\tkzDrawSegments[gray,dashed,trace=\b](A,Ha B,Hb C,Hc)
\tkzDrawPolygon[thick](A,B,C)
\tkzDrawLine[blue,very thick,add=.7 and .7,trace=\d](H,O)
\tkzAutoLabelPoints[center=G,dist=.12](A,B,C)
\fill[pousse=\o] (O) circle (2pt); \node[below,ecris=\o] at (O) {$O$};
\fill[pousse=\h] (H) circle (2pt); \node[below,ecris=\h] at (H) {$H$};
\fill[blue,pousse=\g] (G) circle (2pt); \node[blue,above,ecris=\g] at (G) {$G$};` },
  { id: 'inscrit', titre: 'Cercle inscrit et bissectrices', code: R`%! vue -.7:5.7 -.8:4.2
%! description {Les trois bissectrices se coupent au centre du cercle inscrit}
% etape {Une bissectrice partage un angle en deux angles égaux.} : | b=1 1.8s
% etape {Leur point commun $I$ est à la même distance des trois côtés.} : r=1 1s
% bilan {C’est le centre du cercle inscrit.} : c=1 1.8s
\tkzDefPoints{0/0/A,5/0/B,1.4/3.6/C}
\tkzDefCircle[in](A,B,C) \tkzGetPoints{I}{T}
\tkzDefPointBy[projection=onto A--B](I) \tkzGetPoint{K}
\tkzDefPointBy[projection=onto A--C](I) \tkzGetPoint{L}
\tkzDrawPolygon[thick](A,B,C)
\tkzDrawSegments[gray,dashed,trace=\b](A,I B,I C,I)
\tkzDrawSegments[blue,thick,trace=\r](I,T I,K I,L)
\tkzDrawCircle[blue,very thick,trace=\c](I,T)
\tkzMarkRightAngles[size=.2,opacity=\r](I,T,B I,K,B I,L,A)
\tkzDrawPoints(I) \tkzLabelPoints[below left](I)
\tkzAutoLabelPoints[center=I,dist=.1](A,B,C)` },
  { id: 'morphose', titre: 'Un carré devient un disque', code: R`%! vue -2.2:2.2 -2:2
%! description {Un carré se déforme en un disque de même aire}
% etape {Un carré d’aire $\pi{.}$} : | c=1 1.4s
% bilan {Un disque de rayon $1$ : même aire.} : u=1 2.4s | r=1 0.8s
\draw[blue,very thick,fill=blue!12,trace=\c,devient={(0,0) circle (1.13):\u}] (-1,-1) rectangle (1,1);
\draw[trace=\r] (0,0) -- (1.13,0) node[midway,above,ecris=\r] {$1$};` },
  { id: 'equation', titre: 'Résoudre une équation, terme à terme', code: R`%! vue -2.6:2.6 -.8:.8
%! description {Les termes d’une équation changent de côté : 2x + 3 = 11 devient 2x = 11 - 3, puis x = 4.}
% etape {On veut $x$ seul.} : | g=1 0.8s
% etape {Le $3$ passe de l’autre côté : il se soustrait.} : a=1 1.8s
% etape {On calcule.} : b=1 1.2s
% bilan {On divise par $2$.} : c=1 1.4s
\node[scale=1.7,opacity={\g*(\a<1)},devient={$2x=11-3$:\a}] at (0,0) {$2x+3=11$};
\node[scale=1.7,opacity={(\a>=1)*(\b<1)},devient={$2x=8$:\b}] at (0,0) {$2x=11-3$};
\node[scale=1.7,opacity={(\b>=1)},devient={$x=4$:\c}] at (0,0) {$2x=8$};` },
  { id: 'matrice', titre: 'Le plan se déforme : application linéaire', code: R`%! vue -4:4 -3:3
%! description {Une application linéaire déforme le quadrillage et envoie les vecteurs de base sur les colonnes de la matrice}
% etape {Le quadrillage et les vecteurs $\vec{\imath}$ et $\vec{\jmath}{.}$} : | e=1 0.8s
% etape {Tout le plan se déforme ; les droites restent des droites.} : u=1 2.6s
% bilan {$\vec{\imath}$ et $\vec{\jmath}$ arrivent sur les colonnes de $\begin{pmatrix}1&1\\0&1\end{pmatrix}{.}$} : f=1 1s
\draw[gray!35] (-4,-3) grid (4,3);
\begin{scope}[deforme={\x+\y,\y:\u}]
\draw[blue!45] (-7,-3) grid (7,3);
\fill[blue,opacity=.15] (0,0) rectangle (1,1);
\draw[->,very thick,trace=\e] (0,0) -- (1,0);
\draw[->,blue,very thick,trace=\e] (0,0) -- (0,1);
\end{scope}
\node[below,flash=\f] at (.6,0) {$\vec{\imath}$};
\node[blue,left] at ({\u*.5},.75) {$\vec{\jmath}$};` },
  { id: 'patron', titre: 'Un cube s’ouvre : son patron', code: R`%! vue -3.5:3.5 -3.2:5
%! description {Un cube s'ouvre et devient un patron de six carrés}
% etape {Un cube a six faces.} : e=25, a=25 | 0.6s
% etape {On l’ouvre le long de ses arêtes.} : u=1, e=90, a=0 3.4s
% bilan {À plat : six carrés, donc une aire de $6a^2{.}$} : k=1 0.8s
\begin{scope}[3d view={\a}{\e}]
\solide[arete=1.9,patron=\u,fill=blue!12]{cube}
\end{scope}` },
  { id: 'section', titre: 'Section d’un cube par un plan', code: R`%! vue -3:3 -2.7:3
%! description {La section d'un cube par un plan change de forme : triangle puis hexagone}
% etape {Près d’un sommet, la section est un triangle.} : d=-2.6 | d=-1.6 1.8s
% etape {Au centre, le plan coupe les six faces : un hexagone.} : d=0 2.4s
% bilan {La section redevient un triangle de l’autre côté.} : d=2 2.6s
\begin{scope}[3d view={28}{20}]
\solide[arete=3,coupe={(1,-1,1):\d},style coupe={blue,very thick},fill=gray!8]{cube}
\end{scope}` },
  { id: 'revolution', titre: 'Un solide de révolution', code: R`%! vue -1.2:4.6 -2.4:2.6
%! description {Une courbe tourne autour de l'axe des abscisses et engendre un solide}
% etape {La courbe de $\sqrt{x}{.}$} : | c=1 1.4s
% etape {Elle tourne autour de l’axe des $x{.}$} : a=360 4s
% bilan {$V=\pi\displaystyle\int_0^3 f(x)^2\,\mathrm dx$} : k=1 0.8s
\begin{scope}[3d view={22}{16}]
\draw[->,gray] (-.6,0,0) -- (4.2,0,0) node[right] {$x$};
\draw[->,gray] (0,0,0) -- (0,0,2.2) node[above] {$y$};
\solide[profil={sqrt(\t)},domaine={0:3},axe=x,tourne={(1,0,0):90},angle=\a,fill=blue!25]{revolution}
\draw[blue,very thick,domain=0:3,samples=40,trace=\c] plot (\x,0,{sqrt(\x)});
\end{scope}` },
  { id: 'suit', titre: 'Un point parcourt une courbe', code: R`%! vue -.8:7 -1.8:1.9
%! description {Un point suit la sinusoïde, sa hauteur est le sinus}
% etape {Le point suit la courbe.} : | u=1 ~lineaire 4s
% bilan {Sa hauteur reste entre $-1$ et $1{.}$} : k=1 0.8s
\draw[->,gray] (-.3,0) -- (6.8,0) node[below left] {$x$};
\draw[->,gray] (0,-1.6) -- (0,1.7) node[below right] {$y$};
\draw[gray!50,domain=0:6.283,samples=80] plot (\x,{sin(deg(\x))});
\draw[blue,very thick,trace=\u,domain=0:6.283,samples=80] plot (\x,{sin(deg(\x))});
\fill[blue,suit={plot[domain=0:6.283,samples=80] (\x,{sin(deg(\x))}):\u}] (0,0) circle (3pt);
\draw[gray,dashed,opacity=\k] (0,1) -- (6.283,1) (0,-1) -- (6.283,-1);` },
  { id: 'balance', titre: 'Résoudre une équation avec une balance', code: R`%! vue -3.2:3.2 -2.5:.9
%! description {Une balance en équilibre : on retire la même chose des deux côtés}
% etape {La balance est en équilibre : $2x+3=11{.}$} : b=0, c=0 | a=1 1s
% etape {On retire $3$ des deux côtés.} : b=1 1.4s
% etape {On partage en deux.} : c=1 1.4s
% bilan {La solution est $x=4{.}$} : k=1 0.8s
\begin{scope}[opacity={\a*(1-\b)}]\balance{$2x+3$}{$11$}\end{scope}
\begin{scope}[opacity={\b*(1-\c)}]\balance{$2x$}{$8$}\end{scope}
\begin{scope}[opacity=\c]\balance{$x$}{$4$}\end{scope}` },
  { id: 'bande', titre: 'Modèle en barre', code: R`%! vue -.3:6.3 -1.4:1.8
%! description {Les deux cinquièmes de 60 dirhams}
% etape {$60$ DH se partagent en $5$ parts égales.} : u=0 | u=5 2.4s
% etape {On en prend $2{.}$} : u=7 1.6s
% bilan {$\frac25$ de $60$ DH, c’est $24$ DH.} : u=9 1s
\bande[pris=2,total={$60$ DH},valeur={$24$ DH},avance=\u]{5}` },
  { id: 'sauts', titre: 'Suite arithmétique en sauts', code: R`%! vue -.8:9.6 -2.2:1.9
%! description {On ajoute 2 à chaque terme}
% etape {On part de $u_0=1{.}$} : u=0 | u=0 .6s
% etape {À chaque saut, on ajoute $2{.}$} : u=4 4s
% bilan {Après $4$ sauts : $u_4=1+4\times2=9{.}$} : k=1 0.8s
\droitegraduee{0:9}
\sauts[nom=u,avance=\u]{1}{2}{4}` },
  { id: 'pente', titre: 'Le coefficient directeur', code: R`%! vue -1.2:4 -1.2:4.6
%! description {Quand on avance de 1, la droite monte de 2}
% etape {Une droite passe par $(0\,;1){.}$} : u=0 | g=1 1.2s
% etape {On avance de $1{.}$} : u=1 1s
% etape {On monte de $2{.}$} : u=2 1.2s
% bilan {Le coefficient directeur est $2{.}$} : k=1 0.8s
\repere{-1:3.8}{-1:4.4}
\draw[thick,trace=\g,domain=-.95:1.65] plot (\x,{2*\x+1});
\pente[avance=\u]{(0,1)}{2}` },
  { id: 'signes', titre: 'Tableau de signes d’un produit', code: R`%! description {Le signe d'un produit de deux facteurs}
% etape {On écrit le signe de chaque facteur.} : u=0 | u=2 3s
% etape {Dans chaque colonne, on applique la règle des signes.} : u=3 2s
% bilan {$P(x)<0$ entre $-2$ et $1{.}$} : k=1 0.8s
\tableausignes[produit=$P(x)$,avance=\u]{$-2$,$1$}{$x+2$/-0+|+, $x-1$/-|-0+}` },
  { id: 'cosinus', titre: 'Cosinus dans un triangle rectangle', code: R`%! vue -.8:4.8 -.9:3.7
%! description {Le côté adjacent et l'hypoténuse d'un triangle rectangle}
% etape {On regarde l’angle $\alpha{.}$} : u=0 | g=1 1s
% etape {Le côté adjacent touche l’angle.} : u=1 1.2s
% etape {L’hypoténuse est face à l’angle droit.} : u=2 1.2s
% bilan {$\cos\alpha=\dfrac{\bleu{\text{adjacent}}}{\orange{\text{hypoténuse}}}{.}$} : k=1 0.8s
\trianglerectangle[noms={A,B,C},angle=$\alpha$,marque=cos,mots,avance=\u]{4}{3}` },
  { id: 'lecture', titre: 'Lire une image', code: R`%! vue -1:4 -1:4.4
%! description {On lit l'image d'un nombre sur une courbe}
% etape {On part de $x=2$ sur l’axe horizontal.} : u=0 | g=1 .8s
% etape {On monte jusqu’à la courbe.} : u=1 1.2s
% etape {On rejoint l’axe vertical.} : u=2 1.2s
% bilan {On lit $f(2)=2{.}$} : k=1 0.8s
\repere{-.8:3.8}{-.8:4.2}
\draw[thick,domain=-.8:2.8] plot (\x,{\x*\x/2});
\lecture[noms={,$f(2)$},avance=\u]{\x*\x/2}{2}` },
  { id: 'antecedents', titre: 'Résoudre f(x) ≤ k', code: R`%! vue -2.6:3 -1.6:3.4
%! description {Les solutions d'une inéquation, lues sur la courbe}
% etape {On trace la droite $y=k{.}$} : u=0 | u=1 1.2s
% etape {Elle coupe la courbe en deux points.} : u=2 1.4s
% etape {Entre les deux, la courbe est sous la droite.} : u=3 1.4s
% bilan {Les solutions : $x_1\le x\le x_2{.}$} : k=1 0.8s
\repere[sans valeurs]{-2.5:2.6}{-1.4:3.2}
\draw[thick,domain=-2.03:2.03] plot (\x,{\x*\x-1});
\antecedents[nom=$k$,solution=<,noms={$x_1$,$x_2$},avance=\u]{\x*\x-1}{-2.03:2.03}{1.5}` },
  { id: 'dichotomie', titre: 'La dichotomie', code: R`%! vue .5:2.5 -2.1:1.2
%! description {On coupe en deux l'intervalle qui contient la solution}
% etape {$f$ change de signe entre $1$ et $2{.}$} : u=0 | u=1 1.2s
% etape {On coupe en deux, et on garde la bonne moitié.} : u=4 5s
% bilan {L’intervalle devient aussi petit qu’on veut.} : u=5 1s
\draw[->,gray] (.6,0) -- (2.4,0) node[below] {$x$};
\draw[thick,domain=.8:1.75] plot (\x,{\x*\x-2});
\dichotomie[etapes=4,bas=-.7,ecart=.3,avance=\u]{\x*\x-2}{1:2}` },
  { id: 'chasles', titre: 'La relation de Chasles', code: R`%! vue -.6:5 -.8:2.9
%! description {Deux vecteurs mis bout à bout et leur somme}
% etape {De $A$ à $B{.}$} : u=0 | u=1 1.2s
% etape {Puis de $B$ à $C{.}$} : u=2 1.2s
% bilan {$\vec{AB}+\vec{BC}=\bleu{\vec{AC}}$} : u=3 1.4s
\chasles[noms={A,B,C},avance=\u]{(0,0),(1.6,2.1),(4.4,.4)}` },
  { id: 'projete', titre: 'Le projeté orthogonal', code: R`%! vue -.7:5.2 -1.15:3.1
%! description {Le projeté orthogonal du point C sur la droite AB}
% etape {On oriente la droite de $A$ vers $B$.} : u=0 | g=1 1s
% etape {La perpendiculaire menée depuis $C$ rencontre $(AB)$ en $H$.} : u=1 1.4s
% bilan {La flèche verte représente la projection de $\vec{AC}$ sur la direction de $\vec{AB}$.} : u=2 1.2s
\coordinate (A) at (0,0); \coordinate (B) at (4.4,.4); \coordinate (C) at (2.6,2.4);
\draw[blue,ultra thick,->,trace=\g] (A) -- (B);
\draw[orange,ultra thick,->,trace=\g] (A) -- (C);
\projete[mesure,decalage=-.34,couleur=teal,avance=\u]{A}{B}{C}
\fill (A) circle (2pt);
\node[left] at (A) {$A$}; \node[blue,right,opacity=\g] at (B) {$B$};
\node[orange,above,opacity=\g] at (C) {$C$};` },
  { id: 'escalier', titre: 'Une suite en escalier', code: R`%! vue -.6:4 -.6:3.4
%! description {Les termes d'une suite récurrente, construits entre la courbe et la droite y=x}
% etape {On part de $u_0{.}$ La courbe donne $u_1{.}$} : | u=1 1.6s
% etape {La droite $y=x$ ramène $u_1$ sur l’axe, et on recommence.} : u=5 5s
% bilan {La suite s’approche du point où $f(x)=x{.}$} : k=1 0.8s
\draw[->,gray] (-.4,0) -- (3.8,0) node[below] {$x$};
\draw[->,gray] (0,-.4) -- (0,3.2) node[left] {$y$};
\escalier[termes=5,avance=\u]{sqrt(2*\x+.4)}{0:3}{.15}
\fill[blue,opacity=\k] (2.183,2.183) circle (2.6pt);` },
  { id: 'secante', titre: 'De la sécante à la tangente', code: R`%! vue -.8:5 -1:4.6
%! description {Une sécante pivote autour d'un point de la courbe et devient la tangente}
% etape {Une droite coupe la courbe en deux points.} : h=2.4 | g=1 1.2s
% etape {Le deuxième point se rapproche du premier.} : h=0 4s
% bilan {La droite devient la \bleu{tangente}.} : k=1 0.8s
\draw[->,gray] (-.6,0) -- (4.8,0) node[below] {$x$};
\draw[->,gray] (0,-.8) -- (0,4.4) node[left] {$y$};
\draw[thick,domain=-.6:4.1,samples=60] plot (\x,{\x*\x/4+.2});
\secante[longueur=3]{\x*\x/4+.2}{1.4}{\h}` },
  { id: 'lieu', titre: 'Le lieu d’un point', code: R`%! vue -2.4:4.4 -2.3:2.3
%! description {Le milieu d'un segment dont une extrémité tourne sur un cercle décrit un cercle deux fois plus petit}
% etape {$P$ tourne sur un cercle. $M$ est le milieu de $[AP]{.}$} : t=0 | g=1 1s
% etape {$M$ laisse une trace.} : t=360 6s
% bilan {C’est un cercle, deux fois plus petit.} : k=1 0.8s
\coordinate (A) at (4,0); \coordinate (P) at (\t:2); \coordinate (M) at ($(A)!.5!(P)$);
\draw[gray] (0,0) circle (2);
\lieu[avance=\t/360]{\s}{0:360}{(mt-m)}{\coordinate (mt-p) at (\s:2); \coordinate (mt-m) at ($(A)!.5!(mt-p)$);}
\draw (A) -- (P);
\fill (A) circle (2pt) node[below] {$A$} (P) circle (2pt) node[above right] {$P$};
\fill[blue] (M) circle (3pt) node[below] {$M$};` },
  { id: 'courants', titre: 'Lignes de courant', code: R`%! vue -3.2:3.2 -2.2:2.2
%! description {Un champ qui tourne autour de l'origine, dessiné par ses lignes de courant}
% etape {En chaque point, le champ donne une direction.} : u=0 | g=1 1s
% etape {On suit ces directions : l’eau tourne.} : u=2.6 ~lineaire 8s
\courants[avance=\u]{-\y,\x-.3*\y}{-3:3}{-2:2}` },
  { id: 'ph-ressort', titre: 'Un ressort et son graphique', code: R`%! vue -.4:7.4 -4.1:1.6
%! description {Une masse au bout d'un ressort ; dessous, sa position au cours du temps s'écrit toute seule}
% etape {On tire la masse, puis on la lâche.} : t=0 | g=1 .8s
% etape {Le ressort la \bleu{rappelle} ; les frottements la freinent.} : t=9 9s ~ lineaire
% bilan {Les oscillations s’amortissent.} : k=1 .8s
\mouvement{\t}{0:9}{x=1.4,v=0}{x'=\v,v'=-9*\x-.5*\v}
\support{(0,-.6)}{(0,1)} \draw[gray,thick] (0,-.45) -- (6.6,-.45);
\ressort{(0,0)}{({3.2+\x},0)}
\filldraw[fill=blue!18,draw=blue,thick] ({3.2+\x},-.45) rectangle ({4.1+\x},.45); \node at ({3.65+\x},0) {$m$};
\forces[echelle=.09]{({3.65+\x},.8)}{(-9*\x,0)/$\vec T$/orange}
\draw[gray,->] (.4,-2.4) -- (7.2,-2.4) node[below] {$t$}; \draw[gray,->] (.4,-3.9) -- (.4,-.9) node[right] {$x$};
\trajectoire{.4+.7*\t,-2.4+.95*\x} \fill[blue] ({.4+.7*\t},{-2.4+.95*\x}) circle (3pt);` },
  { id: 'ph-chute', titre: 'Une balle qui rebondit', code: R`%! vue -.4:7.2 -.5:4.4
%! description {Une balle lancée rebondit de moins en moins haut ; sa position est relevée à intervalles égaux}
% etape {On lance la balle.} : t=0 | g=1 .6s
% etape {À chaque choc, elle perd de la \bleu{vitesse}.} : t=5.4 5.4s ~ lineaire
% bilan {Entre deux chocs, une parabole.} : k=1 .8s
\mouvement[chocs={\y<0 : y=0,v=-.75*\v}]{\t}{0:5.4}{x=0,y=3.6,v=0}{x'=1.2,y'=\v,v'=-9.8}
\support{(-.3,-.12)}{(7,-.12)}
\trajectoire[releve=.1]{\x,\y} \fill[orange] (\x,\y) circle (4pt);` },
  { id: 'ph-circuit', titre: 'Charge d’un condensateur', code: R`%! vue -1:6 -4.2:3.7
%! description {Un circuit RC : les charges avancent, le condensateur se remplit, la courbe de charge se trace}
% etape {On ferme l’interrupteur.} : t=0, i=0 | i=1 .8s
% etape {Les charges avancent, de plus en plus \bleu{lentement}.} : t=6 7s ~ lineaire
% bilan {Le condensateur est chargé : le courant s’arrête.} : k=1 .8s
\mouvement{\t}{0:6}{q=0}{q'=(1-\q)/1.2}
\circuit[courant={5*\q}]{pile/$E$;interrupteur/$K$/\i,resistance/$R$;condensateur/$C$/\q;}
\draw[gray,->] (0,-3.8) -- (5.6,-3.8) node[below] {$t$}; \draw[gray,->] (0,-4) -- (0,-1.1) node[left] {$u_C$};
\draw[gray,dashed] (0,-1.6) -- (5.4,-1.6); \node[gray,left] at (0,-1.6) {$E$};
\trajectoire{.88*\t,-3.8+2.2*\q} \fill[blue] ({.88*\t},{-3.8+2.2*\q}) circle (3pt);` },
  { id: 'ph-noyaux', titre: 'La désintégration radioactive', code: R`%! vue -.4:9.3 -3.1:.9
%! description {Des noyaux se désintègrent un à un ; leur nombre suit une exponentielle}
% etape {Des noyaux \bleu{radioactifs}.} : t=0 | g=1 .6s
% etape {Chacun se désintègre à son heure, sans prévenir.} : t=6 7s ~ lineaire
% bilan {Personne n’est prévisible ; le \bleu{total}, si.} : k=1 .8s
\mouvement{\t}{0:6}{n=63}{n'=-.5*\n}
\noyaux[lambda=.5,colonnes=9]{63}{\t}
\draw[gray,->] (4.6,-2.6) -- (9.1,-2.6) node[below] {$t$}; \draw[gray,->] (4.6,-2.8) -- (4.6,.7) node[right] {$N$};
\trajectoire{4.6+.7*\t,-2.6+.048*\n} \fill[blue] ({4.6+.7*\t},{-2.6+.048*\n}) circle (3pt);` },
  { id: 'ph-planete', titre: 'Une planète et son étoile', code: R`%! vue -4.4:2 -2.3:2.3
%! description {Une planète sur son ellipse ; la force est toujours dirigée vers l'étoile}
% etape {Une force dirigée vers l’étoile, qui faiblit avec la distance.} : t=0 | g=1 .8s
% etape {Près de l’étoile, la planète va \bleu{plus vite}.} : t=23.73 12s ~ lineaire
% bilan {Des durées égales entre deux points : elle a ralenti au loin.} : k=1 .8s
\mouvement{\t}{0:23.73}{x=1,y=0,a=0,b=1.26}{x'=\a,y'=\b,a'=-\x/(\x^2+\y^2)^1.5,b'=-\y/(\x^2+\y^2)^1.5}
\trajectoire[releve=.99]{\x,\y} \fill[orange] (0,0) circle (7pt);
\forces[echelle=.8]{(\x,\y)}{({-\x/(\x^2+\y^2)^1.5},{-\y/(\x^2+\y^2)^1.5})/$\vec F$/orange} \fill (\x,\y) circle (3.4pt);` },
  { id: 'ph-doppler', titre: 'L’effet Doppler', code: R`%! vue -3.4:3.4 -2.2:2.2
%! description {Une source sonore avance : les fronts d'onde se serrent devant elle et s'écartent derrière}
% etape {La source ne bouge pas : les ondes sont régulières.} : t=0, v=0 | t=3 4s ~ lineaire
% etape {Elle avance : les ondes se \bleu{serrent} devant elle.} : t=.01, v=.55 .1s | t=4.4 6s ~ lineaire
% bilan {Devant, le son est plus aigu ; derrière, plus grave.} : k=1 .8s
\ondes[lambda=.5,rayon=\t,vitesse=\v]{({-2.2*\v},0)}{-3.3:3.3}{-2.1:2.1}` },
  { id: 'ph-champ', titre: 'Le champ de deux charges', code: R`%! vue -3.4:3.4 -2.4:2.4
%! description {Lignes de champ de deux charges opposées et courbes de même potentiel}
% etape {Deux charges opposées.} : u=0 | g=1 .6s
% etape {Les lignes de champ sortent de $+$ et entrent dans $-{.}$} : u=1 2.6s
% bilan {En pointillés, le potentiel ne change pas.} : k=1 .8s
\lignesdechamp[par=12,potentiels={.45,1,-.45,-1},avance=\u]{1/(-1.4,0),-1/(1.4,0)}{-3.3:3.3}{-2.3:2.3}` },
  { id: 'ph-refraction', titre: 'La réfraction', code: R`%! vue -3:3 -2:2.7
%! description {Un rayon passe de l'eau à l'air ; quand l'angle grandit, il ne sort plus}
% etape {Un rayon sort de l’eau : il \bleu{change} de direction.} : u=0, i=20 | u=2 2s
% etape {L’angle $i$ grandit : le rayon sortant se couche.} : i=47 3s
% etape {Au-delà d’un certain angle, il ne sort plus.} : i=60 2s
% bilan {Toute la lumière revient : \bleu{réflexion totale}.} : k=1 .8s
\refraction[n1=1.33,n2=1,milieux={eau,air},avance=\u]{\i}` },
  { id: 'ph-lentille', titre: 'L’image donnée par une lentille', code: R`%! vue -4.4:6.6 -2.4:2.4
%! description {Trois rayons issus du même point se coupent de l'autre côté de la lentille : l'image}
% etape {Un rayon parallèle à l’axe sort par $F'{.}$} : u=0 | u=1 1.4s
% etape {Un rayon qui passe par $O$ continue tout droit.} : u=2 1.4s
% etape {Un rayon qui passe par $F$ sort parallèle à l’axe.} : u=3 1.4s
% bilan {Ils se coupent en $B'$ : c’est l’\bleu{image} de $B{.}$} : u=4 1s
\lentille[avance=\u]{2}{-3.4}{1}` },
  { id: 'ph-chaos', titre: 'Le pendule double', code: R`%! vue -2.3:2.3 -2.4:1.9
%! description {Un pendule accroché à un pendule : le mouvement ne se répète jamais}
% etape {Un pendule accroché à un autre.} : t=0 | g=1 .8s
% etape {On lâche : la trajectoire ne se répète \bleu{jamais}.} : t=14 14s ~ lineaire
% bilan {Des lois simples peuvent donner un mouvement imprévisible.} : k=1 .8s
\mouvement{\t}{0:14}{a=2,b=2.4,p=0,q=0}{a'=\p,b'=\q,p'=(-9.8*3*sinr(\a)-9.8*sinr(\a-2*\b)-2*sinr(\a-\b)*(\q^2+\p^2*cosr(\a-\b)))/(3-cosr(2*\a-2*\b)),q'=2*sinr(\a-\b)*(2*\p^2+19.6*cosr(\a)+\q^2*cosr(\a-\b))/(3-cosr(2*\a-2*\b))}
\trajectoire[de={\t-2},estompe,points=1500]{sinr(\a)+sinr(\b),-cosr(\a)-cosr(\b)}
\coordinate (A) at ({sinr(\a)},{-cosr(\a)}); \coordinate (B) at ({sinr(\a)+sinr(\b)},{-cosr(\a)-cosr(\b)});
\draw[very thick] (0,0) -- (A) -- (B); \fill (0,0) circle (2pt) (A) circle (4pt); \fill[blue] (B) circle (5pt);` },
  { id: 'region', titre: 'Une région du plan', code: R`%! vue -2.6:2.6 -.7:3.4
%! description {La région située au-dessus d'une parabole et sous une droite}
% etape {Au-dessus de la parabole : $y>x^2{.}$} : | a=1 1.2s
% etape {Et sous la droite : $y<x+1{,}5{.}$} : b=1 1.4s
% bilan {Les deux à la fois : la région bleue.} : k=1 1s
\region[opacity=\k]{min(\y-\x*\x,\x+1.5-\y)}{-2.4:2.4}{-.5:3.2}
\draw[->,gray] (-2.5,0) -- (2.5,0); \draw[->,gray] (0,-.6) -- (0,3.3);
\draw[thick,trace=\a,domain=-1.78:1.78,samples=60] plot (\x,{\x*\x});
\draw[thick,trace=\b] (-2,-.5) -- (1.7,3.2);` },
  { id: 'rectangles', titre: 'L’aire sous une courbe', code: R`%! vue -.5:4.6 -.5:4.6
%! description {Des rectangles de plus en plus fins remplissent l'aire sous une courbe}
% etape {Quatre rectangles : l’aire est mal remplie.} : n=4 | n=4 .4s
% etape {Plus ils sont fins, plus ils remplissent l’aire.} : n=40 4s
% bilan {Leur somme s’approche de $\displaystyle\int_0^4 f(x)\,\mathrm dx{.}$} : k=1 0.8s
\rectangles[n=\n]{\x*\x/5+1}{0:4}
\draw[->,gray] (-.4,0) -- (4.5,0) node[below] {$x$};
\draw[->,gray] (0,-.4) -- (0,4.5) node[left] {$y$};` },
  { id: 'racines', titre: 'Les racines de l’unité', code: R`%! vue -2.8:2.8 -2.7:2.7
%! description {Les solutions de z puissance 5 égale 1 sont les sommets d'un pentagone régulier}
% etape {Chaque solution est à $\frac{2\pi}5$ de la précédente.} : | u=5 4s
% bilan {Elles forment un pentagone régulier.} : u=6 1s
\draw[->,gray] (-2.7,0) -- (2.7,0) node[below left] {$\mathrm{Re}$};
\draw[->,gray] (0,-2.6) -- (0,2.6) node[below right] {$\mathrm{Im}$};
\racinesunite[module=2,avance=\u]{5}` },
  { id: 'arbre', titre: 'Arbre de probabilités', code: R`%! vue -.5:6.3 -2:2
%! description {Un arbre pondéré à deux étapes}
% etape {D’abord $A$ ou $\bar A{.}$} : | u=1 1.2s
% etape {Puis $B$ ou $\bar B{.}$} : u=2 1.2s
% bilan {On multiplie le long d’un chemin : $P(A\cap B)=0{,}3\times0{,}2{.}$} : c=1 1.4s
\arbre[avance=\u]{$A$:$0{,}3$ {$B$:$0{,}2$,$\bar B$:$0{,}8$},$\bar A$:$0{,}7$ {$B$:$0{,}5$,$\bar B$:$0{,}5$}}
\draw[blue,very thick,trace=\c] (N.east) -- (N-1.west);
\draw[blue,very thick,trace=\c] (N-1.east) -- (N-1-1.west);
\node[blue,fill=white,inner sep=1.5pt,opacity=\c] at ($(N.east)!.5!(N-1.west)$) {\small $0{,}3$};
\node[blue,fill=white,inner sep=1.5pt,opacity=\c] at ($(N-1.east)!.5!(N-1-1.west)$) {\small $0{,}2$};` },
  { id: 'chaine', titre: 'Chaîne de calcul et chaîne retour', code: R`%! description {Une chaîne d'opérations et ses opérations contraires}
\chaine{$x$/$\times 3$/$\div 3$,$3x$/$+5$/$-5$,$3x+5$}` },
  { id: 'aires', titre: 'Identité remarquable par les aires', code: R`%! description {Un carré de côté a+b découpé en quatre rectangles}
\modeleaire{$a$/2.2,$b$/1.1}{$a$/2.2,$b$/1.1}` },
  { id: 'surface', titre: 'Surface en trois dimensions', code: R`%! description {Une surface en selle de cheval}
\begin{axis}[view={30}{30},grid=major,xlabel=$x$,ylabel=$y$,zlabel=$z$]
\addplot3[surf,domain=-2:2,samples=17] {x^2-y^2};
\end{axis}` },
  { id: 'polaire', titre: 'Courbe polaire', code: R`%! description {Une rosace à trois pétales}
\begin{polaraxis}
\addplot[domain=0:360,samples=240,blue,thick,fill=blue!12] {2*cos(3*x)};
\end{polaraxis}` },
  { id: 'histogramme', titre: 'Histogramme', code: R`%! description {Un histogramme}
\begin{axis}[ybar interval,width=7cm,height=5cm]
\addplot[fill=blue!20,draw=blue] coordinates {(0,2)(1,4)(2,6)(3,3)(4,0)};
\end{axis}` },
  { id: 'fleches', titre: 'Diagramme de flèches', code: R`%! description {Un diagramme commutatif}
\begin{tikzcd}
A \arrow[r,"f"] \arrow[d,"g"'] & B \arrow[d,"h"] \\
C \arrow[r,"k"'] & D
\end{tikzcd}` },
  { id: 'factorisation', titre: 'Morphisme et quotient', code: R`%! description {Le premier théorème d’isomorphisme}
\begin{tikzcd}
G \arrow[r,"\varphi"] \arrow[d,two heads,"\pi"'] & \operatorname{im}\varphi \\
G/\ker\varphi \arrow[ur,hook,dashed,"\tilde\varphi"']
\end{tikzcd}` },
  { id: 'cube-commutatif', titre: 'Diagramme dans l’espace', code: R`%! description {Un cube commutatif, les flèches arrière coupées}
\xymatrix@C=1.6em@R=1.6em{
& K' \ar[rr] \ar[dl] \ar'[d][dd]^{e'} & & K \ar[dl] \ar[dd]^{e} \\
L' \ar[rr] \ar[dd]_{F'} & & L \ar[dd]^(.3){F} & \\
& P' \ar'[r][rr] \ar[dl] & & P \ar[dl]^{f} \\
Q' \ar[rr]_{j} & & Q & }` },
  { id: 'table-loi', titre: 'Table d’une loi', code: R`%! description {La multiplication modulo 5}
\tableloi[nom=$\times$,modulo=5,classes,marque=1]{1,2,3,4}{\x*\y}` },
  { id: 'horloge', titre: 'Classes modulo n', code: R`%! description {On ajoute 3 modulo 7}
\horloge[pas=3,centre=$+3$]{7}` },
  { id: 'diviseurs', titre: 'Diviseurs d’un nombre', code: R`%! description {Les diviseurs de 60}
\treillis{60}` },
  { id: 'crible', titre: 'Crible d’Ératosthène', code: R`%! description {Les nombres premiers jusqu’à 50}
\crible{50}` },
  { id: 'euclide', titre: 'Algorithme d’Euclide', code: R`%! description {Des carrés de plus en plus petits}
\pavage{21}{15}` },
  { id: 'produit-matrices', titre: 'Produit de deux matrices', code: R`%! description {Une ligne fois une colonne}
\produitmatrices[case=1-2]{1,2;3,4}{5,6;7,8}` },
  { id: 'etats', titre: 'Chaîne à deux états', code: R`%! description {Deux états et leurs probabilités de passage}
\begin{tikzpicture}[node distance=2.4cm]
\node[state] (a) {$A$};
\node[state,right=of a] (b) {$B$};
\path[->] (a) edge[loop left] node {$0{,}6$} (a) edge[bend left] node[above] {$0{,}4$} (b)
  (b) edge[loop right] node {$0{,}7$} (b) edge[bend left] node[below] {$0{,}3$} (a);
\end{tikzpicture}` },
];

/** Éléments à ajouter : nom, lignes, et `dessin` si elles vont avec le tracé plutôt qu'en tête. */
export const BLOCS = [
  ['Curseur', R`%! curseur a = 1 [0:5:0.5] {$a$}`],
  ['Case à cocher', R`%! bascule v = 1 {Afficher la hauteur}`],
  ['Choix', R`%! choix m = 1 {un, deux, trois}`],
  ['Point libre', R`%! point A = (1,1) dans -3:3 -2:2 pas 0.5`],
  ['Point sur un cercle', R`%! point M = (2,0) sur cercle (0,0) 2`],
  ['Point sur une courbe', R`%! point M = (1,.5) sur courbe {(\x)^2/2} dans -3:3`],
  ['Lecture sous la figure', R`%! calcule d = 3/2
%! affiche {$d\val{\num[precision=6]{\d}}$ \\ ce que c'est}`],
  ['Calcul exact', R`%! exact f(x) = x^3 - 3x
%! exact df(x) = derive(f(x), x)
%! exact R = resous(df(x) = 0, x)
%! exact A = integre(f(x), x, 0, 1)`],
  ['Glisser pour régler le curseur', R`%! curseur c = 2 [0:5:0.5] {$c$}
% suivre c = x`],
  ['Objet à toucher', R`%! touche a = 0 {Disque}
\ifnum\a=1 \def\teinte{blue!45}\else\def\teinte{white}\fi
\filldraw[touche=a,fill=\teinte,draw=black!75,thick] (0,0) circle (.6);`, 'dessin', 'Gestes de l’élève'],
  ['Plusieurs objets à toucher', R`%! touche p = 0 fois 4 {Case}
\foreach \i in {0,...,3} { \pgfmathsetmacro{\q}{50*\p[\i]}
  \filldraw[touche={p:\i},fill=blue!\q!white,draw=black!75,thick] (\i,0) rectangle ++(1,1); }`, 'dessin', 'Gestes de l’élève'],
  ['Tuiles à poser', R`%! case K = (0,0) 1.2x.9 {premier terme}
%! case L = (2,0) {second terme}
%! tuile A = (-.4,1.8) {$x^2$}
%! tuile B = (1,1.8) {$4$}
%! tuile C = (2.4,1.8) {$4x$}
\node at (1,0) {$+$};`, 'dessin', 'Gestes de l’élève'],
  ['Réponse à écrire', R`%! saisie K = (3,0) 3x.9 {forme développée} attend {x^2+6x+9}
%! verifie {Vérifier} si \Kn
%! mission {Forme développée} : \Kjuste && \Kreduit
%! conseil {Il manque le double produit.} si K vaut {x^2+9}
%! conseil {Utilisez $(a+b)^2=a^2+2ab+b^2$.}
\node[left] at (1.4,0) {$(x+3)^2=$};`, 'dessin', 'Gestes de l’élève'],
  ['Paires à relier', R`%! prise A = (0,1.2) 1.6x.9 {$\frac12$}
%! prise B = (0,0) {$\frac34$}
%! cible K = (4,1.2) 1.6x.9 {$0{,}75$}
%! cible L = (4,0) {$0{,}5$}
%! verifie {Vérifier} si \A*\B>0
%! mission {Écritures décimales} : \A==2 && \B==1
%! conseil {Un demi, c’est la moitié de $1$.}`, 'dessin', 'Gestes de l’élève'],
  ['Bouton Vérifier', R`%! touche m = 0 {réponse 7, réponse 8}
%! verifie {Vérifier} si \m>0
%! mission {C’est la bonne réponse.} : \m==2
%! conseil {Comptez encore une fois.}
\foreach \k/\t in {1/7,2/8} { \ifnum\m=\k \def\teinte{blue!30}\else\def\teinte{white}\fi
  \filldraw[touche={m:\k},fill=\teinte,draw=blue!75!black,thick] ({1.6*\k},0) rectangle ++(1.2,.9) node[midway,black] {$\t$}; }`, 'dessin', 'Gestes de l’élève'],
  ['Phrase au survol d’un point', R`% guide M : Déplacez $M$.`],
  ['Lié à un trou de la fiche', R`% trou f : réponse exacte du trou
%! affiche {$x=2$ \\ visible une fois le trou trouvé} si \f`],
  ['Simulation', R`%! etat y=3, v=0
%! derive y=\v, v=-9.8
%! evenement \y<0 : v=-0.8*\v, y=0
%! fin \t>10`],
  ['Rotation dans l’espace', R`%! rotation az el`],
  ['Caméra centrée', R`%! camera (0,0) {1.15}`],
  ['Fenêtre fixe', R`%! vue -5:5 -3:3`],
  ['Quadrillage', R`\draw[gray,opacity=.38] (-3,-3) grid (3,3);`, 'dessin'],
  ['Axes', R`\draw[->] (-3,0) -- (3,0) node[below left] {$x$};
\draw[->] (0,-3) -- (0,3) node[below right] {$y$};`, 'dessin'],
  ['Courbe', R`\draw[blue,very thick,domain=-2:2,samples=60] plot (\x,{(\x)^2/2});`, 'dessin'],
  ['Triangle et son cercle', R`\tkzDefPoints{0/0/A,4/0/B,1/3/C}
\tkzDefTriangleCenter[circum](A,B,C) \tkzGetPoint{O}
\tkzDrawPolygon[thick](A,B,C) \tkzDrawCircle[blue](O,A)
\tkzDrawPoints(A,B,C,O) \tkzLabelPoints[below](A,B,O) \tkzLabelPoints[above](C)`, 'dessin'],
  ['Cube', R`\begin{scope}[3d view={30}{20}]
\solide[arete=2,sommets={A,B,C,D,E,F,G,H},etiquettes,fill=blue!12]{cube}
\end{scope}`, 'dessin'],
  ['Graduations en marge', R`\repere[valeurs au bord]{-2:4}{-2:4}`, 'dessin'],
  ['Repère gradué', R`\repere[complexe]{-1:5}{-1:4}`, 'dessin'],
  ['Droite graduée et intervalle', R`\droitegraduee[nom=$x$]{-4:4}
\intervalle[blue]{[-2;3[}`, 'dessin'],
  ['Arbre de probabilités', R`\arbre{$A$:$0{,}3$ {$B$:$0{,}2$,$\bar B$:$0{,}8$},$\bar A$:$0{,}7$ {$B$:$0{,}5$,$\bar B$:$0{,}5$}}`, 'dessin'],
  ['Diagramme d’ensembles', R`\venn[region=inter,univers]{$A$}{$B$}`, 'dessin'],
  ['Mouvement calculé', R`\mouvement{\t}{0:6}{x=1,v=0}{x'=\v,v'=-4*\x}
\trajectoire{\t,\x} \fill[blue] (\t,\x) circle (3pt);`, 'dessin'],
  ['Table d’une loi', R`\tableloi[nom=$+$,modulo=4,classes]{0,1,2,3}{\x+\y}`, 'dessin'],
  ['Application', R`\application[depart=$E$,arrivee=$F$,nom=$f$]{$a$,$b$,$c$}{$1$,$2$}{1/1,2/1,3/2}`, 'dessin'],
  ['Schémas reliés par des flèches', R`\begin{scope}[every node/.style={draw,rounded corners,minimum height=8mm,inner sep=6pt},node distance=12mm]
\node (a) {$x$}; \node[right=of a] (b) {$2x$}; \node[right=of b] (c) {$2x+3$};
\draw[->] (a) -- (b); \draw[->] (b) -- (c);
\end{scope}`, 'dessin', 'LaTeX des manuels'],
  ['Courbe avec pgfplots', R`\begin{axis}[axis lines=middle,xlabel=$x$,ylabel=$y$,xmin=-3,xmax=3,ymin=-2,ymax=4]
\addplot[blue,very thick,domain=-2.2:2.2,samples=60] {x^2-1};
\end{axis}`, 'dessin', 'LaTeX des manuels'],
  ['Commande de l’auteur', R`\newcommand{\marque}[3][blue]{\fill[#1] (#2) circle (2.2pt) node[above right] {#3};}
\marque{0,0}{$A$} \marque[red]{2,1}{$B$}`, 'dessin', 'LaTeX des manuels'],
  ['Calculs avant le dessin', R`\tikzmath{\a=3; \b=\a/2; \d=sqrt(\a^2+\b^2); coordinate \P; \P=(\a,\b);}
\draw[blue,thick] (0,0) -- node[above left] {$\num{\d}$} (\P) -- (\a,0) -- cycle;`, 'dessin', 'LaTeX des manuels'],
  ['Repère de l’espace (tikz-3dplot)', R`\tdplotsetmaincoords{65}{120}
\begin{scope}[tdplot_main_coords]
\draw[->] (0,0,0) -- (3,0,0) node[below left] {$x$};
\draw[->] (0,0,0) -- (0,3,0) node[right] {$y$};
\draw[->] (0,0,0) -- (0,0,3) node[above] {$z$};
\draw[blue,thick,->] (0,0,0) -- (2,2,2) node[above right] {$\vec u$};
\draw[gray,dashed] (2,0,0) -- (2,2,0) -- (0,2,0) (2,2,0) -- (2,2,2);
\end{scope}`, 'dessin', 'LaTeX des manuels'],
  ['Circuit électrique', R`\begin{circuitikz}
\draw (0,0) to[battery1,l=$E$] (0,3) to[R,l=$R$] (4,3) to[C,l=$C$] (4,0) -- (0,0);
\end{circuitikz}`, 'dessin', 'Circuits'],
  ['Amplificateur opérationnel', R`\begin{circuitikz}
\draw (0,0) node[op amp] (A) {} (A.-) to[R,l_=$R_1$] ++(-3,0) node[left] {$u_e$}
(A.-) -- ++(0,1.5) to[R,l=$R_2$] ++(2.4,0) -| (A.out) to[short,-o] ++(1,0) node[right] {$u_s$}
(A.+) -- ++(0,-.6) node[ground] {};
\end{circuitikz}`, 'dessin', 'Circuits'],
  ['Redressement par une diode', R`\begin{circuitikz}
\draw (0,0) to[sV,l=$u$] (0,3) to[D] (3,3) to[R,l=$R$,v=$u_R$] (3,0) -- (0,0);
\end{circuitikz}`, 'dessin', 'Circuits'],
];

export const AIDE = [
  ['Réglages', [
    [R`%! curseur a = 1 [0:5:0.1] {$a$}`, R`Curseur ; la valeur s'écrit \a dans la figure.`],
    [R`%! bascule v = 1 {texte}`, 'Case à cocher, de valeur 0 ou 1.'],
    [R`%! choix m = 1 {un, deux}`, R`Boutons au choix ; \m vaut 1, 2…`],
    [R`%! bouton {Relancer} : v=0, y=3`, 'Bouton qui change des variables.'],
    [R`%! rotation az el`, 'Glisser sur la figure change les deux angles.'],
    [R`% suivre a = x`, 'Glisser sur la figure règle le curseur a.']]],
  ['Expériences aléatoires', [
    [R`\urne[taille=3.4]{(0,0)}`, 'Le récipient se dessine avant son contenu.'],
    [R`\boule[couleur=green,nom={$1$}]{(0,0)}`, 'Le numéro reste solidaire de la boule.'],
    [R`\piece[angle=180]{(0,0)}{1}`, 'Pile vaut 1 et face vaut 2. Une rotation de 180° retourne la pièce.'],
    [R`\de[couleur=orange]{(1,0)}{6}`, 'Face visible du dé, de 1 à 6.'],
    [R`\eleves[colonnes=6]{(0,0)}{11}`, 'Silhouettes à compter en partant de la première place.'],
    [R`\issues[somme=7,colonnes=3]{de}{6}{2}`, 'Les six couples dont la somme vaut sept. Les faces bleues et orange distinguent les dés.']]],
  ['Caméra et lisibilité', [
    [R`%! camera (0,0) {1+.15*\u}`, 'Le centre est donné en unités du dessin. Le zoom passe de 1 à 1,15 quand u va de 0 à 1.'],
    [R`\begin{scope}[3d view={\az}{\el}]`, 'Azimut et élévation en degrés. Pour une orbite guidée, animez les angles par étapes.'],
    [R`\node[above=2pt] at (A) {$\vec u$};`, 'Choisissez le côté libre du point. Les noms u et v isolés sont agrandis de 10 %.'],
    [R`\repere[valeurs au bord]{-2:4}{-2:4}`, 'Garde les nombres en marge quand un tracé traverse les axes.']]],
  ['Points mobiles', [
    [R`%! point A = (1,2) dans -3:3 -2:2`, R`Point à déplacer ; coordonnées \Ax et \Ay.`],
    [R`… pas 0.5`, 'S’accroche à une grille.'],
    [R`… sur cercle (0,0) 2`, 'Glisse sur un cercle ; « angles 12 » pour des crans.'],
    [R`… sur segment A B`, 'Ou « sur droite A B », « sur axe x ».'],
    [R`… sur courbe {sin(deg(\x))} dans 0:6`, 'Glisse sur une courbe.'],
    [R`% guide A : Déplacez $A$.`, 'Phrase montrée quand on vise le point.'],
    [R`% aimant A : \p \q si \n`, R`Le point saute en (\p,\q) quand \n est vrai.`]]],
  ['Toucher, poser, écrire, relier, vérifier', [
    [R`%! touche a = 0 {Voyant}`, R`Un objet à toucher : \a passe de 0 à 1, puis revient. « sur 3 » : trois états, de 0 à 2.`],
    [R`\fill[touche=a] (0,0) circle (.4);`, 'L’objet dessiné qui répond au doigt : un tracé, un nœud ou tout un scope.'],
    [R`%! touche p = 0 fois 8 {Part}`, R`Huit objets, numérotés de 0 à 7. \p[3] est l’état du quatrième, \pn compte les objets allumés.`],
    [R`\fill[touche={p:\i}] …`, 'Dans une boucle, l’objet numéro i.'],
    [R`%! touche m = 0 {carte A, carte B}`, R`Un seul choix : touche={m:2} met \m à 2.`],
    [R`%! case K = (0,0) 1.2x.9 {nom}`, R`Une case vide. \K : la valeur de la tuile posée ; \Kn : son rang, 0 si la case est vide.`],
    [R`%! tuile A = (0,2) {$4x$} vaut 4`, R`Une tuile et sa place en réserve. \A : le rang de sa case, 0 en réserve.`],
    [R`\node[tuile=A,draw] at (A) {…};`, 'Votre propre dessin de la tuile, à la place du dessin prévu.'],
    [R`%! saisie K = (2,0) 3x.9 {nom} attend {5x+4}`, R`Une réponse à écrire. \Kjuste : elle est égale à 5x+4 ; \Kn : elle est lisible ; \K : sa valeur.`],
    [R`\Kreduit, \Kfactorise, \Kirreductible, \Kscientifique`, 'La forme de ce qui est écrit : 1 si elle convient, 0 sinon.'],
    [R`%! conseil {…} si K vaut {5x-4}`, 'Une erreur prévue et son conseil.'],
    [R`%! prise A = (0,0) 2x1 {médianes}`, R`Le départ d’un trait. \A : le rang de la cible reliée, 0 si aucune.`],
    [R`%! cible K = (4,0) 2x1 {centre}`, 'L’arrivée d’un trait ; « nue » : sans cadre, autour de votre dessin.'],
    [R`%! verifie {Vérifier} si \pn>0`, 'Les objectifs se jugent au bouton. La condition dit quand la réponse est complète.'],
    [R`%! conseil {Comptez les parts.} si \pn>4`, 'Montré après une réponse fausse : le premier conseil dont la condition est vraie.']]],
  ['Lectures et textes', [
    [R`%! calcule d = sqrt((\Ax)^2+(\Ay)^2)`, 'Valeur calculée, toujours à jour.'],
    [R`%! affiche {$d=\num{\d}$ \\ note} si \d>1`, 'Une case sous la figure, condition facultative.'],
    [R`\val{\num[precision=6]{\d}}`, 'Écrit « = 1,5 » ou « ≈ 0,67 » si la valeur est arrondie.'],
    [R`\cx{\num{\a}}{\num{\b}}`, 'Écrit a + bi correctement ; \\cxp ajoute les parenthèses.'],
    [R`\radian{\num{60}}`, 'Écrit π/3 (angle entier, en degrés).'],
    [R`% etape {La distance vaut $AM=\num[precision=1,zerofill]{\d}$.} : d=1 | d=4 3s`, 'Le calcul évolue sous le dessin en même temps que la figure.'],
    [R`% etape {On tourne d’un quart de tour.} : a=0 | a=90 2s`, R`Une étape de l’explication : sa phrase, puis les valeurs où la figure va en douceur. La figure s’anime seule.`],
    [R`% bilan {Donc $i^2=-1{.}$}`, R`La formule à retenir, en dernier. Dans une phrase, \bleu{…} reprend la couleur du trait dont on parle.`],
    [R`% trou f : z_B-z_A`, R`\f vaut 1 quand l'élève a trouvé ce trou, sinon 0.`],
    [R`%! mission {Obtenez $d=2$.} : abs(\d-2)<0.05`, 'Objectif validé quand la condition devient vraie.']]],
  ['Calcul exact', [
    [R`%! exact f(x) = x^3 - 3x`, R`Une fonction, à tracer avec plot (\x,{f(\x)}).`],
    [R`%! exact df(x) = derive(f(x), x)`, 'Sa dérivée. Aussi : primitive, simplifie, developpe, factorise, taylor.'],
    [R`%! exact A = integre(f(x), x, 0, a)`, 'Une intégrale ; la borne peut être un curseur.'],
    [R`%! exact R = resous(f(x) = 0, x)`, R`Toutes les solutions, pour \foreach \r in \R.`],
    [R`%! exact L = limite(sin(x)/x, x, 0)`, 'Une limite ; « inf » pour l’infini.'],
    [R`%! exact g(x) = equadiff(y' = 2y, y(0) = 1)`, 'La solution d’une équation différentielle.'],
    [R`$A\egal{A}$`, R`Écrit « = » et la valeur exacte, ou « ≈ » et une valeur approchée. \exact{A} : sans le signe.`]]],
  ['Animations', [
    [R`% etape {Voici $z$.} : a=0 | e=1`, 'À la première étape, ce qui précède « | » est l’état de départ ; la suite est jouée.'],
    [R`… : u=1, v=1 ~cascade | k=2 ~rebond 0.8s`, 'Des temps joués l’un après l’autre. Allures : lisse, lineaire, lance, pose, rebond, elastique.'],
    [R`\draw[->,trace=\u] (0,0) -- (2,1);`, 'Le trait avance quand \\u va de 0 à 1. « trace=0.3:0.6 » : une portion.'],
    [R`\node[ecris=\u] at (2,1) {$z$};`, 'Le texte s’écrit. Aussi : pousse, monte.'],
    [R`\node[vient={(0,0):\u}] at (2,1) {$z$};`, 'Part du point donné et rejoint sa place.'],
    [R`\node[pulse=\p] at (2,1) {$z$};`, 'Grossit un instant pour attirer l’œil. Aussi : cerne (un cadre), flash (des rayons), secoue, souligne.'],
    [R`\draw[devient={(0,0) circle (1):\u}] (-1,-1) rectangle (1,1);`, 'Le tracé devient l’autre tracé. Sur un nœud : devient={$x^2$:\\u}.'],
    [R`\fill[suit={(0,0) -- (3,1):\u}] (0,0) circle (3pt);`, 'L’objet parcourt le chemin.'],
    [R`\begin{scope}[deforme={\x+\y,\y:\u}]`, 'Le plan se déforme, le point (x,y) va en (x+y,y).'],
    [R`\begin{scope}[zoom={(1,1):1+\u}]`, 'Agrandit autour d’un point. Aussi : passe, un éclair le long d’un trait.']]],
  ['Géométrie', [
    [R`\tkzDefPoints{0/0/A,4/0/B,1/3/C}`, 'Place des points. Ces commandes sont celles de tkz-euclide.'],
    [R`\tkzDefTriangleCenter[circum](A,B,C) \tkzGetPoint{O}`, 'Centre du triangle : circum, in, ortho, centroid, euler…'],
    [R`\tkzDefPointBy[rotation=center O angle 60](A) \tkzGetPoint{B}`, 'Aussi : translation=from A to B, reflection=over A--B, symmetry=center O, homothety=center O ratio 2, projection=onto A--B, inversion=center O through A.'],
    [R`\tkzDefLine[mediator](A,B) \tkzGetPoints{M}{N}`, 'Aussi : bisector (A,B,C), perpendicular=through C, parallel=through C, tangent from=P.'],
    [R`\tkzInterLL(A,B)(C,D)`, 'Intersection de deux droites ; LC : droite et cercle ; CC : deux cercles.'],
    [R`\tkzDrawPolygon(A,B,C) \tkzDrawCircle(O,A)`, 'Aussi : Segments, Lines, Points, Arc, Sector, SemiCircle.'],
    [R`\tkzMarkRightAngle(A,B,C) \tkzMarkSegments[mark=||](A,B B,C)`, 'Codages : angle droit, longueurs et angles égaux.']]],
  ['Espace', [
    [R`\begin{scope}[3d view={30}{20}]`, 'Le regard : tour et hauteur, en degrés. Les arêtes cachées sont en pointillés.'],
    [R`\solide[arete=2,fill=blue!12]{cube}`, 'Aussi : pave, prisme, pyramide, tronc, tetraedre, octaedre, dodecaedre, icosaedre, cylindre, cone, sphere, tore, plan, convexe.'],
    [R`… sommets={A,B,C,D,E,F,G,H},etiquettes`, 'Nomme les sommets, puis les écrit.'],
    [R`… coupe={A,C,F},style coupe=blue`, 'Section par un plan : trois points, ou {(a,b,c):d}. « garde=dessous » enlève un morceau.'],
    [R`… patron=\u`, 'Le solide s’ouvre jusqu’à être à plat.'],
    [R`\solide[z={(\x*\x-\y*\y)/3}]{surface}`, 'Surface ; « domaine x={-2:2} », « maille={18} ».'],
    [R`\solide[profil={sqrt(\t)},domaine={0:3},axe=x,angle=\a]{revolution}`, 'Une courbe tourne autour d’un axe.']]],
  ['Schémas', [
    [R`\repere[complexe]{-1:5}{-1:4}`, 'Repère gradué du plan complexe.'],
    [R`\droitegraduee{-4:4} \intervalle[blue]{[-2;3[}`, 'Droite graduée et intervalle.'],
    [R`\arbre{$A$:$0{,}3$ {$B$:…},$\bar A$:$0{,}7$}`, 'Arbre pondéré ; les nœuds s’appellent N-1, N-1-2…'],
    [R`\chaine{$x$/$\times 3$/$\div 3$,$3x$}`, 'Étapes reliées par des flèches, et le retour.'],
    [R`\venn[region=inter]{$A$}{$B$}`, 'Régions : A, B, inter, union, diff, sym, hors.'],
    [R`\accolade{(0,0)}{(4,0)}{$n$ termes} \cote{(0,0)}{(4,0)}{$4$ cm}`, 'Accolade et cote.'],
    [R`\cercletrigo[valeurs]{60}`, 'Cercle trigonométrique, angle en degrés.'],
    [R`\champ{-\y,\x}{-2:2:.5}{-2:2:.5}`, 'Champ de vecteurs ; « pente » pour une équation différentielle.'],
    [R`\pie{45/Maths,30/Physique,25/SVT} \moustache{2,4,5,7,10} \modeleaire{$a$,$b$}{$c$}`, 'Secteurs, boîte à moustaches, modèle d’aire.']]],
  ['Comprendre pas à pas', [
    [R`\balance[penche=0]{$2x+3$}{$11$}`, 'Une équation en équilibre ; « penche=9 » : le plateau de droite est plus lourd.'],
    [R`\bande[pris=2,total={$60$ DH},valeur={$24$ DH}]{5}`, 'Modèle en barre : fractions, partages. Parts inégales : {$x$/1,$x$/1,$12$/1.6}.'],
    [R`\sauts[nom=u]{0}{3}{4}`, 'Sauts sur une droite graduée : départ, pas, nombre. Des pas différents : {5,-2}.'],
    [R`\pente{(0,1)}{2}`, 'On avance de 1, on monte de 2. « dx=2 », « noms={$1$,$a$} ».'],
    [R`\lecture[noms={$a$,$f(a)$}]{\x*\x/2}{2}`, 'De l’abscisse à la courbe, puis à l’ordonnée.'],
    [R`\antecedents[nom=$k$,solution=<]{\x*\x-1}{-2:2}{1}`, 'Solutions de f(x) = k ; « solution=< » ou « > » colore l’axe.'],
    [R`\tableausignes[produit=$P(x)$]{$-2$,$1$}{$x+2$/-0+|+, $x-1$/-|-0+}`, 'Les racines, puis les signes de chaque facteur ; « d » : valeur interdite.'],
    [R`\trianglerectangle[noms={A,B,C},angle=$\alpha$,marque=cos,mots]{4}{3}`, 'marque=cos, sin ou tan ; « cotes={$4$,$3$,$5$} » écrit les longueurs.'],
    [R`\projete[mesure,decalage=-.34,couleur=teal]{A}{B}{C}`, 'Projette C sur (AB) en H. « mesure » montre AH. « decalage » reporte la flèche parallèlement à (AB), en cm. « nom=K », « sans nom » et « sans marque » règlent les annotations.'],
    [R`\chasles[noms={A,B,C}]{(0,0),(2,1),(3,0)}`, 'Vecteurs bout à bout, puis leur somme.'],
    [R`\dichotomie[largeur=5,bas=4,ecart=1,etapes=3]{\x*\x-2}{1:2}`, 'Chaque ligne agrandit la moitié conservée. Les points orange sont les milieux testés.'],
    [R`\dichotomie[etapes=4]{\x*\x-2}{1:2}`, 'On garde à chaque fois la moitié où f change de signe.'],
    [R`… avance=\u`, 'Un pas de plus chaque fois que \\u augmente de 1.']]],
  ['Études', [
    [R`\escalier[termes=5]{sqrt(\x+2)}{0:3}{0.4}`, 'Suite u(n+1) = f(u(n)) : fonction, intervalle, premier terme.'],
    [R`\rectangles[n=8,cote=gauche]{\x*\x/5+1}{0:4}`, 'Aire approchée ; « cote=droite » ou « milieu ».'],
    [R`\racinesunite[module=2,argument=30]{5}`, 'Les 5 solutions de zⁿ = a, sur leur cercle.']]],
  ['Scènes', [
    [R`\implicite{\x*\x+4*\y*\y-4}{-3:3}{-2:2}`, 'La courbe d’équation F(x ; y) = 0.'],
    [R`\region{min(\y-\x*\x,2-\y)}{-2:2}{-1:3}`, 'Là où F(x ; y) est positif ; min pour « et », max pour « ou ».'],
    [R`\lieu{\t}{0:360}{M}{\coordinate (P) at (\t:2); \coordinate (M) at ($(A)!.5!(P)$);}`, 'La trace d’un point quand un autre bouge.'],
    [R`\secante{\x*\x/4}{1}{\h} \tangente{\x*\x/4}{1}`, 'Sécante entre a et a+h ; pour h = 0, la tangente.'],
    [R`\courants[avance=\u]{-\y,\x}{-3:3}{-2:2}`, 'Lignes de courant d’un champ, parcourues par un éclat.'],
    [R`\barres[avance=\u,marque=2]{pile/12,face/18}`, 'Barres qui poussent l’une après l’autre.'],
    [R`\reseau[marque={A-B,B-D}]{A-B/3,B-C,C-A,B-D}`, 'Graphe rangé tout seul ; « oriente » met des flèches.'],
    [R`opacity={etale(\u,\i,8)}  (hasard(\i),hasard(\i,2))`, 'Dans une boucle : départs décalés, et hasard qui ne change jamais.']]],
  ['Physique', [
    [R`\mouvement{\t}{0:8}{x=1,v=0}{x'=\v,v'=-4*\x}`, 'Résout l’équation : temps, durée, départ, dérivées. Donne \\x, \\v et les fonctions x(…), v(…).'],
    [R`\mouvement[chocs={\y<0 : y=0,v=-.8*\v}]{\t}{0:5}{y=3,v=0}{y'=\v,v'=-9.8}`, 'Avec des rebonds : « condition : nouvelles valeurs ».'],
    [R`\trajectoire[releve=.2]{\x,\y}`, 'Le chemin suivi jusqu’à l’instant \\t ; « releve » marque des points réguliers, « estompe » efface le passé.'],
    [R`\ressort{(0,0)}{(3,0)} \support{(0,-1)}{(0,1)}`, 'Un ressort qui s’étire ; un mur, un sol ou un plafond.'],
    [R`\forces[echelle=.2]{(1,1)}{(0,-9.8)/$\vec P$,(0,9.8)/$\vec R$}`, 'Des forces partant du même point.'],
    [R`\circuit[courant=\q]{pile/$E$;resistance/$R$;condensateur/$C$/.5;}`, 'Quatre côtés : gauche ; haut ; droite ; bas. « courant » fait avancer les charges.'],
    [R`\lignesdechamp{1/(-1,0),-1/(1,0)}{-3:3}{-2:2}`, 'Champ électrique : charge/(position) ; « potentiels={.5,1} » ajoute les équipotentielles.'],
    [R`\ondes[lambda=.5,rayon=\t,vitesse=.4]{(0,0)}{-3:3}{-2:2}`, 'Ondes circulaires ; une vitesse donne l’effet Doppler.'],
    [R`\refraction[n1=1,n2=1.33,avance=\u]{50}`, 'Rayon réfracté et rayon réfléchi, réflexion totale comprise.'],
    [R`\lentille[avance=\u]{2}{-3}{1}`, 'Distance focale (négative : divergente), place et taille de l’objet.'],
    [R`\gaz[n=40]{4}{3}{\t} \noyaux[lambda=.3]{60}{\t}`, 'Molécules dans une boîte ; noyaux qui se désintègrent, \\restants les compte.']]],
  ['Algèbre et arithmétique', [
    [R`\tableloi[nom=$\times$,modulo=5,classes,marque=1]{1,2,3,4}{\x*\y}`, 'Table calculée. Écrite à la main : {e,a}{e,a;a,e}.'],
    [R`\horloge[pas=3]{7}`, 'Classes modulo 7, en ajoutant 3. « fois=2 » multiplie par 2.'],
    [R`\treillis[marque={1,2,6}]{12}`, 'Diviseurs reliés entre eux.'],
    [R`\crible{50} \pavage{21}{15}`, 'Nombres premiers ; algorithme d’Euclide avec des carrés.'],
    [R`\produitmatrices[case=1-2]{1,2;3,4}{5,6;7,8}`, 'Une ligne fois une colonne.'],
    [R`\application[nom=$f$]{$a$,$b$}{$1$,$2$}{1/1,2/1}`, 'Flèches entre deux ensembles.'],
    [R`… avance=\u`, 'Le schéma se construit quand \\u augmente.']]],
  ['Maths dans une étiquette', [
    [R`\node {$\qty{9.8}{\metre\per\second\squared}$};`, 'Unités. Aussi \\ce{H2O}, \\systeme{x+y=1,x-y=3}, \\polylongdiv, \\opdiv, \\dv{f}{x}.']]],
  ['Repères et diagrammes', [
    [R`\begin{semilogyaxis} \begin{polaraxis} \begin{groupplot}`, 'Échelle logarithmique, repère polaire, repères alignés.'],
    [R`\addplot3[surf,domain=-2:2,samples=17] {x^2-y^2};`, 'Surface ; aussi mesh, contour gnuplot, quiver.'],
    [R`\begin{tikzcd} A \arrow[r,"f"] & B \end{tikzcd}`, 'Diagramme de flèches. Un code copié de quiver.app marche tel quel.'],
    [R`… two heads, hook, dashed, crossing over, bend left`, 'Styles des flèches ; « crossing over » passe devant.'],
    [R`\xymatrix{A \ar[r]^f \ar'[d][dd] & B \\ …}`, 'Écriture xy-pic ; \\ar’[d][dd] passe derrière ce qu’elle croise.'],
    [R`\graph {a -> {b,c} -> d};`, 'Graphe ; subgraph K_n[n=5] pour un graphe complet.'],
    [R`\node[state] (a) {$A$}; \path (a) edge[loop above] (a);`, 'Automate, chaîne de Markov.']]],
  ['LaTeX collé tel quel', [
    [R`\documentclass{standalone} … \begin{document} … \end{document}`, 'Un document entier se colle ou s’ouvre comme il est. Il garde les couleurs de LaTeX ; « Couleurs de LaTeX » revient à celles de l’application.'],
    [R`\newcommand  \def  \NewDocumentCommand  \newif  \tikzset`, 'Les commandes, les conditions et les styles de l’auteur fonctionnent, dans un tracé comme dans un texte.'],
    [R`\tikzmath{…}  \pgfmathsetmacro  \foreach … [evaluate=…]`, 'Calculs et boucles avant le dessin.'],
    [R`\tdplotsetmaincoords{70}{110}`, 'Repère de l’espace de tikz-3dplot : plans tournés, arcs, coordonnées sphériques.'],
    [R`\begin{circuitikz} \draw (0,0) to[R,l=$R$,i=$i$] (3,0); \end{circuitikz}`, 'Circuits : R, L, C, battery1, V, I, D, led, lampe, interrupteurs, op amp, transistors, portes logiques.'],
    [R`%! tolerant`, 'Garde la figure sans les lignes que le moteur ne lit pas. Le bouton « Garder la figure ainsi » l’écrit pour vous.'],
    [R`%! couleurs natives`, 'Le bleu, le rouge et le vert de LaTeX au lieu de ceux de l’application. « couleurs theme » : l’inverse.']]],
  ['Simulations', [
    [R`%! etat x=0, v=3`, 'Valeurs de départ.'],
    [R`%! derive x=\v, v=-\x`, R`Équations différentielles ; \t est le temps.`],
    [R`%! conserve E = (\v)^2/2+(\x)^2/2`, 'Une grandeur qui doit rester constante : le contrôle le vérifie.'],
    [R`%! evenement \x<0 : v=-\v`, 'Agit à l’instant où la condition devient vraie.'],
    [R`%! chaque 0.1 : n=\n+1`, 'Mise à jour régulière ; rnd tire au hasard.'],
    [R`%! trace (\t,\x) [blue]`, 'Laisse une trace ; « points » pour un nuage.'],
    [R`%! fin \t>10`, 'Arrêt. Aussi : boucle 6.28, vitesse 2, depart.']]],
  ['Cadre', [
    [R`%! vue -1:10 0:100 cadre 3:2`, 'Chaque axe prend sa propre échelle et la figure remplit un cadre 3:2.'],
    [R`%! vue -5:5 -3:3`, 'Fenêtre fixe, conseillée pour une figure qui bouge.'],
    [R`%! etiquettes fixes`, 'Le moteur écarte seul les noms des traits ; cette ligne les laisse là où vous les avez mis.'],
    [R`%! description {Cercle et tangente}`, 'Texte lu par les lecteurs d’écran.']]],
];

/**
 * Ce que la fiche garde : une figure du chapitre non modifiée reste une référence à son
 * fichier ; sinon le code est écrit dans la fiche. `null` retire le champ.
 */
/** Une scène Manim : son texte, ou le nom de son fichier s'il n'a pas changé ; le cadre et le récit viennent de la scène lue. */
export function sceneAEnregistrer(source, code, alt, film) {
  const chapitre = source?.type === 'chapitre' && code === source.code;
  return { kind: 'manim', ref: chapitre ? source.id : null, code: chapitre ? null : code, alt, aspect: Math.round((film.cadre[0] / film.cadre[1]) * 1e4) / 1e4, recit: film.type === 'figure' ? null : true };
}
export function aEnregistrer(source, code, alt) {
  const chapitre = source?.type === 'chapitre';
  return { kind: 'tikz', ref: chapitre ? source.id : null, code: chapitre && code === source.code ? null : code, alt };
}

/**
 * La même figure, comme média d'un exercice, d'un quiz ou d'un bloc : son fichier (`src`) si rien n'a changé, sinon son code.
 * Le cadre donne la place à garder ; deux étapes et plus font une figure racontée.
 */
export function enMedia(source, figure, code, D, C, origine = null) {
  const intacte = code === source?.code, src = intacte ? source.src || origine : null, [a, b, c, d] = D.vue || [];
  return { src: src || null, code: src ? null : code, alt: figure.alt, aspect: D.vue ? Math.round(((b - a) / (d - c)) * 1000) / 1000 : null, recit: C.etape.length > 1 || null };
}
