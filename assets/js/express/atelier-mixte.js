// Laboratoire de l'Atelier. La construction part du même document que les tests
// natifs et WASM. Les résultats attendus ne sont jamais envoyés au moteur.
import contrat from '../../../doc/contrats/scene-mixte-v1.json' with { type: 'json' };

const base = { schema: contrat.schema, id: contrat.id, repere: contrat.repere, liaisons: contrat.liaisons };
const original = contrat.sources.map(s => s.lignes.join('\n'));
const icone = d => `<svg width="18" height="18" aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="1.8"><path d="${d}"/></svg>`;
const style = `
:host{display:block;--encre:#142644;--bleu:#254ec6;--bord:#dfe5ee;font:15px/1.5 -apple-system,BlinkMacSystemFont,"Segoe UI",system-ui,sans-serif;color:var(--encre);text-align:left;color-scheme:light;container-type:inline-size}
*{box-sizing:border-box}
[hidden]{display:none!important}
article{padding:clamp(16px,4.3cqw,44px);max-width:1200px;margin:auto}
header,nav,.titre,.actions,.marque,.code,.fermer{display:flex;align-items:center}
header,.titre{justify-content:space-between;gap:10px}
.marque{gap:10px;font-size:17px;font-weight:690;letter-spacing:-.6px}
.marque small{font-size:12px;font-weight:600;letter-spacing:0;color:#61738c;padding:1px 6px;border:1px solid #d7e0ee;border-radius:6px}
nav,.actions{gap:8px}
button{appearance:none;color:#29415f;background:white;font-family:inherit;font-size:13px;font-weight:600;line-height:1.2;border:1px solid #d7dfeb;padding:10px 14px;border-radius:10px;cursor:pointer;gap:8px}
button:hover,button[aria-expanded=true]{color:var(--bleu);border-color:#98ace0;background:#f1f5ff}
.fermer{padding:10px}
h2{font-size:clamp(24px,3.55cqw,36px);font-weight:630;letter-spacing:-.04em;line-height:1.2;margin:0}
.titre{margin:clamp(25px,4cqw,42px) 0 20px}
.domaine{line-height:1;text-transform:uppercase;font-size:11px;font-weight:700;letter-spacing:.14em;color:#25766f;margin:0 0 10px}
.scene,aside{min-width:0;border:1px solid var(--bord);border-radius:19px;background:#fff;box-shadow:0 10px 26px -20px #243c7144;overflow:hidden}
.grille{display:grid;grid-template-columns:minmax(0,1fr);gap:18px}
.conseil{display:flex;align-items:flex-start;gap:14px;padding:21px 6px 0;max-width:730px}
.conseil span{color:#147c74;display:grid;background:#e1f3ef;border-radius:50%;padding:9px;flex:none}
.conseil b{font-size:15px;font-weight:650}
.conseil p{margin:3px 0 0;color:#4a607c;line-height:1.56;text-wrap:pretty}
aside{padding:18px;align-self:start}
label{display:block;font-weight:650;font-size:14px}
label+label{margin-top:15px}
label span{color:#667892;font-size:13px;font-weight:400}
textarea{font:12.5px/1.6 ui-monospace,SFMono-Regular,Menlo,monospace;display:block;resize:vertical;white-space:pre-wrap;overflow-wrap:anywhere;color:#16335b;tab-size:2;width:100%;margin-top:6px;padding:11px;background:#f6f8fc;border:1px solid var(--bord);border-radius:10px}
:focus-visible{outline:2px solid #456cdb;outline-offset:2px}
.actions{margin-top:14px;flex-wrap:wrap}
.appliquer{background:var(--bleu);border-color:var(--bleu);color:#fff}
.appliquer:hover{color:white;background:#193fae}
.info,.liaison{font-size:13px;color:#526882;margin:13px 0 0}
.info:empty{display:none}.alerte{color:#af3029;overflow-wrap:anywhere}
@container(min-width:900px){.ouvert{grid-template-columns:minmax(0,1.55fr) minmax(355px,1fr)}}
@container(max-width:520px){.marque{font-size:15px;gap:6px}.conseil{padding:18px 1px 0;gap:9px;font-size:14px}.code{padding:9px 10px}.titre{margin-bottom:16px}.fermer{padding:8px}aside{padding:14px}}
`;

