/* Révision express sur une page statique (/fiches/…) : la page rendue au build par
   views/express.rs, montée sans moteur. Formules : KaTeX avec les macros du site
   (exposées par /fiches/hydrate.js) ; progression gardée sur l'appareil. */
import { mountExpress } from './runtime.js';

const tex = (s, display = false) => {
  if (!window.katex) return null;
  try {
    return window.katex.renderToString(s, { displayMode: display, throwOnError: false, strict: false, trust: true, macros: window.MATHIX_MACROS || {} });
  } catch { return null; }
};
const monter = () => mountExpress(document, { send() {}, tex });
// Sans moteur, l'indice « ? » d'une question s'ouvre ici (dans l'app : action exo-toggle-hint).
document.addEventListener('click', (e) => {
  const b = e.target.closest?.('.exo-idx'), carte = b && document.getElementById(b.dataset.target);
  if (carte) b.setAttribute('aria-expanded', String(!(carte.hidden = !carte.hidden)));
});
if (document.readyState === 'loading') addEventListener('DOMContentLoaded', monter); else monter();
