from manim import *

# Le lecteur écrit True ici quand l'écran est plus haut que large : la scène se recompose, la durée ne change pas.
HAUT = False
# Et ici la largeur de l'image, en unités : elle suit la forme de l'écran, d'un bord à l'autre.
LARGE = 12.8
config.frame_width = 8.0 if HAUT else LARGE
config.frame_height = 8.6 if HAUT else 7.2
TOUT = 0.8 if HAUT else 1.0

# Quatre couleurs de vitrail, et le bleu nuit d'une région qui attend la sienne.
TEINTES = ["#4FA9E3", "#FFC95C", "#FF8069", "#A78BFA"]
VIDE = "#253A6E"
NUIT = "#0B1739"
IVOIRE = "#FFF6E2"
DOUX = rate_functions.ease_in_out_sine

# ---------- la carte : seize régions ----------
# Coins des régions, puis la liste des coins de chacune, puis un point à l'intérieur : le sommet du graphe.
COINS = [
    (-2.169, -0.871), (-1.447, -1.277), (-1.066, -1.051), (-0.859, -0.039), (-1.208, 0.501), (-1.757, 0.465), (-2.32, -0.261), (2.456, -0.062),
    (2.649, -1.198), (2.978, -1.458), (3.198, -1.258), (3.438, -0.413), (3.438, 0.33), (-0.983, 2.306), (-1.227, 2.296), (-2.42, 1.964), (-2.89, 1.538),
    (-0.796, 1.183), (1.074, -2.302), (1.227, -2.296), (2.42, -1.964), (1.615, -1.203), (-2.941, -1.492), (-2.42, -1.964), (-1.601, -2.192),
    (1.745, 0.167), (1.209, -0.102), (0.822, 2.314), (0, 2.35), (0.442, 1.006), (0.87, 1.727), (0.808, -0.039), (1.967, 1.144), (0.511, -0.243),
    (3.438, 0.413), (3.198, 1.258), (2.737, 1.676), (0.092, -1.551), (-1.227, -2.296), (0, -2.35), (0.397, -2.332), (-3.198, 1.258), (-3.438, 0.413),
    (-3.438, -0.103), (-3.438, -0.413), (-3.198, -1.258), (2.42, 1.964), (1.227, 2.296)]
REGIONS = [
    [0, 1, 2, 3, 4, 5, 6], [7, 8, 9, 10, 11, 12], [13, 14, 15, 16, 5, 4, 17], [18, 19, 20, 9, 8, 21], [22, 23, 24, 1, 0], [21, 8, 7, 25, 26],
    [27, 28, 13, 17, 29, 30], [30, 29, 31, 26, 25, 32], [17, 4, 3, 33, 31, 29], [34, 35, 36, 32, 25, 7, 12], [3, 2, 37, 33], [2, 1, 24, 38, 39, 40, 37],
    [16, 41, 42, 43, 6, 5], [40, 18, 21, 26, 31, 33, 37], [43, 44, 45, 22, 0, 6], [36, 46, 47, 27, 30, 32]]
CENTRES = [
    (-1.603, -0.464), (3.013, -0.542), (-1.726, 1.407), (2.094, -1.702), (-2.223, -1.566), (2.089, -0.699), (0.012, 1.697), (1.256, 0.96),
    (-0.165, 0.463), (2.529, 0.669), (-0.342, -0.722), (-0.809, -1.804), (-2.695, 0.383), (0.927, -1.127), (-2.859, -0.775), (1.722, 1.837)]
# Une couleur par région. Trois couleurs ne suffisent pas pour cette carte : c'est vérifié.
COULEUR = [3, 0, 2, 2, 1, 3, 1, 2, 0, 1, 2, 0, 1, 1, 0, 0]


def p(x, y, z=0.0):
    return np.array([x, y, z])


def ou(large, haut):
    return haut if HAUT else large


def cotes(r):
    return [(r[j], r[(j + 1) % len(r)]) for j in range(len(r))]


def voisines(i):
    """Les régions qui partagent un côté avec la région i."""
    m = [(b, a) for a, b in cotes(REGIONS[i])]
    return [j for j in range(len(REGIONS)) if j != i and any(c in m for c in cotes(REGIONS[j]))]


def frontiere(a, b):
    """Le côté du coin a au coin b, un peu sinueux. Les deux régions qu'il sépare suivent la même courbe."""
    u, v = min(a, b), max(a, b)
    P, Q = p(*COINS[u]), p(*COINS[v])
    l = np.linalg.norm(Q - P)
    n = p(P[1] - Q[1], Q[0] - P[0]) / l
    c, d = 0.1 * l * np.sin(7.3 * u + 3.1 * v), 0.045 * l * np.cos(2.7 * u + 5.9 * v)
    L = [P + t * (Q - P) + (c * np.sin(PI * t) + d * np.sin(3 * PI * t)) * n for t in [i / 10 for i in range(11)]]
    return L if a < b else L[::-1]


def verre(P, teinte, clair=1.0, e=7.0):
    """Un morceau de vitrail : une couleur, un reflet, un joint sombre autour."""
    return VMobject(fill_color=teinte, fill_opacity=clair, stroke_color=NUIT, stroke_width=e).set_points_as_corners([*P, P[0]]).set_sheen(0.16, UL)


def region(i, teinte, clair=1.0, k=1.0, c=ORIGIN):
    return verre([k * q + c for a, b in cotes(REGIONS[i]) for q in frontiere(a, b)[:-1]], teinte, clair)


def lieu(i, k=1.0, c=ORIGIN):
    return k * p(*CENTRES[i]) + c


def couronne(n, teintes, centre, r=(0.78, 1.75), c=ORIGIN, depart=PI / 2):
    """Une région ronde, entourée de n voisines."""
    g = VGroup()
    for i in range(n):
        a = depart - TAU * (i + 0.5) / n
        A = [a + TAU * j / (n * 12) for j in range(13)]
        g.add(verre([c + r[1] * p(np.cos(x), np.sin(x)) for x in A] + [c + r[0] * p(np.cos(x), np.sin(x)) for x in A[::-1]], teintes[i]))
    g.add(verre([c + r[0] * p(np.cos(TAU * j / 60), np.sin(TAU * j / 60)) for j in range(60)], centre))
    return g


def lettre(texte, taille, couleur, ici):
    return MathTex(texte, font_size=taille, color=couleur).move_to(ici).couche("texte")
