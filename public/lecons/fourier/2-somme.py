#! description {Une petite roue tourne au bord d'une grande, trois fois plus vite. La hauteur de la plume est la somme des deux hauteurs. Elle dessine une onde nouvelle.}
class Somme(MovingCameraScene):
    def construct(self):
        k = 0.62 if HAUT else 1.0
        R, c, g, u = 1.4 * k, p(-4.15, 0.35) * k, -2.1 * k, 1.22 * k
        t = ValueTracker(0.0)
        deux = ValueTracker(0.0)

        def h1(x):
            return R * np.sin(x)

        def h2(x):
            return R / 3 * np.sin(3 * x)

        def onde(h, couleur, e, clair=1.0, fin=None):
            b = t.get_value() if fin is None else fin
            return fil([p(g + u * x, c[1] + h(x)) for x in np.linspace(0, max(b, 0.01), 140)], couleur, e, clair)

        axe = fil([p(g, c[1]), p(g + u * TAU, c[1])], IVOIRE, 2, 0.35)
        sol = fil([p(c[0], c[1]), p(g, c[1])], IVOIRE, 2, 0.18)

        def machine():
            x, m = t.get_value(), deux.get_value()
            a = c + R * p(np.cos(x), np.sin(x))
            b = a + m * R / 3 * p(np.cos(3 * x), np.sin(3 * x))
            G = VGroup(cercle(c, R, CIEL, 4, 0.9), fil([c, a], IVOIRE, 4))
            if m > 0.02:
                G.add(cercle(a, m * R / 3, CORAIL, 4, 0.9), fil([a, b], IVOIRE, 4))
            G.add(fil([b, p(g + u * x, b[1])], OR, 2, 0.55), Dot(b, radius=0.1 * k, color=OR), Dot(p(g + u * x, b[1]), radius=0.1 * k, color=OR))
            return G
        M = always_redraw(machine)
        trace = always_redraw(lambda: onde(lambda x: h1(x) + deux.get_value() * h2(x), OR, 6))

        self.next_section("Une roue tourne. À droite, sa hauteur s’écrit au fil du temps.")
        self.play(FadeIn(axe), FadeIn(sol), FadeIn(M), run_time=0.8)
        self.add(trace)
        self.add_sound("glisse 2 5 4")
        self.play(t.animate.set_value(TAU), run_time=4, rate_func=linear)

        self.next_section("Posons une petite roue sur son bord. Elle tourne trois fois plus vite.")
        ancienne = onde(h1, CIEL, 3, 0.75, TAU)
        self.add(ancienne)
        t.set_value(0.0)
        self.add_sound("goutte 6")
        self.play(deux.animate.set_value(1.0), run_time=1.0, rate_func=DOUX)
        self.add_sound("glisse 2 6 5")
        self.play(t.animate.set_value(TAU), run_time=5, rate_func=linear)

        self.next_section(r"\propriete{À chaque instant, les deux hauteurs \textbf{s’ajoutent}.}")
        petite = onde(h2, CORAIL, 3, 0.9, TAU)
        self.add_sound("corde 5")
        cadre = self.camera.frame
        self.play(FadeIn(petite), FadeOut(M), FadeOut(trace), FadeOut(sol), cadre.animate.move_to(p(g + u * PI, c[1] - 0.25 * k)).set_width(cadre.width * 0.8), run_time=1.4, rate_func=DOUX)
        somme = onde(lambda x: h1(x) + h2(x), OR, 6, 1.0, TAU)
        self.add(somme)
        s = ValueTracker(0.35)

        def barres():
            x = s.get_value()
            X, a, b = g + u * x, h1(x), h2(x)
            return VGroup(
                fil([p(X, c[1]), p(X, c[1] + a)], CIEL, 9), fil([p(X + 0.14 * k, c[1] + a), p(X + 0.14 * k, c[1] + a + b)], CORAIL, 9),
                Dot(p(X, c[1] + a + b), radius=0.11 * k, color=OR))
        B = always_redraw(barres)
        self.add(B)
        self.play(s.animate.set_value(2.75), run_time=3.2, rate_func=DOUX)
        self.play(s.animate.set_value(PI / 2), run_time=1.4, rate_func=DOUX)

        self.next_section(r"\application{Au sommet, la grande onde vaut $1$. La petite vaut alors $-\dfrac13$. Quelle est la hauteur totale ?}")
        un, tiers = MathTex("1", font_size=40, color=CIEL).move_to(p(g + u * PI / 2 - 0.28 * k, c[1] + 0.5 * R)), MathTex(r"-\tfrac13", font_size=40, color=CORAIL).move_to(p(g + u * PI / 2 + 0.2 * k, c[1] + R + 0.48 * k))
        self.play(FadeIn(un), FadeIn(tiers), run_time=0.6)
        self.wait(3.2)
        self.next_section(r"\ligne[On a]{h=1+\left(-\dfrac13\right)=\dfrac23}{On ajoute les deux hauteurs, avec leur signe.}")
        self.add_sound("goutte 3")
        self.wait(2.2)
        self.next_section(r"\resultat[Donc]{la hauteur totale est $\dfrac23$}{}")
        self.add_sound("accord 3")
        self.wait(2.4)
