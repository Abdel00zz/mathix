/* Le lecteur commun des animations (vendor/mathix-tikz/animation.js) : la page et son style, chargés une fois pour toutes les animations.
   Le moteur n'y est pas : le fichier prend celui des fiches, à son adresse. Le style de la page est à côté, dans animation.css : les deux se chargent ensemble. */
import fs from 'node:fs';
import crypto from 'node:crypto';
import esbuild from 'esbuild';

/** Le style de la page autonome, partagé en deux : ce qui va dans l'ombre, et ce que le navigateur ne lit que dans le document. */
export async function styleAnimation({ romain, jakarta, arabe }) {
  let css = ['scripts/pages/base.css', 'scripts/videos/style.css'].map(f => fs.readFileSync(f, 'utf8')).join('\n').replace(/\/\*[\s\S]*?\*\//g, '');
  const document = [], prends = r => { css = css.replace(r, m => { document.push(m); return ''; }); };
  // Une propriété déclarée l'est pour toute l'application : elle porte un nom à elle.
  for (const [, n] of [...css.matchAll(/@property --([\w-]+)/g)]) css = css.replace(new RegExp(`--${n}(?![\\w-])`, 'g'), `--anim-${n}`);
  prends(/@property [^{]+\{[^}]*\}/g); prends(/@font-face\s*\{[^}]*\}/g);
  const polices = document.splice(0).filter(r => !/JakartaMaths|italic/.test(r)).map(r => r.replace('romain.woff2', romain).replace('jakarta.woff2', jakarta).replace('arabe.woff2', arabe));
  // La taille des lettres suit l'écran sans toucher à celle de l'application : un rem devient une longueur de l'animation.
  const taille = /^html\{[^}]*font-size:([^;}]+)[^}]*\}/m.exec(css); if (!taille) throw new Error('style.css : la taille des lettres (html{font-size}) est introuvable');
  css = css.replace(taille[0], '').split(/(@media[^{]*\{)/).map((s, i) => (i % 2 ? s : s.replace(/(-?\d*\.?\d+)rem\b/g, 'calc($1*var(--anim-rem))'))).join('');
  const page = `:host{all:initial;--anim-rem:${taille[1]};position:fixed;inset:0;z-index:150;display:block;overflow:hidden auto;overscroll-behavior:contain;background:#0a1230}:host(:focus){outline:none}${css}`;
  const pose = `${polices.join('')}@property --anim-rem{syntax:'<length>';inherits:true;initial-value:16px}`;
  const net = async s => (await esbuild.transform(s, { loader: 'css', minify: true, charset: 'utf8' })).code.trim();
  return { PAGE: await net(page), DOCUMENT: await net(pose) };
}

/** moteur : l'adresse de manim.js, la même que pour les fiches ; polices : { romain, jakarta, arabe }. */
export async function construisLecteur({ moteur, polices, sortie }) {
  const { PAGE, DOCUMENT } = await styleAnimation(polices), habit = sortie.replace(/\.js$/, '.css'); fs.writeFileSync(habit, PAGE);
  const STYLE = `/${habit}?v=${crypto.createHash('sha256').update(PAGE).digest('hex').slice(0, 10)}`;
  const commun = {
    name: 'commun',
    setup(b) {
      b.onResolve({ filter: /\/manim\/index\.js$/ }, () => ({ path: moteur, external: true }));
      b.onResolve({ filter: /^style:animation$/ }, () => ({ path: 'style', namespace: 'animation' }));
      b.onLoad({ filter: /.*/, namespace: 'animation' }, () => ({ contents: Object.entries({ STYLE, DOCUMENT }).map(([n, s]) => `export const ${n} = ${JSON.stringify(s)};`).join('\n') }));
    },
  };
  await esbuild.build({ entryPoints: ['scripts/videos/application.mjs'], bundle: true, format: 'esm', minify: true, target: 'es2020', charset: 'utf8', legalComments: 'none', plugins: [commun], outfile: sortie });
}
