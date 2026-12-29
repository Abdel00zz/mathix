// Deux vues d'une même fonction. Les traits de même signe gardent leur couleur.
const r = String.raw;
const groupe = 'Plusieurs variables';

export const ANALYSE = [
  { id: 'selle-directions', groupe, titre: 'Un point critique sans extremum',
    code: r`%! description {La selle z = xy/2 passe par O. La trace sur y = x est une parabole montante en orange. Dans la direction y = −x, la parabole bleue descend.}
%! vue -3.08:3.08 -3.05:2.04
\begin{scope}[3d view={29}{27}]
% xy/2 en coordonnées polaires. Le premier anneau évite un pôle dégénéré.
\solide[nom=S,x={\u*cos(\v)},y={\u*sin(\v)},z={\u*\u*sin(2*\v)/4},
  domaine u={.0001:2.45},domaine v={0:360},maille={32,72},reseau={7,16},
  couleur=hauteur,teintes={blue!55,cyan!9,orange!51},
  draw=teal!82!black,reseau trait={draw=teal!46,line width=.32pt},line width=.7pt]{nappe}
\foreach \a in {45,225} \courbenappe[orange,line width=1.35pt]{S}{\t,\a}{.0001:2.45}
\foreach \a in {135,315} \courbenappe[blue,line width=1.35pt]{S}{\t,\a}{.0001:2.45}
\fill (0,0,0) circle (2pt);
\node at (0,.25) {$O$};
\pgfmathsetmacro{\a}{2.45/sqrt(2)}
\node[orange,left=4pt] at (\a,\a,{\a*\a/2}) {$y=x$};
\node[blue,left=4pt] at (\a,-\a,{-\a*\a/2}) {$y=-x$};
\end{scope}` },
  { id: 'selle-niveaux', groupe, titre: 'Le changement de niveau en zéro',
    code: r`%! description {Dans le plan des variables, les niveaux positifs de xy/2 occupent les quadrants I et III, les négatifs les deux autres. Le niveau zéro est la réunion des deux axes.}
%! vue -3.38:3.38 -2.95:3.14
\fill[orange!5] (0,0) rectangle (2.5,2.5) (0,0) rectangle (-2.5,-2.5);
\fill[blue!5] (0,0) rectangle (-2.5,2.5) (0,0) rectangle (2.5,-2.5);
\draw[gray!30,very thin,step=.5] (-2.5,-2.5) grid (2.5,2.5);
\draw[-Stealth,semithick] (-2.76,0) -- (2.86,0) node[right] {$x$};
\draw[-Stealth,semithick] (0,-2.76) -- (0,2.82) node[right] {$y$};
\foreach \c/\s in {orange/1,blue/-1} {
  \foreach \e in {-1,1} {
    \draw[\c!62,semithick,domain=.4:2.5,samples=81] plot ({\e*\x},{\e*\s/\x});
    \draw[\c,line width=1.15pt,domain=.8:2.5,samples=81] plot ({\e*\x},{2*\e*\s/\x});
    \draw[\c!62,semithick,domain=1.6:2.5,samples=61] plot ({\e*\x},{4*\e*\s/\x});
  }
}
\node[orange,right=3pt] at (2.5,.8) {$1$};
\node[blue,right=3pt] at (2.5,-.8) {$-1$};
\node[blue,left=3pt] at (-2.5,.8) {$-1$};
\node[orange,left=3pt] at (-2.5,-.8) {$1$};
\fill (0,0) circle (1.55pt) node[below left=1pt] {$O$};` },
];
