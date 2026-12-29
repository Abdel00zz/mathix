/* Du LaTeX de manuel, écrit comme un auteur l'écrirait : circuits, repère de l'espace, commandes maison. */
const r = String.raw;
const ex = (groupe, id, titre, description, code) => ({ id, groupe, titre, code: `%! description {${description}}\n${code}` });

export const LATEX = [
  ex('Circuits', 'circuit-rc', 'Charge d’un condensateur', 'Un générateur, un interrupteur, une résistance et un condensateur en série', r`%! vue -1.5:5.3 -0.9:3.9
\begin{circuitikz}
\draw (0,0) to[battery1,l=$E$] (0,3) to[nos,l=$K$] (2,3) to[R,l=$R$,i>^=$i$] (4.2,3) to[C,l=$C$] (4.2,0) -- (0,0);
\end{circuitikz}`),
  ex('Circuits', 'circuit-pont', 'Un pont de diodes', 'Quatre diodes redressent une tension alternative aux bornes d’une résistance', r`%! vue -2.6:4.4 -2.5:2.5
\begin{circuitikz}
\draw (-2,0) to[D] (0,2) (0,-2) to[D] (-2,0) (0,-2) to[D] (2,0) (2,0) to[D] (0,2);
\draw (-2,0) to[sV,l=$u$] (2,0);
\draw (0,2) -- (3.4,2) to[R,l=$R$] (3.4,-2) -- (0,-2);
\end{circuitikz}`),
  ex('Circuits', 'circuit-inverseur', 'Amplificateur inverseur', 'Un amplificateur opérationnel, sa résistance d’entrée et sa résistance de retour', r`%! vue -5.3:3.3 -2.1:3.1
\begin{circuitikz}
\draw (0,0) node[op amp] (A) {};
\draw (A.-) to[R,l_=$R_1$] ++(-2.8,0) to[short,-o] ++(-.3,0) node[left] {$u_e$};
\draw (A.-) -- ++(0,1.6) coordinate (h) to[R,l=$R_2$] (h -| A.out) -- (A.out) to[short,*-o] ++(1.2,0) node[right] {$u_s$};
\draw (A.+) -- ++(0,-.6) node[ground] {};
\end{circuitikz}`),
  ex('Espace', 'spheriques', 'Coordonnées sphériques', 'Un point M repéré par sa distance à l’origine et deux angles', r`%! vue -2.4:3.5 -1.5:3.5
\tdplotsetmaincoords{66}{118}
\begin{scope}[tdplot_main_coords]
\tdplotsetcoord{M}{3.1}{42}{54}
\draw[->] (0,0,0) -- (3.1,0,0) node[below left] {$x$};
\draw[->] (0,0,0) -- (0,3,0) node[right] {$y$};
\draw[->] (0,0,0) -- (0,0,3.1) node[above] {$z$};
\draw[gray,densely dashed] (0,0,0) -- (Mxy) -- (M) (Mx) -- (Mxy) -- (My);
\draw[blue,very thick,->] (0,0,0) -- (M) node[above right] {$M$};
\node[blue] at (.55,1.25,1.5) {$\rho$};
\tdplotdrawarc[orange,thick,->]{(0,0,0)}{.9}{0}{54}{below}{$\varphi$}
\tdplotsetthetaplanecoords{54}
\tdplotdrawarc[tdplot_rotated_coords,teal,thick,->]{(0,0,0)}{.9}{0}{42}{above right}{$\theta$}
\end{scope}`),
  ex('Débuter', 'commande', 'Écrire sa propre commande', 'Une commande de l’auteur place et nomme des points', r`%! vue -0.7:5.4 -0.7:3.7
\newcommand{\marque}[3][blue]{\fill[#1] (#2) circle (2.4pt) node[above right] {#3};}
\def\triangle{(0,0) -- (5,0) -- (1.5,3) -- cycle}
\fill[blue!8] \triangle; \draw[thick] \triangle;
\foreach \p/\n in {{0,0}/A,{5,0}/B,{1.5,3}/C} { \coordinate (\n) at (\p); }
\marque{A}{$A$} \marque{B}{$B$} \marque{C}{$C$}
\marque[orange]{{(0+5+1.5)/3},1}{$G$}`),
];
