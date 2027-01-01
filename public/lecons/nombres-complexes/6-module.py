#! description {Un triangle rectangle mesure la distance d'un point à l'origine. Un vecteur glisse jusqu'à l'origine : sa longueur se calcule de la même façon. Puis un point, à distance fixe, trace un cercle.}
class Module(Scene):
    def construct(self):
        k = TOUT
        U, O = 1.05 * k, p(-2.3, -1.8) * k

        def ici(a, b):
            return O + U * p(a, b)
        plan = feuille(O, -0.5, 5, -0.5, 4, U)
        M = ici(4, 3)
        cotes = VGroup(segment(O, ici(4, 0), VIOLET, FORT), segment(ici(4, 0), M, ROSE, FORT), angle_droit(ici(4, 0), p(-1, 0), p(0, 1), GRIS, 0.24, CONSTRUIT))

        self.next_section("À quelle distance de $O$ est le point $M(4+3i)$ ? Le triangle est rectangle.")
        self.play(FadeIn(plan), run_time=0.5)
        self.add_sound("goutte 4")
        self.play(FadeIn(lettre("M", CORAIL, M, p(0.24, 0.26))), FadeIn(cotes), FadeIn(nom("4", VIOLET, ici(2, 0) + p(0, -0.32))), FadeIn(nom("3", ROSE, ici(4, 1.5) + p(0.28, 0))), run_time=0.7)
        om = segment(O, M, CIEL, FORT)
        q = nom("?", CIEL, 0.5 * (O + M) + p(-0.24, 0.3), 44)
        self.add_sound("cloche 3")
        self.play(Create(om), FadeIn(q), run_time=0.7)
        self.wait(2.2)

        self.next_section("Par le théorème de Pythagore : $OM^2=4^2+3^2=25$, donc $OM=5$.")
        self.add_sound("cloche 6")
        self.play(FadeOut(q), FadeIn(nom("5", CIEL, 0.5 * (O + M) + p(-0.24, 0.3))), run_time=0.5)
        self.wait(2.8)

        self.next_section(r"\definition{Le \textbf{module} de $z=x+iy$ est la distance $OM$ : $|z|=\sqrt{x^2+y^2}$.}")
        self.add_sound("accord 4")
        self.play(Indicate(om, scale_factor=1.0, color=IVOIRE), run_time=0.9)
        self.wait(3.2)

        # Entre deux points : le vecteur glisse jusqu'à O.
        A, B, e = ici(2, 3), ici(5, 1), ValueTracker(0.0)
        O2 = p(-2.6, -0.6) * k

        def la(a, b):
            return O2 + U * p(a, b)
        A, B = la(2, 3), la(5, 1)
        self.next_section("Entre deux points $A$ et $B$, la distance est la longueur de la flèche $z_B-z_A$.")
        self.play(*[FadeOut(x) for x in self.mobjects], run_time=0.4)
        fixe = fleche(A, B, CIEL, FORT)
        ab = VGroup(lettre("A", IVOIRE, A, p(-0.2, 0.3)), lettre("B", IVOIRE, B, p(0.32, 0.12)))
        self.play(FadeIn(feuille(O2, -0.5, 5.5, -2.5, 3.5, U)), FadeIn(ab), FadeIn(fixe), run_time=0.6)
        self.wait(1.0)
        glisse = always_redraw(lambda: fleche(A + e.get_value() * (O2 - A), B + e.get_value() * (O2 - A), CIEL, FORT))
        N = B + O2 - A
        self.add(glisse)
        self.add_sound("glisse 5 2 1.7")
        self.play(e.animate.set_value(1), FadeIn(VGroup(tirets(A, O2), tirets(B, N))), fixe.animate.set_opacity(0.45), run_time=1.8, rate_func=DOUX)
        self.play(FadeIn(lettre("z_B-z_A", CORAIL, N, p(0.3, -0.36))), run_time=0.3)
        self.wait(1.6)

        self.next_section(r"\propriete{La distance entre deux points est le \textbf{module d’une différence} : $AB=|z_B-z_A|$.}")
        self.add_sound("accord 4")
        self.wait(4.2)

        # Une distance fixe : un cercle.
        U2, O3 = 1.15 * k, p(-2.1, -1.2) * k

        def lb(a, b):
            return O3 + U2 * p(a, b)
        C, t = lb(2, 1), ValueTracker(0.6)
        self.next_section(r"\application{Trouver tous les points $M(z)$ tels que : $|z-2-i|=2$.}")
        self.play(*[FadeOut(x) for x in self.mobjects], run_time=0.4)
        self.play(FadeIn(feuille(O3, -0.5, 4.5, -1.5, 3.5, U2)), FadeIn(graduation(O3, p(U2, 0), "1")), FadeIn(graduation(O3, p(0, U2), "i", sous=False)), run_time=0.4)
        self.add_sound("goutte 3")
        seul = lettre("M", CORAIL, polaire(2 * U2, 0.6, C), 0.34 * polaire(1, 0.6))
        self.play(FadeIn(seul), run_time=0.4)
        self.wait(1.6)
        self.next_section(r"\ligne[On a]{z-2-i=z-(2+i)}{On fait paraître une différence de deux affixes.}")
        self.add_sound("goutte 4")
        self.play(FadeIn(lettre("A", IVOIRE, C, p(-0.24, -0.26))), run_time=0.5)
        self.wait(1.7)
        self.next_section(r"\ligne[Alors]{$AM=2$, avec $A(2+i)$}{Le module est une distance.}")
        rayon = always_redraw(lambda: VGroup(segment(C, polaire(2 * U2, t.get_value(), C), CIEL, FORT), lettre("M", CORAIL, polaire(2 * U2, t.get_value(), C), 0.34 * polaire(1, t.get_value())), nom("2", CIEL, polaire(1.1 * U2, t.get_value() + 0.24, C))))
        self.add_sound("goutte 5")
        self.play(FadeIn(rayon), run_time=0.5)
        self.remove(seul)
        self.wait(1.7)
        self.next_section(r"\resultat[Donc]{$M$ décrit le cercle de centre $A$ et de rayon $2$}{}")
        self.add_sound("glisse 2 7 2.4")
        cercle = Arc(radius=2 * U2, arc_center=C, start_angle=0.6, angle=TAU, color=CORAIL, stroke_width=TRAIT)
        self.play(Create(cercle), t.animate.set_value(0.6 + TAU), run_time=2.4, rate_func=DOUX)
        self.add_sound("accord 3")
        self.wait(1.4)
