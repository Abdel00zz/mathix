#! type figure
#! description {Trois courbes passant par le point de coordonnées 1 et 1. La région bleue est entre les deux premières, de 0 à 1 ; la région orange entre les deux dernières, de 1 à 2.}
from manim import *

config.frame_width = 7
config.frame_height = 5.8


class Trois(Scene):
    def construct(self):
        ax = Axes(x_range=[0, 2.85], y_range=[0, 2.35], x_length=6, y_length=4.75, tips=True, axis_config={"include_ticks": False, "color": GRAY_B, "stroke_width": 2.5}).shift(0.2 * RIGHT + 0.28 * UP)
        c1 = ax.plot(lambda x: x * x, x_range=[0, 1.46], color=WHITE, stroke_width=5)
        c2 = ParametricFunction(lambda t: ax.c2p(t * t, t), t_range=[0, 1.6], color=BLUE, stroke_width=5)
        c3 = ax.plot(lambda x: 1 / x, x_range=[0.46, 2.6], color=ORANGE, stroke_width=5)
        bleue = Polygon(*[ax.c2p(t * t, t) for t in np.linspace(0, 1, 50)], *[ax.c2p(x, x * x) for x in np.linspace(1, 0, 50)], stroke_width=0, fill_color=BLUE, fill_opacity=0.6)
        orange = Polygon(*[ax.c2p(x, np.sqrt(x)) for x in np.linspace(1, 2, 40)], *[ax.c2p(x, 1 / x) for x in np.linspace(2, 1, 40)], stroke_width=0, fill_color=ORANGE, fill_opacity=0.6)
        traits = VGroup(DashedLine(ax.c2p(1, 0), ax.c2p(1, 1), color=GRAY_B, stroke_width=3), DashedLine(ax.c2p(2, 0), ax.c2p(2, 1.414), color=GRAY_B, stroke_width=3))
        noms = VGroup(
            MathTex("1", font_size=42).next_to(ax.c2p(1, 0), DOWN, buff=0.14), MathTex("2", font_size=42).next_to(ax.c2p(2, 0), DOWN, buff=0.14), MathTex("O", font_size=42).move_to(ax.c2p(-0.1, -0.11)),
            MathTex(r"\mathcal C_1", font_size=46).move_to(ax.c2p(1.24, 2.05)), MathTex(r"\mathcal C_2", font_size=46, color=BLUE).move_to(ax.c2p(2.45, 1.78)), MathTex(r"\mathcal C_3", font_size=46, color=ORANGE).move_to(ax.c2p(2.5, 0.6)))
        grille = VGroup(*[Line(ax.c2p(i, 0), ax.c2p(i, 2.15)) for i in (1, 2)], *[Line(ax.c2p(0, j), ax.c2p(2.6, j)) for j in (1, 2)]).set_stroke(BLUE_E, 1.5, 0.55)
        self.add(grille, bleue, orange, ax, traits, c1, c2, c3, GlowDot(ax.c2p(1, 1), radius=0.3), noms)
