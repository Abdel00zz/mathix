# Mathix — Plan d’amélioration et de rectification

**État du 20 décembre 2026 · Document de travail · Version 1**

Le premier objectif est que l’élève puisse toujours reprendre son travail et accéder à l’activité annoncée. Le second est que l’administrateur puisse préparer, vérifier et publier un contenu sans écraser une version existante. L’amélioration des recommandations dépend de ces deux garanties et de la qualité des exercices.

**Périmètre retenu** — L’espace élève est conçu en priorité pour téléphone et tablette. L’administration et le Studio sont évalués sur PC, à la souris et au clavier. Aucune refonte mobile de l’administration n’est prévue.

**Lecture** — Les mesures de la section 1 portent sur le dépôt local. Les cases à cocher désignent des travaux à réaliser. Les tailles, délais et seuils de performance proposés sont des objectifs de recette. Les charges sont exprimées en jours-personne (j), hors rédaction des contenus.

**Règle visuelle** — Conserver les objets et les commandes existants. Harmoniser leurs proportions, les polices, les couleurs, les espacements et les états visuels. Aucun bouton, menu, panneau ou élément décoratif supplémentaire. Les travaux de logique interne sont à traiter séparément. Pour le PC, suivre le [plan visuel Admin](PLAN_REFONTE_LOGICIEL_ADMIN.md).

## 1. Diagnostic et point de départ

### Ce qui existe déjà et doit être préservé

- Les retours des fiches, quiz et exercices ont été ramenés à **34 px visibles**, avec une surface tactile visée de **44 × 44 px**. Le retour du cadre référentiel ouvre l’onglet Examens. Les changements d’onglet alimentent l’historique.
- Le tableau de bord distingue la progression de chaque fiche. Il propose une révision prioritaire et tient compte des prérequis absents. Le moteur filtre les doublons d’évaluation et réduit le poids des répétitions immédiates.
- Le Studio conserve les brouillons **en mémoire dans l’onglet** lors d’un changement de fichier. Il signale le JSON illisible, bloque sa publication et prévient avant de quitter. La survie des brouillons au rechargement reste à traiter.
- La préparation du cache et la réouverture du tableau de bord sans réseau ont été testées localement. La disponibilité intégrale des quatre classes hors ligne reste à valider.

### Ce que montre le catalogue actif

| Classe | Chapitres | Fiches | Quiz | Exercices | Quiz à relire | Exercices à relire |
|---|---:|---:|---:|---:|---:|---:|
| 2e Bac sciences mathématiques | 11 | 11 | 11 | 63 | 0 | 27 |
| 2e Bac sciences expérimentales | 12 | 12 | 13 | 112 | 0 | 9 |
| 1re Bac sciences mathématiques | 17 | 18 | 17 | 232 | 1 | 3 |
| 1re Bac sciences expérimentales | 14 | 1 | 13 | 39 | 12 | 36 |
| **Total** | **54** | **42** | **54** | **446** | **13** | **75** |

Le contrôle des 601 fichiers JSON du programme, manifestes inclus, n’a révélé aucun chemin manquant dans ce périmètre. Il ne certifie ni la qualité mathématique ni les parcours dynamiques.

- **15 des 53 chapitres ayant un quiz n’ont aucune fiche et 3 n’ont aucun exercice.** Le bilan doit vérifier l’existence de l’activité qu’il propose.
- **88 ressources** reprennent des formulations génériques. Elles demandent une relecture humaine. La liste par chemin, classe et lot est disponible dans le [registre de relecture](REVUE_CONTENUS_MATHIX.csv). Aucun fichier ne doit être supprimé à partir du seul repérage textuel.
- Les **954 questions** des 54 quiz n’ont pas de champ `notion` renseigné. Le moteur dispose d’indicateurs par chapitre, mais la couverture précise des notions reste à établir.
- Dans le Studio, la fiche Express « Arithmétique dans Z » affiche **67 trous dans l’éditeur et 0 dans le diagnostic**. À 1 280 px, les dernières commandes LaTeX sont hors de la zone visible.
- **Tests locaux** — 28 tests Node réussis et 189 tests Rust réussis pour les moteurs JSON et interface avec administration, un test ignoré. L’audit complet `node scripts/audit.mjs` échoue sur `public/data/rewards-meta.json` périmé. La livraison doit attendre sa correction.
- **Limites** — Les contrôles visuels ont utilisé Edge en émulation et des comptes temporaires. Les appareils physiques, la connexion Google, la publication distante, les conflits réels entre postes et les notifications en arrière-plan demandent une recette séparée sur une instance isolée.

## 2. Ordre d’exécution

