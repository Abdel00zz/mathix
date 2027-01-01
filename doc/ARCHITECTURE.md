# Comment Mathix fonctionne

Ce document explique comment les pièces s'assemblent, ce qui se passe en ligne, et les pièges déjà rencontrés. Il
suppose lu [CLAUDE.md](../CLAUDE.md), qui donne les règles de travail et les commandes.

## Le trajet d'une page

```text
index.html ─► assets/js/wasm-host.js ─► engines/mathix_app.wasm (Rust)
                 │  ▲                        │
                 │  └── une liste d'effets ◄─┘   « affiche ce HTML », « va chercher ce fichier », « enregistre ceci »
                 ▼
        public/data/*.json · localStorage · /api/sync
```

1. Le navigateur charge `wasm-host.js`, qui charge l'application Rust.
2. Chaque clic, chaque adresse et chaque fichier reçu est envoyé au Rust. Il répond par une **liste d'effets** que
   `wasm-host.js` exécute. Le HTML, les règles et les textes sont donc en Rust ; le JavaScript ne décide de rien.
3. Les adresses sont dans le `#`, sans chemin de fichier : `#/<classe>/<chapitre>/fiche` (ou `lecon`, `quiz`,
   `exercices/3`), `#/<classe>/examens/2023-normale`. À l'intérieur, une page garde son nom long, avec son fichier
   (`#/eleve/<classe>/revision/<chapitre>/<fichier>`, `router.rs`) : c'est lui qu'on écrit dans les vues. `adresse.rs`
   traduit à l'entrée et à la sortie. Les anciens liens s'ouvrent toujours.
4. Une fiche affichée est ensuite animée par `assets/js/express/runtime.js` (trous, solutions, figures).

L'espace élève et la console sont **deux programmes séparés**, `mathix_app.wasm` et `mathix_admin.wasm`, compilés depuis
le même code (`--features admin` pour le second). La construction échoue si du code de la console se retrouve chez l'élève.

## Le trajet d'un contenu

```text
public/data/manifest.json              les classes proposées à l'élève
  └─ classes/<classe>.json             ses chapitres, dans l'ordre
       └─ <classe>/<chapitre>/manifest.json    ses fiches, quiz, exercices et figures
            ├─ revisions/*.json   exercises/*.json   quiz/*.json
            └─ figures/*.tikz
```

- Un fichier absent de ces listes n'est jamais affiché. Une classe absente de `manifest.json` est invisible, même si ses
  chapitres existent (test `classes_declarees`).
- `npm run build` recalcule dans ces listes ce qui se déduit des fichiers : nombre d'exercices et de questions, titres
  des problèmes, figures déclarées. On ajoute l'entrée, on ne compte rien à la main. `npm run audit` signale les écarts.
- Les problèmes de synthèse sont dans `<classe>/problemes/`, avec `index.json` pour liste.
- Chaque fiche existe aussi en **page fixe**, sous `public/fiches/`, pour les moteurs de recherche. C'est la même mise en
  page, produite par le même code Rust (`npm run build:fiches`).

## Moteur de figures

**Figures classiques.** Les fiches lient leurs explications aux étapes dans [tikz-kit.js](../assets/js/express/tikz-kit.js).
Le [lecteur TikZ-Dyna](../engines/tikz/src/figure.js) gère les interactions et dessine la figure.
Il appelle le [cœur Rust](../engines/rust/figure_engine/src/lib.rs) en WASM pour les calculs spécialisés.
L’Atelier peut aussi produire du TikZ à partir de Rasm.

**Calcul exact.** La crate [`calcul`](../engines/rust/calcul/src/lib.rs) dérive, intègre, résout et cherche des limites sans arrondi, et
vérifie chaque résultat par un second calcul. Elle sert deux fois. `calcul.wasm` répond aux lignes `%! exact` des figures TikZ
([exact.js](../engines/tikz/src/exact.js)) : l'Atelier le charge, garde les réponses dans le code, et l'élève n'en a pas besoin. Le
moteur Manim contient la même crate, sous les noms `sympy` et `scipy`. `node scripts/exact.mjs` calcule les réponses d'un fichier.
Elle juge aussi ce que l'élève écrit ([reponse.rs](../engines/rust/calcul/src/reponse.rs)) : dans ce cas seulement, son téléphone charge `calcul.wasm`.

