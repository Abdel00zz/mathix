# Atelier : figures animées, formules et schémas

Ce guide accompagne **TikZ‑Dyna 3.19**. Il présente les figures fixes pour les fiches et les animations pour la classe. Pour démarrer avec une projection commentée, voir la [partie 7](#7-rendre-une-figure-vivante). Pour tourner autour d’un solide, voir la [partie 10](#10-espace).

**D'abord, dire quel type de figure on veut.** Trois mots suffisent, les mêmes partout :

| Type | Ce que voit l'élève | Où l'employer |
|---|---|---|
| `figure` | une image fixe | fiche, exercice, quiz, papier |
| `animation` | un film en deux à quatre étapes et un bilan ; il le lit, l'arrête, y revient | fiche, exercice, quiz |
| `dynamique` | une figure qu'il règle : curseur, point à déplacer, choix | l'Atelier et le tableau de la classe, **jamais une fiche** |

**Ensuite, choisir l'écriture.**

| | **Manim** | **Rasm** | **TikZ** |
|---|---|---|---|
| Pour | raconter une expérience : objets qui bougent, se rangent, se transforment | géométrie, fonctions, réglages | tableaux de variations, diagrammes, espace, reprise d'un cours LaTeX |
| On écrit | du Python : `self.play(Create(cercle))` | ce que l'on veut : `place milieu(A, B)` | où et comment : `\fill (2,1) circle (2pt);` |
| Placement, étapes, calculs | à la main, avec `next_to`, `arrange`, `next_section` | faits par le compilateur | à la main, avec l'aide du moteur |
| Fond | celui de l'application | celui de l'application | celui de l'application |
| Le guide | **[MANIM.md](MANIM.md)** | **[RASM.md](RASM.md)** | parties 6 à 14 ci-dessous |

**Dans le doute :** Manim pour une animation, Rasm pour une figure de géométrie. On peut glisser du TikZ dans Rasm (`tikz :`)
et dans une scène (`TikZ(r"…")`). Rasm et TikZ s'exportent en LaTeX.

**S'orienter**

- [1. Par où commencer](#1-par-où-commencer)
- [2. L'atelier, panneau par panneau](#2-latelier-panneau-par-panneau)
- [3. De l'idée à la figure](#3-de-lidée-à-la-figure)
- [4. Quelle figure pour quel chapitre](#4-quelle-figure-pour-quel-chapitre)

**Écrire**

- [5. Les formules](#5-les-formules)
- [6. Une première figure en TikZ](#6-une-première-figure-en-tikz)
- [7. Rendre une figure vivante](#7-rendre-une-figure-vivante)
- [8. Courbes et repères](#8-courbes-et-repères)
- [9. Géométrie plane](#9-géométrie-plane)
- [10. Espace](#10-espace)
- [11. Schémas](#11-schémas)
- [12. Tableaux de variations](#12-tableaux-de-variations)
- [13. Programmer une figure](#13-programmer-une-figure)

**Finir**

- [14. Le style Mathix](#14-le-style-mathix)
- [15. Vérifier, exporter, dépanner](#15-vérifier-exporter-dépanner)
- [16. Travailler avec un modèle d'IA](#16-travailler-avec-un-modèle-dia)

Tous les exemples `rasm` et `tikz` de ce guide sont dessinés par les tests du projet
(`tests/rasm.test.mjs`, `tests/atelier_guide.test.mjs`) : ils fonctionnent tels quels.

## 1. Par où commencer

| Vous voulez | Lisez | Comptez |
|---|---|---|
| modifier une figure d'une fiche | partie 2 | 5 minutes |
| animer une expérience | [MANIM.md](MANIM.md#première-scène) | 15 minutes |
| écrire votre première figure | [RASM.md, § 1](RASM.md#1-première-figure-en-cinq-minutes) | 5 minutes |
| raconter une idée en étapes | partie 3, puis [RASM.md, § 3](RASM.md#3-raconter-en-étapes) | 20 minutes |
| trouver la bonne figure pour une notion | partie 4 | 5 minutes |
| reprendre une figure LaTeX existante | collez-la : partie 6 | 5 minutes |
| dessiner un tableau de variations, un diagramme | parties 11 et 12 | 10 minutes |
| faire écrire une figure par un modèle d'IA | partie 16 | 10 minutes |

Le chemin le plus court : ouvrir un **modèle** proche de votre idée, changer ses nombres, puis ses
phrases, puis ses objets. Une figure à la fois, l'aperçu sous les yeux.

## 2. L'atelier, panneau par panneau

Dans le Studio, ouvrez la fiche, puis l'atelier de la figure. Trois colonnes :

| Colonne | Ce qu'on y trouve |
|---|---|
| **Figures** | les figures du chapitre, puis les modèles prêts à modifier ; un champ de recherche et un choix par type |
| **Code** | le bouton **Rasm / TikZ**, la liste **Ajouter un élément**, l'éditeur, les propositions, l'état |
| **Aperçu, LaTeX, Commandes** | la figure telle que l'élève la verra, l'export, l'aide |

**Pendant la frappe**

- Les propositions paraissent sous l'éditeur. **Tab** prend la première ; un clic prend celle qu'on veut.
- Dans une parenthèse, la signature de la fonction s'affiche avec son effet.
- Un passage faux est **souligné** ; la dernière figure correcte reste à l'écran.
- Sous l'éditeur, l'erreur dit où, quoi et comment corriger. Si la correction est sûre, un bouton la pose.
- **Entrée** garde le décalage, et l'ouvre après « : ».

**Dans l'aperçu**

- **Largeur téléphone** : à cocher avant chaque enregistrement. La plupart des élèves lisent ainsi.
- **Tester tous les réglages** : dessine chaque étape et les bouts de chaque curseur, et dit ce qui échoue.
- Les valeurs demandées par `affiche` paraissent sous la figure au premier geste de l'élève : on
  regarde d'abord, on lit ensuite.

**Enregistrer**

| Raccourci | Effet |
|---|---|
| `Ctrl` + `Entrée` (`⌘` + `Entrée`) | enregistre la figure |
| `Tab` | accepte la proposition, ou décale |
| `Échap` | quitte l'éditeur ; une seconde fois, ferme l'atelier |

- Écrivez le **texte alternatif** : c'est la figure pour qui ne la voit pas.
- Un brouillon est gardé tant que l'onglet est ouvert ; **Rétablir** revient au code de départ.
- Une figure Rasm est enregistrée compilée, avec son programme en commentaires : l'atelier rouvre
  votre texte, l'élève ne charge que le dessin.

### Les trois types

Chaque vignette porte son type sous son titre. La liste **Tous les types** ne garde que les figures, les animations ou les figures
dynamiques. L'Atelier trouve le type tout seul :

- un curseur, un point à déplacer, un choix, un bouton, un objet à toucher, une tuile, une réponse à écrire ou un trait à tirer : `dynamique` ;
- des étapes ou un mouvement : `animation` ;
- rien de tout cela : `figure`.

On peut l'écrire en tête du code. L'Atelier prévient alors si la figure fait autre chose que ce qui était prévu.

| Écriture | Ligne à mettre en tête |
|---|---|
| TikZ | `%! type animation` |
| Manim | `#! type animation` |
| Rasm | rien : le type vient du programme |

```tikz
%! type figure
%! description {Un disque et son rayon}
\filldraw[fill=blue!10,draw=blue,thick] (0,0) circle (1.6);
\draw[thick] (0,0) -- (1.6,0) node[midway,above] {$r$};
\fill (0,0) circle (2pt) node[left] {$O$};
```

### Scènes Manim

Une scène Manim a son propre éditeur. On y arrive de deux façons :

- le bouton **Scènes Manim** de l'Atelier, pour en choisir ou en écrire une ;
- le bouton **Aperçu et code** d'une figure « Manim » de la fiche, pour la modifier.

La colonne de gauche montre les scènes du chapitre, puis des modèles. La scène se rejoue à chaque frappe, sur fond clair comme chez
l'élève. **Insérer dans la fiche**, ou **Mettre à jour la fiche**, enregistre la scène, son cadre et son texte alternatif.
Une scène du chapitre que l'on n'a pas changée garde le nom de son fichier `.py`.

Une scène `dynamique` se joue ici, mais le bouton d'insertion reste éteint : une fiche se raconte sans réglage.

| Bouton | Ce qu'on obtient |
|---|---|
| **Image SVG** | l'instant affiché, en dessin vectoriel : net à toute taille |
| **Vidéo HD**, **Vidéo 4K** | la scène entière en MP4, 60 images par seconde |
| **Fichier .py** | le texte, à garder ou à passer à Manim |

**Ce que l'on peut écrire.** Le moteur lit le Python des scènes Manim, avec ses classes, ses générateurs et ses exceptions, et les
tableaux de `numpy`. On peut donc coller une scène trouvée ailleurs : une commande inconnue est nommée, avec sa ligne et le nom le
plus proche.

| Pour… | Lire |
|---|---|
| trouver une commande : créer, placer, animer, suivre | [Les commandes essentielles](MANIM.md#les-commandes-essentielles) |
| savoir ce qui est permis en Python | [Ce que le moteur lit de Python](MANIM.md#ce-que-le-moteur-lit-de-python) |
| calculer avec des tableaux | [numpy](MANIM.md#calculer-avec-numpy) |
| créer ses objets et ses animations | [Une scène avancée](MANIM.md#une-scène-avancée) |
| rendre une scène plus fluide | [Une scène rapide](MANIM.md#une-scène-rapide) |
| voir tous les noms reconnus | [Référence](MANIM.md#référence) |

**Les couleurs d'une scène collée.** Une teinte écrite en code, comme `"#FFF6E2"`, reste telle quelle. Prévue pour un fond noir, elle
peut disparaître sur le fond clair d'une fiche. Écrire plutôt `WHITE`, `BLUE` ou `ORANGE` : le moteur les adapte au thème.

### Essayer TikZ + Manim

Cliquez sur **Essayer TikZ + Manim**. Dans cette première scène, TikZ fixe un point M sur un segment. Manim fait passer son abscisse de 1 à 3 en deux secondes. L’ordonnée reste égale à 1.

1. Avant la lecture, demandez à l’élève où se trouvera M au bout d’une seconde. Placez le curseur à 1,00 s pour vérifier.
2. Tirez M au-delà du bord droit. Son abscisse s’arrête à 4. Avec le clavier, sélectionnez le point avec Tab, puis utilisez les flèches, Début ou Fin.
3. Reprenez la lecture. M rejoint la cible sur le temps restant. Revenez en arrière pour revoir le geste ou réinitialisez pour l’effacer.
4. Ouvrez **Sources**. Dans Manim, remplacez `run_time=2` par `run_time=4`, puis cliquez sur **Appliquer**. À une seconde, l’abscisse vaut maintenant 1,5. Dans TikZ, essayez `teal` à la place de `blue`.

Les deux textes partagent la [liaison de M avec le centre de p](../contrats/scene-mixte-v1.json). Gardez ces deux noms dans l’exemple. Si une instruction est refusée, l’aperçu valide reste visible. Les essais sont locaux et disparaissent à la fermeture du laboratoire. Ce laboratoire ne s’insère pas dans une fiche.

## 3. De l'idée à la figure

Une bonne figure se décide avant de s'écrire. Cinq questions, dans l'ordre :

1. **Quelle phrase l'élève doit-il pouvoir dire après ?** Une seule. C'est le bilan.
2. **Qu'est-ce qui l'empêche de la dire aujourd'hui ?** Un mot, une image fausse, un cas oublié.
3. **Qu'est-ce qui bouge, et qu'est-ce qui ne bouge pas ?** Le contraste fait comprendre.
4. **Quel geste montrer, et quoi dire pendant ce temps ?** L'animation fait le geste ; la phrase dit ce qu'il
   faut voir. Dans une fiche, un exercice ou un quiz, l'élève ne règle rien : ni curseur, ni point à déplacer.
   Les figures à régler restent dans l'atelier, pour chercher une idée ou montrer un cas au tableau.
5. **Que peut-on enlever ?** Grille, graduations, second exemple, couleur en trop.

**Un exemple complet : la tangente.**

| Question | Réponse |
|---|---|
| La phrase | « La tangente est la position limite des sécantes. » |
| L'obstacle | l'élève croit qu'une tangente « touche en un seul point » |
| Ce qui bouge | le second point `M` ; `A` et la courbe restent |
| Qui agit | l'animation : on montre un passage à la limite |
| À enlever | la grille, les graduations, la formule du taux |

```rasm
titre "La sécante devient la tangente quand le second point se rapproche"
repère -1..4.4, -1..5 sans grille sans valeurs
f(x) = x^2/4 + 0.5
h = 2.4
A = sur(f, 1)
M = sur(f, 1 + h)
trace courbe(f)

étape "Une droite coupe la courbe en $A$ et en $M$." :
    place A, M
    trace (AM) en bleu
étape "$M$ glisse vers $A$, la droite tourne." :
    h vers 0.02 pendant 3 s
bilan "À la limite, la droite est la tangente en $A$." :
    cache M
    signale (AM)
```

Relisez alors la figure avec trois regards :

- **celui de l'élève** : sans la phrase, comprend-on ce qui se passe ? sans l'image, la phrase tient-elle ?
- **celui du mathématicien** : le cas dessiné est-il vraiment général ? un triangle presque isocèle ou un
  angle presque droit font croire à une propriété qui n'existe pas ;
- **celui du téléphone** : à 340 pixels de large, lit-on encore chaque étiquette ?

## 4. Quelle figure pour quel chapitre

Chaque ligne donne un point de départ, en Rasm sauf mention contraire. Les réglages des schémas sont dans la
[référence de Rasm](RASM.md#schémas) ; les commandes TikZ dans la partie 11.

| Chapitre | Ce qui bloque souvent | La figure qui aide | Pour partir |
|---|---|---|---|
| Fractions, proportions | la fraction vue comme deux nombres | une bande partagée | `bande("5", pris=2)` |
| Nombres relatifs | additionner un négatif | des sauts sur la droite | `sauts(0, "3", "-4")` |
| Équations | « faire passer » un terme | une balance qui reste en équilibre | `balance("$2x+3$", "$11$")` |
| Calcul littéral | $(a+b)^2=a^2+b^2$ | l'aire d'un carré découpé | `produit_aire("$a$,$b$", "$a$,$b$")` |
| Ordre, intervalles | crochet ouvert ou fermé | la droite graduée | `intervalle("[-2;3[")` |
| Arithmétique | le PGCD sans image | des carrés dans un rectangle | `euclide(21, 6)`, `crible(50)` |
| Thalès, homothétie | l'ordre des points | un point mobile, des rapports égaux | modèle « Thalès » |
| Trigonométrie du triangle | quel côté divise lequel | le triangle, un rapport à la fois | `triangle_rectangle(4, 3, marque="cos")` |
| Cercle trigonométrique | l'angle plus grand que 180° | un point qui tourne | `cercle_trigo(60)` |
| Vecteurs | la somme bout à bout | un chemin et son raccourci | `chasles(…)` |
| Produit scalaire | le signe | la projection qui change de côté | modèle « Produit scalaire » |
| Droites | la pente | avancer de 1, monter de $m$ | `pente((0, 1), 2)` |
| Fonctions | image et antécédent confondus | l'aller et le retour sur la courbe | `lecture(f, 2)`, `antécédents(f, -2..2, 1)` |
| Signe d'un produit | la règle des signes | le tableau qui se remplit | `tableau_signes(…)` |
| Limites, continuité | « se rapprocher » sans quantifier | une bande autour de la limite | modèle « Limite de suite » |
| Valeurs intermédiaires | l'existence sans la valeur | la dichotomie | `dichotomie(f, 1..2)` |
| Dérivée | un nombre, puis une fonction | la sécante, puis la pente relevée | partie 3 ci-dessus |
| Suites récurrentes | $u_{n+1}=f(u_n)$ illisible | l'escalier entre la courbe et $y=x$ | `escalier(f, 0..3, 0.4)` |
| Intégrale | la notation avant le sens | des rectangles de plus en plus fins | `rectangles(f, 0..4, n=8)` |
| Équations différentielles | une solution parmi une infinité | un champ de pentes | `champ(…, pente)` |
| Nombres complexes | multiplier, c'est tourner | un point et son image | l'exemple plus bas |
| Probabilités | multiplier ou additionner | l'arbre pondéré | `arbre(…)`, `venn(…)` |
| Statistiques | la médiane et la moyenne | la boîte à moustaches | `moustache("2,4,5,7,10")` |
| Structures algébriques | la loi reste abstraite | une table qui se colore | `table_loi(…)`, `horloge(7, pas=3)` |
| Matrices | ligne fois colonne | deux bandes qui se croisent | `produit_matrices(…)` |
| Géométrie dans l'espace | voir ce qui est caché | un solide que l'on tourne | TikZ : `\solide`, partie 10 |
| Études de fonctions | tout tenir ensemble | tableau, puis courbe | TikZ : `\tkzTabInit`, partie 12 |
| Physique | la formule sans le mouvement | un mouvement calculé | TikZ : `\mouvement`, partie 11 |

Quatre figures complètes, à copier puis à changer.

**Image et antécédents.** Pour l'atelier : on règle la hauteur et on compte les solutions.

```rasm
titre "Le nombre de solutions de f(x) = k dépend de k"
repère -3.4..3.4, -2..4 sans grille
f(x) = x^2 - 1
curseur k = 2 de -1.8 à 3.6 pas 0.1 "$k$"
trace courbe(f) nommé "$C_f$"
trace droite((0, k), (1, k)) en bleu
place intersection(courbe(f), droite((0, k), (1, k))) en bleu
affiche "deux antécédents" si k > -1
affiche "un seul antécédent" si k == -1
affiche "aucun antécédent" si k < -1
mission "Trouvez $k$ pour un seul antécédent." : abs(k + 1) < 0.01
```

**Une suite récurrente.** L'escalier rend visible ce que la formule cache.

```rasm
titre "Une suite définie par u(n+1) = f(u(n)) monte vers le point fixe"
f(x) = racine(2x + 3)
s = escalier(f, 0..4, 0.4, termes=5)
étape "On part de $u_0$ et l'on monte jusqu'à la courbe." :
    avance s à 1
étape "La droite $y=x$ reporte $u_1$ sur l'axe, et l'on recommence." :
    avance s à 5 pendant 4 s
bilan "Les termes s'approchent du point commun." :
    attends 0.5 s
```

**Multiplier par un complexe de module 1, c'est tourner.**

```rasm
titre "Multiplier par un nombre de module 1 fait tourner"
vue -3.4..3.6, -2.6..3.2
O = (0, 0)
M = (2.4, 1)
t = 0
M' = rotation(M, O, t)
trace segment((-3.2, 0), (3.4, 0)) en gris fin
trace segment((0, -2.4), (0, 3)) en gris fin
place O en dessous à gauche
étape "Le point $M$ a pour affixe $z$." :
    trace vecteur(O, M)
    place M nommé "$M(z)$"
étape "On multiplie $z$ par $e^{i\frac{\pi}{2}}$." :
    trace vecteur(O, M') en bleu
    t vers 90° pendant 2 s
bilan "$M$ a tourné d'un quart de tour autour de $O$." :
    trace angle_droit(M, O, M')
```

**Deux tirages.** On multiplie le long d'un chemin.

```rasm
titre "La probabilité d'un chemin est le produit de ses branches"
a = arbre("$A$:$0{,}3$ {$B$:$0{,}5$,$\bar B$:$0{,}5$},$\bar A$:$0{,}7$ {$B$:$0{,}2$,$\bar B$:$0{,}8$}")
étape "Première épreuve, puis seconde." :
    avance a à 2 pendant 2.4 s
bilan "$P(A\cap B)=0{,}3\times0{,}5=0{,}15$" :
    attends 0.4 s
```

## 5. Les formules

Entre `$…$` dans une phrase, entre `$$…$$` seules et centrées. Dans un fichier JSON, chaque
antislash se double : `\\frac{1}{2}`.

### Nombres, unités, chimie

| On écrit | Pour |
|---|---|
| `\num{12345,67}` | un nombre, chiffres groupés par trois |
| `\qty{9,8}{\metre\per\second\squared}`, `\SI{3}{km.h^{-1}}` | un nombre et son unité |
| `\unit{\kilo\gram}`, `\ang{30}`, `\euro`, `\permil` | une unité, un angle, €, ‰ |
| `\ce{2H2 + O2 -> 2H2O}` | une équation chimique |

### Ensembles, vecteurs, analyse

| On écrit | Pour |
|---|---|
| `\N \Z \Q \R \C`, `\NN \RR` | les ensembles de nombres |
| `\intervalleff{a}{b}`, `\intff{a}{b}` | `[a ; b]` ; `ff`, `of`, `fo`, `oo` pour fermé ou ouvert |
| `\vv{AB}`, `\wideparen{AB}`, `\norm{u}`, `\abs{x}` | vecteur, arc, norme, valeur absolue |
| `\abs*{\frac{a}{b}}`, `\norm*{…}`, `\set*{…}` | les mêmes, à la taille du contenu |
| `\dv{f}{x}`, `\pdv{f}{x}`, `\eval{F(x)}_{a}^{b}` | dérivée, dérivée partielle, barre d'évaluation |
| `\Cnk{n}{k}`, `\binom{n}{k}`, `\PGCD`, `\congru{a}{b}{n}` | combinaisons, arithmétique |
| `\indep`, `\mathbb{1}` | indépendance, indicatrice |

### Systèmes, cas, opérations posées

```latex
\systeme{x+y=5,2x-y=1}
```

```latex
\begin{cases} x+1 & \text{si } x\ge 0 \\ -x & \text{sinon} \end{cases}
```

```latex
\polylongdiv{x^3-2x+1}{x-1}
```

```latex
\opdiv{157}{12}
```

`\systeme` aligne les inconnues. `\polylongdiv` et `\opdiv` **calculent** la division et la
posent à la française.

### Tableaux

```latex
\begin{array}{|c|*{3}{c}|} \hline x & 0 & 1 & 2 \\ \hline f(x) & 1 & 3 & 9 \\ \hline \end{array}
```

`tabular`, `\toprule`, `\midrule`, `\bottomrule`, `\cline{2-3}` et `\multicolumn` sont compris.

### Vos propres commandes

```latex
\newcommand{\pt}[2]{\left(#1\,;\,#2\right)} M\pt{2}{3}
```

`\DeclareMathOperator{\rg}{rg}` fonctionne aussi. La commande vaut pour la formule où elle est
écrite.

> **Dans une étiquette de figure**, tout ce qui précède marche aussi : `\systeme`, `\qty`, `\ce`,
> `\polylongdiv`, `\intff`… Le moteur de formules (Rust) est chargé par la figure seulement quand
> elle en a besoin. Une seule différence : `\num` y écrit un nombre **calculé**, par exemple `\num{\a}`.

```tikz
%! description {Un système et une réaction chimique dans des étiquettes}
\node[draw,rounded corners,inner sep=8pt] (s) at (0,0) {$\systeme{x+y=5,2x-y=1}$};
\node[draw,rounded corners,inner sep=8pt] (c) at (5,0) {$\ce{2H2 + O2 -> 2H2O}$};
\draw[->,blue] (s) -- (c);
```

## 6. Une première figure en TikZ

Dans l'atelier, choisissez **TikZ**. Ce qui se compile dans un cours LaTeX se colle ici presque toujours
tel quel. Une figure de chapitre est un fichier
`public/data/<classe>/<chapitre>/figures/<nom>.tikz`, déclaré dans le `manifest.json`.

```tikz
%! description {Un triangle et sa hauteur}
\coordinate (A) at (0,0);
\coordinate (B) at (4,0);
\coordinate (C) at (1.4,2.6);
\coordinate (H) at ($(A)!(C)!(B)$);
\filldraw[fill=blue!10,draw=blue,thick] (A) -- (B) -- (C) -- cycle;
\draw[dashed] (C) -- (H);
\pic[draw=gray,angle radius=2.6mm] {right angle=C--H--B};
\node[left] at (A) {$A$};
\node[right] at (B) {$B$};
\node[above] at (C) {$C$};
\node[below] at (H) {$H$};
```

À retenir :

- `$(A)!.5!(B)$` est le milieu de `[AB]` ; `$(A)!(C)!(B)$` est le projeté de `C` sur `(AB)` ;
- `(60:2)` est un point en coordonnées polaires ;
- `node[above] {$f$}` écrit une formule au-dessus d'un point ou d'un trait ;
- toute autre écriture se retrouve dans [TIKZ.md](TIKZ.md), avec son effet.

## 7. Rendre une figure vivante

### Faire prévoir le résultat

Dans une fiche, le commentaire `% etape` s’affiche sous la figure. Pour laisser
chercher l’élève, faire apparaître un seul `?` après le mouvement. Dans le
scénario, `| 1.4s` maintient la pose pendant 1,4 seconde. L’étape suivante
efface la question avant de révéler le calcul.

```tikz
%! vue 0:6 0:3.6
%! etiquettes fixes
% etape {Trois rangées de deux boules. Combien de boules en tout ?} : u=0,q=0,r=0 | u=1 1.5s | q=1 .3s | 1.4s
% bilan {On compte deux boules dans chacune des trois rangées.} : q=0 .2s | r=1 .45s
\foreach \i in {0,1,2}{
  \foreach \x in {2.6,3.4}{
    \fill[teal,opacity={borne(3*\u-\i)}] (\x,{3-.68*\i}) circle (.24);
  }
}
\node[orange,scale=1.4,opacity=\q] at (3,.65) {$?$};
\node[blue,opacity=\r] at (3,.65) {$3\times 2=6$};
```

Regarder [l’une après l’autre, ou ensemble](../../public/data/2eme-bac-sc-ex/probabilites/figures/poignee.py)
et [les deux penalties](../../public/data/2eme-bac-sc-math/calcul-probabilites/figures/gardien.tikz).
Dans le premier cas, six tirages ordonnés deviennent une seule poignée.
Dans le second, la nouvelle information réduit les issues possibles.
L’[API des tirages](../../engines/tikz/README.md#tirages-et-calculs-reproductibles-en-37)
permet de contrôler le dénombrement et de le comparer à une simulation.

### Relier une figure à un curseur

Les lignes `%!` commandent la figure. LaTeX les ignore : le code reste compilable.

```tikz
%! description {Un point tourne sur le cercle ; son projeté donne le cosinus}
%! vue -1.6:1.6 -1.35:1.35
%! curseur a = 40 [0:360:1] {$\theta$}
\draw[->,gray] (-1.5,0) -- (1.5,0);
\draw[->,gray] (0,-1.25) -- (0,1.25);
\draw (0,0) circle (1);
\coordinate (M) at (\a:1);
\coordinate (H) at ({cos(\a)},0);
\draw[blue,thick] (0,0) -- (M) node[above right] {$M$};
\draw[dashed,gray] (M) -- (H);
\draw[blue,very thick] (0,0) -- (H);
```

| Ligne | Effet |
|---|---|
| `%! curseur a = 1 [0:5:0.1] {$a$}` | un curseur ; la valeur s'écrit `\a`. `lecture 4` à la fin ajoute un bouton qui le parcourt en 4 secondes |
| `%! montre (0,0) -- (3,0)` | une main montre le geste, jusqu'au premier de l'élève |
| `%! point M = (1,2) dans 0:4 0:3` | un point que l'on déplace ; `\Mx`, `\My` |
| `%! calcule d = sqrt((\Mx)^2+(\My)^2)` | une valeur calculée |
| `%! exact A = integre(x^2, x, 0, a)` | un calcul exact, expliqué plus bas |
| `%! affiche {$d=\num{\d}$ \\ distance}` | une lecture sous la figure |
| `%! etat x=0, v=3` puis `%! derive x=\v, v=-\x` | un mouvement donné par une équation différentielle |
| `%! vue -5:5 -3:3` | un cadre fixe, à mettre dès que quelque chose bouge |
| `%! vue 0:10 0:100 cadre 3:2` | chaque axe prend sa propre échelle, et la figure remplit un cadre 3:2 |
| `%! explore` | l'élève agrandit et déplace la vue ; à garder pour l'exploration libre, pas pour une fiche |
| `%! type dynamique` | le type voulu : `figure`, `animation` ou `dynamique` |

### Faire toucher, poser, écrire, relier et vérifier

Ces gestes font répondre l'élève dans le dessin. Ils ne vont ni dans une fiche express ni dans un quiz, où aucune
figure ne se règle. Les blocs **Gestes de l'élève** de l'Atelier donnent un départ.

L'élève touche des parts, puis demande la correction :

```tikz
%! vue -2.3:2.3 -2.3:2.3
%! description {Un disque découpé en huit parts à colorier}
%! touche p = 0 fois 8 {Part}
%! verifie {Vérifier} si \pn>0
%! mission {La moitié du disque est coloriée.} : \pn==4
%! conseil {Le disque a $8$ parts égales. Combien en faut-il pour la moitié ?}
\foreach \i in {0,...,7} {
  \pgfmathsetmacro{\q}{70*\p[\i]}
  \filldraw[touche={p:\i},fill=blue!\q!white,draw=black!75,thick] (0,0) -- ({45*\i}:2) arc ({45*\i}:{45*\i+45}:2) -- cycle;
}
```

Il glisse des tuiles dans des cases :

```tikz
%! vue -1.5:5.9 -.8:2.5
%! description {Une somme à compléter avec des tuiles}
%! case K = (0,0) 1.4x1 {premier terme}
%! case L = (2.2,0) {second terme}
%! tuile A = (-.6,1.9) {$x^2$}
%! tuile B = (1,1.9) {$4$}
%! tuile C = (2.6,1.9) {$4x$}
%! tuile D = (4.2,1.9) {$2x$}
%! verifie {Vérifier} si \Kn*\Ln>0
%! mission {La somme est juste.} : (\K==1 && \L==3) || (\K==3 && \L==1)
%! conseil {Découpez le rectangle en un carré et un rectangle.}
\node at (1.1,0) {$+$}; \node[right] at (3.1,0) {$=x(x+4)$};
```

Il écrit sa réponse avec un petit clavier. Toute écriture égale à la réponse attendue est juste, et vous pouvez exiger une forme :

```tikz
%! vue -1.4:4.9 -.8:.8
%! description {Une forme développée à écrire}
%! saisie K = (3,0) 3x.95 {forme développée} attend {x^2+6x+9}
%! verifie {Vérifier} si \Kn
%! mission {Forme développée} : \Kjuste && \Kreduit
%! conseil {Il manque le double produit : $2\times x\times3$.} si K vaut {x^2+9}
%! conseil {La réponse est exacte. Développez-la et réduisez-la.} si \Kjuste
%! conseil {Utilisez $(a+b)^2=a^2+2ab+b^2$.}
\node[left] at (1.4,0) {$(x+3)^2=$};
```

Il relie deux objets, en tirant un trait ou en touchant l'un puis l'autre :

```tikz
%! vue -1:5.2 -.7:2
%! description {Deux fractions à relier à leur écriture décimale}
%! prise A = (0,1.3) 1.6x.9 {$\frac12$}
%! prise B = (0,0) {$\frac34$}
%! cible K = (4.2,1.3) 1.6x.9 {$0{,}75$}
%! cible L = (4.2,0) {$0{,}5$}
%! verifie {Vérifier} si \A*\B>0
%! mission {Écritures décimales} : \A==2 && \B==1
%! conseil {Un demi, c'est la moitié de $1$.}
```

| Ligne | Effet |
|---|---|
| `%! touche a = 0 {Voyant}` et `touche=a` sur l'objet | `\a` passe de 0 à 1 à chaque toucher |
| `%! touche m = 0 {carte A, carte B}` et `touche={m:2}` | un seul choix : `\m` vaut 2 |
| `%! case K = (0,0) 1.4x1 {nom}` | une case ; `\K` est la valeur de la tuile posée, `\Kn` son rang |
| `%! tuile A = (0,2) {$4x$} vaut 4` | une tuile ; `\A` est le rang de sa case, 0 en réserve |
| `%! saisie K = (3,0) 3x.9 {nom} attend {5x+4}` | une réponse à écrire ; `\Kjuste`, `\Kreduit`, `\Kfactorise`, `\Kirreductible` valent 0 ou 1 |
| `%! prise A = (0,0) 2x1 {texte}` et `%! cible K = (4,0) 2x1 {texte}` | deux objets à relier ; `\A` est le rang de la cible. Avec plus de prises que de cibles, une cible reçoit plusieurs traits |
| `%! verifie {Vérifier} si \pn>0` | les objectifs se jugent au bouton, quand la réponse est complète |
| `%! conseil {…} si \pn>4` | une aide après une réponse fausse |

Une ligne `si K vaut {x^2+9}` prévoit une erreur courante et lui répond. Comptez une question par figure, et des objets d'au moins un centimètre. Toutes les valeurs sont dans le
[guide du moteur](../../engines/tikz/README.md#toucher-poser-vérifier).

### Faire calculer la figure

Une dérivée recopiée à la main peut être fausse. Avec `%! exact`, le moteur la calcule, et la courbe, les points et le
texte utilisent la même réponse.

```tikz
%! description {Une courbe et les deux points où sa tangente est horizontale}
%! vue -3:3 -3:3 cadre 1:1
%! exact f(x) = x^3 - 2x
%! exact df(x) = derive(f(x), x)
%! exact R = resous(df(x) = 0, x)
\repere{-3:3}{-3:3}
\draw[blue,very thick] plot[domain=-1.95:1.95] (\x,{f(\x)});
\foreach \r in \R {
  \draw[red,thick] ({\r-.8},{f(\r)}) -- ({\r+.8},{f(\r)});
  \fill[red] (\r,{f(\r)}) circle (2pt);
}
\node[anchor=west] at (-2.9,2.6) {$f'(x)=\exact{df}$};
```

On peut demander `derive`, `primitive`, `integre`, `limite`, `resous`, `equadiff`, `taylor`, `simplifie`, `developpe` et
`factorise`. `$A\egal{A}$` écrit « = » devant une valeur exacte et « ≈ » devant une valeur approchée. Une question sans
réponse est refusée avec la raison. L'enregistrement garde les réponses : l'élève n'attend aucun calcul. Le détail est dans
le [guide du moteur](../../engines/tikz/README.md#calcul-exact).

### Animer

Une valeur de 0 (absent) à 1 (en place) pilote chaque geste.

| Option | Effet |
|---|---|
| `trace=\u`, `ecris=\u`, `pousse=\u`, `monte=\u` | le trait avance, le texte s'écrit, l'objet grandit ou apparaît |
| `devient={…:\u}` | une forme ou une formule en devient une autre ; les termes communs d'une formule glissent à leur nouvelle place |
| `suit={…:\u}`, `deforme={…:\u}`, `zoom={(1,1):1+\u}` | suivre un chemin, déformer le plan, agrandir |
| `passe`, `flash`, `cerne`, `souligne` | attirer l'œil un instant |

Dans un schéma de géométrie, le dessin porte les noms des objets, les mesures utiles et
les marques de construction. Écrivez le calcul et sa justification sous le dessin,
dans la phrase de l’étape. Gardez `devient` pour une animation dont le sujet est
la transformation d’une expression algébrique.

### Raconter en étapes

Dans une fiche, l'animation se découpe en étapes. Chaque étape a sa phrase, puis les valeurs que la figure
rejoint en douceur ; le bilan dit ce qu'il faut retenir.

```tikz
%! vue -1.2:4 -1.2:4.6
%! description {Quand on avance de 1, la droite monte de 2}
% etape {Une droite passe par $(0\,;1){.}$} : u=0 | g=1 1.2s
% etape {On avance de $1{.}$} : u=1 1s
% etape {On monte de $2{.}$} : u=2 1.2s
% bilan {Le coefficient directeur est $2{.}$} : k=1 0.8s
\repere{-1:3.8}{-1:4.4}
\draw[thick,trace=\g,domain=-.95:1.65] plot (\x,{2*\x+1});
\pente[avance=\u]{(0,1)}{2}
```

Pour qu'un élève suive sans effort :

1. **Une étape, un geste.** Ce qui bouge est ce dont parle la phrase, rien d'autre.
2. **La phrase d'abord courte** : une dizaine de mots, au présent, avec le mot du cours.
3. **Le noir est donné, le bleu est à regarder, le gris aide à construire.** Le bleu change de place d'une étape à l'autre ; tout mettre en bleu, c'est ne rien montrer.
4. **Laisser le temps** : de 0,8 à 1,6 seconde par geste ; plus pour une construction qui se répète.
5. **Effacer ce qui ne sert plus** : `opacity=\a` ramène un ancien trait au gris ou le retire.
6. **Finir sur une image qui se suffit** : la dernière image, imprimée, doit rappeler l'idée.

L’allure par défaut démarre et finit en douceur. `~pose` commence à pleine vitesse puis freine, `~cascade` fait partir les objets l'un après
l'autre ; évitez `~rebond` et `~elastique`, qui attirent l'œil sans rien expliquer.

Dans les fiches, une figure animée démarre seule quand elle apparaît à l'écran. Sous la phrase, un bouton
la met en pause et un trait par étape permet d'y revenir. Le format des étapes est décrit dans
[FORMAT_EXPRESS.md](FORMAT_EXPRESS.md).

### Faire lire une projection

Quelle partie du vecteur orange agit dans le sens du bleu ? On commence par la
perpendiculaire, puis on reporte la projection juste sous la droite. Quand l’angle
passe par 90°, la flèche verte se résorbe avant de repartir dans l’autre sens.

```tikz
%! vue -2.6:3.7 -1:3.6
%! description {La projection du vecteur orange change de sens en passant par l’angle droit.}
%! calcule xB = 2.4*cos(\a)
%! calcule yB = 2.4*sin(\a)
% etape {On projette la pointe du vecteur orange sur la droite du vecteur bleu.} : a=45 | p=1 1s
% etape {La projection suit le vecteur bleu. Le produit scalaire est positif.} : p=2 1s
% etape {À $90^\circ$, la projection est nulle, donc $\vec u\cdot\vec v=0$.} : a=90 2s
% bilan {À $135^\circ$, la projection a changé de sens, donc $\vec u\cdot\vec v\lt0$.} : a=135 2s
\draw[thin,gray] (-2.3,0) -- (3.3,0);
\draw[blue,very thick,->] (0,0) -- (3,0) node[above=2pt] {$\vec u$};
\projete[mesure,decalage=-.36,couleur=teal,sans nom,avance=\p]{(0,0)}{(3,0)}{(\xB,\yB)}
\draw[orange,very thick,->] (0,0) -- (\xB,\yB) node[above=2pt] {$\vec v$};
\fill (0,0) circle (1.8pt);
```

- `avance` de 0 à 1 trace la perpendiculaire. De 1 à 2, elle révèle la mesure orientée.
- `decalage=-.36` déplace la mesure de 0,36 unité vers la droite quand on regarde de A vers B. Un décalage positif la place à gauche.
- `sans nom` retire le nom du pied. `sans marque` convient si l’angle droit est déjà codé.
- Les étiquettes isolées `$u$`, `$v$`, `$\vec u$` et `$\vec v$` gagnent 10 % avant la mesure de leur encombrement. Le corps d’une équation reste inchangé.

### Faire évoluer un nombre sous la figure

Dans une fiche Express, `% etape` et `% bilan` alimentent le bandeau sous la figure.
La barre verticale de la première étape sépare les valeurs initiales des gestes à jouer.
Avec `\num`, le nombre suit le mouvement, y compris après une pause. À l’impression,
chaque phrase reprend la valeur atteinte à la fin de son étape.

```tikz
%! vue -.6:4.7 -.6:2
%! description {Un point glisse sur la demi-droite issue de A.}
% etape {La distance augmente. On lit $AM=\num[precision=1,zerofill]{\xM}$.} : xM=1 | xM=4 3s
% bilan {Le point revient à mi-chemin. La distance vaut $AM=\num{\xM}$.} : xM=2 2s
\draw[gray,->] (0,0) -- (4.5,0);
\draw[blue,very thick] (0,0) -- (\xM,0);
\fill (0,0) circle (2pt) node[above] {$A$};
\fill[blue] (\xM,0) circle (2pt) node[above] {$M$};
```

Dans une **Application**, placez la question dans l’énoncé. Donnez à la figure
un titre qui indique quoi observer. Faites décrire le geste par le bandeau et
réservez la démonstration complète aux étapes de la solution dépliable. Vérifiez
que la figure permet de chercher avant d’ouvrir la solution.

## 8. Courbes et repères

Quand une droite animée balaie les deux axes, `\repere[valeurs au bord]{-2:4}{-2:4}`
aligne les nombres au pied et à gauche de la grille. Prévoyez une marge pour ces
deux rangées. Un zoom qui fait apparaître une graduation préserve désormais
l’identité des autres nombres sur chaque axe.


Les repères sont ceux de `pgfplots`. Le moteur ajoute seul des points là où la courbe tourne, et la
coupe à une asymptote ou à un saut : `plot (\x,{1/\x})` ne trace pas de trait vertical en $0$.

```tikz
%! description {Parabole et valeur remarquable}
\begin{axis}[axis lines=middle,xmin=-1,xmax=3,ymin=-3,ymax=4,width=8cm,height=6cm,
  extra x ticks={1.41},extra x tick labels={$\sqrt2$},extra x tick style={grid=major}]
\addplot[blue,thick,domain=-1:2.4,samples=80] {x^2-2};
\end{axis}
```

| Pour | On écrit |
|---|---|
| une échelle logarithmique | `\begin{semilogyaxis}`, `semilogxaxis`, `loglogaxis`, ou `ymode=log` |
| une courbe polaire | `\begin{polaraxis}` |
| plusieurs repères alignés | `\begin{groupplot}[group style={group size=2 by 1}]` puis `\nextgroupplot` |
| une aire entre deux courbes | `\addplot[blue!15] fill between[of=f and g]` avec `name path=f` et `name path=g` |
| des barres | `ybar`, `xbar`, `ybar stacked`, `ybar interval` (histogramme) |
| des données | `coordinates {(0,1)(1,3)}` ou `table[x=t,y=v,row sep=\\] {…}` |
| des incertitudes | `error bars/.cd,y dir=both,y explicit` et `(1,2)+-(0,.3)` |

```tikz
%! description {Histogramme}
\begin{axis}[ybar interval,width=7cm,height=5cm]
\addplot[fill=blue!20,draw=blue] coordinates {(0,2)(1,4)(2,6)(3,3)(4,0)};
\end{axis}
```

```tikz
%! description {Une rosace en coordonnées polaires}
\begin{polaraxis}
\addplot[domain=0:360,samples=240,blue,thick,fill=blue!12] {2*cos(3*x)};
\end{polaraxis}
```

```tikz
%! description {Croissance exponentielle : une droite en échelle logarithmique}
\begin{semilogyaxis}[grid=both,width=7cm,height=5.4cm]
\addplot[domain=0:5,blue,thick] {exp(x)};
\end{semilogyaxis}
```

Une surface, une courbe de l'espace ou des lignes de niveau se tracent avec `\addplot3` :

```tikz
%! description {Selle de cheval}
\begin{axis}[view={30}{30},grid=major,xlabel=$x$,ylabel=$y$,zlabel=$z$]
\addplot3[surf,domain=-2:2,samples=17] {x^2-y^2};
\end{axis}
```

```tikz
%! description {Lignes de niveau}
\begin{axis}[view={0}{90},width=7cm,height=7cm]
\addplot3[contour gnuplot={number=8},domain=-2:2,samples=31] {x^2+2*y^2};
\end{axis}
```

Champ de vecteurs : `\addplot3[quiver={u={-y},v={x},scale arrows=.16},-stealth] {0};`, ou le
raccourci `\champ` de la partie 11. Sur un téléphone, gardez `samples` sous 25 pour une surface.

## 9. Géométrie plane

Les commandes sont celles de `tkz-euclide` : on définit, on récupère le point, on dessine, on code.

```tikz
%! description {Un triangle, son cercle circonscrit et un angle codé}
\tkzDefPoints{0/0/A,4/0/B,1/3/C}
\tkzDefTriangleCenter[circum](A,B,C) \tkzGetPoint{O}
\tkzDrawPolygon[thick](A,B,C)
\tkzDrawCircle[blue](O,A)
\tkzMarkAngle[size=.6](B,A,C)
\tkzDrawPoints(A,B,C,O)
\tkzLabelPoints[below](A,B,O)
\tkzLabelPoints[above](C)
```

| Besoin | Commande |
|---|---|
| milieu, barycentre | `\tkzDefMidPoint(A,B)`, `\tkzDefBarycentricPoint(A=1,B=2)` |
| image par une transformation | `\tkzDefPointBy[rotation=center O angle 60](A)`, `translation`, `homothety`, `symmetry`… |
| centre d'un triangle | `\tkzDefTriangleCenter[in \| circum \| ortho \| centroid](A,B,C)` |
| médiatrice, bissectrice, tangente | `\tkzDefLine[mediator](A,B)`, `[bisector]`, `[tangent from=P]` |
| intersection | `\tkzInterLL`, `\tkzInterLC`, `\tkzInterCC` |

Après chaque définition : `\tkzGetPoint{M}`, ou `\tkzGetPoints{M}{N}` s'il y a deux points.

## 10. Espace

```tikz
%! description {Section d'un cube par un plan}
%! curseur t = 30 [0:90:1] {tour}
\begin{scope}[3d view={\t}{20}]
\solide[arete=2,fill=blue!10,coupe={(1,1,1):.4},style coupe={fill=blue!35}]{cube}
\end{scope}
```

Les arêtes cachées passent seules en pointillés. Types : `cube pave prisme pyramide tronc
tetraedre octaedre dodecaedre icosaedre cylindre cone sphere tore plan surface revolution`.
`patron=\u` déplie le solide, `coupe={A,B,C}` le coupe par trois points, `garde=dessous` enlève
un morceau.

`\tdplotsetmaincoords{70}{110}` et `tdplot_main_coords` (paquet `tikz-3dplot`) sont aussi compris.

Donnez un nom à une surface (`nom=S`) pour y tracer ensuite. Ce qui passe derrière devient pâle ou en tirets.

```tikz
%! description {Un point d'une surface, sa normale et son plan tangent}
\begin{scope}[3d view={30}{25}]
\solide[z={1-.3*(\x*\x+\y*\y)},domaine x={-1.5:1.5},domaine y={-1.5:1.5},nom=S,fill=blue!12,draw=blue]{surface}
\plantangent[taille=.9]{S}{.4,-.4}
\pointnappe[taille=.8]{S}{.4,-.4}{M}
\draw[->,teal,thick] (M) -- (M-n);
\end{scope}
```

Les autres commandes (`\geodesique`, `\lignesniveau`, `\courbenappe`, `\frenet`…) sont dans la
[référence du moteur](../../engines/tikz/README.md#surfaces-et-courbes). La galerie de l'atelier en donne des exemples
dans « Plusieurs variables » et « Géométrie différentielle ».

### Une sphère et un plan sur papier

Dans **Galerie · Espace**, choisissez **Plan extérieur**, **Plan tangent**,
**Plan sécant** ou **Plan passant par le centre**. Le rayon vaut 2 dans les
quatre dessins. Le plan a pour équation `z = d`. Pour une classe, masquez
d’abord les résultats et faites prévoir la forme de l'intersection avant
de comparer la distance au rayon.

```tikz
%! description {Le plan coupe la sphère suivant un cercle de centre H.}
%! vue -3.3:3.3 -2.25:2.55
\begin{scope}[3d view={25}{21}]
\solide[rayon=2,sommets=O,fill=blue!7,draw=black,paralleles=0,
  coupe={(0,0,1):1.2},nom pied=H,point coupe=M,angle coupe=-10,
  style coupe={draw=orange,fill=orange!16,line width=1pt}]{sphere}
\end{scope}
\draw[blue,thick] (O) -- (H);
\draw[orange,thick] (H) -- (M);
\draw[dashed] (O) -- (M);
\fill (O) circle (1.6pt) node[below left] {$\Omega$};
\fill (H) circle (1.6pt) node[above left] {$H$};
\fill (M) circle (1.6pt) node[right] {$M$};
```

Ici, `H` est le projeté orthogonal de Ω sur le plan et `M` appartient au cercle.
Dans le triangle rectangle en H, le théorème de Pythagore donne
`HM = √(2² − 1,2²) = 1,6`. Si vous changez la distance, adaptez aussi la
construction. À la tangence, H et M coïncident. Au-delà de 2, seul H existe.

### Huit autres modèles de figures fixes

| Galerie | Premier dessin | Second dessin |
|---|---|---|
| Groupes de Galois | Trois racines de X³ − 2 | Corps fixes et sous-groupes |
| Groupes quotients | Classes sur un cadran | Diagonales du réseau entier |
| Plusieurs variables | Deux coupes de la selle | Niveaux de la même fonction |
| Géométrie différentielle | Cercle osculateur | Triangle sphérique à trois angles droits |

Pour aligner des centres de tailles différentes, activez `on grid` avec
`node distance=1cm and 2cm`. La première distance est verticale et la seconde
horizontale. Avec une seule distance, elle est mesurée suivant la direction
du déplacement, y compris en diagonale.

### Guider le regard avec la caméra

`%! vue` fixe les limites de départ. `%! camera (x,y) {zoom}` suit un centre dans
les coordonnées du dessin. À 1, le zoom garde l’échelle initiale. Les lettres gardent
leur taille à l’écran. Pour tourner, changez les deux angles de `3d view`
en degrés. L’exemple part d’une vue basse et s’élève pour révéler la face supérieure.

```tikz
%! vue -3:3 -2.7:2.7
%! description {Le cube pivote et découvre sa face supérieure.}
%! calcule az = 15+52*\u
%! calcule el = 12+23*\u
%! camera (0,0) {1+.09*sin(180*\u)^2}
% etape {La face supérieure paraît étroite quand on regarde presque de face.} : u=0 | 1s
% bilan {La vue plongeante révèle la profondeur du cube. Ses arêtes gardent la même longueur réelle.} : u=1 3.6s
\begin{scope}[3d view={\az}{\el}]
\solide[arete=2,fill=blue!12]{cube}
\end{scope}
```

Pour une section de sphère, ralentissez au contact avec le plan. Élevez ensuite
le regard pour ouvrir l’ellipse et terminez dans une vue où le triangle rectangle
se lit en entier. Pour une orbite libre dans l’Atelier, utilisez `%! rotation az el`
avec `3d view={\az}{\el}`. L’élève peut aussi y
[tirer un point sur un plan, une droite ou une sphère](../../engines/tikz/README.md#tirer-un-point-dans-lespace). Dans une fiche, pilotez les angles par les étapes.
L’[API de la caméra](../../engines/tikz/README.md#caméra-et-haute-définition) permet aussi de
relier plusieurs vues sans arrêt intermédiaire.

## 11. Schémas

### Probabilités et expériences aléatoires

Pour raconter une expérience entière, partez d’une scène du chapitre
[Probabilités de 2e bac sciences expérimentales](../../public/data/2eme-bac-sc-ex/probabilites/figures/) :
`remise.py` (avec ou sans remise), `poignee.py` (successif ou simultané), `ordres.py` (trois couleurs), `galton.py` (loi binomiale).
Les commandes TikZ ci-dessous conviennent à une figure plus courte.

Commencez par montrer le matériel de l’expérience. Indiquez ce que l’on relève,
si l’ordre compte et si l’objet tiré retourne dans l’urne. Faites ensuite apparaître
les issues favorables. Gardez le calcul dans la phrase du bilan.

```tikz
%! vue -1.35:6.05 -2.45:1.05
%! description {Six couples ordonnés de dés ont pour somme sept.}
% etape {Le dé bleu donne $1$. Il faut un $6$ sur le dé orange.} : a=0 | a=1 1s
% etape {Pour chaque face bleue, une seule face orange convient.} : a=6 2.8s
% bilan {Sur $36$ couples équiprobables, six donnent $7$. La probabilité vaut $\frac16$.} : .8s
\issues[somme=7,colonnes=3,taille=.81,avance={\a/6}]{de}{6}{2}
```

| Matériel | Emploi |
|---|---|
| `\urne[taille=3.4]{(0,0)}` | Récipient centré en O. Dessinez les boules après le récipient. |
| `\boule[couleur=green,nom={$3$}]{(0,0)}` | La boule porte son numéro pendant tout le trajet. |
| `\piece[angle=180]{(0,0)}{1}` | 1 pour pile, 2 pour face. Un demi-tour révèle l’autre côté. |
| `\de[couleur=orange]{(1,1)}{6}` | Face de 1 à 6. `taille` règle le côté. |
| `\eleves[colonnes=6]{(0,0)}{11}` | Onze silhouettes sur deux rangées à partir de la première place. |
| `\issues[mode=simultane,seuil=4,compte=2,debut=1]{boule}{6}{2}` | Paires parmi six boules, toutes deux dans les quatre premières. Les numéros distinguent les paires. |

`\issues{type}{n}{k}` utilise `n` objets distincts et `k` tirages. Les modes
`remise`, `successif` et `simultane` correspondent respectivement aux listes avec
répétition, aux arrangements sans répétition et aux combinaisons. Par défaut,
le tirage se fait avec remise. `somme` filtre la somme des numéros. `compte`
retient les suites où exactement ce nombre de tirages sont dans le groupe
de 1 à `seuil` inclus. Pour une pièce, le seuil par défaut compte les piles.
`avance` de 0 à 1 révèle les résultats dans l’ordre. Cette liste est exhaustive
pour le filtre choisi. Pour une fréquence observée, indiquez au contraire
qu’il s’agit d’une série particulière de lancers.

**Montrer le rôle de la remise.** Placez les quatre mêmes boules dans chaque
urne. Les boules 1 et 2 sont vertes, les deux autres rouges. Après la sortie
du 1, utilisez `premier=1` pour montrer les suites possibles. Comparez les
deux lignes dans deux figures successives.

```tex
\issues[mode=remise,premier=1,seuil=2,debut=1,colonnes=2,avance=\u]{boule}{4}{2}
\issues[mode=successif,premier=1,seuil=2,debut=1,colonnes=2,avance=\u]{boule}{4}{2}
```

Au premier passage, quatre couples commencent par 1. Au second, le couple
$(1,1)$ disparaît, tandis que $(1,2)$ montre qu’une autre boule verte est
encore possible. Pour un tirage simultané, retirez `premier` et passez à
`mode=simultane`. Les six paires sont présentées une seule fois. `debut`
décale les numéros **affichés**. Les filtres portent toujours sur les indices
de 1 à `n`.

**Faire réfléchir avant le bilan.** Faites varier une seule règle à la fois.
Après ces trois expériences, inversez les deux boules et comparez le nombre
formé avec leur somme. Donnez ensuite le même numéro à deux boules distinctes,
puis comparez deux couleurs d’effectifs différents. Terminez en distinguant
« exactement une » de « au moins une », « verte puis rouge » de « une de chaque
couleur », puis en comparant deux seconds tirages après des premiers tirages
différents. Gardez les boules en entier dans le cadre aux deux extrêmes du
mouvement. La légende sous la figure donne le raisonnement et le calcul.

### Raccourcis Mathix

| On écrit | On obtient |
|---|---|
| `\repere[complexe]{-1:5}{-1:4}` | repère gradué ; sans `complexe`, axes $x$ et $y$ ; options `pas=2`, `sans grille`, `sans valeurs` ; `fine` ajoute une ligne pâle à mi-chemin, `valeurs x={-2,2}` et `valeurs y={1,3}` choisissent les nombres écrits ; `classique` donne le repère d'un manuel (axes noirs, $x$ et $y$ au bout des flèches), à accompagner de `\usetikzlibrary{classique}` ; `O=above left` déplace le « O » |
| `\droitegraduee[nom=$x$]{-4:4} \intervalle[blue]{[-2;3[}` | droite graduée et intervalle |
| `\arbre{$A$:$0{,}3$ {…},$\bar A$:$0{,}7$}` | arbre de probabilités |
| `\venn[region=inter]{$A$}{$B$}` | diagramme d'ensembles |
| `\cercletrigo[valeurs]{60}` | cercle trigonométrique |
| `\chaine{$x$/$\times 3$/$\div 3$,$3x$}` | programme de calcul, aller et retour |
| `\accolade{(0,0)}{(4,0)}{$n$ termes}`, `\cote{…}{…}{…}` | accolade, cote |
| `\champ{-\y,\x}{-2:2:.5}{-2:2:.5}` | champ de vecteurs |
| `\pie{45/Maths,55/Autres}`, `\moustache{2,4,5,7,10}` | statistiques |
| `\modeleaire{$a$,$b$}{$c$,$d$}` | produit lu comme une aire |

```tikz
%! description {Arbre de probabilités}
\arbre{$A$:$0{,}3$ {$B$:$0{,}2$,$\bar B$:$0{,}8$},$\bar A$:$0{,}7$ {$B$:$0{,}5$,$\bar B$:$0{,}5$}}
```

### Comprendre pas à pas

Onze schémas montrent un raisonnement du cours. Avec `avance=\u`, ils se construisent geste après geste : `\u=1` pour
le premier, `\u=2` pour le deuxième, et ainsi de suite.

| On écrit | L'élève voit |
|---|---|
| `\balance{$2x+3$}{$11$}` | une équation en équilibre ; `penche=\t` (de −1 à 1) la déséquilibre |
| `\bande[pris=2,total={$60$ DH},valeur={$24$ DH}]{5}` | une fraction d'une quantité ; `\bande{$x$/3,$12$/2}` pour des parts inégales |
| `\sauts[nom=u]{1}{2}{4}` | une suite arithmétique : départ, saut, nombre de sauts ; `\sauts{0}{5,-2}` pour une somme de relatifs |
| `\pente[dx=1,noms={$1$,$a$}]{(0,1)}{2}` | on avance de `dx`, on monte du coefficient directeur |
| `\trianglerectangle[noms={A,B,C},angle=$\alpha$,marque=cos,mots]{4}{3}` | les deux côtés du cosinus (`sin`, `tan`), leur nom avec `mots` |
| `\projete[nom=H,mesure]{A}{B}{C}` | le projeté orthogonal de `C` sur `(AB)`, l'angle droit |
| `\chasles[noms={A,B,C}]{(0,0),(1.6,2.1),(4.4,.4)}` | des vecteurs bout à bout, puis leur somme |
| `\lecture[noms={$a$,$f(a)$}]{\x*\x/2}{2}` | l'image d'un nombre : axe, courbe, axe |
| `\antecedents[nom=$k$,solution=<]{\x*\x-1}{-2:2}{1}` | les solutions de $f(x)=k$ ; `solution=<` ou `>` colorie celles d'une inéquation |
| `\tableausignes[produit=$P(x)$]{$-2$,$1$}{…}` | le signe d'un produit ; pour chaque facteur `-0+\|+`, avec `d` pour une valeur interdite |
| `\dichotomie[etapes=4]{\x*\x-2}{1:2}` | l'intervalle coupé en deux, la moitié gardée ; `bas` et `ecart` placent les segments |

**Pour expliquer la dichotomie**, montrez ce qui fait choisir une moitié.
Par exemple, le côté du carré d’aire 2 est compris entre 1 et 2. Le carré
de côté 1,5 est trop grand. Le suivant, de côté 1,25, est trop petit.

```tex
%! vue -.9:5.9 -.6:4.8
% etape {Le côté cherché est compris entre $1$ et $2$.} : u=0 | 1s
% etape {Le carré de côté $1{,}5$ est trop grand. On garde la moitié gauche.} : u=1 1.4s
% etape {Le côté $1{,}25$ donne un carré trop petit. On garde la moitié droite.} : u=2 1.4s
% bilan {Après trois partages, $1{,}375<\sqrt2<1{,}5$.} : u=3 1.4s
\dichotomie[largeur=5,bas=3.65,ecart=1.1,etapes=3,avance=\u]{\x*\x-2}{1:2}
```

Avec `largeur`, chaque ligne agrandit la moitié retenue pour laisser ses
deux bornes lisibles. Chaque point orange marque le milieu testé. La lecture
s’arrête si ce milieu est la solution. Sans `largeur`, chaque ligne garde
l’échelle initiale. Dans les deux cas, vérifiez auparavant la continuité et
le changement de signe aux bornes.

`\pente`, `\lecture`, `\antecedents` et `\dichotomie` ne tracent ni la courbe ni les axes : ajoutez `\repere` et votre
`plot`, avec la même fonction.

```tikz
%! vue -3.2:3.2 -2.5:.9
%! description {Une balance en équilibre : on retire la même chose des deux côtés}
% etape {La balance est en équilibre : $2x+3=11{.}$} : b=0, c=0 | a=1 1s
% etape {On retire $3$ des deux côtés.} : b=1 1.4s
% etape {On partage en deux.} : c=1 1.4s
% bilan {La solution est $x=4{.}$} : k=1 0.8s
\begin{scope}[opacity={\a*(1-\b)}]\balance{$2x+3$}{$11$}\end{scope}
\begin{scope}[opacity={\b*(1-\c)}]\balance{$2x$}{$8$}\end{scope}
\begin{scope}[opacity=\c]\balance{$x$}{$4$}\end{scope}
```

```tikz
%! description {Le signe d'un produit de deux facteurs}
% etape {On écrit le signe de chaque facteur.} : u=0 | u=2 3s
% etape {Dans chaque colonne, on applique la règle des signes.} : u=3 2s
% bilan {$P(x)<0$ entre $-2$ et $1{.}$} : k=1 0.8s
\tableausignes[produit=$P(x)$,avance=\u]{$-2$,$1$}{$x+2$/-0+|+, $x-1$/-|-0+}
```

```tikz
%! vue -2.6:3 -1.6:3.4
%! description {Les solutions d'une inéquation, lues sur la courbe}
\repere[sans valeurs]{-2.5:2.6}{-1.4:3.2}
\draw[thick,domain=-2.03:2.03] plot (\x,{\x*\x-1});
\antecedents[nom=$k$,solution=<,noms={$x_1$,$x_2$}]{\x*\x-1}{-2.03:2.03}{1.5}
```

```tikz
%! description {Le côté adjacent et l'hypoténuse}
\trianglerectangle[noms={A,B,C},angle=$\alpha$,marque=cos,mots]{4}{3}
```

```tikz
%! vue -.8:9.6 -2.2:1.9
%! description {On ajoute 2 à chaque terme}
\droitegraduee{0:9}
\sauts[nom=u]{1}{2}{4}
```

| La leçon parle de… | Figure à essayer d'abord |
|---|---|
| équations du 1er degré | `\balance`, `\bande` |
| fractions, pourcentages, proportionnalité | `\bande`, `\modeleaire` |
| nombres relatifs, suites arithmétiques | `\sauts` |
| suites récurrentes, point fixe | `\escalier` |
| fonctions : image, équation, inéquation | `\lecture`, `\antecedents` |
| signe d'un produit, d'un quotient | `\tableausignes` |
| fonctions affines, dérivée | `\pente`, `\secante`, `\tangente` |
| théorème des valeurs intermédiaires | `\dichotomie` |
| intégrale | `\rectangles` |
| trigonométrie | `\trianglerectangle`, `\cercletrigo` |
| vecteurs, produit scalaire | `\chasles`, `\projete` |
| probabilités, dénombrement | `\arbre`, `\barres`, `\venn` |

### Études : suites, aires, racines n-ièmes

La fonction s'écrit avec `\x`. Avec `avance=\u`, la construction avance quand `\u` grandit.

| On écrit | On obtient |
|---|---|
| `\escalier[termes=5]{sqrt(\x+2)}{0:3}{0.4}` | suite $u_{n+1}=f(u_n)$ : courbe, droite $y=x$, termes sur l'axe ; options `nom=v`, `sans noms` |
| `\rectangles[n=8,cote=milieu]{\x*\x/5+1}{0:4}` | aire approchée par des rectangles ; `cote=gauche`, `droite` ou `milieu` |
| `\racinesunite[module=2,argument=30]{5}` | les 5 solutions de $z^5=a$ sur leur cercle |

Ces schémas ne tracent pas les axes : ajoutez `\repere` ou vos propres flèches.

### Scènes : lieux, régions, courants, réseaux

| On écrit | On obtient |
|---|---|
| `\implicite{\x*\x+4*\y*\y-4}{-3:3}{-2:2}` | la courbe d'équation F(x ; y) = 0 |
| `\region{min(\y-\x*\x,2-\y)}{-2:2}{-1:3}` | la région où F(x ; y) > 0 ; `min` pour « et », `max` pour « ou » |
| `\lieu{\t}{0:360}{M}{…}` | la trace du point `M` quand `\t` varie ; le dernier groupe le construit |
| `\secante{\x*\x/4}{1}{\h}`, `\tangente{\x*\x/4}{1}` | la sécante entre a et a + h ; quand `\h` va vers 0, elle devient la tangente |
| `\courants[avance=\u]{-\y,\x}{-3:3}{-2:2}` | les lignes de courant d'un champ, parcourues par un éclat bleu |
| `\barres[avance=\u,marque=2]{pile/12,face/18}` | des barres qui poussent l'une après l'autre |
| `\reseau[marque={A-B}]{A-B/3,B-C,C-A}` | un graphe qui se range seul, avec un chemin en bleu |

```tikz
%! description {Le milieu d'un segment dont une extrémité tourne sur un cercle}
\coordinate (A) at (4,0);
\draw[gray] (0,0) circle (2);
\lieu{\t}{0:360}{M}{\coordinate (P) at (\t:2); \coordinate (M) at ($(A)!.5!(P)$);}
\fill (A) circle (2pt) node[right] {$A$};
```

```tikz
%! description {La région au-dessus d'une parabole et sous une droite}
\region{min(\y-\x*\x,\x+1.5-\y)}{-2:2}{-.5:3.2}
\implicite[black]{\y-\x*\x}{-1.8:1.8}{0:3.2}
```

```tikz
%! description {Un réseau de quatre villes et le plus court chemin}
\reseau[marque={A-B,B-D}]{A-B/3,B-C/4,C-A/6,B-D/2,C-D/5}
```

Cinq fonctions aident à animer beaucoup d'objets : `borne(x,a,b)`, `va(a,b,u)` (de a à b), `adoucit(u)`,
`etale(\u,\i,8)` (huit objets partent l'un après l'autre) et `hasard(\i,1)` (un nombre entre 0 et 1, tiré
au sort une fois pour toutes : la figure ne tremble pas).

```tikz
%! description {Quarante points placés au hasard, toujours aux mêmes endroits}
\foreach \i in {1,...,40} \fill[blue!60] ({5*hasard(\i)},{3*hasard(\i,1)}) circle (2pt);
```

### Physique : mouvements, forces, circuits, ondes, lumière

**Un mouvement se calcule.** On donne le départ et l'équation ; le moteur la résout.

```tikz
%! description {Une masse au bout d'un ressort, et sa position au cours du temps}
%! vue -.4:7.2 -3.4:1.3
\mouvement{\t}{0:8}{x=1.4,v=0}{x'=\v,v'=-9*\x-.4*\v}
\support{(0,-.6)}{(0,1)}
\ressort{(0,0)}{({3.2+\x},0)}
\draw[blue,thick] ({3.2+\x},-.4) rectangle ({4+\x},.4);
\trajectoire{.4+.8*\t,-2.2+.8*\x}
% etape {On lâche la masse.} : t=0 | t=8 8s ~ lineaire
```

| Partie | Ce qu'on écrit |
|---|---|
| `{\t}` | le nom du temps ; les étapes le font avancer (`t=8 8s ~ lineaire`) |
| `{0:8}` | la durée étudiée |
| `{x=1.4,v=0}` | les valeurs au départ |
| `{x'=\v,v'=-9*\x-.4*\v}` | la dérivée de chaque grandeur |
| `[chocs={\y<0 : y=0,v=-.8*\v}]` | facultatif : quand la condition devient vraie, de nouvelles valeurs |

Une équation du second ordre s'écrit avec deux grandeurs : $x''=-9x$ devient `x'=\v,v'=-9*\x`.
Ensuite, `\x` et `\v` valent la position et la vitesse à l'instant `\t`, et `x(2)` la position à
l'instant 2. L'image ne dépend que de `\t` : l'animation peut reculer ou s'arrêter.

`\trajectoire{…,…}` trace le chemin suivi jusqu'à `\t`. On y met ce qu'on veut : `\x,\y` pour le chemin,
`\t,\x` pour un graphique, `\x,\v` pour un portrait de phase. Options : `releve=.2` (un point toutes les
0,2 unités de temps), `estompe` (le passé s'efface), `de={\t-2}` (seulement la fin), `points=1500` (plus lisse).

```tikz
%! description {Une balle qui rebondit, relevée à intervalles réguliers}
\mouvement[chocs={\y<0 : y=0,v=-.75*\v}]{\t}{0:5}{x=0,y=3.6,v=0}{x'=1.2,y'=\v,v'=-9.8}
\support{(-.3,0)}{(6.5,0)}
\trajectoire[releve=.1]{\x,\y}
```

| On écrit | On obtient |
|---|---|
| `\ressort[spires=9]{(0,0)}{(3,0)}` | un ressort entre deux points ; il s'étire sans perdre de spire |
| `\support{(0,0)}{(3,0)}` | un sol hachuré ; de droite à gauche, un plafond |
| `\forces[echelle=.2]{(M)}{(0,-9.8)/$\vec P$,(3,0)/$\vec T$/orange}` | des forces partant du même point |
| `\circuit[courant=\q]{gauche;haut;droite;bas}` | un circuit ; sur chaque côté, `composant/nom/état` |
| `\lignesdechamp[par=12,potentiels={.5,1}]{1/(-1,0),-1/(1,0)}{-3:3}{-2:2}` | lignes de champ et équipotentielles |
| `\ondes[lambda=.5,rayon=\t,vitesse=.4]{(0,0)}{-3:3}{-2:2}` | ondes circulaires ; deux sources pour les interférences |
| `\refraction[n1=1,n2=1.33,milieux={air,eau},avance=\u]{50}` | rayons réfracté et réfléchi ; au-delà de l'angle limite, réflexion totale |
| `\lentille[avance=\u]{2}{-3}{1}` | les trois rayons et l'image ; distance focale négative : lentille divergente |
| `\gaz[n=40,marque]{4}{3}{\t}` | des molécules dans une boîte ; `marque` en suit une |
| `\noyaux[lambda=.3]{60}{\t}` | des noyaux qui se désintègrent ; `\restants` les compte |

Composants d'un circuit : `pile`, `resistance`, `condensateur`, `bobine`, `interrupteur`, `lampe`, `diode`,
`amperemetre`, `voltmetre`, `moteur`. L'état va de 0 à 1 : interrupteur fermé, lampe allumée, condensateur chargé.

```tikz
%! description {La charge d'un condensateur dans un circuit RC}
\mouvement{\t}{0:3}{q=0}{q'=(1-\q)/1.2}
\circuit[courant={5*\q}]{pile/$E$;interrupteur/$K$/1,resistance/$R$;condensateur/$C$/\q;}
```

```tikz
%! description {L'image d'un objet par une lentille convergente}
\lentille{2}{-3.4}{1}
```

```tikz
%! description {Un rayon qui passe de l'air à l'eau}
\refraction[n1=1,n2=1.33,milieux={air,eau}]{50}
```

Dix modèles prêts à modifier sont dans l'atelier : ressort, rebonds, circuit, désintégration, planète,
effet Doppler, champ, réfraction, lentille, pendule double.

### Arithmétique et algèbre

Le moteur calcule les valeurs ; on donne seulement les nombres. Avec `avance=\u`, le schéma se
construit étape par étape quand `\u` grandit.

| On écrit | On obtient |
|---|---|
| `\tableloi[nom=$\times$,modulo=5,classes,marque=1]{1,2,3,4}{\x*\y}` | table d'une loi calculée, les `1` marqués |
| `\tableloi{$e$,$a$}{$e$,$a$;$a$,$e$}` | table écrite à la main, une ligne par `;` |
| `\horloge[pas=3]{7}`, `\horloge[fois=2,depart=1]{7}` | restes modulo 7 : on ajoute 3, ou on multiplie par 2 |
| `\treillis{12}` | diviseurs de 12, reliés de proche en proche |
| `\tablegroupe[quotient=centre]{D4}` | table d'un groupe fini, une couleur par classe |
| `\sousgroupes[distingues,etiquettes=type]{D4}` | tous les sous-groupes, reliés par inclusion |
| `\hasse[indices]{Q/$\mathbb{Q}$,L/$L$}{Q-L/2}` | treillis écrit à la main |
| `\cayley[classes=centre]{D4}` | graphe de Cayley |
| `\crible{50}` | crible d'Ératosthène |
| `\pavage[largeur=8]{21}{6}` | algorithme d'Euclide avec des carrés |
| `\produitmatrices[case=1-2]{1,2;3,4}{5,6;7,8}` | ligne fois colonne |
| `\application[depart=$G$,arrivee=$G'$,nom=$f$]{$a$,$b$,$c$}{$1$,$2$}{1/1,2/1,3/2}` | application entre deux ensembles |

```tikz
%! description {Table de multiplication modulo 5, les 1 sont marqués}
\tableloi[nom=$\times$,modulo=5,classes,marque=1]{1,2,3,4}{\x*\y}
```

```tikz
%! description {Les diviseurs de 60 rangés}
\treillis{60}
```

```tikz
%! description {Les puissances de 2 modulo 7}
\horloge[fois=2,depart=1]{7}
```

### Diagramme de flèches

```tikz
%! description {Diagramme commutatif}
\begin{tikzcd}
A \arrow[r,"f"] \arrow[d,"g"'] & B \arrow[d,"h"] \\
C \arrow[r,"k"'] & D
\end{tikzcd}
```

L'apostrophe de `"g"'` fait passer l'étiquette de l'autre côté. Styles : `hook`, `two heads`,
`dashed`, `maps to`, `Rightarrow`, `equal`, `bend left`, `curve={height=18pt}`, `shift left`,
`loop above`, `crossing over`. Une flèche va où l'on veut : `\arrow[from=1-1,to=2-3]`, ou `\rar`,
`\dar`, `\drar`.

Le théorème d'isomorphisme, avec une surjection et une injection :

```tikz
%! description {Théorème d'isomorphisme}
\begin{tikzcd}
G \arrow[r,"\varphi"] \arrow[d,two heads,"\pi"'] & \operatorname{im}\varphi \\
G/\ker\varphi \arrow[ur,hook,dashed,blue,"\tilde\varphi"'] &
\end{tikzcd}
```

Un diagramme dessiné sur [quiver](https://q.uiver.app) se colle tel quel, avec ses flèches entre
flèches.

### Diagramme en volume (`\xymatrix`)

La syntaxe de `xy-pic` est comprise. `\ar'[d][dd]` passe **derrière** : la flèche se coupe au
croisement. `^`, `_` et `|` placent l'étiquette ; `^(.3)` la fait glisser.

```tikz
%! description {Cube commutatif}
\xymatrix@C=1.6em@R=1.6em{
& K' \ar[rr] \ar[dl] \ar'[d][dd]^{e'} & & K \ar[dl] \ar[dd]^{e} \\
L' \ar[rr] \ar[dd]_{F'} & & L \ar[dd]^(.3){F} & \\
& P' \ar'[r][rr] \ar[dl] & & P \ar[dl] \\
Q' \ar[rr] & & Q & }
```

**Dans une fiche**, un diagramme s'écrit comme une formule : un bloc `eq` (ou un paragraphe) qui ne
contient que `tikzcd`, `\xymatrix` ou `tikzpicture` est dessiné, sans cadre.

```json
{ "t": "eq", "alt": "Composée de f et g", "aspect": 1.35, "width": "230",
  "text": "\\begin{tikzcd}G\\arrow[r,\"f\"]&G'\\end{tikzcd}" }
```

### Graphe

```tikz
%! description {Graphe complet à cinq sommets}
\graph[nodes={draw,circle,inner sep=2pt},clockwise,radius=1.4cm] {subgraph K_n[n=5]};
```

Un graphe libre s'écrit `\graph {a -> {b,c} -> d};`.

### Automate, chaîne de Markov

```tikz
%! description {Chaîne à deux états}
\begin{tikzpicture}[node distance=2.4cm]
\node[state] (a) {$A$};
\node[state,right=of a] (b) {$B$};
\path[->] (a) edge[loop left] node {$0{,}6$} (a) edge[bend left] node[above] {$0{,}4$} (b)
  (b) edge[loop right] node {$0{,}7$} (b) edge[bend left] node[below] {$0{,}3$} (a);
\end{tikzpicture}
```

### Étapes d'une méthode

```tikz
%! description {Trois étapes reliées}
\begin{tikzpicture}[start chain=going right,node distance=7mm,
  every node/.style={draw,rounded corners,inner sep=6pt},every join/.style={->}]
\node[on chain] {Lire};
\node[on chain,join] {Poser};
\node[on chain,join] {Résoudre};
\end{tikzpicture}
```

### Matrice annotée

```tikz
%! description {Matrice et sa diagonale}
\matrix[matrix of math nodes,left delimiter=(,right delimiter=),row sep=3pt,column sep=5pt] (m)
  {1&2&3\\4&5&6\\7&8&9\\};
\draw[blue,thick] (m-1-1.north west) -- (m-3-3.south east);
```

### Aussi disponibles

Carte mentale (`mindmap`, `concept`), bulles (`rectangle callout`, `ellipse callout`), cases
découpées (`rectangle split`), ombre (`drop shadow`), loupe (`spy using outlines` et
`\spy on (…) in node at (…);`), texte le long d'une courbe (`text along path`), fractales
(`lindenmayer system`).

## 12. Tableaux de variations

```tikz
%! description {Tableau de variations avec une valeur intermédiaire}
\begin{tikzpicture}
\tkzTabInit[espcl=3]{$x$/1,$f'(x)$/1,$f$/2}{$-\infty$,$1$,$+\infty$}
\tkzTabLine{,+,z,-,}
\tkzTabVar{-/$-\infty$,+/$3$,-/$-\infty$}
\tkzTabVal[draw]{1}{2}{0.5}{$0$}{$2$}
\end{tikzpicture}
```

`\tkzTabIma` place une image entre deux colonnes, `\tkzTabVal` une valeur à un endroit choisi,
`\tkzTabTan` une tangente horizontale, `\tkzTabSlope` les nombres dérivés à gauche et à droite.

## 13. Programmer une figure

```tikz
%! description {Nombres pairs pleins, nombres impairs vides}
\foreach \i in {1,...,8} {
  \ifthenelse{\isodd{\i}}{\draw (\i,0) circle (3pt);}{\fill[blue] (\i,0) circle (3pt);}
  \node[below=5pt] at (\i,0) {$\i$};
}
```

| Besoin | Commande |
|---|---|
| répéter | `\foreach \x/\y [count=\i] in {…}`, `\whiledo`, `\loop … \repeat` |
| calculer | `\pgfmathsetmacro{\r}{sqrt(2)}`, `\pgfmathparse{…}\pgfmathresult`, `\the\numexpr…\relax` |
| choisir | `\ifnum`, `\ifodd`, `\ifthenelse`, `cond ? a : b` |
| une liste | `\def\a{{2,3,5}}` puis `\a[1]` |
| un compteur | `\newcounter{k}`, `\stepcounter{k}`, `\thek` |
| une commande, un style | `\newcommand{\pt}[2][blue]{…}`, `\tikzset{regle/.style={…}}` |
| une fonction | `\begin{tikzpicture}[declare function={f(\x)=\x^2;}]` |

Écrivez `(\x)^2` plutôt que `\x^2` : avec `\x` négatif, LaTeX calculerait `-(x^2)`.

## 14. Le style Mathix

- **Une idée par figure.** Elle répond à une question que se pose l'élève et n'utilise aucune
  notion qu'il n'a pas encore vue.
- **Des couleurs qui gardent leur sens.** Pour un seul objet mobile, le bleu suffit. Pour une projection, le bleu désigne le vecteur de référence, l’orange celui qui tourne et le vert la projection. Les traits auxiliaires restent gris.
- **Des noms proches de leur objet.** Donnez un côté explicite avec `above`, `left` ou `below right`. Le moteur suit l’ancrage et cherche d’abord à glisser de ce côté. Si le passage est trop étroit, dégagez-le en changeant le cadrage ou l’angle de vue. Ne cachez pas une ligne sous un fond opaque.
- **Pas de consigne dans la figure** : elle explique, l'exercice demande.
- **Un mouvement lent et utile** : il montre ce qui change et ce qui ne change pas.
- **Une phrase de description** (`%! description {…}`) pour les lecteurs d'écran.
- **Le signe « : » d'une formule annoncée** s'ajoute seul dans les fiches : écrivez le nom sans
  deux-points, par exemple `f'' ≥ 0 sur I`. Un nom qui finit par « si », « est » ou « donc »
  n'en reçoit pas.

### La finition

Le moteur soigne lui-même le trait. Autant le savoir, pour ne pas le corriger à la main :

| Détail | Ce que fait le moteur | Ce qu'il vous reste |
|---|---|---|
| pointes de flèche | la pointe ouverte de TikZ, posée dans l'axe de la courbe ; plus petite si le trait est court | `->` suffit ; `-Stealth` pour une pointe pleine |
| bouts de trait | coupés au ras du point ou de la pointe | rien |
| accolades | pleins et déliés, pointe au milieu | `decorate` et `brace`, ou `accolade(A, B, "…")` en Rasm |
| bandes, barres | bords nets, une seule épaisseur | laisser les largeurs par défaut |
| points | petits, toujours au-dessus des traits | `circle (2pt)`, ou `place` |
| étiquettes | écartées des traits et du bord | donner le bon côté |

**Trois épaisseurs suffisent** : fine pour ce qui aide, moyenne pour la figure, épaisse pour le seul trait dont on
parle. Au-delà, l'œil ne sait plus où se poser.

### Coller un code LaTeX trouvé ailleurs

Collez le document entier, de `\documentclass` à `\end{document}`, ou ouvrez le fichier avec **Ouvrir…**. On peut aussi le déposer
sur l'éditeur. L'atelier ne garde que le dessin et ses définitions. Vérifiez la licence avant de publier une figure tirée d'un tel code.

| Dans l'atelier | Ce que cela fait |
|---|---|
| liste **À corriger** | chaque ligne illisible, avec son numéro ; un clic y mène. Le reste de la figure se dessine quand même |
| **Garder la figure ainsi** | accepte la figure sans ces lignes : écrit `%! tolerant` en tête du code |
| **Fixer le cadre** | mesure le dessin et écrit `%! vue` : la page réserve la place exacte |
| **Couleurs de LaTeX** | rend les couleurs d'origine du code, à la place de celles de Mathix |
| **Thème sombre** | montre la figure comme un élève qui lit en sombre |

Sont compris : macros (`\newcommand`, `\def`, `\pgfmathsetmacro`), conditions, `\foreach`, styles à paramètres, `pic`, `matrix`,
repères 3D (`3d`, `tdplot`), circuits (`circuitikz`), `siunitx`. La galerie en donne des exemples, sous « LaTeX des manuels » et « Circuits ».

### Poser une figure dans un exercice ou un quiz

Dans le Studio, ouvrez **Images et figures**, puis **Figure TikZ**. L'atelier s'ouvre ; **Ajouter aux médias** pose la figure à
côté des images, avec sa position, sa largeur et sa légende. **Modifier la figure** la rouvre. Un fichier `.tikz` ou `.tex`
choisi avec les images est posé de la même façon.

### Le budget de clarté

Une figure se comprend d'un coup d'œil ou pas du tout. L'atelier donne un conseil dès la première colonne ;
au-delà de la seconde, `npm test` refuse la figure.

| Ce que l'élève voit | Conseil | Limite |
|---|---|---|
| tracés visibles à la fois | 45 | 80 |
| étiquettes visibles à la fois | 16 | 64 |
| étapes, bilan compris | 5 | 5 |
| mouvements dans une étape | 4 | 6 |
| mots dans une phrase | 14 | 16 |
| signes de code | 2 600 | 4 600 |

La grande limite des étiquettes sert aux tableaux et aux grilles, où elles se lisent case par case. Une figure trop chargée se
corrige dans cet ordre :

1. enlever le décor : grille, graduations, objets que la phrase ne nomme pas ;
2. montrer **un** cas bien choisi plutôt que cent : cinq points tirés au sort, pas deux cents ;
3. remplacer le dessin réaliste par le schéma du cours : une bande, un arbre, une courbe ;
4. couper en deux figures, chacune à côté du passage qu'elle explique.

## 15. Vérifier, exporter, dépanner

**Avant d'enregistrer**, dix secondes :

- [ ] le type annoncé est le bon : `figure` ou `animation` dans une fiche ;
- [ ] une seule idée, et le bilan la dit ;
- [ ] quatre étapes et un bilan au plus, une dizaine de mots par phrase ;
- [ ] les couleurs gardent le même sens durant toute l’animation ;
- [ ] les étiquettes restent du bon côté pendant le zoom, la pause et la reprise ;
- [ ] les formules du raisonnement apparaissent sous le dessin à l’étape correspondante ;
- [ ] « Largeur téléphone » cochée : tout se lit ;
- [ ] « Tester tous les réglages » : aucun échec ;
- [ ] aucun conseil sous l'éditeur ;
- [ ] le texte alternatif dit ce que montre la figure ;
- [ ] les nombres sont vérifiés à la main, une fois.

Les messages de Rasm portent un code, expliqué dans [RASM.md, § 10](RASM.md#10-lire-une-erreur). Pour le reste :

| Message ou défaut | Que faire |
|---|---|
| une erreur avec un numéro de ligne | corriger cette ligne ; la dernière figure correcte reste affichée |
| « Le type écrit est… » | la figure fait autre chose que ce que dit sa ligne `type` : corriger l'une ou l'autre |
| « option ignorée » | l'option n'est pas connue : vérifier l'orthographe, ou s'en passer |
| une étiquette s'affiche en code | la commande n'est pas connue des formules : voir la partie 5 |
| la figure saute quand elle bouge | ajouter `%! vue …` |
| une étiquette n'est pas exactement où le code la pose | elle a évité un trait ou le bord ; la rapprocher d'un côté libre, ou `%! etiquettes fixes` |
| l'atelier conseille d'alléger | suivre le conseil : voir « Le budget de clarté », partie 14 |
| la figure est lente sur téléphone | baisser `samples`, ou le nombre d'objets des boucles |

L'atelier exporte le code LaTeX complet, avec les paquets et bibliothèques nécessaires. Les
raccourcis Mathix (`\solide`, `\arbre`…) y deviennent du TikZ ordinaire.

Ce qui n'est pas pris en charge : la bibliothèque `turtle`, les données lues dans un fichier, `pgfplots` au-delà des courbes
courantes, et une partie du code TeX de bas niveau. Chaque commande inconnue est nommée, avec la plus proche s'il y en a une.

En ligne de commande :

```bash
node scripts/rasm.mjs figure.rasm --verifie
```

```bash
npm test
```

La liste complète des commandes, des options et des lignes `%!` est dans [TIKZ.md](TIKZ.md). Le fonctionnement du moteur est
décrit dans [engines/tikz/README.md](../../engines/tikz/README.md).

## 16. Travailler avec un modèle d'IA

Un modèle d'IA écrit vite et se trompe avec assurance. Deux erreurs sont fréquentes, même quand le code se
compile : l'image ne dit pas la même chose que la phrase, et les objets se recouvrent. D'où cette méthode :

1. **Décidez vous-même** les réponses aux cinq questions de la partie 3. Le modèle écrit ; il ne choisit pas l'idée.
2. **Demandez du Rasm** pour une figure de géométrie : peu de lignes, aucune coordonnée à calculer. Joignez le vocabulaire
   (`node scripts/rasm.mjs --vocabulaire`). **Demandez du Manim** pour raconter une expérience : les modèles le connaissent bien.
   Joignez la [référence](MANIM.md#référence), et précisez « Manim Community, `config.frame_width = 8`, `self.next_section` ».
3. **Collez le programme dans l'atelier.** S'il y a un message, rendez-le au modèle tel quel : il contient la
   ligne, la faute et la correction. Deux tours suffisent d'habitude ; au troisième, simplifiez la demande.
4. **Rejouez la figure étape par étape**, phrase contre image.
5. **Vérifiez les mathématiques.** Le compilateur garantit que la figure se dessine, jamais qu'elle est vraie.

Demande type :

```text
Écris une figure en Rasm, le langage décrit ci-joint.
Élèves : 1re année du bac, sciences expérimentales.
Phrase que l'élève doit pouvoir dire à la fin : « … ».
Ce qui le bloque : « … ».
Ce qui bouge : … ; ce qui reste fixe : …
Au plus 4 étapes et un bilan ; phrases de 10 mots ; couleurs stables et explications sous la figure.
Réponds seulement par le programme.
```

La suite prévue pour ce travail à deux (grammaire, corrections automatiques, banc d'essai) est dans la
[feuille de route du moteur](../FEUILLE_DE_ROUTE_MOTEUR.md).