| Étape | Équipe ou rôle | Travaux en parallèle | Condition de sortie |
|---|---|---|---|
| 1 · Stabiliser | Intégration, interface élève, Studio | Q1, E1, S1, S2 et inventaire C1 | Audit vert, bilan de quiz fiable et aucune écriture involontaire |
| 2 · Préserver le travail | Interface élève, données, Studio | E2 à E5, S3 et S4, F1 et F2 | Reprise après retour, panne et fermeture, y compris sur un appareil partagé |
| 3 · Améliorer les décisions | Moteurs Rust, pédagogie, Studio | C2, M1 à M3, S5 à S7 | Mêmes règles d’accès partout, diagnostics cohérents, pilote pédagogique validé |
| 4 · Recetter et livrer | Qualité, enseignant, responsable de livraison | Q2, tests sur appareils et déploiement progressif | Aucun défaut critique ouvert, procédure de retour arrière vérifiée |

**P0** bloque la livraison de la fonction concernée. **P1** fait partie de la prochaine version stable. **P2** désigne une amélioration à activer après mesure. Une équipe peut cumuler les rôles. Les tâches qui touchent au même fichier doivent être intégrées successivement avec une revue commune.

### Démarrage pratique sur les deux premiers jours

1. **Intégration** — Reproduire l’échec de l’audit, régénérer les métadonnées dans une copie de travail, relire les écarts et enregistrer les résultats.
2. **Élève** — Préparer les scénarios de bilan pour un chapitre complet, un chapitre sans fiche et un chapitre sans exercice. Corriger ensuite les destinations et les traductions.
3. **Studio** — Simuler un manifeste lent ou absent et un catalogue numéroté 1, 3. Écrire les tests de non-écrasement avant de modifier la création et l’import.
4. **Pédagogie** — Ouvrir les sept ressources du lot 0, noter la décision de relecture et mesurer le temps de remplacement d’un quiz et d’une série d’exercices.
5. **Point commun** — Valider les règles de publication, les états du brouillon et le contrat de recommandation décrit en section 4. Conserver une capture et une preuve de test par correction.

## 3. Interface et navigation de l’élève

### E1 · P0 · Raccorder les résultats du quiz aux bonnes activités · 1 à 1,5 j

**Constat.** Sous 50 %, « Revoir la fiche de cours » renvoie au programme. À partir de 50 %, le lien vers les exercices peut conduire à un chapitre vide. Une ouverture directe par un élève connecté ne précharge pas toujours le catalogue.

- [ ] Charger les métadonnées du chapitre pour un accès direct et pour un accès depuis le tableau de bord. Distinguer le chargement, l’absence confirmée et l’échec réseau.
- [ ] En cas de difficulté, proposer la fiche correspondante ou « Reprendre mes erreurs ». S’il existe plusieurs fiches sans correspondance certaine, ouvrir leur liste dans le bon chapitre.
- [ ] Proposer les exercices disponibles et autorisés. À défaut, présenter une action utile et un retour au chapitre. Adapter aussi le titre du bilan en français et en arabe.
- [ ] **Recette** — Tester les 54 quiz sur les deux chemins d’accès, avec des scores simulés de 49, 50 et 80 %. Aucun lien vers un écran vide, aucun libellé erroné.

**Fichiers** — `engines/rust/mathix_frontend/src/views/quiz.rs` (`render_quiz_results`), `lib.rs`, `store.rs`.

### E2 · P1 · Restaurer le contexte au retour · 1,5 à 2 j

- [ ] Conserver dans chaque entrée d’historique la classe, l’onglet, le chapitre ouvert, les filtres, l’identifiant de la ligne et la position de défilement. Ne pas y stocker les réponses.
- [ ] Après le rendu, restaurer la ligne et le focus sans faire défiler deux fois. Réserver le retour en haut à une nouvelle destination. En cas d’entrée directe, prévoir une destination interne explicite.
- [ ] Fermer d’abord le panneau ou la fenêtre ouverte. Corriger « Sujet indisponible » pour revenir à Examens ou au parcours d’origine. Préserver les filtres de thème et d’année.
- [ ] **Recette** — Depuis le dernier chapitre, un problème filtré et une session de rattrapage, comparer Retour interne, geste système, Précédent et Suivant. La ligne de départ reste visible, sans boucle ni perte de tentative.

**Fichiers** — `assets/js/wasm-host.js` (navigation et historique), `router.rs`, `student.rs`, `views/dashboard.rs`, `views/exercise.rs` du moteur d’interface.

### E3 · P1 · Harmoniser les proportions · 1 à 2 j

