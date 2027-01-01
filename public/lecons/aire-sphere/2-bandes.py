#! description {Une sphère de rayon r est coupée en bandes de même hauteur. Les bandes s'écartent, se multiplient et reviennent former la sphère.}
class Bandes(ThreeDScene):
    def construct(self):
        self.set_camera_orientation(phi=74 * DEGREES, theta=-62 * DEGREES, zoom=TOUT)
        R = 2.35
        s = boule(R, 0.24)
        a = 0.05
        bout = R * dans(np.cos(a) * np.cos(0.45), np.sin(a) * np.cos(0.45), np.sin(0.45))
        centre = Dot3D(ORIGIN, radius=0.08, color=IVOIRE)
        rayon = Line(ORIGIN, bout, color=OR, stroke_width=7)
        astre = Dot3D(bout, radius=0.1, color=OR)
        r = lettre("r", 64, OR, bout * 0.5 + dans(0, 0, 0.42))
        o = lettre("O", 48, IVOIRE, dans(0.1, -0.1, -0.4))

        self.next_section(r"\definition{La \textbf{sphère} de centre $O$ et de rayon $r$ : tous les points à la distance $r$ de $O$.}")
        self.add(s)
        self.play(FadeIn(centre, o), run_time=0.6)
        self.add_sound("corde 3")
        self.play(Create(rayon), FadeIn(astre), run_time=0.9)
        self.play(FadeIn(r), run_time=0.4)
        self.begin_ambient_camera_rotation(rate=0.16)
        self.wait(3.6)
        self.stop_ambient_camera_rotation()

        self.next_section("Elle refuse de se mettre à plat. On la coupe en bandes de même hauteur.")
        bleus = ["#3E9BD6", "#6CC3F0"]
        g = bandes(R, 8, bleus, contour=2)
        self.play(FadeOut(rayon, astre, r, o, centre), FadeOut(s), FadeIn(g), run_time=0.9)
        self.add_sound("glisse 2 6 1.6")
        self.play(*[b.animate.shift(0.13 * (i - 3.5) * OUT) for i, b in enumerate(g)], run_time=1.6, rate_func=DOUX)
        self.wait(1.6)

        self.next_section("Des bandes plus fines, encore plus fines.")
        self.play(*[b.animate.shift(-0.13 * (i - 3.5) * OUT) for i, b in enumerate(g)], run_time=0.8, rate_func=DOUX)
        for n in (20, 60):
            h = bandes(R, n, bleus, contour=1.2 if n < 50 else 0.6, rangs=2 if n < 50 else 1)
            self.remove(g)
            self.add(h)
            g = h
            self.add_sound("cloche 4" if n < 50 else "cloche 6")
            e = 1.05 / n
            self.play(*[b.animate.shift(e * (i - (n - 1) / 2) * OUT) for i, b in enumerate(g)], run_time=1.5, rate_func=there_and_back)
        self.wait(1.0)

        self.next_section(r"Une bande très fine est presque un \textbf{ruban} : on peut la dérouler.")
        k = 45
        seule = g[k]
        self.add_sound("glisse 3 7 1.6")
        self.play(*[b.animate.set_fill(opacity=0.16).set_stroke(opacity=0.12) for i, b in enumerate(g) if i != k], seule.animate.set_fill(OR).set_stroke(opacity=1), run_time=0.7)
        self.play(seule.animate.shift(0.9 * OUT), run_time=1.5, rate_func=DOUX)
        self.wait(2.0)

        self.next_section("Deux bandes de même hauteur : l’une en haut, l’autre au milieu. Laquelle a la plus grande aire ?")
        self.play(FadeOut(g), run_time=0.5)
        fond = VGroup(*[bande(R, x, y, EAU, 0.2, 0, rangs=6) for x, y in ((-R, -0.24), (0.24, 1.62), (2.1, R))])
        haut = bande(R, 1.62, 2.1, CORAIL, rangs=6)
        milieu = bande(R, -0.24, 0.24, MAUVE, rangs=6)
        self.play(FadeIn(fond, haut, milieu), run_time=0.7)
        self.add_sound("cloche 6")
        self.play(Indicate(haut, color=CORAIL, scale_factor=1.06), run_time=0.9)
        self.add_sound("cloche 3")
        self.play(Indicate(milieu, color=MAUVE, scale_factor=1.06), run_time=0.9)
        self.move_camera(theta=-30 * DEGREES, run_time=2.8, rate_func=DOUX)
        self.wait(1.0)
