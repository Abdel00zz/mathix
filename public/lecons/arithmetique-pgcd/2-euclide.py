#! description {Un rectangle de 54 sur 21. On y place deux carrés de côté 21, puis un carré de 12, un de 9 et trois de 3. Chaque fois, une division s'écrit dessous. Le rectangle entier se quadrille alors en carrés de côté 3. Puis les restes de 6468 et 1547 descendent jusqu'à 7.}
class Euclide(Scene):
    def construct(self):
        u, x0, y0 = 0.128, -3.3, 0.12
        L, H = 54 * u, 21 * u
        P = lambda a, b: p(x0 + a * u, y0 + b * u)

        def bande(a, b, l, h):
            return Rectangle(width=l * u, height=h * u, stroke_width=0, fill_color=CORAIL, fill_opacity=0.42).move_to(P(a + l / 2, b + h / 2))

        def pose(a, b, c):
            return VGroup(carre(x0 + a * u, y0 + b * u, c * u), signe(str(c), P(a + c / 2, b + c / 2), 44 if c > 12 else 34, OR))
        Y = [-0.5, -1.2, -1.9, -2.6]
        self.next_section("Quel est le plus grand carré qui pave exactement un rectangle de $54$ sur $21$ ?")
        cadre = VGroup(quadrille(x0, y0, L, H, u, GRIS, 0.9, 0.3), Rectangle(width=L, height=H, color=IVOIRE, stroke_width=TRAIT).move_to(P(27, 10.5)), nom("54", CIEL, P(27, 21) + p(0, 0.3)), nom("21", OR, P(0, 10.5) + p(-0.33, 0)))
        cadre.shift(1.4 * DOWN)
        self.add_sound("souffle 2")
        self.play(FadeIn(cadre), run_time=0.9)
        quoi = mystere(OR, P(27, 10.5) + 1.4 * DOWN, 84)
        self.play(FadeIn(quoi), run_time=0.4)
        self.wait(2.4)

        self.next_section("On place les plus grands carrés possibles : deux de côté $21$. Il reste une bande de $12$.")
        self.play(FadeOut(quoi), cadre.animate.shift(1.4 * UP), run_time=0.7, rate_func=LENT)
        grands = [pose(0, 0, 21), pose(21, 0, 21)]
        self.add_sound("glisse 1 3 1.1")
        for c in grands:
            self.play(FadeIn(c, shift=0.7 * LEFT), run_time=0.55, rate_func=LENT)
        reste = bande(42, 0, 12, 21)
        D1 = division(54, 21, 2, 12, Y[0])
        self.add_sound("goutte 5")
        self.play(FadeIn(reste), FadeIn(D1, shift=0.15 * UP), run_time=0.6)
        self.wait(1.9)

        self.next_section(r"Un carré qui pave tout le rectangle pave aussi cette bande. Donc $54\wedge21=21\wedge12$.")
        D2 = division(21, 12, 1, 9, Y[1])
        self.add_sound("corde 5")
        self.play(Indicate(reste, scale_factor=1.0, color=CORAIL), run_time=0.8)
        self.play(ReplacementTransform(D1[2].copy(), D2[0]), ReplacementTransform(D1[6].copy(), D2[2]), run_time=1.0, rate_func=LENT)
        self.wait(2.5)

        self.next_section("On recommence donc avec $21$ et $12$, puis avec $12$ et $9$.")
        D3 = division(12, 9, 1, 3, Y[2])
        c12, c9 = pose(42, 9, 12), pose(42, 0, 9)
        r2, r3 = bande(42, 0, 12, 9), bande(51, 0, 3, 9)
        self.add_sound("glisse 3 5 1")
        self.play(FadeIn(c12, shift=0.5 * DOWN), ReplacementTransform(reste, r2), FadeIn(VGroup(*D2[3:], D2[1]), shift=0.15 * UP), run_time=0.9, rate_func=LENT)
        self.wait(0.5)
        self.play(ReplacementTransform(D2[2].copy(), D3[0]), ReplacementTransform(D2[6].copy(), D3[2]), run_time=0.7, rate_func=LENT)
        self.add_sound("glisse 4 6 0.9")
        self.play(FadeIn(c9, shift=0.4 * LEFT), ReplacementTransform(r2, r3), FadeIn(VGroup(*D3[3:], D3[1]), shift=0.15 * UP), run_time=0.8, rate_func=LENT)
        self.wait(1.3)

        self.next_section(r"Trois carrés de côté $3$ terminent le pavage. Alors $54\wedge21=3$.")
        D4 = division(9, 3, 3, 0, Y[3])
        petits = VGroup(*[carre(x0 + 51 * u, y0 + 3 * k * u, 3 * u) for k in range(3)])
        self.play(ReplacementTransform(D3[2].copy(), D4[0]), ReplacementTransform(D3[6].copy(), D4[2]), run_time=0.6, rate_func=LENT)
        self.add_sound("goutte 7")
        self.play(FadeIn(petits), FadeOut(r3), FadeIn(VGroup(*D4[3:], D4[1]), shift=0.15 * UP), run_time=0.6)
        self.add_sound("accord 4")
        trois = quadrille(x0, y0, L, H, 3 * u, OR, 2.2, 0.9)
        self.play(FadeIn(trois), *[FadeOut(c[1]) for c in (grands[0], grands[1], c12, c9)], run_time=1.0, rate_func=LENT)
        self.wait(2.0)

        self.next_section(r"\propriete{Si $b$ ne divise pas $a$, $a\wedge b$ est le \textbf{dernier reste non nul} de l’algorithme d’Euclide.}")
        self.add_sound("cloche 3")
        self.play(*[D[k].animate.set_opacity(0.25) for D in (D1, D2, D3, D4) for k in range(6)], D4[6].animate.set_opacity(0.3), run_time=0.7)
        self.play(Create(anneau(D3[6].get_center(), 0.98, 0.54)), run_time=0.6)
        self.wait(3.2)

        self.next_section(r"\application{Même méthode pour $6468\wedge1547$ : les restes descendent jusqu’à $7$, puis $0$. Le PGCD est \textbf{$7$}.}")
        self.play(*[FadeOut(o) for o in self.mobjects], run_time=0.4)
        N = [6468, 1547, 280, 147, 133, 14, 7, 0]
        Q = [p(-2.95 + 0.84 * k, 2.8 - 0.8 * k) for k in range(8)]
        for k, (n, q) in enumerate(zip(N, Q)):
            self.add_sound("goutte %d" % max(1, 9 - k))
            self.play(FadeIn(tuile(n, [CIEL, OR][k] if k < 2 else CORAIL, q, 1.25, 0.6, 36, 0.2 if n else 0.08), shift=p(-0.3, 0.3)), run_time=0.34, rate_func=VIF)
        self.add_sound("cloche 10")
        self.play(Create(anneau(Q[6], 1.23, 0.58)), run_time=0.5)
        self.wait(2.2)
