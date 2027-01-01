# Mathix : à lire avant de travailler dans ce dépôt

Mathix est une plateforme de mathématiques pour les élèves marocains, du collège au bac. Elle fonctionne hors
ligne. On y trouve des **fiches de révision express**, des exercices, des quiz et des problèmes, avec des figures
animées dessinées par un moteur maison. Une console séparée (`/admin/`) sert à publier et à suivre les élèves.

L'application est en ligne et utilisée par de vrais élèves. Elle appartient à une seule personne, qui décide de tout.
Ce fichier donne l'essentiel. Le fonctionnement interne est décrit dans [doc/ARCHITECTURE.md](doc/ARCHITECTURE.md).

## Travailler avec le propriétaire

- Répondre **en français**, simplement : le résultat d'abord, puis ce qui reste à faire ou à décider. Ses messages
  sont écrits vite ; en chercher le sens, sans relever les fautes.
- **Faire ce qui est demandé, et rien d'autre.** S'il parle de l'icône, le fond ne change pas. Un défaut vu en
  chemin se signale à la fin ; il ne se corrige pas d'office.
- Aller jusqu'au bout de la demande : écrire, construire, regarder le résultat, tester. Un choix courant se prend
  sans question ; on dit lequel.
- **Regarder avant de dire « c'est fait ».** Une figure, une page ou un écran modifié se photographie à 390 px de
  large ([comment faire](doc/ARCHITECTURE.md#voir-ce-quon-a-fait)). Dire aussi ce qui n'a pas été vérifié.

| Demander d'abord son accord | Faire sans demander |
|---|---|
| pousser sur `main` : le site en ligne est reconstruit aussitôt. Un accord vaut pour ce qui vient d'être montré, pas pour la suite | lire, modifier, construire, tester, valider sur la branche de travail et pousser cette branche |
| ouvrir une pull request | lancer le serveur local, prendre des captures |
| écrire dans la base de production, publier ou retirer une publication du Studio | corriger une erreur que l'on vient d'introduire |
| supprimer ou réécrire un contenu que l'on n'a pas créé pour cette demande | ajouter un fichier demandé, et l'inscrire dans les listes |
| toucher à `public/data/2eme-bac-sc-ex/logarithmes/exercises/` : ces exercices sont de sa main | |

Jamais de clé, de mot de passe ni de donnée d'élève dans le dépôt, un message ou une capture.

## Où se trouve quoi

| Pour changer… | Aller dans… | Puis |
|---|---|---|
| une fiche, un exercice, un quiz, une figure | `public/data/<classe>/<chapitre>/` | [les commandes de contenu](#commandes) |
| une leçon animée, ses questions, sa voix | `public/lecons/<id>/`, ou l'onglet « Animations & voix » de l'admin en local ([VIDEO.md](doc/guides/VIDEO.md)) | `node scripts/video-page.mjs <id>` |
| les pages de l'élève et de l'admin (HTML) | `engines/rust/mathix_frontend/src/` | `npm run build:rust && npm run build` |
| les règles de calcul : contenus, comptes, points, progression | `engines/rust/json_engine/src/` | `npm run build:rust && npm run build` |
| la mise en forme des formules | `engines/rust/math_engine/src/` | `npm run build:rust && npm run build` |
| le moteur de figures | `engines/tikz/src/` ; ses calculs lourds sont dans `engines/rust/figure_engine/` | `npm run build` (et `build:rust` si le Rust change) |
| le langage de figures Rasm | `engines/rust/rasm/` | `npm run build:rust && npm run build` |
| ce qui touche au navigateur : réseau, hors ligne, écrans d'attente, lecture des figures | `assets/js/`, `sw.js` | `npm run build` |
| l'apparence | `assets/css/` | `npm run build` |
| le serveur | `api/*.js` (en ligne), `server/server.mjs` (en local), `engines/rust/mathix_backend/` (serveur Rust) | `npm test` |

La logique va en Rust chaque fois que c'est possible ; le JavaScript relie le Rust au navigateur.

**Fichiers construits, à ne jamais modifier à la main :** `engines/*.wasm`, `assets/min/`, `vendor/mathix-tikz/`,
`public/fiches/`, `public/data/<classe>/<chapitre>/animations/`, `public/data/offline-packs.json`, `public/data/empreintes/`, `public/data/rewards-meta.json`, les
`?v=…` de `index.html`, `admin/index.html` et `sw.js`, et la référence générée à la fin de
[RASM.md](doc/guides/RASM.md). Ils sont pourtant **à valider avec le reste** : Vercel ne compile pas le Rust.

## Commandes

```bash
npm ci && npm start          # http://localhost:3000 et /admin/
```

Après un changement de **contenu** :

```bash
npm run build:fiches && npm run build && node scripts/rewards-meta.mjs
```

Après un changement de **code Rust** (une à deux minutes ; les fiches statiques sont refaites aussi) :

```bash
npm run build:rust && npm run build
```

Contrôler, toujours :

```bash
npm run lint && npm run audit && npm test
```

et `npm run test:rust` si le Rust a changé. Contrôles d'un seul contenu :
`node scripts/check-revision.mjs <fiche.json>`, `node scripts/check-exercises.mjs <exercice.json>`,
`node scripts/check-quiz.mjs <quiz.json>`. Un test qui échoue se comprend et se corrige : on ne le désactive pas, et on
n'élargit pas une limite pour le faire passer.

## Règles des contenus

- **Classes séparées.** Sciences expérimentales et Sciences mathématiques n'ont ni les mêmes notations, ni la même
  profondeur. Ne jamais recopier l'une dans l'autre. Le programme officiel de 1re et 2e bac est dans `doc/programme/`.
- **Un seul format de fiche : l'express** (`idee`, `cadre`, `application`, `questions`). Le modèle à suivre est
  [GUIDE_REVISION_EXPRESS_V2.md](doc/guides/GUIDE_REVISION_EXPRESS_V2.md), les champs sont dans
  [FORMAT_EXPRESS.md](doc/guides/FORMAT_EXPRESS.md). L'ancien format (`text`, `intro`, `definition`, `\etape`…) est refusé
  par les tests. Le détail des règles de rédaction est dans [GUIDE_REVISION_EXPRESS.md](doc/guides/GUIDE_REVISION_EXPRESS.md).
- **Une fiche a des figures**, et une figure du cours **se raconte** : deux à quatre étapes et un bilan, une phrase
  courte à la fois. Aucun curseur, bouton, case ni point à déplacer
  ([la méthode](doc/guides/GUIDE_REVISION_EXPRESS_V2.md#7-étape-5--mettre-en-images),
  [les pièges](doc/guides/GUIDE_REVISION_EXPRESS_V2.md#77-pièges-du-moteur)).
- **Titres de manuel**, courts : un nom pour une notion, un verbe à l'infinitif pour une méthode, jamais une question.
  Toute formule d'un titre est entre `$…$`.
- **Phrases de 20 mots au plus**, sans tiret long. Nombres décimaux en ligne : `$0{,}5$`. Refaire chaque calcul.
- **Les noms durent.** L'`id` d'un exercice, le nom d'un trou et le `rang` d'un bloc servent à retrouver les réponses
  des élèves : on les garde en améliorant un contenu publié (`--avant` le vérifie pour une fiche).
- Ce qui vient d'un manuel n'est pas inventé ni complété au hasard. Une coquille de la source se corrige et se signale.

## Avant de finir

1. Ce qui était demandé est fait, et seulement cela (`git status`, `git diff --stat`).
2. Les fichiers construits sont à jour, les contrôles passent, le résultat a été regardé.
3. Le travail est validé et poussé sur la branche de travail.
4. Le compte rendu dit ce qui a changé, ce qui n'a pas été vérifié, et pose la question de `main` s'il y a lieu.

## Pour aller plus loin

| Sujet | Document |
|---|---|
| comment les pièces s'assemblent, production, pièges connus, tests par sujet | [doc/ARCHITECTURE.md](doc/ARCHITECTURE.md) |
| tous les guides de contenu | [doc/guides/README.md](doc/guides/README.md) |
| dessiner : atelier, TikZ, langage Rasm | [Atelier.md](doc/guides/Atelier.md), [RASM.md](doc/guides/RASM.md), [engines/tikz/README.md](engines/tikz/README.md) |
| mise en ligne, base de données, comptes | [doc/CONFIGURATION_VERCEL_FIREBASE.md](doc/CONFIGURATION_VERCEL_FIREBASE.md) |
| tous les documents, vivants ou archivés | [doc/README.md](doc/README.md) |
