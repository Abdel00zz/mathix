from manim import *
import numpy as np
class Compteur(Animation):
    def __init__(self, nombre, debut, fin, **kwargs):
        super().__init__(nombre, **kwargs)
        self.debut = debut
        self.fin = fin
    def interpolate_mobject(self, alpha):
        self.mobject.set_value(self.debut + self.rate_func(alpha) * (self.fin - self.debut))
class Vague(Animation):
    def __init__(self, mobject, amplitude=0.4, **kwargs):
        self.amplitude = amplitude
        super().__init__(mobject, **kwargs)
    def interpolate_submobject(self, sub, depart, alpha):
        sub.become(depart).shift(UP * self.amplitude * np.sin(PI * alpha))
class Glisse(Transform):
    def __init__(self, mobject, direction, **kwargs):
        self.direction = direction
        super().__init__(mobject, **kwargs)
    def create_target(self):
        return self.mobject.copy().shift(self.direction).set_color(RED)
class Accumule(Animation):
    def begin(self):
        super().begin()
        self.avant = 0.0
    def interpolate_mobject(self, alpha):
        self.mobject.rotate((alpha - self.avant) * TAU, about_point=ORIGIN)
        self.avant = alpha
    def finish(self):
        super().finish()
        self.mobject.set_color(YELLOW)
class S(Scene):
    def construct(self):
        n = DecimalNumber(0).to_edge(UP)
        self.play(Compteur(n, 0, 10), run_time=2, rate_func=linear)
        print(round(n.get_value(), 3))
        g = VGroup(*[Square(0.5) for _ in range(5)]).arrange(RIGHT)
        self.add(g)
        self.play(Vague(g, amplitude=1, lag_ratio=0.2, run_time=2))
        print(np.round(g.get_center(), 3))
        self.play(Glisse(g, 2 * DOWN))
        print(np.round(g.get_center(), 3))
        d = Dot(RIGHT * 2)
        self.play(Accumule(d, run_time=2))
        print(np.round(d.get_center(), 3), d.get_color())
        self.play(AnimationGroup(Compteur(n, 10, 0), Glisse(d, UP), lag_ratio=0.5))
        self.wait()
