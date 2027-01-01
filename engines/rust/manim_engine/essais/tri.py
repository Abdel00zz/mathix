from manim import *
import random
class Tri(Scene):
    def construct(self):
        random.seed(4)
        v = [random.randint(1, 20) for _ in range(12)]
        print(v)
        barres = VGroup(*[Rectangle(width=0.6, height=x / 4, fill_color=BLUE, fill_opacity=0.8, stroke_width=1) for x in v]).arrange(RIGHT, buff=0.1, aligned_edge=DOWN).to_edge(DOWN)
        self.play(LaggedStart(*(GrowFromEdge(b, DOWN) for b in barres), lag_ratio=0.05))
        n, echanges = len(v), 0
        for i in range(n - 1):
            change = False
            for j in range(n - 1 - i):
                a, b = barres[j], barres[j + 1]
                if v[j] > v[j + 1]:
                    v[j], v[j + 1] = v[j + 1], v[j]
                    barres.submobjects[j], barres.submobjects[j + 1] = barres.submobjects[j + 1], barres.submobjects[j]
                    self.play(a.animate.move_to(b, aligned_edge=DOWN), b.animate.move_to(a, aligned_edge=DOWN), run_time=0.15)
                    echanges += 1; change = True
            barres[n - 1 - i].set_fill(YELLOW)
            if not change: break
        else:
            print("fini sans arrêt")
        print(v, echanges)
        assert v == sorted(v), "pas trié"
        self.wait()
