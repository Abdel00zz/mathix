const r = String.raw;

export const ALGEBRE = [
  { id: 'galois-corps-fixes', groupe: 'Groupes de Galois', titre: 'Quel sous-groupe fixe chaque corps ?',
    code: r`%! description {Dans ℚ(√2, √3), σ₂ change le signe de √2 et fixe √3. Pour σ₃, les rôles sont inversés. Chaque cadre associe un corps au sous-groupe qui le fixe point par point. En montant, les corps grandissent et les sous-groupes diminuent. Au centre, le double changement de signe préserve le produit √6.}
%! vue -4:4 -3.65:3.65
% Les six inclusions ont toutes l’indice 2.
\foreach \x/\c in {-2.65/blue,0/teal,2.65/orange} {
  \draw[\c!74,line width=.9pt] (0,1.93) -- (\x,.72) (\x,-.72) -- (0,-1.93);
  \begin{scope}[xshift=\x cm]
    \filldraw[draw=\c!70,fill=\c!5,rounded corners=5pt,semithick] (-1.12,-.72) rectangle (1.12,.72);
    \draw[\c!38,thin] (-.78,0) -- (.78,0);
    \foreach \y in {-.72,.72} \fill[\c] (0,\y) circle (1.7pt);
  \end{scope}
}
\foreach \y in {-2.65,2.65} {
  \begin{scope}[yshift=\y cm]
    \filldraw[draw=gray!75,fill=gray!5,rounded corners=5pt,semithick] (-1.53,-.72) rectangle (1.53,.72);
    \draw[gray!45,thin] (-1.1,0) -- (1.1,0);
  \end{scope}
}
\foreach \y in {-1.93,1.93} \fill (0,\y) circle (1.9pt);
\node at (0,3.01) {$\mathbb{Q}(\sqrt{2},\sqrt{3})$};
\node at (0,2.29) {$\{\mathrm{id}\}$};
\node at (-2.65,.36) {$\mathbb{Q}(\sqrt{2})$};
\node[blue] at (-2.65,-.36) {$\langle\sigma_3\rangle$};
\node at (0,.36) {$\mathbb{Q}(\sqrt{6})$};
\node[teal] at (0,-.36) {$\langle\sigma_2\sigma_3\rangle$};
\node at (2.65,.36) {$\mathbb{Q}(\sqrt{3})$};
\node[orange] at (2.65,-.36) {$\langle\sigma_2\rangle$};
\node at (0,-2.29) {$\mathbb{Q}$};
\node at (0,-3.01) {$\langle\sigma_2,\sigma_3\rangle$};` },

  { id: 'quotient-cadran', groupe: 'Groupes quotients', titre: 'Douze résidus, trois classes',
    code: r`%! description {Sur le cadran de ℤ/12ℤ, ajouter 3 revient à avancer d’un quart de tour. En partant de 0, on parcourt le sous-groupe H formé de 0, 3, 6 et 9. Les départs en 1 et en 2 donnent les deux autres carrés. Chaque carré réunit les résidus de même reste modulo 3. Le quotient par H est donc isomorphe à ℤ/3ℤ.}
%! vue -3.75:3.75 -4.33:3.65
\draw[gray!50,thin] (0,0) circle (2.62);
% Le style des côtés permet aussi de suivre une classe sans la couleur.
\foreach \j/\c/\s/\x in {0/blue/solid/-2.32,1/teal/dashed/0,2/orange/densely dotted/2.32} {
  \pgfmathsetmacro{\a}{90-30*\j}
  \draw[\c,\s,line width=1.1pt] (\a:2.62) -- (\a-90:2.62) -- (\a-180:2.62) -- (\a-270:2.62) -- cycle;
  \draw[\c,\s,line width=1.1pt] (\x-.57,-3.58) -- (\x+.57,-3.58);
  \filldraw[draw=white,fill=\c,semithick] (\x,-3.58) circle (3.1pt);
  \foreach \k in {0,1,2,3} {
    \pgfmathtruncatemacro{\n}{\j+3*\k}
    \filldraw[draw=white,fill=\c,thick] ({90-30*\n}:2.62) circle (3.5pt);
    \node[\c] at ({90-30*\n}:3.08) {$\n$};
  }
}
\node at (0,0) {$\mathbb{Z}/12\mathbb{Z}$};
\node[blue] at (-2.32,-3.98) {$H$};
\node[teal] at (0,-3.98) {$\overline{1}+H$};
\node[orange] at (2.32,-3.98) {$\overline{2}+H$};` },

  { id: 'galois-cubique', groupe: 'Groupes de Galois', titre: 'Les trois racines de X³ − 2',
    code: r`%! description {Posons α = ∛2 et ω = exp(2πi/3). Dans le corps de décomposition de X³ − 2 sur ℚ, σ fixe ω et envoie α sur αω. Sur les trois racines, son action est une rotation de 120°. La conjugaison τ fixe α et échange les deux autres racines par symétrie autour de l’axe réel. Ensemble, σ et τ engendrent les six permutations des racines.}
%! vue -3.85:3.85 -3.2:3.2
% Deux centimètres par unité dans le plan complexe.
\pgfmathsetmacro{\rayon}{2*2^(1/3)}
\coordinate (A) at (0:\rayon);
\coordinate (B) at (120:\rayon);
\coordinate (C) at (240:\rayon);
\shadedraw[top color=blue!10,bottom color=blue!3,draw=blue!65,semithick] (A) -- (B) -- (C) -- cycle;
\draw[gray!45,thin] (0,0) circle (\rayon);
\draw[blue!52,thin,densely dashed] (B) -- (0,0) -- (C);
\draw[teal,-{Stealth},line width=.92pt] (-3.56,0) -- (3.57,0);
\draw[teal,thin] (-\rayon/2,.18) -- (-\rayon/2+.18,.18) -- (-\rayon/2+.18,0);
\draw[teal,{Stealth}-{Stealth},line width=1pt] (-\rayon/2,1.94) -- (-\rayon/2,-1.94);
\foreach \a in {0,120,240}
  \draw[orange,-{Stealth[scale=1.1]},line width=1.15pt] (\a+6:\rayon) arc (\a+6:\a+114:\rayon);
\foreach \p in {A,B,C} \filldraw[fill=blue,draw=white,thick] (\p) circle (3.2pt);
\fill (0,0) circle (1.45pt);
\node[blue] at (2.96,.36) {$\alpha$};
\node[blue] at (-1.86,2.6) {$\alpha\omega$};
\node[blue] at (-1.86,-2.6) {$\alpha\omega^2$};
\node[teal] at (-3.32,.36) {$\mathbb R$};
\node[teal] at (-1.68,.62) {$\tau$};
\node[orange] at (48:3.16) {$120^\circ$};
\node[orange] at (304:2.94) {$\sigma$};` },

  { id: 'quotient-reseau', groupe: 'Groupes quotients', titre: 'Une diagonale, un entier',
    code: r`%! description {Ajouter (1,1) laisse la différence y − x inchangée. Réciproquement, deux points entiers de même différence sont séparés par un multiple entier de (1,1). Chaque diagonale du réseau donne donc une classe. La projection (x,y) ↦ y − x identifie ℤ²/⟨(1,1)⟩ à ℤ.}
%! vue -4:4 -3.18:3.18
\begin{scope}[xshift=-1.45cm]
  \foreach \i in {-2,-1,0,1,2} {
    \draw[gray!23,thin] (\i,-2.14) -- (\i,2.14) (-2.14,\i) -- (2.14,\i);
    \foreach \j in {-2,-1,0,1,2} \fill[gray!55] (\i,\j) circle (1.45pt);
  }
  \draw[gray!85,-{Stealth},semithick] (-2.33,0) -- (2.48,0) node[below=2pt] {$x$};
  \draw[gray!85,-{Stealth},semithick] (0,-2.33) -- (0,2.61) node[left=2pt] {$y$};
  \draw[blue,dashed,line width=1pt] (-2.22,-1.22) -- (1,2);
  \draw[teal,line width=1pt] (-2.22,-2.22) -- (2,2);
  \draw[orange,densely dotted,line width=1.2pt] (-1.22,-2.22) -- (2,1);
  \foreach \i in {-2,-1,0,1,2} \filldraw[fill=teal,draw=white,semithick] (\i,\i) circle (2.75pt);
  \foreach \i in {-2,-1,0,1} {
    \filldraw[fill=blue,draw=white,semithick] (\i,\i+1) circle (2.75pt);
    \filldraw[fill=orange,draw=white,semithick] (\i+1,\i) circle (2.75pt);
  }
\end{scope}
\draw[gray,-{Stealth},semithick] (3.07,-2.36) -- (3.07,2.5) node[above=1pt] {$\mathbb Z$};
\draw[blue,dashed,-{Stealth},line width=1pt] (-.31,2.14)
  .. controls (.12,2.57) and (.35,2.82) .. (.8,2.82)
  .. controls (1.83,2.82) and (1.97,1) .. (2.84,1);
\draw[teal,-{Stealth},line width=1pt] (.69,2.14) .. controls (1.43,2.88) and (1.97,0) .. (2.84,0);
\draw[orange,densely dotted,-{Stealth},line width=1.2pt] (.69,1.14) .. controls (1.43,1.88) and (1.97,-1) .. (2.84,-1);
\foreach \k/\c in {1/blue,0/teal,-1/orange}
  \filldraw[fill=\c,draw=white,semithick] (3.07,\k) circle (3pt) node[right=3pt,text=\c] {$\k$};
\node at (0,-2.77) {$\pi(x,y)=y-x$};` },
];
