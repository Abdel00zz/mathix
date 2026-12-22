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
  ['Glisser pour régler le curseur', R`%! curseur c = 2 [0:5:0.5] {$c$}
% suivre c = x`],
  ['Phrase au survol d’un point', R`% guide M : Déplacez $M$.`],
  ['Lié à un trou de la fiche', R`% trou f : réponse exacte du trou
%! affiche {$x=2$ \\ visible une fois le trou trouvé} si \f`],
  ['Simulation', R`%! etat y=3, v=0
%! derive y=\v, v=-9.8
%! evenement \y<0 : v=-0.8*\v, y=0
%! fin \t>10`],
  ['Rotation dans l’espace', R`%! rotation az el`],
  ['Fenêtre fixe', R`%! vue -5:5 -3:3`],
  ['Quadrillage', R`\draw[gray,opacity=.38] (-3,-3) grid (3,3);`, 'dessin'],
  ['Axes', R`\draw[->] (-3,0) -- (3,0) node[below left] {$x$};
\draw[->] (0,-3) -- (0,3) node[below right] {$y$};`, 'dessin'],
  ['Courbe', R`\draw[blue,very thick,domain=-2:2,samples=60] plot (\x,{(\x)^2/2});`, 'dessin'],
];

export const AIDE = [
  ['Réglages', [
    [R`%! curseur a = 1 [0:5:0.1] {$a$}`, R`Curseur ; la valeur s'écrit \a dans la figure.`],
    [R`%! bascule v = 1 {texte}`, 'Case à cocher, de valeur 0 ou 1.'],
    [R`%! choix m = 1 {un, deux}`, R`Boutons au choix ; \m vaut 1, 2…`],
    [R`%! bouton {Relancer} : v=0, y=3`, 'Bouton qui change des variables.'],
    [R`%! rotation az el`, 'Glisser sur la figure change les deux angles.'],
    [R`% suivre a = x`, 'Glisser sur la figure règle le curseur a.']]],
  ['Points mobiles', [
    [R`%! point A = (1,2) dans -3:3 -2:2`, R`Point à déplacer ; coordonnées \Ax et \Ay.`],
    [R`… pas 0.5`, 'S’accroche à une grille.'],
    [R`… sur cercle (0,0) 2`, 'Glisse sur un cercle ; « angles 12 » pour des crans.'],
    [R`… sur segment A B`, 'Ou « sur droite A B », « sur axe x ».'],
    [R`… sur courbe {sin(deg(\x))} dans 0:6`, 'Glisse sur une courbe.'],
    [R`% guide A : Déplacez $A$.`, 'Phrase montrée quand on vise le point.'],
    [R`% aimant A : \p \q si \n`, R`Le point saute en (\p,\q) quand \n est vrai.`]]],
  ['Lectures et textes', [
    [R`%! calcule d = sqrt((\Ax)^2+(\Ay)^2)`, 'Valeur calculée, toujours à jour.'],
    [R`%! affiche {$d=\num{\d}$ \\ note} si \d>1`, 'Une case sous la figure, condition facultative.'],
    [R`\val{\num[precision=6]{\d}}`, 'Écrit « = 1,5 » ou « ≈ 0,67 » si la valeur est arrondie.'],
    [R`\cx{\num{\a}}{\num{\b}}`, 'Écrit a + bi correctement ; \\cxp ajoute les parenthèses.'],
    [R`\radian{\num{60}}`, 'Écrit π/3 (angle entier, en degrés).'],
    [R`% etape {On tourne d’un quart de tour.} : a=90`, R`Une étape de l’explication : sa phrase, puis les valeurs où la figure va en douceur. La figure s’anime seule.`],
    [R`% bilan {Donc $i^2=-1{.}$}`, R`La conclusion, sur fond vert. Dans une phrase, \bleu{…}, \viol{…} et \vrai{…} reprennent la couleur d’un trait.`],
    [R`% trou f : z_B-z_A`, R`\f vaut 1 quand l'élève a trouvé ce trou, sinon 0.`],
    [R`%! mission {Obtenez $d=2$.} : abs(\d-2)<0.05`, 'Objectif validé quand la condition devient vraie.']]],
  ['Animations', [
    [R`% etape {Voici $z$.} : a=0 | e=1`, 'À la première étape, ce qui précède « | » est l’état de départ ; la suite est jouée.'],
    [R`… : u=1, v=1 ~cascade | k=2 ~rebond 0.8s`, 'Des temps joués l’un après l’autre. Allures : lisse, lineaire, lance, pose, rebond.'],
    [R`\draw[->,trace=\u] (0,0) -- (2,1);`, 'Le trait avance quand \\u va de 0 à 1. « trace=0.3:0.6 » : une portion.'],
    [R`\node[ecris=\u] at (2,1) {$z$};`, 'Le texte s’écrit. Aussi : pousse, monte.'],
    [R`\node[vient={(0,0):\u}] at (2,1) {$z$};`, 'Part du point donné et rejoint sa place.'],
    [R`\node[pulse=\p] at (2,1) {$z$};`, 'Grossit un instant pour attirer l’œil ; « cerne » trace un cadre qui s’efface.']]],
  ['Simulations', [
    [R`%! etat x=0, v=3`, 'Valeurs de départ.'],
    [R`%! derive x=\v, v=-\x`, R`Équations différentielles ; \t est le temps.`],
    [R`%! evenement \x<0 : v=-\v`, 'Agit à l’instant où la condition devient vraie.'],
    [R`%! chaque 0.1 : n=\n+1`, 'Mise à jour régulière ; rnd tire au hasard.'],
    [R`%! trace (\t,\x) [blue]`, 'Laisse une trace ; « points » pour un nuage.'],
    [R`%! fin \t>10`, 'Arrêt. Aussi : boucle 6.28, vitesse 2, depart.']]],
  ['Cadre', [
    [R`%! vue -5:5 -3:3`, 'Fenêtre fixe, conseillée pour une figure qui bouge.'],
    [R`%! description {Cercle et tangente}`, 'Texte lu par les lecteurs d’écran.']]],
];

/**
 * Ce que la fiche garde : une figure du chapitre non modifiée reste une référence à son
 * fichier ; sinon le code est écrit dans la fiche. `null` retire le champ.
 */
export function aEnregistrer(source, code, alt) {
  const chapitre = source?.type === 'chapitre';
  return { kind: 'tikz', ref: chapitre ? source.id : null, code: chapitre && code === source.code ? null : code, alt };
}
