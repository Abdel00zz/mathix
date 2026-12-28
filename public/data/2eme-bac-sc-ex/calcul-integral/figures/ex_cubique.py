#! type figure
#! description {Courbe impaire formant une bosse au-dessus de l’axe entre -2 et 0, et un creux au-dessous entre 0 et 2. Les deux régions sont coloriées.}
from manim import *

config.frame_width = 7
config.frame_height = 5.6


class Cubique(Scene):
    def construct(self):
        f = lambda x: x**3 - 4 * x
        ax = Axes(x_range=[-2.75, 2.9], y_range=[-3.9, 4.3], x_length=6.3, y_length=5.1, tips=True, axis_config={"include_ticks": False, "color": GRAY_B, "stroke_width": 2.5})
        courbe = ax.plot(f, x_range=[-2.36, 2.36], color=WHITE, stroke_width=5)
        bosse = ax.get_area(courbe, x_range=[-2, 0], color=[BLUE_E, BLUE], opacity=[0.3, 0.85], sheen_direction=UP)
        creux = ax.get_area(courbe, x_range=[0, 2], color=[MAROON_E, ORANGE], opacity=[0.3, 0.85], sheen_direction=DOWN)
        noms = VGroup(
            MathTex("-2", font_size=42).move_to(ax.c2p(-2.42, -0.45)), MathTex("2", font_size=42).move_to(ax.c2p(2.2, -0.45)),
            MathTex("O", font_size=42).move_to(ax.c2p(-0.24, -0.45)), MathTex("x", font_size=42).move_to(ax.c2p(2.8, 0.42)), MathTex("y", font_size=42).move_to(ax.c2p(0.26, 4.05)),
            MathTex(r"\mathcal C", font_size=46).move_to(ax.c2p(-0.55, 3.4)))
        grille = VGroup(*[Line(ax.c2p(i, -3.6), ax.c2p(i, 3.8)) for i in (-2, -1, 1, 2)], *[Line(ax.c2p(-2.6, j), ax.c2p(2.6, j)) for j in (-3, -2, -1, 1, 2, 3)]).set_stroke(BLUE_E, 1.5, 0.55)
        self.add(grille, bosse, creux, ax, courbe, noms)
