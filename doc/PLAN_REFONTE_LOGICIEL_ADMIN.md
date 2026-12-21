# Mathix Admin — Plan d’harmonisation visuelle de l’existant

**PC uniquement · 20 décembre 2026 · Plan de retouches**

## 1. Périmètre

Conserver les huit rubriques, leur ordre, les écrans, la disposition des zones, les boutons, leurs libellés et leurs actions. L’objectif est de faciliter la lecture et de donner à tous les écrans le même niveau de finition.

**Aucun nouvel objet d’interface.** Ne créer ni bouton, ni icône, ni carte, ni onglet, ni menu, ni panneau, ni raccourci. Ne supprimer, déplacer ou masquer aucune commande pour faire tenir la mise en page. Les adresses, les parcours, la logique métier et les données restent inchangés.

Les modifications proposées portent exclusivement sur les polices, corps, graisses, interlignes, dimensions, couleurs, marges, alignements, bordures, ombres et états visuels existants. L’aperçu élève du Studio conserve les styles du lecteur élève.

## 2. Mesures actuelles et corrections proposées

Les valeurs actuelles ont été relevées dans les styles calculés par Edge à 1 440 × 900, thème clair par défaut, sur une instance locale. Les hauteurs sont celles des éléments rendus. Les valeurs cibles sont des points de départ à vérifier à plusieurs largeurs et niveaux de zoom.

### Typographie

Conserver **Plus Jakarta Sans** pour l’interface et **IBM Plex Mono** pour les identifiants, les chemins et le code. Garder les polices mathématiques et arabes du contenu pédagogique. Employer les graisses 400 pour la lecture, 500 pour les commandes ordinaires et 600 pour les titres, les valeurs et la sélection active.

| Élément existant | Corps actuel | Corps / interligne proposés | Graisse |
|---|---:|---:|---:|
| Titre de page | 23 px | 22 / 28 px | 600 |
| Titre de section | 15 px | 16 / 22 px | 600 |
| Chiffres du tableau de bord et du suivi | 27 et 25 px | 26 / 32 px | 600 |
| Cellules de tableau | 13,5 px | 14 / 20 px | 400 |
| En-têtes de colonnes | 11,5 px | 12 / 16 px | 600 |
| Explications sous les indicateurs | 11,5 px | 12 / 18 px | 400 |
| Entrées de navigation | 13,5 px | 14 / 20 px | 500, sélection 600 |
| Catalogue et plan du Studio | 12,2 et 12,5 px | 13 / 18 px | 500, sélection 600 |
| Champs du suivi et de l’éditeur | 13,5 et 12,8 px | 14 / 20 px | 400 |
| Diagnostic du Studio | 11,5 px | 12 / 18 px | 400 |

- [ ] Aligner sur une même ligne de base les libellés et les chiffres. Utiliser des chiffres de largeur fixe pour les scores, dates, durées et pourcentages.
- [ ] Garder les capitales pour les petits en-têtes qui les utilisent déjà. Limiter leur espacement à 0,04 em.
- [ ] Éviter de réduire la police pour faire tenir un intitulé long. Autoriser le retour à la ligne dans la zone existante si nécessaire.
- [ ] Vérifier les accents, les titres en arabe et les formules dans les libellés. Aucun caractère ne doit être rogné en haut ou en bas.

### Boutons, champs et proportions

Adapter la taille à la fonction et à l’espace disponible. Deux commandes de même niveau et dans le même contexte doivent avoir la même hauteur, le même arrondi et un texte aligné.

| Élément existant | Mesure actuelle | Cible proposée | Texte et coins |
|---|---|---|---|
| Barre supérieure | 52 px | Conserver 52 px | Centrage vertical |
| Boutons Session, Synchroniser, Espace élève | 30 px | Conserver 30 px | 13 px, rayon 6 px |
| Entrée de navigation repliée | 36 px | Conserver 36 px | Icône centrée, rayon 6 px |
| Commandes dans les lignes de tableau | 28 px | Conserver 28 px | 12 px, rayon 6 px |
| Enregistrer le suivi | 42 px | 36 px | 13 px, graisse 600, rayon 6 px |
| Publier dans la barre du Studio | 30 px | 32 px | 13 px, graisse 600, rayon 6 px |
| Outils LaTeX | 24 px | 26 px | 12 px, rayon 5 px |
| Champs sur une ligne du suivi et du Studio | 38 px, rayons de 9 à 10 px | 36 px minimum | 14 px, rayon 6 px |
| Ligne du catalogue Studio | 29 px | 30 px minimum | 13 px, rayon 6 px |

