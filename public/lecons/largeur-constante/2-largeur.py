#! description {Deux droites parallèles serrent un carré, puis un disque. Elles tournent. La largeur du carré varie de 3 à 4,24 ; celle du disque reste égale à 3. Un repère trace la largeur selon l'angle.}
class Largeur(Scene):
    def construct(self):
        C = 3.0
        t = ValueTracker(0)
        cote = ValueTracker(0)
        k = 0.82 if not HAUT else 0.62

        def ici():
            """La figure est au milieu ; elle passe à gauche quand le repère paraît."""
            return p(-3.55 * cote.get_value(), 0.15) if not HAUT else p(0, 1.9)


        def angle():
            return PI / 2 + t.get_value() * DEGREES

        def largeur(x):
            return C * (abs(np.cos(x * DEGREES)) + abs(np.sin(x * DEGREES)))

        def serre_carre():
            a = angle()
            return etau(ici(), a, k * appui_carre(a, C), k * appui_carre(a + PI, C), 2.45 * k / 0.82)

        def serre_disque():
            return etau(ici(), angle(), k * C / 2, k * C / 2, 2.45 * k / 0.82)

        self.next_section("Serrons un carré entre deux droites parallèles.")
        carreau = carre(k * C, CIEL, ici())
        self.play(Create(carreau), run_time=0.9)
        e = serre_carre()
        self.play(FadeIn(e[0], shift=0.8 * DOWN), FadeIn(e[1], shift=0.8 * UP), run_time=1.0)
        self.wait(1.0)

        self.next_section(r"\definition{La \textbf{largeur} d’une figure, dans une direction : la distance entre les deux droites parallèles qui la serrent.}")
        self.wait(0.6)
        self.add_sound("cloche 5")
        self.play(GrowFromCenter(e[2]), run_time=0.8)
        self.wait(3.6)

        self.next_section("Tournons les deux droites. La largeur $\\ell$ du carré change avec l’angle $\\theta$.")
        serre = always_redraw(serre_carre)
        self.remove(e, carreau)
        carreau = always_redraw(lambda: carre(k * C, CIEL, ici()))
        self.add(carreau, serre)
        plan = NumberPlane(x_range=[0, 180, 45], y_range=[0, 5, 1], x_length=4.6 if not HAUT else 5.2, y_length=4.4 if not HAUT else 3.0, soigne=True, noms=[r"\theta\,(^\circ)", r"\ell"])
        plan.move_to(p(3.0, 0.1) if not HAUT else p(0.2, -2.1))
        self.play(cote.animate.set_value(1), FadeIn(plan), run_time=1.1, rate_func=DOUX)
        # La courbe reprend la couleur de la flèche de mesure.
        courbe = always_redraw(lambda: plan.plot(largeur, x_range=[0, max(t.get_value(), 0.5)], color=OR, stroke_width=CONTOUR))
        bout = always_redraw(lambda: etoile(plan.c2p(t.get_value(), largeur(t.get_value())), OR, 0.093))
        self.add(courbe, bout)
        self.add_sound("glisse 1 6 5.6")
        self.play(t.animate.set_value(180), run_time=5.6, rate_func=DOUX)
        self.wait(1.0)

        self.next_section("Avec un disque, la largeur ne change jamais.")
        fixe = plan.plot(largeur, x_range=[0, 180], color=GRIS, stroke_width=APPUI).set_stroke(opacity=0.7)
        self.remove(courbe, bout, serre)
        self.add(fixe)
        t.set_value(0)
        disque = always_redraw(lambda: figure(k * C, CIEL, 0, ici()))
        self.play(FadeOut(carreau), FadeIn(disque), run_time=0.6)
        serre = always_redraw(serre_disque)
        droite = always_redraw(lambda: plan.plot(lambda x: C, x_range=[0, max(t.get_value(), 0.5)], color=OR, stroke_width=CONTOUR))
        bout = always_redraw(lambda: etoile(plan.c2p(t.get_value(), C), OR, 0.093))
        self.add(serre, droite, bout)
        self.add_sound("glisse 3 3 4.4")
        self.play(t.animate.set_value(180), run_time=4.4, rate_func=DOUX)
        self.wait(0.8)

        self.next_section(r"\definition{Une figure est de \textbf{largeur constante} si sa largeur est la même dans toutes les directions.}")
        self.play(FadeOut(plan, fixe, droite, bout), cote.animate.set_value(0), run_time=0.9, rate_func=DOUX)
        self.play(t.animate.set_value(360), run_time=5.0, rate_func=DOUX)
        self.wait(0.6)
