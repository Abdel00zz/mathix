#! description {Une tasse en pâte à modeler se remplit, s'arrondit et devient un anneau. Le trou de l'anse est resté ouvert. Une boule, elle, n'a pas de trou.}
R, E, H, FOND = 1.15, 0.2, 1.3, -1.08
ANSE = 0.21


def plume(bord, x):
    """Un point de la ligne brisée `bord`, à la longueur x."""
    for i in range(len(bord) - 1):
        a, b = bord[i], bord[i + 1]
        l = np.sqrt((b[0] - a[0]) ** 2 + (b[1] - a[1]) ** 2)
        if x <= l or i == len(bord) - 2:
            q = min(max(x / l, 0.0), 1.0)
            return a[0] + q * (b[0] - a[0]), a[1] + q * (b[1] - a[1])
        x -= l


def adoucis(bord, n):
    """n points du profil, régulièrement espacés, aux angles arrondis."""
    long = sum(np.sqrt((b[0] - a[0]) ** 2 + (b[1] - a[1]) ** 2) for a, b in zip(bord, bord[1:]))
    l = [plume(bord, long * i / 400) for i in range(401)]
    w = 0.16 / long * 400
    sortie = []
    for i in range(n + 1):
        x = y = 0.0
        for j in range(-4, 5):
            k = min(max(i / n * 400 + j * w / 4, 0.0), 400.0)
            a = int(k)
            b = min(a + 1, 400)
            x += (l[a][0] * (b - k) + l[b][0] * (k - a) if b > a else l[a][0]) / 9
            y += (l[a][1] * (b - k) + l[b][1] * (k - a) if b > a else l[a][1]) / 9
        sortie.append((x, y))
    sortie[0], sortie[n] = (0.0, l[0][1]), (0.0, l[400][1])
    return sortie


def entre(l, x):
    k = min(max(x, 0.0), 1.0) * (len(l) - 1)
    a = min(int(k), len(l) - 2)
    q = k - a
    return l[a][0] + q * (l[a + 1][0] - l[a][0]), l[a][1] + q * (l[a + 1][1] - l[a][1])


CREUSE = adoucis([(0, FOND), (R - E, FOND), (R - E, H), (R, H), (R, -H), (0, -H)], 120)
PLEINE = adoucis([(0, H), (R, H), (R, -H), (0, -H)], 120)
JOUE = 0.75  # la tasse est décalée vers la gauche : l'ensemble est centré


def corps(plein):
    """La tasse sans son anse. Son fond monte de `plein`, de 0 à 1, jusqu'au bord."""
    n = 120
    dedans = [i for i in range(n + 1) if CREUSE[i][0] < R - 0.6 * E and CREUSE[i][1] > FOND - 0.05 and i < 70]

    def point(s, a):
        i = int(np.round(s * n))
        x, y = CREUSE[i]
        if i <= dedans[-1]:
            y = y + plein * (H - y)
        return np.array([x * np.cos(a) - JOUE, x * np.sin(a), y])
    return Surface(point, u_range=[0, 1], v_range=[0, TAU], lisse=True, resolution=(n, 72), fill_color=CORDE, stroke_opacity=0, contour=0)


K = np.tan(29 * DEGREES / 2)
S = 2.05


def paroi(s, v):
    """La tasse pleine, rayée de cercles qui partent d'une attache de l'anse et finissent à l'autre."""
    e = np.exp(s)
    wx, wy = e * np.cos(v), e * np.sin(v)
    nx, ny, dx, dy = -K * wy, K * (1 + wx), 1 - wx, -wy
    N, D = nx * nx + ny * ny, dx * dx + dy * dy
    a, b, c = (D - N) / (N + D), 2 * (nx * dx + ny * dy) / (N + D), 2 * (ny * dx - nx * dy) / (N + D)
    x, y = entre(PLEINE, np.arccos(min(max(c, -1.0), 1.0)) / PI)
    q = np.sqrt(a * a + b * b) + 1e-9
    return np.array([x * a / q - JOUE, x * b / q, y])


HAUTE = paroi(-S, 0)[2] * 0.5 + paroi(-S, PI)[2] * 0.5  # le milieu d'une attache


