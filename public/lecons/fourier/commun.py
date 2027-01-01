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


def helice(pas, r, f, tour, long, x, couleur=OR, e=0.055, n=200):
    """Le fil tracé par un point qui tourne : il finit en x, après `tour` tours, et garde les `long` dernières secondes."""
    w = TAU * f

    def corps(s, v):
        a = TAU * tour + w * s
        c, q, g, h = np.cos(a), np.sin(a), np.cos(v), np.sin(v)
        L = np.sqrt(pas * pas + r * r * w * w)
        return np.array([x + pas * s - e * h * r * w / L, r * c + e * (g * c - h * pas * q / L), r * q + e * (g * q + h * pas * c / L)])
    return nappe(corps, [-max(long, 0.002), 0], [0, TAU], couleur, 1.0, (n, 10))


def roues(rayons, vitesses, t, c):
    """Les centres des roues posées l'une au bord de l'autre, puis la plume, à l'instant t (un tour par unité de temps)."""
    P = [c]
    for r, v in zip(rayons, vitesses):
        P.append(P[-1] + r * p(np.cos(TAU * v * t), np.sin(TAU * v * t)))
    return P


def cercle(c, r, couleur, e=2.6, clair=0.75):
    return Circle(radius=max(r, 0.001), color=couleur, stroke_width=e, stroke_opacity=clair).move_to(c)