| Élément | Taille visible proposée | Comportement tactile |
|---|---|---|
| Retour, menu, thème, options | 34 × 34 px, icône de 17 à 18 px | Cible de 44 × 44 px au minimum, sans chevauchement |
| Lire, Démarrer, Ouvrir, filtres | 34 à 36 px de haut | Espacement suffisant pour une cible de 44 px |
| Valider, Terminer, Continuer | 44 px minimum, hauteur libre si le texte s’étend | Une action principale clairement identifiable |
| Réponse mathématique ou texte long | Hauteur selon le contenu | Toute la réponse est sélectionnable |

- [ ] Centraliser hauteur, icône, espacement et surface tactile dans `assets/css/tokens.css`. Réduire les surcharges contradictoires de `components.css`, `perf.css`, `quiz.css` et `exercise.css`.
- [ ] Conserver les boutons de retour compacts. Réduire les commandes secondaires sur tablette. Vérifier réellement les bords tactiles avec des points de contact voisins.
- [ ] Dans Examens, réduire l’espace entre onglets et filtres de 60 px observés à 20–24 px. Afficher « Normale » et « Rattrapage » sur une ligne quand la place le permet, avec année et libellé complet pour les lecteurs d’écran. Autoriser deux lignes si le texte est agrandi.
- [ ] Dans Problèmes, réduire les marges des filtres et maintenir la sélection visible. Éviter que l’ensemble des puces masque la première question.
- [ ] **Recette** — À 375 px, deux sessions courtes tiennent sur la même ligne sans compteur long. À 320 px, en arabe et avec texte agrandi, aucun chevauchement, aucune action tronquée.

**Points d’entrée** — `assets/css/dashboard.css`, `.flt-dock`, `.yr-sess`, `.sess-pill`, `short_session` dans `views/dashboard.rs`.

### E4 · P1 · Fiabiliser le sélecteur d’exercices · 1 à 1,5 j

- [ ] Sous 359 px, limiter le nombre de numéros simultanément visibles selon la largeur disponible. Centrer le numéro actif, conserver des cibles distinctes et annoncer « Exercice 7 sur 36 ».
- [ ] Distinguer un glissement horizontal volontaire du défilement vertical et du déplacement dans une formule longue. Préserver les commandes au clavier.
- [ ] **Recette** — Atteindre les exercices 1, 18 et 36 au toucher et au clavier, en français et en arabe. Aucun changement accidentel pendant la lecture.

**Fichiers** — `assets/css/exercise.css`, `assets/js/wasm-host.js`, `views/exercise.rs`.

### E5 · P1 · Rendre la navigation prévisible et accessible · 0,5 à 1 j

- [ ] Réunir les deux gestionnaires de flèches des onglets. Une entrée Tab par groupe, flèches selon le sens d’écriture, Début/Fin pour se déplacer, Entrée/Espace pour activer. Rendre le focus visible.
- [ ] Relier les onglets à leur panneau, y compris les écoles de concours. Restaurer le focus après fermeture d’une fenêtre. Afficher une explication accessible quand un élément est verrouillé.
- [ ] **Recette** — Une pression déplace le focus d’un seul élément. Vérifier les lecteurs d’écran sur tablette, le thème sombre, le mode paysage, le clavier virtuel et le texte agrandi à 200 %.

## 4. Moteurs internes et qualité pédagogique

### C1 · P0 · Contrôler les contenus qui influencent les résultats · 3 à 5 j techniques

- [ ] Étendre `scripts/audit.mjs` pour repérer les formulations génériques et les séries de questions quasi identiques. Premier repérage effectué avec « Exercice de base sur le chapitre » et « Ce quiz porte principalement ». Joindre le chemin et le motif au rapport.
- [ ] Proposer dans le Studio les états « À relire », « Démonstration » et « Validé par l’enseignant ». Une alerte textuelle déclenche une relecture. Seule une décision humaine change la catégorie.
- [ ] Pour une démonstration confirmée, autoriser l’entraînement et exclure son score des nouvelles estimations de maîtrise. Préserver les essais, les acquis et l’accès déjà débloqué. Si elle est le seul prérequis, proposer un chemin de remplacement avant activation.
- [ ] **Recette** — Retrouver les 88 signalements de départ. Vérifier un vrai exercice qui contient la phrase recherchée, un chapitre sans autre ressource et un historique antérieur à la classification.

### C2 · P1 · Organiser la révision éditoriale

| Lot | Ressources | Travail à réaliser |
|---|---:|---|
| 0 · Pilote | 7 | 1re SE, barycentre, trois exercices et un quiz. 2e SM, arithmétique, trois exercices |
| 1 · 1re SE | 44 | Les onze autres chapitres concernés, avec priorité aux chapitres sans fiche |
| 2 · 2e SM | 24 | Huit séries de trois exercices |
| 3 · Complément | 13 | Neuf exercices de 2e SE, trois exercices et un quiz de 1re SM |

