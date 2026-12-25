# Mathix — Audit d’architecture, circuits Élève ↔ Admin, pédagogie et feuille de route

> Décembre 2026 · périmètre : `index.html`, `admin/`, `assets/js/`, `api/`, `sw.js`, `engines/rust/*`, `public/data/`.
> Ce document distingue **ce qui a été corrigé dans ce lot** (✅) de **ce qui reste à décider ou à faire** (🔜).

---

## 1. Vue d’ensemble : comment l’application est câblée

```text
                    ┌─────────────────────────── Navigateur ───────────────────────────┐
  index.html ──► host.min.js (wasm-host.js + offline.js)                               │
  admin/     ──►        │  ▲  effets JSON (render, fetch, storage-set, toast…)         │
                        ▼  │                                                            │
                 mathix_app.wasm  /  mathix_admin.wasm  (Rust : routeur, état, vues,    │
                 (json_engine + math_engine liés statiquement)        rendu HTML maud)  │
                        │                                                               │
        localStorage `mathplus:*` ◄──┤ BroadcastChannel `mathplus-sync` (inter-onglets) │
        IndexedDB `mathix-offline` (file d’envoi) ✅      Service Worker `sw.js` ✅      │
                    └───────────────┬──────────────────────────────────┬────────────────┘
                                    │ POST/GET /api/sync               │ GET public/data/**.json
                                    ▼                                  ▼
          Vercel Functions (Node) : _store.js ── L1 RAM ── Redis/KV ── Firestore     CDN statique
```

**Principe :** le JavaScript est un « hôte » mince. Tout l’état, le routage, la notation et le rendu vivent dans le WASM Rust, qui émet des *effets* que l’hôte exécute. Le build Élève (`mathix_app.wasm`) ne contient aucun code Admin (feature Cargo `admin`, vérifiée par `scripts/build.mjs`).

### 1.1 Circuit de publication Studio → Élève (« admin → élève »)

1. L’admin édite un fichier dans le Studio ; `publish_override(path, json)` écrit dans `mathplus:overrides`.
2. L’effet `storage-set` met la clé en file (`pendingNamespaces`) → `POST /api/sync {scope:'admin'}` (250 ms).
3. `mergeAdminSync` écrit `overrides` + `config` dans Redis et le document Firestore `platform/public`, incrémente `pub_rev`.
4. Chaque élève interroge `GET /api/sync?since=<pubRev>` toutes les 20 s (onglet visible) ; si `pubRev` a avancé, l’effet `cloud-sync-apply` remplace ses overrides, et la vue active se recharge.
5. `get_doc(path)` sert l’override s’il existe, sinon le JSON déployé.

### 1.2 Circuit de progression Élève → Admin (« élève → admin »)

1. Chaque action (blanc révélé, quiz, auto-évaluation) met à jour un espace `progress-*` dans `localStorage`.
2. Push différé (2,8 s) vers `/api/sync {scope:'student'}` ; fusion **CRDT** côté serveur (`_crdt.js`, miroir de `json_engine::exercise::op_merge_progress`) : max des pourcentages, union des blancs, historique quiz dédupliqué.
3. Le serveur maintient un **résumé** compact par élève (Redis `students_meta`) que l’admin lit pour le tableau de bord, puis le détail complet à la demande (portfolio, capteurs de pilotage).

### 1.3 Points forts constatés

- Séparation stricte Élève/Admin au niveau binaire, avec contrôle automatique au build.
- Fusion CRDT déterministe de la progression (commutative, idempotente) : deux appareils d’un même élève convergent.
- Persistance à 3 niveaux (RAM → Redis → Firestore) dimensionnée pour le *free tier*.
- 100+ tests Rust (moteur, routage, vues) et tests de corpus Node.

---

## 2. Conflits et incohérences détectés

### 2.1 Studio ↔ Studio : publications écrasées ✅ corrigé

