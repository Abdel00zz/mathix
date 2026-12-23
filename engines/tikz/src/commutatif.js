/* Diagrammes de flèches : tikz-cd (et ce que quiver.app en écrit) et xy-pic (\xymatrix).
   Les deux deviennent la même liste de cases et de flèches, puis du TikZ ordinaire. */
import { ErreurTikz } from './expression.js';
import { options, coupe, nu, groupe, cellules } from './lecture.js';

const N = x => String(+x.toFixed(4)), par = (o, k, d) => { const x = o.find(e => e[0] === k); return x ? x[1] : d; };
const LIGNE = { tiny: 0.6, small: 1.2, scriptsize: 1.7, normal: 2.3, large: 3.2, huge: 4.2 }, COLONNE = { tiny: 0.6, small: 1.2, scriptsize: 1.8, normal: 2.4, large: 3.6, huge: 4.8 };
const SENS = { r: [0, 1], l: [0, -1], d: [1, 0], u: [-1, 0] };
let rang = 0;

/** « \arrow[r,"f"] », « \rar{f} » et l'ancienne forme « \arrow{r}{f} », retirées de la case. */
function fleches(cel) {
  const F = []; let t = '', i = 0, m; const re = /\\(arrow|ar|[rlud]{1,2}ar)(?![A-Za-z])/g;
  while ((m = re.exec(cel))) {
    let k = re.lastIndex, o = m[1] === 'arrow' || m[1] === 'ar' ? '' : m[1].slice(0, -2), dir = !!o; const saute = () => { while (/\s/.test(cel[k] || '')) k++; };
    t += cel.slice(i, m.index); saute();
    if (cel[k] === '[') { const f = groupe(cel, k); o += (o ? ',' : '') + cel.slice(k + 1, f); k = f + 1; }
    for (; saute(), cel[k] === '{';) { const f = groupe(cel, k), x = cel.slice(k + 1, f); o += (o ? ',' : '') + (dir ? `"${x}"${cel[f + 1] === "'" ? "'" : ''}` : x); dir = true; k = f + 1; if (cel[k] === "'") k++; }
    F.push(o); i = re.lastIndex = k;
  }
  return [t + cel.slice(i), F];
}
const DOUBLE = ['double', 'double distance=1.7pt'], EN = v => (v === true ? 0.56 : /pt/.test(v) ? parseFloat(v) / 7.7 : parseFloat(v) * 0.56 || 0.56);