- [ ] Pour chaque ressource, identifier l’objectif, écrire un énoncé mathématique précis, vérifier le corrigé, préparer un indice progressif et contrôler le rendu des formules. Pour un quiz, relire aussi les distracteurs et la justification.
- [ ] Pour l’arithmétique, remplacer la consigne générique par une tâche mesurable. Exemple proposé pour le pilote — « Déterminer les entiers naturels n tels que n + 2 divise 2n + 7. » Indice — soustraire deux fois n + 2. Vérification — n + 2 divise 3, donc n = 1.
- [ ] Attribuer une notion vérifiée à chaque question du pilote. Associer un identifiant stable au titre pédagogique et à la section de cours si elle existe. Prévoir une notion indépendante pour les chapitres sans fiche.
- [ ] Garder les identifiants stables si la compétence reste identique. Versionner les changements de fond afin qu’un score sur une ancienne question ne soit pas interprété comme une réussite sur la nouvelle.
- [ ] **Recette** — Validation par un enseignant puis lecture sur téléphone et tablette. Reporter la décision dans le registre lié en section 1. Estimer la suite séparément à partir du temps mesuré par quiz, exercice et relecture.

### M1 · P1 · Partager la même décision entre élève, administration et rappels · 2 à 3 j

**Constat.** Le tableau de bord applique l’urgence calculée dans `retention.rs`. Le portfolio trie principalement par pourcentage de rétention. Les exceptions pour un chapitre sans fiche ou sans quiz sont appliquées dans la vue et peuvent manquer dans les rappels.

- [ ] Définir une fonction Rust commune qui reçoit le catalogue disponible, les droits, la classe, les tentatives, les évaluations et l’heure. Retourner le type d’action, la ressource, la raison, la priorité et la date de prochaine révision.
- [ ] Appliquer d’abord les droits, la disponibilité et les déblocages acquis. Classer ensuite les actions selon la table ci-dessous. Départager les égalités par l’ordre du programme puis par identifiant stable.
- [ ] Réutiliser le résultat dans le programme, le portfolio et le plan de rappels. Les notifications conservent leurs règles d’horaire, d’autorisation et d’espacement.
- [ ] Afficher une raison courte en français et en arabe. Présenter les pourcentages de rétention comme des estimations.

| Ordre proposé | Situation | Action principale |
|---:|---|---|
| 1 | Tentative accessible et inachevée | Reprendre au dernier point enregistré |
| 2 | Difficulté répétée sur une notion documentée | Corriger les erreurs ou relire la section ciblée |
| 3 | Révision arrivée à échéance | Reprendre le quiz éligible le plus urgent |
| 4 | Activité du chapitre en cours disponible | Continuer la prochaine étape accessible |
| 5 | Débutant ou catalogue incomplet | Ouvrir le premier contenu autorisé ou expliquer l’indisponibilité |

**Recette** — Utiliser les mêmes profils fictifs dans les trois interfaces. Tester les 15 chapitres avec quiz sans fiche, les 3 sans exercice, un invité ayant utilisé son chapitre offert, deux tentatives en concurrence et une ressource retirée. Aucune recommandation inaccessible.

**Fichiers** — `engines/rust/json_engine/src/{retention,portfolio,nudge}.rs`, `engines/rust/mathix_frontend/src/{store,nudge_host,views/dashboard}.rs`.

### M2 · P1 · Distinguer lecture, progression et maîtrise · 2 à 3 j

- [ ] Identifier chaque tentative par classe, chapitre, chemin, version et identifiant d’essai. Dédupliquer les synchronisations par identifiant. Garder une règle de lecture des historiques anciens sans identifiant.
- [ ] Distinguer fiche lue, question tentée, réussite, utilisation d’un indice et correction autonome. Une réouverture ou un changement d’écran ne constitue pas une réussite.
- [ ] Pour les quatre chapitres à plusieurs fiches, afficher chaque progression et calculer séparément la couverture du chapitre. Proposer une moyenne des fiches obligatoires, en gardant les variantes facultatives à part. Conserver les déblocages acquis.
- [ ] Pour le chapitre à deux quiz, conserver chaque tentative sous son propre chemin. Éviter qu’un quiz terminé masque un second quiz inachevé.
- [ ] **Recette** — Rejouer deux fois les mêmes événements, dans un ordre différent et sur deux appareils. Obtenir le même résultat. Deux essais distincts de même score doivent rester distincts. Vérifier une fiche à 100 % et une à 0 %.

**Fichiers** — `store.rs`, `sync.rs`, `json_engine/src/pedagogy.rs`, `retention.rs`, `portfolio.rs` et tests de fusion dans `tests/`.

