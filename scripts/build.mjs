#!/usr/bin/env node
/**
 * scripts/build.mjs — Construction des bundles de production via esbuild
 * et assemblage optionnel du dossier `dist/` pour Vercel (`--dist`).
 *
 * Usage :
 *   node scripts/build.mjs          # reconstruit assets/min/*
 *   node scripts/build.mjs --dist   # reconstruit assets/min/* + assemble dist/
 */
import { checkShell } from './lib/shell.mjs';
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import esbuild from 'esbuild';
import { buildOfflinePacks } from './offline-packs.mjs';
import { construisLecteur } from './lib/lecteur-animations.mjs';
import { reprendreManifestes } from './manifests.mjs';

const withDist = process.argv.includes('--dist');

// La synchronisation dépend du moteur Rust. Refuser une distribution incomplète.
if (withDist) {
  const { run } = await import('../api/_json-engine.js');
  if (run({ op: 'info' }).engine !== 'json') throw Error('Moteur JSON Rust incompatible');
}

const CSS_ORDER = ['tokens', 'base', 'motions', 'components', 'math', 'tkz', 'views', 'stage', 'qalam', 'dashboard', 'lesson', 'express', 'exercise', 'quiz', 'studio', 'print', 'perf'];
const cssSrc = CSS_ORDER.map((f) => fs.readFileSync(`assets/css/${f}.css`, 'utf8')).join('\n');

// API esbuild (devDependency) plutôt que `npx` : aucun appel à npm pendant le build.
fs.mkdirSync('assets/min', { recursive: true });
const cssMin = await esbuild.transform(cssSrc, { loader: 'css', minify: true });
fs.writeFileSync('assets/min/app.min.css', cssMin.code, 'utf8');

// Mathix TikZ : le moteur est compilé depuis engines/tikz/src. Sa version, écrite dans l'URL
// (views/express.rs), doit suivre : /vendor/ est servi « immutable », un navigateur garderait l'ancien.
{
  const v = /version = '([^']+)'/.exec(fs.readFileSync('engines/tikz/src/index.js', 'utf8'))[1];
  const src = 'engines/rust/mathix_frontend/src/views/express.rs';
  const w = fs.existsSync(src) ? /const TIKZ_V: &str = "([^"]+)"/.exec(fs.readFileSync(src, 'utf8'))?.[1] : v;
  if (v !== w) throw new Error(`TIKZ_V (${w}) ne correspond pas à engines/tikz (${v})`);
  const commun = { bundle: true, format: 'esm', minify: true, target: 'es2020', legalComments: 'none', banner: { js: `/* Mathix TikZ ${v} */` } };
  await esbuild.build({ ...commun, entryPoints: ['engines/tikz/src/index.js'], outfile: 'vendor/mathix-tikz/mathix-tikz.js' });
  await esbuild.build({ ...commun, entryPoints: ['engines/tikz/exemples.js'], outfile: 'vendor/mathix-tikz/exemples.js' });
  fs.copyFileSync('engines/tikz/src/style.css', 'vendor/mathix-tikz/mathix-tikz.css');
  fs.copyFileSync('engines/figure_engine.wasm', 'vendor/mathix-tikz/figure_engine.wasm'); // le cœur Rust voyage avec le moteur
  fs.copyFileSync('engines/scene_mixte.wasm', 'vendor/mathix-tikz/scene_mixte.wasm'); // chargé à la première scène Manim–TikZ
  fs.copyFileSync('engines/calcul.wasm', 'vendor/mathix-tikz/calcul.wasm'); // le calcul exact : pour l'atelier, et pour une figure enregistrée sans ses réponses
  fs.copyFileSync('engines/rasm.wasm', 'vendor/mathix-tikz/rasm.wasm'); // le compilateur du langage Rasm, pour l'atelier du Studio seulement
}

// Le moteur math des figures est chargé à la demande : son empreinte suit son contenu (/engines/ est « immutable »).
const __MATHS_V__ = JSON.stringify(crypto.createHash('sha256').update(fs.readFileSync('engines/math_engine.wasm')).digest('hex').slice(0, 10));

