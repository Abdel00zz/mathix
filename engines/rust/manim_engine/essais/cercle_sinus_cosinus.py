"""
Template: Unit Circle Sweep
Grade: Trigonometry / Precalculus
Subject: Math
Duration: 18s
Parameters: START_DEG, SECONDS
"""
from manim import *

START_DEG = 50.0
SECONDS = 10

RADIUS = 2.5
ARC_RADIUS = 0.62
CENTRE = np.array([-2.0, -0.3, 0.0])


class UnitCircleSweep(Scene):
    def construct(self):
        title = Text("On the unit circle, cosine is across and sine is up", font_size=32).to_edge(UP)
        self.play(Write(title))

        plane = NumberPlane(
            x_range=[-3, 3, 1],
            y_range=[-3, 3, 1],
            x_length=6.3,
            y_length=6.3,
            background_line_style={"stroke_color": GREY_D, "stroke_width": 1.0},
        ).move_to(CENTRE)
        circle = Circle(radius=RADIUS, color=GREY_B, stroke_width=3).move_to(CENTRE)
        self.play(Create(plane), Create(circle), run_time=1.5)

        theta = ValueTracker(START_DEG)

        def ratios():
            a = theta.get_value() * DEGREES
            return np.cos(a), np.sin(a)

        def tip():
            c, s = ratios()
            return CENTRE + np.array([c * RADIUS, s * RADIUS, 0.0])

        def foot():
            c, _ = ratios()
            return CENTRE + np.array([c * RADIUS, 0.0, 0.0])

        def arc():
            return Arc(radius=ARC_RADIUS, start_angle=0, angle=theta.get_value() * DEGREES,
                       color=GREY_B, stroke_width=3).shift(CENTRE)

        def cos_bar():
            return Line(CENTRE, foot(), color=PINK, stroke_width=7)

        def sin_bar():
            return Line(foot(), tip(), color=BLUE, stroke_width=7)

        def radius():
            return VGroup(Line(CENTRE, tip(), color=BLUE, stroke_width=3), Dot(tip(), radius=0.09, color=BLUE))

        def tags():
            c, s = ratios()
            theta_tag = Text("θ", font_size=26, color=GREY_B).move_to(
                Arc(radius=ARC_RADIUS * 1.7, start_angle=0, angle=theta.get_value() * DEGREES)
                .point_from_proportion(0.5) + CENTRE
            )
            sin_tag = Text("sin", font_size=22, color=BLUE).next_to(sin_bar(), RIGHT if c >= 0 else LEFT, buff=0.12)
            cos_tag = Text("cos", font_size=22, color=PINK).next_to(cos_bar(), DOWN if s >= 0 else UP, buff=0.12)
            return VGroup(theta_tag, sin_tag, cos_tag)

        def readout():
            c, s = ratios()
            return VGroup(
                Text(f"θ = {theta.get_value() % 360:.0f}°", font_size=32, color=GREY_B),
                Text(f"sin θ = {s:+.2f}", font_size=32, color=BLUE),
                Text(f"cos θ = {c:+.2f}", font_size=32, color=PINK),
            ).arrange(DOWN, aligned_edge=LEFT, buff=0.2).move_to(RIGHT * 4.3)

        self.add(always_redraw(arc), always_redraw(cos_bar), always_redraw(sin_bar),
                 always_redraw(radius), always_redraw(tags), always_redraw(readout))
        self.play(theta.animate.set_value(START_DEG + 360), rate_func=linear, run_time=SECONDS)
        self.wait(1)
