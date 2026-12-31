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
- [Un rendu soigné](#un-rendu-soigné)
- [Dans une fiche](#dans-une-fiche)
- [Ce qui change par rapport à Manim](#ce-qui-change-par-rapport-à-manim)
- [Ce que le moteur lit de Python](#ce-que-le-moteur-lit-de-python)
- [Mélanger avec TikZ](#mélanger-avec-tikz)
- [Une scène rapide](#une-scène-rapide)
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

Le calcul et la justification vont dans la phrase, pas dans l'image. L'image montre l'expérience.

La scène [paires.py](../../engines/tikz/scenes/paires.py) est un bon modèle : les quinze paires se forment, se
rangent par couleur, puis le calcul se lit sur les objets eux-mêmes.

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

**Hors ligne.** Le moteur (1,3 Mo, 0,5 Mo compressé) se charge seulement si la fiche contient une scène. `npm run build` l'ajoute au paquet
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
| Hasard | Les tirages (`random`, `np.random`) sont les mêmes à chaque lecture. |
| Suiveurs | Un suiveur avec `dt` est calculé à 60 pas par seconde, depuis le début du mouvement. Les autres voient toujours la dernière place de ce qu'ils suivent, quel que soit l'ordre d'entrée dans la scène. |
| Plusieurs scènes | Dans un fichier, la dernière est jouée ; un avis le rappelle. |
| Fichiers | Une scène n'en lit aucun. `SVGMobject` reçoit le texte du dessin (`"<svg …>…</svg>"`), `ImageMobject` un tableau de pixels, `Code` le texte du programme (`code_string`). |
| Grille | En thème clair, `NumberPlane` prend la grille des figures de fiche : une ligne fine par unité, une plus pâle à mi-chemin. Un `background_line_style` qui donne une teinte la rend pleine, et les lignes pâles en prennent la moitié, comme dans Manim. |
| Nombres d'axe | Dessinés après les deux axes, avec un liseré de la couleur du fond : ni la grille ni l'autre axe ne les barrent. |
| Pointes | Dans une scène de l'espace, une pointe plate pivote autour de sa flèche pour montrer sa face. |
| Matrices | Les crochets gardent un trait égal, quelle que soit la hauteur. |
| Son | Pas pris en charge. |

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
réglages de finition (`joint_type`, `cap_style`, `use_smoothing`…) sont acceptés sans effet : la liste est `SANS_EFFET`, dans
[catalogue.rs](../../engines/rust/manim_engine/src/objets/catalogue.rs).

## Ce que le moteur lit de Python

- **Oui.** Nombres, complexes, textes et `f"…"`, listes, dictionnaires, tranches, compréhensions ; `if`, `for`, `while` ; fonctions,
  `lambda`, `*args`, `**kwargs`, `nonlocal` ; classes, héritage, `super()`, `@property`, `@staticmethod` ; l'essentiel de `math`,
  `numpy` et `random`, une partie d'`itertools`, et l'essentiel de `sympy` et de `scipy` ([voir ci-dessous](#calculer-avec-sympy-et-scipy)).
- **Non.** `try`, `with`, `yield`, `raise`, `assert`, `async`, et tout autre `import`. Une scène ne lit aucun fichier et n'accède pas
  au réseau.
- Une boucle sans fin s'arrête avec un message.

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
| Repères et graphes | `ArrowVectorField`, `Axes`, `BarChart`, `ComplexPlane`, `DiGraph`, `FunctionGraph`, `Graph`, `ImplicitFunction`, `LogBase`, `NumberLine`, `NumberPlane`, `ParametricFunction`, `PolarPlane`, `SampleSpace`, `StreamLines`, `UnitInterval`, `VectorField` |
| Espace | `Arrow3D`, `Cone`, `ConvexHull3D`, `Cube`, `Cylinder`, `Dodecahedron`, `Dot3D`, `Icosahedron`, `Line3D`, `Octahedron`, `Polyhedron`, `Prism`, `Sphere`, `Surface`, `Tetrahedron`, `ThreeDAxes`, `ThreeDVMobject`, `Torus` |
| Animations | `Add`, `AddTextLetterByLetter`, `AddTextWordByWord`, `Animation`, `AnimationGroup`, `ApplyComplexFunction`, `ApplyFunction`, `ApplyMatrix`, `ApplyMethod`, `ApplyPointwiseFunction`, `ApplyPointwiseFunctionToCenter`, `ApplyWave`, `Blink`, `Broadcast`, `ChangeDecimalToValue`, `ChangeSpeed`, `ChangingDecimal`, `Circumscribe`, `ClockwiseTransform`, `ComplexHomotopy`, `CounterclockwiseTransform`, `Create`, `CyclicReplace`, `DrawBorderThenFill`, `FadeIn`, `FadeOut`, `FadeToColor`, `FadeTransform`, `FadeTransformPieces`, `Flash`, `FlashAround`, `FocusOn`, `GrowArrow`, `GrowFromCenter`, `GrowFromEdge`, `GrowFromPoint`, `Homotopy`, `Indicate`, `LaggedStart`, `LaggedStartMap`, `MaintainPositionRelativeTo`, `MoveAlongPath`, `MoveToTarget`, `PhaseFlow`, `RemoveTextLetterByLetter`, `ReplacementTransform`, `Restore`, `Rotate`, `Rotating`, `ScaleInPlace`, `ShowCreation`, `ShowIncreasingSubsets`, `ShowPartial`, `ShowPassingFlash`, `ShowPassingFlashWithThinningStrokeWidth`, `ShowSubmobjectsOneByOne`, `ShrinkToCenter`, `SmoothedVectorizedHomotopy`, `SpinInFromNothing`, `SpiralIn`, `Succession`, `Swap`, `Transform`, `TransformAnimations`, `TransformFromCopy`, `TransformMatchingShapes`, `TransformMatchingTex`, `TypeWithCursor`, `Uncreate`, `UntypeWithCursor`, `Unwrite`, `UpdateFromAlphaFunc`, `UpdateFromFunc`, `VShowPassingFlash`, `Wait`, `Wiggle`, `Write` |
| Allures (`rate_func`) | `double_smooth`, `ease_in_back`, `ease_in_bounce`, `ease_in_circ`, `ease_in_cubic`, `ease_in_elastic`, `ease_in_expo`, `ease_in_out_back`, `ease_in_out_bounce`, `ease_in_out_circ`, `ease_in_out_cubic`, `ease_in_out_elastic`, `ease_in_out_expo`, `ease_in_out_quad`, `ease_in_out_quart`, `ease_in_out_quint`, `ease_in_out_sine`, `ease_in_quad`, `ease_in_quart`, `ease_in_quint`, `ease_in_sine`, `ease_out_back`, `ease_out_bounce`, `ease_out_circ`, `ease_out_cubic`, `ease_out_elastic`, `ease_out_expo`, `ease_out_quad`, `ease_out_quart`, `ease_out_quint`, `ease_out_sine`, `exponential_decay`, `linear`, `lingering`, `running_start`, `rush_from`, `rush_into`, `slow_into`, `smooth`, `smoothererstep`, `smootherstep`, `smoothstep`, `there_and_back`, `there_and_back_with_pause`, `unit_interval`, `wiggle`, `zero` |
| Fonctions | `abs`, `all`, `always_redraw`, `always_rotate`, `always_shift`, `angle_between_vectors`, `angle_of_vector`, `any`, `bool`, `center_of_mass`, `Color`, `color_gradient`, `complex`, `dict`, `divmod`, `enumerate`, `filter`, `float`, `hex_to_rgb`, `int`, `interpolate`, `interpolate_color`, `inverse_interpolate`, `isinstance`, `len`, `line_intersection`, `list`, `ManimColor`, `map`, `max`, `midpoint`, `min`, `normalize`, `not_quite_there`, `pow`, `print`, `range`, `reversed`, `rgb_to_color`, `rotate_vector`, `round`, `sorted`, `squish_rate_func`, `str`, `sum`, `TikZ`, `tuple`, `zip` |
| Méthodes d'un objet | `add`, `add_background_rectangle`, `add_background_rectangle_to_submobjects`, `add_coordinates`, `add_cubic_bezier_curve_to`, `add_highlighted_cell`, `add_labels`, `add_line_to`, `add_numbers`, `add_points`, `add_points_as_corners`, `add_quadratic_bezier_curve_to`, `add_smooth_curve_to`, `add_tip`, `add_to_back`, `add_to_family`, `add_updater`, `align_on_border`, `align_to`, `angle_of_tangent`, `append`, `append_points`, `append_vectorized_mobject`, `apply_complex_function`, `apply_function`, `apply_function_to_position`, `apply_matrix`, `apply_over_attr_arrays`, `arrange`, `arrange_in_grid`, `arrange_submobjects`, `auto_zoom`, `become`, `c2p`, `center`, `change_bar_values`, `change_label`, `change_layout`, `clear_points`, `clear_updaters`, `close_path`, `coords_to_point`, `copy`, `create`, `divide_horizontally`, `divide_vertically`, `end_animation`, `fade`, `fade_all_but`, `fade_to`, `family_members_with_points`, `filter_out`, `fix_in_frame`, `fix_orientation`, `flip`, `generate_target`, `get_all_points`, `get_anchors`, `get_angle`, `get_arc_center`, `get_area`, `get_axes`, `get_axis`, `get_axis_labels`, `get_bar_labels`, `get_bottom`, `get_boundary_point`, `get_brackets`, `get_cell`, `get_center`, `get_center_of_mass`, `get_col_labels`, `get_color`, `get_columns`, `get_coord`, `get_corner`, `get_critical_point`, `get_direction`, `get_edge_center`, `get_end`, `get_entries`, `get_entries_without_labels`, `get_family`, `get_fill_color`, `get_fill_opacity`, `get_graph`, `get_graph_label`, `get_height`, `get_highlighted_cell`, `get_horizontal_line`, `get_horizontal_lines`, `get_labels`, `get_left`, `get_length`, `get_line_from_axis_to_point`, `get_lines_to_point`, `get_midpoint`, `get_mob_matrix`, `get_nadir`, `get_nudge_updater`, `get_num_points`, `get_number_mobject`, `get_origin`, `get_part_by_tex`, `get_parts_by_tex`, `get_point_from_function`, `get_points`, `get_projection`, `get_riemann_rectangles`, `get_right`, `get_row_labels`, `get_rows`, `get_secant_slope_group`, `get_slope`, `get_start`, `get_start_and_end`, `get_stroke_color`, `get_stroke_opacity`, `get_stroke_width`, `get_subcurve`, `get_T_label`, `get_tex`, `get_tex_string`, `get_text`, `get_text_label`, `get_tip`, `get_tips`, `get_top`, `get_unit_size`, `get_unit_vector`, `get_updaters`, `get_value`, `get_vector`, `get_vertical_line`, `get_vertical_lines`, `get_vertices`, `get_width`, `get_x`, `get_x_axis`, `get_x_axis_label`, `get_x_unit_size`, `get_y`, `get_y_axis`, `get_y_axis_label`, `get_y_unit_size`, `get_z`, `get_z_axis_label`, `get_zenith`, `has_time_based_updater`, `has_tip`, `i2gc`, `i2gp`, `increment_value`, `index`, `index_of_part`, `index_of_part_by_tex`, `init_points`, `input_to_graph_coords`, `input_to_graph_point`, `insert_n_curves`, `invert`, `make_jagged`, `make_smooth`, `match_color`, `match_coord`, `match_height`, `match_points`, `match_style`, `match_width`, `match_x`, `match_y`, `match_z`, `move_to`, `n2p`, `next_to`, `nudge`, `number_to_point`, `p2c`, `p2n`, `plot`, `plot_antiderivative_graph`, `plot_derivative_graph`, `plot_implicit_curve`, `plot_line_graph`, `plot_parametric_curve`, `plot_polar_graph`, `point_at_angle`, `point_from_proportion`, `point_to_coords`, `point_to_number`, `pointwise_become_partial`, `polar_to_point`, `pr2pt`, `prepare_for_nonlinear_transform`, `proportion_from_point`, `put_at_tip`, `put_start_and_end_on`, `put_start_and_end_on_with_projection`, `remove`, `remove_updater`, `replace`, `rescale_to_fit`, `reset_points`, `restore`, `resume_updating`, `reverse_direction`, `reverse_points`, `rotate`, `rotate_about_origin`, `round_corners`, `save_state`, `scale`, `scale_to_fit_height`, `scale_to_fit_width`, `set`, `set_angle`, `set_background_stroke`, `set_backstroke`, `set_color`, `set_color_by_gradient`, `set_color_by_t2c`, `set_color_by_tex`, `set_color_by_tex_to_color_map`, `set_colors_by_radial_gradient`, `set_column_colors`, `set_coord`, `set_fill`, `set_fill_by_checkerboard`, `set_fill_by_value`, `set_fill_opacity`, `set_glow`, `set_height`, `set_length`, `set_opacity`, `set_points`, `set_points_as_corners`, `set_points_smoothly`, `set_row_colors`, `set_shade_in_3d`, `set_sheen`, `set_sheen_direction`, `set_stroke`, `set_stroke_opacity`, `set_style`, `set_submobject_colors_by_gradient`, `set_value`, `set_width`, `set_x`, `set_y`, `set_z`, `set_z_index`, `shift`, `shift_onto_screen`, `shuffle`, `shuffle_submobjects`, `slope_of_tangent`, `sort`, `sort_submobjects`, `space_out_submobjects`, `split`, `start_animation`, `start_new_path`, `start_submobject_movement`, `stop_submobject_movement`, `stretch`, `stretch_to_fit_height`, `stretch_to_fit_width`, `submobject_family`, `surround`, `suspend_updating`, `thin_out`, `to_corner`, `to_edge`, `underlying_function`, `update` |
| **Pas encore** | `ImageMobjectFromCamera`, `ManimBanner`, `MathTypst`, `Typst` |

<!-- reference:fin -->