def prise(h, v):
    """L'anse, de l'attache du bas à celle du haut."""
    a = PI * h
    x, z = 0.95 * np.sin(a), -HAUTE * np.cos(a)
    ox, oz = np.sin(a) * HAUTE, -np.cos(a) * 0.95
    l = np.sqrt(ox * ox + oz * oz)
    q = np.array([R - JOUE - 0.04 + x + ANSE * np.cos(v) * ox / l, -ANSE * np.sin(v), z + ANSE * np.cos(v) * oz / l])
    m = min(h, 1 - h) / 0.22
    if m < 1:
        m = m * m * (3 - 2 * m)
        return q * m + paroi(S if h < 0.5 else -S, v) * (1 - m)
    return q


CORPS = 0.7


def pleine(u, v):
    w = v - 0.55 * np.sin(v)  # des mailles plus fines au dos de la tasse, là où l'arête du bord est loin des attaches
    q = 2 * u / CORPS - 1
    return paroi(S * (0.6 * q + 0.4 * q ** 3), w) if u < CORPS else prise((u - CORPS) / (1 - CORPS), w)


def anneau(u, v):
    a = PI + (u - CORPS / 2) * TAU
    w = v - 0.55 * np.sin(v)
    r = 1.42 + 0.6 * np.cos(w)
    return np.array([r * np.cos(a), -0.6 * np.sin(w), r * np.sin(a)])


def peau(f, debut=0, n=200, m=96):
    return Surface(f, u_range=[debut, 1], v_range=[0, TAU], lisse=True, resolution=(n, m), fill_color=CORDE, stroke_opacity=0, contour=0)


class Deformer(ThreeDScene):
    def construct(self):
        self.set_camera_orientation(phi=66 * DEGREES, theta=-72 * DEGREES, zoom=1.45 * TOUT)
        self.next_section("Voici une tasse en pâte à modeler. Poussons son fond vers le haut.")
        c, a = corps(0), peau(prise, 0, 60, 72)
        self.add(c, a)
        self.wait(1.4)
        self.add_sound("glisse 1 4 2")
        self.play(Transform(c, corps(1)), run_time=2.2, rate_func=DOUX)

        self.next_section("Arrondissons le corps, épaississons l’anse. La tasse devient un anneau.")
        t = peau(pleine)
        self.remove(c, a)
        self.add(t)
        self.wait(0.3)
        self.add_sound("glisse 3 7 3")
        self.play(Transform(t, peau(anneau)), run_time=3.4, rate_func=DOUX)
        self.wait(1.2)

        self.next_section(r"\definition{Deux objets sont \textbf{équivalents} si l’un se déforme en l’autre, sans couper ni coller.}")
        self.add_sound("accord 1")
        self.move_camera(theta=-100 * DEGREES, run_time=2.6, rate_func=DOUX)
        self.wait(2.2)

        self.next_section("Le trou de l’anse est toujours là. On peut y passer un fil.")
        v = ValueTracker(0.02)
        fil = always_redraw(lambda: tube(lambda u: np.array([1.42 + 1.02 * np.cos(u + 1.9), 1.02 * np.sin(u + 1.9), 0.0]), 0.06, OR, n=90, m=12, fin=v.get_value(), contour=0))
        self.add(fil)
        self.add_sound("corde 4")
        self.play(v.animate.set_value(TAU), run_time=2.2, rate_func=DOUX)
        self.wait(1.4)

        self.next_section(r"\propriete{Une déformation ne crée pas de trou et n’en bouche \textbf{aucun}.}")
        self.add_sound("accord 3")
        self.move_camera(theta=-72 * DEGREES, run_time=2.4, rate_func=DOUX)
        self.wait(1.8)

        self.next_section("Une boule n’a pas de trou. Elle n’est pas équivalente à un anneau.")
        d = ou(2.25, 1.75)
        b = Sphere(radius=1.35 if not HAUT else 1.15, lisse=True, resolution=(72, 36), fill_color=OR, stroke_opacity=0, contour=0).shift(p(-d, 0, 0))
        self.play(FadeOut(fil), run_time=0.4)
        self.move_camera(zoom=1.2 * TOUT, added_anims=[t.animate.shift(p(d, 0, 0))], run_time=1.0, rate_func=DOUX)
        self.add_sound("goutte 3")
        self.play(FadeIn(b), run_time=0.7)
        self.wait(2.2)

        self.next_section("Et si l’anneau fait un nœud ?")
        self.play(FadeOut(b, t), run_time=0.6)
        n = tube(lambda u: 0.72 * trefle(u), 0.27)
        self.add_sound("souffle 2")
        self.play(FadeIn(n), run_time=0.8)
        self.move_camera(phi=20 * DEGREES, theta=-90 * DEGREES, zoom=1.35 * TOUT, run_time=2.0, rate_func=DOUX)
        self.wait(0.6)
