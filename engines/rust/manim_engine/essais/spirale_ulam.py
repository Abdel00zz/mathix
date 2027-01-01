from manim import *
from itertools import count, islice, cycle, accumulate

def premiers():
    connus = {}
    for n in count(2):
        p = connus.pop(n, None)
        if p is None:
            connus[n * n] = n
            yield n
        else:
            x = n + p
            while x in connus:
                x += p
            connus[x] = p

def spirale():
    p = np.zeros(2, dtype=int)
    yield tuple(p)
    for d, n in zip(cycle([(1, 0), (0, 1), (-1, 0), (0, -1)]), (k // 2 + 1 for k in count())):
        for _ in range(n):
            p = p + d
            yield tuple(p)

class Ulam(Scene):
    def construct(self):
        N = 225
        P = set(islice(premiers(), 60))
        c = 0.42
        cases, nombres = VGroup(), VGroup()
        for n, (x, y) in enumerate(islice(spirale(), N), start=1):
            s = Square(c, stroke_width=1, stroke_color=GRAY_D, fill_opacity=0.9 if n in P else 0.05, fill_color=YELLOW if n in P else BLUE).move_to([x * c, y * c, 0])
            cases.add(s)
            if n <= 49:
                nombres.add(Text(str(n), font_size=14, color=BLACK if n in P else WHITE).move_to(s))
        self.play(LaggedStart(*[FadeIn(s, scale=0.3) for s in cases], lag_ratio=0.02), run_time=3)
        self.play(Write(nombres), run_time=2)
        chemin = VMobject(stroke_color=RED, stroke_width=3).set_points_as_corners([s.get_center() for s in cases[:81]])
        self.play(Create(chemin), run_time=2)
        self.play(FadeOut(chemin, nombres), cases.animate.scale(0.8).to_edge(LEFT))
        ax = Axes([0, 230, 50], [0, 60, 10], x_length=5, y_length=4, axis_config={"include_numbers": True, "font_size": 20}).to_edge(RIGHT)
        cumul = list(accumulate(1 if n in P else 0 for n in range(1, N + 1)))
        esc = ax.plot_line_graph(range(1, N + 1), cumul, add_vertex_dots=False, line_color=YELLOW, stroke_width=3)
        theo = ax.plot(lambda x: x / np.log(x), x_range=[3, 225], color=RED)
        self.play(Create(ax), Create(esc), run_time=1.5)
        self.play(Create(theo), Write(ax.get_graph_label(theo, r"\frac{x}{\ln x}", x_val=200, direction=DOWN)))
        self.wait()
