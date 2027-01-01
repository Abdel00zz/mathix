/* Le formulaire d'un morceau de leçon : il suit la forme des données, quel que soit le type de question. */
import { ech } from '../express/editeur-python.js';

const NOMS = {
  texte: 'Question', avant: 'Avant la réponse', attend: 'Réponse attendue', revoir: 'Passage à revoir', erreurs: 'Erreurs prévues', sinon: 'Toute autre réponse', bravo: 'Après la bonne réponse',
  options: 'Réponses proposées', x: 'Réponse', ok: 'Bonne réponse', avis: 'Explication', vaut: 'Si l’élève écrit', lignes: 'Lignes à compléter', tuiles: 'Étiquettes', juste: 'Bonnes étiquettes, dans l’ordre',
  point: 'Point à tirer', repere: 'Repère : origine et unités', cibles: 'Bonnes places', en: 'Si le point est en', titre: 'Titre', sous: 'Sous-titre', consigne: 'Consigne', scene: 'Fichier de la scène',
  animation: 'Objet animé', mesure: 'Curseur', duree: 'Durée, en secondes', definition: 'Définition de l’image', retenir: 'À retenir', mots: 'Mots traduits', affiche: 'Image d’ouverture : chapitre, seconde',
  libelles: 'Annonces propres à la leçon', propriete: 'Propriété', lexiqueMathematique: 'Lexique mathématique complet', experience: 'Expérience finale',
};
export const TYPES_QUESTION = { choix: 'Choisir une réponse', ecrire: 'Écrire un nombre ou une formule', completer: 'Compléter un calcul', toucher: 'Toucher plusieurs réponses', image: 'Placer un point sur l’image' };
const NEUVES = {
  choix: { options: [{ x: '', ok: true }, { x: '', avis: '' }, { x: '', avis: '' }] },
  toucher: { options: [{ x: '', ok: true }, { x: '', ok: true }, { x: '', avis: '' }] },
  ecrire: { avant: '', attend: '', erreurs: [{ vaut: '', avis: '' }], sinon: '' },
  completer: { lignes: ['$A$ & $=$[[0]]'], tuiles: ['', ''], juste: [''], avis: [''] },
  image: { point: 'M', repere: [0, 0, 1, 1], cibles: [[0, 0]], erreurs: [{ en: [0, 0], avis: '' }], sinon: '' },
};
export const questionNeuve = (type) => ({ type, texte: '', revoir: 0, ...structuredClone(NEUVES[type]), bravo: '' });

const nombres = (v) => Array.isArray(v) && v.length > 0 && v.every((x) => typeof x === 'number');
/** Une valeur vide de la même forme, pour « Ajouter ». */
const vide = (v) => (typeof v === 'string' ? '' : typeof v === 'number' ? 0 : typeof v === 'boolean' ? false : Array.isArray(v) ? v.map(vide) : Object.fromEntries(Object.entries(v).filter(([c]) => c !== 'ok').map(([c, x]) => [c, vide(x)])));
const lisChemin = (o, c) => c.reduce((x, k) => x?.[k], o);

