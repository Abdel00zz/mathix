/* Matériel d'expérience et univers finis. Les schémas produisent du TikZ
   ordinaire, réutilisé par l'export et par le contrôle de lisibilité. */
import { ErreurTikz } from './expression.js';
import { N, entier } from './outils-schemas.js';
import { tiragesRust, coeurPret } from './coeur.js';

const modes = ['remise', 'successif', 'simultane'];
const trop = () => new ErreurTikz('Plus de 64 issues à dessiner. Précisez la somme ou le nombre de succès.');
const memo = new Map();

// Même ordre lexicographique qu'en Rust, y compris sans WebAssembly.
function secours([n,k,mode,somme,seuil,compte,premier]) {
  const pile = [], out = [0];
  function ajoute(total, succes) {
    if (pile.length === k) {
      out[0]++;
      if ((!premier || premier===pile[0]) && (!somme || somme === total) && (compte < 0 || succes === compte)) {
        if (out.length >= 1 + k * 64) throw trop();
        out.push(...pile);
      }
      return;
    }
    for (let x = mode === 2 && pile.length ? pile.at(-1)+1 : 1; x <= n; x++) {
      if (mode === 1 && pile.includes(x)) continue;
      pile.push(x); ajoute(total+x, succes+Number(x<=seuil)); pile.pop();
    }
  }
  ajoute(0,0);
  return out;
}

/** Les numéros de 1 à seuil comptent pour un succès. */
export function denombre(n, k, { mode = 'remise', somme = 0, seuil = 1, compte = -1, premier = 0 } = {}) {
  const m = modes.indexOf(mode), q = [n,k,m,somme,seuil,compte,premier];
  if (!q.every(Number.isInteger) || n<1 || n>32 || k<1 || k>8 || n**k>1000000 ||
      m<0 || premier<0 || premier>n || (premier && m===2) || (m && k>n) || somme<0 || somme>n*k || seuil<0 || seuil>n || compte < -1 || compte>k)
    throw new ErreurTikz('Paramètres du tirage incorrects ou univers trop grand.');
  // L'avancement de la scène ne change pas la liste des issues.
  const id = Number(coeurPret()) + ':' + q.join(',');
  if (memo.has(id)) return memo.get(id);
  const r = tiragesRust(q) || secours(q);
  const issues = [];
  for (let i = 1; i < r.length; i += k) issues.push(Object.freeze(Array.from(r.slice(i,i+k))));
  const resultat = Object.freeze({ cardinal: r[0], issues: Object.freeze(issues) });
  if (memo.size >= 32) memo.delete(memo.keys().next().value);
  memo.set(id,resultat);
  return resultat;
}

const point = (x,y) => `(${N(x)},${N(y)})`;
const disque = (x,y,r) => `${point(x,y)} circle (${N(r)})`;
const boite = (x,y,w,h) => `${point(x-w/2,y-h/2)} rectangle ${point(x+w/2,y+h/2)}`;
const couleur = (s,def) => s.txt('couleur',def);
function taille(s,def) {
  const t = s.opt('taille',def);
  if (!(t>0 && t<=30)) throw new ErreurTikz('La taille de l’objet doit être positive et au plus égale à 30.');
  return t;
}

const faces = [[], [4], [0,8], [0,4,8], [0,2,6,8], [0,2,4,6,8], [0,2,3,5,6,8]];
function de(x,y,t,n,c,mini=false) {
  const coins = `rounded corners=${N(t*.15)}cm`;
  const points = faces[n].map(i=>disque(x+(i%3-1)*.275*t,y+(1-Math.floor(i/3))*.275*t,.078*t));
  return [
    mini ? '' : `\\fill[${c}!52,${coins}] ${boite(x,y-.065*t,t,t)};`,
    `\\shadedraw[${coins},top color=white,bottom color=${c}!12,draw=${c}!80,line width=.65pt] ${boite(x,y,t,t)};`,
    `\\fill[${c}] ${points.join(' ')};`
  ].join('\n');
}

