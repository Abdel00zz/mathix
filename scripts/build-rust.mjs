#!/usr/bin/env node
/**
 * scripts/build-rust.mjs — compile l'ensemble des moteurs Rust/WASM de Mathix :
 *   1. engines/math_engine.wasm  (wasm32-unknown-unknown --release)
 *   2. engines/json_engine.wasm  (wasm32-unknown-unknown --release)
 *   (+ figure_engine, scene_mixte, manim_engine, rasm et calcul : figures, scènes Manim–TikZ, moteur Manim, langage Rasm et calcul exact)
 *   3. engines/mathix_app.wasm   (SPA élève isolé)
 *   4. engines/mathix_admin.wasm (Console Admin + Studio éditorial)
 *
 * Utilise CARGO_TARGET_DIR=/tmp/mathix-cargo-target par défaut pour ne pas
 * alourdir le dépôt avec le cache de compilation Rust.
 */

import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import url from 'node:url';

const __dirname = path.dirname(url.fileURLToPath(import.meta.url));
const ROOT = path.resolve(__dirname, '..');
const RUST_DIR = path.join(ROOT, 'engines', 'rust');
const ENGINES_DIR = path.join(ROOT, 'engines');
const TARGET_DIR = process.env.CARGO_TARGET_DIR || path.join(os.tmpdir(), 'mathix-cargo-target');

const cargoBin = (() => {
  const homeCargo = path.join(os.homedir(), '.cargo', 'bin', process.platform === 'win32' ? 'cargo.exe' : 'cargo');
  return fs.existsSync(homeCargo) ? homeCargo : 'cargo';
})();

const extraBins = [path.join(os.homedir(), '.cargo', 'bin')];
if (process.platform === 'win32') {
  const gnuSelf = path.join(
    os.homedir(),
    '.rustup',
    'toolchains',
    'stable-x86_64-pc-windows-gnu',
    'lib',
    'rustlib',
    'x86_64-pc-windows-gnu',
    'bin',
    'self-contained',
  );
  if (fs.existsSync(gnuSelf)) extraBins.push(gnuSelf);
}

const env = {
  ...process.env,
  CARGO_TARGET_DIR: TARGET_DIR,
  PATH: `${extraBins.join(path.delimiter)}${path.delimiter}${process.env.PATH || ''}`,
};

function runCargo(args) {
  console.log(`→ cargo ${args.join(' ')}`);
  execFileSync(cargoBin, args, { cwd: RUST_DIR, env, stdio: 'inherit' });
}

// 1. Moteurs WASM32 autonomes (comparaison des moteurs et intégration WASM indépendante du serveur Axum)
const moteurs = ['math_engine', 'json_engine', 'figure_engine', 'scene_mixte', 'manim_engine', 'rasm', 'calcul'];
runCargo(['build', '--release', '--target', 'wasm32-unknown-unknown', ...moteurs.flatMap(nom => ['-p', nom])]);

const wasmOut = path.join(TARGET_DIR, 'wasm32-unknown-unknown', 'release');
for (const moteur of moteurs) {
  const name = `${moteur}.wasm`;
  const src = path.join(wasmOut, name);
  const dst = path.join(ENGINES_DIR, name);
  fs.copyFileSync(src, dst);
  const kb = (fs.statSync(dst).size / 1024).toFixed(1);
  console.log(`✓ ${path.relative(ROOT, dst)} (${kb} Ko)`);
}

// 2. Frontend Student 100% Rust/WASM (zéro code Admin)
runCargo(['build', '--release', '--target', 'wasm32-unknown-unknown', '-p', 'mathix_frontend', '--lib']);
{
  const src = path.join(wasmOut, 'mathix_frontend.wasm');
  const dst = path.join(ENGINES_DIR, 'mathix_app.wasm');
  fs.copyFileSync(src, dst);
  const kb = (fs.statSync(dst).size / 1024).toFixed(1);
  console.log(`✓ ${path.relative(ROOT, dst)} (${kb} Ko)`);
}

// 3. Frontend Admin + Studio éditorial (isolation stricte via --features admin)
runCargo(['build', '--release', '--target', 'wasm32-unknown-unknown', '-p', 'mathix_frontend', '--lib', '--features', 'admin']);
{
  const src = path.join(wasmOut, 'mathix_frontend.wasm');
  const dst = path.join(ENGINES_DIR, 'mathix_admin.wasm');
  fs.copyFileSync(src, dst);
  const kb = (fs.statSync(dst).size / 1024).toFixed(1);
  console.log(`✓ ${path.relative(ROOT, dst)} (${kb} Ko)`);
}

// 4. Pré-génération statique SEO des fiches de révision (binaire natif)
if (!process.argv.includes('--wasm-only')) {
  runCargo(['run', '--release', '-p', 'mathix_frontend', '--features', 'prerender', '--bin', 'prerender_fiches']);
}
