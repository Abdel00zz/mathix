// <mathix-scene> : une scène Manim au milieu d'une page, compilée et jouée par le navigateur du lecteur.
// Elle se commande comme <video> : play(), pause(), currentTime, duration, et les événements du même nom.
//
//   <script type="module" src="mathix-scene.js"></script>
//   <mathix-scene autoplay><script type="text/python"> … </script></mathix-scene>
import { chargerManim, ouvrirManim } from './moteur.js';
import { MOTS, habille, monterManim } from './lecteur.js';

const STYLE = `:host{display:block;position:relative;color:CanvasText}:host([hidden]){display:none}
.lieu{min-height:2rem;--ink:currentColor}.lieu[aria-busy=true]{aspect-ratio:16/9;border-radius:10px;background:color-mix(in srgb,currentColor 6%,transparent)}
.faute{margin:0;padding:12px 14px;border:1px solid #c32f3c;border-radius:10px;color:#c32f3c;font:14px/1.5 ui-monospace,Menlo,Consolas,monospace;white-space:pre-wrap;overflow-wrap:anywhere}
:host([theme=dark]) .faute{color:#ff8b92;border-color:#ff8b92}`;
/** Le moteur est à côté de ce fichier, sauf avis contraire de la page (`MathixScene.wasm`). */
const MOTEUR = new URL('./manim_engine.wasm', import.meta.url);

/** Retire la marge commune : le code suit l'indentation de la page qui l'entoure. Rend aussi le nombre de lignes vides retirées. */
export function aligne(code) {
  const l = code.replace(/\r\n?/g, '\n').split('\n');
  let avant = 0;
  while (l.length && !l[0].trim()) { l.shift(); avant++; }
  while (l.length && !l.at(-1).trim()) l.pop();
  const marge = Math.min(...l.filter((x) => x.trim()).map((x) => x.match(/^[ \t]*/)[0].length));
  return [Number.isFinite(marge) ? l.map((x) => x.slice(marge)).join('\n') : '', avant];
}

/** Dans Node, le moteur se lit sur le disque ; un navigateur le demande à son adresse. */
async function octets(source) {
  if (!(source instanceof URL) || source.protocol !== 'file:' || globalThis.document) return source;
  const fichiers = 'node:fs/promises';
  return (await import(/* webpackIgnore: true */ /* @vite-ignore */ fichiers)).readFile(source);
}

const Base = globalThis.HTMLElement ?? class {};
export class MathixScene extends Base {
  /** Adresse, réponse ou octets du moteur ; à changer avant la première scène. */
  static wasm = MOTEUR;
  static observedAttributes = ['src', 'theme', 'lang', 'controls'];
  #lecteur = null; #tour = 0; #ecrit = null; #lieu; #oeil = null; #joue = false; #promis = null; #tenu = null; #tarde = 0;
  constructor() {
    super();
    const o = this.attachShadow({ mode: 'open' });
    habille(o, STYLE);
    this.#lieu = o.appendChild(Object.assign(document.createElement('div'), { className: 'lieu' }));
    this.#attends();
  }
  #attends() { this.#promis = new Promise((ok, non) => { this.#tenu = [ok, non]; }); this.#promis.catch(() => {}); }

