from manim import *

# Le lecteur écrit True ici quand l'écran est plus haut que large : la scène se recompose, la durée ne change pas.
HAUT = False
# Et ici la largeur de l'image, en unités : elle suit la forme de l'écran, d'un bord à l'autre.
LARGE = 12.8
config.frame_width = 8.0 if HAUT else LARGE
config.frame_height = 8.6 if HAUT else 7.2
TOUT = 0.8 if HAUT else 1.0

# Le papier est bleu d'un côté, ivoire de l'autre : on voit tout de suite ce qui est retourné.
RECTO = "#4FA9E3"
VERSO = "#FFF0D6"
OR = "#FFD075"
CORAIL = "#FF8E78"
IVOIRE = "#FFF6E2"
NUIT = "#123161"
DOUX = rate_functions.ease_in_out_sine
PLAT = PI - 0.006  # un pli refermé : un cheveu avant le demi-tour, pour que les couches ne se touchent pas


def p(x, y, z=0.0):
    return np.array([x, y, z])


def ou(large, haut):
    return haut if HAUT else large


# ---------- le papier ----------
def facette(P, recto=RECTO, verso=VERSO, bord=0):
    """Un morceau de feuille, plat, de trois à huit coins. Chaque côté a sa couleur."""
    P = [np.array(q, dtype=float) for q in P]
    g = VGroup()
    for i in range(1, len(P) - 1, 2):
        a, b, c = P[0], P[i], P[i + 1]
        d = P[i + 2] if i + 2 < len(P) else c

        def f(u, v, a=a, b=b, c=c, d=d):
            return (a * (1 - u) + b * u) * (1 - v) + (d * (1 - u) + c * u) * v
        g.add(Surface(f, u_range=[0, 1], v_range=[0, 1], lisse=True, resolution=(1, 1), fill_color=recto, verso=verso, stroke_opacity=0, contour=bord))
    return g


def coupe(P, A, n):
    """La partie du polygone P du côté où n regarde, à partir de la droite qui passe par A."""
    d = [float(np.dot(q - A, n)) for q in P]
    l = []
    for i in range(len(P)):
        j = (i + 1) % len(P)
        if d[i] >= -1e-9:
            l.append(P[i])
        if (d[i] > 1e-9 and d[j] < -1e-9) or (d[i] < -1e-9 and d[j] > 1e-9):
            l.append(P[i] + (P[j] - P[i]) * (d[i] / (d[i] - d[j])))
    return l


def tourne(q, A, B, a):
    """Le point q après une rotation d'angle a autour de la droite (AB)."""
    u = (B - A) / np.linalg.norm(B - A)
    v = np.array(q, dtype=float) - A
    return A + v * np.cos(a) + np.cross(u, v) * np.sin(a) + u * np.dot(u, v) * (1 - np.cos(a))


def pliee(P, A, B, a):
    """La feuille P pliée le long de (AB) : la partie à gauche de A vers B se soulève et se rabat, d'un angle a."""
    n = np.array([A[1] - B[1], B[0] - A[0], 0.0])
    return VGroup(facette(coupe(P, A, -n)), facette([tourne(q, A, B, a) for q in coupe(P, A, n)]))


def image(q, A, B):
    """Le symétrique de q par rapport à (AB)."""
    u = (B - A) / np.linalg.norm(B - A)
    v = q - A
    return A + 2 * u * np.dot(u, v) - v


# ---------- ce qui s'écrit sur la feuille ----------
SUR = np.array([0.0, 0.0, 0.05])


def ligne(a, b, couleur=OR, e=5.0):
    return Line(a + SUR, b + SUR, color=couleur, stroke_width=e)


def tirets(a, b, couleur=OR, e=4.0):
    return DashedLine(a + SUR, b + SUR, color=couleur, stroke_width=e, dash_length=0.13)


def lettre(texte, taille, couleur, ici):
    return MathTex(texte, font_size=taille, color=couleur).move_to(ici + 2 * SUR).fix_orientation().couche("texte")


def point(a, couleur=IVOIRE, r=0.085):
    return Dot(a + 2 * SUR, radius=r, color=couleur).couche("point")


def marque(a, b, couleur=IVOIRE, n=1):
    """Les petits traits qui disent : ces longueurs sont égales."""
    m = (a + b) / 2
    u = (b - a) / np.linalg.norm(b - a)
    v = np.array([-u[1], u[0], 0.0])
    return VGroup(*[ligne(m + u * 0.1 * (i - (n - 1) / 2) - 0.13 * v, m + u * 0.1 * (i - (n - 1) / 2) + 0.13 * v, couleur, 4) for i in range(n)])


def droit(o, a, b, couleur=IVOIRE, r=0.24):
    """Le petit carré d'un angle droit en o."""
    u = r * (a - o) / np.linalg.norm(a - o)
    v = r * (b - o) / np.linalg.norm(b - o)
    return VMobject(stroke_color=couleur, stroke_width=3.4, fill_opacity=0).set_points_as_corners([o + u + SUR, o + u + v + SUR, o + v + SUR])


def secteur(a, b, angle, r, recto=RECTO, verso=VERSO, bord=1.2):
    """Une part de disque entre les directions a et b de l'espace, écartées de `angle`."""
    w = (b - a * np.cos(angle)) / np.sin(angle)

    def f(u, v):
        return r * u * (np.cos(v * angle) * a + np.sin(v * angle) * w)
    return Surface(f, u_range=[0, 1], v_range=[0, 1], lisse=True, resolution=(2, 32), fill_color=recto, verso=verso, stroke_opacity=0, contour=bord)
