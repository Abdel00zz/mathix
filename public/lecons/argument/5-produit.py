#! description {Deux flèches portent deux angles. Le triangle de la première tourne de l'angle de la seconde et s'agrandit : les angles s'ajoutent. Puis le mouvement repart en arrière : l'angle se retire.}
class Produit(Scene):
    def construct(self):
        k = TOUT
        O, U = p(-1.5, -2.0) * k, 2.0 * k
        r1, be, r2, al = 1.42, 22 * D, 1.38, 52 * D
        s = ValueTracker(0.0)

        def q(rho, ang):
            """Le point (rho, ang) du triangle de z, après la part s de la multiplication par z'."""
            t = s.get_value()
            return polaire(U * rho * (1 + (r1 - 1) * t), ang + be * t, O)
        plan = feuille(O, -0.5, 2, -0.5, 2.5, U, 0.5)
        A, B = polaire(U * r1, be, O), polaire(U * r2, al, O)

        self.next_section("Prenons deux nombres $z$ et $z'$, et leurs angles $\\alpha$ et $\\beta$.")
        self.play(FadeIn(plan), FadeIn(graduation(O, p(U, 0), "1")), run_time=0.6)
        vw = VGroup(fleche(O, A, CIEL, FORT), point(A, CIEL), nom("z'", CIEL, A + p(0.32, 0.08)))
        aw = VGroup(angle(O, 0.8 * k, 0, be, CIEL), nom(r"\beta", CIEL, polaire(1.05 * k, 0.5 * be, O)))
        vz = VGroup(fleche(O, B, VIOLET, FORT), point(B, VIOLET), nom("z", VIOLET, B + p(-0.06, 0.33)))
        az = arc(O, 1.4 * k, 0, al, VIOLET)
        na = nom(r"\alpha", VIOLET, polaire(1.64 * k, 0.72 * al, O))
        self.add_sound("corde 5")
        self.play(FadeIn(vz), FadeIn(az), FadeIn(na), run_time=0.7)
        self.add_sound("corde 3")
        self.play(FadeIn(vw), FadeIn(aw), run_time=0.7)
        self.wait(1.9)

        self.next_section("Multiplions par $z'$ : tout le triangle de $z$ tourne de l’angle $\\beta$.")
        tri = always_redraw(lambda: VGroup(plein([O, q(1, 0), q(r2, al)], VIOLET, 0.26).couche("aire"), segment(q(1, 0), q(r2, al), VIOLET, TRAIT)))
        self.play(FadeIn(tri), FadeOut(na), run_time=0.6)
        self.wait(0.9)
        vp = always_redraw(lambda: VGroup(fleche(O, q(r2, al), CORAIL, FORT), point(q(r2, al))))
        arz = always_redraw(lambda: VGroup(arc(O, 1.4 * k, be * s.get_value(), be * s.get_value() + al, VIOLET), nom(r"\alpha", VIOLET, polaire(1.64 * k, be * s.get_value() + 0.72 * al, O))))
        self.add(vp, arz)
        self.remove(az)
        self.add_sound("glisse 2 6 2.4")
        self.play(s.animate.set_value(1), FadeOut(vz), run_time=2.5, rate_func=DOUX)
        C = q(r2, al)
        nc = nom("zz'", CORAIL, C + p(-0.2, 0.35))
        self.add_sound("cloche 6")
        self.play(FadeIn(nc), run_time=0.4)
        self.wait(1.3)

        self.next_section(r"\propriete{Multiplier \textbf{ajoute} les angles : $\arg(zz')\equiv\arg(z)+\arg(z')\ [2\pi]$.}")
        tot = arc(O, 2.35 * k, 0, al + be, OR, FORT)
        self.add_sound("accord 4")
        self.play(FadeIn(tot), run_time=0.8)
        self.wait(4.2)

        self.next_section("Divisons par $z'$ : le triangle revient en arrière. L’angle $\\beta$ est retiré.")
        self.play(FadeOut(tot), FadeOut(nc), run_time=0.4)
        self.add_sound("glisse 6 2 2.2")
        self.play(s.animate.set_value(0), run_time=2.3, rate_func=DOUX)
        self.add_sound("cloche 4")
        self.play(FadeIn(nom(r"\dfrac{zz'}{z'}=z", CORAIL, B + p(-0.15, 0.62))), run_time=0.4)
        self.wait(1.9)

        self.next_section(r"\propriete{Diviser \textbf{retire} un angle : $\arg\left(\dfrac{z}{z'}\right)\equiv\arg(z)-\arg(z')\ [2\pi]$.}")
        self.add_sound("accord 4")
        self.wait(5.0)

        self.next_section(r"\application{Trouver un argument de $Z=\dfrac{1+i\sqrt3}{1+i}$.}")
        self.play(*[FadeOut(x) for x in self.mobjects], run_time=0.4)
        P, W = p(-1.1, -1.9) * k, 1.75 * k
        a1, a2 = PI / 3, PI / 4
        E, F = polaire(2 * W, a1, P), polaire(np.sqrt(2) * W, a2, P)
        self.add_sound("goutte 4")
        self.play(FadeIn(feuille(P, -0.5, 2, -0.5, 2.5, W, 0.5)), FadeIn(VGroup(fleche(P, E, VIOLET, FORT), point(E, VIOLET), nom(r"1+i\sqrt3", VIOLET, E + p(0.86, 0.04)))), run_time=0.6)
        self.play(FadeIn(VGroup(fleche(P, F, CIEL, FORT), point(F, CIEL), nom("1+i", CIEL, F + p(0.6, 0.02)))), run_time=0.5)
        self.wait(1.3)
        self.next_section(r"\ligne[On a]{\arg(1+i\sqrt3)\equiv\dfrac{\pi}{3}\ \text{ et }\ \arg(1+i)\equiv\dfrac{\pi}{4}}{Deux angles usuels.}")
        self.add_sound("goutte 3")
        self.play(FadeIn(arc(P, 1.5 * k, 0, a1, VIOLET)), run_time=0.5)
        self.play(FadeIn(arc(P, 1.0 * k, 0, a2, CIEL)), run_time=0.5)
        self.wait(1.7)
        self.next_section(r"\ligne[Or]{diviser retire l’angle du dénominateur}{}")
        self.add_sound("goutte 4")
        self.wait(1.8)
        self.next_section(r"\ligne[Donc]{\arg(Z)\equiv\dfrac{\pi}{3}-\dfrac{\pi}{4}}{}")
        self.add_sound("goutte 5")
        self.play(FadeIn(angle(P, 2.0 * k, a2, a1, OR, FORT, 0.34)), run_time=0.6)
        self.wait(1.3)
        self.next_section(r"\resultat{\equiv\dfrac{\pi}{12}\ [2\pi]}{}")
        self.add_sound("accord 3")
        self.wait(2.3)