/** Le HTML d'une valeur. `passages` : les phrases du chapitre, pour choisir celle qu'on revoit. `formule(s)` : le texte composé. */
function champ(nom, v, c, o) {
  const d = ech(JSON.stringify(c)), libelle = typeof nom === 'number' ? '' : `<span class="lec-nom">${ech(NOMS[nom] ?? nom)}</span>`;
  if (nom === 'revoir') return `<label class="lec-champ">${libelle}<select data-c="${d}" data-t="nombre">${o.passages.map((p, i) => `<option value="${i}"${i === v ? ' selected' : ''}>${i + 1}. ${ech(p.slice(0, 80))}</option>`).join('') || `<option value="${v}">${v + 1}</option>`}</select></label>`;
  if (typeof v === 'string') return `<label class="lec-champ">${libelle}<textarea rows="1" data-c="${d}" data-t="texte">${ech(v)}</textarea><span class="lec-lu">${/[$\\]/.test(v) ? o.formule(v) : ''}</span></label>`;
  if (typeof v === 'number') return `<label class="lec-champ">${libelle}<input type="number" step="any" data-c="${d}" data-t="nombre" value="${v}"></label>`;
  if (typeof v === 'boolean') return `<label class="lec-case"><input type="checkbox" data-c="${d}" data-t="case"${v ? ' checked' : ''}> ${ech(NOMS[nom] ?? nom)}</label>`;
  if (nombres(v)) return `<label class="lec-champ">${libelle}<input data-c="${d}" data-t="liste" value="${ech(v.join(' ; '))}"></label>`;
  if (c[0] === 'mots' && c.length === 2) return `<div class="lec-paire">${v.map((x, i) => `<input data-c="${ech(JSON.stringify([...c, i]))}" data-t="texte" value="${ech(x)}"${i ? ' dir="auto" aria-label="En arabe"' : ' aria-label="Mot"'}>`).join('')}</div>`;
  if (Array.isArray(v)) {
    const plus = `<button type="button" class="btn sm" data-f="ajoute" data-c="${d}">Ajouter</button>`;
    return `<fieldset class="lec-liste"><legend>${ech(NOMS[nom] ?? '')}</legend>${v.map((x, i) => `<div class="lec-rang">${champ(i, x, [...c, i], o)}<button type="button" class="ib lec-ote" data-f="ote" data-c="${ech(JSON.stringify([...c, i]))}" aria-label="Retirer">×</button></div>`).join('')}${plus}</fieldset>`;
  }
  const cles = Object.entries(v);
  if ('x' in v && !('ok' in v)) cles.push(['ok', false]); // toute réponse proposée peut devenir la bonne
  return `<div class="lec-groupe">${cles.map(([k, x]) => champ(k, x, [...c, k], o)).join('')}</div>`;
}

/**
 * Affiche dans `hote` les champs `cles` de `objet`, modifié sur place. `surChange(structure)` est appelé après chaque changement ;
 * `structure` est vrai quand une ligne a été ajoutée ou retirée.
 */
export function monteFormulaire(hote, objet, { cles = Object.keys(objet), passages = [], formule = ech, surChange }) {
  const o = { passages, formule }, peins = () => { hote.innerHTML = cles.filter((k) => k in objet).map((k) => champ(k, objet[k], [k], o)).join(''); };
  const met = (c, v) => { lisChemin(objet, c.slice(0, -1))[c.at(-1)] = v; };
  hote.oninput = hote.onchange = (e) => {
    const el = e.target, t = el.dataset.t; if (!t) return;
    const c = JSON.parse(el.dataset.c);
    if (t === 'texte') {
      // Une paire [mot, arabe] ou un champ simple : toujours une chaîne.
      met(c, el.value);
      const lu = el.parentNode.querySelector('.lec-lu'); if (lu) lu.innerHTML = /[$\\]/.test(el.value) ? formule(el.value) : '';
    } else if (t === 'nombre') { if (el.value === '' || !Number.isFinite(+el.value)) return; met(c, +el.value); }
    else if (t === 'case') {
      if (c.at(-1) !== 'ok') met(c, el.checked);
      else { const r = lisChemin(objet, c.slice(0, -1)); if (el.checked) { r.ok = true; if (!r.avis) delete r.avis; } else { delete r.ok; r.avis ??= ''; } peins(); }
    } else {
      const l = el.value.split(/[;\s]+/).filter(Boolean).map((x) => +x.replace(',', '.')), faux = !l.length || l.some((x) => !Number.isFinite(x));
      el.toggleAttribute('aria-invalid', faux); if (faux) return;
      met(c, l);
    }
    surChange(false);
  };
  hote.onclick = (e) => {
    const b = e.target.closest('button[data-f]'); if (!b) return;
    const c = JSON.parse(b.dataset.c);
    if (b.dataset.f === 'ote') lisChemin(objet, c.slice(0, -1)).splice(c.at(-1), 1);
    else { const l = lisChemin(objet, c); l.push(l.length ? vide(l.at(-1)) : c.at(-1) === 'mots' ? ['', ''] : c.at(-1) === 'erreurs' ? ('repere' in objet ? { en: [0, 0], avis: '' } : { vaut: '', avis: '' }) : c.at(-1) === 'options' ? { x: '', avis: '' } : ''); }
    peins(); surChange(true);
    if (b.dataset.f === 'ajoute') hote.querySelector(`[data-f="ajoute"][data-c='${b.dataset.c}']`)?.previousElementSibling?.querySelector('textarea, input')?.focus();
  };
  peins();
}