// Scènes Manim : la fenêtre du Studio, le lecteur des fiches et leur moteur Rust, chargés seulement quand on en a besoin.
fs.copyFileSync('engines/manim_engine.wasm', 'vendor/mathix-tikz/manim_engine.wasm');
await esbuild.build({ entryPoints: ['engines/tikz/src/manim/index.js'], bundle: true, format: 'esm', minify: true, target: 'es2020', outfile: 'vendor/mathix-tikz/manim.js' });
await esbuild.build({
  entryPoints: ['assets/js/express/atelier-manim.js'],
  bundle: true,
  format: 'esm',
  minify: true,
  loader: { '.py': 'text' },
  outfile: 'assets/min/atelier-manim.min.js',
});
const empreinteDe = (f) => crypto.createHash('sha256').update(fs.readFileSync(f)).digest('hex').slice(0, 10);
const __ATELIER_MANIM__ = JSON.stringify(`/assets/min/atelier-manim.min.js?v=${empreinteDe('assets/min/atelier-manim.min.js')}`);
const __MANIM__ = JSON.stringify(`/vendor/mathix-tikz/manim.js?v=${empreinteDe('vendor/mathix-tikz/manim.js')}`);
const __MANIM_WASM__ = JSON.stringify(`/vendor/mathix-tikz/manim_engine.wasm?v=${empreinteDe('vendor/mathix-tikz/manim_engine.wasm')}`);

// Animations d'un chapitre : le lecteur commun, chargé à la première ; il prend le moteur des fiches, à la même adresse.
for (const f of ['jakarta.woff2', 'arabe.woff2']) fs.copyFileSync(`scripts/pages/${f}`, `vendor/mathix-tikz/${f}`);
await construisLecteur({
  moteur: JSON.parse(__MANIM__),
  polices: { romain: '/assets/fonts/lm-roman-regular.woff2', jakarta: `/vendor/mathix-tikz/jakarta.woff2?v=${empreinteDe('vendor/mathix-tikz/jakarta.woff2')}`, arabe: `/vendor/mathix-tikz/arabe.woff2?v=${empreinteDe('vendor/mathix-tikz/arabe.woff2')}` },
  sortie: 'vendor/mathix-tikz/animation.js',
});
const __ANIMATION__ = JSON.stringify(`/vendor/mathix-tikz/animation.js?v=${empreinteDe('vendor/mathix-tikz/animation.js')}`);
const __CALCUL__ = JSON.stringify(`/vendor/mathix-tikz/calcul.wasm?v=${empreinteDe('vendor/mathix-tikz/calcul.wasm')}`);

// Atelier TikZ du Studio : chargé seulement quand on l'ouvre.
await esbuild.build({
  entryPoints: ['assets/js/express/atelier-tikz.js'],
  bundle: true,
  format: 'esm',
  minify: true,
  define: { __MATHS_V__, __ATELIER_MANIM__, __MANIM_WASM__ },
  outfile: 'assets/min/atelier-tikz.min.js',
});
const atelierV = crypto.createHash('sha256').update(fs.readFileSync('assets/min/atelier-tikz.min.js')).digest('hex').slice(0, 10);

// Onglet « Animations & voix » de l'admin : les leçons animées, leurs questions et leurs prises de voix.
await esbuild.build({
  entryPoints: ['assets/js/lecons/atelier.js'],
  bundle: true,
  format: 'esm',
  minify: true,
  loader: { '.py': 'text', '.css': 'text' },
  outfile: 'assets/min/atelier-lecons.min.js',
});
const __LECONS__ = JSON.stringify(fs.readdirSync('public/lecons').filter((id) => fs.existsSync(`public/lecons/${id}/video.json`)).map((id) => {
  const { titre, chapitres } = JSON.parse(fs.readFileSync(`public/lecons/${id}/video.json`, 'utf8'));
  return { id, titre, voix: chapitres.every((c) => c.narration) };
}));

// Entrée avec Google : hébergée par le site, chargée seulement par l'écran de connexion.
await esbuild.build({
  entryPoints: ['assets/js/entree-g.js'],
  bundle: true,
  format: 'esm',
  minify: true,
  legalComments: 'none',
  outfile: 'assets/min/entree-g.min.js',
});
const entreeV = crypto.createHash('sha256').update(fs.readFileSync('assets/min/entree-g.min.js')).digest('hex').slice(0, 10);

// Calligraphie des écrans d'attente : dessinée dans un fil à part.
await esbuild.build({
  entryPoints: ['assets/js/qalam-encre.js'],
  bundle: true,
  format: 'esm',
  minify: true,
  outfile: 'assets/min/qalam.min.js',
});
const qalamV = crypto.createHash('sha256').update(fs.readFileSync('assets/min/qalam.min.js')).digest('hex').slice(0, 10);
const __QALAM__ = JSON.stringify(`/assets/min/qalam.min.js?v=${qalamV}`);

