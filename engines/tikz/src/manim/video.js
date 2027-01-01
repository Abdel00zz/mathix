// Enregistre une scène en MP4, image par image : chaque image est dessinée, codée, puis rangée dans le fichier.
// Rien n'est filmé en direct : un ordinateur lent met plus de temps, mais ne perd aucune image.
import { surfaceDeCarte } from './carte.js';
const NIVEAUX = ['avc1.64003c', 'avc1.640034', 'avc1.640033', 'avc1.640028']; // H.264 High, du plus grand cadre au plus courant
const LARGEURS = [3840, 3200, 2560, 1920, 1440, 1280];
const CODE = new TextEncoder();
const u32 = (...l) => { const b = new Uint8Array(4 * l.length), v = new DataView(b.buffer); l.forEach((x, i) => v.setUint32(4 * i, x)); return b; };
const u16 = (...l) => { const b = new Uint8Array(2 * l.length), v = new DataView(b.buffer); l.forEach((x, i) => v.setUint16(2 * i, x)); return b; };
/** Une boîte MP4 : sa taille, son nom, son contenu. */
function boite(nom, ...parts) {
  const l = parts.map((p) => (typeof p === 'string' ? CODE.encode(p) : p)), b = new Uint8Array(8 + l.reduce((n, p) => n + p.length, 0));
  b.set(u32(b.length));
  b.set(CODE.encode(nom), 4);
  let k = 8;
  for (const p of l) { b.set(p, k); k += p.length; }
  return b;
}
const MATRICE = u32(0x10000, 0, 0, 0, 0x10000, 0, 0, 0, 0x40000000);
/** Numéros des couleurs dans un fichier MP4 (norme H.273). */
const COULEURS = { bt709: 1, smpte170m: 6, bt470bg: 5, 'iec61966-2-1': 13 };

/** Fichier MP4 d'une seule piste. `images` : { octets, cle } dans l'ordre ; `avcC` : réglages du décodeur. */
export function fichierMp4({ largeur, hauteur, cadence, avcC, images, couleurs }) {
  const n = images.length, V0 = u32(0);
  const cles = images.flatMap((x, i) => (x.cle ? [i + 1] : [])), c = couleurs && [couleurs.primaries, couleurs.transfer, couleurs.matrix].map((x) => COULEURS[x]);
  const colr = c?.every(Boolean) ? [boite('colr', 'nclx', u16(...c), new Uint8Array([couleurs.fullRange ? 0x80 : 0]))] : [];
  const avc1 = boite('avc1', u32(0), u16(0, 1), new Uint8Array(16), u16(largeur, hauteur), u32(0x480000, 0x480000, 0), u16(1), new Uint8Array(32), u16(24, 0xffff), boite('avcC', avcC), ...colr);
  const tete = (debut) => boite('moov',
    boite('mvhd', V0, u32(0, 0, cadence, n, 0x10000), u16(0x100, 0), u32(0, 0), MATRICE, new Uint8Array(24), u32(2)),
    boite('trak',
      boite('tkhd', u32(3), u32(0, 0, 1, 0, n, 0, 0, 0, 0), MATRICE, u32(largeur * 65536, hauteur * 65536)),
      boite('mdia',
        boite('mdhd', V0, u32(0, 0, cadence, n), u16(0x55c4, 0)),
        boite('hdlr', V0, u32(0), 'vide', new Uint8Array(12), 'Mathix\0'),
        boite('minf',
          boite('vmhd', u32(1), new Uint8Array(8)),
          boite('dinf', boite('dref', V0, u32(1), boite('url ', u32(1)))),
          boite('stbl',
            boite('stsd', V0, u32(1), avc1),
            boite('stts', V0, u32(1, n, 1)),
            boite('stss', V0, u32(cles.length, ...cles)),
            boite('stsc', V0, u32(1, 1, n, 1)),
            boite('stsz', V0, u32(0, n, ...images.map((x) => x.octets.length))),
            boite('stco', V0, u32(1, debut)))))));
  const ftyp = boite('ftyp', 'isom', u32(0x200), 'isomiso2avc1mp41'), debut = ftyp.length + tete(0).length + 8;
  const poids = images.reduce((s, x) => s + x.octets.length, 0);
  return new Blob([ftyp, tete(debut), u32(poids + 8), 'mdat', ...images.map((x) => x.octets)], { type: 'video/mp4' });
}

