/* Les options de TikZ : longueurs, styles nommés, couleurs, clés, pointes de flèches.
   Méthodes de l'interprète (voir interprete.js), `this` est l'interprète. */
import { PT, ID, ap, comp, inv, rot, tr, metre, vue3d } from './geometrie.js';
import { possede, EPAISSEURS, TIRETS, POSITIONS, SUR, FORMES, MUETTES, TRACES, STYLE, Env, memoF } from './etat.js';
import { Chemin } from './chemin.js';
import { borne01 } from './animation.js';
import { compile, porteUnite, ErreurTikz } from './expression.js';
import { chemin, options, coupe, nu, groupe, coordonnee, nomCle, suite, CAPS } from './lecture.js';
import { arguments_, developpe, motif, simple } from './macros.js';
import { SYMBOLES, regleCircuit } from './circuits.js';

export class Styles {
  /* ---------- longueurs ---------- */
  lireCoord(s) { return coordonnee(s); }
  num(x, env) { return compile(x === true ? '1' : x)(env); }
  /** Longueur en cm ; sans unité, elle est multipliée par def (en cm). */
  lon(x, env, def = 1) { const v = compile(x)(env); return porteUnite(x, env) ? v : v * def; }
  /** Longueur en pixels. Les pt suivent la taille du texte, les cm suivent la figure. */
  lpx(x, env) {
    if (x === true) return 0;
    const v = compile(x)(env);
    if (/cm|mm|\bin\b/.test(x) && porteUnite(x, env)) return v * this.k;
    return (porteUnite(x, env) ? v / PT : v) * this.px;
  }

