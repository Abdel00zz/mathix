from manim import *


class Graphes(Scene):
    def construct(self):
        s = [1, 2, 3, 4, 5, 6, 7, 8]
        a = [(1, 7), (1, 8), (2, 3), (2, 4), (2, 5), (2, 8), (3, 4), (6, 1), (6, 2), (6, 3), (7, 2), (7, 4)]
        g = Graph(s, a, layout="circular", labels=True, vertex_config={7: {"fill_color": RED}}, edge_config={(1, 7): {"stroke_color": RED}})
        self.play(Create(g))
        self.play(g[1].animate.move_to([1, 1, 0]), g.vertices[2].animate.move_to([-1, 1, 0]), run_time=1.2)
        self.play(g.animate.change_layout("circular"))
        self.play(FadeOut(g))
        arbre = DiGraph([1, 2, 3, 4, 5, 6, 7], [(1, 2), (1, 3), (2, 4), (2, 5), (3, 6), (3, 7)], layout="tree", root_vertex=1)
        self.play(Create(arbre))
        self.wait(0.3)
        plan = ComplexPlane().add_coordinates()
        d1 = Dot(plan.n2p(2 + 1j), color=YELLOW)
        l1 = MathTex("2+i").next_to(d1, UR, 0.1)
        self.clear()
        self.add(plan, d1, l1)
        self.play(d1.animate.move_to(plan.n2p((2 + 1j) * 1j)))
        polaire = PolarPlane(radius_max=3, size=6).add_coordinates()
        self.clear()
        rose = polaire.plot_polar_graph(lambda t: 2.5 * np.cos(3 * t), [0, PI], color=ORANGE)
        self.play(Create(polaire), Create(rose), run_time=1.5)
        champ = ArrowVectorField(lambda p: np.array([-p[1], p[0], 0]) / 2, x_range=[-4, 4, 1], y_range=[-3, 3, 1])
        self.clear()
        self.play(Create(champ))
