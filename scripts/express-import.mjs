#!/usr/bin/env node
/**
 * scripts/express-import.mjs — importe une page « Révision express » autonome (HTML)
 * dans le format JSON `express` de Mathix (doc/guides/FORMAT_EXPRESS.md).
 *
 * Usage :
 *   node scripts/express-import.mjs <page.html> <sortie.json> [--chapitre data/<classe>/<chapitre>]
 *
 * Avec --chapitre, les figures référencées sont ajoutées au manifeste du chapitre
 * (`figures[]`, chemin data/<classe>/<chapitre>/figures/<id>.tikz) s'il ne les déclare pas déjà.
 * Le code des figures n'est pas extrait : il est écrit à la main en TikZ.
 */
import fs from 'node:fs';
import path from 'node:path';
import { parseHTML, query, queryAll, child, children, elements, hasClass, cls, textOf } from './lib/mini-html.mjs';

const [, , src, out, ...rest] = process.argv;
if (!src || !out) {
  console.error('Usage : node scripts/express-import.mjs <page.html> <sortie.json> [--chapitre data/<classe>/<chapitre>]');
  process.exit(2);
}
const chapIdx = rest.indexOf('--chapitre');
const chapDir = chapIdx >= 0 ? rest[chapIdx + 1]?.replace(/\/$/, '') : null;

const html = fs.readFileSync(src, 'utf8');
const dom = parseHTML(html);
const body = query(dom, 'body');
const warnings = [];
const warn = (m) => warnings.push(m);

/* ── Réponses écrites sans LaTeX dans la page source (même conversion que la page) ── */
const FRAC = { '(z_A+z_B)/2': '\\dfrac{z_A+z_B}{2}', '-1/3': '-\\dfrac13', '1/3': '\\dfrac13', '-b/(2a)': '\\dfrac{-b}{2a}', 'b/(2a)': '\\dfrac{b}{2a}', '-b/a': '-\\dfrac ba', 'b/a': '\\dfrac ba', 'c/a': '\\dfrac ca', '-c/a': '-\\dfrac ca',
  CB: '\\overrightarrow{CB}', BC: 'BC', MN: '[MN]',
  '1/2+i√3/2': '\\dfrac12+i\\dfrac{\\sqrt3}{2}', '√3/2+i/2': '\\dfrac{\\sqrt3}{2}+\\dfrac i2', '1/2−i√3/2': '\\dfrac12-i\\dfrac{\\sqrt3}{2}', 'b/(1-a)': '\\dfrac{b}{1-a}', 'b/(1+a)': '\\dfrac{b}{1+a}',
  'x/r': '\\dfrac xr', 'y/r': '\\dfrac yr', 'r/x': '\\dfrac rx', 'r/y': '\\dfrac ry', 'z̄ = 1/z': '\\bar z=\\dfrac1z', "z̄/z̄'": "\\dfrac{\\bar z}{\\bar z'}", 'λΩM': '\\lambda\\overrightarrow{\\Omega M}', 'ΩM/λ': '\\dfrac1\\lambda\\overrightarrow{\\Omega M}', 'λ+ΩM': '\\lambda+\\overrightarrow{\\Omega M}', arg: '\\arg', mod: '\\operatorname{mod}', Re: '\\operatorname{Re}' };
