/* Deux constructions fixes. Les calculs figurent dans le code de la figure,
   les étiquettes restent attachées aux objets géométriques. */
const r = String.raw;
const groupe = 'Géométrie différentielle';

export const DIFFERENTIELLE = [
  { id: 'osculateur-parabole', groupe, titre: 'Le cercle osculateur d’une parabole',
    code: r`%! description {La parabole bleue et le cercle vert ont la même tangente et la même courbure en P. Le rayon CP est porté par la normale à la parabole.}
%! vue -4.15:4.15 -1.05:5.74
% f(x)=x²/2. En x=1, f'=f''=1, donc la courbure vaut 1/(2√2).
% La normale unitaire est (-1,1)/√2. Le centre est P+(-2,2).
\coordinate (P) at (1,.5);
\coordinate (C) at (-1,2.5);
\pgfmathsetmacro{\rayon}{2*sqrt(2)}
\shadedraw[top color=teal!8,bottom color=teal!2,draw=teal,line width=1pt] (C) circle (\rayon);
\draw[gray!80,semithick,dash pattern=on 3pt off 2.5pt] (-2.48,3.98) -- (C) (P) -- (1.98,-.48);
\draw[teal,line width=1pt] (C) -- (P) node[midway,above right=2pt] {$\rho$};
\draw[orange,line width=.95pt] (-.2,-.7) -- (3.86,3.36);
\draw[black,thin] (1.21,.29) -- (1.42,.5) -- (1.21,.71);
\draw[blue,line width=1.4pt,domain=-2.25:3.12,samples=101] plot (\x,{\x*\x/2});
\fill (C) circle (1.8pt) node[above right=2pt] {$C$};
\fill (P) circle (2.1pt) node[below=4pt] {$P$};
\node[teal] at (-3.32,4.78) {$\mathcal C$};
\node[blue] at (2.78,5.04) {$\mathcal P$};
\node[orange] at (3.77,2.72) {$T$};
\node[gray] at (-2.14,4.24) {$N$};` },
  { id: 'triangle-geodesique', groupe, titre: 'Un triangle sphérique à trois angles droits',
    code: r`%! description {Sur une sphère de rayon 3, les trois côtés de ABC sont des quarts de grands cercles. Ils délimitent un huitième de la sphère. Les trois angles sont droits et leur excès vaut π/2.}
%! vue -3.65:3.65 -3.18:3.72
\shade[ball color=gray!6!white,outer color=blue!11] (0,0) circle (3);
% Vue suivant (1,-1,1). Les trois axes de l’octant sont dirigés vers le lecteur.
\begin{scope}[3d view={45}{35.26438968}]
\coordinate (A) at (0,-3,0);
\coordinate (B) at (3,0,0);
\coordinate (C) at (0,0,3);
% Les demi-cercles à l’arrière sont cachés par la sphère.
\foreach \a/\b/\t in {135/315/dashed,-45/0/solid,90/135/solid} {
  \draw[gray!52,thin,\t,domain=\a:\b,samples=61] plot ({3*sin(\x)},{-3*cos(\x)},0);
  \draw[gray!52,thin,\t,domain=\a:\b,samples=61] plot ({3*cos(\x)},0,{3*sin(\x)});
  \draw[gray!52,thin,\t,domain=\a:\b,samples=61] plot (0,{-3*sin(\x)},{3*cos(\x)});
}
\shadedraw[top color=teal!9,bottom color=teal!26,draw=blue,line width=1.15pt,domain=0:90,samples=41]
  plot ({3*sin(\x)},{-3*cos(\x)},0)
  -- plot ({3*cos(\x)},0,{3*sin(\x)})
  -- plot (0,{-3*sin(\x)},{3*cos(\x)}) -- cycle;
% Chaque sommet du codage appartient à la sphère.
\pgfmathsetmacro{\u}{sqrt(9-.5*.5)}
\pgfmathsetmacro{\v}{sqrt(9-2*.5*.5)}
\draw[orange,line width=1.1pt] (.5,-\u,0) -- (.5,-\v,.5) -- (0,-\u,.5)
  (\u,-.5,0) -- (\v,-.5,.5) -- (\u,0,.5)
  (.5,0,\u) -- (.5,-.5,\v) -- (0,-.5,\u);
\end{scope}
\draw[black,line width=.9pt] (0,0) circle (3);
\foreach \p in {A,B,C} \fill[blue] (\p) circle (2pt);
\node at (210:3.38) {$A$};
\node at (-30:3.38) {$B$};
\node at (90:3.37) {$C$};` },
];
