// Titres des révisions : ceux d'un manuel. Une notion porte son nom, une méthode un verbe à l'infinitif.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { formuleNue, formuleNueQuestion, texErrors } from '../scripts/lib/tex.mjs';

const DATA = path.resolve('public/data');
const fiches = fs.readdirSync(DATA, { recursive: true })
  .map((f) => String(f).replace(/\\/g, '/'))
  .filter((f) => /\/revisions\/[^/]+\.json$/.test(f))
  .map((f) => ({ f, d: JSON.parse(fs.readFileSync(path.join(DATA, f), 'utf8')) }))
  .filter(({ d }) => d.format === 'express');

const QUESTION = /[?؟]\s*$|^(Comment|Pourquoi|Quand|Combien|Où|Quel(le)?s?|Qu['’]est-ce|Que|À quoi|Et si)\s/;
/** Longueur lue : une formule compte pour ses symboles, pas pour ses commandes. */
const lu = (t) => t.replace(/\\[a-zA-Z]+|[{}$^_\\]/g, '').length;

test('aucun titre de révision n’est une question', () => {
  assert.ok(fiches.length > 90);
  const fautes = [];
  for (const { f, d } of fiches) {
    d.sections.forEach((s, i) => {
      for (const [ou, o] of [[`${i}`, s], ...(s.blocks ?? []).map((b, j) => [`${i}.${j}`, b])]) {
        for (const t of [o.title, o.titleAr]) if (t && QUESTION.test(t.trim())) fautes.push(`${f} ${ou} : ${t}`);
      }
    });
  }
  assert.deepEqual(fautes, []);
});

test('les titres restent courts, et le sommaire n’est jamais coupé', () => {
  const fautes = [];
  for (const { f, d } of fiches) {
    for (const s of d.sections) {
      if (lu(s.title) > 72) fautes.push(`${f} : ${s.title}`);
      if (s.court && (/…$/.test(s.court) || lu(s.court) > 50)) fautes.push(`${f} [court] : ${s.court}`);
      for (const b of s.blocks ?? []) if (b.title && lu(b.title) > 80) fautes.push(`${f} : ${b.title}`);
    }
  }
  assert.deepEqual(fautes, []);
});

test('le nom d’un théorème n’est pas resté entre crochets dans le texte', () => {
  for (const { f, d } of fiches) {
    for (const s of d.sections) for (const b of s.blocks ?? []) {
      const debut = b.body?.[0], t = typeof debut === 'string' ? debut : debut?.text ?? '';
      assert.doesNotMatch(t, /^\[[A-ZÀ-Ý][^\]]*\]/, f);
    }
  }
});

test('une formule dans un titre s’écrit en LaTeX, et ce LaTeX est juste', () => {
  assert.ok(formuleNue('Les fonctions √(x + a) et ax³') && formuleNue('المجموعة Z/nZ') && !formuleNue('Fonctions $f+\\lambda$ et $\\lambda f$'));
  const fautes = [];
  const voir = (f, o) => {
    for (const k of ['title', 'titleAr', 'court', 'titre']) {
      const t = o?.[k];
      if (!t) continue;
      if (formuleNue(t)) fautes.push(`${f} : ${t}`);
      for (const e of texErrors(f, t)) fautes.push(`${t} → ${e}`);
    }
  };
  // La question posée au-dessus d'une figure se lit comme un titre.
  assert.ok(formuleNueQuestion('Que fait 2x ?') && formuleNueQuestion('À la distance R ?') && !formuleNueQuestion('Que vaut $a+b$ ?') && !formuleNueQuestion('Y a-t-il un vecteur de trop ?'));
  const figures = (f, o) => {
    if (Array.isArray(o)) { for (const x of o) figures(f, x); return; }
    if (!o || typeof o !== 'object') return;
    if (o.t === 'figure' && o.legend) {
      if (formuleNueQuestion(o.legend)) fautes.push(`${f}, figure ${o.ref} : ${o.legend}`);
      for (const e of texErrors(f, o.legend)) fautes.push(`${o.legend} → ${e}`);
    }
    for (const x of Object.values(o)) figures(f, x);
  };
  for (const { f, d } of fiches) {
    figures(f, d.sections);
    voir(f, d.header);
    for (const s of d.sections) { voir(f, s); for (const b of s.blocks ?? []) { voir(f, b); for (const e of b.etapes ?? []) voir(f, e); } }
  }
  assert.deepEqual(fautes, []);
});
