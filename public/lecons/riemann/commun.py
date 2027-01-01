from manim import *

# Le lecteur écrit True ici quand l'écran est plus haut que large : la scène se recompose, la durée ne change pas.
HAUT = False
# Et ici la largeur de l'image, en unités : elle suit la forme de l'écran, d'un bord à l'autre.
LARGE = 12.8
config.frame_width = 8.0 if HAUT else LARGE
config.frame_height = 8.6 if HAUT else 7.2
TOUT = 0.92 if HAUT else 1.0

# Une couleur, un sens, du début à la fin : les nombres premiers et leur escalier, la courbe lisse, les zéros et leurs ondes, la droite critique.
OR = "#FFD075"
CIEL = "#62B6F2"
CORAIL = "#FF8069"
VIOLET = "#B8A1FF"
IVOIRE = "#FFF6E2"
GRIS = "#9DB2D8"
NUIT = "#10235A"
# Quatre épaisseurs, et quatre seulement : ce qui guide, ce qui construit, ce qui se dessine, ce qui se regarde.
GUIDE, CONSTRUIT, TRAIT, FORT = 1.8, 3.0, 5.0, 7.0
# Deux tailles de lettres : un peu moins que le texte de la page, pour que l'œil aille d'abord à la figure.
PETIT, NOM = 30, 34
DOUX = rate_functions.ease_in_out_sine
D = DEGREES


def p(x, y, z=0.0):
    return np.array([x, y, z])


def polaire(r, a, c=ORIGIN):
    """Le point à la distance r de c, dans la direction a (en radians)."""
    return c + r * p(np.cos(a), np.sin(a))


def unite(v):
    return v / np.linalg.norm(v)


def fil(P, couleur=IVOIRE, e=TRAIT, clair=1.0):
    """Une ligne brisée."""
    return VMobject(stroke_color=couleur, stroke_width=e, stroke_opacity=clair, fill_opacity=0).set_points_as_corners(list(P))


def normale(u):
    return p(-u[1], u[0])


def plein(P, couleur, clair=1.0):
    return VMobject(fill_color=couleur, fill_opacity=clair, stroke_width=0).set_points_as_corners([*P, P[0]])


def segment(a, b, couleur=IVOIRE, e=TRAIT, clair=1.0):
    return Line(a, b, color=couleur, stroke_width=e, stroke_opacity=clair)


def tirets(a, b, couleur=GRIS, e=CONSTRUIT):
    """Un trait de construction : le dernier tiret touche son but, quelle que soit la longueur."""
    n = np.linalg.norm(b - a)
    if n < 0.12:
        return VGroup()
    m = max(2, int(round(n / 0.2)))
    t = n / (m - 0.45)
    u = (b - a) / n
    return VGroup(*[segment(a + i * t * u, a + min(n, (i + 0.55) * t) * u, couleur, e) for i in range(m)])


def tete(b, u, couleur, l=0.27):
    """Une pointe effilée : son bout est exactement en b, et le trait s'arrête dans son creux."""
    v = normale(u)
    return plein([b, b - l * u + 0.4 * l * v, b - 0.76 * l * u, b - l * u - 0.4 * l * v], couleur)


def fleche(a, b, couleur=CIEL, e=TRAIT, l=0.29):
    n = np.linalg.norm(b - a)
    if n < 0.02:
        return VGroup()
    u = (b - a) / n
    if e == FORT:  # les flèches principales mènent à un point : leur bout s'arrête au bord du cerne
        b = b - min(0.15, 0.3 * n) * u
    l = min(l, 0.5 * n)
    return VGroup(segment(a, b - 0.84 * l * u, couleur, e), tete(b, u, couleur, l))


def point(ici, couleur=CORAIL, r=0.1):
    """Un point, détaché des traits par un fin cerne de nuit."""
    return VGroup(Dot(ici, radius=r + 0.05, color=NUIT), Dot(ici, radius=r, color=couleur)).set_z_index(5)


def nom(tex, couleur, ici, taille=NOM):
    """Une lettre, lisible même posée sur un trait. Elle garde sa taille à l'écran quand l'image s'approche."""
    return MathTex(tex, font_size=taille, color=couleur).move_to(ici).set_stroke(NUIT, 7, background=True).set_z_index(6).etiquette()


def premiers(n):
    """Les nombres premiers jusqu'à n."""
    return [k for k in range(2, n + 1) if all(k % d for d in range(2, int(k ** 0.5) + 1))]