// Une couleur fixe et opaque : le reflet est clair dans les deux thèmes et s'efface avec sa boule.
const REFLET='{rgb,255:red,244;green,246;blue,250}';
function boule(x,y,t,c,nom='',mini=false) {
  const r=t/2;
  return `\\shadedraw[ball color=${c}!${nom?25:76},outer color=${c}!${nom?45:94},draw=${c},line width=.55pt] ${disque(x,y,r)};
${mini||nom?'':`\\fill[fill=${REFLET}] ${disque(x-.31*r,y+.42*r,.13*r)};`}
${nom?`\\node[black] at ${point(x,y)} {${nom}};`:''}`;
}

function piece(x,y,t,n,mini=false) {
  const c=n===1?'orange':'blue', r=t/2;
  return `\\shadedraw[top color=${c}!8,bottom color=${c}!32,draw=${c},line width=.85pt] ${disque(x,y,r)};
${mini?'':`\\draw[${c}!65,thin] ${disque(x,y,.82*r)};`}
\\node[${c}] at ${point(x,y)} {$${n===1?'P':'F'}$};`;
}

// Les plateaux déjà apparus ne dépendent ni de la caméra ni de l'avancement.
// Une seule disposition par liste d'issues. Elle disparaît avec cette liste.
const dispositions = new WeakMap();
function plateaux(issues, type, k, t, col, debut, seuil, teinte) {
  const cle = JSON.stringify([type,k,t,col,debut,seuil,teinte]);
  const precedent = dispositions.get(issues);
  if (precedent?.cle === cle) return precedent.lignes;
  const lignes = issues.map((issue,j) => {
    const x=(j%col)*(1.18*k+.54)*t, y=-Math.floor(j/col)*1.68*t;
    const suite=issue.map((v,i)=>{
      const u=x+(i-(k-1)/2)*1.18*t;
      if(type==='de') return de(u,y,t,v,i%2?'orange':'blue',true);
      if(type==='piece') return piece(u,y,t,v,true);
      const nom=debut===null?'':`$${N(v+debut-1)}$`;
      return boule(u,y,t,v<=seuil?teinte:'red',nom,true);
    });
    return `\\fill[gray!9,rounded corners=3pt] ${boite(x,y,(1.18*k+.24)*t,1.38*t)};
${suite.join('\n')}`;
  });
  dispositions.set(issues,{cle,lignes});
  return lignes;
}

