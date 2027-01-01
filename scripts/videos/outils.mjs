/* Petits outils partagés par la page d'une vidéo et ses questions. */
export const cree = (t, c, p, x) => { const e = document.createElement(t); if (c) e.className = c; if (x !== undefined) e.innerHTML = x; p?.append(e); return e; };
export const bouton = (c, p, x, f) => { const b = cree('button', c, p, x); b.type = 'button'; if (f) b.addEventListener('click', f); return b; };
export const dessin = (d, w = 22) => `<svg viewBox="0 0 24 24" width="${w}" height="${w}" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${d}</svg>`;
/** Un rem, en pixels : celui de la page, ou celui de l'animation ouverte dans l'application (scripts/lib/lecteur-animations.mjs). */
export const rem = e => parseFloat(getComputedStyle(e).getPropertyValue('--anim-rem') || getComputedStyle(document.documentElement).fontSize);
export const calme = () => matchMedia('(prefers-reduced-motion:reduce)').matches;
