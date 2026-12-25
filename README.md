# Mathix — Plateforme éditoriale de mathématiques (v2.0)

Application web **offline-first**, modulaire et prête pour **Vercel**, combinant un espace **Élève** strictement isolé, une console **Administration + Studio éditorial** (`/admin/`), un moteur mathématique LaTeX + `tkz-tab` natif et deux moteurs **Rust compilés en WebAssembly**.

---

## Démarrage rapide

### 1. Développement local (serveur Node unifié + persistance locale)
```bash
npm ci
npm start
# → http://localhost:3000        (Espace élève)
# → http://localhost:3000/admin/ (Console administration & Studio)
```

### 2. Audit du corpus, compilation WASM & build de production
```bash
npm run build:rust   # Recompile les moteurs WASM et pré-génère les fiches statiques SEO
npm run audit        # Catalogue, packs, redirections et ressources du service worker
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
npm run build:packs  # Régénère public/data/offline-packs.json (aussi fait par npm run build)
```

> Analyse d’architecture, circuits Élève ↔ Admin, sécurité, pédagogie et feuille de route : [`doc/AUDIT_ARCHITECTURE.md`](doc/AUDIT_ARCHITECTURE.md).
> Audit visuel (couches, couleurs, typographie, mobile) et marketing : [`doc/AUDIT_UI_MARKETING.md`](doc/AUDIT_UI_MARKETING.md).

Node utilise uniquement Rust/WASM pour la synchronisation. Voir le [rapport du lot 3](doc/LOT_3_RUST_DANS_NODE.md) et la [simulation de préproduction du lot 4](doc/LOT_4_PREPRODUCTION_LOCALE.md).

Le serveur Node reste la référence pour la PWA. `npm run dev:rust` lance le serveur Axum local. Sa base et ses médias sont dans `.data/` par défaut. Pour tester un serveur local déjà démarré, utiliser `MATHIX_TEST_BASE_URL=http://127.0.0.1:3000 node --test server/server.test.mjs`. Les tests automatiques sans URL lancent Node sur un port temporaire, avec les accès cloud désactivés.

Les anciens liens du tronc commun renvoient à l’accueil. Les mises à niveau et les deux chapitres retirés du bac renvoient au tableau de bord de la classe. Les sources hors catalogue restent conservées. Voir le [suivi du nettoyage](doc/README.md).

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
  - **Synchronisation cloud optionnelle** : attachez **Vercel KV** ou **Upstash Redis** (`KV_REST_API_URL` + `KV_REST_API_TOKEN`, ou `UPSTASH_REDIS_REST_URL` + `UPSTASH_REDIS_REST_TOKEN`) dans les variables d’environnement Vercel pour activer automatiquement la persistance cloud partagée Élève ↔ Admin.

---

## Architecture fonctionnelle

### Espace Élève (`/`)
- **4 classes publiées de première et deuxième bac, sans concours dans le catalogue actif** (`public/data/manifest.json`).
- **Leçons socratiques** : blocs pédagogiques dépliables avec badges fusionnés sur la bordure supérieure, formules `$$…$$` centrées, blancs interactifs `\blank{…}`, mode Focus plein écran, lexique bilingue FR/AR, schémas & médias (`MediaRenderer`), **tableaux de signes et de variations `tkz-tab`** en DOM/SVG natif.
- **Fiches statiques pré-générées (`/fiches/`)** : pages HTML5 indexables générées au build à partir du moteur de rendu natif avec métadonnées SEO, OpenGraph, JSON-LD et sitemap.
- **Quiz, Exercices, Examens nationaux & Prépa Concours** : 5 types de questions, minuteur, certitude demandée à chaque réponse (au hasard, en hésitant, sans hésiter), auto-évaluation, annales classées par année et **Cadre référentiel** hiérarchique avec suivi de maîtrise compétence par compétence.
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
│   ├── _auth.js · _crdt.js · _firebase.js · _store.js
│   └── auth.js · sync.js · media.js · events.js · health.js
├── assets/
│   ├── css/                   # 15 feuilles modulaires (tokens → studio)
│   ├── js/                    # wasm-host.js (pont WASM), offline.js (PWA), entree-g.js (bouton Google)
│   └── min/                   # Bundles esbuild de production
├── engines/
│   ├── *.wasm                 # math_engine, json_engine, mathix_app (élève), mathix_admin
│   └── rust/                  # Workspace Cargo (math_engine, json_engine, mathix_frontend, mathix_backend, shared/wasm_abi)
├── public/
│   ├── data/                  # Corpus JSON + offline-packs.json (généré)
│   ├── fiches/                # Fiches HTML statiques pré-générées (servies sous /fiches/)
│   └── images/ · icônes
├── scripts/                   # build.mjs, build-rust.mjs, offline-packs.mjs, audit.mjs
├── server/server.mjs          # Serveur Node local (statique + /api/*)
├── tests/                     # Tests Node
├── doc/                       # Audits, plans ; doc/guides/ : guides de création des contenus
└── vendor/katex/              # KaTeX local (CSS, JS, polices woff2)
```
