/* Le texte d'une étiquette : variables remplacées, nombres mis en forme, calculs.
   Méthodes de l'interprète (voir interprete.js), `this` est l'interprète. */
import { compile, sansCsname, entier, aPres } from './expression.js';
import { options, groupe, nu } from './lecture.js';
import { arguments_, developpe } from './macros.js';

export class Textes {
  /* ---------- textes et macros ---------- */
  subst(s, env) {
    if (s.includes('\\csname')) s = sansCsname(s, env);
    if (/\\[A-Za-z@]+\s*\[/.test(s)) s = s.replace(/\\([A-Za-z@]+)\s*\[([^[\]]*)\]/g, (m, n) => { if (!env.lire(n + '§1')) return m; const v = compile(m)(env); return typeof v === 'number' ? String(+v.toFixed(8)) : v; }); /* (N\prev-\Nnod[\prev]) */
    for (let t = 0; t < 12 && s.includes('\\'); t++) { /* une commande peut en citer une autre */
      let encore = false;
      s = s.replace(/\\([A-Za-z@]+)/g, (m, n) => { const v = env.lire(n); if (v === undefined) return m; if (typeof v === 'number') return String(+v.toFixed(8)); encore = encore || v.includes('\\'); return v; });
      if (!encore) break;
    }
    return s;
  }
  /** Un nombre comme on l'écrit : 2,675 à deux chiffres donne 2,68 ; jamais « -0 », « 1e-7 » ni « NaN ». `plein` garde les zéros de la fin. */
  nombre(v, prec = 2, plein = false) {
    if (typeof v === 'string') return v; // hex(255)
    if (!isFinite(v)) return v > 0 ? '+\\infty' : v < 0 ? '-\\infty' : '?';
    const a = aPres(v, prec) + 0; if (Math.abs(a) >= 1e21) { const [m, n] = a.toExponential().split('e+'); return `${m === '1' ? '' : this.nombre(+m, prec) + '\\cdot '}10^{${n}}`; }
    let s = plein ? a.toFixed(prec) : String(+a.toFixed(prec)); if (s.includes('e')) s = a.toFixed(prec).replace(/\.?0+$/, '');
    return s.replace('.', '{,}');
  }
  /** Un complexe sous sa forme algébrique, sans « +−1i » ni « 0 » inutile : 3 − i, 2i, −4. */
  complexe(x, y, p, plein) {
    const n = v => this.nombre(Math.abs(v), p, plein), nul = v => !aPres(v, p), a = nul(x) ? '' : (x < 0 ? '-' : '') + n(x);
    if (nul(y)) return a || '0';
    const b = n(y), k = Math.abs(aPres(y, p)) === 1 ? '' : b;
    return `${a}${y < 0 ? '-' : a ? '+' : ''}${k}i`;
  }
  /** « = » si la valeur écrite est exacte, « ≈ » si elle est arrondie. */
  signe(x, p) { return Math.abs(x - +x.toFixed(p)) < 1e-9 * Math.max(1, Math.abs(x)) ? '=' : '\\approx '; }
  /** Un angle donné en degrés, écrit en radians : \dfrac{3\pi}{4} si la fraction est simple, sinon sa valeur décimale. */
  enPi(d, f, vaut) {
    const k = d / 180, egal = vaut ? '=' : ''; if (Math.abs(k) < 1e-9) return egal + '0';
    for (const q of [1, 2, 3, 4, 5, 6, 8, 10, 12]) { const n = Math.round(k * q); if (n && Math.abs(k * q - n) < 1e-6) { const h = `${Math.abs(n) === 1 ? '' : Math.abs(n)}\\pi`; return egal + (n < 0 ? '-' : '') + (q === 1 ? h : `\\${f}{${h}}{${q}}`); } }
    return (vaut ? '\\approx ' : '') + this.nombre(k * Math.PI, 2);
  }
  texte(s, env) {
    if (!s.includes('\\')) return s;
    if (s.includes('\\csname')) s = sansCsname(s, env);
    if (/\\(?:pgfmath(?:parse|setmacro|truncatemacro)|ifnum|ifodd|numexpr)(?![A-Za-z])/.test(s)) [s, env] = this.calculs(s, env);
    s = s.replace(/\\cplx\s*(?:\[([^\]]*)\])?\s*\{([^{}]*)\}\s*\{([^{}]*)\}/g, (_, o, x, y) => { const q = Object.fromEntries(options(o || '')), p = q.precision ? +q.precision : 2, a = compile(x)(env), b = compile(y)(env); return (q.vaut ? (this.signe(a, p) === '=' && this.signe(b, p) === '=' ? '=' : '\\approx ') : '') + this.complexe(a, b, p, !!q.zerofill); });
    s = s.replace(/\\vaut\s*(?:\[([^\]]*)\])?\s*\{([^{}]*)\}/g, (_, o, x) => { const q = Object.fromEntries(options(o || '')), p = q.precision ? +q.precision : 2, v = compile(x)(env); return this.signe(v, p) + this.nombre(v, p); });
    s = s.replace(/\\enpi\s*(?:\[([^\]]*)\])?\s*\{([^{}]*)\}/g, (_, o, x) => this.enPi(compile(x)(env), /petit/.test(o || '') ? 'frac' : 'dfrac', /vaut/.test(o || '')));
    s = s.replace(/\\(?:pgfmathprintnumber|num)\s*(?:\[([^\]]*)\])?\s*\{([^{}]*)\}/g, (_, o, x) => {
      const q = Object.fromEntries(options(o || '')), v = compile(x)(env), p = q.precision ? +q.precision : 2;
      const n = this.nombre(v, p, !!(q['fixed zerofill'] || q['zerofill'])), sep = q['1000 sep'];
      return sep ? n.replace(/^(-?)(\d{5,})/, (_, g, c) => g + c.replace(/\B(?=(\d{3})+$)/g, nu(String(sep)))) : n; // \num[1000 sep={\,}]{25118} : 25 118
    });
    /* Une commande que TeX connaît (\sqrt, \frac, \vec…) garde son nom ; ses arguments sont développés comme le reste. */
    for (let t = 0; t < 8 && /\\[A-Za-z]/.test(s); t++) {
      let change = false, r = '', i = 0, m;
      const nom = /\\([A-Za-z@]+)/g;
      while ((m = nom.exec(s))) {
        const n = m[1], f = env.lire('\\' + n), v = f ? undefined : env.lire(n);
        if (!f && v === undefined) continue;
        change = true; r += s.slice(i, m.index); i = nom.lastIndex;
        if (f) {
          const L = { s, i }; let l; try { l = arguments_(L, f.m, n); i = L.i; } catch { l = []; }
          r += developpe(f.v, l);
        } else r += typeof v === 'number' ? this.nombre(v) : v;
        nom.lastIndex = i;
      }
      if (!change) break;
      s = r + s.slice(i);
    }
    return s;
  }

  /** Calculs écrits dans une étiquette : \\pgfmathparse{…}\\pgfmathresult, \\ifnum … \\else … \\fi, \\the\\numexpr. */
  calculs(s, env) {
    const w = env.enfant(); let m;
    s = s.replace(/(?:\\the)?\\numexpr\s*([^\\{}]*(?:\\[A-Za-z]+[^\\{}]*)*?)\\relax/g, (_, x) => String(aPres(compile(x)(w), 0)));
    /* Dans l'ordre où l'auteur les écrit : un test peut dépendre du calcul qui le précède. */
    for (let i = 0; i < 100 && (m = /\\(?:(ifnum|ifodd|ifdim)|pgfmath(parse|setmacro|truncatemacro))(?![A-Za-z])\s*/.exec(s)); i++) {
      let k = m.index + m[0].length;
      if (m[1]) {
        const re = /\\(if[A-Za-z@]*|else|fi)(?![A-Za-z@])/g; re.lastIndex = k; let p = 0, sinon = -1, q; while ((q = re.exec(s))) { if (q[1] === 'fi') { if (!p) break; p--; } else if (q[1] === 'else') { if (!p) sinon = q.index; } else p++; }
        if (!q) break;
        const t = s.slice(k, q.index), c = m[1] === 'ifodd' ? /^(\\?\w+)\s*()()/.exec(t) : /^([^<>=]+)([<>=])\s*(-?[\d.]+(?:pt|cm)?|\\[A-Za-z]+(?:\s*(?:pt|cm)(?![A-Za-z]))?)\s*/.exec(t); if (!c) break;
        const v = c[2] ? compile(`(${c[1]})${c[2] === '=' ? '==' : c[2]}(${c[3]})`)(w) : Math.abs(entier(compile(c[1])(w))) % 2, d = k + c[0].length;
        s = s.slice(0, m.index) + (v ? s.slice(d, sinon < 0 ? q.index : sinon) : sinon < 0 ? '' : s.slice(sinon + 5, q.index).trimStart()) + s.slice(q.index + 3); continue;
      }
      let n = 'pgfmathresult'; if (m[2] !== 'parse') { const q = /^\{?\\([A-Za-z]+)\}?\s*/.exec(s.slice(k)); if (!q) break; n = q[1]; k += q[0].length; }
      if (s[k] !== '{') break; const f = groupe(s, k), x = compile(s.slice(k + 1, f))(w), v = m[2] === 'truncatemacro' && typeof x === 'number' ? entier(x) : x; w.v[n] = v;
      /* une même étiquette peut refaire un calcul : chaque résultat vaut jusqu'au suivant */
      const suite = s.slice(f + 1), j = suite.search(new RegExp(`\\\\pgfmath${n === 'pgfmathresult' ? 'parse' : m[2] + '\\s*\\{?\\\\' + n}(?![A-Za-z])`)), a = j < 0 ? suite : suite.slice(0, j); s = s.slice(0, m.index) + a.replace(new RegExp(`\\\\${n}(?![A-Za-z])`, 'g'), (_, i) => (typeof v !== 'number' ? v : /(?:printnumber(?:\s*\[[^\]]*\])?\s*\{|\\if(?:num|odd|dim)[^\\]*)$/.test(a.slice(0, i)) ? String(v) : this.nombre(v, 5))) + (j < 0 ? '' : suite.slice(j));
    }
    return [s, w];
  }
}
