from manim import *

# Le lecteur écrit True ici quand l'écran est plus haut que large : la scène se recompose, la durée ne change pas.
HAUT = False
# Et ici la largeur de l'image, en unités : elle suit la forme de l'écran, d'un bord à l'autre.
LARGE = 12.8
config.frame_width = 8.0 if HAUT else LARGE
config.frame_height = 8.6 if HAUT else 7.2
TOUT = 0.92 if HAUT else 1.0

# Une couleur, un sens, du début à la fin : le module, l'argument, le point, puis le cosinus et le sinus.
CIEL = "#62B6F2"
OR = "#FFD075"
CORAIL = "#FF8069"
VIOLET = "#B8A1FF"
ROSE = "#FF9DBB"
MAUVE = "#C9B6FF"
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


def arc(c, r, a, b, couleur=OR, e=TRAIT, l=0.21):
    """Un angle orienté, de a vers b : sa pointe touche la demi-droite d'arrivée, sans la dépasser."""
    if abs(b - a) < 0.01:
        return VGroup()
    s = 1 if b > a else -1
    l = min(l, 0.55 * r * abs(b - a))
    bout = polaire(r, b, c)
    u = unite(bout - polaire(r, b - s * l / r, c))
    return VGroup(Arc(radius=r, start_angle=a, angle=b - a - s * 0.84 * l / r, arc_center=c, color=couleur, stroke_width=e), tete(bout, u, couleur, l))


def secteur(c, r, a, b, couleur=OR, clair=0.2):
    n = max(3, int(abs(b - a) / 0.04))
    return plein([c] + [polaire(r, a + (b - a) * i / n, c) for i in range(n + 1)], couleur, clair).couche("aire")


def point(ici, couleur=CORAIL, r=0.1):
    """Un point, détaché des traits par un fin cerne de nuit."""
    return VGroup(Dot(ici, radius=r + 0.05, color=NUIT), Dot(ici, radius=r, color=couleur)).set_z_index(5)


def nom(tex, couleur, ici, taille=NOM):
    """Une lettre, lisible même posée sur un trait. Elle garde sa taille à l'écran quand l'image s'approche."""
    return MathTex(tex, font_size=taille, color=couleur).move_to(ici).set_stroke(NUIT, 7, background=True).set_z_index(6).etiquette()


def mystere(couleur, ici, taille=46):
    """Le « ? » de la leçon, le même que dans les questions : un plein, deux déliés, une goutte et un point, d'une seule couleur."""
    k, centre = 0.0185 * taille / 46, p(10.2, 15.6)
    courbes = [[p(4.1, 9.4), p(3.4, 4.9), p(6.3, 2), p(10.2, 2)], [p(10.2, 2), p(14.5, 2), p(17, 4.6), p(17, 8.1)], [p(17, 8.1), p(17, 13.3), p(10.2, 13.9), p(10.2, 21.6)]]
    bords = [[], []]
    for i, (a, b, c, d) in enumerate(courbes):
        for j in range(1 if i else 0, 15):
            t = j / 14
            s, v = 1 - t, (i + t) / 3
            m = s**3 * a + 3 * s * s * t * b + 3 * s * t * t * c + t**3 * d
            n = (0.56 + 1.62 * max(0.0, np.sin(PI * min(1, v / 0.93) ** 1.12)) ** 2.2) * normale(unite(s * s * (b - a) + 2 * s * t * (c - b) + t * t * (d - c)))
            bords[0].append(m + n)
            bords[1].insert(0, m - n)
    pose = lambda q: ici + k * p(q[0] - centre[0], centre[1] - q[1])
    rond = lambda q, r: Dot(pose(q), radius=k * r, color=couleur)
    return VGroup(plein([pose(q) for q in bords[0] + bords[1]], couleur), rond(p(5.35, 9.5), 1.72), rond(p(10.2, 27.4), 2.05)).set_z_index(6).etiquette()


def angle_droit(c, u, v, couleur=OR, t=0.26, e=TRAIT):
    return VMobject(stroke_color=couleur, stroke_width=e, fill_opacity=0).set_points_as_corners([c + t * u, c + t * (u + v), c + t * v])


def feuille(O, gauche, droite, bas, haut, U=1.0, pas=1.0, vecteurs=False, origine=(-0.22, -0.24), cote=-1):
    """Le papier quadrillé : une ligne par pas, une plus pâle à mi-chemin, des bords qui s'effacent, et les deux axes."""
    f = NumberPlane(x_range=[gauche, droite, pas], y_range=[bas, haut, pas], x_length=(droite - gauche) * U, y_length=(haut - bas) * U, soigne=True, nombres=False, debord=0.34,
                    axis_config={"stroke_color": GRIS, "stroke_width": 2.4})
    f.shift(O - f.c2p(0, 0))
    g = VGroup(f, nom("O", GRIS, O + p(*origine), PETIT))
    if vecteurs:
        g.add(fleche(O, O + p(U, 0), IVOIRE, TRAIT, 0.22), fleche(O, O + p(0, U), IVOIRE, TRAIT, 0.22))
        g.add(nom(r"\vec e_1", IVOIRE, O + p(0.6 * U, -0.32), PETIT), nom(r"\vec e_2", IVOIRE, O + p(0.32 * cote, 0.6 * U), PETIT))
    return g


def graduation(O, q, tex, sous=True, cote=-1, couleur=GRIS):
    """Une petite marque sur un axe, et son nombre ; cote : à gauche (-1) ou à droite (1) de l'axe vertical."""
    d = p(0, 0.08) if sous else p(0.08, 0)
    return VGroup(segment(O + q - d, O + q + d, GRIS, CONSTRUIT), nom(tex, couleur, O + q + (p(0, -0.34) if sous else p(0.36 * cote, 0)), PETIT))


def angle(c, r, a, b, couleur=OR, e=TRAIT, clair=0.2):
    """Un angle marqué : son secteur, puis son arc fléché."""
    return VGroup(secteur(c, r, a, b, couleur, clair), arc(c, r, a, b, couleur, e))


def lettre(tex, couleur, q, d, r=0.1):
    """Un point et son nom, décalé de d."""
    return VGroup(point(q, couleur, r), nom(tex, couleur, q + d))


def equilateral(O, U):
    """Le triangle de l'énigme : A(1), B(3+2i), et C, l'image de B par la rotation de centre A et d'angle pi/3."""
    s = np.sqrt(3)
    return O + U * p(1, 0), O + U * p(3, 2), O + U * p(2 - s, 1 + s)


def case(x, y, l, h, couleur, clair=0.26):
    """Un morceau de rectangle : son coin bas gauche est en (x, y)."""
    return Rectangle(width=l, height=h, color=couleur, stroke_width=CONSTRUIT, fill_color=couleur, fill_opacity=clair).move_to(p(x + l / 2, y + h / 2))


def ici2(O, U, x, y):
    """Le point d'affixe x+iy, dans un repère d'origine O et d'unité U."""
    return O + U * p(x, y)
