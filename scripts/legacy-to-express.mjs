#!/usr/bin/env node
/**
 * scripts/legacy-to-express.mjs — convertit une fiche de révision de l'ancien format
 * (sections → blocs typés, contenu en LaTeX allégé) vers le format `express`
 * (doc/guides/FORMAT_EXPRESS.md).
 *
 * Usage :
 *   node scripts/legacy-to-express.mjs <ancienne.json> <sortie.json>
 *   node scripts/legacy-to-express.mjs --tout [--ecrire]   # toutes les fiches des classes
 *
 * --tout seul convertit en mémoire et affiche le rapport ; --ecrire écrit chaque fiche
 * express à côté de l'ancienne (`…_express.json`) et repointe les manifestes de
 * chapitre et de classe. Les anciennes fiches restent sur le disque.
 *
 * Correspondance :
 *   - 1re section faite d'une seule introduction → accueil (intro, portrait du savant) ;
 *   - section : titre = question d'ouverture, court = la notion marquée \mathqst{…},
 *     introduction de section → point de départ ;
 *   - définition, propriété, théorème, texte, remarque, exemple, démonstration… → idee ;
 *   - méthode, « cela permet de », attention, résumé → cadre ;
 *   - application : \qst{…} → énoncé, correction → étapes (une par question quand
 *     l'énoncé et la correction ont autant de questions) ;
 *   - \blank{…} → \blank[id]{…} (identifiant stable dans la fiche) ;
 *   - lexique → lexique express, terme balisé \terme{…} à sa première apparition par section.
 * Les figures `graphId` (jamais écrites) sont signalées dans le rapport, pas reprises.
 */
import fs from 'node:fs';
import path from 'node:path';

/* ── Lecture d'un groupe `{…}` (accolades équilibrées, échappements ignorés) ── */
function group(s, i) {
  while (s[i] === ' ' || s[i] === '\n') i++;
  if (s[i] !== '{') return null;
  let d = 0;
  for (let j = i; j < s.length; j++) {
    const c = s[j];
    if (c === '\\') { j++; continue; }
    if (c === '{') d++;
    else if (c === '}' && --d === 0) return [s.slice(i + 1, j), j + 1];
  }
  return null;
}
/** Fin de l'environnement `name` qui commence après `\begin{name}` en `i` (imbrication comprise). */
function envEnd(s, name, i) {
  const open = `\\begin{${name}}`, close = `\\end{${name}}`;
  let d = 1, j = i;
  while (j < s.length) {
    const a = s.indexOf(open, j), b = s.indexOf(close, j);
    if (b < 0) return null;
    if (a >= 0 && a < b) { d++; j = a + open.length; continue; }
    if (--d === 0) return [s.slice(i, b), b + close.length];
    j = b + close.length;
  }
  return null;
}
/** Fin d'une formule `$…$` ou `$$…$$` commençant en `i`. */
function mathEnd(s, i) {
  const dbl = s[i + 1] === '$';
  const d = dbl ? '$$' : '$';
  for (let j = i + d.length; j < s.length; j++) {
    if (s[j] === '\\') { j++; continue; }
    if (s.startsWith(d, j)) return [s.slice(i + d.length, j), j + d.length, dbl];
  }
  return null;
}
/** Découpe au premier niveau (hors groupes, formules et environnements) sur un séparateur. */
function splitTop(s, sep) {
  const out = []; let d = 0, from = 0, math = false;
  for (let i = 0; i < s.length; i++) {
    const c = s[i];
    if (c === '\\' && !s.startsWith(sep, i)) {
      if (s.startsWith('\\begin{', i)) d++;
      else if (s.startsWith('\\end{', i)) d--;
      i++; continue;
    }
    if (c === '$') { math = !math; continue; }
    if (c === '{') d++; else if (c === '}') d--;
    if (!math && d === 0 && s.startsWith(sep, i)) {
      out.push(s.slice(from, i)); from = i + sep.length; i += sep.length - 1;
    }
  }
  out.push(s.slice(from));
  return out;
}

const SPACING = ['smallskip', 'medskip', 'bigskip', 'par', 'noindent', 'newline', 'hfill', 'vspace'];
const SUP = { e: 'ᵉ', er: 'ᵉʳ', re: 'ʳᵉ', ème: 'ᵉ', eme: 'ᵉ', nd: 'ⁿᵈ', o: 'º' };

