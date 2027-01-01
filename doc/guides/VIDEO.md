# Faire une vidéo interactive

Une vidéo interactive est une page seule, dans un fichier. Le film avance, s'arrête à la fin de chaque chapitre et pose une ou deux
questions. Une bonne réponse le relance. Rien n'est enregistré : le moteur calcule l'image et le son sur l'appareil de l'élève, à la
forme de son écran. La page s'ouvre sans serveur et sans réseau.

Le modèle à suivre est [nombre-i](../../public/lecons/nombre-i/video.json). Pour une leçon dans l'espace, voir
[aire-sphere](../../public/lecons/aire-sphere/video.json) et les [surfaces lisses](MANIM.md#des-surfaces-lisses).
Un chapitre de l'application peut la montrer : voir [Mettre une animation dans un chapitre](#mettre-une-animation-dans-un-chapitre).

```bash
node scripts/video-page.mjs nombre-i
```

Un chapitre seul se construit à part, pour le regarder ou le montrer :

```bash
node scripts/video-page.mjs nombre-i/naissance
```

La commande écrit `dist/video-nombre-i.html` et donne la durée de chaque chapitre. `node --test tests/videos.test.mjs` contrôle toutes les
vidéos de `public/lecons/`.

## Travailler depuis l'admin

L'onglet **Animations & voix** de la console (`/admin/`) réunit tout : le film, sa scène, ses phrases, ses questions et sa voix. Lancer
`npm start` sur l'ordinateur du projet, puis ouvrir `http://localhost:3000/admin/`.

| Partie | Ce qu'on y fait |
|---|---|
| Scène | écrire le code ; le film se relit à chaque frappe, une faute montre sa ligne. Image SVG et vidéo MP4 du chapitre |
| Phrases et voix | changer une phrase sans toucher au code ; l'enregistrer au micro, ou choisir un son |
| Questions | ajouter, ranger et corriger les questions, avec les formules composées sous le champ |
| À retenir, Leçon | les phrases de fin, le titre, l'ordre des chapitres, les mots traduits |

**Enregistrer écrit dans `public/lecons/`.** Si un autre outil a changé le même fichier entre-temps, l'onglet le dit et n'écrase rien. Avant
l'enregistrement, un brouillon reste dans le navigateur. Sous le film, l'onglet signale une phrase trop longue, un chapitre trop court ou une
question manquante.

**En ligne**, l'onglet sert à lire et à préparer : il garde un brouillon et l'exporte. Il n'écrit rien sur le site et n'enregistre pas de voix.

### Enregistrer la voix

1. Ouvrir « Phrases et voix ». La phrase à dire s'affiche en grand, avec les formules écrites en mots.
2. Touche R pour commencer, touche R pour arrêter. Les silences sont coupés, le niveau est réglé, et la phrase suivante vient seule.
3. Une prise trop rapide ou trop lente est signalée : on la réécoute, puis on la refait.
4. Quand toutes les phrases sont dites, « Monter la voix » écrit une piste par chapitre et la cale sur le film.

Une prise porte le nom de son texte. Ajouter une phrase ne dérange pas les autres ; changer une phrase redemande seulement la sienne. Les prises
restent dans `dist/voix-<id>/prises/`, hors du dépôt. Le montage utilise un outil de macOS (`afconvert`).

## Commencer une vidéo

1. Créer `public/lecons/<id>/` avec `video.json`, `commun.py` et une scène par chapitre (`1-….py`, `2-….py`).
2. Copier `commun.py` de `nombre-i` : il contient les couleurs, les outils de dessin et la mise en forme pour les deux écrans.
3. Écrire les scènes, puis les questions. Construire, regarder à 390 px et sur ordinateur.

| Fichier | Ce qu'il contient |
|---|---|
| `video.json` | le titre, les chapitres, les questions, les phrases à retenir |
| `commun.py` | ce qui est lu devant chaque scène |
| `1-….py` | un chapitre, de 25 à 40 secondes |

## Écrire une scène

Une scène est une scène Manim ordinaire ([MANIM.md](MANIM.md)). Trois choses s'y ajoutent.

**La phrase porte son genre.** Une définition s'écrit comme une phrase, dans sa commande. La page l'annonce et la nuit change de couleur.

| On écrit dans `next_section` | L'élève lit |
|---|---|
| `r"\definition{On note $i$ ce nombre : $i^2=-1$.}"` | **Définition 1**, en or |
| `r"\propriete{…}"` | **Propriété 1**, en bleu |
| `r"\application{…}"` | **Application 1**, en mauve : un exemple résolu, ligne par ligne |
| `r"\attention{…}"` | **Attention**, en corail : l'erreur fréquente, et pourquoi c'en est une |

L'annonce est une pastille pleine, en lettres droites, sans icône. Les numéros se suivent d'un chapitre à l'autre et s'écrivent seuls.

Chaque vidéo a au moins une définition, une application et une mise en garde. Une phrase a vingt mots au plus.

**Le résultat se lit à côté.** Sur un écran large, l'image glisse à gauche et la définition, la propriété ou l'application paraît à droite. Une
caméra garde le dessin entier dans sa moitié : elle s'approche d'une petite figure, recule devant une grande et suit ce qui bouge. La scène n'a
rien à faire. Il suffit de ne pas y laisser d'objet inutile, car la caméra le cadre aussi.

**Un calcul s'écrit ligne par ligne.** Après une phrase, chaque ligne est une section :

```python
self.next_section(r"\application{Une pièce à sept côtés est de largeur constante. Son tour mesure $85{,}8$ mm. Quelle est sa largeur ?}")
self.next_section(r"\ligne{P=\pi a}{C’est le périmètre de toute figure de largeur constante.}")
self.next_section(r"\ligne{\iff a=\dfrac{P}{\pi}}{On divise les deux membres par $\pi$.}")
self.next_section(r"\resultat{a\approx 27{,}3\ \text{mm}}{}")
```

- Les signes $=$, $\approx$, $<$ ou $\in$ sont sur une même verticale. Les liens $\iff$ et $\Rightarrow$ ont leur colonne, à gauche. `&` impose l'endroit à aligner.
- Le deuxième texte est **dit par la voix et n'est pas écrit**. Il paraît en petit sous le calcul si la voix est coupée ou absente.
- `\resultat` met la dernière ligne en rouge, sans cadre.
- Cinq lignes au plus. `revoir` compte chaque ligne comme une phrase : viser la dernière montre tout le calcul.

**Une correction se rédige comme au tableau.** Le mot de liaison s'écrit entre crochets. Il se place dans une marge, et tout le reste s'aligne en retrait :

```python
self.next_section(r"\ligne[On a]{\arg(\bar z)\equiv-\dfrac{\pi}{5}\ [2\pi]}{Le reflet change le signe de l’angle.}")
self.next_section(r"\ligne[Or]{l’opposé ajoute un demi-tour}{}")
self.next_section(r"\ligne[Donc]{\arg(-\bar z)\equiv-\dfrac{\pi}{5}+\pi}{}")
self.next_section(r"\resultat{\equiv\dfrac{4\pi}{5}\ [2\pi]}{}")
```

- « On a » pose un fait, « Or » en apporte un autre, « Alors » avance, « Donc » conclut. « Cependant » annonce un piège, en orange.
- Une ligne sans mot prolonge la précédente : elle commence par `=`, `\equiv` ou `\iff`.
- Une ligne peut être une phrase, avec ses formules entre `$…$`.
- Une égalité courte reste sur sa ligne. La page ne la coupe que si la place manque.

**Le cadre est pour ce qui se retient.** La page encadre la définition et la propriété. Un trait part de l'annonce, fait le tour, puis la
phrase se découvre. Le reste n'a pas de cadre. Le mot clé s'écrit `\textbf{…}` : il devient rouge. Un ou deux par phrase suffisent.

**L'image guide, la phrase explique.** Une image montre une seule idée à la fois. Elle suit l'ordre d'un professeur :

1. montrer ce que l'élève sait déjà ;
2. poser la question, avec un « ? » dans l'image, et laisser deux secondes pour chercher ;
3. montrer la réponse par le mouvement ;
4. énoncer le résultat dans son cadre, pendant que l'image pâlit et ne garde que l'essentiel.

**Le modèle à suivre** est [Argument d'un nombre complexe](../../public/lecons/argument/video.json). La leçon s'ouvre sur un problème, construit l'outil, puis revient au problème
pour le résoudre. Son `commun.py` contient la feuille quadrillée, les flèches, les angles et les étiquettes : le reprendre tel quel.

**Une figure plane se pose sur une feuille.** `feuille(O, gauche, droite, bas, haut, U, pas)` trace une ligne par pas et une plus pâle à mi-chemin. Les bords s'effacent,
les axes tombent sur les points de l'écran. Les points du dessin tombent sur les croisements chaque fois que c'est possible.

**Une étiquette garde sa taille à l'écran.** `nom(tex, couleur, place)` l'écrit en 34, et en 30 pour un axe : un peu moins que le texte de la page. Quand l'image s'approche, la méthode
`.etiquette()` la réduit d'autant. Une fraction s'écrit avec `\dfrac`, en 26.

Le chapitre [La naissance de i](../../public/lecons/nombre-i/2-naissance.py) est le modèle. Les autres chapitres de la vidéo ne le suivent pas encore.
[Figures de largeur constante](../../public/lecons/largeur-constante/video.json) montre tout ce qui suit : résultats à côté, repère quadrillé, calculs alignés, point à placer.
Pour des brins qui se croisent, reprendre `dessin` dans [Théorie des nœuds](../../public/lecons/noeuds/commun.py) : le trait de dessous se coupe au bon endroit, même en mouvement.
Pour un solide à faces planes, reprendre `solide` et `dessin` dans [Polyèdres et formule d'Euler](../../public/lecons/polyedres/commun.py).
Un grand sol ou un globe sous d'autres surfaces se met au fond : `.couche("fond")`. Sinon il passe devant elles quand la caméra tourne. Exemples : [Voir la géométrie](../../public/lecons/geometrie/commun.py).
Pour du papier qui se plie en volume, reprendre `pliee` et `facette` dans [Mathématiques du pliage](../../public/lecons/pliage/commun.py).

**Certains mots se traduisent.** Un mot du lexique porte un pointillé. L'élève le touche : il tourne comme une carte et montre l'arabe, puis revient
seul. Le film l'attend. Le lexique est dans `mots`, au début de `video.json` :

```json
"mots": [["réel", "reel"], ["quarts? de tour", "ربع دورة"], ["$\\sqrt{x}$", "الجذر المربع للعدد $x$"]]
```

À droite, un nom sans accent désigne un terme du [lexique de l'application](../../public/data/consignes.json) ; sinon, l'arabe est écrit là. À gauche,
`s?` accepte le pluriel et `$…$` désigne une notation entière. La page souligne trois mots au plus par phrase, les mots clés d'abord.

**L'image prend la forme de l'écran.** Le lecteur écrit `LARGE` dans `commun.py` : la largeur de l'image en unités, de 12,8 à 32. Une droite qui traverse
l'image va de `-BORD` à `BORD`. Chaque point du dessin tombe sur un point de l'écran, jusqu'à la 5K. Si l'appareil peine, la lecture renonce d'abord aux
points en plus, et l'image arrêtée les retrouve.

Sur un téléphone tenu debout, `HAUT` vaut `True` et le cadre fait 8 sur 8,6 unités. Le dessin reste au même endroit, entre -3,8 et 3,8 ; seuls les textes changent de place, avec `ou(large, haut)` :

```python
formule = ecrit("x^2 = 4", 92, IVOIRE, ou((-3.6, 2.4), (0, 3.4)))   # à gauche, ou au-dessus
```

La durée, les phrases, les sons et les points à tirer sont les mêmes dans toutes les formes. Les bords de l'image se fondent dans la page :
garder les textes à une demi-unité du bord.

**Le son se demande par son nom**, avec la commande de Manim `self.add_sound`. Le lecteur le fabrique à cet instant.

| Son | Emploi |
|---|---|
| `"cloche 3"` | un point apparaît, une valeur tombe ; le nombre est la hauteur, de 1 à 15 |
| `"corde 3"` | un trait se trace, un terme arrive |
| `"glisse 1 6 2.4"` | un mouvement : du degré 1 au degré 6, en 2,4 secondes, la durée du mouvement |
| `"souffle 2"` | un décor s'ouvre |
| `"goutte 6"` | un petit changement |
| `"grave"` | quelque chose se perd ou se barre |
| `"accord 4"` | un résultat |
| `"voix-1.mp3"` | un fichier posé à côté de la scène (mp3, m4a, ogg, wav), embarqué dans la page |

Toutes les notes sont dans la même gamme : elles vont ensemble. La nappe change d'accord à chaque phrase, sans rien écrire. La voix est celle de
l'appareil ; le film attend la fin de sa phrase. L'élève choisit entre voix, musique et silence.

**Une voix enregistrée** remplace celle de l'appareil dès que la leçon a toutes ses prises.

1. `node scripts/voix.mjs textes <id>` écrit `dist/voix-<id>/textes.md` : le profil de la voix, puis une ligne à dire par phrase et par question.
2. Enregistrer une prise par ligne (`1-01.wav`, `1-02.wav`…), ou un fichier par chapitre (`1.wav`, `2.wav`…) avec une seconde de silence entre deux lignes.
3. `node scripts/voix.mjs assemble <id> <dossier>` coupe les silences, met tout au même niveau et cale chaque phrase dans `video.json`. Les débits étranges sont listés.

Les mots difficiles s'écrivent comme ils se disent dans [prononciations.json](../../scripts/videos/prononciations.json). Une phrase modifiée demande une nouvelle prise.

## Écrire les questions

Une question porte sur un détail où l'on se trompe vraiment : un signe, une partie imaginaire écrite avec $i$, une solution oubliée. Chaque
erreur prévue reçoit son conseil. Le conseil dit quoi regarder ; il ne donne pas la réponse.

| `type` | Ce que fait l'élève | Champs |
|---|---|---|
| `choix` | touche la bonne réponse | `options` : `x`, `ok` ou `avis` |
| `toucher` | touche toutes les bonnes | `options`, dont plusieurs `ok` |
| `ecrire` | écrit un nombre ou une expression | `avant`, `attend`, `erreurs` (`vaut`, `avis`), `sinon` |
| `completer` | remplit les trous d'un calcul, l'un après l'autre | `lignes` avec `[[0]]` (`&` aligne les signes égal), `tuiles`, `juste`, `avis` |
| `image` | tire un point dans l'image arrêtée | `point`, `repere`, `cibles`, `erreurs` (`en`, `avis`), `sinon` |

Toutes ont `texte`, `bravo` et `revoir` : le numéro de la phrase du film qui aide, à partir de 0. Il n'y a pas de bouton « Vérifier » : chaque geste
reçoit sa réponse.

Pour une question `image`, la scène déclare le point en tête (`#! point M dans -3.8:3.8 -2.95:2.75 pas 0.95`) et finit avec lui à l'écran.
**L'image ne contredit jamais l'énoncé.** Sans rien écrire, la question montre la dernière image du chapitre. `"illustration": 14.8` montre l'instant 14,8 s du chapitre.
`"illustration": false` n'en montre aucune : l'élève fait son dessin. C'est le bon choix si la figure montre un autre cas que celui de la question.

`repere` donne l'origine et les unités du dessin : `[0, -0.1, 0.95, 0.95]`. Les cibles s'écrivent dans ce repère.

## Une expérience de roulement

[Le tour de trop](../../public/lecons/disques-roulants/video.json) compare le roulement sur une droite et sur un disque.
Les quatre chapitres durent chacun 35 secondes de film. La lecture attend la réponse de l'élève à chaque pause.

```bash
node scripts/video-page.mjs disques-roulants
node scripts/verifie-disques.mjs
```

Ouvrir `dist/video-disques-roulants.html` dans un navigateur. La seconde commande vérifie dans Chrome le déplacement de la caméra,
les quatre questions, le changement d'orientation et les curseurs de l'expérience. Les captures se trouvent dans `dist/controle-disques/`.

Le champ `"libelles": { "propriete": "Résultat" }` de `video.json` donne aux propriétés les badges « Résultat 1 », « Résultat 2 », etc.
Le lecteur garde une numérotation distincte pour les définitions et les applications.

L'expérience libre de cette leçon est accessible depuis la couverture et le bilan. Sa scène [experience.py](../../public/lecons/disques-roulants/experience.py)
reprend les fonctions de dessin du film. Le curseur `rapport` règle le quotient des rayons et `circuit` le pourcentage du trajet parcouru.
Pour montrer un demi-tour supplémentaire, choisir un rapport de 1,5 puis faire avancer le centre sur un circuit complet.
La flèche finit en haut après deux tours et demi.

## Mettre une animation dans un chapitre

Dans l'application, le moteur et le lecteur sont communs et chargés une seule fois, avec ceux des fiches. Une animation n'y ajoute que
son propre code : ses scènes, ses textes et ses questions, soit une dizaine de kilo-octets une fois compressés.

1. Écrire la vidéo dans `public/lecons/<id>/`, comme plus haut.
2. La citer dans le `manifest.json` du chapitre :

```json
"animations": [{ "id": "largeur-constante", "path": "data/3eme-annee-college/angles-inscrits/animations/largeur-constante.json" }]
```

3. Construire : `npm run build`. Le fichier cité est écrit depuis la source, et la liste de la classe reçoit le titre et la durée.

La ligne « Animation » paraît alors dans le chapitre, entre la fiche et le quiz. Le fichier de `animations/` ne se modifie jamais à la main :
corriger la source, puis reconstruire (`node scripts/animations.mjs` suffit pour lui seul). Une voix ou un son enregistrés restent dans la
leçon ; ils se chargent au moment de se faire entendre. Pour ôter une animation, retirer sa ligne du manifeste.

L'animation ne compte pas dans le pourcentage du chapitre. Les réponses de l'élève restent sur son appareil.
Hors ligne, le paquet de la classe emporte le moteur, le lecteur et l'animation. La voix enregistrée n'y est pas : elle se garde après la première
écoute, et la musique la remplace en attendant. Contrôle : `node --test tests/animations.test.mjs`.

## La page

Une seule pièce : pas de panneau, un seul cadre à la fois, des boutons gravés dans la nuit, sans flèche. La nuit du film est le papier, les lettres sont celles des formules.
Un seul trait traverse la page : c'est la barre du temps, il vibre avec le son, ses étoiles sont les chapitres et son point lumineux lance le film.

| Pièce | Fichier |
|---|---|
| la page, le film, les questions | [page.mjs](../../scripts/videos/page.mjs) |
| les cinq façons de répondre | [jeux.mjs](../../scripts/videos/jeux.mjs) |
| le trait | [fil.mjs](../../scripts/videos/fil.mjs) |
| un calcul ligne par ligne | [calcul.mjs](../../scripts/videos/calcul.mjs) |
| les retours à la ligne, sans couper une formule | [redaction.mjs](../../scripts/videos/redaction.mjs) |
| l'arrivée d'une définition, d'une propriété, d'une mise en garde | [exposition.mjs](../../scripts/videos/exposition.mjs) |
| le sommaire | [sommaire.mjs](../../scripts/videos/sommaire.mjs) |
| la progression, gardée sur l'appareil | [progression.mjs](../../scripts/videos/progression.mjs) |
| les mots qui se traduisent | [cartes.mjs](../../scripts/videos/cartes.mjs) |
| les instruments, la nappe, la voix, les formules dites en mots | [son.mjs](../../scripts/videos/son.mjs) |
| l'apparence | [style.css](../../scripts/videos/style.css) |
| l'ouverture dans l'application | [application.mjs](../../scripts/videos/application.mjs) |

Ces fichiers sont communs à toutes les vidéos : une nouvelle vidéo n'en change aucun.
