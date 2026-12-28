#! type figure
#! description {La courbe de f passe sous l’axe entre 0 et 2. La surface comprise entre la courbe et l’axe, de 0 à 1, est coloriée.}
from manim import *

config.frame_width = 8
config.frame_height = 4.6


class AireDeux(Scene):
    def construct(self):
        f = lambda x: (2 * x**3 - 4 * x**2) * np.exp(-x)
        ax = Axes(x_range=[-0.7, 6.8], y_range=[-1.1, 1.7], x_length=7.4, y_length=4.1, tips=True, axis_config={"include_ticks": False, "color": GRAY_B, "stroke_width": 2.5})
        courbe = ax.plot(f, x_range=[-0.44, 6.4], color=BLUE, stroke_width=5)
        aire = ax.get_area(courbe, x_range=[0, 1], color=[MAROON_E, ORANGE], opacity=[0.4, 0.9], sheen_direction=DOWN)
        noms = VGroup(MathTex("O", font_size=42).move_to(ax.c2p(-0.2, 0.19)), MathTex("1", font_size=42).move_to(ax.c2p(1.05, 0.2)), MathTex("2", font_size=42).move_to(ax.c2p(2.08, -0.2)),
                      MathTex(r"(\mathscr C)", font_size=44, color=BLUE).move_to(ax.c2p(4.4, 1.32)))
        trait = DashedLine(ax.c2p(1, 0), ax.c2p(1, f(1)), color=GRAY_B, stroke_width=3)
        grille = VGroup(*[Line(ax.c2p(i, -1), ax.c2p(i, 1.5)) for i in range(1, 7)], *[Line(ax.c2p(-0.6, j), ax.c2p(6.5, j)) for j in (-1, 1)]).set_stroke(BLUE_E, 1.5, 0.55)
        self.add(grille, aire, ax, trait, courbe, noms)