/** Le meilleur réglage que cet appareil sait coder, du plus large au plus étroit ; `null` s'il ne code pas de MP4. */
async function reglage(cadre, largeurs, cadence) {
  if (!globalThis.VideoEncoder) return null;
  for (const width of largeurs) {
    const height = Math.round((width * cadre[1]) / cadre[0] / 2) * 2;
    for (const codec of NIVEAUX) {
      const c = { codec, width, height, framerate: cadence, bitrate: Math.round(width * height * cadence * 0.09), bitrateMode: 'variable', avc: { format: 'avc' } };
      try { if ((await VideoEncoder.isConfigSupported(c)).supported) return c; } catch { /* réglage inconnu de ce navigateur */ }
    }
  }
  return null;
}

/**
 * Filme `film` (moteur.js). Options : largeur voulue, cadence, surAvance(part de 0 à 1), arret() vrai pour abandonner.
 * `carte` : la carte graphique dessine les images, aux traits plus fins ; si elle s'arrête, un canevas ordinaire finit le film.
 * Rend { fichier, largeur, hauteur }, ou `null` si le navigateur ne sait pas coder ainsi.
 */
export async function filmer(film, { largeur = 3840, cadence = 60, surAvance, arret, carte = null } = {}) {
  const c = await reglage(film.cadre, LARGEURS.filter((l) => l <= largeur), cadence);
  if (!c) return null;
  const neuve = () => Object.assign(document.createElement('canvas'), { width: c.width, height: c.height });
  let toile = neuve(), surface = carte && !carte.perdue ? surfaceDeCarte(carte, toile, false) : null, ctx = surface;
  const ordinaire = () => { surface?.ferme(); surface = null; toile = neuve(); ctx = toile.getContext('2d', { alpha: false }); };
  if (!ctx) ordinaire();
  const images = [], n = Math.ceil((film.duree + 0.5) * cadence); // une demi-seconde sur la dernière image
  let avcC = null, couleurs = null, faute = null;
  const code = new VideoEncoder({
    output(x, m) {
      if (m?.decoderConfig?.description) { const d = m.decoderConfig.description; avcC = new Uint8Array(d.buffer ? d.buffer.slice(d.byteOffset, d.byteOffset + d.byteLength) : d.slice(0)); couleurs = m.decoderConfig.colorSpace; }
      const octets = new Uint8Array(x.byteLength);
      x.copyTo(octets);
      images.push({ octets, cle: x.type === 'key' });
    },
    error(e) { faute = e; },
  });
  try {
    code.configure(c);
    for (let i = 0; i < n; i++) {
      if (faute) throw faute;
      if (arret?.()) return null;
      film.dessine(ctx, Math.min(i / cadence, film.duree));
      if (surface && carte.perdue) { ordinaire(); film.dessine(ctx, Math.min(i / cadence, film.duree)); }
      const image = new VideoFrame(toile, { timestamp: Math.round((i * 1e6) / cadence), duration: Math.round(1e6 / cadence) });
      code.encode(image, { keyFrame: i % (2 * cadence) === 0 });
      image.close();
      // Laisse le codeur et la page respirer : sans cela, les images s'empileraient en mémoire.
      while (code.encodeQueueSize > 4 && !faute) await new Promise((ok) => { setTimeout(ok, 2); });
      if (i % 10 === 0) { surAvance?.(i / n); await new Promise((ok) => { setTimeout(ok); }); }
    }
    await code.flush();
    if (faute) throw faute;
  } finally { surface?.ferme(); if (code.state !== 'closed') code.close(); }
  surAvance?.(1);
  return { fichier: fichierMp4({ largeur: c.width, hauteur: c.height, cadence, avcC, images, couleurs }), largeur: c.width, hauteur: c.height };
}
