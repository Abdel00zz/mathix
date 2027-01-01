#! description {Un point se reflète dans l'axe réel. Le rectangle du produit revient : deux de ses morceaux se compensent, il ne reste que des réels. Ce fait sert à diviser.}
class Conjugue(Scene):
    def construct(self):
        k = TOUT
        U, O = 1.0 * k, p(-1.8, 0) * k

        def ici(a, b):
            return O + U * p(a, b)
        plan = feuille(O, -1, 5, -3, 3, U)
        Z, B = ici(3, 2), ici(3, -2)
        c = ValueTracker(1.0)

        self.next_section("Reflétons le point $M(z)$ dans l’axe réel : $x$ ne change pas, $y$ change de signe.")
        self.play(FadeIn(plan), run_time=0.5)
        self.add_sound("goutte 4")
        self.play(FadeIn(VGroup(segment(O, ici(3, 0), VIOLET, FORT), segment(ici(3, 0), Z, ROSE, FORT), fleche(O, Z, CORAIL, FORT), lettre("M(z)", CORAIL, Z, p(0.56, 0.24)), nom("x", VIOLET, ici(1.5, 0) + p(0, -0.3)), nom("y", ROSE, ici(3, 1) + p(0.3, 0)))), run_time=0.7)
        self.wait(1.0)
        reflet = always_redraw(lambda: VGroup(segment(ici(3, 0), ici(3, 2 * c.get_value()), ROSE, FORT), fleche(O, ici(3, 2 * c.get_value()), CIEL, FORT), point(ici(3, 2 * c.get_value()), CIEL)))
        self.add(reflet)
        self.add_sound("glisse 5 2 1.6")
        self.play(c.animate.set_value(-1), run_time=1.7, rate_func=DOUX)
        self.play(FadeIn(nom("-y", ROSE, ici(3, -1) + p(0.4, 0))), run_time=0.3)
        self.wait(1.5)

        self.next_section(r"\definition{Le \textbf{conjugué} de $z=x+iy$ est le nombre : $\bar z=x-iy$.}")
        self.add_sound("accord 4")
        self.play(FadeIn(nom(r"M'(\bar z)", CIEL, B + p(0.6, -0.24))), run_time=0.5)
        self.wait(3.6)

        # Le rectangle du paragraphe précédent, avec des côtés conjugués.
        L, l = 2.6 * k, 1.5 * k
        x, y = -2.05 * k, -2.05 * k
        bords = VGroup(nom("x", IVOIRE, p(x + L / 2, y + L + l + 0.3)), nom("iy", IVOIRE, p(x + L + l / 2, y + L + l + 0.3)), nom("x", IVOIRE, p(x - 0.34, y + l + L / 2)), nom("-iy", IVOIRE, p(x - 0.46, y + l / 2)))
        M = [case(x, y + l, L, L, VIOLET), case(x + L, y + l, l, L, ROSE), case(x, y, L, l, ROSE), case(x + L, y, l, l, CORAIL)]
        T = [nom("x^2", VIOLET, M[0].get_center()), nom("ixy", ROSE, M[1].get_center()), nom("-ixy", ROSE, M[2].get_center()), nom("-i^2y^2", CORAIL, M[3].get_center(), PETIT)]
        self.next_section("Multiplions $z$ par $\\bar z$ : les deux morceaux en $i$ sont opposés, ils se compensent.")
        self.play(*[FadeOut(q) for q in self.mobjects], run_time=0.4)
        self.play(FadeIn(bords), *[FadeIn(q) for q in M + T], run_time=0.7)
        self.wait(1.7)
        self.add_sound("grave")
        self.play(*[FadeOut(q) for q in (M[1], M[2], T[1], T[2])], run_time=0.9)
        self.wait(1.6)

        self.next_section(r"\propriete{Le produit $z\bar z$ est un \textbf{réel positif} : $z\bar z=x^2+y^2$.}")
        self.add_sound("accord 4")
        self.play(FadeOut(T[3]), FadeIn(nom("y^2", VIOLET, M[3].get_center())), M[3].animate.set_color(VIOLET), run_time=0.8)
        self.wait(3.4)

        # Diviser : le dénominateur rejoint l'axe réel.
        Q, E = 1.3 * k, p(-1.4, -0.65) * k
        self.next_section(r"\application{Écrire $Z=\dfrac{3+i}{1-i}$ sous forme algébrique.}")
        self.play(*[FadeOut(q) for q in self.mobjects], run_time=0.4)
        W, V, N = ici2(E, Q, 1, -1), ici2(E, Q, 1, 1), ici2(E, Q, 2, 0)
        self.play(FadeIn(feuille(E, -0.5, 3, -1.5, 2.5, Q, 0.5)), run_time=0.4)
        self.add_sound("goutte 3")
        self.play(FadeIn(VGroup(fleche(E, W, CORAIL, FORT), lettre("1-i", CORAIL, W, p(0.56, -0.1)))), run_time=0.5)
        self.wait(2.0)
        self.next_section(r"\ligne[On a]{Z=\dfrac{(3+i)(1+i)}{(1-i)(1+i)}}{On multiplie en haut et en bas par le conjugué du dénominateur.}")
        self.add_sound("glisse 2 5 0.8")
        self.play(FadeIn(tirets(W, V)), FadeIn(VGroup(fleche(E, V, CIEL, FORT), lettre("1+i", CIEL, V, p(0.56, 0.1)))), run_time=0.8)
        self.wait(2.0)
        self.next_section(r"\ligne[Or]{(1-i)(1+i)=1^2+1^2=2}{Le dénominateur est maintenant un réel.}")
        self.add_sound("cloche 5")
        self.play(FadeIn(VGroup(point(N, IVOIRE), nom("2", IVOIRE, N + p(0.14, -0.36)))), run_time=0.5)
        self.wait(2.0)
        self.next_section(r"\ligne[Donc]{Z=\dfrac{3+3i+i-1}{2}=\dfrac{2+4i}{2}}{}")
        self.add_sound("goutte 5")
        self.wait(2.6)
        self.next_section(r"\resultat{Z=1+2i}{}")
        self.add_sound("accord 3")
        self.play(FadeIn(VGroup(fleche(E, ici2(E, Q, 1, 2), OR, FORT), lettre("Z", OR, ici2(E, Q, 1, 2), p(0.34, 0.14)))), run_time=0.6)
        self.wait(1.9)
