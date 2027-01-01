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


def case(x, y, l, h, couleur, clair=0.26):
    """Un morceau de rectangle : son coin bas gauche est en (x, y)."""
    return Rectangle(width=l, height=h, color=couleur, stroke_width=CONSTRUIT, fill_color=couleur, fill_opacity=clair).move_to(p(x + l / 2, y + h / 2))


# ---------- l'espace ----------
class Espace:
    """L'espace vu de loin. az fait tourner l'œil autour de la verticale, el l'élève ; le point O de l'espace est dessiné en C."""

    def __init__(self, C=ORIGIN, U=1.0, az=28, el=18, O=ORIGIN):
        self.C = C
        self.U = U
        self.O = O
        self.az = ValueTracker(az)
        self.el = ValueTracker(el)

    def oeil(self):
        """La direction qui va de l'espace vers l'œil."""
        a, e = self.az.get_value() * D, self.el.get_value() * D
        return p(np.cos(e) * np.cos(a), np.cos(e) * np.sin(a), np.sin(e))

    def ici(self, q):
        """La place, sur l'écran, d'un point de l'espace."""
        a, e = self.az.get_value() * D, self.el.get_value() * D
        x, y, z = q[0] - self.O[0], q[1] - self.O[1], q[2] - self.O[2]
        return self.C + self.U * p(y * np.cos(a) - x * np.sin(a), z * np.cos(e) - (x * np.cos(a) + y * np.sin(a)) * np.sin(e))


def vect(u, v):
    return p(u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])


def ligne3(S, P, couleur=IVOIRE, e=TRAIT, cache=None, clair=1.0):
    """Une ligne de l'espace ; ce que cache(q) déclare caché est dessiné en tirets pâles."""
    E = [S.ici(q) for q in P]
    if cache is None:
        return VMobject(stroke_color=couleur, stroke_width=e, stroke_opacity=clair, fill_opacity=0).set_points_as_corners(E)
    g, suite, vu, long = VGroup(), [E[0]], not cache(0.5 * (P[0] + P[1])), 0.0
    for i in range(1, len(P)):
        v = not cache(0.5 * (P[i - 1] + P[i]))
        plein_ici = v or long % 0.2 < 0.11
        avant = vu if v == vu else None
        if avant is None or (not v and not plein_ici):
            if len(suite) > 1:
                g.add(VMobject(stroke_color=couleur, stroke_width=e if vu else CONSTRUIT, stroke_opacity=clair if vu else 0.5 * clair, fill_opacity=0).set_points_as_corners(suite))
            suite = [E[i - 1]]
        vu = v
        if plein_ici:
            suite.append(E[i])
        else:
            suite = [E[i]]
        long += np.linalg.norm(E[i] - E[i - 1])
    if len(suite) > 1:
        g.add(VMobject(stroke_color=couleur, stroke_width=e if vu else CONSTRUIT, stroke_opacity=clair if vu else 0.5 * clair, fill_opacity=0).set_points_as_corners(suite))
    return g


def droite3(S, a, b, couleur=IVOIRE, e=TRAIT, cache=None, clair=1.0, n=60):
    """Un segment de l'espace."""
    return ligne3(S, [a + (b - a) * i / n for i in range(n + 1)] if cache else [a, b], couleur, e, cache, clair)


def tirets3(S, a, b, couleur=GRIS, e=CONSTRUIT):
    return tirets(S.ici(a), S.ici(b), couleur, e)


def fleche3(S, a, b, couleur=CIEL, e=6, l=0.29):
    return fleche(S.ici(a), S.ici(b), couleur, e, l)


def point3(S, q, couleur=CORAIL, r=0.1):
    return point(S.ici(q), couleur, r)


def lettre3(S, tex, couleur, q, d, r=0.1):
    return lettre(tex, couleur, S.ici(q), d, r)


def coins(c, u, v, a, b):
    return [c + a * u + b * v, c - a * u + b * v, c - a * u - b * v, c + a * u - b * v]


def plan3(S, c, u, v, a, b, couleur=CIEL, clair=0.17, cache=None, trame=True):
    """Un morceau de plan, de centre c : a le long de u, b le long de v, et un quadrillage très pâle."""
    K = coins(c, u, v, a, b)
    g = VGroup(plein([S.ici(q) for q in K], couleur, clair).couche("aire"))
    if trame:
        g.add(VGroup(*[droite3(S, c + i * u - b * v, c + i * u + b * v, couleur, 1.4, None, 0.28) for i in range(int(np.ceil(-a + 0.01)), int(np.floor(a - 0.01)) + 1)],
                     *[droite3(S, c - a * u + j * v, c + a * u + j * v, couleur, 1.4, None, 0.28) for j in range(int(np.ceil(-b + 0.01)), int(np.floor(b - 0.01)) + 1)]))
    for i in range(4):
        g.add(droite3(S, K[i], K[(i + 1) % 4], couleur, CONSTRUIT, cache))
    return g


def derriere_boule(S, c, R):
    w = S.oeil()

    def cache(q):
        d = q - c
        b = np.dot(d, w)
        h = R * R - (np.dot(d, d) - b * b)
        return bool(h > 1e-9 and b < np.sqrt(h) - 0.05 * R)
    return cache


