/* Mathix TikZ 3.20.0 */
var h=String.raw,v=[{id:"galois-corps-fixes",groupe:"Groupes de Galois",titre:"Quel sous-groupe fixe chaque corps ?",code:h`%! description {Dans ℚ(√2, √3), σ₂ change le signe de √2 et fixe √3. Pour σ₃, les rôles sont inversés. Chaque cadre associe un corps au sous-groupe qui le fixe point par point. En montant, les corps grandissent et les sous-groupes diminuent. Au centre, le double changement de signe préserve le produit √6.}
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
\node at (0,-3.01) {$\langle\sigma_2,\sigma_3\rangle$};`},{id:"quotient-cadran",groupe:"Groupes quotients",titre:"Douze r\xE9sidus, trois classes",code:h`%! description {Sur le cadran de ℤ/12ℤ, ajouter 3 revient à avancer d’un quart de tour. En partant de 0, on parcourt le sous-groupe H formé de 0, 3, 6 et 9. Les départs en 1 et en 2 donnent les deux autres carrés. Chaque carré réunit les résidus de même reste modulo 3. Le quotient par H est donc isomorphe à ℤ/3ℤ.}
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
\node[orange] at (2.32,-3.98) {$\overline{2}+H$};`},{id:"galois-cubique",groupe:"Groupes de Galois",titre:"Les trois racines de X\xB3 \u2212 2",code:h`%! description {Posons α = ∛2 et ω = exp(2πi/3). Dans le corps de décomposition de X³ − 2 sur ℚ, σ fixe ω et envoie α sur αω. Sur les trois racines, son action est une rotation de 120°. La conjugaison τ fixe α et échange les deux autres racines par symétrie autour de l’axe réel. Ensemble, σ et τ engendrent les six permutations des racines.}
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
\node[orange] at (304:2.94) {$\sigma$};`},{id:"quotient-reseau",groupe:"Groupes quotients",titre:"Une diagonale, un entier",code:h`%! description {Ajouter (1,1) laisse la différence y − x inchangée. Réciproquement, deux points entiers de même différence sont séparés par un multiple entier de (1,1). Chaque diagonale du réseau donne donc une classe. La projection (x,y) ↦ y − x identifie ℤ²/⟨(1,1)⟩ à ℤ.}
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
\node at (0,-2.77) {$\pi(x,y)=y-x$};`}];var x=String.raw,k="Plusieurs variables",q=[{id:"selle-directions",groupe:k,titre:"Un point critique sans extremum",code:x`%! description {La selle z = xy/2 passe par O. La trace sur y = x est une parabole montante en orange. Dans la direction y = −x, la parabole bleue descend.}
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
\end{scope}`},{id:"selle-niveaux",groupe:k,titre:"Le changement de niveau en z\xE9ro",code:x`%! description {Dans le plan des variables, les niveaux positifs de xy/2 occupent les quadrants I et III, les négatifs les deux autres. Le niveau zéro est la réunion des deux axes.}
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
\fill (0,0) circle (1.55pt) node[below left=1pt] {$O$};`}];var A=String.raw,C="G\xE9om\xE9trie diff\xE9rentielle",z=[{id:"osculateur-parabole",groupe:C,titre:"Le cercle osculateur d\u2019une parabole",code:A`%! description {La parabole bleue et le cercle vert ont la même tangente et la même courbure en P. Le rayon CP est porté par la normale à la parabole.}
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
\node[gray] at (-2.14,4.24) {$N$};`},{id:"triangle-geodesique",groupe:C,titre:"Un triangle sph\xE9rique \xE0 trois angles droits",code:A`%! description {Sur une sphère de rayon 3, les trois côtés de ABC sont des quarts de grands cercles. Ils délimitent un huitième de la sphère. Les trois angles sont droits et leur excès vaut π/2.}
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
\node at (90:3.37) {$C$};`}];var t=String.raw;function g(d,u,p,o,c,H,O){let E=o===0?"paralleles=0":"style reseau={draw=gray!62,line width=.48pt},cachees={draw=gray!58,dash pattern=on 2.7pt off 2.4pt,line width=.45pt}",T=o>2?3.32:o===2?3.14:o?2.74:2.26,b=o===1.2?2.68:2.22,j=t`%! description {${p}}
%! vue -3.93:3.93 -2.22:${T}
\begin{scope}[3d view={25}{${c}}]
\shadedraw[top color=cyan!6,bottom color=cyan!14,draw=teal!57,line width=.6pt]
 (-3,-2.22,${o}) -- (3,-2.22,${o}) -- (3,${b},${o}) -- (-3,${b},${o}) -- cycle;
\solide[rayon=2,sommets=O,draw=black,fill=blue!6,fill opacity=.55,line width=1.05pt,
 ${E},
 coupe={(0,0,1):${o}},nom pied=H,point coupe=M,angle coupe=-10,
 style coupe={draw=orange,fill=orange!20,fill opacity=.38,line width=1.3pt}]{sphere}
\end{scope}
\node[teal] at (3.15,${+(o*Math.cos(c*Math.PI/180)+(b>2.22?.85:.48)).toFixed(4)}) {$(P)$};
\node at (-1.97,-1.46) {$(S)$};
${H}
${O}`;return{id:"sphere-"+d,titre:u,groupe:"Espace",code:j}}var f=t`\draw[blue,line width=1pt] (O) -- (H) node[midway,left=2pt] {$d$};`,w=t`\fill (O) circle (1.9pt) node[below left=2pt] {$\Omega$};`,L=t`\fill (H) circle (1.9pt) node[above left=2pt] {$H$};`,B=t`\draw[black,semithick] (O) -- (-37:2) node[midway,below left=1pt] {$R$};`,S=t`\fill (M) circle (1.9pt) node[right=2pt] {$M$};`,M=[g("exterieur","Plan ext\xE9rieur","Le plan P est \xE0 une distance de 2,65 du centre de la sph\xE8re de rayon 2. Aucun point commun.",2.65,10,[f,B].join(`
`),[w,L].join(`
`)),g("tangence","Plan tangent","Le rayon perpendiculaire au plan aboutit en H, unique point commun du plan et de la sph\xE8re.",2,15,[f,B].join(`
`),[w,t`\fill[orange] (H) circle (2.2pt) node[above=4pt] {$H$};`].join(`
`)),g("secant","Plan s\xE9cant","Le plan coupe la sph\xE8re suivant un cercle de centre H. Le triangle \u03A9HM est rectangle en H.",1.2,21,t`${f}
\draw[black,semithick,dash pattern=on 4pt off 3pt] (O) -- (M) node[midway,below right=2pt] {$R$};
\draw[orange,line width=1pt] (H) -- (M) node[midway,above=1pt] {$r$};
\coordinate (A) at ($(H)!.18!(O)$);
\coordinate (B) at ($(H)!.135!(M)$);
\draw[black,thin] (A) -- ($(A)+(B)-(H)$) -- (B);`,[w,L,S].join(`
`)),g("grand-cercle","Plan passant par le centre","Le centre du cercle de section se confond avec celui de la sph\xE8re. La section est un grand cercle.",0,23,t`\draw[orange,line width=1.05pt] (O) -- (M) node[midway,above=2pt] {$R$};`,[t`\fill (O) circle (1.9pt) node[above left=2pt] {$H=\Omega$};`,S].join(`
`))];var a=String.raw,n=(d,u,p,o,c)=>({id:u,groupe:d,titre:p,code:`%! description {${o}}
${c}`}),i="Groupes de Galois",s="Groupes quotients",r="Plusieurs variables",l="G\xE9om\xE9trie diff\xE9rentielle",P="Physique",y="Espace",I=[n(i,"galois-correspondance","La correspondance de Galois","Les sous-groupes de D4 en haut, les corps interm\xE9diaires en bas. Un sous-groupe et son corps fixe occupent la m\xEAme place. Quand le groupe grandit, le corps diminue. Ici \u03B1 est la racine quatri\xE8me de 2, et \u03B2 vaut (1 + i)\u03B1.",a`\sousgroupes[renverse,largeur=1.53,hauteur=1.32,marque={1,3,8,10}]{D4}
\begin{scope}[yshift=-4.95cm]
\sousgroupes[renverse,largeur=1.53,hauteur=1.32,marque={1,3,8,10},noms={$\mathbb{Q}(\alpha,i)$,$\mathbb{Q}(\sqrt2,i)$,$\mathbb{Q}(\alpha)$,$\mathbb{Q}(i\alpha)$,$\mathbb{Q}(\beta)$,$\mathbb{Q}(\bar\beta)$,$\mathbb{Q}(i)$,$\mathbb{Q}(\sqrt2)$,$\mathbb{Q}(i\sqrt2)$,$\mathbb{Q}$}]{D4}
\end{scope}`),n(i,"galois-racines","Le groupe agit sur les racines","Les quatre racines de x puissance 4 moins 2 forment un carr\xE9. La rotation r les fait tourner, la conjugaison s \xE9change deux racines oppos\xE9es.",a`%! vue -2.9:2.9 -2.6:2.6
\draw[->,gray] (-2.7,0) -- (2.7,0); \draw[->,gray] (0,-2.4) -- (0,2.4);
\draw[gray!60,thin] (0,0) circle (1.8);
\filldraw[fill=blue!8,draw=blue,thick] (0:1.8) -- (90:1.8) -- (180:1.8) -- (270:1.8) -- cycle;
\foreach \t in {0,90,180,270} \draw[->,orange,thick] (\t+13:2.12) arc (\t+13:\t+77:2.12);
\draw[<->,teal,thick,densely dashed] (.16,1.45) to[bend left=24] (.16,-1.45);
\node[orange] at (45:2.42) {$r$}; \node[teal] at (.8,.5) {$s$};
\foreach \t in {0,90,180,270} \filldraw[fill=white,draw=blue,thick] (\t:1.8) circle (2.6pt);
\node[below right=3pt] at (0:1.8) {$\alpha$}; \node[above left=3pt] at (90:1.8) {$i\alpha$};
\node[below left=3pt] at (180:1.8) {$-\alpha$}; \node[below left=3pt] at (270:1.8) {$-i\alpha$};`),n(i,"galois-biquadratique","Trois corps entre \u211A et \u211A(\u221A2, \u221A3)","Le groupe de Galois est le groupe de Klein. Ses trois sous-groupes d\u2019ordre 2 donnent trois corps quadratiques, et pas un de plus.",a`\hasse[indices,hauteur=1.5]{Q/$\mathbb{Q}$,A/$\mathbb{Q}(\sqrt2)$,B/$\mathbb{Q}(\sqrt3)$,C/$\mathbb{Q}(\sqrt6)$,K/{$\mathbb{Q}(\sqrt2,\sqrt3)$}}{Q-A/2,Q-B/2,Q-C/2,A-K/2,B-K/2,C-K/2}`),n(i,"galois-periodes","Deux sommes de racines de l\u2019unit\xE9","Les six racines septi\xE8mes autres que 1 se partagent en deux triangles, \xE9chang\xE9s par la conjugaison. Leurs sommes, marqu\xE9es sur la droite en pointill\xE9s, sont deux nombres conjugu\xE9s, solutions d\u2019une \xE9quation du second degr\xE9.",a`%! vue -2.6:2.9 -2.55:2.55
\draw[->,gray] (-2.5,0) -- (2.7,0); \draw[->,gray] (0,-2.4) -- (0,2.4);
\draw[gray!60,thin] (0,0) circle (1.6);
\draw[gray,densely dashed] (-.8,-2.35) -- (-.8,2.35);
\foreach \c/\a/\b/\d in {blue/1/2/4,orange/3/5/6} \filldraw[fill=\c,fill opacity=.1,draw=\c,thick] ({360*\a/7}:1.6) -- ({360*\b/7}:1.6) -- ({360*\d/7}:1.6) -- cycle;
\foreach \k in {1,2,4} \fill[blue] ({360*\k/7}:1.6) circle (2.2pt) node[shift={({360*\k/7}:.3)}] {$\zeta\ifnum\k>1 ^{\k}\fi$};
\foreach \k in {3,5,6} \fill[orange] ({360*\k/7}:1.6) circle (2.2pt) node[shift={({360*\k/7}:.3)}] {$\zeta^{\k}$};
\fill (1.6,0) circle (1.8pt) node[below right=2pt] {$1$};
\filldraw[fill=blue,draw=white,thick] (-.8,2.117) circle (3.4pt) node[left=4pt] {$\eta$}; \filldraw[fill=orange,draw=white,thick] (-.8,-2.117) circle (3.4pt) node[left=4pt] {$\bar\eta$};`),n(i,"galois-resoluble","Pourquoi le degr\xE9 5 r\xE9siste","La cha\xEEne de S4 descend par des quotients cycliques d\u2019ordre 2, 3, 2, 2. Celle de S5 bute sur A5, qui est simple et non commutatif.",a`\begin{scope}[every node/.style={inner sep=4pt}]
\foreach \t/\y in {S_4/0,A_4/-1.2,V_4/-2.4,C_2/-3.6} \node[draw=blue,fill=blue!8,rounded corners=4pt,minimum width=10mm] at (0,\y) {$\t$};
\node[draw=blue,fill=blue!8,rounded corners=4pt,minimum width=10mm] at (0,-4.8) {$\{e\}$};
\foreach \q/\y in {2/-.6,3/-1.8,2/-3,2/-4.2} { \draw[blue,thick] (0,\y+.3) -- (0,\y-.3); \node[blue,right] at (.05,\y) {$C_{\q}$}; }
\node[draw=blue,fill=blue!8,rounded corners=4pt,minimum width=10mm] at (3,0) {$S_5$};
\node[draw=orange,fill=orange!12,rounded corners=4pt,minimum width=10mm] at (3,-1.2) {$A_5$};
\node[draw=orange,fill=orange!12,rounded corners=4pt,minimum width=10mm] at (3,-4.8) {$\{e\}$};
\draw[blue,thick] (3,-.3) -- (3,-.9); \node[blue,right] at (3.05,-.6) {$C_2$};
\draw[orange,very thick,densely dashed] (3,-1.5) -- (3,-4.5); \node[orange,right] at (3.05,-3) {$A_5$};
\end{scope}`),n(i,"galois-s4","Les sous-groupes de S\u2084","Un n\u0153ud par famille de sous-groupes conjugu\xE9s, avec leur nombre. Les cases bleues sont les sous-groupes distingu\xE9s.",a`\sousgroupes[classes,distingues,etiquettes=type,hauteur=1.35]{S4}`),n(s,"quotient-table","De la table du groupe \xE0 celle du quotient","La table de D4 est rang\xE9e par classes modulo le centre. Chaque bloc a une seule couleur, donc les classes se multiplient entre elles.",a`%! curseur a = 2 [0:2:0.05] {Rangement}
% etape {Voici la table de $D_4$. Une couleur par classe modulo le centre.} : a=0 | 1.2s
% etape {On range les classes côte à côte. Chaque bloc prend \bleu{une seule couleur}.} : a=1 3s
% bilan {Les classes se multiplient entre elles : c’est la table du \textbf{groupe quotient}.} : a=2 2s
\tablegroupe[quotient=centre,avance=\a]{D4}`),n(s,"quotient-cayley","Un graphe qui se replie","Dans le graphe de D4, deux points de m\xEAme couleur se rejoignent. Il reste les quatre classes modulo le centre.",a`%! vue -2.9:2.9 -2.7:2.7
%! curseur a = 0 [0:1:0.05] {Repli}
% etape {Chaque point est un élément de $D_4$. Deux éléments de même couleur sont dans la même classe.} : a=0 | 1.2s
% bilan {Chaque classe devient un point. Les flèches restent compatibles : c’est le graphe du \textbf{quotient}.} : a=1 3.5s
\cayley[classes=centre,contracte=\a]{D4}`),n(s,"quotient-classes","Classes \xE0 gauche, classes \xE0 droite","Dans S3, le sous-groupe engendr\xE9 par (1 2) donne deux partages diff\xE9rents. Il n\u2019est pas distingu\xE9, donc il n\u2019y a pas de groupe quotient.",a`\foreach \x/\t/\c/\d in {0/$gH$/orange/teal,3.6/$Hg$/teal/orange} {
\begin{scope}[xshift=\x cm,every node/.style={rounded corners=5pt,minimum width=12mm,minimum height=6.5mm,inner sep=2pt}]
\node[draw=blue,fill=blue!16] at (0,0) {$e$}; \node[draw=blue,fill=blue!16] at (1.5,0) {$(1\,2)$};
\node[draw=orange,fill=orange!18] at (0,-.95) {$(1\,3)$}; \node[draw=\c,fill=\c!18] at (1.5,-.95) {$(1\,2\,3)$};
\node[draw=teal,fill=teal!18] at (0,-1.9) {$(2\,3)$}; \node[draw=\d,fill=\d!18] at (1.5,-1.9) {$(1\,3\,2)$};
\node at (.75,.8) {\t};
\end{scope}}`),n(s,"quotient-isomorphisme","Le premier th\xE9or\xE8me d\u2019isomorphisme","Le morphisme de Z/12Z multiplie par 3. Chaque colonne est une classe modulo le noyau et n\u2019a qu\u2019une seule image. Les classes et les images se correspondent une \xE0 une.",a`\foreach \i/\c in {0/blue,1/orange,2/teal,3/violet} {
\filldraw[fill=\c!12,draw=\c,rounded corners=7pt] (\i*1.25-.42,-.42) rectangle (\i*1.25+.42,2.02);
\foreach \j in {0,1,2} \node at (\i*1.25,1.6-\j*.8) {$\pgfmathprintnumber{\numexpr\i+4*\j\relax}$};
\draw[->,\c,thick] (\i*1.25,-.55) -- (\i*1.25,-1.65);
\node[circle,draw=\c,fill=\c!26,minimum size=7.5mm,inner sep=1pt] at (\i*1.25,-2.1) {$\pgfmathprintnumber{\numexpr3*\i\relax}$}; }
\node[left] at (-.6,.8) {$G$}; \node[left] at (-.6,-1.1) {$f$}; \node[left] at (-.6,-2.1) {$\operatorname{Im} f$};
\node[blue] at (0,2.35) {$\ker f$};`),n(s,"quotient-cercle","La droite enroul\xE9e sur le cercle","La droite r\xE9elle s\u2019enroule en h\xE9lice au-dessus du cercle. Deux r\xE9els qui diff\xE8rent d\u2019un entier tombent sur le m\xEAme point : c\u2019est le quotient de R par Z.",a`%! vue -2.7:2.7 -2.2:3.2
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
\end{scope}`),n(s,"quotient-tore","Un carr\xE9 recoll\xE9 en tore","On recolle les bords oppos\xE9s d\u2019un carr\xE9. Le premier recollement donne un cylindre, le second donne un tore.",a`%! vue -3.4:3.2 -2.4:2.4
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
\end{scope}`)],U=[n(r,"derivees-partielles","Deux d\xE9riv\xE9es partielles, deux pentes","Par le point M passent deux coupes de la surface. Chaque d\xE9riv\xE9e partielle est la pente de la tangente \xE0 l\u2019une des coupes.",a`%! vue -3.1:3.3 -1.9:3
\begin{scope}[3d view={35}{24}]
\solide[z={2-(\x*\x+1.4*\y*\y)/3},domaine x={-1.9:1.9},domaine y={-1.9:1.9},nom=S,fill=blue!12,draw=gray]{surface}
\courbenappe[blue,very thick]{S}{\t,-.7}{-1.9:1.9}
\courbenappe[orange,very thick]{S}{.7,\t}{-1.9:1.9}
\pointnappe[taille=1.35]{S}{.7,-.7}{M}
\draw[blue,thick,->] (M) -- (M-u); \draw[orange,thick,->] (M) -- (M-v);
\node[left=4pt] at (M) {$M$};
\end{scope}`),n(r,"plan-tangent","Le plan tangent","Le plan contient les tangentes aux deux coupes. Le vecteur normal lui est perpendiculaire. Pr\xE8s de M, la surface et le plan se confondent.",a`%! vue -3.1:3.3 -1.9:3.3
\begin{scope}[3d view={35}{20}]
\solide[z={2-(\x*\x+1.4*\y*\y)/3},domaine x={-1.9:1.9},domaine y={-1.9:1.9},nom=S,fill=blue!14,draw=blue]{surface}
\plantangent[taille=1.15]{S}{.7,-.7}
\pointnappe[taille=1.2]{S}{.7,-.7}{M}
\draw[teal,very thick,->] (M) -- (M-n) node[right=2pt] {$\vec n$};
\node[below=2pt] at (M) {$M$};
\end{scope}`),n(r,"lignes-niveau","Du relief \xE0 la carte","Une ligne de niveau r\xE9unit les points de m\xEAme altitude. Pos\xE9es \xE0 plat, ces lignes forment la carte du relief. Plus elles sont serr\xE9es, plus la pente est forte.",a`%! vue -3.3:3.3 -3.3:2.3
\begin{scope}[3d view={30}{30}]
\solide[z={1.9*exp(-1.1*((\x+.9)^2+\y*\y))+1.2*exp(-1.3*((\x-1.1)^2+(\y-.3)^2))},domaine x={-2.4:2.4},domaine y={-2:2},maille={56,48},nom=S,couleur=hauteur,reseau=non,draw=gray]{surface}
\lignesniveau[blue]{S}{.3,.6,.9,1.2,1.5,1.8}
\draw[gray] (-2.4,-2,-2.2) -- (2.4,-2,-2.2) -- (2.4,2,-2.2) -- (-2.4,2,-2.2) -- cycle;
\lignesniveau[blue,sol=-2.2]{S}{.3,.6,.9,1.2,1.5,1.8}
\end{scope}`),n(r,"gradient","Le gradient coupe les lignes de niveau \xE0 angle droit","Vue de dessus d\u2019un relief. En chaque point, le gradient est perpendiculaire \xE0 la ligne de niveau et montre la plus forte mont\xE9e.",a`%! vue -2.9:2.9 -2.3:2.3
\begin{scope}[3d view={0}{90}]
\solide[z={2-(\x*\x+2*\y*\y)/3},domaine x={-2.7:2.7},domaine y={-2.1:2.1},maille={72,56},nom=S,couleur=hauteur,reseau=non,ombrage=non,contour=non,bord=non]{surface}
\lignesniveau[gray]{S}{-2,-1,-.2,.4,.9,1.3,1.6,1.85}
\end{scope}
\foreach \t in {20,65,115,160,200,245,295,340} {
\coordinate (P) at ({1.817*cos(\t)},{1.285*sin(\t)});
\draw[->,orange,very thick] (P) -- ++({-.42*1.817*cos(\t)},{-.84*1.285*sin(\t)}); \fill (P) circle (1.7pt); }`),n(r,"points-critiques","Sommet, creux et col","Aux trois points marqu\xE9s, le plan tangent est horizontal. Au sommet la surface descend de tous c\xF4t\xE9s, au creux elle monte, au col elle fait les deux.",a`%! vue -3.2:3.2 -2.5:2.5
\begin{scope}[3d view={32}{44}]
\solide[z={-.62*(sin(90*\x)+sin(90*\y))},domaine x={-2:2},domaine y={-2:2},maille={48,48},nom=S,couleur=hauteur,draw=gray]{surface}
\pointnappe[sans point]{S}{-1,-1}{A} \pointnappe[sans point]{S}{1,1}{B} \pointnappe[sans point]{S}{1,-1}{C}
\end{scope}
\foreach \p/\c/\t in {A/orange/sommet,B/blue/creux,C/teal/col} \filldraw[fill=\c,draw=white,thick] (\p) circle (3.2pt) node[above=4pt,black] {\small \t};`),n(r,"lagrange","Extremum sous contrainte","On cherche le plus haut niveau atteint sur l\u2019ellipse orange. Au point M, l\u2019ellipse touche une ligne de niveau : les deux gradients ont la m\xEAme direction.",a`%! vue -.45:3.6 -.45:2.7
\begin{scope}
\clip (0,0) rectangle (3.4,2.5);
\foreach \c in {.45,1.8,2.4,3.2} \draw[gray] plot[domain=.12:3.4,samples=90] (\x,{\c/\x});
\draw[blue,very thick] plot[domain=.3:3.4,samples=90] (\x,{1.25/\x});
\end{scope}
\draw[->,gray] (-.2,0) -- (3.5,0); \draw[->,gray] (0,-.2) -- (0,2.6);
\draw[orange,very thick] plot[domain=0:90,samples=60] ({2.5*cos(\x)},{sin(\x)});
\coordinate (M) at (1.7678,.7071);
\draw[->,blue,thick] (M) -- ++(.4,1); \draw[->,orange,thick] (M) -- ++(.24,.6);
\filldraw[fill=black,draw=white,thick] (M) circle (2.6pt); \node[below left=3pt] at (M) {$M$};`),n(r,"sans-limite","Une fonction sans limite \xE0 l\u2019origine","Sur chaque droite passant par l\u2019origine, la fonction garde une valeur constante. Cette valeur change avec la droite, donc il n\u2019y a pas de limite.",a`%! vue -2.9:2.9 -2.2:2.2
\begin{scope}[3d view={25}{32}]
\solide[x={\u*cos(\v)},y={\u*sin(\v)},z={2.4*sin(\v)*cos(\v)},domaine u={.02:2.2},domaine v={0:360},maille={16,96},reseau={5,24},nom=S,couleur=hauteur,draw=gray]{nappe}
\courbenappe[orange,very thick]{S}{\t,225}{.02:2.2}
\courbenappe[blue,very thick]{S}{\t,315}{.02:2.2}
\courbenappe[teal,very thick]{S}{\t,270}{.02:2.2}
\end{scope}`),n(r,"integrale-double","Un volume d\xE9coup\xE9 en colonnes","Chaque colonne a pour hauteur la valeur de la fonction. Plus la grille est fine, plus la somme des colonnes approche le volume sous la surface.",a`%! vue -3.1:3.1 -1.5:3.3
%! curseur n = 6 [2:10:1] {$n$}
\begin{scope}[3d view={30}{26}]
\foreach \j in {\n,...,1} \foreach \i in {1,...,\n} {
\pgfmathsetmacro\h{3.4/\n} \pgfmathsetmacro\a{-1.7+(\i-1)*\h} \pgfmathsetmacro\b{-1.7+(\j-1)*\h}
\pgfmathsetmacro\z{2.3-((\a+\h/2)^2+(\b+\h/2)^2)/3.2}
\filldraw[fill=blue!16,draw=blue,line join=round,very thin] (\a,\b,0) -- (\a+\h,\b,0) -- (\a+\h,\b,\z) -- (\a,\b,\z) -- cycle;
\filldraw[fill=blue!34,draw=blue,line join=round,very thin] (\a+\h,\b,0) -- (\a+\h,\b+\h,0) -- (\a+\h,\b+\h,\z) -- (\a+\h,\b,\z) -- cycle;
\filldraw[fill=blue!7,draw=blue,line join=round,very thin] (\a,\b,\z) -- (\a+\h,\b,\z) -- (\a+\h,\b+\h,\z) -- (\a,\b+\h,\z) -- cycle; }
\end{scope}`),n(r,"element-volume","Une colonne de volume","La colonne orange a pour base un petit morceau de la r\xE9gion R. Sa hauteur est la valeur de la fonction. En ajoutant toutes ces colonnes, on obtient le volume sous la surface.",a`%! vue -2.9:3.7 -2:3.6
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
\end{scope}`)],G=[n(l,"frenet","Le rep\xE8re de Frenet","La tangente montre o\xF9 va la courbe, la normale vers o\xF9 elle tourne. La binormale est perpendiculaire aux deux : elle suit la sortie hors du plan.",a`%! vue -2.7:2.7 -1.4:3.1
%! curseur t = 330 [60:640:5] {Position}
\begin{scope}[3d view={30}{25}]
\courbeespace[gray]{1.7*cos(\t),1.7*sin(\t),\t/300}{0:720}
\frenet[taille=1.05]{1.7*cos(\t),1.7*sin(\t),\t/300}{\t}
\end{scope}`),n(l,"cercle-osculateur","Le cercle osculateur et la d\xE9velopp\xE9e","En M, ce cercle \xE9pouse l\u2019ellipse mieux que tout autre. Quand M parcourt l\u2019ellipse, son centre d\xE9crit la courbe bleue : la d\xE9velopp\xE9e.",a`%! vue -2.9:2.9 -2.7:2.7
%! curseur t = 28 [0:360:2] {Position de $M$}
\frenet[cercle,rayon,sans noms,nom=F,taille=.01]{2.5*cos(\t),1.6*sin(\t)}{\t}
\draw[very thick] (0,0) ellipse (2.5 and 1.6);
\draw[blue,thick] plot[domain=0:360,samples=121] ({1.476*cos(\x)^3},{-2.306*sin(\x)^3});
\filldraw[fill=black,draw=white,thick] (F) circle (3pt); \filldraw[fill=orange,draw=white,thick] (F-c) circle (3pt);
\node at ($(F)!-.36cm!(F-c)$) {$M$};`),n(l,"courbure-gauss","Le signe de la courbure de Gauss","Sur la partie ext\xE9rieure du tore, la surface se courbe du m\xEAme c\xF4t\xE9 dans toutes les directions. \xC0 l\u2019int\xE9rieur, elle ressemble \xE0 une selle. Les cercles rouges s\xE9parent les deux zones.",a`%! vue -3.1:3.1 -2.5:2.5
%! etiquettes fixes
\begin{scope}[3d view={30}{42}]
\solide[rayon=2,petit rayon=.85,nom=T,couleur=courbure,draw=gray]{tore}
\courbenappe[red,very thick]{T}{\t,90}{0:360}
\courbenappe[red,very thick]{T}{\t,-90}{0:360}
\end{scope}
\begin{scope}[3d view={30}{42}]
\pointnappe[sans point]{T}{-62,28}{P} \pointnappe[sans point]{T}{118,150}{N}
\end{scope}
\node[orange] at (P) {\small $K>0$}; \node[blue] at (N) {\small $K<0$};`),n(l,"application-gauss","L\u2019application de Gauss","On transporte les vecteurs normaux de la surface au centre d\u2019une sph\xE8re. L\u2019aire couverte sur la sph\xE8re mesure la courbure totale du morceau.",a`%! vue -3.4:3.4 -1.9:2.3
\begin{scope}[xshift=-1.7cm,3d view={30}{25}]
\solide[z={.9-.34*(\x*\x+\y*\y)},domaine x={-1.2:1.2},domaine y={-1.2:1.2},nom=S,fill=blue!14,draw=blue]{surface}
\foreach \a/\b in {-.8/-.8,.8/-.8,.8/.8,0/0,-.8/.8} { \pointnappe[taille=.75]{S}{\a,\b}{P} \draw[->,orange,thick] (P) -- (P-n); }
\end{scope}
\begin{scope}[xshift=1.75cm,3d view={30}{25}]
\solide[rayon=1.35,fill=gray!8,draw=gray,cachees=non]{sphere}
\solide[x={.918*\u/sqrt(1+.4624*(\u*\u+\v*\v))},y={.918*\v/sqrt(1+.4624*(\u*\u+\v*\v))},z={1.35/sqrt(1+.4624*(\u*\u+\v*\v))},domaine u={-1.2:1.2},domaine v={-1.2:1.2},nom=G,fill=blue!22,draw=blue]{nappe}
\foreach \a/\b in {-.8/-.8,.8/-.8,.8/.8,0/0,-.8/.8} { \pgfmathsetmacro\q{1.35/sqrt(1+.4624*(\a*\a+\b*\b))} \draw[->,orange,thick] (0,0,0) -- ({.68*\a*\q},{.68*\b*\q},\q); }
\end{scope}`),n(l,"geodesiques","Des chemins droits qui se rejoignent ou s\u2019\xE9cartent","Des g\xE9od\xE9siques partent d\u2019un m\xEAme point. Sur la sph\xE8re, la courbure positive les ram\xE8ne au point oppos\xE9. Sur la selle, la courbure n\xE9gative les \xE9carte.",a`%! vue -3.5:3.5 -1.8:1.9
\begin{scope}[xshift=-1.8cm,3d view={30}{18}]
\solide[x={1.5*cos(\u)*cos(\v)},y={1.5*sin(\u)*cos(\v)},z={1.5*sin(\v)},domaine u={0:360},domaine v={-90:90},nom=S,fill=blue!10,draw=gray,reseau=non]{nappe}
\foreach \a in {62,76,90,104,118} \geodesique[orange,thick]{S}{-60,-89.5}{\a}{4.7}
\end{scope}
\begin{scope}[xshift=1.7cm,3d view={30}{38}]
\solide[z={.42*(\x*\x-\y*\y)},domaine x={-1.2:1.2},domaine y={-1.2:1.2},nom=H,fill=blue!10,draw=gray]{surface}
\foreach \a in {62,76,90,104,118} \geodesique[orange,thick]{H}{0,-1.15}{\a}{2.3}
\pointnappe{H}{0,-1.15}{D}
\end{scope}`),n(l,"transport-parallele","Le vecteur ne revient pas comme il est parti","On d\xE9place un vecteur le long d\u2019un parall\xE8le, sans jamais le faire tourner dans la surface. Il part en bleu et revient en orange : il a chang\xE9 de direction : la courbure se lit dans cet angle.",a`%! vue -2.6:2.6 -2.3:2.5
\begin{scope}[3d view={30}{32}]
\solide[x={2*cos(\u)*cos(\v)},y={2*sin(\u)*cos(\v)},z={2*sin(\v)},domaine u={0:360},domaine v={-90:90},nom=S,fill=blue!10,draw=gray,reseau={8,4}]{nappe}
\courbenappe[blue,thick]{S}{\t,30}{0:360}
\transport[nombre=13,taille=.75]{S}{\t,30}{-60:300}{90}
\pointnappe[taille=.75]{S}{-60,30}{A}
\draw[->,blue,very thick] (A) -- (A-v);
\end{scope}`),n(l,"gauss-bonnet","Un triangle \xE0 trois angles droits","Sur la sph\xE8re, les c\xF4t\xE9s du triangle sont des arcs de grands cercles. La somme des angles d\xE9passe 180 degr\xE9s, et cet exc\xE8s est proportionnel \xE0 l\u2019aire.",a`%! vue -2.4:2.4 -2.3:2.4
\begin{scope}[3d view={135}{28}]
\solide[x={2*cos(\u)*cos(\v)},y={2*sin(\u)*cos(\v)},z={2*sin(\v)},domaine u={0:360},domaine v={-90:90},nom=S,fill=blue!7,draw=gray,reseau=non]{nappe}
\courbenappe[gray,thin]{S}{\t,0}{0:360}
\solide[x={2.004*cos(\u)*cos(\v)},y={2.004*sin(\u)*cos(\v)},z={2.004*sin(\v)},domaine u={0:90},domaine v={0:90},nom=T,fill=orange!24,draw=orange,reseau=non]{nappe}
\draw[orange,semithick] (.31,0,1.98) -- (.31,.31,1.955) -- (0,.31,1.98) (1.98,.31,0) -- (1.955,.31,.31) -- (1.98,0,.31) (0,1.98,.31) -- (.31,1.955,.31) -- (.31,1.98,0);
\end{scope}`),n(l,"catenoide-helicoide","Deux surfaces, une m\xEAme g\xE9om\xE9trie","Le cat\xE9no\xEFde se d\xE9forme en h\xE9lico\xEFde sans \xE9tirement ni d\xE9chirure. La couleur donne la courbure de Gauss : elle ne change en aucun point.",a`%! vue -2.4:2.4 -2.65:2.65
%! curseur a = 0 [0:90:2] {Déformation}
% etape {Voici un caténoïde. La couleur donne la courbure en chaque point.} : a=0 | 1.2s
% bilan {Il devient un hélicoïde sans être étiré. Les couleurs n’ont pas changé : la \textbf{courbure} est conservée.} : a=90 4s
\begin{scope}[3d view={30}{24}]
\solide[x={.66*(cos(\a)*cosh(\v)*cos(\u)+sin(\a)*sinh(\v)*sin(\u))},y={.66*(cos(\a)*cosh(\v)*sin(\u)-sin(\a)*sinh(\v)*cos(\u))},z={.66*(cos(\a)*\v+sin(\a)*\u*pi/180)},domaine u={-180:180},domaine v={-1.35:1.35},maille={72,28},reseau={18,6},nom=S,couleur=courbure,draw=gray]{nappe}
\end{scope}`),n(l,"mobius","Une surface qui n\u2019a qu\u2019un c\xF4t\xE9","On suit le vecteur normal le long du ruban de M\xF6bius. Il part en bleu. Apr\xE8s un tour complet, il revient au m\xEAme point en orange, dans l\u2019autre sens.",a`%! vue -3.1:3.1 -1.9:2.2
\begin{scope}[3d view={20}{38}]
\solide[x={(2+\v*cos(\u/2))*cos(\u)},y={(2+\v*cos(\u/2))*sin(\u)},z={\v*sin(\u/2)},domaine u={0:360},domaine v={-.62:.62},maille={90,8},reseau={24,4},nom=M,fill=teal!14,draw=teal]{nappe}
\courbenappe[gray]{M}{\t,0}{0:360}
\transport[normale,nombre=11,taille=.6,gray,thick]{M}{\t,0}{210:510}
\transport[normale,nombre=1,taille=.75,blue,very thick]{M}{\t,0}{180:181}
\transport[normale,nombre=1,taille=.75,orange,very thick]{M}{\t,0}{540:541}
\end{scope}`)],N=[n(y,"cylindre-tronque","Le cylindre tronqu\xE9","Un plan inclin\xE9 coupe le cylindre suivant une ellipse. Le cercle vert est \xE0 la hauteur du centre de l\u2019ellipse. Ce qui d\xE9passe \xE0 gauche comble exactement le vide \xE0 droite : le volume est celui du cylindre droit de hauteur h.",a`%! vue -3.4:3.5 -1.1:3.9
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
\end{scope}`),n(y,"surface-revolution","Une surface de r\xE9volution","La courbe rouge tourne autour de l\u2019axe des abscisses. Chacun de ses points d\xE9crit un cercle, comme le cercle vert. La courbe orange montre la position atteinte.",a`%! vue -3.1:3.5 -2:2.5
%! etiquettes fixes
%! curseur a = 250 [0:360:5] {Angle de rotation}
\begin{scope}[3d view={28}{16}]
\solide[x={\v},y={(1.05+.42*sin(75*\v+20))*sin(\u)},z={(1.05+.42*sin(75*\v+20))*cos(\u)},domaine u={0:\a+.01},domaine v={-2:2},maille={72,28},reseau={16,9},nom=S,fill=blue!12,draw=blue]{nappe}
\axesespace[derriere=S,noms={$x$,$y$,$z$}]{-2.5:3,0:2.4,0:2.1}
\courbenappe[orange,very thick]{S}{\a,\t}{-2:2}
\courbenappe[red,very thick]{S}{0,\t}{-2:2}
\pointnappe{S}{0,-1.1}{A} \pointnappe[orange]{S}{\a,-1.1}{B}
\courbenappe[teal,thick]{S}{\t,-1.1}{0:\a}
\end{scope}`),n(y,"angles-directeurs","Les angles directeurs d\u2019un vecteur","Le vecteur est la diagonale d\u2019un pav\xE9. Il fait un angle avec chacun des trois axes. Ces trois angles suffisent \xE0 donner sa direction.",a`%! couleurs natives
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
\end{scope}`)],Q=[n(P,"cercle-mohr","Le cercle de Mohr","En gris, l\u2019\xE9tat des contraintes avant rotation. En orange, le m\xEAme \xE9tat lu sur des axes tourn\xE9s de \u03C6. Le diam\xE8tre tourne de 2\u03C6 autour du centre, mais le cercle ne change pas.",a`%! vue -2.6:12.9 -6.6:6.6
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
\draw[gray,thick] (.18,\c) -- (-.18,\c) node[left=1pt] {\small $\tau_{xy}$}; \draw[orange,thick] (.18,\t) -- (-.18,\t) node[left=1pt] {\small $\tau_{uv}$};`),n(P,"mohr-facette","Une facette et son point sur le cercle","\xC0 gauche, une facette dont la normale fait un angle \u03B8 avec la premi\xE8re direction principale. \xC0 droite, le point M donne ses deux contraintes : la normale en bleu, la tangentielle en orange. Quand la facette tourne de \u03B8, M tourne de 2\u03B8 en sens inverse.",a`%! vue -3.75:3.55 -2:2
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
\filldraw[fill=black,draw=white,thick] (\s,\c) circle (2.8pt) node[below right=2pt] {$M$};`)],R=[...I,...U,...G,...N,...Q];var W=String.raw,D=[{id:"logo-mathix",groupe:"Logo",titre:"Le logo Mathix",code:W`%! description {Le mot « Mathix », sa devise et les lignes de niveau du fond. Tout est tracé en courbes : le dessin reste net à toute taille.}
%! vue 0:10 0:10
\definecolor{encre}{HTML}{121D2C} \definecolor{rouge}{HTML}{D83130} \definecolor{ardoise}{HTML}{2F3A4C}
\definecolor{ciel}{HTML}{E4EBF0} \definecolor{papier}{HTML}{FDFEFE} \definecolor{courbe}{HTML}{A9B2BC}
\tikzset{niveau/.style={draw=courbe,line width=.5pt,line cap=butt,opacity=.62},niveau pale/.style={niveau,opacity=.38},niveau fin/.style={niveau,opacity=.17}}
% Le fond
\shade[left color=papier,right color=ciel,shading angle=-45] (0,0) rectangle (10,10);
% Les lignes de niveau : pleines, puis de plus en plus pâles vers le bord
\draw[niveau] (4.914,8.758) .. controls (5.472,8.279) and (6.199,8.396) .. (6.753,7.946) .. controls (7.007,7.74) and (7.19,7.463) .. (7.371,7.194) .. controls (7.76,6.618) and (8.125,6.045) .. (8.777,5.74)
 (3.196,8.781) .. controls (3.15,8.591) and (3.084,8.405) .. (3.003,8.227) .. controls (2.931,8.07) and (2.834,7.932) .. (2.743,7.786) .. controls (2.522,7.434) and (2.281,7.06) .. (1.94,6.81) .. controls (1.7,6.634) and (1.417,6.551) .. (1.144,6.443)
 (2.673,7.741) .. controls (2.555,7.653) and (2.442,7.561) .. (2.31,7.493) .. controls (1.931,7.3) and (1.505,7.242) .. (1.129,7.029)
 (7.434,8.836) .. controls (7.892,8.582) and (8.11,8.069) .. (8.435,7.683) .. controls (8.55,7.546) and (8.681,7.421) .. (8.824,7.313)
 (2.702,8.789) .. controls (2.553,8.148) and (2.237,8.02) .. (1.692,7.761) .. controls (1.508,7.674) and (1.329,7.576) .. (1.149,7.482)
 (2.253,8.927) .. controls (2.236,8.881) and (2.218,8.835) .. (2.197,8.791)
 (2.197,8.791) .. controls (1.997,8.366) and (1.596,8.1) .. (1.17,7.939)
 (5.344,1.195) .. controls (5.634,1.547) and (6.017,1.828) .. (6.233,1.217)
 (8.283,1.403) .. controls (7.793,1.748) and (7.152,1.78) .. (6.586,1.907) .. controls (6.231,1.987) and (5.87,2.091) .. (5.546,2.259) .. controls (5.085,2.499) and (4.887,2.886) .. (4.551,3.251) .. controls (4.419,3.393) and (4.232,3.579) .. (4.019,3.514) .. controls (3.789,3.444) and (3.624,3.111) .. (3.524,2.917) .. controls (3.382,2.64) and (3.283,2.348) .. (3.165,2.061) .. controls (3.046,1.77) and (2.914,1.481) .. (2.758,1.206)
 (6.604,1.186) .. controls (6.197,2.001) and (5.797,2.821) .. (5.388,3.636)
 (2.09,1.226) .. controls (2.739,1.89) and (3.059,2.786) .. (3.409,3.629)
 (2.995,4.144) -- (2.878,4.056)
 (2.418,3.657) .. controls (1.87,3.068) and (1.635,2.269) .. (1.243,1.58)
 (8.857,2.397) .. controls (8.284,2.536) and (7.686,2.679) .. (7.208,3.041) .. controls (6.772,3.37) and (6.485,3.873) .. (6.202,4.33)
 (4.486,5.822) .. controls (4.152,5.928) and (3.883,6.136) .. (3.645,6.389) .. controls (3.473,6.572) and (3.242,6.873) .. (2.985,6.926) .. controls (2.645,6.996) and (2.39,6.578) .. (2.248,6.331) .. controls (1.952,5.817) and (1.759,5.248) .. (1.457,4.736) .. controls (1.308,4.484) and (1.123,4.253) .. (.931,4.032)
 (1.057,5.507) .. controls (1.705,5.855) and (1.987,6.408) .. (2.351,7.018) .. controls (2.527,7.313) and (2.746,7.742) .. (3.059,7.908) .. controls (3.48,8.131) and (3.793,7.744) .. (4.049,7.469) .. controls (4.182,7.326) and (4.318,7.185) .. (4.483,7.077) .. controls (5.056,6.698) and (5.326,7.031) .. (5.805,6.848) .. controls (6.338,6.645) and (6.736,5.856) .. (7.038,5.397)
 (7.925,4.42) .. controls (8.208,4.249) and (8.508,4.139) .. (8.819,4.031)
 (.988,2.572) .. controls (1.2,2.957) and (1.369,3.365) .. (1.534,3.772)
 (1.641,4.036) .. controls (1.814,4.463) and (2.009,4.969) .. (2.274,5.344) .. controls (2.38,5.493) and (2.531,5.674) .. (2.728,5.681) .. controls (3.012,5.691) and (3.244,5.487) .. (3.476,5.355) .. controls (3.576,5.298) and (3.683,5.259) .. (3.79,5.219);
\draw[niveau pale] (4.636,9.066) -- (4.727,8.951)
 (4.727,8.951) .. controls (4.784,8.882) and (4.847,8.816) .. (4.914,8.758)
 (8.777,5.74) .. controls (8.851,5.706) and (8.927,5.675) .. (9.003,5.646)
 (3.252,9.068) -- (3.225,8.924)
 (3.225,8.924) .. controls (3.216,8.876) and (3.208,8.828) .. (3.196,8.781)
 (1.144,6.443) .. controls (1.069,6.413) and (.995,6.378) .. (.921,6.344)
 (1.129,7.029) .. controls (1.058,6.989) and (.99,6.946) .. (.923,6.898)
 (6.932,9.026) .. controls (7.105,8.982) and (7.278,8.923) .. (7.434,8.836)
 (8.824,7.313) .. controls (8.876,7.274) and (8.93,7.237) .. (8.983,7.2)
 (2.752,9.079) -- (2.731,8.933)
 (2.731,8.933) .. controls (2.723,8.885) and (2.713,8.837) .. (2.702,8.789)
 (1.149,7.482) -- (.932,7.37)
 (2.299,9.066) -- (2.253,8.927)
 (1.17,7.939) .. controls (1.093,7.91) and (1.015,7.887) .. (.937,7.863)
 (5.191,1.005) -- (5.344,1.195)
 (6.233,1.217) .. controls (6.258,1.147) and (6.278,1.077) .. (6.297,1.006)
 (8.417,1.296) .. controls (8.374,1.333) and (8.33,1.371) .. (8.283,1.403)
 (2.758,1.206) .. controls (2.717,1.135) and (2.673,1.067) .. (2.625,1.001)
 (6.694,1.012) -- (6.604,1.186)
 (5.388,3.636) -- (5.331,3.744)
 (1.965,1.108) .. controls (2.007,1.147) and (2.05,1.185) .. (2.09,1.226)
 (3.409,3.629) .. controls (3.428,3.674) and (3.45,3.718) .. (3.47,3.762)
 (3.59,4.026) .. controls (3.639,4.125) and (3.69,4.222) .. (3.747,4.317)
 (3.235,4.312) -- (3.114,4.23)
 (3.114,4.23) -- (2.995,4.144)
 (2.878,4.056) -- (2.761,3.967)
 (2.761,3.967) .. controls (2.636,3.872) and (2.525,3.772) .. (2.418,3.657)
 (1.243,1.58) -- (1.146,1.411)
 (8.999,2.362) -- (8.857,2.397)
 (6.202,4.33) .. controls (5.994,4.667) and (5.808,5.02) .. (5.533,5.31)
 (5.117,5.632) .. controls (4.913,5.727) and (4.698,5.754) .. (4.486,5.822)
 (.927,5.44) -- (1.057,5.507)
 (7.038,5.397) .. controls (7.282,5.027) and (7.537,4.653) .. (7.925,4.42)
 (8.819,4.031) -- (8.98,3.973)
 (.921,2.442) -- (.988,2.572)
 (1.534,3.772) -- (1.641,4.036);
\draw[niveau fin] (6.693,9.075) .. controls (6.773,9.064) and (6.853,9.045) .. (6.932,9.026)
 (8.523,1.194) .. controls (8.488,1.229) and (8.454,1.264) .. (8.417,1.296)
 (1.854,1.013) -- (1.965,1.108)
 (3.47,3.762) .. controls (3.51,3.851) and (3.547,3.939) .. (3.59,4.026)
 (5.533,5.31) .. controls (5.41,5.441) and (5.282,5.555) .. (5.117,5.632);
% Le mot
\fill[encre] (1.177,6.162) .. controls (1.166,6.138) and (1.165,6.125) .. (1.174,6.1) .. controls (1.247,6.043) and (1.365,6.081) .. (1.426,5.97) .. controls (1.467,5.895) and (1.438,5.682) .. (1.43,5.593) .. controls (1.409,5.365) and (1.393,5.136) .. (1.369,4.908) .. controls (1.358,4.801) and (1.363,4.675) .. (1.317,4.576) .. controls (1.259,4.453) and (1.185,4.494) .. (1.11,4.447) .. controls (1.1,4.423) and (1.099,4.409) .. (1.106,4.384) .. controls (1.146,4.36) and (1.21,4.377) .. (1.256,4.38) .. controls (1.361,4.388) and (1.465,4.385) .. (1.571,4.381) .. controls (1.619,4.378) and (1.686,4.361) .. (1.728,4.385) .. controls (1.736,4.407) and (1.737,4.418) .. (1.731,4.441) .. controls (1.673,4.489) and (1.579,4.452) .. (1.518,4.554) .. controls (1.473,4.63) and (1.485,4.734) .. (1.49,4.819) .. controls (1.502,5.021) and (1.518,5.223) .. (1.533,5.425) .. controls (1.537,5.477) and (1.541,5.658) .. (1.556,5.695) .. controls (1.567,5.722) and (1.551,5.684) .. (1.566,5.702) .. controls (1.609,5.647) and (1.675,5.45) .. (1.706,5.374) .. controls (1.793,5.159) and (1.878,4.944) .. (1.968,4.73) .. controls (1.991,4.675) and (2.082,4.418) .. (2.103,4.39) .. controls (2.11,4.381) and (2.115,4.379) .. (2.124,4.372) .. controls (2.139,4.371) and (2.154,4.368) .. (2.167,4.378) .. controls (2.184,4.389) and (2.289,4.636) .. (2.306,4.675) -- (2.606,5.326) .. controls (2.65,5.421) and (2.727,5.62) .. (2.78,5.696) .. controls (2.793,5.678) and (2.781,5.713) .. (2.789,5.688) .. controls (2.8,5.657) and (2.799,5.473) .. (2.802,5.425) .. controls (2.812,5.228) and (2.819,5.03) .. (2.824,4.832) .. controls (2.827,4.743) and (2.847,4.624) .. (2.803,4.543) .. controls (2.754,4.451) and (2.674,4.488) .. (2.609,4.444) .. controls (2.601,4.418) and (2.601,4.406) .. (2.613,4.382) .. controls (2.665,4.363) and (2.764,4.381) .. (2.823,4.385) .. controls (2.94,4.392) and (3.057,4.387) .. (3.174,4.381) .. controls (3.227,4.378) and (3.324,4.36) .. (3.368,4.385) .. controls (3.38,4.41) and (3.384,4.439) .. (3.355,4.454) .. controls (3.343,4.461) and (3.325,4.46) .. (3.312,4.462) .. controls (3.219,4.481) and (3.149,4.528) .. (3.132,4.626) .. controls (3.111,4.745) and (3.111,4.871) .. (3.105,4.991) -- (3.074,5.598) .. controls (3.07,5.696) and (3.043,5.899) .. (3.092,5.982) .. controls (3.148,6.078) and (3.261,6.047) .. (3.327,6.098) .. controls (3.336,6.123) and (3.337,6.136) .. (3.325,6.16) .. controls (3.282,6.182) and (3.229,6.165) .. (3.182,6.162) .. controls (3.111,6.159) and (2.872,6.16) .. (2.824,6.147) .. controls (2.784,6.084) and (2.758,5.945) .. (2.722,5.866) .. controls (2.619,5.64) and (2.512,5.415) .. (2.412,5.187) .. controls (2.383,5.122) and (2.28,4.869) .. (2.239,4.836) .. controls (2.199,4.876) and (2.122,5.103) .. (2.096,5.17) .. controls (2.008,5.395) and (1.914,5.618) .. (1.823,5.841) .. controls (1.79,5.924) and (1.749,6.081) .. (1.705,6.147) .. controls (1.661,6.161) and (1.4,6.158) .. (1.326,6.164) .. controls (1.28,6.167) and (1.219,6.183) .. (1.177,6.162) -- cycle;
\fill[rouge,even odd rule] (4.486,5.433) .. controls (4.419,5.47) and (4.418,5.531) .. (4.314,5.525) .. controls (4.203,5.518) and (4.105,5.414) .. (4.025,5.347) .. controls (3.838,5.188) and (3.482,4.797) .. (3.455,4.549) .. controls (3.435,4.362) and (3.602,4.333) .. (3.743,4.392) .. controls (3.882,4.451) and (3.998,4.57) .. (4.1,4.679) .. controls (4.136,4.717) and (4.208,4.818) .. (4.251,4.833) .. controls (4.256,4.817) and (4.259,4.84) .. (4.258,4.821) .. controls (4.257,4.801) and (4.243,4.778) .. (4.236,4.76) .. controls (4.198,4.665) and (4.078,4.48) .. (4.182,4.397) .. controls (4.323,4.284) and (4.561,4.481) .. (4.657,4.579) .. controls (4.697,4.62) and (4.784,4.702) .. (4.751,4.761) .. controls (4.742,4.762) and (4.74,4.767) .. (4.73,4.764) .. controls (4.668,4.743) and (4.552,4.555) .. (4.446,4.597) .. controls (4.413,4.66) and (4.48,4.802) .. (4.507,4.867) .. controls (4.559,4.992) and (4.602,5.123) .. (4.648,5.251) .. controls (4.671,5.317) and (4.706,5.382) .. (4.724,5.449) .. controls (4.749,5.543) and (4.599,5.577) .. (4.565,5.553) .. controls (4.525,5.527) and (4.523,5.463) .. (4.486,5.433) -- cycle (4.252,5.369) .. controls (4.316,5.384) and (4.409,5.347) .. (4.414,5.272) .. controls (4.416,5.241) and (4.401,5.208) .. (4.387,5.182) .. controls (4.302,5.012) and (4.153,4.835) .. (4.012,4.707) .. controls (3.964,4.665) and (3.901,4.603) .. (3.834,4.597) .. controls (3.692,4.584) and (3.761,4.799) .. (3.791,4.866) .. controls (3.864,5.033) and (4.063,5.325) .. (4.252,5.369) -- cycle;
\fill[encre] (5.065,5.395) .. controls (5.114,5.36) and (5.194,5.402) .. (5.244,5.36) .. controls (5.249,5.291) and (5.205,5.209) .. (5.182,5.144) -- (5.018,4.675) .. controls (4.996,4.612) and (4.944,4.51) .. (4.956,4.443) .. controls (4.972,4.356) and (5.069,4.368) .. (5.131,4.392) .. controls (5.218,4.425) and (5.501,4.622) .. (5.501,4.714) .. controls (5.487,4.713) and (5.503,4.724) .. (5.488,4.717) .. controls (5.463,4.705) and (5.443,4.675) .. (5.424,4.657) .. controls (5.371,4.609) and (5.261,4.513) .. (5.185,4.529) .. controls (5.101,4.547) and (5.143,4.661) .. (5.161,4.713) .. controls (5.213,4.865) and (5.266,5.017) .. (5.323,5.168) .. controls (5.34,5.214) and (5.366,5.325) .. (5.395,5.359) .. controls (5.441,5.412) and (5.663,5.358) .. (5.724,5.397) .. controls (5.741,5.408) and (5.744,5.424) .. (5.747,5.441) .. controls (5.684,5.48) and (5.518,5.426) .. (5.447,5.469) .. controls (5.434,5.544) and (5.525,5.674) .. (5.522,5.741) .. controls (5.521,5.754) and (5.518,5.742) .. (5.513,5.752) .. controls (5.484,5.748) and (5.465,5.73) .. (5.442,5.711) .. controls (5.339,5.627) and (5.347,5.527) .. (5.291,5.474) .. controls (5.231,5.416) and (5.103,5.496) .. (5.065,5.395) -- cycle;
\fill[encre] (6.023,6.189) .. controls (6.027,6.182) and (6.018,6.182) .. (6.027,6.176) .. controls (6.072,6.145) and (6.139,6.172) .. (6.161,6.104) .. controls (6.185,6.027) and (6.107,5.831) .. (6.085,5.749) .. controls (6.011,5.479) and (5.932,5.209) .. (5.852,4.941) -- (5.737,4.54) .. controls (5.723,4.492) and (5.691,4.423) .. (5.723,4.38) .. controls (5.741,4.374) and (5.754,4.369) .. (5.771,4.381) .. controls (5.794,4.397) and (5.897,4.614) .. (5.921,4.657) .. controls (6.044,4.872) and (6.186,5.117) .. (6.367,5.288) .. controls (6.429,5.346) and (6.524,5.441) .. (6.618,5.422) .. controls (6.721,5.402) and (6.711,5.263) .. (6.704,5.184) .. controls (6.687,4.988) and (6.594,4.709) .. (6.474,4.551) .. controls (6.434,4.498) and (6.367,4.429) .. (6.293,4.45) .. controls (6.252,4.461) and (6.235,4.515) .. (6.189,4.511) .. controls (6.129,4.506) and (6.117,4.431) .. (6.157,4.394) .. controls (6.252,4.305) and (6.441,4.452) .. (6.508,4.52) .. controls (6.681,4.695) and (6.795,4.954) .. (6.84,5.194) .. controls (6.857,5.282) and (6.868,5.402) .. (6.8,5.474) .. controls (6.733,5.544) and (6.623,5.514) .. (6.549,5.474) .. controls (6.378,5.381) and (6.242,5.216) .. (6.127,5.063) .. controls (6.1,5.027) and (6.033,4.92) .. (5.998,4.903) .. controls (5.989,4.899) and (5.986,4.903) .. (5.977,4.902) .. controls (5.961,4.956) and (6.035,5.153) .. (6.053,5.218) .. controls (6.124,5.462) and (6.19,5.706) .. (6.263,5.949) .. controls (6.281,6.009) and (6.355,6.234) .. (6.344,6.28) .. controls (6.335,6.282) and (6.332,6.285) .. (6.323,6.285) .. controls (6.29,6.284) and (6.064,6.222) .. (6.037,6.205) .. controls (6.029,6.2) and (6.028,6.196) .. (6.023,6.189) -- cycle;
\fill[encre] (7.055,5.208) .. controls (7.131,5.212) and (7.209,5.337) .. (7.303,5.308) .. controls (7.334,5.254) and (7.271,5.145) .. (7.249,5.089) .. controls (7.184,4.926) and (7.121,4.762) .. (7.049,4.602) .. controls (7.026,4.55) and (6.974,4.466) .. (7.003,4.408) .. controls (7.033,4.347) and (7.119,4.369) .. (7.168,4.389) .. controls (7.282,4.434) and (7.388,4.529) .. (7.466,4.621) .. controls (7.489,4.648) and (7.531,4.687) .. (7.536,4.723) .. controls (7.538,4.738) and (7.533,4.723) .. (7.529,4.734) .. controls (7.453,4.7) and (7.294,4.443) .. (7.178,4.527) .. controls (7.154,4.589) and (7.199,4.664) .. (7.222,4.721) .. controls (7.291,4.893) and (7.364,5.064) .. (7.436,5.234) .. controls (7.457,5.286) and (7.511,5.387) .. (7.507,5.441) .. controls (7.506,5.455) and (7.5,5.463) .. (7.494,5.474) .. controls (7.408,5.527) and (7.203,5.357) .. (7.134,5.302) .. controls (7.109,5.282) and (7.063,5.252) .. (7.051,5.221) .. controls (7.046,5.206) and (7.055,5.22) .. (7.055,5.208) -- cycle;
\fill[rouge] (7.649,6.033) .. controls (7.52,6.015) and (7.472,5.787) .. (7.625,5.804) .. controls (7.754,5.818) and (7.791,6.053) .. (7.649,6.033) -- cycle;
\fill[encre] (8.323,5.043) .. controls (8.266,5.109) and (8.255,5.423) .. (8.176,5.48) .. controls (8.068,5.558) and (7.829,5.276) .. (7.863,5.184) .. controls (7.875,5.188) and (7.864,5.176) .. (7.876,5.186) .. controls (7.916,5.217) and (7.98,5.366) .. (8.061,5.363) .. controls (8.125,5.36) and (8.15,5.201) .. (8.162,5.15) .. controls (8.175,5.094) and (8.228,4.941) .. (8.215,4.893) .. controls (8.202,4.843) and (7.998,4.607) .. (7.952,4.562) .. controls (7.922,4.533) and (7.878,4.492) .. (7.832,4.499) .. controls (7.778,4.509) and (7.783,4.565) .. (7.761,4.6) .. controls (7.663,4.601) and (7.568,4.368) .. (7.739,4.366) .. controls (7.941,4.363) and (8.125,4.791) .. (8.229,4.832) .. controls (8.293,4.779) and (8.295,4.443) .. (8.409,4.381) .. controls (8.551,4.304) and (8.671,4.5) .. (8.712,4.607) .. controls (8.727,4.648) and (8.761,4.711) .. (8.738,4.75) .. controls (8.678,4.712) and (8.656,4.523) .. (8.541,4.5) .. controls (8.445,4.481) and (8.419,4.652) .. (8.402,4.718) .. controls (8.388,4.775) and (8.334,4.933) .. (8.344,4.982) .. controls (8.351,5.019) and (8.387,5.056) .. (8.409,5.087) .. controls (8.465,5.164) and (8.617,5.405) .. (8.732,5.362) .. controls (8.777,5.345) and (8.774,5.296) .. (8.799,5.265) .. controls (8.941,5.277) and (8.939,5.555) .. (8.731,5.488) .. controls (8.606,5.447) and (8.505,5.276) .. (8.434,5.173) .. controls (8.404,5.132) and (8.372,5.058) .. (8.323,5.043) -- cycle;
% La devise
\fill[ardoise,even odd rule] (1.409,3.974) .. controls (1.41,3.973) and (1.405,3.971) .. (1.406,3.969) .. controls (1.411,3.96) and (1.421,3.958) .. (1.425,3.948) .. controls (1.433,3.928) and (1.425,3.837) .. (1.417,3.817) -- (1.402,3.794) .. controls (1.422,3.79) and (1.438,3.789) .. (1.457,3.794) .. controls (1.43,3.822) and (1.434,3.872) .. (1.445,3.907) .. controls (1.47,3.872) and (1.479,3.826) .. (1.503,3.792) .. controls (1.527,3.823) and (1.537,3.866) .. (1.562,3.899) .. controls (1.57,3.876) and (1.576,3.84) .. (1.569,3.815) .. controls (1.566,3.807) and (1.558,3.804) .. (1.556,3.797) -- (1.559,3.791) .. controls (1.581,3.79) and (1.602,3.789) .. (1.624,3.792) .. controls (1.62,3.797) and (1.61,3.807) .. (1.607,3.813) .. controls (1.599,3.83) and (1.591,3.928) .. (1.597,3.944) .. controls (1.601,3.954) and (1.613,3.965) .. (1.619,3.972) .. controls (1.607,3.974) and (1.589,3.981) .. (1.577,3.973) .. controls (1.555,3.96) and (1.531,3.876) .. (1.515,3.85) -- (1.508,3.851) .. controls (1.49,3.878) and (1.473,3.962) .. (1.449,3.975) .. controls (1.438,3.98) and (1.42,3.975) .. (1.409,3.974) -- cycle
 (1.715,3.791) .. controls (1.735,3.789) and (1.753,3.789) .. (1.773,3.791) -- (1.774,3.798) .. controls (1.758,3.828) and (1.749,3.801) .. (1.77,3.854) .. controls (1.792,3.857) and (1.806,3.857) .. (1.827,3.851) .. controls (1.837,3.825) and (1.84,3.816) .. (1.824,3.794) .. controls (1.847,3.789) and (1.87,3.789) .. (1.895,3.791) .. controls (1.852,3.851) and (1.841,3.941) .. (1.81,3.978) .. controls (1.803,3.975) and (1.798,3.976) .. (1.793,3.969) .. controls (1.787,3.961) and (1.785,3.95) .. (1.782,3.942) .. controls (1.767,3.902) and (1.756,3.855) .. (1.733,3.819) -- (1.714,3.798) -- (1.715,3.791) -- cycle (1.8,3.926) -- (1.818,3.879) -- (1.814,3.873) .. controls (1.801,3.87) and (1.791,3.873) .. (1.779,3.875) .. controls (1.782,3.895) and (1.786,3.912) .. (1.8,3.926) -- cycle
 (1.975,3.983) .. controls (1.964,3.967) and (1.961,3.959) .. (1.961,3.939) .. controls (1.982,3.952) and (1.994,3.959) .. (2.019,3.956) .. controls (2.028,3.933) and (2.022,3.97) .. (2.027,3.944) .. controls (2.031,3.92) and (2.032,3.834) .. (2.024,3.813) .. controls (2.021,3.807) and (2.01,3.796) .. (2.007,3.792) .. controls (2.031,3.788) and (2.054,3.788) .. (2.078,3.792) .. controls (2.051,3.834) and (2.057,3.904) .. (2.063,3.954) .. controls (2.105,3.964) and (2.09,3.959) .. (2.12,3.939) -- (2.126,3.94) .. controls (2.13,3.954) and (2.131,3.96) .. (2.13,3.974) .. controls (2.081,3.976) and (2.021,3.964) .. (1.975,3.983) -- cycle
 (2.224,3.975) -- (2.222,3.968) .. controls (2.226,3.959) and (2.234,3.955) .. (2.237,3.945) .. controls (2.244,3.924) and (2.243,3.833) .. (2.236,3.813) .. controls (2.233,3.806) and (2.225,3.803) .. (2.222,3.796) .. controls (2.221,3.794) and (2.226,3.793) .. (2.225,3.791) .. controls (2.247,3.789) and (2.268,3.789) .. (2.29,3.793) .. controls (2.27,3.818) and (2.268,3.84) .. (2.274,3.872) .. controls (2.302,3.878) and (2.331,3.878) .. (2.359,3.873) .. controls (2.364,3.841) and (2.365,3.819) .. (2.345,3.794) .. controls (2.366,3.789) and (2.386,3.789) .. (2.408,3.791) .. controls (2.388,3.831) and (2.382,3.932) .. (2.41,3.971) .. controls (2.391,3.976) and (2.368,3.979) .. (2.347,3.975) -- (2.344,3.969) .. controls (2.365,3.946) and (2.363,3.926) .. (2.358,3.896) .. controls (2.33,3.891) and (2.3,3.89) .. (2.273,3.898) .. controls (2.271,3.928) and (2.269,3.947) .. (2.29,3.971) .. controls (2.269,3.977) and (2.247,3.976) .. (2.224,3.975) -- cycle
 (2.512,3.972) .. controls (2.516,3.967) and (2.525,3.956) .. (2.527,3.949) .. controls (2.534,3.928) and (2.533,3.832) .. (2.527,3.811) -- (2.514,3.794) .. controls (2.549,3.783) and (2.597,3.787) .. (2.635,3.791) .. controls (2.645,3.808) and (2.645,3.812) .. (2.643,3.83) .. controls (2.617,3.808) and (2.599,3.8) .. (2.566,3.813) .. controls (2.561,3.836) and (2.561,3.854) .. (2.567,3.876) .. controls (2.589,3.877) and (2.596,3.877) .. (2.613,3.863) .. controls (2.618,3.878) and (2.619,3.886) .. (2.617,3.903) -- (2.612,3.907) .. controls (2.587,3.899) and (2.595,3.892) .. (2.566,3.897) .. controls (2.562,3.918) and (2.561,3.934) .. (2.564,3.955) .. controls (2.595,3.965) and (2.609,3.96) .. (2.634,3.939) .. controls (2.637,3.954) and (2.637,3.957) .. (2.632,3.972) .. controls (2.594,3.978) and (2.55,3.978) .. (2.512,3.972) -- cycle
 (2.571,3.989) .. controls (2.592,3.996) and (2.603,4.003) .. (2.616,4.02) .. controls (2.608,4.024) and (2.618,4.03) .. (2.606,4.029) .. controls (2.588,4.027) and (2.574,4.01) .. (2.567,3.995) .. controls (2.566,3.993) and (2.571,3.991) .. (2.571,3.989) -- cycle
 (2.74,3.974) -- (2.76,3.946) .. controls (2.768,3.928) and (2.761,3.835) .. (2.754,3.815) -- (2.739,3.793) .. controls (2.756,3.79) and (2.771,3.79) .. (2.789,3.791) .. controls (2.788,3.793) and (2.792,3.795) .. (2.791,3.797) .. controls (2.788,3.804) and (2.779,3.806) .. (2.777,3.813) .. controls (2.767,3.838) and (2.774,3.881) .. (2.783,3.903) .. controls (2.804,3.868) and (2.817,3.827) .. (2.838,3.793) .. controls (2.865,3.822) and (2.872,3.873) .. (2.9,3.9) .. controls (2.906,3.865) and (2.913,3.826) .. (2.891,3.796) .. controls (2.914,3.788) and (2.935,3.788) .. (2.959,3.794) .. controls (2.953,3.801) and (2.946,3.808) .. (2.942,3.817) .. controls (2.936,3.834) and (2.929,3.932) .. (2.936,3.948) .. controls (2.938,3.956) and (2.949,3.964) .. (2.954,3.97) .. controls (2.934,3.978) and (2.931,3.977) .. (2.907,3.972) .. controls (2.889,3.931) and (2.874,3.884) .. (2.849,3.847) .. controls (2.833,3.871) and (2.806,3.96) .. (2.79,3.972) .. controls (2.777,3.982) and (2.755,3.977) .. (2.74,3.974) -- cycle
 (3.051,3.791) .. controls (3.071,3.789) and (3.089,3.789) .. (3.109,3.791) -- (3.11,3.797) .. controls (3.096,3.827) and (3.083,3.808) .. (3.108,3.854) .. controls (3.126,3.856) and (3.141,3.856) .. (3.158,3.854) .. controls (3.183,3.804) and (3.168,3.823) .. (3.157,3.798) -- (3.157,3.791) .. controls (3.182,3.788) and (3.205,3.788) .. (3.228,3.794) .. controls (3.185,3.846) and (3.185,3.923) .. (3.148,3.977) .. controls (3.141,3.974) and (3.137,3.976) .. (3.131,3.968) .. controls (3.124,3.961) and (3.122,3.951) .. (3.118,3.942) .. controls (3.096,3.89) and (3.077,3.839) .. (3.051,3.791) -- cycle (3.136,3.926) -- (3.153,3.879) .. controls (3.14,3.875) and (3.135,3.873) .. (3.12,3.874) .. controls (3.119,3.895) and (3.121,3.91) .. (3.136,3.926) -- cycle
 (3.308,3.98) .. controls (3.3,3.962) and (3.3,3.958) .. (3.302,3.94) .. controls (3.323,3.957) and (3.334,3.961) .. (3.36,3.956) .. controls (3.368,3.927) and (3.373,3.84) .. (3.362,3.811) .. controls (3.359,3.806) and (3.35,3.8) .. (3.347,3.796) .. controls (3.373,3.786) and (3.386,3.788) .. (3.415,3.793) -- (3.399,3.815) .. controls (3.389,3.845) and (3.396,3.921) .. (3.4,3.953) .. controls (3.429,3.96) and (3.443,3.957) .. (3.462,3.936) .. controls (3.468,3.952) and (3.469,3.959) .. (3.467,3.976) .. controls (3.415,3.976) and (3.361,3.975) .. (3.308,3.98) -- cycle
 (3.561,3.974) -- (3.559,3.967) .. controls (3.564,3.958) and (3.573,3.954) .. (3.577,3.944) .. controls (3.583,3.925) and (3.583,3.839) .. (3.578,3.82) .. controls (3.575,3.81) and (3.57,3.803) .. (3.565,3.795) .. controls (3.586,3.789) and (3.606,3.79) .. (3.628,3.791) .. controls (3.623,3.799) and (3.615,3.81) .. (3.612,3.821) .. controls (3.608,3.833) and (3.609,3.939) .. (3.613,3.952) .. controls (3.615,3.96) and (3.625,3.962) .. (3.628,3.968) -- (3.627,3.974) .. controls (3.605,3.976) and (3.582,3.978) .. (3.561,3.974) -- cycle
 (3.949,3.743) .. controls (3.911,3.752) and (3.883,3.755) .. (3.856,3.788) .. controls (4.005,3.907) and (3.834,4.045) .. (3.748,3.945) .. controls (3.716,3.907) and (3.719,3.847) .. (3.755,3.812) .. controls (3.771,3.796) and (3.792,3.791) .. (3.81,3.778) .. controls (3.853,3.749) and (3.898,3.697) .. (3.949,3.743) -- cycle (3.808,3.962) .. controls (3.887,3.972) and (3.907,3.817) .. (3.833,3.802) .. controls (3.755,3.786) and (3.729,3.952) .. (3.808,3.962) -- cycle
 (4.009,3.975) -- (4.007,3.969) .. controls (4.011,3.959) and (4.02,3.956) .. (4.023,3.945) .. controls (4.036,3.906) and (4.012,3.861) .. (4.032,3.822) .. controls (4.057,3.774) and (4.132,3.774) .. (4.161,3.818) .. controls (4.192,3.866) and (4.157,3.925) .. (4.192,3.972) .. controls (4.173,3.977) and (4.158,3.976) .. (4.137,3.972) .. controls (4.152,3.952) and (4.154,3.937) .. (4.154,3.912) .. controls (4.155,3.89) and (4.159,3.86) .. (4.151,3.839) .. controls (4.132,3.795) and (4.07,3.801) .. (4.057,3.846) .. controls (4.052,3.863) and (4.055,3.886) .. (4.055,3.904) .. controls (4.056,3.932) and (4.055,3.95) .. (4.072,3.971) .. controls (4.051,3.976) and (4.031,3.977) .. (4.009,3.975) -- cycle
 (4.29,3.975) -- (4.287,3.969) .. controls (4.29,3.962) and (4.298,3.959) .. (4.301,3.952) .. controls (4.308,3.932) and (4.308,3.834) .. (4.3,3.814) -- (4.284,3.792) .. controls (4.324,3.785) and (4.368,3.787) .. (4.408,3.79) .. controls (4.417,3.805) and (4.419,3.81) .. (4.419,3.829) -- (4.413,3.83) .. controls (4.378,3.804) and (4.393,3.802) .. (4.343,3.81) .. controls (4.337,3.832) and (4.337,3.851) .. (4.341,3.873) .. controls (4.382,3.881) and (4.359,3.873) .. (4.386,3.864) .. controls (4.388,3.863) and (4.389,3.868) .. (4.391,3.867) .. controls (4.393,3.881) and (4.393,3.889) .. (4.391,3.903) -- (4.385,3.906) .. controls (4.358,3.898) and (4.374,3.89) .. (4.34,3.899) .. controls (4.336,3.92) and (4.337,3.936) .. (4.341,3.956) .. controls (4.369,3.963) and (4.383,3.962) .. (4.405,3.94) .. controls (4.408,3.95) and (4.418,3.96) .. (4.406,3.972) .. controls (4.397,3.981) and (4.307,3.976) .. (4.29,3.975) -- cycle
 (4.518,3.842) .. controls (4.518,3.84) and (4.513,3.842) .. (4.512,3.839) .. controls (4.505,3.77) and (4.61,3.77) .. (4.624,3.829) .. controls (4.641,3.904) and (4.535,3.884) .. (4.551,3.953) .. controls (4.589,3.973) and (4.583,3.956) .. (4.609,3.934) -- (4.615,3.935) .. controls (4.626,3.999) and (4.537,3.988) .. (4.519,3.947) .. controls (4.491,3.883) and (4.577,3.881) .. (4.592,3.843) .. controls (4.602,3.816) and (4.577,3.794) .. (4.552,3.805) .. controls (4.538,3.811) and (4.527,3.832) .. (4.518,3.842) -- cycle
 (4.865,3.87) .. controls (4.878,3.858) and (4.877,3.858) .. (4.895,3.858) .. controls (4.898,3.863) and (4.904,3.862) .. (4.903,3.87) .. controls (4.9,3.908) and (4.874,3.906) .. (4.865,3.87) -- cycle
 (5.14,3.97) .. controls (5.146,3.963) and (5.154,3.956) .. (5.157,3.947) .. controls (5.162,3.929) and (5.161,3.834) .. (5.155,3.816) -- (5.14,3.793) .. controls (5.179,3.784) and (5.229,3.786) .. (5.27,3.79) .. controls (5.276,3.803) and (5.283,3.815) .. (5.283,3.831) -- (5.279,3.836) .. controls (5.251,3.812) and (5.236,3.802) .. (5.197,3.811) .. controls (5.19,3.836) and (5.182,3.923) .. (5.193,3.948) .. controls (5.196,3.958) and (5.204,3.963) .. (5.211,3.97) -- (5.208,3.975) .. controls (5.19,3.978) and (5.162,3.979) .. (5.144,3.976) -- (5.14,3.97) -- cycle
 (5.464,3.975) -- (5.461,3.969) .. controls (5.463,3.962) and (5.473,3.96) .. (5.473,3.952) .. controls (5.473,3.932) and (5.451,3.909) .. (5.441,3.896) .. controls (5.417,3.921) and (5.399,3.944) .. (5.418,3.974) .. controls (5.399,3.975) and (5.374,3.978) .. (5.354,3.974) -- (5.351,3.968) .. controls (5.38,3.936) and (5.434,3.868) .. (5.416,3.82) .. controls (5.412,3.809) and (5.403,3.807) .. (5.398,3.798) -- (5.399,3.791) .. controls (5.424,3.789) and (5.447,3.788) .. (5.469,3.795) .. controls (5.416,3.848) and (5.477,3.927) .. (5.518,3.97) -- (5.515,3.975) .. controls (5.498,3.979) and (5.481,3.976) .. (5.464,3.975) -- cycle
 (5.759,3.836) .. controls (5.744,3.825) and (5.728,3.805) .. (5.706,3.802) .. controls (5.602,3.789) and (5.614,3.995) .. (5.715,3.961) .. controls (5.735,3.954) and (5.737,3.94) .. (5.751,3.926) -- (5.757,3.927) .. controls (5.759,3.937) and (5.765,3.95) .. (5.757,3.961) .. controls (5.726,4.009) and (5.593,3.972) .. (5.594,3.88) .. controls (5.596,3.79) and (5.721,3.758) .. (5.757,3.802) .. controls (5.766,3.814) and (5.76,3.826) .. (5.759,3.836) -- cycle
 (5.865,3.973) .. controls (5.87,3.965) and (5.878,3.954) .. (5.881,3.943) .. controls (5.887,3.924) and (5.884,3.829) .. (5.876,3.812) .. controls (5.872,3.804) and (5.864,3.804) .. (5.86,3.797) -- (5.861,3.791) .. controls (5.902,3.787) and (5.945,3.787) .. (5.985,3.791) .. controls (5.994,3.807) and (5.996,3.812) .. (5.996,3.83) .. controls (5.97,3.809) and (5.952,3.802) .. (5.919,3.812) .. controls (5.914,3.834) and (5.914,3.853) .. (5.918,3.875) .. controls (5.952,3.88) and (5.939,3.873) .. (5.965,3.865) .. controls (5.967,3.864) and (5.968,3.869) .. (5.97,3.868) -- (5.97,3.904) -- (5.964,3.907) .. controls (5.939,3.899) and (5.947,3.892) .. (5.918,3.897) .. controls (5.914,3.917) and (5.915,3.933) .. (5.917,3.954) .. controls (5.956,3.965) and (5.951,3.957) .. (5.982,3.94) -- (5.989,3.942) .. controls (5.988,3.957) and (5.987,3.962) .. (5.98,3.975) .. controls (5.943,3.979) and (5.902,3.978) .. (5.865,3.973) -- cycle
 (5.919,3.994) .. controls (5.921,3.993) and (5.921,3.989) .. (5.923,3.989) .. controls (5.942,3.993) and (5.959,4.004) .. (5.971,4.019) .. controls (5.973,4.021) and (5.968,4.023) .. (5.969,4.025) .. controls (5.937,4.031) and (5.934,4.022) .. (5.919,3.994) -- cycle
 (6.096,3.973) .. controls (6.1,3.967) and (6.109,3.957) .. (6.111,3.949) .. controls (6.115,3.937) and (6.116,3.83) .. (6.113,3.818) .. controls (6.11,3.809) and (6.102,3.801) .. (6.097,3.795) .. controls (6.132,3.785) and (6.18,3.787) .. (6.218,3.791) .. controls (6.228,3.807) and (6.229,3.812) .. (6.228,3.83) .. controls (6.201,3.811) and (6.185,3.802) .. (6.15,3.811) .. controls (6.145,3.834) and (6.144,3.852) .. (6.149,3.875) .. controls (6.192,3.88) and (6.17,3.872) .. (6.194,3.863) .. controls (6.196,3.863) and (6.198,3.868) .. (6.2,3.867) -- (6.2,3.903) -- (6.194,3.905) .. controls (6.168,3.897) and (6.179,3.889) .. (6.148,3.898) .. controls (6.145,3.919) and (6.145,3.935) .. (6.149,3.955) .. controls (6.179,3.964) and (6.195,3.957) .. (6.219,3.939) .. controls (6.22,3.954) and (6.219,3.959) .. (6.215,3.974) .. controls (6.179,3.979) and (6.132,3.981) .. (6.096,3.973) -- cycle
 (6.496,3.889) .. controls (6.421,3.829) and (6.472,3.765) .. (6.534,3.79) .. controls (6.545,3.794) and (6.555,3.804) .. (6.564,3.81) .. controls (6.594,3.786) and (6.615,3.774) .. (6.645,3.803) .. controls (6.643,3.804) and (6.645,3.809) .. (6.643,3.809) .. controls (6.611,3.818) and (6.613,3.807) .. (6.59,3.838) .. controls (6.61,3.877) and (6.62,3.873) .. (6.649,3.898) -- (6.65,3.904) .. controls (6.633,3.907) and (6.618,3.907) .. (6.6,3.906) -- (6.596,3.9) .. controls (6.594,3.874) and (6.614,3.887) .. (6.578,3.853) -- (6.544,3.89) .. controls (6.616,3.974) and (6.494,3.992) .. (6.486,3.931) .. controls (6.485,3.917) and (6.492,3.901) .. (6.496,3.889) -- cycle (6.54,3.948) .. controls (6.545,3.921) and (6.546,3.924) .. (6.527,3.907) .. controls (6.516,3.922) and (6.505,3.938) .. (6.526,3.951) .. controls (6.533,3.956) and (6.534,3.948) .. (6.54,3.948) -- cycle (6.511,3.876) .. controls (6.528,3.861) and (6.541,3.847) .. (6.552,3.827) .. controls (6.506,3.787) and (6.463,3.841) .. (6.511,3.876) -- cycle
 (7.044,3.837) .. controls (7.031,3.826) and (7.017,3.808) .. (6.999,3.803) .. controls (6.893,3.775) and (6.893,3.998) .. (7.001,3.96) .. controls (7.019,3.954) and (7.031,3.935) .. (7.043,3.924) .. controls (7.046,3.935) and (7.052,3.947) .. (7.045,3.959) .. controls (7.018,4.01) and (6.88,3.976) .. (6.88,3.881) .. controls (6.881,3.782) and (7.042,3.747) .. (7.049,3.831) -- (7.044,3.837) -- cycle
 (7.219,3.977) .. controls (7.096,3.948) and (7.137,3.757) .. (7.264,3.788) .. controls (7.379,3.816) and (7.337,4.005) .. (7.219,3.977) -- cycle (7.231,3.962) .. controls (7.309,3.968) and (7.323,3.809) .. (7.248,3.803) .. controls (7.172,3.797) and (7.158,3.957) .. (7.231,3.962) -- cycle
 (7.432,3.975) .. controls (7.433,3.973) and (7.428,3.971) .. (7.429,3.969) .. controls (7.434,3.96) and (7.443,3.957) .. (7.446,3.946) .. controls (7.453,3.928) and (7.452,3.833) .. (7.445,3.815) .. controls (7.442,3.808) and (7.433,3.799) .. (7.428,3.793) .. controls (7.468,3.785) and (7.517,3.786) .. (7.558,3.791) .. controls (7.573,3.821) and (7.572,3.808) .. (7.563,3.836) .. controls (7.54,3.807) and (7.518,3.801) .. (7.483,3.814) .. controls (7.478,3.844) and (7.472,3.923) .. (7.482,3.952) -- (7.498,3.973) .. controls (7.477,3.977) and (7.454,3.978) .. (7.432,3.975) -- cycle
 (7.664,3.975) -- (7.661,3.968) .. controls (7.664,3.962) and (7.673,3.96) .. (7.676,3.953) .. controls (7.683,3.934) and (7.682,3.833) .. (7.676,3.814) .. controls (7.674,3.808) and (7.664,3.796) .. (7.661,3.791) .. controls (7.703,3.786) and (7.75,3.786) .. (7.792,3.79) .. controls (7.802,3.812) and (7.803,3.814) .. (7.8,3.837) .. controls (7.767,3.81) and (7.762,3.802) .. (7.717,3.812) .. controls (7.712,3.835) and (7.706,3.929) .. (7.714,3.95) .. controls (7.717,3.956) and (7.728,3.966) .. (7.733,3.971) .. controls (7.711,3.976) and (7.688,3.975) .. (7.664,3.975) -- cycle
 (7.896,3.974) -- (7.894,3.968) .. controls (7.899,3.959) and (7.908,3.956) .. (7.912,3.946) .. controls (7.918,3.929) and (7.917,3.832) .. (7.911,3.814) -- (7.897,3.791) .. controls (7.937,3.787) and (7.981,3.786) .. (8.02,3.791) .. controls (8.029,3.808) and (8.03,3.813) .. (8.028,3.831) .. controls (8,3.809) and (7.992,3.8) .. (7.953,3.81) .. controls (7.945,3.831) and (7.946,3.849) .. (7.949,3.872) .. controls (7.971,3.878) and (7.981,3.876) .. (8,3.863) .. controls (8.003,3.879) and (8.003,3.889) .. (8,3.905) .. controls (7.981,3.897) and (7.968,3.895) .. (7.947,3.901) .. controls (7.945,3.922) and (7.946,3.938) .. (7.951,3.957) .. controls (7.995,3.966) and (7.982,3.961) .. (8.014,3.939) -- (8.021,3.94) .. controls (8.022,3.955) and (8.022,3.959) .. (8.016,3.973) .. controls (7.977,3.979) and (7.935,3.978) .. (7.896,3.974) -- cycle
 (7.921,4.023) .. controls (7.922,4.021) and (7.919,4.018) .. (7.92,4.016) .. controls (7.932,4.002) and (7.951,3.991) .. (7.968,3.987) .. controls (7.971,3.987) and (7.971,3.992) .. (7.973,3.992) .. controls (7.958,4.02) and (7.954,4.032) .. (7.921,4.023) -- cycle
 (8.285,3.804) .. controls (8.288,3.828) and (8.289,3.85) .. (8.298,3.873) .. controls (8.277,3.876) and (8.256,3.876) .. (8.234,3.874) -- (8.233,3.868) .. controls (8.239,3.86) and (8.25,3.858) .. (8.254,3.849) .. controls (8.275,3.795) and (8.198,3.789) .. (8.17,3.837) .. controls (8.14,3.889) and (8.178,3.998) .. (8.249,3.957) .. controls (8.26,3.95) and (8.27,3.936) .. (8.279,3.927) .. controls (8.285,3.94) and (8.287,3.919) .. (8.287,3.938) .. controls (8.288,4.004) and (8.181,3.981) .. (8.15,3.95) .. controls (8.061,3.862) and (8.172,3.744) .. (8.285,3.804) -- cycle
 (8.396,3.971) .. controls (8.402,3.964) and (8.41,3.956) .. (8.413,3.948) .. controls (8.419,3.93) and (8.419,3.834) .. (8.414,3.816) .. controls (8.411,3.808) and (8.403,3.799) .. (8.399,3.793) .. controls (8.437,3.785) and (8.482,3.787) .. (8.521,3.791) .. controls (8.531,3.807) and (8.532,3.811) .. (8.532,3.83) -- (8.525,3.831) .. controls (8.492,3.807) and (8.496,3.795) .. (8.45,3.812) .. controls (8.447,3.835) and (8.447,3.854) .. (8.452,3.876) .. controls (8.495,3.88) and (8.472,3.875) .. (8.497,3.863) -- (8.503,3.865) .. controls (8.505,3.881) and (8.504,3.891) .. (8.501,3.906) .. controls (8.484,3.897) and (8.474,3.894) .. (8.454,3.895) .. controls (8.448,3.914) and (8.448,3.93) .. (8.449,3.951) .. controls (8.478,3.963) and (8.496,3.961) .. (8.518,3.937) .. controls (8.525,3.959) and (8.526,3.952) .. (8.515,3.975) .. controls (8.478,3.979) and (8.431,3.981) .. (8.396,3.971) -- cycle;`}];var $=String.raw,m=(d,u,p,o,c)=>({id:u,groupe:d,titre:p,code:`%! description {${o}}
${c}`}),_=[m("Circuits","circuit-rc","Charge d\u2019un condensateur","Un g\xE9n\xE9rateur, un interrupteur, une r\xE9sistance et un condensateur en s\xE9rie",$`%! vue -1.5:5.3 -0.9:3.9
\begin{circuitikz}
\draw (0,0) to[battery1,l=$E$] (0,3) to[nos,l=$K$] (2,3) to[R,l=$R$,i>^=$i$] (4.2,3) to[C,l=$C$] (4.2,0) -- (0,0);
\end{circuitikz}`),m("Circuits","circuit-pont","Un pont de diodes","Quatre diodes redressent une tension alternative aux bornes d\u2019une r\xE9sistance",$`%! vue -2.6:4.4 -2.5:2.5
\begin{circuitikz}
\draw (-2,0) to[D] (0,2) (0,-2) to[D] (-2,0) (0,-2) to[D] (2,0) (2,0) to[D] (0,2);
\draw (-2,0) to[sV,l=$u$] (2,0);
\draw (0,2) -- (3.4,2) to[R,l=$R$] (3.4,-2) -- (0,-2);
\end{circuitikz}`),m("Circuits","circuit-inverseur","Amplificateur inverseur","Un amplificateur op\xE9rationnel, sa r\xE9sistance d\u2019entr\xE9e et sa r\xE9sistance de retour",$`%! vue -5.3:3.3 -2.1:3.1
\begin{circuitikz}
\draw (0,0) node[op amp] (A) {};
\draw (A.-) to[R,l_=$R_1$] ++(-2.8,0) to[short,-o] ++(-.3,0) node[left] {$u_e$};
\draw (A.-) -- ++(0,1.6) coordinate (h) to[R,l=$R_2$] (h -| A.out) -- (A.out) to[short,*-o] ++(1.2,0) node[right] {$u_s$};
\draw (A.+) -- ++(0,-.6) node[ground] {};
\end{circuitikz}`),m("Espace","spheriques","Coordonn\xE9es sph\xE9riques","Un point M rep\xE9r\xE9 par sa distance \xE0 l\u2019origine et deux angles",$`%! vue -2.4:3.5 -1.5:3.5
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
\end{scope}`),m("D\xE9buter","commande","\xC9crire sa propre commande","Une commande de l\u2019auteur place et nomme des points",$`%! vue -0.7:5.4 -0.7:3.7
\newcommand{\marque}[3][blue]{\fill[#1] (#2) circle (2.4pt) node[above right] {#3};}
\def\triangle{(0,0) -- (5,0) -- (1.5,3) -- cycle}
\fill[blue!8] \triangle; \draw[thick] \triangle;
\foreach \p/\n in {{0,0}/A,{5,0}/B,{1.5,3}/C} { \coordinate (\n) at (\p); }
\marque{A}{$A$} \marque{B}{$B$} \marque{C}{$C$}
\marque[orange]{{(0+5+1.5)/3},1}{$G$}`)];var e=String.raw,ce=[{id:"angle-inscrit",groupe:"G\xE9om\xE9trie",titre:"Angle inscrit et angle au centre",code:e`%! description {Un point M se déplace sur un cercle. L'angle inscrit vaut la moitié de l'angle au centre.}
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
\node at ($(O)!1.13!(B)$) {$B$};`},{id:"inversion",groupe:"G\xE9om\xE9trie",titre:"Intersection d\u2019une droite et d\u2019un cercle",code:e`%! point P = (-3,1) dans -4:4 -3:3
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
\node[below] at (P) {$P$};`},{id:"racines",groupe:"G\xE9om\xE9trie",titre:"Racines n-i\xE8mes de l\u2019unit\xE9",code:e`%! curseur n = 5 [2:12:1] {$n$}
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
\node at ({360*\k/\n}:2.72) {$z_{\k}$};`},{id:"cycloide",groupe:"G\xE9om\xE9trie",titre:"Cyclo\xEFde : une roue qui avance",code:e`%! vue -1.2:13.8 -1.3:3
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
\fill (\t,1) circle (1.4pt);`},{id:"translation",groupe:"Nombres complexes",titre:"Translation : z\u2032 = z + b",code:e`%! vue -5:6 -3.5:4.5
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
\node[above,blue] at (C') {$C'$};`},{id:"rotation",groupe:"Nombres complexes",titre:"Rotation de centre \u03A9",code:e`%! vue -6:6 -5:5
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
\node[above left,blue] at (C') {$C'$};`},{id:"homothetie",groupe:"Nombres complexes",titre:"Homoth\xE9tie de centre \u03A9",code:e`%! vue -6:6 -5:5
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
\node[above left,blue] at (C') {$C'$};`},{id:"tangente",groupe:"Fonctions",titre:"Tangente et nombre d\xE9riv\xE9",code:e`%! vue -3.6:3.6 -2.6:3.6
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
\node[above left] at (M) {$M$};`},{id:"riemann",groupe:"Fonctions",titre:"Int\xE9grale et sommes de Riemann",code:e`%! curseur n = 6 [1:60:1] {$n$}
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
\end{scope}`},{id:"escalier",groupe:"Fonctions",titre:"Suite r\xE9currente en escalier",code:e`%! curseur u = 0.5 [0:5.5:0.1] {$u_0$}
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
\draw[dashed] (3,3) -- (3,0) node[below] {$3$};`},{id:"variations",groupe:"Fonctions",titre:"Tableau de variations",code:e`\tkzTabInit[lgt=2.6,espcl=2.6]{$x$/.8,$f'(x)$/.8,$f(x)$/2}{$-\infty$,$-1$,$0$,$1$,$+\infty$}
\tkzTabLine{,+,z,-,d,-,z,+,}
\tkzTabVar{-/$-\infty$,+/$-2$,-D+/$-\infty$/$+\infty$,-/$2$,+/$+\infty$}`},{id:"champ",groupe:"Fonctions",titre:"\xC9quation diff\xE9rentielle y\u2032 = ay + b",code:e`%! vue -0.4:6.4 -2.6:3.2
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
\node[above left] at (M) {$M$};`},{id:"cercle-trigo",groupe:"Fonctions",titre:"Du cercle \xE0 la sinuso\xEFde",code:e`%! vue -1.5:8.2 -1.6:1.6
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
\fill[blue] (M) circle (2.4pt) (1.6+\t,{sin(deg(\w*\t))}) circle (2.4pt);`},{id:"aire",groupe:"Fonctions",titre:"Aire entre deux courbes",code:e`%! curseur a = 0 [-1:1.5:0.1] {$a$}
%! curseur b = 2 [1.6:3:0.1] {$b$}
\begin{axis}[axis lines=middle,xmin=-1.6,xmax=3.6,ymin=-1.4,ymax=5.6,width=11cm,height=8cm,xlabel=$x$,ylabel=$y$,grid=major,xtick distance=1,ytick distance=1,legend pos=south east]
  \addplot[blue,thick,domain=-1.4:3.2,samples=80,name path=F]{4-(x-1)^2/1};
  \addplot[thick,domain=-1.4:3.4,samples=2,name path=G]{x/2};
  \addplot[blue!18] fill between[of=F and G,soft clip={domain=\a:\b}];
  \legend{$f$,$g$}
  \draw[dashed,gray] (\a,0) -- (\a,{4-(\a-1)^2});
  \draw[dashed,gray] (\b,0) -- (\b,{4-(\b-1)^2});
\end{axis}`},{id:"continuite-uniforme",groupe:"Fonctions",titre:"Continuit\xE9 uniforme : la fen\xEAtre \u03B5\u2013\u03B4",code:e`%! vue -0.9:6.8 -3.9:5.1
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
\end{scope}`},{id:"arbre",groupe:"Probabilit\xE9s",titre:"Arbre pond\xE9r\xE9",code:e`%! curseur p = 0.3 [0:1:0.05] {$P(A)$}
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
    edge from parent node[prob] {$\p$}};`},{id:"binomiale",groupe:"Probabilit\xE9s",titre:"Loi binomiale",code:e`%! curseur n = 12 [1:20:1] {$n$}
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
\end{scope}`},{id:"monte-carlo",groupe:"Probabilit\xE9s",titre:"Estimer \u03C0 au hasard",code:e`%! vue -0.1:1.1 -0.1:1.1
%! etat n=0, s=0, x=2, y=2
%! chaque 0.01 : x=rnd, y=rnd, n=\n+1, s=\s+((\x)^2+(\y)^2<1)
%! calcule e = \n<1 ? 0 : 4*(\s+((\x)^2+(\y)^2<1))/\n
%! affiche {$n=\n$ points \quad $\pi\approx\pgfmathprintnumber[precision=4]{\e}$} si \n>0
%! trace (\x,\y) [blue] points si \n>0 && (\x)^2+(\y)^2<1
%! trace (\x,\y) [gray] points si \n>0 && (\x)^2+(\y)^2>=1
%! fin \n>=4000
\draw[thick] (0,0) rectangle (1,1);
\draw[thick] (1,0) arc (0:90:1);
\foreach \v in {0,1} {\node[below] at (\v,0) {$\v$}; \node[left] at (0,\v) {$\v$};}`},{id:"pendule",groupe:"Physique",titre:"Pendule et portrait de phase",code:e`%! vue -2.8:7.4 -2.9:2.5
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
\fill[blue] ({4.8+\a*.75},{-.2+\w*.42}) circle (2.4pt);`},{id:"ressort",groupe:"Physique",titre:"Oscillateur amorti",code:e`%! vue -1.6:9.4 -2.9:2.6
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
\fill[blue] ({1.8+\t*.7},\x) circle (2.4pt);`},{id:"projectile",groupe:"Physique",titre:"Tir et rebonds",code:e`%! vue -0.6:12 -1.3:6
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
\draw[->,blue] (\x,{\y+.12}) -- ++({\p*.1},{\q*.1});`},{id:"kepler",groupe:"Physique",titre:"Orbite et loi des aires",code:e`%! vue -5.2:3.4 -2.9:2.9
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
\shade[ball color=blue] (\x,\y) circle (.12);`},{id:"cube",groupe:"Espace",titre:"Section d\u2019un cube par un plan",code:e`%! rotation az el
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
\node[left] at (P) {$P$}; \node[below right] at (Q) {$Q$}; \node[right] at (R) {$R$};`},{id:"surface",groupe:"Espace",titre:"Surface z = f(x ; y)",code:e`%! rotation az el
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
\end{scope}`},...M,...v,...q,...z,...R,..._,...D,{id:"sphere",groupe:"Espace",titre:"Sph\xE8re coup\xE9e par un plan",code:e`%! curseur d = 0.9 [-1.95:1.95:0.05] {$d$}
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
\fill (0,0) circle (1.6pt) node[below left] {$O$} (0,{\d*.94}) circle (1.6pt) node[above left] {$H$};`},{id:"neuf-points",groupe:"G\xE9om\xE9trie",titre:"Cercle des neuf points",code:e`%! vue -1:6.5 -1.2:4.9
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
\tkzLabelPoints[below](A,B) \tkzLabelPoints[above](C)`},{id:"inversion-cercle",groupe:"G\xE9om\xE9trie",titre:"Inversion : une droite devient un cercle",code:e`%! vue -3:4.2 -2.9:2.9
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
\tkzDrawPoints(O) \tkzLabelPoints[below left](O)`},{id:"section-pave",groupe:"Espace",titre:"Section, ar\xEAtes cach\xE9es en pointill\xE9s",code:e`%! rotation az el
%! curseur az = 32 [-180:180:1] {tour}
%! curseur el = 20 [-60:80:1] {hauteur}
%! curseur h = 0.4 [-2:2:0.1] {$h$}
%! vue -3.4:3.4 -2.8:3
\begin{scope}[3d view={\az}{\el}]
\solide[dims={3.4,2.6,2.6},coupe={(.5,-.4,1):\h},style coupe=blue,fill=gray!10,sommets={A,B,C,D,E,F,G,H},etiquettes]{pave}
\end{scope}`},{id:"platon",groupe:"Espace",titre:"Les solides de Platon et leurs patrons",code:e`%! rotation az el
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
\end{scope}`},{id:"coniques",groupe:"Espace",titre:"Un plan coupe un cylindre",code:e`%! curseur p = 0.4 [0:0.9:0.05] {pente}
%! curseur az = 25 [-180:180:1] {tour}
%! vue -2.6:2.6 -.8:4.6
\begin{scope}[3d view={\az}{20}]
\solide[rayon=1.6,hauteur=3.8,coupe={(\p,0,1):1.9},style coupe=blue,fill=gray!12]{cylindre}
\end{scope}`},{id:"surface-pleine",groupe:"Espace",titre:"Surface pleine : une selle",code:e`%! rotation az el
%! curseur az = 35 [-180:180:1] {tour}
%! curseur el = 28 [-80:85:1] {hauteur}
%! vue -3.6:3.6 -2.8:3
\begin{scope}[3d view={\az}{\el}]
\solide[z={(\x*\x-\y*\y)/3},domaine x={-2:2},domaine y={-2:2},maille={16},fill=blue!25,draw=blue!50,line width=.3pt]{surface}
\end{scope}`},{id:"schemas",groupe:"Sch\xE9mas",titre:"Droite, intervalle, accolade, cote",code:e`\droitegraduee[nom=$x$]{-4:4}
\intervalle[blue]{]-2;3]}
\begin{scope}[yshift=-2.4cm]
\draw[thick] (-3,0) -- (3,0); \accolade[blue]{(-3,0)}{(3,0)}{$n$ termes} \cote{(-3,0)}{(3,0)}{$6$ cm}
\end{scope}`},{id:"ensembles",groupe:"Sch\xE9mas",titre:"Diagrammes d\u2019ensembles",code:e`%! choix q = 1 {intersection, union, A sans B, hors de A et B}
\ifnum\q=1 \venn[region=inter,univers]{$A$}{$B$} \fi
\ifnum\q=2 \venn[region=union,univers]{$A$}{$B$} \fi
\ifnum\q=3 \venn[region=diff,univers]{$A$}{$B$} \fi
\ifnum\q=4 \venn[region=hors,univers]{$A$}{$B$} \fi`},{id:"champ-vecteurs",groupe:"Sch\xE9mas",titre:"Champ de vecteurs",code:e`%! curseur a = 1 [-1:1:0.1] {$a$}
%! vue -3.3:3.3 -3.1:3.1
\champ{\a*\x-\y,\x+\a*\y}{-2.4:2.4:.6}{-2.4:2.4:.6}`},{id:"statistiques",groupe:"Sch\xE9mas",titre:"Secteurs et bo\xEEte \xE0 moustaches",code:e`\pie[radius=1.8]{45/Maths,30/Physique,15/SVT,10/Autres}
\begin{scope}[xshift=-4cm,yshift=-3.6cm,xscale=.75]
\moustache{2,4,5,7,10}
\begin{scope}[yshift=-1cm]\droitegraduee{0:11}\end{scope}
\end{scope}`},{id:"balance",groupe:"Comprendre",titre:"Une \xE9quation sur une balance",code:e`%! curseur e = 0 [0:2:1] {étape}
%! vue -3.2:3.2 -2.5:.9
\ifnum\e=0 \balance{$2x+3$}{$11$} \fi
\ifnum\e=1 \balance{$2x$}{$8$} \fi
\ifnum\e=2 \balance{$x$}{$4$} \fi`},{id:"sauts",groupe:"Comprendre",titre:"Une suite arithm\xE9tique en sauts",code:e`%! curseur u = 4 [0:4:0.05] {sauts}
%! vue -.8:9.6 -2.2:1.9
\droitegraduee{0:9}
\sauts[nom=u,avance=\u]{1}{2}{4}`},{id:"antecedents",groupe:"Comprendre",titre:"R\xE9soudre f(x) \u2264 k sur une courbe",code:e`%! curseur k = 1.5 [-0.8:2.8:0.1] {$k$}
%! vue -2.6:3 -1.6:3.4
\repere[sans valeurs]{-2.5:2.6}{-1.4:3.2}
\draw[thick,domain=-2.03:2.03] plot (\x,{(\x)^2-1});
\antecedents[nom=$k$,solution=<,noms={$x_1$,$x_2$}]{\x*\x-1}{-2.03:2.03}{\k}`},{id:"signes",groupe:"Comprendre",titre:"Le signe d\u2019un produit",code:e`%! curseur u = 3 [0:3:0.05] {avancement}
\tableausignes[produit=$P(x)$,avance=\u]{$-2$,$1$}{$x+2$/-0+|+, $x-1$/-|-0+}`},{id:"cosinus",groupe:"Comprendre",titre:"Cosinus, sinus ou tangente",code:e`%! choix m = 1 {cos, sin, tan}
%! vue -.8:4.8 -.9:3.7
\ifnum\m=1 \trianglerectangle[noms={A,B,C},angle=$\alpha$,marque=cos]{4}{3} \fi
\ifnum\m=2 \trianglerectangle[noms={A,B,C},angle=$\alpha$,marque=sin]{4}{3} \fi
\ifnum\m=3 \trianglerectangle[noms={A,B,C},angle=$\alpha$,marque=tan]{4}{3} \fi`},{id:"libre",groupe:"D\xE9buter",titre:"Premier exemple",code:e`% Les lignes %! rendent la figure interactive. LaTeX les ignore.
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
\node[left] at (A) {$A$}; \node[right] at (B) {$B$}; \node[above] at (C) {$C$};`},{id:"bibliotheque",groupe:"D\xE9buter",titre:"Formes, fl\xE8ches et d\xE9corations",code:e`\begin{scope}[every node/.style={draw,minimum size=9mm,thick}]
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
\draw[dash pattern=on 6pt off 2pt on 1pt off 2pt,line width=1.2pt] (4.6,-4.45) -- (7.2,-4.45);`},{id:"camera",groupe:"Comprendre",titre:"Cam\xE9ra mobile sur une parabole",code:e`%! vue -4:4 -1:4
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
\fill (\a,{\a*\a/3}) circle (1.2pt) node[above right=4pt] {$M$};`}];export{ce as EXEMPLES};
