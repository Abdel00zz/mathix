#! description {Une flèche, multipliée par un nombre, tourne de l'angle de ce nombre et s'étire de son module. Puis un point fait le tour du cercle de rayon 1, et sa flèche s'allonge.}
class Exponentielle(Scene):
    def construct(self):
        k = TOUT
        O, U = p(-1.5, -2.0) * k, 2.0 * k
        r1, be, r2, al = 1.42, 24 * D, 1.35, 50 * D
        s = ValueTracker(0.0)

        def q(rho, ang):
            """Le point (rho, ang) du triangle de z, après la part s de la multiplication par z'."""
            t = s.get_value()
            return polaire(U * rho * (1 + (r1 - 1) * t), ang + be * t, O)
        plan = feuille(O, -0.5, 2, -0.5, 2.5, U, 0.5)
        A, B = polaire(U * r1, be, O), polaire(U * r2, al, O)
        vw = VGroup(fleche(O, A, CIEL, FORT), point(A, CIEL), nom("z'", CIEL, A + p(0.32, 0.08)), arc(O, 0.8 * k, 0, be, CIEL), nom(r"\beta", CIEL, polaire(1.06 * k, 0.5 * be, O)))

        self.next_section("Multiplions $z$ par $z'$ : sa flèche tourne de l’angle $\\beta$ de $z'$, et elle s’étire.")
        self.add_sound("corde 5")
        vz = VGroup(fleche(O, B, VIOLET, FORT), point(B, VIOLET), nom("z", VIOLET, B + p(-0.06, 0.33)))
        self.play(FadeIn(plan), FadeIn(vz), run_time=0.7)
        self.add_sound("corde 3")
        self.play(FadeIn(vw), run_time=0.6)
        self.wait(1.0)
        vp = always_redraw(lambda: VGroup(fleche(O, q(r2, al), CORAIL, FORT), point(q(r2, al)), arc(O, 1.5 * k, al, al + be * s.get_value(), CIEL)))
        self.add(vp)
        self.add_sound("glisse 2 6 2")
        self.play(s.animate.set_value(1), run_time=2.1, rate_func=DOUX)
        C = q(r2, al)
        self.add_sound("cloche 6")
        self.play(FadeIn(nom("zz'", CORAIL, C + p(-0.2, 0.35))), FadeIn(nom(r"\beta", CIEL, polaire(1.78 * k, al + 0.5 * be, O))), run_time=0.4)
        self.wait(1.2)

        self.next_section(r"\propriete{Les modules se \textbf{multiplient}, les arguments s’\textbf{ajoutent} : $\arg(zz')\equiv\arg(z)+\arg(z')\ [2\pi]$.}")
        self.add_sound("accord 4")
        self.play(FadeIn(arc(O, 1.5 * k, 0, al, VIOLET)), FadeIn(nom(r"\alpha", VIOLET, polaire(1.78 * k, 0.2 * al, O))), run_time=0.6)
        self.wait(0.8)
        self.add_sound("cloche 6")
        self.play(FadeIn(arc(O, 2.45 * k, 0, al + be, OR, FORT)), FadeIn(nom(r"\alpha+\beta", OR, polaire(2.62 * k, 88 * D, O) + p(-0.62, 0))), run_time=0.7)
        self.wait(2.8)

        # Le cercle de rayon 1, et la notation.
        R, P0 = 2.1 * k, ORIGIN
        a, r = ValueTracker(0.02), ValueTracker(1.0)

        def ici():
            return polaire(R * r.get_value(), a.get_value(), P0)
        cadre = feuille(P0, -1.5, 1.5, -1.5, 1.5, R, 0.5)
        cercle = Circle(radius=R, color=GRIS, stroke_width=CONSTRUIT)
        bras = always_redraw(lambda: VGroup(fleche(P0, ici(), CIEL, FORT), point(ici())))
        ang = always_redraw(lambda: VGroup(angle(P0, 0.75 * k, 0, a.get_value()), *([nom(r"\theta", OR, polaire(1.04 * k, 0.5 * a.get_value(), P0))] if a.get_value() > 0.35 else [])))
        self.next_section("Ils s’ajoutent comme des exposants : $e^a\\times e^b=e^{a+b}$. D’où une notation.")
        self.add_sound("goutte 5")
        self.wait(3.0)

        self.next_section(r"\definition{Pour tout réel $\theta$, on pose : $e^{i\theta}=\cos\theta+i\sin\theta$.}")
        self.play(*[FadeOut(x) for x in self.mobjects], run_time=0.4)
        a.set_value(50 * D)
        nm = always_redraw(lambda: nom(r"e^{i\theta}", CORAIL, polaire(R + 0.42, a.get_value(), P0), 38))
        cs = always_redraw(lambda: VGroup(segment(P0, p(ici()[0], 0), VIOLET, FORT), segment(P0, p(0, ici()[1]), ROSE, FORT), tirets(ici(), p(ici()[0], 0)), tirets(ici(), p(0, ici()[1]))))
        self.play(FadeIn(cadre), FadeIn(cercle), FadeIn(nom("1", GRIS, p(R + 0.18, -0.28), PETIT)), FadeIn(cs), FadeIn(bras), FadeIn(ang), FadeIn(nm), FadeIn(nom(r"\cos\theta", VIOLET, p(0.5 * ici()[0], -0.3), PETIT)), FadeIn(nom(r"\sin\theta", ROSE, p(-0.5, 0.5 * ici()[1]), PETIT)), run_time=0.7)
        self.add_sound("accord 4")
        self.wait(3.4)

        self.next_section("Un quart de tour donne $e^{i\\frac{\\pi}{2}}=i$. Un demi-tour donne $e^{i\\pi}=-1$.")
        self.play(*[FadeOut(x) for x in self.mobjects if x not in (cadre, cercle, bras, ang)], run_time=0.3)
        self.add_sound("glisse 2 4 1")
        self.play(a.animate.set_value(PI / 2), run_time=1.0, rate_func=DOUX)
        self.play(FadeIn(nom("i", CORAIL, p(0.3, R + 0.26), 38)), FadeIn(point(p(0, R), GRIS, 0.07)), run_time=0.3)
        self.wait(1.1)
        self.add_sound("glisse 4 6 1")
        self.play(a.animate.set_value(PI), run_time=1.0, rate_func=DOUX)
        self.play(FadeIn(nom("-1", CORAIL, p(-R - 0.36, 0.3), 38)), run_time=0.3)
        self.wait(1.4)

        # Une longueur et un angle.
        self.next_section(r"\propriete{Avec $r=|z|$ et $\theta$ un argument, la \textbf{forme exponentielle} est : $z=re^{i\theta}$.}")
        self.play(*[FadeOut(x) for x in self.mobjects if x not in (cadre, cercle, bras, ang)], a.animate.set_value(40 * D), r.animate.set_value(0.995), run_time=0.8)
        self.add_sound("glisse 3 6 1.4")
        self.play(r.animate.set_value(1.42), run_time=1.4, rate_func=DOUX)
        self.add_sound("accord 4")
        self.play(FadeIn(nom("z", CORAIL, ici() + p(0.3, 0.2))), FadeIn(nom("r", CIEL, polaire(0.9 * R, 40 * D, P0) + 0.3 * normale(polaire(1, 40 * D)))), run_time=0.4)
        self.wait(2.4)

        W, E = 1.35 * k, p(-0.9, -1.9) * k
        a1, a2 = PI / 4, PI / 6
        V1, V2 = polaire(np.sqrt(2) * W, a1, E), polaire(2 * W, a2, E)
        V3 = polaire(2 * np.sqrt(2) * W, a1 + a2, E)
        self.next_section(r"\application{Écrire $Z=(1+i)(\sqrt3+i)$ sous forme exponentielle.}")
        self.play(*[FadeOut(x) for x in self.mobjects], run_time=0.4)
        self.add_sound("goutte 4")
        self.play(FadeIn(feuille(E, -0.5, 2.5, -0.5, 3, W, 0.5)), FadeIn(VGroup(fleche(E, V2, CIEL, FORT), lettre(r"\sqrt3+i", CIEL, V2, p(0.62, 0.06)))), FadeIn(VGroup(fleche(E, V1, VIOLET, FORT), lettre("1+i", VIOLET, V1, p(0.06, 0.38)))), run_time=0.7)
        self.wait(2.0)
        self.next_section(r"\ligne[On a]{1+i=\sqrt2\,e^{i\frac{\pi}{4}}\ \text{ et }\ \sqrt3+i=2\,e^{i\frac{\pi}{6}}}{Un module et un angle pour chacun.}")
        self.add_sound("goutte 3")
        self.play(FadeIn(arc(E, 0.75 * k, 0, a2, CIEL)), FadeIn(arc(E, 1.15 * k, 0, a1, VIOLET)), run_time=0.5)
        self.wait(2.4)
        self.next_section(r"\ligne[Donc]{Z=2\sqrt2\,e^{i\left(\frac{\pi}{4}+\frac{\pi}{6}\right)}}{On multiplie les modules, on ajoute les angles.}")
        self.add_sound("glisse 3 6 1")
        self.play(GrowFromPoint(VGroup(fleche(E, V3, CORAIL, FORT), point(V3)), E), run_time=0.9)
        self.play(FadeIn(arc(E, 1.6 * k, 0, a1 + a2, OR, FORT)), FadeIn(nom("Z", CORAIL, V3 + p(0.3, 0.14))), run_time=0.5)
        self.wait(1.2)
        self.next_section(r"\resultat{=2\sqrt2\,e^{i\frac{5\pi}{12}}}{}")
        self.add_sound("accord 3")
        self.wait(2.4)
