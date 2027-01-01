from manim import *
from collections import namedtuple

Tri = namedtuple("Tri", "genre a b c")
PHI = (1 + 5 ** 0.5) / 2

def divise(l):
    r = []
    for g, a, b, c in l:
        if g == 0:
            p = a + (b - a) / PHI
            r += [Tri(0, c, p, b), Tri(1, p, c, a)]
        else:
            q, s = b + (a - b) / PHI, b + (c - b) / PHI
            r += [Tri(1, s, c, a), Tri(1, q, s, b), Tri(0, s, q, a)]
    return r

class Penrose(Scene):
    def construct(self):
        t = []
        for k in range(10):
            b, c = np.exp(1j * (2 * k - 1) * PI / 10), np.exp(1j * (2 * k + 1) * PI / 10)
            if k % 2 == 0:
                b, c = c, b
            t.append(Tri(0, 0j, b, c))
        def dessin(l):
            g = VGroup()
            for x in l:
                a, b, c = (3.6 * np.array([z.real, z.imag, 0]) for z in x[1:])
                g.add(VGroup(Polygon(a, b, c, stroke_width=0, fill_opacity=1, fill_color=[BLUE_D, GOLD_C][x.genre]), VMobject(stroke_color=WHITE, stroke_width=2).set_points_as_corners([c, a, b])))
            return g
        d = dessin(t)
        self.play(FadeIn(d))
        for _ in range(4):
            t = divise(t)
            n = dessin(t)
            self.play(FadeTransform(d, n), run_time=0.8)
            d = n
        self.play(Rotate(d, PI / 5), run_time=1)
        self.wait(0.3)
