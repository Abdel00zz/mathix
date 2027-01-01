#! description {Des fractions se resserrent autour de racine de deux, qui n'est pas une fraction. Des rampes continues se resserrent autour d'un saut, qui n'est pas continu. Compléter, c'est ajouter ces limites.}
class Trous(MovingCameraScene):
    def construct(self):
        k = 0.62 if HAUT else 1.0
        cadre, l = self.camera.frame, self.camera.frame.width

        # La droite des nombres, autour de racine de 2. Chaque zoom grossit dix fois.
        def X(v):
            return p(38.0 * k * (v - 1.4142135), 0)
        droite = Line(X(1.24), X(1.59), color=IVOIRE, stroke_width=4, stroke_opacity=0.7)
        V = [(1.3, 1.0, "1{,}3"), (1.5, 1.0, "1{,}5"), (1.4, 1.0, "1{,}4"), (1.41, 0.1, "1{,}41"), (1.414, 0.006, "1{,}414")]

        def marque(v, t, mot, couleur=CIEL):
            a = X(v)
            return VGroup(Line(a + p(0, -0.13 * t), a + p(0, 0.13 * t), color=couleur, stroke_width=4), Dot(a, radius=0.085 * t, color=couleur), MathTex(mot, font_size=44 * t, color=couleur).move_to(a + p(0, 0.55 * t)))
        self.next_section("Des fractions : $1{,}4$, puis $1{,}41$, puis $1{,}414$. Elles se resserrent.")
        self.add_sound("cloche 2")
        self.play(FadeIn(droite), FadeIn(marque(*V[0], IVOIRE)), FadeIn(marque(*V[1], IVOIRE)), FadeIn(marque(*V[2])), run_time=0.9)
        self.wait(0.8)
        self.add_sound("glisse 3 6 2")
        self.play(FadeIn(marque(*V[3])), cadre.animate.set_width(l * 0.1), run_time=2.2, rate_func=DOUX)
        self.add_sound("glisse 4 7 2")
        self.play(FadeIn(marque(*V[4])), cadre.animate.set_width(l * 0.006), run_time=2.2, rate_func=DOUX)

        self.next_section("Autour de quoi ? De $\\sqrt2$, et $\\sqrt2$ n’est \\textbf{pas} une fraction.")
        trou = VGroup(Circle(radius=0.00052, color=CORAIL, stroke_width=5).move_to(X(1.4142135)), MathTex(r"\sqrt2", font_size=0.29, color=CORAIL).move_to(X(1.4142135) + p(0, 0.0034)))
        self.add_sound("corde 5")
        self.play(FadeIn(trou), run_time=0.8)
        self.wait(2.6)

        # Les rampes, de plus en plus raides.
        self.next_section("Même histoire avec des fonctions. Ces rampes sont continues, et de plus en plus raides.")
        self.play(*[FadeOut(m) for m in self.mobjects], run_time=0.5)
        cadre.set_width(l).move_to(ORIGIN)
        n = ValueTracker(1.2)

        def rep(x, y):
            return p(3.6 * x, 1.45 * y) * k

        def rampe():
            e = 1 / n.get_value()
            return fil([rep(-1.2, -1), rep(-e, -1), rep(e, 1), rep(1.2, 1)], OR, 8)
        axe = VGroup(Line(rep(-1.25, 0), rep(1.25, 0), color=IVOIRE, stroke_width=2, stroke_opacity=0.4), Line(rep(0, -1.25), rep(0, 1.25), color=IVOIRE, stroke_width=2, stroke_opacity=0.4))
        f = always_redraw(rampe)
        self.play(FadeIn(axe), FadeIn(f), run_time=0.6)
        self.add_sound("glisse 2 8 4")
        self.play(n.animate.set_value(6.0), run_time=2.0, rate_func=DOUX)
        self.play(n.animate.set_value(60.0), run_time=1.8, rate_func=DOUX)

        self.next_section("Elles se resserrent autour d’un \\textbf{saut}. Mais un saut n’est pas continu !")
        saut = VGroup(fil([rep(-1.2, -1), rep(0, -1)], CORAIL, 8), fil([rep(0, 1), rep(1.2, 1)], CORAIL, 8), Dot(rep(0, 1), radius=0.12 * k, color=CORAIL), Circle(radius=0.12 * k, color=CORAIL, stroke_width=5, fill_color=NUIT, fill_opacity=1).move_to(rep(0, -1)))
        self.add_sound("corde 6")
        self.play(FadeOut(f), FadeIn(saut), run_time=0.9)
        self.wait(2.6)

        self.next_section(r"\definition{Un espace est \textbf{complet} si toute suite qui se resserre y trouve sa limite.}")
        self.add_sound("accord 2")
        self.wait(3.6)

        self.next_section(r"\application{La rampe monte de $x=-\dfrac1{50}$ à $x=\dfrac1{50}$. Quelle aire la sépare du saut ?}")
        n.set_value(3.0)
        g = always_redraw(rampe)

        def ecart():
            e = 1 / n.get_value()
            return VGroup(plein([rep(-e, -1), rep(0, -1), rep(0, 0)], VIOLET, 0.85), plein([rep(e, 1), rep(0, 1), rep(0, 0)], VIOLET, 0.85))
        self.play(FadeIn(always_redraw(ecart)), FadeIn(g), run_time=0.7)
        self.wait(1.6)
        self.next_section(r"\ligne[On a]{deux triangles, de base $\dfrac1{50}$ et de hauteur $1$}{}")
        self.add_sound("goutte 3")
        self.play(n.animate.set_value(50.0), run_time=2.4, rate_func=DOUX)
        self.next_section(r"\resultat[Donc]{l’aire est $2\times\dfrac12\times\dfrac1{50}=0{,}02$}{}")
        self.add_sound("accord 3")
        self.wait(2.2)
