#! description {Des points bleus et des points dorés, en désordre, se rangent deux par deux : il y en a autant. On regarde ce qui empêche une bijection. Puis les entiers et les nombres pairs se rangent deux par deux, sans fin.}
class Bijection(MovingCameraScene):
    def construct(self):
        k = TOUT
        E0 = [(-4.0, 1.6), (-2.6, -1.7), (-1.0, 0.9), (0.9, -0.6), (2.4, 1.9), (4.1, -1.2)]
        F0 = [(-3.2, -0.3), (-1.2, 2.1), (-0.2, -2.0), (1.5, 0.9), (3.4, 0.4), (2.5, -2.1)]

        def carre(q):
            return RoundedRectangle(width=0.56, height=0.56, corner_radius=0.12, stroke_width=0, fill_color=OR, fill_opacity=1).move_to(q).couche("point")
        X = [(i - 2.5) * 1.35 * k for i in range(6)]
        haut, bas = 1.35 * k, -1.35 * k
        E = [Dot(p(*q) * k, radius=0.3, color=CIEL).couche("point") for q in E0]
        F = [carre(p(*q) * k) for q in F0]
        self.next_section("Y a-t-il autant de ronds que de carrés ? Inutile de compter.")
        self.play(FadeIn(VGroup(*E, *F), lag_ratio=0.08), run_time=1.4)
        self.wait(1.9)

        self.next_section("Formons des couples : un rond, un carré. Rien ne reste seul, donc il y en a autant.")
        self.add_sound("glisse 2 5 2")
        self.play(*[E[i].animate.move_to(p(X[i], haut)) for i in range(6)], *[F[i].animate.move_to(p(X[i], bas)) for i in range(6)], run_time=1.5, rate_func=DOUX)
        L = [Line(p(X[i], haut - 0.32), p(X[i], bas + 0.32), color=IVOIRE, stroke_width=5) for i in range(6)]
        for i in range(6):
            self.add_sound(f"goutte {2 + i}")
            self.play(Create(L[i]), run_time=0.26)
        self.wait(1.4)

        self.next_section(r"\definition{Une \textbf{bijection} associe les éléments de deux ensembles deux à deux, sans oubli ni partage.}")
        self.add_sound("cloche 4")
        self.wait(4.2)

        self.next_section("Deux flèches sur le même carré : ce n’est plus injectif. Un carré oublié : ce n’est plus surjectif.")
        n = Line(p(X[4], haut - 0.32), p(X[3] + 0.16, bas + 0.32), color=CORAIL, stroke_width=6)
        self.add_sound("grave")
        self.play(FadeOut(L[4]), Create(n), run_time=0.9)
        self.wait(1.2)
        self.play(F[4].animate.set_opacity(0.3), Create(Circle(radius=0.55, color=CORAIL, stroke_width=5, fill_opacity=0).move_to(p(X[4], bas))), run_time=0.7)
        self.wait(2.2)

        self.next_section("Essayons avec l’infini. À chaque entier $n$, associons le nombre pair $2n$.")
        self.clear()
        pas = 1.35 * k
        x0 = -3.4 * k
        G = VGroup(*[VGroup(jeton(i, p(x0 + pas * i, haut), CIEL, 0.36), Line(p(x0 + pas * i, haut - 0.38), p(x0 + pas * i, bas + 0.38), color=IVOIRE, stroke_width=5), jeton(2 * i, p(x0 + pas * i, bas), OR, 0.36)) for i in range(22)])
        self.play(FadeIn(G), run_time=0.7)
        self.add_sound("glisse 2 7 4")
        self.play(self.camera.frame.animate.shift(p(pas * 13, 0)), run_time=3.6, rate_func=DOUX)
        self.wait(0.6)

        self.next_section(r"\propriete{Deux ensembles ont la même \textbf{taille} s’il existe une bijection entre eux.}")
        self.play(self.camera.frame.animate.shift(p(-pas * 13, 0)), run_time=2.0, rate_func=DOUX)
        self.add_sound("accord 4")
        self.wait(2.6)
