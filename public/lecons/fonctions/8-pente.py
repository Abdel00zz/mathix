#! description {Une machine reçoit une fonction et rend sa pente. Une onde serrée garde sa hauteur, mais sa pente explose. Une ride presque invisible donne une pente énorme.}
class Pente(MovingCameraScene):
    def construct(self):
        k = 0.62 if HAUT else 1.0
        cadre, l = self.camera.frame, self.camera.frame.width
        L = 4.6 * k
        s, n, e = ValueTracker(0.0), ValueTracker(1.0), ValueTracker(0.0)

        def gauche(x, y):
            return p(-5.3 * k + L * x, 0.2 * k + 0.85 * k * y)

        def droite(x, y):
            return p(0.7 * k + L * x, 0.2 * k + 0.85 * k * y)

        def f(x):
            return np.sin(TAU * x) + 0.04 * e.get_value() * np.sin(18 * TAU * x)

        def g(x):
            return np.cos(TAU * x) + 0.72 * e.get_value() * np.cos(18 * TAU * x)
        axes = VGroup(*[fil([o(0, 0), o(1, 0)], IVOIRE, 2.5, 0.45) for o in (gauche, droite)])
        C = trace(f, 0, 1, gauche, CIEL, 6)

        def tangente():
            x = s.get_value()
            a, v = gauche(x, f(x)), unite(p(L, 0.85 * k * TAU * np.cos(TAU * x)))
            return VGroup(Line(a - 0.75 * k * v, a + 0.75 * k * v, color=OR, stroke_width=6), Dot(a, radius=0.1 * k, color=OR), Dot(droite(x, g(x)), radius=0.1 * k, color=OR))
        T = always_redraw(tangente)
        P = always_redraw(lambda: trace(g, 0, max(0.004, s.get_value()), droite, CORAIL, 6))

        self.next_section("Une machine reçoit une fonction et en rend une autre. Celle-ci rend la \\textbf{pente}.")
        self.add_sound("cloche 2")
        self.play(FadeIn(axes), Create(C), run_time=1.0)
        self.play(FadeIn(P), FadeIn(T), run_time=0.4)
        self.add_sound("glisse 5 3 4")
        self.play(s.animate.set_value(1.0), run_time=4.0, rate_func=linear)

        self.next_section(r"\definition{Un \textbf{opérateur} transforme une fonction en une autre, et il respecte les sommes.}")
        self.play(FadeOut(T), run_time=0.4)
        self.wait(3.2)

        self.next_section("Serrons l’onde bleue. Sa hauteur ne change pas. Sa pente explose !")
        self.remove(P, C)
        onde = always_redraw(lambda: VGroup(trace(lambda x: np.sin(TAU * n.get_value() * x), 0, 1, gauche, CIEL, 6, 1.0, 320),
                                            trace(lambda x: n.get_value() * np.cos(TAU * n.get_value() * x), 0, 1, droite, CORAIL, 6, 1.0, 320)))
        self.add(onde)
        self.add_sound("glisse 2 9 4")
        self.play(n.animate.set_value(6.0), cadre.animate.set_width(l * 1.72), run_time=4.0, rate_func=DOUX)
        self.wait(1.6)

        self.next_section("Une ride presque invisible suffit. Regardez ce que la machine en fait.")
        calme = always_redraw(lambda: VGroup(trace(f, 0, 1, gauche, CIEL, 6, 1.0, 420), trace(g, 0, 1, droite, CORAIL, 5, 1.0, 420)))
        self.play(FadeOut(onde), FadeIn(calme), cadre.animate.set_width(l), run_time=1.0)
        self.wait(0.8)
        self.add_sound("grave")
        self.play(e.animate.set_value(1.0), run_time=2.2, rate_func=DOUX)
        self.wait(1.2)

        self.next_section(r"\application{Une ride vaut $0{,}01\sin(100x)$. Quelle est sa plus grande pente ?}")
        self.wait(2.4)
        self.next_section(r"\ligne[On a]{\text{pente}=0{,}01\times 100\cos(100x)=\cos(100x)}{On dérive : le nombre cent sort devant.}")
        self.add_sound("goutte 3")
        self.wait(2.6)
        self.next_section(r"\ligne[Or]{un cosinus ne dépasse jamais $1$}{}")
        self.add_sound("goutte 4")
        self.wait(1.9)
        self.next_section(r"\resultat[Donc]{la plus grande pente est $1$}{}")
        self.add_sound("accord 3")
        self.wait(2.0)

        self.next_section(r"\attention{Un capteur tremble toujours un peu. Sa dérivée tremble \textbf{beaucoup}.}")
        self.wait(3.4)
