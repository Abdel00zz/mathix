/* Algèbre, plusieurs variables, géométrie différentielle : des résultats du supérieur, un par figure.
   Le texte de chaque étape se lit sous le dessin ; aucune formule de calcul dans l'image. */
const r = String.raw;
const fig = (groupe, id, titre, description, code) => ({ id, groupe, titre, code: `%! description {${description}}\n${code}` });

const GALOIS = 'Groupes de Galois', QUOTIENTS = 'Groupes quotients', VARIABLES = 'Plusieurs variables', COURBURE = 'Géométrie différentielle', PHYSIQUE = 'Physique', ESPACE = 'Espace';

const algebre = [
  fig(GALOIS, 'galois-correspondance', 'La correspondance de Galois', 'Les sous-groupes de D4 en haut, les corps intermédiaires en bas. Un sous-groupe et son corps fixe occupent la même place. Quand le groupe grandit, le corps diminue. Ici α est la racine quatrième de 2, et β vaut (1 + i)α.', r`\sousgroupes[renverse,largeur=1.53,hauteur=1.32,marque={1,3,8,10}]{D4}
\begin{scope}[yshift=-4.95cm]
\sousgroupes[renverse,largeur=1.53,hauteur=1.32,marque={1,3,8,10},noms={$\mathbb{Q}(\alpha,i)$,$\mathbb{Q}(\sqrt2,i)$,$\mathbb{Q}(\alpha)$,$\mathbb{Q}(i\alpha)$,$\mathbb{Q}(\beta)$,$\mathbb{Q}(\bar\beta)$,$\mathbb{Q}(i)$,$\mathbb{Q}(\sqrt2)$,$\mathbb{Q}(i\sqrt2)$,$\mathbb{Q}$}]{D4}
\end{scope}`),
  fig(GALOIS, 'galois-racines', 'Le groupe agit sur les racines', 'Les quatre racines de x puissance 4 moins 2 forment un carré. La rotation r les fait tourner, la conjugaison s échange deux racines opposées.', r`%! vue -2.9:2.9 -2.6:2.6
\draw[->,gray] (-2.7,0) -- (2.7,0); \draw[->,gray] (0,-2.4) -- (0,2.4);
\draw[gray!60,thin] (0,0) circle (1.8);
\filldraw[fill=blue!8,draw=blue,thick] (0:1.8) -- (90:1.8) -- (180:1.8) -- (270:1.8) -- cycle;
\foreach \t in {0,90,180,270} \draw[->,orange,thick] (\t+13:2.12) arc (\t+13:\t+77:2.12);
\draw[<->,teal,thick,densely dashed] (.16,1.45) to[bend left=24] (.16,-1.45);
\node[orange] at (45:2.42) {$r$}; \node[teal] at (.8,.5) {$s$};
\foreach \t in {0,90,180,270} \filldraw[fill=white,draw=blue,thick] (\t:1.8) circle (2.6pt);
\node[below right=3pt] at (0:1.8) {$\alpha$}; \node[above left=3pt] at (90:1.8) {$i\alpha$};
\node[below left=3pt] at (180:1.8) {$-\alpha$}; \node[below left=3pt] at (270:1.8) {$-i\alpha$};`),
  fig(GALOIS, 'galois-biquadratique', 'Trois corps entre ℚ et ℚ(√2, √3)', 'Le groupe de Galois est le groupe de Klein. Ses trois sous-groupes d’ordre 2 donnent trois corps quadratiques, et pas un de plus.', r`\hasse[indices,hauteur=1.5]{Q/$\mathbb{Q}$,A/$\mathbb{Q}(\sqrt2)$,B/$\mathbb{Q}(\sqrt3)$,C/$\mathbb{Q}(\sqrt6)$,K/{$\mathbb{Q}(\sqrt2,\sqrt3)$}}{Q-A/2,Q-B/2,Q-C/2,A-K/2,B-K/2,C-K/2}`),
  fig(GALOIS, 'galois-periodes', 'Deux sommes de racines de l’unité', 'Les six racines septièmes autres que 1 se partagent en deux triangles, échangés par la conjugaison. Leurs sommes, marquées sur la droite en pointillés, sont deux nombres conjugués, solutions d’une équation du second degré.', r`%! vue -2.6:2.9 -2.55:2.55
\draw[->,gray] (-2.5,0) -- (2.7,0); \draw[->,gray] (0,-2.4) -- (0,2.4);
\draw[gray!60,thin] (0,0) circle (1.6);
\draw[gray,densely dashed] (-.8,-2.35) -- (-.8,2.35);
\foreach \c/\a/\b/\d in {blue/1/2/4,orange/3/5/6} \filldraw[fill=\c,fill opacity=.1,draw=\c,thick] ({360*\a/7}:1.6) -- ({360*\b/7}:1.6) -- ({360*\d/7}:1.6) -- cycle;
\foreach \k in {1,2,4} \fill[blue] ({360*\k/7}:1.6) circle (2.2pt) node[shift={({360*\k/7}:.3)}] {$\zeta\ifnum\k>1 ^{\k}\fi$};
\foreach \k in {3,5,6} \fill[orange] ({360*\k/7}:1.6) circle (2.2pt) node[shift={({360*\k/7}:.3)}] {$\zeta^{\k}$};
\fill (1.6,0) circle (1.8pt) node[below right=2pt] {$1$};
\filldraw[fill=blue,draw=white,thick] (-.8,2.117) circle (3.4pt) node[left=4pt] {$\eta$}; \filldraw[fill=orange,draw=white,thick] (-.8,-2.117) circle (3.4pt) node[left=4pt] {$\bar\eta$};`),
  fig(GALOIS, 'galois-resoluble', 'Pourquoi le degré 5 résiste', 'La chaîne de S4 descend par des quotients cycliques d’ordre 2, 3, 2, 2. Celle de S5 bute sur A5, qui est simple et non commutatif.', r`\begin{scope}[every node/.style={inner sep=4pt}]
\foreach \t/\y in {S_4/0,A_4/-1.2,V_4/-2.4,C_2/-3.6} \node[draw=blue,fill=blue!8,rounded corners=4pt,minimum width=10mm] at (0,\y) {$\t$};
\node[draw=blue,fill=blue!8,rounded corners=4pt,minimum width=10mm] at (0,-4.8) {$\{e\}$};
\foreach \q/\y in {2/-.6,3/-1.8,2/-3,2/-4.2} { \draw[blue,thick] (0,\y+.3) -- (0,\y-.3); \node[blue,right] at (.05,\y) {$C_{\q}$}; }
\node[draw=blue,fill=blue!8,rounded corners=4pt,minimum width=10mm] at (3,0) {$S_5$};
\node[draw=orange,fill=orange!12,rounded corners=4pt,minimum width=10mm] at (3,-1.2) {$A_5$};
\node[draw=orange,fill=orange!12,rounded corners=4pt,minimum width=10mm] at (3,-4.8) {$\{e\}$};
\draw[blue,thick] (3,-.3) -- (3,-.9); \node[blue,right] at (3.05,-.6) {$C_2$};
\draw[orange,very thick,densely dashed] (3,-1.5) -- (3,-4.5); \node[orange,right] at (3.05,-3) {$A_5$};
\end{scope}`),
  fig(GALOIS, 'galois-s4', 'Les sous-groupes de S₄', 'Un nœud par famille de sous-groupes conjugués, avec leur nombre. Les cases bleues sont les sous-groupes distingués.', r`\sousgroupes[classes,distingues,etiquettes=type,hauteur=1.35]{S4}`),

  fig(QUOTIENTS, 'quotient-table', 'De la table du groupe à celle du quotient', 'La table de D4 est rangée par classes modulo le centre. Chaque bloc a une seule couleur, donc les classes se multiplient entre elles.', r`%! curseur a = 2 [0:2:0.05] {Rangement}
% etape {Voici la table de $D_4$. Une couleur par classe modulo le centre.} : a=0 | 1.2s
% etape {On range les classes côte à côte. Chaque bloc prend \bleu{une seule couleur}.} : a=1 3s
% bilan {Les classes se multiplient entre elles : c’est la table du \textbf{groupe quotient}.} : a=2 2s
\tablegroupe[quotient=centre,avance=\a]{D4}`),
  fig(QUOTIENTS, 'quotient-cayley', 'Un graphe qui se replie', 'Dans le graphe de D4, deux points de même couleur se rejoignent. Il reste les quatre classes modulo le centre.', r`%! vue -2.9:2.9 -2.7:2.7
%! curseur a = 0 [0:1:0.05] {Repli}
% etape {Chaque point est un élément de $D_4$. Deux éléments de même couleur sont dans la même classe.} : a=0 | 1.2s
% bilan {Chaque classe devient un point. Les flèches restent compatibles : c’est le graphe du \textbf{quotient}.} : a=1 3.5s
\cayley[classes=centre,contracte=\a]{D4}`),
  fig(QUOTIENTS, 'quotient-classes', 'Classes à gauche, classes à droite', 'Dans S3, le sous-groupe engendré par (1 2) donne deux partages différents. Il n’est pas distingué, donc il n’y a pas de groupe quotient.', r`\foreach \x/\t/\c/\d in {0/$gH$/orange/teal,3.6/$Hg$/teal/orange} {
\begin{scope}[xshift=\x cm,every node/.style={rounded corners=5pt,minimum width=12mm,minimum height=6.5mm,inner sep=2pt}]
\node[draw=blue,fill=blue!16] at (0,0) {$e$}; \node[draw=blue,fill=blue!16] at (1.5,0) {$(1\,2)$};
\node[draw=orange,fill=orange!18] at (0,-.95) {$(1\,3)$}; \node[draw=\c,fill=\c!18] at (1.5,-.95) {$(1\,2\,3)$};
\node[draw=teal,fill=teal!18] at (0,-1.9) {$(2\,3)$}; \node[draw=\d,fill=\d!18] at (1.5,-1.9) {$(1\,3\,2)$};
\node at (.75,.8) {\t};
\end{scope}}`),
  fig(QUOTIENTS, 'quotient-isomorphisme', 'Le premier théorème d’isomorphisme', 'Le morphisme de Z/12Z multiplie par 3. Chaque colonne est une classe modulo le noyau et n’a qu’une seule image. Les classes et les images se correspondent une à une.', r`\foreach \i/\c in {0/blue,1/orange,2/teal,3/violet} {
\filldraw[fill=\c!12,draw=\c,rounded corners=7pt] (\i*1.25-.42,-.42) rectangle (\i*1.25+.42,2.02);
\foreach \j in {0,1,2} \node at (\i*1.25,1.6-\j*.8) {$\pgfmathprintnumber{\numexpr\i+4*\j\relax}$};
\draw[->,\c,thick] (\i*1.25,-.55) -- (\i*1.25,-1.65);
\node[circle,draw=\c,fill=\c!26,minimum size=7.5mm,inner sep=1pt] at (\i*1.25,-2.1) {$\pgfmathprintnumber{\numexpr3*\i\relax}$}; }
\node[left] at (-.6,.8) {$G$}; \node[left] at (-.6,-1.1) {$f$}; \node[left] at (-.6,-2.1) {$\operatorname{Im} f$};
\node[blue] at (0,2.35) {$\ker f$};`),
  fig(QUOTIENTS, 'quotient-cercle', 'La droite enroulée sur le cercle', 'La droite réelle s’enroule en hélice au-dessus du cercle. Deux réels qui diffèrent d’un entier tombent sur le même point : c’est le quotient de R par Z.', r`%! vue -2.7:2.7 -2.2:3.2
\begin{scope}[3d view={30}{24}]
\filldraw[fill=blue!8,draw=blue,thick] plot[domain=0:360,samples=73] ({1.7*cos(\x)},{1.7*sin(\x)},-1.4) -- cycle;
\draw[gray,densely dashed] ({1.7*cos(290)},{1.7*sin(290)},{290/360*1.15-1.15}) -- ({1.7*cos(290)},{1.7*sin(290)},-1.4);
\draw[gray,densely dashed] ({1.7*cos(290)},{1.7*sin(290)},{290/360*1.15-1.15}) -- ({1.7*cos(290)},{1.7*sin(290)},{290/360*1.15+1.15});
\courbeespace[orange]{1.7*cos(\t),1.7*sin(\t),\t/360*1.15-1.15}{100:1060}
\foreach \k in {0,1,2} \fill[orange] ({1.7*cos(290)},{1.7*sin(290)},{(290/360+\k-1)*1.15}) circle (2.2pt);
\node[right=4pt] at ({1.7*cos(290)},{1.7*sin(290)},{(290/360-1)*1.15}) {$x$};
\node[right=4pt] at ({1.7*cos(290)},{1.7*sin(290)},{(290/360)*1.15}) {$x+1$};
\node[right=4pt] at ({1.7*cos(290)},{1.7*sin(290)},{(290/360+1)*1.15}) {$x+2$};
\fill[blue] ({1.7*cos(290)},{1.7*sin(290)},-1.4) circle (2.4pt) node[below=3pt] {$\bar x$};
\end{scope}`),
  fig(QUOTIENTS, 'quotient-tore', 'Un carré recollé en tore', 'On recolle les bords opposés d’un carré. Le premier recollement donne un cylindre, le second donne un tore.', r`%! vue -3.4:3.2 -2.4:2.4
%! curseur a = 2 [0:2:0.05] {Recollement}
%! calcule c = max(.002,min(1,\a))
%! calcule q = max(.002,min(1,\a-1))
%! calcule R = .62+1.18*\q
%! calcule p = .62+.13*\q
% etape {Un carré. Les côtés de même couleur sont identifiés.} : a=0 | 1.2s
% etape {On recolle les côtés \bleu{bleus} : le carré devient un cylindre.} : a=1 3s
% bilan {On étire le cylindre et on recolle les cercles \orange{orange}. Le quotient du plan par $\mathbb{Z}^2$ est un \textbf{tore}.} : a=2 3.4s
\begin{scope}[3d view={28}{38}]
\solide[x={(\R/\q+\p/\c*sin(\c*\v))*sin(\q*\u)},y={(\R/\q+\p/\c*sin(\c*\v))*cos(\q*\u)-\R/\q*(1-\q)},z={\p/\c*(1-cos(\c*\v))-\p},domaine u={-180:180},domaine v={-180:180},maille={60,30},reseau={16,8},nom=T,fill=blue!10,draw=gray]{nappe}
\courbenappe[blue,very thick]{T}{\t,-180}{-180:180}
\courbenappe[blue,very thick]{T}{\t,180}{-180:180}
\courbenappe[orange,very thick]{T}{-180,\t}{-180:180}
\courbenappe[orange,very thick]{T}{180,\t}{-180:180}
\end{scope}`),
];

