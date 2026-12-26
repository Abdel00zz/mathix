# Mathix — Plateforme éditoriale de mathématiques (v2.0)

Application web **offline-first**, modulaire et prête pour **Vercel**, combinant un espace **Élève** strictement isolé, une console **Administration + Studio éditorial** (`/admin/`), un moteur mathématique LaTeX + `tkz-tab` natif, un moteur de **figures animées** écrites en TikZ, et une logique en **Rust compilé en WebAssembly**.

> **Avant de travailler dans ce dépôt** (personne ou assistant) : lire [`CLAUDE.md`](CLAUDE.md), puis [`doc/ARCHITECTURE.md`](doc/ARCHITECTURE.md).

---

## Démarrage rapide

### 1. Développement local
```bash
npm ci
npm start
# → http://localhost:3000        (Espace élève)
# → http://localhost:3000/admin/ (Console administration & Studio)
```
Sans réglage, le serveur local lit les publications du Studio dans la base en ligne. Pour travailler sans aucun lien avec elle : `FIREBASE_PROJECT_ID=' ' npm start` ([détails](doc/ARCHITECTURE.md#la-base-de-données-même-en-local)).

### 2. Audit du corpus, compilation WASM & build de production
```bash
npm run build:rust   # Recompile les moteurs WASM et pré-génère les fiches statiques SEO
npm run audit        # Catalogue, packs, redirections et ressources du service worker
npm run check:revision -- <fiche.json>  # Une fiche de révision
npm run check:quiz   # Tous les quiz, ou chemins explicites après --
npm run check:exercises  # Exercices et formules avec KaTeX local
npm run build        # Reconstruit les bundles, les packs et la version du service worker
npm run build:vercel # Build + assemblage du dossier dist/ pour Vercel
npm run check        # Audit intégral + tests Node + build complet dist/
npm test             # Tests Node, service worker et contrat HTTP local
npm run test:parity  # Node avec Rust/WASM et serveur Axum
npm run test:preprod # Préproduction locale isolée dans Edge avec des données fictives
npm run bench:sync   # Première fusion, coût à chaud et taille estimée
npm run test:rust    # Tests natifs du workspace Rust avec administration
npm run build:fiches # Pages fixes des fiches (aussi fait par build:rust)
npm run build:packs  # Régénère public/data/offline-packs.json (aussi fait par npm run build)
```

Tous les documents, vivants et archivés, sont listés dans [`doc/README.md`](doc/README.md).

Node utilise uniquement Rust/WASM pour la synchronisation. Voir le [rapport du lot 3](doc/LOT_3_RUST_DANS_NODE.md) et la [simulation de préproduction du lot 4](doc/LOT_4_PREPRODUCTION_LOCALE.md).

Le serveur Node reste la référence pour la PWA. `npm run dev:rust` lance le serveur Axum local. Sa base et ses médias sont dans `.data/` par défaut. Pour tester un serveur local déjà démarré, utiliser `MATHIX_TEST_BASE_URL=http://127.0.0.1:3000 node --test server/server.test.mjs`. Les tests automatiques sans URL lancent Node sur un port temporaire, avec les accès cloud désactivés.

Les adresses des anciennes fiches « cours » restent valables : `vercel.json` les renvoie vers la fiche express, l’accueil ou la classe.

---

## Déploiement sur Vercel

Le dépôt est configuré pour un déploiement **Vercel** conforme aux bonnes pratiques de production :

- **`vercel.json`** :
  - `buildCommand: "node scripts/build.mjs --dist"` et `outputDirectory: "dist"` (seuls les artefacts de production sont exposés sur le CDN — aucune source Rust, aucun script serveur ni documentation interne).
  - En-têtes de sécurité complets (`HSTS`, `X-Content-Type-Options`, `X-Frame-Options`, `Referrer-Policy`, `Permissions-Policy`, `COOP`).
  - `Content-Type: application/wasm` + cache immuable (`max-age=31536000, immutable`) pour `engines/*.wasm`, `vendor/katex/*` et `public/images/*`.
  - Réécriture de `/admin` et `/admin/` vers `/admin/index.html` avec `X-Robots-Tag: noindex, nofollow`.
- **Fonctions Serverless `/api/*`** :
  - `api/sync.js` (synchronisation Élève ↔ Admin, fusion CRDT), `api/auth.js`, `api/media.js`, `api/events.js`, `api/health.js` (Node ESM et moteur Rust/WASM).
  - **Mode local-first par défaut** : sans base cloud attachée, l’application persiste intégralement en `localStorage` + export/import JSON et Service Worker hors ligne.
  - **Base en ligne** : Firestore, avec un compte de service déclaré dans Vercel ([guide](doc/CONFIGURATION_VERCEL_FIREBASE.md)). À la place, on peut attacher **Vercel KV** ou **Upstash Redis** (`KV_REST_API_URL` + `KV_REST_API_TOKEN`, ou `UPSTASH_REDIS_REST_URL` + `UPSTASH_REDIS_REST_TOKEN`) dans les variables d’environnement Vercel pour activer automatiquement la persistance cloud partagée Élève ↔ Admin.

---

## Architecture fonctionnelle

### Espace Élève (`/`)
- **7 classes publiées**, de la 1re année du collège à la 2e année du bac, sans concours dans le catalogue actif (`public/data/manifest.json`).
- **Fiches de révision express** : idées courtes, trous à compléter (`\blank[nom]{…}`), applications corrigées pas à pas, **figures animées et racontées**, lexique français–arabe, **tableaux de signes et de variations** à la manière de `tkz-tab`.
- **Problèmes de synthèse** en plusieurs parties, avec indices et figures.
- **Fiches statiques pré-générées (`/fiches/`)** : pages HTML5 indexables générées au build à partir du moteur de rendu natif avec métadonnées SEO, OpenGraph, JSON-LD et sitemap.
- **Quiz, Exercices, Examens nationaux & Prépa Concours** : choix multiple, vrai ou faux, chasse à l’erreur, minuteur, certitude demandée à chaque réponse (au hasard, en hésitant, sans hésiter), auto-évaluation, annales classées par année et **Cadre référentiel** hiérarchique avec suivi de maîtrise compétence par compétence.
- **Personnalisation chromatique** : 4 palettes éditoriales (*Atelier*, *Minéral*, *Manuscrit*, *Botanique*) adaptées en mode clair et sombre, sans flash au chargement.
- **PWA hors ligne** : `manifest.webmanifest`, `sw.js` (caches coque / contenu / polices séparés), **packs hors ligne par classe** préparés depuis la boîte « Application Mathix » des Paramètres (installation = classe disponible hors ligne), file de synchronisation persistante (IndexedDB + Background Sync), page `404.html` dédiée.
- **Répétition espacée** : estimation de la rétention par chapitre (courbe d’oubli) et étiquette « À réviser » sur les chapitres à réactiver.

### Console Administration (`/admin/`)
Totalement isolée du bundle élève (`admin/index.html` + `engines/mathix_admin.wasm`, vérifié à chaque build) :
- **Tableau de bord KPIs**, **Studio éditorial** (édition visuelle & JSON, audit temps réel, diff structuré, prévisualisation LaTeX/Socratique, publication d’overrides), **Utilisateurs**, **Statistiques élèves**, **Pilotage & Audit**, **Publications** et **Journal d’activité**.
- Accès par code administrateur (jeton signé côté serveur). Définissez `AUTH_SECRET` (≥ 16 caractères) dans les variables Vercel.

---

## Arborescence

```text
mathix/
├── index.html                 # Shell élève (SEO, OpenGraph, zéro FOUC)
├── admin/index.html           # Shell autonome de la console d'administration
├── 404.html · robots.txt · manifest.webmanifest
├── sw.js                      # Service Worker (version injectée au build)
├── vercel.json                # Production Vercel (headers, cache, dist/)
├── api/                       # Vercel Functions (Node ESM, zéro dépendance)
│   ├── _auth.js · _crdt.js · _firebase.js · _json-engine.js · _store.js
│   └── auth.js · sync.js · media.js · events.js · health.js
├── assets/
│   ├── css/                   # Feuilles modulaires ; express.css (fiches), qalam.css (écrans d’attente)
│   ├── js/                    # wasm-host.js (pont WASM), offline.js (PWA), stage.js et qalam*.js (attente), express/ (fiches, figures, atelier)
│   └── min/                   # Construit : ne pas modifier
├── engines/
│   ├── *.wasm                 # Construit : math_engine, json_engine, figure_engine, rasm, mathix_app (élève), mathix_admin
│   ├── tikz/                  # Moteur de figures TikZ (sources, essais, notice)
│   └── rust/                  # Workspace Cargo (math_engine, json_engine, figure_engine, rasm, mathix_frontend, mathix_backend, shared)
├── public/
│   ├── data/                  # Contenus (JSON, figures .tikz) ; offline-packs.json, empreintes/ et rewards-meta.json sont construits
│   ├── fiches/                # Construit : pages fixes des fiches (servies sous /fiches/)
│   └── images/ · icônes
├── scripts/                   # Construction (build*.mjs), contrôles (check-*.mjs, audit.mjs), rasm.mjs
├── server/server.mjs          # Serveur Node local (statique + /api/*)
├── tests/                     # Tests Node
├── doc/                       # Architecture, configuration, archives ; doc/guides/ : création des contenus
└── vendor/                    # KaTeX local ; mathix-tikz/ est construit depuis engines/tikz
```
