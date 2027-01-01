import { bouton, calme, cree } from './outils.mjs';

// Deux numéros distincts si la première boule est absente. Pour une poignée,
// l'ordre de lecture des deux numéros ne change pas le résultat de l'essai.
export function tirage(mode, hasard = Math.random) {
  const a = Math.floor(5 * hasard());
  let b = Math.floor((mode === 'avec' ? 5 : 4) * hasard());
  if (mode !== 'avec' && b >= a) b++;
  return mode === 'ensemble' && b < a ? [b,a] : [a,b];
}

export function atelierUrne(page, dis) {
  const d = cree('dialog','experience labo-urne',page);
  d.setAttribute('aria-label','Expérience des deux couleurs');
  const g = cree('div','experience-grille',d);
  const vue = cree('div','experience-image',g);
  const stock = cree('div','boules-stock',vue);
  const carte = (h,n) => cree('span','numero '+(n<3?'rouge':'bleue'),h,String(n+1));
  for(let n=0;n<5;n++) carte(stock,n);
  const sortie = cree('div','boules-sortie',vue);
  const figure = cree('div','frequences',vue,`<svg viewBox="0 0 390 190" role="img" aria-label="Fréquence des tirages de deux couleurs">
    <g fill="none" stroke="#9db2d85c"><path d="M46 12V160H368 M46 12H368 M46 86H368"/></g>
    <g fill="#c9daf7" font-size="13" text-anchor="end"><text x="37" y="17">100 %</text><text x="37" y="91">50 %</text><text x="37" y="164">0 %</text><text x="368" y="182" class="essais"/></g>
    <path class="cible" stroke="#ffd075" stroke-dasharray="5 5" stroke-width="2" />
    <path class="courbe" fill="none" stroke="#7ed6ff" stroke-linejoin="round" stroke-width="2.4"/>
    <circle cx="368" cy="160" r="4" fill="#7ed6ff" opacity="0"/></svg>`);
  const choix=cree('div','experience-choix',g);
  cree('h2','',choix,'Deux couleurs différentes ?');
  cree('p','',choix,'Les cinq boules reviennent dans l’urne au début de chaque partie.');
  const modes=cree('div','regles-urne',choix);
  const resultat=cree('p','experience-mesure',choix);
  resultat.setAttribute('role','status');
  const actions=cree('div','actes',choix);
  const comparer=bouton('menu comparer',choix,'Comparer au calcul',compare);
  const solution=cree('div','solution-urne',choix);
  const commandes=cree('div','actes',choix);
  bouton('mot petit',commandes,'Recommencer',()=>reset(mode));
  bouton('mot petit',commandes,'Retour',()=>d.close());
  let mode='sans', n=0, succes=0, historique=[], raf, actif=false;
  const nf=new Intl.NumberFormat('fr-FR',{maximumFractionDigits:1});
  const boutons=[['sans','Sans remise'],['avec','Avec remise'],['ensemble','Ensemble']].map(([v,t])=>{
    const b=bouton('mot petit',modes,t,()=>reset(v));b.value=v;return b;
  });
  const series=[1,10,1000].map(m=>bouton('mot',actions,m===1?'Tirer':'+ '+nf.format(m),()=>lance(m)));
  const cible=figure.querySelector('.cible');
  function compare() {
    const voit=solution.hidden;
    solution.hidden=!voit;
    comparer.setAttribute('aria-expanded',String(voit));
    comparer.textContent=voit?'Masquer le calcul':'Comparer au calcul';
    const y=160-148*(mode==='avec'?.48:.6);
    cible.setAttribute('d',voit?`M46 ${y}H368`:'');
    dis(solution,mode==='avec'?String.raw`$2\times\frac35\times\frac25=48\%$`:mode==='sans'?String.raw`$\frac35\times\frac24+\frac25\times\frac34=60\%$`:String.raw`$\frac{3\times2}{10}=60\%$`);
  }
  function affiche(a,b) {
    sortie.replaceChildren();
    if(n){carte(sortie,a);carte(sortie,b)}
    else sortie.textContent='?   ?';
    resultat.textContent=n?`${nf.format(succes)} sur ${nf.format(n)} · ${nf.format(100*succes/n)} %`:'À vous de tirer';
    figure.querySelector('.essais').textContent=n?nf.format(n)+(n>1?' parties':' partie'):'';
    const point=figure.querySelector('circle');
    point.setAttribute('opacity',n?1:0);
    if(n)point.setAttribute('cy',160-148*succes/n);
    const chemin=[];
    for(let i=0;i<Math.min(n,640);i++){
      const j=n<641?i:Math.round(i*(n-1)/639);
      chemin.push((i?'L':'M')+(46+322*j/Math.max(1,n-1)).toFixed(2)+' '+(160-148*historique[j]).toFixed(2));
    }
    figure.querySelector('.courbe').setAttribute('d',chemin.join(' '));
  }
  function stop(){cancelAnimationFrame(raf);actif=false;for(const b of series)b.disabled=false}
  function reset(v) {
    stop();mode=v;n=succes=0;historique=[];
    for(const b of boutons)b.setAttribute('aria-pressed',String(b.value===v));
    solution.hidden=false;compare();affiche();
  }
  function lance(m) {
    if(actif)return;
    actif=true;
    for(const b of series)b.disabled=true;
    const debut=performance.now(), initial=n;
    function tour(t) {
      const limite=initial+(calme()||m===1?m:Math.min(m,1+Math.floor(m*(t-debut)/1350)));
      let paire;
      while(n<limite){
        paire=tirage(mode);
        if((paire[0]<3)!==(paire[1]<3))succes++;
        historique.push(succes/++n);
      }
      if(paire)affiche(...paire);
      if(n<initial+m)raf=requestAnimationFrame(tour);else stop();
    }
    tour(debut);
  }
  d.addEventListener('close',stop);reset(mode);
  return ()=>{if(!d.open)d.showModal()};
}