await esbuild.build({
  entryPoints: ['assets/js/wasm-host.js'],
  bundle: true,
  format: 'esm',
  minify: true,
  external: ['/assets/min/*', '/vendor/*'],
  define: {
    __MATHS_V__,
    __QALAM__,
    __MANIM__,
    __MANIM_WASM__,
    __ANIMATION__,
    __CALCUL__,
    __LECONS__,
    __ATELIER_LECONS__: JSON.stringify(`/assets/min/atelier-lecons.min.js?v=${empreinteDe('assets/min/atelier-lecons.min.js')}`),
    __ATELIER_TIKZ__: JSON.stringify(`/assets/min/atelier-tikz.min.js?v=${atelierV}`),
    __ENTREE_G__: JSON.stringify(`/assets/min/entree-g.min.js?v=${entreeV}`),
  },
  outfile: 'assets/min/host.min.js',
});

// Révision express des pages statiques /fiches/ : le runtime express seul, sans moteur
await esbuild.build({
  entryPoints: ['assets/js/express/static.js'],
  bundle: true,
  format: 'esm',
  minify: true,
  external: ['/assets/min/*', '/vendor/*'],
  define: { __MATHS_V__, __QALAM__, __MANIM__, __MANIM_WASM__ },
  outfile: 'assets/min/express-static.min.js',
});

await esbuild.build({
  entryPoints: ['assets/js/fleck-worklet.js'],
  minify: true,
  outfile: 'assets/min/fleck-worklet.js',
});

for (const f of ['assets/min/app.min.css', 'assets/min/host.min.js', 'assets/min/express-static.min.js', 'assets/min/atelier-tikz.min.js', 'assets/min/atelier-manim.min.js', 'assets/min/atelier-lecons.min.js', 'assets/min/entree-g.min.js', 'assets/min/qalam.min.js', 'vendor/mathix-tikz/mathix-tikz.js', 'vendor/mathix-tikz/manim.js', 'vendor/mathix-tikz/animation.js', 'assets/min/fleck-worklet.js']) {
  const kb = (fs.statSync(f).size / 1024).toFixed(1);
  console.log(`  ✓ ${f} (${kb} KB)`);
}

/* ── Cache-busting par empreinte de contenu dans les pages HTML ─────────── */
// Remplace les `?v=…` manuels : un bundle modifié change d'URL, un bundle inchangé garde la sienne.
{
  const fileHash = (f) => crypto.createHash('sha256').update(fs.readFileSync(f)).digest('hex').slice(0, 10);
  const assets = ['assets/min/host.min.js', 'assets/min/app.min.css', 'assets/min/fleck-worklet.js', 'engines/mathix_app.wasm', 'engines/mathix_admin.wasm']
    .filter((f) => fs.existsSync(f))
    .map((f) => [f, fileHash(f)]);
  for (const html of ['index.html', 'admin/index.html']) {
    const src = fs.readFileSync(html, 'utf8');
    let out = src;
    for (const [f, h] of assets) {
      const re = new RegExp(`(${f.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')})\\?v=[A-Za-z0-9]+`, 'g');
      out = out.replace(re, `$1?v=${h}`);
    }
    if (out !== src) fs.writeFileSync(html, out, 'utf8');
  }
  console.log('  ✓ Empreintes ?v= mises à jour dans index.html et admin/index.html');
}

/* ── Packs hors ligne par classe + version du Service Worker ─────────────── */
// Une animation suit sa source, dans public/lecons. En ligne, les fichiers validés sont déjà les bons.
if (!withDist) {
  const { compileAnimations } = await import('./animations.mjs');
  const refaites = await compileAnimations();
  console.log(`  ✓ Animations des chapitres (${refaites.length ? refaites.join(', ') : 'rien à changer'})`);
}
{
  const { changes, erreurs } = reprendreManifestes();
  if (erreurs.length) throw new Error(`Listes incohérentes :\n  ${erreurs.join('\n  ')}`);
  console.log(`  ✓ Listes des classes reprises des fichiers (${changes.length ? changes.join(', ') : 'rien à changer'})`);
}
const packs = buildOfflinePacks();
const packBytes = Object.values(packs.classes).reduce((n, p) => n + p.totalBytes, 0);
console.log(`  ✓ public/data/offline-packs.json (${Object.keys(packs.classes).length} packs · ${(packBytes / 1048576).toFixed(1)} Mo de contenu)`);