const analyse = [
  fig(VARIABLES, 'derivees-partielles', 'Deux dérivées partielles, deux pentes', 'Par le point M passent deux coupes de la surface. Chaque dérivée partielle est la pente de la tangente à l’une des coupes.', r`%! vue -3.1:3.3 -1.9:3
\begin{scope}[3d view={35}{24}]
\solide[z={2-(\x*\x+1.4*\y*\y)/3},domaine x={-1.9:1.9},domaine y={-1.9:1.9},nom=S,fill=blue!12,draw=gray]{surface}
\courbenappe[blue,very thick]{S}{\t,-.7}{-1.9:1.9}
\courbenappe[orange,very thick]{S}{.7,\t}{-1.9:1.9}
\pointnappe[taille=1.35]{S}{.7,-.7}{M}
\draw[blue,thick,->] (M) -- (M-u); \draw[orange,thick,->] (M) -- (M-v);
\node[left=4pt] at (M) {$M$};
\end{scope}`),
  fig(VARIABLES, 'plan-tangent', 'Le plan tangent', 'Le plan contient les tangentes aux deux coupes. Le vecteur normal lui est perpendiculaire. Près de M, la surface et le plan se confondent.', r`%! vue -3.1:3.3 -1.9:3.3
\begin{scope}[3d view={35}{20}]
\solide[z={2-(\x*\x+1.4*\y*\y)/3},domaine x={-1.9:1.9},domaine y={-1.9:1.9},nom=S,fill=blue!14,draw=blue]{surface}
\plantangent[taille=1.15]{S}{.7,-.7}
\pointnappe[taille=1.2]{S}{.7,-.7}{M}
\draw[teal,very thick,->] (M) -- (M-n) node[right=2pt] {$\vec n$};
\node[below=2pt] at (M) {$M$};
\end{scope}`),
  fig(VARIABLES, 'lignes-niveau', 'Du relief à la carte', 'Une ligne de niveau réunit les points de même altitude. Posées à plat, ces lignes forment la carte du relief. Plus elles sont serrées, plus la pente est forte.', r`%! vue -3.3:3.3 -3.3:2.3
\begin{scope}[3d view={30}{30}]
\solide[z={1.9*exp(-1.1*((\x+.9)^2+\y*\y))+1.2*exp(-1.3*((\x-1.1)^2+(\y-.3)^2))},domaine x={-2.4:2.4},domaine y={-2:2},maille={56,48},nom=S,couleur=hauteur,reseau=non,draw=gray]{surface}
\lignesniveau[blue]{S}{.3,.6,.9,1.2,1.5,1.8}
\draw[gray] (-2.4,-2,-2.2) -- (2.4,-2,-2.2) -- (2.4,2,-2.2) -- (-2.4,2,-2.2) -- cycle;
\lignesniveau[blue,sol=-2.2]{S}{.3,.6,.9,1.2,1.5,1.8}
\end{scope}`),
  fig(VARIABLES, 'gradient', 'Le gradient coupe les lignes de niveau à angle droit', 'Vue de dessus d’un relief. En chaque point, le gradient est perpendiculaire à la ligne de niveau et montre la plus forte montée.', r`%! vue -2.9:2.9 -2.3:2.3
\begin{scope}[3d view={0}{90}]
\solide[z={2-(\x*\x+2*\y*\y)/3},domaine x={-2.7:2.7},domaine y={-2.1:2.1},maille={72,56},nom=S,couleur=hauteur,reseau=non,ombrage=non,contour=non,bord=non]{surface}
\lignesniveau[gray]{S}{-2,-1,-.2,.4,.9,1.3,1.6,1.85}
\end{scope}
\foreach \t in {20,65,115,160,200,245,295,340} {
\coordinate (P) at ({1.817*cos(\t)},{1.285*sin(\t)});
\draw[->,orange,very thick] (P) -- ++({-.42*1.817*cos(\t)},{-.84*1.285*sin(\t)}); \fill (P) circle (1.7pt); }`),
  fig(VARIABLES, 'points-critiques', 'Sommet, creux et col', 'Aux trois points marqués, le plan tangent est horizontal. Au sommet la surface descend de tous côtés, au creux elle monte, au col elle fait les deux.', r`%! vue -3.2:3.2 -2.5:2.5
\begin{scope}[3d view={32}{44}]
\solide[z={-.62*(sin(90*\x)+sin(90*\y))},domaine x={-2:2},domaine y={-2:2},maille={48,48},nom=S,couleur=hauteur,draw=gray]{surface}
\pointnappe[sans point]{S}{-1,-1}{A} \pointnappe[sans point]{S}{1,1}{B} \pointnappe[sans point]{S}{1,-1}{C}
\end{scope}
\foreach \p/\c/\t in {A/orange/sommet,B/blue/creux,C/teal/col} \filldraw[fill=\c,draw=white,thick] (\p) circle (3.2pt) node[above=4pt,black] {\small \t};`),
  fig(VARIABLES, 'lagrange', 'Extremum sous contrainte', 'On cherche le plus haut niveau atteint sur l’ellipse orange. Au point M, l’ellipse touche une ligne de niveau : les deux gradients ont la même direction.', r`%! vue -.45:3.6 -.45:2.7
\begin{scope}
\clip (0,0) rectangle (3.4,2.5);
\foreach \c in {.45,1.8,2.4,3.2} \draw[gray] plot[domain=.12:3.4,samples=90] (\x,{\c/\x});
\draw[blue,very thick] plot[domain=.3:3.4,samples=90] (\x,{1.25/\x});
\end{scope}
\draw[->,gray] (-.2,0) -- (3.5,0); \draw[->,gray] (0,-.2) -- (0,2.6);
\draw[orange,very thick] plot[domain=0:90,samples=60] ({2.5*cos(\x)},{sin(\x)});
\coordinate (M) at (1.7678,.7071);
\draw[->,blue,thick] (M) -- ++(.4,1); \draw[->,orange,thick] (M) -- ++(.24,.6);
\filldraw[fill=black,draw=white,thick] (M) circle (2.6pt); \node[below left=3pt] at (M) {$M$};`),
  fig(VARIABLES, 'sans-limite', 'Une fonction sans limite à l’origine', 'Sur chaque droite passant par l’origine, la fonction garde une valeur constante. Cette valeur change avec la droite, donc il n’y a pas de limite.', r`%! vue -2.9:2.9 -2.2:2.2
\begin{scope}[3d view={25}{32}]
\solide[x={\u*cos(\v)},y={\u*sin(\v)},z={2.4*sin(\v)*cos(\v)},domaine u={.02:2.2},domaine v={0:360},maille={16,96},reseau={5,24},nom=S,couleur=hauteur,draw=gray]{nappe}
\courbenappe[orange,very thick]{S}{\t,225}{.02:2.2}
\courbenappe[blue,very thick]{S}{\t,315}{.02:2.2}
\courbenappe[teal,very thick]{S}{\t,270}{.02:2.2}
\end{scope}`),
  fig(VARIABLES, 'integrale-double', 'Un volume découpé en colonnes', 'Chaque colonne a pour hauteur la valeur de la fonction. Plus la grille est fine, plus la somme des colonnes approche le volume sous la surface.', r`%! vue -3.1:3.1 -1.5:3.3
%! curseur n = 6 [2:10:1] {$n$}
\begin{scope}[3d view={30}{26}]
\foreach \j in {\n,...,1} \foreach \i in {1,...,\n} {
\pgfmathsetmacro\h{3.4/\n} \pgfmathsetmacro\a{-1.7+(\i-1)*\h} \pgfmathsetmacro\b{-1.7+(\j-1)*\h}
\pgfmathsetmacro\z{2.3-((\a+\h/2)^2+(\b+\h/2)^2)/3.2}
\filldraw[fill=blue!16,draw=blue,line join=round,very thin] (\a,\b,0) -- (\a+\h,\b,0) -- (\a+\h,\b,\z) -- (\a,\b,\z) -- cycle;
\filldraw[fill=blue!34,draw=blue,line join=round,very thin] (\a+\h,\b,0) -- (\a+\h,\b+\h,0) -- (\a+\h,\b+\h,\z) -- (\a+\h,\b,\z) -- cycle;
\filldraw[fill=blue!7,draw=blue,line join=round,very thin] (\a,\b,\z) -- (\a+\h,\b,\z) -- (\a+\h,\b+\h,\z) -- (\a,\b+\h,\z) -- cycle; }
\end{scope}`),
  fig(VARIABLES, 'element-volume', 'Une colonne de volume', 'La colonne orange a pour base un petit morceau de la région R. Sa hauteur est la valeur de la fonction. En ajoutant toutes ces colonnes, on obtient le volume sous la surface.', r`%! vue -2.9:3.7 -2:3.6
%! curseur a = 1.55 [0.7:2:0.05] {$x$}
%! curseur b = 1.7 [0.9:2.4:0.05] {$y$}
\begin{scope}[3d view={122}{20}]
\tikzmath{function f(\s,\t) {return 2.35+.3*sin(38*\s+58*\t);};}
\pgfmathsetmacro\d{.24}
\draw[->,darkgray,semithick] (0,0,0) -- (3.1,0,0) node[below left] {$x$};
\draw[->,darkgray,semithick] (0,0,0) -- (0,3.4,0) node[right] {$y$};
\draw[->,darkgray,semithick] (0,0,0) -- (0,0,3.3) node[above] {$z$};
\filldraw[fill=gray!16,draw=gray] (.7,.9,0) -- (2.24,.9,0) -- (2.24,2.64,0) -- (.7,2.64,0) -- cycle;
\foreach \s/\t in {.7/.9,2.24/.9,2.24/2.64,.7/2.64} \draw[gray,densely dashed] (\s,\t,0) -- (\s,\t,{f(\s,\t)});
\filldraw[fill=orange!55,draw=orange,line join=round] (\a+\d,\b,0) -- (\a+\d,\b+\d,0) -- (\a+\d,\b+\d,{f(\a+\d,\b+\d)}) -- (\a+\d,\b,{f(\a+\d,\b)}) -- cycle;
\filldraw[fill=orange!30,draw=orange,line join=round] (\a,\b+\d,0) -- (\a+\d,\b+\d,0) -- (\a+\d,\b+\d,{f(\a+\d,\b+\d)}) -- (\a,\b+\d,{f(\a,\b+\d)}) -- cycle;
\solide[z={2.35+.3*sin(38*\x+58*\y)},domaine x={0:2.8},domaine y={0:3.1},nom=S,fill=blue!16,fill opacity=.55,draw=blue,reseau={10,10}]{surface}
\draw[blue,very thick] plot[domain=.7:2.24,variable=\t] (\t,.9,{f(\t,.9)}) -- plot[domain=.9:2.64,variable=\t] (2.24,\t,{f(2.24,\t)}) -- plot[domain=2.24:.7,variable=\t] (\t,2.64,{f(\t,2.64)}) -- plot[domain=2.64:.9,variable=\t] (.7,\t,{f(.7,\t)});
\filldraw[fill=orange!18,draw=orange,line join=round] (\a,\b,{f(\a,\b)}) -- (\a+\d,\b,{f(\a+\d,\b)}) -- (\a+\d,\b+\d,{f(\a+\d,\b+\d)}) -- (\a,\b+\d,{f(\a,\b+\d)}) -- cycle;
\node[orange,left=2pt] at (\a+\d,\b,1.2) {$\mathrm{d}V$};
\node at (1,2.35,0) {$R$};
\end{scope}`),
];

