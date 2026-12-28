import { dessin } from './dessin.js';

const icone = d => `<svg aria-hidden="true" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="1.8">${d}</svg>`;
export const lecture = icone('<path d="M7 4.8v14.4L19 12Z" fill="currentColor"/>');
export const pause = icone('<path stroke-width="4" d="M8.5 6v12m7-12v12"/>');
const debut = icone('<path d="M4 5v5h5M4 10a8 8 0 1 1 1 7"/>');

export const interfaceMixte = `
<style>
:host{display:block;min-width:0;--bleu:#264ec9;background:white;border-radius:18px;overflow:hidden;
color:#182d4c;font:14px/1.45 system-ui,-apple-system,sans-serif;font-variant-numeric:tabular-nums;color-scheme:light}
*{box-sizing:border-box}
.zone{position:relative;container-type:inline-size;background:radial-gradient(#dce5f3 .75px,transparent 1px) center center / 22px 22px,#fbfdff}
.dessin{display:block;width:100%;height:clamp(262px,48cqw,395px);user-select:none;-webkit-user-select:none}
.point{cursor:grab;touch-action:none;outline:none}
.point:active{cursor:grabbing}
.halo{transition:r .16s,fill-opacity .16s}
.point:hover .halo,.point:focus-visible .halo,.point:active .halo{r:20;fill-opacity:.2}
.point:focus-visible .halo{stroke:currentColor;stroke-width:1.4}
.lettre{font:italic 30px 'KaTeX_Math','Latin Modern Roman',Georgia,serif}
button,select{display:grid;place-items:center;font:inherit;color:inherit;cursor:pointer;border:none;border-radius:9px;
background:transparent;padding:0;height:37px;min-width:37px;-webkit-tap-highlight-color:transparent}
button:hover,select:hover{background:#edf2fc}
button:disabled{opacity:.35;cursor:default}
:focus-visible{outline:2px solid var(--bleu);outline-offset:2px}
.camera{display:flex;align-items:center;position:absolute;top:13px;right:15px;border:1px solid #dfe6f1;border-radius:10px;background:white}
.camera button{min-width:34px;height:32px;font-size:18px}
.camera .zoom{font-size:12px;font-weight:600;min-width:45px}
.position{position:absolute;top:18px;left:22px;color:#314968;font:500 14px/1.5 system-ui;font-variant-numeric:tabular-nums}
.position i{font:italic 18px 'KaTeX_Math',Georgia,serif}
.bande{container-type:inline-size}
.commandes{display:flex;align-items:center;gap:12px;padding:16px 22px;border-top:1px solid #e4eaf2}
.jouer{border-radius:50%;color:white;background:var(--bleu);height:43px;min-width:43px}
.jouer:hover{background:#1e3eac}
.duree{font-size:13px;color:#526482;white-space:nowrap}
.temps{font-size:13px;font-weight:600}
.vitesse{font-weight:600;font-size:13px;background-color:#f1f5fb;padding:0 6px}
.ligne{position:relative;min-width:50px;flex:1;height:32px;display:flex;align-items:center}
.barre{width:100%;height:5px;background:#e1e8f2;border-radius:6px;pointer-events:none}
.avance{height:100%;width:0%;position:relative;background:var(--bleu);border-radius:5px}
.avance:after{position:absolute;content:"";right:-7px;top:-5px;width:11px;height:11px;border-radius:50%;background:var(--bleu);border:2px solid white;box-shadow:0 1px 4px #12296444}
input{position:absolute;inset:0;height:100%;width:100%;margin:0;padding:0;cursor:pointer;opacity:0;touch-action:pan-y}
.ligne:focus-within .barre{outline:2px solid #859eeb;outline-offset:5px}
@container (max-width:530px){
 .commandes{padding:10px 12px;gap:9px;flex-wrap:wrap;row-gap:2px}
 .ligne{order:-1;flex-basis:100%;margin:0 8px;height:30px}
 .vitesse{margin-left:auto}.camera{right:10px;top:10px}.position{left:13px;top:15px;font-size:13px}
 .lettre{font-size:26px}.jouer{height:40px;min-width:40px}
}
@media(prefers-reduced-motion:reduce){.halo{transition:none}}
</style>
<div class="zone">
  ${dessin}
  <div class="position"><i></i> <span></span></div>
  <div class="camera">
    <button class="moins" aria-label="Zoom arrière">−</button>
    <button class="zoom" title="Rétablir le cadrage" aria-label="Rétablir le cadrage">100 %</button>
    <button class="plus" aria-label="Zoom avant">+</button>
  </div>
</div>
<div class="bande"><div class="commandes">
  <button class="jouer" aria-label="Lire">${lecture}</button>
  <button class="retour" aria-label="Réinitialiser" title="Réinitialiser la scène">${debut}</button>
  <div class="ligne">
    <div class="barre"><div class="avance"></div></div>
    <input type="range" value="0" min="0" step="1" aria-label="Temps de la scène">
  </div>
  <div><span class="temps"></span><span class="duree"></span></div>
  <select class="vitesse" aria-label="Vitesse de lecture">
    <option value=".25">0,25×</option><option value=".5">0,5×</option><option value="1" selected>1×</option>
    <option value="1.5">1,5×</option><option value="2">2×</option>
  </select>
</div></div>`;
