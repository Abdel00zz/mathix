import { aDire as dis } from '../../engines/tikz/src/manim/prises.js';

/* Le son d'une vidéo, calculé sur place : aucun fichier, aucun réseau. Des instruments, une nappe qui suit les phrases,
   et la voix française de l'appareil. Une scène demande un son par son nom :
     self.add_sound("cloche 3")          un instrument et un degré de la gamme (1 à 15, du grave à l'aigu)
     self.add_sound("glisse 1 4 2.4")    du degré 1 au degré 4, en 2,4 secondes
     self.add_sound("voix-1.mp3")        un fichier posé à côté de la scène */
const DEMI = [0, 2, 4, 7, 9]; // la gamme pentatonique de ré : toutes ses notes vont ensemble
/** Fréquence du degré `d` ; le degré 1 est le ré du milieu du piano. */
export const hauteur = d => 293.66 * 2 ** (Math.floor((d - 1) / 5) + DEMI[(((d - 1) % 5) + 5) % 5] / 12);
/** Ce que joue la nappe : un accord par phrase ordinaire, à tour de rôle ; un accord à part pour chaque genre. */
const ACCORDS = [[110, 146.83, 220, 329.63], [123.47, 185, 220, 293.66], [98, 146.83, 246.94, 369.99], [110, 164.81, 277.18, 369.99]];
const PAR_GENRE = { definition: [146.83, 220, 369.99, 440], propriete: [146.83, 220, 293.66, 554.37], application: [98, 196, 293.66, 440], attention: [123.47, 174.61, 246.94, 293.66] };
export const INSTRUMENTS = ['cloche', 'corde', 'glisse', 'souffle', 'goutte', 'grave', 'accord'];

