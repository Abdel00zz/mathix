#! type animation
#! description {Des bâtons verticaux remplissent la surface entre deux courbes, puis glissent jusqu’à l’axe : la forme change, pas la surface.}
from manim import *

config.frame_width = 8
config.frame_height = 5.8


class Entre(Scene):
    def construct(self):
        a, b, n = 0.7, 6.1, 36
        f = lambda x: 2.75 + 0.55 * np.sin(1.05 * x + 0.3)
        g = lambda x: 0.35 - 1.25 * np.sin(0.92 * x + 0.35)
        ax = Axes(x_range=[0, 6.9], y_range=[-1.4, 4.2], x_length=7.1, y_length=5.3, tips=True,
                  axis_config={"include_ticks": False, "color": GRAY_B, "stroke_width": 2.5}).shift(0.1 * RIGHT)
        grille = VGroup(*[Line(ax.c2p(i, -1.3), ax.c2p(i, 4)) for i in range(1, 7)],
                        *[Line(ax.c2p(0, j), ax.c2p(6.6, j)) for j in (-1, 1, 2, 3, 4)]).set_stroke(BLUE_E, 1.5, 0.55)
        haute = ax.plot(f, x_range=[0.2, 6.5], color=BLUE, stroke_width=6)
        basse = ax.plot(g, x_range=[0.2, 6.5], color=ORANGE, stroke_width=6)
        noms = VGroup(
            MathTex(r"\mathcal C_f", font_size=42, color=BLUE).next_to(ax.c2p(6.4, f(6.5)), UP, buff=0.16),
            MathTex(r"\mathcal C_g", font_size=42, color=ORANGE).move_to(ax.c2p(0.32, g(0.32) - 0.5)),
            MathTex("a", font_size=40).move_to(ax.c2p(a - 0.24, -0.27)),
            MathTex("b", font_size=40).move_to(ax.c2p(b + 0.24, -0.27)))
        bornes = VGroup(*[DashedLine(ax.c2p(x, min(0, g(x))), ax.c2p(x, f(x)), color=GRAY_B, stroke_width=3) for x in (a, b)])
        self.add(grille, ax, bornes, haute, basse, noms)

        pas = (b - a) / n
        milieux = [a + (i + 0.5) * pas for i in range(n)]
        large = (ax.c2p(pas, 0) - ax.c2p(0, 0))[0]
        unite = (ax.c2p(0, 1) - ax.c2p(0, 0))[1]
        teintes = color_gradient([BLUE_D, TEAL, GREEN], n)

        def baton(i, bas):
            x = milieux[i]
            r = Rectangle(width=large * 0.82, height=unite * (f(x) - g(x)), stroke_width=0, fill_color=teintes[i], fill_opacity=0.85)
            return r.move_to(ax.c2p(x, bas + (f(x) - g(x)) / 2))

        batons = VGroup(*[baton(i, g(milieux[i])) for i in range(n)])
        poses = VGroup(*[baton(i, 0) for i in range(n)])

        self.next_section("Entre les deux courbes, on dresse des \\textbf{bâtons}.")
        self.play(LaggedStart(*[GrowFromEdge(r, DOWN) for r in batons], lag_ratio=0.12), run_time=2.6)
        self.wait(0.4)

        self.next_section("Chaque bâton glisse jusqu’à l’axe. Il \\textbf{garde sa longueur}.")
        ombre = ax.get_area(haute, x_range=[a, b], bounded_graph=basse, color=GRAY_B, opacity=0.2)
        self.add(ombre)
        self.bring_to_back(ombre)
        un = batons[4]
        self.play(un.animate.set_color(YELLOW).set_glow(0.2, 0.7), run_time=0.5)
        self.play(un.animate.move_to(poses[4]), run_time=1.1)
        self.play(LaggedStart(*[Transform(r, p) for r, p in zip(batons, poses)], lag_ratio=0.08), run_time=3.2)
        self.wait(0.7)

        self.next_section("On les remet en place : la surface est la même. \\bleu{Seul \\textbf{l’écart} compte.}")
        for r, x in zip(batons, milieux):
            r.generate_target()
            r.target.move_to(ax.c2p(x, (f(x) + g(x)) / 2))
        self.play(LaggedStart(*[MoveToTarget(r) for r in batons], lag_ratio=0.05), run_time=2.6)
        contour = ax.get_area(haute, x_range=[a, b], bounded_graph=basse).set_fill(opacity=0).set_stroke(YELLOW, 9, 1)
        self.play(VShowPassingFlash(contour, time_width=0.6), run_time=2)
        self.wait(0.3)
