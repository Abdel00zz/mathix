/* « %! verifie » : les objectifs se jugent quand l'élève le demande, jamais au passage.
   Un verdict vaut pour la réponse affichée : dès que l'élève la change, il s'efface et le bouton revient. */
import { compile } from '../expression.js';
import { Env } from '../etat.js';
import { html } from '../texte.js';
import { h } from './outils.js';

export function construisVerdict(figure) {
  const D = figure.D;
  figure.verdict = null;
  figure.essais = 0;
  figure.aVerifier = false;
  figure.bVerifier = figure.lConseil = null;
  if (!D.verifie || figure.o.fixe) return;
  figure.pretAVerifier = D.verifie.si ? compile(D.verifie.si) : null;
  figure.conseils = D.conseils.map((c) => ({ t: c.t, f: c.si ? compile(c.si) : null }));
  figure.lConseil = h('p', 'mt-conseil', h('li', 'mt-avis', figure.buts));
  figure.lConseil.setAttribute('role', 'status');
  if (!figure.o.commandes) return; // la page appelle elle-même figure.verifie()
  const b = (figure.bVerifier = h('button', 'mt-bouton mt-verifier', figure.barre, html(D.verifie.nom)));
  b.type = 'button';
  b.addEventListener('click', () => verifie(figure));
}
/** Juge la réponse affichée. Renvoie { juste, essais, missions: [{ texte, ok }] }, ou null sans « %! verifie ». */
export function verifie(figure) {
  if (!figure.D?.verifie || !figure.missions?.length || figure.fige_) return null;
  const L = figure.ensemble(() => figure.missions.map((m) => !!m.f(figure.env)));
  figure.essais++;
  figure.aVerifier = false;
  figure.verdict = { juste: L.every(Boolean), essais: figure.essais, missions: figure.missions.map((m, i) => ({ texte: m.t, ok: L[i] })) };
  figure.missions.forEach((m, i) => { m.ok = L[i]; });
  for (const m of figure.missions)
    if (m.ok && !m.dite) {
      m.dite = true;
      figure.emet('mission', { texte: m.t, reste: figure.missions.filter((x) => !x.ok).length });
    }
  figure.metsAJour();
  figure.emet('verdict', figure.verdict);
  return figure.verdict;
}
/** L'élève change sa réponse : le verdict précédent ne vaut plus. */
export function rouvre(figure) {
  figure.verdict = null;
  figure.aVerifier = true;
}
export function metsAJourVerdict(figure) {
  const v = figure.verdict;
  figure.missions.forEach((m, i) => {
    m.l.classList.toggle('mt-fait', !!v && v.missions[i].ok);
    m.l.classList.toggle('mt-faux', !!v && !v.missions[i].ok);
  });
  if (figure.bVerifier) figure.bVerifier.disabled = !!figure.fige_ || !figure.aVerifier || !!(figure.pretAVerifier && !figure.pretAVerifier(figure.env));
  // Un seul conseil à la fois : le premier qui s'applique.
  const c = v && !v.juste && figure.conseils.find((x) => !x.f || x.f(figure.env)), t = c ? figure.it.texte(c.t, new Env({ lisVar: (_, n) => figure.lire(n), alea: () => figure.alea() }, {})) : '';
  if (figure.lConseil && figure.dernierConseil !== t) { figure.dernierConseil = t; figure.lConseil.innerHTML = t ? html(t) : ''; }
}
