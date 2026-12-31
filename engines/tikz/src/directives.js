/* Directives : des commentaires « %! » dans le code TikZ, que LaTeX ignore.
   Le même texte est donc une figure LaTeX et une figure interactive. */
import { support } from './point-espace.js';
import { ErreurTikz } from './expression.js';
import { coupe, groupe, nu } from './lecture.js';
import { condition } from './saisie.js';

const affectations = s => coupe(s, ',').map(x => x.trim()).filter(Boolean).map(x => { const m = /^\\?([A-Za-z]+)\s*=(?!=)\s*([\s\S]+)$/.exec(x); if (!m) throw new ErreurTikz(`Affectation illisible : « ${x} »`); return [m[1], m[2].trim()]; });
const accolades = s => { const i = s.indexOf('{'); if (i < 0) return [null, s]; const f = groupe(s, i); return [s.slice(i + 1, f).trim(), (s.slice(0, i) + ' ' + s.slice(f + 1)).trim()]; };
const deuxPoints = s => { const i = coupe(s, ':'); if (i.length < 2) throw new ErreurTikz(`« : » attendu dans « ${s.trim()} »`); return [i[0].trim(), i.slice(1).join(':').trim()]; };

export function directives(code) {
  const D = { vue: null, ey: 1, explore: false, proportions: null, curseurs: [], bascules: [], choix: [], points: [], calculs: [], affiche: [], etat: [], derive: [], evenements: [], conserve: [], chaque: [], traces: [], boutons: [], missions: [], touches: [], cases: [], tuiles: [], saisies: [], verifie: null, conseils: [], montre: null, fin: null, boucle: null, vitesse: 1, depart: false, pas: null, rotation: null, graine: 1, description: null, type: null, reglages: [], sansBarre: false };
  const lis = brut => {
    const m = /^\s*%!\s*([A-Za-zéè]+)\s*(.*)$/.exec(brut);
    if (!m) return;
    const [, mot, s] = m; if (/^(?:TEX|TeX|BIB|LTEX)$/.test(mot)) return; // « %!TEX lualatex » s'adresse à l'éditeur de texte
    const lit = re => { const q = re.exec(s); if (!q) throw new ErreurTikz(`Directive illisible : « ${brut.trim()} »`); return q; };
    switch (mot) {
      case 'vue': { const f = /\s+cadre\s+([\d.]+)\s*:\s*([\d.]+)\s*$/.exec(s), q = (f ? s.slice(0, f.index) : s).trim().split(/\s+/).map(x => coupe(x, ':')); if (q.length < 2 || q.some(x => x.length !== 2)) throw new ErreurTikz('vue attend « xmin:xmax ymin:ymax »'); D.vue = [...q[0], ...q[1]].map(Number); if (D.vue.some(isNaN) || D.vue[1] <= D.vue[0] || D.vue[3] <= D.vue[2]) throw new ErreurTikz('Bornes de vue incorrectes.');
        // « cadre 3:2 » : chaque axe prend sa propre échelle et la figure remplit un cadre de ces proportions. La vue reste gardée en cm.
        D.ey = 1; if (f) { if (!(f[1] > 0 && f[2] > 0)) throw new ErreurTikz('cadre attend « largeur:hauteur »'); D.ey = ((D.vue[1] - D.vue[0]) * f[2]) / (f[1] * (D.vue[3] - D.vue[2])); D.vue[2] *= D.ey; D.vue[3] *= D.ey; }
        break; }
      case 'camera': case 'caméra': {
        if (!s.startsWith('(')) throw new ErreurTikz('Caméra attend « (x,y) zoom »');
        const fin = groupe(s, 0), xy = coupe(s.slice(1, fin), ',').map(nu);
        if (xy.length !== 2 || !xy.every(Boolean)) throw new ErreurTikz('Le centre de la caméra attend deux coordonnées.');
        D.camera = { x: xy[0], y: xy[1], zoom: nu(s.slice(fin + 1)) || '1' };
        break;
      }
      case 'explore': D.explore = true; break; // l'élève agrandit et déplace la vue ; \xmin, \xmax, \ymin, \ymax suivent
      case 'proportions': D.proportions = lit(/^(latex|libres)?\s*$/)[1] !== 'libres'; break;
      case 'couleurs': D.couleurs = lit(/^(natives|theme)\s*$/)[1]; break;
      case 'etiquettes': D.etiquettes = lit(/^(fixes)\s*$/)[1]; break;
      case 'curseur': {
        const q = lit(/^\\?([A-Za-z]+)\s*=\s*([^[]+?)\s*\[([^\]]+)\]\s*([\s\S]*)$/), b = coupe(q[3], ':'), [nom, reste] = accolades(q[4]), l = /\blecture(?:\s+([\d.]+))?/.exec(nom === null ? '' : reste); if (b.length < 2) throw new ErreurTikz(`Curseur ${q[1]} : écrivez [min:max:pas]`);
        const c = { n: q[1], v: q[2], min: b[0], max: b[1], pas: b[2] || null, nom: nom ?? `$${q[1]}$`, lecture: l ? +(l[1] || 4) : 0 }; // « lecture 4 » : un bouton parcourt le curseur en 4 secondes
         D.curseurs.push(c); D.reglages.push({ t: 'curseur', ...c }); break;
      }
      case 'bascule': { const [nom, r] = accolades(s), q = /^\\?([A-Za-z]+)\s*(?:=\s*([\s\S]+))?$/.exec(r.trim()); if (!q) throw new ErreurTikz('bascule attend « nom = 0 {texte} »'); const c = { n: q[1], v: q[2] || '0', nom: nom ?? q[1] }; D.bascules.push(c); D.reglages.push({ t: 'bascule', ...c }); break; }
      case 'choix': { const [noms, r] = accolades(s), q = /^\\?([A-Za-z]+)\s*(?:=\s*([\s\S]+))?$/.exec(r.trim()); if (!q || !noms) throw new ErreurTikz('choix attend « nom = 1 {un, deux, trois} »'); const c = { n: q[1], v: q[2] || '1', noms: coupe(noms, ',').map(nu) }; D.choix.push(c); D.reglages.push({ t: 'choix', ...c }); break; }
      case 'point': {
        const q = lit(/^([A-Za-z]\w*)\s*=?\s*(\([\s\S]*)$/), f = groupe(q[2], 0), c = coupe(q[2].slice(1, f), ','), P = { n: q[1], x: nu(c[0]), y: nu(c[1] || '0'), c: null };
        let z, r = q[2].slice(f + 1).trim();
        if ((z = /\bpas\s+([^\s]+)/.exec(r))) P.pas = z[1];
        if ((z = /\bangles\s+(\d+)/.exec(r))) P.angles = +z[1];
        if ((z = /\bcouleur\s+([a-z]+)/.exec(r))) P.couleur = z[1]; // la poignée prend la couleur de l'objet dont parle le texte
        const pt = '(\\([^)]*\\)|[A-Za-z]\\w*)';
        if ((z = new RegExp(`\\bsur\\s+cercle\\s+${pt}\\s+(\\S+)`).exec(r))) P.c = { t: 'cercle', a: z[1], r: z[2] };
        else if ((z = new RegExp(`\\bsur\\s+(segment|droite)\\s+${pt}\\s+${pt}`).exec(r))) P.c = { t: z[1], a: z[2], b: z[3] };
        else if (/\bsur\s+courbe\b/.test(r)) P.c = { t: 'courbe', f: accolades(r)[0] };
        else if ((z = /\bsur\s+axe\s+([xy])/.exec(r))) P.c = { t: 'axe', a: z[1] };
        if ((z = /\bespace\s+([\s\S]+)$/.exec(r))) { P.c = support(z[1]); P.espace = true; r = r.slice(0, z.index); }
        if ((z = /\bdans\s+(\S+:\S+)(?:\s+(\S+:\S+))?/.exec(r))) P.dans = [...z[1].split(':'), ...(z[2] ? z[2].split(':') : [])];
        D.points.push(P); break;
      }
      case 'calcule': { const q = lit(/^\\?([A-Za-z]+)\s*=\s*([\s\S]+)$/); D.calculs.push([q[1], q[2].trim()]); break; }
      case 'conserve': { const q = lit(/^\\?([A-Za-z]+)\s*=\s*([\s\S]+)$/); D.calculs.push([q[1], q[2].trim()]); D.conserve.push(q[1]); break; } // une énergie, une aire balayée… : le contrôle vérifie qu'elle ne bouge pas
      case 'exact': break; // remplacée par ses réponses avant la lecture (exact.js)
      case 'affiche': { const [t, r] = accolades(s), q = /\bsi\s+([\s\S]+)$/.exec(r); D.affiche.push({ t: t ?? s, si: q ? q[1] : null }); break; }
      case 'etat': D.etat.push(...affectations(s)); break;
      case 'derive': D.derive.push(...affectations(s)); break;
      case 'evenement': { const [c, a] = deuxPoints(s); D.evenements.push({ c, a: affectations(a) }); break; }
      case 'chaque': { const [c, a] = deuxPoints(s); D.chaque.push({ dt: c, a: affectations(a) }); break; }
      case 'trace': {
        const t = s.trim(); let c, r;
        if (t[0] === '(') { const f = groupe(t, 0), q = coupe(t.slice(1, f), ','); c = { x: nu(q[0]), y: nu(q[1] || '0') }; r = t.slice(f + 1); } else { const q = /^([A-Za-z][\w-]*)([\s\S]*)$/.exec(t); if (!q) throw new ErreurTikz('trace attend (x,y) ou un nom de point'); c = { nom: q[1] }; r = q[2]; }
        const o = /\[([^\]]*)\]/.exec(r); r = r.replace(/\[[^\]]*\]/, ' ');
        const si = /\bsi\s+([\s\S]+)$/.exec(r); if (si) r = r.slice(0, si.index);
        const n = /\b(\d+)\b/.exec(r);
        D.traces.push({ ...c, o: o ? o[1] : 'blue', points: /\bpoints\b/.test(r), max: n ? +n[1] : null, si: si ? si[1] : null }); break;
      }
      case 'bouton': { const f = groupe(s, s.indexOf('{')), t = s.slice(s.indexOf('{') + 1, f), a = affectations(s.slice(f + 1).replace(/^\s*:/, '')); D.boutons.push({ t, a }); D.reglages.push({ t: 'bouton', nom: t, a }); break; }
      case 'mission': { const f = groupe(s, s.indexOf('{')); D.missions.push({ t: s.slice(s.indexOf('{') + 1, f), c: s.slice(f + 1).replace(/^\s*:/, '').trim() }); break; }
      /* Les trois gestes. « touche » : un objet du dessin qui porte l'option touche=a. « case » et « tuile » : des étiquettes à poser.
         « verifie » : les objectifs ne se jugent plus au passage, mais quand l'élève le demande. */
      case 'touche': {
        const [nom, r] = accolades(s), q = /^\\?([A-Za-z]+)\s*(?:=\s*([\s\S]+?))?(?:\s+(sur|fois)\s+(\d+))?(?:\s+(sur|fois)\s+(\d+))?\s*$/.exec(r.trim());
        if (!q) throw new ErreurTikz('touche attend « nom = 0 {texte} »');
        const v = coupe(q[2] || '0', ',').map(x => x.trim()), T = { n: q[1], v, sur: 2, fois: v.length > 1 ? v.length : 0, noms: coupe(nom || '', ',').map(x => x.trim()).filter(Boolean) };
        for (const [mot, x] of [[q[3], +q[4]], [q[5], +q[6]]]) if (mot) T[mot] = x;
        if (T.sur < 2) throw new ErreurTikz('touche : « sur » compte les états, au moins 2.');
        if (T.fois > 200 || (v.length > 1 && T.fois !== v.length)) throw new ErreurTikz(v.length > 1 ? `touche : ${v.length} valeurs écrites pour ${T.fois} objets.` : 'touche : 200 objets au plus.');
        D.touches.push(T); break;
      }
      /* « prise » et « cible » : la même règle, mais la prise reste en place et l'élève tire un trait jusqu'à la cible. */
      case 'case': case 'tuile': case 'prise': case 'cible': {
        const [texte, r] = accolades(s), q = /^\\?([A-Za-z]+)\s*=?\s*(\([\s\S]*)$/.exec(r.trim()); if (!q) throw new ErreurTikz(`${mot} attend « ${mot === 'case' || mot === 'cible' ? 'K = (0,0)' : 'A = (0,2) {$x$}'} »`);
        const f = groupe(q[2], 0), xy = coupe(q[2].slice(1, f), ',').map(nu), t = /(\d*\.?\d+)\s*x\s*(\d*\.?\d+)/.exec(q[2].slice(f + 1)), o = q[2].slice(f + 1).replace(t ? t[0] : '', ' ').trim(); if (xy.length !== 2) throw new ErreurTikz(`${mot} ${q[1]} : deux coordonnées sont attendues.`);
        const z = { n: q[1], x: xy[0], y: xy[1], w: t ? +t[1] : null, h: t ? +t[2] : null, texte }, lien = mot === 'prise' || mot === 'cible';
        if (lien) { if (![z.x, z.y].every(x => /^-?\d*\.?\d+$/.test(x))) throw new ErreurTikz(`${mot} ${q[1]} : sa place s’écrit avec deux nombres.`); z.lien = true; }
        if (mot === 'case' || mot === 'cible') { if (o && o !== 'nue') throw new ErreurTikz(`${mot} ${q[1]} : « ${o} » n’est pas compris.`); D.cases.push({ ...z, nue: !!o }); } else {
          const u = /^vaut\s+([\s\S]+)$/.exec(o); if (o && !u) throw new ErreurTikz(`${mot} ${q[1]} : « ${o} » n’est pas compris.`); if (texte === null) throw new ErreurTikz(`${mot} ${q[1]} : écrivez son texte entre accolades.`);
          D.tuiles.push({ ...z, vaut: u ? u[1] : String(D.tuiles.length + 1) });
        }
        break;
      }
      /* L'élève écrit sa réponse : « %! saisie K = (0,0) 2x.9 {nom} attend {x^2+5x+6} » */
      case 'saisie': {
        const a = /\battend\s*\{/.exec(s), f0 = a && groupe(s, a.index + a[0].length - 1), [texte, r] = accolades(a ? s.slice(0, a.index) + s.slice(f0 + 1) : s), q = /^\\?([A-Za-z]+)\s*=?\s*(\([\s\S]*)$/.exec(r.trim()); if (!q) throw new ErreurTikz('saisie attend « K = (0,0) {nom} attend {5/3} »');
        const f = groupe(q[2], 0), xy = coupe(q[2].slice(1, f), ',').map(nu), t = /(\d*\.?\d+)\s*x\s*(\d*\.?\d+)/.exec(q[2].slice(f + 1)), o = q[2].slice(f + 1).replace(t ? t[0] : '', ' ').trim(); if (xy.length !== 2) throw new ErreurTikz(`saisie ${q[1]} : deux coordonnées sont attendues.`); if (o) throw new ErreurTikz(`saisie ${q[1]} : « ${o} » n’est pas compris.`);
        D.saisies.push({ n: q[1], x: xy[0], y: xy[1], w: t ? +t[1] : null, h: t ? +t[2] : null, texte, attend: a ? s.slice(a.index + a[0].length, f0).trim() : null, vaut: [] }); break;
      }
      case 'montre': { // une main montre le geste, jusqu'au premier de l'élève : « montre (0,0) -- (3,0) », ou « montre (1,1) » pour toucher
        const q = coupe(s.replace(/--/g, '§'), '§').map(z => z.trim()); if (!q.length || q.length > 2 || q.some(z => !/^(\([\s\S]+\)|[A-Za-z]\w*)$/.test(z))) throw new ErreurTikz('montre attend « (x,y) -- (x,y) », ou un seul point');
        D.montre = q; break;
      }
      case 'verifie': { const [nom, r] = accolades(s), q = /^(?:si\s+([\s\S]+))?$/.exec(r.trim()); if (!q) throw new ErreurTikz('verifie attend « {Vérifier} si condition »'); D.verifie = { nom: nom || 'Vérifier', si: q[1] || null }; break; }
      case 'conseil': { const [t, r] = accolades(s), q = /\bsi\s+([\s\S]+)$/.exec(r); if (!t) throw new ErreurTikz('conseil attend « {texte} si condition »'); D.conseils.push({ t, si: q ? q[1] : null }); break; }
      case 'fin': D.fin = s.trim(); break;
      case 'boucle': D.boucle = parseFloat(s); break;
      case 'vitesse': D.vitesse = parseFloat(s) || 1; break;
      case 'depart': D.depart = true; break;
      case 'tolerant': D.tolerant = true; break; // l'auteur accepte la figure sans les lignes que le moteur ne sait pas lire
      case 'pas': {
        D.pas = Number(s);
        if (!Number.isFinite(D.pas) || D.pas <= 1e-12) throw new ErreurTikz('Le pas de simulation doit être positif et fini.');
        break;
      }
      case 'rotation': {
        const [, r, , c] = lit(/^([\s\S]*?)(\s+autour\s+(\([\s\S]*\)))?$/), [a, e] = r.trim().split(/\s+/).map(z => /^\\?([A-Za-z]\w*)(?:=(-?[\d.]+))?$/.exec(z));
        if (!a) throw new ErreurTikz('rotation attend « az el », ou « az=30 el=20 autour (x,y,z) »');
        D.rotation = { az: a[1], el: e?.[1] || '', az0: +(a[2] ?? 30), el0: +(e?.[2] ?? 20) };
        if (c) { // la vue garde ce point de l'espace en son milieu, quel que soit le tour
          const q = coupe(c.slice(1, -1), ',').map(nu), [A, E] = [`\\${a[1]}`, `\\${e?.[1]}`];
          if (q.length !== 3 || !e) throw new ErreurTikz('rotation … autour attend un point (x,y,z) et deux angles.');
          D.camera = { x: `(${q[0]})*cos(${A})+(${q[1]})*sin(${A})`, y: `((${q[1]})*cos(${A})-(${q[0]})*sin(${A}))*sin(${E})+(${q[2]})*cos(${E})`, zoom: '1' };
        }
        break;
      }
      case 'graine': D.graine = parseInt(s, 10) || 1; break;
      case 'type': D.type = s.trim(); if (!/^(?:figure|animation|dynamique)$/.test(D.type)) throw new ErreurTikz(`Type « ${D.type} » inconnu. Écrivez figure, animation ou dynamique.`); break;
      case 'description': D.description = accolades(s)[0] ?? s.trim(); break;
      default: throw new ErreurTikz(`Directive inconnue : ${mot}`);
    }
  };
  const imprime = /^[^%\n]*\\begin\{document\}/m.test(code); if (imprime) D.couleurs = 'natives'; // un document LaTeX complet garde les couleurs de LaTeX
  code.split('\n').forEach((l, i) => { if (/^\s*%!/.test(l)) try { lis(l); } catch (e) { if (e.name === 'ErreurTikz') e.ligne = i + 1; throw e; } });
  if (D.verifie && !D.missions.length) throw new ErreurTikz('verifie attend au moins une ligne « %! mission ».');
  if (D.conseils.length && !D.verifie) throw new ErreurTikz('conseil s’affiche après une vérification : ajoutez « %! verifie ».');
  if (D.tuiles.length && !D.cases.length) throw new ErreurTikz(D.tuiles[0].lien ? 'Des prises sans cible : ajoutez « %! cible K = (3,0) {…} ».' : 'Des tuiles sans case : ajoutez « %! case K = (0,0) ».');
  D.relie = D.tuiles.some(t => t.lien); D.partage = D.relie && D.tuiles.length > D.cases.length; if ([...D.tuiles, ...D.cases].some(z => !!z.lien !== D.relie)) throw new ErreurTikz('Une figure pose des tuiles dans des cases, ou relie des prises à des cibles : pas les deux.');
  for (const c of [...D.missions.map(m => [m, 'c']), ...[...D.conseils, ...D.affiche, ...(D.verifie ? [D.verifie] : [])].map(c => [c, 'si'])]) c[0][c[1]] = condition(c[0][c[1]], D);
  const pris = new Set(); for (const z of [...D.curseurs, ...D.bascules, ...D.choix, ...D.points, ...D.touches, ...D.cases, ...D.tuiles, ...D.saisies]) { if (pris.has(z.n) && [...D.touches, ...D.cases, ...D.tuiles, ...D.saisies].includes(z)) throw new ErreurTikz(`Le nom « ${z.n} » sert deux fois.`); pris.add(z.n); }
  if (D.points.some(p => p.espace) && !D.rotation?.el) throw new ErreurTikz('Un point de l’espace attend « %! rotation az el » et un dessin en « 3d view={\\az}{\\el} ».');
  if (D.explore && (!D.vue || D.rotation || D.camera)) throw new ErreurTikz('explore attend une vue « %! vue xmin:xmax ymin:ymax », sans rotation ni caméra.');
  D.proportions ??= imprime && D.couleurs === 'natives'; // et ses proportions, sauf s'il prend les couleurs de la page
  D.simulation = !!(D.etat.length || D.derive.length || D.chaque.length || D.boucle || D.fin || /\\t\b(?!ext)/.test(code.replace(/\\(?:def|foreach)\s*\\t\b[\s\S]*?;/g, '')) && (D.traces.length || D.depart));
  return D;
}
