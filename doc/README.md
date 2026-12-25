# Mathix — Suivi du nettoyage local

**21 décembre 2026 · Lots 0 et 1** — Le catalogue actif contient quatre classes de bac et 54 chapitres, sans concours. Les données hors catalogue restent disponibles dans les sources. Le retrait d’une entrée du manifeste ne rend pas ses fichiers privés.

## Résultats locaux des lots 0 et 1

| Contrôle | Résultat |
|---|---|
| `npm run check` | 59 fichiers contrôlés pour la syntaxe, 65 tests réussis, audit et construction réussis |
| `npm run test:rust` | 211 réussites, un test ignoré, aucun échec |
| `npm run build:fiches` | 42 fiches, index, script d’hydratation et sitemap |
| `node scripts/rewards-meta.mjs --check` | Métadonnées à jour après retrait des deux chapitres du catalogue de 2e bac SM |
| `npm run check:quiz` et `npm run check:exercises` | 78 quiz et 645 fichiers d’exercices contrôlés avec KaTeX 0.16.45, aucune erreur bloquante |
| `npm run build:vercel` | Deux exécutions avec les mêmes empreintes SHA-256 pour les 1 220 fichiers de `dist/`. Les trois fichiers locaux AI Studio restent hors distribution |
| Service worker | 39 ressources contrôlées, quatre packs. Vérification des mises à jour avec index périmé, ressources manquantes et première navigation après préparation |
| Liens des fiches | 86 règles testées sur Node avec et sans extension, cibles présentes dans la distribution. Validation sur Vercel encore à faire |

Les 21 anciennes cibles manquantes ont chacune deux chemins d’accès historiques, cours et express. Les 15 fiches du tronc commun renvoient temporairement à l’accueil. Les quatre mises à niveau et les deux chapitres de 2e bac SM renvoient temporairement à la classe. Les 44 autres règles ciblent un fichier HTML explicite.

Les avertissements éditoriaux restent à traiter séparément. L’audit en signale 125, le vérificateur de quiz 805 et celui des exercices 213. Ces contrôles se recoupent. Les comptes ne représentent pas un nombre de fichiers à supprimer.

## Nettoyage et compatibilité

- Retrait de `PROGRESS_NS`, `authStateCallback`, `estSombre` et `studioDraftList` avec leurs imports inutilisés. Les opérations de sauvegarde et de restauration des brouillons sont conservées.
- Retrait de quatre propriétés locales sans lecture détectée, `--d-ease`, `--indigo`, `--sy-green` et `--sy-green-bg`. Les styles calculés des éléments témoins de tableau de bord, leçon et révision restent identiques dans Edge à 390 et 1 440 pixels, en français et arabe, en clair et sombre. Ce contrôle ciblé ne couvre pas tous les parcours. Les 27 autres candidates globales restent en place, ainsi que les motifs zellige et les propriétés dynamiques.
- La sélection des rappels provient de `5d0c063`, parent commun des deux branches. Les états de rappel existants restent lisibles. Les tests simulent le navigateur et les caches. Les notifications réelles sur téléphone restent à vérifier.
- Node assure les routes HTTP et sert la PWA. Axum reste disponible en local. Ses routes moteur utilisent les bibliothèques Rust natives. Les WASM autonomes sont conservés en attendant la validation des consommateurs et de l’intégration Node.
- Les six commits de la référence locale `origin/main` ont été comparés à `HEAD` sans fusion Git. Le générateur des packs est déjà identique. Préserver les changements locaux de catalogue, de styles et de démarrage lors du rapprochement. Le lanceur personnel `ref-express` dans `.claude/launch.json` référence un fichier temporaire absent. La configuration locale existante reste intacte. npm est le gestionnaire utilisé. `bun.lock` a été retiré.

## Documents de référence

- [Commandes du projet](../README.md)
- [Guides éditoriaux](guides/README.md)
- [Feuille de route du moteur de figures](FEUILLE_DE_ROUTE_MOTEUR.md)
- [Carte du programme officiel de 2e bac](programme/2eme-bac.json) et [de 1re bac Sc. Math](programme/1ere-bac-sc-math.json) : chaque attendu et les paragraphes qui le traitent
- [Déploiement et Firebase](CONFIGURATION_VERCEL_FIREBASE.md)
- [Plan de migration](PLAN_NETTOYAGE_ET_MIGRATION_RUST_v2.md)
- [Lot 2 — Comparaison locale de Node et Rust](LOT_2_PARITE_NODE_RUST.md)
- [Lot 3 — Synchronisation Rust dans Node](LOT_3_RUST_DANS_NODE.md)
- [Lot 4 — Préproduction locale](LOT_4_PREPRODUCTION_LOCALE.md)

Les plans conservent les constats de départ. Le lot 2 corrige les six écarts de fusion et vérifie les contrats HTTP des deux serveurs. Aucun déploiement ni changement du stockage distant dans les lots locaux.
