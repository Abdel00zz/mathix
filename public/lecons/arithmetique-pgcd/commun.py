from manim import *

# Le lecteur écrit True ici quand l'écran est plus haut que large : la scène se recompose, la durée ne change pas.
HAUT = False
# Et ici la largeur de l'image, en unités : elle suit la forme de l'écran, d'un bord à l'autre.
LARGE = 12.8
config.frame_width = 8.0 if HAUT else LARGE
config.frame_height = 8.6 if HAUT else 7.2

# Une couleur, un rôle, dans toute la leçon : le nombre a, le nombre b, le quotient, le reste.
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


def division(a, b, q, r, y, x0=0.0, l=1.0, h=0.56, taille=32):
    """La ligne a = b × q + r, en quatre tuiles : [a, =, b, ×, q, +, r]. Les colonnes restent alignées d'une ligne à l'autre."""
    X = [x0 + k * (l + 0.42) for k in (-1.5, -0.5, 0.5, 1.5)]
    V = VGroup()
    for k, (n, c) in enumerate(((a, CIEL), (b, OR), (q, MAUVE), (r, CORAIL))):
        if k:
            V.add(signe(("=", r"\times", "+")[k - 1], p((X[k - 1] + X[k]) / 2, y), taille))
        V.add(tuile(n, c, p(X[k], y), l, h, taille))
    return V


def anneau(ici, l=0.9, h=0.72, couleur=OR):
    """Un trait autour du nombre que l'on retient."""
    return RoundedRectangle(width=l + 0.2, height=h + 0.2, corner_radius=0.22, color=couleur, stroke_width=TRAIT).move_to(ici).set_z_index(5)


def barre(a, b, couleur=CORAIL):
    """Ce qui est faux se barre d'un trait."""
    return segment(a, b, couleur, FORT).set_z_index(7)


def carre(x, y, c, couleur=OR, clair=0.24, e=CONSTRUIT):
    """Un carré du pavage : son coin bas gauche est en (x, y)."""
    return Square(side_length=c, color=couleur, stroke_width=e, fill_color=couleur, fill_opacity=clair).move_to(p(x + c / 2, y + c / 2))


def quadrille(x, y, l, h, pas, couleur=GRIS, e=1.0, clair=0.34):
    """Des lignes régulières dans un rectangle dont le coin bas gauche est en (x, y)."""
    n, m = int(round(l / pas)), int(round(h / pas))
    return VGroup(*[segment(p(x + i * pas, y), p(x + i * pas, y + h), couleur, e, clair) for i in range(1, n)],
                  *[segment(p(x, y + j * pas), p(x + l, y + j * pas), couleur, e, clair) for j in range(1, m)]).couche("grille")


def rangs(lignes, colonnes, pas, centre=ORIGIN):
    """Les places de lignes × colonnes points, rangés."""
    return [centre + pas * p(j - (colonnes - 1) / 2, (lignes - 1) / 2 - i) for i in range(lignes) for j in range(colonnes)]


def vrac(n, pas, centre=ORIGIN):
    """Les places de n points en désordre, toujours le même."""
    return [centre + pas * (0.62 * np.sqrt(i + 0.5) + 0.12 * np.sin(7 * i)) * p(np.cos(2.4 * i), np.sin(2.4 * i)) for i in range(n)]


def semis(P, couleur=OR, r=0.07):
    return VGroup(*[Dot(q, radius=r, color=couleur) for q in P])


def axe(a, b, x0, u, y=0.0, pas=1, nombres=(), couleur=GRIS):
    """Une droite graduée de a à b ; le nombre n est en x0 + n u."""
    V = VGroup(segment(p(x0 + a * u - 0.25, y), p(x0 + b * u + 0.3, y), couleur, 2.4))
    V.add(*[segment(p(x0 + n * u, y - 0.07), p(x0 + n * u, y + 0.07), couleur, 2.4) for n in range(a, b + 1, pas)])
    V.add(*[nom(str(n), couleur, p(x0 + n * u, y - 0.34), PETIT) for n in nombres])
    return V


def saut(a, b, couleur, haut=0.5, e=TRAIT, l=0.22, marge=0.0):
    """Un bond de a vers b : un arc, et sa pointe qui touche l'arrivée. `haut` négatif : le bond passe dessous ; `marge` : il s'arrête avant un point déjà posé."""
    f = lambda t: a + t * (b - a) + p(0, 4 * haut * t * (1 - t))
    P = [f(i / 80) for i in range(81)]
    k = max([i for i in range(81) if np.linalg.norm(P[i] - b) >= marge])
    m = max([i for i in range(k) if np.linalg.norm(P[i] - P[k]) >= 0.78 * l])
    return VGroup(VMobject(stroke_color=couleur, stroke_width=e, fill_opacity=0).set_points_smoothly([f(m / 80 * i / 16) for i in range(17)]), tete(P[k], unite(P[k] - P[m]), couleur, l))


def papier(O, x, y, ux, uy, px, py):
    """Un repère dont les deux unités diffèrent. x, y : les plages ; px, py : l'écart des lignes, avec une plus pâle à mi-chemin."""
    f = NumberPlane(x_range=[x[0], x[1], px], y_range=[y[0], y[1], py], x_length=(x[1] - x[0]) * ux, y_length=(y[1] - y[0]) * uy, soigne=True, nombres=False, debord=0.2, axis_config={"stroke_color": GRIS, "stroke_width": 2.4})
    f.shift(O - f.c2p(0, 0))
    return VGroup(f, nom("O", GRIS, O + p(-0.22, -0.24), PETIT))


def lien(a, b, l=1.3, h=1.1, couleur=GRIS, e=CONSTRUIT, pointe=False):
    """Un trait entre deux tuiles de taille l × h : il part d'un bord et s'arrête à l'autre."""
    u = unite(b - a)
    t = min((l / 2 + 0.09) / max(abs(u[0]), 0.001), (h / 2 + 0.09) / max(abs(u[1]), 0.001))
    return fleche(a + t * u, b - t * u, couleur, e) if pointe else segment(a + t * u, b - t * u, couleur, e)


def reseau(f, X, Y, couleur=GRIS, r=0.05):
    """Les points à coordonnées entières ; f donne la place du point (x, y)."""
    return VGroup(*[Dot(f(x, y), radius=r, color=couleur) for x in X for y in Y]).couche("courbe")
