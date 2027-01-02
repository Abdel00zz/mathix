#!/usr/bin/env node
/* Préparer un cours en PDF pour en tirer une leçon animée (.claude/skills/lecon-animee).
     node scripts/cours-pdf.mjs <cours.pdf> [--pages 3-8] [--images 4,6] [--sortie dossier]
   Écrit le texte page par page dans <dossier>/texte.txt et dit quelles pages regarder en image.
   `--images` photographie les pages nommées (« toutes » pour toutes) : les formules et les figures se lisent là, jamais dans le texte.
   Sans rien installer : le lecteur PDF de macOS. Ailleurs, il dit quoi faire. */
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { execFileSync } from 'node:child_process';

const args = process.argv.slice(2), option = n => { const k = args.indexOf(n); return k < 0 ? null : args.splice(k, 2)[1]; };
const pages = option('--pages'), images = option('--images'), sortie = option('--sortie'), fichier = args[0] && path.resolve(args[0]);
const arrete = s => { console.error(s); process.exit(1); };
if (!fichier) arrete(fs.readFileSync(import.meta.filename, 'utf8').split('*/')[0].replace(/^#!.*\n\/\* /, ''));
if (!fs.existsSync(fichier)) arrete(`Ce fichier n'existe pas : ${fichier}`);
if (process.platform !== 'darwin') arrete('Ce lecteur utilise macOS. Ailleurs : installer poppler (pdftotext, pdftoppm).');

/** « 3-5,8 » donne 3, 4, 5, 8. */
const numeros = s => [...new Set(s.split(',').flatMap(m => { const [a, b = a] = m.split('-').map(Number); if (!(a >= 1 && b >= a)) arrete(`Pages illisibles : ${s}`); return Array.from({ length: b - a + 1 }, (_, i) => a + i); }))];

const dossier = sortie ? path.resolve(sortie) : path.join(os.tmpdir(), 'cours-pdf', path.basename(fichier, path.extname(fichier)));
fs.mkdirSync(dossier, { recursive: true });
const SCRIPT = `ObjC.import('PDFKit'); ObjC.import('AppKit');
function run([fichier, dossier, vues, largeur]) {
  const d = $.PDFDocument.alloc.initWithURL($.NSURL.fileURLWithPath(fichier)); if (d.isNil()) return JSON.stringify({ erreur: 'PDF illisible' });
  if (d.isLocked) return JSON.stringify({ erreur: 'PDF protégé par un mot de passe' });
  const V = JSON.parse(vues), n = d.pageCount, P = [];
  for (let k = 0; k < n; k++) {
    const p = d.pageAtIndex(k); P.push(ObjC.unwrap(p.string) || '');
    if (V !== 'toutes' && !V.includes(k + 1)) continue;
    const r = p.boundsForBox($.kPDFDisplayBoxCropBox), tourne = p.rotation % 180 !== 0, l = tourne ? r.size.height : r.size.width, h = tourne ? r.size.width : r.size.height, e = largeur / l / $.NSScreen.mainScreen.backingScaleFactor;
    const i = p.thumbnailOfSizeForBox($.NSMakeSize(l * e, h * e), $.kPDFDisplayBoxCropBox), b = $.NSBitmapImageRep.imageRepWithData(i.TIFFRepresentation);
    b.representationUsingTypeProperties($.NSBitmapImageFileTypePNG, $()).writeToFileAtomically(dossier + '/page-' + String(k + 1).padStart(3, '0') + '.png', true);
  }
  return JSON.stringify({ P });
}`;
const vues = !images ? [] : images === 'toutes' ? 'toutes' : numeros(images);
const { erreur, P } = JSON.parse(execFileSync('osascript', ['-l', 'JavaScript', '-e', SCRIPT, fichier, dossier, JSON.stringify(vues), '1100'], { encoding: 'utf8', maxBuffer: 1 << 28 }));
if (erreur) arrete(erreur);

const choisies = (pages ? numeros(pages) : P.map((_, i) => i + 1)).filter(n => n <= P.length);
fs.writeFileSync(path.join(dossier, 'texte.txt'), choisies.map(n => `=== page ${n} ===\n${P[n - 1].trim()}\n`).join('\n'));
console.log(`${P.length} pages · texte : ${path.join(dossier, 'texte.txt')}`);
for (const n of choisies) {
  const t = P[n - 1], mots = t.split(/\s+/).filter(w => /\p{L}{2}/u.test(w)).length, signes = (t.match(/[=+∫∑√≤≥∞→⇔⇒∈ℝ\uE000-\uF8FF�]/gu) ?? []).length;
  console.log(`page ${String(n).padStart(3)} : ${String(mots).padStart(4)} mots, ${mots < 25 ? 'à regarder (scan, figure ou page presque vide)' : signes > 12 ? 'à regarder (formules)' : 'surtout du texte'}`);
}
if (vues.length) console.log(`images : ${fs.readdirSync(dossier).filter(f => /^page-\d+\.png$/.test(f)).join(', ')}`);
