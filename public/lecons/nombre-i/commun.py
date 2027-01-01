from manim import *

# Le lecteur écrit True ici quand l'écran est plus haut que large : la scène se recompose, la durée ne change pas.
HAUT = False
# Et ici la largeur de l'image, en unités : elle suit la forme de l'écran, d'un bord à l'autre.
LARGE = 12.8
config.frame_width = 8.0 if HAUT else LARGE
config.frame_height = 8.6 if HAUT else 7.2
BORD = config.frame_width / 2 + 0.2

IVOIRE = "#FFF6E2"
GRIS = "#94AACC"
PALE = "#B4C4DC"
OR = "#FFCA5C"
CORAIL = "#FF866D"
CIEL = "#75DDFF"
MAUVE = "#CBB4FF"
DOUX = rate_functions.ease_in_out_sine


def p(x, y):
    return np.array([x, y, 0.0])


def ou(large, haut):
    """La place d'un texte : `large` sur un écran couché, `haut` sur un téléphone tenu debout."""
    return p(*(haut if HAUT else large))


def lettre(texte, taille, couleur, x, y):
    return MathTex(texte, font_size=taille, color=couleur).move_to(p(x, y))


def ecrit(texte, taille, couleur, ici):
    return MathTex(texte, font_size=taille, color=couleur).move_to(ici)


def etoile(a, couleur, r=0.12):
    return Dot(a, radius=r, color=couleur).set_glow(0.32, 0.6)


def rayon(a, b, couleur, w=6):
    """Une flèche de a vers b, à la pointe fine."""
    d = b - a
    n = np.linalg.norm(d)
    if n < 0.05:
        return Dot(a, radius=0.05, color=couleur)
    u = d / n
    v = np.array([-u[1], u[0], 0.0])
    pointe = Polygon(b, b - 0.30 * u + 0.12 * v, b - 0.30 * u - 0.12 * v, color=couleur, stroke_width=0, fill_opacity=1)
    return VGroup(Line(a, b - 0.24 * u, color=couleur, stroke_width=w), pointe)


def nb(x):
    """Un nombre à la française, une décimale au plus."""
    s = f"{x:.1f}".removesuffix(".0")
    return "0" if s == "-0" else s.replace(".", "{,}")


def onde(a, couleur):
    return Circle(radius=0.2, color=couleur, stroke_width=4).move_to(a)


# ---------- le plan complexe (scènes 3 et 5) ----------
C = 0.95
O = p(0, -0.1)


def place(a, b=0):
    return O + C * p(a, b)


def grille(opacite=0.26, a=7, b=5):
    g = VGroup()
    for n in range(-a, a + 1):
        g.add(Line(place(n, -b), place(n, b), color=GRIS, stroke_width=2))
    for n in range(-b, b + 1):
        g.add(Line(place(-a, n), place(a, n), color=GRIS, stroke_width=2))
    return g.set_stroke(opacity=opacite)


def axes_du_plan():
    return VGroup(Line(p(-6.6, O[1]), p(6.6, O[1]), color=GRIS, stroke_width=3), Line(p(0, -4.4), p(0, 4.4), color=GRIS, stroke_width=3))