const courbure = [
  fig(COURBURE, 'frenet', 'Le repère de Frenet', 'La tangente montre où va la courbe, la normale vers où elle tourne. La binormale est perpendiculaire aux deux : elle suit la sortie hors du plan.', r`%! vue -2.7:2.7 -1.4:3.1
%! curseur t = 330 [60:640:5] {Position}
\begin{scope}[3d view={30}{25}]
\courbeespace[gray]{1.7*cos(\t),1.7*sin(\t),\t/300}{0:720}
\frenet[taille=1.05]{1.7*cos(\t),1.7*sin(\t),\t/300}{\t}
\end{scope}`),
  fig(COURBURE, 'cercle-osculateur', 'Le cercle osculateur et la développée', 'En M, ce cercle épouse l’ellipse mieux que tout autre. Quand M parcourt l’ellipse, son centre décrit la courbe bleue : la développée.', r`%! vue -2.9:2.9 -2.7:2.7
%! curseur t = 28 [0:360:2] {Position de $M$}
\frenet[cercle,rayon,sans noms,nom=F,taille=.01]{2.5*cos(\t),1.6*sin(\t)}{\t}
\draw[very thick] (0,0) ellipse (2.5 and 1.6);
\draw[blue,thick] plot[domain=0:360,samples=121] ({1.476*cos(\x)^3},{-2.306*sin(\x)^3});
\filldraw[fill=black,draw=white,thick] (F) circle (3pt); \filldraw[fill=orange,draw=white,thick] (F-c) circle (3pt);
\node at ($(F)!-.36cm!(F-c)$) {$M$};`),
  fig(COURBURE, 'courbure-gauss', 'Le signe de la courbure de Gauss', 'Sur la partie extérieure du tore, la surface se courbe du même côté dans toutes les directions. À l’intérieur, elle ressemble à une selle. Les cercles rouges séparent les deux zones.', r`%! vue -3.1:3.1 -2.5:2.5
%! etiquettes fixes
\begin{scope}[3d view={30}{42}]
\solide[rayon=2,petit rayon=.85,nom=T,couleur=courbure,draw=gray]{tore}
\courbenappe[red,very thick]{T}{\t,90}{0:360}
\courbenappe[red,very thick]{T}{\t,-90}{0:360}
\end{scope}
\begin{scope}[3d view={30}{42}]
\pointnappe[sans point]{T}{-62,28}{P} \pointnappe[sans point]{T}{118,150}{N}
\end{scope}
\node[orange] at (P) {\small $K>0$}; \node[blue] at (N) {\small $K<0$};`),
  fig(COURBURE, 'application-gauss', 'L’application de Gauss', 'On transporte les vecteurs normaux de la surface au centre d’une sphère. L’aire couverte sur la sphère mesure la courbure totale du morceau.', r`%! vue -3.4:3.4 -1.9:2.3
\begin{scope}[xshift=-1.7cm,3d view={30}{25}]
\solide[z={.9-.34*(\x*\x+\y*\y)},domaine x={-1.2:1.2},domaine y={-1.2:1.2},nom=S,fill=blue!14,draw=blue]{surface}
\foreach \a/\b in {-.8/-.8,.8/-.8,.8/.8,0/0,-.8/.8} { \pointnappe[taille=.75]{S}{\a,\b}{P} \draw[->,orange,thick] (P) -- (P-n); }
\end{scope}
\begin{scope}[xshift=1.75cm,3d view={30}{25}]
\solide[rayon=1.35,fill=gray!8,draw=gray,cachees=non]{sphere}
\solide[x={.918*\u/sqrt(1+.4624*(\u*\u+\v*\v))},y={.918*\v/sqrt(1+.4624*(\u*\u+\v*\v))},z={1.35/sqrt(1+.4624*(\u*\u+\v*\v))},domaine u={-1.2:1.2},domaine v={-1.2:1.2},nom=G,fill=blue!22,draw=blue]{nappe}
\foreach \a/\b in {-.8/-.8,.8/-.8,.8/.8,0/0,-.8/.8} { \pgfmathsetmacro\q{1.35/sqrt(1+.4624*(\a*\a+\b*\b))} \draw[->,orange,thick] (0,0,0) -- ({.68*\a*\q},{.68*\b*\q},\q); }
\end{scope}`),
  fig(COURBURE, 'geodesiques', 'Des chemins droits qui se rejoignent ou s’écartent', 'Des géodésiques partent d’un même point. Sur la sphère, la courbure positive les ramène au point opposé. Sur la selle, la courbure négative les écarte.', r`%! vue -3.5:3.5 -1.8:1.9
\begin{scope}[xshift=-1.8cm,3d view={30}{18}]
\solide[x={1.5*cos(\u)*cos(\v)},y={1.5*sin(\u)*cos(\v)},z={1.5*sin(\v)},domaine u={0:360},domaine v={-90:90},nom=S,fill=blue!10,draw=gray,reseau=non]{nappe}
\foreach \a in {62,76,90,104,118} \geodesique[orange,thick]{S}{-60,-89.5}{\a}{4.7}
\end{scope}
\begin{scope}[xshift=1.7cm,3d view={30}{38}]
\solide[z={.42*(\x*\x-\y*\y)},domaine x={-1.2:1.2},domaine y={-1.2:1.2},nom=H,fill=blue!10,draw=gray]{surface}
\foreach \a in {62,76,90,104,118} \geodesique[orange,thick]{H}{0,-1.15}{\a}{2.3}
\pointnappe{H}{0,-1.15}{D}
\end{scope}`),
  fig(COURBURE, 'transport-parallele', 'Le vecteur ne revient pas comme il est parti', 'On déplace un vecteur le long d’un parallèle, sans jamais le faire tourner dans la surface. Il part en bleu et revient en orange : il a changé de direction : la courbure se lit dans cet angle.', r`%! vue -2.6:2.6 -2.3:2.5
\begin{scope}[3d view={30}{32}]
\solide[x={2*cos(\u)*cos(\v)},y={2*sin(\u)*cos(\v)},z={2*sin(\v)},domaine u={0:360},domaine v={-90:90},nom=S,fill=blue!10,draw=gray,reseau={8,4}]{nappe}
\courbenappe[blue,thick]{S}{\t,30}{0:360}
\transport[nombre=13,taille=.75]{S}{\t,30}{-60:300}{90}
\pointnappe[taille=.75]{S}{-60,30}{A}
\draw[->,blue,very thick] (A) -- (A-v);
\end{scope}`),
  fig(COURBURE, 'gauss-bonnet', 'Un triangle à trois angles droits', 'Sur la sphère, les côtés du triangle sont des arcs de grands cercles. La somme des angles dépasse 180 degrés, et cet excès est proportionnel à l’aire.', r`%! vue -2.4:2.4 -2.3:2.4
\begin{scope}[3d view={135}{28}]
\solide[x={2*cos(\u)*cos(\v)},y={2*sin(\u)*cos(\v)},z={2*sin(\v)},domaine u={0:360},domaine v={-90:90},nom=S,fill=blue!7,draw=gray,reseau=non]{nappe}
\courbenappe[gray,thin]{S}{\t,0}{0:360}
\solide[x={2.004*cos(\u)*cos(\v)},y={2.004*sin(\u)*cos(\v)},z={2.004*sin(\v)},domaine u={0:90},domaine v={0:90},nom=T,fill=orange!24,draw=orange,reseau=non]{nappe}
\draw[orange,semithick] (.31,0,1.98) -- (.31,.31,1.955) -- (0,.31,1.98) (1.98,.31,0) -- (1.955,.31,.31) -- (1.98,0,.31) (0,1.98,.31) -- (.31,1.955,.31) -- (.31,1.98,0);
\end{scope}`),
  fig(COURBURE, 'catenoide-helicoide', 'Deux surfaces, une même géométrie', 'Le caténoïde se déforme en hélicoïde sans étirement ni déchirure. La couleur donne la courbure de Gauss : elle ne change en aucun point.', r`%! vue -2.4:2.4 -2.65:2.65
%! curseur a = 0 [0:90:2] {Déformation}
% etape {Voici un caténoïde. La couleur donne la courbure en chaque point.} : a=0 | 1.2s
% bilan {Il devient un hélicoïde sans être étiré. Les couleurs n’ont pas changé : la \textbf{courbure} est conservée.} : a=90 4s
\begin{scope}[3d view={30}{24}]
\solide[x={.66*(cos(\a)*cosh(\v)*cos(\u)+sin(\a)*sinh(\v)*sin(\u))},y={.66*(cos(\a)*cosh(\v)*sin(\u)-sin(\a)*sinh(\v)*cos(\u))},z={.66*(cos(\a)*\v+sin(\a)*\u*pi/180)},domaine u={-180:180},domaine v={-1.35:1.35},maille={72,28},reseau={18,6},nom=S,couleur=courbure,draw=gray]{nappe}
\end{scope}`),
  fig(COURBURE, 'mobius', 'Une surface qui n’a qu’un côté', 'On suit le vecteur normal le long du ruban de Möbius. Il part en bleu. Après un tour complet, il revient au même point en orange, dans l’autre sens.', r`%! vue -3.1:3.1 -1.9:2.2
\begin{scope}[3d view={20}{38}]
\solide[x={(2+\v*cos(\u/2))*cos(\u)},y={(2+\v*cos(\u/2))*sin(\u)},z={\v*sin(\u/2)},domaine u={0:360},domaine v={-.62:.62},maille={90,8},reseau={24,4},nom=M,fill=teal!14,draw=teal]{nappe}
\courbenappe[gray]{M}{\t,0}{0:360}
\transport[normale,nombre=11,taille=.6,gray,thick]{M}{\t,0}{210:510}
\transport[normale,nombre=1,taille=.75,blue,very thick]{M}{\t,0}{180:181}
\transport[normale,nombre=1,taille=.75,orange,very thick]{M}{\t,0}{540:541}
\end{scope}`),
];

