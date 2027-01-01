// node scripts/verifie-branchement.mjs [dossier du paquet] : la balise <mathix-scene> dans une vraie page, sous une sécurité stricte.
// Quarante scènes à la fois, ajouts et retraits rapides, adresse lente ou absente, moteur coupé puis rétabli. Le paquet se fait avec scripts/paquet.mjs.
import { createServer } from 'node:http';
import { existsSync, readFileSync } from 'node:fs';
import { extname, join, resolve } from 'node:path';
import { chromium } from 'playwright-core';

const D = resolve(process.argv[2] ?? 'dist/mathix-scene');
const T = { '.js': 'text/javascript', '.wasm': 'application/wasm', '.html': 'text/html; charset=utf-8', '.py': 'text/plain; charset=utf-8' };
const PY = i => `from manim import *\nclass S(Scene):\n    def construct(self):\n        c = Circle(radius=${1 + i % 3 * .5}, color=BLUE, fill_opacity=.3)\n        self.play(Create(c), run_time=1)\n        self.next_section("Phrase ${i}.")\n        self.play(c.animate.shift(RIGHT))\n`;
const P = { '/vide.html': '<!doctype html><meta charset=utf-8><body></body><script type=module src=/mathix-scene.js></script>', '/bon.py': PY(1) };
let coupe = false; const srv = createServer((q, r) => { const u = q.url.split('?')[0]; if (u === '/lent.py') { setTimeout(() => { r.setHeader('Content-Type', 'text/plain'); r.end(PY(2)); }, 400); return; } if (coupe && u.endsWith('.wasm')) { r.statusCode = 503; r.end(); return; } const c = P[u] ?? (existsSync(join(D, u)) && readFileSync(join(D, u))); if (!c) { r.statusCode = 404; r.end(); return; } r.setHeader('Content-Type', T[extname(u)] ?? 'text/plain'); r.setHeader('Content-Security-Policy', "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; connect-src 'self'; style-src 'self'; img-src 'self' blob: data:; font-src 'self'"); r.end(c); }).listen(0);
await new Promise(o => srv.once('listening', o)); const U = `http://127.0.0.1:${srv.address().port}`;
const nav = await chromium.launch({ channel: process.env.CHROME_CHANNEL || 'chrome', headless: true }), R = []; const dis = (n, ok, x = '') => { R.push(ok); console.log(ok ? 'OK ' : 'NON', n, x); };
try {
  const neuve = async () => { const p = await nav.newPage({ viewport: { width: 1440, height: 900 } }); p.fautes = []; p.on('pageerror', e => p.fautes.push(e.message)); p.on('console', m => { if (m.type() === 'error') p.fautes.push(m.text()); }); await p.goto(U + '/vide.html'); await p.waitForFunction(() => customElements.get('mathix-scene')); return p; };
  let p = await neuve();
  const a = await p.evaluate(async PY => { const t = performance.now(), L = Array.from({ length: 40 }, (_, i) => { const e = document.createElement('mathix-scene'); e.setAttribute('loading', 'eager'); e.source = PY.replaceAll('§', i % 3 + 1); document.body.append(e); return e; }); const r = await Promise.allSettled(L.map(e => e.ready)); return [r.filter(x => x.status === 'fulfilled').length, Math.round(performance.now() - t), L.every(e => e.duration > 1 && e.chapters.length === 1), L.filter(e => (function v(n) { return n.querySelector('canvas,svg') || [...n.querySelectorAll('*')].some(x => x.shadowRoot && v(x.shadowRoot)); })(e.shadowRoot)).length]; }, PY(0).replace('radius=1', 'radius=§'));
  dis('40 scènes dans une page', a[0] === 40 && a[2], JSON.stringify(a));
  const b = await p.evaluate(async () => { const L = [...document.querySelectorAll('mathix-scene')].slice(0, 8); document.body.style.cssText = 'display:grid;grid-template-columns:repeat(4,1fr);margin:0'; await new Promise(r => setTimeout(r, 300)); await Promise.all(L.map(e => e.play())); await new Promise(r => setTimeout(r, 900)); const t = L.map(e => +e.currentTime.toFixed(2)); L.forEach(e => e.pause()); const u = L.map(e => e.currentTime); await new Promise(r => setTimeout(r, 200)); return [t, L.every((e, i) => e.currentTime === u[i] && e.paused)]; });
  dis('huit jouent ensemble puis s’arrêtent', b[0].every(t => t > .4) && b[1], JSON.stringify(b));
  const c = await p.evaluate(async PY => { const e = document.querySelector('mathix-scene'); let n = 0; for (let i = 0; i < 200; i++) { e.remove(); document.body.append(e); if (i % 5 === 0) { e.source = PY.replaceAll('§', 1 + i % 4); n++; } } await e.ready; await new Promise(r => setTimeout(r, 200)); return [n, e.duration > 1, e.shadowRoot.querySelectorAll('.lieu > *').length]; }, PY(0).replace('radius=1', 'radius=§'));
  dis('200 retraits et 40 changements de code', c[1] && c[2] === 1, JSON.stringify(c));
  const d = await p.evaluate(async () => { const e = document.createElement('mathix-scene'); e.setAttribute('loading', 'eager'); e.setAttribute('src', '/lent.py'); document.body.append(e); await new Promise(r => setTimeout(r, 50)); e.setAttribute('src', '/bon.py'); await e.ready; const x = e.chapters[0]?.text; await new Promise(r => setTimeout(r, 700)); return [x, e.chapters[0]?.text]; });
  dis('une adresse lente n’écrase pas la suivante', d[0] === 'Phrase 1.' && d[1] === 'Phrase 1.', JSON.stringify(d));
  const f = await p.evaluate(async () => { const r = []; for (const src of ['/absent.py', 'https://ailleurs.invalid/x.py']) { const e = document.createElement('mathix-scene'); e.setAttribute('loading', 'eager'); let dit = 0; e.addEventListener('error', () => dit++); e.setAttribute('src', src); document.body.append(e); const m = await e.ready.then(() => 'prête', x => x.message); r.push([m, dit, e.shadowRoot.querySelector('[role=alert]')?.textContent]); } return r; });
  dis('une adresse absente le dit dans la page', f.every(x => x[0] !== 'prête' && x[1] === 1 && x[2]), JSON.stringify(f));
  p.fautes = p.fautes.filter(x => !/404|ailleurs|Content Security Policy|ERR_/.test(x)); dis('aucune faute de script, sécurité stricte', !p.fautes.length, p.fautes.slice(0, 3).join(' | '));
  const g = await p.evaluate(async () => { const e = document.querySelectorAll('mathix-scene')[3], s = await e.toSVG(.5, 800); e.currentTime = 1e9; const fin = e.currentTime === e.duration; e.currentTime = NaN; return [s.startsWith('<svg'), fin, e.currentTime]; });
  dis('image d’un instant, instants hors du film', g[0] && g[1] && g[2] === 0, JSON.stringify(g)); await p.close();
  coupe = true; p = await neuve(); const h = await p.evaluate(async PY => { const e = document.createElement('mathix-scene'); e.setAttribute('loading', 'eager'); e.source = PY; document.body.append(e); return e.ready.then(() => 'prête', x => x.message); }, PY(0)); coupe = false;
  const i = await p.evaluate(async () => { const e = document.querySelector('mathix-scene'); return e.reload().then(() => 'prête', x => x.message); });
  dis('moteur coupé, puis rétabli : la page repart sans se recharger', h !== 'prête' && i === 'prête', JSON.stringify([h, i]));
} finally { await nav.close(); srv.close(); } 
console.log(`${R.filter(Boolean).length} / ${R.length}`);
process.exitCode = R.every(Boolean) ? 0 : 1;
