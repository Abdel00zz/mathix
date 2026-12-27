/* Centre dans le repère du dessin, zoom relatif à la vue de départ. */
import { compile, DEG, ErreurTikz } from './expression.js';

export function verifieCamera({ x, y, zoom }) {
  if (!Number.isFinite(x) || !Number.isFinite(y)) throw new ErreurTikz('Centre de caméra incorrect.');
  if (!Number.isFinite(zoom) || zoom < 0.05 || zoom > 64) throw new ErreurTikz('Zoom de caméra attendu entre 0,05 et 64.');
  return { x, y, zoom };
}

export function objectif(c) {
  const x = compile(c.x), y = compile(c.y), zoom = compile(c.zoom);
  return env => verifieCamera({ x: x(env), y: y(env), zoom: zoom(env) });
}

/** Le grossissement évolue en proportion et les rotations prennent le chemin court. */
export function trajetCamera(depart, cible) {
  const fin = verifieCamera({ ...depart, ...cible });
  const { azimut, elevation } = cible;
  if (azimut !== undefined && ![azimut, depart.azimut].every(Number.isFinite)) throw new ErreurTikz('Azimut incorrect ou rotation absente.');
  if (elevation !== undefined && (![elevation, depart.elevation].every(Number.isFinite) || Math.abs(elevation) > 90)) throw new ErreurTikz('Élévation incorrecte ou rotation verticale absente.');
  const angle = azimut - depart.azimut;
  const court = angle - 360 * Math.round(angle / 360);
  return u => {
    const entre = (a, b) => a + (b - a) * u;
    const p = u === 1 ? { ...fin } : { x: entre(depart.x, fin.x), y: entre(depart.y, fin.y), zoom: depart.zoom * (fin.zoom / depart.zoom) ** u };
    if (azimut !== undefined) p.azimut = u === 1 ? azimut : depart.azimut + court * u;
    if (elevation !== undefined) p.elevation = entre(depart.elevation, elevation);
    return p;
  };
}

/* Dérouler avant d'interpoler. À un demi-tour exact, respecter le signe
   demandé pour pouvoir enchaîner par exemple 0°, 180°, 360°. */
function poseCamera(plan, avant) {
  if (!plan || typeof plan !== 'object' || Array.isArray(plan)) throw new ErreurTikz('Pose de caméra incorrecte.');
  const q = { ...avant, ...plan }, p = verifieCamera(q);
  if (q.azimut !== undefined || avant?.azimut !== undefined) {
    if (!Number.isFinite(q.azimut) || (avant && avant.azimut === undefined)) throw new ErreurTikz('Azimut incorrect ou rotation absente.');
    const angle = q.azimut - (avant?.azimut ?? q.azimut);
    if (!Number.isFinite(angle)) throw new ErreurTikz('Azimut incorrect.');
    const tours = Math.sign(angle) * Math.ceil((Math.abs(angle) - 180) / 360);
    p.azimut = q.azimut - 360 * tours;
  }
  if (q.elevation !== undefined || avant?.elevation !== undefined) {
    if (!Number.isFinite(q.elevation) || Math.abs(q.elevation) > 90 || (avant && avant.elevation === undefined)) throw new ErreurTikz('Élévation incorrecte ou rotation verticale absente.');
    p.elevation = q.elevation;
  }
  return p;
}

// Le même déplacement du centre parcourt plus de pixels quand on zoome.
function distanceCamera(a, b) {
  const k = Math.sqrt(a.zoom * b.zoom);
  return Math.hypot(k * (b.x - a.x), k * (b.y - a.y), Math.log(b.zoom / a.zoom),
    ((b.azimut ?? 0) - (a.azimut ?? 0)) * DEG, ((b.elevation ?? 0) - (a.elevation ?? 0)) * DEG);
}

/* Hermite cubique monotone (PCHIP). Les deux arcs partagent la même
   vitesse à leur jonction. Seul un axe qui change de sens doit ralentir
   jusqu'à zéro. Les tangentes sont préparées une fois pour tout le film. */
function courbe(valeurs, temps) {
  const pentes = valeurs.slice(1).map((v, i) => (v - valeurs[i]) / (temps[i+1] - temps[i]));
  const tangentes = valeurs.map((_, i) => {
    if (i === 0) return pentes[0];
    if (i === pentes.length) return pentes[i-1];
    const a = pentes[i-1], b = pentes[i];
    if (a*b <= 0) return 0;
    const h = temps[i] - temps[i-1], k = temps[i+1] - temps[i];
    return 3*(h+k) / ((h+2*k)/a + (2*h+k)/b);
  });
  return (i, t) => {
    const a = valeurs[i], b = valeurs[i+1];
    if (a === b) return a;
    const sec = temps[i+1] - temps[i];
    const v = a + (b-a)*t*t*(3-2*t) + sec*t*(1-t)*((1-t)*tangentes[i] - t*tangentes[i+1]);
    return Math.max(Math.min(a,b), Math.min(Math.max(a,b), v));
  };
}

/** Prépare un travelling ou une orbite. Les poses partielles héritent de la
    précédente. Appeler avec le temps linéaire normalisé (0 à 1), les rampes
    de départ et d'arrivée sont incluses. L'azimut reste déroulé à l'arrivée. */
export function parcoursCamera(depart, plans, duree = 800) {
  if (!Number.isFinite(duree) || duree < 0) throw new ErreurTikz('Durée de caméra incorrecte.');
  if (!Array.isArray(plans) || !plans.length) throw new ErreurTikz('Une ou plusieurs poses de caméra sont attendues.');
  const poses = [poseCamera(depart)], temps = [0];
  for (const plan of plans) {
    const a = poses.at(-1), b = poseCamera(plan, a);
    const t = temps.at(-1) + distanceCamera(a, b);
    if (!Number.isFinite(t)) throw new ErreurTikz('Trajet de caméra trop long.');
    if (t === temps.at(-1)) continue;
    poses.push(b); temps.push(t);
  }
  const n = poses.length - 1;
  const axes = Object.keys(poses[0]);
  const courbes = axes.map(cle => courbe(poses.map(p => cle === 'zoom' ? Math.log(p.zoom) : p[cle]), temps));
  // Vitesse constante au milieu. Chaque rampe intègre le polynôme 3t²−2t³.
  const rampe = Math.min(0.35, 450 / Math.max(1, duree));
  const lance = t => rampe * t*t*t * (1 - 0.5*t);
  const avance = u => u < rampe ? lance(u/rampe) : u - rampe/2;
  return u => {
    if (!Number.isFinite(u)) throw new ErreurTikz('Temps de caméra incorrect.');
    if (!n || u <= 0) return { ...poses[0] };
    if (u >= 1) return { ...poses[n] };
    const d = temps[n] * (u <= 0.5 ? avance(u)/(1-rampe) : 1 - avance(1-u)/(1-rampe));
    let i = 0, j = n;
    while (j-i > 1) {
      const m = Math.floor((i+j)/2);
      if (temps[m] <= d) i = m; else j = m;
    }
    const t = (d-temps[i]) / (temps[j]-temps[i]), p = {};
    for (let k = 0; k < axes.length; k++) p[axes[k]] = courbes[k](i,t);
    p.zoom = poses[i].zoom === poses[j].zoom ? poses[i].zoom : Math.exp(p.zoom);
    return p;
  };
}
