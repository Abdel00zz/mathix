#! description {Les quatre produits de deux nombres complexes remplissent un tableau. Le terme en i au carré change de signe et rejoint les réels.}
class Produit(Scene):
    def construct(self):
        L, T = 2.1, 1.5
        g = ou((-2.7, -0.45), (0.35, 0.55))

        def case(i, j):
            return g + p((i - 0.5) * L, (0.5 - j) * T)

        self.next_section(r"\application{Écrivons $(2+3i)(4-i)$ sous forme algébrique.}")
        titre = MathTex("(", "2", "+3i", ")", "(", "4", "-i", ")", font_size=92, color=IVOIRE).move_to(p(0, 0.3))
        self.add_sound("corde 2")
        self.play(Write(titre), run_time=1.3)
        self.wait(1.9)

        self.next_section("Chaque terme du premier facteur multiplie chaque terme du second.")
        croix = VGroup(Line(g + p(-L, 0), g + p(L, 0), color=GRIS, stroke_width=3), Line(g + p(0, -T), g + p(0, T), color=GRIS, stroke_width=3))
        dessus = VGroup(MathTex("4", font_size=72, color=OR).move_to(case(0, 0) + p(0, 1.12)), MathTex("-i", font_size=72, color=CIEL).move_to(case(1, 0) + p(0, 1.12)))
        cote = VGroup(MathTex("2", font_size=72, color=OR).move_to(case(0, 0) + p(-1.5, 0)), MathTex("3i", font_size=72, color=CIEL).move_to(case(0, 1) + p(-1.5, 0)))
        self.play(titre.animate.move_to(ou((0, 2.65), (0, 3.55))), run_time=0.7, rate_func=DOUX)
        self.play(Create(croix), TransformFromCopy(titre[5], dessus[0]), TransformFromCopy(titre[6], dessus[1]), TransformFromCopy(titre[1], cote[0]), TransformFromCopy(titre[2], cote[1]), run_time=1.3)
        cases = {}
        for k, (i, j, s, couleur) in enumerate(((0, 0, "8", OR), (1, 0, "-2i", CIEL), (0, 1, "12i", CIEL), (1, 1, "-3i^2", CORAIL))):
            m = MathTex(s, font_size=80, color=couleur).move_to(case(i, j))
            self.add_sound(f"cloche {k + 2}")
            self.play(Indicate(dessus[i], color=IVOIRE, scale_factor=1.35), Indicate(cote[j], color=IVOIRE, scale_factor=1.35), FadeIn(m, scale=0.5), run_time=0.8)
            cases[(i, j)] = m
            self.wait(0.25)
        self.wait(0.6)

        self.next_section("Or $i^2=-1$ : $-3i^2$ devient $+3$. C’est un réel !")
        trois = MathTex("+", "3", font_size=80, color=OR).move_to(case(1, 1))
        self.play(Indicate(cases[(1, 1)], color=CORAIL, scale_factor=1.2), run_time=0.9)
        self.add_sound("goutte 6")
        self.play(ReplacementTransform(cases[(1, 1)], trois), run_time=0.8)
        self.wait(1.8)

        self.next_section("Regroupons les réels, puis les termes en $i$.")
        reels = MathTex("8", "+", "3", "=", "11", font_size=68, color=OR).move_to(ou((3.0, 0.75), (0, -1.75)))
        imag = MathTex("-2i", "+", "12i", "=", "10i", font_size=68, color=CIEL).move_to(ou((3.0, -0.35), (0, -2.65)))

        def glisse(terme, but):
            return terme.copy().animate.scale(68 / 80).move_to(but)

        self.add_sound("corde 3")
        self.play(glisse(cases[(0, 0)], reels[0]), glisse(trois, reels[1:3]), run_time=1.0, rate_func=DOUX)
        self.play(FadeIn(reels[3:5]), run_time=0.4)
        self.add_sound("corde 5")
        self.play(glisse(cases[(1, 0)], imag[0]), glisse(cases[(0, 1)], imag[2]), run_time=1.0, rate_func=DOUX)
        self.play(FadeIn(imag[1]), FadeIn(imag[3:5]), run_time=0.4)
        self.wait(1.2)

        self.next_section("Le produit vaut $11+10i$.")
        fin = MathTex("11", "+", "10i", font_size=100, color=IVOIRE).move_to(ou((3.0, -1.75), (0, -3.6)))
        fin[0].set_color(OR)
        fin[2].set_color(CIEL)
        self.add_sound("accord 4")
        self.play(TransformFromCopy(reels[4], fin[0]), TransformFromCopy(imag[4], fin[2]), FadeIn(fin[1]), run_time=1.0)
        self.wait(1.9)

        self.next_section(r"\attention{Une forme algébrique ne garde jamais $i^2$. Remplacez-le par $-1$, et surveillez le signe.}")
        rappel = MathTex("-3", "i^2", "=", "-3", r"\times(-1)", "=", "+3", font_size=62 if HAUT else 84, color=IVOIRE).move_to(ou((0, 0.2), (0, 0.4)))
        rappel[1].set_color(CORAIL)
        rappel[4].set_color(CORAIL)
        rappel[6].set_color(OR)
        self.play(*[FadeOut(o) for o in self.mobjects if o is not trois], trois.animate.scale(62 / 80 if HAUT else 84 / 80).move_to(rappel[6]), run_time=0.8, rate_func=DOUX)
        self.add_sound("cloche 5")
        self.play(FadeIn(rappel[0:6], shift=0.2 * LEFT), run_time=0.8)
        self.wait(4.0)
