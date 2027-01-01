from manim import *
class Ecrit(Animation):
    """Garde sur elle un objet créé à chaque image."""
    def interpolate_mobject(self, alpha):
        self.dernier = VGroup(*[Dot(radius=0.02) for _ in range(40)]).arrange(RIGHT)
        self.dernier.move_to(self.mobject)
        self.mobject.become(self.dernier)
class S(Scene):
    def construct(self):
        t = ValueTracker(0)
        garde = []
        g = VGroup(*[Dot() for _ in range(3)]).arrange(RIGHT)
        self.add(g)
        def suit(m, dt):
            t.increment_value(dt)
            m.become(VGroup(*[Dot(radius=0.05) for _ in range(60)]).arrange(RIGHT, buff=0.1))
            m.set_x(np.sin(t.get_value()))
            if len(garde) < 5: garde.append(m.copy())
        g.add_updater(suit)
        self.wait(6)
        g.clear_updaters()
        print(len(garde), [len(x) for x in garde], round(t.get_value(), 3), round(garde[2].get_x(), 3), np.round(g.get_center(), 3))
        c = Circle()
        d = Dot(UP).add_updater(lambda m, dt: m.shift(0.1 * dt * RIGHT))
        self.add(d)
        self.play(Ecrit(c), run_time=6)
        print(len(c), np.round(d.get_center(), 3), np.round(c.width, 3))
        self.wait()
