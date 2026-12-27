/* Schémas pour faire comprendre une idée à la fois : balance d'une équation, modèle en bandes, sauts
   sur une droite, triangle de pente, dichotomie, projeté, relation de Chasles, tableau de signes,
   triangle rectangle, lecture graphique. Noir : ce qui est donné. Bleu : ce qu'il faut voir.
   Gris : les constructions. `avance=\u` montre le schéma pas à pas ; sans lui, il est complet. */
import { compile, ErreurTikz } from './expression.js';
import { coupe, nu } from './lecture.js';
import { N, entier, etape, monte, trait } from './outils-schemas.js';

/* Un point garde sa taille quelle que soit l'échelle de la figure. */
const pt = (s, r) => N(r * s.u);
const par = s => { s = s.trim(); return s[0] === '(' ? s : `(${s})`; };
const ecris = (u, i) => (u ? `,ecris={${etape(u, i)}}` : '');
/* « {$a$,$b$} » → ['$a$', '$b$'] */
const liste = t => coupe(t, ',').map(x => nu(x.trim()));
function fonction(s, i) { const f = compile(nu(s.arg(i))), w = s.env.enfant(); return x => { w.v.x = x; return f(w); }; }
/** Les solutions de f(x) = 0 sur [a ; b], dans l'ordre : changement de signe, puis dichotomie. */
function zeros(f, a, b) {
  const R = [], n = 240, neuf = x => { if (!R.some(z => Math.abs(z - x) < (b - a) / 400)) R.push(x); }; let x0 = a, y0 = f(a);
  for (let i = 1; i <= n; i++) {
    const x1 = a + ((b - a) * i) / n, y1 = f(x1);
    if (Math.abs(y0) < 1e-12) neuf(x0); else if (y0 * y1 < 0) { let [p, q, u] = [x0, x1, y0]; for (let j = 0; j < 50; j++) { const m = (p + q) / 2, v = f(m); if (u * v <= 0) q = m; else { p = m; u = v; } } if (Math.abs(f(p)) < 1e-3 * (1 + Math.abs(y0) + Math.abs(y1))) neuf(p); }
    x0 = x1; y0 = y1;
  }
  if (Math.abs(y0) < 1e-12) neuf(x0); return R;
}