/** Lit les options d'une flèche tikz-cd partie de la case (i, j). */
function fleche(i, j, x, commun) {
  const a = { de: [i, j], vers: [i, j], bouts: ['', '>'], style: [...commun], lien: [], mots: [], dec: 0, posG: [] };
  const but = (v, c) => { let q = /^(\d+)-(\d+)$/.exec(v); if (q) return [+q[1], +q[2]]; if (/^[rlud]+$/.test(v)) return [...v].reduce((p, z) => [p[0] + SENS[z][0], p[1] + SENS[z][1]], c); return v; };
  for (const [k0, v] of options(x)) {
    const k = k0.trim();
    if (k[0] === '"') { const s = v === true ? k : `${k}=${v}`, f = s.lastIndexOf('"'), r = s.slice(f + 1).trim(); a.mots.push([s.slice(1, f), nu(r.replace(/^'\s*/, '')) + (r[0] === "'" ? ',swap' : '')]); continue; }
    if (v === true && /^[rlud]+$/.test(k)) { a.vers = but(k, a.de); continue; }
    if (k === 'from') { const d = but(v, [i, j]); if (a.vers === a.de || (a.vers[0] === i && a.vers[1] === j)) a.vers = [i, j]; a.de = d; continue; }
    if (k === 'to') { a.vers = but(v, [i, j]); continue; }
    if (k === 'shift left' || k === 'shift right') { a.dec += (k === 'shift left' ? 1 : -1) * EN(v); continue; }
    switch (k) {
      case 'hook': a.bouts[0] = '{Hooks[right]}'; break; case "hook'": a.bouts[0] = '{Hooks[left]}'; break;
      case 'two heads': case 'twoheadrightarrow': a.bouts[1] = '>>'; break; case 'tail': case 'rightarrowtail': a.bouts[0] = '>'; break;
      case 'mapsto': case 'maps to': a.bouts[0] = '|'; break; case 'leftrightarrow': a.bouts = ['<', '>']; break; case 'leftarrow': a.bouts = ['<', '']; break;
      case 'no head': case 'dash': a.bouts[1] = ''; if (k === 'dash') a.bouts[0] = ''; break; case 'no tail': a.bouts[0] = ''; break;
      case 'Rightarrow': a.style.push(...DOUBLE); a.bouts[1] = '{Implies}'; break; case 'Leftarrow': a.style.push(...DOUBLE); a.bouts = ['{Implies}', '']; break; case 'Leftrightarrow': a.style.push(...DOUBLE); a.bouts = ['{Implies}', '{Implies}']; break; case 'Mapsto': a.style.push(...DOUBLE); a.bouts = ['|', '{Implies}']; break;
      case 'equal': case 'equals': a.style.push(...DOUBLE); a.bouts = ['', '']; break;
      case 'squiggly': case 'rightsquigarrow': a.style.push('decorate', 'decoration={snake,amplitude=1pt,segment length=5pt,pre length=2pt,post length=5pt}'); break;
      case 'dashrightarrow': case 'dashleftarrow': a.style.push('dashed'); if (k === 'dashleftarrow') a.bouts = ['<', '']; break; case 'hookrightarrow': a.bouts[0] = '{Hooks[right]}'; break;
      case 'phantom': a.fantome = true; a.style.push('draw=none'); a.bouts = ['', '']; break; case 'draw': if (v === 'none') { a.fantome = true; a.bouts = ['', '']; } a.style.push(v === true ? k : `draw=${v}`); break;
      case 'crossing over': a.dessus = true; break; case 'rightarrow': case 'cramped': case 'crossing over clearance': break;
      case 'curve': { const h = /height\s*=\s*(-?[\d.]+)/.exec(v === true ? '' : v); a.courbe = h ? +h[1] : 12; break; }
      case 'to path': a.trajet = v; break; case 'name': a.nom = v; break;
      case 'start anchor': a.ancre1 = v; break; case 'end anchor': a.ancre2 = v; break;
      case 'pos': case 'near start': case 'near end': case 'very near start': case 'very near end': a.posG.push(v === true ? k : `pos=${v}`); break;
      default: (/^(?:bend left|bend right|in|out|looseness|loop|loop above|loop below|loop left|loop right|relative|distance|min distance)$/.test(k) ? a.lien : a.style).push(v === true ? k : `${k}={${v}}`);
    }
  }
  return a;
}

/** Écrit le diagramme en TikZ : M, les cases ; F, les flèches ; g, les écarts particuliers. */
function ecrit(nom, O, M, F, g) {
  const sep = par(O, 'sep'), em = (T, x) => { const q = coupe(String(x === undefined || x === true ? 'normal' : nu(x)), ',').map(z => z.trim()); return `{${T[q[0]] ? `${T[q[0]]}em` : q[0]}${q.includes('between origins') ? ',between origins' : ''}}`; };
  const autres = O.filter(([k]) => !/^(?:row sep|column sep|sep|cramped|ampersand replacement|arrows|cells|nodes|every label\/\.append style|every arrow\/\.append style|labels|baseline|remember picture|overlay|diagrams)$/.test(k)).map(([k, x]) => (x === true ? k : `${k}={${x}}`)).join(',');
  const et = [par(O, 'every label/.append style'), par(O, 'labels')].filter(z => z && z !== true).join(','), cel = par(O, 'cells'), nds = [par(O, 'nodes'), cel && cel !== true && (par(options(cel), 'nodes') || cel)].filter(z => z && z !== true).join(',');
  const lieu = c => (typeof c === 'string' ? c : `${nom}-${c[0]}-${c[1]}`), mat = c => typeof c !== 'string';
  for (const a of F) for (const c of [a.de, a.vers]) if (mat(c) && (!M[c[0] - 1] || M[c[0] - 1][c[1] - 1] === undefined)) throw new ErreurTikz(`Diagramme : une flèche sort du tableau (case ${c.join('-')})`);
  /* Une flèche « dessous » se dessine d'abord ; celles qui la croisent passent devant elle. */
  const croise = (a, b) => { if (![a.de, a.vers, b.de, b.vers].every(mat)) return false; const c = (p, q, r) => Math.sign((q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])); return c(a.de, a.vers, b.de) * c(a.de, a.vers, b.vers) < 0 && c(b.de, b.vers, a.de) * c(b.de, b.vers, a.vers) < 0; };
  const D = F.filter(a => a.dessous); if (D.length) { for (const b of F) if (!b.dessous && D.some(a => croise(a, b))) b.dessus = true; D.forEach((a, i) => D.slice(0, i).forEach(b => { if (croise(a, b)) a.dessus = true; })); F = [...D, ...F.filter(a => !a.dessous)]; }
  const T = F.map(a => {
    const A = lieu(a.de), B = lieu(a.vers), grille = mat(a.de) && mat(a.vers), dx = grille ? a.vers[1] - a.de[1] : 0, dy = grille ? a.de[0] - a.vers[0] : 0, h = Math.hypot(dx, dy) || 1, u = [N(-dy / h * a.dec * 0.27), N(dx / h * a.dec * 0.27)];
    const bord = (x, y) => (Math.abs(x) >= Math.abs(y) ? (x > 0 ? 'east' : 'west') : y > 0 ? 'north' : 'south'), P = (n, x, y, q) => { const m = q && q !== true && /^\[(.*?)\]\s*(.*)$/.exec(q); if (q && q !== true) return m ? `([${m[1]}]${n}${m[2] ? '.' + m[2] : ''})` : `(${n}.${q === 'real center' ? 'center' : q})`; return a.dec && grille ? `($(${n}.${bord(x, y)})+(${u[0]}cm,${u[1]}cm)$)` : `(${n})`; };
    const mots = plus => a.mots.map(([t, q]) => {
      const desc = /\bdescription\b/.test(q), centre = a.fantome || /anchor\s*=\s*center/.test(q), pol = /font\s*=/.test(q + et), o = [...(desc ? ['fill=white', 'inner sep=1.6pt'] : centre ? ['anchor=center'] : ['auto', 'inner sep=2.6pt']), et, ...a.posG, plus, q.replace(/\bdescription\b\s*,?/, '').replace(/\bmarking\b/, 'sloped,anchor=center')].filter(Boolean).join(',');
      const s = t.trim().replace(/^\$([\s\S]*)\$$/, '$1'); return `node[${o}] {${s ? `${pol ? '' : '\\small '}$${s}$` : ''}}`;
    }).join(' ') + (a.nom ? ` node[coordinate,midway] (${a.nom}) {}` : '');
    const s = [`${a.bouts[0]}-${a.bouts[1]}`, ...(a.dessus ? ['preaction={draw=white,line width=5.5pt,-}'] : []), ...(mat(a.de) || mat(a.vers) || !F.some(z => z.nom === a.de) ? [] : ['shorten <=4pt', 'shorten >=4pt']), ...a.style].filter(Boolean).join(','), p = P(A, dx, dy, a.ancre1), q = P(B, -dx, -dy, a.ancre2);
    if (a.trajet) return `\\draw[${s}] (${A}) ${a.trajet.replace(/\[([^\][]*)\]\s*\\tikztonodes/g, (_, z) => mots(z)).replace(/\\tikztonodes/g, () => mots('')).replace(/\\tikztostart/g, A).replace(/\\tikztotarget/g, B)};`;
    if (a.courbe !== undefined) { const c = (t) => `($(${A})!${t}!(${B})!${N(a.courbe * 0.03515)}cm!270:(${B})$)`; return `\\draw[${s}] (${A}) .. controls ${c(0.35)} and ${c(0.65)} .. ${mots('')} (${B});`; }
    return `\\draw[${s}] ${p} to[${a.lien.join(',')}] ${mots('')} ${q};`;
  });
  const L = M.map((l, i) => l.map((c, j) => c + (j < l.length - 1 ? ` &${g.c[j + 1] ? `[${g.c[j + 1]}]` : ''} ` : '')).join('') + (i < M.length - 1 ? ` \\\\${g.l[i + 1] ? `[${g.l[i + 1]}]` : ''} ` : ''));
  return `\\begin{scope}[>=To${autres ? ',' + autres : ''}]\n\\matrix (${nom}) [matrix of math nodes${nds ? `,nodes={${nds}}` : ''},row sep=${em(LIGNE, par(O, 'row sep', sep))},column sep=${em(COLONNE, par(O, 'column sep', sep))}] {${L.join('')}};\n${T.join('\n')}\n\\end{scope}`;
}
const remplit = L => { const n = Math.max(...L.map(l => l.length)); for (const l of L) while (l.length < n) l.push('\\;'); return L; };

export function commutatif(o, corps) {
  const O = options(o), nom = `mtcd${++rang % 1e6}`, F = [], esp = par(O, 'ampersand replacement');
  const g = cellules(esp && esp !== true ? corps.split(esp).join('&') : corps), tous = [par(O, 'arrows'), par(O, 'every arrow/.append style')].filter(z => z && z !== true).flatMap(z => options(z).map(([k, v]) => (v === true ? k : `${k}={${v}}`)));
  const M = g.L.map((l, i) => l.map((c, j) => { const [t, f] = fleches(c); f.forEach(x => F.push([i + 1, j + 1, x])); return t.trim() || '\\;'; }));
  /* une dernière ligne vide ne compte pas */
  return ecrit(nom, O, remplit(M), F.map(([i, j, x]) => fleche(i, j, x, tous)), g);
}

/* ---------- xy-pic ---------- */
const POINTE = { '->': 'rightarrow', '-->': 'dashed', '.>': 'dotted', '..>': 'dotted', '=': 'equal', '=>': 'Rightarrow', '<=>': 'Leftrightarrow', '->>': 'two heads', '-->>': 'two heads,dashed', '>->': 'tail', '>-->': 'tail,dashed', '>->>': 'tail,two heads', '|->': 'mapsto', '|-->': 'mapsto,dashed', '^(->': 'hook', '_(->': "hook'", '^{(}->': 'hook', '_{(}->': "hook'", '^(-->': 'hook,dashed', '^{(}-->': 'hook,dashed', '_(-->': "hook',dashed", '-': 'dash', '--': 'dash,dashed', '.': 'dash,dotted', '': 'phantom', '~>': 'squiggly', '~': 'dash,squiggly', '<-': 'leftarrow', '<--': 'leftarrow,dashed', '<->': 'leftrightarrow', '<-->': 'leftrightarrow,dashed', '~)': 'squiggly' };
const COINS = { r: 0, ur: 45, ru: 45, u: 90, ul: 135, lu: 135, l: 180, dl: 225, ld: 225, d: 270, dr: 315, rd: 315 };
/** « \ar@{->>}@/^1pc/[dr]^(.4){f}_g » → la case sans ses flèches, et leur écriture tikz-cd. */
function arXy(cel) {
  const F = []; let t = '', i = 0, m; const re = /\\ar(?![A-Za-z])/g, pc = x => (/^[\d.]+\s*(?:pc|em|cm|mm|pt|ex)$/.test(x.trim()) ? parseFloat(x) * { pc: 1, em: 0.85, cm: 2.4, mm: 0.24, pt: 0.083, ex: 0.36 }[x.trim().slice(-2)] : 0.5);
  while ((m = re.exec(cel))) {
    let k = re.lastIndex, vers = '', sous = false, der = 0; const O = [], E = [], saute = () => { while (/\s/.test(cel[k] || '')) k++; }, dans = (a, b) => { const f = cel.indexOf(b, k + 1), r = cel.slice(k + 1, f); if (f < 0) throw new ErreurTikz(`\\xymatrix : « ${a} » sans « ${b} »`); k = f + 1; return r; };
    t += cel.slice(i, m.index);
    for (;;) {
      saute(); const c = cel[k];
      if (c === '@') {
        k++; saute(); const z = cel[k];
        if (z === '{') { const f = groupe(cel, k), x = cel.slice(k + 1, f).replace(/\s/g, ''); k = f + 1; if (POINTE[x] === undefined) throw new ErreurTikz(`\\xymatrix : flèche « @{${x}} » inconnue`); O.push(POINTE[x]); }
        else if (z === '<') O.push(`shift left=${N(pc(dans('<', '>').replace(/^-/, '')) * 2.8 * (cel.slice(0, k).match(/<-[^<>]*>$/) ? -1 : 1))}`);
        else if (z === '/') { const x = dans('/', '/'), n = x.replace(/^[\^_]/, ''); O.push(`bend ${x[0] === '_' ? 'right' : 'left'}=${N(Math.min(75, 28 * (n ? pc(n) : 0.8)))}`); }
        else if (z === '(') { const [a, b] = dans('(', ')').split(',').map(q => COINS[q.trim()] ?? 0); O.push(`out=${a}`, `in=${b}`, 'looseness=6'); }
        else if ('=-.~'.includes(z)) { k++; O.push({ '=': 'equal', '-': 'dash', '.': 'dash,dotted', '~': 'dash,squiggly' }[z]); } else throw new ErreurTikz(`\\xymatrix : « @${z || ''} » inconnu`);
      } else if (c === "'") { k++; sous = true; saute(); if (cel[k] === '[') { const f = groupe(cel, k), l = cel.slice(k + 1, f).length; k = f + 1; E.push({ hop: [der, l] }); der = l; } }
      else if (c === '[') { const f = groupe(cel, k), x = cel.slice(k + 1, f).trim(), q = /^(-?\d+)\s*,\s*(-?\d+)$/.exec(x); k = f + 1; vers = q ? (+q[1] < 0 ? 'u' : 'd').repeat(Math.abs(+q[1])) + (+q[2] < 0 ? 'l' : 'r').repeat(Math.abs(+q[2])) : x; }
      else if (c === '^' || c === '_' || c === '|') {
        k++; saute(); let pos = ''; const P = { '<<': 'very near start', '>>': 'very near end', '<': 'near start', '>': 'near end' };
        if (cel[k] === '-') { k++; saute(); } for (const q of ['<<', '>>', '<', '>']) if (cel.startsWith(q, k)) { pos = P[q]; k += q.length; break; }
        if (cel[k] === '(') pos = `pos=${dans('(', ')')}`; saute(); if (cel[k] === '!') { k++; const f = groupe(cel, k); k = f + 1; saute(); }
        let mot; if (cel[k] === '{') { const f = groupe(cel, k); mot = cel.slice(k + 1, f); k = f + 1; } else if (cel[k] === '\\') { const q = /^\\(?:[A-Za-z]+|.)/.exec(cel.slice(k))[0]; mot = q; k += q.length; } else mot = cel[k++] || '';
        if (/^\\hole\b/.test(mot)) { sous = true; continue; } E.push({ mot: mot.replace(/^\*\+?(?:<[^>]*>)?\s*/, ''), o: [c === '_' ? 'swap' : c === '|' ? 'description' : '', pos].filter(Boolean).join(','), pos });
      } else break;
    }
    const total = vers.length || 1; let hop = null;
    for (const e of E) { if (e.hop) { hop = e.hop; continue; } O.push(`"${e.mot}"{${[e.o, hop && !e.pos && der < total + 1 ? `pos=${N((hop[0] + hop[1]) / 2 / total)}` : ''].filter(Boolean).join(',')}}`); }
    F.push({ x: [vers, ...O].filter(Boolean).join(','), sous }); i = re.lastIndex = k;
  }
  return [t + cel.slice(i), F];
}
/** \xymatrix@C=…@R=…{ … } */
export function xymatrix(reglages, corps) {
  const nom = `mtcd${++rang % 1e6}`, O = [], F = [], g = cellules(corps), pas = z => (/^\d*\.?\d+\s*pc$/.test(z.trim()) ? `${parseFloat(z) * 1.2}em` : z.trim());
  for (const [, k, v] of reglages.matchAll(/@([CR]?)=\s*([\d.]+\s*[a-z]{2})/g)) if (k !== 'R' && k !== 'C') O.push(['sep', pas(v)]); else O.push([k === 'C' ? 'column sep' : 'row sep', pas(v)]);
  if (!O.some(([k]) => k !== 'row sep')) O.push(['column sep', '2.4em']); if (!O.some(([k]) => k !== 'column sep')) O.push(['row sep', '2.4em']);
  const M = g.L.map((l, i) => l.map((c, j) => {
    const [t, f] = arXy(c); f.forEach(x => { const a = fleche(i + 1, j + 1, x.x, []); a.dessous = x.sous; F.push(a); });
    const q = /^\s*\*\s*(\+*)\s*(?:\[([^\]]*)\])?\s*([\s\S]*)$/.exec(t), cadre = q && q[2] ? (/F-:/.test(q[2]) ? 'draw,rounded corners' : /o/.test(q[2]) ? 'draw,circle' : /F/.test(q[2]) ? 'draw' : '') : '';
    return (cadre ? `|[${cadre}]| ` : '') + ((q ? nu(q[3]) : nu(t)).trim() || '\\;');
  }));
  return ecrit(nom, O, remplit(M), F, g);
}