Le bouton Publier reste compact pour s’intégrer dans sa barre. Enregistrer le suivi s’aligne sur les champs du formulaire. Les commandes de tableau et de la barre supérieure gardent leur hauteur actuelle. Les hauteurs cibles deviennent des minima si le zoom ou le texte impose plus de place.

**Rythme d’espacement** — 4 px entre éléments étroitement liés, 8 px entre icône et texte, 12 px entre champs associés, 16 px à l’intérieur des cartes existantes, 24 px entre sections. Aligner les premières colonnes, les titres et les bords de tableau sur les mêmes repères. Conserver une bordure de 1 px et un rayon de 8 px pour les grandes surfaces existantes. Réduire les différences d’ombre entre des éléments de même niveau.

## 3. Couleurs et contraste

Réutiliser les variables de thème de `assets/css/tokens.css`. Les couleurs ci-dessous correspondent à la palette Encre existante. Respecter les autres palettes déjà sélectionnables. Éviter de recopier les codes couleur dans chaque composant.

| Utilisation | Variable existante | Clair | Sombre |
|---|---|---|---|
| Fond de travail | `--bg` | `#FFFFFF` | `#111216` |
| Champs et surfaces | `--surface` | `#FFFFFF` | `#15161B` |
| Fond secondaire | `--surface-recessed` | `#F8F7F4` | `#18191E` |
| Titres et texte principal | `--ink` | `#14161C` | `#ECEDF1` |
| Aides et métadonnées | `--muted` | `#5B6171` | `#A2A7B5` |
| Séparateurs décoratifs | `--line` | `#E4E2DC` | `#2A2C33` |
| Commande principale et sélection | `--accent` | `#3B4FD8` | `#8E9BFF` |
| Texte sur fond d’accent | `--on-accent` | `#FFFFFF` | `#111216` |
| Résultat positif | `--ok` | `#1E7A50` | `#4CC38A` |
| Avertissement | `--gold` | `#76532A` | `#E2C08F` |
| Erreur | `--err` | `#C62828` | `#FF7A70` |

- [ ] Harmoniser les gris actuellement différents de la barre, des en-têtes de tableau, des outils LaTeX et du diagnostic. Employer le fond secondaire lorsque leur rôle est identique.
- [ ] Utiliser le même couple `--accent-soft` et `--accent` pour une sélection dans la navigation et dans le catalogue. Garder la graisse active et les repères existants.
- [ ] Dans le Studio, distinguer visuellement les remarques de traduction des erreurs bloquantes. Le style `.st-xp-warn` utilise actuellement le rouge des erreurs.
- [ ] Viser un contraste de 4,5 pour 1 pour les textes ordinaires et de 3 pour 1 pour les contours indispensables à l’identification d’une commande. Renforcer localement le contour d’un champ si le séparateur décoratif est trop pâle.
- [ ] Préserver le focus clavier. Le survol, la sélection et la désactivation restent discernables sans variation de taille ni saut de ligne.

## 4. Retouches sur les huit rubriques existantes

| Rubrique | Travail visuel à effectuer | Vérification |
|---|---|---|
| Tableau de bord | Aligner les cinq indicateurs, leurs valeurs et leurs légendes. Équilibrer les marges du bandeau technique et du tableau | Les nombres et les titres partagent leur ligne de base. Les deux boutons de chaque classe sont alignés |
| Suivi élèves | Accorder la taille des indicateurs à celle du tableau de bord. Uniformiser les champs, la date, le texte d’aide et le bouton du formulaire | Le haut du formulaire est aligné avec le haut des indicateurs. Les libellés longs restent lisibles |
| Notifications | Harmoniser les champs de rédaction, le sélecteur de priorité et les bordures de l’annonce en cours | Le titre et les champs suivent une grille régulière. La commande de diffusion reste à sa place |
| Journal | Régulariser les hauteurs de ligne, les dates et les contrastes des descriptions | Les dates sont alignées, les textes longs restent complets |
| Studio éditorial | Accorder le catalogue, le plan, les outils, les champs et le diagnostic. Ajuster la couleur des remarques | Les commandes existantes restent accessibles et la typographie de l’aperçu élève est intacte |
| Catalogue & Audit | Aligner recherche, titres, icônes de dossier et compteurs. Atténuer les pointillés décoratifs de la zone vide | Le titre, la recherche et la première ligne ont un bord gauche commun |
| Publications | Accorder le titre, la version, le chemin, les dates et les boutons existants | Le nom du document domine le chemin technique. Le retrait reste distinct de l’action ordinaire |
| Utilisateurs | Harmoniser les filtres, noms, statuts, colonnes et fenêtres de dossier existantes | Les noms longs n’écrasent pas les commandes. Les statuts gardent leur texte et leur sens |

