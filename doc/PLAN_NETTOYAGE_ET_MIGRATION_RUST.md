# Mathix — Plan de nettoyage et de migration du backend vers Rust

**Décision recommandée** — Conserver le serveur Axum existant, compléter ses fonctions cloud et vérifier ses réponses avant de retirer les dix fichiers Node du serveur. Garder le moteur élève WebAssembly disponible hors ligne. Le premier nettoyage peut déjà retirer quatre symboles inutilisés dans cinq fichiers.

Audit local du 21 décembre 2026, sur `main` à `126aa4d` avec les changements de travail présents. Les cases indiquent les travaux à faire. Les résultats des essais en copie figurent ci-dessous.

## 1. Ordre des travaux

| Lot | Travail | Condition pour passer au lot suivant |
|---|---|---|
| 0 · Préserver | Isoler les changements en cours, protéger les données, fixer le catalogue publié et rendre les tests fiables | État de référence reproductible, catalogue validé, tests de régression actifs |
| 1 · Nettoyer | Retirer les quatre symboles, vérifier les styles, simplifier les scripts de construction et la distribution | Aucun nouvel échec, mêmes parcours élève et Studio, fichiers générés reproductibles |
| 2 · Comparer | Tester les réponses HTTP et les fusions Node/Rust avec les mêmes données fictives | Chaque différence observée est corrigée ou couverte par une règle explicite |
| 3 · Compléter Rust | Ajouter la persistance partagée et l’identité Firebase, vérifier les médias, la synchronisation et la PWA | Redémarrage, perte de réseau, reprise et changement d’instance testés |
| 4 · Basculer | Déployer Rust en préproduction, comparer les lectures, transférer les écritures puis changer les commandes locales | Restauration répétée avec succès, aucun écart de données inexpliqué |
| 5 · Retirer Node | Supprimer les anciens points d’entrée et leurs dépendances internes, mettre à jour les tests et les guides | Aucune route serveur ne dépend de Node, compilation et exploitation autonomes du serveur Rust |

Les lots 1 et 2 peuvent avancer séparément. Publier chaque lot dans un changement réversible. Ne pas mélanger une migration de données, une correction éditoriale et une suppression de code.

## 2. Ce que contient le dépôt

- **1 394 fichiers présents** au début de l’audit, dont 64 fichiers Rust dans cinq paquets Cargo. Décompte sur les fichiers suivis et non suivis hors exclusions Git, sans les fichiers déjà supprimés localement.
- **10 fichiers serveur JavaScript, 4 287 lignes** avec commentaires et lignes vides. Les neuf fichiers de `api/` sont tous accessibles depuis [server/server.mjs](../server/server.mjs) selon le graphe esbuild. Aucun module complet de cette API ne peut partir immédiatement.
- **17 modules applicatifs dans `assets/js/`** atteints depuis les trois entrées du build. Les 15 feuilles CSS figurent dans `CSS_ORDER`. Les 57 modules de figures sous `public/data/` ont tous une référence dans les fiches HTML. Les chemins des figures sont aussi construits par [express.rs](../engines/rust/mathix_frontend/src/views/express.rs).
- **Trois groupes de doublons binaires exacts** dans les contenus, pour seulement 4 764 octets redondants. Ils concernent le quiz de calcul trigonométrique, le manifeste de mise à niveau et la fiche de mise à niveau. Préserver les chemins propres à chaque classe, utilisés par les manifestes et la progression.

### Les deux circuits de démarrage

| Point d’entrée | Comportement observé dans le code |
|---|---|
| `npm start`, `npm run dev`, configuration locale `mathix` | Serveur Node, cinq routes API, fichiers statiques et WASM |
| [vercel.json](../vercel.json) et [.vercelignore](../.vercelignore) | Construction de `dist/` par Node, fonctions `api/**/*.js`, sources Rust et dossier `server/` exclus de l’envoi |
| `npm run dev:rust` | Binaire `mathix-server`, cinq routes équivalentes et trois routes supplémentaires pour les moteurs |
| [wasm-host.js](../assets/js/wasm-host.js) vers les lignes 1626 et 6067 | Lance le chargement WASM et sonde `/api/health`. La valeur `backend: "rust"` déclenche les appels à `/api/engine`. Si la sonde échoue ou dépasse 1,8 s, le navigateur attend le WASM |

