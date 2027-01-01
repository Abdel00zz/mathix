#! description {Le point du sol le plus proche d'un point en l'air est son ombre, juste dessous. Pour une fonction, la constante la plus proche est sa moyenne. Par morceaux, les moyennes dessinent des pixels.}
class Ombre(ThreeDScene):
    def construct(self):
        z = 0.62 if HAUT else 1.0
        self.set_camera_orientation(phi=70 * D, theta=-58 * D, zoom=1.05 * z, focal_distance=24, frame_center=p(0, 0, 0.5))
        sol = VGroup(*[Line(p(x, -2.4, -1), p(x, 2.4, -1), color=CIEL, stroke_width=2, stroke_opacity=0.35) for x in np.linspace(-3.2, 3.2, 9)],
                     *[Line(p(-3.2, y, -1), p(3.2, y, -1), color=CIEL, stroke_width=2, stroke_opacity=0.35) for y in np.linspace(-2.4, 2.4, 7)])
        F = p(0.6, 0.3, 1.9)
        P = p(0.6, 0.3, -1)
        s = ValueTracker(0.0)

        def Q():
            t = s.get_value()
            return P + (1 - t) * p(2.1 * np.cos(3.4 * t + 2.6), 1.5 * np.sin(3.4 * t + 2.6), 0)
        haut = Sphere(radius=0.14, resolution=(16, 10), lisse=True, fill_color=OR, stroke_opacity=0).move_to(F)
        ecart = always_redraw(lambda: VGroup(Line(F, Q(), color=CORAIL, stroke_width=6), Sphere(radius=0.11, resolution=(16, 10), lisse=True, fill_color=CORAIL, stroke_opacity=0).move_to(Q())))

        self.next_section("Quel point du sol est le plus proche du point doré ?")
        self.add_sound("cloche 3")
        self.play(FadeIn(sol), FadeIn(haut), run_time=0.8)
        self.play(FadeIn(ecart), run_time=0.5)
        self.add_sound("glisse 6 3 3")
        self.play(s.animate.set_value(0.97), run_time=3.2, rate_func=DOUX)

        self.next_section(r"\propriete{C’est son \textbf{ombre}, juste dessous. L’écart est à angle droit avec le sol.}")
        self.play(s.animate.set_value(1.0), run_time=0.3)
        c = 0.3
        coin = fil([P + p(c, 0, 0), P + p(c, 0, c), P + p(0, 0, c)], OR, 5)
        self.add_sound("accord 2")
        self.play(FadeIn(coin), run_time=0.5)
        self.move_camera(theta=-30 * D, run_time=2.8, rate_func=DOUX)

        # Le même problème avec des fonctions : le sol est fait des constantes.
        self.next_section("Même question pour une fonction. Quelle \\textbf{constante} en est la plus proche ?")
        self.play(*[FadeOut(m) for m in self.mobjects], run_time=0.5)
        self.move_camera(phi=0, theta=-90 * D, frame_center=ORIGIN, zoom=z, run_time=0.05)

        def rep(x, y):
            return p(-3.4 + 6.8 * x, -1.5 + 3.3 * y)

        def f(x):
            return 0.5 + 0.32 * np.sin(4.6 * x + 0.5) + 0.12 * np.cos(9 * x)
        X = np.linspace(0, 1, 400)
        m = float(np.mean(f(X)))
        v = ValueTracker(0.02)
        ax = VGroup(fil([rep(-0.02, 0), rep(1.04, 0)], IVOIRE, 3, 0.6), fil([rep(0, -0.03), rep(0, 1.05)], IVOIRE, 3, 0.6))
        C = trace(f, 0, 1, rep, OR, 7)
        E = always_redraw(lambda: VGroup(aire(f, lambda x: 0 * x + v.get_value(), 0, 1, rep, CORAIL, 0.35), fil([rep(0, v.get_value()), rep(1, v.get_value())], CIEL, 7)))
        self.play(FadeIn(ax), Create(C), run_time=0.9)
        self.add_sound("glisse 2 6 3")
        self.play(FadeIn(E), run_time=0.4)
        self.play(v.animate.set_value(0.88), run_time=1.6, rate_func=DOUX)
        self.play(v.animate.set_value(m), run_time=1.4, rate_func=DOUX)
        self.next_section(r"\propriete{C’est sa \textbf{valeur moyenne} : $\displaystyle\int_0^1 f(x)\,dx$.}")
        self.add_sound("accord 3")
        self.wait(3.4)

        self.next_section("Coupons en morceaux. Chaque morceau garde sa moyenne, comme un pixel de photo.")
        self.remove(E)
        prec = VGroup(fil([rep(0, m), rep(1, m)], CIEL, 7))
        self.add(prec)
        for n in (4, 10, 32):
            M = [float(np.mean(f(np.linspace(i / n, (i + 1) / n, 40)))) for i in range(n)]
            G = VGroup(*[plein([rep(i / n, 0), rep((i + 1) / n, 0), rep((i + 1) / n, M[i]), rep(i / n, M[i])], CIEL, 0.3, CIEL, 3).couche("aire") for i in range(n)])
            self.add_sound("goutte 5")
            self.play(FadeOut(prec), FadeIn(G), run_time=0.7)
            self.wait(0.8)
            prec = G

        self.next_section(r"\application{Quelle constante est la plus proche de $f(x)=x^2$ sur $[0\,;1]$ ?}")
        self.play(FadeOut(prec), FadeOut(C), run_time=0.3)
        self.play(Create(trace(lambda x: x * x, 0, 1, rep, OR, 7)), run_time=0.9)
        self.wait(1.0)
        self.next_section(r"\ligne[C’est]{la valeur moyenne de $f$ sur $[0\,;1]$}{}")
        self.add_sound("goutte 3")
        self.wait(2.0)
        self.next_section(r"\resultat[Donc]{elle vaut $\displaystyle\int_0^1 x^2\,dx=\dfrac13$}{}")
        self.add_sound("accord 3")
        self.play(FadeIn(aire(lambda x: x * x, lambda x: 0 * x + 1 / 3, 0, 1, rep, CORAIL, 0.35)), FadeIn(fil([rep(0, 1 / 3), rep(1, 1 / 3)], CIEL, 7)), run_time=0.8)
        self.wait(2.2)
