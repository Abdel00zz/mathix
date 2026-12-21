import fs from 'node:fs';
import path from 'node:path';

export function checkShell(root, source) {
  const match = source.match(/const\s+SHELL_URLS\s*=\s*(?:\/\*[\s\S]*?\*\/\s*)?(\[[\s\S]*?\])/);
  const urls = match ? JSON.parse(match[1]) : [];
  if (!urls.length) throw new Error('SHELL_URLS vide ou introuvable');
  for (const url of urls) {
    const file = new URL(url, 'https://mathix.local/').pathname;
    if (!fs.statSync(path.join(root, file === '/' ? 'index.html' : file), { throwIfNoEntry: false })?.isFile()) {
      throw new Error('Ressource SHELL_URLS manquante : ' + url);
    }
  }
  return urls.length;
}
