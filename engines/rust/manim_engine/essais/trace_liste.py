from manim import *
class S(Scene):
    def construct(self):
        points = []
        t = ValueTracker(0)
        d = always_redraw(lambda: Dot([3 * np.cos(t.get_value()), 2 * np.sin(2 * t.get_value()), 0]))
        def trace(m, dt):
            points.append(d.get_center())
            if len(points) > 1: m.set_points_as_corners(points[-60:])
        ligne = VMobject(color=RED); ligne.add_updater(trace)
        compte = Integer(0).to_corner(UL); compte.add_updater(lambda m: m.set_value(len(points)))
        self.add(d, ligne, compte)
        self.play(t.animate.set_value(TAU), run_time=4, rate_func=linear)
        self.wait(1)
        ligne.clear_updaters()
        print(len(points))