// La version du SW est l'empreinte de la coque : elle ne change que si un fichier de la coque change,
// ce qui évite d'invalider les caches des élèves à chaque build sans modification réelle.
{
  const SHELL_FILES = [
    'index.html', '404.html', 'manifest.webmanifest', 'assets/min/app.min.css', 'assets/min/host.min.js',
    'assets/min/fleck-worklet.js', 'engines/mathix_app.wasm', 'vendor/katex/katex.min.js', 'vendor/katex/katex.min.css',
  ];
  const h = crypto.createHash('sha256');
  for (const f of SHELL_FILES) if (fs.existsSync(f)) h.update(f).update(fs.readFileSync(f));
  // Coque précachée par le SW à l'installation : URL versionnées de index.html + polices Caveat & KaTeX.
  const page = fs.readFileSync('index.html', 'utf8');
  const versioned = new Set();
  for (const m of page.matchAll(/["']((?:assets\/min\/(?:host\.min\.js|app\.min\.css)|engines\/mathix_app\.wasm)\?v=[^"'\s]+)["']/g)) {
    versioned.add(m[1]);
  }
  const shell = new Set([
    '/',
    '/index.html',
    '/manifest.webmanifest?v=20261219b',
    '/public/icon-192.png',
    '/public/icon-512.png',
    '/public/apple-touch-icon.png',
    '/public/notif-badge-96.png',
    '/assets/fonts/caveat-700.woff2',
    '/assets/fonts/lm-roman-regular.woff2',
    '/assets/fonts/lm-roman-italic.woff2',
    '/assets/fonts/lm-roman-bold.woff2',
    '/assets/fonts/lm-roman-bolditalic.woff2',
    ...['romain', 'italique-2', 'source-2', 'maghribi'].map((f) => `/assets/fonts/qalam-${f}.woff2`),
    JSON.parse(__QALAM__),
    '/public/data/manifest.json',
    '/public/data/consignes.json',
  ]);
  for (const m of page.matchAll(/["']((?:assets\/min|engines|vendor\/katex)\/[^"'\s]+)["']/g)) shell.add(`/${m[1]}`);
  for (const f of fs.existsSync('vendor/katex/fonts') ? fs.readdirSync('vendor/katex/fonts') : []) {
    if (f.endsWith('.woff2')) shell.add(`/vendor/katex/fonts/${f}`);
  }
  const versionedList = [...versioned];
  const shellList = [...shell].sort();
  const swSrc = fs
    .readFileSync('sw.js', 'utf8')
    .replace(/\/\* @versioned-assets \*\/[\s\S]*?\/\* @end-versioned-assets \*\//, () => `/* @versioned-assets */ ${JSON.stringify(versionedList, null, 2)} /* @end-versioned-assets */`)
    .replace(/\/\* @build-assets \*\/[\s\S]*?\/\* @end-build-assets \*\//, () => `/* @build-assets */ ${JSON.stringify(shellList, null, 2)} /* @end-build-assets */`);
  const withoutVersion = swSrc.replace(/const SW_VERSION = '[^']*';/, "const SW_VERSION = '';");
  h.update(withoutVersion);
  const version = h.digest('hex').slice(0, 10);
  const swOut = swSrc.replace(/const SW_VERSION = '[^']*';/, `const SW_VERSION = '${version}';`);
  if (swOut !== fs.readFileSync('sw.js', 'utf8')) fs.writeFileSync('sw.js', swOut, 'utf8');
  console.log(`  ✓ sw.js version ${version} (${shellList.length} fichiers de coque précachés)`);
}

/* ── Vérification stricte de l'isolation Élève / Admin sur le binaire WASM ── */
if (fs.existsSync('engines/mathix_app.wasm')) {
  const studentWasm = fs.readFileSync('engines/mathix_app.wasm', 'utf8');
  if (
    studentWasm.includes('Pilotage de la plateforme') ||
    studentWasm.includes('Studio éditorial Mathix') ||
    studentWasm.includes('mathplus-admin-2026')
  ) {
    console.error('✗ Erreur d’isolation : du code Admin a fuité dans engines/mathix_app.wasm !');
    process.exit(1);
  }
  console.log('  ✓ Isolation Élève / Admin vérifiée sur engines/mathix_app.wasm');
} else {
  console.error('✗ engines/mathix_app.wasm introuvable — lancez `npm run build:rust` d’abord.');
  process.exit(1);
}

if (fs.existsSync('engines/mathix_admin.wasm')) {
  const adminWasm = fs.readFileSync('engines/mathix_admin.wasm', 'utf8');
  if (
    adminWasm.includes('mathplus-admin-2026') ||
    adminWasm.includes('7e071fd9b023ed8f18458a73613a0834f6220bd5cc50357ba3493c6040a9ea8c')
  ) {
    console.error('✗ Erreur de sécurité : un secret admin codé en dur a été détecté dans engines/mathix_admin.wasm !');
    process.exit(1);
  }
  console.log('  ✓ Zéro secret codé en dur vérifié sur engines/mathix_admin.wasm');
}

for (const htmlFile of ['index.html', 'admin/index.html', '404.html', 'public/fiches/index.html']) {
  if (!fs.existsSync(htmlFile)) continue;
  const html = fs.readFileSync(htmlFile, 'utf8');
  if (/\b(?:rust|webassembly)\b/i.test(html)) {
    console.error(`✗ Mention technique interdite (Rust/WebAssembly) détectée dans ${htmlFile} !`);
    process.exit(1);
  }
}
console.log('  ✓ Zéro mention visible Rust/WebAssembly dans les pages HTML frontend');

/* ── Assemblage propre du dossier dist/ pour déploiement Vercel ──────────── */
if (withDist) {
  const DIST = 'dist';
  fs.rmSync(DIST, { recursive: true, force: true });
  fs.mkdirSync(DIST, { recursive: true });

  const copyFile = (src, dest = path.join(DIST, src)) => {
    if (!fs.existsSync(src)) return;
    fs.mkdirSync(path.dirname(dest), { recursive: true });
    fs.copyFileSync(src, dest);
  };

  const copyDir = (src, dest = path.join(DIST, src), exclude = null) => {
    if (!fs.existsSync(src)) return;
    fs.mkdirSync(dest, { recursive: true });
    for (const entry of fs.readdirSync(src, { withFileTypes: true })) {
      const srcPath = path.join(src, entry.name);
      const destPath = path.join(dest, entry.name);
      if (exclude && exclude(srcPath, entry)) continue;
      if (entry.isDirectory()) copyDir(srcPath, destPath, exclude);
      else fs.copyFileSync(srcPath, destPath);
    }
  };

  // Racine & shell PWA
  for (const rootFile of ['index.html', '404.html', 'robots.txt', 'manifest.webmanifest', 'sw.js']) {
    copyFile(rootFile);
  }
  copyFile('admin/index.html');

  // Bundles minifiés uniquement (aucune source dev exposée)
  copyDir('assets/min');

  // Moteurs & frontends compilés en WebAssembly uniquement (aucune source Rust)
  copyFile('engines/mathix_app.wasm');
  copyFile('engines/mathix_admin.wasm');
  copyFile('engines/math_engine.wasm');
  copyFile('engines/json_engine.wasm');

  // KaTeX local (CSS, JS, polices woff2)
  copyDir('vendor/katex');

  // Moteur de figures TikZ (fiches express) et polices propres au site
  copyDir('vendor/mathix-tikz');
  copyDir('assets/fonts');

  // Données JSON + illustrations + icônes PWA (les fiches statiques sont servies sous /fiches/ :
  // on ne les duplique pas sous /public/fiches/).
  copyDir('public', path.join(DIST, 'public'), (src) => {
    const relPath = src.split(path.sep).join('/');
    return relPath === 'public/assets/aistudio' || relPath === 'public/fiches' || relPath === 'public/sitemap.xml';
  });

  // Fiches HTML statiques SEO & sitemap exposés à la racine (/fiches/... & /sitemap.xml)
  if (fs.existsSync('public/fiches')) {
    copyDir('public/fiches', path.join(DIST, 'fiches'));
  }
  if (fs.existsSync('public/sitemap.xml')) {
    copyFile('public/sitemap.xml', path.join(DIST, 'sitemap.xml'));
  }

  checkShell(DIST, fs.readFileSync(path.join(DIST, 'sw.js'), 'utf8'));
  // Statistiques rapides de dist/
  let files = 0;
  let bytes = 0;
  const walk = (d) => {
    for (const entry of fs.readdirSync(d, { withFileTypes: true })) {
      const full = path.join(d, entry.name);
      if (entry.isDirectory()) walk(full);
      else { files++; bytes += fs.statSync(full).size; }
    }
  };
  walk(DIST);
  console.log(`  ✓ dist/ assemblé pour Vercel (${files} fichiers · ${(bytes / (1024 * 1024)).toFixed(2)} Mo)`);
}