/** Les instruments dans un contexte audio, vrai ou hors ligne. `sortie` : l'endroit où brancher une mesure. */
export function atelier(c) {
  const maitre = c.createGain(), presse = c.createDynamicsCompressor(), sortie = c.createGain(), salle = c.createConvolver(), envoi = c.createGain();
  Object.entries({ threshold: -16, knee: 12, ratio: 5, attack: 0.004, release: 0.2 }).forEach(([n, v]) => { presse[n].value = v; });
  sortie.gain.value = 0.9; envoi.gain.value = 0.55; maitre.connect(presse).connect(sortie).connect(c.destination); envoi.connect(salle).connect(maitre);
  // L'écho d'une grande salle : un bruit qui s'éteint, adouci.
  const n = Math.round(c.sampleRate * 2.4), echo = c.createBuffer(2, n, c.sampleRate), bruit = c.createBuffer(1, c.sampleRate * 2, c.sampleRate);
  let g = 7; const hasard = () => ((g = (Math.imul(g, 1664525) + 1013904223) >>> 0) / 2147483648) - 1;
  for (let k = 0; k < 2; k++) { const d = echo.getChannelData(k); let y = 0; for (let i = 0; i < n; i++) { y += 0.32 * (hasard() - y); d[i] = y * Math.exp(-3.4 * i / c.sampleRate) * Math.min(1, i / 400); } }
  salle.buffer = echo; { const d = bruit.getChannelData(0); for (let i = 0; i < d.length; i++) d[i] = hasard(); }

  const voie = (niveau, echoe = 1) => { const v = c.createGain(); v.gain.value = niveau; v.connect(maitre); const e = c.createGain(); e.gain.value = echoe; v.connect(e).connect(envoi); return v; };
  /** Une note simple : attaque brève, puis extinction en `duree` secondes. */
  function note(f, { t, niveau, duree, type = 'sine', vers, attaque = 0.006, hote }) {
    const o = c.createOscillator(), v = c.createGain(); o.type = type; o.frequency.setValueAtTime(f, t); if (vers) o.frequency.exponentialRampToValueAtTime(vers, t + duree * 0.9);
    v.gain.setValueAtTime(0, t); v.gain.linearRampToValueAtTime(niveau, t + attaque); v.gain.exponentialRampToValueAtTime(1e-4, t + duree); o.connect(v).connect(hote); o.start(t); o.stop(t + duree + 0.05);
  }
  const jeux = {
    cloche(t, f, [d = 1]) { const h = voie(f); [[1, 1, 2.4], [2, 0.36, 1.5], [3.01, 0.15, 0.9], [4.17, 0.05, 0.5]].forEach(([k, a, s]) => note(hauteur(d) * k, { t, niveau: 0.17 * a, duree: s, hote: h })); },
    corde(t, f, [d = 1]) { const p = c.createBiquadFilter(); p.type = 'lowpass'; p.frequency.setValueAtTime(2600, t); p.frequency.exponentialRampToValueAtTime(420, t + 0.9); p.connect(voie(f, 0.7)); note(hauteur(d), { t, niveau: 0.2, duree: 1.3, type: 'triangle', hote: p }); note(hauteur(d) / 2, { t, niveau: 0.1, duree: 1.6, hote: p }); },
    glisse(t, f, [a = 1, b = 3, s = 2]) { const h = voie(f); for (const [k, v] of [[1, 0.075], [2, 0.022], [0.5, 0.04]]) { const o = c.createOscillator(), e = c.createGain(); o.frequency.setValueAtTime(hauteur(a) * k, t); o.frequency.exponentialRampToValueAtTime(hauteur(b) * k, t + s); e.gain.setValueAtTime(0, t); e.gain.linearRampToValueAtTime(v, t + Math.min(0.35, s / 3)); e.gain.setValueAtTime(v, t + s * 0.8); e.gain.linearRampToValueAtTime(0, t + s + 0.35); o.connect(e).connect(h); o.start(t); o.stop(t + s + 0.4); } },
    souffle(t, f, [s = 1.2]) { const b = c.createBufferSource(), p = c.createBiquadFilter(), v = c.createGain(); b.buffer = bruit; b.loop = true; p.type = 'bandpass'; p.Q.value = 1.4; p.frequency.setValueAtTime(280, t); p.frequency.exponentialRampToValueAtTime(1500, t + s * 0.55); p.frequency.exponentialRampToValueAtTime(320, t + s); v.gain.setValueAtTime(0, t); v.gain.linearRampToValueAtTime(0.09, t + s * 0.5); v.gain.linearRampToValueAtTime(0, t + s); b.connect(p).connect(v).connect(voie(f)); b.start(t); b.stop(t + s + 0.05); },
    goutte(t, f, [d = 8]) { note(hauteur(d), { t, niveau: 0.11, duree: 0.22, vers: hauteur(d) * 1.5, hote: voie(f, 0.6) }); },
    grave(t, f) { const h = voie(f, 0.5); note(196, { t, niveau: 0.16, duree: 0.5, vers: 146.8, type: 'triangle', hote: h }); note(98, { t, niveau: 0.2, duree: 0.6, vers: 73.4, hote: h }); },
    accord(t, f, [d = 4]) { [0, 2, 3, 5].forEach((k, i) => jeux.cloche(t + 0.085 * i, f * 0.8, [d + k])); },
  };
  /** Joue le son `nom` ; rend faux si aucun instrument ne porte ce nom. */
  function joue(nom, force = 1, t = c.currentTime) { const [n, ...l] = nom.trim().split(/\s+/); if (!Object.hasOwn(jeux, n)) return false; jeux[n](t, force, l.map(Number)); return true; }

  /* La nappe : quatre voix tenues, un filtre qui respire. */
  const fond = c.createGain(), doux = c.createBiquadFilter(), vague = c.createOscillator(), ampleur = c.createGain(); fond.gain.value = 0; doux.type = 'lowpass'; doux.frequency.value = 760; vague.frequency.value = 0.07; ampleur.gain.value = 260; vague.connect(ampleur).connect(doux.frequency); vague.start();
  doux.connect(fond).connect(maitre); fond.connect(envoi);
  const voix = ACCORDS[0].map((f, i) => { const v = c.createGain(); v.gain.value = [0.075, 0.06, 0.05, 0.032][i]; v.connect(doux); return [-4, 4].map(e => { const o = c.createOscillator(); o.type = 'triangle'; o.frequency.value = f; o.detune.value = e; o.connect(v); o.start(); return o; }); });
  const nappe = {
    accord(rang, genre = '', t = c.currentTime) { (PAR_GENRE[genre] ?? ACCORDS[((rang % 4) + 4) % 4]).forEach((f, i) => voix[i].forEach(o => o.frequency.setTargetAtTime(f, t, 0.28 + 0.09 * i))); },
    niveau(v, t = c.currentTime, s = 0.7) { fond.gain.cancelScheduledValues(t); fond.gain.setTargetAtTime(v, t, s); },
  };
  return { joue, nappe, sortie, maitre };
}

