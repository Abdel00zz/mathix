#! description {Un voyageur part du pôle, descend à l'équateur, le suit sur un quart de tour, puis remonte. Son triangle a trois angles droits. Quand le triangle rapetisse et que la caméra s'approche, la somme des angles revient vers 180 degrés.}
class Globe(ThreeDScene):
    def construct(self):
        R = 2.75 * TOUT
        Px, Py, Pz = p(1, 0, 0), p(0, 1, 0), p(0, 0, 1)

        def arc(a, b, e=1.014, n=40):
            """Le plus court chemin de a à b, un cheveu au-dessus du globe."""
            w = np.arccos(min(max(float(np.dot(a, b)), -1.0), 1.0))
            return [R * e * (np.sin((1 - i / n) * w) * a + np.sin(i / n * w) * b) / np.sin(w) for i in range(n + 1)]

        def surface(A, B, C):
            return nappe(lambda u, v: 1.004 * R * unite(A * (1 - u) + u * (B * (1 - v) + C * v)), [0, 1], [0, 1], OR, 0.92, (24, 24)).couche("aire")

        def angle(A, B, C):
            t, s = unite(B - np.dot(B, A) * A), unite(C - np.dot(C, A) * A)
            return float(np.arccos(min(max(float(np.dot(t, s)), -1.0), 1.0))) / D

        def equerre(A, B, C, e=0.13):
            t, s = e * unite(B - np.dot(B, A) * A), e * unite(C - np.dot(C, A) * A)
            return fil([1.012 * R * unite(A + q) for q in (t, t + s, s)], CORAIL, 7).couche("courbe")
        globe = Sphere(radius=R, lisse=True, resolution=(48, 96), fill_color="#2F6FC4", stroke_opacity=0, contour=0).couche("fond")
        grille = VGroup(*[fil([1.002 * R * p(np.cos(a * D) * np.cos(s), np.cos(a * D) * np.sin(s), np.sin(a * D)) for s in [TAU * i / 96 for i in range(97)]], IVOIRE, 2, 0.35) for a in (-60, -30, 0, 30, 60)],
                        *[fil([1.002 * R * p(np.cos(s) * np.cos(a * D), np.cos(s) * np.sin(a * D), np.sin(s)) for s in [-PI / 2 + PI * i / 48 for i in range(49)]], IVOIRE, 2, 0.35) for a in range(0, 360, 30)]).couche("fond")
        self.set_camera_orientation(phi=28 * D, theta=-20 * D, zoom=1)
        self.next_section("Partons du pôle Nord, tout droit vers le sud, jusqu’à l’équateur.")
        self.play(FadeIn(globe), FadeIn(grille), run_time=0.7)
        s = ValueTracker(0.0)
        C = arc(Pz, Px) + arc(Px, Py)[1:] + arc(Py, Pz)[1:]

        def chemin():
            i = max(int(s.get_value()), 1)
            return VGroup(fil(C[:i + 1], OR, 9).couche("courbe"), Sphere(center=1.01 * C[i], radius=0.12, lisse=True, resolution=(10, 16), fill_color=CORAIL, stroke_opacity=0, contour=0))
        self.add(always_redraw(chemin))
        self.add_sound("glisse 5 3 2")
        self.move_camera(phi=76 * D, theta=-12 * D, added_anims=[s.animate.set_value(40)], run_time=2.8, rate_func=DOUX)

        self.next_section("Suivons l’équateur sur un quart de tour, puis remontons au pôle.")
        self.add_sound("glisse 3 4 2")
        self.move_camera(phi=70 * D, theta=78 * D, added_anims=[s.animate.set_value(80)], run_time=2.6, rate_func=DOUX)
        self.add_sound("glisse 3 6 2")
        self.move_camera(phi=50 * D, theta=45 * D, added_anims=[s.animate.set_value(120)], run_time=2.4, rate_func=DOUX)
        self.wait(0.3)

        self.next_section(r"\definition{Sur une sphère, le plus court chemin est un arc de \textbf{grand cercle}.}")
        tour = fil([1.006 * R * p(np.cos(TAU * i / 120), np.sin(TAU * i / 120), 0) for i in range(121)], IVOIRE, 6).couche("fond")
        self.add_sound("cloche 3")
        self.play(Create(tour), run_time=1.6)
        self.wait(2.6)

        self.next_section("Ce triangle a trois angles droits. Leur somme vaut $270^\\circ$.")
        g = VGroup(equerre(Px, Py, Pz), equerre(Py, Pz, Px), equerre(Pz, Px, Py))
        self.play(FadeOut(tour), FadeIn(surface(Px, Py, Pz)), run_time=0.6)
        for i in range(3):
            self.add_sound(f"goutte {3 + i}")
            self.play(Create(g[i]), run_time=0.45)
        self.wait(1.8)

        self.next_section("Rapetissons le triangle et approchons-nous. La somme redescend vers $180^\\circ$.")
        self.clear()
        self.add(globe, grille)
        G = unite(p(1, 1, 1))
        y = ValueTracker(1.0)  # la caméra grossit y fois, le triangle rapetisse d'autant

        def petit():
            A, B, K = [unite(G + (q - G) / y.get_value()) for q in (Px, Py, Pz)]
            t = angle(A, B, K) + angle(B, K, A) + angle(K, A, B)
            return VGroup(surface(A, B, K), *[fil(arc(a, b, 1.004), IVOIRE, 6).couche("courbe") for a, b in ((A, B), (B, K), (K, A))],
                          MathTex(f"{t:.0f}^\\circ", font_size=66 / y.get_value(), color=NUIT).move_to(1.03 * R * G).fix_orientation().couche("texte"))
        self.add(always_redraw(petit))
        self.add_sound("glisse 6 2 4")
        self.move_camera(phi=54.7 * D, theta=45 * D, zoom=8, frame_center=0.98 * R * G, added_anims=[y.animate.set_value(8)], run_time=4.2, rate_func=DOUX)
        self.wait(1.4)

        self.next_section(r"\attention{De près, la Terre paraît \textbf{plate}. La somme y semble égale à $180^\circ$.}")
        self.add_sound("grave")
        self.wait(4.0)

        self.next_section("Reculons : le triangle grandit, et la somme grandit avec lui.")
        self.add_sound("glisse 2 5 3")
        self.move_camera(phi=62 * D, theta=20 * D, zoom=1, frame_center=ORIGIN, added_anims=[y.animate.set_value(1.25)], run_time=3.0, rate_func=DOUX)
        self.wait(1.2)

        self.next_section(r"\propriete{Sur une sphère, la somme des angles d’un triangle \textbf{dépasse} toujours $180^\circ$.}")
        self.add_sound("accord 5")
        self.move_camera(theta=52 * D, run_time=4.4, rate_func=DOUX)
        self.wait(0.6)
