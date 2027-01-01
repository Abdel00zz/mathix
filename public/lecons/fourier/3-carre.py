#! description {Des ondes rondes s'ajoutent une par une et se rapprochent d'une onde à angles droits. Près du saut, une petite bosse dépasse toujours.}
class Carre(MovingCameraScene):
    def construct(self):
        k = 0.62 if HAUT else 1.0
        u, H = 1.62 * k, 1.75 * k
        A, B = -PI * 1.16, PI * 1.16

        def somme(x, n):
            """Les n premières ondes impaires ; une valeur entre deux entiers fait entrer la dernière doucement."""
            S, m = 0 * x, int(np.ceil(n))
            for j in range(1, m + 1):
                S = S + min(1.0, n - j + 1) * np.sin((2 * j - 1) * x) / (2 * j - 1)
            return 4 / PI * S

        def courbe(n, couleur=OR, e=6.0, clair=1.0, a=A, b=B, q=700):
            X = np.linspace(a, b, q)
            Y = somme(X, n)
            return fil([p(u * x, H * y) for x, y in zip(X, Y)], couleur, e, clair)

        cible = VGroup(*[fil([p(u * a, H * y), p(u * b, H * y)], IVOIRE, 5, 0.8) for a, b, y in ((A, -PI, 1), (-PI, 0, -1), (0, PI, 1), (PI, B, -1))],
                       *[DashedLine(p(u * a, -H), p(u * a, H), color=IVOIRE, stroke_width=3, stroke_opacity=0.5) for a in (-PI, 0, PI)])
        axe = fil([p(u * A, 0), p(u * B, 0)], IVOIRE, 2, 0.3)

        self.next_section("Voici une onde à angles droits. Peut-on la fabriquer avec des ondes rondes ?")
        self.add_sound("corde 2")
        self.play(FadeIn(axe), Create(cible), run_time=1.8)
        self.wait(2.4)

        self.next_section(r"Partons de $\sin(x)$. Ajoutons $\dfrac13\sin(3x)$, puis $\dfrac15\sin(5x)$.")
        n = ValueTracker(1.0)
        S = always_redraw(lambda: courbe(n.get_value()))
        self.add_sound("cloche 2")
        premiere = courbe(1)
        self.play(cible.animate.set_stroke(opacity=0.42), Create(premiere), run_time=1.5)
        self.remove(premiere)
        self.add(S)
        self.wait(0.7)
        for j in (2, 3):
            self.add_sound(f"cloche {1 + 2 * j}")
            self.play(n.animate.set_value(float(j)), run_time=1.3, rate_func=DOUX)
            self.wait(0.6)

        self.next_section(r"\propriete{Avec les ondes \textbf{impaires} $1$, $3$, $5$, $7$…, la somme se rapproche de l’onde carrée.}")
        self.add_sound("glisse 3 9 4")
        self.play(n.animate.set_value(12.0), run_time=4.2, rate_func=DOUX)
        self.wait(1.6)

        self.next_section("Approchons-nous du saut. Une petite bosse dépasse. Va-t-elle disparaître ?")
        cadre, l = self.camera.frame, self.camera.frame.width
        coin = p(u * 0.62, H * 0.86)
        # De près, seule la courbe autour du saut se redessine, avec assez de points pour rester lisse.
        pres = always_redraw(lambda: courbe(n.get_value(), OR, 6, 1.0, -0.35, 3.05, 1300))
        self.add_sound("souffle 3")
        self.play(cadre.animate.move_to(coin).set_width(l * 0.34), run_time=2.2, rate_func=DOUX)
        self.remove(S)
        self.add(pres)
        self.wait(2.0)

        self.next_section(r"\attention{La bosse devient plus fine, mais elle dépasse toujours d’environ $9\,\%$ du saut.}")
        haut = DashedLine(p(u * -0.1, H * 1.179), p(u * 1.45, H * 1.179), color=CORAIL, stroke_width=4)
        self.add_sound("corde 6")
        self.play(Create(haut), run_time=0.8)
        self.add_sound("glisse 5 10 4")
        self.play(n.animate.set_value(45.0), run_time=4.4, rate_func=DOUX)
        self.wait(1.4)
