# Guides de création des contenus

Ces guides décrivent comment produire les contenus pédagogiques de l'application
(fichiers JSON de `public/data/`) : ce qu'ils doivent contenir, comment les
structurer, et comment les vérifier avant de les publier. Ils servent aussi bien
à un auteur qu'à un assistant qui génère le contenu.

| Guide | Contenu concerné | Vérification |
|---|---|---|
| [GUIDE_EXERCICES.md](GUIDE_EXERCICES.md) | Exercices de chapitre (`exercises/*.json`) et sujets d'examen (`examen/*.json`) : fidélité à la source, questions et sous-questions, parties, indices, barème, figures | `node scripts/check-exercises.mjs` |
| [GUIDE_QUIZ.md](GUIDE_QUIZ.md) | Quiz d'un chapitre (`quiz/*.json`) | `node scripts/check-quiz.mjs <quiz.json>` |
| **[GUIDE_REVISION_EXPRESS_V2.md](GUIDE_REVISION_EXPRESS_V2.md)** | Fiches de révision Express (`revisions/*.json`) : **commencer ici**. Feuille de route en huit étapes, d'un exemplaire à une fiche rectifiée et illustrée ; banque d'images par chapitre, exemple complet, grille de notation, consigne prête à copier | `node scripts/check-revision.mjs <fiche.json>` |
| [GUIDE_REVISION_EXPRESS.md](GUIDE_REVISION_EXPRESS.md) | Le détail des règles des fiches Express : titres (§ 5), paragraphes (§ 6), trous (§ 7), notations (§ 10), tableaux (§ 11), lexique et dictionnaire arabe (§ 13, annexe B) | trois relectures, aperçu sur téléphone |
| **[Atelier.md](Atelier.md)** | Figures, formules et schémas : **commencer ici pour dessiner**. De l'idée à la figure, quelle figure pour quel chapitre, l'atelier panneau par panneau, TikZ, finition, liste de contrôle, travail avec un modèle d'IA | `npm test` (les exemples du guide y sont dessinés) |
| **[TIKZ.md](TIKZ.md)** | Le langage TikZ du moteur : chaque commande, chaque option, chaque ligne `%!`, avec un exemple essayé et son effet | `node --test tests/reference_tikz.test.mjs` |
| [RASM.md](RASM.md) | Le langage Rasm : points, étapes, réglages, courbes, schémas, erreurs, référence complète | `node scripts/rasm.mjs figure.rasm --verifie` |
| [MANIM.md](MANIM.md) | Scènes Manim écrites en Python : l'Atelier, l'insertion dans une fiche, la référence | `cargo run --release --manifest-path engines/rust/Cargo.toml -p manim_engine --bin manim -- scene.py` |
| [/lecon-animee](../../.claude/skills/lecon-animee/SKILL.md) | **Partir d'un cours en PDF** : lire, chercher, choisir les images, l'introduction et les pauses, écrire le scénario, puis la leçon. Avec ses modèles |
| [VIDEO.md](VIDEO.md) | **Créer une leçon filmée, de la page blanche au contrôle** : une page qui raconte, sonne et interroge, seule ou dans un chapitre de l'application. Où va le code, le scénario, les scènes, les photos, les questions. L'onglet « Animations & voix » de l'admin et les prises de voix | `node --test tests/videos.test.mjs tests/animations.test.mjs` |
| [FORMAT_EXPRESS.md](FORMAT_EXPRESS.md) | Tous les champs d'une fiche Express, d'un problème et d'une figure : **la référence** | `node scripts/check-revision.mjs <fiche.json>` |
| [GUIDE_FICHE_INTRO.md](GUIDE_FICHE_INTRO.md) | L'introduction d'une fiche (`accueil`) et l'ouverture d'une section | relecture dans l'application |
| [GUIDE_FICHE_LEXIQUE.md](GUIDE_FICHE_LEXIQUE.md) | Lexique interactif français–arabe des fiches | relecture dans l'application |

## Règles communes

- **Zéro invention.** Tout vient du cours source : définitions, notations,
  formules, exemples. Ce qui n'est pas dans le cours n'entre pas dans le JSON.
- **Couvrir tout ce qui compte.** Un contenu évalue ou résume l'ensemble des
  parties cruciales du chapitre, pas seulement les plus faciles à traiter.
- **Progresser.** Du plus simple au plus exigeant, sans retour en arrière.
- **Titres de manuel.** Un nom pour une notion (« Nombre dérivé »), un verbe à l'infinitif pour une
  méthode (« Étudier le signe d'un trinôme »), jamais une question.
- **Figures simples.** Une idée par figure, deux à quatre étapes, une phrase courte à la fois.
- **Difficulté** : uniquement `facile`, `moyen` ou `difficile`. L'audit refuse
  toute autre valeur (`node scripts/normalize-difficulty.mjs --check`).
- **KaTeX** : formules entre `$…$` (en ligne) ou `$$…$$` (centrées), chaque `\`
  doublé dans le JSON (`\\frac`, `\\lim`). Un antislash simple devant `t`, `n`,
  `f`, `r` ou `b` devient un caractère de contrôle (`"\to"` = tabulation + « o ») :
  les scripts de contrôle le refusent.
- **Un seul format de fiche, l'express.** Les blocs de l'ancien format (`text`, `intro`, `definition`…) sont refusés
  par les tests. L'introduction s'écrit dans `accueil`.
- **Figures racontées.** Dans un cours, une figure s'explique toute seule, étape par étape ; elle n'a jamais de curseur
  ni de bouton.
- **Formules lisibles sur téléphone** : `\displaystyle` dans toute formule en
  ligne qui contient `\lim`, `\int`, `\sum`, `\prod` ou une fraction ; jamais
  dans un titre ni dans une formule centrée `$$…$$`.
- **Identifiants stables** : un `id` publié ne change plus ; la progression des
  élèves et les points d'étude y sont rattachés.

## Après tout ajout ou modification

Inscrire un fichier nouveau dans le `manifest.json` de son chapitre. Les nombres (exercices, questions) se recalculent seuls.

```bash
npm run build:fiches && npm run build   # pages fixes, listes, fichiers construits
node scripts/rewards-meta.mjs           # points d'étude
npm run audit && npm test               # tous les contrôles
```

Puis ouvrir le contenu, sur téléphone et sur ordinateur :
[comment photographier une fiche ou une figure](../ARCHITECTURE.md#voir-ce-quon-a-fait).

`EXAMEN_DIDACTIQUE_COMPLEXES.md` est l'examen d'un chapitre, gardé comme exemple de relecture. `GUIDE_IMPRESSION_FORMULES_RUST.md`
explique l'impression et l'ajustement des grandes formules, pour qui modifie le code.
