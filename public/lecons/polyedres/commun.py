from manim import *

# Le lecteur écrit True ici quand l'écran est plus haut que large : la scène se recompose, la durée ne change pas.
HAUT = False
# Et ici la largeur de l'image, en unités : elle suit la forme de l'écran, d'un bord à l'autre.
LARGE = 12.8
config.frame_width = 8.0 if HAUT else LARGE
config.frame_height = 8.6 if HAUT else 7.2
TOUT = 0.8 if HAUT else 1.0

# Trois couleurs, trois comptes : les sommets sont dorés, les arêtes ivoire, les faces bleues. Le corail montre ce qui change.
FACE = "#4FA9E3"
OR = "#FFD075"
IVOIRE = "#FFF6E2"
CORAIL = "#FF8E78"
NUIT = "#17356B"
DOUX = rate_functions.ease_in_out_sine
PHI = (1 + np.sqrt(5)) / 2


def p(x, y, z=0.0):
    return np.array([x, y, z])


def ou(large, haut):
    return haut if HAUT else large


def unite(v):
    return v / np.linalg.norm(v)


# ---------- les solides ----------
def face(P, n):
    """Les sommets de P les plus loin dans la direction n, rangés autour de la face."""
    d = [float(np.dot(q, n)) for q in P]
    m = max(d)
    F = [i for i in range(len(P)) if d[i] > m - 1e-6]
    o = sum([P[i] for i in F]) / len(F)
    u = unite(P[F[0]] - o)
    v = np.cross(unite(n), u)
    return sorted(F, key=lambda i: float(np.arctan2(np.dot(P[i] - o, v), np.dot(P[i] - o, u))))


def aretes(F):
    """Chaque arête une seule fois, à partir des faces."""
    l = []
    for f in F:
        for i in range(len(f)):
            a, b = f[i], f[(i + 1) % len(f)]
            k = (min(a, b), max(a, b))
            if k not in l:
                l.append(k)
    return l


def tours(a, b):
    """Les douze points (0, ±a, ±b) et leurs permutations circulaires."""
    l = []
    for s in (1, -1):
        for t in (1, -1):
            l += [p(0, s * a, t * b), p(s * a, t * b, 0), p(t * b, 0, s * a)]
    return l


COINS = [p(x, y, z) for z in (-1, 1) for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
AXES = [p(1, 0, 0), p(-1, 0, 0), p(0, 1, 0), p(0, -1, 0), p(0, 0, 1), p(0, 0, -1)]
QUATRE = [p(1, 1, 1), p(1, -1, -1), p(-1, 1, -1), p(-1, -1, 1)]
ICO = tours(1, PHI)
DODE = COINS + tours(PHI, 1 / PHI)


def solide(P, N, r):
    """Un solide de rayon r : ses sommets, et ses faces dans les directions N."""
    k = r / np.linalg.norm(P[0])
    return [k * q for q in P], [face(P, n) for n in N]


def cube(r):
    return solide(COINS, AXES, r)


def tetraedre(r):
    return solide(QUATRE, [-q for q in QUATRE], r)


def octaedre(r):
    return solide(AXES, COINS, r)


def dodecaedre(r):
    return solide(DODE, ICO, r)


def icosaedre(r):
    return solide(ICO, DODE, r)


def pyramide(r):
    P = [p(r, r, -0.62 * r), p(-r, r, -0.62 * r), p(-r, -r, -0.62 * r), p(r, -r, -0.62 * r), p(0, 0, 0.95 * r)]
    return P, [[3, 2, 1, 0], [0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]]


def prisme(n, r, h):
    P = [p(r * np.cos(TAU * i / n + 0.4), r * np.sin(TAU * i / n + 0.4), z) for z in (-h, h) for i in range(n)]
    return P, [[n - 1 - i for i in range(n)], [n + i for i in range(n)]] + [[i, (i + 1) % n, n + (i + 1) % n, n + i] for i in range(n)]


# ---------- leur dessin ----------
def facette(P, couleur=FACE, clair=1.0):
    """Un polygone plat de trois à huit coins."""
    g = VGroup()
    for i in range(1, len(P) - 1, 2):
        a, b, c = P[0], P[i], P[i + 1]
        d = P[i + 2] if i + 2 < len(P) else c

        def f(u, v, a=a, b=b, c=c, d=d):
            return (a * (1 - u) + b * u) * (1 - v) + (d * (1 - u) + c * u) * v
        g.add(Surface(f, u_range=[0, 1], v_range=[0, 1], lisse=True, resolution=(1, 1), fill_color=couleur, fill_opacity=clair, stroke_opacity=0, contour=0))
    return g


def dessin(P, F, couleur=FACE, clair=1.0, trait=IVOIRE, e=4.0, c=ORIGIN):
    """Le solide entier, centré en c : ses faces, puis ses arêtes, un cheveu au-dessus."""
    couleurs = couleur if isinstance(couleur, list) else [couleur] * len(F)
    g = VGroup(*[facette([P[i] + c for i in f], k, clair) for f, k in zip(F, couleurs)])
    return VGroup(g, VGroup(*[Line(1.008 * P[a] + c, 1.008 * P[b] + c, color=trait, stroke_width=e) for a, b in aretes(F)]))


def perle(q, couleur=OR, r=0.09):
    return Sphere(center=q, radius=r, lisse=True, resolution=(10, 16), fill_color=couleur, stroke_opacity=0, contour=0)


def lettre(texte, taille, couleur, ici):
    return MathTex(texte, font_size=taille, color=couleur).move_to(ici).fix_orientation().couche("texte")
