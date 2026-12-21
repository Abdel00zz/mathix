# Mathix — Plan de nettoyage et de migration du backend vers Rust (v2 corrigée)

Révision du 21 décembre 2026 de [PLAN_NETTOYAGE_ET_MIGRATION_RUST.md](PLAN_NETTOYAGE_ET_MIGRATION_RUST.md). Chaque affirmation a été revérifiée dans le dépôt (`main` à `126aa4d`, 146 entrées dans `git status`, 6 commits de retard sur `origin/main` à `4e084ae`). La v1 reste en place comme historique.

**Décision recommandée (inchangée)** — Conserver le serveur Axum, le compléter, comparer ses réponses à Node, puis retirer Node. Garder le moteur élève WASM hors ligne.

## 0. Ce qui change par rapport à la v1

| # | Affirmation de la v1 | Constat vérifié | Conséquence |
|---|---|---|---|
| C1 | Quatre problèmes distincts : 4 classes publiées, 21 redirections cassées, `rewards-meta --check` en échec, test `models.rs` en échec | **Une seule cause** : le répertoire de travail réduit le catalogue (non commité). À `HEAD`, `manifest.json` liste 8 classes et 3 concours ; en local, 4 classes et `concours: []`. `2eme-bac-sc-math.json` a perdu `suites-numeriques` et `structures-algebriques`. Le prérendu a donc supprimé les 21 fiches HTML visées par les redirections | Traiter d’abord la **décision éditoriale D1** (§1). Les réparations en découlent, au lieu de quatre chantiers séparés |
| C2 | « Extraire `pickNudge` depuis `checkAndDispatchNudge` » | `pickNudge` existait (commits `3eb3cfa`, `9a3e1b7`) et a été **supprimé par `126aa4d`**. Le répartiteur actuel ne gère plus priorité, fenêtre testée par minute, report, rappels ignorés, inactivité ni plan périmé | **Restaurer** la fonction depuis `9a3e1b7` et la rebrancher dans `checkAndDispatchNudge`. C’est une régression fonctionnelle, pas un manque de test |
| C3 | Les concours ne sont pas mentionnés | `concours: []` rend les 48 JSON de concours inaccessibles depuis l’interface | Inclus dans D1 |
| C4 | `math_engine.wasm` et `json_engine.wasm` : vérifier les consommateurs externes | Consommateur interne réel : [lib.rs](../engines/rust/mathix_backend/src/lib.rs) (`/api/math-engine`, `/api/json-engine`). `build.mjs` les copie ; `audit.mjs` ne les utilise pas | On peut les retirer de `dist/` public, **mais pas** du paquet de déploiement Rust tant que ces routes existent |
| C5 | Sondes de santé vers les lignes 1626 et 6067 | Deux sondes : [wasm-host.js:946](../assets/js/wasm-host.js#L946) (worker `health-fetch`) et [wasm-host.js:1630-1653](../assets/js/wasm-host.js#L1630-L1653) (délai 1,8 s, `backend === 'rust'` → `/api/engine`). La ligne 6065 n’est qu’un commentaire | Les deux sondes doivent être adaptées ensemble |
| C6 | Le lot 3 commence par la persistance | Le **choix d’hébergement** n’est pas tranché. Le serveur Axum garde en mémoire les sessions moteur, limites de tentatives et révocations (`auth.rs:151-152`, `engine.rs`). Sur des fonctions sans état, ces données se perdent entre instances | Ajouter la **décision D2** avant le lot 3 (§1) |
| C7 | `MATHIX_EPHEMERAL=1` peut encore écrire sur disque | Confirmé : `MediaStore::new` retombait sur `<racine>/.data/media` | **Corrigé** (voir §2) |

## 1. Décisions préalables

### D1 — Catalogue publié (éditorial, bloque les lots 0 et 1)

Le répertoire de travail retire du catalogue : tronc commun, trois classes de collège, trois concours, et deux chapitres de 2e bac SM. Choisir pour chaque groupe :

| Groupe | Option A : publier | Option B : retirer proprement |
|---|---|---|
| Tronc commun (15 fiches + mise à niveau) | Remettre dans `manifest.json`, régénérer les fiches | Rediriger les 16 URL vers l’accueil ou une page « bientôt » (pas vers une fiche inexistante) |
| Mises à niveau 1re/2e bac (4) | Régénérer | Rediriger vers le tableau de bord de la classe |
| `suites-numeriques`, `structures-algebriques` (2e bac SM) | Remettre les chapitres dans `2eme-bac-sc-math.json` | Rediriger, puis régénérer `rewards-meta` |
| Collège (3), concours (3) | Remettre | Garder les fichiers hors catalogue, documenter |

Une fois D1 arrêtée : `npm run build:fiches`, `node scripts/rewards-meta.mjs` (écriture), mise à jour de `vercel.json`, puis contrôle : **0 destination introuvable**.

### D2 — Hébergement : **tranché pour Vercel Hobby (gratuit)**

Contraintes Hobby : pas de serveur qui tourne en permanence (les Daemons ne reçoivent pas de trafic entrant), fonctions de 300 s maximum sur une seule région, 2 Go fixes. Le runtime Rust officiel des fonctions Vercel est en **bêta**. Les services Rust natifs de Vercel Services (bêta) ne peuvent pas utiliser les liaisons entre services. Le plan Hobby est réservé à un **usage personnel non commercial**.

| Option | Verdict sur Hobby |
|---|---|
| Serveur Axum persistant sur Vercel | ❌ Impossible sur Vercel |
| Axum sur un autre hébergeur gratuit | ❌ Deuxième plateforme, mise en veille, origine différente : complexité sans gain |
| Tout réécrire en fonctions Rust (`api/*.rs`) maintenant | ⚠️ Possible, mais runtime en bêta et ~3 600 lignes Firestore/Redis/auth à réécrire pour une API qui attend surtout le réseau |
| **Hybride : fonctions Node + règles métier Rust (WASM)** | ✅ **Retenu** |

**Architecture retenue**

```mermaid
flowchart LR
  A["Navigateur (PWA + mathix_app.wasm)"] --> B["CDN Vercel : fichiers statiques"]
  A --> C["Fonctions Node api/*.js"]
  C --> D["json_engine.wasm : fusions CRDT en Rust"]
  C --> E["Firestore (compte de service)"]
  C -.-> F["Upstash Redis (facultatif)"]
```

- Les fonctions Node restent la porte d’entrée HTTP : elles gèrent déjà Firestore et Redis, et elles partagent déjà la révocation des jetons (`revokeDistributedJti`). Rien n’est gardé en mémoire entre les instances.
- **La logique sensible passe en Rust sans changer d’hébergement** : `api/_crdt.js` délègue les fusions à `json_engine.wasm`, le code qui tourne aussi dans le navigateur. Une seule source de vérité pour les fusions, ce qui fait disparaître les 6 écarts mesurés.
- Le serveur Axum reste l’outil local (`npm run dev:rust`) et le banc de test des contrats HTTP, sans être déployé.
- Stockage : Firestore avec le compte de service (offre gratuite Spark), Redis seulement s’il est déjà relié. Vérifier `/api/health` en production (`persistence`, `firestoreReachable`) avant toute modification.
- **Plus tard, quand le runtime Rust de Vercel sortira de bêta** : migrer une route à la fois en `api/<route>.rs`, en commençant par `health`, puis `events` et `sync`. Les contrats du lot 2 servent de filet de sécurité.

## 2. Lot 0 — Stabiliser la référence

- [x] Exclure `/.data/` dans [.gitignore](../.gitignore) et `.data` dans [.vercelignore](../.vercelignore). Aucun fichier `.data` n’était suivi.
- [x] Mode éphémère : [media.rs](../engines/rust/mathix_backend/src/media.rs) écrit désormais dans `$TMPDIR/mathix-media-<pid>` au lieu du dépôt.
- [x] Test du catalogue séparé en deux dans [models.rs](../engines/rust/mathix_frontend/src/models.rs) : format du manifeste avec un exemple collège, et vérification que **chaque classe publiée** existe et se lit. Plus de nombre de classes ni de chapitre précis codés en dur.
- [ ] Ne jamais remettre le répertoire de travail à zéro. Rapprocher les 6 commits de `origin/main` (notamment `4e084ae`, export de `buildOfflinePacks`) avant les mesures finales.
- [ ] Restaurer `pickNudge` (C2). Les 4 tests de `tests/sw_nudge.test.mjs` décrivent le comportement attendu.
- [ ] `tests/app_update.test.mjs:80` : le faux cache est indexé par URL absolue, le SW appelle `cache.match('/<asset>')`. Normaliser avec `new URL(a, self.registration.scope)` dans le SW, puis vérifier l’attente « première navigation servie depuis le cache ».
- [ ] `server/server.test.mjs` importe `createMathixServer`, `getMimeType`, `resolveStaticPath`, absents de `server.mjs`. Réécrire en tests HTTP sur une URL de base configurable, réutilisables contre Rust au lot 2.
- [ ] `scripts/check-quiz.mjs` sans argument sort en code 2 : parcourir `public/data/**/quiz/*.json` par défaut.
- [ ] Appliquer D1.

**Sortie du lot 0** : `npm test` 56/56, `npm run test:rust` sans échec, 0 redirection cassée, `rewards-meta --check` vert.

## 3. Lot 1 — Nettoyage ciblé

Symboles inutilisés (tous revérifiés) :

| Emplacement | Action |
|---|---|
| `api/_crdt.js:28`, `api/_store.js:14` | Supprimer `PROGRESS_NS` |
| `assets/js/firebase-client.js:51` | Supprimer `authStateCallback` |
| `assets/js/express/jxg-kit.js:76` | Supprimer `estSombre` |
| `assets/js/offline.js:8,113` | Supprimer `studioDraftList` et l’import `idbKeys` ; garder `isValidOpId` |

Scripts :

- [ ] [build.mjs:87](../scripts/build.mjs#L87) : `p.bytes` → `p.totalBytes` (supprime « NaN Mo »). Échouer si un pack obligatoire manque.
- [ ] [audit.mjs:46](../scripts/audit.mjs#L46) : l’expression attend `= [` alors que `sw.js:15` contient `= /* @build-assets */ [` ; elle trouve 0 URL et le contrôle passe à vide. Tolérer un commentaire, **échouer si 0 URL**, ajouter les tests « tableau vide » et « fichier absent ».
- [ ] [build-rust.mjs:57](../scripts/build-rust.mjs#L57) : corriger le commentaire (consommateur réel : `mathix_backend`, voir C4).
- [ ] Étendre `npm run lint` (6 fichiers) à `api/`, `scripts/`, `server/`, `tests/`.
- [ ] Propriétés CSS candidates : vérifier une à une, **sans toucher** aux jetons de l’interface andalouse (`--zellige-*`, `--xp-zellige-tile`) ni aux variables construites dynamiquement. Comparer clair/sombre, FR/AR, mobile/ordinateur.
- [ ] KaTeX : le site doit rester sur `vendor/katex` 0.16.45 (rendu validé). Aligner les scripts sur cette version plutôt que l’inverse, ou valider tout le corpus avant de changer.
- [ ] README, `bun.lock`, `.claude/launch.json`, index des documents : inchangés par rapport à la v1.

**Sortie du lot 1** : mêmes résultats de tests qu’au lot 0, build reproductible (deux exécutions → mêmes empreintes).

## 4. Lot 2 — Comparer Node et Rust

- [ ] Contrats HTTP partagés (issus de `server.test.mjs` réécrit) exécutés contre les deux serveurs : `health`, `auth`, `sync`, `events`, `media`, statiques, redirections.
- [ ] Fusions CRDT : 20 appels rejoués, 14 identiques, **6 écarts** (quiz : `isSubmitted`, `lastActiveAt`, `durationSec` ; exercices : `correctionsViewed`). Créer des exemples JSON communs aux deux langages et trancher le sens de « absent / 0 / false ».
- [ ] `/api/sync` : Node renvoie l’`opId`, Rust non. Tester le rejeu après réponse perdue (compte d’événements et révisions inchangés).
- [ ] Statiques Rust ([http_static.rs](../engines/rust/mathix_backend/src/http_static.rs)) : ajouter la résolution `.html` comme Node, et **autoriser `mathix_app.wasm` / `mathix_admin.wasm`** (aujourd’hui tout `*.wasm` répond 404, ligne 109), sinon le démarrage hors ligne échoue si Rust sert les pages.

## 5. Lot 3 — Rust dans les fonctions Node (Hobby)

- [ ] Exposer les fusions de `json_engine` pour Node (`wasm-bindgen --target nodejs` ou chargement direct du `.wasm`), puis faire de `api/_crdt.js` une fine couche qui appelle le WASM. Garder la signature actuelle pour que `_store.js` et les trois suites `sync_*` ne changent pas.
- [ ] Ajouter `json_engine.wasm` aux fichiers de la fonction (`functions."api/**/*.js".includeFiles` dans `vercel.json`) : `.vercelignore` exclut aujourd’hui `engines/rust`, pas `engines/*.wasm`, à vérifier dans un déploiement de préproduction.
- [ ] Mesurer le démarrage à froid (chargement WASM) et la taille de la fonction. Repli : garder l’ancien JS derrière une variable d’environnement pendant la validation.
- [ ] Découpler « langage du backend » et « moteur distant » dans `/api/health` (ex. `remoteEngine: false`) et dans les deux sondes de `wasm-host.js`, pour préparer la migration route par route.
- [ ] Ne pas porter vers Axum l’adaptateur Firestore ni l’authentification Firebase : sans déploiement Axum, ce travail n’aurait aucun usage.

## 6. Lots 4 et 5 — Bascule et retrait

- **Lot 4 (Hobby)** : préproduction Vercel avec données fictives, fusions Rust activées, parcours élève et Studio complets, rejeu de la file hors ligne. Retour arrière = variable d’environnement vers l’ancien JS, puis redéploiement.
- **Lot 5** : retirer l’ancien code de fusion JS une fois la période de validation terminée (mise à jour PWA, reprise hors ligne et renouvellement de session couverts). `server/server.mjs` reste comme serveur local tant que `npm start` l’utilise. Le retrait complet de Node côté API n’intervient qu’avec la migration route par route en `api/*.rs`, une fois le runtime Rust stable.

## 7. État après cette révision

| Contrôle | Avant | Maintenant |
|---|---|---|
| `npm test` | 51/56 | 51/56 (C2 et `app_update` à traiter au lot 0) |
| `npm run test:rust` | 1 échec (`models.rs`) | Test scindé, corrigé |
| `.data/` | Non exclu | Exclu de Git et de Vercel |
| Mode éphémère Rust | Écrit dans le dépôt | Écrit dans un dossier temporaire |
| Redirections | 21/65 introuvables | Inchangé, dépend de D1 |
