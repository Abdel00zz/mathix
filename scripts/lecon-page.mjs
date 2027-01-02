/* Les contrôles d'une leçon filmée qui se font dans sa page construite : cadres et questions. Appelé par lecon.mjs.
   Trois pages travaillent à la fois. Chaque contrôle écrit ses mesures, puis range ses photographies sur une planche. */
import fs from 'node:fs';
import path from 'node:path';
import { chromium } from 'playwright-core';
import { lisVideo } from './video-page.mjs';
import { RACINE } from './pages/assemble.mjs';
import { jalons } from './videos/progression.mjs';

export async function controle(action, { id, choisis, ecran: [W, H], sortie }) {
  const V = await lisVideo(id), C = V.chapitres, page = path.join(RACINE, 'dist', `video-${id}.html`), fautes = new Set(), R = [];
  if (!fs.existsSync(page)) throw Error(`La page manque : node scripts/video-page.mjs ${id}`);
  let d = 0; const debut = C.map(c => (d += c.duree) - c.duree), duree = d;
  const nav = await chromium.launch({ channel: 'chrome', args: ['--enable-unsafe-webgpu', '--use-angle=metal', '--enable-gpu', '--mute-audio', '--autoplay-policy=no-user-gesture-required'] });
  const garde = async (p, x) => R.push({ ...x, image: await p.screenshot({ type: 'jpeg', quality: 82 }) });

  /** Sans ses mouvements, la page montre tout de suite l'état final de chaque texte : c'est lui que l'on contrôle.
      Ouvre la leçon, toutes les questions déjà faites sauf celles du chapitre `neuf`. `va(t)` mène le film à l'instant `t` et l'arrête. */
  async function ouvre(neuf = -1) {
    const p = await (await nav.newContext({ viewport: { width: W, height: H }, reducedMotion: 'reduce' })).newPage(); p.setDefaultTimeout(15000);
    p.on('pageerror', e => fautes.add(e.message)); p.on('console', e => e.type() === 'error' && fautes.add(e.text()));
    await p.addInitScript(([a, b]) => localStorage.setItem(a, b), [`mathix-video-${id}`, JSON.stringify(Object.fromEntries(jalons(C).flatMap((L, k) => (k === neuf ? [] : L.map(x => [x, 1])))))]);
    await p.goto(`file://${page}`); await p.waitForFunction(() => { const b = document.querySelector('.affiche .suite'); return b && !b.disabled; });
    await p.locator('.affiche .suite').click(); await p.waitForTimeout(500);
    const b = await p.locator('.piste').boundingBox(), bout = 26 * await p.evaluate(() => parseFloat(getComputedStyle(document.documentElement).fontSize) / 16);
    const va = async t => {
      await p.mouse.click(b.x + bout + (b.width - 2 * bout) * t / duree, b.y + b.height / 2); await p.mouse.move(W / 2, 3); await p.waitForTimeout(300);
      if (await p.locator('.astre[data-icone="pause"]').count()) await p.keyboard.press(' ');
    };
    return { p, va };
  }
  /** Traite la file `L` avec trois pages. `neuve` : une page neuve pour chaque élément. */
  async function trois(L, f, neuve) {
    const file = [...L];
    await Promise.all([0, 1, 2].map(async () => {
      let o = null;
      for (let x; (x = file.shift()) !== undefined;) {
        try { o ??= await ouvre(neuve?.(x)); await f(x, o); } catch (e) { const nom = x.nom ?? C[x].titre; fautes.add(`${nom} : ${e.message.split('\n')[0]}`); if (o) await garde(o.p, { nom: `${nom}, arrêt`, ordre: 2e6, dit: 'le contrôle s’est arrêté ici' }).catch(() => {}); }
        if (neuve && o) { await o.p.context().close(); o = null; }
      }
    }));
  }

  const FAIT = {
    /** Tout ce qui s'écrit à côté de l'image, à la fin de sa phrase : sa place, ses lignes, ses marges. */
    async cadres() {
      const I = []; for (const k of choisis) C[k].etapes.forEach((e, i, E) => {
        const g = e.texte.match(/^\\(definition|propriete|application|attention)\b/)?.[1]; if (!g) return;
        let z = i; while (/^\\(ligne|resultat)\b/.test(E[z + 1]?.texte ?? '')) z++; // une application se regarde finie
        I.push({ nom: `${k}.${i}`, ordre: 100 * k + i, k, g, t: debut[k] + E[z].t + 0.93 * ((E[z + 1]?.t ?? C[k].duree) - E[z].t) });
      });
      await trois(I, async (x, { p, va }) => {
        let vu = false; for (const recul of [0, 0.4, 0.8, 1.2, -0.4, -0.8, null]) { // le fil s'accroche aux étoiles : on se décale un peu si l'on tombe à côté, et l'on finit au clavier, phrase par phrase
          if (recul === null) { await va(debut[x.k] + 0.3); for (let n = 0; n < x.ordre - 100 * x.k; n++) { await p.keyboard.press('ArrowRight'); await p.waitForTimeout(250); } } else await va(x.t - recul);
          await p.waitForTimeout(1300);
          if (vu = await p.evaluate(([g, t]) => !!document.querySelector(`.phrase.${g}:not(.part)`) && document.querySelector('.ou')?.textContent.includes(t), [x.g, C[x.k].titre.replace(/\$.*?\$/g, '').trim().slice(0, 12)])) break;
        }
        const dit = !vu ? 'NON TROUVÉE' : await p.evaluate(() => {
          const b = document.querySelector('.phrase:not(.part)'), c = b.querySelector('.encadre'), n = Math.round, L = [], r = (c ?? b).getBoundingClientRect();
          for (const x of b.querySelectorAll('.dit .lie,.dit .vedette>*,.rang .suite,.glose')) {
            const y = x.getBoundingClientRect(), l = L.find(l => Math.abs(l.bas - y.bottom) < 0.5 * parseFloat(getComputedStyle(x).fontSize)); if (!y.width) continue;
            if (l) { l.g = Math.min(l.g, y.left); l.d = Math.max(l.d, y.right); l.haut = Math.min(l.haut, y.top); } else L.push({ g: y.left, d: y.right, haut: y.top, bas: y.bottom });
          }
          const g = Math.min(...L.map(l => l.g)), d = Math.max(...L.map(l => l.d)), haut = Math.min(...L.map(l => l.haut)), bas = Math.max(...L.map(l => l.bas)), coupe = d > innerWidth - 8 || bas > document.querySelector('.piste').getBoundingClientRect().top;
          if (!c) return `texte de ${n(r.x)} à ${n(d)} sur ${innerWidth}${coupe ? ' · DÉBORDE' : ''}`;
          const M = [g - r.left, r.right - d, haut - r.top, r.bottom - bas].map(n);
          return `cadre ${n(r.width)}×${n(r.height)} de ${n(r.x)} à ${n(r.right)} sur ${innerWidth} · lignes ${L.map(l => n(l.d - l.g)).join(', ')} · marges ${M.join('/')}${Math.abs(M[0] - M[1]) > 6 || Math.min(...M) < 20 || coupe ? ' · À REVOIR' : ''}`;
        });
        await garde(p, { ...x, dit: `${x.g} · ${dit}` });
      });
    },
    /** Les phrases en pleine page, à leur fin : ce que la caméra montre, et le texte dessous. */
    async phrases() {
      const I = choisis.flatMap(k => C[k].etapes.flatMap((e, i, E) => (/^\\(definition|propriete|application|attention|ligne|resultat)\b/.test(e.texte) || /^\\(ligne|resultat)\b/.test(E[i + 1]?.texte ?? '') ? [] : [{ nom: `${k}.${i}`, ordre: 100 * k + i, t: debut[k] + e.t + 0.9 * ((E[i + 1]?.t ?? C[k].duree) - e.t) }])));
      await trois(I, async (x, { p, va }) => {
        await va(x.t); await p.waitForTimeout(500);
        const dit = await p.evaluate(() => { const t = getComputedStyle(document.querySelector('.toile')); return `caméra ×${(+t.getPropertyValue('--e')).toFixed(2)}, ${Math.round(parseFloat(t.getPropertyValue('--x')))} ; ${Math.round(parseFloat(t.getPropertyValue('--y')))} · ${document.querySelector('.phrase:not(.part) .dit')?.textContent.slice(0, 60) ?? 'pas de phrase'}`; });
        await garde(p, { ...x, dit });
      });
    },
    /** Le chemin d'un élève qui trouve tout : chaque pause, puis chaque question, posée et résolue ; après la dernière, l'écran de fin. */
    async questions() {
      await trois(choisis, async (k, { p, va }) => {
        const c = C[k], Q = p.locator('.question:not(.part)'), L = [...(c.reflexions ?? []).map(q => ({ q, nom: `${k}, pause après ${q.apres}` })), ...c.questions.map((q, i) => ({ q, nom: `${k}, question ${i + 1}` }))];
        for (const [n, { q, nom }] of L.entries()) {
          // Le fil s'arrête de lui-même à la première pause qui attend sa réponse.
          if (!n || L[n - 1].q.apres !== undefined) { await p.waitForTimeout(300);
            // Sur un écran étroit, une seconde ne fait qu'un point du fil : on laisse le film aller jusqu'à la question.
            if (W >= 700) await va(debut[k] + c.duree - 1.2); else if (!n) await va(debut[k] + 2.5);
            if (!await Q.count() && await p.locator('.astre[data-icone="joue"]').count()) await p.keyboard.press(' '); }
          await Q.waitFor({ timeout: W < 700 ? 1000 * c.duree + 15000 : 15000 }); await p.waitForTimeout(1000); await garde(p, { nom, ordre: 100 * k + 2 * n, dit: `${q.type} · ${q.texte}` });
          if (q.type === 'choix' || q.type === 'toucher') { for (const [i, o] of q.options.entries()) if (o.ok) { await Q.locator('.option').nth(i).click(); await p.waitForTimeout(300); } }
          else if (q.type === 'pari') await Q.locator('.option').first().click();
          else if (q.type === 'completer') for (const x of q.juste) { await Q.locator('.mots .mot').nth(q.tuiles.indexOf(x)).click(); await p.waitForTimeout(350); }
          else if (q.type === 'ecrire') await Q.locator('input').fill(String(q.attend));
          else if (q.type === 'image') { // le point signalé se tire jusqu'à sa place
            const b = await p.locator('.toile canvas').last().boundingBox(), h = await p.locator('.halo').boundingBox(), L = b.width / b.height * 7.2, [x0, y0, ux, uy] = q.repere ?? [0, 0, 1, 1], [x, y] = q.cibles[0];
            await p.mouse.move(h.x + h.width / 2, h.y + h.height / 2); await p.mouse.down(); await p.mouse.move(b.x + b.width * (0.5 + (x0 + x * ux) / L), b.y + b.height * (0.5 - (y0 + y * uy) / 7.2), { steps: 9 }); await p.mouse.up();
          }
          await p.waitForTimeout(400); const ok = Q.locator('.va'); if (await ok.count() && await ok.first().isVisible() && await ok.first().isEnabled()) await ok.first().click();
          await p.waitForTimeout(1000); const juste = /gagne/.test(await Q.getAttribute('class')); await garde(p, { nom: `${nom}, réponse`, ordre: 100 * k + 2 * n + 1, dit: juste ? 'acceptée' : 'REFUSÉE' });
          if (!juste) break; await Q.locator('.suite:visible').first().click(); await p.waitForTimeout(600);
        }
        if (k === C.length - 1) {
          // Sans question de fin, le film va jusqu'au bout avant l'écran « À retenir ».
          if (!c.questions.length) { if (W >= 700) await va(debut[k] + c.duree - 1.2); if (await p.locator('.astre[data-icone="joue"]').count()) await p.keyboard.press(' '); }
          await p.locator('.bilan').waitFor({ timeout: 1000 * c.duree + 15000 }); await p.waitForTimeout(2500); await garde(p, { nom: 'fin', ordre: 1e6, dit: 'écran de fin' }); }
      }, k => k);
    },
  };
  await FAIT[action](); R.sort((a, b) => a.ordre - b.ordre);
  for (const { nom, dit } of R) console.log(`${nom.padEnd(6)} ${dit}`);
  // Des planches de douze photographies : elles se lisent d'un coup d'œil.
  fs.mkdirSync(sortie, { recursive: true }); const q = await nav.newPage({ viewport: { width: 1938, height: 300 } });
  for (let n = 0; 12 * n < R.length; n++) {
    await q.setContent(`<body style="margin:0;padding:6px;background:#3a3f4d;display:grid;grid-template-columns:repeat(3,636px);gap:8px;font:13px system-ui;color:#fff">${R.slice(12 * n, 12 * n + 12).map(x => `<figure style="margin:0"><img src="data:image/jpeg;base64,${x.image.toString('base64')}" style="width:100%;display:block">${x.nom}</figure>`).join('')}`); await q.waitForTimeout(250);
    const f = path.join(sortie, `${action}-${W}x${H}-${n + 1}.png`); await q.screenshot({ path: f, fullPage: true }); console.log(f);
  }
  console.log([...fautes].join('\n') || 'aucune faute'); await nav.close(); if (fautes.size) process.exitCode = 1;
}
