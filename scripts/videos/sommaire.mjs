import { bouton, calme, cree, dessin } from './outils.mjs';

// Les débuts de partie sont des repères dans le film. Les pauses des exercices
// et les temps de réponse ne s'ajoutent jamais aux temps indiqués ici.
const lettre = n => (n < 26 ? '' : lettre(Math.floor(n / 26) - 1)) + String.fromCharCode(65 + n % 26);
const minute = t => `${Math.floor(t / 60)}:${String(Math.floor(t % 60)).padStart(2,'0')}`;

export function monteSommaire(page, { video, debut, dis, suspend, signal }) {
  const panneau = cree('dialog', 'sommaire', page);
  panneau.setAttribute('aria-labelledby', 'titre-sommaire');
  const haut = cree('header', '', panneau);
  cree('h2', '', haut, 'Sommaire').id = 'titre-sommaire';
  const croix = bouton('fermer', haut, dessin('<path d="m6 6 12 12M6 18 18 6" stroke-width="1.6"/>'), () => quitte());
  croix.setAttribute('aria-label', 'Fermer le sommaire');
  croix.autofocus = true;
  const liste = cree('ol', 'chapitres', panneau);
  const lignes = video.chapitres.map(({ titre, questions, detail }, i) => {
    const li = cree('li', '', liste);
    const b = bouton('chapitre', li, '', () => quitte(i));
    cree('span', 'repere', b).textContent = lettre(i) + '.';
    const texte = cree('span', 'detail', b);
    dis(cree('span', 'nom', texte), titre);
    if (detail) dis(cree('span', 'notions', texte), detail);
    const temps = cree('span', 'minutage', b);
    temps.textContent = minute(debut[i]);
    const etat = cree('span', 'sr', b);
    return { b, etat, li, n: questions.length };
  });
  const bas = cree('footer', 'bas-plan', panneau);
  const avancement = cree('div', 'avancement', bas);
  const compte = cree('span', '', avancement);
  const jauge = cree('progress', '', avancement);
  jauge.setAttribute('aria-label', 'Questions traitées');
  const aide = cree('p', 'aide-plan', bas, 'Les questions donnent accès à la suite.');
  const principal = bouton('action principale', bas, '', () => quitte(null, true));

  let rendre, origine, fermeture = false, dehors = false;
  function ouvre(e) {
    if (panneau.open) return;
    const { actif, limite, faits, finis, libelle, retour } = suspend();
    rendre = retour;
    origine = e.currentTarget;
    origine.setAttribute('aria-expanded', 'true');
    let total = 0, traites = 0;
    lignes.forEach(({ b, etat, li, n }, i) => {
      const c = video.chapitres[i];
      total += n;
      traites += c.questions.filter((_, j) => faits[`${c.id}-${j}`]).length;
      b.disabled = i > limite;
      b.classList.toggle('fini', finis[i]);
      if (i === actif) b.setAttribute('aria-current', 'step');
      else b.removeAttribute('aria-current');
      const info = b.disabled ? 'Disponible après les questions précédentes' : finis[i] ? 'Terminé' : i === actif ? 'Partie en cours' : '';
      li.title = info;
      etat.textContent = info;
    });
    avancement.hidden = !total;
    compte.textContent = `${traites} / ${total} question${total > 1 ? 's' : ''}`;
    jauge.max = total || 1;
    jauge.value = traites;
    aide.hidden = limite === lignes.length - 1;
    principal.textContent = libelle;
    panneau.showModal();
    const b = lignes[actif].b;
    liste.scrollTop = b.offsetTop - (liste.clientHeight - b.offsetHeight) / 2;
  }
  async function quitte(i = null, action = false) {
    if (fermeture || !panneau.open) return;
    fermeture = true;
    if (!calme()) {
      panneau.classList.add('depart');
      await Promise.allSettled(panneau.getAnimations().map(a => a.finished));
    }
    if (signal.aborted) return;
    panneau.close();
    panneau.classList.remove('depart');
    origine.setAttribute('aria-expanded', 'false');
    fermeture = false;
    rendre(i, action);
  }
  panneau.addEventListener('cancel', e => { e.preventDefault(); quitte(); });
  panneau.addEventListener('keydown', e => {
    const sens = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[e.key];
    if (!sens) return;
    const ouverts = lignes.map(l => l.b).filter(b => !b.disabled);
    const i = ouverts.indexOf(e.composedPath()[0]);
    e.preventDefault();
    ouverts[Math.min(ouverts.length - 1, Math.max(0, i + sens))]?.focus();
  });
  const exterieur = e => e.target === panneau && e.clientX >= panneau.getBoundingClientRect().right;
  panneau.addEventListener('pointerdown', e => { dehors = exterieur(e); });
  panneau.addEventListener('click', e => { if (dehors && exterieur(e)) quitte(); dehors = false; });
  signal.addEventListener('abort', () => panneau.close(), { once: true });
  return hote => {
    const b = bouton('action ouvrir-plan', hote, 'Sommaire', ouvre);
    b.setAttribute('aria-haspopup', 'dialog');
    b.setAttribute('aria-expanded', 'false');
    return b;
  };
}