### M3 · P2 · Proposer une remédiation ciblée · 2 à 4 j après le pilote

- [ ] À partir des notions validées, relier une erreur à une section courte, un exemple puis un exercice de contrôle. Limiter la proposition à une action visible à la fois.
- [ ] Si les preuves sont insuffisantes, indiquer « À évaluer ». Conserver la recommandation par chapitre tant que le lien entre question et notion manque.
- [ ] Comparer sur des profils fictifs puis sur un pilote autorisé le taux de reprise, la réussite au contrôle différé et les propositions inaccessibles. Mesurer séparément les différents niveaux. Ne pas modifier automatiquement les seuils en production.
- [ ] **Recette** — Une erreur en divisibilité mène à une activité de divisibilité disponible. Une question sans notion suit le parcours classique. Désactiver la fonctionnalité restitue les recommandations précédentes.

## 5. Administration et Studio sur PC

Parcours cible — **Catalogue → classe → chapitre → document → brouillon → vérification → aperçu élève → publication → confirmation du serveur**. Le catalogue reste à gauche, l’éditeur au centre, l’aperçu à droite. La barre supérieure présente le document et son état. Les erreurs donnent accès au champ concerné.

### S1 · P0 · Empêcher la perte de ressources lors d’une création ou d’un import · 2 à 3 j

- [ ] Distinguer un manifeste en chargement, vide, chargé ou en échec. En cas d’échec, désactiver les écritures et proposer « Réessayer ».
- [ ] Allouer un identifiant et un chemin libres en tenant compte des documents existants et des brouillons. Ne plus dériver le prochain nom du seul nombre d’éléments.
- [ ] Préparer localement le document, le manifeste de chapitre et le résumé de classe. Montrer les créations, remplacements, suppressions et nouveaux compteurs avant validation. Appliquer le lot de façon atomique ou conserver une version restaurable.
- [ ] **Recette** — Simuler une liste 1, 3, un réseau lent, un échec réseau et deux imports identiques. Aucun écrasement du numéro 3, aucun modèle vierge publié, compteurs exacts après ajout et retrait.

### S2 · P0 · Unifier la validation de publication · 1 à 2 j

- [ ] Partager une seule décision de validation entre bouton, raccourci, import et traitement serveur. Vérifier syntaxe JSON, type reconnu, schéma, références et anomalies LaTeX bloquantes.
- [ ] Séparer les erreurs bloquantes des avertissements éditoriaux. Afficher le chemin et rendre le message cliquable. Calculer l’état « Validé » à partir du rapport de la version publiée.
- [ ] **Recette** — JSON tronqué, type inconnu, quiz sans réponse correcte, formule non fermée ou chemin manquant empêchent toute écriture. Une traduction manquante reste visible en avertissement.

### S3 · P0 · Enregistrer un brouillon sans publier · 2 à 3 j

- [ ] Affecter Ctrl/Cmd + S à la sauvegarde du brouillon. Réserver « Publier » à une action explicite après comparaison des changements. Confirmer les retraits avec le nom de la ressource concernée.
- [ ] Enregistrer dans IndexedDB après une courte pause, par administrateur et chemin, le texte exact même invalide, la version de départ et la date. Prévoir reprise après reconnexion au même compte, abandon explicite et expiration documentée.
- [ ] Signaler l’échec d’écriture locale et conserver l’avertissement de fermeture si le brouillon n’a pas été enregistré. Ne montrer aucun brouillon d’un autre compte.
- [ ] **Recette** — Saisir un JSON incomplet, changer de fichier, recharger, expirer la session et se reconnecter. Retrouver le texte exact. Ctrl/Cmd + S ne rend rien visible aux élèves.

### S4 · P0 · Confirmer la version réellement publiée · 2 à 4 j

- [ ] Distinguer « Brouillon enregistré », « Envoi en attente », « Synchronisé », « Conflit » et « À reprendre ». Attendre l’accusé du serveur correspondant à la version affichée.
- [ ] Donner un identifiant stable à l’opération et transmettre la révision de départ. Refuser un écrasement concurrent silencieux. Proposer la comparaison des deux versions et conserver le brouillon.
- [ ] Préserver le lot jusqu’à confirmation, y compris lors d’une fermeture. Vérifier depuis un compte élève de test que le contenu publié correspond à l’aperçu. Permettre de restaurer la version précédente.
- [ ] **Recette** — Couper le réseau après l’envoi, répéter la requête et modifier le même fichier sur deux PC. Une opération répétée produit une seule publication. Une réponse ancienne ne valide jamais un brouillon plus récent.

