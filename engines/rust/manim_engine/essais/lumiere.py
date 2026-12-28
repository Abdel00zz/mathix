from manim import *


class Lumiere(Scene):
    """Dégradés, halos, lisérés et éclairs effilés."""

    def construct(self):
        plan = NumberPlane(x_range=[-7, 7], y_range=[-4, 4], background_line_style={"stroke_color": BLUE_E, "stroke_opacity": 0.35}, faded_line_ratio=2)
        ax = Axes(x_range=[-6, 6], y_range=[-2, 3], x_length=12, y_length=5, tips=False)
        courbe = ax.plot(lambda x: 1.2 * np.sin(x) + 0.6, x_range=[-6, 6], stroke_width=6)
        courbe.set_color_by_gradient(BLUE, TEAL)
        aire = ax.get_area(courbe, x_range=[-4, 4], color=[BLUE_E, BLUE], opacity=[0.1, 0.8], sheen_direction=UP)
        point = GlowDot(ax.c2p(PI / 2, 1.8), radius=0.4)
        nom = MathTex(r"\mathcal C", font_size=60).move_to(ax.c2p(1.2, 1.5)).set_background_stroke(width=8)
        self.add(plan, aire, courbe)
        self.play(FadeIn(point), Write(nom))
        self.play(ShowPassingFlashWithThinningStrokeWidth(courbe.copy().set_color(YELLOW).set_stroke(width=10), time_width=0.4), run_time=2)
        self.play(FlashAround(nom), run_time=1.5)
        carre = Square(1.6, color=[RED, PURPLE], fill_opacity=0.7).shift(3 * RIGHT + 2 * DOWN).set_glow(0.5, 0.7)
        self.play(Create(carre))
        self.play(carre.animate.set_color(GREEN).set_glow(0, 0).rotate(PI / 4))
        self.wait(0.5)
