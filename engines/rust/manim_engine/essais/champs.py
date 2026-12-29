from manim import *


class Champs(Scene):
    """Champ de vecteurs, lignes de courant, objets portés par le champ."""

    def construct(self):
        func = lambda p: np.array([-p[1], p[0], 0]) * 0.6 + 0.3 * RIGHT
        champ = ArrowVectorField(func, x_range=[-6, 6, 1], y_range=[-3, 3, 1])
        self.play(Create(champ), run_time=1)
        point = Dot(1.5 * RIGHT, color=ORANGE)
        point.add_updater(champ.get_nudge_updater())
        self.add(point)
        self.wait(1)
        point.clear_updaters()
        carre = Square(1.2, color=RED).shift(2 * LEFT)
        self.play(Create(carre))
        self.play(PhaseFlow(func, carre, virtual_time=2), run_time=2)
        self.play(FadeOut(champ), FadeOut(carre), FadeOut(point))
        courant = StreamLines(func, x_range=[-6, 6, 1], y_range=[-3, 3, 1], stroke_width=3, padding=1, virtual_time=2)
        self.play(courant.create(run_time=1))
        courant.start_animation(warm_up=False, flow_speed=1.5)
        self.wait(1.5)
        self.play(courant.end_animation())
        vide = VectorField(func)
        vide.nudge(carre, dt=0.2, substeps=3, pointwise=True)
