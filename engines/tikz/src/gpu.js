/* Une nappe opaque, un appel de dessin. Le SVG reste la référence pour l'arrêt,
   l'impression et les navigateurs sans WebGL 2. Les étiquettes restent en HTML. */
const nappes = new WeakMap();
export function noteNappe(premiere, n, sommets, faces, trait, largeur) {
  nappes.set(premiere, { n, sommets, faces, trait, largeur });
}
export function nappeSeule(l) {
  while (l.length === 1 && l[0].t === 'g' && !Object.keys(l[0].a).length) l = l[0].e;
  const q = nappes.get(l[0]);
  return q && q.n === l.length ? q : null;
}

const sommet = `#version 300 es
layout(location=0) in vec4 ab;
layout(location=1) in vec4 cd;
layout(location=2) in vec3 teinte;
uniform vec4 vue;
out vec2 uv;
flat out vec3 fond;
void main() {
  vec2 p = gl_VertexID == 0 ? ab.xy : gl_VertexID == 1 ? ab.zw : gl_VertexID == 2 ? cd.zw : cd.xy;
  uv = vec2(gl_VertexID & 1, gl_VertexID >> 1);
  fond = teinte;
  gl_Position = vec4((p - vue.xy) * vue.zw + vec2(-1.,1.), 0., 1.);
}`;
const fragment = `#version 300 es
precision highp float;
in vec2 uv;
flat in vec3 fond;
uniform vec3 trait;
uniform float rayon;
out vec4 couleur;
void main() {
  vec2 pente = sqrt(dFdx(uv)*dFdx(uv) + dFdy(uv)*dFdy(uv));
  vec2 distanceBord = min(uv, 1.-uv) / max(pente, vec2(1.e-6));
  float encre = clamp(rayon + .5 - min(distanceBord.x, distanceBord.y), 0., 1.);
  couleur = vec4(mix(fond, trait, encre), 1.);
}`;
const rgb = c => c.slice(4, -1).split(',').map(x => +x / 255);

export function accelere(boite, force, retour) {
  const toile = document.createElement('canvas');
  toile.className = 'mt-gpu'; toile.setAttribute('aria-hidden', 'true');
  const gl = toile.getContext('webgl2', { antialias: true, alpha: true, depth: false, failIfMajorPerformanceCaveat: !force });
  if (!gl) return null;
  const prog = gl.createProgram();
  for (const [type, source] of [[gl.VERTEX_SHADER, sommet], [gl.FRAGMENT_SHADER, fragment]]) {
    const shader = gl.createShader(type);
    gl.shaderSource(shader, source); gl.compileShader(shader); gl.attachShader(prog, shader); gl.deleteShader(shader);
  }
  gl.linkProgram(prog);
  if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) { gl.deleteProgram(prog); return null; }
  gl.useProgram(prog);
  const vue = gl.getUniformLocation(prog, 'vue'), trait = gl.getUniformLocation(prog, 'trait'), rayon = gl.getUniformLocation(prog, 'rayon');
  const tampon = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, tampon);
  for (let i = 0; i < 3; i++) {
    gl.enableVertexAttribArray(i);
    gl.vertexAttribPointer(i, i === 2 ? 3 : 4, gl.FLOAT, false, 44, 16 * i);
    gl.vertexAttribDivisor(i, 1);
  }
  let donnees = new Float32Array(0);
  const couleurs = new Map();
  toile.addEventListener('webglcontextlost', retour, { once: true });
  boite.insertBefore(toile, boite.querySelector('svg'));
  return {
    toile,
    dessine(q, r) {
      if (gl.isContextLost()) return false;
      const d = densite(r.w, r.h), W = Math.round(d * r.w), H = Math.round(d * r.h);
      if (toile.width !== W || toile.height !== H) { toile.width = W; toile.height = H; gl.viewport(0, 0, W, H); }
      if (donnees.length !== 11 * q.n) donnees = new Float32Array(11 * q.n);
      if (couleurs.size > 1024) couleurs.clear();
      let j = 0;
      for (const { f, couleur } of q.faces) {
        for (const i of f.i) { const p = q.sommets[i]; donnees[j++] = p[0]; donnees[j++] = p[1]; }
        let c = couleurs.get(couleur);
        if (!c) { c = rgb(couleur); couleurs.set(couleur, c); }
        donnees.set(c, j); j += 3;
      }
      gl.bufferData(gl.ARRAY_BUFFER, donnees, gl.DYNAMIC_DRAW);
      gl.uniform4f(vue, r.x0, r.y0, 2 / r.w, -2 / r.h);
      gl.uniform3fv(trait, rgb(q.trait));
      gl.uniform1f(rayon, q.largeur * d / 2);
      gl.clear(gl.COLOR_BUFFER_BIT);
      gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, q.n);
      return true;
    },
    detruit() {
      toile.removeEventListener('webglcontextlost', retour);
      gl.deleteBuffer(tampon); gl.deleteProgram(prog); toile.remove();
      gl.getExtension('WEBGL_lose_context')?.loseContext();
    },
  };
}

/** Limite le nombre de pixels alloués pour les toiles très grandes. */
export const densite = (w, h) => Math.min(globalThis.devicePixelRatio || 1, 4, Math.sqrt(12000000 / (w * h)), 8192 / Math.max(w, h));
