#! description {Un point avance sur le cercle, toujours du même angle. Un losange se construit sur un nombre et son conjugué : son sommet reste sur l'axe réel. Enfin, la courbe du carré du cosinus ondule autour de un demi.}
class Euler(Scene):
    def construct(self):
        k = TOUT
        R, O, th = 2.5 * k, ORIGIN, 32 * D
        plan = feuille(O, -1.25, 1.25, -1.25, 1.25, R, 0.5)
        cercle = Circle(radius=R, color=GRIS, stroke_width=CONSTRUIT)
        t = ValueTracker(0.0)
        bras = always_redraw(lambda: VGroup(fleche(O, polaire(R, t.get_value(), O), CIEL, FORT), point(polaire(R, t.get_value(), O))))

        self.next_section("Multiplions plusieurs fois par $e^{i\\theta}$ : à chaque fois, on tourne du même angle $\\theta$.")
        self.play(FadeIn(plan), FadeIn(cercle), FadeIn(bras), run_time=0.6)
        tags = (r"e^{i\theta}", r"e^{2i\theta}", r"e^{3i\theta}", r"e^{4i\theta}")
        for j in range(1, 5):
            self.add_sound(f"cloche {j + 1}")
            self.play(t.animate.set_value(j * th), FadeIn(arc(O, 1.15 * k, (j - 1) * th + 0.03, j * th - 0.03, OR, TRAIT, 0.18)), run_time=0.6, rate_func=DOUX)
            self.play(FadeIn(VGroup(segment(O, polaire(R, j * th, O), GRIS, GUIDE), point(polaire(R, j * th, O), IVOIRE, 0.07), nom(tags[j - 1], IVOIRE, polaire(R + 0.42, j * th, O), PETIT))), *([FadeIn(nom(r"\theta", OR, polaire(1.48 * k, 0.5 * th, O)))] if j == 1 else []), run_time=0.25)
        self.wait(1.3)

        self.next_section(r"\propriete{\textbf{Formule de Moivre} : $(\cos\theta+i\sin\theta)^n=\cos(n\theta)+i\sin(n\theta)$.}")
        self.add_sound("accord 4")
        self.wait(5.0)

        # Le losange : e^{i theta} et son conjugué.
        a, O2, R2 = ValueTracker(55 * D), p(-1.9, 0) * k, 2.2 * k

        def H():
            return polaire(R2, a.get_value(), O2)

        def B():
            return polaire(R2, -a.get_value(), O2)

        def S():
            return O2 + p(2 * R2 * np.cos(a.get_value()), 0)
        losange = always_redraw(lambda: VGroup(segment(H(), S(), GRIS, CONSTRUIT), segment(B(), S(), GRIS, CONSTRUIT), fleche(O2, H(), CIEL, FORT), fleche(O2, B(), VIOLET, FORT), point(H(), CIEL), point(B(), VIOLET), segment(O2, S(), CORAIL, FORT), point(S())))
        noms = always_redraw(lambda: VGroup(nom(r"e^{i\theta}", CIEL, H() + p(0.05, 0.4)), nom(r"e^{-i\theta}", VIOLET, B() + p(0.05, -0.4)), nom(r"2\cos\theta", CORAIL, S() + p(0.62, -0.32))))
        self.next_section("Ajoutons $e^{i\\theta}$ et son conjugué : la somme reste sur l’axe réel. Elle vaut $2\\cos\\theta$.")
        self.play(*[FadeOut(x) for x in self.mobjects], run_time=0.4)
        self.play(FadeIn(feuille(O2, -0.5, 2, -1, 1, R2, 0.5)), FadeIn(losange), FadeIn(noms), run_time=0.7)
        self.wait(0.9)
        self.add_sound("glisse 5 3 1.6")
        self.play(a.animate.set_value(36 * D), run_time=1.6, rate_func=DOUX)
        self.play(a.animate.set_value(60 * D), run_time=1.8, rate_func=DOUX)
        self.wait(0.9)

        self.next_section(r"\propriete{\textbf{Formules d’Euler} : $\cos\theta=\dfrac{e^{i\theta}+e^{-i\theta}}{2}\ \text{ et }\ \sin\theta=\dfrac{e^{i\theta}-e^{-i\theta}}{2i}$.}")
        self.add_sound("accord 4")
        self.wait(2.6)
        ecart = VGroup(segment(B(), H(), ROSE, FORT), nom(r"2i\sin\theta", ROSE, 0.5 * (H() + S()) + p(0.5, 0.16)))
        self.add_sound("goutte 5")
        self.play(FadeIn(ecart), run_time=0.6)
        self.wait(2.8)

        # Linéariser : la même courbe, écrite sans puissance.
        ux, uy, C = 0.86 * k, 2.3 * k, p(0, -1.1) * k

        def courbe(f, couleur, e=FORT, pas=90):
            return VMobject(stroke_color=couleur, stroke_width=e, fill_opacity=0).set_points_as_corners([C + p(ux * x, uy * f(x)) for x in np.linspace(-PI, PI, pas)])
        axes = VGroup(segment(C + p(-PI * ux - 0.4, 0), C + p(PI * ux + 0.4, 0), GRIS, 2.4), tete(C + p(PI * ux + 0.5, 0), RIGHT, GRIS, 0.19), segment(C + p(0, -0.5), C + p(0, uy + 0.5), GRIS, 2.4), tete(C + p(0, uy + 0.6), UP, GRIS, 0.19),
                      graduation(C, p(PI * ux, 0), r"\pi"), graduation(C, p(-PI * ux, 0), r"-\pi"), graduation(C, p(0, uy), "1", sous=False))
        self.next_section("Pour trouver une primitive de $\\cos^2x$, il faut une somme, sans puissance : on linéarise.")
        self.play(*[FadeOut(x) for x in self.mobjects], run_time=0.4)
        self.play(FadeIn(axes), run_time=0.4)
        self.add_sound("corde 4")
        carre = courbe(lambda x: np.cos(x) ** 2, CIEL)
        self.play(Create(carre), FadeIn(nom(r"\cos^2x", CIEL, C + p(0.62 * k, uy + 0.32))), run_time=1.5)
        self.wait(2.0)
        self.next_section(r"\application{Linéariser $\cos^2x$.}")
        self.add_sound("goutte 3")
        self.wait(1.8)
        self.next_section(r"\ligne[On a]{\cos^2x=\left(\dfrac{e^{ix}+e^{-ix}}{2}\right)^2}{On remplace le cosinus par la formule d’Euler.}")
        self.add_sound("goutte 3")
        self.wait(2.6)
        self.next_section(r"\ligne{=\dfrac{e^{2ix}+2+e^{-2ix}}{4}}{On développe le carré.}")
        self.add_sound("goutte 4")
        self.wait(2.6)
        self.next_section(r"\ligne[Or]{e^{2ix}+e^{-2ix}=2\cos(2x)}{C’est encore la formule d’Euler, avec l’angle double.}")
        self.add_sound("goutte 5")
        self.wait(2.4)
        self.next_section(r"\resultat[Donc]{\cos^2x=\dfrac12+\dfrac12\cos(2x)}{}")
        milieu = tirets(C + p(-PI * ux, 0.5 * uy), C + p(PI * ux, 0.5 * uy), OR)
        self.add_sound("accord 3")
        self.play(FadeIn(milieu), FadeIn(nom(r"\dfrac12", OR, C + p(PI * ux + 0.34, 0.5 * uy), 26)), run_time=0.6)
        self.wait(2.4)
