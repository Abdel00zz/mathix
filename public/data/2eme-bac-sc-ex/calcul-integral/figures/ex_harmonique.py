#! type animation
#! description {Des rectangles dépassent la courbe de la fonction inverse ; décalés d’un cran vers la gauche, les mêmes rectangles passent sous la courbe.}
from manim import *

config.frame_width = 8
config.frame_height = 5.6


class Harmonique(Scene):
    def construct(self):
        ax = Axes(x_range=[0, 5.7, 1], y_range=[0, 1.32, 1], x_length=7, y_length=4.6, tips=True,
                  axis_config={"color": GRAY_B, "stroke_width": 2.5, "include_numbers": True, "font_size": 38}).shift(0.14 * UP + 0.12 * RIGHT)
        courbe = ax.plot(lambda x: 1 / x, x_range=[0.78, 5.4], color=WHITE, stroke_width=6).set_glow(0.14, 0.4)
        cran = (ax.c2p(1, 0) - ax.c2p(0, 0))[0]

        def rectangle(k, teinte):
            bas, haut = ax.c2p(k, 0), ax.c2p(k + 1, 1 / k)
            return Rectangle(width=cran, height=haut[1] - bas[1], color=teinte, stroke_width=4, fill_opacity=0.55).move_to([(bas[0] + haut[0]) / 2, (bas[1] + haut[1]) / 2, 0])

        rects = VGroup(*[rectangle(k, ORANGE) for k in range(1, 5)])
        self.add(ax, courbe)
        self.next_section("Ces rectangles dépassent la courbe : ils \\textbf{couvrent trop}.")
        self.play(LaggedStart(*[GrowFromEdge(r, DOWN) for r in rects], lag_ratio=0.3), run_time=2.2)
        trop = VGroup(*[ax.get_area(ax.plot(lambda x, k=k: 1 / k, x_range=[k, k + 1]), x_range=[k, k + 1], bounded_graph=courbe, color=YELLOW, opacity=0.8) for k in range(1, 5)])
        self.play(FadeIn(trop), rate_func=there_and_back_with_pause, run_time=1.8)
        self.remove(trop)
        fantome = rects.copy().set_fill(opacity=0).set_stroke(opacity=0.4, width=3)
        self.add(fantome)
        self.bring_to_front(courbe)
        self.next_section("On les décale d’un cran vers la gauche : les mêmes \\textbf{passent dessous}.")
        self.play(LaggedStart(*[r.animate.shift(cran * LEFT).set_color(BLUE) for r in rects], lag_ratio=0.15), run_time=2.6)
        self.wait(0.5)
        aire = ax.get_area(courbe, x_range=[1, 4], color=WHITE, opacity=0.3)
        self.next_section("\\bleu{L’aire sous la courbe est \\textbf{coincée} entre les deux.}")
        self.play(FadeIn(aire), run_time=1)
        self.play(VShowPassingFlash(ax.plot(lambda x: 1 / x, x_range=[1, 4], color=YELLOW, stroke_width=12), time_width=0.6), run_time=1.6)
        self.wait(0.5)