/* ── Conversion d'un contenu en éléments express ──────────────────────────── */
function makeCtx(report) {
  return { report };
}

/** Texte en ligne (aucun bloc) : balisage express. */
function inline(s, cx) {
  let out = '', i = 0;
  while (i < s.length) {
    const c = s[i];
    if (c === '$') {
      const m = mathEnd(s, i);
      if (!m) { out += `$${s.slice(i + 1).trim()}$`; cx.report.dollarsRepares++; break; }
      out += m[2] ? `$\\displaystyle ${m[0].trim()}$` : `$${m[0]}$`;
      i = m[1]; continue;
    }
    if (c === '\\') {
      if (s[i + 1] === '\\') { out += ' '; i += 2; continue; }
      if (s[i + 1] === '(' || s[i + 1] === '[') {
        const close = s[i + 1] === '(' ? '\\)' : '\\]';
        const j = s.indexOf(close, i + 2);
        if (j > 0) { out += `$${s[i + 1] === '[' ? '\\displaystyle ' : ''}${s.slice(i + 2, j)}$`; i = j + 2; continue; }
      }
      const m = /^\\([a-zA-Z]+)\*?/.exec(s.slice(i));
      if (!m) {
        const n = s[i + 1];
        out += { ',': '\u202f', ';': '\u202f', ':': '\u202f', ' ': ' ', '%': '%', '&': '&', '_': '_', '#': '#', '{': '{', '}': '}' }[n] ?? n ?? '';
        i += 2; continue;
      }
      let name = m[1]; let end = i + m[0].length;
      const sp = SPACING.find((k) => name !== k && name.startsWith(k));
      if (sp) { name = sp; end = i + 1 + sp.length; }
      i = end;
      const g = () => { const r = group(s, i); if (r) { i = r[1]; return r[0]; } return ''; };
      switch (name) {
        case 'textbf': case 'defi': { const t = inline(g(), cx); out += t.trim() ? `\\textbf{${t}}` : ''; break; }
        case 'textit': case 'emph': { const t = inline(g(), cx); out += t.trim() ? `\\emph{${t}}` : ''; break; }
        case 'mathqst': case 'objectif': case 'savant': case 'qst': case 'question': case 'itemsize': case 'text': case 'textrm': case 'textsc': case 'texttt': case 'underline': case 'textnormal': case 'mbox':
          out += inline(g(), cx); break;
        case 'textsuperscript': { const t = g().trim(); out += SUP[t] ?? `$^{\\text{${t}}}$`; break; }
        case 'blank': case 'fill': {
          const r = group(s, i);
          if (r) { out += `\\blank{${r[0]}}`; i = r[1]; }
          break;
        }
        case 'quad': case 'qquad': case 'enspace': case 'hspace': if (name === 'hspace') g(); out += ' '; break;
        case 'dots': case 'ldots': out += '…'; break;
        case 'og': out += '« '; break;
        case 'fg': out += ' »'; break;
        case 'checkmark': out += '✓'; break;
        case 'item': out += ' '; break;
        default:
          if (SPACING.includes(name)) { if (name === 'vspace') g(); out += ' '; break; }
          // commande de formule hors $…$ : on la garde dans une formule
          { const arg = s[i] === '{' ? (() => { const r = group(s, i); if (r) { i = r[1]; return `{${r[0]}}`; } return ''; })() : '';
            out += `$\\${name}${arg}$`; cx.report.formulesHorsDollar++; }
      }
      continue;
    }
    if (c === '\n') { out += ' '; i++; continue; }
    out += c; i++;
  }
  return out.replace(/[ \t]{2,}/g, ' ').replace(/ ([,.])/g, '$1').trim();
}

/** Lignes d'un environnement aligné → calc. */
function alignRows(body) {
  const rows = [];
  for (let line of splitTop(body, '\\\\')) {
    line = line.replace(/\\(?:nonumber|notag)\b/g, '').replace(/\\(?:hline)\b/g, '').trim();
    if (!line) continue;
    const cells = splitTop(line, '&').map((x) => x.trim());
    if (cells.length === 1) { rows.push(['', '', '', cells[0]]); continue; }
    const [g, ...rest] = cells;
    let d = rest.join(' ').trim(), rel = '';
    const m = /^(=|\\(?:leq?|geq?|iff|Leftrightarrow|Longleftrightarrow|Rightarrow|Longrightarrow|implies|equiv|approx|simeq|neq|lt|gt|subset|in)\b|<|>|\\le\b|\\ge\b)/.exec(d);
    if (m) { rel = m[0]; d = d.slice(m[0].length).trim(); }
    rows.push(['', g, rel, d]);
  }
  return { t: 'calc', rows };
}

