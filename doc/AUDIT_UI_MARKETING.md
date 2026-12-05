# Audit UI & marketing — Mathix (espace élève, PWA)

> Regard croisé « design produit » et « marketing ». Méthode : 11 écrans capturés dans Chromium
> (connexion FR/AR, tableau de bord clair/sombre/AR/mobile 390 px, quiz, fiche, paramètres,
> palettes Atelier et Minéral sombre), contrastes WCAG calculés par le navigateur pour les
> 4 palettes × 2 thèmes, et mesures statiques sur les 10 feuilles CSS (510 Ko de sources).

---

## 1. Verdict

Mathix a une **vraie direction artistique** : un univers « cahier de maths éditorial » (serif
de titrage, papier quadrillé, Q rouges, surligneur jaune), quatre palettes travaillées en
`oklch`, un mode sombre soigné et un RTL arabe correctement typographié. Le socle (jetons de
couleur, `light-dark()`, échelle fluide) est au-dessus de la moyenne des plateformes éducatives.

Ce qui empêche le rendu d'être « premium » tient à **l'exécution plus qu'à l'intention** :
1. **Première impression cassée** : le logo de la page de connexion est une image absente du
   dépôt → texte alternatif superposé, illisible (FR et AR).
2. **Texte trop petit** : 63 % des textes visibles du tableau de bord font moins de 12 px.
3. **Deux systèmes typographiques concurrents** (11 familles chargées) et 130 tailles de police
   différentes : pas d'échelle.
4. **Identité de marque empruntée** : la palette par défaut s'appelle « Quizlet » dans
   l'interface et reprend ses couleurs exactes.
5. **Fonds trop chargés** sur la connexion (anneaux concentriques à fort contraste + confettis).

