import { poignee, orbite } from './gestes.js';
import { compile } from '../expression.js';
import { html } from '../texte.js';
import { h, borne } from './outils.js';
import { construisPave } from './pave.js';
import { construisGuide } from './guide.js';
import { construisVerdict, metsAJourVerdict } from './verdict.js';

/** Le bouton de lecture d'un curseur : il va d'un bout à l'autre, s'arrête au toucher, et repart du début une fois au bout. */
function lecteur(figure, c, min, max, l) {
  const b = h('button', 'mt-joue', l);
  b.type = 'button';
  l.classList.add('mt-lisible');
  const joue = () => figure.film?.curseur === c.n && figure.film.marche;
  const etat = () => {
    const m = joue();
    if (b.etat === m) return;
    b.etat = m;
    b.classList.toggle('mt-pause', m);
    b.setAttribute('aria-label', m ? 'Pause' : 'Lire');
  };
  b.addEventListener('click', () => {
    figure.touchee = true;
    if (joue()) figure.arrete();
    else {
      if (figure.V[c.n] >= max - (max - min) * 1e-3) figure.regle({ [c.n]: min });
      const part = (max - figure.V[c.n]) / (max - min || 1);
      const p = figure.anime([{ v: { [c.n]: max }, duree: 1000 * c.lecture * part, allure: 'lineaire' }]);
      if (figure.film) figure.film.curseur = c.n;
      p.then(etat);
    }
    etat();
  });
  etat();
  return etat;
}