const enveloppe = (s,code) => s.style ? `\\begin{scope}[${s.style}]\n${code}\n\\end{scope}` : code;
const materiel = ['taille','couleur'];
export const EXPERIENCES = {
  de: { o:materiel, f(s) {
    return enveloppe(s,de(...s.point(s.arg(0)),taille(s,1),entier(s,1,1,6),couleur(s,'blue')));
  } },
  piece: { cases:true, o:['taille','angle'], f(s) {
    const [x,y]=s.point(s.arg(0)), t=taille(s,1.05), n=entier(s,1,1,2);
    const cos=Math.cos(s.opt('angle',0)*Math.PI/180), z=Math.abs(cos);
    const face=cos<0 ? 3-n : n;
    if(z>.9999) return enveloppe(s,piece(x,y,t,face));
    // Projection d'un disque en rotation. La tranche reste visible de profil.
    const r=t/2, h=r*Math.max(.025,z), ep=.11*t*Math.sqrt(1-z*z);
    const c=face===1?'orange':'blue', ellipse=(b,k=1)=>`${point(x,b)} ellipse (${N(r*k)} and ${N(h*k)})`;
    const op=N(Math.min(1,Math.max(0,(z-.52)/.33)));
    return enveloppe(s,`\\fill[${c}!68] ${ellipse(y-ep/2)};
\\fill[${c}!68] ${boite(x,y,t,ep)};
\\shadedraw[top color=${c}!8,bottom color=${c}!32,draw=${c},line width=.85pt] ${ellipse(y+ep/2)};
\\draw[${c}!65,thin] ${ellipse(y+ep/2,.82)};
\\node[${c},opacity=${op}] at ${point(x,y+ep/2)} {$${face===1?'P':'F'}$};`);
  } },
  boule: { cases:true, o:[...materiel,'nom'], f(s) {
    return enveloppe(s,boule(...s.point(s.arg(0)),taille(s,.86),couleur(s,'teal'),s.txt('nom')));
  } },
  urne: { o:materiel, f(s) {
    const [x,y] = s.point(s.arg(0)), t = taille(s,3), c = couleur(s,'blue');
    const p = (a,b) => point(x+t*a,y+t*b);
    return enveloppe(s,`\\fill[${c}!10] ${p(0,-.456)} ellipse (${N(t*.43)} and ${N(t*.042)});
\\shadedraw[top color=${c}!3,bottom color=${c}!13,draw=${c}!67,line width=.85pt]
 ${p(-.42,.38)} .. controls ${p(-.48,.26)} and ${p(-.5,.19)} .. ${p(-.5,.05)}
 -- ${p(-.5,-.21)} .. controls ${p(-.5,-.38)} and ${p(-.42,-.45)} .. ${p(-.3,-.45)}
 -- ${p(.3,-.45)} .. controls ${p(.42,-.45)} and ${p(.5,-.38)} .. ${p(.5,-.21)}
 -- ${p(.5,.05)} .. controls ${p(.5,.19)} and ${p(.48,.26)} .. ${p(.42,.38)} -- cycle;
\\filldraw[fill=${c}!15,draw=${c}!75,rounded corners=2pt] ${p(-.47,.36)} rectangle ${p(.47,.43)};
\\draw[white,thick] ${p(-.455,.13)} -- ${p(-.455,-.16)};`);
  } },
  eleves: { o:[...materiel,'colonnes'], f(s) {
    const [x,y] = s.point(s.arg(0)), t=taille(s,.6), n=entier(s,1,1,48);
    const colonnes = Math.max(1,Math.round(s.opt('colonnes',n)));
    const groupe=[];
    for(let i=0;i<n;i++) {
      const a=x+(i%colonnes)*t, b=y-Math.floor(i/colonnes)*1.06*t;
      const p=(u,v)=>point(a+t*u,b+t*v);
      groupe.push(`${disque(a,b+.2*t,.178*t)} ${p(-.34,-.35)} .. controls ${p(-.34,.076)} and ${p(.34,.076)} .. ${p(.34,-.35)} -- cycle`);
    }
    return enveloppe(s,`\\fill[${couleur(s,'blue')}] ${groupe.join(' ')};`);
  } },
  issues: { cases:true, o:['taille','mode','premier','somme','seuil','compte','colonnes','avance','debut','couleur'], f(s) {
    const type=s.arg(0), n=entier(s,1,1,32), k=entier(s,2,1,8);
    if (!['de','piece','boule'].includes(type) || (type==='de' && n!==6) || (type==='piece' && n!==2))
      throw new ErreurTikz('Issues attendues pour un dé à six faces, une pièce à deux faces ou des boules.');
    const seuil=s.opt('seuil',1);
    const {issues}=denombre(n,k,{mode:s.txt('mode','remise'),premier:s.opt('premier',0),somme:s.opt('somme',0),seuil,compte:s.opt('compte',-1)});
    const t=taille(s,.72), col=Math.max(1,Math.round(s.opt('colonnes',3)));
    const debut=s.O.debut===undefined?null:s.opt('debut',1);
    const a=Math.min(1,s.opt('avance',1))*issues.length;
    if (!(a>0)) return '';
    const lignes=plateaux(issues,type,k,t,col,debut,seuil,couleur(s,'green'));
    const visibles=Math.floor(a);
    let code=lignes.slice(0,visibles).join('\n');
    // Seul le plateau qui apparaît a besoin d'une opacité propre.
    // Le programme compilé reste identique pendant tout son fondu.
    if (a>visibles) {
      const op=(s.style?s.it.applique(s.style,s.e,s.env):s.e).s.op ?? 1;
      s.variables={mtOpaciteIssue:(a-visibles)*op};
      code+=`\n\\begin{scope}[opacity=\\mtOpaciteIssue]\n${lignes[visibles]}\n\\end{scope}`;
      s.effet=enveloppe(s,code.replace('\\mtOpaciteIssue',N(s.variables.mtOpaciteIssue)));
    }
    return enveloppe(s,code);
  } }
};
