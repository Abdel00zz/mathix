from manim import *

# Le lecteur écrit True ici quand l'écran est plus haut que large : la scène se recompose, la durée ne change pas.
HAUT = False
# Et ici la largeur de l'image, en unités : elle suit la forme de l'écran, d'un bord à l'autre.
LARGE = 12.8
config.frame_width = 8.0 if HAUT else LARGE
config.frame_height = 8.6 if HAUT else 7.2
TOUT = 0.62 if HAUT else 1.0

IVOIRE = "#FFF6E2"
GRIS = "#94AACC"
PALE = "#B4C4DC"
OR = "#FFCA5C"
CORAIL = "#FF866D"
CIEL = "#75DDFF"
MAUVE = "#CBB4FF"
NUIT = "#0B2A4A"
EAU = "#3E9BD6"
DOUX = rate_functions.ease_in_out_sine


def dans(x, y, z=0.0):
    return np.array([x, y, z])


def lettre(texte, taille, couleur, ici):
    """Une étiquette posée dans l'espace, toujours face au lecteur."""
    return MathTex(texte, font_size=taille, color=couleur).move_to(ici).fix_orientation()


def boule(r, opacite=0.3, grille=(12, 8), couleur=EAU, **k):
    """Une sphère lisse, translucide par défaut, avec ses méridiens et ses parallèles."""
    return Sphere(radius=r, lisse=True, resolution=(96, 48), grille=grille, fill_color=couleur, fill_opacity=opacite, stroke_color="#BFE9FF", stroke_width=1.4, stroke_opacity=0.42, contour=2.6, **k)


def bande(r, bas, haut, couleur, opacite=1.0, contour=1.6, tours=96, rangs=3):
    """La part d'une sphère comprise entre deux hauteurs, de -r à r."""
    v = [float(np.arccos(np.clip(-bas / r, -1, 1))), float(np.arccos(np.clip(-haut / r, -1, 1)))]
    rangs = max(rangs, int(np.ceil((v[1] - v[0]) / 0.06)))
    return Sphere(radius=r, v_range=v, lisse=True, resolution=(tours, rangs), fill_color=couleur, fill_opacity=opacite, stroke_color=NUIT, stroke_opacity=0.75, contour=contour)


def bandes(r, n, couleurs, **k):
    return VGroup(*[bande(r, -r + 2 * r * i / n, -r + 2 * r * (i + 1) / n, couleurs[i % len(couleurs)], **k) for i in range(n)])


def tube(r, bas, haut, couleur, opacite=1.0, contour=1.6, tours=96, rangs=3):
    """La même tranche, prise sur le cylindre qui entoure la sphère."""
    return Surface(lambda u, v: np.array([r * np.cos(u), r * np.sin(u), v]), u_range=[0, TAU], v_range=[bas, haut], lisse=True, resolution=(tours, rangs),
                   fill_color=couleur, fill_opacity=opacite, stroke_color=NUIT, stroke_opacity=0.75, contour=contour)


def deroule(r, bas, haut, t, couleur, y=0.0, rangs=1, **k):
    """Un tube coupé derrière, puis ouvert : enroulé pour t = 0, à plat pour t = 1. Sa face avant ne bouge pas."""
    c = r / max(1 - t, 1e-4)
    return Surface(lambda u, v: np.array([c * np.sin(r * u / c), y - r + c - c * np.cos(r * u / c), v]), u_range=[-PI, PI], v_range=[bas, haut], lisse=True, resolution=(96, rangs),
                   fill_color=couleur, stroke_color=NUIT, stroke_opacity=0.75, **{"contour": 1.6, **k})
