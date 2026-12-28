import test from 'node:test';
import assert from 'node:assert/strict';
import { planifie, visibilite, annule } from '../src/figure/horloge.js';
import { marque } from '../src/figure/cadence.js';
import { anime, reprend, suspend, arrete } from '../src/figure/lecture.js';

test('Film, geste et simulation partagent une seule image et la simulation dort hors écran', async (t) => {
  const file = new Map();
  let prochain = 0,
    pas = 0,
    peint = 0;
  const ancien = [globalThis.requestAnimationFrame, globalThis.cancelAnimationFrame];
  t.after(() => {
    [globalThis.requestAnimationFrame, globalThis.cancelAnimationFrame] = ancien;
  });
  globalThis.requestAnimationFrame = (f) => {
    file.set(++prochain, f);
    return prochain;
  };
  globalThis.cancelAnimationFrame = (n) => file.delete(n);
  function image(ms) {
    assert.equal(file.size, 1);
    const [cle, fn] = file.entries().next().value;
    file.delete(cle);
    fn(ms);
  }
  const figure = {
    visible: true,
    enMarche: true,
    V: { a: 0 },
    P: {},
    D: { vitesse: 1 },
    message: { hidden: true },
    dessine() {
      peint++;
    },
    planifie() {
      planifie(this);
    },
    mouvement() {},
    emet() {},
    arrete() {
      arrete(this);
    },
    erreur(e) {
      throw e;
    },
    sim: {
      avance(dt) {
        assert.ok(dt > 0 && dt < 0.1);
        pas++;
        return true;
      },
    },
  };
  const fini = anime(figure, { a: 1 }, 40);
  marque(figure);
  marque(figure);
  image(0);
  image(20);
  assert.equal(peint, 2);
  assert.equal(pas, 2);
  assert.ok(figure.V.a > 0 && figure.V.a < 1);
  suspend(figure);
  visibilite(figure, false);
  assert.equal(file.size, 0);
  visibilite(figure, true);
  reprend(figure);
  image(1000);
  image(1020);
  assert.equal(await fini, figure);
  assert.equal(figure.V.a, 1);
  assert.equal(peint, 4);
  assert.equal(pas, 4);
  annule(figure);
  assert.equal(file.size, 0);
});