/* ---------- commandes ---------- */
export function construis(figure) {
  figure.commandes.innerHTML = '';
  figure.barre.innerHTML = '';
  figure.lignes.innerHTML = '';
  figure.buts.innerHTML = '';
  figure.maj = [];
  figure.bLecture = null;
  const D = figure.D,
    C = figure.o.commandes;
  for (const a of D.affiche) {
    const e = h('p', '', figure.lignes);
    let der;
    const si = a.si && compile(a.si);
    figure.maj.push(() => {
      const vis = !si || !!si(figure.env);
      if (e.hidden === vis) e.hidden = !vis;
      if (!vis) return;
      const t = figure.avecValeurs(a.t);
      if (t !== der) {
        der = t;
        e.innerHTML = html(t);
      }
    });
  }
  if (C)
    for (const c of D.reglages) {
      if (c.t === 'curseur') {
        const l = h('label', 'mt-curseur', figure.commandes),
          min = compile(c.min)(figure.env),
          max = compile(c.max)(figure.env),
          pas = c.pas ? compile(c.pas)(figure.env) : (max - min) / 200;
        const joue = c.lecture ? lecteur(figure, c, min, max, l) : null;
        h('span', 'mt-nom', l, html(c.nom));
        const i = h('input', '', l),
          v = h('output', '', l);
        i.type = 'range';
        i.min = 0;
        i.max = Math.round((max - min) / pas);
        i.step = 1;
        i.setAttribute('aria-label', c.nom.replace(/[$\\{}]/g, ''));
        const dec = Math.min(
          4,
          Math.max(
            0,
            Math.ceil(-Math.log10(pas) - 1e-9) +
              (/[1-9]$/.test(String(+(pas * 10 ** Math.ceil(-Math.log10(pas))).toFixed(6))) &&
              +(pas * 10 ** Math.ceil(-Math.log10(pas) - 1e-9)).toFixed(6) % 1
                ? 1
                : 0)
          )
        );
        i.addEventListener('input', () => {
          figure.arrete();
          figure.V[c.n] = +(min + +i.value * pas).toFixed(10);
          figure.manipule();
          figure.emet('change', figure.variables);
        });
        figure.maj.push(() => {
          joue?.();
          const q = Math.round((figure.V[c.n] - min) / pas);
          if (+i.value !== q) i.value = q;
          i.style.setProperty('--q', borne((figure.V[c.n] - min) / (max - min || 1), 0, 1));
          const t = `$${figure.it.nombre(figure.V[c.n], dec)}$`;
          if (v._t !== t) {
            v._t = t;
            v.innerHTML = html(t);
          }
        });
      } else if (c.t === 'bascule') {
        const l = h('label', 'mt-bascule', figure.commandes),
          i = h('input', '', l);
        i.type = 'checkbox';
        h('span', '', l, html(c.nom));
        i.addEventListener('change', () => {
          figure.V[c.n] = i.checked ? 1 : 0;
          figure.marque();
          figure.emet('change', figure.variables);
        });
        figure.maj.push(() => {
          const q = !!figure.V[c.n];
          if (i.checked !== q) i.checked = q;
        });
      } else if (c.t === 'choix') {
        const g = h('div', 'mt-choix', figure.commandes);
        g.setAttribute('role', 'group');
        const B = c.noms.map((n, j) => {
          const b = h('button', '', g, html(n));
          b.type = 'button';
          b.addEventListener('click', () => {
            figure.V[c.n] = j + 1;
            figure.marque();
            figure.emet('change', figure.variables);
          });
          return b;
        });
        figure.maj.push(() => B.forEach((b, j) => b.setAttribute('aria-pressed', figure.V[c.n] === j + 1)));
      } else {
        const b = h('button', 'mt-bouton', figure.commandes, html(c.nom)),
          a = c.a.map(([n, s]) => [n, compile(s)]);
        b.type = 'button';
        b.addEventListener('click', () => {
          const L = a.map(([n, f]) => [n, f(figure.env)]);
          for (const [n, x] of L) figure.V[n] = x;
          for (const t of figure.traces) t.coupe = true;
          figure.marque();
          figure.emet('change', figure.variables);
        });
      }
    }
  if (C && figure.sim) {
    const B = (c, t, f) => {
      const b = h('button', 'mt-bouton ' + c, figure.barre, t);
      b.type = 'button';
      b.addEventListener('click', f);
      return b;
    };
    figure.bLecture = B('mt-lecture', 'Lancer', () => {
      figure.touchee = true;
      figure.enMarche ? figure.pause() : figure.joue();
    });
    B('', 'Pas à pas', () => {
      figure.pause();
      figure.avance(0.05 * figure.D.vitesse);
    });
    B('', 'Recommencer', () => {
      const m = figure.enMarche;
      figure.pause();
      figure.recommence();
      if (m) figure.joue();
    });
  }
  figure.missions = (figure.o.fixe ? [] : D.missions).map((m) => {
    const l = h('li', '', figure.buts, html(m.t));
    return { ...m, f: compile(m.c), l, ok: false };
  });
  construisVerdict(figure);
  construisPave(figure);
  construisGuide(figure);
  /* poignées */
  figure.r.mains.innerHTML = '';
  if (figure.o.fixe) {
    for (const n in figure.P) poignee(figure, n, true);
    return;
  }
  for (const n in figure.P) poignee(figure, n);
  figure.r.boite.classList.toggle('mt-orbite', !!D.rotation);
  orbite(figure, D.rotation);
}
export function majBarre(figure) {
  if (figure.bLecture) {
    figure.bLecture.textContent = figure.enMarche ? 'Pause' : figure.sim && figure.sim.finie ? 'Relancer' : 'Lancer';
  }
}
export function metsAJour(figure) {
  if (figure.maj.length)
    figure.ensemble(() => {
      for (const f of figure.maj) f();
    });
  if (figure.D.verifie) { figure.ensemble(() => metsAJourVerdict(figure)); return; }
  if (figure.tenue) return; // une tuile encore en main n'est pas une réponse
  for (const m of figure.missions)
    if (!m.ok && figure.touchee && m.f(figure.env)) {
      m.ok = true;
      m.l.classList.add('mt-fait');
      figure.emet('mission', { texte: m.t, reste: figure.missions.filter((x) => !x.ok).length });
    }
}
