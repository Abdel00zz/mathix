from manim import *

# Le lecteur écrit True ici quand l'écran est plus haut que large : la scène se recompose, la durée ne change pas.
HAUT = False
# Et ici la largeur de l'image, en unités : elle suit la forme de l'écran, d'un bord à l'autre.
LARGE = 12.8
config.frame_width = 8.0 if HAUT else LARGE
config.frame_height = 8.6 if HAUT else 7.2
TOUT = 0.72 if HAUT else 1.0

# La corde est bleue. L'or et le corail ne servent qu'à distinguer : un brin, un croisement, une couleur du coloriage.
CIEL = "#79DAF5"
CORDE = "#4FB4E8"
OR = "#FFD075"
CORAIL = "#FF8E78"
IVOIRE = "#FFF6E2"
GRIS = "#A3B5D0"
TRAIT = 12.0
DOUX = rate_functions.ease_in_out_sine


def p(x, y, z=0.0):
    return np.array([x, y, z])


def ou(large, haut):
    return haut if HAUT else large


def lettre(texte, taille, couleur, ici):
    return MathTex(texte, font_size=taille, color=couleur).move_to(ici).couche("texte")


def etoile(a, couleur, r=0.12):
    return Dot(a, radius=r, color=couleur).set_glow(0.24, 0.46).couche("devant")


def lisse(x):
    x = np.clip(x, 0, 1)
    return x * x * (3 - 2 * x)


# ---------- les nœuds, en formules ----------
def trefle(t):
    return np.array([np.sin(t) + 2 * np.sin(2 * t), np.cos(t) - 2 * np.cos(2 * t), -np.sin(3 * t)])


# Le nœud de huit, dans une position détendue : ses coefficients de Fourier, x, y, z en cosinus puis en sinus.
HUIT = [
    (0, -0.049, 0, 0, 0, 0),
    (0, -0.521, -0.057, 0.505, 0.005, -0.431),
    (-0.001, 0.053, 0.001, 0.062, -0.01, 1.008),
    (0.001, -0.594, -0.06, 0.493, 0.004, -0.421),
    (0, -0.001, -0.001, 0.044, -0.008, 0.784),
    (0, 0.127, 0.008, -0.155, -0.001, 0.109),
    (0.001, 0.01, 0, -0.027, 0.005, -0.304),
    (-0.001, -0.02, 0, 0.054, -0.001, -0.038),
    (0.001, -0.024, 0, 0.019, 0, 0),
    (0, 0.016, 0, -0.019, 0, 0),
]


def huit(t):
    return sum(np.array([c[d] * np.cos(k * t) + c[d + 3] * np.sin(k * t) for d in range(3)]) for k, c in enumerate(HUIT))


def cinq(t):
    r = 2 + 0.62 * np.cos(5 * t)
    return np.array([r * np.cos(2 * t), r * np.sin(2 * t), np.sin(5 * t)])


# ---------- la corde, en volume ----------
def tube(f, r, couleur=CORDE, n=200, m=20, fin=TAU, debut=0, **k):
    """Une corde lisse de rayon r autour de la courbe f. La courbe n'est jamais verticale."""
    def point(u, v):
        a = f(u - 1e-3)
        b = f(u + 1e-3)
        c = f(u)
        tx, ty, tz = b[0] - a[0], b[1] - a[1], b[2] - a[2]
        l = np.sqrt(tx * tx + ty * ty)
        nx, ny = -ty / l, tx / l
        q = np.sqrt(tx * tx + ty * ty + tz * tz)
        x, y = r * np.cos(v), r * np.sin(v)
        return np.array([c[0] + x * nx - y * tz * ny / q, c[1] + x * ny + y * tz * nx / q, c[2] + y * (tx * ny - ty * nx) / q])
    return Surface(point, u_range=[debut, fin], v_range=[0, TAU], lisse=True, resolution=(n, m), fill_color=couleur, stroke_opacity=0, **{"contour": 1.8, **k})


# ---------- le dessin à plat : le trait du dessous est coupé ----------
def points(f, n=300, fin=TAU, k=1.0):
    """n points d'une courbe fermée, avec leur hauteur."""
    q = np.array(f(np.linspace(0, fin, n + 1)[:-1])).T
    return q * np.array([k, k, 1.0])