### S5 · P1 · Ouvrir le bon document depuis toutes les pages admin · 1 à 1,5 j

- [ ] Mutualiser l’ouverture depuis Catalogue, Publications et le Studio. Résoudre le chemin, sélectionner la classe et le chapitre, charger le manifeste, déplier la bonne ligne et actualiser l’URL.
- [ ] Ignorer une réponse tardive devenue obsolète. Si le document est absent, afficher le chemin et proposer une nouvelle tentative. Ne jamais afficher l’ancien document sous le nouveau titre.
- [ ] **Recette** — Ouvrir successivement deux classes contenant un même identifiant de chapitre, recharger, revenir en arrière puis ouvrir une adresse absente. Vérifier le titre, le sélecteur, la ligne active et l’aperçu.

### S6 · P1 · Réconcilier les diagnostics Express · 0,5 à 1 j

- [ ] Utiliser `express::all_blanks` pour les documents Express dans `op_studio_audit`. Conserver le calcul du format classique. Relier une erreur au bloc exact et séparer les remarques de traduction.
- [ ] **Recette** — Obtenir 67 trous aux deux endroits pour « Arithmétique dans Z ». Tester les trous nommés, anonymes, dans les solutions et les expressions imbriquées.

### S7 · P1 · Fluidifier le travail sur grand écran · 1,5 à 2,5 j

- [ ] Conserver l’édition immédiate. Regrouper les mises à jour coûteuses de l’aperçu après une pause de saisie, annuler les résultats périmés et recalculer le bloc modifié lorsque c’est possible.
- [ ] Ajuster les espacements de la barre LaTeX actuelle et autoriser le retour à la ligne de ses commandes dans leur ordre initial. Préserver Ctrl/Cmd + B pour le catalogue selon le contexte de saisie et documenter les raccourcis.
- [ ] Sur les autres pages admin, vérifier les totaux du tableau de bord, les filtres du pilotage, l’ouverture du portfolio, les états vides et erreurs, le journal et la cohérence après synchronisation.
- [ ] **Recette** — À 1 280, 1 366, 1 440 et 1 920 px, zoom 100 et 125 %, vérifier la fiche de 75 blocs. Aucun saut du curseur. Viser moins de 100 ms entre frappe et affichage pour 95 % des frappes et moins de 350 ms pour l’aperçu après la pause.

**Repères techniques du Studio**

| Travaux | Fichiers et fonctions à examiner |
|---|---|
| S1–S2 | `mathix_frontend/src/studio_ops.rs`, `store.rs` (`publish_override`), `json_engine/src/studio.rs` (`op_studio_audit`), `schemas.rs` |
| S3–S4 | `views/studio.rs` (`park_draft`, `open_doc`), `student.rs`, `assets/js/wasm-host.js` (`persistOutbox`, `flushCloudPush`), `api/sync.js`, `api/_store.js` |
| S5 | `views/admin.rs`, `lib.rs` (`navigate_to`), `studio_ops.rs`, `sync.rs` |
| S6–S7 | `json_engine/src/{express,studio}.rs`, `views/studio_express.rs`, `studio_ops.rs` (`sync_studio_preview`), `assets/css/studio.css` |

## 6. Hors ligne et synchronisation

### F1 · P0 · Garantir la disponibilité annoncée d’une classe · 2 à 3 j

**Constat.** Le build produit `public/data/offline-packs.json`, avec les versions, les tailles et les fichiers de chaque classe. Le service worker redécouvre les chemins séparément, ignore certaines erreurs 404 et enregistre un état daté même en cas d’échec. L’interface interprète la présence de cet état comme une disponibilité hors ligne.

- [ ] Utiliser l’index généré comme référence commune du téléchargement. Distinguer les fichiers obligatoires des index facultatifs. Inclure les figures locales et les ressources communes. Indiquer les éventuels médias externes indisponibles sans réseau.
- [ ] Préparer la nouvelle version séparément, vérifier les réponses et le contenu, puis basculer seulement si le lot obligatoire est complet. Conserver la dernière version complète si la mise à jour échoue.
- [ ] Afficher « En téléchargement », « Incomplet », « Disponible » ou « Mise à jour en attente ». Conserver le nombre de fichiers manquants et proposer de reprendre uniquement ces fichiers. Traiter explicitement le stockage insuffisant.
- [ ] **Recette** — Simuler un fichier obligatoire en 404, une réponse HTML à la place du JSON, une coupure à mi-parcours et un stockage plein. Vérifier l’absence de faux succès. Reprendre, fermer l’application, activer le mode avion et ouvrir un contenu jamais consulté dans chaque classe.

