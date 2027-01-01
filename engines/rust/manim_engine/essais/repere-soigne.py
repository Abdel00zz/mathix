from manim import *


class RepereSoigne(Scene):
    """Un quadrillage net, des nombres lisibles, des axes nommés, et des couches qui ne dépendent pas de l'ordre d'écriture."""

    def construct(self):
        r = NumberPlane(x_range=[-5, 5, 1], y_range=[-3, 3, 1], soigne=True, noms=["x", "y"])
        c = r.plot(lambda x: x**3 / 6 - x, color=BLUE, stroke_width=6)
        a = r.get_area(c, x_range=[0, 2.4], color=ORANGE, opacity=0.35)
        m = Dot(r.c2p(2.4, 2.4**3 / 6 - 2.4), color=RED).couche("point")
        n = MathTex("M", font_size=36, color=RED).next_to(m, DOWN).couche("texte")
        self.add(m, n)
        self.play(Create(r), run_time=1.5)
        self.play(Create(c), run_time=1)
        self.play(FadeIn(a), run_time=0.5)
        self.wait(0.5)
        self.play(r.animate.shift(0.5 * LEFT), run_time=0.8)
        self.wait(0.2)