/** Le son d'une page. Le contexte ne s'ouvre qu'au premier geste de l'élève, comme le veut le navigateur. */
export function ouvreSon(fichiers = {}) {
  const Contexte = globalThis.AudioContext ?? globalThis.webkitAudioContext; let c = null, A = null, mesure = null, tenu = null, muet = false, calme = 1, joue = false;
  const lus = {}, regle = () => A?.nappe.niveau(muet || !joue ? 0 : 0.45 * calme, c.currentTime, joue ? 0.7 : 0.35);
  const S = {
    eveille() { if (!Contexte) return; if (!c) { try { c = new Contexte(); } catch { return; } A = atelier(c); mesure = c.createAnalyser(); mesure.fftSize = 1024; A.sortie.connect(mesure); for (const [n, u] of Object.entries(fichiers)) fetch(u).then(r => r.arrayBuffer()).then(b => c.decodeAudioData(b)).then(b => { lus[n] = b; }).catch(() => {}); } if (c.state !== 'running') c.resume?.().catch(() => {}); },
    get contexte() { return c; },
    get sortieVoix() { return A?.sortie; },
    get muet() { return muet; }, set muet(v) { muet = v; if (A) A.maitre.gain.setTargetAtTime(v ? 0 : 1, c.currentTime, 0.08); regle(); },
    joue(nom, force = 1) { if (!A || muet) return; if (lus[nom]) { const b = c.createBufferSource(), v = c.createGain(); v.gain.value = force; b.buffer = lus[nom]; b.connect(v).connect(A.maitre); b.start(); return; } A.joue(nom, force * calme); },
    /** La nappe suit le film : elle se tait avec lui, et s'efface derrière la voix. */
    film(oui) { joue = oui; regle(); }, efface(oui) { calme = oui ? 0.42 : 1; regle(); }, phrase(rang, genre) { A?.nappe.accord(rang, genre); },
    /** Un point que l'on tire chante : `x` de 0 (bas) à 1 (haut). Sans argument, il se tait. */
    tire(x) {
      if (!A || muet) return; const t = c.currentTime;
      if (x === undefined) { if (tenu) { tenu.v.gain.setTargetAtTime(0, t, 0.09); tenu.o.stop(t + 0.7); tenu = null; } return; }
      if (!tenu) { const o = c.createOscillator(), v = c.createGain(); v.gain.value = 0; o.connect(v).connect(A.maitre); o.start(); tenu = { o, v }; tenu.o.frequency.value = 196 * 2 ** (1.6 * x); }
      tenu.o.frequency.setTargetAtTime(196 * 2 ** (1.6 * x), t, 0.04); tenu.v.gain.setTargetAtTime(0.07, t, 0.05);
    },
    /** L'onde entendue à cet instant, de -1 à 1 ; rien si le son dort. */
    onde(l) { if (!mesure || muet || c.state !== 'running') return false; mesure.getFloatTimeDomainData(l); return true; },
    dors() { c?.suspend?.().catch(() => {}); },
    ferme() { c?.close?.().catch(() => {}); c = A = mesure = tenu = null; },
  };
  return S;
}

