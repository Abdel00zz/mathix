#! description {Quatre jetons bien écartés remplissent un disque, six remplissent une boule. Dans un espace de fonctions, les ondes donnent toujours une direction nouvelle : la boule ne se remplit jamais.}
class Place(ThreeDScene):
    def construct(self):
        z = 0.62 if HAUT else 1.0
        R = 1.85
        self.set_camera_orientation(phi=0, theta=-90 * D, zoom=z, focal_distance=24)

        def jeton(v, couleur=OR):
            return Sphere(radius=0.15, resolution=(20, 12), lisse=True, fill_color=couleur, stroke_opacity=0).move_to(R * v)
        disque = Circle(radius=R, color=CIEL, stroke_width=5, fill_color=CIEL, fill_opacity=0.1)
        J = [jeton(v) for v in (RIGHT, UP, LEFT, DOWN)]
        cotes = VGroup(*[Line(R * a, R * b, color=IVOIRE, stroke_width=4, stroke_opacity=0.7) for a, b in ((RIGHT, UP), (UP, LEFT), (LEFT, DOWN), (DOWN, RIGHT))])

        self.next_section("Plaçons des jetons dans un disque de rayon $1$, à distance $\\sqrt2$ au moins.")
        self.add_sound("cloche 2")
        self.play(FadeIn(disque), run_time=0.7)
        for j in J:
            self.add_sound("goutte 4")
            self.play(FadeIn(j, scale=0.4), run_time=0.45)
        self.play(Create(cotes), run_time=1.0)
        self.wait(0.4)

        self.next_section("Quatre, et le disque est plein. Dans une boule, on en place six.")
        self.wait(1.0)
        globe = nappe(lambda u, v: 0.985 * R * np.array([np.sin(u) * np.cos(v), np.sin(u) * np.sin(v), np.cos(u)]), [0, PI], [0, TAU], CIEL, 0.22, (40, 80))
        haut = [jeton(OUT, CORAIL), jeton(IN, CORAIL)]
        aretes = VGroup(*[Line(R * a, R * b, color=IVOIRE, stroke_width=4, stroke_opacity=0.7) for a in (OUT, IN) for b in (RIGHT, UP, LEFT, DOWN)])
        self.add_sound("glisse 2 5 2")
        self.move_camera(phi=68 * D, theta=-64 * D, added_anims=[FadeIn(globe)], run_time=1.9, rate_func=DOUX)
        self.add_sound("goutte 6")
        self.play(FadeIn(haut[0]), FadeIn(haut[1]), FadeIn(aretes), run_time=0.8)
        self.move_camera(theta=-36 * D, run_time=1.6, rate_func=DOUX)

        self.next_section("Chaque nouvelle direction offre deux places de plus.")
        self.add_sound("cloche 5")
        self.move_camera(theta=-10 * D, run_time=2.8, rate_func=DOUX)

        # Les ondes : une rangée par fréquence, à perte de vue.
        self.next_section("Une fonction a une infinité de directions. Chaque \\textbf{onde} en donne une.")
        self.play(*[FadeOut(m) for m in self.mobjects], run_time=0.5)
        self.move_camera(phi=72 * D, theta=-90 * D, frame_center=p(0, 5.2, 0.7), run_time=0.05)

        def rang(n):
            y, clair = 0.95 * (n - 1), max(0.12, 1 - 0.028 * n)
            X = np.linspace(0, 1, 60 + 14 * n)
            return fil([p(-3.4 + 6.8 * x, y, 0.42 * np.sin(n * PI * x)) for x in X], interpolate_color(ManimColor(OR), ManimColor(CIEL), min(1.0, n / 16)), 5, clair)
        O = VGroup(*[rang(n) for n in range(1, 31)])
        self.add_sound("glisse 1 9 4")
        self.play(FadeIn(O, lag_ratio=0.12), run_time=2.6)
        self.move_camera(frame_center=p(0, 7.8, 0.9), run_time=3.6, rate_func=DOUX)

        self.next_section(r"\propriete{Elles sont toutes à la \textbf{même distance} l’une de l’autre. La boule ne se remplit jamais.}")
        self.add_sound("accord 3")
        self.move_camera(frame_center=p(0, 10.5, 1.1), run_time=3.6, rate_func=linear)

        self.next_section(r"\application{Deux flèches de longueur $1$ font un angle droit. Quelle distance sépare leurs bouts ?}")
        self.play(FadeOut(O), run_time=0.4)
        self.move_camera(phi=0, theta=-90 * D, frame_center=ORIGIN, run_time=0.05)
        o, l = p(-1.4, -1.3), 2.8
        self.play(FadeIn(fleche(o, o + l * RIGHT, CIEL)), FadeIn(fleche(o, o + l * UP, CORAIL)), FadeIn(fil([o + p(0.3, 0), o + p(0.3, 0.3), o + p(0, 0.3)], IVOIRE, 4)), run_time=0.7)
        self.wait(1.6)
        self.next_section(r"\ligne[On a]{d^2=1^2+1^2=2}{C’est Pythagore, même pour des fonctions.}")
        self.add_sound("goutte 3")
        self.play(Create(Line(o + l * RIGHT, o + l * UP, color=OR, stroke_width=8)), run_time=0.9)
        self.wait(1.2)
        self.next_section(r"\resultat[Donc]{la distance est $\sqrt2$}{}")
        self.add_sound("accord 2")
        self.wait(2.0)