/** Une formule centrée `$$…$$` : tableau de variations, tableau, ou ligne centrée. */
function display(tex) {
  const t = tex.trim();
  if (/\\begin\{array\}/.test(t) && /\\(nearrow|searrow|fleup|fledown|croiss|decroiss)/.test(t)) return { t: 'tkz', src: t };
  const al = /^\\begin\{(align\*?|aligned|eqnarray\*?)\}([\s\S]*)\\end\{\1\}$/.exec(t);
  if (al) return alignRows(al[2]);
  return { t: 'eq', text: `$\\displaystyle ${t}$` };
}

const LISTS = { itemize: 'ul', enumerate: 'ol' };
const ALIGNS = ['align*', 'align', 'aligned', 'eqnarray*', 'eqnarray', 'gather*', 'gather'];
const NESTED = ['definition', 'property', 'theorem', 'method', 'remark', 'warning', 'application', 'example', 'proof', 'corollary', 'center', 'minipage'];

/** Contenu → liste d'éléments express (paragraphes, listes, formules, calculs). */
function blocks(s, cx) {
  const out = []; let buf = '';
  const flush = () => { const t = inline(buf, cx); if (t) out.push(t); buf = ''; };
  let i = 0;
  // \itemsize{…} consécutifs : une liste
  let items = null;
  const flushItems = () => { if (items) { out.push({ t: 'ul', items }); items = null; } };
  while (i < s.length) {
    const c = s[i];
    if (c === '$') {
      const m = mathEnd(s, i);
      if (m && m[2]) { flush(); flushItems(); out.push(display(m[0])); i = m[1]; continue; }
      if (m) { buf += s.slice(i, m[1]); i = m[1]; continue; }
    }
    if (s.startsWith('\\[', i)) {
      const j = s.indexOf('\\]', i + 2);
      if (j > 0) { flush(); flushItems(); out.push(display(s.slice(i + 2, j))); i = j + 2; continue; }
    }
    if (s.startsWith('\\begin{', i)) {
      const name = /^\\begin\{([a-zA-Z*]+)\}/.exec(s.slice(i))?.[1];
      const e = name && envEnd(s, name, i + name.length + 8);
      if (e) {
        flush(); flushItems();
        let body = e[0];
        if (LISTS[name]) {
          body = body.replace(/^\s*\[[^\]]*\]/, '');
          const its = splitTop(body, '\\item').slice(1).map((x) => itemText(x, cx)).filter(Boolean);
          if (its.length) out.push({ t: LISTS[name], items: its });
        } else if (ALIGNS.includes(name)) out.push(alignRows(body));
        else if (name === 'array' || name === 'cases' || name.endsWith('matrix')) out.push({ t: 'eq', text: `$\\displaystyle \\begin{${name}}${body}\\end{${name}}$` });
        else if (NESTED.includes(name)) out.push(...blocks(body, cx));
        else { cx.report.envInconnus.add(name); out.push(...blocks(body, cx)); }
        i = e[1]; continue;
      }
    }
    if (s.startsWith('\\itemsize', i)) {
      const r = group(s, i + 9);
      if (r) { flush(); (items ||= []).push(inline(r[0], cx)); i = r[1]; continue; }
    }
    const sp = /^\\(par|smallskip|medskip|bigskip|newline)(?![a-z])/.exec(s.slice(i));
    if (sp || s.startsWith('\\\\', i)) {
      flush(); flushItems();
      i += sp ? sp[0].length : 2;
      continue;
    }
    if (items && !/\s/.test(c)) flushItems();
    buf += c; i++;
  }
  flush(); flushItems();
  return out;
}