**Avant :** l’espace `overrides` était traité comme un bloc unique en *Last-Writer-Wins* :
- deux postes admin (ou deux onglets) publiant des fichiers **différents** s’écrasaient mutuellement ;
- un *pull* de synchronisation arrivant pendant le délai d’envoi (250 ms) pouvait **effacer une publication locale pas encore envoyée** ;
- une suppression ne pouvait pas se propager si la fusion devenait par clé.

**Après :**
- fusion **par chemin** sur `publishedAt` (`merge_overrides` en Rust, `mergeOverrides` en JS : même sémantique, testée des deux côtés) ;
- suppressions = **tombstones** `{deleted:true, publishedAt}` (purgées après 30 jours côté serveur) ; « Tout annuler » écrit une tombstone par fichier ;
- si le serveur est en retard sur un poste (fusion ≠ réponse serveur), le poste **ré-émet** sa fusion → convergence automatique même en cas de course entre deux fonctions serverless ;
- fusion aussi entre onglets (BroadcastChannel).

### 2.2 Studio ↔ version déployée : dérive silencieuse ✅ détectée

**Problème :** un override est une copie *complète* du fichier. Si le fichier est ensuite corrigé dans le dépôt et redéployé, l’override **masque la correction pour toujours**, sans que personne ne le sache.

**Correctif :** à chaque publication, on enregistre `baseHash` (empreinte FNV-1a du fichier déployé au moment de l’édition). Dans « Publications », la ligne existante de la publication l’indique en clair (« le fichier source déployé a changé depuis cette publication ») quand la version déployée a changé depuis : l’admin peut comparer, republier ou retirer l’override. Aucun élément visuel supplémentaire.

🔜 **Recommandé ensuite :** stocker des *patchs* (JSON Patch RFC 6902) plutôt que des copies complètes, pour rejouer les modifications Studio sur la nouvelle version déployée (fusion à trois voies) ; et un écran « diff base ↔ override » dans le Studio.

### 2.3 Élève ↔ serveur : file d’envoi volatile ✅ corrigé

**Avant :** la file d’envoi n’existait qu’en mémoire. Hors ligne, fermer l’onglet perdait les événements et retardait la synchronisation jusqu’à la prochaine modification.
**Après :** file persistée dans IndexedDB (`mathix-offline/outbox`), rechargée au démarrage, rejouée au retour en ligne et via **Background Sync** par le Service Worker (élèves anonymes).

### 2.4 Sécurité (découvertes de l’audit)

| Gravité | Problème | Statut |
|---|---|---|
| **Critique** | Sans `AUTH_SECRET`, la clé de signature des jetons admin était **dérivée de constantes du dépôt** (`HMAC('mathix-signing-key-v3', hash public)`) → quiconque lit le code pouvait forger un jeton admin. | ✅ clé aléatoire 256 bits persistée (Redis/Firestore) + **rotation automatique** de l’ancienne clé (les admins devront se reconnecter une fois). Définir quand même `AUTH_SECRET` sur Vercel. |
| **Haute** | `/api/sync` acceptait lecture **et écriture** sans jeton pour n’importe quel `studentId`. Or l’identifiant d’un compte téléphone est `st-p-` + SHA-256(numéro) : **dérivable du numéro** → lecture du profil/progression d’un tiers (IDOR). | ✅ sans jeton, seuls les identifiants appareil anonymes aléatoires (`st-` + 64 bits) sont acceptés ; les autres reçoivent 401 (écriture) ou seulement le contenu public (lecture). |
| Moyenne | `/api/store/*` (non utilisé par les clients) permettait des écritures anonymes dans des espaces globaux, et `POST /api/events` laissait n’importe qui remplir le journal admin. | ✅ `/api/store/*` supprimé ; `POST /api/events` réservé à l’admin. |
| Moyenne | Le code admin est un hash SHA-256 **non salé** dans le dépôt (`EXCLUSIVE_ADMIN_SHA256`). Vulnérable à une attaque hors ligne si le code est faible. | 🔜 passer à `ADMIN_PASSCODE_HASH` (scrypt + sel) en variable d’environnement ; idéalement comptes admin nominatifs (Google) + rôles. |
| Info | Le README publiait un code d’accès par défaut. | ✅ retiré. |

