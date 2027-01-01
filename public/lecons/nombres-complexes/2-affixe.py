#! description {Trois pas vers la droite, deux pas vers le haut : on atteint un point. Ses deux longueurs portent leur nom. Puis deux points différents glissent l'un vers l'autre jusqu'à se confondre.}
#! point M dans -3.5:3.5 -2.5:2.5 pas 1
class Affixe(Scene):
    def construct(self):
        k = 1.0  # l’élève tire un point sur ce dessin : même échelle sur tous les écrans
        U, O = 1.0 * k, p(-0.5, -0.5) * k

        def ici(x, y):
            return O + U * p(x, y)
        plan = feuille(O, -3, 4, -2, 3, U)
        reperes = VGroup(graduation(O, p(U, 0), "1"), graduation(O, p(0, U), "i", sous=False))

        self.next_section("Avec $1$ et $i$, on atteint tout le plan : ici, trois pas à droite, puis deux vers le haut.")
        self.play(FadeIn(plan), FadeIn(reperes), run_time=0.7)
        self.wait(0.4)
        pas = [(ici(j, 0), ici(j + 1, 0), VIOLET) for j in range(3)] + [(ici(3, j), ici(3, j + 1), ROSE) for j in range(2)]
        traces = VGroup()
        for j, (a, b, c) in enumerate(pas):
            f = fleche(a, b, c, TRAIT, 0.24)
            self.add_sound(f"goutte {j + 2}")
            self.play(GrowFromPoint(f, a), run_time=0.45)
            traces.add(f)
        self.add_sound("cloche 6")
        bout = point(ici(3, 2))
        self.play(FadeIn(bout), FadeIn(nom("3+2i", CORAIL, ici(3, 2) + p(0.1, 0.38))), run_time=0.4)
        self.wait(2.0)

        self.next_section(r"\definition{Avec $x$ et $y$ réels, la \textbf{forme algébrique} d’un nombre complexe est : $z=x+iy$.}")
        cotes = VGroup(segment(O, ici(3, 0), VIOLET, FORT), segment(ici(3, 0), ici(3, 2), ROSE, FORT))
        self.play(FadeOut(traces), FadeIn(cotes), run_time=0.5)
        self.bring_to_front(bout)
        self.add_sound("accord 4")
        self.wait(3.8)

        self.next_section("$x$ est la partie réelle de $z$ : ici $3$. $y$ est sa partie imaginaire : ici $2$.")
        self.add_sound("goutte 3")
        self.play(FadeIn(nom("3", VIOLET, ici(1.5, 0) + p(0, 0.32))), Indicate(cotes[0], scale_factor=1.0, color=IVOIRE), run_time=0.9)
        self.wait(0.9)
        self.add_sound("goutte 5")
        self.play(FadeIn(nom("2", ROSE, ici(3, 1) + p(0.3, 0))), Indicate(cotes[1], scale_factor=1.0, color=IVOIRE), run_time=0.9)
        self.wait(1.8)

        self.next_section(r"\attention{La partie imaginaire de $3+2i$ est $2$, \textbf{et non $2i$}. C’est un nombre réel.}")
        self.add_sound("grave")
        self.play(Indicate(cotes[1], scale_factor=1.0, color=IVOIRE), run_time=0.9)
        self.wait(3.2)

        self.next_section(r"\definition{Le nombre $z=x+iy$ est l’\textbf{affixe} du point $M(x\,;y)$. On écrit $M(z)$.}")
        self.play(*[FadeOut(x) for x in self.mobjects if x not in (plan, reperes)], run_time=0.4)
        x, y = ValueTracker(3), ValueTracker(2)

        def ou_est():
            return ici(x.get_value(), y.get_value())
        mobile = always_redraw(lambda: VGroup(tirets(ou_est(), p(ou_est()[0], O[1])), tirets(ou_est(), p(O[0], ou_est()[1])), fleche(O, ou_est(), CIEL, FORT), point(ou_est()), nom("M(z)", CORAIL, ou_est() + p(0.42, 0.34)),
                                              *([nom("x", VIOLET, p(ou_est()[0], O[1] - 0.3))] if x.get_value() > 0.3 else []), *([nom("y", ROSE, p(O[0] - 0.3, ou_est()[1]))] if y.get_value() > 0.3 else [])))
        self.add_sound("goutte 4")
        self.play(FadeIn(mobile), run_time=0.5)
        self.wait(3.6)

        self.next_section("Si $y=0$, $z$ est réel. Si $x=0$, $z$ est un imaginaire pur : il est sur l’axe vertical.")
        self.add_sound("glisse 4 2 1.4")
        self.play(y.animate.set_value(0), run_time=1.5, rate_func=DOUX)
        self.wait(1.0)
        self.play(x.animate.set_value(0.9), y.animate.set_value(1.3), run_time=0.9, rate_func=DOUX)
        self.add_sound("glisse 2 5 1.2")
        self.play(x.animate.set_value(0), y.animate.set_value(2), run_time=1.1, rate_func=DOUX)
        self.wait(1.5)

        self.next_section(r"\propriete{Deux nombres complexes sont \textbf{égaux} si leurs parties réelles sont égales et leurs parties imaginaires aussi.}")
        self.play(FadeOut(mobile), run_time=0.3)
        u, v, N = ValueTracker(-2), ValueTracker(-1), ici(2, 2)

        def autre():
            return ici(u.get_value(), v.get_value())

        def ombres(q, c, e):
            return VGroup(tirets(q, p(q[0], O[1]), c, e), tirets(q, p(O[0], q[1]), c, e))
        self.add(ombres(N, GRIS, CONSTRUIT), lettre("z", CIEL, N, p(0.28, 0.3)))
        bouge = always_redraw(lambda: VGroup(ombres(autre(), CORAIL, CONSTRUIT), lettre("z'", CORAIL, autre(), p(-0.28, -0.3))))
        self.add_sound("goutte 3")
        self.play(FadeIn(bouge), run_time=0.4)
        self.wait(0.8)
        self.add_sound("glisse 2 4 1.3")
        self.play(u.animate.set_value(2), run_time=1.5, rate_func=DOUX)
        self.wait(0.6)
        self.add_sound("glisse 4 6 1.2")
        self.play(v.animate.set_value(2), run_time=1.4, rate_func=DOUX)
        self.add_sound("accord 4")
        self.wait(1.8)

        # Pour la question : un point à placer.
        self.next_section("Un nombre complexe, un point. À vous d’en placer un.")
        self.play(*[FadeOut(x) for x in self.mobjects if x not in (plan, reperes)], run_time=0.3)
        M = Dot(ici(1, 1), radius=0.14, color=CORAIL).set_z_index(6)
        self.play(FadeIn(always_redraw(lambda: fleche(O, M.get_center(), CIEL, FORT))), FadeIn(M), run_time=0.3)
        self.wait(1.6)
