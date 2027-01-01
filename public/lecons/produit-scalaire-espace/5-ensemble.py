#! description {Un point se promène, mais sa projection sur une droite ne bouge pas : il reste dans un plan perpendiculaire à cette droite. Quand le nombre k change, le plan glisse.}
class Ensemble(Scene):
    def construct(self):
        k = TOUT
        u = p(1, 1, 3)
        n = unite(u)
        e1 = unite(p(1, -1, 0))
        e2 = vect(n, e1)
        A = p(1, 0, 1)
        S = Espace(p(-0.5, -1.5) * k, 1.05 * k, -10, 17, A)
        kk = ValueTracker(5.0)
        t = ValueTracker(0.0)

        def pied():
            return A + kk.get_value() / 11 * u

        def bouge():
            s = t.get_value()
            r = 1.5 + 0.55 * np.sin(2 * s)
            return pied() + r * (np.cos(s + 0.3) * e1 + 0.95 * np.sin(s + 0.3) * e2)
        axe = always_redraw(lambda: VGroup(droite3(S, A - 0.75 * n, A + 3.6 * n, GRIS, 2.4), fleche3(S, A, A + 0.3 * u, OR), nom(r"\vec u", OR, S.ici(A + 0.17 * u) + p(0.36, -0.06)), lettre3(S, "A", IVOIRE, A, p(-0.3, -0.16), 0.08)))
        mobile = always_redraw(lambda: VGroup(tirets3(S, bouge(), pied()), droit3(S, pied(), n, bouge() - pied(), GRIS, 0.24), fleche3(S, A, bouge(), VIOLET, FORT), lettre3(S, "K", IVOIRE, pied(), p(-0.1, 0.42), 0.08), lettre3(S, "M", CORAIL, bouge(), 0.36 * unite(S.ici(bouge()) - S.ici(pied())) + p(0, 0.1))))
        self.next_section("$M$ se promène, et pourtant $\\vec u\\cdot\\overrightarrow{AM}$ garde la même valeur $k$. Où peut-il aller ?")
        self.add_sound("corde 3")
        self.play(FadeIn(axe), FadeIn(mobile), run_time=0.6)
        self.add_sound("glisse 2 5 3")
        self.play(t.animate.set_value(2.6), run_time=3.2, rate_func=DOUX)
        self.wait(1.2)

        nappe = always_redraw(lambda: plan3(S, pied(), e1, e2, 2.7, 2.5))
        self.next_section("Son projeté $K$ sur la droite de $\\vec u$ reste fixe. $M$ glisse donc dans un plan.")
        self.add_sound("accord 2")
        self.play(FadeIn(nappe), run_time=0.7)
        self.bring_to_front(axe, mobile)
        self.add_sound("glisse 5 2 3")
        self.play(t.animate.set_value(5.2), run_time=3.2, rate_func=DOUX)
        self.wait(0.9)

        self.next_section(r"\propriete{L’ensemble des points $M$ tels que $\vec u\cdot\overrightarrow{AM}=k$ est un \textbf{plan orthogonal} à $\vec u$.}")
        self.add_sound("accord 4")
        self.wait(5.0)

        self.next_section("Quand $k$ diminue, le plan glisse sans tourner. Pour $k=0$, il passe par $A$.")
        self.add_sound("glisse 5 2 2")
        self.play(kk.animate.set_value(0), run_time=2.4, rate_func=DOUX)
        self.add_sound("cloche 4")
        self.wait(2.4)

        self.next_section(r"\application{On donne $A(1\,;0\,;1)$ et $\vec u(1\,;1\,;3)$. Trouver les points $M$ tels que $\vec u\cdot\overrightarrow{AM}=5$.}")
        self.add_sound("glisse 2 5 1.2")
        self.play(kk.animate.set_value(5), run_time=1.4, rate_func=DOUX)
        self.wait(2.2)
        self.next_section(r"\ligne[On a]{\overrightarrow{AM}(x-1\,;y\,;z-1)}{}")
        self.add_sound("goutte 3")
        self.wait(2.2)
        self.next_section(r"\ligne[Alors]{(x-1)+y+3(z-1)=5}{On écrit le produit scalaire avec les coordonnées.}")
        self.add_sound("goutte 4")
        self.wait(2.8)
        self.next_section(r"\ligne[Donc]{x+y+3z-9=0}{}")
        self.add_sound("goutte 5")
        self.wait(2.0)
        self.next_section(r"\resultat{C’est un plan orthogonal à $\vec u$}{Les coefficients un, un, trois sont les coordonnées de u.}")
        self.add_sound("accord 3")
        self.wait(2.8)
