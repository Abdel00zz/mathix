#! description {Une corde se noue, ses deux bouts se collent : c'est le nœud de trèfle. Une boucle très emmêlée se retire ensuite sur elle-même et devient un simple anneau.}
W = 0.33  # la demi-largeur de la boucle pliée en deux
D0 = 0.55
D1 = D0 + TAU - 0.75


def ame(u):
    """Le chemin que suit la boucle emmêlée : un trèfle ouvert."""
    return 0.88 * trefle(u)


def cote(u, y):
    """Le point à la distance y du chemin, sur le côté."""
    a = ame(u - 1e-3)
    b = ame(u + 1e-3)
    c = ame(u)
    x, z = b[0] - a[0], b[1] - a[1]
    l = np.sqrt(x * x + z * z)
    return np.array([c[0] - y * z / l, c[1] + y * x / l, c[2]])


def boucle(t, fin, rond):
    """Une boucle fermée le long du chemin, de D0 à fin. Avec rond = 1, c'est un cercle. Elle ne se coupe jamais."""
    q = (t / TAU) % 1.0
    # un aller, un demi-tour, un retour, un demi-tour : écrit sans test, le calcul reste rapide
    a = PI * np.clip(10 * q - 4, 0, 1)
    b = PI * np.clip(10 * q - 9, 0, 1)
    va = np.clip(2.5 * q, 0, 1) - np.clip(2.5 * q - 1.25, 0, 1)
    u = D0 + (fin - D0) * va + W / 2.5 * (np.sin(a) - np.sin(b))
    y = W * (np.cos(a) - np.cos(b) + 1)
    c = cote(u, y)
    if rond > 0:
        n = cote(D0, 1.0) - ame(D0)
        a = TAU * (q - 0.2)
        k = np.array([2.05 * (np.cos(a) * n[0] + np.sin(a) * n[1]), 2.05 * (np.cos(a) * n[1] - np.sin(a) * n[0]), 0.0])
        c = c * (1 - rond) + k * rond
    return c


class Noeud(ThreeDScene):
    def construct(self):
        self.set_camera_orientation(phi=38 * DEGREES, theta=-78 * DEGREES, zoom=1.3 * TOUT)
        r = 0.26

        def corde(u):
            return 0.78 * trefle(u + 0.9)

        self.next_section("Nouons une corde, puis collons ses deux bouts.")
        v = ValueTracker(0.35)
        g = always_redraw(lambda: tube(corde, r, fin=v.get_value(), contour=0))
        bouts = always_redraw(lambda: VGroup(*[Sphere(radius=1.16 * r, lisse=True, resolution=(32, 16), fill_color=OR, stroke_opacity=0, contour=0).shift(corde(u)) for u in (0, v.get_value())]))
        self.add(g, bouts)
        self.add_sound("glisse 1 5 3")
        self.play(v.animate.set_value(TAU - 0.42), run_time=3.4, rate_func=DOUX)
        self.wait(0.4)
        self.add_sound("goutte 6")
        self.play(v.animate.set_value(TAU), run_time=0.9, rate_func=DOUX)
        t = tube(corde, r, contour=0)
        self.remove(g)
        self.add(t)
        self.play(FadeOut(bouts), run_time=0.4)

        self.next_section(r"\definition{Un \textbf{nœud} est une courbe fermée de l’espace, qui ne se recoupe pas.}")
        self.add_sound("accord 1")
        self.move_camera(theta=-20 * DEGREES, phi=52 * DEGREES, run_time=3.6, rate_func=DOUX)
        self.wait(0.8)

        self.next_section("Celui-ci est le nœud de trèfle. L’anneau simple est le nœud trivial.")
        d = ou(2.6, 0)
        h = ou(0, 1.9)
        k = ou(0.8, 0.72)
        o = tube(lambda u: np.array([1.45 * np.cos(u) + d, 1.45 * np.sin(u) - h, 0.0]), r, n=96, contour=0)
        self.move_camera(theta=-90 * DEGREES, phi=22 * DEGREES, zoom=ou(1.2, 0.8), added_anims=[t.animate.scale(k).shift(p(-d, h, 0))], run_time=1.6, rate_func=DOUX)
        self.add_sound("cloche 5")
        self.play(FadeIn(o), run_time=0.7)
        self.wait(1.9)

        self.next_section("Voici une boucle très emmêlée. Est-elle vraiment nouée ?")
        self.play(FadeOut(t, o), run_time=0.5)
        fin = ValueTracker(D1)
        rond = ValueTracker(0)
        m = always_redraw(lambda: tube(lambda u: boucle(u, fin.get_value(), rond.get_value()), 0.15, n=200, m=14, contour=0))
        self.move_camera(phi=26 * DEGREES, theta=-84 * DEGREES, zoom=1.12 * TOUT, run_time=0.3)
        self.add_sound("souffle 2")
        self.play(FadeIn(m), run_time=0.7)
        self.wait(2.8)

        self.next_section("Tirons sur un bout. Elle se défait sans couper : c’était le nœud trivial.")
        self.add_sound("glisse 6 2 4")
        self.play(fin.animate.set_value(D0 + 0.12), run_time=4.4, rate_func=DOUX)
        self.add_sound("goutte 4")
        self.play(rond.animate.set_value(1), run_time=1.2, rate_func=DOUX)
        self.wait(0.6)

        self.next_section(r"\attention{Une corde emmêlée n’est pas toujours \textbf{nouée}.}")
        self.add_sound("grave")
        self.wait(3.4)

        self.next_section("Le trèfle, lui, résiste. Comment prouver qu’il ne se défait jamais ?")
        t = tube(lambda u: 0.78 * trefle(u) + p(-d, h, 0), r, contour=0)
        o = tube(lambda u: np.array([1.45 * np.cos(u) + d, 1.45 * np.sin(u) - h, 0.0]), r, n=96, contour=0)
        self.play(FadeOut(m), FadeIn(o, t), run_time=0.8)
        self.move_camera(zoom=ou(1.1, 0.8), run_time=0.6, rate_func=DOUX)
        self.wait(2.6)
