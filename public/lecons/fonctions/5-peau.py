#! description {Une orange coupée montre sa peau : un dixième du rayon, mais plus d'un quart du volume. En grande dimension, la peau prend presque tout.}
class Peau(ThreeDScene):
    def construct(self):
        z = 0.62 if HAUT else 1.0
        R, c = 2.05, 0.9
        self.set_camera_orientation(phi=68 * D, theta=-62 * D, zoom=z, focal_distance=24)

        def boule(r):
            return lambda u, v: r * np.array([np.sin(u) * np.cos(v), np.sin(u) * np.sin(v), np.cos(u)])

        def coupe(v):
            # La tranche de peau, sur un des deux plans de coupe.
            return lambda s, u: s * R * np.array([np.sin(u) * np.cos(v), np.sin(u) * np.sin(v), np.cos(u)])
        A, B = 15 * D, 290 * D
        dehors = nappe(boule(R), [0, PI], [A, B], OR, 1.0, (48, 96))
        peau = VGroup(*[nappe(coupe(v), [c, 1], [0, PI], IVOIRE, 1.0, (2, 72)) for v in (A, B)])
        dedans = nappe(boule(R * c), [0, PI], [0, TAU], CORAIL, 1.0, (48, 96))

        self.next_section("La peau de cette orange prend un dixième du rayon. Quelle part du volume ?")
        self.add_sound("cloche 2")
        self.play(FadeIn(VGroup(dedans, peau, dehors)), run_time=1.0)
        self.add_sound("souffle 3")
        self.move_camera(theta=-14 * D, run_time=3.6, rate_func=DOUX)
        self.wait(0.4)

        self.next_section("On croit souvent : un dixième. C’est bien plus. Calculons l’intérieur.")
        self.add_sound("goutte 5")
        self.play(FadeOut(dehors), FadeOut(peau), run_time=0.9)
        self.move_camera(theta=-28 * D, run_time=2.6, rate_func=DOUX)

        self.next_section(r"\application{Le rayon intérieur vaut $0{,}9$ fois le rayon total. Quelle part du volume est dans la peau ?}")
        self.play(FadeIn(peau), FadeIn(dehors), run_time=0.8)
        self.wait(3.0)
        self.next_section(r"\ligne[On a]{0{,}9^3=0{,}729}{Le volume intérieur suit le cube du rayon.}")
        self.add_sound("goutte 3")
        self.wait(2.2)
        self.next_section(r"\resultat[Donc]{la peau contient $1-0{,}729\approx 27\,\%$ du volume}{}")
        self.add_sound("accord 3")
        self.wait(2.2)

        self.next_section("Ajoutons des dimensions. L’intérieur, en rouge, vaut $0{,}9^n$.")
        self.play(FadeOut(VGroup(dedans, peau, dehors)), run_time=0.4)
        self.move_camera(phi=0, theta=-90 * D, frame_center=ORIGIN, run_time=0.05)
        N, X0, W, Y0, H = 60, -4.9, 9.8, -1.45, 3.5
        u = W / N

        def colonne(n):
            x, h = X0 + u * (n - 1), H * c ** n
            return VGroup(plein([p(x, Y0), p(x + 0.8 * u, Y0), p(x + 0.8 * u, Y0 + h), p(x, Y0 + h)], CORAIL, 1.0),
                          plein([p(x, Y0 + h), p(x + 0.8 * u, Y0 + h), p(x + 0.8 * u, Y0 + H), p(x, Y0 + H)], OR, 0.9))
        G = VGroup(*[colonne(n) for n in range(1, N + 1)])
        rang = VGroup(*[MathTex(str(n), font_size=32, color=IVOIRE).move_to(p(X0 + u * (n - 0.6), Y0 - 0.3)) for n in (1, 10, 20, 30, 40, 50, 60)])
        self.add_sound("glisse 7 2 3")
        self.play(FadeIn(rang), FadeIn(G, lag_ratio=0.05), run_time=3.2)
        self.wait(1.6)

        self.next_section(r"\propriete{En grande dimension, presque tout le volume est dans la \textbf{peau}.}")
        self.add_sound("accord 2")
        self.wait(3.2)