def derriere_plan(S, c, u, v, a, b):
    w, n = S.oeil(), vect(u, v)
    k = np.dot(w, n)

    def cache(q):
        if abs(k) < 1e-6:
            return False
        t = np.dot(c - q, n) / k
        h = q + t * w - c
        return bool(t > 1e-3 and abs(np.dot(h, u)) < a and abs(np.dot(h, v)) < b)
    return cache


def boule(S, c, R, couleur=CIEL, clair=1.0):
    """Une sphère : une lumière douce venue d'en haut à gauche, et son contour."""
    o, r = S.ici(c), S.U * R
    n = 16
    g = VGroup(*[Dot(o + r * 0.4 * i / n * p(-0.6, 0.8), radius=r * (1 - i / n), color=couleur, fill_opacity=(0.1 if i == 0 else 0.028) * clair) for i in range(n)]).couche("aire")
    return VGroup(g, Circle(radius=r, color=couleur, stroke_width=CONSTRUIT, stroke_opacity=clair).move_to(o))


def cercle3(S, c, u, v, r, couleur=CIEL, e=CONSTRUIT, cache=None, clair=1.0, n=120):
    """Le cercle de centre c et de rayon r, dans le plan des deux vecteurs unitaires et orthogonaux u et v."""
    return ligne3(S, [c + r * (np.cos(TAU * i / n) * u + np.sin(TAU * i / n) * v) for i in range(n + 1)], couleur, e, cache, clair)


def disque3(S, c, u, v, r, couleur=CORAIL, clair=0.2, n=72):
    return plein([S.ici(c + r * (np.cos(TAU * i / n) * u + np.sin(TAU * i / n) * v)) for i in range(n)], couleur, clair).couche("aire")


def droit3(S, c, u, v, couleur=OR, t=0.34, e=CONSTRUIT):
    """La marque d'un angle droit, dans le plan des deux directions u et v."""
    a, b = t * unite(u), t * unite(v)
    return ligne3(S, [c + a, c + a + b, c + b], couleur, e)


def angle3(S, c, u, v, r=0.9, couleur=OR, e=TRAIT, clair=0.2):
    """L'angle géométrique des deux directions u et v, marqué dans leur plan."""
    a = unite(u)
    w = v - np.dot(v, a) * a
    b, t = unite(w), np.arctan2(np.linalg.norm(w), np.dot(v, a))
    A = [c + r * (np.cos(t * i / 32) * a + np.sin(t * i / 32) * b) for i in range(33)]
    return VGroup(plein([S.ici(c)] + [S.ici(q) for q in A], couleur, clair).couche("aire"), ligne3(S, A, couleur, e))


def axes3(S, x=3.0, y=3.0, z=3.0, base=True, clair=1.0, noms=True):
    """Le repère (O ; i ; j ; k) : trois axes fins, et les trois vecteurs de base."""
    g = VGroup()
    for q, n, b, d in ((p(x, 0, 0), "x", r"\vec i", p(-0.1, 0.3)), (p(0, y, 0), "y", r"\vec j", p(0.02, 0.34)), (p(0, 0, z), "z", r"\vec k", p(0.28, 0))):
        o, f = S.ici(ORIGIN), S.ici(q)
        if np.linalg.norm(f - o) < 0.15:
            continue
        u = unite(f - o)
        g.add(segment(o, f - 0.14 * u, GRIS, 2.4, clair), tete(f, u, GRIS, 0.19))
        if noms:
            g.add(nom(n, GRIS, f + 0.24 * u, PETIT))
        if base:
            v = S.ici(unite(q))
            g.add(fleche(o, v, IVOIRE, TRAIT, 0.2), nom(b, IVOIRE, 0.5 * (o + v) + d, PETIT))
    return g


def reperage(S, q, couleur=GRIS):
    """Les trois déplacements qui mènent de O au point q."""
    a, b = p(q[0], 0, 0), p(q[0], q[1], 0)
    return VGroup(tirets3(S, a, b, couleur), tirets3(S, p(0, q[1], 0), b, couleur), tirets3(S, b, q, couleur))


# La bille de l'énigme : sphère de centre Omega(2 ; 3 ; 4) et de rayon 3, posée sur le plan x + 2y + 2z - 7 = 0.
CENTRE, RAYON, CONTACT, NORMAL = p(2, 3, 4), 3.0, p(1, 1, 2), p(1, 2, 2)
PENTE = unite(p(2, 4, -5))    # la ligne de plus grande pente
TRAVERS = unite(p(2, -1, 0))  # l'horizontale du plan


def bille(S, couleur=CORAIL, plan=True, a=3.4, b=3.6):
    """La bille et son plan incliné, tels que l'œil les voit."""
    c = derriere_boule(S, CENTRE, RAYON)
    g = VGroup()
    if plan:
        g.add(plan3(S, CONTACT, PENTE, TRAVERS, a, b, CIEL, 0.17, c))
    g.add(boule(S, CENTRE, RAYON, couleur), cercle3(S, CENTRE, p(1, 0, 0), p(0, 1, 0), RAYON, couleur, CONSTRUIT, c, 0.55))
    return g


def effacer(scene, duree=0.4):
    scene.play(*[FadeOut(x) for x in scene.mobjects], run_time=duree)
