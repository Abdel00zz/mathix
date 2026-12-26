# Rasm : écrire des figures qui bougent

**Rasm** (رسم, « dessin ») est le langage de figures de Mathix. On écrit ce que l'on dirait au
tableau ; le compilateur calcule, place, anime et vérifie.

```rasm
titre "Le milieu d'un segment reste au milieu"
vue -1..7, -1..4
mobile A = (0, 0)
mobile B = (6, 2)
M = milieu(A, B)
trace [AB]
place M en bleu
```

Ces sept lignes donnent un segment, deux extrémités que l'élève déplace au doigt, et un milieu qui
suit. Aucune coordonnée n'est calculée à la main, aucune étiquette n'est placée à la main.

- [1. Première figure en cinq minutes](#1-première-figure-en-cinq-minutes)
- [2. Points, traits, formes](#2-points-traits-formes)
- [3. Raconter en étapes](#3-raconter-en-étapes)
- [4. Régler une figure dans l'atelier](#4-régler-une-figure-dans-latelier)
- [5. Fonctions et courbes](#5-fonctions-et-courbes)
- [6. Textes et valeurs](#6-textes-et-valeurs)
- [7. Répéter, choisir, fabriquer ses outils](#7-répéter-choisir-fabriquer-ses-outils)
- [8. Schémas tout prêts](#8-schémas-tout-prêts)
- [9. Recettes](#9-recettes)
- [10. Lire une erreur](#10-lire-une-erreur)
- [11. Rasm et les modèles d'IA](#11-rasm-et-les-modèles-dia)
- [12. D'où viennent ses idées](#12-doù-viennent-ses-idées)
- [Référence](#référence)

Tous les exemples de ce guide sont compilés et dessinés par `tests/rasm.test.mjs`.

## 1. Première figure en cinq minutes

Dans le Studio, ouvrez l'atelier et choisissez **Rasm**.

**Une ligne, une idée.** On nomme les objets, puis on les montre.

```rasm
titre "Un triangle et son centre de gravité"
vue -1..7, -1..5
A = (0, 0)
B = (6, 0)
C = (2, 4)
G = gravité(A, B, C)
trace ABC
trace médiane(A, B, C), médiane(B, C, A), médiane(C, A, B) en gris
place A, B, C
place G en bleu
```

| Ligne | Sens |
|---|---|
| `titre "…"` | la phrase lue par un lecteur d'écran |
| `vue -1..7, -1..5` | le cadre : x de −1 à 7, y de −1 à 5 |
| `A = (0, 0)` | un nom, un signe égal, une valeur |
| `trace ABC` | dessine un trait, une forme, une courbe |
| `place A, B, C` | dessine des points, avec leur nom |

Trois habitudes suffisent pour commencer :

1. **définir** ne montre rien ; il faut `trace`, `place` ou `écris` ;
2. les **couleurs et styles** se mettent en fin de ligne : `en bleu épais tirets` ;
3. les accents et majuscules des mots du langage sont libres : `étape` et `Etape` se valent. Les noms
   d'objets, eux, distinguent `A` et `a`.

Un `#` commence un commentaire.

## 2. Points, traits, formes

**La notation est celle du cours.** Deux noms de points collés suffisent.

| On écrit | On obtient |
|---|---|
| `[AB]` | le segment |
| `(AB)` | la droite, d'un bord à l'autre du cadre |
| `[AB)` | la demi-droite |
| `ABC`, `ABCD` | le triangle, le quadrilatère |
| `AB` dans un calcul | la longueur |
| `A.x`, `A.y` | les coordonnées |
| `[A1 B1]` | le segment, si les noms ont des chiffres |

```rasm
titre "Le cercle circonscrit passe par les trois sommets"
vue -1.5..7, -2..5.2
mobile A = (0.4, 0)
mobile B = (5.6, 0.2)
mobile C = (2, 4.2)
c = circonscrit(A, B, C)
O = centre(c)
trace ABC
trace c en bleu
trace médiatrice(A, B), médiatrice(B, C), médiatrice(C, A) en gris tirets
place O en bleu
affiche "$OA={=OA}\quad OB={=OB}\quad OC={=OC}$"
```

**Un point peut se calculer** avec des vecteurs, comme au tableau : `D = A + vecteur(B, C)`,
`M = A + 0.3*vecteur(A, B)`.

**Une transformation s'applique à tout** : un point, un segment, un polygone, un cercle.

```rasm
titre "Quatre images d'un même triangle"
vue -4..4, -3.4..3.4
O = (0, 0)
T = polygone((0.6, 0.5), (2.6, 0.8), (1.2, 2.2))
trace T rempli en bleu
trace rotation(T, O, 90°) rempli en vert
trace symétrique(T, O) rempli en orange
trace symétrique(T, droite(O, (1, 0))) rempli en gris
place O
```

**Styles**, en fin de ligne et dans l'ordre qu'on veut :

| Style | Mots |
|---|---|
| couleur | `en bleu`, `en rouge clair`, `en gris foncé` |
| épaisseur | `fin`, `épais`, `très épais` |
| trait | `pointillés`, `tirets`, `fléché`, `double` |
| intérieur | `rempli`, `rempli en orange` |
| nom | `nommé "$M'$"`, `sans nom` |
| place du nom | `au-dessus`, `en dessous`, `à gauche`, `à droite`, `en haut à droite`… |

Sans indication, le nom d'un point va du côté où aucun trait ne part. Il faut rarement le corriger.

> `trace [(0, 0), (4, 1)]` trace aussi un segment. Ailleurs, des crochets avec des virgules donnent une
> **liste** : `place [A, B, C]`, `ligne([A, B, C])`.

## 3. Raconter en étapes

Une `étape` est une phrase courte et ce qui se passe pendant qu'on la lit. Le `bilan` ferme l'histoire.
L'élève avance et recule quand il veut.

```rasm
titre "Construire la médiatrice au compas"
vue -1..7, -3..3.4
A = (0, 0)
B = (6, 0)
c1 = cercle(A, 3.8)
c2 = cercle(B, 3.8)
I, J = intersection(c1, c2)

étape "Un segment." :
    place A, B
    trace [AB]
étape "Même ouverture de compas, depuis $A$ puis depuis $B$." :
    trace arc(A, 3.8, -50°, 50°) en gris
    trace arc(B, 3.8, 130°, 230°) en gris
étape "Les arcs se croisent en deux points." :
    place I, J en bleu en cascade
bilan "La droite $(IJ)$ est la médiatrice." :
    trace (IJ) en bleu
    trace angle_droit(B, milieu(A, B), I)
```

Le décalage (quatre espaces) dit ce qui appartient à l'étape. Chaque **ligne** est un temps : elle
commence quand la précédente finit. Deux gestes séparés par `;` partent ensemble.

| Geste | Effet |
|---|---|
| `trace`, `place`, `écris` | dessine le trait, fait naître le point, écrit le texte |
| `montre` | fait apparaître en fondu |
| `cache` | fait disparaître |
| `bouge A vers (3, 2)` | déplace un point ; tout ce qui en dépend suit |
| `k vers 5` | fait varier un nombre |
| `transforme F en G` | une forme ou une formule en devient une autre |
| `colore F en rouge` | change la couleur |
| `signale`, `entoure`, `souligne` | attire l'œil un instant, sans rien ajouter |
| `zoome sur A fois 3`, `dézoome` | approche, puis revient |
| `attends 1 s` | laisse le temps de lire |

**Le rythme** se met en fin de ligne : `pendant 2 s`, `en cascade` (l'un après l'autre), `en rebond`,
`à vitesse constante`. Sans indication, la durée convient au geste.

```rasm
titre "L'aire d'un triangle ne dépend que de sa base et de sa hauteur"
vue -1..8, -1..4.6
A = (1, 3.4)
B = (1, 0)
C = (5, 0)
étape "Un triangle de base $[BC]$." :
    trace ABC rempli en bleu
    place A, B, C
étape "Son sommet glisse parallèlement à la base." :
    trace droite((0, 3.4), (1, 3.4)) en gris tirets
    bouge A vers (7, 3.4) pendant 3 s
bilan "Même base, même hauteur : même aire." :
    trace hauteur(A, B, C) en orange
```

Une formule se transforme signe à signe, comme dans Manim :

```rasm
titre "Développer un carré"
vue -4..4, -1..1
F = texte("$(a+b)^2$", (0, 0))
G = texte("$a^2+2ab+b^2$", (0, 0))
étape "Un carré de somme." :
    écris F
bilan "Il a trois termes, pas deux." :
    transforme F en G
```

**Une étape, une idée, une dizaine de mots.** Quatre étapes et un bilan suffisent presque toujours ;
le compilateur le rappelle si on déborde.

## 4. Régler une figure dans l'atelier

Ces commandes servent à chercher une idée, ou à montrer un cas au tableau. **Une fiche, un exercice ou un quiz n'en
contient jamais** : on y raconte ([partie 3](#3-raconter-en-étapes)).

| On écrit | L'élève voit |
|---|---|
| `curseur k = 2 de 0 à 5 pas 0.5 "$k$"` | un curseur |
| `choix m = 1 "sinus", "cosinus"` | des boutons ; `m` vaut 1 ou 2 |
| `bascule h = 0 "Voir la hauteur"` | une case ; `h` vaut 0 ou 1 |
| `mobile A = (1, 2)` | un point à déplacer |
| `mobile M = (2, 0) sur cercle(O, 2)` | un point qui reste sur un cercle, une droite ou une courbe |
| `mobile P = (1, 1) dans 0..4, 0..3` | un point qui reste dans un rectangle |

```rasm
titre "Deux cercles : combien de points communs ?"
vue -2.6..6.4, -2.6..2.8
curseur d = 2.5 de 0.8 à 4.2 pas 0.1 "$OO'$"
O = (0, 0)
O' = (d, 0)
trace cercle(O, 2)
trace cercle(O', 1.5)
place O, O'
place intersection(cercle(O, 2), cercle(O', 1.5)) en bleu
affiche "deux points communs" si d > 0.5 et d < 3.5
affiche "aucun point commun" si d > 3.5
mission "Rendez les cercles tangents." : abs(d - 3.5) < 0.06
guide O, O' : "Changez la distance entre les centres."
```

Quand les cercles ne se coupent plus, leurs points communs disparaissent d'eux-mêmes : **un objet
impossible n'est jamais dessiné n'importe où**.

`affiche` donne une valeur sous la figure (elle paraît dès le premier geste de l'élève), `mission` pose un défi qui se valide seul, `guide` montre
d'où partir.

## 5. Fonctions et courbes

```rasm
titre "Une fonction, sa tangente, sa dérivée"
repère -3..3, -3..4
f(x) = x^2/2 - 1
curseur a = 1 de -2.5 à 2.5 pas 0.1 "$a$"
trace courbe(f) en bleu nommé "$C_f$"
trace tangente(f, a) en orange
place sur(f, a) nommé "$A$"
affiche "$f'({=a})={=f'(a)}$"
```

| On écrit | On obtient |
|---|---|
| `f(x) = x^2 - 1` | une fonction ; `2x`, `3(x+1)` se multiplient tout seuls |
| `f'(2)`, `f'` | la dérivée, **exacte**, calculée par le compilateur |
| `courbe(f, -2..3)`, `courbe(k*x^2)` | sa courbe ; sans intervalle, toute la largeur du repère |
| `tangente(f, a)`, `sur(f, a)` | la tangente, le point d'abscisse `a` |
| `aire(f, 0..3)`, `aire(f, g, 0..3)` | la surface sous la courbe, ou entre deux courbes |
| `intégrale(f, 0..3)`, `racine(f, 0..3)` | une valeur : l'intégrale, un zéro |
| `intersection(courbe(f), courbe(g))` | les points communs |
| `paramétrée(x, y, 0..2pi)` | une courbe donnée par x(t) et y(t) |
| `repère -3..3, -2..4 sans grille` | le repère ; aussi `sans valeurs`, `pas 2` |

**Une courbe s'arrête au cadre.** Les deux branches de `1/x` ne sont jamais reliées par un trait
vertical :

```rasm
titre "La fonction inverse et ses deux branches"
repère -4..4, -4..4
trace courbe(1/x) en bleu nommé "$y=\dfrac1x$"
trace droite((0, 0), (1, 1)) en gris tirets
```

**Les angles** : `60°` en degrés, sinon en radians comme en analyse. `sin(30°)` et `sin(pi/6)` valent
0,5. Un nombre comme 60 donné sans `°` là où un angle est attendu déclenche un conseil.

## 6. Textes et valeurs

Un texte est entre guillemets, ses formules entre `$…$`. `{=calcul}` y écrit une valeur, avec la
virgule française ; `{=calcul:3}` demande trois décimales.

```rasm
titre "Une longueur mesurée en direct"
vue -1..6, -1..4
mobile A = (0, 0)
mobile B = (4, 3)
trace [AB] nommé "$AB={=AB:1}$"
place A, B
écris "Déplacez $A$ ou $B$." en (2.5, 3.6) en gris
```

Dans une étiquette, la valeur suit les gestes. Dans la phrase d'une étape, elle est écrite une fois
pour toutes : si elle dépend d'un réglage, le compilateur le signale.

Pour placer un texte près d'un point : `écris "sommet" au-dessus de A`.

## 7. Répéter, choisir, fabriquer ses outils

```rasm
titre "Un polygone régulier s'approche du cercle"
vue -2.6..2.6, -2.6..2.6
curseur n = 6 de 3 à 20 pas 1 "côtés"
O = (0, 0)
trace cercle(O, 2) en gris
pour k de 0 à n - 1 :
    trace [polaire(2, k*360°/n), polaire(2, (k + 1)*360°/n)] en bleu
affiche "périmètre $\approx{=4n*sin(pi/n):3}$"
```

Une borne peut dépendre d'un curseur : le compilateur prépare tous les tours, chacun paraît quand il
le faut.

**Des noms numérotés** survivent à la boucle : `P[k] = …` puis `P[3]`. Une liste s'écrit aussi d'un
trait : `[P[k] pour k de 0 à 5]`.

```rasm
titre "Une ligne brisée au hasard, toujours la même"
vue -0.6..10.6, -0.4..3.4
pour k de 0 à 10 :
    P[k] = (k, 3*aléa(k))
trace ligne([P[k] pour k de 0 à 10]) en bleu
place [P[k] pour k de 0 à 10] sans nom
```

`aléa(k)` ne tremble pas : même `k`, même nombre.

**Un outil** est une construction à soi. Ses noms ne touchent pas à ceux de la figure.

```rasm
titre "Un outil : le carré construit sur un côté"
vue -4..8, -4..7
outil carré_sur(P, Q) :
    u = vecteur(P, Q)
    R = Q + (u.y, -u.x)
    S = P + (u.y, -u.x)
    donne polygone(P, Q, R, S)
A = (0, 0)
B = (4, 0)
C = (1.4, 2.8)
trace ABC épais
trace carré_sur(A, B) rempli en bleu
trace carré_sur(B, C) rempli en vert
trace carré_sur(C, A) rempli en orange
```

**Du TikZ au milieu**, pour ce que Rasm ne sait pas dire :

```rasm
titre "Une ligne de TikZ dans une figure Rasm"
vue -1..5, -1..3
A = (0, 0)
B = (4, 2)
trace [AB]
tikz :
    \draw[blue,thick] (A) to[bend left=30] (B);
```

## 8. Schémas tout prêts

Les schémas pédagogiques du moteur s'appellent comme des fonctions. `place=(x, y)` les déplace, et le
geste `avance` les construit peu à peu.

```rasm
titre "Une fraction d'une quantité"
b = bande("5", pris=3, total="$60$ DH", valeur="$36$ DH")
étape "On partage 60 DH en cinq." :
    montre b
bilan "Trois parts : $3\times12=36$ DH." :
    signale b
```

```rasm
titre "Des divisions successives donnent le PGCD"
p = euclide(21, 6)
étape "Combien de carrés de côté 6 dans 21 ?" :
    avance p à 1
bilan "Les derniers carrés donnent le PGCD : 3." :
    avance p à 2
```

La liste complète est dans la [référence](#schémas).

## 9. Recettes

**Montrer un invariant.** Rendre un point mobile, afficher la grandeur qui ne change pas.

```rasm
titre "L'angle inscrit ne dépend pas de la place du sommet"
vue -3..3.2, -2.8..2.9
O = (0, 0)
A = polaire(2.2, 210°)
B = polaire(2.2, 330°)
mobile M = (0, 2.2) sur cercle(O, 2.2)
trace cercle(O, 2.2)
trace [MA], [MB] en bleu
trace angle(A, M, B) rempli en bleu
place A, B
affiche "$\widehat{AMB}={=degrés(mesure(A, M, B)):0}°$"
```

**Passer à la limite.** Faire varier un nombre, puis dessiner la limite d'une autre couleur.

**Faire apparaître une grandeur cachée.** Tracer la figure, puis la hauteur, l'angle ou le projeté qui
explique tout, en `orange`.

**Comparer deux cas.** Un `choix`, et une condition :

```rasm
titre "Deux fonctions, un même repère"
repère -4..4, -2..2
choix m = 1 "sinus", "cosinus"
si m == 1 :
    trace courbe(sin(x)) en bleu
si m == 2 :
    trace courbe(cos(x)) en orange
```

**Simuler une situation de physique.** Écrire les équations horaires comme des fonctions :

```rasm
titre "Une balle lancée : le poids courbe la trajectoire"
vue -0.5..9, -0.6..4.2
v = 8
a = 55°
x1(t) = v*cos(a)*t
y1(t) = v*sin(a)*t - 4.9t^2
t = 0
M = (x1(t), y1(t))
étape "La balle part." :
    trace segment((-0.3, 0), (8.8, 0)) en gris
    place M en bleu nommé "$M$"
étape "Elle avance régulièrement, monte puis retombe." :
    t vers 1.33 pendant 3 s à vitesse constante
bilan "La trajectoire est une parabole." :
    trace paramétrée(x1, y1, 0..1.33) en bleu
```

## 10. Lire une erreur

Chaque message dit **où**, **quoi** et **comment corriger**. Dans l'atelier, le passage fautif est
souligné et la correction se pose d'un clic.

```text
ligne 3, colonne 7 — R01 : La fonction « cerlce » n'existe pas. Vouliez-vous écrire « cercle » ?
```

| Code | Sens | À vérifier |
|---|---|---|
| R01 | nom inconnu | l'orthographe ; l'objet doit être défini plus haut |
| R02 | écriture | un `:` oublié, une parenthèse, le décalage d'une étape |
| R03 | nature | un nombre là où il faut un point, un cercle là où il faut une droite |
| R04 | valeurs données | le nombre de valeurs entre parenthèses, le nom d'un réglage |
| R05 | impossible | droites parallèles, rayon négatif, racine d'un nombre négatif |
| R06 | trop grand | boucle sans fin, définition qui s'appelle elle-même |
| R10 | conseil | un objet défini mais jamais montré |
| R11 | conseil | un angle sans `°` |
| R12 | conseil | étape trop longue, phrase figée, titre absent |
| R13 | conseil | un objet sort du cadre, au départ, à une étape ou au bout d'un curseur |
| R14 | conseil | deux textes se recouvrent au même moment |

En ligne de commande :

```bash
node scripts/rasm.mjs figure.rasm --verifie   # compile et dessine tous les états
node scripts/rasm.mjs figure.rasm --fiche     # le code à coller dans une fiche
node scripts/rasm.mjs figure.rasm --json      # pour un outil
```

**Dans la fiche**, la figure est enregistrée compilée, suivie de son programme en commentaires `%~`.
L'élève ne charge pas le compilateur, et l'atelier rouvre votre programme tel quel.

## 11. Rasm et les modèles d'IA

Rasm est fait pour qu'un modèle d'IA écrive juste, et que l'on puisse le vérifier sans regarder l'image.

1. **Lui donner le langage** : `node scripts/rasm.mjs --vocabulaire` (chaque fonction, son effet et un
   exemple) et ce guide.
2. **Contraindre l'écriture** : `node scripts/rasm.mjs --grammaire` donne une grammaire GBNF ; un modèle
   qui la suit ne peut pas écrire une ligne mal formée.
3. **Compiler et corriger** : `--json` rend chaque erreur avec sa place, son code et sa correction. On les
   renvoie au modèle, qui recommence.
4. **Exiger zéro conseil** : R10 à R14 repèrent ce qu'une image ratée montre d'habitude — hors cadre,
   textes superposés, étape trop chargée.
5. **Relire** : un professeur valide le sens mathématique. Aucun outil ne le remplace.

Demande type :

```text
Écris une figure Rasm pour des élèves de tronc commun.
Idée à faire comprendre : … (une seule).
Au plus quatre étapes et un bilan, une dizaine de mots par phrase, une seule couleur d'accent.
Réponds seulement par le programme. Il doit se compiler sans erreur ni conseil.
```

## 12. D'où viennent ses idées

| Outil | Ce que Rasm en retient | Ce qu'il évite |
|---|---|---|
| LaTeX, TikZ | les formules, la qualité du trait, l'export | les coordonnées à la main |
| Manim | les étapes, transformer une formule en une autre | une vidéo figée, l'installation de Python |
| JSXGraph, GeoGebra | déplacer un point, tout le reste suit | programmer chaque réaction |
| Asymptote | calculer les intersections, le programme avant le dessin | un résultat fixe |
| Penrose | dire ce qu'on veut, laisser la machine placer | un résultat imprévisible |
| Typst, CeTZ | un compilateur rapide, des erreurs claires | — |
| Elm, Rust | des messages d'erreur qui enseignent | — |

## Référence

Cette partie est produite par le compilateur (`node scripts/rasm.mjs --reference --ecrire`) ; ne la
modifiez pas à la main.

<!-- reference:debut -->

### Points

| On écrit | On obtient |
|---|---|
| `milieu(A, B)` | le milieu de [AB] |
| `barycentre(A, 2, B, 1)` | le barycentre de points pondérés |
| `projeté(C, (AB))` | le projeté orthogonal d’un point sur une droite |
| `symétrique(A, O) ou symétrique(A, d)` | le symétrique par rapport à un point ou à une droite |
| `translaté(A, vecteur(B, C))` | l’image par une translation |
| `rotation(A, O, 60°)` | l’image par une rotation de centre O |
| `homothétie(A, O, k)` | l’image par une homothétie de centre O |
| `polaire(r, 30°) ou polaire(r, 30°, O)` | un point donné par sa distance et son angle |
| `I = intersection(d, e) ; P, Q = intersection(d, c)` | les points communs à deux droites, à une droite et un cercle, ou à deux cercles |
| `centre(c)` | le centre d’un cercle ou d’un polygone |
| `gravité(A, B, C)` | le centre de gravité |
| `orthocentre(A, B, C)` | le point commun des hauteurs |
| `sur(C, x) ou sur([AB], 0.3)` | le point d’une courbe d’abscisse x, ou à la fraction donnée d’un segment |

### Traits

| On écrit | On obtient |
|---|---|
| `segment(A, B) ou [AB]` | un segment |
| `droite(A, B) ou (AB)` | une droite ; elle traverse toute la figure |
| `demi_droite(A, B) ou [AB)` | une demi-droite d’origine A |
| `vecteur(A, B) ou vecteur(x, y)` | un vecteur ; il s’ajoute à un point et se multiplie par un nombre |
| `parallèle(d, M)` | la parallèle à d passant par M |
| `perpendiculaire(d, M)` | la perpendiculaire à d passant par M |
| `médiatrice(A, B)` | la médiatrice de [AB] |
| `bissectrice(A, O, B)` | la bissectrice de l’angle AOB, depuis O |
| `hauteur(C, A, B)` | le segment qui descend de C, perpendiculaire à (AB) |
| `médiane(C, A, B)` | le segment de C au milieu de [AB] |
| `tangente(f, a) ou tangente(c, M)` | la tangente à une courbe en l’abscisse a, ou à un cercle en M |
| `ligne(A, B, C)` | une ligne brisée ouverte |

### Formes

| On écrit | On obtient |
|---|---|
| `cercle(O, 2) ou cercle(O, A)` | un cercle : centre et rayon, ou centre et point |
| `arc(O, r, 0°, 90°)` | un arc de cercle |
| `ellipse(O, a, b)` | une ellipse de demi-axes a et b |
| `circonscrit(A, B, C)` | le cercle qui passe par trois points |
| `inscrit(A, B, C)` | le cercle tangent aux trois côtés |
| `polygone(A, B, C, …) ou ABC` | un polygone |
| `rectangle(A, C)` | le rectangle de sommets opposés A et C |
| `carré(A, B)` | le carré de côté [AB], à gauche de A vers B |
| `régulier(O, r, n)` | un polygone régulier à n côtés |

### Codages

| On écrit | On obtient |
|---|---|
| `angle(A, O, B)` | l’angle AOB marqué d’un arc ; « nommé » lui donne une étiquette |
| `angle_droit(A, O, B)` | le petit carré d’un angle droit |
| `égaux([AB], [CD]) ou égaux([AB], [CD], traits=2)` | les traits qui codent des longueurs égales |
| `accolade(A, B, "$n$ termes")` | une accolade avec son texte, du côté gauche de A vers B |
| `cote(A, B, "4 cm")` | une cote : une flèche double et sa mesure |

### Textes

| On écrit | On obtient |
|---|---|
| `texte("$x^2$", (1, 2))` | un texte placé ; « écris » le fait apparaître |

### Courbes

| On écrit | On obtient |
|---|---|
| `courbe(f) ou courbe(f, -2..3)` | la courbe d’une fonction |
| `paramétrée(x, y, a..b) avec x(t) et y(t)` | une courbe paramétrée |
| `aire(f, a..b), aire(f, g, a..b) ou aire(A, B, C)` | la surface sous une courbe ou entre deux courbes ; avec des points, la mesure de l’aire |

### Calculs

| On écrit | On obtient |
|---|---|
| `dérivée(f) ou dérivée(f, a)` | la fonction dérivée, calculée exactement |
| `intégrale(f, a..b)` | la valeur de l’intégrale |
| `racine(x) ou racine(f, a..b)` | la racine carrée ; avec une fonction, la solution de f(x) = 0 entre a et b |
| `distance(A, B) ou AB` | une longueur |
| `mesure(A, O, B)` | la mesure de l’angle AOB ; degrés(…) l’écrit en degrés |
| `degrés(a)` | un angle écrit en degrés |
| `aléa(k)` | un nombre entre 0 et 1, toujours le même pour le même k |
| `si(condition, a, b)` | a quand la condition est vraie, b sinon |
| `sin(x), cos(x), tan(x)` | x en radians, ou en degrés avec le signe : sin(30°) |
| `cos(x)` | le cosinus |
| `tan(x)` | la tangente |
| `arcsin(x), arccos(x), arctan(x)` | les fonctions réciproques, en radians |
| `arccos(x)` | la réciproque du cosinus |
| `arctan(x)` | la réciproque de la tangente |
| `exp(x)` | l’exponentielle |
| `ln(x)` | le logarithme népérien |
| `log(x)` | le logarithme décimal |
| `ch(x), sh(x), th(x)` | les fonctions hyperboliques |
| `sh(x)` | le sinus hyperbolique |
| `th(x)` | la tangente hyperbolique |
| `abs(x)` | la valeur absolue |
| `cubique(x)` | la racine cubique |
| `ent(x)` | la partie entière |
| `arrondi(x)` | l’entier le plus proche |
| `signe(x)` | −1, 0 ou 1 |
| `min(a, b, …), max(a, b, …)` | le plus petit, le plus grand |
| `max(a, b, …)` | le plus grand |
| `reste(a, n)` | le reste de la division de a par n |
| `pgcd(a, b)` | le plus grand diviseur commun |
| `fact(n)` | la factorielle |

### Schémas

| Exemple | On obtient | Réglages |
|---|---|---|
| `balance("$2x+3$", "$11$", penche=0.4)` | une équation sur une balance | `penche`, `largeur` |
| `bande("5", pris=2, total="$60$ DH")` | une fraction, un partage ; se construit avec `avance` | `largeur`, `hauteur`, `pris`, `total`, `valeur` |
| `sauts(0, "3", "4")` | des additions sur la droite graduée ; se construit avec `avance` | `hauteur`, `nom`, `texte` |
| `pente((0,1), 2)` | le coefficient directeur ; se construit avec `avance` | `dx`, `noms` |
| `triangle_rectangle(4, 3, noms="A,B,C", marque="cos")` | cosinus, sinus, tangente ; se construit avec `avance` | `noms`, `angle`, `marque`, `cotes`, `mots` |
| `projection((0,0), (4,0), (1,3))` | le projeté orthogonal, geste par geste ; se construit avec `avance` | `nom`, `mesure`, `sans_nom` |
| `chasles("(0,0),(2,1),(3,0)", noms="A,B,C")` | une somme de vecteurs ; se construit avec `avance` | `noms`, `sans_somme` |
| `lecture(f, 2)` | l’image d’un nombre ; se construit avec `avance` | `noms` |
| `antécédents(f, -2..2, 1)` | f(x) = k et f(x) ≤ k ; se construit avec `avance` | `nom`, `noms`, `solution` |
| `tableau_signes("$-2$,$1$", "$x+2$/-0+\|+, $x-1$/-\|-0+", produit="$P(x)$")` | la règle des signes ; se construit avec `avance` | `produit`, `variable`, `largeur`, `colonne`, `hauteur`, `bornes` |
| `dichotomie(f, 1..2)` | l’encadrement d’une solution ; se construit avec `avance` | `etapes`, `bas`, `ecart` |
| `arbre("$A$:$0{,}3$,$B$:$0{,}7$")` | un arbre de probabilités ; se construit avec `avance` | `largeur`, `hauteur`, `nom`, `racine` |
| `chaîne("$x$/$\times 3$/$\div 3$,$3x$")` | un programme de calcul ; se construit avec `avance` | `vertical`, `ecart`, `boite` |
| `venn("$A$", "$B$", region="inter")` | un diagramme d’ensembles | `region`, `univers`, `rayon`, `ecart` |
| `cercle_trigo(60)` | le cercle trigonométrique ; l’angle en degrés | `rayon`, `valeurs`, `nom` |
| `droite_graduée(-4..4)` | une droite graduée | `nom`, `sans_valeurs`, `marge` |
| `intervalle("[-2;3[")` | un intervalle sur la droite graduée | `limites`, `hauteur` |
| `barres("A/3, B/5, C/2", marque=2)` | un diagramme en barres ; se construit avec `avance` | `marque`, `hauteur`, `largeur`, `ecart`, `max`, `sans_valeurs`, `decimales` |
| `camembert("45/Maths, 55/Autres")` | un diagramme circulaire ; se construit avec `avance` | `radius`, `text`, `color`, `rotate`, `explode` |
| `moustache("2,4,5,7,10")` | une boîte à moustaches | `hauteur`, `sans_valeurs` |
| `produit_aire("$a$,$b$", "$c$,$d$")` | un produit lu comme une aire |  |
| `escalier(f, 0..3, 0.4, termes=5)` | une suite u(n+1) = f(u(n)) ; se construit avec `avance` | `termes`, `nom`, `sans_noms` |
| `rectangles(f, 0..4, n=8)` | l’aire approchée par des rectangles ; se construit avec `avance` | `n`, `cote`, `sans_courbe` |
| `racines_unité(5)` | les solutions de zⁿ = a ; se construit avec `avance` | `module`, `argument`, `nom`, `sans_noms` |
| `implicite(F, -3..3, -3..3)` | la courbe F(x, y) = 0 ; se construit avec `avance` | `finesse` |
| `région(F, -3..3, -3..3)` | là où F(x, y) > 0 ; « rempli en bleu » choisit la couleur | `finesse` |
| `champ("-\y,\x", -2..2, -2..2)` | un champ de vecteurs | `pente`, `taille` |
| `table_loi("0,1,2,3,4", "\x*\y", modulo=5)` | la table d’une loi ; se construit avec `avance` | `nom`, `modulo`, `classes`, `marque`, `diagonale`, `ligne`, `colonne`, `cote` |
| `horloge(7, pas=3)` | le calcul modulo n ; se construit avec `avance` | `pas`, `fois`, `depart`, `rayon`, `classes`, `centre` |
| `crible(30)` | le crible d’Ératosthène ; se construit avec `avance` | `colonnes`, `cote` |
| `treillis(60)` | les diviseurs d’un nombre ; se construit avec `avance` | `etiquette`, `marque`, `largeur`, `hauteur` |
| `euclide(21, 6)` | l’algorithme d’Euclide en carrés ; se construit avec `avance` | `largeur`, `sans_valeurs` |
| `produit_matrices("1,2;3,4", "5,6;7,8")` | un produit de matrices ; se construit avec `avance` | `case`, `cote`, `jusque` |
| `application("1,2,3", "a,b", "1/1,2/1,3/2")` | une application entre deux ensembles ; se construit avec `avance` | `depart`, `arrivee`, `nom`, `marque`, `ecart` |
| `ressort((0,0), (3,0))` | un ressort entre deux points | `spires`, `largeur`, `bouts` |
| `support((0,0), (4,0))` | un sol ou un mur | `pas`, `epaisseur` |
| `forces((0,0), "(0,-1.5)/$\vec P$, (0,1.5)/$\vec R$")` | les forces sur un objet ; se construit avec `avance` | `echelle` |
| `réfraction(40, n1=1, n2=1.33)` | un rayon qui change de milieu ; se construit avec `avance` | `n1`, `n2`, `largeur`, `hauteur`, `sans_angles`, `milieux` |
| `lentille(1.5, -3, 1)` | l’image donnée par une lentille ; se construit avec `avance` | `largeur`, `hauteur`, `noms` |
| `solide("cube", arete=2, tour=30, élévation=20)` | un solide de l’espace ; « tour » et « élévation » règlent la vue | `arete`, `dims`, `rayon`, `rayon_haut`, `petit_rayon`, `hauteur`, `cotes`, `sommets`, `etiquettes`, `coupe`, `garde`, `patron`, `cachees`, `fill`, `tour`, `elevation` |

### Couleurs

`noir`, `bleu`, `gris`, `rouge`, `vert`, `orange`, `violet`, `blanc`, `marron`, `rose`, `turquoise`

<!-- reference:fin -->