/** Un élément de liste : texte en ligne ; une sous-liste devient « — a ; b ». */
function itemText(x, cx) {
  const parts = blocks(x, cx);
  return parts.map((p) => {
    if (typeof p === 'string') return p;
    if (p.t === 'ul' || p.t === 'ol') return p.items.map((it) => '— ' + it).join(' ');
    if (p.t === 'eq') return p.text;
    if (p.t === 'calc') return p.rows.map((r) => `$${r.slice(1, 4).join(' ')}$`).join(' ; ');
    if (p.t === 'tkz') { cx.report.perdus++; return ''; }
    return '';
  }).filter(Boolean).join(' ').trim();
}

/* ── Blocs ─────────────────────────────────────────────────────────────────── */
const IDEE = { definition: 'Définition', property: 'Propriété', theorem: 'Théorème', text: '', remark: 'Remarque', intuition: 'Intuition', example: 'Exemple', proof: 'Démonstration', corollary: 'Corollaire', consequence: 'Conséquence', exploration: 'Exploration' };
const CADRE = { method: 'Méthode', technique: 'Technique', warning: 'Attention', summary: 'En résumé', cela_permet_de: 'Cela permet de' };

function media(m, cx) {
  if (!m || !m.src || (m.type && m.type !== 'image')) return null;
  const f = { t: 'figure', kind: 'media', src: m.src, alt: m.alt || m.caption || '' };
  if (m.caption) f.caption = m.caption;
  const w = /^(\d+(?:\.\d+)?)%$/.exec(String(m.width || '').trim());
  if (w) f.width = `${Math.max(+w[1], 30)}%`;
  else if (/^\d+$/.test(String(m.width || ''))) f.width = +m.width;
  if (/float-right|right/.test(m.position || '')) f.float = 'right';
  else if (/float-left|left/.test(m.position || '')) f.float = 'left';
  cx.report.medias++;
  return f;
}

function titleOf(b, fallback, cx) {
  const t = b.title ? inline(String(b.title), cx) : '';
  return t || fallback;
}

function convertBlock(b, cx) {
  const ty = b.type;
  if (b.graphId) cx.report.figuresAEcrire.push(`${b.graphId} — ${b.graphCaption || ''}`.trim());
  if (ty === 'application') return application(b, cx);
  const content = Array.isArray(b.content) ? null : String(b.content ?? '');
  let body = content === null ? [{ t: 'ul', items: b.content.map((x) => inline(String(x), cx)) }] : blocks(content, cx);
  const fig = media(b.media, cx);
  if (fig) body.push(fig);
  if (ty in CADRE) return { type: 'cadre', title: titleOf(b, CADRE[ty], cx), body };
  if (!(ty in IDEE)) cx.report.typesInconnus.add(ty);
  return { type: 'idee', title: titleOf(b, IDEE[ty] ?? '', cx), body };
}

/** La seule liste numérotée de premier niveau d'un texte : ce qui précède, ses éléments bruts, ce qui suit. */
function topEnumerate(s) {
  const k = s.indexOf('\\begin{enumerate}');
  if (k < 0) return null;
  const e = envEnd(s, 'enumerate', k + 17);
  if (!e || s.indexOf('\\begin{enumerate}', e[1]) >= 0) return null;
  const body = e[0].replace(/^\s*\[[^\]]*\]/, '');
  return { before: s.slice(0, k), items: splitTop(body, '\\item').slice(1), after: s.slice(e[1]) };
}

