/* L'avancée de l'élève, rangée dans ce navigateur et nulle part ailleurs. Deux rangements : `cle`, ses réponses ;
   `cle-position`, la phrase où il s'est arrêté. Sans rangement possible (navigation privée), la page s'en souvient le temps de la visite. */
const lis = k => { try { return JSON.parse(localStorage.getItem(k)); } catch { return null; } };
const garde = (k, s) => { try { localStorage.setItem(k, s); } catch { /* rangement fermé ou plein */ } };

/** Ce qui fait avancer l'élève, chapitre par chapitre : les questions de fin ; dans une leçon qui n'en a aucune, les pauses du film. */
export function jalons(chapitres) {
  const fin = chapitres.some(c => c.questions.length);
  return chapitres.map(c => (fin ? c.questions.map((_, i) => `${c.id}-${i}`) : (c.reflexions ?? []).map((_, i) => `${c.id}-p${i}`)));
}

/** surReponses() : un autre onglet vient de changer les réponses. */
export function ouvreProgression(cle, chapitres, { signal, surReponses } = {}) {
  const connues = new Set(jalons(chapitres).flat());
  // Un rangement abîmé, ou une question retirée depuis, ne doit ni bloquer la page ni fausser le compte.
  const nettes = l => Object.fromEntries(Object.entries(l && typeof l === 'object' ? l : {}).filter(([n, v]) => connues.has(n) && (v === 1 || v === 2 || v === 3)));
  const P = lis(`${cle}-position`);
  let faits = nettes(lis(cle)), point = P && typeof P === 'object' ? P : null, ecrit = '';
  addEventListener('storage', e => {
    if (e.key !== cle) return;
    let l = null; try { l = JSON.parse(e.newValue); } catch { /* illisible : rien n'est fait */ }
    faits = nettes(l); surReponses?.();
  }, { signal });
  return {
    get faits() { return faits; },
    get point() { return point; },
    /** Retient la réponse à une question : 1 du premier coup, 2 après une erreur, 3 montrée. Deux onglets ouverts ne s'effacent pas. */
    note(nom, valeur) { faits = { ...nettes(lis(cle)), ...faits, [nom]: valeur }; garde(cle, JSON.stringify(faits)); },
    efface() { faits = {}; garde(cle, '{}'); },
    /** Retient l'endroit ; n'écrit que s'il a changé. */
    place(p) { point = p; const s = JSON.stringify(p); if (s !== ecrit) garde(`${cle}-position`, ecrit = s); },
  };
}

/** Où reprendre. Un chapitre refait depuis la dernière visite (sa durée a changé) reprend à son début ; sans endroit connu,
    le premier chapitre à terminer. Rend null pour une première visite. */
export function retrouvePosition(chapitres, point, attend) {
  const premier = chapitres.findIndex((_, n) => attend(n) >= 0);
  const termine = premier < 0;
  const debut = n => ({ n, temps: 0, mode: 'film' }), voix = v => (v ? { voix: v } : {});
  const suite = n => n < chapitres.length ? debut(n) : { ...debut(0), mode: 'bilan' };
  const n = chapitres.findIndex(c => c.id === point?.chapitre);
  if (n >= 0 && (termine || n <= premier)) {
    const { mode, temps, duree } = point, meme = duree === undefined || Math.abs(duree - chapitres[n].duree) < .01;
    if (mode === 'film' && Number.isFinite(temps)) return meme && temps >= 0 && temps <= chapitres[n].duree ? { n, temps, mode, ...voix(point.voix) } : debut(n);
    if (mode === 'reflexion' && meme && Number.isFinite(temps) && temps >= 0 && temps < chapitres[n].duree) return { n, temps, mode };
    if (mode === 'question') {
      const question = meme && Number.isInteger(point.question) && chapitres[n].questions[point.question] ? point.question : attend(n);
      return question < 0 ? suite(n + 1) : { n, mode, temps: chapitres[n].duree, question, ...voix(meme && point.voix) };
    }
    if (mode === 'bilan' && termine) return suite(chapitres.length);
  }
  if (termine && chapitres.some(c => c.questions.length)) return suite(chapitres.length);
  // Une ouverture sans question ne se saute pas : rien ne dit qu'elle a été vue.
  if (chapitres.slice(0, Math.max(0, premier)).some(c => c.questions.length)) return debut(premier);
  return null;
}