const html = `<style>${style}</style><article>
<header>
  <div class="marque"><svg width="30" height="30" viewBox="0 0 32 32" aria-hidden="true">
    <path d="M4 25 14 7 28 25Z" fill="#dee8ff"/><path d="M4 25 14 7 28 25" fill="none" stroke="#2851ca" stroke-width="3.2" stroke-linejoin="round" stroke-linecap="round"/>
    <path d="M5 20Q14 29 27 12" stroke="#14887a" stroke-width="2.4" fill="none" stroke-linecap="round"/><circle cx="26" cy="13" r="3.8" fill="#14887a" stroke="white" stroke-width="1.5"/>
  </svg>TikZ-Dyna <small>3.8</small></div>
  <nav><button class="code" aria-expanded="false" aria-controls="sources">${icone('M7 6 1 12l6 6m10-12 6 6-6 6M14 4l-4 16')}Sources</button>
  <button class="fermer" aria-label="Fermer la scène">${icone('M6 6l12 12M6 18 18 6')}</button></nav>
</header>
<div class="titre"><div><p class="domaine">TikZ + Manim</p><h2>Un point sur un segment</h2></div></div>
<div class="grille">
  <div>
    <div class="scene">Chargement de la figure…</div>
    <div class="conseil">
      <span>${icone('M9 18h6m-5 3h4M8 15c0-2-3-2-3-7a7 7 0 1 1 14 0c0 5-3 5-3 7')}</span>
      <div><b></b><p></p></div>
    </div>
  </div>
  <aside hidden id="sources">
    <label>TikZ <span> · Construction</span><textarea rows="5" autocapitalize="off" spellcheck="false"></textarea></label>
    <label>Manim <span> · Mouvement</span><textarea rows="7" autocapitalize="off" spellcheck="false"></textarea></label>
    <p class="liaison">M et le centre de p désignent le même point. Essayez de remplacer run_time=2 par run_time=4.</p>
    <div class="actions"><button class="appliquer">Appliquer</button><button class="original">Exemple initial</button></div>
    <p class="info" role="status"></p>
  </aside>
</div></article>`;

