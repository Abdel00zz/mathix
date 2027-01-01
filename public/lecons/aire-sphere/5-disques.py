#! description {La sphère est partagée en quatre tranches de même hauteur. Chacune s'aplatit en un disque de rayon r : la sphère a l'aire de quatre disques.}
class Disques(ThreeDScene):
    def construct(self):
        self.set_camera_orientation(phi=66 * DEGREES, theta=-90 * DEGREES, zoom=TOUT)
        R = 1.32
        M = 14
        bas = -1.35
        x = [-4.2, -1.4, 1.4, 4.2] if not HAUT else [-4.6, -1.55, 1.55, 4.6]
        teintes = [CORAIL, OR, CIEL, MAUVE]
        ici = dans(0, 0, 1.25)

        def rond(k, plein=1.0):
            # Même grille que la tranche : le bord bas va au centre, et l'aire de chaque anneau est gardée.
            p = dans(x[k], 0, bas)
            return Surface(lambda u, v: p + dans(R * np.sqrt(v) * np.cos(u), R * np.sqrt(v) * np.sin(u)), u_range=[0, TAU], v_range=[0, 1], lisse=True, resolution=(96, M),
                           fill_color=teintes[k], fill_opacity=plein, stroke_color=NUIT, contour=2)

        def tranche(k):
            def f(u, v):
                h = -R + R * (k + v) / 2
                q = np.sqrt(max(0.0, R * R - h * h))
                return ici + dans(q * np.cos(u), q * np.sin(u), h)
            return Surface(f, u_range=[0, TAU], v_range=[0, 1], lisse=True, resolution=(96, M), fill_color=teintes[k], stroke_color=NUIT, contour=2)

        self.next_section(r"Un disque de rayon $r$ a pour aire $\pi r^2$. Combien en faut-il pour couvrir la sphère ?")
        s = boule(R, 0.55).shift(ici)
        self.add(s)
        anneaux = VGroup(*[Circle(radius=R, color=PALE, stroke_width=4).move_to(dans(x[k], 0, bas)) for k in range(4)])
        points = VGroup(*[lettre("?", 74, PALE, dans(x[k], 0, bas)) for k in range(4)])
        self.wait(1.0)
        for k in range(4):
            self.add_sound("cloche " + str(2 + k))
            self.play(Create(anneaux[k]), FadeIn(points[k]), run_time=0.55)
        self.wait(2.6)

        self.next_section("Coupons la sphère en quatre tranches de même hauteur.")
        g = VGroup(*[tranche(k) for k in range(4)])
        self.play(FadeOut(s), FadeIn(g), run_time=0.8)
        self.add_sound("glisse 2 6 1.2")
        self.play(*[g[k].animate.shift(0.16 * (k - 1.5) * OUT) for k in range(4)], run_time=1.2, rate_func=DOUX)
        self.wait(1.2)

        self.next_section(r"Aire d’une tranche : $2\pi r\times\dfrac{r}{2}=\pi r^2$. C’est exactement un disque.")
        for k in range(4):
            self.add_sound("goutte " + str(3 + k))
            self.play(Transform(g[k], rond(k)), FadeOut(points[k]), run_time=1.15, rate_func=DOUX)
        self.wait(0.6)

        self.next_section(r"\propriete{Une sphère a l’aire de quatre disques de même rayon : \textbf{$4\pi r^2$}.}")
        self.add_sound("accord 4")
        s = boule(R, 0.55).shift(ici)
        self.play(FadeIn(s), run_time=0.7)
        self.wait(3.4)

        self.next_section(r"\application{Un ballon de basket a pour rayon $12$ cm. Quelle est l’aire de sa surface ?}")
        self.play(FadeOut(g, anneaux, s), run_time=0.5)
        B = 2.3
        ballon = Sphere(radius=B, lisse=True, resolution=(96, 48), grille=(8, 2), fill_color="#F08A3C", stroke_color=NUIT, stroke_width=5, stroke_opacity=0.9, contour=3).rotate(0.5, axis=RIGHT)
        self.play(FadeIn(ballon, scale=0.7), run_time=0.7)
        self.play(Rotate(ballon, 0.8, axis=OUT), run_time=2.2, rate_func=DOUX)

        self.next_section(r"\ligne{A=4\pi r^2}{On part de la formule.}")
        self.add_sound("goutte 3")
        self.play(Rotate(ballon, 0.7, axis=OUT), run_time=2.0, rate_func=DOUX)

        self.next_section(r"\ligne{=4\pi\times 12^2}{On remplace le rayon par $12$.}")
        self.add_sound("goutte 4")
        self.play(Rotate(ballon, 0.7, axis=OUT), run_time=2.2, rate_func=DOUX)

        self.next_section(r"\ligne{=576\pi}{$12$ au carré vaut $144$, et quatre fois $144$ font $576$.}")
        self.add_sound("goutte 5")
        self.play(Rotate(ballon, 0.7, axis=OUT), run_time=2.6, rate_func=DOUX)

        self.next_section(r"\resultat{\approx 1\,810\ \text{cm}^2}{C’est presque trois feuilles A4.}")
        self.add_sound("accord 4")
        self.play(Rotate(ballon, 0.9, axis=OUT), run_time=3.2, rate_func=DOUX)

        self.next_section(r"\attention{Si le rayon double, l’aire est multipliée par \textbf{4}, et non par 2.}")
        self.play(FadeOut(ballon), run_time=0.4)
        petite = boule(0.95, 1.0, grille=(12, 8)).shift(dans(-3.0, 0, 0))
        grande = boule(0.95, 1.0, grille=(12, 8), couleur=CORAIL).shift(dans(1.7, 0, 0))
        n = [lettre("r", 62, CIEL, dans(-3.0, 0, -1.55)), lettre("2r", 62, CORAIL, dans(1.7, 0, -2.45))]
        self.play(FadeIn(petite, grande, n[0]), run_time=0.6)
        self.add_sound("glisse 1 5 1.6")
        self.play(grande.animate.scale(2), run_time=1.6, rate_func=DOUX)
        self.play(FadeIn(n[1]), run_time=0.4)
        self.wait(2.8)
