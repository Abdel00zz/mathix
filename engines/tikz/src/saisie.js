/* Écrire une réponse, sans navigateur : ce que l'élève tape, son écriture en LaTeX, et ce que l'auteur peut en lire.
   Un nombre simple se juge ici. Une formule passe par calcul.wasm (engines/rust/calcul/src/reponse.rs), sans arrondi. */
import { ErreurTikz } from './expression.js';
import { calculPret, juge } from './exact.js';

export const LONGUEUR = 28;
const LETTRES = 'abcdefghijklmnopqrstuvwxyz';
/** « K vaut {4x^2+9} », dans une condition : une erreur prévue par l'auteur devient la variable \Kvauta. */
export function condition(t, D) {
  return !t ? t : t.replace(/(^|[^\\A-Za-z])\\?([A-Za-z]+)\s+vaut\s*\{([^{}]*)\}/g, (_, a, n, e) => {
    const z = D.saisies.find(x => x.n === n); if (!z) throw new ErreurTikz(`« ${n} vaut {…} » : ajoutez « %! saisie ${n} = (0,0) ».`);
    let i = z.vaut.indexOf(e.trim()); if (i < 0) i = z.vaut.push(e.trim()) - 1; if (i > 25) throw new ErreurTikz(`saisie ${n} : 26 erreurs prévues au plus.`);
    return `${a}\\${n}vaut${LETTRES[i]}`;
  });
}

/* ---------- un nombre simple : 12, −3,5, 5/3 ---------- */
const pgcd = (a, b) => (b ? pgcd(b, a % b) : a);
const net = s => s.replace(/−/g, '-').replace(/\s/g, '');
function simple(s) {
  const m = /^(-?)(\d+(?:[.,]\d+)?)(?:\/(\d+(?:[.,]\d+)?))?$/.exec(net(s)); if (!m) return null;
  const [a, b] = [m[2], m[3] || '1'].map(x => +x.replace(',', '.')); if (!b) return null;
  return { v: ((m[1] ? -1 : 1) * a) / b, irr: Number.isInteger(a) && Number.isInteger(b) && (!m[3] || (b > 1 && pgcd(a, b) === 1)), ent: !/[.,]/.test(m[2] + b) };
}
const pareils = (a, b) => Math.abs(a - b) <= 1e-14 * Math.max(1, Math.abs(a), Math.abs(b));
/** Cette case demande-t-elle le calcul exact ? */
export const veutJuge = z => [z.attend, ...z.vaut].some(e => e && !simple(e));
const VIDE = { lisible: false, valeur: 0, juste: false, vaut: [], reduit: false, factorise: false, irreductible: false, scientifique: false };
const memo = new Map();
/** Le jugement d'une réponse. `attente` : la formule est lisible, mais le calcul n'est pas encore chargé. */
export function avis(z, s) {
  if (!net(s)) return VIDE;
  const q = simple(s);
  if (!veutJuge(z)) {
    if (!q) return VIDE;
    const comme = e => pareils(q.v, simple(e).v); return { ...VIDE, lisible: true, valeur: q.v, juste: !!z.attend && comme(z.attend), vaut: z.vaut.map(comme), reduit: q.irr || !/\//.test(s), irreductible: q.irr };
  }
  if (!calculPret()) return { ...VIDE, attente: true };
  const cle = [s, z.attend || '', ...z.vaut].join('\t'); let r = memo.get(cle);
  if (!r) { r = { ...VIDE, ...juge(net(s), z.attend || '', z.vaut) }; if (memo.size > 200) memo.clear(); memo.set(cle, r); }
  if (r.faute && /attendue/.test(r.faute)) throw new ErreurTikz(`saisie ${z.n} : ${r.faute}`);
  return r;
}
/** \K : la valeur ; \Kn : 1 si l'écriture est lisible ; \Kjuste, \Kreduit, \Kfactorise, \Kirreductible, \Kscientifique ; \Kvauta… */
export function calculsDe(z, ecrit) {
  const a = f => () => { const r = avis(z, ecrit()), x = f(r); return typeof x === 'boolean' ? +x : x ?? 0; }, C = { [z.n]: a(r => r.valeur), [`${z.n}n`]: a(r => r.lisible), [`${z.n}latex`]: () => enLatex(ecrit()) };
  for (const k of ['juste', 'reduit', 'factorise', 'irreductible', 'scientifique']) C[z.n + k] = a(r => r[k]);
  z.vaut.forEach((_, i) => { C[`${z.n}vaut${LETTRES[i]}`] = a(r => !!r.vaut[i]); });
  return C;
}

/* ---------- l'écriture ---------- */
/** Ce qui est tapé, en LaTeX, même au milieu de la frappe : « 5/ » montre une fraction à compléter. */
export function enLatex(s) {
  const c = [...net(s).replace(/sqrt/g, '√')], trou = '\\square '; let i = 0;
  const exposant = () => { let e = ''; if (c[i] === '-') e = c[i++]; if (c[i] === '(') { const q = groupe(); return e + (q[1] ?? q[0]); } while (/\d/.test(c[i] || '')) e += c[i++]; if (/^-?$/.test(e) && /[a-z]/i.test(c[i] || '')) e += c[i++]; return /^-?$/.test(e) ? e + trou : e; };
  const groupe = () => { i++; const t = suite(), ferme = c[i] === ')'; if (ferme) i++; return [`(${t}${ferme ? ')' : ''}`, ferme ? t : null]; };
  /* un morceau : nombre, lettre, parenthèse ou racine, avec son exposant ; g : le contenu d'une parenthèse seule */
  const morceau = () => {
    let t, g = null;
    if (/\d/.test(c[i])) { t = ''; while (/[\d.,]/.test(c[i] || '')) { t += /\d/.test(c[i]) ? c[i] : '{,}'; i++; } }
    else if (c[i] === '(') [t, g] = groupe();
    else if (c[i] === '√') { i++; t = `\\sqrt{${c[i] && !/[-+*/)^]/.test(c[i]) ? (([x, y]) => y ?? x)(morceau()) : trou}}`; }
    else t = c[i++];
    while (c[i] === '^' || c[i] === '²' || c[i] === '³') { g = null; const p = c[i++]; t += p === '^' ? `^{${exposant()}}` : `^${p === '²' ? 2 : 3}`; }
    return [t, g];
  };
  function suite() {
    const L = []; // [LaTeX, contenu d'une parenthèse seule] ou un signe
    while (i < c.length && c[i] !== ')') {
      const x = c[i];
      if (x === '+' || x === '-') { L.push(x); i++; }
      else if (x === '*' || x === '×') { L.push('\\times '); i++; }
      else if (x === '/') {
        i++; const h = []; while (L.length && Array.isArray(L.at(-1))) h.unshift(L.pop());
        const haut = h.length === 1 ? h[0][1] ?? h[0][0] : h.map(q => q[0]).join('') || trou; let bas = trou, signe = '';
        if (c[i] === '-') { signe = '-'; i++; } if (c[i] && !/[-+*/)^×]/.test(c[i])) { const q = morceau(); bas = q[1] ?? q[0]; }
        L.push([`\\dfrac{${haut}}{${signe}${bas}}`]);
      } else if (x === '^' || x === '²' || x === '³') { i++; L.push([x === '^' ? `{}^{${exposant()}}` : `{}^${x === '²' ? 2 : 3}`]); }
      else L.push(morceau());
    }
    return L.map(q => (Array.isArray(q) ? q[0] : q)).join('');
  }
  let r = suite(); while (i < c.length) { i++; r += `)${suite()}`; } return r;
}

