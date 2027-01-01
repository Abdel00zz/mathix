#! description {La flèche d'un nombre se reflète dans l'axe réel, puis se prolonge de l'autre côté du centre. Quand l'angle change, les trois flèches bougent ensemble.}
class Symetries(Scene):
    def construct(self):
        k = TOUT
        O, R = ORIGIN, 2.45 * k
        a, c = ValueTracker(38 * D), ValueTracker(1.0)
        plan = feuille(O, -3, 3, -3, 3, k, origine=(-0.15, -0.44))
        cercle = Circle(radius=R, color=GRIS, stroke_width=CONSTRUIT, stroke_opacity=0.7)

        def bras(f, tex, couleur):
            def g():
                q = f()
                return VGroup(fleche(O, q, couleur, FORT), point(q, couleur), nom(tex, couleur, q + 0.36 * unite(q - O)))
            return always_redraw(g)

        def Z():
            return polaire(R, a.get_value(), O)

        def conj():
            q = Z()
            return p(q[0], c.get_value() * q[1])

        def opp():
            return -Z()
        z = bras(Z, "z", CORAIL)
        ang = always_redraw(lambda: VGroup(angle(O, 0.9 * k, 0, a.get_value()), nom(r"\theta", OR, polaire(1.17 * k, 0.5 * a.get_value(), O))))

        self.next_section("Reflétons $z$ dans l’axe réel : on obtient son conjugué. L’angle change de signe.")
        self.play(FadeIn(plan), FadeIn(cercle), FadeIn(z), FadeIn(ang), run_time=0.8)
        self.wait(0.8)
        b = always_redraw(lambda: VGroup(fleche(O, conj(), CIEL, FORT), point(conj(), CIEL)))
        pli = always_redraw(lambda: tirets(Z(), conj()))
        self.add(pli, b)
        self.bring_to_front(z)
        self.add_sound("glisse 5 2 1.6")
        self.play(c.animate.set_value(-1), run_time=1.7, rate_func=DOUX)
        self.remove(b)
        zb = bras(conj, r"\bar z", CIEL)
        moins = always_redraw(lambda: VGroup(arc(O, 0.9 * k, 0, -a.get_value(), CIEL), nom(r"-\theta", CIEL, polaire(1.24 * k, -0.5 * a.get_value(), O))))
        self.add(zb)
        self.add_sound("cloche 4")
        self.play(FadeIn(moins), run_time=0.5)
        self.wait(1.9)

        self.next_section("L’opposé est à l’autre bout du diamètre : un demi-tour de plus.")
        t = ValueTracker(0.02)
        demi = always_redraw(lambda: arc(O, 1.6 * k, a.get_value(), a.get_value() + t.get_value(), VIOLET))
        bo = always_redraw(lambda: VGroup(fleche(O, polaire(R, a.get_value() + t.get_value(), O), VIOLET, FORT), point(polaire(R, a.get_value() + t.get_value(), O), VIOLET)))
        self.add(bo, demi)
        self.bring_to_front(z)
        self.add_sound("glisse 2 6 2")
        self.play(t.animate.set_value(PI), run_time=2.0, rate_func=DOUX)
        self.remove(bo)
        zo = bras(opp, "-z", VIOLET)
        npi = always_redraw(lambda: nom(r"+\pi", VIOLET, polaire(1.93 * k, a.get_value() + 0.42 * PI, O)))
        self.add(zo)
        self.add_sound("cloche 5")
        self.play(FadeIn(npi), run_time=0.4)
        self.wait(1.9)

        self.next_section(r"\propriete{Si $\arg(z)\equiv\theta\ [2\pi]$, alors : $\arg(\bar z)\equiv-\theta\quad\text{et}\quad\arg(-z)\equiv\theta+\pi$.}")
        self.add_sound("accord 4")
        self.wait(1.2)
        self.play(a.animate.set_value(56 * D), run_time=1.8, rate_func=DOUX)
        self.play(a.animate.set_value(30 * D), run_time=1.8, rate_func=DOUX)
        self.wait(1.4)

        self.next_section(r"\application{On sait que $\arg(z)\equiv\dfrac{\pi}{5}\ [2\pi]$. Trouver un argument de $-\bar z$.}")
        al = PI / 5
        Zf, B, E = polaire(R, al, O), polaire(R, -al, O), polaire(R, PI - al, O)
        self.play(*[FadeOut(x) for x in self.mobjects if x is not plan and x is not cercle], run_time=0.4)
        self.add_sound("goutte 4")
        self.play(FadeIn(VGroup(fleche(O, Zf, CORAIL, FORT), point(Zf), nom("z", CORAIL, Zf + 0.36 * unite(Zf)), angle(O, 0.72 * k, 0, al), nom(r"\dfrac{\pi}{5}", OR, polaire(1.04 * k, 0.5 * al, O), 26))), run_time=0.7)
        self.wait(2.3)
        self.next_section(r"\ligne[On a]{\arg(\bar z)\equiv-\dfrac{\pi}{5}\ [2\pi]}{Le reflet change le signe de l’angle.}")
        self.add_sound("goutte 3")
        self.play(FadeIn(VGroup(tirets(Zf, B), fleche(O, B, CIEL, FORT), point(B, CIEL), nom(r"\bar z", CIEL, B + 0.36 * unite(B)), arc(O, 0.72 * k, 0, -al, CIEL))), run_time=0.6)
        self.wait(1.8)
        self.next_section(r"\ligne[Or]{l’opposé ajoute un demi-tour}{On part du conjugué, et on traverse le centre.}")
        q = ValueTracker(0.02)
        tourne = always_redraw(lambda: VGroup(fleche(O, polaire(R, q.get_value() - al, O), VIOLET, FORT), point(polaire(R, q.get_value() - al, O), VIOLET), arc(O, 1.42 * k, -al, q.get_value() - al, VIOLET)))
        self.add(tourne)
        self.add_sound("glisse 2 6 1.5")
        self.play(q.animate.set_value(PI), run_time=1.5, rate_func=DOUX)
        self.play(FadeIn(nom(r"-\bar z", VIOLET, E + 0.4 * unite(E))), run_time=0.3)
        self.wait(0.6)
        self.next_section(r"\ligne[Donc]{\arg(-\bar z)\equiv-\dfrac{\pi}{5}+\pi}{}")
        self.add_sound("goutte 5")
        self.wait(1.8)
        self.next_section(r"\resultat{\equiv\dfrac{4\pi}{5}\ [2\pi]}{}")
        self.add_sound("accord 3")
        self.play(FadeIn(arc(O, 1.85 * k, 0, 4 * PI / 5, OR, FORT)), run_time=0.7)
        self.wait(1.7)
