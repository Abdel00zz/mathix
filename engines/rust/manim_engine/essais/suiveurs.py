from manim import *


class Suiveurs(MovingCameraScene):
    def construct(self):
        centre = LEFT * 3
        suivi = ValueTracker(110)
        l1 = Line(LEFT, RIGHT).shift(centre)
        bouge = Line(LEFT, RIGHT).shift(centre)
        ref = bouge.copy()
        bouge.rotate(suivi.get_value() * DEGREES, about_point=centre + LEFT)
        angle = Angle(l1, bouge, radius=0.5, other_angle=False)
        tex = MathTex(r"\theta").move_to(Angle(l1, bouge, radius=0.5 + 3 * SMALL_BUFF, other_angle=False).point_from_proportion(0.5))
        self.add(l1, bouge, angle, tex)
        bouge.add_updater(lambda x: x.become(ref.copy()).rotate(suivi.get_value() * DEGREES, about_point=centre + LEFT))
        angle.add_updater(lambda x: x.become(Angle(l1, bouge, radius=0.5, other_angle=False)))
        tex.add_updater(lambda x: x.move_to(Angle(l1, bouge, radius=0.5 + 3 * SMALL_BUFF, other_angle=False).point_from_proportion(0.5)))
        self.play(suivi.animate.set_value(40))
        self.play(suivi.animate.increment_value(100), tex.animate.set_color(RED), run_time=1.5)

        trace = VMobject()
        point = Dot([2, 0, 0], color=BLUE)
        trace.set_points_as_corners([point.get_center(), point.get_center()])

        def allonge(t):
            avant = t.copy()
            avant.add_points_as_corners([point.get_center()])
            t.become(avant)

        trace.add_updater(allonge)
        self.add(trace, point)
        self.play(Rotating(point, angle=PI, about_point=RIGHT * 3, run_time=1.5))
        self.play(point.animate.shift(UP), rate_func=there_and_back)

        rouge = Line(ORIGIN, LEFT, color=RED).shift(2 * DOWN)
        vert = Line(ORIGIN, LEFT, color=GREEN).shift(2 * DOWN)
        rouge.add_updater(lambda m, dt: m.rotate_about_origin(dt * 0.6))
        self.add(rouge, vert)
        self.wait(1)
        rouge.clear_updaters()
        self.camera.frame.save_state()
        self.play(self.camera.frame.animate.scale(0.5).move_to(point))
        self.play(Restore(self.camera.frame))