**Fichiers** — `scripts/offline-packs.mjs`, `sw.js` (`cacheClassPack`, `refreshSavedPacks`), `assets/js/offline.js` (`renderPwaBox`).

### F2 · P0 · Préserver le travail entre téléphone, tablette et PC · 2 à 4 j

**Risque à reproduire.** La file locale distingue actuellement les rôles élève et administration. Le traitement retire les éléments de la file mémoire avant confirmation. La fermeture pendant l’envoi et le changement d’utilisateur sur un appareil partagé nécessitent des tests dédiés.

- [ ] Associer chaque lot à son propriétaire et à son identifiant d’opération. Séparer les données en attente et en cours d’envoi. Garder une copie durable jusqu’à confirmation et ne jamais réattribuer une file au compte suivant.
- [ ] Tester la reprise après expiration de session et l’ordre des écritures. Fusionner les événements par identifiant, préserver les tentatives, distinguer progression locale et progression synchronisée.
- [ ] Afficher une indication discrète si la synchronisation est en retard. Prévoir une reprise manuelle après plusieurs échecs. Limiter les journaux techniques aux données nécessaires au diagnostic.
- [ ] **Recette** — Terminer un quiz hors ligne, fermer immédiatement, rouvrir puis reconnecter le même compte sur deux appareils. Vérifier le score, les réponses, le déblocage et l’absence de doublon. Changer ensuite de compte sur la tablette et vérifier l’isolation.

**Fichiers** — `assets/js/wasm-host.js` (`restoreOutbox`, `persistOutbox`, `flushCloudPush`), `mathix_frontend/src/sync.rs`, `api/_store.js` et `tests/sync_*.test.mjs`. Mutualiser le mécanisme d’accusé de réception avec S4.

## 7. Contrôles automatiques et recette finale

### Q1 · P0 · Rétablir un audit reproductible · 0,5 à 1 j

- [ ] Reproduire l’échec actuel avec `node scripts/rewards-meta.mjs --check`. Comparer les classes et chapitres de la sortie générée avec les quatre classes actives. Régénérer puis relire le changement avant intégration.
- [ ] Utiliser `node scripts/audit.mjs` pour l’audit complet. Le script `npm run audit` actuel vérifie seulement la syntaxe du serveur. Renommer cette vérification ou lui attribuer un nom explicite et raccorder l’audit complet à la livraison.
- [ ] Automatiser le contrôle de tous les liens du catalogue, des compteurs, des fichiers générés et des références du service worker. Échouer sur un chemin obligatoire manquant. Produire des avertissements éditoriaux séparés.
- [ ] **Recette** — Un dépôt préparé à partir des sources passe deux audits consécutifs sans modification inattendue. Une référence supprimée dans un jeu de test est détectée.

### Q2 · P1 · Conserver une recette rejouable · 2 à 3 j

Créer des tests navigateur versionnés dans le dépôt avec des comptes et des données temporaires. Séparer les tests rapides de chaque modification et la matrice complète avant livraison. Conserver les captures d’échec et le scénario de reproduction.

| Scénario | Actions à exécuter | Résultat attendu |
|---|---|---|
| Invité | Choisir une classe, ouvrir le chapitre offert, tenter un second chapitre, revenir | Quota expliqué, retour au bon chapitre, aucune boucle |
| Élève connecté | Lire une fiche, quitter puis reprendre, commencer un quiz, corriger les erreurs | Progression exacte, tentative conservée, activité suivante disponible |
| Classe incomplète | Ouvrir le quiz par URL directe sans fiche ou sans exercice | Action de remplacement utilisable en français et en arabe |
| Examens et problèmes | Filtrer, ouvrir une session, consulter le cadre, revenir par geste et bouton | Onglet, filtre, année et focus restaurés |
| Accessibilité | Tester clavier, texte à 200 %, thème sombre, arabe et lecteur d’écran | Libellés compréhensibles, ordre logique, aucune action coupée |
| Hors ligne | Interrompre le téléchargement, reprendre, relancer en mode avion | État exact et ressources obligatoires accessibles |
| Deux appareils | Modifier hors ligne, rétablir le réseau, changer de compte | Fusion sans perte, compteurs stables, aucun mélange de comptes |
| Admin PC | Du tableau de bord au portfolio, puis du catalogue au Studio | Totaux justes, bon document, historique fonctionnel |
| Studio PC | Saisir un fichier invalide, annuler, rétablir, recharger et corriger | Brouillon récupérable, état de validation exact, aucune publication implicite |
| Publication isolée | Créer, importer, envoyer deux fois, simuler un conflit puis restaurer | Une seule version effective, compteurs cohérents et rendu élève fidèle |

**Écrans à couvrir**

