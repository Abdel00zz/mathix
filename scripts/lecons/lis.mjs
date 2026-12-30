/* Lit une leçon : un dossier, lecon.json, et un fichier texte par chapitre. Rien ici ne touche au navigateur.

   Un chapitre :
     # Titre du chapitre            puis, si l'on veut, une figure de couverture nommée « couverture »
     === tour                       ouvre un morceau ; il paraît quand le précédent est fini
     === tour large                 ses figures prennent toute la largeur (sinon une figure seule se place à droite du texte)
     ## Titre                       un titre dans le morceau
     - élément                      une liste ; | a | b | un tableau (la première ligne est l'en-tête)
     ::: Définition                 un encadré, fermé par :::
     ```tikz roue                   une figure nommée, avec ses directives « %! »

   Dans une phrase :
     [[juste|faux|faux::pourquoi]]  un trou à choix ; après « :: », le mot qui aide
     [[=360]]                       un trou à écrire, jugé par sa valeur
     {{roue.n 6:40:2}}              un nombre à faire glisser, relié à la variable n de la figure roue
     ((bleu rayon|roue.vu=1))       un mot qui éclaire une partie de la figure
     <<tangente|définition>>        un mot expliqué
     {>Rejouer|roue: u=0 | u=1}     un bouton qui anime la figure
     {=roue: $\num{\p}$}            une valeur lue dans la figure, toujours à jour */

const SIGNES = /\$(?:\\.|[^$\\])*\$|\[\[[\s\S]+?\]\]|\{\{[\s\S]+?\}\}|\(\([\s\S]+?\|[\w.=\-, ]+\)\)|<<[\s\S]+?>>|\{>(?:\$(?:\\.|[^$\\])*\$|[^{}$])+\}|\{=\w+:(?:\$(?:\\.|[^$\\])*\$|[^{}$])+\}|\*\*[\s\S]+?\*\*/g;
const COULEURS = ['bleu', 'violet', 'orange', 'rouge', 'cyan', 'rose', 'gris'];
const faute = (ou, quoi) => { throw new Error(`Leçon, ${ou} : ${quoi}`); };

/** Une phrase → ses morceaux : { t: 'texte' | 'choix' | 'nombre' | 'molette' | 'pastille' | 'mot' | 'geste' | 'vif' | 'gras', … }. */
export function phrase(s, ou = 'phrase') {
  const R = [];
  s = s.replace(/\$ (?=(?:cm|m|km|mm|DH|h|min|s|kg|L)\b)/g, '$\u00a0'); // une unité reste avec son nombre
  let i = 0, texte = '';
  const verse = () => { if (texte) R.push({ t: 'texte', x: texte }); texte = ''; };
  for (const m of s.matchAll(SIGNES)) {
    texte += s.slice(i, m.index);
    const z = m[0]; let q; i = m.index + z.length;
    if (z[0] === '$') { texte += z; continue; }
    verse();
    if (z.startsWith('[[=')) R.push({ t: 'nombre', attend: z.slice(3, -2).trim() });
    else if (z.startsWith('[[')) {
      const [juste, ...L] = z.slice(2, -2).split('|').map(x => x.trim());
      if (!L.length) faute(ou, `un trou à choix attend au moins une réponse fausse : ${z}`);
      const faux = L.map(x => { const [a, b] = x.split('::').map(y => y.trim()); return { x: a, avis: b || '' }; });
      if (new Set([juste, ...faux.map(f => f.x)]).size !== faux.length + 1) faute(ou, `deux réponses identiques : ${z}`);
      R.push({ t: 'choix', juste, faux });
    } else if (z.startsWith('{{')) {
      q = /^(\w+)\.(\w+)\s+(-?[\d.]+):(-?[\d.]+):([\d.]+)$/.exec(z.slice(2, -2).trim()); if (!q) faute(ou, `nombre à glisser illisible : ${z}`);
      R.push({ t: 'molette', fig: q[1], n: q[2], min: +q[3], max: +q[4], pas: +q[5] });
    } else if (z.startsWith('((')) {
      q = /^(?:(\w+)\s+)?([\s\S]+)\|(\w+)\.(\w+)=(-?[\d.]+)$/.exec(z.slice(2, -2)); if (!q) faute(ou, `mot relié illisible : ${z}`);
      if (q[1] && !COULEURS.includes(q[1])) { q[2] = `${q[1]} ${q[2]}`; q[1] = null; }
      R.push({ t: 'pastille', c: q[1] || 'bleu', x: q[2].trim(), fig: q[3], n: q[4], v: +q[5] });
    } else if (z.startsWith('<<')) { const k = z.indexOf('|'); if (k < 0) faute(ou, `mot expliqué illisible : ${z}`); R.push({ t: 'mot', x: z.slice(2, k).trim(), def: z.slice(k + 1, -2).trim() }); }
    else if (z.startsWith('{>')) { q = /^\{>([^|]+)\|\s*(\w+)\s*:\s*([\s\S]+)\}$/.exec(z); if (!q) faute(ou, `bouton illisible : ${z}`); R.push({ t: 'geste', x: q[1].trim(), fig: q[2], film: q[3].trim() }); }
    else if (z.startsWith('{=')) { q = /^\{=(\w+):\s*([\s\S]+)\}$/.exec(z); R.push({ t: 'vif', fig: q[1], x: q[2] }); }
    else R.push({ t: 'gras', x: z.slice(2, -2) });
  }
  texte += s.slice(i); verse();
  return R;
}
const lien = z => (['molette', 'pastille', 'geste', 'vif'].includes(z.t) ? z.fig : null);

