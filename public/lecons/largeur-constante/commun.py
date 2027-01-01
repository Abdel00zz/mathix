from manim import *

# Le lecteur écrit True ici quand l'écran est plus haut que large : la scène se recompose, la durée ne change pas.
HAUT = False
# Et ici la largeur de l'image, en unités : elle suit la forme de l'écran, d'un bord à l'autre.
LARGE = 12.8
config.frame_width = 8.0 if HAUT else LARGE
config.frame_height = 8.6 if HAUT else 7.2
BORD = config.frame_width / 2 + 0.2

# Une convention pour les cinq chapitres. Le contour est bleu, la mesure
# ou le point suivi est doré. Les constructions restent au second plan.
CIEL = "#79DAF5"
OR = "#FFD075"
IVOIRE = "#FFF6E2"
GRIS = "#A3B5D0"
CONTOUR = 4.6
APPUI = 3.0
MESURE = 3.8
DOUX = rate_functions.ease_in_out_sine


def p(x, y):
    return np.array([x, y, 0.0])


def vers(angle):
    return p(np.cos(angle), np.sin(angle))


def lettre(texte, taille, couleur, ici):
    return MathTex(texte, font_size=taille, color=couleur).move_to(ici).couche("texte")


def etoile(a, couleur, r=0.12):
    return Dot(a, radius=r, color=couleur).set_glow(0.24, 0.46).couche("devant")


def ecart(angle, pas):
    """L'angle qui sépare une direction du sommet le plus proche ; un sommet est en haut."""
    return (angle - PI / 2 + pas / 2) % pas - pas / 2


def appui(angle, a, n=3):
    """La distance du centre à la droite qui touche la figure dans cette direction. La figure a `n` sommets et la largeur `a`."""
    if n == 0:
        return a / 2
    r = a / (2 * np.cos(PI / (2 * n)))
    d = ecart(angle, TAU / n)
    if abs(d) <= PI / (2 * n):
        return r * np.cos(d)
    return a - r * np.cos(ecart(angle + PI, TAU / n))


def sommets(a, n=3, centre=None, tour=0.0):
    r = a / (2 * np.cos(PI / (2 * n)))
    c = p(0, 0) if centre is None else centre
    return [c + r * vers(PI / 2 + tour + k * TAU / n) for k in range(n)]


def figure(a, couleur, n=3, centre=None, tour=0.0, plein=0.13, w=CONTOUR):
    """Une figure de largeur constante `a` : un disque pour n = 0, sinon n arcs, chacun centré au sommet d'en face."""
    c = p(0, 0) if centre is None else centre
    if n == 0:
        f = Circle(radius=a / 2, color=couleur).move_to(c)
    else:
        f = ArcPolygon(*sommets(a, n, c, tour), angle=PI / n, color=couleur)
    return f.set_stroke(couleur, w).set_fill(couleur, plein)


def carre(c, couleur, centre=None, tour=0.0, plein=0.13, w=CONTOUR):
    q = p(0, 0) if centre is None else centre
    r = c / np.sqrt(2)
    return Polygon(*[q + r * vers(PI / 4 + tour + k * PI / 2) for k in range(4)], color=couleur).set_stroke(couleur, w).set_fill(couleur, plein)


def appui_carre(angle, c):
    return c / np.sqrt(2) * np.cos((angle + PI / 4 + PI / 4) % (PI / 2) - PI / 4)


def etau(centre, angle, haut, bas, long=2.7, couleur=IVOIRE):
    """Deux droites parallèles qui serrent une figure, et la distance qui les sépare."""
    u, v = vers(angle), vers(angle + PI / 2)
    a, b = centre + haut * u, centre - bas * u
    cote = (long - 0.25) * v
    return VGroup(Line(a - long * v, a + long * v, color=couleur, stroke_width=APPUI), Line(b - long * v, b + long * v, color=couleur, stroke_width=APPUI),
                  DoubleArrow(b + cote, a + cote, buff=0, color=OR, stroke_width=MESURE, tip_length=0.19))
