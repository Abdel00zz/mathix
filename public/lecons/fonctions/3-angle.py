#! description {Deux ondes glissent l'une sur l'autre. L'aire de leur produit change, et l'angle entre deux flèches change avec elle. Quand les aires se compensent, l'angle est droit.}
class Angle(Scene):
    def construct(self):
        k = 0.62 if HAUT else 1.0
        ph = ValueTracker(0.35)

        def haut(x, y):
            return p(-5.7 + 6.0 * x, 1.35 + 0.95 * y) * k

        def bas(x, y):
            return p(-5.7 + 6.0 * x, -1.25 + 1.05 * y) * k

        def f(x):
            return np.sin(TAU * x)

        def g(x):
            return np.sin(TAU * x + ph.get_value())
        axes = VGroup(fil([haut(0, 0), haut(1, 0)], IVOIRE, 2, 0.4), fil([bas(0, 0), bas(1, 0)], IVOIRE, 2, 0.4))
        F = trace(f, 0, 1, haut, CIEL, 6)
        G = always_redraw(lambda: trace(g, 0, 1, haut, CORAIL, 6))

        # L'angle entre les deux flèches vaut exactement le décalage entre les deux ondes.
        O, r = p(3.4, -0.7) * k, 2.1 * k
        A = fleche(O, O + r * RIGHT, CIEL)
        B = always_redraw(lambda: fleche(O, O + r * p(np.cos(ph.get_value()), np.sin(ph.get_value())), CORAIL))
        arc = always_redraw(lambda: Arc(radius=0.62 * k, start_angle=0, angle=max(0.02, ph.get_value()), arc_center=O, color=OR, stroke_width=6))

        self.next_section("Deux fonctions, comme deux flèches, font un angle. Comment le mesurer ?")
        self.add_sound("cloche 3")
        self.play(FadeIn(axes[0]), Create(F), FadeIn(G), run_time=1.4)
        self.play(FadeIn(A), FadeIn(B), FadeIn(arc), run_time=0.7)
        self.wait(1.6)

        self.next_section("Multiplions leurs hauteurs, place par place. Le produit dessine une aire.")

        def plus(x):
            return np.maximum(f(x) * g(x), 0)

        def moins(x):
            return np.minimum(f(x) * g(x), 0)

        def nul(x):
            return 0 * x
        S = always_redraw(lambda: VGroup(aire(plus, nul, 0, 1, bas, OR), aire(moins, nul, 0, 1, bas, VIOLET), trace(lambda x: f(x) * g(x), 0, 1, bas, IVOIRE, 4)))
        self.add_sound("glisse 2 5 2")
        self.play(FadeIn(axes[1]), FadeIn(S), run_time=1.0)
        self.wait(2.4)

        self.next_section(r"\definition{Le \textbf{produit scalaire} de $f$ et $g$ est $\displaystyle\int_0^1 f(x)\,g(x)\,dx$.}")
        self.add_sound("corde 3")
        self.wait(3.6)

        self.next_section("Décalons l’onde rouge. L’aire dorée diminue, l’aire violette grandit.")
        self.add_sound("glisse 3 7 3")
        self.play(ph.animate.set_value(PI / 2), run_time=3.6, rate_func=DOUX)
        self.wait(0.6)

        self.next_section(r"\propriete{Quand les deux aires se compensent, les fonctions sont à \textbf{angle droit}.}")
        c = 0.3 * k
        coin = fil([O + p(c, 0), O + p(c, c), O + p(0, c)], OR, 6)
        self.add_sound("accord 3")
        self.play(FadeOut(arc), FadeIn(coin), run_time=0.7)
        self.wait(3.0)

        self.next_section(r"\application{Sur $[0\,;1]$, prenons $f(x)=x$ et $g(x)=x-\dfrac23$. Font-elles un angle droit ?}")
        self.play(*[FadeOut(m) for m in self.mobjects], run_time=0.4)

        def rep(x, y):
            return p(-2.6 + 5.2 * x, -0.5 + 2.5 * y) * k
        ax = VGroup(fil([rep(-0.03, 0), rep(1.06, 0)], IVOIRE, 3, 0.6), fil([rep(0, -0.75), rep(0, 1.08)], IVOIRE, 3, 0.6))

        def h(x):
            return x * (x - 2 / 3)
        self.play(FadeIn(ax), Create(trace(lambda x: x, 0, 1, rep, CIEL, 6)), Create(trace(lambda x: x - 2 / 3, 0, 1, rep, CORAIL, 6)), run_time=1.0)
        self.play(FadeIn(VGroup(aire(h, nul, 2 / 3, 1, rep, OR), aire(h, nul, 0, 2 / 3, rep, VIOLET), trace(h, 0, 1, rep, IVOIRE, 4))), run_time=0.7)
        self.wait(1.2)
        self.next_section(r"\ligne[On a]{\int_0^1 x\left(x-\dfrac23\right)dx=\dfrac13-\dfrac13=0}{On multiplie, puis on intègre chaque terme.}")
        self.add_sound("goutte 3")
        self.wait(2.6)
        self.next_section(r"\resultat[Donc]{$f$ et $g$ font un angle droit}{}")
        self.add_sound("accord 3")
        self.wait(2.2)
