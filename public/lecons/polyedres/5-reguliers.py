#! description {Trois, quatre, puis cinq triangles se referment autour d'un sommet. Avec six, ils restent à plat. Trois carrés et trois pentagones se referment aussi. Il n'existe que cinq solides réguliers.}
def coiffe(n, k, x, s, c, couleur):
    """k polygones réguliers à n côtés autour d'un même sommet ; la première arête vient vers l'élève. x va de 0, posés à plat, à 1, refermés."""
    al = PI - TAU / n
    phi = al + x * (TAU / k - al)
    sb = np.sin(al / 2) / np.sin(phi / 2)
    cb = np.sqrt(max(0.0, 1 - sb * sb))
    e = [p(sb * np.cos(phi * i - PI / 2), sb * np.sin(phi * i - PI / 2), -cb) for i in range(k + 1)]
    haut = p(0, 0, 0.5 * s * cb)
    g = VGroup()
    for i in range(k):
        u = e[i]
        w = (e[i + 1] - np.cos(al) * u) / np.sin(al)
        q, P = p(0, 0), []
        for j in range(n):
            P.append(c + haut + s * (q[0] * u + q[1] * w))
            q = q + p(np.cos(TAU * j / n), np.sin(TAU * j / n))
        g.add(facette(P, couleur))
        o = p(0, 0, 0.012)
        for j in range(n):
            g.add(Line(P[j] + o, P[(j + 1) % n] + o, color=IVOIRE, stroke_width=4))
    g.add(perle(c + haut, OR, 0.1))
    return g


class Reguliers(ThreeDScene):
    def construct(self):
        self.set_camera_orientation(phi=66 * DEGREES, theta=-62 * DEGREES, zoom=1.25 * TOUT)
        P, F = octaedre(1.9)
        g = VGroup(dessin(P, F), VGroup(*[perle(q, OR, 0.1) for q in P]))
        self.next_section(r"\definition{Un polyèdre convexe est \textbf{régulier} si ses faces sont régulières et identiques, avec le même nombre à chaque sommet.}")
        self.play(FadeIn(g), run_time=0.6)
        self.play(Rotate(g, 1.2, axis=OUT, about_point=ORIGIN), run_time=5.2, rate_func=DOUX)
        self.play(FadeOut(g), run_time=0.3)

        self.next_section(r"Autour d’un sommet, il faut trois faces au moins, et moins de $360^\circ$.")
        self.clear()
        z = ou(1.0, 0.62)
        self.set_camera_orientation(phi=40 * DEGREES, theta=-90 * DEGREES, zoom=z)
        x = ValueTracker(0.0)
        X = [p(-4.3, 0), p(-1.35, 0), p(1.55, 0), p(4.4, 0)]
        s = 1.35
        l = always_redraw(lambda: VGroup(*[coiffe(3, k, x.get_value(), s, X[k - 3], FACE) for k in (3, 4, 5)]))
        six = coiffe(3, 6, 0, s, X[3], CORAIL)
        noms = [lettre(rf"{60 * k}^\circ", 40, CORAIL if k == 6 else IVOIRE, X[k - 3] + p(0, -2.15)) for k in (3, 4, 5, 6)]
        self.play(FadeIn(l), run_time=0.6)
        self.play(*[FadeIn(q) for q in noms[:3]], run_time=0.5)
        self.wait(2.4)

        self.next_section("Trois, quatre ou cinq triangles se referment. Six triangles restent à plat.")
        self.add_sound("glisse 2 6 3")
        self.play(x.animate.set_value(1.0), run_time=2.4, rate_func=DOUX)
        self.add_sound("grave")
        self.play(FadeIn(six, noms[3]), run_time=0.6)
        self.wait(1.8)

        self.next_section("Avec des carrés ou des pentagones, trois faces seulement. Trois hexagones sont déjà à plat.")
        self.play(FadeOut(l, six, *noms), run_time=0.3)
        self.clear()
        x.set_value(0.0)
        Y = [p(-3.7, 0), p(0, 0), p(3.9, 0)]
        m = always_redraw(lambda: VGroup(coiffe(4, 3, x.get_value(), 1.35, Y[0], FACE), coiffe(5, 3, x.get_value(), 1.05, Y[1], FACE)))
        h = coiffe(6, 3, 0, 0.95, Y[2], CORAIL)
        noms = [lettre(rf"{v}^\circ", 40, c, q + p(0, -2.35)) for v, c, q in ((270, IVOIRE, Y[0]), (324, IVOIRE, Y[1]), (360, CORAIL, Y[2]))]
        self.play(FadeIn(m, *noms[:2]), run_time=0.5)
        self.add_sound("glisse 2 5 3")
        self.play(x.animate.set_value(1.0), run_time=2.2, rate_func=DOUX)
        self.add_sound("grave")
        self.play(FadeIn(h, noms[2]), run_time=0.6)
        self.wait(1.8)

        self.next_section(r"\propriete{Il existe \textbf{cinq} polyèdres réguliers, et pas un de plus.}")
        self.clear()
        self.set_camera_orientation(phi=70 * DEGREES, theta=-90 * DEGREES, zoom=ou(1.0, 0.8))
        T = [(tetraedre(1.35), -2.6, 1.5), (cube(1.35), 0, 1.5), (octaedre(1.3), 2.6, 1.5), (dodecaedre(1.3), -1.4, -1.4), (icosaedre(1.3), 1.4, -1.4)]
        C = [p(a, 0, b) for q, a, b in T]
        t = VGroup(*[dessin(q[0], q[1], e=3.4, c=o) for (q, a, b), o in zip(T, C)])
        for i, q in enumerate(t):
            q.rotate(0.35 + 0.1 * i, axis=OUT, about_point=C[i])
        self.add_sound("accord 3")
        self.play(FadeIn(t, lag_ratio=0.2), run_time=1.2)
        self.play(*[Rotate(q, 0.9, axis=OUT, about_point=o) for q, o in zip(t, C)], run_time=3.6, rate_func=DOUX)

        self.next_section("On les appelle les solides de Platon.")
        self.add_sound("accord 5")
        self.play(*[Rotate(q, 0.9, axis=OUT, about_point=o) for q, o in zip(t, C)], run_time=3.2, rate_func=DOUX)