const espace = [
  fig(ESPACE, 'cylindre-tronque', 'Le cylindre tronqué', 'Un plan incliné coupe le cylindre suivant une ellipse. Le cercle vert est à la hauteur du centre de l’ellipse. Ce qui dépasse à gauche comble exactement le vide à droite : le volume est celui du cylindre droit de hauteur h.', r`%! vue -3.4:3.5 -1.1:3.9
%! etiquettes fixes
%! curseur p = 1.15 [0:1.5:0.05] {Inclinaison du plan}
\begin{scope}[3d view={16}{20}]
\pgfmathsetmacro\H{2.2} \pgfmathsetmacro\R{1.6} \pgfmathsetmacro\g{\H-\p} \pgfmathsetmacro\G{\H+\p}
\draw[gray,thin] (-\R,0,\G) -- (-\R-.75,0,\G) (-\R,0,0) -- (-\R-.75,0,0) (\R,0,\g) -- (\R+.65,0,\g) (\R,0,0) -- (\R+1.45,0,0);
\solide[x={\R*cos(\u)},y={\R*sin(\u)},z={\v*(\H-\p*cos(\u))},domaine u={0:360},domaine v={0:1},nom=C,reseau=non,fill=blue!12,draw=blue]{nappe}
\courbenappe[blue]{C}{\t,0}{0:180}
\draw[gray,densely dashed] (\R,0,0) -- (0,0,0) node[midway,above=1pt] {$r$} -- (0,0,\H);
\fill[gray] (0,0,0) circle (1.3pt);
\filldraw[fill=orange!24,fill opacity=.82,draw=orange,very thick] plot[domain=0:360,samples=73,variable=\t] ({\R*cos(\t)},{\R*sin(\t)},{\H-\p*cos(\t)}) -- cycle;
\draw[orange,semithick] (-\R,0,\G) -- (\R,0,\g);
\courbenappe[teal,thick]{C}{\t,{\H/(\H-\p*cos(\t))}}{90:270}
\draw[teal,thick,densely dashed] plot[domain=-90:90,samples=37,variable=\t] ({\R*cos(\t)},{\R*sin(\t)},\H);
\draw[gray,thin] (0,0,\H) -- (\R+1.45,0,\H);
\fill (0,0,\H) circle (1.8pt);
\draw[<->] (-\R-.6,0,0) -- (-\R-.6,0,\G) node[midway,left] {$h_2$};
\draw[<->] (\R+.5,0,0) -- (\R+.5,0,\g) node[midway,right] {$h_1$};
\draw[<->] (\R+1.3,0,0) -- (\R+1.3,0,\H) node[midway,right] {$h$};
\end{scope}`),
  fig(ESPACE, 'surface-revolution', 'Une surface de révolution', 'La courbe rouge tourne autour de l’axe des abscisses. Chacun de ses points décrit un cercle, comme le cercle vert. La courbe orange montre la position atteinte.', r`%! vue -3.1:3.5 -2:2.5
%! etiquettes fixes
%! curseur a = 250 [0:360:5] {Angle de rotation}
\begin{scope}[3d view={28}{16}]
\solide[x={\v},y={(1.05+.42*sin(75*\v+20))*sin(\u)},z={(1.05+.42*sin(75*\v+20))*cos(\u)},domaine u={0:\a+.01},domaine v={-2:2},maille={72,28},reseau={16,9},nom=S,fill=blue!12,draw=blue]{nappe}
\axesespace[derriere=S,noms={$x$,$y$,$z$}]{-2.5:3,0:2.4,0:2.1}
\courbenappe[orange,very thick]{S}{\a,\t}{-2:2}
\courbenappe[red,very thick]{S}{0,\t}{-2:2}
\pointnappe{S}{0,-1.1}{A} \pointnappe[orange]{S}{\a,-1.1}{B}
\courbenappe[teal,thick]{S}{\t,-1.1}{0:\a}
\end{scope}`),
  fig(ESPACE, 'angles-directeurs', 'Les angles directeurs d’un vecteur', 'Le vecteur est la diagonale d’un pavé. Il fait un angle avec chacun des trois axes. Ces trois angles suffisent à donner sa direction.', r`%! couleurs natives
%! vue -3.2:3.9 -1.9:3.7
%! curseur a = 2.4 [0.4:2.6:0.1] {$x$}
%! curseur b = 2.7 [0.4:3:0.1] {$y$}
%! curseur c = 2.5 [0.4:2.8:0.1] {$z$}
%! calcule N = sqrt(\a*\a+\b*\b+\c*\c)
%! calcule A = acos(\a/\N)
%! calcule B = acos(\b/\N)
%! calcule C = acos(\c/\N)
%! affiche {$\alpha=\num[precision=0]{\A}^\circ$, $\ \beta=\num[precision=0]{\B}^\circ$, $\ \gamma=\num[precision=0]{\C}^\circ$}
\begin{scope}[3d view={113}{13}]
\draw[gray!70,thin] (\a,0,0) -- (\a,\b,0) -- (0,\b,0) -- (0,\b,\c) -- (0,0,\c) -- (\a,0,\c) -- cycle (\a,0,\c) -- (\a,\b,\c) -- (\a,\b,0) (\a,\b,\c) -- (0,\b,\c);
\draw[very thick,->] (0,0,0) -- (3.3,0,0) node[below left] {$x$};
\draw[very thick,->] (0,0,0) -- (0,3.4,0) node[right] {$y$};
\draw[very thick,->] (0,0,0) -- (0,0,3.3) node[above] {$z$};
\draw[red,very thick] plot[domain=0:1,samples=25,variable=\t] ({(sin((1-\t)*\A)*\a/\N+sin(\t*\A))/sin(\A)},{sin((1-\t)*\A)*\b/\N/sin(\A)},{sin((1-\t)*\A)*\c/\N/sin(\A)});
\draw[red,very thick] plot[domain=0:1,samples=25,variable=\t] ({sin((1-\t)*\B)*\a/\N/sin(\B)},{(sin((1-\t)*\B)*\b/\N+sin(\t*\B))/sin(\B)},{sin((1-\t)*\B)*\c/\N/sin(\B)});
\draw[red,very thick] plot[domain=0:1,samples=25,variable=\t] ({sin((1-\t)*\C)*\a/\N/sin(\C)},{sin((1-\t)*\C)*\b/\N/sin(\C)},{(sin((1-\t)*\C)*\c/\N+sin(\t*\C))/sin(\C)});
\pgfmathsetmacro\k{1.3/2/cos(\A/2)} \node[red] at ({\k*(\a/\N+1)},{\k*\b/\N},{\k*\c/\N}) {$\alpha$};
\pgfmathsetmacro\k{1.3/2/cos(\B/2)} \node[red] at ({\k*\a/\N},{\k*(\b/\N+1)},{\k*\c/\N}) {$\beta$};
\pgfmathsetmacro\k{1.3/2/cos(\C/2)} \node[red] at ({\k*\a/\N},{\k*\b/\N},{\k*(\c/\N+1)}) {$\gamma$};
\draw[blue,very thick,->] (0,0,0) -- (\a,\b,\c) node[below right] {$\vec u$};
\end{scope}`),
];

