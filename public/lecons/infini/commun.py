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


def secteur(c, r, a, b, couleur=OR, clair=0.9):
    """Un angle plein, de sommet c, de la direction a à la direction b (en degrés)."""
    n = 24
    return plein([c] + [polaire(r, a + (b - a) * i / n, c) for i in range(n + 1)], couleur, clair)


def direction(c, q):
    return float(np.arctan2(q[1] - c[1], q[0] - c[0])) / D


def carreau(P, couleur, clair=1.0):
    """Une face plane de l'espace, à trois ou quatre coins."""
    a, b, c = P[0], P[1], P[2]
    d = P[3] if len(P) > 3 else c

    def f(u, v):
        return (a * (1 - u) + b * u) * (1 - v) + (d * (1 - u) + c * u) * v
    return Surface(f, u_range=[0, 1], v_range=[0, 1], lisse=True, resolution=(1, 1), fill_color=couleur, fill_opacity=clair, stroke_opacity=0, contour=0)


def nappe(f, u, v, couleur, clair=1.0, res=(24, 48)):
    return Surface(f, u_range=u, v_range=v, lisse=True, resolution=res, fill_color=couleur, fill_opacity=clair, stroke_opacity=0, contour=0)


def lettre(texte, taille, couleur, ici):
    return MathTex(texte, font_size=taille, color=couleur).move_to(ici).fix_orientation().couche("texte")


def jeton(n, ici, couleur=IVOIRE, r=0.27):
    """Un nombre dans une pastille ronde."""
    return VGroup(Dot(ici, radius=r, color=couleur).couche("point"), MathTex(str(n), font_size=34, color=NUIT).move_to(ici).couche("texte"))
