# Faire une vidéo interactive

Une vidéo interactive est une page seule, dans un fichier. Le film avance, s'arrête à la fin de chaque chapitre et pose une ou deux
questions. Une bonne réponse le relance. Rien n'est enregistré : le moteur calcule l'image et le son sur l'appareil de l'élève, à la
forme de son écran. La page s'ouvre sans serveur et sans réseau.

Deux modèles à suivre : [les nombres complexes](../../public/lecons/nombres-complexes/video.json), avec [leur scénario](../scenarios/NOMBRES_COMPLEXES.md), et
[les probabilités](../../public/lecons/probabilites/video.json), avec [le leur](../scenarios/PROBABILITES.md). Pour une leçon dans l'espace, voir
[aire-sphere](../../public/lecons/aire-sphere/video.json) et les [surfaces lisses](MANIM.md#des-surfaces-lisses).
Un chapitre de l'application peut la montrer : voir [Mettre une animation dans un chapitre](#mettre-une-animation-dans-un-chapitre).

| Je veux… | Lire |
|---|---|
| créer une leçon complète, du papier à la page finie | [La méthode, en huit temps](#la-méthode-en-huit-temps) |
| savoir où poser chaque fichier, et ce que fait le Rust | [Où va le code](#où-va-le-code) |
| travailler sans ligne de commande | [Travailler depuis l'admin](#travailler-depuis-ladmin) |
| écrire une scène, un calcul, un son, une photo | [Écrire une scène](#écrire-une-scène) |
| écrire une question ou une pause | [Écrire les questions](#écrire-les-questions) |
| contrôler avant de montrer | [Contrôler](#contrôler) |

```bash
node scripts/video-page.mjs nombre-i
```

Un chapitre seul se construit à part, pour le regarder ou le montrer :

```bash
node scripts/video-page.mjs nombre-i/naissance
```

La commande écrit `dist/video-nombre-i.html` et donne la durée de chaque chapitre. `node --test tests/videos.test.mjs` contrôle toutes les
vidéos de `public/lecons/`.

## La méthode, en huit temps

**À partir d'un cours en PDF**, la commande `/lecon-animee <cours.pdf>` suit cette méthode de bout en bout : lecture, recherche, choix des images, introduction, pauses, scénario, puis code.
Ses règles et ses modèles sont dans [.claude/skills/lecon-animee](../../.claude/skills/lecon-animee/SKILL.md).

Une bonne leçon se décide sur le papier. Les scènes viennent ensuite, et elles vont vite. Suivre l'ordre : revenir en arrière coûte cher.

**1. Lire le programme et la fiche.** Le programme officiel est dans [doc/programme](../programme/). La fiche express du chapitre donne les notations de la classe :
on les reprend telles quelles. Noter ce qui est exigé, et ce qui est hors programme.

**2. Décrire l'élève.** Un élève moyen, seul devant l'écran. Trois colonnes, trois lignes chacune : *il sait*, *il croit*, *il craint*. La colonne
« il croit » est la plus utile : chaque idée fausse deviendra une image, puis une question.

**3. Trouver le fil.** Une seule situation traverse toute la leçon, ouverte au début et résolue à la fin.

| Leçon | Le fil | Ce qui la résout |
|---|---|---|
| Probabilités | une urne, trois rouges et deux bleues : sur quoi parier ? | l'arbre pondéré, au paragraphe 8 |
| Nombres complexes | le troisième sommet d'un triangle équilatéral | une rotation, au paragraphe 12 |

**4. Écrire le scénario**, dans `doc/scenarios/<LEÇON>.md`. Douze paragraphes au plus, une seule idée neuve dans chacun. Le tableau a quatre colonnes :

| Paragraphe | Idée neuve | Erreur visée | Ce que montre l'image pendant la phrase |
|---|---|---|---|
| Combinaisons | sans ordre, chaque groupe est compté $p!$ fois | compter $\{2\,;4\}$ et $\{4\,;2\}$ | le tableau se replie sur lui-même : $20$ devient $10$ |

La dernière colonne est un contrat. Une phrase sans image juste ne passe pas ; une belle image sans phrase non plus.

**5. Relire avec les yeux de cet élève.** Lire le scénario d'un trait, en se demandant à chaque ligne : « qu'est-ce que je dois déjà savoir ? » Écrire les défauts trouvés, puis corriger :
un symbole montré avant ce qui le justifie, deux idées dans un paragraphe, trois formules de suite, une définition avant l'expérience.
Refaire chaque calcul, et garder la liste des nombres vérifiés dans le scénario.

**6. Écrire les scènes**, une par paragraphe ([comment](#écrire-une-scène)). L'ordre d'un paragraphe est presque toujours le même :

1. ce que l'élève sait déjà, sur l'image ;
2. une question, avec un « ? » dans l'image ;
3. le mouvement qui répond ;
4. le résultat dans son cadre ;
5. une application rédigée, ou une mise en garde.

Un mouvement explique ou ne sert à rien. Avant d'animer, finir la phrase : « en voyant cela bouger, l'élève comprend que… ».

**7. Écrire les questions** ([comment](#écrire-les-questions)). Une pause par paragraphe, juste avant le résultat. Elle vise une ligne de la colonne « il croit ».
**Aucun QCM à la fin**, ni d'un paragraphe ni de la leçon : l'application a déjà sa page de quiz. Seules les leçons d'essai, hors de l'application, en gardent.

**8. Contrôler, regarder, corriger** ([comment](#contrôler)). Regarder chaque phrase avec son image, puis parcourir toute la leçon comme un élève, réponses fausses comprises.

### Ce qui fait la différence

| À faire | À éviter |
|---|---|
| une phrase courte, vingt mots au plus | un paragraphe sous l'image |
| un titre de manuel : « Conjugué et quotient » | une question ou un slogan en titre |
| le même objet du début à la fin : il se déplace, il se transforme | tout effacer entre deux phrases |
| laisser deux secondes de silence après une question | enchaîner |
| des nombres simples, choisis pour que le calcul se voie | des valeurs au hasard |
| un nom sur l'image quand la phrase le prononce | une formule sur l'image, déjà écrite à côté |
| une seule couleur par objet, gardée partout | du vert ; un décor qui n'explique rien |

## Où va le code

Une leçon est un dossier. Il n'y a rien d'autre à créer, et rien à compiler.

```text
public/lecons/<id>/
  video.json          le titre, les chapitres, les questions, les phrases à retenir
  commun.py           les couleurs et les outils de dessin, lus devant chaque scène
  0-histoire.py       une scène par chapitre
  1-ensemble.py
  livre.webp          une photo, si une scène en montre une
  voix/               les pistes enregistrées, une par chapitre
```

**Le Rust n'est pas le langage des leçons.** Une scène s'écrit en Python, avec les mots de Manim. Le moteur, lui, est écrit en Rust et compilé une fois pour
toutes en `engines/manim_engine.wasm`. Le navigateur de l'élève charge ce fichier, lui donne le texte de la scène, et le moteur dessine. Une leçon ne
contient donc ni Rust ni WASM.

| Ce que l'on change | Où | Ensuite |
|---|---|---|
| une leçon | `public/lecons/<id>/`, ou l'onglet de l'admin | `node scripts/video-page.mjs <id>` : deux secondes |
| la page commune à toutes les leçons | `scripts/videos/` | la même commande, puis contrôler deux autres leçons |
| le moteur : une commande qui manque, un calcul trop lent | `engines/rust/manim_engine/src/` | `npm run build:rust && npm run build` |

On ne touche au Rust que si une scène demande ce que le moteur ne sait pas faire. Il le dit lui-même, avec la ligne en cause.

### De l'admin à la page, pas à pas

1. Dans le dossier du projet, lancer `npm start`, puis ouvrir `http://localhost:3000/admin/` et l'onglet **Animations & voix**.
2. « Nouvelle leçon » prépare un titre, un premier chapitre et son `commun.py`. Le dossier est écrit au premier enregistrement. Ou ouvrir une leçon de la liste.
3. Écrire la scène dans « Scène ». Le film se relit à chaque frappe ; une faute montre sa ligne.
4. Écrire les questions dans « Questions », et les phrases de fin dans « À retenir ». Les pauses (`reflexions`) s'écrivent dans `video.json`.
5. Enregistrer : les fichiers sont écrits dans `public/lecons/<id>/`. Pour une photo, la poser dans ce dossier à la main.
6. Dans un terminal, `node scripts/video-page.mjs <id>` écrit la page finie dans `dist/`.

En ligne, l'onglet ne peut pas écrire ces fichiers : il faut travailler sur l'ordinateur du projet.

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
2. Copier `commun.py` des [nombres complexes](../../public/lecons/nombres-complexes/commun.py) : il contient les couleurs, la feuille quadrillée, les flèches, les angles, les étiquettes et la mise en forme pour les deux écrans.
3. Écrire les scènes, puis les questions. Construire, [contrôler](#contrôler), regarder.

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

**Une photo se montre avec `ImageMobject`.** La poser dans le dossier de la leçon, au format WebP, puis la nommer :

```python
livre = ImageMobject("livre.webp")
livre.height = 6.5
self.play(FadeIn(livre), run_time=0.9)
self.play(livre.animate.scale(0.5).move_to(p(4.4, 0)), run_time=1.3)
```

- Une scène ne voit que les photos de son dossier. Viser 1 600 px au plus et 300 Ko : la photo est embarquée dans la page.
- **Vérifier la licence sur la page du fichier**, puis citer l'auteur et la licence dans `credits`, au début de `video.json`. L'écran de fin l'écrit. Le scénario garde les adresses.
- Une photo prouve ou situe quelque chose que la phrase nomme. Ouvrir l'image et la regarder avant d'écrire sa phrase.
- La recadrer et la teinter aux couleurs de la leçon : bords fondus, blancs adoucis.
- Une photo figée est morte : le regard s'en approche très lentement. Dans `0-histoire.py`, `approche(f)` le fait.

**Passer d'une image à l'autre.** La page s'occupe des chapitres : la caméra traverse l'image qui finit, le titre se lit seul dans le ciel, la suivante sort du fond.
Dans une scène, suivre les règles d'un film :

- Un objet qui reste utile se déplace, il ne disparaît pas. Un nombre se resserre et s'allume en un point ; une flèche rentre dans l'origine avant que le plan glisse.
- Deux dessins qui se remplacent partagent un repère. Pour deux plans, `FadeOut(plan, shift=A - O)` et `FadeIn(plan2, shift=A - O)` gardent les deux origines ensemble.
- Une formule ne se transforme pas en une forme quelconque : les lettres se brouillent. La réduire vers sa place, puis l'effacer.
- Départ et arrivée en douceur (`ease_in_out_cubic`), de 0,6 à 1,3 seconde. Au-delà, l'élève attend.

**Ouvrir par un récit.** Le premier chapitre peut raconter au lieu d'interroger : d'où vient l'idée, à quoi elle sert aujourd'hui. On écrit `"recit": true` dans ce chapitre,
avec `"questions": []` et `"reflexions": []`. Il dure moins de 40 secondes, avec un seul savant, et finit sur le besoin qui ouvre le chapitre suivant.
Modèle : [D'un nombre inutile aux antennes](../../public/lecons/nombres-complexes/0-histoire.py). Lui seul peut se passer de question.

**Certains mots se traduisent.** Un filet de lumière court sous un mot du lexique. L'élève le touche : le filet s'ouvre en carte, le mot tourne, et
l'arabe s'écrit de droite à gauche, en Readex Pro. Il revient seul. Le film l'attend. Le lexique est dans `mots`, au début de `video.json` :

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
En attendant cette prise, son intervalle vaut `null` dans `reperes` : la phrase s'affiche le temps de la lire, sans voix. Un chapitre entier sans voix a `"fichier": null`.

## Écrire les questions

Une leçon nouvelle n'a que des **pauses** (`reflexions`), et `"questions": []` dans chaque chapitre. Ses pauses font alors avancer la progression de l'élève, et l'écran de fin montre seulement « À retenir ».

Une question porte sur un détail où l'on se trompe vraiment : un signe, une partie imaginaire écrite avec $i$, une solution oubliée. Chaque
erreur prévue reçoit son conseil. Le conseil dit quoi regarder ; il ne donne pas la réponse.

| `type` | Ce que fait l'élève | Champs |
|---|---|---|
| `choix` | touche la bonne réponse | `options` : `x`, `ok` ou `avis` |
| `toucher` | touche toutes les bonnes | `options`, dont plusieurs `ok` |
| `ecrire` | écrit un nombre ou une expression | `avant`, `attend`, `erreurs` (`vaut`, `avis`), `sinon` |
| `completer` | remplit les trous d'un calcul, l'un après l'autre | `lignes` avec `[[0]]` (`&` aligne les signes égal), `tuiles`, `juste`, `avis` |
| `image` | tire un point dans l'image arrêtée | `point`, `repere`, `cibles`, `erreurs` (`en`, `avis`), `sinon` |
| `pari` | donne son avis, sans bonne ni mauvaise réponse | `options`, sans `ok` ; pour une pause seulement |

Toutes ont `texte` et `bravo`. Une question de fin a aussi `revoir` : le numéro de la phrase du film qui aide, à partir de 0. Il n'y a pas de bouton « Vérifier » : chaque geste
reçoit sa réponse.

Pour une question `image`, la scène déclare le point en tête (`#! point M dans -3.8:3.8 -2.95:2.75 pas 0.95`) et finit avec lui à l'écran.
En pause, le point est déjà à l'écran quand le film s'arrête, et la suite du film part de l'endroit où l'élève l'a posé.
Il part de la place qu'il occupe **à la fin du chapitre**, pas de celle où le film s'arrête : cette place ne doit pas être une cible, sinon l'élève ne peut pas répondre.

**Une pause arrête le film avant un résultat.** Elle s'écrit dans `reflexions` et non dans `questions` : mêmes champs, plus `"apres"`, le numéro de la phrase après laquelle le film s'arrête.

```json
"reflexions": [{ "apres": 3, "type": "choix", "texte": "Quel nombre ajouter à $z_A$ pour obtenir $z_B$ ?",
  "options": [{ "x": "$z_B-z_A$", "ok": true }, { "x": "$z_A-z_B$", "avis": "Vous iriez de B vers A." }],
  "bravo": "On retire le départ à l’arrivée." }]
```

L'élève répond, puis touche « Voir la suite » : la phrase suivante donne la réponse en mouvement. Dans une leçon qui a des questions de fin, une pause ne compte pas dans le score. Une phrase « application » a la sienne juste avant ou juste après.

**Une question se pose dans le film**, l'image à gauche, l'énoncé et les réponses à droite, comme une définition. Sans image utile, elle se met au milieu. Rien à régler.

**L'image ne contredit jamais l'énoncé.** Sans rien écrire, la question montre la dernière image du chapitre. `"illustration": 14.8` montre l'instant 14,8 s du chapitre.
`"illustration": false` n'en montre aucune : l'élève fait son dessin. C'est le bon choix si la figure montre un autre cas que celui de la question.

`repere` donne l'origine et les unités du dessin : `[0, -0.1, 0.95, 0.95]`. Les cibles s'écrivent dans ce repère.

**Écrire une fausse réponse.** Elle vient d'une vraie erreur, pas du hasard. Partir de la colonne « il croit » du scénario, faire le calcul faux jusqu'au bout, et proposer ce résultat.
Si une fausse réponse ne trompe personne, l'enlever : trois choix suffisent.

## Contrôler

Construire la page, puis lancer les contrôles. Chacun rend une planche d'images à regarder, pas seulement une liste.

```bash
node scripts/lecon.mjs mesure nombres-complexes
node scripts/lecon.mjs images nombres-complexes 5-conjugue
node scripts/video-page.mjs nombres-complexes
node scripts/lecon.mjs phrases nombres-complexes
node scripts/lecon.mjs cadres nombres-complexes
node scripts/lecon.mjs questions nombres-complexes
```

| Contrôle | Ce qu'il donne | Ce qu'il faut regarder |
|---|---|---|
| `mesure` | durée, instant et nombre de mots de chaque phrase, avis du moteur | 25 à 40 s par chapitre, 20 mots au plus par phrase, aucun avis |
| `images` | une planche par scène, sans construire la page | l'image correspond-elle à **sa** phrase ? |
| `phrases` | chaque phrase en pleine page | rien de coupé, rien de collé au bord |
| `cadres` | définitions, propriétés, applications, mises en garde, mesurées | « À REVOIR » et « DÉBORDE » ; un signe seul en fin de ligne |
| `questions` | chaque pause et chaque question, posée puis résolue | « REFUSÉE » ; un conseil qui donne la réponse |

On peut nommer les scènes à contrôler, et changer d'écran avec `--ecran 1920x1080`. Ces photos montrent l'état final : pour juger un mouvement, lancer la lecture.
Les couleurs, les transitions et le son ne se jugent qu'à l'œil et à l'oreille.

**Avant de dire « c'est fini »**

- chaque phrase nomme ce que l'image montre à cet instant ;
- aucun symbole ne paraît avant d'être expliqué ;
- chaque calcul est refait, chaque bonne réponse essayée, chaque erreur prévue aussi ;
- les corrections ont leurs mots de liaison, et le résultat est en rouge ;
- le scénario, les textes et les totaux disent la même chose que la leçon ;
- `node --test tests/videos.test.mjs` passe.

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

À côté d'une fiche, l'animation ne compte pas dans le pourcentage du chapitre. Les réponses de l'élève restent sur son appareil.

**Remplacer la fiche par la leçon.** Dans le manifeste, vider la liste des fiches (`"revisions": []`) et citer la leçon. La première animation devient
alors le cours du chapitre : la ligne « Leçon animée » prend la première place, compte dans le pourcentage et ouvre le quiz à 10 %. L'avancée est la part
des questions faites ; elle suit le compte de l'élève. Exemple : les [nombres complexes](../../public/data/2eme-bac-sc-ex/complexes/manifest.json).
Si la liste de la classe a été publiée depuis le Studio, c'est elle que l'élève voit : la publier à nouveau.

Hors ligne, le paquet de la classe emporte le moteur, le lecteur, l'animation et ses photos. La voix enregistrée n'y est pas : elle se garde après la première
écoute, et la musique la remplace en attendant. Contrôle : `node --test tests/animations.test.mjs`.

## La page

Une seule pièce : pas de panneau, un seul cadre à la fois, des boutons sans flèche. La nuit du film est le papier, les lettres sont celles des formules.
La lettre d'un choix est une capitale gravée, ivoire, dans un médaillon sombre à double filet : des pleins, des déliés, rien d'autre. La coche paraît
sur un médaillon d'or, la croix sur un médaillon corail. Le médaillon est rond pour une seule bonne réponse, carré pour plusieurs.
Le « ? » est un trait de plume : un plein, deux déliés, une goutte et un point rond, d'un seul or pâle. Il se dessine seul : écrire un « ? » ordinaire dans `video.json`. Dans une scène,
c'est `mystere(couleur, place)`, défini dans le [`commun.py` des nombres complexes](../../public/lecons/nombres-complexes/commun.py).
Un seul trait traverse la page : c'est la barre du temps, il vibre avec le son, ses étoiles sont les chapitres et son point lumineux lance le film.

| Pièce | Fichier |
|---|---|
| la page, le film, les questions | [page.mjs](../../scripts/videos/page.mjs) |
| les façons de répondre | [jeux.mjs](../../scripts/videos/jeux.mjs) |
| les lettres, la coche, la croix et le « ? » | [signes.mjs](../../scripts/videos/signes.mjs) |
| le trait | [fil.mjs](../../scripts/videos/fil.mjs) |
| un calcul ligne par ligne | [calcul.mjs](../../scripts/videos/calcul.mjs) |
| les retours à la ligne ; sur un téléphone, une formule trop longue se coupe devant un signe | [redaction.mjs](../../scripts/videos/redaction.mjs) |
| l'arrivée d'une définition, d'une propriété, d'une mise en garde | [exposition.mjs](../../scripts/videos/exposition.mjs) |
| le sommaire | [sommaire.mjs](../../scripts/videos/sommaire.mjs) |
| la progression, gardée sur l'appareil | [progression.mjs](../../scripts/videos/progression.mjs) |
| les mots qui se traduisent | [cartes.mjs](../../scripts/videos/cartes.mjs) |
| les instruments, la nappe, la voix, les formules dites en mots | [son.mjs](../../scripts/videos/son.mjs) |
| l'apparence | [style.css](../../scripts/videos/style.css) |
| l'ouverture dans l'application | [application.mjs](../../scripts/videos/application.mjs) |

Ces fichiers sont communs à toutes les vidéos : une nouvelle vidéo n'en change aucun.
