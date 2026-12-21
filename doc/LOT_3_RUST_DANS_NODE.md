# Lot 3 — Synchronisation Rust dans Node

Le serveur Node utilise par défaut le module [json_engine.wasm](../engines/json_engine.wasm) compilé depuis le même code Rust qu’Axum. Les signatures de [l’interface de synchronisation](../api/_crdt.js) restent synchrones. Le stockage, les accès Firebase et Redis, les sessions et les autorisations restent dans les fonctions Node existantes.

## Périmètre

| Fonction Node | Opération Rust | Usage |
|---|---|---|
| `mergeProgress` | `merge-progress` | Révisions, quiz, exercices, compétences et profil |
| `mergeOverrides` | `merge-overrides` | Publications, suppressions et expiration à 30 jours |
| `mergeSignals` | `merge-signals` | Indicateurs de lecture et de réponse |
| `summarizeStudent` | `summarize-student` | Suivi des élèves et statistiques des chapitres |

Le résumé Rust compte désormais tous les chapitres avant de limiter le détail à 40. Les coordonnées vides à la racine laissent la priorité aux valeurs du profil. L’ordre des chapitres en Rust est celui des clés triées, alors que l’ancien moteur utilisait l’ordre d’insertion. Sur plus de 40 chapitres, la sélection affichée peut donc changer.

Le [chargeur Node](../api/_json-engine.js) instancie le module au premier calcul, réutilise l’instance et libère les tampons après chaque appel. Les erreurs remontent à l’appelant sans nouvelle tentative sur un autre moteur. La validation des identifiants et les utilitaires partagés restent dans [l’interface de synchronisation](../api/_crdt.js).

## Configuration

- `npm start` active Rust/WASM par défaut. Après modification du code Rust, reconstruire avec `npm run build:rust -- --wasm-only`.
- L’ancienne logique JavaScript a été retirée le 21 décembre 2026. Si le module WASM est indisponible, la synchronisation renvoie une erreur. Pour revenir en arrière, redéployer la version précédente depuis Vercel.

Sur `/api/health`, `syncEngine` décrit le moteur sélectionné, sans forcer son initialisation. Seul `remoteEngine: true` active les sessions distantes de l’interface via `/api/engine`. Les deux lectures de santé dans le navigateur appliquent cette règle.

| Serveur | syncEngine | remoteEngine |
|---|---|---|
| Node par défaut | rust-wasm | false |
| Axum | rust-native | true |

## Contrôles reproductibles

- `npm run test:rust` contrôle le workspace natif et les résultats attendus des 31 scénarios JSON.
- `npm run test:parity` exécute les suites de synchronisation sur Node, puis vérifie également le serveur Axum par HTTP. Laisser `MATHIX_TEST_BASE_URL` et `MATHIX_TEST_RUST` non définies pour utiliser les serveurs éphémères.
- `npm run check` vérifie la syntaxe, l’audit, les métadonnées, les tests et la distribution locale.
- Le [test d’intégration](../tests/sync_engine.test.mjs) assemble la fonction avec esbuild et copie uniquement le WASM déclaré dans [vercel.json](../vercel.json) à côté du dossier api. Une écriture fictive vérifie le chargement depuis ce répertoire isolé. Les autres cas couvrent le chargement différé, l’indisponibilité du module, la croissance mémoire, le traitement UTF-8 et les résumés de plus de 40 chapitres.

## Mesures locales

`npm run bench:sync` mesure la médiane de 11 processus neufs par mode sur un quiz à une tentative. Chaque processus effectue ensuite 1 000 fusions. Mesures sur macOS arm64 avec Node 26.13.1, hors lancement du processus, stockage et réseau.

| Moteur | Import de la fonction | Première fusion | Fusion à chaud |
|---|---:|---:|---:|
| Rust/WASM | 9,482 ms | 4,377 ms | 24,111 µs |

Sur cette petite entrée, le passage par WASM coûte plus de temps. Le gain recherché est de partager les règles de fusion. La première fusion inclut la lecture, la compilation et l’instanciation du WASM. Ces mesures ne prédisent pas la latence d’une requête complète.

La fonction de synchronisation assemblée localement comprend 99 180 octets de JavaScript, ancien repli inclus, et 605 863 octets de WASM. Le total estimé atteint 705 043 octets, ou 206 078 octets après compression gzip séparée. Le paquet final et le démarrage sur l’infrastructure Vercel restent à mesurer au lot 4. Aucun déploiement ni accès aux données distantes lors de cette validation.
