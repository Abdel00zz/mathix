# Écrire une scène Manim dans Mathix

On écrit une scène en Python, comme pour [Manim Community](https://docs.manim.community/). Le moteur de Mathix la lit et la joue
aussitôt, dans le navigateur : ni Python, ni LaTeX, ni attente. Le moteur est écrit en Rust
([engines/rust/manim_engine](../../engines/rust/manim_engine/src/lib.rs)).

**Où en est-on.** Les scènes s'écrivent, se jouent et s'exportent depuis l'Atelier. Une fiche express peut en montrer une, en ligne,
hors ligne et sur le papier : voir [Dans une fiche](#dans-une-fiche). Deux chapitres de 2e bac sciences expérimentales en sont faits :
[Calcul intégral](../../public/data/2eme-bac-sc-ex/calcul-integral/figures/) et
[Probabilités](../../public/data/2eme-bac-sc-ex/probabilites/figures/). Leurs fichiers `.py` sont de bons modèles.

- [Première scène](#première-scène)
- [Les formes de largeur constante](#les-formes-de-largeur-constante)
- [Déclarer le type](#déclarer-le-type)
- [Raconter par étapes](#raconter-par-étapes)
- [Les commandes essentielles](#les-commandes-essentielles) : [des surfaces lisses](#des-surfaces-lisses)
- [Un rendu soigné](#un-rendu-soigné) : [la finition des traits](#la-finition-des-traits), [un repère quadrillé](#un-repère-quadrillé), [l'ordre des couches](#lordre-des-couches)
- [Dans une fiche](#dans-une-fiche)
- [Ce qui change par rapport à Manim](#ce-qui-change-par-rapport-à-manim)
- [Les scènes à décor](#les-scènes-à-décor)
- [Simuler un phénomène](#simuler-un-phénomène)
- [Maillages, nuages de points et images](#maillages-nuages-de-points-et-images)
- [Un calcul long](#un-calcul-long)
- [Ce que le moteur lit de Python](#ce-que-le-moteur-lit-de-python) : [numpy](#calculer-avec-numpy), [une scène avancée](#une-scène-avancée)
- [Calculer avec sympy et scipy](#calculer-avec-sympy-et-scipy)
- [Mélanger avec TikZ](#mélanger-avec-tikz)
- [Une scène rapide](#une-scène-rapide) : [la carte graphique](#le-dessin-par-la-carte-graphique)
- [En ligne de commande](#en-ligne-de-commande)
- [Référence](#référence)

## Première scène

Dans le Studio, ouvrir l'Atelier des figures, puis **Scènes Manim**. Les scènes du chapitre et neuf exemples sont prêts. « Nouvelle scène » donne un modèle court.

```python
from manim import *


class Derivee(Scene):
    def construct(self):
        self.next_section("Une courbe et sa tangente.")
        axes = Axes(x_range=[-1, 4, 1], y_range=[-1, 5, 1], x_length=7, y_length=5)
        courbe = axes.plot(lambda x: 0.25 * x**2 + 0.75, color=BLUE)
        self.play(Create(axes), Create(courbe), run_time=2)

        formule = MathTex(r"f'(a)", "=", r"\lim_{h \to 0} \frac{f(a+h)-f(a)}{h}").to_corner(UR)
        formule[0].set_color(ORANGE)
        self.play(Write(formule))
        self.wait()
```

La scène se rejoue à chaque frappe, à l'instant que l'on regardait. Une faute de frappe est située à sa ligne, avec le nom le plus
proche ; la dernière image correcte reste à l'écran.

| Bouton | Effet |
|---|---|
| **Thème sombre** | décoché d'office : la scène est sur fond clair, comme dans l'application. Coché, on la voit comme un élève qui a choisi le thème sombre |
| **Image SVG** | l'instant affiché, en dessin vectoriel |
| **Vidéo HD**, **Vidéo 4K** | la scène entière en MP4, 60 images par seconde, en 1920 ou jusqu'à 3840 points de large |
| **Insérer dans la fiche** | pose la scène dans la fiche ouverte, avec son cadre et son texte alternatif |
| **Fichier .py** | le texte de la scène, à garder ou à passer à Manim |

La vidéo est calculée image par image : un ordinateur lent met plus de temps, mais ne perd aucune image. Pour un cadre presque carré, la
4K s'arrête à 3200 points de large, limite du format. Un navigateur qui ne sait pas coder ainsi enregistre en direct, en HD.

Le brouillon reste sur l'ordinateur où il a été écrit. Il n'est pas envoyé au serveur.

## Les formes de largeur constante

Dans **Scènes Manim**, les quatre exemples « Largeur constante » forment un exposé. Commencez par déplacer le curseur d’angle. Les mesures sous les deux figures sont calculées par `get_height()` sur les tracés après rotation.

| Exemple | Expérience | Commandes à essayer |
|---|---|---|
| [Deux mesures](../../engines/tikz/scenes/largeur.py) | À 90°, l’ellipse et le triangle de Reuleaux ont la même largeur. Que se passe-t-il à 45° ? | `ValueTracker`, `always_redraw`, `ArcPolygonFromArcs`, `DecimalNumber` |
| [Le compas](../../engines/tikz/scenes/reuleaux-construction.py) | Tracer les arcs, puis faire pivoter les appuis sur un demi-tour | `TikZ`, `MovingCameraScene`, `Rotate`, `add_updater` |
| [Le carré](../../engines/tikz/scenes/reuleaux-carre.py) | Maintenir quatre points de contact et suivre le centre à la loupe | `ZoomedScene`, `ArcPolygon`, `radius` |
| [Les périmètres](../../engines/tikz/scenes/barbier.py) | Comparer le disque et deux polygones de Reuleaux en reportant la longueur des arcs | `Arc`, `VGroup`, `DashedLine` |

Pour des sommets équilatéraux `A, B, C` de côté 4 dans le sens direct, `ArcPolygon(A, B, C, radius=4)` trace trois petits arcs de rayon 4. Dans le sens inverse, écrire `radius=-4`. Un rayon de valeur absolue inférieure à la moitié d’une corde ne permet pas de relier les extrémités. Avec `ArcPolygon`, omettre le rayon ou laisser `radius=0` pour choisir directement l’angle. La mesure tient compte des extrêmes intérieurs des courbes de Bézier, hors épaisseur du trait.

Avec `#! curseur angle [0:360:0.1] lecture {Angle en degrés}`, le curseur suit la lecture. Le minimum correspond au début du film et le maximum à la fin. Ce lien est linéaire. Ici, le `ValueTracker` progresse de 15 degrés par seconde, sans pause. Régler 90° place donc le film à 6 secondes et affiche la deuxième explication. Sans `lecture`, le curseur modifie le modèle dans sa position finale.

### Présenter et vérifier l’exposé

Après `npm run build:rust`, lancer `node scripts/expose-largeur.mjs` à la racine puis ouvrir `dist/largeur-constante.html`. Ce fichier autonome contient les deux moteurs, les polices, le [tracé TikZ synchronisé](../../engines/tikz/exposes/largeur/largeurs.tikz) et les scènes. Les flèches à côté de l’explication passent d’une étape à l’autre. **Imprimer** prépare quatre pages A4. Le lien en pied de page exporte le film en 2K (2560 × 1440, 60 images par seconde) avec les explications sous la figure, composées en LaTeX par le moteur (`parole.js`), si le navigateur propose un encodeur H.264.

- `node --test tests/largeur_constante.test.mjs` mesure les appuis sur 720 positions pour chacune des deux expériences de rotation.
- `node scripts/verifie-largeur.mjs dist/largeur-constante.html` vérifie la lecture hors ligne dans Chrome et produit les captures et le PDF à côté de l’exposé. Ajouter `--video` pour exporter également le MP4 et `--atelier` pour contrôler les modèles du Studio.

## Déclarer le type

Une ligne en tête de la scène dit ce que verra l'élève :

| Ligne | Effet |
|---|---|
| `#! type figure` | rien ne bouge : l'image seule, sans phrase ni bouton |
| `#! type animation` | la scène se raconte par étapes |
| `#! type dynamique` | l'élève règle quelque chose ; réservé à l'Atelier et au tableau |
| `#! description {Une phrase.}` | le texte alternatif proposé par l'Atelier |

Le moteur calcule aussi le type, d'après la scène. S'il diffère de la ligne écrite, un avis le dit. Une scène dynamique nomme ce qui se règle :

```python
#! type dynamique
#! curseur a [0.5:2:0.1] {rayon}
#! point M dans -3:3 -2:2 pas 0.5
from manim import *


class Reglages(Scene):
    def construct(self):
        a = ValueTracker(1)
        M = Dot(RIGHT, color=YELLOW)
        cercle = always_redraw(lambda: Circle(radius=a.get_value()).move_to(M))
        self.add(cercle, M)
```

`a` est un `ValueTracker` de `construct` ; `M`, un objet que l'on tire. `#! point M sur courbe` le garde sur un tracé.

## Raconter par étapes

`self.next_section("Une phrase courte.")` ouvre une étape. La phrase s'affiche sous l'image, un repère se pose sur la barre de
lecture, et le bouton « étape suivante » y mène. Deux à quatre étapes suffisent, comme pour une figure de fiche.

Dans la phrase, trois commandes donnent l'habit du texte. Les formules s'écrivent entre `$…$`. La barre `\` se double, sauf dans un texte `r"…"`.

| On écrit | On obtient |
|---|---|
| `\\textbf{sans remise}` | un mot clé en gras |
| `\\rouge{…}` | une mise en garde, en rouge |
| `\\bleu{…}` | une réflexion, en bleu foncé : souvent la dernière phrase |
| `\\definition{…}`, `\\propriete{…}`, `\\application{…}`, `\\attention{…}` | autour de toute la phrase : elle s’annonce par ce mot |

Le calcul et la justification vont dans la phrase, pas dans l'image. L'image montre l'expérience.

La scène [paires.py](../../engines/tikz/scenes/paires.py) est un bon modèle : les quinze paires se forment, se
rangent par couleur, puis le calcul se lit sur les objets eux-mêmes.

## Les commandes essentielles

Toutes ces commandes sont celles de Manim Community. La liste complète est dans la [référence](#référence).

**Créer et placer**

| On écrit | Effet |
|---|---|
| `Dot(point)`, `Line(a, b)`, `Arrow(a, b)`, `Circle(radius=1)`, `Polygon(a, b, c)` | les formes de base |
| `MathTex(r"\frac{a}{b}")`, `Text("Bonjour")`, `Tex(r"aire $=\pi r^2$")` | une formule, un texte, un texte avec formules |
| `VGroup(a, b, c)` | réunit des objets ; on les retrouve par `groupe[0]` |
| `objet.move_to(point)`, `objet.shift(2 * RIGHT)` | place, déplace |
| `b.next_to(a, UP, buff=0.2)`, `objet.to_edge(LEFT)`, `objet.to_corner(UR)` | à côté d'un autre, au bord, dans un coin |
| `groupe.arrange(RIGHT, buff=0.5)`, `groupe.arrange_in_grid(rows=2)` | range en ligne ou en grille |
| `objet.scale(1.5)`, `objet.rotate(PI / 4)`, `objet.flip()` | agrandit, tourne, retourne |
| `objet.set_color(BLUE)`, `objet.set_fill(BLUE, opacity=0.3)`, `objet.set_stroke(width=2)` | couleur, fond, trait |

**Animer**

| On écrit | Effet |
|---|---|
| `self.add(objet)`, `self.remove(objet)` | montre ou retire, sans mouvement |
| `self.play(Create(courbe))`, `self.play(Write(formule))` | trace, écrit |
| `self.play(FadeIn(objet, shift=UP))`, `self.play(FadeOut(objet))` | fait paraître, disparaître |
| `self.play(objet.animate.shift(RIGHT).set_color(RED))` | anime tout changement d'un objet |
| `self.play(Transform(a, b))`, `ReplacementTransform(a, b)` | change une forme en une autre |
| `TransformMatchingTex(f, g)` | passe d'une formule à une autre, terme à terme |
| `LaggedStart(*l, lag_ratio=0.2)`, `Succession(a, b)`, `AnimationGroup(a, b)` | en décalé, l'une après l'autre, ensemble |
| `self.play(…, run_time=2, rate_func=smooth)` | durée et allure |
| `self.wait(1)` | une pause |

**Lier et suivre**

| On écrit | Effet |
|---|---|
| `a = ValueTracker(0)`, puis `a.animate.set_value(2)` | un nombre qui évolue |
| `always_redraw(lambda: Circle(radius=a.get_value()))` | redessine l'objet à chaque image |
| `objet.add_updater(lambda m: m.next_to(point, UP))` | suit un autre objet |
| `objet.add_updater(lambda m, dt: m.rotate(dt))` | bouge avec le temps |
| `TracedPath(point.get_center)` | laisse une trace |

**Repères, courbes et espace**

| On écrit | Effet |
|---|---|
| `axes = Axes(x_range=[-3, 3, 1], y_range=[-1, 4, 1])` | un repère |
| `axes.plot(lambda x: x**2)`, `axes.plot_parametric_curve(f, t_range=[0, TAU])` | une courbe |
| `axes.c2p(1, 2)`, `axes.i2gp(1, courbe)` | un point du repère, un point de la courbe |
| `axes.get_area(courbe, x_range=[0, 2])`, `axes.get_riemann_rectangles(courbe, dx=0.2)` | une aire, des rectangles |
| `axes.plot_implicit_curve(lambda x, y: x**2 + y**2 - 4)` | une courbe donnée par une équation |
| `ArrowVectorField(f)`, `StreamLines(f)` | un champ de vecteurs, ses lignes de courant |
| `Surface(f, u_range=[0, 1], v_range=[0, 1])`, `Sphere()`, `Cube()` | une surface, un solide, dans une `ThreeDScene` |
| `Sphere(lisse=True, fill_opacity=0.3, grille=(12, 8))` | la même, [lisse](#des-surfaces-lisses), éclairée pixel par pixel |
| `self.set_camera_orientation(phi=70 * DEGREES, theta=30 * DEGREES)`, `self.move_camera(…)` | le regard dans l'espace |
| `MathTex("r").move_to(p).fix_orientation()` | une étiquette dans l'espace, toujours face au lecteur |
| `MathTex("r").move_to(p).etiquette()` | un nom qui garde sa taille à l'écran quand la page agrandit l'image (propre à Mathix) |
| `self.camera.frame.animate.scale(0.5)` | un zoom, dans une `MovingCameraScene` |

### Des surfaces lisses

`Surface`, `Sphere`, `Cylinder`, `Cone` et `Torus` acceptent `lisse=True`. La surface devient une seule grille, sans facettes visibles. La carte
graphique calcule la lumière en chaque pixel. Une surface translucide paraît plus dense sur ses bords, comme une bulle de verre.

| Réglage | Effet |
|---|---|
| `resolution=(96, 48)` | la finesse, jusqu'à 200 carrés par côté ; trois fois la finesse ordinaire si on ne dit rien |
| `grille=(12, 8)` | des lignes posées sur la surface : 12 parts dans un sens, 8 dans l'autre |
| `stroke_color`, `stroke_width`, `stroke_opacity` | la couleur, l'épaisseur et la force de ces lignes |
| `contour=2.6` | l'épaisseur du trait qui suit le profil et les bords ; `0` l'enlève |
| `verso="#D9C7A0"` | la couleur de l'autre côté : le dos d'une feuille, l'intérieur d'un tube |

- `Create` déroule la surface, rangée par rangée.
- `Transform` fait passer une surface lisse dans une autre, sommet par sommet, même si leurs finesses diffèrent.
- Un trait qui passe derrière est coupé au bon endroit. Un rayon se voit à travers une sphère translucide.
- Deux surfaces posées exactement au même endroit se mélangent en stries. Il faut les assembler bord à bord, ou les séparer par `set_z_index`.

Sans WebGPU, le canevas ordinaire peint chaque carré d'une seule teinte : la forme et l'ordre sont les mêmes, la lumière est moins douce.
Les scènes de [L'aire d'une sphère](../../public/lecons/aire-sphere/commun.py) montrent tous ces réglages.

## Un rendu soigné

La scène n'a pas de fond à elle : elle prend celui de l'application, clair ou sombre. Chaque point de l'écran est dessiné, jusqu'à la 4K. Quelques gestes donnent de la profondeur :

| On écrit | On obtient |
|---|---|
| `Circle(color=[BLUE_E, BLUE_B], fill_opacity=1, sheen_direction=UL)` | un dégradé, orienté par `sheen_direction` |
| `objet.set_sheen(0.4, UL)` | un reflet |
| `GlowDot(point, radius=0.3)` | un point lumineux |
| `objet.set_glow(0.35, 0.6)` | un halo autour du trait : largeur, puis force |
| `texte.set_background_stroke(BLACK, 5, 0.5)` | un liseré qui détache une lettre de son fond |
| `Flash(point)`, `Circumscribe(objet)`, `Indicate(objet)` | attirer l'œil un instant |

Une seule couleur vive à la fois, celle dont parle la phrase. Le reste est gris ou atténué par `set_opacity`.

### La finition des traits

Un trait suit les réglages de Manim. Sans rien écrire, ses angles sont vifs et ses bouts sont plats, comme dans une image rendue par Manim.
Les lettres gardent des angles doux.

| On écrit | On obtient |
|---|---|
| `joint_type=LineJointType.ROUND` | des angles arrondis ; `BEVEL` les coupe, `MITER` les garde vifs |
| `cap_style=CapStyleType.ROUND` | des bouts ronds ; `SQUARE` les prolonge d'une demi-épaisseur, `BUTT` les coupe net |
| `objet.set_color([RED, YELLOW, BLUE])` | un dégradé à autant de teintes que l'on veut ; il tourne avec son objet |
| `TracedPath(f, stroke_color=[BLUE, RED], stroke_opacity=[0, 1], dissipating_time=0.6)` | une traînée d'un seul trait : teintes et opacité suivent le chemin, du plus ancien au plus récent, et le bout reste collé au point |
| `DashedVMobject(objet, num_dashes=12)` | des tirets égaux, même dans les angles |

Un angle très aigu ne pousse pas de longue pointe : si elle doit dépasser quatre fois l'épaisseur du trait, l'angle est coupé.
La planche [traits.py](../../engines/rust/manim_engine/essais/traits.py) réunit ces cas.

### Un repère quadrillé

`soigne=True` donne à `NumberPlane` ou `Axes` la finition d'un papier millimétré :

```python
plan = NumberPlane(x_range=[0, 180, 45], y_range=[0, 5, 1], x_length=5, y_length=4.4, soigne=True, noms=[r"\theta", r"\ell"])
courbe = plan.plot(lambda x: 3 + np.sin(x * DEGREES), color=ORANGE, stroke_width=6)
```

- Les lignes tombent exactement sur les points de l'écran : elles sont nettes et ont toutes la même force, à toute taille.
- Elles s'interrompent sous les nombres et s'effacent au bord. Les axes dépassent un peu et portent une pointe. Le zéro s'écrit une fois.
- Une courbe tracée par `plan.plot` s'arrête au bord de la feuille.

| Option | Effet |
|---|---|
| `noms=["x", "y"]` | le nom des axes, au bout de chacun |
| `nombres=False` | pas de graduations chiffrées |
| `debord=0.45` | de combien le papier dépasse la plage, en unités de l'image |
| `faded_line_ratio=2` | nombre de lignes fines entre deux lignes principales ; 1 par défaut |

La scène [repere-soigne.py](../../engines/rust/manim_engine/essais/repere-soigne.py) montre le tout.

### L'ordre des couches

`objet.couche("nom")` place un objet devant ou derrière les autres, quel que soit l'ordre d'écriture. Du plus loin au plus proche :

`fond`, `grille`, `aire`, `axes`, `nombres`, `courbe`, `objet`, `point`, `texte`, `devant`.

Un objet sans couche est sur `objet`. Dans un repère soigné, `plot` et `get_area` se rangent seuls : l'aire passe sous les axes, la courbe au-dessus.
Un point va sur `point`, une étiquette sur `texte`, ce que l'élève tire sur `devant`.

## Dans une fiche

Une scène est une figure comme les autres, avec `"kind": "manim"`. Elle vient d'un fichier du chapitre, `figures/<ref>.py` :

```jsonc
{ "t": "figure", "kind": "manim", "ref": "poignee", "recit": true, "aspect": 1.3793,
  "legend": "L’une après l’autre, ou ensemble ?",
  "alt": "Trois boules de couleurs différentes donnent six tirages ordonnés, mais une seule poignée." }
```

ou bien son texte Python est dans la fiche, dans `code` :

```jsonc
{ "t": "figure", "kind": "manim", "recit": true,
  "aspect": 1.3333,                          // largeur ÷ hauteur du cadre : ici 8 ÷ 6
  "instant": 10.5,                           // l'image du papier, en secondes
  "legend": "Pourquoi le double produit ?",
  "alt": "Un carré de côté a + b coupé en quatre morceaux.",
  "code": "from manim import *\n\nconfig.frame_width = 8\n…" }
```

1. Dans le Studio, bouton **Figure TikZ** du bloc, puis **Scènes Manim**.
2. Choisir une scène ou écrire la sienne, remplir le texte alternatif, puis **Insérer dans la fiche**.
3. Dans la carte de la figure, écrire la légende et, au besoin, « Image pour le papier (secondes) ».
4. Contrôler : `node scripts/check-revision.mjs <fiche.json>`.

L'élève voit la même carte que pour une figure TikZ racontée : le dessin, une phrase à la fois, un trait par étape, lecture et pause. La
scène attend à la fin d'une étape que la phrase ait eu le temps d'être lue : inutile d'ajouter de longs `self.wait()`. La dernière
phrase est le bilan. Une phrase peut contenir des formules entre `$…$`.

**Pour un téléphone.** Le cadre de Manim (14,2 × 8 unités) donne des textes trop petits à 390 px. Écrire en tête de la scène :

```python
config.frame_width = 8
config.frame_height = 6
```

et donner `"aspect": 1.3333`. Sans `aspect`, la place réservée est en 16/9.

**Sur le papier.** La page imprimée et la page statique (`public/fiches/`) montrent un seul instant de la scène, sur fond blanc, suivi de
toutes ses phrases. `instant` le choisit ; sans lui, c'est la dernière image. Prendre un moment où tout est posé.

**Ce que le contrôle vérifie.**

| Refusé | Signalé |
|---|---|
| la scène ne s'ouvre pas, ou le moteur donne un avis | une phrase de plus de 16 mots |
| moins de 2 étapes, ou plus de 5, pour une scène animée | un `aspect` différent du cadre de la scène |
| `recit` absent, ou présent sur une figure fixe | un cadre de plus de 10 unités de large |
| `instant` hors de la scène, ou sur une image vide | une scène de plus d'une minute |
| une formule fausse dans une phrase | une première phrase qui arrive après le début |
| une scène à régler (`#! type dynamique`) | |

**Une figure fixe.** Une scène sans mouvement (`self.add` seulement, ou `#! type figure` en tête) montre son image, sans phrase ni bouton.
On n'écrit alors ni `recit` ni `instant`.

**Hors ligne.** Le moteur (4,1 Mo, 1,1 à 1,4 Mo compressé) se charge seulement si la fiche contient une scène. `npm run build` l'ajoute au paquet
des seules classes dont un fichier en contient une.

**Dans un exercice.** Le champ `media` reçoit le chemin du fichier :

```jsonc
"media": { "src": "data/2eme-bac-sc-ex/probabilites/figures/ex_urnes.py", "aspect": 1.4286, "recit": true, "alt": "…", "caption": "…" }
```

Un exemple complet est dans [fiche-scene-manim.json](../../tests/fixtures/fiche-scene-manim.json). Cette fiche d'essai n'est dans aucune
classe.

## Ce qui change par rapport à Manim

| Sujet | Dans Mathix |
|---|---|
| Couleurs | Le fond est celui de l'application. En thème clair et sur le papier, `WHITE` devient l'encre, `BLACK` le papier, et les teintes sont assombries. En thème sombre, les couleurs sont celles de Manim. |
| Nombres | `DecimalNumber` et les graduations s'écrivent avec une virgule. |
| Polices | Celles des formules de Mathix. `font=` est accepté, sans effet. |
| Formules | Les commandes courantes de LaTeX, sans paquet supplémentaire. Une commande inconnue est signalée. |
| Hasard | Une graine (`random.seed(7)`, `np.random.seed(7)`, `np.random.default_rng(7)`) donne les mêmes nombres que Python et numpy. Sans graine, les tirages sont les mêmes à chaque lecture. |
| Suiveurs | Un suiveur avec `dt` est calculé à 60 pas par seconde, depuis le début du mouvement. Les autres voient toujours la dernière place de ce qu'ils suivent, quel que soit l'ordre d'entrée dans la scène. |
| Plusieurs scènes | Dans un fichier, la dernière est jouée ; un avis le rappelle. |
| Fichiers | Une scène n'en lit aucun. `SVGMobject` reçoit le texte du dessin (`"<svg …>…</svg>"`), `ImageMobject` un tableau de pixels ou le nom d'une photo que la page lui a confiée, `Code` le texte du programme (`code_string`). |
| Grille | En thème clair, `NumberPlane` prend la grille des figures de fiche : une ligne fine par unité, une plus pâle à mi-chemin. Un `background_line_style` qui donne une teinte la rend pleine, et les lignes pâles en prennent la moitié, comme dans Manim. |
| Nombres d'axe | Dessinés après les deux axes, avec un liseré de la couleur du fond : ni la grille ni l'autre axe ne les barrent. |
| Pointes | Dans une scène de l'espace, une pointe plate pivote autour de sa flèche pour montrer sa face. |
| Matrices | Les crochets gardent un trait égal, quelle que soit la hauteur. |
| Suiveur d'un groupe | Un groupe suivi mais jamais ajouté à la scène ne bouge pas, comme dans Manim. Un avis le signale. |
| Son | `self.add_sound("cloche 3")` donne un nom de son, son instant et sa force au lecteur. Une [vidéo interactive](VIDEO.md) le joue ; l’Atelier, une fiche et une vidéo MP4 restent muets. |

## Les scènes à décor

| Classe | Ce qu'elle apporte |
|---|---|
| `ZoomedScene` | une loupe : `self.zoomed_camera.frame` se déplace et se resserre, `self.zoomed_display` montre l'agrandissement ; `activate_zooming`, `get_zoomed_display_pop_out_animation` |
| `LinearTransformationScene` | un plan qui se déforme avec ses vecteurs : `apply_matrix`, `apply_inverse`, `apply_nonlinear_transformation`, `add_vector`, `add_unit_square` |
| `VectorScene` | vecteurs, colonnes de coordonnées, projections sur les axes |
| `ThreeDScene`, `SpecialThreeDScene` | l'espace, son repère et sa sphère |

Leurs réglages se donnent comme dans Manim, dans `__init__`. Des scènes d'essai sont dans
[essais](../../engines/rust/manim_engine/essais) : `loupe.py`, `lineaire.py`, `vecteurs.py`, `champs.py`.

Une classe ou une méthode absente donne une **erreur**, située à sa ligne. Un réglage inconnu donne un **avis**, sous l'image. Quelques
réglages (`use_smoothing`, `resolution`, `tex_template`…) sont acceptés sans effet : la liste est `SANS_EFFET`, dans
[catalogue.rs](../../engines/rust/manim_engine/src/objets/catalogue.rs).

## Simuler un phénomène

Huit objets calculent une vraie simulation, image par image. Ils s'ajoutent, se déplacent et se colorent comme les autres. Rien ne bouge
avant `start` : on peut montrer l'état de départ, puis lancer.

```python
from manim import *


class Fentes(Scene):
    def construct(self):
        mur = lambda x, y: abs(x) < 0.06 and not (0.3 < abs(y) < 0.55)
        ondes = WaveField(width=10, height=6, resolution=160, sources="left", frequency=2, speed=1.6, walls=mur)
        self.add(ondes)
        ondes.start(1)
        self.wait(6)
```

| Classe | Phénomène | Réglages principaux |
|---|---|---|
| `NBody` | corps qui s'attirent | `"figure_eight"`, `"galaxy"`, `"collision"` ou une liste de `positions` ; `velocities`, `masses`, `charges`, `count`, `softening`, `trail` |
| `HardGas` | billes dans une boîte | nombre de billes, `width`, `height`, `depth`, `radius`, `temperature`, `gravity`, `start="left"`, `sides` |
| `Cloth` | tissu | `pins` (`"top"`, `"corners"`, `"left"`, `"none"`), `wind`, `gravity`, `softness`, `sphere`, `floor` |
| `WaveField` | ondes | `initial`, `velocity`, `sources`, `frequency`, `speed`, `damping`, `walls`, `boundary` |
| `HeatField` | chaleur | `initial`, `diffusivity`, `held` (ce qui reste chaud), `walls` |
| `ReactionField` | motifs de Turing | `feed`, `kill`, `rate`, `seed` |
| `QuantumField` | paquet d'ondes | `center`, `momentum`, `packet_width`, `walls`, `potential`, `show` (`"density"`, `"phase"`, `"real"`) |
| `FluidField` | écoulement | un obstacle, `reynolds`, `speed`, `show` (`"vorticity"`, `"speed"`) |

Un champ prend aussi `width`, `height`, `resolution`, `cmap`, `vmin`, `vmax` et `relief` : avec un relief, il devient une nappe de l'espace.

| Méthode | Effet |
|---|---|
| `start(vitesse)`, `stop()` | lance ou arrête l'horloge de la simulation |
| `set_time(t)`, `get_time()` | place la simulation à un instant, ou le lit |
| `animate.run(secondes)` | avance pendant une animation |
| `measure("energy")`, `value_at(point)`, `position_of(i)`, `speed_of(i)` | lit une grandeur, pour une courbe ou un nombre à l'écran |

Chaque calcul est rejoué à l'identique : on saute à n'importe quel instant du film. Des scènes complètes sont dans
[essais](../../engines/rust/manim_engine/essais) : `simulations-corps.py` et `simulations-champs.py`.

## Maillages, nuages de points et images

| Objet | Ce qu'on lui donne |
|---|---|
| `Mesh(sommets, triangles)` | un tableau de points et un tableau de triplets d'indices, jusqu'à 300 000 triangles. `flat=True` garde les facettes, `edges=True` montre les arêtes |
| `PMobject().add_points(points, rgbas)` | un nuage, jusqu'à 500 000 points |
| `ImageMobject(tableau)` | une image calculée : lignes, colonnes, puis une, trois ou quatre valeurs par pixel |
| `ImageMobject("livre.webp")` | une photo confiée par la page, jusqu'à 4 millions de pixels. Elle se déplace, tourne, grandit et pâlit comme un autre objet. Dans une leçon, la poser à côté de la scène ([mode d'emploi](VIDEO.md#écrire-une-scène)) ; ailleurs, la donner avec l'option `photos` de `monterManim`, ou `images` de `mount` |

Les surfaces, les maillages et les nuages se cachent l'un l'autre au pixel près. Deux surfaces qui se traversent montrent leur ligne commune.

## Un calcul long

Une scène ne peut pas bloquer l'appareil de l'élève. Une boucle sans fin ou un calcul trop lourd s'arrête, avec la ligne en cause. Pour un film
que l'auteur sait long, écrire en tête :

```python
#! calcul long
from manim import *

class Film(Scene):
    def construct(self):
        self.play(Create(Circle()), run_time=2)
```

L'ouverture peut alors durer plusieurs secondes. À garder pour une vidéo enregistrée, jamais pour une fiche.

## Ce que le moteur lit de Python

La scène est traduite une fois en un code compact, que le moteur exécute dans le navigateur. Le langage est celui de Python 3.

| Sujet | Ce qui est lu |
|---|---|
| Valeurs | entiers sans limite, réels, complexes, textes, `f"…"` avec leurs formats, listes, tuples, dictionnaires, ensembles, tranches |
| Compréhensions | de liste, d'ensemble, de dictionnaire, et générateurs `(x for x in …)` |
| Tests et boucles | `if`, `for … else`, `while … else`, `break`, `continue`, `match … case`, `:=` |
| Fonctions | valeurs par défaut, `*args`, `**kwargs`, arguments nommés seulement, `lambda`, `nonlocal`, `global`, décorateurs avec ou sans réglages |
| Générateurs | `yield`, `yield from`, `send`, `next`, générateurs sans fin |
| Erreurs | `try`, `except`, `else`, `finally`, `raise … from`, `assert`, exceptions de l'auteur |
| Contextes | `with`, `__enter__` et `__exit__`, `@contextmanager` |
| Classes | héritage simple ou multiple, `super()`, `@property` et son réglage, `@staticmethod`, `@classmethod`, `@cached_property`, opérateurs (`__add__`, `__getitem__`, `__call__`…) |
| Modèles de classes | `@dataclass`, `Enum`, `NamedTuple`, `ABC` |
| Bibliothèques | `numpy`, `math`, `cmath`, `random`, `itertools`, `functools`, `collections`, `dataclasses`, `enum`, `operator`, `heapq`, `bisect`, `statistics`, `fractions`, `textwrap`, `datetime` (durées et dates), une partie de `sympy` et de `scipy` |

**Ce qui n'est pas lu.** `async` et `await`, et tout autre `import`. Une scène ne lit aucun fichier et n'accède pas au réseau : elle ne voit que les photos que la page lui confie. Quatre classes de Manim manquent : `ManimBanner`, `Typst`, `MathTypst` et `ImageMobjectFromCamera`.

**Quand la scène se trompe.** Le message donne la ligne et la faute. Une boucle sans fin, un appel sans fin ou une liste
géante s'arrêtent aussi avec un message : la page ne se bloque pas.

La liste complète des fonctions reconnues est dans la [référence](#référence).

### Calculer avec numpy

Les tableaux ont une forme, des tranches et des masques. Les opérations se font terme à terme, et `@` est le produit de matrices.

```python
from manim import *


class Rotation(Scene):
    def construct(self):
        angle = ValueTracker(0)
        carre = np.array([[1, 1, 0], [-1, 1, 0], [-1, -1, 0], [1, -1, 0]]) * 1.2

        def image():
            c, s = np.cos(angle.get_value()), np.sin(angle.get_value())
            matrice = np.array([[c, -s, 0], [s, c, 0], [0, 0, 1]])
            return Polygon(*(carre @ matrice.T), color=BLUE, fill_opacity=0.2)

        self.add(always_redraw(image))
        self.play(angle.animate.set_value(PI / 3), run_time=2)
```

| On écrit | On obtient |
|---|---|
| `np.linspace(0, 1, 50)`, `np.arange(0, 3, 0.1)` | une suite de valeurs |
| `np.zeros((3, 4))`, `np.eye(3)`, `np.full((2, 2), 7.0)` | un tableau tout prêt |
| `t[1:, 0]`, `t[::-1]`, `t[t > 0]` | une tranche, l'envers, un tri par condition |
| `t.sum(axis=0)`, `t.mean()`, `t.max(axis=1)` | un bilan, par colonne ou par ligne |
| `np.where(t > 0, t, 0)`, `np.clip(t, -1, 1)` | un choix terme à terme |
| `np.linalg.solve(A, b)`, `np.linalg.eig(A)`, `np.linalg.det(A)` | l'algèbre linéaire |

### Une scène avancée

Un auteur peut créer ses propres objets et ses propres animations. Ici, une classe hérite de `VGroup`, une autre d'`Animation`,
et un générateur donne les pas d'un algorithme.

```python
from manim import *
from dataclasses import dataclass


@dataclass
class Pas:
    i: int
    j: int
    echange: bool


def tri_a_bulles(valeurs):
    l = list(valeurs)
    for fin in range(len(l) - 1, 0, -1):
        for i in range(fin):
            echange = l[i] > l[i + 1]
            if echange:
                l[i], l[i + 1] = l[i + 1], l[i]
            yield Pas(i, i + 1, echange)


class Barres(VGroup):
    def __init__(self, valeurs, **kwargs):
        super().__init__(**kwargs)
        for v in valeurs:
            self.add(Rectangle(width=0.7, height=0.6 * v, color=BLUE, fill_opacity=0.5))
        self.arrange(RIGHT, buff=0.2, aligned_edge=DOWN)


class Saute(Animation):
    """Deux barres échangent leur place, chacune sur un arc."""

    def __init__(self, a, b, **kwargs):
        self.departs = [a.get_center(), b.get_center()]
        self.ecart = b.get_x() - a.get_x()
        super().__init__(VGroup(a, b), **kwargs)

    def interpolate_mobject(self, alpha):
        t = self.rate_func(alpha)
        for objet, depart, sens in zip(self.mobject, self.departs, (1, -1)):
            objet.move_to(depart + sens * self.ecart * t * RIGHT + sens * 0.4 * np.sin(PI * t) * UP)


class Tri(Scene):
    def construct(self):
        self.next_section("Deux voisins mal rangés échangent leur place.")
        valeurs = [4, 2, 5, 1, 3]
        barres = Barres(valeurs)
        self.add(barres)
        ordre = list(barres)
        for pas in tri_a_bulles(valeurs):
            if pas.echange:
                self.play(Saute(ordre[pas.i], ordre[pas.j]), run_time=0.5)
                ordre[pas.i], ordre[pas.j] = ordre[pas.j], ordre[pas.i]
        self.next_section("Quand plus rien ne bouge, la liste est triée.")
        self.play(barres.animate.set_color(ORANGE))
```

D'autres modèles sont dans [essais](../../engines/rust/manim_engine/essais) : `lorenz.py`, `fourier.py`, `arbre.py`, `tri.py`,
`animations_auteur.py`.

## Calculer avec sympy et scipy

Une scène peut dériver, intégrer, résoudre et suivre une équation différentielle. Le calcul est exact et se fait dans le
moteur, sans Python ni réseau.

```python
from manim import *
import sympy as sp

class Etude(Scene):
    def construct(self):
        x = sp.symbols("x")
        f = x**3 / 3 - x
        zeros = sp.solve(sp.diff(f, x), x)
        axes = Axes(x_range=[-3, 3], y_range=[-2, 2])
        self.add(axes, axes.plot(sp.lambdify(x, f), x_range=[-2.4, 2.4], color=BLUE))
        self.play(FadeIn(VGroup(*[Dot(axes.c2p(a, f.subs(x, a)), color=RED) for a in zeros])))
        self.play(Write(MathTex("f'(x) = " + sp.latex(sp.diff(f, x))).to_edge(UP)))
```

- **`sympy`** : `symbols`, `diff`, `integrate`, `limit`, `series`, `solve`, `simplify`, `expand`, `factor`, `subs`, `evalf`, `Eq`,
  `Rational`, `latex`, `lambdify`, les fonctions usuelles, `pi`, `E`, `oo`.
- **`scipy`** : `quad`, `solve_ivp`, `odeint`, `brentq`, `bisect`, `newton`, `fsolve`. `solve_ivp` accepte `t_eval` et
  `dense_output=True`, puis `sol.sol(t)`. L'erreur visée est de 10⁻⁹ par pas, quels que soient `rtol` et `atol`.
- **Différences avec Python.** Un nombre court devient exact : `0.5` vaut 1/2. `diff` simplifie son résultat. `series` ne montre
  pas le terme O(…). `solve` rend les solutions d'une période, et seulement des solutions réelles. Un système doit être linéaire.
- **Pas encore** : `dsolve`, `Function`, les matrices de `sympy`, les événements de `solve_ivp`.

Pour un mouvement physique, préférer `solve_ivp` à un suiveur qui ajoute `v * dt` : cette addition dérive vite, la solution non.

## Mélanger avec TikZ

`TikZ(r"…")` transforme un dessin TikZ en objets de la scène, un par commande. On les écrit, on les colore et on les transforme
comme les autres. Un centimètre vaut une unité.

```python
figure = TikZ(r"\draw[->] (-1,0) -- (4,0) node[right] {$x$}; \draw[blue, thick] (0,0) -- (3,0) -- (0.6,2) -- cycle;")
self.play(Write(figure))
self.play(figure[1].animate.set_fill(BLUE, opacity=0.3))
```

Cette lecture couvre le TikZ de base : `\draw`, `\fill`, `\filldraw`, `\node`, arcs, quadrillages, flèches, boucles `\foreach`. Les
commandes interactives de TikZ-Dyna (`%!…`) n'en font pas partie.

## Une scène rapide

- Préférer `always_redraw` et `ValueTracker` à une liste que l'on modifie image par image.
- Un suiveur qui dépend de `dt` rejoue le mouvement depuis son début quand on recule : garder ces mouvements courts.
- Baisser la `resolution` d'une surface allège le dessin : `(24, 12)` convient à une petite sphère.
- **Écrire des fonctions qui ne font que calculer.** Le moteur compile à part la fonction d'une courbe, d'une surface ou d'un champ.
  Les calculs, les tests, les boucles, `np.…` et `a.get_value()` y vont très vite. Un `print`, un tirage au hasard ou un objet créé
  dans la fonction la ramène à la lecture ordinaire, plus lente. Le résultat est le même.

### Le dessin par la carte graphique

Quand l'appareil offre WebGPU, la carte graphique dessine la scène. Elle calcule la part exacte de chaque pixel : les traits fins sont
plus lisses. Sans WebGPU, ou si la carte s'arrête, le moteur dessine sur un canevas ordinaire. La lecture continue et l'auteur n'a rien
à écrire. Une vidéo MP4 est aussi dessinée par la carte. Une image fixe et le papier gardent le dessin ordinaire.

## En ligne de commande

Depuis la racine du dépôt :

```bash
cargo run --release --manifest-path engines/rust/Cargo.toml -p manim_engine --bin manim -- scene.py --mesure
```

| Option | Effet |
|---|---|
| aucune | contrôle la scène, donne sa durée, ses étapes et ses avis |
| `--images dossier 12` | douze images SVG réparties sur la durée |
| `--a 1.5,3 dossier` | les images à ces instants |
| `--mesure` | le temps de calcul de chaque image |
| `--sombre` | comme en thème sombre |
| `--reference doc/guides/MANIM.md` | remet à jour la liste ci-dessous (seule, sans scène) |

Après un changement du moteur, comparer le dessin de la carte graphique et celui du canevas, dans Chrome. Chacun est aussi mesuré contre
une image idéale, huit fois plus grande puis moyennée :

```bash
node scripts/compare-carte.mjs scene.py
```

## Référence

Cette liste sort du moteur ; un test échoue si elle ne lui correspond plus. Un nom y figure quand le moteur le lit et le
dessine, sans garantir que tous ses réglages ont un effet.

<!-- reference:debut -->

**211 classes de la documentation officielle sur 215, soit 98 %.**

| Famille | Noms reconnus |
|---|---|
| Scènes | `LinearTransformationScene`, `MovingCameraScene`, `Scene`, `SpecialThreeDScene`, `ThreeDScene`, `VectorScene`, `ZoomedScene` |
| Formes et groupes | `Angle`, `AnimatedBoundary`, `AnnotationDot`, `AnnularSector`, `Annulus`, `Arc`, `ArcBetweenPoints`, `ArcBrace`, `ArcPolygon`, `ArcPolygonFromArcs`, `Arrow`, `BackgroundRectangle`, `Brace`, `BraceBetweenPoints`, `BraceLabel`, `BraceText`, `Circle`, `ComplexValueTracker`, `ConvexHull`, `Cross`, `CubicBezier`, `CurvedArrow`, `CurvedDoubleArrow`, `CurvesAsSubmobjects`, `Cutout`, `DashedLine`, `DashedVMobject`, `Difference`, `Dot`, `DoubleArrow`, `Elbow`, `Ellipse`, `Exclusion`, `FullScreenRectangle`, `GlowDot`, `Group`, `ImageMobject`, `Intersection`, `Label`, `LabeledArrow`, `LabeledDot`, `LabeledLine`, `LabeledPolygram`, `Line`, `Mobject`, `PGroup`, `PMobject`, `Point`, `PointCloudDot`, `Polygon`, `Polygram`, `Rectangle`, `RegularPolygon`, `RegularPolygram`, `RightAngle`, `RoundedRectangle`, `ScreenRectangle`, `Sector`, `SmallDot`, `Square`, `Star`, `SurroundingRectangle`, `SVGMobject`, `TangentialArc`, `TangentLine`, `TracedPath`, `Triangle`, `Underline`, `Union`, `ValueTracker`, `VDict`, `Vector`, `VectorizedPoint`, `VGroup`, `VMobject`, `VMobjectFromSVGPath` |
| Pointes (`tip_shape`) | `ArrowCircleFilledTip`, `ArrowCircleTip`, `ArrowSquareFilledTip`, `ArrowSquareTip`, `ArrowTriangleFilledTip`, `ArrowTriangleTip`, `StealthTip` |
| Textes et tableaux | `BulletedList`, `Code`, `DecimalMatrix`, `DecimalNumber`, `DecimalTable`, `Integer`, `IntegerMatrix`, `IntegerTable`, `MarkupText`, `MathTable`, `MathTex`, `Matrix`, `MobjectMatrix`, `MobjectTable`, `Paragraph`, `SingleStringMathTex`, `Table`, `Tex`, `Text`, `Title`, `Variable` |
| Repères et graphes | `ArrowVectorField`, `Axes`, `BarChart`, `ComplexPlane`, `DiGraph`, `FunctionGraph`, `Graph`, `ImplicitFunction`, `LinearBase`, `LogBase`, `NumberLine`, `NumberPlane`, `ParametricFunction`, `PolarPlane`, `SampleSpace`, `StreamLines`, `UnitInterval`, `VectorField` |
| Espace | `Arrow3D`, `Cone`, `ConvexHull3D`, `Cube`, `Cylinder`, `Dodecahedron`, `Dot3D`, `Icosahedron`, `Line3D`, `Octahedron`, `Polyhedron`, `Prism`, `Sphere`, `Surface`, `Tetrahedron`, `ThreeDAxes`, `ThreeDVMobject`, `Torus` |
| Maillages | `Mesh`, `MeshMobject` |
| Simulations | `Cloth`, `FluidField`, `HardGas`, `HeatField`, `NBody`, `QuantumField`, `ReactionField`, `WaveField` |
| Animations | `Add`, `AddTextLetterByLetter`, `AddTextWordByWord`, `Animation`, `AnimationGroup`, `ApplyComplexFunction`, `ApplyFunction`, `ApplyMatrix`, `ApplyMethod`, `ApplyPointwiseFunction`, `ApplyPointwiseFunctionToCenter`, `ApplyWave`, `Blink`, `Broadcast`, `ChangeDecimalToValue`, `ChangeSpeed`, `ChangingDecimal`, `Circumscribe`, `ClockwiseTransform`, `ComplexHomotopy`, `CounterclockwiseTransform`, `Create`, `CyclicReplace`, `DrawBorderThenFill`, `FadeIn`, `FadeOut`, `FadeToColor`, `FadeTransform`, `FadeTransformPieces`, `Flash`, `FlashAround`, `FocusOn`, `GrowArrow`, `GrowFromCenter`, `GrowFromEdge`, `GrowFromPoint`, `Homotopy`, `Indicate`, `LaggedStart`, `LaggedStartMap`, `MaintainPositionRelativeTo`, `MoveAlongPath`, `MoveToTarget`, `PhaseFlow`, `RemoveTextLetterByLetter`, `ReplacementTransform`, `Restore`, `Rotate`, `Rotating`, `ScaleInPlace`, `ShowCreation`, `ShowIncreasingSubsets`, `ShowPartial`, `ShowPassingFlash`, `ShowPassingFlashWithThinningStrokeWidth`, `ShowSubmobjectsOneByOne`, `ShrinkToCenter`, `SmoothedVectorizedHomotopy`, `SpinInFromNothing`, `SpiralIn`, `Succession`, `Swap`, `Transform`, `TransformAnimations`, `TransformFromCopy`, `TransformMatchingShapes`, `TransformMatchingTex`, `TypeWithCursor`, `Uncreate`, `UntypeWithCursor`, `Unwrite`, `UpdateFromAlphaFunc`, `UpdateFromFunc`, `VShowPassingFlash`, `Wait`, `Wiggle`, `Write` |
| Allures (`rate_func`) | `double_smooth`, `ease_in_back`, `ease_in_bounce`, `ease_in_circ`, `ease_in_cubic`, `ease_in_elastic`, `ease_in_expo`, `ease_in_out_back`, `ease_in_out_bounce`, `ease_in_out_circ`, `ease_in_out_cubic`, `ease_in_out_elastic`, `ease_in_out_expo`, `ease_in_out_quad`, `ease_in_out_quart`, `ease_in_out_quint`, `ease_in_out_sine`, `ease_in_quad`, `ease_in_quart`, `ease_in_quint`, `ease_in_sine`, `ease_out_back`, `ease_out_bounce`, `ease_out_circ`, `ease_out_cubic`, `ease_out_elastic`, `ease_out_expo`, `ease_out_quad`, `ease_out_quart`, `ease_out_quint`, `ease_out_sine`, `exponential_decay`, `linear`, `lingering`, `running_start`, `rush_from`, `rush_into`, `slow_into`, `smooth`, `smoothererstep`, `smootherstep`, `smoothstep`, `there_and_back`, `there_and_back_with_pause`, `unit_interval`, `wiggle`, `zero` |
| Fonctions | `abs`, `adjacent_n_tuples`, `adjacent_pairs`, `all`, `all_elements_are_instances`, `always`, `always_redraw`, `always_rotate`, `always_shift`, `angle_axis_from_quaternion`, `angle_between_vectors`, `angle_of_vector`, `any`, `average_color`, `bezier`, `bezier_remap`, `binary_search`, `bool`, `CapStyleType`, `cartesian_to_spherical`, `center_of_mass`, `choose`, `clip`, `clockwise_path`, `Color`, `color_gradient`, `color_to_int_rgb`, `color_to_int_rgba`, `color_to_rgb`, `color_to_rgba`, `compass_directions`, `complex`, `complex_func_to_R3_func`, `complex_to_R3`, `concatenate_lists`, `counterclockwise_path`, `cross`, `cross2d`, `cycle_animation`, `DefaultSectionType`, `dict`, `divmod`, `DVIPSNAMES`, `earclip_triangulation`, `enumerate`, `f_always`, `filter`, `find_intersection`, `float`, `get_det_text`, `get_smooth_cubic_bezier_handle_points`, `get_unit_normal`, `get_winding_number`, `hex_to_rgb`, `HSV`, `index_labels`, `int`, `integer_interpolate`, `interpolate`, `interpolate_color`, `inverse_interpolate`, `invert_color`, `is_closed`, `isinstance`, `len`, `line_intersection`, `LineJointType`, `list`, `list_difference_update`, `list_update`, `listify`, `make_even`, `make_even_by_cycling`, `ManimColor`, `map`, `match_interpolate`, `matrix_to_mobject`, `matrix_to_tex_string`, `max`, `mid`, `midpoint`, `min`, `Mobject1D`, `Mobject2D`, `norm_squared`, `normalize`, `not_quite_there`, `override_animate`, `override_animation`, `partial_bezier_points`, `path_along_arc`, `path_along_circles`, `perpendicular_bisector`, `point_lies_on_bezier`, `pow`, `prepare_animation`, `print`, `print_family`, `proportions_along_bezier_curve_for_point`, `quaternion_conjugate`, `quaternion_from_angle_axis`, `quaternion_mult`, `R3_to_complex`, `random_bright_color`, `random_color`, `RandomColorGenerator`, `range`, `register_font`, `regular_vertices`, `remove_list_redundancies`, `remove_nones`, `RESAMPLING_ALGORITHMS`, `resize_array`, `resize_preserving_order`, `resize_with_interpolation`, `reversed`, `rgb_to_color`, `rgb_to_hex`, `rgba_to_color`, `rotate_vector`, `rotation_about_z`, `rotation_matrix`, `rotation_matrix_transpose`, `round`, `shoelace`, `shoelace_direction`, `sigmoid`, `sorted`, `spherical_to_cartesian`, `spiral_path`, `split_bezier`, `squish_rate_func`, `str`, `straight_path`, `stretch_array_to_length`, `subdivide_bezier`, `sum`, `SVGNAMES`, `tempconfig`, `TexFontTemplates`, `TexTemplate`, `TexTemplateLibrary`, `thick_diagonal`, `TikZ`, `tuple`, `tuplify`, `turn_animation_into_updater`, `X11`, `XKCD`, `z_to_vector`, `zip` |
| Méthodes d'un objet | `__add__`, `__contains__`, `__getitem__`, `__iadd__`, `__isub__`, `__len__`, `__sub__`, `add`, `add_background_rectangle`, `add_background_rectangle_to_family_members_with_points`, `add_background_rectangle_to_submobjects`, `add_background_to_entries`, `add_bases`, `add_braces_and_labels`, `add_coordinates`, `add_cubic_bezier_curve`, `add_cubic_bezier_curve_to`, `add_cubic_bezier_curves`, `add_edges`, `add_highlighted_cell`, `add_key_value_pair`, `add_label`, `add_labels`, `add_line_to`, `add_n_more_submobjects`, `add_numbers`, `add_points`, `add_points_as_corners`, `add_quadratic_bezier_curve_to`, `add_smooth_curve_to`, `add_subpath`, `add_ticks`, `add_tip`, `add_title`, `add_to_back`, `add_to_family`, `add_updater`, `add_vertices`, `align_data`, `align_on_border`, `align_points`, `align_to`, `angle_of_tangent`, `append`, `append_points`, `append_vectorized_mobject`, `apply_complex_function`, `apply_function`, `apply_function_to_position`, `apply_function_to_submobject_positions`, `apply_matrix`, `apply_over_attr_arrays`, `apply_points_function_about_point`, `apply_to_family`, `arrange`, `arrange_in_grid`, `arrange_submobjects`, `asign_tip_attr`, `assign_tip_attr`, `auto_zoom`, `become`, `c2p`, `center`, `change_anchor_mode`, `change_bar_values`, `change_brace_label`, `change_label`, `change_layout`, `clear_points`, `clear_updaters`, `close_path`, `complete_p_list`, `consider_points_equals`, `coords_to_point`, `copy`, `couche`, `create`, `create_tip`, `creation_anim`, `divide_horizontally`, `divide_vertically`, `end_animation`, `etiquette`, `fade`, `fade_all_but`, `fade_to`, `family_members_with_points`, `filter_out`, `fit_to_coordinate_system`, `fix_in_frame`, `fix_orientation`, `flip`, `force_direction`, `generate_points`, `generate_target`, `get_all_points`, `get_all_submobjects`, `get_anchors`, `get_anchors_and_handles`, `get_angle`, `get_arc_center`, `get_arc_length`, `get_area`, `get_axes`, `get_axis`, `get_axis_labels`, `get_bar_labels`, `get_bottom`, `get_bottom_braces_and_labels`, `get_boundary_point`, `get_brackets`, `get_cell`, `get_center`, `get_center_of_mass`, `get_col_labels`, `get_color`, `get_colored_background_image`, `get_columns`, `get_coord`, `get_coordinate_labels`, `get_corner`, `get_count`, `get_critical_point`, `get_cubic_bezier_tuples`, `get_cubic_bezier_tuples_from_points`, `get_curve_functions`, `get_curve_functions_with_lengths`, `get_default_coordinate_values`, `get_default_tip_length`, `get_direction`, `get_division_along_dimension`, `get_edge_center`, `get_end`, `get_end_anchors`, `get_entries`, `get_entries_without_labels`, `get_extremum_along_dim`, `get_family`, `get_family_updaters`, `get_fill_color`, `get_fill_colors`, `get_fill_opacities`, `get_fill_opacity`, `get_fill_rgbas`, `get_first_handle`, `get_gradient_start_and_end_points`, `get_graph`, `get_graph_label`, `get_height`, `get_highlighted_cell`, `get_horizontal_division`, `get_horizontal_line`, `get_horizontal_lines`, `get_labels`, `get_last_handle`, `get_last_point`, `get_left`, `get_length`, `get_line_from_axis_to_point`, `get_lines`, `get_lines_to_point`, `get_merged_array`, `get_midpoint`, `get_mob_matrix`, `get_nadir`, `get_normal_vector`, `get_nth_curve_function`, `get_nth_curve_function_with_length`, `get_nth_curve_length`, `get_nth_curve_points`, `get_nudge_updater`, `get_num_curves`, `get_num_points`, `get_number_mobject`, `get_number_mobjects`, `get_origin`, `get_part_by_tex`, `get_parts_by_tex`, `get_pieces`, `get_pixel_array`, `get_point_from_function`, `get_points`, `get_points_defining_boundary`, `get_projection`, `get_riemann_rectangles`, `get_right`, `get_row_labels`, `get_rows`, `get_secant_slope_group`, `get_sheen_direction`, `get_sheen_factor`, `get_side_braces_and_labels`, `get_slope`, `get_start`, `get_start_anchors`, `get_start_and_end`, `get_stroke_color`, `get_stroke_colors`, `get_stroke_opacities`, `get_stroke_opacity`, `get_stroke_rgbas`, `get_stroke_width`, `get_style`, `get_subcurve`, `get_subdivision_braces_and_labels`, `get_subpaths`, `get_T_label`, `get_tex`, `get_tex_string`, `get_text`, `get_text_label`, `get_tick`, `get_tick_marks`, `get_tick_range`, `get_time`, `get_time_based_updaters`, `get_tip`, `get_tips`, `get_top`, `get_top_braces_and_labels`, `get_unit_size`, `get_unit_vector`, `get_unpositioned_tip`, `get_updaters`, `get_value`, `get_vector`, `get_vertex_groups`, `get_vertical_division`, `get_vertical_line`, `get_vertical_lines`, `get_vertical_lines_to_graph`, `get_vertices`, `get_width`, `get_x`, `get_x_axis`, `get_x_axis_label`, `get_x_unit_size`, `get_y`, `get_y_axis`, `get_y_axis_label`, `get_y_unit_size`, `get_z`, `get_z_axis`, `get_z_axis_label`, `get_z_index_reference_point`, `get_zenith`, `has_new_path_started`, `has_no_points`, `has_points`, `has_start_tip`, `has_time_based_updater`, `has_tip`, `i2gc`, `i2gp`, `increment_value`, `index`, `index_of_part`, `index_of_part_by_tex`, `init_points`, `input_to_graph_coords`, `input_to_graph_point`, `insert`, `insert_n_curves`, `interpolate`, `interpolate_color`, `invert`, `is_closed`, `is_off_screen`, `length_over_dim`, `make_jagged`, `make_smooth`, `match_color`, `match_coord`, `match_depth`, `match_dim_size`, `match_height`, `match_points`, `match_style`, `match_updaters`, `match_width`, `match_x`, `match_y`, `match_z`, `measure`, `move_arc_center_to`, `move_to`, `n2p`, `next_to`, `nonempty_submobjects`, `nudge`, `nudge_submobjects`, `null_point_align`, `number_to_point`, `p2c`, `p2n`, `plot`, `plot_antiderivative_graph`, `plot_derivative_graph`, `plot_implicit_curve`, `plot_line_graph`, `plot_parametric_curve`, `plot_polar_graph`, `plot_surface`, `point_at_angle`, `point_from_proportion`, `point_to_coords`, `point_to_number`, `point_to_polar`, `pointify`, `pointwise_become_partial`, `polar_to_point`, `pop_tips`, `position_of`, `position_tip`, `pr2pt`, `prepare_for_nonlinear_transform`, `proportion_from_point`, `pt2pr`, `push_self_into_submobjects`, `put_at_tip`, `put_start_and_end_on`, `put_start_and_end_on_with_projection`, `reduce_across_dimension`, `remove`, `remove_edges`, `remove_updater`, `remove_vertices`, `repeat`, `repeat_submobject`, `replace`, `rescale_to_fit`, `reset_endpoints_based_on_tip`, `reset_normal_vector`, `reset_points`, `restore`, `resume_updating`, `reverse_direction`, `reverse_points`, `rotate`, `rotate_about_number`, `rotate_about_origin`, `rotate_about_zero`, `rotate_sheen_direction`, `round_corners`, `run`, `save_state`, `scale`, `scale_to_fit_depth`, `scale_to_fit_height`, `scale_to_fit_width`, `set`, `set_anchors_and_handles`, `set_angle`, `set_background_stroke`, `set_backstroke`, `set_cap_style`, `set_color`, `set_color_by_gradient`, `set_color_by_t2c`, `set_color_by_tex`, `set_color_by_tex_to_color_map`, `set_color_by_text`, `set_colors_by_radial_gradient`, `set_column_colors`, `set_coord`, `set_direction`, `set_fill`, `set_fill_by_checkerboard`, `set_fill_by_value`, `set_fill_opacity`, `set_glow`, `set_height`, `set_joint_type`, `set_length`, `set_opacity`, `set_opacity_by_tex`, `set_path_arc`, `set_points`, `set_points_as_corners`, `set_points_by_ends`, `set_points_smoothly`, `set_resampling_algorithm`, `set_row_colors`, `set_shade_in_3d`, `set_sheen`, `set_sheen_direction`, `set_start_and_end_attrs`, `set_stroke`, `set_stroke_opacity`, `set_style`, `set_submobject_colors_by_gradient`, `set_submobject_colors_by_radial_gradient`, `set_time`, `set_value`, `set_width`, `set_x`, `set_y`, `set_z`, `set_z_index`, `shift`, `shift_brace`, `shift_onto_screen`, `shuffle`, `shuffle_submobjects`, `slope_of_tangent`, `sort`, `sort_alphabetically`, `sort_submobjects`, `space_out_submobjects`, `speed_of`, `split`, `start`, `start_animation`, `start_new_path`, `start_submobject_movement`, `stop`, `stop_submobject_movement`, `stretch`, `stretch_about_point`, `stretch_to_fit_depth`, `stretch_to_fit_height`, `stretch_to_fit_width`, `submobject_family`, `surround`, `suspend_updating`, `thin_out`, `to_corner`, `to_edge`, `to_original_color`, `underlying_function`, `update`, `update_path`, `value_at` |
| **Pas encore** | `ImageMobjectFromCamera`, `ManimBanner`, `MathTypst`, `Typst` |

| Bibliothèque | Noms reconnus |
|---|---|
| Fonctions de Python | `abs`, `all`, `any`, `bin`, `bool`, `callable`, `chr`, `classmethod`, `complex`, `delattr`, `dict`, `divmod`, `enumerate`, `eval`, `filter`, `float`, `format`, `frozenset`, `getattr`, `hasattr`, `hash`, `hex`, `id`, `input`, `int`, `isinstance`, `issubclass`, `iter`, `len`, `list`, `map`, `max`, `min`, `next`, `object`, `oct`, `open`, `ord`, `pow`, `print`, `property`, `range`, `repr`, `reversed`, `round`, `set`, `setattr`, `slice`, `sorted`, `staticmethod`, `str`, `sum`, `tuple`, `type`, `TypeVar`, `vars`, `zip` |
| `numpy` (`np.…`) | `abs`, `absolute`, `add`, `all`, `allclose`, `amax`, `amin`, `angle`, `any`, `append`, `apply_along_axis`, `arange`, `arccos`, `arccosh`, `arcsin`, `arcsinh`, `arctan`, `arctan2`, `arctanh`, `argmax`, `argmin`, `argsort`, `argwhere`, `around`, `array`, `array_equal`, `array_split`, `asarray`, `atleast_1d`, `average`, `bincount`, `blackman`, `bool_`, `broadcast_to`, `c_`, `cbrt`, `ceil`, `clip`, `column_stack`, `complex128`, `complex64`, `concat`, `concatenate`, `conj`, `conjugate`, `convolve`, `copy`, `copysign`, `corrcoef`, `cos`, `cosh`, `count_nonzero`, `cov`, `cross`, `cumprod`, `cumsum`, `deg2rad`, `degrees`, `delete`, `diag`, `diff`, `digitize`, `divide`, `dot`, `einsum`, `empty`, `empty_like`, `equal`, `errstate`, `exp`, `exp2`, `expand_dims`, `expm1`, `eye`, `fabs`, `flatnonzero`, `flip`, `float16`, `float32`, `float64`, `floating`, `floor`, `floor_divide`, `fmax`, `fmin`, `fmod`, `fromfunction`, `fromiter`, `full`, `full_like`, `gcd`, `geomspace`, `gradient`, `greater`, `greater_equal`, `hamming`, `hanning`, `heaviside`, `histogram`, `hsplit`, `hstack`, `hypot`, `i0`, `identity`, `imag`, `indices`, `inner`, `insert`, `int16`, `int32`, `int64`, `int8`, `integer`, `interp`, `intersect1d`, `isclose`, `isfinite`, `isin`, `isinf`, `isnan`, `isscalar`, `ix_`, `kron`, `lcm`, `less`, `less_equal`, `lexsort`, `linspace`, `log`, `log10`, `log1p`, `log2`, `logaddexp`, `logical_and`, `logical_not`, `logical_or`, `logical_xor`, `logspace`, `matmul`, `max`, `maximum`, `mean`, `median`, `meshgrid`, `mgrid`, `min`, `minimum`, `mod`, `moveaxis`, `multiply`, `nan_to_num`, `nanmax`, `nanmin`, `nansum`, `ndarray`, `ndenumerate`, `ndim`, `ndindex`, `nonzero`, `not_equal`, `ogrid`, `ones`, `ones_like`, `outer`, `pad`, `percentile`, `piecewise`, `poly1d`, `polyadd`, `polyder`, `polyfit`, `polyint`, `polymul`, `polyval`, `power`, `printoptions`, `prod`, `ptp`, `quantile`, `r_`, `rad2deg`, `radians`, `ravel`, `real`, `reciprocal`, `remainder`, `repeat`, `reshape`, `rint`, `roll`, `roots`, `round`, `searchsorted`, `set_printoptions`, `setdiff1d`, `seterr`, `setxor1d`, `shape`, `sign`, `sin`, `sinc`, `sinh`, `size`, `sort`, `split`, `sqrt`, `square`, `squeeze`, `stack`, `std`, `subtract`, `sum`, `swapaxes`, `take_along_axis`, `tan`, `tanh`, `tile`, `trace`, `transpose`, `trapezoid`, `trapz`, `tril`, `triu`, `true_divide`, `trunc`, `uint16`, `uint32`, `uint8`, `union1d`, `unique`, `unravel_index`, `unwrap`, `var`, `vdot`, `vecdot`, `vectorize`, `vsplit`, `vstack`, `where`, `zeros`, `zeros_like` |
| Méthodes d'un tableau | `all`, `any`, `argmax`, `argmin`, `argsort`, `astype`, `clip`, `conj`, `conjugate`, `copy`, `cumprod`, `cumsum`, `dot`, `fill`, `flatten`, `item`, `max`, `mean`, `min`, `nonzero`, `prod`, `ptp`, `ravel`, `repeat`, `reshape`, `resize`, `round`, `searchsorted`, `sort`, `squeeze`, `std`, `sum`, `swapaxes`, `tobytes`, `tolist`, `trace`, `transpose`, `var`, `view` |
| `np.linalg` | `det`, `eig`, `eigh`, `eigvals`, `eigvalsh`, `inv`, `lstsq`, `matrix_power`, `matrix_rank`, `norm`, `pinv`, `qr`, `solve`, `svd` |
| `np.fft` | `fft`, `fftfreq`, `fftshift`, `ifft`, `irfft`, `rfft`, `rfftfreq` |
| `np.random` | `binomial`, `choice`, `default_rng`, `exponential`, `integers`, `lognormal`, `multivariate_normal`, `normal`, `permutation`, `permuted`, `poisson`, `rand`, `randint`, `randn`, `random`, `random_integers`, `random_sample`, `RandomState`, `ranf`, `rayleigh`, `sample`, `seed`, `shuffle`, `standard_exponential`, `standard_normal`, `triangular`, `uniform` |
| `random` | `betavariate`, `choice`, `choices`, `expovariate`, `gauss`, `getrandbits`, `normalvariate`, `randint`, `Random`, `random`, `randrange`, `sample`, `seed`, `shuffle`, `triangular`, `uniform` |
| `math` | `acos`, `acosh`, `asin`, `asinh`, `atan`, `atan2`, `atanh`, `cbrt`, `ceil`, `comb`, `copysign`, `cos`, `cosh`, `degrees`, `dist`, `erf`, `erfc`, `exp`, `exp2`, `expm1`, `fabs`, `factorial`, `floor`, `fmod`, `fsum`, `gamma`, `gcd`, `hypot`, `isclose`, `isfinite`, `isinf`, `isnan`, `isqrt`, `lcm`, `lgamma`, `log`, `log10`, `log1p`, `log2`, `modf`, `perm`, `phase`, `polar`, `pow`, `prod`, `radians`, `rect`, `sin`, `sinh`, `sqrt`, `sumprod`, `tan`, `tanh`, `trunc` |
| `statistics` | `fmean`, `mean`, `median`, `mode`, `pstdev`, `pvariance`, `stdev`, `variance` |
| `itertools` | `accumulate`, `batched`, `chain`, `combinations`, `combinations_with_replacement`, `compress`, `count`, `cycle`, `dropwhile`, `filterfalse`, `groupby`, `islice`, `pairwise`, `permutations`, `product`, `repeat`, `starmap`, `takewhile`, `tee`, `zip_longest` |
| `functools` | `cache`, `cached_property`, `cmp_to_key`, `lru_cache`, `partial`, `reduce`, `total_ordering`, `wraps` |
| `collections` | `Counter`, `defaultdict`, `deque`, `namedtuple`, `OrderedDict` |
| `dataclasses` | `asdict`, `astuple`, `dataclass`, `field`, `fields`, `replace` |
| `operator` | `add`, `and_`, `attrgetter`, `eq`, `floordiv`, `ge`, `gt`, `itemgetter`, `le`, `lt`, `matmul`, `methodcaller`, `mod`, `mul`, `ne`, `neg`, `not_`, `or_`, `pow`, `sub`, `truediv`, `xor` |
| `copy`, `heapq`, `bisect`, `contextlib`, `colorsys`, `enum`, `time` | `abstractmethod`, `auto`, `bisect`, `bisect_left`, `bisect_right`, `contextmanager`, `copy`, `deepcopy`, `heapify`, `heappop`, `heappush`, `hls_to_rgb`, `hsv_to_rgb`, `insort`, `monotonic`, `nlargest`, `nsmallest`, `nullcontext`, `perf_counter`, `rgb_to_hsv`, `setrecursionlimit`, `sleep`, `time`, `unique` |
| `textwrap` | `dedent`, `fill`, `indent`, `shorten`, `wrap` |
| `datetime` | `date`, `timedelta` |

<!-- reference:fin -->