/** Application : énoncé \qst{…} / \question{…}, puis correction en étapes. */
function application(b, cx) {
  const s = String(b.content ?? '').trim();
  const m = /^\s*\\(qst|question)\s*\{/.exec(s);
  let enonce, rest;
  if (m) {
    const r = group(s, m[0].length - 1);
    enonce = blocks(r[0], cx); rest = s.slice(r[1]);
  } else {
    // sans \qst : le premier paragraphe est l'énoncé
    const parts = blocks(s, cx);
    enonce = parts.slice(0, 1); rest = null;
    const etapes = parts.length > 1 ? [{ q: 0, body: parts.slice(1) }] : [];
    cx.report.appsSansQst++;
    return { type: 'application', enonce, etapes };
  }
  const nq = enonce.filter((e) => e.t === 'ol').reduce((n, e) => n + e.items.length, 0);
  const en = topEnumerate(rest);
  let etapes;
  if (nq > 1 && en && en.items.length === nq) {
    // une étape par question : chaque étape garde ses paragraphes, formules et calculs
    etapes = [];
    const avant = blocks(en.before, cx), apres = blocks(en.after, cx);
    if (avant.length) etapes.push({ q: 0, body: avant });
    en.items.forEach((raw, j) => etapes.push({ q: j + 1, body: blocks(raw, cx) }));
    if (apres.length) etapes[etapes.length - 1].body.push(...apres);
    cx.report.appsEnEtapes++;
  } else {
    const corr = blocks(rest, cx);
    etapes = corr.length ? [{ q: 0, body: corr }] : [];
  }
  if (!etapes.length) cx.report.appsSansCorrection++;
  return { type: 'application', enonce, etapes };
}

/* ── Fiche ────────────────────────────────────────────────────────────────── */
const LETTERS = 'abcdefghijklmnopqrstuvwxyz';
const slug = (s) => String(s).normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '');
const plainIntro = (parts) => parts.map((p) => (typeof p === 'string' ? p : p.text || (p.items || []).join(' ; '))).filter(Boolean);

function court(title) {
  const m = /\\mathqst\{/.exec(title);
  if (m) { const r = group(title, m.index + 8); if (r) { const t = r[0].replace(/\$[^$]*\$/g, (x) => x).trim(); return t.charAt(0).toUpperCase() + t.slice(1); } }
  let t = String(title).replace(/\\[a-zA-Z]+\{([^}]*)\}/g, '$1').replace(/\s*\?\s*$/, '').trim();
  const q = /^(?:Comment|Pourquoi|Quand|Où|Que|Quel(?:le)?s?|Qu['’]est-ce qu['’]?(?:e|un|une)?)\s+/i.exec(t);
  if (q) t = t.slice(q[0].length);
  if (t.length > 48) { const cut = t.lastIndexOf(' ', 46); t = t.slice(0, cut > 20 ? cut : 46) + '…'; }
  return t.charAt(0).toUpperCase() + t.slice(1);
}

function portrait(m) {
  if (!m || !m.src) return null;
  const cap = String(m.caption || '').trim();
  const mm = /^(.*?)\s*\(([^)]*)\)\s*$/.exec(cap);
  const p = { name: mm ? mm[1] : cap, src: m.src, alt: `Portrait de ${mm ? mm[1] : cap}`.trim() };
  if (mm) p.dates = mm[2].replace(/-/g, '–');
  return p;
}

/** Sections d'un seul bloc `content` en environnements → blocs typés. */
function envBlocks(content) {
  const out = []; let i = 0; let txt = '';
  const s = String(content);
  while (i < s.length) {
    const m = /^\\begin\{([a-zA-Z]+)\}/.exec(s.slice(i));
    if (m && (m[1] in IDEE || m[1] in CADRE || m[1] === 'application')) {
      const e = envEnd(s, m[1], i + m[0].length);
      if (e) {
        if (txt.trim()) out.push({ type: 'text', content: txt }); txt = '';
        out.push({ type: m[1], content: e[0] }); i = e[1]; continue;
      }
    }
    txt += s[i++];
  }
  if (txt.trim()) out.push({ type: 'text', content: txt });
  return out;
}

/** \terme{clé}{texte} à la première apparition d'un terme du lexique, par section (hors formules). */
function tagTerms(sec, lex) {
  if (!lex.length) return;
  const seen = new Set();
  const visit = (v) => {
    if (typeof v === 'string') {
      let s = v;
      for (const e of lex) {
        if (s !== v) break; // un terme par paragraphe
        if (seen.has(e.key)) continue;
        for (const w of e.forms) {
          const re = new RegExp(`(^|[^\\p{L}$\\\\{])(${w.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')})(?![\\p{L}])`, 'iu');
          // pas dans une formule ni dans une commande
          const parts = s.split(/(\$[^$]*\$|\\[a-zA-Z]+\{[^}]*\})/g);
          let done = false;
          for (let k = 0; k < parts.length && !done; k += 2) {
            if (re.test(parts[k])) { parts[k] = parts[k].replace(re, (_, a, b) => `${a}\\terme{${e.key}}{${b}}`); done = true; }
          }
          if (done) { s = parts.join(''); seen.add(e.key); break; }
        }
      }
      return s;
    }
    if (Array.isArray(v)) return v.map(visit);
    if (v && typeof v === 'object') { const o = {}; for (const [k, x] of Object.entries(v)) o[k] = (k === 'text' || k === 'items' || k === 'body' || k === 'enonce' || k === 'etapes') ? visit(x) : x; return o; }
    return v;
  };
  sec.blocks = sec.blocks.map((b) => (b.type === 'application' ? b : { ...b, body: visit(b.body) }));
}