def dessus(Q, X, h, proche=None):
    """Négatif là où un point de Q est caché : une partie de X passe au-dessus, à moins de h."""
    x = Q[:, 0][:, None] - X[:, 0][None, :]
    y = Q[:, 1][:, None] - X[:, 1][None, :]
    z = X[:, 2][None, :] - Q[:, 2][:, None]
    k = np.clip((z - 0.2) / 0.3, 0, 1)
    if proche is not None:
        k = k * proche
    return (np.sqrt(x * x + y * y) + np.where(k > 0, -h * k, 9.0)).min(axis=1)


def loin(P, h, ferme):
    """0 pour deux points voisins le long de la même courbe, 1 dès qu'ils sont loin l'un de l'autre."""
    Q = np.roll(P, -1, axis=0) - P
    l = np.sqrt(Q[:, 0] ** 2 + Q[:, 1] ** 2)
    s = np.cumsum(l) - l
    d = np.abs(s[:, None] - s[None, ::2])
    h = max(h, 0.01)
    if ferme:
        d = np.minimum(d, l.sum() - d)
    return np.clip(d / h - 1.6, 0, 1)


def morceaux(P, g, ferme=True):
    """Les brins visibles de P. Chaque coupure tombe juste, entre deux points."""
    n = len(P)
    if g.min() > 0:
        return [np.concatenate([P, P[:1]])] if ferme else [P]
    vu = (g > 0).tolist()
    g = g.tolist()

    def bord(i, j):
        return P[i] + (P[j] - P[i]) * g[i] / (g[i] - g[j])
    sortie = []
    for s in range(n):
        if not vu[s] or (vu[s - 1] and (ferme or s > 0)):
            continue
        l = [] if s == 0 and not ferme else [bord(s - 1, s)]
        i = s
        while vu[i % n] and (ferme or i < n):
            l.append(P[i % n])
            i += 1
        if ferme or i < n:
            l.append(bord((i - 1) % n, i % n))
        sortie.append(np.array(l))
    return sortie


def trait(P, couleur=CORDE, e=TRAIT):
    P = np.array(P) * np.array([1.0, 1.0, 0.0])
    return VMobject(stroke_color=couleur, stroke_width=e, fill_opacity=0).set_points_as_corners(P).couche("courbe")


def dessin(courbes, h=0.2, e=TRAIT):
    """Le dessin de plusieurs courbes : (points, couleur, fermée). Une liste de couleurs donne une couleur à chaque brin."""
    # un point sur deux suffit pour ce qui passe au-dessus : deux fois moins de calculs
    g = VGroup()
    for k, (P, couleur, ferme) in enumerate(courbes):
        v = dessus(P, P[::2], h, loin(P, h, ferme))
        for j, c in enumerate(courbes):
            if j != k:
                v = np.minimum(v, dessus(P, c[0][::2], h))
        for i, m in enumerate(morceaux(P, v, ferme)):
            g.add(trait(m, couleur[i % len(couleur)] if isinstance(couleur, list) else couleur, e))
    return g


def anneau_autour(q, r=0.34, couleur=OR):
    """Un cercle fin autour d'un croisement."""
    return Circle(radius=r, color=couleur, stroke_width=3.2).move_to(p(q[0], q[1])).couche("devant")


def croisements(P):
    """Les croisements d'une courbe fermée : place, puis rang du brin du dessus et rang du brin du dessous."""
    n = len(P)
    A = P
    B = np.roll(P, -1, axis=0)
    x, y = B[:, 0] - A[:, 0], B[:, 1] - A[:, 1]
    d = x[:, None] * y[None, :] - y[:, None] * x[None, :]
    d = np.where(np.abs(d) < 1e-12, 1e-12, d)
    ax, ay = A[:, 0][None, :] - A[:, 0][:, None], A[:, 1][None, :] - A[:, 1][:, None]
    s = (ax * y[None, :] - ay * x[None, :]) / d
    r = (ax * y[:, None] - ay * x[:, None]) / d
    sortie = []
    for i, j in np.argwhere((s >= 0) & (s < 1) & (r >= 0) & (r < 1)).tolist():
        if i < j and j - i > 1 and (i > 0 or j < n - 1):
            haut = P[i][2] > P[j][2]
            sortie.append((p(*(A[i] + s[i, j] * (B[i] - A[i]))[:2]), i if haut else j, j if haut else i))
    return sortie


def brins(P, h=0.24, e=TRAIT, couleur=CORDE):
    """Les brins d'un nœud, un trait par brin, dans l'ordre où on les parcourt."""
    return [trait(m, couleur, e) for m in morceaux(P, dessus(P, P[::2], h, loin(P, h, True)))]
