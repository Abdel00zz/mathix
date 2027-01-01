#! description {On bloque la flèche contre le rayon tournant, puis on libère la roue. La trajectoire du centre explique le tour supplémentaire.}
class Centre(Scene):
    def construct(self):
        O = ORIGIN
        r = 0.81
        R = 2 * r
        a = ValueTracker(0)

        def axe(t):
            return trait(O, centre(O, R, r, t), GLACE, 3.5)

        def bloque():
            t = a.get_value()
            C = centre(O, R, r, t)
            return VGroup(axe(t), mobile(C, r, t))

        fixe = cadran(O, R)
        origine = perle(O, GLACE)
        glisse = always_redraw(bloque)
        self.next_section("Gardons la flèche dirigée vers le centre du disque bleu. Cette fois, la roue glisse.")
        self.add(fixe, glisse, origine)
        self.add_sound("corde 2")
        self.wait(1.0)
        self.play(a.animate.set_value(PI / 2), run_time=2.8, rate_func=DOUX)
        self.wait(0.7)

        self.next_section("La flèche suit la ligne des centres. À elle seule, cette ligne pivote d’un tour.")
        self.add_sound("glisse 2 6 5")
        self.play(a.animate.set_value(TAU), run_time=5, rate_func=DOUX)
        self.add_sound("cloche 6")
        self.wait(0.5)

        self.next_section("Reprenons le roulement sans glissement. Suivez maintenant le centre de la roue.")
        self.remove(glisse)
        b = ValueTracker(0)
        tour = always_redraw(lambda: VGroup(axe(b.get_value()), roule(O, R, r, b.get_value())))
        trajet = always_redraw(lambda: Arc(radius=R + r, arc_center=O, start_angle=PI / 2, angle=-max(0.001, b.get_value()), color=IVOIRE, stroke_width=3.3))
        self.add(trajet, tour)
        self.add_sound("glisse 2 5 5")
        self.play(b.animate.set_value(TAU), run_time=5, rate_func=DOUX)
        self.wait(0.5)

        self.next_section(r"Le grand rayon $R$ et le petit rayon $r$ s’ajoutent. La trajectoire du centre a pour rayon $R+r$.")
        C = (R + r) * UP
        T = R * UP
        self.remove(tour)
        rayons = VGroup(trait(O, T, CIEL, 6), trait(T, C, OR, 6), origine, perle(T, OR), perle(C, IVOIRE))
        legendes = VGroup(nom("R", 0.5 * T + 0.41 * RIGHT, CIEL, 58), nom("r", (C + T) / 2 + 0.32 * RIGHT, OR, 50))
        self.add(roue(C, r), rayons)
        self.add_sound("cloche 4")
        self.play(FadeIn(legendes), run_time=0.75)
        self.wait(3.75)

        self.next_section(r"\propriete{Divisons la longueur du trajet du centre par le périmètre de la roue.}")
        self.wait(3.8)
        self.next_section(r"\ligne{N=\dfrac{2\pi(R+r)}{2\pi r}}{En haut, le trajet du centre. En bas, la longueur parcourue en un tour.}")
        self.add_sound("corde 3")
        self.wait(3.8)
        self.next_section(r"\ligne{=\dfrac{R+r}{r}}{Les deux facteurs $2\pi$ se simplifient.}")
        self.add_sound("cloche 4")
        self.wait(2.8)
        self.next_section(r"\resultat{=\dfrac{R}{r}+1}{Le tour supplémentaire vient de la rotation de la ligne des centres.}")
        self.add_sound("accord 5")
        self.wait(4.6)

