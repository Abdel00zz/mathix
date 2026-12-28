from manim import *


class Annotations(Scene):
    def construct(self):
        a, b = Dot([-3, -1, 0], color=RED), Dot([2, 1.5, 0], color=RED)
        ligne = Line(a.get_center(), b.get_center()).set_color(ORANGE)
        b1 = Brace(ligne)
        t1 = b1.get_text("Distance horizontale")
        b2 = Brace(ligne, direction=ligne.copy().rotate(PI / 2).get_unit_vector())
        t2 = b2.get_tex("x-x_1")
        plan = NumberPlane(background_line_style={"stroke_opacity": 0.4})
        fleche = Arrow(ORIGIN, [2, -2, 0], buff=0, color=GREEN)
        bout = Text("(2, -2)", font_size=30).next_to(fleche.get_end(), RIGHT)
        self.play(Create(plan, run_time=1.5))
        self.add(ligne, a, b)
        self.play(GrowFromCenter(b1), FadeIn(t1), GrowFromCenter(b2), FadeIn(t2))
        self.play(GrowArrow(fleche), Write(bout))
        self.play(Wiggle(t2), ApplyWave(t1), Flash(b, color=YELLOW))
        self.play(FocusOn(a), ShowPassingFlash(ligne.copy().set_color(YELLOW), time_width=0.5))
        self.play(Uncreate(plan), Unwrite(bout))