  connectedCallback() {
    // Tant que la page se lit encore, le code de la scène n'est peut-être pas arrivé en entier.
    if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', () => this.#guette(), { once: true }); else queueMicrotask(() => this.#guette());
  }
  disconnectedCallback() { this.#oeil?.disconnect(); this.#oeil = null; queueMicrotask(() => { if (!this.isConnected) this.#range(); }); }
  attributeChangedCallback(n, a, b) { if (a !== b && (this.#lecteur || n === 'src')) this.reload(); }

  /** Une scène loin sous la page attend qu'on s'en approche. `loading="eager"` l'ouvre aussitôt. */
  #guette() {
    if (!this.isConnected || this.#lecteur || this.#oeil) return;
    if (this.getAttribute('loading') === 'eager' || !globalThis.IntersectionObserver) { this.#ouvre(); return; }
    this.#oeil = new IntersectionObserver((l) => { if (l.some((e) => e.isIntersecting)) { this.#oeil?.disconnect(); this.#oeil = null; this.#ouvre(); } }, { rootMargin: '600px' });
    this.#oeil.observe(this);
  }
  #range() { this.#tour++; this.#lecteur?.ferme(); this.#lecteur = null; this.#lieu.replaceChildren(); }
  get #sombre() { const t = this.getAttribute('theme'); return t === 'dark' || (t !== 'light' && matchMedia('(prefers-color-scheme: dark)').matches); }
  get #langue() { return [this.lang, this.closest('[lang]')?.lang, navigator.language].map((x) => (x || '').slice(0, 2).toLowerCase()).find((x) => MOTS[x]) ?? 'en'; }

  async #code() {
    if (this.#ecrit !== null) return [this.#ecrit, 0];
    const src = this.getAttribute('src');
    if (src) { const r = await fetch(new URL(src, this.baseURI)); if (!r.ok) throw new Error(`${src} : HTTP ${r.status}`); return [await r.text(), 0]; }
    return aligne((this.querySelector('script') ?? this).textContent);
  }
  async #ouvre() {
    this.#range();
    const tour = this.#tour;
    this.#lieu.setAttribute('aria-busy', 'true');
    try {
      const [[code, avant]] = await Promise.all([this.#code(), chargerManim(this.constructor.wasm)]);
      if (tour !== this.#tour) return;
      if (!code.trim()) { this.#lieu.removeAttribute('aria-busy'); return; }
      const boite = document.createElement('div');
      const lecteur = await monterManim(boite, code, {
        sombre: this.#sombre, langue: this.#langue, auto: false, depart: +this.getAttribute('start') || 0, nu: this.hasAttribute('transparent'),
        commandes: this.getAttribute('controls') !== 'none', surEtat: () => this.#dis(), surFin: () => this.#evenement('ended'), surFaute: (e) => this.#echoue(e, avant),
      }).catch((e) => { throw Object.assign(e, { avant }); });
      if (tour !== this.#tour) { lecteur.ferme(); return; }
      this.#lecteur = lecteur;
      this.#lieu.removeAttribute('aria-busy');
      this.#lieu.replaceChildren(boite);
      for (const a of lecteur.film.avis) console.info(`<mathix-scene> ${a.ligne + avant} : ${a.message}`);
      this.#tenu[0](this);
      this.#evenement('loadeddata');
      if (this.hasAttribute('autoplay') && !matchMedia('(prefers-reduced-motion: reduce)').matches) lecteur.lis();
    } catch (e) { if (tour === this.#tour) this.#echoue(e, e.avant ?? 0); }
  }
  #echoue(e, avant = 0) {
    const ligne = e.ligne ? e.ligne + avant : 0;
    this.#lieu.removeAttribute('aria-busy');
    this.#lieu.replaceChildren(Object.assign(document.createElement('p'), { className: 'faute', role: 'alert', textContent: `${ligne ? `${MOTS[this.#langue].ligne} ${ligne} : ` : ''}${e.message}` }));
    this.#tenu[1](e);
    this.dispatchEvent(new CustomEvent('error', { detail: { message: e.message, line: ligne } }));
  }
  #evenement(n) { this.dispatchEvent(new Event(n)); }
  #dis() {
    const joue = !!this.#lecteur?.joue;
    if (joue !== this.#joue) { this.#joue = joue; this.#evenement(joue ? 'play' : 'pause'); }
    const x = performance.now();
    if (!joue || x - this.#tarde > 200) { this.#tarde = x; this.#evenement('timeupdate'); }
  }

  /** Tenue quand la scène est prête ; rejetée, avec sa ligne, si elle ne se compile pas. */
  get ready() { return this.#promis; }
  /** Le code de la scène. L'écrire la recompile aussitôt. */
  get source() { return this.#ecrit ?? aligne((this.querySelector('script') ?? this).textContent)[0]; }
  set source(x) { this.#ecrit = String(x); this.reload(); }
  reload() { this.#attends(); if (this.isConnected) { this.#oeil?.disconnect(); this.#oeil = null; this.#ouvre(); } return this.#promis; }
  async play() { await this.#promis; this.#lecteur?.lis(); }
  pause() { this.#lecteur?.pause(); }
  get paused() { return !this.#lecteur?.joue; }
  get ended() { return !!this.#lecteur && this.currentTime >= this.duration; }
  get duration() { return this.#lecteur?.film.duree ?? NaN; }
  get currentTime() { return this.#lecteur?.temps ?? 0; }
  set currentTime(t) { this.#lecteur?.va(+t || 0); }
  /** Les phrases de `next_section`, avec leur instant. */
  get chapters() { return this.#lecteur?.film.etapes.map((e) => ({ time: e.t, text: e.texte })) ?? []; }
  /** L'image d'un instant, en SVG : pour un papier, une impression, un livre. */
  async toSVG(t = this.currentTime, width = 1280) { await this.#promis; return this.#lecteur.film.planche(t, width); }
  /** Le film entier. Rend { fichier: Blob, largeur, hauteur }. */
  async toVideo({ width = 1920, onprogress } = {}) { await this.#promis; return this.#lecteur.video({ largeur: width, surAvance: onprogress }); }
}
if (globalThis.customElements && !customElements.get('mathix-scene')) customElements.define('mathix-scene', MathixScene);

/** La même scène sans balise : `mount(element, code, options)`. `images` : { nom: adresse } des photos que montre ImageMobject. */
export async function mount(el, code, { theme = 'light', autoplay = false, lang = 'en', start = 0, controls = true, transparent = false, images, wasm = MathixScene.wasm } = {}) {
  await chargerManim(wasm);
  return monterManim(el, code, { sombre: theme === 'dark', auto: autoplay, langue: lang, depart: start, commandes: controls, nu: transparent, photos: images });
}
/** Une image en SVG, dans un navigateur ou dans Node : aucun écran n'est nécessaire. */
export async function renderSVG(code, { time = Infinity, width = 1280, theme = 'light', wasm = MathixScene.wasm } = {}) {
  await chargerManim(octets(wasm));
  const film = await ouvrirManim(code, { sombre: theme === 'dark' });
  try { return film.svg(Math.min(time, film.duree), width); } finally { film.ferme(); }
}
