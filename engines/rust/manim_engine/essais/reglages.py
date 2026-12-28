from manim import *

#! type dynamique
#! curseur a [0.5:4:0.5] {largeur}
#! point M dans -3:3 -2:2 pas 0.5
#! point P sur courbe


class Reglages(Scene):
    def construct(self):
        a = ValueTracker(2)
        carre = always_redraw(lambda: Square(a.get_value(), color=BLUE).to_edge(LEFT))
        courbe = Circle(radius=1.5, color=GRAY).shift(3 * RIGHT)
        M = Dot([1, 1, 0], color=RED)
        P = Dot(courbe.get_top(), color=ORANGE)
        fil = always_redraw(lambda: Line(M.get_center(), P.get_center()))
        self.add(carre, courbe, fil, M, P)
        self.play(a.animate.set_value(3), run_time=2)