/* ---------- le clavier ---------- */
/** Les touches utiles à cette case, et rien d'autre : un nombre demande des chiffres, une formule ajoute ses lettres. */
export function touchesDe(z) {
  const t = [z.attend || '', ...z.vaut].join(' ').replace(/\\?sqrt/g, '√'), lettres = [...new Set(t.match(/[a-z]/gi) || [])], P = [...lettres];
  if (/[²³^]/.test(t)) P.push(/10\s*\^|\^\s*\(?-|\^\s*[4-9a-z]/.test(t) ? '^' : '²');
  if (/[a-z(]/i.test(t)) P.push('+', '(', ')'); else if (/\+/.test(t)) P.push('+');
  if (/[*×]/.test(t)) P.push('×'); if (/√/.test(t)) P.push('√');
  return { plus: P, rangs: ['789', '456', '123'].map(x => [...x]) };
}
/** La réponse après une touche ; null si la touche ne change rien. */
export function frappe(s, k) {
  if (k === 'efface') return s ? s.slice(0, -1) : null;
  if (k === 'vide') return s ? '' : null;
  if (k === '−') k = '-'; if (k === '*') k = '×'; if (k === '.') k = ',';
  if (s.length >= LONGUEUR || !/^[\d,+\-/×^²³()√a-z]$/i.test(k)) return null;
  if (k === ',' && (/,\d*$/.test(s) || !/\d$/.test(s))) return /,\d*$/.test(s) ? null : `${s}0,`;
  if (k === '-' && /[+-]$/.test(s)) return null;
  if (/^[+/×^²³]$/.test(k) && (!s || /[+\-/×^(√,]$/.test(s)) && !(k === '+' && !s)) return null;
  return s + k;
}
