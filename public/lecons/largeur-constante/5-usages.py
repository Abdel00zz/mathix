#! description {Un triangle de Reuleaux tourne dans un carré en touchant toujours ses quatre côtés. Une pièce à sept côtés arrondis roule entre deux droites. Enfin, le triangle roule sur le sol et son centre monte et descend.}
class Usages(Scene):
    def construct(self):
        a = 4.0
        c = p(0, 0)
        t = ValueTracker(0)

        def centre(s):
            """Le centre du triangle quand il a tourné de s dans le carré."""
            return c + p(a / 2 - appui(-s, a), a / 2 - appui(PI / 2 - s, a))

        self.next_section("Dans un carré de côté $a$, ce triangle tourne en touchant toujours les quatre côtés.")
        boite = Square(side_length=a, color=GRIS, stroke_width=APPUI).move_to(c)
        self.play(Create(boite), run_time=0.8)
        foret = always_redraw(lambda: figure(a, CIEL, 3, centre(t.get_value()), t.get_value()))
        self.play(FadeIn(foret), run_time=0.5)
        self.add_sound("glisse 2 5 4.6")
        self.play(t.animate.set_value(TAU / 3), run_time=4.6, rate_func=DOUX)

        self.next_section("Un foret de cette forme perce donc des trous presque carrés.")
        pointe = always_redraw(lambda: etoile(sommets(a, 3, centre(t.get_value()), t.get_value())[0], OR, 0.1))
        trace = TracedPath(pointe.get_center, stroke_color=OR, stroke_width=MESURE)
        self.add(trace, pointe)
        self.add_sound("glisse 3 6 5")
        self.play(t.animate.set_value(TAU / 3 + TAU), run_time=5.4, rate_func=DOUX)
        self.wait(0.5)

        self.next_section(r"\application{Une pièce à sept côtés est de largeur constante. Son tour mesure $85{,}8$ mm. Quelle est sa largeur ?}")
        self.play(FadeOut(boite, foret, trace, pointe), run_time=0.4)
        w = 3.4
        s = ValueTracker(0)

        def milieu():
            """Le centre de la pièce, qui touche toujours les deux droites."""
            return c + p(0, w / 2 - appui(PI / 2 - s.get_value(), w, 7))

        piece = always_redraw(lambda: VGroup(figure(w, CIEL, 7, milieu(), s.get_value()), figure(0.82 * w, CIEL, 7, milieu(), s.get_value(), 0.0, 2)))
        serre = etau(c, -PI / 2, w / 2, w / 2, 2.6)
        n = lettre("a", 50, OR, c + p(2.75, 0))
        self.play(FadeIn(piece, serre, n), run_time=0.6)
        self.play(s.animate.set_value(0.7), run_time=3.2, rate_func=DOUX)

        self.next_section(r"\ligne{P=\pi a}{C’est le périmètre de toute figure de largeur constante.}")
        self.add_sound("goutte 3")
        self.play(s.animate.set_value(1.2), run_time=2.6, rate_func=DOUX)

        self.next_section(r"\ligne{\iff a=\dfrac{P}{\pi}}{On divise les deux membres par $\pi$.}")
        self.add_sound("goutte 4")
        self.play(s.animate.set_value(1.7), run_time=2.6, rate_func=DOUX)

        self.next_section(r"\ligne{\iff a=\dfrac{85{,}8}{\pi}}{}")
        self.add_sound("goutte 5")
        self.play(s.animate.set_value(2.2), run_time=2.4, rate_func=DOUX)

        self.next_section(r"\resultat{a\approx 27{,}3\ \text{mm}}{Et cela dans toutes les directions : la machine la reconnaît, même si elle tourne.}")
        self.add_sound("accord 4")
        self.play(s.animate.set_value(3.0), run_time=3.4, rate_func=DOUX)

        self.next_section(r"\attention{Largeur constante ne veut pas dire rond. Ici, le centre monte et descend : ce serait une mauvaise roue.}")
        self.play(FadeOut(piece, serre, n), run_time=0.4)
        A = 2.6
        SOL = -1.6
        FIN = 1.62 * PI
        N = 160
        x = [0.0]
        for k in range(N):
            x.append(x[-1] + appui(FIN * (k + 0.5) / N - PI / 2, A) * FIN / N)
        temps = [FIN * k / N for k in range(N + 1)]
        r = ValueTracker(0)

        def moyeu():
            return p(np.interp(r.get_value(), temps, x) - x[-1] / 2, SOL + appui(r.get_value() - PI / 2, A))

        sol = Line(p(-4.6, SOL), p(4.6, SOL), color=GRIS, stroke_width=APPUI)
        roue = always_redraw(lambda: figure(A, CIEL, 3, moyeu(), -r.get_value()))
        axe = always_redraw(lambda: etoile(moyeu(), OR, 0.1))
        chemin = TracedPath(axe.get_center, stroke_color=OR, stroke_width=MESURE)
        self.play(FadeIn(sol, roue, axe), run_time=0.5)
        self.add(chemin)
        self.add_sound("glisse 1 4 5")
        self.play(r.animate.set_value(FIN), run_time=5.4, rate_func=DOUX)
        self.wait(1.6)
