# Guides de création des contenus

Ces guides décrivent comment produire les contenus pédagogiques de l'application
(fichiers JSON de `public/data/`) : ce qu'ils doivent contenir, comment les
structurer, et comment les vérifier avant de les publier. Ils servent aussi bien
à un auteur qu'à un assistant qui génère le contenu.

| Guide | Contenu concerné | Vérification |
|---|---|---|
| [GUIDE_QUIZ.md](GUIDE_QUIZ.md) | Quiz d'un chapitre (`quiz/*.json`) | `node scripts/check-quiz.mjs <quiz.json>` |
| [GUIDE_FICHE_INTRO.md](GUIDE_FICHE_INTRO.md) | Blocs `intro` des fiches de révision (`revisions/*.json`) | relecture dans l'application |
| [GUIDE_FICHE_LEXIQUE.md](GUIDE_FICHE_LEXIQUE.md) | Lexique interactif français–arabe des fiches | relecture dans l'application |

## Règles communes

- **Zéro invention.** Tout vient du cours source : définitions, notations,
  formules, exemples. Ce qui n'est pas dans le cours n'entre pas dans le JSON.
- **Couvrir tout ce qui compte.** Un contenu évalue ou résume l'ensemble des
  parties cruciales du chapitre, pas seulement les plus faciles à traiter.
- **Progresser.** Du plus simple au plus exigeant, sans retour en arrière.
- **Difficulté** : uniquement `facile`, `moyen` ou `difficile`. L'audit refuse
  toute autre valeur (`node scripts/normalize-difficulty.mjs --check`).
- **KaTeX** : formules entre `$…$` (en ligne) ou `$$…$$` (centrées), chaque `\`
  doublé dans le JSON (`\\frac`, `\\lim`).
- **Identifiants stables** : un `id` publié ne change plus ; la progression des
  élèves et les points d'étude y sont rattachés.

## Après tout ajout ou modification

```bash
node scripts/rewards-meta.mjs   # métadonnées de récompense (difficultés, points)
npm run audit                    # manifestes, difficultés, récompenses, syntaxe
```

Puis ouvrir le contenu dans l'application, sur téléphone et sur ordinateur.