### 2.5 Contenu (corpus) — anomalies détectées

| Problème | Statut |
|---|---|
| `1ere-bac-sc-math/olympiad/manifest.json` pointait vers `data/1er-bac-sc-math/…` (coquille) → **404 à l’ouverture des olympiades 1re Bac SM**. | ✅ corrigé |
| `olympiad-index.json` : index orphelin (jamais lu par l’application). | ✅ supprimé |
| Dossiers `*/ds/` (devoirs surveillés) : type de contenu **inexistant** dans l’application (aucune vue ne les lit), dont des index pointant vers des fichiers absents. | ✅ supprimés (parasites) |
| `2eme-bac-sc-math/examen/nat_2024_rattrapage.json` existait sans être indexé (le test `examens_2bac_sc_math` échouait). | ✅ supprimé (orphelin) ; tests verts |
| `public/favicon.svg`, `public/icon-maskable.svg` : référencés par le SW/serveur mais absents du `index.html` et du manifeste. | ✅ supprimés avec leurs références |
| Références `data/…` mortes dans le corpus. | ✅ `npm run audit` échoue désormais si une référence pointe vers un fichier absent (0 aujourd’hui) |
| Le logo de la page de connexion (`/public/assets/aistudio/image_064897e0.png`) et des PDF d’orientation sont dans un dossier **ignoré par git** → image cassée en production. | 🔜 committer ces fichiers (retirer `public/assets/aistudio/` du `.gitignore`) ou changer la source |

---

## 3. PWA et hors ligne

### 3.1 Avant

- Le SW pré-cachait `./data/manifest.json` (chemin **inexistant** : le corpus est sous `public/data/`).
- **Toute navigation** (ex. une fiche statique `/fiches/…` ou la page 404) était enregistrée **à la place de `index.html`** → la coque hors ligne pouvait devenir une fiche.
- Seul le contenu déjà consulté était disponible hors ligne ; les polices Google n’étaient jamais mises en cache ; le numéro de version du cache était manuel ; une mise à jour de l’app **effaçait tout le contenu** mis en cache.

### 3.2 Après ✅

- **Caches séparés** : `mx-shell-<version>` (coque, remplacée à chaque build), `mx-data-v1` (contenu, **conservé entre les versions**), `mx-fonts-v1`, `mx-runtime-v1` (borné à 250 entrées).
- **Version du SW calculée au build** (empreinte des fichiers de la coque) ; paramètres `?v=` des bundles calculés par **empreinte de contenu** (plus de cache-busting manuel, plus de bundle périmé 24 h).
- **Packs hors ligne par classe** : `scripts/offline-packs.mjs` génère `public/data/offline-packs.json` (8 packs, 13,6 Mo au total). Piloté par la boîte **existante** « Application Mathix » des Paramètres (aucun nouvel élément) : « Installer » installe l’app **et** prépare la classe hors ligne ; sans invite d’installation, le même bouton prépare la classe ; une fois installée, la classe choisie est préparée automatiquement ; la progression s’affiche dans le sous-titre de la boîte (FR/AR) ; **mise à jour automatique** d’un pack quand son contenu change (comparaison de versions, Periodic Background Sync sur Android installé).
- Données : réseau avec délai max 3,5 s puis cache (fini l’attente de 12 s en « lie-fi ») ; navigation preload ; polices KaTeX complètes et Google Fonts en cache.
- `navigator.storage.persist()` demandé au téléchargement d’un pack et pour les installations (évite l’éviction iOS/Chrome).
- Écriture `localStorage` **tolérante au quota** (libère les clés reconstructibles) ; notification lors du passage hors ligne ; aide à l’installation sur iPhone (« Partager → Sur l’écran d’accueil »).
- Vérifié en navigateur (Chromium/Playwright) : pack téléchargé, réseau coupé, rechargement, **quiz jamais ouvert en ligne affiché hors connexion**.

