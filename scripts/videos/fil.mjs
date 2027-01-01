/* Le fil : un seul trait traverse la page. C'est la barre du temps, il vibre avec le son, ses étoiles sont les chapitres,
   et le point lumineux qui le parcourt lance ou arrête le film. */
import { cree, bouton, calme, rem } from './outils.mjs';

const mn = t => `${Math.floor(t / 60)}:${String(Math.floor(t % 60)).padStart(2, '0')}`;

/** hote : où poser le fil ; durees : celles des chapitres ; onde(l) : remplit `l` du son entendu, ou rend faux ;
    vise(t, {debut, fin}) : l'élève demande un instant ; bascule() : il touche la perle ; survole(t) : sa souris passe sur le fil. */
export function monteFil(hote, { durees, onde, vise, bascule, survole }) {
  const boite = cree('div', 'fil', hote), toile = cree('canvas', '', boite), g = toile.getContext('2d'), total = durees.reduce((a, b) => a + b, 0);
  const piste = cree('div', 'piste', boite); piste.tabIndex = 0; for (const [n, v] of Object.entries({ role: 'slider', 'aria-label': 'Moment de la vidéo', 'aria-valuemin': 0, 'aria-valuemax': Math.round(total) })) piste.setAttribute(n, v);
  // La perle : un triangle qui s'ouvre en deux barres. En lecture elle se fait petite ; la souris qui bouge la rouvre.
  const astre = bouton('astre', boite, '<span class="signe-lecture" aria-hidden="true"><i></i><i></i></span>', () => { astre.classList.remove('touche'); void astre.offsetWidth; astre.classList.add('touche'); bascule(); });
  let repos = 0; const ouvre = () => { if (!repos) astre.classList.add('ouvert'); clearTimeout(repos); repos = setTimeout(() => { repos = 0; astre.classList.remove('ouvert'); }, 2200); };
  for (const e of ['pointermove', 'pointerdown']) hote.parentNode.addEventListener(e, ouvre, { passive: true });
  let tenu = null, voulu = null, image = 0, borne = total, seconde = -1;
  let etat = '', t = 0, joue = false, force = 0, rendez = 0, finis = [], L = 0, H = 0, D = 1, E = 1, eveil = 0;
  const son = new Float32Array(1024), bouts = durees.map((s => d => (s += d))(0)), x = u => 26 * E + (L - 52 * E) * u / total;
  function taille() { const r = boite.getBoundingClientRect(); D = Math.min(3, devicePixelRatio || 1); L = r.width; H = r.height; E = rem(boite) / 16; toile.width = Math.round(L * D); toile.height = Math.round(H * D); peins(performance.now()); }
  function peins(ms) {
    const xp = x(tenu ?? t), y0 = H / 2, entendu = onde(son); force += ((joue ? 1 : 0) - force) * 0.07; if (force < 0.004) force = 0;
    let fort = 0; if (entendu) for (let i = 0; i < 1024; i += 8) fort = Math.max(fort, Math.abs(son[i]));
    const vivant = entendu && fort > 0.004, elan = vivant && !calme() ? Math.min(1, 0.35 + fort * 5) : 0, large = Math.min(150, L * 0.2);
    const y = u => { const d = (u - xp) / large, e = Math.exp(-2.4 * d * d); if (e < 0.004) return y0; const k = Math.round(512 + d * 250), v = vivant ? son[Math.max(0, Math.min(1023, k))] / Math.max(0.05, fort) : 0; return y0 + H * 0.3 * e * (elan * v + (vivant || calme() ? 0 : 0.42 * force * Math.sin(u * 0.085 - ms * 0.005))); };
    g.setTransform(D, 0, 0, D, 0, 0); g.clearRect(0, 0, L, H); g.lineCap = g.lineJoin = 'round';
    const trait = (a, b, style, w) => { g.beginPath(); for (let u = a; u < b; u += 2) g.lineTo(u, y(u)); g.lineTo(b, y(b)); g.strokeStyle = style; g.lineWidth = w * E; g.stroke(); };
    // Le fil sort de la nuit à gauche et y retourne à droite.
    const loin = g.createLinearGradient(0, 0, L, 0); loin.addColorStop(0, '#9db4dc00'); loin.addColorStop(0.06, '#9db4dc66'); loin.addColorStop(0.94, '#9db4dc66'); loin.addColorStop(1, '#9db4dc00'); trait(0, L, loin, 1.3);
    const fait = g.createLinearGradient(0, 0, Math.max(xp, 1), 0); fait.addColorStop(0, '#75ddff00'); fait.addColorStop(Math.min(0.5, 40 / Math.max(xp, 80)), '#75ddffcc'); fait.addColorStop(1, '#ffe7b0'); trait(0, xp, fait, 2);
    bouts.forEach((b, i) => { if (i === bouts.length - 1) return; const u = x(b), v = y(u), ok = finis[i]; if (Math.abs(u - xp) < 15) return; if (ok) { const h = g.createRadialGradient(u, v, 0, u, v, 11); h.addColorStop(0, '#ffca5caa'); h.addColorStop(1, '#ffca5c00'); g.fillStyle = h; g.fillRect(u - 11, v - 11, 22, 22); } g.beginPath(); g.arc(u, v, E * (ok ? 3.4 : 4.2), 0, 7); g.fillStyle = ok ? '#ffe2a0' : '#0b1433'; g.fill(); if (!ok) { g.strokeStyle = '#b9cbeb'; g.lineWidth = 1.4; g.stroke(); } });
    astre.style.transform = `translate(${xp}px,${y(xp)}px)`;
  }
  function boucle(ms) { rendez = 0; if (document.hidden) return; peins(ms); if (joue || force > 0 || ms < eveil) rendez = requestAnimationFrame(boucle); }
  const reveille = (s = 0) => { eveil = Math.max(eveil, performance.now() + 1000 * s); if (!rendez) rendez = requestAnimationFrame(boucle); };
  const lieu = e => { const r = boite.getBoundingClientRect(); return Math.max(0, Math.min(1, (e.clientX - r.left - 26 * E) / (r.width - 52 * E))) * total; };
  // La perle suit le doigt tout de suite ; le film, une fois par image. Elle s'arrête à la question qui attend sa réponse.
  const tire = e => { tenu = Math.min(borne, lieu(e)); reveille(0.1); return tenu; };
  piste.addEventListener('pointerdown', e => { if (e.button) return; piste.setPointerCapture(e.pointerId); vise(tire(e), { debut: true }); });
  piste.addEventListener('pointermove', e => { if (tenu === null) { survole(lieu(e)); return; } voulu = tire(e); if (!image) image = requestAnimationFrame(() => { image = 0; if (tenu !== null) vise(voulu, {}); }); });
  piste.addEventListener('pointerleave', () => { if (tenu === null) survole(null); });
  const lache = e => { if (tenu === null) return; const u = e.type === 'pointerup' ? tire(e) : tenu; t = u; tenu = null; vise(u, { fin: true }); };
  for (const n of ['pointerup', 'pointercancel']) piste.addEventListener(n, lache);
  new ResizeObserver(taille).observe(boite); taille();
  return {
    boite, reveille,
    /** L'instant `u` sur l'écran : { x, y }. */
    lieu(u) { const r = boite.getBoundingClientRect(); return { x: r.left + x(u), y: r.top + r.height / 2 }; },
    /** Au-delà de `u`, une question attend : la perle n'y va pas. */
    borne(u) { borne = u; },
    /** Le chapitre demandé s'ouvre : la perle le montre s'il se fait attendre. */
    attend(oui) { astre.classList.toggle('attend', oui); },
    /** t : l'instant dans toute la vidéo ; joue ; nom : ce que fait la perle ; chapitre : ce qu'annonce la barre. */
    pose(u, v) {
      t = u; joue = v.joue; const cle = `${joue}${v.nom}`, s = Math.round(u);
      if (cle !== etat) { etat = cle; astre.dataset.icone = joue ? 'pause' : 'joue'; astre.ariaLabel = astre.title = v.nom; }
      if (s !== seconde) { seconde = s; piste.setAttribute('aria-valuenow', s); piste.setAttribute('aria-valuetext', `${mn(u)}, ${v.chapitre}`); }
      reveille(joue ? 0 : 0.1);
    },
    finis(l) { finis = l; reveille(0.1); },
  };
}
