from manim import *

HAUT = False
LARGE = 12.8
config.frame_width = 8.0 if HAUT else LARGE
config.frame_height = 8.6 if HAUT else 7.2

CIEL = "#73DDFF"
BLEU = "#3AA7EB"
OR = "#FFD061"
CORAIL = "#FF866D"
GLACE = "#CBF2FF"
GRIS = "#98B5DD"
IVOIRE = "#FFF6E2"
DOUX = rate_functions.ease_in_out_sine


def p(x, y):
    return np.array([x, y, 0.0])


def u(a):
    """Angle compté depuis midi, dans le sens des aiguilles d'une montre."""
    return p(np.sin(a), np.cos(a))


def nom(texte, ici, ton=IVOIRE, taille=53):
    return MathTex(texte, font_size=taille, color=ton).move_to(ici).couche("texte")


def trait(A, B, ton, fin=3):
    return Line(A, B, color=ton, stroke_width=fin)


def perle(ici, ton, rayon=0.075):
    return Dot(ici, color=ton, radius=rayon).set_glow(0.18, 0.42)


def bord(C, r, ton, fin=3.8, op=0):
    return Circle(radius=r, stroke_width=fin, color=ton, fill_opacity=op).move_to(C)


def cadran(C, R):
    """Les encoches du disque fixe rendent visible le déplacement du contact."""
    g = VGroup(bord(C, R, CIEL, 4.1, 0.07), bord(C, 0.88 * R, BLEU, 1.3, 0.14))
    for k in range(48):
        v = R * u(TAU * k / 48)
        g.add(trait(C + (0.895 if k % 4 == 0 else 0.943) * v, C + 0.98 * v, CIEL, 2.5 if k % 4 == 0 else 1.2).set_opacity(0.7))
    return g


def roue(C, r):
    return VGroup(bord(C, r, CORAIL, 4.8, 0.15), bord(C, 0.85 * r, CORAIL, 1.6, 0.14))


def aiguille(C, v, r):
    """Une petite flèche, solidaire du disque, dont l'extrémité est exactement sur le bord."""
    w = p(-v[1], v[0])
    pointe = C + v * r
    f = Polygon(C + 0.83 * r * v, C + r * (0.58 * v + 0.108 * w), C + r * (0.58 * v - 0.108 * w), color=OR, fill_opacity=1, stroke_width=0)
    return VGroup(trait(C, pointe, OR, 4.8), f, perle(C, IVOIRE, 0.06), perle(pointe, OR, 0.104))


def mobile(C, r, angle):
    return VGroup(roue(C, r), aiguille(C, -u(angle), r))


def centre(O, R, r, t):
    return O + (R + r) * u(t)


def roule(O, R, r, t):
    # Au contact, vitesse du centre et vitesse due à la rotation se compensent.
    return mobile(centre(O, R, r, t), r, (R + r) / r * t)


def marque(O, R, r, t):
    return centre(O, R, r, t) - r * u((R + r) / r * t)


def trace(f, fin):
    # Courbe analytique. Même trace en lecture, au ralenti ou après un saut dans le temps.
    return ParametricFunction(f, t_range=[0, max(0.001, fin)], color=OR, stroke_width=3.7, stroke_opacity=0.95, fill_opacity=0)


def orbite(O, d):
    return DashedVMobject(bord(O, d, GRIS, 2.2), num_dashes=56, dashed_ratio=0.53).set_opacity(0.78)

