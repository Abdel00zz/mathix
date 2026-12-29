/* Maillage opaque WebGL 2 pendant le mouvement. À l'arrêt, à l'impression
   ou à la perte du contexte, on restitue la scène vectorielle courante. */
import { sommet, fragment } from './nuanceurs.js';

// La scène SVG garde ses groupes et son ordre. Seuls les groupes neutres
// peuvent être traversés pour isoler la toute première nappe.
const nappes = new WeakMap();
export function noteNappe(noeud, q) { nappes.set(noeud, q); }
const neutre = n => n?.t === 'g' && Object.keys(n.a).length === 0;

export function nappeSeule(l) {
  while (l.length === 1 && neutre(l[0])) {
    const q = nappes.get(l[0]);
    if (q) return q;
    l = l[0].e;
  }
  return nappes.get(l) || null;
}

export function nappeFond(l) {
  const premier = l[0];
  if (!neutre(premier)) return null;
  const q = nappes.get(premier);
  if (q) return { nappe: q, dessus: l.slice(1) };
  const fond = nappeFond(premier.e);
  if (fond) for (let i = 1; i < l.length; i++) fond.dessus.push(l[i]);
  return fond;
}

const rgb = c => c.slice(4, -1).split(',').map(x => +x / 255);

// Une couleur par coin de facette, déjà éclairée par surfaces.js : le GPU fait le fondu entre les coins.
function coloris(gl) {
  let tampon = null, precedente;
  return {
    pose(q) {
      if (!q.teintes) { for (let j = 4; j < 8; j++) { if (tampon) gl.disableVertexAttribArray(j); gl.vertexAttrib4f(j, 0, 0, 0, 0); } precedente = null; return; }
      tampon ??= gl.createBuffer();
      gl.bindBuffer(gl.ARRAY_BUFFER, tampon);
      if (q !== precedente) {
        const t = new Float32Array(16 * q.n);
        let o = 0;
        for (const { f: { i } } of q.ordre) {
          const signe = q.cote[i[0]] + q.cote[i[1]] + q.cote[i[2]] + q.cote[i[3]] < 0 ? -1 : 1;
          for (const j of i) { const c = q.couleur(q.tons[j], signe * q.jour[j]); t[o++] = c[0] / 255; t[o++] = c[1] / 255; t[o++] = c[2] / 255; t[o++] = 1; }
        }
        gl.bufferData(gl.ARRAY_BUFFER, t, gl.DYNAMIC_DRAW);
        precedente = q;
      }
      for (let j = 4; j < 8; j++) {
        gl.enableVertexAttribArray(j);
        gl.vertexAttribPointer(j, 4, gl.FLOAT, false, 64, 16 * (j - 4));
        gl.vertexAttribDivisor(j, 1);
      }
    },
    detruit() { if (tampon) gl.deleteBuffer(tampon); },
  };
}
const composantes = 4 * 3;

function programme(gl) {
  const p = gl.createProgram();
  if (!p) return null;
  for (const [type, source] of [[gl.VERTEX_SHADER, sommet], [gl.FRAGMENT_SHADER, fragment]]) {
    const shader = gl.createShader(type);
    if (!shader) { gl.deleteProgram(p); return null; }
    gl.shaderSource(shader, source); gl.compileShader(shader);
    gl.attachShader(p, shader); gl.deleteShader(shader);
  }
  gl.linkProgram(p);
  if (!gl.getProgramParameter(p, gl.LINK_STATUS)) { gl.deleteProgram(p); return null; }
  return p;
}

function transfert(gl) {
  // Capacité par puissances de deux. Un angle de révolution animé fait
  // varier le nombre de facettes à presque chaque image.
  let donnees = new Float32Array(0), precedente;
  return q => {
    if (q === precedente) return;
    const taille = composantes * q.n;
    if (donnees.length < taille) {
      donnees = new Float32Array(composantes * 2 ** Math.ceil(Math.log2(q.n)));
      gl.bufferData(gl.ARRAY_BUFFER, donnees.byteLength, gl.DYNAMIC_DRAW);
    }
    let j = 0;
    for (const face of q.ordre) {
      for (const i of face.f.i) {
        const p = q.V[i];
        donnees[j++] = p[0]; donnees[j++] = p[1]; donnees[j++] = p[2];
      }
    }
    gl.bufferSubData(gl.ARRAY_BUFFER, 0, donnees, 0, taille);
    precedente = q;
  };
}

