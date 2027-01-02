# Documents de Mathix

Pour travailler dans le dépôt, commencer par [CLAUDE.md](../CLAUDE.md), puis [ARCHITECTURE.md](ARCHITECTURE.md).

## Documents à jour

Ils décrivent le projet tel qu'il est. Un changement qui les contredit les met à jour dans le même envoi.

| Document | Ce qu'on y trouve |
|---|---|
| [ARCHITECTURE.md](ARCHITECTURE.md) | comment les pièces s'assemblent, la mise en ligne, les écrans d'attente, comment regarder son travail, les pièges connus, les tests par sujet |
| [guides/](guides/README.md) | créer les contenus : fiches, exercices, quiz, figures |
| scenarios/ | le scénario de chaque leçon filmée, écrit avant de la dessiner : l'élève visé, le fil, les paragraphes, ce qui a changé après examen ([nombres complexes](scenarios/NOMBRES_COMPLEXES.md), [produit scalaire dans l'espace](scenarios/PRODUIT_SCALAIRE_ESPACE.md), [arithmétique, leçon A](scenarios/ARITHMETIQUE_A.md), [calcul intégral](scenarios/CALCUL_INTEGRAL.md)) |
| [programme/](programme/2eme-bac.json) | le programme officiel, attendu par attendu, et le paragraphe qui traite chacun : [2e bac](programme/2eme-bac.json), [1re bac Sc. Math](programme/1ere-bac-sc-math.json) |
| [CONFIGURATION_VERCEL_FIREBASE.md](CONFIGURATION_VERCEL_FIREBASE.md) | hébergement, base de données, comptes, règles de sécurité |
| [TIKZ_DYNA_ULTIMATE.md](TIKZ_DYNA_ULTIMATE.md) | architecture cible du moteur interne Manim–TikZ en Rust et WASM, scène mixte et critères de migration |
| [guides/TIKZ.md](guides/TIKZ.md) | retrouver une commande, une option ou une ligne `%!` de TikZ, et ce qu’elle fait |
| [guides/MANIM.md](guides/MANIM.md) | écrire une scène Manim, la mettre dans une fiche, et la liste exacte de ce que le moteur reconnaît |
| [../.claude/skills/lecon-animee](../.claude/skills/lecon-animee/SKILL.md) | du cours PDF à la leçon animée : la commande `/lecon-animee`, la recherche, le choix des images, les pauses, le modèle de scénario |
| [guides/VIDEO.md](guides/VIDEO.md) | créer une leçon filmée : la méthode, où va le code, scènes, photos, questions, contrôles |
| [FEUILLE_DE_ROUTE_MOTEUR.md](FEUILLE_DE_ROUTE_MOTEUR.md) | la suite prévue pour le moteur de figures |
| [PLAN_PROCHAINE_VERSION_TIKZ_DYNA.md](PLAN_PROCHAINE_VERSION_TIKZ_DYNA.md) | la prochaine version du moteur : ce qui est en cours, ce qui reste à améliorer ou à corriger, les tests |
| [engines/tikz/README.md](../engines/tikz/README.md) | la liste complète des commandes du moteur de figures |

## Archives

Ces documents racontent une étape passée. Leurs chiffres et leurs listes sont ceux de leur date ; leurs propositions ne sont
**pas des tâches à faire**, sauf demande du propriétaire.

| Document | Sujet |
|---|---|
| [AUDIT_2026-12-16.md](AUDIT_2026-12-16.md), [AUDIT_ARCHITECTURE.md](AUDIT_ARCHITECTURE.md), [AUDIT_UI_MARKETING.md](AUDIT_UI_MARKETING.md) | audits du code, de l'architecture et de l'apparence |
| [AUDIT_MOTEUR_2026-12-28.md](AUDIT_MOTEUR_2026-12-28.md) | audit du moteur de figures, comparaison avec Manim, mesures |
| [PLAN_AMELIORATION_ET_RECTIFICATION.md](PLAN_AMELIORATION_ET_RECTIFICATION.md) | plan d'amélioration générale |
| [PLAN_NETTOYAGE_ET_MIGRATION_RUST_v2.md](PLAN_NETTOYAGE_ET_MIGRATION_RUST_v2.md) | passage de la logique en Rust, suivi par les lots ci-dessous |
| [LOT_0_1_NETTOYAGE_LOCAL.md](LOT_0_1_NETTOYAGE_LOCAL.md), [LOT_2_PARITE_NODE_RUST.md](LOT_2_PARITE_NODE_RUST.md), [LOT_3_RUST_DANS_NODE.md](LOT_3_RUST_DANS_NODE.md), [LOT_4_PREPRODUCTION_LOCALE.md](LOT_4_PREPRODUCTION_LOCALE.md) | comptes rendus des quatre lots |
| [PLAN_RECOMPENSES.md](PLAN_RECOMPENSES.md) | modèle des points d'étude |
| [PLAN_REFONTE_LOGICIEL_ADMIN.md](PLAN_REFONTE_LOGICIEL_ADMIN.md), [PLAN_REVISION_UI_MOTION.md](PLAN_REVISION_UI_MOTION.md) | apparence de la console et de la révision express |
| [REVUE_CONTENUS_MATHIX.csv](REVUE_CONTENUS_MATHIX.csv) | relevé des contenus |
