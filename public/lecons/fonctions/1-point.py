#! description {Deux barres donnent un point du plan, trois barres un point de l'espace. Avec une infinité de barres serrées, la liste devient une courbe : une fonction est un seul point.}
class Point(ThreeDScene):
    def construct(self):
        z = 0.62 if HAUT else 1.0
        a = [ValueTracker(v) for v in (1.2, 0.8, 0.0)]
        T = (CIEL, CORAIL, VIOLET)
        C = p(2.2, 0, -0.6)
        self.set_camera_orientation(phi=0, theta=-90 * D, zoom=z, focal_distance=60)

        # À gauche, la liste : des barres qui font face à l'écran. À droite, le point.
        def liste():
            G = VGroup(fil([p(-4.9, -1.0), p(-2.1, -1.0)], IVOIRE, 2.5, 0.5))
            for i in range(3):
                h = a[i].get_value()
                if abs(h) > 0.01:
                    x = -4.45 + 0.95 * i
                    G.add(plein([p(x - 0.3, -1), p(x + 0.3, -1), p(x + 0.3, -1 + h), p(x - 0.3, -1 + h)], T[i], 0.95))
            return G.scale(z, about_point=ORIGIN)
        L = always_redraw(liste)
        self.add_fixed_in_frame_mobjects(L)

        def pt():
            return C + p(a[0].get_value(), a[1].get_value(), a[2].get_value())
        axes = VGroup(Line(C, C + 2.9 * RIGHT, color=CIEL, stroke_width=3, stroke_opacity=0.7), Line(C, C + 2.7 * UP, color=CORAIL, stroke_width=3, stroke_opacity=0.7))
        haut = Line(C, C + 2.6 * OUT, color=VIOLET, stroke_width=3, stroke_opacity=0.7)

        def chemin():
            x, y, w = (v.get_value() for v in a)
            P = [C, C + p(x, 0, 0), C + p(x, y, 0), C + p(x, y, w)]
            G = VGroup(Line(P[0], P[1], color=CIEL, stroke_width=8), Line(P[1], P[2], color=CORAIL, stroke_width=8))
            if abs(w) > 0.01:
                G.add(Line(P[2], P[3], color=VIOLET, stroke_width=8))
            return G
        K = always_redraw(chemin)
        M = always_redraw(lambda: VGroup(Line(C, pt(), color=OR, stroke_width=5), Sphere(radius=0.13, resolution=(16, 10), lisse=True, fill_color=OR, stroke_opacity=0).move_to(pt())))

        self.next_section("Un point du plan, c’est une liste de deux nombres.")
        self.add_sound("cloche 2")
        self.play(FadeIn(L), FadeIn(axes), FadeIn(K), FadeIn(M), run_time=0.9)
        self.add_sound("glisse 2 5 2.6")
        self.play(a[0].animate.set_value(2.1), a[1].animate.set_value(1.9), run_time=1.5, rate_func=DOUX)
        self.play(a[0].animate.set_value(1.5), a[1].animate.set_value(1.2), run_time=1.3, rate_func=DOUX)

        self.next_section("Dans l’espace, il faut un nombre de plus.")
        self.add_sound("cloche 4")
        self.move_camera(phi=66 * D, theta=-62 * D, added_anims=[FadeIn(haut), a[2].animate.set_value(1.8)], run_time=2.4, rate_func=DOUX)
        self.wait(1.0)

        self.next_section("Avec dix nombres, le point ne se dessine plus. La liste, si.")
        self.play(FadeOut(VGroup(axes, haut)), FadeOut(K), FadeOut(M), FadeOut(L), run_time=0.6)
        self.move_camera(phi=0, theta=-90 * D, run_time=0.05)

        def f(x):
            return 1.05 + 0.75 * np.sin(5.2 * x + 0.3) + 0.35 * np.sin(11 * x)
        X0, W, Y0, H = -4.4, 8.8, -1.2, 1.35

        def barres(n, e=0.16):
            u = W / n
            return VGroup(*[plein([p(X0 + u * (i + e), Y0), p(X0 + u * (i + 1 - e), Y0), p(X0 + u * (i + 1 - e), Y0 + H * f((i + 0.5) / n)), p(X0 + u * (i + e), Y0 + H * f((i + 0.5) / n))],
                                  interpolate_color(ManimColor(CIEL), ManimColor(CORAIL), i / max(1, n - 1)), 0.95) for i in range(n)])
        sol = fil([p(X0, Y0), p(X0 + W, Y0)], IVOIRE, 2.5, 0.5)
        B = barres(10)
        self.add_sound("goutte 3")
        self.play(FadeIn(sol), FadeIn(B, lag_ratio=0.08), run_time=1.4)
        self.wait(1.6)

        self.next_section(r"\definition{La \textbf{longueur} d’une liste suit Pythagore : $\sqrt{a_1^2+a_2^2+\cdots+a_n^2}$.}")
        self.add_sound("corde 3")
        self.wait(3.4)

        self.next_section(r"\application{Quelle est la longueur de la liste $(3\,;4\,;12)$ ?}")
        self.wait(2.0)
        self.next_section(r"\ligne[On a]{3^2+4^2+12^2=169}{On ajoute les carrés, comme dans l’espace.}")
        self.add_sound("goutte 3")
        self.wait(2.0)
        self.next_section(r"\resultat[Donc]{la longueur est $\sqrt{169}=13$}{}")
        self.add_sound("accord 2")
        self.wait(1.8)

        self.next_section("Serrons les barres, sans fin. La liste devient une courbe.")
        for n, e in ((22, 0.12), (50, 0.06), (120, 0.0)):
            N = barres(n, e)
            self.add_sound("goutte 5")
            self.play(FadeOut(B), FadeIn(N), run_time=0.45)
            B = N
        C2 = fil([p(X0 + W * x, Y0 + H * f(x)) for x in np.linspace(0, 1, 200)], OR, 7)
        self.add_sound("glisse 3 7 2")
        self.play(Create(C2), B.animate.set_opacity(0.3), run_time=1.5)

        self.next_section("Une \\textbf{fonction} entière est alors un seul point, dans un espace immense.")
        boule = Dot(p(0, 0.2), radius=0.14, color=OR)
        self.add_sound("accord 3")
        self.play(FadeOut(B), FadeOut(sol), Transform(C2, fil([p(0, 0.2) + 0.1 * p(np.cos(s), np.sin(s)) for s in np.linspace(0, TAU, 200)], OR, 7)), run_time=1.8, rate_func=DOUX)
        # D'autres fonctions, d'autres points : un nuage fixe, tiré une fois pour toutes.
        ciel = VGroup(*[Dot(p(6.1 * np.cos(2.4 * i) * np.sqrt(i / 60), 0.2 + 3.1 * np.sin(2.4 * i) * np.sqrt(i / 60)), radius=0.035 + 0.02 * (i % 3), color=CIEL).set_opacity(0.35 + 0.15 * (i % 4)) for i in range(4, 60)])
        self.play(FadeIn(boule), FadeIn(ciel), run_time=1.0)
        self.next_section("Entre deux fonctions, il y a donc une \\textbf{distance}.")
        autre = p(2.9, 1.35)
        self.add_sound("cloche 5")
        self.play(FadeIn(Dot(autre, radius=0.14, color=CORAIL)), Create(Line(p(0, 0.2), autre, color=IVOIRE, stroke_width=5)), run_time=1.0)
        self.wait(2.4)
