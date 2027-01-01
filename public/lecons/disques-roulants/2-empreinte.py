#! description {La marque dorée dessine deux boucles autour du disque, mais la flèche reprend trois fois sa direction initiale.}
#! point M dans -0.8:0.8 -3.2:-1.6 pas 0.8
class Empreinte(Scene):
    def construct(self):
        O = ORIGIN
        r = 0.8
        R = 2 * r
        a = ValueTracker(0)
        fixe = cadran(O, R)
        guide = orbite(O, R + r)
        roue_mobile = always_redraw(lambda: roule(O, R, r, a.get_value()))
        ligne = always_redraw(lambda: trace(lambda t: marque(O, R, r, t), a.get_value()))

        self.next_section("Replaçons la roue sur le cercle. Observez où le point doré revient au contact.")
        self.add(fixe, ligne, roue_mobile)
        self.wait(0.4)
        self.add_sound("glisse 2 5 3.7")
        self.play(a.animate.set_value(PI), run_time=3.7, rate_func=DOUX)
        bas = bord(R * DOWN, 0.18, OR, 3.5)
        self.add_sound("cloche 5")
        self.play(GrowFromCenter(bas), run_time=0.4)
        self.wait(0.5)

        self.next_section("Une première fois en bas, puis une seconde fois au départ.")
        self.add_sound("glisse 3 6 3.7")
        self.play(a.animate.set_value(TAU), run_time=3.7, rate_func=DOUX)
        haut = bord(R * UP, 0.18, OR, 3.5)
        self.add_sound("cloche 6")
        self.play(GrowFromCenter(haut), run_time=0.4)
        self.wait(0.9)

        self.next_section(r"\attention{Deux retours au \textbf{contact}. Mais la flèche a-t-elle vraiment fait deux tours ?}")
        mystere = nom("?", O, OR, 98)
        self.play(GrowFromCenter(mystere), run_time=0.6)
        self.wait(3.4)

        self.next_section(r"\definition{Dans un repère fixe, la flèche accomplit \textbf{un tour} en tournant de $360^\circ$ dans le même sens.}")
        # Le compteur ne change que lorsque l'aiguille est revenue à la verticale descendante.
        self.remove(ligne)
        self.play(FadeOut(haut, bas, mystere, trace(lambda t: marque(O, R, r, t), TAU)), FadeIn(guide), run_time=0.75)
        a.set_value(0)
        nombre = nom("0", O, IVOIRE, 92)
        self.play(FadeIn(nombre), run_time=0.55)
        self.wait(2.7)

        self.next_section("Comptez chaque retour de la flèche vers le bas.")
        # Chaque empreinte conserve la direction précédente dans le repère de l'écran.
        fantomes = VGroup()
        for k in range(1, 4):
            C = centre(O, R, r, k * TAU / 3)
            suivant = nom(str(k), O, OR, 92)
            self.add_sound(f"glisse {k + 1} {k + 4} 2.5")
            self.play(a.animate.set_value(k * TAU / 3), run_time=2.5, rate_func=DOUX)
            self.add_sound(f"cloche {k + 4}")
            cercle = bord(C, r, GRIS, 2.5, 0.08)
            ombre = VGroup(cercle, aiguille(C, DOWN, r).set_opacity(0.65))
            if k < 3:
                fantomes.add(ombre)
                self.add(ombre)
            self.play(FadeOut(nombre, shift=0.17 * UP), FadeIn(suivant, shift=0.17 * UP), run_time=0.35)
            nombre = suivant
            self.wait(0.65)

        self.next_section(r"\propriete{Pour une révolution autour du disque bleu, la roue fait \textbf{trois tours} sur elle-même.}")
        self.add_sound("accord 4")
        self.wait(3.5)

        self.next_section("Revenons à mi-parcours. Imaginez la direction de la flèche à cet instant.")
        self.remove(roue_mobile)
        self.play(FadeOut(fantomes, nombre, roule(O, R, r, TAU)), run_time=0.55)
        C = (R + r) * DOWN
        empreinte = VGroup(bord(-C, r, CORAIL, 3.2, 0.06), aiguille(-C, DOWN, r))
        M = perle(C, OR, 0.15)
        cibles = VGroup(*[bord(C + r * u(k * PI / 2), 0.135, IVOIRE, 2.5) for k in range(4)])
        self.play(FadeIn(empreinte, roue(C, r), cibles), GrowFromCenter(M), run_time=0.65)
        # À la pause, le rayon suit réellement le geste de l’élève.
        self.add(always_redraw(lambda: trait(C, M.get_center(), OR, 4)))
        self.wait(1.8)