**Éléments communs** — Conserver les largeurs actuelles de navigation de 244 px et 60 px. Corriger la position des infobulles existantes lorsqu’elles recouvrent un titre ou une ligne sélectionnée. Conserver l’ordre et le comportement des commandes de session. Appliquer les mêmes règles de police et de contraste à l’écran de connexion.

### Cas particulier du Studio sur PC

1. Conserver l’arborescence, les modes Éditeur, Côte à côte, Aperçu et JSON, la barre d’outils, le plan et le diagnostic.
2. À 1 280 px en mode côte à côte, vérifier la dernière commande LaTeX. Ajuster d’abord les marges internes et l’espacement. Si nécessaire, autoriser un retour à la ligne dans la barre actuelle, en conservant l’ordre des outils.
3. Ramener les tailles dispersées de 11,5 à 12,8 px aux valeurs de référence de 12 et 13 px. Vérifier que les messages de diagnostic restent lisibles pendant la saisie.
4. Conserver la largeur du document, le positionnement des zones, la sélection et le défilement. Limiter les styles admin aux commandes du Studio, en excluant le contenu de `.st-preview`, `#xp`, `#les` et KaTeX.

## 5. Mise en œuvre et contrôle

| Étape | Travail | Charge indicative |
|---|---|---:|
| 1 · Références | Capturer les mêmes écrans et états avant retouche en clair et sombre | 0,5 j |
| 2 · Styles communs | Corriger typographie, contrastes, formulaires, navigation et alignements dans `assets/css/views.css` | 1 à 1,5 j |
| 3 · Studio | Accorder les styles spécifiques dans `assets/css/studio.css` et contrôler la barre LaTeX | 0,5 à 1 j |
| 4 · Recette | Comparer les huit rubriques, la connexion et les fenêtres existantes. Vérifier les actions et l’aperçu | 0,5 à 1 j |

**Estimation visuelle de 2,5 à 4 jours-personne.** La précédente estimation de réorganisation fonctionnelle est retirée du périmètre. Les corrections internes de sauvegarde, de synchronisation ou de validation relèvent du [plan général](PLAN_AMELIORATION_ET_RECTIFICATION.md) et ne conditionnent pas le choix des styles.

### Garde-fous techniques

- [ ] Modifier les règles CSS à leur source. Éviter les surcharges globales sur `.btn`, `.inp`, `.modal` et `table` communes aux élèves. Utiliser les sélecteurs admin existants.
- [ ] Préserver les polices, les palettes et les variables partagées. Ne modifier ni les vues Rust, ni les scripts JavaScript, ni les actions ou les données pour ces retouches.
- [ ] Réutiliser les effets existants. Harmoniser les durées de survol et de focus autour de 120 à 150 ms, sans animation supplémentaire ni déplacement de la cible.
- [ ] Lors de la réalisation, régénérer les styles distribués avec `node scripts/build.mjs`. Contrôler les fichiers générés et vérifier qu’aucun changement fonctionnel ne s’est glissé dans le lot.

### Critères de validation avant et après

- [ ] Comparer les mêmes données et le même état à 1 280, 1 366, 1 440 et 1 920 px, en clair et en sombre. Vérifier les zooms de 100, 125 et 150 %.
- [ ] Comparer pour chaque vue la liste ordonnée des boutons, liens, champs et actions. Aucun ajout, retrait, renommage, changement de destination ou d’ordre de tabulation.
- [ ] Vérifier que les éléments actifs, survolés, désactivés et ciblés au clavier restent identifiables. Aucun texte coupé, aucune superposition persistante ni nouvelle barre de défilement de page.
- [ ] Tester une liste vide, une liste remplie, un nom long, un intitulé arabe et une formule mathématique. Vérifier les fenêtres de dossier et les formulaires.
- [ ] Comparer la même fiche dans l’aperçu Studio et dans l’espace élève à largeur identique. Les styles de gestion ne modifient ni le lecteur ni les formules.

**Livrable attendu** — Des captures comparatives des écrans existants et un relevé des styles modifiés. La validation finale porte sur la cohérence de l’ensemble et la conservation de chaque commande.
