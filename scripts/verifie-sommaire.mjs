// Après node scripts/video-page.mjs largeur-constante. Ouvre uniquement le fichier local.
import { chromium } from 'playwright-core';
import { mkdirSync } from 'node:fs';
import assert from 'node:assert/strict';

const url = new URL('../dist/video-largeur-constante.html', import.meta.url);
const dossier = 'dist/controle-sommaire';
mkdirSync(dossier, { recursive: true });
const erreurs = [];
const chrome = await chromium.launch({ channel: 'chrome', headless: true });
try {
  for (const [width, height] of [[844, 390], [320, 568], [390, 844], [1250, 780], [3840, 2160]]) {
    const p = await chrome.newPage({ offline: true, viewport: { width, height }, reducedMotion: width === 1250 ? 'no-preference' : 'reduce' });
    p.setDefaultTimeout(7500);
    p.on('pageerror', e => { console.error(e.stack); erreurs.push(e.message); });
    p.on('console', e => { if (e.type() === 'error') { console.error(e.text()); erreurs.push(e.text()); } });
    await p.addInitScript(() => {
      const lance = AudioBufferSourceNode.prototype.start;
      window.plages = [];
      AudioBufferSourceNode.prototype.start = function(...args) {
        if (args.length === 3 && this.buffer?.duration > 10) window.plages.push(args[1]);
        return lance.apply(this, args);
      };
    });
    const photo = async nom => {
      await p.waitForTimeout(width === 1250 ? 750 : 120);
      await p.screenshot({ path: `${dossier}/${width}-${nom}.png` });
      assert.deepEqual(await p.evaluate(() => [...document.querySelectorAll('.affiche h1,.lancement button,.pied button,.jeu .mot,.sommaire[open] .chapitre,.sommaire[open] .action')].filter(b => {
        const r = b.getBoundingClientRect();
        return r.width && (r.left < -1 || r.right > innerWidth + 1 || b.scrollWidth > b.clientWidth + 2);
      }).map(b => b.className)), [], `Débordement ${width} ${nom}`);
    };
    const plan = p.locator('dialog.sommaire[open]');
    const ouvre = async () => {
      await p.locator('.ouvrir-plan:visible').click();
      await plan.waitFor();
      assert.equal(await plan.locator('.chapitre').count(), 5);
      assert.equal(await plan.locator('[aria-current]').count(), 1);
    };
    const retour = async () => {
      await p.keyboard.press('Escape');
      await plan.waitFor({ state: 'hidden' });
      assert.equal(await p.locator('.ouvrir-plan:focus').count(), 1);
    };
    const fin = async () => {
      const t = await p.locator('.piste').boundingBox();
      await p.mouse.click(t.x + t.width - 3, t.y + t.height / 2);
      if (await p.locator('#page[data-mode=film] .astre[data-icone=joue]').count()) {
        await p.locator('.astre').evaluate(b => b.click());
      }
      await p.locator('.question').waitFor();
    };
    const joue = () => p.locator('.astre[data-icone="pause"]').waitFor();
    const debut = p.locator('.affiche .suite');
    await p.goto(url.href);
    await p.waitForSelector('html[data-pret]');
    // La toile s'adapte au support. Au maximum deux pixels par point du support
    // pour la largeur minimale demandée, avec la limite de 16 Mpx du moteur.
    const [l, h, css] = await p.locator('.film.la canvas').last().evaluate(c => [c.width,c.height,c.clientWidth]);
    console.log(width, height, 'toile', l, h, 'largeur CSS', css);
    assert.ok(l >= Math.min(css * 2, height > width ? 2160 : 3840) - 2);
    assert.ok(h > 0 && l * h <= 16008000);
    if (width === 3840) assert.ok(l >= 3840 && h >= 2160);
    assert.equal(await debut.innerText(), 'Commencer');
    await photo('affiche');
    await ouvre();
    await photo('plan');
    assert.equal(await plan.locator('.chapitre:disabled').count(), 4);
    assert.deepEqual(await plan.locator('.repere').allTextContents(), ['A.', 'B.', 'C.', 'D.', 'E.']);
    assert.equal(await plan.locator('.chapitre svg,.intitule').count(), 0);
    await retour();
    if (width === 390) {
      await ouvre();
      await plan.locator('.chapitre').first().click();
    } else await debut.click();
    await joue();
    await p.waitForFunction(() => window.plages.length > 0);
    await p.waitForTimeout(350);
    await ouvre();
    const position = await p.locator('.piste').getAttribute('aria-valuenow');
    await p.waitForTimeout(300);
    assert.equal(await p.locator('.piste').getAttribute('aria-valuenow'), position);
    assert.equal(await p.locator('.astre').getAttribute('data-icone'), 'joue');
    if (width > 1000) await p.mouse.click(width - 15, 65);
    else await plan.locator('.fermer').click();
    await plan.waitFor({ state: 'hidden' });
    await joue();
    await p.waitForFunction(() => window.plages.length > 1);
    const [avant, apres] = await p.evaluate(() => window.plages);
    assert.ok(apres > avant, 'La piste doit reprendre là où elle a été arrêtée');
    await p.locator('.astre').evaluate(b => b.click());
    await ouvre(); await retour();
    assert.equal(await p.locator('.astre').getAttribute('data-icone'), 'joue');
    await fin();
    const options = p.locator('.question.choix .mot.option');
    await options.first().waitFor();
    await photo('choix');
    assert.equal(await p.locator('.piste').getAttribute('aria-valuenow'), '26');
    await options.first().click();
    await photo('erreur');
    await ouvre();
    await plan.locator('.bas-plan .action').click();
    await plan.waitFor({ state: 'hidden' });
    assert.ok(await options.first().isDisabled());
    await options.nth(1).click();
    await p.locator('.question.gagne').waitFor();
    await photo('juste');
    await ouvre();
    assert.equal(await plan.locator('.chapitre:disabled').count(), 3);
    assert.equal(await plan.locator('progress').evaluate(e => e.value), 1);
    await plan.locator('.chapitre').nth(1).click();
    await joue();
    await p.locator('.ou').filter({hasText:'La largeur d’une figure'}).waitFor({state:'attached'});
    await p.reload();
    await p.waitForSelector('html[data-pret]');
    assert.equal(await debut.innerText(), 'Reprendre');
    await photo('reprise');
    await ouvre();
    await photo('avance');
    assert.match(await plan.locator('[aria-current]').innerText(), /La largeur/);
    await retour();
    await debut.click();
    await joue();
    await p.locator('.ou').filter({hasText:'La largeur d’une figure'}).waitFor({state:'attached'});
    if (width === 390) {
      const suivant = () => p.locator('.question.gagne .suite').click();
      const saisie = async valeur => {
        await p.locator('.saisie').fill(valeur);
        await p.locator('.va').click();
        await suivant();
      };
      await fin();
      await saisie('5');
      await photo('formules');
      assert.equal(await p.locator('.piste').getAttribute('aria-valuenow'), '54');
      await options.nth(1).click(); await suivant();
      await joue(); await fin();
      // Déplacer le point vers le sommet C dans le repère portrait de la leçon.
      await photo('point');
      const h = await p.locator('.halo').boundingBox();
      const t = await p.locator('.film.la canvas').first().boundingBox();
      await p.mouse.move(h.x, h.y);
      await p.mouse.down();
      await p.mouse.move(t.x + t.width * (.5 + 1.65 / 8), t.y + t.height * (.5 + (.2 + .2887 * 3.3) / 8.6), { steps: 8 });
      await p.mouse.up();
      await suivant();
      await photo('arc');
      await options.nth(1).click(); await suivant();
      await joue(); await fin();
      await photo('calcul');
      for (const i of [3, 2, 1]) await p.locator('.completer .mots .mot').nth(i).click();
      await suivant();
      await options.nth(1).click(); await suivant();
      await joue(); await fin();
      const multiples = p.locator('.toucher .option');
      await multiples.first().click();
      await ouvre(); await retour();
      assert.equal(await multiples.first().getAttribute('aria-pressed'), 'true');
      await photo('multiple');
      await multiples.nth(2).click(); await suivant();
      await saisie('20');
      await p.locator('.bilan').waitFor();
      await ouvre();
      assert.equal(await plan.locator('progress').evaluate(e => e.value), 9);
      assert.equal(await plan.locator('.chapitre:disabled').count(), 0);
      await photo('termine');
      await retour(); await p.reload();
      await p.waitForSelector('html[data-pret]');
      assert.equal(await debut.innerText(), 'Revoir');
      console.log('Parcours des neuf questions vérifié');
    }
    await p.close();
    console.log(`${width} px vérifié`);
  }
  assert.deepEqual(erreurs, []);
} finally { await chrome.close(); }
