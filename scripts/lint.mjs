import { readdirSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import path from 'node:path';

const files = ['sw.js'];
for (const dir of ['api', 'assets/js', 'scripts', 'server', 'tests']) {
  for (const name of readdirSync(dir, { recursive: true })) {
    if (/\.m?js$/.test(name)) files.push(path.join(dir, name));
  }
}
for (const file of files) execFileSync(process.execPath, ['--check', file], { stdio: 'inherit' });
console.log(files.length, 'fichiers vérifiés');
