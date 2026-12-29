/* Le texte d'une étiquette : variables remplacées, nombres mis en forme, calculs.
   Méthodes de l'interprète (voir interprete.js), `this` est l'interprète. */
import { compile, sansCsname } from './expression.js';
import { options, groupe } from './lecture.js';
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
  nombre(v, prec = 2) { if (!isFinite(v)) return v > 0 ? '+\\infty' : v < 0 ? '-\\infty' : '?'; const s = String(+(+v).toFixed(prec)); return (s === '-0' ? '0' : s).replace('.', '{,}'); }
  texte(s, env) {
    if (!s.includes('\\')) return s;
    if (s.includes('\\csname')) s = sansCsname(s, env);
    if (/\\(?:pgfmath(?:parse|setmacro|truncatemacro)|ifnum|ifodd|numexpr)(?![A-Za-z])/.test(s)) [s, env] = this.calculs(s, env);
    s = s.replace(/\\(?:pgfmathprintnumber|num)\s*(?:\[([^\]]*)\])?\s*\{([^{}]*)\}/g, (_, o, x) => {
      const q = Object.fromEntries(options(o || '')), v = compile(x)(env), p = q.precision ? +q.precision : 2;
      return q['fixed zerofill'] || q['zerofill'] ? v.toFixed(p).replace('.', '{,}') : this.nombre(v, p);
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
    s = s.replace(/(?:\\the)?\\numexpr\s*([^\\{}]*(?:\\[A-Za-z]+[^\\{}]*)*?)\\relax/g, (_, x) => String(Math.round(compile(x)(w))));
    /* Dans l'ordre où l'auteur les écrit : un test peut dépendre du calcul qui le précède. */
    for (let i = 0; i < 100 && (m = /\\(?:(ifnum|ifodd|ifdim)|pgfmath(parse|setmacro|truncatemacro))(?![A-Za-z])\s*/.exec(s)); i++) {
      let k = m.index + m[0].length;
      if (m[1]) {
        const re = /\\(if[A-Za-z@]*|else|fi)(?![A-Za-z@])/g; re.lastIndex = k; let p = 0, sinon = -1, q; while ((q = re.exec(s))) { if (q[1] === 'fi') { if (!p) break; p--; } else if (q[1] === 'else') { if (!p) sinon = q.index; } else p++; }
        if (!q) break;
        const t = s.slice(k, q.index), c = m[1] === 'ifodd' ? /^(\\?\w+)\s*()()/.exec(t) : /^([^<>=]+)([<>=])\s*(-?[\d.]+(?:pt|cm)?|\\[A-Za-z]+)\s*/.exec(t); if (!c) break;
        const v = c[2] ? compile(`(${c[1]})${c[2] === '=' ? '==' : c[2]}(${c[3]})`)(w) : Math.abs(compile(c[1])(w)) % 2, d = k + c[0].length;
        s = s.slice(0, m.index) + (v ? s.slice(d, sinon < 0 ? q.index : sinon) : sinon < 0 ? '' : s.slice(sinon + 5, q.index).trimStart()) + s.slice(q.index + 3); continue;
      }
      let n = 'pgfmathresult'; if (m[2] !== 'parse') { const q = /^\{?\\([A-Za-z]+)\}?\s*/.exec(s.slice(k)); if (!q) break; n = q[1]; k += q[0].length; }
      if (s[k] !== '{') break; const f = groupe(s, k), x = compile(s.slice(k + 1, f))(w), v = m[2] === 'truncatemacro' ? Math.trunc(x) : x; w.v[n] = v;
      /* une même étiquette peut refaire un calcul : chaque résultat vaut jusqu'au suivant */
      const suite = s.slice(f + 1), j = suite.search(new RegExp(`\\\\pgfmath${n === 'pgfmathresult' ? 'parse' : m[2] + '\\s*\\{?\\\\' + n}(?![A-Za-z])`)), a = j < 0 ? suite : suite.slice(0, j); s = s.slice(0, m.index) + a.replace(new RegExp(`\\\\${n}(?![A-Za-z])`, 'g'), (_, i) => (typeof v !== 'number' ? v : /(?:printnumber(?:\s*\[[^\]]*\])?\s*\{|\\if(?:num|odd|dim)[^\\]*)$/.test(a.slice(0, i)) ? String(v) : this.nombre(v, 5))) + (j < 0 ? '' : suite.slice(j));
    }
    return [s, w];
  }
}