// La fenêtre rectangulaire de Rendu réserve des marges pour les légendes.
// Les pixels hors fenêtre restent transparents, même après un recadrage.
function fenetre(gl, r, W, H) {
  gl.disable(gl.SCISSOR_TEST);
  gl.clear(gl.COLOR_BUFFER_BIT);
  if (!r.decoupe) return;
  const [x,y,w,h] = r.decoupe;
  const X = t => Math.round((t-r.x0)*W/r.w), Y = t => Math.round((t-r.y0)*H/r.h);
  const gauche = X(x-1), bas = Y(y+h+1);
  gl.enable(gl.SCISSOR_TEST);
  gl.scissor(gauche, H-bas, X(x+w+1)-gauche, bas-Y(y-1));
}

export function accelere(boite, force, retour, avantImpression) {
  const toile = document.createElement('canvas');
  toile.className = 'mt-gpu'; toile.setAttribute('aria-hidden','true');
  const gl = toile.getContext('webgl2', { antialias: true, alpha: true, depth: false, failIfMajorPerformanceCaveat: !force });
  if (!gl) return null;
  const prog = programme(gl), tampon = prog && gl.createBuffer();
  if (!tampon) {
    if (prog) gl.deleteProgram(prog);
    gl.getExtension('WEBGL_lose_context')?.loseContext();
    return null;
  }
  gl.useProgram(prog);
  const u = {};
  for (const champ of ['vue','projX','projY','regard','soleil','base','ombrage','trait','rayon']) {
    u[champ] = gl.getUniformLocation(prog, champ);
  }
  gl.bindBuffer(gl.ARRAY_BUFFER, tampon);
  for (let i = 0; i < 4; i++) {
    gl.enableVertexAttribArray(i);
    gl.vertexAttribPointer(i, 3, gl.FLOAT, false, 48, 12*i);
    gl.vertexAttribDivisor(i, 1);
  }
  const charge = transfert(gl), couleurs = coloris(gl);
  toile.addEventListener('webglcontextlost', retour, { once: true });
  globalThis.addEventListener?.('beforeprint', avantImpression);
  boite.insertBefore(toile, boite.querySelector('svg'));
  return {
    toile,
    dessine(q, r) {
      if (gl.isContextLost() || !(r.w > 0 && r.h > 0)) return false;
      const d = densite(r.w,r.h);
      const W = Math.max(1,Math.round(d*r.w)), H = Math.max(1,Math.round(d*r.h));
      if (toile.width !== W || toile.height !== H) {
        toile.width = W; toile.height = H;
        if (gl.drawingBufferWidth !== W || gl.drawingBufferHeight !== H) return false;
        gl.viewport(0,0,W,H);
      }
      gl.bindBuffer(gl.ARRAY_BUFFER, tampon);
      charge(q);
      couleurs.pose(q);
      gl.uniform4f(u.vue, r.x0, r.y0, 2/r.w, -2/r.h);
      gl.uniform4fv(u.projX, q.projX); gl.uniform4fv(u.projY, q.projY);
      gl.uniform3fv(u.regard,q.vue); gl.uniform3fv(u.soleil,q.soleil);
      if (!q.teintes) { gl.uniform3fv(u.base,rgb(q.fond)); gl.uniform3fv(u.trait,rgb(q.trait)); }
      gl.uniform1i(u.ombrage, q.ombrage ? 1 : 0);
      gl.uniform1f(u.rayon, q.largeur*d/2);
      fenetre(gl,r,W,H);
      gl.drawArraysInstanced(gl.TRIANGLE_STRIP,0,4,q.n);
      return true;
    },
    detruit() {
      globalThis.removeEventListener?.('beforeprint', avantImpression);
      toile.removeEventListener('webglcontextlost',retour);
      couleurs.detruit(); gl.deleteBuffer(tampon); gl.deleteProgram(prog); toile.remove();
      gl.getExtension('WEBGL_lose_context')?.loseContext();
    },
  };
}

/** Limite le nombre de pixels alloués pour les toiles très grandes. */
export const densite = (w, h) => Math.min(globalThis.devicePixelRatio || 1, 4, Math.sqrt(12000000 / (w * h)), 8192 / Math.max(w, h));
