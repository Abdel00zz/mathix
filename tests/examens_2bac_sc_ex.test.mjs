import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';

const EXAM_DIR = path.resolve('public/data/2eme-bac-sc-ex/examen');
const INDEX = JSON.parse(fs.readFileSync(path.join(EXAM_DIR, 'index.json'), 'utf8'));

test('index.json lists all 37 2008-2025 sessions sorted newest first with accurate themeDistribution', () => {
  assert.equal(INDEX.classId, '2eme-bac-sc-ex');
  assert.equal(INDEX.examens.length, 37, `expected 37 exams, got ${INDEX.examens.length}`);

  const ids = new Set(INDEX.examens.map((e) => e.id));

  for (let y = 2008; y <= 2025; y++) {
    assert.ok(ids.has(`nat-${y}-r`), `missing nat-${y}-r`);
    if (y === 2015) {
      assert.ok(ids.has('nat-2015-n1'), 'missing nat-2015-n1');
      assert.ok(ids.has('nat-2015-n2'), 'missing nat-2015-n2');
    } else {
      assert.ok(ids.has(`nat-${y}-n`), `missing nat-${y}-n`);
    }
  }

  for (let i = 1; i < INDEX.examens.length; i++) {
    assert.ok(
      INDEX.examens[i - 1].year >= INDEX.examens[i].year,
      `exams not sorted descending at index ${i}`,
    );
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
  assert.equal(INDEX.themeDistribution['suites-numeriques'], 37);
  assert.equal(INDEX.themeDistribution.analyse, 37);
  assert.equal(INDEX.themeDistribution['nombres-complexes'], 37);
  assert.equal(INDEX.themeDistribution['geometrie-espace'], 31);
  assert.equal(INDEX.themeDistribution.probabilites, 31);
});

test('all 37 exam JSONs sum to 20 points, match baremes, have targeted hints, and 2008 + 2024-2025 include structured corrections', () => {
  const validThemes = new Set(INDEX.themes.map((t) => t.id));

  for (const entry of INDEX.examens) {
    const filePath = path.resolve('public', entry.path);
    assert.ok(fs.existsSync(filePath), `missing file ${entry.path}`);
    const doc = JSON.parse(fs.readFileSync(filePath, 'utf8'));

    assert.equal(doc.id, entry.id);
    assert.equal(doc.year, entry.year);
    assert.equal(doc.session, entry.session);
    assert.equal(doc.classId, '2eme-bac-sc-ex');
    assert.equal(doc.duration, 180);
    assert.equal(doc.coefficient, 7);
    assert.equal(doc.totalPoints, 20);
    assert.equal(doc.exercises.length, entry.exerciseCount, `${entry.id} exerciseCount mismatch`);

    let examPoints = 0;
    let hasSuite = false;

    for (const ex of doc.exercises) {
      assert.ok(validThemes.has(ex.theme), `unknown theme ${ex.theme} in ${entry.id}`);
      for (const st of ex.subThemes || []) {
        assert.ok(validThemes.has(st), `unknown subTheme ${st} in ${entry.id}`);
      }
      if (ex.theme === 'suites-numeriques' || (ex.subThemes || []).includes('suites-numeriques')) {
        hasSuite = true;
      }

      examPoints += ex.points;
      let exBaremeSum = 0;

      for (const q of ex.questions) {
        if (q.type === 'partie') continue;
        const items = Array.isArray(q.subQuestions) && q.subQuestions.length > 0 ? q.subQuestions : [q];
        for (const item of items) {
          assert.equal(typeof item.bareme, 'number', `missing numeric bareme on ${entry.id}/${ex.id}/${item.id}`);
          assert.ok(item.bareme > 0, `non-positive bareme on ${entry.id}/${ex.id}/${item.id}`);
          exBaremeSum += item.bareme;

          assert.equal(typeof item.hint, 'string', `missing hint on ${entry.id}/${ex.id}/${item.id}`);
          const minHintLen = doc.year === 2008 || doc.year >= 2017 ? 50 : 25;
          assert.ok(item.hint.trim().length >= minHintLen, `hint too short on ${entry.id}/${ex.id}/${item.id}`);

          if (doc.year === 2008 || doc.year === 2024 || doc.year === 2025) {
            assert.equal(typeof item.correction, 'string', `missing correction on ${entry.id}/${ex.id}/${item.id}`);
            assert.ok(item.correction.includes('\\conclusion'), `missing \\conclusion in ${entry.id}/${ex.id}/${item.id}`);
            if (doc.year === 2024 || doc.year === 2025) {
              assert.ok(item.correction.includes('\\method'), `missing \\method in ${entry.id}/${ex.id}/${item.id}`);
              assert.ok(item.correction.includes('\\step'), `missing \\step in ${entry.id}/${ex.id}/${item.id}`);
            }
          }
          if (typeof item.correction === 'string') {
            assert.ok(!/\|---/.test(item.correction), `markdown table found in ${entry.id}/${ex.id}/${item.id}`);
          }
        }
      }

      assert.ok(
        Math.abs(exBaremeSum - ex.points) < 1e-6,
        `${entry.id}/${ex.id} bareme sum ${exBaremeSum} !== points ${ex.points}`,
      );
    }

    assert.ok(Math.abs(examPoints - 20) < 1e-6, `${entry.id} total exercise points ${examPoints} !== 20`);
    assert.ok(hasSuite, `${entry.id} should match suites-numeriques via theme or subThemes`);
  }
});