**Activités.** Une activité est une figure `dynamique` où l'élève répond. Les fiches, exercices et quiz n'en contiennent pas.
Elles sont dans [public/activites/2eme-annee-college](../public/activites/2eme-annee-college/liste.json) : la liste, puis un dossier par
chapitre. L'application ne les montre pas encore. `node scripts/activites-page.mjs` en fait une page autonome dans `dist/`, avec
son habit ([style.css](../scripts/activites/style.css)). Contrôle : `node --test tests/activites_2ac.test.mjs`.

**Leçons interactives.** Une leçon se lit et se joue de haut en bas : du texte à trous, et des figures `dynamique` que le texte
commande. Elles sont dans [public/lecons](../public/lecons/) : `lecon.json` (titre, couleurs, chapitres), `art.tikz` (le dessin du
sommaire) et un fichier Markdown par chapitre. L'application ne les montre pas encore, et elles ne remplacent aucune fiche.
`node scripts/lecons-page.mjs [cercle]` en fait une page autonome dans `dist/`. [lis.mjs](../scripts/lecons/lis.mjs) lit le format,
[page.mjs](../scripts/lecons/page.mjs) l'anime. Les activités et les leçons partagent [scripts/pages](../scripts/pages/).
Une leçon peut avoir son film : une scène Manim, `film.py`. `node scripts/lecons/film.mjs continuite-uniforme` en fait un MP4 en 2K dans
`dist/`, avec les phrases de la scène écrites comme dans la leçon ; `--images 3,12.5` donne seulement ces instants.
Contrôle : `node --test tests/lecons.test.mjs` ; `LECON=cercle` devant la commande n'en contrôle qu'une.

**Vidéos interactives.** Une animation qui s'arrête toutes les 30 secondes environ et pose ses questions dans la même page, sans cadre. Rien n'est
enregistré : le moteur Manim dessine l'image en direct, à la forme de l'écran, et [son.mjs](../scripts/videos/son.mjs) calcule les instruments et la
nappe ; la voix est celle de l'appareil. Une scène demande un son par `self.add_sound` : le moteur le donne dans `sons`, `monterImage` appelle `surSon`
à l'instant voulu. Le contenu est dans [public/lecons/nombre-i](../public/lecons/nombre-i/video.json). `node scripts/video-page.mjs nombre-i` en fait une
page autonome dans `dist/`. Le guide est [VIDEO.md](guides/VIDEO.md) ; contrôle : `node --test tests/videos.test.mjs`.