- Téléphones de 320, 375, 390 et 430 px, tablettes de 768, 820 et 1 024 px, en portrait et paysage. Contrôle tactile final sur un iPhone, un appareil Android et une tablette disponibles.
- PC de 1 280, 1 366, 1 440 et 1 920 px pour l’administration. Vérifier le zoom, les raccourcis, le défilement, l’aperçu et les menus à la souris.
- Critères communs — aucun débordement de page, défilement local possible pour une formule longue, aucun recouvrement par le clavier ou les barres fixes, aucune erreur JavaScript non traitée dans les scénarios de recette.

### Commandes de vérification proposées

Depuis la racine du dépôt, dans une copie de travail isolée pour les commandes qui régénèrent les fichiers.

```sh
# Diagnostic initial en lecture seule
node scripts/rewards-meta.mjs --check
node scripts/audit.mjs

# Correction prévue dans Q1, puis contrôle du changement
node scripts/rewards-meta.mjs
git diff -- public/data/rewards-meta.json
node scripts/rewards-meta.mjs --check

# Validation des sources et tests
npm run lint
npm test
npm run test:rust

# Reconstruction après modification des moteurs et des interfaces
npm run build:rust -- --wasm-only
node scripts/build.mjs
node scripts/audit.mjs
git diff --check
```

La suite Rust complète et les tests sur appareils font partie de la recette à venir. Les résultats déjà observés en section 1 couvrent un périmètre plus restreint.

## 8. Charge, organisation et mise en service

| Lot | Charge technique indicative | Dépendance essentielle |
|---|---:|---|
| Interface et navigation E1 à E5 | 5 à 8 j | Métadonnées de disponibilité et jeux de test |
| Qualité du catalogue C1 | 3 à 5 j | Règles de classement validées par un enseignant |
| Moteurs M1 et M2 | 4 à 6 j | Identifiants et règles d’accès partagés |
| Administration PC S1 à S7 | 10 à 17 j | Instance isolée pour tester les publications |
| Hors ligne et synchronisation F1 et F2 | 4 à 7 j | Coordination du mécanisme de confirmation avec S4 |
| Audit et recette automatisée Q1 et Q2 | 2,5 à 4 j | Jeux de données temporaires et navigateurs de test |
| **Socle P0 et P1** | **28,5 à 47 j** | **Charge cumulée, à réévaluer après le pilote** |
| Remédiation M3, option P2 | 2 à 4 j | Notions fiables sur le pilote C2 |

Le chiffrage exclut la réécriture et la validation pédagogique de C2, les délais de mise à disposition des appareils et la recette physique. Les tâches parallèles réduisent le délai calendaire. La durée réelle dépend des personnes disponibles et des résultats du pilote.

### Répartition possible du travail entre agents

| Responsable | Mission | Livrable à transmettre |
|---|---|---|
| Agent interface élève et sous-agent parcours | E1 à E5 | Captures comparables, tests de retour et d’accessibilité |
| Agent Studio PC | S1 à S7 | Scénarios de création, reprise, validation et publication sur données temporaires |
| Agent moteurs et pédagogie | C1, M1 à M3 avec relecture enseignante | Cas de décision, historique compatible, règles de priorité testées |
| Agent fiabilité | F1 et F2 | Tests de coupure, reprise, cache incomplet et synchronisation multiappareil |
| Responsable intégration | Q1 et Q2, coordination de C2 | Audit consolidé, revue des modifications communes, décision de livraison |

Les modifications de `wasm-host.js`, `store.rs`, `lib.rs` et `sync.rs` sont à coordonner par fonction. Une seule intégration finale régénère les fichiers minifiés et WASM à partir des sources réunies.

### Feu vert de livraison

- [ ] Tous les P0 du périmètre livré sont corrigés, testés et relus. Le rapport d’audit complet ne contient aucune erreur.
- [ ] Le pilote de sept ressources a été relu. Les autres signalements ont une décision ou un responsable et une date de revue. Aucun contenu confirmé générique ne valide automatiquement une compétence.
- [ ] Les parcours téléphone, tablette et Studio PC ont été vérifiés. Les objectifs de latence ont été mesurés sur une configuration documentée.
- [ ] Le chargement lent, la perte réseau, la fermeture, la reconnexion et la publication concurrente ont été testés en environnement isolé.
- [ ] La version précédente de l’application, les manifestes et les documents publiés sont récupérables. Une restauration a été répétée sans effacer les progrès ou les brouillons.
- [ ] Déployer d’abord sur une classe pilote autorisée. Contrôler les erreurs de navigation, la reprise des tentatives, les échecs de synchronisation et les retours enseignants avant extension. Suspendre l’extension en cas de perte de données, de publication incohérente ou de faux état hors ligne.
