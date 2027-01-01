#! description {Une barre de métal chaude a les bouts froids. Sa température est une somme d'ondes. Les ondes serrées s'éteignent d'abord, la grande onde reste seule.}
class Chaleur(ThreeDScene):
    def construct(self):
        z = 0.62 if HAUT else 1.0
        L, H = 7.6, 2.1
        N = (1, 3, 5)
        C = (1.0, 0.45, 0.35)
        TEINTES = (CIEL, CORAIL, VIOLET)
        t = ValueTracker(0.0)

        def X(x):
            return L * (x / PI - 0.5)

        def temp(x, s):
            return sum(c * np.exp(-n * n * s) * np.sin(n * x) for n, c in zip(N, C))

        self.set_camera_orientation(phi=90 * D, theta=-90 * D, zoom=z, focal_distance=200, frame_center=p(0, 0, 0.75))
        # La barre : des tranches dont la couleur suit la température.
        K = 96

        def barre():
            G = VGroup()
            for i in range(K):
                a, b = PI * i / K, PI * (i + 1) / K
                q = min(1.0, max(0.0, temp((a + b) / 2, t.get_value()) / 1.3))
                G.add(plein([p(X(a), 0, -0.95), p(X(b) + 0.02, 0, -0.95), p(X(b) + 0.02, 0, -0.5), p(X(a), 0, -0.5)], interpolate_color(ManimColor("#2B4C9B"), ManimColor(CORAIL), q)))
            return G
        B = always_redraw(barre)
        sol = Line(p(X(0), 0, 0), p(X(PI), 0, 0), color=IVOIRE, stroke_width=2, stroke_opacity=0.4)
        U = np.linspace(0, PI, 120)
        courbe = always_redraw(lambda: fil([p(X(x), 0, H * temp(x, t.get_value())) for x in U], OR, 6))

        self.next_section("En 1807, Joseph Fourier étudie la \\textbf{chaleur} dans une barre de métal.")
        self.add_sound("grave")
        self.play(FadeIn(B), run_time=1.0)
        self.wait(1.2)
        self.add_sound("corde 3")
        self.play(FadeIn(sol), Create(courbe), run_time=1.6)
        self.wait(0.8)

        self.next_section("La courbe donne la température. Les deux bouts restent froids.")
        bouts = VGroup(*[Dot3D(p(X(x), 0, 0), radius=0.11, color=CIEL) for x in (0, PI)])
        self.add_sound("goutte 2")
        self.play(FadeIn(bouts), run_time=0.6)
        self.wait(2.4)

        self.next_section("Son idée : découper cette courbe en \\textbf{ondes}.")
        fond = ValueTracker(0.0)

        def onde(i):
            return always_redraw(lambda: fil([p(X(x), 0, H * C[i] * np.exp(-N[i] ** 2 * t.get_value()) * np.sin(N[i] * x)) for x in U], TEINTES[i], 5, fond.get_value()))
        O = [onde(i) for i in range(3)]
        self.add(*O)
        self.add_sound("accord 2")
        self.play(fond.animate.set_value(1.0), run_time=1.4)
        self.wait(1.8)

        self.next_section(r"\propriete{Chaque onde garde sa forme et \textbf{s’éteint}. Les plus serrées s’éteignent d’abord.}")
        self.add_sound("glisse 6 2 5")
        self.play(t.animate.set_value(0.32), run_time=5.2, rate_func=linear)
        self.wait(1.2)

        self.next_section("Posons tous les instants côte à côte. Les petites bosses disparaissent les premières.")
        P = 3.4

        def relief(x, s):
            return p(X(x), P * s / 0.4, H * temp(x, s))
        R = Surface(relief, u_range=[0, PI], v_range=[0, 0.4], lisse=True, resolution=(96, 48), fill_opacity=1, stroke_opacity=0, contour=0)
        R.set_fill_by_value(axes=ThreeDAxes(x_range=[-5, 5], y_range=[-5, 5], z_range=[-4, 4], x_length=10, y_length=10, z_length=8), colorscale=[("#2B4C9B", 0.0), (CIEL, 0.6), (OR, 1.3), (CORAIL, 2.4)], axis=2)
        tranches = VGroup(*[fil([relief(x, s) + p(0, 0, 0.03) for x in U], IVOIRE, 3.5, 0.75) for s in (0, 0.02, 0.05, 0.1, 0.17, 0.26, 0.4)])
        self.play(FadeOut(VGroup(B, bouts)), FadeOut(courbe), *[FadeOut(o) for o in O], run_time=0.5)
        t.set_value(0.0)
        self.add_sound("souffle 3")
        self.move_camera(phi=58 * D, theta=-58 * D, zoom=0.95 * z, focal_distance=20, frame_center=p(0.1, P / 2, 0.25), added_anims=[FadeIn(R), FadeIn(tranches)], run_time=2.6, rate_func=DOUX)
        self.move_camera(theta=-36 * D, run_time=2.4, rate_func=DOUX)

        self.next_section(r"\application{L’onde $1$ perd la moitié de sa hauteur en $9$ minutes. En combien de temps pour l’onde $3$ ?}")
        self.wait(3.0)
        self.next_section(r"\ligne[Or]{l’onde $3$ s’éteint $3^2=9$ fois plus vite}{}")
        self.add_sound("goutte 3")
        self.wait(2.4)
        self.next_section(r"\resultat[Donc]{il lui faut $\dfrac99=1$ minute}{}")
        self.add_sound("accord 3")
        self.wait(2.2)