const groupe = (s) => {
  let o = '';
  for (let i = 0; i < s.length; i++) {
    const t = s[i];
    if ((t === '^' || t === '√') && s[i + 1] === '(') {
      let n = 0;
      let j = i + 1;
      for (; j < s.length; j++) {
        if (s[j] === '(') n++;
        if (s[j] === ')' && !--n) break;
      }
      o += (t === '^' ? '^{' : '\\sqrt{') + groupe(s.slice(i + 2, j)) + '}';
      i = j;
    } else if (t === '√') o += '\\sqrt{' + s[++i] + '}';
    else o += t;
  }
  return o;
};
function tex(s) {
  if (FRAC[s]) return FRAC[s];
  if (/^(?!cos|sin|isin)[\p{L}’]{2,}([ ’][\p{L}’]+)*$/u.test(s) && !/[θωλπℝℂΩ]/.test(s) && !/^(iy|xy|yy|az|ae|re)$/.test(s)) return null;
  const q = /^(-?)([^/()+-]+)\/([^/()+-]+)$/.exec(s);
  if (q) return q[1] + `\\dfrac{${tex(q[2])}}{${tex(q[3])}}`;
  return groupe(s).replace(/(\d*[πiθ]+)\/(\d+)\}/g, '{\\textstyle\\frac{$1}{$2}}}').replace(/[−–]/g, '-').replace(/∣/g, '|').replace(/²/g, '^2').replace(/z\u0304/g, '\\bar z').replace(/Im\(/g, '\\operatorname{Im}(').replace(/Re\(/g, '\\operatorname{Re}(')
    .replace(/cos/g, '\\cos ').replace(/sin/g, '\\sin ').replace(/θ/g, '\\theta ').replace(/ω/g, '\\omega ').replace(/π/g, '\\pi ').replace(/ℝ/g, '\\mathbb{R}').replace(/ℂ/g, '\\mathbb{C}').replace(/×/g, '\\times ').replace(/≤/g, '\\le ').replace(/≥/g, '\\ge ')
    .replace(/\s+$/, '');
}
const LATEX_ANSWERS = !!body.attrs['data-cle'];
/** Une réponse de la page → { math, value } : TeX (dans une formule) ou texte balisé. */
function answer(raw, forceMath) {
  const s = raw.trim();
  const m = /^\$([^$]*)\$$/.exec(s);
  if (m) return { math: true, value: m[1].replace(/^\\displaystyle\s*/, '').trim() };
  if (LATEX_ANSWERS) return { math: false, value: s };
  const t = tex(s);
  if (t !== null) return { math: true, value: t };
  if (forceMath) return { math: true, value: `\\text{${s}}` };
  return { math: false, value: s };
}

/* ── Texte balisé ──────────────────────────────────────────────────────── */
const OPEN = '\u0001';
const CLOSE = '\u0002';
let blockTrous = null;
const usedIds = new Set();
const figureRefs = new Map();

function blank(btn) {
  const id = btn.attrs['data-id'] || `t${usedIds.size}`;
  if (usedIds.has(id)) warn(`trou en double : ${id}`);
  usedIds.add(id);
  const alts = (btn.attrs['data-ans'] || '').split('|');
  const a = answer(alts[0]);
  const meta = {};
  const size = cls(btn).find((c) => c.startsWith('size-'));
  if (btn.attrs['data-mode'] === 'choix') {
    const norm = (x) => x.replace(/\s+/g, '').toLowerCase();
    const good = new Set(alts.map(norm));
    const conv = (c) => (a.math ? answer(c, true).value : c.trim());
    meta.choix = (btn.attrs['data-choices'] || '').split('|').filter((c) => !good.has(norm(c))).map(conv);
    if (btn.attrs['data-hint']) meta.indice = btn.attrs['data-hint'];
    const err = btn.attrs['data-err'] ? JSON.parse(btn.attrs['data-err']) : {};
    const trap = btn.attrs['data-trap'];
    if (trap && trap.includes(':')) {
      const k = trap.slice(0, trap.indexOf(':'));
      if (!(k in err)) err[k] = trap.slice(trap.indexOf(':') + 1).trim();
    }
    const errs = Object.fromEntries(Object.entries(err).map(([k, v]) => [conv(k), v]));
    if (Object.keys(errs).length) meta.erreurs = errs;
  }
  if (size && size !== 'size-md') meta.taille = size.slice(5);
  if (Object.keys(meta).length) blockTrous[id] = meta;
  return a.math ? `${OPEN}\\blank[${id}]{${a.value}}${CLOSE}` : `\\blank[${id}]{${a.value}}`;
}

function inline(n) {
  if (n.text !== undefined) return n.text;
  const c = cls(n);
  const inner = () => (n.children || []).map(inline).join('');
  if (n.tag === 'span' && c.includes('blank-wrap')) {
    const b = query(n, 'button');
    return b ? blank(b) : '';
  }
  if (n.tag === 'button' && c.includes('blank-input')) return blank(n);
  if (c.includes('mot-ar')) return `\\mot{${n.attrs['data-m']}}{${inner()}}`;
  if (c.includes('terme')) return `\\terme{${n.attrs['data-g']}}{${inner()}}`;
  if (n.tag === 'b' || n.tag === 'strong') return `\\textbf{${inner()}}`;
  if (n.tag === 'i' || n.tag === 'em') return `\\emph{${inner()}}`;
  if (n.tag === 'br') return '\\\\ ';
  if (n.tag === 'svg') return '';
  if (!['span', 'bdi', 'div', 'small', 'p', 'li', 'a', 'h2', 'h3', 'h4', 'th', 'td', 'header'].includes(n.tag)) warn(`balise en ligne inattendue : <${n.tag} class="${c.join(' ')}">`);
  return inner();
}

/** Fond les trous « en formule » avec les formules voisines : `$a$ ⟨trou⟩ $b$` → `$a \blank{…} b$`. */
function mergeMath(s) {
  let outS = '';
  let inMath = false;
  for (let i = 0; i < s.length; i++) {
    const ch = s[i];
    if (ch === '$' && s[i - 1] !== '\\') {
      inMath = !inMath;
      outS += ch;
      continue;
    }
    if (ch === OPEN) {
      if (inMath) continue;
      // `$…$ ⟨trou⟩` : on rouvre la formule précédente si seuls des blancs les séparent.
      const m = /\$([ \u00a0]*)$/.exec(outS);
      if (m && dollarCount(outS) % 2 === 0) {
        outS = outS.slice(0, outS.length - m[0].length) + ' ';
        inMath = true;
        continue;
      }
      outS += '$';
      inMath = true;
      continue;
    }
    if (ch === CLOSE) {
      const m = /^[ \u00a0]*\$/.exec(s.slice(i + 1));
      if (m) {
        outS += ' ';
        i += m[0].length; // la formule suivante continue la même
        continue;
      }
      outS += '$';
      inMath = false;
      continue;
    }
    outS += ch;
  }
  return outS;
}
const dollarCount = (s) => (s.match(/(?<!\\)\$/g) || []).length;
const clean = (s) => mergeMath(s).replace(/[ \t\r\n]+/g, ' ').trim();
const markup = (n) => clean(inline(n));

/** Contenu d'une cellule de calcul → TeX (sans dollars ni \displaystyle). */
function cellTex(n) {
  const s = clean(inline(n));
  if (!s) return '';
  const m = /^\$(.*)\$$/s.exec(s);
  if (!m || m[1].includes('$')) {
    warn(`cellule de calcul non purement mathématique : ${s}`);
    return s.includes('$') ? s.replace(/\$/g, '') : `\\text{${s}}`;
  }
  return m[1].replace(/\\displaystyle\s*/g, '').trim();
}

/* ── Éléments de contenu ───────────────────────────────────────────────── */
let figCounter = 0;
function figureSpec(box) {
  const ref = box.attrs['data-fig'] || box.attrs['data-g3'];
  const stage = child(box, '.stage') || box;
  const svg = query(stage, 'svg');
  const alt = stage.attrs['aria-label'] || svg?.attrs['aria-label'] || '';
  const leg = query(box, '.legende');
  let caption = '';
  if (leg) {
    const parts = (leg.children || []).filter((c) => !(c.tag === 'b'));
    caption = clean(parts.map(inline).join(''));
  }
  const spec = { kind: 'tikz', ref };
  if (alt) spec.alt = alt;
  if (caption) spec.caption = caption;
  if (ref) figureRefs.set(ref, alt || caption.replace(/\$/g, ''));
  figCounter += 1;
  return spec;
}

/* Tableau de variations de la page (.tvar : lignes x, s, v) → tableau LaTeX `array` du moteur tkz-tab. */
function tvarTex(n) {
  const cell = (x) => textOf(x).trim().replace(/^\$([\s\S]*)\$$/, '$1').trim();
  const rows = children(n, '.tl');
  const lab = (r) => cell(child(r, 'b'));
  const rx = rows.find((r) => hasClass(r, 'x'));
  const xs = children(rx, 'span').map(cell);
  const nc = 2 * xs.length - 1;
  const out = [];
  const line = (head, cells) => head + ' & ' + cells.join(' & ') + ' \\\\';
  out.push(line(lab(rx), xs.flatMap((v, i) => (i ? ['', v] : [v]))));
  for (const r of rows) {
    if (hasClass(r, 's')) {
      const sp = children(r, 'span').map(cell);
      out.push('\\hline ' + line(lab(r), Array.from({ length: nc }, (_, i) => sp[i] ?? '')));
    } else if (hasClass(r, 'v')) {
      const vs = children(r, 'span').map((x) => ({ v: cell(x), haut: hasClass(x, 'haut') }));
      const top = Array(nc).fill(''), mid = Array(nc).fill(''), bas = Array(nc).fill('');
      vs.forEach((x, i) => { (x.haut ? top : bas)[2 * i] = x.v; if (i) mid[2 * i - 1] = x.haut ? '\\nearrow' : '\\searrow'; });
      out.push('\\hline ' + line('', top), line(lab(r), mid), line('', bas));
    }
  }
  return `\\begin{array}{|c|${'c'.repeat(nc)}|} \\hline ${out.join(' ')} \\hline \\end{array}`;
}

function element(n) {
  const c = cls(n);
  if (n.tag === 'p') {
    if (c.includes('score')) return null;
    if (c.includes('reflexe')) {
      const b = child(n, 'b');
      const title = b ? textOf(b).trim() : '';
      const rest = { ...n, children: (n.children || []).filter((x) => x !== b) };
      const el = { t: 'reflexe', text: markup(rest) };
      if (title && title !== 'À retenir') el.title = title;
      return el;
    }
    if (c.includes('resultat')) {
      const parts = [];
      const mots = [];
      for (const x of elements(n)) {
        if (hasClass(x, 'part')) parts.push(markup(x));
        else if (hasClass(x, 'mot')) mots[parts.length - 1] = textOf(x).trim();
      }
      const el = { t: 'resultat', parts };
      if (mots.length) el.mots = Array.from({ length: parts.length - 1 }, (_, i) => mots[i] || '');
      return el;
    }
    if (c.includes('ligne') || c.includes('centre')) return { t: 'eq', text: markup(n) };
    return markup(n);
  }
  if (n.tag === 'ul' || n.tag === 'ol') return { t: n.tag, items: children(n, 'li').map(markup) };
  if (n.tag === 'div' && c.includes('eq')) return { t: 'eq', text: markup(n) };
  if (n.tag === 'div' && c.includes('lot')) {
    return { t: 'lot', items: elements(n).map((d) => ({ text: markup(child(d, 'span') || d), label: child(d, 'small') ? markup(child(d, 'small')) : '' })) };
  }
  if (n.tag === 'div' && c.includes('lignes')) {
    return { t: 'lignes', items: elements(n).map((d) => ({ label: child(d, 'small') ? markup(child(d, 'small')) : '', text: markup(child(d, 'span') || d) })) };
  }
  if (n.tag === 'div' && c.includes('tab')) {
    const table = query(n, 'table');
    const cols = queryAll(table, 'col').map((col) => parseFloat((col.attrs.style || '').replace(/[^\d.]/g, '')) || 0);
    const head = queryAll(query(table, 'thead') || { children: [] }, 'th').map(markup);
    const rows = queryAll(query(table, 'tbody') || table, 'tr').map((tr) => elements(tr).map(markup));
    const rowHead = queryAll(query(table, 'tbody') || table, 'th').length > 0;
    const el = { t: 'table', head, rows };
    if (rowHead) el.rowHead = true;
    if (cols.some(Boolean)) el.cols = cols;
    if (table.attrs['aria-label']) el.label = table.attrs['aria-label'];
    return el;
  }
  if (n.tag === 'figure' || (n.tag === 'div' && c.includes('fig'))) {
    const boxes = queryAll(n, '.fig-box');
    const items = boxes.map(figureSpec);
    return items.length === 1 ? { t: 'figure', ...items[0] } : { t: 'figure', items };
  }
  if (n.tag === 'div' && c.includes('tvar')) return { t: 'tkz', src: tvarTex(n) };
  if (n.tag === 'div' && c.includes('triangle')) {
    const el = { t: 'triangle', rows: children(n, 'div').map((d) => children(d, 'span').map(markup)) };
    if (n.attrs['aria-label']) el.aria = n.attrs['aria-label'];
    return el;
  }
  if (n.tag === 'div' && c.includes('calc')) {
    const rows = children(n, '.l').map((l) => {
      const part = (k) => {
        const s = elements(l).find((x) => hasClass(x, k));
        return s ? (k === 'n' ? markup(s) : cellTex(s)) : '';
      };
      if (elements(l).some((x) => hasClass(x, 'u'))) return part('u');
      const row = [part('i'), part('g'), part('r'), part('d')];
      const note = part('n');
      if (note) row.push(note);
      return row;
    });
    return { t: 'calc', rows };
  }
  if (n.tag === 'div' && elements(n).length && !c.length) return elements(n).map(element).filter(Boolean);
  warn(`élément ignoré : <${n.tag} class="${c.join(' ')}">`);
  return null;
}
const elementsOf = (nodes) => nodes.flatMap((x) => {
  if (!x.tag) return textOf(x).trim() ? [clean(x.text)] : [];
  const e = element(x);
  return e == null ? [] : Array.isArray(e) ? e : [e];
});

/* ── Blocs ─────────────────────────────────────────────────────────────── */
function withTrous(block, fn) {
  blockTrous = {};
  fn();
  if (Object.keys(blockTrous).length) block.trous = blockTrous;
  blockTrous = null;
  return block;
}
function idee(n) {
  const head = child(n, 'header');
  const block = { type: 'idee', title: markup(child(head, 'h3')) };
  const ar = child(head, 'p');
  if (ar) block.titleAr = markup(ar);
  return withTrous(block, () => {
    block.body = elementsOf((n.children || []).filter((x) => x !== head));
  });
}
function cadre(n) {
  const h = child(n, 'h3');
  const spans = h ? children(h, 'span') : [];
  const block = { type: 'cadre', title: markup(spans[0] || h) };
  if (spans[1]) block.titleAr = markup(spans[1]);
  return withTrous(block, () => {
    block.body = elementsOf((n.children || []).filter((x) => x !== h));
  });
}
function application(n) {
  const block = { type: 'application' };
  return withTrous(block, () => {
    const h4 = child(n, 'h4');
    const t = h4 ? textOf(h4).trim() : '';
    if (t && !/^Application \d+$/.test(t)) block.title = t;
    const en = query(child(n, '.enonce'), 'div') || child(n, '.enonce');
    const enNodes = (en?.children || []).filter((x) => !(x.tag && hasClass(x, 'but-ar')));
    block.enonce = elementsOf(enNodes);
    const but = query(en || n, '.but-ar');
    if (but) block.but = markup({ ...but, children: (but.children || []).filter((x) => x.tag !== 'b') }).replace(/^\u200c\s*/, '');
    const pre = child(n, '.prelim');
    if (pre) {
      const b = child(pre, 'b');
      block.prelim = { label: b ? clean((b.children || []).map(inline).join('')).replace(/[\s\u00a0]*:$/, '') : '', items: children(pre, 'span').map(markup) };
    }
    const sol = child(n, '.solution');
    block.etapes = queryAll(sol, '.etape').map((li) => {
      const q = Number(li.attrs['data-q'] || 0);
      const div = child(li, 'div');
      return { q, body: elementsOf(div?.children || []) };
    });
  });
}

/* ── Document ──────────────────────────────────────────────────────────── */
const accueil = query(dom, 'section#accueil') || query(dom, '[id="accueil"]');
const une = query(accueil, 'header');
const badge = child(une, '.badge');
const [titleAr, subtitleAr] = badge ? textOf(badge).split(' · ').map((s) => s.trim()) : [];
const doc = {
  format: 'express',
  version: 1,
  header: {
    title: textOf(child(une, 'h1')).trim(),
    ...(titleAr ? { titleAr } : {}),
    subtitle: textOf(child(une, '.sous') || { text: 'Révision express' }).trim(),
    ...(subtitleAr ? { subtitleAr } : {}),
  },
  accueil: {},
};

const hero = query(accueil, '.heros');
if (hero) {
  blockTrous = {};
  doc.accueil.figure = figureSpec(hero);
  blockTrous = null;
}
const intro = query(accueil, '.intro');
if (intro) {
  blockTrous = {};
  doc.accueil.intro = children(intro, 'p').map(markup);
  if (Object.keys(blockTrous).length) warn('trous dans l’introduction ignorés');
  blockTrous = null;
}
const gauss = query(accueil, '.gauss');
if (gauss) {
  const img = query(gauss, 'img');
  const span = query(gauss, 'span');
  const small = span && child(span, 'small');
  const quote = query(accueil, 'blockquote');
  doc.accueil.portrait = {
    name: textOf({ children: (span?.children || []).filter((x) => x !== small) }).trim(),
    dates: small ? textOf(small).trim() : '',
    src: img?.attrs.src || '',
    alt: img?.attrs.alt || '',
    ...(quote ? { quote: textOf(quote).trim() } : {}),
  };
}
const planAr = query(accueil, '.partie .ar');
if (planAr) doc.accueil.planAr = textOf(planAr).trim();

// Lexique et consignes (données JSON de la page)
const jsonScript = (id) => {
  const s = query(dom, `script[id="${id}"]`);
  try {
    return s ? JSON.parse(textOf(s)) : {};
  } catch {
    warn(`données ${id} illisibles`);
    return {};
  }
};
const gloss = jsonScript('glossData');
const mots = jsonScript('motsData');
if (Object.keys(gloss).length) {
  doc.lexique = Object.entries(gloss).map(([key, [term, arabic, definition, definitionAr]]) => ({ key, term, arabic, definition, ...(definitionAr ? { definitionAr } : {}) }));
}
if (Object.keys(mots).length) {
  doc.consignes = Object.fromEntries(Object.entries(mots).map(([k, [fr, ar, sens]]) => [k, { fr, ar, sens }]));
}

doc.sections = queryAll(dom, 'section.chap').filter((s) => s.attrs.id !== 'accueil').map((s) => {
  const id = s.attrs.id.replace(/^section-/, '');
  const ouv = child(s, 'header');
  const h2 = query(ouv, 'h2');
  const ar = query(ouv, '.ar');
  const sec = { id, court: s.attrs['data-court'] || '', title: markup(h2) };
  if (ar) sec.titleAr = markup(ar);
  // Ancien couple « départ / objectif » : il devient le premier paragraphe du cours.
  let ouvre = [];
  const traj = child(s, '.trajet');
  if (traj) {
    const divs = children(traj, 'div');
    const p0 = divs[0] && child(divs[0], 'p');
    const p1 = divs[1] && child(divs[1], 'p');
    const plain = (p) => { blockTrous = {}; const m = markup(p); blockTrous = null; return m; };
    ouvre = [p0, p1].filter(Boolean).map(plain);
  }
  sec.blocks = ouvre.length ? [{ type: 'idee', body: ouvre }] : [];
  for (const x of elements(s)) {
    if (x === ouv || x === traj || x.tag === 'nav') continue;
    if (hasClass(x, 'idee')) sec.blocks.push(idee(x));
    else if (hasClass(x, 'cadre')) sec.blocks.push(cadre(x));
    else if (hasClass(x, 'exercices')) for (const a of queryAll(x, '.app')) sec.blocks.push(application(a));
    else if (hasClass(x, 'app')) sec.blocks.push(application(x));
    else if (hasClass(x, 'bilan')) {
      sec.bilan = queryAll(x, '.txt').map((t) => { blockTrous = {}; const m = markup(t); blockTrous = null; return m; });
    } else warn(`section ${id} : élément ignoré <${x.tag} class="${cls(x).join(' ')}">`);
  }
  return sec;
});

fs.mkdirSync(path.dirname(out), { recursive: true });
fs.writeFileSync(out, JSON.stringify(doc, null, 2) + '\n', 'utf8');
const nBlank = usedIds.size;
console.log(`✓ ${out} : ${doc.sections.length} sections, ${doc.sections.reduce((n, s) => n + s.blocks.length, 0)} blocs, ${nBlank} trous, ${figureRefs.size} figures`);

if (chapDir) {
  const manPath = path.join('public', chapDir, 'manifest.json');
  const man = JSON.parse(fs.readFileSync(manPath, 'utf8'));
  const list = man.figures || [];
  for (const [id, title] of figureRefs) {
    if (!list.some((f) => f.id === id)) list.push({ id, path: `${chapDir}/figures/${id}.tikz`, title });
  }
  man.figures = list;
  fs.writeFileSync(manPath, JSON.stringify(man, null, 2) + '\n', 'utf8');
  console.log(`✓ ${manPath} : ${list.length} figures déclarées`);
}
for (const w of warnings) console.warn('  ⚠ ' + w);
