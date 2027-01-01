from __future__ import annotations
from manim import *
import heapq
from collections import defaultdict
from dataclasses import dataclass, field
from typing import Iterator

@dataclass(order=True)
class Entree:
    cout: float
    noeud: str = field(compare=False)

class Reseau:
    def __init__(self, aretes: list[tuple[str, str, int]]):
        self.voisins: dict[str, dict[str, int]] = defaultdict(dict)
        for a, b, w in aretes:
            self.voisins[a][b] = self.voisins[b][a] = w

    def parcours(self, depart: str) -> Iterator[tuple[str, float, dict]]:
        dist = {depart: 0}
        avant, vus, tas = {}, set(), [Entree(0, depart)]
        while tas:
            e = heapq.heappop(tas)
            if e.noeud in vus:
                continue
            vus.add(e.noeud)
            yield e.noeud, e.cout, avant
            for v, w in self.voisins[e.noeud].items():
                if (d := e.cout + w) < dist.get(v, float("inf")):
                    dist[v], avant[v] = d, e.noeud
                    heapq.heappush(tas, Entree(d, v))

class Dijkstra(Scene):
    ARETES = [("A", "B", 4), ("A", "C", 2), ("B", "C", 1), ("B", "D", 5), ("C", "D", 8), ("C", "E", 10), ("D", "E", 2), ("D", "F", 6), ("E", "F", 3)]

    def construct(self):
        r = Reseau(self.ARETES)
        pos = {"A": [-5, 0, 0], "B": [-2.5, 2, 0], "C": [-2.5, -2, 0], "D": [1, 2, 0], "E": [1, -2, 0], "F": [3.5, 0, 0]}
        g = Graph(list(pos), [(a, b) for a, b, _ in self.ARETES], layout=pos, labels=True, vertex_config={"radius": 0.35, "fill_color": BLUE_E, "stroke_width": 3, "stroke_color": WHITE}, edge_config={"stroke_width": 4, "stroke_color": GRAY})
        poids = VGroup()
        for a, b, w in self.ARETES:
            e = g.edges[(a, b)]
            n = e.copy().rotate(PI / 2).get_unit_vector() * 0.3
            poids.add(Integer(w, font_size=30).move_to(e.get_center() + n).add_background_rectangle(opacity=0.7, buff=0.05))
        self.play(Create(g), run_time=1.5)
        self.play(LaggedStartMap(FadeIn, poids, lag_ratio=0.1))
        table = VGroup(*[VGroup(Text(k, font_size=26), DecimalNumber(99, num_decimal_places=0, font_size=30)).arrange(RIGHT, buff=0.5) for k in pos]).arrange(DOWN, buff=0.25).to_edge(RIGHT)
        cadre = SurroundingRectangle(table, buff=0.2, corner_radius=0.15, color=GRAY_B)
        self.play(FadeIn(table), Create(cadre))
        for n, cout, avant in r.parcours("A"):
            i = list(pos).index(n)
            anims = [g.vertices[n].animate.set_fill(GREEN_D, family=False), ChangeDecimalToValue(table[i][1], cout)]
            if n in avant:
                k = (avant[n], n) if (avant[n], n) in g.edges else (n, avant[n])
                anims.append(g.edges[k].animate.set_stroke(YELLOW, 8))
            self.play(*anims, run_time=0.5)
        self.play(Indicate(cadre, color=YELLOW), Flash(g.vertices["F"], color=YELLOW, line_length=0.3))
        self.wait()
