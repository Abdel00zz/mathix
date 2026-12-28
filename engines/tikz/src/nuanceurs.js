/* Une instance par quadrilatère. Les matrices de caméra, la vue et la
   lumière sont communes au maillage entier. */
export const sommet = `#version 300 es
layout(location=0) in vec3 a;
layout(location=1) in vec3 b;
layout(location=2) in vec3 c;
layout(location=3) in vec3 d;
uniform vec4 vue;
uniform vec4 projX;
uniform vec4 projY;
uniform vec3 regard;
uniform vec3 soleil;
uniform vec3 base;
uniform bool ombrage;
out vec2 uv;
flat out vec3 fond;
void main() {
  vec4 p = vec4(gl_VertexID == 0 ? a : gl_VertexID == 1 ? b : gl_VertexID == 2 ? d : c, 1.);
  vec2 position = vec2(dot(p, projX), dot(p, projY));
  gl_Position = vec4((position - vue.xy) * vue.zw + vec2(-1.,1.), 0., 1.);
  uv = vec2(gl_VertexID & 1, gl_VertexID >> 1);
  fond = base;
  if (ombrage) {
    vec3 n = cross(c-a, d-b);
    if (dot(n,regard)<0.) n = -n;
    float niveau = dot(n,soleil) / max(length(n),1.e-20);
    fond = niveau > .55 ? mix(base, vec3(1.), (niveau-.55)*.75) : base*(1.-(.55-niveau)*.16);
  }
}`;
export const fragment = `#version 300 es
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