**Conséquence pour la bascule** — Changer uniquement la réponse de santé modifie aussi le fonctionnement de l’interface. Le serveur statique Rust refuse les fichiers WASM, tandis que les pages et le service worker les demandent. Un démarrage hors ligne après une première visite uniquement servie par Rust doit être démontré avant le retrait du circuit actuel.

## 3. Lot 0 — Stabiliser la référence

- [ ] Préserver les 112 modifications, 21 suppressions et 12 ajouts non suivis observés au départ. La branche locale avait un commit propre et six commits de retard sur la référence locale `origin/main` à `4e084ae`. Comparer en particulier `server/server.mjs`, `scripts/build.mjs`, les pages et le service worker. Refaire les mesures après rapprochement des versions. Ne pas remettre le répertoire de travail à zéro.
- [ ] Exclure `/.data/` de Git et des envois Vercel. Le serveur Rust y place par défaut `mathix-store.json` et les deux serveurs peuvent écrire dans `.data/media/`. Prévoir un répertoire réservé aux essais. Même avec `MATHIX_EPHEMERAL=1`, le magasin de médias Rust peut encore écrire sur disque. Ne jamais classer ce dossier comme cache de compilation.
- [ ] Confirmer les **quatre classes publiées** dans [manifest.json](../public/data/manifest.json). Huit fichiers de classes existent. Le README et le test [models.rs](../engines/rust/mathix_frontend/src/models.rs#L324) attendent huit classes dont le collège. Séparer le test de lecture du format, avec un exemple collège, du test du catalogue effectivement publié. Conserver les classes hors catalogue tant que leur sort éditorial reste ouvert.
- [ ] Réparer les **21 destinations introuvables sur 65 redirections**. Vérification locale par recherche du fichier cible exact et de sa variante `.html` sous `public/`. Les 21 correspondent aux fiches supprimées localement, dont 15 du tronc commun, quatre mises à niveau du bac, les suites numériques et les structures algébriques de 2e bac sciences maths. Pour chaque URL, restaurer la source puis régénérer, ou désigner un successeur pertinent. Vérifier aussi les 44 autres URL en préproduction avec `cleanUrls: false`. Le serveur Node essaie l’extension `.html`, le résolveur Rust actuel ne le fait pas.
- [ ] Vérifier les anciens liens, le sitemap et les téléchargements hors ligne ensemble. Sur 993 JSON, 182 sont absents des listes communes et obligatoires des packs. Ce groupe comprend 118 fichiers du tronc commun, 48 de concours, 9 d’orientation, 4 fichiers de classes et 3 fichiers globaux. L’absence dans un pack ne prouve pas l’inutilité d’un fichier.

### État des contrôles avant migration

Essais locaux sur copie isolée, Node 26.13.1 et Cargo 1.100.1. Les constructions ont pu réécrire les fichiers de la copie sans toucher aux fichiers de travail.

| Contrôle | Résultat | Suite à donner |
|---|---|---|
| `npm test` | 51 réussites sur 56 | Quatre tests appellent `pickNudge`, absent de [sw.js](../sw.js). Extraire la sélection pure depuis `checkAndDispatchNudge` et vérifier les règles de priorité, report, délais et rappels ignorés |
| Mise à jour PWA | Cinquième échec, [app_update.test.mjs](../tests/app_update.test.mjs#L80) | Le faux cache contient des URL absolues et reçoit des chemins relatifs. Normaliser les URL avec la portée du SW, puis vérifier l’attente « première navigation en cache » face au traitement actuel qui privilégie le réseau |
| Tests hors du glob npm | Quatre tests de `assets/js/help-colophon.test.mjs` passent. `server/server.test.mjs` échoue au chargement | Les trois exports attendus du serveur ont disparu. Transformer les scénarios HTTP en tests sur une URL de base configurable. Conserver les cas de cache, d’icônes, de redirection et de séparation des espaces |
| `npm run test:rust` | 209 réussites, un échec, un test ignoré avant l’arrêt. Les trois tests du backend passent | Corriger le contrat des classes. Ajouter des tests HTTP, car les tests actuels exercent surtout les fonctions internes |
| Cargo, tous paquets, cibles et fonctionnalités de la plateforme locale | `cargo check` réussit sans avertissement. Les quatre WASM recompilés sont identiques aux fichiers présents | Contrôler aussi les variantes élève et admin séparément. Clippy indisponible sur cette installation, à ajouter en intégration continue |
| `npm run audit` et `npm run check:exercises` | 125 avertissements de qualité. 645 fichiers d’exercices, zéro erreur et 213 avertissements | Traiter le contenu séparément. L’audit des URLs du SW est actuellement inopérant, voir lot 1 |
| Vérificateur de quiz | 78 fichiers sans erreur bloquante avec chemins explicites. Sans argument, la commande npm retourne 2 | Permettre le parcours automatique du corpus si aucun chemin n’est fourni |
| `npm run build:vercel` et `npm run build:fiches` | 1 220 fichiers, 30,04 Mio. Les 42 fiches, leur index, le script d’hydratation et le sitemap sont reproductibles | Tester le résultat assemblé. Un build réussi ne vérifie ni les redirections ni le fonctionnement cloud |

## 4. Lot 1 — Nettoyage ciblé

### Premier correctif proposé

| Emplacement avant modification | Action | Justification |
|---|---|---|
| `api/_crdt.js:28` et `api/_store.js:14` | Supprimer `PROGRESS_NS` et son import | Import sans lecture. Garder `STUDENT_NS`, `ADMIN_WRITE_NS` et les validations |
| `assets/js/firebase-client.js:51` | Retirer `authStateCallback` | Variable initialisée et jamais lue |
| `assets/js/express/jxg-kit.js:76` | Retirer `estSombre` | Fonction constante sans appel |
| `assets/js/offline.js:113–129` | Retirer `studioDraftList` et l’import `idbKeys` | Aucun appel trouvé. Conserver sauvegarde, chargement et effacement des brouillons |

Le correctif facultatif `mathix-nettoyage-cible.patch` a été essayé en copie. Les 23 tests ciblés passent, les cinq échecs de la suite npm restent les mêmes, les cinq gestionnaires API se chargent et le build réussit. Les deux bundles JavaScript minifiés changent d’empreinte. Les régénérer avec les pages et le SW lors de l’intégration. Les quatre symboles étaient déjà éliminés par esbuild dans les graphes étudiés. Le bénéfice est la lisibilité des sources.

**À conserver** — `isValidOpId` est utilisé par les tests de la file hors ligne. Aligner sa règle avec celle de `api/sync.js` puis avec Rust. Les noms historiques `mathplus:*` sont des clés de données utilisateur. Toute modification exige une migration testée.

### Styles et ressources

- [ ] Examiner les 31 propriétés CSS sur 310 sans lecture littérale détectée par `var(...)` ni autre référence textuelle dans les sources examinées. Contrôler les accès calculés et les variantes avant suppression.
  - `tokens.css` — `--ctl-btn-h`, `--ctl-icon`, `--ctl-primary-h`, `--dark`, `--engrave-shadow`, `--exo-max`, `--pl-cyan`, `--pl-cyan-ink`, `--pl-cyan-on`, `--pl-lemon`, `--pl-lemon-ink`, `--pl-mint`, `--pl-mint-ink`, `--pl-on`, `--pl-sky-ink`, `--pl-wash`, `--point`, `--point-bord`, `--sal`, `--sar`, `--sculpt-plaque-shadow`, `--sess-n`, `--sess-r`, `--wide-max`, `--z-modal`.
  - `base.css` — `--marge`, `--sheet-bg`. `dashboard.css` — `--d-ease`. `lesson.css` — `--sy-green`, `--sy-green-bg`. `express.css` — `--indigo`.
- [ ] Comparer avant et après sur mobile et ordinateur, en thèmes clair et sombre, en français et arabe, avec le Studio, les quiz, les figures, l’impression et les dialogues. Ne pas supprimer de classe sur la seule base d’une recherche HTML, car Rust et JavaScript construisent des sélecteurs.
- [ ] Tester l’exclusion de `math_engine.wasm` et `json_engine.wasm` de **la distribution publique uniquement**. Sans ces deux fichiers, l’audit et le build réussissent en copie, avec 1 218 fichiers et 29,18 Mio, soit 0,85 Mio de moins environ. Vérifier les consommateurs externes avant de retirer les copies de `scripts/build.mjs`. Conserver les paquets Rust, la cible de compilation et les binaires nécessaires aux comparaisons. Garder `mathix_app.wasm` et `mathix_admin.wasm`.
- [ ] Les répertoires ignorés `engines/rust/target/`, `dist/` et `node_modules/` occupaient environ 267, 32 et 96 Mio. Ce sont des sorties ou dépendances locales régénérables. Leur éventuel nettoyage ne réduit pas le dépôt Git. Conserver les fichiers verrouillant les versions pendant la migration.

### Inventaire des 14 scripts

| Fichiers dans `scripts/` | Traitement |
|---|---|
| `build.mjs`, `offline-packs.mjs` | Garder. Lire `p.totalBytes` au lieu de `p.bytes` pour supprimer le « NaN Mo » du bilan. Faire échouer le build si un pack obligatoire manque. Vérifier le résultat après génération |
| `build-rust.mjs` | Garder pour la compilation des variantes et le prérendu. Corriger le commentaire qui attribue à `audit.mjs` l’utilisation des deux WASM autonomes. Prévoir une option pour les produire seulement lors des tests qui les utilisent |
| `audit.mjs` | Corriger l’extraction de `SHELL_URLS`. L’expression actuelle attend le crochet immédiatement après le signe égal, alors que le marqueur `/* @build-assets */` les sépare. Elle retourne zéro URL. Lecture indépendante des marqueurs effectuée sur les 39 entrées, toutes présentes. Ajouter un test avec tableau vide et un autre avec fichier absent. Vérifier aussi dans `dist/` |
| `check-exercises.mjs`, `check-quiz.mjs`, `lib/tex.mjs` | Garder ensemble. Le module partagé lit les macros Rust. Aligner KaTeX 0.19.1 utilisé par les scripts et privilégié par Rust avec la version 0.16.45 du dossier `vendor/` utilisée par le site. Valider les formules avant de retenir une seule version |
| `express-import.mjs`, `lib/mini-html.mjs` | Conserver l’import HTML et son parseur. Ajouter un petit exemple d’entrée et le JSON attendu, puis documenter la commande dans le guide éditorial |
| `legacy-to-express.mjs` | Conserver en outil de migration manuel. Le mode `--tout` a trouvé 34 fiches à traiter et 13 figures non reprises. Compléter les figures et comparer les rendus avant tout passage en écriture. Retirer seulement quand les anciens imports et les guides ne le requièrent plus |
| `normalize-difficulty.mjs` | Le mode `--check` n’identifie aucun changement sur cette copie. Conserver le contrôle des nouveaux contenus. Séparer la réécriture de masse du contrôle courant |
| `rewards-meta.mjs` | `--check` échoue. La comparaison en mémoire localise l’écart dans `2eme-bac-sc-math`, chapitres `suites-numeriques` et `structures-algebriques`, encore présents dans les métadonnées. Les 95 épreuves sont inchangées. Établir quels chapitres publier avant régénération. Le générateur parcourt les huit fichiers de classes |
| `hash-admin-passcode.mjs` | Garder comme outil d’exploitation pendant la transition. Si les outils d’administration doivent eux aussi passer en Rust, proposer une commande Cargo utilisant le module d’authentification existant. Vérifier la compatibilité sur comptes fictifs, puis changer le guide de configuration |
| `build-icons.py` | Garder avec `icone.png`. Documenter Pillow et NumPy, vérifier la reproduction des écrans sombres locaux et des icônes PWA avant remplacement |

### Commandes et documentation

- [ ] Distinguer clairement `npm run build`, qui ne vérifie aujourd’hui que la syntaxe de `server/server.mjs`, de la construction des bundles et du build Vercel. Étendre le contrôle syntaxique à tous les modules internes, scripts et tests. Le `lint` actuel couvre six fichiers.
- [ ] Mettre à jour [README.md](../README.md) pour les commandes réelles, les quatre WASM, les chemins de bundles, le serveur Rust, les modes de stockage et le catalogue validé. Tester `?dev=1` avec l’import nu `idb-keyval` de `offline.js` et la résolution du navigateur. Le build de production ne copie pas les sources dans `dist/`.
- [ ] Choisir un gestionnaire de dépendances après vérification de la chaîne de déploiement. Les commandes du projet utilisent npm. Garder `package-lock.json` et `engines/rust/Cargo.lock`. Retirer `bun.lock` seulement si aucune construction n’utilise Bun. Vérifier séparément `skills-lock.json` avec les responsables de l’outillage.
- [ ] Dans `.claude/launch.json`, isoler le chemin temporaire absolu de `ref-express` dans une configuration personnelle après rapprochement des modifications locales. Prévoir le lancement de Rust pour la configuration partagée.
- [ ] Conserver les anciennes revues comme historique daté. Signaler les recommandations dépassées dans un index des documents et maintenir un seul guide de déploiement à jour.

## 5. Lots 2 et 3 — Matrice de migration du serveur

Les chemins Rust de cette table partent de [mathix_backend/src](../engines/rust/mathix_backend/src/). Les lignes des gestionnaires correspondent à la version auditée. Les lignes de JavaScript indiquent le volume actuel, pas une estimation du volume à réécrire.

| Fichier Node | Lignes | Équivalent Rust en place | Travail restant avant retrait |
|---|---:|---|---|
| `server/server.mjs` | 263 | `main.rs`, `lib.rs:74`, `http_static.rs` | Décider qui sert les fichiers, tester `/admin`, `/fiches`, favicon, cache, MIME, redirections et accès hors ligne |
| `api/health.js` | 18 | `lib.rs:126` | Distinguer disponibilité du stockage, langage du backend et capacité du moteur distant. Vérifier GET, HEAD et réponse indisponible, dont le statut 503 de Node |
| `api/events.js` | 44 | `lib.rs:994`, `store.rs` | Vérifier GET et POST admin, limite de 120 événements lus, ordre, acteur, journal persistant et absence de doublons au rejeu |
| `api/auth.js` | 178 | `lib.rs:248`, `auth.rs` | Comparer GET, POST, DELETE, inscription téléphone, connexion, renouvellement admin, expiration et déconnexion. Conserver la compatibilité des sessions ou annoncer une reconnexion |
| `api/_auth.js` | 493 | `auth.rs`, `store.rs` | Valider les comptes existants sur jeux fictifs. Prévoir un partage de la révocation entre instances et une politique cohérente pour les limites de tentatives. Les états Rust correspondants résident en mémoire |
| `api/_firebase.js` | 517 | Pas d’adaptateur cloud équivalent repéré | Ajouter la vérification d’identité Firebase via une bibliothèque maintenue, le client Firestore et la conversion de documents. Couvrir comptes Google, données publiques, étudiants, administration et médias |
| `api/_store.js` | 1 611 | `store.rs` avec modes disque ou mémoire | Séparer stockage du domaine. Implémenter les services réellement utilisés parmi Firestore et Redis/Upstash. Préserver comptes, révisions, publications, historiques, événements et résumés. Rendre les erreurs de lecture et d’écriture visibles |
| `api/_crdt.js` | 559 | [exercise.rs](../engines/rust/json_engine/src/exercise.rs) et [pedagogy.rs](../engines/rust/json_engine/src/pedagogy.rs) | Réconcilier les six divergences mesurées. Conserver la fusion des cinq espaces élève, les publications et les marqueurs de suppression pendant 30 jours |
| `api/sync.js` | 205 | `lib.rs:659`, `store.rs` | Gérer `X-Firebase-Token` en plus des comptes téléphone et appareils anonymes. Préserver `opId`, `since`, `stSince`, `sincePub`, `reset`, détails, capteurs et opérations admin. Vérifier le rejeu d’une écriture après coupure |
| `api/media.js` | 399 | `lib.rs:1055`, `media.rs` | Conserver les identifiants, les URL et les métadonnées des médias existants. Ajouter la lecture et l’écriture partagées si actives. Tester liste, lecture binaire, envoi à la limite de 720 Kio, refus au-delà et suppression sur données fictives |

### Résultats de comparaison des fusions

Un adaptateur temporaire a rejoué les appels à `mergeProgress` et `mergeOverrides` des trois suites `tests/sync_*.test.mjs` contre `api/_crdt.js` et le WASM recompilé depuis `json_engine`. Les objets ont été comparés après sérialisation JSON, sans tenir compte de l’ordre des propriétés. Le serveur Rust emploie les mêmes fonctions dans `store.rs`. Cette comparaison porte sur les opérations de fusion, sans transport HTTP ni stockage cloud.

| Opération | Appels | Identiques | Écarts à trancher |
|---|---:|---:|---|
| Publications Studio | 8 | 8 | Aucun sur ces exemples |
| Progression de révision | 2 | 2 | L’appel direct à `mergeSignals` reste à porter en test Rust indépendant |
| Progression de quiz | 4 | 0 | Rust ajoute `isSubmitted: true` si un historique existe. Sur l’ancien format, il complète aussi `lastActiveAt` et `durationSec` à zéro |
| Exercices et épreuves | 6 | 4 | Dans deux fusions d’auto-évaluation, Rust ajoute `correctionsViewed: false` là où le champ est absent en JS |
| **Total** | **20** | **14** | **6 réponses différentes malgré les assertions existantes satisfaites** |

- [ ] Extraire les entrées et résultats attendus en exemples JSON communs aux deux langages. Inclure les deux sens de fusion, la répétition d’une opération, les champs absents ou nuls, la progression générale et le profil. Vérifier que l’absence d’un champ, zéro et faux ont bien le même sens avant de les normaliser.
- [ ] Faire du cas « quiz partiellement répondu avec historique » un test explicite de reprise. Vérifier l’état de soumission dans l’interface et les statistiques. Pour les exercices, distinguer une correction jamais consultée d’un historique sans information.
- [ ] Tester la file hors ligne avec une réponse perdue après une écriture réussie. Node renvoie un `opId` reconnu et le gestionnaire Rust actuel ne le reprend pas. Le simple renvoi de cet identifiant ne garantit pas une écriture unique. Vérifier le nombre d’événements et les révisions après répétition.
- [ ] Faire évoluer les trois suites de synchronisation avant de retirer `api/_crdt.js`, qu’elles importent directement. Garder les comportements vérifiés même si les tests changent de langage.

### Architecture cible recommandée

1. **Garder la PWA et les ressources statiques sur leur circuit actuel** pendant la migration. Acheminer les appels `/api/*` vers le service Rust sous la même origine. Prévoir un paramètre explicite de capacité du moteur natif et un choix indépendant du moteur côté navigateur. L’ancien client assimile déjà `backend: "rust"` à un moteur distant. Déployer d’abord un client compatible et tester les clients conservés en cache.
2. **Découper le backend par responsabilité.** Extraire progressivement les gestionnaires de `lib.rs` vers des modules HTTP. Garder les règles de fusion dans `json_engine`. Ajouter des interfaces de stockage par domaine et réutiliser le mode local pour les tests. En production, vérifier la configuration effectivement utilisée avant de développer chaque connecteur. L’absence d’un service nécessaire doit produire une erreur visible.
3. **Coordonner les écritures du navigateur.** [firebase-client.js](../assets/js/firebase-client.js) accède directement à Firestore. Inventorier les lectures, les écritures et les mécanismes de repli. Désigner un circuit d’écriture par type de donnée, protéger le rejeu hors ligne et conserver la connexion Google côté navigateur. Garder `firestore.rules`, les index et la configuration tant que ces accès existent.
4. **Traiter les sessions du moteur.** [engine.rs](../engines/rust/mathix_backend/src/engine.rs) conserve les sessions dans un processus. Si le mode distant est activé, tester le changement d’instance et la reconstruction de session après redémarrage sans perdre le travail. Les routes `/api/json-engine` et `/api/math-engine` n’ont pas de consommateur applicatif direct identifié. Vérifier les usages externes et documenter leur maintien ou leur retrait séparément.
5. **Conserver les composants du navigateur.** Les 6 236 lignes de `wasm-host.js` couvrent notamment DOM, réseau, stockage, impression et notifications. Les séparer en modules au fil des tests. Garder aussi le service worker, les modules JS de figures et le worklet. Un backend Rust reste compatible avec ces composants et avec des outils de construction Node et Python.

## 6. Lots 4 et 5 — Bascule, retour arrière et suppression

### Avant de changer le trafic

- [ ] Déployer en préproduction avec des données fictives. Vérifier les cinq routes, les erreurs attendues, les formats JSON et en-têtes, les cookies, le renouvellement de session, les données après redémarrage et le fonctionnement avec deux instances.
- [ ] Exécuter un parcours élève complet avec un appareil anonyme, un compte téléphone et un compte Google de test. Couvrir quiz, fiche, exercice, coupure réseau, redémarrage hors ligne, envoi différé puis lecture sur un second appareil. Vérifier aussi le changement d’utilisateur sur le même appareil.
- [ ] Côté Studio, sauvegarder puis restaurer un brouillon, publier une fiche, ajouter une image, contrôler sa visibilité élève et retirer la publication. Vérifier la persistance du journal, les listes d’élèves et les statistiques de classe.
- [ ] Conserver le stockage actuel si possible. En cas de changement, prendre un instantané, tester sa restauration en environnement isolé et répéter l’import. Comparer les identifiants et volumes de chaque collection, les révisions par élève et publication, les références de médias et leurs empreintes. Prévoir le rattrapage des écritures reçues pendant la copie.
- [ ] Comparer les lectures sur un échantillon contrôlé sans dupliquer de publication, de notification ou d’écriture. Basculer d’abord la santé sans changer le moteur du client, puis les lectures compatibles, enfin les écritures par groupe cohérent. Ne laisser qu’un seul serveur responsable d’une même écriture.

### Retour arrière

1. Garder la version Node précédente déployable et les formats de stockage compatibles pendant toute la validation. Enregistrer les valeurs de référence des erreurs, délais, révisions et tailles des files d’attente.
2. En cas de perte de progression, d’écart de droits, de publication manquante, de file bloquée ou de démarrage hors ligne impossible, arrêter l’élargissement de la bascule. Suspendre les écritures concernées si les stockages divergent.
3. Réconcilier les écritures acceptées depuis l’instantané, puis rediriger les routes vers la version précédente. Ne pas restaurer aveuglément une sauvegarde plus ancienne. Vérifier une lecture élève, une publication Studio, un média et le rejeu de la file avant de rouvrir les écritures.

### Retrait définitif dans un changement séparé

- [ ] Faire démarrer `mathix-server` par les commandes locales et de production choisies. Conserver temporairement un démarrage Node explicite pour la comparaison. Mettre à jour les contrôles npm et la configuration de lancement.
- [ ] Retirer les fonctions JavaScript de la configuration Vercel après vérification du routage vers Rust. Si Rust est compilé par une chaîne distincte, y fournir les sources Cargo et les ressources nécessaires au moteur, actuellement exclues de l’envoi statique.
- [ ] Après une période couvrant mise à jour PWA, reprise hors ligne et renouvellement de session, retirer `server/server.mjs` et les cinq gestionnaires `api/{auth,sync,events,media,health}.js`. Retirer ensuite `api/{_auth,_store,_firebase,_crdt}.js` quand aucun test ni outil ne les importe. Remplacer le test du serveur local par les contrats HTTP partagés.
- [ ] Rechercher les anciennes références dans les commandes, les guides actifs, le déploiement, les tests et les configurations locales. Construire depuis une copie propre et vérifier le serveur Rust sans Node au démarrage. Vérifier séparément le build du site et les outils éditoriaux.

## 7. Commandes de contrôle à conserver

Depuis une copie de travail isolée avec les dépendances installées, exécuter les contrôles séparément pour qu’un échec ne masque pas les suivants. Prévoir une cible Cargo dédiée à cette copie.

```sh
export CARGO_TARGET_DIR="$PWD/engines/rust/target"
npm run lint
npm test
node --test 'server/*.test.mjs' 'assets/js/*.test.mjs'
cargo check --locked --manifest-path engines/rust/Cargo.toml --workspace --all-targets --all-features
npm run test:backend
npm run test:rust
npm run audit
npm run check:exercises
find public/data -type f -path '*/quiz/*.json' -exec node scripts/check-quiz.mjs {} +
node scripts/normalize-difficulty.mjs --check
node scripts/rewards-meta.mjs --check
node scripts/legacy-to-express.mjs --tout
```

Ces commandes supplémentaires réécrivent les artefacts de la copie. Contrôler les différences après la première exécution puis recommencer pour détecter les sorties instables.

```sh
npm run build:rust
npm run build:vercel
npm run audit
```

**Critère final** — Le backend sert les cinq contrats applicatifs depuis Rust, les anciens clients peuvent reprendre leur travail, les données persistent après redémarrage, les contrôles automatisés passent et chaque fichier retiré a perdu ses consommateurs. Les tests navigateur, la configuration cloud réellement déployée, les consommateurs extérieurs et une restauration réelle restent à vérifier. Aucun accès aux données de production ni changement de déploiement n’a été effectué dans cet audit.
