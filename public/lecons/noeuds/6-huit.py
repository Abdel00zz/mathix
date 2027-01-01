#! description {Le nœud de huit a quatre brins. Trois couleurs au premier croisement, le dernier brin est forcé, puis un croisement ne montre que deux couleurs. Pour finir, un brin d'ADN noué en trèfle.}
class Huit(ThreeDScene):
    def construct(self):
        self.set_camera_orientation(phi=0, theta=-90 * DEGREES, zoom=1.0)
        K = ou(2.75, 2.5)
        P = points(huit, k=K)
        PALE = "#7F97C4"
        b = brins(P, couleur=PALE)
        o = [(0.64, 0.33), (-0.01, 0.31), (-0.01, -0.45), (-0.63, 0.33)]
        r = [anneau_autour(p(x * K, y * K), 0.46, IVOIRE) for x, y in o]

        self.next_section(r"\application{Le nœud de huit est-il tricolorable ? Il a quatre brins.}")
        self.play(*[Create(q) for q in b], run_time=1.6, rate_func=DOUX)
        self.wait(2.0)

        self.next_section("Avec une seule couleur ici, tout le nœud la prendrait. Il en faut donc trois.")
        self.add_sound("cloche 2")
        self.play(Create(r[0]), run_time=0.6)
        self.wait(1.4)
        self.add_sound("goutte 3")
        self.play(b[3].animate.set_stroke(OR, TRAIT), b[0].animate.set_stroke(CIEL, TRAIT), b[1].animate.set_stroke(CORAIL, TRAIT), run_time=0.9)
        self.wait(1.6)

        self.next_section("Au croisement suivant, on voit déjà or et bleu. Le dernier brin est forcé : corail.")
        self.add_sound("cloche 3")
        self.play(ReplacementTransform(r[0], r[1]), run_time=0.8, rate_func=DOUX)
        self.wait(1.4)
        self.add_sound("goutte 4")
        self.play(b[2].animate.set_stroke(CORAIL, TRAIT), run_time=0.8)
        self.wait(1.4)

        self.next_section("En dessous : bleu, corail, corail. Deux couleurs, c’est interdit.")
        self.add_sound("cloche 4")
        self.play(ReplacementTransform(r[1], r[2]), run_time=0.8, rate_func=DOUX)
        self.add_sound("grave")
        self.play(Indicate(r[2], scale_factor=1.35, color=CORAIL), run_time=1.2)
        self.wait(1.4)

        self.next_section(r"\propriete{Le nœud de huit n’est \textbf{pas} tricolorable.}")
        self.wait(2.8)

        self.next_section(r"\attention{Cela ne prouve pas qu’il se défait. Ici, notre test ne \textbf{conclut} pas.}")
        self.add_sound("grave")
        self.wait(4.2)

        self.next_section("Dans nos cellules, l’ADN se noue aussi. Des enzymes le coupent, puis le recollent.")
        q = ou(0.92, 0.76)

        def helice(a):
            def f(u):
                c = trefle(u)
                e = trefle(u + 1e-3)
                x, y, z = e[0] - c[0], e[1] - c[1], e[2] - c[2]
                l = np.sqrt(x * x + y * y)
                m = np.sqrt(x * x + y * y + z * z)
                i, j = 0.27 * np.cos(24 * u + a), 0.27 * np.sin(24 * u + a)
                return np.array([q * c[0] - i * y / l - j * z * x / (l * m), q * c[1] + i * x / l - j * z * y / (l * m), q * c[2] + j * l / m])
            return f
        h = [helice(0), helice(PI)]
        adn = VGroup(*[tube(f, 0.075, c, n=190, m=10, debut=i * TAU / 4, fin=(i + 1) * TAU / 4, contour=0) for f, c in zip(h, (CORDE, CORAIL)) for i in range(4)])
        ponts = VGroup(*[Line3D(h[0](u), h[1](u), thickness=0.045, color=OR) for u in np.linspace(0, TAU, 97)[:-1]])
        self.play(FadeOut(*b, r[2]), run_time=0.6)
        self.set_camera_orientation(phi=14 * DEGREES, theta=-104 * DEGREES, zoom=1.02 * TOUT)
        self.add_sound("souffle 3")
        self.play(FadeIn(adn, ponts), run_time=1.0)
        self.move_camera(phi=30 * DEGREES, theta=-74 * DEGREES, run_time=4.0, rate_func=DOUX)
        self.wait(1.0)
