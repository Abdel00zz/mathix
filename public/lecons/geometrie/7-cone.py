#! description {Un cône est coupé par un plan qui se penche peu à peu. La caméra se place chaque fois face à la coupe. Le bord est un cercle, puis une ellipse, puis une parabole, puis une hyperbole.}
class Cone(ThreeDScene):
    def construct(self):
        al, H, k = 30 * D, 3.7, 1.15 * TOUT
        ta, co = np.tan(al), 1 / np.tan(al)
        o = p(0, 0, 1.95)  # la pointe
        pente, z0 = ValueTracker(0.0), ValueTracker(-1.75)

        def bouts():
            """Les deux bouts de la coupe, le long de sa pente."""
            q, z = np.tan(pente.get_value() * D), z0.get_value()
            haut = -z / (q + co)
            bas = z / (co - q) if q < co - 1e-6 else -99.0
            return max(bas, (-H - z) / q if q > 1e-6 else -99.0), haut, q, z

        def demi(x, q, z):
            return np.sqrt(max(((z + q * x) * ta) ** 2 - x * x, 0.0))

        def face():
            a, b, q, z = bouts()

            def f(u, v):
                x = (a + b) / 2 - (b - a) / 2 * np.cos(PI * u)
                return k * (p(x, demi(x, q, z) * v, z + q * x + 0.004) + o)
            return nappe(f, [0, 1], [-1, 1], OR, 1.0, (40, 10))

        def bord():
            a, b, q, z = bouts()
            X = [(a + b) / 2 - (b - a) / 2 * np.cos(PI * i / 60) for i in range(61)]
            P = [k * (p(x, demi(x, q, z), z + q * x + 0.012) + o) for x in X]
            Q = [k * (p(x, -demi(x, q, z), z + q * x + 0.012) + o) for x in X]
            return fil(Q[::-1] + P, IVOIRE, 6)

        def limite(s, q, z):
            """Jusqu'où descend la génératrice s avant de rencontrer la coupe (longueur en hauteur)."""
            n = 1 + q * ta * np.cos(s)
            return min(-z / n, H) if n > 1e-6 else H

        def bas_du_cone():
            a, b, q, z = bouts()

            def f(s, u):
                y = limite(s, q, z)
                y = y + (H - y) * u
                return k * (p(y * ta * np.cos(s), y * ta * np.sin(s), -y) + o)
            return nappe(f, [0, TAU], [0, 1], CIEL, 1.0, (96, 6))

        def haut_du_cone():
            a, b, q, z = bouts()

            def f(s, u):
                y = limite(s, q, z) * u
                return k * (p(y * ta * np.cos(s), y * ta * np.sin(s), -y) + o)
            return nappe(f, [0, TAU], [0, 1], IVOIRE, 0.2, (96, 6))
        socle = fil([k * (p(H * ta * np.cos(TAU * i / 72), H * ta * np.sin(TAU * i / 72), -H) + o) for i in range(73)], IVOIRE, 3)

        self.set_camera_orientation(phi=72 * D, theta=-90 * D, zoom=1)
        self.next_section("Coupons un cône bien à plat. Le bord de la coupe est un cercle.")
        entier = always_redraw(haut_du_cone)
        self.play(FadeIn(always_redraw(bas_du_cone)), FadeIn(entier), FadeIn(socle), run_time=0.7)
        self.add_sound("cloche 3")
        self.play(FadeIn(always_redraw(face)), FadeIn(always_redraw(bord)), run_time=0.7)
        self.move_camera(phi=20 * D, run_time=1.7, rate_func=DOUX)
        self.wait(1.2)

        self.next_section("Penchons la coupe, et gardons-la de face. Le cercle s’allonge : c’est une ellipse.")
        self.move_camera(phi=74 * D, run_time=1.2, rate_func=DOUX)
        self.add_sound("glisse 2 4 2")
        self.play(pente.animate.set_value(35), run_time=1.7, rate_func=DOUX)
        self.move_camera(phi=40 * D, theta=-172 * D, run_time=2.0, rate_func=DOUX)
        self.wait(1.4)

        self.next_section(r"\definition{Une \textbf{conique} est le bord d’une coupe plane d’un cône.}")
        self.move_camera(phi=66 * D, theta=-120 * D, run_time=2.0, rate_func=DOUX)
        self.wait(1.8)

        self.next_section("Coupons parallèlement au côté du cône. La courbe ne se referme plus : c’est une parabole.")
        self.move_camera(phi=88 * D, theta=-90 * D, added_anims=[pente.animate.set_value(60), z0.animate.set_value(-1.5)], run_time=1.9, rate_func=DOUX)
        self.add_sound("glisse 3 6 2")
        self.wait(0.9)
        self.move_camera(phi=64 * D, theta=-168 * D, run_time=1.9, rate_func=DOUX)
        self.wait(1.3)

        self.next_section("Penchons encore. La coupe atteint aussi le second cône : c’est une hyperbole, à deux branches.")
        q, z, h2 = np.tan(80 * D), -1.5, 2.2
        x1, x2 = -z / (q - co), (h2 - z) / q

        def cote(x):
            return np.sqrt(max(((z + q * x) * ta) ** 2 - x * x, 0.0))
        X = [x1 + (x2 - x1) * (i / 40) ** 2 for i in range(41)]
        m = k * 0.72
        dessus = VGroup(nappe(lambda s, u: k * (p(h2 * u * ta * np.cos(s), h2 * u * ta * np.sin(s), h2 * u) + o), [0, TAU], [0, 1], IVOIRE, 0.2, (72, 4)),
                        nappe(lambda u, v: k * (p(x1 + (x2 - x1) * u * u, cote(x1 + (x2 - x1) * u * u) * v, z + q * (x1 + (x2 - x1) * u * u)) + o), [0, 1], [-1, 1], OR, 1.0, (40, 10)),
                        fil([k * (p(x, cote(x), z + q * x) + o) for x in X[::-1]] + [k * (p(x, -cote(x), z + q * x) + o) for x in X] , IVOIRE, 6))
        self.move_camera(phi=80 * D, theta=-120 * D, zoom=0.68, frame_center=p(0, 0, 0.75 * k + 0.45), added_anims=[pente.animate.set_value(80)], run_time=1.6, rate_func=DOUX)
        self.add_sound("cloche 6")
        self.play(FadeIn(dessus), run_time=0.7)
        self.move_camera(phi=82 * D, theta=-176 * D, run_time=2.2, rate_func=DOUX)
        self.wait(1.8)

        self.next_section(r"\application{Une lampe à abat-jour éclaire un mur. Le bord de la lumière est une \textbf{hyperbole}.}")
        self.clear()
        self.set_camera_orientation(phi=0, theta=-90 * D, gamma=0, zoom=1, frame_center=ORIGIN)
        w, y0 = 4.3 * TOUT, 0.1

        def coupe(s):
            """La lumière sur le mur : une branche de l'hyperbole, au-dessus (s = 1) ou au-dessous (s = -1) de la lampe."""
            c = 1.0
            bord = [p(x, y0 + s * c * np.sqrt(1 + (x / 1.15) ** 2)) for x in [-3.2 * TOUT + 6.4 * TOUT * i / 96 for i in range(97)]]
            bord = [b for b in bord if abs(b[1]) <= 2.95]
            return plein([p(bord[0][0], s * 2.95), *bord, p(bord[-1][0], s * 2.95)], OR, 0.9)
        mur = plein([p(-w, -2.95), p(w, -2.95), p(w, 2.95), p(-w, 2.95)], "#1D3268")
        lampe = VGroup(plein([p(-0.5, y0 - 0.44), p(0.5, y0 - 0.44), p(0.5, y0 + 0.44), p(-0.5, y0 + 0.44)], CORAIL, 1.0, IVOIRE, 3), Line(p(0, y0 - 0.42), p(0, -2.95), color=IVOIRE, stroke_width=6))
        self.play(FadeIn(mur), FadeIn(lampe), run_time=0.6)
        self.add_sound("accord 4")
        self.play(FadeIn(coupe(1)), FadeIn(coupe(-1)), run_time=0.7)
        self.bring_to_front(lampe)
        self.wait(3.2)
