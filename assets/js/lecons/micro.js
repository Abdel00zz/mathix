/* Le micro : une prise, son niveau pendant qu'on parle, puis le son coupé et réglé comme toutes les autres voix des leçons. */
import { HZ, regle } from '../../../engines/tikz/src/manim/prises.js';

/** Un son enregistré ou choisi sur l'ordinateur, en une voie à 48 kHz. */
async function lisSon(donnees) {
  const a = await new OfflineAudioContext(1, 1, HZ).decodeAudioData(donnees), x = new Float32Array(a.length);
  for (let v = 0; v < a.numberOfChannels; v++) { const c = a.getChannelData(v); for (let i = 0; i < x.length; i++) x[i] += c[i] / a.numberOfChannels; }
  return x;
}
/** La prise prête : silences coupés, niveau de référence. Une prise muette est refusée avec une phrase claire. */
export async function prepare(blob) {
  let x;
  try { x = await lisSon(await blob.arrayBuffer()); } catch { throw Error('Ce son ne se lit pas. Choisissez un fichier wav, mp3 ou m4a.'); }
  try { return regle(x); } catch { throw Error('On n’entend rien sur cette prise. Vérifiez le micro, puis recommencez.'); }
}

/** Ouvre le micro une fois et le garde pour les prises suivantes. `surNiveau(0…1)` est appelé pendant la prise. */
export function ouvreMicro({ surNiveau } = {}) {
  let flux = null, son = null, analyse = null, cours = null, image = 0;
  async function branche() {
    if (flux?.active) return;
    if (!navigator.mediaDevices?.getUserMedia) throw Error('Ce navigateur ne donne pas accès au micro.');
    try { flux = await navigator.mediaDevices.getUserMedia({ audio: { channelCount: 1, echoCancellation: false, noiseSuppression: false, autoGainControl: false } }); }
    catch (e) { throw Error(e.name === 'NotAllowedError' ? 'Le micro est refusé. Autorisez-le dans la barre d’adresse, puis recommencez.' : 'Aucun micro trouvé sur cet ordinateur.'); }
    son ??= new AudioContext();
    await son.resume();
    analyse = son.createAnalyser(); analyse.fftSize = 1024;
    son.createMediaStreamSource(flux).connect(analyse);
  }
  function mesure() {
    const t = new Float32Array(analyse.fftSize); analyse.getFloatTimeDomainData(t);
    let s = 0; for (const v of t) s += v * v;
    surNiveau?.(Math.max(0, Math.min(1, 1 + (10 * Math.log10(s / t.length + 1e-9)) / 60)));
    image = requestAnimationFrame(mesure);
  }
  return {
    get enregistre() { return !!cours; },
    async commence() {
      await branche();
      const m = new MediaRecorder(flux, { audioBitsPerSecond: 256000 }), l = [];
      m.ondataavailable = (e) => l.push(e.data);
      cours = { m, fini: new Promise((ok) => { m.onstop = () => ok(new Blob(l, { type: m.mimeType })); }) };
      m.start(); mesure();
    },
    /** Arrête la prise et rend le son brut. */
    async arrete() {
      const c = cours; cours = null; cancelAnimationFrame(image); surNiveau?.(0);
      c.m.stop(); return c.fini;
    },
    ferme() { cancelAnimationFrame(image); if (cours) { cours.m.stop(); cours = null; } flux?.getTracks().forEach((t) => t.stop()); flux = null; son?.close(); son = null; },
  };
}