/* ---------- la voix ---------- */
const SIGNES = [[/\\operatorname\{Re\}\s*\(([^()]*)\)/g, ' partie réelle de $1 '], [/\\operatorname\{Im\}\s*\(([^()]*)\)/g, ' partie imaginaire de $1 '], [/\{,\}/g, ' virgule '], [/\\(?:math(?:bb|rm)|text)\s*\{?([^{}\\]+)\}?/g, ' $1 '], [/\\(?:iff|(?:Long)?[lL]eftrightarrow)(?![a-z])/g, ' équivaut à '], [/\\(?:implies|(?:Long)?[rR]ightarrow)(?![a-z])/g, ' donc '], [/\\approx(?![a-z])/g, ' environ '], [/\^\s*\{?\\circ\}?/g, ' degrés '], [/\\div(?![a-z])/g, ' divisé par '], [/\\cdot(?![a-z])/g, ' fois '], [/\\in(?![a-z])/g, ' appartient à '], [/\\(?:left|right|displaystyle|[,;:! ])/g, ' '],
  [/\\times/g, ' fois '], [/\\geq?(?:slant)?(?![a-z])/g, ' supérieur ou égal à '], [/\\leq?(?:slant)?(?![a-z])/g, ' inférieur ou égal à '], [/\\neq?(?![a-z])/g, ' différent de '], [/=/g, ' égale '], [/>/g, ' supérieur à '], [/</g, ' inférieur à '], [/\+/g, ' plus '], [/[-−]/g, ' moins ']];
