from manim import *

# Le lecteur écrit True ici quand l'écran est plus haut que large : la scène se recompose, la durée ne change pas.
HAUT = False
# Et ici la largeur de l'image, en unités : elle suit la forme de l'écran, d'un bord à l'autre.
LARGE = 12.8
config.frame_width = 8.0 if HAUT else LARGE
config.frame_height = 8.6 if HAUT else 7.2

# Une couleur, un rôle, dans toute la leçon : la fonction, ce que l'on additionne, la primitive, ce qui est négatif ou en trop.
CIEL = "#62B6F2"
OR = "#FFD075"
MAUVE = "#C9B6FF"
CORAIL = "#FF8069"
IVOIRE = "#FFF6E2"
GRIS = "#9DB2D8"
NUIT = "#10235A"
# Quatre épaisseurs, et quatre seulement : ce qui guide, ce qui construit, ce qui se dessine, ce qui se regarde.
GUIDE, CONSTRUIT, TRAIT, FORT = 1.8, 3.0, 5.0, 7.0
# Deux tailles de lettres : un peu moins que le texte de la page, pour que l'œil aille d'abord à la figure.
PETIT, NOM = 30, 34
LENT, VIF, DOUX = rate_functions.ease_in_out_cubic, rate_functions.ease_out_cubic, rate_functions.ease_in_out_sine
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


def fleche(a, b, couleur=CIEL, e=TRAIT, l=0.26):
    n = np.linalg.norm(b - a)
    if n < 0.02:
        return VGroup()
    u = (b - a) / n
    l = min(l, 0.5 * n)
    return VGroup(segment(a, b - 0.84 * l * u, couleur, e), tete(b, u, couleur, l))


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


def signe(tex, ici, taille=36, couleur=GRIS):
    """Un signe ou un nombre qui appartient au dessin : il grandit avec lui."""
    return MathTex(tex, font_size=taille, color=couleur).move_to(ici)


def tuile(n, couleur, ici=ORIGIN, l=None, h=0.72, taille=36, clair=0.2):
    """Un nombre sur une tuile. Sa couleur dit son rôle."""
    l = l or max(h, 0.4 + 0.0055 * taille * len(str(n)))
    fond = RoundedRectangle(width=l, height=h, corner_radius=0.16, color=couleur, stroke_width=CONSTRUIT, fill_color=couleur, fill_opacity=clair)
    return VGroup(fond, MathTex(str(n), font_size=taille, color=IVOIRE)).move_to(ici)


def anneau(ici, l=0.9, h=0.72, couleur=OR):
    """Un trait autour de ce que l'on retient."""
    return RoundedRectangle(width=l + 0.2, height=h + 0.2, corner_radius=0.22, color=couleur, stroke_width=TRAIT).move_to(ici).set_z_index(5)


def barre(a, b, couleur=CORAIL):
    """Ce qui est faux se barre d'un trait."""
    return segment(a, b, couleur, FORT).set_z_index(7)


# Un repère s'écrit R = (O, ux, uy) : l'origine à l'écran et les deux unités.
def en(R, x, y=0.0):
    """La place du point (x ; y) dans le repère R."""
    return R[0] + p(x * R[1], y * R[2])


def feuille(R, x, y, nx=(), ny=(), px=1, py=1, origine=True):
    """Une feuille quadrillée finie, ses deux axes et quelques nombres. Une ligne par pas, une plus pâle à mi-chemin."""
    O, ux, uy = R
    f = NumberPlane(x_range=[x[0], x[1], px], y_range=[y[0], y[1], py], x_length=(x[1] - x[0]) * ux, y_length=(y[1] - y[0]) * uy, soigne=True, nombres=False, debord=0.2, axis_config={"stroke_color": GRIS, "stroke_width": 2.4})
    f.shift(O - f.c2p(0, 0))
    V = VGroup(f)
    if origine:
        V.add(nom("O", GRIS, O + p(-0.24, -0.27), PETIT))
    V.add(*[nom(str(n), GRIS, en(R, n) + p(0, -0.29), PETIT) for n in nx], *[nom(str(n), GRIS, en(R, 0, n) + p(-0.27, 0), PETIT) for n in ny])
    return V


def courbe(R, f, a, b, couleur=CIEL, e=FORT, n=48):
    return VMobject(stroke_color=couleur, stroke_width=e, fill_opacity=0).set_points_smoothly([en(R, x, f(x)) for x in np.linspace(a, b, n)]).couche("courbe")


def aire(R, f, a, b, couleur=CIEL, clair=0.34, g=None, n=60):
    """La surface entre la courbe de f et celle de g, ou l'axe des abscisses si g manque."""
    X = np.linspace(a, b, n)
    bas = [en(R, x, g(x)) for x in X[::-1]] if g else [en(R, b), en(R, a)]
    return plein([en(R, x, f(x)) for x in X] + bas, couleur, clair).couche("aire")


def bande(R, x, l, bas, haut, couleur=OR, clair=0.72, bord=1.6):
    """Une tranche verticale de largeur l, du niveau bas au niveau haut."""
    P = [en(R, x, bas), en(R, x + l, bas), en(R, x + l, haut), en(R, x, haut)]
    return VMobject(fill_color=couleur, fill_opacity=clair, stroke_color=NUIT, stroke_width=bord).set_points_as_corners([*P, P[0]])


def bandes(R, f, a, b, n, couleur=OR, clair=0.72, place=0.0, g=None, bord=1.6):
    """n tranches de même largeur. `place` dit où lire la hauteur : 0 au bord gauche, 0.5 au milieu, 1 au bord droit."""
    l = (b - a) / n
    return VGroup(*[bande(R, a + i * l, l, g(a + (i + place) * l) if g else 0, f(a + (i + place) * l), couleur, clair, bord) for i in range(n)]).couche("aire")


def repere_x(R, x, tex, couleur=IVOIRE, bas=0.34):
    """Une lettre sous l'axe des abscisses, avec son petit trait."""
    a = en(R, x)
    return VGroup(segment(a + p(0, -0.08), a + p(0, 0.08), couleur, CONSTRUIT), nom(tex, couleur, a + p(0, -bas), NOM))


def profil(x):
    """Le profil du vase : sa hauteur est de 4 dm, son rayon passe de 1 à e, en dm."""
    return np.exp(x / 4)


VASE = (p(-3.0, -2.2), 1.5, 1.5)
