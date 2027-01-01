#! description {Un vecteur est planté perpendiculairement à un plan. Un point reste dans le plan tant que l'angle est droit ; dès que l'angle change, il en sort.}
class EquationPlan(Scene):
    def construct(self):
        k = TOUT
        n = p(1, 2, 2)
        N = unite(n)
        S = Espace(p(-0.5, -0.5) * k, 1.1 * k, 14, 20, CONTACT)
        t, h = ValueTracker(0.5), ValueTracker(0.0)
        e1, e2 = TRAVERS, -1 * PENTE

        def M():
            s = t.get_value()
            return CONTACT + 1.75 * (np.cos(s) * e1 + np.sin(s) * e2) + h.get_value() * N
        nappe = plan3(S, CONTACT, e1, e2, 2.5, 2.3)
        normal = VGroup(fleche3(S, CONTACT, CONTACT + 0.85 * n, OR), nom(r"\vec n", OR, S.ici(CONTACT + 0.62 * n) + p(-0.34, 0.02)), lettre3(S, "A", IVOIRE, CONTACT, p(-0.26, -0.24), 0.08))

        def mobile():
            g = VGroup(fleche3(S, CONTACT, M(), VIOLET, FORT))
            if h.get_value() < 0.01:
                g.add(droit3(S, CONTACT, N, M() - CONTACT, OR, 0.34, TRAIT))
            else:
                g.add(tirets3(S, M(), M() - h.get_value() * N))
            g.add(lettre3(S, "M", CORAIL, M(), 0.36 * unite(S.ici(M()) - S.ici(CONTACT))))
            return g
        vif = always_redraw(mobile)
        self.next_section(r"\definition{Un vecteur \textbf{normal} à un plan est un vecteur non nul, orthogonal à toutes les droites de ce plan.}")
        self.add_sound("corde 2")
        self.play(FadeIn(nappe), run_time=0.6)
        self.add_sound("cloche 4")
        self.play(FadeIn(normal), FadeIn(vif), run_time=0.6)
        self.add_sound("glisse 2 5 2")
        self.play(t.animate.set_value(1.7), run_time=2.6, rate_func=DOUX)
        self.wait(1.6)

        self.next_section("$M$ est dans le plan quand $\\vec n\\cdot\\overrightarrow{AM}=0$. Si l’angle n’est plus droit, $M$ en sort.")
        self.add_sound("glisse 5 3 1.6")
        self.play(t.animate.set_value(-1.68), run_time=2.2, rate_func=DOUX)
        self.wait(0.5)
        self.add_sound("grave")
        self.play(h.animate.set_value(1.2), run_time=1.3, rate_func=DOUX)
        self.wait(2.0)

        self.next_section(r"\propriete{Un plan de vecteur normal $\vec n(a\,;b\,;c)$ a une équation de la forme : $ax+by+cz+d=0$.}")
        self.play(h.animate.set_value(0), run_time=0.8, rate_func=DOUX)
        self.add_sound("accord 4")
        self.wait(4.0)

        self.next_section("La lecture marche dans les deux sens : les coefficients de $x$, $y$ et $z$ donnent un vecteur normal.")
        self.add_sound("cloche 5")
        self.play(Indicate(normal[0], scale_factor=1.0, color=IVOIRE), run_time=0.9)
        self.wait(3.4)

        self.next_section(r"\application{Trouver une équation du plan $(P)$ qui passe par $A(3\,;0\,;2)$, de vecteur normal $\vec n(1\,;2\,;2)$.}")
        self.add_sound("goutte 3")
        self.play(FadeOut(vif), run_time=0.4)
        self.wait(3.2)
        self.next_section(r"\ligne[On a]{(P):\ x+2y+2z+d=0}{On recopie les coordonnées du vecteur normal.}")
        self.add_sound("goutte 3")
        self.wait(2.8)
        self.next_section(r"\ligne[Or]{$A\in(P)$, donc $3+0+4+d=0$}{}")
        self.add_sound("goutte 4")
        self.wait(2.2)
        self.next_section(r"\ligne[Alors]{d=-7}{}")
        self.add_sound("goutte 5")
        self.wait(1.5)
        self.next_section(r"\resultat[Donc]{(P):\ x+2y+2z-7=0}{}")
        self.add_sound("accord 3")
        self.wait(2.2)

        T = Espace(p(0, 0.35) * k, 0.66 * k, 4, 22, CENTRE)
        self.next_section("C’est le plan incliné de la bille. Il nous reste à trouver le point de contact.")
        effacer(self)
        self.add_sound("corde 4")
        self.play(FadeIn(bille(T)), run_time=0.7)
        self.wait(2.8)