export const PEDAGOGIE = {
  /* \balance[penche=\t]{$2x+3$}{$11$} : une égalité tient en équilibre ; penche > 0 : la droite est plus lourde */
  balance: { o: ['penche', 'largeur'], f(s) {
    const L = s.opt('largeur', 4) / 2, p = `(${s.O.penche && s.O.penche !== true ? s.O.penche : 0})`, R = [], w = Math.max(0.55, ...[0, 1].map(i => s.largeur(s.arg(i)) / 2 + 8 * s.u)), h = 1.35; if (!(L > 0)) throw new ErreurTikz('\\balance : largeur positive');
    R.push(`\\draw[gray,thick] (0,0) -- (0,-2.1); \\fill[gray] (-.55,-2.1) rectangle (.55,-2.2);`);
    for (const [k, i] of [[-1, 0], [1, 1]]) {
      const x = `${k * L}*cos(${p})`, y = `${-k * L}*sin(${p})`;
      R.push(`\\draw[gray] ({${x}},{${y}}) -- ({${x}-${N(w)}},{${y}-${h}}) ({${x}},{${y}}) -- ({${x}+${N(w)}},{${y}-${h}});`, `\\draw[thick${s.plus}] ({${x}-${N(w + 0.1)}},{${y}-${h}}) -- ({${x}+${N(w + 0.1)}},{${y}-${h}});`, `\\node[above=1pt,fill=blue!12,rounded corners=2pt,inner sep=4pt] at ({${x}},{${y}-${h}}) {${s.arg(i)}};`);
    }
    R.push(`\\draw[very thick${s.plus}] ({-${N(L)}*cos(${p})},{${N(L)}*sin(${p})}) -- ({${N(L)}*cos(${p})},{-${N(L)}*sin(${p})});`, `\\fill (0,0) circle (${pt(s, 2.2)});`); return R.join('\n');
  } },
  /* \bande[pris=2,total={$60$ DH}]{5} : un tout partagé en parts égales ; \bande{$x$/3,$12$/2} : en parts inégales */
  bande: { o: ['largeur', 'hauteur', 'pris', 'total', 'valeur', 'avance'], f(s) {
    const W = s.opt('largeur', 6), H = s.opt('hauteur', 0.75), u = s.O.avance, t = s.arg(0).trim(), R = []; let L;
    if (/[,/]/.test(t)) L = coupe(t, ',').map(x => coupe(x, '/')).map(q => ({ t: nu(q[0]).trim(), v: q[1] === undefined ? 1 : s.num(q[1]) })); else { const n = Math.round(s.num(t)); if (!(n >= 1 && n <= 60)) throw new ErreurTikz('\\bande : de 1 à 60 parts'); L = Array.from({ length: n }, () => ({ t: '', v: 1 })); }
    const S = L.reduce((a, z) => a + z.v, 0), n = Math.round(s.opt('pris', 0)); if (!(S > 0) || L.some(z => !(z.v > 0))) throw new ErreurTikz('\\bande : des parts positives');
    let x = 0; const X = [0]; for (const z of L) X.push((x += (z.v / S) * W));
    L.forEach((z, i) => { if (i < n) R.push(`\\fill[blue!28${s.plus}${monte(u, i)}] (${N(X[i])},0) rectangle (${N(X[i + 1])},${N(H)});`); });
    if (L.length > 1) R.push(`\\draw[darkgray,line width=.35pt] ${X.slice(1, -1).map(z => `(${N(z)},0) -- (${N(z)},${N(H)})`).join(' ')};`); R.push(`\\draw[semithick] (0,0) rectangle (${N(W)},${N(H)});`);
    L.forEach((z, i) => { if (z.t) R.push(`\\node at (${N((X[i] + X[i + 1]) / 2)},${N(H / 2)}) {${z.t}};`); });
    const acc = (a, b, y, k, c, tx, v) => R.push(`\\draw[${c},decorate,decoration={brace,amplitude=5pt${k < 0 ? ',mirror' : ''}}${v}] (${N(a)},${N(y)}) -- (${N(b)},${N(y)});`, `\\node[${c},${k < 0 ? 'below' : 'above'}=6pt${v}] at (${N((a + b) / 2)},${N(y)}) {${tx}};`);
    if (s.O.total) acc(0, W, H + 3 * s.u, 1, 'gray', s.txt('total'), ''); if (s.O.valeur && n) acc(0, X[Math.min(n, L.length)], -3 * s.u, -1, 'blue', s.txt('valeur'), monte(u, n)); return R.join('\n');
  } },
  /* \sauts[nom=u]{0}{3}{4} : 4 bonds de +3 depuis 0 ; \sauts{0}{5,-2} : des bonds différents */
  sauts: { o: ['hauteur', 'nom', 'texte', 'avance'], f(s) {
    const a = s.num(s.arg(0)), P = coupe(s.arg(1), ',').map(x => s.num(x)), n = s.a[2] === undefined ? P.length : entier(s, 2, 1, 40), h = s.opt('hauteur', 0.75), u = s.O.avance, nom = s.txt('nom'), R = [], y = 3 * s.u; let x = a;
    if (P.some(p => !Number.isFinite(p))) throw new ErreurTikz('\\sauts : des bonds en nombres');
    if (nom) R.push(`\\node[below=19pt] at (${N(a)},0) {$${nom}_{0}$};`); R.push(`\\fill (${N(a)},0) circle (${pt(s, 2)});`);
    for (let i = 0; i < n; i++) {
      const p = P[i % P.length], b = x + p, t = s.O.texte ? s.txt('texte') : `$${p < 0 ? '-' : '+'}\\pgfmathprintnumber{${N(Math.abs(p))}}$`;
      R.push(`\\draw[blue,thick,->${s.plus}${trait(u, i)}] (${N(x)},${N(y)}) .. controls (${N(x + 0.2 * p)},${N(y + 1.33 * h)}) and (${N(x + 0.8 * p)},${N(y + 1.33 * h)}) .. (${N(b)},${N(y)});`, `\\node[blue,above=1pt${ecris(u, i)}] at (${N(x + p / 2)},${N(y + h)}) {\\small ${t}};`, `\\fill[blue${monte(u, i)}] (${N(b)},0) circle (${pt(s, 2)});`);
      if (nom) R.push(`\\node[below=19pt${monte(u, i)}] at (${N(b)},0) {$${nom}_{${i + 1}}$};`); x = b;
    }
    return R.join('\n');
  } },
  /* \pente[dx=1]{(0,1)}{2} : quand x avance de dx, y change de 2·dx */
  pente: { o: ['dx', 'noms', 'avance'], f(s) {
    const d = s.O.dx && s.O.dx !== true ? s.O.dx : '1', m = s.arg(1), u = s.O.avance, [a, b] = s.O.noms ? liste(s.txt('noms')) : [], v = s.num(m) * s.num(d), z = s.num(d) < 0 ? -1 : 1, n = x => `$\\pgfmathprintnumber{${x}}$`;
    return `\\coordinate (mt-p) at ${par(s.arg(0))};
\\draw[gray,thick,->${trait(u, 0)}] (mt-p) -- ++({${d}},0); \\path (mt-p) -- ++({${d}},0) node[midway,gray,${v < 0 ? 'above' : 'below'}=1pt${ecris(u, 0)}] {\\small ${a ?? n(d)}};
\\draw[blue,very thick,->${s.plus}${trait(u, 1)}] ($(mt-p)+({${d}},0)$) -- ++(0,{(${m})*(${d})}); \\path ($(mt-p)+({${d}},0)$) -- ++(0,{(${m})*(${d})}) node[midway,blue,${z < 0 ? 'left' : 'right'}=2pt${ecris(u, 1)}] {\\small ${b ?? n(`(${m})*(${d})`)}};
\\fill (mt-p) circle (${pt(s, 1.8)});`;
  } },
  /* \dichotomie[etapes=4]{\x*\x-2}{1:2} : l'intervalle qui contient la solution est coupé en deux, encore et encore */
  dichotomie: { o: ['etapes', 'bas', 'ecart', 'avance', 'largeur'], f(s) {
    const f = fonction(s, 0), B = coupe(s.arg(1), ':').map(z => s.num(z)), n = Math.round(s.opt('etapes', 4)), u = s.O.avance, e = s.opt('ecart', 0.45), y0 = s.opt('bas', -1), R = []; let [a, b] = B, fa = f(a);
    if (B.length !== 2 || !(b > a) || !(n >= 1 && n <= 8)) throw new ErreurTikz('\\dichotomie[etapes=1 à 8]{f}{a:b}'); if (!(fa * f(b) < 0)) throw new ErreurTikz('\\dichotomie : f(a) et f(b) doivent être de signes contraires');
    // À largeur constante, chaque ligne agrandit l'intervalle conservé.
    if ('largeur' in s.O) {
      const L = s.opt('largeur', 5), m = N(L/2);
      if (!(L>0 && e>0 && Number.isFinite(L+e))) throw new ErreurTikz('\\dichotomie : largeur et écart positifs');
      const nombre = x => String(+x.toPrecision(10)).replace('.', '{,}');
      for (let i=0; i<=n; i++) {
        const y = y0-i*e, milieu = a+(b-a)/2, v=f(milieu);
        if (!Number.isFinite(v)) throw new ErreurTikz('\\dichotomie : fonction non définie au milieu');
        const vue = i ? monte(u,i-1) : '', split = monte(u,i);
        const droite = (v<0)===(fa<0);
        const ligne = (x,z) => `(${x},${N(y)}) -- (${z},${N(y)})`;
        R.push(`\\draw[${i===n?'teal':'blue!28'},line width=2.3pt${vue}] ${ligne(0,N(L))};`);
        for (const [x,z] of [[0,a],[N(L),b]]) {
          R.push(`\\fill[blue${vue}] (${x},${N(y)}) circle (2.1pt); \\node[blue${vue}] at (${x},${N(y+.4*e)}) {$${nombre(z)}$};`);
        }
        if (i===n) break;
        if (v!==0) R.push(`\\draw[blue,line width=2.4pt${split}] ${droite?ligne(m,N(L)):ligne(0,m)};`);
        R.push(`\\fill[orange${split}] (${m},${N(y)}) circle (3.1pt); \\node[orange${split}] at (${m},${N(y+.4*e)}) {$${nombre(milieu)}$};`);
        if (v===0) break;
        if (droite) { a=milieu; fa=v; } else b=milieu;
      }
      return R.join('\n');
    }
    const k = 2.4 * s.u, barre = (i, c, v) => `\\draw[${c}${v}] (${N(a)},${N(y0 - i * e)}) -- (${N(b)},${N(y0 - i * e)}); \\draw[${c}${v}] (${N(a)},${N(y0 - i * e - k)}) -- (${N(a)},${N(y0 - i * e + k)}) (${N(b)},${N(y0 - i * e - k)}) -- (${N(b)},${N(y0 - i * e + k)});`;
    R.push(barre(0, 'thick', ''));
    for (let i = 0; i < n; i++) {
      const m = (a + b) / 2, v = f(m), y = y0 - i * e; R.push(`\\fill[orange${monte(u, i)}] (${N(m)},${N(y)}) circle (${pt(s, 2)});`);
      if (fa * v <= 0) b = m; else { a = m; fa = v; } R.push(barre(i + 1, i === n - 1 ? 'blue,very thick' : 'thick', monte(u, i)));
    }
    R.unshift(`\\fill[blue!14${monte(u, n - 1)}] (${N(a)},${N(y0 - n * e)}) rectangle (${N(b)},0);`); return R.join('\n');
  } },
  /* \projete[nom=H,mesure]{A}{B}{C} : H, projeté orthogonal de C sur la droite (AB) */
  projete: { o: ['nom', 'mesure', 'decalage', 'couleur', 'avance', 'sans nom', 'sans marque'], f(s) {
    const [A, B, C] = [0, 1, 2].map(i => par(s.arg(i))), H = s.txt('nom', 'H').replace(/\$/g, ''), h = /^[A-Za-z]\w*$/.test(H) ? `(${H})` : '(mt-h)';
    const u = s.O.avance, col = s.txt('couleur', 'blue'), d = s.opt('decalage', 0);
    // Le pied apparaît à l'arrivée du trait de construction. À l'étape suivante
    // la mesure est portée parallèlement à AB, sans recouvrir le vecteur.
    const arrive = u ? `,opacity={${etape(`4*(${u})`, 3)}}` : '';
    const R = [`\\coordinate ${h} at ($${A}!${C}!${B}$);`, `\\draw[gray!82,semithick,dashed${trait(u, 0)}] ${C} -- ${h};`];
    if (!('sans marque' in s.O)) R.push(`\\draw[gray${arrive}] ($${h}!5pt!${C}$) -- ($${h}!7.07pt!45:${C}$) -- ($${h}!5pt!90:${C}$);`);
    if ('mesure' in s.O && d) {
      // Un même déplacement pour les deux extrémités, même si H passe derrière A.
      const [a, b, c] = [A, B, C].map(p => s.point(p));
      const dx = b[0] - a[0], dy = b[1] - a[1], L = Math.hypot(dx, dy);
      if (L < 1e-10) throw new ErreurTikz('\\projete : deux points distincts pour la droite.');
      const longueur = Math.abs((c[0] - a[0]) * dx + (c[1] - a[1]) * dy) / L;
      const vis = N(Math.min(1, longueur / (5 * s.u)));
      const alpha = u ? `${vis}*${etape(`4*(${u})`, 4)}` : vis;
      R.push(`\\coordinate (mt-proj-a) at ($${A}!{${N(d)}cm}!90:${B}$);`,
        `\\coordinate (mt-proj-h) at ($${h}+(mt-proj-a)-${A}$);`,
        `\\draw[${col}!60,thin,opacity={${alpha}}] ${A} -- (mt-proj-a) ${h} -- (mt-proj-h);`,
        `\\draw[${col},very thick,->,line cap=butt,opacity={${alpha}}${s.plus}${trait(u, 1)}] (mt-proj-a) -- (mt-proj-h);`);
    } else if ('mesure' in s.O) R.push(`\\draw[${col},line width=2pt,line cap=butt${s.plus}${trait(u, 1)}] ${A} -- ${h};`);
    R.push(`\\fill[${col}${arrive}] ${h} circle (${pt(s, 2)});`);
    if (!('sans nom' in s.O)) {
      const nom = d && 'mesure' in s.O ? `(mt-proj-h)!-11pt!${h}` : `${h}!-11pt!${C}`;
      R.push(`\\path ($${nom}$) node[${col}${arrive}] {$${H}$};`);
    }
    return R.join('\n');
  } },
  /* \chasles[noms={A,B,C}]{(0,0),(2,1),(3,0)} : bout à bout, les vecteurs font le vecteur du départ à l'arrivée */
  chasles: { o: ['noms', 'avance', 'sans somme'], f(s) {
    const P = coupe(s.arg(0), ',').map(x => x.trim()).filter(Boolean).map(par), n = P.length, u = s.O.avance, M = s.O.noms ? liste(s.txt('noms')) : [], R = []; if (n < 3 || n > 12) throw new ErreurTikz('\\chasles : de 3 à 12 points');
    const somme = !('sans somme' in s.O); for (let i = 1; i < n; i++) R.push(`\\draw[thick,->${trait(u, i - 1)}] ${P[i - 1]} -- ${P[i]};`); if (somme) R.push(`\\draw[blue,very thick,->${s.plus}${trait(u, n - 1)}] ${P[0]} -- ${P[n - 1]};`);
    P.forEach((p, i) => { const v = i ? monte(u, i - 1) : ''; R.push(`\\fill[black${v}] ${p} circle (${pt(s, 1.6)});`); if (M[i]) { const q = P[i ? i - 1 : 1], r = P[i < n - 1 ? i + 1 : (somme ? 0 : i - 1)]; R.push(`\\coordinate (mt-c) at ($${q}!.5!${r}$); \\path ($${p}!-11pt!(mt-c)$) node[black${v}] {$${M[i].replace(/\$/g, '')}$};`); } }); return R.join('\n');
  } },
  /* \tableausignes[produit=$P(x)$]{$-2$,$1$}{$x+2$/-0+|+, $x-1$/-|-0+} ; d : valeur interdite (double barre) */
  tableausignes: { cases: true, o: ['produit', 'variable', 'avance', 'largeur', 'colonne', 'hauteur', 'bornes'], f(s) {
    const X = s.arg(0).trim() ? liste(s.arg(0)) : [], n = X.length, L = coupe(s.arg(1), ',').filter(x => x.trim()).map(x => coupe(x, '/')).map(q => ({ t: nu(q[0].trim()), s: (q[1] || '').replace(/\s/g, '') })), u = s.O.avance, h = s.opt('hauteur', 0.75), c = s.opt('colonne', 1.2), m = 0.42, R = [];
    if (n > 8 || !L.length || L.length > 8) throw new ErreurTikz('\\tableausignes : de 1 à 8 lignes, 8 valeurs au plus');
    for (const l of L) if (!new RegExp(`^[+-](?:[0|d][+-]){${n}}$`).test(l.s)) throw new ErreurTikz(`\\tableausignes : « ${l.s} » : un signe par intervalle, et entre deux signes 0, | ou d`);
    if (s.O.produit) { let r = ''; for (let i = 0; i <= 2 * n; i++) { const z = L.map(l => l.s[i]); r += i % 2 ? (z.includes('d') ? 'd' : z.includes('0') ? '0' : '|') : z.filter(q => q === '-').length % 2 ? '-' : '+'; } L.push({ t: s.txt('produit'), s: r, fin: 1 }); }
    const nom = s.txt('variable', '$x$'), W0 = s.opt('largeur', Math.max(1.1, ...[nom, ...L.map(l => l.t)].map(t => s.largeur(t) + 14 * s.u))), W = W0 + (n + 1) * c + 2 * m, H = (L.length + 1) * h, x = i => W0 + m + (i * c) / 2 + c / 2, B = s.O.bornes ? liste(s.txt('bornes')) : ['$-\\infty$', '$+\\infty$'], y = j => N(-(j + 0.5) * h);
    L.forEach((l, j) => { if (l.fin) R.push(`\\fill[blue!7] (0,${N(-(j + 1) * h)}) rectangle (${N(W)},${N(-(j + 2) * h)});`); });
    R.push(`\\draw[gray] (0,0) rectangle (${N(W)},${N(-H)}) (${N(W0)},0) -- (${N(W0)},${N(-H)}) ${L.map((_, j) => `(0,${N(-(j + 1) * h)}) -- (${N(W)},${N(-(j + 1) * h)})`).join(' ')};`, `\\node at (${N(W0 / 2)},${y(0)}) {${nom}};`, `\\node at (${N(W0 + m)},${y(0)}) {\\small ${B[0] || ''}};`, `\\node at (${N(W - m)},${y(0)}) {\\small ${B[1] || ''}};`);
    X.forEach((t, i) => R.push(`\\node at (${N(x(2 * i + 1))},${y(0)}) {${t}};`));
    L.forEach((l, j) => {
      const v = ecris(u, j), g = l.fin ? 'blue' : 'black'; R.push(`\\node[${g}] at (${N(W0 / 2)},${y(j + 1)}) {${l.t}};`);
      [...l.s].forEach((q, i) => {
        const a = N(x(i)), t = -(j + 1) * h, b = N(t), z = N(t - h);
        if (i % 2 === 0) R.push(`\\node[${g}${v}] at (${a},${y(j + 1)}) {$${q}$};`);
        else if (q === 'd') R.push(`\\draw[${g}${monte(u, j)}] (${N(x(i) - 0.03)},${b}) -- (${N(x(i) - 0.03)},${z}) (${N(x(i) + 0.03)},${b}) -- (${N(x(i) + 0.03)},${z});`);
        else { R.push(`\\draw[gray!55${monte(u, j)}] (${a},${b}) -- (${a},${z});`); if (q === '0') R.push(`\\node[${g},fill=${l.fin ? 'blue!7' : 'white'},inner sep=1pt${v}] at (${a},${y(j + 1)}) {$0$};`); }
      });
    });
    return R.join('\n');
  } },
  /* \trianglerectangle[noms={A,B,C},angle=$\alpha$,marque=cos]{4}{3} : angle droit en A, angle en B */
  trianglerectangle: { o: ['noms', 'angle', 'marque', 'cotes', 'mots', 'avance'], f(s) {
    const a = s.num(s.arg(0)), b = s.num(s.arg(1)), M = s.O.noms ? liste(s.txt('noms')) : [], q = s.txt('marque').trim(), u = s.O.avance, R = [], e = Math.min(0.28, 0.16 * Math.min(a, b)), t = (Math.atan2(b, a) * 180) / Math.PI; if (!(a > 0 && b > 0)) throw new ErreurTikz('\\trianglerectangle : deux côtés positifs');
    const C = { adj: [`(${N(a)},0) -- (0,0)`, 'below'], opp: [`(0,0) -- (0,${N(b)})`, 'left'], hyp: [`(${N(a)},0) -- (0,${N(b)})`, 'above right'] }, Q = { cos: ['adj', 'hyp'], sin: ['opp', 'hyp'], tan: ['opp', 'adj'] }[q] || []; if (q && !Q.length) throw new ErreurTikz('\\trianglerectangle : marque=cos, sin ou tan');
    R.push(`\\draw[thick${s.plus}] (0,0) -- (${N(a)},0) -- (0,${N(b)}) -- cycle;`, `\\draw[gray] (${N(e)},0) -- (${N(e)},${N(e)}) -- (0,${N(e)});`);
    if (s.O.angle) R.push(`\\draw[gray] (${N(a - 0.62)},0) arc (180:${N(180 - t)}:.62);`, `\\node at ($(${N(a)},0)+(${N(180 - t / 2)}:.95)$) {${s.txt('angle')}};`);
    Q.forEach((c, i) => R.push(`\\draw[${i ? 'orange' : 'blue'},line width=2pt${trait(u, i)}] ${C[c][0]};`));
    const T = 'mots' in s.O ? { adj: 'côté adjacent', opp: 'côté opposé', hyp: 'hypoténuse' } : s.O.cotes ? Object.fromEntries(['adj', 'opp', 'hyp'].map((c, i) => [c, liste(s.txt('cotes'))[i] || ''])) : {};
    for (const c in T) if (T[c]) { const i = Q.indexOf(c); R.push(`\\path ${C[c][0]} node[midway,${i < 0 ? 'black' : i ? 'orange' : 'blue'},${c === 'opp' && 'mots' in s.O ? 'rotate=90,above' : C[c][1]}=2pt${i < 0 ? '' : ecris(u, i)}] {${T[c]}};`); }
    [['below left', '(0,0)'], ['below right', `(${N(a)},0)`], ['above', `(0,${N(b)})`]].forEach(([o, p], i) => { if (M[i]) R.push(`\\node[${o}=1pt] at ${p} {$${M[i].replace(/\$/g, '')}$};`); }); return R.join('\n');
  } },
  /* \lecture[noms={$x$,$f(x)$}]{\x*\x/2}{\a} : de l'abscisse à la courbe, puis à l'ordonnée */
  lecture: { o: ['noms', 'avance'], f(s) {
    const [a, b] = s.O.noms ? liste(s.txt('noms')) : [], u = s.O.avance, k = s.num(s.arg(1)), y = fonction(s, 0)(k); if (!Number.isFinite(y)) throw new ErreurTikz('\\lecture : la fonction n’existe pas ici');
    return `\\begin{scope}\\pgfmathsetmacro{\\x}{${s.arg(1)}}\\pgfmathsetmacro{\\mty}{${nu(s.arg(0))}}
\\draw[blue,densely dashed${trait(u, 0)}] (\\x,0) -- (\\x,\\mty); \\draw[blue,densely dashed${trait(u, 1)}] (\\x,\\mty) -- (0,\\mty);
\\fill (\\x,0) circle (${pt(s, 1.7)}); \\fill[blue${s.plus}${monte(u, 0)}] (\\x,\\mty) circle (${pt(s, 2.2)}); \\fill[blue${monte(u, 1)}] (0,\\mty) circle (${pt(s, 1.7)});
${a ? `\\node[${y < 0 ? 'above' : 'below'}=2pt] at (\\x,0) {${a}};` : ''}${b ? ` \\node[blue,${k < 0 ? 'right' : 'left'}=2pt${ecris(u, 1)}] at (0,\\mty) {${b}};` : ''}\\end{scope}`;
  } },
  /* \antecedents[nom=$k$,solution=<]{\x*\x-1}{-2:2}{1} : résoudre f(x) = k, ou f(x) < k, sur la courbe */
  antecedents: { o: ['nom', 'noms', 'solution', 'avance'], f(s) {
    const f = fonction(s, 0), [a, b] = coupe(s.arg(1), ':').map(z => s.num(z)), k = s.num(s.arg(2)), u = s.O.avance, q = s.txt('solution').trim(), M = s.O.noms ? liste(s.txt('noms')) : [], R = []; if (!(b > a) || !Number.isFinite(k)) throw new ErreurTikz('\\antecedents{f}{a:b}{k}'); if (q && !/^[<>]$/.test(q)) throw new ErreurTikz('\\antecedents : solution=< ou solution=>');
    const Z = zeros(x => f(x) - k, a, b); if (Z.length > 20) throw new ErreurTikz('\\antecedents : trop de solutions');
    R.push(`\\draw[blue,thick${s.plus}${trait(u, 0)}] (${N(a)},${N(k)}) -- (${N(b)},${N(k)});`); if (s.O.nom) R.push(`\\node[blue,right=1pt] at (${N(b)},${N(k)}) {${s.txt('nom')}};`);
    if (q) { const T = [a, ...Z.filter(z => z > a + 1e-9 && z < b - 1e-9), b]; for (let i = 1; i < T.length; i++) { const v = f((T[i - 1] + T[i]) / 2); if (Number.isFinite(v) && (q === '<' ? v < k : v > k)) R.push(`\\draw[orange,line width=2.4pt${trait(u, 2)}] (${N(T[i - 1])},0) -- (${N(T[i])},0);`); } }
    Z.forEach((z, i) => { R.push(`\\fill[blue${monte(u, 0)}] (${N(z)},${N(k)}) circle (${pt(s, 2.2)});`); if (Math.abs(k) > 1e-9) R.push(`\\draw[gray,densely dashed${trait(u, 1)}] (${N(z)},${N(k)}) -- (${N(z)},0);`); R.push(`\\fill[black${monte(u, 1)}] (${N(z)},0) circle (${pt(s, 1.7)});`); if (M[i]) R.push(`\\node[${k < 0 ? 'above' : 'below'}=2pt${ecris(u, 1)}] at (${N(z)},0) {${M[i]}};`); }); return R.join('\n');
  } },
};