def escalier(P, X):
    """Les coins de l'escalier, de 0 à X : une marche à chaque nombre premier."""
    Q, h = [(0, 0)], 0
    for q in P:
        if q > X:
            break
        Q += [(q, h), (q, h + 1)]
        h += 1
    return Q + [(X, h)]


def axes(O, l, h, clair=0.7):
    """Deux axes qui partent de O, avec leur pointe."""
    return VGroup(fleche(O - p(0.15, 0), O + p(l, 0), GRIS, GUIDE + 0.6, 0.2), fleche(O - p(0, 0.15), O + p(0, h), GRIS, GUIDE + 0.6, 0.2)).set_opacity(clair)


LOGS = np.log(np.arange(1, 27))


def zeta(s):
    """Zêta en un point du plan, par la formule d'Euler et Maclaurin : juste à un millionième près pour une hauteur de 0 à 30."""
    L, f = LOGS[25], np.exp(-s * LOGS[25])
    r = np.sum(np.exp(-s * LOGS[:25])) + 26 * f / (s - 1) + f / 2
    t = s * f / 26
    r += t / 12
    t = t * (s + 1) * (s + 2) / 676
    r -= t / 720
    t = t * (s + 3) * (s + 4) / 676
    r += t / 30240
    t = t * (s + 5) * (s + 6) / 676
    return r - t / 1209600


# Les hauteurs des 200 premiers zéros, calculées par doc/scenarios/hypothese_de_riemann.py.
ZEROS = [14.1347, 21.0220, 25.0109, 30.4249, 32.9351, 37.5862, 40.9187, 43.3271, 48.0052, 49.7738, 52.9703, 56.4462, 59.3470, 60.8318, 65.1125, 67.0798, 69.5464, 72.0672, 75.7047, 77.1448,
         79.3374, 82.9104, 84.7355, 87.4253, 88.8091, 92.4919, 94.6513, 95.8706, 98.8312, 101.3179, 103.7255, 105.4466, 107.1686, 111.0295, 111.8747, 114.3202, 116.2267, 118.7908, 121.3701, 122.9468,
         124.2568, 127.5167, 129.5787, 131.0877, 133.4977, 134.7565, 138.1160, 139.7362, 141.1237, 143.1118, 146.0010, 147.4228, 150.0535, 150.9253, 153.0247, 156.1129, 157.5976, 158.8500, 161.1890, 163.0307,
         165.5371, 167.1844, 169.0945, 169.9120, 173.4115, 174.7542, 176.4414, 178.3774, 179.9165, 182.2071, 184.8745, 185.5988, 187.2289, 189.4162, 192.0267, 193.0797, 195.2654, 196.8765, 198.0153, 201.2648,
         202.4936, 204.1897, 205.3947, 207.9063, 209.5765, 211.6909, 213.3479, 214.5470, 216.1695, 219.0676, 220.7149, 221.4307, 224.0070, 224.9833, 227.4214, 229.3374, 231.2502, 231.9872, 233.6934, 236.5242,
         237.7698, 239.5555, 241.0492, 242.8233, 244.0709, 247.1370, 248.1020, 249.5737, 251.0149, 253.0700, 255.3063, 256.3807, 258.6104, 259.8744, 260.8051, 263.5739, 265.5579, 266.6150, 267.9219, 269.9704,
         271.4941, 273.4596, 275.5875, 276.4520, 278.2507, 279.2293, 282.4651, 283.2112, 284.8360, 286.6674, 287.9119, 289.5799, 291.8463, 293.5584, 294.9654, 295.5733, 297.9793, 299.8403, 301.6493, 302.6967,
         304.8644, 305.7289, 307.2195, 310.1095, 311.1651, 312.4278, 313.9853, 315.4756, 317.7348, 318.8531, 321.1601, 322.1446, 323.4670, 324.8629, 327.4439, 329.0331, 329.9532, 331.4745, 333.6454, 334.2114,
         336.8419, 338.3400, 339.8582, 341.0423, 342.0549, 344.6617, 346.3479, 347.2727, 349.3163, 350.4084, 351.8786, 353.4889, 356.0176, 357.1513, 357.9527, 359.7438, 361.2894, 363.3313, 364.7360, 366.2127,
         367.9936, 368.9684, 370.0509, 373.0619, 373.8649, 375.8259, 376.3241, 378.4367, 379.8730, 381.4845, 383.4435, 384.9561, 385.8613, 387.2229, 388.8461, 391.4561, 392.2451, 393.4277, 395.5829, 396.3819]
