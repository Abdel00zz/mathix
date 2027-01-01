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
DOUX = rate_functions.ease_in_out_sine


def p(x, y, z=0.0):
    return np.array([x, y, z])


def lettre(texte, taille, couleur, ici):
    return MathTex(texte, font_size=taille, color=couleur).move_to(ici).couche("texte")
