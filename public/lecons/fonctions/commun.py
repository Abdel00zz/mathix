from manim import *

# Le lecteur écrit True ici quand l'écran est plus haut que large : la scène se recompose, la durée ne change pas.
HAUT = False
# Et ici la largeur de l'image, en unités : elle suit la forme de l'écran, d'un bord à l'autre.
LARGE = 12.8
config.frame_width = 8.0 if HAUT else LARGE
config.frame_height = 8.6 if HAUT else 7.2
TOUT = 0.8 if HAUT else 1.0

CIEL = "#4FA9E3"
OR = "#FFD075"
CORAIL = "#FF8069"
IVOIRE = "#FFF6E2"
NUIT = "#0B1739"
VIOLET = "#A78BFA"
SOL = "#24407E"
DOUX = rate_functions.ease_in_out_sine
D = DEGREES


def p(x, y, z=0.0):
    return np.array([x, y, z])


def polaire(r, a, c=ORIGIN):
    """Le point à la distance r de c, dans la direction a (en degrés)."""
    return c + r * p(np.cos(a * D), np.sin(a * D))


def unite(v):
    return v / np.linalg.norm(v)


def plein(P, couleur, clair=1.0, trait=None, e=0.0):
    """Un polygone plein."""
    return VMobject(fill_color=couleur, fill_opacity=clair, stroke_color=trait or couleur, stroke_width=e).set_points_as_corners([*P, P[0]])


def fil(P, couleur=IVOIRE, e=4.0, clair=1.0):
    """Une ligne brisée."""
    return VMobject(stroke_color=couleur, stroke_width=e, stroke_opacity=clair, fill_opacity=0).set_points_as_corners(list(P))


def nappe(f, u, v, couleur, clair=1.0, res=(24, 48)):
    return Surface(f, u_range=u, v_range=v, lisse=True, resolution=res, fill_color=couleur, fill_opacity=clair, stroke_opacity=0, contour=0)


def lettre(texte, taille, couleur, ici):
    return MathTex(texte, font_size=taille, color=couleur).move_to(ici).fix_orientation().couche("texte")


def trace(f, a, b, ou, couleur=OR, e=5.0, clair=1.0, n=160):
    """La courbe de f entre a et b ; `ou(x, y)` donne la place d'un point."""
    return fil([ou(x, f(x)) for x in np.linspace(a, b, n)], couleur, e, clair)


def aire(f, g, a, b, ou, couleur, clair=0.55, n=120):
    """La bande entre les courbes de f et de g."""
    X = np.linspace(a, b, n)
    return plein([ou(x, f(x)) for x in X] + [ou(x, g(x)) for x in X[::-1]], couleur, clair).couche("aire")


def fleche(a, b, couleur, e=7):
    """Une pointe effilée, dont le bout est exactement en b ; le trait s'arrête dans son creux."""
    n = np.linalg.norm(b - a)
    if n < 0.02:
        return VGroup()
    l, u = min(0.3, 0.5 * n), (b - a) / n
    v = np.cross(OUT, u) if abs(u[2]) < 0.9 else RIGHT
    v = v / np.linalg.norm(v)
    return VGroup(Line(a, b - 0.84 * l * u, color=couleur, stroke_width=e), VMobject(fill_color=couleur, fill_opacity=1, stroke_width=0).set_points_as_corners([b, b - l * u + 0.4 * l * v, b - 0.76 * l * u, b - l * u - 0.4 * l * v, b]))