/** Le texte d'un chapitre → { titre, couverture, morceaux: [{ id, forme, buts, L: […] }] }. */
export function chapitre(source, nom = 'chapitre') {
  const lignes = source.replace(/\r/g, '').split('\n'), C = { titre: '', couverture: null, morceaux: [] }, figures = new Map(), liens = [];
  let M = null, i = 0;
  const bloc = b => { if (!M) faute(nom, `texte avant le premier « === » : ${JSON.stringify(b).slice(0, 80)}`); M.L.push(b); return b; };
  const dit = (s, ou) => { const P = phrase(s, `${nom}, ${ou}`); for (const z of P) { if (z.t === 'choix' || z.t === 'nombre') z.id = `${M.id}-${++M.trous}`; if (lien(z)) liens.push([lien(z), ou]); } return P; };
  while (i < lignes.length) {
    const l = lignes[i], s = l.trim(); let q;
    if (!s) { i++; continue; }
    if ((q = /^# (.+)$/.exec(l))) { C.titre = q[1].trim(); i++; continue; }
    if ((q = /^=== ([\w-]+)(?:\s+(large))?$/.exec(s))) {
      if (C.morceaux.some(m => m.id === q[1])) faute(nom, `morceau en double : ${q[1]}`);
      C.morceaux.push((M = { id: q[1], forme: q[2] || '', trous: 0, buts: 0, L: [] })); i++; continue;
    }
    if ((q = /^```tikz\s+(\w+)(?:\s+(\d+))?$/.exec(s))) {
      const debut = ++i; while (i < lignes.length && lignes[i].trim() !== '```') i++;
      const f = { t: 'figure', nom: q[1], haut: +q[2] || 0, code: lignes.slice(debut, i).join('\n') }; i++;
      if (figures.has(f.nom)) faute(nom, `figure en double : ${f.nom}`); figures.set(f.nom, f);
      if (f.nom === 'couverture' && !M) { C.couverture = f; continue; }
      f.buts = (f.code.match(/^\s*%!\s*mission\b/gm) || []).length; bloc(f); if (f.buts) M.buts++; continue;
    }
    if ((q = /^## (.+)$/.exec(s))) { bloc({ t: 'titre', x: q[1].trim() }); i++; continue; }
    if ((q = /^:::\s*(.+)$/.exec(s))) {
      const b = bloc({ t: 'cadre', titre: q[1].trim(), L: [] }); i++;
      while (i < lignes.length && lignes[i].trim() !== ':::') { if (lignes[i].trim()) b.L.push(dit(lignes[i].trim(), M.id)); i++; }
      i++; continue;
    }
    if (s.startsWith('- ')) { const b = bloc({ t: 'liste', L: [] }); while (lignes[i]?.trim().startsWith('- ')) b.L.push(dit(lignes[i++].trim().slice(2), M.id)); continue; }
    if (s.startsWith('| ')) { const b = bloc({ t: 'table', L: [] }); while (lignes[i]?.trim().startsWith('| ')) b.L.push(lignes[i++].trim().replace(/^\| | \|$/g, '').split(' | ').map(x => dit(x.trim(), M.id))); continue; }
    if (/^(===|```|:::|#)/.test(s)) faute(nom, `ligne ${i + 1} illisible : ${s}`);
    const P = [s]; i++; while (lignes[i]?.trim() && !/^(===|```|:::|#|- |\| )/.test(lignes[i].trim())) P.push(lignes[i++].trim());
    if (!M) faute(nom, `texte avant le premier « === » : ${s.slice(0, 60)}`);
    bloc({ t: 'texte', P: dit(P.join(' '), M.id) });
  }
  for (const [f, ou] of liens) if (!figures.has(f)) faute(nom, `${ou} parle d’une figure inconnue : ${f}`);
  if (!C.titre) faute(nom, 'il manque « # Titre »');
  for (const m of C.morceaux) { m.buts += m.trous; const F = m.L.filter(b => b.t === 'figure'); if (!m.forme) m.forme = F.length === 1 ? 'duo' : 'seul'; }
  return C;
}
/** Le texte seul d'un chapitre, pour compter ses mots. */
export const mots = C => C.morceaux.flatMap(m => m.L).flatMap(b => (b.t === 'texte' ? [b.P] : b.t === 'table' ? b.L.flat() : b.L || [])).flat().map(z => z.x || z.juste || '').join(' ').split(/\s+/).filter(Boolean).length;
