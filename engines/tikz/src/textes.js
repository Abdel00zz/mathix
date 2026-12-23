/* Le texte d'une étiquette : variables remplacées, nombres mis en forme, calculs.
   Méthodes de l'interprète (voir interprete.js), `this` est l'interprète. */
import { compile } from './expression.js';
import { options, groupe } from './lecture.js';

export class Textes {
  /* ---------- textes et macros ---------- */
  subst(s, env) {
    if (!s.includes('\\')) return s;
    return s.replace(/\\([A-Za-z]+)/g, (m, n) => { const v = env.lire(n); return v === undefined ? m : typeof v === 'number' ? String(+v.toFixed(8)) : v; });
  }
  nombre(v, prec = 2) { if (!isFinite(v)) return v > 0 ? '+\\infty' : v < 0 ? '-\\infty' : '?'; const s = String(+(+v).toFixed(prec)); return (s === '-0' ? '0' : s).replace('.', '{,}'); }
  texte(s, env) {
    if (!s.includes('\\')) return s;
    if (/\\(?:pgfmath(?:parse|setmacro|truncatemacro)|ifnum|ifodd|numexpr)(?![A-Za-z])/.test(s)) [s, env] = this.calculs(s, env);
    s = s.replace(/\\(?:pgfmathprintnumber|num)\s*(?:\[([^\]]*)\])?\s*\{([^{}]*)\}/g, (_, o, x) => {
      const q = Object.fromEntries(options(o || '')), v = compile(x)(env), p = q.precision ? +q.precision : 2;
      return q['fixed zerofill'] || q['zerofill'] ? v.toFixed(p).replace('.', '{,}') : this.nombre(v, p);
    });
    /* Une commande que TeX connaît (\sqrt, \frac, \vec…) garde son nom ; ses arguments sont développés comme le reste. */
    for (let t = 0; t < 8 && /\\[A-Za-z]/.test(s); t++) {
      let change = false, r = '', i = 0, m;
      const nom = /\\([A-Za-z]+)/g, groupe = /\s*\{([^{}]*)\}/y;
      while ((m = nom.exec(s))) {
        const n = m[1], f = env.lire('\\' + n), v = f ? undefined : env.lire(n);
        if (!f && v === undefined) continue;
        change = true; r += s.slice(i, m.index); i = nom.lastIndex;
        if (f) {
          const l = [];
          for (groupe.lastIndex = i; l.length < f.k;) { const g = groupe.exec(s); if (!g) break; l.push(g[1]); i = groupe.lastIndex; }
          r += f.v.replace(/#(\d)/g, (_, j) => l[j - 1] ?? '');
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
    for (let i = 0; i < 40 && (m = /\\(?:ifnum|ifodd)(?![A-Za-z])((?:(?!\\if(?:num|odd)|\\fi(?![A-Za-z]))[\s\S])*)\\fi(?![A-Za-z])/.exec(s)); i++) {
      const q = /^\\ifodd/.test(m[0]) ? /^\s*(\\?\w+)\s*()()/.exec(m[1]) : /^([^<>=]+)([<>=])\s*(-?[\d.]+|\\[A-Za-z]+)\s*/.exec(m[1]); if (!q) break;
      const [oui, non = ''] = m[1].slice(q[0].length).split(/\\else(?![A-Za-z])/), v = q[2] ? compile(`(${q[1]})${q[2] === '=' ? '==' : q[2]}(${q[3]})`)(w) : Math.abs(compile(q[1])(w)) % 2; s = s.slice(0, m.index) + (v ? oui : non) + s.slice(m.index + m[0].length);
    }
    for (let i = 0; i < 60 && (m = /\\pgfmath(parse|setmacro|truncatemacro)\s*/.exec(s)); i++) {
      let k = m.index + m[0].length, n = 'pgfmathresult'; if (m[1] !== 'parse') { const q = /^\{?\\([A-Za-z]+)\}?\s*/.exec(s.slice(k)); if (!q) break; n = q[1]; k += q[0].length; }
      if (s[k] !== '{') break; const f = groupe(s, k), x = compile(s.slice(k + 1, f))(w), v = m[1] === 'truncatemacro' ? Math.trunc(x) : x; w.v[n] = v;
      /* une même étiquette peut refaire un calcul : chaque résultat vaut jusqu'au suivant */
      const suite = s.slice(f + 1), j = suite.search(new RegExp(`\\\\pgfmath${n === 'pgfmathresult' ? 'parse' : m[1] + '\\s*\\{?\\\\' + n}(?![A-Za-z])`)), a = j < 0 ? suite : suite.slice(0, j); s = s.slice(0, m.index) + a.replace(new RegExp(`\\\\${n}(?![A-Za-z])`, 'g'), (_, i) => (typeof v !== 'number' ? v : /(?:printnumber(?:\s*\[[^\]]*\])?\s*\{)$/.test(a.slice(0, i)) ? String(v) : this.nombre(v, 5))) + (j < 0 ? '' : suite.slice(j));
    }
    return [s, w];
  }
}