/** Ce qui se dit avant de lire les puissances : indices, vecteurs, bornes, fonctions. Un sommet « z_A » se dit « z A ». */
const ENTRE = String.raw`(?:\{([^{}]*)\}|(\w))`; // une borne, avec ou sans accolades
const TOURNURES = [[new RegExp(String.raw`\\[bB]igg?l?\[((?:(?!\\[bB]ig)[\s\S])*)\\[bB]igg?r?\]_${ENTRE}\^${ENTRE}`, 'g'), (_, f, a, b, c, d) => ` ${f}, pris entre ${a ?? b} et ${c ?? d}, `],
  [/\\(?:[bB]igg?[lr]?|mathcal)(?![a-z])/g, ' '], [/(\w)\s*\\mapsto(?![a-z])/g, ' qui à $1 associe '], [/\\int(?![a-z_^])/g, ' intégrale '],
  [/\\text\s*\{\s*cm\s*\}\s*\^\s*\{?([23])\}?/g, (_, n) => ` centimètres ${n === '2' ? 'carrés' : 'cubes'} `], [/\\text\s*\{\s*u\.\s*a\.\s*\}/g, ' unités d’aire '],
  [/^\s*\[([^;\[\]]+);([^;\[\]]+)\]\s*$/, ' l’intervalle $1 , $2 '], [/^(?!.*z).*\|.*$/s, f => f.replace(/\|([^|]+)\|/g, ' la valeur absolue de $1 ')],
  [/\\(?:displaystyle|limits|left|right|quad|qquad)(?![a-z])/g, ' '], [/\\(?:begin|end)\{cases\}|\\\\|&/g, ' , '], [/\\text\s*\{([^{}]*)\}/g, ' $1 '],
  [/\\(?:overrightarrow|vec)\s*(?:\{([^{}]*)\}|(\w))/g, (_, a, b) => ` vecteur ${[...(a ?? b)].join(' ')} `], [/\\(?:bar|overline)\s*(?:\{([^{}]*)\}|(\w)(_\w)?)/g, (_, a, b, c = '') => ` ${a ?? b + c} barre `],
  [/\\int_(?:\{([^{}]*)\}|(\w))\^(?:\{([^{}]*)\}|(\w))/g, (_, a, b, c, d) => ` intégrale de ${a ?? b} à ${c ?? d} de `], [/\\sum_(?:\{([^{}]*)\}|(\w))\^(?:\{([^{}]*)\}|(\w))/g, (_, a, b, c, d) => ` somme de ${a ?? b} à ${c ?? d} de `], [/\\sum_(?:\{([^{}]*)\}|(\w))/g, (_, a, b) => ` somme sur ${a ?? b} de `],
  [/([AC])_(\w)\^(\w)/g, ' $1 $2 $3 '], [/_\s*(?:\{([^{}]*)\}|(\w))/g, (_, a, b) => ` ${a ?? b} `],
  [/\\equiv(?![a-z])/g, ' congru à '], [/\[\s*2\s*(?:\\pi|π)\s*\]/g, ' modulo 2 π '], [/\\cap(?![a-z])/g, ' inter '], [/\\cup(?![a-z])/g, ' union '], [/\\cdots(?![a-z])/g, ' et ainsi de suite '], [/\\l?dots(?![a-z])/g, ' pointillés '], [/\\[lr]vert(?![a-z])/g, '|'],
  [/\\arg(?![a-z])/g, ' argument de '], [/(?<=\))\s*\(([xt])\)/g, ' en $1 '], [/(?<![\p{L}\\])([a-zA-Z]'?)\s*(?=\([xt]\))/gu, '$1 de '], [/\\Delta(?![a-z])/g, ' delta '], [/(?<![\p{L}\\])([fghEP](?: [A-Z] )?|π)\s*(?=\()/gu, '$1 de ']];
/** Le PGCD, le PPCM et « divise », que les manuels notent ∧, ∨ et / : `a\wedge b=1` se dit « le PGCD de a et b égale 1 ». */
function arithmetique(s) {
  s = s.replace(/\\mathrel\s*\{\s*\/\s*\}/g, ' divise '); // \mid reste une barre : P(A\mid B) n'est pas une divisibilité
  if (!/\\(?:wedge|vee)(?![a-z])/.test(s)) return s;
  const terme = String.raw`(?:\((?:(?!\\wedge|\\vee)[^()])*\)|[-−]?\d+|\\(?!wedge|vee)[a-zA-Z]+|[a-zA-Z])`;
  for (const [signe, mot] of [['wedge', 'PGCD'], ['vee', 'PPCM']]) for (let k = 0; k < 3; k++) s = s.replace(new RegExp(`${terme}(?:\\s*\\\\${signe}(?![a-z])\\s*${terme})+`, 'g'), m => {
    const t = m.split(new RegExp(`\\\\${signe}(?![a-z])`)).map(x => x.trim().replace(/^\((.*)\)$/, '$1').trim()), long = t.some(x => /[+\s]|.[-−]/.test(x)), dernier = t.pop();
    return ` le ${mot} de ${t.join(', ')}${long ? ', et de' : ' et'} ${dernier} `.replace(/de le /g, 'du ');
  });
  return s.replace(/\|([^|]+)\|/g, ' la valeur absolue de $1 ');
}
/** Une formule dite en mots : `(2i)^2=-4` devient « 2 i , le tout au carré, égale moins 4 ». */
export function enMots(tex) {
  let s = tex.replace(/^\^(\d)/, ' ^$1').replace(/\\pi(?![a-zA-Z])/g, 'π');
  // Les accolades d'une fraction ou d'une racine sont facultatives : \frac x4, \dfrac12, \sqrt x.
  s = s.replace(/\\(sqrt|[dt]?frac)(?:\s+([a-zA-Z])|\s*(\d))/g, (_, c, a, b) => `\\${c}{${a ?? b}}`).replace(/(\\[dt]?frac\{[^{}]*\})\s*([a-zA-Z\d])/g, '$1{$2}');
  s = arithmetique(s);
  for (const [r, m] of TOURNURES) s = s.replace(r, m);
  s = s.replace(/π/g, ' π ');
  for (let k = 0; k < 6 && /\\(?:sqrt|[dt]?frac)/.test(s); k++) s = s.replace(/\\sqrt\s*\{([^{}]*)\}/g, ' racine carrée de $1 ').replace(/\\[dt]?frac\s*\{([^{}]*)\}\s*\{([^{}]*)\}/g, ' $1 sur $2 ');
  const puissance = (_, avant, n) => `${avant === ')' ? ', le tout ' : `${avant} `}${n === '2' ? 'au carré' : n === '3' ? 'au cube' : `puissance ${n}`} `;
  s = s.replace(/(.)\^\s*\{([^{}]*)\}/g, puissance).replace(/(.)\^\s*(\w)/g, puissance);
  for (const [r, m] of SIGNES) s = s.replace(r, m);
  s = s.replace(/\)\s*\(/g, ' fois ').replace(/(?<= de)\s*\(/g, ' ').replace(/([\p{L}\d])\s*\(/gu, '$1 facteur de ').replace(/[(){}]/g, ' ').replace(/\\/g, ' ');
  // Deux lettres qui se suivent sont un produit : elles se disent l'une après l'autre.
  return s.replace(/(\d)(?=[a-z])/g, '$1 ').replace(/(?<![\p{L}])([a-z])([a-z])(?![\p{L}])/gu, (m, a, b) => (/^(?:de|le|la|en|un|au|du|et|ou|mu)$/.test(m) ? m : `${a} ${b}`)).replace(/π/g, 'pi').replace(/\s+/g, ' ').replace(/ ,/g, ',').trim();
}
/** Toute une phrase dite en mots, sans ses commandes. */
export const aDire = (phrase, _decoupe, prof) => dis(phrase, t => prof?.analyse(t).lecture || enMots(t));

/** La voix française de l'appareil. Sans elle, le film se lit comme avant. */
export function ouvreVoix({ surChange } = {}) {
  const P = globalThis.speechSynthesis; let elue = null, parle = false, garde = 0, numero = 0; const attente = [];
  const note = v => (/premium|enhanced|améliorée|natural|neural/i.test(v.name) ? 6 : 0) + (/google|siri|audrey|aurélie|thomas|marie|amélie|denise|julie/i.test(v.name) ? 3 : 0) + (v.lang.replace('_', '-') === 'fr-FR' ? 2 : 0) + (v.localService ? 1 : 0) - (/eddy|flo\b|grand|reed|rocko|sandy|shelley|jacques/i.test(v.name) ? 5 : 0);
  const cherche = () => { const l = (P?.getVoices() ?? []).filter(v => /^fr/i.test(v.lang)); elue = l.sort((a, b) => note(b) - note(a))[0] ?? null; };
  if (P) { cherche(); P.addEventListener?.('voiceschanged', () => { cherche(); surChange?.(); }); }
  const fini = n => { if (n !== numero || !parle) return; parle = false; clearTimeout(garde); T.surParole?.(false); for (const f of attente.splice(0)) f(); };
  const T = {
    get existe() { return !!elue; }, get parle() { return parle; }, surParole: null,
    dit(s) {
      T.tais(); if (!elue || !s) return; const n = ++numero, u = new SpeechSynthesisUtterance(s); u.voice = elue; u.lang = elue.lang; u.rate = 0.98; parle = true; T.surParole?.(true);
      // Une voix qui ne répond pas ne bloque jamais le film.
      const veille = ms => { clearTimeout(garde); garde = setTimeout(() => fini(n), ms); }; veille(1500); u.onstart = () => veille(2500 + 110 * s.length); u.onend = u.onerror = () => fini(n); P.speak(u);
    },
    tais() { numero++; if (parle) { parle = false; clearTimeout(garde); T.surParole?.(false); } attente.length = 0; if (P?.speaking || P?.pending) P.cancel(); },
    /** Appelle `f` quand la phrase est dite, tout de suite s'il n'y en a pas. */
    apres(f) { if (parle) attente.push(f); else f(); },
  };
  return T;
}