### 3.3 🔜 Reste à faire

- Auto-héberger les polices (11 familles Google ≈ 300–500 Ko, requêtes tierces) : en garder 3 (texte, titres, arabe) en `woff2` sous `vendor/fonts/`.
- `public/logo.png` (423 Ko) sert d’icône, de favicon et d’image OG : produire `icon-512.png` optimisé (< 60 Ko), une icône *maskable* dédiée et des captures (`screenshots`) pour l’invite d’installation enrichie.
- Rejouer la file d’envoi des élèves **connectés** depuis le SW (aujourd’hui : au prochain lancement), en stockant un jeton court dédié.

---

## 4. Mesure de la progression et pédagogie

### 4.1 Constat

Les indicateurs actuels sont **monotones** : meilleur score quiz, pourcentage max de fiche, exercices « validés ». Conséquences :
- un chapitre réussi en septembre apparaît « maîtrisé » en mai, même s’il est oublié ;
- la complétion d’une fiche mesure surtout **l’effort** (blancs révélés, défilement), pas la **réussite** ;
- l’auto-évaluation d’exercice (facile/correct/difficile) est déclarative ;
- `summary_composite_pct` suppose 4 exercices par chapitre (`ex_done.max(4)`) et un repli heuristique (`ch*12 + qz*8 + …`) peu interprétable.

### 4.2 Ajouté dans ce lot ✅ : rétention et répétition espacée

Nouveau module `json_engine::retention` (6 tests) — modèle simple et explicable, inspiré de SM-2/FSRS, **sans nouvelle collecte de données** :
- rétention `R = exp(-Δt / S)` ; la stabilité `S` **augmente** après un rappel réussi, d’autant plus que le rappel est espacé (effet d’espacement), et **diminue** après un échec ;
- un quiz compte pleinement, une auto-évaluation à 85 %, une simple relecture à 50 % (*effet de test* > relecture) ;
- statut par chapitre : `solide`, `à consolider`, `à revoir` (R < 80 %), `fragile` (≥ 2 échecs consécutifs).

Intégration :
- **Élève** : pas de nouvel élément ; l’étape « Quiz » existante du chapitre passe à **« Réviser » / « مراجعة »** quand la rétention est basse, et la recommandation existante du chapitre propose « relis la fiche puis refais le quiz » ;
- **Admin** : le badge existant « Maîtrise » porte la rétention estimée en infobulle, et la recommandation existante du portfolio prescrit la révision ; `reviewQueue` dans le portfolio ; opération WASM `retention-plan` (file de révision triée par urgence) réutilisable.

### 4.3 🔜 Recommandations pédagogiques (par impact)

1. **Tracer l’erreur au niveau de la question** : enregistrer `{questionId, correct, tempsMs, distracteurChoisi}` dans l’historique de quiz. Permet : diagnostic des **conceptions erronées** (distracteurs fréquents), file d’erreurs personnalisée, calibration de la difficulté des items (taux de réussite réel vs difficulté annoncée) dans l’onglet « Catalogue & Audit ».
2. **Pratique de récupération entrelacée** : un « Quiz du jour » de 5–8 questions tirées des chapitres `à revoir` (mélange de chapitres > blocs d’un seul chapitre pour le transfert). Le moteur `retention-plan` fournit déjà la file.
3. **Séparer effort et maîtrise** dans le tableau élève : deux jauges distinctes (« travail » vs « réussite récente »). L’effort motive, la maîtrise guide.
4. **Confiance déclarée** avant correction (« sûr / hésitant ») : détecte les élèves sur-confiants (faux positifs) — signal fort pour l’enseignant.
5. **Exemples travaillés → estompage** (*faded examples*) dans les exercices : correction complète, puis étapes à compléter, puis exercice nu (les `\blank{}` existants s’y prêtent).
6. **Objectifs hebdomadaires et feedback enseignant** : l’onglet « Pilotage » fixe déjà un chapitre et une échéance ; y ajouter un objectif mesurable (« rétention ≥ 80 % sur 3 chapitres ») et un message de l’enseignant par élève.
7. **Mesurer l’efficacité** : comparer, par chapitre, le score au premier quiz et au quiz différé (J+7, J+30). C’est la seule mesure honnête de l’apprentissage durable.

