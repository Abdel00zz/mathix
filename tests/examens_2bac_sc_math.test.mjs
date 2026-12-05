import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';

const EXAM_DIR = path.resolve('public/data/2eme-bac-sc-math/examen');
const INDEX = JSON.parse(fs.readFileSync(path.join(EXAM_DIR, 'index.json'), 'utf8'));

test('SM index.json lists all 34 available 2008-2025 sessions sorted newest first with accurate themeDistribution', () => {
  assert.equal(INDEX.classId, '2eme-bac-sc-math');
  assert.equal(INDEX.examens.length, 34, `expected 34 exams, got ${INDEX.examens.length}`);

  const ids = new Set(INDEX.examens.map((e) => e.id));
  assert.ok(!ids.has('nat-sm-2023-n'), 'nat-sm-2023-n should not be present');
  assert.ok(!ids.has('nat-sm-2024-r'), 'nat-sm-2024-r should not be present');
  assert.ok(!fs.existsSync(path.join(EXAM_DIR, 'nat_2023_normale.json')));
  assert.ok(!fs.existsSync(path.join(EXAM_DIR, 'nat_2024_rattrapage.json')));

  for (let y = 2008; y <= 2025; y++) {
    if (y !== 2023) assert.ok(ids.has(`nat-sm-${y}-n`), `missing nat-sm-${y}-n`);
    if (y !== 2024) assert.ok(ids.has(`nat-sm-${y}-r`), `missing nat-sm-${y}-r`);
  }

  for (let i = 1; i < INDEX.examens.length; i++) {
    assert.ok(
      INDEX.examens[i - 1].year >= INDEX.examens[i].year,
      `exams not sorted descending at index ${i}`,
    );
    if (INDEX.examens[i - 1].year === INDEX.examens[i].year) {
      assert.equal(INDEX.examens[i - 1].session, 'rattrapage');
      assert.equal(INDEX.examens[i].session, 'normale');
    }
  }

  const computedDist = {};
  for (const entry of INDEX.examens) {
    const doc = JSON.parse(fs.readFileSync(path.resolve('public', entry.path), 'utf8'));
    const examThemes = new Set();
    for (const ex of doc.exercises) {
      examThemes.add(ex.theme);
      for (const st of ex.subThemes || []) examThemes.add(st);
    }
    for (const t of examThemes) {
      computedDist[t] = (computedDist[t] || 0) + 1;
    }
  }

  assert.deepEqual(INDEX.themeDistribution, computedDist);
  for (const t of INDEX.themes) {
    assert.ok((INDEX.themeDistribution[t.id] || 0) > 0, `theme ${t.id} has zero count`);
  }
});

test('all 34 SM exam JSONs sum to 20 points, match baremes, have targeted hints and structured corrections', () => {
  const validThemes = new Set(INDEX.themes.map((t) => t.id));

  for (const entry of INDEX.examens) {
    const filePath = path.resolve('public', entry.path);
    assert.ok(fs.existsSync(filePath), `missing file ${entry.path}`);
    const doc = JSON.parse(fs.readFileSync(filePath, 'utf8'));

    assert.equal(doc.id, entry.id);
    assert.equal(doc.year, entry.year);
    assert.equal(doc.session, entry.session);
    assert.equal(doc.classId, '2eme-bac-sc-math');
    assert.equal(doc.duration, 240);
    assert.equal(doc.coefficient, 9);
    assert.equal(doc.totalPoints, 20);
    assert.equal(doc.exercises.length, entry.exerciseCount, `${entry.id} exerciseCount mismatch`);

    let nonOptionalPoints = 0;
    const optionalPoints = [];

    for (const ex of doc.exercises) {
      assert.ok(validThemes.has(ex.theme), `unknown theme ${ex.theme} in ${entry.id}`);
      for (const st of ex.subThemes || []) {
        assert.ok(validThemes.has(st), `unknown subTheme ${st} in ${entry.id}`);
      }

      if (ex.optional) {
        optionalPoints.push(ex.points);
      } else {
        nonOptionalPoints += ex.points;
      }

      let exBaremeSum = 0;
      for (const q of ex.questions) {
        if (q.type === 'partie') continue;
        const items = Array.isArray(q.subQuestions) && q.subQuestions.length > 0 ? q.subQuestions : [q];
        for (const item of items) {
          assert.equal(typeof item.bareme, 'number', `missing numeric bareme on ${entry.id}/${ex.id}/${item.id}`);
          assert.ok(item.bareme > 0, `non-positive bareme on ${entry.id}/${ex.id}/${item.id}`);
          exBaremeSum += item.bareme;

          assert.equal(typeof item.hint, 'string', `missing hint on ${entry.id}/${ex.id}/${item.id}`);
          assert.ok(item.hint.trim().length >= 20, `hint too short on ${entry.id}/${ex.id}/${item.id}`);

          assert.equal(typeof item.correction, 'string', `missing correction on ${entry.id}/${ex.id}/${item.id}`);
          assert.ok(item.correction.includes('\\method'), `missing \\method in ${entry.id}/${ex.id}/${item.id}`);
          assert.ok(item.correction.includes('\\step'), `missing \\step in ${entry.id}/${ex.id}/${item.id}`);
          assert.ok(item.correction.includes('\\conclusion'), `missing \\conclusion in ${entry.id}/${ex.id}/${item.id}`);
          assert.ok(!/\|---\|/.test(item.correction), `markdown table found in ${entry.id}/${ex.id}/${item.id}`);
        }
      }

      assert.ok(
        Math.abs(exBaremeSum - ex.points) < 1e-6,
        `${entry.id}/${ex.id} bareme sum ${exBaremeSum} !== points ${ex.points}`,
      );
    }

    const effectiveTotal = optionalPoints.length > 0 ? nonOptionalPoints + optionalPoints[0] : nonOptionalPoints;
    if (optionalPoints.length > 1) {
      for (const p of optionalPoints) {
        assert.equal(p, optionalPoints[0], `optional exercises should have equal points in ${entry.id}`);
      }
    }
    assert.ok(Math.abs(effectiveTotal - 20) < 1e-6, `${entry.id} effective points ${effectiveTotal} !== 20`);
  }
});
