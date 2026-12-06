import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import esbuild from 'esbuild';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const ROOT = path.resolve(__dirname, '..');

const CSS_ORDER = [
  'tokens',
  'base',
  'motions',
  'components',
  'math',
  'tkz',
  'views',
  'lesson',
  'exercise',
  'studio',
];

async function build() {
  const minDir = path.join(ROOT, 'assets', 'min');
  fs.mkdirSync(minDir, { recursive: true });

  // 1. Bundle and minify CSS in exact cascade order
  const cssParts = CSS_ORDER.map((name) => {
    const file = path.join(ROOT, 'assets', 'css', `${name}.css`);
    if (!fs.existsSync(file)) {
      throw new Error(`Missing CSS source: ${file}`);
    }
    return fs.readFileSync(file, 'utf8');
  });
  const transformedCss = await esbuild.transform(cssParts.join('\n'), {
    loader: 'css',
    minify: true,
  });
  fs.writeFileSync(path.join(minDir, 'app.min.css'), transformedCss.code, 'utf8');

  // 2. Bundle wasm-host.js -> assets/min/host.min.js
  await esbuild.build({
    entryPoints: [path.join(ROOT, 'assets', 'js', 'wasm-host.js')],
    bundle: true,
    minify: true,
    format: 'esm',
    target: ['es2022'],
    outfile: path.join(minDir, 'host.min.js'),
  });

  // 3. Copy fleck-worklet.js -> assets/min/fleck-worklet.js
  const workletSrc = path.join(ROOT, 'assets', 'js', 'fleck-worklet.js');
  if (fs.existsSync(workletSrc)) {
    fs.copyFileSync(workletSrc, path.join(minDir, 'fleck-worklet.js'));
  }

  console.log('Build complete: assets/min/{app.min.css, host.min.js, fleck-worklet.js}');
}

build().catch((err) => {
  console.error('Build failed:', err);
  process.exit(1);
});
