#! description {Une planche avance sur des rouleaux. Ronds, ils la gardent à la même hauteur ; carrés, ils la font monter et descendre ; en triangle arrondi, ils la gardent encore à la même hauteur.}
class Rouleaux(Scene):
    def construct(self):
        A = 2.2
        SOL = -2.0
        FIN = 2.7
        t = ValueTracker(0)
        sol = Line(p(-BORD, SOL), p(BORD, SOL), color=GRIS, stroke_width=APPUI).couche("axes")
        places = [-3.5, 0.0, 3.5] if not HAUT else [-2.3, 0.0, 2.3]

        def bas(genre, s):
            """La hauteur du centre quand le rouleau a tourné de s vers la droite."""
            return appui_carre(s - PI / 2, 0.8 * A) if genre == "carré" else appui(s - PI / 2, A, 3 if genre == "arcs" else 0)

        def haut(genre, s):
            return appui_carre(s + PI / 2, 0.8 * A) if genre == "carré" else appui(s + PI / 2, A, 3 if genre == "arcs" else 0)

        # Le chemin déjà parcouru : le centre avance de sa hauteur, la planche avance de la sienne.
        N = 120
        chemins = {}
        for genre in ["rond", "carré", "arcs"]:
            x, y = [0.0], [0.0]
            for k in range(N):
                s = FIN * (k + 0.5) / N
                x.append(x[-1] + bas(genre, s) * FIN / N)
                y.append(y[-1] + (bas(genre, s) + haut(genre, s)) * FIN / N)
            chemins[genre] = (x, y)
        temps = [FIN * k / N for k in range(N + 1)]

        def train(genre):
            s = t.get_value()
            x = np.interp(s, temps, chemins[genre][0]) - chemins[genre][0][-1] / 2
            avance = np.interp(s, temps, chemins[genre][1]) - chemins[genre][1][-1] / 2
            b, h = bas(genre, s), haut(genre, s)
            g = VGroup()
            for q in places:
                c = p(q + x, SOL + b)
                forme = carre(0.8 * A, CIEL, c, -s) if genre == "carré" else figure(A, CIEL, 3 if genre == "arcs" else 0, c, -s)
                g.add(forme, Line(c, c + 0.35 * A * vers(PI / 2 - s), color=CIEL, stroke_width=2.6), Dot(c, radius=0.072, color=OR))
            y = SOL + b + h
            l = 9.6 if not HAUT else 6.2
            planche = RoundedRectangle(width=l, height=0.3, corner_radius=0.1, color=IVOIRE).set_stroke(IVOIRE, APPUI).set_fill(IVOIRE, 0.14).move_to(p(avance, y + 0.17))
            caisse = VGroup(*[RoundedRectangle(width=1.1, height=0.8, corner_radius=0.08, color=GRIS).set_stroke(GRIS, APPUI).set_fill(GRIS, 0.11).move_to(p(avance + d, y + 0.72)) for d in ([-1.3, 0, 1.3] if not HAUT else [0])])
            g.add(planche, caisse)
            return g

        def passe(genre, dure):
            t.set_value(0)
            g = always_redraw(lambda: train(genre))
            self.play(FadeIn(g), run_time=0.6)
            self.add_sound("glisse 2 5 " + str(dure))
            self.play(t.animate.set_value(FIN), run_time=dure, rate_func=DOUX)
            return g

        niveau = DashedLine(p(-BORD, SOL + A), p(BORD, SOL + A), color=OR, stroke_width=3, dash_length=0.16).couche("devant")
        self.next_section("Une planche avance sur des rouleaux ronds. Elle reste toujours à la même hauteur.")
        self.add(sol)
        g = passe("rond", 5.0)
        self.play(Create(niveau), run_time=0.8)
        self.wait(1.2)

        self.next_section("Avec des rouleaux carrés, elle monte et elle descend.")
        self.play(FadeOut(g, niveau), run_time=0.4)
        g = passe("carré", 5.6)
        self.wait(0.6)

        self.next_section("Changeons encore de rouleaux. Ceux-ci ne sont pas ronds.")
        self.play(FadeOut(g), run_time=0.4)
        t.set_value(0)
        g = always_redraw(lambda: train("arcs"))
        self.play(FadeIn(g), run_time=0.7)
        self.wait(2.4)

        self.next_section("Pourtant, la planche reste encore à la même hauteur !")
        self.play(FadeIn(niveau), run_time=0.5)
        self.add_sound("glisse 2 5 6")
        self.play(t.animate.set_value(FIN), run_time=6.0, rate_func=DOUX)
        self.add_sound("accord 3")
        self.wait(1.4)
