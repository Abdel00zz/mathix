#! description {Un point M se promène sur un cercle. L'angle sous lequel il voit la corde AB ne change pas. Deux copies de cet angle remplissent l'angle au centre. Quand AB est un diamètre, l'angle est droit.}
class Inscrit(MovingCameraScene):
    def construct(self):
        R, O = 2.55 * TOUT, p(0, 0.05)
        a, b, m = ValueTracker(215.0), ValueTracker(325.0), ValueTracker(20.0)

        def A():
            return polaire(R, a.get_value(), O)

        def B():
            return polaire(R, b.get_value(), O)

        def M():
            return polaire(R, m.get_value(), O)

        def vue(q, r=0.75, clair=0.92):
            """L'angle AMB, vu d'un point q du cercle."""
            u = direction(q, A())
            v = direction(q, B())
            v = u + (v - u) % 360
            return VGroup(secteur(q, r, u, v, OR, clair), fil([A(), q, B()], IVOIRE, 5))
        cercle = Circle(radius=R, color=CIEL, stroke_width=6, fill_opacity=0.12, fill_color=CIEL).move_to(O)
        bouts = always_redraw(lambda: VGroup(*[Dot(q, radius=0.1, color=IVOIRE) for q in (A(), B())], lettre("A", 40, IVOIRE, A() * 1.13), lettre("B", 40, IVOIRE, B() * 1.13)))
        angle = always_redraw(lambda: VGroup(vue(M()), Dot(M(), radius=0.12, color=CORAIL).set_glow(0.3, 0.5)))
        self.next_section("Le point $M$ se promène sur le cercle. Suivons l’angle $\\widehat{AMB}$ de tout près.")
        self.add(cercle, bouts)
        self.play(FadeIn(angle), run_time=0.6)
        cadre = self.camera.frame
        self.play(cadre.animate.scale(0.52).move_to(M() * 0.72), run_time=1.3, rate_func=DOUX)
        cadre.add_updater(lambda f: f.move_to(M() * 0.72))
        self.add_sound("glisse 2 5 4")
        self.play(m.animate.set_value(150), run_time=4.2, rate_func=DOUX)
        cadre.clear_updaters()

        self.next_section("Reculons : partout, l’ouverture est la même.")
        self.play(cadre.animate.scale(1 / 0.52).move_to(ORIGIN), run_time=1.3, rate_func=DOUX)
        for i, t in enumerate((10, 50, 90, 120, 185)):
            self.add_sound(f"goutte {2 + i}")
            self.play(FadeIn(vue(polaire(R, t, O), 0.75, 0.55).set_stroke(opacity=0.35)), run_time=0.32)
        self.wait(1.2)

        self.next_section(r"\definition{Un angle \textbf{inscrit} a son sommet sur le cercle. L’angle \textbf{au centre} a le sien en $O$.}")
        self.clear()
        m.set_value(90)
        self.add(cercle, bouts, angle)
        self.add_sound("cloche 3")
        self.play(FadeIn(VGroup(fil([A(), O, B()], IVOIRE, 5), secteur(O, 0.62, 215, 325, CIEL), Dot(O, radius=0.09, color=IVOIRE), lettre("O", 40, IVOIRE, O + p(0, 0.34)))), run_time=0.7)
        self.wait(4.4)

        self.next_section(r"\propriete{L’angle au centre vaut le \textbf{double} de l’angle inscrit qui voit le même arc.}")
        for n, u in enumerate((215, 270)):
            s = ValueTracker(0.0)

            def copie(u=u, s=s):
                t = s.get_value()
                d = 242.5 + t * (u - 242.5)
                return secteur(M() + t * (O - M()), 0.75 + 0.35 * t, d, d + 55, OR if u == 215 else "#FFB347", 0.95)
            self.add(always_redraw(copie))
            self.add_sound(f"cloche {3 + 2 * n}")
            self.play(s.animate.set_value(1), run_time=1.2, rate_func=DOUX)
        self.wait(2.4)

        self.next_section("Écartons $A$ et $B$ jusqu’à un diamètre. L’angle au centre devient plat : $180^\\circ$.")
        self.clear()
        self.add(cercle, bouts, angle)
        o = always_redraw(lambda: VGroup(secteur(O, 0.62, a.get_value(), b.get_value(), CIEL), fil([A(), O, B()], IVOIRE, 5), Dot(O, radius=0.09, color=IVOIRE)))
        self.add(o)
        self.add_sound("glisse 3 6 2")
        self.play(a.animate.set_value(180), b.animate.set_value(360), run_time=2.0, rate_func=DOUX)
        self.wait(2.4)

        self.next_section(r"\propriete{Si $[AB]$ est un \textbf{diamètre}, l’angle $\widehat{AMB}$ est droit.}")

        def equerre():
            q, e = M(), 0.36
            u, v = e * unite(A() - q), e * unite(B() - q)
            return fil([q + u, q + u + v, q + v], CORAIL, 6)
        self.remove(o)
        self.add(always_redraw(equerre))
        self.add_sound("accord 4")
        self.play(m.animate.set_value(28), run_time=1.6, rate_func=DOUX)
        self.play(m.animate.set_value(140), run_time=2.6, rate_func=DOUX)
        self.wait(1.0)
