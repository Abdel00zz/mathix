from manim import *


# Finition des traits : angles, bouts, tirets, virages serrés, dégradés à plusieurs teintes, chemins sans longueur.
class Traits(Scene):
    def construct(self):
        angles = VGroup()
        for joint in ("AUTO", "ROUND", "BEVEL"):
            for bout in ("BUTT", "ROUND", "SQUARE"):
                angles.add(VMobject(stroke_width=22, joint_type=LineJointType[joint], cap_style=CapStyleType[bout]).set_points_as_corners([LEFT * 0.5 + DOWN * 0.4, UP * 0.5, RIGHT * 0.5 + DOWN * 0.4]))
        angles.arrange_in_grid(3, 3, buff=0.45).to_corner(UL, buff=0.4)
        fermes = VGroup(*[VMobject(stroke_width=14).set_points_as_corners([ORIGIN, RIGHT * 1.3, RIGHT * 1.3 + 1.2 * np.array([-np.cos(a), np.sin(a), 0])]) for a in (0.2, 0.35, 0.5, 0.8)]).arrange(DOWN, buff=0.3).next_to(angles, RIGHT, buff=0.5)
        fins = VGroup(*[Line(ORIGIN, 1.6 * RIGHT + 0.3 * UP, stroke_width=w) for w in (0.3, 0.6, 1, 1.5, 2, 4)], *[Circle(0.08 * k, stroke_width=k / 2) for k in (1, 2, 4)]).arrange(DOWN, buff=0.1).next_to(fermes, RIGHT, buff=0.4)
        tirets = VGroup(DashedLine(ORIGIN, 3 * RIGHT, stroke_width=8), DashedVMobject(Circle(0.5, color=WHITE, stroke_width=8), num_dashes=12), DashedVMobject(Square(0.9, color=WHITE, stroke_width=8), num_dashes=13), DashedLine(ORIGIN, 3 * RIGHT, stroke_width=2, dash_length=0.05)).arrange(DOWN, buff=0.2).to_corner(UR, buff=0.4)
        pointes = VGroup(*[Arrow(ORIGIN, 1.4 * RIGHT + 0.3 * k * UP, buff=0, stroke_width=3 + 2 * k, tip_shape=s) for k, s in enumerate((ArrowTriangleFilledTip, StealthTip, ArrowCircleFilledTip, ArrowTriangleTip, ArrowSquareTip))]).arrange(RIGHT, buff=0.2).to_corner(DL, buff=0.4)
        boucle = VMobject(stroke_width=18, color=TEAL).start_new_path(ORIGIN).add_cubic_bezier_curve_to(3 * RIGHT + UP, 1.5 * LEFT + UP, 1.5 * RIGHT)
        arc = Line(ORIGIN, 2.5 * RIGHT, stroke_width=20).set_color([RED, YELLOW, GREEN, BLUE])
        secteur = AnnularSector(0.5, 1, angle=PI / 2, fill_opacity=1).set_color([RED, YELLOW, GREEN])
        bas = VGroup(boucle, arc, secteur).arrange(RIGHT, buff=0.4).to_corner(DR, buff=0.4)
        rien = VMobject(stroke_width=30, color=RED).set_points_as_corners([ORIGIN, ORIGIN])
        self.add(angles, fermes, fins, tirets, pointes, bas, rien)
        self.play(Rotate(secteur, PI / 2), arc.animate.set_color([BLUE, WHITE]), run_time=1)
        point = Dot(RIGHT, radius=0.05)
        trace = TracedPath(point.get_center, stroke_width=10, stroke_color=[BLUE, YELLOW, RED], stroke_opacity=[0, 1], dissipating_time=0.6)
        self.add(point, trace)
        self.play(Rotating(point, about_point=ORIGIN, radians=2 * TAU, run_time=2))
        self.wait(0.2)
