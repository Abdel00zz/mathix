#! type animation
#! description {Un bol en demi-sphère de rayon R se remplit d’eau jusqu’à la hauteur h. La surface de l’eau est un disque.}
from manim import *

config.frame_width = 7
config.frame_height = 4.6


class Bol(Scene):
    def construct(self):
        R, y0 = 2.6, 1.35
        c = np.array([-0.45, y0, 0])
        bol = Arc(radius=R, start_angle=PI, angle=PI, arc_center=c, color=WHITE, stroke_width=6)
        bord = Ellipse(width=2 * R, height=0.8, color=WHITE, stroke_width=5).move_to(c)
        h = ValueTracker(0.05)
        demi = lambda: np.sqrt(max(1e-6, R**2 - (R - h.get_value()) ** 2))

        def eau():
            y = y0 - R + h.get_value()
            u = np.arccos((R - h.get_value()) / R)
            fond = Arc(radius=R, start_angle=-PI / 2 - u, angle=2 * u, arc_center=c, stroke_width=0)
            corps = VMobject(stroke_width=0).set_points(fond.points).add_line_to(fond.get_start())
            corps.set_fill([BLUE_E, BLUE], [0.6, 0.85]).set_sheen_direction(UP)
            dessus = Ellipse(width=2 * demi(), height=0.8 * demi() / R, stroke_width=4, color=[BLUE, BLUE_B], fill_opacity=0.95, sheen_direction=RIGHT).move_to([c[0], y, 0])
            return VGroup(corps, dessus)

        def filet():
            y = y0 - R + h.get_value()
            return Line([c[0] - 0.9, 2.3, 0], [c[0] - 0.9, y, 0], color=[BLUE_A, BLUE], stroke_width=9, sheen_direction=DOWN).set_glow(0.2, 0.5)

        jet = always_redraw(filet)
        rayon = VGroup(Line(c, c + R * RIGHT, color=GRAY_A, stroke_width=4), Dot(c, radius=0.07), MathTex("R", font_size=46).next_to(c + 1.5 * RIGHT, UP, buff=0.42))
        self.add(always_redraw(eau), bol, bord, rayon, jet)
        self.next_section("On verse l’eau dans le bol : le niveau monte.")
        self.play(h.animate.set_value(1.35), run_time=3.4, rate_func=linear)
        self.play(FadeOut(jet), run_time=0.4)
        x1 = c[0] + R + 0.4
        cote = DoubleArrow([x1, y0 - R, 0], [x1, y0 - R + 1.35, 0], buff=0, color=YELLOW, stroke_width=5, tip_length=0.2)
        reperes = VGroup(DashedLine([c[0], y0 - R, 0], [x1 + 0.1, y0 - R, 0], color=GRAY_B, stroke_width=3), DashedLine([c[0] + demi(), y0 - R + 1.35, 0], [x1 + 0.1, y0 - R + 1.35, 0], color=GRAY_B, stroke_width=3))
        self.next_section("On s’arrête à la \\textbf{hauteur $h$}, comptée depuis le fond.")
        self.play(Create(reperes), GrowFromCenter(cote), FadeIn(MathTex("h", font_size=48, color=YELLOW).next_to(cote, RIGHT, buff=0.12)), run_time=1)
        self.wait(0.8)