  /* ---------- styles ---------- */
  definis(brut, env) {
    let dossier = '';
    for (const [k0, x] of options(brut)) {
      const k = dossier + this.subst(k0, env).replace(/\/\.(?:expanded|expand once|expand twice)$/, '');
      if (k.endsWith('/.cd')) { dossier = k.slice(0, -3).replace(/^\/?tikz\//, ''); continue; }
      const m = /^(.*?)\/\.(default|initial|pic|(append |prefix |add |)(style|code)( \d+ args| n args| args|))$/.exec(k);
      const g = !m && /^(.*?)\/\.(get|is if|code n args)$/.exec(k);
      if (g && g[2] === 'get') { const v = env.lire(nomCle(g[1])), n = String(x).trim().slice(1); if (v !== undefined) this.ecrisVar(env, n, v); continue; }
      if (g && g[2] === 'is if') { this.ecrisVar(env, '/' + g[1].trim().replace(/^\/?tikz\//, ''), `§si if${String(x).trim()}`); continue; } /* « numéros/.is if=avecnumeros » : l'option allume ou éteint \ifavecnumeros */
      if (!m && /\/\.is choice$/.test(k)) { this.ecrisVar(env, '/' + k.slice(0, -11).trim().replace(/^\/?tikz\//, ''), '§choix'); continue; } /* « sens/.is choice » : « sens=gauche » applique le style « sens/gauche » */
      if (!m) { if (/\/\./.test(k)) { if (!/\/\.(?:is (?:if|choice|family)|store in|estore in|unknown|search also|forward to|value required|value forbidden)$/.test(k)) this.ignores.add(k); continue; } this.ecrisVar(env, '/§defaut', ((env.lire('/§defaut') || '') + ',' + k + (x === true ? '' : `={${x}}`)).replace(/^,/, '')); continue; }
      const quoi = m[4], [M, corps] = quoi ? this.patron(m[5].trim(), x === true ? '' : x) : [null, x];
      if (/^\/?(?:tikz\/)?pics\//.test(m[1]) && x !== true) {
        const n = '/' + m[1].trim().replace(/^.*pics\//, '') + '§pic', p = quoi === 'style' && options(corps).filter(z => /^(?:(?:back|fore)ground )?code$/.test(z[0])).sort((a, b) => (a[0][0] === 'b' ? -1 : b[0][0] === 'b' ? 1 : a[0][0] === 'f' ? 1 : b[0][0] === 'f' ? -1 : 0)).map(z => z[1]).join(' ');
        if (m[2] === 'default') this.ecrisVar(env, n + '§d', x); else if (p) { this.ecrisVar(env, n, p); this.ecrisVar(env, n + '§m', M); }
        continue;
      }
      if (m[2] === 'initial') { this.ecrisVar(env, nomCle(m[1]), x === true ? '' : this.reduit(x, env)); continue; }
      const nom = '/' + m[1].trim().replace(/^\/?(tikz|pgfplots|pgf)\//, '');
      if (m[2] === 'default') { this.ecrisVar(env, nom + '§d', x); continue; }
      if (m[2] === 'pic') { this.ecrisVar(env, nom + '§pic', x); this.ecrisVar(env, nom + '§pic§m', undefined); continue; }
      /* .code : seuls les réglages qu'il transmet concernent le dessin */
      const v = quoi === 'code' ? [...corps.matchAll(/\\(?:pgfkeysalso|tikzset|pgfkeys)\s*\{/g)].map(q => { const d = q.index + q[0].length - 1; return corps.slice(d + 1, groupe(corps, d)); }).join(',') : corps, avant = env.lire(nom) || '';
      if (quoi === 'code') this.ecrisVar(env, '§code' + nom, !v && corps.trim() ? { corps, M } : undefined); /* un .code qui dessine s'exécute là où la clé est posée */
      if (quoi === 'code' && !v && corps.trim()) continue;
      this.ecrisVar(env, nom, m[3][0] === 'a' && avant ? `${avant},${v}` : m[3][0] === 'p' && avant ? `${v},${avant}` : v);
      if (M || env.lire(nom + '§m')) this.ecrisVar(env, nom + '§m', M || undefined);
    }
  }
  /** « 2 args », « n args={3}{…} », « args={#1 et #2}{…} » → [forme des arguments, corps]. */
  patron(quoi, x) {
    if (!quoi) return [null, x];
    const L = []; for (let i = 0; i < x.length && L.length < 2;) { if (x[i] !== '{') { i++; continue; } const f = groupe(x, i); L.push(x.slice(i + 1, f)); i = f + 1; }
    if (/^\d/.test(quoi)) return [simple(parseInt(quoi, 10)), x];
    return quoi[0] === 'n' ? [simple(+L[0]), L[1] ?? ''] : [motif(L[0] || '#1'), L[1] ?? ''];
  }
  /** Le corps d'un style ou d'un dessin, arguments en place. */
  rempli(corps, M, x, nom) { if (!corps.includes('#')) return corps; return M ? developpe(corps, arguments_({ s: x, i: 0 }, M.l.length ? { ...M, l: M.l.map((z, i) => (i === M.l.length - 1 && z.fin === '' && M.l.length > 1 && M.l[0].fin ? { reste: 1 } : z)) } : M, nom)) : developpe(corps, [x]); }
  couleur(x, env) {
    let s = x.includes('\\') ? this.subst(x, env) : x;
    if (/\\[A-Za-z]/.test(s)) s = this.texte(s, env).replace(/\{,\}/g, '.').trim(); /* \getcol{3}, \ifodd … \fi */
    return this.pal.couleur(s);
  }
  /** Applique une liste d'options à l'état e et renvoie un nouvel état. */
  applique(brut, e, env, noeud = false) {
    const r = { ...e, s: { ...e.s }, n: noeud ? {} : { ...e.n } };
    this.pose_(brut, r, env, noeud, 0);
    return r;
  }
  pose_(brut, r, env, noeud, prof) {
    if (!brut) return;
    if (prof > 12) throw new ErreurTikz('Styles imbriqués sans fin.');
    let dossier = '';
    for (let [k, x] of options(brut)) {
      if (/^(?:\/?pgfplots\/)?error bars\//.test(k)) { r.n['error bars/.cd'] = true; if (k.endsWith('/.cd')) continue; k = k.replace(/^.*error bars\//, ''); } /* « error bars/.cd, y dir=both » ou « error bars/y dir=both » */
      if (k.endsWith('/.cd')) { dossier = k.slice(0, -3).replace(/^\/?tikz\//, ''); continue; }
      if (dossier || k.includes('/')) { const c = nomCle(dossier + k); if (env.lire(c) !== undefined) { this.ecrisVar(env, c, x === true ? '' : this.reduit(x, env)); continue; } if (dossier) k = dossier + k; }
      if (!/\/\./.test(k) && /\\if(?:num|odd|dim|x)(?![A-Za-z])/.test(k + x)) { const t = this.calculs(x === true ? k : `${k}={${x}}`, env)[0]; if (t !== (x === true ? k : `${k}={${x}}`)) { this.pose_(t, r, env, noeud, prof + 1); continue; } }
      if (k.includes('\\')) { const t = this.subst(k, env); if (t !== k) { this.pose_(x === true ? t : `${t}={${x}}`, r, env, noeud, prof + 1); continue; } }
      this.option(k, x, r, env, noeud, prof);
    }
  }
  option(k, x, r, env, noeud, prof) {
    const s = r.s, n = r.n, V = () => this.num(x, env);
    if (k.startsWith('/tikz/')) k = k.slice(6);
    const st = env.lire('/' + k);
    if (st === '§choix') { this.pose_(`${k}/${x === true ? 'true' : String(x).trim()}`, r, env, noeud, prof + 1); return; }
    if (typeof st === 'string' && st.startsWith('§si ')) { this.ecrisVar(env, st.slice(4), x === true || String(x).trim() === 'true' ? 1 : 0); return; }
    const cd = env.lire('§code/' + k); if (cd) { const v = x === true ? env.lire('/' + k + '§d') || '' : x, t = suite(this.rempli(cd.corps, cd.M, String(v), k)), q = this.isole(() => this.bloc(t, { ...r, n: {} }, env)); if (this.enTete) this.enTete.push(q); return; }
    if (st !== undefined) { const v = x === true ? env.lire('/' + k + '§d') || '' : x; this.pose_(this.rempli(st, env.lire('/' + k + '§m'), String(v), k), r, env, noeud, prof + 1); return; }
    if (x === true) {
      if (k === 'tdplot_screen_coords') { r.x = [1, 0]; r.y = [0, 1]; r.z = [0, 0]; r.m = ID; return; }
      if (k === 'on background layer') { s.calque = 'background'; return; }
      if (possede(EPAISSEURS, k)) { s.ep = EPAISSEURS[k]; return; }
      if (possede(TIRETS, k)) { s.tir = TIRETS[k]; return; }
      if (possede(SUR, k)) { n.t = SUR[k]; return; }
      if (k[0] === '"') { const f = k.lastIndexOf('"'); n.lib = k.slice(1, f); n.libs = [...(n.libs || []), [n.lib, k.slice(f + 1).trim()]]; const q = k.slice(f + 1).trim(); if (q) n.libo = q[0] === '{' ? nu(q) : q.replace(/^'/, 'swap,'); return; }
      if (k !== '-' ? /^[^"]*-[^"]*$/.test(k) && /[<>|]|Stealth|Latex|To\b|Bar|stealth|latex|Triangle|Circle|Hooks|Implies|\bto\b|^-?o$|-o$/.test(k) : true) { const f = this.fleches(k, s); if (f) { s.fl = f[0] || f[1] ? f : null; return; } }
      if (k === 'concept color' || TRACES.has(k)) { if (TRACES.has(k)) n[k] = true; return; }
      const c = this.couleur(k, env);
      if (c) { if (s.trait && s.trait !== 'none') s.trait = c; if (s.fond) s.fond = c; s.col = c; s.txt = c; return; }
    }
    if (possede(POSITIONS, k)) { n.pos = k; n.anc = null; n.de = null; if (x === true) n.dist = 0; else { const m = /^([\s\S]*?)\s*of\s+([\s\S]+)$/.exec(x); if (m) { n.de = this.subst(m[2].replace(/^\(|\)$/g, ''), env).trim(); const q = m[1].trim().split(/\s+and\s+/); n.dist = q[0] ? this.lpx(q[0], env) : (r.nd ?? this.k); n.dist2 = q[1] ? this.lpx(q[1], env) : q[0] ? null : r.ndX; } else { const q = x.split(/\s+and\s+/); n.dist = this.lpx(q[0], env); n.dist2 = q[1] ? this.lpx(q[1], env) : null; } } return; }
    if (FORMES.has(k) && x === true) { n.forme = k; return; }
    if (noeud && (x === true ? possede(SYMBOLES, k) : k === 'shape' && possede(SYMBOLES, x) && !FORMES.has(x))) { n.symbole = x === true ? k : x; return; }
    if (/^(?:american|european|cute|RP|EF|straight)/.test(k) && (regleCircuit(this, env, k, x) || /(?:voltage|current)s?$/.test(k))) return;
    if (n.symbole) { if (k === 'noinv input up') { n.entreeHaute = true; return; } if (k === 'xscale' || k === 'yscale') { const v = V(), m = n.miroir || [1, 1]; n.miroir = k[0] === 'x' ? [v, m[1]] : [m[0], v]; return; } if (/^(?:number inputs|bodydiode|noinv input down)$/.test(k)) return; }
    switch (k) {
      case 'color': { const c = this.couleur(x, env); if (c) this.option(this.subst(x, env), true, r, env, noeud, prof); else this.ignores.add(`color=${x}`); return; }
      case 'draw': s.trait = x === true || x === '' ? s.col : x === 'none' ? 'none' : this.couleur(x, env) || (this.ignores.add(`draw=${x}`), s.col); return;
      case 'fill': if (x === 'concept color') { s.fond = r.cc || s.col; return; } s.fond = x === true || x === '.' ? s.col : x === 'none' ? null : this.couleur(x, env) || (this.ignores.add(`fill=${x}`), s.col); if (x === 'none') { s.motif = null; s.g2 = null; } return;
      case 'text': s.txt = this.couleur(x, env); return;
      case 'opacity': s.op = V(); return;
      /* gestes d'animation : la valeur va de 0 (absent) à 1 (en place) */
      case 'trace': { const q = coupe(x === true ? '1' : x, ':').map(z => this.num(nu(z.trim()), env)); s.an = { ...s.an, tr: q.length > 1 ? [q[0], q[1]] : [0, q[0]] }; return; }
      case 'ecris': case 'pousse': case 'monte': case 'pulse': case 'cerne': case 'flash': case 'souligne': case 'secoue': s.an = { ...s.an, [k]: V() || 0 }; return;
      case 'vient': { const q = coupe(x === true ? '' : x, ':'), t = q[0].trim(); if (q.length < 2 || t[0] !== '(') throw new ErreurTikz('vient attend « {(x,y):avancement} »'); s.an = { ...s.an, vient: { p: this.coord(coordonnee(t.slice(1, -1)), { ...r, n: {} }, env).p, u: this.num(nu(q.slice(1).join(':').trim()), env) || 0 } }; return; }
      case 'passe': { const u = V() || 0; s.an = { ...s.an, tr: [1.3 * u - 0.3, 1.3 * u] }; return; } /* un éclair parcourt le trait */
      case 'devient': case 'suit': case 'deforme': case 'zoom': { /* « {objet:avancement} » */
        const q = coupe(x === true ? '' : x, ':'), objet = nu(q.slice(0, -1).join(':')), u = q.length > 1 ? this.num(nu(q.at(-1)), env) || 0 : 0; if (!objet) throw new ErreurTikz(`${k} attend « {…:avancement} »`);
        if (k === 'zoom') { const p = this.coord(coordonnee(objet.replace(/^\(|\)$/g, '')), r, env).p, l = ap(inv(r.m), p); r.m = comp(comp(comp(r.m, tr(l[0], l[1])), [u, 0, 0, u, 0, 0]), tr(-l[0], -l[1])); return; }
        if (k === 'deforme') { const f = coupe(objet, ',').map(nu); if (f.length !== 2) throw new ErreurTikz('deforme attend « {x\' , y\' : avancement} »'); const B = comp(r.m, [r.x[0], r.x[1], r.y[0], r.y[1], 0, 0]); s.an = { ...s.an, def: { X: compile(f[0]), Y: compile(f[1]), u, B, I: inv(B), env: env.enfant() } }; return; }
        if (k === 'devient' && noeud) { s.an = { ...s.an, dev: { tx: this.texte(objet, env), u: borne01(u) } }; return; }
        const C = new Chemin(this, { ...r, n: {}, s: { ...STYLE, col: s.col } }, env, 'path'); C.execute(chemin(objet), env); const S = C.S.filter(z => z.g.length); if (!S.length) throw new ErreurTikz(`${k} : chemin vide`);
        if (k === 'devient') s.an = { ...s.an, dev: { S, u: borne01(u) } }; else { const L = this.aplatit(S)[0], M = metre(L), p = M.en(borne01(u) * M.total).p, xs = L.map(z => z[0] - L[0][0]), ys = L.map(z => z[1] - L[0][1]); s.an = { ...s.an, suit: { d: [p[0] - L[0][0], p[1] - L[0][1]], b: [Math.min(...xs), Math.min(...ys), Math.max(...xs), Math.max(...ys)] } }; }
        return;
      }
      /* l'objet dessiné devient une zone à toucher ou une tuile à glisser (figure/objets.js) */
      case 'touche': case 'tuile': case 'cible': case 'saisie': {
        const q = coupe(x === true ? '' : String(x), ':'), nom = this.subst(nu(q[0]), env).trim().replace(/^\\/, '');
        if (!/^[A-Za-z]+$/.test(nom)) throw new ErreurTikz(`${k} attend un nom : « ${k}=a »`);
        s.prise = { genre: k, n: nom, i: q.length > 1 ? Math.round(this.num(nu(q[1]), env)) : null, ligne: this.ligne }; return;
      }
      case 'fill opacity': s.of = V(); return;
      case 'draw opacity': s.od = V(); return;
      case 'text opacity': s.ot = V(); return;
      case 'transparent': s.op = 0; return;
      case 'semitransparent': s.op = 0.5; return;
      case 'nearly transparent': s.op = 0.25; return;
      case 'nearly opaque': s.op = 0.75; return;
      case 'opaque': s.op = 1; return;
      /* bibliothèques : automates, chaînes, bulles, ombres, cartes mentales */
      case 'auto': n.auto = x === 'right' ? -1 : 1; return;
      case 'swap': n.swap = true; return;
      case 'initial': case 'initial above': case 'initial below': case 'initial left': case 'initial right': n.initial = k.slice(8) || (x === true ? 'left' : x); return;
      case 'initial text': n.initTexte = x === true ? '' : x; return;
      case 'initial where': case 'initial distance': if (k === 'initial where') n.initial = x; return;
      case 'drop shadow': case 'circular drop shadow': case 'circular glow': case 'blur shadow': case 'copy shadow': case 'double copy shadow': case 'general shadow': n.ombre = `genre=${k}${x === true ? '' : ',' + x}`; return;
      case 'rectangle callout': case 'ellipse callout': case 'cloud callout': n.forme = k[0] === 'r' ? 'rectangle' : 'ellipse'; n.bulle = n.bulle || { r: [1, 0.6] }; return;
      case 'callout absolute pointer': n.bulle = { a: this.coord(coordonnee(nu(x).replace(/^\(|\)$/g, '')), { ...r, n: {} }, env).p }; return;
      case 'callout relative pointer': n.bulle = { r: this.coord(coordonnee(nu(x).replace(/^\(|\)$/g, '')), { ...r, m: ID, n: {} }, env).p }; return;
      case 'callout pointer width': case 'callout pointer arc': case 'callout pointer segments': return;
      case 'rectangle split': case 'circle split': n.parts = { rond: k[0] === 'c', h: n.parts && n.parts.h }; n.forme = k[0] === 'c' ? 'circle' : 'rectangle'; return;
      case 'rectangle split parts': case 'rectangle split draw splits': case 'rectangle split part align': case 'rectangle split part fill': n.parts = n.parts || {}; if (k.endsWith('fill')) n.parts.f = x; return;
      case 'rectangle split horizontal': n.parts = { ...n.parts, h: true }; return;
      case 'left delimiter': n.dg = x; return;
      case 'right delimiter': n.dd = x; return;
      case 'start chain': { const m = /^(\w+)?\s*(?:going\s+(.+))?$/.exec(x === true ? '' : x.trim()) || []; this.ecrisVar(env, '§chaine', { nom: m[1] && m[1] !== 'going' ? m[1] : 'chain', dir: (m[2] || (/^going\s/.test(x) ? x.slice(6) : 'right')).trim(), n: 0, av: null }); return; }
      case 'on chain': n.chaine = x === true ? true : x.replace(/^.*going\s+/, ''); return;
      case 'join': n.joint = x === true ? '' : x; return;
      case 'mindmap': r.ld = 3.1; r.sd = 60; r.carte = true; r.cc = r.cc || this.pal.couleur('blue'); return;
      case 'concept color': { const c = this.couleur(x, env); if (c) r.cc = c; return; }
      case 'grow cyclic': r.cy = { a: 90, s: null, p: 1 }; return;
      case 'clockwise from': r.cy = { a: V(), s: (r.cy && r.cy.s) || r.sa || null, p: -1 }; return;
      case 'counterclockwise from': r.cy = { a: V(), s: (r.cy && r.cy.s) || r.sa || null, p: 1 }; return;
      case 'sibling angle': r.sa = V(); if (r.cy) r.cy = { ...r.cy, s: r.sa }; return;
      case 'spy using outlines': case 'spy using overlays': case 'spy scope': r.loupe = x === true ? '' : x; return;
      case 'l-system': case 'lindenmayer system': r.lsys = (r.lsys ? r.lsys + ',' : '') + x; return;
      case 'line width': { const v = V(); s.ep = porteUnite(x, env) ? v / PT : v; return; }
      case 'dash pattern': { const l = []; const re = /(on|off)\s+([^\s]+(?:\s*(?:pt|cm|mm))?)/g; let m; while ((m = re.exec(x))) { const v = compile(m[2])(env); l.push(porteUnite(m[2], env) ? v / PT : v); } s.tir = l.length ? l : null; return; }
      case 'line cap': case 'cap': s.cap = x === 'rect' ? 'square' : x; return;
      case 'line join': s.join = x; return;
      case 'miter limit': s.ml = Math.max(1, V()); return;
      case 'rounded corners': s.rc = x === true ? 4 * this.px : this.lpx(x, env); return;
      case 'sharp corners': s.rc = 0; return;
      case 'pattern': s.motif = x === true ? s.motif : this.subst(x, env); return;
      case 'pattern color': s.mcol = this.couleur(x, env); return;
      case 'left color': case 'top color': case 'inner color': s.gs = null; s.g1 = this.couleur(x, env); s.gd = k[0]; s.ga = 0; s.g2 = s.g2 || this.pal.couleur('white'); return;
      case 'right color': case 'bottom color': case 'outer color': s.gs = null; s.g2 = this.couleur(x, env); s.g1 = s.g1 || this.pal.couleur('white'); s.ga = 0; s.gd = k[0] === 'r' ? 'l' : k[0] === 'b' ? 't' : s.gd === 'b!' ? 'b!' : 'i'; return;
      case 'middle color': s.gm = this.couleur(x, env); return;
      case 'ball color': { const t = this.pal.boule(this.subst(x, env)); if (!t) { this.ignores.add(`ball color=${x}`); return; } [s.g1, s.gm, s.g2] = t; s.gs = null; s.gd = 'b!'; return; }
      case 'shading': { if (x === 'ball') { this.option('ball color', 'blue', r, env, noeud, prof); return; } const q = env.lire('§nuance ' + x); if (q && q.l.length) { const a = q.l[0][0], b = q.l.at(-1)[0] - a || 1, T = q.l.map(([t, c]) => [(t - a) / b, this.couleur(c, env) || this.pal.couleur('gray')]); s.gs = q.genre === 'v' ? T.map(([t, c]) => [1 - t, c]).reverse() : T; s.gd = q.genre === 'h' ? 'l' : q.genre === 'v' ? 't' : 'i'; s.g1 = s.gs[0][1]; s.g2 = s.gs.at(-1)[1]; } return; }
      case 'shading angle': s.ga = V() - (s.gd === 'l' ? 90 : 0); return; /* compté depuis « top color » : « left color » est à 90° */
      /* bibliothèque fadings (voir fondus.js) */
      case 'path fading': s.fad = x === 'none' ? null : { ...s.fad, nom: x === true ? s.fad?.nom : this.subst(x, env).trim() }; return;
      case 'scope fading': r.fads = x === 'none' ? null : { ...s.fad, nom: this.subst(x, env).trim() }; return;
      case 'fit fading': s.fad = { ...s.fad, libre: x === 'false' }; if (r.fads) r.fads = { ...r.fads, libre: x === 'false' }; return;
      case 'fading angle': case 'fading transform': { const m = this.applique(k === 'fading angle' ? `rotate=${x}` : x, { ...r, m: ID, x: [1, 0], y: [0, 1], n: {} }, env).m; s.fad = { ...s.fad, m }; if (r.fads) r.fads = { ...r.fads, m }; return; }
      case 'transform canvas': if (!noeud) this.pose_(x, r, env, noeud, prof + 1); return;
      case 'double': s.dbl = { c: x === true ? this.pal.couleur('white') : this.couleur(x, env), d: s.dbl ? s.dbl.d : 0.6 }; return;
      case 'double distance': s.dbl = { c: s.dbl ? s.dbl.c : this.pal.couleur('white'), d: this.lon(x, env, PT) / PT }; return;
      case 'even odd rule': s.er = 1; return;
      case 'nonzero rule': s.er = 0; return;
      case 'shorten >': s.sd = this.lpx(x, env); return;
      case 'shorten <': s.sg = this.lpx(x, env); return;
      case '>': { const f = this.fleches('-' + (x.includes('[') ? `{${x}}` : x), s); s.defFl = (f && f[1]) || s.defFl; return; }
      case 'arrows': { const f = this.fleches(x, s); if (f) s.fl = f; return; }
      /* transformations */
      case 'scale': { const v = V(); if (noeud) n.ech = (n.ech || 1) * v; else r.m = comp(r.m, [v, 0, 0, v, 0, 0]); return; }
      case 'xscale': r.m = comp(r.m, [V(), 0, 0, 1, 0, 0]); return;
      case 'yscale': r.m = comp(r.m, [1, 0, 0, V(), 0, 0]); return;
      case 'xslant': r.m = comp(r.m, [1, 0, V(), 1, 0, 0]); return;
      case 'yslant': r.m = comp(r.m, [1, V(), 0, 1, 0, 0]); return;
      case 'rotate': if (noeud) n.rot = V(); else r.m = comp(r.m, rot(V())); return;
      case 'shift': { const c = this.coord(coordonnee(x.trim()[0] === '(' ? x.trim().slice(1, -1) : x), { ...r, m: ID }, env).p; if (noeud) n.dec = c; else r.m = comp(r.m, tr(c[0], c[1])); return; }
      case 'xshift': { const v = this.lon(x, env, PT); if (noeud) n.dec = [(n.dec ? n.dec[0] : 0) + v, n.dec ? n.dec[1] : 0]; else r.m = comp(r.m, tr(v, 0)); return; }
      case 'yshift': { const v = this.lon(x, env, PT); if (noeud) n.dec = [n.dec ? n.dec[0] : 0, (n.dec ? n.dec[1] : 0) + v]; else r.m = comp(r.m, tr(0, v)); return; }
      case 'rotate around': { const i = coupe(x, ':'), p = this.coord(coordonnee(i.slice(1).join(':').trim().slice(1, -1)), { ...r, m: ID }, env).p; r.m = comp(comp(comp(r.m, tr(p[0], p[1])), rot(this.num(i[0], env))), tr(-p[0], -p[1])); return; }
      case 'cm': { const q = coupe(x, ','), v = q.slice(0, 4).map(z => this.num(nu(z), env)), p = this.coord(coordonnee(q.slice(4).join(',').trim().slice(1, -1)), { ...r, m: ID }, env).p; r.m = comp(r.m, [v[0], v[1], v[2], v[3], p[0], p[1]]); return; }
      case 'reset cm': r.m = ID; return;
      case 'transform shape': r.forme = true; return;
      case 'x': case 'y': case 'z': {
        const t = x.trim();
        if (t[0] === '(' && coupe(t.slice(1, -1), ',').length !== 2) { const p = this.coord(coordonnee(t.slice(1, -1)), { ...this.e0, m: ID }, env).p; r[k] = p; } /* x={(90:1)}, x={(image.south east)} */ else if (t[0] === '(') { const q = coupe(t.slice(1, -1), ','); r[k] = [this.lon(nu(q[0]), env), this.lon(nu(q[1]), env)]; } else { const v = this.lon(t, env); r[k] = k === 'x' ? [v, 0] : k === 'y' ? [0, v] : [v, v]; }
        return;
      }
      // Rotation directe autour d'un axe de l'espace, l'origine restant en place.
      case 'rotate around x': case 'rotate around y': case 'rotate around z': {
        const a = V() * Math.PI / 180, c = Math.cos(a), i = Math.sin(a), [u, v] = { x: ['y', 'z'], y: ['z', 'x'], z: ['x', 'y'] }[k.at(-1)], p = r[u], q = r[v], t = Array.from(p, (_, j) => j);
        r[u] = t.map(j => c * p[j] + i * q[j]); r[v] = t.map(j => c * q[j] - i * p[j]); return;
      }
      case '3d view': { const q = x === true ? [-30, 15] : (x[0] === '{' ? [nu(x.slice(0, groupe(x, 0) + 1)), nu(x.slice(groupe(x, 0) + 1))] : x.split(/\}\s*\{/).map(z => z.replace(/[{}]/g, ''))).map(z => this.num(z, env)); vue3d(r, q[0], q[1]); return; }
      case 'isometric view': vue3d(r, -45, 35.26); return;
      /* nœuds */
      case 'anchor': { const q = /^\s*\\ctikzgetanchor\s*\{([^{}]*)\}\s*\{([^{}]*)\}/.exec(x); n.anc = q ? String(this.lisPoint(`${this.subst(q[1], env).trim()}-${q[2].trim()}`)?.cote ?? 'center') : this.subst(x, env); n.pos = null; return; }
      case 'centered': n.pos = null; n.anc = null; return;
      case 'pos': n.t = V(); return;
      case 'sloped': n.inc = true; return;
      case 'shape': n.forme = x; return;
      case 'aspect': n.aspect = V(); return;
      case 'shape border rotate': n.rotForme = V(); return;
      case 'isosceles triangle apex angle': n.sommet = V(); return;
      case 'trapezium left angle': n.gauche = V(); return;
      case 'signal to': n.signalVers = x; return;
      case 'signal from': n.signalDe = x; return;
      case 'signal pointer angle': n.signalAngle = V(); return;
      case 'trapezium right angle': n.droite = V(); return;
      case 'trapezium stretches': n.etire = x !== 'false'; return;
      case 'cloud puffs': n.ondes = V(); return;
      case 'cloud puff arc': n.arcNuage = V(); return;
      case 'cylinder uses custom fill': n.cylPerso = x !== 'false'; return;
      case 'cylinder body fill': n.cylCorps = this.couleur(x, env); return;
      case 'cylinder end fill': n.cylBase = this.couleur(x, env); return;
      case 'regular polygon sides': case 'star points': n.cotes = V(); return;
      case 'inner sep': n.sx = n.sy = this.lpx(x, env); return;
      case 'inner xsep': n.sx = this.lpx(x, env); return;
      case 'inner ysep': n.sy = this.lpx(x, env); return;
      case 'outer sep': n.out = this.lpx(x, env); return;
      case 'minimum size': if (x === '\\mtconcept') { const m = [0, 62, 46, 34][Math.min(3, (r.niv || 0) + 1)] * this.px; n.minw = n.minh = m; return; } n.minw = n.minh = this.lpx(x, env); return;
      case 'minimum width': n.minw = this.lpx(x, env); return;
      case 'minimum height': n.minh = this.lpx(x, env); return;
      case 'text width': if (String(x).trim()) n.tw = this.lpx(x, env); return;
      case 'right of': case 'left of': case 'above of': case 'below of': case 'above left of': case 'above right of': case 'below left of': case 'below right of': n.deCentre = [k.slice(0, -3), this.subst(x, env)]; return; // ancienne écriture : de centre à centre, à « node distance »
      case 'align': n.al = x.replace('flush ', ''); return;
      case 'font': case 'node font': r.police = x; return;
      case 'label': case 'pin': (n.labs = n.labs || []).push(x); return;
      case 'fit': n.fit = x; return;
      case 'at': n.at = x; return;
      case 'name': n.nom = this.subst(x, env); return;
      case 'alias': n.alias = this.subst(x, env); return;
      case 'on grid': r.surGrille = x !== 'false'; return;
      case 'node distance': {
        const [y, x2] = x.split(/\s+and\s+/);
        r.nd = this.lpx(y, env);
        r.ndX = x2 ? this.lpx(x2, env) : null;
        return;
      }
      case 'growth parent anchor': r.origineArbre = x; return;
      case 'parent anchor': r.ancreParent = x; return;
      case 'child anchor': r.ancreEnfant = x; return;
      case 'node contents': n.contenu = x; return;
      case 'circle through': n.par = x; n.forme = 'circle'; return;
      case 'nodes': r.nds = x; return;
      /* grilles, courbes */
      case 'step': n.pas = x; return;
      case 'xstep': n.pasx = x; return;
      case 'ystep': n.pasy = x; return;
      case 'domain': n.dom = x; return;
      case 'samples': n.ech_ = V(); return;
      case 'samples at': n.en = x; return;
      case 'variable': n.vari = x.trim().replace('\\', ''); return;
      case 'smooth': case 'smooth cycle': case 'const plot': case 'ycomb': case 'xcomb': case 'ybar': case 'sharp plot': case 'sharp cycle': case 'only marks': n[k] = true; return;
      case 'tension': n.tension = V(); return;
      case 'mark': n.marque = x === true ? '*' : x; return;
      case 'mark size': n.mtaille = this.lpx(x, env); return;
      case 'mark options': n.mopt = x; return;
      /* courbes de liaison */
      case 'bend left': n.pli = x === true ? 30 : V(); return;
      case 'bend right': n.pli = -(x === true ? 30 : V()); return;
      case 'out': n.sort = V(); return;
      case 'in': n.entre = V(); return;
      case 'relative': n.relatif = true; return;
      case 'looseness': n.mou = V(); return;
      case 'loop': n.boucle = x === true ? 'above' : x; return;
      case 'loop above': case 'loop below': case 'loop left': case 'loop right': n.boucle = k.slice(5); return;
      case 'radius': n.r = x; return;
      case 'x radius': n.rx = x; return;
      case 'y radius': n.ry = x; return;
      case 'start angle': n.a0 = V(); return;
      case 'end angle': n.a1 = V(); return;
      case 'delta angle': n.da = V(); return;
      /* décorations */
      case 'snake': n.deco = { ...n.deco, type: x === true ? 'snake' : x }; n.decorer = x !== 'none'; return; /* l'ancienne bibliothèque snakes */
      case 'segment amplitude': case 'segment length': case 'segment aspect': n.deco = { ...n.deco, [k === 'segment length' ? k : k.slice(8)]: x }; return;
      case 'line before snake': case 'line after snake': n.deco = { ...n.deco, [k === 'line before snake' ? 'pre length' : 'post length']: x }; return;
      case 'to path': n.trajet = x; return;
      case 'insert path': n.insere = [...(n.insere || []), x]; return;
      case 'distance': n.ecart = this.lon(x, env, PT); return;
      case 'star point ratio': n.etoile = { q: V() }; return;
      case 'star point height': n.etoile = { h: this.lpx(x, env) }; return;
      case 'execute at begin node': n.avant = x === true ? '' : x.replace(/\\strut(?![A-Za-z])/g, ''); return;
      case 'execute at end node': n.apres = x === true ? '' : x.replace(/\\strut(?![A-Za-z])/g, ''); return;
      case 'pic text': n.lib = nu(x === true ? '' : x); return;
      case 'pic text options': n.libo2 = x; return;
      case 'pic actions': { const a = env.lire('§actions'); if (a) this.pose_(a, r, env, noeud, prof + 1); return; }
      case 'shadow opacity': case 'shadow xshift': case 'shadow yshift': case 'shadow scale': case 'shadow blur steps': case 'shadow blur radius': n.ombre = `${n.ombre === undefined || n.ombre === true ? '' : n.ombre + ','}${k}={${x}}`; return;
      case 'decorate': n.deco = n.deco || {}; n.decorer = true; return;
      case 'decoration': { n.deco = { ...(n.deco || {}) }; for (const [a, b] of options(x)) { if (a === 'mark') (n.deco.marques = (n.deco.marques || []).slice()).push(b); else if (b === true && a === 'text along path') n.deco.type = 'texte'; else if (b === true && !['mirror', 'raise'].includes(a)) n.deco.type = a === 'complete sines' ? 'snake' : a; else n.deco[a] = b; } return; }
      case 'postaction': (n.post = (n.post || []).slice()).push(x); return;
      case 'preaction': (n.pre = (n.pre || []).slice()).push(x); return;
      /* angles */
      case 'angle radius': n.ar = this.lpx(x, env); return;
      case 'angle eccentricity': n.ex = V(); return;
      /* arbres */
      case 'level distance': r.ld = this.lon(x, env, PT); return;
      case 'sibling distance': r.sd = this.lon(x, env, PT); return;
      case 'grow': case "grow'": r.dir = possede(CAPS, x) ? +CAPS[x] : this.num(x, env); r.dirInv = k !== 'grow'; return;
      /* intersections */
      case 'name path': case 'name path global': n.np = this.subst(x, env); return;
      case 'name intersections': this.intersections(x, env); return;
      case 'use as bounding box': n.cadre = true; return;
      case 'declare constant': for (const l of coupe(x, ';')) { const m = /^\s*([A-Za-z_]\w*)\s*=\s*([\s\S]+)$/.exec(l); if (m) this.ecrisVar(env, m[1], this.num(m[2], env)); } return;
      case 'declare function': for (const l of coupe(x, ';')) { const m = /^\s*([A-Za-z_]\w*)\s*\(([^)]*)\)\s*=\s*([\s\S]+)$/.exec(l); if (m) this.fonctionUtilisateur(m[1], m[2].split(',').map(z => z.trim().replace('\\', '')).filter(Boolean), nu(m[3]), env); } return;
      case 'trig format': case 'trig format plots': env.radians = x === 'rad'; return;
      case 'xyz view': case 'text format': return;
      default: {
        if (TRACES.has(k)) { n[k] = x; return; }
        let m = /^canvas is ([xyz])([xyz]) plane at ([xyz])$/.exec(k);
        if (m) { const v = V(), a = r[m[1]], b = r[m[2]], c = r[m[3]]; r.m = comp(r.m, [a[0], a[1], b[0], b[1], c[0] * v, c[1] * v]); r.x = [1, 0]; r.y = [0, 1]; return; }
        if (/\/\.[a-z]/.test(k)) { this.definis(`${k}={${x === true ? '' : x}}`, env); return; }
        if (/^[A-Za-z@][\w ]*$/.test(k) && env.lire(nomCle(k)) !== undefined) { this.ecrisVar(env, nomCle(k), x === true ? '' : this.reduit(x, env)); return; } /* « écart/.initial=1 », puis « écart=2 » */
        if (!MUETTES.has(k) && !/^every /.test(k)) this.ignores.add(k);
      }
    }
  }
  fonctionUtilisateur(nom, args, corps, env) {
    const f = compile(corps);
    this.ecrisVar(env, 'f(' + nom, memoF(nom + '|' + args + '|' + corps, () => (e, a) => {
      const w = new Env(e.it, Object.create(e.v), e.radians);
      args.forEach((n, i) => { w.v[n] = a[i]; });
      return f(w);
    }));
  }
  /** « <-> », « -{Stealth[scale=2]} » → [début, fin] */
  fleches(t, s) {
    let p = 0, i = -1;
    for (let k = 0; k < t.length; k++) { const c = t[k]; if ('{[('.includes(c)) p++; else if ('}])'.includes(c)) p--; else if (c === '-' && !p) { i = k; break; } }
    if (i < 0) return null;
    const lis = (b, debut) => {
      b = nu(b).trim(); if (!b) return null;
      const m = /^\[?\s*(>>|<<|>\||\|<|[<>|]|[A-Za-z][A-Za-z']*)\s*(\[[^\]]*\])?(\s*[A-Za-z>|<].*)?$/.exec(b);
      if (!m) return null;
      const q = {}; for (const [a, v] of options((m[2] || '').slice(1, -1))) q[a] = v;
      let g = m[1], d = 1, ty;
      if (g === '>>' || g === '<<') { d = 2; g = '>'; }
      if (g === '>' || g === '<') ty = typeof s.defFl === 'string' ? s.defFl : null; else if (/^(Latex|latex)/.test(g)) ty = 'L'; else if (/^(Stealth|stealth)/.test(g)) ty = 'S'; else if (/^(To|to|Computer)/.test(g)) ty = 'T'; else if (/^Triangle/.test(g)) ty = 'G'; else if (/^Hooks?$/.test(g)) ty = 'H'; else if (g === 'Implies' || g === 'implies') ty = 'T'; else if (/^(Circle|o)$/.test(g)) ty = 'O'; else if (g[0] === '|' || g === '>|' || g === '|<' || g === 'Bar') ty = g.length > 1 && g !== 'Bar' ? 'SB' : 'B'; else return null;
      const r = ty === null ? { ...s.defFl } : { t: ty };
      if (d > 1) r.d = d;
      if (g === (debut ? '>' : '<')) r.inv = 1; /* « >- » et « -< » : la pointe regarde le trait */
      if (ty === 'H') r.cote = q.left ? -1 : 1;
      if (/^[Ii]mplies$/.test(g)) r.e = 1.7;
      if (q.open || g === 'o') r.o = 1;
      const e = q.scale ? parseFloat(q.scale) : q.length ? (parseFloat(q.length) * (/mm/.test(q.length) ? 2.845 : /cm/.test(q.length) ? 28.45 : 1)) / 5 : 1;
      if (e !== 1) r.e = e;
      if (q.reversed) r.inv = 1;
      return r;
    };
    const a = t.slice(0, i), b = t.slice(i + 1), A = lis(a, true), B = lis(b, false);
    if ((a.trim() && !A) || (b.trim() && !B)) return null;
    return [A, B];
  }
}
