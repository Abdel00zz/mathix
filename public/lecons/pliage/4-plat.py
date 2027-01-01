#! description {Quatre plis partent du centre d'une feuille ronde. Elle se referme entièrement à plat : trois plis en creux, un pli en relief. En faisant le tour, 110 et 70 degrés avancent, 60 et 120 degrés reculent.}
ANGLES = [110, 60, 70, 120]  # 110 + 70 = 60 + 120 = 180 : la feuille peut se refermer à plat
DEBUT = [20, 130, 190, 260]  # la direction de chaque pli, quand la feuille est ouverte


def rayon(d):
    return p(np.cos(d * DEGREES), np.sin(d * DEGREES))


def plis(t):
    """Les quatre plis dans l'espace quand le premier est plié d'un angle t. Les quatre angles de papier ne changent pas."""
    b, c = ANGLES[1] * DEGREES, ANGLES[2] * DEGREES
    r0, r1 = rayon(DEBUT[0]), rayon(DEBUT[1])
    r3 = tourne(rayon(DEBUT[3]), p(0, 0), r0, -t)
    # le troisième pli reste à l'angle b du deuxième et à l'angle c du quatrième : une équation, une position
    q = rayon(DEBUT[1] + 90)
    x, y = np.sin(b) * np.dot(q, r3), np.sin(b) * r3[2]
    k = (np.cos(c) - np.cos(b) * np.dot(r1, r3)) / np.sqrt(x * x + y * y)
    s = np.arctan2(y, x) + np.arccos(np.clip(k, -1, 1))
    return [r0, r1, np.cos(b) * r1 + np.sin(b) * (np.cos(s) * q + np.sin(s) * p(0, 0, 1)), r3]


class Plat(ThreeDScene):
    def construct(self):
        r = 2.15
        self.set_camera_orientation(phi=48 * DEGREES, theta=-60 * DEGREES, zoom=1.35 * TOUT)
        t = ValueTracker(0.001)

        def feuille():
            R = plis(t.get_value())
            return VGroup(*[secteur(R[i], R[(i + 1) % 4], ANGLES[i] * DEGREES, r) for i in range(4)])

        def traits(c, e=6):
            def f():
                R = plis(t.get_value())
                return VGroup(*[Line(ORIGIN, r * R[i], color=c[i], stroke_width=e) for i in range(4)])
            return f
        f = always_redraw(feuille)
        l = always_redraw(traits([IVOIRE] * 4, 4))
        self.next_section("Quatre plis partent d’un même point. Cette feuille se referme entièrement à plat.")
        self.add(f, l)
        self.wait(1.4)
        self.add_sound("glisse 2 6 4")
        self.play(t.animate.set_value(PI - 0.09), run_time=3.2, rate_func=DOUX)
        self.wait(0.8)

        self.next_section(r"\definition{Un pli en relief est un pli \textbf{montagne}. Un pli en creux est un pli \textbf{vallée}.}")
        self.add_sound("glisse 6 3 3")
        self.play(t.animate.set_value(0.62), run_time=1.8, rate_func=DOUX)
        m = always_redraw(traits([CORAIL, CORAIL, OR, CORAIL], 8))
        self.remove(l)
        self.add(m)
        self.add_sound("cloche 3")
        self.move_camera(theta=-20 * DEGREES, run_time=2.4, rate_func=DOUX)
        self.wait(0.6)

        self.next_section("Comptons ici : trois vallées corail, une montagne dorée.")
        self.move_camera(theta=-60 * DEGREES, run_time=1.8, rate_func=DOUX)
        self.wait(1.0)

        self.next_section(r"\propriete{Autour d’un point plié à plat, montagnes et vallées diffèrent toujours de \textbf{deux}.}")
        self.add_sound("accord 3")
        self.play(t.animate.set_value(PI - 0.09), run_time=2.0, rate_func=DOUX)
        self.play(t.animate.set_value(0.001), run_time=2.0, rate_func=DOUX)

        self.next_section("Faisons le tour du point plié. On avance d’un angle, puis on recule du suivant.")
        self.move_camera(phi=0, theta=-90 * DEGREES, zoom=1.4 * TOUT, run_time=0.9, rate_func=DOUX)
        self.remove(m)
        self.add(l)
        for i in range(4):
            c = OR if i % 2 == 0 else CORAIL
            a = Arc(radius=0.62 + 0.0 * i, start_angle=DEBUT[i] * DEGREES + 0.05, angle=ANGLES[i] * DEGREES - 0.1, color=c, stroke_width=8).shift(SUR)
            self.add_sound(f"cloche {4 if i % 2 == 0 else 2}")
            self.play(Create(a), FadeIn(lettre(rf"{ANGLES[i]}^\circ", 40, IVOIRE, 1.22 * rayon(DEBUT[i] + ANGLES[i] / 2))), run_time=0.75)
        self.wait(0.8)

        self.next_section("On revient au départ : les avancées et les reculs sont donc égaux.")
        self.wait(3.2)

        self.next_section(r"\propriete{Prenons un angle sur deux : leur somme vaut \textbf{$180^\circ$}.}")
        self.add_sound("accord 5")
        self.wait(3.8)
