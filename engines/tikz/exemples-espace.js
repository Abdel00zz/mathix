/* Quatre constructions fixes, utilisables séparément dans une fiche.
   Le plan est représenté par un rectangle contenant la section en vraie grandeur. */
const r = String.raw;
function sphere(id, titre, description, d, elevation, triangle, annotation) {
  const options = d === 0 ? 'paralleles=0' :
    'style reseau={draw=gray!62,line width=.48pt},cachees={draw=gray!58,dash pattern=on 2.7pt off 2.4pt,line width=.45pt}';
  const sommet = d > 2 ? 3.32 : d === 2 ? 3.14 : d ? 2.74 : 2.26;
  const fond = d === 1.2 ? 2.68 : 2.22;
  const code = r`%! description {${description}}
%! vue -3.93:3.93 -2.22:${sommet}
\begin{scope}[3d view={25}{${elevation}}]
\shadedraw[top color=cyan!6,bottom color=cyan!14,draw=teal!57,line width=.6pt]
 (-3,-2.22,${d}) -- (3,-2.22,${d}) -- (3,${fond},${d}) -- (-3,${fond},${d}) -- cycle;
\solide[rayon=2,sommets=O,draw=black,fill=blue!6,fill opacity=.55,line width=1.05pt,
 ${options},
 coupe={(0,0,1):${d}},nom pied=H,point coupe=M,angle coupe=-10,
 style coupe={draw=orange,fill=orange!20,fill opacity=.38,line width=1.3pt}]{sphere}
\end{scope}
\node[teal] at (3.15,${+(d * Math.cos(elevation*Math.PI/180) + (fond > 2.22 ? .85 : .48)).toFixed(4)}) {$(P)$};
\node at (-1.97,-1.46) {$(S)$};
${triangle}
${annotation}`;
  return { id: 'sphere-' + id, titre, groupe: 'Espace', code };
}

const distance = r`\draw[blue,line width=1pt] (O) -- (H) node[midway,left=2pt] {$d$};`;
const centre = r`\fill (O) circle (1.9pt) node[below left=2pt] {$\Omega$};`;
const pied = r`\fill (H) circle (1.9pt) node[above left=2pt] {$H$};`;
const rayon = r`\draw[black,semithick] (O) -- (-37:2) node[midway,below left=1pt] {$R$};`;
const extremite = r`\fill (M) circle (1.9pt) node[right=2pt] {$M$};`;

export const SECTIONS = [
  sphere('exterieur', 'Plan extérieur', 'Le plan P est à une distance de 2,65 du centre de la sphère de rayon 2. Aucun point commun.', 2.65, 10,
    [distance, rayon].join('\n'), [centre, pied].join('\n')),
  sphere('tangence', 'Plan tangent', 'Le rayon perpendiculaire au plan aboutit en H, unique point commun du plan et de la sphère.', 2, 15,
    [distance, rayon].join('\n'), [centre, r`\fill[orange] (H) circle (2.2pt) node[above=4pt] {$H$};`].join('\n')),
  sphere('secant', 'Plan sécant', 'Le plan coupe la sphère suivant un cercle de centre H. Le triangle ΩHM est rectangle en H.', 1.2, 21,
    r`${distance}
\draw[black,semithick,dash pattern=on 4pt off 3pt] (O) -- (M) node[midway,below right=2pt] {$R$};
\draw[orange,line width=1pt] (H) -- (M) node[midway,above=1pt] {$r$};
\coordinate (A) at ($(H)!.18!(O)$);
\coordinate (B) at ($(H)!.135!(M)$);
\draw[black,thin] (A) -- ($(A)+(B)-(H)$) -- (B);`,
    [centre, pied, extremite].join('\n')),
  sphere('grand-cercle', 'Plan passant par le centre', 'Le centre du cercle de section se confond avec celui de la sphère. La section est un grand cercle.', 0, 23,
    r`\draw[orange,line width=1.05pt] (O) -- (M) node[midway,above=2pt] {$R$};`,
    [r`\fill (O) circle (1.9pt) node[above left=2pt] {$H=\Omega$};`, extremite].join('\n')),
];
