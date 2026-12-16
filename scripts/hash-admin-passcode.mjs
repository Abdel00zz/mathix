#!/usr/bin/env node
/**
 * scripts/hash-admin-passcode.mjs — Génère la valeur de `ADMIN_PASSCODE_HASH`.
 *
 * Usage : node scripts/hash-admin-passcode.mjs
 * Le code est demandé au clavier (masqué), jamais passé en argument : il ne reste
 * ni dans l'historique du terminal ni dans la liste des processus.
 * Copier la ligne affichée dans Vercel › Settings › Environment Variables
 * (ADMIN_PASSCODE_HASH), puis redéployer. Format « sel:hash » scrypt
 * (N=16384, r=8, p=1, 32 octets), lu par api/_auth.js et par le serveur Rust.
 */
import crypto from 'node:crypto';
import readline from 'node:readline';

function ask(prompt) {
  return new Promise((resolve) => {
    const rl = readline.createInterface({ input: process.stdin, output: process.stdout, terminal: true });
    rl._writeToOutput = (s) => { if (s.startsWith(prompt)) rl.output.write(prompt); };
    rl.question(prompt, (answer) => { rl.close(); process.stdout.write('\n'); resolve(answer); });
  });
}

const code = (await ask('Nouveau code administrateur : ')).trim();
if (code.length < 12) {
  console.error('Code trop court : 12 caractères au minimum (lettres, chiffres et symboles mêlés).');
  process.exit(1);
}
const again = (await ask('Confirmer le code : ')).trim();
if (again !== code) {
  console.error('Les deux saisies diffèrent.');
  process.exit(1);
}
const salt = crypto.randomBytes(16).toString('hex');
const hash = crypto.scryptSync(code, salt, 32).toString('hex');
console.log(`\nADMIN_PASSCODE_HASH=${salt}:${hash}\n`);
