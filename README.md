# Mathix — Plateforme éditoriale de mathématiques (v2.0)

Application web **offline-first**, modulaire et prête pour **Vercel**, combinant un espace **Élève** strictement isolé, une console **Administration + Studio éditorial** (`/admin/`), un moteur mathématique LaTeX + `tkz-tab` natif et deux moteurs **Rust compilés en WebAssembly**.

---

## Démarrage rapide

### 1. Développement local (serveur Node unifié + persistance locale)
```bash
npm start
# → http://localhost:3000        (Espace élève)
# → http://localhost:3000/admin/ (Console administration & Studio)
```

### 2. Audit du corpus, compilation WASM & build de production
```bash
npm run build:rust   # Recompile les moteurs WASM et pré-génère les fiches statiques SEO
npm run audit        # Vérifie les fichiers JSON, médias et formules KaTeX
npm run build        # Reconstruit assets/min/{app.min.css,main.min.js,admin.min.js}
npm run build:vercel # Build + assemblage du dossier dist/ pour Vercel
npm run check        # Audit intégral + tests Node + build complet dist/
npm test             # Tests Node (corpus, fusion des publications Studio)
npm run test:rust    # Tests des moteurs Rust (WASM)
npm run build:packs  # Régénère public/data/offline-packs.json (aussi fait par npm run build)
```

> Analyse d’architecture, circuits Élève ↔ Admin, sécurité, pédagogie et feuille de route : [`doc/AUDIT_ARCHITECTURE.md`](doc/AUDIT_ARCHITECTURE.md).
> Audit visuel (couches, couleurs, typographie, mobile) et marketing : [`doc/AUDIT_UI_MARKETING.md`](doc/AUDIT_UI_MARKETING.md).

Ajoutez `?dev=1` à l’URL pour charger directement les modules sources non minifiés (`assets/js/` et `assets/css/`).

---

## Déploiement sur Vercel

Le dépôt est configuré pour un déploiement **Vercel** conforme aux bonnes pratiques de production :

- **`vercel.json`** :
  - `buildCommand: "npm run build:vercel"` et `outputDirectory: "dist"` (seuls les artefacts de production sont exposés sur le CDN — aucune source Rust, aucun script serveur ni documentation interne).
  - En-têtes de sécurité complets (`HSTS`, `X-Content-Type-Options`, `X-Frame-Options`, `Referrer-Policy`, `Permissions-Policy`, `COOP`).
  - `Content-Type: application/wasm` + cache immuable (`max-age=31536000, immutable`) pour `engines/*.wasm`, `vendor/katex/*` et `public/images/*`.
  - Redirection permanente `/admin` → `/admin/` avec `X-Robots-Tag: noindex, nofollow`.
- **Fonctions Serverless `/api/*`** :
  - `api/sync.js` (synchronisation Élève ↔ Admin, fusion CRDT), `api/auth.js`, `api/media.js`, `api/events.js`, `api/health.js` (Node ESM pur, zéro dépendance).
  - **Mode local-first par défaut** : sans base cloud attachée, l’application persiste intégralement en `localStorage` + export/import JSON et Service Worker hors ligne.
  - **Synchronisation cloud optionnelle** : attachez **Vercel KV** ou **Upstash Redis** (`KV_REST_API_URL` + `KV_REST_API_TOKEN`, ou `UPSTASH_REDIS_REST_URL` + `UPSTASH_REDIS_REST_TOKEN`) dans les variables d’environnement Vercel pour activer automatiquement la persistance cloud partagée Élève ↔ Admin.

---

## Architecture fonctionnelle

### Espace Élève (`/`)
- **8 classes officielles** (`public/data/manifest.json`).
- **Leçons socratiques** : blocs pédagogiques dépliables avec badges fusionnés sur la bordure supérieure, formules `$$…$$` centrées, blancs interactifs `\blank{…}`, mode Focus plein écran, lexique bilingue FR/AR, schémas & médias (`MediaRenderer`), **tableaux de signes et de variations `tkz-tab`** en DOM/SVG natif.
- **Fiches statiques pré-générées (`/fiches/`)** : pages HTML5 indexables générées au build à partir du moteur de rendu natif avec métadonnées SEO, OpenGraph, JSON-LD et sitemap.
- **Quiz, Exercices, Examens nationaux & Prépa Concours** : 5 types de questions, minuteur, auto-évaluation, annales classées par année et **Cadre référentiel** hiérarchique avec suivi de maîtrise compétence par compétence.
- **Personnalisation chromatique** : 4 palettes éditoriales (*Atelier*, *Minéral*, *Manuscrit*, *Botanique*) adaptées en mode clair et sombre, sans flash au chargement.
- **PWA hors ligne** : `manifest.webmanifest`, `sw.js` (caches coque / contenu / polices séparés), **packs hors ligne par classe** préparés depuis la boîte « Application Mathix » des Paramètres (installation = classe disponible hors ligne), file de synchronisation persistante (IndexedDB + Background Sync), page `404.html` dédiée.
- **Répétition espacée** : estimation de la rétention par chapitre (courbe d’oubli) et étiquette « À réviser » sur les chapitres à réactiver.

### Console Administration (`/admin/`)
Totalement isolée du bundle élève (`admin/index.html` + `assets/min/admin.min.js`, vérifié à chaque build) :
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
│   ├── css/                   # 10 feuilles modulaires (tokens → studio)
│   ├── js/                    # wasm-host.js (pont WASM), offline.js (PWA), firebase-client.js
│   └── min/                   # Bundles esbuild de production
├── engines/
│   ├── *.wasm                 # math_engine, json_engine, mathix_app (élève), mathix_admin
│   └── rust/                  # Workspace Cargo (math_engine, json_engine, mathix_frontend, shared/wasm_abi)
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