**Animations de l'application.** La même vidéo, citée par un chapitre (`animations` dans son `manifest.json`), s'ouvre dans l'application. Tout
ce qui est commun n'y est chargé qu'une fois : le moteur (`manim.js` et `manim_engine.wasm`, à l'adresse des fiches, donc un seul module dans la page)
et le lecteur (`vendor/mathix-tikz/animation.js` et son style `animation.css`, construits par [lecteur-animations.mjs](../scripts/lib/lecteur-animations.mjs)). Une animation n'est plus
qu'un JSON écrit par [animations.mjs](../scripts/animations.mjs). La [vue Rust](../engines/rust/mathix_frontend/src/views/animation.rs) pose une page vide sous
l'écran d'attente ; [animation.js](../assets/js/animation.js) y ouvre le lecteur dans une ombre (Shadow DOM) : aucun style ne passe d'un côté à l'autre.
Contrôle : `node --test tests/animations.test.mjs`.

**Scènes mixtes en 3.8.0.** Le bouton « Essayer TikZ + Manim » de l’Atelier charge
[`scene_mixte.wasm`](../engines/rust/scene_mixte/src/lib.rs) quand l’auteur ouvre l’exemple.
Le cœur Rust résout la liaison du point, le temps et les gestes. Le [lecteur](../engines/tikz/src/mixte/lecteur.js)
projette la pose dans un SVG et pilote la caméra plane. Chaque ouverture crée une instance isolée.
Le [guide](guides/Atelier.md) décrit la portée de cette expérience locale.

**Scènes Manim.** Le bouton « Scènes Manim » charge [la fenêtre](../assets/js/express/atelier-manim.js), puis
`manim_engine.wasm`. Le [cœur Rust](../engines/rust/manim_engine/src/lib.rs) lit la scène Python et calcule chaque image comme une
fonction du temps. La [passerelle](../engines/tikz/src/manim/moteur.js) lit la liste des tracés dans la mémoire du module, sans
copie ; le [lecteur](../engines/tikz/src/manim/lecteur.js) la dessine sur un canevas. Écrire une scène : [MANIM.md](guides/MANIM.md).
[video.js](../engines/tikz/src/manim/video.js) l'enregistre en MP4, image par image. [types.js](../assets/js/express/types.js) nomme les
trois types de figures (`figure`, `animation`, `dynamique`) pour les deux ateliers ; le Rust les nomme de même dans `reglages.rs`.

**Simulations.** La caisse [simulation](../engines/rust/simulation/src/lib.rs) calcule les huit phénomènes, sans dépendance.
`scene/simulation.rs` garde des repères réguliers : sauter à un instant rejoue seulement la fin du calcul.

**Leçons animées dans l'admin.** L'onglet « Animations & voix » est un cadre vide posé par `views/admin.rs`. L'hôte y charge
[atelier-lecons](../assets/js/lecons/atelier.js) à la demande : aucun octet de plus pour l'élève. La route locale
[/api/lecons](../server/lecons.mjs) lit et écrit `public/lecons/`. Elle n'existe pas en ligne, refuse toute autre machine et demande la session
administrateur. Le réglage des prises est partagé avec `scripts/voix.mjs` ([prises.js](../engines/tikz/src/manim/prises.js)).

**Le moteur hors de Mathix.** [balise.js](../engines/tikz/src/manim/balise.js) donne la balise `<mathix-scene>`.
`node scripts/paquet.mjs` réunit la balise, le moteur, les types et les exemples dans `dist/mathix-scene`. Le paquet n'est pas publié.

**Une scène dans une fiche.** Une figure `"kind": "manim"` passe par [manim-kit.js](../assets/js/express/manim-kit.js). Il partage avec
`tikz-kit.js` les phrases, les traits, la lecture et la file d'attente ([figure-commune.js](../assets/js/express/figure-commune.js)).
`vendor/mathix-tikz/manim.js` et `manim_engine.wasm` se chargent seulement si la page contient une scène. Ils ne sont pas dans la
coque : `offline-packs.mjs` les ajoute au paquet des classes dont un fichier de `public/data` contient une scène. L'image du papier est un
SVG : `prerender_fiches` l'écrit dans la page statique, `film.planche(t)` la dessine dans l'application au moment d'imprimer.

**Décision pour Ultimate.** Le nouveau moteur interne doit lire directement les constructions TikZ et la syntaxe
Manim prise en charge, les lier aux mêmes objets et évaluer leurs mouvements dans un cœur Rust commun au natif et
au WASM. Aucune chaîne Python, TeX ou vidéo externe ne doit être requise pour ouvrir, modifier ou lire une scène.
L’API de la fiche et les paquets hors ligne sont conservés pendant la transition. Voir la
[feuille de route](FEUILLE_DE_ROUTE_MOTEUR.md), le [contrat de scène mixte](contrats/scene-mixte-v1.json)
et le [plan de migration](TIKZ_DYNA_ULTIMATE.md).

## Construire

| Commande | Ce qu'elle refait |
|---|---|
| `npm run build:rust` | les moteurs `engines/*.wasm` et les pages fixes. À lancer après tout changement dans `engines/rust/` |
| `npm run build:fiches` | les pages fixes seulement, après un changement de contenu |
| `npm run build` | les fichiers de `assets/min/` et `vendor/mathix-tikz/`, les listes, les paquets hors ligne, puis les empreintes `?v=…` et la version de `sw.js` |
| `node scripts/rewards-meta.mjs` | les points d'étude de chaque contenu |
| `npm run build:vercel` | tout ce que fait `build`, puis le dossier `dist/` à mettre en ligne |

L'ordre compte : le Rust d'abord, `npm run build` ensuite, car il calcule les empreintes des moteurs. Le numéro `TIKZ_V` de
`engines/rust/mathix_frontend/src/views/express.rs` et celui de `engines/tikz/src/index.js` doivent être égaux.

## En ligne

- Vercel reconstruit le site à chaque envoi sur `main`, avec `node scripts/build.mjs --dist`. **Il ne compile pas le Rust** :
  un moteur ou une page fixe oublié dans le commit reste à son ancienne version en ligne.
- Après un envoi sur `main`, vérifier l'adresse publique : la version de `sw.js`, puis le contenu modifié sous
  `/public/data/…`.
- Les fichiers sont gardés hors ligne par le service worker. Les empreintes évitent de tout retélécharger ; elles sont
  produites par `npm run build`, jamais à la main.

### Les publications du Studio passent avant le dépôt

Quand un contenu est modifié dans le Studio et publié, sa version est gardée en base sous le chemin du fichier
(`overrides`). **Elle remplace le fichier du dépôt chez tous les élèves**, jusqu'à ce qu'elle soit retirée dans
« Publications ». Un fichier corrigé et mis en ligne qui « ne change pas » a presque toujours cette cause. Le signaler au
propriétaire : lui seul retire une publication.

### La base de données, même en local

Sans réglage, `npm start` **lit la base de production** : les publications du Studio s'y appliquent aussi. Il n'y écrit pas
tant qu'aucune clé privée n'est fournie (`firestore.rules` refuse), sauf pour un élève qui se connecte avec Google. Pour
travailler sans aucun lien avec la production :

```bash
FIREBASE_PROJECT_ID=' ' npm start
```

L'espace entre les apostrophes est voulu : une valeur vide reprendrait le projet par défaut. Ne jamais mettre une clé de
production dans l'environnement local. Les tests coupent eux-mêmes ces accès et utilisent une fausse base.

## Les écrans d'attente

| Pièce | Rôle |
|---|---|
| `html.rs`, fonction `attente()` | le HTML : fond `.qm-papier`, icône `.qm-zellige`, place du verset, sept tesselles de la jauge, ce qui se charge |
| `assets/js/qalam-versets.json` | les 16 ayat et proverbes, dans l'ordre où ils passent : texte arabe, traduction, source |
| `scripts/qalam.mjs` | compose les dessins (`assets/js/qalam-traces.json`) à partir du texte arabe vocalisé |
| `assets/css/qalam.css` | tout le dessin et les mouvements |
| `assets/js/qalam-encre.js` | la calligraphie, tracée dans un fil séparé |
| `assets/js/qalam.js` | le choix du verset, la durée, la jauge et son pourcentage, le passage d'un écran au suivant |
| `assets/js/stage.js` | l'ouverture et l'attente des pages ; `express/runtime.js` pour une fiche |

Règles voulues par le propriétaire, vérifiées par `ecrans_attente` et `styles` :

- un écran visible reste **au moins 3,5 s** (`ATTENTE_MS`), et jusqu'à ce que la page soit vraiment prête ;
- le verset **change à chaque attente** ; tous passent avant que le premier ne revienne (`mathplus:verset`, sur l'appareil) ;
- la jauge et son pourcentage suivent le chargement réel et ne reculent jamais ; dessous, le nom de ce qui se charge ;
- le fond est celui de la plateforme, en clair comme en sombre. L'icône et le fond sont deux choses distinctes ;
- seuls `transform` et `opacity` sont animés ; sans mouvement demandé par l'élève, l'image est fixe et complète.

**Ajouter un verset.** L'écrire dans `qalam-versets.json`, avec toutes ses voyelles et une source vérifiée ; un vers
trop long reçoit aussi trois lignes pour le téléphone (`tel`). Puis `node scripts/qalam.mjs --planche /tmp/planche.html`,
relire chaque lettre sur la planche, et `npm run build`. L'écriture est maghribie : un point au-dessus pour le qaf, un
point au-dessous pour le fa. Quelques formes de lettres manquent encore ; l'outil les nomme et refuse le texte.

Les animations sans fin partent toutes de l'origine des temps (`startTime = 0`) : d'un écran au suivant, l'icône ne
saute pas. Une boucle doit donc finir exactement comme elle commence.

## Voir ce qu'on a fait

**Une fiche ou une figure.** Les pages fixes s'ouvrent sans compte ni attente. Ce script photographie la fiche, puis
chaque étape d'une figure. Le nom de la figure est son `ref` dans la fiche.

<!-- extrait : voir -->
```js
// voir.mjs, à la racine, le temps d'un contrôle : node voir.mjs
import { chromium } from 'playwright-core';
import { createMathixServer } from './server/server.mjs';

const fiche = '1ere-bac-sc-math/derivation/fiche-derivation-express', figure = 'secante';
const serveur = createMathixServer().listen(0, '127.0.0.1');
await new Promise((ok) => serveur.once('listening', ok));
const navigateur = await chromium.launch({ channel: 'chrome' }); // ou { executablePath: '/chemin/vers/chromium' }
const page = await navigateur.newPage({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, reducedMotion: 'reduce' });
await page.goto(`http://127.0.0.1:${serveur.address().port}/fiches/${fiche}.html`);
await page.screenshot({ path: '/tmp/fiche.png', fullPage: true });
const carte = page.locator(`[data-fig="${figure}"]`);
await carte.scrollIntoViewIfNeeded();
await carte.locator('svg').first().waitFor();
const etapes = carte.getByRole('button', { name: /Revoir l’étape/ });
for (let k = 0; k < await etapes.count(); k++) {
  await etapes.nth(k).click();
  await page.waitForTimeout(400);
  await carte.screenshot({ path: `/tmp/etape-${k + 1}.png` });
}
await navigateur.close();
serveur.close();
```

Une figure `.tikz` modifiée se voit tout de suite ; un texte de la fiche demande `npm run build:fiches` d'abord. Avec
`reducedMotion: 'reduce'`, l'image est celle de la fin de l'étape ; sans lui, on voit l'animation. Effacer le script après
usage. Ici, regarder : rien ne se recouvre, rien n'est coupé, et l'image dit la même chose que la phrase.

**Un quiz ou un exercice.** Ouvrir le site local, toucher « Accéder sans compte », puis aller à l'adresse. Sans compte, un
seul chapitre par classe est ouvert : repartir d'un navigateur neuf pour en voir un autre. Compter 4 s par écran d'attente.

**À regarder à chaque fois :** 390 px de large, puis ordinateur ; clair, puis sombre ; et l'arabe si un texte a changé.

## Les tests, par sujet

`npm test` les lance tous. Un seul : `node --test tests/<nom>.test.mjs`.

| Sujet | Tests |
|---|---|
| format et titres des fiches, listes des classes | `revisions_conformes`, `titres_revisions`, `classes_declarees` |
| programme officiel : chaque attendu a son paragraphe | `programme_officiel` |
| figures : jamais à régler, toujours dessinables, assez simples | `figures_racontees`, `figures_tikz`, `diagrammes` |
| exemples des guides | `guide_revision`, `atelier_guide`, `rasm` |
| problèmes et examens | `problemes_1bac`, `examens_2bac_sc_ex`, `examens_2bac_sc_math`, `examens_themes` |
| apparence et écrans d'attente | `styles`, `ecrans_attente`, `express_ui_motion` |
| comptes et synchronisation, avec une fausse base | `comptes_firestore`, `sync_engine`, `sync_overrides`, `sync_parity`, `sync_revision_signals`, `sync_rewards_data`, `server/server.test.mjs` |
| hors ligne et mises à jour | `sw_empreintes`, `sw_nudge`, `app_update`, `offline_packs_and_outbox` |
| fichiers construits à jour, impression, tableau de bord | `build_integrity`, `print_range`, `dashboard_progress` |
| animations des chapitres | `animations`, `videos` |
| moteur de figures | `engines/tikz/essais/*.test.mjs` |
| tout le Rust | `npm run test:rust` |

## Pièges déjà rencontrés

| Ce qu'on voit | La cause | Que faire |
|---|---|---|
| un fichier corrigé ne change pas en ligne | une publication du Studio le remplace | le signaler au propriétaire |
| une page Rust ne change pas en local | moteur non recompilé, ou empreintes non refaites | `npm run build:rust && npm run build` |
| une fiche fixe garde l'ancien texte | pages fixes non refaites | `npm run build:fiches` |
| une classe ou un exercice est introuvable | absent d'une liste | l'inscrire, puis `npm run audit` |
| `"\to"` affiche « o » précédé d'un blanc | antislash simple dans le JSON | doubler : `"\\to"` |
| une réponse d'élève disparaît | `id`, nom de trou ou `rang` changé | reprendre les anciens ; contrôler avec `--avant` |
| un élément change toute la page de style | `:has()` posé sur `html` ou `body` | un attribut posé par le JavaScript ; `styles` le vérifie |
| `npm run audit` refuse les récompenses | difficulté changée ou contenu ajouté | `node scripts/rewards-meta.mjs` |
