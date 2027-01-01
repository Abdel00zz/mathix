#! description {Une feuille de papier se plie quand on l'enroule autour d'une balle. La peau de la balle, mise à plat, se déchire. Un cylindre, lui, se déroule en rectangle.}
class Feuille(ThreeDScene):
    def construct(self):
        self.set_camera_orientation(phi=62 * DEGREES, theta=-58 * DEGREES, zoom=TOUT)
        R = 1.95
        balle = boule(R, 1.0, grille=None)
        pose = ValueTracker(0)

        def papier(x, y):
            # Le papier garde ses longueurs le long des rayons ; ce qui est en trop autour se soulève en plis.
            t = max(pose.get_value(), 1e-3)
            k = t / (R + 0.04)
            d = np.sqrt(x * x + y * y) + 1e-9
            a = np.arctan2(y, x)
            loin = np.sin(d * k) / k
            trop = max(0.0, d - loin)
            pli = 0.30 * trop * (1 + np.cos(16 * a + 1.4 * np.sin(3 * a))) * min(1.0, 1.4 * t)
            r = loin + pli * np.sin(min(d * k, 1.7))
            z = R + 0.04 - (1 - np.cos(d * k)) / k + pli * np.cos(d * k) + 0.7 * (1 - t) ** 2
            return np.array([r * x / d, r * y / d, z])

        def feuille():
            return Surface(papier, u_range=[-3, 3], v_range=[-3, 3], lisse=True, resolution=(80, 80), grille=(10, 10), fill_color="#F7EBD0", verso="#D9C7A0", stroke_color="#8E7A4F", stroke_opacity=0.5, stroke_width=1.3, contour=1.8)

        self.next_section("Enveloppons une balle avec une feuille de papier.")
        f = always_redraw(feuille)
        self.add(balle, f)
        self.move_camera(theta=-70 * DEGREES, run_time=1.4, rate_func=DOUX)
        self.add_sound("glisse 6 2 3.2")
        self.play(pose.animate.set_value(1), run_time=3.4, rate_func=DOUX)

        self.next_section("Le papier fait des plis : au bord, il y en a trop.")
        self.add_sound("cloche 2")
        self.move_camera(phi=78 * DEGREES, theta=-20 * DEGREES, run_time=3.4, rate_func=DOUX)
        self.wait(0.6)

        self.next_section("Et dans l’autre sens ? Mettons la peau de la balle à plat.")
        plat = ValueTracker(0)
        N = 12

        def quartier(k):
            c = (1 - plat.get_value()) / R + 1e-4
            t = plat.get_value()

            def peau(d, v):
                # La largeur vraie du quartier est gardée : à plat, elle ne remplit plus le tour.
                a = R * v
                loin = np.sin(a * c) / c
                e = d * np.sin(v) * R / max(loin, 1e-6)
                b = TAU * k / N + e
                return np.array([loin * np.cos(b), loin * np.sin(b), R * (1 - t) - (1 - np.cos(a * c)) / c])
            return Surface(peau, u_range=[-PI / N, PI / N], v_range=[0.02, 1.95], lisse=True, resolution=(6, 30), fill_color=EAU if k % 2 else "#58B4E8", verso="#9AD3F2", stroke_color=NUIT, contour=1.4)

        peau = always_redraw(lambda: VGroup(*[quartier(k) for k in range(N)]))
        self.remove(f)
        self.play(FadeOut(feuille()), FadeOut(balle), FadeIn(peau), run_time=0.8)
        self.move_camera(phi=40 * DEGREES, theta=-70 * DEGREES, run_time=1.2, rate_func=DOUX)
        self.add_sound("glisse 2 6 3")
        self.play(plat.animate.set_value(1), run_time=3.2, rate_func=DOUX)
        self.add_sound("grave")

        self.next_section(r"\propriete{Une sphère ne se met pas à plat : elle se \textbf{plie} ou se \textbf{déchire}.}")
        self.wait(4.2)

        self.next_section("Un cylindre, lui, se déroule sans pli ni déchirure.")
        tour = ValueTracker(0)
        r = 1.35
        rouleau = always_redraw(lambda: deroule(r, -1.3, 1.3, tour.get_value(), OR, rangs=4, verso="#E8B04A"))
        self.play(FadeOut(peau), run_time=0.5)
        self.move_camera(phi=70 * DEGREES, theta=-90 * DEGREES, run_time=0.1)
        self.play(FadeIn(rouleau), run_time=0.6)
        self.wait(0.5)
        self.add_sound("glisse 1 5 2.6")
        self.play(tour.animate.set_value(1), run_time=2.8, rate_func=DOUX)

        self.next_section(r"\propriete{Un cylindre déroulé est un \textbf{rectangle}. On sait calculer son aire.}")
        self.add_sound("accord 4")
        self.move_camera(phi=88 * DEGREES, run_time=1.2, rate_func=DOUX)
        self.wait(3.2)