export async function atelierMixte(hote, MT, { wasm, fermer } = {}) {
  const racine = hote.attachShadow({ mode: 'open' });
  racine.innerHTML = html;
  const q = sel => racine.querySelector(sel);
  const zone = q('.scene'), info = q('.info'), code = q('.code'), panneau = q('aside');
  const champs = [...racine.querySelectorAll('textarea')];
  let lecteur, essai, etape, modifie = false;
  function explique({ marche, ms, repos, suspendu, duree, intervention }) {
    const cle = suspendu ? 'geste' : ms === duree ? 'fin' : repos ? 'attente' :
      intervention ? 'reprise' : !marche && ms === 0 ? 'debut' : 'animation';
    if (etape === cle) return;
    etape = cle;
    const [titre, texte] = {
      debut: ['À vous de prévoir', modifie ? 'Où la trajectoire conduit-elle M ? Lancez la lecture, puis essayez de le déplacer.' : 'M part de (1 ; 1). Où sera-t-il après une seconde ? Lancez la lecture ou faites glisser le point bleu.'],
      animation: ['Observez le mouvement', modifie ? 'M suit le support défini dans TikZ. Manim règle la durée du déplacement.' : 'M avance d’une unité par seconde vers la droite. Son ordonnée reste égale à 1.'],
      reprise: ['Après votre geste', 'M repart de la position que vous avez choisie. Pour rejoindre la cible au même instant, il peut changer de vitesse ou de sens.'],
      geste: ['Le point reste sur le segment', 'Tirez M en dehors du segment. Il se place au point le plus proche et s’arrête aux extrémités. Reprenez la lecture pour poursuivre le mouvement.'],
      attente: ['Un temps d’arrêt', 'M garde sa position pendant la pause. Vous pouvez encore le déplacer ou modifier le zoom.'],
      fin: ['À vous de jouer', modifie ? 'Revenez en arrière pour examiner la trajectoire, ou déplacez M à la main.' : 'Sans intervention, M passe par (2 ; 1) à mi-chemin et atteint (3 ; 1) en deux secondes. Essayez de le tirer au-delà de 4.'],
    }[cle];
    q('.conseil b').textContent = titre;
    q('.conseil p').textContent = texte;
  }
  const restaure = () => champs.forEach((c, i) => { c.value = original[i]; });
  async function appliquer(lecture) {
    essai?.abort();
    const { signal } = essai = new AbortController();
    const sources = contrat.sources.map((s, i) => ({ ...s, lignes: champs[i].value.split('\n') }));
    const autre = champs.some((c, i) => c.value !== original[i]);
    info.textContent = '';
    try {
      let premier = true;
      const nouveau = await MT.monterSceneMixte(zone, { ...base, sources }, {
        wasm, signal, lecture,
        change(etat) {
          if (premier) { etape = null; modifie = autre; premier = false; }
          explique(etat);
        },
      });
      if (signal.aborted) { nouveau.detruit(); return; }
      lecteur = nouveau;
      info.classList.remove('alerte');
      if (lecture) info.textContent = 'Scène mise à jour dans cet aperçu.';
    } catch (e) {
      if (signal.aborted) return;
      const nom = { manim: 'Manim', tikz: 'TikZ' }[e.source];
      const erreur = (nom ? `${nom}, ligne ${e.ligne} — ` : '') + e.message;
      info.classList.add('alerte');
      info.textContent = erreur;
      if (!lecteur) zone.textContent = erreur;
    }
  }
  q('.fermer').hidden = !fermer;
  q('.fermer').onclick = fermer ?? null;
  code.onclick = () => {
    panneau.hidden = !panneau.hidden;
    code.setAttribute('aria-expanded', !panneau.hidden);
    q('.grille').classList.toggle('ouvert', !panneau.hidden);
    if (!panneau.hidden && panneau.getBoundingClientRect().top > innerHeight - 60) panneau.scrollIntoView({ block: 'nearest' });
  };
  q('.appliquer').onclick = () => appliquer(true);
  q('.original').onclick = () => { restaure(); appliquer(false); };
  racine.addEventListener('keydown', e => {
    if ((e.ctrlKey || e.metaKey) && e.key === 'Enter') { e.preventDefault(); appliquer(true); }
  });
  restaure();
  await appliquer(false);
  return { detruit() { essai?.abort(); lecteur?.detruit(); racine.replaceChildren(); } };
}

export function ouvrirLaboratoire(MT, parent) {
  const boite = document.createElement('dialog');
  boite.setAttribute('aria-label', 'Atelier TikZ et Manim');
  boite.style.cssText = 'margin:auto;width:min(1150px,97vw);max-width:97vw;max-height:94dvh;border:0;border-radius:20px;background:#f6f8fd;padding:0';
  const hote = document.createElement('div');
  boite.append(hote);
  document.body.append(boite);
  const fermer = () => boite.close();
  parent.addEventListener('close', fermer, { once: true });
  boite.addEventListener('keydown', e => e.stopPropagation());
  boite.showModal();
  const vue = atelierMixte(hote, MT, { fermer });
  boite.addEventListener('close', () => {
    parent.removeEventListener('close', fermer);
    boite.remove();
    vue.then(labo => labo.detruit());
  }, { once: true });
}