| Axe | Note | Commentaire |
|---|---|---|
| Système de couleurs (jetons, palettes, sombre) | 8/10 | Excellente base ; jaune/or et vert sous le seuil AA sur la palette par défaut ; 194 couleurs codées en dur hors jetons. |
| Typographie | 5/10 | Belles polices, mais trop nombreuses, sans échelle, tailles trop petites. |
| Couches & arrière-plans | 6/10 | Raffinés en clair, bruyants sur la connexion, coûteux sur mobile d'entrée de gamme. |
| Hiérarchie & lisibilité des écrans | 7/10 | Programme et quiz très clairs ; fiche riche mais chargée (5 couleurs d'accent). |
| Mobile / tactile | 6/10 | Barre d'onglets inférieure réussie ; 36 cibles tactiles < 40 px sur le tableau de bord. |
| Cohérence FR / AR | 6/10 | RTL propre ; mais la palette et les couleurs des pastilles changent avec la langue. |
| Marque & marketing | 4/10 | Pas d'identité propre, logo illisible en petit, aperçu de partage faible, accès invité caché. |

---

## 2. Couches et arrière-plans

**Empilement actuel (de bas en haut)** :

| Couche | Rôle | Remarque |
|---|---|---|
| `body` | 2 lueurs radiales fixes (`--bg-glow-1/2`) | Subtil, réussi. |
| `.sheet` | Grain SVG (`feTurbulence`) ou trame de points 20 px selon la vue | La trame de points du programme est élégante. |
| `.paint` | 2 halos de 48–54 vmax, `filter: blur(84px)`, animés 32 s en boucle | **Coûteux** : flou de grande surface recalculé en continu ; sur Android d'entrée de gamme (cible réelle des élèves), c'est de la batterie et des saccades au défilement. |
| Vue quiz | anneaux concentriques `::before/::after` | Discrets, cohérents avec la marque. |
| Connexion | motif d'anneaux en mosaïque + confettis (paint worklet) dans la carte | **Trop contrasté** : le fond lutte avec le formulaire, et les confettis réduisent la lisibilité des champs. |
| Fiche | papier quadrillé dans la carte | Identité forte, adaptée au sujet. |

**Défauts corrigés dans ce lot** (sans changement d'intention visuelle) :
- 5 déclarations `opacity: light-dark(…)` étaient **invalides** (`light-dark()` n'accepte que des
  couleurs) et ignorées par le navigateur : la trame, les halos et les anneaux du quiz
  s'affichaient à 100 % au lieu des 28–75 % voulus. Remplacées par un jeton numérique `--dark`
  (0 en clair, 1 en sombre). Même correction pour deux `box-shadow: light-dark(…)`.
- Les palettes Atelier, Minéral et Manuscrit héritaient des **lueurs indigo/or** de la palette
  par défaut (halo bleu visible en Minéral sombre). Les lueurs dérivent désormais de l'accent de
  la palette active.

**Recommandations** :
1. Sur mobile (`max-width: 720px`) et avec `prefers-reduced-motion`, figer `.paint` (pas
   d'animation) ou le remplacer par un dégradé statique sans `filter: blur`.
2. Connexion : baisser le motif d'anneaux à ~30 % de son contraste actuel (ou le limiter au
   pourtour avec un masque radial comme `.sheet`), et retirer les confettis de l'intérieur de la
   carte (les garder autour, s'ils sont voulus).
3. Règle simple : **une seule texture par écran** (trame *ou* grain *ou* anneaux), jamais deux.

---

## 3. Couleurs

### 3.1 Forces
- Jetons sémantiques clairs (`--bg`, `--surface`, `--ink`, `--muted`, `--accent`, `--ok`, `--err`,
  `--g/--bl/--v/--am/--r`), 4 palettes cohérentes, mode sombre dédié par palette.
- Contrastes mesurés : texte principal entre 10:1 et 18:1, texte secondaire ≥ 5,6:1 partout,
  accent ≥ 4,9:1 partout. Minéral et Manuscrit sont exemplaires (≥ 5:1 sur tous les couples).

### 3.2 Problèmes

| Problème | Mesure | Correctif |
|---|---|---|
| Or/ambre (`--gold`, `--am`) sur blanc, palette par défaut | **3,16:1** (échec AA texte) | Foncer à `#9a6a00` (4,7:1) pour le texte ; garder `#ffcd1f` pour les aplats. |
| Vert succès (`--ok`) sur blanc, palette par défaut | 4,34:1 (échec AA petit texte) | `#0f7a57` (5,3:1). |
| Couleurs codées en dur hors jetons | 194 hex distincts, ~560 `rgba()` | Les remplacer progressivement par `color-mix(in oklch, var(--accent) X%, transparent)` ; exemples : l'indigo `rgba(66,85,255,…)` en dur dans `components.css`, `views.css`, `exercise.css` ne suit pas la palette choisie. |
| Pastilles de langue | FR = dégradé indigo codé en dur, AR = dégradé vert codé en dur | Utiliser l'accent de la palette active pour les deux : la langue n'est pas une couleur. |
| Changement de palette imposé par la langue | passer en arabe force la palette Minéral | L'élève arabophone n'a pas la même marque que l'élève francophone. Garder la palette choisie, quelle que soit la langue. |
| Blocs sombres dupliqués | chaque palette sombre est écrite 2 fois (`@media` + `[data-theme=dark]`) | Une seule source (ex. `@custom-media` au build, ou bascule JS qui pose toujours `data-theme`). |
| Fiche : 5 accents simultanés | rouge (Q, noms), or (A.), jaune (surligneur), indigo (Application), marine | Réserver le rouge aux questions, l'or aux titres de section, et passer les noms propres en gras encre plutôt qu'en rouge. |

---

## 4. Typographie

### 4.1 Constat
- **11 familles Google** chargées sur la page élève : Young Serif, DM Sans, DM Mono, Fraunces,
  Newsreader, Instrument Sans, Cormorant Garamond, Caveat, Gloock, Noto Sans Math, IBM Plex Sans
  Arabic.
- **Deux systèmes parallèles** : coque = Young Serif / DM Sans / DM Mono ; fiches et exercices =
  Newsreader / Instrument Sans / Cormorant / Caveat ; logo = Fraunces. L'élève change de « voix »
  en ouvrant une fiche.
- Polices chargées mais **jamais rendues** : Gloock (secours après Young Serif) ; Noto Sans Math
  (secours après STIX/Cambria, mais téléchargée). Police déclarée **inexistante** :
  « G2 Curve Premium Edition » (`components.css`), qui retombe toujours sur DM Sans. Le jeton
  `--font-inter` désigne en réalité DM Sans.
- **130 valeurs de `font-size`** distinctes, beaucoup fractionnaires (10,5 / 10,8 / 11,2 / 11,4 /
  12,6 / 12,8 px), presque toutes en `px` : elles ignorent l'échelle fluide `--ui-root-fs` et le
  zoom texte du système.
- **Tableau de bord : 109 textes visibles sur 171 font moins de 12 px** (kicker 9,35 px, méta
  « Rappel actif · Offert » 10,8 px, boutons « Lire / Démarrer » 11,2 px).

### 4.2 Système recommandé
| Rôle | Police | Usage |
|---|---|---|
| Titrage | **Fraunces** (déjà le logo) *ou* Young Serif — une seule | Titres d'écran, de chapitre, de fiche |
| Texte & interface | **DM Sans** | Tout le reste, y compris fiches et exercices |
| Chiffres & code | DM Mono | Scores, minuteurs, compteurs |
| Arabe | IBM Plex Sans Arabic | Inchangé |
| Manuscrit (optionnel) | Caveat | Annotations de fiche uniquement |

Gain : −5 familles (≈ 250–400 Ko et 5 requêtes tierces en moins au premier chargement), une voix
unique. Échelle en `rem` : **12 · 13 · 14 · 16 · 18 · 22 · 28 · 36**, avec un plancher de
**13 px pour les méta-informations** et **14 px pour les boutons** sur mobile. Majorer l'arabe de
~6 % (`html[lang=ar] { font-size: 106% }`) : à corps égal, la graphie paraît plus petite.

---

## 5. Lecture écran par écran

**Connexion** (le premier écran de tout nouvel élève)
- Logo cassé (image `public/assets/aistudio/…` ignorée par git) → texte alternatif superposé.
  *Correctif immédiat* : committer l'image, ou revenir au mot-symbole texte `.mx-wordmark`
  (Fraunces + α rouge) qui existe déjà dans le code et ne dépend d'aucun fichier.
- « Accéder sans compte » : **11 px, 15 px de haut**, gris, sous le bouton Google. C'est
  pourtant la porte d'entrée à friction nulle du modèle « 1 chapitre offert ». Le passer en bouton
  secondaire pleine largeur.
- Le sous-titre de positionnement (« Mathématiques · Lycée & Collège ») n'existe qu'en arabe.

**Tableau de bord**
- Hiérarchie du programme excellente (numérotation, fil vertical, chapitre ouvert en accent).
- « Bonjour : » sans prénom, et deux-points dans les titres (« Programme : », « Langue : »,
  « Classe : ») : en français, un titre ne prend pas de deux-points. « Bonjour » seul, ou
  « Bonjour Sara ».
- Barre latérale : icônes seules (boussole bleue, aide or) sans libellé ni info-bulle visible.
- Onglets « Examens / Problèmes / Concours » cadenassés d'emblée : la valeur payante est montrée
  avant d'avoir été comprise. Afficher le nombre de sujets (« 24 examens nationaux ») plutôt
  qu'un cadenas nu.

**Quiz** — l'écran le plus réussi : question lisible, options larges, minuteur discret. La
barre supérieure est rognée en haut (coins coupés au défilement) ; deux notifications peuvent
s'empiler sur les options.

**Fiche** — identité forte et pédagogique (Q rouges, surligneur, quadrillage). Petits défauts
de rendu : espaces parasites autour des passages surlignés (« d' étudier », « entier . ») ; trop
d'accents simultanés (voir §3.2).

**Paramètres** — clair. La palette par défaut affiche **« Quizlet »**.

**Mobile (390 px)** — pas de débordement horizontal, barre d'onglets inférieure efficace.
36 cibles < 40 px (boutons « Lire/Démarrer/Ouvrir » 30 px de haut, bouton thème 32 px) : viser
44 px.

---

## 6. Marketing et marque

1. **Nom de palette et couleurs d'un concurrent** : « Quizlet » est visible dans l'interface et
   les valeurs (`#4255FF`, `#2E3856`, `#F6F7FB`, `#FFCD1F`, `#0A092D`) sont celles de sa charte.
   Risque de marque déposée et, surtout, Mathix ressemble à un autre produit. Renommer la
   palette (« Cobalt », « Classique ») et faire évoluer l'accent vers une couleur propriétaire —
   le **rouge de l'α du logo** est l'actif le plus distinctif de la marque et n'est utilisé nulle
   part ailleurs.
2. **Logo** : mot-symbole serif fin sur dégradé pastel ; illisible à 48 px (icône d'accueil,
   onglet). Prévoir un **monogramme « α »** (rouge sur fond uni) pour l'icône, le favicon et
   l'icône *maskable* (aujourd'hui le même fichier `logo.png` de 423 Ko sert pour « any » et
   « maskable », donc rogné par Android).
3. **Aperçu de partage** (WhatsApp, Instagram, le vrai canal des lycéens) : `og:image` est le
   logo carré en carte `summary`. Produire une image 1200×630 avec la promesse (« Le programme
   du Bac, chapitre par chapitre — cours, quiz, examens nationaux corrigés ») et la passer en
   `summary_large_image` ; ajouter une variante arabe (`og:locale:alternate ar_MA`).
4. **Promesse** : la connexion dit « retrouver tous vos cours, quiz… » (fonctionnel). Formuler un
   **résultat** : « Prépare ton Bac avec les examens nationaux corrigés », et l'afficher dans les
   deux langues.
5. **Couleur du thème PWA** : `theme_color` indigo `#4255FF` dans le manifeste, mais
   `#F6F7FB`/`#0A092D` dans les balises meta ; la barre d'état change de couleur entre le site
   et l'application installée. Aligner sur la couleur de fond.
6. **Preuve et progression visibles** : le programme affiche « 0 % » partout pour un nouvel
   élève (13 fois). Remplacer « 0 % » par « À commencer » tant que rien n'est fait : moins
   décourageant, même information.

---

## 7. Feuille de route (sans nouvel élément d'interface)

| Priorité | Action | Effort |
|---|---|---|
| P0 | ✅ Logo de connexion : repli automatique sur le mot-symbole texte si l'image échoue | fait |
| P0 | « Accéder sans compte » : style conservé à la demande | — |
| P0 | ✅ Or `#9a6a00` (4,7:1) et vert `#0f7a57` (5,3:1) | fait |
| P0 | ✅ « Bonjour » / « Bonjour Prénom », « Programme », titres de Paramètres sans deux-points | fait |
| P1 | ✅ partiel : textes < 12 px du tableau de bord 109 → 15, cibles tactiles < 40 px 36 → 5 ; 🔜 échelle en `rem` globale | 1 j |
| P1 | ✅ partiel : Gloock (jamais rendue) et « G2 Curve » (inexistante) retirées ; 🔜 unifier fiches/exercices | 0,5 j |
| P1 | ✅ Anneaux de connexion adoucis derrière le formulaire, confettis réduits de moitié, halos figés sur mobile | fait |
| P2 | ✅ Palette renommée « Cobalt » (identifiant interne inchangé) ; 🔜 accent de marque propre | 1 j |
| P2 | Remplacer les couleurs codées en dur par des jetons ; pastilles de langue sur l'accent | 1–2 j |
| P2 | Ne plus changer de palette selon la langue | 1 h |
| P3 | ✅ Icône *maskable* dédiée (`icon-maskable-512.png`, zone sûre respectée), `theme_color` aligné ; 🔜 monogramme α, image de partage 1200×630 | 1 j (design) |
| P3 | Unifier les blocs sombres dupliqués ; plafonner les rayons (6 valeurs) et ombres (4 niveaux) | 1 j |

Indicateurs de dette visuelle mesurés aujourd'hui (à suivre) : 130 tailles de police, 47 rayons
de bordure, 99 ombres distinctes, 259 `!important`, 26 points de rupture différents, un
`z-index: 100000`.