/** Identifiants des trous : <lettre de section><n>, stables dans la fiche. */
function nameBlanks(doc) {
  doc.sections.forEach((sec, si) => {
    let n = 0;
    const L = LETTERS[si] || `s${si}`;
    const re = (s) => s.replace(/\\blank(?![a-zA-Z[])/g, () => `\\blank[${L}${++n}]`);
    const visit = (v) => (typeof v === 'string' ? re(v) : Array.isArray(v) ? v.map(visit) : v && typeof v === 'object' ? Object.fromEntries(Object.entries(v).map(([k, x]) => [k, visit(x)])) : v);
    sec.blocks = visit(sec.blocks);
  });
}

const CONSIGNES = (() => {
  try {
    const c = JSON.parse(fs.readFileSync('public/data/consignes.json', 'utf8'));
    const m = new Map();
    for (const [k, v] of Object.entries(c)) if (v.fr && !m.has(v.fr.toLowerCase())) m.set(v.fr.toLowerCase(), k);
    return m;
  } catch { return new Map(); }
})();
const esc = (w) => w.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');

/** Les trois premiers mots de consigne d'un énoncé (verbes d'action d'abord) : \mot{clé}{mot}. */
function tagMots(enonce) {
  let n = 0; const seen = new Set();
  const words = [...CONSIGNES.keys()].sort((a, b) => b.length - a.length);
  const verbe = (w) => /(er|ir|re)$/.test(w);
  const order = [...words.filter(verbe), ...words.filter((w) => !verbe(w))];
  const visit = (v) => {
    if (typeof v === 'string') {
      let s = v;
      for (const w of order) {
        if (n >= 3) break;
        const key = CONSIGNES.get(w);
        if (seen.has(key)) continue;
        const re = new RegExp(`(^|[^\\p{L}\\\\{])(${esc(w)})(?![\\p{L}])`, 'iu');
        const parts = s.split(/(\$[^$]*\$|\\[a-zA-Z]+(?:\[[^\]]*\])?\{[^}]*\}(?:\{[^}]*\})?)/g);
        for (let k = 0; k < parts.length; k += 2) {
          if (re.test(parts[k])) { parts[k] = parts[k].replace(re, (_, a, b) => `${a}\\mot{${key}}{${b}}`); seen.add(key); n++; s = parts.join(''); break; }
        }
      }
      return s;
    }
    if (Array.isArray(v)) return v.map(visit);
    if (v && typeof v === 'object') return v.items ? { ...v, items: visit(v.items) } : v.text ? { ...v, text: visit(v.text) } : v;
    return v;
  };
  return visit(enonce);
}

