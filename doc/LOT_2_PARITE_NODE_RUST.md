# Lot 2 — Comparaison locale de Node et Rust

Les six écarts observés sur les 20 fusions du plan sont corrigés. Les trois implémentations testées sont le JavaScript de Node, le moteur Rust natif et sa version WebAssembly livrée avec le projet. Le catalogue reste limité aux quatre classes de bac.

## Résultats des fusions

| Fonction | Cas initiaux identiques avant | Après | Règle vérifiée |
|---|---:|---:|---|
| Surcharges éditoriales | 8/8 | 8/8 | Conservation des résultats initiaux |
| Révisions | 2/2 | 2/2 | Conservation des signaux de progression |
| Quiz | 0/4 | 4/4 | Soumissions, durées et activité |
| Exercices | 4/6 | 6/6 | Consultation des corrections |
| Total | 14/20 | 20/20 | Aucune différence sur cet échantillon |

Les numéros correspondent aux [exemples JSON partagés](../tests/fixtures/sync.json).

- **11, 12 et 13** — Node omettait `isSubmitted` malgré un historique. La valeur est vraie dès qu’une source indique une soumission ou qu’une tentative terminée figure dans l’historique. Sans ces indices, elle vaut faux. Une reprise plus récente que la dernière soumission reste disponible.
- **14 et 15** — Node omettait `correctionsViewed`. L’absence donne faux. Une consultation déjà enregistrée reste vraie, même si l’autre appareil transmet faux.
- **20** — Un quiz présent sur un seul appareil conservait sa forme incomplète. Même avec seulement 50 % de réponses, l’historique atteste la soumission. Une durée et une date d’activité absentes deviennent respectivement `durationSec: 0` et `lastActiveAt: 0`. Zéro signifie ici que la mesure manque.

Onze cas supplémentaires couvrent les états vides, partiels ou repris, l’ordre des sources, le profil, les compétences et les signaux imbriqués. Rust normalise aussi les exercices présents d’un seul côté dès la première fusion. Le [test Node et WASM](../tests/sync_parity.test.mjs) vérifie les résultats attendus, la stabilité des entrées et la fusion répétée. Un test supplémentaire contrôle la limite des 20 dernières tentatives et les quiz distincts au même instant.

## Contrat HTTP local

Le [même scénario](../server/server.test.mjs) démarre successivement chaque serveur sur une adresse de boucle locale, avec des données éphémères.

| Surface | Vérifications |
|---|---|
| Santé et authentification | Disponibilité, état sans session, connexion administrateur avec un code temporaire |
| Synchronisation élève | Écriture, lecture, progression normalisée, séparation de deux élèves, remise à zéro |
| Administration | Publication, liste des médias, journal des événements |
| Rejeu | Deux requêtes simultanées, nouvel envoi après écriture, clés JSON réordonnées, conflits, contrôle des révisions et des événements |
| Fiches | 86 règles avec et sans extension, soit 172 redirections par serveur, statut et destination, puis disponibilité des cibles et comparaison du contenu d’une fiche |
| Ressources | Accueils, manifeste, icônes, service worker, CSS, JavaScript, polices, cache ETag et réponse 304 |

Rust sert désormais les deux modules de l’interface `mathix_app.wasm` et `mathix_admin.wasm` avec le type `application/wasm`. Les moteurs internes restent exclus de la liste publique Rust.

## Limites du rejeu

La file hors ligne réutilise l’identifiant et le curseur du lot sans accusé de réception quand le propriétaire et le contenu sont inchangés. Pour le même propriétaire, le même `opId` valide et le même contenu, le serveur renvoie la réponse enregistrée. Une réutilisation avec un contenu différent produit HTTP 409. Une opération sans identifiant valide reste compatible avec l’ancien traitement, sans dédoublonnage.

Les accusés sont en mémoire dans chaque processus, pendant dix minutes au maximum, avec une limite de 256 réponses et 16 Mio. Une éviction, un redémarrage ou un changement d’instance peut entraîner une nouvelle écriture. Un lot modifié reçoit un nouvel identifiant. Ces essais ne garantissent donc pas l’unicité d’un événement entre deux lots différents.

Node conserve ses adaptateurs de stockage distant et Rust son stockage local. Les essais ne couvrent ni les services Firebase et Redis, ni la persistance entre instances, ni une publication Vercel. Les champs décrivant le serveur et le stockage peuvent différer.

## Reproduire depuis la racine

Avec les dépendances installées, laisser les variables `MATHIX_TEST_BASE_URL` et `MATHIX_TEST_RUST` non définies. Reconstruire les modules après toute modification des sources Rust.

```sh
npm run build:rust -- --wasm-only
npm run test:rust
npm run test:parity
npm run check
```

La commande de parité compile le serveur Rust et lance les tests de synchronisation et les deux parcours HTTP. La vérification générale reconstruit la distribution locale. Aucune de ces commandes ne déploie le site.