---

## 5. Console d’administration (UI, mécanismes, outils)

Onglets : Tableau de bord · Suivi élèves · Notifications · Journal · Studio éditorial · Catalogue & Audit · Publications · Utilisateurs.

| Constat | Recommandation |
|---|---|
| Les KPIs reposent sur des maxima (voir §4). | Ajouter « rétention moyenne de la classe » et « chapitres à revoir » par élève (données déjà calculées par `retention`). |
| « Publications » liste des chemins bruts. | ✅ dérive signalée dans le texte de la ligne. 🔜 regrouper par classe/chapitre, afficher auteur + date + diff. |
| Pas de notion d’auteur ni de rôle : un seul code admin partagé. | Comptes admin nominatifs (Google) + rôles (`editeur`, `enseignant`, `admin`), journal signé par auteur. |
| Le Studio publie directement en production. | Ajouter un état **brouillon → relecture → publié**, et une prévisualisation « vue élève » avant publication (le moteur sait déjà rendre). |
| Pas de verrou d’édition. | Indiquer « en cours d’édition par X » (présence via `/api/sync`), suffisant avec la fusion par clé ajoutée. |
| Suivi élèves = un élève à la fois. | Vue matrice **élèves × chapitres** colorée par rétention (heatmap), export CSV. |

---

## 6. Performance, fluidité, scalabilité

**Constats chiffrés :** `mathix_app.wasm` 1,2 Mo, `mathix_admin.wasm` 1,8 Mo, CSS unique 393 Ko partagé Élève/Admin (inclut `studio.css`), hôte JS 3 300 lignes, 11 familles Google Fonts, sondage `/api/sync` toutes les 20 s par onglet visible (désormais adaptatif, voir ci-dessous).

| Axe | Recommandation |
|---|---|
| Poids initial | Séparer la CSS élève/admin (retirer `studio.css` du bundle élève : −50 Ko), auto-héberger 3 polices, `wasm-opt -Oz` sur les binaires (souvent −15 à −25 %). |
| Rendu | Le WASM renvoie du HTML complet à chaque rendu ; pour les listes longues (examens, problèmes) envisager un rendu partiel (remplacer seulement le panneau) — déjà amorcé avec `dash-panel`. |
| Réseau | ✅ Sondage adaptatif : 20 s si l’utilisateur interagit, 1 min après 2 min d’inactivité, 3 min après 10 min (une écriture en attente part toujours au battement suivant ; retour sur l’onglet = synchronisation immédiate). 🔜 SSE si le nombre d’élèves connectés simultanément dépasse quelques milliers. |
| Serveur | `getAdminClassSensors` / `fsQueryStudentsFull` lisent tous les élèves : pré-agréger par classe dans Redis (`class:<id>:summary`) mis à jour à chaque `mergeStudentSync`. |
| Concurrence | Les écritures `overrides`/`config` font lire-fusionner-écrire sans verrou. La fusion par clé + ré-émission client rend le système convergent ; pour une garantie forte, utiliser une transaction Firestore (`commit` avec `currentDocument.updateTime`). |
| Contenu | Valider tous les JSON au build avec les schémas de `json_engine::schemas` (aujourd’hui à la demande dans l’admin) et échouer en cas de référence morte (cf. §2.5). |