export function convert(old, info = {}) {
  const report = { dollarsRepares: 0, formulesHorsDollar: 0, envInconnus: new Set(), typesInconnus: new Set(), figuresAEcrire: [], medias: 0, appsEnEtapes: 0, appsSansQst: 0, appsSansCorrection: 0, perdus: 0 };
  const cx = makeCtx(report);
  const h = old.header || {};
  const title = inline(String(h.title || info.title || 'Fiche'), cx).replace(/\s*[·—-]\s*R[ée]vision\s+express\s*$/i, '').trim();
  const doc = { format: 'express', version: 1, header: { title, subtitle: 'Révision express', subtitleAr: 'مراجعة سريعة' } };
  if (h.titleAr) doc.header.titleAr = h.titleAr;
  if (h.context) doc.header.context = h.context;
  doc.accueil = {};
  if (h.subtitle) doc.accueil.intro = [inline(String(h.subtitle), cx)];

  let secs = old.sections || [];
  // ouverture : 1re section faite d'introductions seulement
  const s0 = secs[0];
  if (s0 && (s0.blocks || []).length && s0.blocks.every((b) => b.type === 'intro')) {
    const intro = s0.blocks.flatMap((b) => plainIntro(blocks(String(b.content || ''), cx)));
    if (intro.length) doc.accueil.intro = intro;
    const p = portrait(s0.blocks.find((b) => b.media)?.media);
    if (p) doc.accueil.portrait = p;
    secs = secs.slice(1);
  }

  const lex = (old.lexique || []).filter((e) => !CONSIGNES.has(String(e.term).toLowerCase())).map((e) => ({ key: slug(e.term), term: e.term, arabic: e.arabic || '', definition: e.definition || '', forms: [e.term, ...(e.variants || [])].filter(Boolean).sort((a, b) => b.length - a.length) }));
  if (lex.length) doc.lexique = lex.map(({ key, term, arabic, definition }) => ({ key, term, arabic, definition }));

  doc.sections = secs.map((s, i) => {
    const src = s.blocks || (s.content ? envBlocks(s.content) : []);
    const sec = { id: LETTERS[i] || `s${i}`, title: inline(String(s.title || ''), cx) };
    sec.court = inline(court(String(s.title || '')), cx) || sec.title;
    if (s.titleAr) sec.titleAr = s.titleAr;
    const intros = src.filter((b) => b.type === 'intro');
    const ouvre = plainIntro(intros.flatMap((b) => blocks(String(b.content || ''), cx))).join(' ');
    sec.blocks = src.filter((b) => b.type !== 'intro').map((b) => convertBlock(b, cx));
    for (const b of intros) { const f = media(b.media, cx); if (f) sec.blocks.unshift({ type: 'idee', title: sec.court || sec.title, body: [f] }); }
    if (ouvre) sec.blocks.unshift({ type: 'idee', title: '', body: [ouvre] });
    tagTerms(sec, lex);
    sec.blocks = sec.blocks.map((b) => (b.type === 'application' ? { ...b, enonce: tagMots(b.enonce) } : b));
    return sec;
  }).filter((s) => s.blocks.length);
  nameBlanks(doc);
  if (!Object.keys(doc.accueil).length) delete doc.accueil;
  return { doc, report };
}

/* ── Contrôles : formules équilibrées, aucune commande de mise en page restante ── */
export function check(doc) {
  const errs = [];
  const visit = (v, at) => {
    if (typeof v === 'string') {
      const noEsc = v.replace(/\\\$/g, '');
      if ((noEsc.match(/\$/g) || []).length % 2) errs.push(`${at} : « $ » non fermé : ${v.slice(0, 90)}`);
      if (/\\(begin|end|item|par|smallskip|qst|question|itemsize)\b/.test(v.replace(/\$[^$]*\$/g, ''))) errs.push(`${at} : commande de mise en page restante : ${v.slice(0, 90)}`);
      let d = 0; for (let i = 0; i < v.length; i++) { if (v[i] === '\\') { i++; continue; } if (v[i] === '{') d++; else if (v[i] === '}') d--; if (d < 0) break; }
      if (d !== 0) errs.push(`${at} : accolades déséquilibrées : ${v.slice(0, 90)}`);
      for (const m of v.matchAll(/\\blank\[[^\]]+\]\{\s*\}/g)) errs.push(`${at} : trou vide ${m[0]}`);
    } else if (Array.isArray(v)) v.forEach((x, k) => visit(x, `${at}[${k}]`));
    else if (v && typeof v === 'object') for (const [k, x] of Object.entries(v)) if (k !== 'src' && !(k === 'rows' && v.t === 'calc')) visit(x, `${at}.${k}`);
  };
  visit(doc.sections, 'sections');
  return errs;
}

/* ── Ligne de commande ────────────────────────────────────────────────────── */
const used = new Set();
function outPath(p) {
  let o = p.replace(/(_cours)?\.json$/, '_express.json');
  // deux anciennes fiches du même chapitre (« x.json » et « x_cours.json ») : la seconde prend « _2 »
  for (let n = 2; used.has(o); n++) o = p.replace(/(_cours)?\.json$/, `_${n}_express.json`);
  used.add(o);
  return o;
}

