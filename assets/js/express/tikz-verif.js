/* ==========================================================================
   Contrôle d'une figure TikZ, sans navigateur : le code est-il lisible, et la
   figure se dessine-t-elle dans tous ses réglages ? Sert aux tests du projet et
   à l'atelier du Studio.
   ========================================================================== */
import { chiffreEtape, commentaires, valeursEtape } from './tikz-kit.js';
import { tracesVisibles } from './tikz-clarte.js';
import { contredit, typeTikz } from './types.js';

/**
 * MT : la bibliothèque mathix-tikz. `complet` parcourt curseurs, choix, points et rotations.
 * `tolerant` (ou « %! tolerant » dans le code) : une instruction fautive est sautée et notée dans `fautes`, le reste se dessine.
 * Renvoie { D, C, type: 'figure' | 'animation' | 'dynamique', erreurs: [{ etat, message, ligne }], fautes: [{ message, ligne }], ignores: [options inconnues], essais,
 * charge: { traits, etiquettes } de l'image la plus chargée,
 * simulation: { pas, coupes, erreur, ecarts } quand la figure annonce une grandeur conservée (« %! conserve »).
 * Un même défaut n'est signalé qu'une fois, dans le premier état où il apparaît.
 */
export function verifie(MT, code, { complet = false, max = Infinity, tolerant = false } = {}) {
  const { Interprete, palette, directives, compile } = MT;
  const R = { D: null, C: commentaires(code), erreurs: [], fautes: [], ignores: [], essais: 0, charge: { traits: 0, etiquettes: 0 } };
  const vus = new Set();
  const defaut = (etat, message, ligne = 0) => { if (!vus.has(message)) { vus.add(message); R.erreurs.push({ etat, message, ligne }); } };
  const saute = (message, ligne = 0) => { if (!vus.has(message + ligne)) { vus.add(message + ligne); R.fautes.push({ message, ligne }); } };
  const garde = (etat, f) => {
    try { return f(); } catch (e) {
      defaut(etat, e instanceof RangeError ? 'Une définition s’appelle elle-même.' : e.name === 'ErreurTikz' ? e.message : `Figure impossible à dessiner (${e.message}).`, e.ligne || 0);
      return undefined;
    }
  };

  const V = { t: 0 }, pts = {}, calc = {}, actif = new Set(), pris = new Set(); let maison = null; // pris : les objets que l'élève peut toucher
  const lire = (n) => {
    if (n in V) return V[n];
    if (!calc[n]) return undefined;
    if (actif.has(n)) throw Object.assign(new Error(`Calcul circulaire : ${n}`), { name: 'ErreurTikz' });
    actif.add(n);
    try { return calc[n](env); } finally { actif.delete(n); }
  };
  const env = { lire, fonction: () => undefined, alea: () => 0.5, radians: false };
  const ev = (s) => compile(s)(env);
  const place = (n, [x, y]) => { pts[n] = [x, y]; V[`${n}x`] = x; V[`${n}y`] = y; };
  /* Un point de l'espace se place sur son support, puis se projette avec la vue du moment. */
  const pose = (p, q) => {
    if (!p.espace) return place(p.n, q);
    const { M, plus } = MT.lieu(p, q, env);
    pts[p.n] = MT.vu(M, V[D.rotation.az], V[D.rotation.el]);
    ['x', 'y', 'z'].forEach((k, i) => (V[p.n + k] = M[i]));
    for (const k in plus) V[p.n + k] = plus[k];
  };
  const it = new Interprete({ palette: palette('clair'), mesure: (t) => ({ w: t.length * 7, h: 14 }) });

  const net = (t, etat) => {
    if (/NaN/.test(t)) defaut(etat, `Valeur impossible dans le texte « ${t} »`);
    for (const m of t.matchAll(/\\([A-Za-z]+)/g)) if (m[1] === 'num' || lire(m[1]) !== undefined) defaut(etat, `\\${m[1]} n’est pas remplacé dans « ${t} »`);
  };
  /* Une commande que ni KaTeX ni le moteur math ne connaît resterait écrite telle quelle, en rouge. */
  const ecrit = (t, etat) => { for (const c of MT.inconnues(t)) (it.tolerant ? (_, m) => saute(m) : defaut)(etat, `Commande LaTeX inconnue : ${c}, dans « ${t} »`); };
  const essai = (etat) => {
    if (R.essais >= max) return;
    R.essais++;
    garde(etat, () => {
      const v = { ...V };
      for (const n in calc) v[n] = lire(n);
      if (D.camera) MT.objectif(D.camera)(env);
      const s = it.rend(MT.complete ? MT.complete(code, D) : code, { k: 50, variables: v, points: pts });
      for (const q of s.prises || []) { MT.declaration(D, q); pris.add(q.n); }
      R.charge.traits = Math.max(R.charge.traits, tracesVisibles(s.svg));
      R.charge.etiquettes = Math.max(R.charge.etiquettes, s.etiquettes.filter((e) => (e.op ?? 1) > 0.25).length);
      if (/NaN|Infinity/.test(JSON.stringify(s.svg))) defaut(etat, 'Une coordonnée n’est pas un nombre.');
      for (const f of s.fautes || []) if (f.impossible && !it.tolerant) defaut(etat, f.message, f.ligne); else saute(f.message, f.ligne); // un point sans valeur (1/0) reste une erreur à corriger
      for (const o of s.ignores) if (!R.ignores.includes(o)) R.ignores.push(o);
      for (const e of s.etiquettes) { net(e.tx || '', etat); ecrit(e.tx || '', etat); }
      for (const a of D.affiche) if (!a.si || ev(a.si)) { const t = it.texte(a.t, { lire }); net(t, etat); ecrit(t, etat); }
    });
  };

  const pret0 = MT.deploie ? garde('calcul', () => { code = MT.deploie(code); R.C = commentaires(code); return true; }) : true; // les lignes « exact » deviennent du TikZ
  if (!pret0) return R;
  const D = garde('départ', () => directives(code));
  if (!D) return R;
  R.D = D;
  it.tolerant = tolerant || !!D.tolerant; it.ey = D.ey; it.explore = D.explore;
  if (D.explore) Object.assign(V, { xmin: D.vue[0], xmax: D.vue[1], ymin: D.vue[2] / D.ey, ymax: D.vue[3] / D.ey });
  R.type = typeTikz(D, R.C);
  const ecart = contredit(D.type, R.type);
  if (ecart) defaut('type', ecart, code.split('\n').findIndex((l) => /^\s*%!\s*type\b/.test(l)) + 1);
  const pret = garde('départ', () => {
    for (const t of R.C.trou) V[t.n] = 0;
    Object.assign(V, valeursEtape({ v: R.C.depart }));
    for (const [i, e] of R.C.etape.entries()) if (MT.scenario) try { MT.scenario(e.brut); } catch (x) { throw Object.assign(x, { message: `étape ${i + 1} : ${x.message}` }); }
    for (const [n, s] of D.calculs) calc[n] = compile(s);
    if (D.rotation) { V[D.rotation.az] = D.rotation.az0 ?? 30; if (D.rotation.el) V[D.rotation.el] = D.rotation.el0 ?? 20; }
    for (const c of [...D.bascules, ...D.choix, ...D.curseurs]) V[c.n] = ev(c.v);
    for (const p of D.points) pose(p, [ev(p.x), ev(p.y)]);
    for (const c of D.touches || []) {
      V[c.n] = c.fois ? MT.tableau(c.v.length > 1 ? c.v.map(ev) : Array(c.fois).fill(ev(c.v[0]))) : ev(c.v[0]);
      if (c.fois) calc[`${c.n}n`] = () => V[c.n].split(/[{},]/).filter((x) => +x).length;
    }
    if (MT.complete) MT.complete(code, D); // donne leur taille aux cases
    const liens = D.relie ? MT.ancres(D) : null;
    maison = (t, k) => (liens ? (k ? liens.arr[k - 1] : liens.dep[D.tuiles.indexOf(t)]) : k ? pts[D.cases[k - 1].n] : [ev(t.x), ev(t.y)]);
    for (const t of D.tuiles || []) { V[t.n] = 0; place(t.n, maison(t, 0)); }
    for (const z of D.saisies || []) { V[`${z.n}ecrit`] = ''; Object.assign(calc, MT.calculsDe(z, () => V[`${z.n}ecrit`])); }
    (D.cases || []).forEach((c, i) => {
      const j = () => D.tuiles.findIndex((t) => V[t.n] === i + 1);
      pts[c.n] = [ev(c.x), ev(c.y)];
      calc[c.n] = () => (j() < 0 ? 0 : ev(D.tuiles[j()].vaut));
      calc[`${c.n}n`] = () => j() + 1;
    });
    for (const [n, s] of D.etat) V[n] = ev(s);
    return true;
  });
  if (!pret) return R;
  for (const g of R.C.guide) ecrit(g.t, 'guide');
  for (const m of D.missions) ecrit(m.t, 'mission');
  for (const c of [...D.curseurs, ...D.bascules]) ecrit(c.nom || '', 'réglage');
  for (const c of D.choix) for (const n of c.noms) ecrit(n, 'réglage');
  for (const c of [...(D.cases || []), ...(D.tuiles || []), ...(D.saisies || [])]) ecrit(c.texte || '', 'tuile');
  if (D.verifie) {
    ecrit(D.verifie.nom, 'bouton');
    for (const c of D.conseils) ecrit(c.t, 'conseil');
    garde('verifie', () => { for (const c of [D.verifie.si, ...D.missions.map((m) => m.c), ...D.conseils.map((c) => c.si)]) if (c) ev(c); });
  }
  essai('départ');
  // Chaque étape, et le milieu du mouvement qui y mène ; les réglages s'essaient ensuite sur la figure achevée.
  R.C.etape.forEach((e, i) => {
    for (const q of [0.5, 1]) {
      for (const [n, x] of Object.entries(e.v)) {
        const a = (i ? R.C.etape[i - 1].v : R.C.depart)[n] ?? x;
        if (!Array.isArray(x)) V[n] = a + (x - a) * q;
        else if (pts[n]) place(n, [a[0] + (x[0] - a[0]) * q, a[1] + (x[1] - a[1]) * q]);
      }
      const etat = `étape ${i + 1}`;
      essai(etat);
      if (q === 1 || e.t.includes('\\num')) garde(etat, () => ecrit(chiffreEtape(e.t, it, env), etat));
    }
  });
  if (!R.erreurs.length && !it.tolerant) for (const c of D.touches || []) if (!pris.has(c.n)) defaut('départ', `Rien à toucher pour « ${c.n} » : ajoutez touche=${c.n} à un objet du dessin.`, code.split('\n').findIndex((l) => new RegExp(`^\\s*%!\\s*touche\\s+\\\\?${c.n}\\b`).test(l)) + 1);
  if (!complet || R.erreurs.length) return R;

  const reglages = garde('réglages', () => [
    ...D.curseurs.map((c) => {
      const [a, b] = [ev(c.min), ev(c.max)], p = c.pas ? ev(c.pas) : (b - a) / 40;
      return { n: c.n, l: Array.from({ length: Math.min(400, Math.round((b - a) / p) || 0) + 1 }, (_, i) => +(a + i * p).toFixed(8)) };
    }),
    ...D.choix.map((c) => ({ n: c.n, l: c.noms.map((_, i) => i + 1) })),
    ...D.bascules.map((c) => ({ n: c.n, l: [0, 1] })),
  ]) || [];
  for (const r of reglages) {
    const r0 = V[r.n];
    for (const x of r.l) {
      V[r.n] = x;
      essai(`${r.n} = ${x}`);
      for (const q of reglages) {
        if (q === r) continue;
        const q0 = V[q.n];
        for (const y of [q.l[0], q.l.at(-1)]) { V[q.n] = y; essai(`${r.n} = ${x}, ${q.n} = ${y}`); }
        V[q.n] = q0;
      }
    }
    V[r.n] = r0;
  }
  // Les objets touchés un à un, puis tous ; les tuiles posées une à une, puis toutes.
  for (const c of D.touches || []) {
    const r0 = V[c.n], etats = Array.from({ length: c.sur }, (_, i) => i);
    const L = !c.fois ? [...new Set([...etats, ...c.noms.map((_, i) => i + 1)])]
      : etats.flatMap((e) => [MT.tableau(Array(c.fois).fill(e)), ...Array.from({ length: c.fois }, (_, i) => MT.tableau(Array.from({ length: c.fois }, (_, j) => (j === i ? e : 0))))]);
    for (const x of L) { V[c.n] = x; essai(`${c.n} = ${x}`); }
    V[c.n] = r0;
  }
  // Une réponse à écrire : la réponse attendue et chaque erreur prévue doivent se lire ; la première est jugée juste.
  for (const z of D.saisies || []) {
    const n = `${z.n}ecrit`;
    for (const [i, s] of [z.attend, ...z.vaut].entries()) if (s) {
      V[n] = s; essai(`${z.n} écrit « ${s} »`);
      garde(`${z.n} écrit « ${s} »`, () => { if (MT.calculPret() || !MT.veutJuge(z)) { if (!lire(`${z.n}n`)) defaut('réponse', `saisie ${z.n} : « ${s} » ne se lit pas.`); else if (i && lire(`${z.n}juste`)) defaut('réponse', `saisie ${z.n} : l’erreur prévue « ${s} » est égale à la réponse attendue.`); } });
    }
    V[n] = '';
  }
  const poser = (t, k) => { V[t.n] = k; place(t.n, maison(t, k)); };
  for (const t of D.tuiles || []) for (let k = 1; k <= D.cases.length; k++) { poser(t, k); essai(`${t.n} dans la case ${k}`); poser(t, 0); }
  if (D.tuiles?.length) { D.tuiles.forEach((t, i) => poser(t, i < D.cases.length ? i + 1 : 0)); essai('toutes les cases remplies'); D.tuiles.forEach((t) => poser(t, 0)); }
  for (const p of D.points.filter((p) => p.espace)) {
    const b = p.dans?.map(ev), q0 = [ev(p.x), ev(p.y)];
    const l = p.c.t === 'sphere' ? [[0, 0], [90, 40], [180, -40], [270, 80]] : !b ? [] : b.length === 4 ? [[b[0], b[2]], [b[0], b[3]], [b[1], b[2]], [b[1], b[3]]] : [[b[0]], [(b[0] + b[1]) / 2], [b[1]]];
    for (const q of l) { pose(p, q); essai(`${p.n} = (${q.map((x) => +x.toFixed(2)).join(' ; ')})`); }
    pose(p, q0);
  }
  for (const p of D.points) {
    if (p.espace) continue;
    if (p.c && p.c.t !== 'cercle') continue; // lié à une ligne : sa place dépend du dessin
    const p0 = pts[p.n], b = p.dans?.length === 4 ? p.dans.map(ev) : null;
    let o = [0, 0], r = 1;
    if (p.c) { r = Math.abs(ev(p.c.r)); const q = /^\((.*),(.*)\)$/.exec(p.c.a); if (q) o = [ev(q[1]), ev(q[2])]; else if (pts[p.c.a]) o = pts[p.c.a]; else continue; }
    const l = b ? [[b[0], b[2]], [b[0], b[3]], [b[1], b[2]], [b[1], b[3]]]
      : p.c ? Array.from({ length: 24 }, (_, i) => [o[0] + r * Math.cos((i * Math.PI) / 12), o[1] + r * Math.sin((i * Math.PI) / 12)]) : [];
    for (const q of l) { place(p.n, q); essai(`${p.n} = (${q.map((x) => +x.toFixed(2)).join(' ; ')})`); }
    place(p.n, p0);
  }
  if (D.rotation) {
    const { az, el } = D.rotation, v0 = [V[az], V[el]];
    for (const a of [-150, -60, 0, 75, 160]) for (const e of [-30, 5, 40, 85]) { V[az] = a; if (el) V[el] = e; for (const p of D.points) if (p.espace) pose(p, [ev(p.x), ev(p.y)]); essai(`vue tournée (${a}°, ${e}°)`); }
    V[az] = v0[0];
    if (el) V[el] = v0[1];
    for (const p of D.points) if (p.espace) pose(p, [ev(p.x), ev(p.y)]);
  }
  for (const t of R.C.trou) { V[t.n] = 1; essai(`trou « ${t.rep} » trouvé`); }
  // Ce que l'auteur dit conservé doit l'être : vingt secondes de simulation, sans affichage.
  if (D.conserve.length && D.derive.length) garde('simulation', () => {
    const S = new MT.Simulation(D, V, env);
    S.init();
    const debut = D.conserve.map(lire), ecart = debut.map(() => 0);
    for (let t = 0; t < 20 && S.avance(0.1); t += 0.1) D.conserve.forEach((n, i) => { ecart[i] = Math.max(ecart[i], Math.abs(lire(n) - debut[i]) / Math.max(1e-9, Math.abs(debut[i]))); });
    R.simulation = { ...S.bilan, ecarts: Object.fromEntries(D.conserve.map((n, i) => [n, ecart[i]])) };
    D.conserve.forEach((n, i) => { if (!(ecart[i] < 1e-5)) defaut('simulation', `\\${n} devrait rester constante, mais elle varie de ${(100 * ecart[i]).toPrecision(2)} %.`); });
  });
  return R;
}