---

## 7. Architecture et organisation du code

### 7.1 Structure cible

```text
engines/rust/
  math_engine/      LaTeX, tkz-tab, équivalence de réponses           (pur, testé)
  json_engine/      schémas, CRDT, pédagogie, rétention, portfolio    (pur, testé)
  mathix_frontend/  routeur + état + vues (feature `admin`)          (WASM)
api/                fonctions Vercel (Node) : auth, sync, media
assets/js/          hôte navigateur : wasm-host (pont), offline (PWA), entree-g (bouton Google)
scripts/            build, build-rust, offline-packs, audit
tests/              tests Node (corpus, fusion overrides)
doc/                audits et plans ; doc/guides/ : guides de création des contenus
```

### 7.2 Décisions à prendre

- ✅ **`engines/rust/mathix_server/`** (serveur Axum hors workspace, ne compilait pas, dupliquait `api/*.js`) et sa copie locale `shared/serde_json` ont été **supprimés** : un seul backend (fonctions Vercel `api/`, servi en local par `server/server.mjs`), donc une seule sémantique CRDT/auth.
- **Règle de sémantique unique** : la fusion CRDT existe en Rust **et** en JS. Toute évolution doit modifier les deux et leurs tests (comme fait pour `merge_overrides`) — ou compiler `json_engine` en WASM côté serveur (déjà utilisé par `server.mjs` pour l’audit).
- **Découper `wasm-host.js`** (3 300 lignes) en modules : `bridge` (appel WASM + effets), `sync`, `auth`, `media`, `lexicon`, `ui-effects`. `offline.js` montre le gabarit.

### 7.3 Workflow recommandé

1. Branches courtes `feat/…`, `fix/…` ; PR avec `npm run check` + `npm run test:rust` en CI (GitHub Actions).
2. Contenu : PR séparées pour `public/data/**`, validées par `npm run audit` (+ références mortes).
3. Studio : réserver les overrides aux corrections urgentes ; reporter régulièrement les overrides stables dans le dépôt (bouton « Exporter vers le dépôt » à prévoir) puis les retirer — c’est le meilleur antidote à la dérive §2.2.

---

## 8. Récapitulatif des changements de ce lot

| Domaine | Fichiers |
|---|---|
| Fusion des publications + tombstones + dérive | `engines/rust/mathix_frontend/src/store.rs`, `sync.rs`, `admin_ops.rs`, `views/admin.rs`, `api/_crdt.js`, `api/_store.js`, `tests/sync_overrides.test.mjs` |
| Sécurité API | `api/_auth.js`, `api/_store.js`, `api/sync.js`, `api/events.js`, suppression de `api/store/`, `server/server.mjs` |
| PWA / hors ligne / synchronisation | `sw.js`, `assets/js/offline.js`, `assets/js/wasm-host.js` (sondage adaptatif), `index.html`, `scripts/offline-packs.mjs`, `scripts/build.mjs` |
| Rétention / répétition espacée | `engines/rust/json_engine/src/retention.rs`, `portfolio.rs`, `lib.rs`, `mathix_frontend/src/views/dashboard.rs`, `views/admin_portfolio.rs` (aucune nouvelle classe CSS) |
| Contenu | `public/data/1ere-bac-sc-math/olympiad/manifest.json` ; suppression des parasites (`*/ds/`, `olympiad-index.json`, `nat_2024_rattrapage.json`, `favicon.svg`, `icon-maskable.svg`) ; contrôle des références mortes dans `scripts/audit.mjs` |
| Nettoyage du code | suppression de `engines/rust/mathix_server/` et `engines/rust/shared/serde_json/` |
| Outillage | `package.json` (`test`, `test:rust`, `build:packs`), suppression de `bun.lock` vide, cache-busting automatique, `dist/` sans doublon `public/fiches` |
