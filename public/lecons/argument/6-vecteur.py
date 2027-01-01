#! description {Un vecteur est dessiné loin du centre. Il glisse sans tourner jusqu'à l'origine : il devient la flèche d'un nombre, et sa direction se mesure.}
class Vecteur(Scene):
    def construct(self):
        k = TOUT
        U = 1.0 * k
        O = p(-1.4, -2.2) * k
        s = ValueTracker(0.0)

        def ici(x, y):
            return O + U * p(x, y)
        plan = feuille(O, -1, 5, -0.5, 5, U, 1.0, vecteurs=True)
        A, B = ici(2, 1), ici(4, 4)
        d = np.arctan2(3, 2)

        def bouts(a, b, da, db):
            return VGroup(VGroup(point(a, IVOIRE), nom("A", IVOIRE, a + da)), VGroup(point(b, IVOIRE), nom("B", IVOIRE, b + db)))
        pts = bouts(A, B, p(0.08, -0.34), p(0.3, 0.16))
        fixe = fleche(A, B, CIEL, FORT)

        self.next_section("Le vecteur $\\overrightarrow{AB}$ ne part pas de $O$. Comment mesurer sa direction ?")
        self.play(FadeIn(plan), run_time=0.6)
        self.add_sound("goutte 3")
        self.play(FadeIn(pts), run_time=0.5)
        self.play(GrowFromPoint(fixe, A), run_time=0.7)
        self.bring_to_front(pts)
        self.add_sound("cloche 3")
        self.play(FadeIn(tirets(A, A + p(1.9 * k, 0))), FadeIn(nom("?", MAUVE, polaire(0.95 * k, 0.5 * d, A), 44)), run_time=0.5)
        self.wait(2.4)

        self.next_section("Glissons-le jusqu’à $O$, sans le tourner. Il devient la flèche du nombre $z_B-z_A$.")

        def copie():
            e = s.get_value() * (O - A)
            return VGroup(fleche(A + e, B + e, CIEL, FORT))
        g = always_redraw(copie)
        chemin = VGroup(tirets(A, O), tirets(B, B + O - A))
        self.add(g)
        self.play(*[FadeOut(x) for x in self.mobjects if x not in (plan, pts, fixe, g)], run_time=0.3)
        self.add_sound("glisse 5 2 2")
        self.play(s.animate.set_value(1), FadeIn(chemin), fixe.animate.set_opacity(0.4), run_time=2.2, rate_func=DOUX)
        N = B + O - A
        self.add_sound("cloche 5")
        self.play(FadeIn(VGroup(point(N), nom("z_B-z_A", CORAIL, N + p(-0.9, 0.12)))), run_time=0.5)
        self.wait(2.4)

        self.next_section(r"\propriete{Un argument de $z_B-z_A$ est une mesure de l’angle $(\vec e_1\,;\overrightarrow{AB})$.}")
        self.add_sound("accord 4")
        self.play(FadeIn(angle(O, 0.85 * k, 0, d)), FadeIn(angle(A, 0.85 * k, 0, d)), FadeIn(tirets(A, A + p(1.9 * k, 0))), run_time=0.8)
        self.wait(4.6)

        self.next_section(r"\attention{On écrit \textbf{l’arrivée} moins le départ. À l’envers, l’angle change d’un demi-tour.}")
        self.play(*[FadeOut(x) for x in self.mobjects if x is not plan and x is not pts], run_time=0.3)
        h = ValueTracker(0.02)
        milieu = 0.5 * (A + B)
        l = 0.5 * np.linalg.norm(B - A)
        tourne = always_redraw(lambda: VGroup(fleche(polaire(l, d + PI + h.get_value(), milieu), polaire(l, d + h.get_value(), milieu), VIOLET, FORT)))
        self.add(tourne)
        self.wait(0.7)
        self.add_sound("glisse 2 6 1.8")
        self.play(h.animate.set_value(PI), run_time=1.8, rate_func=DOUX)
        self.add_sound("cloche 4")
        self.play(FadeIn(nom(r"\overrightarrow{BA}", VIOLET, milieu + 0.56 * normale(polaire(1, d)))), run_time=0.4)
        self.wait(2.0)

        self.next_section(r"\application{On donne $A(4+i)$ et $B(1+4i)$. Mesurer l’angle $(\vec e_1\,;\overrightarrow{AB})$.}")
        self.play(*[FadeOut(x) for x in self.mobjects if x is not plan], run_time=0.4)
        A, B, t = ici(4, 1), ici(1, 4), 3 * PI / 4
        self.add_sound("goutte 4")
        self.play(FadeIn(bouts(A, B, p(0.18, -0.32), p(-0.12, 0.34))), FadeIn(fleche(A, B, CIEL, FORT)), FadeIn(tirets(A, A + p(1.1 * k, 0))), run_time=0.7)
        self.wait(2.0)
        self.next_section(r"\ligne[On a]{z_B-z_A=(1+4i)-(4+i)}{L’arrivée moins le départ.}")
        self.add_sound("goutte 3")
        self.wait(2.2)
        self.next_section(r"\ligne{=-3+3i=3(-1+i)}{On met le nombre positif trois en facteur.}")
        self.add_sound("goutte 4")
        self.wait(2.4)
        self.next_section(r"\ligne[Or]{\arg(-1+i)\equiv\dfrac{3\pi}{4}\ [2\pi]}{Multiplier par trois ne change pas l’angle.}")
        self.add_sound("goutte 5")
        self.wait(2.2)
        self.next_section(r"\resultat[Donc]{(\vec e_1\,;\overrightarrow{AB})\equiv\dfrac{3\pi}{4}\ [2\pi]}{}")
        b = ValueTracker(0.02)
        self.add(always_redraw(lambda: angle(A, 0.8 * k, 0, b.get_value())))
        self.add_sound("accord 3")
        self.play(b.animate.set_value(t), run_time=0.9, rate_func=DOUX)
        self.play(FadeIn(nom(r"\dfrac{3\pi}{4}", OR, polaire(1.12 * k, 0.42 * t, A), 26)), run_time=0.3)
        self.wait(1.4)
