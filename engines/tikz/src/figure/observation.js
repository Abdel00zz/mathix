import { visibilite } from './horloge.js';
import { oublieMesures } from '../rendu.js';

/* ---------- vie de la figure ---------- */
export function observe(figure) {
  figure.O = [];
  // Le déplacement de la fenêtre vers un autre écran peut changer la densité sans redimensionner la figure.
  if (typeof matchMedia === 'function') {
    let mq;
    const surveille = () => {
      mq?.removeEventListener?.('change', change);
      mq = matchMedia('(resolution: ' + (globalThis.devicePixelRatio || 1) + 'dppx)');
      mq.addEventListener?.('change', change);
    };
    const change = () => {
      if (figure.mort) return;
      surveille();
      figure.r.cale();
      figure.marque();
    };
    surveille();
    figure.O.push({ disconnect: () => mq.removeEventListener?.('change', change) });
  }
  if (typeof ResizeObserver !== 'undefined') {
    const r = new ResizeObserver(() => {
      if (figure.at) return;
      figure.at = requestAnimationFrame(() => {
        figure.at = 0;
        figure.taille();
      });
    });
    r.observe(figure.racine);
    figure.O.push(r);
  }
  if (typeof IntersectionObserver !== 'undefined' && figure.o.pauseHorsEcran) {
    const i = new IntersectionObserver(
      (l) => {
        visibilite(figure, l[l.length - 1].isIntersecting);
      },
      { rootMargin: '120px' }
    );
    i.observe(figure.racine);
    figure.O.push(i);
  }
  if (figure.o.theme === 'auto' && typeof MutationObserver !== 'undefined') {
    const f = () => {
        figure.theme();
        clearTimeout(figure.tth);
        figure.tth = setTimeout(() => !figure.mort && figure.theme(), 380);
      },
      m = new MutationObserver(f),
      q = {
        attributes: true,
        attributeFilter: ['class', 'style', 'data-theme', 'data-mode', 'data-palette', 'data-color-scheme'],
      };
    m.observe(document.documentElement, q);
    if (document.body) m.observe(document.body, q);
    figure.O.push(m);
    if (typeof matchMedia === 'function') {
      const mq = matchMedia('(prefers-color-scheme: dark)');
      mq.addEventListener && mq.addEventListener('change', f);
      figure.O.push({ disconnect: () => mq.removeEventListener && mq.removeEventListener('change', f) });
    }
  }
  if (
    document.fonts &&
    document.fonts.status !== 'loaded' &&
    !['16px KaTeX_Main', 'italic 16px KaTeX_Math'].every((f) => document.fonts.check(f))
  )
    document.fonts.ready.then(() => {
      if (!figure.mort) {
        oublieMesures(document.fonts.ready);
        figure.it.oublie();
        figure.taille(true);
      }
    });
}
