#! description {Deux notes mêlées forment une seule onde. On enroule cette onde autour d'un point. Quand la vitesse est la bonne, la position moyenne s'écarte : la note est trouvée.}
class Enrouler(Scene):
    def construct(self):
        k = 0.62 if HAUT else 1.0
        T, c, R = 6.0, p(-3.6, 0.1) * k, 1.95 * k
        q = ValueTracker(0.0)      # 0 : fil droit ; 1 : fil enroulé
        v = ValueTracker(1.0)      # tours par seconde de l'enroulement

        def g(s):
            return 0.5 + 0.25 * np.cos(TAU * 2 * s) + 0.25 * np.cos(TAU * 3 * s)
        S = np.linspace(0, T, 1100)

        def roule(w):
            a = PI / 2 - TAU * w * S
            h = R * g(S)
            return [p(c[0] + y * x0, c[1] + y * y0) for y, x0, y0 in zip(h, np.cos(a), np.sin(a))]

        def centre(w):
            a = PI / 2 - TAU * w * S
            h = g(S)
            # Moyenne des points, chaque bout comptant pour moitié.
            d = np.ones(len(S))
            d[0] = d[-1] = 0.5
            return np.array([np.sum(h * np.cos(a) * d), np.sum(h * np.sin(a) * d)]) / np.sum(d)

        u, bas = 1.9 * k, -1.0 * k
        droite = fil([p(-5.7 * k + u * s, bas + 2.1 * k * g(s)) for s in S], OR, 5)

        def courbe():
            # Le fil se courbe : sa base devient un arc de plus en plus serré, puis un simple point.
            m = max(q.get_value(), 0.004)
            a, ro, h = PI / 2 - m * TAU * (S - T / 2), u * (1 - m) / (m * TAU), interpolate(2.1 * k, R, m) * g(S)
            x, y = interpolate(0, c[0], m), interpolate(bas, c[1], m) - ro
            return fil([p(x + (ro + d) * i, y + (ro + d) * j) for d, i, j in zip(h, np.cos(a), np.sin(a))], OR, interpolate(5, 3.2, m))
        sol = fil([p(-5.7 * k, bas), p(5.7 * k, bas)], IVOIRE, 2, 0.35)

        self.next_section("Deux notes sonnent ensemble. L’air ne porte qu’une seule onde.")
        self.add_sound("corde 2")
        self.add_sound("corde 5")
        self.play(FadeIn(sol), Create(droite), run_time=2.6, rate_func=linear)
        self.wait(1.4)
        self.next_section("Comment retrouver chaque note dans ce mélange ?")
        self.wait(2.6)

        self.next_section("Enroulons cette onde autour d’un point, à vitesse régulière.")
        bande = always_redraw(courbe)
        self.remove(droite)
        self.add(bande)
        pivot = Dot(c, radius=0.07 * k, color=IVOIRE)
        self.add_sound("glisse 3 6 3")
        self.play(FadeOut(sol), run_time=0.3)
        self.play(q.animate.set_value(1.0), run_time=3.2, rate_func=DOUX)
        self.play(FadeIn(pivot), run_time=0.3)
        self.wait(0.8)

        self.next_section(r"Le point rouge est la \textbf{moyenne} de toutes les positions. Ici, il reste au milieu.")
        cv = always_redraw(lambda: fil(roule(v.get_value()), OR, 3.2, 0.9))

        def M():
            x, y = centre(v.get_value())
            return p(c[0] + R * x, c[1] + R * y)
        G = always_redraw(lambda: VGroup(fil([c, M()], CORAIL, 7), Dot(M(), radius=0.14 * k, color=CORAIL)))
        self.remove(bande)
        self.add(cv)
        self.add_sound("goutte 4")
        self.play(FadeIn(G), run_time=0.6)
        self.wait(2.8)

        # À droite : l'écart de la position moyenne, selon la vitesse d'enroulement.
        x0, e, y0, h = -0.1 * k, 1.75 * k, -1.35 * k, 15.0 * k
        W = np.linspace(1.0, 4.0, 421)
        E = [float(np.linalg.norm(centre(w))) for w in W]
        axe = fil([p(x0, y0), p(x0 + 3.25 * e, y0)], IVOIRE, 3, 0.6)
        marques = VGroup(*[VGroup(fil([p(x0 + (w - 1) * e, y0), p(x0 + (w - 1) * e, y0 - 0.1 * k)], IVOIRE, 3, 0.6), MathTex(str(w), font_size=34, color=IVOIRE).move_to(p(x0 + (w - 1) * e, y0 - 0.38 * k))) for w in (1, 2, 3, 4)])

        def releve():
            m = max(2, int(round((v.get_value() - 1.0) * 140)) + 1)
            P = [p(x0 + (w - 1) * e, y0 + h * y) for w, y in zip(W[:m], E[:m])]
            return VGroup(fil(P, CORAIL, 5), Dot(P[-1], radius=0.1 * k, color=CORAIL))
        trace = always_redraw(releve)
        self.next_section("Enroulons plus vite. À $2$ tours par seconde, le fil penche d’un seul côté !")
        self.play(FadeIn(axe), FadeIn(marques), FadeIn(trace), run_time=0.5)
        self.add_sound("glisse 2 5 3")
        self.play(v.animate.set_value(2.0), run_time=3.2, rate_func=DOUX)
        self.add_sound("corde 2")
        self.wait(1.8)

        self.next_section("Continuons. Il penche encore à $3$ tours par seconde. À $4$, tout s’équilibre.")
        self.play(v.animate.set_value(3.0), run_time=2.4, rate_func=DOUX)
        self.add_sound("corde 5")
        self.wait(0.9)
        self.play(v.animate.set_value(4.0), run_time=2.4, rate_func=DOUX)
        self.wait(0.4)

        self.next_section(r"\definition{Cette courbe est le \textbf{spectre}. Chaque grand pic donne une fréquence présente dans l’onde.}")
        self.add_sound("accord 3")
        self.wait(4.0)
