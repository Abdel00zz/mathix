from manim import *

# Le lecteur écrit True ici quand l'écran est plus haut que large : la scène se recompose, la durée ne change pas.
HAUT = False
# Et ici la largeur de l'image, en unités : elle suit la forme de l'écran, d'un bord à l'autre.
LARGE = 12.8
config.frame_width = 8.0 if HAUT else LARGE
config.frame_height = 8.6 if HAUT else 7.2
TOUT = 0.92 if HAUT else 1.0

# Une couleur, un sens, du début à la fin : boule rouge, boule bleue, ce que l'on compte, un deuxième événement.
CORAIL = "#FF8069"
CIEL = "#62B6F2"
OR = "#FFD075"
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


def boule(ici, rouge=True, r=0.3, texte=None):
    """Une boule de l'urne, éclairée d'en haut à gauche ; son numéro si l'on en donne un."""
    teintes = ["#D9543C", "#FF9C85"] if rouge else ["#2F7FC4", "#8CCBF7"]
    B = VGroup(Circle(radius=r, color=teintes, fill_opacity=1, stroke_width=0, sheen_direction=UL).move_to(ici))
    if texte is not None:
        B.add(MathTex(str(texte), font_size=96 * r, color=NUIT).move_to(ici))
    return B


def urne(ici, l=2.4, h=2.3):
    """Une urne de verre ; `ici` est le milieu de son fond."""
    c = 0.32
    P = [p(-l / 2 - 0.12, h), p(-l / 2, h - 0.16)]
    P += [p(-l / 2 + c - c * np.cos(a), c - c * np.sin(a)) for a in np.linspace(0, PI / 2, 9)]
    P += [p(l / 2 - c + c * np.sin(a), c - c * np.cos(a)) for a in np.linspace(0, PI / 2, 9)]
    P += [p(l / 2, h - 0.16), p(l / 2 + 0.12, h)]
    Q = [ici + q for q in P]
    return VGroup(plein(Q, GRIS, 0.1), fil(Q, GRIS, TRAIT, 0.9))


def contenu(ici, rouges, bleues, r=0.34):
    """Les boules au fond de l'urne : trois en bas, les autres posées dans leurs creux."""
    L = [True] * rouges + [False] * bleues
    V = VGroup()
    for k, rouge in enumerate(L):
        bas = k < 3
        n = min(len(L), 3) if bas else len(L) - 3
        x = (k if bas else k - 3) - (n - 1) / 2
        V.add(boule(ici + p(2.08 * r * x, r + 0.06 if bas else r + 0.06 + 1.76 * r), rouge, r))
    return V


def de(ici, n, c=1.0, couleur=IVOIRE, points=NUIT):
    """La face n d'un dé, de côté c."""
    o = 0.27 * c
    PLACES = {1: [(0, 0)], 2: [(-1, 1), (1, -1)], 3: [(-1, 1), (0, 0), (1, -1)], 4: [(-1, 1), (1, 1), (-1, -1), (1, -1)], 5: [(-1, 1), (1, 1), (0, 0), (-1, -1), (1, -1)], 6: [(-1, 1), (1, 1), (-1, 0), (1, 0), (-1, -1), (1, -1)]}
    V = VGroup(RoundedRectangle(width=c, height=c, corner_radius=0.17 * c, fill_color=couleur, fill_opacity=1, stroke_width=0).move_to(ici))
    V.add(*[Circle(radius=0.085 * c, fill_color=points, fill_opacity=1, stroke_width=0).move_to(ici + p(o * x, o * y)) for x, y in PLACES[n]])
    return V


def piece(ici, pile=True, r=0.6):
    """Une pièce de monnaie : son côté pile ou son côté face."""
    return VGroup(Circle(radius=r, color=["#C88F2E", "#FFE0A0"], fill_opacity=1, stroke_width=0, sheen_direction=UL).move_to(ici),
                  Circle(radius=0.84 * r, color="#A87420", stroke_width=2, fill_opacity=0).move_to(ici),
                  MathTex("P" if pile else "F", font_size=92 * r, color="#5A3A08").move_to(ici))


def branche(a, b, ra=0.0, rb=0.0, couleur=GRIS, e=CONSTRUIT, clair=1.0):
    """Une branche d'arbre : elle s'arrête au bord des deux boules qu'elle relie."""
    u = unite(b - a)
    return segment(a + ra * u, b - rb * u, couleur, e, clair)


def case(ici, c, couleur=GRIS, clair=0.12):
    return RoundedRectangle(width=c, height=c, corner_radius=0.1 * c, fill_color=couleur, fill_opacity=clair, stroke_width=0).move_to(ici)


def cellule(i, j):
    return p((j - 1.64) * 0.98, (1.66 - i) * 0.98)

def axes_urne():
    return VGroup(*[boule(cellule(-1, j), j < 3, 0.33, j + 1) for j in range(5)],
                  *[boule(cellule(i, -1), i < 3, 0.33, i + 1) for i in range(5)])

def paire(i, j, pos, r=0.17):
    return VGroup(boule(pos - 1.09 * r * RIGHT, i < 3, r), boule(pos + 1.09 * r * RIGHT, j < 3, r))

def vignette(i, j):
    a = cellule(i, j)
    return VGroup(case(a, 0.89), paire(i, j, a))

def cercle(a, r=0.43, couleur=OR):
    return Circle(radius=r, color=couleur, stroke_width=CONSTRUIT).move_to(a)

def grille_des():
    return VGroup(*[de(p((i-2.5)*0.8, 2.82), i+1, 0.55, VIOLET) for i in range(6)],
                  *[de(p(-2.82, (2.5-i)*0.8), i+1, 0.55, OR) for i in range(6)])

def place_de(i,j):
    return p((j-2.5)*0.8, (2.5-i)*0.8)

def barre(a, l, h, couleur, opacite=0.7):
    return RoundedRectangle(width=l, height=h, corner_radius=min(0.09, 0.23*h), fill_color=couleur, fill_opacity=opacite, stroke_width=0).move_to(a + p(0, h/2))