function runAll(write) {
  const root = JSON.parse(fs.readFileSync('public/data/manifest.json', 'utf8'));
  const tot = { fiches: 0, erreurs: 0, figures: [] };
  for (const c of root.classes) {
    const clsFile = 'public/' + c.path.replace(/^\//, '');
    const cls = JSON.parse(fs.readFileSync(clsFile, 'utf8'));
    let clsChanged = false;
    for (const ch of cls.chapters || []) {
      const mf = `public/data/${c.id}/${ch.id}/manifest.json`;
      const man = fs.existsSync(mf) ? JSON.parse(fs.readFileSync(mf, 'utf8')) : null;
      let manChanged = false;
      for (const r of ch.revisions || []) {
        // fiche déjà convertie : on repart de l'ancienne (champ `origine`), sinon on la laisse
        let src = r.path, old = JSON.parse(fs.readFileSync('public/' + r.path, 'utf8'));
        if (old.format === 'express') {
          if (!old.origine || !fs.existsSync('public/' + old.origine)) continue;
          src = old.origine; old = JSON.parse(fs.readFileSync('public/' + src, 'utf8'));
        }
        const { doc, report } = convert(old, { title: ch.title });
        const errs = check(doc);
        const np = outPath(src);
        doc.origine = src;
        tot.fiches++; tot.erreurs += errs.length;
        const nb = doc.sections.reduce((n, s) => n + s.blocks.length, 0);
        const trous = JSON.stringify(doc).match(/\\\\blank\[/g)?.length || 0;
        console.log(`${errs.length ? '✗' : '✓'} ${np} : ${doc.sections.length} sections, ${nb} blocs, ${trous} trous, ${report.appsEnEtapes} corrections en étapes${report.appsSansCorrection ? `, ${report.appsSansCorrection} applications sans correction` : ''}${report.medias ? `, ${report.medias} images` : ''}`);
        for (const e of errs.slice(0, 6)) console.log('    ' + e);
        if (errs.length > 6) console.log(`    … ${errs.length - 6} autres`);
        if (report.envInconnus.size) console.log('    environnements non reconnus : ' + [...report.envInconnus].join(', '));
        if (report.typesInconnus.size) console.log('    types de bloc non reconnus : ' + [...report.typesInconnus].join(', '));
        if (report.dollarsRepares) console.log(`    ${report.dollarsRepares} formules non fermées dans l’ancienne fiche, refermées`);
        if (report.perdus) console.log(`    ${report.perdus} tableaux de variations dans une liste (non repris)`);
        tot.figures.push(...report.figuresAEcrire.map((f) => `${src} : ${f}`));
        if (write) {
          fs.writeFileSync('public/' + np, JSON.stringify(doc, null, 2) + '\n');
          const ancien = r.path;
          if (ancien !== np) { r.path = np; clsChanged = true; }
          if (man) for (const mr of man.revisions || []) if (mr.path === ancien) { mr.path = np; manChanged = true; }
        }
      }
      if (write && manChanged) fs.writeFileSync(mf, JSON.stringify(man, null, 2) + '\n');
    }
    if (write && clsChanged) fs.writeFileSync(clsFile, JSON.stringify(cls, null, 2) + '\n');
  }
  console.log(`\n${tot.fiches} fiches, ${tot.erreurs} erreurs de contrôle.`);
  if (tot.figures.length) { console.log(`Figures à écrire (graphId sans code, non reprises) : ${tot.figures.length}`); tot.figures.forEach((f) => console.log('  - ' + f)); }
  return tot;
}

const args = process.argv.slice(2);
if (import.meta.url === `file://${process.argv[1]}`) {
  if (args[0] === '--tout') {
    const t = runAll(args.includes('--ecrire'));
    process.exit(t.erreurs ? 1 : 0);
  } else if (args.length >= 2) {
    const { doc, report } = convert(JSON.parse(fs.readFileSync(args[0], 'utf8')));
    const errs = check(doc);
    fs.mkdirSync(path.dirname(args[1]), { recursive: true });
    fs.writeFileSync(args[1], JSON.stringify(doc, null, 2) + '\n');
    console.log(`✓ ${args[1]} : ${doc.sections.length} sections ; ${errs.length} erreurs`, report.figuresAEcrire.length ? `; figures à écrire : ${report.figuresAEcrire.join(' | ')}` : '');
    errs.forEach((e) => console.log('  ' + e));
  } else {
    console.error('Usage : node scripts/legacy-to-express.mjs <ancienne.json> <sortie.json> | --tout [--ecrire]');
    process.exit(2);
  }
}