/* Convention des deux figures : τ se compte le long de la facette, dans le sens direct. Quand la facette
   tourne de φ, le point du cercle tourne donc de 2φ en sens inverse. */
const mecanique = [
  fig(PHYSIQUE, 'cercle-mohr', 'Le cercle de Mohr', 'En gris, l’état des contraintes avant rotation. En orange, le même état lu sur des axes tournés de φ. Le diamètre tourne de 2φ autour du centre, mais le cercle ne change pas.', r`%! vue -2.6:12.9 -6.6:6.6
%! curseur p = 13 [0:90:1] {$\varphi$}
%! curseur a = 9 [6:10:0.5] {$\sigma_x$}
%! curseur b = 3 [1:4:0.5] {$\sigma_y$}
%! curseur c = 4 [1:4:0.5] {$\tau_{xy}$}
%! calcule m = (\a+\b)/2
%! calcule d = (\a-\b)/2
%! calcule r = max(.001,sqrt(\d*\d+\c*\c))
%! calcule u = \d*cos(2*\p)+\c*sin(2*\p)
%! calcule t = \c*cos(2*\p)-\d*sin(2*\p)
%! calcule q = atan2(\c,\d)
%! affiche {$\sigma_u=\num[precision=1]{\su}$, $\ \sigma_v=\num[precision=1]{\sv}$, $\ \tau_{uv}=\num[precision=1]{\t}$}
%! calcule su = \m+\u
%! calcule sv = \m-\u
\fill[blue!6] (\m,0) circle (\r);
\draw[->] (0,-6.2) -- (0,6.2) node[right=2pt] {$\tau$}; \draw[->] (-1.8,0) -- (12.5,0) node[above left=2pt] {$\sigma$};
\draw[blue,thick] (\m,0) circle (\r);
\draw[gray,densely dashed] (\a,0) -- (\a,\c) -- (0,\c) (\b,0) -- (\b,-\c) -- (0,-\c);
\draw[orange,densely dashed] (\su,0) -- (\su,\t) -- (0,\t) (\sv,0) -- (\sv,-\t) -- (0,-\t);
\draw[gray,very thick] (\a,\c) -- (\b,-\c); \draw[orange,very thick] (\su,\t) -- (\sv,-\t);
\draw[->,thick] ($(\m,0)+(\q:.55*\r)$) arc (\q:\q-2*\p:.55*\r);
\node at ($(\m,0)+(\q-\p:.36*\r)$) {\small $2\varphi$};
\foreach \x/\y/\n/\e in {\a/\c/P_1/30,\b/-\c/P_2/210} \fill[gray] (\x,\y) circle (2.2pt) node[shift={(\e:.42)}] {$\n$};
\foreach \x/\y/\n/\e in {\su/\t/P_1'/30,\sv/-\t/P_2'/210} \fill[orange] (\x,\y) circle (2.6pt) node[shift={(\e:.42)}] {$\n$};
\fill (\m,0) circle (1.8pt);
\foreach \x/\n in {\a/x,\b/y} \draw[gray,thick] (\x,.18) -- (\x,-.18) node[below=1pt] {\small $\sigma_{\n}$};
\foreach \x/\n in {\su/u,\sv/v} \draw[orange,thick] (\x,.18) -- (\x,-.18) node[above=5pt] {\small $\sigma_{\n}$};
\draw[gray,thick] (.18,\c) -- (-.18,\c) node[left=1pt] {\small $\tau_{xy}$}; \draw[orange,thick] (.18,\t) -- (-.18,\t) node[left=1pt] {\small $\tau_{uv}$};`),
  fig(PHYSIQUE, 'mohr-facette', 'Une facette et son point sur le cercle', 'À gauche, une facette dont la normale fait un angle θ avec la première direction principale. À droite, le point M donne ses deux contraintes : la normale en bleu, la tangentielle en orange. Quand la facette tourne de θ, M tourne de 2θ en sens inverse.', r`%! vue -3.75:3.55 -2:2
%! curseur t = 28 [0:90:2] {$\theta$}
%! calcule s = 1.75+1.15*cos(2*\t)
%! calcule c = -1.15*sin(2*\t)
\begin{scope}[xshift=-2.2cm]
\fill[gray!16] (\t+90:.95) arc (\t+90:\t+270:.95) -- cycle;
\draw[gray!70,thin] (0,0) circle (.95);
\draw[gray,densely dashed] (0,0) -- (0:1.45);
\draw[->,thick] (0:1.02) -- (0:1.45) node[below=3pt] {$\sigma_1$}; \draw[->,thick] (180:1.02) -- (180:1.45);
\draw[->,thick] (90:1.02) -- (90:1.3) node[right=2pt] {$\sigma_2$}; \draw[->,thick] (270:1.02) -- (270:1.3);
\draw[very thick] (\t+90:.95) -- (\t-90:.95);
\draw[teal,thick] (0:.42) arc (0:\t:.42); \node[teal] at (\t/2:.62) {\small $\theta$};
\draw[->,blue,very thick] (0,0) -- (\t:{.46*\s});
\draw[->,orange,very thick] (0,0) -- (\t+90:{.46*\c});
\end{scope}
\draw[->,gray] (-.3,0) -- (3.4,0) node[above left=1pt,black] {$\sigma$}; \draw[->,gray] (0,-1.7) -- (0,1.6) node[right=2pt,black] {$\tau$};
\draw[thick] (1.75,0) circle (1.15);
\draw[gray] (1.75,0) -- (\s,\c); \draw[teal,thick] (2.1,0) arc (0:-2*\t:.35); \node[teal] at ($(1.75,0)+(-\t:.6)$) {\small $2\theta$};
\draw[blue,very thick] (0,0) -- (\s,0); \draw[orange,very thick] (\s,0) -- (\s,\c);
\fill (1.75,0) circle (1.6pt); \fill (.6,0) circle (2pt) node[above left=1pt] {$\sigma_2$}; \fill (2.9,0) circle (2pt) node[above right=1pt] {$\sigma_1$};
\filldraw[fill=black,draw=white,thick] (\s,\c) circle (2.8pt) node[below right=2pt] {$M$};`),
];

export const AVANCES = [...algebre, ...analyse, ...courbure, ...espace, ...mecanique];
